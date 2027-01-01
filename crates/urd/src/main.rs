//! Urd 400. Без параметров открывает окно; с параметром --out проявляет снимок прямо из командной строки.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod carousel;
mod crop;
mod files;
mod history;
mod icons;
mod keep;
mod library;
mod parts;
mod prefs;
mod scope;
mod settings;
mod skin;

use urd_core::lab;

const HELP: &str = "Urd 400
  urd [снимок]                                      открыть окно
  urd снимок --out готовый.jpg [настройки]          проявить без окна
    --film имя      узор: none, tmax100, trix, delta, portra800, autochrome, dufay, bayer,
                    xtrans, honey, quad, joly, rings, waves (none); остальные в crates/urd-core/src/film.rs
    --lens имя      старое стекло: six, cine, lux35, takumar, thambar, imagon, dream, petzval, monocle, pinhole
    --open число    диафрагма от 0 (закрыта) до 1 (0.8)
    --focus x,y     куда навести, доли снимка от 0 до 1 (на ближнее в середине)
    --paper имя     отпечаток: none, matte, cyan, calotype, daguerre, albumen, ambro,
                    tin, plate, platinum, gum, oro, three (none)
    --age число     возраст отпечатка от 0 до 1; так же --tex, --edge, --tilt
    --cmy г,п,ж     голубое, пурпурное, жёлтое стекло, каждое от -1 до 1
    --ev число                            экспозиция в ступенях (0)
    --light девять чисел от -1 до 1        контраст, света, тени, белые, чёрные, тепло, оттенок, сочность, насыщенность
    --fx имя=число,...                     остальные ручки сцены, список в crates/urd-core/src/fx.rs
    --cut x,y,w,h   кадр: середина и размер, доли снимка (0.5,0.5,1,1)
    --turn число    горизонт в градусах, по часовой
    --slant x,y     наклон листа, от -1 до 1: вбок и вдоль, чтобы выпрямить стены
    --level, --walls  найти горизонт самому; найти горизонт и выпрямить стены
    --mat имя       рамка: none, plain, matt, instant, film, slide, carrier, deckle, album, ticket, gallery
    --form номер    пропорции листа: 0 как есть, 1 квадрат, 2 4:5, 3 3:2, 4 16:9, 5 9:16
    --note текст    подпись; --date впечатать дату съёмки
    --hand почерк,чем                     номер шрифта от 0 до 8; 0 печать, 1 ручка, 2 маркер, 3 карандаш
    --look имя --look-power число --mood число   лук, его сила от 0 до 1 и настроение от -1 до 1
    --vibe снимок   снять лук с другого снимка
    --size число                          размер зерна (1 = как на плёнке; сетки сразу крупнее)
    --mesh число                          яркость лампы за сеткой, от 0 до 1 (0.8)
    --no-grain                            без зерна
    --filter имя,имя                      светофильтры: yellow, orange, red, green, blue, amber, silk, white-mist, black-mist, fog,
                                          grey-soft, grey-hard, sunset, sky, tobacco, magenta
    --star x,y                            показать стеклу огонь, доли снимка
    --format имя                          135, half, xpan, 645, 66, 67, 69, 612, 45, 57, 810, plate
    --bath имя, --push число              проявка и пуш от -3 до 3; --film-ev, --halo, --stale лет, --warmth
    --card имя, --rim имя                 моменталка: own, none, square, go, spectra, mini, isquare, wide, pack, roll, giant; поля: own, black, cream…
    --flaw имя=сила,… --seed число        дефекты моменталки: break, dry, blue, bubble, crystal, early, late, crack, xray, push, sun
    --trick имя --dose число              приём: solar, uneven, redscale, fogged
    --shade имя, --weave имя              оттенок и рельеф бумаги
  urd --карта                                       список всего, что есть, и насколько оно сделано
  urd снимок --raise 2 --out крупный.png            поднять снимок сетью, до 4 раз, и больше ничего
  urd снимок --hair маска.png                       где на снимке человек, вместе с волосами";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--карта" || a == "--map") { print!("{}", lab::map()); return; }
    if args.iter().any(|a| a == "--help" || a == "-h") { println!("{HELP}"); return; }
    if let Some(i) = args.iter().position(|a| a == "--raise" || a == "--hair") { if let Err(e) = alone(&args, i) { eprintln!("Не получилось: {e}"); std::process::exit(1); } return; }
    if args.iter().any(|a| a == "--out") {
        if let Err(e) = batch(&args) { eprintln!("Не получилось: {e}\n\n{HELP}"); std::process::exit(1); }
    } else if let Err(e) = app::run(args.first().map(Into::into)) { eprintln!("Окно не открылось: {e}"); std::process::exit(1); }
}

/// Один инструмент без остальных: для цепочки
fn alone(args: &[String], i: usize) -> Result<(), String> {
    let v = args.get(i + 1).ok_or("нужно значение")?; let img = files::open(args.first().filter(|_| i > 0).ok_or("не указан снимок")?.as_ref())?;
    if args[i] == "--hair" { let d = urd_core::depth::look(&img); let Some((w, h, a)) = d.hair() else { return Err("людей не видно".into()) }; let m = image::RgbaImage::from_fn(w, h, |x, y| { let g = (a[(y * w + x) as usize] * 255.).round() as u8; image::Rgba([g, g, g, 255]) }); return files::save(&m, v.as_ref(), 95); }
    let out = args.iter().position(|a| a == "--out").and_then(|i| args.get(i + 1)).ok_or("не указан файл для результата")?; let engine = pollster::block_on(urd_core::Engine::headless())?;
    let big = engine.lift(&img, number(v, 1., 4.)?, |k| eprint!("\rПоднимаю: {:.0} %", k * 100.)).ok_or("видеокарта не умеет")?; eprintln!(); files::save(&big, out.as_ref(), 95)
}

fn batch(args: &[String]) -> Result<(), String> {
    let (mut input, mut out, mut focus, mut size, mut r) = (None, None, None, None, urd_core::Recipe::default());
    let (mut auto, mut dated, mut note) = (None, false, None); let mut hand = (None, None); let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut next = || it.next().ok_or_else(|| format!("после {a} нужно значение"));
        match a.as_str() {
            "--out" => out = Some(next()?),
            "--film" => { let id = next()?; r.film = urd_core::FILMS.iter().position(|f| f.id == id).ok_or_else(|| format!("нет плёнки «{id}»"))?; }
            "--lens" => { let id = next()?; r.lens = Some(urd_core::LENSES.iter().position(|f| f.id == id).ok_or_else(|| format!("нет стекла «{id}»"))?); }
            "--paper" => { let id = next()?; r.paper = urd_core::PAPERS.iter().position(|f| f.id == id).ok_or_else(|| format!("нет отпечатка «{id}»"))?; }
            "--open" => r.open = number(next()?, 0., 1.)?, "--tex" => r.tex = number(next()?, 0., 1.)?, "--age" => r.age = number(next()?, 0., 1.)?, "--edge" => r.edge = number(next()?, 0., 1.)?, "--tilt" => r.tilt = number(next()?, 0., 1.)?,
            "--focus" => { let v = list(next()?)?; if v.len() != 2 { return Err("--focus ждёт два числа: x,y".into()); } focus = Some((v[0].clamp(0., 1.), v[1].clamp(0., 1.))); }
            "--cmy" => { let v = list(next()?)?; r.cmy = v.try_into().map_err(|_| "--cmy ждёт три числа")?; r.cmy = r.cmy.map(|c: f32| c.clamp(-1., 1.)); }
            "--light" => { let v = list(next()?)?; if v.len() != 9 { return Err("--light ждёт девять чисел".into()); } r.light = urd_core::Light { contrast: v[0], high: v[1], low: v[2], white: v[3], black: v[4], warm: v[5], tint: v[6], vivid: v[7], sat: v[8] }; }
            "--fx" => for one in next()?.split(',') { let (id, v) = one.split_once('=').ok_or("--fx ждёт имя=число")?; let i = urd_core::fx::DIALS.iter().position(|d| d.id == id).ok_or_else(|| format!("нет ручки «{id}»"))?; let d = &urd_core::fx::DIALS[i]; r.fx.0[i] = number(v, d.lo, d.hi)?; },
            "--cut" => { let v = list(next()?)?; if v.len() != 4 { return Err("--cut ждёт четыре числа".into()); } r.cut.c = [v[0], v[1]]; r.cut.s = [v[2], v[3]]; }
            "--slant" => { let v = list(next()?)?; if v.len() != 2 { return Err("--slant ждёт два числа".into()); } r.cut.slant = [v[0].clamp(-1., 1.), v[1].clamp(-1., 1.)]; }
            "--level" => auto = Some(false), "--walls" => auto = Some(true),
            "--mat" => { let id = next()?; r.mat.kind = urd_core::mat::KINDS.iter().position(|k| k.id == id).ok_or_else(|| format!("нет рамки «{id}»"))? as u8; r.mat.tint = urd_core::mat::KINDS[r.mat.kind as usize].tint; }
            "--form" => r.mat.form = number(next()?, 0., 5.)? as u8, "--date" => dated = true, "--note" => note = Some(next()?.clone()),
            "--turn" => r.cut.turn = number(next()?, -45., 45.)?,
            "--ev" => r.ev = next()?.parse().map_err(|_| "экспозиция должна быть числом")?,
            "--size" => size = Some(next()?.parse::<f32>().map_err(|_| "размер зерна должен быть числом")?.clamp(0.5, 60.)),
            "--mesh" => r.mesh = number(next()?, 0., 1.)?,
            "--no-grain" => r.grain = false,
            "--filter" => for id in next()?.split(',') { let i = at(&lab::FILTERS, id, "фильтра")?; if i > 0 { r.lab.filter[lab::FILTERS[i as usize].group as usize] = i; } },
            "--star" => { let v = list(next()?)?; if v.len() != 2 { return Err("--star ждёт два числа: x,y".into()); } r.lab.touch([v[0].clamp(0., 1.), v[1].clamp(0., 1.)], None); }
            "--card" => r.lab.card = at(&lab::CARDS, next()?, "карточки")?, "--rim" => r.lab.rim = at(&lab::RIMS, next()?, "полей")?, "--seed" => r.lab.seed = number(next()?, 0., 999.)?,
            "--flaw" => for one in next()?.split(',') { let (id, v) = one.split_once('=').unwrap_or((one, "0.6")); let i = at(&lab::FLAWS, id, "дефекта")? as usize; if i > 0 { r.lab.flaw[i - 1] = number(v, 0., 1.)?; } },
            "--hand" => { let v = list(next()?)?; hand = (v.first().map(|v| (*v as u8).min(8)), v.get(1).map(|v| (*v as u8).min(3))); }
            "--look" => { let id = next()?; r.lab.look = urd_core::look::LOOKS.iter().position(|l| l.id == id).ok_or_else(|| format!("нет лука «{id}»"))? as u8; } "--look-power" => r.lab.look_power = number(next()?, 0., 1.)?, "--mood" => r.lab.mood = number(next()?, -1., 1.)?,
            "--vibe" => { r.lab.look = 1; r.lab.vibe = urd_core::look::learn(&files::open(next()?.as_ref())?); }
            "--format" => r.lab.format = at(&lab::FORMATS, next()?, "формата")?, "--bath" => r.lab.bath = at(&lab::BATHS, next()?, "проявки")?, "--trick" => r.lab.trick = at(&lab::TRICKS, next()?, "приёма")?, "--shade" => r.lab.shade = at(&lab::SHADES, next()?, "оттенка")?, "--weave" => r.lab.weave = at(&lab::WEAVES, next()?, "рельефа")?,
            "--push" => r.lab.push = number(next()?, -3., 3.)?, "--stale" => r.lab.stale = number(next()?, 0., 80.)?, "--halo" => r.lab.halo = number(next()?, 0., 4.)?, "--film-ev" => r.lab.ev = number(next()?, -6., 6.)?, "--warmth" => r.lab.warmth = number(next()?, -1., 1.)?, "--dose" => r.lab.dose = number(next()?, 0., 1.)?,
            _ if a.starts_with("--") => return Err(format!("не знаю параметра {a}")),
            _ => input = Some(a),
        }
    }
    let (input, out) = (input.ok_or("не указан снимок")?, out.ok_or("не указан файл для результата")?);
    r.grain_size = size.unwrap_or(urd_core::FILMS[r.film].home()); let img = files::open(input.as_ref())?;
    let engine = pollster::block_on(urd_core::Engine::headless())?;
    let photo = engine.load(&img, 8192); let film = [img.width() as f32, img.height() as f32]; if let Some(walls) = auto { match urd_core::lines::straighten(&urd_core::lines::find(&img), &r.cut, film, walls) { Some((t, s)) => { (r.cut.turn, r.cut.slant) = (t, s); println!("Горизонт {t:.1}°, наклон {:.2} {:.2}", s[0], s[1]); } None => println!("Ровных линий не нашлось") } } r.cut.nest(film); if dated { r.mat.date = files::taken(input.as_ref()).unwrap_or_else(|| files::changed(input.as_ref())).max(1); }
    if let Some(t) = note { let b = r.board(img.width(), img.height()); let mut n = b.fresh(0); n.set(&t); if let Some(f) = hand.0 { n.font = f; } if let Some(t) = hand.1 { n.tool = t; } b.fit(&mut n); r.mat.notes[0] = Some(n); }
    if r.fx.deep() || r.lab.flaw[9] > 0. { let d = urd_core::depth::look(&img); r.focus = match focus { Some((x, y)) => [x, y, d.at(x, y)], None => d.subject() }; engine.attach(&photo, std::sync::Arc::new(d)); }
    let done = engine.render(&photo, &r, |k| { eprint!("\rПроявляю: {:.0} %", k * 100.); true }).ok_or("остановлено")?;
    eprintln!(); files::save(&done, out.as_ref(), 95)
}

fn at(v: &[lab::Item], id: &str, what: &str) -> Result<u8, String> { v.iter().position(|i| i.id == id).map(|i| i as u8).ok_or_else(|| format!("нет {what} «{id}»")) }
fn number(s: &str, lo: f32, hi: f32) -> Result<f32, String> { s.replace(',', ".").parse::<f32>().map(|v| v.clamp(lo, hi)).map_err(|_| format!("«{s}» не число")) }
fn list(s: &str) -> Result<Vec<f32>, String> { s.split(',').map(|v| v.trim().parse().map_err(|_| format!("«{v}» не число"))).collect() }

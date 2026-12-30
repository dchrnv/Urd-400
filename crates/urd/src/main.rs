//! Urd 400. Без параметров открывает окно; с параметром --out проявляет снимок прямо из командной строки.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod carousel;
mod crop;
mod files;
mod history;
mod keep;
mod library;
mod parts;
mod scope;
mod skin;

const HELP: &str = "Urd 400
  urd [снимок]                                      открыть окно
  urd снимок --out готовый.jpg [настройки]          проявить без окна
    --film имя      узор: none, tmax100, trix, delta, portra800, autochrome, dufay, bayer,
                    xtrans, honey, quad, sunflower, rings, waves (none)
    --lens имя      объектив: plain, summicron, helios, petzval, trioplan и другие
    --open число    диафрагма от 0 (закрыта) до 1 (0.8)
    --mm число      фокусное расстояние от 40 до 135 (50)
    --deep число    глубина: 0 пейзаж, 1 портрет (угадывается сама)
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
    --size число                          размер зерна (1 = как на плёнке; сетки сразу крупнее)
    --mesh число                          насколько проступает сетка, от 0 до 1 (0.6)
    --no-grain                            без зерна";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") { println!("{HELP}"); return; }
    if args.iter().any(|a| a == "--out") {
        if let Err(e) = batch(&args) { eprintln!("Не получилось: {e}\n\n{HELP}"); std::process::exit(1); }
    } else if let Err(e) = app::run(args.first().map(Into::into)) { eprintln!("Окно не открылось: {e}"); std::process::exit(1); }
}

fn batch(args: &[String]) -> Result<(), String> {
    let (mut input, mut out, mut focus, mut deep, mut size, mut r) = (None, None, None, None, None, urd_core::Recipe::default());
    let (mut auto, mut dated, mut note) = (None, false, None); let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut next = || it.next().ok_or_else(|| format!("после {a} нужно значение"));
        match a.as_str() {
            "--out" => out = Some(next()?),
            "--film" => { let id = next()?; r.film = urd_core::FILMS.iter().position(|f| f.id == id).ok_or_else(|| format!("нет плёнки «{id}»"))?; }
            "--lens" => { let id = next()?; r.lens = Some(urd_core::LENSES.iter().position(|f| f.id == id).ok_or_else(|| format!("нет объектива «{id}»"))?); }
            "--paper" => { let id = next()?; r.paper = urd_core::PAPERS.iter().position(|f| f.id == id).ok_or_else(|| format!("нет отпечатка «{id}»"))?; }
            "--mm" => r.mm = number(next()?, 40., 135.)?,
            "--deep" => deep = Some(number(next()?, 0., 1.)?),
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
            _ if a.starts_with("--") => return Err(format!("не знаю параметра {a}")),
            _ => input = Some(a),
        }
    }
    let (input, out) = (input.ok_or("не указан снимок")?, out.ok_or("не указан файл для результата")?);
    r.grain_size = size.unwrap_or(urd_core::FILMS[r.film].home()); let img = files::open(input.as_ref())?;
    let engine = pollster::block_on(urd_core::Engine::headless())?;
    let photo = engine.load(&img, 8192); let film = [img.width() as f32, img.height() as f32]; if let Some(walls) = auto { match urd_core::lines::straighten(&urd_core::lines::find(&img), &r.cut, film, walls) { Some((t, s)) => { (r.cut.turn, r.cut.slant) = (t, s); println!("Горизонт {t:.1}°, наклон {:.2} {:.2}", s[0], s[1]); } None => println!("Ровных линий не нашлось") } } r.cut.nest(film); if dated { r.mat.date = files::taken(input.as_ref()).unwrap_or_else(|| files::changed(input.as_ref())).max(1); }
    if let Some(t) = note { let (at, size, ink) = r.board(img.width(), img.height()).slot(); r.mat.notes[0] = Some(urd_core::Note::new(&t, at, size, 2, ink)); }
    if r.lens.is_none() && r.fx[urd_core::fx::HAZE] != 0. { engine.attach(&photo, std::sync::Arc::new(urd_core::depth::look(&img))); }
    if r.lens.is_some() { let d = urd_core::depth::look(&img); r.focus = match focus { Some((x, y)) => [x, y, d.at(x, y)], None => d.subject() }; r.deep = deep.unwrap_or(d.scene); println!("{}", if r.deep < 0.25 { "Пейзаж" } else if r.deep > 0.75 { "Портрет" } else { "Между пейзажем и портретом" }); engine.attach(&photo, std::sync::Arc::new(d)); }
    let done = engine.render(&photo, &r, |k| { eprint!("\rПроявляю: {:.0} %", k * 100.); true }).ok_or("остановлено")?;
    eprintln!(); files::save(&done, out.as_ref())
}

fn number(s: &str, lo: f32, hi: f32) -> Result<f32, String> { s.replace(',', ".").parse::<f32>().map(|v| v.clamp(lo, hi)).map_err(|_| format!("«{s}» не число")) }
fn list(s: &str) -> Result<Vec<f32>, String> { s.split(',').map(|v| v.trim().parse().map_err(|_| format!("«{v}» не число"))).collect() }

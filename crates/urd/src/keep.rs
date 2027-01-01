//! Память между запусками: правки каждого снимка с историей и место, где остановились. Лежит в настройках программы, снимки не меняются.
use crate::{history::History, skin};
use std::{collections::HashMap, path::{Path, PathBuf}};
use urd_core::{look, FILMS, LENSES, Mat, Note, PAPERS, Recipe, Stroke, Wipes, fx::DIALS, lab::{self, Item}, mat};

/// По чему узнать снимок, если его переложили или переименовали: размер файла и отпечаток начала и конца
pub type Mark = (u64, u64);
pub struct Kept { pub tale: History, pub ready: bool, pub mark: Mark }

fn mix(h: u64, b: &[u8]) -> u64 { b.iter().fold(h, |h, x| (h ^ *x as u64).wrapping_mul(0x100_0000_01b3)) }
const SEED: u64 = 0xcbf2_9ce4_8422_2325;
pub fn mark(p: &Path) -> Option<Mark> {
    use std::io::{Read, Seek, SeekFrom}; const PART: u64 = 1 << 16; let mut f = std::fs::File::open(p).ok()?; let n = f.metadata().ok()?.len(); let mut b = vec![];
    f.by_ref().take(PART).read_to_end(&mut b).ok()?; if n > PART { f.seek(SeekFrom::Start(PART.max(n - PART.min(n)))).ok()?; f.take(PART).read_to_end(&mut b).ok()?; } Some((n, mix(SEED, &b)))
}
pub fn mark_text(m: Mark) -> String { format!("{:x}-{:x}", m.0, m.1) }
pub fn mark_read(s: &str) -> Option<Mark> { let (a, b) = s.split_once('-')?; Some((u64::from_str_radix(a, 16).ok()?, u64::from_str_radix(b, 16).ok()?)) }

pub fn lines(name: &str) -> Vec<String> { skin::place(name).and_then(|p| std::fs::read_to_string(p).ok()).map(|s| s.lines().map(String::from).collect()).unwrap_or_default() }
/// Пишет рядом и подменяет, чтобы обрыв на полпути не испортил прежнее
pub fn store(name: &str, text: String) -> bool { let Some(p) = skin::place(name) else { return false }; let _ = p.parent().map(std::fs::create_dir_all); let new = p.with_extension("new"); std::fs::write(&new, text).is_ok() && std::fs::rename(new, p).is_ok() }
/// Путь одной строкой; с переводом строки в имени не запоминаем
pub fn plain(p: &Path) -> Option<&str> { p.to_str().filter(|s| !s.contains(['\n', '\r'])) }

// ---- рецепт строкой: только то, что тронуто, по именам, чтобы новые ручки не ломали старые записи
type Field = (&'static str, fn(&mut Recipe) -> &mut f32);
const FIELDS: [Field; 28] = [("ev", |r| &mut r.ev), ("c", |r| &mut r.cmy[0]), ("m", |r| &mut r.cmy[1]), ("y", |r| &mut r.cmy[2]),
    ("contrast", |r| &mut r.light.contrast), ("high", |r| &mut r.light.high), ("low", |r| &mut r.light.low), ("white", |r| &mut r.light.white), ("black", |r| &mut r.light.black), ("warm", |r| &mut r.light.warm), ("tint", |r| &mut r.light.tint), ("vivid", |r| &mut r.light.vivid), ("sat", |r| &mut r.light.sat),
    ("cut-x", |r| &mut r.cut.c[0]), ("cut-y", |r| &mut r.cut.c[1]), ("cut-w", |r| &mut r.cut.s[0]), ("cut-h", |r| &mut r.cut.s[1]), ("turn", |r| &mut r.cut.turn),
    ("open", |r| &mut r.open), ("deep", |r| &mut r.deep), ("focus-x", |r| &mut r.focus[0]), ("focus-y", |r| &mut r.focus[1]), ("focus-z", |r| &mut r.focus[2]), ("mm", |r| &mut r.mm), ("size", |r| &mut r.grain_size), ("mesh", |r| &mut r.mesh), ("tex", |r| &mut r.tex), ("age", |r| &mut r.age)];
const MORE: [Field; 17] = [("look-power", |r| &mut r.lab.look_power), ("mood", |r| &mut r.lab.mood), ("seed", |r| &mut r.lab.seed), ("power-0", |r| &mut r.lab.power[0]), ("power-1", |r| &mut r.lab.power[1]), ("power-2", |r| &mut r.lab.power[2]), ("line", |r| &mut r.lab.line), ("lean", |r| &mut r.lab.lean), ("film-ev", |r| &mut r.lab.ev), ("halo", |r| &mut r.lab.halo), ("stale", |r| &mut r.lab.stale), ("push", |r| &mut r.lab.push), ("warmth", |r| &mut r.lab.warmth),
    ("slant-x", |r| &mut r.cut.slant[0]), ("slant-y", |r| &mut r.cut.slant[1]), ("edge", |r| &mut r.edge), ("tilt", |r| &mut r.tilt)];
/// Выбранное из списков лаборатории: имя в записи, список, где лежит номер
type Pick = (&'static str, &'static [Item], fn(&mut Recipe) -> &mut u8);
const PICKS: [Pick; 10] = [("card", &lab::CARDS, |r| &mut r.lab.card), ("rim", &lab::RIMS, |r| &mut r.lab.rim), ("filter-0", &lab::FILTERS, |r| &mut r.lab.filter[0]), ("filter-1", &lab::FILTERS, |r| &mut r.lab.filter[1]), ("filter-2", &lab::FILTERS, |r| &mut r.lab.filter[2]), ("format", &lab::FORMATS, |r| &mut r.lab.format), ("bath", &lab::BATHS, |r| &mut r.lab.bath), ("trick", &lab::TRICKS, |r| &mut r.lab.trick), ("shade", &lab::SHADES, |r| &mut r.lab.shade), ("weave", &lab::WEAVES, |r| &mut r.lab.weave)];

// рамка и подписи: числа через точку с запятой, буквы шестнадцатеричными парами, чтобы пробелы не мешали
fn rgb(c: mat::Rgb) -> String { format!("{:02x}{:02x}{:02x}", c[0], c[1], c[2]) }
fn colour(s: &str) -> Option<mat::Rgb> { let n = u32::from_str_radix(s, 16).ok()?; Some([(n >> 16) as u8, (n >> 8) as u8, n as u8]) }
fn note_text(n: &Note) -> String { format!("{};{};{};{};{};{}/{};{}", n.at[0], n.at[1], n.size, n.font, rgb(n.ink), n.turn, n.tool, n.text().bytes().map(|b| format!("{b:02x}")).collect::<String>()) }
fn note_read(s: &str) -> Option<Note> { let v: Vec<&str> = s.split(';').collect(); let [x, y, size, font, ink, turn, t] = v[..] else { return None }; let f = |s: &str, lo: f32, hi: f32| s.parse::<f32>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(lo, hi)); let b: Option<Vec<u8>> = t.as_bytes().chunks(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok()).collect(); let mut n = Note::new(&String::from_utf8(b?).ok()?, [f(x, 0., 1.)?, f(y, 0., 1.)?], f(size, 0.005, 1.)?, font.parse().ok()?, colour(ink)?); let (turn, tool) = turn.split_once('/').unwrap_or((turn, "0")); n.turn = f(turn, -180., 180.)?; n.tool = tool.parse::<u8>().ok()?.min(mat::TOOLS.len() as u8 - 1); Some(n) }
fn mat_text(m: &Mat) -> String { format!("{};{};{};{};{};{};{}", mat::KINDS[m.kind as usize].id, m.wide, m.round, rgb(m.tint), m.form, m.date, m.extra) }
fn mat_read(s: &str) -> Option<Mat> { let v: Vec<&str> = s.split(';').collect(); let (v, extra) = if v.len() == 7 { (&v[..6], v[6].parse::<u8>().ok()? & 15) } else { (&v[..], 0) }; let [kind, wide, round, tint, form, date] = *v else { return None }; let f = |s: &str| s.parse::<f32>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(0., 1.)); Some(Mat { kind: mat::KINDS.iter().position(|k| k.id == kind)? as u8, wide: f(wide)?, round: f(round)?, tint: colour(tint)?, form: form.parse::<u8>().ok()?.min(mat::FORMS.len() as u8 - 1), date: date.parse().ok()?, extra, ..Mat::default() }) }

// мазки через черту: толщина;заплатка;точки
fn wipes_text(w: Wipes) -> String { w.list().iter().map(|s| format!("{};{};{}", s.r, s.seed, s.path.iter().map(|p| format!("{},{}", p[0], p[1])).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join("|") }
fn wipes_read(s: &str) -> Wipes { Wipes::new(s.split('|').filter_map(|s| { let mut p = s.split(';'); let r = p.next()?.parse::<f32>().ok().filter(|v| *v > 0. && *v < 1.)?; let seed = p.next()?.parse().ok()?; let v: Vec<f32> = p.next()?.split(',').map(|v| v.parse::<f32>().ok().filter(|v| v.is_finite())).collect::<Option<_>>()?; let path: Vec<[f32; 2]> = v.as_chunks::<2>().0.to_vec(); (!path.is_empty()).then_some(Stroke { path, r, seed }) }).collect()) }

fn write(r: &Recipe) -> String {
    let (mut r, mut d) = (*r, Recipe::default()); let mut s = String::new(); let mut put = |k: &str, v: String| s += &format!(" {k}={v}");
    for (k, f) in FIELDS.iter().chain(&MORE) { let v = *f(&mut r); if v != *f(&mut d) { put(k, v.to_string()); } }
    for (k, list, f) in &PICKS { let v = *f(&mut r); if v != 0 { put(k, list[v as usize].id.into()); } } if r.lab.look != 0 { put("look", look::LOOKS[r.lab.look as usize].id.into()); } if r.lab.vibe != d.lab.vibe { put("vibe", r.lab.vibe.map(|v| v.to_string()).join(",")); } if r.lab.flaw != d.lab.flaw { put("flaw", (0..r.lab.flaw.len()).filter(|i| r.lab.flaw[*i] > 0.).map(|i| format!("{}:{}", lab::FLAWS[i + 1].id, r.lab.flaw[i])).collect::<Vec<_>>().join("|")); } if r.lab.own_stars() { put("star", r.lab.star.iter().filter(|s| s[2] != 0.).map(|s| format!("{},{},{}", s[0], s[1], s[2])).collect::<Vec<_>>().join("|")); } if r.lab.dose != d.lab.dose { put("dose", r.lab.dose.to_string()); }
    for (i, q) in DIALS.iter().enumerate() { if r.fx[i] != d.fx[i] { put(&format!("fx-{}", q.id), r.fx[i].to_string()); } }
    if r.mute != 0 { put("mute", r.mute.to_string()); } if r.cut.quarter != 0 { put("quarter", r.cut.quarter.to_string()); } if r.cut.flip { put("flip", "1".into()); } if !r.grain { put("grain", "0".into()); }
    if (Mat { notes: d.mat.notes, ..r.mat }) != d.mat { put("mat", mat_text(&r.mat)); } for (i, n) in r.mat.notes.iter().enumerate() { if let Some(n) = n { put(&format!("note{i}"), note_text(n)); } }
    if !r.wipes.is_empty() { put("wipe", wipes_text(r.wipes)); }
    if let Some(l) = r.lens { put("lens", LENSES[l].id.into()); } if r.film != 0 { put("film", FILMS[r.film].id.into()); } if r.paper != 0 { put("paper", PAPERS[r.paper].id.into()); } s
}
fn read(s: &str) -> Recipe {
    let mut r = Recipe::default(); for (k, v) in s.split(' ').filter_map(|p| p.split_once('=')) {
        if let Ok(n) = v.parse::<f32>() && n.is_finite() { if let Some((_, f)) = FIELDS.iter().chain(&MORE).find(|f| f.0 == k) { *f(&mut r) = n; } if let Some(i) = k.strip_prefix("fx-").and_then(|k| DIALS.iter().position(|q| q.id == k)) { r.fx.0[i] = n.clamp(DIALS[i].lo, DIALS[i].hi); } }
        if let Some((_, list, f)) = PICKS.iter().find(|p| p.0 == k) { *f(&mut r) = list.iter().position(|i| i.id == v).unwrap_or(0) as u8; } if k == "look" { r.lab.look = look::LOOKS.iter().position(|l| l.id == v).unwrap_or(0) as u8; } if k == "vibe" { let n: Vec<f32> = v.split(',').filter_map(|v| v.parse::<f32>().ok().filter(|v| v.is_finite())).map(|v| v.clamp(-2., 2.)).collect(); if let Ok(n) = n.try_into() { r.lab.vibe = n; } } if k == "flaw" { for (id, v) in v.split('|').filter_map(|x| x.split_once(':')) { if let (Some(i), Ok(v)) = (lab::FLAWS.iter().skip(1).position(|f| f.id == id), v.parse::<f32>()) && v.is_finite() { r.lab.flaw[i] = v.clamp(0., 1.); } } } if k == "star" { for (to, s) in r.lab.star.iter_mut().zip(v.split('|')) { let n: Vec<f32> = s.split(',').filter_map(|v| v.parse::<f32>().ok().filter(|v| v.is_finite())).collect(); if let [x, y, z] = n[..] { *to = [x.clamp(0., 1.), y.clamp(0., 1.), z.signum()]; } } } if k == "dose" { r.lab.dose = v.parse::<f32>().ok().filter(|v| v.is_finite()).unwrap_or(r.lab.dose); }
        if k == "mat" && let Some(m) = mat_read(v) { r.mat = Mat { notes: r.mat.notes, ..m }; } if let Some(n) = k.strip_prefix("note").and_then(|i| i.parse::<usize>().ok()).and_then(|i| r.mat.notes.get_mut(i)) { *n = note_read(v); }
        if k == "wipe" { r.wipes = wipes_read(v); }
        match k { "mute" => r.mute = v.parse().unwrap_or(0), "quarter" => r.cut.quarter = v.parse::<u8>().unwrap_or(0) % 4, "flip" => r.cut.flip = v == "1", "grain" => r.grain = v != "0", "lens" => r.lens = LENSES.iter().position(|l| l.id == v),
            // подсолнуха больше нет, его место занял Жоли
            "film" if v == "sunflower" => { r.film = FILMS.iter().position(|f| f.id == "joly").unwrap_or(0); r.grain_size = FILMS[r.film].home(); }
            "film" => r.film = FILMS.iter().position(|f| f.id == v).unwrap_or(0), "paper" => r.paper = PAPERS.iter().position(|p| p.id == v).unwrap_or(0), _ => {} }
    }
    // раньше сетки начинались крупнее настоящих; если размер никто не трогал, берём новый
    let f = &FILMS[r.film]; if f.is_mesh() && OLD.iter().any(|um| (um / f.cell - r.grain_size).abs() < 1e-3) { r.grain_size = f.home(); } r
}
const OLD: [f32; 12] = [75., 200., 180., 210., 26., 19.5, 24., 14., 51., 80., 33., 170.];

// ---- свои наборы: строка на набор, имя и рецепт
pub fn sets() -> Vec<(String, Recipe)> { lines("sets").iter().filter_map(|l| l.split_once('\t')).map(|(n, r)| (n.into(), read(r))).collect() }
pub fn put_sets(v: &[(String, Recipe)]) -> bool { store("sets", v.iter().map(|(n, r)| format!("{}\t{}\n", n.replace(['\t', '\n', '\r'], " "), write(r).trim_start())).collect()) }

// ---- снимок: по файлу на каждый
fn text(path: &str, k: &Kept) -> String {
    let mut s = format!("urd 1\npath {path}\nmark {}\nready {}\nnow {}\n", mark_text(k.mark), k.ready as u8, k.tale.now);
    let n = |i: Option<usize>| i.map_or("-".into(), |i| i.to_string()); for (up, next, r) in k.tale.links() { s += &format!("{} {}{}\n", n(up), n(next), write(r)); } s
}
fn parse(s: &str) -> Option<(PathBuf, Kept)> {
    let mut l = s.lines(); if l.next()? != "urd 1" { return None; } let mut head = |k: &str| l.next()?.strip_prefix(k)?.strip_prefix(' '); let path = PathBuf::from(head("path")?); let mark = mark_read(head("mark")?)?; let ready = head("ready")? == "1"; let now = head("now")?.parse().ok()?;
    let mut v = vec![]; for x in l { let mut p = x.splitn(3, ' '); let mut n = || -> Option<Option<usize>> { let t = p.next()?; if t == "-" { Some(None) } else { t.parse().ok().map(Some) } }; let (up, next) = (n()?, n()?); v.push((up, next, read(p.next().unwrap_or("")))); }
    Some((path, Kept { tale: History::link(v, now)?, ready, mark }))
}
fn file(path: &str) -> String { format!("edits/{:016x}", mix(SEED, path.as_bytes())) }
/// Запоминает снимок. Возвращает, получилось ли
pub fn put(path: &Path, k: &Kept) -> bool { plain(path).is_some_and(|p| store(&file(p), text(p, k))) }
/// Все снимки, у которых есть история
pub fn all() -> HashMap<PathBuf, Kept> { skin::place("edits").and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten().filter(|e| e.path().extension().is_none()).filter_map(|e| parse(&std::fs::read_to_string(e.path()).ok()?)).collect() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sunflower_becomes_joly() { let r = read("size=5 film=sunflower"); assert_eq!(FILMS[r.film].id, "joly"); assert_eq!(r.grain_size, 1.); }
    #[test]
    fn comes_back_the_same() {
        let mut r = Recipe::default(); for (i, (_, f)) in FIELDS.iter().chain(&MORE).enumerate() { *f(&mut r) = 0.1 + i as f32 / 7.; } for (i, d) in DIALS.iter().enumerate() { r.fx.0[i] = d.lo + (d.hi - d.lo) / 3.; }
        for (k, (_, list, f)) in PICKS.iter().enumerate() { *f(&mut r) = (list.len() - 1 - k.min(3)) as u8; } r.lab.look = 1; r.lab.vibe = std::array::from_fn(|i| i as f32 / 11.); r.lab.dose = 0.3; r.lab.flaw[2] = 0.5; r.lab.flaw[10] = 0.25; r.lab.star[0] = [0.25, 0.5, 1.]; r.lab.star[1] = [0.1, 0.9, -1.]; r.mute = 5; r.cut.quarter = 3; r.cut.flip = true; r.grain = false; r.lens = Some(LENSES.len() - 1); r.film = FILMS.len() - 1; r.paper = PAPERS.len() - 1; r.mat = Mat { kind: 3, wide: 0.7, round: 0.2, tint: [1, 200, 30], form: 2, extra: 9, card: 0, rim: 0, date: 1_700_000_000, notes: [None, Some({ let mut n = Note::new("Лето; 2019 = да", [0.3, 0.9], 0.07, 2, [9, 8, 7]); n.turn = -12.5; n.tool = 3; n }), None, None] }; r.wipes = Wipes::new(vec![Stroke { path: vec![[0.1234, 0.5], [0.2, 0.61]], r: 0.0123, seed: 2 }, Stroke { path: vec![[0.9, 0.3]], r: 0.004, seed: 0 }]); assert_eq!(read(&write(&r)), r); assert_eq!(read(&write(&Recipe::default())), Recipe::default());
        let mut t = History::new(Recipe::default()); let a = Recipe { ev: 0.5, ..Recipe::default() }; t.note(&a, 1.); t.note(&Recipe { film: 2, ..a }, 5.); t.go(1); t.note(&Recipe { film: 3, ..a }, 9.); t.go(1); // ветка вбок, стоим не на конце
        let k = Kept { tale: t, ready: true, mark: (7, 9) }; let s = text("/а б/в.jpg", &k); let (p, b) = parse(&s).unwrap(); assert_eq!((p.to_str().unwrap(), b.ready, b.mark, b.tale.now, b.tale.nodes.len()), ("/а б/в.jpg", true, (7, 9), 1, 4)); assert_eq!(text("/а б/в.jpg", &b), s);
        for (x, y) in k.tale.nodes.iter().zip(&b.tale.nodes) { assert_eq!((x.recipe, &x.name), (y.recipe, &y.name)); } assert_eq!(k.tale.forth(), b.tale.forth()); let rows = |t: &History| t.rows().iter().map(|r| (r.node, r.lane, r.from)).collect::<Vec<_>>(); assert_eq!(rows(&k.tale), rows(&b.tale));
        // испорченная запись не роняет программу
        for i in (0..s.len()).filter(|i| s.is_char_boundary(*i)) { let _ = parse(&s[..i]); } assert!(parse(&s.replace("now 1", "now 9")).is_none());
    }
}

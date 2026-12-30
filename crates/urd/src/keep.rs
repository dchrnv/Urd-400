//! Память между запусками: правки каждого снимка с историей и место, где остановились. Лежит в настройках программы, снимки не меняются.
use crate::{history::History, skin};
use std::{collections::HashMap, path::{Path, PathBuf}};
use urd_core::{FILMS, LENSES, PAPERS, Recipe, fx::DIALS};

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
const MORE: [Field; 4] = [("slant-x", |r| &mut r.cut.slant[0]), ("slant-y", |r| &mut r.cut.slant[1]), ("edge", |r| &mut r.edge), ("tilt", |r| &mut r.tilt)];

fn write(r: &Recipe) -> String {
    let (mut r, mut d) = (*r, Recipe::default()); let mut s = String::new(); let mut put = |k: &str, v: String| s += &format!(" {k}={v}");
    for (k, f) in FIELDS.iter().chain(&MORE) { let v = *f(&mut r); if v != *f(&mut d) { put(k, v.to_string()); } }
    for (i, q) in DIALS.iter().enumerate() { if r.fx[i] != d.fx[i] { put(&format!("fx-{}", q.id), r.fx[i].to_string()); } }
    if r.mute != 0 { put("mute", r.mute.to_string()); } if r.cut.quarter != 0 { put("quarter", r.cut.quarter.to_string()); } if r.cut.flip { put("flip", "1".into()); } if !r.grain { put("grain", "0".into()); }
    if let Some(l) = r.lens { put("lens", LENSES[l].id.into()); } if r.film != 0 { put("film", FILMS[r.film].id.into()); } if r.paper != 0 { put("paper", PAPERS[r.paper].id.into()); } s
}
fn read(s: &str) -> Recipe {
    let mut r = Recipe::default(); for (k, v) in s.split(' ').filter_map(|p| p.split_once('=')) {
        if let Ok(n) = v.parse::<f32>() && n.is_finite() { if let Some((_, f)) = FIELDS.iter().chain(&MORE).find(|f| f.0 == k) { *f(&mut r) = n; } if let Some(i) = k.strip_prefix("fx-").and_then(|k| DIALS.iter().position(|q| q.id == k)) { r.fx.0[i] = n.clamp(DIALS[i].lo, DIALS[i].hi); } }
        match k { "mute" => r.mute = v.parse().unwrap_or(0), "quarter" => r.cut.quarter = v.parse::<u8>().unwrap_or(0) % 4, "flip" => r.cut.flip = v == "1", "grain" => r.grain = v != "0", "lens" => r.lens = LENSES.iter().position(|l| l.id == v), "film" => r.film = FILMS.iter().position(|f| f.id == v).unwrap_or(0), "paper" => r.paper = PAPERS.iter().position(|p| p.id == v).unwrap_or(0), _ => {} }
    } r
}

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
    fn comes_back_the_same() {
        let mut r = Recipe::default(); for (i, (_, f)) in FIELDS.iter().chain(&MORE).enumerate() { *f(&mut r) = 0.1 + i as f32 / 7.; } for (i, d) in DIALS.iter().enumerate() { r.fx.0[i] = d.lo + (d.hi - d.lo) / 3.; }
        r.mute = 5; r.cut.quarter = 3; r.cut.flip = true; r.grain = false; r.lens = Some(LENSES.len() - 1); r.film = FILMS.len() - 1; r.paper = PAPERS.len() - 1; assert_eq!(read(&write(&r)), r); assert_eq!(read(&write(&Recipe::default())), Recipe::default());
        let mut t = History::new(Recipe::default()); let a = Recipe { ev: 0.5, ..Recipe::default() }; t.note(&a, 1.); t.note(&Recipe { film: 2, ..a }, 5.); t.go(1); t.note(&Recipe { film: 3, ..a }, 9.); t.go(1); // ветка вбок, стоим не на конце
        let k = Kept { tale: t, ready: true, mark: (7, 9) }; let s = text("/а б/в.jpg", &k); let (p, b) = parse(&s).unwrap(); assert_eq!((p.to_str().unwrap(), b.ready, b.mark, b.tale.now, b.tale.nodes.len()), ("/а б/в.jpg", true, (7, 9), 1, 4)); assert_eq!(text("/а б/в.jpg", &b), s);
        for (x, y) in k.tale.nodes.iter().zip(&b.tale.nodes) { assert_eq!((x.recipe, &x.name), (y.recipe, &y.name)); } assert_eq!(k.tale.forth(), b.tale.forth()); let rows = |t: &History| t.rows().iter().map(|r| (r.node, r.lane, r.from)).collect::<Vec<_>>(); assert_eq!(rows(&k.tale), rows(&b.tale));
        // испорченная запись не роняет программу
        for i in (0..s.len()).filter(|i| s.is_char_boundary(*i)) { let _ = parse(&s[..i]); } assert!(parse(&s.replace("now 1", "now 9")).is_none());
    }
}

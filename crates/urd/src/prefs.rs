//! Настройки программы: вид окна, куда и как сохранять, с чего начинать. Шкурка лежит отдельно, в `skin`.
use crate::{icons, keep, skin};
use std::path::PathBuf;

/// Размер окна: во сколько раз меньше или крупнее чертежа
pub const SIZES: [(&str, f32); 4] = [("Мелкий", 0.68), ("Обычный", 0.76), ("Крупный", 0.88), ("Очень крупный", 1.)];
pub const BENCHES: [(&str, Option<u8>); 4] = [("Как шкурка", None), ("Чёрный", Some(0)), ("Серый", Some(119)), ("Белый", Some(255))];
pub const WHERE: [&str; 3] = ["Спрашивать", "Рядом со снимком", "В свою папку"];
pub const NAMES: [&str; 3] = ["Снимок и плёнка", "Снимок и Urd", "Как у снимка"];
pub const STARTS: [&str; 3] = ["Где остановился", "Сетка снимков", "Примеры"];

#[derive(Clone, PartialEq, Debug)]
pub struct Prefs {
    pub size: usize, pub icons: usize, pub names: bool, pub font: usize, pub bench: usize,
    /// куда сохранять, своя папка, как назвать, вид файла, качество JPEG, во сколько раз меньше, копия для ленты
    pub to: usize, pub folder: Option<PathBuf>, pub title: usize, pub kind: usize, pub quality: u8, pub shrink: usize, pub feed: bool,
    pub start: usize, pub hints: bool, pub wheel: bool,
}
impl Default for Prefs { fn default() -> Self { Self { size: 1, icons: 0, names: true, font: 0, bench: 0, to: 0, folder: None, title: 0, kind: 0, quality: 95, shrink: 0, feed: false, start: 0, hints: true, wheel: false } } }

impl Prefs {
    fn text(&self) -> String {
        let n = |b: bool| b as usize; let list = [("size", self.size), ("icons", self.icons), ("names", n(self.names)), ("font", self.font), ("bench", self.bench), ("to", self.to), ("title", self.title), ("kind", self.kind), ("quality", self.quality as usize), ("shrink", self.shrink), ("feed", n(self.feed)), ("start", self.start), ("hints", n(self.hints)), ("wheel", n(self.wheel))];
        let mut s: String = list.iter().map(|(k, v)| format!("{k}={v}\n")).collect(); if let Some(f) = self.folder.as_deref().and_then(keep::plain) { s += &format!("folder={f}\n"); } s
    }
    /// Чего не понял, оставляет как было задумано
    fn parse(lines: impl Iterator<Item = impl AsRef<str>>) -> Self {
        let mut p = Self::default();
        for l in lines { let Some((k, v)) = l.as_ref().split_once('=') else { continue }; if k == "folder" { p.folder = (!v.is_empty()).then(|| PathBuf::from(v)); continue; } let Ok(v) = v.trim().parse::<usize>() else { continue };
            let put = |to: &mut usize, n: usize| if v < n { *to = v; }; match k { "size" => put(&mut p.size, SIZES.len()), "icons" => put(&mut p.icons, icons::STYLES.len()), "names" => p.names = v == 1, "font" => put(&mut p.font, skin::FONTS.len()), "bench" => put(&mut p.bench, BENCHES.len()), "to" => put(&mut p.to, WHERE.len()), "title" => put(&mut p.title, NAMES.len()), "kind" => put(&mut p.kind, 3), "quality" => p.quality = v.clamp(60, 100) as u8, "shrink" => put(&mut p.shrink, 3), "feed" => p.feed = v == 1, "start" => put(&mut p.start, STARTS.len()), "hints" => p.hints = v == 1, "wheel" => p.wheel = v == 1, _ => {} } }
        p
    }
    pub fn load() -> Self { Self::parse(keep::lines("settings").into_iter()) }
    pub fn store(&self) -> bool { keep::store("settings", self.text()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn come_back_the_same() {
        let p = Prefs { size: 3, icons: 5, names: false, font: 2, bench: 3, to: 2, folder: Some("/tmp/Мои снимки = лучшие".into()), title: 2, kind: 1, quality: 80, shrink: 2, feed: true, start: 2, hints: false, wheel: true };
        assert_eq!(Prefs::parse(p.text().lines()), p); assert_eq!(Prefs::parse(Prefs::default().text().lines()), Prefs::default());
    }
    #[test]
    fn nonsense_is_ignored() { assert_eq!(Prefs::parse("size=99\nicons=-1\nхлам\nquality=5".lines()), Prefs { quality: 60, ..Prefs::default() }); }
}

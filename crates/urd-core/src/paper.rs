//! Отпечатки: бумага и старинные способы. Как выглядит материал, написано в `shaders/print.wgsl`, номер там тот же, что в этом списке.

pub struct Paper {
    pub id: &'static str, pub name: &'static str, pub note: &'static str,
    /// светочувствительный слой не видит красного: кожа темнее, небо белое
    pub blind: bool,
    /// во сколько раз зерно мельче плёночного
    pub fine: f32,
}
const fn p(id: &'static str, name: &'static str, note: &'static str, blind: bool, fine: f32) -> Paper { Paper { id, name, note, blind, fine } }

pub static PAPERS: [Paper; 13] = [
    p("none", "Без отпечатка", "снимок без бумаги и материала", false, 1.),
    p("matte", "Матовая", "мягче чёрный, видна бумага", false, 1.),
    p("cyan", "Цианотипия", "1842: берлинская лазурь, печать на солнце", false, 1.),
    p("calotype", "Калотип", "1841: негатив на бумаге, видны волокна", true, 0.8),
    p("daguerre", "Дагеротип", "1839: серебряное зеркало; повернёшь, и позитив станет негативом", true, 0.3),
    p("albumen", "Альбумин", "1850: коричневый, с лёгким блеском", false, 1.),
    p("ambro", "Амбротип", "1851: бледный негатив на стекле, под ним чёрное", true, 0.35),
    p("tin", "Ферротип", "1853: чёрное железо, ярмарочный портрет", true, 0.45),
    p("plate", "Сухая пластинка", "1871: стекло с отставшим краем и трещинами", true, 0.7),
    p("platinum", "Платина", "1873: матовая, с очень длинной шкалой серого", false, 1.),
    p("gum", "Гуммиарабик", "около 1900: почти живопись, видны мазки", false, 1.),
    p("oro", "Оротон", "1910-е: стекло, а за ним золото", false, 0.7),
    p("three", "Прокудин-Горский", "1900-е: три пластинки подряд через цветные стёкла", false, 0.7),
];
pub(crate) const THREE: usize = 12;
/// Наклонить можно только зеркало
pub const MIRROR: usize = 4;
/// Что видит старая эмульсия
pub(crate) const BLUE: [f32; 3] = [0.04, 0.30, 0.66];

impl Paper {
    pub fn textured(&self) -> bool { !matches!(self.id, "none" | "three") }
    pub fn ages(&self) -> bool { !matches!(self.id, "none" | "matte" | "platinum" | "gum") }
    pub fn edged(&self) -> bool { matches!(self.id, "cyan" | "ambro" | "tin" | "plate" | "platinum" | "gum") }
}

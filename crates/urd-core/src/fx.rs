//! Ручки сцены, кроме света и цвета: цвета по отдельности, тонировка, детали, коррекция объектива, эффекты.
//! Все они лежат одним списком: по нему окно рисует ползунки, история называет правки, а движок берёт числа.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Show { Signed, Part, Degree, Raw, Choice }
pub struct Dial { pub id: &'static str, pub group: &'static str, pub name: &'static str, pub lo: f32, pub hi: f32, pub home: f32, pub show: Show }
const fn d(id: &'static str, group: &'static str, name: &'static str, lo: f32, hi: f32, home: f32, show: Show) -> Dial { Dial { id, group, name, lo, hi, home, show } }

pub const MANY: usize = 66;
pub static DIALS: [Dial; MANY] = [
    d("red-hue", "Красный", "тон", -1.0, 1.0, 0.0, Show::Signed),
    d("red-sat", "Красный", "насыщенность", -1.0, 1.0, 0.0, Show::Signed),
    d("red-lum", "Красный", "яркость", -1.0, 1.0, 0.0, Show::Signed),
    d("orange-hue", "Оранжевый", "тон", -1.0, 1.0, 0.0, Show::Signed),
    d("orange-sat", "Оранжевый", "насыщенность", -1.0, 1.0, 0.0, Show::Signed),
    d("orange-lum", "Оранжевый", "яркость", -1.0, 1.0, 0.0, Show::Signed),
    d("yellow-hue", "Жёлтый", "тон", -1.0, 1.0, 0.0, Show::Signed),
    d("yellow-sat", "Жёлтый", "насыщенность", -1.0, 1.0, 0.0, Show::Signed),
    d("yellow-lum", "Жёлтый", "яркость", -1.0, 1.0, 0.0, Show::Signed),
    d("green-hue", "Зелёный", "тон", -1.0, 1.0, 0.0, Show::Signed),
    d("green-sat", "Зелёный", "насыщенность", -1.0, 1.0, 0.0, Show::Signed),
    d("green-lum", "Зелёный", "яркость", -1.0, 1.0, 0.0, Show::Signed),
    d("aqua-hue", "Бирюзовый", "тон", -1.0, 1.0, 0.0, Show::Signed),
    d("aqua-sat", "Бирюзовый", "насыщенность", -1.0, 1.0, 0.0, Show::Signed),
    d("aqua-lum", "Бирюзовый", "яркость", -1.0, 1.0, 0.0, Show::Signed),
    d("blue-hue", "Синий", "тон", -1.0, 1.0, 0.0, Show::Signed),
    d("blue-sat", "Синий", "насыщенность", -1.0, 1.0, 0.0, Show::Signed),
    d("blue-lum", "Синий", "яркость", -1.0, 1.0, 0.0, Show::Signed),
    d("violet-hue", "Фиолетовый", "тон", -1.0, 1.0, 0.0, Show::Signed),
    d("violet-sat", "Фиолетовый", "насыщенность", -1.0, 1.0, 0.0, Show::Signed),
    d("violet-lum", "Фиолетовый", "яркость", -1.0, 1.0, 0.0, Show::Signed),
    d("magenta-hue", "Пурпурный", "тон", -1.0, 1.0, 0.0, Show::Signed),
    d("magenta-sat", "Пурпурный", "насыщенность", -1.0, 1.0, 0.0, Show::Signed),
    d("magenta-lum", "Пурпурный", "яркость", -1.0, 1.0, 0.0, Show::Signed),
    d("shade-hue", "Тени", "Цвет", 0.0, 360.0, 220.0, Show::Degree),
    d("shade-sat", "Тени", "Сила", 0.0, 1.0, 0.0, Show::Part),
    d("mid-hue", "Средние", "Цвет", 0.0, 360.0, 30.0, Show::Degree),
    d("mid-sat", "Средние", "Сила", 0.0, 1.0, 0.0, Show::Part),
    d("bright-hue", "Света", "Цвет", 0.0, 360.0, 45.0, Show::Degree),
    d("bright-sat", "Света", "Сила", 0.0, 1.0, 0.0, Show::Part),
    d("balance", "", "Баланс", -1.0, 1.0, 0.0, Show::Signed),
    d("texture", "", "Текстура", -1.0, 1.0, 0.0, Show::Signed),
    d("clarity", "", "Чёткость", -1.0, 1.0, 0.0, Show::Signed),
    d("haze", "", "Убрать дымку", -1.0, 1.0, 0.0, Show::Signed),
    d("sharp", "Резкость", "Сила", 0.0, 1.0, 0.0, Show::Part),
    d("radius", "Резкость", "Радиус", 0.5, 3.0, 1.0, Show::Raw),
    d("fine", "Резкость", "Детали", 0.0, 1.0, 0.25, Show::Part),
    d("mask", "Резкость", "По контурам", 0.0, 1.0, 0.0, Show::Part),
    d("noise", "Шум", "Яркость", 0.0, 1.0, 0.0, Show::Part),
    d("noise-color", "Шум", "Цвет", 0.0, 1.0, 0.0, Show::Part),
    d("bend", "Искажения", "Дисторсия", -1.0, 1.0, 0.0, Show::Signed),
    d("corner", "Искажения", "Свет по углам", -1.0, 1.0, 0.0, Show::Signed),
    d("purple", "Убрать кайму", "Пурпурная", 0.0, 1.0, 0.0, Show::Part),
    d("green", "Убрать кайму", "Зелёная", 0.0, 1.0, 0.0, Show::Part),
    d("vig", "Виньетка", "Сила", -1.0, 1.0, 0.0, Show::Signed),
    d("vig-mid", "Виньетка", "Середина", 0.0, 1.0, 0.5, Show::Part),
    d("vig-round", "Виньетка", "Округлость", -1.0, 1.0, 0.0, Show::Signed),
    d("vig-feather", "Виньетка", "Растушёвка", 0.0, 1.0, 0.5, Show::Part),
    d("fringe", "Оптика", "Цветная кайма", -1.0, 1.0, 0.0, Show::Signed),
    d("halo", "Оптика", "Ореол", 0.0, 1.0, 0.0, Show::Part),
    d("shine", "Оптика", "Сияние", 0.0, 1.0, 0.0, Show::Part),
    d("diffuse", "Оптика", "Рассеивание", 0.0, 1.0, 0.0, Show::Part),
    d("glow", "Оптика", "Свечение", 0.0, 1.0, 0.0, Show::Part),
    d("dust", "Старение плёнки", "Пыль", 0.0, 1.0, 0.0, Show::Part),
    d("scratch", "Старение плёнки", "Царапины", 0.0, 1.0, 0.0, Show::Part),
    d("leak", "Засветка", "Сила", 0.0, 1.0, 0.0, Show::Part),
    d("leak-form", "Засветка", "Форма", 0.0, 5.0, 0.0, Show::Choice),
    d("leak-angle", "Засветка", "Угол", 0.0, 360.0, 0.0, Show::Degree),
    d("leak-blend", "Засветка", "Наложение", 0.0, 2.0, 0.0, Show::Choice),
    d("tilt", "Размытие", "Тилт-шифт", 0.0, 1.0, 0.0, Show::Part),
    d("tilt-line", "Размытие", "Линия фокуса", 0.0, 1.0, 0.5, Show::Part),
    d("tilt-band", "Размытие", "Полоса фокуса", 0.0, 1.0, 0.3, Show::Part),
    d("tilt-angle", "Размытие", "Угол полосы", -90.0, 90.0, 0.0, Show::Degree),
    d("smear", "Размытие", "Смаз", 0.0, 1.0, 0.0, Show::Part),
    d("smear-angle", "Размытие", "Угол смаза", -90.0, 90.0, 0.0, Show::Degree),
    d("seed", "Засветка", "Узор", 0.0, 999.0, 0.0, Show::Choice),
];
pub const HUES: usize = 0; pub const TONING: usize = 24; pub const BALANCE: usize = 30; pub const TEXTURE: usize = 31; pub const CLARITY: usize = 32; pub const HAZE: usize = 33; pub const SHARP: usize = 34; pub const RADIUS: usize = 35; pub const FINE: usize = 36; pub const MASK: usize = 37; pub const NOISE: usize = 38; pub const NOISE_COLOR: usize = 39; pub const BEND: usize = 40; pub const CORNER: usize = 41; pub const PURPLE: usize = 42; pub const GREEN: usize = 43; pub const VIG: usize = 44; pub const FRINGE: usize = 48; pub const HALO: usize = 49; pub const SHINE: usize = 50; pub const DIFFUSE: usize = 51; pub const GLOW: usize = 52; pub const DUST: usize = 53; pub const SCRATCH: usize = 54; pub const LEAK: usize = 55; pub const LEAK_FORM: usize = 56; pub const LEAK_ANGLE: usize = 57; pub const LEAK_BLEND: usize = 58; pub const TILT: usize = 59; pub const SMEAR: usize = 63; pub const SMEAR_ANGLE: usize = 64; pub const SEED: usize = 65;

pub const FORMS: [&str; 6] = ["Край", "Угол", "Призма", "Блик", "Длинный", "Двойной"];
pub const BLENDS: [&str; 3] = ["Экран", "Добавить", "Мягкий свет"];
/// Разделы: номер, название, откуда и докуда в списке
pub static SECTIONS: [(u32, &str, usize, usize); 5] = [(6, "Цвета по отдельности", HUES, TONING), (7, "Тонировка", TONING, TEXTURE), (8, "Детали", TEXTURE, BEND), (9, "Коррекция объектива", BEND, VIG), (10, "Эффекты", VIG, MANY)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Fx(pub [f32; MANY]);
impl Default for Fx { fn default() -> Self { let mut v = [0.; MANY]; let mut i = 0; while i < MANY { v[i] = DIALS[i].home; i += 1; } Fx(v) } }
impl std::ops::Index<usize> for Fx { type Output = f32; fn index(&self, i: usize) -> &f32 { &self.0[i] } }
impl Fx {
    /// Тронуто ли что-нибудь с `a` до `b`
    pub fn touched(&self, a: usize, b: usize) -> bool { (a..b).any(|i| self.0[i] != DIALS[i].home) }
    pub fn reset(&mut self, a: usize, b: usize) { for i in a..b { self.0[i] = DIALS[i].home; } }
}

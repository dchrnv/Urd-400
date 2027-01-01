//! Ручки сцены, кроме света и цвета: цвета по отдельности, тонировка, детали, коррекция объектива, эффекты.
//! Все они лежат одним списком: по нему окно рисует ползунки, история называет правки, а движок берёт числа.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Show { Signed, Part, Degree, Raw, Choice }
pub struct Dial { pub id: &'static str, pub group: &'static str, pub name: &'static str, pub lo: f32, pub hi: f32, pub home: f32, pub show: Show }
const fn d(id: &'static str, group: &'static str, name: &'static str, lo: f32, hi: f32, home: f32, show: Show) -> Dial { Dial { id, group, name, lo, hi, home, show } }

pub const MANY: usize = 88;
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
    d("near", "Ближнее", "Свет", -1.0, 1.0, 0.0, Show::Signed),
    d("near-warm", "Ближнее", "Тепло", -1.0, 1.0, 0.0, Show::Signed),
    d("mid", "Середина", "Свет", -1.0, 1.0, 0.0, Show::Signed),
    d("mid-warm", "Середина", "Тепло", -1.0, 1.0, 0.0, Show::Signed),
    d("far", "Даль", "Свет", -1.0, 1.0, 0.0, Show::Signed),
    d("far-warm", "Даль", "Тепло", -1.0, 1.0, 0.0, Show::Signed),
    d("man", "Человек", "Свет", -1.0, 1.0, 0.0, Show::Signed),
    d("man-warm", "Человек", "Тепло", -1.0, 1.0, 0.0, Show::Signed),
    d("edge-near", "Границы слоёв", "Ближнее от", 0.0, 1.0, 0.66, Show::Part),
    d("edge-far", "Границы слоёв", "Даль до", 0.0, 1.0, 0.34, Show::Part),
    d("lamp", "Лампа", "Сила", -1.0, 1.0, 0.0, Show::Signed),
    d("lamp-warm", "Лампа", "Тепло", -1.0, 1.0, 0.4, Show::Signed),
    d("lamp-deep", "Лампа", "Глубина", 0.0, 1.0, 0.6, Show::Part),
    d("lamp-wide", "Лампа", "Размах", 0.0, 1.0, 0.4, Show::Part),
    d("lamp-form", "Лампа", "Рельеф", 0.0, 1.0, 0.6, Show::Part),
    d("lamp-shade", "Лампа", "Тени", 0.0, 1.0, 0.5, Show::Part),
    d("lamp-air", "Лампа", "Воздух", 0.0, 1.0, 0.0, Show::Part),
    d("lamp-x", "Лампа", "Место", 0.0, 1.0, 0.5, Show::Part),
    d("lamp-y", "Лампа", "Место", 0.0, 1.0, 0.4, Show::Part),
    d("peek", "", "Показать слои", 0.0, 1.0, 0.0, Show::Part),
    d("sky", "Небо", "Свет", -1.0, 1.0, 0.0, Show::Signed),
    d("sky-warm", "Небо", "Тепло", -1.0, 1.0, 0.0, Show::Signed),
];
pub const HUES: usize = 0; pub const TONING: usize = 24; pub const BALANCE: usize = 30; pub const TEXTURE: usize = 31; pub const CLARITY: usize = 32; pub const HAZE: usize = 33; pub const SHARP: usize = 34; pub const RADIUS: usize = 35; pub const FINE: usize = 36; pub const MASK: usize = 37; pub const NOISE: usize = 38; pub const NOISE_COLOR: usize = 39; pub const BEND: usize = 40; pub const CORNER: usize = 41; pub const PURPLE: usize = 42; pub const GREEN: usize = 43; pub const VIG: usize = 44; pub const FRINGE: usize = 48; pub const HALO: usize = 49; pub const SHINE: usize = 50; pub const DIFFUSE: usize = 51; pub const GLOW: usize = 52; pub const DUST: usize = 53; pub const SCRATCH: usize = 54; pub const LEAK: usize = 55; pub const LEAK_FORM: usize = 56; pub const LEAK_ANGLE: usize = 57; pub const LEAK_BLEND: usize = 58; pub const TILT: usize = 59; pub const SMEAR: usize = 63; pub const SMEAR_ANGLE: usize = 64; pub const SEED: usize = 65; pub const LAYERS: usize = 66; pub const EDGES: usize = 74; pub const LAMP: usize = 76; pub const LAMP_DEEP: usize = 78; pub const LAMP_X: usize = 83; pub const PEEK: usize = 85; pub const SKY: usize = 86;

pub const FORMS: [&str; 6] = ["Край", "Угол", "Призма", "Блик", "Длинный", "Двойной"];
pub const BLENDS: [&str; 3] = ["Экран", "Добавить", "Мягкий свет"];
/// Готовый свет: с чего начать. Лампа встаёт рядом с тем, на что наведено
pub const MOODS: [&str; 6] = ["Закат вдали", "Из темноты", "Ночь", "Фонарь", "Прохлада", "Свет империи"];
pub fn mood(f: &mut Fx, i: usize, at: [f32; 3]) {
    f.reset(LAYERS, MANY); let set: &[(usize, f32)] = match i { 0 => &[(0, -0.35), (1, -0.25), (4, 0.3), (5, 0.7), (3, 0.3), (20, -0.15), (21, 0.6)], 1 => &[(0, -0.5), (2, -0.8), (4, -1.), (6, 0.45), (7, 0.15), (20, -0.8)], 2 => &[(0, -0.8), (1, -0.5), (2, -0.9), (3, -0.55), (4, -1.), (5, -0.65), (20, -1.), (21, -0.5), (10, 1.), (11, 0.75), (16, 0.25)], 3 => &[(10, 0.7), (11, 0.6), (16, 0.35)], 5 => &[(0, -1.), (1, -0.45), (2, -1.), (3, -0.45), (4, -1.), (5, -0.45), (20, 0.05), (10, 0.8), (11, 0.8), (13, 0.25), (16, 0.2)], _ => &[(1, 0.3), (3, -0.1), (5, -0.55), (4, 0.15), (21, -0.3)] };
    for (k, v) in set { f.0[LAYERS + k] = *v; } if f.0[LAMP] != 0. { f.0[LAMP_X] = if at[0] > 0.5 { at[0] - 0.2 } else { at[0] + 0.2 }; f.0[LAMP_X + 1] = at[1].clamp(0.1, 0.9); f.0[LAMP_DEEP] = (at[2] + 0.05).min(1.); }
}
/// Разделы: номер, название, откуда и докуда в списке
pub static SECTIONS: [(u32, &str, usize, usize); 6] = [(11, "Глубина света", LAYERS, MANY), (6, "Цвета по отдельности", HUES, TONING), (7, "Тонировка", TONING, TEXTURE), (8, "Детали", TEXTURE, BEND), (9, "Коррекция объектива", BEND, VIG), (10, "Эффекты", VIG, LAYERS)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Fx(pub [f32; MANY]);
impl Default for Fx { fn default() -> Self { let mut v = [0.; MANY]; let mut i = 0; while i < MANY { v[i] = DIALS[i].home; i += 1; } Fx(v) } }
impl std::ops::Index<usize> for Fx { type Output = f32; fn index(&self, i: usize) -> &f32 { &self.0[i] } }
impl Fx {
    /// Тронуто ли что-нибудь с `a` до `b`
    pub fn touched(&self, a: usize, b: usize) -> bool { (a..b).any(|i| self.0[i] != DIALS[i].home) }
    /// Работают ли слои или лампа
    pub fn layered(&self) -> bool { self.0[LAYERS..EDGES].iter().any(|v| *v != 0.) || self.0[LAMP] != 0. || self.0[SKY] != 0. || self.0[SKY + 1] != 0. || self.0[PEEK] != 0. }
    /// Нужна ли сцене карта глубины
    pub fn deep(&self) -> bool { self.0[HAZE] != 0. || self.layered() }
    pub fn reset(&mut self, a: usize, b: usize) { for i in a..b { self.0[i] = DIALS[i].home; } }
}

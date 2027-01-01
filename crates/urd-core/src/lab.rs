//! Всё, что между снимком и отпечатком и чего раньше не было: светофильтры, форматы, проявка, приёмы, бумага, наборы.
//! У каждого пункта отметка, насколько он сделан. Списки здесь же служат картой работы: `urd --карта`.
use crate::{FILMS, GLASS, KINDS, LENSES, Mat, PAPERS, Recipe, Film, film::Crystal};

/// Насколько пункт сделан
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage { /// работает, как задумано
    Done, /// действует, но приблизительно: числа подобраны на глаз
    Draft, /// только место: на снимок пока не действует
    Stub }
impl Stage { pub fn name(self) -> &'static str { match self { Stage::Done => "готово", Stage::Draft => "черновик", Stage::Stub => "заготовка" } } }
use Stage::*;

/// Пункт списка; `k`: числа, смысл которых знает тот, кто список читает
pub struct Item { pub id: &'static str, pub name: &'static str, pub note: &'static str, pub group: u8, pub stage: Stage, pub k: [f32; 4] }
const fn it(group: u8, id: &'static str, name: &'static str, note: &'static str, k: [f32; 4]) -> Item { Item { id, name, note, group, stage: Draft, k } }
const fn none(id: &'static str, name: &'static str, note: &'static str) -> Item { Item { id, name, note, group: 255, stage: Done, k: [0.; 4] } }

// ---- светофильтры: из каждой группы можно взять по одному
pub const FILTER_GROUPS: [&str; 3] = ["Цветные", "Смягчающие", "Градиентные"];
pub static FILTERS: [Item; 17] = [
    none("none", "Без фильтра", ""),
    it(0, "yellow", "Жёлтый", "облака чуть яснее на небе", [1., 0.90, 0.28, 0.]), it(0, "orange", "Оранжевый", "небо плотнее, кожа светлее", [1., 0.58, 0.10, 0.]), it(0, "red", "Красный", "небо почти чёрное", [1., 0.14, 0.05, 0.]), it(0, "green", "Зелёный", "светлая листва, плотные лица", [0.35, 1., 0.30, 0.]), it(0, "blue", "Синий", "дымка гуще, губы темнее", [0.18, 0.42, 1., 0.]), it(0, "amber", "Янтарный", "вечер среди дня", [1., 0.84, 0.60, 0.]),
    // черта мягкости: сколько рассеяно вблизи, сколько вдали, насколько держатся тени
    it(1, "silk", "Чулок", "мелкое свечение вокруг светлого", [0.35, 0.10, 0.4, 0.]), it(1, "white-mist", "Белая дымка", "света плывут, тени бледнеют", [0.30, 0.34, 0., 0.]), it(1, "black-mist", "Чёрная дымка", "света плывут, тени остаются", [0.28, 0.30, 1., 0.]), it(1, "fog", "Туман", "весь воздух светлый", [0.30, 0.62, -0.6, 0.]),
    // цвет верхней половины и мягкость границы
    it(2, "grey-soft", "Серый мягкий", "верх темнее на две ступени", [0.25, 0.25, 0.25, 0.30]), it(2, "grey-hard", "Серый жёсткий", "для ровного горизонта", [0.25, 0.25, 0.25, 0.05]), it(2, "sunset", "Закатный", "верх оранжевый", [0.95, 0.50, 0.26, 0.28]), it(2, "sky", "Голубой", "синева выцветшему небу", [0.42, 0.62, 1., 0.28]), it(2, "tobacco", "Табачный", "бурое небо старой рекламы", [0.70, 0.44, 0.22, 0.24]), it(2, "magenta", "Сиреневый", "сумерки над горизонтом", [0.72, 0.42, 0.78, 0.28]),
];

// ---- форматы: длинная сторона в миллиметрах и отношение сторон
pub static FORMATS: [Item; 12] = [
    Item { stage: Done, ..it(0, "135", "135", "узкая плёнка, 24 на 36", [36., 1.5, 0., 0.]) }, it(0, "half", "Полукадр", "зерно крупнее вдвое", [24., 4. / 3., 0., 0.]), it(0, "xpan", "Панорама 135", "24 на 65", [65., 2.7, 0., 0.]),
    it(0, "645", "6×4,5", "", [56., 4. / 3., 0., 0.]), it(0, "66", "6×6", "", [56., 1., 0., 0.]), it(0, "67", "6×7", "", [70., 1.25, 0., 0.]), it(0, "69", "6×9", "", [84., 1.5, 0., 0.]), it(0, "612", "6×12", "", [112., 2., 0., 0.]),
    it(0, "45", "Лист 4×5", "дюймы", [120., 1.25, 0., 0.]), it(0, "57", "Лист 5×7", "дюймы", [170., 1.4, 0., 0.]), it(0, "810", "Лист 8×10", "дюймы; зерна почти не видно", [245., 1.25, 0., 0.]), it(0, "plate", "Пластина 13×18", "сантиметры", [180., 18. / 13., 0., 0.]),
];

// ---- проявка. Состав подходит не всякой плёнке: `group` это вид плёнки, для которой он годится
pub const KIND_NEG: u8 = 0; pub const KIND_BW: u8 = 1; pub const KIND_SLIDE: u8 = 2; pub const KIND_INSTANT: u8 = 3; pub const KIND_PLATE: u8 = 4; pub const KIND_GRAIN: u8 = 5; pub const KIND_MESH: u8 = 6;
pub const BATH_GROUPS: [&str; 2] = ["Проявитель", "Приёмы"];
// контраст, краевой эффект, зерно, вуаль
pub static BATHS: [Item; 13] = [
    none("none", "Как положено", "обычная проявка этой плёнки"),
    it(KIND_BW, "d76", "D-76", "ровно и предсказуемо", [1., 1., 1., 0.]), it(KIND_BW, "rodinal", "Родинал", "острые края, зерно наружу", [1.06, 1.9, 1.28, 0.]), it(KIND_BW, "fine", "Мелкозернистый", "зерно тоньше, резкость мягче", [0.95, 0.5, 0.74, 0.]), it(KIND_BW, "stand", "Стоячая", "час без движения: мягко, с ореолом по краям", [0.80, 2.8, 1.08, 0.02]),
    it(KIND_NEG, "tank", "Вручную в бачке", "чуть плотнее и теплее, чем машина", [1.05, 1.2, 1.06, 0.01]), it(KIND_NEG, "bleach", "Без отбелки", "серебро осталось: жёстко, цвет тусклый", [1.22, 1.2, 1.3, 0.]), it(KIND_NEG, "cross-neg", "Негатив как слайд", "в чужой проявке: бледно и странно", [0.88, 1., 1.2, 0.03]),
    it(KIND_SLIDE, "e6-tank", "E-6 в бачке", "чуть холоднее лаборатории", [1.03, 1., 1.05, 0.]), it(KIND_SLIDE, "cross", "Слайд как негатив", "кислотный цвет, света вылетают", [1.34, 1.2, 1.3, 0.]),
    it(KIND_PLATE, "iron", "Железный купорос", "классика мокрой пластины", [1., 1., 1., 0.]), it(KIND_PLATE, "pyro", "Пиро", "плотнее света, тёплый тон", [1.12, 1.5, 1., 0.02]), it(KIND_PLATE, "silver", "Усиление серебром", "глубже чёрный", [1.35, 1.1, 1.1, 0.]),
];
pub static TRICKS: [Item; 5] = [
    none("none", "Без приёма", ""), it(1, "solar", "Соляризация", "вспышка во время проявки: света темнеют, по краям тонкая линия", [0.; 4]), it(1, "uneven", "Неравномерная", "полосы и разводы у края кадра", [0.; 4]), it(1, "redscale", "Обратной стороной", "плёнка заряжена наоборот: всё красное", [0.; 4]), it(1, "fogged", "Засвеченная катушка", "свет попал на край рулона", [0.; 4]),
];

// ---- моментальная карточка. Размер снимка и размер карточки, мм; поле сверху в `TOPS`
pub static CARDS: [Item; 11] = [
    none("own", "Своя", "та, в которой эта плёнка продаётся"), none("none", "Без карточки", "только снимок"),
    it(0, "square", "Polaroid", "квадрат с широким полем", [76.8, 78.94, 88.47, 107.52]), it(0, "go", "Polaroid Go", "самая маленькая", [46., 47., 53.9, 66.6]), it(0, "spectra", "Spectra", "1986: вытянута по ширине", [90., 73., 103., 102.]), it(0, "mini", "Instax Mini", "с банковскую карту", [46., 62., 54., 86.]), it(0, "isquare", "Instax Square", "", [62., 62., 72., 86.]), it(0, "wide", "Instax Wide", "двойная", [99., 62., 108., 86.]),
    it(0, "pack", "Отрывная", "поля ровные, по краям следы реагента", [95., 73., 108., 85.]), it(0, "roll", "Катушка 1948", "", [73., 95., 83., 108.]), it(0, "giant", "Гигант 20×24", "полметра шириной, реагент течёт через край", [508., 610., 560., 720.]),
];
const TOPS: [f32; 11] = [0., 0., 6.6, 4.4, 7., 7., 7., 7., 6., 6.5, 46.];
/// Родная карточка плёнки
fn native(film: &str) -> u8 { match film { "mini" | "instabw" => 5, "pola108" | "pack100" | "bw3000" => 8, "roll48" => 9, _ => 2 } }
/// Отрывная ли плёнка: негатив снимают рукой
pub fn peeled(film: &str) -> bool { matches!(film, "pola108" | "pack100" | "bw3000" | "roll48") }
/// Поля карточки слева, сверху, справа, снизу в долях длинной стороны снимка и отношение сторон снимка. `lies`: снимок лежит
pub fn card_shape(card: u8, lies: bool) -> ([f32; 4], f32) {
    let k = &CARDS[card as usize % CARDS.len()].k; let long = k[0].max(k[1]); let (side, top) = ((k[2] - k[0]) / 2. / long, TOPS[card as usize % TOPS.len()] / long); let low = (k[3] - k[1]) / long - top; let r = k[0] / k[1];
    // камеру повернули набок: широкое поле уходит вправо
    if (r - 1.).abs() > 0.08 && lies != (r > 1.) { ([top, side, low, side], 1. / r) } else { ([side, top, side, low], r) }
}
/// Течёт ли реагент на поля
pub fn leaks(card: u8) -> bool { matches!(card, 8..=10) }
/// Цвет полей
pub static RIMS: [Item; 8] = [none("own", "Белая", ""), it(0, "black", "Чёрная", "", [0.055, 0.053, 0.055, 0.]), it(0, "cream", "Слоновая", "", [0.90, 0.855, 0.755, 0.]), it(0, "silver", "Серебро", "", [0.70, 0.705, 0.715, 0.]), it(0, "gold", "Золото", "", [0.735, 0.60, 0.36, 0.]), it(0, "mint", "Мята", "", [0.655, 0.775, 0.715, 0.]), it(0, "rose", "Пыльная роза", "", [0.80, 0.63, 0.615, 0.]), it(0, "blue", "Голубая", "", [0.55, 0.66, 0.765, 0.])];

/// Что пошло не так. Первое число: 0 бывает у любой, 1 только у сплошной, 2 только у отрывной
pub static FLAWS: [Item; 12] = [
    none("none", "Всё по правилам", "13–28 градусов, свежая, на свет не вынимали"),
    it(0, "break", "Реагента не хватило", "паста не дошла до верха: коричневый язык", [1., 0., 0., 0.]), it(0, "dry", "Сухая капсула", "старая кассета: пустые углы и полосы", [0.; 4]), it(0, "blue", "Свет при выходе", "вынули на солнце: синие перья", [1., 0., 0., 0.]), it(0, "bubble", "Пузыри", "воздух в пасте", [0.; 4]),
    it(0, "crystal", "Кристаллы", "влага осталась внутри и съедает снимок", [1., 0., 0., 0.]), it(0, "early", "Рано оторвали", "тёплая муть, чёрного нет", [2., 0., 0., 0.]), it(0, "late", "Передержали", "холоднее и жёстче", [2., 0., 0., 0.]), it(0, "crack", "Трещины", "пересохла и лопнула", [0.; 4]),
    it(0, "xray", "Рентген в аэропорту", "волны вуали", [0.; 4]), it(0, "push", "Палочкой", "водили по мягкой эмульсии, пока не застыла", [1., 0., 0., 0.]), it(0, "sun", "Выцвела на стене", "годы на солнце", [0.; 4]),
];

// ---- бумага: тон листа и его рельеф
pub static SHADES: [Item; 7] = [none("own", "Своя", ""), it(0, "white", "Белая", "", [1., 1., 1., 0.]), it(0, "warm", "Тёплая", "", [1., 0.975, 0.92, 0.]), it(0, "yellow", "Жёлтая", "", [1., 0.95, 0.80, 0.]), it(0, "olive", "Зеленовато-жёлтая", "", [0.97, 0.965, 0.82, 0.]), it(0, "cold", "Холодная", "", [0.95, 0.98, 1., 0.]), it(0, "grey", "Серая", "", [0.89, 0.89, 0.885, 0.])];
pub static WEAVES: [Item; 10] = [none("own", "Своя", ""), it(0, "smooth", "Матовая", "", [0.; 4]), it(0, "fibre", "Волокно", "", [0.; 4]), it(0, "canvas", "Холст", "", [0.; 4]), it(0, "water", "Акварельная", "", [0.; 4]), it(0, "news", "Газетная", "", [0.; 4]), it(0, "silk", "Шёлк", "", [0.; 4]), it(0, "laid", "Верже", "", [0.; 4]), it(0, "japan", "Японская", "", [0.; 4]), it(0, "torchon", "Торшон", "", [0.; 4])];

/// Вкладки шага «Стёкла»: три вида фильтров и старое стекло
pub const SIEVE_GROUPS: [&str; 4] = ["Цветные", "Смягчающие", "Градиентные", "Старое стекло"];
pub const OLD_GLASS: usize = 3;
pub const FILM_GROUPS: [&str; 7] = ["Цветной негатив", "Чёрно-белые", "Слайды", "Моментальные", "Пластины", "Только зерно", "Сетки"];
pub const PAPER_GROUPS: [&str; 8] = ["Старинные", "Чёрно-белые", "Цветные", "Стекло и металл", "Со слайда", "Струйная и офсет", "Экран", "Без бумаги"];
pub const MAT_GROUPS: [&str; 4] = ["Паспарту", "Поля", "С плёнки", "На столе"];

/// Номера стёкол, которые стоят в окне
pub fn glasses() -> impl Iterator<Item = usize> { GLASS.iter().filter_map(|id| LENSES.iter().position(|l| l.id == *id)) }
pub fn paper_group(i: usize) -> u8 { match PAPERS[i].id { "none" => 255, "cyan" | "calotype" | "albumen" | "platinum" | "gum" | "three" | "carbon" | "salt" | "vandyke" | "bromoil" | "gravure" => 0, "baryta" | "flat" | "warm" | "cold" | "lith" => 1, "matte" | "gloss" | "silk" | "metal" => 2, "daguerre" | "ambro" | "tin" | "plate" | "oro" => 3, "ciba" | "reverse" => 4, "inkjet" | "cotton" | "offset" | "news" | "riso" => 5, "crt" | "lcd" | "projector" => 6, _ => 7 } }
pub fn mat_group(i: usize) -> u8 { match KINDS[i].id { "none" => 255, "matt" | "double" | "emboss" | "french" => 0, "plain" | "carrier" | "deckle" => 1, "instant" | "film" | "slide" => 2, _ => 3 } }
/// Плёнки, которые были до этой карты, сверены с пробами; остальные пока набраны на глаз
pub fn film_stage(i: usize) -> Stage { if i < OLD_FILMS { Done } else { Draft } }
pub fn paper_stage(i: usize) -> Stage { if i < OLD_PAPERS { Done } else { Draft } }
pub fn mat_stage(i: usize) -> Stage { if i < OLD_MATS { Done } else { Draft } }
const OLD_FILMS: usize = 14; const OLD_PAPERS: usize = 13; const OLD_MATS: usize = 11;

/// Печати и штрихи вокруг снимка, по биту
pub const EXTRAS: [(&str, &str); 4] = [("След пластины", "вдавленный след печатной формы"), ("Тиснёная линия", "тонкая линия в картоне"), ("Штамп", "круглый штамп мастерской в углу"), ("Льняной стол", "ткань вместо ровного стола")];

/// Сколько огней можно поправить рукой
pub const STARS: usize = 10;

/// Выбранное в лаборатории. Номера это места в списках выше
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lab {
    /// по фильтру на группу, сила каждого, граница градиента сверху вниз и её поворот
    pub filter: [u8; 3], pub power: [f32; 3], pub line: f32, pub lean: f32,
    /// где стеклу видны огни: правки рукой поверх найденных; место и знак, 1 огонь, −1 не огонь
    pub star: [[f32; 3]; STARS],
    /// экспозиция плёнки в ступенях, ореол (1 как у плёнки), просрочка в годах
    pub ev: f32, pub halo: f32, pub stale: f32, pub format: u8,
    /// состав, пуш и пул в ступенях, температура моменталки, приём и его сила
    pub bath: u8, pub push: f32, pub warmth: f32, pub trick: u8, pub dose: f32,
    /// моменталка: карточка, цвет полей, дефекты по силе и случайный узор
    pub card: u8, pub rim: u8, pub flaw: [f32; 11], pub seed: f32,
    /// лук, его сила, настроение и числа, снятые с чужой фотографии
    pub look: u8, pub look_power: f32, pub mood: f32, pub vibe: crate::look::Vibe,
    /// тон листа и его рельеф
    pub shade: u8, pub weave: u8,
}
impl Default for Lab { fn default() -> Self { Lab { filter: [0; 3], power: [1.; 3], line: 0.45, lean: 0., star: [[0.; 3]; STARS], ev: 0., halo: 1., stale: 0., format: 0, bath: 0, push: 0., warmth: 0., trick: 0, dose: 0.7, card: 0, rim: 0, flaw: [0.; 11], seed: 1., shade: 0, weave: 0, look: 0, look_power: 0.8, mood: 0., vibe: [0.; 14] } } }

impl Lab {
    /// Состав, если он годится этой плёнке
    pub fn bath(&self, f: &Film) -> Option<&'static Item> { BATHS.get(self.bath as usize).filter(|b| self.bath > 0 && b.group == f.kind) }
    /// Во сколько раз кадр больше узкого
    pub fn scale(&self) -> f32 { FORMATS[self.format as usize % FORMATS.len()].k[0] / 36. }
    /// То же для плёнки: у моменталки размер свой, от карточки
    fn scale_of(&self, f: &Film) -> f32 { if f.kind == KIND_INSTANT { let c = &CARDS[self.card_of(f).unwrap_or_else(|| native(f.id)) as usize].k; c[0].max(c[1]) / 36. } else { self.scale() } }
    /// Какая карточка у этой плёнки; None: карточки нет
    pub fn card_of(&self, f: &Film) -> Option<u8> { if f.kind != KIND_INSTANT { return None; } match self.card { 0 => Some(native(f.id)), 1 => None, n => Some(n.min(CARDS.len() as u8 - 1)) } }
    /// Дефекты, которые подходят этой плёнке, вместе с теми, что принесла просрочка; и зелёные пятна от холода
    pub fn flaws(&self, f: &Film) -> ([f32; 12], f32) {
        let mut v = [0f32; 12]; if f.kind != KIND_INSTANT { return (v, 0.); } let peel = peeled(f.id); for (i, x) in FLAWS.iter().enumerate().skip(1) { if x.k[0] == 0. || (x.k[0] == 2.) == peel { v[i - 1] = self.flaw[i - 1]; } }
        let old = ((self.stale - 4.) / 40.).clamp(0., 1.); v[1] = v[1].max(old * 0.8); v[3] = v[3].max(old * 0.45); (v, (-self.warmth * 1.4 - 0.5).clamp(0., 0.9))
    }
    /// Плёнка после проявки, просрочки и на своём формате
    pub(crate) fn develop(&self, mut f: Film) -> Film {
        if f.is_mesh() || f.is_bare() { return f; } let big = self.scale_of(&f); f.mtf /= big; f.halation *= self.halo; f.rms *= 1. / big; if f.crystal == Crystal::DyeCloud && f.kind == KIND_GRAIN { return f; }
        let (mut con, mut grain, mut fog) = ((1. + 0.11 * self.push).max(0.5), (1. + 0.12 * self.push).max(0.6), 0.012 * self.push.max(0.)); let mut dull = 0.;
        if let Some(b) = self.bath(&f) { con *= b.k[0]; f.edge *= b.k[1]; grain *= b.k[2]; fog += b.k[3];
            match b.id { "bleach" => dull = 0.5, "tank" => f.highlights[2] += 0.02, "cross-neg" => { dull = 0.2; f.shadows[1] += 0.10; f.highlights[0] += 0.04; } "cross" => { dull = -0.25; f.shadows = [0.10, -0.03, -0.12]; f.highlights = [0.05, -0.02, 0.14]; } "e6-tank" => f.shadows[0] += 0.03, "pyro" => { f.highlights[2] += 0.05; f.shadows[2] += 0.03; } _ => {} } }
        if f.kind == KIND_INSTANT {
            // на холоде сине-зелёная и бледная, в тепле розовая и рыжая; отрывная с годами уходит в голубое
            let (cold, hot) = ((-self.warmth).max(0.), self.warmth.max(0.)); f.highlights = [f.highlights[0] + 0.16 * cold, f.highlights[1] + 0.13 * hot, f.highlights[2] - 0.05 * cold + 0.34 * hot]; f.shadows = [f.shadows[0] + 0.14 * cold - 0.34 * hot, f.shadows[1] - 0.05 * cold + 0.02 * hot, f.shadows[2] - 0.06 * cold + 0.14 * hot]; con *= 1. - 0.22 * cold - 0.06 * hot; fog += 0.08 * cold; dull += 0.38 * cold;
            if peeled(f.id) { f.highlights[0] += 0.10 * (self.stale / 40.).min(1.); }
        }
        let old = (self.stale / 80.).clamp(0., 1.); if old > 0. { con *= 1. - 0.38 * old; grain *= 1. + 1.1 * old; fog += 0.22 * old; dull += 0.45 * old; if !f.mono { f.shadows = [f.shadows[0] - 0.16 * old, f.shadows[1] + 0.02 * old, f.shadows[2] - 0.10 * old]; f.highlights[2] += 0.10 * old; } }
        // меняем контраст печатью: наклон самой плёнки бумага почти снимает
        f.paper_grade *= con; f.rms *= grain; f.fog += fog;
        if !f.mono && dull != 0. { for i in 0..3 { for j in 0..3 { let m = &mut f.dye[i * 3 + j]; *m = *m * (1. - dull) + dull / 3.; } } } f
    }
}

// ---- наборы: готовые сочетания
pub const SET_GROUPS: [&str; 6] = ["Чёрно-белые", "Цветные", "Слайд", "Старинные", "Моментальные", "Свои"];
pub struct Set { pub name: &'static str, pub note: &'static str, pub group: u8, film: &'static str, lens: &'static str, paper: &'static str, mat: &'static str, filter: [&'static str; 2], bath: &'static str, trick: &'static str, push: f32, format: &'static str, weave: &'static str, flaw: [(&'static str, f32); 2], warmth: f32, stale: f32, card: &'static str, rim: &'static str }
const S: Set = Set { name: "", note: "", group: 0, film: "none", lens: "", paper: "none", mat: "none", filter: ["none"; 2], bath: "none", trick: "none", push: 0., format: "135", weave: "own", flaw: [("none", 0.); 2], warmth: 0., stale: 0., card: "own", rim: "own" };
pub static SETS: [Set; 27] = [
    Set { name: "Ночной трамвай", note: "пуш на две ступени, зерно горстями", film: "delta", paper: "baryta", bath: "rodinal", push: 2., ..S },
    Set { name: "Перед грозой", note: "красный фильтр, чёрное небо", film: "trix", paper: "baryta", filter: ["red", "none"], bath: "d76", ..S },
    Set { name: "Большой лист", note: "восемь на десять, мелкий тон", film: "tmax100", paper: "flat", bath: "fine", format: "810", ..S },
    Set { name: "Тихая комната", note: "мягкий свет, тёплая бумага", film: "hp5", lens: "thambar", paper: "warm", bath: "stand", ..S },
    Set { name: "Литография", note: "грубые тени, розовые света", film: "trix", paper: "lith", push: 1., ..S },
    Set { name: "Двор", note: "обычный день на хорошей плёнке", group: 1, film: "portra400", paper: "gloss", ..S },
    Set { name: "Бензоколонка", note: "огни с красным ореолом", group: 1, film: "cine800", lens: "six", filter: ["black-mist", "none"], paper: "gloss", ..S },
    Set { name: "Отпуск, 1994", note: "сочная плёнка из киоска", group: 1, film: "gold200", lens: "takumar", paper: "silk", mat: "plain", ..S },
    Set { name: "Без отбелки", note: "жёсткий, выцветший цвет", group: 1, film: "portra800", bath: "bleach", paper: "matte", ..S },
    Set { name: "Из кладовки", note: "плёнка наоборот", group: 1, film: "gold200", trick: "redscale", paper: "matte", ..S },
    Set { name: "Проектор в гостиной", note: "слайд на простыне", group: 2, film: "chrome64", paper: "projector", ..S },
    Set { name: "Журнальный разворот", note: "насыщенный слайд, офсет", group: 2, film: "velvia50", paper: "offset", ..S },
    Set { name: "Чужая проявка", note: "слайд в негативной химии", group: 2, film: "provia100", bath: "cross", paper: "gloss", ..S },
    Set { name: "Синяя тетрадь", note: "цианотипия на акварельном листе", group: 3, film: "trix", paper: "cyan", weave: "water", ..S },
    Set { name: "Ярмарка", note: "ферротип с пятном света", group: 3, film: "collodion", lens: "petzval", paper: "tin", ..S },
    Set { name: "Уголь", note: "бархатный чёрный", group: 3, film: "tmax100", paper: "carbon", mat: "french", format: "810", ..S },
    Set { name: "Монокль", note: "одна линза и бромойль", group: 3, film: "ortho", lens: "monocle", paper: "bromoil", ..S },
    Set { name: "Стол после праздника", note: "SX-70 в тёплой комнате", group: 4, film: "sx", warmth: 0.45, ..S },
    Set { name: "Каток", note: "Polaroid 600 на морозе", group: 4, film: "p600", warmth: -0.85, ..S },
    Set { name: "Забыли в машине", note: "жара за сорок, рыжий снимок", group: 4, film: "itype", warmth: 1., flaw: [("blue", 0.35), ("none", 0.)], ..S },
    Set { name: "Кассета с чердака", note: "тридцать лет без холодильника", group: 4, film: "p600", stale: 30., ..S },
    Set { name: "Съеденный кристаллами", note: "2010: снимок, который сам себя уничтожил", group: 4, film: "first2010", flaw: [("crystal", 0.7), ("break", 0.35)], ..S },
    Set { name: "Палочкой по SX-70", note: "почти живопись", group: 4, film: "sx", flaw: [("push", 0.85), ("none", 0.)], ..S },
    Set { name: "Нетерпение", note: "отрывная, сорвали через двадцать секунд", group: 4, film: "pola108", flaw: [("early", 0.8), ("none", 0.)], ..S },
    Set { name: "Дедова карточка", note: "1948: коричневая, с трещинами", group: 4, film: "roll48", flaw: [("crack", 0.45), ("sun", 0.35)], ..S },
    Set { name: "Вечеринка", note: "Instax с чёрной рамкой", group: 4, film: "mini", card: "wide", rim: "black", ..S },
    Set { name: "Чёрно-белая минута", note: "отрывная, густой чёрный", group: 4, film: "bw3000", ..S },
];
fn at(v: &[Item], id: &str) -> u8 { v.iter().position(|i| i.id == id).unwrap_or(0) as u8 }
/// Одежда из `look` на снимок с рецептом `r`: кадр, свет, наводка, ретушь и подписи остаются свои
pub fn wear(r: &Recipe, look: &Recipe) -> Recipe { Recipe { lens: look.lens, open: look.open, film: look.film, grain: look.grain, grain_size: look.grain_size, mesh: look.mesh, paper: look.paper, tex: look.tex, age: look.age, edge: look.edge, tilt: look.tilt, mat: Mat { notes: r.mat.notes, date: r.mat.date, ..look.mat }, lab: { let from = if look.lab.look > 0 { &look.lab } else { &r.lab }; Lab { star: r.lab.star, look: from.look, look_power: from.look_power, mood: from.mood, vibe: from.vibe, ..look.lab } }, cmy: look.cmy, ..*r } }
impl Set {
    pub fn recipe(&self) -> Recipe {
        let mut r = Recipe { film: FILMS.iter().position(|f| f.id == self.film).unwrap_or(0), lens: LENSES.iter().position(|l| l.id == self.lens), paper: PAPERS.iter().position(|p| p.id == self.paper).unwrap_or(0), ..Default::default() };
        let m = KINDS.iter().position(|m| m.id == self.mat).unwrap_or(0); r.mat.kind = m as u8; r.mat.tint = KINDS[m].tint; r.grain_size = FILMS[r.film].home();
        for id in self.filter { let i = at(&FILTERS, id); if i > 0 { r.lab.filter[FILTERS[i as usize].group as usize] = i; } } r.lab.bath = at(&BATHS, self.bath); r.lab.trick = at(&TRICKS, self.trick); r.lab.push = self.push; r.lab.format = at(&FORMATS, self.format); r.lab.weave = at(&WEAVES, self.weave); r.lab.card = at(&CARDS, self.card); r.lab.rim = at(&RIMS, self.rim); r.lab.warmth = self.warmth; r.lab.stale = self.stale; for (id, k) in self.flaw { let i = at(&FLAWS, id) as usize; if i > 0 { r.lab.flaw[i - 1] = k; } } r
    }
}

/// Места, которые на снимок пока не действуют: раздел, пункт, чем станет
pub static STUBS: [(&str, &str, &str); 12] = [
    ("Вывод", "TIFF 16 бит", "движок отдаёт 8 бит на канал; нужен свой выход из видеокарты"), ("Вывод", "Контрольный лист в PDF", "выбранные кадры полосками на листе"), ("Вывод", "Настройки внутри файла", "рецепт в самом снимке, чтобы открыть его снова"),
    ("Наборы", "Поделиться файлом", "набор отдельным файлом, открыть чужой"),
    ("Снимки", "Теги", "свои слова на снимках и отбор по ним"), ("Снимки", "Сравнение до 8 кадров", "рядом, с общим приближением"), ("Снимки", "Лупа", "кусок точка в точку под рукой"), ("Снимки", "Варианты кадра", "несколько рецептов у одного снимка рядом"), ("Снимки", "Проекты", "подборки из разных папок"), ("Снимки", "Корзина", "убрать снимок так, чтобы можно было вернуть"), ("Снимки", "Резервные копии", "правки и звёзды отдельным архивом"),
    ("Окно", "Английский язык", ""),
];

/// Вся карта словами: что есть и насколько сделано
pub fn map() -> String {
    let mut s = String::from("# Карта Urd 400\n\nГотово: работает, как задумано. Черновик: действует, но числа подобраны на глаз. Заготовка: только место.\n"); let mut n = [0usize; 3];
    let mut part = |title: &str, groups: &[&str], v: Vec<(u8, &str, &str, Stage)>| { s += &format!("\n## {title}\n"); for (g, name) in groups.iter().enumerate() { let v: Vec<_> = v.iter().filter(|x| x.0 as usize == g).collect(); if v.is_empty() { continue; } s += &format!("\n### {name}\n\n"); for (_, name, note, st) in v { n[*st as usize] += 1; s += &format!("- {name}: {}{}\n", st.name(), if note.is_empty() { String::new() } else { format!("; {note}") }); } } };
    let of = |v: &'static [Item]| v.iter().map(|i| (i.group, i.name, i.note, i.stage)).collect::<Vec<_>>();
    part("Светофильтры", &FILTER_GROUPS, of(&FILTERS));
    part("Луки", &crate::look::GROUPS, crate::look::LOOKS.iter().map(|l| (l.group, l.name, l.note, Draft)).collect());
    part("Старое стекло", &["Весь кадр разом"], glasses().map(|i| (0, LENSES[i].name, LENSES[i].note, Draft)).collect());
    part("Плёнка", &FILM_GROUPS, FILMS.iter().enumerate().skip(1).map(|(i, f)| (f.kind, f.name, f.note, film_stage(i))).collect()); part("Формат", &["Размер кадра"], of(&FORMATS));
    part("Моментальная карточка", &["Размеры"], of(&CARDS)); part("Поля карточки", &["Цвета"], of(&RIMS)); part("Дефекты моменталки", &["Химия и обращение"], of(&FLAWS)); part("Проявка", &FILM_GROUPS, of(&BATHS)); part("Приёмы", &["", "Приёмы"], of(&TRICKS));
    part("Отпечаток", &PAPER_GROUPS, PAPERS.iter().enumerate().map(|(i, p)| (paper_group(i), p.name, p.note, paper_stage(i))).collect()); part("Оттенок бумаги", &["Оттенки"], of(&SHADES)); part("Фактура бумаги", &["Фактуры"], of(&WEAVES));
    part("Оформление", &MAT_GROUPS, KINDS.iter().enumerate().map(|(i, m)| (mat_group(i), m.name, m.note, mat_stage(i))).collect()); part("Штрихи", &["Вокруг снимка"], EXTRAS.iter().map(|e| (0, e.0, e.1, Draft)).collect());
    part("Наборы", &SET_GROUPS, SETS.iter().map(|x| (x.group, x.name, x.note, Draft)).collect());
    part("Ждёт своего часа", &["Вывод", "Наборы", "Снимки", "Окно"], STUBS.iter().map(|x| (["Вывод", "Наборы", "Снимки", "Окно"].iter().position(|g| *g == x.0).unwrap_or(0) as u8, x.1, x.2, Stub)).collect());
    s + &format!("\n## Итого\n\nГотово {}, черновиков {}, заготовок {}.\n", n[0], n[1], n[2])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sets_name_real_things() { for s in &SETS { let ok = |v: &[Item], id: &str| v.iter().any(|i| i.id == id); assert!(FILMS.iter().any(|f| f.id == s.film) && (s.lens.is_empty() || LENSES.iter().any(|l| l.id == s.lens)) && PAPERS.iter().any(|p| p.id == s.paper) && KINDS.iter().any(|m| m.id == s.mat), "{}", s.name); assert!(s.filter.iter().all(|f| ok(&FILTERS, f)) && ok(&BATHS, s.bath) && ok(&TRICKS, s.trick) && ok(&FORMATS, s.format) && ok(&WEAVES, s.weave) && ok(&CARDS, s.card) && ok(&RIMS, s.rim) && s.flaw.iter().all(|f| ok(&FLAWS, f.0)), "{}", s.name); let r = s.recipe(); assert!(r.lab.bath == 0 || r.lab.bath(&FILMS[r.film]).is_some(), "{}: проявка не для этой плёнки", s.name); } }
    #[test]
    fn names_are_unique() { fn one<'a>(v: impl Iterator<Item = &'a str>) { let v: Vec<_> = v.collect(); for (i, a) in v.iter().enumerate() { assert!(!v[..i].contains(a), "{a}"); } } one(FILMS.iter().map(|f| f.id)); one(PAPERS.iter().map(|f| f.id)); one(LENSES.iter().map(|f| f.id)); one(KINDS.iter().map(|f| f.id)); for v in [&FILTERS[..], &FORMATS, &BATHS, &TRICKS, &SHADES, &WEAVES, &CARDS, &RIMS, &FLAWS] { one(v.iter().map(|f| f.id)); } }
    #[test]
    fn every_group_has_something() { for g in 0..FILM_GROUPS.len() as u8 { assert!(FILMS.iter().any(|f| f.kind == g)); } for g in 0..PAPER_GROUPS.len() as u8 { assert!((1..PAPERS.len()).any(|i| paper_group(i) == g)); } assert_eq!(glasses().count(), GLASS.len()); for g in 0..4 { assert!((1..KINDS.len()).any(|i| mat_group(i) == g)); } }
}

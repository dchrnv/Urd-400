//! Узоры: плёнки со своим зерном и сетки. Здесь же фотобумага, на которой печатается плёнка. Числа собственные, подобраны по техническим листам и сверены с пробами.
//! Названия принадлежат их владельцам; проект с ними не связан, это имитации.

use crate::lab;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Crystal { Cubic, Tablet, DyeCloud,
    /// плёнки нет: только свет
    None,
    /// сетка: номер рисунка в `grain.wgsl`
    Mesh(u8) }
impl Crystal { pub(crate) fn code(self) -> f32 { match self { Crystal::Cubic => 0., Crystal::Tablet => 1., Crystal::DyeCloud => 2., Crystal::None => 3., Crystal::Mesh(n) => n as f32 } } }

#[derive(Clone, Copy)]
pub struct Film {
    pub id: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    pub mono: bool,
    /// зернистость из листа плёнки, x1000, апертура 48 мкм
    pub rms: f32,
    pub crystal: Crystal,
    pub pan: [f32; 3],
    pub gamma: [f32; 3],
    pub dmax: [f32; 3],
    pub toe: f32,
    pub expose: [f32; 9],
    pub dye: [f32; 9],
    pub halation: f32,
    pub shadows: [f32; 3],
    pub highlights: [f32; 3],
    /// размытие эмульсии, мкм
    pub mtf: f32,
    pub edge: f32,
    pub paper_grade: f32,
    pub fog: f32,
    /// сторона ячейки сетки, мкм; у плёнок 0
    pub cell: f32,
    /// вид плёнки: номер в `lab::FILM_GROUPS`, у пустого места 255
    pub kind: u8,
}

const I3: [f32; 9] = [1., 0., 0., 0., 1., 0., 0., 0., 1.];
const BW: Film = Film { id: "", name: "", note: "", mono: true, rms: 0., crystal: Crystal::Cubic, pan: [0.; 3], gamma: [0.62; 3], dmax: [2.3; 3], toe: 5., expose: I3, dye: I3, halation: 0., shadows: [0.; 3], highlights: [0.; 3], mtf: 0., edge: 0., paper_grade: 2.5, fog: 0., cell: 0., kind: lab::KIND_BW };
const MESH: Film = Film { mono: false, kind: lab::KIND_MESH, ..BW };
const fn mesh(id: &'static str, name: &'static str, note: &'static str, kind: u8, cell: f32) -> Film { Film { id, name, note, crystal: Crystal::Mesh(kind), cell, ..MESH } }

/// Слоёв кристаллов в толще эмульсии и во сколько раз они крупнее, чем были бы в одном слое
pub(crate) const FLOORS: u32 = 8;
pub(crate) const DEEPER: f32 = 1.375;
pub(crate) const TRIX: usize = 2;
pub(crate) const PORTRA: usize = 4;
pub static FILMS: [Film; 47] = [
    Film { id: "none", name: "Без плёнки", note: "снимок как есть: цвет свой, зерна нет", crystal: Crystal::None, kind: 255, ..MESH },
    Film { id: "tmax100", name: "T-Max 100", note: "гладкая, резкая", rms: 8., crystal: Crystal::Tablet, pan: [0.20, 0.64, 0.16], gamma: [0.62; 3], dmax: [2.6; 3], toe: 9., halation: 0.04, mtf: 4., edge: 0.35, paper_grade: 2.45, ..BW },
    Film { id: "trix", name: "Tri-X 400", note: "репортаж, крепкое зерно", rms: 17., pan: [0.19, 0.62, 0.19], gamma: [0.62; 3], dmax: [2.3; 3], toe: 5.5, halation: 0.10, mtf: 7., edge: 0.55, paper_grade: 2.55, ..BW },
    Film { id: "delta", name: "Delta 3200", note: "ночь, зерно горстями", rms: 24., pan: [0.24, 0.59, 0.17], gamma: [0.55; 3], dmax: [2.0; 3], toe: 4., halation: 0.14, mtf: 10., edge: 0.4, paper_grade: 2.6, fog: 0.03, ..BW },
    Film { id: "portra800", name: "Portra 800", note: "вечер, тёплое зерно", kind: lab::KIND_NEG, mono: false, rms: 5., crystal: Crystal::DyeCloud, pan: [0.; 3], gamma: [0.57, 0.59, 0.63], dmax: [2.1, 2.6, 3.2], toe: 5.,
        expose: [0.90, 0.11, -0.01, 0.05, 0.92, 0.03, 0.02, 0.09, 0.89],
        dye: [1.21, -0.13, -0.08, -0.03, 1.08, -0.05, -0.07, -0.01, 1.08],
        halation: 0.12, shadows: [-0.03, 0., 0.02], highlights: [-0.016, 0., 0.03], mtf: 8., edge: 0.2, paper_grade: 2.4, ..BW },
    mesh("autochrome", "Автохром", "1907: крашеные крупинки крахмала", 10, 13.),
    mesh("dufay", "Dufaycolor", "1935: красные линии и зелёно-синие клетки", 11, 51.),
    mesh("joly", "Жоли", "1894: линейка в три краски", 16, 36.),
    mesh("bayer", "Байер", "сетка обычной цифровой камеры", 12, 6.),
    mesh("xtrans", "X-Trans", "шесть на шесть, без ровных рядов", 13, 6.),
    mesh("honey", "Соты", "шестиугольные ячейки", 14, 6.5),
    mesh("quad", "Четвёрки", "как в телефонах: цвет по четыре ячейки", 15, 3.),
    mesh("rings", "Кольца", "дорожки трёх красок по кругу", 21, 90.),
    mesh("waves", "Рябь", "дорожки трёх красок волной", 22, 90.),
    // ---- дальше черновики: числа набраны на глаз, по кривым изготовителей их ещё предстоит снять
    // зерно, сочность, тепло, контраст печати, ореол
    neg("portra160", "Portra 160", "кожа и воздух, почти без зерна", 3.2, 0.10, 0.5, 2.30, 0.05), neg("portra400", "Portra 400", "мягкая, тёплая, на всякий день", 4.0, 0.12, 0.6, 2.36, 0.07), neg("ektar100", "Ektar 100", "плотный красный, глубокое небо", 2.8, 0.34, 0.1, 2.62, 0.04),
    neg("gold200", "Gold 200", "жёлтое солнце девяностых", 4.6, 0.22, 1.5, 2.50, 0.10), neg("ultramax400", "UltraMax 400", "киоск у вокзала: звонко и зернисто", 5.4, 0.26, 0.9, 2.56, 0.11), neg("superia400", "Superia 400", "прохладная зелень", 5.0, 0.22, -0.7, 2.50, 0.09), neg("pro400h", "Pro 400H", "бледная, мятная тень", 4.2, 0.04, -0.9, 2.24, 0.06), neg("cine800", "Ночная кинолента", "без защитного слоя: красный ореол у огней", 5.6, 0.14, -0.6, 2.42, 0.36),
    bw("hp5", "HP5 Plus", "серые без спешки", 15., 5., 2.42, 0.45), bw("fp4", "FP4 Plus", "спокойная, мелкая", 9.5, 7., 2.5, 0.4), bw("panf", "Pan F 50", "плотная и гладкая", 6.5, 9., 2.72, 0.4), bw("tmax3200", "T-Max P3200", "темнота, крупная соль", 21., 4., 2.62, 0.5),
    Film { pan: [0.02, 0.50, 0.48], ..bw("ortho", "Ортохром", "красного не видит: губы тёмные", 9., 8., 2.66, 0.45) }, Film { pan: [0.78, 0.18, 0.04], ..bw("nearred", "Почти инфракрасная", "светлая листва, тёмное небо", 14., 5., 2.72, 0.5) },
    slide("velvia50", "Velvia 50", "закаты громче, чем были", 2.4, 0.52, 0.2, 2.95), slide("provia100", "Provia 100F", "ровный, прохладный", 2.5, 0.24, -0.4, 2.76), slide("chrome64", "Старый слайд 64", "тёмный красный, плотные тени", 3.0, 0.28, 0.6, 2.90),
    // моментальные: сочность, контраст, вуаль, тени, света (плюс темнит этот цвет)
    inst("sx", "SX-70", "1972: сливочные света, бирюзовая тень", 0.08, 2.10, 0.06, [0.08, -0.02, 0.01], [-0.03, 0.02, 0.13]), inst("p600", "Polaroid 600", "1981: звонче, тень синевато-зелёная", 0.16, 2.35, 0.05, [0.05, -0.02, -0.06], [0.0, 0.01, 0.05]), inst("itype", "Polaroid нынешний", "мягкий, чуть розовый, контраст невысокий", 0.02, 2.12, 0.06, [0.03, 0.0, -0.03], [-0.01, 0.025, 0.06]),
    inst("first2010", "Первая после закрытия", "2010: химию собирали заново, бледная и рыжая", -0.25, 1.72, 0.14, [-0.08, 0.02, 0.06], [-0.02, 0.03, 0.16]), inst("mini", "Instax", "чистая и холодная, света вылетают", 0.24, 2.45, 0.03, [0.04, 0.0, -0.05], [0.03, 0.0, -0.01]), Film { expose: GREY, dye: I3, ..inst("instabw", "Instax чёрно-белая", "серая, чуть синяя в тенях", 0., 2.2, 0.05, [0.02, 0.0, -0.025], [0., 0., 0.005]) },
    inst("pola108", "Polacolor", "1963, отрывная: пастель, лиловая тень", -0.05, 1.95, 0.07, [-0.03, 0.05, -0.08], [0.0, 0.01, 0.045]), inst("pack100", "FP-100C", "отрывная: плотная и ровная, почти настоящий отпечаток", 0.18, 2.5, 0.03, [0.02, 0.0, -0.02], [0., 0., 0.015]), Film { expose: GREY, dye: I3, ..inst("bw3000", "Чёрно-белая 3000", "отрывная: быстрая, с густым чёрным", 0., 2.55, 0.02, [0.; 3], [0.0, 0.004, 0.016]) },
    Film { expose: GREY, dye: I3, ..inst("roll48", "Самая первая", "1948: коричневая, с двух катушек", 0., 2.1, 0.06, [-0.46, -0.02, 0.44], [-0.04, 0.05, 0.24]) }, Film { expose: GREY, dye: I3, ..inst("duoy", "Чёрно-жёлтая", "особая серия: две краски и всё", 0., 2.5, 0.02, [0.; 3], [0.0, 0.10, 1.0]) }, Film { expose: GREY, dye: I3, ..inst("duob", "Чёрно-синяя", "особая серия: две краски и всё", 0., 2.5, 0.02, [0.; 3], [0.85, 0.22, 0.0]) },
    plate("collodion", "Мокрый коллодий", "видит синий, кожа тёмная и рябая", 3.0, 2.62), plate("drygel", "Сухая желатина", "мягче и ровнее", 5.5, 2.45), plate("orthoplate", "Ортохромная пластина", "кроме синего, видит и зелень", 5., 2.5),
    Film { id: "grain", name: "Только зерно", note: "цвет и тон снимка остаются, сверху зерно", mono: false, rms: 5., crystal: Crystal::DyeCloud, kind: lab::KIND_GRAIN, ..BW },
];
const fn bw(id: &'static str, name: &'static str, note: &'static str, rms: f32, toe: f32, grade: f32, edge: f32) -> Film { Film { id, name, note, rms, toe, pan: [0.21, 0.62, 0.17], paper_grade: grade, edge, halation: 0.08, mtf: 3. + rms * 0.25, ..BW } }
const fn plate(id: &'static str, name: &'static str, note: &'static str, rms: f32, grade: f32) -> Film { Film { pan: if id.len() == 10 { [0.03, 0.47, 0.50] } else { [0.03, 0.22, 0.75] }, kind: lab::KIND_PLATE, halation: 0.16, ..bw(id, name, note, rms, 5., grade, 0.5) } }
/// Цветная плёнка: `vivid` насколько красители чище обычного, `warm` куда уходят света и тени
const fn neg(id: &'static str, name: &'static str, note: &'static str, rms: f32, vivid: f32, warm: f32, grade: f32, halation: f32) -> Film {
    let v = vivid; Film { id, name, note, kind: lab::KIND_NEG, mono: false, rms, crystal: Crystal::DyeCloud, pan: [0.; 3], gamma: [0.58, 0.59, 0.62], dmax: [2.2, 2.6, 3.1], toe: 5., expose: [0.90, 0.10, 0., 0.05, 0.92, 0.03, 0.02, 0.08, 0.90],
        dye: [1. + v, -0.62 * v, -0.38 * v, -0.28 * v, 1. + 0.5 * v, -0.22 * v, -0.22 * v, -0.42 * v, 1. + 0.64 * v], halation, shadows: [-0.022 * warm, 0., 0.018 * warm], highlights: [-0.014 * warm, 0., 0.030 * warm], mtf: 4. + rms * 0.5, edge: 0.2, paper_grade: grade, ..BW }
}
const fn slide(id: &'static str, name: &'static str, note: &'static str, rms: f32, vivid: f32, warm: f32, grade: f32) -> Film { Film { kind: lab::KIND_SLIDE, toe: 9., edge: 0.3, ..neg(id, name, note, rms, vivid, warm, grade, 0.03) } }
const GREY: [f32; 9] = [0.21, 0.64, 0.15, 0.21, 0.64, 0.15, 0.21, 0.64, 0.15];
const fn inst(id: &'static str, name: &'static str, note: &'static str, vivid: f32, grade: f32, fog: f32, shadows: [f32; 3], highlights: [f32; 3]) -> Film { Film { kind: lab::KIND_INSTANT, fog, mtf: 34., edge: 0., shadows, highlights, ..neg(id, name, note, 4.6, vivid, 0., grade, 0.08) } }

/// Глянцевая бумага
const PAPER_MAX: f32 = 2.1;
const PAPER_MIN: f32 = 0.045;
const PAPER_TINT: [f32; 3] = [0., 0.003, 0.010];
const PAPER_K: [f32; 2] = [15., 6.5];
/// Плотность 18-процентного серого
const MID: f32 = 0.745;

fn sp(x: f64) -> f64 { if x > 30. { x } else { (1. + x.exp()).ln() } }
/// Прямая от 0 до 1 со своим закруглением на каждом конце
fn s01(t: f64, k0: f64, k1: f64) -> f64 { sp(k0 * t) / k0 - sp(k1 * (t - 1.)) / k1 }
fn solve(mut lo: f64, mut hi: f64, too_high: impl Fn(f64) -> bool) -> f64 {
    for _ in 0..50 { let m = (lo + hi) / 2.; if too_high(m) { lo = m } else { hi = m } }
    (lo + hi) / 2.
}

impl Film {
    pub fn is_bare(&self) -> bool { self.crystal == Crystal::None }
    pub fn is_mesh(&self) -> bool { self.cell > 0. }
    /// Размер, с которого узор начинается: настоящий. Свои рисунки мельче, чем задуманы, чтобы издали был снимок
    pub fn home(&self) -> f32 { if let Crystal::Mesh(21 | 22) = self.crystal { 0.7 } else { 1. } }
    /// Размер для маленькой плитки: там ячейки должны быть видны сразу
    pub fn card(&self) -> f32 { let um = match self.crystal { Crystal::Mesh(10) => 90., Crystal::Mesh(11) => 200., Crystal::Mesh(16) => 100., Crystal::Mesh(21 | 22) => 330., Crystal::Mesh(15) => 70., Crystal::Mesh(_) => 120., _ => return 1. }; um / self.cell }
    /// Слоёв кристаллов: у цветной плёнки на каждый цвет по три, как настоящих
    pub(crate) fn floors(&self) -> u32 { match self.crystal { Crystal::Mesh(_) => 1, Crystal::DyeCloud => 3, _ => FLOORS } }
    /// Насколько можно увеличить узор: сетку до размеров самой картинки
    pub fn most(&self) -> f32 { if self.is_mesh() { (900. / self.cell).min(60.) } else { 8. } }
    /// Радиус кристалла, мкм: в одном слое такой, чтобы шум отпечатка совпал с зернистостью из листа плёнки, в толще чуть крупнее
    pub fn crystal_radius(&self) -> f32 { if self.is_mesh() { return self.cell; } if self.is_bare() { return 1.; } DEEPER * 0.95 * self.rms * if self.mono { 1. } else { 2.05 } / 17. }

    /// Параметры прохода `film`. `ev`: экспозиция в ступенях, `cmy`: три цветных стекла
    pub(crate) fn params(&self, ev: f32, cmy: [f32; 3]) -> [[f32; 4]; 20] {
        let mut p = [[0f32; 4]; 20];
        let (k0, k1) = (self.toe as f64 * if self.mono { 1.5 } else { 1.3 }, 7.0);
        let mid = if self.mono { 0.62 } else { 0.60 };
        let grade = self.paper_grade as f64 * if self.mono { 1.13 } else { 1.17 };
        let (pr, target) = (PAPER_MAX as f64, (MID - PAPER_MIN) as f64);
        for i in 0..3 {
            let (g, r) = (self.gamma[i] as f64, self.dmax[i] as f64 - 0.15);
            // где начинается прямая, чтобы средне-серый лёг на своё место
            let x0 = solve(-8., 8., |m| r * s01(-g * m / r, k0, k1) > mid);
            // фотобумага почти снимает разницу между слоями, остаток и есть характер плёнки
            let pg = grade * (self.gamma[1] as f64 / g).powf(0.8);
            let px = solve(-4., 8., |m| pr * s01(pg * (m - mid) / pr, PAPER_K[0] as f64, PAPER_K[1] as f64) <= target);
            p[0][i] = g as f32; p[1][i] = r as f32; p[2][i] = x0 as f32; p[4][i] = pg as f32; p[5][i] = px as f32;
            p[6][i] = self.pan[i]; p[13][i] = self.shadows[i]; p[14][i] = self.highlights[i]; p[15][i] = PAPER_MIN + PAPER_TINT[i];
            for j in 0..3 { p[7 + i][j] = self.expose[i * 3 + j]; p[10 + i][j] = self.dye[i * 3 + j]; }
        }
        for i in 0..3 { p[16][i] = cmy[i] * if self.mono { 0.75 } else { 0.22 }; if !self.mono { p[5][i] += cmy[i] * 0.10; } }
        p[0][3] = if self.is_mesh() || self.is_bare() || self.kind == lab::KIND_GRAIN { 2. } else if self.mono { 1. } else { 0. }; p[2][3] = ev * std::f32::consts::LOG10_2;
        p[3] = [k0 as f32, k1 as f32, PAPER_K[0], PAPER_K[1]]; p[4][3] = self.halation; p[5][3] = PAPER_MAX; p[6][3] = self.edge; p[13][3] = self.fog;
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 18-процентный серый на любой плёнке должен напечататься средне-серым
    #[test]
    fn mid_grey_prints_as_mid_grey() {
        for f in FILMS.iter().filter(|f| !f.is_mesh() && !f.is_bare() && f.kind != lab::KIND_GRAIN) {
            let p = f.params(0., [0.; 3]);
            for i in 0..3 {
                let g = |r: usize, c: usize| p[r][c] as f64;
                let d = g(1, i) * s01(-g(0, i) * g(2, i) / g(1, i), g(3, 0), g(3, 1));
                let out = g(5, 3) * s01(g(4, i) * (g(5, i) - d) / g(5, 3), g(3, 2), g(3, 3));
                assert!((out - (MID - PAPER_MIN) as f64).abs() < 1e-3, "{} слой {i}: {out}", f.name);
            }
        }
    }
}

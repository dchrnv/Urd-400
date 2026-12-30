//! Плёнки и бумага. Числа собственные, подобраны по техническим листам и сверены с пробами.
//! Названия принадлежат их владельцам; проект с ними не связан, это имитации.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Crystal { Cubic, Tablet, DyeCloud }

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
}

const I3: [f32; 9] = [1., 0., 0., 0., 1., 0., 0., 0., 1.];
const BW: Film = Film { id: "", name: "", note: "", mono: true, rms: 0., crystal: Crystal::Cubic, pan: [0.; 3], gamma: [0.62; 3], dmax: [2.3; 3], toe: 5., expose: I3, dye: I3, halation: 0., shadows: [0.; 3], highlights: [0.; 3], mtf: 0., edge: 0., paper_grade: 2.5, fog: 0. };

pub static FILMS: [Film; 4] = [
    Film { id: "tmax100", name: "T-Max 100", note: "гладкая, резкая", rms: 8., crystal: Crystal::Tablet, pan: [0.33, 0.44, 0.23], gamma: [0.62; 3], dmax: [2.6; 3], toe: 9., halation: 0.04, mtf: 4., edge: 0.35, paper_grade: 2.45, ..BW },
    Film { id: "trix", name: "Tri-X 400", note: "репортаж, крепкое зерно", rms: 17., pan: [0.31, 0.43, 0.26], gamma: [0.62; 3], dmax: [2.3; 3], toe: 5.5, halation: 0.10, mtf: 7., edge: 0.55, paper_grade: 2.55, ..BW },
    Film { id: "delta", name: "Delta 3200", note: "ночь, зерно горстями", rms: 24., pan: [0.36, 0.40, 0.24], gamma: [0.55; 3], dmax: [2.0; 3], toe: 4., halation: 0.14, mtf: 10., edge: 0.4, paper_grade: 2.6, fog: 0.03, ..BW },
    Film { id: "portra800", name: "Portra 800", note: "вечер, тёплое зерно", mono: false, rms: 5., crystal: Crystal::DyeCloud, pan: [0.; 3], gamma: [0.57, 0.59, 0.63], dmax: [2.1, 2.6, 3.2], toe: 5.,
        expose: [0.90, 0.11, -0.01, 0.05, 0.92, 0.03, 0.02, 0.09, 0.89],
        dye: [1.21, -0.13, -0.08, -0.03, 1.08, -0.05, -0.07, -0.01, 1.08],
        halation: 0.12, shadows: [-0.03, 0., 0.02], highlights: [-0.016, 0., 0.03], mtf: 8., edge: 0.2, paper_grade: 2.4, fog: 0. },
];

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
    /// Радиус кристалла, мкм: такой, чтобы шум отпечатка совпал с зернистостью из листа плёнки
    pub fn crystal_radius(&self) -> f32 { 0.95 * self.rms * if self.mono { 1. } else { 1.55 } / 17. }

    /// Параметры прохода `film`. `ev`: экспозиция в ступенях
    pub(crate) fn params(&self, ev: f32) -> [[f32; 4]; 20] {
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
        p[0][3] = if self.mono { 1. } else { 0. }; p[2][3] = ev * std::f32::consts::LOG10_2;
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
        for f in &FILMS {
            let p = f.params(0.);
            for i in 0..3 {
                let g = |r: usize, c: usize| p[r][c] as f64;
                let d = g(1, i) * s01(-g(0, i) * g(2, i) / g(1, i), g(3, 0), g(3, 1));
                let out = g(5, 3) * s01(g(4, i) * (g(5, i) - d) / g(5, 3), g(3, 2), g(3, 3));
                assert!((out - (MID - PAPER_MIN) as f64).abs() < 1e-3, "{} слой {i}: {out}", f.name);
            }
        }
    }
}

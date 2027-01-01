//! Где на снимке горят огни: фонари, лампы, фары. В файле лампа и белая рубашка одинаково белые, а в жизни лампа ярче в сотни раз: стеклу нужно знать, что есть что. Сами лучи рисует диафрагма.
//! Ночью находятся сами, самые сильные первыми. Днём яркое место почти всегда блик или кожа, поэтому там огни ставят щелчком.
use crate::{depth::mean, lab::{Lab, STARS}};
use image::{RgbImage, RgbaImage};

/// Сколько огней бывает сразу
pub const MOST: usize = 12;
/// Длинная сторона картинки, по которой ищем: одна и та же для окна и для файла, чтобы огни не менялись при сохранении
const LONG: f32 = 1000.;
/// Средняя яркость, выше которой снимок считается дневным
const DAY: f32 = 0.035;

/// Огонь: место в долях снимка, сила от 0 до 1, цвет ореола
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spark { pub at: [f32; 2], pub power: f32, pub tint: [f32; 3] }

pub(crate) struct Sky { img: RgbImage, found: std::sync::OnceLock<Vec<Spark>> }
fn lin(v: u8) -> f32 { let c = v as f32 / 255.; if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }

impl Sky {
    pub fn new(i: &RgbaImage) -> Self { let (w, h) = i.dimensions(); let k = (LONG / w.max(h) as f32).min(1.); let t = if k < 1. { image::imageops::thumbnail(i, ((w as f32 * k).round() as u32).max(1), ((h as f32 * k).round() as u32).max(1)) } else { i.clone() }; Sky { img: image::DynamicImage::ImageRgba8(t).into_rgb8(), found: Default::default() } }
    fn light(&self) -> Vec<f32> { let t: Vec<f32> = (0..=255).map(lin).collect(); self.img.pixels().map(|p| 0.2126 * t[p[0] as usize] + 0.7152 * t[p[1] as usize] + 0.0722 * t[p[2] as usize]).collect() }
    /// Самая яркая точка в самом месте: лампа выгорает почти добела, а луч прожектора в небе остаётся синим
    fn peak(&self, y: &[f32], cx: usize, cy: usize, t: f32) -> f32 { let r = (3. * t).ceil() as i32; let (w, h) = (self.img.width() as i32, self.img.height() as i32); let mut m = 0f32; for j in -r..=r { for i in -r..=r { m = m.max(y[((cy as i32 + j).clamp(0, h - 1) * w + (cx as i32 + i).clamp(0, w - 1)) as usize]); } } m }
    /// Цвет ореола вокруг места: сам огонь обычно выгорел добела
    fn tint(&self, x: f32, y: f32, r: f32) -> [f32; 3] {
        let (w, h) = self.img.dimensions(); let mut s = [0f32; 3]; for i in 0..24 { let a = i as f32 * std::f32::consts::TAU / 24.; for k in [1., 1.5] { let (u, v) = (x + r * k * a.cos(), y + r * k * a.sin()); if u >= 0. && v >= 0. && u < w as f32 && v < h as f32 { let p = self.img.get_pixel(u as u32, v as u32); for c in 0..3 { s[c] += lin(p[c]); } } } }
        let m = s.iter().fold(1e-4f32, |a, b| a.max(*b)); s.map(|v| 0.45 + 0.55 * v / m)
    }
    pub fn found(&self) -> &[Spark] {
        self.found.get_or_init(|| {
            let (w, h) = (self.img.width() as usize, self.img.height() as usize); if w < 64 || h < 64 { return vec![]; } let y = self.light(); let mut v = y.clone(); let mid = v.len() / 2; if *v.select_nth_unstable_by(mid, f32::total_cmp).1 > DAY { return vec![]; }
            let t = w.max(h) as f32 / LONG; let mut out: Vec<(f32, usize, usize, f32)> = vec![];
            // маленькие фонари и большие лампы с широким ореолом ищутся отдельно
            for (r, size, least, open, worth) in [(3., 1., 0.34, 0.60, 1.), (8., 2.3, 0.66, 0.84, 2.)] {
                let r = ((r * t) as f32).round().max(1.) as usize; let size = size * t; let b = mean(&mean(&mean(&y, w, h, r), w, h, r), w, h, r); let n = (7. * size).round().max(2.) as usize;
                for cy in 2..h - 2 { for cx in 2..w - 2 {
                    let c = b[cy * w + cx]; if c < least || self.peak(&y, cx, cy, t) < 0.66 || !(cy.saturating_sub(n)..(cy + n + 1).min(h)).all(|j| (cx.saturating_sub(n)..(cx + n + 1).min(w)).all(|i| { let o = b[j * w + i]; o < c || (o == c && (j, i) >= (cy, cx)) })) { continue; }
                    // почти со всех сторон должно быть темнее, иначе это светлая стена или край полосы
                    let mut rel = 0.; for k in [16., 24.] { let mut q: Vec<f32> = (0..16).map(|i| { let a = i as f32 * std::f32::consts::PI / 8.; let j = (cy as f32 + k * size * a.sin()).clamp(0., h as f32 - 1.) as usize; let i = (cx as f32 + k * size * a.cos()).clamp(0., w as f32 - 1.) as usize; b[j * w + i] }).collect(); q.sort_by(f32::total_cmp); rel += q[11] / c / 2.; }
                    if rel < open { out.push((worth * c * (1.15 - rel), cx, cy, size)); }
                } }
            }
            out.sort_by(|a, b| b.0.total_cmp(&a.0)); let mut keep: Vec<(f32, usize, usize, f32)> = vec![]; for o in out { if keep.len() < MOST && keep.iter().all(|k| (o.1 as f32 - k.1 as f32).hypot(o.2 as f32 - k.2 as f32) > 45. * t) { keep.push(o); } }
            keep.iter().map(|k| Spark { at: [(k.1 as f32 + 0.5) / w as f32, (k.2 as f32 + 0.5) / h as f32], power: (k.0 / 1.7).clamp(0.1, 1.).powf(0.8), tint: self.tint(k.1 as f32, k.2 as f32, 9. * k.3) }).collect()
        })
    }
    /// Самое светлое место рядом со щелчком
    pub fn near(&self, at: [f32; 2]) -> [f32; 2] {
        let (w, h) = (self.img.width() as i32, self.img.height() as i32); let (x, y) = ((at[0] * w as f32) as i32, (at[1] * h as f32) as i32); let r = (w.max(h) as f32 * 0.012).ceil() as i32; let y0 = |i: i32, j: i32| -> f32 { let mut s = 0.; for b in -1..=1 { for a in -1..=1 { let p = self.img.get_pixel((i + a).clamp(0, w - 1) as u32, (j + b).clamp(0, h - 1) as u32); s += lin(p[0]) + 2. * lin(p[1]) + 0.6 * lin(p[2]); } } s };
        let mut best = (-1f32, x, y); for j in y - r..=y + r { for i in x - r..=x + r { if i < 0 || j < 0 || i >= w || j >= h { continue; } let d = ((i - x) as f32).hypot((j - y) as f32) / r as f32; if d > 1. { continue; } let v = y0(i, j) * (1. - 0.35 * d); if v > best.0 { best = (v, i, j); } } } [(best.1 as f32 + 0.5) / w as f32, (best.2 as f32 + 0.5) / h as f32]
    }
    /// Какие огни горят при этих настройках: сначала поставленные рукой, потом найденные, кроме погашенных
    pub fn lit(&self, l: &Lab) -> Vec<Spark> {
        let (w, h) = (self.img.width() as f32, self.img.height() as f32); let long = w.max(h); let far = |a: [f32; 2], b: &[f32; 3]| ((a[0] - b[0]) * w / long).hypot((a[1] - b[1]) * h / long);
        let mut v: Vec<Spark> = l.star.iter().filter(|s| s[2] > 0.).map(|s| Spark { at: [s[0], s[1]], power: 0.7, tint: self.tint(s[0] * w, s[1] * h, 0.010 * long) }).collect();
        v.extend(self.found().iter().filter(|f| l.star.iter().all(|s| s[2] == 0. || far(f.at, s) > SAME))); v.truncate(MOST); v
    }
}
/// Ближе этого, в долях длинной стороны, два места считаются одним огнём
const SAME: f32 = 0.018;

impl Lab {
    /// Щелчок по снимку: поставить огонь или погасить тот, что под рукой (`hit`). Возвращает, нашлось ли место
    pub fn touch(&mut self, at: [f32; 2], hit: Option<[f32; 2]>) -> bool {
        if let Some(h) = hit { if let Some(s) = self.star.iter_mut().find(|s| s[2] > 0. && s[0] == h[0] && s[1] == h[1]) { *s = [0.; 3]; return true; } }
        let Some(s) = self.star.iter_mut().find(|s| s[2] == 0.) else { return false }; let p = hit.unwrap_or(at); *s = [p[0], p[1], if hit.is_some() { -1. } else { 1. }]; true
    }
    pub fn own_stars(&self) -> bool { self.star != [[0.; 3]; STARS] }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn night() -> RgbaImage { RgbaImage::from_fn(900, 600, |x, y| { let d = |a: f32, b: f32| (x as f32 - a).hypot(y as f32 - b); let g = (-(d(200., 300.) / 7.).powi(2)).exp() + (-(d(700., 200.) / 16.).powi(2)).exp(); let v = (255. * g.min(1.)) as u8; image::Rgba([v.max(8), v.max(8), v.max(10), 255]) }) }
    #[test]
    fn finds_lamps_at_night_and_keeps_quiet_by_day() {
        let s = Sky::new(&night()); let f = s.found(); assert_eq!(f.len(), 2); assert!(f.iter().any(|f| (f.at[0] - 200. / 900.).abs() < 0.01 && (f.at[1] - 0.5).abs() < 0.01));
        let day = RgbaImage::from_fn(900, 600, |x, y| if (x / 30 + y / 30) % 7 == 0 { image::Rgba([255; 4]) } else { image::Rgba([120, 130, 110, 255]) }); assert!(Sky::new(&day).found().is_empty());
    }
    #[test]
    fn a_click_puts_and_takes() {
        let s = Sky::new(&night()); let mut l = Lab::default(); assert_eq!(s.lit(&l).len(), 2); assert!(l.touch([0.5, 0.8], None)); assert_eq!(s.lit(&l).len(), 3); assert!(l.touch([0.5, 0.8], Some([0.5, 0.8]))); assert_eq!(s.lit(&l).len(), 2);
        let a = s.lit(&l)[0].at; l.touch(a, Some(a)); assert_eq!(s.lit(&l).len(), 1); assert!(l.own_stars());
    }
}

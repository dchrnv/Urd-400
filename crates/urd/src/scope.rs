//! Гистограмма и волна по тому, что сейчас на снимке.
use eframe::egui::{Color32, ColorImage};

pub const SIZE: (usize, usize) = (540, 216);
pub const BACK: Color32 = Color32::from_rgb(10, 10, 11);

pub struct Scope { pub image: ColorImage, /// есть ли провалы в чёрное и пересветы
    pub lost: bool, pub hot: bool }

pub fn draw(img: &image::RgbaImage, wave: bool) -> Scope {
    let all = (img.width() * img.height()) as f32; let (mut lost, mut hot) = (0, 0); for p in img.pixels() { if p.0[..3].iter().any(|v| *v >= 254) { hot += 1; } if p.0[..3].iter().all(|v| *v <= 2) { lost += 1; } }
    let part = |n: i32| n as f32 / all > 0.001; Scope { image: if wave { waves(img) } else { bars(img) }, lost: part(lost), hot: part(hot) }
}

fn paint(px: Vec<[f32; 3]>) -> ColorImage { ColorImage::new([SIZE.0, SIZE.1], px.into_iter().map(|c| { let v = c.map(|v| (v.clamp(0., 1.) * 255.) as u8); Color32::from_rgb(v[0], v[1], v[2]) }).collect()) }
fn back() -> [f32; 3] { [BACK.r(), BACK.g(), BACK.b()].map(|v| v as f32 / 255.) }

fn bars(img: &image::RgbaImage) -> ColorImage {
    let (w, h) = SIZE; let mut n = [[0f32; 256]; 3]; for p in img.pixels() { for k in 0..3 { n[k][p[k] as usize] += 1.; } }
    let soft = n.map(|v| -> [f32; 256] { std::array::from_fn(|i| { let (mut s, mut t) = (0., 0.); for d in -3i32..=3 { let j = i as i32 + d; if (0..256).contains(&j) { let g = 4. - d.abs() as f32; s += v[j as usize] * g; t += g; } } s / t }) });
    // края не в счёт: пересвеченное небо иначе прижмёт всё остальное к полу
    let top = soft.iter().flat_map(|v| v[6..250].iter()).fold(1e-6f32, |a, b| a.max(*b)) * 1.06;
    // цвет зависит от того, какие каналы здесь встретились: красный 1, зелёный 2, синий 4
    const INK: [[f32; 3]; 8] = [[0.; 3], [0.56, 0.24, 0.24], [0.25, 0.50, 0.28], [0.73, 0.67, 0.44], [0.26, 0.34, 0.64], [0.69, 0.46, 0.69], [0.43, 0.76, 0.79], [0.93, 0.95, 1.]]; let b = back(); let mut px = Vec::with_capacity(w * h);
    for y in 0..h { for x in 0..w {
        let at = x as f32 / (w - 1) as f32 * 255.; let i = (at as usize).min(254); let f = at - i as f32; let c: [f32; 3] = std::array::from_fn(|k| (((soft[k][i] * (1. - f) + soft[k][i + 1] * f) / top).min(1.) * h as f32 - (h - 1 - y) as f32).clamp(0., 1.));
        let mut o = [0f32; 3]; for (s, ink) in INK.iter().enumerate() { let share: f32 = (0..3).map(|k| if s >> k & 1 == 1 { c[k] } else { 1. - c[k] }).product(); let ink = if s == 0 { &b } else { ink }; for j in 0..3 { o[j] += ink[j] * share; } } px.push(o);
    } } paint(px)
}

fn waves(img: &image::RgbaImage) -> ColorImage {
    let (w, h) = SIZE; let mut n = [vec![0f32; w * h], vec![0f32; w * h], vec![0f32; w * h]]; let one = w as f32 / img.width() as f32 * 400. / img.height() as f32;
    for (x, _, p) in img.enumerate_pixels() { let c = (x as usize * w / img.width() as usize).min(w - 1); for k in 0..3 { let v = p[k] as f32 / 255. * (h - 5) as f32 + 2.; let i = v as usize; let f = v - i as f32; n[k][(h - 1 - i) * w + c] += one * (1. - f); n[k][(h - 2 - i) * w + c] += one * f; } }
    const INK: [[f32; 3]; 3] = [[1., 0.20, 0.14], [0.18, 0.86, 0.24], [0.22, 0.34, 1.]]; let b = back(); let mut px = Vec::with_capacity(w * h);
    for i in 0..w * h { let d: [f32; 3] = std::array::from_fn(|k| 1. - (-n[k][i] * 0.26).exp()); px.push(std::array::from_fn(|j| b[j] + d[0] * INK[0][j] + d[1] * INK[1][j] + d[2] * INK[2][j])); }
    paint(px)
}

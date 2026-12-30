//! Дымка света: слева направо место на снимке, снизу вверх яркость, три цвета складываются в туман. Что прижалось к верху, то пересвечено.
use eframe::egui::{Color32, ColorImage};

pub const SIZE: (usize, usize) = (288, 132);

fn blur(v: &mut [f32], w: usize, h: usize, r: usize, tall: bool) {
    let (n, m, step, line) = if tall { (h, w, w, 1) } else { (w, h, 1, w) }; let mut t = vec![0.; n];
    for j in 0..m { let at = |i: usize| j * line + i * step; let mut s: f32 = (0..=r.min(n - 1)).map(|i| v[at(i)]).sum(); for (i, t) in t.iter_mut().enumerate() { *t = s / (2 * r + 1) as f32; if i + r + 1 < n { s += v[at(i + r + 1)]; } if i >= r { s -= v[at(i - r)]; } } for i in 0..n { v[at(i)] = t[i]; } }
}

pub fn draw(img: &image::RgbaImage, field: Color32, light: bool) -> ColorImage {
    let (w, h) = SIZE; const EDGE: usize = 7; let mut fog = [vec![0f32; w * h], vec![0f32; w * h], vec![0f32; w * h]]; let (iw, ih) = (img.width() as usize, img.height() as usize); let one = w as f32 / (iw * ih) as f32 * h as f32; let mut hot = vec![0f32; w]; let mut lost = vec![0f32; w];
    for (x, y, p) in img.enumerate_pixels() { let _ = y; let c = (x as usize * w / iw).min(w - 1); for k in 0..3 { let v = p[k] as usize * (h - 2 * EDGE - 1) / 255; fog[k][(h - 1 - EDGE - v) * w + c] += one; } if p.0[..3].iter().any(|v| *v >= 254) { hot[c] += 1. / ih as f32; } if p.0[..3].iter().all(|v| *v <= 2) { lost[c] += 1. / ih as f32; } }
    // плотное ядро и широкий туман вокруг него
    let mut cloud = fog.clone(); for f in &mut fog { for _ in 0..2 { blur(f, w, h, 1, true); blur(f, w, h, 1, false); } } for f in &mut cloud { for _ in 0..3 { blur(f, w, h, 5, true); blur(f, w, h, 7, false); } } for v in [&mut hot, &mut lost] { blur(v, w, 1, 3, false); }
    const INK: [[f32; 3]; 3] = [[0.96, 0.38, 0.30], [0.30, 0.78, 0.48], [0.32, 0.52, 1.]]; let back = [field.r(), field.g(), field.b()].map(|v| v as f32 / 255.); let mut px = Vec::with_capacity(w * h);
    for y in 0..h { for x in 0..w {
        let i = y * w + x; let mut d: [f32; 3] = std::array::from_fn(|k| 0.75 * (1. - (-(fog[k][i].max(0.) * 0.28).powf(0.85)).exp()) + 0.45 * (1. - (-cloud[k][i].max(0.) * 0.18).exp())); let same = d[0].min(d[1]).min(d[2]) * 0.68; for v in &mut d { *v -= same; } // общее для трёх цветов приглушено, иначе всё сливается в белое
        let mut c = [0f32; 3]; for k in 0..3 { for (j, c) in c.iter_mut().enumerate() { *c += INK[k][j] * d[k]; } }
        let edge = |v: f32, far: usize| (v * 6.).min(1.) * (1. - far as f32 / 9.).max(0.); let (a, b) = (edge(hot[x], y), edge(lost[x], h - 1 - y)); let warm = [1., 0.62, 0.30]; let cold = [0.35, 0.55, 1.];
        let o: [f32; 3] = std::array::from_fn(|j| { let v = if light { back[j] * (1. - (1.15 * (d[0] + d[1] + d[2] - c[j])).clamp(0., 1.)) } else { 1. - (1. - back[j]) * (-c[j] * 2.0).exp() }; v + (warm[j] - v) * a + (cold[j] - v) * b }); px.push(Color32::from_rgb((o[0].clamp(0., 1.) * 255.) as u8, (o[1].clamp(0., 1.) * 255.) as u8, (o[2].clamp(0., 1.) * 255.) as u8));
    } }
    ColorImage::new([w, h], px)
}

//! Прямые линии на снимке: по ним находятся горизонт и наклон стен. Отрезок растёт из точек, где край идёт в одну сторону.
//! Мысль из работы LSD (Grompone von Gioi и др., 2010), реализация своя и проще.
use crate::Cut;

/// Концы отрезка в долях длинной стороны, от середины снимка
#[derive(Clone, Copy, Debug)]
pub struct Line { pub a: [f32; 2], pub b: [f32; 2] }
impl Line { fn long(&self) -> f32 { (self.b[0] - self.a[0]).hypot(self.b[1] - self.a[1]) } }

const SIDE: u32 = 900;

pub fn find(img: &image::RgbaImage) -> Vec<Line> {
    let (w0, h0) = img.dimensions(); let k = (SIDE as f32 / w0.max(h0) as f32).min(1.); let (w, h) = (((w0 as f32 * k) as u32).max(8), ((h0 as f32 * k) as u32).max(8)); let small = image::imageops::thumbnail(img, w, h); let (w, h) = (w as usize, h as usize);
    let raw: Vec<f32> = small.pixels().map(|p| 0.3 * p[0] as f32 + 0.59 * p[1] as f32 + 0.11 * p[2] as f32).collect();
    // лёгкое размытие убирает ступеньки
    let pass = |v: &[f32], dx: usize, dy: usize| -> Vec<f32> { (0..w * h).map(|i| { let (x, y) = (i % w, i / w); let at = |s: isize| v[(y as isize + s * dy as isize).clamp(0, h as isize - 1) as usize * w + (x as isize + s * dx as isize).clamp(0, w as isize - 1) as usize]; 0.4 * at(0) + 0.24 * (at(-1) + at(1)) + 0.06 * (at(-2) + at(2)) }).collect() }; let g = pass(&pass(&raw, 1, 0), 0, 1);
    let mut dir = vec![f32::NAN; w * h]; let mut mag = vec![0f32; w * h]; for y in 0..h - 1 { for x in 0..w - 1 { let i = y * w + x; let (a, b, c, d) = (g[i], g[i + 1], g[i + w], g[i + w + 1]); let (gx, gy) = ((b + d - a - c) / 2., (c + d - a - b) / 2.); let m = gx.hypot(gy); if m > 2.6 { mag[i] = m; dir[i] = gy.atan2(gx); } } }
    let mut order: Vec<usize> = (0..w * h).filter(|i| mag[*i] > 0.).collect(); order.sort_by(|a, b| mag[*b].total_cmp(&mag[*a])); let mut used = vec![false; w * h]; let mut out = vec![]; let long = w.max(h) as f32; let near = |a: f32, b: f32| { let d = (a - b).rem_euclid(std::f32::consts::TAU); d.min(std::f32::consts::TAU - d) < 0.33 };
    for s in order {
        if used[s] { continue; } used[s] = true; let mut part = vec![s]; let (mut sx, mut sy) = (dir[s].cos(), dir[s].sin()); let mut n = 0;
        while n < part.len() { let i = part[n]; n += 1; let (x, y) = (i % w, i / w); let now = sy.atan2(sx); for yy in y.saturating_sub(1)..(y + 2).min(h) { for xx in x.saturating_sub(1)..(x + 2).min(w) { let j = yy * w + xx; if !used[j] && mag[j] > 0. && near(dir[j], now) { used[j] = true; part.push(j); sx += dir[j].cos(); sy += dir[j].sin(); } } } }
        if (part.len() as f32) < long * 0.03 { continue; }
        let (mut m, mut cx, mut cy) = (0., 0., 0.); for i in &part { m += mag[*i]; cx += mag[*i] * (i % w) as f32; cy += mag[*i] * (i / w) as f32; } cx /= m; cy /= m; let (mut xx, mut xy, mut yy) = (0., 0., 0.); for i in &part { let (x, y) = ((i % w) as f32 - cx, (i / w) as f32 - cy); xx += mag[*i] * x * x; xy += mag[*i] * x * y; yy += mag[*i] * y * y; }
        let a = 0.5 * (2. * xy).atan2(xx - yy); let (c, s) = (a.cos(), a.sin()); let (mut lo, mut hi, mut thick) = (0f32, 0f32, 0.); for i in &part { let (x, y) = ((i % w) as f32 - cx, (i / w) as f32 - cy); let t = x * c + y * s; lo = lo.min(t); hi = hi.max(t); thick += mag[*i] * (y * c - x * s).powi(2); } let thick = (thick / m).sqrt();
        if hi - lo < long * 0.035 || thick > 1.6 || (part.len() as f32) < (hi - lo) * 0.8 { continue; } let at = |t: f32| [(cx + 0.5 + c * t - w as f32 / 2.) / long, (cy + 0.5 + s * t - h as f32 / 2.) / long]; out.push(Line { a: at(lo), b: at(hi) });
    }
    out.sort_by(|a, b| b.long().total_cmp(&a.long())); out.truncate(400); out
}

/// Горизонт и наклон листа, при которых больше всего линий встаёт прямо. None: прямых линий на снимке мало.
/// `walls`: выправлять и стены; иначе ищется только горизонт
pub fn straighten(lines: &[Line], cut: &Cut, film: [f32; 2], walls: bool) -> Option<(f32, [f32; 2])> {
    let long = film[0].max(film[1]); let a = cut.laying(); let laid = |p: [f32; 2]| [a[0] * p[0] + a[2] * p[1], a[1] * p[0] + a[3] * p[1]]; let o = cut.laid(film).map(|v| v / long); let steep = 0.35 * 2.;
    // насколько отрезок отклонён от ближайшей оси, градусы; второе число: стоит он или лежит
    let off = |l: &([f32; 2], [f32; 2], f32), t: f32, s: [f32; 2]| -> (f32, bool) { let p = [s[0] * steep / o[0], s[1] * steep / o[1]]; let e = |q: [f32; 2]| { let w = (1. - p[0] * q[0] - p[1] * q[1]).max(0.05); [q[0] / w, q[1] / w] }; let (a, b) = (e(l.0), e(l.1)); let d = (b[1] - a[1]).atan2(b[0] - a[0]).to_degrees() + t; let d = d.rem_euclid(180.); if (45. ..135.).contains(&d) { (d - 90., true) } else { (if d > 90. { d - 180. } else { d }, false) } };
    let mut v: Vec<([f32; 2], [f32; 2], f32)> = lines.iter().map(|l| (laid(l.a), laid(l.b), l.long())).collect(); v.retain(|l| off(l, 0., [0.; 2]).0.abs() < 17.); if v.is_empty() { return None; }
    let score = |t: f32, s: [f32; 2]| -> f32 { v.iter().map(|l| { let (d, up) = off(l, t, s); l.2.powf(1.3) * if up { 2.4 } else { 1. } / (1. + (d / 0.7).powi(2)) }).sum::<f32>() }; let all: f32 = v.iter().map(|l| l.2.powf(1.3)).sum();
    // прямой снимок и малый наклон вероятнее: иначе случайные линии утащат
    let cost = |t: f32, s: [f32; 2]| score(t, s) - all * (0.012 * t.abs() + 0.06 * (s[0].abs() * 2.5 + s[1].abs()));
    let mut best = (f32::MIN, 0., [0.; 2]); for i in -28..=28 { for j in -10..=10 { let (t, s) = (i as f32 * 0.5, [0., j as f32 * 0.1]); let c = cost(t, s); if c > best.0 { best = (c, t, s); } } }
    let (mut dt, mut ds) = (0.5, 0.1); while dt > 0.02 { let (_, t, s) = best; let mut moved = false; for (t, s) in [(t + dt, s), (t - dt, s), (t, [s[0] + ds, s[1]]), (t, [s[0] - ds, s[1]]), (t, [s[0], s[1] + ds]), (t, [s[0], s[1] - ds])] { if s.iter().any(|v| v.abs() > 1.) { continue; } let c = cost(t, s); if c > best.0 { best = (c, t, s); moved = true; } } if !moved { dt /= 2.; ds /= 2.; } }
    let (_, t, s) = best; let good: f32 = v.iter().filter(|l| off(l, t, s).0.abs() < 1.2).map(|l| l.2).sum(); let sum: f32 = v.iter().map(|l| l.2).sum(); if good < 0.55 || good < sum * 0.24 { return None; }
    Some((t, if walls { s } else { cut.slant }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_the_tilt() {
        // дом с окнами, снятый с наклоном и перспективой
        let film = [36000., 24000.]; let want = Cut { turn: 4., slant: [0., 0.5], ..Cut::default() }; let w = want.window(film);
        let img = image::RgbaImage::from_fn(900, 600, |x, y| { let u = w.sheet([(x as f32 + 0.5) / 900., (y as f32 + 0.5) / 600.]); let (a, b) = (u[0] * 9., u[1] * 6.); let v = if a.fract() > 0.3 && a.fract() < 0.7 && b.fract() > 0.2 && b.fract() < 0.8 { 60 } else { 190 }; image::Rgba([v, v, v, 255]) });
        let l = find(&img); let (t, s) = straighten(&l, &Cut::default(), film, true).unwrap(); assert!((t - 4.).abs() < 0.3 && (s[1] - 0.5).abs() < 0.08 && s[0].abs() < 0.08, "{t} {s:?}");
        let flat = image::RgbaImage::from_pixel(300, 200, image::Rgba([90, 90, 90, 255])); assert!(straighten(&find(&flat), &Cut::default(), film, false).is_none());
    }
}

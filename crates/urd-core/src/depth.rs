//! Карта глубины по одному снимку: что ближе, что дальше.
//! Сеть MiDaS v2.1 small (Intel ISL, лицензия MIT): `data/depth.net` её строение, `data/depth.bin` веса по байту на число. Здесь то, что её выполняет.
//! Карта сети мала и размыта, поэтому края уточняются по самому снимку: управляемый фильтр (He, Sun, Tang, 2010), реализация своя.

use crate::{figure, net::{Net, T, stretch}};
use image::RgbaImage;

const SIDE: usize = 256;
static DEPTH: Net = Net { ops: include_str!("../data/depth.net"), weights: include_bytes!("../data/depth.bin") };

/// Глубина снимка: 1 совсем близко, 0 далеко
/// `man`: доля человека в каждой точке, если на снимке есть люди
pub struct Depth { pub w: usize, pub h: usize, pub z: Vec<f32>, rgb: [Vec<f32>; 3], man: Option<Vec<f32>>, fine: Option<figure::Fine>,
    /// 0 пейзаж: глубина тянется плавной лестницей; 1 портрет: ближнее обрывается резко, за ним пустота
    pub scene: f32 }

/// Среднее по квадрату со стороной 2r+1
pub(crate) fn mean(a: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let pass = |a: &[f32], w: usize, h: usize| { let mut o = vec![0f32; w * h]; for y in 0..h { let l = &a[y * w..][..w]; let mut s: f64 = l[..r.min(w)].iter().map(|v| *v as f64).sum(); for x in 0..w { if x + r < w { s += l[x + r] as f64; } if x > r { s -= l[x - r - 1] as f64; } let n = (x + r).min(w - 1) - x.saturating_sub(r) + 1; o[x * h + y] = (s / n as f64) as f32; } } o };
    pass(&pass(a, w, h), h, w)
}

/// Управляемый фильтр по трём цветам: край `z` ставится туда, где край на снимке
fn guide(z: &[f32], g: &[Vec<f32>; 3], w: usize, h: usize, r: usize, eps: f32) -> Vec<f32> {
    let (a, b) = lean(z, g, w, h, r, eps); (0..w * h).map(|i| (a[0][i] * g[0][i] + a[1][i] * g[1][i] + a[2][i] * g[2][i] + b[i]).clamp(0., 1.)).collect()
}
/// Как `z` выражается через цвет в каждой точке: множители трёх цветов и добавка. По ним край можно провести и на снимке большего размера
fn lean(z: &[f32], g: &[Vec<f32>; 3], w: usize, h: usize, r: usize, eps: f32) -> ([Vec<f32>; 3], Vec<f32>) {
    let mul = |a: &[f32], b: &[f32]| -> Vec<f32> { a.iter().zip(b).map(|(a, b)| a * b).collect() }; let m = |a: &[f32]| mean(a, w, h, r);
    let (mz, mg) = (m(z), [m(&g[0]), m(&g[1]), m(&g[2])]); let gz = [m(&mul(&g[0], z)), m(&mul(&g[1], z)), m(&mul(&g[2], z))];
    let gg = [(0, 0), (0, 1), (0, 2), (1, 1), (1, 2), (2, 2)].map(|(i, j)| m(&mul(&g[i], &g[j])));
    let mut a = [vec![0f32; w * h], vec![0f32; w * h], vec![0f32; w * h]]; let mut b = vec![0f32; w * h];
    for i in 0..w * h {
        let k = |n: usize, p: usize, q: usize| gg[n][i] - mg[p][i] * mg[q][i]; let (rr, rg, rb, gg_, gb, bb) = (k(0, 0, 0) + eps, k(1, 0, 1), k(2, 0, 2), k(3, 1, 1) + eps, k(4, 1, 2), k(5, 2, 2) + eps); let c = [0, 1, 2].map(|n| gz[n][i] - mg[n][i] * mz[i]);
        let (x, y, t) = (gg_ * bb - gb * gb, gb * rb - rg * bb, rg * gb - gg_ * rb); let d = 1. / (rr * x + rg * y + rb * t).max(1e-12);
        let v = [d * (x * c[0] + y * c[1] + t * c[2]), d * (y * c[0] + (rr * bb - rb * rb) * c[1] + (rb * rg - rr * gb) * c[2]), d * (t * c[0] + (rb * rg - rr * gb) * c[1] + (rr * gg_ - rg * rg) * c[2])];
        b[i] = mz[i]; for n in 0..3 { a[n][i] = v[n]; b[i] -= v[n] * mg[n][i]; }
    }
    ([m(&a[0]), m(&a[1]), m(&a[2])], m(&b))
}

/// Насколько высветлить тёмный снимок, чтобы сеть разглядела тени
fn lift(rgb: &[f32]) -> f32 { let mid = rgb.iter().sum::<f32>() / rgb.len() as f32; (0.42f32.ln() / mid.clamp(0.02, 0.98).ln()).clamp(0.45, 1.) }

/// Глубина фона, как если бы людей не было: человек убирается, место за ним зарастает, и сеть смотрит ещё раз.
/// Ответы двух взглядов приводятся друг к другу по тем местам, где человека и так не было
fn behind(rgb: &[Vec<f32>; 3], m: &[f32], raw: &[f32], (lo, k): (f32, f32), lift: f32, w: usize, h: usize) -> Vec<f32> {
    let long = w.max(h); let near = mean(m, w, h, (long / 200).max(1)); let mut have: Vec<f32> = near.iter().map(|n| if *n < 0.01 { 1. } else { 0. }).collect(); let mut fill = rgb.clone(); let mut r = 2;
    while r < long && have.contains(&0.) { let q = mean(&have, w, h, r); for c in &mut fill { let s = mean(&c.iter().zip(&have).map(|(c, q)| c * q).collect::<Vec<_>>(), w, h, r); for i in 0..w * h { if have[i] == 0. && q[i] > 0.05 { c[i] = s[i] / q[i]; } } } for i in 0..w * h { if q[i] > 0.05 { have[i] = 1.; } } r *= 2; }
    let to = |v: &[f32]| { let soft = mean(v, w, h, (long / SIDE / 2).max(1)); stretch(&T { c: 1, h, w, d: soft }, SIDE, SIDE).d }; let new = DEPTH.run(T { c: 3, h: SIDE, w: SIDE, d: fill.iter().flat_map(|c| to(c)).map(|v| v.max(0.).powf(lift)).collect() }).d;
    let far = mean(&to(m), SIDE, SIDE, SIDE / 14); let (mut n, mut x, mut y, mut xx, mut xy) = (0f64, 0f64, 0f64, 0f64, 0f64); for i in 0..SIDE * SIDE { if far[i] < 0.002 { let (a, b) = (new[i] as f64, raw[i] as f64); n += 1.; x += a; y += b; xx += a * a; xy += a * b; } }
    let slope = if n > 500. { ((n * xy - x * y) / (n * xx - x * x).max(1e-9)).clamp(0.3, 3.) } else { 1. }; let shift = if n > 0. { (y - slope * x) / n } else { 0. };
    let z: Vec<f32> = new.iter().map(|v| ((*v * slope as f32 + shift as f32 - lo) * k).clamp(0., 1.)).collect(); guide(&stretch(&T { c: 1, h: SIDE, w: SIDE, d: z }, h, w).d, &fill, w, h, (long / 60).max(2), 6e-3)
}

/// Портрет или пейзаж: насколько резки самые крутые обрывы карты, если смотреть на неё в мелком размере
fn scene(z: &[f32], w: usize, h: usize) -> f32 {
    let n = SIDE; let small = stretch(&T { c: 1, h, w, d: mean(z, w, h, (w.max(h) / n / 2).max(1)) }, n, n).d; let mut jump = Vec::with_capacity(n * n);
    for y in 0..n - 1 { for x in 0..n - 1 { let i = y * n + x; jump.push((small[i + 1] - small[i]).abs().max((small[i + n] - small[i]).abs())); } } jump.sort_by(f32::total_cmp);
    let t = ((jump[jump.len() * 99 / 100] - 0.045) / 0.065).clamp(0., 1.); t * t * (3. - 2. * t)
}

pub fn look(img: &RgbaImage) -> Depth {
    let tiny = image::imageops::resize(&image::imageops::thumbnail(img, (img.width()).min(1024), (img.height()).min(1024)), SIDE as u32, SIDE as u32, image::imageops::FilterType::Triangle);
    let mut rgb = vec![0f32; 3 * SIDE * SIDE]; for (i, p) in tiny.pixels().enumerate() { for c in 0..3 { rgb[c * SIDE * SIDE + i] = p[c] as f32 / 255.; } }
    let lift = lift(&rgb); let raw = DEPTH.run(T { c: 3, h: SIDE, w: SIDE, d: rgb.iter().map(|v| v.powf(lift)).collect() }).d; let mut z = raw.clone(); let mut s = z.clone(); s.sort_by(f32::total_cmp); let (lo, hi) = (s[s.len() / 200], s[s.len() - 1 - s.len() / 200]); let k = 1. / (hi - lo).max(1e-6); z.iter_mut().for_each(|v| *v = ((*v - lo) * k).clamp(0., 1.));
    let scale = (1024. / img.width().max(img.height()) as f32).min(1.); let (w, h) = (((img.width() as f32 * scale) as usize).max(8), ((img.height() as f32 * scale) as usize).max(8));
    let small = image::imageops::thumbnail(img, w as u32, h as u32); let rgb = [0, 1, 2].map(|c| small.pixels().map(|p| p[c] as f32 / 255.).collect::<Vec<f32>>());
    // сеть отвечает в квадрате, снимок редко квадратный
    let z = stretch(&T { c: 1, h: SIDE, w: SIDE, d: z }, h, w).d; let mut z = guide(&z, &rgb, w, h, (w.max(h) / 60).max(2), 6e-3);
    let fine = figure::people(img).map(|m| figure::strands(img, &m));
    let man = fine.as_ref().map(|f| { let (fw, fh) = (f.img.width() as usize, f.img.height() as usize); let soft = mean(&f.a, fw, fh, fw / w / 2); (0..w * h).map(|i| soft[((i / w) * 2 + 1) * fh / h / 2 * fw + ((i % w) * 2 + 1) * fw / w / 2]).collect::<Vec<f32>>() });
    // у края человека глубина не плавная: точка либо на нём, либо за ним
    if let Some(m) = &man {
        let long = w.max(h); let share = |q: &[f32], r: usize| { let zq: Vec<f32> = q.iter().zip(&z).map(|(q, z)| q * z).collect(); (mean(&zq, w, h, r), mean(q, w, h, r)) };
        let on = share(&m.iter().map(|m| m.powi(4)).collect::<Vec<_>>(), (long / 40).max(2)); let back = behind(&rgb, m, &raw, (lo, k), lift, w, h);
        // когда человек занимает треть кадра и больше, фон целиком из второй карты; иначе первой карте верим только в том, что на одном расстоянии с фигурой (ноги, камень под ними), и не вплотную к ней: там карта испорчена самой фигурой
        let close = ((m.iter().sum::<f32>() / m.len() as f32 - 0.27) / 0.1).clamp(0., 1.);
        let halo = mean(m, w, h, (long / 18).max(2)); let mut body: Vec<f32> = z.iter().zip(m).filter(|(_, m)| **m > 0.9).step_by(7).map(|(z, _)| *z).collect(); body.sort_by(f32::total_cmp); let body = body.get(body.len() / 2).copied().unwrap_or(1.);
        for i in 0..w * h { let alike = ((0.38 - (z[i] - body).abs()) / 0.18).clamp(0., 1.); let t = (halo[i] / 0.3).clamp(0., 1.).max(1. - alike).max(close); let back = back[i] * t + z[i] * (1. - t); let own = if m[i] > 0.98 || on.1[i] <= 0.02 { z[i] } else { on.0[i] / on.1[i] }; z[i] = back * (1. - m[i]) + own * m[i]; }
    }
    // заметная фигура среди пейзажа: важны оба, поэтому не меньше середины
    let big = man.as_ref().map_or(0., |m| ((m.iter().sum::<f32>() / m.len() as f32 - 0.03) / 0.05).clamp(0., 1.)); let scene = scene(&z, w, h).max(0.4 * big); Depth { w, h, z, rgb, man, fine, scene }
}

/// Небо: от верхнего края вниз, пока не встретится крутой перепад или что-то ближе. Из всех порогов берётся тот, при котором небо и земля внутри себя ровнее всего
/// (мысль: Y. Shen, Q. Wang, «Sky Region Detection in a Single Image», 2013; реализация своя)
fn sky(d: &Depth) -> Option<Vec<f32>> {
    let (w, h) = (d.w, d.h); let n = w * h; let soft: Vec<Vec<f32>> = d.rgb.iter().map(|c| mean(c, w, h, 1)).collect(); let y: Vec<f32> = (0..n).map(|i| 0.3 * soft[0][i] + 0.59 * soft[1][i] + 0.11 * soft[2][i]).collect();
    let steep: Vec<f32> = (0..n).map(|i| { let (x, r) = (i % w, i / w); if x == 0 || r == 0 || x + 1 == w || r + 1 == h { return 0.; } (y[i + 1] - y[i - 1]).hypot(y[i + w] - y[i - w]) }).collect();
    let mut best: Option<(f32, Vec<usize>)> = None;
    for t in 0..14 {
        let t = 0.03 * 1.17f32.powi(t); let edge: Vec<usize> = (0..w).map(|x| (0..h).find(|r| steep[r * w + x] > t || d.z[r * w + x] > 0.3).unwrap_or(h)).collect(); let area = edge.iter().sum::<usize>(); if area * 40 < n || area * 20 > n * 19 { continue; }
        let mut s = [[0f64; 7]; 2]; for x in 0..w { for r in (0..h).step_by(3) { let i = r * w + x; let k = &mut s[(r >= edge[x]) as usize]; k[6] += 1.; for c in 0..3 { let v = soft[c][i] as f64; k[c] += v; k[c + 3] += v * v; } } }
        let var = |k: &[f64; 7]| (0..3).map(|c| k[c + 3] / k[6].max(1.) - (k[c] / k[6].max(1.)).powi(2)).sum::<f64>(); let score = 1. / (2. * var(&s[0]) + var(&s[1]) + 1e-4) as f32; if best.as_ref().is_none_or(|b| score > b.0) { best = Some((score, edge)); }
    }
    let (_, edge) = best?; let on = |i: usize| i / w < edge[i % w]; let avg = |v: &[f32], q: bool| { let (mut s, mut c) = (0f64, 0f64); for i in (0..n).filter(|i| on(*i) == q) { s += v[i] as f64; c += 1.; } (s / c.max(1.)) as f32 };
    // небо далеко (закатное хотя бы очень далеко), светлее земли и без мелкой пестроты; иначе это стена или лес
    if avg(&d.z, true) > 0.16 || (avg(&y, true) < avg(&y, false) + 0.06 && avg(&d.z, true) > 0.012) || avg(&steep, true) > 0.05 { return None; }
    // просветы между ветками и куски за столбами: тот же цвет рядом с найденным небом и та же даль
    let mut hard: Vec<f32> = (0..n).map(|i| if on(i) { 1. } else { 0. }).collect(); let r = (w.max(h) / 50).max(3); let mut far: Vec<f32> = (0..n).filter(|i| on(*i)).step_by(7).map(|i| d.z[i]).collect(); far.sort_by(f32::total_cmp); let far = far.get(far.len() * 95 / 100).map_or(0.1, |z| z + 0.03).min(0.3); let mut count = 0;
    for _ in 0..40 { let m = mean(&hard, w, h, r); let c: Vec<Vec<f32>> = soft.iter().map(|c| mean(&c.iter().zip(&hard).map(|(c, a)| c * a).collect::<Vec<_>>(), w, h, r)).collect(); for i in 0..n { if hard[i] == 0. && m[i] > if d.z[i] < far { 0.12 } else { 0.06 } && steep[i] < 0.12 && (0..3).map(|k| (d.rgb[k][i] - c[k][i] / m[i]).powi(2)).sum::<f32>() < if d.z[i] < 0.012 { 0.05 } else if d.z[i] < far { 0.012 } else if d.z[i] < 0.75 && (d.rgb[2][i] > d.rgb[0][i] + 0.12 || y[i] > 0.8) { 0.004 } else { 0. } { hard[i] = 1.; } } let now = hard.iter().filter(|a| **a > 0.).count(); if now - count < n / 5000 { break; } count = now; }
    // дырки в облаках закрываются, а ветки темнее неба и остаются
    for _ in 0..12 { let m = mean(&hard, w, h, r); let l = mean(&y.iter().zip(&hard).map(|(c, a)| c * a).collect::<Vec<_>>(), w, h, r); let mut n = 0; for i in 0..hard.len() { if hard[i] == 0. && m[i] > 0.45 && d.z[i] < far && y[i] > 0.8 * l[i] / m[i] { hard[i] = 1.; n += 1; } } if n < 20 { break; } }
    if let Some(m) = &d.man { hard.iter_mut().zip(m).for_each(|(a, m)| *a *= 1. - m); }
    Some(guide(&hard, &d.rgb, w, h, (w.max(h) / 150).max(2), 4e-4).into_iter().zip(mean(&hard, w, h, (w.max(h) / 150).max(2))).map(|(a, m)| if m < 0.01 { 0. } else { ((a - 0.12) / 0.76).clamp(0., 1.) }).collect())
}

impl Depth {
    pub fn sky(&self) -> Option<Vec<f32>> { sky(self) }
    /// Какая доля снимка дальше каждой из двадцати глубин
    pub fn ranks(&self) -> [f32; 20] { let mut n = [0f32; 20]; let mut all = 0.; for z in self.z.iter().step_by(1 + self.z.len() / 40_000) { all += 1.; for (i, n) in n.iter_mut().enumerate() { if *z < i as f32 / 19. { *n += 1.; } } } n.map(|v| v / f32::max(all, 1.)) }
    /// Та же глубина для уменьшенного снимка, который обрезан до размера `a` на `b`; `top`: какая доля лишнего срезана сверху
    pub fn cover(&self, a: usize, b: usize, top: f32) -> Depth {
        let k = (a as f32 / self.w as f32).max(b as f32 / self.h as f32); let (dx, dy) = ((self.w as f32 * k - a as f32) / 2., (self.h as f32 * k - b as f32) * top);
        let at = |v: &[f32]| (0..a * b).map(|i| { let (x, y) = (((i % a) as f32 + 0.5 + dx) / k, ((i / a) as f32 + 0.5 + dy) / k); v[(y as usize).min(self.h - 1) * self.w + (x as usize).min(self.w - 1)] }).collect::<Vec<f32>>();
        Depth { w: a, h: b, z: at(&self.z), rgb: [at(&self.rgb[0]), at(&self.rgb[1]), at(&self.rgb[2])], man: self.man.as_deref().map(at), fine: None, scene: self.scene }
    }
    /// Силуэт предмета по одной глубине. Граница ищется там, где на снимке меньше всего промежуточной глубины, а край уточняется по цвету.
    fn thing(&self, zf: f32) -> Vec<f32> {
        const N: usize = 48; let (w, h) = (self.w, self.h);
        // для каждого порога: насколько круто обрывается глубина вдоль его границы
        let (mut steep, mut count) = ([0f32; N], [0f32; N]);
        for y in 0..h - 1 { for x in 0..w - 1 { let z = self.z[y * w + x]; for n in [self.z[y * w + x + 1], self.z[(y + 1) * w + x]] {
            let (a, b) = ((z.min(n) * N as f32).ceil() as usize, (z.max(n) * N as f32).ceil() as usize); for t in a..b.min(N) { steep[t] += (z - n).abs().min(0.05); count[t] += 1.; } } } }
        let few = (w + h) as f32 * 0.12; let score = |t: usize| { let (mut s, mut c) = (0., 0.); for i in t.saturating_sub(1)..=(t + 1).min(N - 1) { s += steep[i]; c += count[i]; } if c < few * 3. { 0. } else { s / c } };
        let (lo, hi) = (((zf * 0.22).max(0.03) * N as f32).ceil() as usize, ((zf - 0.10).max(0.04) * N as f32) as usize);
        let cut = (lo.min(hi)..=hi).max_by(|a, b| score(*a).total_cmp(&score(*b))).unwrap_or(hi) as f32 / N as f32;
        let r = (w.max(h) / 64).max(2); let hard: Vec<f32> = self.z.iter().map(|z| if *z > cut { 1. } else { 0. }).collect(); let edge = guide(&hard, &self.rgb, w, h, r, 2e-5);
        edge.iter().zip(mean(&hard, w, h, r)).map(|(e, m)| if m < 0.02 { 0. } else if m > 0.98 { 1. } else { ((e - 0.12) / 0.70).clamp(0., 1.) }).collect()
    }
    /// Силуэт того, на что навели: люди по своей сети, а предмет по глубине и только если его надо вырезать (`cut`). Иначе слои перетекают друг в друга без границы.
    /// Возвращает тройки (глубина; доля предмета; он же с запасом наружу) и то, как край выражается через цвет
    pub fn figure(&self, zf: f32, cut: bool) -> (Vec<[u8; 4]>, Vec<[f32; 4]>) {
        let (w, h) = (self.w, self.h); let people = self.people(zf); let known = people.is_some(); let front = self.crowd_at(|z| z - zf >= 0.25); let mut a = people.unwrap_or_else(|| if front.is_some() || !cut { vec![0.; w * h] } else { self.thing(zf) }); let long = w.max(h);
        // кто ближе резкости, из картинки вынимается: размытым он ляжет поверх
        if let Some(f) = &front { a.iter_mut().zip(mean(f, w, h, (long / 100).max(2))).for_each(|(a, f)| if f > 0.002 { *a = 0. }); }
        let r = (long / if known { 220 } else { 64 }).max(2); let gone: Vec<f32> = match &front { Some(f) => a.iter().zip(f).map(|(a, f)| a.max(*f)).collect(), None => a.clone() }; let wide = mean(&gone, w, h, r); let (k, b) = lean(&a, &self.rgb, w, h, (long / 200).max(2), 1e-4);
        // у размытого человека переходной глубины нет: точка либо его, либо фона
        let mut z = self.z.clone(); if let Some(f) = &front { let r = (long / 100).max(2); let part = |k: &dyn Fn(f32) -> f32| { let q: Vec<f32> = f.iter().map(|f| k(*f)).collect(); (mean(&q.iter().zip(&self.z).map(|(q, z)| q * z).collect::<Vec<_>>(), w, h, r), mean(&q, w, h, r)) }; let (on, off) = (part(&|f| if f > 0.95 { 1. } else { 0. }), part(&|f| if f < 0.02 { 1. } else { 0. }));
            for i in 0..w * h { if f[i] < 0.02 || f[i] > 0.95 { continue; } let n = if f[i] > 0.5 { &on } else { &off }; if n.1[i] > 1e-3 { z[i] = n.0[i] / n.1[i]; } } }
        // человек резок весь: рука и камера в руке не расплываются
        (a.iter().zip(wide).zip(&z).map(|((e, m), z)| [((if known { z + (zf - z) * e } else { *z }) * 255.).round() as u8, (e * 255.).round() as u8, ((m * if known { 12. } else { 25. }).min(1.) * 255.) as u8, 255]).collect(), (0..w * h).map(|i| [k[0][i], k[1][i], k[2][i], b[i]]).collect())
    }
    /// Край людей в крупном размере, если на них навели: размер, доля человека и, для снимков ещё крупнее, как она выражается через цвет
    pub fn fine(&self, zf: f32, long: u32) -> Option<(u32, u32, Vec<u8>, Option<Vec<[f32; 4]>>)> {
        let f = self.fine.as_ref()?; self.people(zf)?; let (w, h) = f.img.dimensions(); let px = f.a.iter().flat_map(|a| [(a * 255.).round() as u8; 4]).collect();
        let k = (long as f32 > w.max(h) as f32 * 1.3).then(|| { let rgb = [0, 1, 2].map(|c| f.img.pixels().map(|p| p[c] as f32 / 255.).collect::<Vec<f32>>()); let n = (w * h) as usize; let (k, b) = lean(&f.a, &rgb, w as usize, h as usize, 2, 1e-5); (0..n).map(|i| [k[0][i], k[1][i], k[2][i], b[i]]).collect() });
        Some((w, h, px, k))
    }
    /// Отдельные фигуры: их точки
    fn crowd(&self) -> Vec<Vec<usize>> {
        let Some(m) = &self.man else { return vec![] }; let (w, h) = (self.w, self.h); let mut seen = vec![false; w * h]; let mut all = vec![];
        for s in 0..w * h { if seen[s] || m[s] < 0.5 { continue; } let (mut one, mut i) = (vec![s], 0); seen[s] = true;
            while i < one.len() { let p = one[i]; i += 1; let (x, y) = (p % w, p / w); for (ok, q) in [(x > 0, p.wrapping_sub(1)), (x + 1 < w, p + 1), (y > 0, p.wrapping_sub(w)), (y + 1 < h, p + w)] { if ok && !seen[q] && m[q] >= 0.5 { seen[q] = true; one.push(q); } } }
            if one.len() > w * h / 400 { all.push(one); } }
        all.sort_by_key(|o| std::cmp::Reverse(o.len())); all
    }
    fn typical(&self, one: &[usize]) -> f32 { let mut v: Vec<f32> = one.iter().step_by(1 + one.len() / 5000).map(|p| self.z[*p]).collect(); v.sort_by(f32::total_cmp); v[v.len() / 2] }
    /// Люди, на которых навели; кто заметно ближе или дальше, не в счёт
    fn people(&self, zf: f32) -> Option<Vec<f32>> { self.crowd_at(|z| (z - zf).abs() < 0.25) }
    /// Доля человека, но только у фигур с подходящей глубиной
    fn crowd_at(&self, fits: impl Fn(f32) -> bool) -> Option<Vec<f32>> {
        let (w, h) = (self.w, self.h); let (these, other): (Vec<_>, Vec<_>) = self.crowd().into_iter().partition(|o| fits(self.typical(o))); if these.is_empty() { return None; } let m = self.man.as_ref()?;
        let mark = |v: &[Vec<usize>]| { let mut a = vec![0f32; w * h]; for p in v.iter().flatten() { a[*p] = 1.; } mean(&a, w, h, (w.max(h) / 60).max(2)) }; let (yes, no) = (mark(&these), mark(&other));
        Some(m.iter().zip(yes.iter().zip(no)).map(|(m, (y, n))| if *y > n { *m } else { 0. }).collect())
    }
    /// Доля человека в каждой точке, с волосами: размер и числа
    pub fn hair(&self) -> Option<(u32, u32, &[f32])> { self.fine.as_ref().map(|f| (f.img.width(), f.img.height(), f.a.as_slice())) }
    /// Есть ли на снимке люди
    pub fn anyone(&self) -> bool { self.man.is_some() && !self.crowd().is_empty() }
    pub fn at(&self, x: f32, y: f32) -> f32 { let (x, y) = ((x.clamp(0., 1.) * (self.w - 1) as f32) as usize, (y.clamp(0., 1.) * (self.h - 1) as f32) as usize); self.z[y * self.w + x] }
    /// Куда навести, если не просили: на человека, а без людей на самое близкое из того, что в середине кадра
    pub fn subject(&self) -> [f32; 3] {
        // лицо обычно в верхней трети фигуры
        if let Some(o) = self.crowd().first() { let (mut lo, mut hi) = (self.h, 0); for p in o { lo = lo.min(p / self.w); hi = hi.max(p / self.w); } let y = lo + (hi - lo) / 5; let row: Vec<usize> = o.iter().filter(|p| **p / self.w == y).map(|p| p % self.w).collect(); let x = row.iter().sum::<usize>() / row.len().max(1); return [x as f32 / self.w as f32, y as f32 / self.h as f32, self.typical(o)]; }
        let mut v = vec![]; for y in self.h / 5..self.h * 4 / 5 { for x in self.w / 5..self.w * 4 / 5 { v.push(self.z[y * self.w + x]); } } v.sort_by(f32::total_cmp); let z = v[v.len() * 85 / 100];
        let (mut sx, mut sy, mut n) = (0., 0., 0.); for y in 0..self.h { for x in 0..self.w { if (self.z[y * self.w + x] - z).abs() < 0.12 { sx += x as f64; sy += y as f64; n += 1.; } } }
        if n < 1. { [0.5, 0.5, z] } else { [(sx / n / self.w as f64) as f32, (sy / n / self.h as f64) as f32, z] }
    }
}

#[cfg(test)]
mod tests {
    /// Веса и описание сети сходятся, ответ не зависит от числа потоков и лежит от 0 до 1
    #[test]
    fn depth_answers() {
        let img = image::RgbaImage::from_fn(300, 200, |x, y| { let near = (x as i32 - 150).pow(2) + (y as i32 - 120).pow(2) < 3600; if near { image::Rgba([190, 120, 90, 255]) } else { image::Rgba([90, 130, (y / 2 + 110) as u8, 255]) } });
        let d = super::look(&img); assert_eq!((d.w, d.h), (300, 200)); assert!(d.z.iter().all(|z| (0. ..=1.).contains(z))); assert!(d.z.iter().cloned().fold(0., f32::max) > 0.8);
    }
}

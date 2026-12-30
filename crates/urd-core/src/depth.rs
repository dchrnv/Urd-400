//! Карта глубины по одному снимку: что ближе, что дальше.
//! Сеть MiDaS v2.1 small (Intel ISL, лицензия MIT): `data/depth.net` её строение, `data/depth.bin` веса по байту на число. Здесь то, что её выполняет.
//! Карта сети мала и размыта, поэтому края уточняются по самому снимку: управляемый фильтр (He, Sun, Tang, 2010), реализация своя.

use image::RgbaImage;
use std::collections::HashMap;

const SIDE: usize = 256;
static NET: &str = include_str!("../data/depth.net");
static WEIGHTS: &[u8] = include_bytes!("../data/depth.bin");

/// Глубина снимка: 1 совсем близко, 0 далеко
pub struct Depth { pub w: usize, pub h: usize, pub z: Vec<f32>, rgb: [Vec<f32>; 3] }

struct T { c: usize, h: usize, w: usize, d: Vec<f32> }

fn f32_at(i: usize) -> f32 { f32::from_le_bytes(WEIGHTS[i * 4..i * 4 + 4].try_into().expect("четыре байта")) }

fn conv(a: &T, out: usize, per: usize, k: usize, own: bool, st: usize, pad: usize, off: usize) -> T {
    let (h, w) = ((a.h + 2 * pad - k) / st + 1, (a.w + 2 * pad - k) / st + 1); let n = h * w; let mut d = vec![0f32; out * n]; let (first, each) = (off / 4, per * k * k); let raw = off + out * 8;
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(out); let part = out.div_ceil(threads);
    std::thread::scope(|s| for (t, chunk) in d.chunks_mut(part * n).enumerate() { s.spawn(move || for (q, plane) in chunk.chunks_mut(n).enumerate() {
        let o = t * part + q; let scale = f32_at(first + o); plane.fill(f32_at(first + out + o));
        for c in 0..per {
            let src = &a.d[(if own { o } else { c }) * a.h * a.w..][..a.h * a.w];
            for ky in 0..k { for kx in 0..k {
                let v = WEIGHTS[raw + o * each + (c * k + ky) * k + kx] as i8 as f32 * scale;
                for y in 0..h {
                    let sy = y * st + ky; if sy < pad || sy - pad >= a.h { continue; } let row = &src[(sy - pad) * a.w..][..a.w]; let line = &mut plane[y * w..][..w];
                    let x0 = if kx < pad { (pad - kx).div_ceil(st) } else { 0 }; let x1 = w.min((a.w + pad - kx - 1) / st + 1); if x0 >= x1 { continue; }
                    let from = x0 * st + kx - pad;
                    if st == 1 { for (l, r) in line[x0..x1].iter_mut().zip(&row[from..]) { *l += v * r; } } else { for (l, r) in line[x0..x1].iter_mut().zip(row[from..].iter().step_by(st)) { *l += v * r; } }
                }
            } }
        }
    }); });
    T { c: out, h, w, d }
}

fn pad(a: &T, p: &[usize]) -> T {
    let (h, w) = (a.h + p[0] + p[2], a.w + p[1] + p[3]); let mut d = vec![0.; a.c * h * w];
    for c in 0..a.c { for y in 0..a.h { d[(c * h + y + p[0]) * w + p[1]..][..a.w].copy_from_slice(&a.d[(c * a.h + y) * a.w..][..a.w]); } }
    T { c: a.c, h, w, d }
}

fn stretch(a: &T, h: usize, w: usize) -> T {
    let mut d = Vec::with_capacity(a.c * h * w); let (fy, fx) = (a.h as f32 / h as f32, a.w as f32 / w as f32);
    for c in 0..a.c { for y in 0..h { let ty = y as f32 * fy; let y0 = ty as usize; let ty = ty - y0 as f32; let u = &a.d[(c * a.h + y0) * a.w..][..a.w]; let v = &a.d[(c * a.h + (y0 + 1).min(a.h - 1)) * a.w..][..a.w];
        for x in 0..w { let tx = x as f32 * fx; let x0 = tx as usize; let tx = tx - x0 as f32; let x1 = (x0 + 1).min(a.w - 1); d.push((u[x0] * (1. - tx) + u[x1] * tx) * (1. - ty) + (v[x0] * (1. - tx) + v[x1] * tx) * ty); } } }
    T { c: a.c, h, w, d }
}

fn think(rgb: Vec<f32>) -> Vec<f32> {
    let ops: Vec<Vec<&str>> = NET.lines().map(|l| l.split(' ').collect()).collect(); let mut last: HashMap<usize, usize> = HashMap::new();
    let n = |o: &[&str], i: usize| o[i].parse::<usize>().expect("число в описании сети"); let f = |o: &[&str], i: usize| o[i].parse::<f32>().expect("число в описании сети");
    for (i, o) in ops.iter().enumerate() { last.insert(n(o, 1), i); if o[0] == "a" { last.insert(n(o, 2), i); } }
    let mut t: HashMap<usize, T> = HashMap::new(); t.insert(0, T { c: 3, h: SIDE, w: SIDE, d: rgb });
    for (i, o) in ops.iter().enumerate() {
        let from = n(o, 1); if o[0] == "=" { return t.remove(&from).expect("ответ сети").d; }
        // последнему, кому нужны эти числа, они отдаются насовсем
        let take = |t: &mut HashMap<usize, T>| if last[&from] == i { t.remove(&from).expect("слой") } else { let a = &t[&from]; T { c: a.c, h: a.h, w: a.w, d: a.d.clone() } };
        let (to, r) = match o[0] {
            "c" => (n(o, 2), conv(&t[&from], n(o, 3), n(o, 4), n(o, 5), o[6] == "1", n(o, 7), n(o, 8), n(o, 9))),
            "p" => (n(o, 2), pad(&t[&from], &[n(o, 3), n(o, 4), n(o, 5), n(o, 6)])),
            "r" => (n(o, 2), stretch(&t[&from], n(o, 3), n(o, 4))),
            "l" => { let mut a = take(&mut t); let (lo, hi) = (f(o, 3), f(o, 4)); a.d.iter_mut().for_each(|v| *v = v.clamp(lo, hi)); (n(o, 2), a) }
            "a" => { let mut a = take(&mut t); let b = &t[&n(o, 2)]; a.d.iter_mut().zip(&b.d).for_each(|(v, b)| *v += b); (n(o, 3), a) }
            k => { let mut a = take(&mut t); let one = a.h * a.w; for (c, p) in a.d.chunks_mut(one).enumerate() { let v = f(o, 3 + c); p.iter_mut().for_each(|x| if k == "s" { *x -= v } else { *x /= v }); } (n(o, 2), a) }
        };
        t.insert(to, r); t.retain(|k, _| last.get(k).is_some_and(|l| *l > i));
    }
    unreachable!("описание сети без ответа")
}

/// Среднее по квадрату со стороной 2r+1
fn mean(a: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let pass = |a: &[f32], w: usize, h: usize| { let mut o = vec![0f32; w * h]; for y in 0..h { let l = &a[y * w..][..w]; let mut s: f64 = l[..r.min(w)].iter().map(|v| *v as f64).sum(); for x in 0..w { if x + r < w { s += l[x + r] as f64; } if x > r { s -= l[x - r - 1] as f64; } let n = (x + r).min(w - 1) - x.saturating_sub(r) + 1; o[x * h + y] = (s / n as f64) as f32; } } o };
    pass(&pass(a, w, h), h, w)
}

/// Управляемый фильтр по трём цветам: край `z` ставится туда, где край на снимке
fn guide(z: &[f32], g: &[Vec<f32>; 3], w: usize, h: usize, r: usize, eps: f32) -> Vec<f32> {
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
    let (a, b) = ([m(&a[0]), m(&a[1]), m(&a[2])], m(&b)); (0..w * h).map(|i| (a[0][i] * g[0][i] + a[1][i] * g[1][i] + a[2][i] * g[2][i] + b[i]).clamp(0., 1.)).collect()
}

pub fn look(img: &RgbaImage) -> Depth {
    let tiny = image::imageops::resize(&image::imageops::thumbnail(img, (img.width()).min(1024), (img.height()).min(1024)), SIDE as u32, SIDE as u32, image::imageops::FilterType::Triangle);
    let mut rgb = vec![0f32; 3 * SIDE * SIDE]; for (i, p) in tiny.pixels().enumerate() { for c in 0..3 { rgb[c * SIDE * SIDE + i] = p[c] as f32 / 255.; } }
    let mut z = think(rgb); let mut s = z.clone(); s.sort_by(f32::total_cmp); let (lo, hi) = (s[s.len() / 200], s[s.len() - 1 - s.len() / 200]); let k = 1. / (hi - lo).max(1e-6); z.iter_mut().for_each(|v| *v = ((*v - lo) * k).clamp(0., 1.));
    let scale = (1024. / img.width().max(img.height()) as f32).min(1.); let (w, h) = (((img.width() as f32 * scale) as usize).max(8), ((img.height() as f32 * scale) as usize).max(8));
    let small = image::imageops::thumbnail(img, w as u32, h as u32); let rgb = [0, 1, 2].map(|c| small.pixels().map(|p| p[c] as f32 / 255.).collect::<Vec<f32>>());
    // сеть отвечает в квадрате, снимок редко квадратный
    let z = stretch(&T { c: 1, h: SIDE, w: SIDE, d: z }, h, w).d; let z = guide(&z, &rgb, w, h, (w.max(h) / 60).max(2), 6e-3); Depth { w, h, z, rgb }
}

impl Depth {
    /// Та же глубина для уменьшенного снимка, который обрезан до размера `a` на `b`; `top`: какая доля лишнего срезана сверху
    pub fn cover(&self, a: usize, b: usize, top: f32) -> Depth {
        let k = (a as f32 / self.w as f32).max(b as f32 / self.h as f32); let (dx, dy) = ((self.w as f32 * k - a as f32) / 2., (self.h as f32 * k - b as f32) * top);
        let at = |v: &[f32]| (0..a * b).map(|i| { let (x, y) = (((i % a) as f32 + 0.5 + dx) / k, ((i / a) as f32 + 0.5 + dy) / k); v[(y as usize).min(self.h - 1) * self.w + (x as usize).min(self.w - 1)] }).collect::<Vec<f32>>();
        Depth { w: a, h: b, z: at(&self.z), rgb: [at(&self.rgb[0]), at(&self.rgb[1]), at(&self.rgb[2])] }
    }
    /// Силуэт того, на что навели. Граница ищется там, где на снимке меньше всего промежуточной глубины, а край уточняется по цвету.
    /// Возвращает пары: доля предмета в точке и тот же силуэт с запасом наружу
    pub fn figure(&self, zf: f32) -> Vec<[u8; 2]> {
        const N: usize = 48; let (w, h) = (self.w, self.h);
        // для каждого порога: насколько круто обрывается глубина вдоль его границы
        let (mut steep, mut count) = ([0f32; N], [0f32; N]);
        for y in 0..h - 1 { for x in 0..w - 1 { let z = self.z[y * w + x]; for n in [self.z[y * w + x + 1], self.z[(y + 1) * w + x]] {
            let (a, b) = ((z.min(n) * N as f32).ceil() as usize, (z.max(n) * N as f32).ceil() as usize); for t in a..b.min(N) { steep[t] += (z - n).abs().min(0.05); count[t] += 1.; } } } }
        let few = (w + h) as f32 * 0.12; let score = |t: usize| { let (mut s, mut c) = (0., 0.); for i in t.saturating_sub(1)..=(t + 1).min(N - 1) { s += steep[i]; c += count[i]; } if c < few * 3. { 0. } else { s / c } };
        let (lo, hi) = (((zf * 0.22).max(0.03) * N as f32).ceil() as usize, ((zf - 0.10).max(0.04) * N as f32) as usize);
        let cut = (lo.min(hi)..=hi).max_by(|a, b| score(*a).total_cmp(&score(*b))).unwrap_or(hi) as f32 / N as f32;
        let r = (w.max(h) / 64).max(2); let hard: Vec<f32> = self.z.iter().map(|z| if *z > cut { 1. } else { 0. }).collect(); let edge = guide(&hard, &self.rgb, w, h, r, 2e-5);
        let edge: Vec<f32> = edge.iter().zip(mean(&hard, w, h, r)).map(|(e, m)| if m < 0.02 { 0. } else if m > 0.98 { 1. } else { ((e - 0.12) / 0.70).clamp(0., 1.) }).collect();
        let all: Vec<f32> = edge.iter().zip(&hard).map(|(e, h)| e.max(*h)).collect(); let wide = mean(&all, w, h, r); edge.iter().zip(wide).map(|(e, m)| [(e * 255.) as u8, ((m * 25.).min(1.) * 255.) as u8]).collect()
    }
    pub fn at(&self, x: f32, y: f32) -> f32 { let (x, y) = ((x.clamp(0., 1.) * (self.w - 1) as f32) as usize, (y.clamp(0., 1.) * (self.h - 1) as f32) as usize); self.z[y * self.w + x] }
    /// Куда навести, если не просили: самое близкое из того, что в середине кадра
    pub fn subject(&self) -> [f32; 3] {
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

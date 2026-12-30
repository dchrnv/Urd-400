//! Где на снимке люди и сколько человека в каждой точке у края.
//! Сети только указывают место: MODNet (Ke и др., Apache 2.0) даёт грубый силуэт, а MediaPipe Selfie Segmentation (Google, Apache 2.0) подтверждает, что это человек.
//! Сам край, по прядям, восстанавливается из соседних точек снимка (Levin, Lischinski, Weiss, 2006; реализация своя):
//! в каждом квадратике 3 на 3 доля человека обязана меняться так же, как цвет, а точки, в которых мы уверены, держат решение с двух сторон.

use crate::net::{Net, T, resize};
use crate::depth::mean;
use image::{RgbaImage, imageops::{FilterType, resize as scale, thumbnail}};

static MATTE: Net = Net { ops: include_str!("../data/matte.net"), weights: include_bytes!("../data/matte.bin") };
static PERSON: Net = Net { ops: include_str!("../data/person.net"), weights: include_bytes!("../data/person.bin") };
/// Насколько должны совпасть две сети
const AGREE: f32 = 0.45;

fn input(img: &RgbaImage, w: usize, h: usize) -> T {
    // сначала крупное уменьшение средним, потом точный размер
    let rough = thumbnail(img, img.width().min(w as u32 * 2), img.height().min(h as u32 * 2)); let small = scale(&rough, w as u32, h as u32, FilterType::Triangle);
    T { c: 3, h, w, d: (0..3).flat_map(|c| small.pixels().map(move |p| p[c] as f32 / 255.).collect::<Vec<_>>()).collect() }
}

/// Что указала сеть: силуэт и насколько разошлись её ответы
pub struct Rough { a: T, doubt: T }

/// Сплошные пятна карты
fn blobs(a: &[f32], w: usize, h: usize) -> Vec<Vec<usize>> {
    let mut seen = vec![false; w * h]; let mut all = vec![];
    for s in 0..w * h { if seen[s] || a[s] < 0.2 { continue; } let (mut one, mut k) = (vec![s], 0); seen[s] = true;
        while k < one.len() { let p = one[k]; k += 1; let (x, y) = (p % w, p / w); for (ok, q) in [(x > 0, p.wrapping_sub(1)), (x + 1 < w, p + 1), (y > 0, p.wrapping_sub(w)), (y + 1 < h, p + w)] { if ok && !seen[q] && a[q] >= 0.2 { seen[q] = true; one.push(q); } } }
        all.push(one); }
    all
}

/// Сторож сомневается: пусть подойдёт ближе. Пятно вырезается с запасом, тёмное высветляется, и он смотрит ещё раз
fn closer(img: &RgbaImage, m: &T, one: &[usize]) -> T {
    let (mut x0, mut y0, mut x1, mut y1) = (m.w, m.h, 0, 0); for p in one { let (x, y) = (p % m.w, p / m.w); x0 = x0.min(x); x1 = x1.max(x + 1); y0 = y0.min(y); y1 = y1.max(y + 1); }
    let (px, py) = ((x1 - x0) / 3, (y1 - y0) / 5); let (x0, y0, x1, y1) = (x0.saturating_sub(px), y0.saturating_sub(py), (x1 + px).min(m.w), (y1 + py).min(m.h)); let k = (img.width() as f32 / m.w as f32, img.height() as f32 / m.h as f32);
    let piece = image::imageops::crop_imm(img, (x0 as f32 * k.0) as u32, (y0 as f32 * k.1) as u32, (((x1 - x0) as f32 * k.0) as u32).max(8), (((y1 - y0) as f32 * k.1) as u32).max(8)).to_image();
    let mut x = input(&piece, 256, 144); let mid = x.d.iter().sum::<f32>() / x.d.len() as f32; let g = (0.45f32.ln() / mid.clamp(0.02, 0.98).ln()).clamp(0.4, 1.); x.d.iter_mut().for_each(|v| *v = v.powf(g));
    let see = resize(&PERSON.run(x), y1 - y0, x1 - x0); let mut all = vec![0.; m.w * m.h]; for y in y0..y1 { all[y * m.w + x0..][..x1 - x0].copy_from_slice(&see.d[(y - y0) * see.w..][..x1 - x0]); }
    resize(&T { c: 1, h: m.h, w: m.w, d: all }, 144, 256)
}

/// Сеть смотрит несколько раз: мельче, крупнее и в зеркале. Судья всем взглядам сторож: он груб, но фигуру не теряет. Кто с ним расходится, не голосует.
/// Верим среднему по порядку ответу, а где ответы разошлись, там решают соседние точки
pub fn people(img: &RgbaImage) -> Option<Rough> {
    let mut near = PERSON.run(input(img, 256, 144)); if near.d.iter().filter(|v| **v > 0.3).count() * 500 < near.d.len() { return None; }
    let (iw, ih) = (img.width() as f32, img.height() as f32); let size = |short: f32| { let k = (short / iw.min(ih)).min(short * 2. / iw.max(ih)); let side = |v: f32| ((v * k / 32.).round() as usize).max(4) * 32; (side(iw), side(ih)) };
    let turn = |t: &mut T| for row in t.d.chunks_mut(t.w) { row.reverse(); };
    let same = |t: &T, near: &T| { let small = resize(t, 144, 256); let (mut both, mut any) = (0., 1e-6); for (a, b) in small.d.iter().zip(&near.d) { both += a.min(*b); any += a.max(*b); } both / any };
    let mut looks: Vec<(f32, T)> = vec![];
    for (short, mirror) in [(512., false), (512., true), (384., false), (768., false)] {
        let (w, h) = size(short); let mut x = input(img, w, h); if mirror { turn(&mut x); } let mut m = MATTE.run(x); if mirror { turn(&mut m); } 
        // каждую крупную фигуру, которую сторож не заметил, он рассматривает вблизи
        if looks.is_empty() { let see = resize(&near, m.h, m.w).d; for b in blobs(&m.d, m.w, m.h) { if b.len() * 100 < m.d.len() || b.iter().map(|i| see[*i]).sum::<f32>() > 0.6 * b.len() as f32 { continue; } let more = closer(img, &m, &b);
            let seen = resize(&more, m.h, m.w).d; let both = b.iter().map(|i| seen[*i]).sum::<f32>(); if both > 0.6 * b.len() as f32 && both > 0.5 * seen.iter().sum::<f32>() { near.d.iter_mut().zip(&more.d).for_each(|(n, m)| *n = n.max(*m)); } } }
        let s = same(&m, &near); if looks.is_empty() && s <= AGREE { return None; } looks.push((s, m)); }
    let best = looks.iter().map(|l| l.0).fold(0., f32::max); if best <= AGREE { return None; } let (w, h) = size(768.); let looks: Vec<T> = looks.into_iter().filter(|l| l.0 > best - 0.05).map(|l| resize(&l.1, h, w)).collect();
    // где точно фигура и где её точно нет: ответ сторожа с запасом
    let near = resize(&near, h, w).d; let r = w.max(h) / 28; let mark = |t: &dyn Fn(f32) -> bool| mean(&near.iter().map(|v| if t(*v) { 1. } else { 0. }).collect::<Vec<_>>(), w, h, r); let (inside, outside) = (mark(&|v| v > 0.8), mark(&|v| v < 0.2));
    let n = looks.len(); let (mut a, mut doubt) = (vec![0.; w * h], vec![0.; w * h]); let mut v = vec![0f32; n];
    for i in 0..w * h { for (v, l) in v.iter_mut().zip(&looks) { *v = l.d[i]; } v.sort_by(f32::total_cmp); let (m, d) = ((v[(n - 1) / 2] + v[n / 2]) / 2., v[n - 1] - v[0]);
        (a[i], doubt[i]) = if inside[i] > 0.999 && (d > 0.3 || m > 0.1) { (1., 0.) } else if outside[i] > 0.999 && (d > 0.3 || m < 0.9) { (0., 0.) } else { let sure = ((near[i] - 0.5).abs() * 2.5 - 0.25).clamp(0., 1.); let t = ((d - 0.1) / 0.2).clamp(0., 1.) * sure; (m + (near[i] - m) * t, d) }; }
    // отдельный клочок, за который сторож не ручается, не фигура
    for b in blobs(&a, w, h) { if b.iter().map(|i| near[*i]).sum::<f32>() < 0.4 * b.len() as f32 { for i in b { a[i] = 0.; doubt[i] = 0.; } } }
    // тонкий хвост вне фигуры ровно на стыке тёмного и светлого фона: это кромка между ними, а не волос
    let grey: Vec<f32> = input(img, w, h).d.chunks(w * h).fold(vec![0.; w * h], |mut s, c| { s.iter_mut().zip(c).for_each(|(s, c)| *s += c / 3.); s }); let long = w.max(h); let r = long / 40; let out: Vec<f32> = near.iter().zip(&a).map(|(n, a)| if *n < 0.3 && *a < 0.9 { 1. } else { 0. }).collect();
    let part = |k: &dyn Fn(f32) -> f32| mean(&out.iter().zip(&grey).map(|(o, g)| o * k(*g)).collect::<Vec<_>>(), w, h, r); let (n, one, two) = (part(&|_| 1.), part(&|g| g), part(&|g| g * g)); let solid = mean(&a, w, h, long / 90); let calm = mean(&near, w, h, long / 200);
    for i in 0..w * h { if n[i] < 0.05 || calm[i] > 0.48 || a[i] <= 0. { continue; } let m = one[i] / n[i]; let mixed = (((two[i] / n[i] - m * m).max(0.).sqrt() - 0.12) / 0.10).clamp(0., 1.); let thin = ((0.80 - solid[i]) / 0.10).clamp(0., 1.); let off = mixed * thin * ((0.48 - calm[i]) / 0.12).clamp(0., 1.); a[i] *= 1. - off; doubt[i] *= 1. - off; }
    Some(Rough { a: T { c: 1, h, w, d: a }, doubt: T { c: 1, h, w, d: doubt } })
}

/// Край в крупном размере: снимок и доля человека в каждой его точке
pub struct Fine { pub img: RgbaImage, pub a: Vec<f32> }
/// Длинная сторона, в которой считается край
const LONG: f32 = 2048.;

fn chunks<T: Send, R: Fn(usize, &mut T) + Sync>(v: &mut [T], f: R) { let n = std::thread::available_parallelism().map_or(4, |n| n.get()); let part = v.len().div_ceil(n).max(1); let f = &f; std::thread::scope(|s| for (k, c) in v.chunks_mut(part).enumerate() { s.spawn(move || for (i, x) in c.iter_mut().enumerate() { f(k * part + i, x) }); }) }

/// Квадратик 3 на 3: средний цвет и обратная матрица разброса цветов
#[derive(Clone, Copy, Default)]
struct Patch { m: [f32; 3], v: [f32; 6] }
/// Как доля человека выражается в квадратике через цвет
#[derive(Clone, Copy, Default)]
struct Line { k: [f32; 3], b: f32 }

struct Edge<'a> { rgb: &'a [[f32; 3]], w: usize, spots: Vec<u32>, patches: Vec<Patch>, slot: Vec<u32>, open: Vec<u32> }
const AROUND: [(isize, isize); 9] = [(-1, -1), (0, -1), (1, -1), (-1, 0), (0, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];
impl Edge<'_> {
    fn near(&self, i: usize) -> [usize; 9] { AROUND.map(|(x, y)| (i as isize + y * self.w as isize + x) as usize) }
    /// Насколько `x` в спорных точках не согласуется с соседями
    fn apply(&self, x: &[f32], lines: &mut [Line], out: &mut [f32]) {
        chunks(lines, |n, l| { let p = &self.patches[n]; let near = self.near(self.spots[n] as usize); let mean = near.iter().map(|i| x[*i]).sum::<f32>() / 9.;
            let mut c = [0f32; 3]; for i in near { let d = x[i] - mean; for (c, (v, m)) in c.iter_mut().zip(self.rgb[i].iter().zip(p.m)) { *c += (v - m) * d; } } let c = c.map(|c| c / 9.); let v = p.v;
            l.k = [v[0] * c[0] + v[1] * c[1] + v[2] * c[2], v[1] * c[0] + v[3] * c[1] + v[4] * c[2], v[2] * c[0] + v[4] * c[1] + v[5] * c[2]]; l.b = mean - l.k[0] * p.m[0] - l.k[1] * p.m[1] - l.k[2] * p.m[2]; });
        let lines = &*lines; chunks(out, |n, o| { let i = self.open[n] as usize; let c = self.rgb[i]; *o = 0.; for q in self.near(i) { let s = self.slot[q]; if s != u32::MAX { let l = &lines[s as usize]; *o += x[i] - (l.k[0] * c[0] + l.k[1] * c[1] + l.k[2] * c[2] + l.b); } } });
    }
}

/// Восстановить край по соседям. `rough`: силуэт, который указала сеть
pub fn strands(img: &RgbaImage, rough: &Rough) -> Fine {
    const EPS: f32 = 1e-5; /* доверие к сети там, где цвет ничего не говорит */ const TRUST: f32 = 0.01;
    let k = (LONG / img.width().max(img.height()) as f32).min(1.); let img = if k < 1. { scale(img, (img.width() as f32 * k) as u32, (img.height() as f32 * k) as u32, FilterType::Triangle) } else { img.clone() };
    let (w, h) = (img.width() as usize, img.height() as usize); let mut start = resize(&rough.a, h, w).d; let r = (w.max(h) / 500).max(2); let doubt = resize(&rough.doubt, h, w).d;
    let sure = |t: &dyn Fn(f32) -> bool| mean(&start.iter().zip(&doubt).map(|(a, d)| if t(*a) && *d < 0.4 { 1. } else { 0. }).collect::<Vec<_>>(), w, h, r); let (mut yes, mut no) = (sure(&|a| a > 0.95), sure(&|a| a < 0.05));
    // вдали от границы сомневаться не в чем: тело не просвечивает
    { let deep = |t: &dyn Fn(f32) -> bool| mean(&start.iter().zip(&doubt).map(|(a, d)| if t(*a) && *d < 0.4 { 1. } else { 0. }).collect::<Vec<_>>(), w, h, w.max(h) / 130); for (sure, deep) in [(&mut yes, deep(&|a| a > 0.7)), (&mut no, deep(&|a| a < 0.3))] { for (s, d) in sure.iter_mut().zip(deep) { if d > 0.999 { *s = 1.; } } } }
    let mut x: Vec<f32> = (0..w * h).map(|i| if yes[i] > 0.999 { 1. } else if no[i] > 0.999 { 0. } else { start[i] }).collect(); let rgb: Vec<[f32; 3]> = img.pixels().map(|p| [p[0], p[1], p[2]].map(|v| v as f32 / 255.)).collect();
    // спорное место: на что оно похоже, на человека рядом или на фон рядом
    if doubt.iter().any(|d| *d >= 0.4) {
        let r = (w.max(h) / 40) as isize; let old = start.clone(); let (yes, no, rgb, doubt) = (&yes, &no, &rgb, &doubt);
        chunks(&mut start, |i, v| { if doubt[i] < 0.4 { return; } let (cx, cy) = ((i % w) as isize, (i / w) as isize); let (mut man, mut back) = (0f32, 0f32); let c = rgb[i];
            // сходство с каждым соседом отдельно: среднее по соседям врёт, когда рядом и тёмное, и светлое
            for dy in (-r..=r).step_by(3) { for dx in (-r..=r).step_by(3) { let (x, y) = (cx + dx, cy + dy); if x < 0 || y < 0 || x >= w as isize || y >= h as isize { continue; } let q = y as usize * w + x as usize; let (m, n) = (yes[q] > 0.999, no[q] > 0.999); if !m && !n { continue; }
                let p = rgb[q]; let d = (0..3).map(|k| (p[k] - c[k]).powi(2)).sum::<f32>(); let like = (-d * 400.).exp() * (-((dx * dx + dy * dy) as f32) / (r * r) as f32 * 2.).exp(); if m { man += like } else { back += like } } }
            if man + back > 0.5 { let (p, o) = (0.5 + 0.7 * (man / (man + back) - 0.5), old[i].clamp(0.02, 0.98)); let p = p * o / (p * o + (1. - p) * (1. - o)).max(1e-6); *v = p * p * (3. - 2. * p); } });
        for i in 0..w * h { if doubt[i] >= 0.4 { x[i] = start[i]; } }
    }
    // пёстрый фон: на стыке тёмного и светлого цвет обманывает, и там край ближе к силуэту сети
    let r = (w.max(h) / 110).max(3); let grey: Vec<f32> = rgb.iter().map(|p| (p[0] + p[1] + p[2]) / 3.).collect(); let clear: Vec<f32> = no.iter().map(|n| if *n > 0.999 { 1. } else { 0. }).collect(); let part = |f: &dyn Fn(usize) -> f32| mean(&(0..w * h).map(f).collect::<Vec<_>>(), w, h, r);
    let (one, two, n) = (part(&|i| clear[i] * grey[i]), part(&|i| clear[i] * grey[i] * grey[i]), mean(&clear, w, h, r)); let motley: Vec<f32> = (0..w * h).map(|i| if n[i] < 0.02 { 0. } else { let m = one[i] / n[i]; let t = (((two[i] / n[i] - m * m).max(0.).sqrt() - 0.10) / 0.12).clamp(0., 1.); t * t * (3. - 2. * t) }).collect();
    for i in 0..w * h { if motley[i] > 0. && yes[i] <= 0.999 && no[i] <= 0.999 { let t = ((start[i] - 0.3) / 0.4).clamp(0., 1.); start[i] += (t * t * (3. - 2. * t) - start[i]) * motley[i]; x[i] = start[i]; } }
    let inner = |i: usize| i % w > 1 && i % w < w - 2 && i / w > 1 && i / w < h - 2; let open: Vec<u32> = (0..w * h).filter(|i| inner(*i) && yes[*i] <= 0.999 && no[*i] <= 0.999).map(|i| i as u32).collect(); if open.is_empty() { return Fine { img, a: x }; }
    let mut slot = vec![u32::MAX; w * h]; let mut spots = vec![]; let mut e = Edge { rgb: &rgb, w, spots: vec![], patches: vec![], slot: vec![], open };
    for i in &e.open { for q in e.near(*i as usize) { if slot[q] == u32::MAX { slot[q] = spots.len() as u32; spots.push(q as u32); } } }
    let mut patches = vec![Patch::default(); spots.len()];
    chunks(&mut patches, |n, p| { let near = e.near(spots[n] as usize); for i in near { for c in 0..3 { p.m[c] += rgb[i][c] / 9.; } } let mut s = [0f64; 6]; for i in near { let d = [0, 1, 2].map(|c| (rgb[i][c] - p.m[c]) as f64); for (s, (a, b)) in s.iter_mut().zip([(0, 0), (0, 1), (0, 2), (1, 1), (1, 2), (2, 2)]) { *s += d[a] * d[b] / 9.; } }
        let [a, b, c, d, f, g] = s; let (a, d, g) = (a + EPS as f64, d + EPS as f64, g + EPS as f64); let (x, y, z) = (d * g - f * f, c * f - b * g, b * f - c * d); let t = 1. / (a * x + b * y + c * z); p.v = [x, y, z, a * g - c * c, b * c - a * f, a * d - b * b].map(|v| (v * t) as f32); });
    e.spots = spots; e.patches = patches; e.slot = slot;
    let trust: Vec<f32> = e.open.iter().map(|i| TRUST * (1. + 25. * doubt[*i as usize]) * (1. + 80. * motley[*i as usize])).collect(); let trust = &trust;
    // сопряжённые градиенты: на каждом шаге все спорные точки договариваются с соседями
    let n = e.open.len(); let mut lines = vec![Line::default(); e.spots.len()]; let mut q = vec![0f32; n]; let e = &e;
    let mut weight = vec![0f32; n]; chunks(&mut weight, |n, o| { let i = e.open[n] as usize; let mut s = trust[n]; for q in e.near(i) { let p = &e.patches[e.slot[q] as usize]; let d = [0, 1, 2].map(|c| rgb[i][c] - p.m[c]); let v = p.v; s += 1. - (1. + d[0] * (v[0] * d[0] + 2. * (v[1] * d[1] + v[2] * d[2])) + d[1] * (v[3] * d[1] + 2. * v[4] * d[2]) + v[5] * d[2] * d[2]) / 9.; } *o = 1. / s.max(1e-4); });
    e.apply(&x, &mut lines, &mut q); let mut rest: Vec<f32> = q.iter().map(|v| -v).collect(); let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| *a as f64 * *b as f64).sum::<f64>();
    let mut step = vec![0f32; w * h]; let mut z: Vec<f32> = rest.iter().zip(&weight).map(|(r, w)| r * w).collect(); for (i, v) in e.open.iter().zip(&z) { step[*i as usize] = *v; } let mut rz = dot(&rest, &z); let first = rz;
    for _ in 0..250 { if rz <= first * 1e-6 { break; }
        e.apply(&step, &mut lines, &mut q); let mut pq = 0f64; for ((q, i), t) in q.iter_mut().zip(&e.open).zip(trust) { let p = step[*i as usize]; *q += t * p; pq += *q as f64 * p as f64; } if pq <= 0. { break; } let a = (rz / pq) as f32;
        for ((r, q), i) in rest.iter_mut().zip(&q).zip(&e.open) { x[*i as usize] += a * step[*i as usize]; *r -= a * q; }
        for ((z, r), w) in z.iter_mut().zip(&rest).zip(&weight) { *z = r * w; } let new = dot(&rest, &z); let b = (new / rz) as f32; rz = new; for (z, i) in z.iter().zip(&e.open) { let p = &mut step[*i as usize]; *p = z + b * *p; } }
    for v in &mut x { *v = ((*v - 0.03) / 0.94).clamp(0., 1.); } Fine { img, a: x }
}

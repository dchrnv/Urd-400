//! Исполнитель маленьких нейросетей на процессоре. Своя запись: в `.net` строение, по действию на строку, в `.bin` веса по байту на число.

use std::collections::HashMap;

pub struct T { pub c: usize, pub h: usize, pub w: usize, pub d: Vec<f32> }
pub struct Net { pub ops: &'static str, pub weights: &'static [u8] }

/// `a` уже с полями по краям, поэтому каждая строка берётся целиком
struct Job<'a> { a: &'a T, per: usize, k: usize, own: bool, st: usize, h: usize, w: usize, weights: &'a [u8] }

/// Один слой на выходе: `each` весов подряд, начиная с `raw`. Слагаемые собираются по восемь, чтобы реже ходить в память
#[inline(always)]
fn plane_any(j: &Job, o: usize, raw: usize, scale: f32, out: &mut [f32]) {
    let a = j.a; let mut sum: Vec<(f32, &[f32])> = Vec::with_capacity(j.per * j.k * j.k); let reach = (j.w - 1) * j.st + 1;
    for y in 0..j.h { let line = &mut out[y * j.w..][..j.w]; sum.clear();
        for c in 0..j.per { let src = &a.d[(if j.own { o } else { c }) * a.h * a.w..][..a.h * a.w];
            for ky in 0..j.k { let row = &src[(y * j.st + ky) * a.w..][..a.w]; for kx in 0..j.k { let v = j.weights[raw + (c * j.k + ky) * j.k + kx] as i8; if v != 0 { sum.push((v as f32 * scale, &row[kx..][..reach])); } } } }
        if j.st > 1 { for (v, r) in &sum { for (l, r) in line.iter_mut().zip(r.iter().step_by(j.st)) { *l += v * r; } } continue; }
        let mut eights = sum.chunks_exact(8);
        for t in &mut eights { let v: [f32; 8] = std::array::from_fn(|i| t[i].0); let r: [&[f32]; 8] = std::array::from_fn(|i| &t[i].1[..j.w]);
            for x in 0..j.w { line[x] += v[0] * r[0][x] + v[1] * r[1][x] + v[2] * r[2][x] + v[3] * r[3][x] + v[4] * r[4][x] + v[5] * r[5][x] + v[6] * r[6][x] + v[7] * r[7][x]; } }
        for (v, r) in eights.remainder() { for (l, r) in line.iter_mut().zip(*r) { *l += v * r; } }
    }
}
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn plane_wide(j: &Job, o: usize, raw: usize, scale: f32, out: &mut [f32]) { plane_any(j, o, raw, scale, out) }
fn plane(j: &Job, o: usize, raw: usize, scale: f32, out: &mut [f32]) {
    // БЕЗОПАСНОСТЬ: ветка берётся, только когда процессор сам сказал, что умеет AVX2
    #[cfg(target_arch = "x86_64")] if std::arch::is_x86_feature_detected!("avx2") { return unsafe { plane_wide(j, o, raw, scale, out) }; }
    plane_any(j, o, raw, scale, out)
}

impl Net {
    fn f32_at(&self, i: usize) -> f32 { f32::from_le_bytes(self.weights[i * 4..i * 4 + 4].try_into().expect("четыре байта")) }

    #[allow(clippy::too_many_arguments)]
    fn conv(&self, a: &T, out: usize, per: usize, k: usize, own: bool, st: usize, rim: usize, off: usize) -> T {
        let padded; let a = if rim > 0 { padded = pad(a, &[rim; 4]); &padded } else { a };
        let (h, w) = ((a.h - k) / st + 1, (a.w - k) / st + 1); let n = h * w; let mut d = vec![0f32; out * n]; let (first, each) = (off / 4, per * k * k); let raw = off + out * 8;
        let job = Job { a, per, k, own, st, h, w, weights: self.weights }; let job = &job;
        let next = std::sync::Mutex::new(d.chunks_mut(n).enumerate()); let next = &next; let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(out);
        std::thread::scope(|s| for _ in 0..threads { s.spawn(move || loop { let Some((o, p)) = next.lock().unwrap_or_else(|e| e.into_inner()).next() else { break }; p.fill(self.f32_at(first + out + o)); plane(job, o, raw + o * each, self.f32_at(first + o), p); }); });
        T { c: out, h, w, d }
    }

    /// Обратная свёртка 2 на 2: каждая точка раскладывается в четыре
    fn unfold(&self, a: &T, out: usize, per: usize, off: usize) -> T {
        let (h, w) = (a.h * 2, a.w * 2); let mut d = vec![0f32; out * h * w]; let raw = off + out * 8;
        for o in 0..out { let (s, b) = (self.f32_at(off / 4 + o), self.f32_at(off / 4 + out + o)); for y in 0..h { for x in 0..w {
            d[(o * h + y) * w + x] = b + (0..per).map(|c| a.d[(c * a.h + y / 2) * a.w + x / 2] * self.weights[raw + o * per * 4 + c * 4 + (y & 1) * 2 + (x & 1)] as i8 as f32 * s).sum::<f32>(); } } }
        T { c: out, h, w, d }
    }

    pub fn run(&self, input: T) -> T {
        let ops: Vec<Vec<&str>> = self.ops.lines().map(|l| l.split(' ').collect()).collect(); let mut last: HashMap<usize, usize> = HashMap::new();
        let n = |o: &[&str], i: usize| o[i].parse::<usize>().expect("число в описании сети"); let f = |o: &[&str], i: usize| o[i].parse::<f32>().expect("число в описании сети");
        for (i, o) in ops.iter().enumerate() { last.insert(n(o, 1), i); if matches!(o[0], "a" | "x" | "k") { last.insert(n(o, 2), i); } }
        let mut t: HashMap<usize, T> = HashMap::new(); t.insert(0, input);
        for (i, o) in ops.iter().enumerate() {
            let from = n(o, 1); if o[0] == "=" { return t.remove(&from).expect("ответ сети"); }
            // последнему, кому нужны эти числа, они отдаются насовсем
            let take = |t: &mut HashMap<usize, T>| if last[&from] == i { t.remove(&from).expect("слой") } else { let a = &t[&from]; T { c: a.c, h: a.h, w: a.w, d: a.d.clone() } };
            let each = |t: &mut HashMap<usize, T>, k: &dyn Fn(f32) -> f32| { let mut a = take(t); a.d.iter_mut().for_each(|v| *v = k(*v)); a };
            let (to, r) = match o[0] {
                "c" => (n(o, 2), self.conv(&t[&from], n(o, 3), n(o, 4), n(o, 5), o[6] == "1", n(o, 7), n(o, 8), n(o, 9))),
                "t" => (n(o, 2), self.unfold(&t[&from], n(o, 3), n(o, 4), n(o, 5))),
                "p" => (n(o, 2), pad(&t[&from], &[n(o, 3), n(o, 4), n(o, 5), n(o, 6)])),
                "r" => (n(o, 2), stretch(&t[&from], n(o, 3), n(o, 4))),
                "z" => { let a = &t[&from]; (n(o, 2), resize(a, a.h * n(o, 3) / n(o, 4), a.w * n(o, 3) / n(o, 4))) }
                "l" => { let mut a = take(&mut t); let (lo, hi) = (f(o, 3), f(o, 4)); a.d.iter_mut().for_each(|v| *v = v.clamp(lo, hi)); (n(o, 2), a) }
                "h" => (n(o, 2), each(&mut t, &|v| v * ((v + 3.) / 6.).clamp(0., 1.))),
                "g" => (n(o, 2), each(&mut t, &|v| 1. / (1. + (-v).exp()))),
                "m" => { let a = &t[&from]; let k = a.h * a.w; (n(o, 2), T { c: a.c, h: 1, w: 1, d: a.d.chunks(k).map(|p| p.iter().sum::<f32>() / k as f32).collect() }) }
                // каналы, начиная с третьего числа, приводятся к среднему 0 и разбросу 1
                "n" => { let mut a = take(&mut t); let k = a.h * a.w; for p in a.d.chunks_mut(k).skip(n(o, 3)) { let m = p.iter().sum::<f32>() / k as f32; let v = p.iter().map(|x| (x - m) * (x - m)).sum::<f32>() / k as f32; let s = 1. / (v + 1e-5).sqrt(); p.iter_mut().for_each(|x| *x = (*x - m) * s); } (n(o, 2), a) }
                "a" => { let mut a = take(&mut t); let b = &t[&n(o, 2)]; a.d.iter_mut().zip(&b.d).for_each(|(v, b)| *v += b); (n(o, 3), a) }
                "x" => { let mut a = take(&mut t); let b = &t[&n(o, 2)]; let (one, few) = (a.h * a.w, b.h * b.w); for (p, q) in a.d.chunks_mut(one).zip(b.d.chunks(few)) { if few == 1 { p.iter_mut().for_each(|v| *v *= q[0]) } else { p.iter_mut().zip(q).for_each(|(v, q)| *v *= q) } } (n(o, 3), a) }
                "k" => { let mut a = take(&mut t); let b = &t[&n(o, 2)]; a.d.extend_from_slice(&b.d); a.c += b.c; (n(o, 3), a) }
                k => { let mut a = take(&mut t); let one = a.h * a.w; for (c, p) in a.d.chunks_mut(one).enumerate() { let v = f(o, 3 + c); p.iter_mut().for_each(|x| if k == "s" { *x -= v } else { *x /= v }); } (n(o, 2), a) }
            };
            t.insert(to, r); t.retain(|k, _| last.get(k).is_some_and(|l| *l > i));
        }
        unreachable!("описание сети без ответа")
    }
}

fn pad(a: &T, p: &[usize]) -> T {
    let (h, w) = (a.h + p[0] + p[2], a.w + p[1] + p[3]); let mut d = vec![0.; a.c * h * w];
    for c in 0..a.c { for y in 0..a.h { d[(c * h + y + p[0]) * w + p[1]..][..a.w].copy_from_slice(&a.d[(c * a.h + y) * a.w..][..a.w]); } }
    T { c: a.c, h, w, d }
}

fn between(a: &T, h: usize, w: usize, shift: f32) -> T {
    let mut d = Vec::with_capacity(a.c * h * w); let (fy, fx) = (a.h as f32 / h as f32, a.w as f32 / w as f32);
    let place = |i: usize, f: f32, n: usize| { let t = ((i as f32 + shift) * f - shift).clamp(0., (n - 1) as f32); let i = t as usize; (i, (i + 1).min(n - 1), t - i as f32) }; let across: Vec<_> = (0..w).map(|x| place(x, fx, a.w)).collect();
    for c in 0..a.c { for y in 0..h { let (y0, y1, ty) = place(y, fy, a.h); let u = &a.d[(c * a.h + y0) * a.w..][..a.w]; let v = &a.d[(c * a.h + y1) * a.w..][..a.w];
        for (x0, x1, tx) in &across { d.push((u[*x0] * (1. - tx) + u[*x1] * tx) * (1. - ty) + (v[*x0] * (1. - tx) + v[*x1] * tx) * ty); } } }
    T { c: a.c, h, w, d }
}
/// Растянуть, считая от угла пикселя
pub fn stretch(a: &T, h: usize, w: usize) -> T { between(a, h, w, 0.) }
/// Растянуть, считая от середины пикселя
pub fn resize(a: &T, h: usize, w: usize) -> T { between(a, h, w, 0.5) }

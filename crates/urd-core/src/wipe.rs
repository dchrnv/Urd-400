//! Убрать лишнее: место под мазком заполняется кусочками этого же снимка.
//! Сначала грубо, на маленькой картинке, потом всё точнее. Для каждого кусочка у дыры ищется самый похожий целый кусочек рядом,
//! и дыра собирается из них. Поиск как в PatchMatch (Barnes и др., 2009), сборка по мысли Wexler, Shechtman, Irani (2007); реализация своя.
use image::RgbaImage;
use std::{collections::HashMap, hash::{DefaultHasher, Hash, Hasher}, sync::{Arc, Mutex}};

type P = [f32; 2];

/// Мазок. Точки и толщина в долях длинной стороны снимка, от его левого верхнего угла. `seed`: какая по счёту заплатка
#[derive(Clone, PartialEq, Debug)]
pub struct Stroke { pub path: Vec<P>, pub r: f32, pub seed: u32 }

/// Все мазки снимка. Сам список лежит в общем хранилище, в рецепте только его номер: рецепт остаётся маленьким
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Wipes(u32);
static STORE: Mutex<Vec<Arc<Vec<Stroke>>>> = Mutex::new(vec![]);
impl Wipes {
    pub fn new(v: Vec<Stroke>) -> Self { if v.is_empty() { return Self(0); } let mut s = STORE.lock().unwrap_or_else(|e| e.into_inner()); if let Some(i) = s.iter().position(|k| **k == v) { return Self(i as u32 + 1); } s.push(Arc::new(v)); Self(s.len() as u32) }
    pub fn list(self) -> Arc<Vec<Stroke>> { let s = STORE.lock().unwrap_or_else(|e| e.into_inner()); (self.0 as usize).checked_sub(1).and_then(|i| s.get(i).cloned()).unwrap_or_default() }
    pub fn is_empty(self) -> bool { self.0 == 0 }
    pub fn with(self, k: Stroke) -> Self { let mut v = (*self.list()).clone(); v.push(k); Self::new(v) }
    pub fn without(self, i: usize) -> Self { let mut v = (*self.list()).clone(); if i < v.len() { v.remove(i); } Self::new(v) }
    pub fn again(self, i: usize) -> Self { let mut v = (*self.list()).clone(); if let Some(k) = v.get_mut(i) { k.seed += 1; } Self::new(v) }
}

fn apart(p: P, a: P, b: P) -> f32 { let (e, f) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]); let l = e[0] * e[0] + e[1] * e[1]; let t = if l > 0. { ((e[0] * f[0] + e[1] * f[1]) / l).clamp(0., 1.) } else { 0. }; (f[0] - e[0] * t).hypot(f[1] - e[1] * t) }
/// Расстояние до ломаной
fn from_path(p: P, v: &[P]) -> f32 { if v.len() == 1 { return apart(p, v[0], v[0]); } v.windows(2).map(|w| apart(p, w[0], w[1])).fold(f32::MAX, f32::min) }
impl Stroke {
    pub fn covers(&self, p: P) -> bool { from_path(p, &self.path) <= self.r }
    pub fn mid(&self) -> P { self.path[self.path.len() / 2] }
    /// Насколько мазок велик
    pub fn span(&self) -> f32 { let b = bounds(&self.path, self.r); (b[2] - b[0]).max(b[3] - b[1]) }
    /// Мешает ли `other` брать отсюда кусочки
    fn near(&self, other: &Stroke) -> bool { let b = bounds(&self.path, self.r * 1.2); let room = (self.span() * 1.2).max(self.r * 10.) + 0.02; let c = bounds(&other.path, other.r * 1.2); c[2] > b[0] - room && c[3] > b[1] - room && c[0] < b[2] + room && c[1] < b[3] + room }
}

/// Готовая заплатка в точках снимка; прозрачность показывает, где она лежит
pub struct Patch { pub x: u32, pub y: u32, pub img: RgbaImage }

pub fn put(img: &mut RgbaImage, p: &Patch) { for (x, y, c) in p.img.enumerate_pixels() { let a = c[3] as u32; if a == 0 { continue; } let q = img.get_pixel_mut(p.x + x, p.y + y); for k in 0..3 { q[k] = ((c[k] as u32 * a + q[k] as u32 * (255 - a) + 127) / 255) as u8; } } }

/// Кладёт заплатки одного мазка на снимок по очереди и возвращает их. `later`: мазки, до которых очередь ещё не дошла: под ними тоже лишнее, брать оттуда нельзя
pub fn wipe(img: &mut RgbaImage, s: &Stroke, later: &[Stroke]) -> Vec<Patch> {
    let long = img.width().max(img.height()) as f32; let mut path: Vec<P> = vec![]; for p in &s.path { let q = [p[0] * long, p[1] * long]; if path.last().is_none_or(|l| (l[0] - q[0]).hypot(l[1] - q[1]) > (s.r * long * 0.2).max(1.)) { path.push(q); } } if path.is_empty() { return vec![]; } let r = (s.r * long).max(1.5);
    // длинный мазок по проводу делится на куски: рядом с каждым свой фон. Закрашенное пятно остаётся целым
    let far: f32 = path.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum(); let b = bounds(&path, 0.); let span = (b[2] - b[0]).hypot(b[3] - b[1]); let thread = far > 16. * r && far < span * 1.6 + 4. * r;
    let parts: Vec<Vec<P>> = if thread { let step = 12. * r; let mut out = vec![vec![path[0]]]; let mut gone = 0.; for w in path.windows(2) { let l = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]); let n = (l / (r * 2.)).ceil().max(1.) as usize; for i in 1..=n { let t = i as f32 / n as f32; let q = [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t]; if let Some(v) = out.last_mut() { v.push(q); } gone += l / n as f32; if gone > step { gone = 0.; out.push(vec![q]); } } } if out.len() > 1 && out.last().is_some_and(|v| v.len() < 2) { out.pop(); } out } else { vec![path.clone()] };
    let others: Vec<(Vec<P>, f32)> = later.iter().filter(|o| s.near(o)).map(|s| (s.path.iter().map(|p| [p[0] * long, p[1] * long]).collect(), (s.r * long).max(1.5) * 1.16)).collect();
    let mut out = vec![]; for (i, v) in parts.iter().enumerate() { let rest: Vec<(Vec<P>, f32)> = parts[i + 1..].iter().map(|v| (v.clone(), r * 1.16)).chain(others.iter().cloned()).collect(); if let Some(p) = fill(img, v, &rest, r, s.seed.wrapping_mul(7919) ^ i as u32) { put(img, &p); out.push(p); } } out
}
fn bounds(v: &[P], r: f32) -> [f32; 4] { v.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| [b[0].min(p[0] - r), b[1].min(p[1] - r), b[2].max(p[0] + r), b[3].max(p[1] + r)]) }

// ---- картинка с дырой
#[derive(Clone)]
struct Level { w: usize, h: usize, /// цвет и фактура: насколько здесь пестро по горизонтали и по вертикали. Без неё узор зарастает ровным местом
    c: Vec<Dot>, /// ориентир: средний цвет и пестрота вокруг; внутрь дыры протянуты с её краёв
    g: Vec<Dot>, /// 0 целое, 1 дыра, 2 брать отсюда нельзя
    hole: Vec<u8> }
const R: i32 = 3;
type Dot = [f32; 5];
/// вес фактуры рядом с цветом
const WEAVE: f32 = 2.2;
/// насколько строго держаться ориентира
const GUIDE: f32 = 0.7;
/// в ориентире пестрота важнее цвета
const TONE: f32 = 0.45;

impl Level {
    fn half(&self) -> Self { let (w, h) = (self.w.div_ceil(2), self.h.div_ceil(2)); let mut c = vec![[0f32; 5]; w * h]; let mut g = vec![[0f32; 5]; w * h]; let mut hole = vec![0; w * h]; for y in 0..h { for x in 0..w { let (mut s, mut n, mut m) = ([0f32; 5], 0., 0u8); for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let (a, b) = ((x * 2 + dx).min(self.w - 1), (y * 2 + dy).min(self.h - 1)); let i = b * self.w + a; for j in 0..5 { g[y * w + x][j] += self.g[i][j] / 4.; } let k = self.hole[i]; if k == 0 { for j in 0..5 { s[j] += self.c[i][j]; } n += 1.; } else if m != 1 { m = k; } } let i = y * w + x; if n > 0. { c[i] = s.map(|v| v / n); } hole[i] = m; } } Self { w, h, c, g, hole } }
    /// Где середина кусочка может быть источником
    fn sources(&self) -> Vec<bool> { let (w, h) = (self.w as i32, self.h as i32); let mut sum = vec![0u32; ((w + 1) * (h + 1)) as usize]; for y in 0..h { for x in 0..w { let i = ((y + 1) * (w + 1) + x + 1) as usize; sum[i] = (self.hole[(y * w + x) as usize] > 0) as u32 + sum[i - 1] + sum[i - (w + 1) as usize] - sum[i - (w + 2) as usize]; } }
        let at = |x: i32, y: i32| sum[(y * (w + 1) + x) as usize]; (0..w * h).map(|i| { let (x, y) = (i % w, i / w); x >= R && y >= R && x < w - R && y < h - R && at(x + R + 1, y + R + 1) + at(x - R, y - R) == at(x - R, y + R + 1) + at(x + R + 1, y - R) }).collect() }
    /// Сколько шагов до целого места
    fn depth(&self) -> Vec<u16> { let (w, h) = (self.w, self.h); let mut d = vec![0u16; w * h]; let mut q: Vec<usize> = (0..w * h).filter(|i| self.hole[*i] == 0).collect(); for i in 0..w * h { if self.hole[i] > 0 { d[i] = u16::MAX; } } let mut n = 0; while n < q.len() { let i = q[n]; n += 1; let (x, y) = (i % w, i / w); let mut go = |j: usize| if d[j] == u16::MAX { d[j] = d[i] + 1; q.push(j); }; if x > 0 { go(i - 1); } if x + 1 < w { go(i + 1); } if y > 0 { go(i - w); } if y + 1 < h { go(i + w); } } d }
    /// Плавно протягивает края внутрь, для самого первого приближения
    fn soak(&mut self) { let (w, h) = (self.w, self.h); let d = self.depth(); let mut order: Vec<usize> = (0..w * h).filter(|i| self.hole[*i] > 0).collect(); order.sort_by_key(|i| d[*i]); let near = |i: usize| { let (x, y) = (i % w, i / w); let mut v = [usize::MAX; 4]; if x > 0 { v[0] = i - 1; } if x + 1 < w { v[1] = i + 1; } if y > 0 { v[2] = i - w; } if y + 1 < h { v[3] = i + w; } v };
        for i in &order { let (mut s, mut n) = ([0f32; 5], 0.); for j in near(*i) { if j != usize::MAX && d[j] < d[*i] { for k in 0..5 { s[k] += self.c[j][k]; } n += 1.; } } if n > 0. { self.c[*i] = s.map(|v| v / n); } }
        for _ in 0..40 { for i in &order { let (mut s, mut n) = ([0f32; 5], 0.); for j in near(*i) { if j != usize::MAX { for k in 0..5 { s[k] += self.c[j][k]; } n += 1.; } } self.c[*i] = s.map(|v| v / n); } } }
}

fn far(p: Dot, q: Dot) -> f32 { let mut s = 0.; for k in 0..5 { s += (p[k] - q[k]) * (p[k] - q[k]); } s }
impl Level {
    /// Пестрота вокруг каждой точки, по целым местам
    fn weave(&mut self) {
        let (w, h) = (self.w, self.h); let lum = |c: Dot| 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]; let mut v = vec![[0f32; 6]; w * h]; for y in 0..h { for x in 0..w { let i = y * w + x; if x + 1 < w && y + 1 < h && self.hole[i] == 0 && self.hole[i + 1] == 0 && self.hole[i + w] == 0 { let l = lum(self.c[i]); v[i] = [(lum(self.c[i + 1]) - l).abs(), (lum(self.c[i + w]) - l).abs(), 1., self.c[i][0], self.c[i][1], self.c[i][2]]; } } }
        let r = (w.max(h) / 40).clamp(3, 10) as isize; let run = |v: Vec<[f32; 6]>, along: bool| -> Vec<[f32; 6]> { let (n, m) = if along { (w, h) } else { (h, w) }; let at = |a: usize, b: usize| if along { b * w + a } else { a * w + b }; let mut o = vec![[0f32; 6]; w * h]; for b in 0..m { let mut s = [0f32; 6]; for a in -r..n as isize { let (i, j) = (a + r, a - r - 1); if i < n as isize && i >= 0 { let q = v[at(i as usize, b)]; for k in 0..6 { s[k] += q[k]; } } if j >= 0 { let q = v[at(j as usize, b)]; for k in 0..6 { s[k] -= q[k]; } } if a >= 0 { o[at(a as usize, b)] = s; } } } o }; let v = run(run(v, true), false);
        for (i, v) in v.iter().enumerate() { if v[2] > 0.5 { let (a, b) = (v[0] / v[2] * WEAVE, v[1] / v[2] * WEAVE); self.c[i][3] = a; self.c[i][4] = b; self.g[i] = [v[3] / v[2] * TONE, v[4] / v[2] * TONE, v[5] / v[2] * TONE, a * 4., b * 4.]; } }
        let mut l = Level { w, h, c: std::mem::take(&mut self.g), g: vec![], hole: self.hole.clone() }; l.soak(); self.g = l.c;
    }
    /// Первое приближение: дыра зарастает слоями от края внутрь, каждый раз по уже готовым соседям
    fn peel(&mut self, ok: &[bool], dice: &mut Dice) {
        let (w, h) = (self.w as i32, self.h as i32); let from: Vec<usize> = (0..ok.len()).filter(|i| ok[*i]).collect(); let deep = self.depth(); let mut known: Vec<bool> = self.hole.iter().map(|v| *v == 0).collect(); let mut src = vec![None::<[i32; 2]>; known.len()]; let last = (0..known.len()).filter(|i| self.hole[*i] == 1).map(|i| deep[i]).max().unwrap_or(0);
        for d in 1..=last { let ring: Vec<usize> = (0..known.len()).filter(|i| self.hole[*i] == 1 && deep[*i] == d).collect(); for i in &ring { let (x, y) = (*i as i32 % w, *i as i32 / w); let mut best = (f32::MAX, [0, 0]);
                let look = |s: [i32; 2], most: f32| { let (mut e, mut n) = (0f32, 0f32); for dy in -R..=R { for dx in -R..=R { let (a, b) = (x + dx, y + dy); if a < 0 || b < 0 || a >= w || b >= h { continue; } let j = (b * w + a) as usize; if !known[j] { continue; } let t = if self.hole[j] == 0 { 1.5 } else { 1. }; e += t * far(self.c[j], self.c[((s[1] + dy) * w + s[0] + dx) as usize]); n += t; } if e > most * 60. { return f32::MAX; } } if n > 0. { e / n } else { f32::MAX } };
                let mut test = |s: [i32; 2], dice: &mut Dice| { if s[0] < 0 || s[1] < 0 || s[0] >= w || s[1] >= h || !ok[(s[1] * w + s[0]) as usize] { return; } let e = look(s, best.0) * (1. + 0.15 * (dice.roll() % 1000) as f32 / 1000.) + GUIDE * far(self.g[*i], self.g[(s[1] * w + s[0]) as usize]) + 0.8 * ((s[0] - x) as f32).hypot((s[1] - y) as f32); if e < best.0 { best = (e, s); } };
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (-1, 1), (1, -1)] { let (a, b) = (x + dx, y + dy); if a >= 0 && b >= 0 && a < w && b < h && let Some(s) = src[(b * w + a) as usize] { test([s[0] - dx, s[1] - dy], dice); } }
                for _ in 0..220 { let s = from[dice.upto(from.len() as i32) as usize] as i32; test([s % w, s / w], dice); } if best.0 < f32::MAX { src[*i] = Some(best.1); } }
            for i in ring { if let Some(s) = src[i] { self.c[i] = self.c[(s[1] * w + s[0]) as usize]; } known[i] = true; } }
    }
}

struct Dice(u32);
impl Dice { fn roll(&mut self) -> u32 { let mut x = self.0; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.0 = x; x } fn upto(&mut self, n: i32) -> i32 { (self.roll() % n.max(1) as u32) as i32 } }

/// Для каждого кусочка у дыры: откуда он взят и насколько похож
struct Match { at: Vec<[i32; 2]>, cost: Vec<f32>, todo: Vec<usize> }

impl Level {
    fn gap(&self, x: i32, y: i32, s: [i32; 2], most: f32, tie: f32) -> f32 {
        let (w, h) = (self.w as i32, self.h as i32); let mut d = tie * ((s[0] - x) as f32).hypot((s[1] - y) as f32) + GUIDE * 49. * far(self.g[(y * w + x) as usize], self.g[(s[1] * w + s[0]) as usize]); for dy in -R..=R { let b = y + dy; if b < 0 || b >= h { continue; } let (t, f) = ((b * w) as usize, ((s[1] + dy) * w) as usize);
            for dx in -R..=R { let a = x + dx; if a < 0 || a >= w { continue; } let i = t + a as usize; if self.hole[i] == 2 { continue; } let (p, q) = (self.c[i], self.c[f + (s[0] + dx) as usize]); let k = if self.hole[i] == 0 { 2.5 } else { 1. }; d += k * far(p, q); } if d >= most { return f32::MAX; } } d
    }
    fn seek(&self, m: &mut Match, ok: &[bool], times: usize, dice: &mut Dice, tie: f32) {
        let (w, h) = (self.w as i32, self.h as i32); for i in &m.todo { let (x, y) = (*i as i32 % w, *i as i32 / w); m.cost[*i] = self.gap(x, y, m.at[*i], f32::MAX, tie); }
        for n in 0..times { let back = n % 2 == 1; let s = if back { 1 } else { -1 }; for k in 0..m.todo.len() { let i = m.todo[if back { m.todo.len() - 1 - k } else { k }]; let (x, y) = (i as i32 % w, i as i32 / w);
            let tried = |c: [i32; 2], m: &mut Match| { if c[0] < 0 || c[1] < 0 || c[0] >= w || c[1] >= h || !ok[(c[1] * w + c[0]) as usize] || c == m.at[i] { return; } let d = self.gap(x, y, c, m.cost[i], tie); if d < m.cost[i] { m.cost[i] = d; m.at[i] = c; } };
            for (dx, dy) in [(s, 0), (0, s)] { let (a, b) = (x + dx, y + dy); if a >= 0 && b >= 0 && a < w && b < h { let j = (b * w + a) as usize; if m.cost[j] < f32::MAX { let q = m.at[j]; tried([q[0] - dx, q[1] - dy], m); } } }
            let mut span = w.max(h); while span > 0 { let q = m.at[i]; let c = [q[0] + dice.upto(2 * span + 1) - span, q[1] + dice.upto(2 * span + 1) - span]; tried(c, m); span /= 2; } } }
    }
    /// Каждая точка дыры складывается из всех кусочков, которые её накрывают; ближним к краю веры больше
    fn blend(&mut self, m: &Match, deep: &[u16], sharp: bool) {
        let (w, h) = (self.w as i32, self.h as i32); let mut v: Vec<f32> = m.todo.iter().map(|i| m.cost[*i]).filter(|c| *c < f32::MAX).collect(); if v.is_empty() { return; } let k = (v.len() * 3 / 4).min(v.len() - 1); let mid = *v.select_nth_unstable_by(k, f32::total_cmp).1; let soft = (mid * if sharp { 0.25 } else { 0.7 }).max(40.);
        let mut sum = vec![[0f32; 6]; self.w * self.h]; for i in &m.todo { if m.cost[*i] == f32::MAX { continue; } let (x, y) = (*i as i32 % w, *i as i32 / w); let q = m.at[*i]; let t = (-m.cost[*i] / soft).exp().max(1e-6) * 1.35f32.powi(-(deep[*i].min(60) as i32)); for dy in -R..=R { for dx in -R..=R { let (a, b) = (x + dx, y + dy); if a < 0 || b < 0 || a >= w || b >= h { continue; } let j = (b * w + a) as usize; if self.hole[j] != 1 { continue; } let c = self.c[((q[1] + dy) * w + q[0] + dx) as usize]; for k in 0..5 { sum[j][k] += c[k] * t; } sum[j][5] += t; } } }
        for (j, s) in sum.iter().enumerate() { if s[5] > 0. { self.c[j] = [0, 1, 2, 3, 4].map(|k| s[k] / s[5]); } }
    }
    fn start(&self, ok: &[bool], old: Option<(&Match, usize)>, dice: &mut Dice) -> Match {
        let (w, h) = (self.w, self.h); let from: Vec<usize> = (0..w * h).filter(|i| ok[*i]).collect(); let mut near = vec![false; w * h]; for i in 0..w * h { if self.hole[i] == 1 { let (x, y) = ((i % w) as i32, (i / w) as i32); for b in (y - R).max(0)..(y + R + 1).min(h as i32) { for a in (x - R).max(0)..(x + R + 1).min(w as i32) { near[b as usize * w + a as usize] = true; } } } }
        let todo: Vec<usize> = (0..w * h).filter(|i| near[*i]).collect(); let mut at = vec![[0i32; 2]; w * h]; for i in &todo { let any = from[dice.upto(from.len() as i32) as usize]; at[*i] = [(any % w) as i32, (any / w) as i32]; if let Some((m, ow)) = old { let (x, y) = (i % w, i / w); let j = (y / 2) * ow + x / 2; if m.cost[j] < f32::MAX { let c = [m.at[j][0] * 2 + (x & 1) as i32, m.at[j][1] * 2 + (y & 1) as i32]; if c[0] < w as i32 && c[1] < h as i32 && ok[c[1] as usize * w + c[0] as usize] { at[*i] = c; } } } }
        Match { at, cost: vec![f32::MAX; w * h], todo }
    }
}

/// Заполняет одно место. `rest`: ещё не убранные куски того же мазка, из них брать нельзя
fn fill(img: &RgbaImage, path: &[P], rest: &[(Vec<P>, f32)], r: f32, seed: u32) -> Option<Patch> {
    let (iw, ih) = (img.width() as f32, img.height() as f32); let soft = (r * 0.16).clamp(1.2, 12.); let big = r + soft; let b = bounds(path, big); if b[2] < 0. || b[3] < 0. || b[0] > iw || b[1] > ih { return None; } let span = (b[2] - b[0]).max(b[3] - b[1]);
    // окно вокруг дыры: отсюда берутся кусочки; если дыра у края, окно шире с другой стороны
    let room = (span * 1.1).max(9. * r).max(40.); let (x0, y0, x1, y1) = ((b[0] - room).max(0.) as u32, (b[1] - room).max(0.) as u32, (b[2] + room).min(iw).ceil() as u32, (b[3] + room).min(ih).ceil() as u32); let (ww, wh) = (x1 - x0, y1 - y0); if ww < 12 || wh < 12 { return None; }
    let far = |v: &[P], r: f32| { let c = bounds(v, r); c[2] < x0 as f32 || c[3] < y0 as f32 || c[0] > x1 as f32 || c[1] > y1 as f32 }; let rest: Vec<&(Vec<P>, f32)> = rest.iter().filter(|(v, r)| !far(v, *r)).collect(); let k = (420. / ww.max(wh) as f32).min(1.); let (w, h) = (((ww as f32 * k).round() as usize).max(12), ((wh as f32 * k).round() as usize).max(12)); let (kx, ky) = (ww as f32 / w as f32, wh as f32 / h as f32);
    let view = image::imageops::crop_imm(img, x0, y0, ww, wh).to_image(); let small = if k < 1. { image::imageops::resize(&view, w as u32, h as u32, image::imageops::FilterType::Triangle) } else { view.clone() };
    let place = |x: usize, y: usize| [x0 as f32 + (x as f32 + 0.5) * kx, y0 as f32 + (y as f32 + 0.5) * ky]; let edge = kx.max(ky) * 0.75;
    let hole: Vec<u8> = (0..w * h).map(|i| { let p = place(i % w, i / w); if from_path(p, path) < big + edge { 1 } else if rest.iter().any(|(v, r)| from_path(p, v) < r + edge) { 2 } else { 0 } }).collect(); let mut top = Level { w, h, c: small.pixels().map(|p| [p[0] as f32, p[1] as f32, p[2] as f32, 0., 0.]).collect(), g: vec![[0.; 5]; w * h], hole }; top.weave();
    if !top.hole.contains(&1) { return None; } let mut levels = vec![top.clone()]; while levels.len() < 7 { let l = &levels[levels.len() - 1]; if l.w.min(l.h) < 28 || l.depth().iter().max().is_none_or(|d| *d <= 2) { break; } let n = l.half(); if n.sources().iter().filter(|v| **v).count() < 30 { break; } levels.push(n); }
    // грубое решение ищется несколько раз с разного начала; дальше идёт самое складное, а «другая заплатка» берёт следующее за ним
    let fine = if levels.len() > 2 { 2 } else { levels.len().saturating_sub(1) }; let mut tries: Vec<(f32, Match, Level)> = vec![]; let count = if levels.len() > fine { 7 } else { 1 };
    let run = |levels: &[Level], shift: usize, mut state: Option<(Match, Level)>, dice: &mut Dice| -> Option<(Match, Level)> { for (n, l) in levels.iter().enumerate().rev() { let n = n + shift; let mut l = l.clone(); let ok = l.sources(); if !ok.contains(&true) { return None; } let deep = l.depth(); let mut m = l.start(&ok, state.as_ref().map(|(m, p)| (m, p.w)), dice); let tie = 0.6 * (49. / l.w.max(l.h) as f32);
        if let Some((_, p)) = &state { for i in 0..l.c.len() { if l.hole[i] == 1 { let (x, y) = ((i % l.w) / 2, (i / l.w) / 2); l.c[i] = p.c[y.min(p.h - 1) * p.w + x.min(p.w - 1)]; } } } else { l.soak(); l.peel(&ok, dice); }
        let rounds = if n == 0 { 3 } else { 4 + n * 3 }; for t in 0..rounds { l.seek(&mut m, &ok, if t == 0 { 4 } else { 2 }, dice, tie); l.blend(&m, &deep, t + 1 == rounds); } state = Some((m, l)); } state };
    for t in 0..count { let mut dice = Dice(0x9E37_79B9 ^ (t as u32 + 1).wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0x2C1B_3C6D) | 1); if let Some((mut m, l)) = run(&levels[fine..], fine, None, &mut dice) { let ok = l.sources(); l.seek(&mut m, &ok, 2, &mut dice, 0.); let v: Vec<f32> = m.todo.iter().map(|i| m.cost[*i]).filter(|c| *c < f32::MAX).collect(); let e = v.iter().map(|c| c.sqrt()).sum::<f32>() / v.len().max(1) as f32; tries.push((e, m, l)); } }
    tries.sort_by(|a, b| a.0.total_cmp(&b.0)); if tries.is_empty() { return None; } let (_, m, l) = tries.swap_remove(0); let mut dice = Dice(0x297A_2D39 ^ seed.wrapping_mul(0x85EB_CA77) | 1); let (m, done) = if fine > 0 { run(&levels[..fine], 0, Some((m, l)), &mut dice)? } else { (m, l) }; top = done;
    // для каждой точки один сдвиг, от самого надёжного из накрывающих её кусочков: так сохраняется и резкость, и зерно
    let deep = top.depth(); let (wi, hi) = (w as i32, h as i32); let mut shift = vec![None::<[i32; 2]>; w * h]; let mut best = vec![f32::MAX; w * h]; for i in &m.todo { if m.cost[*i] == f32::MAX { continue; } let (x, y) = (*i as i32 % wi, *i as i32 / wi); let q = m.at[*i]; for dy in -R..=R { for dx in -R..=R { let (a, b) = (x + dx, y + dy); if a < 0 || b < 0 || a >= wi || b >= hi { continue; } let j = (b * wi + a) as usize; let v = m.cost[*i] * (1. + 0.06 * (dx * dx + dy * dy) as f32) * (1. + 0.08 * deep[*i].min(40) as f32) + 1.; if v < best[j] { best[j] = v; shift[j] = Some([q[0] - x, q[1] - y]); } } } }
    // у края свет подгоняется под соседей, дальше внутрь поправка затихает
    let mut fix = Level { w, h, c: vec![[0.; 5]; w * h], g: vec![], hole: vec![1; w * h] }; for i in 0..w * h { if top.hole[i] == 0 { fix.hole[i] = 0; let (x, y) = (i % w, i / w); let by = [(x > 0).then(|| i - 1), (x + 1 < w).then(|| i + 1), (y > 0).then(|| i - w), (y + 1 < h).then(|| i + w)].into_iter().flatten().any(|j| top.hole[j] == 1); if by && let Some(s) = shift[i] { let j = ((y as i32 + s[1]) * wi + x as i32 + s[0]) as usize; if let Some(c) = top.c.get(j) { for k in 0..3 { fix.c[i][k] = (top.c[i][k] - c[k]).clamp(-22., 22.); } } } } else if top.hole[i] == 2 { fix.hole[i] = 0; } } { let mut f = Level { w, h, c: fix.c, g: vec![], hole: fix.hole }; f.soak(); fix = f; }
    let get = |x: f32, y: f32| -> [f32; 3] { let (x, y) = (x.clamp(0., ww as f32 - 1.), y.clamp(0., wh as f32 - 1.)); let (i, j) = (x as u32, y as u32); let (u, v) = (x - i as f32, y - j as f32); let p = |a: u32, b: u32| view.get_pixel(a.min(ww - 1), b.min(wh - 1)); let (a, b, c, d) = (p(i, j), p(i + 1, j), p(i, j + 1), p(i + 1, j + 1)); [0, 1, 2].map(|k| (a[k] as f32 * (1. - u) + b[k] as f32 * u) * (1. - v) + (c[k] as f32 * (1. - u) + d[k] as f32 * u) * v) };
    let (px0, py0, px1, py1) = (b[0].max(0.) as u32, b[1].max(0.) as u32, b[2].min(iw).ceil() as u32, b[3].min(ih).ceil() as u32); let mut out = RgbaImage::new(px1.saturating_sub(px0).max(1), py1.saturating_sub(py0).max(1));
    for (x, y, o) in out.enumerate_pixels_mut() { let p = [(px0 + x) as f32 + 0.5, (py0 + y) as f32 + 0.5]; let d = from_path(p, path); if d >= big { continue; } let a = ((big - d) / soft).min(1.); let a = a * a * (3. - 2. * a); let (sx, sy) = ((p[0] - x0 as f32) / kx - 0.5, (p[1] - y0 as f32) / ky - 0.5); let (i, j) = (sx.floor(), sy.floor()); let (u, v) = (sx - i, sy - j); let mut s = [0f32; 4];
        for (dx, dy, t) in [(0, 0, (1. - u) * (1. - v)), (1, 0, u * (1. - v)), (0, 1, (1. - u) * v), (1, 1, u * v)] { if t <= 1e-3 { continue; } let q = ((j as i32 + dy).clamp(0, hi - 1) * wi + (i as i32 + dx).clamp(0, wi - 1)) as usize; let Some(o) = shift[q] else { continue }; let c = get(p[0] - x0 as f32 - 0.5 + o[0] as f32 * kx, p[1] - y0 as f32 - 0.5 + o[1] as f32 * ky); let f = fix.c[q]; let g = (-(deep[q] as f32) * 0.05).exp(); for k in 0..3 { s[k] += (c[k] + f[k] * g) * t; } s[3] += t; }
        if s[3] > 0. { *o = image::Rgba([(s[0] / s[3] + 0.5).clamp(0., 255.) as u8, (s[1] / s[3] + 0.5).clamp(0., 255.) as u8, (s[2] / s[3] + 0.5).clamp(0., 255.) as u8, (a * 255. + 0.5) as u8]); } }
    Some(Patch { x: px0, y: py0, img: out })
}

/// Уже найденные заплатки: новый мазок не заставляет искать прежние заново
#[derive(Default)]
pub struct Memory(Mutex<HashMap<u64, Arc<Vec<Patch>>>>);
impl Memory { pub fn clear(&self) { self.0.lock().unwrap_or_else(|e| e.into_inner()).clear(); }
    /// Снимок без лишнего. `img`: он же, но ещё нетронутый
    pub fn clean(&self, img: &RgbaImage, w: Wipes) -> RgbaImage {
        let mut out = img.clone(); let v = w.list(); let mut past = DefaultHasher::new(); let put_in = |h: &mut DefaultHasher, s: &Stroke| { for p in &s.path { p.map(f32::to_bits).hash(h); } s.r.to_bits().hash(h); s.seed.hash(h); };
        for (i, s) in v.iter().enumerate() { put_in(&mut past, s); let mut h = past.clone(); for o in v[i + 1..].iter().filter(|o| s.near(o)) { 1u8.hash(&mut h); put_in(&mut h, o); } let key = h.finish(); let old = self.0.lock().unwrap_or_else(|e| e.into_inner()).get(&key).cloned(); if let Some(ps) = old { for p in ps.iter() { put(&mut out, p); } } else { let ps = Arc::new(wipe(&mut out, s, &v[i + 1..])); self.0.lock().unwrap_or_else(|e| e.into_inner()).insert(key, ps); } } out
    } }

/// Снимок без лишнего
pub fn clean(img: &RgbaImage, w: Wipes) -> RgbaImage { let mut out = img.clone(); let v = w.list(); for (i, s) in v.iter().enumerate() { wipe(&mut out, s, &v[i + 1..]); } out }

#[cfg(test)]
mod tests {
    use super::*;
    fn ground(x: u32, y: u32) -> [u8; 3] { let stripe = if (y / 9) % 2 == 0 { 120 } else { 168 }; let n = ((x * 7919 ^ y * 104729) % 9) as u8; [stripe + n, 110 + n + (x / 12) as u8, 90 + n] }
    #[test]
    fn dot_disappears_into_stripes() {
        let real = RgbaImage::from_fn(300, 220, |x, y| { let c = ground(x, y); image::Rgba([c[0], c[1], c[2], 255]) }); let mut img = real.clone(); for (x, y, p) in img.enumerate_pixels_mut() { if (x as f32 - 150.).hypot(y as f32 - 110.) < 14. { *p = image::Rgba([10, 10, 230, 255]); } }
        let s = Stroke { path: vec![[0.5, 110. / 300.]], r: 17. / 300., seed: 0 }; let a = clean(&img, Wipes::new(vec![s.clone()])); let far: f32 = a.pixels().zip(real.pixels()).map(|(a, b)| (0..3).map(|k| (a[k] as f32 - b[k] as f32).abs()).sum::<f32>()).sum::<f32>() / (3. * 17. * 17. * 3.14); assert!(far < 9., "{far}");
        assert_eq!(a, clean(&img, Wipes::new(vec![s]))); // повтор даёт то же самое
        for p in [[0., 0.], [1., 0.7], [0.999, 0.01]] { clean(&img, Wipes::new(vec![Stroke { path: vec![p], r: 0.04, seed: 1 }])); } // у края не падает
    }
}

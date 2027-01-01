//! Рамка и подпись: всё, что на листе вокруг снимка. Рисуется точка в точку для того места, куда смотрят, поэтому при увеличении не расплывается.
//! Размеры внутри в долях длинной стороны снимка, чтобы рамка была одинаковой у маленькой картинки и у готового отпечатка.
use crate::frame::Window;
use skrifa::{FontRef, MetadataProvider, instance::{LocationRef, Size}, outline::{DrawSettings, OutlinePen}};

type P = [f32; 2];
pub type Rgb = [u8; 3];

pub const NOTES: usize = 4;
const ROOM: usize = 120;

/// Подпись. `at`: середина, доли листа; `size`: высота шрифта в долях длинной стороны снимка
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Note { t: [u8; ROOM], n: u8, pub at: P, pub size: f32, pub font: u8, pub ink: Rgb, pub turn: f32, /// чем написано: `TOOLS`
    pub tool: u8 }
impl Note {
    pub fn new(s: &str, at: P, size: f32, font: u8, ink: Rgb) -> Self { let mut n = Self { t: [0; ROOM], n: 0, at, size, font, ink, turn: 0., tool: 0 }; n.set(s); n }
    pub fn text(&self) -> &str { std::str::from_utf8(&self.t[..self.n as usize]).unwrap_or("") }
    /// Лишнее, что не помещается, отбрасывается
    pub fn set(&mut self, s: &str) { let mut n = s.len().min(ROOM); while !s.is_char_boundary(n) { n -= 1; } self.t = [0; ROOM]; self.t[..n].copy_from_slice(&s.as_bytes()[..n]); self.n = n as u8; }
}

/// `kind`: какая рамка; `tint`: цвет каймы или стола под ней; `form`: пропорции листа; `date`: когда снято, секунды, 0 если даты на снимке нет
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mat { pub kind: u8, pub wide: f32, pub round: f32, pub tint: Rgb, pub form: u8, /// штрихи вокруг снимка, по биту: `lab::EXTRAS`
    pub extra: u8, /// моментальная карточка и цвет её полей: ставит рецепт, сама рамка их не хранит
    pub card: u8, pub rim: u8, pub date: i64, pub notes: [Option<Note>; NOTES] }
impl Default for Mat { fn default() -> Self { Mat { kind: 0, wide: 0.5, round: 0., tint: WHITE, form: 0, extra: 0, card: 0, rim: 0, date: 0, notes: [None; NOTES] } } }

pub struct Kind { pub id: &'static str, pub name: &'static str, pub note: &'static str, pub tint: Rgb, /// тянется ли ширина
    pub wide: bool, /// красится сам лист, а не стол под ним
    pub own: bool }
const WHITE: Rgb = [246, 244, 239];
const fn kind(id: &'static str, name: &'static str, note: &'static str, tint: Rgb, wide: bool, own: bool) -> Kind { Kind { id, name, note, tint, wide, own } }
pub static KINDS: [Kind; 14] = [
    kind("none", "Без рамки", "", WHITE, false, true),
    kind("plain", "Кайма", "ровное поле любого цвета", WHITE, true, true),
    kind("matt", "Паспарту", "картон с косым срезом", [238, 234, 224], true, true),
    kind("instant", "Моменталка", "широкий низ под подпись", [244, 242, 236], false, true),
    kind("film", "Плёнка", "перфорация и номера кадров", [232, 228, 217], false, false),
    kind("slide", "Слайд", "картонная рамка для проектора", [44, 43, 42], false, false),
    kind("carrier", "Чёрный край", "негатив отпечатан вместе с краем", WHITE, true, true),
    kind("deckle", "Зубчики", "фигурный обрез, как в семейном альбоме", [72, 60, 50], true, false),
    kind("album", "Альбом", "уголки на чёрной странице", [40, 37, 34], true, true),
    kind("ticket", "Билет", "корешок с линией отрыва", [58, 66, 70], false, false),
    kind("gallery", "Галерея", "багет на стене", [214, 210, 202], true, false),
    kind("double", "Двойное", "видна кромка второго листа", [238, 234, 224], true, true), kind("emboss", "Тиснёное", "линия вдавлена в картон", [236, 231, 219], true, true), kind("french", "Французское", "тонкие линии и бледная заливка", [232, 222, 200], true, true),
];
const PLAIN: u8 = 1; const MATT: u8 = 2; const INSTANT: u8 = 3; const FILM: u8 = 4; const SLIDE: u8 = 5; const CARRIER: u8 = 6; const DECKLE: u8 = 7; const ALBUM: u8 = 8; const TICKET: u8 = 9; const GALLERY: u8 = 10; const DOUBLE: u8 = 11; const EMBOSS: u8 = 12; const FRENCH: u8 = 13;

pub const FORMS: [(&str, f32); 6] = [("Свой", 0.), ("1:1", 1.), ("4:5", 0.8), ("3:2", 1.5), ("16:9", 16. / 9.), ("9:16", 9. / 16.)];
pub const FONTS: [&str; 9] = ["Прямой", "Курсив", "От руки", "Машинка", "Плакат", "Фломастер", "Беглый", "Школьный", "Узкий"];
/// Чем написано. Печать ровная; рукой буквы пляшут, а краска ложится неровно
pub const TOOLS: [&str; 4] = ["Печать", "Ручка", "Маркер", "Карандаш"];
static FACES: [&[u8]; 9] = [include_bytes!("../../urd/fonts/Jost-Regular.ttf"), include_bytes!("../../urd/fonts/CormorantGaramond-MediumItalic.ttf"), include_bytes!("../../urd/fonts/Caveat-Medium.ttf"), include_bytes!("../../urd/fonts/FiraMono-Regular.ttf"), include_bytes!("../../urd/fonts/Onest-Medium.ttf"), include_bytes!("../../urd/fonts/ShantellSans-Marker.ttf"), include_bytes!("../../urd/fonts/MarckScript-Regular.ttf"), include_bytes!("../../urd/fonts/BadScript-Regular.ttf"), include_bytes!("../../urd/fonts/AmaticSC-Bold.ttf")];

/// Лист: снимок и всё вокруг него. Без рамки совпадает со снимком. Микроны; `at`: где на листе левый верхний угол снимка
#[derive(Clone, Copy, Debug)]
pub struct Board { pub win: Window, pub s: P, pub at: P, pub mat: Mat }

fn dot2(d: P) -> f32 { d[0].hypot(d[1]) }

impl Board {
    pub fn new(mat: Mat, win: Window) -> Self {
        let l = win.s[0].max(win.s[1]); let (w, h) = (win.s[0] / l, win.s[1] / l); let lies = w >= h; let k = 0.3 + 1.4 * mat.wide; let all = |v: f32| [v; 4];
        // поля слева, сверху, справа, снизу
        let mut m = match mat.kind { INSTANT if mat.card > 0 => crate::lab::card_shape(mat.card, lies).0, PLAIN => all(0.055 * k), MATT | DOUBLE | EMBOSS | FRENCH => [0.13 * k, 0.13 * k, 0.13 * k, 0.155 * k], INSTANT => [0.05, 0.055, 0.05, 0.19], FILM => if lies { [0.05, 0.153, 0.05, 0.153] } else { [0.153, 0.05, 0.153, 0.05] }, SLIDE => { let side = 1.36 + 0.10; [(side - w) / 2., (side - h) / 2., (side - w) / 2., (side - h) / 2.] }
            CARRIER => all(0.045 + 0.055 * k), DECKLE => all(0.055 * k + 0.045), ALBUM => all(0.03 + 0.10 * k), TICKET => if lies { [0.10, 0.10, 0.30, 0.10] } else { [0.10, 0.10, 0.10, 0.30] }, GALLERY => { let v = 0.115 + 0.024 + 0.10 * k; [v, v * 0.92, v, v * 1.12] } _ => all(0.) };
        let (bw, bh) = (w + m[0] + m[2], h + m[1] + m[3]); let f = FORMS[(mat.form as usize).min(FORMS.len() - 1)].1; if f > 0. { let f = if f == 1.5 && !lies { 1. / f } else { f }; let (x, y) = ((bh * f - bw).max(0.) / 2., (bw / f - bh).max(0.) / 2.); m = [m[0] + x, m[1] + y, m[2] + x, m[3] + y]; }
        Self { win, s: [(w + m[0] + m[2]) * l, (h + m[1] + m[3]) * l], at: [m[0] * l, m[1] * l], mat }
    }
    fn long(&self) -> f32 { self.win.s[0].max(self.win.s[1]) }
    /// Место на листе (доли листа) в долях самого снимка: за его краями меньше нуля или больше единицы
    pub fn photo(&self, u: P) -> P { [(u[0] * self.s[0] - self.at[0]) / self.win.s[0], (u[1] * self.s[1] - self.at[1]) / self.win.s[1]] }
    pub fn film(&self, u: P) -> Option<P> { let u = self.photo(u); u.iter().all(|v| (0. ..=1.).contains(v)).then(|| self.win.film(u)) }
    pub fn sheet(&self, f: P) -> P { let u = self.win.sheet(f); [(u[0] * self.win.s[0] + self.at[0]) / self.s[0], (u[1] * self.win.s[1] + self.at[1]) / self.s[1]] }
    pub fn bare(&self) -> bool { self.mat == Mat::default() }

    /// Где подпись встанет сама: место, высота шрифта, цвет
    pub fn slot(&self) -> (P, f32, Rgb) {
        let l = self.long(); let (bottom, photo) = ((self.at[1] + self.win.s[1]) / l, self.win.s[1] / l); let (x, all) = ((self.at[0] + self.win.s[0] / 2.) / self.s[0], self.s[1] / l); let dark = [44, 40, 36]; let put = |y: f32| [x, y / all]; let tint = self.mat.tint; let light = tint.iter().map(|v| *v as u32).sum::<u32>() > 380; let on = if light { dark } else { [236, 230, 218] };
        match self.mat.kind { INSTANT if self.sideways() => { let right = (self.at[0] + self.win.s[0]) / l; let m = self.s[0] / l - right; ([(right + m * 0.5) / (self.s[0] / l), (self.at[1] + self.win.s[1] / 2.) / self.s[1]], (m * 0.36).clamp(0.022, 0.085), if matches!(self.mat.rim, 1) { [236, 230, 218] } else { dark }) }
            INSTANT if self.mat.card > 0 => { let m = all - bottom; (put(bottom + m * 0.5), (m * 0.36).clamp(0.022, 0.085), if matches!(self.mat.rim, 1) { [236, 230, 218] } else { dark }) } 0 | FILM => (put(bottom - photo * 0.09), 0.05, WHITE), INSTANT => (put(bottom + 0.092), 0.075, dark), SLIDE => (put(bottom + (1.36 - photo) / 4.), 0.042, dark), DECKLE => (put(bottom - photo * 0.09), 0.05, WHITE), TICKET => (put(bottom + 0.026), 0.032, dark), GALLERY => { let m = 0.10 * (0.3 + 1.4 * self.mat.wide); (put(bottom + m * 0.5), (m * 0.42).clamp(0.02, 0.045), dark) } _ => { let m = all - bottom; (put(bottom + m * 0.5), (m * 0.42).clamp(0.022, 0.05), on) } }
    }
    /// Камеру держали набок: широкое поле карточки оказалось справа
    pub fn sideways(&self) -> bool { self.mat.kind == INSTANT && self.mat.card > 0 && self.s[0] - self.at[0] - self.win.s[0] > (self.s[1] - self.at[1] - self.win.s[1]) * 1.3 }
    /// Попали ли в широкое поле карточки, где пишут
    pub fn margin(&self, p: P) -> bool { self.mat.kind == INSTANT && if self.sideways() { p[0] > self.at[0] + self.win.s[0] && p[0] < self.s[0] && p[1] > 0. && p[1] < self.s[1] } else { p[1] > self.at[1] + self.win.s[1] && p[1] < self.s[1] && p[0] > 0. && p[0] < self.s[0] } }
    /// Новая подпись там, где ей место; на карточке вторая строка встаёт под первой
    pub fn fresh(&self, before: usize) -> Note {
        let (mut at, mut size, ink) = self.slot(); let card = self.mat.kind == INSTANT; let l = self.long();
        if before > 0 { if card { let (a, m, all) = if self.sideways() { (0, self.s[0] - self.at[0] - self.win.s[0], self.s[0]) } else { (1, self.s[1] - self.at[1] - self.win.s[1], self.s[1]) }; at[a] = 1. - m * (0.16 + 0.22 * (before - 1) as f32).min(0.9) / all; size = (m / l * 0.2).max(0.016); } else { at[1] = (at[1] - before as f32 * size * 1.6).max(0.05); } }
        let mut n = Note::new("", at, size, if card { 5 } else { 2 }, ink); if card { n.tool = 2; n.turn = if self.sideways() { -90. } else { 0. } } n
    }
    /// Длинная подпись уменьшается, чтобы не вылезти за лист
    pub fn fit(&self, n: &mut Note) { let along = if (n.turn.abs() - 90.).abs() < 30. { 1 } else { 0 }; let room = self.s[along] / self.long() * 0.92; let w = Run::of(n.text(), n.font).wide; if w * n.size > room { n.size = (room / w).max(0.008); } }
    /// Углы подписи на листе, микроны
    pub fn corners(&self, n: &Note) -> [P; 4] { let l = self.long(); let r = Run::of(n.text(), n.font); let (hw, hh) = (r.wide * n.size / 2., n.size * 0.5); let c = [n.at[0] * self.s[0], n.at[1] * self.s[1]]; let (s, co) = n.turn.to_radians().sin_cos(); [[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]].map(|p| [c[0] + (p[0] * co - p[1] * s) * l, c[1] + (p[0] * s + p[1] * co) * l]) }
}

// ---- буквы
/// Строка в виде отрезков; единица это высота шрифта, начало в середине строки
struct Run { lines: Vec<(P, P)>, wide: f32 }
struct Pen<'a> { out: &'a mut Vec<(P, P)>, x: f32, first: P, last: P }
impl Pen<'_> { fn to(&mut self, p: P) { if p != self.last { self.out.push((self.last, p)); } self.last = p; } fn at(&self, x: f32, y: f32) -> P { [x + self.x, -y] } }
impl OutlinePen for Pen<'_> {
    fn move_to(&mut self, x: f32, y: f32) { self.first = self.at(x, y); self.last = self.first; }
    fn line_to(&mut self, x: f32, y: f32) { let p = self.at(x, y); self.to(p); }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) { let (o, c, e) = (self.last, self.at(a, b), self.at(x, y)); for i in 1..=8 { let t = i as f32 / 8.; let u = 1. - t; self.to([0, 1].map(|k| u * u * o[k] + 2. * u * t * c[k] + t * t * e[k])); } }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) { let (o, c1, c2, e) = (self.last, self.at(a, b), self.at(c, d), self.at(x, y)); for i in 1..=10 { let t = i as f32 / 10.; let u = 1. - t; self.to([0, 1].map(|k| u * u * u * o[k] + 3. * u * u * t * c1[k] + 3. * u * t * t * c2[k] + t * t * t * e[k])); } }
    fn close(&mut self) { let f = self.first; self.to(f); }
}
impl Run {
    fn of(s: &str, font: u8) -> Self {
        let mut lines = vec![]; let mut x = 0.; let faces: Vec<FontRef> = [font as usize % FACES.len(), 4].iter().filter_map(|i| FontRef::new(FACES[*i]).ok()).collect(); let size = Size::new(1.);
        // буквы, которой в шрифте нет, берётся из запасного
        for c in s.chars() { let Some((f, g)) = faces.iter().find_map(|f| f.charmap().map(c).filter(|g| g.to_u32() != 0).map(|g| (f, g))) else { continue }; let mut pen = Pen { out: &mut lines, x, first: [0.; 2], last: [0.; 2] }; if let Some(o) = f.outline_glyphs().get(g) { let _ = o.draw(DrawSettings::unhinted(size, LocationRef::default()), &mut pen); } x += f.glyph_metrics(size, LocationRef::default()).advance_width(g).unwrap_or(0.4); }
        for (a, b) in &mut lines { for p in [a, b] { p[0] -= x / 2.; p[1] += 0.29; } } Self { lines, wide: x }
    }
    /// То же от руки: каждая буква чуть сдвинута, повёрнута и не того роста, край неровный. Одна и та же строка всегда ложится одинаково
    fn hand(s: &str, font: u8, tool: u8) -> Self {
        if tool == 0 { return Self::of(s, font); } let mut out = vec![]; let all = Self::of(s, font).wide; let mut x = -all / 2.;
        for (i, c) in s.chars().enumerate() { let mut b = [0u8; 4]; let one = Self::of(c.encode_utf8(&mut b), font); let r = |k: i32| hash(i as i32 * 7 + k, c as i32 + font as i32) - 0.5; let calm = if font == 6 { 0.35 } else { 1. }; let (sn, cs) = (r(1) * 0.085 * calm).sin_cos(); let z = 1. + r(2) * 0.075 * calm; let o = [x + one.wide / 2. + r(3) * 0.018 * calm, r(4) * 0.05 * calm + 0.022 * (x * 1.7 + 1.).sin() * calm];
            let edge = match tool { 2 => 0.010, 3 => 0.007, _ => 0.006 }; let f = |p: P| { let p = [p[0] + edge * 2. * (noise(p[0] * 9. + i as f32 * 3.7, p[1] * 9.) - 0.5), p[1] + edge * 2. * (noise(p[0] * 9. + 50., p[1] * 9. + i as f32 * 5.1) - 0.5)]; [o[0] + (p[0] * cs - p[1] * sn) * z, o[1] + (p[0] * sn + p[1] * cs) * z] }; out.extend(one.lines.iter().map(|(a, b)| (f(*a), f(*b)))); x += one.wide; }
        Self { lines: out, wide: all }
    }
    fn put(self, at: P, size: f32, turn: f32, ink: [f32; 3], a: f32) -> Text { let (s, c) = turn.to_radians().sin_cos(); let f = |p: P| [at[0] + (p[0] * c - p[1] * s) * size, at[1] + (p[0] * s + p[1] * c) * size]; let lines: Vec<(P, P)> = self.lines.iter().map(|(a, b)| (f(*a), f(*b))).collect(); let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN]; for (p, q) in &lines { for v in [p, q] { b = [b[0].min(v[0]), b[1].min(v[1]), b[2].max(v[0]), b[3].max(v[1])]; } } Text { lines, b, ink, a, by: (0, size, at) } }
}
struct Text { lines: Vec<(P, P)>, b: [f32; 4], ink: [f32; 3], a: f32, /// чем написано, рост букв и место
    by: (u8, f32, P) }
impl Text {
    /// Как легла краска в этом месте. Чем мельче точка, тем виднее неровность
    fn lay(&self, p: P, px: f32) -> f32 {
        let (tool, size, at) = self.by; if tool == 0 { return 1. } let q = [(p[0] - at[0]) / size, (p[1] - at[1]) / size]; let see = |n: f32| (1.4 - px / size * n * 1.6).clamp(0., 1.);
        match tool {
            // шарик катится: бледные прожилки и редкие пропуски
            1 => { let a = noise(q[0] * 30. + q[1] * 12., q[1] * 30.) - 0.5; let b = noise(q[0] * 5., q[1] * 5. + 7.); 0.88 + (a * 0.34 * see(30.) + (b - 0.5) * 0.18) }
            // войлок: плотно, с полосами вдоль руки и тёмными лужицами
            2 => { let a = noise(q[0] * 2.5 + 3., q[1] * 34.) - 0.5; let b = noise(q[0] * 3.1, q[1] * 3.1) - 0.5; 0.93 + a * 0.16 * see(34.) + b * 0.12 }
            // грифель цепляется за бугры бумаги
            _ => { let t = noise(p[0] * 620., p[1] * 620.) * 0.6 + noise(p[0] * 1300., p[1] * 1300.) * 0.4; let s = (1.3 - px * 620.).clamp(0., 1.); let v = ((t - 0.26) / 0.34).clamp(0., 1.); 0.60 + (v * 0.92 - 0.60) * s }
        }.clamp(0., 1.)
    }
    /// Сколько каждой точки строки пикселей закрыто буквами. `x0`, `y`: левый верхний угол строки, `px`: размер точки
    fn row(&self, x0: f32, y: f32, px: f32, out: &mut [f32], hits: &mut Vec<(f32, i32)>) -> bool {
        const SUB: usize = 5; if y + px < self.b[1] || y > self.b[3] || self.b[2] < x0 || self.b[0] > x0 + px * out.len() as f32 { return false; } out.fill(0.); let near: Vec<&(P, P)> = self.lines.iter().filter(|(a, b)| a[1].min(b[1]) <= y + px && a[1].max(b[1]) >= y).collect(); if near.is_empty() { return false; }
        for i in 0..SUB { let v = y + (i as f32 + 0.5) / SUB as f32 * px; hits.clear(); for (a, b) in &near { if (a[1] <= v) != (b[1] <= v) { hits.push(((a[0] + (v - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) - x0) / px, if b[1] > a[1] { 1 } else { -1 })); } } hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut n = 0; for w in 0..hits.len().saturating_sub(1) { n += hits[w].1; if n == 0 { continue; } let (a, b) = (hits[w].0.max(0.), hits[w + 1].0.min(out.len() as f32)); if b <= a { continue; } let (i, j) = (a as usize, (b as usize).min(out.len() - 1)); if i == j { out[i] += (b - a) / SUB as f32; } else { out[i] += (i as f32 + 1. - a) / SUB as f32; for o in &mut out[i + 1..j] { *o += 1. / SUB as f32; } out[j] += (b - j as f32) / SUB as f32; } } }
        true
    }
}

// ---- мелочи для рисования
fn hash(x: i32, y: i32) -> f32 { let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77); h ^= h >> 15; h = h.wrapping_mul(0x2C1B_3C6D); h ^= h >> 12; h = h.wrapping_mul(0x297A_2D39); h ^= h >> 15; h as f32 / u32::MAX as f32 }
fn noise(x: f32, y: f32) -> f32 { let (i, j) = (x.floor(), y.floor()); let (u, v) = (x - i, y - j); let (u, v) = (u * u * (3. - 2. * u), v * v * (3. - 2. * v)); let (i, j) = (i as i32, j as i32); let l = |a: f32, b: f32, t: f32| a + (b - a) * t; l(l(hash(i, j), hash(i + 1, j), u), l(hash(i, j + 1), hash(i + 1, j + 1), u), v) }
fn grain(q: P, n: f32) -> f32 { noise(q[0] * n, q[1] * n) * 0.6 + noise(q[0] * n * 2.7 + 9., q[1] * n * 2.7) * 0.4 - 0.5 }
#[derive(Clone, Copy)]
struct Box2 { a: P, b: P }
impl Box2 {
    fn grow(self, v: f32) -> Self { Self { a: [self.a[0] - v, self.a[1] - v], b: [self.b[0] + v, self.b[1] + v] } }
    /// Расстояние до края: внутри меньше нуля
    fn far(self, q: P, r: f32) -> f32 { let d = [0, 1].map(|i| ((q[i] - (self.a[i] + self.b[i]) / 2.).abs() - (self.b[i] - self.a[i]) / 2.) + r); d[0].max(d[1]).min(0.) + dot2([d[0].max(0.), d[1].max(0.)]) - r }
    fn mid(self) -> P { [(self.a[0] + self.b[0]) / 2., (self.a[1] + self.b[1]) / 2.] }
}
/// Накрытая доля точки: `d` расстояние до края, внутри меньше нуля
fn inside(d: f32, px: f32) -> f32 { (0.5 - d / px).clamp(0., 1.) }
/// Линия толщиной `w`; тоньше точки она бледнеет, а не пропадает
fn line(d: f32, w: f32, px: f32) -> f32 { let w1 = w.max(px); inside(d.abs() - w1 / 2., px) * w / w1 }
fn of(c: Rgb) -> [f32; 3] { c.map(|v| v as f32 / 255.) }
fn times(c: [f32; 3], k: f32) -> [f32; 3] { c.map(|v| v * k) }
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] { [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t) }
/// Слой: цвет уже умножен на плотность
#[derive(Clone, Copy)]
struct Ink([f32; 4]);
impl Ink { fn lay(&mut self, c: [f32; 3], a: f32) { if a <= 0. { return; } let a = a.min(1.); for i in 0..3 { self.0[i] = c[i] * a + self.0[i] * (1. - a); } self.0[3] = a + self.0[3] * (1. - a); } }

const AMBER: [f32; 3] = [0.93, 0.62, 0.22];
const BRICK: [f32; 3] = [0.60, 0.22, 0.16];

/// Всё, что готовится один раз на картинку
struct Bench { kind: u8, extra: u8, card: u8, tint: [f32; 3], hole: Box2, all: Box2, body: Box2, round: f32, lies: bool, px: f32, glow: Vec<(P, P)>, lamp: Box2 }

impl Bench {
    /// Рамка в одной точке листа, без подписей
    fn at(&self, q: P) -> Ink {
        let (mut c, px, h, tint) = (Ink([0.; 4]), self.px, self.hole, self.tint); let d = h.far(q, self.round); let out = (d / px + 1.).clamp(0., 1.); let paper = |c: [f32; 3], k: f32| times(c, 1. + k * grain(q, 420.));
        // как глубоко точка внутри снимка от верхнего и левого края: там лежит тень картона
        let shade = |c: &mut Ink, k: f32| if d < 0. { let (x, y) = (q[0] - h.a[0], q[1] - h.a[1]); c.lay([0.; 3], (k * (-y / 0.007).exp() + k * 0.6 * (-x / 0.005).exp()).min(0.6)); };
        match self.kind {
            PLAIN => c.lay(paper(tint, 0.018), out),
            MATT => {
                c.lay(paper(tint, 0.03), out); let w = 0.0065; if d > 0. && d < w { let up = [h.a[0] - q[0], h.a[1] - q[1], q[0] - h.b[0], q[1] - h.b[1]]; let i = (0..4).max_by(|a, b| up[*a].total_cmp(&up[*b])).unwrap_or(0); c.lay([0.97, 0.965, 0.95].map(|v| v * [0.90, 0.80, 0.97, 1.][i]), inside(d - w, px)); }
                let g = (h.far(q, 0.) - 0.030).abs(); c.lay(times(tint, 0.80), line(g, 0.0012, px)); c.lay(times(tint, 1.06), line(h.far(q, 0.) - 0.0318, 0.0012, px)); shade(&mut c, 0.38);
            }
            DOUBLE => { c.lay(paper(tint, 0.03), out); let w = 0.020; if d > 0. { c.lay(paper(times(mix(tint, [0.42, 0.38, 0.33], 0.55), 1. - 0.25 * (-(w - d).max(0.) / 0.004).exp()), 0.03), inside(d - w, px)); c.lay([0.97, 0.965, 0.95], line(d - w, 0.004, px)); c.lay([0.97, 0.965, 0.95], inside(d - 0.004, px)); } shade(&mut c, 0.38); }
            EMBOSS => { c.lay(paper(tint, 0.03), out); let g = h.far(q, 0.) - 0.034; let up = [h.a[0] - q[0], h.a[1] - q[1], q[0] - h.b[0], q[1] - h.b[1]]; let i = (0..4).max_by(|a, b| up[*a].total_cmp(&up[*b])).unwrap_or(0); let lit = if i < 2 { 1. } else { -1. }; let t = 0.0035; c.lay(times(tint, 1. - 0.16 * lit), line(g - t, t, px)); c.lay(times(tint, 1. + 0.10 * lit), line(g + t, t, px)); c.lay([0.97, 0.965, 0.95], inside(d - 0.006, px) * out); shade(&mut c, 0.38); }
            FRENCH => { c.lay(paper(tint, 0.03), out); let g = h.far(q, 0.); c.lay(times(mix(tint, [0.72, 0.63, 0.45], 0.28), 1. + 0.05 * grain(q, 50.)), inside((g - 0.040).abs() - 0.010, px)); for (at, w) in [(0.018, 0.0012), (0.030, 0.0022), (0.050, 0.0012), (0.056, 0.0007)] { c.lay([0.42, 0.33, 0.20], line(g - at, w, px) * 0.75); } c.lay([0.97, 0.965, 0.95], inside(d - 0.006, px) * out); shade(&mut c, 0.38); }
            INSTANT if self.card > 0 => {
                // настоящая карточка: гладкое поле, тонкая кромка снимка; у отрывной реагент вытек на поля
                let e = -self.all.far(q, 0.); c.lay(paper(times(tint, 1. - 0.05 * (1. - e / 0.006).clamp(0., 1.)), 0.014), out);
                if crate::lab::leaks(self.card) { let big = self.card == 10; let reach = if big { 0.055 } else { 0.020 }; let edge = d - reach * (noise(q[0] * 21. + 3., q[1] * 21.) * 0.9 + noise(q[0] * 90., q[1] * 90. + 5.) * 0.35 - 0.25); let t = inside(edge, px.max(0.0012)); let tone = mix([0.30, 0.20, 0.12], [0.52, 0.50, 0.44], noise(q[0] * 13. + 8., q[1] * 13.)); c.lay(tone, t * (0.35 + 0.5 * noise(q[0] * 40., q[1] * 40. + 2.)) * out); c.lay([0.12, 0.08, 0.06], line(edge, 0.0022, px) * 0.55 * out); }
                else { c.lay(times(tint, 0.72), line(d - 0.0012, 0.0016, px) * 0.8); shade(&mut c, 0.16); }
            }
            INSTANT => { self.desk(&mut c, q, times(tint, 0.42), self.body, 0.012, out); let e = self.body.far(q, 0.012); let edge = (1. + e / 0.004).clamp(0., 1.) * 0.06; c.lay(paper(times(tint, 1. - edge), 0.02), out * inside(e, px)); c.lay(times(tint, 0.78), line(d - 0.0015, 0.0022, px)); shade(&mut c, 0.22); }
            FILM => {
                let (u, v, a, b) = if self.lies { (q[0] - h.a[0], q[1], h.a[1], h.b[1]) } else { (q[1] - h.a[1], q[0], h.a[0], h.b[0]) }; let long = if self.lies { h.b[0] - h.a[0] } else { h.b[1] - h.a[1] }; let strip = Box2 { a: [-1., a - 0.153], b: [1., b + 0.153] }; let e = strip.far([0., v], 0.); let base = [0.085, 0.070, 0.058];
                c.lay(self.table(q, paper(tint, 0.01)), out); c.lay([0.; 3], out * 0.30 * (-e.max(0.) / 0.012).exp()); let film = inside(e, px) * out; c.lay(times(base, 1. + 0.10 * grain(q, 160.)), film);
                // соседние кадры выглядывают по краям
                for w in [-0.028 - u, u - long - 0.028] { if v > a && v < b { c.lay(times([0.20, 0.175, 0.15], 0.8 + 0.5 * noise(q[0] * 9., q[1] * 9.)), inside(-w, px) * inside(a - v, px) * inside(v - b, px)); } }
                let pitch = 4.75 / 36.; let s = (u / pitch).rem_euclid(1.) - 0.5; for m in [a - 0.153 + 0.0945, b + 0.153 - 0.0945] { let hole = Box2 { a: [-0.0275, m - 0.039], b: [0.0275, m + 0.039] }.far([s * pitch, v], 0.013); c.lay(times(tint, 1.02), inside(hole, px) * film); c.lay([0.30, 0.25, 0.20], line(hole, 0.0016, px) * film); }
            }
            SLIDE => { let card = [0.945, 0.93, 0.90]; self.desk(&mut c, q, tint, self.body, 0.03, out); let e = self.body.far(q, 0.03); let body = inside(e, px) * out; c.lay(paper(times(card, 1. - 0.10 * (1. + e / 0.006).clamp(0., 1.)), 0.05), body); let g = h.far(q, 0.018) - 0.05; c.lay(times(card, 0.86), line(g, 0.0022, px)); c.lay([1.; 3], line(g - 0.0022, 0.0016, px) * 0.8); c.lay(times(card, 0.70), line(d - 0.002, 0.004, px) * out); shade(&mut c, 0.42); let m = [self.body.b[0] - 0.075, self.body.a[1] + 0.075]; c.lay(BRICK, inside(dot2([q[0] - m[0], q[1] - m[1]]) - 0.024, px) * 0.9); }
            CARRIER => { c.lay(paper(tint, 0.03), out); let rough = 0.010 + 0.011 * noise(q[0] * 34., q[1] * 34.) + 0.006 * noise(q[0] * 150., q[1] * 150.); let d = h.far(q, 0.); let inner = 0.0022 * noise(q[0] * 70. + 5., q[1] * 70.); c.lay(times([0.055, 0.05, 0.048], 1.), inside(d - rough, px) * inside(-d - inner, px)); }
            DECKLE => { let m = 0.024; let e = self.body.far(q, 0.); let near = { let x = (q[0] - self.body.a[0]).min(self.body.b[0] - q[0]); let y = (q[1] - self.body.a[1]).min(self.body.b[1] - q[1]); if x < y { q[1] } else { q[0] } }; let i = (near / m).round() as i32; let wave = 0.0052 * (std::f32::consts::TAU * near / m).cos() + 0.0012 * hash(i, 3); let e = e + 0.0052 - wave; let k = 0.4 * (-(self.body.far([q[0] - 0.003, q[1] - 0.007], 0.).max(0.)) / 0.014).exp(); c.lay(self.table(q, paper(tint, 0.10)), out); c.lay([0.; 3], out * k); let card = [0.955, 0.935, 0.885]; c.lay(paper(times(card, 1. - 0.05 * (1. + e / 0.007).clamp(0., 1.)), 0.02), out * inside(e, px)); c.lay(times(card, 0.90), line(d - 0.008, 0.0014, px)); }
            ALBUM => {
                let page = times(tint, 1. + 0.22 * grain(q, 300.) + 0.10 * grain(q, 60.)); c.lay(page, out); let rim = h.grow(0.013); let e = rim.far(q, 0.); c.lay([0.; 3], out * 0.45 * (-(rim.far([q[0] - 0.002, q[1] - 0.005], 0.).max(0.)) / 0.010).exp()); c.lay([0.93, 0.915, 0.88], out * inside(e, px));
                // уголки: снимок заправлен под них
                let dx = (q[0] - rim.a[0]).min(rim.b[0] - q[0]); let dy = (q[1] - rim.a[1]).min(rim.b[1] - q[1]); let s = (dx + dy - 0.082) / 1.414; let box_ = -(dx.min(dy) + 0.007); let e = s.max(box_); if s < 0.02 { c.lay([0.; 3], 0.30 * (-s.max(0.) / 0.004).exp() * inside(e.min(box_), px)); let cloth = mix(tint, [0.62, 0.58, 0.52], 0.22); c.lay(times(cloth, 1. + 0.10 * grain(q, 500.)), inside(e, px)); c.lay(times(cloth, 1.35), line(s + 0.004, 0.0013, px) * inside(box_, px)); }
            }
            TICKET => {
                let b = self.body; let card = [0.925, 0.875, 0.765]; let tear = if self.lies { b.b[0] - 0.20 } else { b.b[1] - 0.20 }; let (along, across, lo, hi) = if self.lies { (q[1], q[0], b.a[1], b.b[1]) } else { (q[0], q[1], b.a[0], b.b[0]) };
                let cut = |q: P| { let mut e = b.far(q, 0.); for (x, y) in [(b.a[0], b.a[1]), (b.b[0], b.a[1]), (b.b[0], b.b[1]), (b.a[0], b.b[1])] { e = e.max(0.020 - dot2([q[0] - x, q[1] - y])); } for y in [lo, hi] { let m = if self.lies { [tear, y] } else { [y, tear] }; e = e.max(0.016 - dot2([q[0] - m[0], q[1] - m[1]])); } e }; let e = cut(q);
                c.lay(self.table(q, paper(tint, 0.06)), out); c.lay([0.; 3], out * 0.42 * (-(cut([q[0] - 0.003, q[1] - 0.006]).max(0.)) / 0.013).exp()); let body = inside(e, px) * out; c.lay(paper(times(card, 1. + 0.05 * grain(q, 40.)), 0.05), body); let f = b.grow(-0.012); let r = f.far(q, 0.); c.lay(BRICK, line(r, 0.0022, px) * body * inside(0.024 - (along - lo).min(hi - along).min(9.).max((across - tear).abs()), px).max(((across - tear).abs() > 0.024) as u8 as f32) * 0.85);
                let s = (along / 0.0135).rem_euclid(1.) - 0.5; c.lay(times(tint, 0.9), inside(dot2([s * 0.0135, across - tear]) - 0.0030, px) * body); c.lay(BRICK, line(d - 0.0015, 0.0018, px) * 0.6);
            }
            GALLERY => {
                let m = [self.all.mid()[0], self.all.a[1]]; let lamp = 1.05 - 0.16 * (dot2([(q[0] - m[0]) * 0.8, q[1] - m[1]]) / 1.0).min(1.4); c.lay(paper(times(tint, lamp), 0.035), out); let f = self.body; for (dy, w, k) in [(0.012, 0.030, 0.30), (0.004, 0.008, 0.34)] { c.lay([0.; 3], out * k * (-(f.far([q[0], q[1] - dy], 0.).max(0.)) / w).exp()); }
                let e = f.far(q, 0.); let w = 0.024; let up = [f.a[0] - q[0], f.a[1] - q[1], q[0] - f.b[0], q[1] - f.b[1]]; let i = (0..4).max_by(|a, b| up[*a].total_cmp(&up[*b])).unwrap_or(0); let t = (-e / w).clamp(0., 1.); let vein = if i % 2 == 0 { noise(q[0] * 700., q[1] * 26.) } else { noise(q[0] * 26., q[1] * 700.) }; let wood = times([0.175, 0.125, 0.095], ([1.0, 1.35, 0.85, 0.65][i]) * (0.80 + 0.45 * vein) * (0.75 + 0.7 * (t * std::f32::consts::PI).sin())); c.lay(wood, inside(e, px) * out);
                let i2 = f.grow(-w); let g = i2.far(q, 0.); let card = [0.965, 0.955, 0.93]; let sh = (0.26 * (-(q[1] - i2.a[1]).max(0.) / 0.010).exp()).max(0.16 * (-(q[0] - i2.a[0]).max(0.) / 0.007).exp()); c.lay(paper(times(card, 1. - sh), 0.02), inside(g, px) * out); let b = 0.005; if d > 0. { let up = [h.a[0] - q[0], h.a[1] - q[1], q[0] - h.b[0], q[1] - h.b[1]]; let j = (0..4).max_by(|a, b| up[*a].total_cmp(&up[*b])).unwrap_or(0); c.lay([0.99, 0.985, 0.97].map(|v| v * [0.88, 0.78, 0.96, 1.][j]), inside(d - b, px) * out); } shade(&mut c, 0.30);
            }
            _ => {}
        }
        // след печатной формы, тиснёная линия
        if d > 0. { let b = h.far(q, 0.010); if self.extra & 1 != 0 { let g = b - 0.022; c.lay([0.; 3], 0.16 * (-(g.abs()) / 0.0035).exp() * (c.0[3] > 0.5) as u8 as f32); c.lay([1.; 3], 0.30 * line(g - 0.003, 0.002, px)); } if self.extra & 2 != 0 { c.lay([0.30, 0.25, 0.18], 0.55 * line(h.far(q, 0.) - 0.014, 0.0012, px)); } }
        // дата, впечатанная светящимися цифрами
        if !self.glow.is_empty() && self.lamp.far(q, 0.) < 0. { let d = self.glow.iter().map(|(a, b)| { let (e, f) = ([b[0] - a[0], b[1] - a[1]], [q[0] - a[0], q[1] - a[1]]); let t = ((e[0] * f[0] + e[1] * f[1]) / (e[0] * e[0] + e[1] * e[1])).clamp(0., 1.); dot2([f[0] - e[0] * t, f[1] - e[1] * t]) }).fold(f32::MAX, f32::min); c.lay([0.96, 0.26, 0.06], 0.55 * (-(d - 0.0008).max(0.) / 0.0014).exp()); c.lay([1., 0.60, 0.24], inside(d - 0.0009, px.max(0.0005))); c.lay([1., 0.86, 0.58], inside(d - 0.0003, px.max(0.0005)) * 0.8); }
        c
    }
    /// Стол под листом: ровный или льняной
    fn table(&self, q: P, c: [f32; 3]) -> [f32; 3] { if self.extra & 8 == 0 { return c; } let (x, y) = (q[0] * 230., q[1] * 230.); let over = (x.floor() + y.floor()).rem_euclid(2.) < 1.; let t = if over { (y.fract() - 0.5).abs() } else { (x.fract() - 0.5).abs() }; let far = (self.px * 230.).clamp(0., 1.); times(c, 1. + (0.16 - 0.55 * t) * (1. - far) + 0.18 * (noise(q[0] * 260., q[1] * 14.) + noise(q[0] * 14., q[1] * 260.) - 1.)) }
    fn desk(&self, c: &mut Ink, q: P, desk: [f32; 3], card: Box2, r: f32, out: f32) { c.lay(self.table(q, times(desk, 1. + 0.08 * grain(q, 300.))), out); c.lay([0.; 3], out * 0.45 * (-(card.far([q[0] - 0.002, q[1] - 0.007], r).max(0.)) / 0.014).exp()); }
}

/// Год, месяц и день по секундам от 1970 года
pub fn day(t: i64) -> (i64, i64, i64) { let z = t.div_euclid(86400) + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097); let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let m = if mp < 10 { mp + 3 } else { mp - 9 }; (yoe + era * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1) }

/// День, месяц, год
fn dated(t: i64) -> String { let (y, m, d) = day(t); format!("{d:02}.{m:02}.{y:04}") }

/// Семь палочек на цифру, чуть наклонённых
fn digits(s: &str, end: P, h: f32) -> Vec<(P, P)> {
    const ON: [u8; 10] = [0b1110111, 0b0100100, 0b1011101, 0b1101101, 0b0101110, 0b1101011, 0b1111011, 0b0100101, 0b1111111, 0b1101111]; let w = h * 0.5; let step = |c: char| match c { '.' => 0.36 * h, '1' => 0.46 * h, _ => 0.80 * h }; let mut x = end[0] - s.chars().map(step).sum::<f32>(); let mut v = vec![];
    for c in s.chars() { let x0 = if c == '1' { x - 0.34 * h } else { x }; let p = |u: f32, t: f32| [x0 + u * w + (1. - t) * h * 0.12, end[1] - h + t * h]; let g = 0.07; let mut put = |a: (f32, f32), b: (f32, f32)| { let (dx, dy) = ((b.0 - a.0) * g * 1.4, (b.1 - a.1) * g * 1.6); v.push((p(a.0 + dx, a.1 + dy), p(b.0 - dx, b.1 - dy))); };
        if c == '.' { put((0.02, 1.), (0.12, 1.)); } else if let Some(d) = c.to_digit(10) { for (i, (a, b)) in [((0., 0.), (1., 0.)), ((0., 0.), (0., 0.5)), ((1., 0.), (1., 0.5)), ((0., 0.5), (1., 0.5)), ((0., 0.5), (0., 1.)), ((1., 0.5), (1., 1.)), ((0., 1.), (1., 1.))].into_iter().enumerate() { if ON[d as usize] >> i & 1 == 1 { put(a, b); } } } x += step(c); } v
}

/// Рисует кусок листа `w` на `h` точек с серединой в `mid` (микроны), `um` микрон в точке. RGBA, цвет умножен на плотность
const MONTHS: [&str; 12] = ["января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря"];
/// Дата словами, как её пишут на карточке
pub fn in_words(t: i64) -> String { let (y, m, d) = day(t); format!("{d} {} {y}", MONTHS[(m as usize - 1).min(11)]) }
pub fn paint(b: &Board, mid: P, um: f32, w: u32, h: u32) -> Vec<u8> {
    let l = b.long(); let m = &b.mat; let px = um / l; let hole = Box2 { a: b.at.map(|v| v / l), b: [(b.at[0] + b.win.s[0]) / l, (b.at[1] + b.win.s[1]) / l] }; let all = Box2 { a: [0.; 2], b: b.s.map(|v| v / l) }; let (pw, ph) = (hole.b[0] - hole.a[0], hole.b[1] - hole.a[1]); let lies = pw >= ph; let k = 0.3 + 1.4 * m.wide;
    let grow = |v: [f32; 4]| Box2 { a: [hole.a[0] - v[0], hole.a[1] - v[1]], b: [hole.b[0] + v[2], hole.b[1] + v[3]] };
    let body = match m.kind { INSTANT => if m.form == 0 || m.card > 0 { all.grow(1.) } else { grow([0.05, 0.055, 0.05, 0.19]) }, SLIDE => { let c = hole.mid(); Box2 { a: [c[0] - 0.68, c[1] - 0.68], b: [c[0] + 0.68, c[1] + 0.68] } } DECKLE => hole.grow(0.055 * k), TICKET => { let e = 0.055; if lies { grow([e, e, e + 0.20, e]) } else { grow([e, e, e, e + 0.20]) } } GALLERY => { let v = 0.024 + 0.10 * k; hole.grow(v) } _ => all };
    let round = if matches!(m.kind, PLAIN | SLIDE) { if m.kind == SLIDE { 0.018 } else { m.round * 0.25 * pw.min(ph) } } else { 0. };
    let mut glow = vec![]; let mut lamp = all; if m.date != 0 { let h = 0.019; let end = [hole.b[0] - 0.042, hole.b[1] - 0.042]; glow = digits(&dated(m.date), end, h); lamp = Box2 { a: [end[0] - 0.18, end[1] - h - 0.02], b: [end[0] + 0.02, end[1] + 0.02] }; }
    let bench = Bench { kind: m.kind, extra: m.extra, card: m.card, tint: if m.card > 0 { let k = &crate::lab::RIMS[m.rim as usize % crate::lab::RIMS.len()].k; if m.rim > 0 { [k[0], k[1], k[2]] } else if m.card == 9 { [0.90, 0.865, 0.785] } else { [0.945, 0.94, 0.925] } } else { of(m.tint) }, hole, all, body, round, lies, px, glow, lamp };
    // надписи самой рамки, потом подписи
    let mut t: Vec<Text> = vec![]; let dark = [0.17, 0.155, 0.14];
    if m.kind == FILM { let n = 0.024; for (s, f, up) in [("URD 400", 0.04, true), ("▸ 24", 0.46, true), ("24A", 0.90, true), ("24", 0.22, false), ("URD 400", 0.60, false)] { let s = s.replace("▸ ", ""); let r = Run::of(&s, 4); if lies { let y = if up { hole.a[1] - 0.153 + 0.021 } else { hole.b[1] + 0.153 - 0.021 }; t.push(r.put([hole.a[0] + pw * f + 0.03, y], n, 0., AMBER, 0.92)); } else { let x = if up { hole.b[0] + 0.153 - 0.021 } else { hole.a[0] - 0.153 + 0.021 }; t.push(r.put([x, hole.a[1] + ph * f + 0.03], n, 90., AMBER, 0.92)); } } }
    if m.kind == SLIDE { let c = body.mid(); t.push(Run::of("ЦВЕТНОЙ ДИАПОЗИТИВ", 4).put([c[0], body.a[1] + 0.075], 0.032, 0., BRICK, 0.9)); t.push(Run::of("24", 3).put([body.a[0] + 0.075, body.a[1] + 0.075], 0.042, 0., dark, 0.8)); }
    if m.kind == TICKET { let (s, tn) = if lies { ([body.b[0] - 0.10, body.mid()[1]], -90.) } else { ([body.mid()[0], body.b[1] - 0.10], 0.) }; let o = |d: f32| if lies { [s[0] + d, s[1]] } else { [s[0], s[1] + d] }; let size = 0.058f32.min(if lies { ph } else { pw } * 0.10); t.push(Run::of("КОНТРОЛЬ", 4).put(o(-0.030), size, tn, BRICK, 0.92)); t.push(Run::of("№ 004217", 3).put(o(0.040), size * 0.72, tn, dark, 0.85)); }
    if m.extra & 4 != 0 { let r = 0.034; let low = all.b[1] - hole.b[1]; let c = [hole.b[0] - r - 0.02, if low > 0.075 { hole.b[1] + low * 0.55 } else { hole.b[1] - r - 0.02 }]; let ring = |r: f32| -> Vec<(P, P)> { (0..48).map(|i| { let f = |i: i32| { let a = i as f32 / 48. * std::f32::consts::TAU; [c[0] + r * a.cos(), c[1] + r * a.sin()] }; (f(i), f(i + 1)) }).collect() }; let back = |r: f32| ring(r).into_iter().map(|(a, b)| (b, a)); let mut lines = ring(r); lines.extend(back(r * 0.94)); lines.extend(ring(r * 0.76)); lines.extend(back(r * 0.73)); t.push(Text { lines, b: [c[0] - r, c[1] - r, c[0] + r, c[1] + r], ink: [0.45, 0.16, 0.14], a: 0.8, by: (0, 1., c) }); t.push(Run::of("URD", 4).put([c[0], c[1] - 0.004], 0.019, 0., [0.45, 0.16, 0.14], 0.8)); t.push(Run::of("400", 4).put([c[0], c[1] + 0.012], 0.012, 0., [0.45, 0.16, 0.14], 0.8)); }
    for n in m.notes.iter().flatten() { if !n.text().trim().is_empty() { let mut w = Run::hand(n.text(), n.font, n.tool).put([n.at[0] * all.b[0], n.at[1] * all.b[1]], n.size, n.turn, of(n.ink), 1.); w.by.0 = n.tool; t.push(w); } }
    let (x0, y0) = (mid[0] / l - w as f32 / 2. * px, mid[1] / l - h as f32 / 2. * px); let mut out = vec![0u8; (w * h * 4) as usize]; let many = std::thread::available_parallelism().map_or(2, |n| n.get()).min(12); let rows = (h as usize).div_ceil(many * 3).max(1); let next = std::sync::Mutex::new(out.chunks_mut(rows * w as usize * 4).enumerate());
    let plain = m.kind == 0 && bench.glow.is_empty(); let work = || loop { let Some((n, part)) = next.lock().ok().and_then(|mut i| i.next()) else { return }; let (mut line, mut mask, mut hits) = (vec![Ink([0.; 4]); w as usize], vec![0f32; w as usize], vec![]);
        for (j, row) in part.chunks_mut(w as usize * 4).enumerate() { let y = y0 + (n * rows + j) as f32 * px; let outside = y + px < 0. || y > all.b[1];
            for (i, c) in line.iter_mut().enumerate() { let x = x0 + (i as f32 + 0.5) * px; *c = if plain || outside || x < 0. || x > all.b[0] { Ink([0.; 4]) } else { bench.at([x, y + 0.5 * px]) }; }
            for t in &t { if t.row(x0, y, px, &mut mask, &mut hits) { for (i, (c, a)) in line.iter_mut().zip(&mask).enumerate() { if *a > 0. { c.lay(t.ink, a * t.a * t.lay([x0 + (i as f32 + 0.5) * px, y + 0.5 * px], px)); } } } }
            for (c, o) in line.iter().zip(row.as_chunks_mut::<4>().0) { *o = c.0.map(|v| (v * 255. + 0.5).clamp(0., 255.) as u8); } } };
    std::thread::scope(|s| { for _ in 1..many { s.spawn(work); } work(); }); out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn date_reads_day_first() { assert_eq!(dated(1_709_209_805), "29.02.2024"); assert_eq!(dated(1_798_675_200), "31.12.2026"); assert_eq!(in_words(1_709_209_805), "29 февраля 2024"); }
    #[test]
    fn day_of_the_photo() { assert_eq!(day(1_709_209_805), (2024, 2, 29)); assert_eq!(day(0), (1970, 1, 1)); assert_eq!(day(1_798_675_200), (2026, 12, 31)); }
    #[test]
    fn every_mat_holds_the_photo() {
        for film in [[36000., 24000.], [20000., 36000.], [30000., 30000.]] { for kind in 0..KINDS.len() as u8 { for form in 0..FORMS.len() as u8 {
            let b = Board::new(Mat { kind, form, ..Mat::default() }, crate::Cut::default().window(film)); assert!(b.at.iter().all(|v| *v >= -1e-3) && (0..2).all(|i| b.at[i] + b.win.s[i] <= b.s[i] + 1.), "{kind} {form}"); let f = FORMS[form as usize].1; let r = b.s[0] / b.s[1]; if f > 0. { assert!((r - f).abs() < 1e-3 || (r - 1. / f).abs() < 1e-3); }
            // середина снимка открыта, поле за ним закрыто
            let c = [b.at[0] + b.win.s[0] / 2., b.at[1] + b.win.s[1] / 2.]; assert_eq!(paint(&b, c, 1., 1, 1)[3], 0); if kind > 0 { assert_eq!(paint(&b, [b.at[0] * 0.5, c[1]], 1., 1, 1)[3], 255, "{kind}"); } } } }
    }
    #[test]
    fn captions_keep_their_letters() { let mut n = Note::new("Їжак, żółw и Ёлка", [0.5; 2], 0.05, 0, WHITE); assert_eq!(n.text(), "Їжак, żółw и Ёлка"); n.set(&"ы".repeat(200)); assert_eq!(n.text().chars().count(), 60); for f in 0..FONTS.len() as u8 { assert!(Run::of("Їєґżółć№«", f).wide > 2.); } }
}

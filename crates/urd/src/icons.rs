//! Значки. Каждый описан один раз, из сплошных частей и черт; как их рисовать, решает выбранный вид.
use crate::skin::Skin;
use eframe::egui::{self, Align2, Color32, FontId, Painter, Pos2, Shape, Stroke, vec2};
use std::sync::atomic::{AtomicU8, Ordering};

pub const STYLES: [(&str, &str); 6] = [("Линия", "тонкий контур"), ("Резец", "черта тоньше и толще, как от резца гравёра"), ("Жирная", "контур потолще"), ("Силуэт", "сплошные"), ("Две краски", "контур и заливка цветом шкурки"), ("Сдвиг", "три краски разошлись, как на знаке Urd")];
static NOW: AtomicU8 = AtomicU8::new(0);
pub fn set(i: usize) { NOW.store(i.min(STYLES.len() - 1) as u8, Ordering::Relaxed); }
pub fn now() -> usize { NOW.load(Ordering::Relaxed) as usize }

type At = (f32, f32);
const CMY: [(Color32, At); 3] = [(Color32::from_rgb(0, 174, 239), (-1.2, -0.5)), (Color32::from_rgb(236, 0, 140), (1.2, -0.4)), (Color32::from_rgb(250, 212, 0), (0., 1.2))];

/// Поле значка 24 на 24, `o` его левый верхний угол
pub struct Pen<'a> { p: &'a Painter, o: Pos2, z: f32, style: usize, ink: Color32, s: &'a Skin }
impl<'a> Pen<'a> {
    pub fn new(p: &'a Painter, s: &'a Skin, mid: Pos2, z: f32, style: usize, ink: Color32) -> Self { Self { p, o: mid - vec2(12., 12.) * z, z, style, ink, s } }
    fn dim(&self) -> bool { self.ink == self.s.line }
    fn way(&self, v: &[At], by: At) -> Vec<Pos2> { v.iter().map(|(x, y)| self.o + vec2(x + by.0, y + by.1) * self.z).collect() }
    fn trace(&self, v: &[At], by: At, shut: bool, w: f32, c: Color32) { let (v, k) = (self.way(v, by), Stroke::new(w * self.z, c)); self.p.add(if shut { Shape::closed_line(v, k) } else { Shape::line(v, k) }); }
    fn fill(&self, v: &[At], c: Color32) { self.p.add(Shape::convex_polygon(self.way(v, (0., 0.)), c, Stroke::NONE)); }
    /// Черта, которая набирает толщину и сходит на нет
    fn engrave(&self, v: &[At], shut: bool) {
        let mut v = v.to_vec(); if shut { v.push(v[0]); } let long = |a: At, b: At| (a.0 - b.0).hypot(a.1 - b.1); let all: f32 = v.windows(2).map(|q| long(q[0], q[1])).sum(); if all <= 0. { return; }
        // на изломах черта делится: каждый кусок своя лента с мягким краем
        let turn = |i: usize| { let (a, b) = (vec2(v[i].0 - v[i - 1].0, v[i].1 - v[i - 1].1), vec2(v[i + 1].0 - v[i].0, v[i + 1].1 - v[i].1)); a.normalized().dot(b.normalized()) < 0.85 }; let mut from = 0; let mut gone = 0.;
        for i in 1..v.len() { if i + 1 < v.len() && !turn(i) { continue; } let mut dots: Vec<(Pos2, f32)> = vec![];
            for (n, q) in v[from..=i].windows(2).enumerate() { let l = long(q[0], q[1]); let m = (l / 1.5).ceil().max(1.) as i32; for j in if n == 0 { 0 } else { 1 }..=m { let t = j as f32 / m as f32; let w = 0.7 + 1.5 * (std::f32::consts::PI * ((gone + l * t) / all).powf(1.35)).sin().max(0.); dots.push((self.o + vec2(q[0].0 + (q[1].0 - q[0].0) * t, q[0].1 + (q[1].1 - q[0].1) * t) * self.z, w * self.z / 2.)); } gone += l; }
            from = i; self.ribbon(&dots); }
    }
    fn ribbon(&self, dots: &[(Pos2, f32)]) {
        let n = dots.len(); if n < 2 { return; } let soft = 0.5 / self.p.pixels_per_point(); let mut m = egui::Mesh::default();
        for i in 0..n { let d = (dots[(i + 1).min(n - 1)].0 - dots[i.saturating_sub(1)].0).normalized(); let (mut o, w) = dots[i]; if i == 0 { o -= d * w; } if i == n - 1 { o += d * w; } let side = d.rot90();
            for (k, c) in [(-w - soft, Color32::TRANSPARENT), (-(w - soft).max(0.), self.ink), ((w - soft).max(0.), self.ink), (w + soft, Color32::TRANSPARENT)] { m.colored_vertex(o + side * k, c); }
            if i > 0 { let b = (i as u32 - 1) * 4; for k in 0..3 { m.add_triangle(b + k, b + k + 1, b + k + 4); m.add_triangle(b + k + 1, b + k + 4, b + k + 5); } } }
        self.p.add(Shape::mesh(m));
    }
    fn draw(&self, v: &[At], shut: bool) {
        match self.style {
            1 => self.engrave(v, shut), 2 => self.trace(v, (0., 0.), shut, 2.4, self.ink), 3 => self.trace(v, (0., 0.), shut, 2., self.ink),
            5 => { for (c, by) in CMY { self.trace(v, by, shut, 1.7, c.gamma_multiply(if self.dim() { 0.3 } else { 0.85 })); } self.trace(v, (0., 0.), shut, 1.1, self.ink); }
            _ => self.trace(v, (0., 0.), shut, 1.4, self.ink),
        }
    }
    /// Сплошная часть: `line` её обвод, `parts` выпуклые куски, из которых она сложена
    fn body_of(&self, line: &[At], parts: &[&[At]]) {
        match self.style {
            3 => { self.trace(line, (0., 0.), true, 4., self.s.field); for v in parts { self.fill(v, self.ink); } self.trace(line, (0., 0.), true, 0.9, self.ink); }
            4 => { let c = if self.dim() { self.ink.gamma_multiply(0.4) } else { self.s.mark.gamma_multiply(0.55) }; for v in parts { self.fill(v, c); } self.draw(line, true); }
            _ => self.draw(line, true),
        }
    }
    fn body(&self, v: &[At]) { self.body_of(v, &[v]); }
    fn rect(&self, a: f32, b: f32, c: f32, d: f32) { self.body(&box_(a, b, c, d)); }
    fn ring(&self, x: f32, y: f32, r: f32) { self.body(&round(x, y, r)); }
    fn line(&self, v: &[At]) { self.draw(v, false); }
    /// Черта поверх сплошной части: в силуэте она прорезана
    fn mark(&self, v: &[At]) { if self.style == 3 { self.trace(v, (0., 0.), false, 1.7, self.s.field); } else { self.draw(v, false); } }
    fn hole(&self, v: &[At]) { if self.style == 3 { self.fill(v, self.s.field); } else if self.style == 4 { self.fill(v, self.s.field); self.draw(v, true); } else { self.draw(v, true); } }
    fn shade(&self, v: &[At]) { if self.style != 3 { self.fill(v, self.ink.gamma_multiply(0.38)); } }
}
fn box_(a: f32, b: f32, c: f32, d: f32) -> [At; 4] { [(a, b), (c, b), (c, d), (a, d)] }
fn arc(x: f32, y: f32, r: f32, a: f32, b: f32) -> Vec<At> { (0..=16).map(|i| { let t = (a + (b - a) * i as f32 / 16.).to_radians(); (x + r * t.cos(), y + r * t.sin()) }).collect() }
fn round(x: f32, y: f32, r: f32) -> Vec<At> { (0..26).map(|i| { let t = (i as f32 * 360. / 26. - 120.).to_radians(); (x + r * t.cos(), y + r * t.sin()) }).collect() }

/// Шаг слева
#[derive(Clone, Copy)]
pub enum Icon { Scene, Look, Sieve, Grain, Bath, Print, Mount, Sets, Out }
impl Icon {
    pub fn draw(self, k: &Pen) {
        match self {
            Icon::Scene => { k.rect(2., 3.5, 22., 20.5); k.mark(&[(2.6, 16.5), (8., 11.), (12.5, 15.), (15.5, 12.5), (21.4, 17.4)]); k.hole(&round(16.8, 8.2, 1.6)); }
            Icon::Look => { let mut v = vec![(12., 2.)]; v.extend(arc(12., 14.6, 6.9, -32., 212.)); k.body(&v); k.mark(&arc(12., 14.6, 3.7, 70., 165.)); }
            Icon::Sieve => { k.ring(9., 9.5, 6.6); k.ring(15., 14.5, 6.6); }
            Icon::Bath => { k.body_of(&[(9.5, 3.), (14.5, 3.), (14.5, 9.), (20., 20.5), (4., 20.5), (9.5, 9.)], &[&box_(9.5, 3., 14.5, 9.), &[(9.5, 9.), (14.5, 9.), (20., 20.5), (4., 20.5)]]); k.line(&[(7., 3.), (17., 3.)]); k.mark(&[(7.2, 14.5), (16.8, 14.5)]); }
            Icon::Mount => { k.rect(2., 3., 22., 20.5); k.hole(&box_(7., 7.5, 17., 16.)); for v in [[(2., 3.), (7., 7.5)], [(22., 3.), (17., 7.5)], [(2., 20.5), (7., 16.)], [(22., 20.5), (17., 16.)]] { k.mark(&v); } }
            Icon::Sets => { k.rect(2., 10., 14.5, 21.); k.line(&[(6., 6.6), (18., 6.6), (18., 17.)]); k.line(&[(9.8, 3.2), (21.6, 3.2), (21.6, 13.)]); }
            Icon::Out => { k.line(&[(12., 14.5), (12., 2.8)]); k.line(&[(7.5, 7.2), (12., 2.6), (16.5, 7.2)]); k.line(&[(4., 12.), (4., 20.5), (20., 20.5), (20., 12.)]); }
            Icon::Print => { k.body(&[(5., 2.5), (15., 2.5), (19.5, 7.), (19.5, 21.), (5., 21.)]); k.mark(&[(15., 2.8), (15., 7.), (19.2, 7.)]); k.mark(&[(8., 17.), (11., 12.5), (13.5, 15.), (16.5, 11.5)]); }
            Icon::Grain => for (x, y, r) in [(7.6, 7.2, 4.9), (17., 11.6, 4.5), (8.6, 17.6, 4.)] { k.body(&(0..6).map(|i| { let a = (i as f32 * 60. + 30.).to_radians(); (x + r * a.cos(), y + r * a.sin()) }).collect::<Vec<_>>()); },
        }
    }
}

/// Инструмент верхнего ряда
#[derive(Clone, Copy, PartialEq)]
pub enum Tool { Shots, Leaf, Crop, Pick, Split, Fit, One, Story, Back, Forth, Open, Save, Done, TurnBack, TurnOn, Mirror, MirrorDown, Gear, Close }
impl Tool {
    pub fn draw(self, k: &Pen) {
        match self {
            Tool::Shots => for (x, y) in [(3., 4.), (13.5, 4.), (3., 13.5), (13.5, 13.5)] { k.rect(x, y, x + 7.5, y + 6.5); },
            Tool::Leaf => { k.rect(7., 4., 17., 20.); k.line(&[(4.5, 6.5), (1.5, 5.), (1.5, 19.), (4.5, 17.5)]); k.line(&[(19.5, 6.5), (22.5, 5.), (22.5, 19.), (19.5, 17.5)]); }
            Tool::Crop => { k.line(&[(6., 1.5), (6., 18.), (22.5, 18.)]); k.line(&[(1.5, 6.), (18., 6.), (18., 22.5)]); }
            Tool::Pick => { k.body(&[(3., 21.), (4., 16.5), (12.5, 8.), (16., 11.5), (7.5, 20.)]); k.line(&[(11., 6.5), (17.5, 13.)]); k.line(&[(13.5, 8.), (17.2, 3.7), (18.9, 3.), (20.4, 3.6), (21., 5.1), (20.3, 6.8), (16., 10.5)]); }
            Tool::Split => { k.shade(&box_(3., 5., 12., 19.)); k.rect(3., 5., 12., 19.); k.line(&[(12., 5.), (21., 5.), (21., 19.), (12., 19.)]); k.line(&[(12., 1.5), (12., 22.5)]); }
            Tool::Fit => for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] { k.line(&[(12. + 4. * x, 12. + 8. * y), (12. + 9. * x, 12. + 8. * y), (12. + 9. * x, 12. + 3.5 * y)]); },
            Tool::One => { k.p.text(k.o + vec2(12., 12.) * k.z, Align2::CENTER_CENTER, "1:1", FontId::proportional(15.5 * k.z), k.ink); }
            Tool::Story => { k.line(&arc(12.5, 12., 8.5, -160., 150.)); k.line(&[(1.8, 5.2), (4.5, 9.2), (8.9, 7.4)]); k.line(&[(12.5, 7.), (12.5, 12.4), (16., 14.6)]); }
            Tool::Back | Tool::Forth => { let f = |x: f32| if self == Tool::Back { x } else { 24. - x }; let mut v = vec![(4., 9.5)]; v.extend(arc(14.5, 14.5, 5., -90., 90.)); v.push((8.5, 19.5)); let v: Vec<_> = v.into_iter().map(|(x, y)| (f(x), y)).collect(); k.line(&v); k.line(&[(f(8.5), 5.), (f(4.), 9.5), (f(8.5), 14.)]); }
            Tool::Open => k.body_of(&[(2., 19.5), (2., 5.), (9., 5.), (11.5, 8.), (22., 8.), (22., 19.5)], &[&[(2., 5.), (9., 5.), (11.5, 8.), (2., 8.)], &box_(2., 8., 22., 19.5)]),
            Tool::Save => { k.line(&[(12., 2.5), (12., 15.)]); k.line(&[(6.8, 10.), (12., 15.2), (17.2, 10.)]); k.line(&[(3., 15.5), (3., 21.), (21., 21.), (21., 15.5)]); }
            Tool::TurnBack | Tool::TurnOn => { let f = |x: f32| if self == Tool::TurnBack { x } else { 24. - x }; let v: Vec<_> = arc(13., 13., 8., -165., 100.).into_iter().map(|(x, y)| (f(x), y)).collect(); k.line(&v); k.line(&[(f(3.4), 4.8), (f(5.2), 10.6), (f(11.), 8.9)]); }
            Tool::Mirror | Tool::MirrorDown => { let g = |v: &[At]| v.iter().map(|(x, y)| if self == Tool::Mirror { (*x, *y) } else { (*y, *x) }).collect::<Vec<_>>(); k.body(&g(&[(9., 4.), (9., 20.), (1.5, 20.)])); k.body(&g(&[(15., 4.), (15., 20.), (22.5, 20.)])); for i in 0..4 { let y = 2. + i as f32 * 5.6; k.line(&g(&[(12., y), (12., y + 3.2)])); } }
            Tool::Done => k.line(&[(3.5, 12.5), (9.5, 18.5), (20.5, 6.)]),
            Tool::Gear => { for i in 0..8 { let a = (i as f32 * 45. + 22.5).to_radians(); k.line(&[(12. + 6.6 * a.cos(), 12. + 6.6 * a.sin()), (12. + 9.8 * a.cos(), 12. + 9.8 * a.sin())]); } k.ring(12., 12., 6.6); k.hole(&round(12., 12., 2.5)); }
            Tool::Close => { k.line(&[(5.5, 5.5), (18.5, 18.5)]); k.line(&[(18.5, 5.5), (5.5, 18.5)]); }
        }
    }
}

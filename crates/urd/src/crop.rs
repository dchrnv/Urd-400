//! Выбор кадра: рамка поверх целого снимка, ручки горизонта и пропорций.
use crate::skin::Skin;
use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};
use urd_core::{Cut, Recipe};

pub const RATIOS: [(&str, f32); 7] = [("Свободно", 0.), ("Как снято", -1.), ("1:1", 1.), ("5:4", 1.25), ("4:3", 4. / 3.), ("3:2", 1.5), ("16:9", 16. / 9.)];

/// `was`: каким рецепт был до кадрирования; `want`: размер, к которому рамка вернётся, когда горизонт это позволит
pub struct Crop { pub was: Recipe, want: [f32; 2], pub ratio: usize, grab: Option<[f32; 2]>, pub film: [f32; 2] }

impl Crop {
    pub fn new(r: &Recipe, film: [f32; 2]) -> Self { Self { was: *r, want: r.cut.s, ratio: 0, grab: None, film } }
    fn wide(&self, c: &Cut) -> f32 { let o = c.laid(self.film); o[0] / o[1] }
    /// Пропорции рамки; лежачая она или стоячая, решает нынешняя рамка
    fn shape(&self, c: &Cut) -> Option<f32> { let a = self.wide(c); match RATIOS[self.ratio].1 { 0. => None, v if v < 0. => Some(a), v => { let now = a * c.s[0] / c.s[1]; Some(if now < 1. { 1. / v } else { v }) } } }
    pub fn lean(&mut self, c: &mut Cut) { c.s = self.want; c.tidy(self.film); }
    pub fn set_ratio(&mut self, i: usize, c: &mut Cut) { self.ratio = i; if let Some(v) = self.shape(c) { self.spread(c, v); } }
    /// Лежачая рамка становится стоячей и наоборот
    pub fn swap(&mut self, c: &mut Cut) { let v = self.wide(c) * c.s[0] / c.s[1]; self.spread(c, 1. / v); }
    fn spread(&mut self, c: &mut Cut, v: f32) { let a = self.wide(c); c.s = if a / v > 1. { [v / a, 1.] } else { [1., a / v] }; let k = c.slack(self.film); if k < 0.35 { c.c = [0.5; 2]; } c.tidy(self.film); self.want = c.s; }
    pub fn all(&mut self, c: &mut Cut) { c.c = [0.5; 2]; c.s = [1.; 2]; self.ratio = 0; self.want = c.s; c.tidy(self.film); }
    pub fn turned(&mut self, c: &Cut) { self.want = c.s; }

    /// `o`: середина рамки на экране, `um`: микрон в точке экрана
    pub fn drag(&mut self, resp: &egui::Response, ui: &egui::Ui, c: &mut Cut, r: Rect, um: f32) {
        let near = |p: Pos2| { let e = 16.; if !r.expand(e).contains(p) { return None; } let side = |v: f32, a: f32, b: f32| if (v - a).abs() < e { -1. } else if (v - b).abs() < e { 1. } else { 0. }; Some([side(p.x, r.left(), r.right()), side(p.y, r.top(), r.bottom())]) };
        let over = self.grab.or_else(|| resp.hover_pos().and_then(near)); if let Some(g) = over { use egui::CursorIcon as I; ui.set_cursor_icon(match (g[0] as i32, g[1] as i32) { (0, 0) => I::Grab, (0, _) => I::ResizeVertical, (_, 0) => I::ResizeHorizontal, (a, b) if a == b => I::ResizeNwSe, _ => I::ResizeNeSw }); }
        if resp.drag_started() { self.grab = ui.input(|i| i.pointer.press_origin()).and_then(near); } if resp.drag_stopped() { self.grab = None; }
        let Some(g) = self.grab else { return }; let d = resp.drag_delta() * um; if d == Vec2::ZERO { return; } let was = *c; let o = c.laid(self.film); let mut to = was;
        if g == [0., 0.] { to.shift([d.x, d.y], self.film); } else {
            let mut s = [was.s[0] * o[0] + d.x * g[0], was.s[1] * o[1] + d.y * g[1]];
            if let Some(v) = self.shape(&was) { if g[0] == 0. || (g[1] != 0. && (s[1] * v - was.s[0] * o[0]).abs() > (s[0] - was.s[0] * o[0]).abs()) { s[0] = s[1] * v; } else { s[1] = s[0] / v; } }
            let least = o[0].min(o[1]) * 0.05; if s[0] < least || s[1] < least { return; } let grow = [s[0] - was.s[0] * o[0], s[1] - was.s[1] * o[1]]; to.s = [s[0] / o[0], s[1] / o[1]]; to.shift([grow[0] * g[0] / 2., grow[1] * g[1] / 2.], self.film);
        }
        // упёрлись в край: идём столько, сколько помещается
        if !to.fits(self.film) { let step = |k: f32| Cut { c: [was.c[0] + (to.c[0] - was.c[0]) * k, was.c[1] + (to.c[1] - was.c[1]) * k], s: [was.s[0] + (to.s[0] - was.s[0]) * k, was.s[1] + (to.s[1] - was.s[1]) * k], ..was }; let (mut a, mut b) = (0., 1.); for _ in 0..12 { let m = (a + b) / 2.; if step(m).fits(self.film) { a = m; } else { b = m; } } to = step(a);
            // вдоль края двигаться можно и дальше
            if g == [0., 0.] && a < 0.98 { for one in [[d.x * (1. - a), 0.], [0., d.y * (1. - a)]] { let mut t = to; t.shift(one, self.film); if t.fits(self.film) { to = t; } } } }
        *c = to; self.want = to.s;
    }
}

pub fn draw(p: &egui::Painter, k: &Skin, all: Rect, r: Rect) {
    let dim = k.field.gamma_multiply(0.72); for d in [Rect::from_min_max(all.min, pos2(all.right(), r.top())), Rect::from_min_max(pos2(all.left(), r.bottom()), all.max), Rect::from_min_max(pos2(all.left(), r.top()), r.left_bottom()), Rect::from_min_max(r.right_top(), pos2(all.right(), r.bottom()))] { p.rect_filled(d, 0., dim); }
    let thin = Stroke::new(1., Color32::from_white_alpha(80)); for i in 1..3 { let t = i as f32 / 3.; p.vline(egui::lerp(r.x_range(), t), r.y_range(), thin); p.hline(r.x_range(), egui::lerp(r.y_range(), t), thin); }
    p.rect_stroke(r, 0., Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Outside); let n = 20f32.min(r.width() / 3.).min(r.height() / 3.); let bold = Stroke::new(4., Color32::WHITE);
    for (c, x, y) in [(r.left_top(), 1., 1.), (r.right_top(), -1., 1.), (r.right_bottom(), -1., -1.), (r.left_bottom(), 1., -1.)] { let c = c - vec2(x, y) * 2.; p.add(Shape::line(vec![c + vec2(x * n, 0.), c, c + vec2(0., y * n)], bold)); }
}

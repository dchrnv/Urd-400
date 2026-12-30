//! Карусель: выбранное стоит прямо, соседи уходят вбок и вглубь.
use crate::skin::Skin;
use eframe::egui::{self, Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, TextureId, Vec2, epaint::Vertex, pos2, vec2};

/// с какого расстояния смотрим, точек экрана
const EYE: f32 = 1500.;
const BACK: f32 = 170.;
const TURN: f32 = 44.;
const STRIPS: usize = 40;

pub struct Reel { pub at: usize, pub pos: f32, open: f32, wheel: (f32, f64) }

impl Reel {
    pub fn new(at: usize) -> Self { Self { at, pos: at as f32, open: 0., wheel: (0., -1.) } }
    pub fn jump(&mut self, at: usize) { *self = Self { wheel: self.wheel, ..Self::new(at) }; }
    pub fn shift(&mut self, d: i32, n: usize) { self.at = (self.at as i32 + d).clamp(0, n.max(1) as i32 - 1) as usize; }
    /// Ведут рукой
    pub fn pull(&mut self, d: f32, n: usize) { self.pos = (self.pos + d).clamp(-0.3, n as f32 - 0.7); self.at = (self.pos.round().max(0.) as usize).min(n.max(1) - 1); }
    /// Колесо: один щелчок, один снимок. `d` в щелчках, у плавных колёс дробное; первое же движение после паузы листает сразу.
    /// Система порой присылает один щелчок дважды: второй сразу следом не считается
    pub fn roll(&mut self, d: f32, now: f64, n: usize) { let (sum, last) = self.wheel; if d == 0. || (d.abs() >= 1. && now - last < 0.025) { return; } let sum = if now - last > 0.25 || sum * d < 0. { 0.9 * d.signum() } else { sum } + d; let go = (sum + 0.001 * d.signum()).trunc(); self.wheel = (sum - go, now); self.shift(-go as i32, n); }
    /// Доезжает до места. Возвращает, движется ли ещё
    pub fn glide(&mut self, dt: f32, held: bool) -> bool {
        let k = 1. - (-dt.min(0.05) * 10.).exp(); let goal = self.at as f32;
        if !held { self.pos += (goal - self.pos) * k; if (goal - self.pos).abs() < 0.002 { self.pos = goal; } }
        self.open += (1. - self.open) * k; if self.open > 0.998 { self.open = 1.; }
        self.open < 1. || (!held && self.pos != goal)
    }
}

/// Где стоит карточка: столбцы слева направо, у каждого x, верх и низ
pub struct Pose { cols: Vec<(f32, f32, f32)>, far: f32 }

impl Pose {
    /// `mid` половина ширины той, что посередине, `gap` шаг между соседями
    pub fn new(reel: &Reel, i: usize, o: Pos2, size: Vec2, mid: f32, gap: f32) -> Self {
        let d = i as f32 - reel.pos; let (far, s) = (d.abs(), d.signum()); let near = far.min(1.); let (sin, cos) = (TURN * near).to_radians().sin_cos(); let off = s * (mid * near + gap * far) * (0.35 + 0.65 * reel.open);
        let cols = (0..=STRIPS).map(|c| { let u = (c as f32 / STRIPS as f32 - 0.5) * size.x; let k = EYE / (EYE + BACK * far - s * u * sin); let h = size.y / 2. * k; (o.x + (off + u * cos) * k, o.y - h, o.y + h) }).collect();
        Self { cols, far }
    }
    pub fn holds(&self, p: Pos2) -> bool { let (a, b) = (self.cols[0], self.cols[STRIPS]); self.seen() && p.x >= a.0 && p.x <= b.0 && { let t = (p.x - a.0) / (b.0 - a.0).max(1.); p.y >= egui::lerp(a.1..=b.1, t) && p.y <= egui::lerp(a.2..=b.2, t) } }
    pub fn seen(&self) -> bool { self.far < 4. }

    pub fn draw(&self, p: &Painter, k: &Skin, tex: Option<TextureId>) {
        if !self.seen() { return; } let a = (4. - self.far).clamp(0., 1.); let light = if self.far <= 1. { 1. - 0.46 * self.far } else { (0.68 - 0.14 * self.far).max(0.3) };
        let edge = [self.cols[0], self.cols[STRIPS]]; let round = vec![pos2(edge[0].0, edge[0].1), pos2(edge[1].0, edge[1].1), pos2(edge[1].0, edge[1].2), pos2(edge[0].0, edge[0].2)];
        let Some(tex) = tex else { p.add(Shape::convex_polygon(round, k.field, Stroke::new(1., k.line.gamma_multiply(a)))); return };
        if self.far == 0. { p.image(tex, Rect::from_two_pos(round[0], round[2]), Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)), Color32::WHITE); return; }
        // верхний и нижний край сходят на нет за один пиксель, иначе на наклоне видна лесенка
        let ink = { let v = (light * a * 255.) as u8; Color32::from_rgba_premultiplied(v, v, v, (a * 255.) as u8) }; let px = 1. / p.pixels_per_point(); let mut m = Mesh::with_texture(tex);
        for (c, (x, t, b)) in self.cols.iter().enumerate() { let u = c as f32 / STRIPS as f32; for (y, v, c) in [(t - px / 2., 0., Color32::TRANSPARENT), (t + px / 2., 0., ink), (b - px / 2., 1., ink), (b + px / 2., 1., Color32::TRANSPARENT)] { m.vertices.push(Vertex { pos: pos2(*x, y), uv: pos2(u, v), color: c }); } }
        for c in 0..STRIPS as u32 { for r in 0..3 { let i = c * 4 + r; m.add_triangle(i, i + 4, i + 1); m.add_triangle(i + 1, i + 4, i + 5); } }
        p.add(Shape::mesh(m));
    }
}

/// Края, за которыми карточки растворяются
pub fn fade(p: &Painter, r: Rect, c: Color32, wide: f32) {
    for (x, d) in [(r.left(), wide), (r.right(), -wide)] { let mut m = Mesh::default(); for (x, c) in [(x, c), (x + d, Color32::TRANSPARENT)] { for y in [r.top(), r.bottom()] { m.colored_vertex(pos2(x, y), c); } } m.add_triangle(0, 1, 2); m.add_triangle(1, 2, 3); p.add(Shape::mesh(m)); }
}

/// Размер карточки: весь снимок внутри отведённого места
pub fn fit(shape: Vec2, room: Vec2) -> Vec2 { shape * (room.x / shape.x).min(room.y / shape.y) }
pub const BLANK: Vec2 = vec2(4., 3.);

#[cfg(test)]
mod tests {
    use super::*;
    fn spun(parts: &[(f32, f64)]) -> usize { let mut r = Reel::new(0); for (d, t) in parts { r.roll(*d, *t, 99); } r.at }
    #[test]
    fn one_click_one_photo() {
        assert_eq!(spun(&[(-1., 1.)]), 1); assert_eq!(spun(&(0..5).map(|i| (-1., 1. + i as f64 * 0.05)).collect::<Vec<_>>()), 5); assert_eq!(spun(&(0..5).map(|i| (-1., 1. + i as f64)).collect::<Vec<_>>()), 5);
        // плавное колесо: щелчок приходит восемью частями
        assert_eq!(spun(&(0..8).map(|i| (-0.125, 1. + i as f64 * 0.01)).collect::<Vec<_>>()), 1); assert_eq!(spun(&(0..24).map(|i| (-0.125, 1. + i as f64 * 0.01)).collect::<Vec<_>>()), 3);
        assert_eq!(spun(&[(-1., 1.), (-1., 1.05), (1., 1.1)]), 1); assert_eq!(spun(&[(-1., 1.), (-1., 1.), (-1., 1.06), (-1., 1.07)]), 2);
    }
}

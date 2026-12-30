//! Детали окна: слова, линии и след резца. Ни плашек, ни рамок вокруг них.
use crate::skin::Skin;
use eframe::egui::{self, Align2, Color32, Id, Painter, Pos2, Rect, Response, Role, Sense, Shape, Stroke, TextureId, Ui, pos2, vec2};

/// Плитка со снимком
pub const TILE: egui::Vec2 = vec2(108., 80.);

/// След резца: сужается к обоим концам. При отрицательной ширине идёт влево
pub fn cut(p: &Painter, x: f32, y: f32, w: f32, h: f32, c: Color32) {
    let at = |i: i32, k: f32| { let t = i as f32 / 28.; let u = 1. - t; pos2(x + w * (3. * u * u * t * 0.12 + 3. * u * t * t * 0.4 + t * t * t), y + k * h * (3. * u * u * t * 0.6 + 3. * u * t * t * 0.7)) };
    let mut v: Vec<Pos2> = (0..=28).map(|i| at(i, -1.)).chain((1..28).rev().map(|i| at(i, 1.))).collect(); if w < 0. { v.reverse(); }
    p.add(Shape::convex_polygon(v, c, Stroke::NONE));
}

fn hand(ui: &Ui, r: &Response) { if r.hovered() { ui.set_cursor_icon(egui::CursorIcon::PointingHand); } }
fn focus(ui: &Ui, s: &Skin, r: &Response) { if r.has_focus() { ui.painter().rect_stroke(r.rect.expand(3.), 0., Stroke::new(1., s.accent), egui::StrokeKind::Outside); } }

/// Слово, на которое можно нажать. Возвращает и место справа от себя
pub fn word(ui: &Ui, s: &Skin, at: Pos2, text: &str, live: bool) -> (Response, f32) {
    let g = ui.painter().layout_no_wrap(text.into(), s.body(), Color32::PLACEHOLDER); let r = Rect::from_min_size(at, g.size()); let resp = ui.interact(r.expand2(vec2(4., 8.)), Id::unique(("word", text)), if live { Sense::click() } else { Sense::hover() });
    let over = live && resp.hovered(); if over { hand(ui, &resp); ui.painter().hline(r.x_range(), r.bottom() + 3., Stroke::new(1., s.text)); }
    ui.painter().galley(at, g, if !live { s.line } else if over { s.text } else { s.soft }); focus(ui, s, &resp);
    resp.widget_info(|| egui::WidgetInfo::labeled(Role::Button, live, text)); (resp, r.right())
}

#[derive(Clone, Copy)]
pub enum Icon { Scene, Lens, Grain, Print }
impl Icon {
    fn draw(self, p: &Painter, o: Pos2, c: Color32) {
        let k = Stroke::new(1.4, c); let at = |x: f32, y: f32| o + vec2(x, y); let line = |v: Vec<Pos2>| { p.add(Shape::line(v, k)); };
        match self {
            Icon::Scene => { p.rect_stroke(Rect::from_min_max(at(2., 3.), at(22., 20.)), 0., k, egui::StrokeKind::Middle); line(vec![at(2., 16.), at(8., 10.5), at(12.5, 14.5), at(15.5, 12.), at(22., 17.)]); p.circle_stroke(at(17., 7.8), 1.5, k); }
            Icon::Lens => { p.circle_stroke(at(12., 11.5), 9.2, k); for i in 0..6 { let f = |a: f32, r: f32| { let a = a.to_radians(); at(12. + r * a.cos(), 11.5 + r * a.sin()) }; let a = i as f32 * 60.; line(vec![f(a, 9.2), f(a + 100., 4.6)]); } }
            Icon::Print => { line(vec![at(5., 2.5), at(15., 2.5), at(19.5, 7.), at(19.5, 21.), at(5., 21.), at(5., 2.5)]); line(vec![at(15., 2.5), at(15., 7.), at(19.5, 7.)]); line(vec![at(8., 17.), at(11., 12.5), at(13.5, 15.), at(16.5, 11.5)]); }
            Icon::Grain => for (x, y, r) in [(7.8, 7.2, 4.9), (17., 11.6, 4.5), (8.6, 17.2, 4.)] { p.add(Shape::closed_line((0..6).map(|i| { let a = (i as f32 * 60. + 30.).to_radians(); at(x + r * a.cos(), y + r * a.sin()) }).collect(), k)); },
        }
    }
}

pub fn step(ui: &Ui, s: &Skin, at: Pos2, icon: Icon, text: &str, on: bool) -> Response {
    let r = Rect::from_min_size(at, vec2(140., 48.)); let resp = ui.interact(r, Id::unique(("step", text)), Sense::click()); hand(ui, &resp); let p = ui.painter(); let ink = if on || resp.hovered() { s.text } else { s.soft };
    icon.draw(p, pos2(r.left(), r.center().y - 12.), ink); let t = p.text(pos2(r.left() + 36., r.center().y), Align2::LEFT_CENTER, text, s.body(), ink); if on { cut(p, t.left() - 2., t.bottom() + 4., t.width() + 16., 2.4, s.accent); }
    focus(ui, s, &resp); resp.widget_info(|| egui::WidgetInfo::selected(Role::RadioButton, true, on, text)); resp
}

/// Подпись, значение и линия с риской. Двойной щелчок возвращает `home`
pub fn slider(ui: &Ui, s: &Skin, at: Pos2, wide: f32, name: &str, value: &mut f32, lo: f32, hi: f32, home: f32, show: impl Fn(f32) -> String) -> Response {
    let rect = Rect::from_min_size(at, vec2(wide, 54.)); let mut resp = ui.interact(rect, Id::unique(("slider", name)), Sense::click_and_drag()); hand(ui, &resp); let (x0, x1, y) = (rect.left() + 2., rect.right() - 2., rect.top() + 40.);
    if resp.double_clicked() { *value = home; resp.mark_changed(); }
    else if (resp.dragged() || resp.clicked()) && let Some(p) = resp.interact_pointer_pos() { *value = egui::remap_clamp(p.x, x0..=x1, lo..=hi); if (*value - home).abs() < (hi - lo) * 0.012 { *value = home; } resp.mark_changed(); }
    if resp.has_focus() { let d = ui.input(|i| i.key_pressed(egui::Key::ArrowRight) as i32 - i.key_pressed(egui::Key::ArrowLeft) as i32); if d != 0 { *value = (*value + d as f32 * (hi - lo) / 60.).clamp(lo, hi); resp.mark_changed(); } }
    let p = ui.painter(); let x = egui::remap_clamp(*value, lo..=hi, x0..=x1); let h = egui::remap_clamp(home, lo..=hi, x0..=x1);
    p.text(rect.left_top(), Align2::LEFT_TOP, name, s.body(), s.soft); p.text(rect.right_top(), Align2::RIGHT_TOP, show(*value), s.body(), s.text);
    for (a, b) in [(x0, x - 6.), (x + 6., x1)] { if b > a { p.hline(a..=b, y, Stroke::new(1., s.mute)); } }
    if (x - h).abs() > 12. { cut(p, h, y, x - h - 6. * (x - h).signum(), 2.6, s.accent); }
    p.rect_filled(Rect::from_center_size(pos2(x, y), vec2(4., if resp.hovered() || resp.dragged() { 25. } else { 22. })), 0., s.text);
    focus(ui, s, &resp); resp.widget_info(|| egui::WidgetInfo::slider(true, *value as f64, name)); resp
}

/// Плитка: снимок и подпись. Пока снимка нет, на его месте тонкая рамка
pub fn tile(ui: &mut Ui, s: &Skin, name: &str, tex: Option<TextureId>, on: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(TILE + vec2(8., 40.), Sense::click()); hand(ui, &resp); let p = ui.painter(); let r = Rect::from_min_size(rect.min + vec2(4., 4.), TILE); let ink = if on || resp.hovered() { s.text } else { s.soft };
    match tex { Some(t) => { p.image(t, r, Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)), Color32::WHITE); } None => { p.rect_stroke(r, 0., Stroke::new(1., s.line), egui::StrokeKind::Inside); } }
    if on { p.rect_stroke(r.expand(3.), 0., Stroke::new(1., s.accent), egui::StrokeKind::Inside); }
    let mut job = egui::text::LayoutJob::simple_singleline(name.into(), s.small(), ink); job.wrap = egui::text::TextWrapping::truncate_at_width(TILE.x); let g = p.layout_job(job); let at = pos2(r.center().x - g.size().x / 2., r.bottom() + 6.); let w = g.size(); p.galley(at, g, ink);
    if on { cut(p, at.x - 2., at.y + w.y + 2.5, w.x + 12., 2.2, s.accent); }
    focus(ui, s, &resp); resp.widget_info(|| egui::WidgetInfo::selected(Role::RadioButton, true, on, name)); resp
}

/// Знак шкурки: два её цвета
pub fn swatch(ui: &Ui, s: &Skin, right: Pos2) -> Response {
    let r = Rect::from_min_size(right - vec2(18., 0.), vec2(18., 18.)); let resp = ui.interact(r.expand(8.), Id::unique("swatch"), Sense::click()); hand(ui, &resp); let p = ui.painter();
    p.rect_filled(Rect::from_min_max(r.min, r.center_bottom()), 0., s.accent); p.rect_filled(Rect::from_min_max(r.center_top(), r.max), 0., s.mute); if resp.hovered() { p.rect_stroke(r.expand(4.), 0., Stroke::new(1., s.text), egui::StrokeKind::Inside); }
    focus(ui, s, &resp); resp.widget_info(|| egui::WidgetInfo::labeled(Role::Button, true, "Шкурка и клавиши")); resp
}

/// Шкурка в окошке выбора
pub fn sample(ui: &mut Ui, now: &Skin, s: &Skin, on: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(236., 84.), Sense::click()); hand(ui, &resp); let p = ui.painter(); let r = Rect::from_min_size(rect.min, vec2(236., 46.));
    p.rect_filled(r, 0., s.field); p.hline(r.left() + 14.0..=r.right() - 60., r.center().y, Stroke::new(1., s.mute)); cut(p, r.left() + 14., r.center().y, 90., 2.6, s.accent); p.text(pos2(r.right() - 14., r.center().y), Align2::RIGHT_CENTER, "Aa", s.body(), s.text); p.rect_stroke(r, 0., Stroke::new(1., now.line), egui::StrokeKind::Inside);
    let t = p.text(pos2(r.left(), r.bottom() + 6.), Align2::LEFT_TOP, s.name, now.body(), if on || resp.hovered() { now.text } else { now.soft }); if on { cut(p, t.left() - 2., t.bottom() + 2., t.width() + 14., 2.4, now.accent); }
    focus(ui, now, &resp); resp.widget_info(|| egui::WidgetInfo::selected(Role::RadioButton, true, on, s.name)); resp
}

/// Метка резкости: четыре уголка вокруг точки
pub fn aim(p: &Painter, at: Pos2, a: f32) {
    let (r, n) = (17., 6.); for (c, w) in [(Color32::from_black_alpha((a * 150.) as u8), 3.5), (Color32::from_white_alpha((a * 255.) as u8), 1.5)] { for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] { let o = at + vec2(x * r, y * r); p.add(Shape::line(vec![o - vec2(x * n, 0.), o, o - vec2(0., y * n)], Stroke::new(w, c))); } }
}

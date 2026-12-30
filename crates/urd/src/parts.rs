//! Свои детали окна. У каждой два вида: обычный, с прямыми углами, и гравюрный для «Туши» и «Вороной стали».
use crate::skin::Skin;
use eframe::egui::{self, Align2, Color32, FontId, Mesh, Painter, Pos2, Rect, Response, Role, Sense, Shape, Stroke, Ui, pos2, vec2};

const SIZE: f32 = 16.5;

/// След резца: сужается к обоим концам, толще у начала. Ширина может быть отрицательной: тогда он идёт влево
pub fn cut(p: &Painter, x: f32, y: f32, w: f32, h: f32, c: Color32) {
    let at = |i: i32, k: f32| { let t = i as f32 / 28.; let u = 1. - t; pos2(x + w * (3. * u * u * t * 0.12 + 3. * u * t * t * 0.4 + t * t * t), y + k * h * (3. * u * u * t * 0.6 + 3. * u * t * t * 0.7)) };
    let mut v: Vec<Pos2> = (0..=28).map(|i| at(i, -1.)).chain((1..28).rev().map(|i| at(i, 1.))).collect(); if w < 0. { v.reverse(); }
    p.add(Shape::convex_polygon(v, c, Stroke::NONE));
}

/// Пятно разбавленной туши
fn blot(p: &Painter, at: Pos2, rx: f32, ry: f32, c: Color32) {
    let mut m = Mesh::default(); m.colored_vertex(at, c);
    for i in 0..=48 { let a = i as f32 / 48. * std::f32::consts::TAU; m.colored_vertex(at + vec2(a.cos() * rx, a.sin() * ry), Color32::TRANSPARENT); if i > 0 { m.add_triangle(0, i, i + 1); } }
    p.add(Shape::mesh(m));
}

/// Лист под словами: у «Туши» белый с двумя размывами, у «Стали» отлив металла
pub fn sheet(p: &Painter, s: &Skin, r: Rect) {
    if !s.cut { return; }
    if s.light {
        let (b, o) = (Color32::from_rgba_unmultiplied(0xa9, 0xb8, 0xd8, 120), Color32::from_rgba_unmultiplied(0xef, 0xc3, 0xa2, 125)); let at = |x: f32, y: f32| pos2(r.left() + r.width() * x, r.top() + r.height() * y); let w = r.width();
        blot(p, at(0.10, 0.90), w * 0.62, w * 0.40, b); blot(p, at(0.30, 0.97), w * 0.50, w * 0.52, b); blot(p, at(0.86, 0.86), w * 0.52, w * 0.36, o); blot(p, at(0.74, 0.96), w * 0.46, w * 0.46, o);
    } else {
        let (a, b) = (s.panel, s.button); let mut m = Mesh::default(); let lean = r.width() * 0.36;
        for (t, c) in [(-0.3, a), (0.0, a), (0.40, b), (0.66, a), (1.0, b), (1.3, b)] { let y = r.top() + r.height() * t; m.colored_vertex(pos2(r.left(), y + lean / 2.), c); m.colored_vertex(pos2(r.right(), y - lean / 2.), c); }
        for i in 0..5u32 { let q = i * 2; m.add_triangle(q, q + 1, q + 2); m.add_triangle(q + 1, q + 3, q + 2); }
        p.add(Shape::mesh(m));
    }
}

fn hand(ui: &Ui, r: &Response) { if r.hovered() { ui.set_cursor_icon(egui::CursorIcon::PointingHand); } }

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Main, Plain, Row }

pub fn button(ui: &mut Ui, s: &Skin, text: &str, size: egui::Vec2, kind: Kind, on: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click()); hand(ui, &resp); let p = ui.painter(); let (over, live) = (resp.hovered(), ui.is_enabled());
    let strong = kind == Kind::Main || on;
    let ink = if s.cut { if kind == Kind::Main && over && live { s.panel } else if strong { s.text } else if over { s.text } else { s.soft } } else if strong { s.on } else { s.text };
    let g = p.layout_no_wrap(text.into(), FontId::proportional(if s.cut { 17.5 } else { SIZE }), ink); let w = g.size().x;
    let at = pos2(if s.cut && kind != Kind::Main { rect.left() + 2. } else if kind == Kind::Row { rect.left() + 14. } else { rect.center().x - w / 2. }, rect.center().y - g.size().y / 2.);
    if s.cut {
        if kind == Kind::Main { if over && live { p.rect_filled(rect, 0., s.text); } p.rect_stroke(rect, 0., Stroke::new(1., s.text), egui::StrokeKind::Inside); }
        else if on { cut(p, at.x - 2., at.y + g.size().y + 2., w + 16., 3.4, s.text); }
        else if over { p.hline(at.x..=at.x + w, at.y + g.size().y + 2., Stroke::new(1., s.text)); }
    } else { p.rect_filled(rect, 3., if strong { s.accent } else if over { s.hover } else { s.button }); }
    p.galley(at, g, ink);
    if resp.has_focus() { p.rect_stroke(rect.expand(2.), 2., Stroke::new(1., s.text), egui::StrokeKind::Outside); }
    resp.widget_info(|| egui::WidgetInfo::selected(Role::Button, live, on, text)); resp
}

/// Подпись, значение и ползунок с риской. Двойной щелчок возвращает `home`
pub fn slider(ui: &mut Ui, s: &Skin, name: &str, value: &mut f32, lo: f32, hi: f32, home: f32, show: impl Fn(f32) -> String) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(ui.available_width(), 52.), Sense::click_and_drag()); hand(ui, &resp);
    let (x0, x1, y) = (rect.left() + 3., rect.right() - 3., rect.top() + 38.);
    if resp.double_clicked() { *value = home; resp.mark_changed(); }
    else if (resp.dragged() || resp.clicked()) && let Some(p) = resp.interact_pointer_pos() { *value = egui::remap_clamp(p.x, x0..=x1, lo..=hi); if (*value - home).abs() < (hi - lo) * 0.012 { *value = home; } resp.mark_changed(); }
    if resp.has_focus() { let d = ui.input(|i| i.key_pressed(egui::Key::ArrowRight) as i32 - i.key_pressed(egui::Key::ArrowLeft) as i32); if d != 0 { *value = (*value + d as f32 * (hi - lo) / 60.).clamp(lo, hi); resp.mark_changed(); } }
    let p = ui.painter(); let x = egui::remap_clamp(*value, lo..=hi, x0..=x1); let h = egui::remap_clamp(home, lo..=hi, x0..=x1); let f = FontId::proportional(if s.cut { 17.5 } else { SIZE });
    p.text(rect.left_top() + vec2(0., 1.), Align2::LEFT_TOP, name, f.clone(), s.soft); p.text(rect.right_top() + vec2(0., 1.), Align2::RIGHT_TOP, show(*value), f, s.text);
    let knob = Rect::from_center_size(pos2(x, y), vec2(4., if s.cut { 22. } else { 18. }));
    if s.cut {
        p.hline(x0..=x1, y, Stroke::new(1., s.mute)); if (x - h).abs() > 3. { cut(p, h, y, x - h, 4., s.text); }
        p.rect_filled(knob.expand2(vec2(4., 0.)), 0., if s.light { s.panel } else { Color32::TRANSPARENT }); p.hline(knob.left() - 4.0..=knob.right() + 4., y, Stroke::new(1., s.mute));
    } else {
        p.rect_filled(Rect::from_min_max(pos2(x0, y - 1.5), pos2(x1, y + 1.5)), 0., s.hover); p.rect_filled(Rect::from_min_max(pos2(x.min(h), y - 1.5), pos2(x.max(h), y + 1.5)), 0., s.accent); p.rect_filled(knob.expand2(vec2(3., 0.)), 0., s.panel);
    }
    p.rect_filled(if resp.hovered() || resp.dragged() { knob.expand(0.5) } else { knob }, 1., s.text);
    resp.widget_info(|| egui::WidgetInfo::slider(true, *value as f64, name)); resp
}

/// Кружок: закрашен, значит включено
pub fn toggle(ui: &mut Ui, s: &Skin, name: &str, on: &mut bool) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.), Sense::click()); if resp.clicked() { *on = !*on; resp.mark_changed(); } hand(ui, &resp);
    let p = ui.painter(); let ink = if s.cut { s.text } else { s.accent }; let c = pos2(rect.right() - 9., rect.center().y);
    p.text(rect.left_center(), Align2::LEFT_CENTER, name, FontId::proportional(if s.cut { 17.5 } else { SIZE }), if *on { s.text } else { s.mute });
    if *on { p.circle_filled(c, 7., ink); } else { p.circle_stroke(c, 6.5, Stroke::new(1.3, if resp.hovered() { s.text } else { s.mute })); }
    resp.widget_info(|| egui::WidgetInfo::selected(Role::Switch, true, *on, name)); resp
}

/// Кнопка выбора шкурки: её два цвета
pub fn swatch(ui: &mut Ui, s: &Skin) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(36., 36.), Sense::click()); hand(ui, &resp); let p = ui.painter(); if !s.cut { p.rect_filled(rect, 3., if resp.hovered() { s.hover } else { s.button }); }
    let r = Rect::from_center_size(rect.center(), vec2(18., 18.)); let (a, b) = if s.cut && s.light { (Color32::from_rgb(0xa9, 0xb8, 0xd8), Color32::from_rgb(0xef, 0xc3, 0xa2)) } else if s.cut { (s.text, s.hover) } else { (s.accent, s.mute) };
    p.rect_filled(Rect::from_min_max(r.min, pos2(r.center().x, r.max.y)), 0., a); p.rect_filled(Rect::from_min_max(pos2(r.center().x, r.min.y), r.max), 0., b); if s.cut && resp.hovered() { p.rect_stroke(r.expand(4.), 0., Stroke::new(1., s.text), egui::StrokeKind::Inside); }
    resp.on_hover_text("Шкурка окна")
}

/// Карточка шкурки с маленьким окном внутри
pub fn card(ui: &mut Ui, now: &Skin, s: &Skin, on: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(196., 150.), Sense::click()); hand(ui, &resp); let p = ui.painter();
    if !now.cut { if resp.hovered() { p.rect_filled(rect, 3., now.button); } if on { p.rect_stroke(rect.shrink(1.), 3., Stroke::new(2., now.accent), egui::StrokeKind::Inside); } }
    let w = Rect::from_min_size(rect.min + vec2(10., 10.), vec2(rect.width() - 20., 82.)); let side = w.right() - 62.; let part = Rect::from_min_max(pos2(side, w.top()), w.max);
    p.rect_filled(w, 0., s.bench()); p.rect_filled(part, 0., s.panel); sheet(&p.with_clip_rect(part.intersect(p.clip_rect())), s, part);
    let ph = Rect::from_center_size(pos2((w.left() + side) / 2., w.center().y), vec2(44., 62.)); p.rect_filled(ph, 0., Color32::from_rgb(0xa9, 0xa3, 0x9a)); p.rect_filled(Rect::from_min_max(pos2(ph.left(), ph.top() + 38.), ph.max), 0., Color32::from_rgb(0x5d, 0x55, 0x4d));
    let x = side + 10.; let row = |i: f32| w.top() + 14. + i * 14.;
    if s.cut { for i in 0..5 { let y = row(i as f32); let l = [30., 24., 32., 26., 20.][i]; if i == 2 { cut(p, x, y, l + 8., 2.4, s.text); } else { p.hline(x..=x + l, y, Stroke::new(1., s.mute)); } } }
    else { for (i, c) in [s.text, s.button, s.accent, s.button, s.mute].into_iter().enumerate() { let thin = i == 0 || i == 4; p.rect_filled(Rect::from_min_size(pos2(x, row(i as f32) - if thin { 2. } else { 4.5 }), if thin { vec2(28., 3.) } else { vec2(42., 9.) }), if thin { 0. } else { 1. }, c); } }
    p.rect_stroke(w, 0., Stroke::new(1., now.hover), egui::StrokeKind::Inside);
    let n = p.text(pos2(rect.left() + 11., w.bottom() + 7.), Align2::LEFT_TOP, s.name, FontId::proportional(SIZE), now.text); if now.cut && on { cut(p, n.left() - 2., n.bottom() + 1., n.width() + 14., 3., now.text); }
    p.text(pos2(rect.left() + 11., w.bottom() + 32.), Align2::LEFT_TOP, s.note, FontId::proportional(13.5), now.mute);
    resp.widget_info(|| egui::WidgetInfo::selected(Role::RadioButton, true, on, s.name)); resp
}

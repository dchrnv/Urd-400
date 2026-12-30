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

/// Инструмент верхнего ряда
#[derive(Clone, Copy, PartialEq)]
pub enum Tool { Shots, Leaf, Crop, Pick, Split, Fit, One, Story, Back, Forth, Open, Save, Done, TurnBack, TurnOn, Mirror, MirrorDown }
impl Tool {
    fn draw(self, p: &Painter, o: Pos2, c: Color32) {
        const Z: f32 = 1.12; let k = Stroke::new(1.6, c); let at = |x: f32, y: f32| o + vec2(x, y) * Z; let line = |v: &[(f32, f32)]| { p.add(Shape::line(v.iter().map(|(x, y)| at(*x, *y)).collect(), k)); };
        let arc = |x: f32, y: f32, r: f32, a: f32, b: f32| -> Vec<(f32, f32)> { (0..=16).map(|i| { let t = (a + (b - a) * i as f32 / 16.).to_radians(); (x + r * t.cos(), y + r * t.sin()) }).collect() };
        match self {
            Tool::Shots => for (x, y) in [(3., 4.), (13.5, 4.), (3., 13.5), (13.5, 13.5)] { line(&[(x, y), (x + 7.5, y), (x + 7.5, y + 6.5), (x, y + 6.5), (x, y)]); },
            Tool::Leaf => { line(&[(7., 4.), (17., 4.), (17., 20.), (7., 20.), (7., 4.)]); line(&[(4.5, 6.5), (1.5, 5.), (1.5, 19.), (4.5, 17.5)]); line(&[(19.5, 6.5), (22.5, 5.), (22.5, 19.), (19.5, 17.5)]); }
            Tool::Crop => { line(&[(6., 1.5), (6., 18.), (22.5, 18.)]); line(&[(1.5, 6.), (18., 6.), (18., 22.5)]); }
            Tool::Pick => { line(&[(3., 21.), (4., 16.5), (12.5, 8.), (16., 11.5), (7.5, 20.), (3., 21.)]); line(&[(11., 6.5), (17.5, 13.)]); line(&[(13.5, 8.), (17.2, 3.7), (18.9, 3.), (20.4, 3.6), (21., 5.1), (20.3, 6.8), (16., 10.5)]); }
            Tool::Split => { p.rect_filled(Rect::from_min_max(at(3., 5.), at(12., 19.)), 0., c.gamma_multiply(0.38)); line(&[(3., 5.), (21., 5.), (21., 19.), (3., 19.), (3., 5.)]); line(&[(12., 1.5), (12., 22.5)]); }
            Tool::Fit => for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] { line(&[(12. + 4. * x, 12. + 8. * y), (12. + 9. * x, 12. + 8. * y), (12. + 9. * x, 12. + 3.5 * y)]); },
            Tool::One => { p.text(at(12., 12.), Align2::CENTER_CENTER, "1:1", egui::FontId::proportional(17.), c); }
            Tool::Story => { line(&arc(12.5, 12., 8.5, -160., 150.)); line(&[(1.8, 5.2), (4.5, 9.2), (8.9, 7.4)]); line(&[(12.5, 7.), (12.5, 12.4), (16., 14.6)]); }
            Tool::Back | Tool::Forth => { let f = |x: f32| if self == Tool::Back { x } else { 24. - x }; let mut v = vec![(4., 9.5)]; v.extend(arc(14.5, 14.5, 5., -90., 90.)); v.push((8.5, 19.5)); let v: Vec<_> = v.into_iter().map(|(x, y)| (f(x), y)).collect(); line(&v); line(&[(f(8.5), 5.), (f(4.), 9.5), (f(8.5), 14.)]); }
            Tool::Open => line(&[(2., 19.5), (2., 5.), (9., 5.), (11.5, 8.), (22., 8.), (22., 19.5), (2., 19.5)]),
            Tool::Save => { line(&[(12., 2.5), (12., 15.)]); line(&[(6.8, 10.), (12., 15.2), (17.2, 10.)]); line(&[(3., 15.5), (3., 21.), (21., 21.), (21., 15.5)]); }
            Tool::TurnBack | Tool::TurnOn => { let f = |x: f32| if self == Tool::TurnBack { x } else { 24. - x }; let v: Vec<_> = arc(13., 13., 8., -165., 100.).into_iter().map(|(x, y)| (f(x), y)).collect(); line(&v); line(&[(f(3.4), 4.8), (f(5.2), 10.6), (f(11.), 8.9)]); }
            Tool::Mirror | Tool::MirrorDown => { let f = |x: f32, y: f32| if self == Tool::Mirror { (x, y) } else { (y, x) }; let g = |v: &[(f32, f32)]| v.iter().map(|(x, y)| f(*x, *y)).collect::<Vec<_>>(); line(&g(&[(9., 4.), (9., 20.), (1.5, 20.), (9., 4.)])); line(&g(&[(15., 4.), (15., 20.), (22.5, 20.), (15., 4.)])); for i in 0..4 { let y = 2. + i as f32 * 5.6; line(&g(&[(12., y), (12., y + 3.2)])); } }
            Tool::Done => line(&[(3.5, 12.5), (9.5, 18.5), (20.5, 6.)]),
        }
    }
}
pub const TOOL: f32 = 40.;
pub fn tool(ui: &Ui, s: &Skin, at: Pos2, what: Tool, name: &str, live: bool, on: bool) -> Response {
    let r = Rect::from_min_size(at, vec2(TOOL, 44.)); let resp = ui.interact(r, Id::unique(("tool", name)), if live { Sense::click() } else { Sense::hover() }); if live { hand(ui, &resp); }
    let ink = if !live { s.line } else if on || resp.hovered() { s.text } else { s.soft }; what.draw(ui.painter(), r.center() - vec2(12., 12.) * 1.12, ink); if on { cut(ui.painter(), r.left() + 6., r.bottom() + 1., r.width() - 6., 2.4, s.accent); }
    focus(ui, s, &resp); resp.widget_info(|| egui::WidgetInfo::selected(Role::Button, live, on, name)); resp.on_hover_text(name)
}

/// Заголовок раздела: щёлкнул, раскрылся. Черта только у открытого, чтобы её не путать с ползунками. Возвращает щелчок по нему и щелчок по сбросу
pub fn section(ui: &mut Ui, s: &Skin, wide: f32, name: &str, open: bool, touched: bool, off: Option<bool>) -> (bool, bool, bool) {
    let (r, _) = ui.allocate_exact_size(vec2(wide, 42.), Sense::hover()); let p = ui.painter(); let y = r.center().y + 1.; let head = Rect::from_min_max(r.min, pos2(r.right() - 64., r.bottom())); let resp = ui.interact(head, Id::unique(("section", name)), Sense::click()); hand(ui, &resp);
    let ink = if off == Some(true) && touched { s.mute } else if resp.hovered() || open { s.text } else { s.soft }; let o = pos2(r.left() + 6., y); let v = if open { [vec2(-5., -2.5), vec2(0., 2.5), vec2(5., -2.5)] } else { [vec2(-2.5, -5.), vec2(2.5, 0.), vec2(-2.5, 5.)] }; p.add(Shape::line(v.iter().map(|d| o + *d).collect(), Stroke::new(1.5, ink)));
    let t = p.text(pos2(r.left() + 22., y), Align2::LEFT_CENTER, name, s.body(), ink); if open { cut(p, t.right() + 10., y + 1., r.right() - t.right() - 10. - if touched { 60. } else { 0. }, 2., s.accent); } focus(ui, s, &resp); resp.widget_info(|| egui::WidgetInfo::selected(Role::Button, true, open, name)); let mut back = false;
    if touched {
        let b = Rect::from_center_size(pos2(r.right() - 13., y), vec2(28., 28.)); let resp = ui.interact(b, Id::unique(("reset", name)), Sense::click()); hand(ui, &resp); let c = if resp.hovered() { s.text } else { s.accent }; let k = Stroke::new(1.5, c); let o = b.center();
        p.add(Shape::line((0..=16).map(|i| { let a = (-140. + 290. * i as f32 / 16.0f32).to_radians(); o + vec2(a.cos(), a.sin()) * 6.5 }).collect(), k)); p.add(Shape::line(vec![o + vec2(-7.5, -8.), o + vec2(-5.4, -4.2), o + vec2(-1.4, -5.)], k)); back = resp.on_hover_text("Сбросить раздел").clicked();
    }
    let mut eye = false; if touched && let Some(off) = off { let b = Rect::from_center_size(pos2(r.right() - 43., y), vec2(28., 28.)); let resp = ui.interact(b, Id::unique(("eye", name)), Sense::click()); hand(ui, &resp); let c = if resp.hovered() { s.text } else { s.accent }; if off { p.circle_stroke(b.center(), 5.5, Stroke::new(1.5, c)); } else { p.circle_filled(b.center(), 5.5, c); } eye = resp.on_hover_text(if off { "Включить раздел" } else { "Погасить раздел, чтобы сравнить" }).clicked(); }
    (resp.clicked(), back, eye)
}

/// Подпись, значение и линия с риской. Двойной щелчок возвращает `home`
pub fn slider(ui: &Ui, s: &Skin, at: Pos2, wide: f32, name: &str, id: &str, value: &mut f32, lo: f32, hi: f32, home: f32, paint: &[Color32], show: impl Fn(f32) -> String) -> Response {
    let rect = Rect::from_min_size(at, vec2(wide, 46.)); let mut resp = ui.interact(rect, Id::unique(("slider", id)), Sense::click_and_drag()); hand(ui, &resp); let (x0, x1, y) = (rect.left() + 2., rect.right() - 2., rect.top() + 34.);
    if resp.double_clicked() { *value = home; resp.mark_changed(); }
    else if (resp.dragged() || resp.clicked()) && let Some(p) = resp.interact_pointer_pos() { *value = egui::remap_clamp(p.x, x0..=x1, lo..=hi); if (*value - home).abs() < (hi - lo) * 0.012 { *value = home; } resp.mark_changed(); }
    if resp.has_focus() { let d = ui.input(|i| i.key_pressed(egui::Key::ArrowRight) as i32 - i.key_pressed(egui::Key::ArrowLeft) as i32); if d != 0 { *value = (*value + d as f32 * (hi - lo) / 60.).clamp(lo, hi); resp.mark_changed(); } }
    let p = ui.painter(); let x = egui::remap_clamp(*value, lo..=hi, x0..=x1); let h = egui::remap_clamp(home, lo..=hi, x0..=x1);
    p.text(rect.left_top(), Align2::LEFT_TOP, name, s.body(), s.soft); p.text(rect.right_top(), Align2::RIGHT_TOP, show(*value), s.body(), s.text);
    if paint.len() > 1 { let mut m = egui::Mesh::default(); for (i, c) in paint.iter().enumerate() { let x = egui::lerp(x0..=x1, i as f32 / (paint.len() - 1) as f32); m.colored_vertex(pos2(x, y - 1.5), *c); m.colored_vertex(pos2(x, y + 1.5), *c); if i > 0 { let k = i as u32 * 2; m.add_triangle(k - 2, k - 1, k); m.add_triangle(k - 1, k, k + 1); } } p.add(Shape::mesh(m)); }
    else { for (a, b) in [(x0, x - 6.), (x + 6., x1)] { if b > a { p.hline(a..=b, y, Stroke::new(1., s.line)); } } }
    if (x - h).abs() > 7. && paint.is_empty() { cut(p, h, y, x - h - 3. * (x - h).signum(), 3., s.mark); }
    p.rect_filled(Rect::from_center_size(pos2(x, y), vec2(4., if resp.hovered() || resp.dragged() { 21. } else { 18. })), 0., s.mark);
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

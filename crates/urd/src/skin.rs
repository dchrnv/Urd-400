//! Шкурки окна. Поверхность у окна одна, ровная; снимок шкурка не красит.
use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Shadow, Stroke, vec2};
use std::{path::PathBuf, sync::{Arc, atomic::{AtomicU8, Ordering}}};

pub struct Skin {
    pub id: &'static str, pub name: &'static str,
    pub field: Color32, pub line: Color32,
    pub text: Color32, pub soft: Color32, pub mute: Color32,
    /// `mark`: риска ползунка и сдвиг от середины
    pub accent: Color32, pub mark: Color32, pub light: bool,
    /// тонкий шрифт и заголовки курсивом
    pub fine: bool,
}

const fn c(x: u32) -> Color32 { Color32::from_rgb((x >> 16) as u8, (x >> 8) as u8, x as u8) }

pub static SKINS: [Skin; 4] = [
    Skin { id: "stal", name: "Вороная сталь", field: c(0x1a1c1e), line: c(0x4a545f), text: c(0xe9eff3), soft: c(0xcdd6dd), mute: c(0xa9b5bf), accent: c(0xe9eff3), mark: c(0x7fa9d6), light: false, fine: true },
    Skin { id: "tush", name: "Тушь", field: c(0xffffff), line: c(0xd2d2d6), text: c(0x1b1b1d), soft: c(0x3c3d41), mute: c(0x66686d), accent: c(0x1b1b1d), mark: c(0xc0402c), light: true, fine: true },
    Skin { id: "pepel", name: "Шалфей", field: c(0x151515), line: c(0x494e4b), text: c(0xe8ebe7), soft: c(0xc8cdc8), mute: c(0xa0a7a1), accent: c(0x93aa86), mark: c(0x9fc487), light: false, fine: false },
    Skin { id: "bumaga", name: "Бумага", field: c(0xd6d6d5), line: c(0xaaa8a4), text: c(0x28231e), soft: c(0x463f37), mute: c(0x5a5249), accent: c(0x54803a), mark: c(0x4b7d2e), light: true, fine: false },
];

/// Шрифт окна: нулевой значит свой у каждой шкурки
pub const FONTS: [&str; 3] = ["Как в шкурке", "Onest", "Jost"];
static FONT: AtomicU8 = AtomicU8::new(0);
pub fn set_font(i: usize) { FONT.store(i as u8, Ordering::Relaxed); }

impl Skin {
    fn thin(&self) -> bool { match FONT.load(Ordering::Relaxed) { 1 => false, 2 => true, _ => self.fine } }
    pub fn title(&self) -> FontId { FontId::new(if self.fine { 28. } else { 21. }, FontFamily::Name("title".into())) }
    pub fn body(&self) -> FontId { FontId::proportional(if self.thin() { 18. } else { 17. }) }
    pub fn small(&self) -> FontId { FontId::proportional(if self.thin() { 16. } else { 15. }) }

    pub fn wear(&self, ctx: &egui::Context) {
        let mut f = FontDefinitions::default();
        f.font_data.insert("onest".into(), Arc::new(FontData::from_static(include_bytes!("../fonts/Onest-Medium.ttf"))));
        f.font_data.insert("jost".into(), Arc::new(FontData::from_static(include_bytes!("../fonts/Jost-Regular.ttf"))));
        f.font_data.insert("cormorant".into(), Arc::new(FontData::from_static(include_bytes!("../fonts/CormorantGaramond-MediumItalic.ttf"))));
        f.families.entry(FontFamily::Proportional).or_default().insert(0, if self.thin() { "jost" } else { "onest" }.into());
        f.families.insert(FontFamily::Name("title".into()), vec![if self.fine { "cormorant" } else { "onest" }.into(), "onest".into()]);
        ctx.set_fonts(f);
        ctx.set_theme(if self.light { egui::Theme::Light } else { egui::Theme::Dark });
        ctx.all_styles_mut(|s| {
            let v = &mut s.visuals; v.dark_mode = !self.light; v.panel_fill = self.field; v.window_fill = self.field; v.extreme_bg_color = self.field; v.override_text_color = Some(self.text);
            v.window_stroke = Stroke::new(1., self.line); v.window_corner_radius = CornerRadius::ZERO; v.menu_corner_radius = CornerRadius::ZERO; v.window_shadow = Shadow::NONE; v.popup_shadow = Shadow::NONE;
            v.text_cursor.stroke = Stroke::new(2., self.mark); v.selection.bg_fill = self.accent; v.selection.stroke = Stroke::new(1., self.field);
            for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] { w.corner_radius = CornerRadius::ZERO; w.bg_stroke = Stroke::NONE; w.expansion = 0.; }
            s.always_scroll_the_only_direction = true; s.spacing.item_spacing = vec2(8., 8.); for f in s.text_styles.values_mut() { f.size = self.body().size; }
        });
    }
}

/// Где лежат настройки программы
pub fn place(name: &str) -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| std::env::home_dir().map(|h| h.join(".config")))?;
    Some(base.join("urd-400").join(name))
}
/// Шкурка с прошлого раза
pub fn last() -> usize { place("skin").and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| SKINS.iter().position(|k| k.id == s.trim())).unwrap_or(0) }
pub fn remember(i: usize) { if let Some(p) = place("skin") { let _ = p.parent().map(std::fs::create_dir_all); let _ = std::fs::write(p, SKINS[i].id); } }

#[cfg(test)]
mod tests {
    use super::*;
    fn lum(c: Color32) -> f32 { let f = |x: u8| { let x = x as f32 / 255.; if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) } }; 0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b()) }
    fn ratio(a: Color32, b: Color32) -> f32 { let (a, b) = (lum(a), lum(b)); (a.max(b) + 0.05) / (a.min(b) + 0.05) }
    #[test]
    fn text_is_readable() {
        for s in &SKINS { for (what, c, least) in [("текст", s.text, 7.), ("подпись", s.soft, 6.), ("тихая подпись", s.mute, 4.5), ("акцент", s.accent, 3.), ("риска", s.mark, 3.)] { let r = ratio(c, s.field); assert!(r >= least, "{}: {what} {r:.2}", s.name); } }
    }
}

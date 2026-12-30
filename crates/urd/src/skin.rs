//! Шкурки окна, те же, что в HAP Studio. На снимок не влияют: поле вокруг него всегда серое, чтобы цвет виделся честно.
use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Shadow, Stroke, vec2};
use std::{path::PathBuf, sync::Arc};

pub struct Skin {
    pub id: &'static str, pub name: &'static str, pub note: &'static str,
    /// панель, карточка, кнопка, кнопка под мышью
    pub panel: Color32, pub card: Color32, pub button: Color32, pub hover: Color32,
    pub text: Color32, pub soft: Color32, pub mute: Color32,
    /// акцент и надпись на нём
    pub accent: Color32, pub on: Color32, pub deep: Color32,
    pub light: bool,
    /// «Гравюра»: слова вместо кнопок, след резца под выбранным, линии в волосок
    pub cut: bool,
}

const fn c(x: u32) -> Color32 { Color32::from_rgb((x >> 16) as u8, (x >> 8) as u8, x as u8) }
#[allow(clippy::too_many_arguments)]
const fn skin(id: &'static str, name: &'static str, note: &'static str, g: [u32; 4], t: [u32; 3], a: [u32; 3], light: bool, cut: bool) -> Skin {
    Skin { id, name, note, panel: c(g[0]), card: c(g[1]), button: c(g[2]), hover: c(g[3]), text: c(t[0]), soft: c(t[1]), mute: c(t[2]), accent: c(a[0]), on: c(a[1]), deep: c(a[2]), light, cut }
}

pub static SKINS: [Skin; 9] = [
    skin("vulkan", "Вулкан", "остывшая лава", [0x1c1918, 0x24201f, 0x332d2b, 0x48403c], [0xede6e0, 0xd2c8c0, 0xab9f97], [0xbd6338, 0x1a0f0a, 0x131010], false, false),
    skin("pepel", "Пепел и шалфей", "самая тихая", [0x1e201f, 0x262928, 0x343836, 0x494e4b], [0xe8ebe7, 0xc8cdc8, 0xa0a7a1], [0x93aa86, 0x10160d, 0x151716], false, false),
    skin("okean", "Ночная вода", "выцветший голубой", [0x171c21, 0x1e242a, 0x2b333b, 0x3d4751], [0xe6ebef, 0xc4cdd4, 0x98a4ae], [0x6e9fb8, 0x0a141a, 0x101418], false, false),
    skin("vino", "Вино и олово", "приглушённый винный", [0x1e191b, 0x272123, 0x372f32, 0x4d4347], [0xece6e7, 0xcfc6c8, 0xa99da0], [0xc4707e, 0x1c0b0f, 0x151113], false, false),
    skin("stal", "Вороная сталь", "след резца по металлу", [0x1b2027, 0x1b2027, 0x2a323b, 0x4a545f], [0xe9eff3, 0xcdd6dd, 0xa9b5bf], [0xe9eff3, 0x1b2027, 0x1b2027], false, true),
    skin("laim", "Лайм", "прежний лайм студии", [0x232427, 0x2a2b2f, 0x34363b, 0x43464d], [0xecedef, 0xc9ccd1, 0xa4a8af], [0xc8ff1e, 0x1d1f16, 0x17181a], false, false),
    skin("bumaga", "Бумага", "светлая, с кирпичным", [0xe8e2d7, 0xf0ebe2, 0xdcd4c6, 0xc8bdab], [0x28231e, 0x463f37, 0x655c51], [0xae4f28, 0xfff6ee, 0xd8d0c1], true, false),
    skin("tush", "Тушь", "белый лист, чёрная линия", [0xffffff, 0xffffff, 0xf3f3f4, 0xe2e2e5], [0x1b1b1d, 0x3c3d41, 0x66686d], [0x1b1b1d, 0xffffff, 0xffffff], true, true),
    skin("seraya", "Нейтральная", "без оттенка", [0x1c1c1c, 0x232323, 0x2f2f2f, 0x404040], [0xececec, 0xc4c4c4, 0x9a9a9a], [0xe6e6e6, 0x0c0c0c, 0x0a0a0a], false, false),
];

impl Skin {
    /// Заголовок: в «Туши» и «Стали» курсив, он мельче на вид, поэтому берётся крупнее
    pub fn title(&self, size: f32) -> egui::FontId { egui::FontId::new(if self.cut { size * 1.28 } else { size }, FontFamily::Name("title".into())) }

    /// Поле вокруг снимка: всегда без оттенка. У «Туши» это сам белый лист
    pub fn bench(&self) -> Color32 { if self.light && self.cut { Color32::WHITE } else if self.light { Color32::from_gray(0xb4) } else { Color32::from_gray(0x15) } }

    pub fn wear(&self, ctx: &egui::Context) {
        let mut f = FontDefinitions::default();
        f.font_data.insert("onest".into(), Arc::new(FontData::from_static(include_bytes!("../fonts/Onest-Medium.ttf"))));
        f.font_data.insert("jost".into(), Arc::new(FontData::from_static(include_bytes!("../fonts/Jost-Regular.ttf"))));
        f.families.entry(FontFamily::Proportional).or_default().insert(0, if self.cut { "jost" } else { "onest" }.into());
        f.font_data.insert("cormorant".into(), Arc::new(FontData::from_static(include_bytes!("../fonts/CormorantGaramond-MediumItalic.ttf"))));
        f.families.insert(FontFamily::Name("title".into()), vec![if self.cut { "cormorant" } else { "onest" }.into(), "onest".into()]);
        ctx.set_fonts(f);
        ctx.set_theme(if self.light { egui::Theme::Light } else { egui::Theme::Dark });
        ctx.all_styles_mut(|s| {
            let v = &mut s.visuals; v.dark_mode = !self.light; v.panel_fill = self.panel; v.window_fill = self.card; v.extreme_bg_color = self.deep; v.override_text_color = Some(self.text);
            v.window_stroke = Stroke::new(1., self.hover); v.window_corner_radius = CornerRadius::same(4); v.menu_corner_radius = CornerRadius::same(3); v.selection.bg_fill = self.accent; v.selection.stroke = Stroke::new(1., self.on);
            v.window_shadow = Shadow { offset: [0, 12], blur: 40, spread: 0, color: Color32::from_black_alpha(90) }; v.popup_shadow = Shadow { offset: [0, 4], blur: 14, spread: 0, color: Color32::from_black_alpha(70) };
            for (w, b, i) in [(&mut v.widgets.noninteractive, self.card, self.soft), (&mut v.widgets.inactive, self.button, self.text), (&mut v.widgets.hovered, self.hover, self.text), (&mut v.widgets.active, self.hover, self.text), (&mut v.widgets.open, self.hover, self.text)] {
                w.bg_fill = b; w.weak_bg_fill = b; w.corner_radius = CornerRadius::same(3); w.bg_stroke = Stroke::NONE; w.fg_stroke = Stroke::new(1.5, i); w.expansion = 0.;
            }
            s.spacing.item_spacing = vec2(8., 8.); s.spacing.button_padding = vec2(15., 9.); s.spacing.interact_size.y = 36.;
            for f in s.text_styles.values_mut() { f.size = 16.5; }
            s.text_styles.insert(egui::TextStyle::Heading, self.title(25.));
        });
    }
}

fn note() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("urd-400").join("skin"))
}
/// Какую шкурку выбрали в прошлый раз
pub fn last() -> usize { note().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| SKINS.iter().position(|s| s.id == t.trim())).unwrap_or(0) }
pub fn remember(i: usize) { if let Some(p) = note() { if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); } let _ = std::fs::write(p, SKINS[i].id); } }

#[cfg(test)]
mod tests {
    use super::*;
    fn light(c: Color32) -> f32 { let f = |v: u8| { let v = v as f32 / 255.; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }; 0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b()) }
    fn contrast(a: Color32, b: Color32) -> f32 { let (a, b) = (light(a), light(b)); (a.max(b) + 0.05) / (a.min(b) + 0.05) }
    /// Надписи должны читаться на любой шкурке
    #[test]
    fn text_is_readable() {
        for s in &SKINS { for (what, a, b, least) in [("текст", s.text, s.panel, 7.), ("подпись", s.mute, s.panel, 4.5), ("кнопка", s.text, s.button, 7.), ("акцент", s.on, s.accent, 4.)] {
            let k = contrast(a, b); assert!(k >= least, "{}: {what} {k:.1}", s.name);
        } }
    }
}

//! Луки: готовый цвет и тон одним щелчком. Действуют на снимок до плёнки, поэтому складываются с ней.
//! Каждый лук это числа; ими же описывается лук, снятый с чужой фотографии.

/// `curve`: контраст, подъём чёрного, потолок белого, гамма. `shade`, `mid`, `light`: что добавить теням, серединам, светам.
/// `color`: насыщенность, сочность тусклого, чёрно-белый ли, виньетка. `warm`, `green`, `blue`: поворот тона в градусах, насыщенность, яркость.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look { pub id: &'static str, pub name: &'static str, pub note: &'static str, pub group: u8, pub curve: [f32; 4], pub shade: [f32; 3], pub mid: [f32; 3], pub light: [f32; 3], pub color: [f32; 4], pub mix: [f32; 3], pub warm: [f32; 3], pub green: [f32; 3], pub blue: [f32; 3] }
pub const GROUPS: [&str; 4] = ["Цвет", "Кино", "Матовые", "Чёрно-белые"];
/// Группа лука, снятого с фотографии: он виден в каждой вкладке
pub const OWN: u8 = 254;
const O: Look = Look { id: "", name: "", note: "", group: 0, curve: [0., 0., 1., 1.], shade: [0.; 3], mid: [0.; 3], light: [0.; 3], color: [1., 0., 0., 0.], mix: [0.30, 0.59, 0.11], warm: [0., 1., 0.], green: [0., 1., 0.], blue: [0., 1., 0.] };
const MONO: [f32; 4] = [1., 0., 1., 0.];

pub static LOOKS: [Look; 30] = [
    Look { id: "none", name: "Без лука", note: "цвет как есть", group: 255, ..O },
    Look { id: "vibe", name: "С фотографии", note: "цвет и тон, снятые с другого снимка", group: OWN, ..O },
    Look { id: "birch", name: "Birch", note: "свежая зелень, чистый свет", curve: [0.14, 0.015, 1., 0.95], shade: [-0.012, 0.012, 0.008], mid: [-0.004, 0.012, -0.010], light: [0.006, 0.006, -0.008], color: [1.02, 0.18, 0., 0.], green: [-9., 1.12, 0.05], blue: [-6., 0.95, 0.03], ..O },
    Look { id: "fjord", name: "Fjord", note: "холодная вода и воздух", curve: [0.22, 0.01, 1., 0.98], shade: [-0.030, 0.004, 0.036], mid: [-0.018, 0.002, 0.020], light: [-0.006, 0.004, 0.006], color: [0.96, 0.12, 0., 0.], warm: [-2., 0.92, 0.01], green: [14., 0.78, -0.02], blue: [-5., 1.14, -0.02], ..O },
    Look { id: "skin", name: "Porcelain", note: "портрет: спокойная кожа", curve: [-0.06, 0.03, 0.99, 0.93], shade: [0.010, 0.002, 0.012], mid: [0.014, 0.000, -0.004], light: [0.008, 0.004, 0.000], color: [0.94, 0.08, 0., 0.], warm: [3., 0.92, 0.05], green: [-6., 0.72, 0.03], blue: [-4., 0.84, 0.05], ..O },
    Look { id: "saffron", name: "Saffron", note: "низкое солнце", curve: [0.14, 0.015, 0.99, 0.97], shade: [0.016, -0.004, -0.022], mid: [0.034, 0.010, -0.034], light: [0.022, 0.012, -0.044], color: [1.04, 0.10, 0., 0.], warm: [3., 1.08, 0.02], green: [-16., 0.92, 0.01], blue: [-6., 0.72, 0.02], ..O },
    Look { id: "clay", name: "Clay", note: "охра и кирпич", curve: [0.16, 0.03, 0.97, 1.03], shade: [0.030, 0.000, -0.018], mid: [0.034, 0.002, -0.028], light: [0.010, 0.000, -0.020], color: [0.90, 0.06, 0., 0.], warm: [-5., 1.12, -0.02], green: [-28., 0.62, -0.03], blue: [-14., 0.56, -0.02], ..O },
    Look { id: "market", name: "Market Day", note: "сочно, как открытка", curve: [0.34, 0., 1., 1.], color: [1.14, 0.30, 0., 0.], light: [0.006, 0.002, -0.006], warm: [0., 1.06, 0.01], green: [-5., 1.10, 0.], blue: [-3., 1.14, -0.03], ..O },
    Look { id: "plum", name: "Plum", note: "вечерний фиолет в тенях", curve: [0.14, 0.03, 0.99, 1.02], shade: [0.034, -0.018, 0.040], mid: [0.016, -0.010, 0.016], light: [0.010, 0.002, -0.006], color: [0.98, 0.10, 0., 0.], green: [10., 0.70, -0.02], blue: [14., 1.02, -0.01], ..O },
    Look { id: "coral", name: "Coral Bay", note: "бирюза и коралл, отпуск", curve: [0.10, 0.02, 1., 0.92], shade: [-0.022, 0.014, 0.020], mid: [0.010, 0.006, 0.000], light: [0.014, 0.006, -0.008], color: [1.04, 0.22, 0., 0.], warm: [-6., 1.10, 0.03], green: [16., 0.92, 0.04], blue: [-20., 1.10, 0.06], ..O },
    Look { id: "copper", name: "Petrol", note: "нефтяные тени, медная кожа", group: 1, curve: [0.24, 0.015, 0.99, 1.02], shade: [-0.046, 0.010, 0.040], mid: [0.012, 0.000, -0.006], light: [0.030, 0.012, -0.030], color: [0.98, 0.08, 0., 0.10], warm: [2., 1.12, 0.02], green: [22., 0.60, -0.03], blue: [-22., 0.92, -0.02], ..O },
    Look { id: "neon", name: "Neon Rain", note: "розовый и циан, мокрый асфальт", group: 1, curve: [0.26, 0.02, 1., 1.04], shade: [-0.030, 0.000, 0.062], mid: [0.008, -0.012, 0.022], light: [0.012, -0.004, 0.012], color: [1.04, 0.24, 0., 0.14], warm: [-4., 0.98, 0.03], green: [34., 0.80, 0.], blue: [-10., 1.16, 0.02], ..O },
    Look { id: "bone", name: "Bone", note: "серебро не смыли: жёстко и бледно", group: 1, curve: [0.52, 0., 0.99, 1.04], shade: [-0.008, 0.002, 0.008], light: [0.006, 0.004, -0.008], color: [0.46, 0., 0., 0.10], ..O },
    Look { id: "lamp", name: "Tungsten", note: "жёлтые лампы, синяя улица", group: 1, curve: [0.18, 0.02, 0.99, 1.02], shade: [-0.040, -0.006, 0.056], mid: [0.004, 0.000, 0.000], light: [0.050, 0.018, -0.062], color: [1.02, 0.10, 0., 0.12], warm: [6., 1.10, 0.02], green: [-10., 0.70, -0.02], blue: [4., 1.08, -0.02], ..O },
    Look { id: "moss", name: "Moss", note: "сырой зелёный триллер", group: 1, curve: [0.20, 0.02, 0.97, 1.06], shade: [-0.024, 0.022, -0.006], mid: [-0.010, 0.016, -0.014], light: [0.008, 0.010, -0.022], color: [0.78, 0., 0., 0.16], warm: [6., 0.86, 0.], green: [8., 0.86, -0.04], blue: [-30., 0.56, -0.03], ..O },
    Look { id: "dust", name: "Dust Road", note: "жёлтое небо, сухая трава", group: 1, curve: [0.20, 0.04, 0.96, 1.], shade: [0.022, 0.004, -0.024], mid: [0.036, 0.018, -0.044], light: [0.020, 0.012, -0.062], color: [0.80, 0., 0., 0.10], warm: [4., 1.04, 0.], green: [-34., 0.76, 0.], blue: [-40., 0.36, 0.02], ..O },
    Look { id: "tram", name: "Last Tram", note: "синяя ночь", group: 1, curve: [0.20, 0.02, 0.98, 1.08], shade: [-0.040, -0.010, 0.060], mid: [-0.032, -0.008, 0.042], light: [-0.004, 0.002, 0.008], color: [0.84, 0., 0., 0.18], warm: [2., 1.06, 0.02], green: [26., 0.56, -0.03], blue: [2., 1.06, -0.02], ..O },
    Look { id: "verdigris", name: "Verdigris", note: "патина: медь позеленела", group: 1, curve: [0.16, 0.03, 0.98, 1.], shade: [-0.034, 0.018, 0.016], mid: [-0.014, 0.012, 0.006], light: [0.026, 0.010, -0.024], color: [0.86, 0.06, 0., 0.08], warm: [-4., 1.02, 0.], green: [30., 0.66, 0.], blue: [-28., 0.80, 0.], ..O },
    Look { id: "fog", name: "Fog", note: "белёсо, почти без чёрного", group: 2, curve: [-0.26, 0.11, 0.97, 0.94], shade: [-0.006, 0.004, 0.012], mid: [0.000, 0.002, 0.004], color: [0.72, 0.06, 0., 0.], ..O },
    Look { id: "linen", name: "Linen", note: "некрашеный лён", group: 2, curve: [-0.10, 0.075, 0.95, 0.96], shade: [0.016, 0.006, -0.010], mid: [0.016, 0.006, -0.018], light: [0.008, 0.002, -0.022], color: [0.76, 0.06, 0., 0.], green: [-14., 0.62, 0.02], blue: [-10., 0.60, 0.04], ..O },
    Look { id: "rose", name: "Ash Rose", note: "пепельно-розовый", group: 2, curve: [-0.08, 0.075, 0.97, 0.95], shade: [0.026, -0.004, 0.016], mid: [0.022, -0.010, 0.008], light: [0.014, 0.000, 0.000], color: [0.78, 0.06, 0., 0.], warm: [-7., 1., 0.02], green: [-10., 0.56, 0.02], blue: [12., 0.66, 0.04], ..O },
    Look { id: "seaglass", name: "Sea Glass", note: "обкатанное бутылочное стекло", group: 2, curve: [-0.06, 0.07, 0.97, 0.95], shade: [-0.024, 0.014, 0.014], mid: [-0.012, 0.014, 0.006], light: [-0.004, 0.006, -0.002], color: [0.80, 0.08, 0., 0.], green: [18., 0.84, 0.03], blue: [-20., 0.84, 0.04], ..O },
    Look { id: "letter", name: "Old Letter", note: "выгорело на подоконнике", group: 2, curve: [-0.04, 0.095, 0.93, 0.98], shade: [0.036, 0.008, 0.004], mid: [0.026, 0.010, -0.026], light: [0.004, 0.000, -0.044], color: [0.66, 0., 0., 0.], green: [-20., 0.60, 0.], blue: [-26., 0.48, 0.02], ..O },
    Look { id: "overcast", name: "Overcast", note: "ровный пасмурный день", group: 2, curve: [0.02, 0.05, 0.96, 1.], shade: [-0.014, 0.000, 0.020], mid: [-0.008, 0.000, 0.008], color: [0.66, 0., 0., 0.], green: [10., 0.72, -0.01], ..O },
    Look { id: "soot", name: "Soot", note: "глубокая сажа", group: 3, curve: [0.50, 0., 1., 1.10], color: MONO, mix: [0.36, 0.54, 0.10], ..O },
    Look { id: "silver", name: "Silver Birch", note: "светлый и тонкий", group: 3, curve: [-0.04, 0.035, 0.99, 0.88], color: MONO, mix: [0.42, 0.50, 0.08], shade: [0.000, 0.002, 0.005], ..O },
    Look { id: "basalt", name: "Basalt", note: "небо почернело, как под красным стеклом", group: 3, curve: [0.40, 0., 1., 1.02], color: MONO, mix: [0.92, 0.22, -0.14], ..O },
    Look { id: "pewter", name: "Pewter", note: "холодное олово", group: 3, curve: [0.16, 0.035, 0.96, 1.], color: MONO, mix: [0.26, 0.58, 0.16], shade: [-0.014, 0.000, 0.024], mid: [-0.008, 0.000, 0.014], ..O },
    Look { id: "tobacco", name: "Tobacco", note: "табачная карточка", group: 3, curve: [0.18, 0.045, 0.95, 1.], color: MONO, mix: [0.34, 0.56, 0.10], shade: [0.040, 0.008, -0.026], mid: [0.040, 0.010, -0.042], light: [0.010, 0.002, -0.034], ..O },
    Look { id: "midnight", name: "Cellar", note: "низкий ключ, одни блики", group: 3, curve: [0.44, 0.01, 0.97, 1.42], color: [1., 0., 1., 0.24], mix: [0.34, 0.54, 0.12], ..O },
];

/// Четырнадцать чисел лука, снятого с фотографии: кривая, тени, середины, света
pub type Vibe = [f32; 14];
pub fn of(i: u8, v: &Vibe) -> Look { let l = LOOKS[i as usize % LOOKS.len()]; if l.group != OWN { return l; } Look { curve: [v[0], v[1], v[2], v[3]], shade: [v[4], v[5], v[6]], mid: [v[7], v[8], v[9]], light: [v[10], v[11], v[12]], color: [v[13], 0., 0., 0.], ..l } }

/// Снимает лук со снимка: где у него чёрное, белое и середина и куда уходит цвет в тенях, серединах и светах
pub fn learn(img: &image::RgbaImage) -> Vibe {
    let t = image::imageops::thumbnail(img, 160, 160); let px: Vec<[f32; 3]> = t.pixels().map(|p| [0, 1, 2].map(|i| p[i] as f32 / 255.)).collect(); let y = |c: &[f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let mut l: Vec<f32> = px.iter().map(y).collect(); l.sort_by(f32::total_cmp); let at = |q: f32| l[((l.len() - 1) as f32 * q) as usize]; let (lo, mid, hi) = (at(0.01), at(0.5), at(0.99)); let spread = at(0.85) - at(0.15);
    // в каждой трети тона: куда в среднем сдвинут цвет от серого; яркие пятна не перетягивают
    let zone = |a: f32, b: f32, k: f32, most: f32| -> [f32; 3] { let (mut s, mut n) = ([0f32; 3], 1e-3); for c in &px { let v = y(c); if v < a || v > b { continue; } let d = c.map(|x| x - v); let w = 1. / (0.04 + d.iter().map(|v| v.abs()).fold(0., f32::max)); for i in 0..3 { s[i] += d[i] * w; } n += w; } s.map(|v| (v / n * k).clamp(-most, most)) };
    let (s, m, h) = (zone(0., at(0.33), 0.9, 0.07), zone(at(0.33), at(0.7), 0.6, 0.06), zone(at(0.7), 1.01, 0.6, 0.06)); let chroma = px.iter().map(|c| c.iter().fold(0f32, |a, v| a.max(*v)) - c.iter().fold(1f32, |a, v| a.min(*v))).sum::<f32>() / px.len() as f32;
    [((spread - 0.42) * 1.1).clamp(-0.3, 0.5), (lo * 0.9).clamp(0., 0.14), hi.clamp(0.88, 1.), (mid.clamp(0.12, 0.8).ln() / 0.44f32.ln()).powf(0.5).clamp(0.72, 1.35), s[0], s[1], s[2], m[0], m[1], m[2], h[0], h[1], h[2], (chroma / 0.24).powf(0.6).clamp(0.15, 1.35)]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn looks_are_whole() { for (i, l) in LOOKS.iter().enumerate() { assert!(!LOOKS[..i].iter().any(|o| o.id == l.id || o.name == l.name), "{}", l.name); assert!(i < 2 || (l.group as usize) < GROUPS.len()); assert!(l.curve[2] > l.curve[1] && l.curve[3] > 0.); } for g in 0..GROUPS.len() as u8 { assert!(LOOKS.iter().filter(|l| l.group == g).count() >= 6); } }
    #[test]
    fn learns_the_cast() { let warm = image::RgbaImage::from_fn(64, 64, |x, y| { let v = ((x + y) * 2) as u8; image::Rgba([v.saturating_add(20), v, v.saturating_sub(20), 255]) }); let v = learn(&warm); assert!(v[7] > 0. && v[9] < 0., "{v:?}"); assert!(v.iter().all(|x| x.is_finite())); let grey = image::RgbaImage::from_pixel(9, 9, image::Rgba([128, 128, 128, 255])); assert!(learn(&grey).iter().all(|x| x.is_finite())); }
}

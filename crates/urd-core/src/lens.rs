//! Объективы: характер стекла числами. Названия принадлежат их владельцам; проект с ними не связан, это имитации.

pub struct Lens {
    pub id: &'static str, pub name: &'static str, pub note: &'static str,
    /// самая широкая диафрагма
    pub f: f32,
    /// размер кружка размытия
    pub blur: f32,
    /// насколько оправа срезает кружок к краям: отсюда вихрь
    pub cat: f32,
    /// ободок: больше нуля пузырь, меньше нуля сливки
    pub rim: f32,
    pub blades: f32, pub glow: f32,
    /// тёмные углы, ступеней
    pub vig: f32,
    pub ca: f32, pub soft: f32, pub tint: [f32; 3], pub veil: f32, pub con: f32, pub sat: f32,
    /// мелкий контраст
    pub mic: f32,
    /// кривизна поля: края размыты сильнее середины
    pub bend: f32,
}

pub static LENSES: [Lens; 22] = [
    Lens { id: "plain", name: "Без характера", note: "только глубина, стекло ничего не добавляет", f: 1.4, blur: 0.9, cat: 0., rim: 0., blades: 9., glow: 0., vig: 0., ca: 0., soft: 0., tint: [1.; 3], veil: 0., con: 1., sat: 1., mic: 0., bend: 0. },
    Lens { id: "summicron", name: "Summicron 50/2", note: "ясный, звонкий, с характером в полутонах", f: 2., blur: 0.62, cat: 0.3, rim: 0.1, blades: 10., glow: 0.1, vig: 1.2, ca: 0.15, soft: 0.1, tint: [1.005, 1., 0.995], veil: 0., con: 1.1, sat: 1.02, mic: 0.26, bend: 0. },
    Lens { id: "lux35", name: "Summilux 35/1.4", note: "король сияния: света текут, тени держат", f: 1.4, blur: 0.6, cat: 0.62, rim: 0.35, blades: 10., glow: 1.05, vig: 2.4, ca: 0.55, soft: 0.75, tint: [1.02, 1., 0.97], veil: 0.035, con: 0.96, sat: 1.03, mic: 0.06, bend: 0.3 },
    Lens { id: "summilux", name: "Summilux 50/1.4", note: "живой объём, лёгкий ореол", f: 1.4, blur: 0.85, cat: 0.46, rim: 0.12, blades: 12., glow: 0.5, vig: 1.8, ca: 0.3, soft: 0.3, tint: [1.015, 1., 0.98], veil: 0.015, con: 1.05, sat: 1.04, mic: 0.16, bend: 0.1 },
    Lens { id: "noctilux", name: "Noctilux 50/0.95", note: "ночь тает, края уходят во тьму", f: 0.95, blur: 1.25, cat: 0.72, rim: -0.05, blades: 11., glow: 0.62, vig: 3.2, ca: 0.6, soft: 0.45, tint: [1.01, 0.995, 1.], veil: 0.015, con: 1.06, sat: 1.06, mic: 0.1, bend: 0.18 },
    Lens { id: "thambar", name: "Thambar 90/2.2", note: "портрет 1935-го: резкое внутри мягкого", f: 2.2, blur: 0.95, cat: 0.2, rim: -0.4, blades: 20., glow: 2.1, vig: 0.9, ca: 0.2, soft: 0.9, tint: [1.02, 1., 0.97], veil: 0.07, con: 0.84, sat: 0.9, mic: -0.18, bend: 0. },
    Lens { id: "planar80", name: "Planar 80/2.8", note: "пластично и ровно, глубокий цвет", f: 2.8, blur: 0.8, cat: 0.2, rim: 0.1, blades: 5., glow: 0.06, vig: 0.7, ca: 0.05, soft: 0.05, tint: [1., 1., 1.005], veil: 0., con: 1.12, sat: 1.1, mic: 0.3, bend: 0. },
    Lens { id: "planar110", name: "Planar 110/2", note: "лицо выходит из кадра, фон как масло", f: 2., blur: 1.3, cat: 0.34, rim: -0.1, blades: 5., glow: 0.22, vig: 1.2, ca: 0.15, soft: 0.1, tint: [1.01, 1., 0.99], veil: 0., con: 1.07, sat: 1.08, mic: 0.22, bend: 0. },
    Lens { id: "sonnar150", name: "Sonnar 150/4", note: "парадный портрет, сливочный фон", f: 4., blur: 1.05, cat: 0.12, rim: -0.45, blades: 5., glow: 0.05, vig: 0.5, ca: 0.05, soft: 0.03, tint: [1.01, 1., 0.985], veil: 0., con: 1.1, sat: 1.06, mic: 0.24, bend: 0. },
    Lens { id: "distagon50", name: "Distagon 50/4", note: "простор и сухая чёткость", f: 4., blur: 0.3, cat: 0.25, rim: 0.15, blades: 5., glow: 0.03, vig: 1.4, ca: 0.25, soft: 0.18, tint: [0.995, 1., 1.015], veil: 0., con: 1.18, sat: 1.12, mic: 0.4, bend: 0. },
    Lens { id: "nikkor", name: "Nikkor 105/2.5", note: "репортажный портрет, без лишних слов", f: 2.5, blur: 1., cat: 0.18, rim: -0.35, blades: 7., glow: 0.06, vig: 0.8, ca: 0.1, soft: 0.05, tint: [1., 1., 0.99], veil: 0., con: 1.14, sat: 1.04, mic: 0.28, bend: 0. },
    Lens { id: "noct", name: "Noct-Nikkor 58/1.2", note: "для огней в темноте, чистые точки", f: 1.2, blur: 1.05, cat: 0.5, rim: -0.15, blades: 7., glow: 0.35, vig: 1.7, ca: 0.15, soft: 0.15, tint: [0.99, 1., 1.02], veil: 0.005, con: 1.1, sat: 1.04, mic: 0.14, bend: 0. },
    Lens { id: "dream", name: "Dream 50/0.95", note: "сон наяву, всё в вуали", f: 0.95, blur: 1.25, cat: 0.78, rim: 0.3, blades: 10., glow: 1.7, vig: 2.8, ca: 0.9, soft: 0.9, tint: [1.02, 1., 0.96], veil: 0.1, con: 0.82, sat: 0.94, mic: -0.1, bend: 0.35 },
    Lens { id: "fd85", name: "FD 85/1.2 L", note: "тёплая кожа, огромные мягкие круги", f: 1.2, blur: 1.3, cat: 0.52, rim: -0.2, blades: 8., glow: 0.28, vig: 1.4, ca: 0.12, soft: 0.1, tint: [1.035, 1., 0.955], veil: 0., con: 1.04, sat: 1.07, mic: 0.1, bend: 0. },
    Lens { id: "takumar", name: "Takumar 50/1.4", note: "янтарь старого стекла", f: 1.4, blur: 0.85, cat: 0.4, rim: 0.18, blades: 8., glow: 0.4, vig: 1.5, ca: 0.3, soft: 0.3, tint: [1.09, 1.01, 0.78], veil: 0.03, con: 0.98, sat: 1.02, mic: 0.08, bend: 0.05 },
    Lens { id: "rokkor", name: "Rokkor 58/1.2", note: "пузыри с ободком, мягкий цвет", f: 1.2, blur: 1.1, cat: 0.5, rim: 0.95, blades: 8., glow: 0.5, vig: 1.8, ca: 0.4, soft: 0.4, tint: [1.03, 1., 0.95], veil: 0.02, con: 0.96, sat: 1.05, mic: 0.04, bend: 0.08 },
    Lens { id: "zuiko", name: "Zuiko 50/1.2", note: "прохладный, тонкий, чуть звенит", f: 1.2, blur: 1., cat: 0.44, rim: 0.35, blades: 8., glow: 0.35, vig: 1.6, ca: 0.3, soft: 0.25, tint: [0.965, 1., 1.045], veil: 0.01, con: 1.06, sat: 0.98, mic: 0.18, bend: 0.05 },
    Lens { id: "sekor", name: "Sekor 110/2.8", note: "студия и обложки: гладко и дорого", f: 2.8, blur: 1.15, cat: 0.16, rim: -0.25, blades: 6., glow: 0.12, vig: 0.6, ca: 0.05, soft: 0.03, tint: [1.015, 1., 0.985], veil: 0., con: 1.03, sat: 1.05, mic: 0.18, bend: 0. },
    Lens { id: "helios", name: "Гелиос-44 58/2", note: "фон закручивается вокруг лица", f: 2., blur: 0.95, cat: 1.15, rim: 0.55, blades: 8., glow: 0.28, vig: 1.7, ca: 0.4, soft: 0.55, tint: [1.03, 1.01, 0.92], veil: 0.03, con: 0.97, sat: 1.02, mic: 0.04, bend: 0.45 },
    Lens { id: "helios40", name: "Гелиос-40 85/1.5", note: "вихрь покрупнее, с оливковой тенью", f: 1.5, blur: 1.35, cat: 1.3, rim: 0.7, blades: 10., glow: 0.55, vig: 2., ca: 0.5, soft: 0.7, tint: [1.02, 1.02, 0.9], veil: 0.045, con: 0.93, sat: 0.98, mic: 0., bend: 0.6 },
    Lens { id: "trioplan", name: "Trioplan 100/2.8", note: "мыльные пузыри вместо фона", f: 2.8, blur: 1.25, cat: 0.28, rim: 2.4, blades: 15., glow: 0.6, vig: 0.9, ca: 0.3, soft: 0.5, tint: [1.02, 1., 0.95], veil: 0.04, con: 0.92, sat: 1.04, mic: 0., bend: 0.15 },
    Lens { id: "petzval", name: "Петцваль 85/2.2", note: "латунь, 1840: резкий центр, вихрь по краям", f: 2.2, blur: 1.05, cat: 1.35, rim: 0.3, blades: 12., glow: 0.5, vig: 2.6, ca: 0.5, soft: 1.1, tint: [1.05, 1.01, 0.86], veil: 0.05, con: 0.92, sat: 0.9, mic: 0., bend: 1.15 },
];

impl Lens {
    /// Диафрагма при открытости от 0 до 1
    pub fn stop(&self, open: f32) -> f32 { let deep = 16f32.max(self.f); deep * (self.f / deep).powf(open) }
}

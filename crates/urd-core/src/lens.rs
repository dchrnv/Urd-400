//! Старые стёкла: характер объектива числами. Фон они не размывают: действуют на весь кадр разом, вырезать ничего не нужно. Названия принадлежат их владельцам; проект с ними не связан, это имитации.

pub struct Lens {
    pub id: &'static str, pub name: &'static str, pub note: &'static str,
    pub glow: f32,
    /// тёмные углы, ступеней
    pub vig: f32,
    pub ca: f32, pub soft: f32, pub tint: [f32; 3], pub veil: f32, pub con: f32, pub sat: f32,
    /// мелкий контраст
    pub mic: f32,
    /// насколько тают края
    pub bend: f32,
    /// мягкость по всему кадру, ровная
    pub even: f32,
    pub iris: Iris,
}

/// Диафрагма. Лучи и грани берутся отсюда: у круглого отверстия их нет
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Iris {
    /// самое широкое отверстие; 0: не меняется
    pub f: f32,
    /// лепестков; 0: отверстие круглое
    pub blades: u8,
    /// отблески между линзами: цепочка граней от огня через середину кадра
    pub ghost: f32,
    /// цилиндрическая линза: огонь вытянут в голубую черту
    pub streak: f32,
}
const fn iris(f: f32, blades: u8, ghost: f32, streak: f32) -> Iris { Iris { f, blades, ghost, streak } }
const EMPTY: Iris = iris(2., 0, 0., 0.);
impl Iris {
    /// Число диафрагмы при открытости от 0 до 1
    pub fn stop(&self, open: f32) -> f32 { let deep = 16f32.max(self.f); deep * (self.f / deep).powf(open) }
    /// Тянутся ли от огней лучи
    pub fn sharp(&self) -> bool { self.blades > 0 || self.streak > 0. }
}

pub static LENSES: [Lens; 29] = [
    Lens { id: "plain", name: "Без характера", note: "только глубина, стекло ничего не добавляет", glow: 0., vig: 0., ca: 0., soft: 0., tint: [1.; 3], veil: 0., con: 1., sat: 1., mic: 0., bend: 0., even: 0.0, iris: EMPTY },
    Lens { id: "summicron", name: "Summicron 50/2", note: "ясный, звонкий, с характером в полутонах", glow: 0.1, vig: 1.2, ca: 0.15, soft: 0.1, tint: [1.005, 1., 0.995], veil: 0., con: 1.1, sat: 1.02, mic: 0.26, bend: 0., even: 0.0, iris: EMPTY },
    Lens { id: "lux35", name: "Сияющее", note: "света текут; десять лепестков, лучи тонкие", glow: 1.5, vig: 2.4, ca: 0.55, soft: 0.75, tint: [1.02, 1., 0.97], veil: 0.035, con: 0.96, sat: 1.03, mic: 0.06, bend: 0.35, even: 0.0, iris: iris(1.4, 10, 0.5, 0.0) },
    Lens { id: "summilux", name: "Summilux 50/1.4", note: "живой объём, лёгкий ореол", glow: 0.5, vig: 1.8, ca: 0.3, soft: 0.3, tint: [1.015, 1., 0.98], veil: 0.015, con: 1.05, sat: 1.04, mic: 0.16, bend: 0.1, even: 0.0, iris: EMPTY },
    Lens { id: "noctilux", name: "Noctilux 50/0.95", note: "ночь тает, края уходят во тьму", glow: 0.62, vig: 3.2, ca: 0.6, soft: 0.45, tint: [1.01, 0.995, 1.], veil: 0.015, con: 1.06, sat: 1.06, mic: 0.1, bend: 0.18, even: 0.0, iris: EMPTY },
    Lens { id: "thambar", name: "Портретное", note: "1935: резкое внутри мягкого", glow: 2.4, vig: 0.9, ca: 0.2, soft: 0.9, tint: [1.02, 1., 0.97], veil: 0.07, con: 0.84, sat: 0.9, mic: -0.18, bend: 0., even: 0.15, iris: iris(2.2, 0, 0.0, 0.0) },
    Lens { id: "planar80", name: "Planar 80/2.8", note: "пластично и ровно, глубокий цвет", glow: 0.06, vig: 0.7, ca: 0.05, soft: 0.05, tint: [1., 1., 1.005], veil: 0., con: 1.12, sat: 1.1, mic: 0.3, bend: 0., even: 0.0, iris: EMPTY },
    Lens { id: "planar110", name: "Planar 110/2", note: "лицо выходит из кадра, фон как масло", glow: 0.22, vig: 1.2, ca: 0.15, soft: 0.1, tint: [1.01, 1., 0.99], veil: 0., con: 1.07, sat: 1.08, mic: 0.22, bend: 0., even: 0.0, iris: EMPTY },
    Lens { id: "sonnar150", name: "Sonnar 150/4", note: "парадный портрет, сливочный фон", glow: 0.05, vig: 0.5, ca: 0.05, soft: 0.03, tint: [1.01, 1., 0.985], veil: 0., con: 1.1, sat: 1.06, mic: 0.24, bend: 0., even: 0.0, iris: EMPTY },
    Lens { id: "distagon50", name: "Distagon 50/4", note: "простор и сухая чёткость", glow: 0.03, vig: 1.4, ca: 0.25, soft: 0.18, tint: [0.995, 1., 1.015], veil: 0., con: 1.18, sat: 1.12, mic: 0.4, bend: 0., even: 0.0, iris: EMPTY },
    Lens { id: "nikkor", name: "Nikkor 105/2.5", note: "репортажный портрет, без лишних слов", glow: 0.06, vig: 0.8, ca: 0.1, soft: 0.05, tint: [1., 1., 0.99], veil: 0., con: 1.14, sat: 1.04, mic: 0.28, bend: 0., even: 0.0, iris: EMPTY },
    Lens { id: "noct", name: "Noct-Nikkor 58/1.2", note: "для огней в темноте, чистые точки", glow: 0.35, vig: 1.7, ca: 0.15, soft: 0.15, tint: [0.99, 1., 1.02], veil: 0.005, con: 1.1, sat: 1.04, mic: 0.14, bend: 0., even: 0.0, iris: EMPTY },
    Lens { id: "dream", name: "Сон", note: "всё в вуали; прикроешь, и на огнях десять лучей", glow: 1.7, vig: 2.8, ca: 0.9, soft: 0.9, tint: [1.02, 1., 0.96], veil: 0.1, con: 0.82, sat: 0.94, mic: -0.1, bend: 0.6, even: 0.25, iris: iris(0.95, 10, 0.7, 0.0) },
    Lens { id: "fd85", name: "FD 85/1.2 L", note: "тёплая кожа, огромные мягкие круги", glow: 0.28, vig: 1.4, ca: 0.12, soft: 0.1, tint: [1.035, 1., 0.955], veil: 0., con: 1.04, sat: 1.07, mic: 0.1, bend: 0., even: 0.0, iris: EMPTY },
    Lens { id: "takumar", name: "Янтарное", note: "пожелтело от времени; восемь лепестков", glow: 0.4, vig: 1.5, ca: 0.3, soft: 0.3, tint: [1.09, 1.01, 0.78], veil: 0.03, con: 0.98, sat: 1.02, mic: 0.08, bend: 0.05, even: 0.0, iris: iris(1.4, 8, 0.9, 0.0) },
    Lens { id: "rokkor", name: "Rokkor 58/1.2", note: "пузыри с ободком, мягкий цвет", glow: 0.5, vig: 1.8, ca: 0.4, soft: 0.4, tint: [1.03, 1., 0.95], veil: 0.02, con: 0.96, sat: 1.05, mic: 0.04, bend: 0.08, even: 0.0, iris: EMPTY },
    Lens { id: "zuiko", name: "Zuiko 50/1.2", note: "прохладный, тонкий, чуть звенит", glow: 0.35, vig: 1.6, ca: 0.3, soft: 0.25, tint: [0.965, 1., 1.045], veil: 0.01, con: 1.06, sat: 0.98, mic: 0.18, bend: 0.05, even: 0.0, iris: EMPTY },
    Lens { id: "sekor", name: "Sekor 110/2.8", note: "студия и обложки: гладко и дорого", glow: 0.12, vig: 0.6, ca: 0.05, soft: 0.03, tint: [1.015, 1., 0.985], veil: 0., con: 1.03, sat: 1.05, mic: 0.18, bend: 0., even: 0.0, iris: EMPTY },
    Lens { id: "helios", name: "Гелиос-44 58/2", note: "фон закручивается вокруг лица", glow: 0.28, vig: 1.7, ca: 0.4, soft: 0.55, tint: [1.03, 1.01, 0.92], veil: 0.03, con: 0.97, sat: 1.02, mic: 0.04, bend: 0.45, even: 0.0, iris: EMPTY },
    Lens { id: "helios40", name: "Гелиос-40 85/1.5", note: "вихрь покрупнее, с оливковой тенью", glow: 0.55, vig: 2., ca: 0.5, soft: 0.7, tint: [1.02, 1.02, 0.9], veil: 0.045, con: 0.93, sat: 0.98, mic: 0., bend: 0.6, even: 0.0, iris: EMPTY },
    Lens { id: "trioplan", name: "Trioplan 100/2.8", note: "мыльные пузыри вместо фона", glow: 0.6, vig: 0.9, ca: 0.3, soft: 0.5, tint: [1.02, 1., 0.95], veil: 0.04, con: 0.92, sat: 1.04, mic: 0., bend: 0.15, even: 0.0, iris: EMPTY },
    Lens { id: "petzval", name: "Латунное 1840", note: "середина резкая, края тают", glow: 0.5, vig: 2.6, ca: 0.5, soft: 1.1, tint: [1.05, 1.01, 0.86], veil: 0.05, con: 0.92, sat: 0.9, mic: 0., bend: 1.3, even: 0.0, iris: iris(2.2, 0, 0.0, 0.0) },
    Lens { id: "modern50", name: "Полтинник", note: "ровно и резко до самых углов", glow: 0.04, vig: 1.1, ca: 0.03, soft: 0., tint: [1.; 3], veil: 0., con: 1.12, sat: 1.06, mic: 0.34, bend: 0., even: 0.0, iris: EMPTY },
    Lens { id: "modern85", name: "Портретник", note: "гладкий фон, ни одной ошибки", glow: 0.05, vig: 1.0, ca: 0.02, soft: 0., tint: [1.; 3], veil: 0., con: 1.08, sat: 1.05, mic: 0.26, bend: 0., even: 0.0, iris: EMPTY },
    Lens { id: "pinhole", name: "Стеноп", note: "дырочка в картоне: всё одинаково мягко", glow: 0.1, vig: 3.6, ca: 0., soft: 0.4, tint: [1.02, 1., 0.97], veil: 0.02, con: 0.96, sat: 0.94, mic: -0.1, bend: 0., even: 1.0, iris: iris(0.0, 0, 0.0, 0.0) },
    Lens { id: "monocle", name: "Монокль", note: "одна линза: светлое оплывает, края тают", glow: 2.3, vig: 1.3, ca: 1.5, soft: 2., tint: [1.03, 1., 0.94], veil: 0.08, con: 0.82, sat: 0.88, mic: -0.3, bend: 1.3, even: 0.3, iris: iris(4.0, 0, 0.0, 0.0) },
    Lens { id: "imagon", name: "С решёткой", note: "резкая сердцевина в ореоле", glow: 2.0, vig: 0.6, ca: 0.3, soft: 0.8, tint: [1.01, 1., 0.98], veil: 0.05, con: 0.88, sat: 0.94, mic: -0.1, bend: 0., even: 0.22, iris: iris(5.8, 0, 0.0, 0.0) },
    Lens { id: "six", name: "Шестигранное", note: "шесть лепестков: шесть лучей и шестигранники против света", glow: 0.35, vig: 1.1, ca: 0.25, soft: 0.25, tint: [1.025, 1., 0.965], veil: 0.03, con: 1.04, sat: 1.03, mic: 0.14, bend: 0.05, even: 0.0, iris: iris(2., 6, 1.25, 0.) },
    Lens { id: "cine", name: "Киношное", note: "сжимает кадр по ширине: огни тянутся голубой чертой", glow: 0.45, vig: 1.3, ca: 0.45, soft: 0.45, tint: [0.985, 1., 1.03], veil: 0.02, con: 1.05, sat: 1.02, mic: 0.08, bend: 0.25, even: 0.0, iris: iris(2., 0, 0., 1.) },
];

/// Стёкла, которые стоят в окне. Остальные различались тонко и нужны только старым записям, где они уже выбраны
pub const GLASS: [&str; 10] = ["six", "takumar", "lux35", "cine", "thambar", "imagon", "dream", "petzval", "monocle", "pinhole"];

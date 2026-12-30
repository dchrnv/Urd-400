//! Кадр: какая часть плёнки попадает на бумагу и как она повёрнута. Плёнка при этом остаётся целой, меняется только окно, через которое на неё смотрят.

/// `c` и `s`: середина и размер окна в долях снимка, уже повёрнутого четвертями и выправленного; `turn`: горизонт в градусах, по часовой;
/// `slant`: наклон листа под увеличителем, поперёк и вдоль, от -1 до 1. Он сводит разбежавшиеся стены обратно
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cut { pub c: [f32; 2], pub s: [f32; 2], pub turn: f32, pub quarter: u8, pub flip: bool, pub slant: [f32; 2] }
impl Default for Cut { fn default() -> Self { Cut { c: [0.5; 2], s: [1.; 2], turn: 0., quarter: 0, flip: false, slant: [0.; 2] } } }
/// насколько край снимка приближается при полном наклоне
const STEEP: f32 = 0.35;

/// Окно на плёнке в микронах: точка окна `d` (от его середины) лежит на плёнке в `c + m·d / (1 + p·d)`
#[derive(Clone, Copy, Debug)]
pub struct Window { pub c: [f32; 2], pub m: [f32; 4], pub p: [f32; 2], pub s: [f32; 2], film: [f32; 2] }

fn mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] { [a[0] * b[0] + a[1] * b[2], a[0] * b[1] + a[1] * b[3], a[2] * b[0] + a[3] * b[2], a[2] * b[1] + a[3] * b[3]] }
fn put(m: [f32; 4], d: [f32; 2]) -> [f32; 2] { [m[0] * d[0] + m[1] * d[1], m[2] * d[0] + m[3] * d[1]] }
fn dot(a: [f32; 2], b: [f32; 2]) -> f32 { a[0] * b[0] + a[1] * b[1] }
const CORNERS: [[f32; 2]; 4] = [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]];

impl Window {
    /// То же самое отображение, но отсчёт идёт от точки `d`
    fn aim(self, d: [f32; 2]) -> Self { let w = 1. + dot(self.p, d); let (o, p, m) = (put(self.m, d), self.p.map(|v| v / w), self.m); Self { c: [self.c[0] + o[0] / w, self.c[1] + o[1] / w], m: [(m[0] - o[0] * p[0]) / w, (m[1] - o[0] * p[1]) / w, (m[2] - o[1] * p[0]) / w, (m[3] - o[1] * p[1]) / w], p, ..self } }
    /// Окно с отсчётом от места на листе (доли окна)
    pub fn at(&self, u: [f32; 2]) -> Self { self.aim([(u[0] - 0.5) * self.s[0], (u[1] - 0.5) * self.s[1]]) }
    /// Обратный поворот: с плёнки на лист, до деления на перспективу
    pub fn back(&self) -> [f32; 4] { let m = self.m; let d = m[0] * m[3] - m[1] * m[2]; [m[3] / d, -m[1] / d, -m[2] / d, m[0] / d] }
    /// Место на листе (доли окна) -> место на плёнке (доли снимка)
    pub fn film(&self, u: [f32; 2]) -> [f32; 2] { let c = self.at(u).c; [c[0] / self.film[0], c[1] / self.film[1]] }
    pub fn sheet(&self, f: [f32; 2]) -> [f32; 2] { let d = put(self.back(), [f[0] * self.film[0] - self.c[0], f[1] * self.film[1] - self.c[1]]); let w = 1. - dot(self.p, d); [d[0] / w / self.s[0] + 0.5, d[1] / w / self.s[1] + 0.5] }
}

impl Cut {
    /// Размер снимка после поворота четвертями
    pub fn laid(&self, film: [f32; 2]) -> [f32; 2] { if self.quarter % 2 == 1 { [film[1], film[0]] } else { film } }
    fn lean(&self) -> [f32; 4] { let (s, c) = self.turn.to_radians().sin_cos(); [c, s, -s, c] }
    /// Поворот четвертями и зеркало: с лежащего снимка на плёнку
    pub fn laying(&self) -> [f32; 4] { let q = match self.quarter % 4 { 0 => [1., 0., 0., 1.], 1 => [0., 1., -1., 0.], 2 => [-1., 0., 0., -1.], _ => [0., -1., 1., 0.] }; if self.flip { mul(q, [-1., 0., 0., 1.]) } else { q } }
    fn off(&self, film: [f32; 2]) -> [f32; 2] { let o = self.laid(film); [(self.c[0] - 0.5) * o[0], (self.c[1] - 0.5) * o[1]] }
    fn steep(&self, film: [f32; 2]) -> [f32; 2] { let o = self.laid(film); [self.slant[0] * STEEP * 2. / o[0], self.slant[1] * STEEP * 2. / o[1]] }

    pub fn window(&self, film: [f32; 2]) -> Window {
        let (a, o, r) = (self.laying(), self.laid(film), self.lean()); let w = Window { c: [film[0] / 2., film[1] / 2.], m: a, p: self.steep(film), s: [self.s[0] * o[0], self.s[1] * o[1]], film }.aim(self.off(film));
        Window { m: mul(w.m, r), p: put([r[0], r[2], r[1], r[3]], w.p), ..w }
    }
    /// Окно, в котором снимок виден весь, и середина кадра внутри него (от середины окна, мкм)
    pub fn whole(&self, film: [f32; 2]) -> (Window, [f32; 2]) {
        let w = self.window(film); let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for u in CORNERS { let d = w.sheet([u[0] + 0.5, u[1] + 0.5]); for i in 0..2 { let v = (d[i] - 0.5) * w.s[i]; lo[i] = lo[i].min(v); hi[i] = hi[i].max(v); } }
        let mid = [(lo[0] + hi[0]) / 2., (lo[1] + hi[1]) / 2.]; (Window { s: [hi[0] - lo[0], hi[1] - lo[1]], ..w.aim(mid) }, [-mid[0], -mid[1]])
    }
    /// Во сколько раз можно растянуть кадр, не выходя за снимок; больше двух не ищет
    pub fn slack(&self, film: [f32; 2]) -> f32 {
        let (o, off, r, p) = (self.laid(film), self.off(film), self.lean(), self.steep(film));
        let inside = |k: f32| CORNERS.iter().all(|u| { let e = put(r, [u[0] * self.s[0] * o[0] * k, u[1] * self.s[1] * o[1] * k]); let e = [e[0] + off[0], e[1] + off[1]]; let w = 1. + dot(p, e); w > 0.05 && (0..2).all(|i| (e[i] / w).abs() <= o[i] / 2. * 1.00001) });
        if !inside(0.) { return 0.; } let (mut a, mut b) = (0., 2.); if inside(b) { return b; } if inside(1.) { a = 1.; } else { b = 1.; } for _ in 0..18 { let m = (a + b) / 2.; if inside(m) { a = m; } else { b = m; } } a
    }
    pub fn fits(&self, film: [f32; 2]) -> bool { self.slack(film) > 0.9995 }
    /// Уменьшает кадр, пока он не поместится
    pub fn tidy(&mut self, film: [f32; 2]) { let k = self.slack(film); if k < 1. { self.s = self.s.map(|v| v * k); } }
    /// Сперва подвигает кадр туда, где просторнее, и только потом уменьшает
    pub fn nest(&mut self, film: [f32; 2]) {
        let mut k = self.slack(film); let mut step = 0.08; while k < 1. && step > 0.001 { let best = [[step, 0.], [-step, 0.], [0., step], [0., -step]].map(|d| { let t = Cut { c: [self.c[0] + d[0], self.c[1] + d[1]], ..*self }; (t.slack(film), t) }).into_iter().max_by(|a, b| a.0.total_cmp(&b.0)); match best { Some((n, t)) if n > k + 1e-4 => { k = n; *self = t; } _ => step /= 2. } } self.tidy(film);
    }
    /// Сдвигает кадр на `d` микрон в его собственных осях
    pub fn shift(&mut self, d: [f32; 2], film: [f32; 2]) { let o = self.laid(film); let e = put(self.lean(), d); self.c = [self.c[0] + e[0] / o[0], self.c[1] + e[1] / o[1]]; }
    /// Четверть оборота по часовой: кадр поворачивается вместе со снимком
    pub fn quarter_on(&mut self) { self.quarter = (self.quarter + if self.flip { 3 } else { 1 }) % 4; self.c = [1. - self.c[1], self.c[0]]; self.s = [self.s[1], self.s[0]]; self.slant = [-self.slant[1], self.slant[0]]; }
    pub fn quarter_back(&mut self) { for _ in 0..3 { self.quarter_on(); } }
    pub fn mirror(&mut self) { self.flip = !self.flip; self.c[0] = 1. - self.c[0]; self.turn = -self.turn; self.slant[0] = -self.slant[0]; }
    /// Вверх ногами, но без поворота: отражение сверху вниз
    pub fn mirror_down(&mut self) { self.mirror(); self.quarter_on(); self.quarter_on(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    const F: [f32; 2] = [36000., 24000.];
    fn near(a: [f32; 2], b: [f32; 2]) { assert!((a[0] - b[0]).abs() < 1e-3 && (a[1] - b[1]).abs() < 1e-3, "{a:?} {b:?}"); }
    #[test]
    fn corners_go_where_expected() {
        let mut c = Cut::default(); near(c.window(F).film([0., 0.]), [0., 0.]); c.quarter_on(); let w = c.window(F); assert_eq!(w.s, [24000., 36000.]);
        // после четверти по часовой наверху слева стоит бывший нижний левый угол
        near(w.film([0., 0.]), [0., 1.]); near(w.film([1., 0.]), [0., 0.]); c.mirror(); near(c.window(F).film([0., 0.]), [0., 0.]); c.quarter_on(); near(c.window(F).film([0., 0.]), [1., 0.]);
        let c = Cut { c: [0.4, 0.6], s: [0.3, 0.2], turn: 11., quarter: 3, flip: true, slant: [0.4, -0.7] }; let w = c.window(F); near(w.sheet(w.film([0.2, 0.9])), [0.2, 0.9]);
    }
    #[test]
    fn leaning_frame_stays_inside() {
        let mut c = Cut { turn: 10., ..Cut::default() }; assert!(!c.fits(F)); c.tidy(F); assert!(c.fits(F) && c.s[0] > 0.7); c.slant = [0.5, -0.8]; c.s = [1.; 2]; c.nest(F); assert!(c.fits(F) && c.s[0] > 0.45, "{c:?}"); for u in [[0., 0.], [1., 0.], [1., 1.], [0., 1.]] { let f = c.window(F).film(u); assert!(f.iter().all(|v| (-1e-3..1.001).contains(v)), "{f:?}"); }
        let c = Cut { c: [0.3, 0.7], ..c }; let (w, mid) = c.whole(F); let u = [0.5 + mid[0] / w.s[0], 0.5 + mid[1] / w.s[1]]; near(w.film(u), c.window(F).film([0.5, 0.5]));
    }
    #[test]
    fn mirrors_and_turns_agree() {
        let c = Cut { c: [0.45, 0.6], s: [0.3, 0.2], turn: 7., quarter: 1, flip: false, slant: [0.3, 0.6] }; let look = |c: &Cut, u: [f32; 2]| c.window(F).film(u);
        let mut d = c; d.mirror_down(); near(look(&d, [0.2, 0.9]), look(&c, [0.2, 0.1])); let mut d = c; d.mirror(); near(look(&d, [0.2, 0.9]), look(&c, [0.8, 0.9])); let mut d = c; d.quarter_on(); near(look(&d, [0.2, 0.9]), look(&c, [0.9, 0.8])); d.quarter_back(); near(look(&d, [0.2, 0.9]), look(&c, [0.2, 0.9]));
    }
}

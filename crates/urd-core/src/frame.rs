//! Кадр: какая часть плёнки попадает на бумагу и как она повёрнута. Плёнка при этом остаётся целой, меняется только окно, через которое на неё смотрят.

/// `c` и `s`: середина и размер окна в долях снимка, уже повёрнутого четвертями; `turn`: горизонт в градусах, по часовой
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cut { pub c: [f32; 2], pub s: [f32; 2], pub turn: f32, pub quarter: u8, pub flip: bool }
impl Default for Cut { fn default() -> Self { Cut { c: [0.5; 2], s: [1.; 2], turn: 0., quarter: 0, flip: false } } }

/// Окно на плёнке в микронах: точка окна `d` (от его середины) лежит на плёнке в `c + m·d`
#[derive(Clone, Copy, Debug)]
pub struct Window { pub c: [f32; 2], pub m: [f32; 4], pub s: [f32; 2], film: [f32; 2] }

fn mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] { [a[0] * b[0] + a[1] * b[2], a[0] * b[1] + a[1] * b[3], a[2] * b[0] + a[3] * b[2], a[2] * b[1] + a[3] * b[3]] }
fn put(m: [f32; 4], d: [f32; 2]) -> [f32; 2] { [m[0] * d[0] + m[1] * d[1], m[2] * d[0] + m[3] * d[1]] }

impl Window {
    /// Место на листе (доли окна) -> место на плёнке (доли снимка)
    pub fn film(&self, u: [f32; 2]) -> [f32; 2] { let d = put(self.m, [(u[0] - 0.5) * self.s[0], (u[1] - 0.5) * self.s[1]]); [(self.c[0] + d[0]) / self.film[0], (self.c[1] + d[1]) / self.film[1]] }
    pub fn sheet(&self, f: [f32; 2]) -> [f32; 2] { let e = [f[0] * self.film[0] - self.c[0], f[1] * self.film[1] - self.c[1]]; let m = self.m; [(m[0] * e[0] + m[2] * e[1]) / self.s[0] + 0.5, (m[1] * e[0] + m[3] * e[1]) / self.s[1] + 0.5] }
}

impl Cut {
    /// Размер снимка после поворота четвертями
    pub fn laid(&self, film: [f32; 2]) -> [f32; 2] { if self.quarter % 2 == 1 { [film[1], film[0]] } else { film } }
    fn lean(&self) -> [f32; 4] { let (s, c) = self.turn.to_radians().sin_cos(); [c, s, -s, c] }
    fn laying(&self) -> [f32; 4] { let q = match self.quarter % 4 { 0 => [1., 0., 0., 1.], 1 => [0., 1., -1., 0.], 2 => [-1., 0., 0., -1.], _ => [0., -1., 1., 0.] }; if self.flip { mul(q, [-1., 0., 0., 1.]) } else { q } }
    fn off(&self, film: [f32; 2]) -> [f32; 2] { let o = self.laid(film); [(self.c[0] - 0.5) * o[0], (self.c[1] - 0.5) * o[1]] }

    pub fn window(&self, film: [f32; 2]) -> Window { let a = self.laying(); let o = self.laid(film); let c = put(a, self.off(film)); Window { c: [film[0] / 2. + c[0], film[1] / 2. + c[1]], m: mul(a, self.lean()), s: [self.s[0] * o[0], self.s[1] * o[1]], film } }
    /// Окно, в котором снимок виден весь, и середина кадра внутри него (от середины окна, мкм)
    pub fn whole(&self, film: [f32; 2]) -> (Window, [f32; 2]) {
        let (o, off, r) = (self.laid(film), self.off(film), self.lean()); let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for (x, y) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] { let e = [x * o[0] - off[0], y * o[1] - off[1]]; let d = [r[0] * e[0] + r[2] * e[1], r[1] * e[0] + r[3] * e[1]]; for i in 0..2 { lo[i] = lo[i].min(d[i]); hi[i] = hi[i].max(d[i]); } }
        let w = self.window(film); let mid = [(lo[0] + hi[0]) / 2., (lo[1] + hi[1]) / 2.]; let c = put(w.m, mid); (Window { c: [w.c[0] + c[0], w.c[1] + c[1]], s: [hi[0] - lo[0], hi[1] - lo[1]], ..w }, [-mid[0], -mid[1]])
    }
    /// Во сколько раз можно растянуть кадр, не выходя за снимок
    pub fn slack(&self, film: [f32; 2]) -> f32 {
        let (o, off, r) = (self.laid(film), self.off(film), self.lean()); let mut k = f32::MAX;
        for (x, y) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] { let e = put(r, [x * self.s[0] * o[0], y * self.s[1] * o[1]]); for i in 0..2 { if e[i].abs() > 1e-3 { k = k.min(((o[i] / 2. - off[i] * e[i].signum()) / e[i].abs()).max(0.)); } } } k
    }
    pub fn fits(&self, film: [f32; 2]) -> bool { self.slack(film) > 0.9995 }
    /// Уменьшает кадр, пока он не поместится
    pub fn tidy(&mut self, film: [f32; 2]) { let k = self.slack(film); if k < 1. { self.s = self.s.map(|v| v * k); } }
    /// Сдвигает кадр на `d` микрон в его собственных осях
    pub fn shift(&mut self, d: [f32; 2], film: [f32; 2]) { let o = self.laid(film); let e = put(self.lean(), d); self.c = [self.c[0] + e[0] / o[0], self.c[1] + e[1] / o[1]]; }
    /// Четверть оборота по часовой: кадр поворачивается вместе со снимком
    pub fn quarter_on(&mut self) { self.quarter = (self.quarter + if self.flip { 3 } else { 1 }) % 4; self.c = [1. - self.c[1], self.c[0]]; self.s = [self.s[1], self.s[0]]; }
    pub fn mirror(&mut self) { self.flip = !self.flip; self.c[0] = 1. - self.c[0]; self.turn = -self.turn; }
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
        let c = Cut { c: [0.4, 0.6], s: [0.3, 0.2], turn: 11., quarter: 3, flip: true }; let w = c.window(F); near(w.sheet(w.film([0.2, 0.9])), [0.2, 0.9]);
    }
    #[test]
    fn leaning_frame_stays_inside() {
        let mut c = Cut { turn: 10., ..Cut::default() }; assert!(!c.fits(F)); c.tidy(F); assert!(c.fits(F) && c.s[0] > 0.7); for u in [[0., 0.], [1., 0.], [1., 1.], [0., 1.]] { let f = c.window(F).film(u); assert!(f.iter().all(|v| (-1e-3..1.001).contains(v)), "{f:?}"); }
        let (w, mid) = Cut { c: [0.3, 0.7], ..c }.whole(F); let u = [0.5 + mid[0] / w.s[0], 0.5 + mid[1] / w.s[1]]; near(w.film(u), [0.3, 0.7]);
    }
}

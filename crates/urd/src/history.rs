//! Дерево изменений одного снимка. Вернулся назад и пошёл иначе: прежняя ветка остаётся.
use urd_core::fx::{BLENDS, DIALS, Dial, FORMS, LEAK_FORM, SECTIONS, SEED, Show}; use urd_core::{mat, FILMS, LENSES, Light, PAPERS, Recipe};

#[derive(Clone)]
pub struct Node { pub recipe: Recipe, pub name: String, kind: &'static str, up: Option<usize>, down: Vec<usize>,
    /// куда ведёт «Вперёд»
    next: Option<usize>, time: f64 }
#[derive(Clone)]
pub struct History { pub nodes: Vec<Node>, pub now: usize }
/// Строка дерева: узел, его дорожка и строка, от которой он отходит
pub struct Row { pub node: usize, pub lane: usize, pub from: Option<usize> }

/// Правки одной и той же ручки подряд, быстрее этого, считаются одной
const QUICK: f64 = 0.8;
/// а пока пишут подпись, задумываются дольше
const TYPING: f64 = 6.;

impl History {
    pub fn new(recipe: Recipe) -> Self { Self { nodes: vec![Node { recipe, name: "Оригинал".into(), kind: "", up: None, down: vec![], next: None, time: 0. }], now: 0 } }
    pub fn recipe(&self) -> &Recipe { &self.nodes[self.now].recipe }

    /// Записывает то, что стало. Возвращает, появилось ли новое
    pub fn note(&mut self, r: &Recipe, time: f64) -> bool {
        let here = &self.nodes[self.now]; if here.recipe == *r { return false; }
        if here.down.is_empty() && let Some(up) = here.up && time - here.time < if here.kind == "note" { TYPING } else { QUICK } && let (kind, name) = tell(&self.nodes[up].recipe, r) && kind == here.kind {
            if self.nodes[up].recipe != *r { let n = &mut self.nodes[self.now]; n.recipe = *r; n.name = name; n.time = time; return true; }
        }
        if let Some(i) = self.nodes[self.now].down.iter().copied().find(|i| self.nodes[*i].recipe == *r) { self.go(i); return true; }
        let (kind, name) = tell(self.recipe(), r); let i = self.nodes.len(); self.nodes.push(Node { recipe: *r, name, kind, up: Some(self.now), down: vec![], next: None, time }); self.nodes[self.now].down.push(i); self.go(i); true
    }
    /// Встать на узел; дорога к нему запоминается, чтобы «Вперёд» вело туда же
    pub fn go(&mut self, i: usize) { self.now = i; let mut c = i; while let Some(u) = self.nodes[c].up { self.nodes[u].next = Some(c); c = u; } }
    pub fn back(&self) -> Option<usize> { self.nodes[self.now].up }
    pub fn forth(&self) -> Option<usize> { self.nodes[self.now].next }
    /// Лежит ли узел на дороге от оригинала к тому, где стоим
    pub fn passed(&self, i: usize) -> bool { let mut c = Some(self.now); while let Some(n) = c { if n == i { return true; } c = self.nodes[n].up; } false }
    /// Наводка и глубина посчитались позже, чем снимок открылся
    pub fn learn(&mut self, focus: [f32; 3], deep: f32) { let d = Recipe::default(); for n in &mut self.nodes { if n.recipe.focus == d.focus { n.recipe.focus = focus; } if n.recipe.deep == d.deep { n.recipe.deep = deep; } } }

    /// Узлы для записи: откуда, куда ведёт «Вперёд», рецепт
    pub fn links(&self) -> impl Iterator<Item = (Option<usize>, Option<usize>, &Recipe)> { self.nodes.iter().map(|n| (n.up, n.next, &n.recipe)) }
    /// Дерево из записи. None, если связи в ней не сходятся
    pub fn link(v: Vec<(Option<usize>, Option<usize>, Recipe)>, now: usize) -> Option<Self> {
        let mut it = v.iter(); let first = it.next()?; if first.0.is_some() || now >= v.len() { return None; } let mut t = Self::new(first.2);
        for (i, (up, _, r)) in it.enumerate() { let up = (*up)?; if up > i { return None; } let (kind, name) = tell(&t.nodes[up].recipe, r); t.nodes[up].down.push(i + 1); t.nodes.push(Node { recipe: *r, name, kind, up: Some(up), down: vec![], next: None, time: -9. }); }
        for (i, (_, next, _)) in v.iter().enumerate() { t.nodes[i].next = next.filter(|n| t.nodes[i].down.contains(n)); } t.now = now; Some(t)
    }

    /// Строки сверху вниз: последняя ветка идёт прямо, прежние отходят вправо
    pub fn rows(&self) -> Vec<Row> {
        let mut out: Vec<Row> = vec![]; let mut stack = vec![(0, 0, None)];
        while let Some((node, lane, from)) = stack.pop() { let at = out.len(); out.push(Row { node, lane, from }); let d = &self.nodes[node].down; if let Some((last, side)) = d.split_last() { stack.push((*last, lane, Some(at))); for s in side.iter().rev() { stack.push((*s, lane + 1, Some(at))); } } }
        out
    }
}

pub fn signed(v: f32, m: f32, d: usize) -> String { if v == 0. { "0".into() } else { format!("{:+.*}", d, v * m).replace('.', ",").replace('-', "−") } }
pub fn part(v: f32) -> String { format!("{:.0} %", v * 100.) }
pub fn stop(l: usize, open: f32) -> String { let s = LENSES[l].stop(open); format!("f/{}", if s < 9.95 { format!("{s:.1}").replace('.', ",") } else { format!("{s:.0}") }) }
pub fn deep(v: f32) -> &'static str { if v < 0.25 { "пейзаж" } else if v > 0.75 { "портрет" } else { "между" } }
pub fn size(v: f32) -> String { if v == 1. { "настоящий".into() } else if v < 9.95 { format!("×{v:.1}").replace('.', ",") } else { format!("×{v:.0}") } }

/// Число на ручке
pub fn value(d: &Dial, i: usize, v: f32) -> String { match d.show { Show::Signed => signed(v, 100., 0), Show::Part => part(v), Show::Degree => format!("{v:.0}°"), Show::Raw => format!("{v:.1}").replace('.', ","), Show::Choice => (if i == LEAK_FORM { FORMS.get(v as usize) } else { BLENDS.get(v as usize) }).map_or(String::new(), |s| s.to_lowercase()) } }

type Part = (&'static str, &'static str, fn(&Light) -> f32);
const LIGHT: [Part; 9] = [("warm", "Тепло", |l| l.warm), ("tint", "Оттенок", |l| l.tint), ("contrast", "Контраст", |l| l.contrast), ("high", "Света", |l| l.high), ("low", "Тени", |l| l.low), ("white", "Белые", |l| l.white), ("black", "Чёрные", |l| l.black), ("vivid", "Сочность", |l| l.vivid), ("sat", "Насыщенность", |l| l.sat)];

/// Что изменилось, словами
fn tell(a: &Recipe, b: &Recipe) -> (&'static str, String) {
    let light = |r: &Recipe| r.ev == 0. && r.cmy == [0.; 3] && r.light == Light::default() && r.fx == Default::default();
    if a.mat != b.mat && a.paper == b.paper { let (m, n) = (&a.mat, &b.mat); if m.kind != n.kind { return ("mat", if n.kind == 0 { "Без рамки".into() } else { format!("Рамка: {}", mat::KINDS[n.kind as usize].name.to_lowercase()) }); } if m.notes != n.notes { return ("note", "Подпись".into()); } if m.date != n.date { return ("date", if n.date == 0 { "Без даты".into() } else { "Дата на снимке".into() }); } if m.form != n.form { return ("form", format!("Лист {}", mat::FORMS[n.form as usize].0.to_lowercase())); } return ("mat tint", if m.tint != n.tint { "Цвет рамки".into() } else { "Рамка".into() }); }
    if a.paper != b.paper { return ("paper", PAPERS[b.paper].name.into()); }
    if a.film != b.film { return ("film", FILMS[b.film].name.into()); }
    if a.lens != b.lens { return ("lens", b.lens.map_or("Без объектива".into(), |l| LENSES[l].name.into())); }
    if !light(a) && light(b) { return ("light", "Свет без правки".into()); }
    if a.ev != b.ev { return ("ev", format!("Экспозиция {}", signed(b.ev, 1., 1))); }
    for (i, (k, n)) in [("c", "Голубой"), ("m", "Пурпурный"), ("y", "Жёлтый")].into_iter().enumerate() { if a.cmy[i] != b.cmy[i] { return (k, format!("{n} {}", signed(b.cmy[i], 100., 0))); } }
    for (k, n, f) in LIGHT { let v = f(&b.light); if f(&a.light) != v { return (k, format!("{n} {}", signed(v, 100., 0))); } }
    if let Some(i) = (0..DIALS.len()).find(|i| a.fx[*i] != b.fx[*i]) {
        let d = &DIALS[i]; if let Some(s) = SECTIONS.iter().find(|s| i >= s.2 && i < s.3 && a.fx.touched(s.2, s.3) && !b.fx.touched(s.2, s.3)) { return ("clear", format!("{}: сброс", s.1)); }
        if i == SEED { return ("seed", "Другой узор".into()); } let v = value(d, i, b.fx[i]); return (d.id, if d.group.is_empty() { format!("{} {v}", d.name) } else { format!("{}: {} {v}", d.group, d.name.to_lowercase()) });
    }
    if a.mute != b.mute { let i = (a.mute ^ b.mute).trailing_zeros(); let n = SECTIONS.iter().find(|s| s.0 == i).map_or(["Свет", "Цвет", "Цветные стёкла"][i.min(2) as usize], |s| s.1); return ("mute", format!("{n}: {}", if b.mute >> i & 1 == 1 { "погашено" } else { "включено" })); }
    if a.cut != b.cut { return if a.cut.slant != b.cut.slant && a.cut.quarter == b.cut.quarter && a.cut.flip == b.cut.flip { ("cut", "Перспектива".into()) } else if a.cut.turn != b.cut.turn && a.cut.quarter == b.cut.quarter && a.cut.flip == b.cut.flip { ("cut", format!("Горизонт {}°", signed(b.cut.turn, 1., 1))) } else { ("cut", "Кадр".into()) }; }
    if a.open != b.open { return ("open", format!("Диафрагма {}", b.lens.map_or(String::new(), |l| stop(l, b.open)))); }
    if a.mm != b.mm { return ("mm", format!("Фокусное {:.0} мм", b.mm)); }
    if a.deep != b.deep { return ("deep", format!("Глубина: {}", deep(b.deep))); }
    if a.focus != b.focus { return ("focus", "Наводка".into()); }
    if a.grain != b.grain || a.grain_size != b.grain_size { let w = if FILMS[b.film].is_mesh() { "Узор" } else { "Зерно" }; return ("size", if b.grain { format!("{w} {}", size(b.grain_size)) } else { format!("{w}: без него") }); }
    for (k, n, x, y) in [("mesh", "Проступает", a.mesh, b.mesh), ("tex", "Фактура", a.tex, b.tex), ("age", "Возраст", a.age, b.age), ("edge", "Край", a.edge, b.edge), ("tilt", "Наклон", a.tilt, b.tilt)] { if x != y { return (k, format!("{n} {}", part(y))); } }
    ("", "Правка".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn branches_stay() {
        let o = Recipe::default(); let mut h = History::new(o); let a = Recipe { film: 2, ..o }; let b = Recipe { paper: 2, ..a }; let c = Recipe { paper: 3, ..a };
        assert!(h.note(&a, 1.)); assert!(h.note(&b, 5.)); assert!(!h.note(&b, 6.)); assert_eq!(h.nodes.len(), 3);
        h.go(h.back().unwrap()); assert_eq!(*h.recipe(), a); assert!(h.note(&c, 9.)); assert_eq!(h.nodes.len(), 4);
        // старая ветка отошла вправо, новая идёт прямо
        assert_eq!(h.rows().iter().map(|r| (r.node, r.lane, r.from)).collect::<Vec<_>>(), [(0, 0, None), (1, 0, Some(0)), (2, 1, Some(1)), (3, 0, Some(1))]);
        h.go(2); h.go(0); assert_eq!(h.forth(), Some(1)); h.go(1); assert_eq!(h.forth(), Some(2));
        // та же самая правка второй раз не плодит ветку
        assert!(h.note(&c, 20.)); assert_eq!((h.now, h.nodes.len()), (3, 4));
    }
    #[test]
    fn quick_turns_are_one() {
        let o = Recipe::default(); let mut h = History::new(o); h.note(&Recipe { ev: 0.1, ..o }, 1.); h.note(&Recipe { ev: 0.2, ..o }, 1.3); assert_eq!(h.nodes.len(), 2); assert_eq!(h.nodes[1].name, "Экспозиция +0,2");
        h.note(&Recipe { ev: 0.4, ..o }, 5.); assert_eq!(h.nodes.len(), 3);
    }
}

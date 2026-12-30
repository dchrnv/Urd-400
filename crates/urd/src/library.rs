//! Снимки: папки, сетка, звёзды и выбор. Сами файлы не трогает: звёзды и список папок лежат в настройках программы.
use crate::{files, keep::{self, Mark, lines, store}, parts, skin::Skin};
use eframe::egui::{self, Align2, Color32, Key, Pos2, Rect, Sense, Stroke, TextureHandle, Vec2, pos2, vec2};
use std::{cmp::Ordering, collections::{HashMap, HashSet}, path::{Path, PathBuf}, sync::{Arc, Condvar, Mutex, mpsc::{Receiver, Sender, channel}}};
use urd_core::Recipe;

/// `time`: когда снято, а если камера этого не записала, когда изменён файл
#[derive(Clone)]
pub struct Shot { pub path: PathBuf, pub time: i64 }
pub enum Act { Open(PathBuf), Add, Same(Vec<PathBuf>), Save(Vec<PathBuf>), Stop }
#[derive(Clone, Copy, PartialEq)]
pub enum Sort { Date, Name, Stars }
enum News { Moved(PathBuf, PathBuf), Found(PathBuf, Vec<Shot>), Thumb(PathBuf, Option<image::RgbaImage>) }
/// Что показать первым: сетка меняет список каждый кадр, поэтому пролистанное не ждёт
#[derive(Default)]
struct Queue { want: Vec<PathBuf>, going: HashSet<PathBuf> }

pub struct Library {
    pub on: bool, pub folders: Vec<PathBuf>, stars: HashMap<PathBuf, u8>, marks: HashMap<PathBuf, Mark>, lost: Arc<Vec<(Mark, PathBuf)>>, pub moved: Vec<(PathBuf, PathBuf)>, samples: Option<PathBuf>, near: Option<PathBuf>,
    /// какая папка открыта; None: все сразу
    place: Option<PathBuf>, found: HashMap<PathBuf, Vec<Shot>>, view: Vec<Shot>, stale: bool,
    least: u8, only_edited: bool, sort: Sort, flip: bool, size: f32,
    picked: HashSet<PathBuf>, at: Option<usize>, from: usize, cols: usize, reveal: bool,
    thumbs: HashMap<PathBuf, (Option<TextureHandle>, u64)>, queue: Arc<(Mutex<Queue>, Condvar)>, tx: Sender<News>, rx: Receiver<News>,
    /// снимки с правками, их вид в сетке и то, что сейчас на экране
    pub edited: HashMap<PathBuf, Recipe>, pub looks: HashMap<PathBuf, (Recipe, TextureHandle)>, pub seen: Vec<PathBuf>,
}

fn title(p: &Path) -> String { p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned()) }

/// «снимок 2» раньше, чем «снимок 10»
pub fn natural(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.chars().flat_map(char::to_lowercase).peekable(), b.chars().flat_map(char::to_lowercase).peekable());
    loop { match (a.peek().copied(), b.peek().copied()) {
        (None, None) => return Ordering::Equal, (None, _) => return Ordering::Less, (_, None) => return Ordering::Greater,
        (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => { fn run(i: &mut std::iter::Peekable<impl Iterator<Item = char>>) -> String { let mut s = String::new(); while let Some(c) = i.next_if(char::is_ascii_digit) { if c != '0' || !s.is_empty() { s.push(c); } } s } let (x, y) = (run(&mut a), run(&mut b)); let o = x.len().cmp(&y.len()).then(x.cmp(&y)); if o != Ordering::Equal { return o; } }
        (Some(x), Some(y)) => { if x != y { return x.cmp(&y); } a.next(); b.next(); }
    } }
}
/// Падеж после числа: 1 снимок, 2 снимка, 5 снимков
pub fn count(n: usize) -> String { let w = match (n % 10, n % 100) { (1, x) if x != 11 => "снимок", (2..=4, x) if !(12..=14).contains(&x) => "снимка", _ => "снимков" }; format!("{n} {w}") }

/// Ряд из пяти звёзд. Возвращает, на какую нажали; повторный щелчок по той же снимает
fn stars(ui: &egui::Ui, k: &Skin, at: Pos2, id: impl std::hash::Hash + std::fmt::Debug + Copy, now: u8, big: f32, live: bool) -> Option<u8> {
    let step = big * 2.3; let mut hit = None; let area = Rect::from_min_size(at, vec2(step * 5., big * 2.4)); let hover = if live { ui.rect_contains_pointer(area).then(|| ui.input(|i| i.pointer.hover_pos())).flatten().map(|p| ((p.x - at.x) / step) as u8 + 1) } else { None };
    for i in 1..=5u8 {
        let o = at + vec2((i as f32 - 0.5) * step, big * 1.2); let on = i <= now; let ink = if on { k.accent } else if hover.is_some_and(|h| i <= h) { k.text } else { k.mute };
        let v: Vec<Pos2> = (0..10).map(|j| { let a = (j as f32 * 36. - 90.).to_radians(); o + vec2(a.cos(), a.sin()) * if j % 2 == 0 { big } else { big * 0.42 } }).collect();
        if on { let mut m = egui::Mesh::default(); m.colored_vertex(o, ink); for p in &v { m.colored_vertex(*p, ink); } for j in 0..10u32 { m.add_triangle(0, 1 + j, 1 + (j + 1) % 10); } ui.painter().add(egui::Shape::mesh(m)); }
        ui.painter().add(egui::Shape::closed_line(v, Stroke::new(1., ink)));
        if live { let r = ui.interact(Rect::from_center_size(o, vec2(step, big * 2.8)), egui::Id::unique(("star", id, i)), Sense::click()); if r.hovered() { ui.set_cursor_icon(egui::CursorIcon::PointingHand); } r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Звёзд: {i}"))); if r.clicked() { hit = Some(if now == i { 0 } else { i }); } }
    }
    hit
}

impl Library {
    /// `edits`: приметы снимков, у которых есть правки
    pub fn new(ctx: &egui::Context, samples: Option<PathBuf>, edits: Vec<(Mark, PathBuf)>) -> Self {
        let (tx, rx) = channel(); let queue: Arc<(Mutex<Queue>, Condvar)> = Arc::default();
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 4)) { let (q, tx, ctx) = (queue.clone(), tx.clone(), ctx.clone()); std::thread::spawn(move || loop {
            let p = { let Ok(mut g) = q.0.lock() else { return }; loop { if let Some(p) = g.want.pop() { g.going.insert(p.clone()); break p; } g = match q.1.wait(g) { Ok(g) => g, Err(_) => return }; } };
            if tx.send(News::Thumb(p.clone(), files::thumb(&p))).is_err() { return; } ctx.request_repaint();
        }); }
        std::thread::spawn(files::tidy_thumbs);
        let (mut stars, mut marks) = (HashMap::new(), HashMap::new()); for l in lines("stars") { let Some((n, p)) = l.split_once('\t') else { continue }; let Ok(n) = n.parse::<u8>() else { continue }; let (m, p) = p.split_once('\t').and_then(|(m, p)| Some((Some(keep::mark_read(m)?), p))).unwrap_or((None, p)); if let Some(m) = m { marks.insert(PathBuf::from(p), m); } stars.insert(PathBuf::from(p), n.min(5)); }
        let lost = Arc::new(edits.into_iter().chain(marks.iter().map(|(p, m)| (*m, p.clone()))).filter(|(_, p)| !p.exists()).collect());
        Self { on: false, folders: lines("folders").into_iter().filter(|l| !l.is_empty()).map(PathBuf::from).collect(), stars, marks, lost, moved: vec![], samples, near: None, place: None, found: HashMap::new(), view: vec![], stale: true, least: 0, only_edited: false, sort: Sort::Date, flip: false, size: 165., picked: HashSet::new(), at: None, from: 0, cols: 1, reveal: false, thumbs: HashMap::new(), queue, tx, rx, edited: HashMap::new(), looks: HashMap::new(), seen: vec![] }
    }

    /// Открыть сетку: папки читаются заново, вдруг там что-то прибавилось
    pub fn enter(&mut self, ctx: &egui::Context, now: &Path) {
        self.on = true; self.near = now.parent().filter(|d| !d.as_os_str().is_empty() && self.samples.as_deref() != Some(*d) && !self.folders.iter().any(|f| d.starts_with(f))).map(PathBuf::from);
        let places = self.places(); if self.place.as_ref().is_some_and(|p| !places.contains(p)) || (self.place.is_none() && self.folders.is_empty()) { self.place = self.near.clone().or_else(|| places.first().cloned()); } else if self.place.is_none() && self.folders.len() == 1 { self.place = self.folders.first().cloned(); }
        for p in places { self.scan(p, ctx); } self.stale = true; self.sift(); self.at = self.view.iter().position(|s| s.path == now); self.from = self.at.unwrap_or(0); self.reveal = true;
    }
    fn places(&self) -> Vec<PathBuf> { self.folders.iter().chain(&self.near).chain(&self.samples).cloned().collect() }
    fn scan(&self, dir: PathBuf, ctx: &egui::Context) { let (tx, ctx, deep, lost) = (self.tx.clone(), ctx.clone(), self.folders.contains(&dir), self.lost.clone()); std::thread::spawn(move || {
        let mut v: Vec<Shot> = files::folder(&dir, if deep { 8 } else { 0 }).into_iter().map(|path| Shot { time: files::changed(&path), path }).collect(); let _ = tx.send(News::Found(dir.clone(), v.clone())); ctx.request_repaint();
        for s in &mut v { if let Some(t) = files::taken(&s.path) { s.time = t; } }
        // снимок, который знали под другим именем, получает свои правки и звёзды обратно
        if !lost.is_empty() { for s in &v { let n = std::fs::metadata(&s.path).map_or(0, |m| m.len()); if lost.iter().any(|l| l.0.0 == n) && let Some(m) = keep::mark(&s.path) { for l in lost.iter().filter(|l| l.0 == m) { let _ = tx.send(News::Moved(l.1.clone(), s.path.clone())); } } } }
        let _ = tx.send(News::Found(dir, v)); ctx.request_repaint();
    }); }
    pub fn add(&mut self, dir: PathBuf, ctx: &egui::Context) { if !self.folders.contains(&dir) { self.folders.push(dir.clone()); self.keep_folders(); } if self.near.as_ref().is_some_and(|n| n.starts_with(&dir)) { self.near = None; } self.scan(dir.clone(), ctx); self.go(Some(dir)); self.on = true; }
    fn keep_folders(&self) { store("folders", self.folders.iter().filter_map(|p| p.to_str()).filter(|p| !p.contains('\n')).fold(String::new(), |s, p| s + p + "\n")); }
    fn go(&mut self, place: Option<PathBuf>) { self.place = place; self.stale = true; self.picked.clear(); self.at = None; self.from = 0; self.reveal = true; }
    fn rate(&mut self, who: &[PathBuf], n: u8) { for p in who { if n == 0 { self.stars.remove(p); } else { self.stars.insert(p.clone(), n); if !self.marks.contains_key(p) && let Some(m) = keep::mark(p) { self.marks.insert(p.clone(), m); } } } self.keep_stars(); if self.least > 0 || self.sort == Sort::Stars { self.stale = true; } }
    fn keep_stars(&self) { let mut v: Vec<_> = self.stars.iter().filter_map(|(p, n)| { let t = keep::plain(p)?; Some(match self.marks.get(p) { Some(m) => format!("{n}\t{}\t{t}\n", keep::mark_text(*m)), None => format!("{n}\t{t}\n") }) }).collect(); v.sort(); store("stars", v.concat()); }
    /// Где остановились: папка, порядок, размер
    pub fn session(&self) -> String { format!("place={}\nsort={}\nflip={}\nsize={}\n", self.place.as_deref().and_then(keep::plain).unwrap_or(""), self.sort as u8, self.flip as u8, self.size.round()) }
    pub fn resume(&mut self, k: &str, v: &str) { match k { "place" => self.place = (!v.is_empty()).then(|| PathBuf::from(v)), "sort" => self.sort = match v { "1" => Sort::Name, "2" => Sort::Stars, _ => Sort::Date }, "flip" => self.flip = v == "1", "size" => if let Ok(n) = v.parse::<f32>() && n.is_finite() { self.size = n.clamp(SMALL, LARGE); }, _ => {} } }
    pub fn refresh(&mut self) { self.stale = true; }
    /// Всё, что сейчас в сетке, по порядку
    pub fn paths(&self) -> Vec<PathBuf> { self.view.iter().map(|s| s.path.clone()).collect() }
    /// Выбранные, в том порядке, в каком они стоят
    fn chosen(&self) -> Vec<PathBuf> { self.view.iter().filter(|s| self.picked.contains(&s.path)).map(|s| s.path.clone()).collect() }

    /// Кто остаётся в сетке и в каком порядке. Курсор остаётся на своём снимке
    fn sift(&mut self) {
        if !std::mem::take(&mut self.stale) { return; } let held = self.at.and_then(|i| self.view.get(i)).map(|s| s.path.clone()); let mut met = HashSet::new();
        let dirs: Vec<PathBuf> = match &self.place { Some(p) => vec![p.clone()], None => self.folders.clone() }; let star = |p: &Path| self.stars.get(p).copied().unwrap_or(0);
        let mut v: Vec<Shot> = dirs.iter().filter_map(|d| self.found.get(d)).flatten().filter(|s| star(&s.path) >= self.least && (!self.only_edited || self.edited.contains_key(&s.path)) && met.insert(s.path.clone())).cloned().collect();
        let name = |a: &Shot, b: &Shot| natural(&title(&a.path), &title(&b.path)).then_with(|| a.path.cmp(&b.path));
        v.sort_by(|a, b| { let o = match self.sort { Sort::Date => b.time.cmp(&a.time), Sort::Name => name(a, b), Sort::Stars => star(&b.path).cmp(&star(&a.path)) }; (if self.flip { o.reverse() } else { o }).then_with(|| name(a, b)) });
        self.view = v; self.at = held.and_then(|p| self.view.iter().position(|s| s.path == p)); self.from = self.at.unwrap_or(0); self.picked.retain(|p| met.contains(p));
    }

    pub fn listen(&mut self, ctx: &egui::Context) {
        while let Ok(n) = self.rx.try_recv() { match n {
            News::Moved(old, new) => { if !self.stars.contains_key(&new) && let Some(n) = self.stars.get(&old).copied() { self.stars.insert(new.clone(), n); if let Some(m) = self.marks.get(&old).copied() { self.marks.insert(new.clone(), m); } self.keep_stars(); self.stale = true; } self.moved.push((old, new)); }
            News::Found(d, v) => { self.found.insert(d, v); self.stale = true; }
            News::Thumb(p, i) => { if let Ok(mut q) = self.queue.0.lock() { q.going.remove(&p); } let t = i.map(|i| ctx.load_texture("thumb", egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], &i), egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR })); self.thumbs.insert(p, (t, ctx.cumulative_frame_nr())); }
        } }
    }

    fn step(&mut self, i: usize, more: bool) { if self.view.is_empty() { return; } let i = i.min(self.view.len() - 1); if !more { self.from = i; } self.picked = self.view[self.from.min(i)..=self.from.max(i)].iter().map(|s| s.path.clone()).collect(); self.at = Some(i); }

    pub fn keys(&mut self, ctx: &egui::Context) -> Option<Act> {
        let hit = |k: Key| ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { key, pressed: true, modifiers, .. } if *key == k && !modifiers.command && !modifiers.alt))); let shift = ctx.input(|i| i.modifiers.shift);
        let cols = self.cols as i64; let d = [(Key::ArrowRight, 1), (Key::ArrowLeft, -1), (Key::ArrowDown, cols), (Key::ArrowUp, -cols), (Key::PageDown, cols * 4), (Key::PageUp, -cols * 4), (Key::Home, -1 << 40), (Key::End, 1 << 40)].into_iter().filter(|(k, _)| hit(*k)).map(|(_, d)| d).sum::<i64>();
        if d != 0 { let last = self.view.len() as i64 - 1; let i = self.at.map_or(0, |a| { let t = a as i64 + d; if d.abs() == cols && cols > 1 && t < 0 { a as i64 } else { t.clamp(0, last.max(0)) } }); self.step(i as usize, shift); self.reveal = true; }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::A)) { self.picked = self.view.iter().map(|s| s.path.clone()).collect(); }
        for (n, k) in [Key::Num0, Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5].into_iter().enumerate() { if hit(k) { let who = self.chosen(); if !who.is_empty() { self.rate(&who, n as u8); } } }
        if hit(Key::Enter) && ctx.memory(|m| m.focused()).is_none() && let Some(s) = self.at.and_then(|i| self.view.get(i)) { return Some(Act::Open(s.path.clone())); }
        if hit(Key::Escape) { if self.picked.is_empty() { self.on = false; } else { self.picked.clear(); } } None
    }

    /// Сетка. Рисуются только видимые ряды, картинки готовятся только для них
    pub fn grid(&mut self, ui: &mut egui::Ui, k: &'static Skin, area: Rect, now: &Path) -> Option<Act> {
        self.sift(); let mut act = None; self.seen.clear(); let ctx = ui.ctx().clone(); let frame = ctx.cumulative_frame_nr();
        if self.view.is_empty() {
            let text = if self.place.is_none() && self.folders.is_empty() { "Добавь папку со снимками\nили перетащи её сюда" } else if self.least > 0 || self.only_edited { "Таких снимков здесь нет" } else if self.place.as_ref().is_some_and(|p| !self.found.contains_key(p)) { "Смотрю папку…" } else { "В этой папке нет снимков" };
            ui.painter().text(area.center(), Align2::CENTER_CENTER, text, egui::FontId::proportional(24.), k.mute); return None;
        }
        if ui.rect_contains_pointer(area) { let z = ui.input(|i| i.zoom_delta()); if z != 1. { self.size = (self.size * z).clamp(SMALL, LARGE); self.reveal = true; } }
        const GAP: f32 = 14.; let wide = area.width() - 14.; let cols = (((wide + GAP) / (self.size + GAP)).floor() as usize).max(1); self.cols = cols; let one = (wide - GAP * (cols - 1) as f32) / cols as f32; let room = vec2(one, (one * 0.8).round()); let high = room.y + 62.; let rows = self.view.len().div_ceil(cols);
        let mut scroll = egui::ScrollArea::vertical().id_salt("grid").auto_shrink([false; 2]);
        if std::mem::take(&mut self.reveal) { let y = self.at.map_or(0., |i| (i / cols) as f32 * high); let seen = ctx.data(|d| d.get_temp::<f32>(egui::Id::unique("grid at"))).unwrap_or(-1e9); if y < seen || y + high > seen + area.height() { scroll = scroll.vertical_scroll_offset(if y < seen { y } else { y + high - area.height() }.max(0.)); } }
        let mods = ui.input(|i| i.modifiers); let mut rate = None; let mut click = None; let mut want = vec![];
        let out = ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| { ui.spacing_mut().item_spacing = Vec2::ZERO; scroll.show_rows(ui, high, rows, |ui, range| for row in range {
            let (line, _) = ui.allocate_exact_size(vec2(wide, high), Sense::hover());
            for c in 0..cols { let i = row * cols + c; let Some(s) = self.view.get(i) else { break }; let p = &s.path; self.seen.push(p.clone());
                let r = Rect::from_min_size(line.min + vec2(c as f32 * (one + GAP), 0.), vec2(one, high - 8.)); let resp = ui.interact(r, egui::Id::unique(("shot", p)), Sense::click()); let (on, over) = (self.picked.contains(p), ui.rect_contains_pointer(r)); let place = Rect::from_min_size(r.min, room).shrink(5.); let paint = ui.painter();
                let own = self.edited.get(p); let tex = match self.looks.get(p) { Some((_, t)) if own.is_some() => Some(t.clone()), _ => match self.thumbs.get_mut(p) { Some(t) => { t.1 = frame; t.0.clone() } None => { want.push(p.clone()); None } } }; let dead = self.thumbs.get(p).is_some_and(|t| t.0.is_none());
                let ppp = ctx.pixels_per_point(); let used = match &tex { Some(t) => { let z = t.resolution_vec2(); let z = z * (place.width() / z.x).min(place.height() / z.y); let o = ((place.center() - z / 2.).to_vec2() * ppp).round() / ppp; let used = Rect::from_min_size(o.to_pos2(), (z * ppp).round() / ppp); paint.image(t.id(), used, Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)), Color32::WHITE); used }
                    None => { let used = Rect::from_center_size(place.center(), vec2(place.height() * 1.2, place.height() * 0.8)); paint.rect_stroke(used, 0., Stroke::new(1., k.line), egui::StrokeKind::Inside); if dead { paint.text(used.center(), Align2::CENTER_CENTER, "не открывается", k.small(), k.mute); } used } };
                if on { paint.rect_stroke(used.expand(4.), 0., Stroke::new(2., k.accent), egui::StrokeKind::Inside); } else if resp.hovered() { paint.rect_stroke(used.expand(4.), 0., Stroke::new(1., k.mute), egui::StrokeKind::Inside); }
                let name = p.file_stem().unwrap_or_default().to_string_lossy(); let ink = if on || p == now || resp.hovered() { k.text } else { k.soft }; let mut job = egui::text::LayoutJob::simple_singleline(name.to_string(), k.small(), ink); job.wrap = egui::text::TextWrapping::truncate_at_width(room.x - 26.); let g = paint.layout_job(job); let at = pos2(place.center().x - g.size().x / 2., r.top() + room.y + 1.); let z = g.size(); paint.galley(at, g, ink);
                if own.is_some() { paint.circle_filled(pos2(at.x + z.x + 9., at.y + z.y / 2. + 1.), 3., k.accent); } if p == now { parts::cut(paint, at.x - 2., at.y + z.y + 1., z.x + 10., 2.2, k.accent); }
                let n = self.stars.get(p).copied().unwrap_or(0); if (n > 0 || over || on) && let Some(n) = stars(ui, k, pos2(place.center().x - 5.6 * 2.3 * 2.5, r.top() + room.y + 28.), p, n, 5.6, true) { rate = Some((p.clone(), n)); }
                if resp.double_clicked() { act = Some(Act::Open(p.clone())); } else if resp.clicked() { click = Some(i); }
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name.as_ref()));
            }
        }) }).inner; ctx.data_mut(|d| d.insert_temp(egui::Id::unique("grid at"), out.state.clamped_offset().y));
        if let Some(i) = click { if mods.shift { self.step(i, true); } else if mods.command { let p = &self.view[i].path; if !self.picked.remove(p) { self.picked.insert(p.clone()); } self.at = Some(i); self.from = i; } else { self.step(i, false); } }
        // звезда на одном из выбранных ставится всем выбранным
        if let Some((p, n)) = rate { let who = if self.picked.contains(&p) { self.chosen() } else { vec![p] }; self.rate(&who, n); }
        want.reverse(); if let Ok(mut q) = self.queue.0.lock() { want.retain(|p| !q.going.contains(p)); let some = !want.is_empty(); q.want = want; if some { self.queue.1.notify_all(); } }
        if self.thumbs.len() > 600 { let mut t: Vec<u64> = self.thumbs.values().map(|t| t.1).collect(); t.sort_unstable(); let old = t[t.len() - 400].min(frame - 1); self.thumbs.retain(|_, t| t.1 > old); }
        act
    }

    /// Правая сторона: папки, что показать и что сделать с выбранными
    pub fn side(&mut self, ui: &mut egui::Ui, k: &'static Skin, r: Rect, now: &Path, busy: bool) -> Option<Act> {
        self.sift(); let mut act = None; let wide = r.width() - 12.; let total = match &self.place { Some(p) => self.found.get(p).map_or(0, Vec::len), None => self.view.len() }; let p = ui.painter();
        p.text(pos2(r.left(), r.top() + 12.), Align2::LEFT_CENTER, "Снимки", k.title(), k.text); let n = self.view.len(); p.text(pos2(r.right() - 12., r.top() + 13.), Align2::RIGHT_CENTER, if n < total { format!("{n} из {total}") } else { n.to_string() }, k.body(), k.mute);
        let body = Rect::from_min_max(r.min + vec2(0., 42.), r.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| egui::ScrollArea::vertical().id_salt("shots side").auto_shrink([false; 2]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO; let line = |ui: &mut egui::Ui, h: f32| ui.allocate_exact_size(vec2(wide, h), Sense::hover()).0; let rule = |ui: &mut egui::Ui| { let r = line(ui, 25.); ui.painter().hline(r.x_range(), r.center().y, Stroke::new(1., k.line)); };
            let mut rows: Vec<(Option<PathBuf>, String, bool)> = vec![]; if self.folders.len() > 1 { rows.push((None, "Все папки".into(), false)); } for f in &self.folders { rows.push((Some(f.clone()), title(f), true)); } if let Some(f) = &self.near { rows.push((Some(f.clone()), title(f), false)); } if let Some(f) = &self.samples { rows.push((Some(f.clone()), "Примеры".into(), false)); }
            let mut drop = None; for (place, name, own) in rows {
                let r = line(ui, 34.); let on = self.place == place; let resp = ui.interact(r, egui::Id::unique(("folder", &place)), Sense::click()); let over = ui.rect_contains_pointer(r); if resp.hovered() { ui.set_cursor_icon(egui::CursorIcon::PointingHand); }
                let ink = if on || over { k.text } else { k.soft }; let mut job = egui::text::LayoutJob::simple_singleline(name.clone(), k.body(), ink); job.wrap = egui::text::TextWrapping::truncate_at_width(wide - 70.); let g = ui.painter().layout_job(job); let z = g.size(); let at = pos2(r.left(), r.center().y - z.y / 2.); ui.painter().galley(at, g, ink); if on { parts::cut(ui.painter(), at.x - 2., at.y + z.y + 2., z.x + 14., 2.4, k.accent); }
                if own && over { let b = Rect::from_center_size(pos2(r.right() - 7., r.center().y), vec2(28., 30.)); let x = ui.interact(b, egui::Id::unique(("drop", &place)), Sense::click()); let ink = Stroke::new(1.5, if x.hovered() { k.text } else { k.mute }); for s in [-1., 1.] { ui.painter().line_segment([b.center() + vec2(-5., -5. * s), b.center() + vec2(5., 5. * s)], ink); } if x.on_hover_text("Убрать папку из списка. Снимки останутся на месте").clicked() { drop = place.clone(); } }
                else if let Some(v) = place.as_ref().and_then(|p| self.found.get(p)) { ui.painter().text(pos2(r.right(), r.center().y), Align2::RIGHT_CENTER, v.len().to_string(), k.small(), k.mute); }
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, &name)); let go = resp.clicked(); if let Some(p) = &place { resp.on_hover_text(p.display().to_string()); } if go && !on { self.go(place); }
            }
            if let Some(d) = drop { self.folders.retain(|f| *f != d); self.keep_folders(); if self.place.as_ref() == Some(&d) || self.place.is_none() && self.folders.len() < 2 { let to = self.folders.first().or(self.near.as_ref()).or(self.samples.as_ref()).cloned(); self.go(to); } self.stale = true; }
            let r = line(ui, 38.); if parts::word(ui, k, r.min + vec2(0., 9.), "Добавить папку", !busy).0.clicked() { act = Some(Act::Add); }
            rule(ui); let r = line(ui, 34.); ui.painter().text(pos2(r.left(), r.center().y), Align2::LEFT_CENTER, "Не меньше", k.body(), k.soft); if let Some(n) = stars(ui, k, pos2(r.right() - 7.5 * 2.3 * 5., r.center().y - 9.), "least", self.least, 7.5, true) { self.least = n; self.stale = true; }
            let r = line(ui, 36.); let (w, end) = parts::word(ui, k, r.min + vec2(0., 6.), "Только с правками", true); if self.only_edited { parts::cut(ui.painter(), w.rect.left() + 2., w.rect.bottom() - 4., end - w.rect.left() + 8., 2.4, k.accent); } if w.clicked() { self.only_edited ^= true; self.stale = true; }
            rule(ui); let r = line(ui, 36.); let mut x = r.left(); for (name, s) in [("Дата", Sort::Date), ("Имя", Sort::Name), ("Звёзды", Sort::Stars)] {
                let (w, end) = parts::word(ui, k, pos2(x, r.top() + 4.), name, true); if self.sort == s { parts::cut(ui.painter(), if self.flip { end + 2. } else { x - 2. }, w.rect.bottom() - 4., (end - x + 10.) * if self.flip { -1. } else { 1. }, 2.4, k.accent); }
                let hit = w.clicked(); w.on_hover_text("Ещё щелчок: в обратном порядке"); if hit { if self.sort == s { self.flip ^= true; } else { self.sort = s; self.flip = false; } self.stale = true; } x = end + 18.; }
            let r = line(ui, 54.); let size = self.size; if parts::slider(ui, k, r.min + vec2(0., 4.), wide, "Размер", "thumb size", &mut self.size, SMALL, LARGE, 165., &[], |v| format!("{v:.0}")).changed() && size != self.size { self.reveal = true; }
            let who = self.chosen(); if !who.is_empty() {
                rule(ui); let r = line(ui, 36.); ui.painter().text(pos2(r.left(), r.center().y), Align2::LEFT_CENTER, format!("Выбрано: {}", who.len()), k.body(), k.text); let same = who.iter().map(|p| self.stars.get(p).copied().unwrap_or(0)).reduce(|a, b| if a == b { a } else { 0 }).unwrap_or(0); if let Some(n) = stars(ui, k, pos2(r.right() - 7.5 * 2.3 * 5., r.center().y - 9.), "picked", same, 7.5, true) { self.rate(&who, n); }
                let others: Vec<PathBuf> = who.iter().filter(|p| *p != now).cloned().collect(); if self.edited.contains_key(now) && !others.is_empty() { let r = line(ui, 34.); let w = parts::word(ui, k, r.min + vec2(0., 5.), "Настройки как у открытого", true).0; let hit = w.clicked(); w.on_hover_text(format!("Взять свет, объектив, узор и отпечаток у «{}». Кадр у каждого останется свой", title(now))); if hit { act = Some(Act::Same(others)); } }
                let r = line(ui, 34.); if busy { if parts::word(ui, k, r.min + vec2(0., 5.), "Остановить", true).0.clicked() { act = Some(Act::Stop); } } else { let w = parts::word(ui, k, r.min + vec2(0., 5.), "Сохранить в папку", true).0; let hit = w.clicked(); w.on_hover_text(format!("Проявить {} и сложить в одну папку, в JPEG", count(who.len()))); if hit { act = Some(Act::Save(who)); } }
            }
        })); act
    }
}
const SMALL: f32 = 110.;
const LARGE: f32 = 380.;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_in_names() { let mut v = vec!["IMG_10", "img_9", "IMG_010b", "а2", "а10", "IMG_"]; v.sort_by(|a, b| natural(a, b)); assert_eq!(v, ["IMG_", "img_9", "IMG_10", "IMG_010b", "а2", "а10"]); }
    #[test]
    fn russian_count() { assert_eq!([1, 2, 5, 11, 12, 21, 104].map(count), ["1 снимок", "2 снимка", "5 снимков", "11 снимков", "12 снимков", "21 снимок", "104 снимка"]); }
}

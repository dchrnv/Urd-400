//! Окно: шаги слева, ручки справа, выбор внизу, снимок посередине. Поверхность одна, ничего не лежит поверх снимка.
use eframe::{egui, egui_wgpu};
use crate::{carousel::{self, Pose, Reel}, files, history::{self, History}, parts::{self, Icon}, skin::{self, SKINS, Skin}};
use egui::{Align2, Color32, Key, Rect, Sense, TextureId, Vec2, pos2, vec2};
use std::{collections::HashMap, path::{Path, PathBuf}, sync::{Arc, mpsc::{Receiver, Sender, channel}}};
use urd_core::{Engine, FILMS, FRAME_UM, LENSES, Look, MIRROR, OUT, PAPERS, Photo, Print, Recipe, Scene, Screen, depth::{self, Depth}, wgpu};

/// самое сильное увеличение: микрон плёнки в одном пикселе экрана
const DEEP: f32 = 0.028;
/// ширина полосы ручек
const SIDE: f32 = 282.;
/// длинная сторона снимка в окне; при сохранении берётся полный размер
const VIEW: u32 = 2560;
/// длинная сторона снимка, с которого проявляются карточки карусели
const CARD: u32 = 1400;
/// какая часть снимка видна на плитке с сеткой: целиком сетка на ней слилась бы
const PIECE: f32 = 0.4;
/// сколько места слева занимают шаги
const STEPS_WIDE: f32 = 176.;

type Pair = (image::RgbaImage, image::RgbaImage);
enum News { Deep(PathBuf, Arc<Depth>), Opened(PathBuf, Result<Pair, String>), Small(PathBuf, Option<image::RgbaImage>), Big(PathBuf, Option<image::RgbaImage>), Progress(f32), Saved(Result<PathBuf, String>), Nothing }

type Glass = (Option<(usize, [u32; 6])>, bool);
type Tone = (usize, bool, bool, [u32; 5]);

#[derive(Clone, Copy, PartialEq)]
enum Step { Scene, Lens, Grain, Print }
const STEPS: [(Step, Icon, &str); 4] = [(Step::Scene, Icon::Scene, "Сцена"), (Step::Lens, Icon::Lens, "Объектив"), (Step::Grain, Icon::Grain, "Узор"), (Step::Print, Icon::Print, "Отпечаток")];

/// Карточка карусели: проявляется понемногу, чтобы окно не вставало
struct Card { screen: Screen, id: TextureId, print: Option<Print>, ready: f32 }

struct App {
    engine: Arc<Engine>, target: egui_wgpu::RenderState, photo: Option<Arc<Photo>>, full: Option<Arc<image::RgbaImage>>, path: PathBuf,
    scene: Option<Scene>, print: Option<Print>, lit: Option<Glass>, printed: Option<Tone>, recipe: Recipe, sizes: [f32; FILMS.len()], aimed: f64, look: Look, fit: bool,
    screen: Option<(Screen, TextureId)>, portion: f32, ready: f32,
    tx: Sender<News>, rx: Receiver<News>, busy: Option<f32>, word: String,
    skin: usize, choosing: bool, step: Step, alone: bool, mark: egui::TextureHandle,
    /// снимки той же папки и их маленькие картинки; None, пока картинка готовится
    shelf: Vec<PathBuf>, small: HashMap<PathBuf, Option<egui::TextureHandle>>, asked: Sender<PathBuf>, reveal: bool,
    /// маленький снимок и то, каким он станет, если выбрать плитку
    tiny: Option<Photo>, trial: Vec<(Screen, TextureId)>, tried: Option<(Step, Recipe, bool)>,
    /// карусель: карточки плёнок и стёкол, крупные картинки соседних снимков, папка примеров
    reel: Option<Reel>, mid: Option<Photo>, cards: Vec<Card>, dealt: Option<(Step, u32, u32, bool)>, big: HashMap<PathBuf, Option<egui::TextureHandle>>, loading: Vec<PathBuf>, samples: Vec<PathBuf>,
    /// у каждого снимка свой рецепт, пока открыта программа; `knew`: у открытого он уже был
    kept: HashMap<PathBuf, (History, bool)>, knew: bool, tale: History, tale_top: bool, telling: bool,
}

pub fn run(first: Option<PathBuf>) -> eframe::Result {
    let opt = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_title("Urd 400").with_app_id("urd-400").with_icon(eframe::icon_data::from_png_bytes(include_bytes!("icon.png")).unwrap_or_default()).with_inner_size([1280., 780.]).with_min_inner_size([860., 560.]), renderer: eframe::Renderer::Wgpu, ..Default::default() };
    eframe::run_native("Urd 400", opt, Box::new(move |cc| {
        let target = cc.wgpu_render_state.clone().ok_or("нет доступа к видеокарте")?;
        let worn = skin::last(); SKINS[worn].wear(&cc.egui_ctx); let (tx, rx) = channel(); let (asked, queue) = channel::<PathBuf>();
        let (back, ctx) = (tx.clone(), cc.egui_ctx.clone());
        std::thread::spawn(move || { for p in queue { let s = files::open(&p).ok().map(|i| files::small(&i)); if back.send(News::Small(p, s)).is_err() { break; } ctx.request_repaint(); } });
        let mark = image::load_from_memory(include_bytes!("mark.png"))?.into_rgba8(); let mark = cc.egui_ctx.load_texture("mark", egui::ColorImage::from_rgba_unmultiplied([mark.width() as usize, mark.height() as usize], &mark), egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR });
        let mut app = App { mark, engine: Arc::new(Engine::new(target.device.clone(), target.queue.clone())), target, photo: None, full: None, path: PathBuf::new(), scene: None, print: None, lit: None, printed: None, recipe: Recipe::default(), sizes: std::array::from_fn(|i| FILMS[i].home()), aimed: -9., look: Look { x: 0.5, y: 0.5, um: 1. }, fit: true, screen: None, portion: 4., ready: 1., tx, rx, busy: None, word: String::new(), skin: worn, choosing: false, step: Step::Grain, alone: false, shelf: vec![], small: HashMap::new(), asked, reveal: false, tiny: None, trial: vec![], tried: None, reel: None, mid: None, cards: vec![], dealt: None, big: HashMap::new(), loading: vec![], samples: files::samples(), kept: HashMap::new(), knew: false, tale: History::new(Recipe::default()), tale_top: true, telling: false };
        if let Some(p) = first { app.open(p, &cc.egui_ctx); } else { app.step = Step::Scene; app.show_samples(); }
        Ok(Box::new(app))
    }))
}

fn read(p: &Path) -> Result<Pair, String> { files::open(p).map(|i| { let s = files::small(&i); (i, s) }) }
fn picture_of(ctx: &egui::Context, i: &image::RgbaImage) -> egui::TextureHandle { ctx.load_texture("small", egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i), egui::TextureOptions::LINEAR) }

const OPENING: &str = "Открываю…";

impl App {
    fn open(&self, p: PathBuf, ctx: &egui::Context) { let (tx, ctx) = (self.tx.clone(), ctx.clone()); std::thread::spawn(move || { let p = std::path::absolute(&p).unwrap_or(p); let r = read(&p); let _ = tx.send(News::Opened(p, r)); ctx.request_repaint(); }); }

    fn ask(&self, ctx: &egui::Context) {
        let (tx, ctx) = (self.tx.clone(), ctx.clone()); let dir = self.path.parent().map(PathBuf::from).unwrap_or_default();
        std::thread::spawn(move || {
            let kinds: Vec<String> = files::KINDS.iter().flat_map(|k| [k.to_string(), k.to_uppercase()]).collect(); let mut d = rfd::FileDialog::new().set_title("Открыть снимок").add_filter("Снимки", &kinds); if dir.is_dir() { d = d.set_directory(dir); }
            let n = match d.pick_file() { Some(p) => { let r = read(&p); News::Opened(p, r) } None => News::Nothing };
            let _ = tx.send(n); ctx.request_repaint();
        });
    }

    fn save(&mut self, ctx: &egui::Context) {
        let (Some(photo), Some(full)) = (self.photo.clone(), self.full.clone()) else { return }; self.busy = Some(0.); self.word.clear();
        let (tx, ctx, engine, r) = (self.tx.clone(), ctx.clone(), self.engine.clone(), self.recipe);
        let name = format!("{} {}.jpg", self.path.file_stem().unwrap_or_default().to_string_lossy(), if r.paper > 0 { PAPERS[r.paper].name } else if r.film > 0 { FILMS[r.film].name } else { "Urd" }); let dir = self.path.parent().map(PathBuf::from).unwrap_or_default();
        std::thread::spawn(move || {
            let mut d = rfd::FileDialog::new().set_title("Сохранить снимок").set_file_name(name).add_filter("JPEG", &["jpg"]).add_filter("PNG", &["png"]).add_filter("TIFF", &["tif"]); if dir.is_dir() { d = d.set_directory(dir); }
            let n = match d.save_file() {
                None => News::Nothing,
                Some(mut p) => { if p.extension().is_none() { p.set_extension("jpg"); }
                    let big = engine.load(&full, 8192); if let Some(d) = photo.depth() { engine.attach(&big, d.clone()); }
                    let done = engine.render(&big, &r, |k| { let _ = tx.send(News::Progress(k)); ctx.request_repaint(); true });
                    News::Saved(done.ok_or_else(|| "остановлено".to_string()).and_then(|i| crate::files::save(&i, &p)).map(|_| p)) }
            };
            let _ = tx.send(n); ctx.request_repaint();
        });
    }

    fn listen(&mut self, ctx: &egui::Context) {
        while let Ok(n) = self.rx.try_recv() { match n {
            News::Opened(p, Ok((img, small))) => {
                if self.photo.is_some() { let seen = self.knew || self.photo.as_ref().is_some_and(|p| p.depth().is_some()); let tale = std::mem::replace(&mut self.tale, History::new(Recipe::default())); self.kept.insert(self.path.clone(), (tale, seen)); }
                (self.tale, self.knew) = self.kept.remove(&p).unwrap_or_else(|| (History::new(Recipe::default()), false)); self.wear();
                self.photo = Some(Arc::new(self.engine.load(&img, VIEW))); self.tiny = Some(self.engine.load(&small, VIEW)); self.lit = None; self.tried = None; self.mid = None; self.dealt = None; self.reel = None; self.fit = true; self.word.clear();
                let full = Arc::new(img); self.full = Some(full.clone()); let (tx, wake, q) = (self.tx.clone(), ctx.clone(), p.clone()); std::thread::spawn(move || { let d = Arc::new(depth::look(&full)); let _ = tx.send(News::Deep(q, d)); wake.request_repaint(); });
                if !self.shelf.contains(&p) { self.shelf = files::beside(&p); self.small.clear(); }
                self.small.insert(p.clone(), Some(picture_of(ctx, &small))); self.path = p; self.reveal = true;
            }
            News::Deep(p, d) => if p == self.path && let (Some(photo), Some(tiny)) = (&self.photo, &self.tiny) { if !self.knew { self.recipe.focus = d.subject(); self.recipe.deep = d.scene; self.tale.learn(d.subject(), d.scene); } self.engine.attach(tiny, Arc::new(d.cover(files::SMALL.0 as usize, files::SMALL.1 as usize, files::TOP))); if let Some(m) = &self.mid { self.engine.attach(m, d.clone()); } self.engine.attach(photo, d); }
            News::Opened(_, Err(e)) => self.word = e,
            News::Small(p, s) => { if let Some(s) = s { self.small.insert(p, Some(picture_of(ctx, &s))); } }
            News::Big(p, b) => { self.loading.retain(|q| *q != p); let t = b.map(|b| ctx.load_texture("big", egui::ColorImage::from_rgba_unmultiplied([b.width() as usize, b.height() as usize], &b), egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR })); self.big.insert(p, t); }
            News::Progress(k) => self.busy = Some(k),
            News::Saved(r) => { self.busy = None; self.word = match r { Ok(p) => format!("Сохранено: {}", p.file_name().unwrap_or_default().to_string_lossy()), Err(e) => e }; }
            News::Nothing => self.busy = None,
        } }
    }

    /// Берёт рецепт из дерева
    fn wear(&mut self) { self.recipe = *self.tale.recipe(); let r = &self.recipe; if !FILMS[r.film].is_bare() { self.sizes[r.film] = if r.grain { r.grain_size } else { 0. }; } self.tale_top = true; }
    fn visit(&mut self, i: Option<usize>) { if let Some(i) = i { self.tale.go(i); self.wear(); self.reveal = true; } }
    /// Записывает правку, когда рука её отпустила
    fn note(&mut self, ctx: &egui::Context) { if self.photo.is_some() && !ctx.input(|i| i.pointer.any_down()) && self.tale.note(&self.recipe, ctx.input(|i| i.time)) { self.tale_top = true; ctx.request_repaint(); } }
    /// Как этот шаг выглядит без эффекта
    fn plain(&self) -> Recipe { let (r, d) = (self.recipe, Recipe::default()); match self.step { Step::Scene => Recipe { ev: 0., cmy: [0.; 3], ..r }, Step::Lens => Recipe { lens: None, ..r }, Step::Grain => Recipe { film: 0, grain: true, grain_size: 1., ..r }, Step::Print => Recipe { paper: 0, tex: d.tex, age: d.age, edge: d.edge, tilt: d.tilt, ..r } } }

    /// Рецепт, в котором на этом шаге выбрано `i`
    fn with(&self, i: usize) -> Recipe {
        let mut r = self.recipe; match self.step { Step::Scene => {} Step::Lens => r.lens = i.checked_sub(1), Step::Grain => { r.film = i; r.grain_size = self.sizes[i].max(0.5); r.grain = self.sizes[i] >= 0.5; } Step::Print => r.paper = i } r
    }
    fn chosen(&self) -> usize { match self.step { Step::Scene => self.shelf.iter().position(|p| *p == self.path).unwrap_or(0), Step::Lens => self.recipe.lens.map_or(0, |l| l + 1), Step::Grain => self.recipe.film, Step::Print => self.recipe.paper } }
    fn count(&self) -> usize { match self.step { Step::Scene => self.shelf.len(), Step::Lens => LENSES.len() + 1, Step::Grain => FILMS.len(), Step::Print => PAPERS.len() } }

    /// Снимок на каждой плитке: проявляется заново, когда меняется что-то ещё
    fn try_all(&mut self, still: bool) {
        let Some(tiny) = &self.tiny else { return }; let base = self.with(0); let key = (self.step, Recipe { grain_size: if self.step == Step::Grain { self.sizes.iter().sum() } else { 1. }, grain: false, ..base }, tiny.depth().is_some()); let new = self.tried.is_none_or(|t| t.0 != self.step); if self.tried == Some(key) || (!still && !new) { return; }
        let n = self.count(); if self.trial.len() < n { let mut r = self.target.renderer.write(); while self.trial.len() < n { let s = self.engine.screen(files::SMALL.0, files::SMALL.1); let id = r.register_native_texture(&self.target.device, s.view(), wgpu::FilterMode::Linear); self.trial.push((s, id)); } }
        let rs: Vec<Recipe> = (0..n).map(|i| { let mut r = self.with(i); r.focus = [0.5, 0.45, r.focus[2]]; r.edge *= 0.6; r.grain &= self.step == Step::Grain && FILMS[r.film].is_mesh(); r }).collect();
        for (r, (s, _)) in rs.iter().zip(&mut self.trial) { let scene = self.engine.expose(tiny, r); let print = self.engine.develop(tiny, &scene, r); while self.engine.show(s, tiny, &print, r, if r.grain { Look { x: 0.5, y: 0.5, um: PIECE * FRAME_UM / files::SMALL.0 as f32 } } else { Look { x: 0.5, y: 0.5, um: FRAME_UM / files::SMALL.0 as f32 } }, false, 64) < 1. {} }
        self.tried = Some(key);
    }

    fn choose(&mut self, i: usize, ctx: &egui::Context) { if self.step == Step::Scene { if let Some(p) = self.shelf.get(i).filter(|p| **p != self.path) { self.open(p.clone(), ctx); } } else { self.recipe = self.with(i); } }
    fn turn(&mut self, d: i32, ctx: &egui::Context) { let i = self.chosen() as i32 + d; if i >= 0 && (i as usize) < self.count() { self.choose(i as usize, ctx); self.reveal = true; } }

    fn keys(&mut self, ctx: &egui::Context) {
        let free = ctx.memory(|m| m.focused()).is_none(); // смотрим, что было зажато в миг нажатия: к концу кадра Ctrl уже могли отпустить
        let key = |k: Key, f: &dyn Fn(egui::Modifiers) -> bool| ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { key, pressed: true, modifiers, .. } if *key == k && f(*modifiers)))); let hit = |k: Key| key(k, &|m| !m.any()); let with = |k: Key| key(k, &|m| m.command && !m.shift);
        if with(Key::O) && self.busy.is_none() { self.ask(ctx); } if with(Key::S) && self.busy.is_none() { self.save(ctx); }
        if self.reel.is_none() { if with(Key::Z) { self.visit(self.tale.back()); } else if with(Key::Y) || key(Key::Z, &|m| m.command && m.shift) { self.visit(self.tale.forth()); } }
        if self.reel.is_some() { self.reel_keys(ctx); return; }
        if hit(Key::C) && !self.alone { self.leaf(); }
        if hit(Key::H) && self.photo.is_some() { self.telling = !self.telling; self.tale_top = true; }
        for (k, s) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4].into_iter().zip(STEPS) { if hit(k) { self.go(s.0, ctx); } }
        if hit(Key::F) || (self.alone && hit(Key::Escape)) { self.alone = !self.alone; ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.alone)); }
        if free { let d = hit(Key::ArrowRight) as i32 - hit(Key::ArrowLeft) as i32; if d != 0 { self.turn(d, ctx); } }
    }

    // ---- карусель
    fn show_samples(&mut self) { if !self.samples.is_empty() { self.shelf = self.samples.clone(); self.step = Step::Scene; self.reel = Some(Reel::new(self.shelf.iter().position(|p| *p == self.path).unwrap_or(self.shelf.len() / 2))); } }
    fn leaf(&mut self) { if self.count() > 0 && (self.photo.is_some() || self.step == Step::Scene) { self.reel = Some(Reel::new(self.chosen())); } }
    /// Полка снова показывает папку открытого снимка
    fn home(&mut self) { if self.photo.is_some() && !self.shelf.contains(&self.path) { self.shelf = files::beside(&self.path); } }
    fn take(&mut self, ctx: &egui::Context) { if let Some(r) = self.reel.take() { if self.photo.is_none() { self.word = OPENING.into(); } self.choose(r.at, ctx); self.reveal = true; } }
    /// Уйти, ничего не выбрав; но пустым окно не остаётся
    fn leave(&mut self, ctx: &egui::Context) { if self.photo.is_none() { self.take(ctx); } else { self.reel = None; self.home(); self.reveal = true; } }
    fn go(&mut self, s: Step, ctx: &egui::Context) {
        if self.reel.is_some() && self.photo.is_none() { self.take(ctx); } self.step = s; self.telling = false; self.reveal = true;
        if self.reel.is_some() { self.home(); let at = self.chosen(); if let Some(r) = &mut self.reel { r.jump(at); } }
    }
    fn reel_keys(&mut self, ctx: &egui::Context) {
        let hit = |k: Key| ctx.input(|i| i.key_pressed(k) && !i.modifiers.any()); let n = self.count(); let d = hit(Key::ArrowRight) as i32 - hit(Key::ArrowLeft) as i32;
        if let Some(r) = &mut self.reel { r.shift(d + if hit(Key::End) { n as i32 } else if hit(Key::Home) { -(n as i32) } else { 0 }, n); }
        for (k, s) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4].into_iter().zip(STEPS) { if hit(k) { self.go(s.0, ctx); return; } }
        if hit(Key::Escape) { self.leave(ctx); } else if hit(Key::Enter) || hit(Key::C) { self.take(ctx); }
    }

    /// Проявляет карточки по одной, от середины к краям: сначала все без зерна, потом с зерном
    fn deal(&mut self, ctx: &egui::Context, w: u32, h: u32, still: bool) {
        let (Some(photo), Some(full), Some(at)) = (&self.photo, &self.full, self.reel.as_ref().map(|r| r.at)) else { return };
        if self.mid.is_none() { let m = self.engine.load(full, CARD); if let Some(d) = photo.depth() { self.engine.attach(&m, d.clone()); } self.mid = Some(m); }
        let n = self.count(); let key = Some((self.step, w, h, photo.depth().is_some()));
        if self.dealt != key {
            self.dealt = key; let mut r = self.target.renderer.write(); let dev = &self.target.device;
            for i in 0..n {
                if self.cards.get(i).is_none_or(|c| (c.screen.w, c.screen.h) != (w, h)) {
                    let screen = self.engine.screen(w, h);
                    if let Some(c) = self.cards.get_mut(i) { r.update_egui_texture_from_wgpu_texture(dev, screen.view(), wgpu::FilterMode::Linear, c.id); c.screen = screen; } else { let id = r.register_native_texture(dev, screen.view(), wgpu::FilterMode::Linear); self.cards.push(Card { screen, id, print: None, ready: 0. }); }
                }
                self.cards[i].print = None; self.cards[i].ready = 0.;
            }
        }
        let Some(i) = (0..n).filter(|i| self.cards[*i].ready < 1.).min_by_key(|i| (self.cards[*i].ready > 0., i.abs_diff(at))) else { return }; ctx.request_repaint();
        if !still && self.cards[at].ready > 0. { return; }
        let mut r = self.with(i); let (Some(m), c) = (&self.mid, &mut self.cards[i]) else { return }; let mm = FRAME_UM / m.w.max(m.h) as f32;
        let dt = ctx.input(|i| i.unstable_dt); self.portion = if dt < 0.020 { (self.portion * 1.4).min(96.) } else if dt > 0.040 { (self.portion * 0.6).max(1.) } else { self.portion };
        if c.print.is_none() { c.print = Some(self.engine.develop(m, &self.engine.expose(m, &r), &r)); }
        if let Some(print) = &c.print { let um = (m.w as f32 * mm / w as f32).min(m.h as f32 * mm / h as f32); let first = c.ready == 0. && r.grain; if first { r.grain = false; } let done = self.engine.show(&mut c.screen, m, print, &r, Look { x: 0.5, y: 0.5, um }, false, self.portion as u32); c.ready = if first { 0.01 } else { done.max(0.01) }; } if c.ready >= 1. { c.print = None; }
    }

    /// Крупные картинки снимков рядом с серединой
    fn fetch(&mut self, ctx: &egui::Context) {
        let Some(at) = self.reel.as_ref().map(|r| r.at) else { return }; let near = |i: usize, by: usize| i.abs_diff(at) <= by; let shelf = &self.shelf;
        if self.big.len() > 24 { self.big.retain(|p, _| shelf.iter().position(|q| q == p).is_some_and(|i| near(i, 10))); }
        let mut order: Vec<usize> = (0..shelf.len()).filter(|i| near(*i, 4)).collect(); order.sort_by_key(|i| i.abs_diff(at));
        for i in order { let p = &self.shelf[i]; if self.loading.len() >= 3 { break; } if self.big.contains_key(p) || self.loading.contains(p) { continue; }
            self.loading.push(p.clone()); let (tx, ctx, p) = (self.tx.clone(), ctx.clone(), p.clone()); std::thread::spawn(move || { let b = files::open(&p).ok().map(|i| files::big(&i)); let _ = tx.send(News::Big(p, b)); ctx.request_repaint(); }); }
    }

    fn reel(&mut self, ui: &mut egui::Ui, k: &'static Skin, all: Rect) {
        let ctx = ui.ctx().clone(); let n = self.count(); let area = Rect::from_min_max(pos2(all.left() + STEPS_WIDE, all.top() + 58.), pos2(all.right() - STEPS_WIDE, all.bottom() - 14.));
        let resp = ui.interact(area, egui::Id::unique("reel"), Sense::click_and_drag()); let (now, dt, hover) = ui.input(|i| (i.time, i.stable_dt, i.pointer.hover_pos()));
        let spins: Vec<f32> = ui.input(|i| i.events.iter().filter_map(|e| match e { egui::Event::MouseWheel { unit, delta, .. } => Some((if delta.y != 0. { delta.y } else { delta.x }) / if *unit == egui::MouseWheelUnit::Point { 30. } else { 1. }), _ => None }).collect());
        let room = vec2(all.width() * 0.4, area.height() - 128.); let gap = (all.width() * 0.13).min(190.);
        let Some(r) = &mut self.reel else { return }; let held = resp.dragged(); if held { r.pull(-resp.drag_delta().x / (gap * 1.8), n); } for d in spins { r.roll(d, now, n); } let moves = r.glide(dt, held); let (at, pos) = (r.at, r.pos); if moves { ctx.request_repaint(); }
        let ppp = ctx.pixels_per_point(); let even = |v: Vec2| (v * ppp / 2.).round() * 2. / ppp;
        let own = self.photo.as_ref().map(|p| even(carousel::fit(vec2(p.w as f32, p.h as f32), room)));
        if self.step == Step::Scene { self.fetch(&ctx); } else if let Some(s) = own { self.deal(&ctx, (s.x * ppp).round() as u32, (s.y * ppp).round() as u32, !moves && !held); }
        let card = |i: usize| -> (Vec2, Option<TextureId>) { if self.step == Step::Scene { let t = self.big.get(&self.shelf[i]).and_then(|t| t.as_ref()); (even(carousel::fit(t.map_or(carousel::BLANK, |t| t.resolution_vec2()), room)), t.map(|t| t.id())) } else { (own.unwrap_or(room), self.cards.get(i).filter(|c| c.ready > 0.).map(|c| c.id)) } };
        let o = ((pos2(all.center().x, area.top() + room.y / 2.).to_vec2() * ppp).round() / ppp).to_pos2(); let Some(reel) = &self.reel else { return };
        // ширина той, что посередине, меняется плавно, пока карусель едет от лежачего снимка к стоячему
        let a = (pos.max(0.).floor() as usize).min(n - 1); let mid = egui::lerp(card(a).0.x..=card((a + 1).min(n - 1)).0.x, (pos - a as f32).clamp(0., 1.)) / 2.;
        let mut order: Vec<(usize, Pose)> = (0..n).filter(|i| (*i as f32 - pos).abs() < 4.).map(|i| (i, Pose::new(reel, i, o, card(i).0, mid, gap))).collect(); order.sort_by(|a, b| (b.0 as f32 - pos).abs().total_cmp(&(a.0 as f32 - pos).abs()));
        let p = ui.painter().with_clip_rect(area); for (i, q) in &order { q.draw(&p, k, card(*i).1); } carousel::fade(&p, area, k.field, 56.);
        let file; let (name, note) = match self.step { Step::Scene => { file = self.shelf[at].file_stem().unwrap_or_default().to_string_lossy().into_owned(); (file.as_str(), if self.big.get(&self.shelf[at]).is_some_and(|b| b.is_none()) { "не открывается" } else { "" }) } Step::Lens => at.checked_sub(1).map_or(("Без объектива", "снимок как есть"), |l| (LENSES[l].name, LENSES[l].note)), Step::Grain => (FILMS[at].name, FILMS[at].note), Step::Print => (PAPERS[at].name, PAPERS[at].note) };
        let y = o.y + card(at).0.y / 2. + 14.; let clear = (1. - (at as f32 - pos).abs() * 2.).clamp(0., 1.); let mut job = egui::text::LayoutJob::simple_singleline(name.into(), egui::FontId::proportional(20.), Color32::PLACEHOLDER); job.wrap = egui::text::TextWrapping::truncate_at_width(room.x); let g = p.layout_job(job); let s = g.size(); p.galley(pos2(o.x - s.x / 2., y), g, k.text.gamma_multiply(clear));
        if !note.is_empty() { p.text(pos2(o.x, y + s.y + 4.), Align2::CENTER_TOP, note, k.small(), k.mute.gamma_multiply(clear)); }
        p.text(pos2(o.x, area.bottom() - 6.), Align2::CENTER_BOTTOM, "Стрелки листают, щелчок по середине берёт", k.small(), k.mute);
        let over = hover.filter(|_| resp.hovered()).and_then(|h| order.iter().rev().find(|(_, q)| q.holds(h)).map(|(i, _)| *i)); if over.is_some() { ui.set_cursor_icon(egui::CursorIcon::PointingHand); }
        if resp.clicked() && let Some(i) = over { if i == at { self.take(&ctx); } else if let Some(r) = &mut self.reel { r.at = i; ctx.request_repaint(); } }
    }

    /// Слова по краям
    fn around(&mut self, ui: &mut egui::Ui, k: &'static Skin, all: Rect) {
        let ctx = ui.ctx().clone(); let (has, free) = (self.photo.is_some(), self.busy.is_none());
        ui.painter().image(self.mark.id(), Rect::from_min_size(all.left_top() + vec2(20., 17.), vec2(34., 34.)), Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)), Color32::WHITE);
        ui.painter().text(all.left_top() + vec2(62., 34.), Align2::LEFT_CENTER, "Urd 400", k.title(), k.text);
        for (i, (s, icon, name)) in STEPS.into_iter().enumerate() { if parts::step(ui, k, all.left_top() + vec2(24., 84. + i as f32 * 50.), icon, name, self.step == s).clicked() { self.go(s, &ctx); } }

        // верхний ряд: прижат вправо, снимок начинается под ним
        let (x, top) = (all.right() - 24. - SIDE, all.top()); let line = top + 34. - k.body().size * 0.62; let leafing = self.reel.is_some();
        let words: Vec<(&str, bool)> = if leafing { vec![("Готово", true), ("Открыть", free), ("Настройки", true)] } else { vec![("Листать", has), ("История", has), ("Открыть", free), ("Сохранить", has && free), ("Настройки", true)] };
        let gap = 26.; let wide: f32 = words.iter().map(|w| ui.painter().layout_no_wrap(w.0.into(), k.body(), k.text).size().x + gap).sum::<f32>() - gap; let mut at = x + SIDE - wide; let mut hit = "";
        for (w, live) in words { let (r, end) = parts::word(ui, k, pos2(at, line), w, live); if r.clicked() { hit = w; } if w == "История" && self.telling { parts::cut(ui.painter(), at - 2., r.rect.bottom() - 3., end - at + 12., 2.4, k.accent); } at = end + gap; }
        match hit { "Листать" => self.leaf(), "Готово" => self.take(&ctx), "История" => { self.telling = !self.telling; self.tale_top = true; } "Открыть" => self.ask(&ctx), "Сохранить" => self.save(&ctx), "Настройки" => self.choosing = true, _ => {} }
        if self.reel.is_some() { return; }
        if self.telling && has { self.story(ui, k, Rect::from_min_max(pos2(x, top + 94.), pos2(x + SIDE, all.bottom() - 62.))); self.foot(ui, k, all); return; }
        ui.painter().text(pos2(x, top + 106.), Align2::LEFT_CENTER, STEPS.iter().find(|s| s.0 == self.step).map_or("", |s| s.2), k.title(), k.text);
        let mut y = top + 136.; let mut tip = "";
        {
            let mut knob = |name: &str, v: &mut f32, lo: f32, hi: f32, home: f32, show: &dyn Fn(f32) -> String| { let r = parts::slider(ui, k, pos2(x, y), SIDE, name, v, lo, hi, home, show); y += 66.; r.changed() };
            let part = history::part; let r = &mut self.recipe;
            match self.step {
                Step::Scene => {
                    knob("Экспозиция", &mut r.ev, -3., 3., 0., &|v| history::signed(v, 1., 1));
                    if !PAPERS[r.paper].blind { for (i, n) in ["Голубой", "Пурпурный", "Жёлтый"].into_iter().enumerate() { knob(n, &mut r.cmy[i], -1., 1., 0., &|v| history::signed(v, 100., 0)); } if FILMS[r.film].mono { tip = "На чёрно-белой это светофильтры: голубой темнит красное, жёлтый небо."; } } else { tip = "Старая эмульсия цвета не различает, стёкла ей не нужны."; }
                }
                Step::Lens => if let Some(l) = r.lens {
                    knob("Диафрагма", &mut r.open, 0., 1., 0.8, &|v| history::stop(l, v));
                    let mut turn = (r.mm / 50.).log2(); if knob("Фокусное", &mut turn, 0.8f32.log2(), 1., 0., &|v| format!("{:.0} мм", 50. * v.exp2())) { r.mm = 50. * turn.exp2(); }
                    let own = self.photo.as_ref().and_then(|p| p.depth()).map_or(1., |d| d.scene); knob("Глубина", &mut r.deep, 0., 1., own, &|v| history::deep(v).into());
                    tip = if self.photo.as_ref().is_some_and(|p| p.depth().is_none()) { "Считаю глубину…" } else { "Щёлкни по снимку: туда и резкость." };
                } else { tip = "Выбери стекло внизу, и фон поплывёт сам."; },
                Step::Grain if FILMS[r.film].is_bare() => tip = "Плёнки и сетки внизу.",
                Step::Grain => {
                    let f = &FILMS[r.film]; let v = &mut self.sizes[r.film]; let mut turn = if *v < 0.5 { -1. } else { v.log2() };
                    if knob(if f.is_mesh() { "Размер узора" } else { "Размер зерна" }, &mut turn, -1., f.most().log2(), f.home().log2(), &|v| if v <= -0.98 { "без него".into() } else { history::size(v.exp2()) }) { *v = if turn <= -0.98 { 0. } else { turn.exp2() }; r.grain = *v >= 0.5; r.grain_size = v.max(0.5); }
                    if f.is_mesh() { knob("Проступает", &mut r.mesh, 0., 1., 0.6, &part); }
                }
                Step::Print => {
                    let p = &PAPERS[r.paper]; if p.textured() { knob("Фактура", &mut r.tex, 0., 1., 0.6, &part); } if p.ages() { knob(if p.id == "three" { "Сдвиг пластинок" } else { "Возраст" }, &mut r.age, 0., 1., 0.35, &part); }
                    if p.edged() { knob("Край", &mut r.edge, 0., 1., 0.6, &part); } if r.paper == MIRROR { knob("Наклон", &mut r.tilt, 0., 1., 0., &part); }
                }
            }
        }
        if has { let plain = self.plain(); let mut at = x; let mut any = false;
            if plain != self.recipe && (self.step == Step::Scene || self.chosen() > 0) { any = true; let (r, end) = parts::word(ui, k, pos2(at, y + 2.), "Без эффекта", true); at = end + 24.; if r.clicked() { self.recipe = plain; self.reveal = true; } }
            if self.recipe != self.tale.nodes[0].recipe { any = true; if parts::word(ui, k, pos2(at, y + 2.), "К оригиналу", true).0.clicked() { self.visit(Some(0)); } }
            if any { y += 40.; } }
        if self.step == Step::Scene && !self.samples.is_empty() && !self.samples.contains(&self.path) { if parts::word(ui, k, pos2(x, y + 2.), "Примеры", true).0.clicked() { self.show_samples(); } y += 40.; }
        if self.step == Step::Lens && let Some(l) = self.recipe.lens { ui.painter().text(pos2(x + SIDE, top + 106.), Align2::RIGHT_CENTER, LENSES[l].name, k.small(), k.mute); }
        let note = match self.step { Step::Scene => "", Step::Lens => self.recipe.lens.map_or("", |l| LENSES[l].note), Step::Grain => FILMS[self.recipe.film].note, Step::Print => PAPERS[self.recipe.paper].note };
        for t in [note, tip] { if !t.is_empty() { let g = ui.painter().layout(t.into(), k.small(), k.mute, SIDE); let h = g.size().y; ui.painter().galley(pos2(x, y), g, k.mute); y += h + 10.; } }
        self.foot(ui, k, all);
    }

    /// Что сейчас происходит
    fn foot(&self, ui: &egui::Ui, k: &'static Skin, all: Rect) {
        let (x, has) = (all.right() - 24. - SIDE, self.photo.is_some()); let foot = pos2(x, all.bottom() - 26.); let p = ui.painter();
        if let Some(b) = self.busy { p.text(foot, Align2::LEFT_BOTTOM, format!("Проявляю {:.0} %", b * 100.), k.body(), k.text); p.hline(x..=x + SIDE, foot.y + 8., egui::Stroke::new(1., k.line)); parts::cut(p, x, foot.y + 8., SIDE * b, 2.4, k.accent); }
        else if !self.word.is_empty() { let g = p.layout(self.word.clone(), k.body(), k.text, SIDE); p.galley(pos2(x, foot.y - g.size().y), g, k.text); }
        else if has && !self.fit { p.text(foot, Align2::LEFT_BOTTOM, format!("Ближе в {:.0} раз", (self.whole_um() / self.look.um).max(1.)), k.body(), k.mute); }
    }

    /// Дерево изменений
    fn story(&mut self, ui: &mut egui::Ui, k: &'static Skin, r: Rect) {
        if r.height() < 24. { return; } let mut to = None; let p = ui.painter(); p.text(pos2(r.left(), r.top() + 12.), Align2::LEFT_CENTER, "История", k.title(), k.text);
        let (back, forth) = (self.tale.back(), self.tale.forth()); let wide = |t: &str| p.layout_no_wrap(t.into(), k.body(), k.text).size().x; let gap = 18.; let x = r.right() - wide("Назад") - gap - wide("Вперёд");
        let (b, end) = parts::word(ui, k, pos2(x, r.top()), "Назад", back.is_some()); if b.clicked() { to = back; } if parts::word(ui, k, pos2(end + gap, r.top()), "Вперёд", forth.is_some()).0.clicked() { to = forth; }
        let list = Rect::from_min_max(r.left_top() + vec2(0., 44.), r.max); if list.height() < 30. { self.visit(to); return; }
        let rows = self.tale.rows(); let (high, step) = (27., 18.); let seen = std::mem::take(&mut self.tale_top);
        ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| egui::ScrollArea::vertical().id_salt("story").auto_shrink([false; 2]).show(ui, |ui| {
            let (area, _) = ui.allocate_exact_size(vec2(list.width() - 12., rows.len() as f32 * high), Sense::hover()); let dot = |i: usize| area.left_top() + vec2(8. + rows[i].lane.min(6) as f32 * step, (i as f32 + 0.5) * high); let p = ui.painter();
            for (i, w) in rows.iter().enumerate() { if let Some(f) = w.from { let (a, b) = (dot(f), dot(i)); let s = egui::Stroke::new(1.5, if self.tale.passed(w.node) { k.accent } else { k.line }); p.line_segment([a, pos2(a.x, b.y)], s); p.line_segment([pos2(a.x, b.y), b], s); } }
            for (i, w) in rows.iter().enumerate() {
                let o = dot(i); let on = w.node == self.tale.now; let line = Rect::from_min_max(pos2(o.x - 8., o.y - high / 2.), pos2(area.right(), o.y + high / 2.)); let resp = ui.interact(line, egui::Id::unique(("story", w.node)), Sense::click()); if resp.hovered() { ui.set_cursor_icon(egui::CursorIcon::PointingHand); }
                let ink = if on || resp.hovered() { k.text } else if self.tale.passed(w.node) { k.soft } else { k.mute }; let p = ui.painter(); p.circle_filled(o, if on { 5.5 } else { 3.5 }, if on || self.tale.passed(w.node) { k.accent } else { k.mute });
                let mut job = egui::text::LayoutJob::simple_singleline(self.tale.nodes[w.node].name.clone(), k.small(), ink); job.wrap = egui::text::TextWrapping::truncate_at_width(area.right() - o.x - 14.); let g = p.layout_job(job); p.galley(pos2(o.x + 14., o.y - g.size().y / 2.), g, ink);
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, &self.tale.nodes[w.node].name)); if resp.clicked() { to = Some(w.node); } if on && seen { ui.scroll_to_rect(line, Some(egui::Align::Center)); }
            }
        }));
        self.visit(to);
    }

    fn whole_um(&self) -> f32 { let (Some(p), Some((s, _))) = (&self.photo, &self.screen) else { return 1. }; let mm = FRAME_UM / p.w.max(p.h) as f32; (p.w as f32 * mm / s.w as f32).max(p.h as f32 * mm / s.h as f32) }

    fn tiles(&mut self, ui: &mut egui::Ui, k: &'static Skin, rect: Rect) {
        if self.photo.is_none() { return; } let ctx = ui.ctx().clone(); if self.step != Step::Scene { let still = !ctx.input(|i| i.pointer.any_down()); self.try_all(still); }
        let n = self.count(); let now = self.chosen(); let one = parts::TILE.x + 8.; let gap = 10.; let wide = n as f32 * (one + gap) - gap; let mut pick = None;
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| egui::ScrollArea::horizontal().id_salt(self.step as u8).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap; let pad = (rect.width() - wide) / 2.; if pad > gap { ui.add_space(pad - gap); }
            for i in 0..n {
                let file; let (name, note, tex) = match self.step {
                    Step::Scene => {
                        let p = &self.shelf[i]; let seen = ui.is_rect_visible(Rect::from_min_size(ui.next_widget_position(), vec2(one, 80.))); if seen && !self.small.contains_key(p) { self.small.insert(p.clone(), None); let _ = self.asked.send(p.clone()); }
                        file = p.file_stem().unwrap_or_default().to_string_lossy().into_owned(); (file.as_str(), "", self.small.get(p).and_then(|t| t.as_ref()).map(|t| t.id()))
                    }
                    Step::Lens => { let (a, b) = i.checked_sub(1).map_or(("Без объектива", "снимок как есть"), |l| (LENSES[l].name.split('/').next().unwrap_or_default(), LENSES[l].note)); (a, b, self.trial.get(i).map(|f| f.1)) }
                    Step::Grain => (FILMS[i].name, FILMS[i].note, self.trial.get(i).map(|f| f.1)),
                    Step::Print => (PAPERS[i].name, PAPERS[i].note, self.trial.get(i).map(|f| f.1)),
                };
                let mut r = parts::tile(ui, k, name, tex, i == now); if !note.is_empty() { r = r.on_hover_text(note); } if r.clicked() { pick = Some(i); } if i == now && self.reveal { r.scroll_to_me(Some(egui::Align::Center)); }
            }
        })));
        self.reveal = false; if let Some(i) = pick { self.choose(i, &ctx); }
    }

    fn skins(&mut self, ctx: &egui::Context) {
        let now = &SKINS[self.skin]; let mut pick = None;
        let m = egui::Modal::new(egui::Id::unique("skins")).frame(egui::Frame::NONE.fill(now.field).stroke(egui::Stroke::new(1., now.line)).inner_margin(26)).show(ctx, |ui| {
            ui.set_width(492.); let title = |ui: &mut egui::Ui, t: &str| ui.label(egui::RichText::new(t).font(now.title()));
            title(ui, "Шкурка"); ui.add_space(8.);
            egui::Grid::new("skins").spacing(vec2(20., 14.)).show(ui, |ui| for (i, s) in SKINS.iter().enumerate() { if parts::sample(ui, now, s, i == self.skin).clicked() { pick = Some(i); } if i % 2 == 1 { ui.end_row(); } });
            ui.add_space(14.); title(ui, "Клавиши"); ui.add_space(6.);
            egui::Grid::new("keys").spacing(vec2(24., 5.)).show(ui, |ui| for (a, b) in [("Пробел", "держать: исходный снимок"), ("Колесо", "ближе и дальше"), ("Двойной щелчок", "к зёрнам и обратно"), ("Стрелки", "соседняя плитка"), ("C", "карусель: выбирать крупно"), ("H", "история"), ("1, 2, 3, 4", "шаги по порядку"), ("F", "один снимок на весь экран"), ("Ctrl Z, Ctrl Shift Z", "назад и вперёд по истории"), ("Ctrl O, Ctrl S", "открыть, сохранить")] { ui.label(egui::RichText::new(a).color(now.text)); ui.label(egui::RichText::new(b).color(now.mute)); ui.end_row(); });
        });
        if m.should_close() || ctx.input(|i| i.key_pressed(Key::Escape)) { self.choosing = false; }
        if let Some(i) = pick { self.skin = i; SKINS[i].wear(ctx); skin::remember(i); }
    }

    fn picture(&mut self, ui: &mut egui::Ui, k: &'static Skin, rect: Rect) {
        let resp = ui.interact(rect, egui::Id::unique("picture"), Sense::click_and_drag()); let ppp = ui.ctx().pixels_per_point(); let rect = Rect::from_min_size((rect.min.to_vec2() * ppp).round().to_pos2() / ppp, rect.size());
        let Some(photo) = self.photo.clone() else { ui.painter().text(rect.center(), Align2::CENTER_CENTER, if self.word == OPENING { OPENING } else { "Перетащи сюда снимок\nили нажми «Открыть»" }, egui::FontId::proportional(24.), k.mute); return };
        let (w, h) = (((rect.width() * ppp) as u32).max(8), ((rect.height() * ppp) as u32).max(8));
        if self.screen.as_ref().is_none_or(|(s, _)| (s.w, s.h) != (w, h)) {
            let s = self.engine.screen(w, h); let mut r = self.target.renderer.write();
            let id = match self.screen.take() { Some((_, id)) => { r.update_egui_texture_from_wgpu_texture(&self.target.device, s.view(), wgpu::FilterMode::Nearest, id); id } None => r.register_native_texture(&self.target.device, s.view(), wgpu::FilterMode::Nearest) };
            self.screen = Some((s, id)); debug_assert_eq!(OUT, wgpu::TextureFormat::Rgba8Unorm);
        }
        // вид
        let mm = FRAME_UM / photo.w.max(photo.h) as f32; let frame = [photo.w as f32 * mm, photo.h as f32 * mm]; let whole = (frame[0] / w as f32).max(frame[1] / h as f32) ;
        let (scroll, pinch, hover) = ui.input(|i| (i.smooth_scroll_delta().y, i.zoom_delta(), i.pointer.hover_pos()));
        if resp.hovered() && (scroll != 0. || pinch != 1.) && let Some(p) = hover {
            let old = if self.fit { whole } else { self.look.um }; let new = (old * (-scroll * 0.006).exp() / pinch).clamp(DEEP, whole);
            if self.fit { self.look.x = 0.5; self.look.y = 0.5; }
            let d = (p - rect.center()) * ppp; self.look.x += d.x * (old - new) / frame[0]; self.look.y += d.y * (old - new) / frame[1]; self.look.um = new; self.fit = new >= whole * 0.999;
        }
        if resp.double_clicked() && let Some(p) = hover { if self.fit { let d = (p - rect.center()) * ppp; self.look = Look { x: 0.5 + d.x * whole / frame[0], y: 0.5 + d.y * whole / frame[1], um: (whole / 16.).max(DEEP) }; self.fit = false; } else { self.fit = true; } }
        if self.step == Step::Lens && !self.alone && resp.clicked() && !resp.double_clicked() && self.recipe.lens.is_some() && let (Some(p), Some(d)) = (resp.interact_pointer_pos(), photo.depth()) {
            let (o, um) = ((p - rect.center()) * ppp, if self.fit { whole } else { self.look.um }); let (cx, cy) = if self.fit { (0.5, 0.5) } else { (self.look.x, self.look.y) }; let (x, y) = (cx + o.x * um / frame[0], cy + o.y * um / frame[1]);
            if (0. ..=1.).contains(&x) && (0. ..=1.).contains(&y) { self.recipe.focus = [x, y, d.at(x, y)]; self.aimed = ui.input(|i| i.time); }
        }
        if resp.dragged() && !self.fit { let d = resp.drag_delta() * ppp; self.look.x -= d.x * self.look.um / frame[0]; self.look.y -= d.y * self.look.um / frame[1]; }
        if self.fit { self.look = Look { x: 0.5, y: 0.5, um: whole }; } else { self.look.um = self.look.um.min(whole); self.look.x = self.look.x.clamp(0., 1.); self.look.y = self.look.y.clamp(0., 1.); }
        // проявка
        let glass = (self.recipe.glass(), photo.depth().is_some()); if self.lit != Some(glass) { self.scene = Some(self.engine.expose(&photo, &self.recipe)); self.lit = Some(glass); self.printed = None; }
        let tone = self.recipe.tone(); if self.printed != Some(tone) && let Some(scene) = &self.scene { self.print = Some(self.engine.develop(&photo, scene, &self.recipe)); self.printed = Some(tone); }
        let (space, dt) = ui.input(|i| (i.key_down(egui::Key::Space), i.unstable_dt));
        if self.ready < 1. { self.portion = if dt < 0.020 { (self.portion * 1.4).min(96.) } else if dt > 0.040 { (self.portion * 0.6).max(1.) } else { self.portion }; }
        let (Some(print), Some((s, id))) = (&self.print, &mut self.screen) else { return };
        if self.busy.is_none() { s.bench = k.field.to_normalized_gamma_f32(); self.ready = self.engine.show(s, &photo, print, &self.recipe, self.look, space, self.portion as u32); if self.ready < 1. { ui.ctx().request_repaint(); } }
        ui.painter().image(*id, rect, egui::Rect::from_min_max(egui::pos2(0., 0.), egui::pos2(1., 1.)), Color32::WHITE);
        let past = (ui.input(|i| i.time) - self.aimed) as f32; if past < 1.4 && self.step == Step::Lens { let f = self.recipe.focus; let at = rect.center() + vec2((f[0] - self.look.x) * frame[0], (f[1] - self.look.y) * frame[1]) / self.look.um / ppp; parts::aim(ui.painter(), at, ((1.4 - past) / 0.5).min(1.)); ui.ctx().request_repaint(); }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone(); self.listen(&ctx); let k = &SKINS[self.skin];
        if let Some(p) = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).find(|p| p.is_file())) { self.open(p, &ctx); }
        if !self.choosing { self.keys(&ctx); }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(k.field)).show(ui, |ui| {
            let all = ui.max_rect(); if self.alone { self.picture(ui, k, all); return; }
            if self.reel.is_some() { self.reel(ui, k, all); self.around(ui, k, all); return; }
            let (left, right) = (all.left() + STEPS_WIDE, all.right() - 24. - SIDE - 28.);
            self.picture(ui, k, Rect::from_min_max(pos2(left, all.top() + 64.), pos2(right, all.bottom() - 156.)));
            self.tiles(ui, k, Rect::from_min_max(pos2(left, all.bottom() - 142.), pos2(right, all.bottom() - 10.)));
            self.around(ui, k, all);
        });
        self.note(&ctx);
        if self.choosing { self.skins(&ctx); }
    }
}

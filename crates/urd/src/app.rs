//! Окно: шаги слева, ручки справа, выбор внизу, снимок посередине. Поверхность одна, ничего не лежит поверх снимка.
use eframe::{egui, egui_wgpu};
use crate::{carousel::{self, Pose, Reel}, crop::{self, Crop}, files, history::{self, History}, keep::{self, Kept, Mark}, library::{self, Act, Library}, parts::{self, Icon, Tool}, scope, skin::{self, SKINS, Skin}};
use egui::{Align2, Color32, Key, Pos2, Rect, Sense, TextureId, Vec2, pos2, vec2};
use std::{collections::HashMap, path::{Path, PathBuf}, sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::{Receiver, Sender, channel}}};
use urd_core::{mat::{FONTS, FORMS, KINDS}, Cut, Engine, Mat, Note, FILMS, FRAME_UM, LENSES, Light, Look, MIRROR, OUT, PAPERS, Photo, Print, Recipe, Scene, Screen, Tone, fx::{self, Fx}, depth::{self, Depth}, wgpu};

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
enum News { Deep(PathBuf, Arc<Depth>), Opened(PathBuf, Result<Pair, String>), Small(PathBuf, Option<image::RgbaImage>), Big(PathBuf, Option<image::RgbaImage>), Progress(f32), Saved(Result<PathBuf, String>), Folder(PathBuf), Many(usize, Vec<String>, PathBuf), Nothing }

type Glass = (Option<(usize, [u32; 6])>, bool);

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
    /// инструменты: кадр, пипетка, граница между «до» и «после»; `open`: какие разделы справа раскрыты
    crop: Option<Crop>, picking: bool, split: Option<f32>, sliding: bool, open: u32,
    /// какая сторона цветов раскрыта (тон, насыщенность, яркость); гистограмма или волна: для чего посчитана, когда, маленький экран и картинка, есть ли провалы и пересветы; `warn`: отметить их на снимке
    side: usize, wave: bool, scope: Option<(Recipe, bool, bool)>, scope_at: f64, scope_screen: Option<Screen>, scope_map: Option<egui::TextureHandle>, clipped: (bool, bool), warn: bool,
    /// сетка снимков; `stop`: сохранение пачки просили прервать
    lib: Library, stop: Arc<AtomicBool>,
    /// рамка: пробы на каждую, для чего они сделаны, цвета самого снимка; `pen`: какая подпись выбрана, `held_note`: какую тащат и за какое место
    frames: Vec<(Screen, TextureId)>, framed: Option<Recipe>, own_tints: Vec<urd_core::mat::Rgb>, pen: usize, held_note: Option<(usize, [f32; 2])>, outline: Option<Vec<Pos2>>, wrote: bool,
    /// приметы снимков с правками; что записано об открытом: снимок, узел, сколько узлов, рецепт; `stay`: снимок с прошлого раза открывается, не закрывая сетку; что записано о месте, где остановились, и когда
    marks: HashMap<PathBuf, Mark>, held: Option<(PathBuf, usize, usize, Recipe, bool)>, stay: bool, left: (String, f64),
}

pub fn run(first: Option<PathBuf>) -> eframe::Result {
    let opt = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_title("Urd 400").with_app_id("urd-400").with_icon(eframe::icon_data::from_png_bytes(include_bytes!("icon.png")).unwrap_or_default()).with_inner_size([1280., 780.]).with_min_inner_size([860., 560.]), renderer: eframe::Renderer::Wgpu, ..Default::default() };
    eframe::run_native("Urd 400", opt, Box::new(move |cc| {
        let target = cc.wgpu_render_state.clone().ok_or("нет доступа к видеокарте")?;
        let worn = skin::last(); SKINS[worn].wear(&cc.egui_ctx); let (tx, rx) = channel(); let (asked, queue) = channel::<PathBuf>();
        let (back, ctx) = (tx.clone(), cc.egui_ctx.clone());
        std::thread::spawn(move || { for p in queue { let s = files::thumb(&p).map(|i| files::small(&i)); if back.send(News::Small(p, s)).is_err() { break; } ctx.request_repaint(); } });
        let mark = image::load_from_memory(include_bytes!("mark.png"))?.into_rgba8(); let mark = cc.egui_ctx.load_texture("mark", egui::ColorImage::from_rgba_unmultiplied([mark.width() as usize, mark.height() as usize], &mark), egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR });
        let (mut kept, mut marks) = (HashMap::new(), HashMap::new()); for (p, k) in keep::all() { marks.insert(p.clone(), k.mark); kept.insert(p, (k.tale, k.ready)); } let edits = marks.iter().map(|(p, m)| (*m, p.clone())).collect();
        let mut app = App { mark, engine: Arc::new(Engine::new(target.device.clone(), target.queue.clone())), target, photo: None, full: None, path: PathBuf::new(), scene: None, print: None, lit: None, printed: None, recipe: Recipe::default(), sizes: std::array::from_fn(|i| FILMS[i].home()), aimed: -9., look: Look { x: 0.5, y: 0.5, um: 1. }, fit: true, screen: None, portion: 4., ready: 1., tx, rx, busy: None, word: String::new(), skin: worn, choosing: false, step: Step::Grain, alone: false, shelf: vec![], small: HashMap::new(), asked, reveal: false, tiny: None, trial: vec![], tried: None, reel: None, mid: None, cards: vec![], dealt: None, big: HashMap::new(), loading: vec![], samples: files::samples(), kept, knew: false, tale: History::new(Recipe::default()), tale_top: true, telling: false, crop: None, picking: false, split: None, sliding: false, open: 0b11 << 20 | 0b11_1001, side: 0, wave: false, scope: None, scope_at: 0., scope_screen: None, scope_map: None, clipped: (false, false), warn: false, lib: Library::new(&cc.egui_ctx, files::samples().first().and_then(|p| p.parent()).map(PathBuf::from), edits), stop: Arc::default(), frames: vec![], framed: None, own_tints: vec![], pen: 0, held_note: None, outline: None, wrote: false, marks, held: None, stay: false, left: (String::new(), 0.) };
        let (last, grid) = app.resume(); if let Some(p) = first { app.step = Step::Scene; app.open(p, &cc.egui_ctx); } else if let Some(p) = last { app.word = OPENING.into(); app.stay = grid; if grid { app.show_shots(&cc.egui_ctx); } app.open(p, &cc.egui_ctx); } else { app.step = Step::Scene; if app.lib.folders.is_empty() { app.show_samples(); } else { app.show_shots(&cc.egui_ctx); } }
        Ok(Box::new(app))
    }))
}

fn read(p: &Path) -> Result<Pair, String> { files::open(p).map(|i| { let s = files::small(&i); (i, s) }) }
fn picture_of(ctx: &egui::Context, i: &image::RgbaImage) -> egui::TextureHandle { ctx.load_texture("small", egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i), egui::TextureOptions::LINEAR) }

/// Имя готового снимка: прежнее и то, чем он стал
fn saved_as(p: &Path, r: &Recipe) -> String { format!("{} {}", p.file_stem().unwrap_or_default().to_string_lossy(), if r.paper > 0 { PAPERS[r.paper].name } else if r.film > 0 { FILMS[r.film].name } else { "Urd" }) }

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
        let name = format!("{}.jpg", saved_as(&self.path, &r)); let dir = self.path.parent().map(PathBuf::from).unwrap_or_default();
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
                self.photo = Some(Arc::new(self.engine.load(&img, VIEW))); self.tiny = Some(self.engine.load(&small, VIEW)); self.lit = None; self.tried = None; self.framed = None; self.own_tints = tints(&small); self.pen = 0; self.held_note = None; self.mid = None; self.dealt = None; self.reel = None; self.crop = None; self.picking = false; self.scope = None; self.fit = true; self.word.clear(); let stay = std::mem::take(&mut self.stay) && self.lib.on; self.lib.on = false;
                let full = Arc::new(img); self.full = Some(full.clone()); let (tx, wake, q) = (self.tx.clone(), ctx.clone(), p.clone()); std::thread::spawn(move || { let d = Arc::new(depth::look(&full)); let _ = tx.send(News::Deep(q, d)); wake.request_repaint(); });
                if !self.shelf.contains(&p) { self.shelf = files::beside(&p); self.small.clear(); }
                self.small.insert(p.clone(), Some(picture_of(ctx, &small))); self.path = p; self.reveal = true; self.held = Some(self.state()); if stay { self.show_shots(ctx); }
            }
            News::Deep(p, d) => if p == self.path && let (Some(photo), Some(tiny)) = (&self.photo, &self.tiny) { if !self.knew { self.recipe.focus = d.subject(); self.recipe.deep = d.scene; self.tale.learn(d.subject(), d.scene); } self.engine.attach(tiny, Arc::new(d.cover(files::SMALL.0 as usize, files::SMALL.1 as usize, files::TOP))); if let Some(m) = &self.mid { self.engine.attach(m, d.clone()); } self.engine.attach(photo, d); }
            News::Opened(_, Err(e)) => self.word = e,
            News::Small(p, s) => { if let Some(s) = s { self.small.insert(p, Some(picture_of(ctx, &s))); } }
            News::Big(p, b) => { self.loading.retain(|q| *q != p); let t = b.map(|b| ctx.load_texture("big", egui::ColorImage::from_rgba_unmultiplied([b.width() as usize, b.height() as usize], &b), egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR })); self.big.insert(p, t); }
            News::Progress(k) => self.busy = Some(k),
            News::Saved(r) => { self.busy = None; self.word = match r { Ok(p) => format!("Сохранено: {}", p.file_name().unwrap_or_default().to_string_lossy()), Err(e) => e }; }
            News::Folder(d) => { self.busy = None; self.lib.add(d, ctx); }
            News::Many(n, bad, dir) => { self.busy = None; self.word = if n == 0 && bad.is_empty() { "Остановлено".into() } else { format!("Сохранено в «{}»: {}", dir.file_name().unwrap_or_default().to_string_lossy(), library::count(n)) }; if let Some(b) = bad.first() { self.word += &if bad.len() == 1 { format!("\n{b}") } else { format!("\nНе получилось: {}. {b}", bad.len()) }; } }
            News::Nothing => self.busy = None,
        } }
    }

    /// Берёт рецепт из дерева
    fn wear(&mut self) { self.recipe = *self.tale.recipe(); let r = &self.recipe; if !FILMS[r.film].is_bare() { self.sizes[r.film] = if r.grain { r.grain_size } else { 0. }; } self.tale_top = true; }
    fn visit(&mut self, i: Option<usize>) { if let Some(i) = i { self.tale.go(i); self.wear(); self.reveal = true; } }
    /// Записывает правку, когда рука её отпустила
    fn note(&mut self, ctx: &egui::Context) { if self.photo.is_some() && self.crop.is_none() && !ctx.input(|i| i.pointer.any_down()) && self.tale.note(&self.recipe, ctx.input(|i| i.time)) { self.tale_top = true; ctx.request_repaint(); } }
    // ---- инструменты
    fn start_crop(&mut self) { if let Some(p) = &self.photo { let k = FRAME_UM / p.w.max(p.h) as f32; self.crop = Some(Crop::new(&self.recipe, [p.w as f32 * k, p.h as f32 * k])); self.fit = true; self.telling = false; self.picking = false; } }
    fn end_crop(&mut self, keep: bool) { if let Some(c) = self.crop.take() { if !keep { self.recipe = c.was; } self.fit = true; } }
    fn use_tool(&mut self, t: Tool, ctx: &egui::Context) {
        if t == Tool::Shots { self.end_crop(true); if self.lib.on { self.lib.on = false; self.reveal = true; } else { self.show_shots(ctx); } return; }
        if t == Tool::Crop && self.crop.is_none() { self.start_crop(); return; } self.end_crop(true);
        match t {
            Tool::Crop | Tool::Shots | Tool::TurnBack | Tool::TurnOn | Tool::Mirror | Tool::MirrorDown => {} Tool::Leaf => self.leaf(), Tool::Pick => self.picking = !self.picking, Tool::Split => { self.split = if self.split.is_some() { None } else { Some(0.5) }; self.picking = false; }
            Tool::Fit => self.fit = true, Tool::One => { let long = self.full.as_ref().map_or(1, |f| f.width().max(f.height())); if self.fit { (self.look.x, self.look.y) = (0.5, 0.5); } self.look.um = (FRAME_UM / long as f32).min(self.whole_um()); self.fit = false; }
            Tool::Story => { self.telling = !self.telling; self.tale_top = true; } Tool::Back => self.visit(self.tale.back()), Tool::Forth => self.visit(self.tale.forth()), Tool::Open => self.ask(ctx), Tool::Save => self.save(ctx), Tool::Done => self.take(ctx),
        }
    }
    /// Пипетка: это место должно быть серым
    fn pick_grey(&mut self, f: [f32; 2]) {
        let Some(img) = &self.full else { return }; let (w, h) = img.dimensions(); let n = (w.max(h) / 300).max(2) as i32; let (x, y) = ((f[0] * w as f32) as i32, (f[1] * h as f32) as i32); let mut a = [0f32; 3]; let mut c = 0.;
        for j in -n..=n { for i in -n..=n { let (x, y) = (x + i, y + j); if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 { continue; } let p = img.get_pixel(x as u32, y as u32); for k in 0..3 { let v = p[k] as f32 / 255.; a[k] += if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }; } c += 1.; } }
        if c > 0. { self.recipe.light.grey(a.map(|v| v / c)); self.picking = false; self.open |= 2; if self.step != Step::Scene { self.step = Step::Scene; self.reveal = true; } }
    }

    /// Как этот шаг выглядит без эффекта
    fn plain(&self) -> Recipe { let (r, d) = (self.recipe, Recipe::default()); match self.step { Step::Scene => Recipe { ev: 0., cmy: [0.; 3], light: Light::default(), fx: Fx::default(), mute: 0, ..r }, Step::Lens => Recipe { lens: None, ..r }, Step::Grain => Recipe { film: 0, grain: true, grain_size: 1., ..r }, Step::Print => Recipe { paper: 0, mat: Mat::default(), tex: d.tex, age: d.age, edge: d.edge, tilt: d.tilt, ..r } } }

    /// Рецепт, в котором на этом шаге выбрано `i`
    fn with(&self, i: usize) -> Recipe {
        let mut r = self.recipe; match self.step { Step::Scene => {} Step::Lens => r.lens = i.checked_sub(1), Step::Grain => { r.film = i; r.grain_size = self.sizes[i].max(0.5); r.grain = self.sizes[i] >= 0.5; } Step::Print => r.paper = i } r
    }
    fn chosen(&self) -> usize { match self.step { Step::Scene => self.shelf.iter().position(|p| *p == self.path).unwrap_or(0), Step::Lens => self.recipe.lens.map_or(0, |l| l + 1), Step::Grain => self.recipe.film, Step::Print => self.recipe.paper } }
    fn count(&self) -> usize { match self.step { Step::Scene => self.shelf.len(), Step::Lens => LENSES.len() + 1, Step::Grain => FILMS.len(), Step::Print => PAPERS.len() } }

    /// Снимок на каждой плитке: проявляется заново, когда меняется что-то ещё
    fn try_all(&mut self, still: bool) {
        let Some(tiny) = &self.tiny else { return }; let base = self.with(0); let key = (self.step, Recipe { grain_size: if self.step == Step::Grain { self.sizes.iter().sum() } else { 1. }, grain: false, cut: Cut::default(), mat: Mat::default(), ..base }, tiny.depth().is_some()); let new = self.tried.is_none_or(|t| t.0 != self.step); if self.tried == Some(key) || (!still && !new) { return; }
        let n = self.count(); if self.trial.len() < n { let mut r = self.target.renderer.write(); while self.trial.len() < n { let s = self.engine.screen(files::SMALL.0, files::SMALL.1); let id = r.register_native_texture(&self.target.device, s.view(), wgpu::FilterMode::Linear); self.trial.push((s, id)); } }
        let rs: Vec<Recipe> = (0..n).map(|i| { let mut r = self.with(i); r.cut = Cut::default(); r.focus = [0.5, 0.45, r.focus[2]]; r.edge *= 0.6; r.mat = Mat::default(); r.grain &= self.step == Step::Grain && FILMS[r.film].is_mesh(); r }).collect();
        for (r, (s, _)) in rs.iter().zip(&mut self.trial) { let scene = self.engine.expose(tiny, r); let print = self.engine.develop(tiny, &scene, r); while self.engine.show(s, tiny, &print, r, if r.grain { Look { x: 0.5, y: 0.5, um: PIECE * FRAME_UM / files::SMALL.0 as f32 } } else { Look { x: 0.5, y: 0.5, um: FRAME_UM / files::SMALL.0 as f32 } }, 0., 64) < 1. {} }
        self.tried = Some(key);
    }

    /// Снимок в каждой рамке: одна печать на все
    fn try_frames(&mut self) {
        let Some(tiny) = &self.tiny else { return }; let base = Recipe { grain: false, cut: Cut::default(), mat: Mat::default(), focus: [0.5, 0.45, self.recipe.focus[2]], ..self.recipe }; if self.framed == Some(base) { return; } let n = KINDS.len(); let ppp = 2;
        if self.frames.len() < n { let mut r = self.target.renderer.write(); while self.frames.len() < n { let s = self.engine.screen(FRAME.x as u32 * ppp, FRAME.y as u32 * ppp); let id = r.register_native_texture(&self.target.device, s.view(), wgpu::FilterMode::Linear); self.frames.push((s, id)); } }
        let print = self.engine.develop(tiny, &self.engine.expose(tiny, &base), &base); let bench = SKINS[self.skin].field.to_normalized_gamma_f32();
        for (i, (s, _)) in self.frames.iter_mut().enumerate() { let r = Recipe { mat: Mat { kind: i as u8, tint: KINDS[i].tint, ..Mat::default() }, ..base }; let b = r.board(tiny.w, tiny.h).s; s.bench = bench; let um = (b[0] / s.w as f32).max(b[1] / s.h as f32); while self.engine.show(s, tiny, &print, &r, Look { x: 0.5, y: 0.5, um }, 0., 64) < 1. {} } self.framed = Some(base);
    }

    /// Подпись берут прямо на листе и ведут куда нужно. Возвращает, занята ли рука
    fn move_note(&mut self, ui: &egui::Ui, resp: &egui::Response, b: &urd_core::Board, rect: Rect, ppp: f32, look: Look) -> bool {
        let to = |p: Pos2| { let o = (p - rect.center()) * ppp; [look.x * b.s[0] + o.x * look.um, look.y * b.s[1] + o.y * look.um] }; let from = |p: [f32; 2]| rect.center() + vec2(p[0] - look.x * b.s[0], p[1] - look.y * b.s[1]) / look.um / ppp;
        let over = |p: Pos2| { let q = to(p); (0..self.recipe.mat.notes.len()).rev().find(|i| self.recipe.mat.notes[*i].is_some_and(|n| { let c = b.corners(&n); let side = |a: [f32; 2], b: [f32; 2]| (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]); (0..4).all(|i| side(c[i], c[(i + 1) % 4]) > -8. * look.um * ((c[i][0] - c[(i + 1) % 4][0]).hypot(c[i][1] - c[(i + 1) % 4][1]))) })) };
        if (resp.drag_started() || resp.clicked()) && let Some(id) = ui.memory(|m| m.focused()) { ui.memory_mut(|m| m.surrender_focus(id)); }
        if resp.drag_started() { self.held_note = ui.input(|i| i.pointer.press_origin()).and_then(|p| { let i = over(p)?; let n = self.recipe.mat.notes[i]?; let q = to(p); Some((i, [n.at[0] * b.s[0] - q[0], n.at[1] * b.s[1] - q[1]])) }); if let Some((i, _)) = self.held_note { self.pen = i; } }
        let hover = resp.hover_pos().and_then(over); if self.held_note.is_some() { ui.set_cursor_icon(egui::CursorIcon::Grabbing); } else if hover.is_some() { ui.set_cursor_icon(egui::CursorIcon::Grab); } if resp.clicked() && let Some(i) = hover { self.pen = i; }
        // у середины снимка подпись прилипает к ней
        if let Some((i, d)) = self.held_note { if let (Some(n), Some(p)) = (&mut self.recipe.mat.notes[i], resp.interact_pointer_pos()) { let q = to(p); let mut x = q[0] + d[0]; let mid = b.at[0] + b.win.s[0] / 2.; if (x - mid).abs() < 9. * look.um * ppp { x = mid; } n.at = [(x / b.s[0]).clamp(0.02, 0.98), ((q[1] + d[1]) / b.s[1]).clamp(0.02, 0.98)]; } }
        if let Some(i) = self.held_note.map(|h| h.0).or(hover) && let Some(n) = &self.recipe.mat.notes[i] { let c: Vec<Pos2> = b.corners(n).map(from).to_vec(); self.outline = Some(c); }
        let busy = self.held_note.is_some(); if !ui.input(|i| i.pointer.any_down()) { self.held_note = None; } busy
    }

    fn choose(&mut self, i: usize, ctx: &egui::Context) { if self.step == Step::Scene { if let Some(p) = self.shelf.get(i).filter(|p| **p != self.path) { self.open(p.clone(), ctx); } } else { self.recipe = self.with(i); } }
    fn turn(&mut self, d: i32, ctx: &egui::Context) { let i = self.chosen() as i32 + d; if i >= 0 && (i as usize) < self.count() { self.choose(i as usize, ctx); self.reveal = true; } }

    fn keys(&mut self, ctx: &egui::Context) {
        if ctx.text_edit_focused() || std::mem::take(&mut self.wrote) { return; } let free = ctx.memory(|m| m.focused()).is_none(); // смотрим, что было зажато в миг нажатия: к концу кадра Ctrl уже могли отпустить
        let key = |k: Key, f: &dyn Fn(egui::Modifiers) -> bool| ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { key, pressed: true, modifiers, .. } if *key == k && f(*modifiers)))); let hit = |k: Key| key(k, &|m| !m.any()); let with = |k: Key| key(k, &|m| m.command && !m.shift);
        if with(Key::O) && self.busy.is_none() { self.use_tool(Tool::Open, ctx); } if hit(Key::G) && !self.alone { self.use_tool(Tool::Shots, ctx); return; }
        if self.lib.on { let a = self.lib.keys(ctx); if let Some(a) = a { self.act(a, ctx); } if !self.lib.on { self.reveal = true; if self.photo.is_none() { self.show_samples(); } } return; }
        if with(Key::S) && self.busy.is_none() { self.use_tool(Tool::Save, ctx); }
        if self.reel.is_none() && self.crop.is_none() { if with(Key::Z) { self.visit(self.tale.back()); } else if with(Key::Y) || key(Key::Z, &|m| m.command && m.shift) { self.visit(self.tale.forth()); } }
        if self.reel.is_some() { self.reel_keys(ctx); return; }
        if self.crop.is_some() { if hit(Key::Enter) || hit(Key::R) { self.end_crop(true); } else if hit(Key::Escape) { self.end_crop(false); } for (k, s) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4].into_iter().zip(STEPS) { if hit(k) { self.go(s.0, ctx); } } return; }
        if self.photo.is_some() && !self.alone { for (k, t) in [(Key::R, Tool::Crop), (Key::W, Tool::Pick), (Key::Y, Tool::Split), (Key::Z, if self.fit { Tool::One } else { Tool::Fit })] { if hit(k) { self.use_tool(t, ctx); } } if hit(Key::Escape) { self.picking = false; self.split = None; } }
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
        self.end_crop(true); self.picking = false; self.lib.on = false;
        if self.reel.is_some() && self.photo.is_none() { self.take(ctx); } self.step = s; self.telling = false; self.reveal = true;
        if self.reel.is_some() { self.home(); let at = self.chosen(); if let Some(r) = &mut self.reel { r.jump(at); } }
    }
    fn reel_keys(&mut self, ctx: &egui::Context) {
        let hit = |k: Key| ctx.input(|i| i.key_pressed(k) && !i.modifiers.any()); let n = self.count(); let d = hit(Key::ArrowRight) as i32 - hit(Key::ArrowLeft) as i32;
        if let Some(r) = &mut self.reel { r.shift(d + if hit(Key::End) { n as i32 } else if hit(Key::Home) { -(n as i32) } else { 0 }, n); }
        for (k, s) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4].into_iter().zip(STEPS) { if hit(k) { self.go(s.0, ctx); return; } }
        if hit(Key::Escape) { self.leave(ctx); } else if hit(Key::Enter) || hit(Key::C) { self.take(ctx); }
    }

    // ---- память между запусками
    fn state(&self) -> (PathBuf, usize, usize, Recipe, bool) { (self.path.clone(), self.tale.now, self.tale.nodes.len(), *self.tale.recipe(), self.knew || self.photo.as_ref().is_some_and(|p| p.depth().is_some())) }
    /// Записывает историю открытого снимка, если в ней что-то новое
    fn hold(&mut self) {
        if self.photo.is_none() { return; } let s = self.state(); if self.held.as_ref() == Some(&s) { return; } let ready = s.4; self.held = Some(s); if self.tale.nodes.len() < 2 { return; }
        let p = self.path.clone(); if let Some(m) = self.mark_of(&p) && !keep::put(&p, &Kept { tale: self.tale.clone(), ready, mark: m }) { self.word = "Правки не записались: проверь место на диске".into(); }
    }
    fn mark_of(&mut self, p: &Path) -> Option<Mark> { if let Some(m) = self.marks.get(p) { return Some(*m); } let m = keep::mark(p)?; self.marks.insert(p.to_path_buf(), m); Some(m) }
    fn write_down(&mut self, p: &Path) { let Some(m) = self.mark_of(p) else { return }; if let Some((t, ready)) = self.kept.get(p) { keep::put(p, &Kept { tale: t.clone(), ready: *ready, mark: m }); } }
    /// Правки снимка, который переложили, идут за ним
    fn follow(&mut self) {
        for (old, new) in std::mem::take(&mut self.lib.moved) { if new == self.path && self.photo.is_some() || self.kept.contains_key(&new) { continue; } let Some(k) = self.kept.get(&old).cloned() else { continue }; self.kept.insert(new.clone(), k); self.write_down(&new); if self.lib.on { self.tale_edits(); } }
    }
    /// Где остановились: снимок, шаг и сетка
    fn leave_mark(&mut self, now: f64, wake: Option<&egui::Context>) {
        if self.stay || self.word == OPENING { return; } let step = STEPS.iter().position(|s| s.0 == self.step).unwrap_or(0);
        let s = format!("photo={}\nstep={step}\ngrid={}\nwave={}\n{}", if self.photo.is_some() { keep::plain(&self.path).unwrap_or("") } else { "" }, self.lib.on as u8, self.wave as u8, self.lib.session()); if s == self.left.0 { return; }
        if let Some(ctx) = wake && now - self.left.1 < 1. { ctx.request_repaint_after(std::time::Duration::from_secs(1)); return; } keep::store("session", s.clone()); self.left = (s, now);
    }
    fn resume(&mut self) -> (Option<PathBuf>, bool) {
        let (mut photo, mut grid) = (None, false); for l in keep::lines("session") { let Some((k, v)) = l.split_once('=') else { continue }; match k { "photo" => photo = Some(PathBuf::from(v)).filter(|p| p.is_file()), "step" => self.step = STEPS.get(v.parse::<usize>().unwrap_or(0)).map_or(Step::Scene, |s| s.0), "grid" => grid = v == "1", "wave" => self.wave = v == "1", _ => self.lib.resume(k, v) } } (photo, grid)
    }

    // ---- снимки
    fn show_shots(&mut self, ctx: &egui::Context) { self.reel = None; self.telling = false; self.picking = false; self.split = None; self.word.clear(); self.tale_edits(); self.lib.enter(ctx, &self.path); }
    /// Какие снимки с правками и какими они стали
    fn tale_edits(&mut self) {
        let one = |t: &History| (*t.recipe() != t.nodes[0].recipe).then(|| *t.recipe()); let mut v: HashMap<PathBuf, Recipe> = self.kept.iter().filter_map(|(p, (t, _))| Some((p.clone(), one(t)?))).collect();
        if self.photo.is_some() && self.recipe != self.tale.nodes[0].recipe { v.insert(self.path.clone(), self.recipe); } self.lib.looks.retain(|p, _| v.contains_key(p)); self.lib.edited = v; self.lib.refresh();
    }
    fn act(&mut self, a: Act, ctx: &egui::Context) {
        match a {
            Act::Open(p) => { self.stay = false; self.lib.on = false; self.step = Step::Scene; self.reveal = true; self.shelf = self.lib.paths(); if p != self.path { if self.photo.is_none() { self.word = OPENING.into(); } self.open(p, ctx); } }
            Act::Add => { let (tx, ctx) = (self.tx.clone(), ctx.clone()); std::thread::spawn(move || { let _ = tx.send(rfd::FileDialog::new().set_title("Папка со снимками").pick_folder().map_or(News::Nothing, News::Folder)); ctx.request_repaint(); }); }
            // кадр, наводка и глубина у каждого снимка свои
            Act::Same(who) => { let now = ctx.input(|i| i.time); for p in &who { let (t, _) = self.kept.entry(p.clone()).or_insert_with(|| (History::new(Recipe::default()), false)); let own = *t.recipe(); t.note(&Recipe { cut: own.cut, focus: own.focus, deep: own.deep, mat: Mat { notes: own.mat.notes, date: if self.recipe.mat.date == 0 { 0 } else { files::shot(p) }, ..self.recipe.mat }, ..self.recipe }, now); } for p in &who { self.write_down(p); } self.tale_edits(); self.word = format!("Настройки взяли {}", library::count(who.len())); }
            Act::Save(who) => self.save_many(who, ctx), Act::Stop => self.stop.store(true, Ordering::Relaxed),
        }
    }
    /// Проявляет пачку снимков, каждый со своими правками
    fn save_many(&mut self, who: Vec<PathBuf>, ctx: &egui::Context) {
        let list: Vec<(PathBuf, Recipe, bool)> = who.into_iter().map(|p| if p == self.path && self.photo.is_some() { let ready = self.knew || self.photo.as_ref().is_some_and(|p| p.depth().is_some()); (p, self.recipe, ready) } else { let (r, ready) = self.kept.get(&p).map_or((Recipe::default(), false), |(t, k)| (*t.recipe(), *k)); (p, r, ready) }).collect();
        self.busy = Some(0.); self.word.clear(); self.stop.store(false, Ordering::Relaxed); let (tx, ctx, engine, stop, dir) = (self.tx.clone(), ctx.clone(), self.engine.clone(), self.stop.clone(), self.path.parent().map(PathBuf::from).unwrap_or_default());
        std::thread::spawn(move || {
            let mut d = rfd::FileDialog::new().set_title("Куда сохранить снимки"); if dir.is_dir() { d = d.set_directory(dir); } let Some(dir) = d.pick_folder() else { let _ = tx.send(News::Nothing); ctx.request_repaint(); return }; let (mut n, mut bad, all) = (0, vec![], list.len() as f32);
            for (i, (p, mut r, ready)) in list.into_iter().enumerate() {
                if stop.load(Ordering::Relaxed) { break; } let tell = |k: f32| { let _ = tx.send(News::Progress((i as f32 + k) / all)); ctx.request_repaint(); !stop.load(Ordering::Relaxed) }; tell(0.);
                let img = match files::open(&p) { Ok(i) => i, Err(e) => { bad.push(e); continue; } }; let big = engine.load(&img, 8192);
                if r.lens.is_some() || r.fx[fx::HAZE] != 0. { let d = depth::look(&img); if !ready { r.focus = d.subject(); r.deep = d.scene; } engine.attach(&big, Arc::new(d)); }
                let Some(done) = engine.render(&big, &r, tell) else { break }; match files::save(&done, &files::free_name(&dir, &saved_as(&p, &r), "jpg")) { Ok(()) => n += 1, Err(e) => bad.push(e) }
            }
            let _ = tx.send(News::Many(n, bad, dir)); ctx.request_repaint();
        });
    }
    /// Проявляет в сетке один из видимых снимков с правками за раз
    fn dress_one(&mut self, ctx: &egui::Context) {
        let Some((p, r)) = self.lib.seen.iter().find_map(|p| self.lib.edited.get(p).filter(|r| self.lib.looks.get(p).is_none_or(|l| l.0 != **r)).map(|r| (p.clone(), *r))) else { return };
        let Some(img) = files::thumb(&p) else { self.lib.edited.remove(&p); return }; let small = self.engine.load(&img, VIEW); if p == self.path && let Some(d) = self.photo.as_ref().and_then(|p| p.depth()) { self.engine.attach(&small, d.clone()); }
        let go = Recipe { grain: false, ..r }; let w = go.board(small.w, small.h).s; let k = 440. / w[0].max(w[1]); let mut s = self.engine.screen(((w[0] * k) as u32).max(8), ((w[1] * k) as u32).max(8)); let print = self.engine.develop(&small, &self.engine.expose(&small, &go), &go);
        let look = Look { x: 0.5, y: 0.5, um: (w[0] / s.w as f32).min(w[1] / s.h as f32) }; while self.engine.show(&mut s, &small, &print, &go, look, 0., 64) < 1. {} let t = picture_of(ctx, &self.engine.grab(&s)); self.lib.looks.insert(p, (r, t)); ctx.request_repaint();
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
        let mut r = self.with(i).unframed(); let (Some(m), c) = (&self.mid, &mut self.cards[i]) else { return }; let win = r.window(m.w, m.h);
        let dt = ctx.input(|i| i.unstable_dt); self.portion = if dt < 0.020 { (self.portion * 1.4).min(96.) } else if dt > 0.040 { (self.portion * 0.6).max(1.) } else { self.portion };
        if c.print.is_none() { c.print = Some(self.engine.develop(m, &self.engine.expose(m, &r), &r)); }
        if let Some(print) = &c.print { let um = (win.s[0] / w as f32).min(win.s[1] / h as f32); let first = c.ready == 0. && r.grain; if first { r.grain = false; } let done = self.engine.show(&mut c.screen, m, print, &r, Look { x: 0.5, y: 0.5, um }, 0., self.portion as u32); c.ready = if first { 0.01 } else { done.max(0.01) }; } if c.ready >= 1. { c.print = None; }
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
        let own = self.photo.as_ref().map(|p| even({ let s = self.recipe.window(p.w, p.h).s; carousel::fit(vec2(s[0], s[1]), room) }));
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
        let name = ui.painter().text(all.left_top() + vec2(62., 34.), Align2::LEFT_CENTER, "Urd 400", k.title(), k.text); let r = ui.interact(Rect::from_min_max(all.left_top() + vec2(16., 12.), pos2(name.right() + 8., all.top() + 58.)), egui::Id::unique("settings"), Sense::click());
        if r.hovered() { ui.set_cursor_icon(egui::CursorIcon::PointingHand); parts::cut(ui.painter(), name.left() - 2., name.bottom() + 2., name.width() + 14., 2.4, k.accent); } r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Настройки")); if r.on_hover_text("Настройки").clicked() { self.choosing = true; }
        for (i, (s, icon, name)) in STEPS.into_iter().enumerate() { if parts::step(ui, k, all.left_top() + vec2(24., 84. + i as f32 * 50.), icon, name, self.step == s && !self.lib.on).clicked() { self.go(s, &ctx); } }

        // верхний ряд: прижат вправо, снимок начинается под ним
        let (x, top) = (all.right() - 24. - SIDE, all.top());
        let groups: Vec<Vec<(Tool, &str, bool, bool)>> = if self.lib.on { vec![vec![(Tool::Shots, "Назад к снимку (G)", true, true)], vec![(Tool::Open, "Открыть (Ctrl O)", free, false)]] } else if self.reel.is_some() { vec![vec![(Tool::Shots, "Снимки (G)", true, false)], vec![(Tool::Done, "Взять (Enter)", true, false)], vec![(Tool::Open, "Открыть (Ctrl O)", free, false)]] } else { vec![
            vec![(Tool::Shots, "Снимки (G)", true, false), (Tool::Leaf, "Листать (C)", has, false)], vec![(Tool::Crop, "Кадр (R)", has, self.crop.is_some()), (Tool::Pick, "Баланс белого: ткни в серое (W)", has, self.picking)],
            vec![(Tool::Split, "До и после (Y)", has, self.split.is_some()), (Tool::Fit, "Вписать (Z)", has, false), (Tool::One, "Точка в точку (Z)", has, false)],
            vec![(Tool::Back, "Назад (Ctrl Z)", has && self.tale.back().is_some(), false), (Tool::Forth, "Вперёд (Ctrl Shift Z)", has && self.tale.forth().is_some(), false), (Tool::Story, "История (H)", has, self.telling)],
            vec![(Tool::Open, "Открыть (Ctrl O)", free, false), (Tool::Save, "Сохранить (Ctrl S)", has && free, false)]] };
        let gap = 21.; let wide = groups.iter().map(|g| g.len() as f32 * parts::TOOL + gap).sum::<f32>() - gap; let mut at = x + SIDE - wide + 6.; let mut hit = None;
        for (i, g) in groups.iter().enumerate() { if i > 0 { ui.painter().vline(at + gap / 2., top + 22.0..=top + 46., egui::Stroke::new(1., k.line)); at += gap; } for (t, name, live, on) in g { if parts::tool(ui, k, pos2(at, top + 12.), *t, name, *live, *on).clicked() { hit = Some(*t); } at += parts::TOOL; } }
        if let Some(t) = hit { self.use_tool(t, &ctx); }
        if self.reel.is_some() { return; }
        if self.lib.on { let a = self.lib.side(ui, k, Rect::from_min_max(pos2(x, top + 66.), pos2(x + SIDE, all.bottom() - 62.)), &self.path, !free); if let Some(a) = a { self.act(a, &ctx); } self.foot(ui, k, all); return; }
        if self.telling && has { self.story(ui, k, Rect::from_min_max(pos2(x, top + 66.), pos2(x + SIDE, all.bottom() - 62.))); self.foot(ui, k, all); return; }
        let mut side = Rect::from_min_max(pos2(x, top + 64.), pos2(x + SIDE, all.bottom() - 62.));
        if self.crop.is_some() { ui.painter().text(pos2(x, top + 78.), Align2::LEFT_CENTER, "Кадр", k.title(), k.text); side.min.y += 40.; self.crop_knobs(ui, k, side); return; }
        if has && self.step == Step::Scene && side.height() > 400. { side.min.y += self.lights(ui, k, side.min); }
        if has { self.knobs(ui, k, side); } else if !self.samples.is_empty() && parts::word(ui, k, side.min, "Примеры", true).0.clicked() { self.show_samples(); }
        self.foot(ui, k, all);
    }

    /// Ручки шага, разложенные по разделам
    fn knobs(&mut self, ui: &mut egui::Ui, k: &'static Skin, rect: Rect) {
        if self.step == Step::Print && self.open >> 20 & 1 == 1 && !ui.input(|i| i.pointer.any_down()) { self.try_frames(); }
        let sheet = self.photo.as_ref().map(|p| self.recipe.window(p.w, p.h));
        const W: f32 = SIDE - 12.; let (mut r, mut open, d) = (self.recipe, self.open, Recipe::default()); let mut plain = None; let mut home = false; let mut samples = false;
        let own = self.photo.as_ref().and_then(|p| p.depth()).map(|d| d.scene);
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| egui::ScrollArea::vertical().id_salt(("knobs", self.step as u8)).auto_shrink([false; 2]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO; let (part, hundred) = (history::part, |v: f32| history::signed(v, 100., 0));
            fn knob(ui: &mut egui::Ui, k: &Skin, name: &str, v: &mut f32, (lo, hi, home): (f32, f32, f32), show: impl Fn(f32) -> String) -> bool { let (a, _) = ui.allocate_exact_size(vec2(W, 52.), Sense::hover()); ui.is_rect_visible(a) && parts::slider(ui, k, a.min, W, name, name, v, lo, hi, home, &[], show).changed() }
            // дорожка показывает, куда уведёт цвет
            fn tint(ui: &mut egui::Ui, k: &Skin, name: &str, v: &mut f32, a: u32, b: u32) { let c = |x: u32| Color32::from_rgb((x >> 16) as u8, (x >> 8) as u8, x as u8); let (r, _) = ui.allocate_exact_size(vec2(W, 52.), Sense::hover()); if ui.is_rect_visible(r) { parts::slider(ui, k, r.min, W, name, name, v, -1., 1., 0., &[c(a), Color32::from_gray(128), c(b)], |v| history::signed(v, 100., 0)); } }
            fn say(ui: &mut egui::Ui, k: &Skin, t: &str) { if t.is_empty() { return; } let g = ui.painter().layout(t.into(), k.small(), k.mute, W); let (a, _) = ui.allocate_exact_size(vec2(W, g.size().y + 12.), Sense::hover()); ui.painter().galley(a.min + vec2(0., 2.), g, k.mute); }
            let mut mute = r.mute; let mut part_of = |ui: &mut egui::Ui, i: u32, name: &str, touched: bool| -> (bool, bool) { let scene = !(3..=5).contains(&i) && i < 20; let (hit, back, eye) = parts::section(ui, k, W, name, open >> i & 1 == 1, touched, scene.then_some(mute >> i & 1 == 1)); if hit { open ^= 1 << i; } if eye { mute ^= 1 << i; } if back { mute &= !(1 << i); } (open >> i & 1 == 1, back) }; const EVEN: (f32, f32, f32) = (-1., 1., 0.);
            match self.step {
                Step::Scene => {
                    let l = r.light; let (on, back) = part_of(ui, 0, "Свет", r.ev != 0. || [l.contrast, l.high, l.low, l.white, l.black] != [0.; 5]); if back { r.ev = 0.; r.light = Light { contrast: 0., high: 0., low: 0., white: 0., black: 0., ..l }; }
                    if on { knob(ui, k, "Экспозиция", &mut r.ev, (-3., 3., 0.), |v| history::signed(v, 1., 1)); let l = &mut r.light; for (n, v) in [("Контраст", &mut l.contrast), ("Света", &mut l.high), ("Тени", &mut l.low), ("Белые", &mut l.white), ("Чёрные", &mut l.black)] { knob(ui, k, n, v, EVEN, hundred); } ui.add_space(8.); }
                    let l = r.light; let (on, back) = part_of(ui, 1, "Цвет", [l.warm, l.tint, l.vivid, l.sat] != [0.; 4]); if back { r.light = Light { warm: 0., tint: 0., vivid: 0., sat: 0., ..l }; }
                    if on { let l = &mut r.light; tint(ui, k, "Тепло", &mut l.warm, 0x3f74c9, 0xd9a02c); tint(ui, k, "Оттенок", &mut l.tint, 0x3f9d4e, 0xc04fb0); for (n, v) in [("Сочность", &mut l.vivid), ("Насыщенность", &mut l.sat)] { knob(ui, k, n, v, EVEN, hundred); } ui.add_space(8.); }
                    for (id, name, a, b) in fx::SECTIONS { let (on, back) = part_of(ui, id, name, r.fx.touched(a, b)); if back { r.fx.reset(a, b); } if on { dials(ui, k, &mut r.fx, a, b, &mut self.side); ui.add_space(8.); } }
                    let (on, back) = part_of(ui, 2, "Цветные стёкла", r.cmy != [0.; 3]); if back { r.cmy = [0.; 3]; }
                    if on { if PAPERS[r.paper].blind { say(ui, k, "Старая эмульсия цвета не различает, стёкла ей не нужны."); } else { for (i, (n, a, b)) in [("Голубой", 0xc9483f, 0x2fa6b8), ("Пурпурный", 0x3f9d4e, 0xc04fb0), ("Жёлтый", 0x3f63c9, 0xd6b52c)].into_iter().enumerate() { tint(ui, k, n, &mut r.cmy[i], a, b); } if FILMS[r.film].mono { say(ui, k, "На чёрно-белой это светофильтры: голубой темнит красное, жёлтый небо."); } } }
                }
                Step::Lens => if let Some(l) = r.lens {
                    let deep = own.unwrap_or(1.); let (on, back) = part_of(ui, 3, "Оптика", (r.open, r.mm) != (d.open, d.mm) || r.deep != deep); if back { (r.open, r.mm, r.deep) = (d.open, d.mm, deep); }
                    if on { knob(ui, k, "Диафрагма", &mut r.open, (0., 1., 0.8), |v| history::stop(l, v)); let mut turn = (r.mm / 50.).log2(); if knob(ui, k, "Фокусное", &mut turn, (0.8f32.log2(), 1., 0.), |v| format!("{:.0} мм", 50. * v.exp2())) { r.mm = 50. * turn.exp2(); } knob(ui, k, "Глубина", &mut r.deep, (0., 1., deep), |v| history::deep(v).into()); }
                    say(ui, k, LENSES[l].note); say(ui, k, if own.is_none() { "Считаю глубину…" } else { "Щёлкни по снимку: туда и резкость." });
                } else { say(ui, k, "Выбери стекло внизу, и фон поплывёт сам."); },
                Step::Grain if FILMS[r.film].is_bare() => { say(ui, k, "Цвет свой, зерна нет. Плёнки и сетки внизу."); }
                Step::Grain => {
                    let f = &FILMS[r.film]; let v = &mut self.sizes[r.film]; let (on, back) = part_of(ui, 4, if f.is_mesh() { "Сетка" } else { "Зерно" }, *v != f.home() || (f.is_mesh() && r.mesh != d.mesh)); if back { *v = f.home(); (r.grain, r.grain_size, r.mesh) = (true, *v, d.mesh); }
                    if on { let mut turn = if *v < 0.5 { -1. } else { v.log2() }; if knob(ui, k, "Размер", &mut turn, (-1., f.most().log2(), f.home().log2()), |v| if v <= -0.98 { "без него".into() } else { history::size(v.exp2()) }) { *v = if turn <= -0.98 { 0. } else { turn.exp2() }; r.grain = *v >= 0.5; r.grain_size = v.max(0.5); } if f.is_mesh() { knob(ui, k, "Проступает", &mut r.mesh, (0., 1., 0.6), part); } }
                    say(ui, k, f.note);
                }
                Step::Print => {
                    let p = &PAPERS[r.paper]; if p.textured() || p.ages() || p.edged() { let (on, back) = part_of(ui, 5, "Материал", (r.tex, r.age, r.edge, r.tilt) != (d.tex, d.age, d.edge, d.tilt)); if back { (r.tex, r.age, r.edge, r.tilt) = (d.tex, d.age, d.edge, d.tilt); }
                        if on { if p.textured() { knob(ui, k, "Фактура", &mut r.tex, (0., 1., 0.6), part); } if p.ages() { knob(ui, k, if p.id == "three" { "Сдвиг пластинок" } else { "Возраст" }, &mut r.age, (0., 1., 0.35), part); } if p.edged() { knob(ui, k, "Край", &mut r.edge, (0., 1., 0.6), part); } if r.paper == MIRROR { knob(ui, k, "Наклон", &mut r.tilt, (0., 1., 0.), part); } } }
                    say(ui, k, p.note);
                    let (on, back) = part_of(ui, 20, "Рамка", (Mat { notes: [None; 4], date: 0, ..r.mat }) != Mat::default()); if back { let n = r.mat; r.mat = Mat { notes: n.notes, date: n.date, ..Mat::default() }; } if on { framing(ui, k, &mut r.mat, &self.frames, &self.own_tints, sheet); }
                    let (on, back) = part_of(ui, 21, "Подпись", r.mat.notes.iter().any(|n| n.is_some()) || r.mat.date != 0); if back { r.mat.notes = [None; 4]; r.mat.date = 0; } if on { self.wrote |= captions(ui, k, &mut r.mat, &mut self.pen, sheet, &self.path); }
                }
            }
            r.mute = mute; ui.add_space(6.); let bare = self.plain(); let first = self.tale.nodes[0].recipe; let row = |ui: &mut egui::Ui| ui.allocate_exact_size(vec2(W, 38.), Sense::hover()).0.min + vec2(0., 6.);
            if self.recipe != first { let at = row(ui); let mut x = at.x; if bare != self.recipe && (self.step == Step::Scene || self.chosen() > 0 || (self.step == Step::Print && self.recipe.mat != Mat::default())) { let (w, end) = parts::word(ui, k, at, "Без эффекта", true); x = end + 24.; if w.clicked() { plain = Some(bare); } } if parts::word(ui, k, pos2(x, at.y), "К оригиналу", true).0.clicked() { home = true; } }
            if self.step == Step::Scene && !self.samples.is_empty() && !self.samples.contains(&self.path) { let at = row(ui); if parts::word(ui, k, at, "Примеры", true).0.clicked() { samples = true; } }
        }));
        self.open = open; self.recipe = r; if let Some(p) = plain { self.recipe = p; self.reveal = true; } if home { self.visit(Some(0)); } if samples { self.show_samples(); }
    }

    /// Гистограмма или волна; пересчитывается не чаще десяти раз в секунду
    fn look_at_light(&mut self, ctx: &egui::Context, photo: &Photo, r: &Recipe) {
        if self.step != Step::Scene || self.crop.is_some() || self.telling { return; } let key = (Recipe { grain: false, ..r.unframed() }, photo.depth().is_some(), self.wave); if self.scope == Some(key) { return; }
        let now = ctx.input(|i| i.time); if self.scope.is_some_and(|k| k.2 == self.wave) && now - self.scope_at < 0.1 { ctx.request_repaint_after(std::time::Duration::from_millis(60)); return; } let Some(print) = &self.print else { return };
        let w = r.window(photo.w, photo.h).s; let (sw, sh) = (scope::SIZE.0 as u32, ((scope::SIZE.0 as f32 * w[1] / w[0]) as u32).clamp(80, 800)); if self.scope_screen.as_ref().is_none_or(|s| (s.w, s.h) != (sw, sh)) { self.scope_screen = Some(self.engine.screen(sw, sh)); } let Some(s) = &mut self.scope_screen else { return };
        self.engine.show(s, photo, print, &key.0, Look { x: 0.5, y: 0.5, um: (w[0] / sw as f32).min(w[1] / sh as f32) }, 0., 1); let d = scope::draw(&self.engine.grab(s), self.wave); self.clipped = (d.lost, d.hot);
        match &mut self.scope_map { Some(t) => t.set(d.image, egui::TextureOptions::LINEAR), None => self.scope_map = Some(ctx.load_texture("scope", d.image, egui::TextureOptions::LINEAR)) } self.scope = Some(key); self.scope_at = now; ctx.request_repaint();
    }

    /// Гистограмма над ручками сцены. Возвращает, сколько места заняла
    fn lights(&mut self, ui: &egui::Ui, k: &'static Skin, at: Pos2) -> f32 {
        const W: f32 = SIDE - 12.; let high = (W * scope::SIZE.1 as f32 / scope::SIZE.0 as f32).round(); let r = Rect::from_min_size(at, vec2(W, high)); let p = ui.painter(); p.rect_filled(r, 0., scope::BACK);
        if let Some(t) = &self.scope_map { p.image(t.id(), r, Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)), Color32::WHITE); } for i in 1..4 { p.vline(egui::lerp(r.x_range(), i as f32 / 4.), r.y_range(), egui::Stroke::new(1., Color32::from_white_alpha(22))); }
        p.rect_stroke(r, 0., egui::Stroke::new(1., k.line), egui::StrokeKind::Inside);
        for (x, on, ink) in [(r.left() + 11., self.clipped.0, Color32::from_rgb(86, 128, 226)), (r.right() - 11., self.clipped.1, Color32::from_rgb(236, 110, 70))] { let b = Rect::from_center_size(pos2(x, r.top() + 11.), vec2(10., 10.)); if on { p.rect_filled(b, 0., ink); } else { p.rect_stroke(b, 0., egui::Stroke::new(1., Color32::from_gray(120)), egui::StrokeKind::Inside); } }
        let hit = ui.interact(r, egui::Id::unique("scope"), Sense::click()); if hit.hovered() { ui.set_cursor_icon(egui::CursorIcon::PointingHand); } if hit.on_hover_text(if self.warn { "Убрать отметки со снимка" } else { "Показать пересветы и провалы на снимке" }).clicked() { self.warn = !self.warn; }
        let y = r.bottom() + 9.; let mut x = r.left(); for (n, wave) in [("Гистограмма", false), ("Волна", true)] { let (w, end) = parts::word(ui, k, pos2(x, y), n, true); if self.wave == wave { parts::cut(ui.painter(), x - 2., w.rect.bottom() - 3., end - x + 12., 2.4, k.accent); } if w.clicked() { self.wave = wave; } x = end + 22.; }
        high + 48.
    }

    fn crop_knobs(&mut self, ui: &mut egui::Ui, k: &'static Skin, r: Rect) {
        const W: f32 = SIDE - 12.; let Some(mut c) = self.crop.take() else { return }; let full = self.full.clone(); let cut = &mut self.recipe.cut; let gap = 22.; let mut end = None;
        ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| egui::ScrollArea::vertical().id_salt("crop").auto_shrink([false; 2]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO; let row = |ui: &mut egui::Ui, h: f32| ui.allocate_exact_size(vec2(W, h), Sense::hover()).0;
            let words = |ui: &mut egui::Ui, h: f32, v: &[&'static str]| { let r = row(ui, h); let mut x = r.left(); let mut hit = ""; for n in v { let (w, end) = parts::word(ui, k, pos2(x, r.top() + 4.), n, true); if w.clicked() { hit = n; } x = end + gap; } hit };
            let title = |ui: &mut egui::Ui, t: &str| { let r = row(ui, 32.); ui.painter().text(pos2(r.left(), r.center().y + 2.), Align2::LEFT_CENTER, t, k.small(), k.mute); }; let hundred = |v: f32| history::signed(v, 100., 0);
            let a = row(ui, 52.); if parts::slider(ui, k, a.min, W, "Горизонт", "horizon", &mut cut.turn, -20., 20., 0., &[], |v| format!("{}°", history::signed(v, 1., 1))).changed() { c.told = ""; c.lean(cut); }
            let a = row(ui, 52.); if parts::slider(ui, k, a.min, W, "Стены", "slant y", &mut cut.slant[1], -1., 1., 0., &[], hundred).changed() { c.told = ""; c.lean(cut); }
            let a = row(ui, 52.); if parts::slider(ui, k, a.min, W, "Вбок", "slant x", &mut cut.slant[0], -1., 1., 0., &[], hundred).changed() { c.told = ""; c.lean(cut); }
            if let Some(img) = &full { match words(ui, 34., &["Автогоризонт", "Выпрямить стены"]) { "Автогоризонт" => c.straighten(cut, img, false), "Выпрямить стены" => c.straighten(cut, img, true), _ => {} } }
            if !c.told.is_empty() { let r = row(ui, 26.); ui.painter().text(pos2(r.left(), r.center().y), Align2::LEFT_CENTER, c.told, k.small(), k.mute); } ui.add_space(8.);
            title(ui, "Пропорции"); let mut r = row(ui, 34.); let mut x = r.left(); for (i, (n, _)) in crop::RATIOS.iter().enumerate() { let w = ui.painter().layout_no_wrap((*n).into(), k.body(), k.text).size(); if x + w.x > r.right() { x = r.left(); r = row(ui, 34.); } let (h, end) = parts::word(ui, k, pos2(x, r.top() + 2.), n, true); if i == c.ratio { parts::cut(ui.painter(), x - 2., r.top() + 2. + w.y + 3., w.x + 12., 2.4, k.accent); } if h.clicked() { c.set_ratio(i, cut); } x = end + gap; }
            ui.add_space(12.); let a = row(ui, 48.); let mut x = a.left() - 8.; for (t, n) in [(Tool::TurnBack, "Повернуть влево"), (Tool::TurnOn, "Повернуть вправо"), (Tool::Mirror, "Отразить слева направо"), (Tool::MirrorDown, "Отразить сверху вниз")] { if parts::tool(ui, k, pos2(x, a.top()), t, n, true, false).clicked() { c.turned(cut, |c| match t { Tool::TurnBack => c.quarter_back(), Tool::TurnOn => c.quarter_on(), Tool::Mirror => c.mirror(), _ => c.mirror_down() }); } x += parts::TOOL + 12.; }
            ui.add_space(8.); match words(ui, 36., &["Рамку набок", "Весь снимок"]) { "Рамку набок" => c.swap(cut), "Весь снимок" => { cut.turn = 0.; cut.slant = [0.; 2]; c.told = ""; c.all(cut); } _ => {} }
            ui.add_space(10.); match words(ui, 36., &["Готово", "Отменить"]) { "Готово" => end = Some(true), "Отменить" => end = Some(false), _ => {} }
        }));
        self.crop = Some(c); if let Some(keep) = end { self.end_crop(keep); }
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

    fn whole_um(&self) -> f32 { let (Some(p), Some((s, _))) = (&self.photo, &self.screen) else { return 1. }; let w = self.recipe.board(p.w, p.h).s; (w[0] / s.w as f32).max(w[1] / s.h as f32) }

    fn tiles(&mut self, ui: &mut egui::Ui, k: &'static Skin, rect: Rect) {
        if self.photo.is_none() { return; } let ctx = ui.ctx().clone(); if self.step != Step::Scene { let still = !ctx.input(|i| i.pointer.any_down()); self.try_all(still); }
        let n = self.count(); let now = self.chosen(); let one = parts::TILE.x + 8.; let gap = 10.; let wide = n as f32 * (one + gap) - gap; let mut pick = None;
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| egui::ScrollArea::horizontal().id_salt(self.step as u8).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap; let pad = (rect.width() - wide) / 2.; if pad > gap { ui.add_space(pad - gap); }
            for i in 0..n {
                // в большой папке плитки, до которых не долистали, только занимают место
                if self.step == Step::Scene && i != now && !ui.is_rect_visible(Rect::from_min_size(ui.next_widget_position() - vec2(0., 80.), vec2(one, 160.))) { ui.allocate_exact_size(parts::TILE + vec2(8., 40.), Sense::hover()); continue; }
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
            egui::Grid::new("keys").spacing(vec2(24., 5.)).show(ui, |ui| for (a, b) in [("Пробел", "держать: исходный снимок"), ("Колесо", "ближе и дальше"), ("Двойной щелчок", "к зёрнам и обратно"), ("Стрелки", "соседняя плитка"), ("G", "снимки: папки, сетка, звёзды"), ("0…5 в снимках", "звёзды выбранным"), ("C", "карусель: выбирать крупно"), ("R", "кадр"), ("W", "баланс белого пипеткой"), ("Y", "до и после"), ("Z", "вписать или точка в точку"), ("H", "история"), ("1, 2, 3, 4", "шаги по порядку"), ("F", "один снимок на весь экран"), ("Ctrl Z, Ctrl Shift Z", "назад и вперёд по истории"), ("Ctrl O, Ctrl S", "открыть, сохранить")] { ui.label(egui::RichText::new(a).color(now.text)); ui.label(egui::RichText::new(b).color(now.mute)); ui.end_row(); });
        });
        if m.should_close() || ctx.input(|i| i.key_pressed(Key::Escape)) { self.choosing = false; }
        if let Some(i) = pick { self.skin = i; SKINS[i].wear(ctx); skin::remember(i); }
    }

    fn picture(&mut self, ui: &mut egui::Ui, k: &'static Skin, rect: Rect) {
        let resp = ui.interact(rect, egui::Id::unique("picture"), Sense::click_and_drag()); let ppp = ui.ctx().pixels_per_point(); let rect = Rect::from_min_size((rect.min.to_vec2() * ppp).round().to_pos2() / ppp, rect.size());
        let Some(photo) = self.photo.clone() else { ui.painter().text(rect.center(), Align2::CENTER_CENTER, if self.word == OPENING { OPENING } else { "Перетащи сюда снимок\nили нажми Ctrl O" }, egui::FontId::proportional(24.), k.mute); return };
        let (w, h) = (((rect.width() * ppp) as u32).max(8), ((rect.height() * ppp) as u32).max(8));
        if self.screen.as_ref().is_none_or(|(s, _)| (s.w, s.h) != (w, h)) {
            let s = self.engine.screen(w, h); let mut r = self.target.renderer.write();
            let id = match self.screen.take() { Some((_, id)) => { r.update_egui_texture_from_wgpu_texture(&self.target.device, s.view(), wgpu::FilterMode::Nearest, id); id } None => r.register_native_texture(&self.target.device, s.view(), wgpu::FilterMode::Nearest) };
            self.screen = Some((s, id)); debug_assert_eq!(OUT, wgpu::TextureFormat::Rgba8Unorm);
        }
        // вид
        let cropping = self.crop.is_some(); let shown = if cropping { Recipe { uncut: true, edge: 0., ..self.recipe } } else { self.recipe }; let win = shown.board(photo.w, photo.h); let frame = win.s; let whole = (frame[0] / w as f32).max(frame[1] / h as f32) * if cropping { 1.06 } else { 1. };
        if cropping { self.fit = true; }
        let (scroll, pinch, hover) = ui.input(|i| (i.smooth_scroll_delta().y, i.zoom_delta(), i.pointer.hover_pos()));
        if resp.hovered() && !cropping && (scroll != 0. || pinch != 1.) && let Some(p) = hover {
            let old = if self.fit { whole } else { self.look.um }; let new = (old * (-scroll * 0.006).exp() / pinch).clamp(DEEP, whole);
            if self.fit { self.look.x = 0.5; self.look.y = 0.5; }
            let d = (p - rect.center()) * ppp; self.look.x += d.x * (old - new) / frame[0]; self.look.y += d.y * (old - new) / frame[1]; self.look.um = new; self.fit = new >= whole * 0.999;
        }
        if resp.double_clicked() && !cropping && !self.picking && self.held_note.is_none() && let Some(p) = hover { if self.fit { let d = (p - rect.center()) * ppp; self.look = Look { x: 0.5 + d.x * whole / frame[0], y: 0.5 + d.y * whole / frame[1], um: (whole / 16.).max(DEEP) }; self.fit = false; } else { self.fit = true; } }
        let place = |p: Pos2, look: Look, fit: bool| { let (o, um, c) = ((p - rect.center()) * ppp, if fit { whole } else { look.um }, if fit { (0.5, 0.5) } else { (look.x, look.y) }); let u = [c.0 + o.x * um / frame[0], c.1 + o.y * um / frame[1]]; win.film(u) };
        if self.picking { if resp.hovered() { ui.set_cursor_icon(egui::CursorIcon::Crosshair); } if resp.clicked() && let Some(f) = resp.interact_pointer_pos().and_then(|p| place(p, self.look, self.fit)) { self.pick_grey(f); } }
        else if self.step == Step::Lens && !self.alone && !cropping && resp.clicked() && !resp.double_clicked() && self.recipe.lens.is_some() && let (Some(f), Some(d)) = (resp.interact_pointer_pos().and_then(|p| place(p, self.look, self.fit)), photo.depth()) { self.recipe.focus = [f[0], f[1], d.at(f[0], f[1])]; self.aimed = ui.input(|i| i.time); }
        // граница «до» и «после»
        if let Some(t) = self.split && !cropping {
            let line = rect.left() + rect.width() * t; if resp.drag_started() { self.sliding = ui.input(|i| i.pointer.press_origin()).is_some_and(|p| (p.x - line).abs() < 18.); } if resp.drag_stopped() { self.sliding = false; }
            if self.sliding || hover.is_some_and(|p| resp.hovered() && (p.x - line).abs() < 18.) { ui.set_cursor_icon(egui::CursorIcon::ResizeHorizontal); } if self.sliding && let Some(p) = resp.interact_pointer_pos() { self.split = Some(((p.x - rect.left()) / rect.width()).clamp(0.02, 0.98)); }
        }
        let busy = self.step == Step::Print && !cropping && !self.picking && self.move_note(ui, &resp, &win, rect, ppp, if self.fit { Look { x: 0.5, y: 0.5, um: whole } } else { self.look });
        if resp.dragged() && !self.fit && !self.sliding && !cropping && !busy { let d = resp.drag_delta() * ppp; self.look.x -= d.x * self.look.um / frame[0]; self.look.y -= d.y * self.look.um / frame[1]; }
        if self.fit { self.look = Look { x: 0.5, y: 0.5, um: whole }; } else { self.look.um = self.look.um.min(whole); self.look.x = self.look.x.clamp(0., 1.); self.look.y = self.look.y.clamp(0., 1.); }
        // проявка
        let glass = (self.recipe.glass(), photo.depth().is_some()); if self.lit != Some(glass) { self.scene = Some(self.engine.expose(&photo, &self.recipe)); self.lit = Some(glass); self.printed = None; }
        let tone = self.recipe.tone(); if self.printed != Some(tone) && let Some(scene) = &self.scene { self.print = Some(self.engine.develop(&photo, scene, &self.recipe)); self.printed = Some(tone); }
        let (space, dt) = ui.input(|i| (i.key_down(egui::Key::Space), i.unstable_dt)); let space = space && !ui.ctx().text_edit_focused();
        if self.ready < 1. { self.portion = if dt < 0.020 { (self.portion * 1.4).min(96.) } else if dt > 0.040 { (self.portion * 0.6).max(1.) } else { self.portion }; }
        let (Some(print), Some((s, id))) = (&self.print, &mut self.screen) else { return };
        if self.busy.is_none() { s.bench = k.field.to_normalized_gamma_f32(); s.warn = self.warn && !cropping; self.ready = self.engine.show(s, &photo, print, &shown, self.look, if space { 1. } else if cropping { 0. } else { self.split.unwrap_or(0.) }, self.portion as u32); if self.ready < 1. { ui.ctx().request_repaint(); } }
        ui.painter().image(*id, rect, egui::Rect::from_min_max(egui::pos2(0., 0.), egui::pos2(1., 1.)), Color32::WHITE);
        if let Some(c) = self.outline.take() { let p = ui.painter().with_clip_rect(rect); for (w, a) in [(3., Color32::from_black_alpha(90)), (1.2, Color32::from_white_alpha(230))] { p.add(egui::Shape::closed_line(c.clone(), egui::Stroke::new(w, a))); } }
        self.look_at_light(ui.ctx(), &photo, &shown);
        if let Some(mut c) = self.crop.take() {
            let (_, mid) = self.recipe.cut.whole(c.film); let um = whole * ppp; let n = self.recipe.window(photo.w, photo.h).s; let film = c.film; let mark = |cut: &Cut| { let (_, m) = cut.whole(film); let s = cut.window(film).s; Rect::from_center_size(rect.center() + vec2(m[0], m[1]) / um, vec2(s[0], s[1]) / um) };
            let r = Rect::from_center_size(rect.center() + vec2(mid[0], mid[1]) / um, vec2(n[0], n[1]) / um); c.drag(&resp, ui, &mut self.recipe.cut, r, um); crop::draw(&ui.painter().with_clip_rect(rect), k, rect, mark(&self.recipe.cut)); self.crop = Some(c); return;
        }
        if let Some(t) = self.split { let x = rect.left() + rect.width() * t; let p = ui.painter(); let used = Rect::from_center_size(rect.center(), vec2(frame[0], frame[1]) / self.look.um / ppp).intersect(rect); p.vline(x, used.y_range(), egui::Stroke::new(3., Color32::from_black_alpha(110))); p.vline(x, used.y_range(), egui::Stroke::new(1.5, Color32::WHITE));
            for (dx, a, t) in [(-12., Align2::RIGHT_TOP, "До"), (12., Align2::LEFT_TOP, "После")] { let at = pos2(x + dx, used.top() + 10.); p.text(at + vec2(1., 1.), a, t, k.body(), Color32::from_black_alpha(200)); p.text(at, a, t, k.body(), Color32::WHITE); } }
        let past = (ui.input(|i| i.time) - self.aimed) as f32; if past < 1.4 && self.step == Step::Lens { let f = win.sheet([self.recipe.focus[0], self.recipe.focus[1]]); let at = rect.center() + vec2((f[0] - self.look.x) * frame[0], (f[1] - self.look.y) * frame[1]) / self.look.um / ppp; parts::aim(ui.painter(), at, ((1.4 - past) / 0.5).min(1.)); ui.ctx().request_repaint(); }
    }
}

const HUES: [Color32; 8] = [Color32::from_rgb(208, 96, 88), Color32::from_rgb(212, 144, 84), Color32::from_rgb(204, 184, 90), Color32::from_rgb(110, 174, 108), Color32::from_rgb(92, 176, 172), Color32::from_rgb(104, 142, 210), Color32::from_rgb(154, 126, 210), Color32::from_rgb(202, 114, 178)];
/// Проба рамки в полосе справа
const FRAME: Vec2 = vec2(84., 72.);
/// Краски для каймы, стола и букв
const TINTS: [urd_core::mat::Rgb; 9] = [[246, 244, 239], [233, 222, 198], [198, 176, 138], [138, 156, 134], [84, 104, 124], [150, 70, 58], [96, 74, 56], [40, 37, 34], [16, 16, 17]];

/// Три цвета самого снимка: самые частые, но не похожие друг на друга
fn tints(img: &image::RgbaImage) -> Vec<urd_core::mat::Rgb> {
    let mut n: HashMap<(u8, u8, u8), ([u64; 3], u64)> = HashMap::new(); for p in img.pixels() { let e = n.entry((p[0] >> 5, p[1] >> 5, p[2] >> 5)).or_default(); for k in 0..3 { e.0[k] += p[k] as u64; } e.1 += 1; }
    let mut v: Vec<([f32; 3], f32)> = n.values().map(|(s, c)| { let m = s.map(|v| v as f32 / *c as f32); let sat = m.iter().fold(0f32, |a, b| a.max(*b)) - m.iter().fold(255f32, |a, b| a.min(*b)); (m, (*c as f32).sqrt() * (0.25 + sat / 255.)) }).collect(); v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0[0].total_cmp(&b.0[0])));
    let mut out: Vec<[f32; 3]> = vec![]; for far in [70., 35., 0.] { for (c, _) in &v { if out.len() < 3 && out.iter().all(|o| (0..3).map(|k| (o[k] - c[k]).powi(2)).sum::<f32>().sqrt() > far) { out.push(*c); } } } out.iter().map(|c| c.map(|v| v as u8)).collect()
}

/// Квадратики красок. Возвращает выбранную
fn swatches(ui: &mut egui::Ui, k: &Skin, id: &str, list: &[urd_core::mat::Rgb], now: urd_core::mat::Rgb) -> Option<urd_core::mat::Rgb> {
    const W: f32 = SIDE - 12.; let (r, _) = ui.allocate_exact_size(vec2(W, 34.), Sense::hover()); let step = (W / list.len() as f32).min(27.); let mut hit = None;
    for (i, c) in list.iter().enumerate() { let q = Rect::from_min_size(pos2(r.left() + i as f32 * step, r.top() + 4.), Vec2::splat(18.)); let resp = ui.interact(q.expand(3.), egui::Id::unique(("tint", id, i)), Sense::click()); if resp.hovered() { ui.set_cursor_icon(egui::CursorIcon::PointingHand); } let p = ui.painter(); p.rect_filled(q, 0., Color32::from_rgb(c[0], c[1], c[2])); p.rect_stroke(q, 0., egui::Stroke::new(1., if resp.hovered() { k.text } else { k.line }), egui::StrokeKind::Inside); if *c == now { parts::cut(p, q.left() - 2., q.bottom() + 5., 24., 2.4, k.mark); }
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, *c == now, format!("Цвет {}", i + 1))); if resp.clicked() { hit = Some(*c); } } hit
}
/// Слова в строку с переносом; выбранное подчёркнуто
fn row_of(ui: &mut egui::Ui, k: &Skin, names: &[&str], now: usize) -> Option<usize> {
    const W: f32 = SIDE - 12.; let mut hit = None; let (mut r, _) = ui.allocate_exact_size(vec2(W, 34.), Sense::hover()); let mut x = r.left();
    for (i, n) in names.iter().enumerate() { let s = ui.painter().layout_no_wrap((*n).into(), k.body(), k.text).size(); if x > r.left() && x + s.x > r.right() + 4. { r = ui.allocate_exact_size(vec2(W, 34.), Sense::hover()).0; x = r.left(); } if i == now { parts::cut(ui.painter(), x - 2., r.top() + 4. + s.y + 3., s.x + 12., 2.4, k.accent); } let (w, end) = parts::word(ui, k, pos2(x, r.top() + 4.), n, true); if w.clicked() { hit = Some(i); } x = end + 18.; } hit
}
fn bar(ui: &mut egui::Ui, k: &Skin, name: &str, id: &str, v: &mut f32, (lo, hi, home): (f32, f32, f32), show: impl Fn(f32) -> String) -> bool { let (a, _) = ui.allocate_exact_size(vec2(SIDE - 12., 52.), Sense::hover()); ui.is_rect_visible(a) && parts::slider(ui, k, a.min, SIDE - 12., name, id, v, lo, hi, home, &[], show).changed() }

type Sheet = Option<urd_core::Window>;
/// Подпись, стоявшая на своём месте, переезжает на своё место в новой рамке; сдвинутая рукой остаётся где была
fn remat(m: &mut Mat, sheet: Sheet, f: impl Fn(&mut Mat)) { let old = sheet.map(|w| urd_core::Board::new(*m, w).slot()); f(m); if let (Some(o), Some(n)) = (old, sheet.map(|w| urd_core::Board::new(*m, w).slot())) { for t in m.notes.iter_mut().flatten() { if (t.at[0] - o.0[0]).abs() < 1e-3 && (t.at[1] - o.0[1]).abs() < 1e-3 { t.at = n.0; if (t.size - o.1).abs() < 1e-4 { t.size = n.1; } if t.ink == o.2 { t.ink = n.2; } } } } }

fn framing(ui: &mut egui::Ui, k: &Skin, m: &mut Mat, frames: &[(Screen, TextureId)], own: &[urd_core::mat::Rgb], sheet: Sheet) {
    const W: f32 = SIDE - 12.; let gap = (W - FRAME.x * 3.) / 2.; let cell = vec2(FRAME.x, FRAME.y + 30.);
    for row in 0..KINDS.len().div_ceil(3) { let (r, _) = ui.allocate_exact_size(vec2(W, cell.y), Sense::hover()); if !ui.is_rect_visible(r) { continue; } for c in 0..3 { let i = row * 3 + c; let Some(kind) = KINDS.get(i) else { break }; let q = Rect::from_min_size(r.min + vec2(c as f32 * (FRAME.x + gap), 0.), FRAME); let resp = ui.interact(Rect::from_min_size(q.min, cell), egui::Id::unique(("mat", i)), Sense::click()); let on = m.kind == i as u8; if resp.hovered() { ui.set_cursor_icon(egui::CursorIcon::PointingHand); }
        let p = ui.painter(); if let Some((_, id)) = frames.get(i) { p.image(*id, q, Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)), Color32::WHITE); } let g = p.layout_no_wrap(kind.name.into(), k.small(), if on || resp.hovered() { k.text } else { k.soft }); let s = g.size(); let at = pos2(q.center().x - s.x / 2., q.bottom() + 2.); p.galley(at, g, k.soft); if on { parts::cut(p, at.x - 2., at.y + s.y + 1.5, s.x + 10., 2.2, k.accent); }
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, kind.name)); let hit = resp.clicked(); if !kind.note.is_empty() { resp.on_hover_text(kind.note); } if hit && !on { remat(m, sheet, |m| { m.kind = i as u8; m.tint = KINDS[i].tint; }); } } }
    let kind = &KINDS[m.kind as usize]; if m.kind == 0 { return; } ui.add_space(8.); let mut list = vec![kind.tint]; for c in TINTS.iter().chain(own) { if (0..3).any(|k| list[0][k].abs_diff(c[k]) > 6) { list.push(*c); } }
    let label = |ui: &mut egui::Ui, t: &str| { let (r, _) = ui.allocate_exact_size(vec2(W, 26.), Sense::hover()); ui.painter().text(pos2(r.left(), r.center().y + 2.), Align2::LEFT_CENTER, t, k.small(), k.mute); };
    label(ui, if m.kind == 10 { "Стена" } else if kind.own { "Цвет" } else { "Стол" }); if let Some(c) = swatches(ui, k, "mat", &list, m.tint) { remat(m, sheet, |m| m.tint = c); }
    if kind.wide { let mut v = m.wide; if bar(ui, k, "Ширина", "mat wide", &mut v, (0., 1., 0.5), history::part) { remat(m, sheet, |m| m.wide = v); } } if m.kind == 1 { bar(ui, k, "Углы", "mat round", &mut m.round, (0., 1., 0.), history::part); }
    label(ui, "Лист"); if let Some(i) = row_of(ui, k, &FORMS.map(|f| f.0), m.form as usize) { remat(m, sheet, |m| m.form = i as u8); } ui.add_space(8.);
}

/// Подписи. Возвращает, писали ли только что: тогда клавиши этого кадра не для окна
fn captions(ui: &mut egui::Ui, k: &Skin, m: &mut Mat, pen: &mut usize, sheet: Sheet, path: &Path) -> bool {
    const W: f32 = SIDE - 12.; let mut wrote = false; let mut drop = None;
    for i in 0..m.notes.len() { let Some(n) = &mut m.notes[i] else { continue }; let on = *pen == i; let (r, _) = ui.allocate_exact_size(vec2(W, 40.), Sense::hover()); let mut t = n.text().to_string();
        let out = ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_max(r.min + vec2(0., 6.), r.max - vec2(30., 6.))), |ui| ui.add(egui::TextEdit::singleline(&mut t).id(egui::Id::unique(("caption", i))).font(k.body()).text_color(k.text).frame(egui::Frame::NONE).margin(egui::Margin::ZERO).hint_text(egui::RichText::new("Что написать").color(k.mute)).desired_width(W - 30.))).inner;
        if out.changed() { n.set(&t); } if out.has_focus() || out.lost_focus() { *pen = i; wrote = true; } let p = ui.painter(); if on { parts::cut(p, r.left() - 2., r.bottom() - 4., W - 26., 2.4, k.mark); } else { p.hline(r.left()..=r.right() - 30., r.bottom() - 4., egui::Stroke::new(1., k.line)); }
        let b = Rect::from_center_size(pos2(r.right() - 7., r.center().y), vec2(26., 30.)); let x = ui.interact(b, egui::Id::unique(("drop note", i)), Sense::click()); if x.hovered() { ui.set_cursor_icon(egui::CursorIcon::PointingHand); } for s in [-1., 1.] { ui.painter().line_segment([b.center() + vec2(-5., -5. * s), b.center() + vec2(5., 5. * s)], egui::Stroke::new(1.5, if x.hovered() { k.text } else { k.mute })); } if x.on_hover_text("Убрать подпись").clicked() { drop = Some(i); } }
    if let Some(i) = drop { m.notes[i] = None; if let Some(j) = m.notes.iter().position(|n| n.is_some()) { *pen = j; } }
    ui.add_space(6.); let (r, _) = ui.allocate_exact_size(vec2(W, 40.), Sense::hover()); let empty = m.notes.iter().position(|n| n.is_none()); let (w, end) = parts::word(ui, k, r.min + vec2(0., 8.), "Добавить", empty.is_some()); if w.clicked() && let (Some(i), Some(s)) = (empty, sheet) { let (mut at, size, ink) = urd_core::Board::new(*m, s).slot(); let n = m.notes.iter().flatten().count() as f32; if n > 0. { at[1] = (at[1] - n * size * 1.6).max(0.05); } m.notes[i] = Some(Note::new("", at, size, 2, ink)); *pen = i; ui.memory_mut(|m| m.request_focus(egui::Id::unique(("caption", i)))); }
    let (w, wide) = parts::word(ui, k, pos2(end + 24., r.top() + 8.), "Дата съёмки", true); if m.date != 0 { parts::cut(ui.painter(), end + 22., w.rect.bottom() - 4., wide - end - 12., 2.4, k.accent); } let hit = w.clicked(); w.on_hover_text("Светящиеся цифры в углу снимка, как у плёночных мыльниц"); if hit { m.date = if m.date == 0 { files::shot(path) } else { 0 }; }
    if let Some(n) = m.notes.get_mut(*pen).and_then(|n| n.as_mut()) {
        if let Some(i) = row_of(ui, k, &FONTS, n.font as usize) { n.font = i as u8; } let mut s = (n.size * 100.).log2(); if bar(ui, k, "Размер", "note size", &mut s, (0.6, 4.6, 5f32.log2()), |v| format!("{:.0}", v.exp2() * 10.)) { n.size = s.exp2() / 100.; } bar(ui, k, "Наклон", "note turn", &mut n.turn, (-90., 90., 0.), |v| format!("{}°", history::signed(v, 1., 0))); if let Some(c) = swatches(ui, k, "note", &TINTS, n.ink) { n.ink = c; }
        let (r, _) = ui.allocate_exact_size(vec2(W, 24.), Sense::hover()); ui.painter().text(r.left_top() + vec2(0., 2.), Align2::LEFT_TOP, "Подпись можно двигать по листу", k.small(), k.mute);
    } ui.add_space(8.); wrote
}

fn blend(a: Color32, b: Color32, t: f32) -> Color32 { a.lerp_to_gamma(b, t) }

/// Ручки одного раздела сцены по списку движка
fn dials(ui: &mut egui::Ui, k: &Skin, f: &mut Fx, a: usize, b: usize, side: &mut usize) {
    const W: f32 = SIDE - 12.; let words = |ui: &mut egui::Ui, names: &[&'static str], now: usize| -> Option<usize> {
        let mut hit = None; let (mut x, mut y) = (0., 0.); let sizes: Vec<(f32, f32)> = names.iter().map(|n| { let g = ui.painter().layout_no_wrap((*n).into(), k.body(), k.text).size(); (g.x, g.y) }).collect(); let mut at = vec![]; for (w, _) in &sizes { if x > 0. && x + w > W { x = 0.; y += 34.; } at.push((x, y)); x += w + 20.; }
        let (r, _) = ui.allocate_exact_size(vec2(W, y + 40.), Sense::hover()); for (i, n) in names.iter().enumerate() { let p = r.min + vec2(at[i].0, at[i].1 + 4.); if i == now { parts::cut(ui.painter(), p.x - 2., p.y + sizes[i].1 + 3., sizes[i].0 + 12., 2.4, k.accent); } if parts::word(ui, k, p, n, true).0.clicked() { hit = Some(i); } } hit };
    if a == fx::HUES { if let Some(i) = words(ui, &["Тон", "Насыщенность", "Яркость"], *side) { *side = i; } }
    let mut group = ""; for i in a..b {
        let d = &fx::DIALS[i]; if i == fx::SEED { if let Some(0) = words(ui, &["Другой узор"], 9) { f.0[i] = (f.0[i] + 1.) % 1000.; } continue; }
        if a == fx::HUES { if i % 3 != *side { continue; } } else if d.group != group { group = d.group; if !group.is_empty() { let (r, _) = ui.allocate_exact_size(vec2(W, 30.), Sense::hover()); ui.painter().text(pos2(r.left(), r.center().y + 2.), Align2::LEFT_CENTER, group, k.small(), k.mute); } }
        if d.show == fx::Show::Choice { let names: &[&'static str] = if i == fx::LEAK_FORM { &fx::FORMS } else { &fx::BLENDS }; if let Some(v) = words(ui, names, f.0[i] as usize) { f.0[i] = v as f32; } continue; }
        let mut paint = vec![]; if a == fx::HUES { let n = i / 3; let c = HUES[n]; let grey = Color32::from_gray(120); paint = match i % 3 { 0 => vec![HUES[(n + 7) % 8], c, HUES[(n + 1) % 8]], 1 => vec![grey, blend(grey, c, 0.55), c], _ => vec![blend(c, Color32::BLACK, 0.75), c, blend(c, Color32::WHITE, 0.75)] }; } else if d.id.ends_with("-hue") { paint = (0..=24).map(|n| { let h = n as f32 / 24. * 360.; let at = [0., 30., 60., 120., 180., 225., 270., 315., 360.]; let j = (0..8).find(|j| h <= at[j + 1]).unwrap_or(7); blend(HUES[j], HUES[(j + 1) % 8], (h - at[j]) / (at[j + 1] - at[j])) }).collect(); }
        let (r, _) = ui.allocate_exact_size(vec2(W, 52.), Sense::hover()); if ui.is_rect_visible(r) { let name = if a == fx::HUES { d.group } else { d.name }; parts::slider(ui, k, r.min, W, name, d.id, &mut f.0[i], d.lo, d.hi, d.home, &paint, |v| history::value(d, i, v)); }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone(); self.listen(&ctx); let k = &SKINS[self.skin];
        if let Some(p) = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).find(|p| p.is_file())) { self.open(p, &ctx); }
        if let Some(d) = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).find(|p| p.is_dir())) { if !self.lib.on { self.show_shots(&ctx); } self.lib.add(d, &ctx); }
        self.lib.listen(&ctx); self.follow();
        if !self.choosing { self.keys(&ctx); }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(k.field)).show(ui, |ui| {
            let all = ui.max_rect(); if self.alone { self.picture(ui, k, all); return; }
            if self.lib.on { let a = self.lib.grid(ui, k, Rect::from_min_max(pos2(all.left() + STEPS_WIDE, all.top() + 66.), pos2(all.right() - 24. - SIDE - 22., all.bottom())), &self.path); self.around(ui, k, all); if let Some(a) = a { self.act(a, &ctx); } self.dress_one(&ctx); return; }
            if self.reel.is_some() { self.reel(ui, k, all); self.around(ui, k, all); return; }
            let (left, right) = (all.left() + STEPS_WIDE, all.right() - 24. - SIDE - 28.);
            self.picture(ui, k, Rect::from_min_max(pos2(left, all.top() + 64.), pos2(right, all.bottom() - 156.)));
            self.tiles(ui, k, Rect::from_min_max(pos2(left, all.bottom() - 142.), pos2(right, all.bottom() - 10.)));
            self.around(ui, k, all);
        });
        self.note(&ctx); if self.crop.is_none() && !ctx.input(|i| i.pointer.any_down()) { self.hold(); } self.leave_mark(ctx.input(|i| i.time), Some(&ctx));
        if self.choosing { self.skins(&ctx); }
    }
    fn on_exit(&mut self) { self.end_crop(true); if self.photo.is_some() { self.tale.note(&self.recipe, f64::MAX); self.hold(); } self.leave_mark(0., None); }
}

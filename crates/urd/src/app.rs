//! Окно: шаги слева, ручки справа, выбор внизу, снимок посередине. Поверхность одна, ничего не лежит поверх снимка.
use eframe::{egui, egui_wgpu};
use crate::{files, parts::{self, Icon}, skin::{self, SKINS, Skin}};
use egui::{Align2, Color32, Key, Rect, Sense, TextureId, pos2, vec2};
use std::{collections::HashMap, path::{Path, PathBuf}, sync::{Arc, mpsc::{Receiver, Sender, channel}}};
use urd_core::{Engine, FILMS, FRAME_UM, Look, OUT, Photo, Print, Recipe, Screen, wgpu};

/// самое сильное увеличение: микрон плёнки в одном пикселе экрана
const DEEP: f32 = 0.028;
/// ширина полосы ручек
const SIDE: f32 = 282.;

type Pair = (image::RgbaImage, image::RgbaImage);
enum News { Opened(PathBuf, Result<Pair, String>), Small(PathBuf, Option<image::RgbaImage>), Progress(f32), Saved(Result<PathBuf, String>), Nothing }

#[derive(Clone, Copy, PartialEq)]
enum Step { Scene, Grain }

struct App {
    engine: Arc<Engine>, target: egui_wgpu::RenderState, photo: Option<Arc<Photo>>, path: PathBuf,
    print: Option<Print>, printed: Option<(usize, u32)>, recipe: Recipe, size: f32, look: Look, fit: bool,
    screen: Option<(Screen, TextureId)>, portion: f32, ready: f32,
    tx: Sender<News>, rx: Receiver<News>, busy: Option<f32>, word: String,
    skin: usize, choosing: bool, step: Step, alone: bool, mark: egui::TextureHandle,
    /// снимки той же папки и их маленькие картинки; None, пока картинка готовится
    shelf: Vec<PathBuf>, small: HashMap<PathBuf, Option<egui::TextureHandle>>, asked: Sender<PathBuf>, reveal: bool,
    /// тот же снимок на каждой плёнке
    tiny: Option<Photo>, films: Vec<(Screen, TextureId)>, filmed: Option<u32>,
}

pub fn run(first: Option<PathBuf>) -> eframe::Result {
    let opt = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_title("Urd 400").with_app_id("urd-400").with_icon(eframe::icon_data::from_png_bytes(include_bytes!("icon.png")).unwrap_or_default()).with_inner_size([1280., 820.]).with_min_inner_size([860., 560.]), renderer: eframe::Renderer::Wgpu, ..Default::default() };
    eframe::run_native("Urd 400", opt, Box::new(move |cc| {
        let target = cc.wgpu_render_state.clone().ok_or("нет доступа к видеокарте")?;
        let worn = skin::last(); SKINS[worn].wear(&cc.egui_ctx); let (tx, rx) = channel(); let (asked, queue) = channel::<PathBuf>();
        let (back, ctx) = (tx.clone(), cc.egui_ctx.clone());
        std::thread::spawn(move || { for p in queue { let s = files::open(&p).ok().map(|i| files::small(&i)); if back.send(News::Small(p, s)).is_err() { break; } ctx.request_repaint(); } });
        let mark = image::load_from_memory(include_bytes!("mark.png"))?.into_rgba8(); let mark = cc.egui_ctx.load_texture("mark", egui::ColorImage::from_rgba_unmultiplied([mark.width() as usize, mark.height() as usize], &mark), egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR });
        let app = App { mark, engine: Arc::new(Engine::new(target.device.clone(), target.queue.clone())), target, photo: None, path: PathBuf::new(), print: None, printed: None, recipe: Recipe::default(), size: 1., look: Look { x: 0.5, y: 0.5, um: 1. }, fit: true, screen: None, portion: 4., ready: 1., tx, rx, busy: None, word: String::new(), skin: worn, choosing: false, step: Step::Grain, alone: false, shelf: vec![], small: HashMap::new(), asked, reveal: false, tiny: None, films: vec![], filmed: None };
        if let Some(p) = first { app.open(p, &cc.egui_ctx); }
        Ok(Box::new(app))
    }))
}

fn read(p: &Path) -> Result<Pair, String> { files::open(p).map(|i| { let s = files::small(&i); (i, s) }) }
fn picture_of(ctx: &egui::Context, i: &image::RgbaImage) -> egui::TextureHandle { ctx.load_texture("small", egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i), egui::TextureOptions::LINEAR) }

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
        let Some(photo) = self.photo.clone() else { return }; self.busy = Some(0.); self.word.clear();
        let (tx, ctx, engine, r) = (self.tx.clone(), ctx.clone(), self.engine.clone(), self.recipe);
        let name = format!("{} {}.jpg", self.path.file_stem().unwrap_or_default().to_string_lossy(), FILMS[r.film].name); let dir = self.path.parent().map(PathBuf::from).unwrap_or_default();
        std::thread::spawn(move || {
            let mut d = rfd::FileDialog::new().set_title("Сохранить снимок").set_file_name(name).add_filter("JPEG", &["jpg"]).add_filter("PNG", &["png"]).add_filter("TIFF", &["tif"]); if dir.is_dir() { d = d.set_directory(dir); }
            let n = match d.save_file() {
                None => News::Nothing,
                Some(mut p) => { if p.extension().is_none() { p.set_extension("jpg"); }
                    let done = engine.render(&photo, &r, |k| { let _ = tx.send(News::Progress(k)); ctx.request_repaint(); true });
                    News::Saved(done.ok_or_else(|| "остановлено".to_string()).and_then(|i| crate::files::save(&i, &p)).map(|_| p)) }
            };
            let _ = tx.send(n); ctx.request_repaint();
        });
    }

    fn listen(&mut self, ctx: &egui::Context) {
        while let Ok(n) = self.rx.try_recv() { match n {
            News::Opened(p, Ok((img, small))) => {
                self.photo = Some(Arc::new(self.engine.load(&img))); self.tiny = Some(self.engine.load(&small)); self.filmed = None; self.printed = None; self.fit = true; self.word.clear();
                if !self.shelf.contains(&p) { self.shelf = files::beside(&p); self.small.clear(); }
                self.small.insert(p.clone(), Some(picture_of(ctx, &small))); self.path = p; self.reveal = true;
            }
            News::Opened(_, Err(e)) => self.word = e,
            News::Small(p, s) => { if let Some(s) = s { self.small.insert(p, Some(picture_of(ctx, &s))); } }
            News::Progress(k) => self.busy = Some(k),
            News::Saved(r) => { self.busy = None; self.word = match r { Ok(p) => format!("Сохранено: {}", p.file_name().unwrap_or_default().to_string_lossy()), Err(e) => e }; }
            News::Nothing => self.busy = None,
        } }
    }

    /// Снимок на каждой плёнке: проявляется заново, когда меняется экспозиция
    fn film_tiles(&mut self, still: bool) {
        let Some(tiny) = &self.tiny else { return }; let ev = self.recipe.ev.to_bits(); if self.filmed == Some(ev) || (!still && self.filmed.is_some()) { return; }
        if self.films.is_empty() { let mut r = self.target.renderer.write(); for _ in &FILMS { let s = self.engine.screen(files::SMALL.0, files::SMALL.1); let id = r.register_native_texture(&self.target.device, s.view(), wgpu::FilterMode::Linear); self.films.push((s, id)); } }
        for (i, (s, _)) in self.films.iter_mut().enumerate() { let r = Recipe { film: i, grain: false, ..self.recipe }; let print = self.engine.develop(tiny, &r); self.engine.show(s, tiny, &print, &r, Look { x: 0.5, y: 0.5, um: FRAME_UM / files::SMALL.0 as f32 }, false, 1); }
        self.filmed = Some(ev);
    }

    fn turn(&mut self, d: i32, ctx: &egui::Context) {
        match self.step {
            Step::Grain => self.recipe.film = (self.recipe.film as i32 + d).rem_euclid(FILMS.len() as i32) as usize,
            Step::Scene => if let Some(i) = self.shelf.iter().position(|p| *p == self.path) { let j = i as i32 + d; if j >= 0 && let Some(p) = self.shelf.get(j as usize) { self.open(p.clone(), ctx); } },
        }
    }

    fn keys(&mut self, ctx: &egui::Context) {
        let free = ctx.memory(|m| m.focused()).is_none(); let hit = |k: Key| ctx.input(|i| i.key_pressed(k) && !i.modifiers.any()); let with = |k: Key| ctx.input(|i| i.key_pressed(k) && i.modifiers.command);
        if with(Key::O) && self.busy.is_none() { self.ask(ctx); } if with(Key::S) && self.busy.is_none() { self.save(ctx); }
        if hit(Key::Num1) { self.step = Step::Scene; self.reveal = true; } if hit(Key::Num2) { self.step = Step::Grain; }
        if hit(Key::F) || (self.alone && hit(Key::Escape)) { self.alone = !self.alone; ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.alone)); }
        if free { let d = hit(Key::ArrowRight) as i32 - hit(Key::ArrowLeft) as i32; if d != 0 { self.turn(d, ctx); } }
    }

    /// Слова по краям
    fn around(&mut self, ui: &mut egui::Ui, k: &'static Skin, all: Rect) {
        let ctx = ui.ctx().clone(); let (has, free) = (self.photo.is_some(), self.busy.is_none());
        ui.painter().image(self.mark.id(), Rect::from_min_size(all.left_top() + vec2(20., 17.), vec2(34., 34.)), Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)), Color32::WHITE);
        ui.painter().text(all.left_top() + vec2(62., 34.), Align2::LEFT_CENTER, "Urd 400", k.title(), k.text);
        for (i, (s, icon, name)) in [(Step::Scene, Icon::Scene, "Сцена"), (Step::Grain, Icon::Grain, "Узор")].into_iter().enumerate() { if parts::step(ui, k, all.left_top() + vec2(24., 84. + i as f32 * 50.), icon, name, self.step == s).clicked() { self.step = s; self.reveal = true; } }

        let (x, top) = (all.right() - 24. - SIDE, all.top()); let line = top + 34. - k.body().size * 0.62;
        let (r, end) = parts::word(ui, k, pos2(x, line), "Открыть", free); if r.clicked() { self.ask(&ctx); }
        if parts::word(ui, k, pos2(end + 24., line), "Сохранить", has && free).0.clicked() { self.save(&ctx); }
        if parts::swatch(ui, k, pos2(x + SIDE, top + 25.)).clicked() { self.choosing = true; }
        ui.painter().text(pos2(x, top + 106.), Align2::LEFT_CENTER, if self.step == Step::Scene { "Сцена" } else { "Узор" }, k.title(), k.text);
        let at = pos2(x, top + 136.);
        match self.step {
            Step::Scene => { parts::slider(ui, k, at, SIDE, "Экспозиция", &mut self.recipe.ev, -3., 3., 0., |v| if v == 0. { "0".into() } else { format!("{v:+.1}").replace('.', ",").replace('-', "−") }); }
            Step::Grain => { parts::slider(ui, k, at, SIDE, "Размер зерна", &mut self.size, 0., 6., 1., |v| if v < 0.5 { "без зерна".into() } else if v == 1. { "как на плёнке".into() } else { format!("×{v:.1}").replace('.', ",") }); self.recipe.grain = self.size >= 0.5; self.recipe.grain_size = self.size.max(0.5); }
        }
        // что сейчас происходит
        let foot = pos2(x, all.bottom() - 26.); let p = ui.painter();
        if let Some(b) = self.busy { p.text(foot, Align2::LEFT_BOTTOM, format!("Проявляю {:.0} %", b * 100.), k.body(), k.text); p.hline(x..=x + SIDE, foot.y + 8., egui::Stroke::new(1., k.line)); parts::cut(p, x, foot.y + 8., SIDE * b, 2.4, k.accent); }
        else if !self.word.is_empty() { let g = p.layout(self.word.clone(), k.body(), k.text, SIDE); p.galley(pos2(x, foot.y - g.size().y), g, k.text); }
        else if has && !self.fit { p.text(foot, Align2::LEFT_BOTTOM, format!("Ближе в {:.0} раз", (self.whole_um() / self.look.um).max(1.)), k.body(), k.mute); }
    }

    fn whole_um(&self) -> f32 { let (Some(p), Some((s, _))) = (&self.photo, &self.screen) else { return 1. }; let mm = FRAME_UM / p.w.max(p.h) as f32; (p.w as f32 * mm / s.w as f32).max(p.h as f32 * mm / s.h as f32) }

    fn tiles(&mut self, ui: &mut egui::Ui, k: &'static Skin, rect: Rect) {
        if self.photo.is_none() { return; } let ctx = ui.ctx().clone(); if self.step == Step::Grain { let still = !ctx.input(|i| i.pointer.any_down()); self.film_tiles(still); }
        let n = if self.step == Step::Grain { FILMS.len() } else { self.shelf.len() }; let one = parts::TILE.x + 8.; let gap = 10.; let wide = n as f32 * (one + gap) - gap; let mut pick = None;
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| egui::ScrollArea::horizontal().id_salt(self.step == Step::Grain).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap; let pad = (rect.width() - wide) / 2.; if pad > gap { ui.add_space(pad - gap); }
            for i in 0..n { let r = match self.step {
                Step::Grain => { let r = parts::tile(ui, k, FILMS[i].name, self.films.get(i).map(|f| f.1), self.recipe.film == i).on_hover_text(FILMS[i].note); if r.clicked() { self.recipe.film = i; } r }
                Step::Scene => { let p = &self.shelf[i]; let on = *p == self.path; let seen = ui.is_rect_visible(Rect::from_min_size(ui.next_widget_position(), vec2(one, 80.)));
                    if seen && !self.small.contains_key(p) { self.small.insert(p.clone(), None); let _ = self.asked.send(p.clone()); }
                    let r = parts::tile(ui, k, &p.file_stem().unwrap_or_default().to_string_lossy(), self.small.get(p).and_then(|t| t.as_ref()).map(|t| t.id()), on); if r.clicked() && !on { pick = Some(p.clone()); } if on && self.reveal { r.scroll_to_me(Some(egui::Align::Center)); } r }
            }; let _ = r; }
        })));
        self.reveal = false; if let Some(p) = pick { self.open(p, &ctx); }
    }

    fn skins(&mut self, ctx: &egui::Context) {
        let now = &SKINS[self.skin]; let mut pick = None;
        let m = egui::Modal::new(egui::Id::unique("skins")).frame(egui::Frame::NONE.fill(now.field).stroke(egui::Stroke::new(1., now.line)).inner_margin(26)).show(ctx, |ui| {
            ui.set_width(492.); let title = |ui: &mut egui::Ui, t: &str| ui.label(egui::RichText::new(t).font(now.title()));
            title(ui, "Шкурка"); ui.add_space(8.);
            egui::Grid::new("skins").spacing(vec2(20., 14.)).show(ui, |ui| for (i, s) in SKINS.iter().enumerate() { if parts::sample(ui, now, s, i == self.skin).clicked() { pick = Some(i); } if i % 2 == 1 { ui.end_row(); } });
            ui.add_space(14.); title(ui, "Клавиши"); ui.add_space(6.);
            egui::Grid::new("keys").spacing(vec2(24., 5.)).show(ui, |ui| for (a, b) in [("Пробел", "держать: исходный снимок"), ("Колесо", "ближе и дальше"), ("Двойной щелчок", "к зёрнам и обратно"), ("Стрелки", "соседняя плитка"), ("1, 2", "Сцена, Узор"), ("F", "один снимок на весь экран"), ("Ctrl O, Ctrl S", "открыть, сохранить")] { ui.label(egui::RichText::new(a).color(now.text)); ui.label(egui::RichText::new(b).color(now.mute)); ui.end_row(); });
        });
        if m.should_close() || ctx.input(|i| i.key_pressed(Key::Escape)) { self.choosing = false; }
        if let Some(i) = pick { self.skin = i; SKINS[i].wear(ctx); skin::remember(i); }
    }

    fn picture(&mut self, ui: &mut egui::Ui, k: &'static Skin, rect: Rect) {
        let resp = ui.interact(rect, egui::Id::unique("picture"), Sense::click_and_drag()); let ppp = ui.ctx().pixels_per_point(); let rect = Rect::from_min_size((rect.min.to_vec2() * ppp).round().to_pos2() / ppp, rect.size());
        let Some(photo) = self.photo.clone() else { ui.painter().text(rect.center(), Align2::CENTER_CENTER, "Перетащи сюда снимок\nили нажми «Открыть»", egui::FontId::proportional(24.), k.mute); return };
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
        if resp.dragged() && !self.fit { let d = resp.drag_delta() * ppp; self.look.x -= d.x * self.look.um / frame[0]; self.look.y -= d.y * self.look.um / frame[1]; }
        if self.fit { self.look = Look { x: 0.5, y: 0.5, um: whole }; } else { self.look.um = self.look.um.min(whole); self.look.x = self.look.x.clamp(0., 1.); self.look.y = self.look.y.clamp(0., 1.); }
        // проявка
        let want = (self.recipe.film, self.recipe.ev.to_bits()); if self.printed != Some(want) { self.print = Some(self.engine.develop(&photo, &self.recipe)); self.printed = Some(want); }
        let (space, dt) = ui.input(|i| (i.key_down(egui::Key::Space), i.unstable_dt));
        if self.ready < 1. { self.portion = if dt < 0.020 { (self.portion * 1.4).min(96.) } else if dt > 0.040 { (self.portion * 0.6).max(1.) } else { self.portion }; }
        let (Some(print), Some((s, id))) = (&self.print, &mut self.screen) else { return };
        if self.busy.is_none() { s.bench = k.field.to_normalized_gamma_f32(); self.ready = self.engine.show(s, &photo, print, &self.recipe, self.look, space, self.portion as u32); if self.ready < 1. { ui.ctx().request_repaint(); } }
        ui.painter().image(*id, rect, egui::Rect::from_min_max(egui::pos2(0., 0.), egui::pos2(1., 1.)), Color32::WHITE);
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone(); self.listen(&ctx); let k = &SKINS[self.skin];
        if let Some(p) = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).find(|p| p.is_file())) { self.open(p, &ctx); }
        if !self.choosing { self.keys(&ctx); }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(k.field)).show(ui, |ui| {
            let all = ui.max_rect(); if self.alone { self.picture(ui, k, all); return; }
            let (left, right) = (all.left() + 176., all.right() - 24. - SIDE - 28.);
            self.picture(ui, k, Rect::from_min_max(pos2(left, all.top() + 22.), pos2(right, all.bottom() - 156.)));
            self.tiles(ui, k, Rect::from_min_max(pos2(left, all.bottom() - 142.), pos2(right, all.bottom() - 10.)));
            self.around(ui, k, all);
        });
        if self.choosing { self.skins(&ctx); }
    }
}

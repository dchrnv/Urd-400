//! Временное окно: проверить движок руками. Настоящий вид появится после макетов.
use eframe::{egui, egui_wgpu};
use crate::{parts::{self, Kind}, skin::{self, SKINS, Skin}};
use egui::{Color32, RichText, Sense, vec2};
use std::{path::PathBuf, sync::{Arc, mpsc::{Receiver, Sender, channel}}};
use urd_core::{Engine, FILMS, FRAME_UM, Look, OUT, Photo, Print, Recipe, Screen, wgpu};

/// самое сильное увеличение: микрон плёнки в одном пикселе экрана
const DEEP: f32 = 0.028;

enum News { Opened(PathBuf, Result<image::RgbaImage, String>), Progress(f32), Saved(Result<PathBuf, String>), Nothing }

struct App {
    engine: Arc<Engine>, target: egui_wgpu::RenderState, photo: Option<Arc<Photo>>, path: PathBuf,
    print: Option<Print>, printed: Option<(usize, u32)>, recipe: Recipe, look: Look, fit: bool,
    screen: Option<(Screen, egui::TextureId)>, portion: f32, ready: f32,
    tx: Sender<News>, rx: Receiver<News>, busy: Option<f32>, word: String,
    skin: usize, choosing: bool,
}

pub fn run(first: Option<PathBuf>) -> eframe::Result {
    let opt = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_title("Urd 400").with_app_id("urd-400").with_icon(eframe::icon_data::from_png_bytes(include_bytes!("icon.png")).unwrap_or_default()).with_inner_size([1280., 820.]).with_min_inner_size([720., 480.]), renderer: eframe::Renderer::Wgpu, ..Default::default() };
    eframe::run_native("Urd 400", opt, Box::new(move |cc| {
        let target = cc.wgpu_render_state.clone().ok_or("нет доступа к видеокарте")?;
        let worn = skin::last(); SKINS[worn].wear(&cc.egui_ctx); let (tx, rx) = channel();
        let app = App { engine: Arc::new(Engine::new(target.device.clone(), target.queue.clone())), target, photo: None, path: PathBuf::new(), print: None, printed: None, recipe: Recipe::default(), look: Look { x: 0.5, y: 0.5, um: 1. }, fit: true, screen: None, portion: 4., ready: 1., tx, rx, busy: None, word: String::new(), skin: worn, choosing: false };
        if let Some(p) = first { app.open(p, &cc.egui_ctx); }
        Ok(Box::new(app))
    }))
}

impl App {
    fn open(&self, p: PathBuf, ctx: &egui::Context) { let (tx, ctx) = (self.tx.clone(), ctx.clone()); std::thread::spawn(move || { let r = crate::files::open(&p); let _ = tx.send(News::Opened(p, r)); ctx.request_repaint(); }); }

    fn ask(&self, ctx: &egui::Context) {
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let n = match rfd::FileDialog::new().set_title("Открыть снимок").add_filter("Снимки", &["jpg", "jpeg", "png", "webp", "tif", "tiff", "JPG", "JPEG", "PNG", "TIF", "TIFF"]).pick_file() { Some(p) => { let r = crate::files::open(&p); News::Opened(p, r) } None => News::Nothing };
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

    fn listen(&mut self) {
        while let Ok(n) = self.rx.try_recv() { match n {
            News::Opened(p, Ok(img)) => { self.photo = Some(Arc::new(self.engine.load(&img))); self.path = p; self.printed = None; self.fit = true; self.word.clear(); }
            News::Opened(_, Err(e)) => self.word = e,
            News::Progress(k) => self.busy = Some(k),
            News::Saved(r) => { self.busy = None; self.word = match r { Ok(p) => format!("Сохранено: {}", p.file_name().unwrap_or_default().to_string_lossy()), Err(e) => e }; }
            News::Nothing => self.busy = None,
        } }
    }

    fn panel(&mut self, ui: &mut egui::Ui, k: &'static Skin) {
        let ctx = ui.ctx().clone(); let has = self.photo.is_some(); let free = self.busy.is_none(); let title = |ui: &mut egui::Ui, t: &str| { ui.add_space(12.); ui.label(if k.cut { RichText::new(t).font(k.title(17.)).color(k.text) } else { RichText::new(t).color(k.mute) }); };
        ui.add_space(12.);
        ui.horizontal(|ui| { ui.heading("Urd 400"); ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| if parts::swatch(ui, k).clicked() { self.choosing = true; }); });
        ui.add_space(4.);
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 8.) / 2.;
            if ui.add_enabled_ui(free, |ui| parts::button(ui, k, "Открыть", vec2(w, 40.), Kind::Plain, false)).inner.clicked() { self.ask(&ctx); }
            if ui.add_enabled_ui(has && free, |ui| parts::button(ui, k, "Сохранить", vec2(w, 40.), Kind::Main, false)).inner.clicked() { self.save(&ctx); }
        });
        ui.add_space(12.);
        parts::slider(ui, k, "Экспозиция", &mut self.recipe.ev, -3., 3., 0., |v| if v == 0. { "0".into() } else { format!("{v:+.1}").replace('.', ",") });
        title(ui, "Плёнка");
        for (i, f) in FILMS.iter().enumerate() {
            let size = vec2(ui.available_width(), if k.cut { 34. } else { 40. });
            if parts::button(ui, k, f.name, size, Kind::Row, self.recipe.film == i).on_hover_text(f.note).clicked() { self.recipe.film = i; }
        }
        ui.add_space(12.);
        parts::toggle(ui, k, "Зерно из кристаллов", &mut self.recipe.grain);
        if self.recipe.grain { parts::slider(ui, k, "Размер зерна", &mut self.recipe.grain_size, 1., 6., 1., |v| if v == 1. { "как на плёнке".into() } else { format!("×{v:.1}").replace('.', ",") }); }
        title(ui, "Вид");
        ui.horizontal(|ui| { let all = ui.available_width() - 16.; for (t, um, part) in [("Весь", 0., 0.27), ("Зёрна", 0.25, 0.31), ("Кристаллы", 0.05, 0.42)] { if ui.add_enabled_ui(has, |ui| parts::button(ui, k, t, vec2(all * part, 38.), Kind::Plain, false)).inner.clicked() { if um == 0. { self.fit = true; } else { self.fit = false; self.look.um = um; } } } });
        ui.add_space(6.); ui.label(RichText::new("Колесо приближает, мышь двигает.\nПробел держать: исходный снимок.").color(k.mute).size(15.));
        ui.add_space(6.);
        if let Some(b) = self.busy { ui.add(egui::ProgressBar::new(b).fill(k.accent).text(RichText::new(format!("Проявляю {:.0} %", b * 100.)).color(k.text))); } else if !self.word.is_empty() { ui.label(&self.word); }
    }

    fn skins(&mut self, ctx: &egui::Context) {
        let now = &SKINS[self.skin]; let mut pick = None;
        let m = egui::Modal::new(egui::Id::unique("skins")).frame(egui::Frame::NONE.fill(now.card).corner_radius(if now.cut { 0 } else { 4 }).stroke(egui::Stroke::new(1., now.hover)).inner_margin(20)).show(ctx, |ui| {
            ui.set_width(604.); ui.horizontal(|ui| { ui.heading("Шкурка"); ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| if parts::button(ui, now, "Готово", vec2(if now.cut { 60. } else { 96. }, 38.), Kind::Plain, false).clicked() { self.choosing = false; }); });
            ui.add_space(6.); egui::Grid::new("skins").spacing(vec2(8., 8.)).show(ui, |ui| for (i, s) in SKINS.iter().enumerate() { if parts::card(ui, now, s, i == self.skin).clicked() { pick = Some(i); } if i % 3 == 2 { ui.end_row(); } });
            ui.add_space(4.); ui.label(RichText::new("Красит только окно. Поле вокруг снимка всегда без оттенка, чтобы цвет виделся честно.").color(now.mute).size(15.));
        });
        if m.should_close() { self.choosing = false; }
        if let Some(i) = pick { self.skin = i; SKINS[i].wear(ctx); skin::remember(i); }
    }

    fn picture(&mut self, ui: &mut egui::Ui, k: &'static Skin) {
        let (rect, resp) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag()); let ppp = ui.ctx().pixels_per_point();
        let Some(photo) = self.photo.clone() else {
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "Перетащи сюда снимок\nили нажми «Открыть»", egui::FontId::proportional(24.), k.mute.lerp_to_gamma(if k.light { Color32::BLACK } else { k.mute }, 0.4)); return;
        };
        let (w, h) = (((rect.width() * ppp) as u32).max(8), ((rect.height() * ppp) as u32).max(8));
        if self.screen.as_ref().is_none_or(|(s, _)| (s.w, s.h) != (w, h)) {
            let s = self.engine.screen(w, h); let mut r = self.target.renderer.write();
            let id = match self.screen.take() { Some((_, id)) => { r.update_egui_texture_from_wgpu_texture(&self.target.device, s.view(), wgpu::FilterMode::Nearest, id); id } None => r.register_native_texture(&self.target.device, s.view(), wgpu::FilterMode::Nearest) };
            self.screen = Some((s, id)); debug_assert_eq!(OUT, wgpu::TextureFormat::Rgba8Unorm);
        }
        // вид
        let mm = FRAME_UM / photo.w.max(photo.h) as f32; let frame = [photo.w as f32 * mm, photo.h as f32 * mm]; let whole = (frame[0] / w as f32).max(frame[1] / h as f32) * 1.03;
        let (scroll, pinch, hover) = ui.input(|i| (i.smooth_scroll_delta().y, i.zoom_delta(), i.pointer.hover_pos()));
        if resp.hovered() && (scroll != 0. || pinch != 1.) && let Some(p) = hover {
            let old = if self.fit { whole } else { self.look.um }; let new = (old * (-scroll * 0.006).exp() / pinch).clamp(DEEP, whole);
            if self.fit { self.look.x = 0.5; self.look.y = 0.5; }
            let d = (p - rect.center()) * ppp; self.look.x += d.x * (old - new) / frame[0]; self.look.y += d.y * (old - new) / frame[1]; self.look.um = new; self.fit = new >= whole * 0.999;
        }
        if resp.dragged() && !self.fit { let d = resp.drag_delta() * ppp; self.look.x -= d.x * self.look.um / frame[0]; self.look.y -= d.y * self.look.um / frame[1]; }
        if self.fit { self.look = Look { x: 0.5, y: 0.5, um: whole }; } else { self.look.um = self.look.um.min(whole); self.look.x = self.look.x.clamp(0., 1.); self.look.y = self.look.y.clamp(0., 1.); }
        // проявка
        let want = (self.recipe.film, self.recipe.ev.to_bits()); if self.printed != Some(want) { self.print = Some(self.engine.develop(&photo, &self.recipe)); self.printed = Some(want); }
        let (space, dt) = ui.input(|i| (i.key_down(egui::Key::Space), i.unstable_dt));
        if self.ready < 1. { self.portion = if dt < 0.020 { (self.portion * 1.4).min(96.) } else if dt > 0.040 { (self.portion * 0.6).max(1.) } else { self.portion }; }
        let (Some(print), Some((s, id))) = (&self.print, &mut self.screen) else { return };
        if self.busy.is_none() { s.bench = k.bench().to_normalized_gamma_f32(); self.ready = self.engine.show(s, &photo, print, &self.recipe, self.look, space, self.portion as u32); if self.ready < 1. { ui.ctx().request_repaint(); } }
        ui.painter().image(*id, rect, egui::Rect::from_min_max(egui::pos2(0., 0.), egui::pos2(1., 1.)), Color32::WHITE);
        let tag = format!("×{:.0}", whole / self.look.um); let at = rect.left_bottom() + vec2(16., -16.); let g = ui.painter().layout_no_wrap(tag, egui::FontId::proportional(16.), Color32::from_gray(0xf0));
        let r = egui::Align2::LEFT_BOTTOM.anchor_size(at, g.size() + vec2(20., 12.)); ui.painter().rect_filled(r, 2., Color32::from_black_alpha(170)); ui.painter().galley(r.min + vec2(10., 6.), g, Color32::from_gray(0xf0));
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.listen(); let k = &SKINS[self.skin]; let ctx = ui.ctx().clone();
        if let Some(p) = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).find(|p| p.is_file())) { self.open(p, &ctx); }
        egui::Panel::right("panel").exact_size(316.).resizable(false).frame(egui::Frame::NONE.fill(k.panel).inner_margin(egui::Margin::symmetric(18, 6))).show_separator_line(false).show(ui, |ui| { let r = ui.max_rect().expand2(vec2(18., 6.)); parts::sheet(&ui.painter().with_clip_rect(r), k, r); egui::ScrollArea::vertical().show(ui, |ui| self.panel(ui, k)); });
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(k.bench())).show(ui, |ui| self.picture(ui, k));
        if self.choosing { self.skins(&ctx); }
    }
}

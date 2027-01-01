//! Движок Urd 400. Снимок проявляется на видеокарте в четыре шага: сцена, объектив, узор, отпечаток.
//! Окна здесь нет: одним и тем же движком пользуются программа, командная строка и будущая сборка для Android.

mod frame;
pub mod fx;
pub mod depth;
mod film;
mod figure;
pub mod lab;
pub mod look;
mod lens;
mod net;
mod paper;
mod raise;
pub mod spark;
pub use frame::{Cut, Window};
pub mod lines;
pub mod mat;
pub mod wipe;
pub use wipe::{Stroke, Wipes};
pub use mat::{Board, KINDS, Mat, Note};
pub use lab::Lab;
pub use fx::Fx;
pub use film::{Crystal, FILMS, Film};
pub use lens::{GLASS, Iris, LENSES, Lens};
pub use paper::{MIRROR, PAPERS, Paper};
pub use wgpu;

use std::sync::{Arc, Mutex, OnceLock, atomic::{AtomicU64, Ordering}};
use wgpu::TextureFormat as F;

/// Длинная сторона узкого кадра, мкм
pub const FRAME_UM: f32 = 36_000.;
const WORK: F = F::Rgba16Float;
const ACC: F = F::Rgba32Float;
pub const OUT: F = F::Rgba8Unorm;
/// Сколько проб на пиксель самое большее: дальше разницы не видно
const MOST: u32 = 1024;

type Data = [[f32; 4]; 20];

struct Tex { view: wgpu::TextureView, raw: wgpu::Texture, w: u32, h: u32 }

struct Pipes { scene: [wgpu::RenderPipeline; 11], adjust: wgpu::RenderPipeline, linear: wgpu::RenderPipeline, copy: wgpu::RenderPipeline, blur: wgpu::RenderPipeline, high: wgpu::RenderPipeline, film: wgpu::RenderPipeline, grain: wgpu::RenderPipeline, view: wgpu::RenderPipeline,
    reply: wgpu::RenderPipeline, blend: wgpu::RenderPipeline, stamp: wgpu::RenderPipeline, plain: wgpu::RenderPipeline, three: wgpu::RenderPipeline, cut: wgpu::RenderPipeline, glass: wgpu::RenderPipeline, card: wgpu::RenderPipeline, look: wgpu::RenderPipeline, layers: wgpu::RenderPipeline, duo: wgpu::RenderPipeline }

pub struct Engine { device: wgpu::Device, queue: wgpu::Queue, layout: wgpu::BindGroupLayout, sampler: wgpu::Sampler, pipes: Pipes, blank: Tex, raise: OnceLock<Option<raise::Raise>> }

/// Загруженный снимок
pub struct Photo { srgb: Arc<Tex>, linear: Arc<Tex>, /// снимок до ретуши, для «до и после»
    was: Option<Arc<Tex>>, /// файл в полном размере: из него берётся то, что рассматривают вблизи
    source: Option<Arc<raise::Source>>, depth: OnceLock<Arc<depth::Depth>>,
    /// силуэт для последней точки наводки
    relief: Mutex<Option<((u32, bool), Arc<Tex>)>>,
    /// глубина без силуэта, сглаженная, и её доли: по ней ложится свет лампы
    form: OnceLock<(Tex, [f32; 20])>, /// где горят огни
    sky: Arc<spark::Sky>, pub w: u32, pub h: u32 }
impl Photo { /// Огни, от которых сейчас растут лучи
    pub fn lit(&self, l: &Lab) -> Vec<spark::Spark> { self.sky.lit(l) }
    /// Светлое место рядом со щелчком
    pub fn bright(&self, at: [f32; 2]) -> [f32; 2] { self.sky.near(at) }
    /// Нашлись ли огни сами
    pub fn sparks(&self) -> usize { self.sky.found().len() }
    pub fn depth(&self) -> Option<&Arc<depth::Depth>> { self.depth.get() } }

/// Свет, прошедший через объектив
pub struct Scene { tex: Option<Tex> }

/// Свет и цвет снимка до плёнки, всё от -1 до 1
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Light { pub contrast: f32, pub high: f32, pub low: f32, pub white: f32, pub black: f32, pub warm: f32, pub tint: f32, pub vivid: f32, pub sat: f32 }
impl Light {
    /// Баланс белого, при котором этот цвет (линейный) станет серым
    pub fn grey(&mut self, c: [f32; 3]) { let l = c.map(|v| v.max(1e-4).log2()); self.warm = ((l[2] - l[0]) / 1.6).clamp(-1., 1.); self.tint = ((2. * l[1] - l[0] - l[2]) / 1.5).clamp(-1., 1.); }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tone { lab: Lab, film: usize, blind: bool, three: Option<f32>, ev: f32, cmy: [f32; 3], light: Light, fx: Fx, cut: Option<Cut>, focus: Option<u32> }

/// Рецепт: всё, что пользователь выбрал
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Recipe {
    /// сцена: экспозиция в ступенях и три цветных стекла, от -1 до 1
    pub ev: f32, pub cmy: [f32; 3], pub light: Light, pub fx: Fx,
    /// погашенные разделы сцены, по биту на раздел: ручки помнят своё, но не действуют
    pub mute: u32,
    /// кадр; `uncut`: показать снимок весь, пока его выбирают
    pub cut: Cut, pub uncut: bool,
    /// старое стекло; None: снимок как есть
    pub lens: Option<usize>,
    /// диафрагма: 0 закрыта, 1 открыта до конца
    pub open: f32,
    /// пейзаж или портрет, от 0 до 1
    pub deep: f32,
    /// куда навели: место на снимке и его глубина
    pub focus: [f32; 3],
    /// осталось от фокусного расстояния: читается из старых записей, ни на что не действует
    pub mm: f32,
    /// узор; `mesh`: яркость лампы за сеткой
    pub film: usize, pub grain: bool, pub grain_size: f32, pub mesh: f32,
    /// отпечаток: материал, фактура, возраст, край, наклон
    pub paper: usize, pub tex: f32, pub age: f32, pub edge: f32, pub tilt: f32,
    /// фильтры, формат, проявка, бумага
    pub lab: Lab,
    /// рамка и подписи
    pub mat: Mat,
    /// что убрано со снимка
    pub wipes: Wipes,
}
impl Default for Recipe { fn default() -> Self { Recipe { ev: 0., cmy: [0.; 3], light: Light::default(), fx: Fx::default(), mute: 0, cut: Cut::default(), uncut: false, lens: None, open: 0.8, deep: 1., focus: [0.5, 0.5, 0.8], mm: 50., film: 0, grain: true, grain_size: 1., mesh: 0.8, paper: 0, tex: 0.6, age: 0.35, edge: 0.6, lab: Lab::default(), mat: Mat::default(), wipes: Wipes::default(), tilt: 0. } } }
impl Recipe {
    /// Что на самом деле в камере: старый способ приносит свою эмульсию, трём пластинкам нужен цвет
    fn film(&self) -> Film { self.lab.develop(self.loaded()) }
    fn loaded(&self) -> Film {
        let f = FILMS[self.film]; let p = &PAPERS[self.paper];
        if p.blind { if f.is_mesh() { return f; } Film { mono: true, pan: paper::BLUE, ..if f.mono { f } else { FILMS[film::TRIX] } } } else if self.paper == paper::THREE && f.mono { FILMS[film::PORTRA] } else { f }
    }
    fn radius(&self) -> f32 { let f = self.film(); f.crystal_radius() * self.grain_size * if f.kind == lab::KIND_GRAIN { 1. / self.lab.scale() } else { 1. } * if f.is_mesh() { 1. } else { PAPERS[self.paper].fine } }
    /// Всё, от чего зависит объектив: пока оно то же, проходить стекло заново не нужно
    pub fn glass(&self) -> Option<(usize, u32, [[f32; 3]; lab::STARS])> { self.lens.map(|l| (l, self.open.to_bits(), if LENSES[l].iris.sharp() { self.lab.star } else { Default::default() })) }
    /// Рецепт без погашенных разделов
    pub fn heard(&self) -> Recipe {
        let mut r = *self; if r.mute == 0 { return r; } let l = r.light; let off = |i: u32| self.mute >> i & 1 == 1;
        if off(0) { r.ev = 0.; r.light = Light { warm: l.warm, tint: l.tint, vivid: l.vivid, sat: l.sat, ..Light::default() }; } if off(1) { r.light = Light { warm: 0., tint: 0., vivid: 0., sat: 0., ..r.light }; } if off(2) { r.cmy = [0.; 3]; }
        for (i, _, a, b) in &fx::SECTIONS { if off(*i) { r.fx.reset(*a, *b); } } r.mute = 0; r
    }
    /// Всё, от чего зависит отпечаток без зерна
    pub fn tone(&self) -> Tone { let r = self.heard(); Tone { lab: Lab { shade: 0, weave: 0, ..r.lab }, film: r.film, blind: PAPERS[r.paper].blind, three: (r.paper == paper::THREE).then_some(r.age), ev: r.ev, cmy: r.cmy, light: r.light, fx: r.fx, cut: (r.fx[fx::VIG] != 0. || r.lab.look > 0 || FILMS[r.film].kind == lab::KIND_INSTANT).then_some(r.cut), focus: r.fx.layered().then_some(r.focus[2].to_bits()) } }
    /// Что с плёнки попадает на бумагу
    pub fn window(&self, w: u32, h: u32) -> Window { let k = FRAME_UM / w.max(h) as f32; let f = [w as f32 * k, h as f32 * k]; if self.uncut { self.cut.whole(f).0 } else { self.framed(f).window(f) } }
    /// Карточка моменталки, если плёнка моментальная
    pub fn card(&self) -> Option<u8> { self.lab.card_of(&FILMS[self.film]) }
    /// Кадр, обрезанный под карточку: сам кадр пользователя не меняется
    fn framed(&self, film: [f32; 2]) -> Cut { let mut c = self.cut; if let Some(n) = self.card() { let o = c.laid(film); let now = c.s[0] * o[0] / (c.s[1] * o[1]); let want = lab::card_shape(n, now >= 1.).1; if now > want { c.s[0] *= want / now; } else { c.s[1] *= now / want; } } c }
    /// Рамка вместе с карточкой. Если рамку выбрали рукой, карточку она заменяет
    pub fn framing(&self) -> Mat { match self.card() { Some(n) if self.mat.kind == 0 => Mat { kind: 3, card: n, rim: self.lab.rim, form: 0, ..self.mat }, _ => self.mat } }
    /// Лист целиком, вместе с рамкой. Пока выбирают кадр, рамки нет
    pub fn board(&self, w: u32, h: u32) -> Board { Board::new(if self.uncut { Mat::default() } else { self.framing() }, self.window(w, h)) }
    pub fn unframed(&self) -> Recipe { Recipe { mat: Mat::default(), lab: Lab { card: 1, ..self.lab }, ..*self } }
}

/// Отпечаток без зерна: по нему раскладываются кристаллы
pub struct Print { tone: Tex, id: u64 }

/// Откуда смотрим: центр в долях кадра и сколько микрон плёнки в одном пикселе
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look { pub x: f32, pub y: f32, pub um: f32 }

/// Картинка на экране. Зерно накапливается от кадра к кадру: снимок допроявляется на глазах
pub struct Screen { acc: [Tex; 2], out: Tex, cur: usize, count: u32, key: Option<(u64, Look, Recipe, u32, [u32; 4])>, dress: Option<[f32; 7]>, mat: Option<Tex>, framed: bool, matted: Option<(Mat, Look, [f32; 4])>, pub w: u32, pub h: u32,
    /// цвет поля вокруг снимка
    pub bench: [f32; 4],
    /// отметить пересветы и провалы прямо на снимке
    pub warn: bool, /// окно, в котором снимок рассматривают: вблизи сетка показывает цвет ячеек ценой яркости. Файлу это не нужно
    pub loupe: bool,
    near: raise::Near }
impl Screen { pub fn view(&self) -> &wgpu::TextureView { &self.out.view } }

static NEXT: AtomicU64 = AtomicU64::new(1);

impl Engine {
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        let tex = |i, filterable| wgpu::BindGroupLayoutEntry { binding: i, visibility: wgpu::ShaderStages::FRAGMENT, count: None, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false } };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("urd"), entries: &[
            wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::FRAGMENT, count: None, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None } },
            wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, count: None, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering) },
            tex(2, true), tex(3, true), tex(4, true), tex(5, true), tex(6, false),
        ] });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("urd"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let common = include_str!("shaders/common.wgsl");
        let module = |name, text: &str| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(name), source: wgpu::ShaderSource::Wgsl(format!("{common}\n{text}").into()) });
        let (prep, film, grain) = (module("prep", include_str!("shaders/prep.wgsl")), module("film", include_str!("shaders/film.wgsl")), module("grain", concat!(include_str!("shaders/grain.wgsl"), "\n", include_str!("shaders/print.wgsl")))); let lens = module("lens", include_str!("shaders/lens.wgsl"));
        let pipe = |m: &wgpu::ShaderModule, entry: &str, format| device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(entry), layout: Some(&pl),
            vertex: wgpu::VertexState { module: m, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(), depth_stencil: None, multisample: Default::default(),
            fragment: Some(wgpu::FragmentState { module: m, entry_point: Some(entry), compilation_options: Default::default(), targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })] }),
            multiview_mask: None, cache: None,
        });
        let instant = module("instant", include_str!("shaders/instant.wgsl")); let looks = module("look", include_str!("shaders/look.wgsl")); let deep = module("layers", include_str!("shaders/layers.wgsl")); let region = module("region", include_str!("shaders/region.wgsl")); let scene = module("scene", include_str!("shaders/scene.wgsl"));
        let pipes = Pipes { scene: ["mend", "calm", "crisp", "haze", "hues", "tilt", "smear", "mist", "wear", "sieve", "irises"].map(|e| pipe(&scene, e, WORK)), adjust: pipe(&prep, "adjust", WORK), linear: pipe(&prep, "linear", WORK), copy: pipe(&prep, "copy", WORK), blur: pipe(&prep, "blur", WORK), high: pipe(&prep, "high", WORK), film: pipe(&film, "film", WORK), grain: pipe(&grain, "grain", ACC), view: pipe(&grain, "view", OUT),
            reply: pipe(&region, "reply", WORK), blend: pipe(&region, "blend", WORK), stamp: pipe(&region, "stamp", WORK), plain: pipe(&region, "plain", WORK), three: pipe(&prep, "three", WORK), cut: pipe(&lens, "cut", WORK), glass: pipe(&lens, "glass", WORK), card: pipe(&instant, "card", WORK), look: pipe(&looks, "look", WORK), layers: pipe(&deep, "layers", WORK), duo: pipe(&deep, "duo", WORK) };
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
        let blank = make(&device, 1, 1, WORK);
        Engine { device, queue, layout, sampler, pipes, blank, raise: OnceLock::new() }
    }

    /// Движок без окна: для командной строки и проверок
    pub async fn headless() -> Result<Self, String> {
        let inst = wgpu::Instance::default();
        let ad = inst.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() }).await.map_err(|e| format!("видеокарта не найдена: {e}"))?;
        let (device, queue) = ad.request_device(&wgpu::DeviceDescriptor { required_limits: ad.limits(), ..Default::default() }).await.map_err(|e| format!("видеокарта не отвечает: {e}"))?;
        Ok(Self::new(device, queue))
    }

    fn target(&self, w: u32, h: u32, f: F) -> Tex { make(&self.device, w.max(1), h.max(1), f) }

    fn draw(&self, pipe: &wgpu::RenderPipeline, to: &Tex, data: &Data, tex: &[&Tex], acc: Option<&Tex>, clear: bool) {
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: size_of::<Data>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        self.queue.write_buffer(&buf, 0, bytemuck::cast_slice(data));
        let t = |i: usize| wgpu::BindingResource::TextureView(&tex.get(i).unwrap_or(&&self.blank).view);
        let bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.layout, entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: buf.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            wgpu::BindGroupEntry { binding: 2, resource: t(0) }, wgpu::BindGroupEntry { binding: 3, resource: t(1) }, wgpu::BindGroupEntry { binding: 4, resource: t(2) }, wgpu::BindGroupEntry { binding: 5, resource: t(3) },
            wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::TextureView(&acc.unwrap_or(&self.blank).view) },
        ] });
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let load = if clear { wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT) } else { wgpu::LoadOp::Load };
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &to.view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })], ..Default::default() });
            pass.set_pipeline(pipe); pass.set_bind_group(0, &bind, &[]); pass.draw(0..3, 0..1);
        }
        self.queue.submit([enc.finish()]);
    }

    fn blur(&self, src: &Tex, sigma: f32) -> Tex {
        let mut s = sigma; let mut held: Option<Tex> = None;
        while s > 5. && held.as_ref().unwrap_or(src).w.min(held.as_ref().unwrap_or(src).h) > 24 {
            let from = held.as_ref().unwrap_or(src); let d = self.target((from.w / 2).max(8), (from.h / 2).max(8), WORK);
            self.draw(&self.pipes.copy, &d, &[[0.; 4]; 20], &[from], None, true); held = Some(d); s /= 2.;
        }
        let from = held.as_ref().unwrap_or(src); let s = s.max(0.35); let (a, b) = (self.target(from.w, from.h, WORK), self.target(from.w, from.h, WORK));
        let mut p: Data = [[0.; 4]; 20];
        p[0] = [1. / from.w as f32, 0., s, 0.]; self.draw(&self.pipes.blur, &a, &p, &[from], None, true);
        p[0] = [0., 1. / from.h as f32, s, 0.]; self.draw(&self.pipes.blur, &b, &p, &[&a], None, true);
        b
    }

    /// `most`: длинная сторона, больше которой снимок уменьшается
    pub fn load(&self, img: &image::RgbaImage, most: u32) -> Photo {
        let sky = Arc::new(spark::Sky::new(img)); let most = self.device.limits().max_texture_dimension_2d.min(most); let (w, h) = img.dimensions();
        let small; let img = if w.max(h) > most { let k = most as f32 / w.max(h) as f32; small = image::imageops::resize(img, (w as f32 * k) as u32, (h as f32 * k) as u32, image::imageops::FilterType::Lanczos3); &small } else { img };
        let (w, h) = img.dimensions(); let srgb = self.target(w, h, F::Rgba8Unorm);
        self.queue.write_texture(srgb.raw.as_image_copy(), img, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: None }, wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 });
        let linear = self.target(w, h, WORK); self.draw(&self.pipes.linear, &linear, &[[0.; 4]; 20], &[&srgb], None, true);
        Photo { srgb: Arc::new(srgb), linear: Arc::new(linear), was: None, source: None, depth: OnceLock::new(), relief: Mutex::new(None), form: OnceLock::new(), sky, w, h }
    }

    /// Снимок вместе с файлом в полном размере: вблизи он показывается без потерь. `was`: каким файл был до ретуши
    pub fn whole(&self, p: Photo, img: Arc<image::RgbaImage>, was: Option<Arc<image::RgbaImage>>) -> Photo { Photo { source: Some(Arc::new(raise::Source { img, was, tiles: Default::default() })), ..p } }

    /// Отретушированный снимок, который помнит, каким был
    pub fn retouched(&self, img: &image::RgbaImage, most: u32, was: &Photo) -> Photo { Photo { was: Some(was.srgb.clone()), ..self.load(img, most) } }
    /// Тот же снимок с другой картой глубины
    pub fn deepened(&self, p: &Photo, d: Arc<depth::Depth>) -> Photo { Photo { srgb: p.srgb.clone(), linear: p.linear.clone(), was: p.was.clone(), source: p.source.clone(), depth: OnceLock::from(d), relief: Mutex::new(None), form: OnceLock::new(), sky: p.sky.clone(), w: p.w, h: p.h } }
    /// Приложить к снимку его карту глубины. Без неё объектив меняет только цвет и края
    pub fn attach(&self, photo: &Photo, d: Arc<depth::Depth>) { let _ = photo.depth.set(d); }

    /// Глубина в красном, силуэт в зелёном, силуэт с запасом в синем. Край проводится заново по снимку в полном размере
    fn relief(&self, photo: &Photo, d: &depth::Depth, zf: f32, cut: bool) -> Tex {
        let (m, k) = d.figure(zf, cut); let (w, h) = (d.w as u32, d.h as u32); let bits = |k: &[[f32; 4]]| -> Vec<u16> { k.iter().flatten().map(|v| half(*v)).collect() };
        let put = |w: u32, h: u32, f: F, bytes: &[u8]| { let t = self.target(w, h, f); self.queue.write_texture(t.raw.as_image_copy(), bytes, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bytes.len() as u32 / h), rows_per_image: None }, wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }); t };
        let map = put(w, h, F::Rgba8Unorm, m.as_flattened()); let mut p: Data = [[0.; 4]; 20]; let (mut own, mut slope) = (None, None);
        if let Some((w, h, a, k)) = d.fine(zf, photo.w.max(photo.h)) { p[0][0] = if k.is_some() { 2. } else { 1. }; own = Some(put(w, h, F::Rgba8Unorm, &a)); slope = k.map(|k| put(w, h, WORK, bytemuck::cast_slice(&bits(&k)))); }
        let slope = slope.unwrap_or_else(|| put(w, h, WORK, bytemuck::cast_slice(&bits(&k)))); let t = self.target(photo.w, photo.h, WORK); self.draw(&self.pipes.cut, &t, &p, &[&photo.srgb, &map, &slope, own.as_ref().unwrap_or(&self.blank)], None, true); t
    }

    /// Карта глубины на видеокарте. Без `key` годится любая, какая уже есть
    fn depth_of(&self, photo: &Photo, d: &depth::Depth, key: Option<(u32, bool)>) -> Arc<Tex> {
        let mut held = photo.relief.lock().unwrap_or_else(|e| e.into_inner()); if let Some((k, t)) = &*held && key.is_none_or(|q| q == *k) { return t.clone(); }
        let key = key.unwrap_or((0.8f32.to_bits(), false)); let t = Arc::new(self.relief(photo, d, f32::from_bits(key.0), key.1)); *held = Some((key, t.clone())); t
    }

    /// Какой силуэт нужен рецепту: объектив и слои берут один и тот же
    fn relief_key(r: &Recipe) -> (u32, bool) { (r.focus[2].to_bits(), false) }
    fn form(&self, d: &depth::Depth) -> Tex {
        let (w, h) = (d.w as u32, d.h as u32); let (t, both) = (self.target(w, h, WORK), self.target(w, h, WORK)); let sky = d.sky(); let px: Vec<u16> = d.z.iter().enumerate().flat_map(|(i, z)| [half(*z), half(sky.as_ref().map_or(0., |s| s[i])), 0, half(1.)]).collect();
        self.queue.write_texture(t.raw.as_image_copy(), bytemuck::cast_slice(&px), wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 8), rows_per_image: None }, wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }); let calm = self.blur(&t, w.max(h) as f32 * 0.0035); self.draw(&self.pipes.duo, &both, &[[0.; 4]; 20], &[&calm, &t], None, true); both
    }

    /// Сцена между объективом и плёнкой: каждый проход включается, только если его ручки тронуты
    fn look(&self, photo: &Photo, light: &Tex, r: &Recipe) -> Tex {
        let l = look::of(r.lab.look, &r.lab.vibe); let film = Self::frame(photo); let win = r.framed(film).window(film); let mut p: Data = [[0.; 4]; 20]; let with = |v: [f32; 3], k: f32| [v[0], v[1], v[2], k];
        p[0] = l.curve; p[1] = with(l.shade, if r.lab.look > 0 { r.lab.look_power } else { 1. }); p[2] = with(l.mid, r.lab.mood); p[3] = with(l.light, l.color[3]); p[4] = l.color; p[5] = with(l.mix, 0.); for (i, v) in [l.warm, l.green, l.blue].into_iter().enumerate() { p[6 + i] = [v[0].to_radians(), v[1], v[2], 0.]; }
        p[9] = [win.c[0], win.c[1], win.s[0], win.s[1]]; p[10] = win.back(); p[11] = [film[0], film[1], win.p[0], win.p[1]]; let t = self.target(photo.w, photo.h, WORK); self.draw(&self.pipes.look, &t, &p, &[light], None, true); t
    }
    fn dress(&self, photo: &Photo, light: &Tex, r: &Recipe) -> Option<Tex> {
        use fx::*; let f = &r.fx; let (w, h) = (photo.w, photo.h); let long = w.max(h) as f32; let side = [w as f32 / long, h as f32 / long]; let zero: Data = [[0.; 4]; 20]; let on = |v: &[usize]| v.iter().any(|i| f[*i] != 0.); let mut now: Option<Tex> = None;
        let run = |i: usize, p: &Data, tex: &[&Tex]| { let t = self.target(w, h, WORK); self.draw(&self.pipes.scene[i], &t, p, tex, None, true); t };
        let mut p = zero;
        if r.lab.filter != [0; 3] { now = Some(self.filter(light, &r.lab, side)); }
        if on(&[BEND, CORNER, PURPLE, GREEN, FRINGE]) { p[0] = [f[BEND], f[CORNER], f[PURPLE], f[GREEN]]; p[1] = [f[FRINGE], side[0], side[1], 1. / 2600.]; now = Some(run(0, &p, &[now.as_ref().unwrap_or(light)])); }
        if on(&[NOISE, NOISE_COLOR]) { for i in 0..if f[NOISE_COLOR] > 0. { 4 } else { 3 } { let step = (1 << i) as f32 / 2600.; p = zero; p[0] = [if i < 3 { f[NOISE] } else { 0. }, f[NOISE_COLOR], step / side[0], step / side[1]]; now = Some(run(1, &p, &[now.as_ref().unwrap_or(light)])); } }
        if r.light != Light::default() {
            let l = r.light; p = zero; p[0] = [l.contrast, l.high, l.low, l.white]; p[1] = [l.black, l.vivid, l.sat, r.ev.exp2()];
            let g = [0.8 * l.warm + 0.25 * l.tint, -0.5 * l.tint, -0.8 * l.warm + 0.25 * l.tint].map(f32::exp2); let y = 0.2126 * g[0] + 0.7152 * g[1] + 0.0722 * g[2]; p[2] = [g[0] / y, g[1] / y, g[2] / y, 0.];
            let t = self.target(w, h, WORK); self.draw(&self.pipes.adjust, &t, &p, &[now.as_ref().unwrap_or(light)], None, true); now = Some(t);
        }
        if on(&[HAZE]) { let cur = now.as_ref().unwrap_or(light); let b = self.blur(cur, long * 0.012); let d = photo.depth.get().map(|d| self.depth_of(photo, d, None)); p = zero; p[0] = [f[HAZE], d.is_some() as u8 as f32, 0., 0.]; now = Some(run(3, &p, &[cur, d.as_deref().unwrap_or(&self.blank), &b])); }
        if f.layered() && let Some(d) = photo.depth.get() {
            let cur = now.as_ref().unwrap_or(light); let map = self.depth_of(photo, d, Some(Self::relief_key(r))); let (form, ranks) = photo.form.get_or_init(|| (self.form(d), d.ranks())); let wide = self.blur(cur, long * 0.05); let v = |i: usize| f[LAYERS + i];
            p = zero; p[0] = [v(0) * 2., v(2) * 2., v(4) * 2., v(6) * 2.]; p[1] = [v(1), v(3), v(5), v(7)]; p[2] = [f[EDGES], f[EDGES + 1].min(f[EDGES]), f[PEEK], (f[LAMP] != 0.) as u8 as f32]; p[3] = [f[LAMP_X], f[LAMP_X + 1], f[LAMP_DEEP], 0.06 + 0.8 * f[LAMP_DEEP + 1].powf(1.5)]; p[4] = [f[LAMP], f[LAMP + 1], f[LAMP + 4], f[LAMP + 5]]; p[5] = [f[LAMP + 6], side[0], side[1], 0.]; p[11] = [f[SKY] * 2.6, f[SKY + 1], 0., 0.];
            for (i, q) in ranks.as_chunks::<4>().0.iter().enumerate() { p[6 + i] = *q; } let t = self.target(w, h, WORK); self.draw(&self.pipes.layers, &t, &p, &[cur, &map, form, &wide], None, true); now = Some(t);
        }
        if on(&[TEXTURE, CLARITY, SHARP]) { let cur = now.as_ref().unwrap_or(light); let (a, b, c) = (self.blur(cur, (f[RADIUS] * long / 2600.).max(0.4)), self.blur(cur, long * 0.0016), self.blur(cur, long * 0.016)); p = zero; p[0] = [f[TEXTURE], f[CLARITY], f[SHARP], f[FINE]]; p[1][0] = f[MASK]; now = Some(run(2, &p, &[cur, &a, &b, &c])); }
        let (own, tint) = (f.touched(HUES, TONING), on(&[TONING + 1, TONING + 3, TONING + 5]));
        if own || tint { p = zero; for i in 0..8 { p[i] = [f[HUES + i * 3], f[HUES + i * 3 + 1], f[HUES + i * 3 + 2], 0.]; } for i in 0..3 { p[8 + i] = [f[TONING + i * 2], f[TONING + i * 2 + 1], 0., f[BALANCE]]; } p[11] = [own as u8 as f32, tint as u8 as f32, 0., 0.]; now = Some(run(4, &p, &[now.as_ref().unwrap_or(light)])); }
        if r.lab.look > 0 || r.lab.mood != 0. { now = Some(self.look(photo, now.as_ref().unwrap_or(light), r)); }
        if on(&[HALO, SHINE, DIFFUSE, GLOW]) { let cur = now.as_ref().unwrap_or(light); let hi = self.target((w / 2).max(8), (h / 2).max(8), WORK); p = zero; p[0] = [0.62, 1.8, 0., 0.]; self.draw(&self.pipes.high, &hi, &p, &[cur], None, true); let (a, b, c) = (self.blur(&hi, long * 0.005 / 2.), self.blur(&hi, long * 0.026 / 2.), self.blur(cur, long * 0.010)); p[0] = [f[HALO], f[SHINE], f[DIFFUSE], f[GLOW]]; now = Some(run(7, &p, &[cur, &a, &b, &c])); }
        if on(&[TILT]) { let cur = now.as_ref().unwrap_or(light); let (a, b) = (self.blur(cur, long * 0.0035), self.blur(cur, long * 0.013)); p = zero; p[0] = [f[TILT], f[TILT + 1], f[TILT + 2], f[TILT + 3].to_radians()]; p[1] = [side[0], side[1], 0., 0.]; now = Some(run(5, &p, &[cur, &a, &b])); }
        if on(&[SMEAR]) { let (s, c) = f[SMEAR_ANGLE].to_radians().sin_cos(); let n = f[SMEAR] * f[SMEAR] * 0.05; p = zero; p[0] = [c * n / side[0], s * n / side[1], 0., 0.]; now = Some(run(6, &p, &[now.as_ref().unwrap_or(light)])); }
        if on(&[VIG, DUST, SCRATCH, LEAK]) { let film = Self::frame(photo); let win = r.framed(film).window(film); p = zero; p[0] = [f[VIG], f[VIG + 1], f[VIG + 2], f[VIG + 3]]; let b = win.back(); p[1] = [b[0], b[2], b[1], b[3]]; p[2] = [win.c[0], win.c[1], win.s[0], win.s[1]]; p[3] = [film[0], film[1], f[DUST], f[SCRATCH]]; p[4] = [f[LEAK], f[LEAK_FORM], f[LEAK_ANGLE].to_radians(), f[LEAK_BLEND]]; p[5] = [f[SEED], win.p[0], win.p[1], 0.]; now = Some(run(8, &p, &[now.as_ref().unwrap_or(light)])); }
        now
    }

    /// Светофильтры перед объективом: цвет, дымка и градиент разом
    fn filter(&self, light: &Tex, l: &Lab, side: [f32; 2]) -> Tex {
        let (w, h) = (light.w, light.h); let long = w.max(h) as f32; let of = |g: usize| (l.filter[g] > 0).then(|| (&lab::FILTERS[l.filter[g] as usize % lab::FILTERS.len()], l.power[g])); let hi = self.target((w / 2).max(8), (h / 2).max(8), WORK); let mut p: Data = [[0.; 4]; 20];
        p[0] = [0.62, 1.8, 0., 0.]; self.draw(&self.pipes.high, &hi, &p, &[light], None, true); let (near, far) = (self.blur(&hi, long * 0.004 / 2.), self.blur(light, long * 0.022));
        p = [[0.; 4]; 20]; p[0] = [1., 1., 1., 0.]; if let Some((f, s)) = of(0) { p[0] = [f.k[0], f.k[1], f.k[2], s]; } if let Some((f, s)) = of(1) { p[1] = [f.k[0] * s, f.k[1] * s, f.k[2], 1.]; } if let Some((f, s)) = of(2) { p[2] = [f.k[0], f.k[1], f.k[2], s]; p[3] = [l.line, f.k[3], l.lean.to_radians(), 0.]; } p[4] = [side[0], side[1], 0., 0.];
        let t = self.target(w, h, WORK); self.draw(&self.pipes.scene[9], &t, &p, &[light, &near, &far], None, true); t
    }

    /// Посмотреть на снимок через старое стекло. Фон не размывается: стекло красит весь кадр
    pub fn expose(&self, photo: &Photo, r: &Recipe) -> Scene {
        let Some(l) = r.lens.map(|i| &LENSES[i]) else { return Scene { tex: None } }; let open = if l.iris.f > 0. { r.open } else { 0.8 }; let (w, h) = (photo.w, photo.h); let long = w.max(h) as f32; let cur = &*photo.linear; let hi = self.target((w / 2).max(8), (h / 2).max(8), WORK); let mut p: Data = [[0.; 4]; 20]; p[0] = [0.45, 2., 0., 0.]; self.draw(&self.pipes.high, &hi, &p, &[cur], None, true);
        let (b, g1, g2) = (self.blur(cur, long * 0.0028), self.blur(&hi, long * 0.006 / 2.), self.blur(&hi, long * 0.028 / 2.)); let melted = self.target(w, h, WORK); self.draw(&self.pipes.copy, &melted, &p, &[&self.blur(cur, long * 0.0075)], None, true);
        p[0] = [l.ca, l.glow, l.vig, l.veil]; p[1] = [l.tint[0], l.tint[1], l.tint[2], l.con]; p[2] = [l.sat, l.mic, l.soft, open]; p[3] = [l.bend, l.even, 0., 0.]; let t = self.target(w, h, WORK); self.draw(&self.pipes.glass, &t, &p, &[cur, &b, &g1, &g2], Some(&melted), true);
        // огни проходят через диафрагму: лучи от краёв лепестков и отблески её формы между линзами
        let lit = if l.iris.sharp() { photo.lit(&r.lab) } else { vec![] }; if lit.is_empty() { return Scene { tex: Some(t) }; }
        p = [[0.; 4]; 20]; p[0] = [l.iris.blades as f32, open, l.iris.ghost, l.iris.streak]; p[1] = [w as f32 / long, h as f32 / long, 0., lit.len() as f32]; for (i, k) in lit.iter().enumerate() { let c = k.tint.map(|v| (v * 255.).round()); p[2 + i] = [k.at[0], k.at[1], k.power, c[0] * 65536. + c[1] * 256. + c[2]]; }
        let out = self.target(w, h, WORK); self.draw(&self.pipes.scene[10], &out, &p, &[&t], None, true); Scene { tex: Some(out) }
    }

    /// Проявить и напечатать, пока без зерна
    pub fn develop(&self, photo: &Photo, scene: &Scene, r: &Recipe) -> Print {
        let r = &r.heard(); let light = scene.tex.as_ref().unwrap_or(&photo.linear); let set = self.dress(photo, light, r); let light = set.as_ref().unwrap_or(light);
        let three; let light = if r.paper == paper::THREE {
            let (a, mut p) = (0.0016 + 0.010 * r.age, [[0.; 4]; 20]); p[0] = [a, -a * 0.45, -a * 0.7, a * 0.8]; p[1] = [1. + a * 0.4, 1. - a * 0.5, 0., 0.]; three = self.target(photo.w, photo.h, WORK); self.draw(&self.pipes.three, &three, &p, &[light], None, true); &three
        } else { light };
        let f = &r.film(); let long = photo.w.max(photo.h) as f32; let um = FRAME_UM / long;
        let soft; let cur = if f.mtf / um > 0.38 { soft = self.blur(light, f.mtf / um); &soft } else { light };
        let hi = self.target((photo.w / 2).max(8), (photo.h / 2).max(8), WORK); let mut p: Data = [[0.; 4]; 20]; p[0] = [0.86, 5., 0., 0.];
        self.draw(&self.pipes.high, &hi, &p, &[cur], None, true);
        let (h1, h2, ed) = (self.blur(&hi, long * 0.0055 / 2.), self.blur(&hi, long * 0.016 / 2.), self.blur(cur, (long * 0.0016).max(0.8)));
        let tone = self.target(photo.w, photo.h, WORK); self.draw(&self.pipes.film, &tone, &{ let mut p = f.params(r.ev + r.lab.ev, r.cmy); p[17] = [r.lab.trick as f32, r.lab.dose, photo.w as f32 / long, photo.h as f32 / long]; p }, &[cur, &h1, &h2, &ed], None, true);
        let (flaw, green) = r.lab.flaws(&FILMS[r.film]); let tone = if green > 0. || flaw.iter().any(|v| *v > 0.) {
            let film = Self::frame(photo); let cut = r.framed(film); let win = cut.window(film); let lies = win.s[0] >= win.s[1]; let side = r.card().is_some_and(|n| { let k = &lab::CARDS[n as usize].k; let a = k[0] / k[1]; (a - 1.).abs() > 0.08 && lies != (a > 1.) });
            p = [[0.; 4]; 20]; p[0] = win.back(); p[1] = [win.c[0], win.c[1], win.s[0], win.s[1]]; p[2] = [film[0], film[1], 1. + r.lab.seed * 7.31 % 97., lab::peeled(FILMS[r.film].id) as u8 as f32]; p[3] = [win.p[0], win.p[1], green, side as u8 as f32]; for (i, q) in flaw.as_chunks::<4>().0.iter().enumerate() { p[4 + i] = *q; }
            let t = self.target(photo.w, photo.h, WORK); let who = photo.depth.get().filter(|_| flaw[9] > 0.).map(|d| self.depth_of(photo, d, None)); self.draw(&self.pipes.card, &t, &p, &[&tone, who.as_deref().unwrap_or(&self.blank)], None, true); t
        } else { tone };
        Print { tone, id: NEXT.fetch_add(1, Ordering::Relaxed) }
    }

    pub fn screen(&self, w: u32, h: u32) -> Screen { Screen { acc: [self.target(w, h, ACC), self.target(w, h, ACC)], out: self.target(w, h, OUT), cur: 0, count: 0, key: None, mat: None, framed: false, matted: None, dress: None, w, h, bench: [0.082, 0.082, 0.082, 1.], warn: false, loupe: false, near: Default::default() } }

    fn frame(photo: &Photo) -> [f32; 2] { let k = FRAME_UM / photo.w.max(photo.h) as f32; [photo.w as f32 * k, photo.h as f32 * k] }
    /// Проб поровну на каждый слой
    fn need(um: f32, r: f32, floors: u32) -> u32 { ((5. * (um / r).powi(2)).clamp(24., MOST as f32) as u32).max(floors * 8).next_multiple_of(floors) }

    /// Одна порция работы. `before`: какая доля экрана слева показывает исходный снимок. Возвращает долю готовности: 1.0 значит, что снимок проявился
    pub fn show(&self, s: &mut Screen, photo: &Photo, print: &Print, r: &Recipe, look: Look, before: f32, portion: u32) -> f32 {
        let f = &r.film(); let rad = r.radius(); let floors = f.floors(); let near = s.near.region.take(); let need = if r.grain && before < 1. && !FILMS[r.film].is_bare() { Self::need(look.um, if f.is_mesh() { rad * 0.3 } else { rad / film::DEEPER }, floors) } else { 0 };
        let b = r.board(photo.w, photo.h); let win = b.win; let u = b.photo([look.x, look.y]); let mid = [look.x * b.s[0], look.y * b.s[1]]; let (sheet, look) = (look, Look { x: u[0], y: u[1], ..look });
        // рамку перерисовываем, только если сдвинулись или поменяли её
        let framed = !b.bare(); let want = (b.mat, sheet, [win.s[0], win.s[1], b.at[0], b.at[1]]); let same = !framed || s.matted == Some(want);
        if !same { let t = self.target(s.w, s.h, F::Rgba8Unorm); self.queue.write_texture(t.raw.as_image_copy(), &mat::paint(&b, mid, look.um, s.w, s.h), wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(s.w * 4), rows_per_image: None }, wgpu::Extent3d { width: s.w, height: s.h, depth_or_array_layers: 1 }); s.mat = Some(t); s.matted = Some(want); }
        // фактура ложится поверх готовых зёрен, заново их набирать незачем
        let dress = Some([r.tex, r.age, r.edge, r.tilt, r.lab.shade as f32, r.lab.weave as f32, s.warn as u8 as f32]); let worn = s.dress == dress && same && framed == s.framed; s.framed = framed; s.dress = dress; let key = Some((near.as_ref().map_or(print.id, |n| n.id), look, Recipe { tex: 0., age: 0., edge: 0., tilt: 0., mat: Mat::default(), lab: Lab { shade: 0, weave: 0, ..r.lab }, ..*r }, before.to_bits(), s.bench.map(f32::to_bits))); let fresh = s.key != key; if fresh { s.key = key; s.count = 0; }
        if !fresh && worn && s.count >= need { s.near.region = near; return 1.; }
        let fr = Self::frame(photo); let cs = 4. * rad; let here = win.at([look.x, look.y]); let [cx, cy] = here.c; let (ix, iy) = ((cx / cs).floor(), (cy / cs).floor());
        let mut p: Data = [[0.; 4]; 20]; p[0] = [s.w as f32, s.h as f32, look.um, rad]; p[1] = [fr[0], fr[1], cx, cy];
        p[2] = [cx - ix * cs, cy - iy * cs, cs, f.crystal.code()];
        p[4] = [if f.mono { 0. } else { 1. }, need as f32, before, if f.is_mesh() { r.mesh } else { 1. }]; p[5] = s.bench; p[6] = [if r.paper == paper::THREE { 0. } else { r.paper as f32 }, r.tex, r.age, r.edge]; p[7] = [r.tilt, s.warn as u8 as f32, here.p[0], here.p[1]]; p[8] = here.m; p[9] = [win.s[0], win.s[1], look.x * win.s[0], look.y * win.s[1]]; p[10] = [b.s[0], b.s[1], b.at[0], b.at[1]]; p[11][0] = framed as u8 as f32; p[12] = near.as_ref().map_or([0., 0., 1., 1.], |n| n.map); p[13][0] = floors as f32; p[13][1] = s.loupe as u8 as f32; let paper = &PAPERS[r.paper]; if paper.sheet() { p[14] = lab::SHADES[r.lab.shade as usize % lab::SHADES.len()].k; p[14][3] = (r.lab.shade > 0) as u8 as f32; p[15][0] = r.lab.weave as f32; } let tone = near.as_ref().map_or(&print.tone, |n| &n.tone); let before_ = near.as_ref().map_or(photo.was.as_deref().unwrap_or(&photo.srgb), |n| &n.raw);
        if s.count < need {
            let n = portion.clamp(1, need - s.count); p[3] = [ix, iy, n as f32, s.count as f32];
            self.draw(&self.pipes.grain, &s.acc[1 - s.cur], &p, &[tone], Some(&s.acc[s.cur]), true); s.cur = 1 - s.cur; s.count += n;
        }
        self.draw(&self.pipes.view, &s.out, &p, &[tone, before_, s.mat.as_ref().filter(|_| framed).unwrap_or(&self.blank)], Some(&s.acc[s.cur]), true);
        s.near.region = near; if need == 0 { 1. } else { (s.count as f32 / need as f32).min(1.) }
    }

    /// Готовый снимок в полном размере, плитками. `progress` получает долю готового и может остановить работу, вернув false
    pub fn render(&self, photo: &Photo, r: &Recipe, mut progress: impl FnMut(f32) -> bool) -> Option<image::RgbaImage> {
        const T: u32 = 512; let print = self.develop(photo, &self.expose(photo, r), r); let um = FRAME_UM / photo.w.max(photo.h) as f32; let win = r.board(photo.w, photo.h); let (w, h) = ((win.s[0] / um).round().max(1.) as u32, (win.s[1] / um).round().max(1.) as u32); let mut out = image::RgbaImage::new(w, h);
        let (nx, ny) = (w.div_ceil(T), h.div_ceil(T)); let mut s = self.screen(T, T);
        for ty in 0..ny { for tx in 0..nx {
            let (x0, y0) = (tx * T, ty * T); let look = Look { x: (x0 + T / 2) as f32 / w as f32, y: (y0 + T / 2) as f32 / h as f32, um };
            while self.show(&mut s, photo, &print, r, look, 0., 48) < 1. { let _ = self.device.poll(wgpu::PollType::wait_indefinitely()); }
            let tile = self.read(&s.out); let (tw, th) = (T.min(w - x0), T.min(h - y0));
            image::imageops::replace(&mut out, &*image::imageops::crop_imm(&tile, 0, 0, tw, th), x0 as i64, y0 as i64);
            if !progress((ty * nx + tx + 1) as f32 / (nx * ny) as f32) { return None; }
        } }
        Some(out)
    }

    /// Что сейчас на экране
    pub fn grab(&self, s: &Screen) -> image::RgbaImage { self.read(&s.out) }

    fn read(&self, t: &Tex) -> image::RgbaImage {
        let row = (t.w * 4).next_multiple_of(256); let buf = self.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * t.h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut e = self.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(t.raw.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, wgpu::Extent3d { width: t.w, height: t.h, depth_or_array_layers: 1 });
        self.queue.submit([e.finish()]); buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("чтение с видеокарты")); let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        let data = buf.slice(..).get_mapped_range().expect("память видеокарты"); let mut v = Vec::with_capacity((t.w * t.h * 4) as usize);
        for y in 0..t.h { let a = (y * row) as usize; v.extend_from_slice(&data[a..a + (t.w * 4) as usize]); }
        image::RgbaImage::from_raw(t.w, t.h, v).expect("размер")
    }
}

fn make(d: &wgpu::Device, w: u32, h: u32, format: F) -> Tex {
    let raw = d.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST, view_formats: &[] });
    Tex { view: raw.create_view(&Default::default()), raw, w, h }
}

/// Число в шестнадцати битах, как его ждёт видеокарта
fn half(v: f32) -> u16 { let b = v.to_bits(); let s = (b >> 16 & 0x8000) as u16; let e = (b >> 23 & 255) as i32 - 112; if e <= 0 { s } else if e > 30 { s | 0x7bff } else { s | (e as u16) << 10 | (b >> 13 & 0x3ff) as u16 } }

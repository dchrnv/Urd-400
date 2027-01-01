//! Подъём снимка: когда смотрят вблизи, видимое место берётся с файла в полном размере, а потом по кускам становится вчетверо крупнее.
//! Веса сети обучил Xintao Wang с соавторами (Real-ESRGAN); исполнение здесь своё, на видеокарте. Частоты возвращают то, что сеть сгладила.

use crate::*;
use std::{collections::HashMap, time::Instant};

const CORE: u32 = 128;
const SIDE: u32 = 160;
const RIM: u32 = 16;
const LAYERS: usize = 34;
/// Сколько готовых кусков помнить: каждый занимает мегабайт
const KEEP: usize = 192;

pub(crate) struct Raise { layout: wgpu::BindGroupLayout, conv: wgpu::ComputePipeline, lost: wgpu::ComputePipeline, bands: wgpu::ComputePipeline, lay: wgpu::ComputePipeline, steps: Vec<wgpu::Buffer>, weights: wgpu::Buffer, a: wgpu::Buffer, b: wgpu::Buffer, c: wgpu::Buffer, none: Tex }

pub(crate) type Tiles = HashMap<(u32, u32), Arc<Tex>>;
/// Файл в полном размере и всё, что из него уже поднято
pub(crate) struct Source { pub img: Arc<image::RgbaImage>, pub was: Option<Arc<image::RgbaImage>>, pub tiles: Mutex<Tiles> }

/// Видимое место: отпечаток и снимок до него, оба крупнее, чем в окне
pub(crate) struct Region { key: ([u32; 4], u32, u64), have: usize, pub tone: Tex, pub raw: Tex, /// начало и обратный размер в долях снимка
    pub map: [f32; 4], pub id: u64, at: Instant }
#[derive(Default)]
pub(crate) struct Near { pub region: Option<Region>, job: Option<((u32, u32), usize, Arc<Tex>)>, of: usize }

impl Raise {
    fn new(d: &wgpu::Device, q: &wgpu::Queue) -> Option<Self> {
        let l = d.limits(); if l.max_compute_workgroups_per_dimension < 64 || l.max_storage_buffers_per_shader_stage < 4 || l.max_storage_textures_per_shader_stage < 1 { return None; }
        let one = |i, ty| wgpu::BindGroupLayoutEntry { binding: i, visibility: wgpu::ShaderStages::COMPUTE, ty, count: None }; let store = |read_only| wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only }, has_dynamic_offset: false, min_binding_size: None };
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("raise"), entries: &[one(0, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }), one(1, store(true)), one(2, store(true)), one(3, store(false)), one(4, store(true)), one(5, wgpu::BindingType::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format: F::Rgba8Unorm, view_dimension: wgpu::TextureViewDimension::D2 })] });
        let pl = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("raise"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 }); let m = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("raise"), source: wgpu::ShaderSource::Wgsl(include_str!("shaders/raise.wgsl").into()) });
        let pipe = |e| d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(e), layout: Some(&pl), module: &m, entry_point: Some(e), compilation_options: Default::default(), cache: None });
        let raw = include_bytes!("../data/raise.bin"); let w: Vec<f32> = raw.as_chunks::<2>().0.iter().map(|b| unhalf(u16::from_le_bytes(*b))).collect();
        let buf = |size: u64, usage| d.create_buffer(&wgpu::BufferDescriptor { label: Some("raise"), size, usage, mapped_at_creation: false }); let put = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST; let weights = buf(w.len() as u64 * 4, put); q.write_buffer(&weights, 0, bytemuck::cast_slice(&w));
        let mut at = 0u32; let mut steps: Vec<wgpu::Buffer> = vec![]; for i in 0..LAYERS { let (ins, outs) = (if i == 0 { 1 } else { 16 }, if i == LAYERS - 1 { 12 } else { 16 }); let b = buf(16, wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST); q.write_buffer(&b, 0, bytemuck::cast_slice(&[SIDE, ins, outs, at])); steps.push(b); at += outs * (9 * ins * 4 + 2); }
        assert_eq!(at as usize * 4, w.len()); let big = (SIDE * SIDE * 16 * 16) as u64;
        Some(Self { conv: pipe("conv"), lost: pipe("lost"), bands: pipe("bands"), lay: pipe("lay"), a: buf(big, put), b: buf(big, put), c: buf(big / 16, put), layout, steps, weights, none: make_store(d, 1) })
    }
    fn group(&self, d: &wgpu::Device, step: usize, a: &wgpu::Buffer, b: &wgpu::Buffer, c: &wgpu::Buffer, t: &Tex) -> wgpu::BindGroup {
        d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: self.steps[step].as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: self.weights.as_entire_binding() }, wgpu::BindGroupEntry { binding: 2, resource: a.as_entire_binding() }, wgpu::BindGroupEntry { binding: 3, resource: b.as_entire_binding() }, wgpu::BindGroupEntry { binding: 4, resource: c.as_entire_binding() }, wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(&t.view) }] })
    }
    /// Слои с `from` по `to`; последний шаг складывает ответ с частотами снимка
    fn run(&self, d: &wgpu::Device, q: &wgpu::Queue, from: usize, to: usize, out: &Tex) {
        let mut e = d.create_command_encoder(&Default::default()); let n = SIDE / 8;
        for i in from..to.min(LAYERS) { let (a, b) = if i % 2 == 0 { (&self.a, &self.b) } else { (&self.b, &self.a) }; let g = self.group(d, i, if i == 0 { &self.c } else { a }, b, &self.weights, &self.none); let mut p = e.begin_compute_pass(&Default::default()); p.set_pipeline(&self.conv); p.set_bind_group(0, &g, &[]); p.dispatch_workgroups(n, n, 1); }
        if to > LAYERS { // ответ сети лежит в `a`; `b` свободен: в нём потерянное, потом частоты
            let t = d.create_buffer(&wgpu::BufferDescriptor { label: None, size: (SIDE * SIDE * 16) as u64, usage: wgpu::BufferUsages::STORAGE, mapped_at_creation: false }); let last = LAYERS - 1;
            for (pipe, g, m) in [(&self.lost, self.group(d, last, &self.a, &t, &self.c, &self.none), n), (&self.bands, self.group(d, last, &t, &self.b, &self.c, &self.none), n), (&self.lay, self.group(d, last, &self.a, &self.b, &self.c, out), CORE / 2)] { let mut p = e.begin_compute_pass(&Default::default()); p.set_pipeline(pipe); p.set_bind_group(0, &g, &[]); p.dispatch_workgroups(m, m, 1); }
        }
        q.submit([e.finish()]);
    }
    /// Положить кусок файла на вход, повторив края там, где снимок кончился
    fn feed(&self, q: &wgpu::Queue, img: &image::RgbaImage, t: (u32, u32)) {
        let (w, h) = (img.width() as i32, img.height() as i32); let mut v = Vec::with_capacity((SIDE * SIDE) as usize); let (x0, y0) = ((t.0 * CORE) as i32 - RIM as i32, (t.1 * CORE) as i32 - RIM as i32); let fold = |a: i32, n: i32| (if a < 0 { -a - 1 } else if a >= n { 2 * n - 1 - a } else { a }).clamp(0, n - 1);
        for y in 0..SIDE as i32 { for x in 0..SIDE as i32 { let p = img.get_pixel(fold(x0 + x, w) as u32, fold(y0 + y, h) as u32).0; v.push([p[0] as f32 / 255., p[1] as f32 / 255., p[2] as f32 / 255., 0f32]); } } q.write_buffer(&self.c, 0, bytemuck::cast_slice(&v));
    }
}

fn make_store(d: &wgpu::Device, side: u32) -> Tex {
    let raw = d.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: F::Rgba8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC, view_formats: &[] }); Tex { view: raw.create_view(&Default::default()), raw, w: side, h: side }
}
fn unhalf(v: u16) -> f32 { let (s, e, m) = (if v >> 15 == 1 { -1. } else { 1. }, (v >> 10 & 31) as i32, (v & 1023) as f32); if e == 0 { s * m * 2f32.powi(-24) } else { s * (1. + m / 1024.) * 2f32.powi(e - 15) } }

impl Engine {
    /// Весь снимок крупнее: сеть поднимает вчетверо, потом он уменьшается до `times`. None, если видеокарта не умеет
    pub fn lift(&self, img: &image::RgbaImage, times: f32, mut progress: impl FnMut(f32)) -> Option<image::RgbaImage> {
        let net = self.raise.get_or_init(|| Raise::new(&self.device, &self.queue)).as_ref()?; let (w, h) = img.dimensions(); let (nx, ny) = (w.div_ceil(CORE), h.div_ceil(CORE)); let times = times.clamp(1., 4.); let (ow, oh) = ((w as f32 * times).round() as u32, (h as f32 * times).round() as u32); let mut big = image::RgbaImage::new(w * 4, h * 4);
        for y in 0..ny { for x in 0..nx { let t = make_store(&self.device, CORE * 4); net.feed(&self.queue, img, (x, y)); net.run(&self.device, &self.queue, 0, LAYERS + 1, &t); image::imageops::replace(&mut big, &self.read(&t), (x * CORE * 4) as i64, (y * CORE * 4) as i64); progress((y * nx + x + 1) as f32 / (nx * ny) as f32); } }
        Some(if times < 3.99 { image::imageops::resize(&big, ow, oh, image::imageops::FilterType::Lanczos3) } else { big })
    }
    /// Приготовить место, на которое смотрят. `layers`: сколько слоёв сети посчитать за раз. Возвращает долю готовности; вызывается перед `show`
    pub fn approach(&self, s: &mut Screen, photo: &Photo, print: &Print, r: &Recipe, look: Look, layers: usize) -> f32 {
        let Some(src) = &photo.source else { s.near = Near::default(); return 1. }; let (fw, fh) = src.img.dimensions(); let (um, own) = (FRAME_UM / photo.w.max(photo.h) as f32, FRAME_UM / fw.max(fh) as f32);
        if look.um > um * 0.95 { s.near.region = None; return 1. }
        let of = Arc::as_ptr(src) as usize; if s.near.of != of { s.near = Near { of, ..Near::default() }; }
        // какие куски видны
        let b = r.board(photo.w, photo.h); let win = b.win.at(b.photo([look.x, look.y])); let film = Self::frame(photo); let (mut lo, mut hi) = ([1f32; 2], [0f32; 2]);
        for (i, j) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] { let d = [i * s.w as f32 * look.um, j * s.h as f32 * look.um]; let q = (1. + win.p[0] * d[0] + win.p[1] * d[1]).max(0.02); let at = [(win.c[0] + (win.m[0] * d[0] + win.m[1] * d[1]) / q) / film[0], (win.c[1] + (win.m[2] * d[0] + win.m[3] * d[1]) / q) / film[1]]; for k in 0..2 { lo[k] = lo[k].min(at[k]); hi[k] = hi[k].max(at[k]); } }
        let full = [fw as f32, fh as f32]; let last = [(fw - 1) / CORE, (fh - 1) / CORE]; let cell = |v: f32, k: usize| ((v.clamp(0., 1.) * full[k] / CORE as f32) as u32).min(last[k]); let (a, z) = ([cell(lo[0], 0), cell(lo[1], 1)], [cell(hi[0], 0), cell(hi[1], 1)]); if lo[0] >= 1. || lo[1] >= 1. || hi[0] <= 0. || hi[1] <= 0. { s.near.region = None; return 1. }
        // сеть включается, когда точки файла уже видны
        let f = r.film(); let hidden = f.is_mesh() && r.grain && r.radius() > own;   // под крупной ячейкой мелочь снимка всё равно не видна
        let net = if look.um < own * 0.72 && !hidden { self.raise.get_or_init(|| Raise::new(&self.device, &self.queue)).as_ref() } else { None }; let mut tiles = src.tiles.lock().unwrap_or_else(|e| e.into_inner()); let mut done = 1.;
        let mut left = layers.max(1); let area = (z[0] - a[0] + 1) * (z[1] - a[1] + 1); let ready = |t: &Tiles| (a[1]..=z[1]).flat_map(|y| (a[0]..=z[0]).map(move |x| (x, y))).filter(|p| t.contains_key(p)).count();
        if let Some(net) = net {
            let mid = [(lo[0] + hi[0]) / 2. * full[0] / CORE as f32 - 0.5, (lo[1] + hi[1]) / 2. * full[1] / CORE as f32 - 0.5]; let far = |p: &(u32, u32)| (p.0 as f32 - mid[0]).powi(2) + (p.1 as f32 - mid[1]).powi(2);
            // буферы сети одни на всех: начатый кусок доводится до конца только здесь
            while left > 0 {
                if s.near.job.as_ref().is_none_or(|j| tiles.contains_key(&j.0)) { s.near.job = (a[1]..=z[1]).flat_map(|y| (a[0]..=z[0]).map(move |x| (x, y))).filter(|p| !tiles.contains_key(p)).min_by(|p, q| far(p).total_cmp(&far(q))).map(|p| (p, 0, Arc::new(make_store(&self.device, CORE * 4)))); }
                let Some((at, step, tex)) = &mut s.near.job else { break }; if *step == 0 { net.feed(&self.queue, &src.img, *at); } let to = (*step + left).min(LAYERS + 1); net.run(&self.device, &self.queue, *step, to, tex); left -= to - *step; *step = to;
                if to > LAYERS { let (at, _, tex) = s.near.job.take().expect("кусок в работе"); tiles.insert(at, tex); }
            }
            if tiles.len() > KEEP.max(area as usize * 2) { tiles.retain(|p, _| (a[0]..=z[0]).contains(&p.0) && (a[1]..=z[1]).contains(&p.1)); } done = ready(&tiles) as f32 / area as f32;
        }
        // место собирается заново, когда сдвинулись, изменился отпечаток или подоспели куски
        let have = if net.is_some() { ready(&tiles) } else { 0 }; let q = ((own / look.um).ceil() as u32).clamp(1, 4); let (x, y) = (a[0] * CORE, a[1] * CORE); let (w, h) = (((z[0] + 1) * CORE).min(fw) - x, ((z[1] + 1) * CORE).min(fh) - y); let most = self.device.limits().max_texture_dimension_2d; let q = (1..=q).rev().find(|q| w.max(h) * q <= most).unwrap_or(1); let key = ([x, y, w, h], q, print.id);
        if let Some(g) = &s.near.region && g.key == key && (g.have == have || done < 1. && g.at.elapsed().as_millis() < 700) { return done; }
        let mut p: Data = [[0.; 4]; 20]; p[0] = [x as f32 / full[0], y as f32 / full[1], w as f32 / full[0], h as f32 / full[1]]; p[1][0] = r.film().mono as u8 as f32;
        let bring = |img: &image::RgbaImage| { let t = self.target(w, h, F::Rgba8Unorm); let row = fw as usize * 4; let from = y as usize * row + x as usize * 4; let to = from + (h as usize - 1) * row + w as usize * 4; self.queue.write_texture(t.raw.as_image_copy(), &img.as_raw()[from..to], wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row as u32), rows_per_image: None }, wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }); t };
        let file = bring(&src.img); let up = if have > 0 { let t = self.target(w * q, h * q, WORK); self.draw(&self.pipes.plain, &t, &p, &[&file], None, true);
            for ty in a[1]..=z[1] { for tx in a[0]..=z[0] { if let Some(c) = tiles.get(&(tx, ty)) { p[2] = [(tx * CORE - x) as f32 / w as f32, (ty * CORE - y) as f32 / h as f32, CORE as f32 / w as f32, CORE as f32 / h as f32]; self.draw(&self.pipes.stamp, &t, &p, &[c], None, false); } } } Some(t) } else { None };
        let raised = up.as_ref().unwrap_or(&file); let answer = self.target(w, h, WORK); self.draw(&self.pipes.reply, &answer, &p, &[&print.tone, &photo.srgb], None, true);
        let tone = self.target(w * q, h * q, WORK); self.draw(&self.pipes.blend, &tone, &p, &[&print.tone, &photo.srgb, &answer, raised], None, true); let raw = match &src.was { Some(i) if i.dimensions() == (fw, fh) => bring(i), _ => file };
        s.near.region = Some(Region { key, have, tone, raw, map: [p[0][0], p[0][1], 1. / p[0][2], 1. / p[0][3]], id: NEXT.fetch_add(1, Ordering::Relaxed), at: Instant::now() }); done
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn weights_are_whole() {
        let need: usize = (0..super::LAYERS).map(|i| { let (a, b) = (if i == 0 { 1 } else { 16 }, if i == super::LAYERS - 1 { 12 } else { 16 }); b * (9 * a * 4 + 2) * 4 }).sum(); let raw = include_bytes!("../data/raise.bin"); assert_eq!(raw.len(), need * 2);
        for v in [0f32, 1., -0.5, 69.1875] { assert_eq!(super::unhalf(crate::half(v)), v); }
    }
}

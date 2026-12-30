use image::{DynamicImage, ImageDecoder, ImageReader, RgbaImage};
use std::path::{Path, PathBuf};

pub const KINDS: [&str; 6] = ["jpg", "jpeg", "png", "webp", "tif", "tiff"];
/// Размер маленькой картинки для плитки
pub const SMALL: (u32, u32) = (216, 160);
/// Какая доля лишнего срезается сверху: лица обычно в верхней части
pub const TOP: f32 = 0.32;

/// Снимок с диска, уже повёрнутый так, как его держала камера
pub fn open(path: &Path) -> Result<RgbaImage, String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let bad = |e: image::ImageError| match e { image::ImageError::Unsupported(_) => format!("«{name}»: такой вид файла Urd пока не открывает"), image::ImageError::Limits(_) => format!("«{name}» слишком велик"), _ => format!("«{name}» не открывается: файл повреждён или это не снимок") };
    let reader = ImageReader::open(path).and_then(|r| r.with_guessed_format()).map_err(|e| match e.kind() { std::io::ErrorKind::NotFound => format!("«{name}» не найден"), std::io::ErrorKind::PermissionDenied => format!("«{name}»: нет прав на чтение"), _ => format!("«{name}» не читается: {e}") })?;
    let mut dec = reader.into_decoder().map_err(bad)?;
    let turn = dec.orientation().map_err(bad)?;
    let mut img = DynamicImage::from_decoder(dec).map_err(bad)?;
    img.apply_orientation(turn);
    Ok(img.into_rgba8())
}

pub fn save(img: &RgbaImage, path: &Path) -> Result<(), String> {
    let e = |e: String| format!("«{}» не сохраняется: {e}", path.display());
    let rgb = DynamicImage::ImageRgba8(img.clone()).into_rgb8();
    let jpg = path.extension().is_some_and(|x| x.eq_ignore_ascii_case("jpg") || x.eq_ignore_ascii_case("jpeg"));
    if jpg {
        let f = std::fs::File::create(path).map_err(|x| e(x.to_string()))?;
        image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(f), 95).encode_image(&rgb).map_err(|x| e(x.to_string()))
    } else { rgb.save(path).map_err(|x| e(x.to_string())) }
}

/// Снимок для плитки: заполняет её целиком, лишнее обрезано
pub fn small(img: &RgbaImage) -> RgbaImage {
    let ((w, h), (a, b)) = (img.dimensions(), SMALL); let k = (a as f32 / w as f32).max(b as f32 / h as f32); let (nw, nh) = (((w as f32 * k).ceil() as u32).max(a), ((h as f32 * k).ceil() as u32).max(b));
    let t = image::imageops::thumbnail(img, nw, nh); image::imageops::crop_imm(&t, (nw - a) / 2, ((nh - b) as f32 * TOP) as u32, a, b).to_image()
}

/// Снимок для карусели: целиком, но небольшой
pub fn big(img: &RgbaImage) -> RgbaImage { let (w, h) = img.dimensions(); let k = 1200. / w.max(h) as f32; if k >= 1. { return img.clone(); } image::imageops::thumbnail(img, ((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1)) }

/// Папка «примеры» рядом с программой или выше неё, в папке проекта
pub fn samples() -> Vec<PathBuf> {
    let exe = std::env::current_exe().and_then(std::fs::canonicalize).ok(); let near = exe.iter().flat_map(|e| e.ancestors().skip(1).take(4)).map(PathBuf::from).chain(std::env::current_dir().ok());
    near.map(|d| folder(&d.join("примеры"))).find(|v| !v.is_empty()).unwrap_or_default()
}

/// Снимки из той же папки, по имени
pub fn beside(path: &Path) -> Vec<PathBuf> { let mut v = path.parent().map(folder).unwrap_or_default(); if !v.iter().any(|p| p == path) { v.insert(0, path.to_path_buf()); } v }

fn folder(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).ok().into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.extension().and_then(|x| x.to_str()).is_some_and(|x| KINDS.contains(&x.to_lowercase().as_str())) && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'))).collect();
    v.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase())); v
}

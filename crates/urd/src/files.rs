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

/// `quality`: только для JPEG
pub fn save(img: &RgbaImage, path: &Path, quality: u8) -> Result<(), String> {
    let e = |e: String| format!("«{}» не сохраняется: {e}", path.display());
    let rgb = DynamicImage::ImageRgba8(img.clone()).into_rgb8();
    let jpg = path.extension().is_some_and(|x| x.eq_ignore_ascii_case("jpg") || x.eq_ignore_ascii_case("jpeg"));
    if jpg {
        let f = std::fs::File::create(path).map_err(|x| e(x.to_string()))?;
        image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(f), quality).encode_image(&rgb).map_err(|x| e(x.to_string()))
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
    near.map(|d| folder(&d.join("примеры"), 0)).find(|v| !v.is_empty()).unwrap_or_default()
}

/// Снимки из той же папки, по имени
pub fn beside(path: &Path) -> Vec<PathBuf> { let mut v = path.parent().map(|d| folder(d, 0)).unwrap_or_default(); if !v.iter().any(|p| p == path) { v.insert(0, path.to_path_buf()); } v }

/// Снимки папки по имени; `deep`: на сколько уровней заглядывать во вложенные
pub fn folder(dir: &Path, deep: usize) -> Vec<PathBuf> {
    let (mut v, mut inner) = (vec![], vec![]); for e in std::fs::read_dir(dir).ok().into_iter().flatten().flatten() {
        if e.file_name().to_string_lossy().starts_with('.') { continue; } let p = e.path();
        if e.file_type().is_ok_and(|t| t.is_dir()) { inner.push(p); } else if p.extension().and_then(|x| x.to_str()).is_some_and(|x| KINDS.contains(&x.to_lowercase().as_str())) { v.push(p); }
    }
    v.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase())); if deep > 0 { inner.sort(); for d in inner { v.extend(folder(&d, deep - 1)); } } v
}

/// Когда файл изменён, секунды
pub fn changed(path: &Path) -> i64 { std::fs::metadata(path).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64) }

/// Когда снято, по записи камеры
pub fn taken(path: &Path) -> Option<i64> { use std::io::Read; let mut b = vec![]; std::fs::File::open(path).ok()?.take(1 << 17).read_to_end(&mut b).ok()?; let i = b.windows(6).position(|w| w == b"Exif\0\0")?; date(&b[i + 6..]) }

/// Когда снято, а если камера не записала, когда изменён файл
pub fn shot(path: &Path) -> i64 { taken(path).unwrap_or_else(|| changed(path)).max(1) }

/// Дата съёмки из записи EXIF: сначала главный список полей, из него ссылка на список камеры
fn date(b: &[u8]) -> Option<i64> {
    let little = match b.get(..2)? { b"II" => true, b"MM" => false, _ => return None };
    let n = |at: usize, len: usize| -> Option<usize> { let v = b.get(at..at.checked_add(len)?)?; Some(if little { v.iter().rev().fold(0, |a, x| a << 8 | *x as usize) } else { v.iter().fold(0, |a, x| a << 8 | *x as usize) }) };
    let find = |list: usize, tag: usize| (0..n(list, 2)?).map(|i| list + 2 + i * 12).find(|e| n(*e, 2) == Some(tag)).and_then(|e| n(e + 8, 4));
    let main = n(4, 4)?; let at = find(main, 0x8769).and_then(|c| find(c, 0x9003)).or_else(|| find(main, 0x0132))?;
    let s = std::str::from_utf8(b.get(at..at.checked_add(19)?)?).ok()?; let v: Vec<i64> = s.split([':', ' ']).map(|x| x.parse().ok()).collect::<Option<_>>()?; let [y, m, d, h, min, sec] = v[..] else { return None }; if y < 1900 || !(1..=12).contains(&m) { return None; }
    // дни от 1970 года по календарю
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) }; let days = 365 * y + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + d - 1 - 719_468; Some(((days * 24 + h) * 60 + min) * 60 + sec)
}

// ---- маленькие картинки, сохранённые на диске: второй раз папка показывается сразу
/// Длинная сторона картинки в сетке
const THUMB: u32 = 480;
fn drawer() -> Option<PathBuf> { std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| std::env::home_dir().map(|h| h.join(".cache"))).map(|d| d.join("urd-400").join("thumbs")) }
/// Маленькая картинка целого снимка
pub fn thumb(path: &Path) -> Option<RgbaImage> {
    use std::hash::{Hash, Hasher}; let mut h = std::hash::DefaultHasher::new(); (path, changed(path), std::fs::metadata(path).map_or(0, |m| m.len()), THUMB).hash(&mut h);
    let kept = drawer().map(|d| d.join(format!("{:016x}.jpg", h.finish()))); if let Some(i) = kept.as_ref().filter(|p| p.is_file()).and_then(|p| open(p).ok()) { return Some(i); }
    let img = open(path).ok()?; let (w, h) = img.dimensions(); let k = THUMB as f32 / w.max(h) as f32; let t = if k >= 1. { img } else { image::imageops::thumbnail(&img, ((w as f32 * k).round() as u32).max(1), ((h as f32 * k).round() as u32).max(1)) };
    if let Some(p) = kept { let _ = p.parent().map(std::fs::create_dir_all); let new = p.with_extension("new.jpg"); if save(&t, &new, 90).is_ok() { let _ = std::fs::rename(new, p); } } Some(t)
}
/// Держит запас картинок в пределах 400 МБ: самые старые уходят
pub fn tidy_thumbs() {
    let mut v: Vec<_> = drawer().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten().filter_map(|e| { let m = e.metadata().ok()?; Some((m.modified().ok()?, m.len(), e.path())) }).collect(); let mut all: u64 = v.iter().map(|x| x.1).sum(); if all < 400 << 20 { return; }
    v.sort(); for (_, n, p) in v { if all < 300 << 20 { break; } if std::fs::remove_file(p).is_ok() { all -= n; } }
}

/// Сколько места занимает запас картинок для сетки
pub fn stock() -> u64 { drawer().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten().filter_map(|e| e.metadata().ok()).filter(|m| m.is_file()).map(|m| m.len()).sum() }
pub fn clear_stock() { for e in drawer().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten() { if e.path().extension().is_some_and(|x| x == "jpg") { let _ = std::fs::remove_file(e.path()); } } }

/// Тот же снимок в `k` раз меньше
pub fn shrink(img: RgbaImage, k: f32) -> RgbaImage { if k >= 1. { return img; } let (w, h) = img.dimensions(); image::imageops::resize(&img, ((w as f32 * k).round() as u32).max(1), ((h as f32 * k).round() as u32).max(1), image::imageops::FilterType::Lanczos3) }

/// Имя, под которым ничего ещё не лежит
pub fn free_name(dir: &Path, stem: &str, ext: &str) -> PathBuf { (1..).map(|i| dir.join(if i == 1 { format!("{stem}.{ext}") } else { format!("{stem} {i}.{ext}") })).find(|p| !p.exists()).unwrap_or_else(|| dir.join(stem)) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn camera_date() {
        let mut b = b"II*\0\x08\0\0\0\x01\0".to_vec(); b.extend([0x69, 0x87, 4, 0, 1, 0, 0, 0, 26, 0, 0, 0, 0, 0, 0, 0]); b.extend([1, 0, 3, 0x90, 2, 0, 20, 0, 0, 0, 44, 0, 0, 0, 0, 0, 0, 0]); b.extend(b"2024:02:29 12:30:05\0");
        assert_eq!(date(&b), Some(1_709_209_805)); for n in 0..b.len() - 1 { assert_eq!(date(&b[..n]), None); }
    }
}

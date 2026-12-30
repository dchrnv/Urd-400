use image::{DynamicImage, ImageDecoder, ImageReader, RgbaImage};
use std::path::Path;

/// Снимок с диска, уже повёрнутый так, как его держала камера
pub fn open(path: &Path) -> Result<RgbaImage, String> {
    let bad = |e: image::ImageError| format!("«{}» не открывается: {e}", path.display());
    let reader = ImageReader::open(path).and_then(|r| r.with_guessed_format()).map_err(|e| format!("«{}» не читается: {e}", path.display()))?;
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

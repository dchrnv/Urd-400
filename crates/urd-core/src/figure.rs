//! Где на снимке люди. Границу с долями прозрачности для волос даёт MODNet (Ke и др., Apache 2.0).
//! Она видит человека и там, где его нет, поэтому рядом сторож: MediaPipe Selfie Segmentation (Google, Apache 2.0). Человек есть, когда согласны обе.

use crate::net::{Net, T, resize};
use image::{RgbaImage, imageops::{FilterType, resize as scale, thumbnail}};

static MATTE: Net = Net { ops: include_str!("../data/matte.net"), weights: include_bytes!("../data/matte.bin") };
static PERSON: Net = Net { ops: include_str!("../data/person.net"), weights: include_bytes!("../data/person.bin") };
/// Насколько должны совпасть две сети
const AGREE: f32 = 0.6;

fn input(img: &RgbaImage, w: usize, h: usize) -> T {
    // сначала крупное уменьшение средним, потом точный размер
    let rough = thumbnail(img, img.width().min(w as u32 * 2), img.height().min(h as u32 * 2)); let small = scale(&rough, w as u32, h as u32, FilterType::Triangle);
    T { c: 3, h, w, d: (0..3).flat_map(|c| small.pixels().map(move |p| p[c] as f32 / 255.).collect::<Vec<_>>()).collect() }
}

pub fn people(img: &RgbaImage) -> Option<T> {
    let near = PERSON.run(input(img, 256, 144)); if near.d.iter().filter(|v| **v > 0.5).count() * 200 < near.d.len() { return None; }
    let (iw, ih) = (img.width() as f32, img.height() as f32); let k = (512. / iw.min(ih)).min(1024. / iw.max(ih)); let side = |v: f32| ((v * k / 32.).round() as usize).max(4) * 32;
    let m = MATTE.run(input(img, side(iw), side(ih))); let small = resize(&m, 144, 256);
    let (mut both, mut any) = (0., 1e-6); for (a, b) in small.d.iter().zip(&near.d) { both += a.min(*b); any += a.max(*b); }
    (both / any > AGREE).then_some(m)
}

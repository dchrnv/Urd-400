//! Какие огни нашлись: `sparks снимок...`
fn main() { let e = pollster::block_on(urd_core::Engine::headless()).unwrap(); for f in std::env::args().skip(1) { let p = e.load(&image::open(&f).unwrap().into_rgba8(), 1000); println!("{f}"); let l = urd_core::Lab::default(); for s in p.lit(&l) { println!("  {:.3} {:.3}  {:.2}", s.at[0], s.at[1], s.power); } } }

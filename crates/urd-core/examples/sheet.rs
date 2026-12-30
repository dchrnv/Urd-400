use urd_core::*;
fn main(){ let a:Vec<String>=std::env::args().collect(); let mode=&a[1]; let side:u32=a[2].parse().unwrap(); let e=pollster::block_on(Engine::headless()).unwrap();
 for f in &a[4..]{ let img=image::open(f).unwrap().into_rgba8(); let k=side as f32/img.width().max(img.height()) as f32; let img=image::imageops::resize(&img,(img.width() as f32*k) as u32,(img.height() as f32*k) as u32,image::imageops::FilterType::Lanczos3); let p=e.load(&img,8192); let d=depth::look(&img); let sub=d.subject(); e.attach(&p,std::sync::Arc::new(d));
  let b=Recipe{grain:false,film:2,focus:sub,..Default::default()}; let mut v:Vec<(String,Recipe)>=vec![];
  match mode.as_str(){ "paper"=>for i in 0..PAPERS.len(){ v.push((PAPERS[i].name.into(),Recipe{paper:i,..b})); },
   "lens"=>{ for i in 0..LENSES.len(){ v.push((LENSES[i].name.into(),Recipe{lens:Some(i),open:1.,film:4,..b})); } },
   "mm"=>for mm in [40.,50.,70.,95.,135.]{ v.push((format!("{mm} мм"),Recipe{lens:Some(0),open:0.15,mm,film:4,..b})); },
   "mesh"=>for i in 5..FILMS.len(){ v.push((FILMS[i].name.into(),Recipe{film:i,grain:true,grain_size:a[3].parse::<f32>().unwrap()/FILMS[i].cell,..b})); },
   "tilt"=>for i in 0..5{ v.push((format!("{i}"),Recipe{paper:MIRROR,tilt:i as f32/4.,..b})); },
   _=>{} }
  let mut out=vec![]; for (n,r) in v { let t=std::time::Instant::now(); let i=e.render(&p,&r,|_|true).unwrap(); eprintln!("{n} {:?}",t.elapsed()); out.push((n,i)); }
  let c=(out.len() as f32*1.6).sqrt().ceil() as u32; let (w,h)=(out[0].1.width()+8,out[0].1.height()+8); let mut s=image::RgbaImage::from_pixel(c*w,(out.len() as u32).div_ceil(c)*h,image::Rgba([40,40,40,255])); for (i,(_,p)) in out.iter().enumerate(){ image::imageops::replace(&mut s,p,(i as u32%c*w) as i64+4,(i as u32/c*h) as i64+4); }
  s.save(format!("/tmp/sheet-{mode}-{}.png",std::path::Path::new(f).file_stem().unwrap().to_string_lossy())).unwrap(); } }

//! Urd 400. Без параметров открывает окно; с параметром --out проявляет снимок прямо из командной строки.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod files;
mod parts;
mod skin;

const HELP: &str = "Urd 400
  urd [снимок]                                      открыть окно
  urd снимок --out готовый.jpg [настройки]          проявить без окна
    --film tmax100|trix|delta|portra800   плёнка (trix)
    --ev число                            экспозиция в ступенях (0)
    --size число                          размер зерна (1 = как на плёнке)
    --no-grain                            без зерна";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") { println!("{HELP}"); return; }
    if args.iter().any(|a| a == "--out") {
        if let Err(e) = batch(&args) { eprintln!("Не получилось: {e}\n\n{HELP}"); std::process::exit(1); }
    } else if let Err(e) = app::run(args.first().map(Into::into)) { eprintln!("Окно не открылось: {e}"); std::process::exit(1); }
}

fn batch(args: &[String]) -> Result<(), String> {
    let (mut input, mut out, mut r) = (None, None, urd_core::Recipe::default());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut next = || it.next().ok_or_else(|| format!("после {a} нужно значение"));
        match a.as_str() {
            "--out" => out = Some(next()?),
            "--film" => { let id = next()?; r.film = urd_core::FILMS.iter().position(|f| f.id == id).ok_or_else(|| format!("нет плёнки «{id}»"))?; }
            "--ev" => r.ev = next()?.parse().map_err(|_| "экспозиция должна быть числом")?,
            "--size" => r.grain_size = next()?.parse::<f32>().map_err(|_| "размер зерна должен быть числом")?.clamp(0.5, 8.),
            "--no-grain" => r.grain = false,
            _ if a.starts_with("--") => return Err(format!("не знаю параметра {a}")),
            _ => input = Some(a),
        }
    }
    let (input, out) = (input.ok_or("не указан снимок")?, out.ok_or("не указан файл для результата")?);
    let img = files::open(input.as_ref())?;
    let engine = pollster::block_on(urd_core::Engine::headless())?;
    let photo = engine.load(&img);
    let done = engine.render(&photo, &r, |k| { eprint!("\rПроявляю: {:.0} %", k * 100.); true }).ok_or("остановлено")?;
    eprintln!(); files::save(&done, out.as_ref())
}

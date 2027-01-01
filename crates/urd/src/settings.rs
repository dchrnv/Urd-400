//! Настройки: разделы слева, выбор справа.
use crate::{files, icons::{self, Icon, Pen, Tool}, parts, prefs::{self, Prefs}, skin::{self, SKINS, Skin}};
use eframe::egui::{self, Align2, Id, Key, Rect, Role, ScrollArea, Sense, Stroke, Ui, Vec2, pos2, vec2};

const PAGES: [&str; 5] = ["Вид", "Сохранение", "Работа", "Клавиши", "О программе"];
const KEYS: [(&str, &str); 20] = [("Пробел", "держать: исходный снимок"), ("Колесо", "ближе и дальше"), ("Двойной щелчок", "к зёрнам и обратно"), ("Стрелки", "соседняя плитка"), ("1…9", "шаги по порядку"), ("G", "снимки: папки, сетка, звёзды"), ("0…5 в снимках", "звёзды выбранным"), ("C", "карусель: выбирать крупно"), ("R", "кадр"), ("W", "баланс белого пипеткой"), ("[ и ]", "кисть меньше и больше"), ("Y", "до и после"), ("Z", "вписать или точка в точку"), ("H", "история"), ("F", "один снимок на весь экран"), ("Ctrl Z, Ctrl Shift Z", "назад и вперёд по истории"), ("Ctrl O", "открыть"), ("Ctrl S", "сохранить"), ("Ctrl + и Ctrl −", "размер окна, Ctrl 0 обычный"), ("Ctrl ,", "настройки")];
/// Ширина подписи слева от выбора
const NAME: f32 = 190.;

#[derive(Default)]
pub struct Page { pub on: bool, at: usize, stock: Option<u64>, sure: bool }
pub enum Ask { Skin(usize), Folder, Reset }

impl Page {
    pub fn open(&mut self) { self.on = true; self.stock = None; self.sure = false; }
    pub fn show(&mut self, ctx: &egui::Context, skin: usize, p: &mut Prefs, card: &str) -> Option<Ask> {
        let k = &SKINS[skin]; let mut ask = None; let room = ctx.content_rect().size() - vec2(90., 90.); let size = vec2(room.x.min(860.), room.y.min(660.)); let mut shut = false;
        let m = egui::Modal::new(Id::unique("settings page")).frame(egui::Frame::NONE.fill(k.field).stroke(Stroke::new(1., k.line)).inner_margin(28)).show(ctx, |ui| {
            let (all, _) = ui.allocate_exact_size(size, Sense::hover()); ui.painter().text(all.left_top() + vec2(0., 14.), Align2::LEFT_CENTER, "Настройки", k.title(), k.text);
            if parts::tool(ui, k, pos2(all.right() - 34., all.top() - 8.), Tool::Close, "Закрыть (Esc)", true, false).clicked() { shut = true; }
            for (i, n) in PAGES.iter().enumerate() { if pick(ui, k, all.left_top() + vec2(2., 64. + i as f32 * 38.), ("page", i), n, self.at == i).0 { self.at = i; self.sure = false; } }
            let body = Rect::from_min_max(all.left_top() + vec2(176., 52.), all.max); ui.painter().vline(body.left() - 26., body.y_range(), Stroke::new(1., k.line));
            ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| ScrollArea::vertical().id_salt(("settings", self.at)).auto_shrink([false; 2]).show(ui, |ui| { ui.spacing_mut().item_spacing = Vec2::ZERO; ui.set_width(body.width() - 14.);
                match self.at { 0 => if let Some(i) = look(ui, k, skin, p) { ask = Some(Ask::Skin(i)); }, 1 => if save(ui, k, p) { ask = Some(Ask::Folder); }, 2 => if self.work(ui, k, p) { ask = Some(Ask::Reset); }, 3 => keys(ui, k), _ => about(ui, k, card) }
            }));
        });
        if shut || m.should_close() || ctx.input(|i| i.key_pressed(Key::Escape)) { self.on = false; } ask
    }

    fn work(&mut self, ui: &mut Ui, k: &Skin, p: &mut Prefs) -> bool {
        row(ui, k, "При запуске", &prefs::STARTS, &mut p.start, ""); let mut near = !p.wheel; flip(ui, k, "Колесо вперёд", ["Ближе", "Дальше"], &mut near); p.wheel = !near; flip(ui, k, "Подсказки", ["Показывать", "Не показывать"], &mut p.hints);
        let stock = *self.stock.get_or_insert_with(files::stock); head(ui, k, "Место на диске");
        if act(ui, k, "Картинки для сетки", &format!("{:.0} МБ", stock as f64 / (1 << 20) as f64), "Очистить", stock > 0) { files::clear_stock(); self.stock = None; } note(ui, k, "Это запас уменьшенных копий. Сами снимки и правки останутся, картинки сделаются заново.");
        if let Some(d) = skin::place("") { if act(ui, k, "Правки и настройки", &short(&d.display().to_string(), 34), "Открыть папку", true) { let _ = std::process::Command::new(if cfg!(target_os = "macos") { "open" } else if cfg!(windows) { "explorer" } else { "xdg-open" }).arg(&d).spawn(); } }
        head(ui, k, "Начать заново"); let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.), Sense::hover()); let mut go = false; label(ui, k, r, "Все настройки");
        if self.sure { let (yes, end) = pick(ui, k, r.min + vec2(NAME, 6.), ("reset", 1), "Да, вернуть", false); let (no, _) = pick(ui, k, pos2(end + 24., r.top() + 6.), ("reset", 2), "Оставить как есть", false); go = yes; if yes || no { self.sure = false; } } else if pick(ui, k, r.min + vec2(NAME, 6.), ("reset", 0), "Вернуть к исходным", false).0 { self.sure = true; }
        note(ui, k, "Правки снимков, звёзды, папки и свои наборы не тронет."); go
    }
}

/// Слово, которое выбирают; у выбранного след резца. Возвращает щелчок и правый край
fn pick(ui: &Ui, k: &Skin, at: egui::Pos2, id: impl std::hash::Hash + std::fmt::Debug, text: &str, on: bool) -> (bool, f32) {
    let g = ui.painter().layout_no_wrap(text.into(), k.body(), egui::Color32::PLACEHOLDER); let r = Rect::from_min_size(at, g.size()); let resp = ui.interact(r.expand2(vec2(6., 6.)), Id::unique(("pick", id)), Sense::click()); let over = resp.hovered(); if over { ui.set_cursor_icon(egui::CursorIcon::PointingHand); }
    ui.painter().galley(at, g, if on || over { k.text } else { k.soft }); if on { parts::cut(ui.painter(), r.left() - 2., r.bottom() + 3., r.width() + 12., 2.4, k.accent); } else if over { ui.painter().hline(r.x_range(), r.bottom() + 3., Stroke::new(1., k.text)); }
    parts::focus(ui, k, &resp); resp.widget_info(|| egui::WidgetInfo::selected(Role::RadioButton, true, on, text)); (resp.clicked(), r.right())
}
fn label(ui: &Ui, k: &Skin, r: Rect, t: &str) { ui.painter().text(r.min + vec2(0., 6.), Align2::LEFT_TOP, t, k.body(), k.mute); }
/// Подпись и выбор справа от неё, с переносом
fn row(ui: &mut Ui, k: &Skin, name: &str, list: &[&str], now: &mut usize, tip: &str) {
    let wide = ui.available_width(); let (mut r, _) = ui.allocate_exact_size(vec2(wide, 38.), Sense::hover()); label(ui, k, r, name); let mut x = r.left() + NAME;
    for (i, n) in list.iter().enumerate() { let w = ui.painter().layout_no_wrap((*n).into(), k.body(), k.text).size().x; if x > r.left() + NAME && x + w > r.right() { r = ui.allocate_exact_size(vec2(wide, 36.), Sense::hover()).0; x = r.left() + NAME; } let (hit, end) = pick(ui, k, pos2(x, r.top() + 6.), (name, i), n, *now == i); if hit { *now = i; } x = end + 24.; }
    if !tip.is_empty() { note(ui, k, tip); }
}
fn flip(ui: &mut Ui, k: &Skin, name: &str, list: [&str; 2], v: &mut bool) { let mut i = !*v as usize; row(ui, k, name, &list, &mut i, ""); *v = i == 0; }
fn note(ui: &mut Ui, k: &Skin, t: &str) { let wide = ui.available_width() - NAME; let g = ui.painter().layout(t.into(), k.small(), k.mute, wide); let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), g.size().y + 10.), Sense::hover()); ui.painter().galley(r.min + vec2(NAME, 0.), g, k.mute); }
fn head(ui: &mut Ui, k: &Skin, t: &str) { ui.add_space(16.); let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.), Sense::hover()); let t = ui.painter().text(pos2(r.left(), r.top() + 14.), Align2::LEFT_CENTER, t, k.body(), k.text); parts::cut(ui.painter(), t.right() + 12., t.center().y + 1., r.right() - t.right() - 14., 2., k.line); }
/// Подпись, значение и слово-действие
fn act(ui: &mut Ui, k: &Skin, name: &str, value: &str, word: &str, live: bool) -> bool {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.), Sense::hover()); label(ui, k, r, name); let t = ui.painter().text(r.min + vec2(NAME, 6.), Align2::LEFT_TOP, value, k.body(), k.text); live && pick(ui, k, pos2(t.right() + if value.is_empty() { 0. } else { 24. }, r.top() + 6.), ("act", name), word, false).0
}
/// Длинный путь теряет начало: конец важнее
fn short(s: &str, n: usize) -> String { let c = s.chars().count(); if c <= n { s.into() } else { format!("…{}", s.chars().skip(c - n + 1).collect::<String>()) } }

fn look(ui: &mut Ui, k: &Skin, skin: usize, p: &mut Prefs) -> Option<usize> {
    let mut to = None; head(ui, k, "Шкурка"); let wide = ui.available_width(); let cols = (wide / 256.).floor().max(1.) as usize;
    for (n, line) in SKINS.chunks(cols).enumerate() { let (r, _) = ui.allocate_exact_size(vec2(wide, 96.), Sense::hover()); for (i, s) in line.iter().enumerate() { if parts::sample(ui, k, s, pos2(r.left() + i as f32 * 256., r.top()), n * cols + i == skin).clicked() { to = Some(n * cols + i); } } }
    head(ui, k, "Значки"); let cols = (wide / 200.).floor().max(1.) as usize;
    for (n, line) in icons::STYLES.chunks(cols).enumerate() { let (r, _) = ui.allocate_exact_size(vec2(wide, 88.), Sense::hover());
        for (i, (name, tip)) in line.iter().enumerate() { let at = n * cols + i; let c = Rect::from_min_size(r.min + vec2(i as f32 * 200., 0.), vec2(180., 78.)); let resp = ui.interact(c, Id::unique(("icon style", at)), Sense::click()); let on = p.icons == at; if resp.hovered() { ui.set_cursor_icon(egui::CursorIcon::PointingHand); } let ink = if on || resp.hovered() { k.text } else { k.soft };
            for (j, icon) in [Icon::Look, Icon::Grain, Icon::Bath, Icon::Print].into_iter().enumerate() { icon.draw(&Pen::new(ui.painter(), k, c.min + vec2(15. + j as f32 * 43., 20.), 1.25, at, ink)); }
            let t = ui.painter().text(c.min + vec2(0., 44.), Align2::LEFT_TOP, *name, k.body(), ink); if on { parts::cut(ui.painter(), t.left() - 2., t.bottom() + 2., t.width() + 14., 2.4, k.accent); } parts::focus(ui, k, &resp); resp.widget_info(|| egui::WidgetInfo::selected(Role::RadioButton, true, on, *name)); if resp.clicked() { p.icons = at; } resp.on_hover_text(*tip); } }
    flip(ui, k, "Названия под ними", ["Показывать", "Не показывать"], &mut p.names);
    head(ui, k, "Окно"); row(ui, k, "Размер", &prefs::SIZES.map(|s| s.0), &mut p.size, ""); row(ui, k, "Шрифт", &skin::FONTS, &mut p.font, ""); row(ui, k, "Фон вокруг снимка", &prefs::BENCHES.map(|b| b.0), &mut p.bench, "");
    let (r, _) = ui.allocate_exact_size(vec2(wide, 38.), Sense::hover()); label(ui, k, r, "Язык"); let t = ui.painter().text(r.min + vec2(NAME, 6.), Align2::LEFT_TOP, "Русский", k.body(), k.text); parts::cut(ui.painter(), t.left() - 2., t.bottom() + 3., t.width() + 12., 2.4, k.accent); ui.painter().text(pos2(t.right() + 24., t.top()), Align2::LEFT_TOP, "English пока нет", k.body(), k.mute); to
}

fn save(ui: &mut Ui, k: &Skin, p: &mut Prefs) -> bool {
    let mut ask = false; let was = p.to; head(ui, k, "Куда"); row(ui, k, "Сохранять", &prefs::WHERE, &mut p.to, match was { 0 => "Каждый раз появится окно с выбором места и имени.", 1 => "Сразу, без вопросов, в ту же папку. Исходный снимок не перезапишется.", _ => "Сразу, без вопросов. Если имя занято, добавится номер." }); if p.to == 2 && was != 2 && p.folder.is_none() { ask = true; }
    if p.to == 2 || p.folder.is_some() { let v = p.folder.as_ref().map_or("не выбрана".into(), |f| short(&f.display().to_string(), 34)); if act(ui, k, "Своя папка", &v, if p.folder.is_some() { "Сменить" } else { "Выбрать" }, true) { ask = true; } if let Some(f) = &p.folder && !f.is_dir() { note(ui, k, "Этой папки сейчас нет. Пока она не вернётся, место будет спрашиваться."); } }
    row(ui, k, "Имя файла", &prefs::NAMES, &mut p.title, "");
    head(ui, k, "Какой файл"); row(ui, k, "Вид", &["JPEG", "PNG", "TIFF"], &mut p.kind, ""); if p.kind == 0 { let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 58.), Sense::hover()); let mut q = p.quality as f32; if parts::slider(ui, k, r.min + vec2(0., 4.), (NAME + 320.).min(r.width()), "Качество JPEG", "jpeg quality", &mut q, 60., 100., 95., &[], |v| format!("{v:.0}")).changed() { p.quality = q.round() as u8; } }
    row(ui, k, "Размер", &["Полный", "Половина", "Четверть"], &mut p.shrink, ""); flip(ui, k, "Копия для ленты", ["Класть рядом", "Не нужна"], &mut p.feed); note(ui, k, "Ещё один JPEG шириной 1080. То же самое меняется и в шаге «Вывод»."); ask
}

fn keys(ui: &mut Ui, k: &Skin) { for (a, b) in KEYS { let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 29.), Sense::hover()); ui.painter().text(r.left_center(), Align2::LEFT_CENTER, a, k.body(), k.text); ui.painter().text(r.left_center() + vec2(NAME + 20., 0.), Align2::LEFT_CENTER, b, k.body(), k.mute); } }

fn about(ui: &mut Ui, k: &Skin, card: &str) {
    for (a, b) in [("Urd 400", "Урд, Норна прошлого"), ("Версия", env!("CARGO_PKG_VERSION")), ("Лицензия", env!("CARGO_PKG_LICENSE")), ("Видеокарта", card)] { act(ui, k, a, b, "", false); }
    let page = env!("CARGO_PKG_REPOSITORY"); if act(ui, k, "Исходники", "", page.trim_start_matches("https://"), true) { ui.ctx().open_url(egui::OpenUrl::new_tab(page)); }
}

use egui::*;
use nati::{size, Report};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
        Arc,
    },
    time::Instant,
};
const NAV: Color32 = Color32::from_rgb(19, 30, 51);
const INK: Color32 = Color32::from_rgb(24, 41, 68);
const SUB: Color32 = Color32::from_rgb(91, 110, 135);
const MINT: Color32 = Color32::from_rgb(68, 225, 182);
const TEAL: Color32 = Color32::from_rgb(0, 115, 98);
const PALE: Color32 = Color32::from_rgb(221, 247, 239);
const BG: Color32 = Color32::from_rgb(242, 246, 251);
const EDGE: Color32 = Color32::from_rgb(218, 227, 238);
const WHITE: Color32 = Color32::WHITE;
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn text(ui: &Ui, x: f32, y: f32, s: impl ToString, sz: f32, c: Color32) {
    ui.painter().text(
        pos2(x, y),
        Align2::LEFT_CENTER,
        s,
        FontId::proportional(sz),
        c,
    );
}
fn button(ui: &mut Ui, r: Rect, s: &str, fg: Color32, bg: Color32) -> bool {
    let resp = ui
        .interact(
            r,
            ui.id().with((r.left() as i32, r.top() as i32)),
            Sense::click(),
        )
        .on_hover_cursor(CursorIcon::PointingHand);
    let fill = if resp.hovered() {
        if bg == WHITE || bg == BG {
            EDGE
        } else {
            bg.gamma_multiply(0.86)
        }
    } else {
        bg
    };
    ui.painter().rect_filled(r, 9, fill);
    ui.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        s,
        FontId::proportional(15.),
        fg,
    );
    resp.clicked()
}
fn logo(p: &Painter, c: Pos2, s: f32, col: Color32) {
    for layer in [2, 1, 0] {
        let y = c.y + (layer as f32 - 1.) * s * 0.52;
        p.add(Shape::convex_polygon(
            vec![
                pos2(c.x - s, y),
                pos2(c.x, y - s * 0.49),
                pos2(c.x + s, y),
                pos2(c.x, y + s * 0.49),
            ],
            col.gamma_multiply(1. - 0.23 * layer as f32),
            Stroke::NONE,
        ));
    }
}
enum Event {
    Progress(f32, String),
    End(Result<Report, String>),
}
#[derive(Default)]
struct Browser {
    query: String,
    matches: Vec<usize>,
    reset: bool,
}
impl Browser {
    fn filter(&mut self, r: &Report) {
        let q = self.query.trim().to_lowercase();
        self.matches.clear();
        if !q.is_empty() {
            self.matches.extend(
                r.members
                    .iter()
                    .enumerate()
                    .filter_map(|(i, f)| f.path.to_lowercase().contains(&q).then_some(i)),
            );
        }
        self.reset = true;
    }
    fn show(&mut self, ui: &mut Ui, card: Rect, report: Option<&Report>, busy: bool) {
        let x = card.left();
        let right = card.right();
        let w = card.width();
        let y = card.top() + 83.;
        ui.painter()
            .rect_filled(rect(x, y, w, card.bottom() - y), 14, WHITE);
        text(ui, x + 18., y + 26., "Содержимое архива", 18., INK);
        let Some(r) = report else {
            text_center(
                ui,
                pos2(card.center().x, (y + 48. + card.bottom()) / 2.),
                if busy {
                    "Читаем список файлов…"
                } else {
                    "Повторите чтение или выберите другой архив"
                },
                15.,
                SUB,
            );
            return;
        };
        let search = rect(right - 226., y + 10., 208., 32.);
        let edit = ui.put(
            search,
            TextEdit::singleline(&mut self.query)
                .hint_text("Поиск по имени или пути")
                .margin(vec2(9., 6.))
                .desired_width(208.),
        );
        if edit.changed() {
            self.filter(r)
        }
        let filtered = !self.query.trim().is_empty();
        let total = if filtered {
            self.matches.len()
        } else {
            r.members.len()
        };
        text(ui, x + 218., y + 26., total, 15., TEAL);
        let kind = right - 205.;
        let bytes = right - 116.;
        ui.painter()
            .rect_filled(rect(x + 8., y + 52., w - 16., 30.), 5, BG);
        for (xx, label) in [(x + 20., "Имя и путь"), (kind, "Тип"), (bytes, "Размер")]
        {
            text(ui, xx, y + 67., label, 13., SUB);
        }
        let area = rect(x + 8., y + 86., w - 16., card.bottom() - y - 94.);
        if total == 0 {
            text_center(ui, area.center(), "Совпадений нет", 15., SUB);
            return;
        }
        ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
            ui.set_clip_rect(area);
            ui.spacing_mut().item_spacing.y = 0.;
            let mut view = ScrollArea::vertical()
                .id_salt("archive-list")
                .auto_shrink([false, false]);
            if std::mem::take(&mut self.reset) {
                view = view.vertical_scroll_offset(0.);
            }
            view.show_rows(ui, 46., total, |ui, range| {
                for idx in range {
                    let f = &r.members[if filtered { self.matches[idx] } else { idx }];
                    let (row, response) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 46.), Sense::hover());
                    let cy = row.center().y;
                    if response.hovered() {
                        ui.painter().rect_filled(row, 6, PALE);
                    }
                    response.on_hover_text(&f.path);
                    let (dir, name) = f.path.rsplit_once('/').unwrap_or(("", &f.path));
                    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
                    let folder = f.bytes.is_none();
                    let ty = if folder {
                        "Папка".to_owned()
                    } else if ext.is_empty() || ext.chars().count() > 7 {
                        "Файл".to_owned()
                    } else {
                        ext.to_uppercase()
                    };
                    let color = match ty.as_str() {
                        "Папка" => Color32::from_rgb(235, 161, 45),
                        "PNG" | "JPG" | "JPEG" | "SVG" => Color32::from_rgb(136, 96, 201),
                        "PDF" | "MP4" => Color32::from_rgb(214, 85, 80),
                        "DOCX" | "TXT" | "MD" => Color32::from_rgb(61, 124, 212),
                        _ => TEAL,
                    };
                    let p = ui.painter();
                    if folder {
                        p.rect_filled(rect(x + 19., cy - 10., 10., 6.), 2, color);
                        p.rect_filled(rect(x + 19., cy - 7., 22., 16.), 3, color);
                    } else {
                        p.rect_filled(rect(x + 21., cy - 10., 16., 20.), 3, color);
                        for dy in [-3., 2.] {
                            p.hline(x + 25. ..=x + 33., cy + dy, Stroke::new(1.5, WHITE));
                        }
                    }
                    let label = |left, top, width, height, s: &str, sz, col| {
                        let a = rect(left, top, width, height);
                        p.with_clip_rect(a.intersect(ui.clip_rect())).text(
                            a.left_center(),
                            Align2::LEFT_CENTER,
                            s,
                            FontId::proportional(sz),
                            col,
                        );
                    };
                    label(
                        x + 53.,
                        cy - if dir.is_empty() { 11. } else { 20. },
                        kind - x - 65.,
                        22.,
                        name,
                        15.,
                        INK,
                    );
                    if !dir.is_empty() {
                        label(x + 53., cy + 2., kind - x - 65., 17., dir, 12., SUB);
                    }
                    label(kind, cy - 11., 80., 22., &ty, 13., SUB);
                    label(
                        bytes,
                        cy - 11.,
                        100.,
                        22.,
                        &f.bytes.map(size).unwrap_or_else(|| "—".into()),
                        14.,
                        INK,
                    );
                    p.hline(x + 13. ..=right - 18., cy + 22., Stroke::new(1., BG));
                }
            });
        });
    }
}

#[derive(Default)]
struct App {
    browser: Browser,
    pending: bool,
    inspecting: bool,

    paths: Vec<PathBuf>,
    archive: Option<PathBuf>,
    mode: usize,
    level: usize,
    progress: f32,
    label: String,
    error: String,
    report: Option<Report>,
    rx: Option<Receiver<Event>>,
    cancel: Arc<AtomicBool>,
    scroll: usize,
}
impl App {
    fn clear(&mut self) {
        self.report = None;
        self.browser = Browser {
            reset: true,
            ..Default::default()
        };
        self.pending = false;
        self.inspecting = false;
        self.error.clear();
        self.scroll = 0
    }
    fn add(&mut self, paths: Vec<PathBuf>) {
        self.clear();
        for p in paths {
            if self.mode == 0 {
                if !self.paths.contains(&p) {
                    self.paths.push(p)
                }
            } else if p
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("nati"))
            {
                self.archive = Some(p);
                self.pending = true
            } else {
                self.error = "Выберите архив с расширением .nati".into()
            }
        }
    }
    fn choose(&mut self, _dir: bool) {
        #[cfg(any(windows, target_os = "linux"))]
        {
            let d = rfd::FileDialog::new();
            if self.mode > 0 {
                if let Some(p) = d.add_filter("NATI", &["nati"]).pick_file() {
                    self.add(vec![p])
                }
            } else if _dir {
                if let Some(p) = d.pick_folder() {
                    self.add(vec![p])
                }
            } else if let Some(ps) = d.pick_files() {
                self.add(ps)
            }
        }
    }
    fn run(&mut self, ctx: Context, inspect: bool) {
        let mode = if inspect { 2 } else { self.mode };
        #[cfg(not(any(windows, target_os = "linux")))]
        let target: PathBuf = PathBuf::new();
        #[cfg(any(windows, target_os = "linux"))]
        let target = match mode {
            0 => {
                let stem = self.paths[0]
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy();
                let Some(mut out) = rfd::FileDialog::new()
                    .add_filter("NATI", &["nati"])
                    .set_file_name(format!("{stem}.nati"))
                    .save_file()
                else {
                    return;
                };
                if !out
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("nati"))
                {
                    out.as_mut_os_string().push(".nati")
                }
                out
            }
            1 => {
                let Some(report) = &self.report else {
                    return;
                };
                if !self.browser.query.trim().is_empty() {
                    let result=rfd::MessageDialog::new()
                    .set_title("Распаковать весь архив?")
                    .set_description(format!("Поиск изменяет только список. Будут извлечены все файлы ({}) общим размером {}.",report.files,size(report.raw)))
                    .set_buttons(rfd::MessageButtons::OkCancel).show();
                    if result != rfd::MessageDialogResult::Ok {
                        return;
                    }
                }
                let Some(p) = rfd::FileDialog::new()
                    .set_title(format!(
                        "Выберите папку для распаковки • {}",
                        size(report.raw)
                    ))
                    .pick_folder()
                else {
                    return;
                };
                p
            }
            _ => PathBuf::new(),
        };
        self.clear();
        self.progress = 0.;
        self.label = "Подготовка".into();
        self.cancel = Arc::new(AtomicBool::new(false));
        let stop = self.cancel.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let paths = self.paths.clone();
        let arc = self.archive.clone();
        self.inspecting = inspect;
        let level = [1, 6, 9][self.level];
        std::thread::spawn(move || {
            let mut last = Instant::now();
            let mut tick = |v: f32, s: &str| {
                anyhow::ensure!(!stop.load(Ordering::Relaxed), "Операция отменена");
                if last.elapsed().as_millis() > 50 {
                    let _ = tx.send(Event::Progress(v, s.into()));
                    ctx.request_repaint();
                    last = Instant::now()
                }
                Ok(())
            };
            let result = if mode == 0 {
                nati::pack(&paths, &target, level, &mut tick)
            } else {
                nati::unpack(
                    &arc.unwrap(),
                    (mode == 1).then_some(target.as_path()),
                    &mut tick,
                )
            };
            let _ = tx.send(Event::End(result.map_err(|e| format!("{e:#}"))));
            ctx.request_repaint();
        });
    }
    fn draw(&mut self, ctx: &Context) {
        while let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok(Event::Progress(p, s)) => {
                    self.progress = p;
                    self.label = s
                }
                Ok(Event::End(result)) => {
                    self.rx = None;
                    match result {
                        Ok(r) => {
                            if self.mode == 0 {
                                self.archive = Some(r.path.clone());
                            }
                            self.report = Some(r);
                        }
                        Err(e) => self.error = e,
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.rx = None;
                    self.error = "Операция прервана".into()
                }
                _ => break,
            }
        }
        if self.pending && self.rx.is_none() && self.mode != 0 {
            self.run(ctx.clone(), true);
        }
        let busy = self.rx.is_some();
        if busy && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.cancel.store(true, Ordering::Relaxed)
        }
        if !busy {
            let dropped = ctx.input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect::<Vec<_>>()
            });
            if !dropped.is_empty() {
                if dropped.len() > 1 {
                    self.mode = 0;
                }
                if dropped.len() == 1
                    && dropped[0]
                        .extension()
                        .is_some_and(|s| s.eq_ignore_ascii_case("nati"))
                {
                    self.mode = 1
                }
                self.add(dropped)
            }
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(BG))
            .show(ctx, |ui| {
                let w = ui.max_rect().width();
                let h = ui.max_rect().height();
                let x = 246.;
                let width = w - x - 32.;
                ui.painter().rect_filled(rect(0., 0., 212., h), 0, NAV);
                logo(ui.painter(), pos2(43., 49.), 19., MINT);
                text(ui, 76., 47., "NATI", 29., WHITE);
                let dim = Color32::from_rgb(160, 179, 204);
                text(ui, 26., 115., "ОПЕРАЦИИ", 12., dim);
                for (i, s) in ["Создать", "Распаковать", "Проверить"].iter().enumerate()
                {
                    let active = i == self.mode;
                    let y = 140. + i as f32 * 54.;
                    if button(
                        ui,
                        rect(15., y, 182., 45.),
                        s,
                        if active { MINT } else { WHITE },
                        if active {
                            Color32::from_rgb(34, 58, 77)
                        } else {
                            NAV
                        },
                    ) && !busy
                    {
                        if self.mode != i {
                            self.mode = i;
                            self.clear();
                            self.pending = i != 0 && self.archive.is_some();
                        }
                    }
                    if active {
                        ui.painter()
                            .rect_filled(rect(16., y + 11., 3., 23.), 2, MINT);
                    }
                }
                text(ui, 26., h - 69., env!("NATI_VERSION"), 14., WHITE);
                text(ui, 26., h - 41., "LZMA2    •    SHA-256", 13., dim);
                let m = self.mode;
                text(
                    ui,
                    x,
                    42.,
                    [
                        if self.report.is_some() {
                            "Архив создан"
                        } else {
                            "Новый архив"
                        },
                        "Просмотр и распаковка",
                        "Проверка архива",
                    ][m],
                    30.,
                    INK,
                );
                text(
                    ui,
                    x,
                    79.,
                    [
                        if self.report.is_some() {
                            "Проверьте список упакованных файлов"
                        } else {
                            "Соберите файлы и папки в один архив .nati"
                        },
                        "Просмотрите файлы перед извлечением в отдельную папку",
                        "Проверка содержимого без записи на диск",
                    ][m],
                    15.,
                    SUB,
                );
                if busy {
                    ui.disable()
                }
                if m == 0
                    && button(
                        ui,
                        rect(w - 207., 22., 175., 38.),
                        "Открыть .nati",
                        TEAL,
                        PALE,
                    )
                {
                    #[cfg(any(windows, target_os = "linux"))]
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("NATI", &["nati"])
                        .pick_file()
                    {
                        self.mode = 1;
                        self.add(vec![path]);
                    }
                }
                let browsing = m > 0 && self.archive.is_some() || m == 0 && self.report.is_some();
                let list = rect(x, 111., width, h - if browsing { 264. } else { 339. });
                if !browsing {
                    ui.painter().rect_filled(list, 15, WHITE);
                }
                let count = if m == 0 {
                    self.paths.len()
                } else {
                    usize::from(self.archive.is_some())
                };
                if count == 0 {
                    let c = list.center();
                    logo(ui.painter(), c - vec2(0., 55.), 28., TEAL);
                    text_center(
                        ui,
                        c - vec2(0., 1.),
                        if m == 0 {
                            "Перетащите файлы и папки сюда"
                        } else {
                            "Перетащите архив .nati сюда"
                        },
                        19.,
                        INK,
                    );
                    if m == 0 {
                        if button(
                            ui,
                            rect(c.x - 157., c.y + 33., 150., 42.),
                            "+  Файлы",
                            WHITE,
                            TEAL,
                        ) {
                            self.choose(false)
                        }
                        if button(
                            ui,
                            rect(c.x + 7., c.y + 33., 150., 42.),
                            "+  Папка",
                            TEAL,
                            PALE,
                        ) {
                            self.choose(true)
                        }
                    } else if button(
                        ui,
                        rect(c.x - 88., c.y + 33., 176., 42.),
                        "Выбрать архив",
                        WHITE,
                        TEAL,
                    ) {
                        self.choose(false)
                    }
                } else if browsing {
                    let top = rect(x, 111., width, 69.);
                    ui.painter().rect_filled(top, 14, WHITE);
                    logo(ui.painter(), pos2(x + 34., 145.), 16., TEAL);
                    let path = self.archive.as_ref().unwrap();
                    clipped(
                        ui,
                        rect(x + 64., 119., width - 260., 25.),
                        &path.file_name().unwrap_or_default().to_string_lossy(),
                        17.,
                        INK,
                    );
                    let hint = if let Some(r) = &self.report {
                        format!(
                            "{}   •   Папок: {}   •   Файлов: {}",
                            size(r.packed),
                            r.members.len() - r.files as usize,
                            r.files
                        )
                    } else {
                        path.display().to_string()
                    };
                    clipped(ui, rect(x + 64., 145., width - 234., 22.), &hint, 13., SUB);
                    if button(
                        ui,
                        rect(w - 200., 127., 150., 36.),
                        if m == 0 {
                            "К выбору файлов"
                        } else {
                            "Другой архив"
                        },
                        TEAL,
                        PALE,
                    ) {
                        if m == 0 {
                            self.clear()
                        } else {
                            self.choose(false)
                        }
                    }
                    self.browser
                        .show(ui, list, self.report.as_ref(), busy || self.pending);
                } else {
                    let mut remove = None;
                    if m == 0 {
                        if button(ui, rect(x + 15., 125., 115., 36.), "+  Файлы", TEAL, PALE) {
                            self.choose(false)
                        }
                        if button(ui, rect(x + 139., 125., 115., 36.), "+  Папка", TEAL, PALE)
                        {
                            self.choose(true)
                        }
                        if button(ui, rect(w - 162., 125., 115., 36.), "Очистить", SUB, BG)
                        {
                            self.paths.clear();
                            self.clear()
                        }
                    }
                    let rows = ((list.height() - 72.) / 45.) as usize;
                    let total = self.paths.len();
                    let max = total.saturating_sub(rows);
                    if ui.rect_contains_pointer(list) {
                        let d = ui.input(|i| i.raw_scroll_delta.y);
                        if d != 0. {
                            self.scroll =
                                self.scroll
                                    .saturating_add_signed(if d > 0. { -2 } else { 2 })
                        }
                    }
                    self.scroll = self.scroll.min(max);
                    if max > 0 {
                        let track = list.height() - 78.;
                        let thumb = (track * rows as f32 / total as f32).max(15.);
                        ui.painter().rect_filled(
                            rect(
                                list.right() - 8.,
                                180. + (track - thumb) * self.scroll as f32 / max as f32,
                                4.,
                                thumb,
                            ),
                            2,
                            EDGE,
                        );
                    }
                    for (j, i) in (self.scroll..total).take(rows).enumerate() {
                        let y = 193. + 45. * j as f32;
                        let (s, meta, folder) = {
                            let p = &self.paths[i];
                            let dir = p.is_dir();
                            (
                                p.file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .to_string(),
                                if dir {
                                    "Папка".into()
                                } else {
                                    p.metadata().map(|f| size(f.len())).unwrap_or_default()
                                },
                                dir,
                            )
                        };
                        ui.painter().hline(
                            (x + 18.)..=list.right() - 18.,
                            y - 22.,
                            Stroke::new(1., BG),
                        );
                        ui.painter().rect_filled(
                            rect(x + 21., y - 9., if folder { 23. } else { 16. }, 19.),
                            3,
                            if folder {
                                Color32::from_rgb(247, 188, 82)
                            } else {
                                PALE
                            },
                        );
                        if folder {
                            ui.painter().rect_filled(
                                rect(x + 21., y - 12., 10., 6.),
                                2,
                                Color32::from_rgb(247, 188, 82),
                            );
                        } else {
                            ui.painter().line_segment(
                                [pos2(x + 25., y), pos2(x + 33., y)],
                                Stroke::new(2., TEAL),
                            );
                        }
                        clipped(ui, rect(x + 57., y - 18., width - 214., 36.), &s, 15., INK);
                        text(ui, list.right() - 144., y, meta, 14., SUB);
                        if m == 0
                            && button(
                                ui,
                                rect(list.right() - 46., y - 15., 30., 30.),
                                "×",
                                SUB,
                                BG,
                            )
                        {
                            remove = Some(i)
                        }
                    }
                    if let Some(i) = remove {
                        self.paths.remove(i);
                        self.clear()
                    }
                }
                if !browsing {
                    let bottom = h - 205.;
                    if m == 0 {
                        text(ui, x, bottom + 15., "Сжатие", 16., INK);
                        let bw = (width - 116.) / 3.;
                        for (i, s) in ["Быстро", "Баланс", "Максимум"].iter().enumerate()
                        {
                            let on = self.level == i;
                            if button(
                                ui,
                                rect(x + 100. + i as f32 * (bw + 8.), bottom - 4., bw, 40.),
                                s,
                                if on { WHITE } else { SUB },
                                if on { INK } else { WHITE },
                            ) {
                                self.level = i
                            }
                        }
                    } else {
                        text(
                            ui,
                            x,
                            bottom + 12.,
                            if m == 1 {
                                "Существующие файлы останутся на месте"
                            } else {
                                "Поддерживаются форматы NATI v2 и v3"
                            },
                            15.,
                            SUB,
                        )
                    }
                }
                let top = h - 136.;
                if busy {
                    clipped(ui, rect(x, top, width, 26.), &self.label, 14., INK);
                    ui.painter()
                        .rect_filled(rect(x, top + 36., width, 6.), 3, EDGE);
                    ui.painter().rect_filled(
                        rect(x, top + 36., width * self.progress, 6.),
                        3,
                        TEAL,
                    );
                    text(
                        ui,
                        x,
                        h - 46.,
                        format!("{:.0} %", self.progress * 100.),
                        18.,
                        TEAL,
                    );
                } else if !self.error.is_empty() {
                    clipped(
                        ui,
                        rect(x, top, width, 38.),
                        &self.error,
                        15.,
                        Color32::from_rgb(176, 49, 58),
                    )
                } else if let Some(r) = &self.report {
                    clipped(ui, rect(x, top - 5., width, 28.), &r.summary(), 16., TEAL);
                    clipped(
                        ui,
                        rect(x, top + 22., width, 22.),
                        &r.path.display().to_string(),
                        13.,
                        SUB,
                    );
                    text(
                        ui,
                        x,
                        h - 46.,
                        format!(
                            "{}   •   Файлов {}",
                            if self.inspecting {
                                "Проверено"
                            } else {
                                ["Создано", "Готово", "Проверено"][m]
                            },
                            r.files
                        ),
                        15.,
                        TEAL,
                    );
                } else {
                    if m == 0 {
                        text(
                            ui,
                            x,
                            top + 8.,
                            [
                                "Меньше времени на сжатие",
                                "Общий словарь для похожих файлов",
                                "Для больших архивов может понадобиться более 700 МиБ",
                            ][self.level],
                            14.,
                            SUB,
                        );
                    }
                    text(
                        ui,
                        x,
                        h - 46.,
                        format!("Выбрано объектов: {count}"),
                        15.,
                        SUB,
                    );
                }
                if !busy {
                    let ready = count != 0;
                    if button(
                        ui,
                        rect(w - 264., h - 71., 232., 49.),
                        if self.pending || (m == 1 && self.report.is_none() && count > 0) {
                            "Прочитать архив"
                        } else if m == 0 && browsing {
                            "Новый архив"
                        } else {
                            ["Создать архив", "Распаковать всё", "Проверить"][m]
                        },
                        if ready { WHITE } else { SUB },
                        if ready { TEAL } else { EDGE },
                    ) && ready
                    {
                        if m == 0 && browsing {
                            self.paths.clear();
                            self.clear();
                        } else if !self.pending {
                            self.run(ctx.clone(), m == 1 && self.report.is_none());
                        }
                    }
                }
            });
        if self.pending {
            ctx.request_repaint();
        }
        if busy {
            Area::new(Id::new("cancel"))
                .fixed_pos(pos2(
                    ctx.screen_rect().width() - 264.,
                    ctx.screen_rect().height() - 71.,
                ))
                .show(ctx, |ui| {
                    if ui.add_sized([232., 49.], Button::new("Отменить")).clicked() {
                        self.cancel.store(true, Ordering::Relaxed)
                    }
                });
        }
    }
}
fn text_center(ui: &Ui, p: Pos2, s: &str, sz: f32, c: Color32) {
    ui.painter()
        .text(p, Align2::CENTER_CENTER, s, FontId::proportional(sz), c);
}
fn clipped(ui: &Ui, r: Rect, s: &str, sz: f32, c: Color32) {
    ui.painter().with_clip_rect(r).text(
        r.left_center(),
        Align2::LEFT_CENTER,
        s,
        FontId::proportional(sz),
        c,
    );
    if ui.rect_contains_pointer(r) {
        ui.interact(r, ui.id().with(("tip", r.top() as i32)), Sense::hover())
            .on_hover_text(s);
    }
}
#[cfg(any(windows, target_os = "linux"))]
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.draw(ctx)
    }
}
#[cfg(any(windows, target_os = "linux"))]
pub fn start(paths: Vec<PathBuf>) -> anyhow::Result<()> {
    let mut icon = vec![0u8; 64 * 64 * 4];
    for y in 0i32..64 {
        for x in 0i32..64 {
            let mut color = NAV;
            for k in [2, 1, 0] {
                if (x - 32).abs() + 2 * (y - 19 - k * 13).abs() < 27 {
                    color = MINT.gamma_multiply(1. - 0.22 * k as f32)
                }
            }
            let i = ((y * 64 + x) * 4) as usize;
            icon[i..i + 4].copy_from_slice(&color.to_array());
        }
    }
    let viewport = ViewportBuilder::default()
        .with_inner_size([1040., 760.])
        .with_min_inner_size([840., 610.])
        .with_icon(IconData {
            rgba: icon,
            width: 64,
            height: 64,
        });
    let result = eframe::run_native(
        concat!("NATI  •  Архиватор    ", env!("NATI_VERSION")),
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(Visuals::light());
            let mut app = App {
                level: 1,
                ..Default::default()
            };
            if paths.len() == 1
                && paths.first().is_some_and(|p| {
                    p.extension()
                        .is_some_and(|s| s.eq_ignore_ascii_case("nati"))
                })
            {
                app.mode = 1
            }
            app.add(paths);
            Ok(Box::new(app))
        }),
    );
    result.map_err(|e| anyhow::anyhow!("{e}"))
}
#[cfg(test)]
#[test]
fn preview() {
    let ctx = Context::default();
    ctx.set_visuals(Visuals::light());
    let mut app = App {
        level: 1,
        ..Default::default()
    };
    if std::env::var_os("NATI_PREVIEW").is_some() {
        let path = PathBuf::from("Проект.nati");
        let members = [
            ("Документы", None),
            ("Фото", None),
            ("Документы/План поездки.pdf", Some(318345)),
            ("Фото/Закат.jpg", Some(2400012)),
            ("Бюджет.xlsx", Some(12345)),
            ("Заметки.txt", Some(3000)),
        ]
        .into_iter()
        .map(|(name, bytes)| nati::Member {
            path: name.into(),
            bytes,
        })
        .collect();
        app.mode = 1;
        app.archive = Some(path.clone());
        app.inspecting = true;
        app.report = Some(Report {
            raw: 2733702,
            packed: 2500300,
            files: 4,
            path,
            members,
        });
    }
    let input = RawInput {
        screen_rect: Some(rect(0., 0., 976., 700.)),
        ..Default::default()
    };
    let output = ctx.run(input, |ctx| app.draw(ctx));
    let meshes = ctx.tessellate(output.shapes, 1.);
    assert!(!meshes.is_empty());
    let Ok(dest) = std::env::var("NATI_PREVIEW") else {
        return;
    };
    let im = &output.textures_delta.set[0].1.image;
    let tex = match im {
        ImageData::Font(f) => f.srgba_pixels(None).collect::<Vec<_>>(),
        ImageData::Color(c) => c.pixels.clone(),
    };
    let [tw, th] = im.size();
    let mut rgb = vec![0u8; 976 * 700 * 3];
    for clipped in meshes {
        let epaint::Primitive::Mesh(m) = clipped.primitive else {
            continue;
        };
        for tri in m.indices.chunks_exact(3) {
            let a = m.vertices[tri[0] as usize];
            let b = m.vertices[tri[1] as usize];
            let c = m.vertices[tri[2] as usize];
            let d = b.pos - a.pos;
            let e = c.pos - a.pos;
            let det = d.x * e.y - d.y * e.x;
            if det.abs() < 0.00001 {
                continue;
            }
            let r = Rect::from_two_pos(a.pos, b.pos)
                .union(Rect::from_min_max(c.pos, c.pos))
                .intersect(clipped.clip_rect);
            for y in (r.top().floor() as usize)..(r.bottom().ceil() as usize).min(700) {
                for x in r.left().floor() as usize..(r.right().ceil() as usize).min(976) {
                    let f = pos2(x as f32 + 0.5, y as f32 + 0.5) - a.pos;
                    let v = (f.x * e.y - f.y * e.x) / det;
                    let w = (d.x * f.y - d.y * f.x) / det;
                    let u = 1. - v - w;
                    if u < -0.0001 || v < -0.0001 || w < -0.0001 {
                        continue;
                    }
                    let uv = a.uv + (b.uv - a.uv) * v + (c.uv - a.uv) * w;
                    let t = tex[((uv.y * th as f32) as usize).min(th - 1) * tw
                        + ((uv.x * tw as f32) as usize).min(tw - 1)];
                    let col = |i: usize| {
                        (a.color[i] as f32 * u + b.color[i] as f32 * v + c.color[i] as f32 * w)
                            * t[i] as f32
                            / 255.
                    };
                    for i in 0..3 {
                        let p = &mut rgb[(y * 976 + x) * 3 + i];
                        *p = (col(i) + (1. - col(3) / 255.) * (*p as f32)) as u8;
                    }
                }
            }
        }
    }
    std::fs::write(dest, [b"P6\n976 700\n255\n".as_slice(), &rgb].concat()).unwrap();
}

#[cfg(test)]
#[test]
fn navigation() {
    let ctx = Context::default();
    let mut app = App::default();
    let frame = |app: &mut App, events: Vec<egui::Event>| {
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(rect(0., 0., 976., 700.)),
                events,
                ..Default::default()
            },
            |ctx| app.draw(ctx),
        );
    };
    frame(&mut app, vec![]);
    for (y, mode) in [(210., 1), (270., 2), (160., 0)] {
        let p = pos2(80., y);
        for pressed in [true, false] {
            frame(
                &mut app,
                vec![
                    egui::Event::PointerMoved(p),
                    egui::Event::PointerButton {
                        pos: p,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
        assert_eq!(app.mode, mode);
    }
}
#[test]
fn filter_all_paths() {
    let mut list = Browser::default();
    let mut report = Report::default();
    for i in 0..5010 {
        report.members.push(nati::Member {
            path: format!("Папка/Файл{i}.txt"),
            bytes: Some(i),
        });
    }
    list.query = "пАПка/файл5008".into();
    list.filter(&report);
    assert_eq!(list.matches, vec![5008]);
    list.query = "нет".into();
    list.filter(&report);
    assert!(list.matches.is_empty());
}
#[test]
fn preview_on_open() {
    let t = tempfile::tempdir().unwrap();
    let f = t.path().join("Отчёт.txt");
    std::fs::write(&f, "abc").unwrap();
    let arc = t.path().join("a.nati");
    nati::pack(&[f], &arc, 1, &mut |_, _| Ok(())).unwrap();
    let mut app = App {
        mode: 1,
        ..Default::default()
    };
    app.add(vec![arc]);
    let ctx = Context::default();
    for _ in 0..100 {
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(rect(0., 0., 840., 610.)),
                ..Default::default()
            },
            |ctx| app.draw(ctx),
        );
        if app.report.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(app.report.unwrap().members[0].bytes, Some(3));
    assert_eq!(std::fs::read_dir(t.path()).unwrap().count(), 2);
}

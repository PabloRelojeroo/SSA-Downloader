use crate::catalog::{self, Cat, Src};
use crate::glass::Backdrop;
use crate::icons::{self, BtnIcon};
use crate::lupa::{self, Lupa};
use crate::net::{self, Engine, Job, Level, Msg, Phase, Task};
use crate::notify::Notifier;
use crate::santa;
use crate::scripts::{self, Script, State as ScriptState};
use crate::theme as th;
use crate::updates;
use eframe::egui::{self, Align, Color32, Layout, Pos2, Rect, Sense, Stroke, Vec2};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

const DISCORD_URL: &str = "https://discord.gg/ze9trZhWmN";
const DISCORD_LABEL: &str = "made by SSA Team";

const M: f32 = 10.0;
const HDR_H: f32 = 84.0;
const SB_W: f32 = 226.0;
const ST_H: f32 = 40.0;

pub struct App {
    cats: Vec<Cat>,
    eng: Engine,
    jobs: HashMap<String, Job>,
    sel: usize,
    search: String,
    root: PathBuf,
    snow: th::Snow,
    t0: std::time::Instant,
    last: f32,
    focus_search: bool,
    scripts: ScriptState,
    script_rx: Option<std::sync::mpsc::Receiver<ScriptState>>,
    scripts_cat: usize,

    confirm_delete: Option<Vec<PathBuf>>,

    intro: Option<Lupa>,
    bd: Backdrop,
    notes: Notifier,
    pending: Vec<(Level, String, String)>,

    installed: HashMap<String, String>,
    latest: HashMap<String, String>,
    updates: Vec<String>,
    check_rx: Option<std::sync::mpsc::Receiver<(String, Option<String>)>>,
    check_done: usize,
    check_total: usize,
}

enum Ent<'a> {
    Tool(&'a catalog::Tool),
    Script(&'a Script),
}

impl Ent<'_> {
    fn name(&self) -> &str {
        match self {
            Ent::Tool(t) => t.name,
            Ent::Script(s) => &s.name,
        }
    }
    fn desc(&self) -> &str {
        match self {
            Ent::Tool(t) => t.desc,
            Ent::Script(s) => &s.desc,
        }
    }
}

fn key(c: &Cat, t: &catalog::Tool) -> String {
    format!("{}\u{1}{}", c.name, t.name)
}

impl App {
    pub fn new(ctx: &egui::Context) -> Self {
        let cats = catalog::categories();

        let mut watch: Vec<(String, String, bool)> = Vec::new();
        for c in &cats {
            for t in c.tools {
                if let Some((repo, raw)) = catalog::watched_repo(&t.src) {
                    watch.push((key(c, t), repo, raw));
                }
            }
        }
        let check_total = watch.len();
        let check_rx = (!watch.is_empty()).then(|| updates::spawn_check(watch));

        let scripts_cat = cats.iter().position(|c| c.name == "Scripts").unwrap_or(usize::MAX);
        Self {
            cats,
            eng: Engine::new(),
            jobs: HashMap::new(),
            sel: 0,
            search: String::new(),
            root: pick_root(),
            snow: th::Snow::new(90),
            t0: std::time::Instant::now(),
            last: 0.0,
            focus_search: false,
            scripts: ScriptState::Loading,
            script_rx: Some(scripts::spawn()),
            confirm_delete: None,
            intro: (!std::env::args().any(|a| a == "--no-intro")).then(Lupa::new),
            bd: Backdrop::load(ctx),
            notes: Notifier::new(),
            pending: Vec::new(),
            installed: updates::load(),
            latest: HashMap::new(),
            updates: Vec::new(),
            check_rx,
            check_done: 0,
            check_total,
            scripts_cat,
        }
    }

    fn ents(&self, ci: usize) -> Vec<Ent<'_>> {
        if ci == self.scripts_cat {
            return match &self.scripts {
                ScriptState::Ready(v) => v.iter().map(Ent::Script).collect(),
                _ => Vec::new(),
            };
        }
        self.cats[ci].tools.iter().map(Ent::Tool).collect()
    }

    fn dest(&self, c: &Cat, _t: &catalog::Tool) -> PathBuf {
        self.root.join(c.folder)
    }

    fn upd_text(&self, k: &str) -> Option<String> {
        let old = self.installed.get(k)?;
        let new = self.latest.get(k)?;
        (old != new).then(|| format!("{old} -> {new}"))
    }

    fn upd_count(&self, ci: usize) -> usize {
        if ci == self.scripts_cat {
            return 0;
        }
        let c = &self.cats[ci];
        c.tools.iter().filter(|t| self.upd_text(&key(c, t)).is_some()).count()
    }

    fn run_script(&mut self, idx: usize) {
        let ScriptState::Ready(v) = &self.scripts else { return };
        let Some(sc) = v.get(idx) else { return };
        let (key, name, url) = (sc.key(), sc.name.clone(), sc.url.clone());

        let cwd = self.root.clone();
        let _ = std::fs::create_dir_all(&cwd);

        net::run_remote(&url, &cwd);
        self.jobs.insert(
            key,
            Job {
                phase: Phase::Done,
                got: 0,
                total: 0,
                note: "running from GitHub".into(),
            },
        );
        self.pending.push((Level::Ok, name, "script started from GitHub".into()));
    }

    fn queue(&mut self, ci: usize, ti: usize) {
        self.queue_run(ci, ti, false)
    }

    fn queue_run(&mut self, ci: usize, ti: usize, run_after: bool) {
        if ci == self.scripts_cat {
            self.run_script(ti);
            return;
        }
        let c = &self.cats[ci];
        let t = &c.tools[ti];
        if let Src::Web(u) = t.src {
            net::open(u);
            self.say(format!("opened {}", t.name), th::ACCENT);
            return;
        }
        if matches!(t.src, Src::Soon) {
            self.say(format!("{} is not out yet", t.name), th::TEXT_DIM);
            return;
        }
        let k = key(c, t);
        if matches!(
            self.jobs.get(&k).map(|j| j.phase),
            Some(Phase::Queued | Phase::Resolving | Phase::Downloading | Phase::Extracting)
        ) {
            return;
        }
        let task = Task {
            key: k.clone(),
            name: t.name.to_string(),
            src: t.src,
            dest: self.dest(c, t),
            run_after,
            fd: catalog::wants_fd(c.name, t.name),
            known: self.installed.get(&k).cloned(),
        };
        self.jobs.insert(
            k.clone(),
            Job { phase: Phase::Queued, got: 0, total: 0, note: "waiting".into() },
        );
        self.eng.push(task);
    }

    fn queue_cat(&mut self, ci: usize) {
        if ci == self.scripts_cat {
            self.say("scripts run one at a time — click the one you want".into(), th::WARN);
            return;
        }
        let n = self.cats[ci].tools.len();
        let mut started = 0;
        for ti in 0..n {
            if self.cats[ci].tools[ti].src.downloadable() {
                self.queue(ci, ti);
                started += 1;
            }
        }
        let name = self.cats[ci].name.to_string();
        self.pending.push((Level::Info, format!("{name}: {started} downloads queued"), String::new()));
    }

    fn say(&mut self, msg: String, col: Color32) {
        let lvl = if col == th::OK {
            Level::Ok
        } else if col == th::ERR {
            Level::Err
        } else if col == th::WARN {
            Level::Warn
        } else {
            Level::Info
        };
        self.pending.push((lvl, msg, String::new()));
    }

    fn now(&self) -> f32 {
        self.t0.elapsed().as_secs_f32()
    }

    fn announce_updates(&mut self) {
        if self.updates.is_empty() {
            return;
        }
        let items: Vec<(String, String, String)> = self
            .updates
            .iter()
            .map(|k| {
                let name = k.split('\u{1}').nth(1).unwrap_or(k).to_string();
                let old = self.installed.get(k).cloned().unwrap_or_default();
                let new = self.latest.get(k).cloned().unwrap_or_default();
                (name, old, new)
            })
            .collect();
        if items.len() <= 3 {
            for (n, o, nw) in items {
                self.pending.push((Level::Update, format!("Update available · {n}"), format!("{o} -> {nw}")));
            }
        } else {
            let names = items.iter().take(4).map(|x| x.0.clone()).collect::<Vec<_>>().join(", ");
            self.pending.push((
                Level::Update,
                format!("{} tool updates available", items.len()),
                format!("{names}…"),
            ));
        }
    }

    fn drain(&mut self) {
        if let Some(rx) = &self.script_rx {
            if let Ok(st) = rx.try_recv() {
                if let ScriptState::Failed(e) = &st {
                    self.pending.push((Level::Err, "Script list failed".into(), e.clone()));
                }
                self.scripts = st;
                self.script_rx = None;
            }
        }

        let got: Vec<(String, Option<String>)> = match &self.check_rx {
            Some(rx) => rx.try_iter().collect(),
            None => Vec::new(),
        };
        for (k, tag) in got {
            self.check_done += 1;
            if let Some(tag) = tag {
                if let Some(old) = self.installed.get(&k) {
                    if *old != tag {
                        self.updates.push(k.clone());
                    }
                }
                self.latest.insert(k, tag);
            }
        }
        if self.check_rx.is_some() && self.check_done >= self.check_total {
            self.check_rx = None;
            self.announce_updates();
        }

        while let Ok(m) = self.eng.rx.try_recv() {
            match m {
                Msg::Phase(k, p, note) => {
                    let name = k.split('\u{1}').nth(1).unwrap_or(&k).to_string();
                    if let Some(j) = self.jobs.get_mut(&k) {
                        j.phase = p;
                        j.note = note.clone();
                        if p == Phase::Failed {
                            self.pending.push((Level::Err, format!("{name} failed"), note));
                        } else if p == Phase::Done {
                            self.pending.push((Level::Ok, format!("{name} ready"), note));
                        }
                    }
                }
                Msg::Bytes(k, got, total) => {
                    if let Some(j) = self.jobs.get_mut(&k) {
                        j.got = got;
                        j.total = total;
                        j.phase = Phase::Downloading;
                    }
                }
                Msg::Version(k, tag) => {
                    self.installed.insert(k.clone(), tag.clone());
                    self.latest.insert(k.clone(), tag);
                    self.updates.retain(|u| *u != k);
                    updates::save(&self.installed);
                }
                Msg::Notice(l, title, body) => self.pending.push((l, title, body)),
            }
        }
        self.eng.pump();
    }

    fn visible(&self) -> Vec<(usize, Vec<usize>)> {
        let q = self.search.trim().to_ascii_lowercase();
        if q.is_empty() {
            return vec![(self.sel, (0..self.ents(self.sel).len()).collect())];
        }
        let terms: Vec<&str> = q.split_whitespace().collect();
        let mut out = Vec::new();
        for ci in 0..self.cats.len() {
            let cname = self.cats[ci].name;
            let hits: Vec<usize> = self
                .ents(ci)
                .iter()
                .enumerate()
                .filter(|(_, e)| {
                    let hay = format!("{} {} {}", e.name(), e.desc(), cname).to_ascii_lowercase();
                    terms.iter().all(|w| hay.contains(w))
                })
                .map(|(i, _)| i)
                .collect();
            if !hits.is_empty() {
                out.push((ci, hits));
            }
        }
        out
    }
}

fn ss_folders(root: &Path) -> Vec<PathBuf> {
    let Some(base) = root.parent() else { return Vec::new() };
    let mut v: Vec<(u32, PathBuf)> = Vec::new();
    let Ok(rd) = std::fs::read_dir(base) else { return Vec::new() };
    for e in rd.flatten() {
        if !e.path().is_dir() {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        let Some(num) = name.strip_prefix("SSA").or_else(|| name.strip_prefix("ssa")) else {
            continue;
        };
        if let Ok(n) = num.parse::<u32>() {
            v.push((n, e.path()));
        }
    }
    v.sort_by_key(|(n, _)| *n);
    v.into_iter().map(|(_, p)| p).collect()
}

fn count_files(d: &Path) -> usize {
    let Ok(rd) = std::fs::read_dir(d) else { return 0 };
    rd.flatten()
        .map(|e| {
            let p = e.path();
            if p.is_dir() { count_files(&p) } else { 1 }
        })
        .sum()
}

fn pick_root() -> PathBuf {
    let base = if cfg!(windows) {
        PathBuf::from("C:\\")
    } else {
        dirs_home()
    };
    for n in 1..1000 {
        let p = base.join(format!("SSA{n}"));
        if !p.exists() {
            return p;
        }
        let empty = std::fs::read_dir(&p)
            .map(|mut d| d.next().is_none())
            .unwrap_or(false);
        if empty {
            return p;
        }
    }
    base.join("SSA1")
}

fn dirs_home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        self.drain();
        let t = self.now();
        let dt = (t - self.last).clamp(0.0, 0.1);
        self.last = t;
        let full = ctx.screen_rect();

        if self.intro.is_some() {
            ctx.request_repaint();
            let skip = ctx.input(|i| {
                i.pointer.any_click() || i.events.iter().any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))
            });
            let mut over = skip;
            let bgp = ctx.layer_painter(egui::LayerId::background());
            self.bd.paint_bg(&bgp, full, 0);
            egui::CentralPanel::default()
                .frame(egui::Frame::none())
                .show(ctx, |ui| {
                    let r = ui.max_rect();
                    if let Some(b) = self.intro.as_mut() {
                        over |= b.show(ui, r, t);
                    }
                });
            if over || t >= lupa::DURATION {
                self.intro = None;

                self.t0 = std::time::Instant::now();
                self.last = 0.0;
            }
            return;
        }

        let busy = self.eng.running.load(Ordering::SeqCst) > 0;
        let _ = busy;
        ctx.request_repaint_after(std::time::Duration::from_millis(16));

        if ctx.input(|i| i.key_pressed(egui::Key::F) && i.modifiers.ctrl) {
            self.focus_search = true;
        }

        let items = std::mem::take(&mut self.pending);
        for (lvl, title, body) in items {
            self.notes.push(ctx, lvl, title, body);
        }

        self.snow.step(dt);
        let bgp = ctx.layer_painter(egui::LayerId::background());
        self.bd.paint_bg(&bgp, full, 8);
        self.snow.draw(&bgp, full, t);

        let (w, h) = (full.width(), full.height());
        let hdr_g = Rect::from_min_max(
            full.min + Vec2::new(M, M),
            Pos2::new(full.left() + w - M, full.top() + HDR_H - M),
        );
        let sb_g = Rect::from_min_max(
            Pos2::new(full.left() + M, full.top() + HDR_H),
            Pos2::new(full.left() + SB_W - M, full.top() + h - M),
        );
        let st_g = Rect::from_min_max(
            Pos2::new(full.left() + SB_W, full.top() + h - ST_H + 2.0),
            Pos2::new(full.left() + w - M, full.top() + h - M),
        );
        self.bd.glass(&bgp, full, hdr_g, 18.0, th::glass_dark(96), th::glass_edge(70));
        self.bd.glass(&bgp, full, sb_g, 18.0, th::glass_dark(96), th::glass_edge(70));
        self.bd.glass(&bgp, full, st_g, 14.0, th::glass_dark(96), th::glass_edge(60));

        self.header(ctx, t);
        self.sidebar(ctx, t);
        self.status(ctx);
        self.body(ctx, t, full);
        self.confirm(ctx);

        self.notes.show(ctx, &self.bd);
    }
}

impl App {
    fn header(&mut self, ctx: &egui::Context, t: f32) {
        egui::TopBottomPanel::top("hd")
            .exact_height(HDR_H)
            .frame(egui::Frame::none().inner_margin(egui::Margin {
                left: 30.0,
                right: 30.0,
                top: M,
                bottom: M,
            }))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (rc, _) = ui.allocate_exact_size(Vec2::splat(50.0), Sense::hover());
                    self.bd.lupa_logo(ui.painter(), rc.center(), 46.0, t);
                    ui.add_space(6.0);
                    let title = ui.label(
                        egui::RichText::new("SSA Downloader")
                            .size(22.0)
                            .family(th::bold())
                            .color(th::TEXT),
                    );
                    let tf = egui::FontId::new(22.0, th::bold());
                    let hat_pos = ui.fonts(|fo| {
                        let galley = fo.layout_no_wrap("SSA Downloader".into(), tf, th::TEXT);
                        galley.rows.iter().flat_map(|r| r.glyphs.iter()).find(|g| g.chr == 'A').map(|a| {
                            let ink = egui::Rect::from_min_size(a.pos + a.uv_rect.offset, a.uv_rect.size);
                            title.rect.left_top() + Vec2::new(ink.right(), ink.top())
                        })
                    });
                    let hat_slot = ui.painter().add(egui::Shape::Noop);
                    let hat_base =
                        hat_pos.unwrap_or(Pos2::new(title.rect.left() + 40.0, title.rect.top() + 4.0));
                    ui.painter().set(hat_slot, egui::Shape::Vec(icons::santa_hat(hat_base, 16.0, 0.42)));
                    ui.label(egui::RichText::new("v1.0.1").size(10.5).color(th::TEXT_FAINT));

                    ui.add_space(20.0);

                    let gap = ui.spacing().item_spacing.x;
                    let btns = [
                        ("Open folder", BtnIcon::Folder),
                        ("Download all", BtnIcon::Download),
                        ("Delete all", BtnIcon::Trash),
                        ("Change root", BtnIcon::Route),
                    ];
                    let reserved = btns.iter().map(|(s, i)| pill_width(ui, s, *i)).sum::<f32>()
                        + gap * (btns.len() as f32 + 3.0)
                        + 52.0;
                    let w = (ui.available_width() - reserved).clamp(160.0, 440.0);
                    let search_box = egui::Frame::none()
                        .fill(th::glass_dark(90))
                        .rounding(th::r(10.0))
                        .stroke(Stroke::new(
                            1.0_f32,
                            if self.search.is_empty() { th::glass_edge(55) } else { th::ACCENT_DIM },
                        ))
                        .inner_margin(egui::Margin::symmetric(10.0, 7.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                search_icon(ui, if self.search.is_empty() { th::TEXT_FAINT } else { th::ACCENT });
                                let r = ui.add(
                                    egui::TextEdit::singleline(&mut self.search)
                                        .desired_width(w)
                                        .frame(false)
                                        .hint_text("search every tool…  (ctrl+F)"),
                                );
                                if self.focus_search {
                                    r.request_focus();
                                    self.focus_search = false;
                                }
                                if !self.search.is_empty() && clear_btn(ui) {
                                    self.search.clear();
                                }
                            });
                        });
                    let sr = search_box.response.rect;
                    ui.painter().add(egui::Shape::Vec(icons::santa_hat(sr.right_top(), 14.0, 0.42)));

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if pill(ui, "Open folder", th::glass_dark(110), th::TEXT, BtnIcon::Folder).clicked() {
                            let _ = std::fs::create_dir_all(&self.root);
                            net::open(&self.root.to_string_lossy());
                        }
                        if pill(ui, "Download all", th::ACCENT_DEEP, Color32::from_rgb(0x10, 0x1C, 0x26), BtnIcon::Download).clicked() {
                            let n = self.cats.len();
                            for ci in 0..n {
                                if !self.cats[ci].folder.is_empty() {
                                    let tn = self.cats[ci].tools.len();
                                    for ti in 0..tn {
                                        if self.cats[ci].tools[ti].src.downloadable() {
                                            self.queue(ci, ti);
                                        }
                                    }
                                }
                            }
                            self.pending.push((
                                Level::Info,
                                "Everything queued".into(),
                                "this will take a while".into(),
                            ));
                        }
                        if pill(ui, "Delete all", th::glass_dark(110), th::ERR, BtnIcon::Trash).clicked() {
                            let found = ss_folders(&self.root);
                            if found.is_empty() {
                                self.say("nothing downloaded yet".into(), th::TEXT_DIM);
                            } else {
                                self.confirm_delete = Some(found);
                            }
                        }
                        if pill(ui, "Change root", th::glass_dark(110), th::TEXT_DIM, BtnIcon::Route).clicked() {
                            if let Some(p) = rfd::FileDialog::new()
                                .set_title("Pick where tools get saved")
                                .set_directory(&self.root)
                                .pick_folder()
                            {
                                self.root = p;
                            }
                        }
                    });
                });
            });
    }

    fn sidebar(&mut self, ctx: &egui::Context, t: f32) {
        egui::SidePanel::left("sb")
            .exact_width(SB_W)
            .resizable(false)
            .frame(egui::Frame::none().inner_margin(egui::Margin {
                left: M + 10.0,
                right: M + 10.0,
                top: 16.0,
                bottom: M + 12.0,
            }))
            .show(ctx, |ui| {
                let inner = ui.max_rect();
                let btn_h = 40.0;

                ui.label(
                    egui::RichText::new("CATEGORIES")
                        .size(9.5)
                        .color(th::TEXT_FAINT)
                        .strong(),
                );
                ui.add_space(8.0);

                let list_h = (inner.height() - 24.0 - btn_h - 12.0).max(120.0);
                egui::ScrollArea::vertical().max_height(list_h).show(ui, |ui| {
                    for i in 0..self.cats.len() {
                        let active = self.sel == i && self.search.is_empty();
                        let name = self.cats[i].name;
                        let n = self.ents(i).len();
                        let upd = self.upd_count(i);

                        let (rect, resp) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 40.0),
                            Sense::click(),
                        );
                        let p = ui.painter();
                        if active {
                            p.rect_filled(rect, th::r(11.0), Color32::from_rgba_unmultiplied(0x7A, 0xAA, 0xCE, 78));
                            p.rect_stroke(rect, th::r(11.0), Stroke::new(1.0_f32, th::ACCENT));
                            p.rect_filled(
                                Rect::from_min_size(
                                    rect.left_top() + Vec2::new(0.0, 9.0),
                                    Vec2::new(3.0, rect.height() - 18.0),
                                ),
                                th::r(2.0),
                                th::ACCENT,
                            );
                        } else if resp.hovered() {
                            p.rect_filled(rect, th::r(11.0), Color32::from_rgba_unmultiplied(0x7A, 0xAA, 0xCE, 34));
                        }

                        let ir = Rect::from_center_size(
                            rect.left_center() + Vec2::new(24.0, 0.0),
                            Vec2::splat(26.0),
                        );
                        if let Some(id) = self.bd.cat_icon(name) {
                            let tint = if active || resp.hovered() {
                                Color32::WHITE
                            } else {
                                Color32::WHITE.linear_multiply(0.86)
                            };
                            self.bd.icon_rounded(p, id, ir, 6.0, tint);
                        }
                        p.text(
                            rect.left_center() + Vec2::new(46.0, 0.0),
                            egui::Align2::LEFT_CENTER,
                            name,
                            egui::FontId::new(13.5, if active { th::bold() } else { egui::FontFamily::Proportional }),
                            th::TEXT,
                        );
                        p.text(
                            rect.right_center() - Vec2::new(10.0, 0.0),
                            egui::Align2::RIGHT_CENTER,
                            n.to_string(),
                            egui::FontId::proportional(11.0),
                            if active { th::TEXT } else { th::TEXT_FAINT },
                        );
                        if upd > 0 {
                            p.circle_filled(rect.right_center() - Vec2::new(34.0, 0.0), 3.5, th::ACCENT);
                        }
                        if resp.clicked() {
                            self.sel = i;
                            self.search.clear();
                        }
                        ui.add_space(3.0);
                    }
                });

                let top = ui.cursor().top() + 8.0;
                let bottom = inner.bottom() - btn_h - 12.0;
                if bottom - top >= 78.0 {
                    let area = Rect::from_min_max(Pos2::new(inner.left(), top), Pos2::new(inner.right(), bottom));
                    santa::draw(ui.painter(), area, t);
                }

                let br = Rect::from_min_max(
                    Pos2::new(inner.left(), inner.bottom() - btn_h),
                    inner.right_bottom(),
                );
                let resp = ui.interact(br, egui::Id::new("discord-btn"), Sense::click());
                let k = ui.ctx().animate_bool_with_time(egui::Id::new("dc_hover"), resp.hovered(), 0.17);
                const BLURPLE: Color32 = Color32::from_rgb(0x58, 0x65, 0xF2);
                const BLURPLE_HI: Color32 = Color32::from_rgb(0x6D, 0x79, 0xF6);
                let bg = th::mix(BLURPLE, BLURPLE_HI, k);
                let p = ui.painter();
                p.rect_filled(br, th::r(12.0), bg);
                p.rect_stroke(br, th::r(12.0), Stroke::new(1.0_f32, th::glass_edge(90)));
                let gal = p.layout_no_wrap(
                    DISCORD_LABEL.to_string(),
                    egui::FontId::new(12.5, th::bold()),
                    Color32::WHITE,
                );
                let total = 20.0 + 9.0 + gal.size().x;
                let x0 = br.center().x - total * 0.5;
                let mark = Rect::from_min_size(Pos2::new(x0, br.center().y - 10.0), Vec2::splat(20.0));
                crate::discord::draw(p, mark, Color32::WHITE, bg);
                p.galley(Pos2::new(x0 + 29.0, br.center().y - gal.size().y * 0.5), gal, Color32::WHITE);
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    net::open(DISCORD_URL);
                }
                resp.on_hover_text(DISCORD_URL);
            });
    }

    fn status(&mut self, ctx: &egui::Context) {
        let run = self.eng.running.load(Ordering::SeqCst);
        let waiting = self.eng.queue.lock().unwrap().len();
        let bytes = self.eng.done_bytes.load(Ordering::Relaxed);
        let done = self.jobs.values().filter(|j| j.phase == Phase::Done).count();
        let fail = self.jobs.values().filter(|j| j.phase == Phase::Failed).count();
        let n_upd = self.updates.len();
        let checking = self.check_rx.is_some();

        egui::TopBottomPanel::bottom("st")
            .exact_height(ST_H)
            .frame(egui::Frame::none().inner_margin(egui::Margin {
                left: 24.0,
                right: M + 14.0,
                top: 2.0,
                bottom: M + 2.0,
            }))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (dot, msg) = if run > 0 {
                        (th::ACCENT, format!("{run} downloading · {waiting} queued"))
                    } else if waiting > 0 {
                        (th::WARN, format!("{waiting} queued"))
                    } else {
                        (th::OK, "idle".to_string())
                    };
                    let (rc, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(rc.center(), 3.5, dot);
                    ui.label(egui::RichText::new(msg).size(11.0).color(th::TEXT_DIM));
                    sep(ui);
                    ui.label(
                        egui::RichText::new(format!("{done} done"))
                            .size(11.0)
                            .color(if done > 0 { th::OK } else { th::TEXT_FAINT }),
                    );
                    if fail > 0 {
                        sep(ui);
                        ui.label(egui::RichText::new(format!("{fail} failed")).size(11.0).color(th::ERR));
                    }
                    if bytes > 0 {
                        sep(ui);
                        ui.label(egui::RichText::new(net::human(bytes)).size(11.0).color(th::TEXT_FAINT));
                    }
                    if n_upd > 0 {
                        sep(ui);
                        ui.label(
                            egui::RichText::new(format!("{n_upd} update(s) available"))
                                .size(11.0)
                                .color(th::ACCENT),
                        );
                    } else if checking {
                        sep(ui);
                        ui.label(
                            egui::RichText::new(format!(
                                "checking updates {}/{}",
                                self.check_done.min(self.check_total),
                                self.check_total
                            ))
                            .size(11.0)
                            .color(th::TEXT_FAINT),
                        );
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(self.root.to_string_lossy())
                                .size(11.0)
                                .color(th::TEXT_DIM),
                        );
                        ui.label(egui::RichText::new("saving to").size(11.0).color(th::TEXT_FAINT));
                    });
                });
            });
    }

    fn body(&mut self, ctx: &egui::Context, t: f32, full: Rect) {
        let groups = self.visible();
        let searching = !self.search.trim().is_empty();

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(8.0);

                        if groups.is_empty() {
                            ui.add_space(70.0);
                            ui.vertical_centered(|ui| {
                                let (rc, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                                self.bd.lupa_logo(ui.painter(), rc.center(), 60.0, t);
                                ui.add_space(6.0);
                                ui.label(
                                    egui::RichText::new("nothing matches that")
                                        .size(14.0)
                                        .color(th::TEXT_DIM),
                                );
                            });
                            return;
                        }

                        let mut clicked: Option<(usize, usize)> = None;
                        let mut cat_all: Option<usize> = None;
                        let mut retry_scripts = false;

                        for (gi, (ci, tools)) in groups.iter().enumerate() {
                            let c = &self.cats[*ci];
                            if gi > 0 {
                                ui.add_space(22.0);
                            }

                            ui.horizontal(|ui| {
                                ui.add_space(14.0);
                                if let Some(id) = self.bd.cat_icon(c.name) {
                                    let (sr, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                                    self.bd.icon_rounded(ui.painter(), id, sr, 8.0, Color32::WHITE);
                                }
                                ui.label(egui::RichText::new(c.name).size(17.0).strong().color(th::TEXT));
                                ui.label(
                                    egui::RichText::new(format!("{}", tools.len()))
                                        .size(11.0)
                                        .color(th::ACCENT),
                                );
                                if !searching && !c.folder.is_empty() && *ci != self.scripts_cat {
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.add_space(20.0);
                                        if pill(ui, "Get all", th::glass_dark(110), th::ACCENT, BtnIcon::Download).clicked() {
                                            cat_all = Some(*ci);
                                        }
                                    });
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.add_space(14.0);
                                ui.label(egui::RichText::new(c.blurb).size(11.0).color(th::TEXT_DIM));
                            });
                            ui.add_space(12.0);

                            if *ci == self.scripts_cat && tools.is_empty() {
                                ui.horizontal(|ui| {
                                    ui.add_space(14.0);
                                    match &self.scripts {
                                        ScriptState::Loading => {
                                            spinner(ui, t);
                                            ui.label(
                                                egui::RichText::new("fetching the script list…")
                                                    .size(12.0)
                                                    .color(th::TEXT_DIM),
                                            );
                                        }
                                        ScriptState::Failed(e) => {
                                            ui.label(
                                                egui::RichText::new(format!("couldn't load: {e}"))
                                                    .size(12.0)
                                                    .color(th::ERR),
                                            );
                                            if pill(ui, "Retry", th::glass_dark(110), th::ACCENT, BtnIcon::None).clicked() {
                                                retry_scripts = true;
                                            }
                                        }
                                        ScriptState::Ready(_) => {
                                            ui.label(
                                                egui::RichText::new("no scripts found")
                                                    .size(12.0)
                                                    .color(th::TEXT_DIM),
                                            );
                                        }
                                    }
                                });
                                ui.add_space(14.0);
                                continue;
                            }

                            let avail = ui.available_width() - 40.0;
                            let cols = ((avail / 300.0).floor() as usize).clamp(1, 4);
                            let gap = 12.0;
                            let cw = (avail - gap * (cols as f32 - 1.0)) / cols as f32;

                            for row in tools.chunks(cols) {
                                ui.horizontal(|ui| {
                                    ui.add_space(14.0);
                                    for (n, ti) in row.iter().enumerate() {
                                        if n > 0 {
                                            ui.add_space(gap);
                                        }
                                        let ents = self.ents(*ci);
                                        let Some(e) = ents.get(*ti) else { continue };

                                        let k = match e {
                                            Ent::Tool(tool) => key(&self.cats[*ci], tool),
                                            Ent::Script(sc) => sc.key(),
                                        };
                                        let info = match e {
                                            Ent::Tool(tool) => CardInfo {
                                                id: &k,
                                                name: tool.name,
                                                desc: tool.desc,
                                                badge: tool.src.badge(),
                                                page: tool.src.page(),
                                                soon: matches!(tool.src, Src::Soon),
                                                web: matches!(tool.src, Src::Web(_)),
                                                idle_hint: if catalog::wants_fd(self.cats[*ci].name, tool.name) {
                                                    "click to download · opens with -f / -d"
                                                } else {
                                                    "click to download"
                                                },
                                                upd: self.upd_text(&k),
                                            },
                                            Ent::Script(sc) => CardInfo {
                                                id: &k,
                                                name: &sc.name,
                                                desc: &sc.desc,
                                                badge: sc.label,
                                                page: Some(sc.url.clone()),
                                                soon: false,
                                                web: false,
                                                idle_hint: "click to run from GitHub",
                                                upd: None,
                                            },
                                        };
                                        let job = self.jobs.get(&k);
                                        if card(ui, &self.bd, full, cw, &info, job, t) {
                                            clicked = Some((*ci, *ti));
                                        }
                                    }
                                });
                                ui.add_space(gap);
                            }
                        }

                        if retry_scripts {
                            self.scripts = ScriptState::Loading;
                            self.script_rx = Some(scripts::spawn());
                        }
                        if let Some(ci) = cat_all {
                            self.queue_cat(ci);
                        }
                        if let Some((ci, ti)) = clicked {
                            self.queue_run(ci, ti, true);
                        }
                        ui.add_space(26.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new("SSA Downloader  ·  made for SSA")
                                    .size(10.5)
                                    .color(th::TEXT_DIM),
                            );
                        });
                        ui.add_space(70.0);
                    });
            });
    }

    fn confirm(&mut self, ctx: &egui::Context) {
        let Some(list) = self.confirm_delete.clone() else { return };
        let mut close = false;
        let mut go = false;
        let mut drop_one: Option<PathBuf> = None;

        egui::Area::new("dim".into())
            .fixed_pos(Pos2::ZERO)
            .order(egui::Order::Middle)
            .show(ctx, |ui| {
                let r = ctx.screen_rect();
                ui.painter().rect_filled(r, th::r(0.0), Color32::from_black_alpha(170));
                ui.allocate_rect(r, Sense::click());
            });

        egui::Window::new("delete-all")
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgba_unmultiplied(0x1F, 0x35, 0x47, 242))
                    .stroke(Stroke::new(1.0_f32, th::ERR.linear_multiply(0.7)))
                    .rounding(th::r(16.0))
                    .inner_margin(egui::Margin::symmetric(22.0, 18.0)),
            )
            .show(ctx, |ui| {
                ui.set_max_width(430.0);
                ui.label(
                    egui::RichText::new("Delete everything SSA Downloader downloaded?")
                        .size(15.0)
                        .family(th::bold())
                        .color(th::TEXT),
                );
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("These folders will be removed for good:")
                        .size(11.5)
                        .color(th::TEXT_DIM),
                );
                ui.add_space(6.0);
                egui::ScrollArea::vertical()
                    .max_height(240.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for d in &list {
                            ui.horizontal(|ui| {
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new(d.to_string_lossy().to_string())
                                        .size(11.5)
                                        .color(th::WARN),
                                );
                                ui.label(
                                    egui::RichText::new(format!("({} files)", count_files(d)))
                                        .size(10.5)
                                        .color(th::TEXT_FAINT),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.add_space(2.0);
                                    if trash_btn(ui, d.to_string_lossy().as_ref()) {
                                        drop_one = Some(d.clone());
                                    }
                                });
                            });
                            ui.add_space(3.0);
                        }
                    });
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    let all = if list.len() == 1 { "Delete it" } else { "Delete all of them" };
                    if pill(ui, all, th::ERR.linear_multiply(0.35), Color32::WHITE, BtnIcon::Trash).clicked() {
                        go = true;
                    }
                    if pill(ui, "Cancel", th::glass_dark(130), th::TEXT, BtnIcon::None).clicked() {
                        close = true;
                    }
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("or remove one with its bin icon")
                            .size(10.5)
                            .color(th::TEXT_FAINT),
                    );
                });
            });

        if let Some(d) = drop_one {
            let name = d
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| d.to_string_lossy().to_string());
            match std::fs::remove_dir_all(&d) {
                Ok(()) => self.say(format!("{name} deleted"), th::OK),
                Err(e) => self.say(format!("{name}: {e}"), th::ERR),
            }
            let left: Vec<PathBuf> = list.into_iter().filter(|p| *p != d).collect();
            self.jobs.clear();
            self.root = pick_root();
            self.confirm_delete = if left.is_empty() { None } else { Some(left) };
            return;
        }
        if go {
            let mut gone = 0;
            for d in &list {
                if std::fs::remove_dir_all(d).is_ok() {
                    gone += 1;
                }
            }
            self.jobs.clear();
            self.root = pick_root();
            self.say(format!("{gone} folder(s) deleted"), th::OK);
            close = true;
        }
        if close {
            self.confirm_delete = None;
        }
    }
}

fn search_icon(ui: &mut egui::Ui, col: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
    let c = rect.center() + Vec2::new(-1.5, -1.5);
    let p = ui.painter();
    let st = Stroke::new(1.5_f32, col);
    p.circle_stroke(c, 5.0, st);
    p.line_segment([c + Vec2::new(3.6, 3.6), c + Vec2::new(8.0, 8.0)], st);
}

fn spinner(ui: &mut egui::Ui, t: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
    let c = rect.center();
    let p = ui.painter();
    for i in 0..8 {
        let a = t * 3.0 + i as f32 / 8.0 * std::f32::consts::TAU;
        let fade = 1.0 - i as f32 / 8.0;
        p.circle_filled(
            c + Vec2::new(a.cos(), a.sin()) * 6.0,
            1.7,
            th::ACCENT.linear_multiply(fade * 0.9),
        );
    }
}

fn trash_btn(ui: &mut egui::Ui, id: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(26.0, 22.0), Sense::click());
    let k = ui
        .ctx()
        .animate_bool_with_time(egui::Id::new(("trash", id)), resp.hovered(), 0.12);
    let p = ui.painter();
    if k > 0.0 {
        p.rect_filled(rect, th::r(6.0), th::ERR.linear_multiply(0.18 * k));
    }
    let col = th::mix(th::TEXT_DIM, th::ERR, k);
    let st = Stroke::new(1.3_f32, col);

    let s = 1.0;
    let o = rect.center() - Vec2::new(8.0 * s, 8.0 * s);
    let at = |x: f32, y: f32| Pos2::new(o.x + x * s, o.y + y * s);
    let lift = -1.2 * k;

    p.line_segment([at(6.0, 3.4 + lift), at(6.0, 2.0 + lift)], st);
    p.line_segment([at(6.0, 2.0 + lift), at(10.0, 2.0 + lift)], st);
    p.line_segment([at(10.0, 2.0 + lift), at(10.0, 3.4 + lift)], st);
    p.line_segment([at(2.6, 3.9 + lift), at(13.4, 3.9 + lift)], st);

    p.line_segment([at(3.9, 5.2), at(4.8, 13.8)], st);
    p.line_segment([at(12.1, 5.2), at(11.2, 13.8)], st);
    p.line_segment([at(4.8, 13.8), at(11.2, 13.8)], st);

    p.line_segment([at(6.6, 6.8), at(6.8, 12.2)], st);
    p.line_segment([at(9.4, 6.8), at(9.2, 12.2)], st);

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let hit = resp.clicked();
    resp.on_hover_text("delete just this folder");
    hit
}

fn clear_btn(ui: &mut egui::Ui) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
    let c = rect.center();
    let k = 3.5;
    let col = if resp.hovered() { th::ACCENT } else { th::TEXT_FAINT };
    let p = ui.painter();
    if resp.hovered() {
        p.circle_filled(c, 8.0, th::ACCENT_DEEP.linear_multiply(0.25));
    }
    let st = Stroke::new(1.4_f32, col);
    p.line_segment([c + Vec2::new(-k, -k), c + Vec2::new(k, k)], st);
    p.line_segment([c + Vec2::new(k, -k), c + Vec2::new(-k, k)], st);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn sep(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(1.0, 12.0), Sense::hover());
    ui.painter().rect_filled(r, th::r(0.0), th::glass_edge(60));
}

fn pill_width(ui: &egui::Ui, text: &str, icon: BtnIcon) -> f32 {
    let gal = ui.painter().layout_no_wrap(
        text.to_string(),
        egui::FontId::proportional(12.0),
        Color32::WHITE,
    );
    gal.size().x + 26.0 + if icon == BtnIcon::None { 0.0 } else { 22.0 }
}

fn pill(ui: &mut egui::Ui, text: &str, bg: Color32, fg: Color32, icon: BtnIcon) -> egui::Response {
    let gal = ui.painter().layout_no_wrap(text.to_string(), egui::FontId::proportional(12.0), fg);
    let iw = if icon == BtnIcon::None { 0.0 } else { 22.0 };
    let size = Vec2::new(gal.size().x + 26.0 + iw, 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hov = resp.hovered();
    let p = ui.painter();
    let fill = if hov {
        if bg.a() == 255 { th::mix(bg, Color32::WHITE, 0.22) } else { bg.linear_multiply(1.6) }
    } else {
        bg
    };
    p.rect_filled(rect, th::r(10.0), fill);
    p.rect_stroke(
        rect,
        th::r(10.0),
        Stroke::new(1.0_f32, if hov { th::ACCENT_DIM } else { th::glass_edge(55) }),
    );
    if icon != BtnIcon::None {
        icons::button(p, Pos2::new(rect.left() + 20.0, rect.center().y), icon, fg);
    }
    p.galley(Pos2::new(rect.left() + 13.0 + iw, rect.center().y - gal.size().y * 0.5), gal, fg);
    if hov {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

pub struct CardInfo<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub desc: &'a str,
    pub badge: &'a str,
    pub page: Option<String>,
    pub soon: bool,
    pub web: bool,

    pub idle_hint: &'a str,
    pub upd: Option<String>,
}

fn card(ui: &mut egui::Ui, bd: &Backdrop, full: Rect, w: f32, info: &CardInfo, job: Option<&Job>, t: f32) -> bool {
    let h = 104.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let hov = resp.hovered();

    let k = ui
        .ctx()
        .animate_bool_with_time(egui::Id::new(("cardhover", info.id)), hov, 0.17);
    let phase = job.map(|j| j.phase).unwrap_or(Phase::Idle);
    let p = ui.painter_at(rect.expand(2.0));

    let (accent, label) = match phase {
        Phase::Done => (th::OK, "done"),
        Phase::Failed => (th::ERR, "failed"),
        Phase::Queued => (th::WARN, "queued"),
        Phase::Resolving => (th::ACCENT, "resolving"),
        Phase::Downloading => (th::ACCENT, "downloading"),
        Phase::Extracting => (th::ACCENT, "extracting"),
        Phase::Skipped => (th::TEXT_FAINT, "skipped"),
        Phase::Idle => (th::TEXT_FAINT, ""),
    };
    let soon = info.soon;
    let live = matches!(phase, Phase::Resolving | Phase::Downloading | Phase::Extracting);

    let warm = if soon { k * 0.35 } else { k };
    let tint_a = (92.0 + 56.0 * warm) as u8;
    let edge = if live {
        let b = 0.55 + 0.45 * (t * 3.0).sin();
        th::ACCENT.linear_multiply(b)
    } else if phase == Phase::Done {
        th::OK.linear_multiply(0.55 + 0.45 * warm)
    } else if phase == Phase::Failed {
        th::ERR.linear_multiply(0.6 + 0.4 * warm)
    } else if info.upd.is_some() {
        th::ACCENT.linear_multiply(0.55 + 0.45 * warm)
    } else {
        th::glass_edge((60.0 + 120.0 * warm) as u8)
    };
    bd.glass(&p, full, rect, 13.0, th::glass_dark(tint_a), edge);

    let pad = 14.0;
    let x = rect.left() + pad;
    let mut y = rect.top() + 12.0;

    let title_col = if soon { th::TEXT_FAINT } else { th::mix(th::TEXT_DIM, th::TEXT, warm) };
    let gal = p.layout(
        info.name.to_string(),
        egui::FontId::proportional(14.0),
        title_col,
        w - pad * 2.0 - 76.0,
    );
    p.galley(Pos2::new(x, y), gal, title_col);

    let has_upd = info.upd.is_some();
    let btxt = if has_upd { "UPDATE".to_string() } else { info.badge.to_uppercase() };
    let bgal = p.layout_no_wrap(
        btxt,
        egui::FontId::proportional(9.0),
        if has_upd { Color32::from_rgb(0x10, 0x1C, 0x26) } else if soon { th::TEXT_DIM } else { th::ACCENT },
    );
    let brect = Rect::from_min_size(
        Pos2::new(rect.right() - pad - bgal.size().x - 16.0, y + 1.0),
        Vec2::new(bgal.size().x + 16.0, 17.0),
    );
    if has_upd {
        p.rect_filled(brect, th::r(8.5), th::ACCENT_DEEP);
    } else {
        p.rect_filled(brect, th::r(8.5), Color32::from_rgba_unmultiplied(0x14, 0x22, 0x2D, 150));
        p.rect_stroke(
            brect,
            th::r(8.5),
            Stroke::new(1.0_f32, th::ACCENT_DEEP.linear_multiply(if soon { 0.45 } else { 0.85 })),
        );
    }
    p.galley(
        Pos2::new(brect.left() + 8.0, brect.top() + 3.0),
        bgal,
        th::TEXT,
    );

    y += 24.0;

    let desc_col = th::mix(th::TEXT_DIM, th::TEXT, warm * 0.6);
    let dgal = p.layout(info.desc.to_string(), egui::FontId::proportional(11.5), desc_col, w - pad * 2.0);
    p.galley(Pos2::new(x, y), dgal, desc_col);

    let fy = rect.bottom() - 26.0;
    let bar = Rect::from_min_size(Pos2::new(x, fy), Vec2::new(w - pad * 2.0, 4.0));

    if live {
        let frac = job.and_then(|j| j.frac());
        p.rect_filled(bar, th::r(2.0), th::glass_edge(40));
        match frac {
            Some(f) => {
                p.rect_filled(
                    Rect::from_min_size(bar.min, Vec2::new(bar.width() * f, bar.height())),
                    th::r(2.0),
                    th::ACCENT,
                );
            }
            None => {
                let ww = bar.width() * 0.3;
                let off = ((t * 0.55).fract()) * (bar.width() + ww) - ww;
                let a = bar.left() + off.max(0.0);
                let bx = (bar.left() + off + ww).min(bar.right());
                if bx > a {
                    p.rect_filled(
                        Rect::from_min_max(Pos2::new(a, bar.top()), Pos2::new(bx, bar.bottom())),
                        th::r(2.0),
                        th::ACCENT,
                    );
                }
            }
        }
        let note = job.map(|j| j.note.clone()).unwrap_or_default();
        let pct = job
            .and_then(|j| j.frac())
            .map(|f| format!("{:.0}%", f * 100.0))
            .unwrap_or_else(|| label.to_string());
        p.text(
            Pos2::new(x, fy + 8.0),
            egui::Align2::LEFT_TOP,
            trim(&note, 30),
            egui::FontId::proportional(10.0),
            th::TEXT_DIM,
        );
        p.text(
            Pos2::new(rect.right() - pad, fy + 8.0),
            egui::Align2::RIGHT_TOP,
            pct,
            egui::FontId::proportional(10.0),
            th::ACCENT,
        );
    } else {
        let upd_msg = info.upd.as_ref().map(|u| format!("update {u} — click to get it"));
        let msg = match phase {
            Phase::Done => job.map(|j| j.note.clone()).unwrap_or_else(|| "done".into()),
            Phase::Failed => job.map(|j| j.note.clone()).unwrap_or_else(|| "failed".into()),
            Phase::Queued => "waiting for a slot".into(),
            _ if soon => "coming soon".into(),
            _ if info.web => "opens in your browser".into(),
            _ if upd_msg.is_some() => upd_msg.clone().unwrap_or_default(),
            _ if hov => info.idle_hint.to_string(),
            _ => String::new(),
        };
        let col = match phase {
            Phase::Done => th::OK,
            Phase::Failed => th::ERR,
            Phase::Queued => th::WARN,
            _ if upd_msg.is_some() => th::ACCENT,
            _ if hov => th::ACCENT,
            _ => th::TEXT_FAINT,
        };
        if !msg.is_empty() {
            p.text(
                Pos2::new(x, fy + 2.0),
                egui::Align2::LEFT_TOP,
                trim(&msg, 46),
                egui::FontId::proportional(10.5),
                col,
            );
        }
        if !label.is_empty() && phase != Phase::Idle {
            p.text(
                Pos2::new(rect.right() - pad, fy + 2.0),
                egui::Align2::RIGHT_TOP,
                label,
                egui::FontId::proportional(10.0),
                accent,
            );
        }
    }

    if hov && !soon {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    if resp.clicked() && ui.input(|i| i.modifiers.ctrl) {
        if let Some(u) = &info.page {
            net::open(u);
        }
        return false;
    }
    if let Some(u) = &info.page {
        resp.clone().on_hover_text(u.clone());
    }

    resp.clicked()
}

fn trim(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        s.chars().take(n.saturating_sub(1)).collect::<String>() + "…"
    }
}

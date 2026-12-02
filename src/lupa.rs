use crate::theme as th;
use crate::icons;
use eframe::egui::{self, text::LayoutJob, Align2, Color32, FontId, Pos2, Rect, Shape, TextFormat};

pub const DURATION: f32 = 9.4;
const SHOW_IN: f32 = 1.0;
const GLIDE: f32 = 5.2;
const REVEAL: f32 = 6.3;
const BLOW: f32 = 7.6;
const TYPED: &str = "ssa()";
const TITLE: &str = "S S A   D O W N L O A D E R";
const MESSAGE: &[u8] = b"ssa ";
const RAMP: &[u8] = b".:;=+*xo%#&@";
const GLITCH: &[u8] = b"01<>{}[]#$%&*+=?!/\\|";

const BANDS: [Color32; 8] = [
    Color32::from_rgb(0x35, 0x58, 0x72),
    Color32::from_rgb(0x4B, 0x74, 0x94),
    Color32::from_rgb(0x5F, 0x8D, 0xB1),
    Color32::from_rgb(0x7A, 0xAA, 0xCE),
    Color32::from_rgb(0x8C, 0xC1, 0xEC),
    Color32::from_rgb(0x9C, 0xD5, 0xFF),
    Color32::from_rgb(0xD0, 0xEA, 0xFC),
    Color32::from_rgb(0xF7, 0xF8, 0xF0),
];

const FONT_S: [&str; 7] = [".####", "#....", "#....", ".###.", "....#", "....#", "####."];
const FONT_A: [&str; 7] = [".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"];

struct Rng(u32);
impl Rng {
    fn f(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / 16_777_216.0
    }
}

fn hash(a: u32, b: u32, c: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77) ^ c.wrapping_mul(0xC2B2_AE3D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x >> 8) as f32 / 16_777_216.0
}

fn ss(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

struct Scene {
    c: (f32, f32),
    r_out: f32,
    r_in: f32,
    hd: (f32, f32),
    hlen: f32,
    hw: f32,
    alpha: f32,
    reveal: f32,
    mag: f32,
    lx0: f32,
    ly0: f32,
    unit: f32,
}

#[derive(Clone, Copy)]
struct Cell {
    g: u8,
    band: i8,
}

impl Default for Cell {
    fn default() -> Self {
        Self { g: b' ', band: -1 }
    }
}

pub struct Lupa {
    rng: Rng,
    cols: usize,
    rows: usize,
    cells: Vec<Cell>,
}

fn shade(n: (f32, f32, f32), stripe: bool) -> (u8, i32) {
    const L: (f32, f32, f32) = (-0.45, -0.55, 0.70);
    let d = (n.0 * L.0 + n.1 * L.1 + n.2 * L.2).clamp(0.0, 1.0);
    let lum = 0.18 + 0.82 * d;
    let band = ((lum * 6.0) as i32).clamp(0, 6);
    if lum > 0.93 {
        return (b'@', 7);
    }
    if stripe {
        return (if lum < 0.5 { b'/' } else { b'=' }, band);
    }
    if lum < 0.40 {
        return (b'/', band);
    }
    let nr = RAMP.len() - 1;
    (RAMP[((lum * nr as f32) as usize).min(nr)], band)
}

fn body(sc: &Scene, px: f32, py: f32) -> Option<(u8, i32)> {
    let (dx, dy) = (px - sc.c.0, py - sc.c.1);
    let r = (dx * dx + dy * dy).sqrt();

    if r <= sc.r_out && r >= sc.r_in {
        let q = (r - sc.r_in) / (sc.r_out - sc.r_in).max(1.0);
        let a = dy.atan2(dx);
        let nr = (q - 0.5) * 2.0;
        let nz = (1.0 - nr * nr).max(0.0).sqrt();
        return Some(shade((a.cos() * nr, a.sin() * nr, nz), false));
    }

    let (hx, hy) = sc.hd;
    let along = dx * hx + dy * hy - sc.r_out * 0.92;
    let across = -dx * hy + dy * hx;
    if along >= 0.0 && along <= sc.hlen && across.abs() <= sc.hw {
        let cap = sc.hlen - sc.hw;
        if along > cap && (along - cap).powi(2) + across * across > sc.hw * sc.hw {
            return None;
        }
        let nr = across / sc.hw;
        let nz = (1.0 - nr * nr).max(0.0).sqrt();
        let n = (-hy * nr, hx * nr, nz);
        let stripe = along > sc.hlen * 0.32 && ((along / (sc.hw * 0.9)) as i32) % 2 == 0;
        return Some(shade(n, stripe));
    }
    None
}

fn letter(sc: &Scene, px: f32, py: f32) -> Option<f32> {
    let bx = (px - sc.lx0) / sc.unit;
    let by = (py - sc.ly0) / sc.unit;
    if bx < 0.0 || by < 0.0 || by >= 7.0 || bx >= 17.0 {
        return None;
    }
    let col = bx as usize;
    let row = by as usize;
    let (li, lc) = (col / 6, col % 6);
    if lc >= 5 {
        return None;
    }
    let glyph = if li == 2 { &FONT_A } else { &FONT_S };
    if glyph[row].as_bytes()[lc] != b'#' {
        return None;
    }
    let (fx, fy) = (bx.fract(), by.fract());
    let e = fx.min(1.0 - fx).min(fy.min(1.0 - fy));
    Some(ss(0.0, 0.28, e))
}

impl Lupa {
    pub fn new() -> Self {
        Self { rng: Rng(0x5EED_1234), cols: 0, rows: 0, cells: Vec::new() }
    }

    fn scene(&self, t: f32, w: f32, h: f32) -> Scene {
        let s = h.min(w * 0.55);
        let r_out = s * 0.20;
        let r_in = r_out * 0.78;
        let mid = (w * 0.5, h * 0.46);

        let k = t - SHOW_IN;
        let sweep = (
            w * 0.5 + w * 0.27 * (0.9 * k + 0.4).sin(),
            h * 0.46 + h * 0.17 * (1.35 * k).sin(),
        );
        let g = ss(GLIDE, GLIDE + 1.1, t);
        let c = (sweep.0 + (mid.0 - sweep.0) * g, sweep.1 + (mid.1 - sweep.1) * g);

        let open = ss(REVEAL, BLOW + 0.2, t);
        let diag = (w * w + h * h).sqrt();
        let reveal = if open > 0.0 { r_in + open * diag } else { 0.0 };
        let alpha = ss(SHOW_IN, SHOW_IN + 0.6, t) * (1.0 - ss(REVEAL + 0.4, BLOW, t));

        let unit = (w * 0.62 / 17.0).min(h * 0.56 / 7.0);
        let inv = std::f32::consts::FRAC_1_SQRT_2;
        Scene {
            c,
            r_out,
            r_in,
            hd: (inv, inv),
            hlen: r_out * 1.35,
            hw: r_out * 0.17,
            alpha,
            reveal,
            mag: 1.0 + 0.6 * (1.0 - open),
            lx0: mid.0 - 8.5 * unit,
            ly0: mid.1 - 3.5 * unit,
            unit,
        }
    }

    fn cell(&mut self, sc: &Scene, t: f32, cx: usize, ry: usize, px: f32, py: f32, snow: &[i32]) -> Cell {
        if sc.alpha > 0.01 {
            if let Some((g, band)) = body(sc, px, py) {
                if sc.alpha >= 0.99 || hash(cx as u32, ry as u32, 3) < sc.alpha {
                    let g = if t < 2.2 && self.rng.f() < 0.10 {
                        GLITCH[(self.rng.f() * GLITCH.len() as f32) as usize % GLITCH.len()]
                    } else {
                        g
                    };
                    return Cell { g, band: band as i8 };
                }
            }
        }

        let (dx, dy) = (px - sc.c.0, py - sc.c.1);
        let r = (dx * dx + dy * dy).sqrt();
        let in_lens = sc.alpha > 0.05 && r < sc.r_in;
        let in_rev = r < sc.reveal;
        if in_lens || in_rev {
            let m = if in_lens { sc.mag } else { 1.0 };
            let (qx, qy) = (sc.c.0 + dx / m, sc.c.1 + dy / m);
            if let Some(e) = letter(sc, qx, qy) {
                let lum = 0.50 + 0.50 * e;
                let sheen = if t > BLOW { 0.5 + 0.5 * (px * 0.011 - t * 2.6).sin() } else { 0.0 };
                let l2 = (lum * 0.8 + sheen * 0.2).clamp(0.0, 1.0);
                let g = if l2 > 0.82 {
                    let m = MESSAGE[(cx + ry * 3) % MESSAGE.len()];
                    if m == b' ' { b'@' } else { m }
                } else {
                    let nr = RAMP.len() - 1;
                    RAMP[((l2 * nr as f32) as usize).min(nr)]
                };
                let band = ((2.0 + l2 * 4.0 + sheen * 1.2) as i32).clamp(0, 7);
                return Cell { g, band: band as i8 };
            }
            if in_lens {
                let a = dy.atan2(dx);
                let q = r / sc.r_in.max(1.0);
                if (-2.62..=-1.78).contains(&a) && (0.70..=0.80).contains(&q) {
                    return Cell { g: b'(', band: 7 };
                }
            }
            if hash(cx as u32, ry as u32, 9) < 0.16 {
                return Cell { g: b'.', band: 1 };
            }
            return Cell::default();
        }

        if t > 0.25 {
            if snow[cx] == ry as i32 {
                return if hash(cx as u32, 13, 5) < 0.35 {
                    Cell { g: b'*', band: 4 }
                } else {
                    Cell { g: b'.', band: 3 }
                };
            }
            let tick = (t * 5.0) as u32;
            if hash(cx as u32 * 7919 + ry as u32, tick, 17) < 0.03 {
                let g = GLITCH[(self.rng.f() * GLITCH.len() as f32) as usize % GLITCH.len()];
                return Cell { g, band: 0 };
            }
        }
        Cell::default()
    }

    fn build(&mut self, t: f32, w: f32, h: f32, cw: f32, ch: f32) {
        let sc = self.scene(t, w, h);
        let (cols, rows) = (self.cols, self.rows);

        let mut snow = vec![-1i32; cols];
        for (cx, s) in snow.iter_mut().enumerate() {
            let hh = hash(cx as u32, 11, 5);
            if hh < 0.32 {
                let speed = 1.5 + hh * 22.0;
                let off = hash(cx as u32, 12, 5) * rows as f32;
                *s = ((off + t * speed) % rows as f32) as i32;
            }
        }

        for ry in 0..rows {
            for cx in 0..cols {
                let px = (cx as f32 + 0.5) * cw;
                let py = (ry as f32 + 0.5) * ch;
                let c = self.cell(&sc, t, cx, ry, px, py, &snow);
                self.cells[ry * cols + cx] = c;
            }
        }
    }

    pub fn bench(&mut self, cols: usize, rows: usize, iters: usize) -> f32 {
        self.cols = cols;
        self.rows = rows;
        self.cells = vec![Cell::default(); cols * rows];
        let start = std::time::Instant::now();
        for i in 0..iters {
            let t = 1.0 + (i % 80) as f32 * 0.1;
            self.build(t, 1240.0, 820.0, 8.6, 20.0);
        }
        start.elapsed().as_secs_f32() * 1000.0 / iters as f32
    }

    pub fn show(&mut self, ui: &mut egui::Ui, rect: Rect, t: f32) -> bool {
        const TARGET_COLS: f32 = 142.0;
        let mut size = (rect.width() / TARGET_COLS / 0.62).clamp(8.0, 22.0);
        let mut font = FontId::monospace(size);
        let mut cw = ui.fonts(|f| f.glyph_width(&font, 'M')).max(1.0);

        size = (size * (rect.width() / TARGET_COLS) / cw).clamp(8.0, 22.0);
        font = FontId::monospace(size);
        let (cwm, ch) = ui.fonts(|f| (f.glyph_width(&font, 'M').max(1.0), f.row_height(&font).max(1.0)));
        cw = cwm;
        let cols = ((rect.width() / cw) as usize).clamp(20, 200);
        let rows = ((rect.height() / ch) as usize).clamp(12, 90);
        if cols != self.cols || rows != self.rows {
            self.cols = cols;
            self.rows = rows;
            self.cells = vec![Cell::default(); cols * rows];
        }

        let p = ui.painter_at(rect);
        p.rect_filled(rect, th::r(0.0), Color32::from_rgba_unmultiplied(8, 16, 24, 205));
        self.build(t, rect.width(), rect.height(), cw, ch);

        for ry in 0..rows {
            let base = ry * cols;
            if !self.cells[base..base + cols].iter().any(|c| c.band >= 0) {
                continue;
            }
            let mut job = LayoutJob::default();
            let mut run = String::new();
            let mut run_band: i32 = -1;
            for cx in 0..cols {
                let c = self.cells[base + cx];
                let (g, band) = if c.band < 0 { (b' ', -1) } else { (c.g, c.band as i32) };
                if band != run_band && !run.is_empty() {
                    push_run(&mut job, &run, run_band, &font);
                    run.clear();
                }
                run_band = band;
                run.push(g as char);
            }
            if !run.is_empty() {
                push_run(&mut job, &run, run_band, &font);
            }
            let galley = ui.fonts(|f| f.layout_job(job));
            p.galley(Pos2::new(rect.left(), rect.top() + ry as f32 * ch), galley, Color32::WHITE);
        }

        self.overlay(&p, rect, t);
        t >= DURATION
    }

    fn overlay(&mut self, p: &egui::Painter, rect: Rect, t: f32) {
        let mid = Pos2::new(rect.center().x, rect.top() + rect.height() * 0.12);
        let blink = (t * 2.2) % 1.0 < 0.55;
        let line = if t < 0.30 {
            if blink { "_".to_string() } else { String::new() }
        } else if t < 0.95 {
            let n = (((t - 0.30) / 0.65) * TYPED.len() as f32) as usize + 1;
            format!("{}_", &TYPED[..n.min(TYPED.len())])
        } else if t < 1.45 {
            let f = 1.0 - (t - 0.95) / 0.5;
            let mut out = String::new();
            for c in TYPED.chars() {
                if self.rng.f() >= f + 0.25 {
                    continue;
                }
                out.push(if self.rng.f() < 0.6 {
                    GLITCH[(self.rng.f() * GLITCH.len() as f32) as usize % GLITCH.len()] as char
                } else {
                    c
                });
            }
            out
        } else {
            String::new()
        };
        if !line.is_empty() {
            p.text(mid, Align2::CENTER_CENTER, line, FontId::monospace(12.0), th::ICE);
        }

        if t > BLOW + 0.5 {
            let k = ((t - BLOW - 0.5) / 1.1).min(1.0);
            let n = (k * TITLE.len() as f32) as usize;
            let y = rect.top() + rect.height() * 0.88;
            let tf = FontId::new(22.0, th::bold());
            let galley = p.layout_no_wrap(TITLE.to_string(), tf.clone(), th::ICE);
            let left = rect.center().x - galley.size().x * 0.5;
            p.text(
                Pos2::new(left, y),
                Align2::LEFT_CENTER,
                &TITLE[..n.min(TITLE.len())],
                tf.clone(),
                th::ICE,
            );
            if n >= 5 {
                if let Some(a) = galley.rows.iter().flat_map(|r| r.glyphs.iter()).find(|g| g.chr == 'A') {
                    let ink = egui::Rect::from_min_size(a.pos + a.uv_rect.offset, a.uv_rect.size);
                    let corner = Pos2::new(left, y - galley.size().y * 0.5) + egui::Vec2::new(ink.right(), ink.top());
                    p.add(Shape::Vec(icons::santa_hat(corner, 20.0, 0.42)));
                }
            }
        }
        if t < DURATION - 0.9 {
            p.text(
                Pos2::new(rect.center().x, rect.top() + 10.0),
                Align2::CENTER_TOP,
                "press any key to enter",
                FontId::proportional(11.0),
                th::TEXT_DIM,
            );
        }
    }
}

fn push_run(job: &mut LayoutJob, run: &str, band: i32, font: &FontId) {
    let col = if band < 0 { Color32::TRANSPARENT } else { BANDS[band as usize] };
    job.append(run, 0.0, TextFormat { font_id: font.clone(), color: col, ..Default::default() });
}

use egui::{Color32, Context, Painter, Pos2, Rect, Rounding, Stroke, Vec2};

pub const SKY: Color32 = Color32::from_rgb(0x7A, 0xAA, 0xCE);
pub const ICE: Color32 = Color32::from_rgb(0x9C, 0xD5, 0xFF);
pub const SNOW: Color32 = Color32::from_rgb(0xF7, 0xF8, 0xF0);

pub const BG: Color32 = Color32::from_rgb(0x14, 0x22, 0x2D);

pub const ACCENT: Color32 = ICE;
pub const ACCENT_DEEP: Color32 = SKY;
pub const ACCENT_DIM: Color32 = Color32::from_rgb(0x8F, 0xB8, 0xD6);

pub const TEXT: Color32 = SNOW;
pub const TEXT_DIM: Color32 = Color32::from_rgb(0xD0, 0xE3, 0xF0);
pub const TEXT_FAINT: Color32 = Color32::from_rgb(0xA6, 0xC4, 0xDA);

pub const OK: Color32 = Color32::from_rgb(0xAE, 0xEB, 0xCF);
pub const WARN: Color32 = Color32::from_rgb(0xFF, 0xDB, 0xA0);
pub const ERR: Color32 = Color32::from_rgb(0xFF, 0xA3, 0xAE);

#[allow(dead_code)]
pub const BLUR: f32 = 0.75;

pub fn glass_dark(alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(0x35, 0x58, 0x72, alpha)
}

pub fn glass_edge(alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(0xF7, 0xF8, 0xF0, alpha)
}

pub fn r(v: f32) -> Rounding {
    Rounding::same(v)
}

pub fn mix(a: Color32, b: Color32, k: f32) -> Color32 {
    let k = k.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k) as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

pub fn fonts(ctx: &Context) {
    use egui::{FontData, FontDefinitions, FontFamily};
    let mut f = FontDefinitions::default();
    f.font_data.insert(
        "ui".into(),
        FontData::from_static(include_bytes!("../assets/Poppins-Regular.ttf")),
    );
    f.font_data.insert(
        "ui-bold".into(),
        FontData::from_static(include_bytes!("../assets/Poppins-Bold.ttf")),
    );

    f.families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "ui".into());
    f.families
        .insert(FontFamily::Name("bold".into()), vec!["ui-bold".into(), "ui".into()]);
    ctx.set_fonts(f);
}

pub fn bold() -> egui::FontFamily {
    egui::FontFamily::Name("bold".into())
}

pub fn apply(ctx: &Context) {
    use egui::{FontFamily::Proportional, FontId, TextStyle::*};

    fonts(ctx);
    let mut s = (*ctx.style()).clone();
    s.text_styles = [
        (Heading, FontId::new(19.0, Proportional)),
        (Body, FontId::new(12.5, Proportional)),
        (Monospace, FontId::new(12.5, egui::FontFamily::Monospace)),
        (Button, FontId::new(12.5, Proportional)),
        (Small, FontId::new(10.5, Proportional)),
    ]
    .into();

    let v = &mut s.visuals;
    v.dark_mode = true;
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = glass_dark(215);
    v.extreme_bg_color = Color32::from_rgba_unmultiplied(0x14, 0x22, 0x2D, 150);
    v.faint_bg_color = glass_dark(90);
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = ACCENT_DEEP.linear_multiply(0.55);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    v.hyperlink_color = ACCENT;
    v.window_stroke = Stroke::new(1.0_f32, glass_edge(70));
    v.window_rounding = r(14.0);
    v.popup_shadow.color = Color32::from_black_alpha(110);
    v.window_shadow.color = Color32::from_black_alpha(130);

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = glass_dark(110);
    w.noninteractive.weak_bg_fill = glass_dark(110);
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, glass_edge(40));
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_DIM);
    w.noninteractive.rounding = r(10.0);

    w.inactive.bg_fill = glass_dark(120);
    w.inactive.weak_bg_fill = glass_dark(120);
    w.inactive.bg_stroke = Stroke::new(1.0_f32, glass_edge(45));
    w.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    w.inactive.rounding = r(10.0);

    w.hovered.bg_fill = glass_dark(170);
    w.hovered.weak_bg_fill = glass_dark(170);
    w.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT_DIM);
    w.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    w.hovered.rounding = r(10.0);
    w.hovered.expansion = 1.0;

    w.active.bg_fill = ACCENT_DEEP.linear_multiply(0.6);
    w.active.weak_bg_fill = ACCENT_DEEP.linear_multiply(0.6);
    w.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    w.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    w.active.rounding = r(10.0);

    w.open.bg_fill = glass_dark(170);
    w.open.bg_stroke = Stroke::new(1.0_f32, ACCENT_DIM);
    w.open.rounding = r(10.0);

    s.spacing.item_spacing = Vec2::new(10.0, 9.0);
    s.spacing.button_padding = Vec2::new(12.0, 6.0);
    s.spacing.menu_margin = egui::Margin::same(8.0);
    s.spacing.scroll.bar_width = 9.0;
    s.spacing.scroll.bar_inner_margin = 3.0;

    ctx.set_style(s);
}

#[derive(Clone, Copy)]
struct Flake {
    x: f32,
    y: f32,
    z: f32,
    ph: f32,
    sway: f32,
}

pub struct Snow {
    v: Vec<Flake>,
    seed: u32,
}

impl Snow {
    pub fn new(n: usize) -> Self {
        let mut s = Self { v: Vec::with_capacity(n), seed: 0xA341_316C };
        for _ in 0..n {
            let f = s.spawn(true);
            s.v.push(f);
        }
        s
    }

    fn rnd(&mut self) -> f32 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        (x >> 8) as f32 / 16_777_216.0
    }

    fn spawn(&mut self, anywhere: bool) -> Flake {
        let (a, b, c, d, e) = (self.rnd(), self.rnd(), self.rnd(), self.rnd(), self.rnd());
        Flake {
            x: a,
            y: if anywhere { b } else { -0.04 - b * 0.15 },
            z: c * c,
            ph: d * 6.283,
            sway: 0.4 + e * 0.9,
        }
    }

    pub fn step(&mut self, dt: f32) {
        for i in 0..self.v.len() {
            self.v[i].y += (0.018 + 0.045 * self.v[i].z) * dt;
            if self.v[i].y > 1.05 {
                self.v[i] = self.spawn(false);
            }
        }
    }

    pub fn draw(&self, p: &Painter, rect: Rect, t: f32) {
        let (w, h) = (rect.width(), rect.height());
        let wind = (t * 0.17).sin() * 0.008 + 0.004;
        for f in &self.v {
            let drift = (t * (0.5 + f.z) + f.ph).sin() * f.sway * 0.010;
            let x = (f.x + drift + wind * f.y * 4.0).rem_euclid(1.0);
            let pos = Pos2::new(rect.left() + x * w, rect.top() + f.y * h);
            let rad = 0.7 + f.z * 1.6;
            let a = 0.22 + 0.38 * f.z;
            p.circle_filled(pos, rad, SNOW.linear_multiply(a));
        }
    }
}



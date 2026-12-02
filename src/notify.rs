use crate::glass::Backdrop;
use crate::net::Level;
use crate::theme as th;
use egui::{Color32, Context, FontId, Pos2, Rect, Stroke, Vec2};

const W: f32 = 330.0;
const H: f32 = 66.0;
const MAX: usize = 5;

struct Toast {
    id: u64,
    level: Level,
    title: String,
    body: String,
    born: f64,
    ttl: f64,
}

pub struct Notifier {
    toasts: Vec<Toast>,
    next: u64,
}

fn color(l: Level) -> Color32 {
    match l {
        Level::Info => th::SKY,
        Level::Ok => th::OK,
        Level::Warn => th::WARN,
        Level::Err => th::ERR,
        Level::Update => th::ACCENT,
    }
}

fn ease_out(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x).powi(3)
}

fn ease_in(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * x
}

impl Notifier {
    pub fn new() -> Self {
        Self { toasts: Vec::new(), next: 1 }
    }

    pub fn push(&mut self, ctx: &Context, level: Level, title: impl Into<String>, body: impl Into<String>) {
        let (title, body) = (title.into(), body.into());
        let now = ctx.input(|i| i.time);

        if self
            .toasts
            .iter()
            .any(|t| t.title == title && t.body == body && now - t.born < 2.0)
        {
            return;
        }

        let ttl = match level {
            Level::Err => 9.0,
            Level::Update | Level::Warn => 7.0,
            Level::Ok => 5.0,
            Level::Info => 4.0,
        };
        self.toasts.push(Toast { id: self.next, level, title: title.clone(), body: body.clone(), born: now, ttl });
        self.next += 1;
        while self.toasts.len() > MAX {
            self.toasts.remove(0);
        }

        let background = !ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if background && level != Level::Info {
            native(&title, &body);
        }
        ctx.request_repaint();
    }

    pub fn show(&mut self, ctx: &Context, bd: &Backdrop) {
        let now = ctx.input(|i| i.time);
        self.toasts.retain(|t| now - t.born < t.ttl + 0.45);
        if self.toasts.is_empty() {
            return;
        }

        let screen = ctx.screen_rect();
        let mut dismiss: Option<u64> = None;
        let mut y = screen.top() + 84.0;

        for t in &self.toasts {
            let age = (now - t.born) as f32;
            let ttl = t.ttl as f32;
            let k_in = ease_out(age / 0.38);
            let k_out = if age > ttl { ease_in((age - ttl) / 0.4) } else { 0.0 };
            let slide = ((1.0 - k_in) + k_out) * (W + 40.0);
            let pos = Pos2::new(screen.right() - W - 16.0 + slide, y);
            y += H + 10.0;

            egui::Area::new(egui::Id::new(("ssa-toast", t.id)))
                .order(egui::Order::Tooltip)
                .fixed_pos(pos)
                .show(ctx, |ui| {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(W, H), egui::Sense::click());
                    let accent = color(t.level);
                    let p = ui.painter().with_clip_rect(rect.expand(2.0));

                    bd.glass(&p, screen, rect, 14.0, th::glass_dark(if resp.hovered() { 150 } else { 128 }), th::glass_edge(90));
                    p.rect_filled(
                        Rect::from_min_size(rect.min + Vec2::new(7.0, 12.0), Vec2::new(3.0, H - 24.0)),
                        th::r(2.0),
                        accent,
                    );

                    let c = rect.min + Vec2::new(32.0, H * 0.5);
                    p.circle_filled(c, 14.0, accent.linear_multiply(0.18));
                    p.circle_stroke(c, 14.0, Stroke::new(1.0_f32, accent.linear_multiply(0.6)));
                    crate::icons::notif(&p, c, t.level, accent);

                    let tx = rect.left() + 56.0;
                    let tw = W - 70.0;
                    let g = p.layout(t.title.clone(), FontId::new(12.5, th::bold()), th::TEXT, tw);
                    let ty = if t.body.is_empty() { rect.top() + (H - g.size().y) * 0.5 } else { rect.top() + 10.0 };
                    p.galley(Pos2::new(tx, ty), g, th::TEXT);
                    if !t.body.is_empty() {
                        let g = p.layout(t.body.clone(), FontId::new(10.5, egui::FontFamily::Proportional), th::TEXT_DIM, tw);
                        p.galley(Pos2::new(tx, rect.top() + 28.0), g, th::TEXT_DIM);
                    }

                    let left = (1.0 - age / ttl).clamp(0.0, 1.0);
                    p.rect_filled(
                        Rect::from_min_size(
                            Pos2::new(rect.left() + 14.0, rect.bottom() - 4.0),
                            Vec2::new((W - 28.0) * left, 1.5),
                        ),
                        th::r(1.0),
                        accent.linear_multiply(0.55),
                    );

                    if resp.clicked() {
                        dismiss = Some(t.id);
                    }
                });
        }

        if let Some(id) = dismiss {
            self.toasts.retain(|t| t.id != id);
        }
        ctx.request_repaint();
    }
}

fn native(title: &str, body: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        fn clean(s: &str) -> String {
            s.chars()
                .filter(|c| c.is_alphanumeric() || " .,:;-_()/·>+".contains(*c))
                .take(140)
                .collect()
        }
        let (t, b) = (clean(title), clean(body));
        let ps = format!(
            "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null; \
             [Windows.UI.Notifications.ToastNotification, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null; \
             [Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] | Out-Null; \
             $x = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02); \
             $n = $x.GetElementsByTagName('text'); \
             $n.Item(0).AppendChild($x.CreateTextNode('{t}')) | Out-Null; \
             $n.Item(1).AppendChild($x.CreateTextNode('{b}')) | Out-Null; \
             $toast = [Windows.UI.Notifications.ToastNotification]::new($x); \
             [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('SSA Downloader').Show($toast)"
        );
        let _ = std::process::Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
            .creation_flags(0x0800_0000)
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = (title, body);
    }
}

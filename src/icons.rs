use crate::net::Level;
use crate::theme as th;
use egui::epaint::Vertex;
use egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, Vec2};

const HAT_RED: Color32 = Color32::from_rgb(214, 58, 72);
const HAT_DARK: Color32 = Color32::from_rgb(158, 36, 60);

fn rot(p: (f32, f32), tilt: f32) -> (f32, f32) {
    let (s, c) = tilt.sin_cos();
    (p.0 * c - p.1 * s, p.0 * s + p.1 * c)
}

pub fn santa_hat(base: Pos2, w: f32, tilt: f32) -> Vec<Shape> {
    let map = |pts: &[(f32, f32)]| -> Vec<Pos2> {
        pts.iter()
            .map(|q| {
                let r = rot(*q, tilt);
                Pos2::new(base.x + r.0 * w, base.y + r.1 * w)
            })
            .collect()
    };
    let cone = map(&[
        (-0.46, 0.0),
        (-0.40, -0.38),
        (-0.24, -0.72),
        (0.04, -0.94),
        (0.38, -0.92),
        (0.62, -0.66),
        (0.50, 0.0),
    ]);
    let shade = map(&[(0.10, -0.90), (0.38, -0.92), (0.62, -0.66), (0.50, 0.0), (0.22, 0.0), (0.26, -0.5)]);
    let tip = map(&[(0.64, -0.62)])[0];
    let trim_c = map(&[(0.0, 0.0)])[0];

    let mut v = Vec::new();
    v.push(Shape::convex_polygon(cone, HAT_RED, Stroke::NONE));
    v.push(Shape::convex_polygon(shade, HAT_DARK, Stroke::NONE));
    v.push(Shape::circle_filled(tip, w * 0.15, th::SNOW));
    let trim = Rect::from_center_size(trim_c, Vec2::new(w * 1.12, w * 0.24));
    if tilt.abs() < 0.001 {
        v.push(Shape::rect_filled(trim, th::r(w * 0.12), th::SNOW));
    } else {
        let corners = map(&[(-0.56, -0.12), (0.56, -0.12), (0.56, 0.12), (-0.56, 0.12)]);
        v.push(Shape::convex_polygon(corners, th::SNOW, Stroke::NONE));
        let ends = map(&[(-0.56, 0.0), (0.56, 0.0)]);
        v.push(Shape::circle_filled(ends[0], w * 0.12, th::SNOW));
        v.push(Shape::circle_filled(ends[1], w * 0.12, th::SNOW));
    }
    v
}

fn fan(p: &Painter, center: Pos2, pts: &[Pos2], col: Color32) {
    let mut m = Mesh::default();
    m.vertices.push(Vertex { pos: center, uv: Pos2::ZERO, color: col });
    for q in pts {
        m.vertices.push(Vertex { pos: *q, uv: Pos2::ZERO, color: col });
    }
    let n = pts.len() as u32;
    for i in 0..n {
        m.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    p.add(Shape::mesh(m));
}

fn star_points(c: Pos2, r: f32) -> Vec<Pos2> {
    (0..10)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            let rr = if i % 2 == 0 { r } else { r * 0.45 };
            Pos2::new(c.x + rr * a.cos(), c.y + rr * a.sin())
        })
        .collect()
}

pub fn notif(p: &Painter, c: Pos2, level: Level, col: Color32) {
    let st = Stroke::new(1.7_f32, col);
    let at = |x: f32, y: f32| Pos2::new(c.x + x, c.y + y);
    match level {
        Level::Info => {
            for k in 0..3 {
                let a = k as f32 * std::f32::consts::PI / 3.0;
                let (sa, ca) = a.sin_cos();
                p.line_segment([at(-ca * 7.2, -sa * 7.2), at(ca * 7.2, sa * 7.2)], st);
                for sign in [-1.0_f32, 1.0] {
                    let (dx, dy) = (ca * sign, sa * sign);
                    let (bx, by) = (dx * 4.4, dy * 4.4);
                    for turn in [0.75_f32, -0.75] {
                        let (st_, ct_) = turn.sin_cos();
                        let (ox, oy) = (dx * ct_ - dy * st_, dx * st_ + dy * ct_);
                        p.line_segment([at(bx, by), at(bx + ox * 2.4, by + oy * 2.4)], Stroke::new(1.2_f32, col));
                    }
                }
            }
            p.circle_filled(c, 1.3, col);
        }
        Level::Ok => {
            let body = Rect::from_min_max(at(-6.5, -1.0), at(6.5, 7.0));
            let lid = Rect::from_min_max(at(-7.5, -4.2), at(7.5, -1.0));
            p.rect_stroke(body, th::r(1.5), st);
            p.rect_filled(lid, th::r(1.5), col.linear_multiply(0.35));
            p.rect_stroke(lid, th::r(1.5), st);
            p.line_segment([at(0.0, -4.2), at(0.0, 7.0)], st);
            p.circle_stroke(at(-3.0, -6.4), 2.6, Stroke::new(1.4_f32, col));
            p.circle_stroke(at(3.0, -6.4), 2.6, Stroke::new(1.4_f32, col));
        }
        Level::Warn => {
            let mut pts = Vec::new();
            for i in 0..=10 {
                let a = std::f32::consts::PI + i as f32 / 10.0 * std::f32::consts::PI;
                pts.push(at(5.2 * a.cos(), -1.5 + 5.2 * a.sin()));
            }
            pts.push(at(7.6, 5.0));
            pts.push(at(-7.6, 5.0));
            p.add(Shape::convex_polygon(pts.clone(), col.linear_multiply(0.30), st));
            p.circle_filled(at(0.0, 7.4), 1.8, col);
            p.circle_filled(at(0.0, -7.2), 1.2, col);
        }
        Level::Err => {
            p.circle_filled(at(0.0, 1.5), 7.0, col.linear_multiply(0.28));
            p.circle_stroke(at(0.0, 1.5), 7.0, st);
            p.rect_filled(Rect::from_min_max(at(-2.2, -6.8), at(2.2, -4.6)), th::r(1.0), col);
            p.line_segment([at(0.0, -9.0), at(0.0, -6.8)], Stroke::new(1.2_f32, col));
            let z = [at(-3.6, -2.2), at(-0.4, 0.8), at(-2.4, 3.2), at(1.4, 6.0)];
            p.line_segment([z[0], z[1]], Stroke::new(1.6_f32, th::BG));
            p.line_segment([z[1], z[2]], Stroke::new(1.6_f32, th::BG));
            p.line_segment([z[2], z[3]], Stroke::new(1.6_f32, th::BG));
        }
        Level::Update => {
            let pts = star_points(at(0.0, 0.5), 8.4);
            fan(p, at(0.0, 0.5), &pts, col);
            p.circle_filled(at(7.5, -6.0), 1.3, col);
            p.line_segment([at(7.5, -8.4), at(7.5, -3.6)], Stroke::new(1.0_f32, col));
            p.line_segment([at(5.1, -6.0), at(9.9, -6.0)], Stroke::new(1.0_f32, col));
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnIcon {
    None,
    Folder,
    Download,
    Trash,
    Route,
}

pub fn button(p: &Painter, c: Pos2, icon: BtnIcon, col: Color32) {
    let st = Stroke::new(1.5_f32, col);
    let at = |x: f32, y: f32| Pos2::new(c.x + x, c.y + y);
    match icon {
        BtnIcon::None => {}
        BtnIcon::Folder => {
            p.line_segment([at(-7.0, -4.0), at(-7.0, 5.0)], st);
            p.line_segment([at(-7.0, 5.0), at(7.0, 5.0)], st);
            p.line_segment([at(7.0, 5.0), at(7.0, -2.5)], st);
            p.line_segment([at(7.0, -2.5), at(0.5, -2.5)], st);
            p.line_segment([at(0.5, -2.5), at(-1.0, -4.5)], st);
            p.line_segment([at(-1.0, -4.5), at(-7.0, -4.5)], st);
        }
        BtnIcon::Download => {
            p.line_segment([at(0.0, -6.5), at(0.0, 3.0)], st);
            p.line_segment([at(-4.0, -1.0), at(0.0, 3.2)], st);
            p.line_segment([at(4.0, -1.0), at(0.0, 3.2)], st);
            p.line_segment([at(-6.5, 6.0), at(6.5, 6.0)], st);
        }
        BtnIcon::Trash => {
            p.line_segment([at(-6.0, -4.5), at(6.0, -4.5)], st);
            p.line_segment([at(-2.0, -4.5), at(-2.0, -6.5)], st);
            p.line_segment([at(-2.0, -6.5), at(2.0, -6.5)], st);
            p.line_segment([at(2.0, -6.5), at(2.0, -4.5)], st);
            p.line_segment([at(-4.6, -3.0), at(-3.8, 6.5)], st);
            p.line_segment([at(4.6, -3.0), at(3.8, 6.5)], st);
            p.line_segment([at(-3.8, 6.5), at(3.8, 6.5)], st);
            p.line_segment([at(-1.4, -1.0), at(-1.2, 4.2)], Stroke::new(1.1_f32, col));
            p.line_segment([at(1.4, -1.0), at(1.2, 4.2)], Stroke::new(1.1_f32, col));
        }
        BtnIcon::Route => {
            p.circle_stroke(at(-4.5, 4.0), 2.2, st);
            p.circle_stroke(at(5.0, -4.0), 2.2, st);
            p.line_segment([at(-2.6, 2.6), at(0.5, 0.0)], st);
            p.line_segment([at(0.5, 0.0), at(0.5, -3.5)], st);
            p.line_segment([at(0.5, -3.5), at(2.6, -4.0)], st);
        }
    }
}

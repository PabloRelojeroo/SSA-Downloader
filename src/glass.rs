use crate::theme as th;
use egui::epaint::Vertex;
use egui::{
    Color32, ColorImage, Context, Mesh, Painter, Pos2, Rect, Shape, Stroke, TextureHandle,
    TextureId, TextureOptions, Vec2,
};

fn decode(bytes: &[u8]) -> ColorImage {
    let img = image::load_from_memory(bytes)
        .expect("embedded image is valid")
        .to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    ColorImage::from_rgba_unmultiplied(size, img.as_raw())
}

pub struct Backdrop {
    sharp: TextureHandle,
    blur: TextureHandle,
    logo: TextureHandle,
    cats: Vec<(&'static str, TextureHandle)>,
    aspect: f32,
}

fn cat_art() -> [(&'static str, &'static [u8]); 11] {
    [
        ("SSA", &include_bytes!("../assets/cat/ssa.png")[..]),
        ("OrbDiff", &include_bytes!("../assets/cat/orbdiff.png")[..]),
        ("Spokwn", &include_bytes!("../assets/cat/spokwn.png")[..]),
        ("Vigil", &include_bytes!("../assets/cat/vigil.png")[..]),
        ("MeowTonynoh", &include_bytes!("../assets/cat/meowtonynoh.png")[..]),
        ("Scripts", &include_bytes!("../assets/cat/scripts.png")[..]),
        ("Eric Zimmerman", &include_bytes!("../assets/cat/zimmerman.png")[..]),
        ("NirSoft", &include_bytes!("../assets/cat/nirsoft.png")[..]),
        ("Sysinternals", &include_bytes!("../assets/cat/sysinternals.png")[..]),
        ("Others", &include_bytes!("../assets/cat/others.png")[..]),
        ("Webs", &include_bytes!("../assets/cat/webs.png")[..]),
    ]
}

fn rr_points(r: Rect, rad: f32) -> Vec<Pos2> {
    use std::f32::consts::{FRAC_PI_2, PI};
    let rad = rad.min(r.width() * 0.5).min(r.height() * 0.5).max(0.0);
    let seg = 6usize;
    let corners = [
        (Pos2::new(r.left() + rad, r.top() + rad), PI),
        (Pos2::new(r.right() - rad, r.top() + rad), PI * 1.5),
        (Pos2::new(r.right() - rad, r.bottom() - rad), 0.0),
        (Pos2::new(r.left() + rad, r.bottom() - rad), PI * 0.5),
    ];
    let mut v = Vec::with_capacity(4 * (seg + 1));
    for (c, a0) in corners {
        for i in 0..=seg {
            let a = a0 + (i as f32 / seg as f32) * FRAC_PI_2;
            v.push(Pos2::new(c.x + rad * a.cos(), c.y + rad * a.sin()));
        }
    }
    v
}

impl Backdrop {
    pub fn load(ctx: &Context) -> Self {
        let bg = decode(include_bytes!(concat!(env!("OUT_DIR"), "/wallpaper/still.jpg")));
        let aspect = bg.size[0] as f32 / bg.size[1] as f32;
        Self {
            sharp: ctx.load_texture("ssa-wallpaper", bg, TextureOptions::LINEAR),
            blur: ctx.load_texture(
                "ssa-bg-blur",
                decode(include_bytes!(concat!(env!("OUT_DIR"), "/wallpaper/blur.jpg"))),
                TextureOptions::LINEAR,
            ),
            logo: ctx.load_texture(
                "ssa-logo",
                decode(include_bytes!("../assets/logo_lupa.png")),
                TextureOptions::LINEAR,
            ),
            cats: cat_art()
                .iter()
                .map(|(n, b)| (*n, ctx.load_texture(format!("ssa-cat-{n}"), decode(b), TextureOptions::LINEAR)))
                .collect(),
            aspect,
        }
    }

    pub fn cat_icon(&self, name: &str) -> Option<TextureId> {
        self.cats.iter().find(|(n, _)| *n == name).map(|(_, t)| t.id())
    }

    pub fn icon_rounded(&self, p: &Painter, id: TextureId, r: Rect, rad: f32, tint: Color32) {
        let pts = rr_points(r, rad);
        let n = pts.len() as u32;
        let uv = |q: Pos2| {
            Pos2::new(
                ((q.x - r.left()) / r.width().max(1.0)).clamp(0.0, 1.0),
                ((q.y - r.top()) / r.height().max(1.0)).clamp(0.0, 1.0),
            )
        };
        let mut m = Mesh::with_texture(id);
        let c = r.center();
        m.vertices.push(Vertex { pos: c, uv: uv(c), color: tint });
        for q in &pts {
            m.vertices.push(Vertex { pos: *q, uv: uv(*q), color: tint });
        }
        for i in 0..n {
            m.add_triangle(0, 1 + i, 1 + (i + 1) % n);
        }
        p.add(Shape::mesh(m));
    }

    fn uv(&self, full: Rect, p: Pos2) -> Pos2 {
        let (w, h) = (full.width().max(1.0), full.height().max(1.0));
        let fx = (p.x - full.left()) / w;
        let fy = (p.y - full.top()) / h;
        let win = w / h;
        if win > self.aspect {
            let vis = self.aspect / win;
            Pos2::new(fx, 0.5 - vis * 0.5 + fy * vis)
        } else {
            let vis = win / self.aspect;
            Pos2::new(0.5 - vis * 0.5 + fx * vis, fy)
        }
    }

    pub fn paint_bg(&self, p: &Painter, full: Rect, wash: u8) {
        let mut m = Mesh::with_texture(self.sharp.id());
        for c in [full.left_top(), full.right_top(), full.right_bottom(), full.left_bottom()] {
            m.vertices.push(Vertex { pos: c, uv: self.uv(full, c), color: Color32::WHITE });
        }
        m.add_triangle(0, 1, 2);
        m.add_triangle(0, 2, 3);
        p.add(Shape::mesh(m));
        if wash > 0 {
            p.rect_filled(full, th::r(0.0), Color32::from_rgba_unmultiplied(0x14, 0x22, 0x2D, wash));
        }
    }

    pub fn glass(
        &self,
        p: &Painter,
        full: Rect,
        r: Rect,
        rad: f32,
        tint: Color32,
        edge: Color32,
    ) {
        if r.width() < 2.0 || r.height() < 2.0 {
            return;
        }
        let pts = rr_points(r, rad);
        let n = pts.len() as u32;

        let mut m = Mesh::with_texture(self.blur.id());
        let c = r.center();
        m.vertices.push(Vertex { pos: c, uv: self.uv(full, c), color: Color32::WHITE });
        for q in &pts {
            m.vertices.push(Vertex { pos: *q, uv: self.uv(full, *q), color: Color32::WHITE });
        }
        for i in 0..n {
            m.add_triangle(0, 1 + i, 1 + (i + 1) % n);
        }
        p.add(Shape::mesh(m));

        p.add(Shape::convex_polygon(pts.clone(), tint, Stroke::NONE));

        let top = Rect::from_min_size(
            Pos2::new(r.left() + rad * 0.6, r.top() + 1.0),
            Vec2::new((r.width() - rad * 1.2).max(0.0), 1.0),
        );
        if top.width() > 2.0 {
            p.line_segment(
                [top.left_top(), top.right_top()],
                Stroke::new(1.0_f32, th::glass_edge(46)),
            );
        }
        p.add(Shape::closed_line(pts, Stroke::new(1.0_f32, edge)));
    }

    pub fn lupa_logo(&self, p: &Painter, center: Pos2, size: f32, t: f32) {
        let ang = (t * 1.25).sin() * 0.26 + (t * 0.43).sin() * 0.07;
        let (ca, sa) = (ang.cos(), ang.sin());
        let pivot = center + Vec2::new(0.30, 0.30) * size;
        let bob = Vec2::new((t * 0.9).sin() * 1.2, (t * 1.7).cos() * 1.0);
        let xf = |u: f32, v: f32| -> Pos2 {
            let q = center + Vec2::new(u - 0.5, v - 0.5) * size;
            let d = q - pivot;
            pivot + Vec2::new(d.x * ca - d.y * sa, d.x * sa + d.y * ca) + bob
        };

        let mut m = Mesh::with_texture(self.logo.id());
        for (u, v) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            m.vertices.push(Vertex { pos: xf(u, v), uv: Pos2::new(u, v), color: Color32::WHITE });
        }
        m.add_triangle(0, 1, 2);
        m.add_triangle(0, 2, 3);
        p.add(Shape::mesh(m));

        let k = ((t * 1.6).sin()).max(0.0).powi(4);
        if k > 0.02 {
            let g = xf(0.30, 0.34);
            let s = size * 0.10 * (0.6 + 0.4 * k);
            let col = th::SNOW.linear_multiply(k);
            let st = Stroke::new(1.3_f32, col);
            p.line_segment([g + Vec2::new(-s, 0.0), g + Vec2::new(s, 0.0)], st);
            p.line_segment([g + Vec2::new(0.0, -s), g + Vec2::new(0.0, s)], st);
            p.circle_filled(g, 1.6, col);
        }
    }
}

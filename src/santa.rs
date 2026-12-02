use crate::theme as th;
use egui::{Color32, Painter, Pos2, Rect, Vec2};

pub const W: usize = 26;
pub const H: usize = 30;
pub const FRAMES: [[&str; 30]; 4] = [
    [
        "..............KKKRRRRRRKK.",
        "...........KKKRRRRRRRRWWWK",
        ".........KKRRRRRRRRRRWWWWW",
        "........KRRRRRRRRDDDKWWWWW",
        ".......KRRRRRRRRRDDK.KWWWK",
        "......KRRRRRRRRRDDDK..KKK.",
        ".....KWWWWWWWWWWWWWWK.....",
        ".....KWWWWWWWWWWWWWWK.....",
        ".....KWWWWWWWWWWWWWWK.....",
        ".....KSSSESSSSSSESSSK.....",
        "......KKSESSSSSSESKK......",
        "......KSPSSSPPSSSPSK......",
        "......KSWSSSSSSSSWSK......",
        "......KWWWWWWWWWWWWK......",
        ".....KWWWWWWssWWWWWWK.....",
        "...KKRWWWWWWWWWWWWWWDKK...",
        "..KRRRRWWWWWWWWWWWWDRRRK..",
        "..KRRRRRWWWWWWWWWWDDRRRK..",
        "..KRRRRRRWWWWWWWWDDDRRRK..",
        "..KRRRBBBBBYBBYBBBBBRRRK..",
        "..KRRRBBBBBYBBYBBBBBRRRK..",
        "..KRRRRRRRRRWWRRRDDDRRRK..",
        "..KWWWRRRRRRWWRRRDDDWWWK..",
        "..KBBBRRRRRRWWRRRDDDBBBK..",
        "..KBBBWWWWWWWWWWWWWWBBBK..",
        "...KKWWWWWWWWWWWWWWWWKK...",
        ".....KKBBBBBKKBBBBBKK.....",
        "....KKKBBBBBKKBBBBBKKKK...",
        "..KKWWWBBBBBWWBBBBBWWWWKK.",
        ".KWwwwwwwwwwwwwwwwwwwwwwWK",
    ],
    [
        "..............KKKRRRRRRKK.",
        "...........KKKRRRRRRRRWWWK",
        ".........KKRRRRRRRRRRWWWWW",
        "........KRRRRRRRRDDDKWWWWW",
        ".......KRRRRRRRRRDDK.KWWWK",
        "......KRRRRRRRRRDDDK..KKK.",
        ".....KWWWWWWWWWWWWWWK.....",
        ".....KWWWWWWWWWWWWWWK.....",
        ".....KWWWWWWWWWWWWWWK.....",
        ".....KSSSESSSSSSESSSK.KKK.",
        "......KKSESSSSSSESKK.KBBBK",
        "......KSPSSSPPSSSPSK.KBBBK",
        "......KSWSSSSSSSSWSK.KBBBK",
        "......KWWWWWWWWWWWWK.KWWWK",
        ".....KWWWWWWssWWWWWWKKWWWR",
        "...KKRWWWWWWWWWWWWWWDKRRRR",
        "..KRRRRWWWWWWWWWWWWDDRRRRR",
        "..KRRRRRWWWWWWWWWWDDRRRRRK",
        "..KRRRRRRWWWWWWWWDDDRRRRK.",
        "..KRRRBBBBBYBBYBBBBBRRRK..",
        "..KRRRBBBBBYBBYBBBBBBKK...",
        "..KRRRRRRRRRWWRRRDDDDK....",
        "..KWWWRRRRRRWWRRRDDDDK....",
        "..KBBBRRRRRRWWRRRDDDDK....",
        "..KBBBWWWWWWWWWWWWWWWK....",
        "...KKWWWWWWWWWWWWWWWWK....",
        ".....KKBBBBBKKBBBBBKK.....",
        "....KKKBBBBBKKBBBBBKKKK...",
        "..KKWWWBBBBBWWBBBBBWWWWKK.",
        ".KWwwwwwwwwwwwwwwwwwwwwwWK",
    ],
    [
        "..............KKKRRRRRRKK.",
        "...........KKKRRRRRRRRWWWK",
        ".........KKRRRRRRRRRRWWWWW",
        "........KRRRRRRRRDDDKWWWWW",
        ".......KRRRRRRRRRDDK.KWWWK",
        "......KRRRRRRRRRDDDKK.KKK.",
        ".....KWWWWWWWWWWWWWWBKKKBK",
        ".....KWWWWWWWWWWWWWWKBBBK.",
        ".....KWWWWWWWWWWWWWWKBBBK.",
        ".....KSSSESSSSSSESSSKBBBK.",
        "......KKSESSSSSSESKKKWWWK.",
        "......KSPSSSPPSSSPSKKWWWRK",
        "......KSWSSSSSSSSWSK.KRRRK",
        "......KWWWWWWWWWWWWKKRRRRK",
        ".....KWWWWWWssWWWWWWKRRRRK",
        "...KKRWWWWWWWWWWWWWWDRRRK.",
        "..KRRRRWWWWWWWWWWWWDRRRRK.",
        "..KRRRRRWWWWWWWWWWDDRRRRK.",
        "..KRRRRRRWWWWWWWWDDDRRRK..",
        "..KRRRBBBBBYBBYBBBBBRRRK..",
        "..KRRRBBBBBYBBYBBBBBBKK...",
        "..KRRRRRRRRRWWRRRDDDDK....",
        "..KWWWRRRRRRWWRRRDDDDK....",
        "..KBBBRRRRRRWWRRRDDDDK....",
        "..KBBBWWWWWWWWWWWWWWWK....",
        "...KKWWWWWWWWWWWWWWWWK....",
        ".....KKBBBBBKKBBBBBKK.....",
        "....KKKBBBBBKKBBBBBKKKK...",
        "..KKWWWBBBBBWWBBBBBWWWWKK.",
        ".KWwwwwwwwwwwwwwwwwwwwwwWK",
    ],
    [
        "..............KKKRRRRRRKK.",
        "...........KKKRRRRRRRRWWWK",
        ".........KKRRRRRRRRRRWWWWW",
        "........KRRRRRRRRDDDKWWWWW",
        ".......KRRRRRRRRRDDK.KWWWK",
        "......KRRRRRRRRRDDDK..KKK.",
        ".....KWWWWWWWWWWWWWWKKKK..",
        ".....KWWWWWWWWWWWWWWKBBBK.",
        ".....KWWWWWWWWWWWWWWKBBBK.",
        ".....KSSSESSSSSSESSSKBBBK.",
        "......KKSESSSSSSESKKKWWWK.",
        "......KSPSSSPPSSSPSKKWWWRK",
        "......KSWSSSSSSSSWSK.KRRRK",
        "......KWWWWWWWWWWWWKKRRRRK",
        ".....KWWWWWWssWWWWWWKRRRRK",
        "...KKRWWWWWWWWWWWWWWDRRRK.",
        "..KRRRRWWWWWWWWWWWWDRRRRK.",
        "..KRRRRRWWWWWWWWWWDDRRRRK.",
        "..KRRRRRRWWWWWWWWDDDRRRK..",
        "..KRRRBBBBBYBBYBBBBBRRRK..",
        "..KRRRBBBBBYBBYBBBBBBKK...",
        "..KRRRRRRRRRWWRRRDDDDK....",
        "..KWWWRRRRRRWWRRRDDDDK....",
        "..KBBBRRRRRRWWRRRDDDDK....",
        "..KBBBWWWWWWWWWWWWWWWK....",
        "...KKWWWWWWWWWWWWWWWWK....",
        ".....KKBBBBBKKBBBBBKK.....",
        "....KKKBBBBBKKBBBBBKKKK...",
        "..KKWWWBBBBBWWBBBBBWWWWKK.",
        ".KWwwwwwwwwwwwwwwwwwwwwwWK",
    ],
];

fn color(c: u8, blink: bool) -> Option<Color32> {
    Some(match c {
        b'K' => Color32::from_rgb(27, 34, 52),
        b'R' => Color32::from_rgb(214, 58, 72),
        b'D' => Color32::from_rgb(158, 36, 60),
        b'W' => Color32::from_rgb(247, 248, 240),
        b'w' => Color32::from_rgb(190, 208, 226),
        b'S' => Color32::from_rgb(244, 188, 152),
        b's' => Color32::from_rgb(214, 142, 112),
        b'E' => {
            if blink {
                Color32::from_rgb(244, 188, 152)
            } else {
                Color32::from_rgb(27, 34, 52)
            }
        }
        b'B' => Color32::from_rgb(40, 46, 62),
        b'Y' => Color32::from_rgb(250, 208, 80),
        b'P' => Color32::from_rgb(240, 120, 130),
        _ => return None,
    })
}

fn hash(i: u32, k: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA77);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 13;
    (x >> 8) as f32 / 16_777_216.0
}

pub fn draw(p: &Painter, area: Rect, t: f32) {
    let px = (area.height() / (H as f32 + 2.0))
        .min(area.width() / (W as f32 + 2.0))
        .floor()
        .max(2.0);
    let size = Vec2::new(W as f32 * px, H as f32 * px);
    let origin = Pos2::new(
        (area.center().x - size.x * 0.5).round(),
        (area.bottom() - size.y).round(),
    );

    let cycle = t % 7.0;
    let fi = if cycle < 1.4 { 0 } else { [1usize, 2, 3, 2][((t * 4.0) as usize) % 4] };
    let bob = if (t * 2.4).sin() > 0.35 { px } else { 0.0 };
    let blink = (t % 3.6) < 0.14;
    let frame = &FRAMES[fi];

    for (y, row) in frame.iter().enumerate() {
        let b = row.as_bytes();
        let lift = if y + 2 < H { bob } else { 0.0 };
        let mut x = 0;
        while x < b.len() {
            let c = b[x];
            let mut e = x + 1;
            while e < b.len() && b[e] == c {
                e += 1;
            }
            if let Some(col) = color(c, blink) {
                let r = Rect::from_min_size(
                    Pos2::new(origin.x + x as f32 * px, origin.y + y as f32 * px - lift),
                    Vec2::new((e - x) as f32 * px, px),
                );
                p.rect_filled(r, th::r(0.0), col);
            }
            x = e;
        }
    }

    for i in 0..9u32 {
        let fx = hash(i, 1);
        let sp = 0.10 + hash(i, 2) * 0.16;
        let fy = (hash(i, 3) + t * sp).fract();
        let sx = (origin.x - px * 3.0 + fx * (size.x + px * 6.0) + (t * 0.8 + i as f32).sin() * px * 0.6).round();
        let sy = (area.top() + fy * (area.height() - px * 2.0)).round();
        p.rect_filled(
            Rect::from_min_size(Pos2::new(sx, sy), Vec2::splat(px.max(2.0) * 0.55)),
            th::r(0.0),
            th::SNOW.linear_multiply(0.55 + 0.4 * hash(i, 4)),
        );
    }

    let tw = ((t * 2.6).sin() * 0.5 + 0.5).powi(3);
    if tw > 0.15 {
        let c = Pos2::new((origin.x + 21.0 * px).round(), (origin.y + 7.0 * px - bob).round());
        let col = th::SNOW.linear_multiply(tw);
        p.rect_filled(Rect::from_center_size(c, Vec2::new(px, px * 3.0)), th::r(0.0), col);
        p.rect_filled(Rect::from_center_size(c, Vec2::new(px * 3.0, px)), th::r(0.0), col);
    }
}

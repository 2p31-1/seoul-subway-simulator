//! GTX-A: words and boards on the walls of the platforms, the ticket halls with
//! their slatted ceilings, machines, boards and planters, and the street exits
//! of Unjeongjungang, Kintex, Seongnam and Dongtan. Colours and kinds of things
//! are read off the photographs named at each piece. Where a piece stands and
//! how large it is are estimates. The words and pictures are our own.
use super::exit_form::Site;
use super::globe_lamp::BALL;
use super::hall_fittings::print;
use super::k1n_survey::Face::{self, *};
use super::k1n_survey::{Room as Walls, Spot};
use super::line2_halls::Upper;
use super::nine_ceiling::{Room, Skip};
use crate::canvas::{Pen, css};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{arrow, rect, write};
use crate::scene::exit_shape::{panes, prism};
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

const SLATE: u32 = 0x33353d;
const PINK: u32 = 0x8f3f78;
const AMBER: u32 = 0xf0bd16;
const STEEL: u32 = 0xb4b9bb;

pub fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code.starts_with("Ko")
}

// ---- Platforms ----

fn way_out_words(p: &Pen, w: f64, h: f64) {
    rect(p, "#f0bd16", 0., 0., w, h);
    arrow(p, w / 2., h * 0.16, w * 0.17, PI / 2., "#26272a");
    write(p, "나가는 곳", w / 2., h * 0.36, w * 0.19, w * 0.84, "#26272a", 700);
    write(p, "Exit", w / 2., h * 0.44, w * 0.11, w * 0.5, "#26272a", 500);
    for k in 0..4 {
        rect(p, "#4a4326", w * 0.16, h * (0.54 + f64::from(k) * 0.05), w * (0.62 - f64::from(k % 3) * 0.12), h * 0.012);
    }
}
/// Words on the orange cabinet and on the yellow panel beside it (415, 6293,
/// 43319, 56987, 56996). `s` looks from the wall into the platform.
pub fn cabinet_words(b: &Batch, [d, x, f]: [f64; 3], s: f64) {
    if !ours(b) {
        return;
    }
    let doors = print(b, "GTX fire cabinet", 440., 600., 0.95, |p| {
        rect(p, "#d95f1e", 0., 0., 440., 600.);
        rect(p, "#a84712", 218., 150., 4., 450.);
        rect(p, "#a84712", 0., 148., 440., 4.);
        for (x, color) in [(150., "#b8242b"), (220., "#e8e4da"), (290., "#b8242b")] {
            p.set_fill_style(css(color));
            p.begin_path();
            p.arc(x, 86., 19., 0., PI * 2.);
            p.fill();
        }
        for (i, c) in ["소", "화", "기"].into_iter().enumerate() {
            write(p, c, 330., 250. + i as f64 * 96., 44., 70., "#f0b487", 700);
        }
        for k in 0..6 {
            rect(p, "#f0b487", 70., 230. + f64::from(k) * 26., 86. - f64::from(k % 3) * 18., 7.);
        }
    });
    b.face(doors, d, x + s * 0.102, f + 0.95, 1.09, 1.486, s * HALF, WHITE, 0.);
    let way = print(b, "GTX way out panel", 360., 840., 1., |p| way_out_words(p, 360., 840.));
    b.face(way, d + 1.5, x + s * 0.058, f + 1.25, 0.9, 2.1, s * HALF, WHITE, 0.);
}

/// What hangs on the wall half way between two name boards. From Unjeongjungang
/// to Seoul Station that is a dark board with lit maps and a yellow column
/// (43318, 6287, 9099, 56997). On the southern section panels lead to the exits
/// and to other lines beside a steel cabinet (45157, 2036, 43392, 43402). Tells
/// whether it stands there.
pub fn wall_board(b: &Batch, id: &str, [d, x, f]: [f64; 3], s: f64) -> bool {
    // No photograph shows the walls of Suseo.
    if !ours(b) || id == "X108" {
        return false;
    }
    let at = Spot { b, y: f, face: if s > 0. { Left } else { Right }, at: d, line: x };
    if id < "X107" {
        info_board(&at, 2.3);
        return true;
    }
    at.block(Mat::STEEL, [-0.98, 0.95, 0.], [0.66, 1.2, 0.05], 0xb9bcbd);
    at.block(Mat::RUBBER, [-0.98, 0.95, 0.05], [0.008, 1.16, 0.004], 0x5e6466);
    let way = print(b, "GTX way out panel", 360., 840., 1., |p| way_out_words(p, 360., 840.));
    let on = match id {
        "X109" => ("GTX other line Gyeonggang", "갈아타는 곳", "Transfer", "경강선", "#2a4b9b"),
        "X110" => ("GTX other line Bundang", "갈아타는 곳", "Transfer", "수인분당선", "#d9a21c"),
        _ => ("GTX other line SRT", "갈아타는 곳", "Transfer", "수서 고속열차", "#5b2f56"),
    };
    let other = print(b, on.0, 360., 840., 1., |p| {
        rect(p, "#33353d", 0., 0., 360., 840.);
        arrow(p, 180., 134., 60., -PI / 2., "#f4f3ef");
        write(p, on.1, 180., 280., 58., 310., "#f4f3ef", 700);
        write(p, on.2, 180., 344., 32., 200., "#d6d7da", 500);
        rect(p, on.4, 34., 420., 292., 92.);
        write(p, on.3, 180., 468., 50., 270., "#fff", 700);
    });
    for (u, key, color) in [(-0.12, way, AMBER), (0.78, other, SLATE)] {
        at.block(Mat::PAINT, [u, 1.25, 0.], [0.9, 2.1, 0.05], color);
        at.face(key, [u, 1.25, 0.054], [0.9, 2.1]);
    }
    true
}

/// Steel doors in the wall under the name boards of Seongnam: one below the right
/// end towards Dongtan (2884), one below either end towards Suseo (6893). Sizes
/// and places are read off by the length of the board. A door that a bench would
/// hide is left out: `mid` is the middle of the platform, from which the benches
/// are set out (`marks` in fitout.rs).
pub fn name_doors(b: &Batch, id: &str, [mid, d, x, f]: [f64; 4], s: f64, down: bool) {
    if !ours(b) || id != "X109" {
        return;
    }
    let at = Spot { b, y: f, face: if s > 0. { Left } else { Right }, at: d, line: x };
    let doors: &[f64] = if down { &[-1.56, 0.93] } else { &[1.52] };
    for &u in doors {
        let from_bench = (at.place(u, 0.)[0] - mid - 3.).rem_euclid(13.);
        if from_bench.min(13. - from_bench) < 1.4 {
            continue;
        }
        at.block(Mat::RUBBER, [u, 0.74, 0.], [0.66, 1.1, 0.012], 0x6b6e70);
        at.block(Mat::STEEL, [u, 0.74, 0.012], [0.62, 1.06, 0.014], 0xb4b3ae);
        at.block(Mat::RUBBER, [u - 0.24, 0.74, 0.026], [0.03, 0.14, 0.01], 0x3a3d40);
    }
}

/// Yellow board before the stairs with the numbers of the exits: 121; 415; 123; 124.
/// The others cannot be read.
pub fn exits(b: &Batch, id: &str) -> Option<Mat> {
    let numbers: &[&str] = match id {
        _ if !ours(b) => return None,
        "X101" => &["1", "2"],
        "X103" => &["1", "…", "8"],
        "X105" => &["1", "…", "7"],
        "X109" => &["1", "2", "3", "4", "5"],
        _ => return None,
    };
    Some(print(b, &format!("GTX exits {id}"), 1100., 200., 1.05, |p| {
        rect(p, "#f0bd16", 0., 0., 1100., 200.);
        arrow(p, 80., 100., 56., 0., "#26272a");
        for (i, n) in numbers.iter().enumerate() {
            let x = 210. + i as f64 * 82.;
            if *n == "…" {
                for o in [-18., 0., 18.] {
                    rect(p, "#26272a", x + o - 5., 95., 10., 10.);
                }
            } else {
                rect(p, "#26272a", x - 35., 60., 70., 80.);
                write(p, n, x, 103., 62., 56., "#f0bd16", 700);
            }
        }
        let from = 210. + numbers.len() as f64 * 82.;
        let mid = (from + 1100.) / 2.;
        write(p, "나가는 곳", mid, 82., 82., 1060. - from, "#26272a", 700);
        write(p, "Exit  出口", mid, 156., 38., 1060. - from, "#26272a", 500);
    }))
}

/// Green board at the ends of the platforms of Guseong that shows the way to the
/// emergency stairs, away from the doors (2036). It is seen at one end; the screens
/// (7362) speak of the stairs at the end of the platform. `x` is its middle, `s`
/// points from the track into the platform.
pub fn refuge(b: &Batch, id: &str, [d, x, f, roof]: [f64; 4], s: f64) {
    if !ours(b) || id != "X110" {
        return;
    }
    const GREEN: u32 = 0x149a5c;
    let y = f + 2.62;
    b.box_(Mat::PAINT, d, x, y, 1.86, 0.3, 0.09, GREEN);
    for (o, yaw) in [(-1., 0.), (1., PI)] {
        let right = -o * s * b.layout_sign(d) > 0.;
        let key = print(b, &format!("GTX emergency stairs {right}"), 1200., 180., 1., |p| {
            let at = |u: f64| if right { u } else { 1200. - u };
            rect(p, "#149a5c", 0., 0., 1200., 180.);
            write(p, "특별피난계단", at(430.), 70., 92., 640., "#ffffff", 700);
            write(p, "Emergency Stairs", at(430.), 142., 42., 560., "#ffffff", 500);
            rect(p, "#ffffff", at(890.) - 62., 22., 124., 136.);
            // Somebody who runs through a door.
            p.set_fill_style(css("#149a5c"));
            p.begin_path();
            p.arc(at(902.), 52., 13., 0., PI * 2.);
            p.fill();
            p.set_stroke_style(css("#149a5c"));
            p.set_line_width(13.);
            for limb in [[[894., 70.], [880., 104.]], [[880., 104.], [908., 116.]], [[908., 116.], [902., 144.]], [[880., 104.], [848., 128.]], [[892., 78.], [924., 88.]]] {
                p.begin_path();
                p.move_to(at(limb[0][0]), limb[0][1]);
                p.line_to(at(limb[1][0]), limb[1][1]);
                p.stroke();
            }
            arrow(p, at(1080.), 90., 60., if right { PI / 2. } else { -PI / 2. }, "#ffffff");
        });
        b.face(key, d + o * (0.049 + b.print_gap(d)), x, y, 1.82, 0.273, yaw, WHITE, 0.);
    }
    for o in [-0.7, 0.7] {
        b.box_(Mat::RUBBER, d, x + o, (roof + y + 0.15) / 2., 0.03, roof - y - 0.1, 0.03, 0x26282b);
    }
}

/// Two clear bags in a frame of black wire beside a bench (2900, 6287, 43319,
/// 7500, 2915, 123).
pub fn bins(b: &Batch, id: &str, [d, x, f]: [f64; 3], s: f64) {
    if !ours(b) || id > "X107" {
        return;
    }
    let q = x + s * 0.32;
    for o in [-0.24, 0.24] {
        b.box_(Mat::RUBBER, d + o, q, f + 0.8, 0.4, 0.05, 0.45, 0x1f2124);
        b.box_(Mat::GLASS, d + o, q, f + 0.44, 0.33, 0.66, 0.38, 0xdfe5e6);
        b.box_(Mat::PAINT, d + o, q, f + 0.2, 0.27, 0.18, 0.32, if o > 0. { 0xc9c4b8 } else { 0xaebcc4 });
        for (u, v) in [(-0.2, -0.17), (-0.2, 0.17), (0.2, -0.17), (0.2, 0.17)] {
            b.box_(Mat::RUBBER, d + o + u, q + v, f + 0.4, 0.022, 0.8, 0.022, 0x1f2124);
        }
    }
    b.box_(Mat::RUBBER, d, q, f + 0.09, 0.4, 0.025, 0.92, 0x1f2124);
}

/// Dark panel with lit maps and a yellow column with the exits (43318, 24428,
/// 23663, 46819).
fn info_board(s: &Spot, wide: f64) {
    let maps = print(s.b, "GTX area maps", 1024., 520., 1.15, |p| {
        rect(p, "#2f3138", 0., 0., 1024., 520.);
        rect(p, "#e9ebe4", 0., 0., 778., 520.);
        for k in 0..42 {
            let (col, row) = (f64::from(k % 7), f64::from(k / 7));
            let color = ["#dfe8d2", "#ece2d6", "#d8e2ea", "#f2eed8", "#e4dfe9"][((k * 7 + k / 7) % 5) as usize];
            rect(p, color, 8. + col * 110., 8. + row * 86., 98. - f64::from(k % 3) * 9., 76. - f64::from(k % 4) * 8.);
        }
        for (x, y, w, h, color) in
            [(0., 262., 778., 13., "#f0cf6a"), (330., 0., 13., 520., "#f0cf6a"), (0., 392., 778., 8., "#8f5fa8"), (560., 0., 34., 260., "#9fc3dc")]
        {
            rect(p, color, x, y, w, h);
        }
        rect(p, "#c8322b", 316., 250., 40., 40.);
        rect(p, "#f0bd16", 790., 0., 234., 520.);
        write(p, "나가는 곳", 907., 42., 42., 200., "#26272a", 700);
        for k in 0..9 {
            let y = 88. + f64::from(k) * 46.;
            rect(p, "#26272a", 806., y, 30., 30.);
            rect(p, "#5a4f22", 848., y + 4., 150. - f64::from((k * 5) % 4) * 26., 8.);
            rect(p, "#5a4f22", 848., y + 18., 120. - f64::from((k * 3) % 4) * 22., 6.);
        }
    });
    let head = print(s.b, "GTX information head", 1024., 96., 1.05, |p| {
        rect(p, "#33353d", 0., 0., 1024., 96.);
        write(p, "종합안내도", 176., 40., 46., 260., "#f4f3ef", 700);
        write(p, "Information", 150., 78., 24., 200., "#c9cad0", 500);
    });
    let k = wide - 0.1;
    s.block(Mat::PAINT, [0., 1.14, 0.], [wide, 2.28, 0.09], SLATE);
    s.face(head, [0., 2.14, 0.094], [k, k * 0.09375]);
    // Below the head, however wide the board is.
    s.face(maps, [0., js::min(1.4, 2.13 - k * (0.09375 + 0.5078) / 2.), 0.094], [k, k * 0.5078]);
}

// ---- Ticket halls ----

/// Halls with a field of timber slats over the middle: 5, 18446, 24387; 20219,
/// 24428, 24429; 43328; 135, 24633. The colour of the slats comes with it.
fn timber(id: &str) -> Option<u32> {
    Some(match id {
        "X101" => 0xa9825f,
        "X102" => 0xb09a80,
        "X103" => 0xb08a5c,
        "X106" => 0x9c8064,
        _ => return None,
    })
}
/// From the middle of the hall to the edge of the slats.
const FIELD: f64 = 1.6;
const DROP: f64 = 0.13;
pub fn slatted(b: &Batch, id: &str) -> bool {
    ours(b) && timber(id).is_some()
}
/// Whether slats hang over this place across the hall.
pub fn covered(b: &Batch, id: &str, room: &Room, x: f64) -> bool {
    slatted(b, id) && js::abs(x - (room.left + room.right) / 2.) < FIELD + 0.35
}
/// Slats along the way with one line of light among them (135, 18446). Tells
/// where the ordinary lamps are left out.
pub fn ceiling(b: &Batch, id: &str, room: &Room) -> Option<Skip> {
    let tone = timber(id)?;
    let &Room { left, right, a, z, top, .. } = room;
    let mid = (left + right) / 2.;
    let (u, v) = (a + 0.25, z - 0.25);
    b.sweep(Mat::BASE, u, v, &[P(mid - FIELD, top - 0.008), P(mid + FIELD, top - 0.008)], 0x5a544d, 1., 3.2);
    let n = js::round(FIELD * 2. / 0.2);
    for i in js::range_to(0., n) {
        let x = mid - FIELD + i * 0.2;
        // Room for the light.
        if js::abs(x - mid) < 0.15 {
            continue;
        }
        let (l, r) = (x - 0.035, x + 0.035);
        // One sheet for each side, or the light runs round the edges as on a pipe.
        let low = top - DROP;
        for side in [[P(l, top), P(l, low)], [P(l, low), P(r, low)], [P(r, low), P(r, top)]] {
            b.sweep(Mat::PAINT, u, v, &side, tint(tone, 1.25), 1., 3.2);
        }
    }
    for d in [u, v] {
        b.box_(Mat::PAINT, d, mid, top - DROP / 2., FIELD * 2. + 0.07, DROP, 0.04, tint(tone, 1.1));
    }
    b.sweep(Mat::STEEL, u + 0.1, v - 0.1, &[P(mid - 0.1, top), P(mid - 0.1, top - 0.1), P(mid + 0.1, top - 0.1), P(mid + 0.1, top)], 0xc6c9c8, 1., 3.2);
    b.sweep(Mat::LAMP, u + 0.15, v - 0.15, &[P(mid - 0.07, top - 0.108), P(mid + 0.07, top - 0.108)], 0xf4f1e8, 1., 3.2);
    Some(Box::new(move |_, x| js::abs(x - mid) < FIELD + 0.4))
}

/// Two black machines that sell tickets and a narrow one that adds to cards,
/// with fares and a map on the wall above and beside them (43334, 43345, 43332,
/// 5). They start at `from` along the left wall. The one of Dongtan has a purple
/// case (43417, 43409, 43415). Tells whether this line has machines of its own.
pub fn tickets(b: &Batch, id: &str, [left, y, from]: [f64; 3], fits: impl Fn(f64, f64) -> bool) -> bool {
    if !ours(b) {
        return false;
    }
    const DEEP: f64 = 0.66;
    let sale = print(b, "GTX ticket machine", 384., 832., 1., |p| {
        rect(p, "#1f2126", 0., 0., 384., 832.);
        write(p, "승차권 발매 · 교통카드 충전", 192., 34., 25., 340., "#f4f3ef", 700);
        rect(p, "#e9edf0", 22., 66., 340., 196.);
        for (i, color) in ["#7fb84a", "#8d5fa8", "#d9782f", "#3f8fc0"].into_iter().enumerate() {
            rect(p, color, 36. + i as f64 * 80., 126., 70., 84.);
        }
        rect(p, "#b8242b", 150., 300., 84., 58.);
        rect(p, "#101114", 30., 300., 96., 58.);
        rect(p, "#e0922a", 36., 402., 78., 62.);
        rect(p, "#101114", 258., 300., 96., 164.);
        rect(p, "#4a4e55", 270., 316., 72., 30.);
        rect(p, "#5a5e66", 0., 560., 384., 6.);
        rect(p, "#0f1013", 100., 610., 184., 86.);
        rect(p, "#6c7078", 114., 624., 156., 40.);
    });
    let charge = print(b, "GTX card machine", 288., 832., 1., |p| {
        rect(p, "#1f2126", 0., 0., 288., 832.);
        write(p, "교통카드 충전기", 144., 34., 25., 250., "#f4f3ef", 700);
        rect(p, "#dfe7f2", 96., 80., 160., 220.);
        rect(p, "#3f6fb8", 96., 80., 160., 44.);
        rect(p, "#7a4a9a", 24., 220., 56., 70.);
        rect(p, "#b8242b", 40., 350., 80., 56.);
        rect(p, "#101114", 160., 350., 96., 90.);
        rect(p, "#5b2f86", 0., 470., 288., 60.);
        rect(p, "#0f1013", 70., 610., 148., 80.);
    });
    let shell = if id == "X111" { 0x4a2347 } else { 0x25272c };
    let mut d = from;
    let mut last = None;
    for (long, key) in [(0.86, sale), (0.86, sale), (0.62, charge)] {
        let mid = d + long / 2.;
        d += long;
        if !fits(mid, long / 2.) {
            continue;
        }
        b.box_(Mat::PAINT, mid, left + DEEP / 2., y + 0.96, DEEP, 1.88, long - 0.02, shell);
        b.face(key, mid, left + DEEP + 0.005, y + 0.96, long - 0.05, 1.8, HALF, WHITE, 0.);
        last = Some(mid + long / 2.);
    }
    let Some(end) = last else { return true };
    let (mid, long) = ((from + end) / 2., end - from);
    b.box_(Mat::STEEL, mid, left + DEEP / 2., y + 0.012, DEEP + 0.05, 0.024, long + 0.05, 0x9da3a5);
    if long < 2. {
        return true;
    }
    let maps = print(b, "GTX fares and line map", 1024., 340., 1.05, |p| {
        rect(p, "#33353d", 0., 0., 1024., 340.);
        for (x, title) in [(16., "수도권 노선도"), (520., "운임 안내")] {
            rect(p, "#eef0ee", x, 66., 488., 258.);
            write(p, title, x + 130., 36., 32., 240., "#f4f3ef", 700);
        }
        for (k, color) in ["#0052a4", "#ef7c1c", "#00a5de", "#996cac", "#747f00", "#8f3f78"].into_iter().enumerate() {
            let k = k as f64;
            rect(p, color, 40., 96. + k * 34., 380. - k * 26., 7.);
            rect(p, color, 90. + k * 58., 90., 7., 210. - k * 12.);
        }
        rect(p, "#8f3f78", 550., 190., 420., 9.);
        for k in 0..9 {
            rect(p, "#5b2f86", 548. + f64::from(k) * 52., 182., 14., 25.);
            rect(p, "#8f949a", 544. + f64::from(k) * 52., 226., 30., 7.);
            rect(p, "#8f949a", 544. + f64::from(k) * 52., 242., 24., 7.);
        }
    });
    let w = long - 0.06;
    let h = w * 340. / 1024.;
    let level = y + 1.98 + h / 2.;
    if h < 0.86 {
        b.box_(Mat::PAINT, mid, left + 0.03, level, 0.06, h + 0.04, w + 0.04, SLATE);
        b.face(maps, mid, left + 0.064, level, w, h, HALF, WHITE, 0.);
    }
    let table = print(b, "GTX discount table", 256., 832., 1., |p| {
        rect(p, "#f2f1f4", 0., 0., 256., 832.);
        rect(p, "#5b2f86", 0., 0., 256., 44.);
        write(p, "할인", 128., 96., 62., 200., "#33353d", 700);
        for k in 0..5 {
            let y = 160. + f64::from(k) * 118.;
            rect(p, if k % 2 == 0 { "#d3def0" } else { "#e2d8ec" }, 16., y, 224., 100.);
            rect(p, "#4a5a8a", 32., y + 26., 90. - f64::from(k % 3) * 14., 12.);
            rect(p, "#4a5a8a", 150., y + 40., 66., 20.);
        }
        rect(p, "#5b2f86", 0., 790., 256., 42.);
    });
    if fits(from - 0.32, 0.2) {
        b.box_(Mat::PAINT, from - 0.32, left + 0.012, y + 1.12, 0.024, 1.34, 0.42, 0xf2f1f4);
        b.face(table, from - 0.32, left + 0.026, y + 1.12, 0.41, 1.33, HALF, WHITE, 0.);
    }
    true
}

/// Called when the common hall stands. Its map on the left wall stays away on
/// this line, see concourse.rs.
pub fn hall(b: &Batch, id: &str, upper: &Upper, room: &Room) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let hall = upper.hall;
    // Metres from the gates to the middle of a piece, and its width.
    let put = |face: Face, near: f64, wide: f64, draw: &dyn Fn(&Spot)| {
        let (d, half) = (hall.gate + near, wide / 2.);
        // The staff room takes the far end of the right wall.
        let (i, end, line) = if face == Left { (0, hall.z - 0.3, hall.left) } else { (1, hall.z - 4.95, hall.right) };
        if d - half > hall.a + 0.1 && d + half < end && (upper.bare)(d, half, i) {
            draw(&Spot { b, y: hall.y, face, at: d, line });
        }
    };
    // 5, 135.
    if matches!(id, "X101" | "X106") {
        put(Left, -1.65, 0.7, &post_screen);
    }
    // 43318, 24428, 23663, 46819.
    put(Left, 9.85, 2.9, &|s| info_board(s, 2.9));
    match id {
        // 24634, 25380.
        "X106" => put(Left, 6.25, 2.1, &three_ways),
        // 24431; 18441; 43333; 23664.
        "X101" | "X102" | "X103" | "X110" => put(Left, 6.3, 0.9, &tall_way_out),
        _ => {}
    }
    if id == "X103" {
        put(Left, 13.6, 3.5, &slat_relief);
    }
    let mut walls = Walls::new(b, upper);
    let mut on_end = |wide: f64, draw: fn(&Spot)| {
        if let Some(s) = walls.slot(End, 0., wide) {
            draw(&s);
        }
    };
    match id {
        // 24429, 24428; 43328.
        "X102" | "X103" => on_end(2.6, green_wall),
        // 43414, 43416, 43415.
        "X111" => on_end(3.3, night_wall),
        _ => {}
    }
    match id {
        "X101" => planters(b, upper, room),
        "X110" => {
            loops(b, room);
            stone_posts(b, upper, room);
        }
        _ => {}
    }
    // 23665, 23664; 18631, 18630, 24634.
    if matches!(id, "X106" | "X110") {
        floor_words(b, room);
    }
}

/// The black screen on a steel foot beside the gates (5).
fn post_screen(s: &Spot) {
    let key = print(s.b, "GTX gate kiosk", 288., 640., 1.05, |p| {
        rect(p, "#17181b", 0., 0., 288., 640.);
        write(p, "교통카드 정산 · 충전기", 144., 40., 22., 250., "#f4f3ef", 700);
        rect(p, "#dfe3ea", 58., 90., 172., 260.);
        rect(p, "#f7f8f9", 74., 130., 140., 160.);
        rect(p, "#5b2f86", 74., 130., 140., 34.);
        rect(p, "#2f3138", 60., 390., 90., 60.);
        rect(p, "#7fd06a", 196., 396., 26., 34.);
        rect(p, "#8f3f78", 0., 540., 144., 60.);
        rect(p, "#2f6fb8", 144., 540., 144., 60.);
    });
    s.block(Mat::STEEL, [0., 0.31, 0.], [0.66, 0.62, 0.42], STEEL);
    s.block(Mat::PAINT, [0., 1.3, 0.04], [0.62, 1.36, 0.34], 0x1d1f23);
    s.face(key, [0., 1.3, 0.385], [0.59, 1.311]);
}
fn tall_way_out(s: &Spot) {
    let key = print(s.b, "GTX way out panel", 360., 840., 1., |p| way_out_words(p, 360., 840.));
    s.block(Mat::PAINT, [0., 1.25, 0.], [0.9, 2.1, 0.03], AMBER);
    s.face(key, [0., 1.25, 0.034], [0.9, 2.1]);
}
/// Panels to the airport railway and Line 4 beside the yellow one (24634).
fn three_ways(s: &Spot) {
    let sheet = |i: usize| {
        let (name, tone, line, end) =
            [("GTX way to the airport railway", "#2f62ae", "공항철도", "Airport"), ("GTX way to Line 4", "#2f8fd0", "4호선", "Line 4")][i];
        print(s.b, name, 280., 840., 1., |p| {
            rect(p, tone, 0., 0., 280., 840.);
            arrow(p, 140., 120., 48., PI / 2., "#fff");
            p.set_stroke_style(css("#fff"));
            p.set_line_width(5.);
            p.begin_path();
            p.arc(140., 262., 54., 0., PI * 2.);
            p.stroke();
            write(p, if i == 0 { "공항" } else { "4" }, 140., 265., if i == 0 { 38. } else { 66. }, 90., "#fff", 700);
            write(p, "타는 곳", 140., 382., 54., 240., "#fff", 700);
            write(p, "Tracks", 140., 440., 30., 160., "#fff", 500);
            write(p, line, 140., 540., 40., 230., "#fff", 600);
            write(p, end, 140., 588., 24., 200., "#fff", 500);
        })
    };
    for (u, key, color) in [(-0.7, sheet(0), 0x2f62ae), (0., sheet(1), 0x2f8fd0)] {
        s.block(Mat::PAINT, [u, 1.25, 0.], [0.7, 2.1, 0.03], color);
        s.face(key, [u, 1.25, 0.034], [0.7, 2.1]);
    }
    let way = print(s.b, "GTX way out panel narrow", 280., 840., 1., |p| way_out_words(p, 280., 840.));
    s.block(Mat::PAINT, [0.7, 1.25, 0.], [0.7, 2.1, 0.03], AMBER);
    s.face(way, [0.7, 1.25, 0.034], [0.7, 2.1]);
}
/// Slats of light wood of many lengths behind a thin purple rail (43324, 43326).
fn slat_relief(s: &Spot) {
    s.block(Mat::PAINT, [0., 1.5, 0.], [3.4, 1.3, 0.02], 0xe3e3e2);
    let rng = random(43324.);
    for i in 0..44 {
        let u = -1.5 + f64::from(i) * 0.07;
        // Three fields, the one in the middle darker and closer.
        let field = i / 15;
        let tone: u32 = [0xc09a5a, 0x8f7a58, 0xc8a566][(field as usize).min(2)];
        let high = 0.56 + rng.next() * 0.14 + if field == 1 { 0. } else { 0.06 };
        s.block(Mat::PAINT, [u, 1.5 + (rng.next() - 0.5) * 0.06, 0.02], [0.028, high, 0.05 + rng.next() * 0.09], tone);
    }
    s.block(Mat::PAINT, [0.05, 1.44, 0.165], [3.3, 0.035, 0.02], PINK);
    for u in [-1.5, 0., 1.6] {
        s.block(Mat::STEEL, [u + 0.02, 1.44, 0.02], [0.02, 0.02, 0.145], STEEL);
    }
}
/// A wall of leaves in a dark frame (24429, 43328).
fn green_wall(s: &Spot) {
    let key = print(s.b, "GTX green wall", 768., 704., 0.8, |p| {
        rect(p, "#16240f", 0., 0., 768., 704.);
        let rng = random(24429.);
        for i in 0..1500 {
            let ink = ["#2f5a1f", "#3f7a2a", "#264a1c", "#5a9436", "#1f3a16", "#7aa84a"][(rng.next() * 5.99) as usize];
            let r = 5. + rng.next() * 11.;
            // The brightest leaves lie on top.
            p.set_fill_style(css(if i < 900 && ink == "#7aa84a" { "#3f7a2a" } else { ink }));
            p.begin_path();
            p.arc(rng.next() * 768., rng.next() * 704., r, 0., PI * (1.1 + rng.next() * 0.9));
            p.fill();
        }
    });
    s.block(Mat::PAINT, [0., 1.26, 0.], [2.5, 2.3, 0.08], 0x2a2d2b);
    s.face(key, [0., 1.26, 0.085], [2.4, 2.2]);
}
/// Purple panels with points of light and a dark board that leads back to the
/// trains (43414, 43415, 43416).
fn night_wall(s: &Spot) {
    let key = print(s.b, "GTX night wall", 1024., 768., 0.95, |p| {
        rect(p, "#3b2a78", 0., 0., 1024., 768.);
        for i in 0..32 {
            rect(p, if i % 2 == 0 { "#402c7f" } else { "#372871" }, f64::from(i) * 32., 0., 31., 768.);
        }
        let rng = random(43414.);
        for i in 0..90 {
            let (x, y) = (rng.next() * 1024., rng.next() * 768.);
            let r = if i % 11 == 0 { 7. } else { 1.6 + rng.next() * 2. };
            p.set_fill_style(css(if i % 11 == 0 { "#6a63d8" } else { "#a9b4f2" }));
            p.begin_path();
            p.arc(x, y, r, 0., PI * 2.);
            p.fill();
        }
        rect(p, "#2b2d44", 90., 236., 844., 330.);
        arrow(p, 210., 400., 62., -PI / 2., "#f4f3ef");
        write(p, "GTX-A", 440., 380., 92., 300., "#f4f3ef", 700);
        write(p, "타는 곳", 748., 380., 84., 300., "#f4f3ef", 700);
        write(p, "Tracks", 600., 480., 40., 200., "#d6d7da", 500);
    });
    s.block(Mat::PAINT, [0., 1.33, 0.], [3.2, 2.4, 0.04], 0x3b2a78);
    s.face(key, [0., 1.33, 0.044], [3.2, 2.4]);
}

/// Timber round the columns out of the gates, with lit slots and a white tub
/// with plants to sit on (18450). The columns are square.
fn planters(b: &Batch, upper: &Upper, room: &Room) {
    let &Room { left, right, z, gate, y, lane, .. } = room;
    let slats = print(b, "GTX timber cladding", 256., 512., 0.95, |p| {
        rect(p, "#5f4326", 0., 0., 256., 512.);
        for i in 0..11 {
            rect(p, if i % 3 == 0 { "#c79a62" } else { "#b98a52" }, 2. + f64::from(i) * 23.2, 0., 17., 512.);
        }
    });
    const TUB: f64 = 1.02;
    for &[d, x, r, h] in upper.posts {
        let beside = js::min(x - left, right - x);
        // Clear of the machines, the tactile path and the way along the wall.
        if d < gate + 3. || d + TUB > z - 3.5 || js::abs(x - lane) < TUB + 0.4 || beside < TUB + 1.75 || h < 2.6 {
            continue;
        }
        let half = r * 0.8 + 0.05;
        b.box_(Mat::PAINT, d, x, y + 1.35, half * 2., 1.9, half * 2., 0x5f4326);
        for (dd, dx, yaw) in [(-1., 0., 0.), (1., 0., PI), (0., 1., HALF), (0., -1., -HALF)] {
            let q = half + 0.004;
            b.face(slats, d + dd * q, x + dx * q, y + 1.35, half * 2., 1.9, yaw, WHITE, 0.);
            let q = half + 0.02;
            let (w, l) = if dx == 0. { (0.06, 0.03) } else { (0.03, 0.06) };
            b.box_(Mat::LIGHT, d + dd * q, x + dx * q, y + 1.8, w, 0.42, l, 0xffe2b0);
        }
        b.pole(Mat::PAINT, d, x, y + 0.05, TUB - 0.09, 0.1, 0x8d8b87);
        b.pole(Mat::PAINT, d, x, y + 0.25, TUB, 0.32, 0xe6e4de);
        b.pole(Mat::PAINT, d, x, y + 0.415, TUB - 0.3, 0.02, 0x3a3026);
        let rng = random(18450. + d);
        for i in 0..26 {
            let t = f64::from(i) / 26. * PI * 2.;
            let out = half * 1.3 + rng.next() * js::max(0.04, TUB - 0.42 - half * 1.3);
            let size = 0.13 + rng.next() * 0.13;
            let green: u32 = [0x3f6b2c, 0x2f5524, 0x567f35][i as usize % 3];
            b.place(&BALL, Mat::PAINT, d + js::cos(t) * out, x + js::sin(t) * out, y + 0.45 + size * 0.3, size, size * 0.9, size, green);
        }
    }
}
/// Oblongs of light in the black ceiling between the long lines (23664, 23665, 23666).
fn loops(b: &Batch, room: &Room) {
    let &Room { left, right, a, z, gate, top, .. } = room;
    let rows = js::max(3., js::round((right - left) / 3.4));
    let pitch = (right - left) / rows;
    const LONG: f64 = 2.1;
    const T: f64 = 0.05;
    let h = top - 0.05;
    let bar = |u: f64, v: f64, l: f64, r: f64| b.sweep(Mat::LAMP, u, v, &[P(l, h), P(r, h)], 0xf6f4ec, 1., 3.2);
    let first = -js::floor((gate - a - LONG - 0.5) / 5.4);
    for k in js::range_to(first, js::floor((z - gate - LONG - 0.5) / 5.4)) {
        let d = gate + k * 5.4;
        for i in js::range(1., rows) {
            let x = left + pitch * i;
            let w = pitch / 2. - 0.42;
            for s in [-1., 1.] {
                bar(d - LONG, d + LONG, x + s * w - T, x + s * w + T);
                bar(d + s * LONG - T, d + s * LONG + T, x - w + T, x + w - T);
            }
        }
    }
}
/// Dark stone with level joints, a slot of light and a pale ring in the floor (23663).
fn stone_posts(b: &Batch, upper: &Upper, room: &Room) {
    let y = room.y;
    for &[d, x, r, h] in upper.posts {
        b.pole(Mat::BASE, d, x, y + 0.004, r + 0.3, 0.008, 0xb3aaa0);
        for at in [0.62, 1.24, 1.86, 2.48] {
            b.hoop(Mat::BASE, d, x, y + at, r + 0.003, 0.012, 0x35312f);
        }
        for s in [-1., 1.] {
            b.box_(Mat::LIGHT, d + s * (r + 0.012), x, y + js::min(2.3, h - 0.45), 0.05, 0.8, 0.03, 0xfdfbf3);
        }
    }
}
/// Purple strips in the floor that lead to the gates, beside the tactile path
/// (23665, 23664, 18631, 24634).
fn floor_words(b: &Batch, room: &Room) {
    let &Room { left, right, z, gate, y, lane, .. } = room;
    let key = print(b, "GTX floor strip", 256., 900., 0.95, |p| {
        rect(p, "#7a3f94", 0., 0., 256., 900.);
        arrow(p, 128., 130., 74., 0., "#f4f3ef");
        write(p, "GTX-A", 128., 300., 58., 220., "#f4f3ef", 700);
        write(p, "타는 곳", 128., 400., 58., 230., "#f4f3ef", 700);
        write(p, "Tracks", 128., 466., 32., 160., "#e5dcec", 500);
        for k in 0..3 {
            arrow(p, 128., 620. + f64::from(k) * 90., 44., 0., "#b48cc6");
        }
    });
    let x = if lane - 0.75 > left + 0.6 { lane - 0.75 } else { lane + 0.75 };
    let d = gate + 3.4;
    if x < right - 0.6 && d + 1. < z - 3.6 {
        // Read by those who come from the street.
        b.face(key, d, x, y + 0.007, 0.56, 1.97, PI, WHITE, -HALF);
    }
}

// ---- Street exits ----

#[derive(Clone, Copy, PartialEq)]
enum Kit {
    /// White roof with a purple edge.
    Canopy,
    /// Block of stone panels with the name on top.
    Gatehouse,
    /// Pale portal that leans outwards.
    Portal,
}
fn kit(e: &Entrance) -> Option<Kit> {
    if WEB_LOOK {
        return None;
    }
    Some(match e.station {
        "킨텍스" | "운정중앙" => Kit::Canopy,
        "성남" => Kit::Gatehouse,
        "동탄" => Kit::Portal,
        _ => return None,
    })
}
/// Exits under a roof of this file, see `own_hood` in line2_mouths.rs.
pub fn own(e: &Entrance) -> bool {
    kit(e).is_some()
}
/// Pale panels line the stairs (18441, 18487, 45158, 43412).
pub fn lining(e: &Entrance) -> Option<u32> {
    kit(e).map(|kind| if kind == Kit::Portal { 0xb9b2a8 } else { 0xdadbd8 })
}
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    match kit(e) {
        Some(Kit::Canopy) => canopy(b, e, s),
        Some(Kit::Gatehouse) => gatehouse(b, e, s),
        Some(Kit::Portal) => portal(b, e, s),
        None => {}
    }
}
/// Blocks beside the steps. Not where people turn to the side at once.
pub fn approach(b: &Batch, e: &Entrance, s: &Site) {
    match kit(e) {
        Some(Kit::Canopy) => flanks(b, e, s, 1.45, 0.6),
        Some(Kit::Gatehouse) => flanks(b, e, s, 1.7, 0.42),
        Some(Kit::Portal) => flanks(b, e, s, 1.3, 0.5),
        None => {}
    }
}
const GRANITE: u32 = 0xb4b1ac;
/// How far a piece may stand out over the free ground beside the exit.
fn beside(e: &Entrance, most: f64) -> f64 {
    js::max(0., js::min(most, js::min(e.apron[0], e.apron[1]) - 0.05))
}
/// Name and number on a dark or blue board, `v` the front of it.
fn name_board(b: &Batch, e: &Entrance, s: &Site, [h, v]: [f64; 2], width: f64, ground: u32) {
    // The blue boards of Seongnam name both lines and carry a white number.
    let both = e.station == "성남";
    let ground = if both { 0x24459b } else { ground };
    let paper = format!("#{ground:06x}");
    let key = print(b, &format!("GTX exit board {} {}", e.station, e.exit), 1024., 112., 1.05, |p| {
        rect(p, &paper, 0., 0., 1024., 112.);
        rect(p, "#8f3f78", 26., 26., 60., 60.);
        write(p, "A", 56., 58., 46., 50., "#fff", 700);
        if both {
            rect(p, "#1f8fd0", 98., 26., 92., 60.);
            write(p, "경강", 144., 58., 38., 84., "#fff", 700);
        }
        write(p, e.station, 440., 58., 62., 300., "#f4f3ef", 700);
        write(p, e.en, 660., 62., 26., 170., "#d6d7da", 500);
        if e.exit.is_empty() {
            write(p, "출입구", 920., 58., 42., 160., "#f4f3ef", 600);
        } else {
            write(p, "출입구", 860., 58., 28., 100., "#f4f3ef", 600);
            if !both {
                rect(p, "#f0bd16", 926., 14., 84., 84.);
            }
            write(p, e.exit, 968., 60., 68., 74., if both { "#fff" } else { "#26272a" }, 700);
        }
    });
    let high = width * 112. / 1024.;
    (s.block)(Mat::RUBBER, 0., h, v + 0.05, width + 0.05, high + 0.05, 0.1, ground);
    (s.block)(key, 0., h, v - 0.004, width, high, 0.006, 0xffffff);
}
/// Low blocks of granite on both sides of the steps (23884, 23885, 45224).
fn flanks(b: &Batch, e: &Entrance, s: &Site, long: f64, top: f64) {
    let front = -e.length / 2.;
    let (near, far) = (front + 0.2, front - js::min(long, e.apron[2] - 0.5));
    let half = js::min(0.2, js::max(0.1, beside(e, 0.4) - 0.02));
    for side in [-1., 1.] {
        let mid = side * (e.width / 2. + half - 0.1);
        let low = js::min((s.ground)(mid, near), (s.ground)(mid, far)) - 0.3;
        if !low.is_finite() || low < -3. {
            continue;
        }
        let cut = |v: f64| [[mid - half, low, v], [mid - half, top, v], [mid + half, top, v], [mid + half, low, v]];
        prism(b, s, Mat::BASE, cut(far), cut(near), GRANITE);
        let lid = |v: f64| [[mid - half - 0.02, top, v], [mid - half - 0.02, top + 0.05, v], [mid + half + 0.02, top + 0.05, v], [mid + half + 0.02, top, v]];
        prism(b, s, Mat::BASE, lid(far - 0.02), lid(near), 0xc6c3bd);
    }
}
/// A flat white roof that rises a little to the street, with a purple band all
/// round, round posts that lean outwards, frosted panes and a dark board on two
/// rods (23882, 23884, 23885, 23886, 47085, 24427, 18484; 24383 at
/// Unjeongjungang).
fn canopy(b: &Batch, e: &Entrance, s: &Site) {
    let block = s.block;
    let (front, back) = (-e.length / 2., e.length / 2.);
    let edge = e.width / 2. - 0.13;
    let out = e.width / 2. + beside(e, 0.42);
    let v0 = front - js::max(0.2, js::min(1.25, e.apron[2] - 0.5));
    let v1 = back + js::max(0., js::min(0.3, e.apron[3] - 0.1));
    let under = |v: f64| 2.98 + 0.34 * (v1 - v) / (v1 - v0);
    let layer = |[l, h]: [f64; 2], grow: f64, color: u32| {
        let cut = |v: f64| {
            let (low, high) = (under(v) + l, under(v) + h);
            [[-out - grow, low, v], [-out - grow, high, v], [out + grow, high, v], [out + grow, low, v]]
        };
        prism(b, s, Mat::PAINT, cut(v0 - grow), cut(v1 + grow), color);
    };
    layer([0., 0.09], 0., 0xe9e8e3);
    layer([0.09, 0.31], -0.02, PINK);
    layer([0.31, 0.38], 0., 0xe9e8e3);
    // Joints between the panels under the front.
    for k in [-1., 0., 1.] {
        let u = k * out * 0.5;
        b.rod(Mat::PAINT, (s.point)(u, under(v0) - 0.001, v0 + 0.05), (s.point)(u, under(front) - 0.001, front), 0.006, 0x9da09d, 0.);
    }
    for side in [-1., 1.] {
        let lean = js::min(0.26, out - edge - 0.14);
        b.rod(Mat::PAINT, (s.point)(side * edge, 0.95, front + 0.24), (s.point)(side * (edge + lean), under(front) + 0.02, front + 0.1), 0.115, 0xe3e1da, 0.);
        block(Mat::BASE, side * edge, 0.52, front + 0.24, 0.32, 1.04, 0.44, GRANITE);
        panes(b, s, side * edge, front + 0.6, back, &|v| under(v) + 0.02, 0xd6d9d4);
        // Dots make the panes milky from both sides.
        for v in js::upto(front + 0.75, back - 0.7, 1.45) {
            let to = js::min(back - 0.12, v + 1.2);
            block(Mat::GLASS, side * (edge - 0.03), 1.9, (v + to) / 2., 0.01, 1.6, to - v, 0xe2efe6);
        }
        block(Mat::LAMP, side * edge * 0.48, under(front - 0.2) - 0.006, front - 0.2, 0.14, 0.012, 0.14, 0xfdf8e8);
        for v in js::upto(front + 1.6, back - 0.5, 1.6) {
            block(Mat::LAMP, side * edge * 0.48, under(v) - 0.006, v, 0.14, 0.012, 0.14, 0xfdf8e8);
        }
    }
    let high = under(back) - 1.03;
    block(Mat::GLASS, 0., 1.05 + high / 2., back - 0.1, e.width - 0.3, high, 0.012, 0xcfe3d8);
    let wide = js::min(2.7, e.width * 0.68);
    let v = front + 0.3;
    name_board(b, e, s, [2.62, v], wide, SLATE);
    let care = print(b, "GTX escalator care", 512., 96., 1.05, |p| {
        rect(p, "#26272a", 0., 0., 512., 96.);
        for i in 0..5 {
            p.set_fill_style(css("#e8a02a"));
            p.begin_path();
            p.arc(56. + f64::from(i) * 100., 48., 36., 0., PI * 2.);
            p.fill();
            rect(p, "#26272a", 46. + f64::from(i) * 100., 28., 20., 40.);
        }
    });
    block(Mat::RUBBER, 0., 2.34, v + 0.07, 0.9, 0.17, 0.06, 0x26272a);
    block(care, 0., 2.34, v + 0.036, 0.88, 0.165, 0.006, 0xffffff);
    for u in [-wide * 0.34, wide * 0.34] {
        let (from, to) = (2.62 + wide * 0.056, under(v) + 0.01);
        block(Mat::STEEL, u, (from + to) / 2., v + 0.05, 0.03, js::max(0.02, to - from), 0.03, 0x4a4d52);
    }
    // Someone who walks in has the local +u on the left. The pillar stands left
    // of the mouth at exits 2 and 5 and right of it at exit 1 (23884, 23885, 23882).
    let side = if e.exit == "1" { -1. } else { 1. };
    pillar(b, e, s, side, true);
}
/// Dark pillar with the number and the name, under a purple cube
/// (23884, 23885, 23886, 23882), or with a purple head (45223, 24117).
fn pillar(b: &Batch, e: &Entrance, s: &Site, side: f64, cube: bool) {
    let room = if side > 0. { e.apron[1] } else { e.apron[0] };
    let front = -e.length / 2.;
    // Beside the steps, clear of the ground that other things may stand on.
    let u = side * (e.width / 2. + js::min(0.95, room - 0.24));
    let v = front - js::min(1.9, e.apron[2] - 0.6);
    let y = (s.ground)(u, v);
    if room < 0.8 || !y.is_finite() || js::abs(y) > 3. {
        return;
    }
    let key = print(b, &format!("GTX exit pillar {} {}", e.station, e.exit), 160., 1024., 1., |p| {
        rect(p, "#2f3138", 0., 0., 160., 1024.);
        if !cube {
            rect(p, "#8f3f78", 0., 0., 160., 220.);
            write(p, "GTX-A", 80., 170., 38., 140., "#fff", 700);
        }
        // A plain front view of a train.
        rect(p, "#f4f3ef", 48., 30., 64., 66.);
        rect(p, if cube { "#2f3138" } else { "#8f3f78" }, 56., 40., 48., 24.);
        rect(p, "#f4f3ef", 42., 104., 76., 7.);
        let mut top = if cube { 150. } else { 250. };
        if !e.exit.is_empty() {
            rect(p, "#f0bd16", 40., top, 80., 84.);
            write(p, e.exit, 80., top + 45., 70., 70., "#26272a", 700);
            write(p, "출입구", 80., top + 112., 26., 120., "#f4f3ef", 600);
            top += 150.;
        }
        for c in e.station.chars() {
            write(p, c.encode_utf8(&mut [0; 4]), 80., top + 44., 78., 110., "#f4f3ef", 700);
            top += 92.;
        }
        write(p, e.en, 80., top + 24., 22., 146., "#c9cad0", 500);
    });
    let block = s.block;
    block(Mat::RUBBER, u, y + 0.3, v, 0.4, 0.6, 0.4, 0x2a2c32);
    block(Mat::RUBBER, u, y + 2.05, v, 0.38, 2.9, 0.38, 0x2f3138);
    block(key, u, y + 2.2, v, 0.392, 2.5, 0.392, 0xffffff);
    if !cube {
        return;
    }
    block(Mat::RUBBER, u, y + 3.56, v, 0.2, 0.16, 0.2, 0x202226);
    let face = print(b, "GTX exit cube", 256., 256., 1.05, |p| {
        rect(p, "#8a2f74", 0., 0., 256., 256.);
        write(p, "GTX", 128., 104., 88., 220., "#fff", 700);
        write(p, "A", 128., 184., 60., 80., "#fff", 500);
    });
    block(face, u, y + 4., v, 0.74, 0.72, 0.74, 0xffffff);
    // The point that makes a balloon of it.
    let q = |du: f64, h: f64, dv: f64| (s.point)(u + du, y + h, v + dv);
    let tip = q(-0.37, 3.46, -0.37);
    for (m, n) in [((-0.37, -0.16), (-0.37, -0.37)), ((-0.16, -0.37), (-0.37, -0.37)), ((-0.37, -0.16), (-0.16, -0.37))] {
        super::k7_survey::both(b, Mat::PAINT, [q(m.0, 3.64, m.1), q(n.0, 3.64, n.1), tip, tip], 0x8a2f74);
    }
}
/// Pale stone panels round a deep mouth, a cornice in two steps and the name in
/// blue letters before steel bars on top (24117, 45224, 45221, 2324).
fn gatehouse(b: &Batch, e: &Entrance, s: &Site) {
    const PALE: u32 = 0xd9d9d6;
    let block = s.block;
    let (front, back) = (-e.length / 2., e.length / 2.);
    let edge = e.width / 2. - 0.13;
    let out = e.width / 2. + beside(e, 0.36);
    let (v0, v1) = (front - 0.1, front + 1.5);
    let (mid, deep) = ((v0 + v1) / 2., v1 - v0);
    let inner = e.width / 2. - 0.28;
    for side in [-1., 1.] {
        block(Mat::PAINT, side * (inner + out) / 2., 1.5, mid, out - inner, 3., deep, PALE);
        for h in [0.75, 1.5, 2.25] {
            block(Mat::RUBBER, side * (inner + out) / 2., h, v0 - 0.002, out - inner, 0.012, 0.006, 0x9a9c9b);
        }
        panes(b, s, side * edge, v1 + 0.05, back, &|_| 2.72, 0xb9bdbd);
        for v in js::upto(v1 + 0.6, back - 0.4, 1.5) {
            block(Mat::LAMP, side * edge * 0.5, 2.692, v, 0.14, 0.012, 0.14, 0xfdf8e8);
        }
    }
    block(Mat::PAINT, 0., 3.16, mid, out * 2., 0.92, deep, PALE);
    block(Mat::RUBBER, 0., 3.12, v0 - 0.002, out * 2., 0.012, 0.006, 0x9a9c9b);
    for (h, grow) in [(3.68, 0.08), (3.8, 0.16)] {
        block(Mat::PAINT, 0., h, mid, (out + grow) * 2., 0.12, deep + grow * 2., 0xe3e3e0);
    }
    // The flat roof over the stairs, with glass at its end.
    block(Mat::PAINT, 0., 2.79, (v1 + back) / 2., e.width, 0.18, back - v1, 0xcfd0ce);
    block(Mat::GLASS, 0., 1.87, back - 0.1, e.width - 0.3, 1.66, 0.012, 0xa9c4c4);
    name_board(b, e, s, [2.5, front + 0.2], js::min(2.4, inner * 2. - 0.12), SLATE);
    // Bars and letters.
    let wide = out * 1.7;
    for i in 0..5 {
        block(Mat::STEEL, 0., 3.98 + f64::from(i) * 0.14, front + 0.36, wide, 0.03, 0.03, 0x8f9598);
    }
    for u in [-1., 0., 1.] {
        block(Mat::STEEL, u * wide / 2., 4.24, front + 0.36, 0.05, 0.76, 0.05, 0x8f9598);
    }
    let name = format!("{}역", e.station);
    let count = name.chars().count() as f64;
    for (i, c) in name.chars().enumerate() {
        let letter = print(b, &format!("GTX roof letter {c}"), 128., 128., 1., |p| {
            rect(p, "#dfe2e6", 0., 0., 128., 128.);
            write(p, c.encode_utf8(&mut [0; 4]), 64., 68., 112., 124., "#46489a", 700);
        });
        // The name runs from the left of those who come in, the local +u.
        let u = ((count - 1.) / 2. - i as f64) * wide / count;
        block(Mat::PAINT, u, 4.26, front + 0.3, 0.62, 0.62, 0.05, 0xdfe2e6);
        block(letter, u, 4.26, front + 0.27, 0.6, 0.6, 0.006, 0xffffff);
    }
    pillar(b, e, s, -1., false);
}
/// Beige panels: a deep edge over the mouth that hangs down to the back, piers
/// that widen upwards on granite feet, leaning frames along the sides and a blue
/// board (43420, 43421, 43434, 43439).
fn portal(b: &Batch, e: &Entrance, s: &Site) {
    const SAND: u32 = 0xcabfb3;
    let block = s.block;
    let (front, back) = (-e.length / 2., e.length / 2.);
    let edge = e.width / 2. - 0.13;
    let out = e.width / 2. + beside(e, 0.5);
    let v0 = front - js::max(0.1, js::min(0.7, e.apron[2] - 0.5));
    let knee = front + 0.7;
    let v1 = back + js::max(0., js::min(0.12, e.apron[3] - 0.1));
    let cut = |v: f64, half: f64, low: f64, high: f64| [[-half, low, v], [-half, high, v], [half, high, v], [half, low, v]];
    let slim = e.width / 2. + 0.02;
    prism(b, s, Mat::PAINT, cut(v0, out, 2.78, 3.42), cut(knee, out - 0.06, 2.7, 3.3), SAND);
    prism(b, s, Mat::PAINT, cut(knee, slim, 2.7, 3.02), cut(v1, slim, 2.36, 2.6), SAND);
    let under = |v: f64| 2.7 - 0.34 * (v - knee) / (v1 - knee);
    for side in [-1., 1.] {
        let foot = side * (e.width / 2. - 0.12);
        block(Mat::BASE, foot, 0.3, front + 0.26, 0.42, 0.6, 0.5, GRANITE);
        // Narrow at the foot, wide under the roof.
        let level = |h: f64, from: f64, to: f64| {
            let (l, r) = if side > 0. { (from, to) } else { (-to, -from) };
            [[l, h, front], [r, h, front], [r, h, front + 0.52], [l, h, front + 0.52]]
        };
        prism(b, s, Mat::PAINT, level(0.6, e.width / 2. - 0.32, e.width / 2. + 0.06), level(2.76, e.width / 2. - 0.24, out - 0.05), SAND);
        panes(b, s, side * edge, knee, back, &|v| under(v) + 0.02, 0xa9a39a);
        for v in js::upto(knee + 0.4, back - 0.4, 1.3) {
            block(Mat::LAMP, side * edge * 0.5, under(v) - 0.006, v, 0.13, 0.012, 0.13, 0xfdf8e8);
        }
    }
    let high = under(back) - 1.03;
    block(Mat::GLASS, 0., 1.05 + high / 2., back - 0.1, e.width - 0.3, high, 0.012, 0xa9c4c4);
    name_board(b, e, s, [3.1, v0 - 0.1], js::min(2.8, out * 1.4), 0x27407c);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::subway_entrances::entrances;

    #[test]
    fn every_exit_of_the_line_has_a_roof_of_its_own() {
        for (station, count) in [("킨텍스", 4), ("운정중앙", 1), ("성남", 2), ("동탄", 2)] {
            assert_eq!(entrances().filter(|e| e.station == station && own(e)).count(), count, "{station}");
        }
    }
}

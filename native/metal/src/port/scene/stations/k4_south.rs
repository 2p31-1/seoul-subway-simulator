//! What photographs of Line 4 between Ichon and Seoul Grand Park show beyond the
//! shared parts: three kinds of roof, a rail of glass blocks, seats round
//! columns and things along the walls of the halls. The kit is that of
//! k1n_survey.rs, some pieces come from k4_survey.rs and k4_north.rs. Colours
//! and kinds of things are read off the photographs named at each piece. Places
//! and sizes are estimates. Words and pictures are our own.
use super::exit_form::{Site, TINTED};
use super::hall_fittings::print;
use super::k1n_survey::{Face, Room as Walls, Spot};
use super::k4_north::{notices, relief};
use super::k4_survey::grey_lockers;
use super::k7_survey::both;
use super::line2_halls::Upper;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Roof {
    /// Exits 1, 2, 5 and 6 of Seoul Racecourse Park.
    Blocks,
    /// Exit 2 of Seoul Grand Park.
    Vault,
    /// Exit 3 of Seonbawi.
    Low,
}
fn roof_of(station: &str, exit: &str) -> Option<Roof> {
    Some(match (station, exit) {
        ("경마공원", "1" | "2" | "5" | "6") => Roof::Blocks,
        ("대공원", "2") => Roof::Vault,
        ("선바위", "3") => Roof::Low,
        _ => return None,
    })
}
/// Whether the exit brings a roof from here, see `own_hood` in line2_mouths.rs.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && roof_of(e.station, e.exit).is_some()
}
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    match roof_of(e.station, e.exit) {
        Some(Roof::Blocks) => blocks(b, e, s),
        Some(Roof::Vault) => vault(b, e, s),
        Some(Roof::Low) => low(b, e, s),
        None => {}
    }
}

/// The name on a blue board that hangs across the mouth, facing the street.
pub(super) fn blue_board(b: &Batch, e: &Entrance, s: &Site, [h, v]: [f64; 2], width: f64) {
    const HIGH: f64 = 0.28;
    let key = print(b, &format!("Seoul exit {}", e.node), 1024., js::round(1024. * HIGH / width), 0.92, |p| {
        let mid = 512. * HIGH / width;
        rect(p, "#2456a8", 0., 0., 1024., mid * 2.);
        write(p, e.station, 320., mid, 72., 440., "#f8f7ee", 700);
        write(p, e.en, 690., mid, 28., 270., "#f8f7ee", 600);
        write(p, e.exit, 950., mid, 74., 90., "#f8f7ee", 700);
    });
    (s.block)(Mat::RUBBER, 0., h, v, width + 0.04, HIGH + 0.04, 0.08, 0x1d3f78);
    (s.block)(key, 0., h, v - 0.044, width, HIGH, 0.008, 0xffffff);
}
/// Glass blocks between grey joints.
fn glass_blocks(b: &Batch, name: &str, [columns, rows]: [u32; 2], joint: &str) -> Mat {
    let (w, h) = (f64::from(columns) * 64., f64::from(rows) * 64.);
    print(b, name, w, h, 0.95, |p| {
        rect(p, joint, 0., 0., w, h);
        for i in 0..columns * rows {
            let (x, y) = (f64::from(i % columns) * 64., f64::from(i / columns) * 64.);
            rect(p, "#b4beba", x + 5., y + 5., 54., 54.);
            rect(p, "#d5dcd8", x + 13., y + 13., 38., 38.);
            rect(p, "#c3ccc8", x + 21., y + 25., 30., 26.);
        }
    })
}

/// Walls of glass blocks in a pale blue frame under a low arch on dark lattice
/// beams, stubs of granite at the mouth (46852, 42167 exit 2; 42173 exit 6;
/// 42157, 42158 exit 5; 42160, 42165).
fn blocks(b: &Batch, e: &Entrance, s: &Site) {
    const FRAME: u32 = 0x6fa6b4;
    const BEAM: u32 = 0x36434b;
    const TOP: f64 = 2.62;
    let (point, block) = (s.point, s.block);
    let (front, back) = (-e.length / 2., e.length / 2.);
    let half = e.width / 2.;
    let edge = half - 0.13;
    let key = glass_blocks(b, "Racecourse glass blocks", [6, 4], "#8d8c80");
    let (from, end) = (front + 0.08, back - 0.1);
    let rows = 3.;
    let high = (TOP - 1.07) / rows;
    let bays = js::round((end - from) / 0.95);
    let long = (end - from) / bays;
    for side in [-1., 1.] {
        let u = side * edge;
        // White tiles inside with a navy and a maroon line, stone outside.
        block(Mat::BASE, u, 0.5, 0.1, 0.225, 1., e.length - 0.24, 0xc6c2b8);
        block(Mat::BASE, side * (edge - 0.118), 0.5, 0.28, 0.012, 0.94, e.length - 0.96, 0xdcdcd8);
        for (h, color) in [(0.78, 0x3c4a68), (0.56, 0x7d3a48)] {
            block(Mat::PAINT, side * (edge - 0.127), h, 0.28, 0.008, 0.09, e.length - 0.96, color);
        }
        block(Mat::BASE, side * (half - 0.2), 0.58, front + 0.2, 0.42, 1.16, 0.5, 0xb9b4aa);
        for i in js::range(0., bays) {
            let v = from + (i + 0.5) * long;
            for k in js::range(0., rows) {
                block(key, u, 1.07 + (k + 0.5) * high, v, 0.07, high, long, 0xffffff);
            }
        }
        for i in js::range(0., bays + 1.) {
            let ends = i == 0. || i == bays;
            let w = if ends { 0.14 } else { 0.08 };
            block(Mat::PAINT, u, (1.03 + TOP) / 2., from + i * long, 0.11, TOP - 1.03, w, FRAME);
        }
        for k in js::range(0., rows + 1.) {
            block(Mat::PAINT, u, 1.07 + k * high, (from + end) / 2., 0.1, 0.07, end - from, FRAME);
        }
    }
    // The wall over the far end of the stairs.
    let wide = 2. * edge - 0.1;
    for i in js::range(0., 3.) {
        let u = ((i + 0.5) / 3. - 0.5) * wide;
        for k in js::range(0., rows) {
            block(key, u, 1.07 + (k + 0.5) * high, end, wide / 3., high, 0.07, 0xffffff);
        }
        if i > 0. {
            block(Mat::PAINT, (i / 3. - 0.5) * wide, (1.03 + TOP) / 2., end, 0.08, TOP - 1.03, 0.1, FRAME);
        }
    }
    for k in js::range(0., rows + 1.) {
        block(Mat::PAINT, 0., 1.07 + k * high, end, wide, 0.07, 0.1, FRAME);
    }
    let m = 8.;
    let arc = |j: f64, v: f64, up: f64| {
        let q = 2. * j / m - 1.;
        point(q * (half + 0.04), TOP + 0.08 + 0.4 * (1. - q * q) + up, v)
    };
    let v0 = front - js::max(0., js::min(0.12, e.apron[2] - 0.3));
    let beams = 6.;
    let line = |i: f64| v0 + (back - v0) * i / beams;
    for j in js::range(0., m) {
        for i in js::range(0., beams) {
            b.quad(
                TINTED,
                arc(j, line(i), 0.04),
                arc(j, line(i + 1.), 0.04),
                arc(j + 1., line(i + 1.), 0.04),
                arc(j + 1., line(i), 0.04),
                0xb9cbc8,
                1.,
            );
        }
        for i in js::range(0., beams + 1.) {
            b.rod(Mat::PAINT, arc(j, line(i), 0.), arc(j + 1., line(i), 0.), 0.03, BEAM, 0.);
        }
    }
    for i in js::range(0., beams + 1.) {
        let v = line(i);
        let low = |j: f64| point((2. * j / m - 1.) * (half + 0.04), TOP + 0.02, v);
        b.rod(Mat::PAINT, low(0.), low(m), 0.035, BEAM, 0.);
        for j in [1., 3., 5., 7.] {
            b.rod(Mat::PAINT, low(j - 1.), arc(j, v, 0.), 0.022, BEAM, 0.);
            b.rod(Mat::PAINT, arc(j, v, 0.), low(j + 1.), 0.022, BEAM, 0.);
        }
        // Panes close the gable over the mouth.
        if i == 0. {
            for j in js::range(0., m) {
                both(b, TINTED, [low(j), low(j + 1.), arc(j + 1., v, 0.), arc(j, v, 0.)], 0xb9cbc8);
            }
        }
    }
    blue_board(b, e, s, [TOP - 0.2, front + 0.3], e.width - 0.75);
}

/// A broad low arch on the square before the park: a rim of dark metal, green
/// ribs, pale panes along the feet and across the far end (23826, 25814, 27294).
/// The real one is wider still than the free ground here allows.
fn vault(b: &Batch, e: &Entrance, s: &Site) {
    const RIM: u32 = 0x34373a;
    const RIB: u32 = 0x3f9c86;
    const PANE: u32 = 0xc9d8d0;
    const PARTS: f64 = 12.;
    let point = s.point;
    // The pillar with the name stands before it.
    let front = -e.length / 2. + 0.8;
    let back = e.length / 2. + js::max(0., js::min(0.4, e.apron[3] - 0.3));
    let reach = e.width / 2. + js::max(0.05, js::min(1.6, js::min(e.apron[0], e.apron[1]) - 0.4));
    let on = |k: f64, i: f64, v: f64| {
        let (sin, cos) = js::sin_cos(PI * i / PARTS);
        point(-(reach + k) * cos, 0.5 + (3.1 + k) * js::pow(js::max(0., sin), 0.75), v)
    };
    let bays = 6.;
    let line = |i: f64| front + (back - front) * i / bays;
    for side in [-1., 1.] {
        (s.block)(Mat::BASE, side * reach, 0.1, (front + back) / 2., 0.26, 1.2, back - front, 0xa9a7a1);
    }
    for i in js::range(0., PARTS) {
        // Clear along the feet, dark sheets over the crown.
        let clear = !(3. ..9.).contains(&i);
        for k in js::range(0., bays) {
            let ring = [on(0., i, line(k)), on(0., i, line(k + 1.)), on(0., i + 1., line(k + 1.)), on(0., i + 1., line(k))];
            if clear {
                b.quad(TINTED, ring[0], ring[1], ring[2], ring[3], PANE, 1.);
            } else {
                both(b, Mat::PAINT, ring, 0x47524f);
            }
        }
        for k in js::range(1., bays + 1.) {
            b.rod(Mat::PAINT, on(-0.06, i, line(k)), on(-0.06, i + 1., line(k)), 0.055, RIB, 0.);
        }
        // The rim.
        let (v0, v1) = (front - 0.12, front + 0.3);
        for v in [v0, v1] {
            both(b, Mat::PAINT, [on(-0.24, i, v), on(0.1, i, v), on(0.1, i + 1., v), on(-0.24, i + 1., v)], RIM);
        }
        for k in [-0.24, 0.1] {
            both(b, Mat::PAINT, [on(k, i, v0), on(k, i, v1), on(k, i + 1., v1), on(k, i + 1., v0)], RIM);
        }
    }
    for i in [1., 2., 3., 9., 10., 11.] {
        b.rod(Mat::PAINT, on(-0.04, i, front), on(-0.04, i, back), 0.035, RIB, 0.);
    }
    // Upright panes close the far end, dark bars between them.
    let end = back - 0.04;
    let low = |i: f64| {
        let q = -js::cos(PI * i / PARTS);
        point(q * reach, 0.5, end)
    };
    for i in js::range(0., PARTS) {
        b.quad(TINTED, low(i), low(i + 1.), on(0., i + 1., end), on(0., i, end), PANE, 1.);
        if i > 0. {
            b.rod(Mat::PAINT, low(i), on(0., i, end), 0.03, RIM, 0.);
        }
    }
    for h in [1.2, 1.9, 2.6] {
        // As wide as the arch is at that height.
        let sin = js::pow((h - 0.5) / 3.1, 1. / 0.75);
        let u = reach * js::sqrt(js::max(0., 1. - sin * sin)) - 0.04;
        b.rod(Mat::PAINT, point(-u, h, end), point(u, h, end), 0.03, RIM, 0.);
    }
    blue_board(b, e, s, [3.02, front - 0.18], 2.);
}

/// A plain low box: blue panes between pale posts, a level slab on top (18989).
fn low(b: &Batch, e: &Entrance, s: &Site) {
    const PALE: u32 = 0xc7c7c3;
    const BLUE: u32 = 0x3d62ad;
    let (point, block) = (s.point, s.block);
    let (front, back) = (-e.length / 2., e.length / 2.);
    let half = e.width / 2.;
    let edge = half - 0.13;
    let under = 2.6;
    let bays = 5.;
    let line = |i: f64| js::max(front + 0.14, js::min(back - 0.12, front + e.length * i / bays));
    for side in [-1., 1.] {
        let u = side * edge;
        block(Mat::BASE, u, 0.5, 0., 0.225, 1., e.length - 0.04, 0xd3d3ce);
        block(Mat::BASE, side * (edge - 0.118), 0.5, 0.28, 0.012, 0.94, e.length - 0.96, 0xe0e2de);
        for i in js::range(0., bays + 1.) {
            block(Mat::PAINT, u, (1. + under) / 2., line(i), 0.2, under - 1., 0.24, PALE);
            if i < bays {
                both(
                    b,
                    TINTED,
                    [point(u, 1.05, line(i)), point(u, 1.05, line(i + 1.)), point(u, under, line(i + 1.)), point(u, under, line(i))],
                    BLUE,
                );
            }
        }
    }
    both(
        b,
        TINTED,
        [point(-edge, 0.97, back - 0.1), point(edge, 0.97, back - 0.1), point(edge, under, back - 0.1), point(-edge, under, back - 0.1)],
        BLUE,
    );
    let v0 = front - js::max(0., js::min(0.25, e.apron[2] - 0.3));
    block(Mat::BASE, 0., under + 0.16, (v0 + back) / 2., e.width + 0.1, 0.32, back - v0, 0xbcbcb8);
    block(Mat::LAMP, 0., under - 0.012, front + 1.4, 1., 0.02, 0.12, 0xf6f4ea);
    blue_board(b, e, s, [under - 0.24, front + 0.36], e.width - 0.85);
}

/// Namtaeryeong: glass blocks between a dark kerb and a brown coping round the
/// openings of the stairs, in place of the tiled parapets (38708, 38709, 23427).
/// False where a station has those.
pub fn rails(b: &Batch, id: &str, y: f64, wells: &[[f64; 2]], holes: &[[f64; 2]]) -> bool {
    if WEB_LOOK || !b.course.line.code.starts_with("K4") || id != "434" {
        return false;
    }
    const THICK: f64 = 0.12;
    const KERB: u32 = 0x2d2c2c;
    const COPING: u32 = 0x55372e;
    let key = glass_blocks(b, "Namtaeryeong glass blocks", [8, 6], "#77797a");
    let (low, high) = (0.12, 0.98);
    let mid = y + (low + high) / 2.;
    for (i, &[u, v]) in wells.iter().enumerate() {
        // People come out at the other end.
        let (shut, out) = if i > 0 { (v, 1.) } else { (u, -1.) };
        let n = js::max(1., js::round((v - u) / 1.15));
        let long = (v - u) / n;
        for &[l, r] in holes {
            for (x, s) in [(l, -1.), (r, 1.)] {
                let at = x + s * THICK / 2.;
                let middle = (u + v) / 2.;
                b.box_(Mat::BASE, middle, at, y - 0.215, THICK, 0.67, v - u, KERB);
                b.box_(Mat::BASE, middle, at, mid, THICK, high - low, v - u, 0xaab3b0);
                b.box_(Mat::PAINT, middle, at, y + high + 0.03, THICK + 0.06, 0.06, v - u, COPING);
                for k in js::range(0., n) {
                    let d = u + (k + 0.5) * long;
                    // Towards the hall and towards the stairs.
                    for f in [-1., 1.] {
                        b.face(key, d, at + f * (THICK / 2. + 0.004), mid, long, high - low, f * HALF, WHITE, 0.);
                    }
                }
            }
            let (d, x, wide) = (shut + out * THICK / 2., (l + r) / 2., r - l + 2. * THICK);
            b.box_(Mat::BASE, d, x, y - 0.215, wide, 0.67, THICK, KERB);
            b.box_(Mat::BASE, d, x, mid, wide, high - low, THICK, 0xaab3b0);
            b.box_(Mat::PAINT, d, x, y + high + 0.03, wide + 0.06, 0.06, THICK + 0.06, COPING);
            let m = js::max(1., js::round(wide / 1.15));
            for k in js::range(0., m) {
                let at = x + ((k + 0.5) / m - 0.5) * wide;
                for (f, yaw) in [(-1., 0.), (1., PI)] {
                    b.face(key, d + f * (THICK / 2. + 0.004), at, mid, wide / m, high - low, yaw, WHITE, 0.);
                }
            }
        }
    }
    true
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || !b.course.line.code.starts_with("K4") || !matches!(id, "430" | "433" | "434" | "435" | "436" | "437") {
        return;
    }
    if upper.hall.windows.is_some() || upper.hall.doors {
        return;
    }
    let mut walls = Walls::new(b, upper);
    match id {
        "430" => {
            // 38297, 38300.
            if let Some(s) = walls.slot(Face::Right, 2.7, 1.2) {
                s.doorway(0x2a9a98, "고객 안내");
            }
            if let Some(s) = walls.slot(Face::Left, -9., 1.2) {
                s.doorway(0x2f3f3b, "수유실");
            }
            // 38296.
            walls.adjuster(Face::Left, 1.6);
            if let Some(s) = walls.slot(Face::Left, 14., 3.6) {
                passage(b, &s);
            }
            // 38301.
            if let Some(s) = walls.slot(Face::Right, -9., 0.96) {
                relief(b, &s);
            }
            if let Some(s) = walls.slot(Face::End, 0., 1.9) {
                mirror(&s, -0.48, Some(0x9a6432));
                s.phone(0.3, 0xa9afb1);
                s.phone(0.72, 0xa9afb1);
            }
        }
        // 33278, 31222.
        "433" => {
            if let Some(s) = walls.slot(Face::Left, -9., 1.2) {
                s.doorway(0x2aa0cc, "고객 안내");
            }
        }
        "434" => {
            // 38708.
            if let Some(s) = walls.slot(Face::Right, 2.7, 1.2) {
                s.doorway(0x2a8fd0, "고객 안내");
            }
            if let Some(s) = walls.slot(Face::Right, -9., 3.4) {
                counter(b, &s);
            }
            // 38704.
            if let Some(s) = walls.slot(Face::Left, 1.6, 0.84) {
                s.cabinet(0x1f6fd0, "#1d3f8a", "현금 인출기");
            }
            // 38703.
            if let Some(s) = walls.slot(Face::Left, 12.9, 1.8) {
                grey_lockers(&s);
            }
            if let Some(s) = walls.slot(Face::Left, 14.8, 1.3) {
                sand(b, &s);
            }
            // 38705.
            if let Some(s) = walls.slot(Face::End, 0., 0.5) {
                s.phone(0., 0xa9afb1);
            }
        }
        "435" => {
            // 35097.
            if let Some(s) = walls.slot(Face::Right, 2.7, 3.) {
                s.shop(3., "#23262a", "편의점", 0x2b2e32);
            }
            // 38697.
            if let Some(s) = walls.slot(Face::Right, -9., 1.2) {
                s.doorway(0xb4b9bb, "고객 지원실");
            }
            // 38695.
            if let Some(s) = walls.slot(Face::Left, -9., 3.3) {
                notices(b, &s);
            }
            // 38698.
            if let Some(s) = walls.slot(Face::Left, 1.6, 1.) {
                mirror(&s, 0., None);
            }
            // 38694.
            walls.vending(Face::Left, 13.9, &[0x7f8488, 0xcfd3d4, 0x55595d]);
            // 38696.
            if let Some(s) = walls.slot(Face::End, 0., 0.5) {
                s.phone(0., 0xa9afb1);
            }
            octagons(b, upper);
        }
        "436" => {
            if let Some(s) = walls.slot(Face::Right, 2.7, 3.7) {
                shutters(b, &s);
            }
            // 42186, 42187.
            if let Some(s) = walls.slot(Face::Left, -9., 3.3) {
                notices(b, &s);
            }
            // 42193.
            walls.vending(Face::Left, 12.9, &[0xe3d98f]);
        }
        _ => {
            // 38687.
            walls.vending(Face::Left, 13.9, &[0x3a3d42, 0xc9cdd0, 0xf0efe9]);
            // 38689.
            walls.adjuster(Face::Left, 1.6);
            if let Some(s) = walls.slot(Face::Right, 2.7, 2.) {
                capsules(&s);
            }
            // 38690.
            if let Some(s) = walls.slot(Face::Right, -9., 1.2) {
                s.doorway(0x3aa0c0, "관계자 외 출입 금지");
            }
            // 38685.
            if let Some(s) = walls.slot(Face::Left, -9., 3.3) {
                notices(b, &s);
            }
            // 38688.
            if let Some(s) = walls.slot(Face::End, 0., 0.5) {
                s.phone(0., 0xa9afb1);
            }
        }
    }
}

/// A looking glass as high as a man, in a frame of wood on feet where `wood`
/// is given.
fn mirror(s: &Spot, u: f64, wood: Option<u32>) {
    s.block(Mat::PAINT, [u, 1.08, 0.], [0.88, 1.9, 0.05], wood.unwrap_or(0xb4b9bb));
    s.block(Mat::CHROME, [u, 1.08, 0.05], [0.76, 1.76, 0.008], 0xdfe6e8);
    if let Some(color) = wood {
        for k in [-0.38, 0.38] {
            s.block(Mat::PAINT, [u + k, 0.08, 0.], [0.08, 0.16, 0.4], color);
        }
    }
}
/// Ichon: glass doors in steel frames before the dark passage to the museum
/// (26093, 26095, 34381).
fn passage(b: &Batch, s: &Spot) {
    let view = print(b, "Ichon dark passage", 1024., 640., 0.9, |p| {
        rect(p, "#35383b", 0., 0., 1024., 640.);
        rect(p, "#17191b", 0., 0., 1024., 190.);
        for i in 0..5 {
            let (y, wide) = (40. + f64::from(i) * 28., 420. - f64::from(i) * 60.);
            rect(p, "#eef3f4", 512. - wide / 2., y, wide, 11.);
        }
        rect(p, "#4a4e51", 330., 230., 364., 190.);
        rect(p, "#a9c6cd", 440., 270., 150., 84.);
        rect(p, "#26292b", 0., 470., 1024., 170.);
        rect(p, "#c99a2c", 490., 470., 44., 170.);
    });
    let title = print(b, "Ichon passage board", 1024., 128., 1.05, |p| {
        rect(p, "#26292d", 0., 0., 1024., 128.);
        write(p, "↑ 박물관 가는 길", 512., 66., 74., 900., "#f2f2ec", 700);
    });
    s.face(view, [0., 1.12, 0.02], [3.4, 2.2]);
    s.block(Mat::PAINT, [0., 2.42, 0.], [3.5, 0.4, 0.2], 0x26292d);
    s.face(title, [0., 2.42, 0.206], [2.8, 0.35]);
    s.block(Mat::GLASS, [0., 1.12, 0.12], [3.4, 2.2, 0.012], 0xcfdadc);
    for i in 0..5 {
        s.block(Mat::STEEL, [(f64::from(i) / 4. - 0.5) * 3.4, 1.11, 0.09], [0.08, 2.22, 0.07], 0xb4b9bb);
    }
    for h in [0.06, 2.18] {
        s.block(Mat::STEEL, [0., h, 0.09], [3.48, 0.1, 0.07], 0xb4b9bb);
    }
    for u in [-0.94, -0.76, 0.76, 0.94] {
        s.block(Mat::CHROME, [u, 1.1, 0.16], [0.03, 0.5, 0.04], 0xd9dcdc);
    }
}
/// Namtaeryeong: the closed counter of the old ticket office, white sheets over
/// a dark shelf of stone (23425, 30037, 32120).
fn counter(b: &Batch, s: &Spot) {
    let sheets = print(b, "Namtaeryeong counter notices", 960., 240., 1., |p| {
        rect(p, "#55585c", 0., 0., 960., 240.);
        for (i, color) in ["#e9ebe9", "#dfe8ef", "#f0ebdc", "#e4efe2", "#efe0de"].into_iter().enumerate() {
            let x = 40. + i as f64 * 180.;
            rect(p, color, x, 30., 150., 180.);
            rect(p, ["#3f7fc4", "#c2544c", "#3f8a78"][i % 3], x + 14., 46., 122., 34.);
            for k in 0..4 {
                rect(p, "#8d9396", x + 14., 100. + f64::from(k) * 24., 118. - f64::from(k % 2) * 36., 8.);
            }
        }
    });
    s.block(Mat::BASE, [0., 0.5, 0.], [3.3, 1., 0.22], 0x6b6c6f);
    s.block(Mat::GRANITE, [0., 1.03, 0.], [3.4, 0.07, 0.42], 0x4a4744);
    s.block(Mat::PAINT, [0., 1.45, 0.], [3.3, 0.78, 0.03], 0x55585c);
    s.face(sheets, [0., 1.45, 0.036], [2.9, 0.725]);
    s.block(Mat::PAINT, [0., 2.24, 0.], [3.3, 0.78, 0.2], 0xe6e7e3);
    for u in [-0.55, 0.55] {
        s.block(Mat::RUBBER, [u, 2.24, 0.2], [0.012, 0.78, 0.003], 0x9a9c99);
    }
}
/// Namtaeryeong: a yellow chest of sand (38702).
fn sand(b: &Batch, s: &Spot) {
    const YELLOW: u32 = 0xe0a616;
    let key = print(b, "Namtaeryeong sand chest", 256., 96., 1., |p| {
        rect(p, "#e0a616", 0., 0., 256., 96.);
        write(p, "모래함", 128., 50., 58., 230., "#2a2927", 700);
    });
    // The body narrows towards the floor.
    let ring = |half: f64, near: f64, far: f64, h: f64| [[-half, near], [half, near], [half, far], [-half, far]].map(|[u, out]| s.point(u, h, out));
    let shell = |p: [crate::geom::Vector3; 4], q: [crate::geom::Vector3; 4]| {
        for i in 0..4 {
            let j = (i + 1) % 4;
            both(b, Mat::PAINT, [p[i], p[j], q[j], q[i]], YELLOW);
        }
    };
    shell(ring(0.46, 0.14, 0.56, 0.02), ring(0.55, 0.06, 0.64, 0.56));
    s.block(Mat::PAINT, [0., 0.58, 0.03], [1.2, 0.05, 0.65], YELLOW);
    let top = ring(0.42, 0.18, 0.52, 0.78);
    shell(ring(0.58, 0.05, 0.66, 0.6), top);
    both(b, Mat::PAINT, top, YELLOW);
    s.face(key, [0., 0.42, 0.65], [0.4, 0.15]);
}
/// Seonbawi: an eight-sided seat of pale stone in a wooden rim round a column,
/// with a wooden back (35098). Which columns have one is an estimate.
pub(super) fn octagons(b: &Batch, upper: &Upper) {
    const WOOD: u32 = 0x8a4f2b;
    let hall = upper.hall;
    let mut posts: Vec<_> = upper.posts.iter().filter(|p| p[0] > hall.gate + 5. && p[0] < hall.z - 3.).collect();
    js::sort_by(&mut posts, |p, q| p[0] - q[0]);
    for &&[d, x, r, _] in posts.iter().take(2) {
        let at = |i: usize, reach: f64, h: f64| {
            let (sin, cos) = js::sin_cos((i as f64 + 0.5) * PI / 4.);
            // `reach` is the distance to the flat sides.
            let far = reach / js::cos(PI / 8.);
            b.coord(d + far * cos, x + far * sin, hall.y + h)
        };
        b.pole(Mat::PAINT, d, x, hall.y + 0.17, r + 0.16, 0.34, 0x3a3836);
        let (near, far) = (r + 0.02, r + 0.5);
        for i in 0..8 {
            let band = |reach: f64, low: f64, high: f64| {
                both(b, Mat::PAINT, [at(i, reach, low), at(i + 1, reach, low), at(i + 1, reach, high), at(i, reach, high)], WOOD)
            };
            band(far, 0.33, 0.45);
            band(near + 0.05, 0.56, 0.72);
            for (h, inner, outer, key, color) in [
                (0.45, near, far - 0.05, Mat::BASE, 0xc9b999),
                (0.45, far - 0.05, far, Mat::PAINT, WOOD),
                (0.33, near, far, Mat::PAINT, 0x4a3426),
                (0.72, near, near + 0.05, Mat::PAINT, WOOD),
            ] {
                both(b, key, [at(i, inner, h), at(i + 1, inner, h), at(i + 1, outer, h), at(i, outer, h)], color);
            }
        }
    }
}
/// Seoul Racecourse Park: two stands for papers behind white shutters with
/// stripes in four colours (42191). The names over them are our own.
fn shutters(b: &Batch, s: &Spot) {
    for (i, (u, board, text)) in [(-0.92, "#3f9fc4", "신문 · 잡지"), (0.92, "#1f2a24", "경마 소식")].into_iter().enumerate() {
        let title = print(b, &format!("Racecourse stand {i}"), 768., 160., 1.05, |p| {
            rect(p, board, 0., 0., 768., 160.);
            write(p, text, 384., 82., 96., 700., ["#fbf7ef", "#e8d84a"][i], 700);
        });
        let shutter = print(b, &format!("Racecourse shutter {i}"), 512., 576., 0.95, |p| {
            rect(p, "#e4e5e2", 0., 0., 512., 576.);
            for row in 0..32 {
                rect(p, "#b9bbb9", 0., f64::from(row) * 18., 512., 3.);
            }
            for row in 0..6_usize {
                let tones = ["#d8a63a", "#4f9fd0", "#c03a44", "#3a4a9a"];
                rect(p, tones[(row + i * 2) % 4], 0., 60. + row as f64 * 88., 512., 16.);
            }
        });
        s.block(Mat::PAINT, [u, 1.05, 0.], [1.8, 2.1, 0.12], 0xdcdcd8);
        s.face(shutter, [u, 1.02, 0.126], [1.66, 1.86]);
        s.block(Mat::PAINT, [u, 2.28, 0.], [1.8, 0.4, 0.2], 0x3a3c40);
        s.face(title, [u, 2.28, 0.206], [1.72, 0.358]);
    }
}
/// Seoul Grand Park: capsules with toys in green cases with orange heads and
/// feet (35095).
fn capsules(s: &Spot) {
    for i in 0..4 {
        let u = (f64::from(i) - 1.5) * 0.48;
        s.block(Mat::PAINT, [u, 0.76, 0.], [0.46, 1.36, 0.42], 0xb9cf3a);
        s.block(Mat::PAINT, [u, 1.5, 0.], [0.46, 0.14, 0.44], 0xe0662c);
        s.block(Mat::PAINT, [u, 0.05, 0.], [0.46, 0.1, 0.46], 0xe0662c);
        for row in 0..3 {
            let h = 0.3 + f64::from(row) * 0.42;
            let toy = [0xd9dfe2, 0xc98a9c, 0x8fb4cf, 0xe3cf7a][(i + row) as usize % 4];
            s.block(Mat::PAINT, [u, h + 0.12, 0.42], [0.38, 0.2, 0.01], toy);
            s.block(Mat::GLASS, [u, h + 0.12, 0.44], [0.4, 0.24, 0.008], 0xdfeaec);
            s.block(Mat::PAINT, [u, h - 0.07, 0.42], [0.4, 0.1, 0.05], 0xe0662c);
            s.block(Mat::RUBBER, [u, h - 0.07, 0.47], [0.08, 0.06, 0.02], 0x2a2c2e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roofs_belong_to_exits_of_the_file() {
        for (station, exits, roof) in
            [("경마공원", &["1", "2", "5", "6"][..], Roof::Blocks), ("대공원", &["2"][..], Roof::Vault), ("선바위", &["3"][..], Roof::Low)]
        {
            for exit in exits {
                assert_eq!(roof_of(station, exit), Some(roof));
                assert!(crate::scene::subway_entrances::entrances().any(|e| e.station == station && e.exit == *exit));
            }
        }
        // Green glass that bends down to the kerb, see exit-form.json.
        assert_eq!(roof_of("경마공원", "3"), None);
    }
}

//! What was still missing in the underground stations of Line 2: route maps,
//! name plates and dark courses of slate at City Hall, glass round the stairs,
//! a pier and its doors at Sadang, the drawn lines of Bongcheon, the lit tiles
//! of Ewha Womans University and the benches of the stations. Shapes and
//! colours are read off the photographs named at each piece, places and sizes
//! are estimates.
use super::hall_fittings::print;
use super::line2_halls::{Side, Upper};
use super::plastic_seats::pew;
use crate::canvas::{Pen, hex};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{PAVING, PAVING_PITCH, TILE_WIDTH, finish_materials, tile_shaft};

const SLATE: u32 = 0x4c4f52;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "K2"
}

/// The round brick column before the stairs of City Hall: a route map bent
/// round its front (30530) and green framed name plates to both tracks (2721,
/// 28637). `x` is the middle of the column, `r` its radius.
pub fn drum(b: &Batch, id: &str, [d, x, f]: [f64; 3], r: f64, names: [Mat; 2]) {
    if !ours(b) || id != "201" {
        return;
    }
    let map = print(b, "City Hall column map", 384., 512., 1., route_map);
    b.wrap(map, d, x, f + 1.5, r + 0.01, 1.32, 0., WHITE);
    for (s, name) in [-1., 1.].into_iter().zip(names) {
        // As deep as the curve of the bricks behind it.
        b.box_(Mat::PAINT, d, x + s * (r - 0.04), f + 1.55, 0.18, 1.04, 0.79, 0x2f9a5c);
        b.face(name, d, x + s * (r + 0.053), f + 1.55, 0.72, 0.96, s * HALF, WHITE, 0.);
    }
}
/// Two strings of stops with a branch on each. Dots only.
fn route_map(p: &Pen) {
    p.set_fill_style(hex(0xf4f4f0));
    p.fill_rect(0., 0., 384., 512.);
    p.set_fill_style(hex(0x232427));
    p.fill_rect(0., 0., 384., 82.);
    let disc = |x: f64, y: f64, r: f64, color: u32| {
        p.set_fill_style(hex(color));
        p.begin_path();
        p.arc(x, y, r, 0., PI * 2.);
        p.fill();
    };
    let bar = |x: f64, y: f64, w: f64, h: f64, color: u32| {
        p.set_fill_style(hex(color));
        p.fill_rect(x, y, w, h);
    };
    for (x, r) in [(92., 11.), (192., 19.), (292., 11.)] {
        disc(x, 36., r, 0x2f9a5c);
    }
    bar(191., 96., 2., 402., 0xb9bbb8);
    for (x, side) in [(104., -1.), (278., 1.)] {
        bar(x - 3., 104., 6., 384., 0x2f9a5c);
        bar(if side < 0. { x - 46. } else { x }, 300., 46., 6., 0x2f9a5c);
        for i in js::range(0., 22.) {
            let y = 108. + i * 18.;
            disc(x, y, 5., 0xf4f4f0);
            disc(x, y, 3.4, if i % 6. == 3. { 0xc7503a } else { 0x2f9a5c });
            bar(x - side * 13. - 15., y - 2., 30., 4., 0x8f9290);
        }
        for i in js::range(1., 4.) {
            disc(x + side * i * 14., 303., 4.6, 0x2f9a5c);
        }
    }
}

/// Dress of the columns on the platforms. `i` is the number of the column,
/// `edge` the edge of the platform that it stands at, `[a, z]` the ends.
pub fn column(b: &Batch, id: &str, i: f64, [d, x, f]: [f64; 3], r: f64, edge: f64, [a, z]: [f64; 2]) {
    if !ours(b) {
        return;
    }
    match id {
        // Dark slate runs along the row of piers and from each of them to the
        // yellow line (2969, 27482, 30530, 40186).
        "201" => {
            let lay = |u: f64, v: f64, l: f64, r: f64, up: f64| {
                b.sweep(PAVING, u, v, &[P(js::min(l, r), f + up), P(js::max(l, r), f + up)], SLATE, PAVING_PITCH, 3.2);
            };
            lay(js::max(a, d - 3.1), js::min(z, d + 3.1), x - 0.16, x + 0.16, 0.006);
            let out = if edge > x { 1. } else { -1. };
            if js::abs(edge - x) > r + 1.2 {
                lay(d - 0.16, d + 0.16, x + out * r, edge - out * 0.88, 0.007);
            }
        }
        // Black lines that lock into six-sided figures over white and blue, on
        // the striped columns (8363). How far up they go is an estimate.
        "229" if i % 3. == 1. => {
            let key = print(b, "Bongcheon lines", 384., 768., 1., locked_lines);
            b.wrap(key, d, x, f + 1.55, r + 0.004, 2.3, 0., WHITE);
        }
        _ => {}
    }
}
fn locked_lines(p: &Pen) {
    p.set_fill_style(hex(0xe9eceb));
    p.fill_rect(0., 0., 192., 768.);
    p.set_fill_style(hex(0x79bdd8));
    p.fill_rect(192., 0., 192., 768.);
    p.set_stroke_style(hex(0x23282d));
    p.set_line_width(6.);
    // Honeycomb cells, each with a bent arm from every other corner.
    let size = 55.4;
    for row in 0..10 {
        for col in 0..5 {
            let x = f64::from(col) * 96. + if row % 2 == 1 { 48. } else { 0. };
            let y = f64::from(row) * 83.1;
            let corner = |k: i32, r: f64| {
                let t = (f64::from(k) + 0.5) * PI / 3.;
                [x + js::cos(t) * r, y + js::sin(t) * r]
            };
            p.begin_path();
            for k in 0..=6 {
                let [u, v] = corner(k, size);
                if k == 0 { p.move_to(u, v) } else { p.line_to(u, v) }
            }
            p.stroke();
            for k in [0, 2, 4] {
                p.begin_path();
                for (j, [u, v]) in [corner(k, size), corner(k, size * 0.42), corner(k + 1, size * 0.42)].into_iter().enumerate() {
                    if j == 0 { p.move_to(u, v) } else { p.line_to(u, v) }
                }
                p.stroke();
            }
        }
    }
}

/// Green glass between steel posts on a dark kerb, in place of the tiled
/// parapets round the stairs: Bangbae 32173 and 38828, Seoul Nat'l Univ. 31994
/// and 38421, Bongcheon 31997 and 38435. False where a station has parapets.
pub fn balustrades(b: &Batch, id: &str, y: f64, wells: &[[f64; 2]], holes: &[[f64; 2]]) -> bool {
    if !ours(b) || !matches!(id, "225" | "228" | "229") {
        return false;
    }
    const PANE: u32 = 0x9ccabb;
    const KERB: u32 = 0x2f2e2d;
    const TUBE: u32 = 0xbfc4c5;
    const SLAB: u32 = 0xcfcbc2;
    let post = |d: f64, x: f64| b.box_(Mat::STEEL, d, x, y + 0.58, 0.045, 0.98, 0.045, TUBE);
    for (i, &[u, v]) in wells.iter().enumerate() {
        // People come out at the other end.
        let (shut, out) = if i > 0 { (v, 1.) } else { (u, -1.) };
        for &[l, r] in holes {
            for (x, s) in [(l, -1.), (r, 1.)] {
                b.sweep(Mat::BASE, u, v, &[P(x, y - 0.55), P(x, y)], SLAB, 1., 3.2);
                b.sweep(Mat::BASE, u, v, &[P(x, y), P(x, y + 0.12), P(x + s * 0.12, y + 0.12), P(x + s * 0.12, y)], KERB, 1., 3.2);
                let at = x + s * 0.06;
                b.sweep(Mat::GLASS, u, v, &[P(at, y + 0.16), P(at, y + 0.94)], PANE, 1., 3.2);
                for (h, t) in [(1.07, 0.028), (0.97, 0.014)] {
                    let rail = [P(at - t, y + h - t), P(at - t, y + h + t), P(at + t, y + h + t), P(at + t, y + h - t), P(at - t, y + h - t)];
                    b.sweep(Mat::STEEL, u, v, &rail, TUBE, 1., 3.2);
                }
                let n = js::max(1., js::ceil((v - u) / 1.4));
                for k in js::range_to(0., n) {
                    post(js::min(v - 0.03, js::max(u + 0.03, u + (v - u) * k / n)), at);
                }
            }
            let (d, mid, wide) = (shut + out * 0.06, (l + r) / 2., r - l + 0.24);
            b.box_(Mat::BASE, d, mid, y - 0.275, wide, 0.55, 0.12, SLAB);
            b.box_(Mat::BASE, d, mid, y + 0.06, wide, 0.12, 0.12, KERB);
            b.box_(Mat::GLASS, d, mid, y + 0.55, wide - 0.12, 0.78, 0.012, PANE);
            for (h, t) in [(1.07, 0.056), (0.97, 0.028)] {
                b.box_(Mat::STEEL, d, mid, y + h, wide - 0.08, t, t, TUBE);
            }
            let n = js::max(1., js::ceil((r - l) / 1.4));
            for k in js::range(1., n) {
                post(d, l + (r - l) * k / n);
            }
        }
    }
    true
}

pub fn platform(b: &Batch, id: &str, side: &Side) {
    if ours(b) && id == "241" {
        lit_tiles(b, side);
    }
}
/// Bays of the platform walls in station.rs.
const BAY: f64 = 4.7;
/// Lime, ochre and pink lit tiles in the pale wall of Ewha Womans University
/// (25348, 28276). They take up a bay of posters away from the stairs. The
/// order of the colours is our own.
fn lit_tiles(b: &Batch, side: &Side) {
    const TILE: f64 = 0.46;
    const DEEP: f64 = 0.17;
    const ROWS: [&str; 5] = ["g.g.g.gg", "pgp.ppgp", "gg.popg.", "gopp.gpo", "ggggg.gg"];
    let &Side { a, z, x, sign, floor, centre, half, .. } = side;
    let end = js::floor((half - 3.) / BAY) as i32;
    // Bays that neither a name board nor a map takes, past those of the
    // benches and the lockers.
    let bay = (9..=end).find(|n| (n + end) % 3 != 1 && (n + end) % 5 != 2);
    let Some(d) = bay.map(|n| centre + f64::from(n) * BAY) else { return };
    let wide = ROWS[0].len() as f64 * TILE;
    if d - wide / 2. - 0.3 < a || d + wide / 2. + 0.3 > z {
        return;
    }
    let tall = ROWS.len() as f64 * TILE;
    let foot = floor + 0.24;
    b.box_(Mat::BASE, d, x + sign * DEEP / 2., foot + tall / 2., DEEP, tall + 0.04, wide + 0.04, 0x4a4c4a);
    for (j, row) in ROWS.iter().enumerate() {
        let h = foot + tall - (j as f64 + 0.5) * TILE;
        for (i, kind) in row.chars().enumerate() {
            let u = d + ((i as f64 + 0.5) * TILE - wide / 2.);
            let (key, color): (Mat, u32) = match kind {
                'g' => (Mat::BASE, 0xa8b45a),
                'o' => (Mat::BASE, 0xb9723a),
                'p' => (Mat::LIGHT, [0xf3b9d6, 0xee8fc4, 0xf6dccf][(i + j) % 3]),
                _ => (Mat::BASE, 0xe2e4e0),
            };
            b.face(key, u, x + sign * (DEEP + 0.006), h, TILE - 0.02, TILE - 0.02, sign * HALF, color, 0.);
        }
    }
}

pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || id != "226" || upper.hall.windows.is_some() {
        return;
    }
    // A round pier of narrow pale tiles half out of the wall, with a blue door
    // on either side (36591).
    let (y, wall) = (upper.hall.y, upper.hall.left);
    let d = upper.hall.gate + 13.5;
    if d + 1.6 > upper.hall.z - 0.9 || !(upper.bare)(d, 1.6, 0) {
        return;
    }
    finish_materials(&b.kit);
    let (r, tall) = (0.4, upper.top - y);
    b.place(&tile_shaft(r, tall, true, TILE_WIDTH), mat("post-tile"), d, wall, y + tall / 2., r * 2., tall, r * 2., 0xe8e2d4);
    b.hoop(Mat::PAINT, d, wall, y + 1.15, r + 0.004, 0.06, 0x6a4a3a);
    for s in [-1., 1.] {
        let at = d + s * 1.02;
        b.box_(Mat::STEEL, at, wall + 0.02, y + 1.09, 0.04, 2.18, 1.02, 0x9a9fa1);
        b.box_(Mat::PAINT, at, wall + 0.045, y + 1.05, 0.03, 2.08, 0.92, 0x3d86bd);
        b.box_(Mat::STEEL, at - 0.36, wall + 0.085, y + 1.02, 0.05, 0.03, 0.13, 0xc9cdce);
        b.box_(Mat::RUBBER, at - 0.36, wall + 0.065, y + 1.2, 0.012, 0.2, 0.07, 0x1f2224);
    }
}

/// Benches that no shared kit has. `off` is the distance from the middle of
/// the platform, `s` points from the seat to the wall behind it.
pub fn bench(b: &Batch, (line, id): (&str, &str), off: f64, [d, x, f]: [f64; 3], s: f64) -> bool {
    if WEB_LOOK {
        return false;
    }
    match (line, id) {
        // One of the benches of City Hall is a green sheet on bent tubes with
        // its back at one end (35388). Which of them is an estimate.
        ("K2", "201") if off > 40. => green_sheet(b, [d, x - s * 0.22, f]),
        // 35267
        ("K2", "234") => planks(b, [d, x, f], 5., 0x6e4a2e, 0x8f9493),
        // 252, 25152
        ("K2", "241") => planks(b, [d, x, f], 4., 0x7d5a38, 0x2b2927),
        // 35383
        ("K2S", "211-4") => planks(b, [d, x, f], 5., 0x5f3f2c, 0x2f2d2c),
        // The back rail is fixed to the tiles (35274).
        ("K2D", "234-4") => {
            planks(b, [d, x, f], 3., 0x9a5a30, 0x8f9493);
            b.box_(Mat::PAINT, d, x + s * 0.47, f + 0.82, 0.04, 0.17, 1.9, 0x8c4f2a);
        }
        // 35278
        ("K2S", "211-3") => steel_sheet(b, [d, x, f]),
        // 33652
        ("K2", "230") => steel_settle(b, [d, x, f]),
        // Pews stand by the round shafts (7315), the coloured seats further out
        // (7308). Where one gives way to the other is an estimate.
        ("K2D", "234-2") if js::abs(off) < 30. => pew(b, d, x, s, f, 0x7a4326, 0x6a3a22),
        _ => return false,
    }
    true
}
fn shade(b: &Batch, [d, x, f]: [f64; 3], long: f64) {
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.3, long + 1.1, 0., WHITE, -HALF);
}
/// Thick planks side by side on two pairs of short legs.
fn planks(b: &Batch, at: [f64; 3], count: f64, wood: u32, iron: u32) {
    let [d, x, f] = at;
    let pitch = 0.5 / count;
    for i in js::range(0., count) {
        b.box_(Mat::PAINT, d, x + (i - (count - 1.) / 2.) * pitch, f + 0.405, pitch - 0.012, 0.075, 2., wood);
    }
    for o in [-0.66, 0.66] {
        b.box_(Mat::STEEL, d + o, x, f + 0.345, 0.44, 0.045, 0.07, iron);
        for q in [-0.17, 0.17] {
            b.box_(Mat::STEEL, d + o, x + q, f + 0.16, 0.06, 0.325, 0.07, iron);
        }
        b.box_(Mat::STEEL, d + o, x, f + 0.015, 0.42, 0.03, 0.07, iron);
    }
    shade(b, at, 2.);
}
/// A bright steel seat with rolled edges and two low dividers.
fn steel_sheet(b: &Batch, at: [f64; 3]) {
    let [d, x, f] = at;
    b.box_(Mat::STEEL, d, x, f + 0.42, 0.42, 0.03, 1.9, 0xc2c6c7);
    for q in [-0.215, 0.215] {
        b.rod(Mat::STEEL, b.coord(d - 0.95, x + q, f + 0.405), b.coord(d + 0.95, x + q, f + 0.405), 0.028, 0xd3d6d7, 0.);
    }
    for o in [-0.32, 0.32] {
        b.box_(Mat::STEEL, d + o, x, f + 0.48, 0.4, 0.02, 0.03, 0xb4b8b9);
        for q in [-0.185, 0.185] {
            b.box_(Mat::STEEL, d + o, x + q, f + 0.455, 0.02, 0.06, 0.03, 0xb4b8b9);
        }
    }
    for o in [-0.72, 0.72] {
        for q in [-0.17, 0.17] {
            b.box_(Mat::STEEL, d + o, x + q, f + 0.2, 0.04, 0.4, 0.09, 0xa9adae);
        }
        b.box_(Mat::STEEL, d + o, x, f + 0.015, 0.38, 0.03, 0.09, 0xa9adae);
    }
    shade(b, at, 1.9);
}
/// A long polished seat over three rails, between two steel blocks that rise
/// a little above it.
fn steel_settle(b: &Batch, at: [f64; 3]) {
    let [d, x, f] = at;
    b.box_(Mat::STEEL, d, x, f + 0.415, 0.42, 0.05, 1.9, 0xa3a7aa);
    for h in [0.15, 0.24, 0.33] {
        for q in [-0.17, 0.17] {
            b.box_(Mat::STEEL, d, x + q, f + h, 0.04, 0.045, 1.9, 0x7f8386);
        }
    }
    for o in [-1.1, 1.1] {
        b.box_(Mat::STEEL, d + o, x, f + 0.25, 0.46, 0.5, 0.3, 0xb4b8ba);
    }
    shade(b, at, 2.5);
}

/// Machines of the island platforms that differ from the common one. `off` is
/// the distance from the middle, `s` points away from the front. Which of the
/// machines they replace is an estimate, and so are the sizes.
pub fn machine(b: &Batch, (line, id): (&str, &str), off: f64, [d, x, f]: [f64; 3], s: f64) -> bool {
    if WEB_LOOK {
        return false;
    }
    match (line, id) {
        // 38867
        ("K2", "219") if js::abs(off) < 32. => snacks(b, [d, x, f], s),
        // A yellow coffee machine beside a white one for cans (28585).
        ("K2", "243") => {
            let (coffee, cans) = (d + s * 0.3, d - s * 0.3);
            cabinet(b, [coffee, x, f], s, 0.58, 0xeab820);
            cabinet(b, [cans, x, f], s, 0.58, 0xf1f1ee);
            let front = x - s * 0.372;
            b.box_(Mat::LIGHT, coffee, front, f + 1.42, 0.014, 0.6, 0.48, 0xe9d9b0);
            for (i, color) in [0x7a4a2c, 0xc2452e, 0x5b3a26].into_iter().enumerate() {
                b.box_(Mat::PAINT, coffee, front - s * 0.008, f + 1.24 + i as f64 * 0.18, 0.012, 0.1, 0.42, color);
            }
            b.box_(Mat::RUBBER, coffee, front, f + 0.72, 0.014, 0.2, 0.24, 0x24211f);
            b.box_(Mat::PAINT, coffee, front, f + 0.36, 0.014, 0.3, 0.5, 0x6a3d22);
            b.box_(Mat::PAINT, d - s * 0.42, front, f + 1.05, 0.014, 1.3, 0.2, 0x2e6fb4);
            b.box_(Mat::RUBBER, d - s * 0.24, front, f + 0.36, 0.014, 0.18, 0.3, 0x2a2d30);
        }
        _ => return false,
    }
    true
}
fn cabinet(b: &Batch, [d, x, f]: [f64; 3], s: f64, long: f64, body: u32) {
    b.box_(Mat::PAINT, d, x, f + 0.96, 0.73, 1.8, long, body);
    b.box_(Mat::RUBBER, d, x + s * 0.02, f + 0.03, 0.66, 0.06, long - 0.04, 0x292f34);
}
/// Green machine with a wide window of packets and a column of controls.
fn snacks(b: &Batch, [d, x, f]: [f64; 3], s: f64) {
    const GREEN: u32 = 0x1f6a3e;
    // Seen from the front, the controls are on the right.
    let right = |o: f64| d - s * o;
    cabinet(b, [d, x, f], s, 1.16, GREEN);
    let front = x - s * 0.372;
    let window = right(-0.17);
    b.box_(Mat::RUBBER, window, front, f + 1.0, 0.014, 1.3, 0.78, 0x15191a);
    b.box_(Mat::PAINT, window, front, f + 1.76, 0.014, 0.16, 0.78, 0xe5a624);
    for row in 0..6 {
        let y = f + 0.46 + f64::from(row) * 0.2;
        b.box_(Mat::STEEL, window, front - s * 0.012, y, 0.012, 0.018, 0.74, 0xa4a9aa);
        for i in 0..7 {
            let color = [0xc9452f, 0xe0b23c, 0x3d6fae, 0xe8e4da, 0x7b4a2d, 0x4b9150][((row * 5 + i * 3 + row * i) % 6) as usize];
            b.box_(Mat::LIGHT, window + (f64::from(i) - 3.) * 0.104, front - s * 0.012, y + 0.075, 0.012, 0.12, 0.078, color);
        }
    }
    b.box_(Mat::GLASS, window, front - s * 0.03, f + 1.0, 0.01, 1.28, 0.77, 0x869eb8);
    b.box_(Mat::LIGHT, right(0.4), front, f + 1.62, 0.014, 0.24, 0.28, 0x6d5bb0);
    b.box_(Mat::PAINT, right(0.4), front, f + 1.12, 0.014, 0.3, 0.2, 0xe2a62b);
    b.box_(Mat::RUBBER, right(0.4), front, f + 0.62, 0.014, 0.2, 0.2, 0x202426);
}
fn green_sheet(b: &Batch, at: [f64; 3]) {
    const GREEN: u32 = 0x3fa648;
    const TUBE: u32 = 0xb5b9ba;
    let [d, x, f] = at;
    let p = |u: f64, o: f64, h: f64| b.coord(d + u, x + o, f + h);
    b.box_(Mat::PAINT, d + 0.05, x, f + 0.42, 0.44, 0.025, 1.65, GREEN);
    // The back leans outwards over the end.
    let back = [p(-0.79, -0.22, 0.43), p(-0.79, 0.22, 0.43), p(-0.95, 0.22, 0.88), p(-0.95, -0.22, 0.88)];
    let [q, r, s, t] = back;
    b.quad(Mat::PAINT, q, r, s, t, GREEN, 1.);
    b.quad(Mat::PAINT, t, s, r, q, GREEN, 1.);
    for o in [-0.235, 0.235] {
        b.rod(Mat::STEEL, p(-0.79, o, 0.4), p(0.88, o, 0.4), 0.016, TUBE, 0.);
        b.rod(Mat::STEEL, p(-0.77, o, 0.), p(-0.77, o, 0.4), 0.016, TUBE, 0.);
        b.rod(Mat::STEEL, p(-0.9, o, 0.), p(-0.97, o, 0.92), 0.016, TUBE, 0.);
        b.rod(Mat::STEEL, p(0.88, o, 0.4), p(0.8, o, 0.02), 0.016, TUBE, 0.);
    }
    for (u, h) in [(-0.97, 0.92), (0.8, 0.02), (-0.9, 0.02)] {
        b.rod(Mat::STEEL, p(u, -0.235, h), p(u, 0.235, h), 0.016, TUBE, 0.);
    }
    shade(b, at, 1.9);
}

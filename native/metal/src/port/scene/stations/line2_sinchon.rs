//! Fittings of the underground stations of Line 2 from Mullae to Chungjeongno, on the platforms
//! and in the ticket halls, and of the Sinjeong branch. Places and sizes are
//! estimates. The numbers are those of the photographs in the survey.
use super::line2_campus::print;
use super::line2_halls::{Picture, Side, Upper, striped};
use crate::canvas::{Pen, hex};
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::platform_finish::{CEILING_BOARD, CEILING_PITCH, GLOSS_PAVING};
use crate::scene::station_plaques::{INK, WHITE, pill, text};
use crate::scene::way::gap_at;

pub fn platform(b: &Batch, id: &str, side: &Side) {
    match id {
        "242" => centre_boards(b, side),
        "234-4" => purple_band(b, side),
        _ => {}
    }
}
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    let &Upper { hall, top, posts, .. } = upper;
    if hall.doors || hall.windows.is_some() {
        return;
    }
    match id {
        "235" => {
            // A belt of green, brown and grey stripes on the columns by the
            // gates (37126, 37128).
            const TONES: [u32; 9] = [0xb9c79a, 0x7d8f45, 0xe6e6df, 0x8f8a80, 0xa9ba6e, 0xd5d8cc, 0x5d5346, 0xc9d3b0, 0xa5a39b];
            for &[d, x, r, _] in posts.iter().filter(|p| js::abs(p[0] - hall.gate) < 5.) {
                striped(b, [d, x, hall.y], r, [1., 1.85], 36., &|i| TONES[(i * 5 + i / 9) % 9]);
            }
            tree_seat(b, hall, posts);
        }
        "236" => mixed_bricks(b, upper),
        "239" => green_folds(b, hall, top),
        "241" => lime_drum(b, upper),
        "242" => {
            boards(b, hall, top, 0x5d564f);
            floor_lines(b, hall, 0x4a4d52);
            dotted_panels(b, upper);
        }
        "243" => {
            boards(b, hall, top, 0xc2ab90);
            floor_lines(b, hall, 0x74767a);
        }
        "234-1" => {
            // Two green courses round the columns as on the walls (30334, 26571).
            boards(b, hall, top, 0x8a7a66);
            for &[d, x, r, _] in posts {
                for h in [0.55, 2.3] {
                    b.pole(Mat::BASE, d, x, hall.y + h, r + 0.006, 0.24, 0xb4d38f);
                }
            }
        }
        "234-2" => ribbed_strip(b, hall, top),
        "234-3" => green_grid(b, hall, top),
        _ => {}
    }
}

fn capsule(p: &Pen, _: f64, _: f64) {
    let green = hex(0x12763f);
    pill(p, 0., 0., 1024., 256., 128., green);
    pill(p, 23., 22., 978., 212., 106., hex(0xefefef));
    pill(p, 54., 60., 136., 136., 68., green);
    text(p, "242", 122., 128., 62., 117., WHITE, 600, false);
    text(p, "아  현", 580., 100., 96., 600., INK, 600, false);
    text(p, "Ahyeon", 580., 180., 42., 600., INK, 600, false);
}
/// Name boards on the wall between the tracks of Ahyeon, each beside a green
/// field with slanting pale stripes (3110, 25350, 2975, 56685). Every platform
/// draws the face that it looks at.
fn centre_boards(b: &Batch, side: &Side) {
    // Middle of the broad band of `dividing_wall`, above the rails.
    const AT: f64 = 2.65;
    let &Side { a, z, sign, centre, boards, .. } = side;
    let x = gap_at(&b.course, centre) / 2.;
    // To the right as seen from this platform.
    let right = -sign * b.layout_sign(centre);
    let key = print(b, "ahyeon-centre-board", 1024., 256., capsule);
    for &d in boards.iter().filter(|&&d| d - 3.2 > a && d + 3.2 < z) {
        let field = Picture { b, at: &|u, h| b.coord(d + right * u, x - sign * 0.162, h) };
        field.rect([0.5, 3.], [AT - 0.52, AT + 0.52], 0x4c8558);
        let slash = Picture { b, at: &|u, h| b.coord(d + right * u, x - sign * 0.166, h) };
        for u in [1.25, 1.75, 2.25] {
            slash.quad([[u, AT - 0.52], [u + 0.2, AT - 0.52], [u + 0.72, AT + 0.52], [u + 0.52, AT + 0.52]], 0xa59d80, 1.);
        }
        b.face(key, d, x - sign * 0.172, AT, 2.08, 0.52, -sign * HALF, 0xffffff, 0.);
    }
}
/// Kkachisan shows the purple of Line 5 right above the green band (2827,
/// 2885, 3998). The benches have a timber rail fixed to the tiles (25310, 35274).
fn purple_band(b: &Batch, side: &Side) {
    let &Side { a, z, x, sign, floor, centre, half, .. } = side;
    let q = x + sign * 0.022;
    b.sweep(Mat::STRIP, a, z, &[P3(q, 2.58, 0.647), P3(q, 2.71, 0.647)], 0x6d4b98, 1., 3.2);
    // The bays of the wall benches in station.rs.
    let bays: &[f64] = if half <= 20.8 { &[-14.1, 14.1] } else { &[-37.6, -18.8, 18.8, 37.6] };
    for &off in bays {
        let d = centre + off;
        if js::abs(off) + 2. < half && d > a && d < z {
            b.box_(Mat::PAINT, d, x + sign * 0.04, floor + 0.8, 0.045, 0.15, 1.9, 0x8a3f22);
        }
    }
}

/// A birch over a low table with timber seats, beside dark cabinets, at the
/// back of the hall of Mullae (37124).
fn tree_seat(b: &Batch, hall: &Hall, posts: &[[f64; 4]]) {
    const BLACK: u32 = 0x27272a;
    let &Hall { y, a, left, right, .. } = hall;
    // Left of the blossoms on the back wall.
    let (d, x) = (a + 1.1, (left + right) / 2. - 3.);
    if x - 1.2 < left + 0.2 || posts.iter().any(|p| (p[0] - d).hypot(p[1] - x) < p[2] + 1.2) {
        return;
    }
    b.box_(Mat::PAINT, d, x, y + 0.2, 0.7, 0.4, 0.62, BLACK);
    for s in [-1., 1.] {
        b.box_(Mat::PAINT, d, x + s * 0.63, y + 0.42, 0.62, 0.05, 0.72, 0xa9713f);
        for q in [-0.3, 0.3] {
            b.box_(Mat::STEEL, d + q, x + s * 0.88, y + 0.2, 0.05, 0.4, 0.05, BLACK);
        }
    }
    let at = |u: f64, v: f64, h: f64| b.coord(d + u, x + v, y + h);
    b.rod(Mat::PAINT, at(0., 0., 0.4), at(0.03, 0.05, 1.95), 0.055, 0xd6d2c4, 0.);
    for h in [0.7, 1.05, 1.3, 1.62] {
        b.box_(Mat::PAINT, d, x, y + h, 0.12, 0.02, 0.12, 0x4e4a43);
    }
    let rng = random(235.);
    for i in js::range(0., 7.) {
        let t = i * PI * 2. / 7.;
        let tip = [js::cos(t) * 0.72, js::sin(t) * 0.95, 2.25 + 0.08 * (i % 3.)];
        b.rod(Mat::PAINT, at(0.02, 0.03, 1.5 + 0.06 * i), at(tip[0], tip[1], tip[2]), 0.016, 0x8d8674, 0.);
        for k in 0..22 {
            let [u, v, h] = tip.map(|q| q + (rng.next() - 0.5) * 0.62);
            let (turn, r) = (rng.next() * PI, 0.05 + 0.04 * rng.next());
            let (p, q) = (js::cos(turn) * r, js::sin(turn) * r);
            let color = [0x5f7d3c, 0x7b9650, 0x4b6a33][k % 3];
            let leaf = [at(u - p, v - q, h), at(u, v, h - r), at(u + p, v + q, h), at(u, v, h + r)];
            b.quad(Mat::PAINT, leaf[0], leaf[1], leaf[2], leaf[3], color, 1.);
            b.quad(Mat::PAINT, leaf[3], leaf[2], leaf[1], leaf[0], color, 1.);
        }
    }
    if x - 2.3 > left + 0.2 {
        for (o, h) in [(1.5, 0.85), (2., 1.3)] {
            b.box_(Mat::PAINT, a + 0.24, x - o, y + h / 2., 0.48, h, 0.44, BLACK);
        }
    }
}

/// Glazed bricks in browns and cream round the doors past the gates of
/// Yeongdeungpo-gu Office (38066).
fn mixed_bricks(b: &Batch, upper: &Upper) {
    let &Upper { hall, top, bare, .. } = upper;
    let &Hall { y, z, gate, left, .. } = hall;
    let d = gate + 13.3;
    if d + 1.5 > z || !bare(d, 1.25, 0) {
        return;
    }
    let ground = Picture { b, at: &|u, h| b.coord(d + u, left + 0.02, y + h) };
    ground.rect([-1.2, 1.2], [0.14, top - y], 0xc9c3ba);
    let face = Picture { b, at: &|u, h| b.coord(d + u, left + 0.024, y + h) };
    const TONES: [u32; 5] = [0xe4dccf, 0xa58a78, 0xcbb9a8, 0x8f7465, 0xddd2c4];
    for k in js::range(0., js::floor((top - y - 0.14) / 0.1)) {
        for i in js::range(0., 10.) {
            let tone = TONES[(k * 3. + i * 7. + js::floor(k * i / 4.)) as usize % 5];
            let (l, h) = (-1.2 + i * 0.24, 0.14 + k * 0.1);
            face.rect([l + 0.004, l + 0.236], [h + 0.004, h + 0.096], tone);
        }
    }
}

/// Folded green sheets under the ceiling along the way down at Hongik
/// University (31197, 31196). Their folds are our own.
fn green_folds(b: &Batch, hall: &Hall, top: f64) {
    const TONES: [u32; 3] = [0x6cbf3f, 0x84cd58, 0x55a534];
    let &Hall { y, left, right, well: [from, to], .. } = hall;
    let n = js::max(3., js::round((to - from) / 1.1));
    let step = (to - from) / n;
    for (x, s) in [(left, 1.), (right, -1.)] {
        // Above the pictures on the wall.
        let low = |k: f64| b.coord(from + k * step, x + s * 0.03, y + if k % 2. == 0. { 2.44 } else { 2.7 });
        let high = |k: f64| b.coord(from + js::min(n, k + 0.5) * step, x + s * if k % 2. == 0. { 0.55 } else { 0.3 }, top - 0.03);
        for k in js::range(0., n) {
            let i = k as usize;
            for (p, q, r, tone) in [(low(k), low(k + 1.), high(k), TONES[i % 3]), (high(k), high(k + 1.), low(k + 1.), TONES[(i + 1) % 3])] {
                b.quad(Mat::PAINT, p, q, r, r, tone, 1.);
                b.quad(Mat::PAINT, r, q, p, p, tone, 1.);
            }
        }
    }
}

/// A green drum under the ceiling over a pale disc in the floor, and dark
/// plates round the heads of some columns at Ewha Womans University (29903, 33612).
fn lime_drum(b: &Batch, upper: &Upper) {
    const R: f64 = 0.95;
    let &Upper { hall, top, posts, .. } = upper;
    let &Hall { y, z, gate, left, right, .. } = hall;
    for &[d, x, r, h] in posts.iter().step_by(3) {
        b.pole(Mat::PAINT, d, x, y + h - 0.13, r + 0.28, 0.08, 0x2f2d2e);
    }
    // Between the hanging board and the lamp to the exits.
    let (d, x) = (gate + 8.6, (left + right) / 2.);
    let free = posts.iter().all(|p| (p[0] - d).hypot(p[1] - x) > p[2] + R + 0.1);
    if d + R + 0.5 > z || js::abs(z - 3.7 - d) < R + 0.3 || !free {
        return;
    }
    b.pole(Mat::PAINT, d, x, top - 0.15, R, 0.3, 0x9db84a);
    b.pole(Mat::BASE, d, x, y + 0.004, R, 0.008, 0xdcdad4);
}

/// Boards with open joints across the ceiling (242: 32550, 39633; 243: 33488,
/// 31654; 234-1: 25309, 26922).
fn boards(b: &Batch, hall: &Hall, top: f64, color: u32) {
    let &Hall { a, z, gate, left, right, tall, high, .. } = hall;
    if tall.is_some() || high.is_some() {
        return;
    }
    // As bright as the panels just above, see `build_hall`.
    let glow = |d: f64, _: f64, _: f64| 2.2 + 0.12 * js::cos((d - gate) * PI / 1.5);
    let lit = Sweep { lum: Some(&glow), uv_origin: a, ..Sweep::default() };
    b.sweep_with(CEILING_BOARD, a, z, &[P(left, top - 0.006), P(right, top - 0.006)], color, CEILING_PITCH, 1.5, lit);
}

/// Dark courses in the floor before the machines and past the gates
/// (242: 39629, 39630; 243: 31653, 31654, 29699).
fn floor_lines(b: &Batch, hall: &Hall, color: u32) {
    let &Hall { y, z, gate, left, right, .. } = hall;
    let lay = |u: f64, v: f64, l: f64, r: f64| b.sweep(GLOSS_PAVING, u, v, &[P(l, y + 0.004), P(r, y + 0.004)], color, 2.4, 3.2);
    lay(gate + 1.5, gate + 1.8, left + 1.5, right - 1.5);
    for x in [left + 1.5, right - 1.8] {
        lay(gate + 1.8, z - 0.6, x, x + 0.3);
    }
}

/// White panels by the stairs of Ahyeon with dark green dots that thin out
/// downwards (32551).
fn dotted_panels(b: &Batch, upper: &Upper) {
    let &Upper { hall, bare, .. } = upper;
    let &Hall { y, left, right, well: [from, to], .. } = hall;
    let d = from + 1.6;
    if d + 1.3 > to + 0.2 {
        return;
    }
    for (i, (x, s)) in [(left, 1.), (right, -1.)].into_iter().enumerate() {
        if !bare(d, 1.3, i) {
            continue;
        }
        let sheet = Picture { b, at: &|u, h| b.coord(d + u, x + s * 0.02, y + h) };
        let dots = Picture { b, at: &|u, h| b.coord(d + u, x + s * 0.024, y + h) };
        for l in [-1.2, 0.04] {
            sheet.rect([l, l + 1.16], [0.14, 2.7], 0xeeede8);
            for k in 0..11_u32 {
                for j in 0..7_u32 {
                    if (j * 5 + k * 3) % 11 < k {
                        continue;
                    }
                    let (u, h, r) = (l + 0.13 + f64::from(j) * 0.15, 2.6 - f64::from(k) * 0.14, 0.036);
                    // Two halves of a hexagon.
                    for q in [-r, r] {
                        dots.quad([[u - r, h], [u - r / 2., h + q * 0.87], [u + r / 2., h + q * 0.87], [u + r, h]], 0x24513a, 1.);
                    }
                }
            }
        }
    }
}

/// A strip of dark folded sheet across the ceiling over the gates of
/// Yangcheon-gu Office (46248, 46249, 25640).
fn ribbed_strip(b: &Batch, hall: &Hall, top: f64) {
    let &Hall { gate, left, right, tall, high, .. } = hall;
    if tall.is_some() || high.is_some() {
        return;
    }
    let sky = Picture { b, at: &|d, x| b.coord(gate + d, x, top - 0.006) };
    for k in js::range(0., 20.) {
        let d = -2.4 + k * 0.24;
        for (from, to, tone) in [(0., 0.13, 0x8d8a83), (0.13, 0.24, 0x45433f)] {
            sky.quad([[d + from, left], [d + to, left], [d + to, right], [d + from, right]], tone, 2.);
        }
    }
}

/// Dark green beams in squares under the ceiling outside the gates of
/// Sinjeongnegeori (25658, 39608). The real hall is higher.
fn green_grid(b: &Batch, hall: &Hall, top: f64) {
    const W: f64 = 0.06;
    let &Hall { z, gate, left, right, tall, high, .. } = hall;
    if tall.is_some() || high.is_some() {
        return;
    }
    let sky = Picture { b, at: &|d, x| b.coord(d, x, top - 0.006) };
    let from = gate + 1.4;
    for d in js::upto(from, z - 0.2, 1.2) {
        sky.quad([[d - W, left], [d + W, left], [d + W, right], [d - W, right]], 0x3e4f3e, 2.);
    }
    let n = js::round((right - left) / 1.2);
    for i in js::range(1., n) {
        let x = left + (right - left) * i / n;
        // In lengths, so that they follow the curve of the line.
        for d in js::upto(from, z - 1.4, 1.2) {
            sky.quad([[d, x - W], [d + 1.2, x - W], [d + 1.2, x + W], [d, x + W]], 0x3e4f3e, 2.);
        }
    }
}

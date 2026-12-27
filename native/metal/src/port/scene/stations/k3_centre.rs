//! Line 3 from Dongnimmun to Dongguk University, read station by station from
//! the photographs named at each piece: the rough stone of Gyeongbokgung, the
//! lit pillar and the boards of Anguk, tiles on the columns of three halls,
//! benches, and the glass house over exit 4 of Dongnimmun. Sizes and places are
//! estimates. Pictures are our own.
use super::exit_form::Site;
use super::hall_fittings::print;
use super::k3_north::{Kerb, plate};
use super::k3_survey::sheet;
use super::line2_halls::Upper;
use super::nine_ceiling::Room;
use crate::canvas::{Pen, canvas_map, hex};
use crate::js::{self, PI};
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::platform_finish::{GRAIN_PITCH, WALL_GRAIN, Wall, finish_materials};
use crate::scene::station_plaques::text;
use crate::scene::subway_entrances::Entrance;
use std::sync::Arc;

// ---- Walls ----

/// Side of the picture of rough stones.
const STONES: f64 = 2.4;
/// Covers the length `run` of a side wall whose face is at `x`. Tells whether it
/// did, for the walls without a row in `hall-patterns.json`.
pub fn wall(b: &Batch, id: &str, run: [f64; 2], [x, sign]: [f64; 2], [y, top]: [f64; 2]) -> bool {
    let line = [P3(x + sign * 0.006, y, 0.82), P(x + sign * 0.006, y + 1.2), P3(x + sign * 0.006, top, 0.92)];
    match id {
        // Rough blocks in wide pale joints on a foot of large stones (18880, 26269,
        // 26316, 32489, 34453, 39489).
        "327" => {
            b.sweep(rough_stones(b), run[0], run[1], &line, WHITE, STONES, 3.2);
            let foot = [P(x + sign * 0.03, y), P(x + sign * 0.03, y + 0.3), P(x, y + 0.31)];
            b.sweep(Mat::BASE, run[0], run[1], &foot, 0x8b8982, 1., 3.2);
            true
        }
        // Red brick faces the pale tiles (27352, 31426, 36993, 36994, 37003).
        "328" if sign < 0. => {
            finish_materials(&b.kit);
            b.sweep(Wall::Brick.material(), run[0], run[1], &line, 0x9c7460, Wall::Brick.pitch(), 3.2);
            true
        }
        // Strips and a top band of pale granite on the upright tiles (27402, 36988, 36991).
        "328" => {
            finish_materials(&b.kit);
            let mid = (run[0] + run[1]) / 2.;
            let stone = |from: f64, to: f64, low: f64, out: f64| {
                let u = x + sign * out;
                b.sweep(WALL_GRAIN, from, to, &[P(u, low), P(u, top)], 0xc6c3bc, GRAIN_PITCH, 3.2);
            };
            // Counted from the middle, so both ways along the line agree.
            let count = js::floor(js::max(0., (run[1] - run[0]) / 2. - PILASTER / 2.) / PILASTERS);
            for n in js::range(-count, count + 1.) {
                let d = mid + n * PILASTERS;
                stone(d - PILASTER / 2., d + PILASTER / 2., y, 0.014);
            }
            stone(run[0], run[1], top - 0.25, 0.012);
            false
        }
        _ => {
            super::k3_south::wall(b, id, run, [x, sign], y);
            false
        }
    }
}
/// Anguk: width and spacing of the granite strips, estimates from the tiles beside them.
const PILASTER: f64 = 0.45;
const PILASTERS: f64 = 3.;
fn rough_stones(b: &Batch) -> Mat {
    let name = "Gyeongbokgung rough stones";
    let key = mat(name);
    if !b.kit.has(key) {
        let map = canvas_map(1024., 1024., |p, w, _| stones(p, w)).repeating();
        b.kit.set(name, Material { map: Some(Arc::new(map)), roughness: 0.86, ..Material::standard() });
    }
    key
}
fn stones(p: &Pen, w: f64) {
    const ACROSS: f64 = 8.;
    const ROWS: f64 = 10.;
    let rng = random(327.);
    p.set_fill_style(hex(0xaaa69b));
    p.fill_rect(0., 0., w, w);
    let (u, v) = (w / ACROSS, w / ROWS);
    for j in js::range(0., ROWS) {
        for i in js::range(0., ACROSS) {
            let tone = [0x7f7d77, 0x8b8982, 0x75746f, 0x94928a][(rng.next() * 3.99) as usize];
            let ragged = [rng.next(), rng.next(), rng.next(), rng.next()].map(|r| 5. + r * 7.);
            let x = (i + if j % 2. == 1. { 0.5 } else { 0. }) * u;
            let y = j * v;
            // Blocks over the edge go on at the other side.
            for x in [x, x - w] {
                let block = |inset: f64, color: u32| {
                    p.set_fill_style(hex(color));
                    p.begin_path();
                    p.move_to(x + ragged[0] + inset, y + ragged[1] + inset);
                    p.line_to(x + u - ragged[2] - inset, y + ragged[3] + inset);
                    p.line_to(x + u - ragged[1] - inset, y + v - ragged[0] - inset);
                    p.line_to(x + ragged[3] + inset, y + v - ragged[2] - inset);
                    p.fill();
                };
                // A dark rim round a face that stands out.
                block(0., 0x5f5e5a);
                block(5., tone);
            }
        }
    }
}

// ---- Columns ----

/// The dress of a column of a hall, `[d, x, y]` at its foot. A square one is
/// 0.8 of `r` deep on each side.
pub fn shaft(b: &Batch, id: &str, [d, x, y]: [f64; 3], r: f64) {
    let half = r * 0.8;
    // A patch on one of the four faces: middle along it, height, width and depth.
    let patch = |face: usize, u: f64, h: f64, wide: f64, tall: f64, color: u32| {
        let out = if face % 2 == 0 { half } else { -half };
        if face < 2 {
            b.box_(Mat::BASE, d + out, x + u, y + h, wide, tall, 0.012, color);
        } else {
            b.box_(Mat::BASE, d + u, x + out, y + h, 0.012, tall, wide, color);
        }
    };
    match id {
        // Dark tiles in turn on two files of each face (29418, 31267, 41374, 41375).
        "329" => {
            for face in 0..4 {
                for file in [-0.5, 0.5] {
                    for row in (0..2).chain(7..13) {
                        let side = if row % 2 == 0 { -0.05 } else { 0.05 };
                        patch(face, file * half + side, 0.25 + f64::from(row) * 0.2, 0.094, 0.192, 0x3f4245);
                    }
                }
            }
        }
        // Orange tiles on edge round the middle, every other file (25811, 31646).
        "330" => {
            let files = js::floor(half * 2. / 0.1 / 2.) * 2. - 1.;
            for face in 0..4 {
                for i in js::range(0., files).filter(|i| i % 2. == 0.) {
                    for row in js::range(0., 4.) {
                        patch(face, (i - (files - 1.) / 2.) * 0.1, 1.45 + row * 0.2, 0.094, 0.192, 0xc9713f);
                    }
                }
            }
        }
        _ => {}
    }
}

// ---- Halls ----

/// Called by k3_north.rs for halls without windows and doors on the lines `K3`.
pub fn hall(b: &Batch, id: &str, upper: &Upper, room: &Room) {
    match id {
        "327" => {
            immortal_gate(b, upper, room);
            relief(b, upper, room);
        }
        "328" => {
            boards(b, upper);
            pillar(b, upper, room);
            frieze(b, upper, room);
            blue_well(b, upper, room);
        }
        "331" => wooden_bench(b, upper, room),
        "332" => black_seats(b, upper, room),
        _ => super::k3_south::hall(b, id, upper, room),
    }
}
/// Gyeongbokgung: the gate of long life, a copy in pale stone of the one in the
/// palace garden, on the floor of the ticket hall (27292, 27401). Its place in
/// the hall is an estimate.
fn immortal_gate(b: &Batch, upper: &Upper, room: &Room) {
    const STONE_PALE: u32 = 0xc3c0b7;
    const HALF_WIDE: f64 = 1.3;
    let &Room { left, right, gate, z, y, lane, .. } = room;
    let clear = |d: f64, x: f64| {
        x - HALF_WIDE > left + 1.
            && x + HALF_WIDE < right - 0.6
            && d < z - 3.
            && upper.posts.iter().all(|&[p, q, r, _]| [-1., 0., 1.].iter().all(|&s: &f64| js::hypot(&[p - d, q - x - s * 0.98]) > r + 0.45))
    };
    let places = [11.5, 9., 13.5].into_iter().flat_map(|u| [-2.4, 2.4, -3.4, 3.4].map(|v| [gate + u, lane + v]));
    let Some([d, x]) = places.into_iter().find(|&[d, x]| clear(d, x)) else { return };
    for s in [-1., 1.] {
        b.box_(Mat::BASE, d, x + s * 0.98, y + 0.16, 0.56, 0.32, 0.52, 0xa5a299);
        b.box_(Mat::BASE, d, x + s * 0.98, y + 1.22, 0.34, 1.8, 0.28, STONE_PALE);
        // A small block in each corner below the lintel.
        b.box_(Mat::BASE, d, x + s * 0.76, y + 2.07, 0.1, 0.1, 0.28, STONE_PALE);
        b.face(Mat::SHADOW, d, x + s * 0.98, y + 0.016, 0.8, 0.8, 0., WHITE, -HALF);
    }
    b.box_(Mat::BASE, d, x, y + 2.33, 2.3, 0.42, 0.28, STONE_PALE);
    let key = print(b, "Gyeongbokgung gate name", 256., 72., 0.62, gate_name);
    for (side, yaw) in [(-1., 0.), (1., PI)] {
        b.face(key, d + side * 0.158, x, y + 2.33, 1.05, 0.3, yaw, WHITE, 0.);
    }
}
fn gate_name(p: &Pen) {
    p.set_fill_style(hex(0xc3c0b7));
    p.fill_rect(0., 0., 256., 72.);
    // Read from the right, as carved.
    text(p, "門老不", 128., 38., 50., 236., hex(0x34322e), 700, false);
}
/// Gyeongbokgung: a long relief of riders and walkers in pale stone on a pale
/// foot with a black skirting (26357, 39482). The figures are our own; which wall it is on is an
/// estimate.
fn relief(b: &Batch, upper: &Upper, room: &Room) {
    const LONG: f64 = 4.8;
    let &Room { left, gate, y, .. } = room;
    let (d, half) = (gate - 10., LONG / 2. + 0.08);
    if d - half < upper.hall.a + 0.4 || !(upper.bare)(d, half, 0) {
        return;
    }
    b.box_(Mat::BASE, d, left + 0.065, y + 0.04, 0.11, 0.08, half * 2., 0x252523);
    b.box_(Mat::BASE, d, left + 0.06, y + 0.39, 0.1, 0.62, half * 2., 0xaaa79f);
    b.box_(Mat::BASE, d, left + 0.05, y + 1.62, 0.08, 1.84, half * 2., 0xbdbab1);
    let key = print(b, "Gyeongbokgung relief", 1024., 440., 0.62, procession);
    b.face(key, d, left + 0.095, y + 1.62, LONG, 1.76, HALF, WHITE, 0.);
}
/// Each figure twice: its shade below and to the right, then the lit stone.
fn procession(p: &Pen) {
    let (w, h) = (1024., 440.);
    p.set_fill_style(hex(0xb4b1a8));
    p.fill_rect(0., 0., w, h);
    let rng = random(3270.);
    for _ in 0..2600 {
        p.set_fill_style(hex(if rng.next() < 0.5 { 0xa29f96 } else { 0xc3c0b7 }));
        p.fill_rect(rng.next() * w, rng.next() * h, 3., 3.);
    }
    let disc = |x: f64, y: f64, rx: f64, ry: f64| {
        p.save();
        p.translate(x, y);
        p.scale(rx, ry);
        p.begin_path();
        p.arc(0., 0., 1., 0., PI * 2.);
        p.fill();
        p.restore();
    };
    let line = |wide: f64, from: [f64; 2], to: [f64; 2]| {
        p.set_line_width(wide);
        p.begin_path();
        p.move_to(from[0], from[1]);
        p.line_to(to[0], to[1]);
        p.stroke();
    };
    for (shift, color) in [(7., 0x77746c), (0., 0xd4d1c8)] {
        p.set_fill_style(hex(color));
        p.set_stroke_style(hex(color));
        for i in 0..7 {
            let x = 80. + f64::from(i) * 144. + shift;
            let base = h - 40. + shift;
            if i % 3 == 2 {
                // A walker with a banner.
                line(22., [x - 8., base - 90.], [x - 22., base]);
                line(22., [x + 8., base - 90.], [x + 20., base]);
                disc(x, base - 140., 30., 62.);
                disc(x + 2., base - 222., 20., 22.);
                line(9., [x + 36., base - 20.], [x + 44., base - 330.]);
                disc(x + 72., base - 305., 30., 20.);
                continue;
            }
            // A horse in step and its rider.
            let step = if i % 2 == 0 { 16. } else { -12. };
            for (leg, stride) in [(-44., step), (-20., -step), (26., step), (48., -step)] {
                line(14., [x + leg, base - 100.], [x + leg + stride, base - js::max(0., -stride)]);
            }
            disc(x, base - 118., 68., 36.);
            line(32., [x + 46., base - 130.], [x + 72., base - 190.]);
            disc(x + 84., base - 196., 28., 16.);
            line(12., [x - 62., base - 128.], [x - 88., base - 70.]);
            disc(x - 4., base - 190., 24., 46.);
            disc(x, base - 252., 19., 21.);
            line(13., [x - 4., base - 210.], [x + 44., base - 170.]);
            line(16., [x - 8., base - 160.], [x + 18., base - 96.]);
        }
    }
}
/// Anguk: dark boards at uneven heights over a line of light along the pale wall
/// (27402, 27445, 29556, 29557). They hang inside the gates, clear of the posters.
fn boards(b: &Batch, upper: &Upper) {
    let &Hall { a, y, gate, left, .. } = upper.hall;
    let (from, to) = (js::max(a + 0.6, gate - 14.), gate - 6.5);
    if to - from < 2. {
        return;
    }
    let key = print(b, "Anguk boards", 256., 160., 0.8, lines_of_text);
    b.box_(Mat::RUBBER, (from + to) / 2., left + 0.02, y + 1.6, 0.03, 0.2, to - from, 0x35302c);
    for h in [1.49, 1.71] {
        b.box_(Mat::LAMP, (from + to) / 2., left + 0.02, y + h, 0.02, 0.018, to - from, 0xffe9c4);
    }
    let sizes = [(0.5, 0.3, 0.), (0.36, 0.42, 0.17), (0.44, 0.26, -0.14), (0.3, 0.3, 0.04), (0.52, 0.34, -0.2), (0.4, 0.28, 0.12)];
    let mut d = from;
    for &(wide, high, lift) in sizes.iter().cycle() {
        if d + wide > to {
            break;
        }
        let at = d + wide / 2.;
        b.box_(Mat::RUBBER, at, left + 0.06, y + 1.6 + lift, 0.05, high, wide, 0x1d1e20);
        b.face(key, at, left + 0.087, y + 1.6 + lift, wide - 0.03, high - 0.03, HALF, WHITE, 0.);
        d += wide + 0.12;
    }
}
fn lines_of_text(p: &Pen) {
    p.set_fill_style(hex(0x1d1e20));
    p.fill_rect(0., 0., 256., 160.);
    p.set_fill_style(hex(0xe9e7e0));
    p.fill_rect(18., 18., 96., 9.);
    p.set_fill_style(hex(0x9b9a95));
    for (i, wide) in [120., 108., 116., 74.].into_iter().enumerate() {
        p.fill_rect(18., 44. + i as f64 * 15., wide, 4.);
    }
    p.set_fill_style(hex(0x6f6c66));
    p.fill_rect(156., 40., 82., 96.);
}
/// Anguk: a long stone relief of wheels, roofs and clouds high on the wall behind the lit
/// pillar (28986, 29556, 34836). The figures are our own, the place and the
/// size are estimates.
fn frieze(b: &Batch, upper: &Upper, room: &Room) {
    let &Room { left, gate, z, y, top, .. } = room;
    let (d, half) = (gate + 13.2, 2.6);
    let tall = js::min(0.72, top - y - 2.28);
    if d + half > z - 0.6 || tall < 0.45 || !(upper.bare)(d, half, 0) {
        return;
    }
    let h = y + 2.22 + tall / 2.;
    b.box_(Mat::BASE, d, left + 0.03, h, 0.05, tall + 0.04, half * 2. + 0.06, 0x8c8980);
    let key = print(b, "Anguk frieze", 1024., 144., 0.62, carved);
    b.face(key, d, left + 0.062, h, half * 2., tall, HALF, WHITE, 0.);
}
/// A wheel at each end, tiled roofs, clouds and a beast holding a ring, each
/// first as a shade and then as lit stone.
fn carved(p: &Pen) {
    p.set_fill_style(hex(0xb9b4a7));
    p.fill_rect(0., 0., 1024., 144.);
    let ring = |x: f64, y: f64, r: f64| {
        p.begin_path();
        p.arc(x, y, r, 0., PI * 2.);
        p.stroke();
    };
    let disc = |x: f64, y: f64, r: f64| {
        p.begin_path();
        p.arc(x, y, r, 0., PI * 2.);
        p.fill();
    };
    let line = |from: [f64; 2], to: [f64; 2]| {
        p.begin_path();
        p.move_to(from[0], from[1]);
        p.line_to(to[0], to[1]);
        p.stroke();
    };
    for (shift, color) in [(4., 0x7c776c), (0., 0xd6d2c6)] {
        p.set_fill_style(hex(color));
        p.set_stroke_style(hex(color));
        p.set_line_width(5.);
        // Bands of mist along the top and the foot.
        for i in 0..14 {
            let x = f64::from(i) * 74. + shift;
            let low = f64::from(i % 3) * 5.;
            line([x, 24. + low + shift], [x + 52., 20. + low + shift]);
            line([x + 20., 128. - low + shift], [x + 78., 124. - low + shift]);
        }
        for x in [62., 962.] {
            let (x, y) = (x + shift, 72. + shift);
            ring(x, y, 42.);
            ring(x, y, 31.);
            disc(x, y, 9.);
            for k in 0..4 {
                let t = f64::from(k) * PI / 4.;
                line([x - js::cos(t) * 31., y - js::sin(t) * 31.], [x + js::cos(t) * 31., y + js::sin(t) * 31.]);
            }
        }
        for (x, y) in [(170., 82.), (260., 64.), (360., 86.), (700., 78.), (790., 58.), (870., 88.)] {
            let (x, y) = (x + shift, y + shift);
            // A roof with turned-up eaves and its tiles.
            line([x - 52., y], [x - 30., y + 8.]);
            line([x - 30., y + 8.], [x + 30., y + 8.]);
            line([x + 30., y + 8.], [x + 52., y]);
            line([x - 40., y + 6.], [x - 14., y - 24.]);
            line([x - 14., y - 24.], [x + 14., y - 24.]);
            line([x + 14., y - 24.], [x + 40., y + 6.]);
            for k in -2..=2 {
                let u = f64::from(k) * 11.;
                line([x + u * 0.5, y - 21.], [x + u, y + 6.]);
            }
        }
        for x in [130., 215., 315., 405., 610., 655., 745., 835., 905.] {
            let (x, y) = (x + shift, 108. + shift);
            ring(x, y, 12.);
            ring(x + 17., y + 4., 9.);
            disc(x, y, 4.);
        }
        // The beast face, its mane and the ring in its mouth.
        let (x, y) = (555. + shift, 66. + shift);
        ring(x, y - 4., 52.);
        for k in 0..12 {
            let t = f64::from(k) * PI / 6.;
            ring(x + js::cos(t) * 42., y - 4. + js::sin(t) * 42., 10.);
        }
        disc(x, y, 24.);
        for u in [-19., 19.] {
            disc(x + u, y - 20., 10.);
        }
        ring(x, y + 40., 24.);
    }
}
/// Side of one picture of the blue tiles in metres.
const BLUE_PITCH: f64 = 1.2;
/// Anguk: walls of deep blue tiles stand on both sides of the stairs down to the
/// trains (27175, 27353, 29557). Their length and thickness are estimates.
fn blue_well(b: &Batch, upper: &Upper, room: &Room) {
    const THICK: f64 = 0.34;
    const LONG: f64 = 2.6;
    let &Room { left, right, y, top, .. } = room;
    let &Hall { well: [_, end], ref flights, .. } = upper.hall;
    let key = blue_tiles(b);
    let (a, z, high) = (end - LONG, end + 0.05, top - 0.02);
    for flight in flights {
        for s in [-1., 1.] {
            let x = flight.x + s * (flight.width / 2. + 0.3 + THICK / 2.);
            let (near, far) = (x - THICK / 2., x + THICK / 2.);
            let another = flights.iter().any(|f| near < f.x + f.width / 2. && far > f.x - f.width / 2.);
            if another || near < left + 0.9 || far > right - 0.9 {
                continue;
            }
            // The core lies behind the faces of tiles.
            b.box_(Mat::BASE, (a + z) / 2., x, (y + high) / 2., THICK - 0.02, high - y, z - a - 0.02, 0x262a62);
            let at = |d: f64, x: f64, h: f64| b.coord(d, x, h);
            let face = |from: [f64; 2], to: [f64; 2]| {
                let wide = js::hypot(&[to[0] - from[0], to[1] - from[1]]) / BLUE_PITCH;
                let up = (high - y) / BLUE_PITCH;
                let corners = [
                    (at(from[0], from[1], y), [0., 0.]),
                    (at(to[0], to[1], y), [wide, 0.]),
                    (at(to[0], to[1], high), [wide, up]),
                    (at(from[0], from[1], high), [0., up]),
                ];
                let [p, q, r, t] = corners;
                b.quad_uv(key, [p, q, r, t], WHITE);
                b.quad_uv(key, [t, r, q, p], WHITE);
            };
            face([a, near], [z, near]);
            face([a, far], [z, far]);
            face([z, near], [z, far]);
            face([a, near], [a, far]);
        }
    }
}
fn blue_tiles(b: &Batch) -> Mat {
    let name = "Anguk blue tiles";
    let key = mat(name);
    if !b.kit.has(key) {
        let map = canvas_map(384., 384., |p, w, _| small_blue(p, w)).repeating();
        b.kit.set(name, Material { map: Some(Arc::new(map)), roughness: 0.3, ..Material::standard() });
    }
    key
}
/// Six tiles each way, some with a short raised mark.
fn small_blue(p: &Pen, w: f64) {
    p.set_fill_style(hex(0x191c45));
    p.fill_rect(0., 0., w, w);
    let rng = random(3280.);
    let side = w / 6.;
    for i in 0..6 {
        for j in 0..6 {
            let (x, y) = (f64::from(i) * side, f64::from(j) * side);
            let tone = [0x2b307a, 0x303686, 0x272b6e][(rng.next() * 2.99) as usize];
            p.set_fill_style(hex(tone));
            p.fill_rect(x + 1.5, y + 1.5, side - 3., side - 3.);
            if rng.next() < 0.6 {
                p.set_fill_style(hex(0x565cae));
                let (u, v) = (x + 8. + rng.next() * 30., y + 8. + rng.next() * 40.);
                p.fill_rect(u, v, 16., 5.);
            }
        }
    }
}

/// Radius of the lit pillar over its corners.
const GLOW: f64 = 0.42;
/// Anguk: a pillar of coloured light with eight sides before a screen of bent
/// steel (23518, 27403, 28986, 36989).
fn pillar(b: &Batch, upper: &Upper, room: &Room) {
    let &Room { left, gate, z, y, top, lane, .. } = room;
    let (d, x) = (gate + 13.2, left + 2.4);
    let clear = upper.posts.iter().all(|&[p, q, r, _]| js::hypot(&[p - d, q - x]) > r + GLOW + 0.7);
    if d + 1.4 > z - 0.6 || js::abs(lane - x) < GLOW + 0.9 || !clear || !(upper.bare)(d, 1.4, 0) {
        return;
    }
    let key = print(b, "Anguk pillar", 64., 512., 1., |p| glow(p, 64., 512.));
    let (low, high) = (y + 0.24, top - 0.3);
    let at = |i: f64, h: f64| {
        let t = (i + 0.5) * PI / 4.;
        b.coord(d + js::cos(t) * GLOW, x + js::sin(t) * GLOW, h)
    };
    for i in js::range(0., 8.) {
        let corners = [(at(i, low), [0., 0.]), (at(i + 1., low), [1., 0.]), (at(i + 1., high), [1., 1.]), (at(i, high), [0., 1.])];
        let [p, q, r, s] = corners;
        b.quad_uv(key, [p, q, r, s], WHITE);
        b.quad_uv(key, [s, r, q, p], WHITE);
        b.rod(Mat::STEEL, at(i, low), at(i, high), 0.014, 0x4a4c4e, 0.);
    }
    b.octagon(Mat::BASE, d, x, y + 0.12, GLOW + 0.09, 0.24, 0xa9a8a3);
    b.octagon(Mat::BASE, d, x, (high + top) / 2., GLOW + 0.08, top - high, 0xdcdcd8);
    b.face(Mat::SHADOW, d, x, y + 0.016, 1.6, 1.6, 0., WHITE, -HALF);
    // The screen stands off the wall and swings to and fro.
    const N: f64 = 28.;
    let foot = |i: f64, h: f64| b.coord(d - 1.3 + 2.6 * i / N, left + 0.75 + 0.2 * js::sin(i / N * 5. * PI), y + h);
    for i in js::range(0., N) {
        sheet(b, Mat::STEEL, [foot(i, 0.02), foot(i + 1., 0.02), foot(i + 1., 2.15), foot(i, 2.15)], 0xb9b6b2, 1.);
    }
}
/// Bands of uneven coloured sheets, one above the other.
fn glow(p: &Pen, w: f64, h: f64) {
    const TONES: [u32; 9] = [0xe8d23c, 0x58c4b8, 0xe87fb4, 0x4f9fdc, 0xf0a04a, 0xb68ad8, 0xd8553a, 0x53b070, 0xf2b85c];
    let rng = random(328.);
    let rows = 24;
    let deep = h / f64::from(rows);
    for row in 0..rows {
        p.set_fill_style(hex(TONES[(row * 4 % 9) as usize]));
        p.fill_rect(0., f64::from(row) * deep, w, deep);
        p.set_fill_style(hex(0xffffff));
        for i in 0..5 {
            p.set_global_alpha(rng.next() * 0.3);
            p.fill_rect(f64::from(i) * w / 5., f64::from(row) * deep, w / 5. - 1., deep - 1.);
        }
        p.set_global_alpha(1.);
    }
}
/// Chungmuro: a long wooden bench with a back by the tiled wall (35920).
fn wooden_bench(b: &Batch, upper: &Upper, room: &Room) {
    const WOOD: u32 = 0xb9743c;
    let &Room { left, gate, z, y, .. } = room;
    let (d, half) = (gate + 13., 0.95);
    if d + half > z - 1. || !(upper.bare)(d, half, 0) {
        return;
    }
    for k in 0..4 {
        b.box_(Mat::PAINT, d, left + 0.2 + f64::from(k) * 0.11, y + 0.43, 0.095, 0.035, half * 2., WOOD);
    }
    for k in 0..3 {
        b.box_(Mat::PAINT, d, left + 0.11, y + 0.56 + f64::from(k) * 0.12, 0.03, 0.1, half * 2., WOOD);
    }
    for o in [-0.7, 0.7] {
        b.box_(Mat::RUBBER, d + o, left + 0.36, y + 0.205, 0.4, 0.41, 0.05, 0x3a3634);
        b.box_(Mat::RUBBER, d + o, left + 0.085, y + 0.45, 0.02, 0.86, 0.05, 0x3a3634);
    }
}
/// Dongguk University: a row of black seats under the notices (34927, 37630).
fn black_seats(b: &Batch, upper: &Upper, room: &Room) {
    const COUNT: f64 = 5.;
    const WIDE: f64 = 0.54;
    let &Room { right, gate, z, y, lane, .. } = room;
    let (d, half) = (gate + 11.1, COUNT * WIDE / 2.);
    // The hydrant hangs beside the staff room.
    if d + half > z - 4.9 || right - lane < 1.2 || !(upper.bare)(d, half, 1) {
        return;
    }
    let first = d - half;
    b.box_(Mat::STEEL, d, right - 0.42, y + 0.37, 0.07, 0.05, half * 2., 0x8d9194);
    for i in js::range(0., COUNT) {
        let at = first + (i + 0.5) * WIDE;
        b.box_(Mat::RUBBER, at, right - 0.42, y + 0.42, 0.46, 0.05, WIDE - 0.05, 0x26282b);
        b.box_(Mat::RUBBER, at, right - 0.17, y + 0.64, 0.045, 0.4, WIDE - 0.05, 0x26282b);
    }
    for i in js::range_to(0., COUNT) {
        b.box_(Mat::STEEL, first + i * WIDE, right - 0.4, y + 0.6, 0.38, 0.03, 0.035, 0x8d9194);
        b.box_(Mat::STEEL, first + i * WIDE, right - 0.2, y + 0.5, 0.03, 0.2, 0.035, 0x8d9194);
    }
    for o in [-0.8, 0.8] {
        b.box_(Mat::STEEL, d + o, right - 0.42, y + 0.18, 0.05, 0.36, 0.05, 0x8d9194);
        b.box_(Mat::STEEL, d + o, right - 0.42, y + 0.02, 0.5, 0.04, 0.06, 0x8d9194);
    }
}

// ---- Exits ----

/// Tiles beside the stairs of Chungmuro: a blue line over an orange one (30917,
/// 20852, 20853).
static CHUNGMURO: Kerb = Kerb { wall: Wall::Square, courses: &[(0.03, 0.95, 0xe6e4dc), (0.62, 0.7, 0x6fa9c0), (0.36, 0.44, 0xcf6a3c)], slant: None };
/// Red brick beside those of Dongguk University (31634, 29681).
static DONGGUK: Kerb = Kerb { wall: Wall::Brick, courses: &[(0.03, 0.95, 0x9a5138)], slant: None };
/// Tiles on the inner faces of the walls round the stairs, drawn by k3_north.rs.
pub(super) fn kerb(e: &Entrance) -> Option<&'static Kerb> {
    match (e.station, e.exit) {
        ("충무로", _) => Some(&CHUNGMURO),
        ("동대입구", "3") => Some(&DONGGUK),
        _ => super::k3_south::kerb(e),
    }
}
/// Whether an exit has the roof of this file. It brings its own posts and panes.
pub fn own_roof(e: &Entrance) -> bool {
    !WEB_LOOK && (e.station, e.exit) == ("독립문", "4") || super::k3_south::own_roof(e)
}
/// Lower side of the roof at the part `t` from its tip over the mouth to the back.
fn swoop(t: f64) -> f64 {
    2.78 + 1.5 * js::pow(1. - t, 2.)
}
/// Dongnimmun, exit 4: a house of glass and white sheets in dark frames below a
/// roof that swings up over the mouth (23457).
pub fn roof(b: &Batch, e: &Entrance, s: &Site) {
    if !own_roof(e) {
        return;
    }
    if super::k3_south::own_roof(e) {
        return super::k3_south::roof(b, e, s);
    }
    const N: usize = 9;
    const FRAME: u32 = 0x3f4a55;
    const SHEET: u32 = 0x8f8570;
    const HEAD: f64 = 2.3;
    let (w, front, back) = (e.width, -e.length / 2., e.length / 2.);
    let edge = w / 2. - 0.06;
    let [left, right, ahead, rear] = e.apron;
    let over = |room: f64, most: f64| js::max(0., js::min(most, room - 0.2));
    let out = w / 2. + over(js::min(left, right), 0.4);
    let (tip, tail) = (front - over(ahead, 0.9), back + over(rear, 0.3));
    let under = |v: f64| swoop((v - tip) / (tail - tip));
    let at = |i: usize| tip + (tail - tip) * i as f64 / N as f64;
    const THICK: f64 = 0.16;
    for i in 0..N {
        let (v, q) = (at(i), at(i + 1));
        let (h, k) = (under(v), under(q));
        for (lift, color) in [(0., SHEET), (THICK, 0x59636c)] {
            let p = |u: f64, v: f64, h: f64| (s.point)(u * out, h + lift, v);
            sheet(b, Mat::BASE, [p(-1., v, h), p(1., v, h), p(1., q, k), p(-1., q, k)], color, 1.);
        }
        for side in [-1., 1.] {
            let p = |v: f64, h: f64| (s.point)(side * out, h, v);
            sheet(b, Mat::BASE, [p(v, h), p(q, k), p(q, k + THICK), p(v, h + THICK)], FRAME, 1.);
            // Tan sheets between the glass and the roof.
            let (v, q) = (js::max(front, js::min(back, v)), js::max(front, js::min(back, q)));
            if q - v > 0.01 {
                let p = |v: f64, h: f64| (s.point)(side * edge, h, v);
                sheet(b, Mat::BASE, [p(v, HEAD), p(q, HEAD), p(q, under(q)), p(v, under(v))], SHEET, 1.);
            }
        }
    }
    for v in [tip, tail] {
        (s.block)(Mat::BASE, 0., under(v) + THICK / 2., v, out * 2., THICK, 0.04, FRAME);
    }
    for v in [front + 0.03, back - 0.03] {
        let high = under(v) - HEAD;
        (s.block)(Mat::BASE, 0., HEAD + high / 2., v, edge * 2., high, 0.05, SHEET);
        (s.block)(Mat::STEEL, 0., HEAD, v, w, 0.1, 0.1, FRAME);
    }
    // A grille over the mouth.
    for i in 0..6 {
        (s.block)(Mat::RUBBER, 0.35, under(front) - 0.25 - f64::from(i) * 0.1, front - 0.01, 0.7, 0.04, 0.05, 0x5d564a);
    }
    // Panes and white sheets in turn along both sides.
    const BAYS: usize = 6;
    let bay = |i: usize| front + 0.05 + (e.length - 0.1) * i as f64 / BAYS as f64;
    for side in [-1., 1.] {
        (s.block)(Mat::STEEL, side * edge, HEAD, 0., 0.1, 0.1, e.length, FRAME);
        for i in 0..=BAYS {
            (s.block)(Mat::STEEL, side * edge, (1.05 + HEAD) / 2., bay(i), 0.09, HEAD - 1.05, 0.08, FRAME);
        }
        for i in 0..BAYS {
            let (key, color) = if i % 2 == 0 { (Mat::GLASS, 0xa9c2c6) } else { (Mat::BASE, 0xe6e8e2) };
            (s.block)(key, side * edge, (1.07 + HEAD) / 2., (bay(i) + bay(i + 1)) / 2., 0.03, HEAD - 1.07, bay(i + 1) - bay(i) - 0.08, color);
        }
        // Panes beside the open doors.
        (s.block)(Mat::GLASS, side * (edge - 0.24), HEAD / 2., front + 0.06, 0.4, HEAD - 0.1, 0.03, 0xa9c2c6);
        (s.block)(Mat::STEEL, side * (edge - 0.46), HEAD / 2., front + 0.06, 0.05, HEAD, 0.07, FRAME);
    }
    (s.block)(Mat::GLASS, 0., (0.97 + HEAD) / 2., back - 0.05, edge * 2., HEAD - 0.97, 0.03, 0xa9c2c6);
    plate(b, e, s, [HEAD - 0.12, front - 0.05], 1.2);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::stations::wall_patterns::wall_pattern;

    #[test]
    fn rows_of_the_halls_can_be_read() {
        for id in ["326", "328", "330", "331", "332"] {
            assert!(wall_pattern("K3 hall", id, 0.).is_some(), "{id}");
        }
    }
    #[test]
    fn pictures_can_be_painted() {
        stones(&Pen::new(1024., 1024.), 1024.);
        glow(&Pen::new(64., 512.), 64., 512.);
        lines_of_text(&Pen::new(256., 160.));
        carved(&Pen::new(1024., 144.));
        small_blue(&Pen::new(384., 384.), 384.);
        gate_name(&Pen::new(256., 72.));
        procession(&Pen::new(1024., 440.));
    }
    #[test]
    fn the_roof_clears_the_doors() {
        assert!((0..=20).all(|i| swoop(f64::from(i) / 20.) > 2.7));
    }
}

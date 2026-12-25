//! Yongsan (135) from the square in the east: rotunda, two blocks of the mall,
//! wide steps up to the hall and the long canopy on white columns.
//!
//! Plan: OSM 492705276 (rotunda), 492723094 (left block), 492722395
//! (right block) and 926264165 (square). Heights come from photographs 18428
//! (2025), 47559 (2023), 20062 and 20063 (2020) and 19229 (undated), scaled by
//! the 46 m of the rotunda; the 50 m of its roof agree with the map.
use super::hall_garden::planting;
use super::street_face::{StreetFace, bent, cut_letters, drum_post, poster};
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const WHITE_PANEL: u32 = 0xe0e3e4;
const JOINT: u32 = 0xa9afb2;
const BLUE: u32 = 0x3f7f9c;
const RIM: u32 = 0xdfe3e4;
const STONE: u32 = 0xb9ae9d;
const BRONZE: u32 = 0x7d6243;

/// `a` = 0 is the middle of the rotunda, `floor` the hall above the square.
pub fn yongsan_front(f: &StreetFace, floor: f64) {
    left_block(f);
    right_block(f);
    rotunda(f);
    steps(f, floor);
    canopy(f);
    ring(f, -63., 25.);
    let worn = f.worn();
    f.pave(worn, [-116., 102.], [6., 72.], 0xc9c8c3, 3., 0.);
    for a in js::through(-110., 96., 12.) {
        f.pave(Mat::PAINT, [a, a + 0.5], [30., 72.], 0x8f908e, 2., 0.012);
    }
    for (a, v) in [(-104., 36.), (-90., 38.), (24., 42.), (40., 40.), (56., 38.)] {
        planter(f, a, v);
    }
}

fn planter(f: &StreetFace, a: f64, v: f64) {
    if !f.free(a, v, 3.) {
        return;
    }
    let y = f.ground(a, v);
    f.slab(Mat::GRANITE, [a - 3.4, a + 3.4], [v - 1.4, v + 1.4], [y - 0.4, y + 0.48], 0xb4b1aa);
    f.slab(Mat::CEMENT, [a - 3.2, a + 3.2], [v - 1.2, v + 1.2], [y + 0.3, y + 0.5], 0x4a3d30);
    planting(f.b, 135. + a, 90, 0.62, 0., |p, q| f.at(a - 3.1 + 6.2 * p, v - 1.1 + 2.2 * q, y + 0.48));
}

/// Lines of the panels on a slanting wall.
fn joints(f: &StreetFace, [a, z]: [f64; 2], [low, high]: [f64; 2], [wide, rise]: [f64; 2], out: &dyn Fn(f64) -> f64) {
    let rows: Vec<_> = js::upto(low + rise, high - 0.1, rise).into_iter().map(|y| (y - 0.025, y + 0.025, JOINT, 0.012)).collect();
    bent(f, Mat::BASE, [a, z], 8., out, &rows);
    for x in js::upto(a + wide, z - 0.1, wide) {
        let v = out(x) + 0.012;
        f.quad(Mat::BASE, [[x - 0.02, v, low], [x + 0.02, v, low], [x + 0.02, v, high], [x - 0.02, v, high]], JOINT, 1.);
    }
}
/// Bays of bronze mesh between stone piers over the shop windows.
fn bays(f: &StreetFace, [a, z]: [f64; 2], high: f64, every: f64, out: &dyn Fn(f64) -> f64) {
    let shops = 4.6;
    bent(f, Mat::STEEL, [a, z], 4., out, &[(-0.6, shops, 0x3b4448, 0.25), (shops + 0.7, high - 1.6, BRONZE, 0.3)]);
    bent(f, PANEL, [a, z], 4., out, &[(shops, shops + 0.7, STONE, 0.9), (high - 1.6, high, STONE, 1.3)]);
    let n = js::round((z - a) / every);
    for i in js::range_to(0., n) {
        let x = a + (z - a) * i / n;
        let v = out(x);
        f.slab(PANEL, [x - 0.65, x + 0.65], [v, v + 1.3], [-0.6, high - 0.2], STONE);
        if i < n {
            let m = x + (z - a) / n / 2.;
            f.slab(Mat::DIM, [m - 1.9, m + 1.9], [out(m) + 0.28, out(m) + 0.3], [0.5, 3.6], 0xf1e6cd);
            for k in [-2., 0., 2.] {
                f.slab(Mat::STEEL, [m + k - 0.05, m + k + 0.05], [out(m) + 0.3, out(m) + 0.42], [0., shops], 0x23282a);
            }
        }
    }
}

fn left_block(f: &StreetFace) {
    let (a, z, top) = (-118., -46., 46.);
    let out = |x: f64| 8. + (-48. - x) * 10. / 65.;
    bent(f, PANEL, [a, z], 8., &out, &[(15.5, top, WHITE_PANEL, 0.)]);
    joints(f, [a, z], [15.5, top], [2.4, 1.2], &out);
    bays(f, [a + 1., z - 1.], 16., 7.8, &out);
    // Returns at both ends and the roof.
    for (x, back) in [(a, -14.), (z, -1.)] {
        f.quad(PANEL, [[x, back, -0.6], [x, out(x), -0.6], [x, out(x), top], [x, back, top]], 0xd6d9da, 2.4);
        for y in js::upto(1.2, top, 1.2) {
            f.quad(Mat::BASE, [[x, back, y], [x, out(x) + 0.02, y], [x, out(x) + 0.02, y + 0.05], [x, back, y + 0.05]], JOINT, 1.);
        }
    }
    f.quad(Mat::CEMENT, [[a, -14., top], [z, -14., top], [z, out(z), top], [a, out(a), top]], 0x9a9c9a, 3.);
    // Dark slits run in from the corner by the steps.
    for (y, from) in [(21., -92.), (27., -100.), (33., -84.), (39., -96.)] {
        bent(f, Mat::STEEL, [from, z - 0.4], 6., &out, &[(y, y + 0.34, 0x3a4145, 0.03), (y + 0.34, y + 0.46, RIM, 0.12)]);
    }
    // Set back top storey with a frame of beams before it.
    let back = |x: f64| out(x) - 3.4;
    bent(f, Mat::STEEL, [a + 1., z - 2.], 6., &back, &[(top, top + 4.6, 0x4b5b66, 0.)]);
    f.quad(Mat::CEMENT, [[a + 1., -14., top + 4.6], [z - 2., -14., top + 4.6], [z - 2., back(z), top + 4.6], [a + 1., back(a), top + 4.6]], 0x9a9c9a, 3.);
    for x in js::through(a + 1., z - 2., 6.9) {
        f.slab(Mat::PAINT, [x - 0.2, x + 0.2], [out(x) - 0.5, out(x) - 0.1], [top, top + 4.4], RIM);
        f.slab(Mat::PAINT, [x - 0.15, x + 0.15], [out(x) - 3.4, out(x) - 0.3], [top + 4.1, top + 4.4], RIM);
    }
    f.rod([a + 1., out(a + 1.) - 0.3, top + 4.25], [z - 2., out(z - 2.) - 0.3, top + 4.25], 0.2, RIM);
    // Dark cube with the word on the roof.
    f.slab(PANEL, [a + 3., a + 20.], [-8., 6.], [top + 4.6, top + 14.], 0x3c4750);
    let word = cut_letters(f.b, "yongsan-roof-word", [512., 256.], &[("MALL", 0.5, 0.5, 0.12, 0xe8ecec)]);
    f.letters(word, a + 11.5, 6.12, top + 9.4, 14., 7., 0.1);
    let sheet = poster(f.b, "yongsan-sheet", [512., 768.], "#d8562f", "#fff6e6", &[("여름", 0.32, 0.2), ("나들이", 0.55, 0.17), ("SUMMER", 0.8, 0.08)]);
    let x = a + 13.;
    f.slab(Mat::STEEL, [x - 4.6, x + 4.6], [out(x) - 0.8, out(x) + 0.9], [20.4, 34.], 0x6b7376);
    f.sign(sheet, x, out(x) + 0.92, 27.2, 8.9, 13.3);
}

fn right_block(f: &StreetFace) {
    let (a, z, top) = (24., 88., 39.);
    let out = |x: f64| 23. - (x - 15.) * 5. / 72.;
    bent(f, PANEL, [a, z], 8., &out, &[(15., top, 0xc9cccb, 0.)]);
    joints(f, [a, z], [15., top], [2.4, 0.8], &out);
    bays(f, [a + 14., z - 2.], 15.5, 6., &out);
    bent(f, PANEL, [a, a + 14.], 7., &out, &[(-0.6, 15.5, 0xc9cccb, 0.)]);
    bent(f, PANEL, [a, z], 8., &out, &[(top, top + 0.7, RIM, 0.35)]);
    f.quad(PANEL, [[a, -6., -0.6], [a, out(a), -0.6], [a, out(a), top], [a, -6., top]], 0xbfc2c1, 2.4);
    f.quad(PANEL, [[98., -12., -0.6], [98., 13., -0.6], [98., 13., top], [98., -12., top]], 0xbfc2c1, 2.4);
    f.quad(PANEL, [[78., -12., -0.6], [98., -12., -0.6], [98., -12., top], [78., -12., top]], 0xbfc2c1, 2.4);
    f.quad(Mat::CEMENT, [[a, -12., top], [98., -12., top], [98., 13., top], [a, out(a), top]], 0x9a9c9a, 3.);
    // Frame of the big picture and the name of the station.
    let m = 47.;
    let v = out(m);
    f.slab(Mat::STEEL, [m - 8.6, m + 8.6], [v - 0.8, v + 0.75], [20.6, 32.4], 0x8d9496);
    let sheet = poster(f.b, "yongsan-picture", [768., 512.], "#2f4a4f", "#f3efe2", &[("오늘의 영화", 0.42, 0.2), ("3F", 0.72, 0.18)]);
    f.sign(sheet, m, v + 0.78, 26.5, 16.2, 10.8);
    let name = station_name(f);
    f.letters(name, 76., out(76.) + 0.9, 34.4, 11., 4.4, 0.25);
    // White galleries between the rotunda and the block.
    f.slab(PANEL, [14., a], [-2., 15.], [-0.6, 41.], 0xd4d8d8);
    for i in js::range(0., 9.) {
        let y = 5. + i * 4.;
        f.slab(PANEL, [16., a + 0.4], [15., 21.5], [y, y + 1.15], 0xe4e7e7);
        f.slab(Mat::STEEL, [17., a], [15., 15.2], [y + 1.15, y + 4.], 0x59646a);
    }
    f.slab(PANEL, [22.6, 23.8], [19.8, 21.2], [-0.6, 41.], 0xe4e7e7);
    // Corner drum of glass with the yellow sign.
    let (x, u, r) = (95., 12., 9.);
    round_glass(f, [x, u], [0., 38.], 4.2, &|_| r);
    f.pole(PANEL, x, u, [38., 40.2], r + 0.9, RIM);
    f.pole(Mat::PAINT, x, u, [40.2, 49.2], r + 0.2, 0xe9b321);
    f.pole(PANEL, x, u, [49.2, 49.6], r + 0.4, 0xd9a51c);
    let mart = cut_letters(f.b, "yongsan-mart", [512., 224.], &[("mart", 0.46, 0.92, 0., 0x3a3a35)]);
    f.letters(mart, x - 1., u + r + 0.55, 44.8, 11., 4.8, 0.2);
}

fn station_name(f: &StreetFace) -> Mat {
    let lines = [("용산역", 0.34, 0.6, 0.12, 0xf4f6f6), ("Yongsan Station 龍山驛", 0.83, 0.2, 0., 0xf4f6f6)];
    cut_letters(f.b, "yongsan-letters", [1024., 416.], &lines)
}

/// Storeys of glass around a point, with double rims at the floors.
fn round_glass(f: &StreetFace, [x, u]: [f64; 2], [low, high]: [f64; 2], storey: f64, wide: &dyn Fn(f64) -> f64) {
    let n = 60.;
    let at = |i: f64, r: f64, y: f64| {
        let t = i * 2. * PI / n;
        [x + r * js::sin(t), u + r * js::cos(t), y]
    };
    let count = js::round((high - low) / storey);
    let tall = (high - low) / count;
    for k in js::range(0., count) {
        let y = low + k * tall;
        // Lower edge, upper edge, radius beyond the glass, colour.
        let rows = [(0.55, tall, 0., BLUE), (0., 0.55, 0.05, 0x2d5a70), (0., 0.12, 0.42, RIM), (0.55, 0.68, 0.42, RIM), (tall * 0.62, tall * 0.62 + 0.06, 0.1, 0xb7c3c6)];
        for (from, to, o, color) in rows {
            let (r, q) = (wide(y + from) + o, wide(y + to) + o);
            let key = if color == RIM { Mat::PAINT } else { Mat::STEEL };
            for i in js::range(0., n) {
                // Some blinds are down.
                let shade = if color == BLUE && (i * 7. + k * 13.) % 11. < 2. { 0x6fa3b5 } else { color };
                f.quad(key, [at(i, r, y + from), at(i + 1., r, y + from), at(i + 1., q, y + to), at(i, q, y + to)], shade, 1.5);
                if color == RIM {
                    for h in [y + from, y + to] {
                        f.quad(key, [at(i, r - 0.42, h), at(i + 1., r - 0.42, h), at(i + 1., r, h), at(i, r, h)], RIM, 1.5);
                    }
                }
            }
        }
        for i in js::range(0., n) {
            f.rod(at(i, wide(y + 0.68) + 0.04, y + 0.68), at(i, wide(y + tall) + 0.04, y + tall), 0.045, 0xc3cdd0);
        }
    }
}

fn rotunda(f: &StreetFace) {
    let u = 6.;
    let (belly, first, top) = (17., 20.4, 49.);
    let wide = |y: f64| 21.4 + 1.4 * (y - first) / (top - first);
    round_glass(f, [0., u], [first, top], 3.575, &wide);
    // White belly with lamps, and the crown with its floodlights.
    f.pole(PANEL, 0., u, [belly + 1.4, first], 21.9, RIM);
    f.pole(PANEL, 0., u, [belly, belly + 1.4], 20.6, 0xd3d7d8);
    f.pole(PANEL, 0., u, [top, top + 1.1], 23.3, RIM);
    f.pole(Mat::CEMENT, 0., u, [top + 1.1, top + 1.2], 22.6, 0x9a9c9a);
    for i in js::range(0., 48.) {
        let t = i * 2. * PI / 48.;
        for r in [13.5, 18.5] {
            f.pole(Mat::LAMP, r * js::sin(t), u + r * js::cos(t), [belly - 0.04, belly + 0.01], 0.14, 0xfff1d4);
        }
        if i % 4. == 0. {
            let r = 23.;
            let foot = [r * js::sin(t), u + r * js::cos(t), top + 1.1];
            let tip = [(r + 1.6) * js::sin(t), u + (r + 1.6) * js::cos(t), top + 2.7];
            f.rod(foot, tip, 0.05, 0xb9bfc1);
            f.box_(Mat::STEEL, tip[0], tip[1], tip[2], 0.5, 0.3, 0.4, 0x6d7477);
        }
    }
    for i in js::range(0., 12.) {
        let t = (i + 0.5) * 2. * PI / 12.;
        drum_post(f, 17. * js::sin(t), u + 17. * js::cos(t), [-0.6, belly], 0.95, 0xd9dbd9);
    }
    // Round core with the glazed way into the mall.
    f.pole(PANEL, 0., u, [-0.6, belly], 11.5, 0xcac6bd);
    for y in [0., 3.8, 7.6, 11.4] {
        f.pole(Mat::STEEL, 0., u, [y + 0.2, y + if y == 0. { 3.4 } else { 0.35 }], 11.58, 0x3c5560);
    }
    f.pole(Mat::DIM, 0., u, [3.45, 3.6], 11.62, 0xf3e3bf);
    let name = station_name(f);
    f.letters(name, 3., u + 24.1, 44.4, 15., 6.1, 0.3);
    // Fan of glass on struts over the steps, on the side of the left block.
    let point = |t: f64, r: f64, y: f64| [r * js::sin(t), u + r * js::cos(t), y];
    let n = 12.;
    let angle = |i: f64| -PI * 0.12 - PI * 0.42 * i / n;
    for i in js::range_to(0., n) {
        let t = angle(i);
        f.rod(point(t, 21.8, 18.8), point(t, 28.5, 19.9), 0.09, RIM);
        if i % 2. == 0. {
            f.rod(point(t, 22., 25.), point(t, 27., 19.7), 0.12, RIM);
        }
        if i < n {
            let q = angle(i + 1.);
            f.quad(Mat::GLASS, [point(t, 22., 18.95), point(t, 28.4, 20.), point(q, 28.4, 20.), point(q, 22., 18.95)], 0xa9bcc0, 1.);
            for r in [25., 28.5] {
                let y = 18.8 + (r - 21.8) * 0.164;
                f.rod(point(t, r, y), point(q, r, y), 0.08, RIM);
            }
        }
    }
}

/// Steps up to the hall between the left block and the rotunda.
fn steps(f: &StreetFace, floor: f64) {
    let [a, z] = [-38., -13.];
    let (top, foot) = (7., 31.);
    let n = js::round(floor / 0.165);
    // Two landings.
    let run = |i: f64| {
        let t = i / n;
        let pause = if t > 0.66 { 4. } else if t > 0.33 { 2. } else { 0. };
        foot - pause - (foot - top - 4.) * t
    };
    for i in js::range(0., n) {
        let (y, v) = (floor * (i + 1.) / n, run(i));
        let next = if i + 1. < n { run(i + 1.) } else { top };
        f.slab(Mat::GRANITE, [a, z], [next - 0.05, v], [y - 0.4, y], if i % 2. == 0. { 0xa3a19b } else { 0x9b9993 });
        f.slab(Mat::STEEL, [a, z], [v - 0.06, v - 0.02], [y, y + 0.006], 0x6f6d69);
    }
    f.slab(Mat::GRANITE, [-46., 12.], [-0.5, top], [floor - 0.6, floor], 0xb1aea6);
    for x in [a - 0.3, z + 0.3] {
        f.quad(Mat::GRANITE, [[x, foot, -0.6], [x, top, -0.6], [x, top, floor + 0.5], [x, foot, 0.5]], 0xb1aea6, 2.);
    }
    for x in [a + 0.2, (2. * a + z) / 3., (a + 2. * z) / 3., z - 0.2] {
        for h in [0.55, 0.95] {
            f.rod([x, foot, h], [x, top, floor + h], 0.03, 0xc3c9ca);
        }
        for i in js::through(0., n, 8.) {
            let (v, y) = (foot - (foot - top) * i / n, floor * i / n);
            f.pole(Mat::STEEL, x, v, [y, y + 0.95], 0.03, 0xc3c9ca);
        }
    }
    // Pair of escalators under a glass roof on the left.
    for x in [-44.2, -41.6] {
        f.rod([x, foot + 1., -0.1], [x, top, floor - 0.1], 0.45, 0x8b8f90);
        for s in [-0.62, 0.62] {
            f.quad(Mat::GLASS, [[x + s, foot + 1., 0.2], [x + s, top, floor + 0.2], [x + s, top, floor + 1.], [x + s, foot + 1., 1.]], 0xa9bcc0, 1.);
            f.rod([x + s, foot + 1., 1.02], [x + s, top, floor + 1.02], 0.045, 0x1c2023);
        }
        for i in js::range(0., 40.) {
            let t = (i + 0.5) / 40.;
            f.box_(Mat::RUBBER, x, foot + 1. + (top - foot - 1.) * t, floor * t, 1.05, 0.2, 0.5, 0x363739);
        }
    }
    let roof = |v: f64| 3.6 + (floor + 0.2) * (foot + 3. - v) / (foot + 3. - top);
    f.quad(Mat::GLASS, [[-45.6, foot + 3., roof(foot + 3.)], [-40.2, foot + 3., roof(foot + 3.)], [-40.2, top, roof(top)], [-45.6, top, roof(top)]], 0xa9bcc0, 1.);
    for v in js::through(top + 1., foot + 2.4, 6.) {
        for x in [-45.4, -40.4] {
            f.pole(Mat::STEEL, x, v, [roof(v) - 3.6, roof(v)], 0.16, 0xd3d7d6);
        }
        f.rod([-45.6, v, roof(v) - 0.1], [-40.2, v, roof(v) - 0.1], 0.1, 0xd3d7d6);
    }
    // Way into the hall, and the blue wing over it.
    f.slab(Mat::STEEL, [-45.8, 12.], [-0.6, 0.2], [floor, floor + 4.4], 0x24292c);
    f.slab(Mat::DIM, [-45., 11.], [0.2, 0.24], [floor + 3.5, floor + 3.7], 0xf5ead0);
    for x in js::through(-45.8, 12., 2.89) {
        f.slab(Mat::STEEL, [x - 0.07, x + 0.07], [0.2, 0.4], [floor, floor + 4.4], 0xaeb6b8);
    }
    f.slab(Mat::STEEL, [-45.8, 12.], [0.2, 0.42], [floor + 2.6, floor + 2.75], 0xaeb6b8);
    f.slab(PANEL, [-46., -12.], [-0.6, 2.], [floor + 4.4, 18.4], 0xced2d2);
    f.glazing([-46., -12.], 2.2, [18.4, 41.], [3.4, 3.2], BLUE, 0xc3cdd0);
    f.slab(PANEL, [-46., -12.], [-0.6, 2.7], [41., 42.2], RIM);
    let lines = [("용산역", 0.36, 0.56, 0.2, 0x33454f), ("Yongsan Station 龍山驛", 0.82, 0.18, 0., 0x33454f)];
    let name = cut_letters(f.b, "yongsan-board-letters", [1024., 416.], &lines);
    f.slab(PANEL, [-44., -31.], [2., 2.9], [13.2, 18.6], 0xe6e8e8);
    f.letters(name, -37.5, 3.1, 15.9, 11.6, 4.7, 0.12);
}

/// Mirrored underside, curled edge and white columns, from the steps to the street.
fn canopy(f: &StreetFace) {
    let (a, z) = (-37., -17.);
    let (from, to) = (12., 53.);
    let low = |v: f64| 16.4 + (v - from) * 0.045;
    let n = 10.;
    for i in js::range(0., n) {
        let (v, w) = (from + (to - from) * i / n, from + (to - from) * (i + 1.) / n);
        f.quad(Mat::STEEL, [[a, v, low(v)], [z, v, low(v)], [z, w, low(w)], [a, w, low(w)]], 0x6b5f50, 1.5);
        f.quad(PANEL, [[a, v, low(v) + 2.], [z, v, low(v) + 2.], [z, w, low(w) + 2.], [a, w, low(w) + 2.]], 0xc9ccca, 3.);
        for (x, s) in [(a, -1.), (z, 1.)] {
            let round = [[0., 0.], [0.6, 0.25], [0.95, 0.9], [0.6, 1.65], [0., 2.]];
            for p in round.windows(2) {
                let (g, h) = (p[0], p[1]);
                f.quad(PANEL, [[x + s * g[0], v, low(v) + g[1]], [x + s * g[0], w, low(w) + g[1]], [x + s * h[0], w, low(w) + h[1]], [x + s * h[0], v, low(v) + h[1]]], 0xd9dcda, 2.);
            }
            f.rod([x, v, low(v) + 3.], [x, w, low(w) + 3.], 0.03, 0xb9c0c2);
            f.pole(Mat::STEEL, x, v, [low(v) + 2., low(v) + 3.], 0.03, 0xb9c0c2);
        }
        for x in [-33., -29., -25., -21.] {
            f.box_(Mat::LAMP, x, (v + w) / 2., low((v + w) / 2.) - 0.03, 0.3, 0.05, 0.3, 0xffe7b8);
        }
    }
    // The end leans out to an edge.
    let y = low(to);
    f.quad(Mat::STEEL, [[a, to, y], [z, to, y], [z, to + 3.4, y + 2.2], [a, to + 3.4, y + 2.2]], 0x8d867a, 1.5);
    f.quad(PANEL, [[a, to, y + 2.], [z, to, y + 2.], [z, to + 3.4, y + 2.2], [a, to + 3.4, y + 2.2]], 0xd9dcda, 2.);
    for v in [33.5, 41., 48.5] {
        for x in [a + 3., z - 3.] {
            if f.free(x, v, 1.2) {
                f.pole(PANEL, x, v, [f.ground(x, v) - 0.5, low(v)], 0.62, 0xe3e4e1);
            }
        }
    }
    // Drum of concrete with rings of plants, cut at a slant.
    let (x, v, r) = (a - 1., 50., 3.4);
    if f.free(x, v, r + 0.4) {
        f.pole(PANEL, x, v, [f.ground(x, v) - 0.6, 24.], r, 0xc5bfb3);
        for y in [5.2, 10.4, 15.6] {
            f.pole(Mat::STEEL, x, v, [y, y + 0.5], r + 0.03, 0xdcb873);
            planting(f.b, y, 80, 0.8, 0., |p, q| {
                let t = p * 2. * PI;
                f.at(x + (r + 0.1 + 0.4 * q) * js::cos(t), v + (r + 0.1 + 0.4 * q) * js::sin(t), y + 0.45)
            });
        }
        let m = 24.;
        let rim = |i: f64| {
            let t = i * 2. * PI / m;
            [x + r * js::cos(t), v + r * js::sin(t), 25.4 + 1.4 * js::cos(t)]
        };
        for i in js::range(0., m) {
            let (p, q) = (rim(i), rim(i + 1.));
            f.quad(PANEL, [[p[0], p[1], 23.9], [q[0], q[1], 23.9], q, p], 0xc5bfb3, 2.);
            f.quad(PANEL, [[x, v, 25.4], p, q, [x, v, 25.4]], 0xa9a499, 2.);
        }
    }
}

/// Steel ring that stands before the left block.
fn ring(f: &StreetFace, a: f64, v: f64) {
    if !f.free(a, v, 5.) {
        return;
    }
    let (inner, outer, half) = (3.5, 5.2, 1.2);
    let y = f.ground(a, v) + outer - 0.15;
    let n = 48.;
    let at = |i: f64, r: f64, s: f64| {
        let t = i * 2. * PI / n;
        [a + s * half, v + r * js::sin(t), y - r * js::cos(t)]
    };
    for i in js::range(0., n) {
        let j = i + 1.;
        for s in [-1., 1.] {
            f.quad(Mat::STEEL, [at(i, inner, s), at(j, inner, s), at(j, outer, s), at(i, outer, s)], 0xa9a7a1, 2.);
        }
        for r in [inner, outer] {
            f.quad(Mat::STEEL, [at(i, r, -1.), at(j, r, -1.), at(j, r, 1.), at(i, r, 1.)], 0x9b9993, 2.);
        }
    }
}

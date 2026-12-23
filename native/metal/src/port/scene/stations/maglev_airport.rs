//! src/scene/stations/maglev-airport.ts
//!
//! Terminal 1 behind the transportation centre, the two car park towers and
//! the road under the guideway, as seen by trains that come from stop 102.
//! Plans are OpenStreetMap outlines (relation 3917466, ways 1378328403 and
//! 1378328404). Heights, bays and planting are read from the cab film
//! Z7a0anGkY_A, 600 to 633 s.
use super::arex_parts::{Shed, along};
use super::town_parts::{Pen, Spot, length, sides, turn};
use crate::geom::Vector3;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::materials::LightMode;
use crate::scene::pine::pine;
use crate::scene::rail_ground::rail_street;
use crate::scene::seoul_facades::tree;

const GROUND: f64 = -7.3;
/// u metres beyond the stop, towards the terminal, and v to the right of it.
fn map(u: f64, v: f64) -> Spot {
    [-46438. - 0.562 * u + 0.827 * v, 13166. - 0.827 * u - 0.562 * v]
}
fn plan(line: &[Spot]) -> Vec<Spot> {
    line.iter().map(|[u, v]| map(*u, *v)).collect()
}
/// Departures front of the raised central hall, and the back of its roof.
const FRONT: [Spot; 15] = [
    [88., -279.],
    [122., -247.],
    [147., -209.],
    [168., -166.],
    [182., -125.],
    [193., -81.],
    [199., -36.],
    [200., 0.],
    [199., 30.],
    [196., 55.],
    [188., 97.],
    [173., 145.],
    [154., 184.],
    [129., 226.],
    [96., 266.],
];
const REAR: [Spot; 14] = [
    [260., 300.],
    [285., 271.],
    [308., 226.],
    [320., 194.],
    [338., 143.],
    [353., 72.],
    [358., 21.],
    [358., -20.],
    [355., -71.],
    [341., -149.],
    [328., -190.],
    [316., -226.],
    [288., -280.],
    [270., -312.],
];
/// Lower wings and piers.
const WINGS: [&[Spot]; 4] = [
    &[
        [88., -279.],
        [130., -321.],
        [161., -350.],
        [130., -382.],
        [89., -413.],
        [66., -443.],
        [75., -469.],
        [96., -478.],
        [123., -467.],
        [172., -426.],
        [227., -371.],
        [264., -321.],
        [288., -280.],
        [200., -120.],
    ],
    &[
        [96., 266.],
        [139., 306.],
        [170., 332.],
        [148., 357.],
        [106., 395.],
        [70., 424.],
        [78., 452.],
        [100., 460.],
        [128., 450.],
        [186., 400.],
        [230., 350.],
        [266., 302.],
        [285., 271.],
        [200., 120.],
    ],
    &[[316., -226.], [517., -300.], [602., -340.], [637., -333.], [649., -300.], [626., -272.], [540., -242.], [333., -176.]],
    &[[337., 143.], [545., 211.], [642., 235.], [663., 265.], [648., 297.], [616., 301.], [527., 269.], [321., 192.]],
];
const TOWERS: [[Spot; 4]; 2] =
    [[[-216., 219.], [-149., 219.], [-152., 68.], [-219., 68.]], [[-221., -55.], [-156., -56.], [-157., -206.], [-223., -206.]]];
pub fn airport_front(s: &Shed) {
    let b = s.b;
    let d = &Pen { b, y: b.course.frame(s.st.d).y + GROUND, mode: LightMode::Day };
    for wing in WINGS {
        let line = turn(plan(wing));
        d.prism(&line, -1., 19., 0x56646b, 0x9aa4a9);
        for (_, a, z) in sides(&line) {
            if length(a, z) < 2. {
                continue;
            }
            for y in [7.6, 13.2] {
                d.wall(a, z, y, y + 0.5, 0xdfe3e4, 0.25);
            }
            d.wall(a, z, 17.6, 20.4, 0xdde1e2, 1.1);
        }
        d.lid(&line, 0xa7b1b6, false, |_| 20.4);
    }
    // Central hall: dark glass below a deep pale eave, and a silver roof that
    // climbs towards its ridge halfway back.
    let moved = |line: &[Spot], out: f64, wide: f64| -> Vec<Spot> { line.iter().map(|[u, v]| map(u + out, v * wide)).collect() };
    let face = plan(&FRONT);
    let eave = moved(&FRONT, -13., 1.02);
    let high = moved(&FRONT, 72., 0.98);
    let back = plan(&REAR);
    let strip = |line: &[Spot], low: f64, top: &[Spot], up: f64, color: u32, key: Mat| {
        for (l, t) in line.windows(2).zip(top.windows(2)) {
            b.quad(key, d.at(l[0], low), d.at(l[1], low), d.at(t[1], up), d.at(t[0], up), color, 6.);
        }
    };
    strip(&face, -1., &face, 29., 0x4b5a62, Mat::PAINT);
    for y in [7.6, 14.4, 20.6, 25.4] {
        for side in face.windows(2) {
            d.wall(side[1], side[0], y, y + (if y == 14.4 { 0.9 } else { 0.35 }), 0xdfe3e4, 0.3);
        }
    }
    strip(&eave, 28.6, &face, 28.2, 0xc3c9cc, Mat::PAINT);
    strip(&eave, 28.6, &eave, 30.6, 0xeceeee, Mat::PAINT);
    strip(&eave, 30.6, &high, 37., 0xaebbc2, Mat::PAINT);
    // Sides and the slope at the rear, seen from the return track.
    let last = FRONT.len() - 1;
    let ends = [(eave[0], high[0], back[REAR.len() - 1]), (eave[last], high[last], back[0])];
    for (p, q, r) in ends {
        b.quad(Mat::PAINT, d.at(p, 20.), d.at(q, 20.), d.at(q, 37.), d.at(p, 30.6), 0x8d999f, 6.);
        b.quad(Mat::PAINT, d.at(q, 20.), d.at(r, 20.), d.at(r, 28.), d.at(q, 37.), 0x8d999f, 6.);
    }
    let on = |i: usize| -> Spot {
        let e = (1. - i as f64 / last as f64) * (REAR.len() - 1) as f64;
        let j = js::min((REAR.len() - 2) as f64, js::floor(e));
        let k = e - j;
        let j = j as usize;
        [0, 1].map(|m| back[j][m] * (1. - k) + back[j + 1][m] * k)
    };
    for i in 0..last {
        b.quad(Mat::PAINT, d.at(high[i], 37.), d.at(high[i + 1], 37.), d.at(on(i + 1), 28.), d.at(on(i), 28.), 0xa3b0b7, 6.);
    }
    // Mullions, and white masts that hold the eave.
    for (wall, roof) in face.windows(2).zip(eave.windows(2)) {
        let (a, z, p, q) = (wall[0], wall[1], roof[0], roof[1]);
        let m = js::max(1., js::round(length(a, z) / 12.));
        for j in js::range(0., m) {
            let k = j / m;
            let x = |u: Spot, v: Spot| [u[0] + (v[0] - u[0]) * k, u[1] + (v[1] - u[1]) * k];
            b.rod(Mat::PAINT, d.at(x(a, z), 14.), d.at(x(p, q), 28.6), 0.32, 0xe8ebeb, 0.);
        }
    }
    // The departures road runs along the front, one storey up.
    let near = moved(&FRONT, -32., 1.04);
    let far = moved(&FRONT, -15., 1.02);
    strip(&near, 8.2, &far, 8.2, 0x75797a, Mat::CEMENT);
    strip(&near, 6.9, &near, 9.2, 0xd5d8d7, Mat::BASE);
    strip(&near, 6.9, &far, 6.9, 0x8d9191, Mat::BASE);
    for side in near.windows(2) {
        let (p, q) = (side[0], side[1]);
        for k in [0.25, 0.75] {
            let [x, z] = [0, 1].map(|m| p[m] + (q[m] - p[m]) * k);
            b.block(Mat::BASE, x, d.y + 3.2, z, 1.1, 8., 1.1, 0xb9bcba, 0.);
        }
    }
    for (i, tower) in TOWERS.iter().enumerate() {
        car_park(d, plan(tower), i);
    }
    street(s);
}
/// Three open decks with pinkish grey parapets, cars on the roof deck and a
/// taller stair block at the corner towards stop 102.
fn car_park(d: &Pen, corners: Vec<Spot>, index: usize) {
    let line = turn(corners);
    let rng = random(733. + index as f64);
    d.prism(&line, -1., 0.4, 0x8f8e8c, 0x8d908f);
    d.prism(&line, 0.4, 9.4, 0x24282b, 0x8b8c8b);
    for (_, a, z) in sides(&line) {
        for f in js::range(0., 4.) {
            d.wall(a, z, 1.9 + f * 2.75 - (if f == 3. { 0.15 } else { 0. }), 3.35 + f * 2.75, 0xc6bfbe, 0.25);
        }
        let bays = js::round(length(a, z) / 8.4);
        for j in js::range_to(0., bays) {
            d.pane_out([a, z], [js::max(0., j / bays - 0.004), js::min(1., j / bays + 0.004)], [0.4, 9.4], 0xb1aba9, j, 0.3);
        }
    }
    let v = [1., -1.][index];
    let [cu, cv]: Spot = if index != 0 { [-212., -66.] } else { [-208., 79.] };
    let block = |p: f64, q: f64, l: f64, w: f64, h: f64, color: u32| {
        let corners = [[p - l / 2., q - w / 2.], [p + l / 2., q - w / 2.], [p + l / 2., q + w / 2.], [p - l / 2., q + w / 2.]];
        d.prism(&turn(plan(&corners)), -1., h, color, 0xb8b8b6);
    };
    block(cu - 1., cv - v * 2., 20., 20., 11., 0xb4aeae);
    block(cu + 4., cv + v * 4., 9., 9., 14.4, 0xdedcda);
    let cars = [0xe9eaea, 0x2b2d31, 0xc9ccd0, 0x6d7278, 0x3d434c, 0xf1f1ee];
    let sign = if index != 0 { -1. } else { 1. };
    for i in js::range(0., 46.) {
        let [x, z] = map(
            -212. + js::floor(rng.next() * 4.) * 17. + rng.next(),
            sign * (96. + rng.next() * 112.) - (if index != 0 { -2. } else { 0. }),
        );
        d.b.block(Mat::PAINT, x, d.y + 10.15, z, 1.75, 1.2, 4.3, cars[i as usize % 6], js::atan2(-0.562, -0.827) + PI / 2.);
    }
}
/// Service road, red cycle lane and trees to the right of the inbound line.
fn street(s: &Shed) {
    let b = s.b;
    let rng = random(1331.);
    let c = &b.course;
    // Ground height t metres before the stop and v metres to the right of it.
    let foot = |t: f64, v: f64| {
        let d = along(s, t);
        let f = c.frame(d);
        let own = 0.827 * (f.x + 46438.) - 0.562 * (f.z - 13166.);
        f.y + rail_street(c, d, (v - own) * c.dir, GROUND + 0.8)
    };
    let spot = |t: f64, v: f64, y: f64| {
        let [x, z] = map(-t, v);
        Vector3::new(x, y, z)
    };
    // The terrain mesh is coarse, so the ribbon keeps to its highest nearby point.
    let level = |t: f64| js::max_of([-6., 0., 6.].into_iter().flat_map(|e| [2., 8., 14.].map(|v| foot(t + e, v)))) + 0.05;
    let lanes = [(2.8, 8.8, 0., 0x4c4f52), (8.8, 9.1, 0.12, 0xc9c8c3), (9.1, 11., 0.06, 0xa9503f), (11., 13.8, 0.06, 0xb1aaa0)];
    for t in js::upto(112., 412., 10.) {
        for (p, q, lift, color) in lanes {
            let y = level(t) + lift;
            let z = level(t + 10.) + lift;
            b.quad(Mat::CEMENT, spot(t, p, y), spot(t, q, y), spot(t + 10., q, z), spot(t + 10., p, z), color, 2.);
        }
    }
    if !b.kit.has(mat("Seoul foliage")) {
        return;
    }
    let mut t = 150.;
    while t < 405. {
        let v = 17. + rng.next() * 4.;
        let p = spot(t, v, foot(t, v));
        tree(b, p.x, p.y, p.z, 4.6 + rng.next() * 2.6, &rng, 5. + rng.next() * 2., false);
        t += 9. + rng.next() * 7.;
    }
    // Tall umbrella pines in front of the terminal, on both sides of the shell.
    for k in [-1., 1.] {
        for i in js::range(0., 18.) {
            let t = 64. + rng.next() * 58.;
            let v = k * (78. + i * 6. + rng.next() * 5.) - 6.;
            let p = spot(t, v, foot(t, v));
            pine(b, p.x, p.y, p.z, 13. + rng.next() * 4.5, &rng);
        }
    }
}

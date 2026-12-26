//! Bicycle roofs on the squares of the Suin line, and the covered walk of silver steel over the square of Gyeonggi Gwangju, from the
//! doors to the bus lane, after photographs 19309 and 25276. The way it runs is
//! read off them against the map, its width and height are estimates. It lies in
//! map metres, whichever train one came with.
use crate::geom::v3;
use crate::js;
use crate::material::Mat;
use super::forecourts::{SMOKE, TEAL, cycles};
use crate::scene::geometry::Batch;

type Spot = [f64; 2];
/// Both ends of the middle line, between the rows of posts.
const WALKS: [[Spot; 2]; 1] = [[[24316.7, 18553.9], [24315.8, 18581.]]];
const WIDE: f64 = 2.6;
const HIGH: f64 = 3.3;
const STEEL: u32 = 0xb4b9bb;

/// Middle of the posts, direction towards the open side, length and panes.
/// Photographs 34420 (Yeonsu), 34418 (Songdo), 34425 (Soraepogu), 34423
/// (Incheonnonhyeon), 42902 (Sari) and 25257 and 34421 (Namdong Induspark) show them beside a hedge or a fence at
/// the edge of the square. Which stretch of the edge is an estimate.
const RACKS: [([f64; 2], [f64; 2], f64, u32); 7] = [
    ([-26427.6, 16489.8], [-0.63, 0.777], 15., SMOKE),
    ([-28618.7, 15156.6], [0.508, -0.861], 12., SMOKE),
    ([-21600.7, 18343.], [-0.6, 0.8], 12., SMOKE),
    ([-22600.3, 18386.2], [-0.248, -0.969], 12., SMOKE),
    ([-10641.3, 30504.3], [-0.217, 0.976], 12., TEAL),
    ([-24988.4, 17616.9], [-0.6, 0.8], 10., TEAL),
    ([-24954.7, 17562.], [0.6, -0.8], 10., TEAL),
];

/// Whether something `r` metres wide would stand in the way.
pub fn covered(x: f64, z: f64, r: f64) -> bool {
    let rack = |&([px, pz], [c, s], long, _): &([f64; 2], [f64; 2], f64, u32)| {
        let (dx, dz) = (x - px, z - pz);
        // The wheels stand up to 1.8 m out from the posts.
        js::abs(dx * c + dz * s - 0.8) < 1.1 + r && js::abs(dz * c - dx * s) < long / 2. + r
    };
    RACKS.iter().any(rack) || WALKS.iter().any(|&[[ax, az], [bx, bz]]| {
        let (dx, dz) = (bx - ax, bz - az);
        let t = js::max(0., js::min(1., ((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz)));
        js::hypot(&[x - ax - dx * t, z - az - dz * t]) < WIDE / 2. + 0.6 + r
    })
}

/// The bicycle roofs and walks whose middle `here` holds. `ground` is the height of the paving.
pub fn walks(b: &Batch, here: impl Fn(f64, f64) -> bool, ground: impl Fn(f64, f64) -> f64) {
    for ([x, z], out, long, pane) in RACKS {
        let y = ground(x, z);
        if here(x, z) && y.is_finite() {
            cycles(b, [x, y, z], [-out[1], out[0]], out, long, pane);
        }
    }
    for [[ax, az], [bx, bz]] in WALKS {
        let long = js::hypot(&[bx - ax, bz - az]);
        let (c, s) = ((bx - ax) / long, (bz - az) / long);
        let at = |u: f64, v: f64| (ax + c * u - s * v, az + s * u + c * v);
        let (mx, mz) = at(long / 2., 0.);
        if !here(mx, mz) || !ground(mx, mz).is_finite() {
            continue;
        }
        let ends = [ground(ax, az), ground(bx, bz)].map(|y| if y.is_finite() { y } else { ground(mx, mz) });
        let level = |u: f64| ends[0] + (ends[1] - ends[0]) * u / long + HIGH;
        let point = |u: f64, v: f64, h: f64| {
            let (x, z) = at(u, v);
            v3(x, level(u) + h, z)
        };
        // The roof droops towards both edges.
        let arch = |v: f64| 0.34 * (1. - js::pow(v / (WIDE / 2. + 0.6), 2.));
        let edge = WIDE / 2. + 0.6;
        const SLATS: f64 = 6.;
        let across = |i: f64| edge * (2. * i / SLATS - 1.);
        for i in js::range(0., SLATS) {
            let (v, w) = (across(i), across(i + 1.));
            let (e, f) = (-0.6, long + 0.6);
            for (lift, turn) in [(0.12, false), (0.09, true)] {
                let mut q = [point(e, v, arch(v) + lift), point(f, v, arch(v) + lift), point(f, w, arch(w) + lift), point(e, w, arch(w) + lift)];
                // Seen from above and from below.
                if !turn {
                    q.reverse();
                }
                b.quad(Mat::PAINT, q[0], q[1], q[2], q[3], if turn { 0x9ea4a6 } else { 0xc2c7c8 }, 1.);
            }
        }
        let ribs = js::round(long / 1.5);
        for k in js::range_to(0., ribs) {
            let u = long * k / ribs;
            for i in js::range(0., SLATS) {
                let (v, w) = (across(i), across(i + 1.));
                b.rod(Mat::PAINT, point(u, v, arch(v) + 0.02), point(u, w, arch(w) + 0.02), 0.045, STEEL, 0.1);
            }
        }
        for v in [-WIDE / 2., WIDE / 2., -edge, edge] {
            b.rod(Mat::PAINT, point(-0.6, v, arch(v)), point(long + 0.6, v, arch(v)), 0.06, STEEL, 0.1);
        }
        let bays = js::round(long / 5.);
        for k in js::range_to(0., bays) {
            let u = long * k / bays;
            for v in [-WIDE / 2., WIDE / 2.] {
                let (x, z) = at(u, v);
                let top = point(u, v, arch(v));
                let y = ground(x, z);
                let foot = v3(x, if y.is_finite() { y } else { level(u) - HIGH } - 0.1, z);
                b.rod(Mat::PAINT, foot, top, 0.1, STEEL, 0.);
                // Two blue bands at eye level.
                for h in [1.25, 1.55] {
                    b.rod(Mat::PAINT, v3(x, foot.y + h, z), v3(x, foot.y + h + 0.12, z), 0.106, 0x3f6fae, 0.);
                }
            }
        }
    }
}

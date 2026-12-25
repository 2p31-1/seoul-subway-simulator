//! Power poles along the alleys, the wires between them and the drops to the
//! houses. Heights and sizes are estimates after street views of old quarters.
use super::data::{Kind, Plot};
use super::homes::{Clear, DETAIL};
use super::room::{self, Outline};
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, random};
use crate::scene::land::Land;
use crate::scene::props::alley::{self, Alley};
use std::sync::{Arc, LazyLock};

static SHAFT: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.1, 0.17, 1., 8.]).bound()));
static CAN: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 10.]).bound()));
const HEIGHT: f64 = 9.4;
const CONCRETE: u32 = 0xa7a399;
const STEEL: u32 = 0x7b7e7b;
const WIRE: u32 = 0x2b2c2e;
/// Height, distance from the pole, width and sag of each wire: three of low
/// voltage, then the thick bundles of the telephone and cable companies.
const WIRES: [(f64, f64, f64, f64); 6] = [
    (8.9, 0., 0.03, 0.35),
    (8.5, 0.16, 0.03, 0.4),
    (8.1, 0.16, 0.03, 0.42),
    (6.5, 0.22, 0.075, 0.55),
    (6.1, -0.2, 0.06, 0.75),
    (5.8, 0.18, 0.045, 0.9),
];

pub fn draw(b: &Batch, plot: &Plot, land: &dyn Land, clear: Clear) {
    let stands = |x: f64, z: f64| clear(x, z, 1.5) && !land.on_track(x, z, 1.5, 1.5, 0.) && !b.on_street(x, z, 0.2);
    let cars: Vec<Outline> = room::cars(plot).into_iter().map(|c| Outline::car(c.0)).collect();
    for &[x, z, angle] in plot.poles.iter().filter(|p| stands(p[0], p[1])) {
        let y = land.ground(x, z);
        let rng = random(x * 173. + z * 911.);
        let (c, s) = (js::cos(angle), js::sin(angle));
        let turn = -angle;
        b.solid(&SHAFT, Mat::BASE, x, y + HEIGHT / 2. - 0.2, z, 1., HEIGHT + 0.4, 1., CONCRETE, 0.);
        // The lowest metres carry a black and yellow wrap against bills and cars.
        if rng.next() < 0.6 {
            b.solid(&CAN, Mat::BASE, x, y + 1.35, z, 0.36, 0.9, 0.36, 0x2c2d2f, 0.);
            b.solid(&CAN, Mat::BASE, x, y + 1.35, z, 0.37, 0.22, 0.37, 0xdca92a, 0.);
        }
        for h in [8.9, 8.5, 8.1] {
            b.block(Mat::BASE, x - s * 0.1, y + h, z + c * 0.1, 0.08, 0.1, 0.24, 0xc9c6bb, turn);
        }
        b.block(Mat::BASE, x, y + 6.3, z, 0.08, 0.08, 0.6, STEEL, turn);
        let role = rng.next();
        if role < 0.22 {
            // Two transformers on a frame.
            for side in [-0.42, 0.42] {
                b.solid(&CAN, Mat::BASE, x - s * side, y + 7.35, z + c * side, 0.52, 0.85, 0.52, 0xb4b8b5, 0.);
            }
            b.block(Mat::BASE, x, y + 6.86, z, 0.14, 0.12, 1.4, STEEL, turn);
        } else if role < 0.6 {
            // A splice case and a coil of spare cable.
            b.block(Mat::BASE, x + c * 0.5, y + 6., z + s * 0.5, 0.62, 0.2, 0.2, WIRE, turn);
            b.block(Mat::BASE, x - s * 0.24, y + 4.2, z + c * 0.24, 0.34, 0.5, 0.2, 0xc3c5c0, turn);
        }
        if role > 0.45 {
            // A lamp over the alley, which lies to the side of +Z turned back.
            let at = v3(x + s * 0.14, y + 5.2, z - c * 0.14);
            alley::model(b, at, turn + js::PI, (role * 997.) as u32, DETAIL, Alley::Lamp);
        }
        // Deliveries stop at the foot of the pole.
        let scooter = Outline { at: [x + c * 1.5, z + s * 1.5], angle, half: [1.05, 0.36] };
        if role < 0.12 && cars.iter().all(|o| !o.meets(&scooter)) {
            // On the lower of its two wheels.
            let low = js::min_of([0.85, 2.15].map(|u| land.ground(x + c * u, z + s * u)));
            alley::model(b, v3(x + c * 1.5, low + 0.1, z + s * 1.5), js::atan2(c, s), (role * 9970.) as u32, DETAIL, Alley::Delivery);
        }
        // Drops to the nearest houses.
        let mut near: Vec<_> = plot.homes.iter().filter(|h| !matches!(h.kind, Kind::Shed | Kind::Greenhouse)).map(|h| {
            let row = &h.row;
            let (a, r) = (js::hypot(&[row.x - x, row.z - z]), js::min(row.w, row.l) / 2.);
            (a - r, a, r, h)
        }).filter(|n| n.0 > 0.8 && n.0 < 13.).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, a, r, home) in near.into_iter().take(4) {
            let row = &home.row;
            let t = 1. - r / a;
            let end = v3(x + (row.x - x) * t, land.ground(row.x, row.z) + js::min(row.h - 0.5, 6.4), z + (row.z - z) * t);
            hang(b, v3(x, y + 6.4, z), end, 0.028, 0.25, 2);
        }
    }
    for &[x, z, u, v] in &plot.spans {
        if !stands(x, z) || !stands(u, v) || !clear((x + u) / 2., (z + v) / 2., 3.) {
            continue;
        }
        let length = js::hypot(&[u - x, v - z]);
        let (dx, dz) = ((u - x) / length, (v - z) / length);
        let ends = [land.ground(x, z), land.ground(u, v)];
        for (h, q, w, sag) in WIRES {
            let at = |x: f64, z: f64, y: f64| v3(x - dz * q, y + h, z + dx * q);
            hang(b, at(x, z, ends[0]), at(u, v, ends[1]), w, sag * length / 30., 4);
        }
    }
}
/// A sagging wire of a few straight pieces.
fn hang(b: &Batch, from: Vector3, to: Vector3, width: f64, sag: f64, pieces: usize) {
    let point = |i: usize| {
        let t = i as f64 / pieces as f64;
        let mut p = *from.clone().lerp(to, t);
        p.y -= 4. * t * (1. - t) * sag;
        p
    };
    for i in 0..pieces {
        b.rod(Mat::BASE, point(i), point(i + 1), width / 2., WIRE, width);
    }
}

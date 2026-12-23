//! src/scene/gwangun-verge.ts
use super::geometry::*;
use super::seoul_facades::tree;
use super::verge::{FOLIAGE, VergeLand, verge_land};
use super::way::gap_at;
use crate::js;
use crate::material::Mat;

// East side of the Gwangun University–Sangbong link, from the window view
// DRWXtPhUCZU 00:30–03:30. Metres run from Gwangun University and are read
// from the running time, so ends and offsets are estimates.
const SHRUBS: [[f64; 2]; 3] = [[86., 515.], [665., 708.], [1545., 1970.]];
const PINES: [[f64; 2]; 3] = [[390., 515.], [1545., 1970.], [2445., 2635.]];
/// Just short of the stream bridge, whose yellow rail follows it in the view.
const HUT: f64 = 985.;

/// Distance and offset of a spot `u` along the link, `offset` off the east track.
type Place<'a> = &'a dyn Fn(f64, f64) -> (f64, f64);

pub fn gwangun_verge(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    if c.line.code != "KfG" {
        return;
    }
    let Some(from) = c.stations.iter().find(|s| s.stop.name == "광운대").map(|s| s.d) else {
        return;
    };
    let near = js::min((a - from) * c.dir, (z - from) * c.dir);
    let far = near + z - a;
    if far < SHRUBS[0][0] || near > PINES[2][1] + 5. {
        return;
    }
    let land = verge_land(c);
    let land = land.as_deref();
    let place = |u: f64, offset: f64| {
        let d = from + c.dir * u;
        let s = c.dir * c.layout_sign(d);
        (d, if s > 0. { gap_at(c, d) } else { 0. } + s * offset)
    };
    let plant = |u: f64, offset: f64, height: f64, width: f64, rng: &Random, low: bool| {
        let (d, x) = place(u, offset);
        let p = b.coord(d, x, if low { -0.5 } else { -0.9 });
        let clear = |l: &VergeLand| (l.planting_clear)(p.x, p.z, width) && l.roof_at.as_ref().is_none_or(|at| at(p.x, p.z) == f64::NEG_INFINITY);
        if !low && !land.is_none_or(clear) {
            return;
        }
        let y = if low { p.y } else { ground(land, p.x, p.z).unwrap_or(p.y) };
        tree(b, p.x, y, p.z, height, rng, width, low);
    };
    let inside = |rows: &[[f64; 2]], u: f64| rows.iter().any(|&[lo, hi]| u >= lo && u <= hi);
    // Clipped box and low brush in front of the screens. Slots are fixed so
    // that a reloaded section keeps the same plants.
    let green = b.kit.has(FOLIAGE);
    if green {
        for i in js::upto(js::ceil(near / 1.7), f64::INFINITY, 1.).take_while(|i| i * 1.7 < far) {
            let u = i * 1.7;
            let rng = random(js::imul(i as i32, 1640531527) as f64);
            if inside(&SHRUBS, u) {
                // A nearly closed row at knee height, with a bush as tall as the wall
                // every so often (01:06). Past Seokgye it grows out (02:12).
                let wild = u > SHRUBS[2][0];
                let (least, spread, tall) = if wild { (1.5, 1.1, 0.34) } else { (1.15, 0.4, 0.13) };
                for k in [0., 0.85] {
                    if rng.next() < 0.93 {
                        plant(u + k, 2.62 + rng.next() * 0.12, least + rng.next() * spread, 1.25 + rng.next() * 0.4, &rng, true);
                    }
                }
                if rng.next() < tall {
                    plant(u, 2.95 + rng.next() * 0.15, 2.9 + rng.next() * 1.3, 2. + rng.next() * 0.8, &rng, true);
                }
            }
            if inside(&PINES, u) && i % 2. == 0. {
                plant(u, 5.6 + rng.next() * 1.5, 6.4 + rng.next() * 2.8, 3.6 + rng.next() * 1.4, &rng, false);
            }
        }
    }
    if near <= HUT && far > HUT {
        equipment(b, &place, land);
        if green {
            for (u, offset, h) in [(-9., 12.5, 8.4), (-12.5, 13.5, 7.6), (-16., 12.2, 8.9)] {
                plant(HUT + u, offset, h, h * 0.62, &random(HUT + u * 7.), false);
            }
        }
    }
}
fn ground(land: Option<&VergeLand>, x: f64, z: f64) -> Option<f64> {
    land?.ground.as_ref().map(|at| at(x, z))
}

/// Pale green switchgear house beside the line, with cabinets and a wire
/// fence before it (01:06 of the running time above).
fn equipment(b: &Batch, place: Place, land: Option<&VergeLand>) {
    let (d, x) = place(HUT, 6.9);
    let p = b.coord(d, x, 0.);
    let base = js::min(-0.55, js::max(-2.4, ground(land, p.x, p.z).unwrap_or(p.y - 0.6) - p.y));
    let dir = b.course.dir;
    let s = dir * b.course.layout_sign(d);
    let front = x - s * 1.45;
    b.box_(Mat::CEMENT, d, x, base - 0.4, 3.3, 1., 11.4, 0x9d9b93);
    b.box_(Mat::PAINT, d, x, base + 1.55, 2.9, 2.9, 10.8, 0xb4c3a3);
    b.box_(Mat::PAINT, d, x, base + 3.06, 3.2, 0.16, 11.1, 0xc9d0bd);
    for i in js::range_to(0., 9.) {
        b.box_(
            Mat::PAINT,
            d + (i / 9. - 0.5) * 10.6,
            front - s * 0.03,
            base + 1.55,
            0.05,
            2.86,
            0.07,
            0x98a688,
        );
    }
    for u in [-4.6, -0.7, 0.5, 4.4] {
        b.box_(Mat::BASE, d + dir * u, front - s * 0.03, base + 2., 0.05, 0.72, 0.4, 0x545d55);
        b.box_(Mat::STEEL, d + dir * u, front - s * 0.045, base + 1.12, 0.05, 0.14, 0.1, 0x3e4541);
    }
    for (u, h, w, color) in [
        (-4.5, 1.25, 0.95, 0x8c8f86),
        (-0.6, 1.75, 0.85, 0x59646a),
        (7.4, 2.1, 1.4, 0x57564c),
        (8.9, 1.5, 0.9, 0x9da09a),
    ] {
        let (d, x) = place(HUT + u, 4.5);
        b.box_(Mat::CEMENT, d, x, base + 0.02, 0.8, 0.24, w + 0.16, 0xa3a199);
        b.box_(Mat::STEEL, d, x, base + h / 2. + 0.12, 0.62, h, w, color);
        b.box_(Mat::STEEL, d, x, base + h + 0.15, 0.7, 0.07, w + 0.08, color);
    }
    let wire = 0x5fbf5a;
    for i in js::range_to(0., 5.) {
        let (d, x) = place(HUT - 1.8 + i * 1.5, 5.05);
        b.box_(Mat::PAINT, d, x, base + 0.95, 0.05, 1.95, 0.05, wire);
    }
    let (d, x) = place(HUT + 1.95, 5.05);
    for y in js::upto(0.2, 1.9, 0.24) {
        b.box_(Mat::PAINT, d, x, base + y, 0.02, 0.02, 7.5, wire);
    }
}

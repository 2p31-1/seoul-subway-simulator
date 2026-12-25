//! `src/scene/stations/forecourt.ts`.
//!
//! Paving and street furniture in front of the surface stations. Colours and
//! joints follow photographs of each forecourt. Its extent is estimated and
//! stops wherever the map has a carriageway or a service track.
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::platform_finish::OPEN_PAVING;
use crate::scene::rail_ground::rail_foot;
use crate::scene::verge::verge_land;

/// Level of the terrain, measured from the rail.
pub fn street(b: &Batch, d: f64, x: f64) -> f64 {
    rail_foot(&b.course, d, x, -6. - 0.8, 0., 0.) + 0.8
}

pub struct Pavement {
    color: u32,
    joint: u32,
    pitch: f64,
    width: f64,
}
/// Pale slabs with dark bands: Eocheon, Wolgot, Hogupo and Songdo.
pub const SLAB: Pavement = Pavement { color: 0xc6c3bb, joint: 0x85847f, pitch: 6., width: 0.6 };
/// Brick laid between grey bands: Namdong Induspark, Sari and Yeonsu.
pub const BRICK: Pavement = Pavement { color: 0xb98a72, joint: 0x8b8881, pitch: 4., width: 0.5 };
/// Plain ochre blocks without bands: Chodang and Eojeong.
pub const BLOCK: Pavement = Pavement { color: 0xb08d6d, joint: 0xa68464, pitch: 7., width: 0.4 };
pub const SETT: Pavement = Pavement { color: 0xbdb29d, joint: 0xa79d8a, pitch: 5., width: 0.5 };

/// Top of a pavement above the terrain.
pub const PAVED: f64 = 0.1;
/// Paves `d` from `a` to `z` and `x` from `u` to `v`, following the terrain.
pub fn pave(b: &Batch, a: f64, z: f64, u: f64, v: f64, kind: &Pavement) {
    let &Pavement { color, joint, pitch, width } = kind;
    let Some(land) = verge_land(&b.course).filter(|land| land.ground.is_some()) else { return };
    let s = js::sign(v - u);
    let cuts = |length: f64| {
        let mut list = vec![0.];
        for q in js::upto(0., length, pitch) {
            list.extend([q + pitch / 2., q + pitch - width, q + pitch].into_iter().filter(|t| *t < length - 0.2));
        }
        list.push(length);
        list
    };
    let (along, across) = (cuts(z - a), cuts(js::abs(v - u)));
    let point = |d: f64, q: f64| b.coord(d, u + s * q, street(b, d, u + s * q) + PAVED);
    for i in along.windows(2) {
        let (d, e) = (a + i[0], a + i[1]);
        for j in across.windows(2) {
            let (p, q) = (j[0], j[1]);
            let m = b.coord((d + e) / 2., u + s * (p + q) / 2., 0.);
            if land.rail_pier_clear.as_ref().is_some_and(|clear| !clear(m.x, m.z, 1.6)) {
                continue;
            }
            let band = e - d <= width + 0.01 || q - p <= width + 0.01;
            b.quad(OPEN_PAVING, point(d, p), point(e, p), point(e, q), point(d, q), if band { joint } else { color }, 1.2);
        }
    }
}

/// Face with raised letters. `h` is the height of the Korean letters.
pub fn letters(b: &Batch, key: Mat, d: f64, x: f64, y: f64, h: f64, s: f64) {
    b.face(key, d, x, y, h * 8.6, h * 1.72, s * HALF, WHITE, 0.);
}

/// Name pylon beside the approach, with a blue panel on each broad side.
pub fn pylon(b: &Batch, key: Option<Mat>, d: f64, x: f64, h: f64) {
    let y = street(b, d, x);
    let w = h * 0.2;
    b.box_(Mat::PAINT, d, x, y + h / 2. - 0.1, w, h + 0.2, 0.42, 0x4f555a);
    let Some(key) = key else { return };
    for o in [-1., 1.] {
        b.face(key, d + o * 0.225, x, y + h * 0.6, w * 0.9, h * 0.76, if o > 0. { PI } else { 0. }, WHITE, 0.);
    }
}

/// Board above an entrance: route badge, station name and way in.
pub fn gate_board(b: &Batch, key: Mat, d: f64, x: f64, y: f64, w: f64, s: f64) {
    let h = w / 8.;
    b.box_(Mat::PAINT, d, x, y, 0.14, h + 0.12, w + 0.12, 0x1d57a8);
    b.face(key, d, x + s * 0.078, y, w, h, s * HALF, WHITE, 0.);
}

/// Covered walk from the entrance towards the street, drifting by `drift` along
/// the railway on the way.
pub fn covered_walk(b: &Batch, from: f64, drift: f64, u: f64, v: f64, color: u32) {
    let width = 2.6;
    let n = js::max(1., js::round(js::abs(v - u) / 3.2));
    let pitch = (v - u) / n;
    for i in js::range_to(0., n) {
        let x = u + pitch * i;
        let (d, next) = (from + drift * i / n, from + drift * (i + 1.) / n);
        let y = street(b, d, x);
        for o in [-1., 1.] {
            b.box_(Mat::PAINT, d + o * width / 2., x, y + 1.35, 0.1, 2.7, 0.1, color);
        }
        if i == n {
            continue;
        }
        let top = (y + street(b, next, x + pitch)) / 2. + 2.76;
        b.box_(Mat::PAINT, (d + next) / 2., x + pitch / 2., top, js::abs(pitch) + 0.04, 0.1, width + 0.7 + js::abs(next - d), color);
    }
}

/// Black posts with two white bands across the way in.
pub fn bollards(b: &Batch, d: f64, x: f64, count: f64, pitch: f64) {
    for i in js::range(0., count) {
        let at = d + (i - (count - 1.) / 2.) * pitch;
        let y = street(b, at, x) + 0.1;
        b.pole(Mat::RUBBER, at, x, y + 0.45, 0.09, 0.9, 0x24282b);
        for h in [0.68, 0.8] {
            b.pole(Mat::PAINT, at, x, y + h, 0.093, 0.05, 0xe4e6e6);
        }
    }
}

/// Three flag poles on a low plinth.
pub fn flags(b: &Batch, d: f64, x: f64) {
    let y = street(b, d, x);
    let count = 3.;
    b.box_(Mat::BASE, d, x, y + 0.2, 1.1, 0.6, count * 1.7, 0xc2c0b9);
    for i in js::range(0., count) {
        b.pole(Mat::STEEL, d + (i - (count - 1.) / 2.) * 1.5, x, y + 4.9, 0.05, 9., 0xd4d7d8);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lines::Network;
    use crate::material::Surfaces;
    use crate::model::Model;
    use crate::oracle::{Value, check, course, line, model};
    use crate::scene::seoul_facades::load_seoul_trees;
    use crate::scene::station::Station;
    use crate::scene::verge::{VergeLand, set_verge_land};
    use std::sync::Arc;

    /// Suin stations on terrain, crossed by a slanting carriageway.
    #[test]
    fn same_as_web() {
        check("scene/forecourt", |_, input| {
            let kit = Surfaces::open();
            load_seoul_trees(&kit);
            let c = course(input);
            set_verge_land(
                &c,
                VergeLand {
                    roof_at: None,
                    street: None,
                    yard: None,
                    ground: Some(Box::new(|x, z| 4. + x * 0.0002 + 0.6 * js::sin(x * 0.021 + z * 0.013))),
                    planting_clear: Box::new(|_, _, _| false),
                    rail_pier_clear: Some(Box::new(|x, z, r| js::abs(js::sin(x * 0.03 + z * 0.05)) * 20. > r + 1.)),
                    water: None,
                    joins: None,
                },
            );
            let net: Network = input["net"].list().iter().map(|l| Arc::new(line(l))).collect();
            let station = Station::new(&c, &kit, &c.stations[input["index"].num() as usize], &net);
            let parts: [&Model; 4] = [&station.model, &station.slide_a.model, &station.slide_b.model, &station.steps.model];
            Value::List(station.shaft.iter().map(|m| -> &Model { m }).chain(parts).flat_map(|m| model(m, &kit).list().to_vec()).collect())
        });
    }
}

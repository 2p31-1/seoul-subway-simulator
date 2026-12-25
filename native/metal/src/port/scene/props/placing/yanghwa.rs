//! The car park of the riverside at Yanghwa, west of the south end of the
//! Dangsan bridge, between the trees along Olympic-daero and the park road.
//! Passengers look down on it over the low wall (#c4115, #c4116), and it shows
//! from the air (#1256). The land cover has bare ground here and trees to the
//! north. Rows, bays and the booth follow the film. Their sizes are estimates.
use super::sites::WITH_STREETS;
use super::*;
use crate::material::{Mat, WEB_LOOK};
use crate::model::Range;
use crate::scene::geometry::random;
use crate::scene::road_models::fleet_material;
use crate::scene::road_traffic::park_on;
use crate::scene::seoul_facades::{FOLIAGE, tree};
use crate::scene::stations::lot::{BLACKTOP, LINE, Lot, Point, ROAD, WORN};
use crate::scene::verge::verge_land;

mod houses;

/// Away from the railway, and from the expressway to the river.
const LONG: f64 = 92.;
const DEEP: f64 = 27.;
/// The park road beyond the last row.
const LANE: [[f64; 2]; 2] = [[-14., 106.], [28.2, 35.]];
/// Middle of each row of cars, with an aisle on both sides of the second.
const ROWS: [f64; 3] = [2.5, 14., 24.5];
const BAY: f64 = 2.5;
const FIRST: f64 = 6.;
/// How far off the whole of it, and its thin lines, are drawn.
const FAR: f64 = 420.;
const LINES: f64 = 180.;

/// On the map, `u` metres from the end by the railway and `v` from the trees.
fn at(u: f64, v: f64) -> Point {
    let (t, s) = (268. + 0.191 * u + 0.9815 * v, -62. - 0.9815 * u + 0.191 * v);
    [-6656. + 0.531 * t + 0.847 * s, 3456. - 0.847 * t + 0.531 * s]
}
fn local(x: f64, z: f64) -> [f64; 2] {
    // The rounded sines and cosines of `at` stretch the map a little, 0.16 m here.
    const MAP: f64 = 0.531 * 0.531 + 0.847 * 0.847;
    const LOT: f64 = 0.191 * 0.191 + 0.9815 * 0.9815;
    let (x, z) = ((x + 6656.) / MAP, (z - 3456.) / MAP);
    let (t, s) = (0.531 * x - 0.847 * z - 268., 0.847 * x + 0.531 * z + 62.);
    [(0.191 * t - 0.9815 * s) / LOT, (0.9815 * t + 0.191 * s) / LOT]
}
/// Ground of the car park and its road, where nothing may grow.
pub(crate) fn yanghwa_ground(x: f64, z: f64) -> bool {
    !WEB_LOOK && WITH_STREETS && covered(x, z)
}
fn covered(x: f64, z: f64) -> bool {
    let [u, v] = local(x, z);
    let [[from, to], [near, far]] = LANE;
    u > -1. && u < LONG + 1. && v > -1. && v <= near || u > from && u < to && v > near && v < far + 1. || houses::covers(u, v)
}

pub(crate) fn yanghwa_parking(b: &Batch) {
    if !WEB_LOOK && WITH_STREETS && b.course.line.code == "K2" {
        parking(b);
    }
}
fn parking(b: &Batch) {
    let Some(land) = verge_land(&b.course) else { return };
    let (Some(ground), Some(clear)) = (&land.ground, &land.rail_pier_clear) else { return };
    let free = |[x, z]: Point, r: f64| clear(x, z, r) && land.water.as_ref().is_none_or(|wet| !wet(x, z));
    let [x, z] = at(LONG / 2., DEEP / 2.);
    let center = v3(x, ground(x, z), z);
    let bays = js::floor((LONG - FIRST - 2.) / BAY);
    let square = |[a, c]: [f64; 2], [p, q]: [f64; 2]| [at(a, p), at(c, p), at(c, q), at(a, q)];

    limited(b, center, FAR, |b| {
        let Some(lot) = Lot::new(b) else { return };
        lot.patch(WORN, &square([0., LONG], [0., DEEP]), ROAD);
        lot.patch(BLACKTOP, &square(LANE[0], LANE[1]), ROAD);
        let rng = random(41154116.);
        fleet_material(&b.kit);
        for (row, v) in ROWS.into_iter().enumerate() {
            for i in js::range(0., bays) {
                let p = at(FIRST + (i + 0.5) * BAY, v);
                let [used, paint, tall, back] = [0; 4].map(|_| rng.next());
                // A few bays are empty, more of them in the last row.
                let empty = if row == 2 { 0.25 } else { 0.1 };
                if used < empty || !free(p, 2.6) {
                    continue;
                }
                let color = [0xeceeed, 0xeceeed, 0xc4c8ca, 0x868c90, 0x2a2d31, 0x1b1d20, 0x35455c][(paint * 7.) as usize];
                car(b, ground, p, back < 0.5, color, tall < 0.35);
            }
        }
        // The yellow booth at the end of the second row.
        let p = at(2.6, ROWS[1]);
        if free(p, 2.6) {
            let [q, r] = [at(0., 0.), at(1., 0.)];
            let yaw = js::atan2(r[0] - q[0], r[1] - q[1]);
            for (low, high, w, l, color) in [(-0.4, 0.9, 2., 3.4, 0xc9a92c), (0.9, 2.1, 1.9, 3.3, 0x3c4648), (2.1, 2.5, 2.4, 3.8, 0xd8b93a)] {
                lot.block(Mat::PAINT, p, low, high, w, l, color, yaw);
            }
        }
        for u in js::range_to(0., 11.) {
            let p = at(4. + 8. * u + rng.next() * 3., -4.5 + rng.next() * 1.5);
            let (h, w) = (7. + rng.next() * 3., 5. + rng.next() * 1.6);
            if b.kit.has(FOLIAGE) && free(p, 2.2) {
                tree(b, p[0], ground(p[0], p[1]), p[1], h, &rng, w, false);
            }
        }
        houses::build(b, ground, &free);
    });
    limited(b, center, LINES, |b| {
        let Some(lot) = Lot::new(b) else { return };
        for v in ROWS {
            for i in js::range_to(0., bays) {
                let u = FIRST + i * BAY;
                lot.line(at(u, v - 2.4), at(u, v + 2.4), 0.1, LINE);
            }
        }
        for k in js::range(0., 15.) {
            let (u, v) = (LANE[0][0] + 2. + 8. * k, (LANE[1][0] + LANE[1][1]) / 2.);
            lot.line(at(u, v), at(u + 4., v), 0.14, LINE);
        }
    });
}
/// A car across its row, on the slope of the ground. None where the ground is
/// steep or bends below the wheels.
fn car(b: &Batch, ground: &dyn Fn(f64, f64) -> f64, [x, z]: Point, back: bool, color: u32, suv: bool) {
    let y = ground(x, z);
    let slope = [(ground(x + 1., z) - ground(x - 1., z)) / 2., (ground(x, z + 1.) - ground(x, z - 1.)) / 2.];
    let [p, q] = [at(0., 0.), at(0., 1.)];
    let yaw = js::atan2(q[0] - p[0], q[1] - p[1]);
    let (s, c) = js::sin_cos(yaw);
    let level = [(-0.8, -1.4), (0.8, -1.4), (-0.8, 1.4), (0.8, 1.4)].into_iter().all(|(w, l)| {
        let (dx, dz) = (w * c + l * s, l * c - w * s);
        js::abs(ground(x + dx, z + dz) - y - slope[0] * dx - slope[1] * dz) < 0.06
    });
    if level && js::hypot(&slope) < 0.18 {
        park_on(b, v3(x, y + ROAD, z), if back { yaw + js::PI } else { yaw }, slope, color, suv);
    }
}
/// `ranged` that keeps the nearer bands of the cars.
pub(super) fn limited(b: &Batch, center: Vector3, far: f64, build: impl FnOnce(&Batch)) {
    let part = Batch::new(&b.course, &b.kit, "Yanghwa car park");
    build(&part);
    let mut model = part.finish();
    for draw in &mut model.draws {
        let own = draw.range.unwrap_or(Range { center, near: 0., far, hysteresis: 0. });
        draw.range = Some(Range { far: js::min(own.far, far), ..own });
    }
    b.append(model);
}

#[cfg(test)]
mod tests {
    use super::super::viaduct::tests::{courses, flat};
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::road_models::FLEET;
    use crate::scene::verge::set_verge_land;

    /// Middles of the cars on flat ground, with a road over all of it or not.
    fn cars(dir: usize, open: bool) -> Vec<[f64; 2]> {
        let c = &courses("K2")[dir];
        set_verge_land(c, flat(8., if open { 9. } else { 0. }));
        let b = Batch::new(c, &Surfaces::open(), "yanghwa");
        parking(&b);
        let draws = b.finish().draws;
        assert!(draws.iter().all(|d| d.range.is_some_and(|r| r.far <= FAR && r.near < r.far)));
        // Each car is in the near and in the far band.
        let near = draws.iter().filter(|d| d.material == FLEET && d.range.is_some_and(|r| r.near == 0.));
        let mut out: Vec<_> = near.flat_map(|d| &d.instances).map(|i| [i.columns[3][0], i.columns[3][2]].map(f64::from)).collect();
        out.sort_by(|p, q| p.partial_cmp(q).unwrap());
        out
    }
    #[test]
    fn cars_stand_in_their_bays_away_from_the_track() {
        let list = cars(0, true);
        // Everything that is wrong, told at the end.
        let mut wrong: Vec<String> = vec![];
        if list.len() <= 60 {
            wrong.push(format!("only {} cars", list.len()));
        }
        // The same ones on the way back.
        let back = cars(1, true);
        if list != back {
            wrong.push(format!("{} cars, {} on the way back, not at the same places", list.len(), back.len()));
        }
        if !cars(0, false).is_empty() {
            wrong.push("cars without the road".into());
        }
        let c = &courses("K2")[0];
        let track: Vec<_> = js::range(0., c.length / 5.).map(|i| c.frame(i * 5.)).collect();
        for (i, &[x, z]) in list.iter().enumerate() {
            let [u, v] = local(x, z);
            let bay = covered(x, z) && u > FIRST && u < LONG && ROWS.iter().any(|r| js::abs(v - r) < 0.1);
            if !bay {
                wrong.push(format!("out of its bay: {u:.2} {v:.2}"));
            }
            let apart = list[..i].iter().all(|q| js::hypot(&[q[0] - x, q[1] - z]) > 2.4);
            if !apart {
                wrong.push(format!("too close to another car: {u:.2} {v:.2}"));
            }
            let far = track.iter().all(|p| js::hypot(&[p.x - x, p.z - z]) > 30.);
            if !far {
                wrong.push(format!("too close to the track: {x:.1} {z:.1}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    #[test]
    fn the_map_and_the_lot_agree() {
        for (u, v) in [(0., 0.), (LONG, DEEP), (-10., 30.)] {
            let [x, z] = at(u, v);
            let [p, q] = local(x, z);
            assert!(js::hypot(&[p - u, q - v]) < 0.001, "{p} {q}");
        }
        let [[x, z], [p, q]] = [at(LONG / 2., -6.), at(-10., 10.)];
        assert!(!covered(x, z) && !covered(p, q));
    }
}

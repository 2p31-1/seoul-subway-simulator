//! Power poles along the alleys, the wires between them and the drops to the
//! houses. Heights and sizes are estimates after street views of old quarters.
use super::data::{Kind, Plot};
use super::homes::{Clear, DETAIL};
use super::room::{self, Outline};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, random};
use crate::scene::land::Land;
use crate::scene::props::Lod;
use crate::scene::props::alley::{self, Alley};
use crate::scene::street_finish::{LED, LIT_GROUND, lamp_pool};
use std::sync::{Arc, LazyLock};

static SHAFT: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.1, 0.17, 1., 8.]).bound()));
static CAN: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 10.]).bound()));
const HEIGHT: f64 = 9.4;
/// Across the light of a lamp on the ground.
const POOL: f64 = 7.;
/// The most it may float over the ground or sink into it.
const FLAT: f64 = 0.05;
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
            // Its light on the alley, est. (#29581, #25929). Not over the rails beside it.
            let (px, pz) = (x + s, z - c);
            let lit = LIT_GROUND && !WEB_LOOK && b.kit.has(LED) && !land.on_track(px, pz, POOL, POOL, 0.);
            if let Some((level, [gx, gz])) = lit.then(|| pool_seat(land, px, pz)).flatten() {
                let up = *v3(-gx, 1., -gz).normalize();
                let turn = *Quaternion::default().set_from_unit_vectors(v3(0., 1., 0.), up);
                // Over the concrete of the alleys, as in `square`.
                lamp_pool(b, v3(px, level + 0.17, pz), turn, POOL, POOL);
            }
        }
        // Deliveries stop at the foot of the pole.
        let scooter = Outline { at: [x + c * 1.5, z + s * 1.5], angle, half: [1.05, 0.36] };
        if role < 0.12 && cars.iter().all(|o| !o.meets(&scooter)) {
            // On the lower of its two wheels.
            let low = js::min_of([0.85, 2.15].map(|u| land.ground(x + c * u, z + s * u)));
            alley::model(b, v3(x + c * 1.5, low + 0.1, z + s * 1.5), js::atan2(c, s), (role * 9970.) as u32, Lod::Near, Alley::Delivery);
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
/// Height and slope of the light of a lamp around a place. The ground folds along
/// the edges of its triangles, so the flat light lies midway between the highest
/// and the lowest point over that slope. None where that is not within `FLAT`.
fn pool_seat(land: &dyn Land, x: f64, z: f64) -> Option<(f64, [f64; 2])> {
    let r = POOL / 2.;
    let at = |u: f64, v: f64| land.ground(x + u, z + v);
    let [gx, gz] = [(at(r, 0.) - at(-r, 0.)) / POOL, (at(0., r) - at(0., -r)) / POOL];
    let (mut low, mut high) = (at(0., 0.), at(0., 0.));
    for r in [r * 0.35, r * 0.7, r] {
        for k in 0..16 {
            let (s, c) = js::sin_cos(f64::from(k) * js::PI / 8.);
            let over = at(r * c, r * s) - (gx * c + gz * s) * r;
            low = js::min(low, over);
            high = js::max(high, over);
        }
    }
    (high - low <= 2. * FLAT).then_some(((low + high) / 2., [gx, gz]))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::mat;
    use crate::scene::land::Surface;
    use crate::scene::storefronts::testing::{Ground, batch};
    use crate::scene::street_finish::street_materials;

    /// Every lamp of the alleys has its light on the ground, all in one draw.
    #[test]
    fn a_lamp_of_an_alley_lights_the_ground() {
        let plot = Plot { poles: (0..40_i32).map(|i| [f64::from(i) * 30_f64, 5_f64, 0.3_f64]).collect(), ..Plot::default() };
        let b = batch();
        street_materials(&b.kit);
        draw(&b, &plot, &Ground::new(true), &|_, _, _| true);
        let draws = b.finish().draws;
        let count = |key: Mat| {
            let of: Vec<_> = draws.iter().filter(|d| d.material == key).collect();
            [of.len(), of.iter().map(|d| d.instances.len()).sum()]
        };
        let (lamps, pools) = (count(LED), count(mat("Street lighting")));
        if WEB_LOOK {
            assert_eq!([lamps, pools], [[0_usize; 2]; 2]);
        } else {
            assert!(lamps[1] > 10_usize && lamps[1] < 40_usize, "{lamps:?}");
            assert_eq!(pools, [1_usize, lamps[1]]);
        }
    }
    /// Two slopes that meet in a crest at x = 0.
    struct Crest(f64);
    impl Surface for Crest {
        fn ground(&self, x: f64, _: f64) -> f64 {
            -self.0 * js::abs(x)
        }
    }
    impl Land for Crest {}
    #[test]
    fn the_light_of_a_lamp_lies_on_the_ground_or_is_left_out() {
        let even = Ground::new(true);
        let (level, [gx, gz]) = pool_seat(&even, 40_f64, -25_f64).unwrap();
        assert!(js::abs(level - even.ground(40_f64, -25_f64)) < 1e-9_f64);
        assert!(js::abs(gx - 0.0021_f64) < 1e-9_f64 && js::abs(gz + 0.0013_f64) < 1e-9_f64);
        // A low crest: as far below its top as above its feet.
        let (level, slope) = pool_seat(&Crest(0.02_f64), 0_f64, 0_f64).unwrap();
        assert!(js::abs(level + 0.035_f64) < 1e-9_f64 && slope.iter().all(|v| js::abs(*v) < 1e-9_f64));
        // A steep slope is no fold, a sharp crest is.
        assert!(pool_seat(&Crest(0.3_f64), 20_f64, 0_f64).is_some());
        assert!(pool_seat(&Crest(0.06_f64), 0_f64, 0_f64).is_none());
    }
}

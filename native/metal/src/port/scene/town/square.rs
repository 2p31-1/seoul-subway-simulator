//! What stands on the square in front of a station: trees in pits, lamps,
//! planters, benches, bollards, a kiosk, waiting taxis and a bus shelter.
//! The places follow a rule and the sizes are estimates after photographs of
//! Pyeongtaek, Bupyeong, Songnae and Yongsan. No single object is surveyed.
use super::data::{Plot, Thing};
use super::homes::{Clear, DETAIL, slope};
use super::room;
use crate::geom::*;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::model::Range;
use crate::scene::avenue_trees::LEAVES;
use crate::scene::geometry::{Batch, random};
use crate::scene::land::Land;
use crate::scene::props::{forecourt_cycles::kickboard, forecourt_transit::{TaxiRank, taxi_rank}, street_sites::striped_bollard};
use crate::scene::road_traffic::park_on;
use crate::scene::season::turf;
use crate::scene::seoul_facades::tree;
use crate::scene::street_finish::{LED, after_dark, lamp_pool};
use std::sync::{Arc, LazyLock};

static ROUND: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 14.]).bound()));
static BOWL: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.36, 1., 14.]).bound()));
static BUSH: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(SphereGeometry(&[0.5, 10., 7.]).bound()));
/// The bush in white, as the material of the leaves asks for
/// the colours of the mesh.
static PETALS: LazyLock<Arc<Geometry>> = LazyLock::new(|| white(SphereGeometry(&[0.5, 10., 7.])));
/// A blossom from `CLOSE` on, where it is a few pixels wide.
static DOT: LazyLock<Arc<Geometry>> = LazyLock::new(|| white(SphereGeometry(&[0.5, 6., 4.])));
fn white(mut g: Geometry) -> Arc<Geometry> {
    g.has.color = true;
    Arc::new(g.bound())
}
/// Metres to the nearest blossom from where on all are drawn as dots.
const CLOSE: f64 = 50.;
/// Tiles this far away are not detailed any more.
const GONE: f64 = 2000.;
const STEEL: u32 = 0x5d6466;
const WOOD: u32 = 0x9a6f48;
const GRANITE: u32 = 0xaeaaa1;

pub fn draw(b: &Batch, plot: &Plot, land: &dyn Land, clear: Clear) {
    let mut ranks: Vec<[f64; 2]> = vec![];
    let mut blooms = vec![];
    for &([x, z, angle], thing) in &plot.things {
        let size = match thing {
            Thing::Tree => 5.,
            Thing::Taxi | Thing::Shelter => 4.8,
            _ => 1.5,
        };
        if !clear(x, z, size) || land.on_track(x, z, size, size, 0.) || b.on_street(x, z, 0.2) {
            continue;
        }
        if matches!(thing, Thing::Tree | Thing::Lamp) && room::in_kiosk(plot, x, z) {
            continue;
        }
        let y = land.ground(x, z) + 0.12;
        let rng = random(x * 211. + z * 1319.);
        let (c, s) = (js::cos(angle), js::sin(angle));
        // U runs along the direction, V to its right.
        let part = |key: Mat, u: f64, v: f64, h: f64, [w, height, d]: [f64; 3], tone: u32| {
            b.block(key, x + c * u - s * v, y + h, z + s * u + c * v, w, height, d, tone, -angle);
        };
        match thing {
            Thing::Tree => {
                // Deep enough for a square that slopes.
                part(Mat::CEMENT, 0., 0., -0.07, [1.5, 0.32, 1.5], GRANITE);
                part(Mat::BASE, 0., 0., 0.05, [1.24, 0.12, 1.24], 0x4a4038);
                let height = 5.2 + rng.next() * 2.8;
                tree(b, x, y, z, height, &rng, height * 0.62, true);
            }
            Thing::Lamp => {
                let top = 5.6;
                // They burn with the street lamps and light the square (#24538).
                let lit = !WEB_LOOK && b.kit.has(LED);
                if lit {
                    let [gx, gz] = slope(land, x, z);
                    let up = *v3(-gx, 1., -gz).normalize();
                    lamp_pool(b, v3(x, y + 0.05, z), *Quaternion::default().set_from_unit_vectors(v3(0., 1., 0.), up), 8., 8.);
                }
                b.solid(&ROUND, Mat::BASE, x, y + 0.2, z, 0.3, 0.4, 0.3, STEEL, 0.);
                b.solid(&ROUND, Mat::BASE, x, y + top / 2., z, 0.13, top, 0.13, STEEL, 0.);
                for side in [-1., 1.] {
                    part(Mat::BASE, side * 0.42, 0., top - 0.12, [0.84, 0.07, 0.09], STEEL);
                    part(Mat::BASE, side * 0.86, 0., top - 0.17, [0.62, 0.09, 0.26], 0x3f4649);
                    part(if lit { LED } else { Mat::LAMP }, side * 0.86, 0., top - 0.225, [0.5, 0.02, 0.18], 0xfff3d8);
                }
                // Now and then shared scooters stand by the post, a little askew.
                let found = rng.next();
                if found < 0.22 {
                    // Either of the two is the nearer one.
                    let [near, far] = if !WEB_LOOK && found < 0.11 { [42, 17] } else { [17, 42] };
                    for (u, seed) in [(0.75, near), (1.45, far)] {
                        let (px, pz) = (x + c * u, z + s * u);
                        kickboard(b, v3(px, land.ground(px, pz) + 0.12, pz), -angle + (rng.next() - 0.5) * 0.3, seed, DETAIL);
                    }
                }
            }
            Thing::Planter => {
                let wide = 1.1 + rng.next() * 0.5;
                b.solid(&BOWL, Mat::BASE, x, y + 0.3, z, wide, 0.6, wide, [0x7b5236, 0x8d8a83, 0x6d4a33][(rng.next() * 3.) as usize], 0.);
                // The plants wither in winter.
                let leaf = turf(b, Mat::BASE);
                b.solid(&BUSH, leaf, x, y + 0.66, z, wide * 0.94, 0.6, wide * 0.94, 0x4d6b35, 0.);
                let bloom = [0xb23a63, 0x8b4ea0, 0xd98a2b, 0xc9c26a][(rng.next() * 4.) as usize];
                for i in 0..9 {
                    let (a, r) = (i as f64 * 2.4, wide * (0.12 + 0.03 * i as f64));
                    blooms.push((v3(x + js::cos(a) * r, y + 0.93 - r * 0.22, z + js::sin(a) * r), bloom));
                }
            }
            Thing::Bench => {
                for v in [-0.17, 0., 0.17] {
                    part(Mat::BASE, 0., v, 0.44, [1.7, 0.05, 0.13], WOOD);
                }
                for u in [-0.62, 0.62] {
                    part(Mat::BASE, u, 0., 0.21, [0.09, 0.42, 0.44], STEEL);
                }
            }
            Thing::Bollard => {
                striped_bollard(b, v3(x, y, z), -angle, DETAIL);
            }
            Thing::Kiosk => {
                // A footing for the lower side of a slope.
                part(Mat::CEMENT, 0., 0., -0.13, [2.6, 0.3, 1.8], 0x858581);
                part(Mat::BASE, 0., 0., 1.2, [2.7, 2.4, 1.9], 0xc9ccc6);
                part(Mat::BASE, 0., 0., 2.46, [3., 0.14, 2.3], 0x4d5a5e);
                part(Mat::GLASS, 0., 0.97, 1.55, [2.2, 1., 0.05], 0x9fb6ba);
                part(Mat::BASE, 0., 1.1, 0.98, [2.4, 0.06, 0.42], 0xa7a69e);
                let awning = [0x2f7d5b, 0xb5422f, 0x2d5f94][(rng.next() * 3.) as usize];
                part(Mat::BASE, 0., 1.4, 2.26, [2.8, 0.06, 0.95], awning);
            }
            Thing::Taxi => {
                // Orange cabs are of Seoul; those of Gyeonggi and Incheon are silver or white.
                let seoul = x > -16500. && x < 18500. && z > -14500. && z < 15000.;
                let tone = if seoul && rng.next() < 0.55 { 0xd46a22 } else { [0xc4c8ca, 0xe6e7e5][(rng.next() * 2.) as usize] };
                let yaw = js::atan2(c, s);
                park_on(b, v3(x, y - 0.02, z), yaw, slope(land, x, z), tone, false);
                // The lamp on the roof burns while the cab waits (#25086, #32914).
                let lamp = after_dark(&b.kit, Mat::BASE);
                part(lamp, 0., 0., 1.56, [0.2, 0.13, 0.42], 0xe9d47a);
                // One shelter to a rank, on the square behind the first cab.
                // The street lies to the right of the direction or to its left.
                if ranks.iter().all(|r| js::hypot(&[r[0] - x, r[1] - z]) > 60.) {
                    ranks.push([x, z]);
                    let side = if b.on_street(x + s * 6., z - c * 6., 0.) { 1. } else { -1. };
                    let (px, pz) = (x - s * side * 3.2, z + c * side * 3.2);
                    if clear(px, pz, 4.) && !b.on_street(px, pz, 0.5) {
                        let foot = v3(px, land.ground(px, pz) + 0.12, pz);
                        taxi_rank(b, foot, js::atan2(s * side, -c * side), 17, DETAIL, TaxiRank::Shelter);
                    }
                }
            }
            Thing::Shelter => {
                for u in [-1.9, 1.9] {
                    part(Mat::BASE, u, -0.55, 1.25, [0.1, 2.5, 0.1], 0x3f4649);
                    part(Mat::GLASS, u, -0.05, 1.3, [0.03, 1.9, 0.9], 0xa9c0c4);
                }
                part(Mat::GLASS, 0., -0.56, 1.3, [3.7, 1.9, 0.03], 0xa9c0c4);
                part(Mat::BASE, 0., 0.1, 2.55, [4.3, 0.12, 1.75], 0x4a5255);
                part(Mat::BASE, 0., -0.2, 0.45, [2.6, 0.06, 0.38], WOOD);
                for u in [-1.1, 1.1] {
                    part(Mat::BASE, u, -0.2, 0.21, [0.07, 0.42, 0.3], STEEL);
                }
                // The stop pole with its blue plate.
                part(Mat::BASE, 2.9, 0.5, 1.35, [0.07, 2.7, 0.07], STEEL);
                part(Mat::BASE, 2.9, 0.5, 2.45, [0.5, 0.62, 0.05], 0x2464a8);
            }
        }
    }
    flowers(b, &blooms);
}
/// The blossoms of a whole tile, which share one draw in either band.
fn flowers(b: &Batch, blooms: &[(Vector3, u32)]) {
    let Some((center, reach)) = around(blooms.iter().map(|b| b.0)) else { return };
    let turn = CLOSE + reach;
    // The flowers go with the leaves of the trees.
    let petal = if b.kit.has(LEAVES) { LEAVES } else { Mat::BASE };
    for (shape, band) in [(&*PETALS, [0., turn]), (&*DOT, [turn, GONE])] {
        ranged(b, center, band, |b| {
            for &(p, tint) in blooms {
                b.solid(shape, petal, p.x, p.y, p.z, 0.16, 0.13, 0.16, tint, 0.);
            }
        });
    }
}
/// The middle of some places and the metres to the furthest of them.
fn around(places: impl Iterator<Item = Vector3> + Clone) -> Option<(Vector3, f64)> {
    let n = places.clone().count() as f64;
    let sum = places.clone().fold([0.; 3], |s, p| [s[0] + p.x, s[1] + p.y, s[2] + p.z]);
    let center = v3(sum[0] / n, sum[1] / n, sum[2] / n);
    (n > 0.).then(|| (center, places.map(|p| p.distance_to(center)).fold(0., js::max)))
}
/// Drawn while the camera is between `near` and `far` of `center`.
fn ranged(b: &Batch, center: Vector3, [near, far]: [f64; 2], build: impl FnOnce(&Batch)) {
    let part = Batch::new(&b.course, &b.kit, "Station square");
    build(&part);
    let mut model = part.finish();
    for draw in &mut model.draws {
        draw.range = Some(Range { center, near, far, hysteresis: 0. });
    }
    b.append(model);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{Material, Surfaces};
    use crate::model::Shape;
    use crate::scene::materials::LightMode;
    use crate::scene::storefronts::testing::{Ground, batch};
    use crate::scene::street_finish::{street_lighting, street_materials};

    /// All blossoms are in both bands, which meet, and nobody is closer than
    /// `CLOSE` to one that is drawn as a dot.
    #[test]
    fn blossoms_get_simpler_only_from_afar() {
        let at = [v3(3., 5., 1.), v3(43., 6., 1.), v3(10., 5., -30.)];
        let b = batch();
        flowers(&b, &at.map(|p| (p, 0xb23a63)));
        let draws = b.finish().draws;
        let [near, far] = &draws[..] else { panic!("{} draws", draws.len()) };
        let [a, z] = [near, far].map(|d| d.range.unwrap());
        assert!(a.near == 0. && a.far == z.near && z.near < z.far);
        assert!(at.iter().all(|p| a.far - p.distance_to(a.center) >= CLOSE - 1e-9));
        let cost = |d: &crate::model::Draw| {
            assert_eq!(d.instances.len(), at.len());
            let Shape::Standard(g) = &d.shape else { panic!("a mesh of its own") };
            g.triangles()
        };
        assert!(cost(far) * 3 < cost(near), "{} {}", cost(far), cost(near));
        // A tile without planters gets nothing.
        let b = batch();
        flowers(&b, &[]);
        assert!(b.finish().draws.is_empty());
    }

    /// The lamp of a waiting cab burns with the street lamps and goes out with them.
    #[test]
    fn the_lamp_of_a_cab_follows_the_street_lamps() {
        let plot = Plot { things: vec![([5_f64, 5_f64, 0.3_f64], Thing::Taxi)], ..Plot::default() };
        for streets in [true, false] {
            let b = batch();
            b.kit.set("Seoul road vehicles", Material::standard());
            if streets {
                street_materials(&b.kit);
            }
            draw(&b, &plot, &Ground::new(true), &|_, _, _| true);
            let lamps: usize = b.finish().draws.iter().filter(|d| d.material == LED).map(|d| d.instances.len()).sum();
            assert_eq!(lamps, usize::from(streets && !WEB_LOOK));
        }
        let kit = Surfaces::open();
        street_materials(&kit);
        for (mode, burns) in [(LightMode::Day, false), (LightMode::Dusk, true), (LightMode::Night, true)] {
            street_lighting(&kit, mode, 0_f64);
            assert_eq!(kit.material(LED).color.r > 1., burns);
        }
    }
}

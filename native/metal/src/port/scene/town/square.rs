//! What stands on the square in front of a station: trees in pits, lamps,
//! planters, benches, bollards, a kiosk, waiting taxis and a bus shelter.
//! The places follow a rule and the sizes are estimates after photographs of
//! Pyeongtaek, Bupyeong, Songnae and Yongsan. No single object is surveyed.
use super::data::{Plot, Thing};
use super::homes::{Clear, DETAIL, slope};
use super::room;
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, random};
use crate::scene::land::Land;
use crate::scene::props::{forecourt_cycles::kickboard, forecourt_transit::{TaxiRank, taxi_rank}, street_sites::striped_bollard};
use crate::scene::road_traffic::park_on;
use crate::scene::seoul_facades::tree;
use std::sync::{Arc, LazyLock};

static ROUND: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 14.]).bound()));
static BOWL: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.36, 1., 14.]).bound()));
static BUSH: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(SphereGeometry(&[0.5, 10., 7.]).bound()));
const STEEL: u32 = 0x5d6466;
const WOOD: u32 = 0x9a6f48;
const GRANITE: u32 = 0xaeaaa1;

pub fn draw(b: &Batch, plot: &Plot, land: &dyn Land, clear: Clear) {
    let mut ranks: Vec<[f64; 2]> = vec![];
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
                b.solid(&ROUND, Mat::BASE, x, y + 0.2, z, 0.3, 0.4, 0.3, STEEL, 0.);
                b.solid(&ROUND, Mat::BASE, x, y + top / 2., z, 0.13, top, 0.13, STEEL, 0.);
                for side in [-1., 1.] {
                    part(Mat::BASE, side * 0.42, 0., top - 0.12, [0.84, 0.07, 0.09], STEEL);
                    part(Mat::BASE, side * 0.86, 0., top - 0.17, [0.62, 0.09, 0.26], 0x3f4649);
                    part(Mat::LAMP, side * 0.86, 0., top - 0.225, [0.5, 0.02, 0.18], 0xfff3d8);
                }
                // Now and then shared scooters stand by the post, a little askew.
                if rng.next() < 0.22 {
                    for (u, seed) in [(0.75, 17), (1.45, 42)] {
                        let (px, pz) = (x + c * u, z + s * u);
                        kickboard(b, v3(px, land.ground(px, pz) + 0.12, pz), -angle + (rng.next() - 0.5) * 0.3, seed, DETAIL);
                    }
                }
            }
            Thing::Planter => {
                let wide = 1.1 + rng.next() * 0.5;
                b.solid(&BOWL, Mat::BASE, x, y + 0.3, z, wide, 0.6, wide, [0x7b5236, 0x8d8a83, 0x6d4a33][(rng.next() * 3.) as usize], 0.);
                b.solid(&BUSH, Mat::BASE, x, y + 0.66, z, wide * 0.94, 0.6, wide * 0.94, 0x4d6b35, 0.);
                let bloom = [0xb23a63, 0x8b4ea0, 0xd98a2b, 0xc9c26a][(rng.next() * 4.) as usize];
                for i in 0..9 {
                    let (a, r) = (i as f64 * 2.4, wide * (0.12 + 0.03 * i as f64));
                    b.solid(&BUSH, Mat::BASE, x + js::cos(a) * r, y + 0.93 - r * 0.22, z + js::sin(a) * r, 0.16, 0.13, 0.16, bloom, 0.);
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
                part(Mat::BASE, 0., 0., 1.56, [0.2, 0.13, 0.42], 0xe9d47a);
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
}

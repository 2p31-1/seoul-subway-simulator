//! src/scene/byeongjeom-yard.ts
//!
//! Byeongjeom depot beside the road to Seodongtan. t-geiZME6lo 261-291 s shows
//! long lattice beams over many roads at once, on lattice posts in the gaps,
//! and weeds between the rails. Posts and roads were placed on the map tracks.
//! The 50 m between the beams and the spans are estimates.
use super::geometry::{Batch, random};
use super::verge::grass_tuft;
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::Mat;

/// World coordinates, so that every service sees the same yard: origin,
/// direction across the yard, posts and the roads below in metres from the origin.
type Portal = ([f64; 2], [f64; 2], &'static [f64], &'static [f64]);
#[rustfmt::skip]
const PORTALS: [Portal; 12] = [
    ([6001.6, 40796.9], [-0.2167, 0.9762], &[8.2, 37., 62., 93.4, 116.8, 127.], &[11.9, 13.3, 17.2, 27.9, 30.5, 34.7, 39.3, 44.2, 46.1, 56.7, 59.2, 64.9, 69.1, 73.5, 77.2, 85.3, 88.1, 89.1, 97.8, 102.6, 106.4, 112.5, 120.7, 123.7]),
    ([6049.4, 40810.7], [-0.3491, 0.9371], &[15.4, 40.8, 64.6, 88.6, 113.8, 137.4], &[18.7, 23.1, 27., 31.7, 37.8, 43.9, 48.4, 52.9, 57.5, 61.6, 67.8, 71.6, 77.1, 81.1, 85.6, 91.7, 97.6, 101.9, 104.9, 111., 116.8, 118.5, 123.9, 128.9, 133.2, 134.5]),
    ([6094.5, 40831.6], [-0.4839, 0.8751], &[7.4, 36., 61.2, 88.8, 112.8, 141.8], &[10.1, 14.5, 18.9, 24.5, 29.6, 33.7, 38.3, 44., 50., 54.6, 59., 63.5, 67.6, 73.4, 77.2, 82.5, 86.6, 90.9, 96.8, 102.5, 106.8, 110., 115.7, 121.4, 126.1, 129.8, 135., 137.7, 138.9]),
    ([6137.1, 40858.], [-0.5562, 0.831], &[8.6, 37.2, 62.4, 94.2, 119.6, 143.2], &[11.2, 15.6, 20.1, 25.6, 30.7, 35., 39.4, 45.1, 50.9, 55.9, 60.3, 64.7, 68.7, 74.4, 78.2, 83.5, 87.6, 92., 97.8, 103.3, 107.5, 111.1, 116.7, 122.4, 127.2, 131., 136.5, 140.3]),
    ([6178.4, 40886.5], [-0.5737, 0.819], &[7.4, 31.6, 61.4, 93.2, 118.4, 142.8], &[9.9, 14.3, 19., 24.4, 29.3, 33.9, 38.2, 43.7, 49.5, 54.8, 59.1, 63.6, 67.6, 73.1, 77., 82.1, 86.3, 90.8, 96.4, 101.8, 106.1, 110.2, 115.5, 121.2, 126.2, 130.2, 135.5, 139.8]),
    ([6219.6, 40915.1], [-0.5634, 0.8262], &[15.2, 45., 69., 92.2, 117., 141.8], &[17.7, 23., 27.8, 32.6, 36.9, 42.2, 47.9, 53.5, 57.9, 62.4, 66.3, 71.6, 75.6, 80.6, 84.9, 89.5, 95., 100.3, 104.5, 109., 114.2, 119.9, 124.9, 129.2, 134.6, 138.8]),
    ([6261.3, 40942.6], [-0.5328, 0.8462], &[15., 44.6, 68.8, 92., 116.8, 141.8], &[17.5, 22.9, 27.5, 32.5, 36.8, 41.9, 47.5, 53.4, 57.9, 62.4, 66.3, 71.4, 75.4, 80.3, 84.6, 89.3, 94.6, 99.8, 104.2, 109.2, 114., 119.7, 125., 129.5, 134.7, 138.9]),
    ([6304.3, 40967.9], [-0.4796, 0.8775], &[8.4, 32.4, 62.8, 94.6, 119.6, 145.], &[10.7, 13.4, 15.4, 20.1, 25.3, 29.8, 35.1, 39.3, 44.2, 49.8, 56.2, 60.6, 65.1, 69., 73.9, 78., 82.8, 87.2, 92., 97.2, 102.2, 106.5, 111.4, 116.6, 122.6, 128.1, 132.8, 137.8, 142.2]),
    ([6348.7, 40991.], [-0.4528, 0.8916], &[6., 29.8, 58.2, 85.6, 109., 131., 151.4], &[11.6, 13.1, 15.8, 25.4, 34.2, 35.2, 38.7, 40.3, 44.9, 49.2, 54.9, 61.5, 65.9, 70.4, 74.4, 79.1, 83.3, 88., 92.5, 97.3, 102.4, 106.7, 111.2, 115.7, 127.9, 133.9, 138.6, 143.8, 148.1]),
    ([6392.8, 41014.4], [-0.4953, 0.8687], &[7.4, 31.8, 53.8, 80.8, 112.6, 135.2, 155.8], &[15.1, 19.9, 45.2, 50.4, 56.1, 58.7, 62.6, 67.9, 69.3, 74.4, 78.6, 83.2, 87.5, 91.7, 93.6, 98.4, 102.4, 104.6, 109.1, 132., 138.3, 143., 148.1, 152.5]),
    ([6435.3, 41040.6], [-0.5506, 0.8348], &[8.2, 40., 71.8, 103.6, 125.6, 156.8], &[15.9, 21.1, 63.7, 68., 69.3, 75.4, 79.7, 84.3, 88., 89.2, 93.7, 98.9, 133.5, 139.7, 144.3, 149.4, 153.9]),
    ([6476.6, 41068.8], [-0.5711, 0.8209], &[8., 39.8, 61.8, 93.6, 115.6, 146.4, 156.8], &[15.5, 20.9, 74.2, 77.5, 83.3, 86.7, 133.6, 139.1, 143.7, 149., 153.4]),
];
const STEEL: u32 = 0xa3a9a4;
const LOW: f64 = 6.75;
const HIGH: f64 = 7.65;
const HALF: f64 = 0.3;

/// Below the beams, where the roads have no masts of their own.
pub fn under_portals(x: f64, z: f64) -> bool {
    PORTALS.iter().any(|&([px, pz], [ux, uz], posts, _)| {
        let (dx, dz) = (x - px, z - pz);
        let q = dx * ux + dz * uz;
        js::abs(dx * uz - dz * ux) < 31. && q > posts[0] - 4. && q < posts[posts.len() - 1] + 4.
    })
}
/// Beams whose spans have their middle in this 250 m tile. `level` is the bed
/// under the rails and `clear` tells whether a post may stand there.
pub fn yard_portals(b: &Batch, tile: (i32, i32), level: &dyn Fn(f64, f64) -> f64, clear: &dyn Fn(f64, f64) -> bool) {
    let mine = |x: f64, z: f64| (js::floor(x / 250.) as i32, js::floor(z / 250.) as i32) == tile;
    let rod = |key: Mat, a: Vector3, z: Vector3, r: f64, color: u32, gap: f64| b.rod(key, a, z, r, color, gap);
    for ([px, pz], [ux, uz], posts, lanes) in PORTALS {
        let at = |q: f64, o: f64, y: f64| v3(px + ux * q - uz * o, y, pz + uz * q + ux * o);
        for &q in posts {
            let p = at(q, 0., 0.);
            if !mine(p.x, p.z) || !clear(p.x, p.z) {
                continue;
            }
            let y = level(p.x, p.z);
            rod(Mat::CEMENT, at(q, 0., y - 0.7), at(q, 0., y + 0.45), 0.45, 0x938f84, 0.9);
            for u in [-0.24, 0.24] {
                for o in [-HALF, HALF] {
                    rod(Mat::BASE, at(q + u, o, y + 0.4), at(q + u, o, y + HIGH), 0.045, STEEL, 0.09);
                }
            }
            for k in js::range(0., 9.) {
                let h = y + 0.5 + k * 0.78;
                let s = if k % 2. != 0. { 1. } else { -1. };
                for o in [-HALF, HALF] {
                    rod(Mat::BASE, at(q - s * 0.24, o, h), at(q + s * 0.24, o, h + 0.78), 0.022, STEEL, 0.05);
                }
            }
        }
        for pair in posts.windows(2) {
            let (u, v) = (pair[0], pair[1]);
            let m = at((u + v) / 2., 0., 0.);
            if !mine(m.x, m.z) {
                continue;
            }
            let foot = |q: f64| {
                let p = at(q, 0., 0.);
                level(p.x, p.z)
            };
            let (y0, y1) = (foot(u), foot(v));
            let y = |q: f64| y0 + (y1 - y0) * (q - u) / (v - u);
            for o in [-HALF, HALF] {
                for h in [LOW, HIGH] {
                    rod(Mat::BASE, at(u, o, y0 + h), at(v, o, y1 + h), 0.05, STEEL, 0.1);
                }
            }
            let n = js::max(2., js::round((v - u) / 1.7));
            for s in js::range(0., n) {
                let p = u + (v - u) * s / n;
                let q = u + (v - u) * (s + 1.) / n;
                let [g, h] = if s % 2. != 0. { [LOW, HIGH] } else { [HIGH, LOW] };
                for o in [-HALF, HALF] {
                    rod(Mat::BASE, at(p, o, y(p) + g), at(q, o, y(q) + h), 0.024, STEEL, 0.055);
                }
            }
            for &q in lanes.iter().filter(|&&q| q > u && q < v) {
                rod(Mat::RUBBER, at(q, 0., y(q) + 6.75), at(q, 0., y(q) + 6.), 0.06, 0x50432f, 0.12);
                rod(Mat::STEEL, at(q, 0., y(q) + 6.), at(q, 0., y(q) + 5.2), 0.025, 0x484542, 0.05);
            }
        }
    }
    weeds(b, &mine, level);
}
fn weeds(b: &Batch, mine: &dyn Fn(f64, f64) -> bool, level: &dyn Fn(f64, f64) -> f64) {
    for (k, &([px, pz], [ux, uz], posts, lanes)) in PORTALS.iter().enumerate() {
        let rng = random(5120. + k as f64);
        for _ in 0..40 {
            let g = 1 + js::floor(rng.next() * (lanes.len() - 1) as f64) as usize;
            let along = (rng.next() - 0.5) * 50.;
            let off = (rng.next() - 0.5) * 0.9;
            let tall = 0.35 + rng.next() * 0.5;
            let tone = rng.next();
            let turn = rng.next() * 6.;
            let q = (lanes[g - 1] + lanes[g]) / 2. + off;
            if lanes[g] - lanes[g - 1] < 4. || q < posts[0] {
                continue;
            }
            let (x, z) = (px + ux * q - uz * along, pz + uz * q + ux * along);
            if mine(x, z) {
                grass_tuft(b, x, level(x, z) + 0.05, z, tall, tone, turn);
            }
        }
    }
}

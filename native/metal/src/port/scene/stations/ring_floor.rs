//! Setts laid in rings round the columns of Sangil-dong (photographs 28495 and
//! 27902). Ten to thirteen rings surround each foot, with another set of rings
//! half way to the next column. Between two sets the arcs of both cross and
//! leave lozenges. The spacing of 0.11 m is read off the column, 0.9 m across.
use crate::canvas::Bitmap;
use crate::js::{self, PI};
use crate::material::{Mat, Material, Surfaces, mat};
use crate::scene::geometry::*;
use crate::texture::Texture;
use std::sync::Arc;

/// Half the 6.2 m between two columns.
const PITCH: f64 = 3.1;
const RINGS: f64 = 14.;
const RING: f64 = PITCH / 2. / RINGS;
const JOINT: f64 = 0.011;
const SIZE: usize = 1024;
const NAME: &str = "floor-rings";

/// Darkness of the joint at `off` metres from its middle.
fn joint(off: f64) -> f64 {
    js::max(0., js::min(1., 1.4 - js::abs(off) / (JOINT / 2.) * 0.7))
}
fn to_line(at: f64, step: f64) -> f64 {
    at - js::round(at / step) * step
}
/// Ring and place in it, to give each sett a tone of its own.
fn sett(x: f64, y: f64) -> (f64, [i64; 2]) {
    let r = js::hypot(&[x, y]);
    let ring = js::floor(r / RING);
    let count = js::max(5., js::round(2. * PI * (ring + 0.5) * RING / 0.15));
    let turn = js::atan2(y, x) / (2. * PI) * count + (ring % 2.) * 0.5;
    let across = to_line(turn, 1.) / count * 2. * PI * r;
    (js::max(joint(to_line(r, RING)), joint(across)), [ring as i64, js::floor(turn) as i64])
}
fn paint() -> Bitmap {
    let rng = random(553.);
    let tones: Vec<f64> = (0..997).map(|_| 0.9 + rng.next() * 0.17).collect();
    let mut pixels = Vec::with_capacity(SIZE * SIZE * 4);
    for j in 0..SIZE {
        for i in 0..SIZE {
            // Column feet lie at the corners of the sheet.
            let [x, y] = [i, j].map(|v| to_line((v as f64 + 0.5) / SIZE as f64 * PITCH, PITCH));
            let (dark, cell) = if js::hypot(&[x, y]) <= PITCH / 2. {
                sett(x, y)
            } else {
                // Rings of the two nearest feet cross here.
                let mut far = [0., 1.].map(|o| {
                    let [u, v] = [js::abs(x), js::abs(y)];
                    if o == 0. { js::hypot(&[u, v]) } else { js::hypot(&[js::min(u, v), PITCH - js::max(u, v)]) }
                });
                far.sort_by(f64::total_cmp);
                let lines = far.map(|r| joint(to_line(r, RING)));
                (js::max(lines[0], lines[1]), far.map(|r| js::floor(r / RING) as i64 + 40))
            };
            let tone = tones[(cell[0] * 131 + cell[1] * 17).rem_euclid(997) as usize] * (0.97 + rng.next() * 0.06);
            for (stone, gap) in [(176., 98.), (153., 82.), (147., 78.)] {
                pixels.push(js::min(255., stone * tone * (1. - dark) + gap * dark) as u8);
            }
            pixels.push(255);
        }
    }
    Bitmap { width: SIZE, height: SIZE, pixels }
}
struct Installed;
pub fn material(kit: &Surfaces) {
    kit.memo.peek(|| {
        let mut map = Texture::canvas(paint());
        map.srgb = true;
        map.anisotropy = 8.;
        kit.set(NAME, Material { map: Some(Arc::new(map.repeating())), roughness: 0.62, ..Material::standard() });
        Installed
    });
}
/// Rings from `lo` to `hi` round the row of columns at `mid`, one of them at
/// `centre`, with a pale course along both edges.
pub fn lay(b: &Batch, [a, z]: [f64; 2], [lo, hi]: [f64; 2], mid: f64, f: f64, centre: f64) {
    let key: Mat = mat(NAME);
    let start = lo - mid;
    let o = Sweep { uv_origin: centre, u_start: start - js::floor(start / PITCH) * PITCH, ..Default::default() };
    let line = [P(lo, f + 0.006), P3((lo + hi) / 2., f + 0.006, 1.1), P(hi, f + 0.006)];
    b.sweep_with(key, a, z, &line, 0xffffff, PITCH, 1.55, o);
    for (x, s) in [(lo, 1.), (hi, -1.)] {
        let (near, far) = (x, x + s * 0.13);
        b.sweep(Mat::BASE, a, z, &[P(js::min(near, far), f + 0.008), P(js::max(near, far), f + 0.008)], 0xbfa9a2, 1., 3.2);
        b.sweep(Mat::BASE, a, z, &[P(far - 0.005, f + 0.01), P(far + 0.005, f + 0.01)], 0x62524e, 1., 3.2);
    }
}

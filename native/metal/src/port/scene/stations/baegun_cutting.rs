//! `src/scene/stations/baegun-cutting.ts`.
use super::uline::reversed;
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, ProfilePoint, Sweep};
use crate::scene::verge::creeper;
use crate::seoul::noise::CREEPER;

// Baegun lies in a cutting between its hall and the bore towards Dongam. From
// the road above (#25516, looking to the hall) a tall concrete wall under
// ivy closes the left-hand side for a train to Incheon, and a bank with a
// fence of pale green tubes the other. The platform photos (#4323, #4324) show
// ivy and a hedge over the screen doors. Heights and distances are estimates.
const FROM: f64 = -37.;
const TO: f64 = 112.;
/// `mid` is the middle of the four tracks and `out` the distance from there to
/// the walls.
pub fn baegun_cutting(b: &Batch, st: &Platform, mid: &dyn Fn(f64) -> f64, out: f64) {
    let c = &b.course;
    let (p, q) = (st.d + c.dir * FROM, st.d + c.dir * TO);
    let (a, z) = (js::min(p, q), js::max(p, q));
    creeper(b);
    // Both sides come down over the last metres instead of ending in a cliff.
    let ease = |d: f64| js::min(1., js::max(0.12, js::min(d - a, z - d) / 9.));
    let rise = |d: f64, _: f64, y: f64| if y <= -0.6 { y } else { -0.6 + (y + 0.6) * ease(d) };
    for s in [-1., 1.] {
        let axis = |d: f64| mid(d) + s * out;
        let sweep = |key: Mat, points: &[ProfilePoint], color: u32, tile: f64| {
            let line: Vec<_> = points.iter().map(|[x, y, _]| P(s * x, *y)).collect();
            let line = if s > 0. { line } else { reversed(&line) };
            let along = Sweep { shift: Some(&axis), uv_origin: st.d, height: Some(&rise), ..Sweep::default() };
            b.sweep_with(key, a, z, &line, color, tile, 3., along);
        };
        if s * c.dir < 0. {
            sweep(Mat::CEMENT, &[P(0., -1.2), P(0.16, 6.)], 0xa7a49b, 2.4);
            // The ivy thins out towards the foot of the wall.
            sweep(CREEPER, &[P(-0.05, 1.5), P(-0.02, 2.7), P(0.02, 5.7), P(0.1, 6.25)], 0xb9c69a, 3.);
            sweep(CREEPER, &[P(0.1, 6.25), P(0.35, 7.), P(1., 7.2), P(1.5, 6.6), P(1.6, -1.7)], 0x9fb083, 3.);
        } else {
            sweep(Mat::CEMENT, &[P(0., -1.2), P(0.04, 0.35), P(0.3, 0.35)], 0xa7a49b, 2.4);
            sweep(CREEPER, &[P(0.3, 0.35), P(1.1, 1.5), P(2.3, 3.1), P(3.1, 4.1), P(3.9, 4.3)], 0xb9c69a, 3.);
            sweep(Mat::CEMENT, &[P(3.9, 4.3), P(4.2, 4.3), P(4.2, -1.7)], 0xb3b0a7, 2.4);
            // Tubes bent outwards at the top.
            const TUBE: u32 = 0x79c9ae;
            for d in js::upto(a + 9., z - 9., 0.34) {
                let x = axis(d) + s * 4.05;
                b.rod(Mat::PAINT, b.coord(d, x, 4.3), b.coord(d, x, 5.75), 0.028, TUBE, 0.05);
            }
            for [x, y] in [[4.05, 4.5], [4.05, 5.3], [4.05, 5.78], [4.28, 5.68]] {
                let (x, r) = (s * x, 0.045);
                let rail = [P(x - r, y - r), P(x - r, y + r), P(x + r, y + r), P(x + r, y - r), P(x - r, y - r)];
                b.sweep_with(Mat::PAINT, a + 9., z - 9., &rail, TUBE, 1., 4., Sweep { shift: Some(&axis), ..Sweep::default() });
            }
        }
    }
}

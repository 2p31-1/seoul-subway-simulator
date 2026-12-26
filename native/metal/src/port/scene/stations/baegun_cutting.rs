//! `src/scene/stations/baegun-cutting.ts`.
use super::uline::reversed;
use crate::course::Platform;
use crate::js;
use crate::lines::smoothstep;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, P, ProfilePoint, Sweep};
use crate::scene::open_concrete::cement;
use crate::scene::verge::creeper;
use crate::seoul::noise::CREEPER;

// Baegun lies in a cutting between its hall and the bore towards Dongam. From
// the road above (#25516, looking to the hall) a tall concrete wall under
// ivy closes the left-hand side for a train to Incheon, and a bank with a
// fence of pale green tubes the other. The platform photos (#4323, #4324) show
// ivy and a hedge over the screen doors. Heights and distances are estimates.
const FROM: f64 = -37.;
const TO: f64 = 112.;

/// How thick the ivy of the wall is `t` metres towards Dongam: a dense coat there, and towards
/// the hall mostly bare concrete (#25516). Newer photos have it along the whole top (#4324).
fn thick(t: f64) -> f64 {
    smoothstep(-25., 72., t)
}
/// The ragged lower edge of that ivy above the rail, est.
fn edge(t: f64) -> f64 {
    let rag = 0.55 * js::sin(t * 0.9 + 0.5) + 0.4 * js::sin(t * 0.37) + 0.35 * js::sin(t * 0.13 + 2.);
    js::max(1.5, js::min(5.6, 4.9 - 3.3 * thick(t) + rag * (1. - 0.45 * thick(t))))
}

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
    // Counted down the line, so that both directions see one ivy. The print comes round every 3 m.
    let down = |d: f64| (d - st.d) * c.dir;
    let hang = |d: f64, x: f64, y: f64| {
        let t = down(d);
        // Over the top it swells, less where there is little of it.
        let swell = (y - 6.25) * (0.45 + 0.55 * thick(t) + 0.12 * js::sin(t * 0.31 + 1.));
        let grown = if y > 6.25 { 6.25 + swell } else { js::max(y, edge(t)) };
        rise(d, x, if y > 0. { grown } else { y })
    };
    let patches = |d: f64, _: f64, _: f64| 1. + 0.09 * js::sin(down(d) * 0.23 + 1.) + 0.06 * js::sin(down(d) * 0.71);
    for s in [-1., 1.] {
        let axis = |d: f64| mid(d) + s * out;
        let sweep = |key: Mat, points: &[ProfilePoint], color: u32, tile: f64| {
            let line: Vec<_> = points.iter().map(|[x, y, _]| P(s * x, *y)).collect();
            let line = if s > 0. { line } else { reversed(&line) };
            let mut along = Sweep { shift: Some(&axis), uv_origin: st.d, back: b.back(), height: Some(&rise), ..Sweep::default() };
            let grown = key == CREEPER && !WEB_LOOK;
            if grown {
                along.lum = Some(&patches);
            }
            if grown && s * c.dir < 0. {
                along.height = Some(&hang);
            }
            b.sweep_with(key, a, z, &line, color, tile, if grown { 1.5 } else { 3. }, along);
        };
        if s * c.dir < 0. {
            sweep(Mat::CEMENT, &[P(0., -1.2), P(0.16, 6.)], 0xa7a49b, 2.4);
            // The ivy thins out towards the foot of the wall.
            if WEB_LOOK {
                sweep(CREEPER, &[P(-0.05, 1.5), P(-0.02, 2.7), P(0.02, 5.7), P(0.1, 6.25)], 0xb9c69a, 3.);
            } else {
                // Close enough together to keep the print in shape above the edge.
                let rows = js::range(0., 8.).map(|i| P(-0.05 + 0.01 * i, 1.5 + 0.6 * i));
                sweep(CREEPER, &rows.chain([P(0.1, 6.25)]).collect::<Vec<_>>(), 0xb9c69a, 3.);
            }
            sweep(CREEPER, &[P(0.1, 6.25), P(0.35, 7.), P(1., 7.2), P(1.5, 6.6), P(1.6, -1.7)], 0x9fb083, 3.);
        } else {
            sweep(cement(b), &[P(0., -1.2), P(0.04, 0.35), P(0.3, 0.35)], 0xa7a49b, 2.4);
            sweep(CREEPER, &[P(0.3, 0.35), P(1.1, 1.5), P(2.3, 3.1), P(3.1, 4.1), P(3.9, 4.3)], 0xb9c69a, 3.);
            sweep(cement(b), &[P(3.9, 4.3), P(4.2, 4.3), P(4.2, -1.7)], 0xb3b0a7, 2.4);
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

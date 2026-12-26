//! The viaduct of the U Line between its stations: one broad concrete box under
//! both tracks on round piers with flared heads. The forms are those of the
//! photographs named below, the measures are estimates from them.
use super::geometry::{Batch, P, ProfilePoint, Sweep};
use super::rail_ground::rail_foot;
use super::way::gap_at;
use crate::js;
use crate::material::Mat;

/// Underside of the box, from the running surface.
const SOFFIT: f64 = -1.95;
/// From the middle of a track to the outer face of the parapet.
const EDGE: f64 = 2.02;

/// The box is flat below and its lower edges are widely rounded (41811, 43825,
/// 43830, 44694, 46002).
pub fn girder(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let half = |d: f64| gap_at(c, d) / 2. + EDGE;
    let own = half((a + z) / 2.);
    let centre = |d: f64| gap_at(c, d) / 2.;
    let stretch = |d: f64| half(d) / own;
    // Down the right side; the left one mirrors it.
    let side = [[0.15, -0.41], [0., -1.], [0.06, -1.32], [0.22, -1.62], [0.5, -1.85], [0.9, SOFFIT]];
    let mut p: Vec<ProfilePoint> = vec![P(-own, -1.)];
    p.push(P(-own + 0.15, -0.41));
    p.extend(side.iter().map(|[u, y]| P(own - u, *y)));
    p.extend(side[1..].iter().rev().map(|[u, y]| P(-own + u, *y)));
    let form = Sweep { shift: Some(&centre), stretch: Some(&stretch), ..Sweep::default() };
    b.sweep_with(Mat::CEMENT, a, z, &p, 0x9c978b, 1.6, 2., form);
}

/// A round pier at `post`. Its head has upright ends and narrows to the pier below
/// them (41809, 43825, 44694, 44747, 46002). The girder rests on bearings.
pub fn pier(b: &Batch, d: f64, [left, right]: [f64; 2], post: f64) {
    const PAINT: u32 = 0xa39f95;
    let c = &*b.course;
    let (top, band, low, r, half) = (SOFFIT - 0.2, SOFFIT - 0.75, SOFFIT - 1.35, 0.9, 0.95);
    let [u, v] = [js::max(left, post - r), js::min(right, post + r)];
    let profile = [P(u, low), P(left, band), P(left, top), P(right, top), P(right, band), P(v, low), P(u, low)];
    b.sweep(Mat::CEMENT, d - half, d + half, &profile, PAINT, 1.6, 2.);
    for s in [-1., 1.] {
        for q in [[[left, band], [right, band], [right, top], [left, top]], [[u, low], [v, low], [right, band], [left, band]]] {
            let [e, f, g, h] = q.map(|[x, y]| b.coord(d + s * half, x, y));
            if s > 0. {
                b.quad(Mat::CEMENT, e, f, g, h, PAINT, 1.6);
            } else {
                b.quad(Mat::CEMENT, h, g, f, e, PAINT, 1.6);
            }
        }
        b.box_(Mat::STEEL, d, (left + right) / 2. + s * (right - left) * 0.28, SOFFIT - 0.1, 0.7, 0.2, 0.7, 0x6d6a64);
    }
    let foot = js::min(low - 0.3, rail_foot(c, d, post, -16., r * 2., r * 2.));
    b.pole(Mat::COLUMN, d, post, (foot + low) / 2., r, low - foot, 0xa6a298);
}

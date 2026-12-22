//! src/scene/red-footbridge.ts
//!
//! The red arched footbridge over the end of the cutting before Wondang.
//! A cab video (8:12) shows two shallow red ribs over a slim deck, just past
//! the retaining walls. https://www.youtube.com/watch?v=yHWBW80aEOk
//! The place comes from the running time of the video. Height, span, rise and
//! the ramps at both ends are estimates.
use super::geometry::*;
use super::verge::verge_land;
use crate::course::Course;
use crate::js;
use crate::material::Mat;

const BEYOND: f64 = 2235.;
const HALF_SPAN: f64 = 17.;
const RISE: f64 = 3.3;
const WIDTH: f64 = 3.2;
const UNDER: f64 = 8.5;
const RED: u32 = 0xb23a34;
const RAIL: u32 = 0xc9c5bf;

pub fn footbridge_at(c: &Course) -> Option<f64> {
    if c.line.code != "K3" {
        return None;
    }
    let st = c.stations.iter().find(|s| s.stop.code == "315")?;
    Some(st.d + c.dir * BEYOND)
}
pub fn red_footbridge(b: &Batch, a: f64, z: f64, mid: f64) {
    let c = &*b.course;
    let Some(d) = footbridge_at(c) else { return };
    if d < a || d >= z {
        return;
    }
    let land = verge_land(c);
    let frame = c.frame(d);
    let deck = UNDER + 0.62;
    let x = |u: f64| mid + u;
    b.box_(Mat::CEMENT, d, mid, deck - 0.09, HALF_SPAN * 2., 0.18, WIDTH - 0.3, 0xb9b7b0);
    let bays = 12.;
    let arch = |t: f64| deck + RISE * (1. - t * t);
    for o in [-1., 1.] {
        let e = d + o * WIDTH / 2.;
        b.box_(Mat::PAINT, e, mid, UNDER + 0.31, HALF_SPAN * 2., 0.62, 0.22, RED);
        for i in js::range(0., bays) {
            let [t, u] = [i, i + 1.].map(|n| n / bays * 2. - 1.);
            let foot = b.coord(e, x(t * HALF_SPAN), arch(t));
            b.rod(Mat::PAINT, foot, b.coord(e, x(u * HALF_SPAN), arch(u)), 0.17, RED, 0.3);
            if i > 0. {
                b.rod(Mat::STEEL, b.coord(e, x(t * HALF_SPAN), deck), foot, 0.03, RAIL, 0.);
            }
        }
        for h in [0.55, 1.1] {
            b.rod(Mat::STEEL, b.coord(e, x(-HALF_SPAN), deck + h), b.coord(e, x(HALF_SPAN), deck + h), 0.03, RAIL, 0.);
        }
    }
    for t in [-0.34, 0., 0.34] {
        let at = |e: f64| b.coord(e, x(t * HALF_SPAN), arch(t));
        b.rod(Mat::PAINT, at(d - WIDTH / 2.), at(d + WIDTH / 2.), 0.1, RED, 0.);
    }
    // Piers under both ends and ramps that turn away along the railway.
    for s in [-1., 1.] {
        let at = x(s * (HALF_SPAN - 0.7));
        let p = b.coord(d, at, 0.);
        let foot = land.as_ref().and_then(|l| l.ground.as_ref()).map_or(-1., |ground| ground(p.x, p.z) - frame.y);
        b.box_(Mat::CEMENT, d, at, (UNDER + foot - 1.) / 2., 1.2, UNDER - foot + 1., WIDTH, 0xc4c1b8);
        let drop = deck - foot;
        let length = js::max(4., js::min(34., drop * 3.));
        let q = x(s * (HALF_SPAN + WIDTH / 2.));
        b.box_(Mat::CEMENT, d, q, deck - 0.12, WIDTH, 0.24, WIDTH, 0xb9b7b0);
        for [from, to] in [[0., 0.5], [0.5, 1.]] {
            let u = d + c.dir * (WIDTH / 2. + length * from);
            let v = d + c.dir * (WIDTH / 2. + length * to);
            let hu = deck - drop * from;
            let hv = deck - drop * to;
            let [l, r] = [q - WIDTH / 2., q + WIDTH / 2.];
            b.quad(Mat::CEMENT, b.coord(u, l, hu), b.coord(v, l, hv), b.coord(v, r, hv), b.coord(u, r, hu), 0xb9b7b0, 2.);
            for o in [-1., 1.] {
                let e = q + o * WIDTH / 2.;
                b.rod(Mat::PAINT, b.coord(u, e, hu - 0.12), b.coord(v, e, hv - 0.12), 0.12, RED, 0.1);
                b.rod(Mat::STEEL, b.coord(u, e, hu + 1.05), b.coord(v, e, hv + 1.05), 0.03, RAIL, 0.);
            }
            if from > 0. {
                b.box_(Mat::CEMENT, u, q, (hu + foot - 1.) / 2., 0.5, hu - foot + 0.7, 0.5, 0xc4c1b8);
            }
        }
    }
}

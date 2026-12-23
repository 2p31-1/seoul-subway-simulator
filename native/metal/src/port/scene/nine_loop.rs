//! src/scene/nine-loop.ts
//!
//! Sinnonhyeon and VHS Medical Center: two through tracks between a side
//! platform and an island whose outer face serves a third track, on the side
//! of the trains to Gaehwa. OSM ways around stop_positions 925 and 938, the
//! signature PRRPS / PLXPL in the track diagrams, photos 28940 and 39124.
//! The island width is an estimate from the photographs.
use super::geometry::{Batch, P, Sweep};
use super::open_station::Apron;
use super::way::rails;
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::clamp;
use crate::material::Mat;

pub struct LoopPlan {
    pub aprons: Vec<Apron>,
    pub wall: f64,
    pub far_wall: f64,
    /// Axis of the third road in the local track frame.
    road: f64,
}

const ISLAND: f64 = 9.;
const OPEN: f64 = 2.48;
/// Local track frame: the player's road at zero, the other one at `gap`.
pub fn loop_plan(c: &Course, st: &Platform, gap: f64) -> Option<LoopPlan> {
    if !c.line.code.starts_with("K9") || !matches!(&*st.stop.code, "925" | "938") {
        return None;
    }
    let e = st.edge;
    let side = clamp(js::or(st.width.unwrap_or(0.), 5.3), 4.1, 7.7);
    let reach = e + ISLAND + e;
    let apron = |left, right, fence| Apron { left, right, fence };
    Some(if c.dir < 0. {
        LoopPlan {
            aprons: vec![apron(-e - ISLAND, -e, 0.), apron(gap + e, gap + e + side, 1.)],
            wall: -reach - OPEN,
            far_wall: gap + e + side,
            road: -reach,
        }
    } else {
        LoopPlan {
            aprons: vec![apron(-e - side, -e, -1.), apron(gap + e, gap + e + ISLAND, 0.)],
            wall: -e - side,
            far_wall: gap + reach + OPEN,
            road: gap + reach,
        }
    })
}

/// The third road runs through the station and a short way into its own
/// tunnel. The turnouts beyond are not modelled; the bore ends in the dark.
pub fn loop_road(b: &Batch, plan: &LoopPlan, a: f64, z: f64, roof: f64) {
    let axis = |_: f64| plan.road;
    let along = || Sweep { shift: Some(&axis), ..Sweep::default() };
    rails(b, a, z, true, 0, Some(&axis));
    for (start, end, far) in [(a - 46., a, a - 46.), (z, z + 46., z + 46.)] {
        // Plain rails without the hangers, which are cut to the main bores.
        for x in [-0.75, 0.75] {
            let foot = [P(x - 0.06, -0.15), P(x - 0.03, -0.013), P(x + 0.03, -0.013), P(x + 0.06, -0.15)];
            b.sweep_with(Mat::GRIME, start, end, &foot, 0x724c36, 0.65, 2.2, along());
            let head = [P(x - 0.033, -0.013), P(x - 0.03, 0.), P(x + 0.03, 0.), P(x + 0.033, -0.013)];
            b.sweep_with(Mat::CHROME, start, end, &head, 0xd7c9b5, 1., 2., along());
        }
        let mouth = if far == start { end } else { start };
        let bore = [P(-OPEN, -0.41), P(-OPEN, 5.1), P(OPEN, 5.1), P(OPEN, -0.41)];
        let fade = |d: f64, _: f64, _: f64| 0.5 * (1. - 0.8 * js::abs(d - mouth) / 46.);
        b.sweep_with(Mat::CEMENT, start, end, &bore, 0x8d8a83, 4.8, 1.5, Sweep { lum: Some(&fade), ..along() });
        b.sweep_with(Mat::BED, start, end, &[P(-OPEN, -0.4), P(OPEN, -0.4)], 0x454648, 3., 1.5, along());
        let p = |x: f64, y: f64| b.coord(far, plan.road + x * if far == start { 1. } else { -1. }, y);
        b.quad(Mat::RUBBER, p(-OPEN, -0.41), p(OPEN, -0.41), p(OPEN, 5.1), p(-OPEN, 5.1), 0x0b0c0d, 1.);
        // Head wall above the portal, up to the slab of the track box.
        if roof > 5.1 {
            b.box_(Mat::CEMENT, mouth, plan.road, (roof + 5.1) / 2., 2. * OPEN, roof - 5.1, 0.24, 0x878580);
        }
    }
}

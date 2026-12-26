//! The green plate girders of the bridge between Daerim and Sindorim, where Line 2
//! leaves the bank of Dorimcheon (8NF0WlOcXkQ 4614 s, #54371). The deck lies between
//! them: a broad dark flange runs a little below the eye of a standing passenger, over
//! a green web with triangular brackets on the side of the track and a thin stiffener
//! between each two. The height was read against the wall before the bridge and the pitch
//! against its posts, so both are estimates. The far girder is taken to be the same.
use super::super::form::{Form, GLOSSY, Made};
use super::railing_parts::{POSTS, steps, within};
use super::track::along_track;
use super::*;
use crate::material::Mat;
use crate::scene::geometry::{P, Sweep};
use crate::scene::rail_signals::places::mast;
use crate::scene::turnout::Axis;
use crate::scene::verge::Barrier;
use std::sync::{Arc, LazyLock};

const WEB: u32 = 0x2e6457;
const BRACKET: u32 = 0x3d7668;
const FLANGE: u32 = 0x55666c;
/// Half the width of the girder, just outside of the kerb that `verge.rs` lays under it.
const HALF: f64 = 0.19;
const WIDE: f64 = 0.28;
/// Below and above the rail.
const BOTTOM: f64 = -1.6;
const DECK: f64 = -0.5;
const UNDER: f64 = 2.03;
const TOP: f64 = 2.15;
const PITCH: f64 = 2.5;
/// Height on a bracket and how far it reaches from the web towards the track.
const SHAPE: [[f64; 2]; 3] = [[DECK, 0.5], [1., 0.5], [UNDER, 0.09]];
const THICK: f64 = 0.03;

/// X runs along the track and +Z looks at it. p is on the web at the height of the rail.
fn bracket() -> Arc<Made> {
    static MADE: LazyLock<Arc<Made>> = LazyLock::new(|| {
        let mut f = Form::default();
        let ring = |&[y, out]: &[f64; 2]| [(1., 1.), (1., 0.), (-1., 0.), (-1., 1.)].map(|(s, t)| [s * THICK / 2., y, t * out]).to_vec();
        f.loft(GLOSSY, BRACKET, &SHAPE.iter().map(ring).collect::<Vec<_>>(), [true; 2]);
        Arc::new(f.done())
    });
    MADE.clone()
}
/// One girder on the line `x` of the wall, between `run.a` and `run.z`.
pub(super) fn plate_girder(b: &Batch, run: &Barrier, side: f64, x: Axis) {
    let &Barrier { first, last, a, z, .. } = run;
    let c = &*b.course;
    let along = || Sweep { shift: Some(x), ..Sweep::default() };
    b.sweep_with(Mat::PAINT, a, z, &[P(-HALF, BOTTOM), P(-HALF, UNDER), P(HALF, UNDER), P(HALF, BOTTOM)], WEB, 2., 2.5, along());
    let flange = [P(-WIDE, UNDER), P(-WIDE, TOP), P(WIDE, TOP), P(WIDE, UNDER), P(-WIDE, UNDER)];
    b.sweep_with(Mat::PAINT, a, z, &flange, FLANGE, 2., 2.5, along());
    for (end, here) in [(first, a <= first), (last, z >= last)] {
        if here {
            b.box_(Mat::PAINT, end, x(end), (BOTTOM + TOP) / 2., 2. * WIDE, TOP - BOTTOM, 0.04, WEB);
        }
    }
    let face = |d: f64| x(d) - side * HALF;
    within(b, [a, z], x, POSTS, |b| {
        for d in steps(c, a, z, PITCH) {
            // The masts stand on the track side of the girder.
            if !mast(c, d) {
                let turned = if side * c.layout_sign(d) > 0. { js::PI } else { 0. };
                bracket().set(b, &along_track(b, d, face(d), 0., turned));
            }
            let mid = d + PITCH / 2.;
            if mid < z {
                b.box_(Mat::PAINT, mid, face(mid) - side * 0.04, (DECK + UNDER) / 2., 0.08, UNDER - DECK, 0.02, WEB);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::super::form::volume;
    use super::*;
    use crate::course::Course;
    use crate::material::Surfaces;
    use crate::model::Shape;
    use crate::scene::rail_signals::places::rails;
    use crate::scene::verge::{barrier, barriers};
    use crate::scene::way::outer_axis;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use crate::seoul::noise_metro::SEEN;

    /// Trains of both directions cross the road beside the stream between two girders
    /// that keep clear of them, and their brackets look at the track.
    #[test]
    fn girders_stand_on_both_sides_of_one_bridge() {
        // Where the map has the line over the middle of the road.
        const ROAD: [f64; 2] = [-7463., 7560.];
        assert!(volume(&bracket()) > 0. && bracket().triangles() < 40);
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        SEEN.set(Some(true));
        for dir in [1.0_f64, -1.0_f64] {
            let (plan, tracks) = departure(&data, "K2", 0, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let runs: Vec<Barrier> = barriers(&c, 0., c.length).into_iter().filter(|r| r.style == "plateGirder").collect();
            assert_eq!(runs.len(), 1, "{dir} {runs:?}");
            let run = runs[0];
            let (long, mid) = (run.last - run.first, c.frame((run.first + run.last) / 2.));
            let off: f64 = (mid.x - ROAD[0]).hypot(mid.z - ROAD[1]);
            println!("{dir}: {long:.1} m, {off:.1} m from the road");
            if run.side != 0. || !(60.0_f64..120.0_f64).contains(&long) || off > 25. || c.tunnel(run.first) || c.tunnel(run.last) {
                wrong.push(format!("{dir}: {run:?}, {off:.1}"));
            }
            for side in [-1.0_f64, 1.0_f64] {
                let b = Batch::new(&c, &kit, "");
                barrier(&b, &run, side, &|d| outer_axis(&c, d, side), None);
                let draws = b.finish().draws;
                let all: Vec<_> = draws.iter().filter(|r| matches!(&r.shape, Shape::Standard(s) if bracket().has(s))).flat_map(|r| &r.instances).collect();
                if (all.len() as f64) < 0.6 * long / PITCH || all.len() as f64 > long / PITCH + 1. {
                    wrong.push(format!("{dir} {side}: {} brackets", all.len()));
                }
                let reach = bracket().bounds()[1][2];
                for i in all {
                    let [foot, front] = [3, 2].map(|k| [0, 2].map(|m| f64::from(i.columns[k][m])));
                    let near = |p: [f64; 2]| {
                        js::upto(run.first - 5., run.last + 5., 0.5)
                            .flat_map(|d| rails(&c, d).into_iter().map(move |x| (d, x)))
                            .map(|(d, x)| {
                                let q = b_coord(&c, d, x);
                                (q[0] - p[0]).hypot(q[1] - p[1])
                            })
                            .fold(f64::INFINITY, f64::min)
                    };
                    let tip = near([foot[0] + front[0] * reach, foot[1] + front[1] * reach]);
                    if tip <= 2.35 || tip >= near(foot) {
                        wrong.push(format!("{dir} {side}: {tip:.2} m from a track"));
                    }
                }
            }
        }
        SEEN.set(None);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    fn b_coord(c: &Course, d: f64, x: f64) -> [f64; 2] {
        let p = c.place(d, x * c.layout_sign(d), 0.);
        [p.x, p.z]
    }
}

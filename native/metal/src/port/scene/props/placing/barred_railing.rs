//! The railing of the Gyeongchun viaducts between Sinnae and the one before Pyeongnae
//! Hopyeong: two tubes over a row of upright bars, grey green, on both sides, after the
//! film xd6NO3G6Lh8 at 2109-2118, 2145, 2208, 2220, 2250-2256, 2283-2289, 2412-2424, 2460,
//! 2505 and 2664-2676 s. Farther out the line has three tubes. All sizes and the far
//! end are estimates from those frames.
use super::super::form::{Form, GLOSSY, Made};
use super::railing_parts::{POSTS, THIN, steps, tube, within};
use super::track::along_track;
use super::*;
use crate::course::Course;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::Sweep;
use crate::scene::turnout::Axis;
use std::sync::{Arc, LazyLock};

const GREEN: u32 = 0x93a59e;
/// From the outermost track, over the kerb of these decks.
const LINE: f64 = 2.64;
/// Height above the rail and radius of the tubes. The last carries the feet of the bars.
const TUBES: [[f64; 2]; 3] = [[1.17, 0.035], [0.97, 0.022], [0.32, 0.015]];
const PITCH: f64 = 2.;
const UPRIGHTS: usize = 13;
/// It ends this many metres past Geumgok.
const END: f64 = 3010.;

/// Both ends in the course.
fn ends(c: &Course) -> Option<[f64; 2]> {
    let at = |name: &str| c.stations.iter().find(|s| matches!(&*c.line.code, "Kf" | "KfG") && s.stop.name == name).map(|s| s.d);
    let (p, q) = (at("신내")?, at("금곡")? + c.dir * END);
    Some([js::min(p, q), js::max(p, q)])
}
pub(super) fn seen(c: &Course, d: f64) -> bool {
    ends(c).is_some_and(|[a, z]| a < d && d < z)
}
/// The bars of one bay. X runs along the track, p is on the line of the tubes at the
/// height of the rail.
fn bay() -> Arc<Made> {
    static MADE: LazyLock<Arc<Made>> = LazyLock::new(|| {
        let mut f = Form::default();
        for i in 1..UPRIGHTS {
            let x = PITCH * (i as f64 / UPRIGHTS as f64 - 0.5);
            f.rod(GLOSSY, GREEN, [x, 0.32, 0.], [x, 0.97, 0.], 0.011, 4);
        }
        Arc::new(f.done())
    });
    MADE.clone()
}

/// Parts of a bare edge, cut where this railing ends.
pub(crate) fn barred_parts(c: &Course, edge: [f64; 2]) -> Vec<[f64; 2]> {
    if WEB_LOOK { vec![edge] } else { parts(c, edge) }
}
pub(super) fn parts(c: &Course, [a, z]: [f64; 2]) -> Vec<[f64; 2]> {
    let mut out = vec![];
    let mut from = a;
    for at in ends(c).into_iter().flatten().filter(|at| a < *at && *at < z) {
        out.push([from, at]);
        from = at;
    }
    out.push([from, z]);
    out
}
/// The railing over the kerb between `a` and `z`. False where the caller has to draw its own.
pub(crate) fn barred_railing(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) -> bool {
    if WEB_LOOK || !seen(&b.course, (a + z) / 2.) {
        return false;
    }
    bars(b, a, z, side, &|d| x0(d) + side * LINE);
    true
}
/// The same on any line.
pub(super) fn bars(b: &Batch, a: f64, z: f64, side: f64, line: Axis) {
    let c = &*b.course;
    let rail = |b: &Batch, [y, r]: [f64; 2]| {
        b.sweep_with(Mat::PAINT, a, z, &tube(0., y, side, r), GREEN, 2., 2.5, Sweep { shift: Some(line), ..Sweep::default() });
    };
    rail(b, TUBES[0]);
    rail(b, TUBES[1]);
    within(b, [a, z], line, POSTS, |b| {
        for d in steps(c, a, z, PITCH) {
            b.box_(Mat::PAINT, d, line(d), 0.58, 0.05, 1.16, 0.05, GREEN);
        }
    });
    within(b, [a, z], line, THIN, |b| {
        rail(b, TUBES[2]);
        for d in steps(c, a, z, PITCH) {
            let d = d + PITCH / 2.;
            bay().set(b, &along_track(b, d, line(d), 0., 0.));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::rail_ground::rail_decks;
    use crate::scene::rail_signals::places::rails;
    use crate::scene::verge::bare_edges;
    use crate::scene::way::outer_axis;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// Both sides of the viaducts from Sinnae on have the bars, at the same places for
    /// both directions and clear of every train.
    #[test]
    fn upright_bars_from_sinnae_to_pyeongnae_hopyeong() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let rows = [1., -1.].map(|dir| {
            let start = if dir > 0. { 0 } else { data.route("Kf").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kf", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            // Trains back see the scenery of the reference course.
            let c = c.track.lane.as_ref().map_or(c.clone(), |lane| lane.course.clone());
            let (mut all, mut long) = (vec![], [0.; 2]);
            for deck in rail_decks(&c).iter() {
                for side in [-1., 1.] {
                    let outer = |d: f64| outer_axis(&c, d, side);
                    let edges = bare_edges(&c, deck.a, deck.z, side).into_iter().flat_map(|e| parts(&c, e));
                    for [a, z] in edges.filter(|[a, z]| seen(&c, (a + z) / 2.)) {
                        long[usize::from(side > 0.)] += z - a;
                        let b = Batch::new(&c, &kit, "");
                        bars(&b, a, z, side, &|d| outer(d) + side * LINE);
                        let draws = b.finish().draws;
                        let bays = draws.iter().filter(|r| matches!(&r.shape, crate::model::Shape::Standard(s) if bay().has(s)));
                        all.extend(bays.flat_map(|r| &r.instances).map(|i| [0, 2].map(|k| f64::from(i.columns[3][k]))));
                        for d in js::upto(a, z, 10.) {
                            let x = outer(d) + side * (LINE - 0.04);
                            let near = rails(&c, d).into_iter().map(|axis| (axis - x).abs()).fold(f64::INFINITY, f64::min);
                            assert!(near > 2.35, "{dir} {side} {d}: {near}");
                        }
                    }
                }
            }
            assert!(long.iter().all(|m| *m > 1000.), "{dir}: {long:?} m");
            all
        });
        let far = |p: &[f64; 2]| rows[1].iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, f64::min);
        let alone = rows[0].iter().filter(|p| far(p) > 0.5).count();
        println!("{} and {} bays, {alone} without a partner", rows[0].len(), rows[1].len());
        assert!(rows[0].len() > 1000 && alone * 30 < rows[0].len(), "{alone} of {}", rows[0].len());
    }
}

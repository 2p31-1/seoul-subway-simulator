//! The railing on one side of the viaduct before Pyeongnae Hopyeong, on the outer
//! side of the track to Seoul: two tubes over a row of upright bars, grey green,
//! after the film xd6NO3G6Lh8 at 2103-2118 s, best at 2109 and 2112 s. The other side
//! has the three tubes of the rest of the line. All sizes and the far end are
//! estimates from those frames.
use super::super::form::{Form, GLOSSY, Made};
use super::pale_kerb::right;
use super::track::along_track;
use super::*;
use crate::course::Course;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{P, Sweep};
use crate::scene::turnout::Axis;
use std::sync::{Arc, LazyLock};

const GREEN: u32 = 0x93a59e;
/// From the outermost track, over the kerb of these decks.
const LINE: f64 = 2.64;
const KERB: f64 = 0.1;
/// Height above the rail and radius of the tubes.
const TUBES: [[f64; 2]; 3] = [[1.17, 0.035], [0.97, 0.022], [0.32, 0.015]];
const PITCH: f64 = 2.;
const UPRIGHTS: usize = 13;
/// Metres from Geumgok. The bridge starts within them.
const STRETCH: [f64; 2] = [2800., 3010.];

/// The two ends of the stretch in the course.
fn ends(c: &Course) -> Option<[f64; 2]> {
    let st = c.stations.iter().find(|s| matches!(&*c.line.code, "Kf" | "KfG") && s.stop.name == "금곡")?;
    let [p, q] = STRETCH.map(|m| st.d + c.dir * m);
    Some([js::min(p, q), js::max(p, q)])
}
fn seen(c: &Course, d: f64, side: f64) -> bool {
    right(c, d, side) && ends(c).is_some_and(|[a, z]| a < d && d < z)
}
/// One bay: a post at its end and the bars up to the next. X runs along the track, p
/// is on the line of the tubes at the height of the rail.
fn bay() -> Arc<Made> {
    static MADE: LazyLock<Arc<Made>> = LazyLock::new(|| {
        let mut f = Form::default();
        f.block(GLOSSY, GREEN, [-PITCH / 2., (KERB + 1.16) / 2., 0.], [0.05, 1.16 - KERB, 0.05], 0.);
        for i in 1..UPRIGHTS {
            let x = PITCH * (i as f64 / UPRIGHTS as f64 - 0.5);
            f.rod(GLOSSY, GREEN, [x, 0.32, 0.], [x, 0.97, 0.], 0.011, 4);
        }
        Arc::new(f.done())
    });
    MADE.clone()
}

/// Parts of a bare edge, cut where this railing ends.
pub(crate) fn barred_parts(c: &Course, [a, z]: [f64; 2], side: f64) -> Vec<[f64; 2]> {
    if WEB_LOOK { vec![[a, z]] } else { parts(c, [a, z], side) }
}
fn parts(c: &Course, [a, z]: [f64; 2], side: f64) -> Vec<[f64; 2]> {
    let mut out = vec![];
    let mut from = a;
    if right(c, (a + z) / 2., side) {
        for at in ends(c).into_iter().flatten().filter(|at| a < *at && *at < z) {
            out.push([from, at]);
            from = at;
        }
    }
    out.push([from, z]);
    out
}
/// The railing over the kerb between `a` and `z`. False where the caller has to draw its own.
pub(crate) fn barred_railing(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) -> bool {
    if WEB_LOOK || !seen(&b.course, (a + z) / 2., side) {
        return false;
    }
    build(b, a, z, side, x0);
    true
}
fn build(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) {
    let x = side * LINE;
    for [y, r] in TUBES {
        let round = [P(x, y - r), P(x - side * r, y), P(x, y + r), P(x + side * r, y), P(x, y - r)];
        b.sweep_with(Mat::PAINT, a, z, &round, GREEN, 2., 2.5, Sweep { shift: Some(x0), ..Sweep::default() });
    }
    // Counted from Seoul, so that trains of both directions pass the same posts.
    let c = &*b.course;
    let from = if c.dir > 0. { 0. } else { c.length % PITCH };
    for i in js::range(js::ceil((a - from) / PITCH), js::ceil((z - from) / PITCH)) {
        let d = from + i * PITCH;
        let turned = if side * c.layout_sign(d) > 0. { js::PI } else { 0. };
        bay().set(b, &along_track(b, d, x0(d) + x, 0., turned));
    }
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

    /// One side of one viaduct has the bars, at the same places for both directions
    /// and clear of every train.
    #[test]
    fn upright_bars_follow_one_side_before_pyeongnae_hopyeong() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let rows = [1., -1.].map(|dir| {
            let start = if dir > 0. { 0 } else { data.route("Kf").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kf", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            // Trains back see the scenery of the reference course.
            let c = c.track.lane.as_ref().map_or(c.clone(), |lane| lane.course.clone());
            let (mut all, mut long) = (vec![], 0.);
            for deck in rail_decks(&c).iter() {
                for side in [-1., 1.] {
                    let outer = |d: f64| outer_axis(&c, d, side);
                    let edges = bare_edges(&c, deck.a, deck.z, side).into_iter().flat_map(|e| parts(&c, e, side));
                    for [a, z] in edges.filter(|[a, z]| seen(&c, (a + z) / 2., side)) {
                        assert!(right(&c, a, side));
                        long += z - a;
                        let b = Batch::new(&c, &kit, "");
                        build(&b, a, z, side, &outer);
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
            assert!((120. ..=210.).contains(&long), "{dir}: {long} m");
            all
        });
        let far = |p: &[f64; 2]| rows[1].iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, f64::min);
        let alone = rows[0].iter().filter(|p| far(p) > 0.5).count();
        println!("{} and {} bays, {alone} without a partner", rows[0].len(), rows[1].len());
        assert!(rows[0].len() > 55 && alone < 4, "{alone} of {}", rows[0].len());
    }
}

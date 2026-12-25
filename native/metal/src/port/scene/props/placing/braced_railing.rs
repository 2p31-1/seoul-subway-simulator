//! The railing of the Gyeonggang viaducts from Icheon to the fields past Bubal,
//! after the film y1SC3C0GhiI at 2136-2193, 2211, 2214, 2418-2427, 2451 and 2454 s.
//! One thick bar runs over five thin ones, with a flat slanted brace now and
//! then. The posts are thin on the side of the track to Yeoju and broad and pale on
//! the other, where frosted panes take the place of the bars for the first half
//! of the bridge at Icheon. The sizes, the distance between the braces, the way
//! they lean and where the panes end are estimates from those frames.
use super::super::form::{Form, GLOSSY, Made};
use super::pale_kerb::right;
use super::track::along_track;
use super::*;
use crate::course::Course;
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::geometry::{P, Sweep};
use crate::scene::turnout::Axis;
use std::sync::{Arc, LazyLock};

const PANE: Mat = mat("railing-pane");
const BLUE: u32 = 0x7b8795;
const PALE: u32 = 0xc9cac4;
/// From the outermost track to the bars, in the middle of the kerb.
const LINE: f64 = 2.63;
const KERB: f64 = 0.3;
/// Height above the rail and radius of each bar.
const BARS: [[f64; 2]; 6] = [[1.30, 0.034], [1.12, 0.011], [0.96, 0.011], [0.80, 0.011], [0.64, 0.011], [0.48, 0.011]];
const PITCH: f64 = 2.;
const BRACES: f64 = 10.;
/// Metres past Icheon: the start of its bridge, and where the panes end.
const START: f64 = 250.;
const PANES: f64 = 850.;
/// Metres past Bubal. The bridges beyond have other railings.
const END: f64 = 2200.;

/// The distance in the course some metres past a station, away from Seoul.
fn past(c: &Course, code: &str, metres: f64) -> Option<f64> {
    c.stations.iter().find(|s| s.stop.code == code).map(|s| s.d + c.dir * metres)
}
fn seen(c: &Course, d: f64) -> bool {
    let beyond = |code, metres| past(c, code, metres).is_some_and(|at| (d - at) * c.dir > 0.);
    c.line.code == "Kh" && beyond("K417", START) && !beyond("K418", END)
}
/// Whether the panes stand at `d`.
fn glazed(c: &Course, d: f64, side: f64) -> bool {
    right(c, d, side) && past(c, "K417", PANES).is_some_and(|at| (d - at) * c.dir < 0.)
}
/// Every `step` metres from `a` to `z`, counted from Seoul, so that trains of
/// both directions pass the same posts.
fn steps(c: &Course, a: f64, z: f64, step: f64) -> impl Iterator<Item = f64> {
    let from = if c.dir > 0. { 0. } else { c.length % step };
    js::range(js::ceil((a - from) / step), js::ceil((z - from) / step)).map(move |i| from + i * step)
}
/// X runs along the track and +Z looks at it. p is on the line of the bars at the
/// height of the rail.
fn brace() -> Arc<Made> {
    static MADE: LazyLock<Arc<Made>> = LazyLock::new(|| {
        let mut f = Form::default();
        f.slab(GLOSSY, 0xaab8c8, &[[-0.31, KERB - 0.02], [-0.19, KERB - 0.02], [0.31, 1.29], [0.19, 1.29]], 0.06, 0.02);
        Arc::new(f.done())
    });
    MADE.clone()
}

/// The railing over the kerb between `a` and `z`. False where the caller has to draw its own.
pub(crate) fn braced_railing(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) -> bool {
    if WEB_LOOK || !seen(&b.course, (a + z) / 2.) {
        return false;
    }
    build(b, a, z, side, x0);
    true
}
fn build(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) {
    let c = &*b.course;
    match past(c, "K417", PANES) {
        Some(at) if a < at && at < z => {
            stretch(b, a, at, side, x0);
            stretch(b, at, z, side, x0);
        }
        _ => stretch(b, a, z, side, x0),
    }
}
fn stretch(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) {
    let c = &*b.course;
    let mid = (a + z) / 2.;
    let x = side * LINE;
    let along = || Sweep { shift: Some(x0), ..Sweep::default() };
    let round = |y: f64, r: f64| [P(x, y - r), P(x - side * r, y), P(x, y + r), P(x + side * r, y), P(x, y - r)];
    let posts = |across: f64, long: f64, top: f64, color: u32| {
        for d in steps(c, a, z, PITCH) {
            b.box_(Mat::STEEL, d, x0(d) + x, (KERB + top) / 2., across, top - KERB, long, color);
        }
    };
    if glazed(c, mid, side) {
        if !b.kit.has(PANE) {
            let frosted =
                Material { opacity: 0.8, transparent: true, roughness: 0.7, metalness: 0., depth_write: false, ..Material::standard() };
            b.kit.set("railing-pane", frosted);
        }
        b.sweep_with(PANE, a, z, &[P(x, KERB), P(x, 1.2)], 0xb4bab9, 2.6, 2.5, along());
        b.sweep_with(Mat::PAINT, a, z, &round(1.21, 0.022), PALE, 2., 2.5, along());
        return posts(0.12, 0.18, 1.28, PALE);
    }
    for [y, r] in BARS {
        b.sweep_with(Mat::PAINT, a, z, &round(y, r), BLUE, 2., 2.5, along());
    }
    if right(c, mid, side) {
        posts(0.09, 0.16, 1.31, PALE);
    } else {
        posts(0.05, 0.06, 1.28, BLUE);
    }
    for d in steps(c, a, z, BRACES) {
        let turned = if side * c.layout_sign(d) > 0. { js::PI } else { 0. };
        brace().set(b, &along_track(b, d, x0(d) + x, 0., turned));
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::form::volume;
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::rail_ground::rail_decks;
    use crate::scene::rail_signals::places::rails;
    use crate::scene::verge::bare_edges;
    use crate::scene::way::outer_axis;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// Bars and braces on both sides of the bridges past Icheon and Bubal, panes on
    /// one side of the first, clear of every train and the same for both directions.
    #[test]
    fn panes_stand_on_one_side_past_icheon() {
        assert!(volume(&brace()) > 0.);
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let rows = [1., -1.].map(|dir| {
            let start = if dir > 0. { 0 } else { data.route("Kh").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kh", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let (mut posts, mut braces, mut panes) = (vec![], 0, 0.);
            for deck in rail_decks(&c).iter().filter(|s| seen(&c, (s.a + s.z) / 2.)) {
                for side in [-1., 1.] {
                    let outer = |d: f64| outer_axis(&c, d, side);
                    for [a, z] in bare_edges(&c, deck.a, deck.z, side).into_iter().filter(|[a, z]| z - a > 10.) {
                        let b = Batch::new(&c, &kit, "");
                        build(&b, a, z, side, &outer);
                        let draws = b.finish().draws;
                        for draw in &draws {
                            if draw.material == Mat::STEEL {
                                posts.extend(draw.instances.iter().map(|i| [0, 2].map(|k| f64::from(i.columns[3][k]))));
                            } else if matches!(&draw.shape, crate::model::Shape::Standard(s) if brace().has(s)) {
                                braces += draw.instances.len();
                            }
                        }
                        // The panes are on the right of a train to Yeoju, and nowhere past their end.
                        let glass = draws.iter().any(|r| r.material == PANE);
                        let long: f64 = js::range(a.ceil(), z).filter(|d| glazed(&c, *d, side)).count() as f64;
                        assert_eq!(glass, long > 0., "{dir} {side} {a} {z}");
                        assert!(!glass || side * dir * c.layout_sign(a) > 0.);
                        panes += long;
                        let reach = brace().bounds()[1][2].max(0.06);
                        for d in js::upto(a, z, 10.) {
                            let x = outer(d) + side * (LINE - reach);
                            let near = rails(&c, d).into_iter().map(|axis| (axis - x).abs()).fold(f64::INFINITY, f64::min);
                            assert!(near > 2.35, "{dir} {side} {d}: {near}");
                        }
                    }
                }
            }
            assert!((400. ..700.).contains(&panes), "{dir}: {panes} m of panes");
            assert!(braces > 200, "{dir}: {braces} braces");
            posts
        });
        let far = |p: &[f64; 2]| rows[1].iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, f64::min);
        // A stretch may end a post earlier the other way, so a few have no partner.
        let alone = rows[0].iter().filter(|p| far(p) > 0.5).count();
        println!("{} and {} posts, {alone} without a partner", rows[0].len(), rows[1].len());
        assert!(rows[0].len() > 1500 && alone * 50 < rows[0].len(), "{alone} of {}", rows[0].len());
    }
}

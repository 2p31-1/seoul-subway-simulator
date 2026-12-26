//! The parapet of the long viaduct of Line 4 between Banwol and Sangnoksu, on the
//! outer side of the track to Banwol: dark brown sheets about as high as a door
//! handle under one thin pale tube, after the film w82nya1_t0c at 114, 123, 129,
//! 132 and 138 s. The other side has the green net of the tables. All sizes and the
//! pitch of the posts are estimates from those frames.
use super::pale_kerb::right;
use super::railing_parts::{POSTS, within};
use super::*;
use crate::course::Course;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{P, Sweep};
use crate::scene::turnout::Axis;

const BROWN: u32 = 0x4b382f;
const PALE: u32 = 0xc6c2b0;
/// From the outermost track to the middle of the sheets. The slab ends at 2.74 m.
const LINE: f64 = 2.62;
const THICK: f64 = 0.04;
/// Below and above the rail: the slab, the top of the sheets and the tube.
const FOOT: f64 = -0.38;
const SHEET: f64 = 0.84;
const TUBE: f64 = 1.;
const RADIUS: f64 = 0.025;
const PITCH: f64 = 2.5;
/// Metres from Banwol that hold this viaduct and no other.
const STRETCH: std::ops::Range<f64> = 600. ..1400.;

pub(super) fn seen(c: &Course, d: f64, side: f64) -> bool {
    c.line.code == "K4" && right(c, d, side) && c.stations.iter().any(|s| s.stop.code == "447" && STRETCH.contains(&((d - s.d) * c.dir)))
}
/// The parapet between `a` and `z`. False where the caller has to draw its own.
pub(crate) fn brown_railing(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) -> bool {
    if WEB_LOOK || !seen(&b.course, (a + z) / 2., side) {
        return false;
    }
    build(b, a, z, side, x0);
    true
}
fn build(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) {
    let along = || Sweep { shift: Some(x0), ..Sweep::default() };
    let x = side * LINE;
    let (near, far) = (x - side * THICK / 2., x + side * THICK / 2.);
    b.sweep_with(Mat::PAINT, a, z, &[P(near, FOOT), P(near, SHEET), P(far, SHEET), P(far, FOOT)], BROWN, 2., 2.5, along());
    let round = [P(x, TUBE - RADIUS), P(x - side * RADIUS, TUBE), P(x, TUBE + RADIUS), P(x + side * RADIUS, TUBE), P(x, TUBE - RADIUS)];
    b.sweep_with(Mat::PAINT, a, z, &round, PALE, 2., 2.5, along());
    // Counted from one end, so that trains of both directions pass the same posts.
    let c = &*b.course;
    let from = if c.dir > 0. { 0. } else { c.length % PITCH };
    within(b, [a, z], &|d| x0(d) + x, POSTS, |b| {
        for i in js::range(js::ceil((a - from) / PITCH), js::ceil((z - from) / PITCH)) {
            let d = from + i * PITCH;
            b.box_(Mat::BASE, d, x0(d) + x, (FOOT + TUBE) / 2., 0.06, TUBE - FOOT, 0.06, 0x57463c);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::shared_ground::courses;
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::rail_ground::rail_decks;
    use crate::scene::rail_signals::places::rails;
    use crate::scene::verge::bare_edges;
    use crate::scene::way::outer_axis;
    use crate::seoul::city;
    use crate::seoul::network::Database;

    /// One side of one viaduct has it, clear of every train. Where both directions
    /// have one map, they pass the same posts.
    #[test]
    fn posts_follow_one_side_of_one_viaduct() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let mut wrong = vec![];
        let [there, back] = [1., -1.].map(|dir| courses(&data, "K4", dir));
        for pair in there.iter().zip(&back) {
            let shared = pair.0.line.shared;
            let rows = [pair.0, pair.1].map(|c| {
                let (mut all, mut decks) = (vec![], 0_i32);
                for deck in rail_decks(c).iter() {
                    let mut sides = 0_i32;
                    for side in [-1., 1.].into_iter().filter(|side| seen(c, (deck.a + deck.z) / 2., *side)) {
                        sides += 1;
                        let outer = |d: f64| outer_axis(c, d, side);
                        for [a, z] in bare_edges(c, deck.a, deck.z, side) {
                            let b = Batch::new(c, &kit, "");
                            build(&b, a, z, side, &outer);
                            let draws = b.finish().draws;
                            let posts: Vec<_> = draws.iter().filter(|r| r.material == Mat::BASE).flat_map(|r| &r.instances).collect();
                            if (posts.len() as f64 - (z - a) / PITCH).abs() > 1. {
                                wrong.push(format!("{} shared {shared} {a:.1} to {z:.1}: {} posts", c.dir, posts.len()));
                            }
                            all.extend(posts.iter().map(|i| [0, 2].map(|k| f64::from(i.columns[3][k]))));
                            for d in js::upto(a, z, 10.) {
                                let x = outer(d) + side * (LINE - 0.03);
                                let near = rails(c, d).into_iter().map(|axis| (axis - x).abs()).fold(f64::INFINITY, f64::min);
                                if near <= 2.35 {
                                    wrong.push(format!("{} shared {shared} {side} {d:.1}: {near:.2} m from a track", c.dir));
                                }
                            }
                        }
                    }
                    decks += sides;
                    if sides > 1 {
                        wrong.push(format!("{} shared {shared}: both sides at {:.1}", c.dir, deck.a));
                    }
                }
                if decks != 1 {
                    wrong.push(format!("{} shared {shared}: {decks} viaducts", c.dir));
                }
                all
            });
            let far = |p: &[f64; 2]| rows[1].iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, f64::min);
            let alone = rows[0].iter().filter(|p| far(p) > 0.5).count();
            println!("shared {shared}: {} and {} posts, {alone} without a partner", rows[0].len(), rows[1].len());
            // Without the shared map the rails themselves differ between the directions.
            if rows[0].len() <= 200 || shared && alone >= 6 {
                wrong.push(format!("shared {shared}: {alone} of {} without a partner", rows[0].len()));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}

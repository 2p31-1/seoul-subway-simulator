//! Where the things of `yard_kr` stand: the clearance mark behind a turnout,
//! the lamp mast of a yard and the heap at the end of a siding.
use super::super::yard_kr::{FOOT, MARK, Yard, mesh};
use super::*;
use crate::geom::Matrix4;
use crate::model::Range;
use crate::scene::rail_ground::{Axis, rail_decks};
use crate::scene::rail_signals::places::rails;
use crate::scene::stations::neighbour::neighbour_roads;
use crate::scene::turnout::platform_reach;
use crate::scene::verge::verge_land;

/// What stands higher than the rail comes no nearer to any track centre, as in
/// `track.rs`.
const GAUGE: f64 = 2.35;
/// Between the two roads at a clearance mark. On the railway they are about
/// 4 m apart there, an estimate from photographs. The mark lies below the rail,
/// outside the space of the trains, so `GAUGE` does not bind it. What does is
/// its meaning: cars 3.12 m wide pass each other from 3.55 m on, with 0.1 m of
/// overhang each in the curve of a turnout.
const APART: f64 = 4.;
/// From any track centre to the edge of the mark, clear of a car body (1.56 m)
/// and of the sleepers (1.24 m).
const BESIDE: f64 = APART / 2. - MARK;
/// Top of the stones between two roads, below the rail.
const STONES: f64 = -0.46;

/// Whether everything on rails passes a thing at `x`, `half` its width.
fn passes(b: &Batch, d: f64, x: f64, half: f64) -> bool {
    clear(b, d, x, GAUGE + half)
}
/// Whether no track centre is nearer to `x` than `room`.
fn clear(b: &Batch, d: f64, x: f64, room: f64) -> bool {
    let c = &*b.course;
    // The bound itself is allowed.
    let near = |axis: f64| js::abs(axis - x) < room - 1e-6;
    !rails(c, d).into_iter().any(near) && !neighbour_roads(c, d - 0.1, d + 0.1).iter().any(|r| near(r.axis(c, d)))
}

/// The first place from `start` to `end` where two roads leave room for the
/// mark between them. `delta` is the distance of the branch from the main.
fn parting(start: f64, end: f64, delta: impl Fn(f64) -> f64) -> Option<f64> {
    const STEP: f64 = 0.5;
    let (way, count) = (js::sign(end - start), (js::abs(end - start) / STEP) as usize);
    (0..=count).map(|i| start + way * i as f64 * STEP).find(|d| js::abs(delta(*d)) >= APART)
}

/// The mark between the two roads of a turnout, where they are `APART`. False
/// if they do not part that far before `end`: the caller has to follow both
/// roads to there, and only as far as both are known. That every turnout in
/// the open has one is an estimate from four stations.
pub(crate) fn clearance(b: &Batch, start: f64, end: f64, main: Axis, branch: Axis) -> bool {
    #[cfg(test)]
    if super::super::BARE.get() {
        return false;
    }
    let c = &*b.course;
    let Some(d) = parting(start, end, |d| branch(d) - main(d)) else { return false };
    let x = (main(d) + branch(d)) / 2.;
    let st = c.nearest(d);
    let platform = js::abs(d - st.d) < platform_reach(c, st, d - st.d) + 6.;
    if c.tunnel(d) || platform || rail_decks(c).iter().any(|s| d > s.a - 3. && d < s.z + 3.) || !clear(b, d, x, BESIDE + MARK) {
        return false;
    }
    let p = b.coord(d, x, STONES);
    if b.streets.as_ref().is_some_and(|on| on(p.x, p.z, 0.6)) {
        return false;
    }
    banded(b, p, Yard::ClearanceMark, b.frame(d).yaw, 250.);
    true
}

/// Stations where a mast with a ring of lamps was seen beside the tracks.
/// Where it stands there is an estimate.
const LIT: [&str; 4] = ["오류동", "디지털미디어시티", "도라산", "천안"];
/// From the outermost track to the middle of the mast, between the trough
/// and the wall of the electrical room.
const OUT: f64 = 6.5;

/// The mast of a yard, beyond the end of the platforms on one `side`.
pub(crate) fn mast(b: &Batch, a: f64, z: f64, side: f64, outer: Axis) {
    #[cfg(test)]
    if super::super::BARE.get() {
        return;
    }
    let c = &*b.course;
    let st = c.nearest((a + z) / 2.);
    // The airport line passes the yard of Digital Media City and has none itself.
    if c.line.code == "Ke" || !LIT.contains(&&*st.stop.name) {
        return;
    }
    let way = if (a + z) / 2. < st.d { -1. } else { 1. };
    // The room stands at whole steps of 12 m from 25 m on, the mast between.
    let from = platform_reach(c, st, way) + 19.;
    if js::abs((a + z) / 2. - st.d) > from + 84. + (z - a) {
        return;
    }
    for i in 0..8 {
        let d = st.d + way * (from + i as f64 * 12.);
        let Some(site) = mast_site(b, d, outer(d) + side * OUT) else { continue };
        // Every chunk looks along the same places and only one builds it.
        if d >= a && d < z {
            banded(b, site, Yard::RingMast, b.frame(d).yaw, 1500.);
        }
        return;
    }
}
fn mast_site(b: &Batch, d: f64, x: f64) -> Option<Vector3> {
    let c = &*b.course;
    if c.tunnel(d) || rail_decks(c).iter().any(|s| d > s.a - 6. && d < s.z + 6.) || !passes(b, d, x, FOOT) {
        return None;
    }
    let land = verge_land(c)?;
    let ground = land.ground.as_ref()?;
    let p = b.coord(d, x, 0.);
    let taken = !(land.planting_clear)(p.x, p.z, 1.)
        || land.street.as_ref().is_some_and(|on| on(p.x, p.z))
        || land.yard.as_ref().is_some_and(|on| on(p.x, p.z))
        || land.water.as_ref().is_some_and(|on| on(p.x, p.z))
        || land.roof_at.as_ref().is_some_and(|at| at(p.x, p.z) != f64::NEG_INFINITY)
        || b.streets.as_ref().is_some_and(|on| on(p.x, p.z, 1.));
    let y = ground(p.x, p.z);
    (!taken && js::abs(y - p.y) < 1.5).then(|| v3(p.x, y, p.z))
}

/// The heap at the end of a siding. `p` is on the rail head where its toe
/// begins and `yaw` looks at the train, as for `siding_stop`.
pub(crate) fn heap_stop(b: &Batch, p: Vector3, yaw: f64) {
    #[cfg(test)]
    if super::super::BARE.get() {
        return;
    }
    banded(b, p, Yard::BallastStop, yaw, 900.);
}

/// The full model nearby and the plain one from there to `reach`.
fn banded(b: &Batch, p: Vector3, kind: Yard, yaw: f64, reach: f64) {
    let mut pose = Matrix4::new();
    pose.make_rotation_y(yaw).set_position(p.x, p.y, p.z);
    for (lod, near, far) in [(Lod::Near, 0., 40.), (Lod::Mid, 40., reach)] {
        let part = Batch::new(&b.course, &b.kit, "Yard equipment");
        mesh(kind, lod).set(&part, &pose);
        let mut model = part.finish();
        for draw in &mut model.draws {
            draw.range = Some(Range { center: p, near, far, hysteresis: 0. });
        }
        b.append(model);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::yard_kr::{HEAP, MARK_TOP};
    use super::*;
    use crate::scene::storefronts::testing::batch;

    /// Between the roads, clear of the cars on both, whichever way the turnout lies.
    #[test]
    fn the_mark_waits_for_room_on_both_sides() {
        assert!(BESIDE > 1.56 + 0.2);
        for (start, end) in [(100., 240.), (240., 100.)] {
            for sign in [-1., 1.] {
                let delta = |d: f64| sign * 9. * js::abs(d - start) / 140.;
                let d = parting(start, end, delta).unwrap();
                assert!(js::abs(delta(d)) / 2. - MARK >= BESIDE - 1e-9);
                assert!(js::abs(delta(d)) < APART + 0.05, "{d}");
            }
        }
    }
    /// Parallel roads 4.3 m apart have room, those that stay nearer have none.
    #[test]
    fn the_mark_needs_roads_that_part_far_enough() {
        assert_eq!(parting(0., 60., |d| 4.3 * d / 60.), Some(56.));
        assert_eq!(parting(0., 60., |d| 3.9 * d / 60.), None);
    }
    #[test]
    fn the_mark_stays_below_the_rail() {
        assert!(STONES + MARK_TOP < 0.);
    }
    /// The next road of a yard lies 4 m away.
    #[test]
    fn the_heap_leaves_the_next_road_free() {
        assert!(4. - HEAP >= GAUGE - 1e-9);
    }
    #[test]
    fn things_come_in_two_bands() {
        let b = batch();
        heap_stop(&b, v3(5., 1., 7.), 0.4);
        let draws = b.finish().draws;
        assert!(!draws.is_empty());
        assert!(draws.iter().all(|d| d.range.as_ref().is_some_and(|r| r.near == 0. || r.near == 40.)));
    }
}

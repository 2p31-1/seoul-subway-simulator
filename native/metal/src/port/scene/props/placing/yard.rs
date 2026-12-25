//! Where the things of `yard_kr` stand: the clearance mark behind a turnout,
//! the lamp mast of a yard and the heap at the end of a siding.
#[cfg(test)]
use super::super::yard_kr::FOOT;
use super::super::yard_kr::{MARK, Yard, mesh};
use super::*;
use crate::geom::Matrix4;
use crate::model::Range;
use crate::scene::lane_station::drawn_reach;
use crate::scene::rail_ground::{Axis, rail_decks};
use crate::scene::rail_signals::places::rails;
use crate::scene::stations::neighbour::neighbour_roads;
use crate::scene::verge::verge_land;

/// What stands higher than the rail comes no nearer to any track centre, as in
/// `track.rs`.
#[cfg(test)]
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
/// the open has one is an estimate from four stations. Nothing calls it yet.
#[allow(dead_code)]
pub(crate) fn clearance(b: &Batch, start: f64, end: f64, main: Axis, branch: Axis) -> bool {
    #[cfg(test)]
    if super::super::BARE.get() {
        return false;
    }
    let c = &*b.course;
    let Some(d) = parting(start, end, |d| branch(d) - main(d)) else { return false };
    let x = (main(d) + branch(d)) / 2.;
    let st = c.nearest(d);
    let platform = js::abs(d - st.d) < drawn_reach(c, st, d - st.d) + 6.;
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

const CHUNCHEON: &[[f64; 2]] = &[[65190.4, -35099.]];
/// Masts with a ring of lamps, by line and station, on the map: x and z of the
/// middle of each. Read from one photograph each, so they are estimates to some
/// 15 m along the line. Across it they stand in the gap between two sidings of
/// the map that fits the picture.
///
/// 27024: behind the canopy, some 50 m before a camera that looks to Susaek, 26 m
/// or more to its left. The next gap wide enough is 42 m from the middle.
/// 26884: some 100 and 220 m past the camera and 30 m to the right, over the
/// trees. The roads bend away to the left there, as they do past the end of the line.
/// 26867: some 110 to 165 m before the end of a platform of the Gyeongbu line,
/// 24 m to the right, among the sidings.
/// 60773: some 120 m before a train that has left Chuncheon, 10 m to its left, on
/// the grass between the main line and the sidings. 26915 shows it from the
/// platform.
///
/// The mast of Oryu-dong is in `oryu_yard.rs`.
pub(super) const LIT: [(&str, &str, &[[f64; 2]]); 5] = [
    ("Kc", "디지털미디어시티", &[[-6967.2, -1298.8]]),
    ("KcD", "도라산", &[[-23885.3, -37053.9], [-23975.4, -37127.0]]),
    ("K1S", "천안", &[[14889.7, 84118.7]]),
    ("Kf", "춘천", CHUNCHEON),
    ("KfG", "춘천", CHUNCHEON),
];
/// The section that builds them holds this place, in metres before the middle of
/// the platforms. Dorasan ends there, and its masts stand beyond.
pub(super) const HOLD: f64 = 50.;

/// The masts of a yard. They stand on the land, which lies some 2 m below the
/// rails beside the line and farther below on a bank.
pub(crate) fn ring_masts(b: &Batch, a: f64, z: f64) {
    #[cfg(test)]
    if super::super::BARE.get() {
        return;
    }
    let c = &*b.course;
    let Some((_, name, places)) = LIT.iter().find(|row| row.0 == c.line.code) else { return };
    let Some(st) = c.stations.iter().find(|st| &*st.stop.name == *name) else { return };
    let d = st.d - c.dir * HOLD;
    if d < a || d >= z {
        return;
    }
    let Some(land) = verge_land(c) else { return };
    let Some(ground) = &land.ground else { return };
    for &[x, z] in *places {
        banded(b, v3(x, ground(x, z), z), Yard::RingMast, b.frame(d).yaw, 1500.);
    }
}
/// What is in the way of a mast there.
#[cfg(test)]
pub(super) fn blocked(c: &crate::course::Course, [x, z]: [f64; 2], near: f64) -> Vec<String> {
    let Some(land) = verge_land(c) else { return vec!["no land".into()] };
    let on = |test: &Option<Box<dyn Fn(f64, f64) -> bool + Send + Sync>>| test.as_ref().is_some_and(|on| on(x, z));
    let mut out = vec![];
    for (bad, why) in [
        (!(land.planting_clear)(x, z, 1.), "a road, a side track, water or an entrance"),
        (on(&land.street), "a street"),
        (on(&land.yard), "a side track"),
        (on(&land.water), "water"),
        (land.roof_at.as_ref().is_some_and(|at| at(x, z) != f64::NEG_INFINITY), "a building"),
    ] {
        if bad {
            out.push(why.to_string());
        }
    }
    // The tracks that the line lays itself, as far as it goes.
    let mut d = near;
    for _ in 0..4 {
        let p = c.frame(d);
        d = (d + (x - p.x) * p.dx + (z - p.z) * p.dz).clamp(0., c.length - 0.2);
    }
    let p = c.frame(d);
    let at = ((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d);
    let mut axes = rails(c, d);
    axes.extend(neighbour_roads(c, d - 0.1, d + 0.1).iter().map(|r| r.axis(c, d)));
    let room = axes.iter().map(|axis| js::abs(axis - at)).fold(f64::INFINITY, js::min);
    if room < GAUGE + FOOT {
        out.push(format!("a track {room:.2} m from the middle"));
    }
    if rail_decks(c).iter().any(|s| d > s.a - 6. && d < s.z + 6.) && room < 12. {
        out.push("a bridge".into());
    }
    if c.tunnel(d) {
        out.push("a tunnel".into());
    }
    out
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

//! What is left of a wall or a wire fence beside an opening of `off_tracks.rs`: pieces too
//! short to stand by themselves go, and the others end at a post.
use super::geometry::Batch;
use super::ground_walls::clear_of;
use super::off_road::off_carriageways;
use super::off_tracks::on_siding;
use super::open_bank::unfenced_at;
use super::props::placing::slope_fence;
use super::rail_ground::carried;
use super::road_rail::beside_levels;
use super::stations::bubal_arch::open_shoulder;
use super::stations::neighbour::beside_neighbours;
use super::turnout::Axis;
use super::verge::barriers;
use super::way::{FENCE, FENCE_REACH};
use super::yard_joins::join_openings;
use crate::course::Course;
use crate::js;
use crate::material::{Mat, WEB_LOOK};

/// A shorter piece beside an opening is left out.
pub const STUB: f64 = 4.;
/// Length of the pieces that `beside_neighbours` cuts.
const CELL: f64 = 2.;
/// Between the posts of the wire fence in `way.rs`.
const PITCH: f64 = 3.2;
/// A post of the fence itself this near to the end does for it.
const NEAR: f64 = 0.15;

#[cfg(test)]
thread_local! {
    /// What was drawn or left out: what it is, the distance and the place to the right.
    pub(super) static SEEN: std::cell::RefCell<Vec<(&'static str, f64, f64)>> = const { std::cell::RefCell::new(vec![]) };
}
#[cfg(test)]
pub(super) fn note(what: &'static str, d: f64, x: f64) {
    SEEN.with_borrow_mut(|seen| seen.push((what, d, x)));
}

/// Whether an opening for a side track begins at `d`, going forwards (1.) or back (-1.). A wall
/// that begins or ends there by itself, at one of the ends of `within`, has no such opening.
fn opens(c: &Course, within: [f64; 2], d: f64, way: f64, x: Axis) -> bool {
    [0.5, 1., 1.5, CELL].into_iter().map(|t| d + way * t).any(|p| p >= within[0] && p <= within[1] && on_siding(c, p, x(p)))
}
/// The ends of a piece at which it was cut for a side track. The next section may hold the
/// opening, so an end on the border between two is looked at as well.
pub fn cut_ends(c: &Course, within: [f64; 2], [a, z]: [f64; 2], x: Axis) -> Vec<f64> {
    [(a, -1.), (z, 1.)].into_iter().filter(|&(d, way)| opens(c, within, d, way, x)).map(|(d, _)| d).collect()
}
/// How far a piece goes on past the border of its section, up to `STUB`.
fn beyond(c: &Course, within: [f64; 2], d: f64, way: f64, x: Axis) -> f64 {
    let mut at = d;
    while js::abs(at - d) < STUB - 0.01 {
        let next = js::max(within[0], js::min(within[1], at + way * CELL));
        // Where a siding of the map runs in, nothing stands beside the track.
        let joined = || !join_openings(c, js::min(at, next), js::max(at, next), js::sign(x(at))).is_empty();
        if js::abs(next - at) < 0.01 || on_siding(c, next, x(next)) || joined() {
            break;
        }
        at = next;
    }
    at
}
/// The pieces of the stretch from `a` to `z` without the stubs beside a side track.
pub fn without_stubs(c: &Course, within: [f64; 2], [a, z]: [f64; 2], parts: Vec<(f64, f64)>, x: Axis) -> Vec<(f64, f64)> {
    let stands = |&(u, v): &(f64, f64)| {
        if v - u > STUB - 0.01 {
            return true;
        }
        let from = if u < a + 0.01 { beyond(c, within, u, -1., x) } else { u };
        let to = if v > z - 0.01 { beyond(c, within, v, 1., x) } else { v };
        let stub = to - from < STUB - 0.01 && !cut_ends(c, within, [from, to], x).is_empty();
        #[cfg(test)]
        if stub {
            note("stub", (from + to) / 2., x((from + to) / 2.));
        }
        !stub
    };
    parts.into_iter().filter(stands).collect()
}

/// The pieces of the plain wire fence that `way.rs` draws between `a` and `z`, but for what a
/// derailed train has run down.
pub(super) fn wire(c: &Course, a: f64, z: f64, side: f64, x0: Axis) -> Vec<(f64, f64)> {
    let mid = (a + z) / 2.;
    if unfenced_at(c, mid) || open_shoulder(c, mid) {
        return vec![];
    }
    let own = matches!(&*c.line.code, "Ke" | "K4") || c.line.code.starts_with("Kf");
    let runs = if own { barriers(c, a, z) } else { vec![] };
    let run = runs.into_iter().find(|r| r.side == side && matches!(r.style, "lowFence" | "paleNet" | "fieldWall"));
    let other = run.map(|r| [r.first, r.last]).or_else(|| slope_fence(c, a, z, side));
    let left = other.map_or(vec![(a, z)], |[p, q]| vec![(a, js::min(z, p)), (js::max(a, q), z)]);
    let line = |d: f64| x0(d) + side * FENCE;
    let parts = left.into_iter().filter(|(u, v)| v > u).flat_map(|(u, v)| beside_levels(c, u, v));
    let parts = parts.flat_map(|(u, v)| beside_neighbours(c, u, v, line)).flat_map(|(u, v)| off_carriageways(c, u, v, line, FENCE_REACH));
    let parts = parts.flat_map(|(u, v)| carried(c, u, v, side, x0, FENCE + 0.035, -1.575));
    parts.flat_map(|(u, v)| clear_of(c, u, v, side, x0)).collect()
}
/// The posts at the cut ends of that fence, like those along it.
pub fn wire_posts(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) {
    if WEB_LOOK {
        return;
    }
    let c = &*b.course;
    let x = |d: f64| x0(d) + side * FENCE;
    // Few sections have a side track near the fence.
    if !js::through(a - CELL, z + CELL, 1.).any(|d| d >= 0. && d <= c.length && on_siding(c, d, x(d))) {
        return;
    }
    for (u, v) in wire(c, a, z, side, x0) {
        for d in cut_ends(c, [0., c.length], [u, v], &x) {
            #[cfg(test)]
            note("fence", d, x(d));
            if js::abs(d - js::round(d / PITCH) * PITCH) > NEAR {
                b.box_(Mat::STEEL, d, x(d), -0.52, 0.07, 2.11, 0.07, 0x767971);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::clearance::Clearance;
    use crate::scene::off_tracks::{ROOM, set_sidings};
    use crate::scene::seoul_land::{LandData, SeoulLand};
    use crate::scene::way::{outer_axis, track_beside};
    use crate::seoul::city;
    use crate::seoul::map::on;
    use crate::seoul::network::{Database, make_departure};
    use std::sync::{Arc, LazyLock};

    static DATA: LazyLock<Arc<Database>> = LazyLock::new(|| Database::read(&city::read("data/seoul.json").unwrap()).unwrap());
    static MAPS: LazyLock<Arc<LandData>> = LazyLock::new(|| LandData::load().unwrap());

    fn course(line: &str, dir: f64) -> Arc<Course> {
        let start = if dir > 0. { 0 } else { DATA.route(line).stops.len() - 1 };
        let (plan, tracks) = make_departure(&DATA, line, start, dir, None, None, on(line));
        Arc::new(Course::new(&plan.line, dir, &tracks))
    }

    /// Two side tracks cross the fence. What is left between them stands from 4 m on, and the
    /// border between two sections makes no difference.
    #[test]
    fn a_stub_between_two_side_tracks_goes() {
        if WEB_LOOK {
            return;
        }
        for dir in [1., -1.] {
            let c = course("Kf", dir);
            let [p, q] = ["퇴계원", "사릉"].map(|name| c.stations.iter().find(|s| s.stop.name == name).unwrap().d);
            let a = js::round((p + q) / 4.) * 2.;
            let line = |_: f64| -FENCE;
            let whole = beside_neighbours(&c, a, a + 60., line);
            assert_eq!(whole.len(), 1, "{dir:+}: the fence has to stand here by itself");
            for (at, stands) in [([25.3, 34.], false), ([24., 36.], true)] {
                let tracks = at.map(|t| c.place(a + t, -FENCE * c.layout_sign(a + t), 0.)).map(|p| [p.x, p.z]);
                set_sidings(&c, Box::new(move |[x, z], _| tracks.iter().any(|[u, v]| js::hypot(&[x - u, z - v]) < ROOM)));
                for border in [None, Some(30.)] {
                    let sections = border.map_or(vec![[0., 60.]], |m| vec![[0., m], [m, 60.]]);
                    let parts: Vec<_> = sections.iter().flat_map(|[u, v]| beside_neighbours(&c, a + u, a + v, line)).collect();
                    let between = parts.iter().any(|(u, v)| *v > a + 28. && *u < a + 32.);
                    assert_eq!(between, stands, "{dir:+} {at:?}, border {border:?}: {parts:?}");
                    let ends: Vec<f64> = parts.iter().flat_map(|(u, v)| cut_ends(&c, [0., c.length], [*u, *v], &line)).collect();
                    assert_eq!(ends.len(), if stands { 4 } else { 2 }, "{dir:+} {at:?}, border {border:?}: {ends:?}");
                    assert!(ends.iter().all(|d| !on_siding(&c, *d, -FENCE)), "a post on a side track");
                }
            }
        }
    }

    /// Prints how many ends got a post and how many stubs went. No post stands on a side track.
    fn count(lines: &[&str]) {
        if WEB_LOOK {
            println!("not in the look of the web");
            return;
        }
        let kit = Surfaces::open();
        let mut wrong = vec![];
        let mut total = 0;
        for line in lines.iter().filter(|line| on(line)) {
            for c in [1., -1.].map(|dir| course(line, dir)) {
                let land = SeoulLand::new(&c, &MAPS, &Arc::new(Clearance::new(&c)));
                land.attach_verges();
                SEEN.take();
                let mut rows: Vec<(&str, f64, f64, f64)> = vec![];
                for a in js::through(0., c.length - 60., 60.).filter(|a| !c.tunnel(*a) || !c.tunnel(a + 60.)) {
                    let mut spots = js::through(a, a + 60., 2.).flat_map(|d| [-1., 1.].map(|s| (d, outer_axis(&c, d, s) + s * 3.6)));
                    // Sections with no side track near a wall or a fence have nothing to count.
                    if !spots.any(|(d, x)| [-1., 0., 1.].iter().any(|o| on_siding(&c, d, x + o))) {
                        continue;
                    }
                    track_beside(&c, &kit, a, a + 60., None);
                    for (what, d, x) in SEEN.take() {
                        let near = |r: &(&str, f64, f64, f64)| r.0 == what && js::abs(r.1 - d) < 0.5 && js::abs(r.2 - x) < 0.5;
                        if !rows.iter().any(near) {
                            rows.push((what, d, x, a));
                        }
                    }
                }
                let of = |what: &str| rows.iter().filter(|r| r.0 == what).count();
                println!("{line} {:+}: {} posts of the fence, {} of walls, {} stubs left out", c.dir, of("fence"), of("wall"), of("stub"));
                total += of("fence") + of("wall");
                for (what, d, x, a) in rows {
                    println!("  {what} {d:.1} {x:.1} in the section from {a:.0}");
                    // A line on the rails of another counts along the course of that one.
                    if what != "stub" && c.track.trunks.is_empty() && c.track.lane.is_none() && on_siding(&c, d, x) {
                        wrong.push(format!("{line} {:+} {what} {d:.1} {x:.1}", c.dir));
                    }
                }
            }
        }
        assert!(total > 0, "no opening has a post");
        assert!(wrong.is_empty(), "{} {wrong:#?}", wrong.len());
    }
    #[test]
    fn cut_ends_of_line_1_have_posts() {
        count(&["K1", "K1S", "K1D", "K1G"]);
    }
    #[test]
    fn cut_ends_of_the_jungang_and_gyeongchun_lines_have_posts() {
        count(&["Kc", "KcS", "Kf", "KfG"]);
    }
    #[test]
    fn cut_ends_of_the_other_lines_have_posts() {
        count(&["K2S", "K3", "K4", "K6", "K7", "K9", "Kd", "Ke", "Kh", "Ki"]);
    }
}

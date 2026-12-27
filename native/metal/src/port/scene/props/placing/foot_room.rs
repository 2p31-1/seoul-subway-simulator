//! The room that the walls of the tables leave the trough and the cases on the shoulder. The
//! kerb of most of them begins 2.99 m from the outermost track, the trough ends at 3.05 m.
use super::super::trackside_kr::TROUGH;
use super::track::LINE;
use super::*;
use crate::course::Course;
use crate::scene::turnout::Axis;
use crate::scene::verge::{Barrier, barriers, foot_face};

/// The walls beside the lengths of the trough between `a` and `z`.
pub(super) fn tables(c: &Course, a: f64, z: f64) -> Vec<Barrier> {
    if WEB_LOOK { vec![] } else { barriers(c, a - TROUGH, z + TROUGH) }
}
/// How far from the outermost track one length around `d` can reach out before `walls` whose
/// foot comes up past `level`.
pub(super) fn reach(c: &Course, walls: &[Barrier], d: f64, side: f64, outer: Axis, level: f64) -> f64 {
    /// Between a thing and the wall behind it, est.
    const GAP: f64 = 0.03;
    // The ends of a straight length lie a little farther along a curve.
    let half = TROUGH / 2. + 0.05;
    let here = walls.iter().filter(|r| (r.side == 0. || r.side == side) && r.a < d + half && r.z > d - half);
    let face = |r: &Barrier| {
        let at = js::max(r.a, js::min(r.z, d));
        foot_face(c, r, side, at, level).map(|x| side * (x - outer(at)))
    };
    here.filter_map(face).fold(f64::INFINITY, js::min) - GAP
}
/// The middle of a thing on the line of the trough and its share of the full depth, `half` to
/// either side, where it can reach out to `room`. Its edge towards the track stays where it is.
/// None where a wall leaves too little of it.
pub(super) fn fit(room: f64, half: f64) -> Option<[f64; 2]> {
    const LEAST: f64 = 0.25;
    if room >= LINE + half {
        return Some([LINE, 1.]);
    }
    let deep = room - (LINE - half);
    (deep >= LEAST).then_some([room - deep / 2., deep / (2. * half)])
}

#[cfg(test)]
mod tests {
    use super::super::super::form::Made;
    use super::super::super::lineside_kr::{self, Lineside};
    use super::super::super::trackside_kr::{self, Trackside};
    use super::super::shared_ground::courses;
    use super::super::track::cable_side;
    use super::*;
    use crate::material::Surfaces;
    use crate::model::Shape;
    use crate::scene::verge::stands_at;
    use crate::scene::stations::neighbour::neighbour_roads;
    use crate::scene::way::{common, outer_axis, track_section};
    use crate::scene::wayside::cross_section;
    use crate::seoul::city;
    use crate::seoul::network::Database;
    use crate::seoul::trunk::Home;
    use std::sync::Arc;

    /// The trough and the cases that the sections draw end before the walls and stay clear of
    /// the trains. Away from the walls the trough is as wide as ever.
    #[test]
    fn walls_cover_neither_the_trough_nor_the_cases() {
        if WEB_LOOK {
            return;
        }
        const SECTION: f64 = 60.;
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let kinds: Vec<Arc<Made>> = [Trackside::Trough, Trackside::RelayCase]
            .map(|k| trackside_kr::mesh(k, Lod::Mid))
            .into_iter()
            .chain([Lineside::TallCase, Lineside::ShortCase].map(|k| lineside_kr::mesh(k, Lod::Mid)))
            .collect();
        let mut wrong: Vec<String> = vec![];
        for (line, from, to) in [("K1", "중동", "부천"), ("KfG", "광운대", "상봉")] {
            for c in [1.0_f64, -1.0_f64].into_iter().flat_map(|dir| courses(&db, line, dir)) {
                let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
                let (p, q): (f64, f64) = (at(from), at(to));
                let (first, last) = (js::min(p, q), js::max(p, q));
                // Lengths of the trough in full and before a wall, relay cases and parts of pairs.
                let mut seen = [0_usize; 5];
                let mut slim = 0_usize;
                let mut theirs = 0_usize;
                for i in 0..((last - first) / SECTION) as usize {
                    let a: f64 = first + i as f64 * SECTION;
                    let z: f64 = a + SECTION;
                    // As `track_section` finds the course that the scenery is built on.
                    let home = Home::of(&c, a, z, common);
                    let ([u, v], host) = (home.span(a, z), &home.course);
                    let side: f64 = cable_side(host, (u + v) / 2.0_f64);
                    let walls = barriers(host, u - 3.0_f64, v + 3.0_f64);
                    for draw in &track_section(&c, &kit, a, z).model.draws {
                        let Shape::Standard(shape) = &draw.shape else { continue };
                        let Some(kind) = kinds.iter().position(|made| made.has(shape)) else { continue };
                        for thing in &draw.instances {
                            let points = shape.vertices.iter().map(|p| {
                                let p = *p.p().apply_matrix4(thing.matrix());
                                let (d, x) = cross_section(host, p.x, p.z, (u + v) / 2.0_f64);
                                [d, side * (x - outer_axis(host, d, side))]
                            });
                            let points: Vec<[f64; 2]> = points.collect();
                            // Before Sangbong the section of the Gyeongchun Line has the shoulder of the
                            // Jungang Line as well, across its other road and clear of both.
                            let beyond = points.iter().all(|[d, y]| {
                                let x = outer_axis(host, *d, side) + side * y;
                                let next = || neighbour_roads(host, d - 0.1, d + 0.1).iter().map(|r| js::abs(r.axis(host, *d) - x)).fold(f64::INFINITY, js::min);
                                -side * (x - outer_axis(host, *d, -side)) > 2.35_f64 && (2.35_f64..3.3_f64).contains(&next())
                            });
                            if beyond {
                                theirs += 1;
                                continue;
                            }
                            let near: f64 = points.iter().map(|p| p[1]).fold(f64::INFINITY, js::min);
                            // The foot of a wall, 0.34 m wide, that comes up beside the lids.
                            let face = |d: f64| {
                                let here = walls.iter().filter(|r| (r.side == 0. || r.side == side) && r.a <= d && d <= r.z);
                                let here = here.filter(|r| foot_face(host, r, side, d, -0.41_f64).is_some());
                                let middle = here.map(|r| side * (stands_at(host, r, side, d).0 - outer_axis(host, d, side)));
                                middle.fold(f64::INFINITY, js::min) - 0.17_f64
                            };
                            let gap: f64 = points.iter().map(|p| face(p[0]) - p[1]).fold(f64::INFINITY, js::min);
                            let walled = gap < 1.0_f64;
                            seen[if kind == 0 { usize::from(walled) } else { kind + 1 }] += 1;
                            slim += usize::from(kind == 1 && walled);
                            if gap < 0.0_f64 || near < 2.35_f64 {
                                wrong.push(format!("{line} {:+} {:.0}: kind {kind}, {gap:.3} m to a wall, {near:.2} m to the track", c.dir, points[0][0]));
                            }
                        }
                    }
                }
                println!("{line} {:+} shared {}: {seen:?}, {slim} parts of relay cases before a wall, {theirs} things of another line", c.dir, c.line.shared);
                let cases = if line == "K1" { seen[2] } else { seen[3].min(seen[4]) };
                if seen[0] == 0 || seen[1] == 0 || cases == 0 || line == "K1" && slim == 0 {
                    wrong.push(format!("{line} {:+}: {seen:?} says nothing", c.dir));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}

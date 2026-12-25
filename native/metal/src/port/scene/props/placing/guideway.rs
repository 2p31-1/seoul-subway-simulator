//! Boxes and posts on the viaducts of the U Line and of Incheon Line 2, and the
//! mast between the roads at Yangchon. They
//! stand only where a cab view showed them. Places were read from the seconds
//! of the films and from the perspective, so they are estimates.
use super::super::trackside_kr::{self, Trackside};
use super::super::verge_kr::{self, Verge};
use super::verge::{pose, ranged};
use super::*;
use crate::course::Course;
use crate::scene::rail_signals::places::rails;
use crate::scene::way::gap_at;
use crate::scene::wayside_plan::{WaysidePlan, WaysideSite};
use crate::seoul::noise::centre;

/// Beyond the end of the platform towards Balgok stand, by station: a pair of
/// capped posts between the roads, a box on the parapet of the road that
/// leaves, and one on the other parapet. Film Rzso56A6ehI at 48, 129, 222, 309,
/// 378, 459, 534, 627, 729, 816, 918 and 1008 s; BxtZRlTuhHQ at 198 and 963 s
/// and photo 8003 have the same kinds.
const STOPS: [(&str, bool, bool, bool); 12] = [
    ("송산", true, true, true),
    ("어룡", false, true, true),
    ("곤제", false, true, true),
    ("효자", true, true, true),
    ("경기도청북부청사", false, true, false),
    ("새말", true, true, true),
    ("동오", true, false, true),
    ("의정부중앙", true, true, false),
    ("흥선", true, true, true),
    ("의정부시청", true, true, true),
    ("경전철의정부", false, true, true),
    ("범골", true, true, true),
];
/// From the end of the platform to the boxes and to the posts.
const BOXES: f64 = 4.;
const CAPS: f64 = 8.;
/// Middle and top of the coping that `way.rs` draws beside each road.
const COPING: [f64; 2] = [1.892, 0.62];
/// Level of the deck on both lines.
const DECK: f64 = -0.41;
/// Outer face of the guide beams and their brackets, from the middle of the road.
const BEAM: f64 = 1.42;

/// Masts inside the right parapet towards Unyeon, in metres from a station.
/// Film D0nF5q4J4-s at 111, 747, 762, 984, 2946, 2961, 2967 and 3033 s.
const MASTS: [(&str, f64); 8] = [
    ("검단오류", 240.),
    ("독정", 1145.),
    ("독정", 1397.),
    ("검바위", 325.),
    ("남동구청", 1024.),
    ("남동구청", 1232.),
    ("남동구청", 1324.),
    ("인천대공원", 147.),
];
/// From the road to the mast. The parapet begins at 2.43 m.
const MAST: f64 = 2.24;
/// From the end of the platform at Yangchon to its mast, towards Gurae. Photos
/// 45544, 45547, 46769 and 5250. The distance was read from 45544.
const ARM: f64 = 5.;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Caps,
    Box,
    Mast,
    Arm,
}
#[derive(Clone, Copy, Debug)]
struct Thing {
    kind: Kind,
    d: f64,
    x: f64,
    y: f64,
    /// Which way the track is: -1 where it lies to the left.
    face: f64,
}
struct Things(Vec<Thing>);

fn things(c: &Course) -> Things {
    let mut out = vec![];
    if c.line.train.code == "Kj" && c.line.code.starts_with("Kj") {
        // The line is counted from Balgok.
        let way = -c.dir;
        for (name, caps, near, far) in STOPS {
            let Some(st) = c.stations.iter().find(|s| s.stop.name == name) else { continue };
            // The road towards Balgok is this one or the opposite one.
            for (seen, right) in [(near, true), (far, false)] {
                let side = if right == (c.dir > 0.) { 1. } else { -1. };
                let place = |d: f64| if side < 0. { -COPING[0] } else { gap_at(c, d) + COPING[0] };
                if seen && let Some(d) = room(c, st.d + way * (st.half + BOXES), way, &place, 0.18, 1.7) {
                    out.push(Thing { kind: Kind::Box, d, x: place(d), y: COPING[1], face: -side });
                }
            }
            let place = |d: f64| gap_at(c, d) / 2.;
            if caps
                && let Some(d) = room(c, st.d + way * (st.half + CAPS), way, &place, 0.1, 1.)
                && [-0.4, 0., 0.4].iter().all(|o| place(d + o) > BEAM + 0.1)
            {
                out.push(Thing { kind: Kind::Caps, d, x: place(d), y: DECK, face: 1. });
            }
        }
    }
    if c.line.code == "Kb" {
        for (name, on) in MASTS {
            let Some(st) = c.stations.iter().find(|s| s.stop.name == name) else { continue };
            // On the way back that road is the opposite one.
            let side = -c.dir;
            let place = |d: f64| {
                let gap = gap_at(c, d);
                let away = js::sign(gap) * side * MAST;
                if side < 0. { away } else { gap + away }
            };
            if let Some(d) = room(c, centre(c, st) + c.dir * on, c.dir, &place, 0.16, 2.) {
                out.push(Thing { kind: Kind::Mast, d, x: place(d), y: DECK, face: -js::sign(gap_at(c, d)) * side });
            }
        }
    }
    if c.line.code == "Km"
        && let Some(st) = c.stations.iter().find(|s| s.stop.name == "양촌")
    {
        // The line is counted from Yangchon.
        let place = |d: f64| gap_at(c, d) / 2.;
        if let Some(d) = room(c, st.d + c.dir * (st.half + ARM), c.dir, &place, 0.52, 2.) {
            out.push(Thing { kind: Kind::Arm, d, x: place(d), y: DECK, face: 1. });
        }
    }
    Things(out)
}
/// The first free place from `d` on, for a thing that reaches `half` to either
/// side and stands `high` beside the coaches.
fn room(c: &Course, d: f64, way: f64, place: &dyn Fn(f64) -> f64, half: f64, high: f64) -> Option<f64> {
    [0., 1.5, 3., 4.5].into_iter().map(|o| d + way * o).find(|&d| {
        let post = WaysidePlan::of(c).sites_in(d - 8., d + 8.).iter().any(|s| {
            let at = match s {
                WaysideSite::Marker(m) => m.post.unwrap_or(m.d),
                WaysideSite::Signal(h) => h.d,
                WaysideSite::Beacon(_) => return false,
            };
            js::abs(at - d) < 0.9
        });
        !post && !c.tunnel(d) && [-0.4, 0., 0.4].iter().all(|o| clear(c, d + o, place(d + o), half, high))
    })
}
/// As for the boards of `wayside.rs`, with 0.2 m to spare.
fn clear(c: &Course, d: f64, x: f64, half: f64, high: f64) -> bool {
    let train = &c.line.train;
    let lean = high * js::abs(js::sin(c.frame(d).roll));
    let overhang = js::abs(c.curvature(d)) * js::pow(train.length, 2.) * 0.066;
    let reach = train.width / 2. + lean + overhang + 0.2 + half;
    rails(c, d).into_iter().all(|axis| js::abs(axis - x) >= reach)
}

/// What stands between `a` and `z`.
pub(crate) fn guideway_things(b: &Batch, a: f64, z: f64) {
    #[cfg(test)]
    if super::super::BARE.get() {
        return;
    }
    let c = &*b.course;
    if !c.line.code.starts_with("Kj") && !matches!(&*c.line.code, "Kb" | "Km") {
        return;
    }
    let all = c.memo.get(|| things(c));
    for t in all.0.iter().filter(|t| t.d >= a && t.d < z) {
        let turned = if t.face * c.layout_sign(t.d) < 0. { js::PI } else { 0. };
        let at = pose(b, t.d, 1., &|_| t.x, t.y, turned);
        for (lod, range) in [(Lod::Near, [0., 30.]), (Lod::Mid, [30., 300.])] {
            let made = match t.kind {
                Kind::Caps => verge_kr::mesh(Verge::CapPosts, lod),
                Kind::Box => trackside_kr::mesh(Trackside::JunctionBox, lod),
                Kind::Mast => verge_kr::mesh(Verge::RadioMast, lod),
                Kind::Arm => verge_kr::mesh(Verge::ArmMast, lod),
            };
            ranged(b, b.coord(t.d, t.x, t.y), "Guideway box", range, |b| made.set(b, &at));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    /// The lines ask it again for the roads of others, so it stays.
    static DATA: std::sync::LazyLock<Arc<Database>> =
        std::sync::LazyLock::new(|| Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap());

    fn course(line: &str, dir: f64) -> Arc<Course> {
        let db = &*DATA;
        let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
        let (plan, tracks) = departure(db, line, start, dir, None, None);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    }
    fn count(all: &[Thing], kind: Kind) -> usize {
        all.iter().filter(|t| t.kind == kind).count()
    }

    #[test]
    fn everything_seen_has_its_place() {
        let caps = STOPS.iter().filter(|s| s.1).count();
        let boxes = STOPS.iter().map(|s| usize::from(s.2) + usize::from(s.3)).sum::<usize>();
        for (line, dir, want) in [
            ("Kj", 1., [caps, boxes, 0, 0]),
            ("Kj", -1., [caps, boxes, 0, 0]),
            ("KjD", 1., [caps, boxes, 0, 0]),
            ("Kb", 1., [0, 0, MASTS.len(), 0]),
            ("Kb", -1., [0, 0, MASTS.len(), 0]),
            ("Km", 1., [0, 0, 0, 1]),
            ("Km", -1., [0, 0, 0, 1]),
        ] {
            let c = course(line, dir);
            let all = things(&c).0;
            assert_eq!([Kind::Caps, Kind::Box, Kind::Mast, Kind::Arm].map(|k| count(&all, k)), want, "{line} {dir}");
            for t in &all {
                let st = c.nearest(t.d);
                assert!(js::abs(t.d - st.d) > st.half + 1. && !c.tunnel(t.d), "{line} {t:?}");
            }
        }
    }
    /// Both directions show a thing at the same point of the map, but for the
    /// room that a board of one of them may ask for.
    #[test]
    fn both_directions_agree() {
        for line in ["Kj", "Kb", "Km"] {
            let [there, back] = [1., -1.].map(|dir| {
                let c = course(line, dir);
                let b = Batch::new(&c, &Surfaces::open(), "guideway");
                things(&c).0.iter().map(|t| (t.kind, b.coord(t.d, t.x, 0.))).collect::<Vec<_>>()
            });
            for (kind, p) in &there {
                let near = back.iter().filter(|q| q.0 == *kind).map(|(_, q)| js::hypot(&[p.x - q.x, p.z - q.z])).fold(f64::INFINITY, js::min);
                assert!(near < 8., "{line} {kind:?} {near}");
            }
        }
    }
    #[test]
    fn other_lines_stay_as_they_are() {
        for line in ["K1", "K2", "K4", "Kc", "Kh", "Ki", "Kk", "Kl", "Ke"] {
            let c = course(line, 1.);
            assert!(things(&c).0.is_empty(), "{line}");
            let b = Batch::new(&c, &Surfaces::open(), "guideway");
            guideway_things(&b, 0., c.length);
            assert!(b.finish().draws.is_empty(), "{line}");
        }
    }
    /// The models keep to the widths that `things` allows for.
    #[test]
    fn models_fit_their_places() {
        for lod in [Lod::Near, Lod::Mid] {
            for (made, half) in [
                (verge_kr::mesh(Verge::CapPosts, lod), 0.1),
                (trackside_kr::mesh(Trackside::JunctionBox, lod), 0.18),
                (verge_kr::mesh(Verge::RadioMast, lod), 0.16),
                (verge_kr::mesh(Verge::ArmMast, lod), 0.52),
            ] {
                let [low, high] = made.bounds();
                assert!(low[2] >= -half - 1e-6 && high[2] <= half + 1e-6, "{low:?} {high:?}");
            }
        }
    }
}

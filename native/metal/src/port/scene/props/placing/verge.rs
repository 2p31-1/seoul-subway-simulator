//! The drain at the foot of a cutting and the doors in the noise barriers.
//! Both stand only where a cab view showed them; other cuttings and walls are
//! left as they are. Distances were divided between the seconds of the films,
//! so they are estimates.
use super::super::trackside_kr::{self, TROUGH, Trackside};
use super::super::verge_kr::{UNIT, Verge, WIDE, mesh};
use super::*;
use crate::course::Course;
use crate::geom::Matrix4;
use crate::model::{Model, Range};
use crate::scene::acoustic_wall::look_of;
use crate::scene::lane_station::drawn_reach;
use crate::scene::rail_ground::rail_decks;
use crate::scene::rail_signals::places::{mast, rails};
use crate::scene::stations::bank_scrub::cut_banks;
use crate::scene::stations::road_boxes::{Kind, road_boxes};
use crate::scene::turnout::Axis;
use crate::scene::verge::{Barrier, barriers, nearest_face};
use crate::scene::wayside_plan::{WaysidePlan, WaysideSite};
use crate::seoul::noise::{SECTIONS, centre};

/// No part comes nearer to any track centre, as in `track.rs`.
const GAUGE: f64 = 2.35;

/// From the outermost track to the middle of the drain: outside of the fence
/// at 4.0 m and against the kerb of the slope, whose face is at 4.85 m.
const LINE: f64 = 4.56;
/// Level of its lips, below the rail. The stones there fall from -1.29 m at the
/// inner lip to -1.67 m at the kerb.
const LIPS: f64 = -1.15;
/// Station, metres from it towards Yeoju or Chuncheon inside a cutting of `bank_scrub`, and
/// its side in that direction. Film y1SC3C0GhiI at 2235 and 2241 s, at 2829
/// and 2835 s, and at 2907 s.
const SEEN: [(&str, f64, f64); 7] = [
    ("K417", 2967., -1.),
    ("K419", 1326., -1.),
    ("K419", 3435., -1.),
    // Film xd6NO3G6Lh8 at 2271, 2223, 1809 and 1749 s.
    ("P127", -1605., -1.),
    ("P127", -400., -1.),
    ("P129", 1300., -1.),
    ("P130", 580., -1.),
];

/// Middles of the units, with their side, as far as the course tells.
struct Toe(Vec<[f64; 2]>);

fn toe(c: &Course) -> Toe {
    if !matches!(&*c.line.code, "Kh" | "Kf" | "KfG") {
        return Toe(vec![]);
    }
    let cuts = cut_banks(c);
    let boxes = road_boxes(c);
    let decks = rail_decks(c);
    let mut out = vec![];
    for (code, on, side) in SEEN {
        let Some(st) = c.stations.iter().find(|s| s.stop.code == code) else { continue };
        let (d, side) = (st.d + c.dir * on, side * c.dir);
        let Some(cut) = cuts.iter().find(|r| r.side == side && d > r.a && d < r.z) else { continue };
        let walls = barriers(c, cut.a, cut.z);
        // Counted from the station, so that the joints are the same both ways.
        let ends = [cut.a, cut.z].map(|d| (d - st.d) * c.dir / UNIT);
        for i in js::range(js::ceil(js::min(ends[0], ends[1])), js::floor(js::max(ends[0], ends[1]))) {
            let d = st.d + c.dir * (i + 0.5) * UNIT;
            let (a, z) = (d - UNIT / 2., d + UNIT / 2.);
            let near = c.nearest(d);
            let blocked = [a, d, z].iter().any(|d| c.tunnel(*d))
                || js::abs(d - near.d) < drawn_reach(c, near, d - near.d) + 6.
                || decks.iter().any(|s| z > s.a - 3. && a < s.z + 3.)
                // The abutments of a farm road and the wings of a longer box.
                || boxes.iter().any(|r| {
                    let m = if matches!(r.kind, Kind::Frame | Kind::Mapped) { 1.5 + js::abs(r.skew) * 9. } else { 14. };
                    z > r.a - m && a < r.z + m
                })
                || walls.iter().any(|r| (r.side == 0. || r.side == side) && z > r.a && a < r.z);
            if !blocked {
                out.push([d, side]);
            }
        }
    }
    Toe(out)
}

/// The drain between `a` and `z` on one `side` of the outermost track there.
pub(crate) fn toe_drain(b: &Batch, a: f64, z: f64, side: f64, outer: Axis) {
    #[cfg(test)]
    if super::super::BARE.get() {
        return;
    }
    let c = &*b.course;
    if !matches!(&*c.line.code, "Kh" | "Kf" | "KfG") {
        return;
    }
    let line = |d: f64| outer(d) + side * LINE;
    let toe = c.memo.get(|| toe(c));
    let units: Vec<f64> = toe
        .0
        .iter()
        .filter(|[d, s]| *s == side && *d >= a && *d < z)
        .map(|p| p[0])
        .filter(|&d| {
            [d - UNIT / 2., d, d + UNIT / 2.].iter().all(|&d| {
                let p = b.coord(d, line(d), 0.);
                passes(c, d, line(d), WIDE / 2.) && b.streets.as_ref().is_none_or(|on| !on(p.x, p.z, 0.6))
            })
        })
        .collect();
    let turned = down(c);
    let lay = |b: &Batch, kind: Verge, d: f64| mesh(kind, Lod::Mid).set(b, &pose(b, d, UNIT, &line, LIPS, turned));
    // One draw for the whole section. Only what lies in the drain has a range.
    for &d in &units {
        lay(b, Verge::Drain, d);
    }
    for near in units.chunks(4) {
        let middle = near[near.len() / 2];
        ranged(b, b.coord(middle, line(middle), LIPS), "Drain silt", [0., 30.], |b| {
            for &d in near {
                lay(b, Verge::Silt, d);
            }
        });
    }
}

/// Line, stations, fraction of the way between them and side, as in the tables
/// of the walls. Film xd6NO3G6Lh8 at 2589, 2547, 2535 and 1785 s, and
/// y1SC3C0GhiI at 1263 and 1269 s. All six are on viaducts, where the sill is
/// level with the foot of the sheets and nothing was seen to stand out below it.
type Door = (&'static str, &'static str, &'static str, f64, f64);
const DOORS: [Door; 6] = [
    ("Kf", "신내", "갈매", 0.8, 1.),
    ("Kf", "갈매", "별내", 0.232, 1.),
    ("Kf", "갈매", "별내", 0.416, -1.),
    ("Kf", "천마산", "마석", 0.785, -1.),
    ("Kh", "초월", "곤지암", 0.683, -1.),
    ("Kh", "초월", "곤지암", 0.707, -1.),
];

/// The middles of the bays with a door in this wall.
fn doors(c: &Course, run: &Barrier, side: f64) -> Vec<f64> {
    let mut out = vec![];
    // A wall on top of a cutting is lifted off the rail, and no door is known there.
    let at = (run.first + run.last) / 2.;
    if run.style == "frost" && c.surface_level(at) > c.frame(at).y {
        return out;
    }
    for (line, from, to, part, on) in DOORS {
        if !c.line.code.starts_with(line) {
            continue;
        }
        for (p, q) in c.stations.iter().zip(c.stations.iter().skip(1)) {
            let (dir, a, b) = match (p.stop.name.as_str(), q.stop.name.as_str()) {
                n if n == (from, to) => (1., p, q),
                n if n == (to, from) => (-1., q, p),
                _ => continue,
            };
            let d = centre(c, a) + (centre(c, b) - centre(c, a)) * part;
            if d <= run.first || d >= run.last || on * dir * c.layout_sign(d) != side {
                continue;
            }
            out.extend(bay(c, run, side, d));
        }
    }
    out
}
/// How far the door may come out of the line of the posts.
const LEAF: f64 = 0.12;
/// The bay nearest to `d` where no mast, board, signal or coil is in the way.
fn bay(c: &Course, run: &Barrier, side: f64, d: f64) -> Option<f64> {
    let pitch = SECTIONS.iter().find(|s| s.0 == run.style)?.1.pitch;
    // The same bays as in `acoustic_wall`.
    let n = js::max(1., js::round((run.last - run.first) / pitch));
    let long = (run.last - run.first) / n;
    let at = js::floor((d - run.first) / long);
    // The last bays of a free end are lower than a door.
    [0., 1., -1., 2., -2., 3., -3.].into_iter().map(|o| at + o * c.dir).filter(|i| *i >= 3. && *i < n - 3.).map(|i| run.first + (i + 0.5) * long).find(|&d| {
        // A board stands up to 4.2 m from where it counts.
        let board = WaysidePlan::of(c).sites_in(d - 8., d + 8.).iter().any(|s| {
            let at = if let WaysideSite::Marker(m) = s { m.post.unwrap_or(m.d) } else { s.d() };
            js::abs(at - d) < 3.5
        });
        !c.tunnel(d) && !mast(c, d) && !board && passes(c, d, wall_line(c, run, side, d), LEAF)
    })
}
/// The line of the posts, behind the face that comes nearest to the track.
fn wall_line(c: &Course, run: &Barrier, side: f64, d: f64) -> f64 {
    let bend = SECTIONS.iter().find(|s| s.0 == run.style).map_or(0., |s| s.1.bend);
    let lean = look_of(run.style).map_or(js::max(0., bend), |look| look.lean.map_or(0., |p| p.1));
    nearest_face(c, run, side, d) + side * (lean + 0.12)
}

/// The doors of a barrier of the tables, in the part `run.a`..`run.z` of it
/// that is being built.
pub(crate) fn wall_door(b: &Batch, run: &Barrier, side: f64) {
    #[cfg(test)]
    if super::super::BARE.get() {
        return;
    }
    let c = &*b.course;
    // Every section looks along the same wall and only one builds the door.
    for d in doors(c, run, side).into_iter().filter(|d| *d >= run.a && *d < run.z) {
        let Some(foot) = SECTIONS.iter().find(|s| s.0 == run.style).map(|s| s.1.foot) else { continue };
        let line = |d: f64| wall_line(c, run, side, d);
        let turned = if side * c.layout_sign(d) > 0. { js::PI } else { 0. };
        let at = pose(b, d, 1., &line, foot, turned);
        for (lod, range) in [(Lod::Near, [0., 30.]), (Lod::Mid, [30., 400.])] {
            ranged(b, b.coord(d, line(d), foot), "Wall door", range, |b| {
                mesh(Verge::WallDoor, lod).set(b, &at);
            });
        }
    }
}

/// From the posts of the low parapet back to the middle of the trough at its foot.
const FOOT: f64 = 0.4;
/// Level of the slab that `verge.rs` lays from the ballast to the wall.
const DECK: f64 = -0.51;
/// Half the width of the lids, which never lie quite straight.
const LID: f64 = 0.22;

/// Middles of the lengths of the trough along a parapet with cables, within the
/// part `run.a`..`run.z`.
fn lids(c: &Course, run: &Barrier, side: f64) -> Vec<f64> {
    if run.style != "cableCast" {
        return vec![];
    }
    let n = js::floor((run.last - run.first) / TROUGH);
    let start = (run.first + run.last - n * TROUGH) / 2.;
    js::range(0., n)
        .map(|i| start + (i + 0.5) * TROUGH)
        .filter(|d| *d >= run.a && *d < run.z)
        .filter(|&d| {
            let (a, z) = (d - TROUGH / 2., d + TROUGH / 2.);
            let near = c.nearest(d);
            // A board stands up to 4.2 m from where it counts.
            let post = WaysidePlan::of(c).sites_in(d - 8., d + 8.).iter().any(|s| {
                let at = match s {
                    WaysideSite::Marker(m) => m.post.unwrap_or(m.d),
                    WaysideSite::Signal(h) => h.d,
                    WaysideSite::Beacon(_) => return false,
                };
                js::abs(at - d) < TROUGH / 2. + 0.4
            });
            !post
                && js::abs(d - near.d) > drawn_reach(c, near, d - near.d) + 6.
                && [a, d, z].iter().all(|&d| !c.tunnel(d) && !mast(c, d) && passes(c, d, lid_line(c, run, side, d), LID))
        })
        .collect()
}
fn lid_line(c: &Course, run: &Barrier, side: f64, d: f64) -> f64 {
    wall_line(c, run, side, d) - side * FOOT
}
/// The concrete cable trough at the foot of the low parapets of Line 2. Photos
/// 27440, 27463 and 27419, and film gPu-4oOsXZc at 2016 s, show it. It breaks
/// off at the masts, which stand on the track side of the wall here.
pub(crate) fn wall_trough(b: &Batch, run: &Barrier, side: f64) {
    #[cfg(test)]
    if super::super::BARE.get() {
        return;
    }
    let c = &*b.course;
    let middle = (run.first + run.last) / 2.;
    for d in lids(c, run, side) {
        let line = |d: f64| lid_line(c, run, side, d);
        // The row is laid out from its middle, so half a length less or more at the ends
        // does not renumber it.
        let own = unlike::unit(c, middle, side, js::round((d - middle) * c.dir / TROUGH * 2.));
        let turned = if unlike::swapped(own) { js::PI } else { 0. };
        trackside_kr::mesh(Trackside::Trough, Lod::Mid).stained(b, &pose(b, d, TROUGH, &line, DECK, down(c) + turned), unlike::tone(own));
    }
}

/// Whether everything on rails passes a thing at `x`, `half` its width.
fn passes(c: &Course, d: f64, x: f64, half: f64) -> bool {
    !rails(c, d).into_iter().any(|axis| js::abs(axis - x) < GAUGE + half - 1e-6)
}
/// Turns a thing whose two ends differ, so that its +X points down the line both ways.
fn down(c: &Course) -> f64 {
    if c.dir < 0. { js::PI } else { 0. }
}
/// +X runs along `line` from one end to the other of a thing `long` metres
/// long, so that units in a row meet on a curve. +Z points to its right.
pub(super) fn pose(b: &Batch, d: f64, long: f64, line: Axis, y: f64, turned: f64) -> Matrix4 {
    let [p, q] = [-0.5, 0.5].map(|s| d + s * long).map(|d| b.coord(d, line(d), y));
    let along = v3(q.x - p.x, q.y - p.y, q.z - p.z);
    let stretch = along.length() / long;
    let run = *along.clone().normalize();
    let right = *Vector3::default().cross_vectors(run, v3(0., 1., 0.)).normalize();
    let up = *Vector3::default().cross_vectors(right, run);
    let mut m = *Matrix4::new().make_basis(v3(run.x * stretch, run.y * stretch, run.z * stretch), up, right);
    m.set_position((p.x + q.x) / 2., (p.y + q.y) / 2., (p.z + q.z) / 2.);
    m.multiply(*Matrix4::new().make_rotation_y(turned));
    m
}
pub(super) fn ranged(b: &Batch, center: Vector3, name: &'static str, [near, far]: [f64; 2], build: impl FnOnce(&Batch)) {
    let part = Batch::new(&b.course, &b.kit, name);
    build(&part);
    let mut model = part.finish();
    limit(&mut model, Range { center, near, far, hysteresis: 0. });
    b.append(model);
}
/// Shows a model within `all` alone. What comes in a close and a distant form, as trees do,
/// keeps the ranges of these, and what is left without any goes.
pub(super) fn limit(model: &mut Model, all: Range) {
    model.draws.retain_mut(|draw| {
        let own = draw.range.unwrap_or(all);
        let both = Range { near: js::max(own.near, all.near), far: js::min(own.far, all.far), ..own };
        draw.range = Some(both);
        both.near < both.far
    });
}

#[cfg(test)]
mod tests {
    use super::super::super::verge_kr::{BED, DEEP};
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::way::outer_axis;
    use crate::seoul::network::{Database, departure};
    use crate::seoul::noise_metro::SEEN;
    use std::sync::{Arc, LazyLock};

    /// The lines ask it again for the roads of others, so it stays.
    static DATA: LazyLock<Arc<Database>> = LazyLock::new(|| Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap());

    fn courses(line: &str) -> [Arc<Course>; 2] {
        let db = &*DATA;
        [1., -1.].map(|dir| {
            let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(db, line, start, dir, None, None);
            Arc::new(Course::new(&plan.line, dir, &tracks))
        })
    }

    /// Between the fence and the kerb, with its bed above the stones.
    #[test]
    fn the_drain_fits_the_foot_of_the_slope() {
        assert!(LINE - WIDE / 2. > 4. + 0.035 + 0.2 && LINE + WIDE / 2. < 4.85);
        // The shoulder of `suburban_bank` from 3.06 to 4.8 m.
        let stones = |x: f64| -0.48 - (x - 3.06) * 1.16 / 1.74;
        assert!(LIPS - BED > stones(LINE - WIDE / 2. + 0.08));
        assert!(LIPS - DEEP < stones(LINE + WIDE / 2.));
    }
    #[test]
    fn drains_stand_in_the_cuttings_that_were_seen() {
        // Less than 1088 m of cutting to Yeoju and 1285 m to Chuncheon, for the
        // roads over it take their room.
        for (line, room) in [("Kh", 280..=362), ("Kf", 200..=428), ("KfG", 200..=428)] {
            for c in courses(line) {
                let (toe, cuts) = (toe(&c), cut_banks(&c));
                assert!(room.contains(&toe.0.len()), "{line} {}", toe.0.len());
                for [d, side] in toe.0 {
                    assert!(cuts.iter().any(|r| r.side == side && r.curb != 0. && d - UNIT / 2. >= r.a - 1e-6 && d + UNIT / 2. <= r.z + 1e-6));
                    assert!(!c.tunnel(d) && passes(&c, d, outer_axis(&c, d, side) + side * LINE, WIDE / 2.), "{line} {d}");
                }
            }
        }
    }
    /// The joints of the drain are at the same places out and back.
    #[test]
    fn a_drain_has_the_same_joints_both_ways() {
        let mut wrong: Vec<String> = vec![];
        let mut met = [0_usize; super::SEEN.len()];
        for line in ["Kh", "Kf"] {
            let ways = courses(line);
            for (row, (code, on, side)) in super::SEEN.into_iter().enumerate() {
                // Metres from the station, down the line.
                let [out, back] = ways.each_ref().map(|c| -> Vec<f64> {
                    let Some(st) = c.stations.iter().find(|s| s.stop.code == code) else { return vec![] };
                    let units = toe(c).0.into_iter().filter(|p| p[1] == side * c.dir).map(|p| (p[0] - st.d) * c.dir);
                    units.filter(|u| (u - on).abs() < 250.0_f64).collect()
                });
                let near = |u: &f64| out.iter().map(|v| (u - v).abs()).fold(f64::INFINITY, f64::min);
                let pairs: Vec<f64> = back.iter().map(near).filter(|gap| *gap < UNIT / 2.0_f64 + 0.01_f64).collect();
                let off: f64 = pairs.iter().copied().fold(0.0_f64, f64::max);
                println!("{line} {code} {on:+}: {} out, {} back, {} pairs, {off:.3} m", out.len(), back.len(), pairs.len());
                met[row] += pairs.len();
                if off > 0.05_f64 || pairs.len() * 10 < out.len() * 8 {
                    wrong.push(format!("{line} {code} {on:+}: {} of {} pairs, {off:.3} m", pairs.len(), out.len()));
                }
            }
        }
        assert!(met.iter().all(|n| *n > 0), "a drain that no line shows: {met:?}");
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// One draw for the concrete, and none of the silt beyond its range.
    #[test]
    fn a_section_costs_one_draw_from_afar() {
        let [c, _] = courses("Kh");
        let [d, side] = toe(&c).0[20];
        let b = Batch::new(&c, &Surfaces::open(), "verge");
        toe_drain(&b, d - 30., d + 30., side, &|d| outer_axis(&c, d, side));
        let draws = b.finish().draws;
        assert_eq!(draws.iter().filter(|d| d.range.is_none()).count(), 1);
        assert!(draws.iter().filter_map(|d| d.range.as_ref()).all(|r| r.far <= 30.));
        // Nothing on the side where no drain was seen.
        let b = Batch::new(&c, &Surfaces::open(), "verge");
        toe_drain(&b, d - 30., d + 30., -side, &|d| outer_axis(&c, d, -side));
        assert!(b.finish().draws.is_empty());
    }
    /// The low parapets stand on Lines 2 and 4 alone. Every other line has the
    /// same walls as without them.
    #[test]
    fn low_parapets_leave_the_national_railway_alone() {
        let walls = |c: &Course| barriers(c, 0., c.length).iter().map(|r| (r.first, r.last, r.side, r.style)).collect::<Vec<_>>();
        let new = |style: &str| matches!(style, "cableCast" | "ribCast" | "foldPane");
        for line in ["K1", "K1S", "Kc", "Kd", "Kf", "Kh", "K3"] {
            SEEN.set(Some(true));
            let now = courses(line).map(|c| walls(&c));
            SEEN.set(Some(false));
            let before = courses(line).map(|c| walls(&c));
            assert!(now == before, "{line}");
            assert!(now.iter().flatten().all(|r| !new(r.3)), "{line}");
        }
        SEEN.set(Some(true));
        for (line, style) in [("K2", "cableCast"), ("K4", "ribCast"), ("K4", "foldPane")] {
            for c in courses(line) {
                let seen: Vec<_> = walls(&c).into_iter().filter(|r| r.3 == style).collect();
                assert_eq!(seen.len(), 2, "{line} {seen:?}");
                assert!(seen.iter().all(|r| r.1 - r.0 > 100.), "{line} {seen:?}");
            }
        }
        SEEN.set(None);
    }
    /// High walls on both sides from Sindaebang to the cutting before Sillim, in
    /// place of the low sheets on one side.
    #[test]
    fn high_walls_stand_at_sindaebang() {
        let between = |c: &Course, style: &str| -> Vec<Barrier> {
            let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
            let (a, z) = (js::min(at("신림"), at("신대방")), js::max(at("신림"), at("신대방")));
            barriers(c, a, z).into_iter().filter(|r| r.style == style && r.first >= a && r.last <= z).collect()
        };
        SEEN.set(Some(false));
        for c in courses("K2") {
            assert!(between(&c, "ribPane").is_empty() && !between(&c, "lowSand").is_empty());
        }
        SEEN.set(Some(true));
        for c in courses("K2") {
            let runs = between(&c, "ribPane");
            let long: f64 = runs.iter().map(|r| r.last - r.first).sum();
            assert!((600. ..1000.).contains(&long) && between(&c, "lowSand").is_empty(), "{long} {runs:?}");
            for run in &runs {
                assert_eq!(run.side, 0.);
                for (side, i) in [-1., 1.].into_iter().flat_map(|side| (0..=20).map(move |i| (side, i))) {
                    let d = run.first + (run.last - run.first) * f64::from(i) / 20.;
                    assert!(!c.tunnel(d) && passes(&c, d, nearest_face(&c, run, side, d), 0.), "{d} {side}");
                }
            }
        }
        SEEN.set(None);
    }
    /// The wire fences stand at Yangchon and Geomam, clear of every road, and
    /// nothing else on those lines changes.
    #[test]
    fn wire_fences_stand_where_they_were_seen() {
        for (line, style, station, sides, long) in [("Km", "barbFence", "양촌", &[-1., 1.][..], 25. ..75.), ("Ke", "lowFence", "검암", &[1.][..], 90. ..180.)] {
            SEEN.set(Some(false));
            let before = courses(line).map(|c| barriers(&c, 0., c.length));
            SEEN.set(Some(true));
            for (c, before) in courses(line).into_iter().zip(before) {
                // The app has more fences of this style from `noise_again`, with or without these.
                let (new, old): (Vec<_>, Vec<_>) = barriers(&c, 0., c.length).into_iter().partition(|r| !before.contains(r));
                assert_eq!(old, before, "{line}");
                assert_eq!(new.len(), 1, "{line} {new:?}");
                let run = new[0];
                assert_eq!(run.style, style, "{line}");
                let mid = (run.first + run.last) / 2.;
                assert!(long.contains(&(run.last - run.first)) && c.nearest(mid).stop.name == station, "{line} {run:?}");
                for way in sides {
                    let side = if run.side == 0. { *way } else { run.side };
                    // On the right of a train from Seoul, whichever way this one goes.
                    assert!(run.side == 0. || side * c.layout_sign(mid) * c.dir == *way, "{line} {run:?}");
                    for i in 0..=20 {
                        let d = run.first + (run.last - run.first) * f64::from(i) / 20.;
                        assert!(!c.tunnel(d) && passes(&c, d, nearest_face(&c, &run, side, d), 0.), "{line} {d}");
                    }
                }
            }
            SEEN.set(None);
        }
    }
    /// The ribbed wall before Sinnae stands to the north in one piece, at one place for the
    /// trains of both directions, and clear of every road. It is on the wall of the ramp.
    #[test]
    fn the_wall_before_sinnae_stands_to_the_north() {
        SEEN.set(Some(true));
        let mut wrong: Vec<String> = vec![];
        let mut ends: Vec<[[f64; 2]; 2]> = vec![];
        for c in courses("K6") {
            let runs: Vec<Barrier> = barriers(&c, 0.0_f64, c.length).into_iter().filter(|r| r.style == "tierPanel").collect();
            let [ramp] = runs[..] else {
                wrong.push(format!("{:+}: {runs:?}", c.dir));
                continue;
            };
            let long: f64 = ramp.last - ramp.first;
            if !(400.0_f64..500.0_f64).contains(&long) {
                wrong.push(format!("{:+}: {long:.0} m", c.dir));
            }
            {
                let run = ramp;
                let mid: f64 = (run.first + run.last) / 2.0_f64;
                for d in [run.first, mid, run.last] {
                    let up: f64 = c.surface_level(d) - c.frame(d).y;
                    println!("{:+} {d:.0}: the ground is {up:.2} m above the rail", c.dir);
                    // The wall of the ramp is there as long as the ground is no lower than this.
                    if up < if d == mid { 0.0_f64 } else { -0.8_f64 } {
                        wrong.push(format!("{:+} {d:.0}: the ground is {up:.2} m above the rail", c.dir));
                    }
                }
                if run.side * c.dir * c.layout_sign(mid) != -1.0_f64 {
                    wrong.push(format!("{:+} {mid:.0}: side {}", c.dir, run.side));
                }
                for i in 0_i32..=20_i32 {
                    let d: f64 = run.first + (run.last - run.first) * f64::from(i) / 20.0_f64;
                    if c.tunnel(d) || !passes(&c, d, nearest_face(&c, &run, run.side, d), 0.0_f64) {
                        wrong.push(format!("{:+} {d:.0}: in the way", c.dir));
                    }
                }
            }
            let at = |run: &Barrier, d: f64| {
                let (f, x) = (c.frame(d), nearest_face(&c, run, run.side, d) * c.layout_sign(d));
                [f.x - f.onto(x) * f.dz, f.z + f.onto(x) * f.dx]
            };
            ends.push(if c.dir > 0.0_f64 { [at(&ramp, ramp.first), at(&ramp, ramp.last)] } else { [at(&ramp, ramp.last), at(&ramp, ramp.first)] });
        }
        SEEN.set(None);
        if let [there, back] = ends[..] {
            for (p, q) in there.iter().zip(back) {
                let off: f64 = (p[0] - q[0]).hypot(p[1] - q[1]);
                if off > 12.0_f64 {
                    wrong.push(format!("{p:.0?} and {q:.0?} are {off:.1} m apart"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// The blue walls go on from the platforms of Onyangoncheon at both ends and on both
    /// sides, clear of every road. The green ones towards Sinchang begin behind them.
    #[test]
    fn blue_walls_stand_at_both_ends_of_onyangoncheon() {
        // Only the app has them.
        if crate::material::WEB_LOOK {
            return;
        }
        let mut wrong: Vec<String> = vec![];
        for c in courses("K1S") {
            let st = c.stations.iter().find(|s| s.stop.code == "P176").unwrap();
            let runs = barriers(&c, 0.0_f64, c.length);
            let blue: Vec<&Barrier> = runs.iter().filter(|r| r.style == "blueFold").collect();
            for way in [-1.0_f64, 1.0_f64] {
                let near = |r: &Barrier| if way > 0.0_f64 { r.first - st.d } else { st.d - r.last };
                let first = blue.iter().map(|r| near(r)).filter(|d| *d > 0.0_f64).fold(f64::INFINITY, f64::min);
                if first > st.half + 8.0_f64 {
                    wrong.push(format!("{:+}: {first:.0} m from the station, towards {way:+}", c.dir));
                }
            }
            if !blue.iter().all(|r| r.side == 0.0_f64) || !runs.iter().any(|g| g.style == "lowGlass" && blue.iter().any(|r| (g.first - r.last).abs() < 0.5_f64 || (r.first - g.last).abs() < 0.5_f64)) {
                wrong.push(format!("{:+}: {blue:?}", c.dir));
            }
            for run in blue {
                for (side, i) in [-1.0_f64, 1.0_f64].into_iter().flat_map(|side| (0_i32..=20_i32).map(move |i| (side, i))) {
                    let d: f64 = run.first + (run.last - run.first) * f64::from(i) / 20.0_f64;
                    if c.tunnel(d) || !passes(&c, d, nearest_face(&c, run, side, d), 0.0_f64) {
                        wrong.push(format!("{:+} {d:.0} {side:+}: in the way", c.dir));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// West of Bugae the two walls stand on their own sides on the ground, from the platforms
    /// on and clear of the trains, whichever way the train goes.
    #[test]
    fn two_walls_stand_west_of_bugae() {
        // Only the app has them.
        if crate::material::WEB_LOOK {
            return;
        }
        let mut wrong: Vec<String> = vec![];
        for c in courses("K1") {
            let st = c.stations.iter().find(|s| s.stop.code == "151").unwrap();
            let west = c.stations.iter().find(|s| s.stop.code == "152").unwrap();
            let way: f64 = if west.d > st.d { 1.0_f64 } else { -1.0_f64 };
            let runs = barriers(&c, 0.0_f64, c.length);
            // To the right of a train for Bupyeong is north.
            for (style, side) in [("brownHead", way), ("paleHead", -way)] {
                let found: Vec<&Barrier> = runs.iter().filter(|r| r.style == style).collect();
                if found.is_empty() || found.iter().any(|r| r.side != side) {
                    wrong.push(format!("{:+} {style}: {found:?}", c.dir));
                }
                let first = found.iter().map(|r| if way > 0.0_f64 { r.first - st.d } else { st.d - r.last }).fold(f64::INFINITY, f64::min);
                if first < st.half || first > st.half + 12.0_f64 {
                    wrong.push(format!("{:+} {style}: {first:.0} m from the station", c.dir));
                }
                for run in found {
                    for i in 0_i32..=20_i32 {
                        let d: f64 = run.first + (run.last - run.first) * f64::from(i) / 20.0_f64;
                        if !passes(&c, d, nearest_face(&c, run, side, d), 0.0_f64) {
                            wrong.push(format!("{:+} {style} {d:.0}: in the way", c.dir));
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// Walls seen from the ends of platforms are of the kind in the photographs there and stand on
    /// the side that these show, whichever way the train goes.
    #[test]
    fn walls_at_platform_ends_are_of_the_kind_seen_there() {
        // Only the app has them.
        if crate::material::WEB_LOOK {
            return;
        }
        // Line, the station, the next one that way, the style, its side on the way there (0 for
        // both), the least length and the style that stood there.
        let seen: [(&str, [&str; 2], &str, f64, f64, &str); 7] = [
            ("K1", ["보산", "동두천"], "curlBoards", 0.0_f64, 700.0_f64, "mint"),
            ("K1", ["온수", "역곡"], "stoneSlots", 1.0_f64, 180.0_f64, "sand"),
            ("K1", ["도원", "제물포"], "slopeSheets", -1.0_f64, 250.0_f64, "sand"),
            ("K4", ["중앙", "한대앞"], "pipeRail", -1.0_f64, 400.0_f64, "ansanBands"),
            ("K4", ["중앙", "한대앞"], "ansanBands", 1.0_f64, 400.0_f64, "pipeRail"),
            ("Kd", ["중앙", "한대앞"], "pipeRail", -1.0_f64, 400.0_f64, "ansanBands"),
            ("Kd", ["중앙", "한대앞"], "ansanBands", 1.0_f64, 400.0_f64, "pipeRail"),
        ];
        let mut wrong: Vec<String> = vec![];
        for (line, names, style, side, least, old) in seen {
            for c in courses(line) {
                let [st, next] = names.map(|name| c.stations.iter().find(|s| s.stop.name == name).unwrap());
                let way: f64 = if next.d > st.d { 1.0_f64 } else { -1.0_f64 };
                let (a, z) = (js::min(st.d, next.d), js::max(st.d, next.d));
                let runs: Vec<Barrier> = barriers(&c, a, z).into_iter().filter(|r| r.first >= a && r.last <= z).collect();
                let turned = |r: &Barrier| r.side * way * c.layout_sign((r.first + r.last) / 2.0_f64);
                let found: Vec<&Barrier> = runs.iter().filter(|r| r.style == style).collect();
                let long: f64 = found.iter().map(|r| r.last - r.first).sum();
                let near = |r: &Barrier| if way > 0.0_f64 { r.first - st.d } else { st.d - r.last };
                let first: f64 = found.iter().map(|r| near(r)).fold(f64::INFINITY, f64::min);
                println!("{line} {:+} {names:?} {style}: {long:.0} m from {first:.0} m on", c.dir);
                if long < least || found.iter().any(|r| turned(r) != side) || first < st.half || first > st.half + 12.0_f64 {
                    wrong.push(format!("{line} {:+} {style}: {found:?}", c.dir));
                }
                for run in found {
                    // Nothing of the former kind is left beside it.
                    let left = |r: &&Barrier| r.style == old && (side == 0.0_f64 || turned(r) == side || r.side == 0.0_f64);
                    if runs.iter().filter(left).any(|r| r.first < run.last - 0.5_f64 && r.last > run.first + 0.5_f64) {
                        wrong.push(format!("{line} {:+} {style}: {old} is still there", c.dir));
                    }
                    for at in [-1.0_f64, 1.0_f64].into_iter().filter(|at| run.side == 0.0_f64 || run.side == *at) {
                        for i in 0_i32..=20_i32 {
                            let d: f64 = run.first + (run.last - run.first) * f64::from(i) / 20.0_f64;
                            if c.tunnel(d) || !passes(&c, d, nearest_face(&c, run, at, d), 0.0_f64) {
                                wrong.push(format!("{line} {:+} {style} {d:.0}: in the way", c.dir));
                            }
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// The lids lie between the ballast and the wall, and below the rail.
    #[test]
    fn troughs_lie_at_the_foot_of_the_low_parapets() {
        let [_, high] = trackside_kr::mesh(Trackside::Trough, Lod::Mid).bounds();
        assert!(DECK + high[1] < -0.1 && high[2] <= LID, "{high:?}");
        SEEN.set(Some(true));
        for c in courses("K2") {
            for side in [-1., 1.] {
                let mut count = 0;
                for run in barriers(&c, 0., c.length) {
                    for d in lids(&c, &run, side) {
                        count += 1;
                        // Inside of the plinth, whose face is 0.17 m from the posts.
                        assert!(js::abs(wall_line(&c, &run, side, d) - lid_line(&c, &run, side, d)) > 0.17 + LID);
                        assert!(d - TROUGH / 2. >= run.first - 1e-6 && d + TROUGH / 2. <= run.last + 1e-6);
                    }
                }
                assert!(count > 300, "{side} {count}");
            }
        }
        for c in ["Kc", "Kf", "Kh", "K4"].into_iter().flat_map(courses) {
            assert!(barriers(&c, 0., c.length).iter().all(|r| [-1., 1.].iter().all(|s| lids(&c, r, *s).is_empty())));
        }
        SEEN.set(None);
    }
    #[test]
    fn every_door_is_in_a_wall_and_out_of_the_way() {
        for c in ["Kf", "Kh"].into_iter().flat_map(courses) {
            let mut count = 0;
            for run in barriers(&c, 0., c.length) {
                for side in [-1., 1.].into_iter().filter(|s| run.side == 0. || run.side == *s) {
                    for d in doors(&c, &run, side) {
                        count += 1;
                        assert!(matches!(run.style, "lime" | "limeTall" | "limeGlass" | "frost"), "{}", run.style);
                        assert!(d > run.first && d < run.last);
                        assert!(passes(&c, d, wall_line(&c, &run, side, d), LEAF));
                        // Seen on viaducts, so a door on a bank is in the wrong place.
                        assert!(rail_decks(&c).iter().any(|s| d > s.a + 20. && d < s.z - 20.), "{d}");
                    }
                }
            }
            assert_eq!(count, DOORS.iter().filter(|p| c.line.code.starts_with(p.0)).count());
        }
    }
}

//! The walls and fences of `noise_again.rs` and the fence before Geumgok against the masts,
//! cases and signal posts that the section of the track draws, and those at Oido against the
//! outer roads of Line 4 when they are seen from the Suin Line.
use super::*;
use crate::scene::rail_signals::places::rails;
use crate::scene::verge::{Barrier, nearest_face};
use crate::seoul::pack;

/// Line, the station next to it, how far from there, and the styles.
type Near = (&'static str, &'static str, f64, &'static [&'static str]);
const NEAR: [Near; 21] = [
    ("K1S", "P176", 1600., &["blueFold"]),
    ("K6", "648", 900., &["tierPanel"]),
    ("Ke", "A07", 700., &["lowFence"]),
    ("Ke", "A072", 700., &["lowFence"]),
    ("K4", "447", 250., &["paleNet"]),
    ("K4", "455", 500., &["darkRib", "low"]),
    ("Kd", "K257", 500., &["darkRib", "low"]),
    ("K4", "456", 500., &["hillWall", "ivyBank"]),
    ("Kd", "K258", 500., &["hillWall", "ivyBank"]),
    ("Kd", "K261", 400., &["limeGreen"]),
    ("Kd", "K249", 500., &["greenFence"]),
    ("Kf", "P133", 1300., &["paleNet", "fieldWall"]),
    ("Kf", "P130", 2800., &["lowFence"]),
    ("Kf", "P135", 250., &["greenFence"]),
    ("Kh", "K413", 700., &["bankNet"]),
    ("Kh", "K417", 1100., &["postFence"]),
    ("Kh", "K418", 4500., &["postFence"]),
    ("Kh", "K419", 900., &["bankNet", "farFence"]),
    ("KfG", "P133", 1300., &["paleNet", "fieldWall"]),
    ("KfG", "P130", 2800., &["lowFence"]),
    ("KfG", "P135", 250., &["greenFence"]),
];
fn runs(c: &Course, &(_, code, far, styles): &Near) -> Vec<Barrier> {
    let Some(st) = c.stations.iter().find(|s| s.stop.code == code && !s.absent) else { return vec![] };
    let beside = |r: &Barrier| (r.first - st.d).abs() < far && (r.last - st.d).abs() < far;
    barriers(c, 0.0_f64, c.length).into_iter().filter(|r| styles.contains(&r.style) && beside(r)).collect()
}

#[test]
fn walls_seen_again_leave_the_masts_and_cases_alone() {
    // Only the app has them.
    if WEB_LOOK {
        return;
    }
    const SECTION: f64 = 60.;
    const LEAST: f64 = 0.02;
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let mut wrong: Vec<String> = vec![];
    SEEN.set(Some(true));
    for near in &NEAR {
        let (line, code, _, styles) = near;
        for c in [1.0_f64, -1.0_f64].into_iter().flat_map(|dir| courses(&data, line, dir)) {
            let name = format!("{line} {code} {:+} shared {}", c.dir, c.line.shared);
            let found = runs(&c, near);
            for style in styles.iter().filter(|s| !found.iter().any(|r| r.style == **s)) {
                wrong.push(format!("{name}: no {style}"));
            }
            for run in found {
                let (mut a, mut drawn, mut masts): (f64, usize, usize) = (run.first, 0, 0);
                let mut best: Option<(f64, String)> = None;
                while a < run.last - 0.01_f64 {
                    let z: f64 = js::min(a + SECTION, run.last);
                    // As `track_section` finds the course that the scenery is built on.
                    let home = Home::of(&c, a, z, common);
                    let [from, to] = home.span(a, z);
                    a = z;
                    let host = &home.course;
                    let mid: f64 = (from + to) / 2.0_f64;
                    let b = Batch::new(host, &kit, "");
                    draw_styled(&b, from, to, run.style);
                    let things = triangles(b, mid);
                    drawn += things.len();
                    let round = [js::max(0.0_f64, from - 8.0_f64), js::min(host.length, to + 8.0_f64)];
                    let around = bodies(host, &kit, round, mid);
                    masts += around.iter().filter(|m| m.mast).count();
                    if let Some((gap, body)) = nearest(&things, &around)
                        && best.as_ref().is_none_or(|b| gap < b.0)
                    {
                        let middle = |k: usize| (body.low[k] + body.high[k]) / 2.0_f64;
                        best = Some((gap, format!("{} at {:.1}, {:.2}", body.kind, middle(0), middle(1))));
                    }
                }
                let text = best.as_ref().map_or("nothing within a metre".into(), |(gap, what)| format!("{gap:.2} m from a {what}"));
                let text = format!("{name} {} {:.0} to {:.0}: {text}", run.style, run.first, run.last);
                println!("{text}; {drawn} triangles, {masts} parts of masts");
                if best.is_some_and(|b| b.0 < LEAST) {
                    wrong.push(text);
                } else if drawn == 0 || masts == 0 {
                    wrong.push(format!("{text}; {drawn} triangles beside {masts} parts of masts"));
                }
            }
        }
    }
    SEEN.set(None);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The trains of the Suin Line see the wall and the creeper at Oido beyond the outer roads
/// that the course of Line 4 has there, and those of Line 4 the other way round.
/// The other line is asked for on the shared map only. A scene takes the roads of another line
/// from `Database::trunk`, which is always on that map, and off it from the side tracks of the
/// map (`other_lines.rs`). The course that a line has off the shared map is that of its own
/// trains, with the road the other way beside it at a usual distance: no other line ever sees it.
#[test]
fn walls_at_oido_stand_beyond_the_outer_roads_of_both_lines() {
    if WEB_LOOK {
        return;
    }
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let yards = pack::yards();
    let mut wrong: Vec<String> = vec![];
    for (line, code, other, there) in [("Kd", "K258", "K4", "456"), ("K4", "456", "Kd", "K258")] {
        let near: Near = (line, code, 500.0_f64, &["hillWall", "ivyBank"]);
        for c in [1.0_f64, -1.0_f64].into_iter().flat_map(|dir| courses(&data, line, dir)) {
            // What the map lays beside a course off the shared map: every road of both lines.
            for run in runs(&c, &near).into_iter().filter(|_| !c.line.shared) {
                let mut least: (f64, f64) = (f64::INFINITY, 0.0_f64);
                for d in js::through(run.first, run.last, 4.0_f64) {
                    let (f, x) = (c.frame(d), nearest_face(&c, &run, run.side, d) * c.layout_sign(d));
                    let (x, z) = (f.x - f.onto(x) * f.dz, f.z + f.onto(x) * f.dx);
                    for &[a, b, u, v] in yards.values().flatten() {
                        let (dx, dz) = (u - a, v - b);
                        let t: f64 = (((x - a) * dx + (z - b) * dz) / js::max(dx * dx + dz * dz, 1e-9_f64)).clamp(0.0_f64, 1.0_f64);
                        let gap: f64 = js::hypot(&[a + t * dx - x, b + t * dz - z]);
                        if gap < least.0 {
                            least = (gap, d);
                        }
                    }
                }
                let text = format!("{line} {:+} {}: {:.2} m from a track of the map at {:.0}", c.dir, run.style, least.0, least.1);
                println!("{text}");
                // Right behind the last of them, not farther.
                if !(2.35_f64..6.5_f64).contains(&least.0) {
                    wrong.push(text);
                }
            }
            for o in [1.0_f64, -1.0_f64].into_iter().flat_map(|dir| courses(&data, other, dir)).filter(|o| o.line.shared) {
                let at: f64 = o.stations.iter().find(|s| s.stop.code == there).unwrap().d;
                let name = format!("{line} {:+} shared {} beside {other} {:+} shared {}", c.dir, c.line.shared, o.dir, o.line.shared);
                let found = runs(&c, &near);
                if found.len() != 2_usize {
                    wrong.push(format!("{name}: {} walls", found.len()));
                }
                for run in found {
                    let mut least: (f64, f64) = (f64::INFINITY, 0.0_f64);
                    for d in js::through(run.first, run.last, 2.0_f64) {
                        let (f, x) = (c.frame(d), nearest_face(&c, &run, run.side, d) * c.layout_sign(d));
                        let (e, y) = cross_section(&o, f.x - f.onto(x) * f.dz, f.z + f.onto(x) * f.dx, at);
                        for axis in rails(&o, e) {
                            let gap: f64 = (y - axis).abs();
                            if gap < least.0 {
                                least = (gap, d);
                            }
                        }
                    }
                    println!("{name} {}: {:.2} m from the middle of a road at {:.0}", run.style, least.0, least.1);
                    if least.0 < 2.35_f64 {
                        wrong.push(format!("{name} {}: {:.2} m at {:.0}", run.style, least.0, least.1));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The posts and the net on the slope before Geumgok.
#[test]
fn the_fence_before_geumgok_leaves_the_masts_and_cases_alone() {
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let mut wrong: Vec<String> = vec![];
    SEEN.set(Some(true));
    for c in [1.0_f64, -1.0_f64].into_iter().flat_map(|dir| courses(&data, "Kf", dir)) {
        let at: f64 = c.stations.iter().find(|s| s.stop.code == "P127").unwrap().d;
        let (mut drawn, mut masts): (usize, usize) = (0, 0);
        for i in 0_i32..6_i32 {
            let d: f64 = at - c.dir * (360.0_f64 - 30.0_f64 * f64::from(i));
            let (a, z): (f64, f64) = (js::min(d, d + c.dir * 30.0_f64), js::max(d, d + c.dir * 30.0_f64));
            let home = Home::of(&c, a, z, common);
            let [from, to] = home.span(a, z);
            let mid: f64 = (from + to) / 2.0_f64;
            let b = Batch::new(&home.course, &kit, "");
            for side in [-1.0_f64, 1.0_f64] {
                super::super::cut_fence::draw_slope(&b, from, to, side, &|d| outer_axis(&home.course, d, side));
            }
            let things = triangles(b, mid);
            let around = bodies(&home.course, &kit, [from - 8.0_f64, to + 8.0_f64], mid);
            drawn += things.len();
            masts += around.iter().filter(|m| m.mast).count();
            if let Some((gap, body)) = nearest(&things, &around) {
                println!("{:+} shared {} {from:.0}: {gap:.2} m from a {}", c.dir, c.line.shared, body.kind);
                if gap < 0.02_f64 {
                    wrong.push(format!("{:+} shared {} {from:.0}: {gap:.2} m from a {}", c.dir, c.line.shared, body.kind));
                }
            }
        }
        if drawn == 0 || masts == 0 {
            wrong.push(format!("{:+} shared {}: {drawn} triangles beside {masts} parts of masts", c.dir, c.line.shared));
        }
    }
    SEEN.set(None);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

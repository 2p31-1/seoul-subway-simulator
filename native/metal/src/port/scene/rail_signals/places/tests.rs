use super::table::{Basis, STATIONS};
use super::*;
use crate::scene::rail_signals::models;
use crate::seoul::network::{Database, departure, seoul_network};
use std::sync::LazyLock;

const LINES: [&str; 9] = ["K1", "K1S", "K4", "Kc", "KcS", "Kd", "Kf", "KfG", "Kh"];
/// Each line there and back.
static COURSES: LazyLock<Vec<[Arc<Course>; 2]>> = LazyLock::new(|| {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let network = seoul_network(&db);
    let course = |key: &str, dir: f64| {
        let line = network.iter().find(|l| l.code == key).unwrap();
        let start = if dir > 0. { 0 } else { line.stops.len() - 1 };
        let (plan, tracks) = departure(&db, key, start, dir, None, None);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    };
    LINES.iter().map(|key| [course(key, 1.), course(key, -1.)]).collect()
});
fn all() -> impl Iterator<Item = &'static Arc<Course>> {
    COURSES.iter().flatten()
}

/// Stations of `more` that get no signal beside the running roads. Those of the running
/// roads themselves come from the block plan and are not counted.
const NONE: &[&str] = &[
    // The double road becomes a single one. There is no other road.
    "K1 전곡",
    "K1 청산",
    "K1 소요산",
    // Two running roads at one island.
    "K1 회기",
    // The plan signals the local and the express pair. Sidings are only known with the
    // land, which is not loaded here.
    "K1 부평",
    // Two running roads. The sidings come with the land here too.
    "Kc 일산",
    // The mains lie 3.6 m from the platform roads. A narrow head between them needs 3.72 m.
    "Kc 양정",
    // One platform road. The roads beside it are drawn as neighbours, not as its own.
    "Kc 지평",
];
/// The third road is only drawn on the shared map.
const SHARED: &[&str] = &["K1 광운대"];

/// Prints how many heads each station got. A road without room gets none.
#[test]
fn every_station_of_the_table_has_signals() {
    let mut bare = vec![];
    for (i, row) in STATIONS.iter().chain(more::MORE).enumerate() {
        let first = i < STATIONS.len();
        let on = |c: &&Arc<Course>| c.line.code.starts_with(row.line) && c.stations.iter().any(|s| s.stop.name == row.name);
        let c = all().find(on).unwrap_or_else(|| panic!("no course calls at {} {}", row.line, row.name));
        let st = c.stations.iter().find(|s| s.stop.name == row.name).unwrap();
        let mut near = sites(c, st.d - 800., st.d + 800.);
        near.retain(|s| c.nearest(s.d).index == st.index);
        let count = |f: &dyn Fn(&Site) -> bool| near.iter().filter(|s| f(s)).count();
        let rest = count(&|s| s.control == Watch::Rest);
        println!(
            "{} {} {}: {} starting, {} shunting, {} repeaters, {} route indicators, {} calling-on",
            c.line.code,
            row.name,
            if row.basis == Basis::Seen { "seen" } else { "rule" },
            count(&|s| matches!(s.kind, Kind::Main { .. })),
            count(&|s| matches!(s.kind, Kind::Shunt { .. })),
            count(&|s| s.kind == Kind::Repeater),
            count(&|s| matches!(s.kind, Kind::RouteRows | Kind::RouteText)),
            count(&|s| s.kind == Kind::Calling),
        );
        let name = format!("{} {}", row.line, row.name);
        let known = !first && NONE.contains(&&*name) || !c.line.shared && SHARED.contains(&&*name);
        if rest == 0 && !known {
            bare.push(name);
        }
        if !row.calling {
            assert_eq!(count(&|s| s.kind == Kind::Calling), 0);
        }
    }
    assert!(bare.is_empty(), "no signals beside the road: {bare:?}");
}

/// Posts, heads and lamps leave the trains on every road their room.
#[test]
fn heads_stand_clear_of_every_road() {
    let kit = crate::material::Surfaces::open();
    let mut wrong = vec![];
    for c in all() {
        for site in sites(c, -200., c.length + 200.) {
            let b = crate::scene::geometry::Batch::new(c, &kit, "");
            let mut lamps = vec![];
            models::draw(&b, &site, &mut |lens| lamps.push((lens.x - site.x).abs() + lens.radius));
            let half = lamps.into_iter().fold(half(&site), js::max);
            let room = c.line.train.width / 2. + half;
            for x in rails(c, site.d) {
                if (x - site.x).abs() < room {
                    wrong.push(format!("{} {:+} {site:?}: road at {x:.2}", c.line.code, c.dir));
                }
            }
            let st = c.nearest(site.d);
            assert!((site.d - st.d).abs() >= platform_reach(c, st, site.d - st.d), "on a platform: {site:?}");
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Whatever repeats or accompanies a signal has that signal ahead of it.
#[test]
fn every_repeater_has_its_signal() {
    for c in all() {
        let plan = WaysidePlan::of(c);
        for site in sites(c, -200., c.length + 200.) {
            let (Watch::With { at } | Watch::Way { at, .. }) = site.control else { continue };
            let mut found = vec![];
            for s in plan.sites_in(at - 0.01, at + 0.01) {
                if let WaysideSite::Signal(h) = s
                    && h.reverse == (site.dir < 0.)
                {
                    found.push(h);
                }
            }
            assert_eq!(found.len(), 1, "{} {:+} {site:?}", c.line.code, c.dir);
            let ahead = (at - site.d) * site.dir;
            if site.kind == Kind::Repeater {
                assert!((80. ..=320.).contains(&ahead), "{site:?}: {ahead} m");
            } else {
                assert_eq!(ahead, 0., "{site:?}");
                let post = plan_head::place(c, found[0], false).unwrap();
                assert!((post.x - site.x).abs() < 0.12, "{} {:+} {site:?}: post at {}", c.line.code, c.dir, post.x);
            }
        }
    }
}

/// A train the other way passes the same signals. Lines whose directions have
/// tracks of their own are not compared.
#[test]
fn both_directions_see_the_same_signals() {
    let mut wrong = vec![];
    for [down, up] in COURSES.iter().filter(|pair| pair[1].track.lane.is_some()) {
        let world = |c: &Arc<Course>| -> Vec<([f64; 2], Site)> {
            let list = sites(c, -200., c.length + 200.);
            let place = |s: Site| {
                let p = c.place(s.d, s.x * c.layout_sign(s.d), 0.);
                ([p.x, p.z], s)
            };
            list.into_iter().map(place).collect()
        };
        let (a, b) = (world(down), world(up));
        // Nothing hangs under a head that found no room up on its post.
        let narrow = |c: &Arc<Course>, p: &[f64; 2], site: &Site| {
            let plan = WaysidePlan::of(c);
            plan.sites.iter().any(|s| {
                let WaysideSite::Signal(h) = s else { return false };
                let q = c.place(h.d, 0., 0.);
                h.reverse == (site.dir > 0.)
                    && js::hypot(&[q.x - p[0], q.z - p[1]]) < 15.
                    && plan_head::applies(c, h)
                    && plan_head::place(c, h, false).is_some_and(|at| !at.tall)
            })
        };
        for (one, other, c, back) in [(&a, &b, down, up), (&b, &a, up, down)] {
            for (p, site) in one {
                // The signals of the plan can stand up to 4.2 m apart, clear of a mast.
                let near = if site.mount == Mount::Shared { 9. } else { 0.3 };
                let same = |o: &&([f64; 2], Site)| {
                    o.1.kind == site.kind && o.1.dir == -site.dir && js::hypot(&[o.0[0] - p[0], o.0[1] - p[1]]) < near
                };
                if !other.iter().any(|o| same(&o)) && !(site.mount == Mount::Shared && narrow(back, p, site)) {
                    wrong.push(format!("{} {:+} {site:?}", c.line.code, c.dir));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} seen one way only: {wrong:#?}", wrong.len());
}

/// Prints the ways with the points they pass, to compare their numbers with those
/// of the simulation.
#[test]
fn ways_part_at_points() {
    for [c, _] in COURSES.iter() {
        for fan in fans(c) {
            println!("{} {} {fan:?}", c.line.code, c.stations[fan.station].stop.name);
            assert!((fan.own as usize) < fan.ways.len());
            let own = &fan.ways[fan.own as usize];
            for (i, way) in fan.ways.iter().enumerate().filter(|(i, _)| *i != fan.own as usize) {
                // It leaves the way of this line at its last point.
                let n = way.len() - 1;
                assert_eq!(way[..n], own[..n], "way {i}");
                assert!(way[n].toe == own[n].toe && way[n].curved != own[n].curved);
            }
        }
    }
}

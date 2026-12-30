use super::table::{Basis, STATIONS};
use super::*;
use crate::scene::rail_signals::models;
use crate::seoul::network::{Database, departure, seoul_network};
use std::sync::LazyLock;

const LINES: [&str; 9] = ["K1", "K1S", "K4", "Kc", "KcS", "Kd", "Kf", "KfG", "Kh"];
/// Each line there and back.
static COURSES: LazyLock<Vec<[Arc<Course>; 2]>> = LazyLock::new(|| courses(&LINES));
pub(super) fn courses(keys: &[&str]) -> Vec<[Arc<Course>; 2]> {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let network = seoul_network(&db);
    let course = |key: &str, dir: f64| {
        let line = network.iter().find(|l| l.code == key).unwrap();
        let start = if dir > 0. || key == "K2" { 0 } else { line.stops.len() - 1 };
        let (plan, tracks) = departure(&db, key, start, dir, None, None);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    };
    keys.iter().map(|key| [course(key, 1.), course(key, -1.)]).collect()
}
fn all() -> impl Iterator<Item = &'static Arc<Course>> {
    COURSES.iter().flatten()
}

/// 장면이 뒤에서 미리 셈하는 동안 여러 스레드가 물어도 하나씩 물은 것과 비트까지 같다.
#[test]
fn heads_do_not_depend_on_who_asks_first() {
    let list = |all: &[Placed]| all.iter().map(|p| format!("{p:?}")).collect::<Vec<_>>();
    let [a, b] = [(); 2].map(|_| courses(&["K1"]).remove(0));
    for (a, b) in a.iter().zip(&b) {
        // 상행 쪽부터, 저마다 따로 묻는다.
        a.track.facing.iter().for_each(|up| drop(plan_posts(&up.0)));
        drop((plan_posts(&a.map()), plan_posts(a)));
        let alone = list(&placed(a));
        let together = std::thread::scope(|s| {
            let ask = [(); 4].map(|_| s.spawn(|| placed(b)));
            ask.map(|job| job.join().unwrap())
        });
        assert!(!alone.is_empty() && together.iter().all(|one| Arc::ptr_eq(one, &together[0])));
        assert_eq!(alone, list(&together[0]));
    }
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
/// The trains of this line start and end on the third road at Gwangwoon Univ., so the signal there
/// is the one of their block plan.
const OWN: &[&str] = &["Kf 광운대"];
/// The third road is only drawn on the shared map.
const SHARED: &[&str] = &["K1 광운대"];

/// The signals are looked for once on each land: not again while a scene lasts, and again when
/// the next one brings its own. The indicators keep their ways meanwhile.
#[test]
fn signals_are_placed_anew_on_other_land() {
    use crate::scene::verge::{land_of_joins, set_verge_land};
    let made = courses(&["K1"]);
    let c = &made[0][0];
    let map = c.map();
    let attach = || {
        for c in [c, &map] {
            set_verge_land(c, land_of_joins(|_, _, _, _| vec![]));
        }
    };
    attach();
    let (all, old) = (placed(c), yards(&map));
    assert!(Arc::ptr_eq(&all, &placed(c)) && Arc::ptr_eq(&old, &yards(&map)), "again on the same land");
    let ways = || all.iter().filter_map(|p| p.straight.map(|way| (p, way))).all(|(p, way)| straight(c, p.site.d, p.site.dir) == Some(way));
    assert!(ways());
    attach();
    assert!(ways(), "lost before they were placed anew");
    assert!(!Arc::ptr_eq(&all, &placed(c)), "the signals of the scene before");
    assert!(!Arc::ptr_eq(&old, &yards(&map)), "the yards of the scene before");
    assert!(ways());
}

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
        if OWN.contains(&&*name) {
            assert!(mains(c).iter().any(|(h, _)| h.station == st.index), "{name}: no signal of the block plan");
        } else if rest == 0 && !known {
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
    let (mut seen, mut wrong) = (0_usize, vec![]);
    for c in all() {
        for site in sites(c, -200., c.length + 200.) {
            let b = crate::scene::geometry::Batch::new(c, &kit, "");
            let mut lamps = vec![];
            seen += 1;
            models::draw(&b, &site, &mut |lens| lamps.push((lens.x - site.x).abs() + lens.radius));
            let half = lamps.into_iter().fold(half(&site), js::max);
            let room = c.line.train.width / 2. + half;
            for x in plan_head::roads(c, site.d, site.base + 0.27) {
                if (x - site.x).abs() < room {
                    wrong.push(format!("{} {:+} {site:?}: road at {x:.2}", c.line.code, c.dir));
                }
            }
            let st = c.nearest(site.d);
            assert!((site.d - st.d).abs() >= drawn_reach(c, st, site.d - st.d), "on a platform: {site:?}");
        }
    }
    assert!(seen > 0 && wrong.is_empty(), "{seen} {wrong:#?}");
}

/// The second road of Daegok has one post towards Neunggok for both signals, and no
/// shunting signal stands there by itself.
#[test]
fn shunting_signals_share_the_post_at_daegok() {
    for [down, up] in courses(&["Ki", "Kc"]) {
        for c in [&down, &up] {
            let st = c.stations.iter().find(|s| s.stop.name == "대곡").unwrap();
            // South of the platforms, whichever way this course runs.
            let near = |s: &Site| c.nearest(s.d).index == st.index && (s.d - st.d) * c.dir > 0. && s.dir == c.dir;
            let all: Vec<Site> = sites(c, st.d - 800., st.d + 800.).into_iter().filter(|s| near(s)).collect();
            let shunts: Vec<&Site> = all.iter().filter(|s| matches!(s.kind, Kind::Shunt { .. })).collect();
            let name = format!("{} {:+}", c.line.code, c.dir);
            println!("{name}: {shunts:?}");
            assert!(shunts.iter().all(|s| s.mount == Mount::Shared), "{name}: {shunts:?}");
            if c.line.code == "Kc" {
                // Its own trains pass on the first road.
                let posts = all.iter().filter(|s| matches!(s.kind, Kind::Main { .. }) && s.mount == Mount::Post).count();
                assert_eq!(shunts.len(), posts, "{name}");
            } else {
                assert_eq!(shunts.len(), 1, "{name}");
            }
            for site in shunts {
                let room = c.line.train.width / 2. + half(site) + 0.02;
                assert!(rails(c, site.d).iter().all(|x| (x - site.x).abs() >= room), "{name}: {site:?}");
            }
        }
    }
}

/// That post is the same from both lines: as many lamps, at one height left of the same
/// road, with the same things on it, and no second signal for the road. It is also at one
/// place, unless that is on the platform of the longer trains. Then it stands beyond.
#[test]
fn both_lines_see_one_post_at_daegok() {
    let lines = courses(&["Ki", "Kc", "KcS"]);
    // What is on the post, and where that is in the world.
    type Seen = Vec<(Kind, [f64; 3])>;
    let world = |c: &Course, s: &Site| {
        let p = c.place(s.d, s.x * c.layout_sign(s.d), 0.);
        (s.kind, [p.x, c.frame(s.d).y + s.low, p.z])
    };
    let ki = &lines[0][0];
    let plan = WaysidePlan::of(ki);
    let own = plan.sites.iter().find_map(|s| match s {
        WaysideSite::Signal(h) if laden(ki, h) => Some(*h),
        _ => None,
    });
    let h = own.expect("no signal at Daegok");
    let at = plan_head::place(ki, &h, false).unwrap();
    let main = plan_head::site(ki, &h, at, lamps(ki, &h), plan_head::MAIN);
    assert_eq!(main.kind, Kind::Main { lamps: 4 });
    let hung = sites(ki, h.d - 0.01, h.d + 0.01).into_iter().filter(|s| s.mount == Mount::Shared && s.dir == main.dir);
    let expected: Seen = std::iter::once(main.clone()).chain(hung).map(|s| world(ki, &s)).collect();
    let kinds: Vec<Kind> = expected.iter().map(|s| s.0).collect();
    assert_eq!(kinds, [Kind::Main { lamps: 4 }, Kind::RouteText, Kind::Shunt { low: false, route: false }]);
    for c in lines[1..].iter().flatten() {
        let name = format!("{} {:+}", c.line.code, c.dir);
        let Some(st) = c.stations.iter().find(|s| s.stop.name == "대곡") else { continue };
        let near: Vec<Placed> = placed(c).iter().filter(|p| (p.site.d - st.d).abs() < 400.).cloned().collect();
        let host = near.iter().find(|p| {
            let (kind, q) = world(c, &p.site);
            kind == expected[0].0 && p.site.control == Watch::Rest && js::hypot(&[q[0] - expected[0].1[0], q[2] - expected[0].1[2]]) < 60.
        });
        let host = host.unwrap_or_else(|| panic!("{name}: no post near that of the Seohae line: {near:#?}"));
        let [x, _, z] = expected[0].1;
        let (there, _) = cross_section(c, x, z, host.site.d);
        let reach = drawn_reach(c, st, there - st.d) + 1.2;
        println!("{name}: {:.1} m along from the post of the Seohae line, platform to {reach:.1} m", host.site.d - there);
        let room = drawn_reach(c, st, host.site.d - st.d) + 1.2;
        assert!((host.site.d - st.d) * (there - st.d) > 0. && (host.site.d - st.d).abs() >= room - 0.05, "{name}: {host:?}");
        // Where it stands clear of the platform here nothing moves it.
        let moved = (there - st.d).abs() < reach;
        assert_eq!((host.site.d - there).abs() > 0.3, moved, "{name}: {host:?}");
        assert!(((host.site.x - host.road).abs() - main.x.abs()).abs() < 0.3, "{name}: {host:?}");
        // The others are where the first one has gone.
        let [px, _, pz] = world(c, &host.site).1;
        assert_eq!(host.site.plate, main.plate, "{name}");
        let post: Vec<&Placed> = near.iter().filter(|p| (p.site.d - host.site.d).abs() < 0.3 && (p.site.x - host.site.x).abs() < 0.2).collect();
        assert_eq!(post.len(), expected.len(), "{name}: {post:#?}");
        for (p, (kind, q)) in post.iter().zip(&expected) {
            let (found, r) = world(c, &p.site);
            assert_eq!(found, *kind, "{name}");
            let off = js::hypot(&[(r[0] - px) - (q[0] - x), r[1] - q[1], (r[2] - pz) - (q[2] - z)]);
            assert!(off < 0.3, "{name}: {kind:?} is {off} m away");
        }
        let same = |p: &&Placed| {
            matches!(p.site.kind, Kind::Main { .. }) && p.site.dir == host.site.dir && (p.road - host.road).abs() < 1.5 && (p.site.d - host.site.d).abs() < 100.
        };
        assert_eq!(near.iter().filter(same).count(), 1, "{name}: two signals for one road");
    }
}

/// No signal of the block plan stands along a platform as it is drawn, on any line and either
/// way. The ends are those of the course that the station is built on, brought here over the
/// ground. The lamps turn red where the post is, for both read the distance of the plan.
#[test]
fn signals_stand_beyond_the_platforms_that_are_drawn() {
    use crate::scene::lane_station::on_map;
    use crate::scene::turnout::{platform_end, platform_reach};
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let keys: Vec<String> = seoul_network(&db).iter().map(|l| l.code.to_string()).collect();
    let keys: Vec<&str> = keys.iter().map(|k| &**k).collect();
    let (mut wrong, mut longer, mut seen) = (vec![], vec![], 0);
    for c in courses(&keys).iter().flatten() {
        let plan = WaysidePlan::of(c);
        for st in c.stations.iter().filter(|st| !st.absent) {
            let stand = on_map(c, st);
            let (home, there) = stand.as_ref().map_or((c, st), |s| (&s.home.course, &s.st));
            let ends = [-1., 1.].map(|side| {
                let p = home.frame(platform_end(home, there, side));
                let near = [-1., 1.].map(|way| cross_section(c, p.x, p.z, st.d + way * there.half).0);
                near.into_iter().min_by(|a, b| {
                    let off = |d: f64| js::hypot(&[c.frame(d).x - p.x, c.frame(d).z - p.z]);
                    off(*a).total_cmp(&off(*b))
                }).unwrap()
            });
            let (a, z) = (js::min(ends[0], ends[1]), js::max(ends[0], ends[1]));
            let name = format!("{} {:+} {}", c.line.code, c.dir, st.stop.name);
            let own = [-1., 1.].map(|side| platform_reach(c, st, side));
            let more = js::max(st.d - a - own[0], z - st.d - own[1]);
            if more > 5. {
                longer.push(format!("{name}: {more:.1} m"));
            }
            for site in &plan.sites {
                let WaysideSite::Signal(h) = site else { continue };
                if h.d > a && h.d < z {
                    wrong.push(format!("{name}: {:?} {:+.1} m, platform {:+.1} to {:+.1} m", h.role, h.d - st.d, a - st.d, z - st.d));
                }
                seen += 1;
            }
        }
    }
    println!("platforms longer than those of the line itself: {longer:#?}");
    assert!(seen > 0 && wrong.is_empty(), "{wrong:#?}");
    // Without these the test would say nothing about lines that share a platform.
    for name in ["Ki +1 대곡", "Ki -1 대곡"] {
        assert!(longer.iter().any(|l| l.starts_with(name)), "{name}: {longer:#?}");
    }
}

/// A low shunting signal stands left of its road shortly before the starting signal at
/// Incheon and Oido, at one place from both ways.
#[test]
fn low_shunting_signals_stand_beside_the_starting_ones() {
    for (key, name, coming) in [("K1", "인천", true), ("K4", "오이도", false)] {
        for c in COURSES.iter().flatten().filter(|c| c.line.code == key) {
            let st = c.stations.iter().find(|s| s.stop.name == name).unwrap();
            let low = Kind::Shunt { low: true, route: false };
            // The road that the trains come in on, or that they leave on, as `c` has it.
            let road = |d: f64| if coming == (c.dir > 0.) { 0. } else { gap_at(c, d) };
            let near: Vec<Placed> = placed(c).iter().filter(|p| (p.site.d - st.d).abs() < 200. && p.site.dir * c.dir < 0.).cloned().collect();
            let found: Vec<&Placed> = near.iter().filter(|p| p.site.kind == low && (p.road - road(p.site.d)).abs() < 1.).collect();
            assert_eq!(found.len(), 1, "{name} {:+}: {near:#?}", c.dir);
            let site = &found[0].site;
            assert!((site.x - found[0].road) * site.dir < 0., "{site:?}");
            let mut mains: Vec<f64> = mains(c).iter().filter(|(h, _)| h.reverse == (site.dir < 0.)).map(|(h, _)| h.d).collect();
            mains.extend(near.iter().filter(|p| matches!(p.site.kind, Kind::Main { .. }) && (p.road - found[0].road).abs() < 1.).map(|p| p.site.d));
            let ahead = |d: &f64| (0. ..17.).contains(&((d - site.d) * site.dir));
            assert!(mains.iter().any(ahead), "{name} {:+}: {site:?} {mains:?}", c.dir);
        }
    }
}

/// Bubal and Hanyang Univ. at Ansan have a post with a shunting signal, under the number
/// that a photograph shows, and only the first one an indicator, one with letters.
#[test]
fn shunting_signals_hang_at_bubal_and_ansan() {
    for (key, name, number, route) in [("Kh", "부발", "3", true), ("Kd", "한대앞", "4", false)] {
        for c in COURSES.iter().flatten().filter(|c| c.line.code == key) {
            let map = c.map();
            let st = map.stations.iter().find(|s| s.stop.name == name).unwrap();
            let h = planned(&map).into_iter().find(|h| laden(&map, h) && h.station == st.index).unwrap();
            let at = plan_head::place(&map, &h, false).unwrap();
            let main = plan_head::site(&map, &h, at, lamps(&map, &h), plan_head::MAIN);
            assert_eq!(main.kind, Kind::Main { lamps: if route { 4 } else { 3 } }, "{name}");
            assert_eq!(main.plate.map(|p| p.text).as_deref(), Some(number), "{name}");
            // The same way whichever way this course runs.
            let st = c.stations.iter().find(|s| s.stop.name == name).unwrap();
            let near = sites(c, st.d - 400., st.d + 400.).into_iter().filter(|s| s.control != Watch::Rest && s.mount == Mount::Shared);
            let hung: Vec<Site> = near.filter(|s| c.nearest(s.d).index == st.index && (s.d - st.d) * c.dir > 0. && s.dir == c.dir).collect();
            let kinds: Vec<Kind> = hung.iter().map(|s| s.kind).collect();
            let shunt = Kind::Shunt { low: false, route: false };
            assert_eq!(kinds, if route { vec![Kind::RouteText, shunt] } else { vec![shunt] }, "{name} {:+}: {hung:?}", c.dir);
        }
    }
}

/// Road 4 of Sangbong has two arrows under its starting signal, seen from both ways, and
/// one is lit at most.
#[test]
fn arrows_hang_at_sangbong() {
    use crate::scene::rail_signals::{Display, state};
    for key in ["Kf", "KfG"] {
        for c in COURSES.iter().flatten().filter(|c| c.line.code == key) {
            let st = c.stations.iter().find(|s| s.stop.name == "상봉").unwrap();
            let all: Vec<Site> = sites(c, 0., c.length).into_iter().filter(|s| s.kind == Kind::RouteArrows).collect();
            let name = format!("{key} {:+}: {all:?}", c.dir);
            let own: Vec<&Site> = all.iter().filter(|s| s.control != Watch::Rest).collect();
            assert_eq!(own.len(), 1, "{name}");
            // Towards Cheongnyangni, whichever way this course runs.
            assert!(all.iter().all(|s| c.nearest(s.d).index == st.index && s.dir * c.dir < 0.), "{name}");
            for way in [None, Some(0), Some(2)] {
                let shown = Display { way, ..Display::default() };
                let lit = [0, 2].map(|i| state::colour(super::super::Bulb::Row(i), &shown).is_some());
                assert_eq!(lit, [way == Some(0), way == Some(2)]);
            }
        }
    }
}

/// 상봉에서 경춘선 옆 중앙선 상행의 출발신호기는 경춘선의 전주 줄에서 멀다. 전주의 간격이 바뀌어도 경춘선의 장면에 선다.
#[test]
fn the_signal_of_the_line_beside_stands_at_sangbong() {
    for c in COURSES.iter().flatten().filter(|c| c.line.code == "Kf") {
        let st = c.stations.iter().find(|s| s.stop.name == "상봉").unwrap();
        let near = sites(c, st.d - 400., st.d + 400.).into_iter();
        let far: Vec<Site> = near.filter(|s| s.control == Watch::Rest && matches!(s.kind, Kind::Main { .. }) && !by_own_roads(c, s.d, s.x)).collect();
        assert_eq!(far.len(), 1, "{:+}: {far:?}", c.dir);
    }
}

/// Line 4 leaves Geumjeong for Sanbon at a signal of three lamps with the sign of the
/// changeover, an indicator and three low lamps next to it, whichever way the course runs.
#[test]
fn line_four_changes_over_at_geumjeong() {
    for c in COURSES.iter().flatten().filter(|c| c.line.code == "K4") {
        let st = c.stations.iter().find(|s| s.stop.name == "금정").unwrap();
        let starts = |h: &Signal| h.role == SignalRole::Departure && h.station == st.index && h.reverse == (c.dir < 0.);
        let h = planned(c).into_iter().find(|h| starts(h) && plan_head::applies(c, h)).unwrap();
        let at = plan_head::place(c, &h, false).unwrap();
        let main = plan_head::site(c, &h, at, lamps(c, &h), plan_head::MAIN);
        assert_eq!(main.kind, Kind::Main { lamps: 3 });
        assert_eq!(main.plate, Some(Plate { text: "ATS".into(), dark: false }));
        let near: Vec<Site> = sites(c, h.d - 20., h.d + 20.).into_iter().filter(|s| s.dir == main.dir).collect();
        assert!(near.iter().any(|s| s.kind == Kind::RouteText && s.mount == Mount::Shared), "{near:?}");
        let low: Vec<&Site> = near.iter().filter(|s| s.kind == Kind::Shunt { low: true, route: true }).collect();
        assert_eq!(low.len(), 1, "{near:?}");
        assert!((0.1..17.).contains(&((h.d - low[0].d) * main.dir)) && low[0].control == Watch::Rest, "{low:?}");
    }
}
/// Three lamps and no indicator, as in the photographs of these roads.
#[test]
fn no_indicator_where_none_was_seen() {
    for (key, name, way) in [("K4", "오이도", -1.), ("Kc", "회기", 1.), ("Kd", "한대앞", 1.)] {
        for c in COURSES.iter().flatten().filter(|c| c.line.code == key) {
            let st = c.stations.iter().find(|s| s.stop.name == name).unwrap();
            let dir = way * c.dir;
            let starts = |h: &Signal| h.role == SignalRole::Departure && h.station == st.index && h.reverse == (dir < 0.);
            let h = planned(c).into_iter().find(|h| starts(h) && plan_head::applies(c, h)).unwrap();
            assert_eq!(lamps(c, &h), 3, "{name} {:+}", c.dir);
            let hung = sites(c, h.d - 0.01, h.d + 0.01).into_iter().filter(|s| s.dir == dir && s.mount == Mount::Shared);
            assert!(hung.into_iter().all(|s| matches!(s.kind, Kind::Shunt { .. })), "{name} {:+}", c.dir);
        }
    }
}
/// The starting signals that were measured in pictures stand there, for every line on those
/// rails and both ways, beyond the platform and left of their road with a head on a post.
#[test]
fn starting_signals_stand_where_they_were_seen() {
    if !super::table::STARTING_AS_SEEN {
        return;
    }
    let (mut wrong, mut seen) = (vec![], 0);
    for (key, name, way, far) in [
        ("Kf", "춘천", -1., 223.),
        ("Kf", "가평", -1., 248.),
        ("Kf", "가평", 1., 248.),
        ("Kf", "청평", -1., 215.),
        ("Kf", "평내호평", -1., 188.),
        ("Kh", "부발", 1., 165.),
        ("Kf", "김유정", -1., 270.),
        ("Kf", "사릉", -1., 245.),
        ("Kf", "퇴계원", -1., 275.),
        ("Kh", "삼동", 1., 155.),
        ("Kh", "곤지암", 1., 145.),
        ("Kh", "이천", 1., 190.),
    ] {
        for c in all().filter(|c| c.line.code.starts_with(key)) {
            let Some(st) = c.stations.iter().find(|s| s.stop.name == name) else { continue };
            let dir: f64 = way * c.dir;
            let starts = |h: &Signal| h.role == SignalRole::Departure && h.station == st.index && h.reverse == (dir < 0.);
            let case = format!("{} {:+} {name} {way:+}", c.line.code, c.dir);
            let Some(h) = planned(c).into_iter().find(starts) else {
                wrong.push(format!("{case}: none"));
                continue;
            };
            seen += 1;
            let u: f64 = (h.d - st.d) * dir;
            // `clear_post` moves it this far at most.
            if (u - far).abs() > 4.3 || u < drawn_reach(c, st, dir) + 5. {
                wrong.push(format!("{case}: {u:.1} m from the middle"));
            }
            if plan_head::applies(c, &h) {
                let at = plan_head::place(c, &h, false);
                println!("{case}: {u:.1} m, tall {:?}", at.map(|p| p.tall));
                if at.is_none() {
                    wrong.push(format!("{case}: no room for a head"));
                }
            }
        }
    }
    assert!(seen >= 12 && wrong.is_empty(), "{seen} {wrong:#?}");
}
/// A repeater in a tunnel hangs on the wall where that is known, within reach of it.
#[test]
fn repeaters_hang_on_the_walls_of_tunnels() {
    let mut count = [0, 0];
    for c in all() {
        for site in sites(c, 0., c.length).iter().filter(|s| s.kind == Kind::Repeater) {
            count[(site.mount == Mount::Wall) as usize] += 1;
            // 어느 방향에서 읽어도 굴 어귀에 걸치지 않는다.
            assert_eq!(c.tunnel(site.d - 0.9), c.tunnel(site.d + 0.9), "{} {:+} {site:?}", c.line.code, c.dir);
            if site.mount == Mount::Wall {
                assert!(c.tunnel(site.d) && (0.2..1.4).contains(&site.top), "{} {:+} {site:?}", c.line.code, c.dir);
            }
        }
    }
    println!("{count:?} repeaters on posts and on walls");
    assert!(count.iter().all(|n| *n > 0), "{count:?} repeaters on posts and on walls");
}

/// The road that a head of the plan is for, where it is not that of the train itself: as the
/// models of the fork lay it or, on the shared map, where the gaps have it.
fn road_of(c: &Course, h: &Signal, second: bool) -> Option<[f64; 2]> {
    if !c.line.shared {
        return crate::scene::wayside::laid_road(c, h.d, h.reverse, second);
    }
    if second { plan_head::second_road(c, h.d, h.reverse) } else { h.reverse.then(|| plan_head::back_road(c, h.d)) }
}
/// Whether there is a second road for the same way, with heads of its own.
fn four_roads(c: &Course, d: f64) -> bool {
    siding_at(c, d).abs() >= 4.14 && [false, true].iter().all(|o| gyeongin_road(c, d, *o).is_some())
}

/// Around the fork south of Guro and Guil every head stands beside a road that is drawn
/// there, at the height of its rails. So do those of the second road each way. Where the
/// models lay the road by itself it is left of that one, and not only beside any. It is
/// right of it only where another road leaves no room for the narrowest head on the left.
#[test]
fn heads_stand_at_the_rails_of_their_road_around_guil() {
    use crate::scene::wayside::drawn_roads;
    let (mut wrong, mut seconds, mut laid) = (vec![], [0, 0], [0, 0]);
    for (i, c) in courses(&["K1", "K1S", "K1D", "K1G"]).iter().flatten().enumerate() {
        for h in planned(c).iter().filter(|h| plan_head::applies(c, h)) {
            let paired = four_roads(c, h.d);
            for adjacent in [false, true].into_iter().filter(|a| !a || paired) {
                let Some(at) = plan_head::place(c, h, adjacent) else { continue };
                let up = plan_head::site(c, h, at, 3, plan_head::MAIN).base + 0.27;
                let roads = drawn_roads(c, h.d, up);
                if roads.is_empty() {
                    continue;
                }
                let by = |q: &[f64; 2]| (q[0] - at.x).abs() < 2.6 && (q[1] - up).abs() < 0.3;
                let name = format!("{} {:+} {:.0} {:?} reverse {} second {adjacent}: {:.2} up {up:.2}", c.line.code, c.dir, h.d, h.role, h.reverse, at.x);
                println!("{name}");
                if !roads.iter().chain([&[0., 0.]]).any(by) {
                    wrong.push(format!("{name}, roads {roads:.2?}"));
                }
                if let Some([x, y]) = road_of(c, h, adjacent) {
                    laid[i % 2] += 1;
                    // The models draw it there as well.
                    if !roads.iter().any(|q| (q[0] - x).abs() < 1. && (q[1] - y).abs() < 0.3) {
                        wrong.push(format!("{name}: no road at {x:.2} up {y:.2}, but {roads:.2?}"));
                    }
                    let left = (at.x - x) * if h.reverse { 1. } else { -1. };
                    let all = plan_head::roads(c, h.d, y);
                    let way = if h.reverse { -1. } else { 1. };
                    let full = fit(c, h.d, x, way, plan_head::SLIM, plan_head::COACH, &all).is_none();
                    if full {
                        println!("  no room on the left of {x:.2}: {all:.2?}");
                    }
                    let left = if full { -left } else { left };
                    if !(1.7..2.6).contains(&left) || (up - y).abs() > 0.05 {
                        wrong.push(format!("{name}: its own road is at {x:.2} up {y:.2}"));
                    }
                }
                if adjacent {
                    seconds[i % 2] += 1;
                    let clear = |q: &[f64; 2]| (q[0] - at.x).abs() >= c.line.train.width / 2. + plan_head::SLIM;
                    assert!(roads.iter().all(clear), "{name}, roads {roads:.2?}");
                }
            }
        }
    }
    assert!(seconds.iter().chain(&laid).all(|n| *n > 0), "{seconds:?} {laid:?}");
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Whether a post whose foot stands `foot` above the rails of the course is in the way of the
/// `road`, [to the side, above]. Only a road more than `STOREY` over or under the foot is that
/// of another storey of the viaduct.
fn fouls(road: [f64; 2], x: f64, foot: f64, room: f64) -> bool {
    const STOREY: f64 = 5.5;
    (road[1] - foot).abs() <= STOREY && (road[0] - x).abs() < room
}

/// The fork south of Guro and Guil lay roads that `rails` does not have.
#[test]
fn heads_stand_clear_of_the_roads_of_guro_and_guil() {
    use crate::scene::wayside::all_drawn_roads;
    let (mut wrong, mut seen) = (vec![], 0);
    for c in all().filter(|c| c.line.code.starts_with("K1")) {
        // The metro heads of `mains` hang on the rails of the course.
        let foot = |h: &Signal| plan_head::place(c, h, false).map_or(0., |at| plan_head::site(c, h, at, 3, plan_head::MAIN).base);
        let plan = mains(c).into_iter().map(|(h, x)| (h.d, x, if plan_head::applies(c, &h) { foot(&h) } else { 0. }, plan_head::SLIM));
        let more = sites(c, 0., c.length).into_iter().map(|s| (s.d, s.x, s.base, half(&s)));
        for (d, x, foot, half) in plan.chain(more) {
            for road in all_drawn_roads(c, d) {
                seen += 1;
                if fouls(road, x, foot, c.line.train.width / 2. + half) {
                    wrong.push(format!("{} {:+} {d:.1}: post at {x:.2}, road at {:.2}", c.line.code, c.dir, road[0]));
                }
            }
        }
    }
    assert!(seen > 0);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A post set close beside a road of its own storey is caught; only another storey is let be.
#[test]
fn a_post_beside_a_road_of_guil_on_its_own_storey_is_caught() {
    use crate::scene::wayside::all_drawn_roads;
    let mut seen = 0;
    for c in all().filter(|c| c.line.code.starts_with("K1")) {
        let room = c.line.train.width / 2. + plan_head::SLIM;
        for d in (0..c.length as usize).step_by(100).map(|d| d as f64) {
            for road in all_drawn_roads(c, d) {
                seen += 1;
                let (x, y) = (road[0] + 1.2, road[1]);
                assert!(fouls(road, x, y, room));
                assert!(fouls(road, x, y - 5.4, room) && fouls(road, x, y + 5.4, room));
                assert!(!fouls(road, x, y - 5.6, room) && !fouls(road, x, y + 8.75, room));
            }
        }
    }
    assert!(seen > 0, "no road of the fork was met");
}

/// Those roads move a post, but take no head away: neither one of the plan nor the second
/// one on the Gyeongin Line, which `wayside.rs` leaves out within 0.6 m of the first.
#[test]
fn no_head_is_lost_beside_the_roads_of_guro_and_guil() {
    let (mut moved, mut lost) = (0, vec![]);
    for c in courses(&["K1", "K1S", "K1D", "K1G"]).iter().flatten() {
        for h in planned(c).iter().filter(|h| plan_head::applies(c, h)) {
            let drawn = drawn_beside(c, h.d);
            if drawn.is_empty() {
                continue;
            }
            let usual = |adjacent| post_position(c, h.d, h.reverse, plan_head::SLIM, 3.8, adjacent);
            let ([a, b], both) = ([false, true].map(usual), [false, true].map(|second| plan_head::place(c, h, second)));
            let [p, q] = both.map(|at| at.map(|at| at.x));
            // As `wayside.rs` draws them.
            let two = both[0].zip(both[1]).is_some_and(|(p, q)| plan_head::apart(p, q));
            let apart = |a: Option<f64>, b: Option<f64>| a.zip(b).is_some_and(|(a, b)| (a - b).abs() > 0.6);
            // Only four roads have second heads, and the shuttle to Gwangmyeong has two.
            if a.is_some() && p.is_none() || four_roads(c, h.d) && apart(a, b) && !two {
                lost.push(format!("{} {:+} {h:?}: {a:?} {b:?}, now {p:?} {q:?}", c.line.code, c.dir));
            }
            if apart(a, p) {
                moved += 1;
                // With room for a coach that leans and swings out, est.
                let clear = |x: f64| drawn.iter().all(|road| (road - x).abs() >= c.line.train.width / 2. + plan_head::SLIM + 0.4);
                // Or the old place was not left of the road that the head is for.
                let s = if h.reverse { 1. } else { -1. };
                let astray = |x: f64| road_of(c, h, false).is_some_and(|q| !(1.7..2.6).contains(&((x - q[0]) * s)) || q[1].abs() > 0.3);
                assert!(!a.is_some_and(|x| clear(x) && !astray(x)), "{} {:+} {h:?}: moved without need", c.line.code, c.dir);
            }
        }
    }
    // On the shared map `post_position` knows these roads itself, and no post has to move.
    assert!(moved > 0 || all().filter(|c| c.line.code.starts_with("K1")).all(|c| c.line.shared));
    assert!(lost.is_empty(), "{lost:#?}");
}

/// Whatever repeats or accompanies a signal has that signal ahead of it.
#[test]
fn every_repeater_has_its_signal() {
    let mut seen = [0_usize; 2];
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
            seen[usize::from(site.kind == Kind::Repeater)] += 1;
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
    assert!(seen.iter().all(|n| *n > 0), "{seen:?} beside signals and repeaters");
}

/// A train the other way passes the same signals. Lines whose directions have
/// tracks of their own are not compared.
#[test]
fn both_directions_see_the_same_signals() {
    let (mut seen, mut wrong) = (0_usize, vec![]);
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
                seen += 1;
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
    assert!(seen > 0, "no line has both ways on one track");
    assert!(wrong.is_empty(), "{} seen one way only: {wrong:#?}", wrong.len());
}

/// The shunting signals of two directions by station, and what one of them does not have
/// at the same place as the other. `only` leaves out the other stations.
fn shunting(down: &Arc<Course>, up: &Arc<Course>, only: Option<&str>) -> (std::collections::BTreeMap<String, [usize; 2]>, Vec<String>) {
    let list = |c: &Arc<Course>| -> Vec<([f64; 3], Site, String)> {
        let all = sites(c, -200., c.length + 200.).into_iter().filter(|s| matches!(s.kind, Kind::Shunt { .. }));
        let world = all.map(|s| {
            let p = c.place(s.d, s.x * c.layout_sign(s.d), 0.);
            let name = c.nearest(s.d).stop.name.clone();
            ([p.x, c.frame(s.d).y + s.low, p.z], s, name)
        });
        world.filter(|s| only.is_none_or(|name| s.2 == name)).collect()
    };
    let both = [list(down), list(up)];
    let mut count: std::collections::BTreeMap<String, [usize; 2]> = Default::default();
    let mut wrong = vec![];
    for (i, way) in ["down", "up"].into_iter().enumerate() {
        for (p, site, name) in &both[i] {
            count.entry(name.clone()).or_default()[i] += 1;
            // Under a signal of the plan it moves with that, 4.2 m at most each way.
            let near = if site.mount == Mount::Shared && site.control != Watch::Rest { 8.6 } else { 0.3 };
            let mut off = f64::INFINITY;
            for (q, o, _) in &both[1 - i] {
                if o.kind == site.kind && o.mount == site.mount && o.dir == -site.dir && (q[1] - p[1]).abs() < 0.5 {
                    off = js::min(off, js::hypot(&[q[0] - p[0], q[2] - p[2]]));
                }
            }
            if off >= near {
                wrong.push(format!("{} {name}, on the way {way}: the nearest is {off:.2} m off, {site:?}", down.line.code));
            }
        }
    }
    (count, wrong)
}
/// The same by station and for shunting signals alone, the Seohae line and Oryu-dong
/// included. The test above passes over the lines whose directions have tracks of their
/// own, and K1 is one of them (`l1::MOVED`). Oryu-dong is compared on the shared course
/// that the scene of the other lines has. What the two trains of K1 itself see lies on
/// two alignments, and is only printed.
#[test]
fn shunting_signals_are_the_same_both_ways() {
    let more = courses(&["Ki"]);
    let mut wrong = vec![];
    let mut compared = vec![];
    for [down, up] in COURSES.iter().chain(&more) {
        if up.track.lane.is_none() {
            continue;
        }
        let (count, off) = shunting(down, up, None);
        println!("{}: {count:?}", down.line.code);
        compared.push(down.line.code.as_str());
        wrong.extend(off);
    }
    assert!(compared.contains(&"Kc") && compared.contains(&"Ki"), "{compared:?}");
    let [down, up] = &COURSES[0];
    let (count, off) = shunting(down, up, Some("오류동"));
    println!("K1 as it runs: {count:?}, {} not within 0.3 m: {off:#?}", off.len());
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let [down, up] = [1., -1.].map(|dir| {
        let start = if dir > 0. { 0 } else { down.stations.len() - 1 };
        let (plan, tracks) = crate::seoul::network::make_departure(&db, "K1", start, dir, None, None, true);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    });
    assert!(up.track.lane.is_some());
    let (count, off) = shunting(&down, &up, Some("오류동"));
    println!("K1 on the shared course: {count:?}");
    assert!(count.get("오류동").is_some_and(|n| n[0] > 0 && n[0] == n[1]), "Oryu-dong: {count:?}");
    wrong.extend(off);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Prints the ways with the points they pass, to compare their numbers with those
/// of the simulation.
#[test]
fn ways_part_at_points() {
    let mut seen = 0_usize;
    for [c, _] in COURSES.iter() {
        for fan in fans(c) {
            println!("{} {} {fan:?}", c.line.code, c.stations[fan.station].stop.name);
            assert!((fan.own as usize) < fan.ways.len());
            let own = &fan.ways[fan.own as usize];
            for (i, way) in fan.ways.iter().enumerate().filter(|(i, _)| *i != fan.own as usize) {
                seen += 1;
                // It leaves the way of this line at its last point.
                let n = way.len() - 1;
                assert_eq!(way[..n], own[..n], "way {i}");
                assert!(way[n].toe == own[n].toe && way[n].curved != own[n].curved);
            }
        }
    }
    assert!(seen > 0, "no way parts from another");
}

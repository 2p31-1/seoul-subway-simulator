use crate::{DB, NETWORK, all_runs, board, start, stop};
use seoul_port::course::{Course, Platform};
use seoul_port::scene::boarding::platform_lane;
use seoul_port::scene::way::{gap_at, siding_at};
use seoul_port::seoul::announcement_scripts::{Occasion, bulletin};
use seoul_port::seoul::branches::branch_options;
use seoul_port::seoul::network::departure;
use seoul_port::seoul::service::{Booking, Run};
use seoul_port::seoul::track_spacing::spacing;
use seoul_port::simulation::{Mode, Phase, Simulation};
use std::collections::BTreeSet;
use std::sync::Arc;

fn ride(key: &str, origin: &str, dir: f64) -> Simulation {
    start(key, dir, Some(origin), Mode::Drive)
}
fn at<'a>(c: &'a Course, name: &str) -> &'a Platform {
    c.stations.iter().find(|p| p.stop.name == name).unwrap()
}

#[test]
fn junctions_offer_the_other_ways_only_before_they_part() {
    let options = |key: &str, origin: &str, dir| -> Vec<String> {
        branch_options(&NETWORK, key, origin, dir).into_iter().map(|o| o.key).collect()
    };
    assert_eq!(options("K1", "용산", 1.), ["K1S", "K1D"]);
    assert_eq!(options("K1", "구로", 1.), ["K1S", "K1D", "K1G"]);
    assert!(options("K1", "구일", 1.).is_empty());
    assert_eq!(options("K1S", "병점", 1.), ["K1D"]);
    assert_eq!(options("K1D", "병점", 1.), ["K1S"]);
    assert_eq!(options("K5", "강동", 1.), ["K5M"]);
    assert_eq!(options("K5M", "강동", 1.), ["K5"]);
    assert!(options("K5M", "강동", -1.).is_empty());
    assert_eq!(options("Kc", "가좌", 1.), ["KcS"]);
    assert_eq!(options("Kf", "상봉", -1.), ["KfG"]);
    assert!(options("K9", "김포공항", 1.).is_empty());
    // Back to the circle in either direction.
    for (key, station) in [("K2S", "성수"), ("K2D", "신도림")] {
        let routes = branch_options(&NETWORK, key, station, -1.);
        assert_eq!(routes.iter().map(|r| r.dir).collect::<Vec<_>>(), [1., -1.]);
        assert_ne!(routes[0].destination, routes[1].destination);
        for r in &routes {
            assert_eq!(ride(&r.key, station, r.dir).current_platform().stop.name, station);
        }
    }
}

#[test]
fn announcements_name_the_station_and_the_side_of_every_kind_of_train() {
    for number in ["312025", "311047", "5111", "312014"] {
        let (plan, tracks) = departure(&DB, "K1S", stop("K1S", "용산"), 1., None, Some(number));
        let course = Arc::new(Course::new(&plan.line, 1., &tracks));
        let s = Simulation::new(course, Arc::new(plan), Mode::Drive).unwrap();
        assert_eq!(s.plan.line.train.number, number);
        let depart = bulletin(Occasion::Depart, &s.state(), 1.).ko;
        assert!(depart.contains("신창행 ") || depart.contains("신창 가는 "), "{depart}");
        let approach = bulletin(Occasion::Approach, &s.state(), 1.).ko;
        assert!(approach.contains("노량진역"), "{approach}");
        let left = s.course.door_side(s.target_platform()) < 0.;
        assert!(approach.contains(if left { "왼쪽" } else { "오른쪽" }), "{approach}");
    }
    let approach = bulletin(Occasion::Approach, &ride("K1", "남영", -1.).state(), 1.).ko;
    assert!(!approach.contains("역역"), "{approach}");
}

#[test]
fn mountain_tunnels_surface_and_underground_stations_differ_in_both_directions() {
    for dir in [1., -1.] {
        for (key, a, b) in
            [("K1", "청산", "소요산"), ("K4", "수리산", "대야미"), ("Kh", "곤지암", "신둔도예촌"), ("Ki", "신현", "시흥시청")]
        {
            let c = ride(key, if dir > 0. { a } else { b }, dir).course;
            let (x, y) = (at(&c, a).d, at(&c, b).d);
            let below = key == "Ki";
            assert_eq!((c.tunnel(x), c.tunnel(y)), (below, below), "{key} {dir}");
            assert_ne!(c.tunnel(0.6 * x + 0.4 * y), below, "{key} {dir}");
        }
        let c = ride("K2", "성수", dir).course;
        assert!(c.tunnel(at(&c, "신도림").d) && !c.tunnel(at(&c, "성수").d));
    }
}

#[test]
fn choweol_is_covered_and_its_line_stops_between_the_outer_sidings() {
    for dir in [1., -1.] {
        let c = ride("Kh", "경기광주", dir).course;
        let d = at(&c, "초월").d;
        assert!(c.tunnel(d) && c.tunnel(d - dir * 250.) && c.tunnel(d + dir * 45.));
        assert!(!c.tunnel(d + dir * 180.) && c.tunnel(d + dir * 2700.));
        for name in ["곤지암", "부발"] {
            assert_eq!(at(&c, name).siding.as_deref(), Some("inner"));
            assert_eq!(at(&c, name).side, -1.);
        }
        assert_eq!(at(&c, "여주").layout.as_deref(), Some("island"));
        assert!((0..).map(|i| f64::from(i) * 2.).take_while(|d| *d < c.length).all(|d| c.grade(d).abs() <= 0.03));
    }
}

/// A tenth of a millimetre. A line that rides on the trunk of another finds its place there by
/// steps, which leaves a few micrometres.
const NOISE: f64 = 1e-4;
fn geumjeong(key: &str) -> &'static str {
    if key == "K4" { "443" } else { "P149" }
}
fn index(key: &str) -> Option<usize> {
    DB.route(key).stops.iter().position(|s| s.code == geumjeong(key))
}

#[test]
fn trains_stop_at_the_islands_of_geumjeong_clear_of_the_opposite_track() {
    for key in ["K4", "K1S", "K1D"] {
        for dir in [1., -1.] {
            let from = (index(key).unwrap() as f64 - dir) as usize;
            let mut s = board(key, from, dir, None, Mode::Drive);
            let c = s.course.clone();
            let st = c.stations.iter().find(|p| p.stop.code == geumjeong(key)).unwrap();
            let fourth = key == "K4";
            let side = if fourth { 1. } else { -1. };
            assert_eq!(c.layout_sign(st.d), 1.);
            assert_eq!(c.door_side(st), side);
            let platform = match (fourth, dir == 1.) {
                (true, true) => "4",
                (true, false) => "1",
                (false, true) => "3",
                (false, false) => "2",
            };
            assert_eq!(st.platform.as_deref(), Some(platform));
            let approach = bulletin(Occasion::Approach, &s.state(), 1.).ko;
            assert!(approach.contains(if fourth { "오른쪽" } else { "왼쪽" }));
            s.driver_assist = true;
            s.use_door();
            s.step(4.5);
            s.set_notch(5);
            for _ in 0..3400 {
                if s.phase == Phase::Stopped {
                    break;
                }
                s.step(0.1);
            }
            assert_eq!(s.phase, Phase::Stopped);
            assert_eq!(s.current, st.index);
            assert!((s.position - st.d).abs() < 0.02);
            s.use_door();
            s.step(3.);
            assert_eq!((s.left(), s.right()), if fourth { (0., 1.) } else { (1., 0.) });
            for id in 0..8 {
                let x = side * platform_lane(&[], st.edge, id);
                assert!(side * x > st.edge && side * x < st.edge + st.width.unwrap());
            }
            s.use_door();
            s.step(4.5);
            if fourth {
                assert!(s.changeover.as_ref().unwrap().traction_blocked);
                s.switch_signal();
                assert!(!s.changeover.as_ref().unwrap().traction_blocked);
            }
            s.step(1.);
            s.set_notch(0);
            s.set_notch(5);
            s.step(0.2);
            assert_eq!(s.phase, Phase::Driving);
            let gap = gap_at(&c, st.d);
            // Line 4 has the distance measured on the map (map/south.rs), which moves by a few centimetres.
            if fourth {
                assert!((gap - 36.57).abs() < 0.05, "{gap}");
            } else {
                assert!((gap - 13.9).abs() < NOISE, "{gap}");
            }
            // Opposing cars take their heading from six metres before and
            // after. Their corners stay clear beside the platform and
            // through both leads.
            let axis = |d: f64| c.place(d, gap_at(&c, d), 0.);
            let half = c.line.train.width / 2.;
            // 한 지도에서는 승강장을 벗어나자마자 지도의 간격으로 옮겨 간다. 승강장 옆에서만 나란하다.
            let mapped = seoul_port::seoul::map::on(key);
            let level = if mapped { st.half } else { 135. };
            for run in -465..=465_i32 {
                let d = st.d + f64::from(run);
                let g = gap_at(&c, d);
                if fourth && f64::from(run).abs() <= st.half {
                    assert!((g - gap).abs() < 0.05, "{dir} {run} {g}");
                }
                if !fourth && f64::from(run).abs() <= level {
                    assert!((g - gap).abs() < NOISE, "{key} {dir} {run} {g}");
                }
                if !fourth && mapped {
                    // 옮겨 가는 동안에도 튀지 않는다. 가장 가파른 곳이 1 m에 3 cm이다.
                    let next = gap_at(&c, d + 1.);
                    assert!((next - g).abs() < 0.05, "{key} {dir} {run} {g} {next}");
                }
                if !fourth && run.abs() >= 460 {
                    if mapped {
                        // On the one map the Gyeongbu mains stay between the local tracks from Myeonghak to
                        // Gunpo. OSM has the two local tracks 12.3 to 17.1 m apart here (data/line1-spread.txt).
                        assert!((12. ..17.4).contains(&g), "{key} {dir} {run} {g}");
                    } else {
                        assert!((g - spacing(&c, d)).abs() < NOISE, "{key} {dir} {run} {g}");
                    }
                }
                let (a, b, p) = (axis(d - 6.), axis(d + 6.), axis(d));
                let length = (b.x - a.x).hypot(b.z - a.z);
                let (dx, dz) = ((b.x - a.x) / length, (b.z - a.z) / length);
                for u in [-c.length_of_car / 2., 0., c.length_of_car / 2.] {
                    for v in [-half, half] {
                        let center = c.frame(d + u);
                        let (x, z) = (p.x + dx * u - dz * v, p.z + dz * u + dx * v);
                        let lateral = (z - center.z) * center.dx - (x - center.x) * center.dz;
                        assert!(lateral > half + 0.5, "{key} {dir} {run}");
                        if (d + u - st.d).abs() <= st.half {
                            assert!(st.edge + side * (lateral - gap) > 0.06, "{key} {dir} {run}");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn only_the_seoul_express_passes_geumjeong_outside_the_islands() {
    let mut checked = BTreeSet::new();
    for group in ["K1", "K4"] {
        for day in [0., 1.] {
            let all: Vec<Arc<Run>> = all_runs(group, day).into_iter().map(Arc::new).collect();
            for run in &all {
                let Some(i) = index(&run.key) else { continue };
                let (dir, calls, here) = (run.dir, &run.calls, i as f64);
                if dir * (here - calls[0].station) < 0. || dir * (calls.last().unwrap().station - here) < 0. {
                    continue;
                }
                let pass = run.type_ == "서울 급행";
                let row = calls.iter().position(|c| c.station == here);
                assert_eq!(row.is_none(), pass, "{}", run.number);
                let part = match row {
                    Some(0) => "from",
                    Some(row) if row == calls.len() - 1 => "to",
                    _ => "via",
                };
                if !checked.insert((run.key.clone(), dir as i32, run.type_.clone(), part)) {
                    continue;
                }
                let at = match row {
                    Some(row) => row.saturating_sub(1),
                    None => calls.iter().rposition(|c| dir * (here - c.station) > 0.).unwrap(),
                };
                let runs = Arc::new(all.iter().filter(|r| r.key == run.key).cloned().collect());
                let booking = Booking { run: run.clone(), day, at, runs };
                let (plan, tracks) =
                    departure(&DB, &run.key, calls[at].station as usize, dir, Some(&booking), None);
                let c = Course::new(&plan.line, dir, &tracks);
                let st = c.stations.iter().find(|p| p.stop.code == geumjeong(&run.key)).unwrap();
                assert_eq!(plan.train.as_ref().unwrap().stop_indices.contains(&i), !pass);
                if pass {
                    assert_ne!(st.layout.as_deref(), Some("twin"));
                    // 한 지도에서는 완행 사이의 본선 두 선로를 달린다.
                    let gap = if seoul_port::seoul::map::on(&run.key) { 13.9 / 3. } else { spacing(&c, st.d) };
                    assert!((gap_at(&c, st.d) - gap).abs() < NOISE, "{}", gap_at(&c, st.d));
                } else {
                    assert_eq!(st.layout.as_deref(), Some("twin"));
                    assert_eq!(c.door_side(st), if run.key == "K4" { 1. } else { -1. });
                }
            }
        }
    }
    for dir in [1, -1] {
        for (key, type_) in [("K4", "급행"), ("K1S", "서울 급행"), ("K1S", "급행"), ("K1D", "일반")] {
            assert!(checked.contains(&(key.into(), dir, type_.into(), "via")), "{key} {dir} {type_}");
        }
    }
}

#[test]
fn bundang_and_shinbundang_trains_keep_to_the_middle_pair_between_two_islands() {
    let bundang =
        ["K232", "K233", "K237", "K241", "K246", "K249", "K255", "K256", "K258", "K260", "K262", "K264", "K267"];
    // On the surface the roads lie as OSM has them: between the two mains, and from a main to its
    // loop (the mean of the two sides in data/south-loops.txt, within 60 m of the middle). OSM draws
    // the mains of Ansan and Namdong Induspark closer than two trains can pass, so there it is our
    // least, 3.72 m.
    let on_the_map = [
        ("K233", 4.30, 11.09),
        ("K249", 4.70, 11.87),
        ("K255", 3.72, 11.30),
        ("K256", 4.02, 11.46),
        ("K258", 4.78, 10.45),
        ("K260", 4.75, 10.03),
        ("K262", 4.50, 11.17),
        ("K264", 3.72, 11.77),
        ("K267", 4.40, 10.04),
    ];
    for (key, codes) in [("Kd", &bundang[..]), ("Kg", &["D18"])] {
        for dir in [1., -1.] {
            let c = start(key, dir, None, Mode::Drive).course;
            let inner: BTreeSet<_> =
                c.stations.iter().filter(|p| p.siding.as_deref() == Some("inner")).map(|p| p.stop.code.as_str()).collect();
            assert_eq!(inner, codes.iter().copied().collect());
            for p in c.stations.iter().filter(|p| codes.contains(&p.stop.code.as_str())) {
                let (gap, siding) = (gap_at(&c, p.d), siding_at(&c, p.d));
                match on_the_map.iter().find(|r| r.0 == p.stop.code) {
                    Some(&(_, mains, loops)) => assert!(
                        (gap - mains).abs() < 0.2 && (siding + loops).abs() < 0.1,
                        "{}: {gap:.2} {siding:.2}",
                        p.stop.name
                    ),
                    None => assert!(gap < 4.6 && siding < -12., "{}: {gap:.2} {siding:.2}", p.stop.name),
                }
                assert_eq!(p.side, -1.);
            }
            if key == "Kd" {
                // Both directions share the island at Wangsimni.
                let p = c.stations.iter().find(|p| p.stop.code == "K210").unwrap();
                assert_eq!((p.layout.as_deref(), p.siding.as_deref(), p.side), (Some("island"), None, 1.));
                // OSM has 12.80 m between the mains along the platform.
                assert!((gap_at(&c, p.d) - 12.8).abs() < 0.25);
            }
        }
    }
}

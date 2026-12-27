//! 시각표가 급행을 앞세우는 자리마다 완행과 급행을 각각 타 본다. docs/driving-signals.md
use crate::{board, line, runs};
use seoul_port::course::Course;
use seoul_port::scene::way::siding_at;
use seoul_port::seoul::service::{Run, corridor, departures};
use seoul_port::simulation::{Mode, Phase};
use std::collections::HashMap;
use std::sync::Arc;

/// `express` goes past `local` at a stand.
#[derive(Clone, Debug)]
struct Overtaking {
    day: f64,
    dir: f64,
    code: String,
    local: (&'static str, String),
    express: (String, String),
}
/// 경인선과 수원 북쪽의 서울 급행은 완행과 다른 선로로 달려 대피역이 없다.
fn apart(o: &Run, code: &str) -> bool {
    let south = code.strip_prefix('P').and_then(|c| c.get(..3)?.parse::<u32>().ok());
    match (&*o.key, &*o.type_) {
        ("K1", "급행") | (_, "일반·급행선") => true,
        (_, "서울 급행") => south.is_none_or(|n| n <= 155),
        _ => false,
    }
}
/// All of a day at the stations of `key`.
fn overtakings(key: &'static str, day: f64) -> Vec<Overtaking> {
    let stops = &line(key).stops;
    let all = runs(key, day);
    let mut out = vec![];
    for r in all.iter().filter(|r| r.key == key && r.type_.starts_with("일반")) {
        for o in all.iter().filter(|o| o.dir == r.dir && o.number != r.number) {
            let mut ahead = false;
            for (j, c) in r.calls.iter().enumerate() {
                let Some(e) = o.calls.iter().find(|e| e.station == c.station) else { continue };
                let through = if e.arr > 0. { e.arr } else { e.dep };
                let code = &stops[c.station as usize].code;
                if ahead && j + 1 < r.calls.len() && c.arr > 0. && c.arr <= through && c.dep > e.dep && e.dep > 0. && !apart(o, code) {
                    let express = if key == "K9" { "K9X" } else { &o.key };
                    out.push(Overtaking {
                        day,
                        dir: r.dir,
                        code: code.clone(),
                        local: (key, r.number.clone()),
                        express: (express.into(), o.number.clone()),
                    });
                }
                ahead = c.dep > 0. && e.dep > 0. && c.dep < e.dep;
            }
        }
    }
    out
}

struct Seen {
    course: Arc<Course>,
    /// The station.
    at: f64,
    /// Whether the player stood there when the two were side by side, was held by
    /// the signal, and whether the other one had cleared the road.
    met: Option<(bool, bool, bool)>,
}
/// Ride one of the two from the second stop before.
fn ride(key: &str, me: &str, other: &str, o: &Overtaking) -> Seen {
    let name = format!("{key} {me} / {other} {}", o.code);
    let all = runs(key, o.day);
    let run = all.iter().find(|r| r.number == me && r.key == corridor(key)).unwrap_or_else(|| panic!("{name}"));
    let shift = usize::from(key == "K9X");
    let stops = &line(key).stops;
    let index = |j: usize| (run.calls[j].station as usize).checked_sub(shift);
    let there = (0..run.calls.len()).find(|&j| index(j).is_some_and(|i| stops[i].code == o.code)).unwrap();
    let open = |j: &usize| index(*j).is_some() && (*j == 0 || run.calls[*j].arr > 0.) && run.calls[*j].dep > 0.;
    let from = (0..there).rev().filter(open).take(2).last().unwrap_or_else(|| panic!("{name}: no stop before"));
    let index = index(from).unwrap();
    let list = departures(&all, key, index, o.dir, o.day);
    let booking = list.iter().find(|b| b.run.number == me).unwrap();
    let mut s = board(key, index, o.dir, Some(booking), Mode::Ride);
    s.set_signals(true);
    let course = s.course.clone();
    let at = course.stations.iter().find(|p| p.stop.code == o.code).unwrap().d;
    let id = s.plan.service.as_ref().unwrap().signal_trains.as_ref().unwrap().iter().position(|t| t.number == other && !t.reverse);
    let id = id.unwrap_or_else(|| panic!("{name}: does not know the other"));
    let (mut before, mut met) = (None, None);
    while s.elapsed < 7200. && s.phase != Phase::End && s.position < at + 900. {
        s.step(0.25);
        let signals = s.signals.as_ref().unwrap();
        assert_eq!(signals.overlap_of(s.position), None, "{name} at {:.0} m", s.position - at);
        assert_ne!(s.phase, Phase::Missed, "{name}");
        let Some(t) = signals.trains(s.service_time()).find(|t| t.id == id) else { continue };
        let gap = t.at - s.position;
        if before.is_some_and(|b: f64| b * gap <= 0.) && met.is_none() {
            let near = (s.position - at).abs() < 3. && s.speed == 0.;
            met = Some((near, signals.held(), t.aside));
        }
        before = Some(gap);
    }
    Seen { course, at, met }
}
fn check(o: &Overtaking) {
    let (local, express) = (&o.local, &o.express);
    let a = ride(local.0, &local.1, &express.1, o);
    let b = ride(&express.0, &express.1, &local.1, o);
    let (stood, held, _) = a.met.unwrap_or_else(|| panic!("{o:?}: nobody went past the local"));
    assert!(stood && held, "{o:?}: {:?}", a.met);
    assert!(b.met.is_some_and(|m| m.2), "{o:?}: {:?}", b.met);
    if !a.course.line.shared || !b.course.line.shared {
        println!("{o:?}: not on the shared map");
        return;
    }
    // The local stands on the loop, and the express has the straight road beside it.
    let place = |s: &Seen, x: f64| s.course.place(s.at, x * s.course.layout_sign(s.at), 0.);
    let (me, beside, past) = (place(&a, 0.), place(&a, siding_at(&a.course, a.at)), place(&b, 0.));
    let off = |p: &seoul_port::course::Frame, q: &seoul_port::course::Frame| (p.x - q.x).hypot(p.z - q.z);
    println!("{} {} {}: roads {:.2} m apart, {:.2} m from the one shown", local.0, o.dir, o.code, off(&me, &past), off(&beside, &past));
    // Between the two of Line 1 lie the roads of the main line at 군포.
    let shown = off(&beside, &past) < 0.3 || o.code == "P150";
    assert!(off(&me, &past) > 3.4 && shown, "{o:?}");
}
const LINES: [&str; 11] = ["K9", "Ke", "K4", "Kd", "Kc", "KcS", "Kf", "KfG", "K1", "K1S", "K1D"];

/// One at each station and in each direction.
#[test]
fn an_express_passes_the_local_that_waits_beside_it() {
    let mut seen: HashMap<(&str, bool, String), Overtaking> = HashMap::new();
    for key in LINES {
        for o in overtakings(key, 0.) {
            seen.entry((key, o.dir > 0., o.code.clone())).or_insert(o);
        }
    }
    let mut list: Vec<_> = seen.into_iter().collect();
    list.sort_by(|a, b| a.0.cmp(&b.0));
    // One station that fails does not hide the ones after it.
    let failed: Vec<_> = list.iter().filter(|(_, o)| std::panic::catch_unwind(|| check(o)).is_err()).map(|(k, _)| k).collect();
    let count = |key: &str| list.iter().filter(|(k, _)| k.0 == key).count();
    println!("{:?}", LINES.map(|key| (key, count(key))));
    for key in ["K9", "Ke", "K4", "Kd", "Kc", "K1S", "K1D"] {
        assert!(count(key) > 0, "{key}");
    }
    assert!(failed.is_empty(), "{failed:?}");
}
#[test]
#[ignore = "takes minutes"]
fn every_overtaking_of_the_timetable() {
    let part = |name: &str, or: usize| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let (part, parts) = (part("PART", 0), part("PARTS", 1));
    let list: Vec<Overtaking> = LINES.iter().flat_map(|key| [0., 1.].into_iter().flat_map(|day| overtakings(key, day))).collect();
    println!("{} overtakings", list.len());
    for o in list.iter().skip(part).step_by(parts) {
        check(o);
    }
}
/// The expresses past Jungnang take the straight roads at Mangu and Yangjeong too, where the
/// locals stand on loops. None of them calls at one of the three and goes past another.
#[test]
fn the_expresses_of_the_jungang_line_keep_to_the_mains() {
    let stops = &line("Kc").stops;
    let codes = ["K119", "K121", "K125"];
    let all_runs = runs("Kc", 0.);
    let mut seen = 0;
    for r in all_runs.iter().filter(|r| r.key == "Kc") {
        let past = |code: &str| r.calls.iter().skip(1).any(|c| c.arr == 0. && stops[c.station as usize].code == code);
        let all = codes.map(past);
        assert!(all[0] == all[1] && all[0] == all[2], "{}: {all:?}", r.number);
        if !all[0] {
            continue;
        }
        let from = r.calls[0].station as usize;
        let list = departures(&all_runs, "Kc", from, r.dir, 0.);
        let Some(booking) = list.iter().find(|b| b.run.number == r.number) else { continue };
        let express = board("Kc", from, r.dir, Some(booking), Mode::Ride).course.clone();
        let local = board("Kc", from, r.dir, None, Mode::Ride).course.clone();
        for code in codes {
            let at = |c: &Course| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
            let (d, e) = (at(&local), at(&express));
            let loops = siding_at(&local, d);
            let main = local.place(d, loops * local.layout_sign(d), 0.);
            let me = express.place(e, 0., 0.);
            let f = express.frame(e);
            let off = ((me.x - main.x) * f.dz - (me.z - main.z) * f.dx).abs();
            assert!(off < 0.1, "{} {code}: {off:.2} m from the main, {loops:.2} m from the loop", r.number);
            // The road of the locals lies where the scene looks for it.
            assert!((siding_at(&express, e).abs() - loops.abs()).abs() < 0.1, "{} {code}: {:.2} {loops:.2}", r.number, siding_at(&express, e));
        }
        seen += 1;
    }
    assert!(seen > 0);
}

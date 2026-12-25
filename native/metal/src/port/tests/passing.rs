//! 급행이나 간선열차가 앞지르는 역의 선로를 점열로 적는다. 앞지르는 열차의 선로가 분기기를
//! 곧게 지나고 서는 열차의 선로가 갈라지는지 밖에서 재는 데 쓴다. 통과와 실패가 없다.
//! `OUT=<폴더> cargo test --release -p seoul-port --test passing -- --nocapture`
//! 열차마다 파일 하나: `S`는 역, `P`는 2 m마다의 달리는 선로, 옆 선로, 반대 선로, 반대편 옆 선로.
use seoul_port::course::Course;
use seoul_port::scene::turnout::{far_turnout_end, turnout_end};
use seoul_port::scene::way::{far_siding_at, gap_at, siding_at};
use seoul_port::seoul::network::{Database, departure, seoul_network};
use seoul_port::seoul::service::{Booking, available, corridor, read_runs, runs_file};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

struct Ride {
    name: String,
    course: Arc<Course>,
    /// 첫 정차역부터 끝 정차역까지.
    span: [f64; 2],
    /// 시각표의 열차가 서는 역.
    calls: Option<Vec<usize>>,
}
/// 역의 가운데에서 이만큼까지 적는다.
const REACH: f64 = 700.;

/// 계통과 방향마다 기본 열차 하나와, 시각표에 있는 종별마다 가장 긴 열차 하나.
fn rides() -> Vec<Ride> {
    // 성수의 네 선로는 처음 볼 때 노선망에서 읽으므로, 노선망을 끝까지 들고 있는다.
    static NETWORK: OnceLock<Arc<Database>> = OnceLock::new();
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/");
    let read = |name: &str| std::fs::read(format!("{root}{name}")).unwrap();
    let db = NETWORK.get_or_init(|| Database::read(&read("seoul.json")).unwrap());
    let mut out = vec![];
    for line in &seoul_network(db) {
        let key = line.code.as_str();
        let shift = usize::from(key == "K9X");
        for dir in [1., -1.] {
            let mut make = |kind: &str, from: usize, booking: Option<&Booking>| {
                let (plan, tracks) = departure(db, key, from, dir, booking, None);
                let way = if dir > 0. { "하행" } else { "상행" };
                let course = Arc::new(Course::new(&plan.line, dir, &tracks));
                // K1S와 K1D의 용산~구로 셔틀처럼 노선의 일부만 달리는 열차가 있다.
                let ends = booking.map(|b| [b.run.calls.first().unwrap(), b.run.calls.last().unwrap()].map(|c| c.station as usize - shift));
                let span = ends.filter(|_| key != "K2" && key != "K6").map_or([0., course.length], |ends| {
                    let at = |i: usize| course.stations.iter().find(|s| s.i == i).map(|s| s.d);
                    match ends.map(at) {
                        [Some(a), Some(z)] if a < z => [a, z],
                        _ => [0., course.length],
                    }
                });
                let calls = booking.map(|b| b.run.calls.iter().enumerate().filter(|(n, c)| *n == 0 || c.arr != 0.).map(|(_, c)| c.station as usize - shift).collect());
                out.push(Ride { name: format!("{key} {way} {kind}"), course, span, calls });
            };
            if key != "K9X" {
                make("기본", if dir > 0. { 0 } else { line.stops.len() - 1 }, None);
            }
            if !available(key) {
                continue;
            }
            // 중랑에 서는지, 오이도까지 가는지에 따라서도 선로가 달라진다.
            let mut found: BTreeMap<String, Booking> = BTreeMap::new();
            for day in [0., 1.] {
                let runs = read_runs(&read(&runs_file(key, day)), key).unwrap();
                for run in runs.iter().filter(|r| r.dir == dir && r.key == corridor(key)) {
                    let plain = run.type_ == "일반";
                    if plain && (key == "K9X" || key != "Kd" && !key.starts_with("Kc")) {
                        continue;
                    }
                    let stop = |i: f64| line.stops.get((i as usize).wrapping_sub(shift));
                    let mut kind = run.type_.clone();
                    if run.calls.iter().skip(1).any(|c| c.arr == 0. && stop(c.station).is_some_and(|s| s.code == "K119")) {
                        kind += " 중랑 통과";
                    }
                    if key == "Kd" && run.calls.iter().any(|c| stop(c.station).is_some_and(|s| s.name == "오이도")) {
                        kind += " 오이도";
                    }
                    if found.get(&kind).is_none_or(|old| run.calls.len() > old.run.calls.len()) {
                        found.insert(kind, Booking { run: run.clone(), day, at: 0, runs: runs.clone() });
                    }
                }
            }
            for (kind, booking) in &found {
                make(kind, booking.run.calls[0].station as usize - shift, Some(booking));
            }
        }
    }
    out
}

fn roads(c: &Course, d: f64) -> [f64; 4] {
    [0., siding_at(c, d), gap_at(c, d), far_siding_at(c, d)]
}
fn text(r: &Ride) -> String {
    let c = &*r.course;
    let mut out = String::new();
    let mut near = vec![];
    for s in &c.stations {
        if s.d < r.span[0] - 1. || s.d > r.span[1] + 1. {
            continue;
        }
        // 옆 선로가 있는 역과, 급행의 선형이 따로인 9호선.
        let apart = (-10..=10).any(|k| {
            let [_, own, gap, far] = roads(c, s.d + 40. * f64::from(k));
            own.abs() > 0.05 || (far - gap).abs() > 0.05
        });
        if !apart && !c.line.code.starts_with("K9") {
            continue;
        }
        near.push(s.d);
        let calls = r.calls.as_ref().map_or("?", |v| if v.contains(&s.i) { "정차" } else { "통과" });
        let [_, own, gap, far] = roads(c, s.d);
        let ends = [-1., 1.].map(|side| if own.abs() > 0.05 { [turnout_end(c, s, side), far_turnout_end(c, s, side)].map(|d| d - s.d) } else { [0.; 2] });
        let kind = s.siding.as_deref().unwrap_or("-");
        let layout = s.layout.as_deref().unwrap_or("-");
        let (absent, tunnel) = (u8::from(s.absent), u8::from(c.tunnel(s.d)));
        let _ = writeln!(
            out,
            "S\t{}\t{}\t{:.1}\t{calls}\t{kind}\t{layout}\t{}\t{:.2}\t{:.1}\t{absent}\t{tunnel}\t{own:.2}\t{gap:.2}\t{far:.2}\t{:.1}\t{:.1}\t{:.1}\t{:.1}",
            s.stop.code, s.stop.name, s.d, s.side, s.edge, s.half, ends[0][0], ends[0][1], ends[1][0], ends[1][1]
        );
    }
    let mut d = (r.span[0] - REACH).max(-500.);
    while d <= (r.span[1] + REACH).min(c.length + 500.) {
        if near.iter().any(|s| (s - d).abs() <= REACH) {
            let _ = write!(out, "P\t{d:.0}");
            for x in roads(c, d) {
                let p = c.place(d, x * c.layout_sign(d), 0.);
                let _ = write!(out, "\t{:.4}\t{:.4}", p.x, p.z);
            }
            out.push('\n');
        }
        d += 2.;
    }
    out
}
#[test]
fn roads_of_every_overtaking_station() {
    let to = std::env::var_os("OUT").map_or_else(|| std::env::temp_dir().join("passing-41"), PathBuf::from);
    std::fs::create_dir_all(&to).unwrap();
    let rides = rides();
    std::thread::scope(|s| {
        for part in rides.chunks(rides.len().div_ceil(4)) {
            let to = &to;
            s.spawn(move || {
                for r in part {
                    std::fs::write(to.join(format!("{}.tsv", r.name.replace([' ', '/'], "_"))), text(r)).unwrap();
                }
            });
        }
    });
    println!("{} {}", rides.len(), to.display());
    assert!(rides.len() > 60);
}

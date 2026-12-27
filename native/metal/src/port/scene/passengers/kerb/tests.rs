//! 기다리는 사람의 발밑에 승강장 바닥이 있는지, 모든 노선의 모든 역을 실제로 지어 잰다.
//! 급행과 특급처럼 선로나 정차역이 다른 열차도 종류마다 하나씩 달려, 지나치는 역을 모두 본다.
//! `KERB=K1S,K9X`로 노선을 고를 수 있다.
use super::super::hall::landing;
use super::*;
use crate::geom::v3;
use crate::material::{Material, Surfaces};
use crate::model::{Model, Shape};
use crate::scene::concourse::station_hall;
use crate::scene::platform_access::platform_exits;
use crate::scene::station::Station;
use crate::scene::way::{gap_at, siding_at};
use crate::seoul::guro_profile::guro_local;
use crate::seoul::map::l1::{road_kind, south_turn};
use crate::seoul::network::{Database, departure, seoul_network};
use crate::seoul::service::{Booking, available, corridor, local, read_runs, runs_file};
use std::collections::{BTreeMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// 발바닥이 바닥에서 떨어져도 되는 높이.
const NEAR: f64 = 0.05;
/// 발밑에서 바닥을 찾는 범위. 이보다 낮은 것은 노반이다.
const DEEP: f64 = 2.5;

/// 자리마다 발 높이에서 가장 가까운 면까지의 높이. 면이 없으면 `None`.
fn floors(model: &Model, spots: &[V3]) -> Vec<Option<f64>> {
    let mut out: Vec<Option<f64>> = vec![None; spots.len()];
    let ends = |k: usize| spots.iter().map(|p| p[k]).fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
    let (x, y, z) = (ends(0), ends(1), ends(2));
    let mut see = |t: [[f64; 3]; 3]| {
        let far = |k: usize, (a, b): (f64, f64), low: f64| t.iter().all(|p| p[k] < a - low) || t.iter().all(|p| p[k] > b + 0.5);
        let [a, b, c] = t;
        let whole = (b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2]);
        if whole.abs() < 1e-6 || far(0, x, 0.5) || far(1, y, DEEP) || far(2, z, 0.5) {
            return;
        }
        for (p, best) in spots.iter().zip(&mut out) {
            let v = ((p[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (p[2] - a[2])) / whole;
            let w = ((b[0] - a[0]) * (p[2] - a[2]) - (p[0] - a[0]) * (b[2] - a[2])) / whole;
            if v < -1e-3 || w < -1e-3 || v + w > 1.001 {
                continue;
            }
            let off = a[1] + (b[1] - a[1]) * v + (c[1] - a[1]) * w - p[1];
            if (-DEEP..0.5).contains(&off) && best.is_none_or(|b| off.abs() < b.abs()) {
                *best = Some(off);
            }
        }
    };
    for draw in &model.draws {
        let Shape::Standard(shape) = &draw.shape else { continue };
        let world = model.world(draw.node);
        let mut put = |m: Option<crate::geom::Matrix4>| {
            let points: Vec<[f64; 3]> = shape
                .vertices
                .iter()
                .map(|v| {
                    let mut p = v3(f64::from(v.position[0]), f64::from(v.position[1]), f64::from(v.position[2]));
                    if let Some(m) = m {
                        p.apply_matrix4(m);
                    }
                    p.apply_matrix4(world);
                    [p.x, p.y, p.z]
                })
                .collect();
            if shape.indices.is_empty() {
                points.as_chunks::<3>().0.iter().for_each(|t| see(*t));
            } else {
                shape.indices.as_chunks::<3>().0.iter().for_each(|t| see(t.map(|i| points[i as usize])));
            }
        };
        if draw.instances.is_empty() {
            put(None);
        } else {
            draw.instances.iter().for_each(|i| put(Some(i.matrix())));
        }
    }
    out
}

struct Job {
    name: String,
    key: String,
    dir: f64,
    /// 예매하지 않은 열차는 모든 역에서, 다른 열차는 지나치거나 옆 선로에 서는 역에서 본다.
    booking: Option<Booking>,
}
/// `every_place`의 열차와 같다. 종류마다 가장 길게 달리는 것 하나.
fn jobs(net: &crate::lines::Network) -> Vec<Job> {
    let wanted = std::env::var("KERB").ok();
    let mut out = vec![];
    for line in net.iter().filter(|l| wanted.as_ref().is_none_or(|w| w.split(',').any(|k| k == &*l.code))) {
        let (key, stops) = (&*line.code, &line.stops);
        let shift = usize::from(key == "K9X");
        let names: Vec<&str> = stops.iter().map(|s| s.name.as_str()).collect();
        for dir in [1., -1.] {
            out.push(Job { name: format!("{key} {dir:+}"), key: key.into(), dir, booking: None });
            let mut kinds: BTreeMap<String, Booking> = BTreeMap::new();
            for day in [0., 1.].into_iter().filter(|_| available(key)) {
                let file = crate::seoul::city::read(&format!("data/{}", runs_file(key, day))).unwrap();
                let runs = read_runs(&file, key).unwrap();
                for run in runs.iter().filter(|r| r.key == corridor(key) && r.dir == dir && r.calls.len() > 1) {
                    let booking = Booking { run: run.clone(), at: 0, day, runs: runs.clone() };
                    let odd = [guro_local(Some(&booking)).then_some("구로 착발"), south_turn(key, &names, run), road_kind(key, &names, run)];
                    let kind = [run.type_.as_str()].into_iter().chain(odd.into_iter().flatten()).collect::<Vec<_>>().join("·");
                    if kind == "일반" || stops.get((run.calls[0].station as usize).wrapping_sub(shift)).is_none() {
                        continue;
                    }
                    let best = kinds.entry(kind).or_insert_with(|| booking.clone());
                    if best.run.calls.len() < run.calls.len() {
                        *best = booking;
                    }
                }
            }
            out.extend(kinds.into_iter().map(|(kind, b)| Job { name: format!("{key} {dir:+} {kind} {}", b.run.number), key: key.into(), dir, booking: Some(b) }));
        }
    }
    out
}

/// 종별, 첫 역, 끝 역이 다른 열차 하나씩. 같은 역에서 떠나도 서는 선로가 다를 수 있다.
fn every_run(net: &crate::lines::Network) -> Vec<Job> {
    let wanted = std::env::var("KERB").ok();
    let mut out = vec![];
    for line in net.iter().filter(|l| wanted.as_ref().is_none_or(|w| w.split(',').any(|k| k == &*l.code)) && available(&l.code)) {
        let key = &*line.code;
        let shift = usize::from(key == "K9X");
        for dir in [1., -1.] {
            let mut trains: BTreeMap<(String, usize, usize), Booking> = BTreeMap::new();
            for day in [0., 1.] {
                let file = crate::seoul::city::read(&format!("data/{}", runs_file(key, day))).unwrap();
                let runs = read_runs(&file, key).unwrap();
                for run in runs.iter().filter(|r| r.key == corridor(key) && r.dir == dir && r.calls.len() > 1 && !(key == "K9X" && local(r))) {
                    let [first, last] = [&run.calls[0], &run.calls[run.calls.len() - 1]].map(|c| c.station as usize);
                    if line.stops.get(first.wrapping_sub(shift)).is_some() {
                        trains.entry((run.type_.clone(), first, last)).or_insert_with(|| Booking { run: run.clone(), at: 0, day, runs: runs.clone() });
                    }
                }
            }
            out.extend(trains.into_iter().map(|((kind, ..), b)| Job { name: format!("{key} {dir:+} {kind} {}", b.run.number), key: key.into(), dir, booking: Some(b) }));
        }
    }
    out
}

#[test]
fn everybody_who_waits_has_the_platform_under_their_feet() {
    measure(jobs, false);
}
/// 문이 열리는 쪽에 승강장이 있는지는 문 앞에 선 사람의 발밑으로 안다. 같은 노선에서 문이 같은 자리에
/// 오는 역은 한 번만 짓는다.
#[test]
fn every_train_opens_its_doors_to_a_platform() {
    measure(every_run, true);
}
/// `calls`이면 서는 역만, 문의 자리마다 한 번씩 본다.
fn measure(jobs: impl Fn(&crate::lines::Network) -> Vec<Job>, calls: bool) {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let jobs = jobs(&net);
    let seen = Mutex::new(HashSet::new());
    // 계단 옆이 좁아 비워 두는 자리는 적어야 한다.
    let [next, stations, past, stood, empty, tight] = [0; 6].map(AtomicUsize::new);
    let wrong = Mutex::new(vec![]);
    // 한 열차의 역을 다 재면 버린다. 모두 쥐고 있으면 20 GB를 넘는다.
    let work = || {
        while let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let count = net.iter().find(|l| *l.code == *job.key).unwrap().stops.len();
            let shift = usize::from(job.key == "K9X");
            let from = job.booking.as_ref().map_or(if job.dir > 0. { 0 } else { count - 1 }, |b| b.run.calls[0].station as usize - shift);
            let (plan, tracks) = departure(&db, &job.key, from, job.dir, job.booking.as_ref(), None);
            let c = Arc::new(Course::new(&plan.line, job.dir, &tracks));
            let kit = Surfaces::open();
            kit.set("Seoul foliage", Material::standard());
            // 그 열차가 달리는 구간만 본다.
            let run = job.booking.as_ref().map(|b| {
                let ends = [&b.run.calls[0], b.run.calls.last().unwrap()].map(|c| c.station as usize - shift);
                ends[0].min(ends[1])..=ends[0].max(ends[1])
            });
            for st in c.stations.iter().filter(|st| run.as_ref().is_none_or(|run| run.contains(&st.i))) {
                let Some(kerb) = Kerb::new(&c, st) else {
                    empty.fetch_add(1, Ordering::Relaxed);
                    println!("{} {}: 아무도 세우지 않음", job.name, st.stop.name);
                    continue;
                };
                let door = c.place(st.d, c.door_side(st) * st.edge, 0.);
                let place = (job.key.clone(), st.stop.code.to_string(), door.x.round() as i64, door.z.round() as i64);
                if calls && (kerb.past() || !seen.lock().unwrap().insert(place)) {
                    continue;
                }
                if !calls && job.booking.is_some() && !kerb.past() && st.siding.is_none() {
                    continue;
                }
                // 계단의 자리는 역을 지을 때 정해진다.
                let station = Station::new(&c, &kit, st, &net);
                let exits = platform_exits(&c, st);
                let t = &c.line.train;
                let mut spots = vec![];
                for coach in 0..t.count as usize {
                    for k in 0..t.doors.len() {
                        let door = c.shift(c.car(st.berth, coach as f64), -door_of(&t.doors, is_turned(coach, t.count as usize), k));
                        spots.extend([-1., 1.].into_iter().filter_map(|lane| Some((format!("{}-{}", coach + 1, k + 1), kerb.spot(coach, k, door, lane, &exits)?.0))));
                    }
                }
                let waiting = spots.len();
                if !kerb.past() {
                    tight.fetch_add(t.count as usize * t.doors.len() * 2 - waiting, Ordering::Relaxed);
                }
                // 대합실에서 내려온 사람이 승강장을 걷는 자리.
                if job.key.starts_with("K9") && station_hall(&c, st).is_some() {
                    spots.extend(exits.iter().filter(|e| e.steps > 0.).flat_map(|e| landing(&c, st, &exits, e)).map(|p| ("계단".into(), p)));
                }
                stations.fetch_add(1, Ordering::Relaxed);
                past.fetch_add(usize::from(kerb.past()), Ordering::Relaxed);
                stood.fetch_add(waiting, Ordering::Relaxed);
                let at: Vec<V3> = spots.iter().map(|s| s.1).collect();
                let off = floors(&station.model, &at);
                let bad: Vec<String> = spots
                    .iter()
                    .zip(off)
                    .filter(|(_, off)| off.is_none_or(|y| y.abs() > NEAR))
                    .map(|((name, _), off)| off.map_or(format!("{name} 없음"), |y| format!("{name} {y:+.2}")))
                    .collect();
                if calls && job.key.starts_with("K1") && st.siding.is_some() {
                    println!("{} {}: 문 쪽 {:+}, 승강장 {:?} {:?}", job.name, st.stop.name, c.door_side(st), st.platform, st.siding);
                }
                if kerb.past() && job.booking.is_some() {
                    println!("{} {} 지나침: {} {:+}의 문 옆, 승강장 {:?} {:?}, 자리 {waiting}", job.name, st.stop.name, kerb.course.line.code, kerb.course.dir, kerb.st.platform, kerb.st.siding);
                }
                if !bad.is_empty() {
                    let told = format!(
                        "{} {} {}{}: {}/{} (edge {:.2} side {} {:?} {:?}) {} 계단 {:?}",
                        job.name, st.stop.code, st.stop.name, if kerb.past() { " 지나침" } else { "" }, bad.len(), spots.len(),
                        st.edge, st.side, st.layout, st.siding, bad.iter().take(6).cloned().collect::<Vec<_>>().join(", "),
                        exits.iter().map(|e| [e.d - st.d, e.end_d - st.d, e.x, e.width].map(|v| (v * 100.).round() / 100.)).collect::<Vec<_>>()
                    );
                    println!("{told}");
                    // 역 가운데를 가로질러 승강장 높이의 바닥이 있는 범위와, 모형의 선로에서 본 이 열차의 자리.
                    let level = t.floor - 0.026;
                    let across: Vec<f64> = (-90..=90).map(|k| f64::from(k) * 0.5).collect();
                    let line: Vec<V3> = across.iter().map(|x| c.place(st.d + 9.3, *x, level)).map(|p| [p.x, p.y, p.z]).collect();
                    let floor = floors(&station.model, &line);
                    let on: Vec<f64> = across.iter().zip(floor).filter(|(_, y)| y.is_some_and(|y| y.abs() < NEAR)).map(|(x, _)| *x).collect();
                    let spans: Vec<[f64; 2]> = on.chunk_by(|a, b| b - a < 0.6).map(|s| [s[0], s[s.len() - 1]]).collect();
                    let home = on_map(&c, st).map(|s| (s.home.clone(), s.home.road(&c, st.d), s.aside, s.guest, s.st.side, s.st.siding.clone()));
                    println!("    문 쪽 {:+} 바닥 {spans:?} 모형 {home:?} 옆 선로 {:.2} 반대 선로 {:.2}", c.door_side(st), siding_at(&c, st.d), gap_at(&c, st.d));
                    wrong.lock().unwrap().push(told);
                }
            }
        }
    };
    std::thread::scope(|s| (0..4).for_each(|_| drop(s.spawn(work))));
    let [_, stations, past, stood, empty, tight] = [next, stations, past, stood, empty, tight].map(AtomicUsize::into_inner);
    println!("열차 {}종, 역 {stations}곳(지나치는 곳 {past}), 기다리는 자리 {stood}개, 승강장이 없는 곳 {empty}, 계단 옆이라 비운 자리 {tight}", jobs.len());
    if std::env::var("KERB").is_err() {
        assert!(stations > 1000 && (calls || stations > 1900 && past > 40), "역을 빠뜨렸습니다");
        assert!(tight * 50 < stood, "비운 자리가 너무 많습니다");
    }
    let wrong = wrong.into_inner().unwrap();
    assert!(wrong.is_empty(), "{}곳에서 발밑에 바닥이 없음", wrong.len());
}

//! Pose continuity before camera/frustum, model or GPU culling.
//! Sample the same Traffic::update and car placements as the running game.
//! An empty Shown is not inferred from a timetable, or counted as a box cull.
use super::*;
use crate::seoul::{
    city,
    network::{Database, departure_course, seoul_network},
};
use std::collections::BTreeSet;

mod dynamics;
mod sweep;

const MONDAY: f64 = 1_798_383_600.; // 2026-12-28, midnight KST.
const DT: f64 = 0.1;
const NEAR: f64 = 120.;
const EPS: f64 = 0.10;
const MAX_ACCEL: f64 = 1.6;

fn read(file: &str) -> Option<Vec<u8>> {
    city::read(&format!("data/{file}")).ok()
}

fn separation(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}

struct Eye {
    at: [f64; 3],
    along: [f64; 2],
}

impl Eye {
    fn on(c: &Course, d: f64, side: f64) -> Self {
        let p = c.frame(c.shift(d, side * (c.half_train - 1.5)));
        Self {
            at: [p.x, p.y + 3.1, p.z],
            along: [p.dx * side, p.dz * side],
        }
    }
    fn near(&self, p: [f64; 3]) -> bool {
        let distance = separation(p, self.at);
        let ahead = (p[0] - self.at[0]) * self.along[0] + (p[2] - self.at[2]) * self.along[1];
        distance <= NEAR && ahead > distance * (30_f64.to_radians()).cos()
    }
}

/// One formation as placed in the scene. Numbers are used when they are
/// present. The game can hand over a physical consist to a new number.
#[derive(Clone)]
struct Body {
    id: String,
    at: f64,
    speed: f64,
    cars: Vec<CarPose>,
}

impl Body {
    fn sample(t: &Traffic, player: f64, reverse: bool, name: &str) -> Option<Self> {
        if reverse {
            if t.other.cars.is_empty() {
                return None;
            }
            let (id, _, at, _, interval) = t
                .scene_runs()
                .filter(|(_, back, d, _, _)| *back && ((d - player).abs() - t.distance).abs() < 0.001)
                .min_by(|a, b| ((a.3 * 3.6 - t.other.motion.speed).abs()).total_cmp(&(b.3 * 3.6 - t.other.motion.speed).abs()))?;
            let id = if interval { format!("#{:?}", t.trajectory?) } else { id?.to_owned() };
            return Some(Self {
                id,
                at,
                speed: t.other.motion.speed / 3.6,
                cars: t.other.cars.clone(),
            });
        }
        let shown = t
            .same
            .iter()
            .find_map(|(i, s)| (t.free_train(*i)?.number == name && !s.cars.is_empty()).then_some(s))?;
        let at = t.scene_runs().find(|(n, b, _, _, _)| !b && *n == Some(name))?.2;
        Some(Self {
            id: name.to_owned(),
            at,
            speed: shown.motion.speed / 3.6,
            cars: shown.cars.clone(),
        })
    }
}

#[derive(Default)]
struct Counts {
    pairs: usize,
    cars: usize,
    loss: usize,
    jump: usize,
    cut: usize,
    hidden: usize,
    missing_cars: usize,
    jumped_cars: usize,
    farther: usize,
    changed: usize,
    tested: BTreeSet<usize>,
    failed: BTreeSet<usize>,
}

/// Compare in world metres. Keep timing cuts and the modeled wall of a
/// separate bore distinct. A changed nearest-train slot is not a car ID.
fn compare(counts: &mut Counts, c: &Course, eye: &Eye, site: usize, label: &str, time: f64, before: &Body, after: Option<&Body>, reverse: bool, cut: bool) {
    let mut loss = 0;
    let mut jump = 0;
    let mut visible = 0;
    let mut hidden = false;
    let mut reason = String::new();
    let same = after.filter(|b| b.id == before.id);
    let v = before.speed.max(same.map_or(0., |b| b.speed));
    let permitted = v * DT + 0.5 * MAX_ACCEL * DT * DT + EPS;
    for car in &before.cars {
        let next = same.and_then(|b| b.cars.iter().find(|p| p.car == car.car));
        if !eye.near(car.position) {
            if next.is_none() {
                counts.farther += 1;
            }
            continue;
        }
        visible += 1;
        if let Some(p) = next {
            let travel = separation(car.position, p.position);
            if travel > permitted || !travel.is_finite() {
                jump += 1;
                if reason.is_empty() {
                    reason = format!("car={} travel={travel:.3} bound={permitted:.3}", car.car);
                }
            }
            continue;
        }
        if reverse {
            let d = same.map_or(before.at - before.speed * DT, |s| s.at) - c.half_train + c.length_of_car * (car.car as f64 + 0.5);
            let station = c.nearest(d);
            let away = station.layout.as_deref() == Some("stacked") || (d - station.d).abs().min((d - station.meets).abs()) > station.half + 3.;
            if c.tunnel(d) && is_tube(c, d) && away {
                hidden = true;
                continue;
            }
        }
        loss += 1;
        if reason.is_empty() {
            reason = format!("car={} xyz={:.2?}", car.car, car.position);
        }
    }
    if visible == 0 {
        return;
    }
    counts.pairs += 1;
    counts.cars += visible;
    counts.tested.insert(site);
    counts.hidden += usize::from(hidden);
    counts.changed += usize::from(after.is_some_and(|b| b.id != before.id));
    counts.loss += usize::from(loss != 0);
    counts.cut += usize::from(loss != 0 && cut);
    counts.jump += usize::from(jump != 0);
    counts.missing_cars += loss;
    counts.jumped_cars += jump;
    if (loss > 0 || jump > 0) && ((counts.failed.insert(site) && counts.failed.len() <= 8) || jump > 0) {
        eprintln!(
            "VANISH kind=metro line={} dir={} site={} station={} at={:.2} time={time:.2} run={} reverse={reverse} loss_cars={loss} jump_cars={jump} cut={cut} replacement={:?} {reason}",
            c.line.code,
            c.dir,
            label,
            c.nearest(before.at).stop.name,
            before.at,
            before.id,
            after.map(|b| &b.id)
        );
    }
}

impl Counts {
    fn summary(&self, c: &Course, kind: &str, sites: usize) {
        eprintln!(
            "VANISH kind={kind} line={} dir={} sites={sites} sampled={} missing={} failed={} pairs={} cars={} loss={} jump={} cut={} box=na hidden={} lost_cars={} jumped_cars={} changed={} farther_cars={}",
            c.line.code,
            c.dir,
            self.tested.len(),
            sites - self.tested.len(),
            self.failed.len(),
            self.pairs,
            self.cars,
            self.loss,
            self.jump,
            self.cut,
            self.hidden,
            self.missing_cars,
            self.jumped_cars,
            self.changed,
            self.farther
        );
    }
}

/// The through express has a real next call on KcS. Its projected service
/// on Kc ends at Neunggok. The tail still occupies the common track there.
#[test]
fn neunggok_tail_must_clear_the_common_road() {
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let (main, branch) = (db.route("Kc"), db.route("KcS"));
    let end = main.stops.iter().position(|s| s.code == "K321").unwrap();
    let original = read_runs(&read(&runs_file("Kc", 0.)).unwrap(), "KcS").unwrap();
    let run = original.iter().find(|r| r.key == "KcS" && r.number == "K2505").unwrap();
    let at = run.calls.iter().position(|call| call.station == end as f64).unwrap();
    let pass = run.calls[at].dep;
    assert!(run.calls[at].arr == 0. && run.calls[at + 1].arr > pass);
    let a = &main.forward[end];
    let b = &branch.forward[end];
    let shared = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let shared_metres = a[..shared].windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum::<f64>();
    let (plan, c) = departure_course(&db, "Kc", end + 1, -1., None, None);
    assert!(shared_metres > c.half_train && a != b);
    let st = c.stations.iter().find(|s| s.stop.code == "K321").unwrap();
    let d = st.meets - 2. * c.half_train - 20.;
    let eye = Eye::on(&c, d, 1.);
    let table = free_timetable(&plan, &c, &net, read).unwrap();
    let mut traffic = Traffic::new(&c, d, 0., Some(table));
    let mut counts = Counts::default();
    let mut previous = None;
    for tick in -2..=2 {
        let now = pass + f64::from(tick) * DT;
        traffic.update(&c, None, d, f64::from(tick + 2) * DT, Some(MONDAY + now), None);
        let sample = Body::sample(&traffic, d, true, "K2505");
        let visible = traffic.other.cars.iter().filter(|p| eye.near(p.position)).count();
        eprintln!(
            "VANISH kind=K321 line=Kc dir=-1 player={d:.3} time={now:.1} shared={shared_metres:.2} id={:?} cars={} near={visible} speed={:.2} box=na",
            sample.as_ref().map(|s| &s.id),
            traffic.other.cars.len(),
            traffic.other.motion.speed / 3.6
        );
        if tick == -1 {
            assert_eq!(sample.as_ref().map(|s| s.id.as_str()), Some("K2505"));
            assert!(visible > 0, "no near car before the projected cut");
        }
        if let Some(old) = &previous {
            compare(&mut counts, &c, &eye, 0, "K321", now - DT, old, sample.as_ref(), true, tick == 0);
        }
        previous = sample;
    }
    counts.summary(&c, "K321", 1);
    assert!(counts.pairs >= 2);
    assert_eq!(
        (counts.loss, counts.jump),
        (0, 0),
        "K2505 disappeared or jumped before the rear cleared the junction"
    );
}

/// A northbound limited terminates upstairs as a different train leaves
/// below. Keep the projected time and signal distance, then check both
/// actual carriage alignments independently of nearest-number selection.
#[test]
fn seoul_surface_terminal_and_subway_departure_are_distinct() {
    use crate::seoul::service::Booking;
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let file = read(&runs_file("K1S", 0.)).unwrap();
    let south = read_runs(&file, "K1S").unwrap();
    let run = south.iter().find(|r| r.key == "K1S" && r.number == "K1904").unwrap();
    let arrival = run.calls.last().unwrap().arr;
    assert_eq!(arrival, 29340.);
    assert!(run.next.is_none() && run.dir < 0. && run.type_ == "서울 급행");
    let booking = Booking { run: run.clone(), runs: south.clone(), day: 0., at: 0 };
    let (_, surface) = departure_course(&db, "K1S", run.calls[0].station as usize, -1., Some(&booking), None);
    let bay = seoul_bay(&surface).expect("ground-level platform");
    assert!(!surface.tunnel(bay.berth));
    let mut local = Counts::default();
    let mut surface_cars = 0;
    for key in ["K1", "K1S", "K1D"] {
        let runs = read_runs(&file, key).unwrap();
        for dir in [1., -1.] {
            let reverse = dir > 0.;
            let origin = if reverse { 0 } else { db.route(key).stops.len() - 1 };
            let (plan, c) = departure_course(&db, key, origin, dir, None, None);
            let stop = c.stations.iter().find(|s| s.stop.code == "133").unwrap();
            assert!(c.tunnel(stop.d) && seoul_bay(&c).is_none());
            let rows = free_trains(&runs, &c.line, dir, origin, &c.track, reverse);
            let i = rows.iter().position(|t| t.number == "K1904").unwrap();
            let j = rows.iter().position(|t| t.number == "S28").unwrap();
            let last = rows[i].calls.last().unwrap();
            assert_eq!((last.arr, last.dep, last.station), (arrival, 0., stop.d));
            let departure = rows[j].calls.iter().find(|p| p.station == stop.d).unwrap();
            assert_eq!((departure.arr, departure.dep), (29310., arrival));
            let roads = continuation::Branches::new(&c, &runs, &rows, 0., reverse);
            let (terminal, rail) = roads.sample(&c, i, &rows[i].calls, arrival, reverse).unwrap();
            let rail = rail.expect("northbound surface alignment");
            assert_eq!(terminal.at, c.on_the_way(stop.d, reverse));
            assert!(roads.seoul.path(j, terminal.at).is_none());
            let below = c.frame(terminal.at);
            let above = rail.position(terminal.at);
            assert!(above[1] > below.y);
            let (before, approach) = roads.sample(&c, i, &rows[i].calls, arrival - DT, reverse).unwrap();
            let approach = approach.unwrap();
            let pass = run.calls[run.calls.len() - 2].clone();
            let previous = &surface.stations[surface.travel_index(pass.station as usize)];
            let surface_speed = (bay.berth - previous.d) / (arrival - pass.dep);
            let bound = surface_speed * DT + 0.5 * MAX_ACCEL * DT * DT + EPS;
            let actual = [Call::new(bay.d, arrival, 0.)];
            let observer = bay.berth - (2. * surface.half_train + 32.);
            if key == "K1" && dir > 0. {
                eprintln!("VANISH_LOCAL_STOP line=K1 dir=1 station=서울역 d={:.6} berth={:.6} meets={:.6} d_minus_berth={:.6} half={:.3} player={:.6}",
                    stop.d, stop.berth, stop.meets, stop.d - stop.berth, c.half_train, stop.d - 2. * c.half_train - 32.);
            }
            if key == "K1S" && dir < 0. {
                let ydp = surface.stations.iter().find(|s| s.stop.name == "영등포").unwrap();
                for tick in -2..=2 {
                    let now = arrival + f64::from(tick) * DT;
                    let sample = roads.sample(&c, i, &rows[i].calls, now, reverse);
                    let (source, point, reference_speed) = if tick <= 0 {
                        let (t, route) = sample.unwrap();
                        ("surface_path", route.unwrap().position(t.at), t.v)
                    } else {
                        assert!(sample.is_none());
                        let held = continuation::at_berth(&surface, &actual, now, false, observer, true).unwrap();
                        let q = surface.frame(held.at);
                        ("berth_hold", [q.x, q.y, q.z], held.v)
                    };
                    // Project the actual displayed rail point onto the
                    // passenger's booked course, checking the residual.
                    let mut at = bay.berth;
                    for _ in 0..3 {
                        let p = surface.frame(at);
                        at = surface.shift(at, p.dx * (point[0] - p.x) + p.dz * (point[2] - p.z));
                    }
                    let p = surface.frame(at);
                    let residual = separation(point, [p.x, p.y, p.z]);
                    let speed = if tick < 0 { surface_speed } else { 0. };
                    eprintln!("VANISH_BAY line=K1S dir=-1 run=K1904 time={now:.1} source={source} bay={:.6} yeongdeungpo_d={:.6} yeongdeungpo_berth={:.6} at={at:.6} delta={:.6} xyz={point:.4?} path_mps={speed:.6} reference_mps={reference_speed:.6} residual={residual:.6}",
                        bay.berth, ydp.d, ydp.berth, at - bay.berth);
                    assert!(residual <= EPS);
                }
            }
            let mut max_move = 0_f64;
            let mut max_hold = 0_f64;
            for car in 0..surface.line.train.count as usize {
                let direct = surface.coach(surface.car(bay.berth, car as f64));
                let at = rail.car(terminal.at, car);
                let error = separation(at.position, [direct.x, direct.y, direct.z]);
                assert!(error <= EPS, "{key} {dir} K1904 car={car} error={error}");
                let prior = approach.car(before.at, car);
                let move_by = separation(prior.position, at.position);
                assert!(move_by <= bound, "{key} {dir} approach car={car} move={move_by} bound={bound}");
                max_move = max_move.max(move_by);
                // The underground player cannot see this surface road.
                // Test the terminal model itself on the limited's actual
                // course, separately from the underground Traffic sample.
                for tick in [1., 2.] {
                    let now = arrival + tick * DT;
                    let held = continuation::at_berth(&surface, &actual, now, false, observer, true).unwrap();
                    assert_eq!((held.at, held.v), (bay.berth, 0.));
                    assert!(continuation::at_berth(&surface, &actual, now, false, observer, false).is_none());
                    let stationary = surface.coach(surface.car(held.at, car as f64));
                    let delta = separation(at.position, [stationary.x, stationary.y, stationary.z]);
                    assert!(delta <= EPS, "{key} {dir} terminal car={car} delta={delta}");
                    max_hold = max_hold.max(delta);
                }
                surface_cars += 1;
            }
            eprintln!("VANISH_SURFACE line={key} dir={dir} run=K1904 kind=rail_pose_hold time={arrival} approach={max_move:.4} bound={bound:.4} hold={max_hold:.4} berth={above:.3?} cars={}", surface.line.train.count);
            let before = local.pairs;
            for side in [1., -1.] {
                let d = stop.d - side * (2. * c.half_train + 32.);
                let eye = Eye::on(&c, d, side);
                let bore = [-1., 0., 1.].map(|k| c.tunnel(d + k * c.half_train));
                let levels = [-1., 0., 1.].map(|k| {
                    let p = c.shift(terminal.at, k * c.half_train);
                    [c.frame(p).y, rail.position(p)[1]]
                });
                eprintln!("VANISH_PORTAL line={key} dir={dir} side={side} d={d:.3} tunnel={bore:?} local_surface_y={levels:.3?}");
                assert!(rail.separate(&c, d), "{key} {dir} side={side}");
                let mut traffic = Traffic::new(&c, d, 0., free_timetable(&plan, &c, &net, read));
                let mut last = None;
                for tick in -2..=2 {
                    let now = arrival + f64::from(tick) * DT;
                    traffic.update(&c, None, d, f64::from(tick + 2) * DT, Some(MONDAY + now), None);
                    assert_eq!(traffic.scene_runs().filter(|(id, _, _, _, _)| *id == Some("K1904")).count(), 0);
                    let body = Body::sample(&traffic, d, reverse, "S28").expect("subway departure remains in view");
                    assert_eq!(body.id, "S28");
                    // Prove slot ownership independently of matching the
                    // scalar distance in Body::sample. Compare each placed
                    // carriage with the corresponding surface-terminal car.
                    if reverse {
                        let selected = traffic.visible_other.unwrap();
                        let visible = &traffic.timetable.as_ref().unwrap()[selected % 2].against[selected / 2];
                        assert_eq!(visible.number, body.id);
                        assert_eq!(traffic.other.cars, body.cars);
                    } else {
                        let mut shown = traffic.same.iter().filter(|(id, s)| {
                            !s.cars.is_empty() && traffic.free_train(*id).is_some_and(|t| t.number == body.id)
                        });
                        assert_eq!(shown.next().unwrap().1.cars, body.cars);
                        assert!(shown.next().is_none());
                    }
                    assert_eq!(body.cars.len(), body.cars.iter().map(|p| p.car).collect::<BTreeSet<_>>().len());
                    for placed in &body.cars {
                        let express = rail.car(terminal.at, placed.car);
                        assert!(placed.position[1] < express.position[1], "{key} {dir} station 133 car={} S28={:?} K1904={:?}",
                            placed.car, placed.position, express.position);
                    }
                    if (-1..=1).contains(&tick) {
                        let head = body.cars.first().unwrap();
                        let tail = body.cars.last().unwrap();
                        eprintln!("VANISH_SUBWAY line={key} dir={dir} side={side} run=S28 time={now:.1} speed={:.2} first={} xyz={:.3?} last={} xyz={:.3?}", body.speed, head.car, head.position, tail.car, tail.position);
                    }
                    if let Some(previous) = &last {
                        compare(&mut local, &c, &eye, before, "133-subway", now - DT, previous, Some(&body), reverse, false);
                    }
                    last = Some(body);
                }
            }
            eprintln!("VANISH_SEOUL line={key} dir={dir} time={arrival} surface=K1904 subway=S28 projected={:.2} bay={above:.2?} subway_y={:.2} pairs={}", terminal.at, below.y, local.pairs - before);
            assert_eq!(local.pairs - before, 8);
        }
    }
    eprintln!("VANISH_PHYSICAL site=seoul surface_cars={surface_cars} pairs={} cars={} loss={} jump={}", local.pairs, local.cars, local.loss, local.jump);
    assert_eq!((surface_cars, local.pairs, local.loss, local.jump), (60, 48, 0, 0));
}

/// The upper end of the line and the two Gwangmyeong stopping centres
/// are different markers. Probe each rear view independently. The camera
/// looking diagonally across the islands is supplementary. Its eye, field
/// of view, range, car IDs and displacement threshold do not change.
#[test]
fn gwangmyeong_rear_views_at_the_two_real_berths() {
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let key = "K1G";
    let runs = read_runs(&read(&runs_file(key, 0.)).unwrap(), key).unwrap();
    let mut observed = BTreeSet::new();
    for dir in [1., -1.] {
        let origin = if dir > 0. { 0 } else { db.route(key).stops.len() - 1 };
        let (plan, c) = departure_course(&db, key, origin, dir, None, None);
        let stop = c.stations.iter().find(|s| s.stop.code == "P144-1").unwrap();
        for reverse in [false, true] {
            let rows = free_trains(&runs, &c.line, dir, origin, &c.track, reverse);
            let arriving = reverse != (dir > 0.);
            let target = if arriving { "K7005" } else { "K7004" };
            let row = rows.iter().find(|t| t.number == target).unwrap();
            let call = row.calls.iter().find(|q| q.station == stop.d).unwrap();
            let time = call.arr.max(call.dep);
            let berth = c.on_the_way(call.station, reverse);
            let d = berth + 2. * c.half_train + 32.;
            if !(0. ..=c.length).contains(&d) {
                eprintln!("VANISH_REAR line={key} dir={dir} reverse={reverse} target={target} mark={:.3} berth={berth:.3} d={d:.3} length={:.3} outside=true", call.station, c.length);
                continue;
            }
            let eye = Eye::on(&c, d, -1.);
            let mut traffic = Traffic::new(&c, d, 0., free_timetable(&plan, &c, &net, read));
            let mut frames = vec![];
            for tick in -2..=2 {
                let now = time + f64::from(tick) * DT;
                traffic.update(&c, None, d, f64::from(tick + 2) * DT, Some(MONDAY + now), None);
                frames.push(Body::sample(&traffic, d, reverse, target).filter(|s| s.id == target));
            }
            let Some(at) = &frames[2] else {
                eprintln!("VANISH_REAR line={key} dir={dir} reverse={reverse} target={target} mark={:.3} berth={berth:.3} d={d:.3} missing=true", call.station);
                continue;
            };
            let first = at.cars.first().unwrap().position;
            let last = at.cars.last().unwrap().position;
            let dx = (first[0] + last[0]) / 2. - eye.at[0];
            let dz = (first[2] + last[2]) / 2. - eye.at[2];
            let r = dx.hypot(dz);
            assert!(r > 0.);
            let slant = Eye { at: eye.at, along: [dx / r, dz / r] };
            for (view, observer) in [("rear", &eye), ("rear_to_berth", &slant)] {
                let mut counts = Counts::default();
                for (i, pair) in frames.windows(2).enumerate() {
                    if let Some(a) = &pair[0] {
                        compare(&mut counts, &c, observer, 0, "P144-1", time + (i as f64 - 2.) * DT, a, pair[1].as_ref(), reverse, arriving);
                    }
                }
                eprintln!("VANISH_REAR line={key} dir={dir} reverse={reverse} target={target} time={time} view={view} mark={:.3} berth={berth:.3} d={d:.3} first={first:.2?} last={last:.2?} pairs={} cars={} loss={} jump={} missing={}",
                    call.station, counts.pairs, counts.cars, counts.loss, counts.jump, counts.pairs == 0);
                if counts.pairs > 0 {
                    observed.insert(target);
                }
                assert_eq!((counts.loss, counts.jump), (0, 0));
            }
        }
    }
    assert_eq!(observed, BTreeSet::from(["K7004", "K7005"]), "missing rear coverage");
}

/// Proof for the sweep and the independent handover regression. Record
/// the raw service-number change even when every car passes this check.
fn seongsu_continuation(
    from: &crate::seoul::service::Run, to: &crate::seoul::service::Run, stop: usize, pass: f64,
    old: &Body, new: &Body, active: [usize; 2],
) -> bool {
    let Some((arrive, depart)) = from.calls.last().zip(to.calls.first()) else { return false };
    if from.key != "K2" || to.key != from.key || from.dir != to.dir || from.number == to.number
        || from.next.as_deref() != Some(to.number.as_str()) || old.id != from.number || new.id != to.number
        || arrive.station != stop as f64 || depart.station != arrive.station || depart.dep != pass
        || arrive.arr <= 0. || arrive.arr > pass || arrive.dep != 0. || depart.arr != 0.
        || active != [1, 1] || old.cars.len() != 10 || new.cars.len() != 10
        || !old.speed.is_finite() || !new.speed.is_finite()
    {
        return false;
    }
    let bound = old.speed.max(new.speed) * DT + 0.5 * MAX_ACCEL * DT * DT + EPS;
    // Ten distinct IDs on both sides, without relying on vector order.
    (0..10).all(|i| {
        let a = old.cars.iter().find(|p| p.car == i);
        let b = new.cars.iter().find(|p| p.car == i);
        a.zip(b).is_some_and(|(p, q)| separation(p.position, q.position) <= bound)
    })
}

/// The number changes at Seongsu. Keep the strict old-number sweep intact,
/// and check whether the scheduled successor physically took over each car.
#[test]
fn seongsu_follow_the_same_cars_across_service_numbers() {
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let runs = read_runs(&read(&runs_file("K2", 0.)).unwrap(), "K2").unwrap();
    let stop = db.route("K2").stops.iter().position(|s| s.name == "성수").unwrap();
    let mut tested = 0;
    let mut physical = Counts::default();
    let mut number_changes = 0;
    for dir in [1., -1.] {
        let (plan, c) = departure_course(&db, "K2", 0, dir, None, None);
        let station = c.stations.iter().find(|s| s.stop.name == "성수").unwrap();
        for reverse in [false, true] {
            let direction = if reverse { -dir } else { dir };
            // Match the sweep's ordering exactly. Two inner-circle runs
            // are tied at 90 seconds either side of the selected hour.
            let rows = free_trains(&runs, &c.line, dir, 0, &c.track, reverse);
            let changes = rows.iter().filter_map(|row| {
                let last = row.calls.last()?;
                (row.onward && last.station == station.d).then_some((&row.number, last.dep))
            });
            let (number, pass) = changes.min_by(|a, b| (a.1 - 28800.).abs().total_cmp(&(b.1 - 28800.).abs())).unwrap();
            let from = runs.iter().find(|r| r.key == "K2" && r.dir == direction && &r.number == number).unwrap();
            let to = runs.iter().find(|n| n.key == from.key && n.dir == from.dir && Some(&n.number) == from.next.as_ref()).unwrap();
            assert_eq!(to.calls.first().unwrap().dep, pass);
            assert_eq!(from.calls.last().unwrap().station, to.calls[0].station);
            for side in [1., -1.] {
                let d = station.d - side * (2. * c.half_train + 32.);
                let eye = Eye::on(&c, d, side);
                let mut traffic = Traffic::new(&c, d, 0., free_timetable(&plan, &c, &net, read));
                let mut sample = |i: i32, number: &str| {
                    traffic.update(&c, None, d, f64::from(i + 1) * DT, Some(MONDAY + pass + f64::from(i) * DT), None);
                    let active = traffic.scene_runs().filter(|(n, back, _, _, _)| {
                        *back == reverse && (*n == Some(from.number.as_str()) || *n == Some(to.number.as_str()))
                    }).count();
                    assert_eq!(active, 1);
                    let body = Body::sample(&traffic, d, reverse, number).expect("physical car sample around handover");
                    assert_eq!(body.id, number);
                    (body, active)
                };
                let (a, before) = sample(-1, &from.number);
                let (b, after) = sample(0, &to.number);
                let observed = [before, after];
                assert!(seongsu_continuation(from, to, stop, pass, &a, &b, observed));
                let limit = a.speed.max(b.speed) * DT + 0.5 * MAX_ACCEL * DT * DT + EPS;
                if tested == 0 {
                    // Corrupt only copies of the measured records.
                    let mut wrong = (**from).clone();
                    wrong.next = Some(from.number.clone());
                    assert!(!seongsu_continuation(&wrong, to, stop, pass, &a, &b, observed));
                    let mut short = b.clone();
                    short.cars.pop();
                    assert!(!seongsu_continuation(from, to, stop, pass, &a, &short, observed));
                    let mut duplicate = b.clone();
                    duplicate.cars[0].car = b.cars[1].car;
                    assert!(!seongsu_continuation(from, to, stop, pass, &a, &duplicate, observed));
                    let mut jumped = b.clone();
                    jumped.cars[0].position[0] += 2. * limit + EPS;
                    assert!(!seongsu_continuation(from, to, stop, pass, &a, &jumped, observed));
                    assert!(!seongsu_continuation(from, to, stop, pass, &a, &b, [1, 2]));
                    eprintln!("VANISH_NEGATIVE site=seongsu rejected=5 cases=wrong_next,missing_car,duplicate_car,displacement,duplicate_train");
                }
                assert_eq!(a.cars.len(), c.line.train.count as usize);
                assert_eq!(a.cars.len(), b.cars.len());
                let mut near = 0;
                for car in &a.cars {
                    let Some(other) = b.cars.iter().find(|p| p.car == car.car) else {
                        physical.loss += 1;
                        continue;
                    };
                    let distance = separation(car.position, other.position);
                    physical.jump += usize::from(!distance.is_finite() || distance > limit);
                    assert!(distance <= limit, "{}→{} {} {distance}", from.number, to.number, car.car);
                    near += usize::from(eye.near(car.position));
                }
                assert_eq!((physical.loss, physical.jump), (0, 0), "{}→{}", from.number, to.number);
                assert!(near > 0);
                eprintln!("VANISH_HANDOVER line=K2 dir={dir} reverse={reverse} side={side} time={pass} old={} new={} cars={} near={near} loss=0 jump=0", from.number, to.number, b.cars.len());
                number_changes += usize::from(a.id != b.id);
                physical.cars += near;
                physical.pairs += 1;
                tested += 1;
            }
        }
    }
    assert_eq!(tested, 8);
    eprintln!("VANISH_PHYSICAL site=seongsu number_changes={number_changes} pairs={} cars={} total_cars={} loss={} jump={}", physical.pairs, physical.cars, tested * 10, physical.loss, physical.jump);
    assert_eq!((number_changes, physical.pairs, physical.loss, physical.jump), (8, 8, 0, 0));
}

#[test]
fn arrival_retains_only_the_observed_train_until_it_leaves_view() {
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let runs = read_runs(&read(&runs_file("K1", 0.)).unwrap(), "K1").unwrap();
    let run = runs.iter().find(|r| r.key == "K1" && r.number == "K31").unwrap();
    let end = run.calls.last().unwrap();
    assert_eq!(end.dep, 0.);
    for reverse in [false, true] {
        let dir = if reverse { -1. } else { 1. };
        let (plan, c) = departure_course(&db, "K1", if reverse { end.station as usize } else { 0 }, dir, None, None);
        let st = c.stations.iter().find(|s| s.stop.name == "인천").unwrap();
        let at = if reverse { st.meets } else { st.berth };
        let d = at - dir * (2. * c.half_train + 32.);
        let mut scene = Traffic::new(&c, d, 0., free_timetable(&plan, &c, &net, read));
        let mut check = |elapsed: f64, player: f64| {
            scene.update(&c, None, player, elapsed, Some(MONDAY + end.arr - DT + elapsed), None);
            let mut found = scene.scene_runs().filter(|t| t.0 == Some("K31") && t.1 == reverse);
            let out = found.next().map(|t| (t.2, t.3));
            assert!(found.next().is_none(), "arrival duplicated");
            out
        };
        assert!(check(0., d).is_some());
        for t in [2. * DT, 1.] {
            let (point, speed) = check(t, d).expect("observed arrival disappeared");
            assert!((point - at).abs() < 1e-6 && speed == 0.);
        }
        assert_eq!(check(2., at - dir * (SEEN + 600.)), None);
        assert_eq!(check(3., d), None);
    }
}

/// A five-minute turnback is an estimate. The observer can still be at
/// the same platform at that second. Replay an actual subsequent arrival
/// and check both that it wins and that the previous body is not duplicated.
#[test]
fn stationary_observer_keeps_the_berth_until_the_next_train_takes_it() {
    use std::sync::Arc;
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let runs = read_runs(&read(&runs_file("K1", 0.)).unwrap(), "K1").unwrap();
    let run = |id: &str| runs.iter().find(|r| r.key == "K1" && r.number == id).unwrap().clone();
    let rows = Arc::new(vec![run("K31"), run("S33")]);
    let first = rows[0].calls.last().unwrap();
    let next = rows[1].calls.last().unwrap();
    assert_eq!(first.station, next.station);
    assert!(next.arr > first.arr + TURN);
    for reverse in [false, true] {
        let dir = if reverse { -1. } else { 1. };
        let origin = if reverse { first.station as usize } else { 0 };
        let (_, c) = departure_course(&db, "K1", origin, dir, None, None);
        let st = c.stations.iter().find(|s| s.stop.name == "인천").unwrap();
        let at = if reverse { st.meets } else { st.berth };
        let d = at - dir * (2. * c.half_train + 32.);
        let table = [FreeDay::new(&c, &rows, origin), FreeDay::default()];
        let mut scene = Traffic::new(&c, d, 0., Some(table));
        let mut check = |s: f64, expected: &str| {
            scene.update(&c, None, d, DT + s, Some(MONDAY + first.arr + s), None);
            let occupied: Vec<_> = scene.scene_runs()
                .filter(|t| t.1 == reverse && (t.2 - at).abs() < c.half_train)
                .map(|t| t.0.unwrap())
                .collect();
            assert_eq!(occupied, [expected], "time={s} rev={reverse}");
            let body = Body::sample(&scene, d, reverse, expected).unwrap();
            assert_eq!(body.id, expected);
            assert!(!body.cars.is_empty());
            if (0. ..=TURN + DT).contains(&s) {
                assert_eq!(body.speed, 0.);
                assert!((body.at - at).abs() < 1e-6);
            }
            body
        };
        check(-DT, "K31");
        let arrived = check(DT, "K31");
        check(STAY, "K31");
        for time in [TURN - DT, TURN, TURN + DT] {
            let parked = check(time, "K31");
            assert_eq!(parked.cars, arrived.cars, "movement at the estimated deadline");
        }
        check(next.arr - first.arr - DT, "S33");
        eprintln!("VANISH_HOLD line=K1 reverse={reverse} deadline_pairs=2 lost=0 moved=0 duplicates=0 successor=S33");
    }
}

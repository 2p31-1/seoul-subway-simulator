//! GTX-A의 시각표와, 수서~동탄에서 만나는 GTX와 고속열차.
use crate::{board, line, runs};
use seoul_port::course::{Course, MARGIN, STEP};
use seoul_port::scene::intercity::{IntercityTraffic, Roads, TrainId};
use seoul_port::scene::traffic::Traffic;
use seoul_port::scene::way::gap_at;
use seoul_port::seoul::service::{Run, counterpart, departures};
use seoul_port::simulation::{Mode, Phase};
use std::collections::BTreeSet;

#[test]
fn the_gtx_runs_as_often_as_published() {
    for day in [0., 1.] {
        for (key, trains) in [("KoS", 60), ("Ko", 141)] {
            let last = line(key).stops.len() - 1;
            for (index, dir) in [(0, 1.), (last, -1.)] {
                assert_eq!(departures(&runs(key, day), key, index, dir, day).len(), trains, "{key} {dir} {day}");
            }
        }
    }
}

#[test]
fn the_light_railways_run_as_often_as_published() {
    // 신림선은 이 밖에 보라매병원에서 관악산으로 나오는 열차가 평일 10편, 휴일 6편 있다.
    for (key, trains) in [("Kn", [[182, 192], [150, 156]]), ("Kl", [[258, 258], [212, 212]])] {
        let last = line(key).stops.len() - 1;
        for day in 0..2 {
            for (index, dir, n) in [(0, 1., trains[day][0]), (last, -1., trains[day][1])] {
                assert_eq!(departures(&runs(key, day as f64), key, index, dir, day as f64).len(), n, "{key} {dir} {day}");
            }
        }
    }
}

// KoS 하행의 맞은편 열차는 상행선의 실제 길이를 따라간다. 화면의
// 역산표나 배치 함수를 쓰지 않고, 반대편 선형의 2 m 표본을 직접 잰다.
// 상행에서 마주치는 하행은 기준 선형을 그대로 쓴다.
const CM: f64 = 0.01;
// An independent integral of the four changes in speed on the three GTX-A
// legs. The timetable gives both end times; a linear distance fraction would
// already put X32 some 219 m away from its cars at 10:07:17.750.
// This reference uses areas and the integral of two rectangular pulses,
// never the game's profile, projected calls or lane transformation.
fn gtx_distance(distance: f64, seconds: f64, elapsed: f64) -> f64 {
    const POWER: f64 = 13.4;
    const PULL: f64 = 2.5 / 3.6;
    const BRAKE: f64 = 3. / 3.6;
    const JERK: f64 = 0.90;
    const COAST: f64 = 0.025;
    const KNEE: f64 = POWER / PULL;
    let pulse = |dv: f64, a: f64| {
        if dv <= 0. { return (0., 0.); }
        let rise = (a / JERK).min((dv / JERK).sqrt());
        (rise, dv / (JERK * rise))
    };
    let span = |dv, a| {
        let (r, h) = pulse(dv, a);
        r + h
    };
    let durations = |peak: f64, drift: f64| [
        span(KNEE, PULL), span(peak - KNEE, POWER / peak), span(drift, COAST), span(peak - drift, BRAKE),
    ];
    let area = |peak: f64, drift| {
        let [a, b, c, d] = durations(peak, drift);
        peak * seconds - (peak - KNEE * 0.5) * a - ((peak - KNEE) * b + drift * c + (peak + drift) * d) * 0.5
    };
    let solve = |drift| {
        // Every tested leg reaches the power-limited range but stays under
        // the 180 km/h ceiling. Fail explicitly if either assumption changes.
        let (mut lo, mut hi) = (KNEE, 180. / 3.6);
        assert!(area(lo, drift) < distance && distance < area(hi, drift));
        for _ in 0..56 {
            let v = 0.5 * (lo + hi);
            if area(v, drift) < distance { lo = v; } else { hi = v; }
        }
        (lo + hi) * 0.5
    };
    let first = solve(0.);
    let cruise = seconds - durations(first, 0.).into_iter().sum::<f64>();
    let drift = (0.10 * first).min(0.35 * cruise * COAST);
    assert!(drift > 0.01);
    let peak = solve(drift);
    let [a, b, c, d] = durations(peak, drift);
    assert!(a + b + c + d < seconds);
    let integral = |dv: f64, accel: f64, t: f64| {
        let (r, h) = pulse(dv, accel);
        let cube = |q: f64| q.max(0.).powi(3);
        if t >= r + h {
            dv * (t - 0.5 * (r + h))
        } else {
            JERK / 6. * (cube(t) - cube(t - r) - cube(t - h) + cube(t - r - h))
        }
    };
    integral(KNEE, PULL, elapsed)
        + integral(peak - KNEE, POWER / peak, elapsed - a)
        - integral(drift, COAST, elapsed - (seconds - c - d))
        - integral(peak - drift, BRAKE, elapsed - (seconds - d))
}

struct Opposite<'a> {
    course: &'a Course,
    lengths: Vec<f64>,
}
impl<'a> Opposite<'a> {
    fn new(c: &'a Course) -> Self {
        let mut lengths = vec![];
        if c.dir > 0. {
            let other = &c.track.facing.as_ref().unwrap().0;
            assert_eq!(other.dir, -1.);
            let mut prev = other.frame(-MARGIN);
            let mut sum = 0.;
            for i in 0..other.samples() {
                let p = other.frame(i as f64 * STEP - MARGIN);
                sum += (p.x - prev.x).hypot(p.z - prev.z);
                lengths.push(sum);
                prev = p;
            }
        }
        Self { course: c, lengths }
    }

    // 두 방향 모두 플레이어가 진행하는 방향으로 증가하는 눈금이다.
    fn metres(&self, at: f64) -> f64 {
        if self.lengths.is_empty() {
            return at;
        }
        let t = (self.course.length - at + MARGIN) / STEP;
        let i = t.floor() as usize;
        -(self.lengths[i] + t.fract() * (self.lengths[i + 1] - self.lengths[i]))
    }

    fn chainage(&self, metres: f64) -> f64 {
        if self.lengths.is_empty() {
            return metres;
        }
        let (mut lo, mut hi) = (-MARGIN / 2., self.course.length + MARGIN / 2.);
        for _ in 0..36 {
            let mid = (lo + hi) / 2.;
            if self.metres(mid) < metres { lo = mid; } else { hi = mid; }
        }
        (lo + hi) / 2.
    }

    // 첫 좌표는 기준선, 둘째는 반대 선로를 독립 실측한 호장, 셋째는 옛 등속 가정이다.
    fn scheduled(&self, run: &Run, time: f64) -> (f64, f64, f64) {
        let at = |i: usize| {
            let k = self.course.travel_index(run.calls[i].station as usize);
            let stop = &self.course.stations[k];
            (stop.d, self.metres(stop.meets))
        };
        for (i, pair) in run.calls.windows(2).enumerate() {
            let (start, end) = (pair[0].dep, pair[1].arr);
            let (a, left) = at(i);
            if time <= start {
                return (a, left, left);
            }
            if time < end {
                let (b, right) = at(i + 1);
                let distance = (b - a).abs();
                let x = gtx_distance(distance, end - start, time - start);
                let progress = x / distance;
                let linear = (time - start) / (end - start);
                return (a + (b - a) * progress, left + (right - left) * progress, left + (right - left) * linear);
            }
        }
        let (d, length) = at(run.calls.len() - 1);
        (d, length, length)
    }

    fn car_error(&self, metres: f64, car: usize, [x, y, z]: [f64; 3]) -> f64 {
        let c = self.course;
        let centre = metres - c.half_train + (car as f64 + 0.5) * c.length_of_car;
        if c.dir > 0. {
            // 상행 전용 선로에서는 양쪽 대차가 놓이는 점의 중간이 차체 중심이다.
            let other = &c.track.facing.as_ref().unwrap().0;
            let truck = |offset| other.frame(c.length - self.chainage(centre + offset));
            let span = 0.348 * c.length_of_car;
            let (p, q) = (truck(-span), truck(span));
            return (x - (p.x + q.x) / 2.).hypot(y - (p.y + q.y) / 2.).hypot(z - (p.z + q.z) / 2.);
        }
        // 반대 방향은 기준 단면의 종·횡·높이 성분을 각각 검산한다.
        let p = c.frame(centre);
        let (dx, dz) = (x - p.x, z - p.z);
        let cross = dz * p.dx - dx * p.dz;
        let rail = p.onto(gap_at(c, centre) * c.layout_sign(centre));
        (dx * p.dx + dz * p.dz).hypot(y - p.y).hypot(cross - rail)
    }
}

#[derive(Default, Clone)]
struct Encounter {
    samples: usize,
    cars: usize,
    old_hits: usize,
    raw_gap: f64,
    centre_error: f64,
    car_error: f64,
}

/// 수서와 동탄 사이를 한 번 가는 동안 만나는 열차. 시각표에서 센 것과 화면에 나온 것이 같아야 한다.
#[test]
fn a_trip_to_dongtan_meets_the_trains_of_the_timetable() {
    for (dir, hour) in [(1., 10.), (-1., 17.)] {
        let index = if dir > 0. { 0 } else { line("KoS").stops.len() - 1 };
        let day = runs("KoS", 0.);
        let trips = departures(&day, "KoS", index, dir, 0.);
        let b = trips.iter().find(|b| b.run.calls[b.at].dep / 3600. > hour).unwrap();
        let mut s = board("KoS", index, dir, Some(b), Mode::Ride);
        s.set_signals(true);
        let c = s.course.clone();
        let service = c.track.service.clone().unwrap();
        let track = Opposite::new(&c);
        let opposing: Vec<&Run> = service.signal_trains.iter().flatten().filter(|s| s.reverse).enumerate().map(|(i, train)| {
            assert_eq!(train.calls, service.opposing[i]);
            let row = day.iter().find(|r| r.key == "KoS" && r.dir == -dir && r.number == train.number).unwrap();
            assert_eq!(row.calls.len(), train.calls.len());
            for (src, placed) in row.calls.iter().zip(&train.calls) {
                let k = c.travel_index(src.station as usize);
                assert_eq!((c.stations[k].d, src.arr, src.dep), (placed.station, placed.arr, placed.dep));
            }
            row.as_ref()
        }).collect();
        assert_eq!(opposing.len(), service.opposing.len());
        let mut encounters = vec![Encounter::default(); opposing.len()];
        let mut traffic = Traffic::new(&c, s.position, 0., None);
        let mut express = IntercityTraffic::new(&c).unwrap();
        let (mut due, mut seen) = (BTreeSet::new(), BTreeSet::new());
        let (mut fast, mut shown, mut same) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        let mut hidden = 0;
        let roads = Roads::new(&c);
        while s.elapsed < 2400. && s.phase != Phase::End {
            s.step(0.25);
            let time = s.service_time();
            traffic.update(&c, s.plan.service.as_deref(), s.position, s.elapsed, None, s.signals.as_ref());
            // 화면에 나올 만큼 가까운 GTX.
            let near = service
                .opposing
                .iter()
                .enumerate()
                .filter_map(|(i, calls)| Some((i, counterpart(calls, time, true)?.at)));
            // 성남과 구성의 앞뒤에서는 GTX의 선로마다 둥근 굴이 따로 있어, 옆 굴의 열차가 보이지 않는다.
            let walled = |at: f64| roads.walled_off(&c, at, gap_at(&c, at));
            for (i, at) in near.filter(|(_, at)| (at - s.position).abs() < 300. && !walled(*at)) {
                due.insert(i);
                if traffic.other.cars.is_empty() {
                    continue;
                }
                let run = opposing[i];
                let number = run.number.as_str();
                let mut rows = traffic.scene_runs().filter(|t| t.0 == Some(number) && t.1 && !t.4);
                let placed = rows.next().expect("missing scheduled GTX").2;
                assert!(rows.next().is_none(), "duplicate {number} at {time}");
                let (reference, metres, uniform) = track.scheduled(run, time);
                assert!((at - reference).abs() < CM, "{number} {time} raw={at} independent={reference}");
                if number == "X32" && (time - 36_437.75).abs() < 1e-5 {
                    let old = track.chainage(uniform);
                    println!("GTX X32 {time} raw={at} uniform={old} scheduled={} placed={placed}", track.chainage(metres));
                    assert!((old - placed).abs() > 200.);
                }
                let expected = track.chainage(metres);
                let distance = |p: f64| (traffic.distance - (p - s.position).abs()).abs();
                let error = (placed - expected).abs().max((track.metres(placed) - metres).abs());
                assert!(error < CM && distance(expected) < CM, "{number} {time}: raw={at} expected={expected} placed={placed} gap={}", traffic.distance);

                let row = &mut encounters[i];
                row.samples += 1;
                row.old_hits += usize::from(distance(at) < CM);
                row.raw_gap = row.raw_gap.max(distance(at));
                row.centre_error = row.centre_error.max(error.max(distance(expected)));
                let mut previous: Option<usize> = None;
                for car in &traffic.other.cars {
                    assert!(car.car < c.line.train.count as usize && previous.is_none_or(|k| k < car.car));
                    let miss = track.car_error(metres, car.car, car.position);
                    assert!(miss < CM, "{number} {time} car {} error {miss} m", car.car);
                    // 실제 이웃 칸 번호로 바꾸면 같은 몸체가 통과할 수 없다.
                    if let Some(k) = previous {
                        assert!(track.car_error(metres, k, car.position) >= CM);
                    }
                    row.car_error = row.car_error.max(miss);
                    row.cars += 1;
                    previous = Some(car.car);
                }
                seen.insert(i);
            }
            let cars: Vec<[f64; 2]> = traffic.other.cars.iter().map(|p| [p.position[0], p.position[2]]).collect();
            let state = s.state();
            express.update(&state, &cars, s.signals.as_ref());
            let clock = seoul_port::scene::intercity::intercity_clock(&state);
            for (i, path) in express.paths().iter().enumerate() {
                let drawn = express.trains().iter().any(|t| t.id == TrainId::Road(i) && !t.cars.is_empty());
                if path.forward > 0. {
                    if s.signals.as_ref().unwrap().guest(i, time).is_some() {
                        same.insert(i);
                    }
                    continue;
                }
                let at = seoul_port::scene::intercity::position_on_day(&path.calls, -1., path.days, clock);
                // 수서에서 4.45 km까지는 고속열차의 굴이 따로 있다.
                let margins = if dir > 0. { [4800., 1000.] } else { [1000., 4800.] };
                let (from, to) = (c.stations[0].d + margins[0], c.stations.last().unwrap().d - margins[1]);
                if at.is_some_and(|at| (at - s.position).abs() < 100. && at > from && at < to && !walled(at)) {
                    fast.insert(i);
                    hidden += usize::from(!drawn);
                    if drawn {
                        shown.insert(i);
                    }
                }
            }
            if let Some(signals) = &s.signals {
                assert_eq!(signals.overlap_of(s.position), None, "{dir} at {:.0}", s.position);
            }
        }
        println!(
            "KoS {dir} {}: 맞은편 GTX {}편, 맞은편 고속열차 {}편(가려진 토막 {hidden}), 같은 방향 고속열차 {}편, {:.0}초",
            b.run.number,
            seen.len(),
            shown.len(),
            same.len(),
            s.elapsed
        );
        for &i in &due {
            let r = &encounters[i];
            println!(
                "GTX {} vs {} samples={} cars={} old_hits={} max_raw_gap_m={:.6} max_centre_error_m={:.6} max_car_error_m={:.6}",
                b.run.number, opposing[i].number, r.samples, r.cars, r.old_hits, r.raw_gap, r.centre_error, r.car_error,
            );
            assert!(r.cars > r.samples, "{} must show neighbouring cars", opposing[i].number);
        }
        if dir > 0. {
            assert_eq!(b.run.number, "X31");
            let numbers: BTreeSet<_> = due.iter().map(|&i| opposing[i].number.as_str()).collect();
            assert_eq!(numbers, BTreeSet::from(["X32", "X34"]));
        }
        assert_eq!(s.phase, Phase::End);
        assert_eq!(due, seen);
        assert!((1..=4).contains(&seen.len()), "{}", seen.len());
        assert!(!fast.is_empty() && fast == shown);
        assert!(!same.is_empty());
    }
}

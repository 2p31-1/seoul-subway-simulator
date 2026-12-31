//! 배차 간격만 있는 노선의 맞은편 열차. 승차 때와 이후의 모든 프레임에서
//! 같은 행로를 출발 후 경과 초로 읽는다. 일시 정지와 배속은 운전 시계를 따른다.
use super::{Course, STAY, headways, service_clock};
use crate::course::STEP;
use crate::seoul::service::motion::{Limits, Plan};

const AHEAD: f64 = 4. * 3600.;
const ACCEL: f64 = 0.82;

struct Leg {
    depart: f64,
    arrive: f64,
    plan: Plan,
}

/// One trip in descending chainage, shared by all departures on this course.
struct Path(Vec<Leg>);

impl Path {
    fn on(c: &Course) -> &[Leg] {
        &c.memo.peek(|| {
            let mut depart = 0.;
            let legs = c.stations.windows(2).rev().map(|pair| {
                let (from, to) = (pair[1].meets, pair[0].meets);
                let mut limits = Limits { accel: ACCEL, brake: ACCEL, ..Limits::metro() };
                // Use the lowest advisory along the leg, except where even
                // full effort from rest cannot reach it (v² <= 2 a s).
                let mut at = to;
                while at < from {
                    let speed = c.suggested(at) / 3.6;
                    let reach = (at - to).min(from - at) + STEP;
                    if speed > 0. && speed * speed <= 2. * ACCEL * reach {
                        limits.vmax = limits.vmax.min(speed);
                    }
                    at += STEP;
                }
                let plan = Plan::new(from - to, 0., 0., 0., limits);
                let arrive = depart + plan.duration;
                let leg = Leg { depart, arrive, plan };
                depart = arrive + STAY;
                leg
            }).collect();
            Self(legs)
        }).0
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct PathRun {
    pub(super) at: f64,
    pub(super) v: f64,
    pub(super) target: Option<usize>,
    pub(super) dwell: f64,
    pub(super) id: usize,
    elapsed: f64,
}

impl PathRun {
    fn sample(c: &Course, id: usize, elapsed: f64) -> Self {
        let legs = Path::on(c);
        let i = legs.partition_point(|leg| leg.arrive <= elapsed);
        if let Some(leg) = legs.get(i) {
            let target = legs.len() - 1 - i;
            let t = elapsed - leg.depart;
            let (distance, v) = leg.plan.sample(t);
            let at = c.stations[target + 1].meets - distance;
            Self { at, v, target: Some(target), dwell: (-t).max(0.), id, elapsed }
        } else {
            let dwell = (legs.last().unwrap().arrive + STAY - elapsed).max(0.);
            Self { at: c.stations[0].meets, v: 0., target: None, dwell, id, elapsed }
        }
    }

    pub(super) fn step(&mut self, c: &Course, dt: f64) {
        if self.dwell > dt {
            self.elapsed += dt;
            self.dwell -= dt;
        } else {
            *self = Self::sample(c, self.id, self.elapsed + dt);
        }
    }
}

pub(super) fn set_out(c: &Course, start: f64, clock: f64) -> Vec<PathRun> {
    let Some(last) = Path::on(c).last() else { return vec![] };
    let day = service_clock(clock);
    let now = day.now + (clock - clock.floor());
    // 1970-01-01 was a Thursday. The service day begins at three.
    let monday = ((clock + 6. * 3600.) / 86400.).floor().rem_euclid(7.) == 4.;
    let times = headways::departures(&c.line.code, day.day, monday, now - last.arrive - STAY, now + AHEAD);
    let origin = c.stations.last().unwrap().meets;
    times.into_iter().enumerate()
        .map(|(id, time)| PathRun::sample(c, id, now - time))
        // Keep the original clearance at boarding, including trains waiting to leave.
        .filter(|t| (t.target.is_some() || t.dwell > 0.) && (t.at >= start + 775. || t.at == origin))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::traffic::Traffic;
    use crate::seoul::network::{Database, departure_course};

    #[test]
    fn gimpo_headway_keeps_one_path_at_boarding_fast_forward_and_the_last_stop() {
        const DT: f64 = 0.125;
        // 2026-12-28 월요일 김포공항의 첫 배차 05:07:30 직전.
        let clock = 1_798_383_600. + 18_450. - DT;
        let db = Database::read(include_bytes!("../../../../../assets/data/seoul.json")).unwrap();
        for dir in [1., -1.] {
            let origin = if dir > 0. { 0 } else { db.route("Km").stops.len() - 1 };
            let (_, c) = departure_course(&db, "Km", origin, dir, None, None);
            let first = set_out(&c, 0., clock)[0];
            assert_eq!((first.id, first.v, first.dwell), (0, 0., DT));
            let mut run = first;
            let mut stops = 0;
            let (mut accel, mut peak, mut jerk) = (0., 0_f64, 0_f64);
            let end = Path::on(&c).last().unwrap().arrive + DT;
            for tick in 1..=(end / DT).ceil() as i32 {
                let prev = run;
                run.step(&c, DT);
                assert_eq!(run.id, first.id);
                assert!(run.v >= 0. && run.v <= c.suggested(run.at) / 3.6 + 1e-6);
                let a = (run.v - prev.v) / DT;
                peak = peak.max(a.abs());
                jerk = jerk.max((a - accel).abs() / DT);
                accel = a;
                // 저크가 1 이하이면 양 끝 속도의 사다리꼴 적분 오차는 h³/12 이하다.
                let dx = prev.at - run.at;
                assert!(dx >= -1e-7 && (dx - 0.5 * DT * (prev.v + run.v)).abs() <= DT.powi(3) / 12. + 1e-7);
                if tick == 100 {
                    let resumed = set_out(&c, 0., clock + 100. * DT)[0];
                    assert_eq!((resumed.id, resumed.at, resumed.v), (run.id, run.at, run.v));
                }
                if run.target != prev.target {
                    let stop = prev.target.unwrap();
                    assert_eq!((run.at, run.v), (c.stations[stop].meets, 0.));
                    assert!((STAY - DT..=STAY).contains(&run.dwell));
                    let mut skipped = first;
                    skipped.step(&c, f64::from(tick) * DT);
                    assert_eq!((skipped.at, skipped.v, skipped.target), (run.at, run.v, run.target));
                    stops += 1;
                }
            }
            assert_eq!(stops, c.stations.len() - 1);
            assert!(peak > 0. && peak <= 0.820001 && jerk <= 1.000001, "{dir} {peak} {jerk}");
            let mut scene = Traffic::new(&c, 0., 0., None);
            scene.update(&c, None, 0., 0., Some(clock), None);
            for (time, present) in [(end + STAY - DT, true), (end + STAY + DT, false)] {
                scene.update(&c, None, 0., time, Some(clock + time), None);
                let held = scene.interval_runs().find(|(id, ..)| *id == first.id);
                assert_eq!(held, present.then_some((first.id, c.stations[0].meets, 0.)));
            }
            eprintln!("Km dir={dir} id={} stops={stops} accel={peak:.6} jerk={jerk:.6} end={end:.3}", first.id);
        }
    }
}

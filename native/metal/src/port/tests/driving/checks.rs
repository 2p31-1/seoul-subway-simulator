//! 신호 때문에 걸린 제동을 센다. docs/driving-signals.md
//!
//! 기관사는 노선의 제한과 정차 곡선을 따르고, 정지 신호 앞에 멈추며, 경보가
//! 울리면 제동한다. 신호를 내다보고 미리 줄이지는 않는다.
use crate::board;
use crate::signals::{lines, trip};
use seoul_port::drive::signals::Hold;
use seoul_port::simulation::{Mode, Phase, Simulation};
use std::collections::BTreeMap;

const STEP: f64 = 1. / 20.;

/// Where the driver has the train by the timetable.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Haste {
    /// Leaves in time.
    Timely,
    /// Leaves as soon as the doors have been open for 20 s.
    Early,
}
#[derive(Default, Debug)]
struct Tally {
    metres: f64,
    /// Brakes put on by the equipment: how many, seconds, metres.
    brakes: usize,
    seconds: f64,
    braked: f64,
    stops: u32,
    /// How often the limit of the signals falls below that of the line, and
    /// the seconds for which it stays there.
    drops: usize,
    low: f64,
    ran: f64,
    causes: BTreeMap<String, usize>,
}
fn drive(s: &mut Simulation, haste: Haste, seconds: f64, tell: bool) -> Tally {
    let mut out = Tally::default();
    let (mut held, mut under, mut told) = (false, false, 0);
    let from = s.position;
    while s.phase != Phase::End && s.elapsed < seconds {
        let free = s
            .signals
            .as_ref()
            .is_none_or(|x| x.cab.hold != Hold::Emergency);
        match s.phase {
            Phase::Open => {
                let time = s.service_time();
                let due = if haste == Haste::Early {
                    s.stage > 20.
                } else {
                    s.stage > 15. && s.departure_time().is_none_or(|t| time >= t - 6.)
                };
                if due {
                    s.use_door();
                }
            }
            Phase::Closed | Phase::Driving => {
                let v = s.speed;
                let go = s
                    .signals
                    .as_ref()
                    .is_none_or(|x| x.cab.free > 40. && x.cab.limit > 20.);
                let wanted = s.reference().min(s.line_speed() - 2.) / 3.6;
                let dist = s.target_platform().berth - s.position;
                let mut need = v * v / (2. * dist.max(0.05));
                let mut late = false;
                if let Some(x) = &s.signals {
                    let front = s.position + s.course.half_train;
                    let red = x
                        .heads()
                        .filter(|h| (0. ..900.).contains(&(h - front)))
                        .find(|h| x.shown_at(*h) == Some(0.));
                    need = red.map_or(need, |h| {
                        need.max(v * v / (2. * (h - front - 15.).max(0.05)))
                    });
                    late = x.cab.alarm.is_some();
                }
                let notch = if !free {
                    if v == 0. { -9 } else { 0 }
                } else if s.phase == Phase::Closed && !go {
                    0
                } else if dist < 0.4 {
                    -7
                } else if late {
                    -5
                } else if need > 0.55 {
                    -((need / 0.9 * 7.).round().clamp(2., 7.) as i32)
                } else if v > wanted + 0.5 {
                    -3
                } else if v < wanted - 0.7 {
                    4
                } else {
                    0
                };
                if s.notch != notch {
                    s.set_notch(notch);
                }
            }
            Phase::Stopped => s.use_door(),
            Phase::Missed | Phase::Derailed => {
                out.causes
                    .entry(format!("{:?}", s.phase))
                    .and_modify(|n| *n += 1)
                    .or_insert(1);
                let st = s.course.before(s.position);
                println!("    {:?} at {} {:+.0} m: {:.0} km/h, line {:.0}, {:?}", s.phase, st.stop.name, s.position - st.d, s.velocity(), s.line_speed(), s.derailment);
                break;
            }
            _ => {}
        }
        s.events.clear();
        s.step(STEP);
        let Some(x) = &s.signals else { continue };
        if s.phase != Phase::Driving {
            held = false;
            continue;
        }
        out.ran += STEP;
        let below = x.cab.limit < s.line_speed() - 1.;
        if below {
            out.low += STEP;
        }
        out.drops += usize::from(below && !under);
        under = below;
        let now = x.cab.hold != Hold::None && s.speed > 0.;
        if now {
            out.seconds += STEP;
            out.braked += s.speed * STEP;
        }
        if now && !held {
            out.brakes += 1;
            *out.causes.entry(format!("{:?}", x.cab.cause)).or_default() += 1;
            if tell && told < 40 {
                told += 1;
                let st = s.course.before(s.position);
                let late = s.arrival_time().map_or(f64::NAN, |t| {
                    s.service_time() + s.remaining() / s.speed.max(8.) - t
                });
                let ahead = x.leader().map(|(late, t)| {
                    format!(
                        "{:?} {:.0} m, {:.0} km/h, late {late:.0} s",
                        t.state,
                        t.at - s.position,
                        t.v * 3.6
                    )
                });
                println!(
                    "    {:.0} s {} {:+.0} m: {:.0} km/h, allowed {:.0}, line {:.0}, {:?} {:?}, free {:.0}, gap {:.0}, late {late:.0} s, ahead {ahead:?}",
                    s.service_time(),
                    st.stop.name,
                    s.position - st.d,
                    s.velocity(),
                    x.cab.limit,
                    s.line_speed(),
                    x.cab.control,
                    x.cab.cause,
                    x.cab.free,
                    x.cab.gap
                );
            }
        }
        held = now;
    }
    out.metres = s.position - from;
    out.stops = s.signals.as_ref().map_or(0, |x| x.cab.stops);
    out
}
fn row(name: &str, t: &Tally) {
    let km = (t.metres / 1e3).max(0.1);
    println!(
        "| {name} | {km:.0} km | {} | {:.1} | {:.0} s | {:.0} m | {} | {} | {:.0}% | {:?} |",
        t.brakes,
        t.brakes as f64 / km * 10.,
        t.seconds,
        t.braked,
        t.stops,
        t.drops,
        t.low / t.ran.max(1.) * 100.,
        t.causes
    );
}
const HEAD: &str = "| 운행 | 달린 거리 | 신호 제동 | 10 km마다 | 시간 | 길이 | 비상 | 제한이 낮아진 횟수 | 낮은 시간 | 까닭 |";

/// 경의중앙선 두 방향, 하루 여섯 때와 시각표 없는 운행.
#[test]
fn brakes_on_the_jungang_line() {
    println!("{HEAD}");
    for dir in [1., -1.] {
        for haste in [Haste::Timely, Haste::Early] {
            for hour in [6., 8., 11., 14., 18., 21.] {
                let Some(mut s) = trip("Kc", dir, hour, Mode::Drive) else {
                    continue;
                };
                s.driver_assist = false;
                let t = drive(&mut s, haste, 12000., true);
                row(&format!("Kc {dir} {hour}시 {haste:?}"), &t);
            }
        }
        let stops = crate::line("Kc").stops.len();
        let mut s = board(
            "Kc",
            if dir == 1. { 0 } else { stops - 1 },
            dir,
            None,
            Mode::Drive,
        );
        s.driver_assist = false;
        s.set_signals(true);
        let t = drive(&mut s, Haste::Timely, 9000., true);
        row(&format!("Kc {dir} 자유"), &t);
    }
}
fn table(part: usize) {
    println!("{HEAD}");
    for (n, key) in lines().into_iter().enumerate() {
        if n % 4 != part {
            continue;
        }
        for dir in [1., -1.] {
            for hour in [8., 14.] {
                let Some(mut s) = trip(key, dir, hour, Mode::Drive) else {
                    continue;
                };
                s.driver_assist = false;
                let t = drive(&mut s, Haste::Timely, 2400., false);
                row(&format!("{key} {dir} {hour}시"), &t);
            }
        }
    }
}
/// 모든 노선의 앞 40분.
#[test]
fn brakes_on_every_line_1() {
    table(0);
}
#[test]
fn brakes_on_every_line_2() {
    table(1);
}
#[test]
fn brakes_on_every_line_3() {
    table(2);
}
#[test]
fn brakes_on_every_line_4() {
    table(3);
}

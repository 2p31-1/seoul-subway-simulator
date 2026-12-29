//! Port of `src/scene/signal-traffic.ts`.
use std::cell::RefCell;

use super::wayside_plan::{Control, Signal, SignalRole, number};
use crate::course::Course;
use crate::drive::signals::Signals;
use crate::js;
use crate::seoul::service::{Service, SignalTrain, booked_counterpart};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Road {
    Local,
    Express,
}
pub fn gyeongin_road(c: &Course, d: f64, adjacent: bool) -> Option<Road> {
    if c.line.code != "K1" {
        return None;
    }
    // Guro (141) to Incheon (161). A Gyeongwon rapid has no bearing
    // on the road selected here. Check the actual local/express alignment.
    let before = number(&c.before(d).stop.code);
    if !(before >= 141. && before <= 161.) || before == 141. && c.dir < 0. {
        return None;
    }
    if before == if c.dir > 0. { 160. } else { 161. } {
        return (!adjacent).then_some(Road::Local); // Dongincheon–Incheon
    }
    let express = c.track.han.as_ref().is_some_and(|h| h.road == "express");
    Some(if express == adjacent { Road::Local } else { Road::Express })
}

#[derive(Clone, Copy, Debug)]
struct Traffic {
    at: f64,
    reverse: bool,
    express: Option<bool>,
}
/// Positions sampled for the last quarter-second, kept beside a simulation.
#[derive(Default)]
pub struct Estimates(RefCell<Option<(f64, Vec<Traffic>)>>);

/// The part of `Simulation` the signals read.
#[derive(Clone, Copy)]
pub struct SignalState<'a> {
    pub course: &'a Course,
    pub service: Option<&'a Service>,
    pub service_time: f64,
    pub position: f64,
    /// Index of `sim.final`.
    pub last: usize,
    pub estimates: &'a Estimates,
    /// Trains that drive by themselves in place of the timetable's points.
    pub signals: Option<&'a Signals>,
}

/// 이보다 오래 서야 대피선에서 다른 열차를 먼저 보내는 것으로 본다. `drive/signals.rs`의 앞지르기와 같은 값이다.
const WAITS: f64 = 120.;
/// 시각표에서 그 열차가 `at`에 닿거나 지나는 때와 떠나는 때. 적히지 않은 역은 앞뒤에서 고르게 나눈다.
fn passes(t: &SignalTrain, at: f64) -> Option<[f64; 2]> {
    if let Some(c) = t.calls.iter().find(|c| js::abs(c.station - at) < 1.) {
        return Some([js::or(c.arr, c.dep), js::or(c.dep, c.arr)]);
    }
    let pair = t.calls.windows(2).find(|w| (w[0].station - at) * (w[1].station - at) < 0.)?;
    let from = js::or(pair[0].dep, pair[0].arr);
    let time = from + (js::or(pair[1].arr, pair[1].dep) - from) * (at - pair[0].station) / (pair[1].station - pair[0].station);
    Some([time; 2])
}
/// 지금 대피선에 서서 뒤의 열차를 먼저 보내는 열차이면 그 자리. 본선의 신호는 이 열차를 세지 않는다.
fn gives_way(list: &[SignalTrain], t: &SignalTrain, now: f64) -> Option<f64> {
    let stand = t.calls.iter().find(|c| c.arr > 0. && now >= c.arr && now <= c.dep && c.dep - c.arr > WAITS)?;
    let first = |o: &SignalTrain| passes(o, stand.station).is_some_and(|[arr, dep]| arr > stand.arr && dep < stand.dep);
    list.iter().any(|o| o.reverse == t.reverse && !o.limited && first(o)).then_some(stand.station)
}
/// Sample once per simulated quarter-second across all visible heads.
/// A booking carries directional chainages, independently of the cab display.
fn traffic<R>(sim: &SignalState, read: impl FnOnce(&[Traffic]) -> R) -> R {
    let Some(service) = sim.service else { return read(&[]) };
    let tick = (sim.service_time * 4.).floor();
    let mut slot = sim.estimates.0.borrow_mut();
    if slot.as_ref().is_none_or(|prev| prev.0 != tick) {
        let mut trains = vec![];
        if let Some(list) = &service.signal_trains {
            if let Some(signals) = sim.signals {
                trains.extend(signals.trains(sim.service_time).chain(signals.guests(sim.service_time)).filter(|t| !t.aside).map(|t| Traffic {
                    at: t.at,
                    reverse: false,
                    express: Some(t.express),
                }));
            }
            for t in list.iter().filter(|t| t.reverse || sim.signals.is_none()) {
                // 경인선에서는 앞지르는 급행이 옆의 제 선로를 달리고, 완행은 본선에 그대로 선다.
                if gives_way(list, t, sim.service_time).is_some_and(|at| gyeongin_road(sim.course, at, false).is_none()) {
                    continue;
                }
                if let Some(train) = booked_counterpart(&sim.course.line.code, &t.calls, sim.service_time, t.reverse) {
                    trains.push(Traffic {
                        at: sim.course.on_the_way(train.at, t.reverse),
                        reverse: t.reverse,
                        express: Some(t.express),
                    });
                }
            }
        } else {
            for calls in &service.opposing {
                if let Some(train) = booked_counterpart(&sim.course.line.code, calls, sim.service_time, true) {
                    trains.push(Traffic {
                        at: sim.course.on_the_way(train.at, true),
                        reverse: true,
                        express: None,
                    });
                }
            }
        }
        *slot = Some((tick, trains));
    }
    read(&slot.as_ref().unwrap().1)
}

/// Signals are visual indications. A scheduled stop by itself does not
/// restrict the aspect, nor do the doors or the time to leave. SR 도시철도 시스템 일반, pp. 6-17 and 6-36.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aspect {
    R,
    YY,
    Y,
    YG,
    G,
}
pub fn aspect_for(h: &Signal, sim: &SignalState, adjacent: bool) -> Aspect {
    aspect_on(h, sim, adjacent, gyeongin_road(sim.course, h.d, adjacent))
}
/// `aspect_for` with the road beside the signal, which never changes.
pub fn aspect_on(h: &Signal, sim: &SignalState, adjacent: bool, road: Option<Road>) -> Aspect {
    let c = sim.course;
    let half = c.half_train;
    let (front, rear) = (sim.position + half, sim.position - half);
    let (mut near, mut second) = (false, false);
    // Two empty blocks behind a train the national railway has yellow and green.
    let four = sim.signals.is_some() && matches!(h.control, Control::Ats | Control::Atp);
    // The lamps ahead are what the equipment in the cab goes by.
    let speed = if adjacent || h.reverse { None } else { sim.signals.and_then(|s| s.shown_at(h.d)) };
    if !adjacent && !h.reverse {
        if speed.is_none() && front >= h.d && rear < h.end {
            return Aspect::R;
        }
        if h.role == SignalRole::Departure {
            if h.station == sim.last {
                return Aspect::R;
            }
        }
        near = front >= h.end && rear < h.following;
        second = four && front >= h.following && rear < h.beyond;
    } else if h.reverse {
        if h.role == SignalRole::Departure && h.station == 0 {
            return Aspect::R;
        }
        if let Some([a, b]) = h.single
            && front > a
            && rear < b
        {
            return Aspect::R;
        }
    }
    let express = road == Some(Road::Express);
    match speed {
        Some(0.) => return Aspect::R,
        Some(v) if v < 30. => return Aspect::YY,
        Some(v) if v < 50. => return Aspect::Y,
        Some(v) if v < 70. => return Aspect::YG,
        _ => {}
    }
    let occupied = speed.is_none()
        && traffic(sim, |trains| {
        for train in trains {
            let d = train.at;
            if let Some([a, b]) = h.single
                && train.reverse != h.reverse
                && d + half > a
                && d - half < b
            {
                return true;
            }
            if train.reverse != h.reverse || road.is_some() && train.express.is_some_and(|e| e != express) {
                continue;
            }
            if h.reverse {
                if d - half <= h.d && d + half > h.end {
                    return true;
                }
                near |= d - half <= h.end && d + half > h.following;
                second |= four && d - half <= h.following && d + half > h.beyond;
            } else {
                if d + half >= h.d && d - half < h.end {
                    return true;
                }
                near |= d + half >= h.end && d - half < h.following;
                second |= four && d + half >= h.following && d - half < h.beyond;
            }
        }
        false
    });
    if occupied {
        return Aspect::R;
    }
    let urban = matches!(h.control, Control::Mixed | Control::MetroAts);
    if !adjacent && !h.reverse && h.role == SignalRole::Home && h.station == sim.last {
        return if road.is_some() || urban && !c.tunnel(h.d) || sim.signals.is_some() && h.control == Control::Atp {
            Aspect::Y
        } else {
            Aspect::YY
        };
    }
    if near {
        return Aspect::Y;
    }
    if second {
        return Aspect::YG;
    }
    Aspect::G
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::service::Call;

    fn train(number: &str, limited: bool, calls: &[[f64; 3]]) -> SignalTrain {
        let calls = calls.iter().map(|&[at, arr, dep]| Call::new(at, arr, dep)).collect();
        SignalTrain { number: number.into(), calls, reverse: true, express: false, limited, onward: false }
    }
    /// 맞은편 대피선에 선 완행은 급행을 보내는 동안만 본선의 신호에서 빠진다.
    #[test]
    fn a_train_that_lets_another_pass_leaves_the_main_line_clear() {
        let local = train("완행", false, &[[9000., 900., 930.], [5000., 1100., 1500.], [1000., 1700., 1730.]]);
        // 5000에 서지 않아 적히지 않은 급행. 거기는 1250초에 지난다.
        let rapid = train("급행", false, &[[9000., 1120., 1150.], [1000., 1350., 1380.]]);
        let held = [local.clone(), rapid.clone()];
        for (now, want) in [(1000., None), (1101., Some(5000.)), (1300., Some(5000.)), (1499., Some(5000.)), (1501., None)] {
            assert_eq!(gives_way(&held, &held[0], now), want, "{now}");
        }
        assert_eq!(gives_way(&held, &held[1], 1250.), None);
        // 앞지르는 열차가 없거나, 뒤에 떠나거나, 제 선로를 달리면 본선에 서 있다.
        let late = train("뒤차", false, &[[9000., 1120., 1150.], [5000., 1300., 1600.], [1000., 1800., 1830.]]);
        let aside = SignalTrain { limited: true, ..rapid };
        for other in [late, aside] {
            let list = [local.clone(), other];
            assert_eq!(gives_way(&list, &list[0], 1300.), None, "{}", list[1].number);
        }
    }
}

//! Port of `src/scene/signal-traffic.ts`.
use std::cell::RefCell;

use super::wayside_plan::{Control, Signal, SignalRole, number};
use crate::course::Course;
use crate::drive::signals::Signals;
use crate::seoul::service::{Service, counterpart};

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
                if let Some(train) = counterpart(&t.calls, sim.service_time, t.reverse) {
                    trains.push(Traffic {
                        at: train.at,
                        reverse: t.reverse,
                        express: Some(t.express),
                    });
                }
            }
        } else {
            for calls in &service.opposing {
                if let Some(train) = counterpart(calls, sim.service_time, true) {
                    trains.push(Traffic {
                        at: train.at,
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
    // A curve has boards of its own. A lamp that slowed the train for it would
    // say what the equipment does not.
    if sim.signals.is_none() && !h.reverse && c.limit(h.end) < c.limit(h.d) - 8. {
        return if urban && c.tunnel(h.d) { Aspect::Y } else { Aspect::YG };
    }
    Aspect::G
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check, course};
    use crate::scene::wayside_plan::{WaysidePlan, WaysideSite};
    use crate::seoul::service::{Call, SignalTrain};

    fn calls(v: &Value) -> Vec<Call> {
        v.list().iter().map(|c| Call::new(c[0].num(), c[1].num(), c[2].num())).collect()
    }
    #[test]
    fn aspects_equal_the_web() {
        check("scene/signal_traffic", |_, input| {
            let c = course(input);
            let plan = WaysidePlan::new(&c);
            let heads: Vec<&Signal> = plan
                .sites
                .iter()
                .filter_map(|s| if let WaysideSite::Signal(h) = s { Some(h) } else { None })
                .collect();
            let road = |h: &Signal, adjacent| {
                let name = |r| if r == Road::Local { "local" } else { "express" };
                Value::from(gyeongin_road(&c, h.d, adjacent).map(name))
            };
            let mut out = vec![Value::List(
                heads.iter().map(|h| Value::List(vec![road(h, false), road(h, true)])).collect(),
            )];
            for s in input["states"].list() {
                let (up, down) = (calls(&s["up"]), calls(&s["down"]));
                let signal_trains = s["signal"].some().map(|express| {
                    vec![
                        SignalTrain {
                            number: String::new(),
                            calls: up.clone(),
                            reverse: true,
                            express: express[0].bool(),
                            limited: false,
                        },
                        SignalTrain {
                            number: String::new(),
                            calls: down,
                            reverse: false,
                            express: express[1].bool(),
                            limited: false,
                        },
                    ]
                });
                let service = Service {
                    opposing: vec![up],
                    signal_trains,
                    ..Service::default()
                };
                let sim = SignalState {
                    course: &c,
                    service: Some(&service),
                    service_time: s["time"].num(),
                    position: s["position"].num(),
                    last: s["last"].num() as usize,
                    estimates: &Estimates::default(),
                    signals: None,
                };
                // The recorded lamps wait for the doors and the time to leave.
                let waits = s["stopped"].bool() && (!s["closed"].bool() || sim.service_time < s["departure"].some().map_or(0., Value::num));
                let held = |h: &Signal| waits && !h.reverse && h.role == SignalRole::Departure && h.station == s["current"].num() as usize;
                let own = |h: &Signal| if held(h) { Aspect::R } else { aspect_for(h, &sim, false) };
                let both = |h: &&Signal| format!("{:?} {:?}", own(h), aspect_for(h, &sim, true)).into();
                out.push(Value::List(heads.iter().map(both).collect()));
            }
            Value::List(out)
        });
    }
}

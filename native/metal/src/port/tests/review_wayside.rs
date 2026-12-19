//! 검수 시험. 실행 방법은 `review/mod.rs`에 있다.
#[allow(dead_code)]
mod review;
use review::*;
use seoul_port::scene::wayside_plan::{BeaconKind, MarkerKind, SignalRole, WaysidePlan, WaysideSite};

#[test]
#[ignore = "needs PORT_REVIEW_DIR"]
fn wayside_sites() {
    compare("wayside", |c, _| {
        let mut out: Vec<Cell> = vec![];
        for site in &WaysidePlan::new(c).sites {
            match site {
                WaysideSite::Signal(h) => {
                    let role = match h.role {
                        SignalRole::Departure => "departure",
                        SignalRole::Home => "home",
                        SignalRole::Block => "block",
                        SignalRole::Circuit => "circuit",
                        SignalRole::Route => "route",
                    };
                    out.extend(["signal".into(), h.d.into(), role.into(), h.control.name().into(), (h.station as f64).into(), h.reverse.into()]);
                    out.extend(cells([h.id, h.end, h.following]));
                    out.extend(h.single.into_iter().flatten().map(Cell::N));
                }
                WaysideSite::Beacon(b) => {
                    let kind = match b.kind {
                        BeaconKind::Ats => "ats",
                        BeaconKind::Balise => "balise",
                        BeaconKind::Stop => "stop",
                        BeaconKind::Tag => "tag",
                    };
                    out.extend([kind.into(), b.d.into(), b.reverse.into()]);
                }
                WaysideSite::Marker(m) => {
                    let (kind, tail): (&str, Vec<Cell>) = match m.kind {
                        MarkerKind::Grade { gradient, length } => ("grade", vec![gradient.into(), length.into()]),
                        MarkerKind::Curve { radius, left, cant, exit } => {
                            ("curve", vec![radius.into(), left.into(), cant.map_or("none".into(), Cell::N), exit.into()])
                        }
                        MarkerKind::Metres { hundreds } => ("metres", vec![hundreds.into()]),
                        MarkerKind::Speed { limit } => ("speed", vec![limit.into()]),
                        MarkerKind::Power { action, to } => ("power", vec![action.name().into(), to.name().into()]),
                        MarkerKind::Transition { to } => ("transition", vec![to.name().into()]),
                    };
                    out.extend([kind.into(), m.d.into(), m.post.map_or(Cell::N(f64::NAN), Cell::N)]);
                    out.extend(tail);
                }
            }
        }
        out
    });
}

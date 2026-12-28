//! What the instruments show, taken from the simulation.
use seoul_port::{
    drive::{radio::From, signals::Hold},
    lines::Line,
    scene::derailment::Cause as Fall,
    seoul::{
        drive_guide::{ChangeKind, DriveGuide},
        stock::seoul_label,
    },
    simulation::{Mode, Phase, Simulation},
    train::handle_layout::{HandleLayout, handle_layout},
};
use seoul_ui::touch::trip;

fn series(line: &Line) -> String {
    line.model.clone()
}
/// Fixed for the length of a trip.
pub fn journey(sim: &Simulation) -> trip::Journey {
    let course = &sim.course;
    let line = &course.line;
    let label = seoul_label(&line.code);
    let stations = course.stations.iter().map(|p| trip::Station {
        i: p.i as i32,
        name: p.stop.name.clone(),
        d: p.berth,
        door_side: if course.door_side(&p.track) > 0. { 1 } else { -1 },
        code: p.stop.code.clone(),
        depth: p.platform_depth.map(|depth| {
            // 역의 자료는 기준 선로의 것이다. 구일처럼 두 선로의 높이가 다른 역에서는 이 열차가 서는 선로로 잰다.
            let own = p.ground.map_or(depth, |ground| ground - course.frame(p.d).y);
            if (own - depth).abs() > 0.5 { own } else { depth }
        }),
        level: course.frame(p.d).y,
    });
    let service = sim.plan.service.as_ref().map(|s| trip::Service {
        times: s.times.iter().map(|(&i, c)| (i as i32, trip::Call { arrive: c.arr, depart: c.dep, other: c.other.clone() })).collect(),
        passes: s.pass_times.iter().flatten().map(|(&i, &t)| (i as i32, t)).collect(),
    });
    let changes = DriveGuide::new(&sim.state());
    let changes = changes.changes().iter().map(|c| trip::Change {
        at: c.at,
        limit: c.limit,
        kind: match c.kind {
            ChangeKind::Line => trip::LimitKind::Line,
            ChangeKind::Curve => trip::LimitKind::Curve,
            ChangeKind::Stop => trip::LimitKind::Stop,
        },
    });
    let from = course.stations[sim.calls[0]].berth;
    let total = (course.stations[sim.last].berth - from).max(0.01);
    trip::Journey {
        line: trip::Line {
            name: label.name.into(),
            short: label.short.into(),
            color: line.color.clone(),
            cars: line.train.count as u32,
            twin: handle_layout(&line.code, Some(&line.train.number)) == HandleLayout::Twin,
            code: line.code.clone(),
            operator: label.operator.into(),
            model: series(line),
        },
        stations: stations.collect(),
        calls: sim.calls.clone(),
        changeover: sim.changeover.is_some(),
        changes: changes.collect(),
        levels: (0..=180).map(|i| course.frame(from + total * f64::from(i) / 180.).y).collect(),
        origin: sim.plan.line.stops[sim.plan.start].name.clone(),
        train: sim.plan.train.as_ref().filter(|_| service.is_some()).map(|t| format!("{} · {}", t.number, t.type_)),
        round: sim.circuit().map(Into::into),
        service,
    }
}

fn phase(p: Phase) -> trip::Phase {
    match p {
        Phase::Open => trip::Phase::Open,
        Phase::Closing => trip::Phase::Closing,
        Phase::Closed => trip::Phase::Closed,
        Phase::Driving => trip::Phase::Driving,
        Phase::Stopped => trip::Phase::Stopped,
        Phase::Opening => trip::Phase::Opening,
        Phase::Missed => trip::Phase::Missed,
        Phase::Derailed => trip::Phase::Derailed,
        Phase::End => trip::Phase::End,
    }
}
/// The state of the moment. `clock` is the time of the timetable at the
/// start, in milliseconds since 1970.
pub fn trip(sim: &Simulation, clock: f64) -> trip::Trip {
    let course = &sim.course;
    let (regen, air, cut_out) = sim.brakes.as_ref().map_or((0., 0., false), |b| (b.regen, b.air.min(1.), b.cut_out));
    trip::Trip {
        mode: if sim.mode == Mode::Ride { trip::Mode::Ride } else { trip::Mode::Drive },
        phase: phase(sim.phase),
        position: sim.position,
        speed: sim.speed,
        signal: sim.signals.as_ref().map(|s| trip::Signal {
            limit: s.cab.limit.is_finite().then_some(s.cab.limit),
            alarm: s.cab.alarm.is_some(),
            braking: s.cab.hold != Hold::None,
            emergency: s.cab.hold == Hold::Emergency,
            special: s.cab.special,
            lamps: s.lamps(),
            ahead: s.cab.gap.is_finite().then_some(s.cab.gap),
        }),
        radio: sim.radio.as_ref().and_then(|r| {
            let last = r.log.last()?;
            Some(trip::Radio {
                text: last.text.clone(),
                driver: last.from == From::Driver,
                since: sim.elapsed - last.at,
                open: r.open().is_some(),
                count: r.log.len(),
                score: r.marks.score(),
            })
        }),
        creep: sim.rim_speed() - sim.speed,
        slipping: sim.adhesion.as_ref().map_or([0.; 2], |r| r.slipping()),
        notch: sim.notch,
        reverser: sim.reverser as i32,
        reverser_free: sim.reverser_free(),
        timing: sim.timing().map(|t| trip::Timing {
            station: t.station,
            stops: t.stops,
            arrive: t.arrive,
            dwell: t.dwell,
            close: t.close,
            depart: t.depart,
            late: t.late,
            estimated: t.estimated,
        }),
        // Passengers do not call the control room.
        talk: (sim.radio.is_some() && sim.mode == Mode::Drive).then(|| {
            let topics = sim.asks().into_iter().map(|a| trip::Topic { id: a as u8, label: a.label().into(), report: a.report() });
            trip::Talk { busy: sim.asking().is_some(), topics: topics.collect() }
        }).filter(|t| !t.topics.is_empty()),
        auto_doors: sim.auto_doors,
        buzzer: sim.buzzer,
        dwell: sim.dwell,
        headlight: sim.headlight,
        foglight: sim.foglight,
        cab_lamp: sim.cab_lamp(),
        ato: sim.ato,
        ato_available: sim.ato_available(),
        can_dispatch: sim.can_dispatch(),
        traction_ready: sim.traction_ready(),
        auto_braking: sim.auto_braking,
        driver_assist: sim.driver_assist,
        over_limit: sim.over_limit,
        at_reverse_boundary: sim.at_reverse_boundary(),
        line_speed: sim.line_speed(),
        reference: sim.reference(),
        suggested: course.suggested(sim.position),
        derail_limit: sim.derail_limit(),
        derail_risk: sim.derail_risk,
        braking_distance: sim.braking_distance(),
        terminal: sim.terminal_signal().map(|t| trip::Terminal { system: t.system.name().into(), limit: t.limit, braking: t.braking }),
        current: sim.current,
        target: sim.target,
        elapsed: sim.elapsed,
        environment_start: sim.environment_start,
        clock,
        service_time: sim.service_time(),
        changeover: sim.changeover.as_ref().map(|c| trip::Changeover {
            power: c.power.name().into(),
            signal: c.signal.name().into(),
            neutral: c.neutral,
            traction_blocked: c.traction_blocked,
            distance: c.distance.is_finite().then_some(c.distance),
            notice: c.notice.to_string(),
            location: c.location.into(),
            can_switch_power: c.can_switch_power(),
            can_switch_signal: c.can_switch_signal(),
        }),
        brakes: trip::Brakes { regen, air, cut_out },
        results: sim
            .results
            .iter()
            .map(|r| trip::Score { name: r.name.clone(), error: r.error, score: r.score, automatic: r.automatic })
            .collect(),
        distance: sim.distance_travelled,
        grade: course.grade(sim.position),
        level: course.frame(sim.position).y,
        fault: sim.derailment.as_ref().map(|d| trip::Fault {
            cause: match d.cause {
                Fall::Overspeed => trip::Cause::Overspeed,
                Fall::Buffer => trip::Cause::Buffer,
                Fall::Collision => trip::Cause::Collision,
            },
            position: d.position,
            speed: d.speed,
            limit: d.limit,
        }),
    }
}

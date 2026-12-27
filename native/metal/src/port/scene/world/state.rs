//! What each part of the scene reads of the simulation.
use super::view::Motion;
use crate::scene::board::{BoardInput, BoardPhase};
use crate::scene::boarding::{self, Doorway};
use crate::scene::signal_traffic::{Estimates, SignalState};
use crate::simulation::{Phase, Simulation};

/// Seconds of the day: of the service, else of the surroundings.
pub fn clock(sim: &Simulation) -> f64 {
    if sim.plan.service.is_some() { sim.service_time() } else { sim.environment_start / 1000. + 9. * 3600. + sim.elapsed }
}
pub fn motion(sim: &Simulation) -> Motion {
    Motion {
        position: sim.position,
        speed: sim.speed,
        accel: sim.accel,
        elapsed: sim.elapsed,
        stopped: sim.stopped(),
        progress: sim.progress(),
        current: sim.current,
        target: sim.target,
        incident: sim.derailment.as_ref().map(|d| d.elapsed),
    }
}
/// The station where the trip ends; none on the circle, for a train that goes
/// round again.
fn last(sim: &Simulation) -> usize {
    if sim.goes_round() { usize::MAX } else { sim.last }
}
pub fn signals<'a>(sim: &'a Simulation, estimates: &'a Estimates) -> SignalState<'a> {
    SignalState {
        course: &sim.course,
        service: sim.plan.service.as_deref(),
        service_time: sim.service_time(),
        position: sim.position,
        last: last(sim),
        estimates,
        signals: sim.signals.as_ref(),
    }
}
pub fn board(sim: &Simulation) -> BoardInput<'_> {
    BoardInput {
        elapsed: sim.elapsed,
        position: sim.position,
        stopped: sim.stopped(),
        phase: match sim.phase {
            Phase::Open => BoardPhase::Open,
            Phase::Closing => BoardPhase::Closing,
            Phase::Closed => BoardPhase::Closed,
            Phase::Stopped => BoardPhase::Stopped,
            Phase::Opening => BoardPhase::Opening,
            _ => BoardPhase::Other,
        },
        current: sim.current,
        target: sim.target,
        last: sim.last,
        round: sim.goes_round(),
        eungam: sim.circuit() == Some("응암순환"),
        calls: &sim.calls,
        service: sim.plan.service.as_deref(),
        service_time: sim.service_time(),
        environment_start: sim.environment_start,
        train: sim.plan.train.as_ref().map(|t| (&*t.number, &*t.type_)),
    }
}
pub fn boarding(sim: &Simulation) -> boarding::Motion<'_> {
    boarding::Motion {
        doorway: Doorway {
            elapsed: sim.elapsed,
            stage: sim.stage,
            phase: match sim.phase {
                Phase::Open => boarding::Phase::Open,
                Phase::Closing => boarding::Phase::Closing,
                Phase::Closed => boarding::Phase::Closed,
                Phase::Driving => boarding::Phase::Driving,
                Phase::End => boarding::Phase::End,
                _ => boarding::Phase::Stopped,
            },
            doors: sim.doors,
            speed: sim.speed,
            position: sim.position,
            current: sim.current,
            last: last(sim),
        },
        target: sim.target,
        course: &sim.course,
        clock: clock(sim),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Course;
    use crate::seoul::network::{Database, departure};
    use crate::simulation::Mode;
    use std::sync::Arc;

    /// The clocks in the train without a timetable: seconds of the day in
    /// Seoul, nine hours ahead of the surroundings.
    #[test]
    fn the_clock_runs_in_seoul_without_a_timetable() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "K3", 0, 1., None, None);
        let course = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
        let mut sim = Simulation::new(course, Arc::new(plan), Mode::Ride).unwrap_or_else(|_| panic!("terminal"));
        // 2026-03-20 07:45 in Seoul.
        sim.environment_start = 1773960300000.;
        sim.elapsed = 90.5;
        assert_eq!(clock(&sim) % 86400., (7. * 60. + 45.) * 60. + 90.5);
    }
}

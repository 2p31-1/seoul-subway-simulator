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
        incident: sim.derailment.as_ref().map(|d| (d.pose(), d.position)),
    }
}
pub fn signals<'a>(sim: &'a Simulation, estimates: &'a Estimates) -> SignalState<'a> {
    SignalState {
        course: &sim.course,
        service: sim.plan.service.as_deref(),
        service_time: sim.service_time(),
        position: sim.position,
        last: sim.last,
        current: sim.current,
        stopped: sim.stopped(),
        closed: sim.phase == Phase::Closed,
        departure_time: sim.departure_time(),
        estimates,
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
            last: sim.last,
        },
        target: sim.target,
        course: &sim.course,
        clock: clock(sim),
    }
}

//! The state of the simulation that the cab displays and the surrounding
//! traffic read. Borrowed, so it costs nothing to make every frame.
use super::changeover::Signal;
use super::service::{Call, Service};
use crate::course::{Course, Platform};
use crate::lines::Journey;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerminalSignal {
    pub system: Signal,
    /// km/h
    pub limit: f64,
    pub braking: bool,
}
#[derive(Clone, Copy)]
pub struct DriveState<'a> {
    pub course: &'a Course,
    pub plan: &'a Journey,
    /// Platforms served, as positions in `course.stations`.
    pub calls: &'a [usize],
    /// The station left last, the next stop and the terminus, likewise.
    pub current: usize,
    pub target: usize,
    pub last: usize,
    pub position: f64,
    pub speed: f64,
    /// Seconds since the start, and the wall clock at the start in ms.
    pub elapsed: f64,
    pub environment_start: f64,
    /// Not between departure and arrival.
    pub stopped: bool,
    /// In the phase 'driving'.
    pub driving: bool,
    pub ato: bool,
    pub derail_risk: f64,
    pub terminal_signal: Option<TerminalSignal>,
}
impl<'a> DriveState<'a> {
    pub fn service(&self) -> Option<&'a Service> {
        self.plan.service.as_deref()
    }
    /// The timetable row of a platform.
    fn call(&self, at: usize) -> Option<&'a Call> {
        self.service()?.times.get(&self.course.stations[at].i)
    }
    pub fn platform(&self, at: usize) -> &'a Platform {
        &self.course.stations[at]
    }
    pub fn service_time(&self) -> f64 {
        self.service().map_or(0., |s| s.start) + self.elapsed
    }
    pub fn departure_time(&self) -> Option<f64> {
        self.call(self.current).map(|c| c.dep)
    }
    pub fn arrival_time(&self) -> Option<f64> {
        self.call(self.target).map(|c| c.arr)
    }
    /// km/h
    pub fn velocity(&self) -> f64 {
        self.speed * 3.6
    }
}

/// `Simulation.derailLimitAt`, in km/h.
pub fn derail_limit_at(course: &Course, position: f64) -> f64 {
    // Match Course's local curve advisory, rounded up to the next 5 km/h.
    // Do not use the approach guide, which falls to zero before a stop.
    let curve = course.curvature(position).abs();
    let advisory = ((1.02 / curve.max(0.0001)).sqrt() * 3.6).max(28.);
    course.limit(position).min((advisory / 5.).ceil() * 5.)
}

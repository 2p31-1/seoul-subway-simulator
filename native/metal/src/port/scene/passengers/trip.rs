//! Ways through the doors and over the platform, walked without a stop.
use super::gait::{Marks, Route, Spot, Walk, walk};
use super::rig::Build;
use crate::scene::boarding::{Pose, exit_marks, exit_walk};
use crate::scene::platform_access::PlatformExit;

/// Seconds to come up to speed.
const START: f64 = 0.6;
/// How far somebody has come after setting out.
pub fn along(pace: f64, seconds: f64) -> f64 {
    let t = seconds.max(0.);
    if t < START { pace * t * t / (2. * START) } else { pace * (t - START / 2.) }
}

/// Where the way over the platform begins: chainage, offset and `Rider::id`.
#[derive(Clone, Copy, Debug)]
pub struct Outside {
    pub d: f64,
    pub x: f64,
    pub id: usize,
}
pub struct Trip {
    /// From the seat or the door to the platform.
    way: Route,
    marks: Vec<f64>,
    /// On the platform, in metres per second.
    pub pace: f64,
    /// How far it has gone when the platform takes over.
    pub handed: f64,
    outside: Option<Outside>,
}
impl Trip {
    /// Along `way` to its end.
    pub fn new(way: Route, step: f64) -> Self {
        let n = (way.length() / step).round().max(1.);
        let marks = (0..=n as usize).map(|k| way.length() * k as f64 / n).collect();
        Self { way, marks, pace: 1.2, handed: 0., outside: None }
    }
    /// And on to the nearest exit, if there is one.
    pub fn outside(way: Route, step: f64, exits: &[PlatformExit], from: Outside) -> Self {
        let mut out = Self::new(way, step);
        if let Some((marks, pace)) = exit_marks(exits, from.d, from.x, from.id, step) {
            let lead = out.way.length();
            out.marks.extend(marks[1..].iter().map(|m| lead + m));
            out.pace = pace;
            out.outside = Some(from);
        }
        out
    }
    pub fn lead(&self) -> f64 {
        self.way.length()
    }
    /// Whether somebody who has come so far is out of sight.
    pub fn gone(&self, way: f64) -> bool {
        self.outside.is_some() && way >= self.marks[self.marks.len() - 1]
    }
    pub fn beats(&self) -> f64 {
        Marks::List(&self.marks).beats()
    }
    /// Steps taken after a way.
    pub fn after(&self, way: f64) -> f64 {
        let marks = Marks::List(&self.marks);
        let (mut a, mut b) = (0., marks.beats());
        for _ in 0..40 {
            let m = (a + b) / 2.;
            if marks.body(m) < way { a = m } else { b = m }
        }
        b
    }
    /// `ground` places a pose on the platform in the world.
    pub fn walk(&self, build: &Build, beats: f64, exits: &[PlatformExit], ground: &dyn Fn(&Pose) -> Spot) -> Walk {
        let lead = self.lead();
        let rest = self.marks[self.marks.len() - 1] - lead;
        walk(build, beats, &Marks::List(&self.marks), &|d| {
            self.outside
                .filter(|_| d > lead)
                .and_then(|o| exit_walk(exits, o.d, o.x, o.id, (d - lead).min(rest - 1e-6) / self.pace))
                .map_or_else(|| self.way.at(d), |p| ground(&p))
        })
    }
}

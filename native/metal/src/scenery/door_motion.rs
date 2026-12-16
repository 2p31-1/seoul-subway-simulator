use crate::{Drive, Route};

/// Shared by the coach and its boarding face. Use simulation time so manual
/// operation, ATO, paused frames and offline captures follow the same motion.
#[derive(Default)]
pub(crate) struct DoorMotion {
    clock: Option<f64>,
    stop: Option<f32>,
    requested: bool,
    opening: f32,
}

impl DoorMotion {
    pub(crate) fn opening(&self) -> f32 {
        self.opening
    }

    pub(crate) fn update(&mut self, drive: &Drive, route: &Route) {
        let stop = drive
            .nearby(route)
            .filter(|_| drive.speed == 0.)
            .map(|s| s.d);
        let previous = self.clock.replace(drive.clock);
        let target = if drive.doors && stop.is_some() {
            1.
        } else {
            0.
        };
        match previous {
            Some(clock) if stop.is_some() => {
                if self.stop != stop {
                    self.opening = 0.;
                }
                if !drive.paused && !drive.help && !drive.menu {
                    // Midnight and lighting toggles (+12 h) must not jump a leaf.
                    let mut elapsed = (drive.clock - clock).rem_euclid(43200.);
                    if self.requested != drive.doors {
                        // The event loop may have slept for the entire manual dwell.
                        elapsed = elapsed.min(0.1);
                    }
                    let step = (elapsed / 0.8) as f32;
                    self.opening += (target - self.opening).clamp(-step, step);
                }
            }
            // A one-shot capture has no prior frame. Away from the stop
            // or with a moving train, both sides are always closed.
            _ => self.opening = target,
        }
        self.requested = drive.doors;
        self.stop = stop;
    }

    pub(crate) fn moving(&self, drive: &Drive) -> bool {
        self.stop.is_some()
            && !drive.paused
            && !drive.menu
            && !drive.help
            && if drive.doors {
                self.opening < 1.
            } else {
                self.opening > 0.
            }
    }

    pub(crate) fn at(&self, d: f32) -> f32 {
        if self.stop == Some(d) {
            self.opening()
        } else {
            0.
        }
    }
}

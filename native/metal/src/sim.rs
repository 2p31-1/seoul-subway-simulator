use crate::{Frame, Route, Stop};
use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Cab,
    Front,
    Chase,
    Drone,
}
impl View {
    pub fn title(self) -> &'static str {
        match self {
            Self::Cab => "운전실",
            Self::Front => "전방",
            Self::Chase => "외부",
            Self::Drone => "드론",
        }
    }
}
pub fn model(f: Frame, scale: f32) -> Mat4 {
    Mat4::from_cols(
        f.r.extend(0.),
        f.up.extend(0.),
        (-f.f * scale).extend(0.),
        f.p.extend(1.),
    )
}

pub const STOP_TOLERANCE: f64 = 1.25;
const BUZZER: f64 = 0.8;
const DWELL: f64 = 8.5;

pub struct Drive {
    pub ato: Option<crate::ato::AutoRun>,
    pub position: f64,
    pub speed: f64,
    pub notch: i32,
    pub acceleration: f64,
    pub doors: bool,
    pub auto_doors: bool,
    pub dwell: f64,
    pub buzzer: f64,
    // Do not re-open during a continued stand after closing at this platform.
    handled: Option<f32>,
    /// -1 reverse, 0 neutral, 1 forward.
    pub reverser: i8,
    pub muted: bool,
    pub seat: f32,
    pub paused: bool,
    pub departure: u16,
    pub clock: f64,
    pub follow: bool,
    pub menu_minutes: u16,
    pub menu_digits: String,
    pub menu_follow: bool,
    pub cursor_target: Option<(f32, f32)>,
    pub lights: bool,
    pub fog_lights: bool,
    pub view: View,
    pub yaw: f32,
    pub pitch: f32,
    pub height: f32,
    pub fov: f32,
    pub fps: Option<f32>,
    pub hud: bool,
    pub menu: bool,
    pub help: bool,
}
impl Drive {
    pub fn new(stop: &Stop) -> Self {
        Self {
            ato: None,
            position: stop.d as f64,
            speed: 0.,
            notch: 0,
            acceleration: 0.,
            doors: false,
            auto_doors: false,
            dwell: 0.,
            buzzer: BUZZER,
            handled: None,
            reverser: 1,
            muted: false,
            seat: 0.,
            paused: false,
            departure: 720,
            clock: 43200.,
            follow: false,
            menu_minutes: 720,
            menu_digits: String::new(),
            menu_follow: false,
            cursor_target: None,
            lights: true,
            fog_lights: false,
            view: View::Cab,
            yaw: 0.,
            pitch: 0.,
            height: 0.,
            fov: 64.,
            fps: None,
            hud: true,
            menu: false,
            help: false,
        }
    }

    pub fn start_time(&mut self, minutes: u16) {
        self.departure = minutes % 1440;
        self.menu_minutes = self.departure;
        self.clock = f64::from(self.departure) * 60.;
    }
    pub fn darkness(&self) -> f32 {
        let from_noon = (self.clock / 3600. - 12.).abs();
        let x = ((from_noon - 5.) * 0.5).clamp(0., 1.);
        (x * x * (3. - 2. * x)) as f32
    }
    pub fn shift_lighting(&mut self) {
        self.clock = (self.clock + 43200.) % 86400.;
    }
    pub fn clock_step(&mut self, dt: f64) {
        if !self.menu && !self.help && !self.paused {
            self.clock = (self.clock + dt) % 86400.;
        }
    }
    pub fn aim(&mut self, x: f32, y: f32) {
        if self.follow && !self.menu && !self.help {
            self.cursor_target = Some((x.clamp(-1., 1.) * 1.15, y.clamp(-1., 1.) * 0.62));
        }
    }
    pub fn follow_step(&mut self, dt: f64) {
        if let Some((x, y)) = self.cursor_target {
            let k = 1. - (-10. * dt as f32).exp();
            self.yaw += (x - self.yaw) * k;
            self.pitch += (y - self.pitch) * k;
            if (self.yaw - x).abs() + (self.pitch - y).abs() < 0.0001 {
                self.cursor_target = None;
            }
        }
    }
    pub fn view(&mut self, view: View) {
        self.cursor_target = None;
        self.view = view;
        self.yaw = 0.;
        self.pitch = 0.;
        self.fov = 64.;
        self.seat = 0.;
        self.height = 0.;
    }
    pub fn place(&mut self, stop: &Stop) {
        self.start_time(self.menu_minutes);
        self.follow = self.menu_follow;
        self.cursor_target = None;
        self.ato = None;
        self.position = stop.d as f64;
        self.speed = 0.;
        self.acceleration = 0.;
        self.notch = 0;
        self.doors = self.auto_doors;
        self.dwell = if self.doors { DWELL } else { 0. };
        self.buzzer = if self.doors { 0. } else { BUZZER };
        self.handled = self.doors.then_some(stop.d);
        self.reverser = 1;
        self.paused = false;
        self.menu = false;
    }
    pub fn traction_ready(&self) -> bool {
        !self.doors && self.buzzer == 0. && self.reverser != 0
    }
    pub fn power(&mut self, notch: i32) {
        if notch > 0 && !self.traction_ready() {
            return;
        }
        self.ato = None;
        self.notch = notch.clamp(-9, 5);
    }
    pub fn set_direction(&mut self, position: i8) {
        if self.ato.is_none() && self.speed == 0. && self.notch == 0 {
            self.reverser = position.clamp(-1, 1);
            self.acceleration = 0.;
        }
    }
    pub fn direction(&mut self, back: bool) {
        self.set_direction(self.reverser + if back { -1 } else { 1 });
    }
    pub fn move_eye(&mut self, step: f32, vertical: bool) {
        if self.view == View::Cab && !vertical {
            self.seat = (self.seat + step).clamp(-0.32, 0.22);
        } else {
            self.height = (self.height + step).clamp(-0.35, 0.35);
        }
    }
    pub fn look(&mut self, x: f32, y: f32) {
        if x != 0. || y != 0. {
            self.cursor_target = None;
        }
        self.yaw += x;
        self.pitch = (self.pitch + y).clamp(-1.10, 1.15);
    }

    pub fn nearby<'a>(&self, r: &'a Route) -> Option<&'a Stop> {
        r.stops
            .iter()
            .find(|s| s.serve && (s.d as f64 - self.position).abs() <= STOP_TOLERANCE)
    }
    pub fn next<'a>(&self, r: &'a Route) -> &'a Stop {
        if self.reverser < 0 {
            r.stops
                .iter()
                .rev()
                .find(|s| s.serve && (s.d as f64) < self.position - STOP_TOLERANCE)
                .unwrap_or(&r.stops[0])
        } else {
            r.stops
                .iter()
                .find(|s| s.serve && (s.d as f64) > self.position + STOP_TOLERANCE)
                .unwrap_or(r.stops.last().unwrap())
        }
    }
    fn set_doors(&mut self, open: bool) {
        self.doors = open;
        self.dwell = if open && self.auto_doors { DWELL } else { 0. };
        self.buzzer = if open { 0. } else { BUZZER };
    }
    fn automatic_stop(&mut self, r: &Route) {
        if !self.auto_doors
            || self.speed != 0.
            || self.doors
            || self.notch > 0
            || self.ato.is_some()
        {
            return;
        }
        if let Some(stop) = self.nearby(r)
            && self.handled != Some(stop.d)
        {
            self.handled = Some(stop.d);
            self.set_doors(true);
        }
    }
    pub fn toggle_door_mode(&mut self, r: &Route) {
        self.auto_doors = !self.auto_doors;
        if self.doors {
            self.dwell = if self.auto_doors { DWELL } else { 0. };
        } else {
            self.automatic_stop(r);
        }
    }
    pub fn toggle_doors(&mut self, r: &Route) {
        if self.ato.is_some() || self.speed != 0. || self.notch > 0 {
            return;
        }
        if let Some(stop) = self.nearby(r) {
            // Closing early preserves automatic operation for the next stop.
            // Reopening by hand must not start a second automatic countdown.
            if !self.doors {
                self.auto_doors = false;
            }
            self.handled = Some(stop.d);
            self.set_doors(!self.doors);
        }
    }
    pub fn advance(&mut self, r: &Route, mut dt: f64) {
        if self.menu || self.help || self.paused {
            return;
        }
        self.clock_step(dt);
        let sign = f64::from(self.reverser);
        while dt > 0. {
            if self.doors {
                if !self.auto_doors {
                    return;
                }
                let t = self.dwell.min(dt);
                dt -= t;
                self.dwell -= t;
                if self.dwell > 1e-9 {
                    return;
                }
                self.set_doors(false);
            }
            if self.buzzer > 0. {
                let t = self.buzzer.min(dt);
                dt -= t;
                self.buzzer -= t;
                if self.buzzer > 1e-9 {
                    return;
                }
                self.buzzer = 0.;
            }
            if dt <= 0. || sign == 0. {
                return;
            }
            let step = dt.min(1. / 120.);
            dt -= step;
            let grade = r.sample(self.position as f32).grade as f64;
            if self.ato.is_some() {
                self.auto_step(r, grade, step);
            }
            if self.speed == 0. && self.notch <= 0 {
                self.acceleration = 0.;
                if self.ato.is_some() {
                    continue;
                }
                self.automatic_stop(r);
                if self.doors {
                    continue;
                }
                return;
            }
            let target =
                rail_core::acceleration(self.speed, grade * sign, r.accel, r.brake, self.notch);
            self.acceleration = rail_core::slew(self.acceleration, target, step, 2.9);
            let end = rail_core::velocity(
                self.speed,
                self.acceleration,
                step,
                if sign < 0. { 5. / 3.6 } else { 55. },
            );
            // Integrate only the moving fraction of the final braking step.
            let moving = if end == 0. && self.acceleration < 0. {
                (self.speed / -self.acceleration).min(step)
            } else {
                step
            };
            self.position += sign * rail_core::travel(self.speed, end, moving);
            self.speed = end;
            if self
                .handled
                .is_some_and(|d| (self.position - f64::from(d)).abs() > STOP_TOLERANCE)
            {
                self.handled = None;
            }
            // Only geometric route ends constrain travel. A platform centre
            // never snaps the position or the driver's controls.
            if (sign < 0. && self.position <= 0.)
                || (sign > 0. && self.position >= f64::from(r.length))
            {
                self.position = self.position.clamp(0., f64::from(r.length));
                self.speed = 0.;
            }
            if self.speed == 0. {
                self.acceleration = 0.;
                if self.ato.is_some() {
                    self.finish_if_stopped();
                }
                self.automatic_stop(r);
            }
        }
    }
    pub fn lead(&self, r: &Route) -> f32 {
        self.position as f32 + (r.cars as f32 - 1.) * 0.5 * r.car_length
    }
    pub fn camera(&self, r: &Route) -> (Vec3, Vec3, Vec3) {
        let f = r.sample(self.lead(r));
        let scale = r.car_length / 20.;
        // The normal outside cameras sit beyond the tunnel walls. Use the
        // clear space in front of the leading car inside a bore or platform.
        let nose = self.lead(r) + r.car_length * 0.5;
        let bore = f.tunnel || r.sample(nose + 15.).tunnel || r.sample(nose - 35.).tunnel;
        let platform = r
            .stops
            .iter()
            .any(|s| (s.d - nose).abs() < s.length * 0.5 + 22.);
        let (p, yaw, pitch) = match self.view {
            View::Cab => (
                f.at(-0.56, 2.64 + self.height, 10. * scale - 1.55 + self.seat),
                self.yaw,
                self.pitch - 0.157,
            ),
            View::Front => (
                f.at(0., 2.65 + self.height, 10. * scale + 0.15),
                self.yaw,
                self.pitch - 0.044,
            ),
            View::Chase if bore || platform => (
                f.at(1.3, 2.74 + self.height, 10. * scale + 7.8),
                self.yaw - 2.976,
                self.pitch - 0.079,
            ),
            View::Chase => (
                f.at(8., 4.7 + self.height, 23.),
                self.yaw - 2.78,
                self.pitch - 0.14,
            ),
            View::Drone if bore => (
                f.at(1.2, 4.58 + self.height, 10. * scale + 5.2),
                self.yaw - 2.92,
                self.pitch - 0.42,
            ),
            View::Drone => (
                f.at(-33., 37. + self.height, -68.),
                self.yaw + 0.42,
                self.pitch - 0.39,
            ),
        };
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        (p, (f.f * cy + f.r * sy) * cp + f.up * sp, f.up)
    }
}

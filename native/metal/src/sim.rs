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

pub struct Drive {
    pub ato: Option<crate::ato::AutoRun>,
    pub position: f64,
    pub speed: f64,
    pub notch: i32,
    pub acceleration: f64,
    pub doors: bool,
    /// -1 reverse, 0 neutral, 1 forward.
    pub reverser: i8,
    pub muted: bool,
    pub seat: f32,
    pub paused: bool,
    pub night: bool,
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
            reverser: 1,
            muted: false,
            seat: 0.,
            paused: false,
            night: false,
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

    pub fn view(&mut self, view: View) {
        self.view = view;
        self.yaw = 0.;
        self.pitch = 0.;
        self.fov = 64.;
        self.seat = 0.;
        self.height = 0.;
    }
    pub fn place(&mut self, stop: &Stop) {
        self.ato = None;
        self.position = stop.d as f64;
        self.speed = 0.;
        self.acceleration = 0.;
        self.notch = 0;
        self.doors = false;
        self.reverser = 1;
        self.paused = false;
        self.menu = false;
    }
    pub fn power(&mut self, notch: i32) {
        self.ato = None;
        self.notch = notch.clamp(
            -9,
            if self.doors || self.reverser == 0 {
                0
            } else {
                5
            },
        );
    }
    pub fn direction(&mut self, back: bool) {
        if self.ato.is_none() && self.speed == 0. && self.notch == 0 {
            self.reverser = (self.reverser + if back { -1 } else { 1 }).clamp(-1, 1);
            self.acceleration = 0.;
        }
    }
    pub fn move_eye(&mut self, step: f32, vertical: bool) {
        if self.view == View::Cab && !vertical {
            self.seat = (self.seat + step).clamp(-0.32, 0.22);
        } else {
            self.height = (self.height + step).clamp(-0.35, 0.35);
        }
    }
    pub fn look(&mut self, x: f32, y: f32) {
        self.yaw += x;
        self.pitch = (self.pitch + y).clamp(-1.10, 1.15);
    }

    pub fn nearby<'a>(&self, r: &'a Route) -> Option<&'a Stop> {
        r.stops
            .iter()
            .find(|s| s.serve && (s.d as f64 - self.position).abs() <= 5.)
    }
    pub fn next<'a>(&self, r: &'a Route) -> &'a Stop {
        if self.reverser < 0 {
            r.stops
                .iter()
                .rev()
                .find(|s| s.serve && (s.d as f64) < self.position - 0.0001)
                .unwrap_or(&r.stops[0])
        } else {
            r.stops
                .iter()
                .find(|s| s.serve && (s.d as f64) > self.position + 1.)
                .unwrap_or(r.stops.last().unwrap())
        }
    }
    pub fn toggle_doors(&mut self, r: &Route) {
        if self.doors || (self.speed < 0.01 && self.nearby(r).is_some()) {
            self.ato = None;
            self.doors = !self.doors;
            self.speed = 0.;
            self.acceleration = 0.;
            self.notch = 0;
        }
    }
    pub fn advance(&mut self, r: &Route, mut dt: f64) {
        if self.menu || self.help || self.paused || self.doors {
            return;
        }
        let sign = f64::from(self.reverser);
        if sign == 0. {
            return;
        }
        // Stop at the previous served platform when correcting an overrun.
        let boundary = if sign < 0. {
            r.stops
                .iter()
                .rev()
                .find(|s| s.serve && f64::from(s.d) <= self.position)
                .map_or(0., |s| f64::from(s.d))
        } else {
            0.
        };
        while dt > 0. {
            let step = dt.min(1. / 120.);
            dt -= step;
            let grade = r.sample(self.position as f32).grade as f64;
            if self.ato.is_some() {
                self.auto_step(r, grade, step);
                if self.doors {
                    return;
                }
            }
            let target =
                rail_core::acceleration(self.speed, grade * sign, r.accel, r.brake, self.notch);
            self.acceleration = rail_core::slew(self.acceleration, target, step, 2.9);
            if self.speed <= 0.001 && self.notch <= 0 {
                self.speed = 0.;
                self.acceleration = 0.;
                continue;
            }
            let end = rail_core::velocity(
                self.speed,
                self.acceleration,
                step,
                if self.reverser < 0 { 5. / 3.6 } else { 55. },
            );
            self.position += sign * rail_core::travel(self.speed, end, step);
            self.speed = end;
            if (sign < 0. && self.position <= boundary) || self.position >= r.length as f64 {
                self.position = self.position.clamp(boundary, r.length as f64);
                self.speed = 0.;
                self.acceleration = 0.;
                self.notch = 0;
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

use crate::{Frame, Route, Stop, lens::Lens};
use glam::{Mat4, Vec3};
mod flight;
mod mirror;
#[cfg(target_vendor = "apple")]
pub mod native;
pub mod page;
pub mod order;
#[cfg(feature = "web-oracle")]
pub mod worker;
use flight::Flight;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Cab,
    Front,
    Chase,
    Drone,
    Platform,
    Saloon,
}
impl View {
    pub fn title(self) -> &'static str {
        match self {
            Self::Cab => "운전실",
            Self::Front => "전방",
            Self::Chase => "추적",
            Self::Drone => "드론",
            Self::Platform => "승강장",
            Self::Saloon => "객실",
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
pub const SALOON_EYE: Vec3 = Vec3::new(0.25, 2.65, -4.7);
/// Near plane of the attached cameras in metres.
pub const NEAR: f32 = 0.035;
const BUZZER: f64 = 0.8;
const DWELL: f64 = 8.5;

pub struct Drive {
    pub ato: Option<crate::ato::AutoRun>,
    pub position: f64,
    pub speed: f64,
    pub notch: i32,
    pub instruments: crate::coach::BrakeState,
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
    pub pause_menu: Option<usize>,
    pub departure: u16,
    pub clock: f64,
    pub elapsed: f64,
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
    /// Fixed eye of an off-screen capture instead of the selected view.
    lens: Option<Lens>,
    /// Chainage around which a detached web camera streams its scenery.
    stream: Option<f32>,
    flight: Option<Flight>,
    pub fps: Option<f32>,
    pub hud: bool,
    pub menu: bool,
    pub(crate) map: Option<crate::app::MapSession>,
    pub help: bool,
    /// Set by touch hosts: information-only HUD inside the free area.
    pub touch: Option<crate::hud::TouchHud>,
}
impl Drive {
    pub fn new(stop: &Stop) -> Self {
        Self {
            ato: None,
            position: stop.d as f64,
            speed: 0.,
            notch: 0,
            instruments: Default::default(),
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
            pause_menu: None,
            departure: 720,
            clock: 43200.,
            elapsed: 0.,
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
            lens: None,
            stream: None,
            flight: None,
            fps: None,
            hud: true,
            menu: false,
            map: None,
            help: false,
            touch: None,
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
            self.elapsed += dt;
        }
    }
    pub fn aim(&mut self, x: f32, y: f32) {
        if self.follow
            && !self.menu
            && !self.help
            && self.pause_menu.is_none()
            && self.flight.is_none()
        {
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
        self.flight = None;
        self.lens = None;
        self.stream = None;
        self.cursor_target = None;
        self.view = view;
        self.yaw = 0.;
        self.pitch = 0.;
        self.fov = if view == View::Platform { 49. } else { 64. };
        self.seat = 0.;
        self.height = 0.;
    }
    pub fn place(&mut self, stop: &Stop) {
        self.pause_menu = None;
        if self.flight.is_some() {
            self.view(View::Cab);
        }
        self.start_time(self.menu_minutes);
        self.follow = self.menu_follow;
        self.cursor_target = None;
        self.ato = None;
        self.position = stop.d as f64;
        self.speed = 0.;
        self.acceleration = 0.;
        self.notch = 0;
        self.instruments = Default::default();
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
        self.yaw = (self.yaw + x) % std::f32::consts::TAU;
        self.pitch = if self.flight.is_some() {
            (self.pitch + y).clamp(-1.56, 1.56)
        } else {
            (self.pitch + y).clamp(-1.10, 1.15)
        };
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
                    break;
                }
                let t = self.dwell.min(dt);
                self.instruments.step(self.notch, self.speed, t);
                dt -= t;
                self.dwell -= t;
                if self.dwell > 1e-9 {
                    return;
                }
                self.set_doors(false);
            }
            if self.buzzer > 0. {
                let t = self.buzzer.min(dt);
                self.instruments.step(self.notch, self.speed, t);
                dt -= t;
                self.buzzer -= t;
                if self.buzzer > 1e-9 {
                    return;
                }
                self.buzzer = 0.;
            }
            if dt <= 0. || sign == 0. {
                break;
            }
            let step = dt.min(1. / 120.);
            dt -= step;
            let grade = r.sample(self.position as f32).grade as f64;
            if self.ato.is_some() {
                self.auto_step(r, grade, step);
            }
            // The pneumatic and electric indications follow the selected notch,
            // never the other way around: keep the core's jerk and EB response.
            self.instruments.step(self.notch, self.speed, step);
            if self.speed == 0. && self.notch <= 0 {
                self.acceleration = 0.;
                if self.ato.is_some() {
                    continue;
                }
                self.automatic_stop(r);
                if self.doors {
                    continue;
                }
                break;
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
        // Manual doors, neutral reverser or standstill can leave simulation
        // time unused by motion. The cylinders still fill and exhaust.
        if dt > 0. {
            self.instruments.step(self.notch, self.speed, dt);
        }
    }
    pub fn lead(&self, r: &Route) -> f32 {
        self.position as f32 + (r.cars as f32 - 1.) * 0.5 * r.car_length
    }
    pub fn capture_from(&mut self, eye: Vec3, target: Vec3) -> Result<(), String> {
        let direction = (target - eye)
            .try_normalize()
            .ok_or("--eye와 --look-at은 서로 다른 유효한 좌표여야 합니다.")?;
        if direction.cross(Vec3::Y).try_normalize().is_none() {
            return Err("--eye와 --look-at의 X 또는 Z 좌표가 달라야 합니다.".into());
        }
        // Use exterior train geometry, not the cab instruments or hidden front car.
        self.view(View::Drone);
        self.lens = Some(Lens {
            eye,
            forward: direction,
            up: Vec3::Y,
            fov: self.fov,
            near: NEAR,
            detached: true,
        });
        Ok(())
    }
    pub fn set_lens(&mut self, lens: Lens) {
        self.fov = lens.fov;
        self.lens = Some(lens);
    }
    pub fn near(&self) -> f32 {
        self.lens.map_or(NEAR, |lens| lens.near)
    }
    // Detached cameras stream scenery around the eye, not the train.
    // Only an offscreen capture needs a full search along the route.
    pub fn capture_distance(&self, r: &Route) -> Option<f32> {
        if self.stream.is_some() {
            return self.stream;
        }
        let lens = self.lens.filter(|lens| lens.detached);
        if let (None, Some(flight)) = (lens, &self.flight) {
            return Some(flight.distance);
        }
        let eye = lens?.eye;
        (0..=r.length.ceil() as u32)
            .step_by(4)
            .map(|d| (d as f32, r.sample(d as f32).p.distance_squared(eye)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(d, _)| d)
    }
    fn hanyang_anchors(r: &Route, stop: &Stop) -> (Vec3, Vec3) {
        if r.dir == -1 {
            return (
                Vec3::new(5800.98, 25.19, 1073.00),
                Vec3::new(5811.93, 20.26, 1113.00),
            );
        }
        // The exports aren't parallel. Projecting the -1 photo anchors onto
        // (right, up, -forward) at stop.d + 66.5 gives these east/up/south
        // offsets. In +1 the east rail is at -gap and east is left.
        let frame = r.sample(stop.d - 66.5);
        let at = |east, up, south| frame.at(-frame.gap - east, up, south);
        (at(3.2802515, 2.71, -0.80209), at(8.75139, -2.22, 40.3072))
    }
    fn platform_camera(&self, r: &Route, stop: &Stop) -> (Vec3, Vec3, Vec3) {
        let (eye, target) = if r.code == "K2" && stop.code == "209" {
            Self::hanyang_anchors(r, stop)
        } else {
            // Match scenery::station's platform side; stay between the
            // screen doors and columns, including on narrow island decks.
            let centre = r.sample(stop.d);
            let island = stop.side == centre.side && centre.gap >= 6.;
            let side = if island || centre.gap < 2. {
                stop.side
            } else {
                -centre.side
            };
            let frame = r.sample(stop.d - stop.length * 0.3);
            let x = side * if island { 2.3 } else { 4.05 };
            (frame.at(x, 2.71, 0.), frame.at(0., 1.65, 18.))
        };
        let direction = (target - eye).normalize();
        let forward = direction.with_y(0.).normalize();
        let right = forward.cross(Vec3::Y);
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = (direction.y.asin() + self.pitch).sin_cos();
        (
            eye + Vec3::Y * self.height,
            (forward * cy + right * sy) * cp + Vec3::Y * sp,
            Vec3::Y,
        )
    }
    pub fn camera(&self, r: &Route) -> (Vec3, Vec3, Vec3) {
        if let Some(lens) = self.lens {
            return (lens.eye, lens.forward, lens.up);
        }
        if let Some(flight) = &self.flight {
            return (flight.eye, self.flight_direction(), Vec3::Y);
        }
        if self.view == View::Platform
            && let Some(stop) = r
                .stops
                .iter()
                .find(|s| s.serve && (s.d - self.position as f32).abs() <= s.length * 0.5)
        {
            return self.platform_camera(r, stop);
        }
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
            View::Saloon => (
                model(f, scale).transform_point3(SALOON_EYE * crate::coach::body_scale(&r.code))
                    + f.up * self.height,
                self.yaw + std::f32::consts::PI,
                self.pitch,
            ),
            View::Front => (
                f.at(0., 2.65 + self.height, 10. * scale + 0.15),
                self.yaw,
                self.pitch - 0.044,
            ),
            View::Chase | View::Platform if bore || platform => (
                f.at(1.3, 2.74 + self.height, 10. * scale + 7.8),
                self.yaw - 2.976,
                self.pitch - 0.079,
            ),
            View::Chase | View::Platform => (
                f.at(8., 4.7 + self.height, 23.),
                self.yaw - 2.78,
                self.pitch - 0.14,
            ),
            View::Drone if bore => (
                f.at(1.2, 4.58 + self.height, 10. * scale + 5.2),
                self.yaw - 2.92,
                self.pitch - 0.42,
            ),
            // Detaching from the cab starts at this pose too. The usual
            // 33 m setback can put the eye inside a tower beside Guro.
            View::Drone
                if platform
                    && r.stops.iter().any(|s| {
                        !s.aprons.is_empty() && (self.position as f32 - s.d).abs() <= s.length * 0.5
                    }) =>
            {
                (
                    r.sample(self.position as f32 - 32.)
                        .at(0., 34. + self.height, 0.),
                    self.yaw,
                    self.pitch - 0.65,
                )
            }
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

#[cfg(test)]
mod k3_brake_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saloon_faces_rear_from_the_front_half_of_the_lead_car() {
        for r in Route::catalog() {
            let mut drive = Drive::new(&r.stops[r.default_stop]);
            drive.view(View::Saloon);
            let f = r.sample(drive.lead(&r));
            let body = crate::coach::body_scale(&r.code);
            let pose = drive.camera(&r);
            let (eye, forward, up) = pose;
            let expected = f.at(0.25 * body.x, 2.65 * body.y, 4.7 * r.car_length / 20.);
            assert!(eye.distance(expected) < 0.01, "{}", r.code);
            assert!(forward.distance(-f.f) < 1e-6);
            assert_eq!(up, f.up);

            drive.look(0.3, 0.2);
            drive.move_eye(0.1, false);
            let (raised, turned, _) = drive.camera(&r);
            assert!(raised.distance(eye + up * 0.1) < 0.01);
            assert!(turned.dot(f.r) < 0. && turned.dot(up) > 0.);
            drive.view(drive.view);
            assert_eq!(drive.camera(&r), pose);
        }
    }

    #[test]
    fn hanyang_platform_faces_south_in_both_directions() {
        let routes = Route::catalog();
        let local_pose = |dir| {
            let r = routes
                .iter()
                .find(|r| r.code == "K2" && r.dir == dir)
                .unwrap();
            let stop = r.stops.iter().find(|s| s.code == "209").unwrap();
            let mut drive = Drive::new(stop);
            drive.view(View::Platform);
            let pose = drive.camera(r);
            let (eye, forward, up) = pose;
            let (anchor, target) = Drive::hanyang_anchors(r, stop);
            assert_eq!(eye, anchor);
            if dir == -1 {
                assert_eq!(eye, Vec3::new(5800.98, 25.19, 1073.));
                assert_eq!(target, Vec3::new(5811.93, 20.26, 1113.));
            }
            assert!(forward.distance((target - eye).normalize()) < 1e-6);
            assert_eq!(up, Vec3::Y);
            drive.position += 15.;
            assert_eq!(drive.camera(r), pose);
            drive.look(0.3, 0.2);
            drive.fov = 30.;
            let (_, turned, _) = drive.camera(r);
            assert!(turned.x < forward.x && turned.y > forward.y);
            drive.view(drive.view);
            assert_eq!(drive.camera(r), pose);
            assert_eq!(drive.fov, 49.);

            // Match the east platform's paving and screen doors.
            let sign = dir as f32;
            let f = r.sample(stop.d - 66.5 * sign);
            let rail = f.at(if dir == 1 { -3.86 } else { 0. }, 0., 0.);
            let local = |v: Vec3| Vec3::new(-sign * v.dot(f.r), v.dot(f.up), sign * v.dot(f.f));
            (local(eye - rail), local(target - rail), local(forward))
        };
        let (eye, target, forward) = local_pose(-1);
        let (other_eye, other_target, other_forward) = local_pose(1);
        assert!(eye.distance(other_eye) < 0.001);
        assert!(target.distance(other_target) < 0.001);
        assert!(forward.distance(other_forward) < 0.00002);
    }
}

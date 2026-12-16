use super::{Drive, Route, Vec3, View};

// Both detached modes use the exterior train mesh and world-up axes.
pub(super) struct Flight {
    pub(super) eye: Vec3,
    pub(super) distance: f32,
    speed: f32,
    along_sight: bool,
}

const ATTACHED: [View; 6] = [
    View::Cab,
    View::Front,
    View::Chase,
    View::Drone,
    View::Platform,
    View::Saloon,
];

impl Drive {
    pub fn camera_index(&self) -> usize {
        match &self.flight {
            Some(f) => ATTACHED.len() + usize::from(f.along_sight),
            None => ATTACHED.iter().position(|&v| v == self.view).unwrap(),
        }
    }

    pub fn camera_title(&self) -> &'static str {
        match &self.flight {
            Some(f) if f.along_sight => "비행",
            Some(_) => "자유",
            None => self.view.title(),
        }
    }

    pub fn select_camera(&mut self, route: &Route, index: usize) {
        if let Some(&view) = ATTACHED.get(index) {
            self.view(view);
            return;
        }
        let along_sight = index == 7;
        if let Some(f) = &mut self.flight {
            f.along_sight = along_sight;
            return;
        }
        // Detach at the current eye without a cut when switching from
        // an exterior camera. Start outside the car from an interior view.
        if matches!(self.view, View::Cab | View::Saloon) {
            self.view(View::Drone);
        }
        let (eye, direction, _) = self.camera(route);
        let fov = self.fov;
        self.view(View::Drone);
        self.fov = fov;
        self.flight = Some(Flight {
            eye,
            distance: self.lead(route),
            speed: if along_sight { 32. } else { 14. },
            along_sight,
        });
        self.look(
            direction.x.atan2(-direction.z),
            direction.y.clamp(-1., 1.).asin(),
        );
        self.fly(route, Vec3::ZERO, 0.);
    }

    pub fn flight_speed(&self) -> Option<f32> {
        self.flight.as_ref().map(|f| f.speed)
    }

    pub fn change_speed(&mut self, steps: f32) {
        if let Some(f) = &mut self.flight {
            f.speed = (f.speed * 1.25_f32.powf(steps)).clamp(1., 180.);
        }
    }

    pub(super) fn flight_direction(&self) -> Vec3 {
        let (s, c) = self.yaw.sin_cos();
        let (up, flat) = self.pitch.sin_cos();
        Vec3::new(s * flat, up, -c * flat)
    }

    pub fn fly(&mut self, route: &Route, axes: Vec3, dt: f32) {
        let sight = self.flight_direction();
        let Some(f) = &mut self.flight else { return };
        let right = sight.cross(Vec3::Y).normalize();
        let forward = if f.along_sight {
            sight
        } else {
            Vec3::Y.cross(right)
        };
        let movement = right * axes.x + Vec3::Y * axes.y + forward * axes.z;
        f.eye += movement.clamp_length_max(1.) * (dt * f.speed);
        // Project locally to avoid jumping to a different leg at a crossing.
        let track = route.sample(f.distance);
        let delta = (f.eye - track.p).with_y(0.).dot(track.f);
        f.distance = (f.distance + delta).clamp(0., route.length);
    }
}

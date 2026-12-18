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
    // Route distance still chooses the track, stations and portal. Only
    // detached eyes can leave that corridor and need a separate city window.
    pub(crate) fn detached_eye(&self) -> Option<Vec3> {
        self.lens
            .filter(|lens| lens.detached)
            .map(|lens| lens.eye)
            .or_else(|| self.flight.as_ref().map(|f| f.eye))
    }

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
        let mut flight = Flight {
            eye,
            distance: self.lead(route),
            speed: if along_sight { 32. } else { 14. },
            along_sight,
        };
        flight.project(route);
        self.flight = Some(flight);
        self.look(
            direction.x.atan2(-direction.z),
            direction.y.clamp(-1., 1.).asin(),
        );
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
        // Don't repeatedly project a stationary eye onto a curved railway.
        if dt > 0. && (movement.x != 0. || movement.z != 0.) {
            f.project(route);
        }
    }
}

impl Flight {
    fn project(&mut self, route: &Route) {
        // Project locally to avoid jumping to a different leg at a crossing.
        let track = route.sample(self.distance);
        let delta = (self.eye - track.p).with_y(0.).dot(track.f);
        self.distance = (self.distance + delta).clamp(0., route.length);
    }
}

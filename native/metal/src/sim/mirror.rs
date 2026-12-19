//! Shows the state of the web game through [`Drive`], which the native
//! scenery, HUD and sound read. Nothing is integrated here.
use super::{Drive, Lens, Route, View, page::Place, page::Status};
use glam::{DQuat, Vec3};

/// Chainage of the native route for a position on the web course. The two
/// differ where the web turns the circle line to the departure station and
/// on the express tracks of a timetabled train.
fn chainage(r: &Route, from: &Place, to: &Place, position: f64) -> f64 {
    let pair = r
        .stops
        .windows(2)
        .find(|w| w[0].code == from.code && w[1].code == to.code);
    let Some([a, b]) = pair else { return position };
    let (a, b) = (f64::from(a.d), f64::from(b.d));
    // Equal apart from the f32 table: keep the exact value.
    if (a - from.d).abs() < 0.01 && (b - to.d).abs() < 0.01 {
        return position;
    }
    if position <= from.d {
        return a + position - from.d;
    }
    if position >= to.d {
        return b + position - to.d;
    }
    a + (position - from.d) * (b - a) / (to.d - from.d)
}

impl Drive {
    /// Where the displayed camera stands along the route.
    pub fn camera_chainage(&self) -> f32 {
        self.stream.unwrap_or(self.position as f32)
    }
    /// Copy one state. `dt` is the simulated time since the previous one.
    pub fn mirror(&mut self, s: &Status, r: &Route, dt: f64) {
        let (Some(trip), Some(view)) = (&s.trip, &s.view) else {
            return;
        };
        let place = chainage(r, &trip.span.from, &trip.span.to, trip.position);
        self.position = place;
        self.speed = trip.speed;
        self.acceleration = trip.accel;
        self.notch = trip.notch;
        self.reverser = trip.reverser;
        // The drawn leaves start moving when the web ones do, after the
        // warning at the start of a closing sequence.
        self.doors = if trip.phase == "closing" {
            trip.doors >= 1.
        } else {
            trip.doors > 0.
        };
        self.auto_doors = trip.auto_doors;
        self.dwell = trip.dwell;
        self.buzzer = trip.buzzer;
        self.ato = trip.ato.then(crate::ato::AutoRun::external);
        self.lights = trip.headlight;
        self.fog_lights = trip.foglight;
        self.clock = trip.clock;
        self.elapsed = trip.elapsed;
        self.paused = s.stage.as_deref() != Some("on");
        self.muted = s.preferences.muted;
        self.follow = s.preferences.mouse_look;
        self.hud = !s.hud_hidden;
        self.instruments.step(self.notch, self.speed, dt);

        self.flight = None;
        self.cursor_target = None;
        (self.yaw, self.pitch, self.height, self.seat) = (0., 0., 0., 0.);
        self.view = match view.mode.as_str() {
            "cab" => View::Cab,
            "front" => View::Front,
            "passenger" | "window" => View::Saloon,
            "exterior" => View::Chase,
            _ => View::Drone,
        };
        let [x, y, z, w] = view.quaternion;
        let turn = DQuat::from_xyzw(x, y, z, w).normalize();
        self.set_lens(Lens {
            eye: Vec3::from_array(view.eye.map(|v| v as f32)),
            forward: (turn * glam::DVec3::NEG_Z).as_vec3(),
            up: (turn * glam::DVec3::Y).as_vec3(),
            fov: view.fov as f32,
            near: view.near as f32,
            detached: view.detached,
        });
        self.stream = view
            .detached
            .then(|| (self.position + view.distance - trip.position) as f32);
    }
}

#[cfg(all(test, feature = "web-oracle"))]
mod tests {
    use super::*;
    use crate::sim::page::{
        Page, Setup,
        tests::{large_stack, public},
    };

    #[test]
    fn every_service_departs_at_the_native_station() {
        large_stack(|| {
            let mut page = Page::new(Setup::new(&public(), None)).unwrap();
            for r in Route::catalog() {
                // Both directions of one service, from the first station.
                let i = r.stops.iter().position(|s| s.serve).unwrap();
                page.depart(&r.code, r.dir, &r.stops[i].code).unwrap();
                let mut d = Drive::new(&r.stops[i]);
                let status = page.status.clone();
                d.mirror(&status, &r, 0.);
                assert!(
                    (d.position - f64::from(r.stops[i].d)).abs() < 0.01,
                    "{} {} {}",
                    r.code,
                    r.dir,
                    d.position
                );
                // The web eye sits in the native cab, right of the same rail.
                let (eye, forward, _) = d.camera(&r);
                let f = r.sample(d.lead(&r));
                let ahead = (eye - f.p).dot(f.f);
                assert!(
                    (3. ..12.).contains(&ahead) && eye.distance(f.p) < 13.,
                    "{} {} {ahead}",
                    r.code,
                    r.dir
                );
                assert!(forward.dot(f.f) > 0.9, "{} {}", r.code, r.dir);
            }
        });
    }

    #[test]
    fn the_circle_line_keeps_native_chainage_from_any_station() {
        large_stack(|| {
            let routes = Route::catalog();
            let mut page = Page::new(Setup::new(&public(), None)).unwrap();
            for dir in [1, -1] {
                let r = routes
                    .iter()
                    .find(|r| r.code == "K2" && r.dir == dir)
                    .unwrap();
                let i = r.stops.iter().position(|s| s.name == "강남").unwrap();
                page.depart(&r.code, r.dir, &r.stops[i].code).unwrap();
                let mut d = Drive::new(&r.stops[i]);
                let status = page.status.clone();
                d.mirror(&status, r, 0.);
                assert!((d.position - f64::from(r.stops[i].d)).abs() < 1., "{dir}");
                assert!(status.trip.unwrap().position < 1.);
            }
        });
    }
}

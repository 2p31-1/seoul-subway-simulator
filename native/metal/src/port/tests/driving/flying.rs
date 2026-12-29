//! 드론, 걷기, 날기 시점이 열차와 선로를 따라 놓이는 규칙. 실제 노선 위에서 본다.
use super::walking::{Yard, held, yard};
use super::{DB, stop};
use seoul_port::course::Course;
use seoul_port::geom::{Quaternion, Vector3, v3};
use seoul_port::scene::flight::FlightKey::{self, *};
use seoul_port::scene::flight::FlightMode::{self, Drone, Free, Glide};
use seoul_port::scene::flight::Flight;
use seoul_port::scene::person::EYES;
use seoul_port::seoul::network::departure;

fn course(key: &str, name: &str, dir: f64) -> (Course, f64) {
    let (plan, tracks) = departure(&DB, key, stop(key, name), dir, None, None);
    let c = Course::new(&plan.line, dir, &tracks);
    let d = c.stations.iter().find(|p| p.stop.name == name).unwrap().d;
    (c, d)
}
/// The way the camera looks.
fn ahead(q: Quaternion) -> Vector3 {
    let mut v = v3(0., 0., -1.);
    v.apply_quaternion(q);
    v
}
/// A place in the open air, well clear of the platforms.
fn open_air(c: &Course, tunnel: bool) -> f64 {
    let mut d = 400.;
    while d < c.length - 400. {
        let clear = (-3..=6).all(|k| c.tunnel(d + f64::from(k) * 50.) == tunnel);
        if clear && (c.nearest(d + c.half_train).d - d - c.half_train).abs() > 300. {
            return d;
        }
        d += 25.;
    }
    panic!("no such place");
}
struct Trip {
    c: Course,
    land: Yard,
    f: Flight,
    mode: FlightMode,
    d: f64,
}
impl Trip {
    fn new(c: Course, land: Yard, mode: FlightMode, d: f64) -> Self {
        let mut f = Flight::default();
        f.reset(&c, &land, mode, d, None);
        Self { c, land, f, mode, d }
    }
    fn run(&mut self, seconds: f64, keys: &[FlightKey]) {
        for _ in 0..(seconds * 60. - 1e-6).ceil() as usize {
            self.mode = self.f.advance(&self.c, &self.land, self.mode, 1. / 60., held(keys));
            self.f.update(&self.c, &self.land, self.mode, self.d);
        }
    }
    /// Go on from the eye of this moment in another view.
    fn change(&mut self, mode: FlightMode) {
        let eye = (self.f.position, self.f.rotation(self.mode));
        self.mode = mode;
        self.f.reset(&self.c, &self.land, mode, self.d, Some(eye));
    }
}

#[test]
fn the_drone_follows_the_train_and_hands_its_eye_to_a_walker() {
    let (c, _) = course("K1", "용산", 1.);
    let d = open_air(&c, false);
    let mut t = Trip::new(c, yard(|_, _| 3., &[]), Drone, d);
    let off = |t: &Trip| {
        let p = t.c.frame(t.d);
        (t.f.position.x - p.x).hypot(t.f.position.z - p.z)
    };
    let radius = off(&t);
    t.d += 58.;
    t.f.update(&t.c, &t.land, Drone, t.d);
    assert!((off(&t) - radius).abs() < 1e-6);
    t.f.zoom(120.);
    t.f.look(Drone, -80., 45.);
    t.f.update(&t.c, &t.land, Drone, t.d);
    assert!(off(&t) > radius);
    let (eye, way) = (t.f.position, ahead(t.f.rotation(Drone)));
    let p = t.c.frame(t.d);
    let mut to = v3(p.x, (p.y + 2.).max(3.), p.z);
    to.sub(eye).normalize();
    assert!(to.distance_to(way) < 1e-6);
    t.change(Free);
    assert!(t.f.position.distance_to(eye) < 1e-6);
    assert!(ahead(t.f.rotation(Free)).distance_to(way) < 1e-6);
    // The train may leave without the walker.
    t.d += 900.;
    t.f.update(&t.c, &t.land, Free, t.d);
    assert!(t.f.position.distance_to(eye) < 1e-6);
}

#[test]
fn a_walker_falls_onto_the_land_and_returns_to_the_train_on_reset() {
    let (c, _) = course("K1", "용산", 1.);
    let d = open_air(&c, false);
    let mut t = Trip::new(c, yard(|_, _| 1., &[]), Free, d);
    assert!(t.f.position.y > 1. + EYES);
    t.run(4., &[]);
    assert_eq!(t.mode, Free);
    assert!((t.f.position.y - 1. - EYES).abs() < 1e-6);
    let from = t.f.position;
    t.run(1., &[Forward]);
    assert!(t.f.position.distance_to(from) > 3.5);
    t.f.reset(&t.c, &t.land, Free, d + 60., None);
    assert!((t.f.distance - t.c.shift(d + 60., t.c.half_train) - 1.).abs() < 14.);
}

#[test]
fn a_double_jump_changes_the_mode_and_landing_changes_it_back() {
    let (c, _) = course("K1", "용산", 1.);
    let d = open_air(&c, false);
    let mut t = Trip::new(c, yard(|_, _| 1., &[]), Free, d);
    t.run(4., &[]);
    t.run(0.1, &[Up]);
    t.run(0.05, &[]);
    t.run(0.1, &[Up]);
    assert_eq!(t.mode, Glide);
    t.run(2., &[Up]);
    assert!(t.f.position.y > 14. && t.f.sky);
    t.run(4., &[Down]);
    t.run(1., &[]);
    assert_eq!(t.mode, Free);
    assert!((t.f.position.y - 1. - EYES).abs() < 1e-6);
}

#[test]
fn a_flight_starts_high_above_the_track_or_goes_on_from_another_view() {
    let (c, _) = course("K1", "용산", 1.);
    let d = open_air(&c, false);
    let high = c.frame(d).y.max(12.) + 115.;
    let mut t = Trip::new(c, yard(|_, _| 12., &[]), Glide, d);
    assert!((t.f.position.y - high).abs() < 1e-6);
    assert!(t.f.sky && t.f.person.flying);
    t.mode = Drone;
    t.f.reset(&t.c, &t.land, Drone, d, None);
    let eye = t.f.position;
    t.change(Glide);
    assert!(t.f.position.distance_to(eye) < 1e-6);
}

#[test]
fn at_a_station_the_walk_starts_beside_the_first_car() {
    let (c, d) = course("K4", "사당", 1.);
    let t = Trip::new(c, yard(|_, _| f64::INFINITY, &[]), Free, d);
    let front = t.c.shift(d, t.c.half_train) - 14.;
    let platform = t.c.nearest(front);
    let rail = t.c.frame(front);
    let beside = (t.f.position.x - rail.x) * -rail.dz + (t.f.position.z - rail.z) * rail.dx;
    assert_eq!(t.f.distance, front);
    assert!((beside.abs() - platform.edge - 1.3).abs() < 1e-6, "{beside}");
    assert!((t.f.position.y - rail.y - t.c.line.train.floor - EYES).abs() < 0.2);
}

#[test]
fn in_a_tunnel_the_drone_stays_ahead_of_the_cab_without_a_surface_map() {
    let (c, _) = course("K5", "여의도", 1.);
    let d = open_air(&c, true);
    let nose = c.shift(d, c.half_train);
    let mut t = Trip::new(c, yard(|_, _| f64::INFINITY, &[]), Drone, d);
    assert!(t.f.distance > nose && t.f.distance <= nose + 18.);
    assert!(!t.f.sky);
    let rail = t.c.frame(t.f.distance).y;
    assert!(t.f.position.y > rail && t.f.position.y < rail + 4.);
    t.mode = Free;
    t.f.reset(&t.c, &t.land, Free, d, None);
    assert!(!t.f.sky);
    assert!((t.f.position.y - t.c.frame(t.f.distance).y - 2.55).abs() < 0.05);
}

/// 굽은 굴에서도 첫 차의 앞에 있다. 3호선에서는 거리로 더한 앞머리가 8 m 뒤여서 드론도 걷는 이도 차 안에 놓였다.
#[test]
fn in_a_bent_tunnel_the_drone_and_the_walker_stay_out_of_the_train() {
    let (c, _) = course("K3", "종로3가", 1.);
    let slip = |d: f64| c.shift(d, c.half_train) - d - c.half_train;
    let bent: Vec<f64> = (10..(c.length / 40.) as usize - 10)
        .map(|k| 40. * k as f64)
        .filter(|d| {
            let nose = c.shift(*d, c.half_train);
            slip(*d).abs() > 3. && c.tunnel(nose) && c.nearest(nose).away(nose) > 40.
        })
        .collect();
    assert!(!bent.is_empty());
    let land = yard(|_, _| f64::INFINITY, &[]);
    for d in bent {
        let car = c.coach(c.car(d, 0.));
        for (mode, near, far) in [(Drone, 5., 9.), (Free, 0.5, 1.5)] {
            let mut f = Flight::default();
            f.reset(&c, &land, mode, d, None);
            let ahead = (f.position.x - car.x) * car.dx + (f.position.z - car.z) * car.dz - c.length_of_car / 2.;
            assert!((near..far).contains(&ahead), "{mode:?} {d}: {ahead:.2} m, {:.2} m apart", slip(d));
        }
    }
}

#[test]
fn at_yongsan_the_drone_faces_the_mall_from_beyond_its_south_wall() {
    for dir in [1., -1.] {
        let (c, d) = course("K1", "용산", dir);
        let rail = c.frame(d);
        let mut t = Trip::new(c, yard(|_, _| 18., &[]), Drone, d);
        for mode in [Drone, Free] {
            if mode == Free {
                t.change(Free);
            }
            // Down the line is south, towards Noryangjin.
            let south = v3(rail.dx * dir, 0., rail.dz * dir);
            let mut off = t.f.position;
            off.sub(v3(rail.x, 0., rail.z));
            assert!(off.dot(south) > 177.8, "{dir} {}", off.dot(south));
            assert!(ahead(t.f.rotation(mode)).dot(south) < -0.8, "{dir}");
        }
    }
}

#[test]
fn missing_land_never_sends_the_camera_to_infinity() {
    let (c, _) = course("K1", "용산", 1.);
    let d = open_air(&c, false);
    for mode in [Drone, Free, Glide] {
        let (c, _) = course("K1", "용산", 1.);
        let t = Trip::new(c, yard(|_, _| f64::INFINITY, &[]), mode, d);
        assert!(t.f.position.to_array().into_iter().all(f64::is_finite));
    }
}

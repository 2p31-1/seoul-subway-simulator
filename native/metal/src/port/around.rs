//! What is heard besides the train: the weather, the place the viewer walks
//! or flies through, and the bridge under the track.
use crate::course::Course;
use crate::drive::fall::Fall;
use crate::scene::bridges::{covered_cheongdam, spans};
use crate::scene::flight::FlightMode;
use crate::scene::wayside_plan::Control;
use crate::scene::world::view::{Mode, View};
use crate::seoul::environment::Weather;
use crate::simulation::{self, Phase, Simulation};
use crate::train::handle_layout::{HandleLayout, handle_layout};

mod handling;
mod passers;
mod screens;
mod tunnel;
pub use handling::{Bump, Desk, Gate, Grip, Lever, Signal, Wiper};
pub use passers::{Neighbours, Passer};
pub use screens::Screens;
pub use tunnel::Tunnel;

/// Shares are from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Around {
    /// Volume chosen by the player. The distance to the train has no part in it.
    pub volume: f64,
    /// Not in the train.
    pub away: bool,
    /// Rain at this place, 1 at the usual strength and more when it pours, and how much of it falls on a roof overhead.
    pub rain: f64,
    pub roof: f64,
    /// Snow lying about: 1 at the usual strength, more when it falls thickly.
    pub snow: f64,
    /// The track runs over a large bridge.
    pub bridge: f64,
    /// Under the open sky, away from the train.
    pub sky: f64,
    /// Among the people of a station, and between its walls.
    pub hall: f64,
    pub walls: f64,
    /// Walking on the ground or through the train, in metres a second.
    pub pace: f64,
    /// On a seat of the saloon or on one's feet, `None` elsewhere.
    pub seated: Option<bool>,
    /// How far the doors to the next cars are open.
    pub ends: [f64; 2],
    /// Air past the ears, in metres a second.
    pub wind: f64,
    /// How much of the own train comes through the glass of screen doors.
    pub wall: f64,
    pub grip: Grip,
    pub signal: Signal,
    pub wiper: Wiper,
    /// `None` where nobody drives by hand.
    pub lever: Option<Lever>,
    /// The last one of this trip.
    pub bump: Option<Bump>,
    pub gate: Option<Gate>,
    /// About the train, or about the listener away from it.
    pub tunnel: Tunnel,
    /// How much of what is announced in the train is heard here.
    pub address: f64,
    /// Other trains. Filled in from `Neighbours`.
    pub passers: [Option<Passer>; 3],
}

/// Small concrete bridges over streams sound like the ground beside them.
/// The large ones over the river are of steel.
pub fn bridge(c: &Course, d: f64) -> f64 {
    let part = |x: f64| x.clamp(0., 1.);
    if c.tunnel(d) {
        return 0.;
    }
    let of = |a: f64, b: f64| part((b - a - 250.) / 250.) * part((d - a) / 30.) * part((b - d) / 30.);
    spans(c).iter().map(|s| of(s.a, s.b)).fold(0., f64::max)
}

/// Under the canopy of a platform. `up` is the height above the rails.
fn covered(c: &Course, d: f64, up: f64) -> bool {
    let st = c.nearest(d);
    (d - st.d).abs() < st.half && (-1. ..6.).contains(&up)
}

/// What is left of the sound of the trains after the ground between them and a
/// listener on foot or in the air. In the street some comes up the gratings.
pub fn through(c: &Course, view: &View) -> f64 {
    if view.mode.flight().is_none() {
        return 1.;
    }
    let flight = &view.flight;
    let d = flight.distance;
    if flight.sky {
        // It fades over the last metres before a portal.
        let below = (-2..=2).filter(|i| c.tunnel(d + f64::from(*i) * 20.)).count() as f64 / 5.;
        return 1. - 0.94 * below;
    }
    // Another floor of the station.
    let up = (flight.position.y - c.frame(d).y).abs();
    1. - 0.7 * ((up - 3.) / 2.).clamp(0., 1.)
}

/// Where the viewer is across the track, as in `Screens`, if that is at the
/// height of the platforms and beside the doors.
fn across(c: &Course, view: &View, screens: &Screens) -> Option<f64> {
    let d = if view.flying() { view.flight.distance } else { view.eye_distance };
    let eye = view.eye.position;
    let near = (-1. ..4.3).contains(&(eye.y - c.frame(d).y));
    (near && screens.beside(d)).then(|| lateral(c, d, [eye.x, eye.z]))
}
fn lateral(c: &Course, d: f64, [x, z]: [f64; 2]) -> f64 {
    let track = c.frame(d);
    c.layout_sign(d) * track.flat((z - track.z) * track.dx - (x - track.x) * track.dz)
}
/// For the player's own train. In the train nothing is in the way.
fn own_wall(sim: &Simulation, view: &View, screens: &Screens) -> f64 {
    let c = &*sim.course;
    let Some(x) = across(c, view, screens).filter(|_| view.flying()) else { return 0. };
    let here = c.same_station(c.nearest(view.flight.distance).index, sim.current);
    screens.wall(0., x, if here { sim.doors } else { 0. })
}

/// The screen doors in front of the player's train. A note was heard at
/// Chungjeongno, Sillim, Sinsa and an open station of Line 3, not at every
/// station of these two lines and nowhere else.
fn gate(sim: &Simulation, view: &View, screens: &Screens) -> Option<Gate> {
    let c = &*sim.course;
    let d = if view.flying() { view.flight.distance } else { view.eye_distance };
    if sim.phase != Phase::Closing || !screens.beside(d) || !c.same_station(c.nearest(d).index, sim.current) {
        return None;
    }
    let near = if view.flying() {
        let away = across(c, view, screens)? - screens.faces().first()?;
        1. / (1. + away.abs() / 4.)
    } else {
        match view.mode {
            Mode::Cab => 0.1,
            Mode::Passenger => 0.35,
            _ => 0.6,
        }
    };
    Some(Gate { since: sim.stage, note: matches!(&*c.line.code, "K2" | "K3"), near })
}

/// Of the wheels heard in this car.
fn grip(sim: &Simulation, car: usize) -> Grip {
    let Some(rails) = &sim.adhesion else { return Grip { flat: sim.flats, ..Grip::default() } };
    let cars = &rails.cars;
    let motor = (0..cars.len()).filter(|i| cars[*i].motor).min_by_key(|i| i.abs_diff(car));
    Grip {
        motor: motor.map_or(0., |i| cars[i].creep),
        wheels: cars.get(car).map_or(0., |w| w.creep),
        flat: sim.flats,
    }
}
fn lever(sim: &Simulation) -> Option<Lever> {
    let line = &sim.course.line;
    let desk = match handle_layout(&line.code, Some(&line.train.number)) {
        HandleLayout::Twin => Desk::Twin,
        HandleLayout::Single if line.code.starts_with("K5") => Desk::Hollow,
        HandleLayout::Single => Desk::Single,
    };
    let driven = sim.mode == simulation::Mode::Drive && sim.derailment.is_none();
    // The equipment drives by commands, and the handle stays at N meanwhile.
    let notch = if sim.ato { 0 } else { sim.notch };
    driven.then_some(Lever { desk, notch, reverser: sim.reverser as i32 })
}
fn signal(sim: &Simulation) -> Signal {
    let Some(cab) = sim.signals.as_ref().map(|s| &s.cab) else { return Signal::default() };
    // Free road is a speed like any other to the chime.
    Signal { alarm: cab.alarm.is_some(), limit: cab.limit.min(999.), shown: coded(cab.control) }
}
/// Whether the speed comes in steps, one for a block. By ATS it is that of the
/// signal beside the track, and by ATP and CBTC it follows the train ahead
/// kilometre by kilometre.
fn coded(control: Control) -> bool {
    matches!(control, Control::Atc | Control::Ato)
}

/// Announcements are made in the saloons. Beside an open door a little of them
/// comes out: an estimate, 20 dB less at the sill and 26 dB a metre from it.
fn address(sim: &Simulation, view: &View) -> f64 {
    if matches!(view.mode, Mode::Cab | Mode::Passenger | Mode::Window) {
        return 1.;
    }
    if view.mode.flight().is_none() || sim.doors <= 0. {
        return 0.;
    }
    let c = &*sim.course;
    let train = &c.line.train;
    let (d, at) = (view.flight.distance, view.flight.position);
    // Undo the layout sign: the train's right is positive whichever way it runs.
    let x = lateral(c, d, [at.x, at.z]) * c.layout_sign(d);
    let opening = if x < 0. { sim.left() } else { sim.right() };
    let height = at.y - c.frame(d).y;
    if opening <= 0. || x == 0. || height < train.floor {
        return 0.;
    }
    let side = x.abs() - train.width / 2.;
    let up = (height - 3.2).max(0.);
    // Distances ahead of the train centre include the turned trailing car.
    let along = train.all_doors().map(|ahead| (c.shift(sim.position, ahead) - d).abs()).fold(f64::INFINITY, f64::min);
    let leak = 0.1 * opening / (1. + along * along + side * side + up * up);
    if leak < 0.005 { 0. } else { leak }
}

/// 첫 차의 앞머리. 차와 같이 레일의 길이로 잰다.
fn nose(sim: &Simulation) -> f64 {
    sim.course.shift(sim.position, sim.course.half_train)
}

pub fn around(sim: &Simulation, view: &View, fall: Fall, volume: f64, screens: Option<&Screens>) -> Around {
    let c = &*sim.course;
    let on = |weather| if fall.weather == weather { fall.strength() } else { 0. };
    let rain = on(Weather::Rain);
    let base = Around {
        volume,
        snow: on(Weather::Snow),
        grip: grip(sim, view.listener_car()),
        signal: signal(sim),
        gate: screens.and_then(|s| gate(sim, view, s)),
        lever: lever(sim),
        address: address(sim, view),
        bump: sim.bumped.map(|(at, speed)| Bump { at, speed, cars: view.listener_car() }),
        ..Around::default()
    };
    let Some(mode) = view.mode.flight() else {
        let d = view.eye_distance;
        let away = view.mode.outside() || view.mode == Mode::Front;
        let open = !c.tunnel(d) && !covered_cheongdam(c, d);
        return Around {
            away,
            rain: if open { rain } else { 0. },
            roof: f64::from(covered(c, d, 0.)),
            bridge: bridge(c, d),
            sky: f64::from(away && open),
            seated: (view.mode == Mode::Passenger).then_some(view.sitting),
            tunnel: tunnel::tunnel(c, d, nose(sim)),
            ..base
        };
    };
    let flight = &view.flight;
    let (d, at) = (flight.distance, flight.position);
    let track = c.frame(d);
    let up = at.y - track.y;
    let lateral = track.flat((at.z - track.z) * track.dx - (at.x - track.x) * track.dz).abs();
    let st = c.nearest(d);
    let beyond = (d - st.d).abs() - st.half;
    let platform = lateral < 16. && covered(c, d, up);
    // Halls and passages reach some way past the ends of the platforms.
    let hall = if flight.sky { 0.45 * f64::from(platform) } else { ((120. - beyond) / 90.).clamp(0., 1.) };
    let person = &flight.person;
    Around {
        away: true,
        rain: if flight.sky { rain } else { 0. },
        roof: f64::from(platform),
        bridge: bridge(c, sim.position),
        wall: screens.map_or(0., |s| own_wall(sim, view, s)),
        sky: f64::from(flight.sky),
        // The street above a tunnel is not in it.
        tunnel: if flight.sky { Tunnel::default() } else { tunnel::tunnel(c, d, nose(sim)) },
        hall,
        walls: f64::from(!flight.sky),
        pace: if mode == FlightMode::Free && person.grounded { person.speed() } else { 0. },
        wind: match mode {
            FlightMode::Glide => person.speed(),
            // It blows harder further up.
            FlightMode::Drone if flight.sky => 3. + 0.03 * up.max(0.),
            _ => 0.,
        },
        ..base
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drive::fall::USUAL;
    use crate::lines::Journey;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    const RAIN: Fall = Fall { weather: Weather::Rain, amount: USUAL };

    fn ride(key: &str) -> (Simulation, View) {
        ride_from(key, 2, 1.)
    }

    fn ride_from(key: &str, index: usize, dir: f64) -> (Simulation, View) {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks): (Journey, _) = departure(&db, key, index, dir, None, None);
        let course = Arc::new(Course::new(&plan.line, dir, &tracks));
        let view = View::new(&course, Mode::Cab, 1.6);
        (Simulation::new(course, Arc::new(plan), simulation::Mode::Ride).unwrap(), view)
    }

    #[test]
    fn the_handles_are_told_while_somebody_drives() {
        let (mut sim, view) = ride("K5");
        let told = |sim: &Simulation| around(sim, &view, Fall::default(), 0.7, None).lever;
        assert_eq!(told(&sim), None);
        sim.mode = simulation::Mode::Drive;
        // Also at the platform with open doors.
        sim.notch = -7;
        assert_eq!(told(&sim), Some(Lever { desk: Desk::Hollow, notch: -7, reverser: 1 }));
        sim.ato = true;
        assert_eq!(told(&sim).unwrap().notch, 0);
        let (mut sim, view) = ride("Kd");
        sim.mode = simulation::Mode::Drive;
        let desk = around(&sim, &view, Fall::default(), 0.7, None).lever.unwrap().desk;
        let twin = handle_layout("Kd", Some(&sim.course.line.train.number)) == HandleLayout::Twin;
        assert_eq!(desk == Desk::Twin, twin);
    }

    #[test]
    fn announcements_are_heard_in_the_train_and_a_little_at_its_doors() {
        let (mut sim, mut view) = ride("K4");
        let c = sim.course.clone();
        let heard = |sim: &Simulation, view: &View| around(sim, view, Fall::default(), 0.7, None).address;
        for mode in [Mode::Cab, Mode::Passenger, Mode::Window] {
            view.mode = mode;
            assert_eq!(heard(&sim, &view), 1.);
        }
        sim.doors = 1.;
        for mode in [Mode::Exterior, Mode::Front, Mode::Side, Mode::Top, Mode::Scene] {
            view.mode = mode;
            assert_eq!(heard(&sim, &view), 0.);
        }
        // On foot on the right at Byeollae Byeolgaram, then across the train.
        view.mode = Mode::Free;
        let train = &c.line.train;
        assert_eq!((sim.left(), sim.right()), (0., 1.));
        let door = c.shift(c.car(sim.position, 2.), -train.doors[0]);
        let mut at = |sim: &Simulation, across: f64, up: f64| {
            let p = c.place(door, across, up);
            view.flight.distance = door;
            view.flight.position.set(p.x, p.y, p.z);
            heard(sim, &view)
        };
        let half = train.width / 2.;
        let (sill, step, far) = (at(&sim, half, 2.7), at(&sim, half + 1., 2.7), at(&sim, half + 6., 2.7));
        println!("sill {sill:.3}, a metre away {step:.3}, six {far:.3}");
        assert!((0.09..=0.1).contains(&sill) && (0.04..0.06).contains(&step) && far == 0.);
        assert_eq!(at(&sim, -half, 2.7), 0.);
        assert_eq!(at(&sim, -half - 1., 2.7), 0.);
        assert_eq!(at(&sim, half, -1.), 0.);
        assert_eq!(at(&sim, half + 1., 9.), 0.);
        sim.doors = 0.5;
        assert!((at(&sim, half, 2.7) - 0.5 * sill).abs() < 1e-9);
        sim.doors = 0.;
        assert_eq!(at(&sim, half, 2.7), 0.);
    }

    #[test]
    fn announcements_leak_at_the_left_doors_of_both_gimpo_cars() {
        let (sim, mut view) = ride_from("Km", 1, -1.);
        let c = &*sim.course;
        let train = &c.line.train;
        // Gurae towards Yangchon. The doors are nearer the coupled ends.
        assert_eq!((sim.left(), sim.right()), (1., 0.));
        view.mode = Mode::Free;
        for (car, offsets) in [(0., [2.1, -3.9]), (1., [3.9, -2.1])] {
            for ahead in offsets {
                let d = c.shift(c.car(sim.position, car), ahead);
                view.flight.distance = d;
                for (side, expected) in [(-1., 0.1), (1., 0.)] {
                    let p = c.place(d, side * train.width / 2., 2.5);
                    view.flight.position.set(p.x, p.y, p.z);
                    let heard = address(&sim, &view);
                    assert!((heard - expected).abs() < 1e-4, "{car} {ahead} {side} {heard}");
                }
            }
        }
    }

    #[test]
    fn only_speed_codes_are_told_by_a_chime() {
        use crate::scene::wayside_plan::control_at;
        let told = |line, a, b| coded(control_at(line, a, b));
        assert!(told("K3", "320", "321") && told("K7", "720", "721"));
        assert!(!told("Kc", "K120", "K121") && !told("Kd", "K209", "K210") && told("Kd", "K210", "K211") && !told("K1", "140", "141") && !told("K2", "220", "221") && !told("Kn", "1", "2"));
    }

    #[test]
    fn only_the_large_bridges_ring() {
        // The line, and between which stations it crosses the river.
        for (key, from, to) in [("K4", "이촌", "동작"), ("K2", "당산", "합정"), ("K3", "옥수", "압구정"), ("K7", "자양", "청담")] {
            let (sim, _) = ride(key);
            let c = &sim.course;
            let at = |name: &str| c.stations.iter().find(|s| s.stop.name.starts_with(name)).unwrap().d;
            let (a, b) = (at(from).min(at(to)), at(from).max(at(to)));
            let ringing = (0..(b - a) as usize).filter(|i| bridge(c, a + *i as f64) == 1.).count();
            println!("{key} {from}~{to}: {ringing} m of {:.0}", b - a);
            assert!(ringing > 500, "{key} {ringing}");
        }
        // The river is crossed below ground.
        let (sim, _) = ride("K5");
        assert!((0..sim.course.length as usize).all(|d| bridge(&sim.course, d as f64) == 0.));
    }

    #[test]
    fn the_slider_and_the_wheels_are_heard() {
        let (mut sim, mut view) = ride("K4");
        let c = sim.course.clone();
        view.eye_distance = (0..c.length as usize).map(|d| d as f64).find(|d| !c.tunnel(*d)).unwrap();
        let of = |weather, amount| Fall { weather, amount };
        let rain = |sim: &Simulation, amount| around(sim, &view, of(Weather::Rain, amount), 0.7, None).rain;
        assert!(rain(&sim, 0.) == 0. && (rain(&sim, USUAL) - 1.).abs() < 1e-9 && rain(&sim, 100.) > 1.8);
        let snow = |amount| around(&sim, &view, of(Weather::Snow, amount), 0.7, None).snow;
        assert!(snow(0.) == 0. && snow(10.) < 0.9 && (snow(USUAL) - 1.).abs() < 1e-9 && snow(100.) > 1.1);
        assert_eq!(around(&sim, &view, Fall::default(), 0.7, None).grip, Grip::default());
        assert!(around(&sim, &view, Fall::default(), 0.7, None).bump.is_none());
        sim.bumped = Some((12., 4.));
        let bump = around(&sim, &view, Fall::default(), 0.7, None).bump;
        assert_eq!(bump, Some(Bump { at: 12., speed: 4., cars: view.listener_car() }));

        sim.set_fall(of(Weather::Rain, 100.));
        sim.flats = 12.;
        let rails = sim.adhesion.as_mut().unwrap();
        let car = view.listener_car();
        let near = (0..rails.cars.len()).filter(|i| rails.cars[*i].motor).min_by_key(|i| i.abs_diff(car)).unwrap();
        rails.cars[near].creep = 2.;
        rails.cars[car].creep = if near == car { 2. } else { -1. };
        let grip = around(&sim, &view, RAIN, 0.7, None).grip;
        assert_eq!((grip.motor, grip.flat), (2., 12.));
        assert_eq!(grip.wheels, if near == car { 2. } else { -1. });
    }

    /// 굴 어귀의 바람 소리는 첫 차의 앞머리가 어귀를 지날 때 난다. 이촌과 동작 사이의 어귀는 굽은 곳에 있어, 거리로
    /// 더하면 거의 2 m 늦었다.
    #[test]
    fn the_air_gives_way_as_the_nose_passes_a_portal() {
        let (mut sim, view) = ride("K4");
        let c = sim.course.clone();
        let (mut seen, mut slip) = (0, 0_f64);
        for d in 200..c.length as usize - 200 {
            let sides = [d as f64 + 0.5, d as f64 + 1.5];
            if c.tunnel(sides[0]) == c.tunnel(sides[1]) {
                continue;
            }
            seen += 1;
            for at in sides {
                sim.position = c.shift(at, -c.half_train);
                slip = slip.max((at - sim.position - c.half_train).abs());
                assert_eq!(around(&sim, &view, Fall::default(), 0.7, None).tunnel.nose, c.tunnel(at), "{at}");
            }
        }
        println!("{seen} portals, up to {slip:.2} m apart");
        assert!(seen > 5 && slip > 1., "{seen} {slip:.2}");
    }

    #[test]
    fn rain_stays_out_of_tunnels_and_halls() {
        let (sim, mut view) = ride("K4");
        let c = sim.course.clone();
        let mut seen = [0; 2];
        for i in 0..(c.length / 50.) as usize {
            view.eye_distance = i as f64 * 50.;
            let heard = around(&sim, &view, RAIN, 0.7, None);
            assert_eq!(heard.rain > 0., !c.tunnel(view.eye_distance));
            assert_eq!((heard.pace, heard.sky, heard.hall, heard.away), (0., 0., 0., false));
            seen[usize::from(heard.rain > 0.)] += 1;
        }
        assert!(seen.iter().all(|n| *n > 20), "{seen:?}");
        assert_eq!(around(&sim, &view, Fall::default(), 0.7, None).rain, 0.);

        // On foot in the hall of an underground station, then in its street.
        let st = c.stations.iter().find(|s| s.stop.name.starts_with("명동")).unwrap();
        let p = c.frame(st.d);
        view.mode = Mode::Free;
        view.flight.distance = st.d;
        view.flight.position.set(p.x, p.y + 7., p.z);
        view.flight.person.grounded = true;
        let hall = around(&sim, &view, RAIN, 0.7, None);
        assert_eq!((hall.rain, hall.hall, hall.walls, hall.sky), (0., 1., 1., 0.));
        view.flight.sky = true;
        view.flight.position.y = p.y + 20.;
        let street = around(&sim, &view, RAIN, 0.7, None);
        assert_eq!((street.rain, street.roof, street.hall, street.sky), (1., 0., 0., 1.));

        // The train below is loud on its platform, less so upstairs and
        // hardly heard in the street. In the train nothing is in the way.
        assert!((through(&c, &view) - 0.06).abs() < 1e-9);
        view.flight.sky = false;
        view.flight.position.y = p.y + 7.;
        assert!((through(&c, &view) - 0.3).abs() < 1e-9);
        view.flight.position.y = p.y + 2.6;
        assert_eq!(through(&c, &view), 1.);
        view.mode = Mode::Cab;
        assert_eq!(through(&c, &view), 1.);
    }
}

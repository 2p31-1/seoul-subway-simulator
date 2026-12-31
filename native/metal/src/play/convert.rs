//! The same things under the names of both sides.
use seoul_port::{
    drive::fall::Fall,
    game::{self, Action},
    lines::Network,
    scene::{flight::FlightKey, materials::LightMode, world::view::{Mode, Post}},
    seoul::{
        environment::{Preferences, Quality, Weather},
        network::{ROUTES, boardable},
        service,
    },
    session::{By, Station},
};
use seoul_ui::{
    act::Act,
    prefs::{Cab, Prefs},
    sheet::{
        diagram::{Call, Run},
        stations::{self, Place},
    },
    start::catalog::{Catalog, Route, Stop},
    touch::{Fly, Part, trip::View},
};

pub fn view(v: View) -> Mode {
    match v {
        View::Cab => Mode::Cab,
        View::Passenger => Mode::Passenger,
        View::Window => Mode::Window,
        View::Exterior => Mode::Exterior,
        View::Front => Mode::Front,
        View::Drone => Mode::Drone,
        View::Free => Mode::Free,
        View::Glide => Mode::Glide,
        View::Side => Mode::Side,
        View::Top => Mode::Top,
        View::Scene => Mode::Scene,
    }
}
pub fn shown(m: Mode) -> View {
    match m {
        Mode::Cab => View::Cab,
        Mode::Passenger => View::Passenger,
        Mode::Window => View::Window,
        Mode::Exterior => View::Exterior,
        Mode::Front => View::Front,
        Mode::Drone => View::Drone,
        Mode::Free => View::Free,
        Mode::Glide => View::Glide,
        Mode::Side => View::Side,
        Mode::Top => View::Top,
        Mode::Scene => View::Scene,
    }
}

/// Buttons whose whole meaning is an action of the game.
pub fn action(act: Act) -> Option<Action> {
    Some(match act {
        Act::Line => Action::Line,
        Act::Rate => Action::Speed,
        Act::Pause | Act::Menu => Action::Pause,
        Act::Resume => Action::Resume,
        Act::Sound => Action::Sound,
        Act::Hide => Action::Hide,
        Act::Map => Action::Chart,
        Act::PreviousCar => Action::PrevCar,
        Act::NextCar => Action::NextCar,
        Act::Seat => Action::Seat,
        Act::Dispatch => Action::Dispatch,
        Act::Swap => Action::Swap,
        Act::Regen => Action::Regen,
        Act::Reverser(1) => Action::Forward,
        Act::Reverser(0) => Action::DirectionNeutral,
        Act::Reverser(_) => Action::Reverse,
        Act::DoorAuto => Action::DoorAuto,
        Act::Headlight => Action::Headlight,
        Act::Foglight => Action::Foglight,
        Act::CabLamp => Action::CabLamp,
        Act::Wiper => Action::Wiper,
        Act::Door => Action::Door,
        Act::Ato => Action::Ato,
        Act::Neutral => Action::Coast,
        Act::Emergency => Action::Emergency,
        Act::Assist => Action::Assist,
        Act::SwitchPower => Action::SwitchPower,
        Act::SwitchSignal => Action::SwitchSignal,
        Act::Restart => Action::Restart,
        Act::Rewind => Action::Rewind,
        Act::Answer => Action::Answer,
        Act::Skip => Action::Skip,
        Act::Turn => Action::Turn,
        Act::Exit => Action::Exit,
        Act::Help => Action::Help,
        Act::Settings => Action::Settings,
        Act::Full => Action::Full,
        Act::CloseStops => Action::RouteClose,
        _ => return None,
    })
}
/// Buttons of the small controls which the large ones have as well.
pub fn part(part: Part) -> Option<Act> {
    Some(match part {
        Part::Stops => Act::Line,
        Part::Reverser(n) => Act::Reverser(n as i8),
        Part::SwitchPower => Act::SwitchPower,
        Part::SwitchSignal => Act::SwitchSignal,
        Part::Door => Act::Door,
        Part::Ato => Act::Ato,
        Part::PreviousCar => Act::PreviousCar,
        Part::NextCar => Act::NextCar,
        Part::Seat => Act::Seat,
        Part::View(v) => Act::View(v),
        Part::Dispatch => Act::Dispatch,
        Part::SwapMode => Act::Swap,
        Part::AutoDoors => Act::DoorAuto,
        Part::Headlight => Act::Headlight,
        Part::Foglight => Act::Foglight,
        Part::CabLamp => Act::CabLamp,
        Part::Wiper => Act::Wiper,
        Part::Assist => Act::Assist,
        Part::Regen => Act::Regen,
        Part::Pause => Act::Pause,
        Part::Rate => Act::Rate,
        Part::Sound => Act::Sound,
        Part::Map => Act::Map,
        Part::Settings => Act::Settings,
        Part::Help => Act::Help,
        Part::Fullscreen => Act::Full,
        Part::Hold(upright) => Act::Hold(upright),
        Part::HideInstruments | Part::ShowInstruments => Act::Hide,
        Part::Branch(i) => Act::Branch(i as u8),
        Part::Answer => Act::Answer,
        Part::Topic(id) => Act::Topic(id),
        Part::Pace(faster) => Act::Pace(faster),
        Part::ResetCamera | Part::Toggle(_) | Part::TopicPage | Part::Lever | Part::Handle(_) | Part::Fly(_) | Part::Panel => return None,
    })
}
pub fn flight(f: Fly) -> FlightKey {
    match f {
        Fly::Forward => FlightKey::Forward,
        Fly::Back => FlightKey::Back,
        Fly::Left => FlightKey::Left,
        Fly::Right => FlightKey::Right,
        Fly::Up => FlightKey::Up,
        Fly::Down => FlightKey::Down,
        Fly::Crouch => FlightKey::Crouch,
        Fly::Run => FlightKey::Fast,
    }
}

pub fn place(code: String, s: Station) -> Place {
    let by = match s.by {
        By::Same => stations::By::Same,
        By::Local => stations::By::Local,
        By::Next => stations::By::Next,
    };
    Place { index: s.index, name: s.name, code, here: s.here, by }
}
/// How fast a person flies whose `Preferences::flight` is 1, in km/h.
const USUAL: f64 = 10.9 * 3.6;
pub fn preferences(p: &Prefs) -> Preferences {
    let [ballast_3d, detailed_trains] = p.near_detail();
    Preferences {
        muted: p.muted,
        // The slider has steps of a hundredth. 0.74 has to stay 0.74.
        volume: (f64::from(p.volume) * 1000.).round() / 1000.,
        quality: [Quality::Auto, Quality::High, Quality::Medium, Quality::Low].into_iter().find(|q| q.key() == p.quality).unwrap_or_default(),
        shade: p.shade,
        soft_shadows: p.soft_shadows,
        floor_mirror: p.floor_mirror,
        ballast_3d,
        detailed_trains,
        light: match &*p.light {
            "day" => Some(LightMode::Day),
            "dusk" => Some(LightMode::Dusk),
            "night" => Some(LightMode::Night),
            _ => None,
        },
        assist: p.assist,
        shake: p.shake,
        time: p.time.clone(),
        weather: Weather::parse(&p.weather).unwrap_or_default(),
        fall: f64::from(p.fall),
        trains: p.trains,
        radio: p.ordered(),
        radio_volume: f64::from(p.loud().unwrap_or(0.)),
        incidents: p.incidents,
        terrain: p.terrain,
        roads: p.roads,
        cars: p.cars,
        passengers: p.passengers,
        fps: p.fps,
        mouse_look: p.mouse_look,
        lefty: p.lefty,
        pull_power: p.pull_power,
        old_chime: p.old_chime,
        quiet_derail: p.quiet_derail,
        debug: p.debug,
        captions: p.captions,
        wipers: p.wipers,
        flight: f64::from(p.flight_speed) / USUAL,
    }
}
/// Rain or snow of 0 to 100 in words.
pub fn falling(weather: &str, amount: f32) -> String {
    Fall { weather: Weather::parse(weather).unwrap_or_default(), amount: f64::from(amount) }.label()
}
/// The view of the cab, as the settings keep it for the next trip.
pub fn cab(vehicle: String, p: Post) -> Cab {
    Cab { vehicle, at: p.at, shift: p.shift, turn: p.turn, zoom: p.zoom }
}
pub fn post(c: &Cab) -> Post {
    Post { at: c.at, shift: c.shift, turn: c.turn, zoom: c.zoom }
}
/// Settings which the game changes by a key.
pub fn adopt(p: &mut Prefs, from: &game::Game) {
    let q = &from.preferences;
    (p.assist, p.fps, p.debug, p.mouse_look) = (q.assist, q.fps, q.debug, q.mouse_look);
}

pub fn catalog(net: &Network) -> Catalog {
    let routes = net.iter().map(|l| Route {
        code: l.code.clone(),
        name: l.name.clone(),
        title: ROUTES.iter().find(|r| r.0 == l.code).map_or("", |r| r.1).into(),
        color: l.color.clone(),
        operator: l.operator.clone(),
        model: l.model.clone(),
        cars: l.train.count as u32,
        length: l.length,
        home: l.home,
        stops: l
            .stops
            .iter()
            .map(|s| Stop { name: s.name.clone(), en: s.en.clone(), code: s.code.clone(), x: s.x, y: s.y, d: s.d, boardable: boardable(&l.code, &s.name) })
            .collect(),
        path: l.path.iter().map(|p| [p[0], p[1]]).collect(),
    });
    Catalog::new(routes.collect())
}
pub fn run(r: &service::Run) -> Run {
    Run {
        number: r.number.clone(),
        kind: r.type_.clone(),
        corridor: r.key.clone(),
        way: if r.dir > 0. { 1 } else { -1 },
        calls: r.calls.iter().map(|c| Call { stop: c.station as usize, arrive: c.arr, depart: c.dep, other: c.other.clone() }).collect(),
        round: r.next.is_some(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use seoul_port::seoul::environment::environment_key;

    #[test]
    fn changing_either_detail_switch_refreshes_the_scene_without_changing_traffic() {
        let plain = Preferences::default();
        let old = preferences(&Prefs::read("{}"));
        assert_eq!((old.ballast_3d, old.detailed_trains), (plain.ballast_3d, plain.detailed_trains));
        let mut keys = std::collections::HashSet::new();
        for ballast_3d in [false, true] {
            for detailed_trains in [false, true] {
                let value = preferences(&Prefs { ballast_3d: Some(ballast_3d), detailed_trains: Some(detailed_trains), ..Prefs::default() });
                assert_eq!(value, Preferences { ballast_3d, detailed_trains, ..old.clone() });
                // A new key makes Game::apply_settings refresh even a paused scene.
                assert!(keys.insert(environment_key(&value)));
            }
        }
    }

    #[test]
    fn nearby_switches_and_scene_share_the_device_default() {
        use seoul_ui::act::Toggle;

        for quality in [Quality::Auto, Quality::Low, Quality::Medium, Quality::High] {
            let regular = Prefs { quality: quality.key().into(), ..Prefs::default() };
            for ballast_3d in [None, Some(false), Some(true)] {
                for detailed_trains in [None, Some(false), Some(true)] {
                    let p = Prefs { near_detail_off_by_default: true, ballast_3d, detailed_trains, ..regular.clone() };
                    let expected = [ballast_3d.unwrap_or(false), detailed_trains.unwrap_or(false)];
                    assert_eq!([Toggle::Ballast3d, Toggle::DetailedTrains].map(|t| p.on(false).contains(&t)), expected);
                    let scene = preferences(&p);
                    assert_eq!(scene, Preferences { ballast_3d: expected[0], detailed_trains: expected[1], ..preferences(&regular) });
                }
            }
        }
    }

    #[test]
    fn detail_agrees_with_unprofiled_scenes_and_survives_reloading() {
        let mut p = Prefs::default();
        for q in [Quality::Low, Quality::Medium, Quality::Auto, Quality::High] {
            p.quality = q.key().into();
            let scene = preferences(&Prefs::read(&p.write()));
            assert_eq!([scene.ballast_3d, scene.detailed_trains], [q.near_detail(); 2]);
            assert_eq!(q.near_detail(), q != Quality::Low);
        }
        p.detailed_trains = Some(false);
        p.quality = "low".into();
        let a = preferences(&Prefs::read(&p.write()));
        assert!(!a.ballast_3d && !a.detailed_trains);
        p.quality = "medium".into();
        let b = preferences(&Prefs::read(&p.write()));
        assert!(b.ballast_3d && !b.detailed_trains);
        p.detailed_trains = Some(true);
        let c = preferences(&Prefs::read(&p.write()));
        assert!(c.detailed_trains);
        assert_ne!(environment_key(&b), environment_key(&c));
    }
}

//! The eye, the light, the weather and streaming against world.ts and the
//! modules it calls, on fifteen real courses.
use super::view::{Body, Mode, Motion, View};
use crate::course::Course;
use crate::geom::{Vector3, v3};
use crate::scene::derailment::{Surroundings, Wreck};
use crate::scene::wreck_view::{Look, Site, WreckMode, wreck_eye};
use std::sync::Arc;
use crate::scene::person::Terrain;
use crate::scene::solids::Shell;
use crate::scene::derailment::Incident;
use crate::seoul::city::read;
use crate::seoul::network::{Database, departure, seoul_network};
use crate::simulation::Cause;

// The sign of zero makes no difference to the picture.

fn body(c: &Course, cab: Vector3) -> Body {
    let f = &c.line.train;
    let nose = -f.length / 2.;
    // `crewLimits`
    let back = (f.doors[0] - f.door_width / 2. - 0.135).min(nose + if f.code == "K4" { 1.91 } else { 2.21 });
    let last = *f.doors.last().unwrap();
    Body {
        cars: f.count as usize,
        length: f.length,
        width: f.width,
        height: f.height,
        floor: f.floor,
        cab,
        passenger: v3(-0.038, f.floor + 1.48, last + 0.055),
        last_doors: [last, -f.doors[0]],
        reach: [if f.code == "Ke" { -0.35 } else { -0.42 }, (back - cab.z - 0.07).clamp(0., 0.3)],
    }
}

/// The halls of Line 9 reach back over the flights at the rear of the platform.
/// Where the street does not lie over that part, the whole hall would be left out.
#[test]
fn rear_stairs_do_not_lose_the_hall() {
    use super::ground::Grounds;
    use crate::material::Surfaces;
    use crate::scene::clearance::Clearance;
    use crate::scene::land::Surface;
    use crate::scene::seoul_land::SeoulLand;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    crate::seoul::city::set_source_dir(root);
    let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
    let net = seoul_network(&db);
    let (data, ..) = Grounds::load_files().unwrap();
    let line = net.iter().find(|l| l.code == "K9").unwrap();
    let (mut lost, mut seen) = (vec![], 0);
    for dir in [1., -1.] {
        let start = if dir > 0. { 0 } else { line.stops.len() - 1 };
        let (plan, tracks) = departure(&db, &line.code, start, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
        let land = SeoulLand::new(&c, &data, &Arc::new(Clearance::new(&c)));
        let kit = Surfaces::open();
        for st in &c.stations {
            let station = Station::new(&c, &kit, st, &net);
            let Some(up) = &station.upstairs else { continue };
            let hall = &up.hall;
            if hall.rear.is_none() {
                continue;
            }
            let ground = |x: f64, z: f64| land.ground(x, z);
            let [ahead, both] = [hall.ahead_only().climb_with(&c, None, ground), hall.climb_with(&c, None, ground)];
            seen += 1;
            println!("{} {} {dir}: climb {ahead} -> {both}", st.stop.code, st.stop.name);
            if ahead >= 0. && both < 0. {
                lost.push(format!("{} {} {dir}", st.stop.code, st.stop.name));
            }
        }
    }
    assert!(lost.is_empty(), "{seen} halls, lost: {lost:#?}");
    // Without the look of the app no hall reaches back.
    assert!(seen > 0 || crate::material::WEB_LOOK, "no hall reaches back");
}

/// Korail hangs an arrival board over every track. Prints where they are.
#[test]
fn every_korail_platform_has_arrival_boards() {
    use crate::material::Surfaces;
    use crate::scene::board_sizes::HUNG;
    use crate::scene::korean_signs::is_korail;
    use crate::scene::lane_station::on_map;
    use crate::scene::station::Station;
    use crate::scene::way::gap_at;
    use crate::seoul::network::{Database, departure, seoul_network};
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    crate::seoul::city::set_source_dir(root);
    let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
    let net = seoul_network(&db);
    let (mut seen, mut bad) = (std::collections::HashSet::new(), vec![]);
    for line in net.iter() {
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| departure(&db, &line.code, 0, 1., None, None)));
        let Ok((plan, tracks)) = made else { continue };
        let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
        let kit = Surfaces::open();
        // The city sets this one. Incheon has trees of its own.
        kit.set("Seoul foliage", crate::material::Material::standard());
        for st in c.stations.iter().filter(|st| st.outside && is_korail(&c.line, &st.stop.code, true)) {
            if !seen.insert((line.code.clone(), st.stop.code.clone())) {
                continue;
            }
            HUNG.lock().unwrap().clear();
            drop(Station::new(&c, &kit, st, &net));
            // A train beside another line sees the station of that one, under its number.
            let stand = on_map(&c, st);
            let (home, at) = stand.as_ref().map_or((&c, st), |s| (&s.home.course, &s.st));
            let mut hung: Vec<_> = HUNG.lock().unwrap().iter().filter(|h| h.0 == at.stop.code).map(|h| (h.1, h.2)).collect();
            hung.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.total_cmp(&q.1)));
            let layout = st.layout.as_deref().unwrap_or("-");
            let list: Vec<_> = hung.iter().map(|(d, x)| format!("{d:.0}/{x:.1}")).collect();
            println!("{} {} {} {layout}: {} [{}]", line.code, st.stop.code, st.stop.name, hung.len(), list.join(" "));
            // Two of them side by side on an island.
            let pairs = hung.windows(2).filter(|w| (w[0].0 - w[1].0).abs() < 0.1).count();
            // Platforms 1 and 2 of these serve one track each.
            let single = matches!(&*st.stop.code, "122" | "140");
            // And some over the platform of the trains back.
            let gap = gap_at(home, at.d);
            let (out, back): (Vec<&(f64, f64)>, Vec<&(f64, f64)>) = hung.iter().partition(|h| h.1.abs() <= (h.1 - gap).abs());
            // With a third road the platform back lies beyond the road back. What hangs over the
            // island between the two roads out is not one of its boards.
            let beyond = at.siding.as_deref() != Some("beside") || hung.iter().any(|h| h.1 > gap);
            // One road serves both ways at Jipyeong, Cheongnyangni and Kwangwoon University.
            let one_road = gap.abs() < 1.;
            if out.is_empty() || back.is_empty() && !one_road || !beyond || layout == "island" && !single && pairs == 0 {
                let (out, back) = (out.len(), back.len());
                bad.push(format!("{} {} {}: {out} boards out, {back} back, {pairs} pairs", line.code, st.stop.code, st.stop.name));
            }
        }
    }
    assert!(seen.len() > 100, "{} stations", seen.len());
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The name boards of Korail hang at the size of the photographs, and their pictures
/// are not stretched. Prints where they are.
#[test]
fn korail_name_boards_keep_their_size() {
    use crate::material::Surfaces;
    use crate::scene::geometry::FACES;
    use crate::scene::korean_signs::is_korail;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    crate::seoul::city::set_source_dir(root);
    let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
    let net = seoul_network(&db);
    let (mut seen, mut bad) = (0, vec![]);
    for line in net.iter().filter(|l| ["K1", "K4", "Kc", "Kd", "Kf", "Kh"].iter().any(|k| l.code.starts_with(k))) {
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| departure(&db, &line.code, 0, 1., None, None)));
        let Ok((plan, tracks)) = made else { continue };
        let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
        let kit = Surfaces::open();
        kit.set("Seoul foliage", crate::material::Material::standard());
        for st in c.stations.iter().filter(|st| st.outside && is_korail(&c.line, &st.stop.code, true)) {
            FACES.set(Some(vec![]));
            let station = Station::new(&c, &kit, st, &net);
            let faces = FACES.take().unwrap_or_default();
            let labels = &station.labels;
            let keys = [labels.name_for(false), labels.name_for(true), labels.name_inside(false, true), labels.name_inside(true, true)];
            let names: Vec<_> = faces.iter().filter(|f| keys.contains(&f.0)).map(|f| f.1).collect();
            let list: Vec<_> = names.iter().map(|[d, x, y, w, h, _]| format!("{:.1}/{x:.2}/{y:.2} {w:.2}x{h:.2}", d - st.d)).collect();
            println!("{} {} {} {}: {}", line.code, st.stop.code, st.stop.name, st.layout.as_deref().unwrap_or("-"), list.join(", "));
            if names.is_empty() {
                continue;
            }
            // Boards without a picture of their own hung too wide on the branches.
            let Some(plaque) = labels.plaque.as_ref() else {
                bad.extend(names.iter().find(|f| f[3] > 2.6).map(|f| format!("{} {} {}: {:.2} x {:.2}", line.code, st.stop.code, st.stop.name, f[3], f[4])));
                continue;
            };
            seen += 1;
            if let Some(f) = names.iter().find(|[.., w, h, _]| (w / h / (plaque.px / plaque.py) - 1.).abs() > 0.05 || *w > 2.6) {
                bad.push(format!("{} {} {}: {:.2} x {:.2} for {} x {}", line.code, st.stop.code, st.stop.name, f[3], f[4], plaque.px, plaque.py));
            }
        }
    }
    assert!(seen > 100, "{seen} stations");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Shops make some ticket halls longer. The street must still lie over them,
/// or the whole hall is left out. `PLACES=K5,K7` picks lines.
#[test]
#[ignore = "reads the land of every line"]
fn long_halls_stay_under_the_street() {
    use super::ground::Grounds;
    use crate::material::Surfaces;
    use crate::scene::clearance::Clearance;
    use crate::scene::land::Surface;
    use crate::scene::seoul_land::SeoulLand;
    use crate::scene::station::Station;
    use crate::scene::stations::hall_stands::hall_plan;
    use crate::seoul::network::{Database, departure, seoul_network};
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    crate::seoul::city::set_source_dir(root);
    let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
    let net = seoul_network(&db);
    let (data, ..) = Grounds::load_files().unwrap();
    let wanted = std::env::var("PLACES").ok();
    let (mut lost, mut seen) = (vec![], 0);
    for line in net.iter().filter(|l| wanted.as_ref().is_none_or(|w| w.split(',').any(|w| w == l.code))) {
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { line.stops.len() - 1 };
            let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| departure(&db, &line.code, start, dir, None, None)));
            let Ok((plan, tracks)) = made else {
                println!("{} {dir}: no trip from the end", line.code);
                continue;
            };
            let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
            if !c.stations.iter().any(|st| hall_plan(&c.line.code, &st.stop.code).is_some()) {
                continue;
            }
            let land = SeoulLand::new(&c, &data, &Arc::new(Clearance::new(&c)));
            let kit = Surfaces::open();
            for st in &c.stations {
                let Some(plan) = hall_plan(&c.line.code, &st.stop.code) else { continue };
                let name = format!("{} {} {} {dir}", c.line.code, st.stop.code, st.stop.name);
                let station = Station::new(&c, &kit, st, &net);
                let Some(up) = &station.upstairs else {
                    println!("{name}: no hall");
                    continue;
                };
                let hall = &up.hall;
                let ground = |x: f64, z: f64| land.ground(x, z);
                let [short, long] = [Some(17.5), None].map(|free| hall.climb_with(&c, free, ground));
                seen += 1;
                println!("{name}: {:.1} m, climb {short} -> {long}, {plan:?}", hall.z - hall.gate);
                if short >= 0. && long < 0. {
                    lost.push(name);
                }
            }
        }
    }
    assert!(seen > 0 && lost.is_empty(), "{seen} halls, broken: {lost:#?}");
}

/// Nothing but the line.
struct Bare;
impl Terrain for Bare {
    fn ground(&self, _: f64, _: f64) -> f64 {
        f64::NAN
    }
    fn open(&self, _: f64, _: f64) -> bool {
        false
    }
    fn ready(&self, _: f64, _: f64, _: f64) -> bool {
        true
    }
    fn stamp(&self) -> u64 {
        0
    }
    fn shells(&self, _: f64, _: f64, _: f64, _: &mut dyn FnMut(&Shell)) {}
}
impl Surroundings for Bare {
    fn ground(&self, _: f64, _: f64) -> f64 {
        f64::NAN
    }
    fn roof(&self, _: f64, _: f64) -> f64 {
        f64::NEG_INFINITY
    }
}
/// How far a drag, or the arrow keys, turn the eye to the right and up, in
/// radians.
fn turned_by(c: &Course, d: f64, (mode, sitting): (Mode, bool), crash: Option<&Arc<Wreck>>, keys: bool, dx: f64, dy: f64) -> [f64; 2] {
    let sim = Motion { position: d, incident: crash.map(|_| 2.), ..Default::default() };
    let body = body(c, v3(-0.6, c.line.train.floor + 1.5, -c.line.train.length / 2. + 1.4));
    let mut view = View::new(c, mode, 16. / 9.);
    view.switch_to(c, &Bare, &sim, mode);
    if sitting {
        view.passenger_choice(c, &Bare, &sim, &body, 0, true);
    }
    view.wreck = crash.cloned();
    let eye = |view: &mut View| {
        if let Some(flight) = mode.flight() {
            view.flight.update(c, &Bare, flight, d);
        }
        if let Some(wreck) = crash {
            let p = c.place(d + c.half_train, 40., 0.);
            let [turn, tilt] = view.turned();
            let look = Look { turn, tilt, small: 0., place: Some(v3(p.x, p.y, p.z)), angle: 0.6 };
            let from = match mode {
                Mode::Exterior => Some(WreckMode::Exterior),
                Mode::Side => Some(WreckMode::Side),
                Mode::Top => Some(WreckMode::Top),
                Mode::Scene => Some(WreckMode::Scene),
                _ => None,
            };
            view.outlook = from.map(|m| wreck_eye(m, c, wreck, Site { start: d, side: 1., car: 0 }, 2., 0., look, &Bare));
        }
        view.locate(c, &Bare, &body, &sim, false, |_, side| (side, 0.));
        let ahead = view.eye.direction();
        // Straight down the top of the picture tells the heading.
        let flat = if ahead.x.hypot(ahead.z) > 0.35 { ahead } else { *v3(0., 1., 0.).apply_quaternion(view.eye.rotation) };
        (flat, ahead.y.asin())
    };
    let (a, low) = eye(&mut view);
    if keys {
        view.turn_head(-dx * 0.004, -dy * 0.004);
    } else {
        view.swing(dx * 0.004, dy * 0.004);
    }
    let (b, high) = eye(&mut view);
    [(a.x * b.z - a.z * b.x).atan2(a.x * b.x + a.z * b.z), high - low]
}

/// Pictures of two cameras must not be blended, also where they are near each other.
#[test]
fn another_camera_is_another_shot() {
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let (plan, tracks) = departure(&db, "K3", 5, 1., None, None);
    let c = Course::new(&plan.line, plan.dir, &tracks);
    let sim = Motion { position: c.stations[5].d, ..Default::default() };
    let body = body(&c, v3(-0.6, c.line.train.floor + 1.5, -c.line.train.length / 2. + 1.4));
    let mut view = View::new(&c, Mode::Cab, 1.6);
    let mut last = view.shot();
    for mode in [Mode::Front, Mode::Passenger, Mode::Window, Mode::Exterior, Mode::Drone, Mode::Free, Mode::Cab] {
        view.switch_to(&c, &Bare, &sim, mode);
        assert_ne!(view.shot(), last, "{mode:?}");
        last = view.shot();
        view.turn_head(0.2, 0.1);
        assert_eq!(view.shot(), last, "{mode:?}: only turned");
    }
    view.focus_dispatch(&c);
    assert_ne!(view.shot(), last);
    view.switch_to(&c, &Bare, &sim, Mode::Passenger);
    last = view.shot();
    view.passenger_choice(&c, &Bare, &sim, &body, 0, true);
    assert_ne!(view.shot(), last);
    // Somebody takes off.
    view.switch_to(&c, &Bare, &sim, Mode::Free);
    last = view.shot();
    view.mode = Mode::Glide;
    assert_eq!(view.shot(), last);
}

/// A finger stays on what it touches in the middle, on every screen and also
/// zoomed in: what lies a tenth of the width beside the middle comes there.
#[test]
fn a_finger_moves_the_view_as_far_as_itself() {
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let (plan, tracks) = departure(&db, "K3", 5, 1., None, None);
    let c = Course::new(&plan.line, plan.dir, &tracks);
    for (width, height) in [(393., 852.), (852., 393.), (320., 568.), (1133., 744.), (820., 1180.)] {
        for (mode, zoom) in [Mode::Cab, Mode::Front, Mode::Passenger, Mode::Window, Mode::Free, Mode::Glide].into_iter().flat_map(|m| [(m, 0.), (m, -900.), (m, 500.)]) {
            let sim = Motion { position: c.stations[5].d, ..Default::default() };
            let body = body(&c, v3(-0.6, c.line.train.floor + 1.5, -c.line.train.length / 2. + 1.4));
            let mut view = View::new(&c, mode, width / height);
            view.switch_to(&c, &Bare, &sim, mode);
            view.zoom(&c, zoom);
            let mut see = |view: &mut View| {
                if let Some(flight) = mode.flight() {
                    view.flight.update(&c, &Bare, flight, sim.position);
                }
                view.locate(&c, &Bare, &body, &sim, false, |_, side| (side, 0.));
                view.eye
            };
            see(&mut view);
            // Level, where the way to the side is that of the heading.
            let tilt = view.eye.direction().y.asin();
            view.swing(0., tilt);
            let before = see(&mut view);
            // Small steps as the fingers make them, and one large.
            for steps in [1, 40] {
                let mut view = view.clone();
                let points = 0.1 * width;
                for _ in 0..steps {
                    let by = view.per_point(height) * points / f64::from(steps);
                    view.swing(by, 0.);
                }
                let after = see(&mut view);
                let (a, b) = (before.direction(), after.direction());
                let turned = (a.x * b.z - a.z * b.x).atan2(a.x * b.x + a.z * b.z);
                // Half the width is seen under this tangent.
                let half = (before.fov.to_radians() / 2.).tan() * width / height;
                let wanted = 0.2 * half;
                assert!((turned / wanted - 1.).abs() < 0.01, "{mode:?} {width}x{height} zoom {zoom}: {turned} {wanted}");
            }
        }
    }
}

#[test]
fn a_drag_and_the_arrows_turn_every_view_the_same_way() {
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let (mut bad, mut signs, mut places) = (vec![], vec![], 0);
    for route in ["K1", "K3", "K4", "K7"] {
        let stops = net.iter().find(|l| l.code == route).unwrap().stops.len();
        for dir in [1., -1.] {
            let (plan, tracks) = departure(&db, route, if dir == 1. { 0 } else { stops - 1 }, dir, None, None);
            let c = Course::new(&plan.line, plan.dir, &tracks);
            for closed in [false, true] {
                let clear = |d: &f64| {
                    let front = d + c.half_train;
                    (-4..=4).all(|k| c.tunnel(front + f64::from(k) * 40.) == closed) && (c.nearest(front).d - front).abs() > 260.
                };
                let Some(d) = (10..).map(|k| f64::from(k) * 40.).take_while(|d| *d < c.length - 600.).find(clear) else { continue };
                places += 1;
                signs.push(c.layout_sign(d + c.half_train));
                let crash = Incident { cause: Cause::Overspeed, speed: 90., position: d, side: 1., car: 0 };
                let wreck = Arc::new(Wreck::new(&c, &crash, &Bare));
                let usual = [Mode::Free, Mode::Glide, Mode::Drone, Mode::Cab, Mode::Front, Mode::Passenger, Mode::Window, Mode::Exterior];
                let after = [Mode::Exterior, Mode::Side, Mode::Top, Mode::Scene];
                let views = usual.map(|m| (m, false, None)).into_iter().chain([(Mode::Passenger, true, None)]);
                let views = views.chain(after.map(|m| (m, false, Some(&wreck))));
                for ((mode, sitting, crash), keys) in views.flat_map(|v| [(v, false), (v, true)]) {
                    let by = |dx, dy| turned_by(&c, d, (mode, sitting), crash, keys, dx, dy);
                    let name = format!("{route} {dir} {mode:?} tunnel {closed} sitting {sitting} wreck {} keys {keys}", crash.is_some());
                    let across = [by(30., 0.)[0], -by(-30., 0.)[0]];
                    if across.iter().any(|v| *v < -1e-9) || across[0] + across[1] < 1e-3 {
                        bad.push(format!("{name}: to the side {across:?}"));
                    }
                    // From above only the height changes.
                    let down = [by(0., 20.)[1], -by(0., -20.)[1]];
                    if mode != Mode::Top && (down.iter().any(|v| *v > 1e-9) || down[0] + down[1] > -1e-3) {
                        bad.push(format!("{name}: down {down:?}"));
                    }
                }
            }
        }
    }
    assert!(places >= 8 && signs.contains(&1.) && signs.contains(&-1.), "{places} {signs:?}");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 탈선으로 쓰러진 울타리는 그 장면에서만 쓰러져 있다. 되돌리지 않고 새로 출발하면 줄기의 울타리도 다시 서 있다.
#[test]
fn a_new_scene_begins_with_its_fences_up() {
    use super::RailWorld;
    use super::stage::Stage;
    use crate::scene::way::{Gap, flatten, standing};
    use crate::simulation::{self, Simulation};
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let ride = || {
        let (plan, tracks) = departure(&db, "K1D", 0, 1., None, None);
        let course = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
        Simulation::new(course, Arc::new(plan), simulation::Mode::Drive).unwrap_or_else(|_| panic!("terminal"))
    };
    let (before, next) = (ride(), ride());
    let c = &before.course;
    let on = c.track.trunks.iter().find(|on| next.course.track.trunks.iter().any(|o| Arc::ptr_eq(&o.course, &on.course))).expect("함께 쓰는 줄기");
    let d = (0..).map(|i| f64::from(i) * 100.).take_while(|d| *d < c.length).find(|d| on.weight(*d) == 1. && on.weight(d + 20.) == 1.).unwrap();
    let (from, to) = (on.at(d), on.at(d + 20.));
    let whole = || [1., -1.].into_iter().all(|side| standing(&on.course, side, from, to) == [(from, to)]);
    let gap = Gap { side: 1., a: d, z: d + 20. };
    flatten(c, vec![gap]);
    assert!(!whole());
    let mut stage = Stage::default();
    let mut world = RailWorld::open(&next, &net, Mode::Cab, 16. / 9., &mut stage).unwrap();
    assert!(whole(), "앞 장면에서 쓰러진 울타리가 남았다");
    // 같은 장면에서는 되돌릴 때까지 쓰러져 있다.
    world.run_down(vec![gap]);
    assert!(!whole());
    world.run_down(vec![]);
    assert!(whole());
}

/// 눈의 거리와 바깥 시점은 굽은 곳에서도 차를 따른다. 거리로 더하면 3호선에서 8 m까지 뒤로 처져, 굴의 등이 눈앞에서
/// 어두워지고 바깥 시점은 첫 차 안에 들어갔다.
#[test]
fn the_eye_keeps_to_the_train_in_bends() {
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let stops = db.route("K3").stops.len();
    for dir in [1., -1.] {
        let (plan, tracks) = departure(&db, "K3", if dir == 1. { 0 } else { stops - 1 }, dir, None, None);
        let c = Course::new(&plan.line, dir, &tracks);
        let body = body(&c, v3(-0.6, c.line.train.floor + 1.5, -c.line.train.length / 2. + 1.4));
        let mut slip = 0_f64;
        for (mode, car) in [(Mode::Cab, 0), (Mode::Front, 0), (Mode::Passenger, 0), (Mode::Passenger, 7), (Mode::Exterior, 0)] {
            let mut view = View::new(&c, mode, 16. / 9.);
            view.switch_to(&c, &Bare, &Motion::default(), mode);
            view.car = car;
            for k in 0..((c.length - 200.) / 20.) as usize {
                let sim = Motion { position: 20. * k as f64, ..Motion::default() };
                view.locate(&c, &Bare, &body, &sim, false, |_, side| (side, 0.));
                slip = slip.max((c.shift(sim.position, c.half_train) - sim.position - c.half_train).abs());
                let eye = view.eye.position;
                let name = format!("{dir:+} {mode:?} {car} {}", sim.position);
                if mode == Mode::Exterior {
                    let first = c.coach(c.car(sim.position, 0.));
                    let ahead = (eye.x - first.x) * first.dx + (eye.z - first.z) * first.dz - body.length / 2.;
                    assert!((3. ..6.).contains(&ahead), "{name}: {ahead:.2} m ahead of the nose");
                } else {
                    let p = c.frame(view.eye_distance);
                    let off = (eye.x - p.x) * p.dx + (eye.z - p.z) * p.dz;
                    assert!(off.abs() < 0.2, "{name}: {off:.2} m");
                }
            }
        }
        // 거리로 더했으면 어긋났을 만큼 굽은 곳을 지났다.
        assert!(slip > 1., "{dir:+}: {slip:.2} m");
    }
}

/// 거리가 곧 레일의 길이인 선형에서는 거리로 더한 값 그대로다.
#[test]
fn the_eye_is_where_it_was_where_distances_are_lengths() {
    use crate::scene::exterior::exterior;
    use crate::seoul::network::make_departure;
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let (plan, tracks) = make_departure(&db, "K3", 0, 1., None, None, false);
    let c = Course::new(&plan.line, 1., &tracks);
    assert!(!c.has_run());
    let body = body(&c, v3(-0.6, c.line.train.floor + 1.5, -c.line.train.length / 2. + 1.4));
    let mut view = View::new(&c, Mode::Cab, 16. / 9.);
    for k in 0..((c.length - 200.) / 100.) as usize {
        let sim = Motion { position: 100. * k as f64, ..Motion::default() };
        let front = sim.position + c.half_train;
        for (mode, want) in [
            (Mode::Cab, front - 0.5 * body.length - body.cab.z),
            (Mode::Exterior, exterior(&c, front, c.stations[0].side, 0., 0., 0.).d),
        ] {
            view.switch_to(&c, &Bare, &sim, mode);
            view.locate(&c, &Bare, &body, &sim, false, |_, side| (side, 0.));
            assert!((view.eye_distance - want).abs() < 1e-9, "{mode:?} {}: {} {want}", sim.position, view.eye_distance);
        }
    }
}

/// 앞유리의 비는 유리가 굴에 드는 자리에서 그친다.
#[test]
fn the_rain_leaves_the_glass_at_the_portal() {
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let stops = db.route("K4").stops.len();
    let (mut seen, mut wet, mut slip) = (0, 0, 0_f64);
    for dir in [1., -1.] {
        let (plan, tracks) = departure(&db, "K4", if dir == 1. { 0 } else { stops - 1 }, dir, None, None);
        let c = Course::new(&plan.line, dir, &tracks);
        for d in 200..c.length as usize - 200 {
            let sides = [d as f64 + 0.5, d as f64 + 1.5];
            if c.tunnel(sides[0]) == c.tunnel(sides[1]) {
                continue;
            }
            seen += 1;
            for at in sides {
                let position = c.shift(at, -c.half_train);
                slip = slip.max((at - position - c.half_train).abs());
                let open = super::glass_in_the_open(&c, position);
                // 역의 지붕이나 다리의 밑은 굴 밖에서도 마르다.
                assert!(!(open && c.tunnel(at)), "{dir:+} {at}");
                wet += usize::from(open);
            }
        }
    }
    assert!(seen > 10 && wet > 5 && slip > 1., "{seen} {wet} {slip:.2}");
}

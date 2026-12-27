use super::*;
use crate::scene::person::Terrain;
use crate::scene::solids::Shell;
use crate::course::Course;
use crate::scene::world::view::{Body, Mode, Motion, Post, View};
use crate::seoul::city::read;
use crate::seoul::network::{Database, departure};
use crate::material::Surfaces;
use crate::seoul::network::ROUTES;
use crate::train::fleet::{LINE_ONE_CARS, TrainSpec, get_train_spec};
use crate::train::index::{Role, make_train, saloon};
use crate::scene::world::player::{body, cab_plan, distant_canvases, passages, plan};
use crate::train::printing::RunLabels;

/// The floors of the first, a middle and the last car, and where people get on them.
fn floors(code: &str) -> (TrainSpec, [Plan; 3], [P; 3]) {
    let spec = get_train_spec(code, None);
    let kit = Surfaces::open();
    let canvases = distant_canvases(code, &spec, "", "", &[], &RunLabels::default());
    let train = make_train(&kit, "test", code, spec.clone(), &canvases, true);
    let b = body(&spec, train.cab, train.passenger);
    let plans = [Role::Lead, Role::Coach, Role::Rear].map(|role| plan(&saloon(&spec, role, &train.coatings), &spec, role, &b));
    let from = [0, 0, b.cars - 1].map(|car| b.standing(car)).map(|p| [p.x, p.z]);
    (spec.clone(), plans, from)
}

/// The most westerly to the most easterly place anybody can walk to from
/// `from`, trying every way as a person with the keys would.
fn reach(plan: &Plan) -> [f64; 2] {
    let z = (0..plan.free.len()).filter(|i| plan.free[*i]).map(|i| plan.middle(i)[1]);
    z.fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], z| [a.min(z), b.max(z)])
}

#[test]
fn every_train_can_be_walked_from_end_to_end() {
    let mut bad = vec![];
    let mut codes: Vec<&str> = ROUTES.iter().map(|r| r.0).collect();
    codes.dedup_by_key(|c| get_train_spec(c, None).code);
    codes.push("KeX");
    for code in codes {
        let (spec, plans, from) = floors(code);
        let half = spec.length / 2.;
        let roles = if spec.count > 1. { 3 } else { 1 };
        for (((role, plan), from), open) in ["앞", "가운데", "뒤"].into_iter().zip(&plans).zip(from).zip([Role::Lead, Role::Coach, Role::Rear].map(|r| passages(&spec, r))).take(roles) {
            let [a, b] = reach(plan);
            let share = plan.area() / (spec.width * spec.length);
            let mut seats = 0;
            let mut z = -half;
            while z < half {
                seats += usize::from(plan.seat([0., z], &[]).is_some());
                z += 0.5;
            }
            // Two thirds of the last car of the airport express are for luggage.
            let least = if code == "KeX" && role == "뒤" { 0.05 } else { 0.12 };
            // Straight on with the key held down.
            let start = plan.stand(from);
            let mut ends = [0.; 2];
            for (end, way) in ends.iter_mut().zip([-1., 1.]) {
                let mut at = start;
                for _ in 0..4000 {
                    at = plan.step(at, [0., way * 0.0225], &[]);
                }
                *end = at[1];
            }
            eprintln!("{code:4} {role} {a:6.2}..{b:6.2} of {half:.2}, {:.0} % free, walked {:.2}..{:.2}, seats near {seats}", share * 100., ends[0], ends[1]);
            for (k, way) in [(0, -1.), (1, 1.)] {
                let arrived = ends[k] * way >= half;
                if open[k] != arrived || !(least..0.75).contains(&share) || seats == 0 {
                    bad.push(format!("{code} {role} {way}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Every kind of train, by a route it runs on.
fn kinds() -> Vec<(&'static str, Option<&'static str>)> {
    let mut seen = std::collections::HashSet::new();
    let codes = ROUTES.iter().map(|r| (r.0, None)).chain([("KeX", None), ("K5", Some("5001"))]);
    let all = codes.chain(LINE_ONE_CARS.map(|n| ("K1", Some(n))));
    all.filter(|(c, n)| {
        let s = get_train_spec(c, *n);
        seen.insert((s.code.clone(), s.number.clone()))
    })
    .collect()
}
/// The cab of one kind of train: its model, measures and floor.
fn cab_of(code: &str, number: Option<&str>) -> (Model, TrainSpec, Body, Option<Plan>) {
    let spec = get_train_spec(code, number);
    let kit = Surfaces::open();
    let canvases = distant_canvases(code, &spec, "", "", &[], &RunLabels::default());
    let train = make_train(&kit, "test", code, spec.clone(), &canvases, true);
    let b = body(&spec, train.cab, train.passenger);
    let model = saloon(&spec, Role::Lead, &train.coatings);
    let plan = cab_plan(&model, &spec, &b);
    (model, spec, b, plan)
}
struct Level;
impl Terrain for Level {
    fn ground(&self, _: f64, _: f64) -> f64 {
        0.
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
/// In the cab of every train somebody gets up, goes round along the walls and
/// sits down again, and never leaves the cab or puts the eye into something.
#[test]
fn every_cab_can_be_walked_about_in() {
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let (trip, tracks) = departure(&db, "K3", 5, 1., None, None);
    let c = Course::new(&trip.line, trip.dir, &tracks);
    let mut bad = vec![];
    for (code, number) in kinds() {
        let (model, spec, b, plan) = cab_of(code, number);
        let code = &*format!("{code} {}", spec.number);
        let nose = -spec.length / 2.;
        // What stands between the floor and above the eye.
        let sight = Plan::empty([spec.width, spec.length], [false; 2]);
        let solid = sight.clone().solid(&model, [spec.floor + LOW, spec.floor + UPRIGHT + BROW], spec.floor, nose + 4.);
        if std::env::var("CAB_PLANS").is_ok() {
            let back = if crate::train::automated::open_end(&spec.code) { 3.2 } else { crate::train::crew_window::crew_limits(&spec).cab_back - nose };
            for girth in [0.05, 0.08, 0.11, 0.14, 0.17] {
                let p = Plan::cab_for(&model, [spec.width, spec.length], spec.floor, back + nose, [b.cab.x, b.cab.z], girth);
                eprint!("{code}: 반폭 {girth} {:.2} m²; ", p.map_or(0., |p| p.area()));
            }
            print(plan.as_ref(), &sight, &solid, code, nose, back, &b);
        }
        let Some(plan) = plan else {
            bad.push(format!("{code}: 설 자리가 없음"));
            continue;
        };
        let mut view = View::new(&c, Mode::Cab, 1.6);
        let sim = Motion { position: c.stations[5].d, ..Default::default() };
        view.switch_to(&c, &Level, &sim, Mode::Cab);
        view.swing(0.4, 0.1);
        let seat = view.post();
        let (mut area, mut last) = ([f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY], None::<P>);
        // Along the walls, by always turning a little to the side.
        for i in 0..4000 {
            let a = f64::from(i) * 0.0117 + f64::from(i / 400) * 1.7;
            view.pace(&plan, &[], &b, [a.cos() * 0.0225, a.sin() * 0.0225]);
            let at = view.post().at.unwrap();
            if !plan.free(at) || last.is_some_and(|l| (l[0] - at[0]).hypot(l[1] - at[1]) > 0.03) {
                bad.push(format!("{code}: {at:?}에 섬"));
                break;
            }
            // A hand's width around the eye is empty.
            let near = (-3_i32..=3).flat_map(|x| (-3_i32..=3).map(move |z| (x, z))).filter(|(x, z)| x * x + z * z <= 9).map(|(x, z)| [f64::from(x) * CELL, f64::from(z) * CELL]);
            if near.into_iter().any(|[x, z]| sight.at([at[0] + x, at[1] + z]).is_some_and(|i| solid[i])) {
                bad.push(format!("{code}: 눈이 {at:?}에서 물건에 닿음"));
                break;
            }
            area = [area[0].min(at[0]), area[1].max(at[0]), area[2].min(at[1] - nose), area[3].max(at[1] - nose)];
            last = Some(at);
        }
        let up = plan.stand([b.cab.x, b.cab.z]);
        eprintln!(
            "{code:10} {:.2} m², x {:.2}..{:.2}, 앞에서 {:.2}..{:.2}, 의자 {:.2} {:.2}에서 {:.2} m",
            plan.area(), area[0], area[1], area[2], area[3], b.cab.x, b.cab.z - nose, (up[0] - b.cab.x).hypot(up[1] - b.cab.z)
        );
        if area[1] - area[0] < 0.5 && area[3] - area[2] < 0.5 {
            bad.push(format!("{code}: 걸을 곳이 좁음 {area:?}"));
        }
        // What was kept is found again, but not a place in the wall.
        let left = view.post();
        view.take_post(Some(&plan), &b, left);
        assert_eq!(view.post(), left, "{code}");
        view.take_post(Some(&plan), &b, Post { at: Some([spec.width / 2., nose]), ..left });
        assert_eq!(view.post(), Post::default(), "{code}");
        view.take_post(Some(&plan), &b, left);
        view.sit_down(&b);
        assert_eq!(view.post(), seat, "{code}");
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
/// The floor as letters, for a look at it: `X` is a thing, `.` where one
/// may walk.
fn print(plan: Option<&Plan>, sight: &Plan, solid: &[bool], code: &str, nose: f64, back: f64, b: &Body) {
    let mut text = format!("\n{code}, 뒷벽 {back:.2}\n");
    let mut z = nose + 0.4;
    while z < nose + 3.3 {
        let row = (0..sight.size[0] / 2).map(|k| {
            let x = (k as f64 + 0.5) * 2. * CELL - sight.half[0];
            let thing = [0., CELL].iter().any(|d| [0., CELL, 2. * CELL].iter().any(|e| sight.at([x + d, z + e]).is_some_and(|i| solid[i])));
            match () {
                () if (x - b.cab.x).abs() < 0.026 && (z - b.cab.z).abs() < 0.04 => '@',
                () if thing => 'X',
                () if plan.is_some_and(|p| p.free([x, z])) => '.',
                () => ' ',
            }
        });
        text += &format!("{:.2} {}|\n", z - nose, row.collect::<String>());
        z += 0.075;
    }
    eprint!("{text}");
}

/// The view of the cab is found as it was left, whatever was looked at
/// meanwhile, and choosing it again puts it back.
#[test]
fn the_cab_is_found_as_it_was_left() {
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let (trip, tracks) = departure(&db, "K3", 5, 1., None, None);
    let c = Course::new(&trip.line, trip.dir, &tracks);
    let (_, _, b, plan) = cab_of("K3", None);
    let plan = plan.unwrap();
    let sim = Motion { position: c.stations[5].d, ..Default::default() };
    let mut view = View::new(&c, Mode::Cab, 1.6);
    view.switch_to(&c, &Level, &sim, Mode::Cab);
    let see = |view: &mut View| {
        view.locate(&c, &Level, &b, &sim, false, |_, side| (side, 0.));
        view.eye
    };
    let first = see(&mut view);
    for walks in [false, true] {
        if walks {
            for _ in 0..20 {
                view.pace(&plan, &[], &b, [0.02, 0.]);
            }
        } else {
            view.move_cab(&b, -0.2);
        }
        view.swing(0.7, 0.2);
        view.zoom(&c, -300.);
        view.settle_down(1.);
        let (left, eye) = (view.post(), see(&mut view));
        for mode in [Mode::Passenger, Mode::Window, Mode::Exterior, Mode::Front, Mode::Drone, Mode::Free, Mode::Glide, Mode::Side, Mode::Top] {
            view.switch_to(&c, &Level, &sim, mode);
            view.swing(0.3, 0.1);
            view.zoom(&c, 200.);
            assert_eq!(view.post(), left, "{mode:?}");
        }
        view.switch_to(&c, &Level, &sim, Mode::Cab);
        view.focus_dispatch(&c);
        assert_eq!(view.post(), left);
        view.switch_to(&c, &Level, &sim, Mode::Cab);
        let back = see(&mut view);
        assert_eq!((back.position, back.rotation, back.fov), (eye.position, eye.rotation, eye.fov));
        // Again: it goes there without a jump, and ends as at first.
        assert!(view.sit_anew(&b));
        assert!(see(&mut view).position.distance_to_squared(eye.position) < 1e-12);
        view.settle_down(0.1);
        let half = see(&mut view);
        let far = |a: Vector3, b: Vector3| a.distance_to_squared(b).sqrt();
        let (way, done) = (far(eye.position, first.position), far(eye.position, half.position));
        assert!((0.4..0.6).contains(&(done / way)), "{done} of {way}");
        view.settle_down(0.2);
        let end = see(&mut view);
        assert_eq!((end.position, end.rotation, end.fov), (first.position, first.rotation, first.fov));
        assert_eq!(view.post(), Post::default());
    }
}

/// However wide the picture, its corners do not reach the wall somebody
/// stands at in the cab.
#[test]
fn a_wide_picture_stays_in_front_of_the_wall() {
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let (trip, tracks) = departure(&db, "K3", 5, 1., None, None);
    let c = Course::new(&trip.line, trip.dir, &tracks);
    let (_, _, b, plan) = cab_of("K3", None);
    let sim = Motion { position: c.stations[5].d, ..Default::default() };
    for aspect in [0.46, 1.6, 2.17, 3.6] {
        let mut view = View::new(&c, Mode::Cab, aspect);
        view.switch_to(&c, &Level, &sim, Mode::Cab);
        for amount in [0., -9999., 9999.] {
            view.zoom(&c, amount);
            view.sit_down(&b);
            view.settle_down(1.);
            view.locate(&c, &Level, &b, &sim, false, |_, side| (side, 0.));
            assert_eq!(view.eye.near, 0.035);
            view.pace(plan.as_ref().unwrap(), &[], &b, [0.02, 0.]);
            view.settle_down(1.);
            view.locate(&c, &Level, &b, &sim, false, |_, side| (side, 0.));
            // From the middle of the picture to its corner, on the plane
            // where it begins.
            let e = view.eye.projection().elements;
            let far = 1_f64.hypot((1. / e[0]).hypot(1. / e[5])) * view.eye.near;
            assert!(far < BERTH + 1e-9 && view.eye.near > 0.009, "{aspect} {amount}: {far} {}", view.eye.near);
        }
    }
}

#[test]
fn steps_slide_along_seats_and_leave_people_room() {
    let (spec, [_, plan, _], [_, from, _]) = floors("K3");
    let mut at = plan.stand(from);
    let mut last = at;
    // Whatever way the keys push, the body stays where there is room.
    for i in 0..6000 {
        let a = f64::from(i / 40) * 2.399;
        at = plan.step(at, [a.cos() * 0.0225, a.sin() * 0.0225], &[]);
        assert!(plan.free(at) || at[1].abs() >= spec.length / 2., "{at:?}");
        assert!((at[0] - last[0]).hypot(at[1] - last[1]) < 0.03);
        last = at;
        if at[1].abs() > spec.length / 2. - 0.3 {
            at = plan.stand(from);
            last = at;
        }
    }
    let start = plan.stand(from);
    let other = [start[0], start[1] - 1.];
    let mut at = start;
    for _ in 0..200 {
        at = plan.step(at, [0., -0.0225], &[other]);
        assert!((at[0] - other[0]).hypot(at[1] - other[1]) >= ELBOW - 1e-9);
    }
    // Nobody is trapped by a rider who turns up too close.
    let free = plan.step(start, [0., 0.02], &[[start[0], start[1] - 0.1]]);
    assert!(free != start);
}

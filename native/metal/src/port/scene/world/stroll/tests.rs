use super::*;
use crate::material::Surfaces;
use crate::seoul::network::ROUTES;
use crate::train::fleet::{TrainSpec, get_train_spec};
use crate::train::index::{Role, make_train, saloon};
use crate::scene::world::player::{body, distant_canvases, passages, plan};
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

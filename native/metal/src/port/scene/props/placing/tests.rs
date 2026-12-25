use super::super::street_kr::{Street, mesh};
use super::*;
use crate::geom::Matrix4;
use crate::scene::road_network::Road;
use crate::scene::materials::LightMode;
use crate::scene::seoul_landmarks::pavement;
use crate::scene::shop_map::ShopKind;
use crate::scene::shopfronts::Front;
use crate::scene::storefronts::testing::{Ground, batch};
use crate::scene::street_walkers::Side;

fn exit(name: &str) -> Vector3 {
    let e = entrances().find(|e| e.station == name).unwrap();
    v3(e.x, 10., e.z)
}

#[test]
fn only_the_chosen_stations_are_dressed() {
    for s in listed() {
        assert!(covered(exit(s.station)), "{}", s.station);
    }
    assert!(!covered(v3(0., 0., 0.)));
}

#[test]
fn heaps_leave_the_tactile_strip_and_the_road_free() {
    let start = exit("용산");
    let mut heaps = 0;
    for i in 0..60 {
        let at = |t: f64, q: f64, y: f64| v3(start.x + q, start.y + y, start.z + i as f64 * 3.7 + t);
        for (open, sign) in [(true, 1.), (true, -1.), (false, 1.)] {
            let b = batch();
            let edge = sign * 6.;
            along(&b, &Side {
                at: &at, footpath: false, edge, sign, side: 2.56, from: 0., to: 30., width: if i % 6 == 5 { 12. } else { 10. }, yaw: 0.,
                lamp_at: 15., crossing_at: f64::INFINITY, blocked: &|_, _| false, clear: &|_, _| open,
            });
            let m = b.finish();
            // Lids lie behind the strip and have a test of their own.
            let lids = points(&m).iter().filter(|p| (p.x - start.x) * sign - 6. >= 1.75).count();
            let heap = lids < points(&m).len();
            // Main streets have lids in the pavement too, but no refuse.
            assert!(open || m.draws.is_empty());
            assert!(i % 6 != 5 || !heap);
            heaps += usize::from(heap);
            for d in &m.draws {
                let crate::model::Shape::Standard(shape) = &d.shape else { panic!() };
                for (i, v) in d.instances.iter().flat_map(|i| shape.vertices.iter().map(move |v| (i, v))) {
                    let axis = |k: usize| (0..3).map(|c| f64::from(i.columns[c][k]) * f64::from(v.position[c])).sum::<f64>() + f64::from(i.columns[3][k]);
                    let q = (axis(0) - start.x) * sign - 6.;
                    assert!(q > 0.1 && q < 1.475 || (1.75..2.66).contains(&q), "{q}");
                    assert!(axis(1) > start.y + PAVING_FLOOR);
                }
            }
        }
    }
    assert!((5..60).contains(&heaps), "{heaps}");
}
const PAVING_FLOOR: f64 = 0.12;

/// Every vertex as distances along the wall, up and out of it, with the
/// lettering faces, for one shop.
fn dressed(s: &Front, wall: &Wall<'_>, road: f64) -> Option<(Vec<[f64; 3]>, Vec<[f64; 5]>, bool)> {
    let mut b = batch();
    let (sin, cos) = js::sin_cos(s.angle);
    let local = move |x: f64, z: f64| [cos * x + sin * z, cos * z - sin * x];
    let (x0, z0) = (s.x, s.z);
    b.streets = Some(std::sync::Arc::new(move |x, z, _| local(x - x0, z - z0)[1] > road));
    let mut faces = vec![];
    let done = front(&b, s, wall, &mut vec![], &mut |u, v, y, w, h, _, _| faces.push([u, v, y, w, h]))?;
    let mut out = vec![];
    for d in &b.finish().draws {
        let crate::model::Shape::Standard(shape) = &d.shape else { panic!() };
        for (i, v) in d.instances.iter().flat_map(|i| shape.vertices.iter().map(move |v| (i, v))) {
            let axis = |k: usize| (0..3).map(|c| f64::from(i.columns[c][k]) * f64::from(v.position[c])).sum::<f64>() + f64::from(i.columns[3][k]);
            let [u, q] = local(axis(0) - x0, axis(2) - z0);
            out.push([u, axis(1), q]);
        }
    }
    Some((out, faces, done.closed))
}
#[test]
fn shop_frames_keep_the_rules_of_the_city() {
    use ShopKind::*;
    let place = exit("용산");
    let land = Ground::new(true);
    let (mut seen, mut closed_shops, mut blades) = (0, 0, 0);
    for (n, kind) in [Restaurant, Bar, Market, Pharmacy, Clinic, Bank, Fashion, Estate, Laundry, Retail].into_iter().enumerate() {
        for i in 0..36 {
            let (width, floor) = ([4.72, 6., 7.72][i % 3], [1., 1., 2., 3.][i % 4]);
            let s = Front {
                x: place.x + i as f64, z: place.z, angle: i as f64 * 0.7, width, offset: 0., edge: 0., name: "느티상점", kind,
                density: 2., floor, floors: 4., known: true, seed: (n * 1009 + i * 77) as f64,
            };
            let pitch = 3.3;
            let walk = pavement(&land, s.x, s.z) + 0.105;
            let ceiling = walk + floor * pitch;
            let mode = [LightMode::Day, LightMode::Dusk, LightMode::Night][i / 3 % 3];
            for wide in [true, false] {
                let wall = Wall { high: walk, ceiling, raw: ceiling, pitch, wide, tones: [0x335577, 0xaa3322, 0x34373b], mode, land: &land };
                let (points, faces, closed) = dressed(&s, &wall, 1.62).unwrap();
                seen += 1;
                closed_shops += usize::from(closed);
                let limit = if wide { 1.53 } else { 0.6 };
                for [u, y, v] in &points {
                    assert!((-0.06..limit).contains(v), "{kind:?} {i}: {v:.3} m from the wall");
                    assert!(u.abs() < width / 2. + 0.05, "{kind:?} {i}: past the shop");
                    if !closed {
                        assert!(*y > walk + 2., "{kind:?} {i}: {:.2} m over the walk", y - walk);
                    }
                }
                for [u, v, y, w, h] in faces {
                    if v < 0.35 && w > h * 1.5 {
                        assert!(h <= 0.8 && w <= 0.8 * width + 1e-6 && v <= 0.31, "{kind:?} {i}: {w:.2} × {h:.2} at {v:.2}");
                    } else {
                        blades += 1;
                        assert!(v + w / 2. <= 1. && y - h / 2. >= walk + 3., "{kind:?} {i}: {:.2} m high at {u:.2}", y - h / 2. - walk);
                    }
                }
            }
        }
    }
    assert!(blades > 100 && closed_shops > 0 && closed_shops * 4 < seen, "{seen} {closed_shops} {blades}");
    // Elsewhere the shop stays as it was, and near a road nothing hangs over it.
    let s = Front {
        x: 0., z: 0., angle: 0., width: 6., offset: 0., edge: 0., name: "느티상점", kind: Retail, density: 2., floor: 2., floors: 4.,
        known: true, seed: 5.,
    };
    let walk = pavement(&land, 0., 0.) + 0.105;
    let wall = |high: f64| Wall { high, ceiling: high + 6.6, raw: high + 6.6, pitch: 3.3, wide: true, tones: [0; 3], mode: LightMode::Day, land: &land };
    assert!(dressed(&s, &wall(walk), 9.).is_none());
    let s = Front { x: place.x, z: place.z, ..s };
    let near = dressed(&s, &wall(pavement(&land, s.x, s.z) + 0.105), 0.9).unwrap();
    assert!(near.0.iter().all(|p| p[2] < 0.9));
}

#[test]
fn chances_are_as_large_as_asked_and_independent() {
    let place = exit("회기");
    let seeds: Vec<u32> = (0..4000).map(|i| seed(v3(place.x + (i % 70) as f64 * 3.1, 0., place.z + (i / 70) as f64 * 2.7))).collect();
    let share = |f: &dyn Fn(u32) -> bool| seeds.iter().filter(|s| f(**s)).count() as f64 / seeds.len() as f64;
    for p in [0., 0.09, 0.3, 0.45, 0.95, 1.] {
        for salt in 1..6 {
            let got = share(&|s| chance(s, salt, p));
            assert!(js::abs(got - p) < 0.04, "{salt}: {got} for {p}");
        }
    }
    let both = share(&|s| chance(s, 1, 0.3) && chance(s, 2, 0.4));
    assert!(js::abs(both - 0.12) < 0.03, "{both}");
}

/// A straight street along x whose edge is `gap` in front of the poles.
struct Lane(f64, f64);
impl crate::scene::land::Surface for Lane {
    fn ground(&self, _: f64, _: f64) -> f64 {
        3.
    }
}
impl crate::scene::land::Land for Lane {
    fn water(&self, _: f64, _: f64) -> bool {
        false
    }
    fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
        false
    }
    fn rail_pier_clear(&self, _: f64, z: f64, radius: f64, _: bool) -> bool {
        z - self.0 + radius < self.1
    }
}
#[test]
fn heaps_at_poles_keep_off_the_street_and_differ_by_station() {
    let count = |name: &str, gap: f64| {
        let place = exit(name);
        let mut heaps = 0;
        for i in 0..400 {
            // Behind the exit, clear of its paving.
            let pole = v3(place.x + 40. + (i % 40) as f64 * 5.3, 3., place.z + 40. + (i / 40) as f64 * 7.1);
            let b = batch();
            foot(&b, pole, [1., 0.], &Lane(pole.z, gap));
            let m = b.finish();
            assert!(gap > 0.4 || m.draws.is_empty());
            heaps += usize::from(m.draws.iter().any(|d| {
                let crate::model::Shape::Standard(shape) = &d.shape else { panic!() };
                [Street::Bags, Street::FoodBins].iter().any(|k| mesh(*k, Lod::Near).first(shape))
            }));
            for d in &m.draws {
                let crate::model::Shape::Standard(shape) = &d.shape else { panic!() };
                for (i, v) in d.instances.iter().flat_map(|i| shape.vertices.iter().map(move |v| (i, v))) {
                    let axis = |k: usize| (0..3).map(|c| f64::from(i.columns[c][k]) * f64::from(v.position[c])).sum::<f64>() + f64::from(i.columns[3][k]);
                    assert!(axis(2) - pole.z < gap && js::abs(axis(0) - pole.x) > 0.2, "{:.2} {:.2}", axis(0) - pole.x, axis(2) - pole.z);
                    assert!(axis(1) > 2.95);
                }
            }
        }
        heaps
    };
    assert_eq!(count("회기", 0.3), 0);
    let (many, few) = (count("회기", 1.2), count("신도림", 1.2));
    assert!(many > few * 3 && few > 0, "{many} {few}");
}

#[test]
fn posts_leave_the_warning_blocks_free() {
    let count = |name: &str| {
        let place = exit(name);
        let mut posts = 0;
        for i in 0..200 {
            let start = v3(place.x + (i % 20) as f64 * 7.3, 5., place.z + (i / 20) as f64 * 9.1);
            let b = batch();
            assert!(crossing(&b, &|t, q| v3(start.x + t, 5., start.z + q), &|t, _| t < 3.));
            let m = b.finish();
            let mut own = std::collections::BTreeSet::new();
            for d in m.draws.iter().filter(|d| d.range.is_some_and(|r| r.near == 0.)) {
                let crate::model::Shape::Standard(shape) = &d.shape else { panic!() };
                for i in &d.instances {
                    own.insert(((f64::from(i.columns[3][0]) - start.x) * 100.).round() as i64);
                    for v in &shape.vertices {
                        let along = f64::from(i.columns[3][0]) + f64::from(v.position[0]) * f64::from(i.columns[0][0]) - start.x;
                        assert!(js::abs(along) > 1.78 && along < 3., "{along:.2}");
                    }
                }
            }
            posts += own.len();
        }
        posts
    };
    let (many, few) = (count("왕십리"), count("이촌"));
    assert!(many > few * 2 && few > 0, "{many} {few}");
    assert!(!crossing(&batch(), &|t, q| v3(t, 0., q), &|_, _| true));
}

/// 표에 적은 역마다 적은 것이 실제로 서고, 두 줄의 표가 놓는 코드와 어긋나지 않는다.
#[test]
fn korail_platforms_carry_what_the_table_says() {
    use super::platform::{PLACED, fit, vending, walled};
    use crate::course::Course;
    use crate::material::Surfaces;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let kit = Surfaces::open();
    crate::scene::seoul_facades::load_seoul_trees(&kit);
    let mut missing = vec![];
    for line in ["Kc", "KcS", "Kf", "Kd", "K1", "K1S", "K1D", "K4"] {
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(&db, line, start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            for st in &c.stations {
                let code = st.stop.code.as_str();
                let gate = matches!((line, code), ("Kc", "K114" | "K119" | "K124" | "K126" | "K130") | ("K1" | "K1S", "114" | "120") | ("Kf", "P134"));
                let fit = fit(line, code);
                let walled = walled(line, code);
                if fit.is_none() && !gate && !walled && vending(line, code).is_none() {
                    continue;
                }
                PLACED.with_borrow_mut(Vec::clear);
                drop(Station::new(&c, &kit, st, &net));
                let got = PLACED.with_borrow(Vec::clone);
                let count = |name: &str| got.iter().filter(|p| p.0 == name).count();
                println!("{line} {dir:+} {code} {}: {:?}", st.stop.name, ["phone", "hydrant", "bottle", "basket", "camera", "gate", "vending", "shop", "stop", "steps"].map(|n| (n, count(n))));
                let fit = fit.unwrap_or_default();
                for (name, want) in [
                    ("phone", fit.phones.len()),
                    ("hydrant", fit.hydrants.len()),
                    ("bottle", fit.bottles.len()),
                    ("basket", fit.baskets.len() + usize::from(walled)),
                    ("camera", usize::from(fit.cameras)),
                    ("gate", usize::from(gate)),
                    ("shop", usize::from(matches!(code, "K111" | "K118" | "140"))),
                    ("stop", fit.stops.len()),
                    ("steps", usize::from(code == "159")),
                    ("vending", usize::from(vending(line, code).is_some())),
                ] {
                    if count(name) < want {
                        missing.push(format!("{line} {dir:+} {code} {name}: {} of {want}", count(name)));
                    }
                }
                // Nothing is placed twice in the same spot.
                for (i, p) in got.iter().enumerate() {
                    assert!(!got[..i].iter().any(|q| q.0 == p.0 && js::abs(q.1 - p.1) < 0.1 && js::abs(q.2 - p.2) < 0.1), "{code}: {p:?} twice");
                }
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn local_things_fit_the_room_they_ask_for() {
    let mut stations = std::collections::BTreeSet::new();
    local::each(|station, half, draw| {
        assert!(listed().any(|s| s.station == station) && stations.insert(station), "{station}");
        for seed in 0..24 {
            for lod in [Lod::Near, Lod::Mid] {
                let b = batch();
                draw(&b, seed * 7919, lod);
                let m = b.finish();
                assert!(!m.draws.is_empty(), "{station}");
                for d in &m.draws {
                    let crate::model::Shape::Standard(shape) = &d.shape else { panic!() };
                    for (i, v) in d.instances.iter().flat_map(|i| shape.vertices.iter().map(move |v| (i, v))) {
                        let axis = |k: usize| (0..3).map(|c| f64::from(i.columns[c][k]) * f64::from(v.position[c])).sum::<f64>() + f64::from(i.columns[3][k]);
                        let [x, y, z] = [axis(0), axis(1), axis(2)];
                        assert!(y > -0.01, "{station} {seed}: under the ground {y:.3}");
                        // Arms of lamps may reach out over people.
                        assert!(y > 2.5 || x.abs() < half[0] + 0.01 && z.abs() < half[1] + 0.01, "{station} {seed}: {x:.2} {y:.2} {z:.2}");
                    }
                }
            }
        }
    });
    assert!(!stations.is_empty());
}

/// Every vertex of a model in the world, with the transform of its node.
fn points(m: &crate::model::Model) -> Vec<Vector3> {
    let mut out = vec![];
    for d in &m.draws {
        let crate::model::Shape::Standard(shape) = &d.shape else { panic!() };
        let node: Matrix4 = m.world(d.node);
        for i in &d.instances {
            out.extend(shape.vertices.iter().map(|v| *v.p().apply_matrix4(i.matrix()).apply_matrix4(node)));
        }
    }
    out
}

#[test]
fn fittings_of_the_ground_lie_flat_on_a_sloping_street() {
    let place = exit("상봉");
    let grade = 0.05;
    // Along +Z, to the right is -X.
    let at = |t: f64, q: f64, y: f64| v3(place.x - q, 10. + grade * t + y, place.z + t);
    let back = |p: &Vector3| (p.z - place.z, place.x - p.x, p.y - 10. - grade * (p.z - place.z));
    let row = |width: f64| Road { x: place.x, z: place.z, u: place.x, v: place.z + 120., width, ..Road::default() };
    for (width, count) in [(14., 3), (6.4, 4)] {
        let b = batch();
        lids(&b, &row(width), 120., &at, &|_, _| true);
        let m = b.finish();
        let near = m.draws.iter().filter(|d| d.range.unwrap().near == 0.).count();
        assert_eq!(near, count, "{width}");
        for (_, q, y) in points(&m).iter().map(back) {
            assert!(js::abs(q) < width * 0.5 - 0.5 && js::abs(q) > 0.3, "{q:.2}");
            assert!((0.008..0.03).contains(&y), "{y:.4}");
        }
        for sign in [1., -1.] {
            let edge = sign * width * 0.5;
            let b = batch();
            drain(&b, &row(width), sign, 20., &at);
            let m = b.finish();
            assert!(!m.draws.is_empty());
            for (t, q, y) in points(&m).iter().map(back) {
                assert!(js::abs(t - 20.) < 0.35 && (0.03..0.3).contains(&((edge - q) * sign)) && (0.03..0.05).contains(&y), "{t} {q} {y}");
            }
            let b = batch();
            guide(&b, edge + sign * 1.61, 3., 30.1, &at);
            let m = b.finish();
            assert_eq!(m.draws.iter().map(|d| d.instances.len()).sum::<usize>(), 90);
            for (t, q, y) in points(&m).iter().map(back) {
                assert!((2.99..30.11).contains(&t) && (1.47..1.75).contains(&((q - edge) * sign)) && (0.149..0.153).contains(&y), "{t} {q} {y}");
            }
            let b = batch();
            warn(&b, &row(width), sign, 40., &at);
            let m = b.finish();
            assert!(!m.draws.is_empty());
            let out: Vec<_> = points(&m).iter().map(back).collect();
            for (t, q, y) in &out {
                let q = (q - edge) * sign;
                assert!(js::abs(t - 40.) < 1.8 && (0.3..1.65).contains(&q) && (0.16..0.18).contains(y), "{t} {q} {y}");
            }
            // The slab at the kerb is 3.56 m long, the spur leads away from it.
            let long = |low: f64, high: f64| out.iter().filter(|p| (low..high).contains(&((p.1 - edge) * sign))).map(|p| js::abs(p.0 - 40.)).fold(0., f64::max);
            assert!(long(0.3, 0.9) > 1.7 && long(1., 1.7) < 0.2, "{} {}", long(0.3, 0.9), long(1., 1.7));
        }
    }
    let far = |t: f64, q: f64, y: f64| v3(-q, y, t);
    let b = batch();
    lids(&b, &row(14.), 120., &far, &|_, _| true);
    drain(&b, &row(14.), 1., 20., &far);
    guide(&b, 8.6, 3., 30., &far);
    warn(&b, &row(14.), 1., 40., &far);
    assert!(b.finish().draws.is_empty());
}

#[test]
fn lids_in_the_paving_stay_behind_the_tactile_strip() {
    let start = exit("중랑");
    let mut seen = 0;
    for i in 0..80 {
        let at = |t: f64, q: f64, y: f64| v3(start.x + q, start.y + y, start.z + f64::from(i) * 3.1 + t);
        for sign in [1., -1.] {
            let b = batch();
            along(&b, &Side {
                at: &at, footpath: false, edge: sign * 6., sign, side: 2.56, from: 0., to: 30., width: 14., yaw: 0.,
                lamp_at: f64::INFINITY, crossing_at: f64::INFINITY, blocked: &|_, _| false, clear: &|_, _| true,
            });
            let m = b.finish();
            seen += usize::from(!m.draws.is_empty());
            for p in points(&m) {
                let q = (p.x - start.x) * sign - 6.;
                assert!((1.75..2.66).contains(&q) && (0.13..0.16).contains(&(p.y - start.y)), "{q} {}", p.y - start.y);
            }
        }
    }
    assert!((40..120).contains(&seen), "{seen}");
}

use super::super::street_kr::{Street, mesh, other_bags};
use super::*;
use crate::geom::Matrix4;
use crate::scene::land::{Land, Surface};
use crate::scene::road_network::Road;
use crate::scene::materials::LightMode;
use crate::scene::seoul_landmarks::pavement;
use crate::scene::shop_hours::testing::{DECEMBER, KINDS, at};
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
            // A main street has lids but no heaps.
            assert!(open || m.draws.is_empty());
            assert!(i % 6 != 5 || !heap);
            heaps += usize::from(heap);
            for p in points(&m) {
                let q = (p.x - start.x) * sign - 6.;
                assert!(q > 0.1 && q < 1.475 || (1.75..2.66).contains(&q), "{q}");
                assert!(p.y > start.y + PAVING_FLOOR);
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
    for p in points(&b.finish()) {
        let [u, q] = local(p.x - x0, p.z - z0);
        out.push([u, p.y, q]);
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
                let wall = Wall { high: walk, ceiling, raw: ceiling, pitch, wide, tones: [0x335577, 0xaa3322, 0x34373b], mode, trade: None, land: &land };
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
    let wall = |high: f64| Wall { high, ceiling: high + 6.6, raw: high + 6.6, pitch: 3.3, wide: true, tones: [0; 3], mode: LightMode::Day, trade: None, land: &land };
    assert!(dressed(&s, &wall(walk), 9.).is_none());
    let s = Front { x: place.x, z: place.z, ..s };
    let near = dressed(&s, &wall(pavement(&land, s.x, s.z) + 0.105), 0.9).unwrap();
    assert!(near.0.iter().all(|p| p[2] < 0.9));
}

/// 정오에는 시각이 있든 없든 같은 가게가 닫혀 있고, 이른 겨울밤에도 그대로다.
#[test]
fn shops_at_noon_are_those_of_the_day() {
    let place = exit("용산");
    let land = Ground::new(true);
    let (mut resting, mut shut) = (0, 0);
    for (n, kind) in KINDS.into_iter().enumerate() {
        for i in 0..40 {
            let s = Front {
                x: place.x, z: place.z, angle: 0.7, width: 6., offset: 0., edge: 0., name: "느티상점", kind, density: 2., floor: 1., floors: 4.,
                known: true, seed: (n * 1009 + i * 77) as f64,
            };
            let high = pavement(&land, s.x, s.z) + 0.105;
            let look = |mode, trade| {
                let wall = Wall { high, ceiling: high + 3.3, raw: high + 3.3, pitch: 3.3, wide: true, tones: [0x335577, 0xaa3322, 0x34373b], mode, trade, land: &land };
                dressed(&s, &wall, 1.62).unwrap()
            };
            let day = look(LightMode::Day, None);
            assert!(day == look(LightMode::Day, Some(at(DECEMBER, 12.))), "{kind:?} {i}");
            assert_eq!(day.2, look(LightMode::Night, Some(at(DECEMBER, 17.8))).2, "{kind:?} {i}");
            resting += usize::from(day.2);
            shut += usize::from(look(LightMode::Night, Some(at(DECEMBER, 27.))).2);
        }
    }
    assert!((1..60).contains(&resting) && shut == KINDS.len() * 40, "{resting} {shut}");
}

/// Without the room the host makes the shop flat, as at the edge of a road.
#[test]
fn shops_open_only_onto_free_ground() {
    let door = exit("용산");
    let yard = |wall: f64| Yard { lane: Lane(0., 0.), wall, strip: false, asked: Default::default() };
    // A front that looks east.
    let east = |x: f64, z: f64| move |u: f64, v: f64| [x + v, z + u];
    let free = v3(door.x + 60., 0., door.z + 60.);
    let far = v3(door.x, 0., door.z - 40000.);
    assert!(site(free).is_some() && site(far).is_none() && !at_entrance(free.x, free.z, 8.));
    assert!(open_front(&yard(free.x + 1.5), 6., &east(free.x, free.z)));
    assert!(!open_front(&yard(free.x + 1.4), 6., &east(free.x, free.z)));
    assert!(!open_front(&yard(f64::INFINITY), 6., &east(door.x - 1., door.z)));
    // Shops away from the listed stations stay as they were.
    assert!(open_front(&yard(far.x + 0.5), 6., &east(far.x, far.z)));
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
                [mesh(Street::Bags, Lod::Near), other_bags(Lod::Near), mesh(Street::FoodBins, Lod::Near)].iter().any(|k| k.first(shape))
            }));
            for p in points(&m) {
                assert!(p.z - pole.z < gap && js::abs(p.x - pole.x) > 0.2, "{:.2} {:.2}", p.x - pole.x, p.z - pole.z);
                assert!(p.y > 2.95);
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
    use super::platform::{PLACED, clear, fit, vending, walled};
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
    for line in ["Kc", "KcS", "KcD", "Kf", "Kd", "Kh", "K1", "K1S", "K1D", "K3", "K4"] {
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(&db, line, start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            for st in &c.stations {
                let code = st.stop.code.as_str();
                let gate = matches!(
                    (line, code),
                    ("Kc", "K114" | "K119" | "K124" | "K126" | "K130" | "K316")
                        | ("KcS", "K316")
                        | ("K1" | "K1S", "114" | "120")
                        | ("Kf", "P129" | "P131" | "P134" | "P136")
                        | ("Kd", "K259")
                        | ("Kh", "K412" | "K413" | "K417")
                );
                let fit = fit(line, code);
                let walled = walled(line, code);
                if fit.is_none() && !gate && !walled && vending(line, code).is_none() {
                    continue;
                }
                PLACED.with_borrow_mut(Vec::clear);
                drop(clear::drawn());
                drop(Station::new(&c, &kit, st, &net));
                // Without the platforms of the line beside it, which PLACED has too.
                let model = clear::drawn().unwrap();
                let got = &model.things;
                let count = |name: &str| got.iter().filter(|p| p.0 == name).count();
                println!("{line} {dir:+} {code} {}: {:?}", st.stop.name, ["phone", "hydrant", "bottle", "basket", "camera", "gate", "vending", "shop", "stop", "steps"].map(|n| (n, count(n))));
                let fit = fit.unwrap_or_default();
                for (name, want) in [
                    ("gate", usize::from(gate)),
                    ("shop", usize::from(matches!(code, "K111" | "K118" | "140"))),
                    ("steps", usize::from(matches!(code, "159" | "P129" | "K412" | "K415" | "K417" | "K419" | "K420"))),
                ] {
                    if count(name) < want {
                        missing.push(format!("{line} {dir:+} {code} {name}: {} of {want}", count(name)));
                    }
                }
                // The rows of the table are for each platform. Yeongdeungpo lays its
                // five by itself. Incheon does so too, and its telephone is on the
                // island alone: no train takes passengers at track 3.
                let laid = if code == "139" { 5 } else { 1 };
                for (name, want) in [
                    ("phone", fit.phones.len()),
                    ("hydrant", fit.hydrants.len()),
                    ("bottle", fit.bottles.len()),
                    ("basket", fit.baskets.len() + usize::from(walled)),
                    ("camera", usize::from(fit.cameras)),
                    ("stop", fit.stops.len()),
                    ("vending", usize::from(vending(line, code).is_some())),
                ] {
                    let each = model.each(name);
                    if each.iter().any(|&n| n < want * laid) {
                        missing.push(format!("{line} {dir:+} {code} {name}: {each:?} of {want} on each platform"));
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
                for Vector3 { x, y, z } in points(&m) {
                    assert!(y > -0.01, "{station} {seed}: under the ground {y:.3}");
                    // Arms of lamps may reach out over people.
                    assert!(y > 2.5 || x.abs() < half[0] + 0.01 && z.abs() < half[1] + 0.01, "{station} {seed}: {x:.2} {y:.2} {z:.2}");
                }
            }
        }
    });
    assert!(!stations.is_empty());
}

/// Every vertex of a model in the world, with the transform of its node. A mesh, such as
/// the cloth of an awning, has no instances.
fn points(m: &crate::model::Model) -> Vec<Vector3> {
    let mut out = vec![];
    for d in &m.draws {
        let crate::model::Shape::Standard(shape) = &d.shape else { panic!() };
        let node: Matrix4 = m.world(d.node);
        let places: Vec<Matrix4> = if d.instances.is_empty() { vec![Matrix4::new()] } else { d.instances.iter().map(|i| i.matrix()).collect() };
        for at in places {
            out.extend(shape.vertices.iter().map(|v| *v.p().apply_matrix4(at).apply_matrix4(node)));
        }
    }
    out
}
/// The tests of this file see a box and a mesh alike.
#[test]
fn points_are_of_boxes_and_of_meshes() {
    let b = batch();
    for m in &crate::scene::pieces::put(&b.course, &b.kit, [500.0_f64, 3.0_f64, 1.0_f64]) {
        assert!(points(m).len() >= 4_usize);
    }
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
                assert!(js::abs(t - 20.) < 0.36 && (0.029..0.425).contains(&((edge - q) * sign)) && (0.03..0.05).contains(&y), "{t} {q} {y}");
            }
            let b = batch();
            guide(&b, edge + sign * 1.61, 3., 30.1, &paving(place), &at);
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
    guide(&b, 8.6, 3., 30., &paving(far(0., 0., 0.)), &far);
    warn(&b, &row(14.), 1., 40., &far);
    assert!(b.finish().draws.is_empty());
}

/// Heights of the level faces above (x, z), seen from above, from the highest
/// down. Steep sides are left out.
fn layers(triangles: &[Vector3], x: f64, z: f64) -> Vec<f64> {
    let mut out: Vec<f64> = triangles
        .chunks_exact(3)
        .filter_map(|t| {
            let side = |a: &Vector3, b: &Vector3| (b.z - a.z) * (x - a.x) - (b.x - a.x) * (z - a.z);
            let w = [side(&t[1], &t[2]), side(&t[2], &t[0]), side(&t[0], &t[1])];
            let all: f64 = w.iter().sum();
            let fall = (0..3).map(|i| js::abs(t[i].y - t[(i + 1) % 3].y) / t[i].distance_to(t[(i + 1) % 3])).fold(0., f64::max);
            (all > 1e-12 && fall < 0.3 && w.iter().all(|w| *w > 0.)).then(|| (w[0] * t[0].y + w[1] * t[1].y + w[2] * t[2].y) / all)
        })
        .collect();
    out.sort_by(|a, b| b.total_cmp(a));
    out
}

#[test]
fn no_two_faces_of_a_lid_fight() {
    for (kind, half, most) in [(Street::LidSewer, [0.38, 0.38], [2200, 260]), (Street::LidTelecom, [0.65, 0.36], [2400, 60]), (Street::LidValve, [0.12, 0.12], [420, 160])] {
        for (lod, most) in [Lod::Near, Lod::Mid].into_iter().zip(most) {
            let made = mesh(kind, lod);
            assert!(made.triangles() <= most, "{kind:?} {lod:?} {}", made.triangles());
            let b = batch();
            made.put(&b, v3(0., 0., 0.), 0.);
            let all = points(&b.finish());
            let mut seen = 0;
            for (x, z) in (-39..40).flat_map(|i| (-39..40).map(move |j| (f64::from(i) / 40.03 * half[0], f64::from(j) / 40.07 * half[1]))) {
                let up = layers(&all, x, z);
                // The gap around a round lid is as low as the ground.
                let Some(top) = up.first().filter(|y| **y > 0.0032) else { continue };
                seen += 1;
                // The first layer below that shows in the distance.
                assert!(up.get(1).is_none_or(|y| top - y > 0.0007), "{kind:?} {lod:?} {x:.3} {z:.3} {up:?}");
            }
            assert!(seen > 4000, "{kind:?} {lod:?} {seen}");
        }
    }
}

#[test]
fn three_in_four_gullies_are_wide_and_cover_the_mark_below() {
    let place = exit("상봉");
    let mut wide = 0;
    for i in 0..400 {
        let at = |t: f64, q: f64, y: f64| v3(place.x - q, y, place.z - 100. + f64::from(i) * 0.5 + t);
        let p = at(0., 0., 0.);
        let row = Road { x: p.x, z: p.z, u: p.x, v: p.z + 40., width: 14., ..Road::default() };
        let draw = || {
            let b = batch();
            drain(&b, &row, 1., 0., &at);
            points(&b.finish())
        };
        let all = draw();
        assert_eq!(all, draw());
        // From the edge of the road into it.
        let across = |p: &Vector3| 7. - (place.x - p.x);
        let reach = all.iter().map(across).fold(0., f64::max);
        if reach < 0.3 {
            continue;
        }
        wide += 1;
        assert!(reach < 0.425 && all.iter().all(|v| (0.029..0.425).contains(&across(v)) && js::abs(v.z - p.z) < 0.36));
        // The painted bars of the host are 34 mm high and 213 mm wide.
        for (q, t) in (0..9).flat_map(|i| (-8..9).map(move |j| (0.0611 + f64::from(i) * 0.0265, f64::from(j) * 0.0417))) {
            let up = layers(&all, place.x - 7. + q, p.z + t);
            assert!(up.first().is_some_and(|y| *y > 0.0385), "{q} {t} {up:?}");
        }
    }
    assert!((260..340).contains(&wide), "{wide}");
}

#[test]
fn lids_are_of_grey_or_of_rusty_iron_and_keep_their_colour() {
    let place = exit("상봉");
    let mut tints = std::collections::HashMap::<[u32; 3], usize>::new();
    for i in 0..150 {
        let at = |t: f64, q: f64, y: f64| v3(place.x - q, 10. + y, place.z - 100. + f64::from(i) * 1.3 + t);
        let p = at(0., 0., 0.);
        let row = Road { x: p.x, z: p.z, u: p.x, v: p.z + 120., width: 14., ..Road::default() };
        let draw = || {
            let b = batch();
            lids(&b, &row, 120., &at, &|_, _| true);
            b.finish().draws
        };
        let (one, two) = (draw(), draw());
        let tint = |d: &crate::model::Draw| d.instances[0].color.map(f32::to_bits);
        assert!(one.iter().map(tint).eq(two.iter().map(tint)));
        assert!(one.iter().all(|d| d.instances.len() == 1));
        // Near and far forms of one lid alike.
        for d in &one {
            let place = d.range.unwrap().center;
            assert!(one.iter().filter(|o| o.range.unwrap().center == place).all(|o| tint(o) == tint(d)));
            *tints.entry(tint(d)).or_default() += 1;
        }
    }
    assert_eq!(tints.len(), 2);
    let share = *tints.values().min().unwrap() as f64 / tints.values().sum::<usize>() as f64;
    assert!((0.2..0.36).contains(&share), "{share}");
}

#[test]
fn round_lids_lie_in_the_paving_of_the_stations_that_have_them() {
    // A sloping street, to see that they follow the pavement.
    const GRADE: f64 = 0.04;
    for (station, has) in [("신당", true), ("석계", true), ("마장", true), ("중랑", false)] {
        let place = exit(station);
        let round = |d: &crate::model::Draw| {
            let crate::model::Shape::Standard(shape) = &d.shape else { panic!() };
            [Lod::Near, Lod::Mid].iter().any(|l| mesh(Street::LidSewer, *l).has(shape))
        };
        let mut seen = 0;
        for i in 0..120 {
            let at = |t: f64, q: f64, y: f64| v3(place.x - q, 10. + GRADE * t + y, place.z - 80. + f64::from(i) * 1.1 + t);
            for sign in [1., -1.] {
                let b = batch();
                let crossing = 20.;
                along(&b, &Side {
                    at: &at, footpath: false, edge: sign * 7., sign, side: 2.56, from: 0., to: 30., width: 14., yaw: 0.,
                    lamp_at: f64::INFINITY, crossing_at: crossing, blocked: &|_, _| false, clear: &|_, _| true,
                });
                let m = b.finish();
                let spots: Vec<(bool, Vector3)> = m.draws.iter().map(|d| (round(d), d.range.unwrap().center)).collect();
                for (_, a) in spots.iter().filter(|s| s.0) {
                    assert!(spots.iter().filter(|s| !s.0).all(|(_, o)| js::abs(a.z - o.z) > 1.03));
                }
                if !spots.iter().any(|s| s.0) {
                    continue;
                }
                seen += 1;
                for p in points(&m) {
                    let t = p.z - at(0., 0., 0.).z;
                    let q = (place.x - p.x) * sign - 7.;
                    let y = p.y - 10. - GRADE * t;
                    // Behind the strip, on the 2.56 m of paving, clear of the
                    // blocks of the crossing, and over the paving at 135 mm.
                    assert!((1.76..2.66).contains(&q) && js::abs(t - crossing) > 1.78, "{station} {t:.2} {q:.2}");
                    assert!((0.138..0.152).contains(&y), "{station} {y:.4}");
                }
            }
        }
        assert!(if has { (50..140).contains(&seen) } else { seen == 0 }, "{station} {seen}");
    }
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

/// The lane above with a house from `wall` on, or with tactile paving all over
/// it. Counts how often a house is looked for.
struct Yard {
    lane: Lane,
    wall: f64,
    strip: bool,
    asked: std::sync::atomic::AtomicUsize,
}
impl Surface for Yard {
    fn ground(&self, x: f64, z: f64) -> f64 {
        self.lane.ground(x, z)
    }
}
impl Land for Yard {
    fn water(&self, _: f64, _: f64) -> bool {
        false
    }
    fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
        false
    }
    fn rail_pier_clear(&self, x: f64, z: f64, radius: f64, paths: bool) -> bool {
        self.lane.rail_pier_clear(x, z, radius, paths)
    }
    fn roof_at(&self, x: f64, _: f64) -> f64 {
        self.asked.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if x >= self.wall { 9. } else { f64::NEG_INFINITY }
    }
    fn tactile(&self, _: f64, _: f64, _: f64) -> bool {
        self.strip
    }
}
#[test]
fn things_at_poles_keep_out_of_houses_and_off_the_strip() {
    let place = exit("회기");
    let (mut free, mut kept) = (0, 0);
    for i in 0..400 {
        let pole = v3(place.x + 40. + (i % 40) as f64 * 5.3, 3., place.z + 40. + (i / 40) as f64 * 7.1);
        let draw = |wall: f64, strip: bool| {
            let yard = Yard { lane: Lane(pole.z, 1.2), wall, strip, asked: Default::default() };
            let b = batch();
            foot(&b, pole, [1., 0.], &yard);
            (points(&b.finish()), yard.asked.into_inner())
        };
        let (all, asked) = draw(f64::INFINITY, false);
        assert!(asked <= 18, "{asked}");
        free += usize::from(!all.is_empty());
        // A house on one side of the pole.
        let (left, asked) = draw(pole.x, false);
        assert!(asked <= 54, "{asked}");
        assert!(left.iter().all(|p| p.x < pole.x));
        kept += usize::from(!left.is_empty());
        // The strip is asked for before the house.
        assert!(matches!(draw(f64::INFINITY, true), (none, 0) if none.is_empty()));
    }
    assert!(free > 80 && kept > 60 && kept <= free, "{free} {kept}");
}

#[test]
fn local_things_by_the_lamps_stand_and_keep_their_room() {
    for (station, width, side, reach) in
        [("신도림", 14., 2.56, 0.1..1.475), ("왕십리", 14., 2.56, 0.5..0.9), ("중랑", 7., 1.64, 1.05..1.74)]
    {
        let start = exit(station);
        let mut stood = 0;
        for i in 0..60 {
            let at = |t: f64, q: f64, y: f64| v3(start.x + q, start.y + y, start.z + f64::from(i) * 1.1 + t);
            let walk = Side {
                at: &at, footpath: false, edge: width * 0.5, sign: 1., side, from: 0., to: 30., width, yaw: 0.,
                lamp_at: 15., crossing_at: f64::INFINITY, blocked: &|_, _| false,
                clear: &|p, gap| p.x - start.x >= width * 0.5 + gap,
            };
            let b = batch();
            along(&b, &walk);
            let room = kerb_room(&walk);
            // Lids lie behind the strip, and arms of lamps reach over people.
            let all: Vec<Vector3> = points(&b.finish())
                .into_iter()
                .map(|p| v3(p.x - start.x - width * 0.5, p.y - start.y, p.z - at(0., 0., 0.).z))
                .filter(|p| p.x < 1.745 && p.y < 2.5)
                .collect();
            assert_eq!(all.is_empty(), room.is_none(), "{station} {i}");
            let Some([middle, half]) = room else { continue };
            stood += 1;
            for p in all {
                assert!(reach.contains(&p.x) && js::abs(p.z - middle) < half + 0.01, "{station} {p:?}");
            }
            // Not where a crossing or a stop is.
            assert!(kerb_room(&Side { blocked: &|t, r| js::abs(t - 15.) < 12. + r, ..walk }).is_none());
        }
        assert!(stood > 5, "{station} {stood}");
    }
}

/// `crossing_at` names the last crossing of a row only.
#[test]
fn things_and_lids_leave_both_crossings_of_a_row_free() {
    const WALKS: [f64; 2] = [8., 26.];
    for (station, width, side, lamp_at) in [("신도림", 14., 2.56, 5.35), ("왕십리", 14., 2.56, 5.35), ("신당", 10., 2.56, 5.35), ("중랑", 7., 1.64, 17.)] {
        let start = exit(station);
        let (mut stood, mut hit) = (0, 0);
        for i in 0..80 {
            let from = start.z + f64::from(i) * 1.1;
            let at = |t: f64, q: f64, y: f64| v3(start.x + q, start.y + y, from + t);
            let walk = Side {
                at: &at, footpath: false, edge: width * 0.5, sign: 1., side, from: 0., to: 34., width, yaw: 0., lamp_at,
                crossing_at: WALKS[1], blocked: &|d, r| on_crossing(&WALKS, d, r), clear: &|_, _| true,
            };
            let near = |walk: &Side<'_>| {
                let b = batch();
                along(&b, walk);
                let all = points(&b.finish());
                (all.len(), all.iter().filter(|p| WALKS.iter().any(|t| js::abs(p.z - from - t) < 1.78)).count())
            };
            let (all, on) = near(&walk);
            assert_eq!(on, 0, "{station} {i}: on a crossing");
            stood += usize::from(all > 0);
            // The same row, told of its last crossing alone.
            hit += usize::from(near(&Side { blocked: &|_, _| false, ..walk }).1 > 0);
        }
        assert!(hit > 3, "{station}: nothing would stand there anyway, {hit}");
        assert!(stood > 3 || station == "중랑", "{station} {stood}");
    }
}

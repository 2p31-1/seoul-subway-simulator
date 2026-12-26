use super::*;
use crate::material::Surfaces;
use crate::model::{Model, Shape};
use crate::texture::Image;
use platform::{Boarding, StopMarker, boarding, stop_marker};

#[test]
fn distance_bands() {
    assert_eq!(Lod::at(0.), Some(Lod::Near));
    assert_eq!(Lod::at(24.99), Some(Lod::Near));
    assert_eq!(Lod::at(25.), Some(Lod::Mid));
    assert_eq!(Lod::at(80.), Some(Lod::Mid));
    for d in [-1., 80.01, f64::NAN, f64::INFINITY] {
        assert!(Lod::at(d).is_none());
    }
}

fn pixels(kit: &Surfaces, key: Mat) -> Arc<Vec<u8>> {
    let mat = kit.material(key);
    let Image::Canvas(c) = &mat.map.as_ref().unwrap().image else {
        panic!("no monitor image")
    };
    c.pixels().unwrap()
}

#[test]
fn monitors_have_independent_door_states() {
    let b = crate::scene::storefronts::testing::batch();
    let kit = b.kit.clone();
    for seed in [21, 22] {
        cctv(&b, v3(0., 0., 0.), 0., seed, Lod::Near, Split::Quad, 0.);
    }
    let m = b.finish();
    let [a, b] = m.signs[..] else {
        panic!("expected one material per device")
    };
    let closed = pixels(&kit, a);
    let other = pixels(&kit, b);
    assert!(!update_cctv(&kit, 21, Split::Quad, 0., 0.));
    let mut previous = closed.clone();
    for i in 1..=4 {
        assert!(update_cctv(&kit, 21, Split::Quad, (i - 1) as f64 / 4., i as f64 / 4.));
        let next = pixels(&kit, a);
        assert!(previous != next);
        previous = next;
    }
    assert!(other == pixels(&kit, b));
    assert!(update_cctv(&kit, 21, Split::Quad, 1., 0.));
    assert!(closed == pixels(&kit, a));
    for key in m.signs {
        kit.drop_sign(key);
    }
    assert!(!update_cctv(&kit, 21, Split::Quad, 1., 0.));
}

type Build<'a> = dyn Fn(&Batch, Vector3, f64, u32, Lod) -> Vector3 + 'a;

/// Each entry is a single object, before a station chooses where to place it.
fn models(mut test: impl FnMut(&str, usize, &Build<'_>)) {
    for low in [false, true] {
        for blue in [false, true] {
            test(&format!("A1-Cabinet-{low}-{blue}"), 600, &|b, p, y, s, l| {
                monitor_sites::cabinet(b, &Frame::new(b, p, y), s, l, blue, low)
            });
        }
    }
    test("A1-Pair", 600, &|b, p, y, s, l| {
        monitor_sites::post(b, &Frame::new(b, p, y), s, l, &[Split::Cars, Split::Quad], true)
    });
    test("A1-Stack", 600, &|b, p, y, s, l| {
        monitor_sites::post(b, &Frame::new(b, p, y), s, l, &[Split::Spare, Split::Quad, Split::Cars], false)
    });
    for rows in [1, 2] {
        test(&format!("A1-Ceiling{rows}"), 600, &|b, p, y, s, l| monitor_sites::ceiling(b, &Frame::new(b, p, y), s, l, rows));
    }
    test("A1-Wide", 600, &|b, p, y, s, l| {
        monitor_sites::wide(b, &Frame::new(b, p, y), s, l)
    });
    test("A1-Hung", 600, &|b, p, y, s, l| {
        monitor_sites::hung(b, &Frame::new(b, p, y), s, l)
    });
    for hood in [false, true] {
        test(&format!("A1-Board{hood}"), 600, &|b, p, y, s, l| monitor_sites::board(b, &Frame::new(b, p, y), s, l, hood));
    }
    test("A1-Status", 600, &|b, p, y, s, l| {
        monitor_sites::status(b, &Frame::new(b, p, y), s, l)
    });
    for split in [Split::Single, Split::Dual, Split::Quad, Split::Spare] {
        test(&format!("A1-{split:?}"), 600, &|b, p, y, s, l| cctv(b, p, y, s, l, split, 0.));
    }
    test("A1-Open", 600, &|b, p, y, s, l| cctv(b, p, y, s + 100, l, Split::Quad, 1.));
    for cars in [4, 6, 8, 10] {
        for (name, kind) in [
            ("Wall", StopMarker::Wall),
            ("Rail", StopMarker::Rail("금천구청")),
            ("Floor", StopMarker::Floor),
            ("Disc", StopMarker::Disc),
        ] {
            test(&format!("A2-{name}-{cars}"), 600, &|b, p, y, s, l| {
                stop_marker(b, p, y, s, l, cars, kind)
            });
        }
        for (name, kind) in [
            ("Door", Boarding::Door { car: 3, door: 2 }),
            ("NoStop", Boarding::NoStop),
            ("Display", Boarding::Display),
        ] {
            test(&format!("A3-{name}-{cars}"), 600, &|b, p, y, s, l| {
                boarding(b, p, y, s, l, cars, kind)
            });
        }
        if cars < 10 {
            test(&format!("A3-Boundary-{cars}"), 600, &|b, p, y, s, l| {
                boarding(b, p, y, s, l, cars, Boarding::Boundary { remaining: 10 - cars })
            });
        }
    }
    use facade::{BrickDetail, PoleCover, brick_detail, guy_guard, pole_cover};
    use street::{Litter, Paving, litter, paving};
    for kind in Paving::ALL {
        test(&format!("D1-{kind:?}"), 600, &|b, p, y, s, l| paving(b, p, y, s, l, kind));
    }
    for kind in Litter::ALL {
        let limit = match kind {
            Litter::TrashBag | Litter::Recycling | Litter::FoodBin => 600,
            _ => 150,
        };
        test(&format!("D2-{kind:?}"), limit, &|b, p, y, s, l| litter(b, p, y, s, l, kind));
    }
    street_sites::samples(&mut test);
    alley::samples(&mut test);
    yard_detail::samples(&mut test);
    belongings::samples(&mut test);
    forecourt_cycles::samples(&mut test);
    forecourt_street::samples(&mut test);
    forecourt_transit::samples(&mut test);
    for cover in [PoleCover::Studded, PoleCover::Hazard] {
        test(&format!("E1-{cover:?}"), 1500, &|b, p, y, s, l| {
            pole_cover(b, p, y, s, l, 0.34, cover)
        });
    }
    test("E1-Guy", 600, &|b, p, y, s, l| guy_guard(b, p, y, s, l, 0.38));
    for example in facade_sites::Example::ALL {
        test(example.name(), example.budget(), &|b, p, y, s, l| {
            facade_sites::sample(b, p, y, s, l, example)
        });
    }
    for detail in [
        BrickDetail::Window,
        BrickDetail::Corner,
        BrickDetail::Patch,
        BrickDetail::Screen,
    ] {
        test(&format!("F1-{detail:?}"), 600, &|b, p, y, s, l| {
            brick_detail(b, p, y, s, l, detail)
        });
    }
}

#[test]
fn every_model() {
    let fixture = crate::scene::storefronts::testing::batch();
    let mut names = std::collections::HashSet::new();
    models(|name, budget, build| {
        assert!(names.insert(name.to_owned()), "duplicate sample {name}");
        let run = |seed, lod, p, yaw| {
            let b = Batch::new(&fixture.course, &fixture.kit, "prop");
            let size = build(&b, p, yaw, seed, lod);
            let model = b.finish();
            (size, model)
        };
        let origin = v3(0., 0., 0.);
        let forecourt =
            name == "D5-Market" || name.starts_with("Cycle-") || name.starts_with("Forecourt-") || name.starts_with("Transit-");
        let portable = forecourt || name.starts_with("Alley-") || name.starts_with("Yard-") || name.starts_with("Bag-");
        for seed in [17, 42] {
            let mut near = 0;
            for lod in [Lod::Near, Lod::Mid] {
                let (size, m) = run(seed, lod, origin, 0.);
                let (again, copy) = run(seed, lod, origin, 0.);
                assert_eq!(size, again);
                assert_eq!(m.draws.len(), copy.draws.len());
                for (a, b) in m.draws.iter().zip(&copy.draws) {
                    assert_eq!(a.material, b.material);
                    assert_eq!(a.instances, b.instances);
                    if portable {
                        let (Shape::Standard(lhs), Shape::Standard(rhs)) = (&a.shape, &b.shape) else {
                            panic!("{name} must use standard geometry")
                        };
                        if name.starts_with("Bag-") {
                            assert!(Arc::ptr_eq(lhs, rhs), "{name} should share its mesh across passengers");
                        } else if !Arc::ptr_eq(lhs, rhs) {
                            // Some wall and wire vertices depend on the anchor.
                            assert_eq!(lhs.indices, rhs.indices, "{name}");
                            assert_eq!(lhs.vertices.len(), rhs.vertices.len(), "{name}");
                            for (x, y) in lhs.vertices.iter().zip(&rhs.vertices) {
                                assert_eq!(
                                    (x.position, x.normal, x.uv, x.color),
                                    (y.position, y.normal, y.uv, y.color),
                                    "{name}"
                                );
                            }
                        }
                    }
                }
                let (count, bounds) = check(name, &m, &fixture.kit, size, origin, 0.);
                let (rot_size, rot) = run(seed, lod, origin, 0.86);
                let (rot_count, rot_bounds) = check(name, &rot, &fixture.kit, rot_size, origin, 0.86);
                assert_eq!(count, rot_count);
                if forecourt {
                    assert_eq!(size, rot_size, "{name} reservation changed with direction");
                    assert!(count > 0, "{name} missing in {lod:?}");
                    for (a, b) in bounds.into_iter().zip(rot_bounds) {
                        assert!((a - b).abs() < 0.01, "{name} local bound {a} -> {b}");
                    }
                }
                if portable {
                    if lod == Lod::Near {
                        near = count;
                    } else {
                        assert!(count <= near, "{name} mid {count} > near {near}");
                    }
                    // Opposite offsets expose fixtures accidentally tied to world coordinates.
                    let sign = if seed == 17 { 1. } else { -1. };
                    let anchor = v3(sign * 11., 2.75, -sign * 7.);
                    let (shift_size, shifted) = run(seed, lod, anchor, -0.86);
                    assert_eq!(size, shift_size, "{name} changed dimensions");
                    let (triangles, shifted_bounds) = check(name, &shifted, &fixture.kit, shift_size, anchor, -0.86);
                    assert_eq!(count, triangles, "{name} changed topology");
                    if count > 0 {
                        for (a, b) in bounds.into_iter().zip(shifted_bounds) {
                            // Round hardware can use a fixed radial tessellation.
                            assert!((a - b).abs() < 0.01, "{name} local bound {a} -> {b}");
                        }
                    }
                    for key in shifted.signs {
                        fixture.kit.drop_sign(key);
                    }
                }
                let limit = if lod == Lod::Near { budget } else { budget / 5 };
                assert!(count <= limit, "{name} {lod:?} {count} > {limit}");
                assert!(count > 0 || lod == Lod::Mid, "{name} has no geometry");
                if seed == 17 {
                    println!("{name} {lod:?} {count} triangles {} draws", m.draws.len());
                }
                for key in m.signs.into_iter().chain(copy.signs).chain(rot.signs) {
                    fixture.kit.drop_sign(key);
                }
            }
        }
    });
}

fn check(name: &str, m: &Model, kit: &Surfaces, size: Vector3, anchor: Vector3, yaw: f64) -> (usize, [f64; 6]) {
    assert!(size.to_array().iter().all(|v| v.is_finite() && *v >= 0.));
    let mut low = [f64::INFINITY; 3];
    let mut high = [f64::NEG_INFINITY; 3];
    let mut count = 0;
    let inv = *Matrix4::new().make_rotation_y(-yaw);
    for d in &m.draws {
        let mat = kit.material(d.material);
        assert!(!mat.name.is_empty());
        let Shape::Standard(g) = &d.shape else {
            panic!("unexpected coach")
        };
        let n = if g.indices.is_empty() {
            g.vertices.len()
        } else {
            g.indices.len()
        };
        assert_eq!(n % 3, 0);
        assert!(g.indices.iter().all(|&i| (i as usize) < g.vertices.len()));
        count += n / 3 * d.instances.len().max(1);
        for i in 0..d.instances.len().max(1) {
            let mat = d.instances.get(i).map_or_else(Matrix4::new, |ins| {
                assert!(ins.color.iter().all(|v| v.is_finite()));
                ins.matrix()
            });
            assert!(mat.elements.iter().all(|v| v.is_finite()));
            for vertex in &g.vertices {
                assert!(
                    vertex
                        .normal
                        .iter()
                        .chain(&vertex.uv)
                        .chain(&vertex.color)
                        .all(|v| v.is_finite())
                );
                let p = *vertex.p().apply_matrix4(mat);
                let v = *v3(p.x - anchor.x, p.y - anchor.y, p.z - anchor.z).apply_matrix4(inv);
                for (j, x) in [v.x, v.y, v.z].into_iter().enumerate() {
                    assert!(x.is_finite(), "{name}");
                    low[j] = low[j].min(x);
                    high[j] = high[j].max(x);
                }
            }
        }
    }
    if count != 0 {
        for (i, dim) in size.to_array().into_iter().enumerate() {
            let extent = high[i] - low[i];
            assert!(extent <= dim + 0.00001, "{name} axis {i} size {extent} > {dim}");
        }
    }
    (count, [low[0], low[1], low[2], high[0], high[1], high[2]])
}

/// Optional mesh dump for side-by-side checks in an external viewer. The
/// output directory must already exist. All maps are generated by this scene.
#[test]
#[ignore]
fn export_views() {
    use crate::material::Lighting;
    use serde_json::json;
    use std::fs;
    let root = std::path::PathBuf::from(std::env::var_os("PROP_VIEWS").expect("set PROP_VIEWS to the output directory"));
    let f = crate::scene::storefronts::testing::batch();
    let export = |name: &str, m: Model| {
        let mut shapes = Vec::new();
        for (id, d) in m.draws.iter().enumerate() {
            let Shape::Standard(g) = &d.shape else { unreachable!() };
            let material = f.kit.material(d.material);
            let texture = material.map.as_ref().map(|t| {
                let Image::Canvas(canvas) = &t.image else {
                    panic!("expected a local drawing")
                };
                let path = format!("{name}-{id}.rgba");
                fs::write(root.join(&path), canvas.pixels().unwrap().as_slice()).unwrap();
                json!([path, canvas.width, canvas.height, t.flip_y])
            });
            let vertices: Vec<_> = g.vertices.iter().map(|v| (v.position, v.uv, v.color)).collect();
            let instances: Vec<_> = d.instances.iter().map(|i| (i.columns, i.color)).collect();
            shapes.push(json!({
                "v":vertices,"i":g.indices,"objects":instances,"texture":texture,
                "unlit":material.lighting==Lighting::Basic,"color":material.color.to_array()
            }));
        }
        fs::write(root.join(format!("{name}.json")), serde_json::to_vec(&shapes).unwrap()).unwrap();
        for key in m.signs {
            f.kit.drop_sign(key);
        }
    };
    models(|name, _, build| {
        let b = Batch::new(&f.course, &f.kit, "prop");
        build(&b, v3(0., 0., 0.), 0., 17, Lod::Near);
        export(name, b.finish());
    });
    for id in [3, 4, 7] {
        for seated in [false, true] {
            let mut m = Model::default();
            let mut d = crate::model::Draw::new(crate::scene::passengers::commuter(id, seated), Mat::BASE);
            d.vertex_colors = true;
            m.push(d);
            export(&format!("R1-{}-{id}", if seated { "Seat" } else { "Walk" }), m);
        }
    }
}

/// End-to-end check using the station builder, including the dynamic texture
/// replacement used by the renderer. Run separately from the mesh checks.
#[test]
#[ignore = "builds complete stations"]
fn station_monitors() {
    use crate::course::Course;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    for (line, dir, stop, count) in [
        ("K2", -1., "219", 3),
        ("K2", -1., "237", 2),
        ("K4", 1., "418", 2),
        ("K2", 1., "237", 0),
    ] {
        let kit = Surfaces::open();
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let (plan, tracks) = departure(&db, line, 0, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        let st = c.stations.iter().find(|s| s.stop.code == stop).unwrap();
        let mut station = Station::new(&c, &kit, st, &net);
        let mut keys: Vec<_> = station
            .model
            .signs
            .iter()
            .copied()
            .filter(|k| kit.material(*k).name.starts_with("platform-monitor-"))
            .collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), count, "{stop}");
        let before: Vec<_> = keys.iter().map(|&k| pixels(&kit, k)).collect();
        assert!(station.update(1., &[]).doors);
        for (k, closed) in keys.iter().zip(&before) {
            assert!(pixels(&kit, *k) != *closed);
        }
        assert!(station.update(0., &[]).doors);
        for (k, closed) in keys.iter().zip(&before) {
            assert!(pixels(&kit, *k) == *closed);
        }
        println!("{} {} {} monitors {}", line, dir, stop, count);
    }
}

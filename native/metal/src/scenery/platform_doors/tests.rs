use super::*;
use crate::{Drive, View, scenery::DoorMotion};
use glam::Vec3;

fn vertex(m: &Mesh, i: u32) -> (Vec3, u32) {
    let words: &[f32] = bytemuck::cast_slice(std::slice::from_ref(&m.vertices[i as usize]));
    (Vec3::from_slice(words), words[6].to_bits())
}

#[test]
fn every_consist_fits_between_both_service_gates() {
    for route in Route::catalog() {
        for stop in &route.stops {
            let mut cursor = ((stop.d - stop.length / 2.) / 5.).round() * 5. + GATE;
            for centre in positions(&route, stop) {
                assert!(centre - LEAF > cursor, "{} {}", route.code, stop.name);
                cursor = centre + LEAF;
            }
            let end = ((stop.d + stop.length / 2.) / 5.).round() * 5. - GATE;
            assert!(end > cursor, "{} {}", route.code, stop.name);
        }
    }
}

#[test]
fn station_builds_pairs_on_every_boarding_face_in_both_directions() {
    let mut checked = 0;
    for route in Route::catalog() {
        for stop in &route.stops {
            let faces = match (route.code.as_str(), stop.code.as_str()) {
                ("K1G", "P144-1") | ("K9X", "912" | "916" | "924" | "928" | "931") => 0,
                ("K7", "709") => 1,
                ("K1" | "K1S" | "K1D" | "K1G", "140") => 4,
                ("K1" | "K1S" | "K1D" | "K1G", "141") => 9,
                ("K2" | "K2S", "211") | ("Kh", "K418") => 4,
                ("K1" | "K1S" | "K1D", "128" | "130" | "131")
                | ("K4", "409" | "449")
                | ("Kj" | "KjD", "U112" | "U113" | "U117")
                | ("K2", "213")
                | ("K2D", "234-1" | "234-3")
                | ("K3", "316" | "327")
                | ("K5", "547")
                | ("K8", "820")
                | ("K9", "912")
                | ("K9X", "913") => 2,
                _ => continue,
            };
            let mut m = Mesh::default();
            if super::super::station(&mut m, &route, stop) {
                leaves(&mut m, &route, stop, 0.);
            }
            let leaves = m
                .glazing
                .chunks_exact(6)
                .filter(|quad| vertex(&m, quad[0]).1 == GLASS | 0x99b9c3)
                .count();
            assert_eq!(
                leaves,
                2 * faces * route.cars * crate::coach::door_centres(&route.code).len(),
                "{} {} {}",
                route.code,
                route.dir,
                stop.name
            );
            let gates = m
                .indices
                .chunks_exact(6)
                .filter(|part| vertex(&m, part[0]).1 == 0x698187)
                .count();
            assert_eq!(gates, 2 * faces * 6);
            checked += 1;
        }
    }
    assert_eq!(checked, 2 * (6 + 1 + 3 + 6 + 3 * 3 + 2 + 2 * 3 + 8 + 3));
}

#[test]
fn active_pair_slides_without_fixed_glass_across_the_opening() {
    for route in Route::catalog().into_iter().filter(|r| r.code == "K2") {
        let stop = route.stops.iter().find(|s| s.code == "213").unwrap();
        let d = positions(&route, stop).next().unwrap();
        let f = route.sample(d);
        let start = ((stop.d - stop.length / 2.) / 5.).round() as i32;
        for road in [0, 1] {
            for opening in [0., 0.5, 1.] {
                let mut m = Mesh::default();
                run(
                    &mut m,
                    &route,
                    stop,
                    road,
                    if road == 0 { 1. } else { -1. },
                    1.13,
                    start..start + 42,
                    |f| super::super::track_axis(f, road) + if road == 0 { 1.61 } else { -1.61 },
                );
                if road == 0 {
                    leaves(&mut m, &route, stop, opening);
                }
                let mut gap = f32::INFINITY;
                for quad in m.glazing.chunks_exact(6) {
                    let mut lo = f32::INFINITY;
                    let mut hi = f32::NEG_INFINITY;
                    for &i in quad {
                        let z = (vertex(&m, i).0 - f.p).dot(f.f);
                        lo = lo.min(z);
                        hi = hi.max(z);
                    }
                    assert!(lo > 0. || hi < 0.);
                    gap = gap.min(lo.abs()).min(hi.abs());
                }
                let expected = 0.062 + if road == 0 { opening * LEAF } else { 0. };
                assert!((gap - expected.min(LEAF)).abs() < 0.04, "{gap}");
            }
        }
    }
}

#[test]
fn manual_and_automatic_doors_follow_only_the_stopped_train() {
    let route = Route::catalog()
        .into_iter()
        .find(|r| r.code == "K2")
        .unwrap();
    let stop = &route.stops[1];
    let mut drive = Drive::new(stop);
    let mut motion = DoorMotion::default();
    motion.update(&drive, &route);
    drive.clock = 86399.9;
    drive.toggle_doors(&route);
    motion.update(&drive, &route);
    assert!(motion.moving(&drive) && motion.opening() < 0.2);
    drive.advance(&route, 0.3);
    motion.update(&drive, &route);
    assert!((motion.at(stop.d) - 0.5).abs() < 0.001);
    assert_eq!(motion.at(route.stops[2].d), 0.);
    drive.paused = true;
    drive.advance(&route, 5.);
    motion.update(&drive, &route);
    assert!(!motion.moving(&drive));
    assert!((motion.opening() - 0.5).abs() < 0.001);
    drive.paused = false;
    drive.advance(&route, 0.5);
    motion.update(&drive, &route);
    assert_eq!(motion.opening(), 1.);
    assert!(!motion.moving(&drive));
    drive.toggle_doors(&route);
    motion.update(&drive, &route);
    drive.advance(&route, 0.8);
    motion.update(&drive, &route);
    assert_eq!(motion.opening(), 0.);
    drive.position = route.stops[2].d as f64;
    drive.speed = 1.;
    motion.update(&drive, &route);
    drive.speed = 0.;
    drive.toggle_door_mode(&route);
    motion.update(&drive, &route);
    assert!(drive.doors && motion.moving(&drive));
    drive.advance(&route, 1.);
    motion.update(&drive, &route);
    assert_eq!(motion.opening(), 1.);
    drive.advance(&route, drive.dwell);
    motion.update(&drive, &route);
    assert!(!drive.doors && motion.moving(&drive));
    drive.advance(&route, 0.8);
    motion.update(&drive, &route);
    assert_eq!(motion.opening(), 0.);
}

#[test]
fn detailed_stations_have_clear_openings_and_a_closed_opposite_face() {
    let mut count = 0;
    for route in Route::catalog() {
        for stop in &route.stops {
            let glass_top = match (route.code.as_str(), stop.code.as_str()) {
                ("K1" | "K1S" | "K1D", "128" | "130" | "131")
                | ("K1" | "K1S" | "K1D" | "K1G", "140" | "141")
                | ("K2D", "234-1" | "234-3")
                | ("K3", "316")
                | ("K4", "409" | "449")
                | ("Kj" | "KjD", "U112" | "U113" | "U117") => 3.45 - 0.07,
                ("K2", "212") => 1.13 + 1.55, // top of glass below the 1.65 m drive hood
                ("Ka", "I110") => 1.13 + 2.33,
                ("Ke", "A10") => 1.13 + 2.30,
                ("KoS", "X108") => 1.13 + 2.23,
                _ => continue,
            };
            count += 1;
            let mut fixed = Mesh::default();
            assert!(super::super::station(&mut fixed, &route, stop));
            let mut closed = Mesh::default();
            let mut open = Mesh::default();
            let yard = super::super::k1_sindorim_guro::faces(&route, stop);
            leaves(&mut closed, &route, stop, 0.);
            leaves(&mut open, &route, stop, 1.);
            assert_eq!(closed.glazing.len(), positions(&route, stop).count() * 12);
            assert_eq!(open.glazing, closed.glazing);
            assert_eq!(open.indices, closed.indices);
            for centre in positions(&route, stop) {
                let f = route.sample(centre);
                let hits = |mesh: &Mesh, x: f32| {
                    mesh.glazing
                        .chunks_exact(6)
                        .filter(|quad| {
                            let a = vertex(mesh, quad[0]).0 - f.p;
                            let b = vertex(mesh, quad[2]).0 - f.p;
                            ((a + b).dot(f.r) * 0.5 - x).abs() < 0.15
                                && a.dot(f.f).min(b.dot(f.f)) < 0.25
                                && a.dot(f.f).max(b.dot(f.f)) > 0.25
                                && a.dot(f.up).min(b.dot(f.up)) < 2.
                                && a.dot(f.up).max(b.dot(f.up)) > 2.
                        })
                        .count()
                };
                let x = stop.side * 1.77;
                assert_eq!(hits(&fixed, x), 0, "fixed glass at {}", stop.name);
                if yard.is_empty() {
                    assert_eq!(
                        hits(&fixed, super::super::offset(f) - x),
                        1,
                        "opposite {}",
                        stop.name
                    );
                } else {
                    for face in &yard[1..] {
                        let panel = face.edge + face.side * 0.16;
                        assert_eq!(hits(&fixed, panel), 1, "inactive {} at {panel}", stop.name);
                    }
                }
                assert_eq!(hits(&closed, x), 1);
                assert_eq!(hits(&open, x), 0);
                let top = closed
                    .glazing
                    .iter()
                    .map(|&i| vertex(&closed, i).0 - f.p)
                    .filter(|v| v.dot(f.f).abs() < 1.)
                    .map(|v| v.dot(f.up))
                    .fold(0., f32::max);
                assert!((top - glass_top).abs() < 0.015);
            }
        }
    }
    assert_eq!(count, 2 * (4 + 3 * 3 + 2 + 2 * 3 + 8 + 3));
}

#[test]
#[ignore = "Metal GPU; set METAL_PSD_CAPTURE_DIR for visual review"]
fn metal_platform_cycle() {
    let out = std::path::PathBuf::from(std::env::var_os("METAL_PSD_CAPTURE_DIR").unwrap());
    let runs = std::sync::Arc::new(Route::catalog());
    let mut renderer = crate::render::Renderer::new(None, 800, 450);
    for (key, route) in runs.iter().enumerate() {
        let codes: &[&str] = match route.code.as_str() {
            "K1" => &["128", "130", "131"],
            "K2D" => &["234-1", "234-3"],
            "K3" => &["316"],
            "K4" => &["409", "449"],
            "Kj" => &["U112", "U113", "U117"],
            "K2" => &["209", "212", "213"],
            "Ka" => &["I110"],
            "Ke" => &["A10"],
            "KoS" => &["X108"],
            "Kh" => &["K418"],
            "Km" => &["G100"],
            _ => continue,
        };
        for &code in codes {
            let index = route.stops.iter().position(|s| s.code == code).unwrap();
            let stop = &route.stops[index];
            let door = positions(route, stop)
                .nth(13)
                .unwrap_or_else(|| positions(route, stop).next().unwrap());
            let f = route.sample(door);
            let mut drive = Drive::new(stop);
            drive.view(View::Platform);
            drive
                .capture_from(
                    f.at(stop.side * 4.1, 2.65, -1.6),
                    f.at(stop.side * 1.75, 2.42, 0.),
                )
                .unwrap();
            drive.hud = false;
            drive.start_time(720);
            let file = |name: &str| out.join(format!("{code}-{}-{name}.png", route.dir));
            for (name, toggle, dt) in [
                ("closed", false, 0.8),
                ("start", true, 0.),
                ("half", false, 0.4),
                ("open", false, 0.4),
                ("closing", true, 0.),
                ("shut", false, 0.8),
            ] {
                if toggle {
                    drive.toggle_doors(route);
                }
                drive.advance(route, dt);
                renderer.draw(&runs, key, &drive, (key, index), Some(&file(name)), None);
            }
            assert_ne!(
                std::fs::read(file("closed")).unwrap(),
                std::fs::read(file("open")).unwrap()
            );
        }
    }
}

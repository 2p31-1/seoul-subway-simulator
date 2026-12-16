//! Gangbyeon–Jamsillaru. The blue plate girders are below the deck:
//! https://commons.wikimedia.org/wiki/File:Jamsil_Railway_Bridge1.jpg
use super::*;

pub(super) fn contains(code: &str, a: Frame, b: Frame) -> bool {
    // The K2 eastern span from src/scene/bridges.ts, measured on the
    // shared track axis so reversing the service keeps the same banks.
    code == "K2" && on_span((axis(a) + axis(b)) * 0.5)
}

fn on_span(p: Vec3) -> bool {
    (10450.0..10980.).contains(&p.x) && (3710.6..4692.).contains(&p.z)
}

// The southern end of the blue girders isn't the end of the viaduct.
// Olympic-daero (street 7345) runs underneath the approach. The 64 m DEM
// blends the two decks, which otherwise lifts the road above the train.
fn south_bank(x: f32, z: f32) -> f32 {
    (x - 10969.).abs().max((z - 4702.).abs())
}

pub(super) fn approach(f: Frame) -> bool {
    let p = axis(f);
    south_bank(p.x, p.z) < 120. && f.f.z.abs() > 0.85
}

pub(super) fn ground(x: f32, z: f32, grade: f32) -> f32 {
    // Leave room for the 3.8 m road lift and blend back beyond the
    // crossing, including the terrain vertices on both sides of the road.
    let fade = ((south_bank(x, z) - 55.) / 65.).clamp(0., 1.);
    grade - (grade - 11.5).max(0.) * (1. - fade)
}

pub(super) fn bridge(m: &mut Mesh, a: Frame, b: Frame, index: i32) {
    // Inner check rails from way.ts::metroViaduct, below the running heads.
    // Share the same cross sections as track(), including the return road.
    for track in [0., 1.] {
        for rail in [-0.498, 0.498] {
            let x = offset(a) * track + rail - 0.045;
            let u = offset(b) * track + rail - 0.045;
            for dx in [0., 0.09] {
                strip(m, a, b, x + dx, u + dx, -0.18, -0.18, 0., 0.128, 0x714835);
            }
            strip(m, a, b, x, u, -0.052, -0.052, 0.09, 0., 0x926c51);
        }
    }
    let half = (axis(b) - axis(a)) * 0.5;
    for side in [-1., 1.] {
        // The west (Sincheon-bound) lane is now a cycleway. The road
        // and path widths follow src/scene/seoul-bridges.ts.
        let cycle = side * a.r.x < 0.;
        let edge = |f: Frame| offset(f) * 0.5 + side * width(f);
        let (x, u) = (edge(a), edge(b));
        let mut band = |dx: f32, y, w: f32, h, color| {
            let lateral = side * dx;
            strip(m, a, b, x + lateral, u + lateral, y, y, side * w, h, color);
        };
        let surface = if cycle { 0x985f54 } else { ASPHALT | 0x626367 };
        band(0., 0.64, 4.8, 0., surface);
        // Raise the maintenance walk from the generic viaduct shelf.
        band(-0.84, -0.49, 0., 0.55, 0x837e72);
        band(-0.84, 0.06, 0.76, 0., 0xada9a2);
        band(-0.08, 0.06, 0., 0.76, 0x396691);
        band(-0.08, 0.82, 0.16, 0., 0x738596);
        band(0.08, 0.64, 0., 0.18, 0x396691);
        band(0., -1.53, 4.8, 0., 0x455a62);
        // Recess the blue web between its flanges. The pale vertical
        // stiffeners in the side photograph follow the existing 5 m bays.
        band(4.8, -1.53, 0.16, 0.08, 0x254965);
        band(4.8, -1.45, 0.16, 0., 0x598fb4);
        band(4.8, -1.45, 0., 1.52, 0x398fc3);
        band(4.8, 0.07, 0.16, 0., 0x233f59);
        band(4.96, 0.07, -0.16, 0.16, 0x487a99);
        band(4.8, 0.23, 0., 1.05, CONCRETE);
        band(4.58, 0.64, 0., 0.64, 0xaaa99f);
        band(4.58, 1.28, 0.22, 0., 0xbab9ae);
        if cycle {
            band(1.7, 0.66, 0.09, 0., 0xe8d8ac);
        } else {
            for dx in [0.55, 4.15] {
                band(dx, 0.66, 0.11, 0., 0xe1dfce);
            }
        }
        // Low white rails leave the river visible above the adjacent decks.
        for y in [0.94, 1.31, 1.67] {
            band(0.14, y, 0., 0.075, 0xe6e6dc);
        }
        band(4.68, 1.63, 0., 0.08, 0xdadcd8);
        let rib = [x + side * 4.88, -0.69, 0.];
        block(m, a, rib, [0.16, 1.52, 0.13], 0xb1bebe);
        let mut mark = |l, r, y, start, end, color| {
            let p = |dx, t| {
                a.at(x + side * dx, y, 0.)
                    .lerp(b.at(u + side * dx, y, 0.), t)
            };
            m.quad(p(l, start), p(l, end), p(r, end), p(r, start), color);
        };
        if cycle {
            mark(3.1, 3.19, 0.66, 0.25, 0.75, 0xe8d8ac);
        }
        for t in [1_f32 / 6., 0.5, 5. / 6.] {
            mark(-0.84, -0.08, 0.066, t - 0.003, t + 0.003, 0x4c4840);
        }
        // Only close a section facing an off-span bay, never a tile seam.
        for (f, end, step) in [(a, x, -half), (b, u, half)] {
            if on_span(axis(f) + step) {
                continue;
            }
            let p = |dx, y| f.at(end + side * dx, y, 0.);
            let mut face = |l, r, lo, hi| {
                m.quad(p(l, lo), p(r, lo), p(r, hi), p(l, hi), CONCRETE);
            };
            face(0., 4.8, -1.53, 0.64);
            face(-0.84, 0., -0.49, 0.06);
            face(4.58, 4.8, 0.64, 1.28);
            face(-0.08, 0., 0.06, 0.64);
            face(-0.08, 0.08, 0.64, 0.82);
        }
        for dx in [0.14, 4.68] {
            let p = a.at(x + side * dx, 1.18, 0.);
            let q = b.at(u + side * dx, 1.18, 0.);
            for centre in [p, (p + q) * 0.5] {
                let half = a.up * 0.54;
                m.beam(centre - half, centre + half, 0.08, 0.08, 0xdadcd8);
            }
        }
        // Extend the standard paired pier cap under the outboard girders.
        if index.rem_euclid(8) == 0 {
            let cap = [x + side * 2.2, -2.04, 0.];
            block(m, a, cap, [4.4, 1.21, 2.73], 0x96948b);
            let pole = x + side * 4.65;
            block(m, a, [pole, 5.04, 0.], [0.13, 7.6, 0.13], STEEL);
            let tip = pole - side * 1.65;
            m.beam(a.at(pole, 8.78, 0.), a.at(tip, 9.28, 0.), 0.1, 0.1, STEEL);
            block(m, a, [tip, 9.25, 0.], [0.76, 0.14, 0.29], LIT | 0xffefd7);
        }
    }
}

#[test]
fn olympic_daero_passes_below_the_south_approach() {
    let atlas = Atlas::load();
    let street = atlas.roads[&tile(10981., 4692.)]
        .iter()
        .find(|row| row.0[..4] == [10981., 4692., 10949., 4719.])
        .unwrap();
    for route in Route::catalog().iter().filter(|r| r.code == "K2") {
        let stop = |code| route.stops.iter().find(|s| s.code == code).unwrap().d;
        let land = Land {
            atlas: &atlas,
            samples: (0..90)
                .map(|i| route.sample(stop("214") + (i * 20 * route.dir) as f32))
                .collect(),
            campus: None,
            konkuk: Some(route.sample(stop("212"))),
        };
        let mut mesh = Mesh::default();
        road(&mut mesh, &land, &street.0);
        let (rail, _) = land.nearest(10969., 4702.);
        assert!(land.raised(rail));
        for v in &mesh.vertices[..4] {
            assert!(v.position[1] < rail.p.y - 6.);
        }
    }
}

#[test]
fn jamsil_closes_only_the_two_approaches_in_both_directions() {
    let mut directions = 0;
    for route in Route::catalog().iter().filter(|r| r.code == "K2") {
        directions += 1;
        let mut ends = Vec::new();
        for i in 0..(route.length / 5.) as i32 {
            let d = i as f32 * 5.;
            let (a, b) = (route.sample(d), route.sample(d + 5.));
            if !contains(&route.code, a, b) {
                continue;
            }
            let mut m = Mesh::default();
            bridge(&mut m, a, b, i);
            assert!(m.indices.len() / 3 < 400);
            for f in [a, b] {
                // Count full-width road/path end faces, not longitudinal strips.
                let faces = m.vertices.chunks_exact(4).filter(|quad| {
                    let p = |k: usize| Vec3::from_array(quad[k].position);
                    (p(0) - p(1)).dot(f.r).abs() > 4.
                        && (p(1) - p(2)).dot(f.up).abs() > 2.
                        && (p(0) - f.p).dot(f.f).abs() < 0.01
                });
                match faces.count() {
                    0 => (),
                    2 => ends.push(axis(f).z),
                    n => panic!("unexpected {n} faces at {d}"),
                }
            }
        }
        ends.sort_by(f32::total_cmp);
        assert_eq!(ends.len(), 2);
        assert!((ends[0] - 3710.6).abs() < 2.5 && (ends[1] - 4692.).abs() < 2.5);
    }
    assert_eq!(directions, 2);
}

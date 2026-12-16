//! Platform views in docs/photo-audit/k1.md (143, 160, P144-1).
//! Approximate the visible bays, not track spacing or screen-door coverage.
use super::{
    Frame, LIT, Mesh, Route, Stop, block, circle_column, level, nameplate, strip, suspended_sign,
};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Layout {
    Gaebong,
    Dongincheon,
    Gwangmyeong,
}

pub(super) fn layout(route: &str, code: &str) -> Option<Layout> {
    match (route, code) {
        ("K1", "143") => Some(Layout::Gaebong),
        ("K1", "160") => Some(Layout::Dongincheon),
        ("K1G", "P144-1") => Some(Layout::Gwangmyeong),
        _ => None,
    }
}

// Pale acoustic panels, inset joints and a stainless kick plate. The plinth
// behind the first row already reaches one metre above platform level.
pub(super) fn wall(m: &mut Mesh, a: Frame, b: Frame, x: f32, side: f32, floor: f32, roof: f32) {
    let inner = x - side * 0.04;
    strip(
        m,
        a,
        b,
        x,
        x,
        floor + 1.,
        floor + 1.,
        0.,
        roof - floor - 1.,
        0xaeb8bb,
    );
    strip(m, a, b, inner, inner, floor, floor, 0., 0.24, 0x7f9096);
    for row in 0..4 {
        let y = floor + 0.26 + row as f32 * 0.94;
        for col in 0..4 {
            let at = |f: Frame| f.at(inner, y, 0.);
            let p = at(a).lerp(at(b), col as f32 * 0.25 + 0.003);
            let q = at(a).lerp(at(b), (col + 1) as f32 * 0.25 - 0.003);
            m.quad(p, q, q + b.up * 0.91, p + a.up * 0.91, 0xe5e5e0);
        }
    }
}

impl Layout {
    pub(super) fn bay(
        self,
        m: &mut Mesh,
        route: &Route,
        stop: &Stop,
        a: Frame,
        b: Frame,
        edge: f32,
        side: f32,
        deck: f32,
        floor: f32,
        bay: i32,
    ) {
        let x = |t| edge + side * t;
        let run = |m: &mut Mesh, t, y, w, h, color| {
            m.beam(a.at(x(t), y, 0.), b.at(x(t), y, 0.), w, h, color);
        };
        let post = bay % 2 == 0;
        if self == Self::Gwangmyeong {
            let ceiling = floor + 3.86;
            level(m, a, b, x(0.25), x(deck), ceiling, 0xe5e0d3);
            for t in [0.36, 3.65, deck - 0.33] {
                run(m, t, ceiling - 0.09, 0.31, 0.19, 0x446689);
            }
            if post {
                block(
                    m,
                    a,
                    [x(deck * 0.5), ceiling - 0.05, 0.],
                    [deck, 0.1, 0.16],
                    0x446689,
                );
                circle_column(m, a, x(3.65), floor, 0.29, ceiling - floor, 0xd5dad8);
                circle_column(m, a, x(3.65), floor, 0.31, 0.25, 0x75848a);
            }
            for z in [1.25, 3.75] {
                block(
                    m,
                    a,
                    [x(2.18), ceiling - 0.04, z],
                    [0.62, 0.09, 0.43],
                    LIT | 0xfff9db,
                );
            }
            if bay % 8 == 4 {
                nameplate(m, route, stop, a, x(deck - 0.11), side, false);
            }
            if bay % 8 == 3 {
                // Blue projecting wayfinding board on a dark round upright.
                let centre = x(deck - 1.49);
                let y = floor + 2.67;
                circle_column(m, a, x(deck - 0.19), floor, 0.072, y - floor, 0x495364);
                block(m, a, [centre, y, 0.], [2.74, 0.57, 0.13], 0x275ba3);
                for face in [-1., 1.] {
                    crate::fonts::lettering(
                        m,
                        crate::fonts::station(&route.code, a.tunnel),
                        "전철 타는 곳",
                        a.at(centre, y, -face * 0.074),
                        a.r * face,
                        a.up,
                        2.33,
                        0.29,
                        LIT | 0xf3f7ff,
                        24.,
                    );
                }
            }
            if bay % 4 == 1 {
                let seat = x(deck - 0.43);
                block(
                    m,
                    a,
                    [seat, floor + 0.44, 2.5],
                    [0.49, 0.07, 1.86],
                    0xb09d81,
                );
                for z in [1.8, 3.2] {
                    block(m, a, [seat, floor + 0.21, z], [0.43, 0.42, 0.065], 0x889193);
                }
            }
            return;
        }

        // Gaebong has a raised ridge. Dongincheon's wings rise from the
        // central posts, with intermittent translucent roof panels.
        let gaebong = self == Self::Gaebong;
        let steel = if gaebong { 0xbcb6a1 } else { 0x39779c };
        let centre = deck * 0.5;
        let height = |t: f32| {
            let span = (t - centre).abs();
            floor
                + if gaebong {
                    4.96 - span * 0.14
                } else {
                    3.97 + span * 0.19
                }
        };
        for end in [-0.24, deck - 0.24] {
            let rise = height(end) - height(centre);
            strip(
                m,
                a,
                b,
                x(centre),
                x(centre),
                height(centre),
                height(centre),
                side * (end - centre),
                rise,
                if gaebong {
                    0x386493
                } else if bay % 3 == 1 {
                    crate::mesh::GLASS | 0x8edcd1
                } else {
                    0x858680
                },
            );
            m.beam(
                a.at(x(centre), height(centre) - 0.17, 0.),
                a.at(x(end), height(end) - 0.17, 0.),
                0.17,
                0.33,
                steel,
            );
            for u in [0.35, 0.7, 1.] {
                let t = centre + (end - centre) * u;
                run(m, t, height(t) - 0.065, 0.1, 0.13, steel);
            }
        }
        run(m, centre, height(centre) - 0.17, 0.34, 0.34, steel);
        // On the measured 8.9 m island (not the former half-gap deck) 0.30
        // keeps the 0.4 m post foot clear of the 2.32 m paving band.
        let positions: &[f32] = if gaebong { &[0.3, 0.7] } else { &[0.5] };
        if post {
            for &fraction in positions {
                let t = deck * fraction;
                let h = height(t) - floor - 0.22;
                if gaebong {
                    block(m, a, [x(t), floor + h * 0.5, 0.], [0.29, h, 0.32], 0x638072);
                    block(m, a, [x(t), floor + 1.24, 0.], [0.3, 0.12, 0.33], 0x9d5746);
                } else {
                    circle_column(m, a, x(t), floor, 0.19, h, 0x2675a7);
                }
                block(m, a, [x(t), floor + 0.11, 0.], [0.4, 0.22, 0.44], 0x5e6664);
                for delta in [-1.2, 1.2] {
                    m.beam(
                        a.at(x(t), floor + h - 0.77, 0.),
                        a.at(x(t + delta), height(t + delta) - 0.24, 0.),
                        0.12,
                        0.13,
                        steel,
                    );
                }
            }
        }
        for t in [1.64, deck - 1.64] {
            run(m, t, height(t) - 0.24, 0.19, 0.24, steel);
            block(
                m,
                a,
                [x(t), height(t) - 0.39, 2.5],
                [0.16, 0.07, 4.42],
                LIT | 0xfafbe9,
            );
        }
        if bay % 8 == 3 {
            let rods = [0.85, 2.93].map(|t| (x(t), height(t)));
            suspended_sign(m, route, stop, a, x(1.89), floor + 2.88, 1.64, rods, false);
        }
        if bay % 8 == 4 {
            nameplate(m, route, stop, a, x(deck * positions[0] - 0.21), side, true);
        }
    }
}

#[test]
fn supports_clear_the_directional_paving_in_both_directions() {
    let mut checked = 0;
    for route in Route::catalog() {
        for stop in &route.stops {
            let Some(layout) = layout(&route.code, &stop.code) else {
                continue;
            };
            let a = route.sample(stop.d);
            let b = route.sample(stop.d + 5.);
            let island = stop.side == a.side && a.gap >= 6.;
            assert_eq!(island, layout != Layout::Gwangmyeong);
            assert_eq!(a.tunnel, !island);
            // Check the station dispatcher too: a standalone bay cannot detect
            // a second generic island roof or a missing row of signs.
            let mut station_mesh = Mesh::default();
            super::station(&mut station_mesh, &route, stop);
            let mut panels = 0;
            let mut boards = 0;
            for quad in station_mesh.vertices.chunks_exact(4) {
                let words: &[u32] = bytemuck::cast_slice(&quad[..1]);
                match words[6] {
                    0x77766f if island => panic!("duplicate roof at {}", stop.name),
                    0x386493 if layout == Layout::Gaebong => panels += 1,
                    c if layout == Layout::Dongincheon
                        && (c == 0x858680 || c == crate::mesh::GLASS | 0x8edcd1) =>
                    {
                        panels += 1
                    }
                    0xe5e0d3 if !island => panels += 1,
                    0x22272e | 0x275ba3 => boards += 1,
                    _ => {}
                }
            }
            let bays = (stop.length / 5.).round() as usize;
            assert_eq!(panels, bays * if island { 4 } else { 2 }, "{}", stop.name);
            assert_eq!(boards, (3..bays).step_by(8).count() * 12, "{}", stop.name);
            // Twin islands (Gaebong, Dongincheon) pass one whole island.
            let deck = match super::k1_gyeongin::Twin::at(&route, stop) {
                Some(twin) => 2. * twin.deck(),
                None if island => a.gap * 0.5 - 1.61,
                None => 6.01,
            };
            for side in [-1., 1.] {
                let mut m = Mesh::default();
                let edge = side * 1.61;
                layout.bay(&mut m, &route, stop, a, b, edge, side, deck, 1.13, 4);
                let mut feet = Vec::new();
                for vertex in &m.vertices {
                    let p =
                        glam::Vec3::from_slice(bytemuck::cast_slice(std::slice::from_ref(vertex)));
                    let local = p - a.p;
                    if local.dot(a.up) < 1.2 {
                        let inset = (local.dot(a.r) - edge) * side;
                        assert!(inset > 2.32 && inset < deck);
                        feet.push(inset);
                    }
                }
                assert!(!feet.is_empty());
                let spread = feet.iter().copied().reduce(f32::max).unwrap()
                    - feet.iter().copied().reduce(f32::min).unwrap();
                assert_eq!(spread > 1., layout == Layout::Gaebong);
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 6);
}

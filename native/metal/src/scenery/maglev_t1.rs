//! Kp 101, 2016-02-03, looking from the ticket barriers (R5-C8):
//! https://commons.wikimedia.org/wiki/File:Incheon_Airport_Maglev_Station_Platform.jpg
//! Original JPEG SHA-256: 5ceae8f46646dfda3cece20669820b652e5867dff9e3feba03e96a60b998d735
//! The photograph establishes the glazing, white ribs, high tiled ceiling and
//! blue gates, not the track plan. Fit estimated dimensions to the two existing
//! side platforms; the shared station builder still owns paving and PSDs.

use super::{CAST, Frame, GRANITE, LIT, Mesh, REFLECT, Route, Stop, block, level, offset, strip};
use crate::mesh::GLASS;
use std::ops::Range;

const WHITE: u32 = 0xf4f5f3;
const SILVER: u32 = REFLECT | 0xb5bfc4;
const BLUE: u32 = 0x284fa7;
const GLASS_WALL: u32 = GLASS | 0x75b2b6;
const CROWN: f32 = 10.8;
const EAVE: f32 = 7.4;
const PORTAL: f32 = 4.65;
const EXTENSION: i32 = 3;

pub(super) fn hall(m: &mut Mesh, route: &Route, stop: &Stop, bays: Range<i32>, floor: f32) {
    // Use the same rounded boundaries as the shared decks. The concourse
    // always extends away from 102, including on the inbound route.
    let dir = route.dir;
    let entry = if dir > 0 { bays.start } else { bays.end };
    let n = bays.len() as i32;
    let half = route.sample(stop.d).gap * 0.5;
    let wall = half + 1.61 + 6.01;
    let frame = |i| {
        let mut f = route.sample(((entry + dir * i) * 5) as f32);
        f.p = f.at(offset(f) * 0.5, 0., 0.);
        f
    };
    // Carry the envelope beyond the stopping point: the leading cab should
    // see a short covered approach, not a portal flush with the last PSD.
    let first = -EXTENSION;
    let last = n + EXTENSION;
    for i in first..last {
        let (a, b) = (frame(i), frame(i + 1));
        let end = if i == first {
            Some(a)
        } else if i + 1 == last {
            Some(b)
        } else {
            None
        };
        if !(0..n).contains(&i) {
            level(m, a, b, -wall, wall, -0.7, 0x83888a);
        }
        for s in [-1., 1.] {
            let x = s * wall;
            // A recessed backing keeps the curtain wall looking into the
            // airport interior rather than through to the generated skyline.
            strip(
                m,
                a,
                b,
                x + s * 0.44,
                x + s * 0.44,
                -1.47,
                -1.47,
                0.,
                EAVE + 1.47,
                CAST | 0x56737c,
            );
            strip(m, a, b, x, x, floor, floor, 0., EAVE - floor, GLASS_WALL);
            level(m, a, b, x, x + s * 0.44, EAVE, WHITE);
            if let Some(f) = end {
                block(m, f, [x + s * 0.22, 4.2, 0.], [0.45, 6.43, 0.12], SILVER);
            }
            strip(m, a, b, x, x, -1.47, -1.47, 0., floor + 1.47, 0x9ba2a3);
            for y in [floor + 0.1, 2.16, 4.22, 6.34] {
                m.beam(a.at(x, y, 0.), b.at(x, y, 0.), 0.11, 0.073, SILVER);
            }
            for z in [0., 2.5] {
                block(m, a, [x, 4.2, z * dir as f32], [0.16, 6.43, 0.095], SILVER);
            }
            // Quarter-ellipse haunches join the walls to one continuous
            // ceiling over the guideways. Light ribbons follow its curvature.
            let profile = |j: i32| {
                let angle = j as f32 * std::f32::consts::FRAC_PI_2 / 8.;
                (x * angle.sin(), EAVE + (CROWN - EAVE) * angle.cos())
            };
            for j in 0..8 {
                let ((u, h), (v, k)) = (profile(j), profile(j + 1));
                strip(m, a, b, u, u, h, h, v - u, k - h, 0xf9f6ed);
                m.beam(
                    a.at(u, h - 0.04, 0.),
                    a.at(v, k - 0.04, 0.),
                    0.075,
                    0.08,
                    0xb3aeaa,
                );
                if j == 1 || j == 4 {
                    let lamp = |f: Frame| f.at(u, h - 0.095, 0.);
                    m.beam(lamp(a), lamp(b), 0.23, 0.055, LIT | 0xfff2d9);
                }
                if let Some(f) = end {
                    m.quad(
                        f.at(u, PORTAL, 0.),
                        f.at(v, PORTAL, 0.),
                        f.at(v, k, 0.),
                        f.at(u, h, 0.),
                        CAST | 0x67828b,
                    );
                }
            }
            if i < 0 {
                let edge = s * (half + 1.61);
                level(m, a, b, edge, x, floor, GRANITE | 0xe2e1dc);
                strip(m, a, b, edge, edge, -0.7, -0.7, 0., floor + 0.7, 0x879295);
                strip(
                    m,
                    a,
                    b,
                    edge,
                    edge,
                    floor,
                    floor,
                    0.,
                    PORTAL - floor,
                    GLASS_WALL,
                );
                m.beam(
                    a.at(edge, PORTAL, 0.),
                    b.at(edge, PORTAL, 0.),
                    0.14,
                    0.12,
                    WHITE,
                );
                block(
                    m,
                    a,
                    [edge, (floor + PORTAL) * 0.5, 0.],
                    [0.14, PORTAL - floor, 0.14],
                    SILVER,
                );
            } else if i < n {
                bow(m, a, b, s, half, floor);
            }
        }
    }
    for s in [-1., 1.] {
        entrance(m, frame(0), s, half, floor, dir as f32);
    }
    end_wall(m, frame(first), wall, 0.);
    end_wall(m, frame(last), wall, half + 1.61);
}

fn end_wall(m: &mut Mesh, f: Frame, wall: f32, opening: f32) {
    // Only the 102 end has a train portal. Keep the entire vehicle envelope
    // open below the lintel, including the gap between the two guideways.
    for s in [-1., 1.] {
        let x = s * (opening + wall) * 0.5;
        block(
            m,
            f,
            [x, (PORTAL - 1.47) * 0.5, 0.],
            [wall - opening, PORTAL + 1.47, 0.2],
            CAST | 0x536b74,
        );
        for j in 0..4 {
            if s < 0. && opening == 0. && j == 0 {
                continue;
            }
            let u = s * (opening + (wall - opening) * j as f32 / 4.);
            block(m, f, [u, 2.82, 0.], [0.11, 3.66, 0.26], SILVER);
        }
    }
    for y in [PORTAL, 6.1, 7.35] {
        block(m, f, [0., y, 0.], [wall * 2., 0.14, 0.29], WHITE);
    }
    for i in -4..=4 {
        let x = wall * i as f32 / 5.;
        let h = EAVE + (CROWN - EAVE) * (1. - (x / wall).powi(2)).sqrt();
        block(
            m,
            f,
            [x, (PORTAL + h) * 0.5, 0.],
            [0.12, h - PORTAL, 0.2],
            SILVER,
        );
    }
}

fn entrance(m: &mut Mesh, f: Frame, s: f32, half: f32, floor: f32, dir: f32) {
    let x = |inset: f32| s * (half + 1.61 + inset);
    // Stainless fare cabinets with blue reader caps. Leave the directional
    // paving at 2.01–2.32 m clear through the accessible lane.
    for u in [0.45, 1.46, 2.86, 3.96, 5.06] {
        block(
            m,
            f,
            [x(u), floor + 0.48, -dir * 0.85],
            [0.28, 0.96, 1.32],
            SILVER,
        );
        block(
            m,
            f,
            [x(u), floor + 0.99, -dir * 0.85],
            [0.31, 0.09, 1.35],
            BLUE,
        );
        block(
            m,
            f,
            [x(u), floor + 1.04, -dir * 1.26],
            [0.18, 0.02, 0.27],
            0x233244,
        );
        block(
            m,
            f,
            [x(u), floor + 0.81, -dir * 1.52],
            [0.16, 0.07, 0.035],
            LIT | 0x70efbd,
        );
    }
}

fn bow(m: &mut Mesh, a: Frame, b: Frame, s: f32, half: f32, floor: f32) {
    // White bows spring from the glazed platform backs, returning above
    // head height. Their feet stay outside the tactile path and door travel.
    let x = s * (half + 1.61 + 3.16);
    let p = |j: i32| {
        let t = j as f32 * std::f32::consts::FRAC_PI_2 / 8.;
        a.at(x + s * 2.68 * t.cos(), floor + 4.68 * t.sin(), 0.)
    };
    for j in 0..8 {
        let overlap = (p(j + 1) - p(j)).normalize() * 0.025;
        m.beam(p(j) - overlap, p(j + 1) + overlap, 0.31, 0.265, WHITE);
    }
    // Short glazed returns above the door casings echo the outer bows
    // without putting a post in a sliding leaf or the accessible lane.
    let header = s * (half + 1.77);
    strip(
        m,
        a,
        b,
        header,
        header,
        3.9,
        3.9,
        s * 1.05,
        1.18,
        GLASS_WALL,
    );
    m.beam(
        a.at(header, 3.94, 0.),
        a.at(header + s * 1.05, 5.12, 0.),
        0.22,
        0.16,
        WHITE,
    );
    m.beam(
        a.at(header + s * 1.05, 5.12, 0.),
        b.at(header + s * 1.05, 5.12, 0.),
        0.19,
        0.21,
        WHITE,
    );
    for (h, w, depth, c) in [
        (4.68, 0.38, 0.32, WHITE),
        (4.51, 0.17, 0.045, LIT | 0xe9f4ff),
    ] {
        m.beam(a.at(x, floor + h, 0.), b.at(x, floor + h, 0.), w, depth, c);
    }
}

#[test]
fn both_directions_cover_tracks_and_platforms_with_gates_at_the_terminal() {
    use glam::Vec3;

    let mut runs = 0;
    for route in Route::catalog().into_iter().filter(|r| r.code == "Kp") {
        let stop = route.stops.iter().find(|s| s.code == "101").unwrap();
        let mut m = Mesh::default();
        assert!(super::station(&mut m, &route, stop));
        let f = route.sample(stop.d);
        let origin = f.at(offset(f) * 0.5, 0., 0.);
        let local = |position| {
            let p = Vec3::from_array(position) - origin;
            Vec3::new(p.dot(f.r), p.dot(f.up), p.dot(f.f) * route.dir as f32)
        };
        let mut gates = [false; 2];
        let mut ceiling = Vec::new();
        for quad in m.vertices.chunks_exact(4) {
            let words: &[u32] = bytemuck::cast_slice(quad);
            let a = local(quad[0].position);
            let b = local(quad[2].position);
            if words[6] == BLUE {
                assert!(a.z < -stop.length * 0.5);
                gates[(a.x > 0.) as usize] = true;
            }
            if a.y.min(b.y) > 7. && (a.z - b.z).abs() > 4.9 {
                ceiling.push((a.min(b), a.max(b)));
            }
        }
        assert_eq!(gates, [true, true]);
        for z in -6..=6 {
            for x in -9..=9 {
                let (x, z) = (x as f32 + 0.1, z as f32 * 5. + 1.5);
                assert!(
                    ceiling.iter().any(|(lo, hi)| {
                        (lo.x..=hi.x).contains(&x) && (lo.z..=hi.z).contains(&z)
                    }),
                    "uncovered at {x}, {z}, dir {}",
                    route.dir
                );
            }
        }
        runs += 1;
    }
    assert_eq!(runs, 2);
}

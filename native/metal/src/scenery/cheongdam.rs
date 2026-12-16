//! K7 lower deck. Span chainage, V legs, flanges and short screens follow
//! src/scene/cheongdam.ts (origin: Jayang platform end + 3 m).
//! https://data.si.re.kr/photo/06a06402ba80000 — channel and approach supports.
//! https://lus-ty.com/67/ (IMG_2379, IMG_2384) — framed fencing and lattice.
//! Pipe sizes and hanger spacing are estimates, not surveyed utilities.
use super::{Frame, LIT, Land, Mesh, Route, Stop, block, offset, pier, width};
use std::f32::consts::TAU;

const CHANNEL: [f32; 9] = [160., 235., 325., 410., 490., 570., 655., 745., 820.];
const GIRDER: u32 = 0x505e5f;
const FLANGE: u32 = 0x72817c;
const RAIL: u32 = 0x525d59;

fn middle(f: Frame) -> f32 {
    offset(f) * 0.5
}

// Reuse the raised base's low kerb and intermediate rails. Open diamond
// ribbons instead of a transparent sheet keep the Han visible between wires.
fn fence(m: &mut Mesh, a: Frame, b: Frame, side: f32) {
    let edge = |f: Frame, y| f.at(middle(f) + side * width(f), y, 0.);
    let point = |t, y| edge(a, y).lerp(edge(b, y), t);
    for y in [0.61, 1.365] {
        m.beam(edge(a, y), edge(b, y), 0.064, 0.07, RAIL);
    }
    for t in [0., 0.5] {
        m.beam(point(t, 0.2), point(t, 1.38), 0.081, 0.094, RAIL);
    }
    // One ribbon per continuous diagonal, clipped at the bay ends.
    for i in (-2..28).step_by(2) {
        let t = i.max(0) as f32 / 28.;
        let u = (i + 4).min(28) as f32 / 28.;
        for (p, q) in [(t, u), (1. - t, 1. - u)] {
            let y = 0.62 + (-i).max(0) as f32 * 0.18;
            let top = y + (u - t) * 28. * 0.18;
            m.quad(
                point(p, y),
                point(q, top),
                point(q, top + 0.013),
                point(p, y + 0.013),
                0x444b47,
            );
        }
    }
}

// The lattice masts in IMG_2384. Stop at the pipe rack below the crossarm.
fn mast(m: &mut Mesh, f: Frame, side: f32) {
    let x = middle(f) + side * 4.08;
    block(m, f, [x, -0.16, 0.], [0.73, 0.76, 0.7], GIRDER);
    for dx in [-0.2, 0.2] {
        block(m, f, [x + dx, 3.04, 0.], [0.078, 5.7, 0.24], FLANGE);
    }
    for i in 0..14 {
        let y = 0.2 + i as f32 * 0.405;
        let dx = if i % 2 == 0 { 0.2 } else { -0.2 };
        m.beam(
            f.at(x - dx, y, 0.),
            f.at(x + dx, y + 0.405, 0.),
            0.11,
            0.052,
            FLANGE,
        );
    }
}

fn soffit(m: &mut Mesh, a: Frame, b: Frame, side: f32) {
    let x = |f: Frame, r: f32| middle(f) + side * r;
    for (r, y, w, h, color) in [
        (4.95, 6.53, 0.76, 0.86, GIRDER),
        (4.95, 6.01, 1.24, 0.26, FLANGE),
        (4.54, -1.12, 0.46, 1.65, 0x617671),
        (4.54, -1.94, 0.7, 0.12, FLANGE),
    ] {
        m.beam(a.at(x(a, r), y, 0.), b.at(x(b, r), y, 0.), w, h, color);
    }
    // Service runs inboard of the flange, outside the contact wire envelope.
    for (r, radius, color) in [(3.53, 0.145, 0xa3aaa4), (3.95, 0.095, 0x818e89)] {
        let rim = |f: Frame, j: i32| {
            let (sin, cos) = (TAU * j as f32 / 8.).sin_cos();
            f.at(x(f, r) + radius * cos, 6.08 + radius * sin, 0.)
        };
        for i in 0..8 {
            m.quad(rim(a, i), rim(a, i + 1), rim(b, i + 1), rim(b, i), color);
        }
    }
    block(m, a, [x(a, 3.81), 5.9, 0.], [1.18, 0.08, 0.15], FLANGE);
    block(m, a, [x(a, 3.27), 6.22, 0.], [0.07, 0.69, 0.1], GIRDER);
}

fn support(m: &mut Mesh, land: &Land, f: Frame, channel: bool) {
    pier(m, land, f, channel, false);
    block(m, f, [middle(f), -2.56, 0.], [12.8, 1.32, 4.1], 0xaaa497);
    for side in [-1., 1.] {
        let x = middle(f) + side * 5.48;
        block(m, f, [x, -0.52, 0.], [1.54, 3.1, 3.39], 0x928e83);
        if channel {
            for sign in [-1., 1.] {
                let z = sign * 8.2;
                m.beam(f.at(x, 0.21, 0.), f.at(x, 6.48, z), 1.38, 0.72, 0x838f8a);
                block(m, f, [x, 6.61, z], [1.74, 0.72, 2.07], 0x596865);
                block(
                    m,
                    f,
                    [x, 1.06, sign * 1.38],
                    [0.67, 0.08, 0.22],
                    LIT | 0xf6d6a5,
                );
            }
        } else {
            block(m, f, [x, 3.56, 0.], [1.17, 6.91, 1.57], 0xa7a59e);
        }
    }
}

pub(super) fn segment(
    m: &mut Mesh,
    land: &Land,
    route: &Route,
    stop: &Stop,
    d: f32,
    a: Frame,
    b: Frame,
) {
    for side in [-1., 1.] {
        fence(m, a, b, side);
        soffit(m, a, b, side);
        if d.rem_euclid(40.) == 0. {
            mast(m, a, side);
        }
    }
    block(m, a, [middle(a), 6.81, 0.], [22.4, 0.48, 0.33], 0x566560);
    block(m, a, [middle(a), 6.54, 0.], [22.4, 0.098, 0.59], 0x627471);

    // One owner per feature even when a window is rebuilt in reverse.
    let at = |s: f32| {
        let p = stop.d + route.dir as f32 * (stop.length * 0.5 + 3. + s);
        (d..d + 5.).contains(&p).then(|| route.sample(p))
    };
    for s in [3., 40., 80., 120., 862., 900.].into_iter().chain(CHANNEL) {
        if let Some(f) = at(s) {
            support(m, land, f, CHANNEL.contains(&s));
        }
    }
    for pair in CHANNEL.windows(2) {
        if let Some(f) = at((pair[0] + pair[1]) * 0.5) {
            for side in [-1., 1.] {
                let x = middle(f) + side * 5.16;
                block(m, f, [x, 2.74, 0.], [0.49, 7.88, 0.69], 0x63746f);
                for face in [-0.38, 0.38] {
                    block(m, f, [x, 2.76, face], [0.75, 6.32, 0.1], 0x84938d);
                }
                for y in [-0.74, 6.27] {
                    block(m, f, [x, y, 0.], [0.81, 0.82, 1.28], 0x445651);
                }
            }
            block(m, f, [middle(f), -1.37, 0.], [11., 0.91, 0.83], 0x596a67);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenery::Atlas;
    use glam::Vec3;

    #[test]
    fn both_tracks_clear_the_pipes_and_open_screens() {
        let routes = Route::catalog();
        for dir in [-1, 1] {
            let r = routes
                .iter()
                .find(|r| r.code == "K7" && r.dir == dir)
                .unwrap();
            let stop = r.stops.iter().find(|s| s.code == "728").unwrap();
            let d = stop.d + dir as f32 * 440.;
            let (a, b) = (r.sample(d), r.sample(d + 5.));
            for side in [-1., 1.] {
                let mut mesh = Mesh::default();
                fence(&mut mesh, a, b, side);
                soffit(&mut mesh, a, b, side);
                assert!(mesh.glazing.is_empty());
                let mut wires = 0;
                let mut pipes = 0;
                for vertex in &mesh.vertices {
                    let v: &[f32] = bytemuck::cast_slice(std::slice::from_ref(vertex));
                    let p = Vec3::from_slice(v) - a.p;
                    let x = side * (p.dot(a.r) - middle(a));
                    let y = p.dot(a.up);
                    assert!(x > 4. || y > 5.8);
                    match v[6].to_bits() {
                        0x444b47 => {
                            assert!((0.6..1.37).contains(&y) && x > 4.5);
                            wires += 1;
                        }
                        0xa3aaa4 | 0x818e89 => {
                            assert!((3.35..4.06).contains(&x) && (5.9..6.3).contains(&y));
                            pipes += 1;
                        }
                        _ => {}
                    }
                }
                assert!(wires > 0 && pipes > 0);
            }
        }
    }

    #[test]
    fn channel_supports_are_owned_by_one_bay_in_either_direction() {
        let atlas = Atlas::default();
        let routes = Route::catalog();
        for dir in [-1, 1] {
            let r = routes
                .iter()
                .find(|r| r.code == "K7" && r.dir == dir)
                .unwrap();
            let stop = r.stops.iter().find(|s| s.code == "728").unwrap();
            let land = Land {
                atlas: &atlas,
                samples: vec![r.sample(stop.d + dir as f32 * 440.)],
                campus: None,
                konkuk: None,
            };
            let mut legs = 0;
            let mut uprights = 0;
            for i in 0..=134 {
                let d = stop.d + dir as f32 * (240. + i as f32 * 5.);
                let mut mesh = Mesh::default();
                segment(&mut mesh, &land, r, stop, d, r.sample(d), r.sample(d + 5.));
                for v in mesh.vertices {
                    let words: &[u32] = bytemuck::cast_slice(std::slice::from_ref(&v));
                    match words[6] {
                        0x838f8a => legs += 1,
                        0x63746f => uprights += 1,
                        _ => {}
                    }
                }
            }
            // Each rectangular member emits six quads.
            assert_eq!(legs, 9 * 4 * 24);
            assert_eq!(uprights, 8 * 2 * 24);
        }
    }
}

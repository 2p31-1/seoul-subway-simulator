//! Enclosed surface terminals. Photo references: docs/photo-audit/light-rail.md.
//! Keep the exported running roads and boarding sides; dimensions of the
//! enclosures and the unseen opposite face are estimates, not a track survey.
use super::platform_doors;
use super::{
    Frame, GRANITE, LIT, Land, Mesh, Route, STEEL, Stop, block, level, offset, strip,
    suspended_sign,
};
use crate::mesh::GLASS;

const FLOOR: f32 = 1.03;
const EDGE: f32 = 1.61;
const WALL: f32 = 7.62;
const EAVES: f32 = 5.55;
const PANEL: u32 = 0xdedfd8;
const YELLOW: u32 = 0xefaf32;

fn matches(r: &Route, stop: &Stop) -> bool {
    matches!(
        (r.code.as_str(), stop.code.as_str()),
        ("KjD", "임시") | ("Km", "G100")
    )
}

// The exported yard tracks can be higher than the terrain. Support the
// full wall run independently of the much wider spacing of viaduct piers.
pub(super) fn foundation(m: &mut Mesh, r: &Route, stop: &Stop, land: &Land) {
    if !matches(r, stop) {
        return;
    }
    let f = r.sample(stop.d);
    let mid = offset(f) * 0.5;
    for side in [-1., 1.] {
        let x = mid + side * (f.gap * 0.5 + WALL - 0.55);
        for i in -2..=2 {
            let z = (stop.length - 1.2) * i as f32 / 4.;
            let p = f.at(x, 0., z);
            let low = land.ground(p.x, p.z) - p.y - 0.45;
            if low < -1.4 {
                block(
                    m,
                    f,
                    [x, (low - 1.4) * 0.5, z],
                    [1., -1.4 - low, 1.15],
                    0x99978c,
                );
            }
        }
    }
}

pub(super) fn station(m: &mut Mesh, r: &Route, stop: &Stop) -> bool {
    if !matches(r, stop) {
        return false;
    }
    let depot = r.code == "KjD";
    let f = r.sample(stop.d);
    let half = stop.length * 0.5;
    // Both approaches are nearly straight. Use the stop's frame for the
    // building so both end walls meet the eaves exactly, even between samples.
    let at = |z| Frame {
        p: f.at(0., 0., z),
        ..f
    };
    let (a, b) = (at(-half), at(half));
    let mid = offset(f) * 0.5;
    let span = WALL + f.gap * 0.5;
    let bays = 8;
    let pitch = stop.length / bays as f32;
    let ceiling = |x: f32| {
        let t = (x - mid) / span;
        EAVES + if depot { 1.45 * (1. - t * t) } else { 0. }
    };
    let roof = |i: i32| {
        let x = mid + span * i as f32 / 5.;
        (x, ceiling(x))
    };
    for i in -5..5 {
        let (x, y) = roof(i);
        let (u, v) = roof(i + 1);
        strip(m, a, b, x, x, y, y, u - x, v - y, 0xb9b9b1);
        for j in 0..=bays {
            let z = j as f32 * pitch - half;
            m.beam(f.at(x, y - 0.1, z), f.at(u, v - 0.1, z), 0.19, 0.23, STEEL);
        }
        if depot {
            for end in [a, b] {
                m.quad(
                    end.at(x, EAVES, 0.),
                    end.at(u, EAVES, 0.),
                    end.at(u, v, 0.),
                    end.at(x, y, 0.),
                    0x929899,
                );
            }
        }
    }

    for side in [-1., 1.] {
        let axis = mid + side * f.gap * 0.5;
        let edge = axis + side * EDGE;
        let wall = axis + side * WALL;
        let x = |inset: f32| edge + side * inset;
        let aisle = x(2.32);
        level(
            m,
            a,
            b,
            edge,
            wall,
            FLOOR,
            GRANITE | if depot { 0xe4e2dc } else { 0xbcbdbd },
        );
        level(m, a, b, edge, wall, -1.45, 0x82817c);
        for w in [edge, wall] {
            strip(m, a, b, w, w, -1.45, -1.45, 0., FLOOR + 1.45, 0x888886);
        }
        strip(
            m,
            a,
            b,
            wall,
            wall,
            FLOOR,
            FLOOR,
            0.,
            EAVES - FLOOR,
            if depot { 0xafa9a0 } else { GLASS | 0xa5cdce },
        );
        for end in [a, b] {
            block(
                m,
                end,
                [x(3.005), -0.21, 0.],
                [WALL - EDGE, 2.48, 0.16],
                0x96938d,
            );
            // The depot entrance is beyond the leading car towards the yard.
            let entrance = depot && (end.p - f.p).dot(f.f) * r.dir as f32 > 0.;
            for i in 0..6 {
                if entrance && (1..=3).contains(&i) {
                    continue;
                }
                let left = x(i as f32);
                m.quad(
                    end.at(left, FLOOR, 0.),
                    end.at(left + side, FLOOR, 0.),
                    end.at(left + side, EAVES, 0.),
                    end.at(left, EAVES, 0.),
                    GLASS | 0x99c9cc,
                );
                block(m, end, [left, 3.29, 0.], [0.075, 4.52, 0.12], STEEL);
            }
            block(m, end, [x(3.), 4.6, 0.], [6., 0.13, 0.13], STEEL);
            if entrance {
                gates(m, end, edge, side, r.dir as f32);
            }
        }
        for i in 0..=bays {
            let z = i as f32 * pitch - half;
            block(m, f, [wall, 3.29, z], [0.24, 4.52, 0.22], PANEL);
            if i == bays {
                break;
            }
            if depot {
                for (lo, hi) in [(1.12, 5.4), (5.4, 1.12)] {
                    m.beam(
                        f.at(wall - side * 0.09, lo, z),
                        f.at(wall - side * 0.09, hi, z + pitch),
                        0.09,
                        0.09,
                        STEEL,
                    );
                }
                block(
                    m,
                    f,
                    [aisle, 5.3, z + pitch * 0.5],
                    [0.22, 0.1, 1.3],
                    LIT | 0xfff4df,
                );
            } else {
                let post = x(3.95);
                block(m, f, [post, 3.29, z], [0.36, 4.52, 0.36], PANEL);
                for h in [1.35, 1.61] {
                    block(m, f, [post, h, z], [0.37, 0.13, 0.37], YELLOW);
                }
                for dx in [0.85, 2.8] {
                    block(
                        m,
                        f,
                        [x(dx), 4.95, z + pitch * 0.5],
                        [0.12, 0.085, 2.78],
                        LIT | 0xedf6ff,
                    );
                }
            }
        }
        // Suspended cable trays and luminaires run the full platform length.
        let light = if depot { 5.4 } else { 5.05 };
        let rows: &[f32] = if depot { &[2.32] } else { &[0.85, 2.8] };
        for &dx in rows {
            block(
                m,
                f,
                [x(dx), light, 0.],
                [0.24, 0.14, stop.length],
                0x484c4c,
            );
            let mount = ceiling(x(dx)) - 0.12;
            for i in -3..=3 {
                block(
                    m,
                    f,
                    [x(dx), (mount + light) * 0.5, pitch * i as f32],
                    [0.05, mount - light, 0.05],
                    STEEL,
                );
            }
        }
        for z in [-pitch, pitch] {
            suspended_sign(
                m,
                r,
                stop,
                f,
                aisle,
                3.86,
                z,
                [aisle - 1.04, aisle + 1.04].map(|x| (x, ceiling(x) - 0.12)),
                false,
            );
        }
        let panel = x(0.16);
        if !depot {
            // The stair enclosure interrupts the glazing behind the columns.
            // Keep the passenger aisle clear between the core and the doors.
            let core = x(4.86);
            block(m, f, [core, 3.29, 0.], [2., 4.52, 5.2], PANEL);
            block(m, f, [x(3.84), 2.27, 0.], [0.07, 2.48, 1.62], STEEL);
            block(
                m,
                f,
                [x(3.78), 2.61, 0.],
                [0.06, 1.4, 1.31],
                GLASS | 0x68999e,
            );
            for z in [-5.8, 5.8] {
                block(m, f, [x(4.), 1.56, z], [0.055, 1.06, 6.4], GLASS | 0x35b6bd);
                for y in [1.14, 2.09] {
                    block(m, f, [x(4.), y, z], [0.085, 0.07, 6.4], STEEL);
                }
            }
            for dx in [1.55, 1.7, 3.47] {
                block(m, f, [x(dx), 5.22, 0.], [0.09, 0.12, stop.length], 0x41494d);
            }
            strip(m, a, b, panel, panel, 3.45, 3.45, 0., EAVES - 3.45, PANEL);
            strip(
                m,
                a,
                b,
                panel + side * 0.025,
                panel + side * 0.025,
                3.67,
                3.67,
                0.,
                0.06,
                YELLOW,
            );
            for (y, h) in [(FLOOR + 0.44, 0.88), ((4.32 + EAVES) * 0.5, EAVES - 4.32)] {
                block(m, f, [wall, y, 0.], [0.11, h, stop.length], PANEL);
            }
            for y in [2.1, 3.3] {
                strip(m, a, b, wall, wall, y, y, 0., 0.07, STEEL);
            }
        } else {
            // Stop-target brackets normally hang from a PSD header. Here
            // they attach to the roof tie above the low boarding rail.
            block(m, f, [panel, 3.59, 0.], [0.12, 0.15, stop.length], STEEL);
            for i in -4..=4 {
                block(
                    m,
                    f,
                    [panel, 5.18, pitch * i as f32],
                    [0.07, 3.16, 0.07],
                    STEEL,
                );
            }
        }
        // Split the barriers at actual car door centres, not the roof pitch.
        let mut from = -half;
        let gap = if depot { 0.87 } else { platform_doors::LEAF };
        for d in platform_doors::positions(r, stop) {
            let z = d - stop.d;
            barrier(m, f, panel, from, z - gap, depot);
            from = z + gap;
            if !depot && (side != stop.side || !stop.serve) {
                let frame = Frame {
                    p: f.at(panel, 0., z),
                    ..f
                };
                for sign in [-1., 1.] {
                    platform_doors::leaf(m, frame, side, FLOOR, sign, 0., 0x93b2b2, false);
                }
            }
            block(
                m,
                f,
                [x(0.64), FLOOR + 0.015, z],
                [0.35, 0.03, 1.76],
                YELLOW,
            );
        }
        barrier(m, f, panel, from, half, depot);
    }
    true
}

fn barrier(m: &mut Mesh, f: Frame, x: f32, start: f32, end: f32, depot: bool) {
    let length = end - start;
    let z = (start + end) * 0.5;
    let n = (length / 1.4).ceil() as i32;
    let height = if depot { 1.14 } else { 2.42 };
    if !depot {
        m.quad(
            f.at(x, FLOOR, start),
            f.at(x, FLOOR, end),
            f.at(x, FLOOR + height, end),
            f.at(x, FLOOR + height, start),
            GLASS | 0x86bdbf,
        );
    }
    for i in 0..=n {
        block(
            m,
            f,
            [
                x,
                FLOOR + height * 0.5,
                start + length * i as f32 / n as f32,
            ],
            [0.09, height, 0.09],
            STEEL,
        );
    }
    for h in [0.17, 0.6, height - 0.04] {
        block(m, f, [x, FLOOR + h, z], [0.075, 0.06, length], STEEL);
    }
}

fn gates(m: &mut Mesh, end: Frame, edge: f32, side: f32, dir: f32) {
    for inset in [1.05, 2.36, 3.67] {
        block(
            m,
            end,
            [edge + side * inset, 1.55, -1.82 * dir],
            [0.27, 1.04, 1.34],
            0x959c9f,
        );
        block(
            m,
            end,
            [edge + side * inset, 2.1, -1.82 * dir],
            [0.28, 0.07, 1.36],
            0x344459,
        );
        block(
            m,
            end,
            [edge + side * inset, 1.89, -1.14 * dir],
            [0.16, 0.13, 0.03],
            LIT | 0x58e378,
        );
    }
    block(
        m,
        end,
        [edge + side * 1.7, FLOOR + 0.018, -2.1 * dir],
        [0.3, 0.036, 4.2],
        YELLOW,
    );
    block(
        m,
        end,
        [edge + side * 2.2, FLOOR + 0.02, -0.4 * dir],
        [2.35, 0.04, 0.3],
        YELLOW,
    );
}

#[test]
fn both_halls_cover_the_full_stop_without_fouling_the_train() {
    let mut runs = 0;
    for r in Route::catalog() {
        for stop in &r.stops {
            let mut mesh = Mesh::default();
            if !station(&mut mesh, &r, stop) {
                continue;
            }
            runs += 1;
            let centre = r.sample(stop.d);
            let mut ends = [false; 2];
            for face in mesh.vertices.chunks_exact(4) {
                let points: [glam::Vec3; 4] = std::array::from_fn(|i| {
                    let p = glam::Vec3::from_slice(bytemuck::cast_slice(std::slice::from_ref(
                        &face[i],
                    )));
                    let delta = p - centre.p;
                    glam::Vec3::new(delta.dot(centre.r), delta.y, delta.dot(centre.f))
                });
                let low = points.into_iter().reduce(glam::Vec3::min).unwrap();
                let high = points.into_iter().reduce(glam::Vec3::max).unwrap();
                assert!(low.is_finite() && high.is_finite());
                for axis in [0., offset(centre)] {
                    assert!(
                        low.y > 3.75 || high.y < 0. || low.x > axis + 1.45 || high.x < axis - 1.45,
                        "{} {}: {low:?} {high:?}",
                        r.code,
                        r.dir
                    );
                }
                if (low.y - FLOOR).abs() < 0.01 && (high.y - FLOOR).abs() < 0.01 {
                    for (i, sign) in [-1., 1.].into_iter().enumerate() {
                        ends[i] |= points.iter().any(|p| {
                            (p.z * sign - stop.length * 0.5).abs() < 0.01
                                && (p.x - EDGE).abs() < 0.01
                        });
                    }
                }
            }
            assert_eq!(ends, [true; 2]);
        }
    }
    assert_eq!(runs, 4);
}

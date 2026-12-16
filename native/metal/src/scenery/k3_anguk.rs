//! K3 / 328 — concentric gray floor mosaics and white flared square bases.
//! https://commons.wikimedia.org/wiki/File:Seoul-metro-328-Anguk-station-platform-20181126-080708.jpg
//! Dimensions and spacing are estimates fitted to the shared island layout.
use super::{Frame, GRANITE, Mesh};
use std::f32::consts::TAU;

pub(super) fn bay(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    s: f32,
    deck: f32,
    floor: f32,
    _roof: f32,
    post: bool,
) {
    if post {
        // Wrap the common 0.54 × 0.61 m plinth, leaving the shaft and signs intact.
        let x = edge + s * deck * 0.72;
        let foot = |u: f32, v: f32| a.at(x + u * 0.52, floor, v * 0.52);
        let top = |u: f32, v: f32| a.at(x + u * 0.33, floor + 0.74, v * 0.33);
        let white = 0xf5f5ef;
        for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            m.quad(foot(u, v), top(u, v), top(-v, u), foot(-v, u), white);
        }
        m.quad(
            top(-1., -1.),
            top(1., -1.),
            top(1., 1.),
            top(-1., 1.),
            white,
        );
        return;
    }

    // On the bench-free half of each post interval, fit two rings between
    // the directional ribs and island seam. Follow the slab chord on curves.
    let center = edge + s * (2.32 + deck) * 0.5;
    let y = floor + 0.008;
    const SEGMENTS: usize = 20;
    let spoke = |i: usize| {
        let (sin, cos) = (TAU * (i % SEGMENTS) as f32 / SEGMENTS as f32).sin_cos();
        [0.38, 0.53, 0.75, 0.92].map(|r| {
            let x = center + r * cos;
            a.at(x, y, 0.).lerp(b.at(x, y, 0.), 0.5 + r * sin / 5.)
        })
    };
    // Two stone shades per ring suggest tile breaks at a fixed 40 quads.
    let mut p = spoke(0);
    for i in 0..SEGMENTS {
        let q = spoke(i + 1);
        let inner = [0x999b9b, 0xa7a9a9][i % 2];
        let outer = [0x797d80, 0x888c8f][i % 2];
        m.quad(p[0], p[1], q[1], q[0], GRANITE | inner);
        m.quad(p[2], p[3], q[3], q[2], GRANITE | outer);
        p = q;
    }
}

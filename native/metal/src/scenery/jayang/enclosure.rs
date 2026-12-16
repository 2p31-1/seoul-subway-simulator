//! Transoms and blue-green spandrels follow the 2018 LERK platform view.
//! End glazing and rail dimensions are estimates adapted from src/scene/jayang.ts
//! to Metal's narrower, equal-width side platforms, not surveyed dimensions.
use super::{Frame, Mesh, SPRING, block};
use crate::mesh::GLASS;

const FRAME: u32 = 0x337c80;
const RAIL: u32 = 0xbac3bf;
const PANE: u32 = GLASS | 0x7eb0b5;

pub(super) fn windows(m: &mut Mesh, a: Frame, b: Frame, outside: f32, floor: f32) {
    let sill = floor + 1.;
    let head = SPRING;
    let at = |f: Frame, y| f.at(outside, y, 0.);
    m.quad(at(a, sill), at(b, sill), at(b, head), at(a, head), PANE);
    for y in [sill, head - 0.44, head] {
        m.beam(at(a, y), at(b, y), 0.14, 0.075, FRAME);
    }
    for z in [0., 2.5] {
        block(
            m,
            a,
            [outside, (sill + head) / 2., z],
            [0.13, head - sill, 0.075],
            FRAME,
        );
    }
}

pub(super) fn end(m: &mut Mesh, f: Frame, edge: f32, outside: f32, floor: f32, inward: f32) {
    // Start behind the door line. The window and rail never cross a running track.
    let side = (outside - edge).signum();
    let start = edge + side * 0.32;
    let mid = (start + outside) * 0.5;
    let width = (outside - start).abs();
    let sill = floor + 1.;
    let head = SPRING;
    block(m, f, [mid, floor + 0.5, 0.], [width, 1., 0.14], 0xb0d4ca);
    let at = |x, y| f.at(x, y, 0.);
    m.quad(
        at(start, sill),
        at(outside, sill),
        at(outside, head),
        at(start, head),
        PANE,
    );
    for y in [sill, head] {
        block(m, f, [mid, y, 0.], [width, 0.09, 0.12], FRAME);
    }
    let rail_z = inward * 0.21;
    for i in 0..=6 {
        let x = start + (outside - start) * i as f32 / 6.;
        block(
            m,
            f,
            [x, (sill + head) / 2., 0.],
            [0.079, head - sill, 0.12],
            FRAME,
        );
        block(m, f, [x, floor + 0.54, rail_z], [0.05, 1.08, 0.05], RAIL);
    }
    block(
        m,
        f,
        [mid, floor + 1.09, rail_z],
        [width, 0.07, 0.073],
        RAIL,
    );
}

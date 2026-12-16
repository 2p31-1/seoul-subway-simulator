//! Line 7, stop 728. The November 2018 Ttukseom Resort platform view
//! linked in docs/seoul-station-audit.md predates the Jayang rename.
use super::{Frame, LIT, Mesh, block, circle_column, offset};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

// Approximate the platform lights washing the lattice against the dark soffit.
const CHORD: u32 = LIT | 0x416373;
const WEB: u32 = LIT | 0x7797a4;
const TUBE: u32 = 0x639db2;

pub(super) fn pillar(m: &mut Mesh, f: Frame, column: f32, floor: f32, roof: f32) {
    let cap = roof - 0.78;
    circle_column(m, f, column, floor, 0.26, cap - floor, 0x559cb7);
    block(m, f, [column, floor + 0.035, 0.], [0.64, 0.07, 0.64], CHORD);
    block(m, f, [column, cap + 0.16, 0.], [0.69, 0.34, 0.65], TUBE);
    for side in [-1., 1.] {
        block(
            m,
            f,
            [column + side * 0.346, cap + 0.16, 0.],
            [0.025, 0.21, 0.48],
            LIT | 0xdceae9,
        );
    }
}

// Each panel has a narrow V between two continuous blue-grey chords.
fn panel(m: &mut Mesh, top: [Vec3; 2], bottom: [Vec3; 2]) {
    m.beam(top[0], top[1], 0.11, 0.09, CHORD);
    m.beam(bottom[0], bottom[1], 0.11, 0.09, CHORD);
    let foot = bottom[0].midpoint(bottom[1]);
    for p in top {
        m.beam(p, foot, 0.058, 0.058, WEB);
    }
}

// Round longitudinal ties are much heavier than the transverse lattice.
fn tube(m: &mut Mesh, a: Frame, b: Frame, x: f32, y: f32) {
    let point = |f: Frame, i: i32| {
        let angle = TAU * i as f32 / 10.;
        f.at(x + 0.145 * angle.cos(), y + 0.145 * angle.sin(), 0.)
    };
    for i in 0..10 {
        m.quad(
            point(a, i),
            point(b, i),
            point(b, i + 1),
            point(a, i + 1),
            TUBE,
        );
    }
}

/// One five-metre platform bay, from the outer window head to the track midpoint.
pub(super) fn canopy(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    column: f32,
    outside: f32,
    roof: f32,
    post: bool,
) {
    let span = outside - column;
    let side = span.signum();
    let spring = 3.86;
    let arc = |f: Frame, j: i32, inset: f32| {
        let angle = FRAC_PI_2 * j as f32 / 6.;
        f.at(
            column + (span - side * inset) * angle.sin(),
            spring + (roof - spring - inset) * angle.cos(),
            0.,
        )
    };
    for j in 0..6 {
        // A warm orange strip runs along the crown of the outer roof.
        let finish = if j == 2 { 0xc77842 } else { 0x507881 };
        let (left, right) = if side > 0. { (j, j + 1) } else { (j + 1, j) };
        m.quad(
            arc(a, left, 0.),
            arc(b, left, 0.),
            arc(b, right, 0.),
            arc(a, right, 0.),
            finish,
        );
        let chord = |inset| [arc(a, j, inset), arc(a, j + 1, inset)];
        panel(m, chord(0.08), chord(0.52));
    }

    tube(m, a, b, outside - side * 0.52, spring);
    tube(m, a, b, column, roof - 0.56);
    tube(m, a, b, column - side * 2.46, roof - 0.56);

    // The column bays already have a solid transverse girder. Only the
    // intermediate ribs continue as open webs across the running tracks.
    if !post {
        let mid = offset(a) * 0.5;
        let node =
            |i: i32, inset: f32| a.at(column + (mid - column) * i as f32 / 8., roof - inset, 0.);
        for i in 0..8 {
            let chord = |inset| [node(i, inset), node(i + 1, inset)];
            panel(m, chord(0.08), chord(0.52));
        }
    }
}

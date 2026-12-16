//! Line 7, stop 728. The November 2018 Ttukseom Resort platform view
//! linked in docs/seoul-station-audit.md predates the Jayang rename.
use super::{Frame, LIT, Mesh, block, circle_column, offset};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

mod enclosure;
mod fittings;

// Approximate the platform lights washing the lattice against the dark soffit.
const CHORD: u32 = LIT | 0x416373;
const WEB: u32 = LIT | 0x7797a4;
const TUBE: u32 = 0x639db2;
const SPRING: f32 = 3.86;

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
pub(super) fn bay(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    [edge, column, outside]: [f32; 3],
    [floor, roof]: [f32; 2],
    post: bool,
    [first, last]: [bool; 2],
) {
    let span = outside - column;
    let side = span.signum();
    enclosure::windows(m, a, b, outside, floor);
    fittings::lights(m, a, b, column, side, roof);
    // Keep the terminal piers and their knee braces inside the glazing.
    if first {
        enclosure::end(m, a, edge, outside, floor, 1.);
        fittings::end_pier(m, a, column, floor, roof, 1.);
    } else if post {
        fittings::pier(m, a, column, floor, roof);
    }
    if last {
        enclosure::end(m, b, edge, outside, floor, -1.);
        fittings::end_pier(m, b, column, floor, roof, -1.);
    }
    let arc = |f: Frame, j: i32, inset: f32| {
        let angle = FRAC_PI_2 * j as f32 / 6.;
        f.at(
            column + (span - side * inset) * angle.sin(),
            SPRING + (roof - SPRING - inset) * angle.cos(),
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
        let chord = |f, inset| [arc(f, j, inset), arc(f, j + 1, inset)];
        panel(m, chord(a, 0.08), chord(a, 0.52));
        if last {
            panel(m, chord(b, 0.08), chord(b, 0.52));
        }
    }

    tube(m, a, b, outside - side * 0.52, SPRING);
    tube(m, a, b, column, roof - 0.56);
    tube(m, a, b, column - side * 2.46, roof - 0.56);

    // Column bays already have a solid girder. Close the last open tube ends
    // with the same transverse web as the intermediate ribs.
    for f in [(!post).then_some(a), last.then_some(b)]
        .into_iter()
        .flatten()
    {
        let mid = offset(f) * 0.5;
        let node =
            |i: i32, inset: f32| f.at(column + (mid - column) * i as f32 / 8., roof - inset, 0.);
        for i in 0..8 {
            let chord = |inset| [node(i, inset), node(i + 1, inset)];
            panel(m, chord(0.08), chord(0.52));
        }
    }
}

#[test]
fn glazed_returns_stay_behind_both_platform_edges_in_each_direction() {
    let mut ends = 0;
    for route in crate::Route::catalog().iter().filter(|r| r.code == "K7") {
        let stop = route.stops.iter().find(|s| s.code == "728").unwrap();
        let mut mesh = Mesh::default();
        super::station(&mut mesh, route, stop);
        for sign in [-1., 1.] {
            let d = (stop.d + sign * stop.length * 0.5) / 5.;
            let f = route.sample(d.round() * 5.);
            for (axis, side) in [(0., -f.side), (offset(f), f.side)] {
                // A single transverse pane spans the platform, not the tracks.
                let returns = mesh.glazing.as_chunks::<6>().0.iter().filter(|face| {
                    let delta =
                        |i: usize| Vec3::from(mesh.vertices[face[i] as usize].position) - f.p;
                    (delta(0) - delta(1)).dot(f.r).abs() > 7.
                        && (0..6).all(|i| {
                            let p = delta(i);
                            p.dot(f.f).abs() < 0.01 && (p.dot(f.r) - axis) * side > 1.9
                        })
                });
                assert_eq!(returns.count(), 1);
                ends += 1;
            }
        }
    }
    assert_eq!(ends, 8);
}

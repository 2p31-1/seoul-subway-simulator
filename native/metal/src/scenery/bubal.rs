//! Bubal (K418): https://commons.wikimedia.org/wiki/File:부발역_승강장.png
//! The exported rails are the centre pair (platforms 2/3), not the outer roads.
use super::{Frame, LIT, Mesh, Route, Stop, circle_column, offset};

// Same inner-siding pitch as src/scene/way.ts. Leave the train and both
// running rails on their exported axes; add the passing roads outside them.
const PITCH: f32 = 4.15 + 8.08;
pub(super) const HALF_DECK: f32 = PITCH * 0.5 - 1.61;

pub(super) fn matches(route: &Route, stop: &Stop) -> bool {
    route.code == "Kh" && stop.code == "K418"
}

pub(super) fn face(f: Frame, k: i32) -> (f32, f32) {
    let (axis, s) = if k % 2 == 0 {
        (0., -f.side)
    } else {
        (offset(f), f.side)
    };
    if k < 2 {
        (axis + s * 1.61, s)
    } else {
        (axis + s * (PITCH - 1.61), -s)
    }
}

pub(super) fn outer(f: Frame, stop: &Stop, d: f32) -> Frame {
    // Keep the pitch constant through the enclosing five-metre end bays.
    let beyond = (d - stop.d).abs() - stop.length * 0.5 - 2.5;
    let taper = |start: f32, length: f32| {
        let t = ((beyond - start) / length).clamp(0., 1.);
        1. - t * t * (3. - 2. * t)
    };
    let pitch = 4.15 * taper(24., 140.) + 8.08 * taper(0., 85.);
    Frame {
        p: f.at(-f.side * pitch, 0., 0.),
        gap: f.gap + pitch * 2.,
        ..f
    }
}

pub(super) fn canopy(m: &mut Mesh, a: Frame, b: Frame, x: f32, floor: f32, post: bool, last: bool) {
    const GIRDER: u32 = 0x785447;
    let support = |m: &mut Mesh, f: Frame| {
        circle_column(m, f, x, floor, 0.25, 5.54 - floor, 0xe5dfd6);
        circle_column(m, f, x, 5.23, 0.29, 0.21, 0xcac5b9);
    };
    if post {
        support(m, a);
    }
    if last {
        support(m, b);
    }
    m.beam(a.at(x, 5.66, 0.), b.at(x, 5.66, 0.), 0.44, 0.49, GIRDER);
    for side in [-1., 1.] {
        let point = |f: Frame, j: i32| {
            let t = j as f32 / 6.;
            f.at(x + side * t * HALF_DECK, 5.86 + 0.52 * t * (2. - t), 0.)
        };
        for j in 0..6 {
            let (p, q) = (point(a, j), point(a, j + 1));
            let (u, v) = (point(b, j), point(b, j + 1));
            m.quad(p, q, v, u, 0x827d78);
            m.beam(p - a.up * 0.15, q - a.up * 0.15, 0.17, 0.3, GIRDER);
            if last {
                m.beam(u - b.up * 0.15, v - b.up * 0.15, 0.17, 0.3, GIRDER);
            }
            m.beam(q - a.up * 0.06, v - b.up * 0.06, 0.09, 0.12, 0x524943);
        }
        let lamp = x + side * 2.45;
        m.beam(
            a.at(lamp, 5.94, 2.5),
            a.at(lamp, 6.28, 2.5),
            0.07,
            0.07,
            GIRDER,
        );
        m.beam(
            a.at(lamp, 5.91, 2.05),
            a.at(lamp, 5.91, 2.95),
            0.29,
            0.13,
            LIT | 0xffefd6,
        );
    }
}

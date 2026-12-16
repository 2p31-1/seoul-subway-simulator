//! Striker9498, Wikimedia Commons, File:20240229 자양역 승강장.jpg:
//! pale mint piers with a dark plinth and a cream band over the aqua sleeve.
//! Lamp and conduit positions are approximated from the web model and photo.
use super::{Frame, LIT, Mesh, block, circle_column};

const HOUSING: u32 = 0x435a59;
const MINT: u32 = 0x9cc8b0;

pub(super) fn end_pier(m: &mut Mesh, f: Frame, column: f32, floor: f32, roof: f32, inward: f32) {
    let support = Frame {
        p: f.at(0., 0., inward * 1.15),
        ..f
    };
    pier(m, support, column, floor, roof);
    m.beam(
        support.at(column, 5.19, inward * 0.22),
        support.at(column, roof - 0.56, inward * 2.1),
        0.15,
        0.15,
        0x337c80,
    );
}

pub(super) fn pier(m: &mut Mesh, f: Frame, column: f32, floor: f32, roof: f32) {
    // Butt the finishes together rather than overlaying coincident cylinders.
    let collar = roof - 1.13;
    let mut bottom = floor;
    for (top, color) in [
        (floor + 0.065, 0x293439),
        (floor + 0.93, 0x31bda7),
        (floor + 1.044, 0xd6dbcb),
        (collar, MINT),
    ] {
        circle_column(m, f, column, bottom, 0.285, top - bottom, color);
        bottom = top;
    }
    block(m, f, [column, collar, 0.], [0.62, 0.08, 0.62], HOUSING);
    circle_column(m, f, column, collar, 0.37, 0.51, MINT);
    block(m, f, [column, roof - 0.56, 0.], [0.77, 0.16, 0.77], HOUSING);

    // Short opposing luminaires on the column, below the high pipe run.
    for sign in [-1., 1.] {
        let z = sign * 0.66;
        block(
            m,
            f,
            [column, 4.79, sign * 0.37],
            [0.11, 0.10, 0.29],
            HOUSING,
        );
        block(m, f, [column, 4.73, z], [0.24, 0.153, 0.432], HOUSING);
        block(
            m,
            f,
            [column, 4.65, z],
            [0.187, 0.024, 0.34],
            LIT | 0xffecd6,
        );
        block(
            m,
            f,
            [column, 4.22, sign * 0.31],
            [0.21, 0.35, 0.11],
            0x657373,
        );
        block(
            m,
            f,
            [column, 4.22, sign * 0.37],
            [0.155, 0.28, 0.025],
            0x263131,
        );
    }
}

pub(super) fn lights(m: &mut Mesh, a: Frame, b: Frame, column: f32, side: f32, roof: f32) {
    let x = column + side * 0.94;
    // Drop the light rail from each cross-rib, clear of the station boards.
    block(m, a, [x, roof - 1.1, 0.], [0.085, 1.2, 0.085], HOUSING);
    block(m, a, [x, 5.26, 0.], [0.53, 0.09, 0.2], 0x597876);
    let line = |m: &mut Mesh, x, y, w, h, color| {
        m.beam(a.at(x, y, 0.), b.at(x, y, 0.), w, h, color);
    };
    line(m, x, 5.16, 0.159, 0.155, HOUSING);
    line(m, x, 5.074, 0.125, 0.027, LIT | 0xe3fff1);
    for dx in [0.14, 0.22] {
        line(m, x + side * dx, 5.27, 0.045, 0.045, 0x899894);
    }
}

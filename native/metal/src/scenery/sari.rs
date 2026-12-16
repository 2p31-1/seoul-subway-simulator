//! Sari (Kd K250), looking along the platform with the PSDs on the left.
//! https://commons.wikimedia.org/wiki/File:20200917_사리역_승강장.jpg
use super::{Frame, LIT, Mesh, REFLECT, circle_column, level, strip};
use std::f32::consts::TAU;

const GREEN: u32 = 0x39796e;
const SILVER: u32 = 0xb3b6b4;
const CHROME: u32 = REFLECT | 0xd6d9da;

fn downpipe(m: &mut Mesh, f: Frame, x: f32, floor: f32, valley: f32) {
    let pipe = |y, z| f.at(x, y, z);
    let elbow = pipe(valley - 0.52, 0.29);
    m.beam(pipe(floor, 0.29), elbow, 0.135, 0.135, CHROME);
    m.beam(elbow, pipe(valley - 0.16, 0.69), 0.14, 0.14, CHROME);

    // Wrap the guard around the pipe, keeping both ends of the sleeve level.
    for j in 0..12 {
        let point = |i: i32, band: i32| {
            let t = i as f32 / 12.;
            let h = (band as f32 + 2. * t).clamp(0., 12.);
            let (sin, cos) = (TAU * t).sin_cos();
            f.at(x + 0.108 * cos, floor + 0.21 + h * 0.09, 0.29 + 0.108 * sin)
        };
        for k in (-1 - j / 6)..(12 - j / 6) {
            let color = if k % 2 == 0 { 0xf7c742 } else { 0x232123 };
            m.quad(
                point(j, k),
                point(j + 1, k),
                point(j + 1, k + 1),
                point(j, k + 1),
                color,
            );
        }
    }
}

/// One five-metre side-platform bay. The shared station pass supplies the
/// walking surface, screen doors, furniture and transverse end rails.
pub(super) fn bay(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    [edge, column, outside]: [f32; 3],
    floor: f32,
    roof: f32,
    post: bool,
    last: bool,
) {
    let side = (outside - edge).signum();
    let valley = roof - 0.86;
    // The perforated cable ladder runs parallel to the valley girder on the
    // platform side. The old straight light strip cut through the curved ribs.
    let tray = column - side * 0.63;
    let y = valley - 0.29;
    for dx in [-0.15, 0.15] {
        m.beam(
            a.at(tray + dx, y, 0.),
            b.at(tray + dx, y, 0.),
            0.04,
            0.1,
            SILVER,
        );
    }
    for j in 0..16 {
        let rung = |dx| {
            a.at(tray + dx, y, 0.)
                .lerp(b.at(tray + dx, y, 0.), j as f32 / 16.)
        };
        m.beam(rung(-0.15), rung(0.15), 0.038, 0.034, SILVER);
    }
    m.beam(
        a.at(column, y, 0.),
        a.at(tray - side * 0.19, y, 0.),
        0.06,
        0.06,
        GREEN,
    );
    let lamp = edge + side * 1.1;
    m.beam(
        a.at(lamp, roof - 0.3, 0.),
        a.at(lamp, roof - 0.62, 0.),
        0.055,
        0.055,
        SILVER,
    );
    m.beam(
        a.at(lamp, roof - 0.62, 0.),
        a.at(lamp, roof - 0.62, 1.12),
        0.28,
        0.13,
        LIT | 0xf4f6e9,
    );
    let support = |m: &mut Mesh, f: Frame| {
        circle_column(m, f, column, floor, 0.23, valley - floor, GREEN);
        let collar = |i: i32, radius: f32, h| {
            let (sin, cos) = (TAU * i as f32 / 16.).sin_cos();
            f.at(column + radius * cos, floor + h, radius * sin)
        };
        for i in 0..16 {
            m.quad(
                collar(i, 0.33, 0.),
                collar(i + 1, 0.33, 0.),
                collar(i + 1, 0.237, 0.22),
                collar(i, 0.237, 0.22),
                CHROME,
            );
        }
        circle_column(m, f, column, floor + 0.21, 0.24, 0.035, CHROME);
        circle_column(m, f, column, valley - 0.4, 0.28, 0.23, GREEN);
        downpipe(m, f, column, floor, valley);
    };
    if post {
        support(m, a);
    }
    if last {
        support(m, b);
    }

    // Steep haunches at the girder ease into a crown just inside each eave.
    m.beam(
        a.at(column, valley - 0.17, 0.),
        b.at(column, valley - 0.17, 0.),
        0.48,
        0.35,
        GREEN,
    );
    for eave in [edge - side * 0.4, outside + side * 0.3] {
        let arc = |f: Frame, j: i32| {
            let t = j as f32 / 6.;
            let x = column + (eave - column) * t;
            let rise = 1. - (1. - t).powi(3) - 0.14 * t.powi(4);
            f.at(x, valley + (roof - valley) * rise, 0.)
        };
        for j in 0..6 {
            let (p, q) = (arc(a, j), arc(a, j + 1));
            let (u, v) = (arc(b, j), arc(b, j + 1));
            m.quad(p, q, v, u, 0x827e7b);
            let down = a.up * 0.12;
            m.beam(p - down, q - down, 0.16, 0.25, GREEN);
            if last {
                let down = b.up * 0.12;
                m.beam(u - down, v - down, 0.16, 0.25, GREEN);
            }
            if j % 2 == 1 {
                m.beam(q - a.up * 0.06, v - b.up * 0.06, 0.1, 0.12, GREEN);
            }
        }
    }

    // Stop the fascia at deck level so daylight shows through the balusters.
    level(m, a, b, edge, outside, -1.45, 0x76736e);
    strip(
        m,
        a,
        b,
        outside,
        outside,
        -1.47,
        -1.47,
        0.,
        floor + 1.47,
        0xbfc5c2,
    );
    let x = outside - side * 0.06;
    for h in [0.12, 1.1, 1.36] {
        m.beam(
            a.at(x, floor + h, 0.),
            b.at(x, floor + h, 0.),
            0.06,
            0.055,
            SILVER,
        );
    }
    let count = if last { 31 } else { 30 };
    for i in 0..count {
        let t = i as f32 / 30.;
        let point = |h| a.at(x, floor + h, 0.).lerp(b.at(x, floor + h, 0.), t);
        if i % 10 == 0 {
            m.beam(point(0.), point(1.36), 0.075, 0.075, SILVER);
        } else {
            m.beam(point(0.12), point(1.1), 0.026, 0.026, 0x888987);
        }
    }
}

//! src/scene/nine-hall.ts
use super::geometry::{Batch, P, P3};
use crate::geom::Color;
use crate::js;
use crate::material::Mat;

#[derive(Clone, Copy, Debug)]
pub struct Hall {
    pub half: f64,
    pub left: f64,
    pub right: f64,
    pub top: f64,
}

/// Two stations open into a taller hall between their stairs. Dangsan (913)
/// is open over the island, with a deep lit beam at each column: photos 20177
/// and 29065. Saetgang (916) rises from the platform wall itself, tiled to the
/// top, with a beam along the columns: photos 41271 and 26128. Extent and height
/// are estimated.
pub fn nine_hall(code: f64, left: f64, right: f64, s: f64, roof: f64) -> Option<Hall> {
    if code == 913. {
        return Some(Hall { half: 11.3, left: left + 1.6, right: right - 1.6, top: roof + 2.05 });
    }
    (code == 916.).then(|| Hall {
        half: 11.3,
        left: if s > 0. { left + 1.95 } else { left + 0.02 },
        right: if s > 0. { right - 0.02 } else { right - 1.95 },
        top: roof + 4.1,
    })
}

/// The shaft above the ordinary ceiling line, its crown and its cross beams.
pub fn draw_hall(b: &Batch, hall: &Hall, mid: f64, roof: f64, ceiling: Color, tile: Color, lit: bool, row: Option<f64>) {
    let &Hall { half, left, right, top } = hall;
    let (a, z) = (mid - half, mid + half);
    let centre = (left + right) / 2.;
    let width = right - left;
    b.sweep(Mat::LIGHT, a, z, &[P3(left, top, 0.74), P3(centre, top, 0.98), P3(right, top, 0.74)], ceiling, 1., 0.75);
    for (x, s) in [(left, 1.), (right, -1.)] {
        b.sweep(Mat::LIGHT, a, z, &[P3(x, roof, 0.94), P3(x, (roof + top) / 2., 0.84), P3(x, top, 0.68)], tile, 1., 0.75);
        for h in js::upto(roof + 0.62, top - 0.1, 0.62) {
            b.sweep(Mat::PAINT, a, z, &[P(x + s * 0.012, h), P(x + s * 0.012, h + 0.014)], 0x77777a, 1., 3.2);
        }
        for d in js::upto(a + 1.1, z, if lit { 2.4 } else { 1.2 }) {
            b.box_(Mat::PAINT, d, x + s * 0.008, (roof + top) / 2., 0.01, top - roof, 0.012, 0x77777a);
        }
    }
    let p = |d: f64, x: f64, y: f64| b.coord(d, x, y);
    for d in [a, z] {
        b.quad(Mat::LIGHT, p(d, left, roof), p(d, right, roof), p(d, right, top), p(d, left, top), 0xb5b1ab, 1.);
        b.box_(Mat::PAINT, d, centre, roof + 0.62, width, 0.014, 0.02, 0x77777a);
    }
    for x in js::upto(left + 1.2, right - 0.3, 1.2) {
        b.sweep(Mat::PAINT, a, z, &[P(x, top - 0.01), P(x + 0.016, top - 0.01)], 0x7f8082, 1., 3.2);
    }
    for o in [-6., 0., 6.] {
        let d = mid + o;
        let depth = if lit { 0.92 } else { 1.05 };
        let y = roof + if lit { depth / 2. - 0.03 } else { 2.15 };
        b.box_(Mat::PAINT, d, centre, y, width, depth, 1.1, tile);
        b.box_(Mat::PAINT, d, centre, y - depth / 2. - 0.006, width - 0.02, 0.012, 1.12, 0xa3a19c);
        for e in [-1., 1.] {
            b.box_(Mat::PAINT, d + e * 0.553, centre, y - 0.12, width - 0.02, 0.013, 0.008, 0x77777a);
            // Dangsan has a lamp trough running the length of each beam face.
            if lit {
                b.box_(Mat::STRIP, d + e * 0.558, centre, y + 0.16, width - 0.04, 0.17, 0.016, 0xfefdf1);
            }
        }
    }
    if let Some(row) = row {
        // Beam over the column line, a lit slot beside the doors and a window
        // high in each end wall.
        let y = roof + 2.15;
        let door = if row < centre { 1. } else { -1. };
        let edge = if door > 0. { right } else { left };
        b.sweep(Mat::PAINT, a, z, &[P(row - 0.5, y + 0.5), P(row - 0.5, y - 0.5)], tile, 1., 3.2);
        b.sweep(Mat::PAINT, a, z, &[P(row + 0.5, y - 0.5), P(row + 0.5, y + 0.5)], tile, 1., 3.2);
        b.sweep(Mat::LIGHT, a, z, &[P(row - 0.5, y - 0.5), P(row + 0.5, y - 0.5)], 0xa3a19c, 1., 3.2);
        b.sweep(Mat::LIGHT, a, z, &[P(row - 0.5, y + 0.5), P(row + 0.5, y + 0.5)], 0x8f8d89, 1., 3.2);
        b.sweep(Mat::STRIP, a, z, &[P(edge - door * 0.03, y + 0.62), P(edge - door * 0.03, y + 0.74)], 0xf5fffd, 1., 3.2);
        for (d, s) in [(a, 1.), (z, -1.)] {
            b.box_(Mat::STRIP, d + s * 0.03, centre + door * 0.5, top - 0.62, 1.9, 0.62, 0.02, 0xe3eee6);
        }
    }
    for x in [left + width * 0.25, right - width * 0.25] {
        for o in [-9., -3., 3., 9.] {
            b.box_(Mat::LAMP, mid + o, x, top - 0.02, 0.2, 0.03, 0.2, 0xf4fcff);
        }
    }
}

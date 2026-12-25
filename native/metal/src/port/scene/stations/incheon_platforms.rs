//! Parts that stand on only one platform of Incheon Line 1, read from
//! photographs. Sizes and the places along the platform are estimates.
use super::fit_out::{MOUTH, Side};
use super::incheon2::stone;
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::{P, tint};

/// Clear of the first treads and of the tactile lines before them.
const BEYOND: f64 = 16.2;

/// A drum half sunk in the wall, past the outer end of each bank of stairs.
fn drums(side: &Side, r: f64, key: Mat, color: impl Fn() -> crate::geom::Color, pitch: f64) {
    const N: f64 = 14.;
    let &Side { b, line, x, s, width, f, roof, end, bank, .. } = side;
    for k in [-1., 1.] {
        let t = k * (bank + BEYOND);
        if js::abs(t) + r > end - 1. {
            continue;
        }
        let p = |i: f64, h: f64, r: f64| {
            let turn = PI * i / N;
            b.coord(line.at(t) + js::cos(turn) * r, x(width) + s * js::sin(turn) * r, h)
        };
        // Both faces, as the wall may lie on either side of the track.
        let skin = |key: Mat, r: f64, low: f64, high: f64, c: crate::geom::Color, tile: f64| {
            for i in js::range(0., N) {
                b.quad(key, p(i, low, r), p(i + 1., low, r), p(i + 1., high, r), p(i, high, r), c, tile);
            }
        };
        skin(key, r, f, roof, color(), pitch);
        skin(Mat::GRANITE, r + 0.015, f, f + 0.14, stone(0x343536, 1.), 1.);
        if key == Mat::GRANITE {
            for h in [0.8, 1.5, 2.2, 2.9] {
                skin(Mat::BASE, r + 0.004, f + h, f + h + 0.012, stone(0x646665, 1.), 1.);
            }
        }
    }
}

/// Brown, grey and white tiles in a chequer on flat piers by the stairs (#5570).
fn chequers(side: &Side) {
    const TILE: f64 = 0.15;
    const TONES: [u32; 4] = [0x8a6a4e, 0xe6e4da, 0xa8a39a, 0xe6e4da];
    let &Side { b, line, x, s, width, f, roof, end, bank, .. } = side;
    let face = x(width) + s * 0.05;
    let high = js::floor((roof - f - 0.14) / TILE);
    for t in [-bank - BEYOND, -bank + MOUTH + 2.6, bank - MOUTH - 2.6, bank + BEYOND] {
        if js::abs(t) > end - 1.6 {
            continue;
        }
        b.box_(Mat::PAINT, line.at(t), x(width) + s * 0.022, (f + roof) / 2., 0.044, roof - f, 1.24, tint(0xc9c6bc, 2.));
        for j in js::range(0., high) {
            for i in js::range(0., 8.) {
                let tone = if (i + j) % 2. == 0. { TONES[((i + j * 3.) / 2.) as usize % 2 * 2] } else { TONES[1] };
                let (d, h) = (line.at(t + (i - 3.5) * TILE), f + 0.16 + j * TILE);
                b.sweep(Mat::PAINT, d - TILE / 2. + 0.005, d + TILE / 2. - 0.005, &[P(face, h), P(face, h + TILE - 0.01)], tint(tone, 2.5), 1., 3.2);
            }
        }
    }
}

pub fn incheon_platform(side: &Side, id: &str) {
    match id {
        "I115" => chequers(side),
        // Cream tiles round a broad shaft (#18932).
        "I123" => drums(side, 1.5, mat("square-tile"), || tint(0xdcd9c4, 3.), 0.69),
        // Grey stone at the ends of the walls round the stairs (#18810).
        "I130" => drums(side, 0.85, Mat::GRANITE, || stone(0x8f8c87, 12.), 1.),
        _ => {}
    }
}

//! src/scene/stations/seohyeon-wall.ts
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, tint};
use crate::scene::platform_finish::Wall;

const BROWN: u32 = 0xb06a3c;
const OCHRE: u32 = 0xc9a068;
const MAROON: u32 = 0x6e3a2c;
/// Tile size of the wall. A coloured tile is as wide and half as tall.
const SIZE: f64 = 0.2;
/// First tile, end, course above the floor, colour. Tiles count to the right from the middle of the name board.
type Run = (f64, f64, f64, u32);
const COURSE: f64 = 2.;
// Photograph 33977: the low course ends to the right of the bench and climbs one
// course at a time. The block at its head (28705) is seen only along its left
// side, so its right side repeats the left.
fn block(at: f64) -> [Run; 6] {
    [
        (at + 1., at + 6., 10., BROWN),
        (at, at + 7., 9., BROWN),
        (at + 1.5, at + 5.5, 9., OCHRE),
        (at + 1., at + 6., 8., BROWN),
        (at + 2., at + 5., 8., OCHRE),
        (at + 2., at + 5., 7., OCHRE),
    ]
}
const CLIMB: [Run; 7] = [
    (-40., 7., COURSE, BROWN),
    (6., 8., 3., BROWN),
    (7., 9., 4., BROWN),
    (8., 10., 5., BROWN),
    (9., 11., 6., BROWN),
    (10., 12., 7., BROWN),
    (17., 40., COURSE, BROWN),
];
// Photographs 26454 and 28705: a brown run right below the board, cut off at a
// slant on the right, goes down in steps to the left.
const SLOPE: [Run; 8] = [
    (-40., -6., COURSE, BROWN),
    (-8., -5., 3., BROWN),
    (-7., -4., 4., BROWN),
    (-6., -3.4, 5., BROWN),
    (-4.4, -2.4, 6., BROWN),
    (-3.4, 2.2, 7., BROWN),
    (0.6, 2.4, 5., MAROON),
    (14., 40., COURSE, BROWN),
];
/// Stepped tile picture on the wall of Seohyeon, one bay of 16 m round the board at `d`.
/// `s` points from the wall to the tracks, so +s along the track is to the right.
#[allow(clippy::too_many_arguments)]
pub fn seohyeon_bay(b: &Batch, d: f64, x: f64, s: f64, f: f64, odd: bool, a: f64, z: f64) {
    let on = |k: f64| x + s * k;
    let (line, head) = if odd { (&SLOPE[..], 6.) } else { (&CLIMB[..], 11.) };
    for (from, to, row, color) in line.iter().copied().chain(block(head)) {
        let p = d + s * from * SIZE;
        let q = d + s * to * SIZE;
        let lo = js::max(a, js::min(p, q));
        let hi = js::min(z, js::max(p, q));
        if hi - lo < 0.02 {
            continue;
        }
        let low = f + row * SIZE;
        let out = if color == BROWN { 0.018 } else { 0.022 };
        b.sweep(Wall::Square.material(), lo, hi, &[P(on(out), low), P(on(out), low + SIZE)], tint(color, 1.5), Wall::Square.pitch(), 3.2);
        b.sweep(
            Mat::BASE,
            lo,
            hi,
            &[P(on(out + 0.003), low + SIZE / 2. - 0.003), P(on(out + 0.003), low + SIZE / 2. + 0.003)],
            0x5a4a40,
            1.,
            3.2,
        );
    }
    if !odd {
        return;
    }
    let tip = |q: f64, h: f64| b.coord(d + s * q * SIZE, on(0.018), f + h * SIZE);
    let (p, q, r) = (tip(2.2, 8.), tip(2.2, 7.), tip(3.1, 7.));
    b.quad(Mat::PAINT, p, q, r, p, tint(BROWN, 1.5), 1.);
}

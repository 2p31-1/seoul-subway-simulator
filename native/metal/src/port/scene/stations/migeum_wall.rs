//! src/scene/stations/migeum-wall.ts
use crate::scene::geometry::{Batch, P, tint};
use crate::scene::platform_finish::Wall;

const SIZE: f64 = 0.2;
const PERIOD: f64 = 7.;
const LINE: u32 = 0x8fbe86;
const FILL: u32 = 0xc4d9b6;
/// Tiles of one wave: first, end, course above the floor, whether it belongs to the line on top.
pub const WAVE: [(f64, f64, f64, bool); 7] = [
    (0., 1., 1., true),
    (1., 2., 2., true),
    (2., 5., 3., true),
    (5., 6., 2., true),
    (6., 7., 1., true),
    (1., 6., 1., false),
    (2., 5., 2., false),
];
/// Green stepped wave along the foot of the wall of Migeum (photographs 20187 and
/// 28685). The length of a wave is an estimate. `s` points from the wall to the tracks.
pub fn migeum_wave(b: &Batch, x: f64, s: f64, f: f64, a: f64, z: f64, hidden: &dyn Fn(f64) -> bool) {
    let run = |from: f64, to: f64, low: f64, high: f64, color: u32| {
        b.sweep(
            Wall::Square.material(),
            from,
            to,
            &[P(x + s * 0.018, f + low), P(x + s * 0.018, f + high)],
            tint(color, 1.5),
            Wall::Square.pitch(),
            3.2,
        )
    };
    run(a, z, 0.16, SIZE, FILL);
    let mut d = a;
    while d + PERIOD * SIZE < z {
        if !hidden(d + PERIOD * SIZE / 2.) {
            for (from, to, row, top) in WAVE {
                run(d + from * SIZE, d + to * SIZE, row * SIZE, (row + 1.) * SIZE, if top { LINE } else { FILL });
            }
        }
        d += PERIOD * SIZE;
    }
}

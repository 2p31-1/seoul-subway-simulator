//! Close-range approximation of the PC mould and clip in src/scene/ballast.ts.
//! The same sleeper index owns the fittings and the stone in the following crib.
use super::{Frame, GRAIN, INNER_RAIL, Mesh, RAIL_HEAD, hash, shade};

pub(super) fn draw(m: &mut Mesh, f: Frame, track: f32, tone: u32, seed: u32) {
    let p = |x, y, z| f.at(track + x, y, z);
    let rail = INNER_RAIL + RAIL_HEAD * 0.5;
    let stain = shade(tone, 0.70) | GRAIN;
    let clean = tone | GRAIN;
    let foot = shade(tone, 0.49);
    let lip = shade(tone, 0.86);

    // Recessed waist, narrowing towards the centre. Darken the cast
    // sides below the lip rather than using a single flat shadow colour.
    let profile = [
        (-1.22, -0.178, 0.112, clean),
        (-rail, -0.161, 0.112, stain),
        (-0.32, -0.193, 0.094, clean),
        (0.32, -0.193, 0.094, clean),
        (rail, -0.161, 0.112, stain),
        (1.22, -0.178, 0.112, clean),
    ];
    for &[(a, h, w, c), (b, k, v, d)] in profile.array_windows() {
        m.tinted_quad(
            [p(a, h, -w), p(b, k, -v), p(b, k, v), p(a, h, w)],
            [c, d, d, c],
        );
        for side in [-1., 1.] {
            m.tinted_quad(
                [
                    p(a, h, side * w),
                    p(b, k, side * v),
                    p(b, -0.325, side * 0.13),
                    p(a, -0.325, side * 0.13),
                ],
                [lip, lip, foot, foot],
            );
        }
    }
    for s in [-1., 1.] {
        let x = rail * s;
        let seat = |dx: f32, y, z| p(x + dx * s, y, z);
        let end = 1.22 * s;
        m.tinted_quad(
            [
                p(end, -0.178, -0.112),
                p(end, -0.178, 0.112),
                p(end, -0.325, 0.13),
                p(end, -0.325, -0.13),
            ],
            [lip, lip, foot, foot],
        );
        for dir in [-1., 1.] {
            // Pale toe on the foot and a bent steel strap returning to
            // the cast shoulder. Mirror both axes on the opposing side.
            let clip = |dx: f32, y, z: f32| seat(dir * dx, y, dir * z);
            m.quad(
                clip(0.04, -0.14, -0.05),
                clip(0.08, -0.134, -0.05),
                clip(0.08, -0.134, 0.05),
                clip(0.04, -0.14, 0.05),
                0xb09a77,
            );
            let iron = if seed % 7 == 0 { 0x405047 } else { 0x604236 };
            m.quad(
                clip(0.05, -0.138, -0.032),
                clip(0.075, -0.134, 0.005),
                clip(0.118, -0.096, -0.032),
                clip(0.106, -0.096, -0.064),
                iron,
            );
            m.quad(
                clip(0.106, -0.096, -0.064),
                clip(0.118, -0.096, -0.032),
                clip(0.105, -0.16, 0.071),
                clip(0.161, -0.16, 0.04),
                shade(iron, 1.18),
            );
        }
        m.quad(
            seat(-0.17, -0.156, -0.092),
            seat(0.17, -0.156, -0.092),
            seat(0.17, -0.156, 0.092),
            seat(-0.17, -0.156, 0.092),
            0x40352f,
        );
    }
    if !f.tunnel {
        for i in 0..3 {
            let n = hash(seed as i32, i);
            let x = (n % 306) as f32 * 0.01 - 1.53;
            let z = ((n >> 9) % 24) as f32 * 0.01 + 0.20;
            let l = 0.029 + ((n >> 14) % 7) as f32 * 0.006;
            let c = [0x938a7c, 0x806c5d, 0x4c4941, 0x6a6259, 0x9b8c7c][(n >> 17) as usize % 5];
            m.tinted_quad(
                [
                    p(x - l, -0.245, z),
                    p(x, -0.241 + l * 0.55, z - l * 0.6),
                    p(x + l, -0.244, z),
                    p(x + l * 0.2, -0.235, z + l * 0.6),
                ],
                [shade(c, 0.63), c, c, shade(c, 0.72)],
            );
        }
    }
}

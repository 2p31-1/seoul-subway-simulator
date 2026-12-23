use super::{Figure, TAU, cos, sin};

/// Curved helix and shaded concha; wireless buds sit inside the lower rim.
pub(in super::super) fn ear(parts: &mut Figure, skin: u32, s: f64, head: f64, z: f64, buds: bool) {
    parts.oval(skin, [s * 0.077, head - 0.019, z + 0.004], 0.022, 0.054, 0.029, -0.18);
    parts.surface(skin, 6, 16, true, |r, n| {
        let a = TAU * n as f64 / 16.;
        let radius = [0.04, 0.43, 0.68, 0.82, 0.97, 1.][r];
        let v = radius * sin(a);
        let u = radius * cos(a);
        [
            s * (0.001 * [86., 88., 89., 92., 90., 78.][r] + 0.002 * v),
            head - 0.018 + v * 0.026,
            z + 0.004 + s * 0.013 * u * (1. + 0.2 * v) - 0.004 * v,
            [0.46, 0.55, 0.74, 1.08, 0.93, 0.76][r],
        ]
    });
    if buds {
        parts.oval(0xf0eee5, [s * 0.093, head - 0.021, z + 0.007], 0.013, 0.014, 0.015, 0.);
        parts.limb(
            0xe9e7dd,
            [s * 0.097, head - 0.022, z + 0.009],
            [s * 0.096, head - 0.039, z + 0.013],
            0.0032,
            0.0024,
        );
        parts.oval(0x363339, [s * 0.099, head - 0.021, z + 0.009], 0.002, 0.004, 0.004, 0.);
    }
}

pub(in super::super) fn lower_lid(parts: &mut Figure, skin: u32, eye: [f64; 3], opening: f64, slope: f64) {
    let [cx, cy, z] = eye;
    parts.surface(skin, 3, 13, false, |r, n| {
        let u = (n as f64 - 6.) / 6.;
        let x = cx + u * 0.014;
        let arc = 1. - u * u;
        [
            x,
            cy + slope * u - (opening * 0.78 + [0.0038, 0.0015, 0.][r]) * arc,
            z + [0.0918, 0.0926, 0.0922][r] - 7.8 * x * x - 0.001 * u * u,
            [0.76, 1., 0.58][r],
        ]
    });
}

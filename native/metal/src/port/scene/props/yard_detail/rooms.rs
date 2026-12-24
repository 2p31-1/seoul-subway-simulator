use super::*;

/// Auxiliary office/store. The same 16 × 3.4 m footprint as the yard proxy,
/// 3.5 m eaves, 1.4 m buried skirt. Anchor at grade, X along the shed,
/// +Z facing out. annex(b, office_centre, outward_yaw, seed, lod). Keep
/// the back against the shed. Allow 0.38 m extra in front for the step.
pub fn annex(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let stucco = if seed & 1 == 0 { 0xbfb8a4 } else { 0xc9bfaa };
    let sill = 0xa8a99f;
    f.block(0., 1.05, 0., 16., 4.9, 3.4, stucco);
    f.block(0., 3.61, 0., 16.3, 0.22, 3.4, 0x858987);
    f.block(0., 0.183, 1.714, 16., 0.366, 0.033, 0x8e9087);
    let wall = 1.738;
    for i in 0..6 {
        let x = -6.5 + 2.6 * i as f64;
        if i == 2 {
            f.block(x, 1.1, wall, 1.04, 2.2, 0.08, TRIM);
            if lod == Lod::Near {
                f.face(x, 1.075, 1.782, 0.926, 2.116, 0x737f80);
                f.face(x, 1.67, 1.787, 0.618, 0.588, TRIM);
                f.face(x, 1.67, 1.792, 0.57, 0.54, 0x31404b);
                f.block(x + 0.367, 1.07, 1.822, 0.054, 0.312, 0.071, 0xaeb6b6);
                f.block(x, 0.055, 1.891, 1.38, 0.11, 0.374, sill);
                f.block(x, 2.399, 1.887, 1.46, 0.076, 0.36, STEEL);
                for s in [-1., 1.] {
                    bar(&f, [x + 0.56 * s, 2.09, 1.71], [x + 0.56 * s, 2.39, 2.013], 0.046, TRIM);
                }
            }
            continue;
        }
        f.block(x, 1.625, wall, 1.5, 1.15, 0.076, TRIM);
        if lod == Lod::Near {
            let blinds = seed.rotate_right(i) & 1 == 0;
            for side in [-1., 1.] {
                let pane = x + side * 0.36;
                f.face(pane, 1.625, 1.779, 0.676, 1.06, if side > 0. { 0x36464d } else { 0x29383f });
                f.face(pane, 1.963, 1.783, 0.676, 0.369, if blinds { 0x949993 } else { 0x495a60 });
                if blinds {
                    for j in 0..4 {
                        f.face(pane, 1.82 + j as f64 * 0.087, 1.786, 0.666, 0.021, 0x747971);
                    }
                }
            }
            f.block(x, 1.019, 1.79, 1.666, 0.065, 0.182, sill);
            f.block(x, 1.771, 1.786, 1.45, 0.038, 0.035, STEEL);
            f.block(x, 1.626, 1.79, 0.037, 1.105, 0.031, STEEL);
        } else {
            f.face(x, 1.625, 1.779, 1.424, 1.065, 0x334149);
        }
    }
    for x in [-4.8, 1.1, 5.6] {
        f.block(x, 4.095, 0., 0.95, 0.75, 0.5, 0xb1b4b1);
        if lod == Lod::Near {
            // Fan guards are faceted discs with a dark grille behind them.
            piece(
                &f,
                &UNITS.tube,
                [x - 0.134, 4.105, 0.255],
                [0.542, 0.053, 0.542],
                [js::PI / 2., 0., 0.],
                TRIM,
            );
            f.face(x - 0.134, 4.105, 0.287, 0.083, 0.082, STEEL);
            for i in -3..=3 {
                let half = (0.066 - (0.073 * i as f64).powi(2)).sqrt();
                f.face(x - 0.134, 4.105 + 0.073 * i as f64, 0.285, 2. * half, 0.017, STEEL);
            }
            f.face(x + 0.303, 4.088, 0.254, 0.029, 0.67, STEEL);
            bar(&f, [x + 0.392, 3.94, 0.27], [x + 0.392, 3.76, 0.69], 0.054, TRIM);
            bar(&f, [x + 0.392, 3.76, 0.69], [x + 0.392, 3.691, 1.12], 0.054, TRIM);
        }
    }
    if lod == Lod::Near {
        f.block(0., 3.438, 1.786, 16.24, 0.146, 0.189, TRIM);
        f.block(0., 3.512, 1.883, 16.25, 0.031, 0.041, STEEL);
        for x in [-7.706, 7.706] {
            piece(&f, &UNITS.tube, [x, 1.84, 1.8], [0.127, 3.22, 0.127], [0.; 3], STEEL);
            bar(&f, [x, 0.246, 1.8], [x, 0.094, 1.979], 0.125, TRIM);
            for y in [0.42, 1.754, 3.154] {
                f.block(x, y, 1.784, 0.181, 0.054, 0.189, TRIM);
            }
        }
        f.block(2.47, 1.192, 1.832, 0.534, 0.774, 0.269, STEEL);
        f.face(2.47, 1.179, 1.969, 0.46, 0.684, 0xb5bbb9);
        for j in 0..5 {
            f.face(2.47, 0.924 + 0.053 * j as f64, 1.972, 0.347, 0.017, TRIM);
        }
        f.block(2.471, 0.501, 1.786, 0.047, 0.629, 0.048, TRIM);
    }
    v3(16.34, 5.91, 3.8)
}

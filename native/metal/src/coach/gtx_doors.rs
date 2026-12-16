use super::{BLACK, GLOSS, METAL, Mesh, Plane, SIDES, Vec3, side_glass, surround, tube, v};
use crate::mesh::INTERIOR;

pub(super) fn gtx_doors(m: &mut Mesh, doors: &[f32], body: u32) {
    for side in SIDES {
        for &z in doors {
            let outer = Plane::new(v(side * 1.56, 0., z), -side * Vec3::Z, Vec3::Y);
            let inner = Plane::new(v(side * 1.48, 0., z), side * Vec3::Z, Vec3::Y);

            for sign in SIDES {
                for (p, light) in [(outer, 0), (inner, INTERIOR)] {
                    p.block(
                        m,
                        sign * 0.665,
                        2.1625,
                        0.006,
                        0.03,
                        2.075,
                        0.012,
                        light | METAL,
                    );
                }
            }
            jambs(m, outer, inner, body);
        }
    }
}

pub(super) fn plug(m: &mut Mesh, outer: Plane, inner: Plane) {
    let silver = 0xbdc2c6;
    // One plug leaf, with a shared through-pane and no meeting stile.
    for (p, finish, light) in [(outer, 0xececee, 0), (inner, 0xe4e2db, INTERIOR)] {
        surround(
            m,
            p,
            0.,
            2.435,
            0.799,
            1.01,
            0.002,
            [-0.65, 0.65, 1.125, 3.2],
            light | finish,
        );
        p.rect(m, 0., 3.1315, 0.004, 1.28, 0.113, light | 0xce3087);
        p.rect(m, 0., 1.203, 0.004, 1.275, 0.08, light | silver);
        for sign in SIDES {
            p.rect(m, sign * 0.641, 2.1625, 0.005, 0.018, 2.075, light | BLACK);
        }
    }
    side_glass(m, outer, 0., 2.435, 0.799, 1.01);
}

fn jambs(m: &mut Mesh, outer: Plane, inner: Plane, body: u32) {
    let silver = 0xbdc2c6;
    outer.block(m, 0., 1.144, 0.013, 1.36, 0.038, 0.026, GLOSS | silver);

    for sign in SIDES {
        // The continuous shell already closes the jambs above and below the pane.
        let x = sign * 0.7625;
        outer.rect(m, x, 2.435, 0., 0.225, 1.01, body);
        inner.rect(m, x, 2.435, 0., 0.225, 1.01, INTERIOR | 0xeae8df);
        inner.block(m, x, 2.0825, 0.075, 0.225, 1.865, 0.15, INTERIOR | 0xc9c7bb);
        inner.rect(m, x, 1.208, 0.151, 0.225, 0.109, INTERIOR | silver);

        let rail = |y, depth| inner.at(x + sign * 0.045, y, depth);
        let points = [
            rail(1.505, 0.15),
            rail(1.542, 0.212),
            rail(2.65, 0.212),
            rail(2.686, 0.15),
        ];
        for pair in points.windows(2) {
            tube(m, pair[0], pair[1], 0.016, INTERIOR | silver, 8);
        }
    }
}

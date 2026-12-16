use super::{BLACK, METAL, Mesh, Plane, SIDES, STEEL, Vec3, WHITE, tube, v};

const RECESS: u32 = 0x494c4b;

pub(super) fn vestibule(m: &mut Mesh, code: &str, _cab: bool, doors: &[f32]) {
    let finish = if code.starts_with("K1") {
        0xcbccc9
    } else {
        0xb8bdc0
    };
    for side in SIDES {
        for &z in doors {
            // Local horizontal runs along the car; positive depth faces the aisle.
            let p = Plane::new(v(side * 1.48, 0., z), side * Vec3::Z, Vec3::Y);
            p.rect(m, 0., 2.16, 0., 0.032, 2.02, BLACK);
            for sign in SIDES {
                let leaf = Plane {
                    o: p.at(sign * 0.325, 0., 0.002),
                    ..p
                };
                door_panel(m, leaf, finish, code);

                // Pocket jamb and the vertical grab rail on its aisle face.
                let x = sign * 0.735;
                p.rect(m, sign * 0.644, 2.16, 0., 0.012, 2.02, BLACK);
                p.block(m, x, 2.16, 0.025, 0.17, 2.02, 0.05, WHITE);
                p.rect(m, sign * 0.661, 2.16, 0.051, 0.022, 2.02, STEEL);
                for y in [1.36, 2.96] {
                    p.disc(m, x, y, 0.051, 0.034, RECESS, 8);
                    p.ring(m, x, y, (0.031, 0.051), (0.013, 0.058), STEEL, 8);
                    p.block(m, x, y, 0.081, 0.034, 0.028, 0.062, METAL);
                }
                tube(
                    m,
                    p.at(x, 1.346, 0.112),
                    p.at(x, 2.974, 0.112),
                    0.016,
                    METAL,
                    8,
                );
            }

            p.block(m, 0., 1.16, 0.07, 1.3, 0.02, 0.14, METAL);
            let sill = Plane::new(p.at(0., 1.171, 0.), p.r, -p.n);
            // Raised treads leave narrow channels down to the dirty bed.
            sill.rect(m, 0., -0.043, 0., 1.3, 0.074, RECESS);
            for y in [-0.07, -0.052, -0.034, -0.016] {
                sill.rect(m, 0., y, 0.003, 1.3, 0.011, METAL);
                for sign in SIDES {
                    let edge = sign * 0.65;
                    let foot = y + sign * 0.007;
                    let lip = y + sign * 0.0055;
                    m.quad(
                        sill.at(edge, foot, 0.),
                        sill.at(-edge, foot, 0.),
                        sill.at(-edge, lip, 0.003),
                        sill.at(edge, lip, 0.003),
                        STEEL,
                    );
                }
            }
            sill.rect(m, 0., -0.11, 0., 1.3, 0.06, 0xf5bc32);
            for i in 0..13 {
                let x = i as f32 * 0.1 - 0.6;
                m.quad(
                    sill.at(x - 0.04, -0.14, 0.001),
                    sill.at(x, -0.14, 0.001),
                    sill.at(x + 0.04, -0.08, 0.001),
                    sill.at(x, -0.08, 0.001),
                    BLACK,
                );
            }
        }
    }
}

fn door_panel(m: &mut Mesh, p: Plane, finish: u32, code: &str) {
    // Join successive perimeters rather than putting a solid leaf behind the glass.
    let corners = |w: f32, y: f32, h: f32, depth: f32| {
        [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .map(|(x, dy)| p.at(x * w * 0.5, y + dy * h * 0.5, depth))
    };
    let panel = corners(0.626, 2.16, 2.02, 0.);
    let (w, h, y) = super::livery::window(code);
    let rim = corners(w + 0.05, y, h + 0.05, 0.);
    let opening = corners(w, y, h, 0.009);
    let reveal = corners(w, y, h, -0.048);
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.quad(panel[i], panel[j], rim[j], rim[i], finish);
        m.quad(rim[i], rim[j], opening[j], opening[i], WHITE);
        m.quad(opening[i], opening[j], reveal[j], reveal[i], BLACK);
    }
    // Leave the backing exposed around the folded kick plate, especially at its feet.
    p.rect(m, 0., 1.218, 0.001, 0.626, 0.096, RECESS);
    let base = corners(0.618, 1.22, 0.09, 0.001);
    let face = corners(0.61, 1.22, 0.082, 0.005);
    for (i, color) in [0x595c59, STEEL, METAL, STEEL].into_iter().enumerate() {
        let j = (i + 1) % 4;
        m.quad(base[i], base[j], face[j], face[i], color);
    }
    m.tinted_quad(face, [0x686e70, 0x686e70, STEEL, STEEL]);
}

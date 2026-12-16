use super::{BLACK, METAL, Mesh, Plane, SIDES, STEEL, TRIM, Vec3};

pub(super) fn skirt(m: &mut Mesh, band: u32) {
    // Unscaled shell coordinates. Leave the beam channel open inside |x| = 0.902
    // and keep the guide shoes above y = 0.171, including at the car ends.
    for s in SIDES {
        let side = Plane::new(Vec3::ZERO, -s * Vec3::Z, Vec3::Y);
        side.block(m, 0., 0.761, 1.192, 19.316, 0.35, 0.58, TRIM);
        side.block(m, 0., 0.902, 1.497, 19.30, 0.044, 0.03, band);

        // The pale removable fascia sits proud of a dark continuous backing.
        // Pair the seams over each guide bank and return the toe inwards.
        for center in [-7.2, -2.4, 2.4, 7.2] {
            for t in SIDES {
                let x = center + t * 1.2;
                side.block(m, x, 0.751, 1.496, 2.374, 0.238, 0.032, 0xe4e3dc);
                m.quad(
                    side.at(x - 1.187, 0.586, 1.482),
                    side.at(x + 1.187, 0.586, 1.482),
                    side.at(x + 1.187, 0.632, 1.512),
                    side.at(x - 1.187, 0.632, 1.512),
                    0xbabbb7,
                );
                for end in SIDES {
                    let latch = x + end * 1.08;
                    side.rect(m, latch, 0.814, 1.514, 0.062, 0.032, TRIM);
                    side.rect(m, latch, 0.818, 1.515, 0.046, 0.012, METAL);
                }
            }

            // Recessed magnet housings, exposed copper runs and retaining yokes.
            side.block(m, center, 0.408, 1.111, 4.56, 0.384, 0.414, BLACK);
            side.block(m, center, 0.224, 1.166, 4.46, 0.098, 0.49, TRIM);
            for y in [0.361, 0.464] {
                side.block(m, center, y, 1.356, 4.32, 0.076, 0.09, 0x864737);
                side.rect(m, center, y + 0.022, 1.404, 4.31, 0.013, 0xb37354);
            }
            for offset in [-2.12, 0., 2.12] {
                let x = center + offset;
                side.block(m, x, 0.398, 1.379, 0.186, 0.398, 0.15, 0x454b51);
                side.rect(m, x, 0.532, 1.457, 0.128, 0.062, STEEL);
                side.rect(m, x, 0.278, 1.457, 0.078, 0.036, BLACK);
            }
        }
    }
}

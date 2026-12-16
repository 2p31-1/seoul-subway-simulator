use super::{BLACK, LIGHT, METAL, Mesh, Plane, SIDES, WHITE};
use glam::{Vec3, vec3 as v};

pub(super) fn passenger_signs(m: &mut Mesh, code: &str, cab: bool, doors: &[f32], band: u32) {
    for side in SIDES {
        for (index, &z) in doors.iter().enumerate() {
            // Follow the saloon soffit uphill toward the aisle, so positive
            // depth brings each layer inward and down from the panel.
            let inner = v(side * 1.16, 3.30, z);
            let outer = v(side * 1.48, 3.13, z);
            let p = Plane::new(
                (inner + outer) * 0.5,
                side * Vec3::Z,
                (inner - outer).normalize(),
            );
            // Keep the leading edge clear of the cab window post at z = -7.66.
            let near_cab = cab && z < -6.8;
            let center = if near_cab { side * 0.15 } else { 0. };
            let display = match code {
                "K3" | "K4" | "K5" | "K6" | "K7" | "K8" | "K9" | "K9X" | "Ko" => true,
                "Kb" => index != 1,
                "Kg" => index % 2 == 0,
                "Ki" => index % 2 != usize::from(side > 0.),
                _ => false,
            };
            let (frame, face, ink) = if display {
                (BLACK, LIGHT | 0xddeef2, LIGHT | band)
            } else {
                (METAL, WHITE, band)
            };
            p.rect(m, center, 0., 0.002, 1.20, 0.122, frame);
            p.rect(m, center, 0., 0.004, 1.18, 0.104, face);
            p.rect(m, center, 0.046, 0.006, 1.18, 0.012, ink);

            // Schematic strip, not a stop count. Larger hollow interchanges
            // break up the regular dots without simulating labels or live data.
            p.rect(m, center, 0., 0.006, 1.088, 0.012, ink);
            for i in -8..=8 {
                let x = center + i as f32 * 0.068;
                let transfer = matches!(i, -6 | -2 | 1 | 6);
                let radius = if transfer { 0.021 } else { 0.012 };
                p.disc(m, x, 0., 0.008, radius, ink, 8);
                if transfer {
                    p.disc(m, x, 0., 0.010, 0.012, face, 8);
                }
            }

            // The vertical jamb face sits 50 mm inboard of the door lining.
            let jamb = Plane::new(v(side * 1.43, 0., z), side * Vec3::Z, Vec3::Y);
            for flank in SIDES {
                if near_cab && flank < 0. {
                    continue;
                }
                let x = side * flank * 0.775;
                // Pinch warning and low yellow jamb reflector.
                jamb.rect(m, x, 2.36, 0.002, 0.048, 0.216, 0xf3d338);
                jamb.rect(m, x, 2.38, 0.004, 0.012, 0.088, BLACK);
                jamb.rect(m, x, 2.306, 0.004, 0.014, 0.014, BLACK);
                jamb.rect(m, x, 1.332, 0.002, 0.037, 0.171, 0xe2b62d);
            }
        }
    }
}

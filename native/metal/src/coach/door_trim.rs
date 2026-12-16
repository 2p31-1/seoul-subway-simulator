use super::{BLACK, GLOSS, METAL, Mesh, Plane, SIDES, STEEL, TRIM, WHITE};
use glam::{Vec3, vec3 as v};

pub(super) fn door_trim(m: &mut Mesh, code: &str, doors: &[f32]) {
    let stainless = if code.starts_with("K1") {
        GLOSS | 0xd3d3ce
    } else {
        GLOSS | 0xbac2c6
    };
    for side in SIDES {
        for &z in doors {
            // Local horizontal distances are measured from the meeting edges.
            let p = Plane::new(v(side * 1.518, 0., z), -side * Vec3::Z, Vec3::Y);
            p.block(m, 0., 2.167, 0.017, 0.028, 1.964, 0.018, BLACK);

            // Projecting threshold, recessed guide and two raised running edges.
            p.block(m, 0., 1.145, 0.022, 1.43, 0.072, 0.042, STEEL);
            p.rect(m, 0., 1.158, 0.044, 1.37, 0.026, stainless);
            p.rect(m, 0., 1.128, 0.044, 1.39, 0.009, TRIM);
            p.rect(m, 0., 1.185, 0.022, 1.29, 0.016, BLACK);
            for depth in [0.023, 0.038] {
                p.block(m, 0., 1.184, depth, 1.36, 0.006, 0.006, stainless);
            }

            for t in SIDES {
                // Rubber reveal and stainless jamb outside the 636 mm leaf.
                p.block(m, t * 0.66, 2.165, 0.016, 0.034, 1.968, 0.016, TRIM);
                p.block(m, t * 0.689, 2.165, 0.019, 0.028, 1.968, 0.034, METAL);
                p.rect(m, t * 0.68, 2.165, 0.037, 0.007, 1.968, WHITE);
                p.block(m, t * 0.024, 2.171, 0.02, 0.02, 1.956, 0.016, stainless);
                p.rect(m, t * 0.017, 2.171, 0.029, 0.005, 1.956, STEEL);

                let leaf = t * 0.325;
                p.rect(m, leaf, 1.239, 0.021, 0.606, 0.081, STEEL);
                p.rect(m, leaf, 1.241, 0.022, 0.606, 0.066, stainless);
                for end in SIDES {
                    p.disc(m, leaf + end * 0.275, 1.241, 0.024, 0.007, TRIM, 6);
                }

                // Keep warning labels off the waist band and glass.
                if matches!(code, "K2" | "K2S" | "K2D" | "Kj") {
                    continue;
                }
                let label = t * 0.113;
                p.rect(m, label, 1.904, 0.022, 0.132, 0.063, BLACK);
                p.rect(m, label, 1.904, 0.024, 0.124, 0.055, 0xffc630);
                p.rect(m, label - 0.04, 1.912, 0.026, 0.01, 0.024, BLACK);
                p.rect(m, label - 0.04, 1.891, 0.026, 0.01, 0.008, BLACK);
                for y in [1.897, 1.912] {
                    p.rect(m, label + 0.012, y, 0.026, 0.07, 0.006, TRIM);
                }
            }
        }
    }
}

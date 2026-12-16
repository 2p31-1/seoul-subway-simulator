use super::{BLACK, GLOSS, LIGHT, METAL, Mesh, Plane, SIDES, STEEL, TRIM, Vec3, WHITE, v};

pub(super) fn end_display(m: &mut Mesh, code: &str, cab: bool, band: u32) {
    // The rear partition is a gangway even on cab cars. Only 126 mm
    // separate its door head from the centre ceiling duct.
    let wall = Plane::new(v(0., 0., 9.658), -Vec3::X, Vec3::Y);
    let y = 3.212;
    let shell = if matches!(code, "K6" | "K7" | "K8" | "Ka") {
        METAL
    } else {
        0xd9dbd6
    };
    wall.block(m, 0., y, 0.021, 0.782, 0.110, 0.042, STEEL);
    wall.plate(m, 0., y, 0.044, 0.782, 0.110, 0.012, shell);
    wall.plate(m, 0., y, 0.046, 0.750, 0.096, 0.010, BLACK);
    wall.rect(m, 0., y, 0.048, 0.726, 0.076, GLOSS | 0x15252c);
    wall.rect(m, 0., y + 0.034, 0.049, 0.718, 0.005, GLOSS | 0x34454d);

    // A fixed line badge and schematic, not a live station indication.
    let ink = LIGHT | band;
    let lit = LIGHT | 0xe5f5f7;
    wall.rect(m, 0., y, 0.050, 0.676, 0.015, ink);
    for s in SIDES {
        wall.disc(m, s * 0.338, y, 0.052, 0.015, ink, 12);
        for i in 1..=4 {
            let x = s * i as f32 * 0.069;
            wall.disc(m, x, y, 0.052, 0.011, lit, 10);
            if i == 2 {
                wall.disc(m, x, y, 0.054, 0.006, BLACK, 8);
            }
        }
    }
    wall.disc(m, 0., y, 0.052, 0.039, BLACK, 20);
    wall.disc(m, 0., y, 0.054, 0.035, ink, 20);
    // Seven segments clockwise from the top, then the centre bar.
    if let Some(line @ b'1'..=b'9') = code.as_bytes().get(1).copied() {
        let digit = usize::from(line - b'1');
        let mask = [0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f][digit];
        for (i, (dx, dy)) in [(0, 2), (1, 1), (1, -1), (0, -2), (-1, -1), (-1, 1), (0, 0)]
            .into_iter()
            .enumerate()
        {
            if mask & (1 << i) != 0 {
                let (w, h) = if dx == 0 {
                    (0.023, 0.005)
                } else {
                    (0.005, 0.019)
                };
                let x = dx as f32 * 0.011;
                wall.rect(m, x, y + dy as f32 * 0.011, 0.056, w, h, lit);
            }
        }
    } else {
        wall.ring(m, 0., y, (0.023, 0.056), (0.015, 0.056), lit, 16);
    }

    // Shallow PA grilles below the rail ends, inboard of the racks.
    for s in SIDES {
        let x = s * 0.621;
        wall.block(m, x, 2.88, 0.009, 0.212, 0.166, 0.018, STEEL);
        wall.plate(m, x, 2.88, 0.020, 0.212, 0.166, 0.010, shell);
        for i in -6..=6 {
            let dy = i as f32 * 0.010;
            let width = 2. * (0.074_f32.powi(2) - dy * dy).sqrt();
            wall.rect(m, x, 2.88 + dy, 0.022, width, 0.006, TRIM);
            wall.rect(m, x, 2.878 + dy, 0.023, width, 0.002, WHITE);
        }
        for edge in SIDES {
            wall.disc(m, x + edge * 0.091, 2.88, 0.022, 0.004, STEEL, 8);
        }
    }

    // First-aid locker beside the door, clear of the lower service hatch.
    // Leave the transverse seating bays unobstructed.
    if code == "KeX" || (code == "Ko" && !cab) {
        return;
    }
    let x = 0.611;
    wall.block(m, x, 2.38, 0.044, 0.224, 0.308, 0.088, STEEL);
    wall.rect(m, x, 2.38, 0.090, 0.218, 0.302, TRIM);
    wall.plate(m, x, 2.38, 0.093, 0.210, 0.294, 0.008, WHITE);
    wall.rect(m, x, 2.422, 0.095, 0.110, 0.110, 0x16855f);
    wall.rect(m, x, 2.422, 0.097, 0.078, 0.026, WHITE);
    wall.rect(m, x, 2.422, 0.098, 0.026, 0.078, WHITE);
    wall.rect(m, x, 2.293, 0.095, 0.076, 0.032, TRIM);
    wall.block(m, x, 2.302, 0.101, 0.072, 0.010, 0.014, METAL);
    for s in SIDES {
        let hinge = 2.38 + s * 0.102;
        wall.block(m, x + 0.105, hinge, 0.094, 0.010, 0.040, 0.012, METAL);
    }
}

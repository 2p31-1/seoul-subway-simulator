use super::{GLOSS, METAL, Mesh, Plane, SIDES, STEEL, TRIM, Vec3, family, v};

pub(super) fn eaves(m: &mut Mesh, code: &str, cab: bool, doors: &[f32]) {
    let z0 = if cab { -9.18 } else { -9.77 };
    let length = 9.77 - z0;
    let code = family(code);
    let ribbed = matches!(code, "K2" | "K2S" | "K6" | "K7" | "K8" | "Kc" | "Kd" | "Kh");
    let (fascia, lip) = match code {
        "K9" | "K9X" | "Ke" | "KeX" | "Kg" | "Ko" => (0x525b64, METAL),
        "Kb" | "Kj" | "Kk" | "Kl" | "Km" | "Kn" | "Kp" => (TRIM, STEEL),
        _ if ribbed => (METAL, 0xd3d6d5),
        _ => (0xc6cbcd, 0xe0e2df),
    };

    for s in SIDES {
        let p = Plane::new(v(s * 1.56, 0., 0.), -s * Vec3::Z, Vec3::Y);
        let center = -s * (z0 + 9.77) * 0.5;
        // Keep the backing above the high KORAIL stripe. The folded outer
        // lip stands clear of it, leaving an open channel under the crown.
        p.block(m, center, 3.379, 0.007, length, 0.122, 0.014, fascia);
        p.block(m, center, 3.392, 0.0225, length, 0.012, 0.017, STEEL);
        p.block(m, center, 3.415, 0.035, length, 0.058, 0.008, lip);
        if ribbed {
            for y in [3.331, 3.363] {
                p.block(m, center, y, 0.019, length, 0.012, 0.010, lip);
            }
        }

        for &z in doors {
            let x = -s * z;
            if matches!(code, "K2" | "K2S") {
                p.block(m, x, 3.201, 0.009, 1.36, 0.013, 0.019, lip);
                p.block(m, x, 3.275, 0.016, 0.068, 0.134, 0.02, TRIM);
                for (y, color) in [(3.242, 0x9e5633), (3.278, 0x8f2821), (3.314, 0xb6baad)] {
                    p.disc(m, x, y, 0.028, 0.014, GLOSS | color, 8);
                }
                continue;
            }
            // Drip hood with short turned-down ends outside the door seal.
            p.block(m, x, 3.221, 0.021, 1.466, 0.018, 0.034, lip);
            for t in SIDES {
                p.block(m, x + t * 0.723, 3.196, 0.022, 0.020, 0.032, 0.030, STEEL);
            }

            // Unlit telltale with a projecting bezel and a shaded lens.
            // Ki keeps only the drip hood; its door lamps are not centred.
            if code == "Ki" {
                continue;
            }
            let width = if ribbed { 0.118 } else { 0.178 };
            p.block(m, x, 3.273, 0.015, width + 0.024, 0.078, 0.028, STEEL);
            p.block(m, x, 3.273, 0.030, width, 0.064, 0.010, TRIM);
            let lens = GLOSS | 0x852e29;
            p.block(m, x, 3.270, 0.036, width - 0.028, 0.033, 0.006, lens);
        }
    }
}

use super::{GLOSS, METAL, Mesh, Plane, SIDES, STEEL, TRIM, Vec3, family, model};

pub(super) fn sill(m: &mut Mesh, code: &str, cab: bool, doors: &[f32]) {
    let code = family(code);
    let swept = matches!(
        code,
        "KeX" | "Kg" | "Ki" | "Kj" | "Kl" | "Km" | "Kn" | "Ko" | "Kp"
    );
    let stainless = matches!(
        code,
        "K2" | "K2S" | "K6" | "K7" | "K8" | "K9" | "K9X" | "Kc" | "Kd" | "Ke" | "Kh"
    );
    let body = model(code, 0).body;
    let (face, lip, strip) = if swept {
        (body, 0x566373, 0x394350)
    } else if stainless {
        (GLOSS | METAL, STEEL, GLOSS | 0xc4c9ca)
    } else {
        (body, STEEL, 0x60696e)
    };

    // Fold the lower flange back into the floor. The skirted sets start
    // turning in higher up, leaving a narrower vertical land for the covers.
    let knee = if swept { 1.003 } else { 0.956 };
    let toe = if swept { 1.538 } else { 1.562 };
    let profile = [
        (1.525, 0.915, TRIM),
        (toe, 0.915, lip),
        (1.574, knee, face),
        (1.574, 1.078, TRIM),
        (1.589, 1.085, strip),
        (1.592, 1.106, GLOSS | METAL),
        (1.574, 1.115, face),
        (1.560, 1.120, face),
    ];
    let start = if cab { -9.18 } else { -9.77 };
    let end = 9.77;
    for s in SIDES {
        let p = Plane::new(Vec3::ZERO, -s * Vec3::Z, Vec3::Y);
        let (left, right) = if s > 0. { (-end, -start) } else { (start, end) };
        for edge in profile.windows(2) {
            let (x, y, color) = edge[0];
            let (xx, yy, _) = edge[1];
            m.quad(
                p.at(left, y, x),
                p.at(right, y, x),
                p.at(right, yy, xx),
                p.at(left, yy, xx),
                color,
            );
            if yy > y {
                m.quad(
                    p.at(left, y, 1.525),
                    p.at(left, y, x),
                    p.at(left, yy, xx),
                    p.at(left, yy, 1.525),
                    lip,
                );
                m.quad(
                    p.at(right, y, 1.525),
                    p.at(right, yy, 1.525),
                    p.at(right, yy, xx),
                    p.at(right, y, x),
                    lip,
                );
            }
        }

        // One shallow inspection cover per solid bay; keep the raised bead
        // above it continuous even on the long two-door cars.
        for bay in doors.windows(2) {
            let x = -s * (bay[0] + bay[1]) * 0.5;
            let w = (bay[1] - bay[0] - 1.8).min(if swept { 1.36 } else { 0.78 });
            if w < 0.24 {
                continue;
            }
            let y = (knee + 1.078) * 0.5;
            let h = 1.078 - knee - 0.018;
            p.rect(m, x, y, 1.577, w, h, TRIM);
            p.rect(m, x, y, 1.580, w - 0.014, h - 0.012, face);
            for t in SIDES {
                let fastener = x + t * (w * 0.5 - 0.035);
                p.disc(m, fastener, y, 1.583, 0.009, TRIM, 8);
                p.disc(m, fastener, y, 1.585, 0.005, METAL, 6);
            }
        }
    }
}

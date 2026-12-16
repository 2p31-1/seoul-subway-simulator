use super::{BLACK, METAL, Mesh, Plane, SIDES, STEEL, TRIM, Vec3, shell_scale, tube, v};

const GALVANIZED: u32 = 0xc2c7c4;
const INSULATION: u32 = 0x343537;

// Local x runs along the car; positive depth always faces the platform.
fn side(s: f32, y: f32, z: f32) -> Plane {
    Plane::new(v(0., y, z), -s * Vec3::Z, Vec3::Y)
}

pub(super) fn underfloor(m: &mut Mesh, code: &str, motor: bool) {
    if code == "Kp" {
        return;
    }
    let start = m.vertices.len();
    let indices = m.indices.len();
    for s in SIDES {
        // Longitudinal cable trough, folded lip and exposed conduit.
        let trough = side(s, 0., 0.);
        trough.block(m, 0., 0.84, 0.45, 9.6, 0.15, 0.31, TRIM);
        trough.block(m, 0., 0.76, 0.45, 9.6, 0.026, 0.35, STEEL);
        tube(
            m,
            v(s * 0.24, 0.8, -4.8),
            v(s * 0.24, 0.8, 4.8),
            0.043,
            BLACK,
            8,
        );
        for z in [-4.5, -2.25, 0., 2.25, 4.5] {
            trough.block(m, z, 0.736, 0.4, 0.065, 0.045, 0.45, METAL);
        }
    }

    // Each side has its own equipment run. The traction inverter occupies
    // most of one bay; trailers carry a smaller auxiliary supply and more air.
    if motor {
        cabinet(m, -1., -3.07, 3.34, 0.56, 4, true);
        reservoir(m, -1., -0.21);
        cabinet(m, -1., 1.83, 1.62, 0.42, 2, false);
        cabinet(m, -1., 3.82, 1.76, 0.5, 2, false);

        cabinet(m, 1., -3.95, 1.48, 0.4, 2, false);
        cabinet(m, 1., -1.84, 2.34, 0.51, 3, false);
        cabinet(m, 1., 0.57, 1.92, 0.54, 2, true);
        reservoir(m, 1., 2.71);
        cabinet(m, 1., 4.26, 0.88, 0.39, 1, false);
    } else {
        reservoir(m, -1., -3.64);
        reservoir(m, -1., -1.52);
        cabinet(m, -1., 0.69, 1.93, 0.43, 2, false);
        cabinet(m, -1., 3.33, 2.54, 0.48, 3, false);

        cabinet(m, 1., -3.66, 2.06, 0.46, 3, false);
        cabinet(m, 1., -1.12, 2.24, 0.52, 3, true);
        reservoir(m, 1., 1.28);
        cabinet(m, 1., 3.64, 1.97, 0.39, 2, false);
    }
    m.scale_from(start, shell_scale(code));
    debug_assert!(m.indices.len() - indices <= 4000 * 3);
}

fn cabinet(m: &mut Mesh, s: f32, z: f32, span: f32, h: f32, doors: usize, vented: bool) {
    let y = 0.85 - h * 0.5;
    let face = Plane::new(v(s * 1.29, y, z), -s * Vec3::Z, Vec3::Y);
    face.block(m, 0., 0., -0.33, span, h, 0.66, 0x626967);
    for t in SIDES {
        let end = t * (span * 0.5 - 0.087);
        face.block(m, end, h * 0.5 + 0.04, -0.36, 0.105, 0.08, 0.85, STEEL);
        face.block(m, end, h * 0.5 - 0.006, 0.015, 0.065, 0.15, 0.062, METAL);
    }

    let pitch = span / doors as f32;
    for i in 0..doors {
        let x = (i as f32 + 0.5) * pitch - span * 0.5;
        let w = pitch - 0.036;
        let paint = if vented { 0x9da6a4 } else { 0x898b84 };
        face.block(m, x, 0., 0.015, w, h - 0.055, 0.03, paint);
        for t in SIDES {
            let edge = x + t * (w * 0.5 - 0.044);
            for u in SIDES {
                let y = u * (h * 0.5 - 0.094);
                face.ring(m, edge, y, (0.021, 0.03), (0.015, 0.042), TRIM, 6);
                face.disc(m, edge, y, 0.042, 0.015, GALVANIZED, 6);
            }
        }
        if vented && i != 0 {
            face.rect(m, x, 0., 0.034, w - 0.17, 0.34, BLACK);
            // Fold the leading edge down so the blade still catches light
            // when viewed nearly level with the bottom of the car.
            for row in -4..=4 {
                let y = row as f32 * 0.036;
                let dx = (w - 0.18) * 0.5;
                m.quad(
                    face.at(x - dx, y - 0.005, 0.062),
                    face.at(x + dx, y - 0.005, 0.062),
                    face.at(x + dx, y + 0.01, 0.035),
                    face.at(x - dx, y + 0.01, 0.035),
                    METAL,
                );
                face.rect(m, x, y - 0.009, 0.062, dx * 2., 0.008, GALVANIZED);
            }
        } else {
            // Pressed stiffeners, with sloping shoulders rather than drawn borders.
            for t in SIDES {
                let cx = x + t * w * 0.28;
                let dy = h * 0.5 - 0.078;
                let base = dy + 0.02;
                face.rect(m, cx, 0., 0.05, 0.046, dy * 2., paint);
                for u in SIDES {
                    let a = cx + u * 0.023;
                    let b = cx + u * 0.043;
                    m.quad(
                        face.at(a, -u * dy, 0.05),
                        face.at(b, -u * base, 0.03),
                        face.at(b, u * base, 0.03),
                        face.at(a, u * dy, 0.05),
                        paint,
                    );
                    m.quad(
                        face.at(cx - u * 0.023, u * dy, 0.05),
                        face.at(cx + u * 0.023, u * dy, 0.05),
                        face.at(cx + u * 0.043, u * base, 0.03),
                        face.at(cx - u * 0.043, u * base, 0.03),
                        paint,
                    );
                }
            }
            face.rect(m, x, -0.03, 0.034, 0.174, 0.045, INSULATION);
            face.block(m, x, -0.021, 0.043, 0.144, 0.016, 0.024, GALVANIZED);
            if i == 0 {
                face.rect(m, x, 0.084, 0.034, 0.125, 0.059, 0xbcbbaa);
                face.rect(m, x, 0.093, 0.038, 0.098, 0.016, 0xa76235);
            }
        }
    }
}

fn reservoir(m: &mut Mesh, s: f32, z: f32) {
    let at = |dz| v(s * 1.01, 0.59, z + dz);
    let enamel = 0x707978;
    tube(m, at(-0.82), at(0.82), 0.215, enamel, 12);
    // Insulated line clipped to the outer ends of the two cross hangers.
    let line = |dz| v(s * 1.265, 0.757, z + dz);
    tube(m, line(-0.72), line(0.72), 0.042, INSULATION, 10);
    for t in SIDES {
        let end = Plane::new(at(t * 0.82), t * Vec3::X, Vec3::Y);
        end.ring(m, 0., 0., (0.215, 0.), (0.148, 0.083), enamel, 12);
        end.disc(m, 0., 0., 0.083, 0.148, enamel, 12);
        tube(m, at(t * 0.903), at(t * 0.967), 0.046, STEEL, 8);
        // Steel straps wrap the vessel and meet the cross hangers.
        tube(m, at(t * 0.49), at(t * 0.55), 0.228, GALVANIZED, 12);
        let hanger = side(s, 0.86, z + t * 0.52);
        hanger.block(m, 0., 0., 0.94, 0.06, 0.133, 0.64, STEEL);
        tube(m, line(t * 0.5), line(t * 0.54), 0.052, METAL, 10);
        tube(m, line(t * 0.67), line(t * 0.76), 0.047, 0xa47b53, 10);
    }
}

//! Single-arm current collector.
use super::{BLACK, Mesh, SIDES, STEEL, TRIM, Vec3, family, tube, v};

/// Single-arm collector, fitted only on selected motor coaches by the renderer.
/// The head follows wire height. Keep the elbow folded on a short tunnel span.
pub fn pantograph(m: &mut Mesh, code: &str, wire: f32) {
    if !wire.is_finite()
        || wire < 4.3
        || matches!(family(code), "Kb" | "Kj" | "Kk" | "Kl" | "Km" | "Kn" | "Kp")
    {
        return;
    }
    let base = v(0., 4.134, -0.911);
    let head = v(0., wire - 0.094, -0.36);
    let rise = (head.y - base.y).max(0.);
    let elbow = v(
        0.,
        base.y + rise * 0.43,
        base.z + (1.72f32.powi(2) - (rise * 0.43).powi(2)).max(0.1).sqrt(),
    );
    for s in SIDES {
        let x = s * 0.466;
        for z in [-1.025, 0.855] {
            tube(m, v(x, 3.69, z), v(x, 4.027, z), 0.067, 0x453833, 10);
            for j in 0..4 {
                let y = 3.779 + j as f32 * 0.057;
                tube(m, v(x, y, z), v(x, y + 0.042, z), 0.114, 0x6e5144, 10);
            }
        }
        m.box_at(v(x, 4.038, -0.104), v(0.099, 0.096, 2.248), 0x414446);
        m.beam(
            elbow + Vec3::X * s * 0.093,
            head + Vec3::X * s * 0.395,
            0.042,
            0.052,
            0x474947,
        );
        m.beam(
            base + Vec3::X * s * 0.168 - Vec3::Z * 0.206,
            elbow + Vec3::X * s * 0.093 - Vec3::Z * 0.16,
            0.027,
            0.024,
            0x454749,
        );
        let p = head + Vec3::Z * s * 0.137;
        m.box_at(p + Vec3::Y * 0.043, v(1.748, 0.067, 0.052), STEEL);
        m.box_at(p + Vec3::Y * 0.085, v(1.387, 0.018, 0.055), BLACK);
        for t in SIDES {
            m.beam(
                p + v(t * 0.849, 0.044, 0.),
                p + v(t * 1.032, -0.119, 0.),
                0.046,
                0.047,
                STEEL,
            );
        }
        m.box_at(head + Vec3::X * s * 0.391, v(0.071, 0.093, 0.342), BLACK)
    }
    for (p, width) in [(base, 1.019), (elbow, 0.328)] {
        let dx = Vec3::X * width / 2.;
        tube(m, p - dx, p + dx, 0.081, TRIM, 12);
    }
    m.beam(base, elbow, 0.121, 0.085, 0x34383b);
}

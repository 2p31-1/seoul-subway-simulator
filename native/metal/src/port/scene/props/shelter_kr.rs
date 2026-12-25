//! What a Seoul bus shelter carries besides its frame: the arrival screen,
//! bench rails, dots on the glass, column feet. Drawn on top of
//! scene/bus_shelter.rs. Local metres: +X along the kerb to the timetable,
//! y = 0 the pavement, +Z toward the street, z = 0 on the kerb. All sizes est.
use super::form::{Form, GLOSSY, LENS, MATTE, METAL, Made};
use super::*;

/// Places of the frame in bus_shelter.rs.
const BACK: f64 = -2.25;
const ROOF: f64 = 2.44;

/// The compact shelter has a 1.58 m roof, the full one 6.64 m.
pub(super) fn made(full: bool, near: bool) -> &'static Made {
    static ALL: LazyLock<[[Made; 2]; 2]> = LazyLock::new(|| [false, true].map(|full| [false, true].map(|near| build(full, near))));
    &ALL[full as usize][near as usize]
}

pub fn dress(b: &Batch, p: Vector3, yaw: f64, full: bool) {
    // All of it is under the roof.
    weathered::add_dry(b, p, "bus shelter", |b, lod| made(full, lod == Lod::Near).put(b, p, yaw));
}

fn build(full: bool, near: bool) -> Made {
    let mut form = Form::default();
    let f = &mut form;
    let graphite = 0x3a3f3e;
    // Arrival screen under the front beam, readable from the bench and from
    // the pavement. Dark: this simulator has no arrival data for buses.
    let x = if full { -1.1 } else { 0. };
    f.block(GLOSSY, 0x1c1f21, [x, 2.19, -0.98], [1.04, 0.34, 0.12], 0.015);
    for s in [-1., 1.] {
        f.block(LENS, 0x0a0d10, [x, 2.19, -0.98 + s * 0.061], [0.96, 0.26, 0.003], 0.);
        f.rod(METAL, graphite, [x + s * 0.36, 2.35, -0.98], [x + s * 0.36, ROOF + 0.10, -0.98], 0.016, if near { 10 } else { 4 });
        if near {
            // Four rows of a lamp matrix that is switched on but empty.
            for i in 0..4 {
                f.block(LENS, 0x3b2a12, [x, 2.285 - i as f64 * 0.063, -0.98 + s * 0.0635], [0.92, 0.004, 0.002], 0.);
            }
        }
    }
    let (seat, columns): (f64, &[f64]) = if full { (2.52, &[-2.6, -1.3, 1.3, 2.6]) } else { (1.24, &[-0.65, 0.65]) };
    // Bent rails divide the bench into places.
    let rails: &[f64] = if full { &[-0.42, 0.42] } else { &[0.] };
    for &x in rails.iter().chain(&[-seat / 2. + 0.03, seat / 2. - 0.03]) {
        let z = BACK + 0.06;
        let path = [[x, 0.47, z], [x, 0.64, z + 0.02], [x, 0.68, z + 0.07], [x, 0.68, z + 0.27], [x, 0.64, z + 0.32], [x, 0.47, z + 0.34]];
        f.tube(METAL, 0xb4b9b9, &path, [0.013; 2], if near { 10 } else { 4 });
    }
    if near {
        for &x in columns {
            for (dx, dz) in [(-0.066, -0.066), (0.066, -0.066), (-0.066, 0.066), (0.066, 0.066)] {
                f.turned(METAL, 0x9a9e9e, [x + dx, 0.15, BACK + dz], &[(0.010, 0.), (0.010, 0.012), (0.005, 0.017)], 6);
            }
        }
        // Rows of dots keep people and birds from walking into the glass.
        let (left, right) = if full { (-2.5, 1.2) } else { (-0.58, 0.58) };
        let n = js::round((right - left) / 0.10) as usize;
        for row in [1.35, 1.45] {
            for i in 0..=n {
                let x = left + i as f64 * (right - left) / n as f64;
                let r = 0.014;
                f.slab(MATTE, 0xe9efef, &[[x + r, row], [x, row + r], [x - r, row], [x, row - r]], BACK + 0.0195, 0.002);
            }
        }
        // Louvres under the roof, between its cross beams (Sangok, exit 6).
        for i in 0..17 {
            f.block(MATTE, 0x34383a, [0., 2.558, -0.72 - i as f64 * 0.105], [if full { 6.56 } else { 1.50 }, 0.040, 0.022], 0.);
        }
        // Camera and loudspeaker beside the screen.
        let c = x - 0.72;
        f.turned(GLOSSY, 0xe4e6e4, [c, ROOF - 0.03, -1.0], &[(0.055, 0.), (0.055, 0.05)], 16);
        f.turned(LENS, 0x15181a, [c, ROOF - 0.075, -1.0], &[(0.006, 0.), (0.028, 0.008), (0.040, 0.024), (0.045, 0.045)], 16);
        f.block(GLOSSY, 0xd8dad7, [x + 0.76, ROOF + 0.01, -1.0], [0.20, 0.06, 0.13], 0.012);
        for i in 0..5 {
            f.block(MATTE, 0x55595a, [x + 0.76, ROOF - 0.0205, -1.04 + i as f64 * 0.02], [0.15, 0.002, 0.006], 0.);
        }
    }
    form.done()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_under_the_roof_and_cheap() {
        for full in [false, true] {
            for near in [false, true] {
                let m = made(full, near);
                let [low, high] = m.bounds();
                println!("{full} {near} {low:.3?} {high:.3?} {}", m.triangles());
                assert!(high[1] < 2.58 && low[1] > 0.);
                // Clear of passing buses and heads.
                assert!(high[2] < -0.5 && low[2] > BACK - 0.2);
                assert!(m.triangles() < if near { 4000 } else { 500 });
                assert!(form::volume(m) > 0.);
            }
        }
    }
}

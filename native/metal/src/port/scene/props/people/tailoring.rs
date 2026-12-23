use super::{Figure, Point, Sample, TAU, cos, sin};

/// Follow the garment section under the seam so buttons and pocket flaps
/// move with the forward lean. Vertical rows correspond to the coat mesh.
pub(in super::super) fn closure(
    parts: &mut Figure,
    id: usize,
    lapel: bool,
    jacket: u32,
    torso: impl Fn(usize, f64, f64) -> Sample,
) {
    if matches!(id, 3 | 7) {
        return;
    }
    let trim = if matches!(id, 1 | 5 | 9) { 0x786854 } else { 0x34353a };
    if lapel {
        for row in 3..=6 {
            if row == 4 || (id == 1 && row == 6) {
                continue;
            }
            let [x, y, z, _] = torso(row, -0.053, 0.009);
            parts.oval(trim, [x, y, z], 0.016, 0.016, 0.005, 0.);
        }
    } else {
        parts.surface(trim, 8, 3, false, |r, n| {
            let [x, y, z, _] = torso(r + 1, 0.025 * (n as f64 - 1.), 0.0065);
            [x, y, z, if n == 1 { 1.45 } else { 0.68 }]
        });
        let [x, y, z, _] = torso(8, 0., 0.009);
        parts.panel(0x84817a, [x, y - 0.009, z], 0.008, 0.02, 0.005, 0.);
    }
    for s in [-1., 1.] {
        // Slanted hand openings with a narrow, shaded folded edge.
        parts.surface(jacket, 4, 4, false, |r, n| {
            let a = s * (0.84 - r as f64 * 0.103) + (n as f64 - 1.5) * 0.04;
            let [x, y, z, _] = torso(2 + r, a, [0.008, 0.014, 0.011, 0.003][n]);
            [x, y, z, [0.45, 1.13, 0.81, 0.25][n]]
        });
    }
}

/// Short sleeves and exposed forearms share the same seam across poses.
pub(in super::super) fn sleeves(
    parts: &mut Figure,
    skin: u32,
    cloth: u32,
    shoulder: Point,
    elbow: Point,
    wrist: Point,
) {
    parts.fabric(
        skin,
        wrist,
        elbow,
        &[
            [-0.027, 0.019, 0.73, 0.],
            [0.06, 0.024, 0.95, 0.],
            [0.33, 0.031, 1., 0.],
            [0.65, 0.043, 1., 0.],
            [0.83, 0.041, 0.86, 0.],
            [1., 0.037, 0.88, 0.],
            [1.113, 0.018, 0.7, 0.],
        ],
    );
    parts.fabric(
        skin,
        elbow,
        shoulder,
        &[
            [-0.12, 0.02, 0.63, 0.],
            [0., 0.037, 0.84, 0.],
            [0.15, 0.041, 1., 0.],
            [0.35, 0.049, 0.95, 0.],
            [0.56, 0.048, 0.65, 0.],
        ],
    );
    parts.fabric(
        cloth,
        elbow,
        shoulder,
        &[
            [0.38, 0.043, 0.27, 0.004],
            [0.38, 0.059, 0.56, 0.004],
            [0.4, 0.061, 1.05, 0.004],
            [0.455, 0.061, 0.88, 0.004],
            [0.46, 0.059, 0.58, 0.004],
            [0.5, 0.06, 0.95, 0.006],
            [0.81, 0.067, 0.83, -0.008],
            [1., 0.065, 1.04, 0.],
            [1.14, 0.049, 0.94, 0.],
            [1.21, 0.013, 0.68, 0.],
        ],
    );
}

/// Pack follows the spine. A flatter back panel, radiused corners and the
/// projecting zipper pocket distinguish it from a round mass on the back.
pub(in super::super) fn backpack(
    parts: &mut Figure,
    id: usize,
    hip: f64,
    lean: f64,
    torso: impl Fn(usize, f64, f64) -> Sample,
) {
    let (cloth, trim, w, h) = match id {
        1 => (0x493930, 0x78634e, 0.124, 0.297),
        3 => (0x1e2226, 0x35383b, 0.149, 0.408),
        5 => (0x3a3d4c, 0x9c998d, 0.166, 0.434),
        _ => (0x20232c, 0x625743, 0.132, 0.355),
    };
    let top = hip + 0.472;
    let rear = |y: f64| -0.187 + lean * (y - hip) * 2.;
    let start = parts.vertices();
    for (pocket, color) in [(false, cloth), (true, trim)] {
        parts.surface(color, 10, 20, true, |r, n| {
            let a = TAU * n as f64 / 20.;
            let (u, v) = (sin(a), cos(a));
            let t = [0., 0., 0.045, 0.126, 0.43, 0.74, 0.88, 0.966, 1., 1.][r];
            let scale = [0.014, 0.8, 0.95, 1., 1., 0.985, 0.942, 0.825, 0.61, 0.012][r];
            let y = top - h + h * if pocket { 0.082 + 0.48 * t } else { t };
            let x = u * (1. + 0.38 * v * v) * w * scale * if pocket { 0.86 } else { 1. };
            let d = v * (1. + 0.5 * u * u) * scale;
            let z = rear(y) + if pocket { -0.087 + 0.038 * d } else { 0.086 * d };
            [x, y, z, [0.29, 0.51, 0.76, 0.89, 0.97, 0.93, 0.9, 0.82, 0.72, 0.6][r]]
        });
    }
    // Recessed zipper path along the outside of the front pocket.
    let y = top - h * 0.54;
    let zip = |t: f64| {
        let v = cos(t);
        [w * 0.845 * sin(t) * (1. + 0.38 * v * v), y, rear(y) - 0.087 - 0.039 * v * (1.5 - v * v * 0.5)]
    };
    for n in -4..4 {
        parts.limb(0x18191c, zip(n as f64 * 0.29), zip((n + 1) as f64 * 0.29), 0.0028, 0.0028);
    }
    let [x, _, z] = zip(0.29);
    parts.panel(0x99988b, [x, y - 0.011, z - 0.003], 0.008, 0.021, 0.004, 0.);
    let grip_z = rear(top);
    for s in [-1., 1.] {
        parts.limb(trim, [s * 0.042, top - 0.012, grip_z], [s * 0.031, top + 0.027, grip_z], 0.007, 0.006);
    }
    parts.limb(trim, [-0.031, top + 0.027, grip_z], [0.031, top + 0.027, grip_z], 0.006, 0.006);
    // A small asymmetry keeps a loosely worn daypack off the centreline.
    if id == 1 || id == 7 {
        parts.from(start).translate(0.012, -0.024, 0.);
    }
    for s in [-1., 1.] {
        parts.surface(cloth, 9, 5, false, |r, n| {
            let a = s * (1.04 - 0.035 * r as f64) + (n as f64 - 2.) * 0.09;
            let [x, y, z, _] = torso(2 + r, a, 0.018);
            [x, y, z, [0.34, 0.84, 1.02, 0.89, 0.38][n]]
        });
        let [x, y, z, _] = torso(10, s * 0.76, 0.018);
        parts.limb(cloth, [x, y, z], [x, y + 0.026, lean - 0.03], 0.014, 0.015);
        parts.limb(cloth, [x, y + 0.026, lean - 0.03], [s * w * 0.65, top - 0.028, grip_z], 0.015, 0.015);
    }
}

/// Crossed shoelaces on the sloping vamp. Dimensions use its actual rings.
pub(in super::super) fn trainers(parts: &mut Figure, id: usize, foot: Point, yaw: f64) {
    let start = parts.vertices();
    let lace = if id == 3 { 0xf0eee7 } else { 0xbac0bf };
    let eye = |i: usize, s: f64| {
        let (y, z) = [(0.083, 0.136), (0.09, 0.114), (0.097, 0.092), (0.109, 0.078)][i];
        [s * 0.022, y - 0.004, z]
    };
    for s in [-1., 1.] {
        for i in 0..3 {
            let a = eye(i, s);
            let b = eye(i + 1, -s);
            let mid = [0., (a[1] + b[1]) * 0.5 + 0.006, (a[2] + b[2]) * 0.5];
            parts.limb(lace, a, mid, 0.0016, 0.0016);
            parts.limb(lace, mid, b, 0.0016, 0.0016);
        }
    }
    parts.from(start).rotate_y(yaw).translate(foot[0], 0., foot[2]);
}

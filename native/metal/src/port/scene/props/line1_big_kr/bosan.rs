//! K1/102. Replacement parts, never a second shell over the existing shed.
//! Lengths are estimates. The four interior views do not establish a compass side.
//! The lower street frontage, track datum, platform and hall floor are different origins.

use super::{Batch, Euler, Frame, Lod, Mat, Matrix4, Order, Quaternion, UNITS, Vector3, ribbon, sheet, v3};

const ENAMEL: u32 = 0xe2e4dc;
const ALLOY: u32 = 0xabbab9;
const JOINT: u32 = 0x57666b;
const MINT: u32 = 0xa2c8b6;
const FASCIA: u32 = 0x548caf;
const STONE: u32 = 0x8d9998;

const LINTEL: f64 = 3.2;
const PORCH: f64 = 2.1;

/// Use the existing 1200×140 line1_entrance material once, in place of the band
/// in under_station. Same p and yaw as name_band. No new lettering or operator mark.
pub const NAME_FACE: super::NameFace = super::NameFace { center: [0., 3.52, PORCH], size: [4.2, 0.49], turn: 0. };

/// #32209. In under_station use anchor(b, [at, place(at, out), ground], s * HALF)
/// for lower_front, name_band and NAME_FACE.paint, with +Z into the street.
/// Replaces the lower wall, piers, soffit and window course of the 40 m slab.
/// Retain the end returns, roof cap and its separate roof_name. Cut the backing
/// at the door before use. Keep the middle 4 m clear all the way through.
pub fn lower_front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    f.block(0., LINTEL - 0.06, -1.8, 40., 0.12, 3.6, 0xc6cbcd);
    for side in [-1., 1.] {
        f.block(11. * side, 1.54, -1.18, 18., 3.08, 0.16, 0x548fa8);
        f.block(2.05 * side, 1.52, -1.02, 0.1, 3.04, 0.16, JOINT);
        f.block(3.81 * side, 1.51, -1.058, 3.49, 3.02, 0.075, ALLOY);
        // Glass at the sides backed by a blue wall, not a pair of dark doors.
        for i in 0..4 {
            f.face(side * (2.55 + i as f64 * 0.84), 1.56, -0.997, 0.79, 2.77, 0x345762);
        }
        if lod == Lod::Near {
            f.face(3.81 * side, 1.14, -0.98, 3.34, 0.066, 0x5794ab);
            for k in 0..9 {
                f.face(side * (6. + k as f64 * 1.5), 1.53, -1.081, 0.025, 3.05, 0x406c83);
            }
        }
    }
    // A recessed doorway behind white round metal-clad columns with horizontal joints.
    f.block(0., 2.996, -1.02, 4., 0.16, 0.164, 0x718289);
    for x in [-19.5, -12., -4., 4., 12., 19.5] {
        let post = |lo: f64, hi: f64, radius: f64, color: u32| {
            b.rod(Mat::BASE, f.at(x, lo, -0.50), f.at(x, hi, -0.50), radius, color, 0.);
        };
        post(0., 3.09, 0.418, 0xd8dbdf);
        if lod == Lod::Near {
            for h in [0.82, 2.18] {
                post(h, h + 0.031, 0.433, 0x898e97);
            }
            post(0.01, 0.17, 0.437, 0xa9adb0);
        }
    }
    // The long reflective upper band has five courses and projecting pale rails.
    f.block(0., 3.95, -0.135, 40., 1.50, 0.27, 0xd5dbdd);
    for s in [-1., 1.] {
        f.block(s * 19.25, 6.4, -0.134, 1.50, 3.4, 0.268, 0xe0e5e3);
    }
    for (j, tint) in [0x719eae, 0x84abbb, 0x7ca3b2, 0x94b5c1, 0x749aa9].into_iter().enumerate() {
        let y = 4.7 + j as f64 * 0.68;
        f.face(0., y + 0.34, 0.011, 37., 0.68, tint);
        if lod == Lod::Near {
            for i in 0..22 {
                if (i + j * 3) % 5 < 2 {
                    f.face(((i as f64 + 0.5) / 22. - 0.5) * 37., y + 0.34, 0.027, 37. / 22., 0.62, tint + 0x060605);
                }
            }
        }
    }
    for i in 0..=22 {
        f.block((i as f64 / 22. - 0.5) * 37., 6.4, 0.028, 0.052, 3.39, 0.078, 0x879496);
    }
    for i in 0..=5 {
        f.block(0., 4.7 + i as f64 * 0.68, 0.053, 37.10, 0.085, 0.174, ENAMEL);
    }
}

/// #32209. Replaces the 24 m projecting canopy, stays and old printed band.
/// The clear portion of the face spans x ±2.10 and y 3.275..3.765.
pub fn name_band(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    f.block(0., 3.52, PORCH / 2., 24., 0.58, PORCH, FASCIA);
    for y in [3.216, 3.824] {
        f.block(0., y, 1.047, 24.02, 0.04, 2.134, ENAMEL);
    }
    if lod == Lod::Near {
        for i in -5..=5 {
            if i != 0 {
                f.face(2.25 * i as f64, 3.52, PORCH + 0.013, 0.017, 0.55, 0x396884);
            }
        }
        for i in -29..=29 {
            f.block(i as f64 * 0.4, 3.184, 1.046, 0.033, 0.035, 2.06, 0xa8b3b5);
        }
    }
}

/// #38908. A single adjacent bay below the viaduct. This view shows blue
/// recesses, a dark red reveal and white panels, not a second station doorway.
/// Fit only on an identified blank side bay, in place of its generic windows.
pub fn under_bay(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    f.block(0., 1.55, -0.51, 8.32, 3.10, 0.14, 0x4589a1);
    for x in [-3.68, -1.36, 1.16, 3.68] {
        f.block(x, 1.57, -0.22, 0.79, 3.14, 0.50, 0x5798b3);
        if lod == Lod::Near {
            f.face(x, 1.48, 0.043, 0.78, 0.018, 0x46728a);
            f.block(x, 0.083, -0.216, 0.82, 0.166, 0.539, STONE);
        }
    }
    f.block(0., 3.16, -0.267, 8.32, 0.16, 0.64, ENAMEL);
    f.block(0., 3.283, -0.041, 8.32, 0.09, 0.17, 0x855251);
    f.block(0., 4.515, -0.07, 8.32, 2.382, 0.24, 0xced3d6);
    f.block(0., 4.47, 0.063, 8.32, 0.033, 0.043, 0x929fa6);
    if lod == Lod::Near {
        for i in -2..=2 {
            f.face(i as f64 * 1.664, 4.515, 0.069, 0.017, 2.38, 0x9ca5a9);
        }
        for x in [-2.51, -0.1, 2.44] {
            f.block(x, 2.48, -0.385, 1.25, 0.068, 0.164, 0x356379);
        }
    }
}

const PLATFORM: f64 = 1.124; // 1.15 m train floor minus 26 mm
const EAVE: f64 = 5.75;
const SILL: f64 = 1.00;

/// One straight bay of the shed. Align the cross-rib and both tapered posts
/// at the old rib station d. Fit separate short end pieces at the blind walls.
/// Replace only complete bays, not the catenary, end walls or track supports.
#[derive(Clone, Copy)]
pub struct Fit {
    pub half_span: f64,
    pub pitch: f64,
}

const TYPICAL: Fit = Fit { half_span: 10.6, pitch: 5.2 };

impl Fit {
    // A nominal sample is not a site survey. Use (hi-lo)/2 and length/ceil(length/5.3).
    fn valid(self) -> bool {
        (8.0..=16.0).contains(&self.half_span) && (3.0..=5.3).contains(&self.pitch)
    }

    /// Origin at rail level on the shed axis, local x across the tracks, z along.
    /// Replaces roof skins, ribs, eave plates and two lamp stems in this bay.
    /// Keep the existing suspension and its 7.55 m seat. Clearance at a hanger
    /// depends on the actual track offset, so do not place ribs at the hangers.
    pub fn roof_bay(self, b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
        if !self.valid() {
            return;
        }
        let f = Frame::new(b, p, yaw);
        let half = self.pitch * 0.5;
        let curve = [[0., 7.82], [1.75, 7.69], [5.3, 6.98], [self.half_span, EAVE]];
        for s in [-1., 1.] {
            for (i, pair) in curve.windows(2).enumerate() {
                let [[u, y], [v, h]] = [pair[0], pair[1]];
                let span = |a: f64, z: f64, lift: f64, tint| {
                    let point = |t: f64, d| [s * (u + (v - u) * t), y + (h - y) * t + lift, d];
                    sheet(&f, [point(0., a), point(0., z), point(1., z), point(1., a)], tint);
                };
                if i == 0 {
                    // #30111. Frosted turquoise ridge, transverse panes and narrow long bars.
                    span(-half, half, 0., 0x82c8b3);
                    span(-half, half, -0.037, 0xa5f1d9);
                    for j in 0..4 {
                        let d = (j as f64 - 1.5) * self.pitch / 4.;
                        ribbon(&f, [s * u, y - 0.061], [s * v, h - 0.061], d, 0.06, 0.055, ENAMEL);
                    }
                    for t in [0.38, 0.72] {
                        f.block(s * v * t, y + (h - y) * t - 0.065, 0., 0.046, 0.06, self.pitch, ENAMEL);
                    }
                } else {
                    span(-half, half, 0., 0x8b9089);
                    span(-half, half, -0.082, 0xaeb6aa);
                    if lod == Lod::Near {
                        for j in -4..=4 {
                            if j != 0 {
                                ribbon(
                                    &f,
                                    [s * u, y - 0.097],
                                    [s * v, h - 0.097],
                                    j as f64 * self.pitch / 10.,
                                    0.036,
                                    0.027,
                                    0x9aa394,
                                );
                            }
                        }
                    }
                }
                let a = [s * u, y - 0.165];
                let e = [s * v, h - 0.165];
                ribbon(&f, a, e, 0., 0.197, 0.17, 0xdedacd);
                if lod == Lod::Near {
                    ribbon(&f, [a[0], a[1] - 0.099], [e[0], e[1] - 0.099], 0., 0.027, 0.244, 0xd1cfc3);
                }
                f.block(s * (v - 0.05), h - 0.09, 0., 0.10, 0.18, self.pitch, ENAMEL);
            }
            ribbon(&f, [s * (self.half_span - 0.26), 4.78], [s * (self.half_span - 1.24), 5.92], 0., 0.183, 0.17, ENAMEL);
            f.block(s * 5.3, 6.065, 0., 0.044, 1.50, 0.044, JOINT);
            let q = f.at(s * 5.3, 5.28, 0.);
            b.block(Mat::LAMP, q.x, q.y, q.z, 0.306, 0.082, 0.306, 0xfff4dd, yaw);
            if lod == Lod::Near {
                f.block(s * 5.3, 5.327, 0., 0.337, 0.038, 0.337, 0x777f7a);
            }
        }
    }

    /// Origin on the platform, at x = lo or hi. Turn +Z inwards for both sides.
    /// Replace the old 3.94/4.81 horizontal split, trim and straight square columns.
    /// Preserve the outer skin below the platform, the sign and the solid ends.
    pub fn wall_bay(self, b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
        if !self.valid() {
            return;
        }
        let f = Frame::new(b, p, yaw);
        let half = self.pitch / 2.;
        // #38914, #33741. Low plinth with a projecting polished stone sill.
        f.block(0., 0.465, 0.08, self.pitch, 0.93, 0.16, 0x96adaa);
        f.block(0., 0.962, 0.132, self.pitch, 0.076, 0.264, STONE);
        f.block(0., 0.103, 0.17, self.pitch, 0.19, 0.034, 0x768986);
        f.block(0., 0.472, 0.297, 0.506, 0.944, 0.304, 0x829695);
        f.block(0., 0.98, 0.341, 0.584, 0.08, 0.25, 0xb2baba);
        // Low sliding sash, taller translucent panes above it. The shallow bow
        // consists of chords; neither curvature nor glazing tint was measured.
        let panes = [[SILL, 0.074], [1.65, 0.036], [2.52, 0.006], [3.49, 0.003], [EAVE - PLATFORM, 0.049]];
        for (row, pair) in panes.windows(2).enumerate() {
            let [y, z] = pair[0];
            let [h, k] = pair[1];
            let tint = if row == 0 { 0x91b2bd } else { 0xc3d3d2 };
            let bar = if row == 0 { 0x546964 } else { 0x98a9a2 };
            let points = [f.at(-half, y, z), f.at(half, y, z), f.at(half, h, k), f.at(-half, h, k)];
            let [l, r, t, u] = points;
            b.quad(Mat::GLASS, l, r, t, u, tint, 2.);
            f.block(0., y, z, self.pitch, if row < 2 { 0.101 } else { 0.061 }, 0.104, bar);
            let divisions = if row == 0 { 8 } else { 4 };
            for i in 0..divisions {
                let x = self.pitch * ((i as f64 + 0.5) / divisions as f64 - 0.5);
                upright(&f, x, [y, z], [h, k], [0.054, 0.086], Mat::BASE, bar);
                if row == 0 && lod == Lod::Near {
                    f.block(x, 1.34, 0.113, 0.031, 0.134, 0.077, JOINT);
                }
            }
        }
        // The profile widens towards the rafter. Side faces and front are split
        // at the paint line, the back remains flat against the window frame.
        let base = post(SILL);
        let stripe = post(1.57);
        let cap = post(EAVE - PLATFORM);
        sheet(&f, cap, ENAMEL);
        for (bottom, top, color) in [(base, stripe, MINT), (stripe, cap, ENAMEL)] {
            for j in 0..4 {
                let next = (j + 1) % 4;
                sheet(&f, [bottom[j], bottom[next], top[next], top[j]], color);
            }
        }
        if lod == Lod::Near {
            for side in [0, 1] {
                let [x, y, z] = base[side];
                let [u, h, k] = cap[side];
                let edge = |x: f64, y: f64, z: f64| [[x - 0.017, y, z + 0.012], [x + 0.017, y, z + 0.012]];
                let [a, b] = edge(x, y, z);
                let [c, d] = edge(u, h, k);
                sheet(&f, [a, b, d, c], 0x83938c);
                sheet(&f, [base[side], [a, b][side], [c, d][side], cap[side]], 0x7b8c84);
            }
            for x in [-0.099, 0.099] {
                f.block(x, 1.057, 0.342, 0.035, 0.043, 0.072, JOINT);
            }
        }
    }
}

fn post(y: f64) -> [[f64; 3]; 4] {
    let t = (y - SILL) / (EAVE - PLATFORM - SILL);
    let w = 0.152 + 0.145 * t;
    let z = 0.32 + 0.19 * t;
    [[-w, y, z], [w, y, z], [w, y, -0.012], [-w, y, -0.012]]
}

// Rotate the rectangular section as well as its centreline, including on
// plumb members. The generic round rod can choose any roll about its axis.
fn upright(f: &Frame<'_>, x: f64, [y, z]: [f64; 2], [h, k]: [f64; 2], [w, d]: [f64; 2], key: Mat, color: u32) {
    let (dy, dz) = (h - y, k - z);
    let center = f.at(x, (y + h) * 0.5, (z + k) * 0.5);
    let q = *Quaternion::default().set_from_euler(Euler::ordered(dz.atan2(dy), f.yaw, 0., Order::YXZ));
    let m = *Matrix4::new().compose(center, q, v3(w, dy.hypot(dz), d));
    f.batch.add(&UNITS.unit_box, key, &m, color);
}

/// Nominal samples. Use Fit with the actual platform bounds when installing.
pub fn roof_bay(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    TYPICAL.roof_bay(b, p, yaw, lod);
}

pub fn wall_bay(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    TYPICAL.wall_bay(b, p, yaw, lod);
}

// The existing walk surface fixes these values. The photographs show neither
// the total run nor the number of treads. The landing belongs to tread 18.
const RISE: f64 = 0.156;
const STEPS: usize = 38;
const DROP: f64 = STEPS as f64 * RISE;
const REST: f64 = 1.14;

fn tread(i: usize) -> (f64, f64, f64) {
    let len = 0.32 + if i == 18 { REST } else { 0. };
    let start = -7. + i as f64 * 0.32 + if i > 18 { REST } else { 0. };
    (start, len, DROP - (i + 1) as f64 * RISE)
}

/// #35135 shows the bottom flight from the hall. #32211 is a separate view
/// of an escalator and cannot establish a side, count or connection here.
/// p at (well.d, well.x, floor-5.928); +Z goes DOWN to the hall, i.e. stairs_way.
/// Replace underpass_steps_facing for the existing 2.16 × 14 m well only;
/// retain the upper guard, tactile strip, exit sign, floor opening and hall path.
pub fn stairs(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    f.block(0., DROP - 6.17, 0., 2.16, 0.039, 14.02, 0x202423);
    for i in 0..STEPS {
        let (a, w, h) = tread(i);
        // A continuous folded surface avoids hidden overlapping step boxes.
        let side = |x: f64| [[x, h + RISE, a], [x, h, a], [x, h, a + w]];
        let [u, v, j] = side(-1.07);
        let [s, t, k] = side(1.07);
        sheet(&f, [v, j, k, t], if i == 18 { 0xbabbb6 } else { 0xa8aaa7 });
        sheet(&f, [u, v, t, s], 0x90948f);
        if lod == Lod::Near {
            f.block(0., h + 0.002, a + w - 0.035, 2.097, 0.018, 0.045, 0x666964);
        }
    }
    // Last tread ends at +6.30, then a level 700 mm approach to the existing door.
    f.block(0., -0.066, 6.65, 2.14, 0.132, 0.7, 0x848782);
    let (rest, run, level) = tread(18);
    let flights = [(-7., DROP - RISE, rest, level), (rest, level, rest + run, level), (rest + run, level, 6.30, 0.)];
    for s in [-1., 1.] {
        let rail = |z: f64, y: f64, h: f64| f.at(s * 0.999, y + h, z);
        // The two hall-side glass infills and paired stainless rails are visual
        // fittings only. They leave 1.93 m clear between the inner handrails.
        for (j, (z0, y0, z1, y1)) in flights.into_iter().enumerate() {
            let n = if j == 1 { 1 } else { 5 };
            let at = |i: usize| {
                let t = i as f64 / n as f64;
                (z0 + (z1 - z0) * t, y0 + (y1 - y0) * t)
            };
            let x = s * 1.07;
            sheet(&f, [[x, -0.24, z0], [x, -0.24, z1], [x, y1 + RISE, z1], [x, y0 + RISE, z0]], 0x939997);
            for i in 0..n {
                let ((z, h), (u, k)) = (at(i), at(i + 1));
                b.quad(Mat::GLASS, rail(z, h, 0.12), rail(u, k, 0.12), rail(u, k, 0.79), rail(z, h, 0.79), 0x80a8a1, 2.);
                let post =
                    |dz: f64, y: f64| upright(&f, s * 0.999, [y - 0.16, dz], [y + 0.956, dz], [0.04, 0.042], Mat::STEEL, ALLOY);
                post(z, h);
                if j == 2 && i + 1 == n {
                    post(u, k);
                }
            }
            b.rod(Mat::STEEL, rail(z0, y0, 0.954), rail(z1, y1, 0.954), 0.031, ALLOY, 0.);
            if lod == Lod::Near {
                for h in [0.13, 0.798] {
                    upright(&f, s * 0.999, [y0 + h, z0], [y1 + h, z1], [0.044, 0.062], Mat::STEEL, ALLOY);
                }
            }
        }
        b.rod(Mat::STEEL, rail(6.30, 0., 0.954), rail(6.57, 0., 0.954), 0.031, ALLOY, 0.);
        b.rod(Mat::STEEL, rail(6.57, 0., 0.954), rail(6.57, 0., 0.), 0.031, ALLOY, 0.);
    }
}

#[cfg(test)]
pub(super) const SAMPLES: &[super::Sample] = &[
    ("lower_front", lower_front),
    ("name_band", name_band),
    ("under_bay", under_bay),
    ("roof_bay", roof_bay),
    ("wall_bay", wall_bay),
    ("stairs", stairs),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shed_bays_share_the_eave_and_keep_the_low_sill() {
        assert!((SILL - 1.).abs() < 1e-9);
        for fit in [Fit { half_span: 8., pitch: 3. }, TYPICAL, Fit { half_span: 16., pitch: 5.3 }] {
            assert!(fit.valid());
            let crown = post(EAVE - PLATFORM);
            assert!((crown[0][1] + PLATFORM - EAVE).abs() < 1e-9);
            assert!(crown[1][0] > post(SILL)[1][0]);
            assert!(crown[1][2] < 0.55 && crown[1][0] < fit.pitch / 4.);
            assert!(fit.half_span - 1.24 > 5.3);
        }
        for (r, w) in [(7.99, 5.), (16.01, 5.), (10., 2.99), (10., 5.31), (10., f64::NAN)] {
            assert!(!Fit { half_span: r, pitch: w }.valid());
        }
    }

    #[test]
    fn hall_stair_uses_the_existing_step_edges() {
        let mut z = -7.;
        let mut y = DROP;
        for i in 0..STEPS {
            let (a, w, h) = tread(i);
            assert!((a - z).abs() < 1e-9 && (h + RISE - y).abs() < 1e-9);
            if i == 18 {
                assert!((a + 1.24).abs() < 1e-9 && (a + w - 0.22).abs() < 1e-9);
            }
            (z, y) = (a + w, h);
        }
        assert!((z - 6.30).abs() < 1e-9 && (y - 0.).abs() < 1e-9);
    }

    #[test]
    fn band_has_a_clear_border() {
        let [x, y, z] = NAME_FACE.center;
        let [w, h] = NAME_FACE.size;
        assert_eq!(z, PORCH);
        assert_eq!(NAME_FACE.turn, 0.);
        assert!(x.abs() + w / 2. < 2.25 - 0.017);
        assert!(y - h / 2. > 3.236 && y + h / 2. < 3.804);
        assert!((w / h - 1200. / 140.).abs() < 1e-9);
    }
}

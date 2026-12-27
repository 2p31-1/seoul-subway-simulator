//! Partial shells for street access. None of these functions choose a site.
use super::{Batch, Frame, Lod, Mat, Vector3, sheet};

const STEEL: u32 = 0xa7aaaa;
const GLASS: u32 = 0x85b8ad;

fn pane(f: &Frame<'_>, corners: [[f64; 3]; 4], tint: u32) {
    let [a, b, c, d] = corners.map(|[x, y, z]| f.at(x, y, z));
    f.batch.quad(Mat::GLASS, a, b, c, d, tint, 1.);
}

// Round grip along a straight segment in the YZ plane.
// The contact ends of the rails are open where the next section meets them.
fn rail(f: &Frame<'_>, x: f64, a: [f64; 2], b: [f64; 2], r: f64, sides: usize, color: u32) {
    let (dy, dz) = (b[0] - a[0], b[1] - a[1]);
    let norm = r / dy.hypot(dz);
    let point = |[y, z]: [f64; 2], i: usize| {
        let (s, c) = (std::f64::consts::TAU * (i % sides) as f64 / sides as f64).sin_cos();
        [x + r * c, y + norm * s * dz, z - norm * s * dy]
    };
    for i in 0..sides {
        sheet(f, [point(a, i), point(a, i + 1), point(b, i + 1), point(b, i)], color);
    }
}

/// #28247. Both wall rails follow the same pitch at two heights. Replace the
/// single rail on a matching straight flight, never the treads. Origin on the
/// lower landing centreline, +Z uphill. Width, pitch and bracket spacing estimated.
pub fn paired_wall_grips(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    for side in [-1., 1.] {
        for h in [0.63, 0.92] {
            rail(&f, side * 1.2, [h, 0.], [h + 1.12, 2.4], 0.022, if near { 8 } else { 5 }, 0xa2a4a4);
            let count = if near { 4 } else { 2 };
            for i in 0..count {
                let t = 0.06 + 0.88 * i as f64 / (count - 1) as f64;
                let y = h + t * 1.12;
                let z = 2.4 * t;
                f.block(side * 1.2, y - 0.046, z, 0.018, 0.078, 0.018, STEEL);
                f.block(side * 1.2625, y - 0.081, z, 0.125, 0.018, 0.02, 0x777e80);
                if near {
                    f.block(side * 1.312, y - 0.081, z, 0.02, 0.065, 0.065, 0x96999a);
                }
            }
        }
    }
}

/// #28246. Four strips of light glazing over the landing, inset side beams
/// and narrow transverse lights. Replace only the head of an open stair hood.
/// Origin under the front edge, +Z street. Five visible bays modelled at
/// estimated spacing. The distant lowered section and any left wall are omitted.
pub fn grid_light_shelter(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    const FRAME: u32 = 0x414245;
    for side in [-1., 1.] {
        let x = side * 1.88;
        for z in [-0.56, -3.72] {
            f.block(x, 1.42, z, 0.19, 2.84, 0.19, 0x93908c);
            if near {
                f.block(x, 2.76, z, 0.24, 0.14, 0.27, 0x73716c);
                f.block(x, 0.068, z, 0.214, 0.13, 0.214, 0x646567);
            }
        }
        f.block(x, 2.925, -2.25, 0.16, 0.17, 4.5, FRAME);
    }
    for x in [-0.92, 0., 0.92] {
        f.block(x, 2.956, -2.25, 0.075, 0.108, 4.49, FRAME);
    }
    for j in 0..=5 {
        let z = -0.05 - 0.88 * j as f64;
        f.block(0., 2.96, z, 3.604, 0.088, 0.088, 0x4e5052);
        if j == 5 {
            break;
        }
        for i in 0..4 {
            let x = -1.84 + 0.92 * i as f64;
            pane(&f, [[x, 2.995, z], [x + 0.92, 2.995, z], [x + 0.92, 2.995, z - 0.88], [x, 2.995, z - 0.88]], 0xb2bcba);
        }
        if near || j % 2 == 0 {
            f.block(0., 2.881, z - 0.42, 1.32, 0.048, 0.09, 0x72736f);
            if near {
                f.block(0., 2.853, z - 0.42, 1.2, 0.012, 0.065, 0xe0e1d6);
            }
        }
    }
    // A single wall of clear panes behind the right-hand uprights.
    for j in 0..4 {
        let z = -0.56 - 0.79 * j as f64;
        pane(&f, [[1.88, 0.14, z], [1.88, 0.14, z - 0.79], [1.88, 2.86, z - 0.79], [1.88, 2.86, z]], 0x89a7a8);
        if near && j > 0 {
            f.block(1.88, 1.49, z, 0.024, 2.7, 0.02, STEEL);
        }
    }
    f.block(1.88, 0.08, -2.14, 0.12, 0.16, 2.99, 0x65544a);
}

/// #42534, #44865. Bare cylindrical lift exterior, with three projecting
/// collars and a louvred bay between the upper two. Replace only the skin of
/// a matching shaft. +Z faces the stone plinth, origin at its axis on grade.
/// The taller plinth of #42534 sets the proportions. The unseen entry side
/// remains open below the first collar. Radius, heights and vent arc estimated.
pub fn triple_collar_lift(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let n = if near { 24 } else { 12 };
    let step = std::f64::consts::TAU / n as f64;
    let point = |i: i32, r: f64, y: f64| {
        let (s, c) = (step * i as f64).sin_cos();
        [s * r, y, c * r]
    };
    for i in -n / 2..n / 2 {
        let strip = |r: f64, y: f64, t: f64, h: f64| [point(i, r, y), point(i + 1, r, y), point(i + 1, t, h), point(i, t, h)];
        let light = if i % 2 == 0 { 0xbdbcb7 } else { 0xb7b7b4 };
        for y in [2.83, 3.75, 4.67] {
            sheet(&f, strip(1.70, y, 1.97, y), 0x82827e);
            sheet(&f, strip(1.97, y, 1.97, y + 0.26), light);
            sheet(&f, strip(1.97, y + 0.26, 1.70, y + 0.26), 0xd0d0ca);
            sheet(&f, strip(1.70, y + 0.26, 1.70, y), 0x878885);
        }
        pane(&f, strip(1.70, 3.09, 1.70, 3.75), 0x99b8b5);
        if (n / 12..n / 6).contains(&i) {
            sheet(&f, strip(1.70, 4.01, 1.70, 4.67), 0x353839);
            let slats = if near { 8 } else { 4 };
            for j in 0..slats {
                let y = 4.04 + 0.63 * j as f64 / slats as f64;
                sheet(&f, strip(1.735, y, 1.70, y + 0.04), 0xb2b2ae);
            }
        } else {
            pane(&f, strip(1.70, 4.01, 1.70, 4.67), 0x9dbcba);
        }
        if (-5 * n / 12..5 * n / 12).contains(&i) {
            let stone = if i % 2 == 0 { 0xbdb6ae } else { 0xc4bdb4 };
            sheet(&f, strip(1.76, 0., 1.76, 0.94), stone);
            sheet(&f, strip(1.76, 0.94, 1.79, 1.00), 0x999790);
            sheet(&f, strip(1.79, 1., 1.70, 1.), 0xd6d2c9);
            pane(&f, strip(1.70, 1., 1.70, 2.83), GLASS);
            sheet(&f, strip(1.70, 1., 1.70, 0.), 0x9a958e);
        }
    }
    for i in [-5 * n / 12, 5 * n / 12] {
        sheet(&f, [point(i, 1.70, 0.), point(i, 1.76, 0.), point(i, 1.76, 0.94), point(i, 1.70, 0.94)], 0xa69f98);
        sheet(&f, [point(i, 1.76, 0.94), point(i, 1.79, 1.), point(i, 1.70, 1.), point(i, 1.70, 0.94)], 0xaca59e);
    }
    for i in -5..=5 {
        let [x, _, z] = point(i * n / 12, 1.654, 0.);
        f.block(x, 2.455, z, 0.11, 4.91, 0.11, 0x737d78);
    }
}

// Glass cheek with a continuous rubber U-return. The strip extends
// horizontally to the cut at the far end of the landing.
fn return_grip(f: &Frame<'_>, x: f64, lod: Lod) {
    let near = lod == Lod::Near;
    let n = if near { 10 } else { 5 };
    let rim = |i: usize, r: f64, u: f64| {
        let (s, c) = (std::f64::consts::PI * i as f64 / n as f64).sin_cos();
        [x + u, 0.57 - r * c, -1.24 + r * s]
    };
    let wrap = |a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]| {
        let right = |[x, y, z]: [f64; 3]| [x + 0.078, y, z];
        sheet(f, [a, b, c, d], 0x202225);
        sheet(f, [right(d), right(c), right(b), right(a)], 0x202225);
        sheet(f, [b, right(b), right(c), c], 0x16191b);
        sheet(f, [a, d, right(d), right(a)], 0x242628);
    };
    for i in 0..n {
        wrap(rim(i, 0.354, -0.039), rim(i, 0.43, -0.039), rim(i + 1, 0.43, -0.039), rim(i + 1, 0.354, -0.039));
        let a = rim(i, 0.354, 0.);
        let b = rim(i + 1, 0.354, 0.);
        pane(f, [[x, a[1], -2.1], a, b, [x, b[1], -2.1]], 0x729d99);
    }
    wrap(rim(n, 0.354, -0.039), rim(n, 0.43, -0.039), [x - 0.039, 1., -2.1], [x - 0.039, 0.924, -2.1]);
    f.block(x, 0.139, -1.665, 0.142, 0.214, 0.85, 0x8a8d8d);
    if near {
        f.block(x, 0.214, -1.665, 0.154, 0.036, 0.842, 0xbbbfbe);
        f.face(x, 0.108, -1.234, 0.085, 0.067, 0x36363a);
    }
}

/// #20844. Paired brushed-metal landings with clear cheeks, four rounded
/// handrail ends and a narrow central spine. Origin at the centre of the
/// front plate edge, +Z to street. Match two adjacent lanes at the top only.
/// Replace existing heads, not the control posts, stair run or street steps.
/// Widths and length estimated; no direction of travel is assigned.
pub fn twin_glass_returns(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    for side in [-1., 1.] {
        let x = side * 0.75;
        f.block(x, 0.018, -1.05, 1.46, 0.036, 2.1, 0x828782);
        for u in [0.088, 1.406] {
            return_grip(&f, side * u, lod);
        }
        for d in [-0.25, -0.72, -1.19, -1.66] {
            f.floor(x, 0.038, d, 1.12, 0.016, 0x565a59);
        }
        if lod == Lod::Near {
            for i in -10..=10 {
                f.floor(x + i as f64 * 0.05, 0.039, -1.87, 0.009, 0.34, 0xb5b6ad);
            }
            for u in [-0.59, 0.59] {
                f.block(x + u, 0.045, -1.05, 0.022, 0.024, 2.09, 0xb7b9b8);
            }
        }
    }
    f.block(0., 0.094, -1.675, 0.042, 0.18, 0.85, 0x5c6363);
}

// Glass outside the columns. Keep the door cut-out, threshold and
// interior unobstructed for the existing lift equipment.
fn clear_shaft(f: &Frame<'_>, lod: Lod, tint: u32, frame: u32) {
    const HEIGHT: f64 = 4.52;
    for s in [-1., 1.] {
        let x = 1.45 * s;
        let post = 1.29 * s;
        for z in [-0.16, -2.86] {
            f.block(post, 2.135, z, 0.14, 4.27, 0.14, frame);
            if lod == Lod::Near {
                // Small point supports from the frame out to the side glazing.
                for y in [0.23, 2.45, 3.37, 4.17] {
                    f.block(1.373 * s, y, z, 0.184, 0.05, 0.05, STEEL);
                }
            }
        }
        f.block(post, 4.32, -1.51, 0.144, 0.14, 2.86, frame);
        f.block(post, 3.35, -1.51, 0.12, 0.105, 2.72, frame);
        for j in 0..3 {
            let z = -1.01 * j as f64;
            pane(f, [[x, 0., z], [x, 0., z - 1.01], [x, HEIGHT, z - 1.01], [x, HEIGHT, z]], tint);
            if lod == Lod::Near && j > 0 {
                f.block(x, 2.26, z, 0.009, 4.51, 0.014, 0x586964);
            }
        }
        // Two tall sidelights and the front top panes.
        f.panel(Mat::GLASS, s * 1.185, 1.275, 0., 0.53, 2.55, tint);
        f.panel(Mat::GLASS, s * 0.725, 3.535, 0., 1.45, 1.97, tint);
        if lod == Lod::Near {
            for y in [2.51, 3.38, 4.30] {
                f.block(post, y, -0.06, 0.052, 0.052, 0.15, STEEL);
                f.block(post, y, 0.018, 0.088, 0.08, 0.018, 0xb4b8b8);
            }
        }
    }
    for z in [-0.16, -2.86] {
        f.block(0., 4.32, z, 2.46, 0.134, 0.14, frame);
        f.block(0., 3.35, z, 2.46, 0.108, 0.11, frame);
    }
    f.block(0., 4.32, -1.51, 0.125, 0.13, 2.65, frame);
    f.panel(Mat::GLASS, 0., 2.26, -3.03, 2.9, HEIGHT, tint);
    pane(f, [[-1.45, HEIGHT, 0.], [1.45, HEIGHT, 0.], [1.45, HEIGHT, -3.03], [-1.45, HEIGHT, -3.03]], tint);
    if lod == Lod::Near {
        f.block(0., 3.536, 0., 0.014, 1.964, 0.012, 0x586964);
    }
}

/// #43778. Clear green shaft with an exposed light inner frame, tension
/// rods and a frameless projecting glass awning. Replace the outer cage
/// only if this variant is confirmed. Anchor at the front sill centre, +Z
/// towards the ramp. Dimensions and the unobserved rear outline estimated.
pub fn stayed_glass_lift(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    clear_shaft(&f, lod, 0x83b8a8, 0xb1beb6);
    pane(&f, [[-1.39, 2.79, 1.14], [1.39, 2.79, 1.14], [1.39, 2.79, -0.11], [-1.39, 2.79, -0.11]], 0x79a69c);
    f.block(0., 2.79, 1.14, 2.8, 0.03, 0.026, 0x54756c);
    f.block(0., 2.79, -0.104, 2.58, 0.06, 0.067, 0x779085);
    f.block(0., 2.505, -0.085, 2.58, 0.096, 0.158, 0x687e77);
    for s in [-1., 1.] {
        f.block(0.949 * s, 1.255, -0.07, 0.092, 2.51, 0.178, 0x8b9e97);
        for x in [0.39, 1.255] {
            rail(&f, x * s, [2.79, 1.025], [3.35, -0.16], 0.013, if lod == Lod::Near { 6 } else { 4 }, 0x626c67);
            if lod == Lod::Near {
                f.block(x * s, 2.79, 1.025, 0.062, 0.038, 0.06, STEEL);
                f.block(x * s, 3.31, -0.065, 0.063, 0.058, 0.17, STEEL);
            }
        }
    }
}

/// #23537. Open-front replacement shell with point fixings, brushed jambs,
/// deep side vents and a flat cantilevered brow. Origin at the front sill
/// centre, +Z to the approach. Approximate span. No car, graphics or ramp.
pub fn vented_glass_lift(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    clear_shaft(&f, lod, 0x9ac1bb, 0x758884);
    f.block(0., 2.36, -0.012, 1.88, 0.38, 0.23, 0xaaa9a3);
    f.block(0., 2.527, -0.005, 1.91, 0.05, 0.239, 0xbbbbb4);
    f.block(0., 2.4, 0.108, 0.71, 0.096, 0.024, 0x252c2e);
    f.block(0., 2.795, 0.95, 2.74, 0.103, 0.095, 0xc6cac9);
    pane(&f, [[-1.34, 2.816, 0.95], [1.34, 2.816, 0.95], [1.34, 2.816, -0.17], [-1.34, 2.816, -0.17]], 0x85a99e);
    for s in [-1., 1.] {
        f.block(0.754 * s, 1.087, -0.006, 0.364, 2.174, 0.21, 0xabaea9);
        f.block(0.578 * s, 1.09, -0.07, 0.036, 2.18, 0.29, 0x59615f);
        f.block(1.29 * s, 2.775, 0.37, 0.081, 0.096, 1.15, 0x808480);
        f.block(1.398 * s, 4.413, -1.51, 0.121, 0.212, 3.02, 0x454e4d);
        if lod == Lod::Near {
            for j in 0..4 {
                f.block(1.45 * s, 4.34 + j as f64 * 0.05, -1.51, 0.025, 0.017, 2.99, 0x909798);
            }
            for z in [-0.24, -1.51, -2.78] {
                f.block(1.419 * s, 4.406, z, 0.081, 0.205, 0.04, 0x4c5251);
            }
        }
    }
    if lod == Lod::Near {
        f.block(0.788, 1.04, 0.111, 0.097, 0.254, 0.032, 0x747c7b);
        for y in [0.989, 1.089] {
            f.face(0.788, y, 0.13, 0.052, 0.052, 0x2f3534);
        }
    }
}

#[cfg(test)]
pub(super) const SAMPLES: &[super::Sample] = &[
    ("paired_wall_grips", paired_wall_grips),
    ("grid_light_shelter", grid_light_shelter),
    ("triple_collar_lift", triple_collar_lift),
    ("twin_glass_returns", twin_glass_returns),
    ("stayed_glass_lift", stayed_glass_lift),
    ("vented_glass_lift", vented_glass_lift),
];

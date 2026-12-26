//! Frontage and roof variants. The masonry and window units use the same
//! metric scale as the houses viewed through the Sangbong sound screen.
use super::*;
use crate::scene::season::turf;

const STEEL: u32 = 0x989995;
const DARK: u32 = 0x4a4b48;

// Singil O2w-twbAeRQ 126, 618–621 s. Repeating 12-stretcher bay.
// Opposite windings on the two sides of the wall keep both sides visible.
pub(super) fn wall(f: &Frame<'_>, seed: u32, lod: Lod) {
    let tint = [0x9d7465, 0xb88674, 0xa28375][seed as usize % 3];
    f.block(0., 0.861, 0., 2.4, 1.722, 0.193, 0x88574a);
    let clay = facade_sites::masonry(&f.batch.kit);
    for s in [-1., 1.] {
        let at = |x, y| f.at(x * s, y, 0.099 * s);
        f.batch
            .quad(clay, at(-1.2, 0.131), at(1.2, 0.131), at(1.2, 1.74), at(-1.2, 1.74), tint, 1.);
    }
    f.block(0., 0.074, 0., 2.4, 0.148, 0.221, 0x979186);
    f.block(0., 1.754, 0., 2.4, 0.08, 0.316, 0x67594d);
    if lod == Lod::Mid {
        return;
    }
    f.block(0., 1.815, 0., 2.4, 0.058, 0.135, 0x826454);
    for i in 0..12 {
        let x = (i as f64 - 5.5) * 0.2;
        f.block(x, 1.792, 0., 0.034, 0.029, 0.329, 0x52463f);
    }
    // Blank lime render and a stepped inlay on alternate wall types.
    if seed % 3 != 0 {
        f.block(
            0.,
            1.023,
            0.105,
            2.008,
            0.944,
            0.021,
            if seed % 3 == 1 { 0xe0dacc } else { 0xcac2b1 },
        );
        for (i, w) in [0.196, 0.396, 0.596, 0.396, 0.196].into_iter().enumerate() {
            f.block(0., 0.889 + i as f64 * 0.067, 0.119, w, 0.059, 0.018, 0x874d40);
        }
    }
    f.block(0., 1.681, 0.113, 2.4, 0.033, 0.032, 0x755342);
}

/// Surface of revolution from bottom to top (radius, height). End rows
/// taper to the centre. Avoid degenerate quads at the two poles.
fn shell(profile: &[(f64, f64)], n: usize) -> Arc<Geometry> {
    let mut vertices = vec![];
    let point = |(r, y): (f64, f64), j: usize| {
        let (s, c) = js::sin_cos(2. * js::PI * (j % n) as f64 / n as f64);
        [r * s, y, r * c]
    };
    for q in profile.windows(2) {
        for j in 0..n {
            let (a, b, c, d) = (point(q[0], j), point(q[0], j + 1), point(q[1], j + 1), point(q[1], j));
            if q[0].0 > 0. {
                vertices.extend([a, b, c].into_iter().flatten());
            }
            if q[1].0 > 0. {
                vertices.extend([c, d, a].into_iter().flatten());
            }
        }
    }
    Arc::new(
        Geometry::from_lists(&[], &vertices, None, None, None)
            .compute_vertex_normals()
            .bound(),
    )
}

// j75-town-ydp-alley: blue and yellow PE tanks. The 1 tonne outline at
// handockchemical.com (1080 x 1420 mm, 380 mm opening) sets the scale.
// The reinforcing beads and pipe positions are estimates.
pub(super) fn tank(f: &Frame<'_>, seed: u32, lod: Lod) {
    static CLOSE: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        shell(
            &[
                (0., 0.),
                (0.483, 0.),
                (0.528, 0.052),
                (0.528, 0.27),
                (0.54, 0.29),
                (0.54, 0.332),
                (0.528, 0.354),
                (0.528, 0.935),
                (0.54, 0.957),
                (0.54, 0.998),
                (0.528, 1.02),
                (0.528, 1.197),
                (0.475, 1.262),
                (0.229, 1.346),
                (0., 1.346),
            ],
            14,
        )
    });
    static FAR: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        shell(
            &[(0., 0.), (0.53, 0.), (0.53, 1.21), (0.207, 1.339), (0.201, 1.417), (0., 1.417)],
            10,
        )
    });
    let pe = [0x42799e, 0xcda339, 0x37678d, 0xa4a6a5][(seed % 4) as usize];
    f.block(0., 0.138, 0., 1.205, 0.276, 1.192, 0x97938c);
    shape(f, if lod == Lod::Near { &*CLOSE } else { &*FAR }, [0., 0.276, 0.], [1.; 3], pe);
    if lod == Lod::Mid {
        return;
    }
    drum(f, [0., 1.651, 0.], 0.408, 0.071, 0x4e5957);
    f.block(0., 1.696, 0., 0.131, 0.021, 0.039, DARK);
    for x in [-0.46, 0.46] {
        f.block(x, 0.281, 0., 0.085, 0.026, 1.174, 0x727674);
    }
    let side = if seed & 1 == 0 { -1. } else { 1. };
    let x = side * 0.236;
    for (height, z) in [(0.405, 0.582), (1.448, 0.671)] {
        f.block(x, height, (z + 0.434) / 2., 0.047, 0.046, z - 0.406, 0xd4cec0);
        f.block(x, height / 2., z, 0.048, height, 0.048, 0xc9c3b6);
        f.block(x, height, z, 0.066, 0.068, 0.066, STEEL);
    }
}

// Singil at 522–534 and 549–558 s. Low pots with a rim, separate soil
// surface and two whorls of bent leaves. Vary the phyllotaxis by plot.
fn leaves(count: usize, near: bool) -> Arc<Geometry> {
    let mut vertices = Vec::new();
    for i in 0..count {
        let (s, c) = js::sin_cos(i as f64 * 2.399963);
        let inner = i % 2 == 0;
        let reach = if inner { 0.17 } else { 0.281 };
        let height = if inner { 0.448 } else { 0.236 } + (i % 4) as f64 * 0.016;
        let point = |u: f64, side: f64| {
            let r = 0.026 + u * reach;
            let y = 0.31 + height * u + if inner { 0.073 } else { 0.156 } * js::sin(u * js::PI);
            [s * r + c * side, y, c * r - s * side]
        };
        let (a, tip) = (point(0., 0.), point(1., 0.));
        let (l, r) = (point(0.57, -0.048), point(0.57, 0.048));
        let mut leaf = |a: Point, b: Point, c: Point| {
            vertices.extend([a, b, c, c, b, a].into_iter().flatten());
        };
        if near {
            let mut m = point(0.57, 0.);
            m[1] += 0.021;
            leaf(a, l, m);
            leaf(a, m, r);
            leaf(l, tip, m);
            leaf(m, tip, r);
        } else {
            leaf(a, l, r);
            leaf(l, tip, r);
        }
    }
    Arc::new(
        Geometry::from_lists(&[], &vertices, None, None, None)
            .compute_vertex_normals()
            .bound(),
    )
}

pub(super) fn planter(f: &Frame<'_>, seed: u32, lod: Lod) {
    static POT: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        shell(
            &[
                (0., 0.),
                (0.117, 0.),
                (0.166, 0.276),
                (0.18, 0.282),
                (0.18, 0.322),
                (0.152, 0.322),
                (0.142, 0.287),
                (0., 0.287),
            ],
            12,
        )
    });
    static SIMPLE: LazyLock<Arc<Geometry>> = LazyLock::new(|| shell(&[(0., 0.), (0.118, 0.), (0.176, 0.319), (0., 0.319)], 8));
    static CLOSE: LazyLock<Arc<Geometry>> = LazyLock::new(|| leaves(13, true));
    static FAR: LazyLock<Arc<Geometry>> = LazyLock::new(|| leaves(9, false));
    let clay = [0x994e39, 0x7d7167, 0xb97456][(seed % 3) as usize];
    let near = lod == Lod::Near;
    shape(f, if near { &*POT } else { &*SIMPLE }, [0.; 3], [1.; 3], clay);
    if near {
        drum(f, [0., 0.302, 0.], 0.296, 0.024, 0x554239);
    }
    // The leaves dry up in winter.
    let green = if seed & 1 == 0 { 0x60793e } else { 0x425e35 };
    let (crown, turn) = (if near { &*CLOSE } else { &*FAR }, f.yaw + f64::from(seed % 19) * 0.51);
    f.batch.solid(crown, turf(f.batch, Mat::BASE), f.p.x, f.p.y, f.p.z, 1., 1., 1., green, turn);
}

// Folded towel over the rail, with shallow fluting along the selvedge.
// Both faces are needed when looking up from a neighbouring street.
fn drape(n: usize) -> Arc<Geometry> {
    let mut pos = Vec::new();
    let sample = |i: usize, y: f64, x: f64| {
        let t = i as f64 / n as f64;
        [
            x + 0.013 * js::sin(t * 4. * js::PI) * (0.16 - y),
            y - 0.009 * js::sin(t * js::PI),
            0.416 * (t - 0.5),
        ]
    };
    for i in 0..n {
        for row in [[-0.543, -0.016], [0.016, -0.016], [0.016, 0.016], [-0.344, 0.023]].windows(2) {
            let [[y0, x0], [y1, x1]] = [row[0], row[1]];
            let (a, b, c, d) = (sample(i, y0, x0), sample(i + 1, y0, x0), sample(i + 1, y1, x1), sample(i, y1, x1));
            pos.extend([a, b, c, c, d, a, c, b, a, a, d, c].into_iter().flatten());
            if n == 1 {
                break; // only the hanging silhouette at street distance
            }
        }
    }
    Arc::new(Geometry::from_lists(&[], &pos, None, None, None).compute_vertex_normals().bound())
}

// Winged rack. Commercial folding racks around W=0.57, H=1.03 m give a
// reference. The two one-piece rails and the spread are estimated.
pub(super) fn rack(f: &Frame<'_>, seed: u32, lod: Lod) {
    static FOLDS: LazyLock<Arc<Geometry>> = LazyLock::new(|| drape(6));
    static FLAT: LazyLock<Arc<Geometry>> = LazyLock::new(|| drape(1));
    for sign in [-1., 1.] {
        let z = sign * 0.264;
        for s in [-1., 1.] {
            rod(f, [s * 0.495, 0.016, z], [-s * 0.474, 0.916, z], 0.019, STEEL);
        }
        rod(f, [-0.943, 1.019, z], [0., 0.815, z], 0.018, STEEL);
        rod(f, [0., 0.815, z], [0.943, 1.019, z], 0.018, STEEL);
        if lod == Lod::Near {
            f.block(0., 0.47, z, 0.054, 0.045, 0.035, DARK);
            for s in [-1., 1.] {
                f.block(0.495 * s, 0.021, z, 0.069, 0.042, 0.04, DARK);
            }
        }
    }
    for sign in [-1., 1.] {
        let fabric = match (sign < 0., seed & 1) {
            (true, 0) => 0x7b909d,
            (true, _) => 0xb2a287,
            (false, 0) => 0xd1c8b5,
            _ => 0x9faaaa,
        };
        shape(
            f,
            if lod == Lod::Near { &*FOLDS } else { &*FLAT },
            [sign * 0.591, 0.943, 0.],
            [1., if sign < 0. { 1. } else { 0.7 }, 1.],
            fabric,
        );
        if lod == Lod::Near {
            for i in 0..8 {
                let x = 0.004 + i as f64 * 0.1174;
                f.block(sign * x, 0.815 + 0.216 * x, 0., 0.009, 0.009, 0.534, STEEL);
            }
            f.block(sign * 0.942, 1.019, 0., 0.018, 0.018, 0.566, STEEL);
        } else {
            f.floor(sign * 0.591 - 0.016, 0.943, 0., 0.019, 0.542, STEEL);
            f.floor(sign * 0.942, 1.019, 0., 0.021, 0.566, STEEL);
        }
    }
}

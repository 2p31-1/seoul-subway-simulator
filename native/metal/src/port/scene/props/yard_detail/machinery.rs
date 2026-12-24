use super::*;

/// Static wash station in its parked position. +Z follows the wash road.
/// washer(b, slab_centre, yaw, seed, lod). Twin recessed side brushes;
/// the 4.2 m gap follows the shed door, not a measured loading gauge.
/// Estimated form from generic rail wash photographs, no overhead arch.
pub fn washer(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let (enamel, bristle) = if seed & 1 == 0 {
        (0x36708b, 0x315066)
    } else {
        (0x4e8184, 0x264b59)
    };
    for s in [-1., 1.] {
        let brush = 2.62 * s;
        let frame = 3.34 * s;
        f.block(3.04 * s, 0.09, 0., 1.67, 0.18, 2.76, 0x848783);
        f.block(3.7 * s, 2.16, 0., 0.079, 4.08, 2.56, 0x94a9aa);
        for z in [-1.18, 1.18] {
            f.block(frame, 2.285, z, 0.204, 4.23, 0.213, enamel);
            if lod == Lod::Near {
                f.block(frame, 0.289, z, 0.38, 0.218, 0.35, TRIM);
                f.block(2.89 * s, 4.14, z, 1.01, 0.125, 0.16, STEEL);
                f.block(2.435 * s, 2.253, z, 0.076, 3.84, 0.076, TRIM);
                for i in 0..6 {
                    let y = 0.67 + 0.626 * i as f64;
                    f.block(2.366 * s, y, z, 0.118, 0.059, 0.091, 0xb89859);
                }
            }
        }
        f.block(frame, 4.35, 0., 0.26, 0.245, 2.59, enamel);
        f.block(3.56 * s, 4.217, 0., 0.35, 0.101, 2.56, STEEL);
        f.block(2.98 * s, 4.335, 0., 0.98, 0.184, 0.32, enamel);
        f.block(brush, 4.628, 0., 0.362, 0.414, 0.405, TRIM);
        f.block(brush, 2.29, 0., 0.137, 4.25, 0.137, STEEL);
        if lod == Lod::Near {
            f.block(3.47 * s, 2.045, 1.18, 0.59, 1.12, 0.336, 0xaeb5b0);
            f.face(3.47 * s, 2.294, 1.352, 0.406, 0.16, 0x39434a);
            for i in -1..=1 {
                f.face(
                    3.47 * s + 0.112 * i as f64,
                    2.294,
                    1.357,
                    0.057,
                    0.058,
                    if i == 1 { 0xbb613e } else { 0x998b61 },
                );
            }
            for z in [-1.18, 1.18] {
                bar(&f, [3.37 * s, 3.58, z], [2.67 * s, 4.32, 0.], 0.088, STEEL);
            }
            f.floor(brush, 0.185, 0., 0.694, 2.45, 0x464d4c);
            for i in -8..=8 {
                f.floor(brush, 0.19, 0.144 * i as f64, 0.67, 0.032, 0x808786);
            }
        }
        let layers = if lod == Lod::Near { 8 } else { 1 };
        let h = 3.63 / layers as f64;
        for i in 0..layers {
            let alt = i % 2 == 1;
            let width = if alt { 0.87 } else { 0.938 };
            let y = 0.51 + h * (i as f64 + 0.5);
            piece(
                &f,
                &UNITS.tube,
                [brush, y, 0.],
                [width, h + 0.002, width],
                [0., i as f64 * 0.195, 0.],
                if alt { 0x688d9b } else { bristle },
            );
        }
    }
    v3(7.82, 4.9, 2.82)
}

// Four overlapping ceramic sheds. Closed by the metal seats at the ends.
// Individual frusta use separate normals; every post shares this mesh.
static INSULATOR: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let mut pos = Vec::new();
    for ring in 0..4 {
        let y = 0.085 * ring as f64;
        for (a, r, b, s) in [(y, 0.046, y + 0.014, 0.104), (y + 0.014, 0.104, y + 0.085, 0.046)] {
            for i in 0..8 {
                let point = |j: usize, h: f64, r: f64| {
                    let angle = j as f64 * js::PI / 4.;
                    [r * js::sin(angle), h, r * js::cos(angle)]
                };
                let (u, v, w, t) = (point(i, a, r), point(i + 1, a, r), point(i + 1, b, s), point(i, b, s));
                for p in [u, v, w, w, t, u] {
                    pos.extend(p);
                }
            }
        }
    }
    Arc::new(Geometry::from_lists(&[], &pos, None, None, None).compute_vertex_normals().bound())
});

/// A pole bracket's visual switch only, fixed pose and no wires. +X runs
/// along the blade, +Z faces the observer. disconnector(b, bracket_top, yaw,
/// seed, lod, open). Both poses use the same maximum envelope. Generic
/// two-post railway equipment proportions; the type at each depot is unknown.
pub fn disconnector(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, open: bool) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let porcelain = if seed & 1 == 0 { 0x624034 } else { 0x483831 };
    f.block(0., 0.106, 0., 1.42, 0.212, 0.388, STEEL);
    if lod == Lod::Near {
        f.block(0., 0.222, 0., 1.452, 0.035, 0.405, TRIM);
        f.face(-0.26, 0.103, 0.196, 0.665, 0.159, TRIM);
        f.face(-0.26, 0.103, 0.198, 0.634, 0.142, 0x829092);
    }
    for s in [-1., 1.] {
        let x = s * 0.475;
        if lod == Lod::Near {
            piece(&f, &INSULATOR, [x, 0.274, 0.], [1.; 3], [0.; 3], porcelain);
            f.block(x, 0.25, 0., 0.178, 0.054, 0.18, 0x747b79);
            f.block(x, 0.633, 0., 0.149, 0.053, 0.145, TRIM);
            f.block(0.625 * s, 0.692, 0., 0.27, 0.036, 0.086, 0x94704f);
            for z in [-0.066, 0.066] {
                f.block(x, 0.724, z, 0.089, 0.142, 0.032, 0x916546);
            }
        } else {
            f.block(x, 0.432, 0., 0.143, 0.45, 0.142, porcelain);
        }
        f.block(x, 0.698, 0., 0.113, 0.124, 0.121, TRIM);
    }
    let a = if open { 1.17_f64 } else { 0. };
    let tip = [-0.475 + 0.982 * a.cos(), 0.746 + 0.982 * a.sin(), 0.];
    bar(&f, [-0.475, 0.746, 0.], tip, 0.057, 0x996941);
    if lod == Lod::Near {
        f.block(-0.475, 0.746, 0., 0.053, 0.052, 0.19, STEEL);
        bar(&f, [-0.488, 0.71, 0.101], [-0.673, 0.249, 0.147], 0.035, TRIM);
    }
    v3(1.54, 1.7, 0.42)
}

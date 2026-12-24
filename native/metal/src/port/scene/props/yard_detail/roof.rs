use super::*;

/// Ridge exhaust replacing a 1.1 × 0.9 × 1.6 m block. +Z follows the ridge.
/// roof_vent(b, ridge_surface, yaw, bay_index, lod) embeds the curb by 0.10 m.
pub fn roof_vent(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let zinc = if seed & 1 == 1 { 0xa7adab } else { 0x969d9e };
    f.block(0., 0.055, 0., 1.14, 0.31, 1.64, TRIM);
    // At |x| = 0.50 the pitched soffit is at y = 0.67091. Keep the foot at
    // 0.20 and seat the cap on the body even when Mid omits the corner posts.
    f.block(0., 0.44, 0., 1., 0.48, 1.48, 0x353e40);
    for s in [-1., 1.] {
        piece(
            &f,
            &UNITS.unit_box,
            [0.31 * s, 0.738, 0.],
            [0.646, 0.06, 1.76],
            [0., 0., -0.19 * s],
            zinc,
        );
        if lod == Lod::Mid {
            continue;
        }
        for end in [-1., 1.] {
            f.block(s * 0.51, 0.435, end * 0.74, 0.069, 0.47, 0.07, zinc);
        }
        // Sunlit folded edge, a dark recess between each louvre blade.
        for i in 0..4 {
            let h = 0.262 + i as f64 * 0.108;
            piece(
                &f,
                &UNITS.unit_box,
                [0.535 * s, h, 0.],
                [0.12, 0.028, 1.43],
                [0., 0., -s * 0.42],
                zinc,
            );
            piece(
                &f,
                &UNITS.unit_box,
                [0., h, 0.78 * s],
                [0.96, 0.028, 0.13],
                [s * 0.42, 0., 0.],
                zinc,
            );
        }
        f.block(0., 0.672, s * 0.755, 1.08, 0.098, 0.045, zinc);
        f.block(0., 0.741, s * 0.755, 0.554, 0.053, 0.045, zinc);
        f.block(s * 0.613, 0.644, 0., 0.035, 0.078, 1.765, STEEL);
    }
    if lod == Lod::Near {
        f.block(0., 0.806, 0., 0.09, 0.06, 1.77, STEEL);
    }
    v3(1.3, 0.96, 1.8)
}

/// One section of a milky daylight strip. Anchor at the roof skin midpoint.
/// Local X crosses the ridge, Z follows it. Use signed rise/run dy/dx.
/// skylight(b, centre, yaw, seed, lod, -0.06, 4., 2.2) on the +X roof.
/// Divide the half span into equal horizontal runs (typically 3–5 m).
pub fn skylight(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, slope: f64, run: f64, band: f64) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let run = run.clamp(0.5, 6.);
    let band = band.clamp(0.5, 3.);
    let a = slope.clamp(-0.3, 0.3);
    let lay = |x: f64, y: f64, z: f64, w: f64, h: f64, d: f64, c: u32| {
        piece(
            &f,
            &UNITS.unit_box,
            [x, y + a * x, z],
            [w * a.hypot(1.), h, d],
            [0., 0., a.atan()],
            c,
        );
    };
    let milk = [0xcecec1, 0xd5d7ca, 0xc3cbc7][seed as usize % 3];
    lay(0., 0.03, 0., run - 0.012, 0.055, band - 0.068, milk);
    for side in [-1., 1.] {
        lay(0., 0.044, (band / 2. - 0.026) * side, run - 0.01, 0.09, 0.052, STEEL);
    }
    if lod == Lod::Near {
        for i in -4..=4 {
            let z = i as f64 * (band - 0.16) / 10.;
            lay(
                0.,
                0.063,
                z,
                run - 0.045,
                0.026,
                0.027,
                if i % 2 == 0 { 0xb5c0bd } else { 0xdee0d3 },
            );
        }
        for side in [-1., 1.] {
            let x = (run * 0.5 - 0.025) * side;
            lay(x, 0.063, 0., 0.04, 0.077, band - 0.02, 0x879293);
            for i in -1..=1 {
                lay(x, 0.102, i as f64 * (band * 0.5 - 0.1), 0.031, 0.023, 0.031, TRIM);
            }
        }
    }
    v3(run + 0.04, 0.16 + run * a.abs(), band)
}

// Tapered, broken-edged streak in XZ. Reuse the same six triangles under
// each fastener, with progressively narrower, darker traces towards its core.
static STREAK: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let mut vertices = Vec::new();
    let outline = [[0., -0.2, 0.3], [0.11, -0.5, 0.5], [0.46, -0.13, 0.25], [1., 0., 0.035]];
    for pair in outline.windows(2) {
        let [a, l, r] = pair[0];
        let [b, u, v] = pair[1];
        vertices.extend([a, 0., l, a, 0., r, b, 0., u, b, 0., u, a, 0., r, b, 0., v]);
    }
    Arc::new(
        Geometry::from_lists(&[], &vertices, None, None, None)
            .compute_vertex_normals()
            .bound(),
    )
});

/// Localised runoff at a seam on opaque roof skin. Anchor is the upstream
/// screw row centre. The patch runs up to 1.9 m downhill, along +X if flat.
/// weathering(b, seam, yaw, seed, lod, -0.06). Near only, not a repeating tile.
pub fn weathering(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, slope: f64) -> Vector3 {
    let a = slope.clamp(-0.3, 0.3);
    let size = v3(2., 0.05 + 1.95 * a.abs(), 1.12);
    if lod == Lod::Mid {
        return size;
    }
    let f = Frame::new(b, p, yaw);
    let dir = if a > 0. { -1. } else { 1. };
    let rot = [0., if dir < 0. { js::PI } else { 0. }, -a.abs().atan()];
    for i in 0..3 {
        let r = seed.rotate_left(i * 7).wrapping_mul(0x9e3779b9).wrapping_add(1717 * i);
        let z = i as f64 * 0.41 - 0.41 + 0.05 * (r & 7) as f64 / 7.;
        let length = (0.46 + 1.38 * ((r >> 7) & 255) as f64 / 255.) * a.hypot(1.);
        let rust = i == 1 || r & 3 == 0;
        let width = 0.09 + (r & 15) as f64 * 0.006;
        for (y, scale, w, c) in [
            (0.008, 1., 1., 0x87847a),
            (0.013, 0.74, 0.57, if rust { 0x956e50 } else { 0x6e716a }),
            (0.018, 0.31, 0.39, if rust { 0x784e37 } else { 0x515854 }),
        ] {
            piece(&f, &STREAK, [0., y, z], [length * scale, 1., width * w], rot, c);
        }
        f.block(0., 0.014, z, 0.034, 0.031, 0.038, 0x505756);
    }
    size
}

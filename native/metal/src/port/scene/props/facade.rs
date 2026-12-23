//! Street and alley attachments. All origins are at the bottom of the host
//! surface, not the centre of the returned local envelope. The host pole,
//! stay and ordinary masonry wall are supplied by the surrounding scene.
use super::*;
use crate::geom::CylinderGeometry;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoleCover {
    /// Embossed anti-flyer sheet.
    Studded,
    /// Two black diagonal bands on yellow.
    Hazard,
}

// Flex the print around the shaft rather than drawing stripes on a flat board.
// Clip every coloured run at the two rims. The two meshes meet edge-to-edge
// even at the back seam and share one set of instances per colour and LOD.
fn stripe_mesh(sides: usize, odd: bool) -> Arc<Geometry> {
    let mut pos = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    for col in 0..sides {
        let u = [col as f64 / sides as f64, (col + 1) as f64 / sides as f64];
        for band in -4..4 {
            if (band & 1 != 0) != odd {
                continue;
            }
            let edge = |k: i32| u.map(|x| (x + k as f64 * 0.25).clamp(0., 1.));
            let (bottom, top) = (edge(band), edge(band + 1));
            if bottom == top {
                continue;
            }
            let base = pos.len() / 3;
            for (i, h) in [(0, bottom[0]), (1, bottom[1]), (1, top[1]), (0, top[0])] {
                let (s, c) = js::sin_cos((u[i] - 0.5) * 2. * js::PI);
                pos.extend([0.5 * s, h - 0.5, 0.5 * c]);
                normals.extend([s, 0., c]);
            }
            if top[1] > bottom[1] {
                indices.extend([base, base + 1, base + 2]);
            }
            if top[0] > bottom[0] {
                indices.extend([base, base + 2, base + 3]);
            }
        }
    }
    Arc::new(Geometry::from_lists(&indices, &pos, Some(&normals), None, None).bound())
}

static STRIPES: LazyLock<[Arc<Geometry>; 2]> = LazyLock::new(|| [stripe_mesh(24, false), stripe_mesh(24, true)]);
static DISTANT_STRIPES: LazyLock<[Arc<Geometry>; 2]> = LazyLock::new(|| [stripe_mesh(12, false), stripe_mesh(12, true)]);
static SLEEVE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 24., 1., 1.]).bound()));

// Gangbuk-gu's 2024 Solsaem installation used raised PVC pads. Stud size,
// pitch and colour are estimates. Share an entire staggered relief as one mesh.
static STUDS: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let mut pos = Vec::new();
    let mut indices = Vec::new();
    for row in 0..20 {
        let y = (row as f64 + 0.5) / 20. - 0.5;
        for col in 0..16 {
            let angle = (col as f64 + (row % 2) as f64 * 0.5) * js::PI / 8.;
            let (s, c) = js::sin_cos(angle);
            let base = pos.len() / 3;
            pos.extend([0.516 * s, y, 0.516 * c]);
            for j in 0..4 {
                let (dy, dx) = js::sin_cos(j as f64 * js::PI / 2.);
                pos.extend([0.496 * s + dx * 0.041 * c, y + dy * 0.011, 0.496 * c - dx * 0.041 * s]);
                indices.extend([base, base + j + 1, base + (j + 1) % 4 + 1]);
            }
        }
    }
    Arc::new(
        Geometry::from_lists(&indices, &pos, None, None, None)
            .compute_vertex_normals()
            .bound(),
    )
});

/// Ground centre of a concrete pole of the given diameter (m). Face +Z
/// toward the road. Size estimated from Seoul Photo 07I01207Da80000 and
/// Singil alley O2w-twbAeRQ at 615 s (wrap height about 2.4 diameters).
pub fn pole_cover(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, diameter: f64, cover: PoleCover) -> Vector3 {
    let d = if diameter.is_finite() { diameter.clamp(0.14, 0.60) } else { 0.34 };
    // Allow for the polygonal host's circumscribed radius even at mid range.
    let outer = d * 1.04 + 0.018;
    let (foot, h) = match cover {
        PoleCover::Studded => (0.23, 1.32),
        PoleCover::Hazard => (0.65, (d * 2.4).clamp(0.64, 0.98)),
    };
    let sleeve = |shape: &Arc<Geometry>, y, w, height, color: u32| {
        b.solid(shape, Mat::BASE, p.x, p.y + y, p.z, w, height, w, color, yaw);
    };
    let centre = foot + 0.5 * h;
    match cover {
        PoleCover::Studded => {
            let tint = [0x616864, 0x566263, 0x646267][seed as usize % 3];
            sleeve(&SLEEVE, centre, outer, h, tint);
            if lod == Lod::Near {
                sleeve(&STUDS, centre, outer, h, 0x88918b);
            }
        }
        PoleCover::Hazard => {
            let ink = if lod == Lod::Near { &*STRIPES } else { &*DISTANT_STRIPES };
            sleeve(&ink[0], centre, outer, h, if seed & 1 == 0 { 0xe9ac25 } else { 0xf5c237 });
            sleeve(&ink[1], centre, outer, h, 0x27292b);
        }
    }
    if lod == Lod::Near {
        for (y, colour) in [(foot, 0x514a3e), (foot + h, 0x75746b)] {
            sleeve(&SLEEVE, y, outer + 0.005, 0.019, colour);
        }
        // Torn adhesive residue stays on one side, clear of the seam.
        let a = if seed & 1 == 0 { -0.63 } else { 0.85 };
        let patch = Frame::new(b, p, yaw + a);
        let z = outer * if cover == PoleCover::Studded { 0.518 } else { 0.503 };
        let y = foot + h * (0.52 + (seed % 7) as f64 * 0.048);
        patch.face(0., y, z, 0.037, 0.071, 0xb7aa8e);
        patch.face(-0.008, y + 0.023, z + 0.001, 0.018, 0.036, 0xdad6c2);
        patch.face(0.019, y - 0.041, z, 0.012, 0.026, 0x958c75);
    }
    v3(outer * 1.10, foot + h + 0.01, outer * 1.10)
}

/// Origin at the ground anchor. Local +Z points toward the upper end of the
/// stay. Rake is horizontal run per metre of rise. Two-piece yellow housing
/// after the no. 1 stay cover (tray7 product 841). Dimensions estimated.
pub fn guy_guard(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, rake: f64) -> Vector3 {
    let rake = if rake.is_finite() { rake.clamp(0., 1.5) } else { 0.38 };
    let f = Frame::new(b, p, yaw);
    let point = |h: f64| f.at(0., h, h * rake);
    let tube = |a, z, radius, colour: u32| b.rod(Mat::BASE, point(a), point(z), radius, colour, 0.);
    let yellow = if seed & 1 == 0 { 0xfac436 } else { 0xeeb02f };
    tube(0.02, 0.15, 0.018, 0x686867);
    tube(0.15, 0.89, 0.041, yellow);
    tube(0.89, 2.08, 0.025, yellow);
    if lod == Lod::Near {
        tube(0.132, 0.18, 0.044, 0xb07c20);
        tube(0.87, 0.921, 0.045, 0xfbd556);
        tube(2.048, 2.08, 0.03, 0x976925);
        for h in [0.28, 0.49, 0.70] {
            f.block(0.043, h, h * rake, 0.027, 0.036, 0.018, 0xf2b638);
            f.face(0.049, h, h * rake + 0.01, 0.009, 0.009, 0x765a28);
        }
    }
    v3(0.12, 2.11, rake * 2.08 + 0.10)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrickDetail {
    Window,
    Corner,
    Patch,
    Screen,
}

// KS L 4201 fired clay. Common size in the Korea Price Information item
// 500502, also in CODIL OTKCRK500072, p. 134. The assumed 10 mm mortar
// gives a 200 x 67 mm pitch. Only model local relief, never tile a whole
// wall with solids. Colour and weathering follow Singil O2w-twbAeRQ, 600–615 s.
const LENGTH: f64 = 0.190;
const WIDTH: f64 = 0.090;
const HEIGHT: f64 = 0.057;
const JOINT: f64 = 0.010;
const COURSE: f64 = HEIGHT + JOINT;
const MORTAR: u32 = 0xa09686;

fn clay(seed: u32, index: usize) -> u32 {
    let mut n = seed ^ (index as u32).wrapping_mul(0x9e37_79b9);
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb_352d);
    [0x854634, 0x713d34, 0x94503e, 0xa55f48, 0x8c4939, 0x9e5542][(n >> 16) as usize % 6]
}

/// Mount at the bottom centre on the wall face. Corner uses the lower outer
/// arris shared by walls extending along -X and -Z. Keep the screen opening
/// clear behind it. Both brickwork and replacement frames are in metres.
pub fn brick_detail(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, detail: BrickDetail) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    match detail {
        BrickDetail::Window => window(&f, seed, lod),
        BrickDetail::Corner => corner(&f, seed, lod),
        BrickDetail::Patch => repair(&f, seed, lod),
        BrickDetail::Screen => screen(&f, seed, lod),
    }
}

fn window(f: &Frame<'_>, seed: u32, lod: Lod) -> Vector3 {
    // Dark jambs, a pair of sliding aluminium sashes and staggered rails.
    let near = lod == Lod::Near;
    let trim = if seed & 1 == 0 { 0xd2c9b7 } else { 0xa4aaa6 };
    let sill = COURSE;
    let lintel = 16. * COURSE;
    let height = lintel - sill;
    let y = sill + height * 0.5;
    f.block(0., y, 0.012, 1.22, height, 0.021, 0x373935);
    for (index, sign) in [-1., 1.].into_iter().enumerate() {
        let z = 0.029 + sign * 0.003;
        let glass = if ((seed >> index) & 1) == 0 { 0x4f6369 } else { 0x48635e };
        f.face(0.295 * sign, y, z, 0.534, height - 0.10, glass);
        f.block(0.58 * sign, y, 0.034, 0.04, height, 0.054, trim);
        if near {
            f.face(0.295 * sign, lintel - 0.114, z + 0.001, 0.533, 0.127, 0x617677);
            f.block(0.013 * sign, y, 0.043 + sign * 0.009, 0.024, height - 0.086, 0.018, trim);
            f.block(0., y + sign * (height * 0.5 - 0.019), 0.037, 1.12, 0.038, 0.047, trim);
        }
    }
    if !near {
        f.block(0., y, 0.043, 0.042, height, 0.021, trim);
    }
    // Projecting sill of headers with a dark drip edge, and a soldier course.
    let head = lintel + (LENGTH + JOINT) * 0.5;
    let bed = if near { MORTAR } else { clay(seed, 23) };
    f.block(0., 0.5 * sill, 0.049, 1.40, sill, 0.096, bed);
    f.block(0., head, 0.027, 21. * COURSE, LENGTH + JOINT, 0.052, bed);
    if near {
        for i in 0..14 {
            let x = (i as f64 - 6.5) * (WIDTH + JOINT);
            f.block(x, sill * 0.5, 0.056, WIDTH, HEIGHT, 0.106, clay(seed, i));
        }
        for i in 0..21 {
            let x = (i as f64 - 10.) * COURSE;
            f.block(x, head, 0.033, HEIGHT, LENGTH, 0.058, clay(seed, 14 + i));
        }
        f.block(0., 0.005, 0.096, 1.40, 0.009, 0.011, 0x4e3c32);
        f.block(0.042, y, 0.049, 0.019, 0.092, 0.023, 0x4a504e);
    }
    v3(1.41, lintel + LENGTH + JOINT, 0.11)
}

fn corner(f: &Frame<'_>, seed: u32, lod: Lod) -> Vector3 {
    // The long face returns onto the short face of the same brick.
    let h = 10. * COURSE;
    let mortar = if lod == Lod::Near { MORTAR } else { clay(seed, 1) };
    f.block(-0.094, h / 2., 0.002, 0.196, h, 0.005, mortar);
    f.block(0.002, h / 2., -0.094, 0.005, h, 0.196, mortar);
    if lod == Lod::Near {
        for i in 0..10 {
            let y = (i as f64 + 0.5) * COURSE;
            let (w, d) = if (i + (seed & 1) as usize) % 2 == 0 {
                (LENGTH, WIDTH)
            } else {
                (WIDTH, LENGTH)
            };
            f.block(0.01 - w / 2., y, 0.01 - d / 2., w, HEIGHT, d, clay(seed, i));
            let x = 0.01 - WIDTH - JOINT - WIDTH / 2.;
            if w == LENGTH {
                f.block(0., y, x, 0.018, HEIGHT, WIDTH, clay(seed, i + 10));
            } else {
                f.block(x, y, 0., WIDTH, HEIGHT, 0.018, clay(seed, i + 10));
            }
        }
    }
    v3(0.21, h, 0.21)
}

fn repair(f: &Frame<'_>, seed: u32, lod: Lod) -> Vector3 {
    // A tooth-shaped repair interrupts older running bond. White mineral
    // residue and dark drip marks collect beneath the lowest projecting joint.
    let edge = if seed & 1 == 0 { 1. } else { -1. };
    let pitch = LENGTH + JOINT;
    let start = 2. * COURSE;
    for (row, count) in [2, 3, 2, 1].into_iter().enumerate() {
        let offset = if row == 3 { edge * 0.20 } else { 0. };
        let y = start + (row as f64 + 0.5) * COURSE;
        let bg = if lod == Lod::Near { 0xb9b0a0 } else { 0xa5654d };
        f.face(offset, y, 0.003, count as f64 * pitch, COURSE, bg);
        if lod == Lod::Near {
            for i in 0..count {
                let x = offset + (i as f64 - (count - 1) as f64 * 0.5) * pitch;
                let tint = [0xb67354, 0xad6048, 0x915341][(seed as usize + i + row) % 3];
                f.block(x, y, 0.006, LENGTH, HEIGHT, 0.010, tint);
            }
        }
    }
    if lod == Lod::Near {
        for (i, length) in [0.082, 0.128, 0.045, 0.072].into_iter().enumerate() {
            let x = edge * (0.082 + 0.023 * i as f64);
            f.face(x, start - length * 0.5, 0.003, 0.011, length, 0x66463a);
            f.face(x, start + 0.009, 0.012, 0.024, 0.006 + 0.006 * i as f64, 0xc4baac);
        }
    }
    v3(0.61, start + 4. * COURSE, 0.014)
}

fn screen(f: &Frame<'_>, seed: u32, lod: Lod) -> Vector3 {
    // A small perforated ventilation panel. Courses interlock with 40 mm
    // bearings at each end. Leave real openings through the screen.
    let pitch = 0.30;
    let width = 0.95;
    let depth = WIDTH;
    for row in 0..6 {
        let y = (row as f64 + 0.5) * COURSE;
        let shift = if (row + (seed & 1) as usize) % 2 == 0 { -0.075 } else { 0.075 };
        for i in 0..3 {
            let x = (i as f64 - 1.) * pitch + shift;
            let tint = clay(seed, row * 3 + i);
            if lod == Lod::Near {
                f.block(x, y, depth / 2., LENGTH, HEIGHT, depth, tint);
            } else {
                f.face(x, y, depth, LENGTH, COURSE, tint);
                let back = Frame::new(f.batch, f.at(x, y, 0.), f.yaw + js::PI);
                back.face(0., 0., 0., LENGTH, COURSE, tint);
            }
        }
        if lod == Lod::Near && row < 5 {
            for i in 0..5 {
                let x = (i as f64 - 2.) * 0.15;
                f.block(x, (row + 1) as f64 * COURSE, depth / 2., 0.04, JOINT, 0.08, MORTAR);
            }
        }
    }
    v3(width, 6. * COURSE, depth)
}

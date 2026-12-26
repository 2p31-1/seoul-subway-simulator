//! Low communication lines seen between alley frontages. These are not
//! railway catenary or high-voltage spans. hbgXvh5uUIY at 267, 468–483,
//! 1581–1605 s, O2w-twbAeRQ at 600–615 s. Heights and sag are estimates.
use super::*;
use crate::material::WEB_LOOK;
use crate::scene::street_finish::LED;

/// Offset from the pole foot to the centre of the wire attachment row.
pub const LINE_HEIGHT: f64 = 6.74;
const STEEL: u32 = 0x838884;
const CABLE: u32 = 0x2b2d2c;

pub(super) fn pole(f: &Frame<'_>, seed: u32, lod: Lod) {
    static SHAFT: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.106, 0.179, 7.4, 12.]).bound()));
    shape(f, &SHAFT, [0., 3.7, 0.], [1.; 3], 0x9d9a90);
    facade::pole_cover(f.batch, f.p, f.yaw, seed, lod, 0.35, facade::PoleCover::Hazard);
    // At mid distance the crossarm also represents the omitted clamps.
    let cap = if lod == Lod::Mid { 0.017 } else { 0. };
    f.block(0., LINE_HEIGHT - 0.059 + cap / 2., 0., 0.098, 0.085 + cap, 0.547, STEEL);
    f.block(0., 2.47, 0.164, 0.153, 0.294, 0.028, 0xd7d9d0);
    f.face(0., 2.554, 0.18, 0.141, 0.058, 0x46698a);
    if lod == Lod::Mid {
        return;
    }
    // Straps clamp the enclosure and guy eye about the tapered pole.
    for y in [2.38, 2.57, 4.5, 4.77, 5.61, 5.91, 6.712, 7.153] {
        drum(f, [0., y, 0.], 0.385 - y * 0.019, 0.037, STEEL);
    }
    for z in [-0.14, 0., 0.14] {
        f.block(0., LINE_HEIGHT, z, 0.092, 0.053, 0.048, CABLE);
    }
    f.block(0., 5.753, 0.219, 0.372, 0.462, 0.23, 0xadb1a8);
    f.block(0., 5.973, 0.236, 0.404, 0.04, 0.251, STEEL);
    f.face(0., 5.753, 0.336, 0.323, 0.372, 0xbfc3ba);
    f.block(0.131, 5.761, 0.347, 0.023, 0.076, 0.031, 0x58625c);
    for i in 0..4 {
        f.face(-0.053, 5.628 + i as f64 * 0.024, 0.338, 0.143, 0.01, 0x60665e);
    }
    for y in [1.778, 3.885, 5.363] {
        f.block(-0.131, y, 0.148, 0.072, 0.042, 0.11, STEEL);
    }
    rod(f, [-0.131, 0.066, 0.181], [-0.131, 5.526, 0.181], 0.036, CABLE);
    // Service loop lies against the back of the mast. Its two straight
    // ends tuck into the junction above the messenger.
    let at = |i| {
        let (s, c) = js::sin_cos(f64::from(i) * js::PI / 8.);
        [0.231 * s, 6.294 + 0.231 * c, -0.168]
    };
    for i in 0..16 {
        rod(f, at(i), at(i + 1), 0.029, CABLE);
    }
    for s in [-1., 1.] {
        rod(f, [s * 0.231, 6.294, -0.168], [s * 0.042, 6.744, -0.14], 0.027, CABLE);
    }
}

fn deflection(t: f64, depth: f64) -> f64 {
    4. * depth * t * (1. - t)
}

// town/floor.py joins poles <48 m apart. Rounding each endpoint to
// a 5 cm grid can add at most sqrt(2)*0.05 m to the plan distance.
const MAX_SPAN: f64 = 48.071;

fn distance(start: Vector3, end: Vector3) -> Option<f64> {
    if !valid_pair(start, end) {
        return None;
    }
    let len = js::hypot(&[end.x - start.x, end.z - start.z]);
    ((3.0..=MAX_SPAN).contains(&len) && (end.y - start.y).abs() <= 0.25 * len).then_some(len)
}

fn hang(b: &Batch, a: Vector3, z: Vector3, width: f64, sag: f64, steps: i32) {
    let mut prev = a;
    for i in 1..=steps {
        let t = f64::from(i) / f64::from(steps);
        let mut p = *a.clone().lerp(z, t);
        p.y -= deflection(t, sag);
        b.rod(Mat::BASE, prev, p, width * 0.5, CABLE, width);
        prev = p;
    }
}

/// One existing wire, with final world attachments (including any lateral
/// offsets), full width and midspan drop in metres. Keeps the existing tall
/// pole's six independent heights and profiles. Never creates its supports.
/// Six wires together cost at most 1440 / 288 triangles at Near / Mid.
pub fn strand(b: &Batch, start: Vector3, end: Vector3, width: f64, sag: f64, lod: Lod) -> Option<Vector3> {
    let len = distance(start, end)?;
    if !(0.015..=0.075).contains(&width) || !(0.0..=0.031 * len).contains(&sag) {
        return None;
    }
    hang(
        b,
        start,
        end,
        width,
        sag,
        if lod == Lod::Mid {
            4
        } else if len > 36. {
            20
        } else {
            16
        },
    );
    let pad = width * std::f64::consts::SQRT_2;
    Some(v3(
        (end.x - start.x).abs() + pad,
        (end.y - start.y).abs() + sag + pad,
        (end.z - start.z).abs() + pad,
    ))
}

/// Two world fixing centres on parallel crossarms normal to the span.
/// Use each foot plus (0, LINE_HEIGHT, 0) for Alley::Pole. Call once per
/// supported pair, after checking both poles and clearance along the sag.
/// Returns world AABB size, or None for spans outside 3–48.071 m in plan,
/// non-finite inputs or height differences over 25% of the plan distance.
pub fn connect(b: &Batch, start: Vector3, end: Vector3, seed: u32, lod: Lod) -> Option<Vector3> {
    let len = distance(start, end)?;
    let normal = [(start.z - end.z) / len, (end.x - start.x) / len];
    Some(bundle(b, (start, normal), (end, normal), len, seed, lod))
}

/// As connect(), but each end supplies its own (world fixing centre, pole
/// yaw in radians). In town the yaw is minus the stored alley direction.
/// Pair clamps on the same side of the chord, including at a reversed pole.
pub fn connect_aligned(b: &Batch, start: (Vector3, f64), end: (Vector3, f64), seed: u32, lod: Lod) -> Option<Vector3> {
    let ((a, yaw_a), (z, yaw_z)) = (start, end);
    let len = distance(a, z)?;
    if !yaw_a.is_finite() || !yaw_z.is_finite() {
        return None;
    }
    let normal = |yaw| {
        let (x, z_axis) = js::sin_cos(yaw);
        if z_axis * (z.x - a.x) - x * (z.z - a.z) < 0. {
            [-x, -z_axis]
        } else {
            [x, z_axis]
        }
    };
    Some(bundle(b, (a, normal(yaw_a)), (z, normal(yaw_z)), len, seed, lod))
}

fn bundle(b: &Batch, (a, na): (Vector3, [f64; 2]), (z, nz): (Vector3, [f64; 2]), len: f64, seed: u32, lod: Lod) -> Vector3 {
    let near = lod == Lod::Near;
    let steps = match (near, len > 36.) {
        (true, true) => 20,
        (true, false) => 16,
        (false, true) => 8,
        (false, false) => 6,
    };
    let mut greatest: f64 = 0.;
    for (s, factor, width) in [(-1., 0.021, 0.027), (1., 0.029, 0.036), (0., 0.026, 0.015)] {
        if !near && s == 0. {
            continue;
        }
        let sag = factor * len * (0.94 + f64::from(seed % 5) * 0.031);
        greatest = greatest.max(sag);
        let at = |p: Vector3, [nx, nz]: [f64; 2]| v3(p.x + nx * 0.14 * s, p.y, p.z + nz * 0.14 * s);
        hang(b, at(a, na), at(z, nz), width, sag, steps);
    }
    v3(
        (z.x - a.x).abs() + 0.28 * na[0].abs().max(nz[0].abs()) + 0.06,
        (z.y - a.y).abs() + greatest + 0.06,
        (z.z - a.z).abs() + 0.28 * na[1].abs().max(nz[1].abs()) + 0.06,
    )
}

// hbgXvh5uUIY 483 and 1605 s. Galvanised triangular brace and a shallow
// hood with a recessed emitting underside. It burns with the street lamps, or by
// day as well where there are none. This fitting does not allocate a new point light.
pub(super) fn lamp(f: &Frame<'_>, seed: u32, lod: Lod) {
    let cast = if seed & 1 == 0 { 0x636d69 } else { 0x81847b };
    f.block(0., 0., 0.027, 0.157, 0.382, 0.054, STEEL);
    rod(f, [0., 0.092, 0.033], [0., 0.207, 0.655], 0.045, STEEL);
    rod(f, [0., -0.132, 0.036], [0., 0.163, 0.424], 0.031, STEEL);
    f.block(0., 0.191, 0.797, 0.244, 0.073, 0.491, cast);
    f.block(0., 0.154, 0.831, 0.212, 0.034, 0.369, 0x4f5854);
    let p = f.at(0., 0.138, 0.834);
    let key = if !WEB_LOOK && f.batch.kit.has(LED) { LED } else { Mat::LAMP };
    f.batch.block(key, p.x, p.y, p.z, 0.179, 0.015, 0.317, 0xffedbb, f.yaw);
    if lod == Lod::Near {
        for y in [-0.135, 0.133] {
            for x in [-0.055, 0.055] {
                f.block(x, y, 0.062, 0.018, 0.018, 0.019, 0x545755);
            }
        }
        for i in 0..7 {
            f.block(0., 0.239, 0.63 + i as f64 * 0.047, 0.188, 0.028, 0.014, STEEL);
        }
        f.block(0., 0.2, 0.54, 0.079, 0.068, 0.098, cast);
        rod(f, [0.052, 0.186, 0.032], [0.054, 0.244, 0.168], 0.014, CABLE);
        rod(f, [0.054, 0.244, 0.168], [0., 0.215, 0.531], 0.014, CABLE);
    }
}

//! Metres, +Z forward. Every attachment stays in the existing vehicle draw.
//! Songnae taxi rank photos 23859 / 24862 and the street view at Gangnam
//! G176 / G262 inform the separate lower lamps, plate surrounds and projecting mirrors.
use super::*;

const HEAD: i32 = 0xe9f7ff;
const STOP: i32 = 0xd62328;

// Follow the perimeter from a recessed seat to the face. Walking the
// rectangle in viewing order keeps the rear as well as the nose front-facing.
fn surround(k: &RoadKit, [x, y, z]: Point, w: f64, h: f64, inset: f64, depth: f64, rim: i32) {
    let sign = z.signum();
    let corners = |shrink: f64, recess: f64| {
        let u = sign * (w * 0.5 - shrink);
        let v = h * 0.5 - shrink;
        let d = z - sign * recess;
        [[x - u, y - v, d], [x + u, y - v, d], [x + u, y + v, d], [x - u, y + v, d]]
    };
    let seat = corners(0., depth);
    let lip = corners(0., depth * 0.22);
    let face = corners(inset, 0.);
    kit_macros!(k);
    for i in 0..4 {
        let j = (i + 1) % 4;
        panel!(seat[i], seat[j], lip[j], lip[i], RUBBER);
        panel!(lip[i], lip[j], face[j], face[i], if i == 0 { TRIM } else { rim });
    }
}

/// An octagon facing along Z, of three pieces.
fn disc(k: &RoadKit, [x, y]: [f64; 2], z: f64, r: f64, paint: i32, light: f64) {
    let (near, far) = (r * 0.383, r * 0.924);
    let s = z.signum();
    for (lo, hi, a, b) in [(-far, -near, near, far), (-near, near, far, far), (near, far, far, near)] {
        k.panel([x - s * a, y + lo, z], [x + s * a, y + lo, z], [x + s * b, y + hi, z], [x - s * b, y + hi, z], paint, light, 0., 0.97, 0.03);
    }
}

/// Position is the centre of the outer lens, including for the fleet brake
/// overlay. A contiguous optical strip and three separate reflector wells
/// share one plane. The front has its own layout. The amber outer marker is a reflector, not a flashing lamp.
fn lamp(k: &RoadKit, distant: bool, p: Point, w: f64, h: f64, front: bool) {
    let [x, y, z] = p;
    let (color, power) = if front { (HEAD, 1.43) } else { (STOP, 0.84) };
    if distant {
        // Only the lenses shine. The dark cover around them blends into the body.
        let (a, b) = if front { (w * 0.62, h * 0.55) } else { (w, h) };
        k.end(z, x, y - b * 0.5, a, b, color, power, 0.);
        return;
    }

    let rim = (w.min(h) * 0.083).min(0.008);
    surround(k, p, w, h, rim, 0.020, if front { CHROME } else { 0x701e27 });
    let (a, b) = (w - 2. * rim, h - 2. * rim);
    // u runs towards the wing or up a tall cluster. v runs to its
    // eyebrow or the outside edge of a vertical lamp.
    let cell = |u0: f64, u1: f64, v0: f64, v1: f64, paint: i32, light: f64| {
        let (l, r, lo, hi) = if w >= h { (u0, u1, v0, v1) } else { (v0, v1, u0, u1) };
        let cx = x + x.signum() * a * ((l + r) * 0.5 - 0.5);
        k.end(z, cx, y + b * (lo - 0.5), (r - l) * a, (hi - lo) * b, paint, light, 0.);
    };
    if front {
        // A smoked cover over the whole unit. Behind it a thin daytime strip
        // along the brow and two round projectors in bright rings.
        k.end(z, x, y - b * 0.5, a, b, 0x232b30, -1., 0.);
        let lift = |d: f64| z + z.signum() * d;
        let spot = |u0: f64, u1: f64, v0: f64, v1: f64, d: f64, paint: i32, light: f64| {
            let (l, r, lo, hi) = if w >= h { (u0, u1, v0, v1) } else { (v0, v1, u0, u1) };
            let cx = x + x.signum() * a * ((l + r) * 0.5 - 0.5);
            k.end(lift(d), cx, y + b * (lo - 0.5), (r - l) * a, (hi - lo) * b, paint, light, 0.);
        };
        spot(0.04, 0.85, 0.82, 0.94, 0.002, 0xfff8e5, 0.95);
        spot(0.89, 0.97, 0.10, 0.94, 0.002, 0xc9772a, 0.);
        let (long, short) = if w >= h { (a, b) } else { (b, a) };
        let radius = js::min(0.31 * short, 0.16 * long);
        for u in [0.23, 0.62] {
            let (l, m) = if w >= h { (u, 0.41) } else { (0.41, u) };
            let c = [x + x.signum() * a * (l - 0.5), y + b * (m - 0.5)];
            disc(k, c, lift(0.002), radius * 1.30, 0x97a1a7, 0.);
            disc(k, c, lift(0.004), radius, color, power);
        }
        return;
    }
    let (line, shade) = (0xff4842, 0x6c181f);
    cell(0., 1., 0.79, 1., line, power * 0.91);
    cell(0., 1., 0.72, 0.79, shade, 0.);
    cell(0., 0.27, 0., 0.72, color, power * 0.86);
    cell(0.27, 0.30, 0., 0.72, TRIM, 0.);
    cell(0.30, 0.62, 0., 0.72, color, power);
    cell(0.62, 0.65, 0., 0.72, TRIM, 0.);
    cell(0.65, 0.88, 0., 0.72, color, power * 0.91);
    cell(0.88, 1., 0., 0.72, 0xeb9633, 0.);
}

pub(super) fn head(k: &RoadKit, distant: bool, center: Point, w: f64, h: f64) {
    lamp(k, distant, center, w, h, true);
}

pub(super) fn tail(k: &RoadKit, distant: bool, center: Point, w: f64, h: f64) {
    lamp(k, distant, center, w, h, false);
}

/// The fleet shader selects the synthetic plate within the requested class
/// (11 passenger, 12 bus, 13 taxi). Keep unmodified UVs even at long range.
pub(super) fn plate(k: &RoadKit, distant: bool, p: Point, tile: f64) {
    let [x, y, z] = p;
    let h = if tile == 12. { 0.17 } else { 0.11 };
    let edge = if distant { 0. } else { 0.006 };
    if !distant {
        surround(k, p, 0.52, h, edge, 0.010, 0x454e54);
    }
    k.end(z, x, y - h * 0.5 + edge, 0.52 - 2. * edge, h - 2. * edge, 0xffffff, 0., tile);
}

/// One side. The supplied box bounds the housing, with a short bracket
/// extending inboard. The glass is tilted towards the driver and recessed
/// into a dark lip. A long bus mirror and a low sedan share the same profile.
pub(super) fn mirror(k: &RoadKit, distant: bool, center: Point, size: Point) {
    mirror_painted(k, distant, center, size, PAINT);
}

/// Bus housings use a fixed colour independent of the livery instance.
pub(super) fn mirror_painted(k: &RoadKit, distant: bool, [x, y, z]: Point, [w, h, d]: Point, paint: i32) {
    let side = x.signum();
    let pos = |u: f64, v: f64, t: f64| [x + side * u * w, y + v * h, z + t * d];
    if distant {
        common::quad(
            k,
            TRIM,
            [
                pos(-1.10, -0.3, 0.43),
                pos(0.48, -0.3, -0.044),
                pos(0.42, 0.4, -0.236),
                pos(-0.52, 0.4, 0.046),
            ],
            [side, 0.5, 1.],
        );
        return;
    }

    // Counter-clockwise on the driver's side when viewed from the nose.
    let profile = [(-0.42, -0.5), (0.32, -0.5), (0.5, -0.16), (0.42, 0.38), (-0.34, 0.5), (-0.5, -0.16)];
    let rear = profile.map(|(u, v)| pos(u, v, -0.38 - 0.24 * u));
    let glass = profile.map(|(u, v)| pos(u * 0.86, v * 0.86, -0.34 - 0.24 * u * 0.86));
    let nose = profile.map(|(u, v)| pos(u * 0.81, v * 0.82, 0.43 - 0.14 * u));
    kit_macros!(k);
    let face = |[a, b, c, d]: [Point; 4], color: i32| {
        if side > 0. {
            panel!(a, b, c, d, color);
        } else {
            panel!(b, a, d, c, color);
        }
    };
    for i in 0..6 {
        let j = (i + 1) % 6;
        face(
            [rear[i], rear[j], nose[j], nose[i]],
            if i == 0 || i == 1 || i == 5 { RUBBER } else { paint },
        );
        face([rear[j], rear[i], glass[i], glass[j]], TRIM);
    }
    face([nose[0], nose[1], nose[2], nose[5]], TRIM);
    face([nose[5], nose[2], nose[3], nose[4]], paint);
    // A shallow horizon divides road and sky. The fleet WINDOW tile would
    // paint a row of seats or bus handles directly onto the mirror.
    face([glass[1], glass[0], glass[5], glass[2]], 0x576d7d);
    face([glass[2], glass[5], glass[4], glass[3]], 0x9fb5c3);

    let mount = |u: f64, v: f64, r: f64| [pos(u, v - r, -0.12), pos(u, v - r, 0.18), pos(u, v + r, 0.18), pos(u, v + r, -0.12)];
    let root = mount(-1.10, -0.36, 0.12);
    let tip = mount(-0.35, -0.22, 0.09);
    for i in 0..4 {
        let j = (i + 1) % 4;
        face([root[j], root[i], tip[i], tip[j]], TRIM);
    }
}

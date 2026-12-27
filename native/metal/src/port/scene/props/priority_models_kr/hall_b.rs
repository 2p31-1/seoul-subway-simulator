//! Details seen inside the hall. No notices, directions or station placements.
use super::{Batch, Frame, Lod, Mat, Vector3, ribbon, sheet};
use std::f64::consts::{FRAC_PI_2, PI};

const DARK: u32 = 0x24282c;
const STEEL: u32 = 0xaeb6ba;
const EDGE: u32 = 0x677277;
const GOLD: u32 = 0x93753e;
const HAND: u32 = 0x181c20;

/// 31719. Three tilted fittings on brackets over the descending stair.
/// Origin at the wall below the centre of the row, +Z out of the wall.
/// Estimated 30° fall to the right. The other opening in 29756 is separate.
pub fn inclined_wall_lights(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let run = 0.75_f64.sqrt();
    let point = |t: f64, h: f64| [run * t + 0.5 * h, 0.7015 - 0.5 * t + run * (0.077 + h)];
    for i in -1..=1 {
        let t = 0.94 * f64::from(i);
        for s in [-1., 1.] {
            let [x, y] = point(t + s * 0.34, 0.);
            f.block(x, y, 0.047, 0.036, 0.063, 0.094, EDGE);
        }
        let rail = |half, h, z, w, d, c| ribbon(&f, point(t - half, h), point(t + half, h), z, w, d, c);
        rail(0.463, 0., 0.111, 0.154, 0.048, 0x777e7b);
        rail(0.429, 0., 0.149, 0.116, 0.036, 0xebf6ec);
        if lod == Lod::Near {
            for s in [-1., 1.] {
                rail(0.446, 0.065 * s, 0.139, 0.011, 0.026, 0xb5bcb7);
                let x = t + s * 0.439;
                ribbon(&f, point(x, -0.066), point(x, 0.066), 0.146, 0.021, 0.033, 0x4d5557);
            }
        }
    }
}

// In a frame turned through a quarter turn, u follows the ascent (-Z)
// and v is the lateral offset (+X). A section runs from bottom to top.
type Section = [[f64; 2]; 2];

fn edge([[a, y], [b, h]]: Section, v: f64) -> [[f64; 3]; 2] {
    [[a, y, v], [b, h, v]]
}

// A continuous folded casing. Only free ends get caps, shared joints stay open.
fn join(f: &Frame, a: Section, b: Section, v: f64, width: f64, color: u32) {
    let [l, m] = edge(a, v - width / 2.);
    let [r, n] = edge(a, v + width / 2.);
    let [x, y] = edge(b, v - width / 2.);
    let [z, w] = edge(b, v + width / 2.);
    for corners in [[l, m, y, x], [r, z, w, n], [m, n, w, y], [l, x, z, r]] {
        sheet(f, corners, color);
    }
}

fn cap(f: &Frame, a: Section, v: f64, width: f64, color: u32) {
    let [l, m] = edge(a, v - width / 2.);
    let [r, n] = edge(a, v + width / 2.);
    sheet(f, [l, r, n, m], color);
}

fn pane(f: &Frame, a: Section, b: Section, v: f64, color: u32) {
    let [l, m] = edge(a, v);
    let [r, n] = edge(b, v);
    let [a, b, c, d] = [l, r, n, m].map(|[x, y, z]| f.at(x, y, z));
    f.batch.quad(Mat::GLASS, a, b, c, d, color, 2.);
}

const PITCH: f64 = 0.30;
const RISE: f64 = 0.15;

fn steps(f: &Frame, foot: [f64; 2], span: [f64; 2], count: usize, stone: bool, lod: Lod) {
    let [left, right] = span;
    let [front, top, nose] = if stone { [0x77736c, 0x9c9992, 0xbcbab4] } else { [0x1b1e22, 0x313338, 0x53585a] };
    for i in 0..count {
        let u = foot[0] + PITCH * i as f64;
        let y = foot[1] + RISE * i as f64;
        let up = y + RISE;
        sheet(f, [[u, y, left], [u, y, right], [u, up, right], [u, up, left]], front);
        let tread = |a, b, c| sheet(f, [[a, up, left], [a, up, right], [b, up, right], [b, up, left]], c);
        if lod == Lod::Near {
            tread(u, u + 0.032, nose);
            tread(u + 0.032, u + PITCH, top);
        } else {
            tread(u, u + PITCH, top);
        }
    }
}

fn vertical(u: f64, bottom: f64, top: f64) -> Section {
    [[u, bottom], [u, top]]
}

// The continuous sill and glass rise beside the steps. Leave the uphill
// cross section open for the continuation chosen by the station.
fn balustrade(f: &Frame, v: f64, foot: f64, count: usize, glass: u32, lod: Lod) {
    let end = foot + count as f64 * PITCH;
    let high = count as f64 * RISE;
    let strip = |y, h, w, color| {
        join(f, vertical(foot, y, y + h), vertical(end, y + high, y + high + h), v, w, color);
    };
    strip(0., 0.20, 0.14, EDGE);
    strip(0.975, 0.05, 0.076, HAND);
    let pieces = if lod == Lod::Near { count / 3 } else { 1 };
    let at = |i: usize| {
        let t = i as f64 / pieces as f64;
        vertical(foot + (end - foot) * t, 0.20 + high * t, 0.975 + high * t)
    };
    for i in 0..pieces {
        pane(f, at(i), at(i + 1), v, glass);
        if i > 0 {
            let [[x, y], [_, h]] = at(i);
            f.block(x, (y + h) / 2., v, 0.016, h - y + 0.012, 0.026, STEEL);
        }
    }
    if lod == Lod::Near {
        strip(0.192, 0.032, 0.109, STEEL);
        strip(0.948, 0.031, 0.036, EDGE);
    }
}

const AQUA: u32 = 0x3dafa9;
const LANDING: f64 = 1.20;

fn arc(i: usize, n: usize) -> Section {
    let (s, c) = (PI * i as f64 / n as f64).sin_cos();
    [0.35, 0.40].map(|r| [-r * s, 0.55 - r * c])
}

fn return_end(f: &Frame, v: f64, lod: Lod) {
    // An odd number of facets leaves a short vertical chord at the tip.
    // Opposite vertices on the inside of the belt bound the glass exactly.
    let n = if lod == Lod::Near { 13 } else { 7 };
    for i in 0..n {
        join(f, arc(i, n), arc(i + 1, n), v, 0.076, HAND);
    }
    let cut = |i: usize| [arc(i, n)[0], arc(n - i, n)[0]];
    for i in 0..n / 2 {
        pane(f, cut(i + 1), cut(i), v, AQUA);
    }
    let foot = vertical(0., 0., 0.20);
    join(f, foot, vertical(LANDING, 0., 0.20), v, 0.14, EDGE);
    cap(f, foot, v, 0.14, EDGE);
    let mut start = vertical(0., 0.20, 0.90);
    for (u, y) in [(0.90, 0.90), (LANDING, 0.975)] {
        let next = vertical(u, 0.20, y);
        pane(f, start, next, v, AQUA);
        let grip = |[_, [x, h]]: Section| vertical(x, h, h + 0.05);
        join(f, grip(start), grip(next), v, 0.076, HAND);
        start = next;
    }
    if lod == Lod::Near {
        join(f, vertical(0., 0.192, 0.224), vertical(LANDING, 0.192, 0.224), v, 0.109, STEEL);
        f.block(0.90, 0.55, v, 0.018, 0.72, 0.026, STEEL);
    }
}

/// 31131, 31139. Window-side turquoise escalator with rounded returns.
/// Bottom centre of the landing, facing the lower hall. Fit alongside the
/// existing stairs on the photographed side. The 1.20 m lead and six
/// visible tread units are estimates, not a complete rise or a route.
pub fn aqua_return(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw + FRAC_PI_2);
    for v in [-0.55, 0.55] {
        return_end(&f, v, lod);
        balustrade(&f, v, LANDING, 6, AQUA, lod);
    }
    f.block(LANDING / 2., 0.0125, 0., LANDING, 0.025, 0.954, STEEL);
    steps(&f, [LANDING, 0.025], [-0.48, 0.48], 6, false, lod);
}

// 43572 and 43573 show a solid cheek under the high rail between
// the stone steps and the two dark runs. The left rail stands on treads.
fn stair_rails(f: &Frame, lod: Lod) {
    let end = PITCH * 12.;
    let rise = RISE * 12.;
    let foot = vertical(0., 0., 0.42);
    join(f, foot, vertical(end, rise, rise + 0.42), -0.29, 0.12, STEEL);
    cap(f, foot, -0.29, 0.12, STEEL);
    for v in [-2.22, -0.29] {
        let hand = |y, h| {
            let start = vertical(0., y, y + h);
            join(f, start, vertical(end, rise + y, rise + y + h), v, h, STEEL);
            cap(f, start, v, h, STEEL);
        };
        hand(1.02, 0.043);
        if lod == Lod::Near {
            hand(0.72, 0.026);
        }
        for i in 0..12 {
            if i == 11 || i % (if lod == Lod::Near { 2 } else { 4 }) == 0 {
                let u = (f64::from(i) + 0.5) * PITCH;
                let y = (f64::from(i) + 0.5) * RISE;
                let base = y + if v < -1. { RISE / 2. - 0.006 } else { 0.407 };
                let top = y + 1.036;
                f.block(u, (base + top) / 2., v, 0.031, top - base, 0.031, STEEL);
            }
        }
    }
}

/// 43557, 43559, 43572, 43573. Lower approach behind the existing glass
/// doors. Remove the flat room picture and backing first. Keep the gates,
/// doors and through opening. Origin at the bottom step, +Z towards the hall.
/// Fixed steps on the left and two dark runs on the right. The widths,
/// 12-step cut and rise are estimates. The upper landing is not resolved.
pub fn paired_ascent(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw + FRAC_PI_2);
    steps(&f, [0., 0.], [-2.28, -0.35], 12, true, lod);
    stair_rails(&f, lod);
    for x in [0.40, 1.66] {
        steps(&f, [0., 0.], [x - 0.48, x + 0.48], 12, false, lod);
        for v in [x - 0.55, x + 0.55] {
            balustrade(&f, v, 0., 12, 0x578880, lod);
            cap(&f, vertical(0., 0., 0.20), v, 0.14, EDGE);
            cap(&f, vertical(0., 0.975, 1.025), v, 0.076, HAND);
        }
    }
}

const POST: f64 = 0.565;
const WING: f64 = 0.431;
const THICK: f64 = 0.026;

fn folded_wing(f: &Frame, side: f64, lod: Lod) {
    // Side frame. The wing points along the housing to leave the lane free.
    let v = side * WING;
    f.block(-0.18, 0.66, side * 0.454, 0.082, 0.251, 0.031, DARK);
    let root = vertical(-0.20, 0.556, 0.764);
    let end = vertical(0.22, 0.627, 0.693);
    let mut previous = root;
    if lod == Lod::Near {
        for s in [vertical(-0.10, 0.556, 0.764), vertical(0.176, 0.587, 0.733), vertical(0.206, 0.600, 0.720)] {
            join(f, previous, s, v, THICK, HAND);
            previous = s;
        }
    }
    join(f, previous, end, v, THICK, HAND);
    cap(f, root, v, THICK, HAND);
    cap(f, end, v, THICK, HAND);
}

/// 32854, 45577. Bronze ends, stainless housings, black paired wings.
/// Replace one wide pair only. Origin at floor centre of the clear lane,
/// +Z towards the reader face. Pitch 1.13 m follows the existing housings.
/// The closed wing outline is visible. The folded pose and taper are
/// estimates for an open passage. No icons, signals or gate logic.
pub fn bronze_lane(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let across = Frame::new(b, p, yaw + FRAC_PI_2);
    for side in [-1., 1.] {
        let x = side * POST;
        f.block(x, 0.034, 0., 0.184, 0.068, 1.29, EDGE);
        f.block(x, 0.498, -0.012, 0.200, 0.872, 1.30, STEEL);
        f.block(x, 0.943, -0.012, 0.207, 0.030, 1.314, 0xc5c8c6);
        f.block(x, 0.962, -0.010, 0.172, 0.012, 1.31, GOLD);
        folded_wing(&across, side, lod);
        if lod == Lod::Near {
            for s in [-1., 1.] {
                f.block(x + s * 0.097, 0.46, 0.644, 0.012, 0.79, 0.038, 0x818886);
            }
        }
    }
    // The plain front runs down to the foot. The other leans back at the top.
    f.block(-POST, 0.504, 0.651, 0.177, 0.920, 0.04, GOLD);
    f.block(POST, 0.234, 0.652, 0.176, 0.35, 0.038, STEEL);
    f.block(POST, 0.675, 0.645, 0.156, 0.55, 0.048, EDGE);
    let front = |y: f64| -0.686 + (y - 0.4) * 0.066;
    let fascia = |a, b, shift, d, w, color| {
        ribbon(&across, [front(a) - shift, a], [front(b) - shift, b], POST, d, w, color);
    };
    fascia(0.40, 1.0, 0., 0.048, 0.176, GOLD);
    fascia(0.76, 0.955, 0.026, 0.014, 0.123, DARK);
    if lod == Lod::Near {
        fascia(0.817, 0.921, 0.034, 0.009, 0.092, 0x526168);
    }
}

#[cfg(test)]
pub(super) const SAMPLES: &[super::Sample] = &[
    ("inclined_wall_lights", inclined_wall_lights),
    ("aqua_return", aqua_return),
    ("paired_ascent", paired_ascent),
    ("bronze_lane", bronze_lane),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn belt_follows_the_glass_without_a_collapsed_tip() {
        for n in [7, 13] {
            for i in 0..=n / 2 {
                let [[u, y], [x, h]] = arc(i, n);
                let [back, top] = arc(n - i, n)[0];
                assert!((u - back).abs() < 1e-8 && top > y);
                assert!(((x - u).hypot(h - y) - 0.05).abs() < 1e-8);
            }
            assert!((arc(n, n)[0][1] - 0.90).abs() < 1e-8);
        }
    }

    #[test]
    fn folded_leaves_keep_the_centre_clear() {
        let fixture = crate::scene::storefronts::testing::batch();
        for lod in [Lod::Near, Lod::Mid] {
            let b = Batch::new(&fixture.course, &fixture.kit, "open wings");
            let frame = Frame::new(&b, crate::geom::v3(0., 0., 0.), FRAC_PI_2);
            for side in [-1., 1.] {
                folded_wing(&frame, side, lod);
            }
            let model = b.finish();
            for draw in &model.draws {
                let crate::model::Shape::Standard(g) = &draw.shape else { panic!() };
                for v in &g.vertices {
                    if draw.instances.is_empty() {
                        assert!(v.p().x.abs() > 0.41);
                    } else {
                        for instance in &draw.instances {
                            assert!(v.p().apply_matrix4(instance.matrix()).x.abs() > 0.41);
                        }
                    }
                }
            }
        }
    }
}

//! Running gear is built in railhead coordinates, after the body is scaled.
use super::{Mesh, SIDES, TAU, shell_scale, tube, v};

const FRAME: u32 = 0x34383a;
const CAST: u32 = 0x484a49;
const EDGE: u32 = 0x646460;
const RUBBER: u32 = 0x202327;
const AXLE_Y: f32 = 0.43;
const PITCH_HALF: f32 = 1.069;

// Turn a section from the inner face out over the tread and back down to
// the axle. Each row gives the lateral offset, radius and finish of the
// strip ending there. The last few steps form the dished web and rotor.
fn wheel(m: &mut Mesh, side: f32, z: f32, rubber: bool) {
    let steel = [
        (0.674, 0.454, FRAME),
        (0.695, 0.454, CAST),
        (0.708, 0.430, EDGE),
        (0.813, 0.430, 0x92918b),
        (0.821, 0.417, 0xb2afa5),
        (0.821, 0.352, CAST),
        (0.785, 0.314, FRAME),
        (0.785, 0.285, 0x24272a),
        (0.839, 0.285, CAST),
        (0.839, 0.181, 0x827d72),
        (0.887, 0.147, 0x494641),
        (0.887, 0.096, FRAME),
    ];
    let tyre = [
        (0.586, 0.397, RUBBER),
        (0.617, 0.430, 0x292b2e),
        (0.794, 0.430, RUBBER),
        (0.824, 0.395, 0x303134),
        (0.835, 0.285, RUBBER),
        (0.835, 0.259, 0x898986),
        (0.805, 0.232, EDGE),
        (0.805, 0.168, CAST),
        (0.882, 0.131, EDGE),
        (0.882, 0.096, FRAME),
    ];
    let profile: &[_] = if rubber { &tyre } else { &steel };
    let radial = |i: usize| {
        let (sin, cos) = (i as f32 * TAU / 24.).sin_cos();
        v(0., cos, side * sin)
    };
    for i in 0..24 {
        let (u, w) = (radial(i), radial(i + 1));
        let mut center = v(side * profile[0].0, AXLE_Y, z);
        let mut a = center + u * 0.096;
        let mut b = center + w * 0.096;
        for &(x, radius, color) in profile {
            center.x = side * x;
            let c = center + w * radius;
            let d = center + u * radius;
            m.quad(a, b, c, d, color);
            (a, b) = (d, c);
        }
    }
}

fn axle_box(m: &mut Mesh, side: f32, z: f32, end: f32) {
    let at = |x, y, dz| v(side * x, y, z + end * dz);
    m.box_at(at(1.083, AXLE_Y, 0.), v(0.29, 0.237, 0.334), CAST);
    m.box_at(at(1.083, 0.55, 0.), v(0.313, 0.038, 0.375), EDGE);
    let hub = |x| at(x, AXLE_Y, 0.);
    tube(m, hub(1.22), hub(1.254), 0.113, FRAME, 12);
    tube(m, hub(1.25), hub(1.273), 0.087, EDGE, 10);
    for i in 0..6 {
        let (sin, cos) = (i as f32 * TAU / 6.).sin_cos();
        let offset = v(0., cos, sin) * 0.062;
        m.box_at(hub(1.28) + offset, v(0.018, 0.021, 0.021), 0xa09e93);
    }

    // Primary spring and the radius arm to the lower chord of the frame.
    let seat = |y| at(1.085, y, 0.);
    tube(m, seat(0.562), seat(0.79), 0.097, RUBBER, 8);
    for j in 0..4 {
        let y = 0.573 + j as f32 * 0.053;
        tube(m, seat(y), seat(y + 0.029), 0.124, EDGE, 8);
    }
    let pivot = |x| at(x, 0.469, -0.592);
    m.beam(at(1.19, 0.368, -0.12), pivot(1.19), 0.074, 0.081, CAST);
    tube(m, pivot(1.11), pivot(1.25), 0.064, EDGE, 8);
    // Caliper and hanger on the inner end of the spring seat.
    m.box_at(at(0.892, 0.493, -0.261), v(0.111, 0.183, 0.109), 0x514d46);
    m.beam(
        at(0.92, 0.55, -0.261),
        at(1.02, 0.787, -0.188),
        0.064,
        0.068,
        FRAME,
    );
}

fn side_frame(m: &mut Mesh, side: f32, z: f32) {
    let at = |y, dz| v(side * 1.085, y, z + dz);
    // Split chords leave open triangular windows between the spring seats.
    m.box_at(at(0.511, 0.), v(0.186, 0.132, 1.123), FRAME);
    m.box_at(at(0.593, 0.), v(0.223, 0.048, 0.671), EDGE);
    for end in SIDES {
        let seat = at(0.812, end * 0.88);
        m.beam(at(0.57, end * 0.278), seat, 0.178, 0.081, CAST);
        m.beam(at(0.492, end * 0.503), seat, 0.202, 0.11, FRAME);
        m.box_at(at(0.81, end * 1.123), v(0.229, 0.081, 0.586), FRAME);
        m.box_at(at(0.763, end * 1.118), v(0.252, 0.031, 0.603), CAST);
    }
    // Secondary air bellows, waist band and upper mounting plate.
    let center = |y| at(y, 0.);
    tube(m, center(0.61), center(0.747), 0.244, RUBBER, 12);
    tube(m, center(0.747), center(0.889), 0.251, RUBBER, 12);
    tube(m, center(0.733), center(0.759), 0.255, CAST, 12);
    tube(m, center(0.888), center(0.94), 0.231, FRAME, 12);
}

pub(super) fn bogies(m: &mut Mesh, code: &str) {
    if code == "Kp" {
        return;
    }
    let rubber = matches!(code, "Kj" | "Kn");
    let start = m.vertices.len();
    for z in [-6.73, 6.73] {
        for end in SIDES {
            m.box_at(v(0., 0.526, z + end * 0.263), v(2.11, 0.139, 0.176), FRAME);
            let axle = z + end * PITCH_HALF;
            let hub = |x| v(x, AXLE_Y, axle);
            tube(m, hub(-1.09), hub(1.09), 0.101, FRAME, 10);
            for side in SIDES {
                wheel(m, side, axle, rubber);
                axle_box(m, side, axle, end);
            }
        }
        for side in SIDES {
            side_frame(m, side, z);
        }
    }
    // Only the rubber fleets follow shell width. Steel treads always
    // straddle the 1,435 mm gauge faces, including on narrow bodies.
    if rubber {
        m.scale_from(start, v(shell_scale(code).x, 1., 1.));
    }
}

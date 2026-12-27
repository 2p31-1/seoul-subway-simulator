//! Delivery step-through. +Z forward, +X rider's left, metres.
//! Seoul side views: https://seoulsuburban.com/2010/04/25/seongsu-station-%ec%84%b1%ec%88%98%ec%97%ad-line-2-%e2%80%93-station-211/
//! https://www.koreatimes.co.kr/learningenglish/business/20211130/baedal-minjok-to-abolish-on-the-spot-payment
//! Estimated case length and height: 0.54 and 0.36 wheelbases. Width,
//! wheel sections and chassis details are estimates. No branding. The rider sits
//! on the running one only. The build and the clothes are estimates.
use super::*;

const REAR: f64 = -0.53;
const FRONT: f64 = 0.79;
const R: f64 = 0.25;
const BRAKE: Point = [0., 0.646, -0.873];
const PLATE: Point = [0., 0.473, -0.923];
const RACK: f64 = REAR - 0.20;
const IRON: i32 = 0x424a50;
const VINYL: i32 = 0x262830;
const CASE: i32 = 0xc65436;
/// The clothes: a padded jacket and its darker yoke, denim, and knitted gloves.
const COAT: i32 = 0x586452;
const YOKE: i32 = 0x34393a;
const JEANS: i32 = 0x465b78;
const GLOVE: i32 = 0x26282c;
pub(in super::super) const CLOTH: [i32; 4] = [COAT, YOKE, JEANS, GLOVE];
/// Coated white, as `shape` knows it.
const SHELL: i32 = 0xe4eceb;
const BAND: i32 = 0xd5d8d2;
const SHOE: i32 = 0x6b6660;
const SOLE: i32 = 0xcfcdc5;

/// A closed strut between arbitrary points. Use the horizontal normal
/// for one transverse axis, including on the splayed mirror stays.
fn strut(k: &RoadKit, a: Point, b: Point, width: f64, color: i32) {
    let [x, y, z] = std::array::from_fn(|i| b[i] - a[i]);
    let flat = x.hypot(z);
    let length = flat.hypot(y);
    let u = if flat > 1e-8 { [z / flat, 0., -x / flat] } else { [1., 0., 0.] };
    let v = [y * u[2] / length, flat / length, -y * u[0] / length];
    let ring = |p: Point| -> [Point; 4] {
        [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)].map(|(l, m)| std::array::from_fn(|i| p[i] + width * 0.5 * (l * u[i] + m * v[i])))
    };
    let (s, t) = (ring(a), ring(b));
    for i in 0..4 {
        let j = (i + 1) % 4;
        let out = std::array::from_fn(|d| s[i][d] + s[j][d] - 2. * a[d]);
        common::quad(k, color, [s[i], s[j], t[j], t[i]], out);
    }
    common::quad(k, color, s, [-x, -y, -z]);
    common::quad(k, color, t, [x, y, z]);
}

/// Revolve the tread and both beads in one piece. The near rim stays
/// open between the swept spokes. Only the far wheel uses solid cheeks.
fn wheel(k: &RoadKit, far: bool, z: f64, half: f64) {
    let n = if far { 8 } else { 20 };
    let at = |x: f64, r: f64, i: i32| {
        let (s, c) = js::sin_cos(2. * js::PI * f64::from(i) / f64::from(n));
        [x, R + r * c, z + r * s]
    };
    let band = |(x, r), (u, v), paint| {
        for i in 0..n {
            k.panel(at(x, r, i), at(x, r, i + 1), at(u, v, i + 1), at(u, v, i), paint, 0., 0., 0.97, 0.03);
        }
    };
    if far {
        band((-half, R), (half, R), RUBBER);
        for side in [-1., 1.] {
            let rim = |i| at(side * half, R, i);
            for i in [1, 3, 5] {
                common::quad(k, RUBBER, [rim(0), rim(i), rim(i + 1), rim(i + 2)], [side, 0., 0.]);
            }
            k.side(side * (half + 0.002), z, R - 0.087, 0.174, 0.174, IRON, 0., 0.);
        }
        return;
    }
    let bead = (half * 0.68, 0.150);
    let shoulder = (half, 0.214);
    let tread = (half * 0.45, R);
    let lip = (half * 0.88, 0.171);
    let mirror = |(x, r): (f64, f64)| (-x, r);
    band(mirror(bead), mirror(lip), CHROME);
    band(mirror(lip), mirror(shoulder), 0x292b30);
    band(mirror(shoulder), mirror(tread), RUBBER);
    band(mirror(tread), tread, RUBBER);
    band(tread, shoulder, RUBBER);
    band(shoulder, lip, 0x292b30);
    band(lip, bead, CHROME);
    band(bead, mirror(bead), IRON);
    // Five spokes with a small sweep and a recessed steel hub.
    for i in (0..20).step_by(4) {
        strut(k, at(0., 0.013, i), at(0., 0.157, i + 1), 0.027, 0x828b91);
    }
    band((-0.105, 0.038), (0.105, 0.038), IRON);
    for s in [-1., 1.] {
        let cap = |i| at(s * 0.105, 0.038, i);
        for i in (1..18).step_by(2) {
            common::quad(k, CHROME, [cap(0), cap(i), cap(i + 1), cap(i + 2)], [s, 0., 0.]);
        }
    }
    if z == FRONT {
        band((0.041, 0.108), (0.047, 0.108), CHROME);
        band((0.047, 0.108), (0.047, 0.079), 0x90999c);
        band((0.047, 0.079), (0.041, 0.079), IRON);
        band((0.041, 0.079), (0.041, 0.108), IRON);
        for i in (0..20).step_by(5) {
            strut(k, at(0.044, 0.029, i), at(0.044, 0.092, i), 0.012, IRON);
        }
        common::bevel(k, false, TRIM, [0.061, 0.276, 0.695], [0.061, 0.095, 0.046], 0.011);
    }
}

fn running_gear(k: &RoadKit, far: bool, parked: bool) {
    wheel(k, far, REAR, 0.065);
    wheel(k, far, FRONT, 0.055);
    for s in [-1., 1.] {
        let x = if far { 0.068 } else { 0.096 } * s;
        let fork = [x, R, FRONT];
        strut(k, fork, [x, 0.669, 0.603], if far { 0.042 } else { 0.035 }, CHROME);
        strut(k, [x, R, REAR], [x, 0.206, -0.114], 0.054, IRON);
        if !far {
            strut(k, [x, R - 0.012, FRONT + 0.006], [x, 0.43, 0.71], 0.054, IRON);
            strut(k, [x, R, REAR], [x, 0.585, -0.36], 0.029, CHROME);
            strut(k, [x, 0.377, -0.466], [x, 0.560, -0.373], 0.046, TRIM);
        }
    }
    // Left kickstand swings back under the sill. The tyre centres stay
    // fixed so the three support points share the local road plane.
    let foot = if parked { [0.304, 0.011, -0.141] } else { [0.159, 0.158, -0.308] };
    strut(k, [0.141, 0.177, -0.070], foot, 0.016, IRON);
    common::bevel(k, true, RUBBER, foot, [0.043, 0.022, 0.068], 0.);

    // The raised silencer and heat shield are on the rider's right.
    strut(k, [-0.143, 0.19, -0.207], [-0.143, 0.302, -0.716], 0.098, TRIM);
    if far {
        return;
    }
    strut(k, [-0.133, 0.195, -0.279], [-0.131, 0.201, -0.127], 0.043, IRON);
    common::quad(
        k,
        CHROME,
        [
            [-0.194, 0.278, -0.617],
            [-0.194, 0.216, -0.318],
            [-0.194, 0.261, -0.359],
            [-0.194, 0.328, -0.664],
        ],
        [-1., 0., 0.],
    );
    strut(k, [-0.143, 0.296, -0.700], [-0.143, 0.310, -0.752], 0.044, RUBBER);
    // Engine cover on the other side of the rear wheel.
    common::bevel(k, false, IRON, [0.116, 0.247, -0.372], [0.082, 0.148, 0.454], 0.035);
}

fn mudguard(k: &RoadKit, far: bool) {
    let n = if far { 3 } else { 12 };
    let edge = |i: i32, x, r: f64| {
        let (sn, cs) = js::sin_cos(-1.21 + 2.14 * f64::from(i) / f64::from(n));
        [x, R + cs * r, FRONT + sn * r]
    };
    for i in 0..n {
        let p = |x: f64, r| edge(i, x, r);
        let q = |x: f64, r| edge(i + 1, x, r);
        let strip = |a: (f64, f64), b: (f64, f64), color| {
            k.panel(p(a.0, a.1), q(a.0, a.1), q(b.0, b.1), p(b.0, b.1), color, 0., 0., 0.97, 0.03);
        };
        if far {
            strip((-0.08, 0.298), (0.08, 0.298), PAINT);
            strip((0.08, 0.284), (-0.08, 0.284), IRON);
        } else {
            strip((-0.082, 0.27), (-0.058, 0.294), PAINT);
            strip((-0.058, 0.294), (0.058, 0.294), PAINT);
            strip((0.058, 0.294), (0.082, 0.27), PAINT);
            strip((0.082, 0.27), (-0.082, 0.27), RUBBER);
        }
    }
    if !far {
        for (i, sign) in [(0, -1.), (n, 1.)] {
            common::quad(
                k,
                TRIM,
                [edge(i, -0.082, 0.27), edge(i, -0.058, 0.294), edge(i, 0.058, 0.294), edge(i, 0.082, 0.27)],
                [0., 1., sign],
            );
        }
    }
}

fn fairings(k: &RoadKit, far: bool) {
    // The floor, saddle pedestal and tail each clear the tyre sweeps.
    common::body(
        k,
        far,
        TRIM,
        &[[0.124, 0.154, -0.204, 0.404, 0.071, 0.047], [0.213, 0.195, -0.178, 0.477, 0.090, 0.078]],
    );
    common::body(
        k,
        far,
        VINYL,
        &[[0.176, 0.134, -0.218, 0.114, 0.070, 0.058], [0.590, 0.171, -0.262, 0.028, 0.106, 0.052]],
    );
    let tail = if far { -0.872 } else { -0.855 };
    common::body(
        k,
        far,
        PAINT,
        &[
            [0.524, 0.146, -0.735, 0.035, 0.079, 0.085],
            [0.609, 0.193, tail, 0.063, 0.105, 0.046],
            [0.687, 0.171, tail, 0.058, 0.089, 0.048],
            [0.722, 0.142, -0.726, 0.028, 0.082, 0.066],
        ],
    );
    // A flat rider pad with a short rise to the rack support.
    let seat = [
        [0.703, 0.160, -0.716, 0.076, 0.096, 0.071],
        [0.751, 0.169, -0.695, 0.043, 0.103, 0.070],
        [0.757, 0.155, -0.684, -0.223, 0.083, 0.070],
        [0.813, 0.143, -0.652, -0.293, 0.081, 0.062],
    ];
    let low = [seat[0], seat[1], seat[3]];
    common::body(k, far, VINYL, if far { &low[..] } else { &seat[..] });
    let nose = if far { 0.876 } else { 0.845 };
    common::body(
        k,
        far,
        PAINT,
        &[
            [0.182, 0.160, 0.301, 0.461, 0.058, 0.068],
            [0.503, 0.179, 0.419, 0.580, 0.072, 0.057],
            [0.645, 0.219, 0.461, nose, 0.154, 0.066],
            [0.808, 0.190, 0.441, nose, 0.076, 0.114],
            [0.930, 0.148, 0.425, 0.673, 0.089, 0.080],
        ],
    );
    // Plate carrier slopes aft under the lamp and terminates in a flap.
    common::body(
        k,
        far,
        RUBBER,
        &[
            [0.284, 0.068, -0.954, -0.903, 0.014, 0.014],
            [0.407, 0.085, -0.912, -0.865, 0.013, 0.013],
            [0.594, 0.091, -0.840, -0.710, 0.029, 0.024],
        ],
    );
    common::bevel(k, true, TRIM, [0., 0.473, if far { -0.877 } else { -0.871 }], [0.218, 0.158, 0.089], 0.);
    if !far {
        common::bevel(k, false, 0x1e2225, [0., 0.746, 0.834], [0.259, 0.112, 0.066], 0.027);
        common::bevel(k, false, 0x5c242c, [0., 0.646, -0.839], [0.243, 0.081, 0.047], 0.020);
        for s in [-1., 1.] {
            // Grippy tread strips run beside the seat base, leaving a
            // clear step-through between it and the rider's leg shield.
            for i in 0..3 {
                let x = s * (0.112 + 0.025 * f64::from(i));
                common::bevel(k, true, IRON, [x, 0.215, 0.154], [0.009, 0.007, 0.359], 0.);
            }
            common::quad(
                k,
                TRIM,
                [
                    [s * 0.181, 0.50, 0.499],
                    [s * 0.220, 0.642, 0.634],
                    [s * 0.197, 0.783, 0.703],
                    [s * 0.214, 0.679, 0.541],
                ],
                [s, 0., 0.],
            );
            common::quad(
                k,
                0xb72b29,
                [
                    [s * 0.129, 0.609, -0.857],
                    [s * 0.188, 0.627, -0.783],
                    [s * 0.179, 0.675, -0.726],
                    [s * 0.129, 0.676, -0.857],
                ],
                [s, 0., -1.],
            );
        }
    }
    finish::head(k, far, [0., 0.746, 0.877], 0.234, 0.094);
    finish::tail(k, far, BRAKE, 0.208, 0.062);
    finish::plate(k, far, PLATE, 11., 0.21, 0.15);
}

fn steering(k: &RoadKit, far: bool) {
    common::bevel(k, far, TRIM, [0., 0.916, 0.518], [0.651, 0.046, 0.052], 0.015);
    for s in [-1., 1.] {
        strut(k, [s * 0.191, 0.916, 0.514], [s * 0.308, 1.095, 0.534], 0.015, IRON);
        parts::mirror_painted(k, far, [s * 0.337, 1.117, 0.545], [0.129, 0.080, 0.053], TRIM);
        if !far {
            strut(k, [s * 0.247, 0.916, 0.513], [s * 0.365, 0.922, 0.484], 0.036, RUBBER);
            strut(k, [s * 0.230, 0.919, 0.541], [s * 0.354, 0.905, 0.556], 0.011, CHROME);
            common::bevel(k, true, IRON, [s * 0.232, 0.927, 0.519], [0.035, 0.058, 0.059], 0.);
        }
    }
    if !far {
        // Dark visor and separate instrument hood, no car-window atlas.
        common::body(
            k,
            false,
            0x374956,
            &[
                [0.834, 0.145, 0.647, 0.747, 0.036, 0.025],
                [0.970, 0.138, 0.572, 0.615, 0.015, 0.014],
                [1.082, 0.089, 0.487, 0.504, 0.006, 0.006],
            ],
        );
        common::bevel(k, false, RUBBER, [0., 0.932, 0.510], [0.237, 0.082, 0.154], 0.045);
        common::quad(
            k,
            0x466776,
            [
                [-0.061, 0.934, 0.431],
                [0.061, 0.934, 0.431],
                [0.057, 0.966, 0.431],
                [-0.057, 0.966, 0.431],
            ],
            [0., 0., -1.],
        );
    }
}

fn cargo(k: &RoadKit, far: bool) {
    common::bevel(k, far, TRIM, [0., 0.829, RACK], [0.399, 0.074, 0.544], 0.043);
    common::body(
        k,
        far,
        CASE,
        &[
            [0.860, 0.233, RACK - 0.302, RACK + 0.302, 0.036, 0.036],
            [1.265, 0.251, RACK - 0.331, RACK + 0.331, 0.044, 0.044],
        ],
    );
    common::body(
        k,
        far,
        0xde6a45,
        &[
            [1.254, 0.265, RACK - 0.350, RACK + 0.350, 0.049, 0.049],
            [1.320, 0.251, RACK - 0.336, RACK + 0.336, 0.061, 0.061],
        ],
    );
    if far {
        return;
    }
    common::bevel(k, false, TRIM, [0., 1.246, RACK], [0.512, 0.020, 0.669], 0.045);
    common::bevel(k, false, 0x863d2f, [0., 0.878, RACK], [0.483, 0.028, 0.623], 0.047);
    common::bevel(k, false, TRIM, [0., 1.224, -1.064], [0.083, 0.081, 0.029], 0.010);
    k.end(-1.079, 0., 1.199, 0.052, 0.029, CHROME, 0., 0.);
    for s in [-1., 1.] {
        strut(k, [s * 0.123, 0.693, -0.631], [s * 0.123, 0.813, -0.929], 0.023, IRON);
        common::bevel(k, true, IRON, [s * 0.136, 1.250, -0.396], [0.062, 0.029, 0.029], 0.);
        // Narrow reflective patches follow the taper of the insulated box.
        common::quad(
            k,
            0xe6dfce,
            [
                [s * 0.238, 0.931, -1.004],
                [s * 0.238, 0.931, -0.457],
                [s * 0.240, 0.967, -0.455],
                [s * 0.240, 0.967, -1.006],
            ],
            [s, 0., 0.],
        );
        k.end(-1.043, s * 0.133, 0.927, 0.121, 0.035, 0xe5e0cc, 0., 0.);
    }
}

/// A round limb without its ends, which lie in the next part.
fn limb(k: &RoadKit, far: bool, [a, b]: [Point; 2], [ra, rb]: [f64; 2], color: i32) {
    if far {
        strut(k, a, b, ra + rb, color);
        return;
    }
    const N: usize = 10;
    let [x, y, z] = std::array::from_fn(|i| b[i] - a[i]);
    let flat = x.hypot(z).max(1e-8);
    let length = flat.hypot(y);
    let u = [z / flat, 0., -x / flat];
    let v = [y * u[2] / length, flat / length, -y * u[0] / length];
    let out = |i: usize| -> Point {
        let (s, c) = js::sin_cos(2. * js::PI * i as f64 / N as f64);
        std::array::from_fn(|d| c * u[d] + s * v[d])
    };
    let at = |p: Point, r: f64, i: usize| -> Point { std::array::from_fn(|d| p[d] + r * out(i)[d]) };
    for i in 0..N {
        let normal = std::array::from_fn(|d| out(i)[d] + out(i + 1)[d]);
        common::quad(k, color, [at(a, ra, i), at(a, ra, i + 1), at(b, rb, i + 1), at(b, rb, i)], normal);
    }
}

/// Part of an ellipsoid between two heights and two bearings, in degrees. Bearing 0 is
/// ahead. A pole is closed by a fan, for which the number of steps around is even.
fn dome(k: &RoadKit, center: Point, radii: Point, [low, high]: [f64; 2], [from, to]: [f64; 2], [n, rows]: [usize; 2], color: i32) {
    let out = |i: usize, j: usize| -> Point {
        let turn = |a: f64, b: f64, t: f64| js::sin_cos((a + (b - a) * t) * js::PI / 180.);
        let (s, c) = turn(from, to, i as f64 / n as f64);
        let (up, flat) = turn(low, high, j as f64 / rows as f64);
        [flat * s, up, flat * c]
    };
    let at = |i: usize, j: usize| -> Point { std::array::from_fn(|d| center[d] + radii[d] * out(i, j)[d]) };
    for j in 0..rows {
        let bottom = j == 0 && low <= -90.;
        if bottom || (j + 1 == rows && high >= 90.) {
            let (tip, rim) = if bottom { (0, 1) } else { (rows, j) };
            for i in (0..n).step_by(2) {
                common::quad(k, color, [at(i, tip), at(i, rim), at(i + 1, rim), at(i + 2, rim)], [0., out(0, tip)[1], 0.]);
            }
            continue;
        }
        for i in 0..n {
            let normal = std::array::from_fn(|d| out(i, j)[d] + out(i + 1, j)[d] + out(i, j + 1)[d] + out(i + 1, j + 1)[d]);
            common::quad(k, color, [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], normal);
        }
    }
}

/// A round joint, which closes the open ends of the limbs that meet there.
fn joint(k: &RoadKit, center: Point, radius: f64, color: i32) {
    dome(k, center, [radius; 3], [-90., 90.], [0., 360.], [10, 5], color);
}

/// Seated upright with both feet on the floor and the hands on the grips. The back
/// stays clear of the case.
fn rider(k: &RoadKit, far: bool) {
    let coat: [[f64; 6]; 5] = [
        [0.845, 0.172, -0.365, -0.080, 0.085, 0.085],
        [1.020, 0.160, -0.325, -0.075, 0.085, 0.085],
        [1.230, 0.198, -0.270, -0.015, 0.090, 0.090],
        [1.370, 0.180, -0.225, -0.025, 0.085, 0.085],
        [1.440, 0.075, -0.175, -0.050, 0.055, 0.055],
    ];
    let few = [coat[0], coat[2], coat[4]];
    common::body(k, far, COAT, if far { &few[..] } else { &coat[..] });
    let head = [0., 1.606, -0.072];
    if far {
        dome(k, head, [0.129, 0.140, 0.150], [-60., 90.], [0., 360.], [6, 3], SHELL);
        dome(k, head, [0.140, 0.150, 0.161], [-22., 22.], [-70., 70.], [2, 1], 0x20262c);
    } else {
        // The neck, the shell with its rubber lip, and a visor over the front of it.
        limb(k, false, [[0., 1.420, -0.112], [0., 1.510, -0.090]], [0.062, 0.066], YOKE);
        dome(k, head, [0.129, 0.140, 0.150], [-58., 90.], [0., 360.], [20, 8], SHELL);
        dome(k, head, [0.132, 0.143, 0.153], [-62., -51.], [0., 360.], [20, 1], RUBBER);
        dome(k, head, [0.134, 0.145, 0.155], [-27., 21.], [-82., 82.], [14, 4], 0x20262c);
        dome(k, head, [0.136, 0.147, 0.157], [21., 26.], [-86., 86.], [14, 1], TRIM);
        // The yoke of the jacket, the zip and a reflecting band over the chest and the back.
        let [low, high] = [[1.300, 0.193, -0.254, -0.014, 0.092, 0.092], [1.374, 0.182, -0.229, -0.021, 0.087, 0.087]];
        common::body(k, false, YOKE, &[low, high]);
        common::body(k, false, BAND, &[[1.190, 0.196, -0.284, -0.021, 0.091, 0.091], [1.222, 0.201, -0.275, -0.012, 0.091, 0.091]]);
    }
    common::body(k, far, JEANS, &[[0.785, 0.150, -0.350, -0.090, 0.080, 0.080], [0.880, 0.160, -0.345, -0.095, 0.080, 0.080]]);
    for s in [-1., 1.] {
        let (hip, knee, ankle) = ([s * 0.092, 0.875, -0.215], [s * 0.168, 0.770, 0.190], [s * 0.122, 0.285, 0.120]);
        limb(k, far, [hip, knee], [0.086, 0.063], JEANS);
        limb(k, far, [knee, ankle], [0.064, 0.047], JEANS);
        let (shoulder, elbow, hand) = ([s * 0.190, 1.335, -0.115], [s * 0.272, 1.115, 0.140], [s * 0.300, 0.948, 0.440]);
        if far {
            limb(k, true, [shoulder, hand], [0.045, 0.040], COAT);
            continue;
        }
        limb(k, false, [shoulder, elbow], [0.060, 0.047], COAT);
        limb(k, false, [elbow, hand], [0.048, 0.036], COAT);
        // The cuff over the glove, and a reflecting band around the upper arm.
        let on = |a: Point, b: Point, t: f64| -> Point { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t) };
        limb(k, false, [on(elbow, hand, 0.86), on(elbow, hand, 0.99)], [0.0405, 0.0395], YOKE);
        limb(k, false, [on(shoulder, elbow, 0.52), on(shoulder, elbow, 0.62)], [0.0555, 0.0542], BAND);
        joint(k, hip, 0.086, JEANS);
        joint(k, knee, 0.0645, JEANS);
        joint(k, shoulder, 0.061, COAT);
        joint(k, elbow, 0.0485, COAT);
        dome(k, [s * 0.302, 0.936, 0.480], [0.043, 0.037, 0.052], [-90., 90.], [0., 360.], [10, 4], GLOVE);
        common::bevel(k, false, SHOE, [s * 0.120, 0.265, 0.180], [0.088, 0.066, 0.258], 0.028);
        common::bevel(k, true, SOLE, [s * 0.120, 0.226, 0.180], [0.092, 0.020, 0.266], 0.);
    }
}

pub(super) fn build(k: &RoadKit, distant: bool, parked: bool) {
    running_gear(k, distant, parked);
    mudguard(k, distant);
    fairings(k, distant);
    steering(k, distant);
    cargo(k, distant);
    if !parked {
        rider(k, distant);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contact_and_clearance() {
        let spec = delivery_spec();
        assert_eq!(spec.axles, [[REAR, R], [FRONT, R]]);
        assert_eq!(spec.lamp, [BRAKE[0], BRAKE[1], BRAKE[2], 0.208, 0.062]);
        for far in [false, true] {
            for parked in [false, true] {
                let g = delivery(far, parked);
                let mut contacts = [[false; 2]; 2];
                let mut kickstand = false;
                for v in &g.vertices {
                    let p = v.p();
                    assert!(p.y >= -1e-5 && p.y <= if parked { 1.39 } else { 1.75 } && p.x.abs() <= spec.width && p.z.abs() <= spec.half, "{p:?}");
                    if p.y < 1e-5 {
                        if p.x > 0.27 {
                            kickstand = true;
                        } else {
                            let axle = usize::from(p.z > 0.);
                            assert!((spec.axles[axle][0] - p.z).abs() < 1e-5 && p.x.abs() <= 0.066);
                            contacts[axle][usize::from(p.x > 0.)] = true;
                        }
                    }
                }
                assert_eq!(contacts, [[true; 2]; 2]);
                assert_eq!(kickstand, parked);
            }
        }
    }

    #[test]
    fn cargo_and_lod_budget() {
        for far in [false, true] {
            for parked in [false, true] {
                let g = delivery(far, parked);
                let count = g.indices.len() / 3;
                println!("courier far={far} parked={parked} triangles={count}");
                assert!(count <= delivery_spec().budget[usize::from(far)]);
                let mut lid = [f64::INFINITY, f64::NEG_INFINITY, 0_f64, 0_f64];
                for p in g.vertices.iter().map(|v| v.p()).filter(|p| p.y > 1.25 && p.z < -0.375) {
                    lid = [lid[0].min(p.z), lid[1].max(p.z), lid[2].max(p.y), lid[3].max(p.x.abs())];
                }
                for (actual, expected) in lid.into_iter().zip([-1.08, -0.38, 1.32, 0.265]) {
                    assert!((actual - expected).abs() < 1e-4);
                }
                for tri in g.indices.chunks_exact(3) {
                    let [a, b, c] = [0_usize, 1, 2].map(|i| g.vertices[tri[i] as usize].p());
                    assert!((b - a).cross(c - a).length() > 1e-12, "collapsed triangle {a:?} {b:?} {c:?}");
                }
            }
        }
    }
}

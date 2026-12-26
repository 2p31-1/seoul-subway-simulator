//! Two unbadged family vehicles. The axle centres and active rear lenses
//! are fixed by the traffic slots. The surface sections are estimates.
//! The SUV has a rising quarter light and rails, the taller shuttle a
//! sliding door, a long guide and a pair of grips flanking the B post.
use super::common::{arched_body, bevel, quad};
use super::*;

type Section = [f64; 6];

struct Form {
    skin: [Section; 9],
    cabin: [Section; 5],
    pillars: [f64; 2],
    axles: [f64; 2],
    radius: f64,
    outer: f64,
    tread: f64,
    stop: Point,
    lens: [f64; 2],
}

const SUV: Form = Form {
    // From the valance to the belt. The waist turns gently in above
    // the arch before sweeping up over the rear quarter.
    skin: [
        [0.179, 0.862, -2.216, 2.193, 0.229, 0.195],
        [0.286, 0.915, -2.323, 2.313, 0.188, 0.152],
        [0.380, 0.929, -2.356, 2.358, 0.140, 0.115],
        [0.606, 0.924, -2.356, 2.358, 0.103, 0.074],
        [0.805, 0.939, -2.356, 2.358, 0.121, 0.091],
        [0.848, 0.941, -2.329, 2.319, 0.153, 0.113],
        [0.909, 0.937, -2.307, 2.246, 0.204, 0.138],
        [0.974, 0.926, -2.269, 1.940, 0.180, 0.176],
        [1.034, 0.904, -2.206, 1.660, 0.146, 0.150],
    ],
    cabin: [
        [1.034, 0.887, -2.168, 1.189, -1.986, 1.006],
        [1.252, 0.851, -2.099, 0.964, -1.923, 0.788],
        [1.483, 0.800, -1.985, 0.698, -1.752, 0.521],
        [1.624, 0.746, -1.876, 0.482, -1.547, 0.310],
        [1.715, 0.665, -1.748, 0.316, 0., 0.],
    ],
    pillars: [-1.167, -0.120],
    axles: [-1.460, 1.440],
    radius: 0.380,
    outer: 0.931,
    tread: 0.245,
    stop: [0.650, 0.620, -2.373],
    lens: [0.460, 0.095],
};

const VAN: Form = Form {
    skin: [
        [0.151, 0.919, -2.512, 2.505, 0.214, 0.188],
        [0.263, 0.964, -2.591, 2.577, 0.180, 0.157],
        [0.364, 0.984, -2.604, 2.608, 0.144, 0.120],
        [0.604, 0.989, -2.604, 2.608, 0.109, 0.085],
        [0.773, 0.996, -2.604, 2.608, 0.136, 0.087],
        [0.821, 0.9975, -2.602, 2.583, 0.171, 0.095],
        [0.926, 0.994, -2.598, 2.501, 0.190, 0.101],
        [0.985, 0.989, -2.589, 2.414, 0.192, 0.115],
        [1.038, 0.980, -2.576, 2.295, 0.161, 0.117],
    ],
    cabin: [
        [1.038, 0.967, -2.554, 2.234, -2.374, 2.009],
        [1.316, 0.955, -2.538, 2.022, -2.341, 1.797],
        [1.647, 0.924, -2.501, 1.738, -2.291, 1.517],
        [1.873, 0.872, -2.441, 1.488, -2.199, 1.262],
        [1.9835, 0.762, -2.308, 1.266, 0., 0.],
    ],
    pillars: [-1.117, 0.378],
    axles: [-1.6375, 1.6375],
    radius: 0.364,
    outer: 0.9875,
    tread: 0.225,
    stop: [0.876, 1.105, -2.630],
    lens: [0.096, 0.420],
};

pub(super) fn build(k: &RoadKit, van: bool, distant: bool) {
    let f = if van { &VAN } else { &SUV };
    let wells = f.axles.map(|z| [z, f.radius, f.outer - f.tread - 0.024]);
    // Break the coarse flank exactly at the wheel centres and arch tops.
    let low = [0, 2, 4, 8].map(|i| f.skin[i]);
    arched_body(k, distant, PAINT, if distant { &low[..] } else { &f.skin[..] }, &wells);
    finish::cabin(k, distant, &f.cabin, &f.pillars);
    for z in f.axles {
        let style = if van { wheels::WheelKind::Van } else { wheels::WheelKind::Suv };
        running::axle(k, distant, z, f.radius, f.outer, f.tread, style);
    }
    fittings(k, f, van, distant);
    if !distant {
        nose(k, f, van);
        hatch(k, f, van);
        for side in [-1., 1.] {
            flank(k, f, van, side);
            roof(k, f, van, side);
        }
    }
}

fn fittings(k: &RoadKit, f: &Form, van: bool, far: bool) {
    let [_, _, back, front, ..] = f.skin[2];
    let [x, y, z] = f.stop;
    for s in [-1., 1.] {
        finish::tail(k, far, [s * x, y, z], f.lens[0], f.lens[1]);
        if van {
            // Continue a vertical strip down the D post to a horizontal
            // reflector on the door. Only the strip gets the brake overlay.
            bevel(k, far, TRIM, [s * x, 1.110, -2.496], [0.136, 0.522, 0.238], 0.017);
            k.end(-2.617, s * 0.619, 0.908, 0.425, 0.068, 0x9c202a, 0., 0.);
            finish::head(k, far, [s * 0.703, 0.640, front + 0.017], 0.292, 0.150);
            parts::mirror(k, far, [s * 1.018, 1.189, 1.787], [0.214, 0.163, 0.157]);
        } else {
            finish::head(k, far, [s * 0.667, 0.672, front + 0.017], 0.314, 0.119);
            parts::mirror(k, far, [s * 0.984, 1.125, 0.854], [0.164, 0.126, 0.132]);
        }
    }
    // The front plate sits over a dark intake. The rear sits on the hatch.
    finish::plate(k, far, [0., 0.462, front + 0.013], 11., 0.520, 0.110);
    finish::plate(k, far, [0., if van { 0.663 } else { 0.483 }, back - 0.009], 11., 0.520, 0.110);
    if far {
        k.end(front + 0.004, 0., 0.393, if van { 1.070 } else { 0.967 }, 0.337, 0xffffff, 0., 18.);
        // Keep the rocker dark even when its silver step is subpixel.
        for side in [-1., 1.] {
            sill(k, f, side, van);
        }
    }
}

fn nose(k: &RoadKit, f: &Form, van: bool) {
    let z = f.skin[2][3];
    let lower = if van { 0.449 } else { 0.389 };
    let upper = if van { 0.532 } else { 0.482 };
    let corner = |s: f64, y: f64, dx: f64, dz: f64| [s * (lower + (upper - lower) * (y - 0.393) / 0.350 + dx), y, z + dz];
    let face = |y: f64, dz| [corner(-1., y, 0., dz), corner(1., y, 0., dz)];
    let [a, b] = face(0.393, 0.004);
    let [d, c] = face(0.743, 0.004);
    quad(k, 0x0d141b, [a, b, c, d], [0., 0., 1.]);
    // Lean the slats into the throat. Each has a shaded underside.
    for i in 0..if van { 3 } else { 4 } {
        let y = 0.553 + i as f64 * if van { 0.073 } else { 0.049 };
        let [l, r] = face(y, 0.020);
        for (dy, color) in [(0.010, CHROME), (-0.012, 0x323941)] {
            let [a, b] = face(y + dy, 0.004);
            quad(k, color, [l, r, b, a], [0., dy.signum(), 1.]);
        }
    }
    k.end(z + 0.009, 0., 0.724, upper * 2., 0.019, CHROME, 0., 0.);
    for s in [-1., 1.] {
        let lip = |y, dx| corner(s, y, dx, 0.010);
        quad(
            k,
            0x778590,
            [lip(0.393, 0.), lip(0.393, 0.021), lip(0.743, 0.021), lip(0.743, 0.)],
            [0., 0., 1.],
        );
        let fog = s * if van { 0.722 } else { 0.661 };
        bevel(k, false, TRIM, [fog, 0.464, z - 0.002], [0.215, 0.118, 0.026], 0.009);
        k.end(z + 0.012, fog, 0.450, 0.139, 0.037, 0xcad7dc, 0., 0.);
        for rows in f.skin[4..].windows(2) {
            let edge = |r: Section, d| [s * (0.519 + (r[0] - 0.805) * 0.355 + d), r[0] + 0.002, r[3] + 0.002];
            quad(
                k,
                0x303a43,
                [edge(rows[0], 0.), edge(rows[0], 0.006), edge(rows[1], 0.006), edge(rows[1], 0.)],
                [0., 1., 1.],
            );
        }
    }
    // The skid plates rake back with the lower bumper on both ends.
    for (i, sign) in [(2, -1.), (3, 1.)] {
        let point = |row: usize, x: f64| [x, f.skin[row][0], f.skin[row][i] + 0.005 * sign];
        quad(
            k,
            TRIM,
            [point(1, -0.757), point(1, 0.757), point(2, 0.685), point(2, -0.685)],
            [0., -0.1, sign],
        );
        let bright = |x, t: f64| {
            let at = |j: usize| f.skin[1][j] + t * (f.skin[2][j] - f.skin[1][j]);
            [x, at(0), at(i) + 0.008 * sign]
        };
        quad(
            k,
            0x9ea9b1,
            [bright(-0.535, 0.14), bright(0.535, 0.14), bright(0.484, 0.39), bright(-0.484, 0.39)],
            [0., -0.1, sign],
        );
    }
}

// Bottom and top edges of the wheel arch are cuts in the body itself.
// Each pair is the trailing and leading door edge at the same skin level.
const SUV_CUT: [[f64; 2]; 7] = [
    [-0.971, 0.964],
    [-1.040, 0.971],
    [-1.134, 0.983],
    [-1.152, 0.991],
    [-1.161, 0.998],
    [-1.165, 1.003],
    [-1.167, 1.006],
];
const VAN_CUT: [[f64; 2]; 7] = [
    [-1.117, 1.158],
    [-1.117, 1.209],
    [-1.117, 1.404],
    [-1.117, 1.760],
    [-1.117, 1.962],
    [-1.117, 1.997],
    [-1.117, 2.009],
];

fn sill(k: &RoadKit, f: &Form, s: f64, van: bool) {
    let half = if van { 1.162 } else { 0.965 };
    let p = |i: usize, z: f64| [s * (f.skin[i][1] + 0.004), f.skin[i][0], z];
    quad(k, TRIM, [p(0, -half), p(0, half), p(2, half), p(2, -half)], [s, 0., 0.]);
}

fn flank(k: &RoadKit, f: &Form, van: bool, s: f64) {
    let cuts = if van { VAN_CUT } else { SUV_CUT };
    let [c, b] = f.pillars;
    let out = [s, 0., 0.];
    let side = |r: Section, z, dx| [s * (r[1] + dx), r[0], z];
    for (rows, edges) in f.skin[2..].windows(2).zip(cuts.windows(2)) {
        for [a, d] in [[edges[0][0], edges[1][0]], [b, b], [edges[0][1], edges[1][1]]] {
            let pair = |i: usize, z: f64| [side(rows[i], z - 0.005, 0.004), side(rows[i], z + 0.005, 0.004)];
            let [l, r] = pair(0, a);
            let [p, q] = pair(1, d);
            quad(k, 0x303942, [l, r, q, p], out);
        }
    }
    // The metallic step sits below the sliding door and is shorter
    // than the distance between the two outer arch lips.
    let half = if van { 1.162 } else { 0.965 };
    let x = f.skin[1][1];
    for rows in f.skin[..3].windows(2) {
        let point = |i: usize, z| side(rows[i], z, 0.004);
        quad(k, TRIM, [point(0, -half), point(0, half), point(1, half), point(1, -half)], out);
    }
    bevel(k, false, 0x37424c, [s * (x + 0.017), 0.290, 0.], [0.101, 0.064, 1.94 * half], 0.035);
    k.side(s * (x + 0.069), 0., 0.293, 1.83 * half, 0.021, CHROME, 0., 0.);
    let [y, x, ..] = f.skin[6];
    if van {
        // The runner stops just short of the C post.
        bevel(k, false, TRIM, [s * 0.997, 0.863, -1.702], [0.021, 0.049, 1.116], 0.007);
        k.side(s * 1.009, -1.702, 0.856, 1.047, 0.012, 0x82939b, 0., 0.);
    } else if s > 0. {
        filler(k, x, y);
    }
    for z in if van { [b - 0.148, b + 0.148] } else { [c + 0.238, b + 0.201] } {
        bevel(k, false, TRIM, [s * x, y, z], [0.018, 0.058, 0.194], 0.007);
        bevel(k, false, PAINT, [s * (x + 0.011), y + 0.006, z], [0.027, 0.031, 0.163], 0.009);
        k.side(s * (x + 0.026), z, y + 0.007, 0.132, 0.009, CHROME, 0., 0.);
    }
    // A bright rear post on the shuttle, a narrow glint at the
    // sloping quarter window of the SUV. Follow the cabin sections.
    for rows in f.cabin[..4].windows(2) {
        let pair = |i: usize| {
            let r = rows[i];
            let (z, w) = if van { (c, 0.031) } else { (r[4] - 0.020, 0.007) };
            [side(r, z - w, 0.005), side(r, z + w, 0.005)]
        };
        let [a, b] = pair(0);
        let [d, c] = pair(1);
        quad(k, if van { 0x87939e } else { CHROME }, [a, b, c, d], out);
    }
}

fn filler(k: &RoadKit, x: f64, y: f64) {
    // Narrow outline around a flush fuel flap, following the inward
    // taper above the shoulder. Only the driver's side carries it.
    let rim = |i: usize, r: f64| {
        let a = js::PI * i as f64 / 8.;
        let dy = js::cos(a) * r;
        [x + 0.005 - dy * if dy > 0. { 0.17 } else { 0.066 }, y + dy, -1.504 + js::sin(a) * r]
    };
    for i in 0..16 {
        quad(
            k,
            0x38424a,
            [rim(i, 0.073), rim(i + 1, 0.073), rim(i + 1, 0.068), rim(i, 0.068)],
            [1., 0., 0.],
        );
    }
}

fn roof(k: &RoadKit, f: &Form, van: bool, s: f64) {
    let y = f.cabin[4][0];
    if van {
        // Pressed ridges disappear back into the crown at either end.
        for x in [0.217, 0.527] {
            let ring = |dx: f64, dy: f64, l: f64| [[s * (x + dx), y + dy, -0.532 - l], [s * (x + dx), y + dy, -0.532 + l]];
            let [a, b] = ring(-0.047, -0.001, 1.530);
            let [c, d] = ring(-0.029, 0.013, 1.432);
            let [e, g] = ring(0.029, 0.013, 1.432);
            let [h, j] = ring(0.047, -0.001, 1.530);
            for strip in [[a, b, d, c], [c, d, g, e], [e, g, j, h], [a, c, e, h], [b, d, g, j]] {
                quad(k, PAINT, strip, [0., 1., 0.]);
            }
        }
        return;
    }
    // Twin raised rails with a visible gap between feet. End caps
    // disappear inside the roof panel.
    let section = |z, lo: f64, hi: f64| {
        let point = |dx: f64, dy| [s * (0.516 + dx), y + dy, z];
        [point(-0.031, lo), point(0.031, lo), point(0.026, hi), point(-0.026, hi)]
    };
    let spans = [
        section(-1.573, -0.018, -0.003),
        section(-1.465, -0.012, 0.046),
        section(-1.351, 0.026, 0.060),
        section(-0.041, 0.026, 0.060),
        section(0.072, -0.012, 0.046),
        section(0.182, -0.018, -0.003),
    ];
    for pair in spans.windows(2) {
        for (i, normal) in [[0., -1., 0.], [s, 0., 0.], [0., 1., 0.], [-s, 0., 0.]].into_iter().enumerate() {
            let j = (i + 1) % 4;
            let [a, b] = [pair[0], pair[1]];
            let finish = if i == 2 {
                CHROME
            } else if i == 0 {
                RUBBER
            } else {
                0x788691
            };
            quad(k, finish, [a[i], a[j], b[j], b[i]], normal);
        }
    }
}

fn hatch(k: &RoadKit, f: &Form, van: bool) {
    let back = f.skin[2][2];
    let belt = if van { 0.746 } else { 0.568 };
    // The lip carries a high passive lens above the wipe arc.
    let header = f.cabin[3];
    let lip = header[2] - if van { 0.066 } else { 0.125 };
    let span = if van { 1.588 } else { 1.334 };
    bevel(k, false, PAINT, [0., header[0] + 0.016, lip + 0.112], [span, 0.058, 0.224], 0.048);
    k.end(lip - 0.002, 0., header[0] - 0.004, 0.461, 0.022, 0xb12431, 0., 0.);
    k.end(back - 0.006, 0., belt, 0.732, 0.027, TRIM, 0., 0.);
    k.end(back - 0.008, 0., belt + 0.016, 0.702, 0.011, CHROME, 0., 0.);

    for s in [-1., 1.] {
        for rows in f.skin[2..].windows(2) {
            let p = |r: Section, dx| {
                let w = if van { 0.772 } else { 0.582 + r[0] * 0.139 };
                [s * (w + dx), r[0], r[2] - 0.003]
            };
            quad(
                k,
                TRIM,
                [p(rows[0], 0.), p(rows[0], 0.008), p(rows[1], 0.008), p(rows[1], 0.)],
                [0., 0., -1.],
            );
        }
        k.end(back - 0.005, s * 0.679, 0.402, 0.191, 0.032, 0xa8272d, 0., 0.);
        if van {
            // A dark inset backs the passive transverse part of the lens.
            bevel(k, false, 0x55212b, [s * 0.609, 0.942, -2.596], [0.432, 0.090, 0.038], 0.010);
            k.end(-2.619, s * 0.476, 0.923, 0.085, 0.021, 0xd4d9dd, 0., 0.);
        } else {
            // The return follows the changing corner radius around to the flank.
            let strip = [
                [0.870, -2.368, 0.577, 0.664],
                [0.918, -2.334, 0.598, 0.681],
                [0.939, -2.274, 0.630, 0.707],
                [0.944, -2.026, 0.701, 0.744],
            ];
            let edge = |i: usize, top: usize| [s * strip[i][0], strip[i][top], strip[i][1]];
            let inner = |i, top| {
                let [x, y, z] = edge(i, top);
                [x - s * 0.029, y, z + 0.029]
            };
            for i in 0..strip.len() - 1 {
                let j = i + 1;
                quad(k, 0xab2230, [edge(i, 2), edge(j, 2), edge(j, 3), edge(i, 3)], [s, 0., -1.]);
                for (j, up) in [(2, -1.), (3, 1.)] {
                    quad(
                        k,
                        0x67222c,
                        [edge(i, j), inner(i, j), inner(i + 1, j), edge(i + 1, j)],
                        [0., up, 0.],
                    );
                }
            }
            for (i, direction) in [(0, -1.), (strip.len() - 1, 1.)] {
                quad(
                    k,
                    0x63202a,
                    [edge(i, 2), inner(i, 2), inner(i, 3), edge(i, 3)],
                    [s * direction, 0., direction],
                );
            }
        }
    }
    // Parked blades follow the first window section, including its
    // smaller plan radius at the back. The common press then bows both.
    for (i, sign, a, b, low) in [
        (3, 1., -0.598, -0.041, 0.043),
        (3, 1., -0.013, 0.569, 0.043),
        (2, -1., -0.119, 0.477, 0.072),
    ] {
        let u = f.cabin[0];
        let v = f.cabin[1];
        let blade = |x: f64, dy: f64| {
            let t = dy / (v[0] - u[0]);
            let w = 0.87 * (u[1] + (v[1] - u[1]) * t);
            let setback = if i == 3 { 0.024 } else { 0.016 };
            let a = x.abs() / w;
            let recess = ((a - 0.2).max(0.) + (a - 0.6).max(0.)) / 1.2;
            [x, u[0] + dy, u[i] + (v[i] - u[i]) * t + sign * (0.009 - setback * recess)]
        };
        quad(
            k,
            RUBBER,
            [blade(a, low), blade(b, low + 0.025), blade(b, low + 0.039), blade(a, low + 0.014)],
            [0., 0., sign],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estate_sections_clear_the_wheels_and_glass() {
        for (f, cuts) in [(&SUV, SUV_CUT), (&VAN, VAN_CUT)] {
            assert_eq!(f.skin[8][0], f.cabin[0][0]);
            assert_eq!(cuts.last().unwrap(), &[f.pillars[0], f.cabin[0][5]]);
            for row in &f.cabin[..4] {
                assert!(row[4] + 0.06 < f.pillars[0] && row[5] - 0.06 > f.pillars[1]);
            }
            for row in &f.skin[..5] {
                assert!(row[2] + row[5] < f.axles[0] - f.radius - 0.060);
                assert!(row[3] - row[4] > f.axles[1] + f.radius + 0.060);
            }
            // The near shell is split over the axle centres all the
            // way up to the scuttle. A short nose reverses that panel.
            for row in &f.skin[5..] {
                assert!(row[2] + row[5] < f.axles[0]);
                assert!(row[3] - row[4] > f.axles[1]);
            }
            // Minimum distance along each seam, not just the endpoints.
            for (rows, edges) in f.skin[2..].windows(2).zip(cuts.windows(2)) {
                for (i, z) in f.axles.into_iter().enumerate() {
                    let (y, d) = (rows[0][0] - f.radius, edges[0][i] - z);
                    let (dy, dd) = (rows[1][0] - rows[0][0], edges[1][i] - edges[0][i]);
                    let t = (-(y * dy + d * dd) / (dy * dy + dd * dd)).clamp(0., 1.);
                    assert!((y + t * dy).hypot(d + t * dd) > f.radius + 0.065);
                }
            }
        }
    }

    #[test]
    fn estate_finished_mesh_and_stop_register() {
        for (kind, f) in [(RoadVehicle::Suv, &SUV), (RoadVehicle::Van, &VAN)] {
            let spec = super::super::spec(kind);
            assert_eq!(spec.axles, f.axles.map(|z| [z, f.radius]));
            let [x, y, z, w, h] = spec.lamp;
            assert_eq!([x, y], [f.stop[0], f.stop[1]]);
            assert_eq!([w, h], f.lens);
            assert!((0.015..0.018).contains(&(f.stop[2] - z)));
            for far in [false, true] {
                let g = super::super::road_body(kind, far, None);
                let n = g.indices.len() / 3;
                assert!((1..=spec.budget[usize::from(far)]).contains(&n), "{kind:?} far={far} triangles={n}");
                for v in &g.vertices {
                    let p = v.p();
                    assert!(p.x.abs() <= spec.width && p.z.abs() <= spec.half && p.y >= -0.0001);
                }
                for side in [-1., 1.] {
                    for z in f.axles {
                        assert!(g.vertices.iter().any(|v| {
                            let p = v.p();
                            p.x * side > 0.60 && p.y.abs() < 0.0001 && (p.z - z).abs() < 0.0001
                        }));
                    }
                    assert!(g.vertices.iter().any(|v| {
                        let p = v.p();
                        (p.x * side - x).abs() <= 0.5 * w + 0.0001
                            && (p.y - y).abs() <= 0.5 * h + 0.0001
                            && (p.z - f.stop[2]).abs() < 0.0001
                            && v.n().z < -0.9
                    }));
                }
            }
        }
    }
}

//! Cab-over one-ton truck, +Z forward. The overall envelope, wheelbase
//! and 2.86 m bed use the domestic long-bed class dimensions. The narrow
//! quarter light, cab step and screen rake follow street views 1638, 1640
//! and 19952. The pressings, running gear and lamp layout are estimates.
use super::*;
use common::{arched_body, bevel, quad};
use wheels::WheelKind;

const FRONT: f64 = 1.388;
const REAR: f64 = FRONT - 2.640;
const RF: f64 = 0.323;
const RR: f64 = 0.278;
const DECK: f64 = 0.780;
const BACK: f64 = -2.543;
const LENGTH: f64 = 2.860;
const MID: f64 = BACK + LENGTH / 2.;
const STEEL: i32 = 0x474f56;
const ZINC: i32 = 0x949ea5;
const SHADE: i32 = 0x272f34;

// Y, half width, rear, nose, corner radii. Keep a flat mounting pad
// between the two bends in the nose for the tall lamp assemblies.
const BODY: [[f64; 6]; 8] = [
    [0.284, 0.801, 0.481, 2.488, 0.150, 0.083],
    [0.344, 0.846, 0.440, 2.564, 0.139, 0.078],
    [0.564, 0.866, 0.424, 2.564, 0.139, 0.078],
    [0.618, 0.866, 0.419, 2.495, 0.136, 0.080],
    [0.691, 0.870, 0.414, 2.495, 0.123, 0.080],
    [0.944, 0.870, 0.414, 2.495, 0.123, 0.080],
    [1.048, 0.858, 0.423, 2.449, 0.121, 0.079],
    [1.121, 0.829, 0.460, 2.386, 0.113, 0.076],
];

pub(super) fn build(k: &RoadKit, distant: bool) {
    let coarse = [BODY[0], BODY[2], BODY[4], BODY[7]];
    arched_body(k, distant, PAINT, if distant { &coarse } else { &BODY }, &[[FRONT, RF, 0.641]]);
    // Truck's near finish raises the crown by up to 18 mm.
    let top = if distant { 1.970 } else { 1.952 };
    // Split at the end of the screen's lower bow. Both wiper blades
    // then follow the pane instead of bridging its first long facet.
    let glazing = [
        [1.121, 0.829, 0.460, 2.386, 0.612, 2.216],
        [1.222, 0.818, 0.465, 2.313, 0.616, 2.148],
        [1.845, 0.750, 0.494, 1.865, 0.644, 1.728],
        [top, 0.659, 0.537, 1.743, 0., 0.],
    ];
    let simple = [glazing[0], glazing[2], glazing[3]];
    finish::cabin(k, distant, if distant { &simple } else { &glazing }, &[0.923]);

    running::axle(k, distant, FRONT, RF, 0.860, 0.195, WheelKind::Steel);
    running::axle(k, distant, REAR, RR, 0.860, 0.145, WheelKind::Dual);
    for s in [-1., 1.] {
        parts::mirror_painted(k, distant, [s * 0.924, 1.370, 1.967], [0.158, 0.255, 0.126], TRIM);
        finish::head(k, distant, [s * 0.628, 0.772, 2.514], 0.175, 0.206);
        // The inboard edge of the traffic brake overlay is at -2.575.
        finish::tail(k, distant, [s * 0.630, 0.603, -2.576], 0.260, 0.105);
    }
    finish::plate(k, distant, [0., 0.507, 2.5775], 11., 0.52, 0.11);
    finish::plate(k, distant, [0., 0.575, -2.5775], 11., 0.52, 0.11);
    if !distant {
        nose(k);
        for s in [-1., 1.] {
            door(k, s);
        }
    }
    platform(k, distant);
    frame(k, distant);
}

fn nose(k: &RoadKit) {
    kit_macros!(k);
    end!(2.567, 0., 0.349, 0.961, 0.089, RUBBER, 0., 18.);
    for y in [0.370, 0.402] {
        end!(2.570, 0., y, 0.932, 0.009, STEEL);
    }
    end!(2.498, 0., 0.905, 1.032, 0.020, TRIM);
    end!(2.501, 0., 0.914, 1.022, 0.012, CHROME);
    end!(2.498, 0., 0.627, 1.441, 0.010, SHADE);

    for s in [-1., 1.] {
        // Sweep the lamp surround up into the corner. The shared optics
        // rise out of the dark reveal beneath an amber eyebrow.
        let mask = |x: f64, y| [s * x, y, 2.498];
        quad(
            k,
            SHADE,
            [mask(0.503, 0.648), mask(0.727, 0.648), mask(0.743, 0.937), mask(0.527, 0.909)],
            [0., 0., 1.],
        );
        end!(2.503, s * 0.628, 0.881, 0.172, 0.024, 0xea9138, 0.29);
        end!(2.567, s * 0.607, 0.353, 0.175, 0.085, TRIM);
        end!(2.570, s * 0.607, 0.366, 0.137, 0.047, 0xe2eef3, 0.46);

        // At the foot of the screen the finish adds a short convex arc.
        // Keep blade and arm on the same shallow plane as the lower pane.
        let wipe = |dx: f64, y: f64, lift: f64| {
            let x = s * 0.314 + dx;
            let z = 2.386 - (y - 1.121) * 0.521 / 0.724;
            let u = (x / 0.715).abs();
            let setback = 0.020 * ((u - 0.2).max(0.) + (u - 0.6).max(0.));
            [x, y, z - setback + lift]
        };
        let blade = |x| [wipe(x, 1.201 + x * 0.055, 0.010), wipe(x, 1.214 + x * 0.055, 0.010)];
        let [a, d] = blade(-0.270);
        let [b, c] = blade(0.270);
        let [m, n] = blade(0.);
        panel!(a, m, n, d, RUBBER);
        panel!(m, b, c, n, RUBBER);
        panel!(
            wipe(0.194, 1.124, 0.014),
            wipe(0.239, 1.124, 0.014),
            wipe(0.020, 1.211, 0.014),
            wipe(-0.018, 1.211, 0.014),
            TRIM
        );
    }
}

fn door(k: &RoadKit, s: f64) {
    kit_macros!(k);
    let outward = [s, 0., 0.];
    // Match the skin even on the step from the vertical panel to the
    // shoulder. The rear edge of the door aligns with the B pillar.
    let skin = |z: f64, y: f64| {
        let mut width = BODY[7][1];
        for step in BODY.windows(2) {
            let [a, b] = [step[0], step[1]];
            if y <= b[0] {
                width = a[1] + (b[1] - a[1]) * (y - a[0]) / (b[0] - a[0]);
                break;
            }
        }
        [s * (width + 0.003), y, z]
    };
    for (z, low) in [(0.923, 0.380), (2.211, 0.492)] {
        for rows in BODY[1..].windows(2) {
            let y = rows[0][0].max(low);
            let h = rows[1][0];
            if y < h {
                quad(
                    k,
                    TRIM,
                    [skin(z - 0.005, y), skin(z + 0.005, y), skin(z + 0.005, h), skin(z - 0.005, h)],
                    outward,
                );
            }
        }
    }
    // The door's lower cut goes around the arch. Endpoints land on
    // short horizontal returns either side of the wheel.
    let rim = |i: usize, r: f64| {
        let angle = 0.14 + (2.70 - 0.14) * i as f64 / 12.;
        skin(FRONT - r * js::cos(angle), RF + r * js::sin(angle))
    };
    let cut = |i| [rim(i, 0.404), rim(i, 0.414)];
    let [a, b] = cut(0);
    quad(k, TRIM, [skin(0.923, 0.375), a, b, skin(0.923, 0.385)], outward);
    for i in 0..12 {
        let [a, b] = cut(i);
        let [c, d] = cut(i + 1);
        quad(k, TRIM, [a, c, d, b], outward);
    }
    let [a, b] = cut(12);
    quad(k, TRIM, [a, skin(2.211, 0.487), skin(2.211, 0.497), b], outward);

    // Stamped shoulder, pull handle and step with anti-slip bars.
    quad(
        k,
        ZINC,
        [skin(0.549, 1.056), skin(2.247, 1.056), skin(2.247, 1.065), skin(0.549, 1.065)],
        outward,
    );
    quad(
        k,
        SHADE,
        [skin(0.988, 0.950), skin(1.172, 0.950), skin(1.172, 1.011), skin(0.988, 1.011)],
        outward,
    );
    bevel(k, false, TRIM, [s * 0.878, 0.995, 1.078], [0.033, 0.029, 0.167], 0.010);
    side!(s * 0.897, 1.078, 0.996, 0.128, 0.005, ZINC);
    side!(s * 0.874, 2.269, 0.834, 0.071, 0.028, 0xe8a445, 0.21);
    bevel(k, false, TRIM, [s * 0.857, 0.326, 1.996], [0.104, 0.043, 0.413], 0.026);
    for z in [1.866, 1.931, 1.996, 2.061, 2.126] {
        bevel(k, false, STEEL, [s * 0.875, 0.351, z], [0.059, 0.007, 0.029], 0.);
    }
    // Vent behind the rear cut of the door and rain lip above the glass.
    for y in [0.806, 0.832, 0.858, 0.884] {
        side!(s * 0.873, 0.686, y, 0.191, 0.013, TRIM);
    }
    bevel(k, false, TRIM, [s * 0.747, 1.849, 1.188], [0.027, 0.018, 1.164], 0.006);
}

// Open load space. The same 40 mm leaves close at the corners in both
// views, with the guard carried by the fixed wall at the cab end.
fn platform(k: &RoadKit, distant: bool) {
    kit_macros!(k);
    bevel(k, distant, ZINC, [0., DECK - 0.052, MID], [1.710, 0.104, LENGTH], 0.);
    for s in [-1., 1.] {
        if distant {
            bevel(k, true, PAINT, [s * 0.835, DECK + 0.1775, MID], [0.040, 0.355, LENGTH - 0.080], 0.);
            bevel(k, true, PAINT, [0., DECK + 0.1775, MID + s * 1.410], [1.710, 0.355, 0.040], 0.);
        } else {
            gate(k, [s * 0.815, MID], [s, 0.], LENGTH - 0.080);
            gate(k, [0., MID + s * 1.390], [0., s], 1.710);
        }
        bevel(k, distant, PAINT, [s * 0.740, 1.455, 0.297], [0.062, 0.640, 0.070], 0.009);
    }
    bevel(k, distant, PAINT, [0., 1.807, 0.297], [1.542, 0.064, 0.070], 0.009);
    bevel(k, distant, PAINT, [0., 1.222, 0.297], [1.418, 0.174, 0.036], 0.);
    if distant {
        return;
    }
    // Vertical tubes, upper tie bar and two pressed corner gussets.
    for x in [-0.360, 0., 0.360] {
        bevel(k, false, STEEL, [x, 1.542, 0.297], [0.026, 0.466, 0.032], 0.);
    }
    bevel(k, false, ZINC, [0., 1.587, 0.274], [1.466, 0.031, 0.021], 0.);
    for s in [-1., 1.] {
        let tab = |x: f64, y| [s * x, y, 0.259];
        quad(
            k,
            STEEL,
            [tab(0.663, 1.643), tab(0.741, 1.643), tab(0.741, 1.806), tab(0.535, 1.806)],
            [0., 0., -1.],
        );
        end!(0.336, s * 0.731, 1.756, 0.028, 0.052, ZINC);
        for y in [1.186, 1.242] {
            // The rear face looks towards -Z although the shield sits at +Z.
            let stamped = |x: f64, h| [s * x, h, 0.277];
            quad(
                k,
                ZINC,
                [
                    stamped(0.024, y),
                    stamped(0.655, y),
                    stamped(0.655, y + 0.012),
                    stamped(0.024, y + 0.012),
                ],
                [0., 0., -1.],
            );
        }
    }
    // Raised longitudinal flutes with tapered flanks, terminating inside
    // the two end boards. Their crests catch light even from a high eye.
    for j in -7..=7 {
        let x = 0.105 * f64::from(j);
        let section = [(-0.034, 0.), (-0.020, 0.010), (0.020, 0.010), (0.034, 0.)];
        for (i, edge) in section.windows(2).enumerate() {
            let at = |(dx, h): (f64, f64), s: f64| [x + dx, DECK + h, MID + s * 1.390];
            quad(
                k,
                if i == 1 { 0xbbc3c7 } else { 0x717e88 },
                [at(edge[0], -1.), at(edge[1], -1.), at(edge[1], 1.), at(edge[0], 1.)],
                [0., 1., 0.],
            );
        }
    }
    for s in [-1., 1.] {
        // Hinges and individual tie eyes below the folded side sheet.
        for i in -2..=2 {
            let z = MID + f64::from(i) * 0.609;
            side!(s * 0.857, z, 0.707, 0.081, 0.124, STEEL);
            bevel(k, false, ZINC, [s * 0.859, 0.778, z], [0.021, 0.031, 0.119], 0.005);
            side!(s * 0.871, z, 0.778, 0.109, 0.006, CHROME);
            for d in [-0.026, 0.026] {
                side!(s * 0.857, z + d, 0.650, 0.012, 0.057, STEEL);
            }
            side!(s * 0.857, z, 0.640, 0.064, 0.010, STEEL);
        }
        for z in [-2.164, -0.056] {
            side!(s * 0.857, z, 0.701, 0.159, 0.053, TRIM);
            side!(s * 0.859, z, 0.707, 0.138, 0.041, 0xef9e30, 0.25);
        }
        // Rear pull latch on a stamped reinforcement and a separate
        // two-piece barrel hinge with a visible joint at the centre.
        bevel(k, false, STEEL, [s * 0.705, 0.990, -2.541], [0.116, 0.187, 0.023], 0.005);
        bevel(k, false, ZINC, [s * 0.705, 1.026, -2.558], [0.078, 0.037, 0.024], 0.006);
        end!(-2.571, s * 0.705, 1.027, 0.063, 0.008, CHROME);
        end!(-2.546, s * 0.488, 0.718, 0.103, 0.116, STEEL);
        for dx in [-0.042, 0.042] {
            bevel(k, false, ZINC, [s * 0.488 + dx, 0.780, -2.546], [0.078, 0.032, 0.028], 0.);
        }
        // Three side stays and rear corner markers pick out the height
        // and ends of the bed against either a pale or a dark cab.
        for z in [MID - 1.335, MID, MID + 1.335] {
            bevel(k, false, PAINT, [s * 0.854, 0.954, z], [0.016, 0.338, 0.042], 0.);
        }
        end!(-2.546, s * 0.805, 0.707, 0.067, 0.045, 0xc53524);
    }
}

// Sweep the outer skin between the two ends and close it against a
// straight inner wall. Local depth is measured outwards from that wall.
fn gate(k: &RoadKit, [x, z]: [f64; 2], [nx, nz]: [f64; 2], length: f64) {
    let at = |s: f64, h: f64, d: f64| [x + nx * d + nz * s * length / 2., DECK + h, z + nz * d - nx * s * length / 2.];
    let edge = |a, b, c, d, ink, normal| quad(k, ink, [at(-1., a, b), at(1., a, b), at(1., c, d), at(-1., c, d)], normal);
    edge(0., 0., 0.355, 0., PAINT, [-nx, 0., -nz]);
    edge(0.355, 0., 0.355, 0.040, ZINC, [0., 1., 0.]);
    let profile = [
        (0., 0.040),
        (0.070, 0.040),
        (0.087, 0.027),
        (0.114, 0.027),
        (0.128, 0.040),
        (0.206, 0.040),
        (0.223, 0.027),
        (0.250, 0.027),
        (0.264, 0.040),
        (0.311, 0.040),
        (0.317, 0.033),
        (0.327, 0.040),
        (0.355, 0.040),
    ];
    for (i, w) in profile.windows(2).enumerate() {
        let ((a, b), (c, d)) = (w[0], w[1]);
        let paint = match i {
            9 => STEEL,
            10 => ZINC,
            _ => PAINT,
        };
        edge(a, b, c, d, paint, [nx, 0., nz]);
        for s in [-1., 1.] {
            quad(
                k,
                PAINT,
                [at(s, a, 0.), at(s, a, b), at(s, c, d), at(s, c, 0.)],
                [nz * s, 0., -nx * s],
            );
        }
    }
}

// A sprung ladder frame, clear of the inner tyres on the small dual
// rear axle. The single distant beam hides the same volume in silhouette.
fn frame(k: &RoadKit, distant: bool) {
    kit_macros!(k);
    bevel(k, distant, TRIM, [0., 0.562, -2.494], [1.646, 0.228, 0.130], 0.012);
    if distant {
        bevel(k, true, STEEL, [0., 0.488, -1.007], [1.052, 0.376, 2.879], 0.);
        for s in [-1., 1.] {
            bevel(k, true, RUBBER, [s * 0.697, 0.392, REAR - 0.347], [0.332, 0.558, 0.019], 0.);
        }
        return;
    }
    for (y, z) in [(0.507, 2.564), (0.575, -2.562)] {
        bevel(k, false, SHADE, [0., y, z], [0.557, 0.133, 0.018], 0.004);
    }
    // The shaft lands 24 mm inboard of the inner tyre, at x=0.526.
    bevel(k, false, STEEL, [0., RR, REAR], [1.052, 0.089, 0.115], 0.020);
    bevel(k, false, TRIM, [0., RR, REAR], [0.283, 0.188, 0.247], 0.091);
    for z in [-2.301, -1.648, -0.882, 0.198] {
        bevel(k, false, ZINC, [0., 0.648, z], [1.536, 0.056, 0.082], 0.);
    }
    for s in [-1., 1.] {
        let x = s * 0.414;
        bevel(k, false, STEEL, [x, 0.525, -1.002], [0.097, 0.196, 2.899], 0.);
        bevel(k, false, SHADE, [x, 0.345, REAR], [0.072, 0.052, 1.046], 0.);
        bevel(k, false, STEEL, [x, 0.383, REAR], [0.072, 0.024, 0.646], 0.);
        for z in [REAR - 0.484, REAR + 0.484] {
            bevel(k, false, STEEL, [x, 0.407, z], [0.084, 0.120, 0.056], 0.);
        }
        bevel(k, false, TRIM, [x, 0.350, REAR], [0.091, 0.112, 0.102], 0.);
        end!(-2.561, s * 0.789, 0.557, 0.038, 0.092, 0xf19a2f, 0.31);
        splash(k, s);
    }
    // Steel locker on one side, strapped tank on the other.
    bevel(k, false, STEEL, [0.627, 0.469, -0.305], [0.346, 0.264, 0.708], 0.026);
    side!(0.802, -0.305, 0.357, 0.629, 0.210, ZINC);
    side!(0.805, -0.305, 0.487, 0.117, 0.046, TRIM);
    side!(0.807, -0.305, 0.507, 0.092, 0.018, CHROME);
    bevel(k, false, SHADE, [-0.621, 0.441, -0.302], [0.339, 0.303, 0.829], 0.073);
    for z in [-0.549, -0.055] {
        bevel(k, false, ZINC, [-0.621, 0.441, z], [0.349, 0.314, 0.039], 0.);
    }
}

// Bent splash tray over both rear tyres. Its underside follows a radius
// of 328 mm, leaving over 46 mm even halfway along each facet.
fn splash(k: &RoadKit, s: f64) {
    kit_macros!(k);
    let point = |x: f64, r: f64, i: usize| {
        let a = -1.385 + 2.770 * i as f64 / 10.;
        [s * x, RR + r * js::cos(a), REAR + r * js::sin(a)]
    };
    for i in 0..10 {
        let a = |x, r| point(x, r, i);
        let b = |x, r| point(x, r, i + 1);
        let n = a(0., 1.);
        let up = [0., n[1] - RR, n[2] - REAR];
        for (radius, ink, normal) in [(0.328, RUBBER, up.map(|v| -v)), (0.343, STEEL, up)] {
            quad(
                k,
                ink,
                [a(0.527, radius), a(0.865, radius), b(0.865, radius), b(0.527, radius)],
                normal,
            );
        }
        for (x, dir) in [(0.527, -s), (0.865, s)] {
            quad(k, TRIM, [a(x, 0.328), a(x, 0.343), b(x, 0.343), b(x, 0.328)], [dir, 0., 0.]);
        }
    }
    for (i, dir) in [(0, -1.), (10, 1.)] {
        quad(
            k,
            TRIM,
            [
                point(0.527, 0.328, i),
                point(0.865, 0.328, i),
                point(0.865, 0.343, i),
                point(0.527, 0.343, i),
            ],
            [0., -1., dir],
        );
        bevel(k, false, STEEL, [s * 0.697, 0.612, REAR + dir * 0.211], [0.282, 0.128, 0.044], 0.);
    }
    bevel(k, false, RUBBER, [s * 0.697, 0.241, REAR - 0.331], [0.326, 0.268, 0.016], 0.);
    end!(REAR - 0.341, s * 0.697, 0.291, 0.299, 0.025, ZINC);
    end!(REAR - 0.341, s * 0.697, 0.129, 0.274, 0.009, STEEL);
}

#[test]
fn flatbed_dimensions_contacts_and_budget() {
    let truck = RoadVehicle::Truck;
    let spec = super::spec(truck);
    // Every side row, even above the opening, is split at the axle.
    for [_, _, rear, nose, rf, rr] in BODY {
        assert!(rear + rr < FRONT - RF - 0.045 && nose - rf > FRONT + RF + 0.045);
    }
    // Check the chords as well as the vertices. Each tray panel is an
    // extrusion along X, so it projects to a segment in the wheel plane.
    let guard = road_kit(false, false);
    splash(&guard, 1.);
    let panel = guard.complete();
    for face in panel.indices.chunks_exact(3) {
        for i in 0..3 {
            let a = panel.vertices[face[i] as usize].p();
            let b = panel.vertices[face[(i + 1) % 3] as usize].p();
            let (y, z) = (a.y - RR, a.z - REAR);
            let (dy, dz) = (b.y - a.y, b.z - a.z);
            let t = (-(y * dy + z * dz) / (dy * dy + dz * dz).max(1e-12)).clamp(0., 1.);
            assert!((y + t * dy).hypot(z + t * dz) >= RR + 0.045 - 1e-6, "guard {a:?} {b:?}");
        }
    }
    for distant in [false, true] {
        // Check the final shared path, including the near bow and UV weld.
        let g = super::road_body(truck, distant, None);
        let count = g.indices.len() / 3;
        assert!(
            count > 0 && count <= spec.budget[usize::from(distant)],
            "distant={distant} triangles={count}"
        );
        let points = || g.vertices.iter().map(|v| v.p());
        let roof = points().map(|p| p.y).fold(0., f64::max);
        assert!((roof - 1.970).abs() < 0.004, "roof={roof}");
        assert!(points().all(|p| p.y >= -1e-6 && p.x.abs() <= 1.004 && p.z.abs() <= 2.5776));
        for s in [-1., 1.] {
            assert!(points().any(|p| (p.z * s - 2.5775).abs() < 0.005));
            for [z, _] in spec.axles {
                let contact =
                    |lo: f64, hi: f64| points().any(|p| (p.z - z).abs() < 1e-5 && p.y.abs() < 1e-5 && (lo..hi).contains(&(s * p.x)));
                assert!(contact(0.54, 0.861), "missing contact {s}/{z}");
                if !distant && z < 0. {
                    assert!(contact(0.55, 0.695) && contact(0.715, 0.860), "dual contact {s}");
                }
            }
            let end = MID + s * LENGTH / 2.;
            assert!(points().any(|p| (p.z - end).abs() < 1e-5 && (p.y - DECK).abs() < 1e-5));
        }
        // Open load space up to the guard's two rear gussets at Z=0.259.
        assert!(points().all(|p| p.x.abs() >= 0.814 || p.z <= BACK + 0.041 || p.z >= 0.258 || p.y <= DECK + 0.011));
    }
}

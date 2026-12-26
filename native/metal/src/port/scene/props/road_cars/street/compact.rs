//! Five-door city hatch. The short rear overhang leaves the passenger doors
//! curving around the wheel wells. Dimensions are estimates in metres.
//! Front corner: https://data.si.re.kr/photo/06P02611Db60000
//! Rear silhouette: https://data.si.re.kr/photo/06W00206Ca10000
use super::*;

const AXLES: [f64; 2] = [-1.270, 1.100];
const RADIUS: f64 = 0.290;
const OUTER: f64 = 0.781;
const TYRE: f64 = 0.170;
const STOP: Point = [0.584, 0.743, -1.785];
const B_PILLAR: f64 = -0.180;

// Y, half width, tail, nose, front and rear corner radii. Preserve a flat
// brake lamp seat right up to the fold under the rear window.
const BODY: [[f64; 6]; 10] = [
    [0.150, 0.734, -1.695, 1.680, 0.139, 0.069],
    [0.290, 0.766, -1.769, 1.765, 0.145, 0.108],
    [0.365, 0.778, -1.776, 1.769, 0.138, 0.109],
    [0.505, 0.787, -1.776, 1.769, 0.125, 0.112],
    [0.625, 0.790, -1.776, 1.769, 0.108, 0.106],
    [0.670, 0.788, -1.776, 1.766, 0.109, 0.104],
    [0.763, 0.779, -1.776, 1.590, 0.128, 0.099],
    [0.852, 0.765, -1.776, 1.398, 0.128, 0.087],
    [0.873, 0.767, -1.766, 1.351, 0.121, 0.086],
    [0.932, 0.748, -1.710, 1.220, 0.092, 0.084],
];

// Keep the rear screen steep and the front pillar raked. The upper edge
// of the quarter light turns in just before the roof ends.
const CABIN: [[f64; 6]; 6] = [
    [0.932, 0.733, -1.675, 0.913, -1.293, 0.722],
    [1.052, 0.717, -1.646, 0.798, -1.315, 0.618],
    [1.258, 0.681, -1.563, 0.548, -1.246, 0.368],
    [1.389, 0.638, -1.482, 0.358, -1.150, 0.180],
    [1.446, 0.599, -1.415, 0.257, -1.040, 0.069],
    [1.508, 0.503, -1.260, 0.015, 0., 0.],
];

pub(super) fn build(k: &RoadKit, distant: bool) {
    let wells = AXLES.map(|z| [z, RADIUS, OUTER - TYRE - 0.024]);
    // The upper rear fold backs the tall lamps even at a distance.
    let low = [BODY[0], BODY[1], BODY[4], BODY[5], BODY[7], BODY[9]];
    common::arched_body(k, distant, PAINT, if distant { &low[..] } else { &BODY[..] }, &wells);
    finish::cabin(k, distant, &CABIN, &[B_PILLAR]);
    for z in AXLES {
        running::axle(k, distant, z, RADIUS, OUTER, TYRE, wheels::WheelKind::Alloy);
    }
    for s in [-1., 1.] {
        finish::head(k, distant, [s * 0.553, 0.585, 1.783], 0.226, 0.150);
        finish::tail(k, distant, [s * STOP[0], STOP[1], STOP[2]], 0.170, 0.222);
        parts::mirror(k, distant, [s * 0.850, 1.023, 0.625], [0.176, 0.099, 0.146]);
        if !distant {
            doors(k, s);
            corners(k, s);
        }
    }
    finish::plate(k, distant, [0., 0.407, 1.794], 11., 0.520, 0.110);
    finish::plate(k, distant, [0., 0.542, -1.792], 11., 0.520, 0.110);
    kit_macros!(k);
    panel!(
        [-0.433, 0.279, 1.771],
        [0.433, 0.279, 1.771],
        [0.374, 0.477, 1.773],
        [-0.374, 0.477, 1.773],
        0xabb5bf,
        0.,
        18.
    );
    end!(1.774, 0., 0.552, 0.666, 0.079, TRIM);
    if !distant {
        common::bevel(k, false, TRIM, [0., 0.407, 1.774], [0.541, 0.130, 0.024], 0.008);
        common::bevel(k, false, TRIM, [0., 0.542, -1.775], [0.542, 0.128, 0.022], 0.007);
        end!(1.777, 0., 0.611, 0.662, 0.012, CHROME);
        for i in 0..4 {
            let t = f64::from(i);
            end!(1.775, 0., 0.305 + t * 0.047, 0.828 - t * 0.028, 0.008, 0x47505a);
        }
        bonnet(k);
        hatch(k);
        wipers(k);
    }
}

// At each body section from the sill upwards, rear and front door edges in Z.
const CUTS: [[f64; 2]; 9] = [
    [-0.862, 0.689],
    [-0.881, 0.707],
    [-0.942, 0.714],
    [-1.046, 0.719],
    [-1.108, 0.724],
    [-1.220, 0.731],
    [-1.285, 0.732],
    [-1.290, 0.731],
    [-1.293, 0.722],
];

fn doors(k: &RoadKit, s: f64) {
    let normal = [s, 0., 0.];
    for (i, pair) in CUTS.windows(2).enumerate() {
        let section = |j: usize, z: f64| {
            let [y, x, ..] = BODY[1 + i + j];
            [[s * (x + 0.0025), y, z - 0.004], [s * (x + 0.0025), y, z + 0.004]]
        };
        for [z, t] in [[pair[0][0], pair[1][0]], [B_PILLAR, B_PILLAR], [pair[0][1], pair[1][1]]] {
            let [a, b] = section(0, z);
            let [d, c] = section(1, t);
            common::quad(k, 0x3a4045, [a, b, c, d], normal);
        }
    }
    kit_macros!(k);
    side!(s * 0.769, -0.0865, 0.287, 1.551, 0.009, TRIM);
    // The narrow lower return shades the door without covering either arch.
    common::quad(
        k,
        TRIM,
        [
            [s * 0.745, 0.177, -0.897],
            [s * 0.745, 0.177, 0.726],
            [s * 0.761, 0.246, 0.711],
            [s * 0.761, 0.246, -0.881],
        ],
        normal,
    );
    for z in [-1.023, -0.024] {
        side!(s * 0.783, z, 0.763, 0.154, 0.040, 0x495059);
        common::bevel(k, false, PAINT, [s * 0.785, 0.797, z], [0.033, 0.029, 0.169], 0.010);
        side!(s * 0.803, z, 0.798, 0.130, 0.006, CHROME);
    }
}

fn corners(k: &RoadKit, s: f64) {
    kit_macros!(k);
    // Lower round driving lights, distinct from the headlamp reflectors.
    oval!(s * 0.554, 0.353, 1.772, 0.091, 0.077, TRIM);
    oval!(s * 0.554, 0.353, 1.776, 0.056, 0.055, CHROME);
    oval!(s * 0.554, 0.353, 1.779, 0.044, 0.043, 0xc5dae2, 0.28);
    end!(-1.778, s * 0.563, 0.333, 0.143, 0.028, 0xa5242f, 0.15);
    // Follow the body facets as the lenses narrow around the corners.
    for (paint, face, path) in [
        (
            0xa9c0cc,
            1.,
            [
                (0.662, 1.776, 0.565, 0.656),
                (0.738, 1.761, 0.581, 0.657),
                (0.782, 1.719, 0.603, 0.662),
                (0.794, 1.660, 0.638, 0.670),
            ],
        ),
        (
            0x9e202d,
            -1.,
            [
                (0.665, -1.782, 0.657, 0.840),
                (0.739, -1.769, 0.676, 0.829),
                (0.775, -1.738, 0.707, 0.815),
                (0.784, -1.679, 0.747, 0.794),
            ],
        ),
    ] {
        for segment in path.windows(2) {
            let (x, z, l, h) = segment[0];
            let (u, v, a, b) = segment[1];
            common::quad(k, paint, [[s * x, l, z], [s * u, a, v], [s * u, b, v], [s * x, h, z]], [s, 0., face]);
        }
    }
}

// Crown the short bonnet between the outer press lines. The crown tapers
// back into the shell at the scuttle and just above the two lamps.
const BONNET: [[f64; 2]; 6] = [
    [0.391, 0.000],
    [0.443, 0.019],
    [0.484, 0.016],
    [0.495, 0.015],
    [0.531, 0.009],
    [0.568, 0.000],
];

fn bonnet(k: &RoadKit) {
    for s in [-1., 1.] {
        let strip = |j: usize| {
            // The last strip continues over the cap, behind the front axle.
            let (y, z) = if j == BONNET.len() - 1 {
                (CABIN[0][0], CABIN[0][3] + 0.027)
            } else {
                (BODY[j + 5][0], BODY[j + 5][3])
            };
            let [w, rise] = BONNET[j];
            [
                [0., y + rise + 0.003, z],
                [s * w * 0.68, y + rise * 0.69 + 0.003, z],
                [s * w, y + 0.003, z],
            ]
        };
        for i in 0..BONNET.len() - 1 {
            let (a, b) = (strip(i), strip(i + 1));
            for j in 0..2 {
                common::quad(k, PAINT, [a[j], a[j + 1], b[j + 1], b[j]], [0., 1., 0.]);
            }
            let edge = |[x, y, z]: Point| [[x, y, z], [x + s * 0.008, y - 0.004, z]];
            let [l, r] = edge(a[2]);
            let [u, v] = edge(b[2]);
            common::quad(k, 0x454d52, [l, r, v, u], [0., 1., 0.]);
        }
        for (i, face) in [(0, 1.), (BONNET.len() - 1, -1.)] {
            let [[x, y, z], _, [w, _, _]] = strip(i);
            common::quad(k, TRIM, [[x, y - 0.004, z], [w, y - 0.004, z], [w, y, z], [x, y, z]], [0., 0., face]);
        }
    }
}

fn hatch(k: &RoadKit) {
    kit_macros!(k);
    // The hatch opens above the bumper. Both tall lamps remain on the body.
    end!(-1.779, 0., 0.420, 0.925, 0.008, TRIM);
    for s in [-1., 1.] {
        for i in 3..9 {
            let edge = |j: usize| {
                let [y, _, z, ..] = BODY[j];
                let x = s * [0.462, 0.479, 0.481, 0.483, 0.487, 0.504, 0.560][j - 3];
                [[x - 0.004, y, z - 0.003], [x + 0.004, y, z - 0.003]]
            };
            let [a, b] = edge(i);
            let [d, c] = edge(i + 1);
            common::quad(k, TRIM, [a, b, c, d], [0., 0., -1.]);
        }
        end!(-1.779, s * 0.462, 0.428, 0.008, 0.077, TRIM);
    }
    common::bevel(k, false, TRIM, [0., 0.676, -1.777], [0.291, 0.042, 0.025], 0.007);
    end!(-1.791, 0., 0.683, 0.278, 0.009, CHROME);
    common::bevel(k, false, PAINT, [0., 1.456, -1.399], [1.062, 0.037, 0.172], 0.037);
    end!(-1.487, 0., 1.445, 0.342, 0.019, 0xa81e29);
}

fn wipers(k: &RoadKit) {
    // Follow both the pitch and lateral facets of the first pane. Each
    // blade crosses the folds at 20% and 60% of the screen half-width.
    for (face, span, y) in [
        (1., [-0.570, -0.380, -0.126, -0.073], 0.957),
        (1., [-0.055, 0.126, 0.380, 0.560], 0.957),
        (-1., [-0.090, 0.126, 0.380, 0.466], 0.985),
    ] {
        let (i, depth) = if face > 0. { (3, 0.024) } else { (2, 0.016) };
        let pane = |x: f64, y: f64, gap| {
            let t = (y - CABIN[0][0]) / (CABIN[1][0] - CABIN[0][0]);
            let at = |j: usize| CABIN[0][j] * (1. - t) + CABIN[1][j] * t;
            let u = x.abs() / (0.87 * at(1));
            let bow = ((u - 0.2).max(0.) + (u - 0.6).max(0.)) * depth / 1.2;
            [x, y, at(i) + face * (gap - bow)]
        };
        let height = |x| y + 0.024 * (x - span[0]) / (span[3] - span[0]);
        let normal = [0., 0., face];
        for pair in span.windows(2) {
            let edge = |x| [pane(x, height(x), 0.005), pane(x, height(x) + 0.014, 0.005)];
            let [a, b] = edge(pair[0]);
            let [c, d] = edge(pair[1]);
            common::quad(k, RUBBER, [a, c, d, b], normal);
        }
        let x = (span[0] + span[3]) * 0.5;
        let root = x + 0.104;
        common::quad(
            k,
            TRIM,
            [
                pane(root - 0.013, CABIN[0][0], 0.007),
                pane(root + 0.013, CABIN[0][0], 0.007),
                pane(x + 0.010, height(x) + 0.008, 0.009),
                pane(x - 0.010, height(x) + 0.008, 0.009),
            ],
            normal,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_door_clearance() {
        // Above each well, arched_body still splits the flank at the axle.
        // Below it, leave room for the complete opening and its trim.
        for [y, _, tail, nose, front_r, rear_r] in BODY {
            let margin = if y < 2. * RADIUS + 0.045 { RADIUS + 0.045 + 0.015 } else { 0. };
            assert!(
                tail + rear_r < AXLES[0] - margin && nose - front_r > AXLES[1] + margin,
                "reversed flank at {y}"
            );
        }
        for (row, [width, _]) in BODY[5..].iter().zip(BONNET) {
            assert!(width + 0.008 < row[1] - row[4], "bonnet edge outside the nose at {}", row[0]);
        }
        assert!(CABIN[0][3] + 0.027 < BODY[9][3] - BODY[9][4]);
        // Nearest point of each seam segment to the corresponding axle,
        // including the spaces between the corners of the pressing.
        for (rows, cuts) in BODY[1..].windows(2).zip(CUTS.windows(2)) {
            let y = rows[0][0] - RADIUS;
            let dy = rows[1][0] - rows[0][0];
            for (i, z) in AXLES.into_iter().enumerate() {
                let a = cuts[0][i] - z;
                let dz = cuts[1][i] - cuts[0][i];
                let t = (-(a * dz + y * dy) / (dz * dz + dy * dy)).clamp(0., 1.);
                let gap = (a + t * dz).hypot(y + t * dy) - RADIUS;
                assert!(gap > 0.045 + 0.015 + 0.004, "door edge over arch at {z}, {y}");
            }
        }
        assert_eq!(CUTS[8], [CABIN[0][4], CABIN[0][5]]);
    }

    #[test]
    fn compact_hatch_geometry() {
        for distant in [false, true] {
            let k = road_kit(distant, false);
            build(&k, distant);
            let g = k.complete();
            let triangles = g.indices.len() / 3;
            let limit = if distant { 430 } else { 8000 };
            assert!((1..=limit).contains(&triangles), "{distant}: {triangles}");
            let mut top = 0.0_f64;
            for v in &g.vertices {
                let p = v.p();
                assert!(p.x.abs() < 0.97 && p.z.abs() < 1.795 && (-0.0001..1.509).contains(&p.y));
                top = top.max(p.y);
            }
            assert!((top - 1.508).abs() < 0.0001);
            for s in [-1., 1.] {
                for z in AXLES {
                    assert!(g.vertices.iter().any(|v| {
                        let p = v.p();
                        p.x * s > 0.60 && p.y.abs() < 0.0001 && (p.z - z).abs() < 0.0001
                    }));
                }
            }
        }
    }
}

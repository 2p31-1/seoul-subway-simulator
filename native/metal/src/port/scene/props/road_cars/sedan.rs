//! Korean compact and midsize four-doors. Dimensions are in metres, +Z points forward.
//! The fleet's brake overlays, lane allocation and body colour are external.
//! Public proportion studies, rounded for the existing wheel and lamp clearances:
//! https://www.hyundai.com/kr/ko/e/vehicles/sonata-taxi/intro
//! https://www.hyundai.com/contents/repn-car/catalog/the-new-avante-catalog.pdf#page=24
//! A short roof sign, upper windscreen indicator and separate fog lamps are
//! also visible in the Songnae taxi rank photographs (23859, 24862).
use super::wheels::WheelKind;
use super::*;

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Saloon,
    Taxi,
    Compact,
}

struct Shell {
    style: Style,
    // Nose of the painted bumper, and centre of the brake overlay.
    nose: f64,
    stop: Point,
    stop_width: f64,
    axle_z: [f64; 2],
}

type Row = [f64; 6];

pub(super) fn build(kit: &RoadKit, taxi: bool, distant: bool) {
    Shell {
        style: if taxi { Style::Taxi } else { Style::Saloon },
        nose: if taxi { 2.401 } else { 2.418 },
        stop: [0.644, 0.621, -2.383],
        stop_width: 0.455,
        axle_z: if taxi { [-1.415, 1.46] } else { [-1.42, 1.44] },
    }
    .emit(kit, distant);
}

pub(super) fn kia(kit: &RoadKit, distant: bool) {
    Shell {
        style: Style::Compact,
        // The brake plane belongs to the traffic slot. Shorten the forebody.
        nose: 2.230,
        stop: [0.705, 0.727, -2.465],
        stop_width: 0.31,
        axle_z: [-1.455, 1.285],
    }
    .emit(kit, distant);
}

// Right and left ends of a single press line. Keep the winding on reflection.
fn pair(kit: &RoadKit, [a, b, c, d]: [Point; 4], color: i32, light: f64) {
    let reflect = |[x, y, z]: Point| [-x, y, z];
    kit.panel(a, b, c, d, color, light, 0., 0.97, 0.03);
    kit.panel(reflect(b), reflect(a), reflect(d), reflect(c), color, light, 0., 0.97, 0.03);
}

impl Shell {
    fn inset(&self) -> f64 {
        if self.style == Style::Compact { 0.022 } else { 0. }
    }

    // The waist and fender are deliberately separate levels. The hood descends
    // over the front axle, leaving a shorter, higher, almost level rear deck.
    fn body(&self) -> [Row; 9] {
        let f = self.nose;
        let b = self.stop[2] + 0.024;
        let compact = self.style == Style::Compact;
        let cab = self.style == Style::Taxi;
        let mut rows = [
            [0.132, 0.857, b + 0.164, f - 0.131, 0.208, 0.202],
            [0.213, 0.892, b + 0.073, f - 0.040, 0.219, 0.222],
            [0.345, 0.914, b + 0.008, f, 0.231, 0.216],
            [0.538, 0.928, b, f, 0.198, 0.168],
            [0.644, 0.930, b, f - 0.019, 0.142, 0.135],
            [0.733, 0.927, b + if compact { 0.005 } else { 0.022 }, f - 0.122, 0.187, 0.131],
            [0.812, 0.919, b + 0.043, f - 0.417, 0.163, 0.167],
            [0.877, 0.914, b + 0.077, if cab { 1.716 } else { 1.645 }, 0.156, 0.159],
            [0.942, 0.876, b + if cab { 0.203 } else { 0.169 }, 1.256, 0.111, 0.129],
        ];
        if compact {
            for row in &mut rows {
                row[1] -= self.inset();
            }
            rows[7][3] = 1.488;
            rows[8][3] = 1.155;
        }
        rows
    }

    // y, half breadth, back glass, windscreen, rear and front side-light ends.
    // The taxi has a longer passenger roof and more upright rear quarter.
    fn cabin(&self) -> [Row; 6] {
        match self.style {
            Style::Taxi => [
                [0.942, 0.854, -1.804, 1.112, -1.376, 0.90],
                [1.038, 0.839, -1.688, 0.993, -1.401, 0.774],
                [1.211, 0.786, -1.436, 0.754, -1.223, 0.548],
                [1.341, 0.734, -1.173, 0.524, -0.986, 0.321],
                [1.391, 0.690, -1.015, 0.365, -0.801, 0.153],
                [1.445, 0.542, -0.815, 0.131, 0., 0.],
            ],
            Style::Saloon => [
                [0.942, 0.855, -1.926, 1.101, -1.365, 0.905],
                [1.038, 0.838, -1.744, 0.962, -1.435, 0.769],
                [1.211, 0.785, -1.435, 0.678, -1.217, 0.472],
                [1.332, 0.731, -1.132, 0.443, -0.916, 0.247],
                [1.39, 0.678, -0.929, 0.271, -0.726, 0.077],
                [1.452, 0.549, -0.711, 0.079, 0., 0.],
            ],
            Style::Compact => [
                [0.942, 0.837, -2.013, 0.984, -1.448, 0.789],
                [1.038, 0.819, -1.873, 0.839, -1.551, 0.652],
                [1.211, 0.759, -1.525, 0.556, -1.279, 0.355],
                [1.318, 0.704, -1.204, 0.331, -1.018, 0.148],
                [1.367, 0.654, -0.975, 0.166, -0.784, -0.042],
                [1.426, 0.522, -0.724, -0.042, 0., 0.],
            ],
        }
    }

    fn emit(&self, kit: &RoadKit, distant: bool) {
        let body = self.body();
        let cabin = self.cabin();
        let (radius, width) = if self.style == Style::Compact {
            (0.317, 0.214)
        } else {
            (0.334, 0.226)
        };
        let outer = body[4][1];
        let openings = self.axle_z.map(|z| [z, radius, outer - width - 0.024]);
        let low = [body[0], body[2], body[4], body[5], body[8]];
        let rows = if distant { &low[..] } else { &body[..] };
        common::arched_body(kit, distant, PAINT, rows, &openings);
        common::cabin(kit, distant, PAINT, &cabin, &[-0.216]);
        let wheel = match self.style {
            Style::Saloon => WheelKind::Alloy,
            Style::Taxi => WheelKind::Steel,
            Style::Compact => WheelKind::Sport,
        };
        for z in self.axle_z {
            wheels::axle(kit, distant, z, radius, outer, width, wheel);
        }
        self.fascia(kit, distant);
        if !distant {
            self.doors(kit, &body);
            self.deck(kit, &body);
            glazing(kit, &cabin);
        }
        if self.style == Style::Taxi {
            taxi(kit, distant, &cabin);
        }
    }

    fn fascia(&self, kit: &RoadKit, distant: bool) {
        kit_macros!(kit);
        let f = self.nose;
        let [tx, ty, b] = self.stop;
        let compact = self.style == Style::Compact;
        let cab = self.style == Style::Taxi;
        let plate = if cab { 13. } else { 11. };
        let (hx, hy, hw, hh) = match self.style {
            Style::Taxi => (0.674, 0.597, 0.294, 0.089),
            Style::Saloon => (0.658, 0.614, 0.337, 0.064),
            Style::Compact => (0.660, 0.623, 0.341, 0.053),
        };
        let inset = self.inset();
        let nose = f + 0.006;
        for s in [-1., 1.] {
            if !distant {
                // Carry the rectangular seats through each curved bumper corner.
                common::bevel(kit, false, TRIM, [s * hx, hy, nose - 0.055], [hw + 0.027, hh + 0.027, 0.084], 0.009);
                common::bevel(
                    kit,
                    false,
                    0x451b24,
                    [s * tx, ty, b + 0.061],
                    [self.stop_width + 0.025, 0.086, 0.098],
                    0.008,
                );
            }
            parts::head(kit, distant, [hx * s, hy, nose], hw, hh);
            parts::tail(kit, distant, [tx * s, ty, b], self.stop_width, if compact { 0.055 } else { 0.051 });
            parts::mirror(
                kit,
                distant,
                [(0.963 - inset) * s, 1.016, if compact { 0.635 } else { 0.745 }],
                [0.185, 0.104, 0.154],
            );
        }
        if !distant {
            common::bevel(kit, false, TRIM, [0., 0.417, b + 0.028], [0.536, 0.124, 0.022], 0.006);
        }
        parts::plate(kit, distant, [0., 0.415, f + 0.015], plate);
        parts::plate(kit, distant, [0., 0.417, b + 0.014], plate);

        // The lower intake leaves a strip of paint around the plate. Dark
        // pockets continue into the cheeks instead of one full-width lamp.
        let (bottom, top) = if cab {
            (0.345, 0.489)
        } else if compact {
            (0.564, 0.409)
        } else {
            (0.472, 0.462)
        };
        let inlet = [
            [-bottom, 0.303, f + 0.007],
            [bottom, 0.303, f + 0.007],
            [top, 0.605, f + 0.003],
            [-top, 0.605, f + 0.003],
        ];
        panel!(inlet[0], inlet[1], inlet[2], inlet[3], 0xb2b7bf, 0., 18.);
        if distant {
            return;
        }
        for j in 0..4 {
            let t = 0.12 + j as f64 * 0.235;
            let w = bottom + (top - bottom) * t;
            end!(
                f + 0.011 - 0.004 * t,
                0.,
                0.303 + 0.302 * t,
                2. * w,
                0.009,
                if cab { 0x8b9599 } else { 0x47505b }
            );
        }
        end!(f + 0.008, 0., 0.584, top * 1.97, 0.014, CHROME);
        panel!(
            [-0.552, 0.205, f - 0.032],
            [0.552, 0.205, f - 0.032],
            [0.468, 0.278, f - 0.011],
            [-0.468, 0.278, f - 0.011],
            TRIM
        );
        end!(f - 0.027, 0., 0.206, 1.02, 0.011, 0x63686b);
        pair(
            kit,
            [
                [0.543, 0.254, f - 0.018],
                [0.781, 0.290, f - 0.017],
                [0.803, 0.451, f + 0.003],
                [0.621, 0.387, f + 0.005],
            ],
            TRIM,
            0.,
        );
        pair(
            kit,
            [
                [0.589, 0.283, f - 0.006],
                [0.762, 0.313, f - 0.006],
                [0.758, 0.345, f + 0.008],
                [0.610, 0.325, f + 0.008],
            ],
            if cab { 0xe7f2ef } else { 0x8f9fac },
            if cab { 0.68 } else { 0. },
        );
        // Return the lenses around the bumper radii. The tail is deliberately
        // split at the boot lid. Only the fixed central area takes the overlay.
        let tip = hx + hw * 0.5;
        let wing = if compact { 0.404 } else { 0.303 };
        let outer = tx + 0.5 * self.stop_width;
        let lens = |[x, y, z]: Point, [u, v, p]: Point, h: f64, end_h: f64, col, lamp| {
            pair(kit, [[x, y, z], [u, v, p], [u, v + end_h, p], [x, y + h, z]], col, lamp);
        };
        lens(
            [tip - 0.014, hy - 0.067, nose - 0.011],
            [0.942 - inset, hy + 0.014, f - 0.142],
            0.119,
            0.082,
            TRIM,
            0.,
        );
        lens(
            [0.942 - inset, hy + 0.014, f - 0.142],
            [0.935 - inset, hy + 0.114, f - wing],
            0.082,
            0.019,
            TRIM,
            0.,
        );
        lens(
            [tip - 0.005, hy - 0.008, nose],
            [0.946 - inset, hy + 0.053, f - 0.142],
            0.032,
            0.029,
            0xf1f4e9,
            1.19,
        );
        lens(
            [0.946 - inset, hy + 0.053, f - 0.142],
            [0.938 - inset, hy + 0.119, f - wing],
            0.029,
            0.010,
            0xf1f4e9,
            1.12,
        );
        lens(
            [0.932 - inset, ty + 0.071, b + 0.441],
            [0.943 - inset, ty - 0.031, b + 0.177],
            0.026,
            0.093,
            0x431d25,
            0.,
        );
        lens(
            [0.943 - inset, ty - 0.031, b + 0.177],
            [outer - 0.013, ty - 0.054, b + 0.008],
            0.093,
            0.112,
            0x431d25,
            0.,
        );
        lens(
            [0.936 - inset, ty + 0.081, b + 0.435],
            [0.947 - inset, ty + 0.003, b + 0.177],
            0.012,
            0.032,
            0xd21b29,
            0.53,
        );
        lens(
            [0.947 - inset, ty + 0.003, b + 0.177],
            [outer - 0.004, ty - 0.018, b],
            0.032,
            0.038,
            0xd21b29,
            0.58,
        );
        for s in [-1., 1.] {
            end!(b + 0.021, s * 0.667, 0.287, 0.182, 0.036, 0xab212b, 0.34);
            end!(b + 0.018, s * 0.162, 0.492, 0.067, 0.014, 0xfff4df, 0.31);
        }
        end!(b + 0.020, 0., 0.478, 0.688, 0.021, 0x596165);
        end!(b + 0.051, 0., 0.203, 1.36, 0.067, TRIM);
        // Top of the lower diffuser follows the face as it sweeps rearward.
        panel!(
            [0.687, 0.242, b + 0.061],
            [-0.687, 0.242, b + 0.061],
            [-0.623, 0.292, b + 0.036],
            [0.623, 0.292, b + 0.036],
            TRIM
        );
    }

    fn doors(&self, kit: &RoadKit, rows: &[Row; 9]) {
        kit_macros!(kit);
        // Follow every fold of the pressing. The rear door turns away from
        // the edge of the wheel well before it meets the sill.
        let inset = self.inset();
        let mut paths = [
            [-1.411, -1.294, -1.187, -1.089, -0.999, -0.99, -0.963, -0.875],
            [-0.216, -0.217, -0.218, -0.218, -0.218, -0.218, -0.218, -0.218],
            [0.947, 0.956, 0.963, 0.969, 0.976, 0.981, 0.968, 0.895],
        ];
        if self.style == Style::Compact {
            paths[2] = [0.808, 0.83, 0.846, 0.857, 0.861, 0.854, 0.827, 0.758];
        }
        for path in paths {
            for (i, z) in path.windows(2).enumerate() {
                let [y, x, ..] = rows[7 - i];
                let [v, w, ..] = rows[8 - i];
                pair(
                    kit,
                    [
                        [x + 0.003, y, z[1] + 0.005],
                        [x + 0.003, y, z[1] - 0.005],
                        [w + 0.003, v, z[0] - 0.005],
                        [w + 0.003, v, z[0] + 0.005],
                    ],
                    0x42464b,
                    0.,
                );
            }
        }
        let edge = |[y, x, ..]: Row, z: f64| [x + 0.004, y, z];
        let run = |a: Row, b: Row, start: f64, end: f64, color| {
            pair(kit, [edge(a, start), edge(a, end), edge(b, end), edge(b, start)], color, 0.);
        };
        run(
            rows[0],
            rows[1],
            if self.style == Style::Compact { 0.912 } else { 1.036 },
            -1.008,
            0x313740,
        );
        run(rows[1], [0.225, 0.895 - inset, 0., 0., 0., 0.], 0.899, -0.893, 0x788085);
        // The shoulder line resolves as a narrow highlight above paired
        // body-colour handles and undercuts, below the black glass reveal.
        run(rows[7], [0.887, 0.909 - inset, 0., 0., 0., 0.], 1.302, -1.868, 0x889198);
        for z in [-1.025, -0.043] {
            pair(
                kit,
                [
                    [0.929 - inset, 0.747, z + 0.081],
                    [0.929 - inset, 0.747, z - 0.083],
                    [0.926 - inset, 0.799, z - 0.107],
                    [0.926 - inset, 0.799, z + 0.106],
                ],
                0x3f4347,
                0.,
            );
            for s in [-1., 1.] {
                common::bevel(kit, false, PAINT, [(0.934 - inset) * s, 0.782, z], [0.038, 0.031, 0.184], 0.010);
                side!(s * (0.955 - inset), z, 0.786, 0.147, 0.009, CHROME);
            }
        }
        // Front fender repeaters above the wheel return.
        for s in [-1., 1.] {
            side!(s * (0.928 - inset), 1.262, 0.764, 0.086, 0.024, 0x323640);
            side!(s * (0.931 - inset), 1.262, 0.769, 0.070, 0.012, 0xf4b26b);
        }
    }

    fn deck(&self, kit: &RoadKit, rows: &[Row; 9]) {
        kit_macros!(kit);
        // A pair of creases rise off the bonnet, tapering into the windscreen.
        // Each section stays inside the unrounded central portion of that row.
        for (i, slice) in rows[5..].windows(2).enumerate() {
            let ridge = |[y, _, _, z, ..]: Row, j: usize| {
                let x = 0.481 + 0.055 * j as f64;
                [[x - 0.060, y - 0.001, z], [x, y + 0.0045, z + 0.001], [x + 0.050, y - 0.001, z]]
            };
            let a = ridge(slice[0], i);
            let b = ridge(slice[1], i + 1);
            for j in 0..2 {
                pair(kit, [a[j], a[j + 1], b[j + 1], b[j]], PAINT, 0.);
            }
        }
        // A narrow turned edge and break line on the boot. Keep it clear of
        // the lower edge of the glass even on the shallower compact roofline.
        let z = rows[8][2];
        let lip = if self.style == Style::Compact { 0.065 } else { 0.029 };
        let [y, _, b, ..] = rows[7];
        let width = 0.719;
        let root = [width, y, b];
        let top = [0.681, 0.942 + lip, z - 0.10];
        let inner = [0.662, 0.942, z + 0.034];
        let flip = |[x, y, z]: Point| [-x, y, z];
        panel!(root, flip(root), flip(top), top, PAINT);
        panel!(inner, top, flip(top), flip(inner), PAINT);
        pair(kit, [root, top, inner, [0.730, 0.925, z + 0.038]], PAINT, 0.);
        let crease = |x, t: f64| [x, y + t * (top[1] - y), b + t * (top[2] - b) - 0.004];
        panel!(
            crease(0.635, 0.32),
            crease(-0.635, 0.32),
            crease(-0.636, 0.405),
            crease(0.636, 0.405),
            TRIM
        );
    }
}

// Linear interpolation of a point on the flat central portion of either screen.
// Near glass uses the fleet atlas (reflections and seat shadows). A second
// opaque seat mesh behind that surface cannot be seen in the fleet pass.
fn screen(a: Row, b: Row, front: bool, x: f64, t: f64, stand: f64) -> Point {
    let i = if front { 3 } else { 2 };
    [
        x,
        a[0] + (b[0] - a[0]) * t,
        a[i] + (b[i] - a[i]) * t + if front { stand } else { -stand },
    ]
}

fn glazing(kit: &RoadKit, c: &[Row; 6]) {
    kit_macros!(kit);
    for section in c[..5].windows(2) {
        let a = section[0];
        let b = section[1];
        // Quarter light and the narrow reveal on the bright roof rail.
        let strip = |row: Row, z: f64| [row[1] + 0.005, row[0], z];
        let divide = |row: Row| row[4] * 0.72 - 0.10;
        let (p, q) = (divide(a), divide(b));
        pair(
            kit,
            [strip(a, p + 0.016), strip(a, p - 0.016), strip(b, q - 0.016), strip(b, q + 0.016)],
            TRIM,
            0.,
        );
        pair(
            kit,
            [
                strip(a, a[4] - 0.006),
                strip(a, a[4] - 0.023),
                strip(b, b[4] - 0.023),
                strip(b, b[4] - 0.006),
            ],
            CHROME,
            0.,
        );
    }
    let [y, x, _, _, back, front] = c[0];
    pair(
        kit,
        [
            [x + 0.006, y, front + 0.036],
            [x + 0.006, y, back - 0.020],
            [x + 0.004, y + 0.011, back - 0.016],
            [x + 0.004, y + 0.011, front + 0.032],
        ],
        CHROME,
        0.,
    );
    // Two resting wipers, angled on the glass, and a short interior mirror.
    let front = |x, t| screen(c[0], c[1], true, x, t, 0.008);
    for x in [-0.642, -0.121] {
        panel!(
            front(x, 0.17),
            front(x + 0.656, 0.33),
            front(x + 0.659, 0.414),
            front(x + 0.001, 0.26),
            RUBBER
        );
        panel!(
            front(x + 0.177, 0.18),
            front(x + 0.391, 0.065),
            front(x + 0.422, 0.084),
            front(x + 0.216, 0.205),
            TRIM
        );
    }
    let mirror = |x, t| screen(c[3], c[4], true, x, t, 0.006);
    panel!(
        mirror(-0.106, 0.16),
        mirror(0.106, 0.16),
        mirror(0.097, 0.514),
        mirror(-0.097, 0.514),
        TRIM
    );
    panel!(
        mirror(-0.016, 0.514),
        mirror(0.016, 0.514),
        mirror(0.021, 0.94),
        mirror(-0.021, 0.94),
        TRIM
    );
    let rear = |x, t| screen(c[0], c[1], false, x, t, 0.007);
    panel!(rear(0.203, 0.16), rear(-0.203, 0.16), rear(-0.162, 0.451), rear(0.162, 0.451), TRIM);
    let red = |x, t| screen(c[0], c[1], false, x, t, 0.011);
    panel!(
        red(0.147, 0.237),
        red(-0.147, 0.237),
        red(-0.143, 0.368),
        red(0.143, 0.368),
        0x912329,
        0.24
    );
    aerial(kit, c[5]);
}

fn aerial(kit: &RoadKit, [y, _, z, ..]: Row) {
    kit_macros!(kit);
    let base = [0.033, y - 0.002, z + 0.017];
    let tip = [0.011, y + 0.073, z + 0.033];
    let nose = [0.022, y - 0.002, z + 0.208];
    let crown = [0.011, y + 0.052, z + 0.09];
    pair(kit, [nose, base, tip, crown], PAINT, 0.);
    let flip = |[x, y, z]: Point| [-x, y, z];
    panel!(base, flip(base), flip(tip), tip, PAINT);
    panel!(flip(nose), nose, crown, flip(crown), PAINT);
    panel!(flip(crown), crown, tip, flip(tip), PAINT);
    panel!(flip(base), base, nose, flip(nose), RUBBER);
}

fn marker(kit: &RoadKit, h: f64) {
    kit_macros!(kit);
    let base = h + 0.024;
    let cap = h + 0.137;
    let corner = |s: f64, front: f64, top: bool| -> Point {
        if top {
            [s * 0.185, cap, -0.307 + front * 0.071]
        } else {
            [s * 0.226, base, -0.307 + front * 0.095]
        }
    };
    let corners = |s: f64, f: f64| [corner(s, f, false), corner(s, f, true)];
    for f in [-1., 1.] {
        let [a, d] = corners(-f, f);
        let [b, e] = corners(f, f);
        panel!(a, b, e, d, 0xffffff, 0.67, 5.);
    }
    let [a, d] = corners(1., 1.);
    let [b, e] = corners(1., -1.);
    pair(kit, [a, b, e, d], PAINT, 0.);
    panel!([-d[0], cap, d[2]], d, e, [-e[0], cap, e[2]], 0xe6e4d3);
    panel!([-b[0], base, b[2]], b, a, [-a[0], base, a[2]], RUBBER);
}

fn taxi(kit: &RoadKit, distant: bool, c: &[Row; 6]) {
    kit_macros!(kit);
    let h = c[5][0];
    marker(kit, h);
    common::bevel(kit, distant, TRIM, [0., h + 0.011, -0.307], [0.466, 0.028, 0.202], 0.021);
    if distant {
        return;
    }
    // An upper red status board, flush with the passenger half of the screen.
    let p = |x, t| screen(c[2], c[3], true, x, t, 0.010);
    panel!(
        p(-0.374, 0.29),
        p(-0.162, 0.29),
        p(-0.162, 0.718),
        p(-0.374, 0.718),
        0xffffff,
        1.04,
        7.
    );
    // No dispatch company, telephone number or copied door advertisement.
    for side in [-1., 1.] {
        let low = |z| [side * 0.929, 0.446, z];
        let high = |z| [side * 0.934, 0.565, z];
        let (a, b) = (0.391 + side * 0.239, 0.391 - side * 0.239);
        panel!(low(a), low(b), high(b), high(a), 0xffffff, 0., 22.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v3;
    use std::collections::BTreeMap;

    #[test]
    fn roof_fittings_closed_and_outward() {
        for sign in [false, true] {
            let kit = road_kit(false, false);
            let centre = if sign {
                marker(&kit, 1.445);
                v3(0., 1.523, -0.307)
            } else {
                aerial(&kit, [1.452, 0.549, -0.711, 0.079, 0., 0.]);
                v3(0., 1.477, -0.636)
            };
            let mesh = kit.complete();
            let mut joins = BTreeMap::new();
            for face in mesh.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[face[i] as usize].p());
                assert!((b - a).cross(c - a).dot(a - centre) > 0., "inward roof fitting at {a:?}");
                for (p, q) in [(a, b), (b, c), (c, a)] {
                    let u = [p.x, p.y, p.z].map(f64::to_bits);
                    let v = [q.x, q.y, q.z].map(f64::to_bits);
                    joins.entry((u.min(v), u.max(v))).or_insert([0, 0])[usize::from(u > v)] += 1;
                }
            }
            assert_eq!(joins.len(), 18);
            assert!(joins.values().all(|pair| *pair == [1, 1]));
        }
    }
}

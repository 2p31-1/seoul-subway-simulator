//! src/train/photo/K4.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;
use crate::train::util::*;

// Dawonsys set 458. Front, side colours, light recesses and coupler cover:
// https://commons.wikimedia.org/wiki/File:서울교통공사_(신)458편성.jpg
// Roof curvature, marker lamps and glass perimeter on the sister set 454:
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_4954_seen_from_near_apartment_building.jpg
// The body dimensions come from the common shell. Contours are photo estimates.
const IVORY: f64 = rgb(0xf5f4f0);
const MASK: f64 = rgb(0x1c2530);
const SEAL: f64 = rgb(0x090e13);
const STEEL: f64 = rgb(0x787c7e);
/// Black glass around the clear part of the windscreen.
const GLOSS: f64 = rgb(0x0f151d);

/// Where the corner starts to curl back, from the centre line.
const CURL: f64 = 1.;
/// The corner measured along the skin, to the front jamb of the crew door.
const WRAP: f64 = 2.1;

/// The nose of set 458 is one moulding which reaches back to the crew door.
/// In plan each corner is a quarter of an ellipse, about 0.56 by 0.8 m, so the
/// black mask and the small slanted window turn with it. `c` runs along the
/// skin from the centre line, `y` is measured from the floor.
struct Skin {
    half: f64,
    floor: f64,
    front: f64,
    /// Front jamb of the crew door.
    jamb: f64,
}
impl Skin {
    fn new(f: &TrainSpec, g: &CarSpace) -> Self {
        Self { half: g.half, floor: f.floor, front: -f.length / 2. + 0.064, jamb: g.shoulder }
    }
    fn angle(c: f64) -> f64 {
        clamp((c - CURL) / (WRAP - CURL), 0., 1.) * js::PI / 2.
    }
    /// Distance from the centre line.
    fn x(&self, c: f64) -> f64 {
        js::min(c, CURL) + (self.half - CURL) * js::sin(Self::angle(c))
    }
    /// The inverse of `x`.
    fn along(&self, x: f64) -> f64 {
        js::min(x, CURL) + (WRAP - CURL) * 2. / js::PI * js::asin(clamp((x - CURL) / (self.half - CURL), 0., 1.))
    }
    fn at(&self, depth: f64, c: f64, y: f64) -> V {
        let q = js::abs(c);
        let (x, a) = (self.x(q), Self::angle(q));
        let lean = 0.19 * clamp(y / 2.6, 0., 1.) + 0.041 * clamp(-y / 0.225, 0., 1.);
        let reach = self.jamb - self.front - lean - 0.081;
        let z = self.front + lean + 0.081 * js::pow(x / self.half, 2.) + reach * (1. - js::cos(a));
        let (nx, nz) = (reach * js::sin(a), (self.half - CURL) * js::cos(a));
        let n = js::hypot(&[nx, nz]);
        let side = if c < 0. { -1. } else { 1. };
        [side * (x + depth * nx / n), self.floor + y, z - depth * nz / n]
    }
    /// By the distance along the car instead, for what is painted beside the door.
    fn beside(&self, side: f64, depth: f64, z: f64, y: f64) -> V {
        let (mut a, mut b) = (CURL, WRAP);
        for _ in 0..24 {
            let c = (a + b) / 2.;
            if self.at(0., c, y)[2] < z { a = c } else { b = c }
        }
        self.at(depth, side * a, y)
    }
}

/// Corners of the opening for the quarter window on the skin, clockwise from
/// the bottom at the windscreen. The front edge leans back with the pillar.
const QUARTER: [UV; 4] = [[1.43, 1.105], [1.805, 1.205], [1.868, 1.74], [1.6, 1.885]];
/// The same shape, `grow` further out all round, with round corners.
fn quarter(grow: f64, steps: f64) -> Vec<UV> {
    let middle = [0, 1].map(|k| QUARTER.iter().map(|p| p[k]).sum::<f64>() / 4.);
    let corner = QUARTER.map(|p| [0, 1].map(|k| p[k] + js::sign(p[k] - middle[k]) * grow));
    let mut out = vec![];
    for i in 0..4 {
        let (p, q, r) = (corner[(i + 3) % 4], corner[i], corner[(i + 1) % 4]);
        let toward = |t: UV| {
            let d = [t[0] - q[0], t[1] - q[1]];
            let k = 0.105 / js::hypot(&d);
            [q[0] + d[0] * k, q[1] + d[1] * k]
        };
        let (a, b) = (toward(p), toward(r));
        for j in js::range_to(0., steps) {
            let t = j / steps;
            out.push([0, 1].map(|k| (1. - t) * (1. - t) * a[k] + 2. * t * (1. - t) * q[k] + t * t * b[k]));
        }
    }
    out
}
/// From where to where an outline is open at a height.
fn span(outline: &[UV], y: f64) -> Option<UV> {
    let mut out: Option<UV> = None;
    for (i, p) in outline.iter().enumerate() {
        let q = outline[(i + 1) % outline.len()];
        if js::min(p[1], q[1]) <= y && y <= js::max(p[1], q[1]) {
            let c = if p[1] == q[1] { p[0] } else { mix(p[0], q[0], (y - p[1]) / (q[1] - p[1])) };
            out = Some(out.map_or([c, c], |[a, b]| [js::min(a, c), js::max(b, c)]));
        }
    }
    out
}

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    // The stainless sliding leaves are recessed and carry no painted bands.
    if js::abs(x) < f.width / 2. - 0.01 {
        return;
    }
    let side = js::sign(x);
    let S = side_at(x + side * 0.004);
    let b = f.floor;
    let crew = js::abs(z0 + f.length / 2. - 0.48) < 0.002;
    let bands = |a: f64, end: f64| {
        m.sheet(PAINT, rgb(0x244995), &S, a, b + 0.246, end, b + 0.492, None);
        m.sheet(PAINT, rgb(0xce3338), &S, a, b + 0.544, end, b + 0.6, None);
    };
    if crew {
        // `face` paints the moulding in front of the door.
        let door = z1 - 0.794;
        bands(z1 - 0.09, z1);
        // Rain gutter over the door. Its front end drops along the jamb.
        let P = |z: f64, y: f64| [x + 0.021 * side, b + y, z];
        m.tube(
            TRIM,
            rgb(0x45403e),
            &[P(door - 0.055, 1.48), P(door - 0.03, 1.72), P(door + 0.03, 1.858), P(door + 0.14, 1.893), P(door + 0.735, 1.893)],
            0.017,
            6.,
            false,
        );
        // Brushed-metal lower crew-door panel and header.
        let leaf = side_at(x - side * 0.009);
        m.sheet(ALLOY, STEEL, &leaf, door + 0.007, b - 0.025, z1 - 0.097, b + 0.778, None);
        m.sheet(ALLOY, STEEL, &leaf, door + 0.007, b + 1.698, z1 - 0.097, b + 1.837, None);
        // The body proper starts at a seam behind the door.
        m.sheet(RUBBER, rgb(0x55585a), &side_at(x + side * 0.0055), z1 - 0.006, b - 0.225, z1 + 0.002, b + 2.349, None);
        return;
    }
    bands(z0, z1);
    if z1 - z0 < 0.5 && z0 < 0. {
        let mid = (z0 + z1) * 0.5;
        m.sheet(PAINT, rgb(0x666d72), &S, z0, b + 1.58, z1, b + 1.868, None);
        m.sticker(INK, PLACARD.operator, &side_at(x + side * 0.008), mid, b + 0.936, -side * js::min(0.344, z1 - z0), 0.18);
    }
}

// Set 458 carries the last three digits on both sides of each cab.
fn cab_digits(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, side: f64, rear: bool) {
    let b = f.floor;
    let body = side_at(side * (g.half + 0.004));
    let skin = Skin::new(f, g);
    let S = |z: f64, y: f64| skin.beside(side, 0.004, z, y - b);
    let mid = (g.front + 0.062 + g.cab_back - 0.794) * 0.5;
    let y = b + 0.073;
    let first = f.doors[0] + f.door_width / 2.;
    m.sheet(PAINT, rgb(0x666d72), &body, first, b + 1.58, first + 0.56, b + 1.868, None);
    // Keep the accessibility sticker beside the first doors unobstructed.
    let label = |x: f64, v: f64| body(first + 1.31 - side * x * 0.56, y + v * 0.37);
    let pigment = rgb(0x484d50);
    m.sheet(PAINT, pigment, &label, -0.185, -0.144, -0.156, 0.144, None);
    m.sheet(PAINT, pigment, &label, -0.273, -0.049, -0.127, -0.009, None);
    m.quad(PAINT, pigment, label(-0.273, -0.009), label(-0.191, 0.144), label(-0.162, 0.144), label(-0.242, -0.009), None, None, None);
    for (i, digit) in (if rear { *b"958" } else { *b"058" }).into_iter().enumerate() {
        let i = i as f64;
        let x = 0.14 * (i - 0.5);
        let bar = |l: f64, y: f64, r: f64, h: f64| {
            m.sheet(PAINT, pigment, &label, x + l, y, x + r, h, None);
        };
        bar(-0.056, 0.108, 0.056, 0.144);
        bar(-0.056, -0.144, 0.056, -0.108);
        if digit != b'0' {
            bar(-0.056, -0.018, 0.056, 0.018);
        }
        bar(0.032, -0.108, 0.056, if digit == b'5' { 0. } else { 0.108 });
        bar(-0.056, if digit == b'5' || digit == b'9' { 0. } else { -0.108 }, -0.032, 0.108);
    }
    for (i, digit) in (if rear { *b"958" } else { *b"058" }).into_iter().enumerate() {
        let i = i as f64;
        let z = mid + side * (1. - i) * 0.141;
        if digit == b'5' {
            let outline =
                [[0.059, 0.138], [-0.054, 0.138], [-0.054, 0.011], [0.04, 0.011], [0.059, -0.01], [0.059, -0.118], [0.04, -0.138], [-0.059, -0.138]];
            m.tube(PAINT, rgb(0x63686b), &outline.iter().map(|[u, v]| S(z - side * u, y + v)).collect::<Vec<_>>(), 0.016, 5., false);
        } else if digit == b'9' {
            m.ring(PAINT, rgb(0x63686b), &S, z, y + 0.069, 0.124, 0.153, 0.045, 0.031);
            m.sheet(PAINT, rgb(0x63686b), &S, z - side * 0.062, y - 0.144, z - side * 0.031, y + 0.07, None);
            m.sheet(PAINT, rgb(0x63686b), &S, z - 0.046, y - 0.144, z + 0.046, y - 0.113, None);
        } else {
            m.ring(PAINT, rgb(0x63686b), &S, z, y, 0.124, 0.291, 0.045, 0.031);
            if digit == b'8' {
                m.sheet(PAINT, rgb(0x63686b), &S, z - 0.05, y - 0.015, z + 0.05, y + 0.015, None);
            }
        }
    }
}

fn lamps<R: Fn(f64, f64) -> V>(m: &CoachMesh, S: &impl Fn(f64) -> R, s: f64, b: f64, rear: bool) {
    // Four lenses sit in a swept pocket. Its inboard tip drops towards the
    // lower edge of the mask, while the outer edge follows the cheek radius.
    let pocket = |depth: f64, scale: f64| {
        move |u: f64, v: f64| {
            let a = (u - 0.5) * scale + 0.5;
            let t = (v - 0.5) * scale + 0.5;
            S(depth)(s * mix(0.92 + 0.186 * t, 1.406 + 0.012 * t, a), b + mix(0.173 + 0.225 * a, 0.676 + 0.018 * a, t))
        }
    };
    // The straight sides follow the curved cheek too, or it cuts through them.
    let corners = rounded(0.5, 0.5, 1., 1., 0.138, 4.);
    let mut outline: Vec<UV> = vec![];
    for (i, &[x, y]) in corners.iter().enumerate() {
        let [p, q] = corners[(i + 1) % corners.len()];
        let parts = js::ceil(js::hypot(&[p - x, q - y]) / 0.12);
        outline.extend(js::range(0., parts).map(|k| [mix(x, p, k / parts), mix(y, q, k / parts)]));
    }
    let layer = |mat: Finish, col: f64, depth: f64, scale: f64, inner: f64| {
        let contour = |w: f64| outline.iter().copied().map(|[x, y]| pocket(depth, w)(x, y)).collect::<Vec<_>>();
        m.loft(mat, col, &contour(scale), &contour(inner), true);
    };
    layer(PAINT, rgb(0xd8d9d4), 0.009, 1.14, 0.988);
    layer(TRIM, rgb(0x696e6c), 0.014, 1.015, 0.947);
    layer(CHROME, rgb(0xbec4c1), 0.021, 0.97, 0.83);
    layer(RUBBER, SEAL, 0.027, 0.85, 0.746);
    m.patch(GEL, rgb(0x31474d), &pocket(0.031, 0.764), 6., 3.);
    for row in [0., 1.] {
        for col in [0., 1.] {
            let marker = col == 1.;
            let on = marker == rear;
            let x = s * (1.137 + 0.12 * col + 0.021 * row);
            let y = b + 0.427 + 0.049 * col + row * 0.105;
            let color = if on {
                if marker { rgb(0xff2332) } else { rgb(0xfff8df) }
            } else if marker {
                rgb(0x6e2728)
            } else {
                rgb(0x607477)
            };
            m.round(CHROME, rgb(0x999f99), &S(0.047), x, y, 0.114, 0.098, 0.027, 3.);
            m.round(GEL, color, &S(0.054), x, y, 0.094, 0.078, 0.024, 3.);
            if on {
                m.rod(LED, color, S(0.056)(x, y), S(0.065)(x, y), 0.031, 10., 0.031, true);
                if !m.distant {
                    m.sticker(PANE, [if rear { 4. } else { 2. }, 0., 1., 1.], &S(0.08), x, y, 0.32, 0.22);
                }
            }
        }
    }
    if !m.distant {
        for [u, v] in [[0.03, 0.05], [0.53, 0.05], [0.96, 0.07], [0.95, 0.93], [0.51, 0.95], [0.06, 0.92]] {
            m.rod(TRIM, rgb(0x464c4d), pocket(0.021, 0.93)(u, v), pocket(0.029, 0.93)(u, v), 0.006, 6., 0.006, true);
        }
    }
}

fn apron(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    let z = -f.length / 2.;
    let h = g.half;
    let y = f.floor - 0.37;
    m.box_(RUBBER, rgb(0x101519), [0., y - 0.028, z + 0.46], [2.58, 0.47, 0.31]);
    // The side of the moulding hangs 0.37 m lower than its middle. The edge
    // between them curves down on either side of the coupler and buffers.
    let skin = Skin::new(f, g);
    let steps = if m.distant { 4. } else { 9. };
    for s in SIDES {
        let hang = |v: f64| -0.225 - 0.372 * v;
        let edge = |v: f64| 0.8 + 0.37 * js::pow(v, 0.62) + 0.07 * js::pow(js::max(0., v - 0.86) / 0.14, 2.);
        m.patch(PAINT, IVORY, &(|u: f64, v: f64| skin.at(0., s * mix(edge(v), WRAP, u), hang(v))), 2. * steps, steps);
        let rim = |depth: f64| {
            let down = js::range_to(0., steps).map(|j| skin.at(depth, s * edge(j / steps), hang(j / steps)));
            let back = js::range_to(1., steps).map(|j| skin.at(depth, s * mix(edge(1.), WRAP, j / steps), hang(1.)));
            down.chain(back).collect::<Vec<_>>()
        };
        m.loft(TRIM, rgb(0x33383b), &rim(0.), &rim(-0.045), false);
        // Behind the joint, where the two parts are divided differently.
        m.patch(PAINT, IVORY, &(|u: f64, v: f64| skin.at(-0.004, s * mix(0.8, WRAP, u), mix(-0.25, -0.2, v))), 2. * steps, 1.);
        // The joint with the moulding above.
        let seam = |v: f64| js::range_to(0., steps).map(|j| skin.at(0.003, s * mix(1.02, WRAP, j / steps), v)).collect::<Vec<_>>();
        m.loft(RUBBER, rgb(0x6b6d6c), &seam(-0.297), &seam(-0.303), false);
        let x = 0.748 * s;
        m.housing(TRIM, rgb(0x4e4945), [x, y, z + 0.147], [0.38, 0.235, 0.56], 0.044, 'z', 4.);
        m.rod(ALLOY, rgb(0x676361), [x, y, z - 0.091], [x, y, z - 0.212], 0.104, 10., 0.104, true);
        for j in js::range(0., 5.) {
            m.box_(TRIM, rgb(0x25292e), [x, y - 0.105 + j * 0.053, z - 0.23], [0.434, 0.033, 0.137]);
        }
        m.box_(ALLOY, rgb(0x575754), [x, y, z - 0.173], [0.427, 0.26, 0.048]);
        m.rod(TRIM, STEEL, [s * 0.985, y + 0.09, z + 0.13], [s * 0.985, y - 0.087, z + 0.13], 0.025, 8., 0.025, true);
        m.tube(
            RUBBER,
            rgb(0x242426),
            &[
                [s * 0.177, y, z - 0.074],
                [s * 0.292, y - 0.264, z - 0.036],
                [s * 0.54, y - 0.36, z + 0.06],
                [s * 0.83, y - 0.31, z + 0.156],
                [s * 0.985, y - 0.087, z + 0.13],
            ],
            0.018,
            6.,
            false,
        );
    }
    // Shank, folding dust boot and the hose hanging under the knuckle.
    m.rod(ALLOY, rgb(0x635e53), [0., y, z + 0.33], [0., y, z - 0.189], 0.142, 14., 0.142, true);
    for d in [0.17, 0.029, -0.109] {
        m.rod(TRIM, STEEL, [0., y, z + d], [0., y, z + d - 0.028], 0.172, 12., 0.172, true);
    }
    m.housing(RUBBER, rgb(0x232327), [0., y, z - 0.21], [0.424, 0.306, 0.281], 0.062, 'z', 4.);
    for i in js::range(0., 3.) {
        m.tube(
            RUBBER,
            rgb(0x383536),
            &[
                [-0.185, y - 0.09 + i * 0.092, z - 0.353],
                [-0.047, y - 0.119 + i * 0.092, z - 0.373],
                [0.094, y - 0.074 + i * 0.089, z - 0.361],
                [0.177, y - 0.084 + i * 0.091, z - 0.349],
            ],
            0.012,
            6.,
            false,
        );
    }
    m.tube(
        TRIM,
        rgb(0xb19971),
        &[
            [0.142, y + 0.082, z - 0.09],
            [0.308, y + 0.024, z - 0.096],
            [0.517, y - 0.18, z - 0.042],
            [0.738, y - 0.271, z + 0.047],
            [0.97, y - 0.163, z + 0.12],
        ],
        0.012,
        6.,
        false,
    );
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let h = g.half;
    let b = f.floor;
    let skin = &Skin::new(f, g);
    // By the distance from the centre line and the height, as the parts below are placed.
    let S = |depth: f64| move |x: f64, y: f64| skin.at(depth, js::sign(x) * skin.along(js::abs(x)), y - b);
    let n = if m.distant { 6. } else { 14. };
    // Height, edge of the black mask, of the black glass and of the clear
    // windscreen along the skin. Nothing opaque is behind the clear part.
    const ROWS: [Rect; 24] = [
        [-0.225, 0., 0., 0.],
        [0.009, 0., 0., 0.],
        [0.025, 0.662, 0., 0.],
        [0.046, 0.722, 0., 0.],
        [0.105, 0.777, 0., 0.],
        [0.652, 1.025, 0., 0.],
        [0.761, 1.12, 0., 0.],
        [0.8, 1.21, 0.76, 0.],
        [0.872, 1.4, 0.93, 0.],
        [0.903, 1.49, 0.99, 0.88],
        [0.955, 1.64, 1.05, 0.965],
        [1.01, 1.77, 1.085, 1.01],
        [1.064, 1.86, 1.11, 1.04],
        [1.13, 1.92, 1.137, 1.068],
        [1.31, 1.965, 1.2, 1.125],
        [1.756, 2.045, 1.33, 1.24],
        [1.9, 2.05, 1.38, 1.262],
        [1.908, 2.049, 1.383, 1.23],
        [1.913, 2.047, 1.385, 0.],
        [2., 2.01, 1.412, 0.],
        [2.09, 1.93, 1.428, 0.],
        [2.17, 1.83, 1.41, 0.],
        [2.21, 1.77, 1.37, 0.],
        [2.253, 1.7, 0., 0.],
    ];
    let row = |y: f64| {
        let i = ROWS.iter().rposition(|r| r[0] <= y).unwrap_or(0).min(ROWS.len() - 2);
        let (p, q) = (ROWS[i], ROWS[i + 1]);
        [1, 2, 3].map(|k| mix(p[k], q[k], (y - p[0]) / (q[0] - p[0])))
    };
    let corner = if m.distant { 2. } else { 6. };
    let hole = quarter(0., corner);
    let [low, high] = hole.iter().fold([9., 0.], |[a, b], p| [js::min(a, p[1]), js::max(b, p[1])]);
    let mut heights: Vec<f64> = ROWS.iter().map(|r| r[0]).filter(|&y| y < low || y > high).collect();
    let fine = if m.distant { 8. } else { 26. };
    heights.extend(js::range_to(0., fine).map(|i| mix(low, high, i / fine)));
    // The clear glass ends between two of those.
    heights.extend([0.25, 0.45]);
    heights.sort_by(f64::total_cmp);
    let end = ROWS[ROWS.len() - 1];
    let crown = |x: f64| g.eave - b + (f.height - g.eave) * js::pow(js::max(0., 1. - js::pow(x / h, 2.)), 0.29);
    for s in SIDES {
        for pair in heights.windows(2) {
            let [lo, hi] = [pair[0], pair[1]];
            let ([q0, g0, w0], [q1, g1, w1]) = (row(lo), row(hi));
            let strip = |mat: Finish, color: f64, depth: f64, l: f64, r: f64, t: f64, u: f64, count: f64| {
                if l != r || t != u {
                    m.patch(mat, color, &(|x: f64, y: f64| skin.at(depth, s * mix(mix(l, r, x), mix(t, u, x), y), mix(lo, hi, y))), count, 1.);
                }
            };
            strip(PANE, rgb(0x152830), 0., 0., w0, 0., w1, n);
            strip(PAINT, GLOSS, 0., w0, js::max(w0, g0), w1, js::max(w1, g1), n);
            strip(PAINT, IVORY, 0., q0, WRAP, q1, WRAP, 10.);
            // The mask with the window in it, and the lining of the cab behind.
            let (g0, g1) = (js::max(w0, g0), js::max(w1, g1));
            let window = lo >= low - 1e-9 && hi <= high + 1e-9;
            let open = |y: f64| span(&hole, clamp(y, low + 1e-9, high - 1e-9)).unwrap();
            let lined = !m.distant && lo > 0.6;
            if window {
                let ([a0, z0], [a1, z1]) = (open(lo), open(hi));
                strip(PAINT, MASK, 0., g0, a0, g1, a1, 6.);
                strip(PAINT, MASK, 0., z0, q0, z1, q1, 4.);
                if lined {
                    strip(LINING, rgb(0x8d8b7c), -0.05, g0, a0, g1, a1, 5.);
                    strip(LINING, rgb(0x8d8b7c), -0.05, z0, WRAP, z1, WRAP, 4.);
                }
            } else {
                strip(PAINT, MASK, 0., g0, q0, g1, q1, n);
                if lined {
                    strip(LINING, rgb(0x8d8b7c), -0.05, g0, WRAP, g1, WRAP, 9.);
                }
            }
        }
        let outer = skin.x(end[1]);
        let drop = crown(outer) - 0.047 - end[0];
        let top = |x: f64| crown(x) - 0.047 - drop * js::pow(clamp((x - 0.87) / (outer - 0.87), 0., 1.), 3.);
        // The outermost strip converges onto a single point. An explicit
        // normal there avoids a triangular shadow at the top of each cheek.
        let skin_y = |c: f64, y: f64| skin.at(0., s * c, y);
        for i in js::range(0., n) {
            let c = i * end[1] / n;
            let r = (i + 1.) * end[1] / n;
            m.quad(PAINT, MASK, skin_y(c, end[0]), skin_y(r, end[0]), skin_y(r, top(skin.x(r))), skin_y(c, top(skin.x(c))), None, None, None);
        }
        for [from, to] in [[0., end[1]], [end[1], WRAP]] {
            m.patch(
                PAINT,
                IVORY,
                &(|u: f64, v: f64| {
                    let c = mix(from, to, u);
                    let x = skin.x(c);
                    skin_y(c, mix(if from == 0. { top(x) } else { end[0] }, crown(x), v))
                }),
                n,
                1.,
            );
        }
        // Quarter window: a bevel cut into the mask, a wide rubber and the pane.
        let ring = |grow: f64, depth: f64| quarter(grow, corner).into_iter().map(|[c, y]| skin.at(depth, s * c, y)).collect::<Vec<_>>();
        let pane = |grow: f64, depth: f64| {
            let edge = ring(grow, depth);
            let sum = edge.iter().fold([0.; 3], |a, p| [a[0] + p[0], a[1] + p[1], a[2] + p[2]]);
            (sum.map(|v| v / edge.len() as f64), edge)
        };
        m.loft(PAINT, rgb(0x3b4550), &ring(0.024, 0.002), &ring(0.006, 0.007), true);
        m.loft(PAINT, rgb(0x2b353f), &ring(0.006, 0.007), &ring(-0.012, -0.014), true);
        m.loft(RUBBER, SEAL, &ring(-0.012, -0.014), &ring(-0.048, -0.018), true);
        let (middle, edge) = pane(-0.048, -0.02);
        for (i, p) in edge.iter().enumerate() {
            m.tri(WINDOW, rgb(0x2b4a52), middle, *p, edge[(i + 1) % edge.len()]);
        }
        if !m.distant {
            m.loft(RUBBER, SEAL, &ring(-0.048, -0.022), &ring(0.004, -0.05), true);
            // The windscreen is a separate piece of black glass.
            let line = ROWS.iter().filter(|r| r[2] > 0.).map(|r| skin.at(0.001, s * r[2], r[0])).collect::<Vec<_>>();
            m.tube(RUBBER, rgb(0x05070a), &line, 0.006, 5., false);
            let clear = ROWS.iter().filter(|r| r[3] > 0.).map(|r| skin.at(0.003, s * r[3], r[0])).collect::<Vec<_>>();
            m.tube(RUBBER, SEAL, &clear, 0.009, 5., false);
            // Inside, the lining stands 5 cm off the black glass. Close that slit
            // all round, over the top to the centre line as well.
            let edge: Vec<UV> = ROWS.iter().filter(|r| r[2] > 0.).map(|r| [r[2], r[0]]).chain([[0., end[0]]]).collect();
            let rim = |depth: f64| edge.iter().map(|&[c, y]| skin.at(depth, s * c, y)).collect::<Vec<_>>();
            m.loft(RUBBER, SEAL, &rim(-0.001), &rim(-0.05), false);
            // The ceiling panel begins behind the curved front wall. Carry it on
            // to the wall, and out to the cheeks as far back as the cove.
            let under = g.ceiling - b - 0.004;
            let wall = js::min(end[0], under);
            m.patch(
                LINING,
                rgb(0xe7e6e0),
                &(|u: f64, v: f64| {
                    let p = skin.at(-0.05, s * mix(0., WRAP, u), wall);
                    let x = js::min(js::abs(p[0]), h - 0.26);
                    let q = [s * x, b + under, js::max(p[2], g.front + 0.02)];
                    [0, 1, 2].map(|k| mix(p[k], q[k], v))
                }),
                n,
                1.,
            );
        }
        for [lo, hi, color] in [[0.246, 0.492, rgb(0x244995)], [0.544, 0.6, rgb(0xce3338)]] {
            m.patch(PAINT, color, &(|u: f64, v: f64| skin.at(0.003, s * mix(1.69, WRAP, u), mix(lo, hi, v))), if m.distant { 3. } else { 7. }, 1.);
        }
        lamps(m, &S, s, b, rear);
        if !m.distant && f.number == "4058" {
            cab_digits(m, f, g, s, rear);
        }
    }
    let round = |u: f64| (2. * u - 1.) * WRAP;
    m.patch(
        PAINT,
        IVORY,
        &(|u: f64, v: f64| {
            let c = round(u);
            let x = skin.x(js::abs(c));
            let p = skin.at(0., c, crown(x));
            [p[0], p[1], mix(p[2], g.shoulder, v)]
        }),
        3. * n,
        1.,
    );
    m.patch(
        TRIM,
        rgb(0x31373c),
        &(|u: f64, v: f64| {
            let p = skin.at(-0.012, round(u), -0.225);
            [p[0], p[1], mix(p[2], g.shoulder, v)]
        }),
        3. * n,
        1.,
    );
    let sign = |rect: Rect, y: f64, w: f64, height: f64, finish: Finish| {
        let [a, b, width, hh] = rect;
        let p = S(0.011);
        for j in js::range(0., n) {
            let x = w * (0.5 - j / n);
            let r = x - w / n;
            m.card(
                finish,
                [a + j * width / n, b, width / n, hh],
                p(x, y + height / 2.),
                p(r, y + height / 2.),
                p(r, y - height / 2.),
                p(x, y - height / 2.),
            );
        }
    };
    sign(PLACARD.destination, b + 2.083, 1.625, 0.237, INK);
    // Inside the edge of its place on the sheet, which shows the next one as a dashed line.
    let [a, v, w, t] = PLACARD.emblem;
    sign([a, v + 0.06 * t, w, 0.88 * t], b + 0.464, 0.833, 0.136, GLYPH);
    sign(if rear { PLACARD.tail_number } else { PLACARD.number }, b + 0.178, if rear { 0.625 } else { 0.39 }, 0.118, GLYPH);
    for [y, w] in [[0.902, 0.86], [1.909, 1.21]] {
        m.tube(RUBBER, SEAL, &js::range(0., 13.).map(|i| S(0.008)(w * (i - 6.) / 6., b + y)).collect::<Vec<_>>(), 0.014, 6., false);
    }
    let p = S(0.055);
    for s in SIDES {
        let x = if s == 1. { 0.754 } else { 0.041 };
        let blade = 0.443 * s;
        m.wiper(p(x, b + 0.793), [p(blade - 0.407, b + 0.985), p(blade + 0.407, b + 0.972)], || {
            m.rod(TRIM, rgb(0x363739), S(0.)(x, b + 0.793), p(x, b + 0.793), 0.041, 10., 0.041, true);
            m.rod(RUBBER, SEAL, p(x, b + 0.793), p(blade, b + 0.968), 0.014, 7., 0.014, true);
            m.rod(TRIM, MASK, p(x + 0.029, b + 0.791), p(blade + 0.028, b + 0.948), 0.01, 6., 0.01, true);
            m.tube(RUBBER, SEAL, &[p(blade - 0.407, b + 0.985), p(blade, b + 0.955), p(blade + 0.407, b + 0.972)], 0.013, 6., false);
            if !m.distant {
                let linkage = S(0.07);
                m.rod(CHROME, rgb(0x84898b), linkage(blade - 0.091, b + 0.983), linkage(blade + 0.087, b + 0.948), 0.008, 6., 0.008, true);
                m.rod(ALLOY, STEEL, p(blade, b + 0.955), linkage(blade, b + 0.955), 0.018, 8., 0.018, true);
            }
        });
    }
    apron(m, f, g);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::fleet::get_train_spec;
    use crate::train::index::{Role, build_coach};
    use crate::train::shell::car_space;

    /// 선 눈에서 `d` 쪽으로 처음 닿는 곳까지의 거리.
    fn first_hit(faces: &[[V; 3]], from: V, d: V) -> Option<f64> {
        let dot = |a: V, b: V| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let cross = |a: V, b: V| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let less = |a: V, b: V| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        faces
            .iter()
            .filter_map(|[a, b, c]| {
                let (e, g) = (less(*b, *a), less(*c, *a));
                let p = cross(d, g);
                let k = dot(e, p);
                if k.abs() < 1e-12 {
                    return None;
                }
                let s = less(from, *a);
                let q = cross(s, e);
                let (u, v, t) = (dot(s, p) / k, dot(d, q) / k, dot(g, q) / k);
                (u >= 0. && v >= 0. && u + v <= 1. && t > 1e-6).then_some(t)
            })
            .min_by(f64::total_cmp)
    }

    #[test]
    fn no_gap_shows_the_outer_skin_above_the_windscreen() {
        let f = get_train_spec("K4", None);
        let g = car_space(&f, true);
        let coach = build_coach(&f, Role::Lead, true, false);
        let mut faces: Vec<[V; 3]> = vec![];
        for part in [&coach.body, &coach.glass, &coach.atlas, &coach.screen] {
            faces.extend(part.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|k| part.vertices[t[k] as usize].position.map(f64::from))));
        }
        // 천장의 밑면보다 높은 곳에 닿으면 바깥 껍데기의 안쪽이 보이는 것이다.
        let limit = g.ceiling + 0.001;
        for eye in [[-0.6, f.floor + 1.6, g.cab_back - 0.25], [0.6, f.floor + 1.6, g.cab_back - 0.25]] {
            for i in 0..=44 {
                for k in 0..=30 {
                    let to = [-1.1 + 0.05 * f64::from(i), f.floor + 2.25, g.front - 0.22 + 0.02 * f64::from(k)];
                    let d = [to[0] - eye[0], to[1] - eye[1], to[2] - eye[2]];
                    let t = first_hit(&faces, eye, d).unwrap_or(f64::INFINITY);
                    assert!(eye[1] + d[1] * t <= limit, "눈 {eye:.2?}에서 {to:.2?} 쪽: 높이 {:.3}", eye[1] + d[1] * t - f.floor);
                }
            }
        }
    }
}

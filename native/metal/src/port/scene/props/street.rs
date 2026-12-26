//! Local repairs and kerbside objects. A survey decides where these occur.
//! The existing continuous pavement material remains the default for a street.
use super::*;
use crate::material::WEB_LOOK;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paving {
    Interlock,
    Square,
    Clay,
    Permeable,
    Market,
}

impl Paving {
    pub const ALL: [Self; 5] = [Self::Interlock, Self::Square, Self::Clay, Self::Permeable, Self::Market];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Litter {
    Butt,
    Cup,
    Wrapper,
    Flyer,
    Leaf,
    Can,
    Bottle,
    TrashBag,
    Recycling,
    FoodBin,
}

impl Litter {
    pub const ALL: [Self; 10] = [
        Self::Butt,
        Self::Cup,
        Self::Wrapper,
        Self::Flyer,
        Self::Leaf,
        Self::Can,
        Self::Bottle,
        Self::TrashBag,
        Self::Recycling,
        Self::FoodBin,
    ];
}

fn place(b: &Batch, p: Vector3, yaw: f64, size: Vector3, shape: &Arc<Geometry>, color: u32) {
    let m = *Matrix4::new().make_rotation_y(yaw).scale(size).set_position(p.x, p.y, p.z);
    b.add(shape, Mat::BASE, &m, color);
}

type Point = [f64; 3];

/// Each face has its own normal to keep small bevels and folds legible.
#[derive(Default)]
struct Skin(Vec<f64>);

impl Skin {
    fn triangle(&mut self, a: Point, b: Point, c: Point) {
        self.0.extend(a);
        self.0.extend(b);
        self.0.extend(c);
    }

    fn quad(&mut self, a: Point, b: Point, c: Point, d: Point) {
        self.triangle(a, b, c);
        self.triangle(c, d, a);
    }

    fn finish(self) -> Arc<Geometry> {
        Arc::new(Geometry::from_lists(&[], &self.0, None, None, None).compute_vertex_normals().bound())
    }
}

/// Four slightly sloping faces and a top. The bottom rests on the ground.
fn tapered_box(base: [f64; 2], top: [f64; 2]) -> Arc<Geometry> {
    let corners = |[w, d]: [f64; 2], y: f64| [[-w, y, d], [w, y, d], [w, y, -d], [-w, y, -d]];
    let (bottom, rim) = (corners(base, 0.), corners(top, 1.));
    let mut s = Skin::default();
    for i in 0..4 {
        let j = (i + 1) % 4;
        s.quad(bottom[i], bottom[j], rim[j], rim[i]);
    }
    s.quad(rim[0], rim[1], rim[2], rim[3]);
    s.finish()
}

// Concrete 200×100 and square 200×200 pitches, Korean transport test sections
// (CODIL OTKCRK221003, table 5.5) and re-block.co.kr/product. Clay 200×99
// plus 2 mm joints (LHCS 44 70 05). Only the exposed crowns are modelled.
// Edge wear, settlement, colour selection and moss are estimates.
static PAVER: LazyLock<Arc<Geometry>> = LazyLock::new(|| tapered_box([0.5, 0.5], [0.488, 0.48]));

/// One 1.20 × 0.80 m patch. p is the centre on the host pavement, +X runs
/// along the kerb, +Z toward the street. Keep the survey's yaw across a run.
pub fn paving(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, kind: Paving) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let (pitch, depth, joint, palette): (f64, f64, f64, [u32; 5]) = match kind {
        Paving::Interlock => (0.20, 0.10, 0.003, [0xaca8a0, 0xb5b1a9, 0x9f9e9a, 0x777575, 0xc6c1b9]),
        // Noryangjin: square courses with occasional warm inserts, 06L04208Dd30000.
        Paving::Market => (0.20, 0.20, 0.003, [0xb0aea8, 0xa2a6a8, 0x96928b, 0xbdbbb4, 0xa26b5a]),
        Paving::Square => (0.20, 0.20, 0.003, [0xb4b5b2, 0xb4afaa, 0xadaba4, 0x777976, 0x969796]),
        Paving::Clay => (0.202, 0.101, 0.002, [0xb46c54, 0xb27860, 0x9f5d45, 0x844f43, 0xca846b]),
        Paving::Permeable => (0.20, 0.20, 0.006, [0xb6bdbd, 0xafb8b9, 0xbcc2c0, 0x929c9e, 0xcbd1d0]),
    };
    let near = matches!(lod, Lod::Near);
    let rows = if depth < 0.15 { 8 } else { 4 };
    let courses = matches!(kind, Paving::Interlock | Paving::Clay);
    let rng = crate::scene::geometry::random(seed as f64);
    let repair = 1 + (seed / 3 % 4) as usize;
    let settle = 1 + (seed % (rows - 2) as u32) as usize;
    f.floor(0., 0.001, 0., 1.20, 0.80, 0x57574e);
    for row in 0..rows {
        let offset = if courses && row % 2 == 1 { pitch * 0.5 } else { 0. };
        let back = -0.40 + row as f64 * depth;
        let front = (back + depth).min(0.40);
        let z = (back + front) * 0.5;
        for col in 0..7 {
            let left = -0.60 + col as f64 * pitch - offset;
            let x0 = left.max(-0.60);
            let x1 = (left + pitch).min(0.60);
            if x1 - x0 < 0.02 {
                continue;
            }
            let x = (x0 + x1) * 0.5;
            let (w, d) = (x1 - x0 - joint, front - back - joint);
            let worn = row == settle && col == repair;
            let replaced = row == settle && col == repair + 1;
            let tone = if replaced || (kind == Paving::Market && rng.next() < 0.13) {
                4
            } else if row + 1 == rows {
                3
            } else {
                (rng.next() * 3.) as usize
            };
            let h = if worn {
                0.0035
            } else if replaced {
                0.014
            } else {
                0.007 + 0.0015 * rng.next()
            };
            let moss = worn || rng.next() < 0.08;
            if near {
                place(b, f.at(x, 0.001, z), yaw, v3(w, h, d), &PAVER, palette[tone]);
                // Small discontinuous tufts follow the seam, including the cut end.
                if moss {
                    f.floor(x, 0.002, front - joint * 0.34, w * 0.43, joint * 0.6, 0x647045);
                    f.floor(x + w * 0.29, 0.002, front - joint * 0.28, w * 0.085, joint * 0.42, 0x797b49);
                }
            } else {
                f.floor(x, 0.009, z, w, d, palette[tone]);
            }
        }
    }
    v3(1.20, 0.016, 0.80)
}

/// Body of revolution lying along X. Each profile point gives the distance
/// along the axis, the centre height and the radius. Reversing a segment
/// draws an inner wall, e.g. for the inside of an open paper cup.
fn turned(profile: &[Point], sides: usize) -> Arc<Geometry> {
    let mut s = Skin::default();
    let at = |[x, y, r]: Point, k: usize| {
        let a = std::f64::consts::TAU * (k % sides) as f64 / sides as f64;
        [x, y + r * js::cos(a), r * js::sin(a)]
    };
    for pair in profile.windows(2) {
        let [u, v] = [pair[0], pair[1]];
        for i in 0..sides {
            let (a, b) = (at(u, i), at(u, i + 1));
            let (c, d) = (at(v, i + 1), at(v, i));
            if u[2] != 0. {
                s.triangle(a, b, c);
            }
            if v[2] != 0. {
                s.triangle(c, d, a);
            }
        }
    }
    s.finish()
}

static ROLL: LazyLock<Arc<Geometry>> = LazyLock::new(|| turned(&[[-0.5, 0., 0.], [-0.5, 0., 0.5], [0.5, 0., 0.5], [0.5, 0., 0.]], 8));

/// Slightly crushed filter, paper and dark ash, with no burning tip.
fn butt(b: &Batch, p: Vector3, yaw: f64, seed: u32) {
    let f = Frame::new(b, p, yaw);
    let ash = if seed & 1 == 0 { 0x504842 } else { 0x706b62 };
    for (x, length, diameter, color) in [(-0.005, 0.020, 0.008, 0xc1935b), (0.009, 0.008, 0.0079, 0xe1dcc7), (0.014, 0.002, 0.0071, ash)] {
        place(b, f.at(x, 0.004, 0.), yaw, v3(length, diameter, 0.008), &ROLL, color);
    }
}

fn cup(b: &Batch, p: Vector3, yaw: f64, seed: u32) {
    static SHELL: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        turned(
            &[
                [-0.045, 0.027, 0.],
                [-0.045, 0.027, 0.027],
                [0.042, 0.038, 0.038],
                [0.044, 0.039, 0.039],
                [0.045, 0.039, 0.0365],
            ],
            10,
        )
    });
    static INSIDE: LazyLock<Arc<Geometry>> = LazyLock::new(|| turned(&[[0.045, 0.039, 0.0365], [-0.042, 0.027, 0.0255], [-0.042, 0.027, 0.]], 10));
    let tint = [0xe8dfcd, 0xc5a37c, 0xf0eee3][(seed % 3) as usize];
    place(b, p, yaw, v3(1., 1., 1.), &SHELL, tint);
    place(b, p, yaw, v3(1., 1., 1.), &INSIDE, 0x8d775d);
}

fn can(b: &Batch, p: Vector3, yaw: f64, seed: u32) {
    static BODY: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        turned(
            &[[-0.056, 0.033, 0.028], [-0.051, 0.033, 0.033], [0.049, 0.033, 0.033], [0.055, 0.033, 0.027]],
            8,
        )
    });
    // Thin metal flanges, a recessed opening and a pull tab.
    static ENDS: LazyLock<Arc<Geometry>> = LazyLock::new(|| turned(&[[-0.058, 0.033, 0.], [-0.058, 0.033, 0.028], [-0.056, 0.033, 0.028]], 8));
    static TOP: LazyLock<Arc<Geometry>> = LazyLock::new(|| turned(&[[0.055, 0.033, 0.027], [0.058, 0.033, 0.028], [0.057, 0.033, 0.]], 8));
    let color = [0x58878e, 0xb87046, 0x98a990][(seed % 3) as usize];
    place(b, p, yaw, v3(1., 1., 1.), &BODY, color);
    for part in [&*ENDS, &*TOP] {
        place(b, p, yaw, v3(1., 1., 1.), part, 0xbfc1c1);
    }
    let f = Frame::new(b, p, yaw);
    f.block(0.058, 0.045, 0., 0.001, 0.010, 0.013, 0x36383a);
    f.block(0.059, 0.032, 0., 0.001, 0.014, 0.008, 0xe3e3dc);
}

fn bottle(b: &Batch, p: Vector3, yaw: f64, seed: u32) {
    static PET: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        turned(
            &[
                [-0.106, 0.033, 0.],
                [-0.106, 0.033, 0.029],
                [-0.093, 0.033, 0.033],
                [-0.080, 0.033, 0.030],
                [-0.070, 0.033, 0.033],
                [0.037, 0.033, 0.033],
                [0.051, 0.033, 0.029],
                [0.076, 0.033, 0.013],
                [0.092, 0.033, 0.013],
            ],
            8,
        )
    });
    static CAP: LazyLock<Arc<Geometry>> = LazyLock::new(|| turned(&[[0.092, 0.033, 0.015], [0.106, 0.033, 0.015], [0.106, 0.033, 0.]], 8));
    place(b, p, yaw, v3(1., 1., 1.), &PET, 0xaac5c8);
    let tint = [0x4c858f, 0xe6ece8, 0x597d50][(seed % 3) as usize];
    place(b, p, yaw, v3(1., 1., 1.), &CAP, tint);
}

/// Creased sheet in strips from left to right. Each row specifies local X,
/// the heights of its two edges and the half-depth. A lifted corner exposes
/// both sides of the paper.
fn sheet(rows: &[[f64; 4]]) -> Arc<Geometry> {
    let mut s = Skin::default();
    for pair in rows.windows(2) {
        let [x, a, b, d] = pair[0];
        let [u, c, e, l] = pair[1];
        let (left, right) = ([x, a, d], [u, c, l]);
        let (back_left, back_right) = ([x, b, -d], [u, e, -l]);
        s.quad(left, right, back_right, back_left);
        s.quad(left, back_left, back_right, right);
    }
    s.finish()
}

fn wrapper(b: &Batch, p: Vector3, yaw: f64, seed: u32) {
    static FILM: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        sheet(&[
            [-0.069, 0.009, 0.001, 0.032],
            [-0.057, 0.003, 0.008, 0.038],
            [-0.033, 0.014, 0.018, 0.030],
            [-0.012, 0.002, 0.001, 0.036],
            [0.024, 0.020, 0.007, 0.024],
            [0.056, 0.001, 0.009, 0.031],
            [0.069, 0.003, 0.001, 0.034],
        ])
    });
    let tint = [0xe0d5c0, 0xb4b9b8, 0xbdada3][(seed % 3) as usize];
    place(b, p, yaw, v3(1., 1., 1.), &FILM, tint);
}

fn flyer(b: &Batch, p: Vector3, yaw: f64, seed: u32) {
    static PAPER: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        sheet(&[
            [-0.104, 0.022, 0.010, 0.074],
            [-0.072, 0.001, 0.001, 0.074],
            [0.071, 0.001, 0.001, 0.074],
            [0.104, 0.002, 0.013, 0.074],
        ])
    });
    place(b, p, yaw, v3(1., 1., 1.), &PAPER, 0xebe5d7);
    let f = Frame::new(b, p, yaw);
    let tint = if seed & 1 == 0 { 0x748795 } else { 0xb46856 };
    f.floor(-0.039, 0.0016, 0., 0.042, 0.120, tint);
    for i in 0..4 {
        f.floor(0.022, 0.0016, -0.039 + 0.016 * i as f64, 0.068, 0.004, 0x827b70);
    }
}

fn leaf(b: &Batch, p: Vector3, yaw: f64, seed: u32) {
    static BLADE: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        sheet(&[
            [-0.034, 0.002, 0.002, 0.002],
            [-0.019, 0.007, 0.003, 0.015],
            [-0.004, 0.001, 0.001, 0.022],
            [0.026, 0.004, 0.010, 0.013],
            [0.050, 0.018, 0.018, 0.001],
        ])
    });
    let f = Frame::new(b, p, yaw);
    let tint = [0xad7842, 0xc29d35, 0x826548, 0x8c8b44][(seed % 4) as usize];
    place(b, p, yaw, v3(1., 1., 1.), &BLADE, tint);
    f.block(-0.041, 0.002, 0., 0.018, 0.0012, 0.0012, 0x6c4e32);
}

// Seoul Media Hub, article 2013330 (5 Feb 2025). The tied top, offset
// cartons and strips of packing tape are modelled without printed markings.
// Object sizes other than the wheeled container are visual estimates.
fn sack(sides: usize, near: bool) -> Arc<Geometry> {
    let mut s = Skin::default();
    // Radius, height, lateral shift. Tight alternating folds converge at the knot.
    let profile: &[Point] = if near {
        &[
            [0.120, 0., 0.],
            [0.175, 0.054, -0.003],
            [0.185, 0.164, 0.007],
            [0.147, 0.273, 0.014],
            [0.085, 0.325, 0.009],
            [0.026, 0.367, -0.012],
            [0.037, 0.388, -0.015],
            [0.017, 0.396, -0.013],
        ]
    } else {
        &[[0.134, 0., 0.], [0.180, 0.173, 0.006], [0.025, 0.384, -0.011]]
    };
    let at = |[r, h, shift]: Point, i: usize| {
        let i = i % sides;
        let a = i as f64 * std::f64::consts::TAU / sides as f64 + h * 0.85;
        let crease = if near && i % 2 == 0 && h > 0.20 { 0.83 } else { 1. };
        [shift + js::sin(a) * r * crease, h, js::cos(a) * r * 0.85 * crease]
    };
    for i in 0..sides {
        for pair in profile.windows(2) {
            s.quad(at(pair[0], i), at(pair[0], i + 1), at(pair[1], i + 1), at(pair[1], i));
        }
        let top = profile[profile.len() - 1];
        s.triangle(at(top, i), at(top, i + 1), [top[2], top[1], 0.]);
    }
    s.finish()
}

fn bag(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) {
    static BAG: LazyLock<Arc<Geometry>> = LazyLock::new(|| sack(14, true));
    static SIMPLE: LazyLock<Arc<Geometry>> = LazyLock::new(|| sack(6, false));
    static KNOT: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        sheet(&[
            [-0.078, 0.039, 0.024, 0.024],
            [-0.050, 0.043, 0.045, 0.018],
            [0., 0., 0., 0.010],
            [0.045, 0.027, 0.038, 0.021],
            [0.060, 0.015, 0.029, 0.033],
        ])
    });
    let tint = [0xd3d4ca, 0xb5c6c8, 0xd2d8d2, 0x414347][(seed % 4) as usize];
    let h = 0.89 + 0.045 * ((seed / 4) % 4) as f64;
    let f = Frame::new(b, p, yaw);
    let near = matches!(lod, Lod::Near);
    let shape = if near { &*BAG } else { &*SIMPLE };
    place(b, p, yaw, v3(1., h, 1.), shape, tint);
    if near {
        place(b, f.at(-0.013, 0.383 * h, 0.), yaw, v3(1., h, 1.), &KNOT, tint);
    }
}

fn recycling(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let sign = if seed & 1 == 0 { -1. } else { 1. };
    let mut base = 0.;
    // Brown board, fresh or weathered, and now and then a white carton.
    let boards = [[0xb18a58, 0xc1a683, 0xc6ad8e], [0xbb9869, 0xa98154, 0xd6d3c8], [0xa07a4e, 0xc9b08a, 0xb08c5e]];
    let [low, middle, high] = boards[if WEB_LOOK { 0 } else { (seed >> 9) as usize % 3 }];
    let stack = [
        (0., 0., 0.55, 0.22, 0.385, low),
        (0.033, -0.024, 0.415, 0.17, 0.300, middle),
        (0.012, -0.011, 0.394, 0.14, 0.285, high),
    ];
    for (i, (x, z, w, h, d, color)) in stack.into_iter().enumerate() {
        let center = f.at(x * sign, base, z);
        let carton = Frame::new(b, center, yaw + i as f64 * sign * 0.075);
        carton.block(0., h / 2., 0., w, h, d, color);
        if matches!(lod, Lod::Near) {
            carton.floor(0., h + 0.0008, 0., w, 0.047, 0xb5915a);
            carton.floor(0., h + 0.0014, 0., w, 0.002, 0x8b704f);
            for side in [-1., 1.] {
                carton.block((w + 0.001) * 0.5 * side, h - 0.034, 0., 0.001, 0.068, 0.047, 0xb5915a);
            }
            if i == 0 {
                carton.face(-0.140 * sign, 0.130, d / 2. + 0.0007, 0.076, 0.046, 0xe2ddcf);
            }
        }
        base += h;
    }
}

// Nominal 120 L bin, 482 × 571 × 958 mm with 200 mm wheels, grey body
// and orange lid per https://www.posedo.co.kr/hiace/product_view.php?idx=1544&part_idx=27.
// Pedal, hinge and moulding proportions are estimated.
fn food_bin(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) {
    static BIN: LazyLock<Arc<Geometry>> = LazyLock::new(|| tapered_box([0.17, 0.17], [0.222, 0.222]));
    let f = Frame::new(b, p, yaw);
    let color = if seed & 1 == 0 { 0x616769 } else { 0x525a5c };
    place(b, f.at(0., 0.048, 0.012), yaw, v3(1., 0.805, 1.), &BIN, color);
    f.block(0., 0.855, 0.012, 0.478, 0.039, 0.489, 0x45494b);
    f.block(0., 0.897, 0.012, 0.482, 0.048, 0.495, 0xc96428);
    for side in [-1., 1.] {
        let x = 0.202 * side;
        place(b, f.at(x, 0.100, -0.182), yaw, v3(0.062, 0.200, 0.200), &ROLL, 0x303436);
        if matches!(lod, Lod::Near) {
            place(b, f.at(x + 0.033 * side, 0.100, -0.182), yaw, v3(0.010, 0.085, 0.085), &ROLL, 0x878b89);
            f.block(side * 0.181, 0.886, -0.240, 0.056, 0.071, 0.077, 0x505557);
            f.block(side * 0.131, 0.930, 0.009, 0.020, 0.018, 0.330, 0xd97734);
            f.block(side * 0.141, 0.024, 0.139, 0.045, 0.048, 0.051, 0x474d4f);
        }
    }
    if matches!(lod, Lod::Near) {
        f.block(0., 0.900, -0.268, 0.362, 0.031, 0.032, 0x393f40);
        f.block(0., 0.939, 0.215, 0.155, 0.038, 0.028, 0xe1803b);
        f.block(0., 0.057, 0.229, 0.191, 0.029, 0.112, 0x35393a);
        for i in -3..=3 {
            f.block(i as f64 * 0.022, 0.073, 0.247, 0.007, 0.005, 0.061, 0x55595b);
        }
    }
}

/// The caller places each item at a surveyed accumulation point, never in
/// the clear walking path. p is its ground centre. The first seven variants
/// vanish at mid distance. Keep each placement's seed stable across frames.
pub fn litter(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, kind: Litter) -> Vector3 {
    use Litter::*;
    if matches!(lod, Lod::Mid) && !matches!(kind, TrashBag | Recycling | FoodBin) {
        return v3(0., 0., 0.);
    }
    match kind {
        Butt => {
            butt(b, p, yaw, seed);
            v3(0.030, 0.008, 0.008)
        }
        Cup => {
            cup(b, p, yaw, seed);
            v3(0.090, 0.078, 0.078)
        }
        Wrapper => {
            wrapper(b, p, yaw, seed);
            v3(0.138, 0.020, 0.076)
        }
        Flyer => {
            flyer(b, p, yaw, seed);
            v3(0.208, 0.022, 0.148)
        }
        Leaf => {
            leaf(b, p, yaw, seed);
            v3(0.100, 0.018, 0.044)
        }
        Can => {
            can(b, p, yaw, seed);
            v3(0.120, 0.066, 0.066)
        }
        Bottle => {
            bottle(b, p, yaw, seed);
            v3(0.212, 0.066, 0.066)
        }
        TrashBag => {
            bag(b, p, yaw, seed, lod);
            v3(0.390, 0.446, 0.320)
        }
        Recycling => {
            recycling(b, p, yaw, seed, lod);
            // With the tape ends and the label on the front.
            v3(0.552, 0.532, 0.386)
        }
        FoodBin => {
            food_bin(b, p, yaw, seed, lod);
            v3(0.482, 0.958, 0.571)
        }
    }
}

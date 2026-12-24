//! Gyeongui–Jungang platform furniture. Sizes in metres are estimates.
//! Scale references on Wikimedia Commons include 20240921_덕소역_승강장.jpg,
//! Oksu_Station_(Gyeongui_Jungang_Line)_20220430_002.jpg,
//! 20260704_강매역_승강장.jpg and 20260429_경의중앙선_홍대입구역_승강장.jpg.
//! Furniture references include 20260719_경의중앙선_왕십리역_승강장.jpg,
//! 20260429_경의중앙선_홍대입구역_역명판.jpg, Yadang_Station_(1).JPG
//! and https://m.blog.naver.com/qkrtmdwns0x/222657257599 (Hoegi).
//! The station owns siting, clearance, lettering, live information and LOD.
//! Replace the corresponding existing board, seats or cabinet at that site.
//! Do not duplicate station::bench, vending, station_plaques or the live board.
use super::{Arc, Batch, Frame, Geometry, LazyLock, Lod, Mat, UNITS, Vector3, js, v3};
use crate::geom::{CylinderGeometry, Vertex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat {
    Plain,
    Split,
    Divided,
    Slatted,
    Paired,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    Square,
    Round,
    Foot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    ColumnName,
    RoundName,
    WallName,
    Direction,
    Arrival,
    ArrivalScreen,
    Bench(Seat),
    Vending,
    FireCabinet,
    Extinguisher,
    EmergencyPhone,
    EndFence,
    ColumnBase(Base),
}

/// Ready-to-use world-space centre of a single-sided plane. Its +Y is up,
/// +Z is the normal. Width and height exclude all trim. No extra offset.
/// Paint the reverse independently (including arrows), never mirror a UV.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextFace {
    pub center: Vector3,
    pub yaw: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// Local reserved bounds including hardware and the text planes.
    pub size: Vector3,
    pub front: Option<TextFace>,
    pub back: Option<TextFace>,
}

// Cases are centred under a beam. Depth is the distance between the
// two backing screens. The frame stands proud only outside the text area.
#[derive(Clone, Copy)]
struct Case {
    width: f64,
    height: f64,
    depth: f64,
    drop: f64,
    clear: [f64; 2],
}

/// Outer size of a hanging board and the size of its lit field, in metres.
/// Width and height include the frame, depth the lettering on both sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Housing {
    pub width: f64,
    pub height: f64,
    pub depth: f64,
    /// Width and height of the text area.
    pub face: [f64; 2],
}

impl Housing {
    /// Three-colour lamps in the open. 1.23–1.36 × 0.46–0.48 m by the foot of
    /// a column in photographs 281 (Anyang) and 788 (Kwangwoon Univ.). The
    /// depth is estimated from the ends in 281 and 31378 (Neunggok). The face
    /// has the proportions of the live texture, 1280 × 360.
    pub const LAMPS: Self = Self { width: 1.34, height: 0.47, depth: 0.30, face: [1.24, 0.34875] };
    /// One 46-inch panel under ground. 1.08–1.22 × 0.70–0.75 m in 561
    /// (Taepyeong), 665 (Imae) and 947 (Ori). The depth is estimated.
    pub const SCREEN: Self = Self { width: 1.15, height: 0.72, depth: 0.30, face: [1.02, 0.57375] };

    /// The text area needs a 9 mm rebate and the frame 10 mm around that.
    fn fits(self) -> bool {
        let [w, h] = self.face;
        [w, h].into_iter().all(|v| (0.05..=6.).contains(&v))
            && (w + 0.038..=8.).contains(&self.width)
            && (h + 0.038..=4.).contains(&self.height)
            && (0.06..=1.).contains(&self.depth)
    }
    fn case(self, drop: f64) -> Case {
        Case {
            width: self.width,
            height: self.height,
            depth: self.depth - 0.032,
            drop,
            clear: self.face,
        }
    }
}

impl Kind {
    fn hanging(self) -> Option<Case> {
        match self {
            // Wangsimni has a blue board on two rods.
            Self::Direction => Some(Case {
                width: 1.92,
                height: 0.44,
                depth: 0.112,
                drop: 0.60,
                clear: [1.824, 0.356],
            }),
            Self::Arrival => Some(Housing::LAMPS.case(0.64)),
            // Hongik University and Gajwa. Hang just below the ceiling with
            // hang_at for a flush mount.
            Self::ArrivalScreen => Some(Housing::SCREEN.case(0.58)),
            _ => None,
        }
    }
}

fn valid(p: Vector3, yaw: f64) -> bool {
    yaw.is_finite() && [p.x, p.y, p.z].into_iter().all(|c| c.abs() <= 131_072.)
}

/// +Z toward the viewer, +X their right, yaw in radians. For benches,
/// vending, fire cabinets, end fences and existing column bases, p is
/// floor centre. For ColumnName, WallName and the phone, p is the centre
/// of the rear mounting plane. For RoundName on a pillar of radius 0.4 m,
/// p is the front tangent, allowing 0.139 m behind and 0.066 m in front.
/// Hanging signs use the ceiling anchor centre.
/// An invalid pose returns zero size and emits nothing.
pub fn layout(p: Vector3, yaw: f64, kind: Kind) -> Layout {
    let plain = |size| Layout {
        size,
        front: None,
        back: None,
    };
    if !valid(p, yaw) {
        return plain(v3(0., 0., 0.));
    }
    let face = |y, z, width, height| TextFace {
        center: v3(p.x + js::sin(yaw) * z, p.y + y, p.z + js::cos(yaw) * z),
        yaw: if z < 0. { yaw + js::PI } else { yaw },
        width,
        height,
    };
    if let Some(c) = kind.hanging() {
        return c.layout(p, yaw);
    }
    match kind {
        Kind::RoundName => Layout {
            size: v3(0.66, 0.92, 0.205),
            front: Some(face(0., 0.066, 0.396, 0.822)),
            back: None,
        },
        Kind::ColumnName => Layout {
            size: v3(0.362, 1.08, 0.074),
            front: Some(face(0., 0.074, 0.298, 0.984)),
            back: None,
        },
        Kind::WallName => Layout {
            size: v3(3.18, 0.472, 0.123),
            front: Some(face(0., 0.123, 1.52, 0.34)),
            back: None,
        },
        Kind::Bench(seat) => plain(v3(
            1.86,
            if seat == Seat::Divided { 0.615 } else { 0.456 },
            match seat {
                Seat::Paired => 1.04,
                Seat::Split => 0.834,
                _ => 0.46,
            },
        )),
        Kind::Vending => plain(v3(1.19, 1.87, 0.84)),
        Kind::Extinguisher => plain(v3(0.27, 0.557, 0.24)),
        Kind::FireCabinet => plain(v3(0.47, 0.72, 0.30)),
        Kind::EmergencyPhone => plain(v3(0.24, 0.38, 0.136)),
        Kind::EndFence => plain(v3(3.00, 1.08, 0.16)),
        Kind::ColumnBase(base) => plain(match base {
            Base::Square => v3(0.78, 1.08, 0.78),
            Base::Round => v3(0.92, 1.29, 0.92),
            Base::Foot => v3(0.76, 0.22, 0.76),
        }),
        Kind::Direction | Kind::Arrival | Kind::ArrivalScreen => unreachable!(),
    }
}

/// The same footprint and text areas apply at both distances. The seed
/// changes finish only. No sign keys, images, lettering or schedules here.
pub fn model(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, kind: Kind) -> Layout {
    let result = layout(p, yaw, kind);
    if result.size.x == 0. {
        return result;
    }
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    match kind {
        Kind::ColumnName | Kind::WallName | Kind::RoundName => name(&f, near, kind),
        Kind::Direction | Kind::Arrival | Kind::ArrivalScreen => hanging(&f, near, kind, kind.hanging().unwrap()),
        Kind::Bench(seat) => bench(&f, near, seat, seed),
        Kind::Vending => vending(&f, near, seed),
        Kind::Extinguisher => extinguisher(&f, near),
        Kind::FireCabinet => fire(&f, near),
        Kind::EmergencyPhone => phone(&f, near),
        Kind::EndFence => fence(&f, near),
        Kind::ColumnBase(style) => base(&f, near, style, seed),
    }
    result
}

const ALU: u32 = 0xaab1b5;
const LIGHT: u32 = 0xe4e5df;
const IRON: u32 = 0x525b61;
const INK: u32 = 0x192229;
const SIDES: [f64; 2] = [-1., 1.];

fn turned<'a>(f: &Frame<'a>, side: f64) -> Frame<'a> {
    Frame::new(f.batch, f.p, if side < 0. { f.yaw + js::PI } else { f.yaw })
}

// A closed, bevel-ended plate. Quarter ellipses have a straight segment
// between them. Keep front and rim vertices separate for sharp highlights.
fn plate(rx: f64, ry: f64, n: usize) -> Geometry {
    let mut g = Geometry::default();
    let mut ring = Vec::new();
    for (corner, (sx, sy)) in [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)].into_iter().enumerate() {
        for i in 0..=n {
            let (s, c) = js::sin_cos((corner as f64 + i as f64 / n as f64) * js::PI * 0.5);
            ring.push([(0.5 - rx) * sx + c * rx, (0.5 - ry) * sy + s * ry]);
        }
    }
    let count = ring.len() as u32;
    for z in SIDES {
        for &[x, y] in &ring {
            g.vertices.push(Vertex::at([x, y, z * 0.5], [x + 0.5, y + 0.5]));
        }
    }
    for i in 1..count - 1 {
        g.indices.extend([0, i + 1, i, count, count + i, count + i + 1]);
    }
    for (i, &a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        let idx = g.vertices.len() as u32;
        for ([x, y], z) in [(a, -0.5), (b, -0.5), (b, 0.5), (a, 0.5)] {
            g.vertices.push(Vertex::at([x, y, z], [0., 0.]));
        }
        g.indices.extend([idx, idx + 1, idx + 2, idx, idx + 2, idx + 3]);
    }
    g.compute_vertex_normals().bound()
}
static CAPSULE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(plate(0.112, 0.48, 6)));
static SIMPLE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(plate(0.112, 0.48, 2)));
static WING: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(plate(0.048, 0.48, 5)));
static WING_MID: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(plate(0.048, 0.48, 1)));
static SEAT: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(plate(0.025, 0.11, 3).rotate_x(-js::PI / 2.)));
static ROUND: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 16., 1.]).bound()));

fn name(f: &Frame<'_>, near: bool, kind: Kind) {
    // DMC and Haengsin have an upright strip on a pillar.
    if kind == Kind::ColumnName {
        f.block(0., 0., 0.018, 0.362, 1.08, 0.036, IRON);
        f.block(0., 0., 0.046, 0.342, 1.06, 0.024, 0x185597);
        if near {
            for s in SIDES {
                f.block(0., s * 0.51, 0.056, 0.348, 0.026, 0.012, 0x284566);
                for x in SIDES {
                    f.face(x * 0.157, s * 0.51, 0.069, 0.012, 0.011, ALU);
                }
            }
        }
        return;
    }
    // Gongdeok has curved mint shoulders over a 0.4 m
    // radius pillar. The inset text area stays flat, clear of the sides.
    // p is the front tangent. Reserve 0.139 m behind, 0.066 m ahead.
    if kind == Kind::RoundName {
        let a = f.at(0., 0., -0.4);
        f.batch
            .solid(&UNITS.wrap, Mat::BASE, a.x, a.y, a.z, 0.848, 0.92, 0.848, 0x31868b, f.yaw);
        f.block(0., 0., 0.002, 0.434, 0.874, 0.096, 0x70c8ca);
        if near {
            for s in SIDES {
                f.block(0., s * 0.436, 0.025, 0.446, 0.023, 0.056, 0x38999d);
            }
        }
        return;
    }
    // Horizontal capsule as at Hongik University and Gongdeok.
    let wings = if near { &*WING } else { &*WING_MID };
    let front = if near { &*CAPSULE } else { &*SIMPLE };
    for (shape, w, h, z, d, c) in [
        (wings, 3.18, 0.308, 0.020, 0.040, 0x44b5ad),
        (front, 1.862, 0.472, 0.061, 0.050, 0x269891),
        (front, 1.803, 0.419, 0.095, 0.024, 0xf6f5ed),
    ] {
        let p = f.at(0., 0., z);
        f.batch.solid(shape, Mat::BASE, p.x, p.y, p.z, w, h, d, c, f.yaw);
    }
}

// The front of each screen is the face of the dark central solid.
// Frame rails sit outside the aperture on both sides.
fn hanging(f: &Frame<'_>, near: bool, kind: Kind, c: Case) {
    let (w, h, d) = (c.width, c.height, c.depth);
    let y = -c.drop - h / 2.;
    let route = kind == Kind::Direction;
    let lcd = kind == Kind::ArrivalScreen;
    let body = if route { 0x164788 } else { 0x0e181d };
    let trim = if route {
        LIGHT
    } else if lcd {
        0x252b30
    } else {
        0x485158
    };
    f.block(0., y, 0., w - 0.024, h - 0.024, d, body);
    let [a, b] = c.clear;
    let (a, b) = (a + 0.018, b + 0.018);
    let t = d + 0.028;
    for side in SIDES {
        f.block(side * (w + a) / 4., y, 0., (w - a) / 2., h, t, trim);
        f.block(0., y + side * (h + b) / 4., 0., a, (h - b) / 2., t, trim);
        let x = side * w * 0.26;
        if near && !lcd {
            f.batch
                .rod(Mat::BASE, f.at(x, -c.drop - 0.008, 0.), f.at(x, -0.01, 0.), 0.017, ALU, 0.);
        } else {
            f.block(x, -c.drop / 2., 0., 0.034, if near { c.drop - 0.02 } else { c.drop }, 0.036, IRON);
        }
        if near {
            f.block(x, -0.012, 0., 0.112, 0.024, 0.086, IRON);
            f.block(x, -c.drop + 0.015, 0., 0.068, 0.038, 0.068, ALU);
            let v = turned(f, side);
            for sy in SIDES {
                for sx in SIDES {
                    v.face(
                        sx * (w + a) / 4.,
                        y + sy * (h * 0.5 - 0.025),
                        t / 2. + 0.002,
                        0.008,
                        0.008,
                        if route { ALU } else { INK },
                    );
                }
            }
            if !route {
                for i in 0..6 {
                    v.face((i as f64 - 2.5) * 0.036, y - h / 2. + 0.022, t / 2. + 0.002, 0.022, 0.007, INK);
                }
            }
        }
    }
}

// Cheongnyangni, Hoegi, Ichon, Hongik,
// Wangsimni. The island pair and the two broad boards sharing
// one frame are different objects. No inferred back or extra passengers.
fn bench(f: &Frame<'_>, near: bool, seat: Seat, seed: u32) {
    let wood = [0x93562e, 0x9d6237, 0xaf7442][(seed % 3) as usize];
    let twin = matches!(seat, Seat::Paired | Seat::Split);
    let depth = match seat {
        Seat::Paired => 1.04,
        Seat::Split => 0.834,
        _ => 0.46,
    };
    let thick = if seat == Seat::Split { 0.039 } else { 0.058 };
    let under = 0.45 - thick;
    let span = depth - 0.084;
    for s in SIDES {
        let x = s * 0.656;
        if near || twin {
            // Rectangular stainless runner, a clear gap between its uprights.
            f.block(x, 0.019, 0., 0.073, 0.038, span + 0.014, IRON);
            for z in SIDES {
                f.block(x, under / 2., z * (span - 0.07) / 2., 0.055, under - 0.057, 0.055, ALU);
            }
            f.block(x, under - 0.021, 0., 0.080, 0.042, span, ALU);
        } else {
            f.block(x, under / 2., 0., 0.064, under, span, ALU);
        }
    }
    if near {
        f.block(0., under - 0.065, 0., 1.346, 0.056, 0.055, IRON);
    }
    let board = |z, d, c| {
        let p = f.at(0., under + thick / 2., z);
        let shape = if near { &*SEAT } else { &UNITS.unit_box };
        f.batch.solid(shape, Mat::BASE, p.x, p.y, p.z, 1.86, thick, d, c, f.yaw);
    };
    match seat {
        Seat::Split => {
            for s in SIDES {
                let z = s * 0.224;
                board(z, 0.386, wood);
                if near {
                    for x in [-0.72, 0., 0.72] {
                        let n = if x == 0. { 6 } else { 1 };
                        for i in -n..=n {
                            f.floor(x + i as f64 * 0.029, 0.454, z, 0.011, 0.084, 0x472d22);
                        }
                    }
                }
            }
        }
        Seat::Paired => {
            for s in SIDES {
                if near {
                    for i in -1..=1 {
                        board(s * 0.30 + i as f64 * 0.15, 0.14, if i == 0 { wood + 0x070604 } else { wood });
                    }
                } else {
                    board(s * 0.30, 0.44, wood);
                }
            }
        }
        Seat::Slatted if near => {
            for i in 0..5 {
                board((i as f64 - 2.) * 0.094, 0.084, if i % 2 == 0 { wood } else { wood + 0x060402 });
            }
            for x in [-0.68, 0., 0.68] {
                f.floor(x, 0.454, 0., 0.027, 0.027, IRON);
            }
        }
        _ => board(0., depth, wood),
    }
    if seat == Seat::Divided {
        for s in SIDES {
            let x = s * 0.31;
            if near {
                for z in SIDES {
                    f.block(x, 0.456, z * 0.14, 0.055, 0.014, 0.060, IRON);
                    f.batch
                        .rod(Mat::BASE, f.at(x, 0.459, z * 0.14), f.at(x, 0.60, z * 0.14), 0.014, ALU, 0.);
                }
                f.batch.rod(Mat::BASE, f.at(x, 0.6, -0.151), f.at(x, 0.6, 0.151), 0.015, ALU, 0.);
            } else {
                for z in SIDES {
                    f.block(x, 0.525, z * 0.14, 0.028, 0.15, 0.028, ALU);
                }
                f.block(x, 0.60, 0., 0.03, 0.03, 0.31, ALU);
            }
        }
    }
}

// DMC has three shelves, a right-side payment strip and a low outlet.
// Oksu has a pale front and blue sides. The samples are plain
// silhouettes against a dark background, without product labels or prices.
fn vending(f: &Frame<'_>, near: bool, seed: u32) {
    let side = if seed & 1 == 0 { 0x3872a2 } else { 0xdc9434 };
    f.block(0., 0.055, -0.014, 1.13, 0.11, 0.73, INK);
    f.block(0., 0.987, -0.043, 1.17, 1.766, 0.734, side);
    f.block(0., 0.987, 0.342, 1.154, 1.738, 0.060, LIGHT);
    f.face(-0.096, 1.255, 0.382, 0.88, 0.99, 0x415660);
    f.face(0.437, 1.005, 0.382, 0.16, 0.83, IRON);
    f.face(-0.096, 0.368, 0.382, 0.808, 0.243, INK);
    for i in 0..3 {
        let base = 0.802 + i as f64 * 0.314;
        f.face(-0.096, base, 0.396, 0.868, 0.046, 0x80a9bb);
        if near {
            for j in 0..8 {
                let x = -0.096 + (j as f64 - 3.5) * 0.106;
                let shade = [0xc7d6db, 0x8d9fa8, 0xdfc4a2, 0x9fbcaa, 0x88a6b7][((seed % 5) as usize + i * 3 + j * 7) % 5];
                f.face(x, base + 0.137, 0.392, 0.060, 0.171, shade);
                f.face(x, base + 0.234, 0.392, 0.036, 0.020, ALU);
                f.face(x, base, 0.404, 0.051, 0.018, LIGHT);
            }
        }
    }
    if near {
        f.block(-0.096, 1.756, 0.388, 0.88, 0.031, 0.044, 0xe8f6f4);
        f.block(0.437, 1.207, 0.39, 0.128, 0.177, 0.04, INK);
        f.face(0.437, 1.224, 0.418, 0.1, 0.058, 0x86bdaa);
        f.block(0.437, 0.899, 0.39, 0.134, 0.048, 0.04, ALU);
        f.face(0.437, 0.897, 0.418, 0.096, 0.012, INK);
        f.block(-0.096, 0.468, 0.386, 0.849, 0.046, 0.048, 0x363e43);
        f.face(-0.096, 0.366, 0.395, 0.734, 0.116, IRON);
        for s in SIDES {
            f.block(-0.096 + s * 0.409, 0.356, 0.384, 0.031, 0.226, 0.047, 0x9da4a2);
            let side = Frame::new(f.batch, f.at(s * 0.585, 0., 0.), f.yaw + s * js::PI / 2.);
            for i in 0..5 {
                side.face(0., 0.224 + i as f64 * 0.038, 0.006, 0.402, 0.015, IRON);
            }
        }
    }
}

impl Case {
    fn layout(self, p: Vector3, yaw: f64) -> Layout {
        let y = -self.drop - self.height / 2.;
        let z = self.depth / 2. + 0.016;
        let surface = |side: f64| {
            Some(TextFace {
                center: v3(p.x + side * z * js::sin(yaw), p.y + y, p.z + side * z * js::cos(yaw)),
                yaw: if side > 0. { yaw } else { yaw + js::PI },
                width: self.clear[0],
                height: self.clear[1],
            })
        };
        Layout {
            size: v3(self.width, self.drop + self.height, 2. * z),
            front: surface(1.),
            back: surface(-1.),
        }
    }
}

/// WallName wings in viewer's left-to-right order. Use names for the
/// actual travel direction. Their centres are behind the main white plate.
pub fn wall_neighbors(p: Vector3, yaw: f64) -> Option<[TextFace; 2]> {
    if !valid(p, yaw) {
        return None;
    }
    let (s, c) = js::sin_cos(yaw);
    Some(SIDES.map(|k| TextFace {
        center: v3(p.x + c * k * 1.207 + s * 0.056, p.y, p.z - s * k * 1.207 + c * 0.056),
        yaw,
        width: 0.50,
        height: 0.224,
    }))
}

/// Alternative to model() for a surveyed beam. Drop is the distance
/// from the beam underside to the case top. Check floor clearance against
/// the returned height. A rear face is available, not necessarily in use.
pub fn hang_at(b: &Batch, p: Vector3, yaw: f64, lod: Lod, kind: Kind, drop: f64) -> Option<Layout> {
    let c = kind.hanging()?;
    hang_case(b, p, yaw, lod, kind, Case { drop, ..c })
}

/// As hang_at, with the size of the board at this station. Kind chooses the
/// finish only. Return None if the text area does not fit the housing.
#[allow(clippy::too_many_arguments)]
pub fn hang_sized(b: &Batch, p: Vector3, yaw: f64, lod: Lod, kind: Kind, drop: f64, size: Housing) -> Option<Layout> {
    kind.hanging()?;
    if !size.fits() {
        return None;
    }
    hang_case(b, p, yaw, lod, kind, size.case(drop))
}

fn hang_case(b: &Batch, p: Vector3, yaw: f64, lod: Lod, kind: Kind, c: Case) -> Option<Layout> {
    if !valid(p, yaw) || !(0.08..=3.).contains(&c.drop) {
        return None;
    }
    hanging(&Frame::new(b, p, yaw), lod == Lod::Near, kind, c);
    Some(c.layout(p, yaw))
}

// A closed fire-extinguisher cabinet is a generic option only. An exposed
// cylinder (Haengsin) or a wall hydrant is not evidence for one.
fn fire(f: &Frame<'_>, near: bool) {
    f.block(0., 0.035, 0., 0.408, 0.07, 0.252, IRON);
    f.block(0., 0.39, -0.019, 0.45, 0.66, 0.262, 0xa42f30);
    if near {
        f.block(0., 0.387, 0.12, 0.409, 0.61, 0.024, 0xd04a3c);
    } else {
        f.face(0., 0.387, 0.127, 0.409, 0.61, 0xd04a3c);
    }
    f.face(-0.026, 0.423, 0.143, 0.149, 0.33, 0x492f35);
    if near {
        f.face(-0.03, 0.416, 0.149, 0.108, 0.282, 0x932f26);
        f.block(0.151, 0.422, 0.138, 0.032, 0.124, 0.024, ALU);
        for s in SIDES {
            f.block(-0.206, 0.39 + s * 0.197, 0.121, 0.025, 0.068, 0.034, IRON);
            for i in 0..3 {
                let side = Frame::new(f.batch, f.at(0.225 * s, 0., 0.), f.yaw + s * js::PI / 2.);
                side.face(0., 0.12 + i as f64 * 0.031, 0.008, 0.105, 0.011, 0x582227);
            }
        }
    }
}

// Yadang has a red front, yellow edge and indicator. Hoegi
// only shows projecting markers. A marker is not a second intercom.
fn phone(f: &Frame<'_>, near: bool) {
    f.block(0., 0., 0.046, 0.24, 0.38, 0.092, 0xd8ae48);
    f.block(0., 0., 0.096, 0.214, 0.353, 0.024, 0xb83a34);
    f.face(0., 0.065, 0.118, 0.143, 0.103, 0x4d3431);
    f.face(0., 0.142, 0.118, 0.022, 0.015, 0x76d596);
    if !near {
        f.face(0., -0.085, 0.123, 0.083, 0.078, ALU);
        return;
    }
    f.block(0., -0.085, 0.113, 0.083, 0.078, 0.021, ALU);
    for i in -2..=2 {
        f.face(0., 0.065 + i as f64 * 0.017, 0.125, 0.111, 0.008, INK);
    }
    f.block(0., -0.085, 0.128, 0.061, 0.056, 0.016, 0xe45738);
    for x in SIDES {
        for y in SIDES {
            f.face(0.09 * x, 0.154 * y, 0.118, 0.011, 0.011, IRON);
        }
    }
}

static PIPE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 6., 1.]).bound()));
fn cylinder(f: &Frame<'_>, g: &Arc<Geometry>, x: f64, y: f64, z: f64, diameter: f64, height: f64, c: u32) {
    let p = f.at(x, y, z);
    f.batch.solid(g, Mat::BASE, p.x, p.y, p.z, diameter, height, diameter, c, f.yaw);
}

// Eungbong (775 s), Seobinggo (355 s), Xh5pBU8MKYw.
// Each bay has separate uprights. Use only at open
// ends, not over screen doors or across the boarding path.
fn fence(f: &Frame<'_>, near: bool) {
    for s in SIDES {
        let x = s * 1.42;
        f.block(x, 0.017, 0., 0.16, 0.034, 0.16, IRON);
        if near {
            cylinder(f, &UNITS.tube, x, 0.506, 0., 0.056, 0.966, ALU);
            for i in 0..3 {
                let point = |i: i32| {
                    let (u, v) = js::sin_cos(i as f64 * js::PI / 6.);
                    f.at(s * (1.35 + 0.07 * v), 0.982 + 0.07 * u, 0.)
                };
                f.batch.rod(Mat::BASE, point(i), point(i + 1), 0.028, ALU, 0.);
            }
        } else {
            f.block(x, 0.537, 0., 0.054, 1.03, 0.054, ALU);
        }
    }
    if near {
        f.batch
            .rod(Mat::BASE, f.at(-1.36, 1.052, 0.), f.at(1.36, 1.052, 0.), 0.028, ALU, 0.);
        for y in [0.159, 0.79] {
            f.batch.rod(Mat::BASE, f.at(-1.418, y, 0.), f.at(1.418, y, 0.), 0.02, ALU, 0.);
        }
        for i in 0..18 {
            cylinder(f, &PIPE, (i as f64 - 8.5) * 0.146, 0.4745, 0., 0.022, 0.632, ALU);
        }
    } else {
        for y in [0.159, 0.79, 1.052] {
            f.block(0., y, 0., 2.844, if y > 1. { 0.056 } else { 0.034 }, 0.035, ALU);
        }
        for i in 0..18 {
            f.block((i as f64 - 8.5) * 0.146, 0.4745, 0., 0.022, 0.632, 0.022, ALU);
        }
    }
}

// Built around an existing shaft. Select only where the dimensions match.
// Maximum shaft width is 0.72 m for Square, 0.84 m for Round, 0.66 m for Foot.
fn base(f: &Frame<'_>, near: bool, base: Base, seed: u32) {
    match base {
        Base::Square => {
            // Wangsimni has dark bands and paired mottled stone panels.
            f.block(0., 0.54, 0., 0.746, 1.0, 0.746, 0x948b81);
            for y in [0.047, 1.033] {
                f.block(0., y, 0., 0.78, 0.094, 0.78, 0x2e3132);
            }
            for i in 0..4 {
                let v = Frame::new(f.batch, f.p, f.yaw + i as f64 * js::PI / 2.);
                v.face(0., 0.54, 0.381, 0.014, 0.892, IRON);
                if near {
                    for j in 0..24 {
                        let n = seed.wrapping_add(i * 97 + j).wrapping_mul(0x9e3779b9);
                        let x = (if j % 2 == 0 { -1. } else { 1. }) * (0.026 + 0.318 * (n >> 16) as f64 / 65536.);
                        let y = 0.128 + 0.818 * (n & 65535) as f64 / 65536.;
                        v.face(
                            x,
                            y,
                            0.380,
                            0.012 + 0.005 * (j % 3) as f64,
                            0.012,
                            if n & 4 == 0 { 0xb3a192 } else { 0x786e67 },
                        );
                    }
                }
            }
        }
        Base::Round => {
            // Cheongnyangni has red-brown lower stone without a black collar.
            cylinder(f, if near { &UNITS.pillar } else { &ROUND }, 0., 0.645, 0., 0.90, 1.29, 0x895d50);
            if near {
                for i in 0..28 {
                    let v = Frame::new(f.batch, f.p, f.yaw + (i as f64 + 0.5) * js::PI / 14.);
                    if i % 7 == 0 {
                        v.face(0., 0.645, 0.454, 0.012, 1.28, 0x714843);
                    }
                    for j in 0..6 {
                        let n = seed.wrapping_add(19 * i + j).wrapping_mul(0x9e3779b9);
                        let x = 0.020 + 0.012 * (n % 2) as f64;
                        let y = 0.058 + 0.206 * j as f64 + 0.099 * (n >> 16) as f64 / 65536.;
                        v.face(
                            if n & 8 == 0 { x } else { -x },
                            y,
                            0.453,
                            0.024,
                            0.017,
                            if n & 4 == 0 { 0xa57b67 } else { 0x75483b },
                        );
                    }
                }
            }
        }
        Base::Foot => {
            // Shallow square shoe at Ichon. Leave the silver shaft exposed.
            f.block(0., 0.072, 0., 0.76, 0.144, 0.76, IRON);
            f.block(0., 0.175, 0., 0.724, 0.074, 0.724, ALU);
            if near {
                for x in SIDES {
                    for z in SIDES {
                        cylinder(f, &PIPE, x * 0.315, 0.205, z * 0.315, 0.04, 0.03, IRON);
                    }
                }
            }
        }
    }
}

// Haengsin, Yadang and Jipyeong have a low tray and a visible red
// cylinder. The dark hose, handle and pale band follow Yadang.
fn extinguisher(f: &Frame<'_>, near: bool) {
    let red = 0xb72d2a;
    if near {
        cylinder(f, &ROUND, 0., 0.024, 0., 0.24, 0.048, 0x9f2a29);
        cylinder(f, &ROUND, 0., 0.243, 0., 0.156, 0.404, red);
        cylinder(f, &ROUND, 0., 0.438, 0., 0.126, 0.048, red);
        cylinder(f, &PIPE, 0., 0.474, 0., 0.05, 0.032, IRON);
        cylinder(f, &ROUND, 0., 0.342, 0., 0.166, 0.032, 0xefbd4a);
        for (a, b) in [
            ([0., 0.482, 0.], [0.097, 0.455, 0.]),
            ([0.097, 0.455, 0.], [0.113, 0.356, 0.]),
            ([0.113, 0.356, 0.], [0.085, 0.177, 0.]),
        ] {
            f.batch
                .rod(Mat::BASE, f.at(a[0], a[1], a[2]), f.at(b[0], b[1], b[2]), 0.012, INK, 0.);
        }
        f.block(0.086, 0.19, 0., 0.042, 0.049, 0.038, IRON);
        f.block(0., 0.51, 0., 0.03, 0.070, 0.031, ALU);
        f.block(-0.037, 0.547, 0., 0.117, 0.02, 0.036, INK);
        f.block(-0.037, 0.503, 0., 0.117, 0.018, 0.033, INK);
    } else {
        cylinder(f, &PIPE, 0., 0.023, 0., 0.24, 0.046, 0x9f2a29);
        cylinder(f, &PIPE, 0., 0.247, 0., 0.156, 0.42, red);
        f.block(0., 0.50, 0., 0.04, 0.095, 0.045, IRON);
        f.block(-0.037, 0.547, 0., 0.117, 0.02, 0.036, INK);
        f.block(0.047, 0.448, 0., 0.104, 0.025, 0.025, INK);
        f.block(0.091, 0.313, 0., 0.023, 0.272, 0.025, INK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;
    use Kind::*;

    // Count every instance, including repeated parts. Caller lettering
    // and other station geometry do not belong to the model.
    const CASES: [(Kind, usize, usize); 19] = [
        (ColumnName, 56, 24),
        (RoundName, 64, 40),
        (WallName, 308, 116),
        (Direction, 204, 84),
        (Arrival, 228, 84),
        (ArrivalScreen, 172, 84),
        (Bench(Seat::Plain), 168, 36),
        (Bench(Seat::Split), 304, 120),
        (Bench(Seat::Divided), 456, 108),
        (Bench(Seat::Slatted), 414, 36),
        (Bench(Seat::Paired), 468, 120),
        (Vending, 290, 48),
        (FireCabinet, 88, 28),
        (EmergencyPhone, 70, 30),
        (Extinguisher, 448, 96),
        (EndFence, 896, 300),
        (ColumnBase(Base::Square), 236, 44),
        (ColumnBase(Base::Round), 456, 64),
        (ColumnBase(Base::Foot), 120, 24),
    ];
    const EPS: f64 = 2e-5;

    fn local(p: Vector3, yaw: f64, v: Vector3) -> Vector3 {
        let (s, c) = js::sin_cos(yaw);
        let (x, z) = (v.x - p.x, v.z - p.z);
        v3(c * x - s * z, v.y - p.y, s * x + c * z)
    }

    #[test]
    fn footprints_attachments_and_cost() {
        let fixture = batch();
        let p = v3(-6.41, 3.7, 11.);
        for (kind, near, mid) in CASES {
            for (lod, cost) in [(Lod::Near, near), (Lod::Mid, mid)] {
                for (yaw, seed) in [(0., 0), (js::PI / 2., 1), (js::PI, 2), (-0.904, u32::MAX)] {
                    let b = Batch::new(&fixture.course, &fixture.kit, "platform limits");
                    let plan = model(&b, p, yaw, seed, lod, kind);
                    assert_eq!(plan, layout(p, yaw, kind));
                    let size = plan.size;
                    let wall = matches!(kind, ColumnName | WallName | EmergencyPhone | RoundName);
                    let hang = kind.hanging().is_some();
                    let y0 = if wall {
                        -size.y / 2.
                    } else if hang {
                        -size.y
                    } else {
                        0.
                    };
                    let z0 = if kind == RoundName {
                        -0.139
                    } else if wall {
                        0.
                    } else {
                        -size.z / 2.
                    };
                    let mut count = 0;
                    let mut mount = [false; 2];
                    for d in b.finish().draws {
                        assert_eq!(d.material, Mat::BASE);
                        let Shape::Standard(g) = &d.shape else {
                            panic!("standard primitive")
                        };
                        let n = if g.indices.is_empty() { g.vertices.len() } else { g.indices.len() };
                        assert!(n > 0 && n % 3 == 0 && g.has.normal && !d.instances.is_empty());
                        assert!(g.indices.iter().all(|&i| (i as usize) < g.vertices.len()));
                        count += n / 3 * d.instances.len();
                        for v in &g.vertices {
                            let [x, y, z] = v.normal;
                            assert!((x.hypot(y).hypot(z) - 1.).abs() < 1e-4);
                        }
                        for instance in &d.instances {
                            let m = instance.matrix();
                            for v in &g.vertices {
                                let q = local(p, yaw, *v.p().apply_matrix4(m));
                                assert!(
                                    q.x.abs() <= size.x / 2. + EPS
                                        && (y0 - EPS..=y0 + size.y + EPS).contains(&q.y)
                                        && (z0 - EPS..=z0 + size.z + EPS).contains(&q.z),
                                    "{kind:?} {lod:?} {q:?}"
                                );
                                // A wrapping plate crosses the forward tangent
                                // instead of terminating on the mounting plane.
                                let touches = if kind == RoundName {
                                    q.z < 0.
                                } else if wall {
                                    q.z.abs() < EPS
                                } else {
                                    q.y.abs() < EPS
                                };
                                if touches {
                                    mount[usize::from(q.x > 0.)] = true;
                                }
                            }
                        }
                    }
                    assert_eq!(mount, [true; 2], "{kind:?} {lod:?}");
                    assert_eq!(count, cost, "{kind:?} {lod:?}");
                }
            }
        }
    }

    // Project the actual triangles into the text plane. The nearest case
    // surface must be 16 mm behind the lettering, even at its corners.
    fn check_face(geometry: &[[Vector3; 3]], face: TextFace) {
        let mut closest = [f64::NEG_INFINITY; 9];
        for tri in geometry {
            let [a, b, c] = tri.map(|v| local(face.center, face.yaw, v));
            let (bx, by, cx, cy) = (b.x - a.x, b.y - a.y, c.x - a.x, c.y - a.y);
            let det = bx * cy - by * cx;
            if det.abs() < 1e-10 {
                continue;
            }
            for (i, z) in closest.iter_mut().enumerate() {
                let x = ((i % 3) as f64 - 1.) * face.width / 2. - a.x;
                let y = ((i / 3) as f64 - 1.) * face.height / 2. - a.y;
                let u = (x * cy - y * cx) / det;
                let v = (y * bx - x * by) / det;
                if u >= -1e-6 && v >= -1e-6 && u + v <= 1.000001 {
                    *z = (*z).max(a.z + u * (b.z - a.z) + v * (c.z - a.z));
                }
            }
        }
        for z in closest {
            assert!((z + 0.016).abs() < EPS, "{face:?} {z}");
        }
    }

    #[test]
    fn all_text_rectangles_fit_their_actual_faces() {
        let fixture = batch();
        let p = v3(5., 2.6, -9.);
        for kind in [ColumnName, RoundName, WallName, Direction, Arrival, ArrivalScreen] {
            for lod in [Lod::Near, Lod::Mid] {
                for yaw in [0., -0.627, js::PI / 2., js::PI] {
                    let b = Batch::new(&fixture.course, &fixture.kit, "platform labels");
                    let plan = model(&b, p, yaw, 0, lod, kind);
                    let mut tris = Vec::new();
                    for d in b.finish().draws {
                        let Shape::Standard(g) = &d.shape else { panic!() };
                        for inst in &d.instances {
                            let m = inst.matrix();
                            let n = if g.indices.is_empty() { g.vertices.len() } else { g.indices.len() };
                            for i in (0..n).step_by(3) {
                                tris.push([i, i + 1, i + 2].map(|j| {
                                    let k = g.indices.get(j).map_or(j, |&k| k as usize);
                                    *g.vertices[k].p().apply_matrix4(m)
                                }));
                            }
                        }
                    }
                    let front = plan.front.unwrap();
                    assert_eq!(front.yaw, yaw);
                    check_face(&tris, front);
                    assert_eq!(plan.back.is_some(), kind.hanging().is_some());
                    if let Some(back) = plan.back {
                        assert_eq!(back.yaw, yaw + js::PI);
                        let mut right = 0.;
                        for face in [front, back] {
                            let corner = v3(
                                face.center.x + js::cos(face.yaw) * face.width / 2.,
                                face.center.y,
                                face.center.z - js::sin(face.yaw) * face.width / 2.,
                            );
                            let q = local(p, yaw, corner);
                            assert!((q.x.abs() - face.width / 2.).abs() < EPS);
                            assert!(q.x * q.z > 0.);
                            right += q.x;
                        }
                        assert!(right.abs() < EPS);
                        assert_eq!((back.width, back.height), (front.width, front.height));
                        let q = local(front.center, front.yaw, back.center);
                        assert!(q.x.abs() < EPS && q.y.abs() < EPS && (q.z + plan.size.z).abs() < EPS);
                        check_face(&tris, back);
                    }
                    if kind == RoundName {
                        // A 270 mm wide patch on the rear of the flat panel
                        // must sit inside the supporting 0.4 m radius shaft.
                        let radius: f64 = 0.4;
                        let half: f64 = 0.135;
                        assert!(half.hypot(radius - 0.046) < radius);
                        check_face(
                            &tris,
                            TextFace {
                                center: v3(p.x - 0.062 * js::sin(yaw), p.y, p.z - 0.062 * js::cos(yaw)),
                                yaw: yaw + js::PI,
                                width: 2. * half,
                                height: 0.7,
                            },
                        );
                    }
                    if kind == WallName {
                        for (side, wing) in SIDES.into_iter().zip(wall_neighbors(p, yaw).unwrap()) {
                            assert!(local(p, yaw, wing.center).x * side - wing.width / 2. > 1.862 / 2.);
                            check_face(&tris, wing);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn repeatable_parts_share_draws() {
        let fixture = batch();
        for (kind, _, _) in CASES {
            let make = |copies| {
                let b = Batch::new(&fixture.course, &fixture.kit, "shared platform pieces");
                for i in 0..copies {
                    model(&b, v3(4. * i as f64, 3., 0.), 0.16, 29, Lod::Near, kind);
                }
                b.finish().draws
            };
            let a = make(1);
            let b = make(2);
            let c = make(1);
            assert_eq!(a.len(), b.len());
            assert_eq!(a.len(), c.len());
            for ((a, b), c) in a.iter().zip(&b).zip(&c) {
                assert_eq!(a.instances, c.instances);
                assert_eq!(b.instances.len(), a.instances.len() * 2);
                assert_eq!(&b.instances[..a.instances.len()], a.instances.as_slice());
            }
        }
    }

    #[test]
    fn ceiling_drop_and_invalid_poses() {
        let b = batch();
        let p = v3(0., 4.30, 0.);
        for drop in [0.07, f64::NAN, 3.1] {
            assert!(hang_at(&b, p, 0., Lod::Near, Arrival, drop).is_none());
        }
        assert!(hang_at(&b, p, 0., Lod::Near, WallName, 0.6).is_none());
        assert_eq!(model(&b, p, f64::INFINITY, 0, Lod::Near, Direction).size.x, 0.);
        assert_eq!(model(&b, v3(f64::NAN, 0., 0.), 0., 0, Lod::Mid, ColumnName).size.x, 0.);
        assert!(b.finish().draws.is_empty());
        let b = batch();
        for drop in [0.08, 0.48, 1.56, 1.69, 3.] {
            let plan = hang_at(&b, p, 0., Lod::Near, Arrival, drop).unwrap();
            let y = p.y - drop - 0.235;
            assert!((plan.front.unwrap().center.y - y).abs() < EPS);
            assert!((plan.back.unwrap().center.y - y).abs() < EPS);
            assert!((plan.size.y - drop - 0.47).abs() < EPS);
        }
    }

    #[test]
    fn housings_take_the_size_of_the_station() {
        let fixture = batch();
        let p = v3(2., 5.1, -3.);
        for size in [Housing::LAMPS, Housing::SCREEN, Housing { width: 2.2, height: 0.69, depth: 0.2, face: [2.06, 0.58] }] {
            for lod in [Lod::Near, Lod::Mid] {
                let b = Batch::new(&fixture.course, &fixture.kit, "sized boards");
                let plan = hang_sized(&b, p, 0.4, lod, Arrival, 0.5, size).unwrap();
                let [front, back] = [plan.front.unwrap(), plan.back.unwrap()];
                assert_eq!([front.width, front.height], size.face);
                assert!((plan.size.x - size.width).abs() < EPS && (plan.size.z - size.depth).abs() < EPS);
                assert!((plan.size.y - 0.5 - size.height).abs() < EPS);
                assert!((front.center.distance_to(back.center) - size.depth).abs() < EPS);
                let (mut low, mut wide) = (f64::MAX, 0_f64);
                for d in b.finish().draws {
                    let Shape::Standard(g) = &d.shape else { panic!() };
                    for i in &d.instances {
                        for v in &g.vertices {
                            let q = local(p, 0.4, *v.p().apply_matrix4(i.matrix()));
                            (low, wide) = (low.min(q.y), wide.max(q.x.abs()));
                            assert!(q.z.abs() <= size.depth / 2. + EPS);
                        }
                    }
                }
                assert!((low + 0.5 + size.height).abs() < EPS && (wide - size.width / 2.).abs() < EPS);
            }
        }
        let b = batch();
        let tight = Housing { face: [1.33, 0.4], ..Housing::LAMPS };
        assert!(hang_sized(&b, p, 0., Lod::Near, Arrival, 0.5, tight).is_none());
        assert!(hang_sized(&b, p, 0., Lod::Near, Vending, 0.5, Housing::LAMPS).is_none());
        assert!(b.finish().draws.is_empty());
    }
}

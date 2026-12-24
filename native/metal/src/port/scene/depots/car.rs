//! The body of a stabled car: the outline, bands and doors of the line's
//! train without its interior, in one piece with vertex colours. Origin on
//! the rails in the middle of the car, z towards the front.
use crate::geom::{Color, Geometry, color};
use crate::seoul::stock::stock;
use crate::train::fleet::{TrainSpec, get_train_spec};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Cab,
    /// A train of one car, with a front at both ends.
    Single,
    Coach,
    /// With the pantograph folded on the roof.
    Motor,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Detail {
    Near,
    Middle,
    Far,
}
pub const DETAILS: [Detail; 3] = [Detail::Near, Detail::Middle, Detail::Far];

const GLASS: u32 = 0x1d282d;
const GEAR: u32 = 0x35383a;
const GAP: u32 = 0x3b4043;

/// Paint above the floor: bottom, top and colour of every band in metres.
pub struct Livery {
    pub train: TrainSpec,
    body: u32,
    doors: u32,
    bands: Vec<(f64, f64, u32)>,
}
impl Livery {
    /// `K3R` is a Korail set on Line 3 and `K1S` one of Seoul Metro on
    /// Line 1. The game has one train for each line, so the first looks like
    /// its other set. The paint of the second is an estimate.
    pub fn of(code: &str) -> Self {
        let line = &code[..2];
        let s = stock(line).unwrap();
        let (a, b) = (s.band, s.accent);
        let bands = match line {
            _ if code == "K1S" => vec![(0.281, 0.43, 0x1d3f8f), (0.43, 0.49, 0xc8342f)],
            "K2" | "K4" => vec![(0.281, 0.573, a), (0.598, 0.653, b)],
            "K3" | "K8" => vec![(0.283, 0.314, b), (0.355, 0.611, a)],
            "K6" | "K7" => vec![(0.31, 0.364, b), (0.394, 0.632, a)],
            _ => vec![(0.32, 0.57, a), (0.59, 0.66, b)],
        };
        let doors = match line {
            "K3" => 0xbab9b3,
            "K4" | "K5" => 0x969c9e,
            _ => s.body,
        };
        Self { train: get_train_spec(line, None), body: s.body, doors, bands }
    }
}

pub(super) type V = [f64; 3];
#[derive(Default)]
pub(super) struct Shell {
    p: Vec<f64>,
    c: Vec<f64>,
    index: Vec<usize>,
}
impl Shell {
    /// Counter-clockwise from outside.
    pub(super) fn quad(&mut self, corners: [V; 4], paint: Color) {
        self.shaded(corners, [paint; 4]);
    }
    /// With a colour for every corner.
    pub(super) fn shaded(&mut self, corners: [V; 4], paints: [Color; 4]) {
        let n = self.p.len() / 3;
        for (v, paint) in corners.into_iter().zip(paints) {
            self.p.extend(v);
            self.c.extend([paint.r, paint.g, paint.b]);
        }
        self.index.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
    }
    /// All faces but the bottom.
    pub(super) fn block(&mut self, [x, y, z]: V, [w, h, l]: V, paint: u32) {
        let (a, b, c, d, e, f) = (x - w / 2., x + w / 2., y, y + h, z - l / 2., z + l / 2.);
        let paint = color(paint);
        self.quad([[a, d, f], [b, d, f], [b, d, e], [a, d, e]], paint);
        self.quad([[b, c, f], [b, c, e], [b, d, e], [b, d, f]], paint);
        self.quad([[a, c, e], [a, c, f], [a, d, f], [a, d, e]], paint);
        self.quad([[a, c, f], [b, c, f], [b, d, f], [a, d, f]], paint);
        self.quad([[b, c, e], [a, c, e], [a, d, e], [b, d, e]], paint);
    }
    /// A plate standing on either side of the car, `x` from its middle.
    fn side(&mut self, x: f64, [y, v]: [f64; 2], [z, w]: [f64; 2], paint: Color) {
        self.quad([[x, y, w], [x, y, z], [x, v, z], [x, v, w]], paint);
        self.quad([[-x, y, z], [-x, y, w], [-x, v, w], [-x, v, z]], paint);
    }
    /// Adds another piece, turned half around.
    fn turned(&mut self, other: Self) {
        let n = self.p.len() / 3;
        self.p.extend(other.p.chunks_exact(3).flat_map(|p| [-p[0], p[1], -p[2]]));
        self.c.extend(other.c);
        self.index.extend(other.index.iter().map(|i| i + n));
    }
    pub(super) fn finish(self) -> Geometry {
        let uv = vec![0.; self.p.len() / 3 * 2];
        Geometry::from_lists(&self.index, &self.p, None, Some(&uv), Some(&self.c)).compute_vertex_normals().bound()
    }
}
pub(super) fn blend(a: u32, b: u32, t: f64) -> Color {
    let (a, b) = (color(a), color(b));
    Color { r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t }
}

/// A stretch of the side with one use, from `z[0]` to `z[1]`.
struct Bay {
    z: [f64; 2],
    door: bool,
    /// Glass within it.
    panes: Vec<[f64; 2]>,
}
fn bays(f: &TrainSpec, from: f64, to: f64) -> Vec<Bay> {
    let half = f.door_width / 2.;
    let mut out = vec![];
    let mut wall = |a: f64, b: f64| {
        let glass = (b - a - 0.75).clamp(0., 2.);
        let mid = (a + b) / 2.;
        let panes = if glass > 0.3 { vec![[mid - glass / 2., mid + glass / 2.]] } else { vec![] };
        if b > a {
            out.push(Bay { z: [a, b], door: false, panes });
        }
    };
    let doors: Vec<f64> = f.doors.iter().copied().filter(|d| d - half > from && d + half < to).collect();
    let mut at = from;
    for d in &doors {
        wall(at, d - half);
        at = d + half;
    }
    wall(at, to);
    let leaf = |a: f64| [a + 0.12, a + half - 0.12];
    out.extend(doors.iter().map(|d| Bay { z: [d - half, d + half], door: true, panes: vec![leaf(d - half), leaf(*d)] }));
    out.sort_by(|a, b| a.z[0].total_cmp(&b.z[0]));
    out
}

pub fn car(livery: &Livery, kind: Kind, detail: Detail) -> Geometry {
    let f = &livery.train;
    let mut m = Shell::default();
    let half = f.width / 2.;
    let end = f.length / 2. - 0.22;
    // The nose takes the last half metre of a leading car.
    let (single, cab) = (kind == Kind::Single, matches!(kind, Kind::Cab | Kind::Single));
    let front = if cab { end - 0.5 } else { end };
    let back = if single { -front } else { -end };
    let (sill, eave) = (f.floor - 0.11, f.height - 0.251);
    let (low, high) = (f.floor + 0.8, f.floor + 1.67);
    let far = detail == Detail::Far;

    // Sides: the paint below the windows, the row of windows and the cornice.
    let mut y = sill;
    for (a, b, paint) in livery.bands.iter().map(|b| (f.floor + b.0, f.floor + b.1, b.2)) {
        m.side(half, [y, a], [back, front], color(livery.body));
        m.side(half, [a, b], [back, front], color(paint));
        y = b;
    }
    m.side(half, [y, low], [back, front], color(livery.body));
    m.side(half, [high, eave], [back, front], color(livery.body));
    if far {
        m.side(half, [low, high], [back, front], blend(livery.body, GLASS, 0.5));
    } else {
        // The crew sit behind the first door of a leading car.
        for bay in bays(f, back, front) {
            let paint = color(if bay.door { livery.doors } else { livery.body });
            let mut at = bay.z[0];
            for [a, b] in &bay.panes {
                m.side(half, [low, high], [at, *a], paint);
                m.side(half, [low, high], [*a, *b], color(GLASS));
                at = *b;
            }
            m.side(half, [low, high], [at, bay.z[1]], paint);
            if detail == Detail::Near && bay.door {
                let [a, b] = bay.z;
                for z in [a, (a + b) / 2., b] {
                    m.side(half + 0.004, [f.floor, f.floor + 1.87], [z - 0.014, z + 0.014], color(GAP));
                }
                m.side(half + 0.004, [f.floor + 1.86, f.floor + 1.89], [a, b], color(GAP));
            }
        }
    }

    // The roof is an arc from eave to eave.
    let steps = match detail {
        Detail::Near => 8,
        Detail::Middle => 4,
        Detail::Far => 2,
    };
    let crown = |i: i32| {
        let a = (i as f64 / steps as f64 - 0.5) * std::f64::consts::PI;
        [half * a.sin(), eave + (f.height - eave) * a.cos().max(0.).powf(0.58)]
    };
    let roof = blend(livery.body, 0x000000, 0.42);
    for i in 0..steps {
        let ([x, y], [u, v]) = (crown(i), crown(i + 1));
        m.quad([[x, y, front], [u, v, front], [u, v, back], [x, y, back]], roof);
    }
    let mut end_wall = |z: f64, way: f64, paint: u32| {
        let mut corners = [[-half, sill, z], [half, sill, z], [half, eave, z], [-half, eave, z]];
        if way < 0. {
            corners.reverse();
        }
        m.quad(corners, color(paint));
    };
    if !single {
        end_wall(back, -1., 0x74797b);
    }
    if !cab {
        end_wall(front, 1., 0x74797b);
    }

    // Under the floor, down to the rails.
    let gear = |m: &mut Shell, z: f64, l: f64, y: f64, h: f64, w: f64| m.block([0., y, z], [w, h, l], GEAR);
    let bogie = f.length * 0.345;
    if far {
        gear(&mut m, 0., f.length - 1.6, 0.3, sill - 0.3, 2.3);
    } else {
        gear(&mut m, 0., bogie * 2. - 3.6, 0.36, sill - 0.36, 2.6);
        for z in [-bogie, bogie] {
            gear(&mut m, z, 3.1, 0.38, 0.42, 2.3);
            if detail == Detail::Near {
                for axle in [-1.05, 1.05] {
                    for x in [-0.72, 0.72] {
                        m.block([x, 0., z + axle], [0.13, 0.6, 0.6], 0x4b4744);
                        m.block([x, 0.1, z + axle], [0.13, 0.4, 0.8], 0x4b4744);
                    }
                }
            }
        }
    }
    if !far {
        // Two air conditioners, and the hood of the gangway to the next car.
        for z in [-f.length * 0.25, f.length * 0.25] {
            m.block([0., f.height - 0.04, z], [1.72, 0.27, 3.5], 0x8d9294);
        }
        if !single {
            m.block([0., f.floor - 0.05, back - 0.11], [1.2, 2.05, 0.23], 0x2b2d2f);
        }
        if !cab {
            m.block([0., f.floor - 0.05, front + 0.11], [1.2, 2.05, 0.23], 0x2b2d2f);
        }
    }
    if kind == Kind::Motor && !far {
        // Folded flat between the two air conditioners.
        let y = f.height + 0.12;
        for z in [-0.75, 0.75] {
            m.block([0., y, z], [1.5, 0.05, 0.05], 0x5c5a57);
        }
        for x in [-0.5, 0.5] {
            m.block([x, y + 0.06, 0.], [0.05, 0.05, 1.5], 0x5c5a57);
            m.block([x, f.height - 0.05, 0.], [0.12, 0.18, 0.12], 0x8a4a33);
        }
        m.block([0., y + 0.12, 0.], [1.75, 0.05, 0.32], 0x4a4846);
    }
    if cab {
        nose(&mut m, livery, front, end, [sill, eave], far);
    }
    if single {
        let mut other = Shell::default();
        nose(&mut other, livery, front, end, [sill, eave], far);
        m.turned(other);
    }
    m.finish()
}

/// The windows of a car with its lamps on, a finger's breadth outside the
/// glass, and the headlamps of the leading car.
pub fn glow(livery: &Livery, kind: Kind, lead: bool) -> Geometry {
    let f = &livery.train;
    let mut m = Shell::default();
    let (half, end) = (f.width / 2., f.length / 2. - 0.22);
    let front = if matches!(kind, Kind::Cab | Kind::Single) { end - 0.5 } else { end };
    let back = if kind == Kind::Single { -front } else { -end };
    let white = color(0xffffff);
    for [a, b] in bays(f, back, front).into_iter().flat_map(|b| b.panes) {
        m.side(half + 0.006, [f.floor + 0.86, f.floor + 1.61], [a, b], white);
    }
    if lead {
        for x in [-(half - 0.45), half - 0.45] {
            let (y, z) = (f.floor + 0.5, end + 0.012);
            m.quad([[x - 0.15, y + 0.02, z], [x + 0.15, y + 0.02, z], [x + 0.15, y + 0.12, z], [x - 0.15, y + 0.12, z]], white);
        }
    }
    m.finish()
}

/// A plain metro front: painted below, a dark screen above, leaning back.
fn nose(m: &mut Shell, livery: &Livery, front: f64, end: f64, [sill, eave]: [f64; 2], far: bool) {
    let f = &livery.train;
    let half = f.width / 2.;
    // Height, half width and place of the edges of the front.
    let waist = f.floor + 0.72;
    let brow = f.height - 0.12;
    let rows = [[sill, half - 0.14, end - 0.04], [waist, half - 0.12, end], [brow, half - 0.3, end - 0.3]];
    let band = livery.bands.iter().max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0))).map_or(livery.body, |b| b.2);
    let (body, screen) = (color(livery.body), color(GLASS));
    let across = |m: &mut Shell, [y, x, z]: [f64; 3], [v, u, w]: [f64; 3], paint| {
        m.quad([[-x, y, z], [x, y, z], [u, v, w], [-u, v, w]], paint);
    };
    let mid = |t: f64| std::array::from_fn(|k| rows[0][k] + (rows[1][k] - rows[0][k]) * t);
    across(m, rows[0], mid(0.45), body);
    across(m, mid(0.45), mid(0.9), color(band));
    across(m, mid(0.9), rows[1], body);
    across(m, rows[1], rows[2], screen);
    for s in [-1., 1.] {
        let mut cheek = |[y, x, z]: [f64; 3], [v, u, w]: [f64; 3], top: f64, paint| {
            let mut corners = [[s * x, y, z], [s * half, y, front], [s * half, top, front], [s * u, v, w]];
            if s < 0. {
                corners.reverse();
            }
            m.quad(corners, paint);
        };
        cheek(rows[0], rows[1], waist, body);
        cheek(rows[1], rows[2], eave, body);
    }
    // From the brow back to the arc of the roof.
    let [y, x, z] = rows[2];
    m.quad([[-x, y, z], [x, y, z], [half * 0.55, f.height - 0.03, front], [-half * 0.55, f.height - 0.03, front]], body);
    for s in [-1., 1.] {
        let mut corners = [[s * x, y, z], [s * half, eave, front], [s * half * 0.55, f.height - 0.03, front], [s * x, y, z]];
        if s < 0. {
            corners.reverse();
        }
        m.quad(corners, body);
    }
    if !far {
        for s in [-1., 1.] {
            m.block([s * (half - 0.45), f.floor + 0.5, end - 0.02], [0.34, 0.14, 0.05], 0xaeb4b6);
        }
        m.block([0., 0.55, end + 0.06], [0.3, 0.3, 0.4], GEAR);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Trains of a depot come by the hundred.
    #[test]
    fn cars_are_light_and_keep_to_their_length() {
        for code in ["K1S", "K2", "K3", "K3R", "K5", "K8", "K9", "Ke", "Kb", "Kk", "Km"] {
            let livery = Livery::of(code);
            for kind in [Kind::Cab, Kind::Single, Kind::Coach, Kind::Motor] {
                let [near, middle, far] = DETAILS.map(|d| car(&livery, kind, d));
                assert!(near.triangles() < 700 && middle.triangles() < 420 && far.triangles() < 90,
                    "{code} {kind:?}: {} {} {}", near.triangles(), middle.triangles(), far.triangles());
                for g in [near, middle, far] {
                    let b = g.bounding_box();
                    let reach = livery.train.length / 2. + 0.06;
                    assert!(b.min.z >= -reach && b.max.z <= reach, "{code} {kind:?} {b:?}");
                    assert!(b.min.y >= 0. && b.max.y < livery.train.height + 0.4);
                    assert!(b.max.x <= livery.train.width / 2. + 0.01);
                }
            }
        }
    }
    /// Light shows in the windows only, clear of the glass.
    #[test]
    fn lit_windows_lie_outside_the_glass() {
        for code in ["K1", "K2", "K9", "Kb", "Kk"] {
            let livery = Livery::of(code);
            let g = glow(&livery, Kind::Coach, false);
            assert!(g.triangles() >= 8 && g.triangles() < 90);
            assert_eq!(glow(&livery, Kind::Coach, true).triangles(), g.triangles() + 4);
            for v in &g.vertices {
                let off = v.position[0].abs() as f64 - livery.train.width / 2.;
                assert!(off > 0.004 && off < 0.01 && v.normal[0] * v.position[0] > 0.);
            }
        }
    }
    /// Every wall faces outwards.
    #[test]
    fn sides_face_out() {
        let g = car(&Livery::of("K2"), Kind::Coach, Detail::Far);
        let half = g.bounding_box().max.x;
        for v in g.vertices.iter().filter(|v| (v.position[0].abs() as f64 - half).abs() < 1e-5 && v.normal[1].abs() < 0.01 && v.normal[2].abs() < 0.01) {
            assert!(v.normal[0] * v.position[0] > 0.);
        }
        let roof = g.vertices.iter().filter(|v| v.position[1] as f64 > 3.6);
        assert!(roof.clone().count() > 0 && roof.into_iter().all(|v| v.normal[1] > -0.01));
    }
}

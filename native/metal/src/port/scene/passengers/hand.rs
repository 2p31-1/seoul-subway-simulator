//! Hands: one shape bent into what people do with them. The fingers are bent
//! while a mesh is built, joint by joint, and the bones of `rig` then carry
//! the finished hand.
//!
//! Places on a hand are given in metres from the wrist of the resting
//! figure: along the hand to the knuckles, towards the thumb, and out of
//! the back of the hand.
use super::rig::{self, REST, Turn, V3, Zone, add, arm, cross, dot, ease, mix, scale, sub, unit};
use super::shapes;
use crate::geom::{Extra, Geometry, Has, Vertex};
use seoul_math::{cos, sin};
use std::collections::HashMap;
use std::sync::LazyLock;

/// What the hands of somebody are doing, together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fingers {
    Loose,
    /// The right hand holds a phone, its thumb on the glass.
    Watching,
    /// Both hold it.
    Typing,
    /// Lying flat on something.
    Resting,
    /// Out of sight in the coat.
    Pockets,
    /// The left hand holds a strap.
    Strap,
    /// The same with a phone in the right one.
    StrapWatching,
    /// The right hand holds what somebody carries, and the left a strap too.
    Carrying,
    StrapCarrying,
}
pub const FINGERS: [Fingers; 8] = [Fingers::Loose, Fingers::Watching, Fingers::Typing, Fingers::Resting, Fingers::Strap, Fingers::StrapWatching, Fingers::Carrying, Fingers::StrapCarrying];
/// Of a slight and of a strong hand.
pub const SHAPES: usize = 2;

/// Knuckle, two joints and the tip from the index to the little finger, then
/// the thumb from the wrist. Measured on the shapes in `shapes`.
const JOINTS: [[V3; 4]; 5] = [
    [[0.0710, 0.0170, -0.0080], [0.1080, 0.0247, -0.0190], [0.1265, 0.0268, -0.0290], [0.1420, 0.0282, -0.0352]],
    [[0.0730, -0.0005, -0.0055], [0.1130, -0.0022, -0.0165], [0.1335, -0.0046, -0.0255], [0.1513, -0.0070, -0.0312]],
    [[0.0700, -0.0165, -0.0055], [0.1080, -0.0245, -0.0135], [0.1245, -0.0290, -0.0193], [0.1410, -0.0317, -0.0248]],
    [[0.0630, -0.0285, -0.0060], [0.0900, -0.0400, -0.0127], [0.1015, -0.0447, -0.0190], [0.1117, -0.0469, -0.0218]],
    [[0.0180, 0.0200, -0.0120], [0.0450, 0.0340, -0.0270], [0.0645, 0.0465, -0.0425], [0.0790, 0.0570, -0.0560]],
];
const THUMB: usize = 4;
/// The shapes are modelled with the palm turned a little to the back.
const ROLL: f64 = 0.70;

/// The phone in the right hand: how far its middle is from the wrist, and
/// how far its long side leans from the thumb to the fingers.
const TILT: f64 = 0.62;
pub const PHONE: [f64; 3] = [0.0725, 0.1500, 0.0082];
struct Pose {
    /// Bend of each finger at its three joints, and how far it is spread
    /// towards the thumb.
    fingers: [[f64; 4]; 4],
    /// Where the tip of the thumb goes.
    thumb: Option<V3>,
}
/// Across the phone, up along it and out of its glass, from the wrist.
fn on_phone(across: f64, up: f64, out: f64) -> V3 {
    let (s, c) = (sin(TILT), cos(TILT));
    [c * across + s * up, c * up - s * across, -out]
}
const MIDDLE: V3 = [0.0745, 0.0700, 0.0305];
/// The other hand holds the same phone from the other side, behind the
/// fingers of the first.
const BEHIND: f64 = 0.009;

fn pose(what: Fingers, side: usize) -> Pose {
    let glass = MIDDLE[2] + PHONE[2] / 2. + 0.0055;
    match (what, side) {
        (Fingers::Watching | Fingers::StrapWatching, 1) => Pose {
            fingers: [[-0.13, -0.10, -0.05, -0.20], [-0.13, 0.12, 1.15, -0.04], [-0.12, 0.42, 1.10, 0.10], [-0.10, 0.50, 1.00, 0.22]],
            thumb: Some(on_phone(MIDDLE[0] - 0.006, MIDDLE[1] + 0.004, glass)),
        },
        (Fingers::Typing, _) => {
            let behind = if side == 0 { BEHIND } else { 0. };
            Pose {
                fingers: [[-0.13, -0.10, 0.02, -0.16], [-0.13, -0.02, 0.55, -0.02], [-0.12, 0.10, 0.70, 0.12], [-0.10, 0.45, 0.80, 0.24]],
                thumb: Some(on_phone(MIDDLE[0] - 0.012 + 0.004 * side as f64, MIDDLE[1] - 0.030 + 0.010 * side as f64, glass + 1.6 * behind)),
            }
        }
        // Closed around the bar, the thumb over the fingers.
        (Fingers::Strap | Fingers::StrapWatching, 0) | (Fingers::Carrying, 1) | (Fingers::StrapCarrying, _) => {
            Pose { fingers: [[0.80, 1.30, 0.75, -0.10], [0.86, 1.32, 0.75, -0.01], [0.88, 1.30, 0.75, 0.07], [0.90, 1.22, 0.70, 0.14]], thumb: Some([0.0720, 0.0230, -0.0520]) }
        }
        // One hand watches, the other lies on the thigh.
        (Fingers::Resting, _) | (Fingers::Watching, _) => {
            Pose { fingers: [[-0.10, 0.22, 0.12, -0.17], [-0.08, 0.28, 0.16, -0.02], [-0.02, 0.31, 0.18, 0.12], [0.05, 0.33, 0.18, 0.26]], thumb: Some([0.0800, 0.0560, -0.0330]) }
        }
        // Bent a little more from finger to finger.
        _ => Pose { fingers: [[0.10, 0.12, 0.05, -0.20], [0.16, 0.20, 0.10, -0.02], [0.22, 0.26, 0.14, 0.12], [0.26, 0.28, 0.14, 0.26]], thumb: Some([0.0850, 0.0440, -0.0420]) },
    }
}

/// The directions of a hand of the resting figure.
pub fn axes(side: usize) -> [V3; 3] {
    let s = if side == 0 { 1. } else { -1. };
    let along = unit(sub(REST[arm(side, rig::FINGERS)], REST[arm(side, rig::HAND)]));
    let back = unit([-s * along[1], s * along[0], 0.]);
    [along, unit(sub([0., 0., 1.], scale(along, along[2]))), back]
}
fn out_of([along, thumb, back]: &[V3; 3], v: V3) -> V3 {
    add(scale(*along, v[0]), add(scale(*thumb, v[1]), scale(*back, v[2])))
}
/// Middle, up and out of the glass of the phone in the resting hand.
pub fn phone(side: usize) -> [V3; 3] {
    let at = axes(side);
    let behind = if side == 0 { BEHIND } else { 0. };
    let middle = add(REST[arm(side, rig::HAND)], out_of(&at, on_phone(MIDDLE[0], MIDDLE[1], MIDDLE[2] + behind)));
    [middle, out_of(&at, on_phone(0., 1., 0.)), out_of(&at, [0., 0., -1.])]
}
/// The wrist and the turn of a hand that holds a phone whose middle is `at`,
/// its top towards `up` and its glass towards `face`, square to each other.
pub fn holding(side: usize, height: f64, at: V3, up: V3, face: V3) -> (V3, Turn) {
    let [middle, own_up, own_face] = phone(side);
    let turn = Turn::onto(own_up, own_face, up, face);
    (sub(at, turn.apply(scale(sub(middle, REST[arm(side, rig::HAND)]), height))), turn)
}

/// The middle of what a closed hand is around.
const BAR: V3 = [0.0860, -0.0040, -0.0265];
/// The same from the wrist of the resting hand.
pub fn bar(side: usize, height: f64) -> V3 {
    scale(out_of(&axes(side), BAR), height)
}
/// The wrist and the turn of a hand closed around a bar at `at`, its fingers
/// up along `up` and its back towards `out`.
pub fn gripping(side: usize, height: f64, at: V3, up: V3, out: V3) -> (V3, Turn) {
    let turn = laid(side, up, out);
    (sub(at, turn.apply(bar(side, height))), turn)
}

/// The turn of a hand whose fingers point along `to`, its back towards `up`.
pub fn laid(side: usize, to: V3, up: V3) -> Turn {
    let [along, _, back] = axes(side);
    let to = unit(to);
    let up = unit(sub(up, scale(to, dot(up, to))));
    Turn::onto(along, back, to, up)
}

/// A turn about a point.
#[derive(Clone, Copy)]
struct Bend {
    turn: Turn,
    move_: V3,
}
impl Bend {
    const NONE: Self = Self { turn: Turn::NONE, move_: [0.; 3] };
    fn about(p: V3, axis: V3, a: f64) -> Self {
        let ([x, y, z], s, c) = (unit(axis), sin(a), cos(a));
        let k = 1. - c;
        let turn = Turn([
            [c + x * x * k, x * y * k - z * s, x * z * k + y * s],
            [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
            [z * x * k - y * s, z * y * k + x * s, c + z * z * k],
        ]);
        Self { turn, move_: sub(p, turn.apply(p)) }
    }
    fn apply(&self, p: V3) -> V3 {
        add(self.turn.apply(p), self.move_)
    }
    /// First `other`, then this.
    fn after(&self, other: &Self) -> Self {
        Self { turn: self.turn.after(&other.turn), move_: self.apply(other.move_) }
    }
}
/// How each of the three parts of a finger moves.
fn bends(joints: &[V3; 4], [knuckle, middle, last, spread]: [f64; 4]) -> [Bend; 3] {
    let hinge = |i: usize| cross(sub(joints[i + 1], joints[i]), [0., 0., -1.]);
    let first = Bend::about(joints[0], hinge(0), knuckle).after(&Bend::about(joints[0], [0., 0., 1.], spread));
    let second = first.after(&Bend::about(joints[1], hinge(1), middle));
    [first, second, second.after(&Bend::about(joints[2], hinge(2), last))]
}
/// Bends the thumb so that its tip comes to `to`, most of it at the wrist
/// and the knuckle.
fn reach(joints: &[V3; 4], to: V3) -> [Bend; 3] {
    let mut out = [Bend::NONE; 3];
    for _ in 0..40 {
        for (i, share) in [(0, 0.5), (1, 0.4), (2, 0.08)] {
            let at = out[i].apply(joints[i]);
            let (a, b) = (unit(sub(out[2].apply(joints[3]), at)), unit(sub(to, at)));
            let axis = cross(a, b);
            let angle = rig::length(axis).asin() * share;
            if angle > 1e-6 {
                let turn = Bend::about(at, axis, angle);
                out[i..].iter_mut().for_each(|b| *b = turn.after(b));
            }
        }
    }
    out
}

/// How far a point is from a finger, less its thickness.
fn gap(joints: &[V3; 4], p: V3, thick: f64) -> f64 {
    let far = joints.windows(2).map(|w| {
        let d = sub(w[1], w[0]);
        let t = (dot(sub(p, w[0]), d) / dot(d, d)).clamp(0., 1.);
        rig::length(sub(p, mix(w[0], w[1], t)))
    });
    far.fold(f64::MAX, f64::min) - thick
}
/// How much of each part of a finger moves a point: none of it behind the
/// knuckle, all of the last at the tip.
fn along(joints: &[V3; 4], widths: [f64; 3], p: V3) -> [f64; 3] {
    let passed = |i: usize| {
        let on = unit(sub(joints[i + 1], joints[i]));
        let dir = if i == 0 { on } else { unit(add(on, unit(sub(joints[i], joints[i - 1])))) };
        ease(dot(sub(p, joints[i]), dir) / widths[i] * 0.5 + 0.5)
    };
    let [a, b, c] = [0, 1, 2].map(passed);
    [a * (1. - b), a * b * (1. - c), a * b * c]
}

/// A left hand as it is modelled, on its own axes.
struct Shape {
    points: Vec<V3>,
    colors: Vec<[f32; 3]>,
    triangles: Vec<[u32; 3]>,
}
static MODELS: LazyLock<Vec<Shape>> = LazyLock::new(|| {
    let read = |shape: usize| {
        let g = shapes::hands(shape).expect("both hands come with the game");
        let (at, wrist) = (axes(0), REST[arm(0, rig::HAND)]);
        let mut seen: HashMap<[u32; 3], u32> = HashMap::new();
        let mut out = Shape { points: vec![], colors: vec![], triangles: vec![] };
        // Vertices that only differ in how they are lit become one.
        let to: Vec<Option<u32>> = g
            .vertices
            .iter()
            .map(|v| {
                (v.position[0] > 0.).then(|| {
                    *seen.entry(v.position.map(f32::to_bits)).or_insert_with(|| {
                        let p = sub(v.position.map(f64::from), wrist);
                        let [a, t, b] = at.map(|d| dot(p, d));
                        // The arm keeps its own turn.
                        let (s, c) = (sin(ROLL * ease((a + 0.045) / 0.045)), cos(ROLL * ease((a + 0.045) / 0.045)));
                        out.points.push([a, c * t + s * b, c * b - s * t]);
                        out.colors.push(v.color);
                        out.points.len() as u32 - 1
                    })
                })
            })
            .collect();
        for t in g.indices.chunks_exact(3) {
            if let [Some(a), Some(b), Some(c)] = [t[0], t[1], t[2]].map(|i| to[i as usize])
                && a != b && b != c && c != a
            {
                out.triangles.push([a, b, c]);
            }
        }
        out
    };
    (0..SHAPES).map(read).collect()
});

/// Both hands, on the resting figure.
pub fn hands(shape: usize, what: Fingers) -> Geometry {
    let model = &MODELS[shape];
    let mut g = Geometry { has: Has { normal: true, uv: false, color: true }, ..Geometry::default() };
    let (mut bones, mut weights) = (vec![], vec![]);
    for side in 0..2 {
        let pose = pose(what, side);
        let moves: [[Bend; 3]; 5] = std::array::from_fn(|i| match pose.fingers.get(i) {
            Some(f) => bends(&JOINTS[i], *f),
            None => pose.thumb.map_or([Bend::NONE; 3], |to| reach(&JOINTS[THUMB], to)),
        });
        let bent = |p: V3| {
            let gaps: [f64; 5] = std::array::from_fn(|i| gap(&JOINTS[i], p, if i == THUMB { 0.0105 } else { 0.0075 }));
            let least = gaps.iter().copied().fold(f64::MAX, f64::min);
            let near = gaps.map(|g| rig::ease(1. - (g - least) / 0.0045));
            let all: f64 = near.iter().sum();
            let mut to = [0.; 3];
            for i in 0..5 {
                let share = along(&JOINTS[i], if i == THUMB { [0.026, 0.011, 0.009] } else { [0.014, 0.0085, 0.007] }, p);
                let mut own = scale(p, 1. - share.iter().sum::<f64>());
                for (m, w) in moves[i].iter().zip(share) {
                    own = add(own, scale(m.apply(p), w));
                }
                to = add(to, scale(own, near[i] / all));
            }
            to
        };
        let points: Vec<V3> = model.points.iter().map(|p| bent(*p)).collect();
        let (at, wrist) = (axes(side), REST[arm(side, rig::HAND)]);
        let start = g.vertices.len() as u32;
        let placed: Vec<V3> = points.iter().map(|p| add(wrist, out_of(&at, *p))).collect();
        let mut normals = vec![[0.; 3]; placed.len()];
        for t in &model.triangles {
            // The right hand is a mirror image.
            let [a, b, c] = if side == 0 { *t } else { [t[0], t[2], t[1]] };
            let [p, q, r] = [a, b, c].map(|i| placed[i as usize]);
            let n = cross(sub(q, p), sub(r, p));
            for i in [a, b, c] {
                normals[i as usize] = add(normals[i as usize], n);
            }
            g.indices.extend([a, b, c].map(|i| start + i));
        }
        for (i, p) in placed.iter().enumerate() {
            g.vertices.push(Vertex { position: p.map(|v| v as f32), normal: unit(normals[i]).map(|v| v as f32), color: model.colors[i], ..Vertex::default() });
            let turn = ease((model.points[i][0] + 0.016) / 0.026);
            bones.extend([arm(side, rig::HAND), arm(side, rig::FORE), 0, Zone::Skin as usize].map(|b| b as f32));
            weights.extend([turn, 1. - turn, 0.].map(|w| w as f32));
        }
    }
    g.extra = vec![Extra::f32("riderBones", 4, bones), Extra::f32("riderWeights", 3, weights)];
    g
}

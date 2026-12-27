//! The bones of a person, and the matrices that carry a mesh along with
//! them.
//!
//! Every piece of a person (head, top, bottoms, bag) is modelled on the same
//! resting figure: 1.72 m tall in shoes, soles at y = 0, facing +Z with the
//! left hand at +X, arms straight down 12 degrees off the body, palms
//! inwards. `REST` has its joints. Bones have no turn of their own at rest,
//! so a turn of the identity leaves a piece as it was modelled.
use super::hand::Fingers;
use seoul_math::{atan2, cos, sin};

pub type V3 = [f64; 3];
pub const BONES: usize = 23;
/// Colours a person can have changed: see `Zone`.
pub const ZONES: usize = 8;
/// Texels per person: three rows of a matrix for each bone, the zones, and
/// the height of the hem that hides the trousers beside both fabrics, and the
/// place under the lamps of a car and a platform: see `cast::Lamps`.
pub const ROW: usize = BONES * 3 + ZONES + 3;

pub const PELVIS: usize = 0;
pub const SPINE: usize = 1;
pub const CHEST: usize = 2;
pub const NECK: usize = 3;
pub const HEAD: usize = 4;
/// The bones of an arm from the collarbone out. Side 0 is the left, +X.
pub const fn arm(side: usize, k: usize) -> usize {
    5 + side * 5 + k
}
pub const COLLAR: usize = 0;
pub const UPPER: usize = 1;
pub const FORE: usize = 2;
pub const HAND: usize = 3;
pub const FINGERS: usize = 4;
/// The bones of a leg from the hip down.
pub const fn leg(side: usize, k: usize) -> usize {
    15 + side * 4 + k
}
pub const THIGH: usize = 0;
pub const SHIN: usize = 1;
pub const FOOT: usize = 2;
pub const TOES: usize = 3;

/// What part of a person a vertex belongs to, for its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Zone {
    /// Keeps the colour of the vertex.
    Fixed,
    Skin,
    Hair,
    Outer,
    Inner,
    Bottom,
    Shoes,
    Bag,
}

const fn left(x: f64, y: f64, z: f64) -> [V3; 2] {
    [[x, y, z], [-x, y, z]]
}
/// The front of a long coat in the lap of somebody seated: it lies on the thighs and falls between
/// them, instead of standing off as round as it hung. `p` is on the resting figure, `up` how upright
/// the thigh of its side still is, 1 when standing, and `under` how far below the cloth, as the
/// lining. The same sum as in `rider.rs` of the renderer. How near it lies is an estimate.
pub fn drape([x, y, z]: V3, up: f64, under: f64) -> V3 {
    let way = ease((0.8 - up) / 0.6) * ease((0.87 - y) / 0.12) * ease((0.215 - x.abs()) / 0.03);
    let across = (x.abs() - 0.090) / 0.112;
    let lap = 0.006 + (0.102 - under) * (1. - across * across).max(0.10).sqrt();
    [x, y, z - 0.72 * way * (z - lap).max(0.)]
}
/// Joints of the resting figure.
pub const REST: [V3; BONES] = {
    let mut out = [[0.; 3]; BONES];
    out[PELVIS] = [0., 0.930, 0.];
    out[SPINE] = [0., 1.040, -0.005];
    out[CHEST] = [0., 1.170, -0.010];
    out[NECK] = [0., 1.420, -0.010];
    out[HEAD] = [0., 1.500, 0.];
    let limbs = [
        (COLLAR, true, left(0.030, 1.385, 0.)),
        (UPPER, true, left(0.160, 1.355, -0.005)),
        (FORE, true, left(0.2178, 1.083, -0.010)),
        (HAND, true, left(0.2687, 0.8434, 0.)),
        (FINGERS, true, left(0.2864, 0.7603, 0.002)),
        (THIGH, false, left(0.088, 0.893, 0.)),
        (SHIN, false, left(0.092, 0.491, 0.012)),
        (FOOT, false, left(0.094, 0.112, 0.)),
        (TOES, false, left(0.100, 0.035, 0.125)),
    ];
    let mut i = 0;
    while i < limbs.len() {
        let (bone, upper, at) = limbs[i];
        let mut s = 0;
        while s < 2 {
            out[if upper { arm(s, bone) } else { leg(s, bone) }] = at[s];
            s += 1;
        }
        i += 1;
    }
    out
};
/// Bones come after those they hang from.
pub fn parent(bone: usize) -> Option<usize> {
    match bone {
        PELVIS => None,
        SPINE => Some(PELVIS),
        CHEST => Some(SPINE),
        NECK => Some(CHEST),
        HEAD => Some(NECK),
        5..=14 if (bone - 5) % 5 == COLLAR => Some(CHEST),
        15.. if (bone - 15) % 4 == THIGH => Some(PELVIS),
        _ => Some(bone - 1),
    }
}

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn scale(a: V3, k: f64) -> V3 {
    a.map(|v| v * k)
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn length(a: V3) -> f64 {
    dot(a, a).sqrt()
}
pub fn unit(a: V3) -> V3 {
    scale(a, 1. / length(a).max(1e-9))
}
pub fn mix(a: V3, b: V3, t: f64) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
/// From 0 to 1 with level ends.
pub fn ease(n: f64) -> f64 {
    let q = n.clamp(0., 1.);
    q * q * (3. - 2. * q)
}

/// A rotation, as rows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn(pub [V3; 3]);
impl Turn {
    pub const NONE: Self = Self([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
    /// Positive leans forward, from +Y to +Z.
    pub fn x(a: f64) -> Self {
        let (s, c) = (sin(a), cos(a));
        Self([[1., 0., 0.], [0., c, -s], [0., s, c]])
    }
    /// Positive faces left, from +Z to +X.
    pub fn y(a: f64) -> Self {
        let (s, c) = (sin(a), cos(a));
        Self([[c, 0., s], [0., 1., 0.], [-s, 0., c]])
    }
    /// Positive tilts right, from +Y to -X.
    pub fn z(a: f64) -> Self {
        let (s, c) = (sin(a), cos(a));
        Self([[c, -s, 0.], [s, c, 0.], [0., 0., 1.]])
    }
    pub fn apply(&self, v: V3) -> V3 {
        self.0.map(|r| dot(r, v))
    }
    /// First `other`, then this.
    pub fn after(&self, other: &Self) -> Self {
        let t = other.transposed();
        Self(self.0.map(|r| t.0.map(|c| dot(r, c))))
    }
    pub fn transposed(&self) -> Self {
        let m = &self.0;
        Self(std::array::from_fn(|i| std::array::from_fn(|j| m[j][i])))
    }
    /// Between two turns that are not far apart.
    pub fn toward(&self, other: &Self, t: f64) -> Self {
        let rows: [V3; 3] = std::array::from_fn(|i| mix(self.0[i], other.0[i], t));
        let a = unit(rows[0]);
        let b = unit(sub(rows[1], scale(a, dot(rows[1], a))));
        Self([a, b, cross(a, b)])
    }
    /// The turn that takes the directions `a` and `b`, square to each
    /// other, to `c` and `d`.
    pub fn onto(a: V3, b: V3, c: V3, d: V3) -> Self {
        let from = Self([a, b, cross(a, b)]);
        let to = Self([c, d, cross(c, d)]).transposed();
        to.after(&from)
    }
}

/// How somebody is built, as factors on the resting figure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Build {
    /// Of everything.
    pub height: f64,
    /// Length of the legs alone.
    pub legs: f64,
    /// Breadth of the shoulders and chest.
    pub shoulders: f64,
    /// Thickness of the trunk and limbs.
    pub girth: f64,
    /// Of the head alone. Children have large ones.
    pub head: f64,
    /// Length of the neck alone.
    pub neck: f64,
}
impl Build {
    pub const PLAIN: Self = Self { height: 1., legs: 1., shoulders: 1., girth: 1., head: 1., neck: 1. };
    /// Stretch of a bone along the axes of the resting figure.
    fn stretch(&self, bone: usize) -> V3 {
        let h = self.height;
        let k = match bone {
            PELVIS | SPINE => [self.girth, 1., self.girth],
            CHEST => [self.shoulders, 1., self.girth],
            NECK => [1., self.neck, 1.].map(|k| k * self.head.sqrt()),
            HEAD => [self.head; 3],
            5..=14 => match (bone - 5) % 5 {
                COLLAR => [self.shoulders, 1., self.girth],
                UPPER | FORE => [self.girth, 1., self.girth],
                _ => [1.; 3],
            },
            _ => match (bone - 15) % 4 {
                THIGH | SHIN => [self.girth, self.legs, self.girth],
                _ => [1.; 3],
            },
        };
        scale(k, h)
    }
    /// From the joint a bone hangs from to its own, without any turns.
    fn reach(&self, bone: usize) -> V3 {
        let Some(p) = parent(bone) else { return scale(REST[bone], self.height) };
        let (v, k) = (sub(REST[bone], REST[p]), self.stretch(p));
        // The hips stay as wide as the trousers made for them.
        std::array::from_fn(|i| v[i] * k[i])
    }
    /// Height of the hip joints above the ground when standing straight.
    pub fn hip(&self) -> f64 {
        self.height * (REST[leg(0, FOOT)][1] + (REST[leg(0, THIGH)][1] - REST[leg(0, FOOT)][1]) * self.legs)
    }
    /// Lengths of the thigh and the shin.
    pub fn shanks(&self) -> [f64; 2] {
        [length(self.reach(leg(0, SHIN))), length(self.reach(leg(0, FOOT)))]
    }
}

/// Where a foot is, in the space of the person.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foot {
    /// The ankle.
    pub at: V3,
    pub yaw: f64,
    /// Positive points the toes down.
    pub pitch: f64,
    /// Bend of the toes back up.
    pub toes: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hold {
    /// Hanging from the shoulder: forward swing, away from the body, and the
    /// bend of the elbow.
    Hang { swing: f64, out: f64, bend: f64 },
    /// The wrist at a place in the space of the person, the elbow towards
    /// `elbow`, and a turn of the hand about the forearm and at the wrist.
    Reach { at: V3, elbow: V3, twist: f64, bend: f64 },
    /// The wrist at a place with the hand turned just so, as around a phone.
    Set { at: V3, elbow: V3, turn: Turn },
}
/// What to do with the body. Angles are in radians and small ones add up
/// from the pelvis to the head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stance {
    /// Between the hip joints.
    pub hips: V3,
    /// Lean forward, turn left and tilt right of the pelvis.
    pub pelvis: V3,
    /// Of the trunk over the pelvis.
    pub trunk: V3,
    /// Of the head over the trunk.
    pub head: V3,
    pub feet: [Foot; 2],
    /// How far the knees point outwards.
    pub knees: [f64; 2],
    pub hands: [Hold; 2],
    pub fingers: Fingers,
    /// How far the shoulders are lifted over those of the resting figure, which
    /// are square, as a part of the height.
    pub shrug: f64,
    /// What stands beside them or hangs from a hand: see `load`.
    pub load: Option<Carried>,
}
/// A thing somebody has along, in the space of the person.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carried {
    /// Of `Piece::Load`.
    pub piece: usize,
    pub at: V3,
    pub turn: Turn,
}

/// A place and a turn for every bone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skeleton {
    pub at: [V3; BONES],
    pub turn: [Turn; BONES],
}

/// Reach from `a` towards `c` with two bones, the joint between them bent
/// towards `pole`. Returns that joint, the end and the hinge.
fn two_bones(a: V3, c: V3, [l1, l2]: [f64; 2], pole: V3) -> [V3; 3] {
    let to = sub(c, a);
    let far = length(to).clamp((l1 - l2).abs() + 1e-4, (l1 + l2) * 0.9995);
    let dir = unit(to);
    let side = unit(sub(pole, scale(dir, dot(pole, dir))));
    let along = (l1 * l1 - l2 * l2 + far * far) / (2. * far);
    let off = (l1 * l1 - along * along).max(0.).sqrt();
    let joint = add(a, add(scale(dir, along), scale(side, off)));
    [joint, add(a, scale(dir, far)), unit(cross(side, dir))]
}
/// The turn of a bone that rests along `from`, whose hinge is `rest`, to a
/// new direction and hinge.
fn aim(from: V3, rest: V3, dir: V3, hinge: V3) -> Turn {
    let from = unit(from);
    let square = |d: V3, h: V3| unit(sub(h, scale(d, dot(h, d))));
    let dir = unit(dir);
    Turn::onto(from, square(from, rest), dir, square(dir, hinge))
}

impl Skeleton {
    pub fn new(build: &Build, s: &Stance) -> Self {
        let mut out = Self { at: [[0.; 3]; BONES], turn: [Turn::NONE; BONES] };
        let lean = |v: V3| Turn::y(v[1]).after(&Turn::x(v[0])).after(&Turn::z(v[2]));
        let set = |out: &mut Self, bone: usize, turn: Turn| {
            out.turn[bone] = turn;
            if let Some(p) = parent(bone) {
                out.at[bone] = add(out.at[p], out.turn[p].apply(build.reach(bone)));
            }
        };
        let pelvis = lean(s.pelvis);
        // The hip joints are what `hips` places, a little below the pelvis.
        let drop = (REST[PELVIS][1] - REST[leg(0, THIGH)][1]) * build.height;
        out.at[PELVIS] = add(s.hips, pelvis.apply([0., drop, 0.]));
        set(&mut out, PELVIS, pelvis);
        let half = lean(scale(s.trunk, 0.5));
        set(&mut out, SPINE, pelvis.after(&half));
        let chest = pelvis.after(&half).after(&half);
        set(&mut out, CHEST, chest);
        let nod = lean(scale(s.head, 0.4));
        set(&mut out, NECK, chest.after(&nod));
        set(&mut out, HEAD, chest.after(&nod).after(&lean(scale(s.head, 0.6))));
        for side in 0..2 {
            let sign = if side == 0 { 1. } else { -1. };
            let bone = |k| arm(side, k);
            // The collarbone follows an arm raised past the shoulder.
            let raised = match s.hands[side] {
                Hold::Reach { at, .. } | Hold::Set { at, .. } => ((at[1] - out.at[CHEST][1]) / build.height / 0.5 - 0.35).clamp(0., 1.),
                Hold::Hang { .. } => 0.,
            };
            set(&mut out, bone(COLLAR), chest.after(&Turn::z(sign * 0.38 * raised)));
            // Moved and not turned, or the coat opens where a sleeve is set in.
            let lift = chest.apply([0., s.shrug * build.height * (1. - raised), 0.]);
            out.at[bone(COLLAR)] = add(out.at[bone(COLLAR)], lift);
            set(&mut out, bone(UPPER), chest);
            match s.hands[side] {
                Hold::Hang { swing, out: apart, bend } => {
                    // The arms rest 12 degrees off the body, more than most hang.
                    let upper = chest.after(&Turn::x(-swing)).after(&Turn::z(sign * (apart - 0.12)));
                    set(&mut out, bone(UPPER), upper);
                    let fore = upper.after(&Turn::x(-bend)).after(&Turn::z(-sign * 0.10 * bend));
                    set(&mut out, bone(FORE), fore);
                    set(&mut out, bone(HAND), fore.after(&Turn::y(sign * 0.70)));
                }
                Hold::Reach { at, elbow, .. } | Hold::Set { at, elbow, .. } => {
                    let shoulder = out.at[bone(UPPER)];
                    let lengths = [length(build.reach(bone(FORE))), length(build.reach(bone(HAND)))];
                    let [joint, end, hinge] = two_bones(shoulder, at, lengths, elbow);
                    let rest = [-1., 0., 0.];
                    set(&mut out, bone(UPPER), aim(build.reach(bone(FORE)), rest, sub(joint, shoulder), hinge));
                    let fore = aim(build.reach(bone(HAND)), rest, sub(end, joint), hinge);
                    set(&mut out, bone(FORE), fore);
                    let turned = match s.hands[side] {
                        Hold::Set { turn, .. } => turn,
                        Hold::Reach { twist, bend, .. } => fore.after(&Turn::y(sign * twist)).after(&Turn::z(-sign * bend)),
                        Hold::Hang { .. } => unreachable!(),
                    };
                    set(&mut out, bone(HAND), turned);
                }
            }
            let hand = out.turn[bone(HAND)];
            set(&mut out, bone(FINGERS), hand);

            let bone = |k| leg(side, k);
            set(&mut out, bone(THIGH), pelvis);
            let (hip, foot) = (out.at[bone(THIGH)], s.feet[side]);
            let pole = Turn::y(0.5 * (foot.yaw + s.pelvis[1]) + sign * s.knees[side]).apply([0., 0.35, 1.]);
            let [knee, end, hinge] = two_bones(hip, foot.at, build.shanks(), pole);
            let rest = [1., 0., 0.];
            set(&mut out, bone(THIGH), aim(build.reach(bone(SHIN)), rest, sub(knee, hip), hinge));
            set(&mut out, bone(SHIN), aim(build.reach(bone(FOOT)), rest, sub(end, knee), hinge));
            let flat = Turn::y(foot.yaw).after(&Turn::x(foot.pitch));
            set(&mut out, bone(FOOT), flat);
            set(&mut out, bone(TOES), flat.after(&Turn::x(-foot.toes)));
        }
        out
    }
    /// Where a point of the resting figure on a bone has gone.
    pub fn carry(&self, build: &Build, bone: usize, p: V3) -> V3 {
        let (k, v) = (build.stretch(bone), sub(p, REST[bone]));
        add(self.at[bone], self.turn[bone].apply(std::array::from_fn(|i| v[i] * k[i])))
    }
    /// The matrices as the shader reads them.
    pub fn write(&self, build: &Build, out: &mut Vec<[f32; 4]>) {
        for bone in 0..BONES {
            let (k, o) = (build.stretch(bone), self.carry(build, bone, [0.; 3]));
            for (row, o) in self.turn[bone].0.iter().zip(o) {
                out.push([(row[0] * k[0]) as f32, (row[1] * k[1]) as f32, (row[2] * k[2]) as f32, o as f32]);
            }
        }
    }
}

/// The heading that takes +Z to a direction on the ground.
pub fn heading(to: V3) -> f64 {
    atan2(to[0], to[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn upright(b: &Build) -> Stance {
        let foot = |side: usize| Foot { at: Skeleton::rest(b).at[leg(side, FOOT)], yaw: 0., pitch: 0., toes: 0. };
        Stance {
            hips: [0., b.hip(), 0.],
            pelvis: [0.; 3],
            trunk: [0.; 3],
            head: [0.; 3],
            feet: [foot(0), foot(1)],
            knees: [0.; 2],
            hands: [Hold::Hang { swing: 0., out: 0.12, bend: 0. }; 2],
            fingers: Fingers::Loose,
            shrug: 0.,
            load: None,
        }
    }
    impl Skeleton {
        /// Everything in line with the resting figure, whatever the build.
        fn rest(b: &Build) -> Self {
            let mut out = Self { at: [[0.; 3]; BONES], turn: [Turn::NONE; BONES] };
            out.at[PELVIS] = [0., b.hip() + 0.037 * b.height, 0.];
            for i in 1..BONES {
                out.at[i] = add(out.at[parent(i).unwrap()], b.reach(i));
            }
            out
        }
    }
    fn near(a: V3, b: V3, gap: f64) {
        assert!(length(sub(a, b)) < gap, "{a:?} {b:?}");
    }

    #[test]
    fn standing_straight_is_the_resting_figure() {
        let s = Skeleton::new(&Build::PLAIN, &upright(&Build::PLAIN));
        for i in 0..BONES {
            // The leg is a shade bent, for the two bones are never in line.
            // Hands turn further in than at rest.
            near(s.at[i], REST[i], if i == arm(0, FINGERS) || i == arm(1, FINGERS) { 0.013 } else { 0.006 });
        }
        let mut rows = vec![];
        s.write(&Build::PLAIN, &mut rows);
        assert_eq!(rows.len(), BONES * 3);
    }
    #[test]
    fn feet_and_hands_go_where_they_are_sent() {
        for b in [Build::PLAIN, Build { height: 0.7, legs: 0.93, shoulders: 0.9, girth: 0.9, head: 1.3, neck: 0.8 }] {
            let mut s = upright(&b);
            s.hips[1] *= 0.93;
            s.feet[0].at = [0.1 * b.height, 0.2 * b.height, 0.2 * b.height];
            let to = [-0.05 * b.height, 1.25 * b.height, 0.3 * b.height];
            s.hands[1] = Hold::Reach { at: to, elbow: [-0.5, -1., -0.2], twist: 0., bend: 0. };
            let k = Skeleton::new(&b, &s);
            near(k.at[leg(0, FOOT)], s.feet[0].at, 1e-6);
            near(k.at[arm(1, HAND)], to, 1e-6);
            // The knee goes forward, the elbow down and out.
            assert!(k.at[leg(0, SHIN)][2] > k.at[leg(0, THIGH)][2] + 0.05);
            assert!(k.at[arm(1, FORE)][1] < k.at[arm(1, UPPER)][1]);
            // Turns stay turns.
            for t in k.turn {
                for i in 0..3 {
                    for j in 0..3 {
                        assert!((dot(t.0[i], t.0[j]) - f64::from(i == j)).abs() < 1e-9);
                    }
                }
            }
        }
    }
}

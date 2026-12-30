//! What people are put together from: faces, hair, tops, bottoms, bags and
//! the things in their hands, each a mesh on the resting figure of `rig`.
//! Every head goes with every body, for they share the joints.
//!
//! The shapes are estimates of ordinary clothes, without brands or uniforms.
use super::figure::{Figure, Grip, Part, Point, Sample, VENT, share_of};
use super::hand;
use super::hats;
use super::load::{self, LOADS};
use super::portrait::{self, Fit};
use super::tailored;
use super::rig::{self, Zone, arm, ease, leg};
use crate::geom::{ExtraData, Geometry, lerp as mix};
use seoul_math::{atan2, cos, exp, pow, sin};
use std::f64::consts::PI;
use std::sync::{Arc, Mutex, Weak};

const WHITE: u32 = 0xffffff;
const BLACK: u32 = 0x18171d;
const TAU: f64 = 2. * PI;
const ON_HEAD: Grip = Grip::Bone(rig::HEAD);
/// Middle of the skull of the resting figure.
const SKULL: Point = [0., 1.587, 0.014];

/// A mesh to choose from. The numbers count the kinds of each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Piece {
    Face(usize),
    Hair(usize),
    /// The first is for plain heads, the others for one of `portrait` each.
    Mask(usize),
    Glasses(usize),
    /// Each for one head of `portrait`: see `hats`.
    Hat(usize),
    Top(usize),
    Bottom(usize),
    Bag(usize),
    /// Beside somebody or in a hand: see `load`.
    Load(usize),
    /// Held in the right hand, dark or pale.
    Phone(usize),
    /// Both hands: see `hands`.
    Hands(usize),
}
pub const FACES: usize = 10;
pub const HAIR: usize = 14;
pub const MASKS: usize = 1 + super::faces::HEADS;
pub const GLASSES: usize = FITTED + 2 * super::faces::HEADS;
/// Glasses from here on are fitted to a head of `portrait`, two for each.
pub const FITTED: usize = 2;
pub const HATS: usize = hats::HATS.len();
pub const TOPS: usize = 10;
pub const BOTTOMS: usize = 6;
/// Those that were fitted from scanned patterns rather than built here.
pub const KNIT: usize = 7;
/// The one with a hood on its back.
pub const HOOD: usize = 6;
const SLACKS: usize = 0;
const SKIRT: usize = 4;
/// The last are the small bag on a lap with its strap still over the shoulder, and that strap over
/// each of `ROOMS`.
pub const BAGS: usize = SLING + ROOMS.len();
pub const HANDS: usize = hand::SHAPES * hand::FINGERS.len();
/// The piece for what the hands of a woman or a man are doing.
pub fn hands(woman: bool, what: hand::Fingers) -> Piece {
    let what = hand::FINGERS.iter().position(|f| *f == what).unwrap();
    Piece::Hands(what * hand::SHAPES + usize::from(!woman))
}
/// Bags after so many are the same again, fitted over the next of `ROOMS`.
pub const PADDED: usize = 5;
/// How wide what is worn under a bag is: a shirt, a coat, a padded one.
const ROOMS: [f64; 3] = [1.02, 1.09, 1.17];
/// Bags from here on are on a lap, their straps out of sight.
pub const BARE: usize = ROOMS.len() * PADDED;
/// The small bag on the lap of somebody who has not taken its strap off.
pub const SLUNG: usize = BARE + PADDED;
/// That strap around the body, over the first of `ROOMS`.
pub const SLING: usize = SLUNG + 1;
/// Bags worn on the back. The others hang at the side or in front.
pub const BACKPACKS: usize = 3;
/// Of a kind worn on the back, padded coat or not.
pub fn is_pack(bag: usize) -> bool {
    bag % PADDED < BACKPACKS
}
/// How many pieces there are, and the place of each in a list.
pub const PIECES: usize = CLOTHES + HANDS;
/// Those before the hands, which are more than coloured.
pub const CLOTHES: usize = FACES + HAIR + MASKS + GLASSES + HATS + TOPS + BOTTOMS + BAGS + LOADS + 2;
/// From as near as can be to as far as people are seen: see `Cast`.
pub const LODS: usize = 9;

impl Piece {
    pub fn index(self) -> usize {
        let mut at = 0;
        for (count, own) in [
            (FACES, if let Self::Face(i) = self { Some(i) } else { None }),
            (HAIR, if let Self::Hair(i) = self { Some(i) } else { None }),
            (MASKS, if let Self::Mask(i) = self { Some(i) } else { None }),
            (GLASSES, if let Self::Glasses(i) = self { Some(i) } else { None }),
            (HATS, if let Self::Hat(i) = self { Some(i) } else { None }),
            (TOPS, if let Self::Top(i) = self { Some(i) } else { None }),
            (BOTTOMS, if let Self::Bottom(i) = self { Some(i) } else { None }),
            (BAGS, if let Self::Bag(i) = self { Some(i) } else { None }),
            (LOADS, if let Self::Load(i) = self { Some(i) } else { None }),
            (2, if let Self::Phone(i) = self { Some(i) } else { None }),
            (HANDS, if let Self::Hands(i) = self { Some(i) } else { None }),
        ] {
            if let Some(i) = own {
                assert!(i < count, "{self:?}");
                return at + i;
            }
            at += count;
        }
        unreachable!()
    }
    pub fn all() -> impl Iterator<Item = Self> {
        (0..FACES)
            .map(Self::Face)
            .chain((0..HAIR).map(Self::Hair))
            .chain((0..MASKS).map(Self::Mask))
            .chain((0..GLASSES).map(Self::Glasses))
            .chain((0..HATS).map(Self::Hat))
            .chain((0..TOPS).map(Self::Top))
            .chain((0..BOTTOMS).map(Self::Bottom))
            .chain((0..BAGS).map(Self::Bag))
            .chain((0..LOADS).map(Self::Load))
            .chain((0..2).map(Self::Phone))
            .chain((0..HANDS).map(Self::Hands))
    }
    /// With every triangle of it. It is built again unless somebody still has
    /// it, for only the few things made of it are needed for long.
    pub fn whole(self) -> Arc<Geometry> {
        static MADE: [Mutex<Weak<Geometry>>; PIECES] = [const { Mutex::new(Weak::new()) }; PIECES];
        let make = || match self {
            Self::Hands(i) => Arc::new(portrait::skin_of(hand::hands(i % hand::SHAPES, hand::FINGERS[i / hand::SHAPES]), super::light::hands(i)).bound()),
            Self::Top(KNIT) => Arc::new(pullover()),
            Self::Bottom(SLACKS) => Arc::new(slacks()),
            _ => {
                let mut parts = Figure::default();
                match self {
                    Self::Face(i) => face(&mut parts, i),
                    Self::Hair(i) => hair(&mut parts, i),
                    Self::Mask(0) => mask(&mut parts),
                    Self::Mask(i) => fitted_mask(&mut parts, &Fit::new(i - 1)),
                    Self::Glasses(i) => glasses(&mut parts, i),
                    Self::Hat(i) => hats::build(&mut parts, i),
                    Self::Top(i) => top(&mut parts, i),
                    Self::Bottom(i) => bottom(&mut parts, i),
                    Self::Bag(SLUMPED) => slumped(&mut parts),
                    Self::Bag(SLUNG) => bag(&mut parts, BACKPACKS, ROOMS[0], Strap::Over),
                    Self::Bag(i) if i >= SLING => sling(&mut parts, ROOMS[i - SLING]),
                    Self::Bag(i) if i < BARE => bag(&mut parts, i % PADDED, ROOMS[i / PADDED], Strap::Worn),
                    Self::Bag(i) => bag(&mut parts, i % PADDED, ROOMS[0], Strap::Off),
                    Self::Load(i) => load::build(&mut parts, i),
                    Self::Phone(i) => phone(&mut parts, i),
                    Self::Hands(_) => unreachable!(),
                }
                Arc::new(parts.build().bound())
            }
        };
        let mut made = MADE[self.index()].lock().unwrap();
        made.upgrade().unwrap_or_else(|| {
            let new = make();
            *made = Arc::downgrade(&new);
            new
        })
    }
}

fn face(parts: &mut Figure, id: usize) {
    let [_, head, z] = SKULL;
    let senior = id >= 8;
    // Dimensions in mm. Taper the lower face independently of the temples.
    let jaw = [5., -4., -1., 3., -6., 1., 4., -3., 6., 2.][id];
    let chin = [-4., 1., 4., -2., 5., 0., -1., 3., -3., 2.][id];
    let eye_span = [32., 30., 31., 33., 31., 32., 30., 33., 32., 31.][id];
    let profile: [[f64; 6]; 16] = [
        [-112., 9., 68., 54., 0., 0.55],
        [-105., 29., 82., 21., 0., 0.79],
        [-88., 48., 86., -5., 0., 0.94],
        [-73., 57., 86., -39., 0., 0.92],
        [-62., 62., 90., -54., 0., 0.95],
        [-48., 68., 91., -70., 2., 0.95],
        [-41., 70., 91., -78., 10., 0.96],
        [-35., 72., 92., -84., 19., 0.99],
        [-28., 74., 93., -89., 14., 1.],
        [-17., 76., 94., -94., 8., 0.99],
        [-7., 77., 93., -98., 7., 0.97],
        [6., 78., 96., -101., 4., 0.98],
        [31., 78., 94., -100., 0., 1.],
        [65., 69., 82., -82., 0., 0.92],
        [97., 39., 50., -49., 0., 0.75],
        [112., 8., 10., -13., 0., 0.6],
    ];
    let angles = [0., 0.085, 0.18, 0.3, 0.44, 0.59, 0.78, 1., 1.32, 1.63, 2., 2.4, 2.78];
    let arc: Vec<f64> =
        angles.iter().copied().chain([PI]).chain(angles[1..].iter().rev().map(|a| TAU - a)).collect();
    let mut warmth = vec![];
    let mut skull = parts.next(Zone::Skin, ON_HEAD).surface(WHITE, profile.len(), arc.len(), true, |r, n| {
        let [h, w, f, b, nose, k] = profile[r];
        let a = arc[n];
        let (u, v) = (sin(a), cos(a));
        let taper = ease((-h - 24.) / 64.);
        let x = u * (w + jaw * taper);
        // Local falloff avoids painting horizontal stripes around the head.
        let spot = |cx: f64, cy: f64, rx: f64, ry: f64| {
            if v <= 0. {
                0.
            } else {
                exp(-(pow((x.abs() - cx) / rx, 2.) + pow((h - cy) / ry, 2.)))
            }
        };
        let (cheek, socket) = (spot(43., -30., 24., 19.), spot(eye_span, -7., 20., 10.));
        let bridge = nose * spot(0., h, 10., 1.) ;
        let (alar, shadow) = (spot(12., -39., 6., 6.), spot(7., -43., 11., 4.));
        let depth = (f + b) / 2. + v * (f - b) / 2. + bridge + 7. * alar + 4. * cheek
            - 4. * socket;
        warmth.push(cheek + 0.6 * alar + 0.48 * spot(0., -35., 11., 7.) + 0.32 * spot(0., -62., 24., 10.));
        let occlusion =
            0.16 * socket + 0.31 * shadow + 0.13 * spot(0., -72., 19., 5.) + 0.09 * spot(51., 12., 21., 20.);
        // The scalp stays inside the hair.
        let under = 1. - 0.085 * ease((h - 25.) / 45.) * ease((0.75 - v) / 0.4);
        [
            x * under * 0.001,
            head + (h + chin * taper - 6. * ease((h - 60.) / 40.)) * 0.001,
            z + depth * under * 0.001,
            k * (1. - 0.14 * u * u - occlusion),
        ]
    });
    for (i, w) in warmth.iter().enumerate() {
        skull.tint(i, [1. + 0.055 * w, 1. - 0.17 * w, 1. - 0.12 * w]);
    }
    parts.next(Zone::Fixed, ON_HEAD);
    let width = [23., 21., 22., 24., 20., 21., 23., 22., 24., 21.][id];
    parts.surface(if id % 3 == 1 { 0xad5958 } else { 0x985c51 }, 5, 11, false, |r, n| {
        let u = (n as f64 - 5.) / 5.;
        let k = 1. - u * u;
        let bow = 1.7 * exp(-pow(u.abs() - 0.29, 2.) / 0.03);
        let y = -63. + chin * 0.43 + ((id % 3) as f64 - 1.) * 1.5 * u * u + k * [-5., -1., 0., 1., 4. + bow][r];
        [
            u * width * 0.001,
            head + y * 0.001,
            z + 0.0915 - 0.006 * u * u + k * [0., 0.002, 0.001, 0.002, 0.][r],
            [0.93, 1.13, 0.25, 0.5, 0.81][r],
        ]
    });
    for s in [-1., 1.] {
        parts.oval(0x673e37, [s * 0.009, head - 0.041, z + 0.101], 0.006, 0.003, 0.005, 0.);
    }
    for s in [-1., 1.] {
        parts.next(Zone::Skin, ON_HEAD);
        parts.oval(WHITE, [s * 0.077, head - 0.019, z + 0.004], 0.024, 0.055, 0.03, -0.18);
        parts.oval(0xb9958c, [s * 0.082, head - 0.016, z + 0.014], 0.011, 0.032, 0.012, -0.18);
        parts.next(Zone::Fixed, ON_HEAD);
        let (eye_y, eye_x) = (head - 0.008, s * eye_span * 0.001);
        let tilt = [1., 2., 0., 1.5, 2., 0.5, 0., 1., -1., -0.5][id] * 0.001;
        let opening = if senior { 0.0031 } else { 0.0039 };
        // The iris follows the lid aperture rather than protruding as a ball.
        let mut eye = parts.surface(0xeadcd1, 4, 13, false, |r, n| {
            let u = (n as f64 - 6.) / 6.;
            let x = eye_x + u * 0.014;
            [
                x,
                eye_y + tilt * s * u + [-0.78, -0.2, 0.6, 1.][r] * opening * (1. - u * u),
                z + 0.092 - 7.8 * x * x - 0.001 * u * u,
                [0.58, 0.85, 0.76, 0.39][r],
            ]
        });
        for r in 0..4 {
            for n in 4..=8 {
                let k = if r == 0 {
                    1.5
                } else if r == 1 && n == 5 {
                    4.
                } else {
                    1.
                };
                eye.paint(r * 13 + n, [0.021 * k, 0.014 * k, 0.012 * k]);
            }
        }
        for brow in [false, true] {
            let c = if !brow {
                0x382526
            } else if senior {
                0x66554b
            } else {
                0x45302a
            };
            parts.surface(c, 2, 13, false, |r, n| {
                let u = (n as f64 - 6.) / 6.;
                let x = eye_x + u * (if brow { 0.02 } else { 0.014 });
                let y = if brow {
                    0.015 + (id % 3) as f64 * 0.0015 + 0.004 * (1. - u * u) + s * u * tilt
                } else {
                    opening * (1. - u * u) + s * u * tilt
                };
                [
                    x,
                    eye_y + y + r as f64 * (if brow { 0.005 } else { 0.0016 }) * (1. - 0.75 * u * u),
                    z + (if brow { 0.098 } else { 0.0925 }) - 7.8 * x * x - 0.001 * u * u,
                    0.81 + 0.32 * u * u,
                ]
            });
        }
        if senior {
            parts.next(Zone::Skin, ON_HEAD);
            parts.oval(0xd0b8b0, [s * 0.044, head - 0.025, z + 0.081], 0.032, 0.002, 0.004, 0.);
        }
    }
    // The throat goes down into the collar and bends with the neck.
    parts.next(Zone::Skin, Grip::Trunk);
    parts.surface(WHITE, 6, 14, true, |r, n| {
        let a = TAU * n as f64 / 14.;
        let [y, w, d, at, k] = [
            [1.372, 0.078, 0.066, -0.012, 0.55],
            [1.402, 0.064, 0.058, -0.012, 0.72],
            [1.432, 0.056, 0.055, -0.013, 0.82],
            [1.466, 0.049, 0.053, -0.008, 0.74],
            [1.496, 0.048, 0.058, 0.004, 0.56],
            [1.520, 0.051, 0.061, 0.008, 0.46],
        ][r];
        [w * sin(a), y, at + d * cos(a), k * (1. + 0.05 * cos(a))]
    });
}

fn hair(parts: &mut Figure, id: usize) {
    let [_, head, z] = SKULL;
    let idf = id as f64;
    // Sweep from a parted, scalloped hairline over the crown to the nape.
    // Part, fringe height, nape, crown, lateral fullness and curl (mm).
    let [parting, fringe, nape, crown, full, curl]: [f64; 6] = [
        [0.51, 50., -46., 124., 86., 2.],
        [-0.33, 54., -154., 129., 96., 4.],
        [0.59, 37., -58., 138., 91., 3.],
        [-0.46, 28., -38., 122., 86., 4.],
        [0.12, 65., -224., 127., 92., 2.],
        [-0.61, 40., -84., 134., 98., 6.],
        [0.36, 56., -50., 123., 87., 2.],
        [-0.28, 47., -192., 135., 99., 6.],
        [0.6, 83., -48., 118., 85., 2.],
        [-0.19, 62., -61., 124., 90., 3.],
        // Cropped at the sides under a fringe, and all short.
        [0.2, 22., -40., 126., 84., 5.],
        [-0.4, 60., -36., 119., 82., 1.5],
        // Layered to the shoulders, and tied at the back.
        [-0.5, 44., -120., 130., 94., 5.],
        [0.3, 62., -52., 124., 87., 2.],
    ][id];
    parts.next(Zone::Hair, ON_HEAD);
    parts.surface(WHITE, 13, 48, true, |r, n| {
        let rf = r as f64;
        let a = TAU * n as f64 / 48.;
        let (u, v, t) = (sin(a), cos(a), f64::max(0., rf - 1.) / 11.);
        let sweep = a + parting * t * 1.6 + 0.06 * sin(t * 8. + idf);
        let lock = sin(9. * sweep + idf) + 0.55 * sin(17. * sweep);
        let split = exp(-52. * pow(u - parting, 2.)) * f64::max(0., v);
        let front = fringe + 19. * split - 23. * u * u + 22. * parting * u;
        let crop = if nape > -65. { f64::max(0., 1. - v.abs() * 2.) * 35. } else { 0. };
        let border = mix(nape + v * 24. + crop, front, ease((v - 0.23) / 0.47)) + curl * lock;
        // Keep crown rows level even on shoulder-length styles. Turn the
        // first ring inward so the fringe casts a dark edge, not a paper cut.
        let base = f64::max(28., border + 9.);
        let h = if r < 2 {
            border
        } else if r < 5 {
            mix(border, base, (rf - 1.) / 4.)
        } else {
            base + (crown - base) * sin((rf - 5.) * PI / 14.)
        };
        let radius = f64::max(0.00001, 1. - pow(f64::max(0., h - 20.) / (crown - 20.), 2.)).sqrt();
        let (fall, lift) = (ease(-h / 160.), sin(t * PI));
        let volume = radius
            * (1. - 0.055 * split + 0.008 * curl * lock + 0.045 * lift * sin(a * 3. + idf))
            * (if r == 0 { 0.76 } else { 1. });
        let x = u * (full + fall * curl * sin(h * 0.055 + idf)) * volume - parting * 23. * t * t;
        let d = v * (112. + curl + 5. * lift) * volume - 28. * fall;
        [
            x * 0.001,
            head + h * 0.001,
            z + d * 0.001,
            (0.72 + 0.22 * lock + 0.37 * lift - 0.26 * split)
                * (if r == 0 {
                    0.36
                } else if r == 1 {
                    0.74
                } else {
                    1.
                }),
        ]
    });
    // The back of the cut is visible past the neck on the longer styles.
    if nape < -120. {
        parts.surface(WHITE, 4, 17, false, |r, n| {
            let a = (n as f64 - 8.) * 0.21;
            let h = (nape - 17. + curl * sin(7. * a)) * (1. - r as f64 / 3.);
            [
                0.082 * sin(a),
                head + h * 0.001,
                z - 0.091 * cos(a) - 0.018,
                0.37 + 0.13 * sin(9. * a),
            ]
        });
    }
    if id == 13 {
        // The tail falls from a band and swings behind the neck.
        parts.surface(WHITE, 12, 14, true, |r, n| {
            let (t, a) = (1. - r as f64 / 11., TAU * n as f64 / 14.);
            let w = 0.034 * sin(PI * (0.16 + 0.80 * t)) + 0.004 * sin(5. * a + 7. * t);
            let back = -0.100 - 0.060 * sin(PI * pow(t, 0.7)) + 0.030 * t * t;
            [w * 1.15 * sin(a), head + 0.045 - 0.235 * t, z + back + w * cos(a), 0.70 + 0.28 * sin(5. * a + 3. * t)]
        });
    }
    if id == 9 {
        parts.oval(WHITE, [0., head + 0.037, z - 0.113], 0.103, 0.099, 0.105, 0.);
    }
}

fn mask(parts: &mut Figure) {
    let [_, head, z] = SKULL;
    parts.next(Zone::Fixed, ON_HEAD);
    // Pleated mask wrapped under the jaw and tied behind the ears.
    parts.surface(0xe5e6e5, 5, 11, false, |row, col| {
        let h = [-0.108, -0.087, -0.062, -0.039, -0.017][row];
        let (u, row_) = ((col as f64 - 5.) / 5., row as f64);
        let lift = u.abs();
        [
            u * 0.076,
            head + h + (0.046 - row_ * 0.015) * lift,
            z + [0.058, 0.09, 0.103, 0.107, 0.107][row] - (0.048 + row_ * 0.007) * pow(lift, 1.65),
            1.,
        ]
    });
    for s in [-1., 1.] {
        for y in [-0.062, -0.032] {
            parts.limb(
                0xf3eee8,
                [s * 0.072, head + y, z + 0.03],
                [s * 0.078, head - 0.009, z - 0.011],
                0.0015,
                0.0015,
            );
        }
    }
}

/// A mask drawn taut over the nose, the cheeks and the chin of a head.
fn fitted_mask(parts: &mut Figure, fit: &Fit) {
    const ROWS: usize = 12;
    const COLS: usize = 21;
    /// Of the cheeks, from the middle of the face.
    const SIDE: f64 = 1.12;
    const BACK: f64 = 0.020;
    let turn = |c: usize| (c as f64 / (COLS - 1) as f64 * 2. - 1.) * SIDE;
    // From the bridge of the nose to below the chin, narrower at the sides.
    let high = |r: usize, c: usize| {
        let (t, side) = (r as f64 / (ROWS - 1) as f64, pow((turn(c) / SIDE).abs(), 1.5));
        fit.eye[1] - mix(mix(0.021, 0.038, side), mix(0.112, 0.088, side), t)
    };
    let mut out: Vec<[f64; COLS]> = (0..ROWS)
        .map(|r| {
            std::array::from_fn(|c| {
                let a = turn(c);
                fit.reach([0., high(r, c), BACK], [sin(a), 0., cos(a)]).unwrap_or(0.04).clamp(0.04, 0.13)
            })
        })
        .collect();
    // Cloth does not go into a hollow: it runs straight from one high place
    // to the next, down the face and then across.
    let taut = |line: &[f64]| -> Vec<f64> {
        let at = |i: usize| {
            let spans = (0..=i).flat_map(|a| (i..line.len()).map(move |b| (a, b)));
            spans.map(|(a, b)| if a == b { line[a] } else { mix(line[a], line[b], (i - a) as f64 / (b - a) as f64) }).fold(0., f64::max)
        };
        (0..line.len()).map(at).collect()
    };
    for c in 0..COLS {
        let line: Vec<f64> = out.iter().map(|r| r[c]).collect();
        out.iter_mut().zip(taut(&line)).for_each(|(r, v)| r[c] = v);
    }
    for r in &mut out {
        let line = taut(&r[..]);
        r.copy_from_slice(&line);
    }
    let place = |r: usize, c: usize, off: f64| {
        let (a, far) = (turn(c), out[r][c] + off);
        [far * sin(a), high(r, c), BACK + far * cos(a)]
    };
    parts.next(Zone::Fixed, ON_HEAD);
    // Three pleats across the middle.
    parts.surface(0xe5e6e5, ROWS, COLS, false, |r, c| {
        let r = ROWS - 1 - r;
        let middle = 1. - pow((turn(c) / SIDE).abs(), 4.);
        let pleat = if (3..9).contains(&r) && r % 2 == 1 { 0.0012 * middle } else { 0. };
        let [x, y, z] = place(r, c, 0.0028 + pleat);
        [x, y, z, if pleat > 0. { 1. } else { 0.95 }]
    });
    let [_, head, z] = SKULL;
    for (s, c) in [(-1., 0), (1., COLS - 1)] {
        // The loop goes over the ear and comes back from under it, both ends
        // lying on the cheek.
        for (r, up, back) in [(0, 0.009, 0.002), (ROWS - 1, if fit.woman { -0.030 } else { -0.039 }, 0.010)] {
            let line = loop_line(fit, place(r, c, 0.003), [s * 0.076, head + up, z - back]);
            for two in line.windows(2) {
                parts.limb(0xf3eee8, two[0], two[1], 0.0013, 0.0013);
            }
        }
    }
}
/// Straight from the corner of a mask to an ear, but for the cheek between.
fn loop_line(fit: &Fit, from: Point, to: Point) -> Vec<Point> {
    let s = from[0].signum();
    let on = |i: usize| {
        let [x, y, z] = rig::mix(from, to, i as f64 / 10.);
        let skin = if z > EAR { fit.reach([0., y, z], [s, 0., 0.]).unwrap_or(0.) + 0.0017 } else { 0. };
        [s * x.abs().max(skin), y, z]
    };
    (0..=10).map(on).collect()
}

fn glasses(parts: &mut Figure, id: usize) {
    parts.next(Zone::Fixed, ON_HEAD);
    if let Some(i) = id.checked_sub(FITTED) {
        return spectacles(parts, &Fit::new(i / 2), if i % 2 == 1 { 0x938669 } else { BLACK }, if i % 2 == 1 { [0.0212, 0.0190] } else { [0.0218, 0.0162] });
    }
    let [_, head, z] = SKULL;
    parts.limb(BLACK, [-0.011, head, z + 0.104], [0.011, head, z + 0.104], 0.0011, 0.0011);
    for s in [-1., 1.] {
        {
            parts
                .rim(if id == 1 { 0x938669 } else { BLACK })
                .scale(1.0, 0.80, 1.)
                .rotate_y(s * 0.22)
                .translate(s * 0.036, head - 0.007, z + 0.099);
            parts.limb(BLACK, [s * 0.060, head, z + 0.092], [s * 0.080, head + 0.006, z], 0.0012, 0.0012);
        }
    }
}

/// Glasses that sit on the nose of a head and reach behind its ears. `half`
/// is half the size of a lens.
fn spectacles(parts: &mut Figure, fit: &Fit, color: u32, half: [f64; 2]) {
    const WIRE: f64 = 0.0009;
    const WRAP: f64 = 0.14;
    let front = |x: f64, y: f64| fit.reach([x, y, 0.], [0., 0., 1.]).unwrap_or(0.);
    // The eye looks through a little above the middle.
    let (across, y) = (fit.eye[0], fit.eye[1] - 0.003);
    let rim = |a: f64| {
        let (x, y) = (half[0] * cos(a), half[1] * sin(a));
        [across + x * cos(WRAP), y, -x * sin(WRAP)]
    };
    // Clear of the lashes, the brow and the cheek all around.
    let clear = (0..24).map(|i| {
        let [x, dy, dz] = rim(i as f64 / 24. * 2. * PI);
        front(x, y + dy) + 0.0022 - dz
    });
    let z = clear.fold(fit.eye[2] + 0.0195, f64::max);
    let inner = across - half[0] * cos(WRAP);
    // Over the bridge of the nose, which it does not touch.
    let high = y + 0.30 * half[1];
    let over = (front(0., high + 0.002) + 0.0018).max(z + 0.0015);
    let mut last = [-inner, high, z + half[0] * sin(WRAP)];
    for (x, up) in [(-0.5, 0.0014), (0., 0.0022), (0.5, 0.0014), (1., 0.)] {
        let q = 1. - x * x;
        let next = [inner * x, high + up, z + half[0] * sin(WRAP) * (1. - q) + (over - z) * q];
        parts.limb(color, last, next, WIRE, WIRE);
        last = next;
    }
    for s in [-1., 1.] {
        parts
            .rim(color)
            .scale(half[0] / 0.025, half[1] / 0.025, 0.85)
            .rotate_y(s * WRAP)
            .translate(s * across, y, z);
        // A pad on each side of the nose.
        let pad = [s * (inner - 0.0015), y - 0.35 * half[1]];
        let rest = front(pad[0], pad[1]).min(z);
        parts.limb(0xc9c4bb, [pad[0], pad[1] + 0.003, rest + 0.0008], [pad[0] + s * 0.0012, pad[1] - 0.003, rest + 0.0006], 0.0012, 0.0012);
        parts.limb(color, [s * (inner + 0.001), pad[1] + 0.003, z], [pad[0], pad[1] + 0.002, rest + 0.0012], 0.0004, 0.0004);
        let outer = across + half[0] * cos(WRAP) * 0.97;
        let corner = [s * outer, y + 0.35 * half[1], z - half[0] * sin(WRAP)];
        let line = temple(fit, s, corner);
        parts.limb(color, corner, line[0], WIRE, 0.0013);
        for two in line.windows(2) {
            parts.limb(color, two[0], two[1], 0.0011, 0.0011);
        }
        let last = line[line.len() - 1];
        parts.limb(color, last, [last[0], last[1] - 0.018, -0.012], 0.0012, 0.0014);
    }
}
/// Behind this is the ear, which is no part of the side of a head.
const EAR: f64 = 0.026;
/// The arm of glasses from a corner of them, straight back beside the temple
/// and over the ear.
fn temple(fit: &Fit, s: f64, corner: Point) -> Vec<Point> {
    const STEPS: usize = 14;
    let top = corner[1] + 0.0005;
    let beside = |y: f64, z: f64| fit.reach([0., y, z], [s, 0., 0.]).unwrap_or(0.) + 0.0019;
    let from = corner[2] - 0.004;
    let mut line: Vec<Point> = Vec::with_capacity(STEPS + 1);
    for i in 0..=STEPS {
        let t = i as f64 / STEPS as f64;
        let (y, z) = (top + 0.003 * t, mix(from, 0.006, t));
        let side = if z > EAR { [-0.002, 0., 0.003].map(|up| beside(y + up, z)).into_iter().fold(0., f64::max) } else { beside(top + 0.010, z) };
        let x = match line.last() {
            Some(last) => side.max(last[0].abs() - 0.002),
            None => side.max(corner[0].abs() + 0.004),
        };
        line.push([s * x, y, z]);
    }
    line
}
/// Smooth curve through rows of numbers, `t` counted in rows.
fn along<const N: usize>(rows: &[[f64; N]], t: f64) -> [f64; N] {
    let last = rows.len() - 1;
    let i = (t.floor().max(0.) as usize).min(last - 1);
    let f = t - i as f64;
    let at = |k: isize| rows[(i as isize + k).clamp(0, last as isize) as usize];
    let (a, b, c, d) = (at(-1), at(0), at(1), at(2));
    std::array::from_fn(|k| {
        let (m, n) = ((c[k] - a[k]) * 0.5, (d[k] - b[k]) * 0.5);
        let (f2, f3) = (f * f, f * f * f);
        b[k] * (2. * f3 - 3. * f2 + 1.) + m * (f3 - 2. * f2 + f) + c[k] * (3. * f2 - 2. * f3) + n * (f3 - f2)
    })
}

/// A cut of coat, shirt or knitwear.
struct Cut {
    /// Of the trunk and the sleeves.
    ease: f64,
    /// Height of the hem.
    hem: f64,
    /// Where the front starts to open. Above the neck when closed.
    open: f64,
    /// Half the width of the opening at its foot and at the neck.
    spread: [f64; 2],
    /// A shirt with a collar and buttons beneath, else a round neck.
    shirt: bool,
    lapel: bool,
    /// Height of the collar over the neck.
    collar: f64,
    /// Quilted in rolls of this height.
    quilt: f64,
    hood: bool,
    /// Where the sleeve ends, from the shoulder 0 to the wrist 1.
    sleeve: f64,
    /// Height of the ribbed band that gathers the hem and the cuffs.
    band: f64,
}
impl Cut {
    /// Long enough to be left open below, or one could not sit in it.
    fn vented(&self) -> bool {
        self.hem < 0.70
    }
}
const PLAIN: Cut =
    Cut { ease: 1., hem: 0.86, open: 2., spread: [0.; 2], shirt: false, lapel: false, collar: 0.012, quilt: 0., hood: false, sleeve: 1.01, band: 0. };
fn cut(id: usize) -> Cut {
    match id {
        // Suit jacket.
        0 => Cut { hem: 0.815, open: 1.12, spread: [0., 0.054], shirt: true, lapel: true, ..PLAIN },
        // Long coat.
        1 => Cut { ease: 1.06, hem: 0.56, open: 1.17, spread: [0., 0.056], shirt: true, lapel: true, ..PLAIN },
        // Shirt or thin jacket.
        2 => Cut { ease: 0.95, open: 1.31, spread: [0.004, 0.046], collar: 0.018, ..PLAIN },
        // Short quilted jacket.
        3 => Cut { ease: 1.12, hem: 0.88, collar: 0.045, quilt: 0.060, ..PLAIN },
        4 => Cut { ease: 0.97, hem: 0.76, open: 1.20, spread: [0., 0.055], shirt: true, lapel: true, ..PLAIN },
        // Cardigan.
        5 => Cut { ease: 0.99, hem: 0.835, open: 0.97, spread: [0.004, 0.056], band: 0.050, ..PLAIN },
        // Hooded sweatshirt.
        6 => Cut { ease: 1.07, hem: 0.87, collar: 0.02, hood: true, band: 0.055, ..PLAIN },
        // Knitted pullover.
        7 => Cut { ease: 1., hem: 0.875, ..PLAIN },
        // Zipped blouson, half open.
        8 => Cut { ease: 1.05, hem: 0.88, open: 1.21, spread: [0.004, 0.042], collar: 0.030, band: 0.050, ..PLAIN },
        // Long quilted coat.
        _ => Cut { ease: 1.13, hem: 0.53, collar: 0.045, quilt: 0.070, ..PLAIN },
    }
}

/// Whether a long coat is worn over trousers. Over a skirt its front stays as wide as that.
pub fn drapes(pieces: &[Piece]) -> bool {
    pieces.iter().any(|p| matches!(p, Piece::Top(i) if cut(*i).vented())) && !pieces.contains(&Piece::Bottom(SKIRT))
}
/// The height of the hem of a top, and which of `ROOMS` a bag over it needs.
pub fn hem(top: usize) -> (f64, usize) {
    let c = cut(top);
    (c.hem, if c.quilt > 0. { 2 } else { usize::from(c.ease > 1.03) })
}

/// Height, half breadth, half depth, how far forward, brightness.
const TRUNK: [[f64; 5]; 14] = [
    [0.80, 0.176, 0.121, -0.004, 0.86],
    [0.90, 0.176, 0.123, -0.004, 0.92],
    [0.96, 0.171, 0.120, 0.000, 0.95],
    [1.02, 0.163, 0.114, 0.002, 0.90],
    [1.08, 0.159, 0.110, 0.002, 0.92],
    [1.15, 0.164, 0.113, 0.000, 0.97],
    [1.22, 0.173, 0.118, -0.002, 1.00],
    [1.28, 0.179, 0.118, -0.004, 1.02],
    [1.325, 0.182, 0.110, -0.008, 1.03],
    [1.365, 0.174, 0.096, -0.012, 1.02],
    [1.395, 0.147, 0.080, -0.014, 0.99],
    [1.414, 0.112, 0.071, -0.014, 0.95],
    [1.428, 0.081, 0.064, -0.013, 0.86],
    [1.440, 0.069, 0.062, -0.013, 0.70],
];

/// How far a quilted roll stands out, 0 at its seams. The seams are sewn
/// straight, and `rider.rs` of the renderer draws the thread in the same
/// places. The down has slipped a little, so no two rolls are filled alike.
fn puff(row: f64, a: f64, id: f64) -> f64 {
    let (n, t) = (row.floor(), row - row.floor());
    let fill = 0.90 + 0.06 * sin(n * 2.4 + id + 1.3 * sin(a + n)) + 0.05 * sin(a * 5. + n * 4.1);
    // Fullest below the middle, where the down has settled.
    sin(PI * pow(t, 0.86)).max(0.).sqrt() * fill
}

/// Height of the seam under the yoke of a quilted coat. Whole rolls fit
/// between it and the hem.
const YOKE: f64 = 1.300;
/// `cloth`에서 높이만으로 정해지는 값. 여러 방향에서 물을 때 한 번만 셈한다.
struct Level<'a> {
    c: &'a Cut,
    id: f64,
    y: f64,
    w: f64,
    d: f64,
    z: f64,
    k: f64,
    fall: f64,
    slack: f64,
    /// 팔 아래에서 당기는 주름이 이 높이에 남은 몫.
    pull: f64,
    pit: f64,
    yoke: f64,
    /// 고무단 위로 나온 높이와 그 위에 모이는 천.
    over: f64,
    gather: f64,
    flank: f64,
}
/// 방향만으로 정해지는 값.
struct Bearing {
    a: f64,
    u: f64,
    v: f64,
    sway: f64,
    /// 지퍼에서 떨어진 만큼. 지퍼가 없는 옷은 읽지 않는다.
    zip: f64,
    /// 고무단이 있는 옷만 읽는다.
    ruck: f64,
}
impl Bearing {
    fn new(c: &Cut, id: f64, a: f64) -> Self {
        let zip = if c.quilt > 0. || c.open > 1.5 { sin(a * 0.5).abs() } else { 0. };
        let ruck = if c.band > 0. { sin(a * 11. + 1.7 * sin(a * 3. + id)) } else { 0. };
        Self { a, u: sin(a), v: cos(a), sway: sin(a * 2. + id), zip, ruck }
    }
}
impl<'a> Level<'a> {
    fn new(c: &'a Cut, id: f64, y: f64) -> Self {
        let t = TRUNK.windows(2).position(|w| y < w[1][0]).unwrap_or(TRUNK.len() - 2);
        let t = t as f64 + (y - TRUNK[t][0]) / (TRUNK[t + 1][0] - TRUNK[t][0]);
        let [_, mut w, mut d, z, k] = along(&TRUNK, t.clamp(0., TRUNK.len() as f64 - 1.));
        // Room in the cloth, none at the neck.
        let room = 1. + (c.ease - 1.) * ease((1.43 - y) / 0.10);
        (w, d) = (w * room, d * room);
        // A skirt of cloth widens and falls in folds.
        let fall = (0.90 - y).max(0.);
        w -= fall * 0.015;
        d += fall * 0.075;
        let over = y - c.hem - c.band;
        Self {
            c,
            id,
            y,
            w,
            d,
            z,
            k,
            fall,
            slack: exp(-pow((y - 1.02) / 0.075, 2.)),
            pull: ease((1.30 - y) / 0.2),
            pit: exp(-pow((y - 1.21) / 0.07, 2.)),
            yoke: ease((y - YOKE) / 0.03),
            over,
            gather: if c.band > 0. { ease(over / 0.012) * exp(-pow((over - 0.030) / 0.040, 2.)) } else { 0. },
            flank: ease((1.36 - y) / 0.1),
        }
    }
    fn at(&self, b: &Bearing, out: f64) -> Sample {
        let Self { c, id, y, w, d, z, k, fall, slack, yoke, over, .. } = *self;
        let Bearing { a, u, v, .. } = *b;
        // Folds: slack over the waist, pulls from the armpits, a lazy drape.
        // 몫이 0인 주름은 사인을 셈하지 않는다. 0의 부호는 아래에서 모두 사라진다.
        let mut fold = 0.0042 * slack * sin(y * 118. + 2.1 * b.sway + id)
            + if self.pull > 0. { 0.0030 * sin(a * 7. + id * 1.7 + y * 9.) * self.pull } else { 0. }
            + 0.0034 * sin((y - 0.55 * u.abs()) * 74. + id) * self.pit * u * u
            + if fall > 0. { fall * 0.040 * sin(a * 9. + id) } else { 0. };
        if c.quilt > 0. {
            // Sewn to the zip, so the rolls die away towards it.
            let zip = 0.25 + 0.75 * ease((b.zip - 0.02) / 0.10);
            // The yoke over the shoulders lies flat, for the sleeves are set in it.
            fold = 0.15 * fold * (1. - yoke) + 0.018 * puff((y - YOKE) / c.quilt, a, id) * zip * (1. - 0.92 * yoke) - 0.006 * (1. - yoke);
        }
        if c.quilt == 0. && c.open > 1.5 {
            // A zip holds the cloth on both sides of it.
            fold *= 0.2 + 0.8 * ease((b.zip - 0.03) / 0.12);
        }
        if c.band > 0. {
            // The band is tight, and the cloth above it hangs over it in gathers.
            fold = mix(-0.0075, fold, ease((over + 0.006) / 0.012)) + self.gather * (0.0065 + 0.0022 * b.ruck);
        }
        let shade = k * (1. + 16. * fold.clamp(-0.02, 0.012)) * (1. - 0.20 * u * u * self.flank);
        let body = 1. + fold / 0.14;
        let x = (w * body + out) * u;
        let hang = if c.vented() && v > 0. { hang(x, y) } else { 0. };
        [x, y, z + (d * body + out) * v - hang, shade]
    }
}
/// A point of the outside of a coat, `a` round from the front, and what it
/// has of shade.
fn cloth(c: &Cut, id: f64, y: f64, a: f64, out: f64) -> Sample {
    Level::new(c, id, y).at(&Bearing::new(c, id, a), out)
}

/// How far inside the hem of a long coat its lining is sewn on.
const HEMMED: f64 = -0.010;
/// Where the front of a long top is open its edges hang inwards a little. Any
/// more and they sink into the thighs of somebody seated.
fn hang(x: f64, y: f64) -> f64 {
    0.012 * ease((VENT - y) / 0.22) * exp(-pow(x / 0.060, 2.))
}

fn top(parts: &mut Figure, id: usize) {
    let (c, idf) = (cut(id), id as f64);
    let neck = 1.426 + c.collar;
    // The opening has straight edges: half its width, as an angle.
    let gap = |y: f64| {
        let half = mix(c.spread[0], c.spread[1], ((y - c.open) / (1.430 - c.open)).clamp(0., 1.));
        let side = cloth(&c, idf, y, PI / 2., 0.)[0];
        (half / side).clamp(0.012, 0.92).asin()
    };
    parts.next(Zone::Outer, Grip::Trunk);
    let rows = if c.quilt > 0. { 72 } else { 44 };
    let height = |r: usize| mix(c.hem, neck, (r as f64 - 1.).max(0.) / (rows - 2) as f64);
    let hole = Armhole::new(&c, idf);
    // From one edge of the opening round to the other. What spans it lies
    // behind the shirt, or closes the front below.
    const ROUND: usize = 40;
    let mut joins = Vec::with_capacity(rows * ROUND);
    let split = c.open < 1.5 || c.vented();
    let mut body = parts.surface(WHITE, rows, ROUND, !c.vented(), |r, n| {
        let y = height(r);
        let edge = if c.open < 1.5 { (gap(y) - 0.012).max(0.) } else { 0. };
        let a = mix(edge, TAU - edge, if split { n as f64 / (ROUND - 1) as f64 } else { n as f64 / ROUND as f64 });
        // The first row turns in under the hem, as far as the lining if any.
        let [x, y, z, k] = cloth(&c, idf, y, a, if r > 0 { 0. } else if c.vented() { HEMMED } else { -0.030 });
        let hem = [0.45, 0.88].get(r).copied().unwrap_or(1.);
        let join = hole.join([x, y, z], None);
        let [x, y, z] = join.at;
        joins.push(join);
        [x, y, z, mix(k, 1., join.part) * hem]
    });
    joins.iter().enumerate().for_each(|(i, j)| j.sew(&mut body, i));
    if c.vented() {
        for (i, _) in joins.iter().enumerate().filter(|(_, j)| j.share <= 0.) {
            body.grip(i, Grip::Flap(usize::from(i % ROUND >= ROUND / 2)));
        }
        // One sees into it from below and from the front.
        const LINED: usize = 8;
        parts.next(Zone::Fixed, Grip::Trunk);
        let mut lining = parts.surface(0x33343a, LINED, ROUND, false, |r, n| {
            let y = mix(c.hem, VENT + 0.06, r as f64 / (LINED - 1) as f64);
            let round = (ROUND - 1 - n) as f64 / (ROUND - 1) as f64;
            let front = (n == 0 || n == ROUND - 1) && y < VENT;
            if r == 0 || front {
                // Sewn to the hem all the way round, and to both fronts. It has
                // fewer rows than they have, so there it reaches out a little.
                let edge = if c.open < 1.5 { (gap(y) - 0.012).max(0.) } else { 0. } - if front { 0.018 } else { 0. };
                let [x, y, z, _] = cloth(&c, idf, y, mix(edge, TAU - edge, round), if front { -0.001 } else { HEMMED });
                return [x, y, z, 1. - 0.55 * r as f64 / (LINED - 1) as f64];
            }
            let a = mix(0.02, TAU - 0.02, round);
            // Smooth, for the folds and the quilting are on the outside.
            let [x, _, z] = outside(c.ease, a, y.max(TRUNK[0][0])).0;
            let (fall, thick) = ((0.90 - y).max(0.), if c.quilt > 0. { 0.016 } else { 0.012 });
            let (x, z) = (x - (0.015 * fall + thick) * sin(a), z + (0.075 * fall - thick) * cos(a));
            [x, y, z - if cos(a) > 0. { hang(x, y) } else { 0. }, 1. - 0.55 * r as f64 / (LINED - 1) as f64]
        });
        (0..LINED * ROUND).for_each(|i| lining.grip(i, Grip::Flap(usize::from(i % ROUND < ROUND / 2))));
        parts.next(Zone::Outer, Grip::Trunk);
        // Closed from there up.
        parts.surface(WHITE, 40, 2, false, |r, n| {
            let y = mix(VENT, neck, r as f64 / 39.);
            let edge = if c.open < 1.5 { (gap(y) - 0.012).max(0.) } else { 0. };
            cloth(&c, idf, y, [-edge - 0.004, edge + 0.004][n], -0.001)
        });
    }
    if c.open < 1.5 {
        // What is worn beneath, showing in the opening.
        let from = c.open.max(c.hem + 0.02);
        parts.next(Zone::Inner, Grip::Trunk);
        parts.surface(WHITE, 44, 13, false, |r, n| {
            let y = mix(from, neck - 0.004, r as f64 / 43.);
            let q = (n as f64 - 6.) / 6.;
            let [x, y, z, k] = cloth(&c, idf, y, q * gap(y), 0.0035);
            [x, y, z, k * (0.98 - 0.42 * pow(q.abs(), 3.))]
        });
        if c.shirt {
            shirt(parts, &c, idf, from);
        } else {
            // The ribbed neck of a T-shirt.
            parts.surface(WHITE, 4, 60, true, |r, n| {
                let a = TAU * n as f64 / 60.;
                let y = 1.424 + 0.007 * r as f64 - 0.010 * ease(cos(a));
                let front = ease((cos(a) - 0.85) / 0.05);
                let [x, y, z, k] = cloth(&c, idf, y, a, mix(-0.0040, [0.0035, 0.0060, 0.0055, 0.0010][r], front));
                [x, y, z, k.max(0.8) * [0.80, 1.05, 1.02, 0.55][r]]
            });
        }
        parts.next(Zone::Outer, Grip::Trunk);
        // One front laps over the other, down to the hem.
        let mut lap = parts.surface(WHITE, 26, 4, false, |r, n| {
            let y = mix(c.hem + 0.002, from, r as f64 / 25.);
            let half = cloth(&c, idf, y, PI / 2., 0.)[0];
            let [x, y, z, k] = cloth(&c, idf, y, ([-0.013, -0.012, 0.006, 0.013][n] / half).asin(), [0., 0.0032, 0.0032, 0.0010][n]);
            [x, y, z, k * [0.42, 0.92, 1.03, 1.][n]]
        });
        if c.vented() {
            (0..26 * 4).for_each(|i| lap.grip(i, Grip::Flap(0)));
        }
        if c.lapel || id == 5 {
            parts.next(Zone::Fixed, Grip::Trunk);
            let (low, gap) = if id == 5 { (c.hem + 0.03, 0.075) } else { (from - 0.20, 0.10) };
            let mut y = from - 0.012;
            while y > low {
                button(parts, 0x2a2624, &c, idf, y, 0.0085, 0.0042);
                y -= gap;
            }
            parts.next(Zone::Outer, Grip::Trunk);
        }
        for s in [-1., 1.] {
            // The edge of the front, doubled over.
            // It stands off the front, so its far side turns down to it.
            const LIFT: [f64; 6] = [0.0062, 0.0078, 0.0082, 0.0080, 0.0064, -0.0040];
            const TONE: [f64; 6] = [0.78, 1.05, 1.06, 1.05, 0.92, 0.42];
            parts.surface(WHITE, if c.lapel { 72 } else { 44 }, 6, false, |r, n| {
                let y = mix(from - 0.02, neck, r as f64 / if c.lapel { 71. } else { 43. });
                // Notched where the lapel meets the collar.
                let notch = 1. - 0.45 * exp(-pow((y - 1.352) / 0.0065, 2.));
                let wide = if c.lapel {
                    let below = ((y - from) / (1.345 - from)).clamp(0., 1.);
                    0.08 + 0.36 * pow(below, 0.85) * notch * mix(1., 0.62, ease((y - 1.350) / 0.015)) * ease((neck + 0.03 - y) / 0.05)
                } else {
                    0.07
                };
                let i = if s > 0. { n } else { 5 - n };
                let step = [0., 0.12, 0.5, 0.9, 1., 1.03][i];
                let [x, y, z, k] = cloth(&c, idf, y, s * (gap(y) - 0.02 + step * wide), LIFT[i]);
                [x, y, z, k * TONE[i]]
            });
        }
    } else {
        // A zip or a placket down the front of what closes.
        if id != 7 {
            parts.next(Zone::Fixed, Grip::Trunk);
            let low = if c.vented() { VENT } else { c.hem + 0.01 };
            parts.surface(0x2b2b30, 72, 2, false, |r, n| {
                let y = mix(low, neck - 0.01, r as f64 / 71.);
                let [x, y, z, k] = cloth(&c, idf, y, (n as f64 - 0.5) * 0.040, 0.0032);
                [x, y, z, k]
            });
            // Below it each edge has its own row of teeth.
            for side in [0, 1].into_iter().filter(|_| c.vented()) {
                let mut row = parts.surface(0x2b2b30, 24, 2, false, |r, n| {
                    let y = mix(c.hem + 0.01, low, r as f64 / 23.);
                    let a = if side == 0 { [0.0005, 0.022][n] } else { [-0.022, -0.0005][n] };
                    cloth(&c, idf, y, a, 0.0032)
                });
                (0..24 * 2).for_each(|i| row.grip(i, Grip::Flap(side)));
            }
        }
        parts.next(Zone::Inner, Grip::Trunk);
        parts.surface(WHITE, 3, 18, true, |r, n| {
            let a = TAU * n as f64 / 18.;
            let y = neck - 0.012 + 0.009 * r as f64;
            [0.0655 * sin(a), y, -0.0135 + 0.0585 * cos(a), [0.5, 0.8, 0.7][r]]
        });
        parts.next(Zone::Outer, Grip::Trunk);
    }
    // Pocket openings on the hips.
    if c.hem < 0.9 && id != 7 && !c.hood {
        for s in [-1., 1.] {
            parts.surface(0x9a9a9a, 2, 6, false, |r, n| {
                let a = s * (0.62 + 0.10 * if s > 0. { n as f64 } else { 5. - n as f64 });
                let y = 0.965 + 0.011 * r as f64 - 0.006 * n as f64 * if s > 0. { 1. } else { -1. };
                let [x, y, z, k] = cloth(&c, idf, y, a, 0.0025);
                [x, y, z, k * if r == 0 { 0.45 } else { 0.95 }]
            });
        }
    }
    if c.hood {
        // It hangs down the back from the neck: the outside from its lower
        // edge up to the rim, and then what one sees of the inside.
        parts.surface(WHITE, 13, 31, false, |r, n| {
            // Its two ends meet over the zip.
            let a = PI * (0.06 + 1.88 * n as f64 / 30.);
            let back = ease((0.22 - cos(a)) / 1.2);
            let ring = |r: f64, y: f64| [r * 1.12 * sin(a), y, -0.020 + r * cos(a)];
            let [x, y, z, _] = cloth(&c, idf, 1.428 - 0.125 * back, a, 0.002);
            let inward = (0.082 + 0.070 * back) / (x * x + (z + 0.020) * (z + 0.020)).sqrt();
            let edge = [x * inward.min(1.), y, -0.020 + (z + 0.020) * inward.min(1.)];
            let rim = ring(0.080 + 0.036 * back, 1.450 + 0.010 * back);
            if r <= 8 {
                let t = r as f64 / 8.;
                let full = (0.034 * back + 0.004) * sin(PI * pow(t, 0.8)) * (1. + 0.16 * sin(6. * a + 5. * t + idf));
                let [x, y, z] = [0, 1, 2].map(|k| mix(edge[k], rim[k], t));
                [x + full * sin(a), y - 0.010 * back * sin(PI * t), z + full * cos(a), mix(0.62, 1.04, ease(t / 0.35))]
            } else {
                let t = (r - 8) as f64 / 4.;
                let low = ring(0.064, 1.446 - 0.034 * back);
                let [x, y, z] = [0, 1, 2].map(|k| mix(rim[k], low[k], t));
                [x, y + 0.006 * sin(PI * t), z, mix(0.92, 0.34, t)]
            }
        });
        // The ends of the cord that draws it shut.
        parts.next(Zone::Inner, Grip::Trunk);
        for (s, long) in [(-1., 0.150), (1., 0.168)] {
            let at = |t: f64| {
                let y = 1.418 - long * t;
                let half = cloth(&c, idf, y, PI / 2., 0.)[0];
                let [x, y, z, _] = cloth(&c, idf, y, ((0.034 + 0.010 * t + 0.003 * sin(t * 5. + s)) * s / half).asin(), 0.0036);
                [x, y, z]
            };
            const STEPS: usize = 6;
            for i in 0..STEPS {
                parts.limb(WHITE, at(i as f64 / STEPS as f64), at((i as f64 + 1.08) / STEPS as f64), 0.0024, 0.0024);
            }
            parts.limb(0x9a9a9a, at(1.), at(1.09), 0.0030, 0.0027);
        }
        parts.next(Zone::Outer, Grip::Trunk);
    }
    for side in 0..2 {
        sleeve(parts, &c, idf, side);
    }
}

fn button(parts: &mut Figure, color: u32, c: &Cut, id: f64, y: f64, size: f64, out: f64) {
    let [x, y, z, _] = cloth(c, id, y, 0., out);
    parts.oval(color, [x, y, z], size * 2., size * 2., 0.0030, 0.);
}
/// What shows of a shirt in the opening of a jacket: its placket, buttons
/// and a folded collar.
fn shirt(parts: &mut Figure, c: &Cut, id: f64, from: f64) {
    parts.surface(WHITE, 40, 4, false, |r, n| {
        let y = mix(from + 0.02, 1.424, r as f64 / 39.);
        let half = cloth(c, id, y, PI / 2., 0.)[0];
        // No wider than the opening at its foot.
        let room = (0.8 * c.spread[1] * (y - c.open) / (1.430 - c.open)).min(0.0125);
        let [x, y, z, k] = cloth(c, id, y, ([-1., -0.94, 0.94, 1.][n] * room / half).asin(), [0.0035, 0.0052, 0.0052, 0.0035][n]);
        [x, y, z, k * [0.72, 1.02, 1.02, 0.72][n]]
    });
    let mut y = 1.372;
    while y > from + 0.035 {
        button(parts, 0xe9e6de, c, id, y, 0.0048, 0.0062);
        y -= 0.078;
    }
    for s in [-1., 1.] {
        // From the fold at the neck down to the edge, and from the point in
        // front round to the back.
        parts.surface(WHITE, 6, 44, false, |r, n| {
            let v = r as f64 / 5.;
            let q = pow(if s > 0. { n as f64 } else { 43. - n as f64 } / 43., 1.4);
            // Its points reach under the lapels, and it lies on the shoulders.
            let low = mix(1.362, 1.4210, pow((q / 0.200).min(1.), 0.85));
            let y = mix(low, 1.4575 - 0.0125 * pow(1. - q, 3.), v);
            let half = cloth(c, id, y, PI / 2., 0.)[0];
            let front = (mix(0.043, 0.004, v) / half).asin();
            let a = mix(front, PI, pow(q, 1.25));
            // It goes in under the jacket where that begins, and comes out over its neck.
            let open = mix(c.spread[0], c.spread[1], ((y - c.open) / (1.430 - c.open)).clamp(0., 1.));
            let under = if a > PI / 2. { 1. } else { ease((half * sin(a) - open + 0.012) / 0.011) };
            let shown = mix(0.0100, 0.0030, ease((y - 1.424) / 0.016));
            let over = mix(0.0095, -0.0035, ease((y - 1.436) / 0.022));
            let out = mix(shown.min(over), mix(-0.0060, over, ease((y - 1.422) / 0.008)), under);
            let [x, y, z, k] = cloth(c, id, y, s * a, out);
            [x, y, z, k.max(0.86) * if r == 0 || q == 0. { 0.88 } else { 1.04 }]
        });
    }
}

/// The line of an arm at rest: a point `t` from the shoulder 0 through the
/// elbow at .53 to the wrist 1, and outwards across it.
fn arm_line(side: usize, t: f64) -> (Point, Point) {
    let (a, b, c) = (rig::REST[arm(side, rig::UPPER)], rig::REST[arm(side, rig::FORE)], rig::REST[arm(side, rig::HAND)]);
    let p = if t < 0.53 { rig::mix(a, b, t / 0.53) } else { rig::mix(b, c, (t - 0.53) / 0.47) };
    let dir = rig::unit(rig::sub(c, a));
    let s = if side == 0 { 1. } else { -1. };
    (p, rig::scale(rig::unit(rig::cross(dir, [0., 0., 1.])), if rig::cross(dir, [0., 0., 1.])[0] * s > 0. { 1. } else { -1. }))
}
/// Along the arm, radius, brightness.
const TUBE: [[f64; 3]; 9] = [
    [-0.088, 0.008, 1.02],
    [-0.060, 0.031, 1.03],
    [0.000, 0.0500, 1.03],
    [0.120, 0.0530, 1.00],
    [0.300, 0.0475, 0.97],
    [0.500, 0.0430, 0.93],
    [0.640, 0.0435, 0.96],
    [0.840, 0.0385, 0.98],
    [1.000, 0.0340, 0.96],
];
impl Cut {
    /// How much wider the sleeve is than the arm in it.
    fn room(&self) -> f64 {
        1. + (self.ease - 1.) * 1.25
    }
}

/// Where a sleeve is set into a coat. Both run on over one shoulder, which
/// carries them alike there, so that no edge shows however the arm is held.
struct Armhole<'a> {
    cut: &'a Cut,
    id: f64,
    /// 옆과 앞.
    side: Bearing,
    front: Bearing,
}
/// 한 높이에서 몸통을 재는 데 쓰는 값.
struct Ring<'a> {
    level: Level<'a>,
    /// 옆까지의 반너비, 그 자리의 앞뒤, 거기서 앞까지.
    ax: f64,
    az: f64,
    front: f64,
}
/// A point of either once it lies on the shoulder.
#[derive(Clone, Copy)]
struct Join {
    at: Point,
    /// How much it goes with the sleeve rather than with the trunk.
    part: f64,
    side: usize,
    /// Which way the shoulder faces there, and how much that counts.
    face: Point,
    share: f64,
}
/// 기울기를 재는 간격.
const E: f64 = 1e-3;
impl<'a> Armhole<'a> {
    fn new(cut: &'a Cut, id: f64) -> Self {
        Self { cut, id, side: Bearing::new(cut, id, PI / 2.), front: Bearing::new(cut, id, 0.) }
    }
    fn ring(&self, y: f64) -> Ring<'a> {
        let level = Level::new(self.cut, self.id, y.min(1.44));
        let [ax, _, az, _] = level.at(&self.side, 0.);
        let front = level.at(&self.front, 0.)[2] - az;
        Ring { level, ax, az, front }
    }
    /// 그 높이와 바로 위, 바로 아래.
    fn rings(&self, y: f64) -> [Ring<'a>; 3] {
        [y, y + E, y - E].map(|y| self.ring(y))
    }
    /// How far a point is out of the trunk. `ring`은 그 점의 높이의 것이다.
    fn trunk(&self, ring: &Ring, [x, _, z]: Point) -> f64 {
        let Ring { level, ax, az, front } = ring;
        let a = atan2(x / ax, (z - az) / front);
        let [cx, _, cz, _] = level.at(&Bearing::new(self.cut, self.id, a), 0.);
        let (out, own) = ((x * x + (z - az) * (z - az)).sqrt(), (cx * cx + (cz - az) * (cz - az)).sqrt());
        out - own
    }
    /// How far it is out of the sleeve of a side.
    fn sleeve(&self, side: usize, p: Point) -> f64 {
        let (a, b) = (rig::REST[arm(side, rig::UPPER)], rig::REST[arm(side, rig::FORE)]);
        let along_arm = rig::sub(b, a);
        let t = (rig::dot(rig::sub(p, a), along_arm) / rig::dot(along_arm, along_arm)).clamp(0., 1.);
        let radius = mix(0.050, 0.053, ease(t * 0.53 / 0.12)) - 0.0055 * ease((t * 0.53 - 0.12) / 0.18);
        rig::length(rig::sub(p, rig::mix(a, b, t))) - radius * self.cut.room()
    }
    /// How far it is out of both, with the angle between them filled.
    fn both(&self, side: usize, steep: f64, ring: &Ring, p: Point) -> f64 {
        const FILL: f64 = 0.058;
        let (t, s) = (self.trunk(ring, p) / steep, self.sleeve(side, p));
        let near = (FILL - (t - s).abs()).max(0.) / FILL;
        t.min(s) - near * near * FILL / 4.
    }
    /// The top of the trunk slopes, and its surface is nearer than it is
    /// across.
    fn steep(&self, [_, above, below]: &[Ring; 3], p: Point) -> f64 {
        let up = (self.trunk(above, p) - self.trunk(below, p)) / (2. * E);
        (1. + up * up).sqrt()
    }
    /// Lays a point of the trunk, or of the sleeve of a side, on the shoulder.
    fn join(&self, p: Point, sleeve: Option<usize>) -> Join {
        let side = sleeve.unwrap_or(usize::from(p[0] < 0.));
        let own = if sleeve.is_some() { 1. } else { 0. };
        // Under the arm the two go apart again.
        let high = ease((p[1] - 1.265) / 0.055);
        let none = Join { at: p, part: own, side, face: [0.; 3], share: 0. };
        if high == 0. || p[0].abs() < 0.05 {
            return none;
        }
        let mut rings = self.rings(p[1]);
        let steep = self.steep(&rings, p);
        let deep = if sleeve.is_some() { self.trunk(&rings[0], p) / steep } else { self.sleeve(side, p) };
        // Far within the other it is never seen.
        let share = high * ease((deep + 0.045) / 0.020);
        let mut at = p;
        let mut face = [0.; 3];
        for step in 0..4 {
            if step > 0 {
                rings = self.rings(at[1]);
            }
            let [here, above, below] = &rings;
            let d = self.both(side, steep, here, at);
            face = rig::unit(std::array::from_fn(|i| {
                let (mut a, mut b) = (at, at);
                a[i] += E;
                b[i] -= E;
                // 옆이나 앞으로 옮겨도 높이는 그대로다.
                let (up, down) = if i == 1 { (above, below) } else { (here, here) };
                self.both(side, steep, up, a) - self.both(side, steep, down, b)
            }));
            at = rig::sub(at, rig::scale(face, d.clamp(-0.02, 0.02) * 0.9));
        }
        let at = rig::mix(p, at, share);
        let part = mix(own, ease(self.trunk(&self.ring(at[1]), at) / steep / 0.042), high);
        Join { at, part, side, face, share }
    }
}
impl Join {
    fn grip(&self) -> Grip {
        Grip::Shoulder(self.side, (self.part * 1000.).round() as u16)
    }
    fn sew(&self, part: &mut Part, i: usize) {
        if self.share > 0. {
            part.grip(i, self.grip());
            part.face(i, self.face, self.share);
        }
    }
}

fn sleeve(parts: &mut Figure, c: &Cut, id: f64, side: usize) {
    parts.next(Zone::Outer, Grip::Sleeve(side));
    let s = if side == 0 { 1. } else { -1. };
    // The first rows close the sleeve a little way in from the cuff.
    const INSIDE: usize = 3;
    let rows = if c.quilt > 0. { 64 } else { 40 };
    let hole = Armhole::new(c, id);
    let mut joins = Vec::with_capacity(rows * 20);
    let mut tube = parts.surface(WHITE, rows, 20, true, |r, n| {
        // From the cuff up, so that the outside faces out.
        let t = 1. - r.saturating_sub(INSIDE) as f64 / (rows - 1 - INSIDE) as f64;
        let [at, mut radius, k] = along(&TUBE, t * 8.);
        let at = at * c.sleeve.max(0.2) - [0.07, 0.05, 0., 0.][r.min(INSIDE)];
        let a = TAU * n as f64 / 20.;
        let (front, out) = (cos(a), sin(a));
        radius *= c.room();
        // Closed at the top, for that end lies open to the eye on the shoulder.
        if r == rows - 1 {
            radius = 0.;
        }
        // Creases gather inside the elbow and above the cuff.
        let bend = exp(-pow((at - 0.53) / 0.085, 2.));
        let cuff = exp(-pow((at - 0.93) / 0.055, 2.));
        let mut fold = 0.0040 * bend * sin(at * 150. + id + 1.4 * out) * (0.55 + 0.45 * front)
            + 0.0026 * cuff * sin(at * 190. + id * 2. + out)
            + 0.0018 * sin(a * 3. + at * 13. + id);
        if c.band > 0. {
            // The cuff lies on the wrist, which is 23 to 27 mm round its axis there.
            let over = c.sleeve - c.band / 0.53 - at;
            let slack = ease(over / 0.03) * exp(-pow((over - 0.07) / 0.09, 2.));
            radius += slack * (0.0045 + 0.0014 * sin(a * 5. + id + 3. * at));
            radius = mix(mix(0.0285, 0.0315, ease(-over / -0.10 + 1.)), radius, ease((over + 0.015) / 0.03));
            fold *= ease(over / 0.05);
        }
        if c.quilt > 0. {
            fold = 0.2 * fold + 0.011 * puff(at * 0.53 / c.quilt, a, id + side as f64) * ease(at / 0.1) - 0.003;
        }
        let (p, across) = arm_line(side, at);
        let on = |radius: f64| rig::add(p, rig::add(rig::scale(across, radius * out * s), [0., 0., radius * 1.04 * front]));
        let join = hole.join(on(radius), Some(side));
        joins.push(join);
        // The folds begin where the sleeve comes free of the shoulder.
        let free = join.part * ease((at + 0.10) / 0.1);
        let moved = rig::sub(join.at, on(radius));
        radius += fold * free;
        radius *= [0.02, 0.86, 0.90, 1.][r.min(INSIDE)];
        let q = rig::add(on(radius), moved);
        // The far end of the ring lies the other way round on the right.
        let shade = k * (1. + 22. * fold) * (1. - 0.12 * (1. - out * s) * 0.5) * [0.10, 0.25, 0.60, 0.80, 1.][r.min(INSIDE + 1)];
        [q[0], q[1], q[2], mix(1., shade, join.part)]
    });
    joins.iter().enumerate().for_each(|(i, j)| j.sew(&mut tube, i));
}

/// A pullover whose neck gives way to ours at the back, and whose flanks stay
/// behind when the arms move. Its chest is as full as that of the other tops,
/// or it would come through the straps of a bag.
fn pullover() -> Geometry {
    let mut g = tailored::garment(tailored::KNIT).expect("the pullover comes with the game");
    let mut flanks = vec![];
    for (i, v) in g.vertices.iter_mut().enumerate() {
        let [x, y, z] = v.position.map(f64::from);
        let nape = ease((y - 1.36) / 0.03) * ease((-z - 0.010) / 0.020) * ease((0.075 - x.abs()) / 0.035);
        v.position[2] = (z - 0.018 * nape) as f32;
        let chest = ease((y - 1.04) / 0.06) * ease((1.36 - y) / 0.05) * ease((0.180 - x.abs()) / 0.02) * ease((z - 0.02) / 0.03);
        if chest > 0. {
            let ([side, _, mid], [_, _, front]) = (outside(1.02, PI / 2., y).0, outside(1.02, 0., y).0);
            let (u, w) = (x / side, (z - mid) / (front - mid));
            let (flat, out) = outside(1.02, seoul_math::atan2(u, w), y);
            let over = rig::length(rig::sub([x, y, z], flat));
            const MOST: f64 = 0.004;
            if u.hypot(w) > 1. && over > MOST {
                let k = chest * (1. - (MOST + 0.2 * (over - MOST)) / over);
                v.position = rig::mix([x, y, z], flat, k).map(|v| v as f32);
                v.normal = rig::unit(rig::mix(v.normal.map(f64::from), out, 0.7 * k)).map(|v| v as f32);
            }
        }
        // The sleeves hang further out.
        if y < 0.99 && x.abs() < mix(0.197, 0.178, ease((y - 0.90) / 0.09)) {
            flanks.push((i, share_of(Grip::Trunk, [x, y, z])));
        }
    }
    for extra in &mut g.extra {
        let ExtraData::F32(rows) = &mut extra.data else { continue };
        for (i, (bones, weights)) in &flanks {
            match extra.name {
                "riderBones" => (0..3).for_each(|k| rows[i * 4 + k] = f32::from(bones[k])),
                _ => rows[i * 3..][..3].copy_from_slice(weights),
            }
        }
    }
    g
}

/// Trousers that came over boots with round toes. Those give way to our shoes.
fn slacks() -> Geometry {
    let mut g = tailored::garment(tailored::SLACKS).expect("the trousers come with the game");
    let mut parts = Figure::default();
    for side in 0..2 {
        sock(&mut parts, side, DARK_SOCK);
        shoe(&mut parts, side, Shoe::Laced);
    }
    let shod = parts.build();
    let ExtraData::F32(bones) = &g.extra[0].data else { unreachable!() };
    let kept: Vec<bool> = bones.chunks_exact(4).map(|b| b[3] != Zone::Shoes as usize as f32).collect();
    let mut place = vec![0; kept.len()];
    let mut n = 0;
    for (at, k) in place.iter_mut().zip(&kept) {
        *at = n;
        n += u32::from(*k);
    }
    g.indices = g.indices.chunks_exact(3).filter(|t| t.iter().all(|i| kept[*i as usize])).flatten().map(|i| place[*i as usize]).collect();
    g.indices.extend(shod.indices.iter().map(|i| i + n));
    let mut of = kept.iter();
    g.vertices.retain(|_| *of.next().unwrap());
    g.vertices.extend(shod.vertices);
    for (mine, theirs) in g.extra.iter_mut().zip(shod.extra) {
        assert_eq!((mine.name, mine.size), (theirs.name, theirs.size));
        let (ExtraData::F32(rows), ExtraData::F32(more)) = (&mut mine.data, theirs.data) else { unreachable!() };
        *rows = rows.chunks_exact(mine.size).zip(&kept).filter(|(_, k)| **k).flat_map(|(r, _)| r.iter().copied()).chain(more).collect();
    }
    g.bound()
}

const PALE_SOCK: u32 = 0xdcdad4;
const DARK_SOCK: u32 = 0x26272b;
/// Seen where the trousers end or ride up on a seat.
fn sock(parts: &mut Figure, side: usize, color: u32) {
    let (knee, foot) = (rig::REST[leg(side, rig::SHIN)], rig::REST[leg(side, rig::FOOT)]);
    parts.next(Zone::Fixed, Grip::Shank(side));
    parts.surface(color, 9, 16, true, |r, n| {
        let (t, e) = (r as f64 / 8., TAU * n as f64 / 16.);
        let y = mix(0.078, 0.205, t);
        let mid = rig::mix(foot, knee, (y - foot[1]) / (knee[1] - foot[1]));
        let (w, d) = (mix(0.0345, 0.0390, t), mix(0.0430, 0.0420, t));
        // In the shade of the trousers further up.
        [mid[0] + w * sin(e), y, mid[2] - 0.004 + d * cos(e), mix(0.92, 0.45, ease((y - 0.12) / 0.06))]
    });
}

/// Of thick black yarn.
const STOCKINGS: u32 = 0x252327;

fn bottom(parts: &mut Figure, id: usize) {
    let idf = id as f64;
    // Thigh, knee, calf and hem, half breadths of the leg.
    let [thigh, knee, calf, hem] = [
        [0.084, 0.060, 0.055, 0.047],
        [0.089, 0.068, 0.064, 0.060],
        [0.086, 0.088, 0.094, 0.101],
        [0.085, 0.062, 0.054, 0.045],
        [0.074, 0.050, 0.052, 0.034],
        [0.087, 0.078, 0.076, 0.076],
    ][id];
    let skirt = id == SKIRT;
    let trainer = matches!(id, 1..=3);
    // Narrow ones end over the ankle.
    let short = id == 3;
    parts.next(Zone::Bottom, Grip::Trunk);
    let mut seat = parts.surface(WHITE, 8, 28, true, |r, n| {
        let a = TAU * n as f64 / 28.;
        let [y, w, d, z, k] = [
            [0.795, 0.030, 0.040, 0.000, 0.62],
            [0.810, 0.085, 0.068, -0.002, 0.80],
            [0.835, 0.140, 0.098, -0.006, 0.88],
            [0.870, 0.166, 0.114, -0.008, 0.93],
            [0.915, 0.169, 0.115, -0.006, 0.95],
            [0.970, 0.160, 0.108, 0.000, 0.96],
            [1.030, 0.150, 0.102, 0.002, 0.92],
            [1.040, 0.120, 0.080, 0.002, 0.60],
        ][r];
        [w * sin(a), y, z + d * cos(a), k]
    });
    // One cloth with the legs: no light tells where it goes under between them.
    for i in 0..4 * 28 {
        let a = TAU * (i % 28) as f64 / 28.;
        seat.face(i, [sin(a), 0., cos(a)], [1., 0.95, 0.8, 0.5][i / 28]);
    }
    if !skirt {
        // Between the thighs, which part when their owner sits.
        const ROUND: usize = 24;
        let mut web = parts.surface(WHITE, 10, ROUND, true, |r, n| {
            let (a, t) = (TAU * n as f64 / ROUND as f64, (r as f64 - 1.).max(0.) / 8.);
            let middle = 1. - sin(a) * sin(a);
            let deep = mix(0.026, 0.066, ease(t / 0.8)) * if r == 0 { 0.2 } else { 1. };
            [0.052 * sin(a), mix(0.700 + 0.064 * middle, 0.90, t), deep * cos(a) - 0.002, mix(0.62, 0.86, t)]
        });
        for i in 0..10 * ROUND {
            let (side, ahead) = [sin(TAU * (i % ROUND) as f64 / ROUND as f64), cos(TAU * (i % ROUND) as f64 / ROUND as f64)].into();
            web.face(i, [0.5 * side, 0., ahead], mix(0.66, 0.90, ease((i / ROUND) as f64 / 5.)));
            if side.abs() > 0.45 {
                web.grip(i, Grip::Shank(usize::from(side < 0.)));
            }
        }
    }
    if skirt {
        let cone = |a: f64, y: f64, out: f64| {
            let fall = (0.90 - y).max(0.);
            let pleat = 1. + 0.055 * sin(a * 12. + idf) * ease(fall / 0.3);
            let (w, d) = (0.171 + 0.10 * fall, 0.118 + 0.14 * fall);
            [(w * pleat * out) * sin(a), y, d * pleat * out * cos(a) - 0.004, 0.92 + 1.6 * (pleat - 1.)]
        };
        parts.surface(WHITE, 16, 40, true, |r, n| {
            let y = mix(0.505, 1.0, (r as f64 - 1.).max(0.) / 14.);
            let [x, y, z, k] = cone(TAU * n as f64 / 40., y, if r == 0 { 0.975 } else { 1. });
            [x, y, z, k * if r == 0 { 0.4 } else { 1. }]
        });
        // One sees into it from the front when its wearer sits.
        parts.surface(WHITE, 10, 40, true, |r, n| {
            let t = r as f64 / 9.;
            let [x, y, z, k] = cone(-TAU * n as f64 / 40., mix(0.505, 0.86, t), 0.975);
            [x, y, z, k * mix(0.30, 0.10, t)]
        });
    }
    for side in 0..2 {
        let s = if side == 0 { 1. } else { -1. };
        let [a, b, c] = [rig::THIGH, rig::SHIN, rig::FOOT].map(|k| rig::REST[leg(side, k)]);
        // Under a skirt there are stockings.
        parts.next(if skirt { Zone::Fixed } else { Zone::Bottom }, Grip::Shank(side));
        // Trousers break over the shoe. Heights, half breadth, shade.
        let low = if skirt { 0.085 } else if short { 0.106 } else { 0.052 };
        // The waist of a skirt is no wider than the hips in it, and legs do not
        // stand out from the seat they hang from.
        let hip = if skirt { 0.80 } else { 1. };
        let line = [[low, hem, 0.80], [0.13, hem * 0.99, 0.92], [0.27, calf, 0.95], [0.40, mix(calf, knee, 0.75), 0.95], [0.49, knee, 0.98], [0.60, mix(knee, thigh, 0.40), 0.97], [0.74, mix(knee, thigh, 0.86), 0.96], [0.86, thigh.min(0.081) * hip, 0.82], [0.92, thigh.min(0.078) * hip * 0.92, 0.62]];
        // Many rows where it folds over the shoe and where the knee bends.
        const TIGHT: [usize; 8] = [8, 6, 6, 9, 10, 5, 4, 2];
        const ROUND: usize = 24;
        let rows = TIGHT.iter().sum::<usize>() + 2;
        parts.surface(if skirt { STOCKINGS } else { WHITE }, rows, ROUND, true, |r, n| {
            let (mut left, mut t) = (r.max(1) - 1, 0.);
            for many in TIGHT {
                t += left.min(many) as f64 / many as f64;
                left -= left.min(many);
            }
            let [y, radius, k] = along(&line, t);
            let e = TAU * n as f64 / ROUND as f64;
            let (u, v) = (sin(e), cos(e));
            let mid = if y > b[1] { rig::mix(b, a, (y - b[1]) / (a[1] - b[1])) } else { rig::mix(c, b, (y - c[1]) / (b[1] - c[1])) };
            // The calf sits behind the bone and the knee before it.
            let shape = if skirt { 1. } else { 0.45 };
            let z = mid[2] + shape * (0.010 * exp(-pow((y - 0.50) / 0.05, 2.)) - 0.016 * exp(-pow((y - 0.34) / 0.10, 2.)));
            let slack = if skirt { 0. } else { 1. };
            let behind = exp(-pow((y - 0.485) / 0.055, 2.)) * (0.6 - 0.4 * v);
            let ankle = if short { 0.3 } else { 1. } * exp(-pow((y - 0.115) / 0.050, 2.));
            let fold = slack
                * (0.0042 * behind * sin(y * 135. + idf + 1.3 * u)
                    + 0.0046 * ankle * sin(y * 128. + idf * 2. + 1.1 * u)
                    + 0.0022 * sin(e * 3. + y * 11. + idf)
                    // A crease pressed down the front and the back.
                    + if id == 0 || id == 5 { 0.0050 * pow(v.abs(), 14.) } else { 0. });
            let w = (radius + fold) * if r == 0 { 0.8 } else { 1. };
            // They hang over the heel of the shoe.
            let heel = if skirt || short { 0. } else { 0.017 * ease((0.135 - y) / 0.05) * (-v).max(0.) };
            [mid[0] + w * u, y, z + w * 1.06 * v - heel, k * (1. + 18. * fold) * (1. - 0.10 * (0.5 - 0.5 * u * s)) * if r == 0 { 0.4 } else { 1. }]
        });
        if !skirt {
            sock(parts, side, if trainer && id != 2 { PALE_SOCK } else { DARK_SOCK });
        }
        shoe(parts, side, if trainer { Shoe::Sneaker } else if skirt { Shoe::Loafer } else { Shoe::Laced });
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Shoe {
    Sneaker,
    /// Of leather, with a heel and a thin sole.
    Laced,
    Loafer,
}
/// A sole that rises at the toe, and an upper with a cap over the toes, a panel
/// for the laces and one round the heel.
fn shoe(parts: &mut Figure, side: usize, kind: Shoe) {
    let leather = kind != Shoe::Sneaker;
    let s = if side == 0 { 1. } else { -1. };
    let ankle = rig::REST[leg(side, rig::FOOT)][0];
    // Seen from above, `v` from the heel -1 to the toe 1. Broad at the ball
    // and curved inwards.
    let blunt = if leather { 2.15 } else { 2.5 };
    let broad = |v: f64| 0.98 + 0.10 * v - 0.10 * v * v;
    let half = |v: f64| pow((1. - pow(v.abs(), blunt)).max(0.), 1. / blunt) * broad(v);
    let bend = |v: f64| -s * 0.008 * v * v;
    let spring = |v: f64| 0.009 * ease((v - 0.45) / 0.55);
    // Between the heel and the ball a leather sole does not touch the ground.
    let arch = |v: f64, h: f64| if leather && h < 0.008 { 0.013 * ease((v + 0.42) / 0.03) * ease((0.22 - v) / 0.30) } else { 0. };
    let set = |p: Part| {
        p.rotate_y(s * 0.09).translate(ankle, 0., 0.);
    };
    parts.next(Zone::Fixed, Grip::Leg(side));
    // Height, breadth, length and brightness; the ground side is dark rubber.
    let sole = |parts: &mut Figure, color: u32, rings: &[[f64; 4]]| {
        set(parts.surface(color, rings.len(), 36, true, |r, n| {
            let ([h, w, d, k], e) = (rings[r], TAU * n as f64 / 36.);
            let square = |x: f64| x.signum() * pow(x.abs(), 2. / blunt);
            let v = square(cos(e));
            [w * square(sin(e)) * broad(v) + bend(v), h + spring(v) * (1. - 0.5 * ease((h - 0.004) / 0.02)) + arch(v, h), 0.050 + d * v, k]
        }));
    };
    if leather {
        sole(parts, 0x1d1b19, &[[0.001, 0.004, 0.010, 0.6], [0.001, 0.043, 0.127, 0.7], [0.007, 0.0445, 0.1290, 0.9], [0.021, 0.0450, 0.1300, 1.], [0.0215, 0.0480, 0.1330, 1.2], [0.0265, 0.0480, 0.1330, 1.5], [0.0270, 0.0440, 0.1260, 0.6]]);
    } else {
        sole(parts, 0x4b4843, &[[0.001, 0.004, 0.010, 0.6], [0.001, 0.045, 0.126, 0.7], [0.006, 0.0475, 0.1305, 1.]]);
        sole(parts, 0xd9d6cd, &[[0.006, 0.0475, 0.1305, 0.72], [0.012, 0.0495, 0.1335, 0.95], [0.024, 0.0490, 0.1330, 1.], [0.0285, 0.0470, 0.1300, 0.98], [0.0285, 0.0440, 0.1260, 0.55]]);
    }
    // Round the foot at `v`, `a` from its outer side 0 over the top to PI.
    const TRAINER: [[f64; 2]; 9] = [[-1., 0.070], [-0.75, 0.088], [-0.35, 0.104], [-0.05, 0.103], [0.20, 0.088], [0.45, 0.071], [0.70, 0.060], [0.90, 0.053], [1., 0.047]];
    const DRESS: [[f64; 2]; 9] = [[-1., 0.068], [-0.75, 0.086], [-0.35, 0.100], [-0.05, 0.096], [0.20, 0.080], [0.45, 0.062], [0.70, 0.052], [0.90, 0.046], [1., 0.040]];
    let top = if leather { DRESS } else { TRAINER };
    let high = |v: f64| {
        let i = top.windows(2).position(|w| v < w[1][0]).unwrap_or(top.len() - 2);
        along(&top, i as f64 + (v - top[i][0]) / (top[i + 1][0] - top[i][0]))[1]
    };
    let upper = |v: f64, a: f64, lift: f64| -> Point {
        let low = 0.026 + 0.5 * spring(v);
        let (x, up) = (cos(a), pow(sin(a).max(0.), 0.62));
        // Both ends round off towards the top.
        let lean = v.signum() * 0.024 * up * up * ease((v.abs() - 0.55) / 0.45);
        let side = x.signum() * pow(x.abs(), 0.80) * (1. - 0.16 * up * up);
        [(0.0455 * half(v) + lift) * side + bend(v), low + (high(v) - low) * up + lift * up, 0.050 + (0.1255 + lift) * v - lean]
    };
    parts.next(Zone::Shoes, Grip::Leg(side));
    // From `from` to `to` along the foot, between the angles that `span` gives.
    let panel = |parts: &mut Figure, [rows, cols]: [usize; 2], [from, to]: [f64; 2], span: &dyn Fn(f64) -> [f64; 2], lift: f64, k: f64| {
        set(parts.surface(WHITE, rows, cols, false, |r, n| {
            let v = -cos(mix(seoul_math::acos(-from), seoul_math::acos(-to), r as f64 / (rows - 1) as f64));
            let [a, b] = span(v);
            let t = n as f64 / (cols - 1) as f64;
            // Its edges go down to what it is sewn on.
            let edge = lift > 0. && (r == 0 && from > -0.99 || r == rows - 1 && to < 0.99 || n == 0 && a > 0.05 || n == cols - 1 && b < PI - 0.05);
            let [x, y, z] = upper(v, mix(a, b, t), if edge { -0.0004 } else { lift });
            [x, y, z, k * if edge { 0.62 } else { 1. } * (0.86 + 0.14 * sin(mix(a, b, t)))]
        }));
    };
    let whole = |_: f64| [0., PI];
    panel(parts, [30, 21], [-1., 1.], &whole, 0., 1.);
    // Over the toes, and up the sides behind them.
    let lift = if leather { 0.0009 } else { 0.0016 };
    if kind == Shoe::Loafer {
        // A raised seam round the toes, and a strap over the instep.
        panel(parts, [18, 15], [0.08, 0.80], &|v| {
            let in_ = 0.62 + 0.55 * ease((v - 0.42) / 0.38);
            [in_, PI - in_]
        }, 0.0016, 1.);
        panel(parts, [6, 21], [0.02, 0.21], &|_| [0.10, PI - 0.10], 0.0034, 0.92);
        panel(parts, [12, 21], [-1., -0.52], &whole, lift, 0.90);
        return;
    }
    // Over the toes, and up the sides behind them.
    panel(parts, [12, 21], [if leather { 0.56 } else { 0.66 }, 1.], &whole, lift, if leather { 0.97 } else { 0.86 });
    panel(parts, [12, 21], [-1., -0.52], &whole, lift, if leather { 0.92 } else { 0.84 });
    for near in [true, false] {
        let turn = move |a: [f64; 2]| if near { a } else { [PI - a[1], PI - a[0]] };
        if leather {
            // The quarters are open over the tongue and meet at its foot.
            panel(parts, [14, 9], [-0.50, 0.30], &|v| turn([0.16 + 0.55 * ease((v + 0.05) / 0.35), 1.30]), 0.0014, 0.95);
            continue;
        }
        // Beside the laces, and a band low on the flank.
        panel(parts, [14, 5], [-0.12, 0.56], &|v| turn([0.98 + 0.10 * v, 1.27]), 0.0018, 0.80);
        panel(parts, [14, 6], [-0.56, 0.68], &|v| turn([0., 0.20 + 0.16 * v * v]), 0.0014, 0.88);
    }
    parts.next(Zone::Fixed, Grip::Leg(side));
    let (laces, first, half_wide, color) = if leather { (4, 0.24, 0.011, 0x191817) } else { (6, 0.50, 0.022, 0xe4e1d8) };
    for i in 0..laces {
        let v = mix(first, -0.06, i as f64 / (laces - 1) as f64);
        // Each lies over the tongue.
        set(parts.surface(color, 4, 7, false, |r, n| {
            let along_it = [-1., -0.73, 0.73, 1.][r] * half_wide;
            let a = mix(1.12, PI - 1.12, n as f64 / 6.);
            let [x, y, z] = upper(v + along_it, a, if r == 0 || r == 3 { 0.0012 } else { 0.0038 });
            [x, y, z, if r == 0 || r == 3 { 0.6 } else { 1. }]
        }));
    }
}
/// A box with rounded sides standing on `at`: half breadth, height, half depth.
/// `slack` is how far the cloth hangs in where nothing fills it.
fn pack(parts: &mut Figure, at: Point, size: [f64; 3], round: f64, shade: f64, slack: f64) -> Part<'_> {
    leaning(parts, at, size, round, shade, slack, |_| 0.)
}
/// The same, moved forward by `lean` at each height.
fn leaning(parts: &mut Figure, at: Point, size: [f64; 3], round: f64, shade: f64, slack: f64, lean: impl Fn(f64) -> f64) -> Part<'_> {
    const ROWS: usize = 40;
    const ROUND: usize = 60;
    let of = swollen(at, size, round, slack, lean);
    parts.surface(WHITE, ROWS, ROUND, true, |r, n| {
        // Closer together where it rounds off at both ends.
        let t = 0.5 - 0.5 * cos(PI * r as f64 / (ROWS - 1) as f64);
        let [x, y, z, k] = of(TAU * n as f64 / ROUND as f64, t);
        [x, y, z, shade * k]
    })
}
/// The outside of a full bag, `a` round from the front and from its foot 0 to
/// its top 1, and how bright it is there.
fn swollen(at: Point, [w, h, d]: [f64; 3], round: f64, slack: f64, lean: impl Fn(f64) -> f64) -> impl Fn(f64, f64) -> Sample {
    move |a, t| {
        // Sharp folds with soft valleys between them.
        let ridge = |v: f64| pow(1. - sin(v).abs(), 2.5);
        let edge = |v: f64| v.signum() * pow(v.abs(), round);
        // Fuller below, drawn in at the top.
        // What is half empty narrows more and creases deeper.
        let limp = ease((slack - 0.010) / 0.020);
        let q = pow((1. - pow((2. * t - 1.).abs(), 5.)).max(0.), 0.36) * (1. - (0.12 + 0.12 * limp) * t);
        let sag = 1. + 0.012 * sin(a * 5. + t * 9.);
        // It settles on its foot in creases and is pulled down from above.
        let low = ease((0.55 - t) / 0.4);
        let fold = 0.0065 * low * ridge(t * 16. + 0.9 * sin(a * 2. + w * 40.) + 0.5 * sin(a * 5.))
            + 0.0050 * (1. - 0.6 * low) * ridge(a * 1.5 + t * 3.2 + 0.7 * sin(t * 7. + h * 20.) + 0.4)
            - 0.0030;
        let fold = fold * (1. + 0.9 * limp);
        let hollow = slack * exp(-pow((t - 0.66) / 0.20, 2.)) * pow(cos(a).abs(), 1.5);
        let out = |half: f64, dir: f64| (half * sag - hollow * dir.abs()) * edge(dir) + fold * dir;
        [
            at[0] + q * out(w, sin(a)),
            at[1] + h * t - 0.35 * hollow,
            at[2] + q * out(d, cos(a)) + lean(at[1] + h * t),
            (0.72 + 0.34 * t) * (1. - 0.10 * sin(a) * sin(a)) * (1. + 14. * fold - 3. * hollow),
        ]
    }
}
/// A strip sewn on a full bag along places on it, `w` wide. In its middle runs
/// a cord as thick as `cord`, a zip or a piping.
fn sewn(parts: &mut Figure, of: &impl Fn(f64, f64) -> Sample, line: &[[f64; 2]], w: f64, tape: u32, cord: f64, teeth: u32) {
    let steps = (line.len() - 1) * 5;
    let spot = |i: usize| -> (Point, Point, Point) {
        let on = |t: f64| {
            let [a, y] = along(line, t.clamp(0., (line.len() - 1) as f64));
            let [x, y, z, _] = of(a, y);
            [x, y, z]
        };
        let t = i as f64 / 5.;
        let [a, y] = along(line, t);
        let p = |a: f64, y: f64| {
            let [x, y, z, _] = of(a, y);
            [x, y, z]
        };
        let out = rig::unit(rig::cross(rig::sub(p(a + 0.03, y), p(a - 0.03, y)), rig::sub(p(a, y + 0.01), p(a, y - 0.01))));
        (on(t), out, rig::unit(rig::cross(rig::sub(on(t + 0.1), on(t - 0.1)), out)))
    };
    let rows: Vec<_> = (0..=steps).map(spot).collect();
    // One side of it is seen from outside, whichever way the line runs.
    parts.surface(tape, steps + 1, 4, false, |r, n| {
        let (p, out, side) = rows[r];
        let (x, up) = [(-0.5, -0.004), (-0.42, 0.0022), (0.42, 0.0022), (0.5, -0.004)][n];
        let q = rig::add(p, rig::add(rig::scale(side, x * w), rig::scale(out, up)));
        [q[0], q[1], q[2], 1.]
    });
    for two in rows.windows(2) {
        let [p, q] = [&two[0], &two[1]].map(|(p, out, _)| rig::add(*p, rig::scale(*out, 0.0026)));
        parts.limb(teeth, p, q, cord, cord);
    }
}
/// The outside of a top without its folds, `a` round from the front, and
/// the way out of it.
fn outside(room: f64, a: f64, y: f64) -> (Point, Point) {
    let at = |a: f64, y: f64| {
        let t = TRUNK.windows(2).position(|w| y < w[1][0]).unwrap_or(TRUNK.len() - 2);
        let [_, w, d, z, _] = along(&TRUNK, t as f64 + (y - TRUNK[t][0]) / (TRUNK[t + 1][0] - TRUNK[t][0]));
        let room = 1. + (room - 1.) * ease((1.43 - y) / 0.10);
        [w * room * sin(a), y, z + d * room * cos(a)]
    };
    let across = rig::sub(at(a + 0.02, y), at(a - 0.02, y));
    let up = rig::sub(at(a, y + 0.004), at(a, y - 0.004));
    (at(a, y), rig::unit(rig::cross(across, up)))
}
/// The place on the cloth nearest to one beside it at the same height, but for
/// the top of the shoulders, where it stays as it is.
fn onto(room: f64, p: Point, out: Point) -> (Point, Point) {
    let y = p[1].min(1.43);
    let ([side, _, z], [_, _, front]) = (outside(room, PI / 2., y).0, outside(room, 0., y).0);
    let (q, n) = outside(room, seoul_math::atan2(p[0] / side, (p[2] - z) / (front - z)), y);
    let k = ease((0.65 - out[1]) / 0.35);
    (rig::mix(p, q, k), rig::unit(rig::mix(out, n, k)))
}
/// Webbing lying on the cloth along angles in degrees and heights. It has
/// edges that go down into the cloth, so no light shows under it.
fn webbing(parts: &mut Figure, line: &[[f64; 2]], w: f64, room: f64, lift: f64, k: f64) {
    Band { color: WHITE, w, lift, k }.lay(parts, line, room);
}
struct Band {
    color: u32,
    w: f64,
    /// How thick it is.
    lift: f64,
    k: f64,
}
impl Band {
    fn lay(&self, parts: &mut Figure, line: &[[f64; 2]], room: f64) {
        let Self { color, w, lift, k } = *self;
        let rows = (line.len() - 1) * 6 + 1;
        let at = |t: f64| {
            let [a, y] = along(line, t);
            outside(room, a.to_radians(), y)
        };
        let cut = Cut { ease: room, ..PLAIN };
        let hole = Armhole::new(&cut, 0.);
        // Across it: how far to the side, how high and how bright. It is flat with
        // a bound edge, so the corners are there twice for the light to break on.
        const ACROSS: [[f64; 3]; 11] = [[-1., -0.020, 0.4], [-1., 0.0045, 0.75], [-1., 0.0045, 0.90], [-0.80, 0.0062, 0.94], [-0.76, 0.0052, 0.62], [0., 0.0064, 1.04], [0.76, 0.0052, 0.62], [0.80, 0.0062, 0.94], [1., 0.0045, 0.90], [1., 0.0045, 0.75], [1., -0.020, 0.4]];
        // 가로로 늘어선 점들은 모두 한 자리에서 나온다.
        let spot = |r: usize| {
            let t = r as f64 / 6.;
            let (p, out) = at(t);
            // Lifted with the cloth where the sleeve fills out the shoulder.
            let join = hole.join(p, None);
            let (ahead, behind) = (at((t + 0.1).min(line.len() as f64 - 1.)).0, at((t - 0.1).max(0.)).0);
            (join, out, rig::unit(rig::cross(rig::sub(ahead, behind), out)))
        };
        let spots: Vec<(Join, Point, Point)> = (0..rows).map(spot).collect();
        let mut strip = parts.surface(color, rows, ACROSS.len(), false, |r, n| {
            let (join, out, side) = spots[r];
            let p = join.at;
            let [x, up, shade] = ACROSS[n];
            // Padding gives way under a strap and stands up beside it.
            let beside = rig::add(p, rig::scale(side, x * w * 0.5));
            let (on, out) = if join.share > 0. { (beside, out) } else { onto(room, beside, out) };
            let q = rig::add(on, rig::scale(out, up + lift + 0.07 * (room - 1.02)));
            // Its ends go down into the cloth as its sides do.
            let q = if r == 0 || r == rows - 1 { rig::add(q, rig::scale(out, -0.020 - lift)) } else { q };
            [q[0], q[1], q[2], k * shade]
        });
        for (r, (join, ..)) in spots.iter().enumerate().filter(|(_, s)| s.0.share > 0.) {
            (0..ACROSS.len()).for_each(|n| strip.grip(r * ACROSS.len() + n, join.grip()));
        }
    }
}
/// A flat strap through points, `w` wide across `side`.
fn strap(parts: &mut Figure, line: &[Point], w: f64, side: impl Fn(f64) -> Point, k: f64) {
    let rows = (line.len() - 1) * 4 + 1;
    for back in [false, true] {
        parts.surface(WHITE, rows, 3, false, |r, n| {
            let p = along(line, r as f64 / 4.);
            let q = rig::add(p, rig::scale(side(r as f64 / (rows - 1) as f64), (n as f64 - 1.) * w * 0.5 * if back { -1. } else { 1. }));
            [q[0], q[1], q[2], k * if n == 1 { 1.1 } else { 0.7 }]
        });
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Strap {
    /// The bag hangs on it.
    Worn,
    /// It lies about the bag on a lap.
    Off,
    /// The bag is on the lap, and it is still over the shoulder: see `sling`.
    Over,
}
/// The strap of a small bag on the lap, around the body. From the left ring of the bag it goes up
/// the chest to the left shoulder, down the back and around the right side to the other ring.
fn sling(parts: &mut Figure, room: f64) {
    parts.next(Zone::Bag, Grip::Trunk);
    let line = [
        [336., 1.172], [326., 1.162], [312., 1.148], [292., 1.132], [264., 1.120], [228., 1.150], [196., 1.220], [164., 1.305],
        [128., 1.370], [90., 1.402], [62., 1.374], [42., 1.325], [31., 1.250], [27., 1.180], [25.5, 1.138],
    ];
    webbing(parts, &line, 0.026, room, 0.002, 0.9);
}
fn bag(parts: &mut Figure, id: usize, room: f64, tied: Strap) {
    let straps = tied == Strap::Worn;
    parts.next(Zone::Bag, Grip::Bone(rig::CHEST));
    if id < BACKPACKS {
        let ([w, h, d], round) = [([0.150, 0.43, 0.085], 0.55), ([0.155, 0.45, 0.075], 0.32), ([0.135, 0.40, 0.060], 0.42)][id];
        // On a lap it is half empty: lower, wider at its foot and not as deep.
        let [w, h, d] = if straps { [w, h, d] } else { [w * 1.03, h * 0.87, d * 0.90] };
        // Pressed into the cloth a little, and up along the back to the shoulders.
        let z = outside(room, PI, 1.22).0[2] + 0.008 - d;
        let lean = |y: f64| if straps { (outside(room, PI, y.clamp(1.22, 1.40)).0[2] - outside(room, PI, 1.22).0[2]).max(0.) } else { 0. };
        let slack = if straps { 0.006 } else { 0.032 };
        leaning(parts, [0., 0.985, z], [w, h, d], round, 1., slack, lean);
        // A front pocket and one for a bottle on each side.
        let pocket = ([0., 1.010, z - d * 0.86], [w * 0.80, h * 0.48, 0.030]);
        pack(parts, pocket.0, pocket.1, round, 0.93, 0.004);
        for s in [-1., 1.] {
            pack(parts, [s * w * 0.93, 0.992, z - d * 0.05], [0.020, h * 0.36, d * 0.62], 0.45, 0.62, 0.);
        }
        // The zip of the bag from one side over the top to the other, and
        // that of the pocket.
        parts.next(Zone::Fixed, Grip::Bone(rig::CHEST));
        let (outer, front) = (swollen([0., 0.985, z], [w, h, d], round, slack, lean), swollen(pocket.0, pocket.1, round, 0.004, |_| 0.));
        let whole = [[0.50, 0.44], [0.53, 0.60], [0.56, 0.74], [0.60, 0.85], [0.68, 0.915], [0.82, 0.94], [1., 0.945], [1.18, 0.94], [1.32, 0.915], [1.40, 0.85], [1.44, 0.74], [1.47, 0.60], [1.50, 0.44]];
        sewn(parts, &outer, &whole.map(|[a, t]| [a * PI, t]), 0.022, 0x232326, 0.0021, 0x55565b);
        let small = [[0.62, 0.70], [0.68, 0.80], [0.80, 0.84], [1., 0.85], [1.20, 0.84], [1.32, 0.80], [1.38, 0.70]];
        sewn(parts, &front, &small.map(|[a, t]| [a * PI, t]), 0.018, 0x232326, 0.0018, 0x55565b);
        // Their pulls hang where they were let go.
        for ([x, y, z, _], long) in [(outer(1.30 * PI, 0.918), 0.030), (front(0.72 * PI, 0.815), 0.024)] {
            parts.limb(0x8b8d92, [x, y, z - 0.005], [x, y - 0.4 * long, z - 0.007], 0.0024, 0.0020);
            parts.limb(0x2a2a2d, [x, y - 0.4 * long, z - 0.007], [x, y - long, z - 0.006], 0.0030, 0.0026);
        }
        parts.next(Zone::Bag, if straps { Grip::Trunk } else { Grip::Bone(rig::CHEST) });
        // It stands on a full bag and falls over on a limp one.
        let (foot, high) = if straps { (1.405, 0.040) } else { (0.985 + h * 0.955, 0.024) };
        let loop_ = [[-0.030, 0., 0.6], [-0.022, 1., 0.5], [0.022, 1., 0.5], [0.030, 0., 0.6]].map(|[x, up, k]| [x, foot + high * up, z + d * (k + if straps { 0. } else { 0.5 * up }) + lean(1.40)]);
        strap(parts, &loop_, 0.016, |_| [0., 0., 1.], 0.8);
        for s in [-1., 1.].into_iter().filter(|_| !straps) {
            // Off the shoulders they lie under it and hang over the thighs.
            let line = [[0.055, 0.90, 0.], [0.115, 0.90, 0.], [w - 0.022, 0.78, 0.004], [w - 0.006, 0.58, 0.010], [w - 0.010, 0.38, 0.008], [w - 0.040, 0.18, 0.], [0.070, 0.10, 0.]];
            let line = line.map(|[x, t, low]| [s * x * (1. - 0.24 * t), 0.985 + h * t, z + d * 0.80 + low]);
            let along_it = |t: f64| {
                let t = t * (line.len() - 1) as f64;
                rig::sub(along(&line, (t + 0.1).min(line.len() as f64 - 1.)), along(&line, (t - 0.1).max(0.)))
            };
            strap(parts, &line, 0.042, |t| rig::unit(rig::cross([0., 0., 1.], along_it(t))), 0.85);
        }
        for s in [-1., 1.].into_iter().filter(|_| straps) {
            // Over the shoulder, down the front and back under the arm.
            // It is padded as far as the ribs, and a narrow band from there down to
            // the foot of the bag, drawn tight through a buckle.
            let line = [[168., 1.285], [152., 1.345], [122., 1.385], [90., 1.406], [58., 1.385], [41., 1.330], [37., 1.250], [42., 1.170]];
            webbing(parts, &line.map(|[a, y]| [s * a, y]), 0.056, room, 0.0045, 0.9);
            parts.next(Zone::Fixed, Grip::Trunk);
            // The band is sewn on along the padding, from the top of the shoulder down.
            let sewn = [[74., 1.398], [58., 1.385], [41., 1.330], [37., 1.250], [40.5, 1.186]];
            Band { color: 0x2b2b2e, w: 0.022, lift: 0.0072, k: 0.95 }.lay(parts, &sewn.map(|[a, y]| [s * a, y]), room);
            let line = [[40., 1.205], [45., 1.150], [58., 1.108], [80., 1.070], [110., 1.036], [140., 1.012], [163., 1.000]];
            let band = Band { color: 0x2b2b2e, w: 0.021, lift: 0.0045, k: 1. };
            band.lay(parts, &line.map(|[a, y]| [s * a, y]), room);
            let buckle = Band { color: 0x1b1b1d, w: 0.034, lift: 0.011, k: 1. };
            buckle.lay(parts, &[[42.4, 1.176], [44.6, 1.158]].map(|[a, y]| [s * a, y]), room);
            parts.next(Zone::Bag, Grip::Trunk);
        }
        return;
    }
    // Across the body to the right hip, or from the left shoulder.
    let cross = id == 3;
    if cross {
        parts.next(Zone::Bag, Grip::Bone(rig::PELVIS));
        // Worn it lies flat against the hip.
        let (yaw, [x, z]) = if straps {
            let (at, out) = outside(room, (-36f64).to_radians(), 0.95);
            let off = 0.031 + 0.07 * (room - 1.02);
            (seoul_math::atan2(out[0], out[2]), [at[0] + off * out[0], at[2] + off * out[2]])
        } else {
            (0., [-0.105, 0.170])
        };
        // The flap is wider than the bag, so that neither comes through the folds of the other.
        let (foot, size) = ([0., 0.925, 0.010], [0.116, 0.108, 0.036]);
        pack(parts, [0., 0.865, 0.], [0.105, 0.165, 0.036], 0.45, 1., 0.004).rotate_y(yaw).translate(x, 0., z);
        pack(parts, foot, size, 0.40, 0.9, 0.002).rotate_y(yaw).translate(x, 0., z);
        let (sn, cs) = (sin(yaw), cos(yaw));
        let put = |[px, y, pz]: Point| [x + px * cs + pz * sn, y, z + pz * cs - px * sn];
        let flap = swollen(foot, size, 0.40, 0.002, |_| 0.);
        let on_flap = |a: f64, t: f64| {
            let [px, y, pz, k] = flap(a, t);
            let [px, y, pz] = put([px, y, pz]);
            [px, y, pz, k]
        };
        // Bound along its edge.
        let edge = [[-0.47, 0.30], [-0.44, 0.17], [-0.34, 0.13], [0., 0.13], [0.34, 0.13], [0.44, 0.17], [0.47, 0.30]];
        sewn(parts, &on_flap, &edge.map(|[a, t]| [a * PI, t]), 0.009, 0xb4b4b4, 0.0013, 0x9a9a9a);
        // A lock that turns, and a ring at each end for the strap.
        parts.next(Zone::Fixed, Grip::Bone(rig::PELVIS));
        const METAL: u32 = 0x9c9283;
        let front = flap(0., 0.30);
        let lock = |across: f64, off: f64| put([across, front[1], front[2] + off]);
        parts.limb(METAL, lock(0., -0.004), lock(0., 0.0065), 0.0100, 0.0092);
        parts.limb(METAL, lock(-0.0065, 0.0082), lock(0.0065, 0.0082), 0.0026, 0.0026);
        for s in [-1., 1.] {
            let ring = |n: usize| {
                let e = TAU * n as f64 / 8.;
                put([s * (0.101 + 0.009 * sin(e)), 1.012 + 0.010 * cos(e), 0.012])
            };
            for n in 0..8 {
                parts.limb(METAL, ring(n), ring(n + 1), 0.0015, 0.0015);
            }
        }
        if tied == Strap::Over {
            // From its rings back to the belly, where `sling` goes on. The belly of whoever holds it
            // is 14 to 16 cm behind the middle of the bag. The ends go into the cloth.
            parts.next(Zone::Bag, Grip::Bone(rig::PELVIS));
            for s in [-1., 1.] {
                let line = [[0.102, 1.014, 0.012], [0.100, 1.017, -0.030], [0.094, 1.021, -0.075], [0.080, 1.036, -0.120], [0.069, 1.058, -0.155], [0.066, 1.066, -0.180]];
                strap(parts, &line.map(|[px, y, pz]| put([s * px, y, pz])), 0.026, |_| [1., 0., 0.], 0.80);
            }
            return;
        }
        if !straps {
            // Off the shoulder the strap falls over the front.
            parts.next(Zone::Bag, Grip::Bone(rig::PELVIS));
            let line = [[-0.104, 1.012, 0.014], [-0.098, 0.985, 0.036], [-0.076, 0.940, 0.048], [-0.034, 0.906, 0.052], [0.018, 0.893, 0.048], [0.060, 0.913, 0.049], [0.086, 0.950, 0.046], [0.099, 0.988, 0.036], [0.104, 1.012, 0.014]].map(put);
            strap(parts, &line, 0.013, |t| {
                let t = t * (line.len() - 1) as f64;
                let run = rig::sub(along(&line, (t + 0.1).min(line.len() as f64 - 1.)), along(&line, (t - 0.1).max(0.)));
                rig::unit(rig::cross([0., 0., 1.], run))
            }, 0.80);
            return;
        }
        parts.next(Zone::Bag, Grip::Trunk);
        // From the bag up the back, over the left shoulder and down again.
        let line = [
            [288., 0.990],
            [232., 1.070],
            [196., 1.190],
            [164., 1.300],
            [128., 1.370],
            [90., 1.402],
            [52., 1.370],
            [22., 1.290],
            [-8., 1.180],
            [-34., 1.080],
            [-52., 1.010],
        ];
        webbing(parts, &line, 0.028, room, 0.002, 0.9);
    } else {
        parts.next(Zone::Bag, Grip::Bone(rig::PELVIS));
        hanging(parts);
        parts.next(Zone::Bag, Grip::Trunk);
        // Both handles lie on the shoulder together and part before and behind
        // the arm.
        let over = [[126., 1.325], [110., 1.380], [90., 1.406], [70., 1.380], [54., 1.325]];
        webbing(parts, &over, 0.030, room, 0.002, 0.9);
        for (end, z) in [(over[0], HUNG[2] - HELD), (over[4], HUNG[2] + HELD)] {
            let (top, out) = outside(room, end[0].to_radians(), end[1]);
            let top = rig::add(top, rig::scale(out, 0.006 + 0.07 * (room - 1.02)));
            let line = [[0.262, 1.075, z], [0.246, 1.200, z + 0.45 * (top[2] - z)], top];
            // Broad along the bag where it is sewn on, and turned to lie on the shoulder.
            const ROWS: usize = 13;
            parts.surface(WHITE, ROWS, 10, true, |r, n| {
                let (t, e) = (r as f64 / (ROWS - 1) as f64 * 2., TAU * n as f64 / 10.);
                let run = rig::unit(rig::sub(along(&line, (t + 0.1).min(2.)), along(&line, (t - 0.1).max(0.))));
                let flat = rig::mix([0., 0., 1.], [1., 0., 0.], ease((t - 0.3) / 1.5));
                let side = rig::unit(rig::sub(flat, rig::scale(run, rig::dot(flat, run))));
                let out = rig::cross(side, run);
                let q = rig::add(along(&line, t), rig::add(rig::scale(side, 0.012 * sin(e)), rig::scale(out, 0.0036 * cos(e))));
                [q[0], q[1], q[2], 0.85 + 0.12 * cos(e).abs()]
            });
        }
    }
}

/// Where the foot of the shopper hangs beside a standing body.
const HUNG: Point = [0.262, 0.800, -0.0225];
/// Its handles are sewn on so far from its middle.
const HELD: f64 = 0.0625;
/// The shopper on a shoulder: two sheets of cloth held up at the handles.
/// Between and beside these the mouth sinks, and folds run down from them.
fn hanging(parts: &mut Figure) {
    const HIGH: f64 = 0.298;
    // How high, half its breadth and half its depth.
    const SHAPE: [[f64; 3]; 9] = [
        [0.000, 0.118, 0.026],
        [0.006, 0.146, 0.043],
        [0.036, 0.158, 0.053],
        [0.090, 0.161, 0.052],
        [0.150, 0.160, 0.045],
        [0.210, 0.159, 0.033],
        [0.255, 0.160, 0.020],
        [0.285, 0.161, 0.011],
        [HIGH, 0.161, 0.007],
    ];
    let last = (SHAPE.len() - 1) as f64;
    let ridge = |v: f64| pow(1. - sin(v).abs(), 2.6);
    let skin = |t: f64, a: f64, out: f64| -> Sample {
        let [y, w, d] = along(&SHAPE, t);
        let (u, v) = (sin(a), cos(a));
        let square = |c: f64, k: f64| c.signum() * pow(c.abs(), k);
        let z = w * square(v, 0.55);
        let h = y / HIGH;
        // The mouth between the handles, and its corners.
        let beside = ((z.abs() - HELD) / 0.10).max(0.);
        let sag = pow(h, 2.) * (0.011 * pow(cos((z / HELD).clamp(-1., 1.) * PI / 2.), 1.4) + 0.030 * pow(beside, 1.2));
        let mut deep = 0.;
        for s in [-1., 1.] {
            let (across, down) = (z - s * HELD, HIGH + 0.012 - y);
            let far = (across * across + down * down).sqrt();
            // The two sheets do not fold alike.
            let turn = atan2(across, down) * 2.6 + 0.8 * s + 1.1 * square(u, 0.2) + 1.4 * far / 0.3;
            deep += ridge(turn) * exp(-far / 0.17) * ease(far / 0.035);
        }
        // What is in it pushes the cloth out below and gathers it at the foot.
        let full = 0.006 * sin(17. * z + 1.3 * u + 0.6) * sin(PI * h.min(1.)) + 0.004 * ridge(26. * h + 9. * z * u) * ease((0.35 - h) / 0.3);
        let fold = (full - 0.013 * deep) * ease(h / 0.10) * ease((1.03 - h) / 0.12) + out;
        let hem = 1. - 0.28 * exp(-pow((h - 0.90) / 0.012, 2.));
        let shade = (0.98 - 0.34 * deep.min(1.)) * (0.76 + 0.24 * ease(h / 0.25)) * hem;
        [HUNG[0] + d * square(u, 0.7) + fold * square(u, 0.5), HUNG[1] + y - sag, HUNG[2] + z, shade]
    };
    const ROWS: usize = 42;
    const COLS: usize = 72;
    parts.surface(WHITE, ROWS, COLS, true, |r, n| {
        let a = TAU * n as f64 / COLS as f64;
        match r {
            0 => [HUNG[0], HUNG[1], HUNG[2], 0.6],
            // The hem is turned in, and it is dark inside.
            _ if r == ROWS - 1 => {
                let [x, y, z, _] = skin(last, a, -0.004);
                [x, y - 0.014, z, 0.2]
            }
            _ => skin(last * (r - 1) as f64 / (ROWS - 3) as f64, a, 0.),
        }
    });
}

/// The shopper on a lap.
const SLUMPED: usize = BARE + PADDED - 1;
/// Half empty, its mouth fallen shut towards the belly and the handles over
/// its front. It stands on the same spot as the small bag.
fn slumped(parts: &mut Figure) {
    const FOOT: Point = [0., 0.865, 0.170];
    /// Less is squarer.
    const BOXY: f64 = 0.58;
    // How high, half its breadth, half its depth, how far back.
    const SHAPE: [[f64; 4]; 8] = [
        [0.000, 0.105, 0.030, 0.000],
        [0.004, 0.150, 0.054, 0.000],
        [0.028, 0.163, 0.066, 0.000],
        [0.066, 0.164, 0.062, 0.004],
        [0.102, 0.163, 0.046, 0.014],
        [0.130, 0.163, 0.026, 0.026],
        [0.150, 0.164, 0.010, 0.036],
        [0.160, 0.165, 0.005, 0.041],
    ];
    let skin = |t: f64, a: f64, out: f64| -> Sample {
        let [y, w, d, back] = along(&SHAPE, t);
        let (u, v) = (sin(a), cos(a));
        let square = |c: f64| c.signum() * pow(c.abs(), BOXY);
        let h = t / (SHAPE.len() - 1) as f64;
        // Creases run up from the corners of the foot, and the cloth hangs in
        // between. Few and deep, for it is heavy.
        let crease = |k: f64| pow(1. - (sin(k)).abs(), 3.);
        let free = ease(h / 0.25) * ease((1.02 - h) / 0.2);
        let side = u.abs();
        let deep = 0.62 * crease(3.1 * side + 2.3 * h + 0.5 * v + 0.4 * u) + 0.38 * crease(5.3 * u - 3.4 * h + 1.1 + v);
        // Stitched all the way round under the mouth.
        let hem = 1. - 0.30 * exp(-pow((h - 0.84) / 0.010, 2.));
        let lump = 0.007 * sin(2.6 * u + 1.9 * h + 0.8) * sin(3.4 * h + 1.2 * u) * v.abs();
        let fold = free * (lump - 0.016 * deep) + out;
        // Its top sinks between what is in it, and at the corners.
        let sag = pow(h, 1.6) * (0.026 * pow(side, 2.) + 0.009 * sin(4.3 * u + 0.9) + 0.004 * sin(9.7 * u));
        [FOOT[0] + w * square(u) + fold * u, FOOT[1] + y - sag, FOOT[2] - back + d * square(v) + fold * v, (1.04 - 0.42 * free * deep - 0.25 * (1. - ease(h / 0.2))) * hem]
    };
    let whole = Grip::Bone(rig::PELVIS);
    parts.next(Zone::Bag, whole);
    const ROWS: usize = 40;
    const COLS: usize = 64;
    let last = (SHAPE.len() - 1) as f64;
    parts.surface(WHITE, ROWS, COLS, true, |r, n| {
        let a = TAU * n as f64 / COLS as f64;
        match r {
            // Its foot is closed.
            0 => [FOOT[0], FOOT[1], FOOT[2], 0.6],
            // A turned hem round the mouth, and dark inside.
            _ if r == ROWS - 1 => {
                let [x, y, z, _] = skin(last, a, -0.004);
                [x, y - 0.012, z, 0.22]
            }
            _ => skin(last * (r - 1) as f64 / (ROWS - 3) as f64, a, 0.),
        }
    });
    // One handle over the front and one over that, not quite together.
    for (dx, low, lift) in [(0.012, 0.044, 0.0040), (-0.022, 0.024, 0.0068)] {
        let at = |x: f64, y: f64| -> Point {
            // The row of the front that is so high there.
            let t = (0..=60).map(|i| last * i as f64 / 60.).find(|t| skin(*t, 0., 0.)[1] >= FOOT[1] + y).unwrap_or(last);
            let [_, w, ..] = along(&SHAPE, t);
            let a = pow((x / w).abs().min(1.), 1. / BOXY).asin().copysign(x);
            let [_, _, z, _] = skin(t, a, 0.);
            [x, FOOT[1] + y, z + lift + 0.003]
        };
        const REACH: [[f64; 2]; 9] = [[-0.074, 0.118], [-0.075, 0.098], [-0.070, 0.072], [-0.048, 0.030], [0., 0.], [0.048, 0.030], [0.070, 0.072], [0.075, 0.098], [0.074, 0.118]];
        let line = REACH.map(|[x, y]| {
            let y = low + y * (0.132 - low) / 0.118;
            at(x + dx * ease((0.118 - y) / 0.05), y)
        });
        let run = |t: f64| {
            let t = t * (line.len() - 1) as f64;
            rig::sub(along(&line, (t + 0.1).min(line.len() as f64 - 1.)), along(&line, (t - 0.1).max(0.)))
        };
        strap(parts, &line, 0.026, |t| rig::unit(rig::cross([0., 0., 1.], run(t))), 0.80);
    }
}

/// In the right hand. The second is in a pale case.
fn phone(parts: &mut Figure, id: usize) {
    let [w, h, d] = hand::PHONE;
    let [mid, up, out] = hand::phone(1);
    let across = rig::cross(up, out);
    let at = |x: f64, y: f64, z: f64| rig::add(mid, rig::add(rig::scale(across, x), rig::add(rig::scale(up, y), rig::scale(out, z))));
    parts.next(Zone::Fixed, Grip::Bone(arm(1, rig::HAND)));
    // A plate with round corners, from its back to its front. Each row has
    // how far in and how far out it is.
    let mut plate = |color: u32, x: f64, y: f64, [w, h]: [f64; 2], corner: f64, rows: &[[f64; 2]]| {
        const COLS: usize = 24;
        parts.surface(color, rows.len(), COLS, true, |r, n| {
            let [inset, z] = rows[r];
            let a = TAU * (n as f64 + 0.5) / COLS as f64;
            let round = (corner - inset).max(0.0004);
            let q = [cos(a), sin(a)].map(|c| if c < 0. { (c, -1.) } else { (c, 1.) });
            // The last row closes the plate at its middle.
            let k = if inset >= 1. { 0. } else { 1. };
            let p = at(x + k * (q[0].1 * (w / 2. - corner) + q[0].0 * round), y + k * (q[1].1 * (h / 2. - corner) + q[1].0 * round), z);
            [p[0], p[1], p[2], 1.]
        });
    };
    let case = [0x1d1e22, 0xd8d3cb][id];
    plate(case, 0., 0., [w, h], 0.0095, &[[1., -d / 2.], [0.0016, -d / 2.], [0., -d / 2. + 0.0016], [0., d / 2. - 0.0010], [0.0010, d / 2.], [1., d / 2.]]);
    plate(0x0b0c0f, 0., 0., [w - 0.0030, h - 0.0030], 0.0080, &[[0., d / 2. + 0.0001], [1., d / 2. + 0.0001]]);
    plate(0xc3d2dc, 0., 0.0005, [w - 0.0065, h - 0.0110], 0.0055, &[[0., d / 2. + 0.0002], [1., d / 2. + 0.0002]]);
    // Lenses in a corner of the back.
    let back = -d / 2.;
    plate([0x292b30, 0xbfb9b0][id], 0.0185, 0.0525, [0.0270, 0.0330], 0.0070, &[[1., back - 0.0014], [0.0010, back - 0.0014], [0., back]]);
    for y in [0.0600, 0.0450] {
        plate(0x050608, 0.0185, y, [0.0110, 0.0110], 0.0054, &[[1., back - 0.0022], [0.0006, back - 0.0022], [0., back - 0.0014]]);
    }
}

#[cfg(test)]
mod tests {
    use super::super::rig::{BONES, ZONES};
    use super::*;

    #[test]
    fn the_arms_of_glasses_do_not_go_into_the_temples() {
        use rayon::prelude::*;
        let sunk: Vec<String> = (0..super::super::faces::HEADS)
            .into_par_iter()
            .flat_map_iter(|h| {
                let fit = Fit::new(h);
                let mut out = vec![];
                for s in [-1., 1.] {
                    let corner = [s * (fit.eye[0] + 0.0209), fit.eye[1] + 0.0027, fit.eye[2] + 0.017];
                    for two in temple(&fit, s, corner).windows(2) {
                        for k in 0..4 {
                            let [x, y, z] = rig::mix(two[0], two[1], k as f64 / 4.);
                            let skin = fit.reach([0., y, z], [s, 0., 0.]).unwrap_or(0.);
                            if z > 0.028 && x.abs() < skin + 0.0005 {
                                out.push(format!("head {h}: {:.1} mm deep at z {z:.3}", (skin - x.abs()) * 1e3));
                            }
                        }
                    }
                }
                out
            })
            .collect();
        assert!(sunk.is_empty(), "{}", sunk.join("\n"));
    }
    #[test]
    fn every_piece_is_whole_at_every_distance() {
        let mut seen = std::collections::HashSet::new();
        let mut total = [0; LODS];
        for p in Piece::all() {
            assert!(seen.insert(p.index()));
            let mut before = usize::MAX;
            for lod in 0..LODS {
                let g = super::super::thin::piece(p, lod);
                let n = g.vertices.len();
                assert!(n > 0 && g.triangles() > 0, "{p:?} {lod}");
                assert!(g.triangles() <= before, "{p:?} {lod}");
                before = g.triangles();
                total[lod] += before;
                assert!(g.indices.iter().all(|i| (*i as usize) < n));
                for v in &g.vertices {
                    assert!(v.position.iter().chain(&v.normal).chain(&v.color).all(|x| x.is_finite()), "{p:?}");
                    let [x, y, z] = v.position;
                    assert!(x.abs() < 0.45 && (-0.001..1.80).contains(&y) && z.abs() < 0.45, "{p:?} {:?}", v.position);
                }
                let [ExtraData::F32(b), ExtraData::F32(w)] = [&g.extra[0].data, &g.extra[1].data] else { panic!() };
                assert_eq!((b.len(), w.len()), (n * 4, n * 3));
                assert!(b.chunks(4).all(|b| b[..3].iter().all(|b| *b < BONES as f32) && b[3] < ZONES as f32));
                assert!(w.chunks(3).all(|w| (w.iter().sum::<f32>() - 1.).abs() < 1e-5));
            }
        }
        assert_eq!(seen.len(), PIECES);
        println!("triangles of all pieces by distance: {total:?}");
    }

    /// 나누어 셈하기 전의 `cloth`, `Armhole`, `Band::lay`.
    fn cloth_before(c: &Cut, id: f64, y: f64, a: f64, out: f64) -> Sample {
        let t = TRUNK.windows(2).position(|w| y < w[1][0]).unwrap_or(TRUNK.len() - 2);
        let t = t as f64 + (y - TRUNK[t][0]) / (TRUNK[t + 1][0] - TRUNK[t][0]);
        let [_, mut w, mut d, z, k] = along(&TRUNK, t.clamp(0., TRUNK.len() as f64 - 1.));
        let (u, v) = (sin(a), cos(a));
        // Room in the cloth, none at the neck.
        let room = 1. + (c.ease - 1.) * ease((1.43 - y) / 0.10);
        (w, d) = (w * room, d * room);
        // A skirt of cloth widens and falls in folds.
        let fall = (0.90 - y).max(0.);
        w -= fall * 0.015;
        d += fall * 0.075;
        // Folds: slack over the waist, pulls from the armpits, a lazy drape.
        let slack = exp(-pow((y - 1.02) / 0.075, 2.));
        let mut fold = 0.0042 * slack * sin(y * 118. + 2.1 * sin(a * 2. + id) + id)
            + 0.0030 * sin(a * 7. + id * 1.7 + y * 9.) * ease((1.30 - y) / 0.2)
            + 0.0034 * sin((y - 0.55 * u.abs()) * 74. + id) * exp(-pow((y - 1.21) / 0.07, 2.)) * u * u
            + fall * 0.040 * sin(a * 9. + id);
        if c.quilt > 0. {
            // Sewn to the zip, so the rolls die away towards it.
            let zip = 0.25 + 0.75 * ease((sin(a * 0.5).abs() - 0.02) / 0.10);
            // The yoke over the shoulders lies flat, for the sleeves are set in it.
            let yoke = ease((y - YOKE) / 0.03);
            fold = 0.15 * fold * (1. - yoke) + 0.018 * puff((y - YOKE) / c.quilt, a, id) * zip * (1. - 0.92 * yoke) - 0.006 * (1. - yoke);
        }
        if c.quilt == 0. && c.open > 1.5 {
            // A zip holds the cloth on both sides of it.
            fold *= 0.2 + 0.8 * ease((sin(a * 0.5).abs() - 0.03) / 0.12);
        }
        if c.band > 0. {
            // The band is tight, and the cloth above it hangs over it in gathers.
            let over = y - c.hem - c.band;
            let slack = ease(over / 0.012) * exp(-pow((over - 0.030) / 0.040, 2.));
            fold = mix(-0.0075, fold, ease((over + 0.006) / 0.012)) + slack * (0.0065 + 0.0022 * sin(a * 11. + 1.7 * sin(a * 3. + id)));
        }
        let shade = k * (1. + 16. * fold.clamp(-0.02, 0.012)) * (1. - 0.20 * u * u * ease((1.36 - y) / 0.1));
        let body = 1. + fold / 0.14;
        let x = (w * body + out) * u;
        let hang = if c.vented() && v > 0. { hang(x, y) } else { 0. };
        [x, y, z + (d * body + out) * v - hang, shade]
    }
    struct Before<'a> {
        cut: &'a Cut,
        id: f64,
    }
    impl Before<'_> {
        /// How far a point is out of the trunk.
        fn trunk(&self, [x, y, z]: Point) -> f64 {
            let y = y.min(1.44);
            let [ax, _, az, _] = cloth_before(self.cut, self.id, y, PI / 2., 0.);
            let front = cloth_before(self.cut, self.id, y, 0., 0.)[2] - az;
            let a = atan2(x / ax, (z - az) / front);
            let [cx, _, cz, _] = cloth_before(self.cut, self.id, y, a, 0.);
            let (out, own) = ((x * x + (z - az) * (z - az)).sqrt(), (cx * cx + (cz - az) * (cz - az)).sqrt());
            out - own
        }
        /// How far it is out of the sleeve of a side.
        fn sleeve(&self, side: usize, p: Point) -> f64 {
            let (a, b) = (rig::REST[arm(side, rig::UPPER)], rig::REST[arm(side, rig::FORE)]);
            let along_arm = rig::sub(b, a);
            let t = (rig::dot(rig::sub(p, a), along_arm) / rig::dot(along_arm, along_arm)).clamp(0., 1.);
            let radius = mix(0.050, 0.053, ease(t * 0.53 / 0.12)) - 0.0055 * ease((t * 0.53 - 0.12) / 0.18);
            rig::length(rig::sub(p, rig::mix(a, b, t))) - radius * self.cut.room()
        }
        /// How far it is out of both, with the angle between them filled.
        fn both(&self, side: usize, steep: f64, p: Point) -> f64 {
            const FILL: f64 = 0.058;
            let (t, s) = (self.trunk(p) / steep, self.sleeve(side, p));
            let near = (FILL - (t - s).abs()).max(0.) / FILL;
            t.min(s) - near * near * FILL / 4.
        }
        /// The top of the trunk slopes, and its surface is nearer than it is
        /// across.
        fn steep(&self, p: Point) -> f64 {
            const E: f64 = 1e-3;
            let up = (self.trunk([p[0], p[1] + E, p[2]]) - self.trunk([p[0], p[1] - E, p[2]])) / (2. * E);
            (1. + up * up).sqrt()
        }
        /// Lays a point of the trunk, or of the sleeve of a side, on the shoulder.
        fn join(&self, p: Point, sleeve: Option<usize>) -> Join {
            let side = sleeve.unwrap_or(usize::from(p[0] < 0.));
            let own = if sleeve.is_some() { 1. } else { 0. };
            // Under the arm the two go apart again.
            let high = ease((p[1] - 1.265) / 0.055);
            let none = Join { at: p, part: own, side, face: [0.; 3], share: 0. };
            if high == 0. || p[0].abs() < 0.05 {
                return none;
            }
            let steep = self.steep(p);
            let deep = if sleeve.is_some() { self.trunk(p) / steep } else { self.sleeve(side, p) };
            // Far within the other it is never seen.
            let share = high * ease((deep + 0.045) / 0.020);
            let mut at = p;
            let mut face = [0.; 3];
            for _ in 0..4 {
                const E: f64 = 1e-3;
                let d = self.both(side, steep, at);
                face = rig::unit(std::array::from_fn(|i| {
                    let (mut a, mut b) = (at, at);
                    a[i] += E;
                    b[i] -= E;
                    self.both(side, steep, a) - self.both(side, steep, b)
                }));
                at = rig::sub(at, rig::scale(face, d.clamp(-0.02, 0.02) * 0.9));
            }
            let at = rig::mix(p, at, share);
            let part = mix(own, ease(self.trunk(at) / steep / 0.042), high);
            Join { at, part, side, face, share }
        }
    }
    impl Band {
        fn lay_before(&self, parts: &mut Figure, line: &[[f64; 2]], room: f64) {
            let Self { color, w, lift, k } = *self;
            let rows = (line.len() - 1) * 6 + 1;
            let at = |t: f64| {
                let [a, y] = along(line, t);
                outside(room, a.to_radians(), y)
            };
            let cut = Cut { ease: room, ..PLAIN };
            let hole = Before { cut: &cut, id: 0. };
            // Across it: how far to the side, how high and how bright. It is flat with
            // a bound edge, so the corners are there twice for the light to break on.
            const ACROSS: [[f64; 3]; 11] = [[-1., -0.020, 0.4], [-1., 0.0045, 0.75], [-1., 0.0045, 0.90], [-0.80, 0.0062, 0.94], [-0.76, 0.0052, 0.62], [0., 0.0064, 1.04], [0.76, 0.0052, 0.62], [0.80, 0.0062, 0.94], [1., 0.0045, 0.90], [1., 0.0045, 0.75], [1., -0.020, 0.4]];
            let mut joins = Vec::with_capacity(rows * ACROSS.len());
            let mut strip = parts.surface(color, rows, ACROSS.len(), false, |r, n| {
                let t = r as f64 / 6.;
                let (p, out) = at(t);
                // Lifted with the cloth where the sleeve fills out the shoulder.
                let join = hole.join(p, None);
                joins.push(join);
                let p = join.at;
                let (ahead, behind) = (at((t + 0.1).min(line.len() as f64 - 1.)).0, at((t - 0.1).max(0.)).0);
                let side = rig::unit(rig::cross(rig::sub(ahead, behind), out));
                let [x, up, shade] = ACROSS[n];
                // Padding gives way under a strap and stands up beside it.
                let beside = rig::add(p, rig::scale(side, x * w * 0.5));
                let (on, out) = if join.share > 0. { (beside, out) } else { onto(room, beside, out) };
                let q = rig::add(on, rig::scale(out, up + lift + 0.07 * (room - 1.02)));
                // Its ends go down into the cloth as its sides do.
                let q = if r == 0 || r == rows - 1 { rig::add(q, rig::scale(out, -0.020 - lift)) } else { q };
                [q[0], q[1], q[2], k * shade]
            });
            for (i, join) in joins.iter().enumerate().filter(|(_, j)| j.share > 0.) {
                strip.grip(i, join.grip());
            }
        }
    }
    /// 모든 윗옷과, 가방 아래에 있는 것으로 치는 옷.
    fn cuts() -> Vec<(Cut, f64)> {
        (0..TOPS).map(|i| (cut(i), i as f64)).chain(ROOMS.map(|ease| (Cut { ease, ..PLAIN }, 0.))).collect()
    }
    #[test]
    fn cloth_is_the_same_by_level_and_bearing() {
        for (n, (c, id)) in cuts().iter().enumerate() {
            // 밑단에서 목 위까지, 주름의 몫이 0이 되는 높이도 넣는다.
            let heights = (0..=240).map(|i| 0.52 + f64::from(i) * 0.004).chain([0.90, 1.10, 1.30, 1.36, YOKE, c.hem, c.hem + c.band]);
            for y in heights {
                let level = Level::new(c, *id, y);
                let turns = (-40..=80).map(|i| f64::from(i) * 0.0797).chain([0., -0., PI / 2., PI, TAU]);
                for (a, out) in turns.flat_map(|a| [(a, 0.), (a, -0.030)]) {
                    let new = level.at(&Bearing::new(c, *id, a), out);
                    assert_eq!(new.map(f64::to_bits), cloth_before(c, *id, y, a, out).map(f64::to_bits), "{n}: {y} {a} {out}");
                }
            }
        }
    }
    #[test]
    fn sleeves_are_set_in_as_before() {
        let mut laid = 0;
        for (n, (c, id)) in cuts().iter().enumerate() {
            let (new, old) = (Armhole::new(c, *id), Before { cut: c, id: *id });
            let mut check = |p: Point, sleeve: Option<usize>| {
                let bits = |j: Join| (j.at.map(f64::to_bits), j.part.to_bits(), j.side, j.face.map(f64::to_bits), j.share.to_bits());
                let join = new.join(p, sleeve);
                laid += usize::from(join.share > 0.);
                assert_eq!(bits(join), bits(old.join(p, sleeve)), "{n}: {p:?} {sleeve:?}");
            };
            for (r, k) in (0..=26).flat_map(|r| (0..36).map(move |k| (r, k))) {
                let (h, a) = (f64::from(r) / 26., TAU * f64::from(k) / 36.);
                let [x, y, z, _] = cloth(c, *id, mix(1.24, 1.47, h), a, 0.);
                check([x, y, z], None);
                for side in 0..2 {
                    let (mid, across) = arm_line(side, mix(-0.09, 0.30, h));
                    let round = rig::add(rig::scale(across, 0.05 * sin(a)), [0., 0., 0.052 * cos(a)]);
                    check(rig::add(mid, round), Some(side));
                }
            }
        }
        assert!(laid > 1000, "{laid}");
    }
    #[test]
    fn bands_lie_as_before() {
        // 어깨를 넘는 끈, 갈비 아래의 좁은 띠, 두 점짜리 버클.
        let lines: [&[[f64; 2]]; 3] = [
            &[[168., 1.285], [152., 1.345], [122., 1.385], [90., 1.406], [58., 1.385], [41., 1.330], [37., 1.250], [42., 1.170]],
            &[[40., 1.205], [45., 1.150], [58., 1.108], [80., 1.070], [110., 1.036], [140., 1.012], [163., 1.000]],
            &[[42.4, 1.176], [44.6, 1.158]],
        ];
        for (room, line, s) in ROOMS.iter().flat_map(|r| lines.iter().flat_map(move |l| [(*r, *l, 1f64), (*r, *l, -1f64)])) {
            let line: Vec<_> = line.iter().map(|[a, y]| [s * *a, *y]).collect();
            let band = Band { color: 0x2b2b2e, w: 0.056, lift: 0.0045, k: 0.9 };
            let [new, old] = [Band::lay, Band::lay_before].map(|lay| {
                let mut parts = Figure::default();
                parts.next(Zone::Bag, Grip::Trunk);
                lay(&band, &mut parts, &line, room);
                parts.build()
            });
            let bits = |g: &Geometry| -> Vec<u8> {
                let points = g.vertices.iter().flat_map(|v| bytemuck::bytes_of(v).to_vec());
                points.chain(g.extra.iter().flat_map(|e| e.bytes().to_vec())).collect()
            };
            assert!(new.indices == old.indices && bits(&new) == bits(&old), "{room} {line:?}");
        }
    }
}

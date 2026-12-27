//! Where hands lie on the thighs and on a bag on the lap. The heights are
//! measured once on the clothes themselves, so that no hand hovers over a
//! pair of slacks or sinks into a padded coat.
use super::act::{FLESH, SEAT};
use super::hand::{self, Fingers};
use super::look::Look;
use super::rig::{Build, FOOT, Foot, HAND, Hold, REST, SHIN, Skeleton, Stance, THIGH, Turn, V3, add, arm, dot, drape, leg, scale, sub, unit};
use super::wardrobe::{BACKPACKS, BARE, BOTTOMS, PADDED, Piece, TOPS, drapes, hands};
use crate::geom::{ExtraData, Geometry};
use rayon::prelude::*;
use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::{LazyLock, OnceLock};

/// How far a hand presses into what it lies on.
const PRESS: f64 = 0.009;

/// Which piece a bag on the lap is, how it is turned, and the point of it on
/// the resting figure, `from`, that comes to `to` over the thighs.
pub struct Lying {
    pub piece: usize,
    pub from: V3,
    pub to: V3,
    pub turn: Turn,
}
impl Lying {
    /// `bag` without the padding of a coat, on the lap of somebody whose hips
    /// are at `hips` in `clothes`. `flat` is out of the way of a phone.
    pub fn new(bag: usize, hips: V3, height: f64, flat: bool, clothes: &[Piece]) -> Self {
        let pack = bag < BACKPACKS;
        if flat && pack {
            // Flat on the thighs a soft bag settles a little.
            let turn = Turn(Turn::x(FRAC_PI_2).0.map(|r| std::array::from_fn(|k| r[k] * [1.04, 0.92, 0.80][k])));
            return Self { piece: BARE + bag, from: [0., 0.985, -0.128], to: [0., hips[1] + 0.090 * height, 0.085 * height], turn };
        }
        let to = [0., hips[1] + under(bag, clothes) * height, 0.215 * height];
        if pack {
            Self { piece: BARE + bag, from: [0., 0.985, -0.21], to, turn: Turn::x(-0.22).after(&Turn::y(PI)) }
        } else {
            // The shopper is as wide as the lap, the small bag is not made in the middle.
            Self { piece: BARE + bag, from: [if bag == BACKPACKS { -0.105 } else { 0. }, 0.865, 0.17], to, turn: Turn::x(0.10) }
        }
    }
    /// A small bag on its back over both thighs, as steep as they are from
    /// the hips to where the knees really came out.
    pub fn over(bag: usize, k: &Skeleton, b: &Build, clothes: &[Piece]) -> Self {
        let [hip, knee] = [THIGH, SHIN].map(|j| scale(add(k.at[leg(0, j)], k.at[leg(1, j)]), 0.5));
        let fall = ((hip[1] - knee[1]) / (knee[2] - hip[2]).max(0.1)).clamp(-0.4, 0.6).atan();
        let ahead = 0.205 * b.height;
        let thick = resting(clothes) * b.girth * b.height / fall.cos();
        let on = hip[1] - (ahead - hip[2]) * fall.tan() + thick;
        Self { piece: BARE + bag, from: [-0.105, 0.947, 0.134], to: [0., on, ahead], turn: Turn::x(fall - FRAC_PI_2) }
    }
    pub fn origin(&self) -> V3 {
        sub(self.to, self.turn.apply(self.from))
    }
}

/// Whether the bag on the lap lies flat: a backpack out of the way of a phone,
/// and a small bag that neither hand holds up.
pub fn lies(bag: usize, fingers: Fingers) -> bool {
    match fingers {
        Fingers::Typing => bag % PADDED <= BACKPACKS,
        Fingers::Watching | Fingers::StrapWatching => bag % PADDED < BACKPACKS,
        _ => false,
    }
}

/// Whether the strap of the small bag on the lap is still over the shoulder. How many leave it there
/// is a guess after a few photographs.
pub fn slung(l: &Look, fingers: Fingers) -> bool {
    l.bag.is_some_and(|b| b % PADDED == BACKPACKS && !lies(b, fingers)) && (l.phase * 41.9) % 1. < 0.5
}

/// How high over the hips a bag stands on the lap. A backpack leans on the
/// belly; a small bag lies on whatever covers the thighs.
fn under(bag: usize, clothes: &[Piece]) -> f64 {
    if bag < BACKPACKS || clothes.is_empty() {
        return 0.085;
    }
    resting(clothes) - SINKS
}
/// How thick the clothes are over the thigh where a small bag comes to lie.
fn resting(clothes: &[Piece]) -> f64 {
    let high = covered(clothes);
    let part = |f: f64| (f / REACH * (ALONG - 1) as f64) as usize;
    let under = &high[part(0.42)..=part(0.64)];
    under.iter().sum::<f64>() / under.len() as f64
}
/// The thighs fall away towards the knees, and a small bag settles between them.
const SINKS: f64 = 0.040;

/// A surface to put hands on.
struct Ground(Vec<[V3; 3]>);
impl Ground {
    fn of(g: &Geometry, points: &[V3]) -> Self {
        Self(g.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| points[i as usize])).collect())
    }
    /// Its height over `p` towards `up`, if that is less than `most`.
    fn height(&self, p: V3, up: V3, most: f64) -> Option<f64> {
        let (from, down) = (add(p, scale(up, most)), scale(up, -1.));
        self.0.iter().filter_map(|t| super::portrait::meet(from, down, t)).reduce(f64::min).map(|d| most - d)
    }
}

/// How thick a hand is under the axis of the wrist, along its length.
const STEPS: usize = 9;
const LONG: f64 = 0.155;
static UNDER: LazyLock<[f64; STEPS]> = LazyLock::new(|| {
    let g = hands(true, Fingers::Resting).whole();
    let [along, across, back] = hand::axes(0);
    let mut under = [f64::MIN; STEPS];
    for v in g.vertices.iter().filter(|v| v.position[0] > 0.) {
        let d = sub(v.position.map(f64::from), REST[arm(0, HAND)]);
        let i = (dot(d, along) / LONG * (STEPS - 1) as f64).round();
        if (0. ..STEPS as f64).contains(&i) && dot(d, across).abs() < 0.032 {
            under[i as usize] = under[i as usize].max(-dot(d, back));
        }
    }
    under
});
/// Lays a hand on something whose height is known at `STEPS` places from the
/// wrist to the finger tips. Returns the height of the wrist and how much
/// the hand points up.
fn lay(ground: [f64; STEPS], size: f64) -> (f64, f64) {
    let far = |i: usize| i as f64 / (STEPS - 1) as f64 * LONG * size;
    let needed: [f64; STEPS] = std::array::from_fn(|i| ground[i] + UNDER[i] * size);
    // It touches with the ball of the thumb and near the tips.
    let slope = ((needed[STEPS - 2] - needed[2]) / (far(STEPS - 2) - far(2))).clamp(-0.55, 0.35);
    let wrist = (1..STEPS).map(|i| needed[i] - slope * far(i)).fold(f64::MIN, f64::max);
    (wrist - PRESS, slope)
}

/// Heights of the clothes over a thigh, from the hip to beyond the knee.
const ALONG: usize = 24;
const REACH: f64 = 1.2;
/// `lies` is of a long coat over trousers.
fn thigh(piece: Piece, lies: bool) -> &'static [f64; ALONG] {
    static MADE: [OnceLock<[f64; ALONG]>; 2 * TOPS + BOTTOMS] = [const { OnceLock::new() }; 2 * TOPS + BOTTOMS];
    let slot = match piece {
        Piece::Top(i) if lies => TOPS + BOTTOMS + i,
        Piece::Top(i) => i,
        Piece::Bottom(i) => TOPS + i,
        _ => unreachable!("{piece:?} does not cover a thigh"),
    };
    MADE[slot].get_or_init(|| {
        let b = Build::PLAIN;
        let hip = SEAT + FLESH;
        let ankle = REST[leg(0, FOOT)][1];
        let [thigh, shin] = b.shanks();
        let ahead = (thigh * thigh - (hip - shin - ankle).powi(2)).sqrt() - 0.01;
        let back = Hold::Hang { swing: -0.7, out: 0.2, bend: 0. };
        let foot = |s: f64| Foot { at: [s * 0.10, ankle, ahead], yaw: s * 0.1, pitch: 0., toes: 0. };
        let s = Stance {
            hips: [0., hip, 0.],
            pelvis: [-0.16, 0., 0.],
            trunk: [0.22, 0., 0.],
            head: [0.; 3],
            feet: [foot(1.), foot(-1.)],
            knees: [0.08; 2],
            hands: [back; 2],
            fingers: Fingers::Loose,
            shrug: 0.,
            load: None,
        };
        let k = Skeleton::new(&b, &s);
        let g = piece.whole();
        let ground = Ground::of(&g, &worn(&g, &k, &b, lies));
        let [from, to] = [THIGH, SHIN].map(|j| k.at[leg(0, j)]);
        let along = sub(to, from);
        let up = upright(along);
        let mut out = [0f64; ALONG];
        for (i, high) in out.iter_mut().enumerate() {
            let on = add(from, scale(along, i as f64 / (ALONG - 1) as f64 * REACH));
            let at = [-0.045, -0.022, 0., 0.022].map(|x| add(on, [x, 0., 0.]));
            let found = at.iter().filter_map(|p| ground.height(*p, up, 0.19));
            *high = found.fold(0.045, f64::max);
        }
        out
    })
}
fn worn(g: &Geometry, k: &Skeleton, b: &Build, lies: bool) -> Vec<V3> {
    // How upright each thigh is.
    let up = [0, 1].map(|s| sub(k.carry(b, leg(s, THIGH), [0., 1., 0.]), k.carry(b, leg(s, THIGH), [0.; 3]))[1]);
    let [ExtraData::F32(bones), ExtraData::F32(shares)] = [&g.extra[0].data, &g.extra[1].data] else { unreachable!("a piece has bones") };
    let place = |((v, bones), shares): ((&crate::geom::Vertex, &[f32]), &[f32])| {
        let p = v.position.map(f64::from);
        let p = if lies { drape(p, up[usize::from(p[0] <= 0.)], 0.) } else { p };
        let parts = bones.iter().zip(shares).filter(|(_, w)| **w > 0.);
        parts.fold([0.; 3], |at, (bone, w)| add(at, scale(k.carry(b, *bone as usize, p), f64::from(*w))))
    };
    g.vertices.iter().zip(bones.chunks_exact(4)).zip(shares.chunks_exact(3)).map(place).collect()
}
/// Square to a direction, as much upwards as can be.
fn upright(along: V3) -> V3 {
    unit(sub([0., 1., 0.], scale(along, along[1] / dot(along, along))))
}

/// Heights of the higher of a top and a bottom over a thigh.
fn covered(pieces: &[Piece]) -> [f64; ALONG] {
    let of = |want: fn(&Piece) -> Option<usize>| pieces.iter().find_map(want).unwrap_or(0);
    let top = of(|p| if let Piece::Top(i) = p { Some(*i) } else { None });
    let bottom = of(|p| if let Piece::Bottom(i) = p { Some(*i) } else { None });
    let worn = [thigh(Piece::Top(top), drapes(pieces)), thigh(Piece::Bottom(bottom), false)];
    std::array::from_fn(|i| worn[0][i].max(worn[1][i]))
}

/// The hand of a side on its own thigh, from the hip at `from` to the knee at
/// `to`. `far` is where on it the wrist is, `inward` how much it is turned.
pub fn on_thigh(pieces: &[Piece], height: f64, side: usize, [from, to]: [V3; 2], far: f64, inward: f64) -> (V3, Turn) {
    let heights = covered(pieces);
    let along = sub(to, from);
    let long = dot(along, along).sqrt();
    let height_at = |f: f64| {
        let at = (f / REACH * (ALONG - 1) as f64).clamp(0., ALONG as f64 - 1.001);
        let (i, t) = (at as usize, at.fract());
        (heights[i] * (1. - t) + heights[i + 1] * t) * height
    };
    // Out from under the belly of a thick coat.
    let far = (0..8).map(|i| far + 0.03 * i as f64).find(|f| height_at(*f) < 0.125 * height).unwrap_or(far + 0.21);
    let step = LONG * height / (STEPS - 1) as f64 / long;
    let (up, dir) = (upright(along), unit(along));
    let (wrist, slope) = lay(std::array::from_fn(|i| height_at(far + i as f64 * step)), height);
    let s = if side == 0 { -1. } else { 1. };
    let points = add(add(dir, scale(up, slope)), [s * inward, 0., 0.]);
    let normal = sub(up, scale(dir, slope));
    (add(add(from, scale(along, far)), scale(up, wrist)), hand::laid(side, points, normal))
}

/// The hand of a side on the bag on the lap: round the foot of a backpack
/// from both sides, side by side on top of a small bag.
pub fn on_bag(bag: usize, side: usize, height: f64, clothes: &[Piece]) -> (V3, Turn) {
    static MADE: [[OnceLock<(V3, Turn)>; 2]; PADDED] = [const { [const { OnceLock::new() }; 2] }; PADDED];
    let pack = bag < BACKPACKS;
    let (at, turn) = *MADE[bag][side].get_or_init(|| {
        let lying = Lying::new(bag, [0.; 3], 1., false, &[]);
        let g = Piece::Bag(lying.piece).whole();
        let o = lying.origin();
        let points: Vec<V3> = g.vertices.iter().map(|v| add(o, lying.turn.apply(v.position.map(f64::from)))).collect();
        let ground = Ground::of(&g, &points);
        let s = if side == 0 { 1. } else { -1. };
        // Along the forearms, as far as the wrists can.
        let (start, to, up) = if pack {
            (add(lying.to, [s * 0.10, 0.06, -0.02]), unit([-s * 0.1, -0.1, 1.]), unit([s, 0., 0.2]))
        } else {
            (add(lying.to, [s * 0.10, 0., -0.09 + 0.012 * s]), unit([-s * 0.65, 0., 1.]), [0., 1., 0.])
        };
        // From above the bag, or one finds the inside of its far wall.
        let most = if pack { 0.16 } else { 0.32 };
        let mut last = 0.;
        let heights = std::array::from_fn(|i| {
            let on = add(start, scale(to, i as f64 / (STEPS - 1) as f64 * LONG));
            last = ground.height(on, up, most).unwrap_or(last);
            last
        });
        let (wrist, slope) = lay(heights, 1.);
        let turn = hand::laid(side, add(to, scale(up, slope)), sub(up, scale(to, slope)));
        (sub(add(start, scale(up, wrist)), lying.to), turn)
    });
    // From the point of the bag that `Lying` puts over the hips.
    (add([0., under(bag, clothes) * height, 0.215 * height], at), turn)
}
/// Measures everything ahead of time, for a worker thread.
pub fn prepare() {
    let clothes: Vec<_> = (0..TOPS).map(Piece::Top).chain((0..BOTTOMS).map(Piece::Bottom)).collect();
    clothes.into_par_iter().for_each(|p| {
        thigh(p, false);
        if drapes(&[p]) {
            thigh(p, true);
        }
    });
    (0..2 * PADDED).into_par_iter().for_each(|i| {
        on_bag(i / 2, i % 2, 1., &[]);
    });
}

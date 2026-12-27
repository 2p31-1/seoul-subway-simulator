//! What people do with their bodies when they are not walking: sit, stand,
//! wait, read a phone, doze.
use super::gait::{Walk, heel, step_length};
use super::hand::{self, Fingers};
use super::laps;
use super::load;
use super::look::{Habit, Look};
use super::wardrobe::{KNIT, PADDED, Piece, is_pack};
use super::rig::{Build, Carried, FOOT, FORE, Foot, HAND, Hold, REST, SHIN, Skeleton, Stance, THIGH, UPPER, V3, add, arm, ease, leg, length, mix, scale, sub, unit};
use seoul_math::sin;
use std::f64::consts::PI;

/// The surface of a seat over the floor, pressed down.
pub const SEAT: f64 = 0.440;
/// From the axis of the hips to what they sit on.
pub const FLESH: f64 = 0.086;

/// A phone before somebody whose shoulders are at `from`, its glass to the
/// eyes. `low` is how much further down it is than usual, `off` how far to
/// the left of the middle.
fn reading(b: &Build, from: V3, low: f64, off: f64, both: bool, apart: f64) -> [Hold; 2] {
    let h = b.height;
    let at = add(from, [off * h, (-0.215 - low) * h, (0.325 + 0.3 * low) * h]);
    // Not quite to the eyes, a phone stands a little steeper.
    let face = unit(sub(add(from, [0., 0.200 * h, 0.105 * h - 0.16 * h]), at));
    let up = unit(sub([0., 1., 0.], scale(face, face[1])));
    let hold = |side: usize| {
        let (at, turn) = hand::holding(side, h, at, up, face);
        let s = if side == 0 { 1. } else { -1. };
        Hold::Set { at, elbow: [s * apart, -1., -0.35], turn }
    };
    [if both { hold(0) } else { Hold::Hang { swing: 0.02, out: 0.02, bend: 0.2 } }, hold(1)]
}
/// From -1 to 1, another for each `n`: what sets people apart in how they
/// carry themselves.
fn own(l: &Look, n: f64) -> f64 {
    ((l.phase * (7.31 + 4.17 * n) + 0.37 * n) % 1.) * 2. - 1.
}

/// Shoulders hang lower than those of the resting figure, on some more than
/// on others. By eye from people in photographs.
fn slope(l: &Look) -> f64 {
    -0.028 - 0.008 * own(l, 8.)
}

fn dot2([a, b]: [f64; 2]) -> f64 {
    a * a + b * b
}

/// Small movements that never repeat for long. `n` picks one of them.
fn drift(t: f64, phase: f64, n: f64) -> f64 {
    let p = phase * 2. * PI + n * 1.7;
    0.5 * sin(t * 0.61 + p) + 0.3 * sin(t * 1.13 + 2.3 * p) + 0.2 * sin(t * 0.27 + 0.7 * p)
}

/// How far the elbows point outwards on a seat, where there are others on
/// both sides.
const CLOSE: f64 = 0.1;

/// What somebody does with the legs on a seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Legs {
    Apart,
    /// One ankle before the other.
    Ankles,
    /// One knee over the other.
    Knees,
}
impl Legs {
    fn of(l: &Look, lap: bool) -> Self {
        // A skirt and the hem of a long coat do not go with it, nor does
        // something on the lap.
        let tied = l.pieces.iter().any(|p| matches!(p, Piece::Bottom(4)));
        if l.load.is_some() {
            return Self::Apart;
        }
        let free = !lap && !tied && !l.senior && l.hem > 0.80;
        match (l.phase * 23.7) % 1. {
            v if v < 0.26 && free => Self::Knees,
            v if v < 0.44 && !tied => Self::Ankles,
            _ => Self::Apart,
        }
    }
}

/// On a bench. The origin is on the floor below the hips, +Z to the aisle.
pub fn seated(l: &Look, t: f64, lap: bool) -> Stance {
    let b = &l.build;
    let h = b.height;
    let hip = SEAT + FLESH * (0.4 + 0.6 * b.girth);
    let q = l.phase;
    // Hardly anybody has the feet side by side: one is further out and the
    // other below the seat, often on its ball.
    let [thigh, shin] = b.shanks();
    let narrow = l.pieces.iter().any(|p| matches!(p, Piece::Bottom(4)));
    let (middle, gap) = (0.035 * own(l, 7.) - 0.005, own(l, 8.));
    let gap = gap.signum() * gap.abs().sqrt() * if narrow { 0.035 } else { 0.085 };
    let legs = Legs::of(l, lap);
    // The leg that lies over the other.
    let over = usize::from((q * 29.3) % 1. < 0.6);
    let mut feet = [0, 1].map(|side| {
        let s = if side == 0 { 1. } else { -1. };
        let tuck = middle + s * gap;
        let ankle = REST[leg(0, FOOT)][1] * h;
        let forward = (thigh * thigh - (hip - shin - ankle).powi(2)).max(0.01).sqrt() + tuck * h;
        let room = load::between(l);
        let apart = room.map_or(0., |r| r + 0.075).max((0.092 + if narrow { 0. } else { 0.022 * ((q * 3.7) % 1.) + 0.008 * own(l, 9. + side as f64) }) * h);
        let flat = Foot { at: [s * apart, ankle, forward], yaw: s * (0.16 + 0.11 * own(l, 5.1)) + 0.09 * own(l, 11. + side as f64), pitch: 0., toes: 0. };
        // An ankle bends only so far.
        heel(b, &flat, (-tuck - 0.055).max(0.) * 7.)
    });
    let mut knees = [0.02 + 0.05 * ((q * 3.7) % 1.) + load::between(l).map_or(0., |r| 1.6 * r); 2];
    let s = if over == 0 { 1. } else { -1. };
    let ankle = REST[leg(0, FOOT)][1] * h;
    match legs {
        Legs::Apart => {}
        Legs::Ankles => {
            // Both rest on the outer edge of the sole, a little out.
            let out = thigh + (0.02 + 0.03 * own(l, 7.).abs()) * h;
            feet[1 - over] = Foot { at: [s * 0.050 * h, ankle, out], yaw: -s * 0.12, pitch: 0., toes: 0. };
            feet[over] = Foot { at: [-s * 0.050 * h, ankle + 0.012 * h, out + 0.066 * h], yaw: s * 0.10, pitch: -0.10, toes: 0. };
            knees = [0.20; 2];
        }
        Legs::Knees => {
            // The lower knee is under the upper thigh.
            feet[1 - over] = Foot { at: [-s * 0.050 * h, ankle, thigh - 0.01 * h], yaw: -s * 0.10, pitch: 0., toes: 0. };
            feet[over] = Foot { at: [-s * 0.105 * h, ankle + 0.185 * h, thigh + 0.135 * h], yaw: -s * 0.16, pitch: 0.16 + 0.05 * drift(t * 0.8, q, 9.), toes: 0. };
            knees[over] = -0.30;
            knees[1 - over] = 0.05;
        }
    }
    let breath = sin(t * 1.5 + q * 9.) * 0.006;
    let sway = 0.012 * drift(t * 1.4, q, 1.);
    let mut out = Stance {
        hips: [0., hip, 0.],
        pelvis: [-0.16, 0., 0.],
        trunk: [0.17 + 0.10 * ((q * 11.) % 1.) + breath, 0.05 * drift(t * 0.3, q, 2.) + 0.05 * own(l, 1.), sway + 0.055 * own(l, 2.)],
        head: [0.02 + 0.10 * own(l, 3.), 0.30 * own(l, 4.) + 0.16 * drift(t * 0.21, q, 3.), 0.06 * own(l, 5.) + 0.02 * drift(t * 0.4, q, 4.)],
        feet,
        knees,
        hands: [Hold::Hang { swing: 0.3, out: 0., bend: 1. }; 2],
        fingers: Fingers::Loose,
        shrug: slope(l),
        load: None,
    };
    load::seated(&mut out, l);
    // The thighs, for hands to lie on.
    let thighs = Skeleton::new(b, &out);
    let chest = [0., hip + (REST[arm(0, 1)][1] - REST[leg(0, 0)][1]) * h, -0.02 * h];
    let pack = l.bag.is_some_and(is_pack);
    // Hands on the thighs, or around the bag on the lap.
    let resting = |s: f64| {
        let side = usize::from(s < 0.);
        // One hand looks after the case.
        if !lap && (side == 1 || l.habit == Habit::Watching) && let Some(hold) = load::on_top(l, side) {
            return hold;
        }
        let (at, turn) = match l.bag {
            Some(bag) if lap => {
                let (at, turn) = laps::on_bag(bag % PADDED, side, h, &l.pieces);
                (add(out.hips, at), turn)
            }
            _ => {
                // Both on the thigh that is on top.
                let (under, far) = if legs == Legs::Knees { (over, if side == over { 0.40 } else { 0.62 }) } else { (side, 0.42 + 0.12 * ((q * 9. + 0.4 * side as f64) % 1.)) };
                let ends = [THIGH, SHIN].map(|k| thighs.at[leg(under, k)]);
                laps::on_thigh(&l.pieces, h, side, ends, far, 0.16 + 0.22 * ((q * 5.) % 1.))
            }
        };
        Hold::Set { at, elbow: [s * CLOSE, -0.8, -0.7], turn }
    };
    // One hand on the other between the thighs, the left one on top.
    let clasped = || [0, 1].map(|side| {
        let s = if side == 0 { 1. } else { -1. };
        let ends = [THIGH, SHIN].map(|k| thighs.at[leg(side, k)]);
        let (at, turn) = laps::on_thigh(&l.pieces, h, side, ends, 0.36 + 0.07 * ((q * 9.) % 1.), 0.72);
        let over = if side == 0 { [-0.022 * h, 0.021 * h, 0.012 * h] } else { [0.012 * h, 0., 0.] };
        Hold::Set { at: add(at, over), elbow: [s * CLOSE, -0.8, -0.7], turn }
    });
    let clasps = !lap && l.load.is_none() && legs != Legs::Knees && (q * 27.7) % 1. < 0.55;
    match l.habit {
        Habit::Typing | Habit::Watching => {
            let both = l.habit == Habit::Typing;
            // Some hold it up before them, others bow over it.
            let bow = own(l, 3.);
            let low = if lap { -0.150 + 0.030 * bow } else { 0.010 + 0.060 * bow } - if legs == Legs::Knees { 0.045 } else { 0. };
            let both = both || lap && pack;
            let off = 0.035 * own(l, 4.) - if both { 0. } else { 0.045 };
            out.hands = reading(b, chest, low, off, both, CLOSE);
            out.fingers = if both { Fingers::Typing } else { Fingers::Watching };
            if !both {
                out.hands[0] = resting(1.);
            }
            out.head = [0.38 + 0.13 * bow + 0.03 * drift(t * 0.5, q, 5.), 1.6 * off + 0.05 * own(l, 5.) + 0.04 * drift(t * 0.3, q, 3.), 0.09 * own(l, 6.)];
            out.trunk[0] += 0.07 + 0.05 * bow;
        }
        Habit::Idle => {
            out.hands = if clasps { clasped() } else { [resting(1.), resting(-1.)] };
            out.fingers = Fingers::Resting;
            if !lap && folds(l) {
                fold(&mut out, l);
            }
        }
        Habit::Dozing => {
            out.hands = if clasps { clasped() } else { [resting(1.), resting(-1.)] };
            out.fingers = Fingers::Resting;
            // The head sinks slowly and starts up again.
            let cycle = (t * 0.055 + q * 5.) % 1.;
            let sink = ease(cycle / 0.8) * (1. - ease((cycle - 0.93) / 0.04));
            out.head = [0.22 + 0.36 * sink, 0.10 * (q - 0.5), 0.26 * (((q * 13.) % 1.) - 0.5) * (0.4 + sink)];
            out.trunk[0] += 0.05 * sink;
            if !lap && folds(l) {
                fold(&mut out, l);
            }
        }
    }
    out
}

/// Whether somebody with nothing to hold folds the arms.
fn folds(l: &Look) -> bool {
    l.load.is_none() && (l.phase * 19.1) % 1. < 0.4
}
/// The arms over each other before the chest, the left one on top, each hand
/// at the crook of the other arm.
fn fold(s: &mut Stance, l: &Look) {
    let h = l.build.height;
    let k = Skeleton::new(&l.build, s);
    let chest = k.at[super::rig::CHEST];
    let deep = 0.105 + 0.055 * (l.build.girth - 1.).max(0.);
    s.hands = [0, 1].map(|side| {
        let out = if side == 0 { 1. } else { -1. };
        // The right hand goes under the left arm.
        let front = if side == 0 { 0.034 } else { 0. };
        let at = [chest[0] - out * 0.040 * h, chest[1] + (-0.048 + 0.014 * out) * h, chest[2] + (deep + front) * h];
        Hold::Set { at, elbow: [out * 0.55, -1., -0.1], turn: hand::laid(side, unit([-out, 0.10 + 0.10 * out, -0.28]), [-out * 0.28, 0.1, 1.]) }
    });
    s.fingers = Fingers::Loose;
}

/// Standing at a place, shifting from one leg to the other. `ride` is how
/// much a moving floor shakes, 0 on a platform.
pub fn standing(l: &Look, t: f64, ride: f64) -> Stance {
    let b = &l.build;
    let (h, q) = (b.height, l.phase);
    // Rest on one leg for a while, then on the other.
    let shift = {
        let v = sin(t * (0.19 + 0.08 * q) + q * 31.);
        ease(v * 1.6 + 0.5) * 2. - 1.
    } * 0.030;
    let apart = 0.088 + 0.045 * ((q * 3.1) % 1.) + 0.03 * ride;
    let ahead = 0.055 * (((q * 7.7) % 1.) - 0.5);
    let feet = [0, 1].map(|side| {
        let s = if side == 0 { 1. } else { -1. };
        Foot { at: [s * apart * h, REST[leg(0, FOOT)][1] * h, s * ahead * h], yaw: s * (0.10 + 0.20 * ((q * 5.3) % 1.)), pitch: 0., toes: 0. }
    });
    let shake = ride * 0.020 * (sin(t * 2.3 + q * 40.) + 0.6 * sin(t * 3.7 + q * 17.));
    let lean = shift / 0.030;
    // The weight is over the middle of the feet, which reach further forward
    // than back, and the leg that carries it is all but straight.
    let pack = l.bag.is_some_and(is_pack);
    let sideways = shift * h + 0.5 * shake;
    let forward = 0.016 * h;
    let leg_length = 0.9975 * b.shanks().iter().sum::<f64>();
    let high = feet.iter().enumerate().map(|(side, f)| {
        let s = if side == 0 { 1. } else { -1. };
        let off = [f.at[0] - sideways - s * REST[leg(0, THIGH)][0] * h, f.at[2] - forward];
        f.at[1] + (leg_length * leg_length - dot2(off)).sqrt()
    });
    // The pelvis tips a little, which takes one of the hips up.
    let hips = [sideways, high.fold(f64::MAX, f64::min) - 0.004 * lean.abs() * h, forward];
    let mut out = Stance {
        hips,
        pelvis: [0.02, 0.05 * drift(t * 0.2, q, 6.), 0.045 * lean],
        // Bowed a little against a load on the back.
        trunk: [if l.senior { 0.16 } else { 0.035 } + if pack { 0.055 } else { 0. } + 0.004 * sin(t * 1.5 + q * 9.), 0.06 * drift(t * 0.23, q, 2.), -0.050 * lean - 1.2 * shake],
        head: [0.02, 0.35 * drift(t * 0.17, q, 3.), 0.03 * drift(t * 0.3, q, 4.)],
        feet,
        knees: [0.12; 2],
        hands: [Hold::Hang { swing: 0.03, out: 0.03, bend: 0.18 }, Hold::Hang { swing: 0.05, out: 0.03, bend: 0.22 }],
        fingers: Fingers::Loose,
        shrug: slope(l),
        load: None,
    };
    let shoulders = [hips[0], hips[1] + (REST[arm(0, 1)][1] - REST[leg(0, 0)][1]) * h, hips[2] + 0.3 * out.trunk[0] * h];
    match l.habit {
        Habit::Typing | Habit::Watching => {
            let both = l.habit == Habit::Typing;
            let bow = own(l, 3.);
            let off = 0.03 * own(l, 4.) - if both { 0. } else { 0.045 };
            let arms = reading(b, shoulders, -0.045 + 0.055 * bow, off, both, 0.55);
            out.hands = if both { arms } else { [out.hands[0], arms[1]] };
            out.fingers = if both { Fingers::Typing } else { Fingers::Watching };
            out.head = [0.36 + 0.13 * bow + 0.03 * drift(t * 0.5, q, 5.), 1.6 * off + 0.05 * drift(t * 0.3, q, 3.), 0.07 * own(l, 6.)];
            out.trunk[0] += 0.03;
        }
        Habit::Idle | Habit::Dozing if q < 0.35 => {
            // One hand over the other wrist before the body.
            out.hands = [1., -1.].map(|s| Hold::Reach {
                at: [hips[0] + s * 0.045 * h, hips[1] - 0.005 * h, (0.195 - s * 0.016) * h + hips[2]],
                elbow: [s, -0.4, -0.7],
                twist: 0.25,
                bend: 0.45,
            });
        }
        // There are none on a pullover.
        Habit::Dozing if !l.pieces.contains(&Piece::Top(KNIT)) => {
            // Hands in the pockets of the coat.
            out.hands = [1., -1.].map(|s| Hold::Reach {
                at: [hips[0] + s * 0.116 * h, hips[1] + 0.112 * h, 0.078 * h + hips[2]],
                elbow: [s * 0.8, -0.3, -1.],
                twist: 0.1,
                bend: 0.30,
            });
            out.fingers = Fingers::Pockets;
        }
        Habit::Idle | Habit::Dozing => {}
    }
    load::standing(&mut out, l);
    out
}

/// Where somebody stands who holds a strap whose bar is `high` over the
/// floor: how far it is to their left and in front. Not everybody is tall
/// enough for a high one.
pub fn below(l: &Look, high: f64) -> Option<[f64; 2]> {
    let h = l.build.height;
    let up = high - 0.082 * h - REST[arm(0, UPPER)][1] * h;
    let bone = |a: usize, b: usize| length(sub(REST[arm(0, b)], REST[arm(0, a)]));
    let long = 0.965 * h * (bone(UPPER, FORE) + bone(FORE, HAND));
    let ahead = (long * long - up * up).max(0.).sqrt().min(0.37 * h);
    (ahead > 0.06).then_some([(REST[arm(0, UPPER)][0] * l.build.shoulders - 0.01) * h, ahead])
}
/// Standing with the left hand in a strap, whose bar is at `bar`.
pub fn strapped(l: &Look, t: f64, ride: f64, bar: V3) -> Stance {
    let mut out = standing(l, t, ride);
    let (at, turn) = hand::gripping(0, l.build.height, bar, [0.05, 1., 0.22], [1., 0., 0.]);
    out.hands[0] = Hold::Set { at, elbow: [0.45, -1., 0.], turn };
    out.fingers = match out.fingers {
        Fingers::Watching => Fingers::StrapWatching,
        Fingers::Carrying => Fingers::StrapCarrying,
        _ => Fingers::Strap,
    };
    // The other hand hangs when both were clasped or in the pockets.
    if out.fingers == Fingers::Strap {
        out.hands[1] = Hold::Hang { swing: 0.05, out: 0.03, bend: 0.22 };
        around(&mut out, l);
    }
    out
}
/// Whether somebody likes to hold on, and has the left hand free for it.
pub fn holds_on(l: &Look) -> bool {
    let tote = l.bag.is_some_and(|b| b % PADDED == PADDED - 1);
    let taken = l.load.is_some() && l.habit == Habit::Watching;
    !tote && !taken && l.habit != Habit::Typing && (l.phase * 17.3) % 1. < 0.8
}

/// Before a machine whose glass is half a metre away, pressing something on it
/// now and then.
pub fn pressing(l: &Look, t: f64) -> Stance {
    let mut out = standing(&Look { habit: Habit::Idle, load: None, ..l.clone() }, t, 0.);
    load::set_down(&mut out, l);
    let h = l.build.height;
    let q = ease(1.2 * sin(t * 1.1 + 40. * l.phase) + 0.8);
    let aim = [(-0.06 + 0.10 * drift(t * 1.3, l.phase, 1.)) * h, 1.30 * h + 0.04 * drift(t, l.phase, 2.), 0.36 * h];
    out.hands = [
        Hold::Hang { swing: 0.04, out: 0.03, bend: 0.25 },
        Hold::Reach { at: mix([-0.15 * h, 1.10 * h, 0.24 * h], aim, q), elbow: [-0.55, -1., -0.2], twist: 0.2, bend: 0. },
    ];
    out.trunk[0] += 0.03;
    out.head = [0.20 + 0.05 * drift(t * 0.5, l.phase, 5.), 0.06 * drift(t * 0.6, l.phase, 3.), 0.03];
    out
}
/// Before a map on a wall, looking from one place on it to another.
pub fn looking_up(l: &Look, t: f64) -> Stance {
    let mut out = standing(&Look { habit: Habit::Idle, ..l.clone() }, t, 0.);
    out.head = [-0.04 + 0.10 * drift(t * 0.5, l.phase, 5.), 0.34 * drift(t * 0.45, l.phase, 3.), 0.02];
    out
}

/// How far in front of the seat somebody stands who got up from it.
pub const RISE: f64 = 0.36;
/// Turned to a neighbour in talk, `to` 1 for the left and -1 for the right.
pub fn chatting(l: &Look, t: f64, lap: bool, to: f64) -> Stance {
    let mut out = seated(l, t, lap);
    // Now one nods, now the other.
    let nod = drift(t * 1.7, l.phase, 7.);
    out.trunk[1] = to * 0.16;
    out.head = [0.03 + 0.07 * nod, to * (0.62 + 0.10 * drift(t * 0.35, l.phase, 8.)), -to * 0.07 + 0.03 * nod];
    out
}

/// Getting up. The origin stays that of the seat.
pub fn rising(l: &Look, t: f64, q: f64) -> Stance {
    let mut to = standing(l, t, 0.);
    let ahead = [0., 0., RISE];
    to.hips = add(to.hips, ahead);
    to.feet.iter_mut().for_each(|f| f.at = add(f.at, ahead));
    for h in &mut to.hands {
        if let Hold::Reach { at, .. } | Hold::Set { at, .. } = h {
            *at = add(*at, ahead);
        }
    }
    if let Some(load) = &mut to.load {
        load.at = add(load.at, ahead);
    }
    let from = seated(l, t, l.bag.is_some());
    let mut out = blend(&from, &to, q);
    if let (Some(load), Some(a), Some(b)) = (&mut out.load, from.load, to.load) {
        load.at = load::round(a.at, b.at, q);
    }
    // The head goes forward before the hips leave the seat.
    let lean = sin(PI * ease(q * 1.1));
    out.trunk[0] += 0.42 * lean;
    out.pelvis[0] += 0.28 * lean;
    out.head[0] -= 0.25 * lean;
    out
}

/// Between two poses, for sitting down, standing up, setting out and
/// turning to face something.
pub fn blend(a: &Stance, b: &Stance, t: f64) -> Stance {
    let q = ease(t);
    let num = |a: f64, b: f64| a + (b - a) * q;
    let foot = |a: &Foot, b: &Foot| Foot {
        at: mix(a.at, b.at, q),
        yaw: num(a.yaw, b.yaw),
        pitch: num(a.pitch, b.pitch),
        toes: num(a.toes, b.toes),
    };
    let hand = |a: &Hold, b: &Hold| match (*a, *b) {
        (Hold::Hang { swing, out, bend }, Hold::Hang { swing: s, out: o, bend: e }) => {
            Hold::Hang { swing: num(swing, s), out: num(out, o), bend: num(bend, e) }
        }
        (Hold::Reach { at, elbow, twist, bend }, Hold::Reach { at: p, elbow: e, twist: w, bend: v }) => {
            Hold::Reach { at: mix(at, p, q), elbow: mix(elbow, e, q), twist: num(twist, w), bend: num(bend, v) }
        }
        (Hold::Set { at, elbow, turn }, Hold::Set { at: p, elbow: e, turn: r }) => {
            Hold::Set { at: mix(at, p, q), elbow: mix(elbow, e, q), turn: turn.toward(&r, q) }
        }
        // Between hanging and reaching the change is made half way.
        (a, b) => if q < 0.5 { a } else { b },
    };
    Stance {
        hips: mix(a.hips, b.hips, q),
        pelvis: mix(a.pelvis, b.pelvis, q),
        trunk: mix(a.trunk, b.trunk, q),
        head: mix(a.head, b.head, q),
        feet: [foot(&a.feet[0], &b.feet[0]), foot(&a.feet[1], &b.feet[1])],
        knees: [num(a.knees[0], b.knees[0]), num(a.knees[1], b.knees[1])],
        hands: [hand(&a.hands[0], &b.hands[0]), hand(&a.hands[1], &b.hands[1])],
        fingers: if q < 0.5 { a.fingers } else { b.fingers },
        shrug: num(a.shrug, b.shrug),
        load: match (a.load, b.load) {
            (Some(a), Some(b)) => Some(Carried { piece: if q < 0.5 { a.piece } else { b.piece }, at: mix(a.at, b.at, q), turn: a.turn.toward(&b.turn, q) }),
            (a, b) => a.or(b),
        },
    }
}

/// Looks around a little while walking, or down at a phone.
pub fn strolling(l: &Look, w: &Walk, t: f64) -> Stance {
    let c = super::gait::Carriage {
        arms: 0.75 + 0.45 * ((l.phase * 3.3) % 1.),
        stoop: if l.senior { 0.16 } else { 0.02 + 0.05 * ((l.phase * 7.1) % 1.) },
    };
    let mut out = super::gait::striding(&l.build, w, &c);
    out.shrug = slope(l);
    out.head[1] += 0.14 * drift(t * 0.4, l.phase, 3.);
    if l.habit == Habit::Watching {
        let h = l.build.height;
        let shoulders = [out.hips[0], out.hips[1] + (REST[arm(0, 1)][1] - REST[leg(0, 0)][1]) * h, 0.];
        out.hands[1] = reading(&l.build, shoulders, -0.03, -0.045, false, 0.55)[1];
        out.fingers = Fingers::Watching;
        out.head[0] += 0.34;
    }
    around(&mut out, l);
    load::walking(&mut out, l, w.stair, w.swing, w.pace);
    out
}
/// The right arm hangs outside a bag on that hip and goes round it as it
/// swings forward.
fn around(s: &mut Stance, l: &Look) {
    if l.bag.is_none_or(|b| b % PADDED != 3) {
        return;
    }
    if let Hold::Hang { swing, out, .. } = &mut s.hands[1] {
        *out += 0.07 + 0.10 * ease((*swing + 0.15) / 0.45);
    }
}
/// The step somebody takes at their own speed.
pub fn step(l: &Look) -> f64 {
    step_length(&l.build, l.speed)
}

#[cfg(test)]
mod tests {
    use super::super::look::look;
    use super::super::rig::{BONES, FINGERS, FORE, HAND, dot, length};
    use super::*;

    /// A wrist bends about 35 degrees sideways and 65 up and down.
    #[test]
    fn hands_at_rest_follow_the_forearms() {
        let mut seen = [0; 2];
        for who in 0..600 {
            let l = look(who, who % 7 == 0);
            let lap = l.bag.is_some();
            let s = seated(&l, 3., lap);
            let k = Skeleton::new(&l.build, &s);
            for side in 0..2 {
                if s.fingers != Fingers::Resting && (s.fingers != Fingers::Watching || side == 1) {
                    continue;
                }
                let wrist = arm(side, HAND);
                let fore = unit(sub(k.at[wrist], k.at[arm(side, FORE)]));
                let [along, across, back] = hand::axes(side).map(|v| dot(k.turn[wrist].apply(v), fore));
                let [sideways, up] = [across, back].map(|v| v.atan2(along).to_degrees().abs());
                assert!(sideways < 35. && up < 65., "{who}, bag {:?}, side {side}: {sideways:.0} and {up:.0}", l.bag);
                seen[usize::from(lap)] += 1;
            }
        }
        assert!(seen.iter().all(|n| *n > 100), "{seen:?}");
    }
    #[test]
    fn limbs_reach_and_nobody_sinks_into_the_seat() {
        for who in 0..3000 {
            let l = look(who, who % 9 == 0);
            for t in [0., 3.7, 41.2] {
                for (sitting, s) in [(true, seated(&l, t, false)), (true, seated(&l, t, true)), (false, standing(&l, t, 1.)), (false, standing(&l, t, 0.)), (false, pressing(&l, t)), (false, looking_up(&l, t))] {
                    let k = Skeleton::new(&l.build, &s);
                    for side in 0..2 {
                        assert!(length(sub(k.at[leg(side, FOOT)], s.feet[side].at)) < 0.02, "{who} {sitting}: foot");
                        if let Hold::Reach { at, .. } | Hold::Set { at, .. } = s.hands[side] {
                            let gap = length(sub(k.at[arm(side, HAND)], at));
                            assert!(gap < 0.03, "{who} {sitting}: hand {gap} m short");
                        }
                        // Hands before the belly, elbows not through the back rest.
                        if sitting {
                            assert!(k.at[arm(side, FORE)][2] > -0.24, "{who}: elbow {:?}", k.at[arm(side, FORE)]);
                            // Knuckles above the thigh, not in it.
                            let [from, to, hand] = [leg(side, THIGH), leg(side, SHIN), arm(side, FINGERS)].map(|b| k.at[b]);
                            let on = sub(hand, from);
                            let along = unit(sub(to, from));
                            let off = sub(on, scale(along, dot(on, along)));
                            assert!(off[1] > 0.050 || off[0].abs() > 0.10, "{who}: hand {off:?} from the thigh");
                            assert!(k.at[leg(side, THIGH)][1] > SEAT + 0.06);
                            // Knees about as high as the hips.
                            let knee = k.at[leg(side, SHIN)][1] - k.at[leg(side, THIGH)][1];
                            assert!(knee.abs() < 0.17, "{who}: knee {knee}");
                        }
                    }
                    assert!(k.at.iter().flatten().all(|v| v.is_finite()));
                    assert_eq!(k.at.len(), BONES);
                }
            }
        }
    }
}

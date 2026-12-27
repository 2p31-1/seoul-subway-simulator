//! What people have with them besides the bag they wear: a case on wheels or
//! a shopping bag. Each is a thing of its own that stands on the floor at its
//! origin, wide along x, and `Stance::load` says where it is.
//!
//! The sizes are those of ordinary cabin and hold luggage and of the bags of
//! shops. None carries a name or a mark.
use super::figure::{Figure, Grip};
use super::hand::{self, Fingers};
use super::look::{Dice, Habit, Look};
use super::rig::{self, Carried, HAND, Hold, Skeleton, Stance, Turn, V3, Zone, add, arm, ease, mix, scale, sub, unit};
use super::wardrobe::{PADDED, Piece, is_pack};
use seoul_math::{atan2, cos, pow, sin};
use std::f64::consts::{FRAC_PI_2, PI};

/// Kinds of things: two cases, a paper bag and one of cloth.
const KINDS: usize = 4;
const CASES: usize = 2;
const PAPER: usize = 2;
/// The cases come again with the handle pushed in.
pub const LOADS: usize = KINDS + CASES;
/// Across, up and through each, without wheels and handles.
const SIZE: [V3; KINDS] = [[0.36, 0.52, 0.22], [0.41, 0.62, 0.25], [0.32, 0.36, 0.12], [0.36, 0.33, 0.16]];
/// Under the shell of a case.
const WHEELS: f64 = 0.036;
/// The bar of a handle pulled out, and how far it is from the back of the case.
const BAR: f64 = 0.99;
const INSET: f64 = 0.035;
/// Above the shell: the handle to lift it by.
const ARCH: f64 = 0.026;
/// Above a bag: where its handles meet.
const LOOPS: [f64; 2] = [0.135, 0.120];

/// Black and dark ones are the most common.
const SHELLS: [u32; 9] = [0x1c1d21, 0x2b2f38, 0x8f9398, 0x1f2a40, 0x4a4c50, 0xb9ab97, 0x5a2430, 0xc4c6c9, 0x36493f];
const PAPERS: [u32; 5] = [0xb08a5c, 0xe6e2da, 0x2a2a2d, 0xc9b79a, 0xd9d4cc];
const CLOTHS: [u32; 5] = [0xcfc5b0, 0x2c3444, 0x4b5a45, 0x77736c, 0x23242a];

pub fn is_case(kind: usize) -> bool {
    kind < CASES
}
/// What somebody has along, and the colour and roughness of it.
pub fn choose(who: u32, pupil: bool, bag: Option<usize>, habit: Habit, hem: f64, skirt: bool) -> Option<(usize, [f32; 4])> {
    let dice = Dice::new(who as u64 ^ 0x10ad_5eed << 32);
    let kind = match dice.pick(1000) {
        0..24 => 0,
        24..40 => 1,
        40..95 => PAPER,
        95..135 => PAPER + 1,
        _ => return None,
    };
    if pupil || !free(bag, habit, hem, skirt) {
        return None;
    }
    Some((kind, paint(kind, &dice)))
}
/// Whether there is a hand and a place on a seat for it.
fn free(bag: Option<usize>, habit: Habit, hem: f64, skirt: bool) -> bool {
    let left = habit == Habit::Watching;
    // Where the hand is free there is no bag, and on a seat it goes between
    // the feet, where a skirt or a long coat is in its way.
    let clear = match bag {
        None => true,
        Some(b) if is_pack(b) => true,
        Some(b) if b % PADDED == PADDED - 1 => !left,
        Some(_) => left,
    };
    clear && !skirt && hem >= 0.80
}
fn paint(kind: usize, dice: &Dice) -> [f32; 4] {
    let (list, rough): (&[u32], f32) = match kind {
        0 | 1 => (&SHELLS, 0.42),
        PAPER => (&PAPERS, 0.95),
        _ => (&CLOTHS, 1.),
    };
    let c = crate::geom::color(list[dice.pick(list.len())]);
    let k = 1. + 0.10 * (dice.next() - 0.5);
    [(c.r * k) as f32, (c.g * k) as f32, (c.b * k) as f32, rough]
}
/// Many of those who go far have a case. How many is a guess.
pub fn travel(l: &mut Look, dice: &Dice) {
    let skirt = l.pieces.contains(&Piece::Bottom(4));
    if l.load.is_none() && free(l.bag, l.habit, l.hem, skirt) && dice.next() < 0.55 {
        let kind = usize::from(dice.next() < 0.4);
        l.load = Some((kind, paint(kind, dice)));
    }
}

/// The hand that has it: the one without a phone.
fn side(l: &Look) -> usize {
    usize::from(l.habit != Habit::Watching)
}
/// 1 for the left, -1 for the right.
fn sign(side: usize) -> f64 {
    if side == 0 { 1. } else { -1. }
}
/// The hands when one of them holds the load.
fn closed(side: usize, fingers: Fingers) -> Fingers {
    match (side, fingers) {
        (0, Fingers::Watching) => Fingers::StrapWatching,
        (0, _) => Fingers::Strap,
        (_, Fingers::Strap) => Fingers::StrapCarrying,
        _ => Fingers::Carrying,
    }
}

/// A case and a hand on it.
#[derive(Clone, Copy)]
struct Held {
    at: V3,
    turn: Turn,
    /// The place on the case the hand is closed around.
    grip: V3,
    /// Where the fingers and the back of the hand point.
    to: V3,
    back: V3,
}
impl Held {
    fn toward(&self, b: &Self, t: f64) -> Self {
        Self {
            at: mix(self.at, b.at, t),
            turn: self.turn.toward(&b.turn, t),
            grip: mix(self.grip, b.grip, t),
            to: unit(mix(self.to, b.to, t)),
            back: unit(mix(self.back, b.back, t)),
        }
    }
    fn put(&self, s: &mut Stance, l: &Look, kind: usize, side: usize) {
        let bar = add(self.at, self.turn.apply(self.grip));
        let (at, turn) = hand::gripping(side, l.build.height, bar, self.to, self.back);
        s.hands[side] = Hold::Set { at, elbow: [sign(side) * 0.35, -0.3, -1.], turn };
        s.fingers = closed(side, s.fingers);
        s.load = Some(Carried { piece: kind, at: self.at, turn: self.turn });
    }
}
/// The bar of the handle, on the case.
fn bar(kind: usize) -> V3 {
    [0., BAR, SIZE[kind][2] / 2. - INSET]
}
/// Upright beside somebody, its narrow side to the front.
fn beside(l: &Look, kind: usize, side: usize) -> Held {
    let s = sign(side);
    let x = s * (0.255 + 0.03 * l.build.girth + SIZE[kind][2] / 2.);
    Held { at: [x, 0., 0.045], turn: Turn::y(-s * FRAC_PI_2), grip: bar(kind), to: [0., -1., 0.10], back: [s, 0., 0.] }
}
/// Pulled along behind on two of its wheels, by an arm that is all but
/// straight.
fn pulled(s: &Stance, l: &Look, kind: usize, side: usize) -> Held {
    let h = l.build.height;
    let (to, back) = ([0., -1., -0.75], [0., -0.75, 1.]);
    let shoulder = Skeleton::new(&l.build, s).at[arm(side, rig::UPPER)];
    let wrist = add(shoulder, scale(unit([sign(side) * 0.10, -1., -0.30]), 0.505 * h));
    let hold = add(wrist, hand::laid(side, to, back).apply(hand::bar(side, h)));
    let wheel = [0., 0.022, SIZE[kind][2] / 2. - 0.024];
    let long = sub(bar(kind), wheel);
    let turn = Turn::x((((hold[1] - wheel[1]) / rig::length(long)).min(1.)).acos() - atan2(long[2], long[1]));
    Held { at: sub(hold, turn.apply(bar(kind))), turn, grip: bar(kind), to, back }
}
/// Off the ground on a stair.
fn lifted(l: &Look, kind: usize, side: usize) -> Held {
    let own = beside(l, kind, side);
    Held { at: add(own.at, [0., 0.225, -0.02]), grip: [0., WHEELS + SIZE[kind][1] + ARCH, 0.], ..own }
}
/// A bag that hangs from the hand wherever the arm is.
fn hanging(s: &mut Stance, l: &Look, kind: usize, side: usize, swing: f64) {
    s.fingers = closed(side, s.fingers);
    let own = hand::bar(side, l.build.height);
    let bar = |s: &Stance| {
        let k = Skeleton::new(&l.build, s);
        add(k.at[arm(side, HAND)], k.turn[arm(side, HAND)].apply(own))
    };
    // The arm gives way until it is clear of the leg.
    let leg = (sign(side) * s.feet[side].at[0]).max(0.095 * l.build.height);
    let short = leg + 0.075 + SIZE[kind][2] / 2. - sign(side) * bar(s)[0];
    if let Hold::Hang { out, .. } = &mut s.hands[side] {
        *out += short.max(0.) / (0.58 * l.build.height);
    }
    let bar = bar(s);
    let turn = Turn::x(swing).after(&Turn::y(-sign(side) * FRAC_PI_2));
    s.load = Some(Carried { piece: kind, at: sub(bar, turn.apply([0., tall(kind), 0.])), turn });
}
fn tall(kind: usize) -> f64 {
    SIZE[kind][1] + LOOPS[kind - CASES]
}

/// Somebody who stands takes hold of what they have along.
pub fn standing(s: &mut Stance, l: &Look) {
    let Some((kind, _)) = l.load else { return };
    let side = side(l);
    if l.habit == Habit::Typing {
        return set_down(s, l);
    }
    // The other hand has nothing to do with the pockets or this one.
    if l.habit != Habit::Watching {
        s.fingers = Fingers::Loose;
        s.hands[1 - side] = Hold::Hang { swing: 0.04, out: 0.04, bend: 0.20 };
    }
    if is_case(kind) {
        beside(l, kind, side).put(s, l, kind, side);
    } else {
        s.hands[side] = Hold::Hang { swing: 0.02, out: 0.09, bend: 0.06 };
        hanging(s, l, kind, side, 0.);
    }
}
/// On the floor, with both hands free for something else.
pub fn set_down(s: &mut Stance, l: &Look) {
    let Some((kind, _)) = l.load else { return };
    let own = beside(l, kind, side(l));
    s.load = Some(Carried { piece: kind, at: own.at, turn: own.turn });
}
/// `stair` is how much of one there is, `swing` where the arms would be.
pub fn walking(s: &mut Stance, l: &Look, stair: f64, swing: f64, pace: f64) {
    let Some((kind, _)) = l.load else { return };
    let side = side(l);
    if is_case(kind) {
        pulled(s, l, kind, side).toward(&lifted(l, kind, side), stair).put(s, l, kind, side);
        return;
    }
    let swing = -sign(side) * swing * pace;
    s.hands[side] = Hold::Hang { swing: 0.02 + 0.20 * swing, out: 0.09, bend: 0.06 };
    hanging(s, l, kind, side, -0.07 * swing);
}
/// Half of the room between the feet of somebody on a seat.
pub fn between(l: &Look) -> Option<f64> {
    l.load.map(|(kind, _)| SIZE[kind][2] / 2.)
}
/// It stands between the feet of somebody on a seat.
pub fn seated(s: &mut Stance, l: &Look) {
    let Some((kind, _)) = l.load else { return };
    let piece = if is_case(kind) { KINDS + kind } else { kind };
    s.load = Some(Carried { piece, at: [0., 0., 0.345 * l.build.height + SIZE[kind][0] / 2.], turn: Turn::y(FRAC_PI_2) });
}
/// A hand flat on top of a case between the knees.
pub fn on_top(l: &Look, side: usize) -> Option<Hold> {
    let (kind, _) = l.load.filter(|(kind, _)| is_case(*kind))?;
    let (s, h) = (sign(side), l.build.height);
    let at = [s * 0.062, WHEELS + SIZE[kind][1] + 0.030, 0.345 * h - 0.035];
    Some(Hold::Set { at, elbow: [s * 0.3, -0.8, -0.7], turn: hand::laid(side, [-s * 0.15, -0.10, 1.], [0., 1., 0.1]) })
}
/// From between the feet round to the side while somebody gets up.
pub fn round(from: V3, to: V3, t: f64) -> V3 {
    let by = [0.35 * to[0], 0.5 * (from[1] + to[1]), from[2].max(to[2]) + 0.36];
    let q = ease(t);
    mix(mix(from, by, q), mix(by, to, q), q)
}

const TUBE: u32 = 0x9a9da1;
const RUBBER: u32 = 0x17181a;

/// `of` is a number below `LOADS`.
pub fn build(parts: &mut Figure, of: usize) {
    let kind = if of < KINDS { of } else { of - KINDS };
    if is_case(kind) { case(parts, SIZE[kind], of < KINDS) } else { bag(parts, kind) }
}

/// A box with round corners: `corner` seen from above, `edge` seen from the
/// side. `skin` gives how far a place on the outside stands out and its
/// brightness, from across, up and through, and the way out of it.
fn shell(parts: &mut Figure, low: f64, [w, h, d]: V3, corner: f64, edge: f64, skin: impl Fn(V3, V3) -> [f64; 2]) {
    // Closer together where a shell folds in its ribs.
    let mut round: Vec<(V3, V3)> = vec![];
    let (a, b) = (w / 2. - corner, d / 2. - corner);
    let side = |out: &mut Vec<(V3, V3)>, from: [f64; 2], to: [f64; 2], n: [f64; 2], steps: usize| {
        for i in 0..steps {
            let t = i as f64 / steps as f64;
            out.push(([from[0] + (to[0] - from[0]) * t, 0., from[1] + (to[1] - from[1]) * t], [n[0], 0., n[1]]));
        }
    };
    let bend = |out: &mut Vec<(V3, V3)>, at: [f64; 2], first: f64| {
        for i in 0..6 {
            let v = first + FRAC_PI_2 * i as f64 / 6.;
            let n = [sin(v), 0., cos(v)];
            out.push(([at[0] + corner * n[0], 0., at[1] + corner * n[2]], n));
        }
    };
    // From the left end of the front to the right, seen from above.
    side(&mut round, [-a, d / 2.], [a, d / 2.], [0., 1.], 72);
    bend(&mut round, [a, b], 0.);
    side(&mut round, [w / 2., b], [w / 2., -b], [1., 0.], 26);
    bend(&mut round, [a, -b], FRAC_PI_2);
    side(&mut round, [a, -d / 2.], [-a, -d / 2.], [0., -1.], 72);
    bend(&mut round, [-a, -b], PI);
    side(&mut round, [-w / 2., -b], [-w / 2., b], [-1., 0.], 26);
    bend(&mut round, [-a, b], 1.5 * PI);
    // How far in, how high and how much the surface looks up or down.
    let mut rows = vec![[1., 0., 1.], [0.5, 0., 1.]];
    rows.extend((0..=5).map(|i| {
        let v = FRAC_PI_2 * i as f64 / 5.;
        [edge * (1. - sin(v)) / (w / 2.), edge * (1. - cos(v)), cos(v)]
    }));
    let top: Vec<[f64; 3]> = rows.iter().rev().map(|[i, y, n]| [*i, h - y, *n]).collect();
    rows.extend([0.25, 0.5, 0.75].map(|t| [0., edge + (h - 2. * edge) * t, 0.]));
    rows.extend(top);
    parts.surface(0xffffff, rows.len(), round.len(), true, |r, n| {
        let ([inset, y, level], (p, out)) = (rows[r], round[n]);
        // The same distance from every side, to a line along the middle.
        let far = inset * w / 2.;
        let x = p[0] - p[0].signum() * far.min(p[0].abs());
        let z = p[2] - p[2].signum() * (far * d / w).min(p[2].abs());
        let [lift, k] = skin([p[0], y, p[2]], out);
        let lift = lift * (1. - level);
        [x + out[0] * lift, low + y, z + out[2] * lift, k * if y < h / 2. { 1. - 0.45 * level } else { 1. }]
    });
}

fn case(parts: &mut Figure, size: V3, out: bool) {
    let [w, h, d] = size;
    let whole = Grip::Bone(rig::PELVIS);
    parts.next(Zone::Shoes, whole);
    shell(parts, WHEELS, size, 0.045, 0.032, |[x, y, z], n| {
        // Broad ribs down the front and the back, and the zip all around.
        let rib = |x: f64| pow(0.5 + 0.5 * cos(2. * PI * x / 0.040), 0.5);
        let flat = n[2].abs() * ease((w / 2. - 0.045 - x.abs()) / 0.02);
        let zip = n[0].abs() * ease((0.0085 - z.abs()) / 0.003);
        let ends = ease((y.min(h - y) - 0.02) / 0.05);
        [-0.0045 * (1. - rib(x)) * flat * ends - 0.0035 * zip, (1. - 0.22 * (1. - rib(x)) * flat * ends) * (1. - 0.80 * zip)]
    });
    parts.next(Zone::Fixed, whole);
    for (x, z) in [(1., 1.), (-1., 1.), (1., -1.), (-1., -1.)] {
        let (x, z) = (x * (w / 2. - 0.045), z * (d / 2. - 0.034));
        // A pair of wheels in a fork.
        for off in [-0.0095, 0.0095] {
            parts.limb(RUBBER, [x + off - 0.0055, 0.022, z], [x + off + 0.0055, 0.022, z], 0.022, 0.022);
        }
        parts.limb(0x2a2b2e, [x, 0.022, z], [x, 0.050, z], 0.010, 0.017);
    }
    let top = WHEELS + h;
    // To lift it by: a strap over the middle of the top, and one on a side.
    let arch = |t: f64| [(t - 0.5) * 0.150, top - 0.004 + (ARCH + 0.004) * pow(sin(PI * t), 0.55), 0.];
    for i in 0..8 {
        parts.limb(RUBBER, arch(i as f64 / 8.), arch((i + 1) as f64 / 8.), 0.0085, 0.0085);
    }
    let z = d / 2. - INSET;
    let reach = if out { BAR } else { top + 0.012 };
    for x in [-0.085, 0.085] {
        parts.limb(0x2a2b2e, [x, top - 0.004, z], [x, top + 0.005, z], 0.014, 0.013);
        parts.limb(TUBE, [x, top, z], [x, reach, z], 0.0065, 0.0065);
    }
    parts.limb(RUBBER, [-0.100, reach, z], [0.100, reach, z], 0.0125, 0.0125);
    for x in [-0.100, 0.100] {
        parts.oval(RUBBER, [x, reach, z], 0.026, 0.026, 0.026, 0.);
    }
    // A lock beside the zip.
    parts.panel(0x55585d, [w / 2. + 0.001, WHEELS + h * 0.62, 0.], 0.008, 0.070, 0.026, 0.);
}

/// Open at the top, stiff in paper and slack in cloth.
fn bag(parts: &mut Figure, kind: usize) {
    let [w, h, d] = SIZE[kind];
    let paper = kind == PAPER;
    let whole = Grip::Bone(rig::PELVIS);
    let zone = if paper { Zone::Shoes } else { Zone::Bag };
    parts.next(zone, whole);
    const ROWS: usize = 13;
    const COLS: usize = 17;
    // Each side from one corner to the next, seen from outside.
    let [x, z] = [w / 2., d / 2.];
    let sides = [([-x, z], [x, z], [0., 1.]), ([x, z], [x, -z], [1., 0.]), ([x, -z], [-x, -z], [0., -1.]), ([-x, -z], [-x, z], [-1., 0.])];
    for (i, (from, to, n)) in sides.into_iter().enumerate() {
        let gusset = i % 2 == 1;
        for inner in [false, true] {
            parts.surface(0xffffff, ROWS, COLS, false, |r, c| {
                let (t, u) = (r as f64 / (ROWS - 1) as f64, c as f64 / (COLS - 1) as f64);
                let u = if inner { 1. - u } else { u };
                let across = sin(PI * u);
                // Filled below. The narrow sides fold inwards on the way up.
                let full = (if paper { 0.010 } else { 0.022 }) * across * sin(PI * pow(t, 0.6));
                let fold = if gusset { -(if paper { 0.030 } else { 0.022 }) * ease((t - 0.35) / 0.65) * (1. - (2. * u - 1.).abs()) } else { 0. };
                let crumple = 0.0022 * sin(u * 9. + t * 13. + i as f64) * sin(t * 7. - u * 5. + 2. * i as f64) * across;
                let off = full + fold + crumple - if inner { 0.0015 } else { 0. };
                let deep = 1. - if gusset { 0. } else { (if paper { 0.10 } else { 0.28 }) * ease((t - 0.3) / 0.7) };
                let p = [from[0] + (to[0] - from[0]) * u + n[0] * off, (from[1] + (to[1] - from[1]) * u) * deep + n[1] * off];
                let k = if inner { 0.30 + 0.35 * t * t } else { 0.78 + 0.22 * ease(t / 0.3) - 0.10 * (-fold / 0.03) };
                [p[0], h * t, p[1], k]
            });
        }
    }
    // Its foot, and whatever fills it.
    for (y, k, up) in [(0.001, 0.4, false), (h * 0.80, 0.42, true)] {
        parts.surface(0xffffff, 2, 5, false, |r, c| {
            let (a, b) = (c as f64 / 4. * 2. - 1., r as f64 * 2. - 1.);
            [a * x * 0.985, y + if up { 0.02 * cos(3. * a) } else { 0. }, b * z * 0.93 * if up { -1. } else { 1. }, k]
        });
    }
    // The handles come out of the wide sides and meet over the middle.
    let (apart, loops, thick) = (if paper { 0.060 } else { 0.075 }, LOOPS[kind - CASES], if paper { 0.0028 } else { 0. });
    let edge = z * if paper { 0.90 } else { 0.72 };
    for face in [-1., 1.] {
        let at = |t: f64| {
            let a = PI * t;
            let up = pow(sin(a), 0.75);
            let close = ease(up);
            [-apart * cos(a).signum() * pow(cos(a).abs(), 0.7), h - 0.035 * (1. - up) + loops * up, face * (edge * (1. - close) + 0.004 * close)]
        };
        const STEPS: usize = 18;
        if paper {
            parts.next(zone, whole);
            for i in 0..STEPS {
                parts.limb(0xe4e0d8, at(i as f64 / STEPS as f64), at((i + 1) as f64 / STEPS as f64), thick, thick);
            }
        } else {
            for back in [1., -1.] {
                parts.surface(0xffffff, STEPS + 1, 2, false, |r, c| {
                    let t = r as f64 / STEPS as f64;
                    let along = unit(sub(at((t + 0.02).min(1.)), at((t - 0.02).max(0.))));
                    let wide = unit(rig::cross(along, [0., 0., 1.]));
                    let p = add(at(t), scale(wide, (c as f64 - 0.5) * 0.026 * back));
                    [p[0], p[1], p[2] + 0.0012 * back, 0.86]
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::act;
    use super::super::look::look;
    use super::super::rig::{SHIN, THIGH, leg, length};
    use super::*;

    fn people() -> impl Iterator<Item = Look> {
        (0..6000).map(|who| look(who, false)).filter(|l| l.load.is_some())
    }
    /// The bones of the legs stay out of what stands or hangs beside them.
    #[test]
    fn nobody_stands_in_the_luggage() {
        let mut met = [0; KINDS];
        for l in people() {
            met[l.load.unwrap().0] += 1;
            for (what, s) in [("seat", act::seated(&l, 3., l.bag.is_some())), ("stand", act::standing(&l, 3., 0.)), ("strap", act::strapped(&l, 3., 0., [0.2, 1.68, 0.25]))] {
                if what == "strap" && !act::holds_on(&l) {
                    continue;
                }
                let load = s.load.unwrap();
                let [w, h, d] = SIZE[l.load.unwrap().0];
                let k = Skeleton::new(&l.build, &s);
                let back = load.turn.transposed();
                for side in 0..2 {
                    for (from, to, thick) in [(THIGH, SHIN, 0.055), (SHIN, rig::FOOT, 0.040), (rig::FOOT, rig::TOES, 0.030)] {
                        for i in 0..=10 {
                            let p = mix(k.at[leg(side, from)], k.at[leg(side, to)], i as f64 / 10.);
                            let q = back.apply(sub(p, load.at));
                            let gap = (q[0].abs() - w / 2.).max(q[1] - h).max(q[2].abs() - d / 2.);
                            assert!(gap > thick - 0.022, "{what} {:?}: leg {side} at {i} is {gap} from it", l.load);
                        }
                    }
                }
                // On the floor, or hanging clear of it.
                assert!(load.at[1] > -0.002 && load.at[1] < 0.45, "{what} {}", load.at[1]);
                // A hand that holds it is there.
                for side in 0..2 {
                    if let Hold::Set { at, .. } = s.hands[side] {
                        assert!(length(sub(k.at[arm(side, HAND)], at)) < 0.03, "{what} {:?} side {side}: {:?} for {at:?}", l.load, k.at[arm(side, HAND)]);
                    }
                }
            }
        }
        assert!(met.iter().all(|n| *n > 20), "{met:?}");
    }
    /// Nor do they kick what they pull along.
    #[test]
    fn heels_stay_clear_of_a_case() {
        use super::super::gait::{Marks, Spot, walk};
        let mut least = f64::MAX;
        for l in people().filter(|l| is_case(l.load.unwrap().0)) {
            let marks = Marks::Even { n: 12, step: act::step(&l) };
            for i in 0..80 {
                let w = walk(&l.build, 4. + i as f64 / 40., &marks, &|d| Spot { at: [0., 0., d], yaw: 0. });
                let s = act::strolling(&l, &w, 3.);
                let (k, load) = (Skeleton::new(&l.build, &s), s.load.unwrap());
                let [w, h, d] = SIZE[l.load.unwrap().0];
                for side in 0..2 {
                    let heel = add(k.at[leg(side, rig::FOOT)], k.turn[leg(side, rig::FOOT)].apply([0., -0.06, -0.075]));
                    let knee = k.at[leg(side, SHIN)];
                    for p in [heel, k.at[leg(side, rig::FOOT)], mix(knee, heel, 0.5)] {
                        let q = load.turn.transposed().apply(sub(p, load.at));
                        least = least.min((q[0].abs() - w / 2.).max((q[1] - WHEELS - h).max(WHEELS - q[1])).max(q[2].abs() - d / 2.));
                    }
                }
                for side in 0..2 {
                    if let Hold::Set { at, .. } = s.hands[side] {
                        assert!(length(sub(k.at[arm(side, HAND)], at)) < 0.03, "side {side}: {:?} for {at:?}", k.at[arm(side, HAND)]);
                    }
                }
            }
        }
        assert!(least > 0.01, "{least} m from a heel to a case");
    }
}

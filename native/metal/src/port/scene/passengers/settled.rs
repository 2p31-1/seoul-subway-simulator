//! People who sit still behind the windows of other trains. The same bodies
//! and clothes as those around the player, but posed once, thinned and
//! coloured here, so that they are plain triangles of the coach they sit in.
use super::act::seated;
use super::hand::{Fingers, laid};
use super::look::{Fabric, Habit, Look, look};
use super::rig::{BONES, Hold, NECK, REST, Skeleton, Stance, V3, Zone, drape};
use super::thin;
use super::wardrobe::{Piece, drapes, hands};
use crate::geom::{ExtraData, Geometry};
use rayon::prelude::*;
use std::sync::{Arc, LazyLock};

/// How many different ones there are.
pub const KINDS: usize = 32;
/// A vertex of somebody, in the space of `seated`.
#[derive(Clone, Copy)]
pub struct Point {
    pub at: V3,
    pub normal: V3,
    /// Linear, still to be multiplied with the dye of the zone.
    pub shade: V3,
    pub zone: usize,
}
pub struct Settled {
    pub points: Vec<Point>,
    pub indices: Vec<u32>,
    /// Linear colours of the zones.
    pub paint: [V3; super::rig::ZONES],
}
pub const SKIN: usize = Zone::Skin as usize;
pub const HAIR: usize = Zone::Hair as usize;
pub const COAT: usize = Zone::Outer as usize;

/// Where somebody in the saloon looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gaze {
    Ahead,
    /// Out of a window on this side: 1 for the left (+x), -1 for the right.
    Out(i8),
    Phone,
    /// The eyes shut, the head against the seat.
    Asleep,
}
/// So few of them bow over a phone that a row of seats does not nod as one.
pub fn gaze(who: usize) -> Gaze {
    use Gaze::*;
    [Ahead, Phone, Out(1), Asleep, Phone, Out(-1), Ahead, Phone][(who + who / 8 * 3) % 8]
}
/// Leaning on the back of the seat, and turned to what they look at.
fn at_rest(l: &mut Look, gaze: Gaze) -> Stance {
    l.habit = match (gaze, l.habit) {
        (Gaze::Phone, Habit::Typing) => Habit::Typing,
        (Gaze::Phone, _) => Habit::Watching,
        (Gaze::Asleep, _) => Habit::Dozing,
        _ => Habit::Idle,
    };
    let mut s = seated(l, 0., false);
    let own = (l.phase * 13.7) % 1. - 0.5;
    s.trunk = [0.05 + 0.06 * own, 0.10 * own, 0.05 * own];
    s.head = match gaze {
        Gaze::Ahead => [0.02 + 0.08 * own, 0.30 * own, 0.05 * own],
        Gaze::Out(side) => [0.03, f64::from(side) * (0.80 + 0.30 * own), 0.04 * own],
        Gaze::Phone => [0.26 + 0.10 * own, 0.10 * own, 0.06 * own],
        Gaze::Asleep => [0.12 + 0.10 * own, 0.30 * own, 0.24 * if own < 0. { -1. } else { 1. }],
    };
    if let Gaze::Out(side) = gaze {
        s.trunk[1] += 0.12 * f64::from(side);
    }
    s
}

/// Those in the saloon.
pub fn settled(who: usize) -> &'static Settled {
    &ALL[who % KINDS]
}
/// Somebody at work in a cab, who looks ahead. `hands` are the wrists, the
/// left (+x) one first, palms down on the desk. Arms only stretch so far.
pub fn at_controls(hands: [V3; 2]) -> Settled {
    let fit = |l: &Look| !l.woman && !l.senior && l.cloth[0] == Fabric::Cotton && !l.pieces.iter().any(|p| matches!(p, Piece::Mask(_)));
    let mut l = (0..).map(|who| look(who, false)).find(fit).unwrap();
    (l.habit, l.bag, l.load) = (Habit::Idle, None, None);
    let mut s = seated(&l, 0., false);
    (s.pelvis, s.trunk, s.head) = ([-0.04, 0., 0.], [0.14, 0., 0.], [-0.06, 0., 0.]);
    s.fingers = Fingers::Resting;
    s.hands = [0, 1].map(|side| {
        let (out, at) = (if side == 0 { 1. } else { -1. }, hands[side]);
        let turn = laid(side, [0.6 * (at[0] - out * 0.17), -0.06, at[2]], [0., 1., 0.]);
        Hold::Set { at, elbow: [out * 0.7, -1., -0.3], turn }
    });
    freeze(&l, &s)
}

static ALL: LazyLock<Vec<Settled>> = LazyLock::new(|| {
    let mut people: Vec<Look> = (0..KINDS as u32).map(|who| look(who, false)).collect();
    // Their bags are on the racks above them.
    people.iter_mut().for_each(|l| (l.bag, l.load) = (None, None));
    let stances: Vec<Stance> = people.iter_mut().enumerate().map(|(who, l)| at_rest(l, gaze(who))).collect();
    // Each mesh is made once, and kept until everybody has theirs.
    let mut wanted: Vec<Piece> = people.iter().zip(&stances).flat_map(|(l, s)| worn(l, s.fingers)).collect();
    wanted.sort_by_key(|p| p.index());
    wanted.dedup();
    let _meshes: Vec<Arc<Geometry>> = wanted.into_par_iter().map(Piece::whole).collect();
    people.par_iter().zip(&stances).map(|(l, s)| freeze(l, s)).collect()
});

/// Glasses are left out: thin wires that take as many triangles as a face. So
/// are hats, which do not fit the plain heads used here.
fn worn(l: &Look, fingers: Fingers) -> Vec<Piece> {
    let mut out: Vec<Piece> = l.pieces.iter().copied().filter(|p| !matches!(p, Piece::Glasses(_) | Piece::Hat(_))).collect();
    out.push(hands(l.woman, fingers));
    if matches!(fingers, Fingers::Watching | Fingers::Typing) {
        out.push(Piece::Phone(0));
    }
    out
}
/// What is seen through a window from two metres on: faces keep more.
fn level(p: Piece) -> usize {
    match p {
        Piece::Face(_) | Piece::Hair(_) | Piece::Mask(_) => 4,
        Piece::Hands(_) | Piece::Phone(_) => 5,
        Piece::Top(_) => 7,
        _ => 8,
    }
}
fn freeze(l: &Look, stance: &Stance) -> Settled {
    let mut rows = vec![];
    Skeleton::new(&l.build, stance).write(&l.build, &mut rows);
    let mut out = Settled { points: vec![], indices: vec![], paint: l.paint.map(|c| [0, 1, 2].map(|k| f64::from(c[k]))) };
    for p in worn(l, stance.fingers) {
        let g = thin::piece(p, level(p));
        let rows_of = |name: &str| {
            let e = g.extra.iter().find(|e| e.name == name).expect("people have bones");
            let ExtraData::F32(data) = &e.data else { unreachable!("people carry floats") };
            data.chunks_exact(e.size)
        };
        let first = out.points.len() as u32;
        for ((v, bones), shares) in g.vertices.iter().zip(rows_of("riderBones")).zip(rows_of("riderWeights")) {
            // The same sum as in `rider.rs` of the renderer.
            let row = |i: usize| -> [f64; 4] {
                std::array::from_fn(|c| (0..3).map(|k| f64::from(shares[k]) * f64::from(rows[(bones[k] as usize).min(BONES - 1) * 3 + i][c])).sum())
            };
            let zone = bones[3] as usize;
            let mut rest = v.position.map(f64::from);
            if zone == Zone::Bottom as usize {
                let k = 1. - 0.15 * smooth(l.hem - 0.012, l.hem + 0.03, rest[1]) - 0.13 * smooth(l.hem + 0.02, l.hem + 0.09, rest[1]);
                rest[0] *= k;
                rest[2] *= k;
                let lying = 1. - f64::from(rows[if rest[0] > 0. { 46 } else { 58 }][1]).clamp(0., 1.);
                rest[1] += 0.040 * lying * (1. - smooth(0.14, 0.42, rest[1]));
            }
            if matches!(p, Piece::Top(_)) && drapes(&l.pieces) && matches!(zone, 0 | COAT) {
                rest = drape(rest, f64::from(rows[if rest[0] > 0. { 46 } else { 58 }][1]), if zone == 0 { 0.006 } else { 0. });
            }
            // The collar is coarser than the neck in it, which would show through.
            if zone == Zone::Skin as usize && matches!(p, Piece::Face(_)) {
                let k = 1. - 0.16 * smooth(1.462, 1.425, rest[1]);
                rest[0] *= k;
                rest[2] = REST[NECK][2] + (rest[2] - REST[NECK][2]) * k;
            }
            let n = v.normal.map(f64::from);
            // Thinned apart from the face, the mask would let the nose and cheeks through.
            if matches!(p, Piece::Mask(_)) {
                rest = std::array::from_fn(|k| rest[k] + 0.005 * n[k]);
            }
            let along = |m: [f64; 4], p: V3| m[0] * p[0] + m[1] * p[1] + m[2] * p[2];
            let turned: V3 = std::array::from_fn(|i| along(row(i), n));
            out.points.push(Point {
                at: std::array::from_fn(|i| along(row(i), rest) + row(i)[3]),
                normal: super::rig::unit(turned),
                shade: v.color.map(f64::from),
                zone,
            });
        }
        // The foot of the neck spreads over the shoulders, under every top there
        // is. Behind and beside it nothing but the clothes may be seen.
        // The same goes for the shirt under a coat, which comes through its back.
        let zones: Vec<usize> = rows_of("riderBones").map(|b| b[3] as usize).collect();
        let coated = zones.iter().zip(&g.vertices).any(|(z, v)| *z == COAT && v.position[2] < -0.05 && (1.30..1.40).contains(&v.position[1]));
        let hidden = |i: &u32| {
            let v = &g.vertices[*i as usize].position;
            let under = coated && zones[*i as usize] == Zone::Inner as usize && v[1] < 1.45 && v[2] < 0.;
            under || matches!(p, Piece::Face(_)) && v[1] < 1.425 && v[2] < 0.03
        };
        out.indices.extend(g.indices.chunks_exact(3).filter(|t| !t.iter().all(hidden)).flatten().map(|i| first + i));
    }
    out
}
fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Coaches have room for so many triangles, and seats are where they are.
    #[test]
    fn they_sit_on_the_seat_and_are_light() {
        for (i, s) in ALL.iter().enumerate() {
            assert!(s.indices.len() / 3 < 3300, "{i}: {} triangles", s.indices.len() / 3);
            let (low, high) = s.points.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.at[1]), b.max(p.at[1])));
            assert!((-0.03..0.05).contains(&low), "{i}: the soles are at {low}");
            assert!((1.05..1.50).contains(&high), "{i}: the head is at {high}");
            assert!(s.points.iter().all(|p| p.at[0].abs() < 0.42 && (-0.40..0.80).contains(&p.at[2])), "{i}");
        }
    }
    /// Not even half of them look down, and both windows have somebody.
    #[test]
    fn they_do_not_all_bow() {
        let count = |g: Gaze| (0..KINDS).filter(|who| gaze(*who) == g).count();
        assert!(count(Gaze::Phone) * 2 < KINDS);
        assert!([Gaze::Ahead, Gaze::Out(1), Gaze::Out(-1), Gaze::Asleep].iter().all(|g| count(*g) > 2));
    }
    /// The wrists are where a cab wants them, and the face is to the front.
    #[test]
    fn a_driver_has_both_hands_on_the_desk() {
        let hands = [[0.36, 0.76, 0.44], [-0.42, 0.76, 0.44]];
        let s = at_controls(hands);
        for at in hands {
            let near = s.points.iter().filter(|p| p.zone == Zone::Skin as usize).map(|p| super::super::rig::length(super::super::rig::sub(p.at, at)));
            let near = near.fold(f64::MAX, f64::min);
            assert!(near < 0.06, "{near} m from the wrist to the skin");
        }
        assert!(s.points.iter().filter(|p| p.at[1] < 0.70).all(|p| p.at[2] < 0.80));
    }
}

//! Walking from footprint to footprint. The marks lie on the path before
//! anybody sets out, and a foot on the ground stays on its mark, so feet
//! never slide however the path turns or climbs.
use super::rig::{self, Build, FOOT, Foot, REST, Stance, TOES, Turn, V3, add, ease, leg, mix, scale, sub};
use super::rig::{Hold, heading};
use seoul_math::{cos, sin};
use std::f64::consts::PI;

/// A place on the path of a walker.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub at: V3,
    pub yaw: f64,
}
/// Somebody on foot at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Walk {
    pub body: Spot,
    /// Ankles in the space of the body.
    pub feet: [Foot; 2],
    /// -1 to 1 with the stride, positive when the left foot is ahead.
    pub swing: f64,
    /// 1 on the left foot alone, -1 on the right.
    pub weight: f64,
    /// 0 when standing still, 1 at full stride.
    pub pace: f64,
    /// The ground under both feet together, smooth over stairs, from the
    /// height of the body.
    pub ground: f64,
    /// The hip joints above the body, as high as the legs allow.
    pub hips: f64,
    /// How much of a stair this is, from 0 to 1.
    pub stair: f64,
}

/// Mean step of somebody of this build at metres per second.
pub fn step_length(build: &Build, speed: f64) -> f64 {
    let hip = build.hip();
    // Steps lengthen with the root of the speed.
    (0.80 * hip * (speed.max(0.2) / 1.35).sqrt()).clamp(0.3 * hip, 1.0 * hip)
}

/// Where the feet come down along a path, from standing at its start to
/// standing at its end.
#[derive(Clone, Copy, Debug)]
pub enum Marks<'a> {
    /// So many steps of one length.
    Even { n: usize, step: f64 },
    /// The first is 0 and the last the length of the path.
    List(&'a [f64]),
    /// Round and round without a stop.
    Endless { step: f64 },
}
impl Marks<'_> {
    pub fn even(length: f64, step: f64) -> Self {
        let n = (length / step).round().max(1.);
        Self::Even { n: n as usize, step: length / n }
    }
    fn steps(&self) -> usize {
        match self {
            Self::Even { n, .. } => *n,
            Self::List(l) => l.len() - 1,
            Self::Endless { .. } => 1 << 40,
        }
    }
    /// One beat for each step, and one more to bring the feet together.
    pub fn beats(&self) -> f64 {
        self.steps() as f64 + 1.
    }
    fn at(&self, k: i64) -> f64 {
        let k = k.clamp(0, self.steps() as i64) as usize;
        match self {
            Self::Even { step, .. } | Self::Endless { step } => k as f64 * step,
            Self::List(l) => l[k],
        }
    }
    /// How far the body has come: between the feet whenever one lands.
    pub fn body(&self, u: f64) -> f64 {
        let n = self.steps() as i64;
        let between = |k: i64| 0.5 * (self.at(k - 1) + self.at(k));
        let k = u.floor() as i64;
        let part = u - k as f64;
        if k < 1 {
            // Round off the setting out and the stop.
            between(1) * u * u
        } else if k >= n {
            let left = (n as f64 + 1. - u).max(0.);
            self.at(n) - (self.at(n) - between(n)) * left * left
        } else {
            between(k) + (between(k + 1) - between(k)) * part
        }
    }
}

/// The walk after `beats` steps. `path` gives the ground at a distance.
pub fn walk(build: &Build, beats: f64, marks: &Marks, path: &dyn Fn(f64) -> Spot) -> Walk {
    let mut out = moment(build, beats, marks, path);
    let last = marks.steps() as f64;
    let u = beats.clamp(0., last + 1.);
    // A tread, not the sill of a door.
    let up = |k: f64| {
        let [a, b] = [k, k + 1.].map(|k| path(marks.at((u.floor() + k) as i64)).at[1]);
        ease(((a - b).abs() - 0.04) / 0.07)
    };
    // How much of a stair this is, coming and going within a beat.
    let part = u % 1.;
    let stair = (-2..2).map(|k| up(k as f64)).fold(f64::max(up(2.) * part, up(-3.) * (1. - part)), f64::max);
    // One leg takes over from the other all at once, on a stair most of all
    // and in a turn a little. Keep below the lowest of the moments around,
    // then even that out.
    const FLAT: f64 = 0.060;
    const STAIR: f64 = 0.036;
    let height = |beats: f64| {
        let w = moment(build, beats, marks, path);
        w.body.at[1] + rise(build, &w)
    };
    let flat = if stair < 1. { evened::<2, 9>(u, FLAT, &height) } else { 0. };
    let steep = if stair > 0. { evened::<5, 21>(u, STAIR, &height) } else { 0. };
    out.stair = ease(stair);
    out.hips = flat + (steep - flat) * ease(stair) - out.body.at[1];
    out
}
/// The least of `HALF` moments before and after, `apart` from each other,
/// averaged over as many again.
fn evened<const HALF: usize, const ALL: usize>(at: f64, apart: f64, height: &dyn Fn(f64) -> f64) -> f64 {
    let near: [f64; ALL] = std::array::from_fn(|i| height(at + (i as f64 - 2. * HALF as f64) * apart));
    let (mut sum, mut all) = (0., 0.);
    for (i, w) in near.windows(2 * HALF + 1).enumerate() {
        let share = HALF as f64 + 1. - (i as f64 - HALF as f64).abs();
        sum += share * w.iter().copied().fold(f64::MAX, f64::min);
        all += share;
    }
    sum / all
}
/// The body `part` of the way from between the first two marks to between the
/// last two. As far along as on the path, but round a corner it stays over
/// the feet, which cut that.
fn over_feet(on: Spot, [a, b, c]: [Spot; 3], part: f64) -> Spot {
    let (before, after) = (0.5 * (1. - part) * (1. - part), 0.5 * part * part);
    let turn = |s: &Spot| seoul_math::atan2(sin(s.yaw - b.yaw), cos(s.yaw - b.yaw));
    let at = |i: usize| b.at[i] + before * (a.at[i] - b.at[i]) + after * (c.at[i] - b.at[i]);
    Spot { at: [at(0), on.at[1], at(2)], yaw: b.yaw + before * turn(&a) + after * turn(&c) }
}
fn pow2(v: f64) -> f64 {
    v * v
}
fn moment(build: &Build, beats: f64, marks: &Marks, path: &dyn Fn(f64) -> Spot) -> Walk {
    let n = marks.steps() as f64;
    let u = beats.clamp(0., n + 1.);
    let mark = |k: f64| marks.at(k as i64);
    let length = mark(n);
    let h = build.height;
    let beat = (u.floor() + 1.).min(n + 1.);
    let part = u - (beat - 1.);
    let body = over_feet(path(marks.body(u)), [beat - 2., beat - 1., beat].map(|k| path(mark(k))), part);
    let to_body = Turn::y(-body.yaw);
    let foot = |side: usize| {
        let s = if side == 0 { 1. } else { -1. };
        // The left foot takes the odd beats.
        let mine = (beat as i64 % 2 == 1) == (side == 0);
        let swinging = if mine { ((part - 0.10) / 0.80).clamp(0., 1.) } else { 0. };
        // Where it stood last and where it goes.
        let (from, to) = if mine { (mark(beat - 2.), mark(beat)) } else { (mark(beat - 1.), mark(beat - 1.)) };
        let (a, b) = (path(from), path(to));
        let side_of = |p: &Spot| add(p.at, Turn::y(p.yaw).apply([s * 0.066 * h, 0., 0.]));
        let (pa, pb) = (side_of(&a), side_of(&b));
        let on = ease(swinging);
        let mut at = mix(pa, pb, on);
        // Up the riser before going forward, and down only after.
        let rise = pb[1] - pa[1];
        at[1] = pa[1] + rise * if rise > 0. { ease(swinging * 1.8) } else { ease((swinging - 0.45) / 0.55) };
        let stride = ((to - from) / (0.8 * build.hip())).min(1.);
        at[1] += h * stride * 0.030 * sin(PI * swinging);
        // Heel up at the end of a stance, toes up before the heel lands.
        let step = |from: f64, to: f64| ((path(to).at[1] - path(from).at[1]).abs() / 0.05).min(1.);
        let (came, goes) = if mine {
            let s = (rise.abs() / 0.05).min(1.);
            (s, s)
        } else {
            (step(mark(beat - 3.), from), step(from, mark(beat + 1.)))
        };
        let push = if mine { 1. - ease(swinging / 0.55) } else { 0. };
        let peel = if mine && beat <= 1. { ease(part / 0.30) } else if mine { ease(part / 0.10) * 0.35 + 0.65 } else { 0.65 * ease((part - 0.45) / 0.55) };
        // A foot that will not leave again stays flat.
        let leaves = if mine { from < length - 1e-6 && to > from } else { from + 1e-6 < length };
        let last = beat > n || to >= length - 1e-6 && mine && part > 0.5;
        let strike = if mine { ease((swinging - 0.55) / 0.45) } else { 1. - ease(part / 0.14) };
        let landing = if last || beat <= 1. && !mine { 0. } else { strike };
        let heel = if leaves { 0.62 * if mine { peel * push } else { peel } * (1. - 0.45 * goes) } else { 0. };
        // The heel goes on up once the toes are off, which bends the knee to
        // some 55 degrees, but not in the step that brings the feet together.
        let kick = if mine && to < length - 1e-6 { 0.65 * stride * (1. - 0.6 * came) * pow2(sin(PI * (swinging / 0.62).min(1.))) } else { 0. };
        let pitch = kick + heel - 0.30 * landing * (1. - came) * if mine { 1. } else { ease(1. - part / 0.14) };
        let yaw = {
            let turn = b.yaw - a.yaw;
            a.yaw + seoul_math::atan2(sin(turn), cos(turn)) * on
        };
        let ankle = scale(sub(REST[leg(0, FOOT)], [REST[leg(0, FOOT)][0], 0., 0.]), h);
        let pivot = if pitch > 0. {
            [0., 0.012 * h, REST[leg(0, TOES)][2] * h]
        } else {
            [0., 0.004 * h, -0.062 * h]
        };
        let raised = add(pivot, Turn::x(pitch).apply(sub(ankle, pivot)));
        let place = add(at, Turn::y(yaw).apply(raised));
        Foot { at: to_body.apply(sub(place, body.at)), yaw: yaw - body.yaw + s * 0.09, pitch, toes: if mine && swinging > 0. { pitch.max(0.) * (1. - on) } else { pitch.max(0.) } }
    };
    let feet = [foot(0), foot(1)];
    let pace = (u.min(n + 1. - u) / 0.9).clamp(0., 1.);
    let swing = (feet[0].at[2] - feet[1].at[2]) / (1.5 * build.hip());
    let odd = if beat as i64 % 2 == 1 { -1. } else { 1. };
    let under = |k: f64| 0.5 * (path(mark(k - 1.)).at[1] + path(mark(k)).at[1]);
    let (a, b) = (under(beat - 1.), under(beat));
    let ground = a + (b - a) * part - body.at[1];
    Walk { body, feet, swing: swing.clamp(-1., 1.), weight: odd * sin(PI * part) * pace, pace, ground, hips: 0., stair: 0. }
}

/// How somebody carries the arms while walking.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carriage {
    /// How far the arms swing, 1 for most.
    pub arms: f64,
    /// Lean of the back.
    pub stoop: f64,
}

/// A foot with its heel up over the same ball.
pub fn heel(build: &Build, foot: &Foot, pitch: f64) -> Foot {
    let h = build.height;
    let arm = [0., (REST[leg(0, FOOT)][1] - 0.012) * h, -REST[leg(0, TOES)][2] * h];
    let up = |pitch: f64| Turn::y(foot.yaw).after(&Turn::x(pitch)).apply(arm);
    let at = add(sub(foot.at, up(foot.pitch)), up(pitch));
    Foot { at, pitch, toes: foot.toes + pitch - foot.pitch, ..*foot }
}
/// A foot left behind comes up on its ball until the leg reaches it.
fn follow(build: &Build, foot: &Foot, hip: V3, reach: f64) -> Foot {
    let far = |f: &Foot| rig::length(sub(f.at, hip));
    if far(foot) <= reach {
        return *foot;
    }
    let (mut a, mut b) = (foot.pitch, 1.25);
    for _ in 0..24 {
        let m = (a + b) / 2.;
        if far(&heel(build, foot, m)) > reach { a = m } else { b = m }
    }
    let mut out = heel(build, foot, b);
    if far(&out) > reach {
        out.at = add(hip, scale(rig::unit(sub(out.at, hip)), reach));
    }
    out
}

/// How far the body leans to the side of and ahead of its place.
fn over(h: f64, w: &Walk) -> (f64, f64) {
    (0.014 * h * w.weight, 0.060 * h * w.pace)
}
/// The hip joints at one moment, as high as both legs allow.
fn rise(build: &Build, w: &Walk) -> f64 {
    let h = build.height;
    let [thigh, shin] = build.shanks();
    // A knee is never quite straight.
    let reach = (thigh + shin) * 0.993;
    let (side, ahead) = over(h, w);
    let joint = |s: f64| side + s * REST[leg(0, 0)][0] * h;
    let top = w.ground + build.hip();
    // As high as the legs allow. One behind may raise its heel.
    let high = |foot: &Foot, s: f64| {
        let behind = ease((ahead - foot.at[2]) / (0.24 * h));
        let foot = heel(build, foot, foot.pitch + (1. - foot.pitch).max(0.) * behind);
        let (dx, dz) = (foot.at[0] - joint(s), foot.at[2] - ahead);
        let high = foot.at[1] + (reach * reach - dx * dx - dz * dz).max(0.04).sqrt();
        // A leg behind that would pull the body down leaves the ground, and
        // one ahead that finds no ground in reach waits for the body.
        high.max(top - 0.045 * h - (1. - behind) * 0.16 * h)
    };
    let (a, b) = (high(&w.feet[0], 1.), high(&w.feet[1], -1.));
    let soft = 0.020 * h;
    let least = |a: f64, b: f64| {
        let q = ((soft - (a - b).abs()) / soft).max(0.);
        a.min(b) - q * q * soft * 0.25
    };
    least(least(a, b), top)
}

/// The body over two feet on the go.
pub fn striding(build: &Build, w: &Walk, c: &Carriage) -> Stance {
    let h = build.height;
    let [thigh, shin] = build.shanks();
    let (side, ahead) = over(h, w);
    let joint = |s: f64| side + s * REST[leg(0, 0)][0] * h;
    let hips = [side, w.hips, ahead];
    let feet = [0, 1].map(|k| {
        let s = if k == 0 { 1. } else { -1. };
        follow(build, &w.feet[k], [joint(s), hips[1], hips[2]], (thigh + shin) * 0.994)
    });
    let turn = 0.09 * w.swing * w.pace;
    let arm = |s: f64| Hold::Hang {
        swing: (0.05 - s * 0.60 * w.swing * c.arms) * w.pace,
        out: 0.03,
        bend: 0.14 + w.pace * (0.20 - s * 0.34 * w.swing * c.arms).max(0.),
    };
    Stance {
        hips,
        pelvis: [0.03 * w.pace, -turn, -0.035 * w.weight],
        trunk: [c.stoop + 0.035 * w.pace, 2.1 * turn, 0.045 * w.weight],
        head: [-0.5 * c.stoop, -turn, -0.01 * w.weight],
        feet,
        knees: [0.05; 2],
        hands: [arm(1.), arm(-1.)],
        fingers: super::hand::Fingers::Loose,
        shrug: 0.,
        load: None,
    }
}

/// A path through points, its corners rounded.
#[derive(Clone, Debug)]
pub struct Route {
    points: Vec<V3>,
    /// Distance of each from the first.
    along: Vec<f64>,
    /// Which way to face at the start and the end instead of ahead.
    pub first: Option<f64>,
    pub last: Option<f64>,
}
impl Route {
    pub fn new(points: Vec<V3>) -> Self {
        let mut along = vec![0.];
        for w in points.windows(2) {
            along.push(along[along.len() - 1] + rig::length(rig::sub(w[1], w[0])));
        }
        Self { points, along, first: None, last: None }
    }
    pub fn length(&self) -> f64 {
        self.along[self.along.len() - 1]
    }
    fn point(&self, d: f64) -> V3 {
        let d = d.clamp(0., self.length());
        let i = self.along[1..].iter().position(|a| d <= *a).unwrap_or(self.points.len() - 2);
        let span = self.along[i + 1] - self.along[i];
        mix(self.points[i], self.points[i + 1], if span > 0. { (d - self.along[i]) / span } else { 0. })
    }
    pub fn at(&self, d: f64) -> Spot {
        let end = self.length();
        let r = 0.32f64.min(d).min(end - d).max(0.);
        let (a, b, c) = (self.point(d - r), self.point(d), self.point(d + r));
        let at = std::array::from_fn(|i| 0.25 * (a[i] + 2. * b[i] + c[i]));
        let (a, c) = (self.point((d - 0.32).max(0.)), self.point((d + 0.32).min(end)));
        let ahead = heading(sub(c, a));
        let turn = |yaw: f64, to: Option<f64>, q: f64| match to {
            Some(to) => {
                let v = to - yaw;
                yaw + seoul_math::atan2(sin(v), cos(v)) * ease(q)
            }
            None => yaw,
        };
        let yaw = turn(ahead, self.first, 1. - d / 0.55);
        Spot { at, yaw: turn(yaw, self.last, 1. - (end - d) / 0.55) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::passengers::rig::Skeleton;

    /// Round a corner and up a stair.
    fn path(d: f64) -> Spot {
        if d < 4. {
            Spot { at: [0., 0., d], yaw: 0. }
        } else {
            let q = d - 4.;
            Spot { at: [q, (q / 0.3).floor().max(0.) * 0.16, 4.], yaw: PI / 2. * ease(q / 0.6) }
        }
    }
    /// The soles of a skeleton: the ball and the heel of each foot.
    fn soles(b: &Build, w: &Walk, k: &Skeleton) -> [[V3; 2]; 2] {
        let out = |v: V3| add(w.body.at, Turn::y(w.body.yaw).apply(v));
        [0, 1].map(|side| {
            let x = REST[leg(side, FOOT)][0];
            [[x, 0.012, 0.125], [x, 0.004, -0.062]].map(|p| out(k.carry(b, leg(side, FOOT), p)))
        })
    }
    #[test]
    fn feet_do_not_slide() {
        for height in [0.72, 0.85, 1., 1.08] {
            let b = Build { height, ..Build::PLAIN };
            // One tread at a time on the stair.
            let short = 0.45 * b.height;
            let step = (4. - short) / ((4. - short) / step_length(&b, 1.3)).round();
            let mut marks: Vec<f64> = (0..).map(|k| k as f64 * step).take_while(|d| *d < 4.01 - short).collect();
            marks.push(4.);
            marks.extend((1..12).map(|j| 4. + (j as f64 + 0.7) * 0.3));
            let marks = Marks::List(&marks);
            let frames = 2000;
            let mut last: Option<[[V3; 2]; 2]> = None;
            let (mut worst, mut jump, mut low, mut bob) = (0f64, 0f64, 0f64, 0f64);
            let mut span = [f64::MAX, 0f64];
            let mut height_before: Option<f64> = None;
            for i in 0..=frames {
                let u = i as f64 / frames as f64 * marks.beats();
                let w = walk(&b, u, &marks, &path);
                let s = striding(&b, &w, &Carriage { arms: 1., stoop: 0. });
                let k = Skeleton::new(&b, &s);
                let now = soles(&b, &w, &k);
                let hips = w.body.at[1] + k.at[rig::PELVIS][1];
                if (1.0..5.).contains(&u) {
                    span = [span[0].min(hips), span[1].max(hips)];
                }
                bob = height_before.map_or(bob, |old| bob.max((hips - old).abs()));
                height_before = Some(hips);
                for side in 0..2 {
                    // The ankle is where the walk wants it, so the legs reach.
                    let miss = rig::length(sub(k.at[leg(side, FOOT)], s.feet[side].at));
                    assert!(miss < 0.004, "{height} {i}: legs fall {miss} m short");
                    let (beat, part) = (u.floor() as i64 + 1, u % 1.);
                    let swinging = (beat % 2 == 1) == (side == 0) && (0.09..0.91).contains(&part);
                    if let Some(old) = last {
                        // The lower of ball and heel is what stands.
                        let end = usize::from(now[side][1][1] < now[side][0][1] - 0.002);
                        let (a, b) = (old[side][end], now[side][end]);
                        let moved = rig::length([b[0] - a[0], 0., b[2] - a[2]]);
                        // One too far behind on a stair has left already.
                        if !swinging && s.feet[side].pitch < 1.2 {
                            worst = worst.max(moved);
                        }
                        jump = jump.max(rig::length(sub(b, a)));
                        low = low.min(b[1]);
                    }
                }
                last = Some(now);
            }
            println!("height {height}: slide {:.2} mm a frame, fastest {:.1} mm, lowest {:.1} mm, hips {:.2} mm, up and down {:.0} mm", worst * 1e3, jump * 1e3, low * 1e3, bob * 1e3, (span[1] - span[0]) * 1e3);
            // A frame here is about 4 ms of walking.
            assert!(worst < 0.0005 && bob < 0.010 && jump < 0.03 && low > -0.02, "{worst} {jump} {low}");
        }
    }
    /// The platform lies 26 mm below the floor of the train.
    #[test]
    fn nobody_crouches_over_the_sill_of_a_door() {
        let b = Build::PLAIN;
        let marks = Marks::even(6.3, step_length(&b, 1.3));
        let mean = |drop: f64| {
            let path = |d: f64| Spot { at: [0., drop * ((d - 2.8) / 0.5).clamp(0., 1.), d], yaw: 0. };
            let height = |i: i32| {
                let w = walk(&b, f64::from(i) / 100., &marks, &path);
                w.hips - w.ground
            };
            (250..550).map(height).sum::<f64>() / 300.
        };
        let flat = mean(0.);
        for drop in [-0.026, 0.026] {
            let hips = mean(drop);
            assert!(hips > flat - 0.012, "{drop}: hips at {hips:.3} m, {flat:.3} m on the flat");
        }
    }
    /// Out of a door and off to the side.
    #[test]
    fn the_body_stays_over_the_feet_round_a_corner() {
        let b = Build::PLAIN;
        for lead in 0..8 {
            let at = 3. + f64::from(lead) * 0.09;
            let way = Route::new(vec![[0., 0., 0.], [0., 0., at], [-4., 0., at]]);
            let marks = Marks::even(way.length(), step_length(&b, 1.3));
            for i in 100..(marks.beats() * 100.) as i32 - 100 {
                let w = walk(&b, f64::from(i) / 100., &marks, &|d| way.at(d));
                let ahead = 0.5 * (w.feet[0].at[2] + w.feet[1].at[2]);
                let left = 0.5 * (w.feet[0].at[0] + w.feet[1].at[0]);
                assert!((-0.14..0.14).contains(&ahead) && left.abs() < 0.14, "corner at {at:.2}, {i}: feet {left:.2} {ahead:.2} m from the body");
            }
        }
    }
    #[test]
    fn a_walk_starts_and_ends_with_the_feet_together() {
        let b = Build::PLAIN;
        for share in [0., 1.] {
            let marks = Marks::even(3., 0.7);
            let w = walk(&b, share * marks.beats(), &marks, &|d| Spot { at: [0., 0., d], yaw: 0. });
            assert!((w.body.at[2] - 3. * share).abs() < 1e-9);
            for f in w.feet {
                assert!(f.at[2].abs() < 0.01 && f.pitch.abs() < 0.02 && (f.at[1] - 0.112).abs() < 0.003, "{f:?}");
            }
        }
    }
}

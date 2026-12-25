//! src/scene/derailment.ts: the course of a derailment, worked out once when
//! it begins. The couplers of the train are points joined by links of the
//! length of a car. Points on the rails only brake. Points in the ballast
//! lose speed much faster, so the cars behind push on, and a chain under
//! pressure folds into a zigzag. This is a simple model of that, not a
//! reconstruction of a real accident. Nothing depends on the frame rate, so
//! any moment can be shown again.
use super::bridges::spans;
use super::geometry::random;
use super::rail_ground::rail_decks;
use super::way::{FENCE, Gap, gap_at, outer_axis};
use crate::course::{Course, Frame};
use crate::geom::{Euler, Matrix4, Order, Quaternion, Vector3, v3};
use crate::js;
use crate::lines::{clamp, mix, smoothstep};
use crate::seoul::map::own_decks;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Overspeed,
    Collision,
    Buffer,
}
/// `Derailment` of `src/simulation.ts`, without what does not matter here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Incident {
    pub cause: Cause,
    /// km/h
    pub speed: f64,
    /// Of the middle of the train when it began.
    pub position: f64,
    pub side: f64,
    pub car: usize,
}
/// Heights of the land and of the roofs on it, not finite where unknown.
pub trait Surroundings {
    fn ground(&self, x: f64, z: f64) -> f64;
    fn roof(&self, x: f64, z: f64) -> f64;
    /// Whether trees cover the land there.
    fn woods(&self, _x: f64, _z: f64) -> bool {
        false
    }
    /// Whether the raised bed of other tracks lies there.
    fn yard(&self, _x: f64, _z: f64) -> bool {
        false
    }
    /// How far a coupler may leave the track towards another train, by side.
    fn beside(&self, _d: f64, _side: f64) -> Option<f64> {
        None
    }
    /// Whether a side track lies there.
    fn siding(&self, _x: f64, _z: f64) -> bool {
        false
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blow {
    Derail,
    Crash,
    Break,
    Fall,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Impact {
    pub at: f64,
    pub force: f64,
    pub car: usize,
    pub kind: Blow,
}
/// Where a coach stands: its origin on the rail and its attitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub position: Vector3,
    pub rotation: Quaternion,
}
impl Pose {
    pub fn matrix(&self) -> Matrix4 {
        *Matrix4::new().compose(self.position, self.rotation, v3(1., 1., 1.))
    }
    /// A point of the car in the world.
    pub fn point(&self, x: f64, y: f64, z: f64) -> Vector3 {
        *v3(x, y, z).apply_quaternion(self.rotation).add(self.position)
    }
}
/// How far each end of a car is crushed, from 0 to 1 and in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Damage {
    pub front: f64,
    pub rear: f64,
    pub short: f64,
    pub side: f64,
    pub force: f64,
}

#[derive(Clone, Copy)]
struct Limits {
    left: f64,
    right: f64,
    deck: bool,
    closed: bool,
    /// Where the level ground beside the tracks ends, left and right.
    verge: [f64; 2],
}
const TICK: f64 = 1. / 120.;
const EVERY: usize = 2;
const CELL: f64 = 10.;
const FOLD: f64 = 1.48;
fn unit(x: f64) -> f64 {
    js::min(1., js::max(0., x))
}
fn flat(x: f64, z: f64) -> f64 {
    js::or((x * x + z * z).sqrt(), 1.)
}

/// On a viaduct or a bridge.
pub fn elevated(c: &Course, d: f64) -> bool {
    // The decks stand along the course the scene is laid out on.
    let (c, d) = c.track.lane.as_ref().map_or((c, d), |lane| (&*lane.course, lane.reference(d)));
    rail_decks(c).iter().any(|s| d > s.a && d < s.z) || spans(c).iter().any(|s| d > s.a && d < s.b)
}
/// Both shoulders of rail_ground.rs, whichever is higher: metres beyond the
/// outermost track and the height above its rails.
const SHOULDER: [[f64; 2]; 8] = [[2.5, -0.48], [8.1, -4.58], [9.1, -4.63], [14.5, -10.4], [15.5, -10.48], [22.5, -17.], [28.9, -25.], [30.9, -36.]];
/// What carries the tracks, above the ground of the land.
pub struct Embankment {
    deck: bool,
    p: Frame,
    low: f64,
    high: f64,
    /// Nothing carries the space between two tracks that part onto decks or
    /// banks of their own.
    split: bool,
}
impl Embankment {
    pub fn new(c: &Course, d: f64) -> Self {
        let sign = c.layout_sign(d);
        let (a, b) = (outer_axis(c, d, -1.) * sign, outer_axis(c, d, 1.) * sign);
        Self { deck: elevated(c, d), p: c.frame(d), low: js::min(a, b), high: js::max(a, b), split: own_decks(c, d) }
    }
    /// For something at the height `y`: there is room under a high viaduct.
    pub fn top(&self, x: f64, y: f64, z: f64) -> f64 {
        let p = &self.p;
        let lateral = (z - p.z) * p.dx - (x - p.x) * p.dz;
        let outside = js::max(self.low - lateral, lateral - self.high);
        let own = [0., self.low, self.high].map(|x| js::abs(lateral - x)).into_iter().fold(f64::INFINITY, js::min);
        let off = if self.split { own } else { outside };
        if self.deck {
            return if off <= 3.4 && p.y - y < 6.5 { p.y } else { f64::NEG_INFINITY };
        }
        if off <= SHOULDER[0][0] {
            return p.y + SHOULDER[0][1];
        }
        for w in SHOULDER.windows(2) {
            let ([u, h], [v, k]) = (w[0], w[1]);
            if off <= v {
                return p.y + h + (k - h) * (off - u) / (v - u);
            }
        }
        f64::NEG_INFINITY
    }
}

/// How far the couplers may stray at a point of the track. Structures and
/// buildings hold the train back.
fn limits(c: &Course, d: f64, around: &dyn Surroundings) -> Limits {
    let station = c.nearest(d);
    if c.tunnel(d) || (station.d - d).abs() < station.half + 8. {
        return Limits { left: 0.34, right: 0.34, deck: false, closed: true, verge: [3.2; 2] };
    }
    let p = c.frame(d);
    let gap = gap_at(c, d) * c.layout_sign(d);
    let verge = [3.2 + js::max(0., -gap), 3.2 + js::max(0., gap)];
    let mut out = Limits { left: 10.5, right: 10.5, deck: false, closed: false, verge };
    for side in [-1., 1.] {
        let mut room = 10.5;
        let at = |offset: f64| (p.x - p.dz * side * offset, p.z + p.dx * side * offset);
        let (x, z) = at(6.);
        let near = around.ground(x, z);
        if near.is_finite() {
            // The parapets of a viaduct hold the cars. A bank only slows
            // them down.
            if p.y - near > 8. || p.y - near > 1.6 && elevated(c, d) {
                room = 1.6;
                out.deck = true;
            } else if near - p.y > 1.1 {
                room = 2.9;
            }
        }
        let mut offset = 4.;
        while offset <= 12. && room > offset - 2.4 {
            let (x, z) = at(offset);
            if around.roof(x, z) > p.y {
                room = js::max(0.9, offset - 2.4);
            }
            offset += 2.;
        }
        room = js::min(room, js::max(0.4, around.beside(d, side).unwrap_or(room)));
        if side < 0. { out.left = room } else { out.right = room }
        for offset in [5., 8., 11.] {
            let (x, z) = at(offset);
            if around.siding(x, z) {
                let edge = &mut out.verge[usize::from(side > 0.)];
                *edge = js::max(*edge, offset + 3.);
            }
        }
    }
    out
}

/// Where the bogies come to lie beside the rails.
fn bed(f: &Frame, r: &Limits, x: f64, z: f64, side: f64, around: &dyn Surroundings) -> f64 {
    let low = f.y - 0.33;
    let earth = if r.closed || r.deck { f64::NAN } else { around.ground(x, z) };
    if !earth.is_finite() {
        return low;
    }
    let reach = side.abs();
    let bank = clamp(earth + 0.02, f.y - 0.4 - js::max(0., reach - r.verge[usize::from(side >= 0.)]) * 0.62, f.y + 0.7);
    mix(low, bank, smoothstep(2.1, 5.4, reach))
}

/// One coupler, or the middle of the broken car.
#[derive(Clone, Copy)]
struct Joint {
    d: f64,
    x: f64,
    y: f64,
    z: f64,
    vx: f64,
    vy: f64,
    vz: f64,
    /// Before the step.
    px: f64,
    pz: f64,
    /// Height of what lies beneath.
    bed: f64,
    /// How far the middle of a car holds it up.
    lift: f64,
    off: bool,
    lat: f64,
    noise: f64,
    /// Length of the link to the next one, and how much of it is crushed.
    rest: f64,
    crushed: f64,
    span: f64,
    frame: Frame,
    room: Limits,
}
#[derive(Clone, Copy, Default)]
struct Lean {
    roll: f64,
    spin: f64,
    toppled: f64,
    landed: bool,
    bent: f64,
}
struct Blows {
    list: Vec<Impact>,
    last: usize,
    middle: Option<usize>,
}
impl Blows {
    fn car(&self, j: usize) -> usize {
        if self.middle.is_none_or(|m| j < m) { j } else { j - 1 }
    }
    fn crash(&mut self, at: f64, force: f64, j: usize, kind: Blow) {
        let car = self.car(j).min(self.last);
        // One blow is heard and seen once.
        if force > 0.12 && !self.list.iter().any(|k| k.car == car && k.kind == kind && at - k.at < 0.5) {
            self.list.push(Impact { at, force: unit(force), car, kind });
        }
    }
}
/// x, y, z, yaw, pitch and roll.
type Row = [f64; 6];
struct Run {
    time: f64,
    poses: Vec<Row>,
    impacts: Vec<Impact>,
    joints: Vec<Joint>,
    leans: Vec<Lean>,
    strength: f64,
    middle: Option<usize>,
}
fn kink(p: &[Joint], j: usize) -> f64 {
    if j == 0 || j >= p.len() - 1 {
        return 0.;
    }
    let (ax, az) = (p[j - 1].x - p[j].x, p[j - 1].z - p[j].z);
    let (bx, bz) = (p[j].x - p[j + 1].x, p[j].z - p[j + 1].z);
    js::atan2(ax * bz - az * bx, ax * bx + az * bz).abs()
}
impl Run {
    /// The coupler in front of a car.
    fn index(&self, i: usize) -> usize {
        if self.middle.is_some_and(|m| i + 1 > m) { i + 1 } else { i }
    }
    fn kink(&self, j: usize) -> f64 {
        kink(&self.joints, j)
    }
}

/// One run of the chain. `split` is a car that breaks in the middle, and when.
fn run(c: &Course, incident: &Incident, area: &mut dyn FnMut(f64) -> Limits, around: &dyn Surroundings, split: Option<(usize, f64)>) -> Run {
    let count = c.line.train.count as usize;
    let length = c.length_of_car;
    let v0 = incident.speed / 3.6;
    let strength = unit(v0 / 31.);
    let blocked = incident.cause != Cause::Overspeed;
    let rng = random(7919. + js::round(incident.position * 10.) + incident.car as f64 * 37.);
    let front = incident.position + c.half_train;
    // The middle of the broken car is one more point.
    let n = count + 1 + split.is_some() as usize;
    let middle = split.map(|(car, _)| car + 1);
    let broken = split.map_or(f64::INFINITY, |s| s.1);
    let mut p: Vec<Joint> = vec![];
    let mut at = front;
    for j in 0..n {
        let f = c.frame(at);
        let span = if middle.is_some_and(|m| j + 1 == m || j == m) { length / 2. } else { length };
        p.push(Joint {
            d: at,
            x: f.x,
            y: f.y,
            z: f.z,
            vx: f.dx * v0,
            vy: 0.,
            vz: f.dz * v0,
            px: f.x,
            pz: f.z,
            bed: f.y,
            lift: 0.,
            off: false,
            lat: 0.,
            noise: 0.6 + 0.4 * rng.next(),
            rest: span,
            crushed: 0.,
            span,
            room: area(at),
            frame: f,
        });
        at = c.shift(at, -span);
    }
    let mut leans = vec![Lean::default(); count];
    for (i, lean) in leans.iter_mut().enumerate() {
        lean.roll = c.coach(c.car(incident.position, i as f64)).roll;
    }
    let mut blows = Blows { list: vec![], last: count - 1, middle };
    let leave = |p: &mut [Joint], blows: &mut Blows, j: usize, t: f64| {
        if p[j].off {
            return;
        }
        let q = &mut p[j];
        q.off = true;
        let f = c.frame(q.d);
        let sign = incident.side * if blows.car(j) % 2 == 1 { -1. } else { 1. };
        let kick = sign * q.noise * (0.35 + v0 * if blocked { 0.13 } else { 0.085 });
        q.vx -= f.dz * kick;
        q.vz += f.dx * kick;
        blows.crash(t, 0.25 + 0.5 * strength, j, Blow::Derail);
    };
    // Which points start off the rails: both ends of the first affected car.
    let hit = incident.car.min(count - 1);
    let first = if middle.is_some_and(|m| hit >= m) { hit + 1 } else { hit };
    let origin = p[first].d;
    leave(&mut p, &mut blows, first, 0.);
    leave(&mut p, &mut blows, (n - 1).min(first + 1), 0.);
    let wall = origin + if blocked { 0.25 + 0.03 * v0 } else { f64::INFINITY };
    let mut poses: Vec<Row> = vec![];
    let mut headings: Vec<Option<f64>> = vec![None; count + 1];
    let mut record = |p: &[Joint], leans: &[Lean]| {
        let mut body = |a: usize, car: usize, share: f64, slot: usize| {
            let (a, b) = (&p[a], &p[a + 1]);
            let (dx, dy, dz) = (a.x - b.x, a.y - b.y, a.z - b.z);
            let mut yaw = js::atan2(-dx, -dz);
            if let Some(old) = headings[slot] {
                while yaw - old > js::PI {
                    yaw -= 2. * js::PI;
                }
                while yaw - old < -js::PI {
                    yaw += 2. * js::PI;
                }
            }
            headings[slot] = Some(yaw);
            // The origin of the whole car, whichever part this is.
            let u = 0.5 + share;
            poses.push([a.x - dx * u, a.y - dy * u, a.z - dz * u, yaw, js::atan2(dy, flat(dx, dz)), leans[car].roll]);
        };
        for i in 0..count {
            match split {
                Some((car, _)) if i == car => body(i, i, 0.5, i),
                Some((car, _)) if i > car => body(i + 1, i, 0., i),
                _ => body(i, i, 0., i),
            }
        }
        match split {
            Some((car, _)) => body(car + 1, car, -0.5, count),
            None => poses.push([0.; 6]),
        }
    };
    record(&p, &leans);
    let mut time = 0.;
    for step in 1..=js::round(10. / TICK) as usize {
        time = step as f64 * TICK;
        let late = 1. + js::max(0., time - 5.5) * 0.7;
        for (j, q) in p.iter_mut().enumerate() {
            let v = (q.vx * q.vx + q.vz * q.vz).sqrt();
            let across = if v != 0. { (q.vz * q.frame.dx - q.vx * q.frame.dz).abs() / v } else { 0. };
            let drag = (if q.off { (if j == first { 8.4 } else { 3.6 }) + 2.2 * across } else { 0.9 }) * late;
            let k = if v > 0. { js::max(0., 1. - drag * TICK / v) } else { 0. };
            (q.px, q.pz) = (q.x, q.z);
            q.x += q.vx * k * TICK;
            q.z += q.vz * k * TICK;
        }
        for j in 0..n - 1 {
            let (dx, dz) = (p[j].x - p[j + 1].x, p[j].z - p[j + 1].z);
            let q = &mut p[j];
            let short = q.rest - (dx * dx + dz * dz).sqrt();
            let most = (0.12 + 1.05 * strength) * if q.span < length { 0.5 } else { 1. };
            if short > 0.012 && q.crushed < most {
                // The ends of the cars give way before the chain does.
                let give = js::min(short * 0.55, most - q.crushed);
                q.crushed += give;
                q.rest -= give;
            }
        }
        for _ in 0..18 {
            for j in 0..n - 1 {
                let (dx, dz) = (p[j].x - p[j + 1].x, p[j].z - p[j + 1].z);
                let now = flat(dx, dz);
                let by = 0.5 * (now - p[j].rest) / now;
                p[j].x -= dx * by;
                p[j].z -= dz * by;
                p[j + 1].x += dx * by;
                p[j + 1].z += dz * by;
            }
            for j in 1..n - 1 {
                // Two cars never fold shut, and a whole car does not bend at all.
                let stiff = Some(j) == middle && time < broken;
                let (dx, dz) = (p[j - 1].x - p[j + 1].x, p[j - 1].z - p[j + 1].z);
                let now = flat(dx, dz);
                let full = p[j - 1].rest + p[j].rest;
                let least = if stiff { full } else { full * FOLD * 0.5 };
                if now >= least {
                    continue;
                }
                let by = 0.5 * (least - now) / now;
                p[j - 1].x += dx * by;
                p[j - 1].z += dz * by;
                p[j + 1].x -= dx * by;
                p[j + 1].z -= dz * by;
                if stiff {
                    p[j].x = (p[j - 1].x + p[j + 1].x) / 2.;
                    p[j].z = (p[j - 1].z + p[j + 1].z) / 2.;
                }
            }
            for (j, q) in p.iter_mut().enumerate() {
                let f = &q.frame;
                let (ex, ez) = (q.x - f.x, q.z - f.z);
                let mut along = ex * f.dx + ez * f.dz;
                let mut side = ez * f.dx - ex * f.dz;
                if j == first && q.d + along > wall {
                    along = wall - q.d;
                }
                side = if q.off { clamp(side, -q.room.left, q.room.right) } else { 0. };
                q.x = f.x + f.dx * along - f.dz * side;
                q.z = f.z + f.dz * along + f.dx * side;
            }
        }
        let mut fastest: f64 = 0.;
        for j in 0..n {
            let q = &mut p[j];
            let f = q.frame;
            q.d += (q.x - f.x) * f.dx + (q.z - f.z) * f.dz;
            let f = c.frame(q.d);
            q.frame = f;
            if !q.off {
                (q.x, q.z) = (f.x, f.z);
            }
            let side = (q.z - f.z) * f.dx - (q.x - f.x) * f.dz;
            q.lat = side;
            q.room = area(q.d);
            let (mut u, mut w) = ((q.x - q.px) / TICK, (q.z - q.pz) / TICK);
            let v = (u * u + w * w).sqrt();
            if v > v0 {
                u *= v0 / v;
                w *= v0 / v;
            }
            let change = (u - q.vx).abs() + (w - q.vz).abs();
            if q.off && change > 1.6 {
                blows.crash(time, (change - 1.1) / 9. * (0.45 + 0.55 * strength), j, Blow::Crash);
            }
            // A chain that is still straight would stop dead behind the first
            // car. Its cars give a little, so the rear keeps pushing until it
            // folds.
            let push = q.vx * f.dx + q.vz * f.dz - if blocked { 15. } else { 7. } * TICK;
            let now = u * f.dx + w * f.dz;
            if j > first && push > now && push > 0. {
                u += f.dx * (push - now) * 0.985;
                w += f.dz * (push - now) * 0.985;
            }
            (q.vx, q.vz) = (u, w);
            fastest = js::max(fastest, (u * u + w * w).sqrt());
            // The rest follow over the torn track, or are pulled off by a
            // neighbour.
            let torn = !blocked && j > first && (p[j].d - origin).abs() < 1.5;
            if !p[j].off
                && v > 3.5
                && (torn || j > 0 && p[j - 1].lat.abs() > 0.95 || j < n - 1 && p[j + 1].lat.abs() > 0.95)
            {
                leave(&mut p, &mut blows, j, time);
            }
            let q = &mut p[j];
            if !q.off {
                q.y = f.y;
                continue;
            }
            if step % 6 == j % 6 {
                q.bed = bed(&f, &q.room, q.x, q.z, side, around);
            }
            let under = q.bed + q.lift;
            q.vy -= 9.8 * TICK;
            // Sleepers and rails under the wheels.
            if v > 2. && q.y - under < 0.03 {
                q.vy += q.noise * 0.42 * js::min(1., v / 12.) * if rng.next() > 0.93 { 1. } else { 0. };
            }
            q.y += q.vy * TICK;
            if q.y < under {
                if q.vy < -1.9 {
                    blows.crash(time, -q.vy / 9., j, Blow::Fall);
                }
                q.y = under;
                q.vy *= -0.2;
            }
        }
        // A car is stiff. Over the edge of a bank its middle lies on the edge
        // and holds the end up, or the ballast would come through the floor.
        if step % 6 == 0 {
            p.iter_mut().for_each(|q| q.lift = 0.);
            for j in 0..n - 1 {
                let (q, r) = (p[j], p[j + 1]);
                if !q.off && !r.off {
                    continue;
                }
                for u in [0.25, 0.5, 0.75] {
                    let at = mix(q.d, r.d, u);
                    let f = c.frame(at);
                    let (x, z) = (mix(q.x, r.x, u), mix(q.z, r.z, u));
                    let crest = bed(&f, &area(at), x, z, (z - f.z) * f.dx - (x - f.x) * f.dz, around);
                    let height = |j: usize| if p[j].off { p[j].bed + p[j].lift } else { p[j].y };
                    let need = crest - mix(height(j), height(j + 1), u);
                    if need <= 0. {
                        continue;
                    }
                    let (a, b) = (if q.off { 1. - u } else { 0. }, if r.off { u } else { 0. });
                    let k = need / (a * a + b * b);
                    p[j].lift += k * a;
                    p[j + 1].lift += k * b;
                }
            }
        }
        for i in 0..count {
            let (a, b) = match split {
                Some((car, _)) if i == car => (i, i + 2),
                Some((car, _)) if i > car => (i + 1, i + 2),
                _ => (i, i + 1),
            };
            let (p, q) = (&p[a], &p[b]);
            let (f, r) = (&p.frame, &p.room);
            let centre = (p.lat + q.lat) / 2.;
            let slide = ((p.vz + q.vz) * f.dx - (p.vx + q.vx) * f.dz) / 2.;
            let loose = p.off || q.off;
            let free = loose && !r.closed && !r.deck && strength > if i > 0 { 0.6 } else { 0.82 };
            if leans[i].toppled == 0.
                && free
                && centre.abs() > 2.4
                && slide.abs() > 2.7
                && leans.iter().filter(|l| l.toppled != 0.).count() < 3
            {
                leans[i].toppled = js::sign(slide);
            }
            let l = &mut leans[i];
            let fallen = l.toppled != 0.;
            let rest = if loose {
                -js::sign(centre) * js::min(if r.closed { 0.05 } else { 0.17 }, centre.abs() * if r.closed { 0.12 } else { 0.055 })
            } else {
                f.roll
            };
            let target = if fallen { -l.toppled * 1.36 } else { rest };
            let w = if fallen { 2.7 } else { 6.2 };
            let before = l.roll;
            l.spin += ((target - l.roll) * w * w - if fallen { 1.15 } else { 0.75 } * w * l.spin) * TICK;
            l.roll += l.spin * TICK;
            if fallen && l.roll.abs() > 1.36 {
                if before.abs() < 1.36 && !l.landed {
                    l.landed = true;
                    blows.crash(time, 0.45 + 0.5 * strength, a, Blow::Fall);
                }
                l.roll = -l.toppled * 1.36;
                l.spin *= -0.15;
            }
        }
        match middle {
            None => {
                for i in 1..count.saturating_sub(1) {
                    if leans[i].bent == 0. && kink(&p, i) + kink(&p, i + 1) > 0.62 {
                        leans[i].bent = time;
                    }
                }
            }
            Some(m) => {
                if time >= broken && time - TICK < broken {
                    blows.crash(time, 0.6 + 0.4 * strength, m, Blow::Break);
                }
            }
        }
        if step % EVERY == 0 {
            record(&p, &leans);
            if time > 2.4 && fastest < 0.12 {
                break;
            }
        }
    }
    Run { time, poses, impacts: blows.list, joints: p, leans, strength, middle }
}

/// A derailment from its first moment until everything has come to rest.
#[derive(Clone, Debug, PartialEq)]
pub struct Wreck {
    pub duration: f64,
    pub impacts: Vec<Impact>,
    pub damage: Vec<Damage>,
    /// The car that breaks in two, and when.
    pub broken: Option<usize>,
    pub breaks: f64,
    pub strength: f64,
    /// In a tunnel or a station the train stays between the walls.
    pub closed: bool,
    /// Which cars have left the rails.
    pub loose: Vec<bool>,
    pub cars: usize,
    /// Of a car, in metres.
    pub width: f64,
    poses: Vec<Row>,
    start: Vec<[f64; 5]>,
}
impl Wreck {
    pub fn new(c: &Course, incident: &Incident, around: &dyn Surroundings) -> Self {
        let count = c.line.train.count as usize;
        let mut cells: HashMap<i64, Limits> = HashMap::new();
        let mut area = |d: f64| {
            let k = (d / CELL).floor();
            *cells.entry(k as i64).or_insert_with(|| limits(c, (k + 0.5) * CELL, around))
        };
        let mut best = run(c, incident, &mut area, around, None);
        let (mut broken, mut breaks) = (None, 0.);
        // The car bent most between its neighbours is the one that gives way.
        if best.strength > 0.58 && count > 3 {
            let mut most = 0.62;
            for i in 1..count - 1 {
                let bend = best.kink(i) + best.kink(i + 1) + best.joints[i].crushed * 0.2;
                if bend > most {
                    most = bend;
                    broken = Some(i);
                }
            }
            if let Some(car) = broken {
                breaks = clamp(js::or(best.leans[car].bent, 1.4), 0.7, best.time * 0.7);
                best = run(c, incident, &mut area, around, Some((car, breaks)));
            }
        }
        let hit = incident.car.min(count - 1);
        let ends = |i: usize| {
            let a = best.index(i);
            (a, a + if broken == Some(i) { 2 } else { 1 })
        };
        let s = best.strength;
        let damage = (0..count).map(|i| {
            let (a, b) = ends(i);
            let short = best.joints[a].crushed + if broken == Some(i) { best.joints[a + 1].crushed } else { 0. };
            let nose = match incident.cause {
                _ if i != hit => 0.,
                Cause::Overspeed => 0.12 + 0.42 * s,
                _ => 0.3 + 0.7 * s,
            };
            let front = unit(nose + best.kink(a) * 0.62 * s + short * 0.42);
            let rear = unit(best.kink(b) * 0.62 * s + short * 0.42);
            let side = js::or(js::sign(best.joints[a].lat + best.joints[b].lat), incident.side);
            Damage { front, rear, short, side, force: js::max(front, rear) }
        });
        let damage = damage.collect();
        let loose = (0..count).map(|i| best.joints[ends(i).0].off || best.joints[ends(i).1].off).collect();
        // The couplers lie on the track, the bogies too. Close the small gap
        // between the two ways of placing a car while the slide begins.
        let start = (0..=count).map(|i| {
            let Some(car) = (if i == count { broken } else { Some(i) }) else { return [0.; 5] };
            let p = c.coach(c.car(incident.position, car as f64));
            let o = &best.poses[i];
            let turn = p.yaw - o[3];
            [p.x - o[0], p.y - o[1], p.z - o[2], turn - 2. * js::PI * js::round(turn / (2. * js::PI)), p.pitch - o[4]]
        });
        let start = start.collect();
        let mut impacts = best.impacts;
        impacts.sort_by(|a, b| a.at.total_cmp(&b.at));
        Self {
            duration: js::max(3.6, js::round((best.time + 1.4) * 10.) / 10.),
            impacts,
            damage,
            broken,
            breaks,
            strength: s,
            closed: area(incident.position + c.half_train).closed,
            loose,
            cars: count,
            width: c.line.train.width,
            poses: best.poses,
            start,
        }
    }
    /// Car `i`, or the rear part of the broken one at `i` = the number of
    /// cars. `width` lifts a car lying on its side out of the ground.
    /// The fences beside the track which the cars have run down in the end.
    pub fn trampled(&self, c: &Course, start: f64, width: f64) -> Vec<Gap> {
        let mut out = vec![];
        for i in 0..if self.closed { 0 } else { self.bodies() } {
            let pose = self.pose(i, 99., width);
            let mut at = c.car(start, i as f64);
            for _ in 0..6 {
                let q = c.frame(at);
                at += (pose.position.x - q.x) * q.dx + (pose.position.z - q.z) * q.dz;
            }
            let (q, sign) = (c.frame(at), c.layout_sign(at));
            let (mut low, mut high) = (0., 0.);
            let mut reach = [f64::NEG_INFINITY; 2];
            for [u, v] in [[1., 1.], [-1., 1.], [1., -1.], [-1., -1.]] {
                let corner = *v3(u * width / 2., 0., v * c.length_of_car / 2.).apply_quaternion(pose.rotation);
                let (x, z) = (pose.position.x + corner.x - q.x, pose.position.z + corner.z - q.z);
                let (along, lateral) = (x * q.dx + z * q.dz, (z * q.dx - x * q.dz) * sign);
                (low, high) = (js::min(low, along), js::max(high, along));
                reach = [js::max(reach[0], -lateral), js::max(reach[1], lateral)];
            }
            for (reach, side) in reach.into_iter().zip([-1., 1.]) {
                if reach > side * outer_axis(c, at, side) + FENCE - 0.3 {
                    out.push(Gap { side, a: at + low - 1., z: at + high + 1. });
                }
            }
        }
        out
    }
    pub fn pose(&self, i: usize, elapsed: f64, width: f64) -> Pose {
        let bodies = self.cars + 1;
        let last = (self.poses.len() / bodies - 1) as f64;
        let f = clamp(elapsed / (TICK * EVERY as f64), 0., last);
        let k = js::min(last - 1., f.floor());
        let t = f - k;
        let o = k as usize * bodies + i;
        let (p, q, s) = (&self.poses[o], &self.poses[o + bodies], &self.start[i]);
        let at = |n: usize| mix(p[n], q[n], t);
        let ease = 1. - smoothstep(0., 0.45, elapsed);
        let roll = at(5);
        let lift = width * 0.5 * js::sin(roll).abs() * unit((roll.abs() - 0.2) * 2.);
        let turn = Euler::ordered(at(4) + s[4] * ease, at(3) + s[3] * ease, roll, Order::YXZ);
        Pose {
            position: v3(at(0) + s[0] * ease, at(1) + s[1] * ease + lift, at(2) + s[2] * ease),
            rotation: *Quaternion::default().set_from_euler(turn),
        }
    }
    /// All parts there are: the cars, then the rear of the broken one.
    pub fn bodies(&self) -> usize {
        self.cars + self.broken.is_some() as usize
    }
}

/// Share of the mains that still lights the train: it flickers and fails.
pub fn mains(elapsed: f64) -> f64 {
    const BEAT: [f64; 14] = [0.12, 1., 0.05, 0.85, 0.3, 0., 0.7, 0.08, 0.55, 0., 0.34, 0.02, 0.2, 0.];
    if elapsed < 0.16 {
        1.
    } else if elapsed > 1.5 {
        0.
    } else {
        BEAT[(((elapsed - 0.16) / 0.1).floor() as usize).min(BEAT.len() - 1)]
    }
}
/// The few battery lamps that come on after that.
pub fn battery(elapsed: f64) -> f64 {
    smoothstep(1.55, 2.1, elapsed)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::oracle::{Value, check, course};

    /// The even country of scripts/port/cases/scene/derailment.mjs, or none.
    pub struct Country(pub bool);
    impl Surroundings for Country {
        fn ground(&self, x: f64, z: f64) -> f64 {
            if self.0 { 40. + 0.004 * x - 0.003 * z } else { f64::NAN }
        }
        fn roof(&self, x: f64, z: f64) -> f64 {
            if self.0 && (x / 40.).floor() % 7. == 0. && (z / 40.).floor() % 5. == 0. { 90. } else { f64::NEG_INFINITY }
        }
        fn beside(&self, d: f64, side: f64) -> Option<f64> {
            (self.0 && side > 0. && (d / 100.).floor() % 9. == 0.).then_some(2.3)
        }
        fn siding(&self, x: f64, z: f64) -> bool {
            self.0 && ((x + z) / 25.).floor() % 3. == 0.
        }
        fn woods(&self, x: f64, z: f64) -> bool {
            self.0 && ((x - z) / 35.).floor() % 4. == 0.
        }
        fn yard(&self, x: f64, z: f64) -> bool {
            self.0 && ((x + 2. * z) / 28.).floor() % 6. == 0.
        }
    }
    pub fn incident(v: &Value) -> Incident {
        Incident {
            cause: match v["cause"].text() {
                "overspeed" => Cause::Overspeed,
                "collision" => Cause::Collision,
                _ => Cause::Buffer,
            },
            speed: v["speed"].num(),
            position: v["position"].num(),
            side: v["side"].num(),
            car: v["car"].num() as usize,
        }
    }
    #[test]
    fn trains_fold_up_like_on_the_web() {
        check("scene/derailment", |_, input| {
            let c = course(input);
            let runs = input["runs"].list().iter().map(|r| {
                let w = Wreck::new(&c, &incident(r), &Country(r["country"].bool()));
                let mut poses = vec![];
                for t in input["times"].nums() {
                    for i in 0..w.bodies() {
                        let p = w.pose(i, t, 3.12);
                        poses.push(Value::List(vec![p.position.into(), p.rotation.into()]));
                    }
                }
                let kind = |k: Blow| format!("{k:?}").to_lowercase();
                let blows = w.impacts.iter().map(|k| Value::List(vec![k.at.into(), k.force.into(), k.car.into(), kind(k.kind).into()]));
                let damage = w.damage.iter().map(|d| Value::F64(vec![d.front, d.rear, d.short, d.side, d.force]));
                let gaps = w.trampled(&c, r["position"].num(), 3.12);
                Value::object([
                    ("gaps", Value::List(gaps.iter().map(|g| Value::List(vec![g.side.into(), g.a.into(), g.z.into()])).collect())),
                    ("duration", w.duration.into()),
                    ("broken", w.broken.map_or(-1., |b| b as f64).into()),
                    ("breaks", w.breaks.into()),
                    ("closed", w.closed.into()),
                    ("loose", Value::List(w.loose.iter().map(|l| (*l).into()).collect())),
                    ("damage", Value::List(damage.collect())),
                    ("impacts", Value::List(blows.collect())),
                    ("poses", Value::List(poses)),
                    ("power", Value::F64(input["times"].nums().into_iter().flat_map(|t| [mains(t), battery(t)]).collect())),
                ])
            });
            Value::List(runs.collect())
        });
    }
}

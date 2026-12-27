//! The front window in rain and snow. The glass comes from the model of the
//! train, so do the wipers: `Pane` knows how the glass bends, `Arms` lays the
//! wipers of the model over it at any angle, and `Windscreen` keeps how wet
//! each spot is. The renderer draws the drops from that.
//!
//! How fast drops gather, run and dry is an estimate made by eye.
use crate::drive::wiper::Wiper;
use crate::geom::Matrix4;
use crate::model::{CoachGeometry, CoachVertex, Wiper as Part};
use std::sync::Arc;

type P = [f64; 2];
fn mix(a: P, b: P, t: f64) -> P {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}
fn away(a: P, b: P) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
/// The distance from a point to a line between two others.
fn beside(p: P, [a, b]: [P; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let long = dx * dx + dy * dy;
    let t = if long > 0. { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / long).clamp(0., 1.) } else { 0. };
    away(p, mix(a, b, t))
}
fn flat(p: [f64; 3]) -> P {
    [p[0], p[1]]
}

/// Metres of one spot of water, and of one of the shape of the glass.
const CELL: f64 = 0.0125;
const STEP: f64 = 0.025;
/// How far the shape goes on past the glass, for the spindles below it.
const MARGIN: f64 = 0.5;

/// The glass of the leading face, seen from the front. x and y are those of
/// the car.
#[derive(Clone, Debug)]
pub struct Pane {
    /// The lower corner, and how many cells there are to the right and up.
    pub origin: P,
    pub size: [usize; 2],
    /// Triangles of the glass, a little in front of it.
    pub mesh: Vec<[f32; 3]>,
    clear: Vec<bool>,
    wide: usize,
    depth: Vec<f32>,
}
impl Pane {
    /// `glass` is all the glass of the car. Its face looks towards -z.
    pub fn new(glass: &CoachGeometry) -> Option<Self> {
        let corner = |i: u32| glass.vertices[i as usize].position.map(f64::from);
        let front = glass.vertices.iter().map(|v| f64::from(v.position[2])).fold(f64::INFINITY, f64::min);
        let facing = |t: &[[f64; 3]; 3]| {
            let [a, b, c] = t;
            let (u, v) = ([0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - a[k]));
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let long = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            long > 1e-9 && n[2].abs() > 0.2 * long && t.iter().all(|p| p[2] < front + 1.5)
        };
        let all: Vec<[[f64; 3]; 3]> =
            glass.indices.chunks_exact(3).map(|t| [corner(t[0]), corner(t[1]), corner(t[2])]).filter(facing).collect();
        if all.is_empty() {
            return None;
        }
        let limit = |k: usize| {
            let list = all.iter().flatten().map(|p| p[k]);
            list.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)))
        };
        let ((x0, x1), (y0, y1)) = (limit(0), limit(1));
        let (from, wide) = ([x0 - MARGIN, y0 - MARGIN], ((x1 - x0 + 2. * MARGIN) / STEP).ceil() as usize + 1);
        let high = ((y1 - y0 + 2. * MARGIN) / STEP).ceil() as usize + 1;
        // The nearest layer: some trains have a sign or a second pane behind.
        let mut depth = vec![f64::INFINITY; wide * high];
        for t in &all {
            cover(t, from, STEP, [wide, high], |i, z| depth[i] = depth[i].min(z));
        }
        let mut out = Self {
            origin: [x0, y0],
            size: [((x1 - x0) / CELL).ceil().max(1.) as usize, ((y1 - y0) / CELL).ceil().max(1.) as usize],
            mesh: vec![],
            clear: vec![],
            wide,
            depth: spread(depth, wide),
        };
        out.clear = vec![false; out.size[0] * out.size[1]];
        for t in &all {
            let middle = [0, 1, 2].map(|k| (t[0][k] + t[1][k] + t[2][k]) / 3.);
            if middle[2] > out.z(flat(middle)) + 0.03 {
                continue;
            }
            out.mesh.extend(t.map(|p| [p[0] as f32, p[1] as f32, (p[2] - 0.004) as f32]));
            let clear = &mut out.clear;
            cover(t, out.origin, CELL, out.size, |i, _| clear[i] = true);
        }
        Some(out)
    }
    /// Where the glass is, going on smoothly past its edge.
    pub fn z(&self, p: P) -> f64 {
        let high = self.depth.len() / self.wide;
        let at = |v: f64, from: f64, n: usize| {
            let v = ((v - from + MARGIN) / STEP - 0.5).clamp(0., n as f64 - 1.001);
            (v as usize, v.fract())
        };
        let ((x, u), (y, v)) = (at(p[0], self.origin[0], self.wide), at(p[1], self.origin[1], high));
        let d = |x: usize, y: usize| f64::from(self.depth[y * self.wide + x]);
        (d(x, y) * (1. - u) + d(x + 1, y) * u) * (1. - v) + (d(x, y + 1) * (1. - u) + d(x + 1, y + 1) * u) * v
    }
    fn cell(&self, p: P) -> Option<usize> {
        let (x, y) = ((p[0] - self.origin[0]) / CELL, (p[1] - self.origin[1]) / CELL);
        let inside = x >= 0. && y >= 0. && x < self.size[0] as f64 && y < self.size[1] as f64;
        inside.then(|| y as usize * self.size[0] + x as usize)
    }
    /// Width and height of all the cells.
    pub fn metres(&self) -> P {
        self.size.map(|n| n as f64 * CELL)
    }
    pub fn clear(&self, p: P) -> bool {
        self.cell(p).is_some_and(|i| self.clear[i])
    }
    /// Square metres of glass.
    pub fn area(&self) -> f64 {
        self.clear.iter().filter(|c| **c).count() as f64 * CELL * CELL
    }
}
/// Every cell whose middle lies in a triangle, with the depth there.
fn cover(t: &[[f64; 3]; 3], from: P, cell: f64, [w, h]: [usize; 2], mut each: impl FnMut(usize, f64)) {
    let [a, b, c] = t;
    let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
    if area.abs() < 1e-12 {
        return;
    }
    let span = |k: usize, n: usize| {
        let (lo, hi) = (a[k].min(b[k]).min(c[k]), a[k].max(b[k]).max(c[k]));
        let to = |v: f64| ((v - from[k]) / cell - 0.5).clamp(0., n as f64);
        to(lo).floor() as usize..(to(hi).ceil() as usize + 1).min(n)
    };
    for y in span(1, h) {
        for x in span(0, w) {
            let p = [from[0] + (x as f64 + 0.5) * cell, from[1] + (y as f64 + 0.5) * cell];
            let u = ((p[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (p[1] - a[1])) / area;
            let v = ((b[0] - a[0]) * (p[1] - a[1]) - (p[0] - a[0]) * (b[1] - a[1])) / area;
            if u >= -1e-6 && v >= -1e-6 && u + v <= 1. + 1e-6 {
                each(y * w + x, a[2] + (b[2] - a[2]) * u + (c[2] - a[2]) * v);
            }
        }
    }
}
/// Fill what is infinite from its neighbours, outwards ring by ring.
fn spread(mut depth: Vec<f64>, wide: usize) -> Vec<f32> {
    let high = depth.len() / wide;
    let mut open: Vec<usize> = (0..depth.len()).filter(|i| depth[*i].is_infinite()).collect();
    while !open.is_empty() {
        let mut ring = vec![];
        open.retain(|&i| {
            let (x, y) = (i % wide, i / wide);
            let near = (y.saturating_sub(1)..(y + 2).min(high)).flat_map(|v| (x.saturating_sub(1)..(x + 2).min(wide)).map(move |u| v * wide + u));
            let (sum, n) = near.map(|j| depth[j]).filter(|z| z.is_finite()).fold((0., 0), |(s, n), z| (s + z, n + 1));
            if n > 0 {
                ring.push((i, sum / f64::from(n)));
            }
            n == 0
        });
        if ring.is_empty() {
            break;
        }
        ring.into_iter().for_each(|(i, z)| depth[i] = z);
    }
    depth.into_iter().map(|z| z as f32).collect()
}

/// What a vertex of a wiper follows.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold {
    Link(usize),
    Blade,
    /// The mounting of two links.
    Body,
}
#[derive(Clone, Debug)]
struct Arm {
    links: Vec<[P; 2]>,
    blade: [P; 2],
    /// Radians from where it is parked to the far end.
    turn: f64,
    first: usize,
    /// The vertices as they are parked, and how far each is off the glass.
    rest: Vec<(CoachVertex, Hold, f64)>,
}
impl Arm {
    fn new(pane: &Pane, body: &CoachGeometry, part: &Part) -> Self {
        let links: Vec<[P; 2]> = part.links.iter().map(|l| l.map(flat)).collect();
        let blade = part.blade.map(flat);
        let middle = mix(links[0][0], links[links.len() - 1][0], 0.5);
        let gap = away(links[0][0], middle);
        let hold = |p: P| {
            if links.len() == 1 {
                return Hold::Link(0);
            }
            if let Some(i) = links.iter().position(|l| away(p, l[0]) < 0.02) {
                return Hold::Link(i);
            }
            if away(p, middle) < gap + 0.05 {
                return Hold::Body;
            }
            let (i, near) = links.iter().map(|l| beside(p, *l)).enumerate().min_by(|a, b| a.1.total_cmp(&b.1)).expect("a link");
            if near < beside(p, blade) { Hold::Link(i) } else { Hold::Blade }
        };
        let rest = body.vertices[part.vertices.clone()].iter().map(|v| {
            let p = [f64::from(v.position[0]), f64::from(v.position[1])];
            (*v, hold(p), f64::from(v.position[2]) - pane.z(p))
        });
        let mut out = Self { rest: rest.collect(), links, blade, turn: 0., first: part.vertices.start };
        out.turn = out.reach(pane);
        out
    }
    fn place(&self, hold: Hold, p: P, angle: f64) -> P {
        let (s, c) = angle.sin_cos();
        let turned = |[a, _]: [P; 2], p: P| {
            let (x, y) = (p[0] - a[0], p[1] - a[1]);
            [a[0] + x * c - y * s, a[1] + x * s + y * c]
        };
        match hold {
            Hold::Body => p,
            Hold::Link(i) => turned(self.links[i], p),
            Hold::Blade => {
                let end = self.links[0][1];
                let to = turned(self.links[0], end);
                [p[0] + to[0] - end[0], p[1] + to[1] - end[1]]
            }
        }
    }
    fn blade(&self, angle: f64) -> [P; 2] {
        let hold = if self.links.len() == 1 { Hold::Link(0) } else { Hold::Blade };
        self.blade.map(|p| self.place(hold, p, angle))
    }
    /// The way that wipes more, as far as the blade stays on the glass. It
    /// may be parked partly on the seal.
    fn reach(&self, pane: &Pane) -> f64 {
        let on = |angle: f64| {
            let [a, b] = self.blade(angle);
            (0..=24).filter(|i| pane.clear(mix(a, b, f64::from(*i) / 24.))).count() as f64 / 25.
        };
        let far = |sign: f64| {
            let (mut best, mut end) = (on(0.), 0.);
            for i in 1..=120 {
                let angle = sign * f64::from(i).to_radians();
                let now = on(angle);
                if now < 0.93 && now < best {
                    break;
                }
                best = best.max(now);
                end = angle;
            }
            if best < 0.8 { 0. } else { end }
        };
        let (left, right) = (far(1.), far(-1.));
        if left.abs() >= right.abs() { left } else { right }
    }
}

/// The wipers of one body of a leading car.
#[derive(Clone, Debug, Default)]
pub struct Arms(Vec<Arm>);
impl Arms {
    pub fn new(pane: &Pane, body: &CoachGeometry) -> Self {
        // A car alone has another wiper on its far end, which is not on this glass.
        let front = body.wipers.iter().filter(|part| part.blade[0][2] < 0.);
        let mut arms: Vec<Arm> = front.map(|part| Arm::new(pane, body, part)).collect();
        // Two that would touch turn less.
        let clash = |arms: &[Arm]| {
            (0..=20).any(|i| {
                let blades: Vec<_> = arms.iter().map(|a| a.blade(a.turn * f64::from(i) / 20.)).collect();
                let near = |a: [P; 2], b: [P; 2]| (0..=12).any(|k| beside(mix(a[0], a[1], f64::from(k) / 12.), b) < 0.03);
                (1..blades.len()).any(|k| near(blades[k - 1], blades[k]) || near(blades[k], blades[k - 1]))
            })
        };
        for _ in 0..40 {
            if !clash(&arms) {
                break;
            }
            arms.iter_mut().for_each(|a| a.turn *= 0.96);
        }
        Self(arms)
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// Both ends of each blade.
    pub fn blades(&self, at: f64) -> impl Iterator<Item = [P; 2]> {
        self.0.iter().map(move |a| a.blade(a.turn * at))
    }
    /// Radians each goes round.
    pub fn turns(&self) -> impl Iterator<Item = f64> {
        self.0.iter().map(|a| a.turn)
    }
    /// The vertices of each wiper, and the place of the first in the body.
    pub fn pose(&self, pane: &Pane, at: f64, mut each: impl FnMut(usize, &[CoachVertex])) {
        let mut list = vec![];
        for arm in &self.0 {
            let angle = arm.turn * at;
            let (s, c) = angle.sin_cos();
            list.clear();
            list.extend(arm.rest.iter().map(|&(v, hold, off)| {
                if angle == 0. {
                    return v;
                }
                let p = arm.place(hold, [f64::from(v.position[0]), f64::from(v.position[1])], angle);
                let [x, y, z, w] = v.normal;
                let normal = if matches!(hold, Hold::Link(_)) {
                    let (x, y) = (f64::from(x), f64::from(y));
                    [(x * c - y * s) as i16, (x * s + y * c) as i16, z, w]
                } else {
                    v.normal
                };
                CoachVertex { position: [p[0] as f32, p[1] as f32, (pane.z(p) + off) as f32], normal, ..v }
            }));
            each(arm.first, &list);
        }
    }
}

/// What falls on the glass at this moment.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shower {
    /// 0 under a roof or in a tunnel, 1 for the usual rain or snow.
    pub strength: f64,
    pub snow: bool,
    /// Metres per second.
    pub speed: f64,
    /// The preference: wipers follow the rain.
    pub auto: bool,
}
#[derive(Clone, Copy, Debug, Default)]
struct Spot {
    /// Share of the drops there is room for.
    wet: f32,
    /// The thin film a blade leaves.
    film: f32,
    snow: f32,
    /// How often a blade has taken the drops away.
    wiped: u8,
}
/// What the renderer needs to draw the drops.
#[derive(Clone, Debug)]
pub struct Drops {
    pub pane: Arc<Pane>,
    pub car: Matrix4,
    /// Wet, film, snow and the count of wipes of every cell, row by row
    /// from below.
    pub map: Vec<[u8; 4]>,
    /// Metres that drops have run down and, with the wind, outwards.
    pub run: [f64; 2],
    /// 1 when drops run down, -1 when the wind drives them up.
    pub way: f64,
    /// How hard the wind drives them sideways, 0 to 1.
    pub wind: f64,
    pub pivots: [P; 2],
}

pub struct Windscreen {
    pub wiper: Wiper,
    pane: Arc<Pane>,
    arms: Arms,
    spots: Vec<Spot>,
    /// Snow each blade pushes along.
    load: Vec<f64>,
    run: [f64; 2],
    way: f64,
    wind: f64,
    /// 0 for wet glass, 1 when there is nothing to wipe.
    dry: f64,
    damp: bool,
}
/// Metres a second at which the wind holds the drops against their weight.
const HELD: f64 = 13.;

impl Windscreen {
    pub fn new(pane: Arc<Pane>, arms: Arms) -> Self {
        let spots = vec![Spot::default(); pane.size[0] * pane.size[1]];
        let load = vec![0.; arms.0.len()];
        Self { wiper: Wiper::default(), pane, arms, spots, load, run: [0.; 2], way: 1., wind: 0., dry: 1., damp: false }
    }
    /// For the sound: where the blades are, and how dry the glass is.
    pub fn wiping(&self) -> [f64; 2] {
        [self.wiper.at(), self.dry]
    }
    /// Half a minute at once, for a picture that nothing came before. It ends
    /// in the middle of a slow stroke, so that the wipers show.
    pub fn settle(&mut self, shower: Shower) {
        for _ in 0..607 {
            self.step(0.05, shower);
        }
    }
    pub fn step(&mut self, dt: f64, shower: Shower) {
        let falling = shower.strength > 0.;
        let from = self.wiper.at();
        self.wiper.step(dt, shower.strength, shower.auto);
        if !falling && !self.damp && !self.wiper.moving() && from == 0. {
            self.dry = 1.;
            return;
        }
        let v = shower.speed.abs();
        self.weather(dt, shower);
        if self.wiper.at() != from {
            self.wipe(from, self.wiper.at());
        }
        let push = (v / HELD).powi(2);
        self.way = if push > 1. { -1. } else { 1. };
        self.wind = ((v - 6.) / 16.).clamp(0., 1.);
        self.run[0] += dt * (0.10 * (1. - push)).clamp(-0.55, 0.10);
        self.run[1] += dt * 0.9 * self.wind;
    }
    fn weather(&mut self, dt: f64, s: Shower) {
        let v = s.speed.abs();
        let (rain, snow) = if s.snow { (s.strength * 0.25, s.strength) } else { (s.strength, 0.) };
        let gain = 1. - (-dt * rain * (0.20 + 0.012 * v)).exp();
        let most = if rain > 0. { (0.42 + 0.45 * rain).min(1.) } else { 0. };
        let fades = dt * (0.02 + 0.0025 * v);
        // The wind of the train carries most of the snow past the glass.
        let lie = dt * snow * 0.05 / (1. + (v / 14.).powi(2));
        // Single flakes stick to bare glass. Only a blade packs them.
        let full = (0.40 * snow.sqrt() / (1. + (v / 16.).powi(2))) as f32;
        let blown = dt * (0.004 + 0.0012 * v) * if s.snow { 1. } else { 6. };
        let film = (-dt / 0.45).exp() as f32;
        let (gain, most, fades, lie, blown) = (gain as f32, most as f32, fades as f32, lie as f32, blown as f32);
        let (mut water, mut count) = (0., 0usize);
        self.damp = false;
        for (spot, _) in self.spots.iter_mut().zip(&self.pane.clear).filter(|(_, clear)| **clear) {
            if spot.wet < most {
                spot.wet += (most - spot.wet) * gain;
            } else {
                spot.wet = (spot.wet - fades).max(most.min(spot.wet));
            }
            spot.film *= film;
            // What the blades have heaped up stays longer than what lies.
            spot.snow = if lie > 0. && spot.snow < full { (spot.snow + lie).min(full) } else { (spot.snow - blown).max(0.) };
            water += spot.wet.max(spot.snow).max(spot.film);
            count += 1;
            self.damp |= spot.wet > 0.004 || spot.snow > 0.004 || spot.film > 0.01;
        }
        let share = f64::from(water) / count.max(1) as f64;
        // A blade that keeps the glass clear in the rain still runs on water.
        let dry = if rain > 0. { 0. } else { (1. - share / 0.12).clamp(0., 1.) };
        self.dry += (dry - self.dry) * (1. - (-dt / 0.8).exp());
    }
    /// Move every blade and take the water off below it.
    fn wipe(&mut self, from: f64, to: f64) {
        let pane = &*self.pane;
        for (arm, load) in self.arms.0.iter().zip(&mut self.load) {
            let long = away(arm.blade[0], arm.blade[1]);
            let tip = arm.blade.iter().map(|p| away(*p, arm.links[0][0])).fold(0., f64::max);
            let steps = ((to - from).abs() * arm.turn.abs() * tip / (CELL * 0.7)).ceil().clamp(1., 400.);
            let along = (long / (CELL * 0.6)).ceil() as usize;
            for k in 1..=steps as usize {
                let at = from + (to - from) * k as f64 / steps;
                let [a, b] = arm.blade(arm.turn * at);
                for j in 0..=along {
                    let Some(i) = pane.cell(mix(a, b, j as f64 / along as f64)) else { continue };
                    let spot = &mut self.spots[i];
                    *load += f64::from(spot.snow);
                    let wiped = spot.wiped.wrapping_add(u8::from(spot.film < 0.5));
                    *spot = Spot { wet: spot.wet.min(0.03), film: 1., snow: 0., wiped };
                }
            }
            // At both ends the snow stays in a ridge beyond the blade.
            if *load > 0. && (to <= 0.001 || to >= 0.999) {
                let way = if to < 0.5 { -1. } else { 1. };
                let ridge = (*load / (along as f64 * 3.)).min(1.) as f32;
                for step in 2..6 {
                    let angle = arm.turn * to + way * arm.turn.signum() * f64::from(step) * CELL / tip.max(0.1);
                    let [a, b] = arm.blade(angle);
                    for j in 0..=along {
                        if let Some(i) = pane.cell(mix(a, b, j as f64 / along as f64)) {
                            let spot = &mut self.spots[i];
                            spot.snow = (spot.snow + ridge * 0.6).min(1.);
                        }
                    }
                }
                *load = 0.;
            }
        }
    }
    /// Nothing while the glass is dry.
    pub fn drops(&self, car: Matrix4) -> Option<Drops> {
        if !self.damp {
            return None;
        }
        let byte = |v: f32| (v.clamp(0., 1.) * 255.) as u8;
        let mut pivots = self.arms.0.iter().map(|a| a.links[0][0]);
        let first = pivots.next().unwrap_or([0., -9.]);
        Some(Drops {
            pane: self.pane.clone(),
            car,
            map: self.spots.iter().map(|s| [byte(s.wet), byte(s.film), byte(s.snow), s.wiped]).collect(),
            run: self.run,
            way: self.way,
            wind: self.wind,
            pivots: [first, pivots.next().unwrap_or(first)],
        })
    }
    /// The share of the swept glass that has drops, for the tests.
    #[cfg(test)]
    fn wet_where(&self, swept: bool) -> f64 {
        let marks = swept_cells(&self.pane, &self.arms);
        let list = self.spots.iter().zip(&self.pane.clear).zip(&marks).filter(|((_, clear), mark)| **clear && **mark == swept);
        let (sum, n) = list.fold((0., 0), |(sum, n), ((s, _), _)| (sum + f64::from(s.wet), n + 1));
        sum / f64::from(n.max(1))
    }
}
#[cfg(test)]
fn swept_cells(pane: &Pane, arms: &Arms) -> Vec<bool> {
    let mut out = vec![false; pane.clear.len()];
    for k in 0..=400 {
        for [a, b] in arms.blades(f64::from(k) / 400.) {
            for j in 0..=160 {
                if let Some(i) = pane.cell(mix(a, b, f64::from(j) / 160.)) {
                    out[i] = true;
                }
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "windscreen/tests.rs"]
mod tests;

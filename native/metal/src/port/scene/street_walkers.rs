//! People on the sidewalks: who walks where comes from src/scene/street-walkers.ts,
//! the bodies and the gait from `passengers`.
use crate::js::round;
use crate::model::SceneSink;
use crate::scene::passengers::{Cast, Look, Marks, Spot, look, strolling, walk};
use crate::scene::geometry::random;
use crate::scene::land::Land;
use crate::geom::{Vector3, color, v3};
use seoul_math::{cos, hypot, sin};
use std::collections::HashMap;
use std::f64::consts::PI;
#[cfg(any(test, feature = "oracle"))]
pub use balls::update_street_walkers;

/// One side of a street.
pub struct Side<'a> {
    pub at: &'a dyn Fn(f64, f64, f64) -> Vector3,
    pub footpath: bool,
    pub edge: f64,
    pub sign: f64,
    pub side: f64,
    pub from: f64,
    pub to: f64,
    pub width: f64,
    pub yaw: f64,
    pub lamp_at: f64,
    pub crossing_at: f64,
    pub blocked: &'a dyn Fn(f64, f64) -> bool,
    pub clear: &'a dyn Fn(Vector3, f64) -> bool,
}
/// Someone going back and forth on one stretch of sidewalk. A street tile
/// owns the list of its walkers.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)] // The colours and the height only dress the figures of the web.
pub struct Walker {
    a: Vector3,
    b: Vector3,
    yaw: f64,
    length: f64,
    phase: f64,
    speed: f64,
    rank: f64,
    height: f64,
    coat: [f32; 3],
    pants: [f32; 3],
    hair: [f32; 3],
    skin: [f32; 3],
    bag: [f32; 3],
    style: u32,
}
#[cfg(any(test, feature = "oracle"))]
impl Walker {
    /// One of the web, with its colours as hexadecimal numbers.
    pub fn read(v: &crate::oracle::Value) -> Self {
        let (at, paint) = (|name: &str| v[name].num(), |name: &str| linear(v[name].num() as u32));
        Self {
            a: v["a"].vec3(),
            b: v["b"].vec3(),
            yaw: at("yaw"),
            length: at("length"),
            phase: at("phase"),
            speed: at("speed"),
            rank: at("rank"),
            height: at("height"),
            coat: paint("coat"),
            pants: paint("pants"),
            hair: paint("hair"),
            skin: paint("skin"),
            bag: paint("bag"),
            style: at("style") as u32,
        }
    }
}
impl Walker {
    /// Both ends of the stretch, for a capture among them.
    #[cfg(any(feature = "oracle", feature = "captures"))]
    pub fn way(&self) -> ([Vector3; 2], f64) {
        ([self.a, self.b], self.rank)
    }
    /// Who it is: see `passengers::look`.
    fn who(&self) -> u32 {
        1 << 24 | (self.rank.to_bits() ^ self.phase.to_bits().rotate_left(17) ^ self.style as u64) as u32 & 0xffffff
    }
}
/// Radius of the turn at either end. People keep to the right, so those
/// coming and going are twice this apart.
const TURN: f64 = 0.24;
/// Out along the right side of a stretch and back along the other.
fn round_trip(w: &Walker, d: f64) -> Spot {
    let flat = hypot(&[w.b.x - w.a.x, w.b.z - w.a.z]).max(1e-6);
    let (ux, uz) = ((w.b.x - w.a.x) / flat, (w.b.z - w.a.z) / flat);
    let yaw = seoul_math::atan2(ux, uz);
    let straight = (flat - 2. * TURN).max(0.5);
    let arc = PI * TURN;
    let d = d.rem_euclid(2. * (straight + arc));
    let (half, back) = (d % (straight + arc), d >= straight + arc);
    // Along and to the right, on the way out.
    let (along, right, turned) = if half < straight {
        (TURN + half, TURN, 0.)
    } else {
        let a = (half - straight) / TURN;
        (TURN + straight + TURN * sin(a), TURN * cos(a), a)
    };
    let (along, right, turned) = if back { (flat - along, -right, turned + PI) } else { (along, right, turned) };
    let t = along / flat;
    // Right of +Z is -X.
    let (x, z) = (w.a.x + ux * along - uz * right, w.a.z + uz * along + ux * right);
    Spot { at: [x, w.a.y + (w.b.y - w.a.y) * t, z], yaw: yaw + turned }
}
/// Everyone drawn at the moment.
pub struct Parade {
    cast: Cast,
    /// How those nearby look, and whether they still are.
    looks: HashMap<u32, (Look, bool)>,
}
impl Default for Parade {
    fn default() -> Self {
        Self { cast: Cast::new(true), looks: HashMap::new() }
    }
}
impl Parade {
    /// The height of the view, in degrees.
    pub fn look_through(&mut self, fov: f64) {
        self.cast.look_through(fov);
    }
    pub fn update<'a>(
        &mut self, tiles: impl IntoIterator<Item = &'a [Walker]>, eye: Vector3, elapsed: f64, clock: f64, enabled: bool,
        low: bool, sink: &mut dyn SceneSink,
    ) {
        self.cast.begin(Cast::around(eye));
        self.looks.values_mut().for_each(|l| l.1 = false);
        let base = v3(self.cast.base().elements[12], 0., self.cast.base().elements[14]);
        let shown = if enabled { nearby(tiles, eye, clock, low) } else { vec![] };
        for w in shown {
            let entry = self.looks.entry(w.who()).or_insert_with(|| (look(w.who(), false), true));
            entry.1 = true;
            let l = &entry.0;
            let step = super::passengers::step(l);
            // Everyone sets out somewhere else on the round.
            let d = elapsed * l.speed + w.phase * (w.length + PI * TURN);
            let go = walk(&l.build, d / step + 1., &Marks::Endless { step }, &|d| round_trip(w, d));
            let [x, y, z] = go.body.at;
            let far = v3(x, y + 1., z).distance_to(eye);
            self.cast.add(l, &strolling(l, &go, elapsed), [x - base.x, y, z - base.z], go.body.yaw, far, false);
        }
        self.looks.retain(|_, l| l.1);
        self.cast.sync(sink);
        self.cast.place(sink);
    }
    pub fn dispose(&mut self, sink: &mut dyn SceneSink) {
        self.cast.dispose(sink);
    }
}

const COATS: [u32; 14] = [
    0x232d3b, 0x434752, 0xc3a586, 0xe8dfd1, 0x6f887d, 0x698ca9, 0xb8604e, 0x232834, 0x34363c, 0x803e50, 0xd5a450,
    0x365f62, 0xa49bb1, 0xefece5,
];
const PANTS: [u32; 8] = [0x253344, 0x25354e, 0x181d29, 0x607592, 0x544944, 0x3c3a3b, 0xaca08b, 0x47544b];
const BAGS: [u32; 4] = [0x25252c, 0x764934, 0x354859, 0x817450];
const SKINS: [u32; 4] = [0xe6b38f, 0xd39976, 0xf0c4a8, 0xc68b68];
const HAIR: [u32; 5] = [0x211c1a, 0x311e18, 0x1c1b1e, 0x49403e, 0x241e1d];
const MAX_WALKERS: usize = 96;

fn linear(hex: u32) -> [f32; 3] {
    color(hex).to_array().map(|c| c as f32)
}

/// KST clock seconds, with a steady seed per sidewalk. Off-peak traffic
/// is a subset of the same people so an hour change does not reset gait.
pub fn walking_density(clock: f64) -> f64 {
    let h = ((clock / 3600.) % 24. + 24.) % 24.;
    let rush = 0f64.max(1. - (h - 8.25).abs() / 1.8).max(1. - (h - 18.25).abs() / 2.1);
    let active = 1f64.min((h - 5.) / 2.).min((24. - h) / 2.).max(0.);
    0.08 + active * 0.5 + rush * 0.42
}

/// Only the paved part of a sidewalk is eligible. Split at poles, bus
/// shelters, corner landings, rail approaches and neighbouring roads.
/// `start` is the first three numbers of the road, which seed the
/// walkers; `named` says it has a name. Roads on a bridge or motorway and
/// those outside Seoul have none, and must not be passed.
pub fn street_walkers(walkers: &mut Vec<Walker>, land: &dyn Land, start: [f64; 3], named: bool, s: &Side) {
    let Side { at, edge, sign, side, from, to, width, yaw, lamp_at, crossing_at, .. } = *s;
    if side < 1.6 || to - from < 9. {
        return;
    }
    let rng = random(round(start[0] * 3917. + start[1] * 16753. + start[2] * 617. + sign * 84673.));
    // A wide or named commercial street attracts more foot traffic.
    let central = hypot(&[start[0], start[1] - 4400.]) < 14800.;
    let activity = if s.footpath {
        0.87
    } else {
        let wide = if width >= 10. { 0.29 } else { 0. };
        let (central, named) = (if central { 0.28 } else { 0. }, if named { 0.13 } else { 0. });
        f64::min(0.99, 0.15 + central + wide + named)
    };
    if rng.next() > activity {
        return;
    }
    // Keep the 0.85 m tree pits and the tactile strip at 1.61 m free.
    let offset = if s.footpath {
        (rng.next() - 0.5) * 0.4
    } else {
        edge + sign * (if side > 2. { 2.02 + rng.next() * 0.13 } else { 0.9 })
    };
    let mut range: Vec<Vector3> = vec![];
    let mut flush = |range: &mut Vec<Vector3>| {
        if range.len() >= 5 {
            let (a, b) = (range[0], range[range.len() - 1]);
            let length = hypot(&[a.x - b.x, a.z - b.z]);
            if length >= 5. && (a.y - b.y).abs() < length * 0.1 {
                let pick = |colors: &[u32]| linear(colors[(rng.next() * colors.len() as f64) as usize]);
                let walker = Walker {
                    a,
                    b,
                    length,
                    yaw,
                    phase: rng.next() * 2.,
                    speed: 1.04 + rng.next() * 0.48,
                    rank: rng.next(),
                    height: 0.91 + 0.16 * rng.next(),
                    coat: pick(&COATS),
                    pants: pick(&PANTS),
                    skin: pick(&SKINS),
                    hair: pick(&HAIR),
                    // Split the existing style roll into independent choices
                    // without advancing the sidewalk seed for later walkers.
                    bag: pick(&BAGS),
                    style: (rng.next() * 128.).floor() as u32,
                };
                walkers.push(walker);
            }
        }
        range.clear();
    };
    let mut t = from + 1.65;
    while t < to - 1.5 {
        if (t - lamp_at).abs() < 1.5 || (t - crossing_at).abs() < 3.12 || (s.blocked)(t, 1.32) {
            flush(&mut range);
        } else {
            let p = at(t, offset, if s.footpath { 0.115 } else { 0.149 });
            if !(s.clear)(p, 0.51) || land.water(p.x, p.z) || land.ground(p.x, p.z) > p.y + 0.015 {
                flush(&mut range);
            } else {
                range.push(p);
            }
        }
        t += 1.3;
    }
    flush(&mut range);
}

/// Those out at this time of day around the eye. `tiles` are the walkers of
/// the tiles in view, in the order each tile got its first one. `clock` is
/// the time of day in seconds.
fn nearby<'a>(tiles: impl IntoIterator<Item = &'a [Walker]>, eye: Vector3, clock: f64, low: bool) -> Vec<&'a Walker> {
    let (limit, radius) = if low { (28, 89.) } else { (MAX_WALKERS, 166.) };
    let density = walking_density(clock);
    let mut nearby: Vec<(f64, &Walker)> = tiles
        .into_iter()
        .flatten()
        .filter(|w| w.rank <= density)
        .map(|w| (w.a.distance_to_squared(eye), w))
        .filter(|(distance, w)| *distance <= (radius + w.length) * (radius + w.length))
        .collect();
    if nearby.len() > limit {
        nearby.sort_by(|a, b| a.0.total_cmp(&b.0));
        nearby.truncate(limit);
    }
    nearby.into_iter().map(|n| n.1).collect()
}

/// The figures of the web, one ball for each part of the body. Only tests
/// draw them, to see that the same people are out.
#[cfg(any(test, feature = "oracle"))]
mod balls {
    use super::*;
    use crate::geom::{Euler, Matrix4, Order, Quaternion};
    use crate::model::Instance;
    use seoul_math::atan2;

    pub fn update_street_walkers<'a>(
        pieces: &mut Vec<Instance>, tiles: impl IntoIterator<Item = &'a [Walker]>, eye: Vector3, elapsed: f64, clock: f64, low: bool,
    ) {
        pieces.clear();
        for w in nearby(tiles, eye, clock, low) {
            draw(pieces, w, elapsed, eye);
        }
    }
    fn draw(pieces: &mut Vec<Instance>, w: &Walker, time: f64, eye: Vector3) {
        let (walk, turn) = (w.length / w.speed, 0.64);
        let half = walk + turn;
        let t = (time + w.phase * half) % (half * 2.);
        let (back, part) = (t >= half, t % half);
        let progress = (part / walk).min(1.);
        let dir = if back { -1. } else { 1. };
        let f = if back { 1. - progress } else { progress };
        let turning = ((part - walk) / turn).max(0.);
        let step = PI * progress * round(w.length / 0.61);
        let pace = 1f64.min(progress * walk * 4.).min((1. - progress) * walk * 4.);
        let (swing, weight) = (sin(step) * pace, cos(step) * pace);
        let at = *Vector3::default().lerp_vectors(w.a, w.b, f);
        let far = at.distance_to_squared(eye) > 65. * 65.;
        let heading = w.yaw + (if back { PI } else { 0. }) + PI * turning;
        let turn = *Quaternion::default().set_from_euler(Euler::ordered(0., heading, 0., Order::XYZ));
        let body = *Matrix4::new().compose(at, turn, v3(w.height, w.height, w.height));
        let mut add = |x: f64, y: f64, z: f64, a: f64, b: f64, c: f64, color: [f32; 3], pitch: f64| {
            // Most pieces are upright; the others only nod.
            let nod = if pitch == 0. {
                Quaternion::default()
            } else {
                Quaternion { x: sin(pitch / 2.), y: 0., z: 0., w: cos(pitch / 2.) }
            };
            let piece = *Matrix4::new().compose(v3(x, y, z), nod, v3(a, b, c));
            let columns = Instance::new(Matrix4::new().multiply_matrices(body, piece), [1.; 3]).columns;
            pieces.push(Instance { columns, color });
        };
        let lift = 0.023 * weight * weight;
        let hip = 0.879 + lift;
        let (head, outerwear, backpack) = (w.style & 7, (w.style >> 3) & 3, w.style & 32 != 0);
        let puffer = outerwear == 1;
        let (wide, deep) = if puffer { (0.525, 0.381) } else { (0.467, 0.309) };
        add(0., hip + 0.245, 0.014, wide, 0.732, deep, w.coat, 0.048);
        // Long coats cover the hips; reuse that slot to stay within 20 instances.
        if !far && outerwear != 0 {
            add(0., hip - 0.018, 0., 0.405, 0.223, 0.293, w.pants, 0.);
        }
        add(0., hip + 0.655, 0.032, 0.199, 0.236, 0.202, w.skin, 0.);
        if head == 0 {
            add(0., hip + 0.738, 0.014, 0.242, 0.164, 0.249, w.coat, 0.);
            if !far {
                add(0., hip + 0.711, 0.134, 0.208, 0.031, 0.155, w.coat, 0.08);
            }
        } else {
            add(0., hip + 0.723, 0.006, 0.218, 0.162, 0.232, w.hair, 0.);
            if !far && head <= 2 {
                add(0., hip + 0.582, -0.069, 0.237, 0.286, 0.111, w.hair, 0.);
            }
        }
        if !far && backpack {
            add(0., hip + 0.263, if puffer { -0.19 } else { -0.154 }, 0.336, 0.439, 0.175, w.bag, 0.);
        }
        if outerwear == 0 {
            add(0., hip - 0.071, 0., 0.459, 0.448, 0.346, w.coat, 0.);
        }
        for s in [-1., 1.] {
            let (side, stride) = (s * 0.106, s * swing);
            // At railway viewing distances keep the silhouette and gait, and
            // spend the extra knee, shoe, wrist and bag instances only up close.
            if far {
                add(side, hip - 0.392, 0.151 * stride, 0.181, 0.917, 0.172, w.pants, -0.38 * stride);
                add(s * 0.21, hip + 0.204, -0.087 * stride, 0.147, 0.596, 0.15, w.coat, 0.33 * stride);
                continue;
            }
            let raised = (-s * weight).max(0.);
            let thigh = 0.39 * stride + 0.27 * raised;
            let shin = thigh - 0.57 * raised - 0.045;
            let (knee, ky) = (0.407 * sin(thigh), hip - 0.407 * cos(thigh));
            let foot = knee + 0.405 * sin(shin);
            let toe = 0.055 + raised * 0.095 + foot * dir * (w.b.y - w.a.y) / w.length;
            add(side, (hip + ky) * 0.5, knee * 0.5, 0.184, 0.503, 0.191, w.pants, -thigh);
            add(
                side,
                (ky + toe) * 0.5,
                (foot + knee) * 0.5,
                0.143,
                hypot(&[foot - knee, ky - toe]) + 0.087,
                0.158,
                w.pants,
                -atan2(foot - knee, ky - toe),
            );
            add(side, toe, foot + 0.056, 0.147, 0.117, 0.254, linear(if w.style & 64 != 0 { 0xe3dfd4 } else { 0x292628 }), 0.);
            if backpack {
                add(s * 0.152, hip + 0.34, if puffer { 0.147 } else { 0.126 }, 0.046, 0.395, 0.065, w.bag, 0.15);
            }
            let arm = -0.36 * stride - 0.13;
            let elbow = 0.287 * sin(arm);
            let wrist = elbow + 0.254 * sin(arm + 0.51);
            let sy = hip + 0.441;
            let ey = sy - 0.287 * cos(arm);
            let wy = ey - 0.254 * cos(arm + 0.51);
            add(0.215 * s, (sy + ey) * 0.5, elbow * 0.5, 0.144, 0.367, 0.161, w.coat, -arm);
            add(0.232 * s, (ey + wy) * 0.5, (elbow + wrist) * 0.5, 0.117, 0.313, 0.122, w.coat, -arm - 0.51);
            add(0.231 * s, wy - 0.018, wrist, 0.094, 0.138, 0.101, w.skin, 0.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};
    use crate::scene::land::Surface;

    struct Ground {
        wet: f64,
    }
    impl Surface for Ground {
        fn ground(&self, _: f64, z: f64) -> f64 {
            if z > 90. { 2. } else { 0. }
        }
    }
    impl Land for Ground {
        fn water(&self, x: f64, _: f64) -> bool {
            (x - self.wet).abs() < 3.
        }
    }
    /// The streets of the case file, by the same formulas.
    fn street(input: &Value) -> Value {
        // In the order the first walker of each appears, as the web keeps them.
        let mut tiles: Vec<(usize, Vec<Walker>)> = vec![];
        for p in input["sides"].list() {
            let at = |name: &str| p[name].num();
            let row: [f64; 3] = p["row"].nums().try_into().unwrap();
            let (yaw, slope, block) = (at("yaw"), at("slope"), at("block"));
            let side = Side {
                at: &|t, q, y| {
                    let (c, s) = (cos(yaw), sin(yaw));
                    v3(row[0] * 0.01 - q * c + t * s, y + t * slope, row[1] * 0.2 + q * s + t * c)
                },
                footpath: p["footpath"].bool(),
                edge: at("edge"),
                sign: at("sign"),
                side: at("side"),
                from: at("from"),
                to: at("to"),
                width: at("width"),
                yaw,
                lamp_at: at("lampAt"),
                crossing_at: at("crossingAt"),
                blocked: &|t, q| (t - block).abs() < 1. + q,
                clear: &|v, gap| v.z < 130. - gap,
            };
            let mut made = vec![];
            street_walkers(&mut made, &Ground { wet: at("wet") }, row, p["named"].bool(), &side);
            let tile = at("tile") as usize;
            match tiles.iter_mut().find(|t| t.0 == tile) {
                Some(t) => t.1.extend(made),
                None if made.is_empty() => {}
                None => tiles.push((tile, made)),
            }
        }
        let mut pieces = vec![];
        let view = |view: &Value| {
            let hidden = view["hidden"].bool();
            let shown = tiles.iter().filter(|t| !hidden || t.0 == 0).map(|t| t.1.as_slice());
            let (time, clock) = (view["time"].num(), view["clock"].num());
            update_street_walkers(&mut pieces, shown, view["eye"].vec3(), time, clock, view["low"].bool());
            Value::F32(bytemuck::cast_slice(&pieces).to_vec())
        };
        Value::List(input["views"].list().iter().map(view).collect())
    }
    #[test]
    fn same_as_web() {
        check("scene/street-walkers", |case, input| match case {
            "density" => input.list().iter().map(|t| walking_density(t.num())).collect::<Vec<_>>().into(),
            "streets" => Value::List(input.list().iter().map(street).collect()),
            _ => panic!("{case}"),
        });
    }

    /// Time this thread has spent computing, which a busy machine hardly changes.
    #[cfg(target_os = "macos")]
    fn busy() -> std::time::Duration {
        unsafe extern "C" {
            fn clock_gettime_nsec_np(clock: u32) -> u64;
        }
        const THREAD_CPUTIME: u32 = 16;
        std::time::Duration::from_nanos(unsafe { clock_gettime_nsec_np(THREAD_CPUTIME) })
    }
    /// Timings: `cargo test --release speed -- --ignored --nocapture`.
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "measures time"]
    fn speed() {
        let [coat, pants, hair, skin, bag] = [[0.5; 3]; 5];
        let walker = |i: usize| Walker {
            a: v3(i as f64 * 0.3, 0., 0.),
            b: v3(i as f64 * 0.3, 0.1, 30.),
            yaw: 0.2,
            length: 30.,
            phase: i as f64 * 0.01,
            speed: 1.2,
            rank: 0.,
            height: 1.,
            coat,
            pants,
            hair,
            skin,
            bag,
            style: i as u32 & 127,
        };
        let tile: Vec<Walker> = (0..400).map(walker).collect();
        let mut pieces = vec![];
        let start = busy();
        for i in 0..1000 {
            update_street_walkers(&mut pieces, [tile.as_slice()], v3(5., 1., 5.), i as f64, 30000., false);
        }
        println!("{} pieces of sidewalk walkers: {:?}", pieces.len(), (busy() - start) / 1000);
    }
}

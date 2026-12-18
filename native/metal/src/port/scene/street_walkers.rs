//! src/scene/street-walkers.ts
use crate::js::round;
use crate::material::Mat;
use crate::model::{Draw, Instance, Model, ModelId, SceneSink};
use crate::scene::geometry::random;
use crate::geom::{SphereGeometry, Vector3, color};
use seoul_math::{atan2, cos, hypot, sin};
use std::f64::consts::PI;

/// What the walkers ask of `SeoulLand`.
pub trait Footing {
    fn water(&self, x: f64, z: f64) -> bool;
    fn ground(&self, x: f64, z: f64) -> f64;
}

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
#[derive(Clone, Copy, Debug)]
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
/// Everyone drawn at the moment. Each body part is an instance of one ball.
#[derive(Default)]
pub struct Parade {
    pieces: Vec<Instance>,
    model: Option<ModelId>,
}
impl Parade {
    pub fn update<'a>(
        &mut self, tiles: impl IntoIterator<Item = &'a [Walker]>, eye: Vector3, elapsed: f64, clock: f64, enabled: bool,
        low: bool, sink: &mut dyn SceneSink,
    ) {
        self.pieces.clear();
        if enabled {
            update_street_walkers(&mut self.pieces, tiles, eye, elapsed, clock, low);
        }
        if self.model.is_none() && self.pieces.is_empty() {
            return;
        }
        let id = *self.model.get_or_insert_with(|| {
            let mut draw = Draw::new(SphereGeometry(&[0.5, 7., 5.]), Mat::BASE);
            draw.instances = vec![Instance { columns: [[0.; 3]; 4], color: [1.; 3] }; MAX_WALKERS * 20];
            draw.culled = false;
            draw.receive_shadow = true;
            let mut model = Model::default();
            model.push(draw);
            sink.insert(model)
        });
        sink.write_instances(id, 0, 0, &self.pieces);
        sink.set_instance_count(id, 0, self.pieces.len());
    }
    pub fn dispose(&mut self, sink: &mut dyn SceneSink) {
        if let Some(id) = self.model.take() {
            sink.remove(id);
        }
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
pub fn street_walkers(walkers: &mut Vec<Walker>, land: &impl Footing, start: [f64; 3], named: bool, s: &Side) {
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
    let heading = (w.yaw + (if back { PI } else { 0. }) + PI * turning) / 2.;
    // The body turns about the vertical, its pieces only about their x axis,
    // so most products of the two matrices are zero.
    let (qy, qw) = (sin(heading), cos(heading));
    let (yy, wy) = (qy * (qy + qy), qw * (qy + qy));
    let (ahead, across, size) = ((1. - yy) * w.height, wy * w.height, w.height);
    let mut add = |x: f64, y: f64, z: f64, a: f64, b: f64, c: f64, color: [f32; 3], pitch: f64| {
        let (xx, wx) = if pitch == 0. {
            (0., 0.)
        } else {
            let (qx, qw) = (sin(pitch / 2.), cos(pitch / 2.));
            (qx * (qx + qx), qw * (qx + qx))
        };
        let (by, bz) = ((1. - xx) * b, wx * b);
        let (cy, cz) = (-wx * c, (1. - xx) * c);
        let columns = [
            [ahead * a, 0., -across * a],
            [across * bz, size * by, ahead * bz],
            [across * cz, size * cy, ahead * cz],
            [ahead * x + across * z + at.x, size * y + at.y, -across * x + ahead * z + at.z],
        ];
        pieces.push(Instance { columns: columns.map(|c| c.map(|v| v as f32)), color });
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

/// Writes the pieces of everyone near the eye. `tiles` are the walkers of
/// the tiles in view, in the order each tile got its first one. `clock` is
/// the time of day in seconds.
pub fn update_street_walkers<'a>(
    pieces: &mut Vec<Instance>, tiles: impl IntoIterator<Item = &'a [Walker]>, eye: Vector3, elapsed: f64, clock: f64, low: bool,
) {
    pieces.clear();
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
    for (_, w) in nearby {
        draw(pieces, w, elapsed, eye);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v3;
    use serde_json::Value;

    fn rows(name: &str) -> Vec<Value> {
        let dir = std::env::var_os("PORT_ORACLE").expect("PORT_ORACLE names the folder of recordings");
        let path = std::path::Path::new(&dir).join(format!("street-walkers.{name}.json"));
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    }
    fn nums(v: &Value) -> Vec<f64> {
        v.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()
    }
    struct Ground {
        wet: f64,
    }
    impl Footing for Ground {
        fn water(&self, x: f64, _: f64) -> bool {
            (x - self.wet).abs() < 3.
        }
        fn ground(&self, _: f64, z: f64) -> f64 {
            if z > 90. { 2. } else { 0. }
        }
    }

    #[test]
    #[ignore = "needs the recordings of the web in PORT_ORACLE"]
    fn density_is_the_same() {
        for row in rows("density") {
            let row = nums(&row);
            assert_eq!(walking_density(row[0]), row[1], "{}", row[0]);
        }
    }
    /// `scripts/port/cases/street-walkers.mjs` with the same formulas.
    #[test]
    #[ignore = "needs the recordings of the web in PORT_ORACLE"]
    fn walkers_are_the_same() {
        for (n, street) in rows("streets").iter().enumerate() {
            // In the order the first walker of each appears, as the web keeps them.
            let mut tiles: Vec<(usize, Vec<Walker>)> = vec![];
            for p in street["sides"].as_array().unwrap() {
                let at = |name: &str| p[name].as_f64().unwrap();
                let row: [f64; 3] = nums(&p["row"]).try_into().unwrap();
                let (yaw, slope, block) = (at("yaw"), at("slope"), at("block"));
                let side = Side {
                    at: &|t, q, y| {
                        v3(
                            row[0] * 0.01 - q * cos(yaw) + t * sin(yaw),
                            y + t * slope,
                            row[1] * 0.2 + q * sin(yaw) + t * cos(yaw),
                        )
                    },
                    footpath: p["footpath"] == true,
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
                street_walkers(&mut made, &Ground { wet: at("wet") }, row, p["named"] == true, &side);
                let tile = at("tile") as usize;
                match tiles.iter_mut().find(|t| t.0 == tile) {
                    Some(t) => t.1.extend(made),
                    None if made.is_empty() => {}
                    None => tiles.push((tile, made)),
                }
            }
            let mut pieces = vec![];
            for (k, view) in street["views"].as_array().unwrap().iter().enumerate() {
                let at = |name: &str| view[name].as_f64().unwrap();
                let eye = nums(&view["eye"]);
                let hidden = view["hidden"] == true;
                let shown = tiles.iter().filter(|t| !hidden || t.0 == 0).map(|t| t.1.as_slice());
                let low = view["low"] == true;
                let eye = v3(eye[0], eye[1], eye[2]);
                update_street_walkers(&mut pieces, shown, eye, at("time"), at("clock"), low);
                let matrices: Vec<f64> = pieces.iter().flat_map(|p| p.matrix().elements).collect();
                let colors: Vec<f64> = pieces.iter().flat_map(|p| p.color).map(f64::from).collect();
                for (what, got, web) in [("matrix", matrices, &view["matrix"]), ("color", colors, &view["color"])] {
                    let web = nums(web);
                    assert_eq!(got.len(), web.len(), "{n}/{k} {what}");
                    let bad = (0..got.len()).filter(|i| got[*i] != web[*i]).collect::<Vec<_>>();
                    assert!(bad.is_empty(), "{n}/{k} {what}: {} of {} differ at {:?}", bad.len(), got.len(), &bad[..bad.len().min(8)]);
                }
            }
        }
    }
}

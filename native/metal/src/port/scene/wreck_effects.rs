//! src/scene/wreck-effects.ts: sparks, dust, smoke and torn-off pieces.
//! Everything is a function of the time since the derailment, so a paused or
//! repeated moment looks the same.
use super::derailment::{Blow, Wreck};
use super::geometry::{Random, random};
use crate::canvas::{Gradient, Pen, canvas_map, rgba};
use crate::geom::{BoxGeometry, Euler, Matrix4, PlaneGeometry, Quaternion, Vector3, color, rgb, v3};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{Mat, Material, Surfaces, mat};
use crate::model::{Draw, Instance, Model, ModelId, SceneSink};
use crate::scene::road_traffic::pool_draw;
use std::sync::Arc;

struct Spark {
    at: f64,
    life: f64,
    from: Vector3,
    speed: Vector3,
    floor: f64,
}
struct Puff {
    at: f64,
    life: f64,
    from: Vector3,
    vx: f64,
    vz: f64,
    rise: f64,
    small: f64,
    large: f64,
    spin: f64,
    dark: f64,
}
struct Piece {
    at: f64,
    from: Vector3,
    speed: Vector3,
    floor: f64,
    size: Vector3,
    turn: f64,
    axis: Vector3,
    color: [f64; 3],
}
const BANDS: usize = 8;
const SPARKS: usize = 720;
const PUFFS: usize = 170;
const PIECES: usize = 110;
const GRAVITY: f64 = 9.8;
const SPARK: Mat = mat("wreck-spark");
const FORWARD: Vector3 = v3(0., 0., 1.);
/// The draws: pieces, sparks, then the dust from thin to thick.
const DUST_DRAW: usize = 2;

fn draw_cloud(c: &Pen, w: f64, h: f64) {
    // A lumpy cloud without a hard edge.
    let rng = random(811.);
    for _ in 0..26 {
        let a = rng.next() * js::PI * 2.;
        let r = rng.next() * 27.;
        let (x, y) = (w / 2. + js::cos(a) * r, h / 2. + js::sin(a) * r);
        let s = 17. + rng.next() * 17.;
        let shade = 205. + (rng.next() * 50.).floor() as f32;
        let grey = |alpha: f32| rgba(shade, shade, shade, alpha);
        c.set_fill_style(Gradient::radial(x, y, 0., x, y, s).stop(0., grey(0.3)).stop(1., grey(0.)));
        c.fill_rect(0., 0., w, h);
    }
}
fn effect_materials(kit: &Surfaces) -> [Mat; BANDS] {
    let name = |i: usize| format!("wreck-dust-{i}");
    if !kit.has(SPARK) {
        kit.set("wreck-spark", Material { color: rgb(5.2, 3.1, 1.1), ..Material::basic() });
        let map = Arc::new(canvas_map(128., 128., draw_cloud));
        for i in 0..BANDS {
            let opacity = 0.8 * js::pow((i as f64 + 1.) / BANDS as f64, 1.35);
            let dust = Material { map: Some(map.clone()), transparent: true, depth_write: false, opacity, airy: true, ..Material::basic() };
            kit.set(&name(i), dust);
        }
    }
    std::array::from_fn(|i| mat(&name(i)))
}

/// Instances of one frame, by draw.
type Lists = [Vec<Instance>; DUST_DRAW + BANDS];
pub struct WreckEffects {
    sparks: Vec<Spark>,
    puffs: Vec<Puff>,
    pieces: Vec<Piece>,
    /// Where smoke keeps rising after everything has stopped.
    vents: Vec<Vector3>,
    lists: Lists,
    /// Which pieces and sparks those are. The lists close up as sparks go out.
    names: [Vec<u64>; DUST_DRAW],
}
struct Maker<'a> {
    wreck: &'a Wreck,
    width: f64,
    rng: Random,
    out: WreckEffects,
}
impl Maker<'_> {
    fn next(&self) -> f64 {
        self.rng.next()
    }
    fn spread(&self) -> f64 {
        self.rng.next() * 2. - 1.
    }
    fn at(&self, car: usize, t: f64, x: f64, y: f64, z: f64) -> Vector3 {
        self.wreck.pose(car, t, self.width).point(x, y, z)
    }
    fn speed(&self, car: usize, t: f64) -> Vector3 {
        let a = self.at(car, t, 0., 1., 0.);
        *self.at(car, t + 0.1, 0., 1., 0.).sub(a).multiply_scalar(10.)
    }
    fn burst(&mut self, t: f64, p: Vector3, v: Vector3, force: f64, n: f64, floor: f64) {
        for _ in 0..n as usize {
            let at = t + self.next() * 0.12;
            let life = 0.35 + self.next() * 0.85;
            let from = v3(p.x + self.spread() * 0.5, p.y + self.next() * 0.3, p.z + self.spread() * 0.5);
            let speed = v3(
                v.x * 0.7 + self.spread() * (3. + 7. * force),
                1. + self.next() * (3. + 6. * force),
                v.z * 0.7 + self.spread() * (3. + 7. * force),
            );
            self.out.sparks.push(Spark { at, life, from, speed, floor });
        }
    }
    fn cloud(&mut self, t: f64, p: Vector3, v: Vector3, size: f64, dark: f64) {
        let life = 2.6 + self.next() * 2.6;
        let from = v3(p.x + self.spread() * 1.2, p.y + 0.3 + self.next() * 0.6, p.z + self.spread() * 1.2);
        let (vx, vz) = (v.x * 0.34 + self.spread(), v.z * 0.34 + self.spread());
        let rise = 0.45 + self.next() * 0.8;
        let small = 0.7 + self.next() * 0.5;
        let large = size * (2.7 + self.next() * 2.4);
        let spin = self.next() * 6.3;
        self.out.puffs.push(Puff { at: t, life, from, vx, vz, rise, small, large, spin, dark });
    }
}

impl WreckEffects {
    pub fn new(wreck: &Wreck, length: f64, width: f64) -> Self {
        let out = Self { sparks: vec![], puffs: vec![], pieces: vec![], vents: vec![], lists: Default::default(), names: Default::default() };
        let mut m = Maker { wreck, width, rng: random(4211.), out };
        for hit in &wreck.impacts {
            let v = m.speed(hit.car, hit.at);
            let low = matches!(hit.kind, Blow::Derail | Blow::Fall);
            let z = match hit.kind {
                Blow::Break => if wreck.broken == Some(hit.car) { 0. } else { length / 2. },
                Blow::Crash => -length / 2.,
                _ => (if m.next() > 0.5 { 1. } else { -1. }) * length / 2.,
            };
            let across = m.spread() * width * 0.4;
            let p = m.at(hit.car, hit.at, across, if low { 0.25 } else { 0.9 + m.next() * 1.4 }, z);
            let floor = m.at(hit.car, hit.at, 0., -0.1, 0.).y;
            m.burst(hit.at, p, v, hit.force, js::round(6. + 22. * hit.force), floor);
            for i in 0..2 + js::round(4. * hit.force) as usize {
                let dark = if hit.kind == Blow::Break { 0.55 } else { 0.1 * m.next() };
                m.cloud(hit.at + i as f64 * 0.05, p, v, 0.9 + hit.force * 0.9, dark);
            }
            if hit.kind == Blow::Derail || hit.force < 0.3 {
                continue;
            }
            // Panels, brackets and glass.
            for _ in 0..js::round(3. + 9. * hit.force) as usize {
                if m.out.pieces.len() >= PIECES {
                    break;
                }
                let flat = m.next() < 0.55;
                let pane = m.next() < 0.3;
                let from = v3(p.x + m.spread(), p.y + m.next(), p.z + m.spread());
                let speed = v3(
                    v.x * 0.5 + m.spread() * (2. + 4. * hit.force),
                    2. + m.next() * (2. + 4. * hit.force),
                    v.z * 0.5 + m.spread() * (2. + 4. * hit.force),
                );
                let w = if flat { 0.3 + m.next() * 0.9 } else { 0.06 + m.next() * 0.1 };
                let h = if flat { 0.02 } else { 0.05 + m.next() * 0.08 };
                let l = 0.3 + m.next() * if flat { 1.1 } else { 1.5 };
                let turn = 2. + m.next() * 9.;
                let axis = *v3(m.spread(), m.spread(), m.spread()).normalize();
                let paint = if pane {
                    0x9fb4b8
                } else if m.next() < 0.5 {
                    0x8b9196
                } else {
                    0x474b50
                };
                let color = color(paint).to_array();
                m.out.pieces.push(Piece { at: hit.at, from, speed, floor: floor + 0.03, size: v3(w, h, l), turn, axis, color });
            }
        }
        // Wheels and bogies plough through the ballast until the cars stop.
        for car in (0..wreck.cars).filter(|car| wreck.loose[*car]) {
            let mut t = wreck.impacts.iter().find(|k| k.car == car && k.kind == Blow::Derail).map_or(0., |k| k.at);
            while t < wreck.duration - 0.5 {
                let v = m.speed(car, t);
                let fast = (v.x * v.x + v.z * v.z).sqrt();
                if fast < 1.6 {
                    break;
                }
                let x = if m.next() > 0.5 { 1. } else { -1. } * 0.8;
                let z = if m.next() > 0.5 { 1. } else { -1. } * length * 0.36;
                let p = m.at(car, t, x, 0.05, z);
                if m.next() < 0.62 {
                    m.burst(t, p, v, 0.15, js::round(1. + fast * 0.16), p.y - 0.15);
                }
                if m.next() < 0.85 {
                    m.cloud(t, p, v, 0.75 + fast * 0.045, 0.05);
                }
                t += 0.13;
            }
        }
        let end = wreck.duration;
        let mut vents = vec![];
        if wreck.strength > 0.45 {
            if let Some(broken) = wreck.broken {
                vents.push(m.at(broken, end, 0., 1.6, 0.));
            }
            let first = wreck.impacts.first().map_or(0, |k| k.car);
            vents.push(m.at((wreck.cars - 1).min(first), end, 0.4, 1., -length * 0.36));
        }
        let mut out = m.out;
        out.vents = vents;
        out.sparks.sort_by(|a, b| a.at.total_cmp(&b.at));
        if out.sparks.len() > 2400 {
            let every = out.sparks.len().div_ceil(2400);
            let mut i = 0;
            out.sparks.retain(|_| {
                i += 1;
                (i - 1) % every == 0
            });
        }
        out
    }
    /// What the renderer draws, empty until the first `update`.
    pub fn model(kit: &Surfaces) -> Model {
        let dust = effect_materials(kit);
        let cube = Arc::new(BoxGeometry(&[]).bound());
        let plane = Arc::new(PlaneGeometry(&[]).bound());
        let mut out = Model::default();
        out.push(Draw { cast_shadow: true, receive_shadow: true, ..pool_draw(&cube, Mat::STEEL, PIECES) });
        out.push(pool_draw(&cube, SPARK, SPARKS));
        for key in dust {
            out.push(Draw { order: 7., ..pool_draw(&plane, key, PUFFS) });
        }
        out
    }
    /// `t` runs on after the train has stopped. `glow`: brightness of the day.
    pub fn arrange(&mut self, t: f64, eye: Vector3, glow: f64) -> &Lists {
        self.lists.iter_mut().for_each(Vec::clear);
        self.names.iter_mut().for_each(Vec::clear);
        let [pieces, sparks, dust @ ..] = &mut self.lists;
        let [which_piece, which_spark] = &mut self.names;
        let place = |at: Vector3, turn: Quaternion, size: Vector3, color: [f64; 3]| Instance::new(Matrix4::new().compose(at, turn, size), color);
        for (s, who) in self.sparks.iter().zip(0..) {
            let age = t - s.at;
            if age < 0. {
                break;
            }
            if age > s.life || sparks.len() >= SPARKS {
                continue;
            }
            let left = 1. - age / s.life;
            let mut y = s.from.y + s.speed.y * age - GRAVITY * 0.5 * age * age;
            let vy = s.speed.y - GRAVITY * age;
            if y < s.floor {
                y = s.floor + 0.02;
            }
            let mut way = v3(s.speed.x, if y > s.floor + 0.03 { vy } else { 0.1 }, s.speed.z);
            let v = js::or(way.length(), 1.);
            let turn = *Quaternion::default().set_from_unit_vectors(FORWARD, *way.divide_scalar(v));
            let thin = 0.018 + 0.014 * left;
            let glare = [0.25 + 0.75 * left, (0.12 + 0.88 * left) * left, left * left * left];
            which_spark.push(who);
            sparks.push(place(v3(s.from.x + s.speed.x * age, y, s.from.z + s.speed.z * age), turn, v3(thin, thin, 0.05 + v * 0.026 * left), glare));
        }
        let mut puff = |p: &Puff, age: f64| {
            let u = age / p.life;
            let alpha = smoothstep(0., 0.07, u) * (1. - smoothstep(0.25, 1., u));
            let band = (BANDS - 1).min((alpha * BANDS as f64).floor() as usize);
            if alpha < 0.05 || dust[band].len() >= PUFFS {
                return;
            }
            let drift = 1. - js::exp(-age * 1.7);
            let at = v3(p.from.x + p.vx * drift, p.from.y + p.rise * age, p.from.z + p.vz * drift);
            let mut way = *eye.clone().sub(at);
            let far = js::or(way.length(), 1.);
            // Never a sheet right in front of the lens.
            if far < 1.2 {
                return;
            }
            let mut turn = *Quaternion::default().set_from_unit_vectors(FORWARD, *way.divide_scalar(far));
            turn.multiply(*Quaternion::default().set_from_axis_angle(FORWARD, p.spin + age * 0.12));
            let size = mix(p.small, p.large, 1. - (1. - u) * (1. - u));
            let shade = glow * (1. - p.dark);
            dust[band].push(place(at, turn, v3(size, size, 1.), [shade * 0.74, shade * 0.69, shade * 0.62]));
        };
        for p in &self.puffs {
            let age = t - p.at;
            if age > 0. && age < p.life {
                puff(p, age);
            }
        }
        for (i, v) in self.vents.iter().enumerate() {
            let from = 1.5 + i as f64 * 0.4;
            let every = 0.55;
            let mut k = js::max(0., js::ceil((t - 7. - from) / every));
            while from + k * every < t {
                let r = random(k * 193. + i as f64 * 17.);
                let at = from + k * every;
                k += 1.;
                // The wreck is still moving in the first seconds.
                if at < 3. {
                    continue;
                }
                let x = v.x + r.next() * 0.6;
                let z = v.z + r.next() * 0.6;
                let vx = 1.5 + r.next();
                let vz = 0.7 * r.next();
                let rise = 0.95 + 0.3 * r.next();
                let large = 4.2 + 1.6 * r.next();
                let spin = r.next() * 6.3;
                puff(&Puff { at, life: 7., from: v3(x, v.y, z), vx, vz, rise, small: 0.45, large, spin, dark: 0.68 }, t - at);
            }
        }
        for (p, who) in self.pieces.iter().zip(0..) {
            let age = t - p.at;
            if age < 0. {
                continue;
            }
            // Time in the air until it lies flat on the ground.
            let vy = p.speed.y;
            let fall = (vy + (vy * vy + 2. * GRAVITY * js::max(0., p.from.y - p.floor)).sqrt()) / GRAVITY;
            let air = js::min(age, fall);
            let slide = if age > fall { 0.35 * (1. - js::exp(-(age - fall) * 3.)) } else { 0. };
            let y = if age > fall { p.floor } else { p.from.y + vy * air - GRAVITY * 0.5 * air * air };
            let at = v3(p.from.x + p.speed.x * (air + slide), y, p.from.z + p.speed.z * (air + slide));
            let turn = if age > fall {
                *Quaternion::default().set_from_euler(Euler::new(0., p.turn * fall, 0.))
            } else {
                *Quaternion::default().set_from_axis_angle(p.axis, p.turn * air)
            };
            which_piece.push(who);
            pieces.push(place(at, turn, p.size, p.color));
        }
        &self.lists
    }
    pub fn update(&mut self, sink: &mut dyn SceneSink, id: ModelId, t: f64, eye: Vector3, glow: f64) {
        self.arrange(t, eye, glow);
        let follows = sink.follows();
        for (i, list) in self.lists.iter().enumerate() {
            if !list.is_empty() {
                if let Some(names) = self.names.get(i).filter(|_| follows) {
                    sink.name_instances(id, i, names);
                }
                sink.write_instances(id, i, 0, list);
            }
            sink.set_instance_count(id, i, list.len());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Where each spark was, by its name.
    #[derive(Default)]
    struct Roll {
        names: Vec<u64>,
        places: HashMap<u64, f32>,
    }
    impl SceneSink for Roll {
        fn insert(&mut self, _: Model) -> ModelId {
            ModelId(0)
        }
        fn remove(&mut self, _: ModelId) {}
        fn set_transform(&mut self, _: ModelId, _: usize, _: &Matrix4) {}
        fn set_node_visible(&mut self, _: ModelId, _: usize, _: bool) {}
        fn set_draw_visible(&mut self, _: ModelId, _: usize, _: bool) {}
        fn follows(&self) -> bool {
            true
        }
        fn name_instances(&mut self, _: ModelId, draw: usize, who: &[u64]) {
            assert_eq!(draw, 1);
            self.names = who.to_vec();
        }
        fn write_instances(&mut self, _: ModelId, _: usize, _: usize, instances: &[Instance]) {
            let names = std::mem::take(&mut self.names);
            assert_eq!(names.len(), instances.len());
            for (who, i) in names.into_iter().zip(instances) {
                let x = i.columns[3][0];
                assert_eq!(*self.places.entry(who).or_insert(x), x, "another spark");
            }
        }
        fn set_instance_count(&mut self, _: ModelId, _: usize, _: usize) {}
        fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
        fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {}
    }

    /// The renderer takes the dust out of the list and draws it last, so nothing may come after it.
    #[test]
    fn only_the_dust_is_airy_and_it_comes_last() {
        let kit = Surfaces::open();
        let model = WreckEffects::model(&kit);
        assert_eq!(model.draws.len(), DUST_DRAW + BANDS);
        let last = model.draws.iter().map(|d| d.order).fold(0., f64::max);
        for (i, d) in model.draws.iter().enumerate() {
            let m = kit.material(d.material);
            assert_eq!(m.airy, i >= DUST_DRAW, "{i}");
            assert!(!m.airy || m.transparent && !m.depth_write && d.order == last, "{i}");
        }
    }

    #[test]
    fn a_spark_keeps_its_name_when_others_go_out() {
        let spark = |life, x| Spark { at: 0., life, from: v3(x, 1., 0.), speed: v3(0., 1., 0.), floor: 0. };
        let sparks = vec![spark(0.3, 0.), spark(1., 0.5), spark(0.6, 1.), spark(1., 1.5)];
        let mut effects = WreckEffects { sparks, puffs: vec![], pieces: vec![], vents: vec![], lists: Default::default(), names: Default::default() };
        let mut roll = Roll::default();
        for (t, left) in [(0.1, 4), (0.4, 3), (0.8, 2)] {
            effects.update(&mut roll, ModelId(0), t, v3(0., 2., 9.), 1.);
            assert_eq!(effects.lists[1].len(), left);
        }
        assert_eq!(roll.places.len(), 4);
        assert_eq!(effects.names[1], [1, 3]);
    }
}

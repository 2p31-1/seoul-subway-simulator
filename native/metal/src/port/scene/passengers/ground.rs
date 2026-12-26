//! The soft shade of people on the floor. Under the ceilings of trains and
//! stations no light casts a shadow, and without this they seem to float.
use super::rig::{FOOT, Foot, REST, Stance, V3, ease, leg};
use crate::geom::{Matrix4, PlaneGeometry, Sphere, v3};
use crate::material::{Mat, Material, Surfaces, mat};
use crate::model::{Draw, Instance, Model, ModelId, SceneSink};
use seoul_math::{cos, sin};
use std::sync::Arc;

const SHADE: Mat = mat("riders-ground");

pub fn set_material(kit: &Surfaces) {
    // That of things on a platform, but weaker: those of two feet and of a
    // seat lie over each other. An estimate, to look like a car in the light
    // of its whole ceiling.
    let soft = kit.material(Mat::SHADOW).plain_copy();
    kit.set("riders-ground", Material { opacity: 0.45, polygon_offset: Some([-1., -2.]), ..soft });
}

/// From further away one does not see it.
const SEEN: f64 = 18.5;
/// Over the floor, and over the studs of tactile tiles.
const OVER: f64 = 0.010;
/// Breadth and length of the shade of a foot. It fades towards its rim.
const FEET: [f64; 2] = [0.29, 0.52];
/// The same below the seat of somebody, behind the feet.
const SEAT: [f64; 2] = [0.52, 0.66];
/// A foot this high leaves none.
const HIGH: f64 = 0.10;

#[derive(Default)]
pub struct Ground {
    list: Vec<Instance>,
    model: Option<(ModelId, usize)>,
    shown: bool,
}

/// The lowest point of a shoe, be it on its heel or its toes.
fn sole(f: &Foot, height: f64) -> f64 {
    let ankle = REST[leg(0, FOOT)][1];
    let below = |along: f64| ankle * cos(f.pitch) + along * sin(f.pitch);
    f.at[1] - below(0.125).max(below(-0.075)) * height
}

impl Ground {
    pub fn clear(&mut self) {
        self.list.clear();
    }
    /// The shade of somebody at `at` who faces `yaw`.
    pub fn add(&mut self, s: &Stance, height: f64, at: V3, yaw: f64, far: f64) {
        if far > SEEN {
            return;
        }
        let soles = s.feet.map(|f| sole(&f, height));
        let floor = soles[0].min(soles[1]);
        let mut lay = |[x, z]: [f64; 2], turn: f64, [w, l]: [f64; 2]| {
            let (y, c) = (sin(yaw), cos(yaw));
            let (fy, fc) = (sin(yaw + turn), cos(yaw + turn));
            let columns = [[-fc * w, 0., fy * w], [fy * l, 0., fc * l], [0., 1., 0.], [at[0] + x * c + z * y, at[1] + floor + OVER, at[2] - x * y + z * c]];
            self.list.push(Instance { columns: columns.map(|c| c.map(|v| v as f32)), color: [1.; 3] });
        };
        for (f, sole) in s.feet.iter().zip(soles) {
            let part = 1. - ease((sole - floor - 0.01) / HIGH);
            if part > 0.05 {
                // The middle of the shoe is before the ankle.
                let ahead = 0.05 * height;
                lay([f.at[0] + ahead * sin(f.yaw), f.at[2] + ahead * cos(f.yaw)], f.yaw, FEET.map(|v| v * height * part));
            }
        }
        // Whoever sits is low over the feet, which are in front.
        if s.hips[1] - floor < 0.65 * height {
            let back = 0.5 * (s.feet[0].at[2] + s.feet[1].at[2]) - 0.20;
            lay([s.hips[0], back], 0., SEAT);
        }
    }
    pub fn sync(&mut self, sink: &mut dyn SceneSink, base: Matrix4, bounds: Option<Sphere>) {
        let n = self.list.len();
        if n == 0 {
            if std::mem::take(&mut self.shown) {
                sink.set_instance_count(self.model.unwrap().0, 0, 0);
            }
            return;
        }
        if self.model.is_none_or(|m| m.1 < n) {
            let room = n.next_power_of_two().max(16);
            let mut model = Model::default();
            let node = model.node(0, base);
            let mut draw = Draw::new(Arc::new(PlaneGeometry(&[]).bound()), SHADE);
            draw.instances = vec![Instance { columns: [[0.; 3]; 4], color: [1.; 3] }; room];
            draw.order = 1.;
            draw.culled = bounds.is_some();
            draw.sphere = Some(bounds.unwrap_or(Sphere::new(v3(0., 0., 0.), 1e6)));
            draw.node = node;
            model.push(draw);
            if let Some((old, _)) = self.model.replace((sink.insert(model), room)) {
                sink.remove(old);
            }
        }
        let (id, _) = self.model.unwrap();
        sink.write_instances(id, 0, 0, &self.list);
        sink.set_instance_count(id, 0, n);
        self.shown = true;
    }
    pub fn place(&self, sink: &mut dyn SceneSink, base: &Matrix4) {
        if let Some((id, _)) = self.model.filter(|_| self.shown) {
            sink.set_transform(id, 1, base);
        }
    }
    pub fn model(&self) -> Option<ModelId> {
        self.model.map(|m| m.0)
    }
    pub fn dispose(&mut self, sink: &mut dyn SceneSink) {
        if let Some((id, _)) = self.model.take() {
            sink.remove(id);
        }
        self.shown = false;
    }
}

#[cfg(test)]
mod tests {
    use super::super::{act, look::look};
    use super::*;

    /// Both shoes of whoever stands or sits are on it, and it is on the floor.
    #[test]
    fn it_lies_under_both_feet() {
        for who in 0..200 {
            let l = look(who, false);
            for (s, seated) in [(act::standing(&l, 2., 0.), false), (act::seated(&l, 2., false), true)] {
                let (mut g, at, yaw) = (Ground::default(), [3., 1.1, -2.], 0.7);
                g.add(&s, l.build.height, at, yaw, 2.);
                assert!(g.list.len() >= 2 || seated, "{who}");
                assert_eq!(g.list.iter().any(|i| i.columns[0].iter().map(|v| v * v).sum::<f32>() > 0.24), seated, "{who}");
                for i in &g.list {
                    assert!((i.columns[3][1] - 1.11).abs() < 0.03, "{who}: {}", i.columns[3][1]);
                }
                for f in &s.feet {
                    let to = [at[0] + f.at[0] * cos(yaw) + f.at[2] * sin(yaw), at[2] - f.at[0] * sin(yaw) + f.at[2] * cos(yaw)];
                    let near = g.list.iter().map(|i| (f64::from(i.columns[3][0]) - to[0]).hypot(f64::from(i.columns[3][2]) - to[1])).fold(f64::MAX, f64::min);
                    assert!(near < 0.12 || sole(f, l.build.height) > 0.03, "{who}: {near}");
                }
                // From too far away there is none.
                g.clear();
                g.add(&s, l.build.height, at, yaw, 30.);
                assert!(g.list.is_empty());
            }
        }
    }
}

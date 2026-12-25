//! src/scene/emergency.ts: fire engines, ambulances and police cars at the
//! scene. Their bodies and words are in `props::road_cars::service`.
use super::derailment::{Embankment, Surroundings, Wreck};
use super::props::road_cars::service;
use super::road_models::fleet_material;
use super::seongsu::junction_piers;
use crate::canvas::canvas_map;
use crate::course::Course;
use crate::geom::{BoxGeometry, Color, Euler, Matrix4, Order, Quaternion, Vector3, color, v3};
use crate::js;
use crate::material::{Mat, Material, Surfaces, mat};
use crate::model::{Draw, Instance, Model, ModelId, SceneSink};

use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Engine,
    Ambulance,
    Police,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Responder {
    pub kind: Kind,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
}
/// Direction and surface of a level road at a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Street {
    pub yaw: f64,
    pub y: f64,
}
/// What else stands around the track.
pub trait Site: Surroundings {
    fn on_track(&self, x: f64, z: f64, w: f64, l: f64, yaw: f64) -> bool;
    fn water(&self, x: f64, z: f64) -> bool;
    /// Below or on a bridge of a road.
    fn overpass(&self, x: f64, z: f64) -> bool;
    fn street(&self, x: f64, z: f64) -> Option<Street>;
}
const ORDER: [Kind; 7] = [Kind::Engine, Kind::Ambulance, Kind::Police, Kind::Ambulance, Kind::Engine, Kind::Police, Kind::Ambulance];
/// Length with room to walk around.
fn room(kind: Kind) -> f64 {
    match kind {
        Kind::Engine => 9.6,
        Kind::Ambulance => 6.8,
        Kind::Police => 6.2,
    }
}

/// Flat ground near `d` without rails, roofs, water or wreckage on it.
pub fn responders(c: &Course, d: f64, wreck: &Wreck, width: f64, around: &dyn Site) -> Vec<Responder> {
    let mut debris = vec![];
    if !wreck.closed {
        for i in 0..wreck.bodies() {
            let p = wreck.pose(i, 99., width);
            debris.extend([-8., -3., 3., 8.].map(|z| p.point(0., 0., z)));
        }
    }
    // Out of a tunnel the crews gather in the street above, further away if
    // need be.
    let closed = wreck.closed;
    let mut places: Vec<(Responder, f64)> = vec![];
    // A mountain or a river may lie above, or a river under a bridge. Then
    // look further along the line.
    let rings: &[(f64, f64)] = if closed { &[(420., 14.), (1700., 34.)] } else { &[(66., 6.), (150., 12.), (1300., 26.)] };
    for &(reach, step) in rings {
        if places.len() > 12 {
            break;
        }
        let piers = junction_piers(c, d - reach, d + reach);
        let mut along = -reach;
        while along <= reach {
            let p = c.frame(d + along);
            let bank = (!closed).then(|| Embankment::new(c, d + along));
            for side in [-1., 1.] {
                let mut lateral = if closed { 0. } else { 8. };
                while lateral <= if closed || reach < 100. { 40. } else { 76. } {
                    let (x, z) = (p.x - p.dz * side * lateral, p.z + p.dx * side * lateral);
                    let far = lateral;
                    lateral += if closed || reach > 200. { 8. } else { 3. };
                    let street = around.street(x, z);
                    let mut yaw = p.yaw + if along > 0. { 0. } else { js::PI } + side * 0.22;
                    // On a road along it, facing the train.
                    if let Some(s) = street {
                        yaw = s.yaw + if js::cos(s.yaw - yaw) < 0. { js::PI } else { 0. };
                    }
                    let land = around.ground(x, z);
                    let y = street.map_or(land, |s| s.y);
                    if !y.is_finite() {
                        continue;
                    }
                    let (sn, cs) = (js::sin(yaw), js::cos(yaw));
                    // Not inside the slope below the tracks.
                    let bank = bank.as_ref().filter(|_| street.is_none());
                    let clear = bank.is_none_or(|b| b.top(x, y, z) < y);
                    let flat = clear && [[1.6, 4.6], [-1.6, 4.6], [1.6, -4.6], [-1.6, -4.6]].iter().all(|[u, v]| {
                        let (a, b) = (x + u * cs + v * sn, z - u * sn + v * cs);
                        !(street.is_none() && (around.ground(a, b) - y).abs() > 0.55
                            || around.roof(a, b) > f64::NEG_INFINITY
                            || around.water(a, b)
                            || bank.is_some_and(|k| k.top(a, y, b) > y + 0.1))
                    });
                    if !flat || around.roof(x, z) > f64::NEG_INFINITY || around.on_track(x, z, 4., 10., yaw) || around.overpass(x, z) {
                        continue;
                    }
                    // The pier is 0.86 m in radius, and the vehicles are turned a little below.
                    if piers.iter().any(|[u, v]| ((u - x) * cs - (v - z) * sn).abs() < 2.9 && ((u - x) * sn + (v - z) * cs).abs() < 5.9) {
                        continue;
                    }
                    let yard = |[u, v]: [f64; 2]| around.yard(x + u * cs + v * sn, z - u * sn + v * cs);
                    if street.is_none() && [[0., 0.], [3., 6.], [-3., 6.], [3., -6.], [-3., -6.]].into_iter().any(yard) {
                        continue;
                    }
                    if debris.iter().any(|q| (q.x - x) * (q.x - x) + (q.z - z) * (q.z - z) < 64.) {
                        continue;
                    }
                    // Between walls they would hardly be seen.
                    let walls = [[13., 0.], [-13., 0.], [0., 13.], [0., -13.]].iter().filter(|[u, v]| around.roof(x + u, z + v) > f64::NEG_INFINITY).count();
                    let cost = walls as f64 * 9.
                        + along.abs() * if closed { 1. } else { 0.8 }
                        + far
                        + if closed { 0. } else { (y - p.y).abs() * 2.5 }
                        + if street.is_some() {
                            0.
                        } else if closed {
                            160.
                        } else {
                            14.
                        }
                        + if street.is_none() && around.woods(x, z) { 25. } else { 0. };
                    places.push((Responder { kind: Kind::Engine, x, y, z, yaw }, cost));
                }
            }
            along += step;
        }
    }
    places.sort_by(|a, b| a.1.total_cmp(&b.1));
    // The rest park near the first.
    if let Some((lead, _)) = places.first().copied() {
        for (p, cost) in &mut places {
            *cost += 1.1 * js::hypot(&[p.x - lead.x, p.z - lead.z]);
        }
        places.sort_by(|a, b| a.1.total_cmp(&b.1));
    }
    let mut out: Vec<Responder> = vec![];
    for kind in ORDER {
        let free = |p: &Responder| {
            out.iter().all(|o| {
                let gap = (room(kind) + room(o.kind)) * 0.5;
                (o.x - p.x) * (o.x - p.x) + (o.z - p.z) * (o.z - p.z) > gap * gap
            })
        };
        if let Some((p, _)) = places.iter().find(|(p, _)| free(p)) {
            out.push(Responder { kind, yaw: p.yaw + ((out.len() % 3) as f64 - 1.) * 0.13, ..*p });
        }
    }
    out
}

const SIGNS: Mat = mat("emergency-signs");
const BEACON: Mat = mat("emergency-beacon");
fn materials(kit: &Surfaces) -> Mat {
    if !kit.has(SIGNS) {
        let map = Some(Arc::new(canvas_map(service::SHEET, service::SHEET, |c, _, _| service::draw_sheet(c))));
        kit.set("emergency-signs", Material { map, transparent: true, depth_write: false, polygon_offset: Some([-1., -4.]), roughness: 0.42, metalness: 0.08, ..Material::standard() });
        // Too bright for its colour to be exact, like the lamps themselves.
        kit.set("emergency-beacon", Material::basic());
    }
    fleet_material(kit)
}
/// Flashing lamps: x, y, z and size of each, and whether it is blue.
fn bar(kind: Kind) -> &'static [([f64; 6], bool)] {
    match kind {
        Kind::Engine => &service::ENGINE_LAMPS,
        Kind::Ambulance => &service::AMBULANCE_LAMPS,
        Kind::Police => &service::POLICE_LAMPS,
    }
}

/// One lamp of a beacon at a moment: two quick flashes, then the other side.
pub fn flash(t: f64, k: usize) -> f64 {
    let u = (t * 1.45 + (k % 2) as f64 * 0.5 + (k / 2) as f64 * 0.23) % 1.;
    if u < 0.12 || u > 0.2 && u < 0.32 { 1. } else { 0.045 }
}

/// Light thrown by one of the vehicles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glare {
    pub position: Vector3,
    pub color: Color,
    pub intensity: f64,
}
pub struct Emergency {
    pub places: Vec<Responder>,
    lamps: Vec<Instance>,
    blue: Vec<bool>,
    beacon: usize,
}
impl Emergency {
    pub fn new(kit: &Surfaces, places: Vec<Responder>) -> (Self, Model) {
        let fleet = materials(kit);
        let mut model = Model::default();
        let (mut lamps, mut blue) = (vec![], vec![]);
        for kind in [Kind::Engine, Kind::Ambulance, Kind::Police] {
            let stands: Vec<Matrix4> = places.iter().filter(|p| p.kind == kind).map(|p| {
                let turn = *Quaternion::default().set_from_euler(Euler::ordered(0., p.yaw, 0., Order::XYZ));
                *Matrix4::new().compose(v3(p.x, p.y + 0.03, p.z), turn, v3(1., 1., 1.))
            }).collect();
            if stands.is_empty() {
                continue;
            }
            let made = match kind {
                Kind::Engine => service::engine(),
                Kind::Ambulance => service::ambulance(),
                Kind::Police => service::police(),
            };
            for (shape, key) in [(made.body, fleet), (made.films, SIGNS)] {
                let list = stands.iter().map(|m| Instance::new(m, [1.; 3])).collect();
                let draw = Draw::instanced(&Arc::new(shape.bound()), key, list);
                model.push(Draw { cast_shadow: true, receive_shadow: true, ..draw });
            }
            for stand in &stands {
                for ([x, y, z, w, h, l], b) in bar(kind) {
                    let part = *Matrix4::new().make_scale(*w, *h, *l).set_position(*x, *y, *z);
                    lamps.push(Instance::new(Matrix4::new().multiply_matrices(*stand, part), [1.; 3]));
                    blue.push(*b);
                }
            }
        }
        let beacon = model.draws.len();
        let mut out = Self { places, lamps, blue, beacon };
        out.arrange(0.);
        if !out.lamps.is_empty() {
            model.push(Draw::instanced(&Arc::new(BoxGeometry(&[]).bound()), BEACON, out.lamps.clone()));
        }
        (out, model)
    }
    fn arrange(&mut self, t: f64) {
        for (i, (lamp, blue)) in self.lamps.iter_mut().zip(&self.blue).enumerate() {
            let on = flash(t + (i / 4) as f64 * 0.31, i);
            let c = if *blue { [0.25 * on, 0.7 * on, 5.5 * on] } else { [5.5 * on, 0.22 * on, 0.12 * on] };
            lamp.color = c.map(|v| v as f32);
        }
    }
    pub fn update(&mut self, sink: &mut dyn SceneSink, id: ModelId, t: f64) {
        self.arrange(t);
        if !self.lamps.is_empty() {
            sink.write_instances(id, self.beacon, 0, &self.lamps);
        }
    }
    /// Light of the nearest vehicles, brightest lamp first.
    pub fn light(&self, i: usize, t: f64) -> Option<Glare> {
        let p = self.places.get(i)?;
        let k = (t * 2.9 + i as f64).floor() as usize % 2;
        let police = p.kind == Kind::Police;
        // The blue lamp of a police car is on its right, at -X.
        let side = if (k == 1) != police { 1. } else { -1. };
        Some(Glare {
            position: v3(
                p.x + js::cos(p.yaw) * 0.5 * side,
                p.y + if police { 2.1 } else { 3.2 },
                p.z - js::sin(p.yaw) * 0.5 * side,
            ),
            color: color(if police && k == 1 { 0x2a66ff } else { 0xff2a18 }),
            intensity: 46. * flash(t + i as f64 * 0.31, k),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::derailment::tests::Country;

    impl Site for Country {
        fn on_track(&self, x: f64, z: f64, _: f64, _: f64, _: f64) -> bool {
            (x / 17.).floor() % 6. == 0. && (z / 13.).floor() % 5. == 0.
        }
        fn water(&self, x: f64, _: f64) -> bool {
            (x / 90.).floor() % 8. == 0.
        }
        fn overpass(&self, x: f64, z: f64) -> bool {
            ((x - z) / 22.).floor() % 7. == 0.
        }
        fn street(&self, x: f64, z: f64) -> Option<Street> {
            ((z / 30.).floor() % 6. == 0.).then_some(Street { yaw: 0.4, y: 40.6 + 0.004 * x })
        }
    }
    /// Every kind brings its body, its words and its lamps, and the beam of
    /// the blue lamp comes from the side where that lamp is.
    #[test]
    fn help_comes_with_words_and_lamps() {
        let kit = Surfaces::open();
        let stand = |kind, x| Responder { kind, x, y: 0., z: 0., yaw: 0. };
        let places = vec![stand(Kind::Engine, 0.), stand(Kind::Ambulance, 10.), stand(Kind::Police, 20.)];
        let (help, all) = Emergency::new(&kit, places);
        assert_eq!(all.draws.len(), 7);
        assert_eq!(all.draws[6].instances.len(), 4 + 4 + 2);
        for t in [0., 0.4, 0.8, 1.2] {
            let beam = help.light(2, t).unwrap();
            assert_eq!(beam.color == color(0x2a66ff), beam.position.x < 20.);
        }
    }
}

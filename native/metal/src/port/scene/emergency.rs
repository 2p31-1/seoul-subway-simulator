//! src/scene/emergency.ts: fire engines, ambulances and police cars at the
//! scene. The colours and the words on them are those usual in Korea. No
//! emblem of any service is shown. The engine is a generic model, the others
//! stand on the bodies of the ordinary cars in the streets.
use super::derailment::{Embankment, Surroundings, Wreck};
use super::road_models::{RoadVehicle, fleet_material, kit_macros, road_body, road_kit};
use super::seongsu::junction_piers;
use crate::canvas::{Align, Font, Pen, Stack, canvas_map, css};
use crate::course::Course;
use crate::geom::{BoxGeometry, Color, Euler, Geometry, Has, Matrix4, Order, Quaternion, Vector3, Vertex, color, v3};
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
const SEOUL: Stack = &["Seoul", "sans-serif"];
const RED: i32 = 0xc4161c;
const WHITE: u32 = 0xf4f5f3;
const SILVER: i32 = 0xaeb4b8;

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

/// Rows of 64 pixels in a sheet of 512 by 512.
const WORDS: [(&str, &str, &str); 8] = [
    ("119", "#ffffff", "#c4161c"),
    ("소 방", "#ffffff", "#c4161c"),
    ("119 구급", "#c4161c", "#f4f5f3"),
    ("경 찰", "#ffffff", "#17408f"),
    ("112", "#17408f", "#f4f5f3"),
    ("구 급 차", "#c4161c", "#f4f5f3"),
    ("", "#000", "#e9d21c"),
    ("", "#000", "#17408f"),
];
const SIGNS: Mat = mat("emergency-signs");
const BEACON: Mat = mat("emergency-beacon");
fn draw_signs(c: &Pen) {
    c.set_text_align(Align::Center);
    for (i, (text, ink, paper)) in WORDS.into_iter().enumerate() {
        let y = i as f64 * 64.;
        c.set_fill_style(css(paper));
        c.fill_rect(0., y, 512., 64.);
        c.set_fill_style(css(ink));
        c.set_font(Font::new(SEOUL, 700, 52.));
        if !text.is_empty() {
            c.fill_text(text, 256., y + 50., 480.);
        }
    }
}
fn materials(kit: &Surfaces) -> Mat {
    if !kit.has(SIGNS) {
        let map = Some(Arc::new(canvas_map(512., 512., |c, _, _| draw_signs(c))));
        kit.set("emergency-signs", Material { map, roughness: 0.42, metalness: 0.08, ..Material::standard() });
        // Too bright for its colour to be exact, like the lamps themselves.
        kit.set("emergency-beacon", Material::basic());
    }
    fleet_material(kit)
}

type Point = [f64; 3];
#[derive(Default)]
struct Sheet(Geometry);
impl Sheet {
    fn sign(&mut self, corners: [Point; 4], row: f64) {
        let n = self.0.vertices.len() as u32;
        let v = 1. - row / 8.;
        let uv = [[0.01, v - 0.123], [0.99, v - 0.123], [0.99, v - 0.002], [0.01, v - 0.002]];
        self.0.vertices.extend(corners.into_iter().zip(uv).map(|(p, uv)| Vertex::at(p, uv)));
        self.0.indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
    }
    /// On both flanks, upright and readable from either.
    fn flank(&mut self, x: f64, z: f64, y: f64, l: f64, h: f64, row: f64) {
        for e in [1., -1.] {
            let (a, b) = (z + e * l / 2., z - e * l / 2.);
            self.sign([[e * x, y, a], [e * x, y, b], [e * x, y + h, b], [e * x, y + h, a]], row);
        }
    }
    fn face(&mut self, z: f64, y: f64, w: f64, h: f64, row: f64) {
        let e = js::sign(z);
        self.sign([[-e * w / 2., y, z], [e * w / 2., y, z], [e * w / 2., y + h, z], [-e * w / 2., y + h, z]], row);
    }
    fn build(self) -> Geometry {
        Geometry { has: Has { normal: true, uv: true, color: false }, ..self.0 }.compute_vertex_normals()
    }
}
fn signs(kind: Kind) -> Geometry {
    let mut s = Sheet::default();
    match kind {
        Kind::Engine => {
            s.flank(1.232, 2.45, 0.9, 1.2, 0.5, 0.);
            s.flank(1.236, -1.28, 2.52, 2.6, 0.24, 1.);
            s.flank(1.236, -1.28, 0.8, 5.7, 0.16, 6.);
            s.face(4.18, 1.33, 1.3, 0.26, 1.);
            s.face(-4.2, 2.48, 1.4, 0.24, 0.);
        }
        Kind::Ambulance => {
            s.flank(1.012, -0.75, 0.98, 2.5, 0.34, 2.);
            s.flank(1.01, -0.2, 0.76, 4.2, 0.13, 0.);
            s.flank(1.01, -0.2, 0.64, 4.2, 0.08, 6.);
            s.face(-2.66, 1.02, 1.3, 0.24, 5.);
        }
        Kind::Police => {
            s.flank(0.945, -0.15, 0.62, 1.9, 0.27, 3.);
            s.flank(0.944, -0.15, 0.5, 3.6, 0.1, 7.);
            s.face(-2.47, 0.98, 0.7, 0.17, 4.);
        }
    }
    s.build()
}
fn engine() -> Geometry {
    const TRIM: i32 = 0x19212b;
    const RUBBER: i32 = 0x191b20;
    const WINDOW: i32 = 0x253948;
    let k = road_kit(false, false);
    kit_macros!(k);
    let block = |x: f64, y: f64, z: f64, w: f64, h: f64, l: f64, col: i32| {
        let (a, b, c, d, t) = (x - w / 2., x + w / 2., z - l / 2., z + l / 2., y + h);
        panel!([a, y, d], [b, y, d], [b, t, d], [a, t, d], col);
        panel!([b, y, c], [a, y, c], [a, t, c], [b, t, c], col);
        panel!([b, y, d], [b, y, c], [b, t, c], [b, t, d], col);
        panel!([a, y, c], [a, y, d], [a, t, d], [a, t, c], col);
        panel!([a, t, d], [b, t, d], [b, t, c], [a, t, c], col);
    };
    // Chassis, then the cab with its band of windows.
    block(0., 0.42, -0.1, 2.1, 0.42, 8., RUBBER);
    belt!(RED, 0.55, 1.2, 1.75, 4.12, 1.62, 1.22, 1.7, 4.15);
    belt!(WINDOW, 1.62, 1.2, 1.75, 4.12, 2.42, 1.14, 1.8, 3.92);
    belt!(RED, 2.42, 1.15, 1.78, 3.94, 2.72, 1.08, 1.85, 3.75);
    for s in [-1., 1.] {
        side!(s * 1.225, 2.92, 1.6, 0.12, 0.84, RED);
        end!(4.17, s * 0.86, 0.82, 0.34, 0.26, 0xf6f3e4, 0.9);
        end!(-4.2, s * 0.98, 0.95, 0.2, 0.42, 0xb3120e, 0.7);
        block(s * 1.36, 1.75, 3.86, 0.1, 0.42, 0.2, TRIM);
    }
    end!(4.165, 0., 0.95, 1.1, 0.34, TRIM);
    end!(4.17, 0., 0.62, 2.3, 0.2, SILVER);
    // Body with roller shutters over the lockers, pump panel and hose bed.
    block(0., 0.74, -1.28, 2.44, 2.02, 5.8, RED);
    for s in [-1., 1.] {
        for z in [0.72, -0.72, -3.12] {
            side!(s * 1.226, z, 1.12, 1.28, 1.36, SILVER);
        }
        side!(s * 1.226, -1.95, 1.52, 0.92, 0.96, 0x3d4246);
        for k in 0..4 {
            side!(s * 1.23, -2.24 + 0.2 * k as f64, 1.95, 0.12, 0.12, if k % 2 == 1 { 0xd8dcda } else { 0x9a2a25 });
        }
        for z in [0.72, -0.72, -3.12] {
            for k in 1..7 {
                side!(s * 1.229, z, 1.12 + k as f64 * 0.19, 1.26, 0.02, 0x7f868b);
            }
        }
    }
    end!(-4.19, 0., 1.05, 1.5, 1.4, SILVER);
    // Ladder and monitor on the roof.
    for x in [-0.72, -0.24] {
        block(x, 2.9, -1.4, 0.06, 0.08, 5.4, 0xd5d8d6);
    }
    for k in 0..14 {
        block(-0.48, 2.92, -4. + k as f64 * 0.4, 0.46, 0.04, 0.05, 0xd5d8d6);
    }
    block(0.62, 2.76, -0.2, 0.5, 0.34, 0.6, 0x35393d);
    block(0.62, 3.02, 0.3, 0.14, 0.14, 0.8, RED);
    for z in [2.85, -2.0] {
        for s in [-1., 1.] {
            wheel!(s * 1.2, z, 0.5);
        }
    }
    k.complete()
}
/// Bar of flashing lamps: x, y, z and size of each, and whether it is blue.
fn bar(kind: Kind) -> &'static [([f64; 6], bool)] {
    match kind {
        Kind::Engine => &[
            ([-0.55, 2.8, 3.3, 0.62, 0.17, 0.3], false),
            ([0.55, 2.8, 3.3, 0.62, 0.17, 0.3], false),
            ([-1., 2.86, -4., 0.2, 0.18, 0.2], false),
            ([1., 2.86, -4., 0.2, 0.18, 0.2], false),
        ],
        Kind::Ambulance => &[
            ([-0.45, 2.08, 1.05, 0.6, 0.15, 0.28], false),
            ([0.45, 2.08, 1.05, 0.6, 0.15, 0.28], false),
            ([-0.5, 2.08, -2.2, 0.3, 0.12, 0.2], false),
            ([0.5, 2.08, -2.2, 0.3, 0.12, 0.2], false),
        ],
        Kind::Police => &[([-0.36, 1.52, -0.15, 0.56, 0.13, 0.3], false), ([0.36, 1.52, -0.15, 0.56, 0.13, 0.3], true)],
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
            let body = match kind {
                Kind::Engine => engine(),
                Kind::Ambulance => road_body(RoadVehicle::Van, false, None),
                Kind::Police => road_body(RoadVehicle::Sedan, false, None),
            };
            for (shape, key, paint) in [(body, fleet, color(WHITE)), (signs(kind), SIGNS, color(0xffffff))] {
                let list = stands.iter().map(|m| Instance::new(m, paint.to_array())).collect();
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
        let side = if k == 1 { 1. } else { -1. };
        let police = p.kind == Kind::Police;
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
    use crate::oracle::{Value, check, model};
    use crate::scene::derailment::tests::{Country, incident};
    use crate::scene::way::tests::course;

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
    #[test]
    fn help_arrives_like_on_the_web() {
        check("scene/emergency", |_, input| {
            let c = course(input);
            let kit = Surfaces::open();
            let runs = input["runs"].list().iter().map(|r| {
                let i = incident(r);
                let wreck = Wreck::new(&c, &i, &Country(true));
                let d = i.position + c.half_train - c.length_of_car * (i.car as f64 + 1.);
                let places = responders(&c, d, &wreck, c.line.train.width, &Country(true));
                let (help, all) = Emergency::new(&kit, places);
                let spots = help.places.iter().map(|p| {
                    let kind = format!("{:?}", p.kind).to_lowercase();
                    Value::List(vec![kind.into(), p.x.into(), p.y.into(), p.z.into(), p.yaw.into()])
                });
                let lights = [0., 1.37, 8.9].into_iter().flat_map(|t| (0..4).map(move |i| (i, t))).map(|(i, t)| {
                    help.light(i, t).map(|g| Value::F64(vec![g.position.x, g.position.y, g.position.z, g.color.r, g.color.g, g.color.b, g.intensity])).into()
                });
                Value::object([("places", Value::List(spots.collect())), ("lights", Value::List(lights.collect())), ("model", model(&all, &kit))])
            });
            Value::List(runs.collect())
        });
    }
}

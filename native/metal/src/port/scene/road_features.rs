//! `src/scene/road-features.ts`.
use super::geometry::Batch;
use super::road_grade::Road;
use super::street_finish::{MARKING, PAINTED};
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, OnceLock, RwLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Uncontrolled,
    Signal,
    Junction,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Uncontrolled,
    Signal,
    Junction,
    Hump,
    Table,
    Bump,
    Cushion,
    RumbleStrip,
    Zebra,
}
/// `[edge, kind, t, node]`.
#[derive(Deserialize)]
struct Feature([i64; 4], Kind, f64, #[allow(dead_code)] f64);
static FEATURES: OnceLock<HashMap<[i64; 4], Vec<(Kind, f64)>>> = OnceLock::new();
/// `seoul-road-features.bin` after decompression. A second call does
/// nothing, like the web's shared promise.
pub fn load_road_features(json: &[u8]) -> Result<(), serde_json::Error> {
    if FEATURES.get().is_none() {
        let mut map: HashMap<[i64; 4], Vec<(Kind, f64)>> = HashMap::new();
        for Feature(edge, kind, t, _) in serde_json::from_slice::<Vec<Feature>>(json)? {
            map.entry(edge).or_default().push((kind, t));
        }
        let _ = FEATURES.set(map);
    }
    Ok(())
}

/// MOLIT 도로안전시설 설치 및 관리 지침, 과속방지턱. Circular profile,
/// 3.6 m chord, 100 mm rise. Clip the alternating yellow and white bands
/// to both kerbs. One pair of shared meshes per road width and design.
/// Web defaults: length 3.6, height .1, flat 0.
pub fn hump(width: f64, length: f64, height: f64, flat: f64) -> [Arc<Geometry>; 2] {
    type Shapes = HashMap<[u64; 4], [Arc<Geometry>; 2]>;
    static SHAPES: LazyLock<RwLock<Shapes>> = LazyLock::new(RwLock::default);
    let key = [width, length, height, flat].map(f64::to_bits);
    if let Some(cached) = SHAPES.read().unwrap().get(&key) {
        return cached.clone();
    }
    let shape = [0, 1].map(|band| Arc::new(bands(width, length, height, flat, band).compute_vertex_normals().bound()));
    SHAPES.write().unwrap().entry(key).or_insert(shape).clone()
}
fn bands(width: f64, length: f64, height: f64, flat: f64, colour: i64) -> Geometry {
    let radius = length * length / (8. * height) + height * 0.5;
    let rise = |s: f64| {
        if js::truthy(flat) {
            height * js::min(1., (length * 0.5 - js::abs(s)) / ((length - flat) * 0.5))
        } else {
            height - s * s / (radius + js::sqrt(radius * radius - s * s))
        }
    };
    let mut vertices = vec![];
    let stripe = 0.59;
    for j in 0..16 {
        let a = length * (j as f64 / 16. - 0.5);
        let b = a + length / 16.;
        let half = width * 0.5;
        let mut i = js::floor((-half + a) / stripe);
        while i * stripe < half + b {
            let edge = |s: f64, k: f64| js::max(-half, js::min(half, k * stripe - s));
            let (x, u, z, v) = (edge(a, i), edge(a, i + 1.), edge(b, i), edge(b, i + 1.));
            let band = i as i64 & 1;
            i += 1.;
            if band != colour || x == u && z == v && x == z {
                continue;
            }
            let (y, h) = (rise(a), rise(b));
            vertices.extend([[x, y, a], [z, h, b], [v, h, b], [x, y, a], [v, h, b], [u, y, a]].map(|p| Vertex::at(p, [0.; 2])));
        }
    }
    Geometry { vertices, ..Geometry::default() }
}

fn row(road: &Road) -> [i64; 4] {
    [road.x, road.z, road.u, road.v].map(|n| js::round(n * 10.) as i64)
}
/// 지도에 적힌 신호.
pub fn control(road: &Road) -> Option<Control> {
    if road.bridge || road.freeway {
        return None;
    }
    let hits = FEATURES.get()?.get(&row(road))?;
    let kind = |(kind, _): &(Kind, f64)| match kind {
        Kind::Signal => Some(Control::Signal),
        Kind::Junction => Some(Control::Junction),
        Kind::Uncontrolled => Some(Control::Uncontrolled),
        _ => None,
    };
    hits.iter().filter_map(kind).last()
}

static BAR: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
pub fn road_features(batch: &Batch, road: &Road, a: f64, b: f64) -> Option<Control> {
    if road.bridge || road.freeway {
        return None;
    }
    let &Road { x, z, u, v, width: w, .. } = road;
    let hits = FEATURES.get()?.get(&row(road))?;
    let mut control = None;
    for &(kind, t) in hits {
        control = match kind {
            Kind::Signal => Some(Control::Signal),
            Kind::Junction => Some(Control::Junction),
            Kind::Uncontrolled => Some(Control::Uncontrolled),
            _ => control,
        };
        if matches!(kind, Kind::Signal | Kind::Junction | Kind::Uncontrolled) {
            continue;
        }
        let length = js::hypot(&[u - x, v - z]);
        let (dx, dz, grade) = ((u - x) / length, (v - z) / length, (b - a) / length);
        let forward = *v3(dx, grade, dz).normalize();
        let side = v3(dz, 0., -dx);
        let basis = *Matrix4::new().make_basis(side, *Vector3::default().cross_vectors(forward, side), forward);
        let place = |s: f64, q: f64, h: f64| {
            let d = t * 0.1 + s;
            *basis.clone().set_position(x + dx * d + dz * q, a + grade * d + h, z + dz * d - dx * q)
        };
        let zebra = |height: f64| {
            let mut q = -w * 0.5 + 0.67;
            while q < w * 0.5 - 0.43 {
                let l = if kind == Kind::Zebra { 3. } else { 4. };
                batch.add(&MARKING, PAINTED, place(0., q, height).scale(v3(0.478, 1., l)), 0xf4f3e7);
                q += 0.9;
            }
        };
        if kind == Kind::Zebra {
            zebra(0.052);
            continue;
        }
        if kind == Kind::RumbleStrip {
            for j in -3..=3 {
                let mut m = place(j as f64 * 0.31, 0., 0.026);
                batch.add(&BAR, Mat::BASE, m.scale(v3(w - 0.46, 0.041, 0.114)), 0xe5e3d7);
            }
            continue;
        }
        // OSM distinguishes short bumps, raised crosswalks, and individual
        // wheel cushions. Their precise dimensions aren't in the node data.
        let width = js::round((w - 0.34) * 10.) / 10.;
        let pieces = match kind {
            Kind::Table => hump(width, 6.4, 0.10, 4.),
            Kind::Cushion => hump(1.75, 2.7, 0.076, 1.35),
            Kind::Bump => hump(width, 0.86, 0.078, 0.),
            _ => hump(width, 3.6, 0.1, 0.),
        };
        let count = if kind == Kind::Cushion { js::max(1., road.forward + road.back) } else { 1. };
        for i in 0..count as usize {
            let mat = place(0., ((i as f64 + 0.5) / count - 0.5) * width, 0.012);
            for k in 0..2 {
                batch.add(&pieces[k], Mat::BASE, &mat, if k == 1 { 0xf4ad12 } else { 0xf2efe3 });
            }
        }
        if kind == Kind::Table {
            batch.add(&MARKING, PAINTED, place(0., 0., 0.119).scale(v3(width, 1., 4.02)), 0x535556);
            zebra(0.128);
        }
    }
    control
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{check, course, model, Value};
    use crate::scene::road_network::tests::{data, network};
    use crate::scene::street_finish::street_materials;

    fn ground(x: f64, z: f64) -> f64 {
        14. + (x / 64.).floor() % 7. * 0.83 + (z / 96.).floor() % 5. * 1.17 + 0.001 * (x % 64.)
    }

    #[test]
    fn same_as_web() {
        load_road_features(&data("seoul-road-features.bin")).unwrap();
        check("scene/road-features", |case, input| {
            if case == "humps" {
                let shape = |s: &Value| {
                    let s = s.nums();
                    Value::List(hump(s[0], s[1], s[2], s[3]).iter().map(|g| (&**g).into()).collect())
                };
                return Value::List(input.list().iter().map(shape).collect());
            }
            let kit = crate::material::Surfaces::open();
            street_materials(&kit);
            let b = Batch::new(&course(input), &kit, "");
            let roads = network();
            let mut controls = vec![];
            for i in -40..60 {
                for j in -40..40 {
                    for id in roads.cell((i, j)) {
                        let r = &roads[id];
                        controls.push(road_features(&b, r, ground(r.x, r.z), ground(r.u, r.v)).map_or(0., |c| c as u32 as f64 + 1.));
                    }
                }
            }
            Value::object([("controls", Value::F64(controls)), ("batch", model(&b.finish(), &kit))])
        });
    }
}

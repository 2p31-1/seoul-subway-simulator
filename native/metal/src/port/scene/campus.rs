//! src/scene/campus.ts
use crate::geom::*;
use crate::js;
use crate::material::{mat, Mat};
use crate::scene::geometry::Batch;
use crate::scene::hanyang_seoul::{on_hanyang_hill, HILL_GRID};
use crate::scene::land::Land;
use crate::scene::road_network::{Cell, Road, RoadId, RoadKind, RoadNetwork};
use serde::Deserialize;
use std::sync::{Arc, LazyLock};

const ASPHALT: Mat = mat("Street paving");
const SIDEWALK: Mat = mat("Sidewalk pavers");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WayKind {
    Path,
    Steps,
    /// The only kind whose lanes of the map may be narrowed.
    Unclassified,
    Drive,
}
/// A mapped way of the campus: its kind, width and corners.
#[derive(Debug, Deserialize)]
#[serde(from = "Vec<serde_json::Value>")]
pub struct Way {
    kind: WayKind,
    width: f64,
    points: Vec<[f64; 2]>,
}
impl From<Vec<serde_json::Value>> for Way {
    /// `[id, kind, width, x, z, x, z, …]`
    fn from(row: Vec<serde_json::Value>) -> Self {
        let n = |v: &serde_json::Value| v.as_f64().unwrap_or(f64::NAN);
        Self {
            kind: match row[1].as_str() {
                Some("steps") => WayKind::Steps,
                Some("footway" | "pedestrian" | "path") => WayKind::Path,
                Some("unclassified") => WayKind::Unclassified,
                _ => WayKind::Drive,
            },
            width: n(&row[2]),
            points: row[3..].chunks_exact(2).map(|p| [n(&p[0]), n(&p[1])]).collect(),
        }
    }
}
/// `data/seoul-campus.json`.
pub fn read_ways(file: &[u8]) -> serde_json::Result<Vec<Way>> {
    serde_json::from_slice(file)
}

// Signed longitudinal shift per metre across the way at each endpoint.
fn join(a: &Road, b: &Road) -> Option<f64> {
    let (x, z, u, v) = (a.u - a.x, a.v - a.z, b.u - b.x, b.v - b.z);
    let (l, m) = (js::hypot(&[x, z]), js::hypot(&[u, v]));
    let sum = l * m + x * u + z * v;
    if sum < 0.001 {
        return None;
    }
    let tangent = (x * v - z * u) / sum;
    // Retain butt ends for hairpins and tiny legs instead of folding the strip.
    if js::abs(tangent) * a.width > 0.9 * js::min(l, m) {
        return None;
    }
    Some(tangent)
}
fn cells(p: f64) -> std::ops::RangeInclusive<i32> {
    js::floor((p - 38.) / 250.) as i32..=js::floor((p + 38.) / 250.) as i32
}

// The ordinary street extraction excludes service aisles and walkways.
// Match parallel centre lines against the original map before filling in
// gaps. A perpendicular crossing must remain two distinct ways.
pub fn campus_network(roads: &mut RoadNetwork, ways: &[Way]) {
    let mut row: Vec<RoadId> = vec![];
    for &Way { kind, width, ref points } in ways {
        let path = matches!(kind, WayKind::Path | WayKind::Steps);
        let mut previous: Option<RoadId> = None;
        for ends in points.windows(2) {
            let ([x, z], [u, v]) = (ends[0], ends[1]);
            let (dx, dz) = (u - x, v - z);
            let len = js::hypot(&[dx, dz]);
            let count = js::ceil(len / 25.);
            if len < 1. {
                continue;
            }
            for i in (0..count as i32).map(f64::from) {
                let (px, pz) = (x + dx * (i + 0.5) / count, z + dz * (i + 0.5) / count);
                let mut matched = false;
                for cell in cells(px).flat_map(|u| cells(pz).map(move |v| (u, v))) {
                    matched |= cover(roads, &mut row, cell, kind, width, [px, pz, dx, dz, len]);
                }
                if matched {
                    previous = None;
                    continue;
                }
                let drive = if path { 0. } else { 1. };
                let road = Road {
                    x: x + dx * i / count,
                    z: z + dz * i / count,
                    u: x + dx * (i + 1.) / count,
                    v: z + dz * (i + 1.) / count,
                    width: if path { js::min(4., width) } else { js::min(5.8, width) },
                    forward: drive,
                    back: drive,
                    kind: RoadKind::Campus { steps: kind == WayKind::Steps, start: None, end: None },
                    ..Road::default()
                };
                let id = roads.push(road.cell(), road);
                if kind == WayKind::Steps {
                    continue;
                }
                if let Some(tangent) = previous.and_then(|a| join(&roads[a], &roads[id])) {
                    if let RoadKind::Campus { end, .. } = &mut roads.added_mut(previous.unwrap()).kind {
                        *end = Some(-tangent);
                    }
                    if let RoadKind::Campus { start, .. } = &mut roads.added_mut(id).kind {
                        *start = Some(tangent);
                    }
                }
                previous = Some(id);
            }
        }
    }
}
/// Whether a road of the cell already runs along a piece of a way, given by
/// its middle, direction and length. Plain campus lanes get their own width.
fn cover(roads: &mut RoadNetwork, row: &mut Vec<RoadId>, cell: Cell, kind: WayKind, width: f64, piece: [f64; 5]) -> bool {
    let [px, pz, dx, dz, len] = piece;
    let path = matches!(kind, WayKind::Path | WayKind::Steps);
    let mut matched = false;
    let mut narrowed = vec![];
    for (k, id) in roads.cell(cell).enumerate() {
        let r = &roads[id];
        let (a, b) = (r.u - r.x, r.v - r.z);
        let d = js::hypot(&[a, b]);
        if r.bridge || d < 1. || js::abs(a * dx + b * dz) < 0.94 * d * len {
            continue;
        }
        let t = ((px - r.x) * a + (pz - r.z) * b) / (d * d);
        if !(0. ..=1.).contains(&t) {
            continue;
        }
        let offset = js::abs((px - r.x) * b - (pz - r.z) * a) / d;
        if offset > if r.width >= 6. { r.width / 2. + if path { 1.7 } else { 0. } } else { r.width * 0.49 } {
            continue;
        }
        matched = true;
        // Keep public arteries and bus routes at full width.
        let plain = r.name.is_none() && !r.freeway && r.crossing == 0.;
        if kind == WayKind::Unclassified && r.width == 7. && offset < 1. && plain {
            let kind = RoadKind::Campus { steps: false, start: None, end: None };
            let (x, z, u, v) = (r.x, r.z, r.u, r.v);
            narrowed
                .push((k, Road { x, z, u, v, width: js::min(5.7, width), forward: 1., back: 1., kind, ..Road::default() }));
        }
    }
    if !narrowed.is_empty() {
        row.clear();
        row.extend(roads.cell(cell));
        for (k, road) in narrowed {
            row[k] = roads.add(road);
        }
        roads.set_cell(cell, row.clone());
    }
    matched
}

// Campus paths are on the terrain itself, including the sloping courts
// at Hanyang. Sample both edges instead of constructing a raised deck.
// Negative U selects map-space paving in street-finish. Clipped triangles
// have arbitrary side lengths, so their axes cannot represent lane width.
static TRIANGLE: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let uv = [-1., 0., -1., 0., -1., 0.];
    let triangle = Geometry::from_lists(&[], &[0., 0., 0., 0., 0., 1., 1., 0., 0.], None, Some(&uv), None);
    Arc::new(triangle.compute_vertex_normals().bound())
});
/// `Clearance.floor`: the lowest ground a track below (x, z, w, l, rotation) allows.
pub type Floor<'a> = &'a dyn Fn(f64, f64, f64, f64, f64) -> f64;
pub fn campus_surface(batch: &Batch, road: &Road, land: &dyn Land, floor: Floor) {
    let Road { x, z, u, v, width: w, .. } = *road;
    let drive = road.forward != 0.;
    let RoadKind::Campus { steps, start, end } = road.kind else { return };
    let length = js::hypot(&[u - x, v - z]);
    let (dx, dz) = ((u - x) / length, (v - z) / length);
    let roof = floor((x + u) / 2., (z + v) / 2., w, length, -js::atan2(dx, dz));
    let at = |t: f64, q: f64| v3(x + t * dx - q * dz, 0., z + t * dz + q * dx);
    if steps {
        // Level each tread across the hill, bury its downhill edge and keep
        // the handrails on the same profile even across DEM cell boundaries.
        let n = js::ceil(length / 0.39) as usize;
        let run = length / n as f64;
        let yaw = js::atan2(dx, dz);
        let section = |t: f64| {
            [-w / 2., 0., w / 2.].map(|q| {
                let p = at(t, q);
                land.ground(p.x, p.z)
            })
        };
        let mut start = section(0.);
        let mut rails: [Option<Vector3>; 2] = [None; 2];
        for i in 0..n {
            let end = section((i as f64 + 1.) * run);
            let both = start.into_iter().chain(end);
            let top = js::max_of(both.clone()) + 0.163;
            let bottom = js::min_of(both) - 0.06;
            start = end;
            if roof >= bottom - 0.2 && roof <= top + 9.1 {
                rails = [None; 2];
                continue;
            }
            let t = (i as f64 + 0.5) * run;
            let p = at(t, 0.);
            let tread = if i % 2 != 0 { 0xaba9a5 } else { 0xbcbab4 };
            batch.block(Mat::CEMENT, p.x, (top + bottom) / 2., p.z, w, top - bottom, run + 0.005, tread, yaw);
            if w < 1.4 || n < 4 || i % 4 != 0 && i != n - 1 && rails.iter().any(Option::is_some) {
                continue;
            }
            for (side, last) in [-1., 1.].into_iter().zip(&mut rails) {
                let base = *at(t, side * (w / 2. - 0.1)).set_y(top);
                let cap = *base.clone().set_y(top + 0.91);
                batch.rod(Mat::STEEL, base, cap, 0.032, 0x687074, 0.);
                if let Some(last) = last {
                    batch.rod(Mat::STEEL, *last, cap, 0.041, 0xbcc1bf, 0.);
                }
                *last = Some(cap);
            }
        }
        return;
    }
    // Match the DEM triangles exactly. At an oblique hill crest a
    // straight chord even four metres long can pass underneath the field.
    let first = |q: f64| at(start.map_or(-0.25, |s| s * q), q);
    let last = |q: f64| at(length + end.map_or(0.25, |s| s * q), q);
    let mut pieces = vec![vec![first(w / 2.), last(w / 2.), last(-w / 2.), first(-w / 2.)]];
    let hill = batch.course.closed_circuit() && pieces[0].iter().any(|p| on_hanyang_hill(p.x, p.z));
    let grid = if hill { HILL_GRID } else { 32. };
    for axis in [|p: &Vector3| p.x, |p: &Vector3| p.z, |p: &Vector3| p.x + p.z] {
        let along = || pieces.iter().flatten().map(axis);
        let (low, high) = (js::min_of(along()), js::max_of(along()));
        let mut k = (js::floor(low / grid) + 1.) * grid;
        while k < high {
            let mut parts = Vec::with_capacity(pieces.len() + 1);
            for polygon in pieces {
                // Most cuts miss a polygon once there are several.
                let (mut low, mut high) = (Vec::with_capacity(6), Vec::with_capacity(6));
                let mut a = *polygon.last().unwrap();
                for b in polygon {
                    let (s, t) = (axis(&a) - k, axis(&b) - k);
                    if s * t < 0. {
                        let p = *a.clone().lerp(b, s / (s - t));
                        low.push(p);
                        high.push(p);
                    }
                    if t <= 0. {
                        low.push(b);
                    }
                    if t >= 0. {
                        high.push(b);
                    }
                    a = b;
                }
                parts.extend([low, high].into_iter().filter(|p| p.len() >= 3));
            }
            pieces = parts;
            k += grid;
        }
    }
    let (key, color) = if drive { (ASPHALT, 0xe4e4e2) } else { (SIDEWALK, 0xe7d6c4) };
    for mut polygon in pieces {
        for p in &mut polygon {
            p.y = land.ground(p.x, p.z) + if drive { 0.19 } else { 0.115 };
        }
        let heights = || polygon.iter().map(|p| p.y);
        if roof >= js::min_of(heights()) - 0.25 && roof <= js::max_of(heights()) + 9.1 {
            continue;
        }
        let a = polygon[0];
        for side in polygon[1..].windows(2) {
            let (x, z) = (*side[1].clone().sub(a), *side[0].clone().sub(a));
            if js::abs(x.x * z.z - x.z * z.x) < 0.001 {
                continue;
            }
            let m = *Matrix4::new().make_basis(x, v3(0., 1., 0.), z).set_position(a.x, a.y, a.z);
            batch.add(&TRIANGLE, key, &m, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{Material, Surfaces};
    use crate::oracle::{check, course, model, Value};
    use crate::scene::land::Surface;
    use crate::scene::road_network::tests::{columns, MAP};

    /// `ground` and `clearance` of roads.mjs.
    struct Ground;
    impl Surface for Ground {
        fn ground(&self, x: f64, z: f64) -> f64 {
            14. + js::floor(x / 64.) % 7. * 0.83 + js::floor(z / 96.) % 5. * 1.17 + 0.001 * (x % 64.)
        }
    }
    impl Land for Ground {}
    fn floor(x: f64, z: f64, _: f64, _: f64, _: f64) -> f64 {
        if js::floor(x / 170.) % 5. == 1. {
            16. + js::floor(z / 210.) % 4. * 3.1
        } else {
            f64::NEG_INFINITY
        }
    }

    #[test]
    fn same_as_web() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../public/data/seoul-campus.json");
        let ways = read_ways(&std::fs::read(file).unwrap()).unwrap();
        let mut roads = RoadNetwork::new(MAP.clone());
        campus_network(&mut roads, &ways);
        let original = RoadNetwork::new(MAP.clone());
        let mut changed: Vec<Cell> = roads.cells().filter(|c| !roads.cell(*c).eq(original.cell(*c))).collect();
        changed.sort();
        check("scene/campus", |case, input| {
            if case == "network" {
                let row = |id: RoadId| {
                    let r = &roads[id];
                    let steps = matches!(r.kind, RoadKind::Campus { steps: true, .. });
                    let numbers = columns(r).into_iter().take(8).map(Value::from);
                    Value::List(numbers.chain([r.is_campus().into(), steps.into()]).collect())
                };
                let cell = |&(i, j): &Cell| {
                    let rows = roads.cell((i, j)).map(row).collect();
                    Value::List(vec![[i as f64, j as f64].into(), Value::List(rows)])
                };
                return Value::List(changed.iter().map(cell).collect());
            }
            let kit = Surfaces::open();
            for name in ["Street paving", "Sidewalk pavers"] {
                kit.set(name, Material::standard());
            }
            let b = Batch::new(&course(input), &kit, "");
            let links = changed.iter().flat_map(|c| roads.cell(*c)).filter(|id| roads[*id].is_campus());
            let list: Vec<_> = links.step_by(input["step"].num() as usize).collect();
            for id in &list {
                campus_surface(&b, &roads[*id], &Ground, &floor);
            }
            Value::object([("count", list.len().into()), ("draws", model(&b.finish(), &kit))])
        });
    }
}

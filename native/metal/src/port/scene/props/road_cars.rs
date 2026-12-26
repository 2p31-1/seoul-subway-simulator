//! Replacement road bodies in the traffic pool's coordinates: metres, +Z
//! forward, +Y up, tyre contact at y=0. One fleet draw per body and LOD.
use crate::geom::{Geometry, v3};
use crate::js;
use crate::model::{Draw, Range};
use crate::scene::bus_routes::bus_terminals;
pub use crate::scene::road_models::RoadVehicle;
use crate::scene::road_models::{CHROME, FLEET, PAINT, Point, RUBBER, RoadKit, TRIM, WINDOW, kit_macros, road_kit};
use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

mod bus;
mod common;
mod parts;
mod sedan;
pub mod service;
mod shape;
pub mod street;
mod truck;
mod utility;
mod wheels;

#[cfg(test)]
mod tests;

/// A regional coach is a separate choice. It does not replace any of the
/// eight existing traffic slots or implicitly reclassify a numbered route.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bus {
    Blue,
    Green,
    Red,
}

impl Bus {
    pub const ALL: [Self; 3] = [Self::Blue, Self::Green, Self::Red];
}

// Keep the order in fleet_material's atlas. Only entries with two named
// termini have a row. A number alone does not imply a valid pair of stops.
fn endpoint(number: &str) -> Option<f64> {
    bus_terminals()
        .iter()
        .filter(|(_, stops)| stops.len() >= 2 && !stops[0].is_empty() && !stops[1].is_empty())
        .position(|(route, _)| route == number)
        .map(|index| index as f64)
}

/// Uses the existing fleet atlas, light channels and instance colours.
/// As with road_models::road_body, the caller computes the bounds once
/// when placing this geometry in the traffic pool.
pub fn road_body(kind: RoadVehicle, distant: bool, route: Option<&str>) -> Geometry {
    use RoadVehicle::*;
    let kit = road_kit(distant, matches!(kind, Blue | Green));
    match kind {
        Sedan | Taxi => sedan::build(&kit, kind == Taxi, distant),
        Kia => sedan::kia(&kit, distant),
        Suv | Van => utility::build(&kit, kind == Van, distant),
        Truck => truck::build(&kit, distant),
        Blue => bus::build(&kit, Bus::Blue, distant, route),
        Green => bus::build(&kit, Bus::Green, distant, route),
    }
    finished(kit, kind, distant)
}

fn finished(kit: RoadKit, kind: RoadVehicle, distant: bool) -> Geometry {
    let g = kit.complete();
    if distant { shape::far(g, kind) } else { shape::pressed(g, kind) }
}

static SHARED: LazyLock<[Vec<Arc<Geometry>>; 2]> =
    LazyLock::new(|| [false, true].map(|far| RoadVehicle::ALL.iter().map(|kind| Arc::new(road_body(*kind, far, None).bound())).collect()));

/// One body for all vehicles of a kind, so that they share their buffers.
pub fn shared(kind: RoadVehicle, distant: bool) -> &'static Arc<Geometry> {
    &SHARED[usize::from(distant)][kind as usize]
}

/// The body of a standing vehicle, to be added to a `Batch` with the fleet
/// material. The batch then swaps it by distance, see `banded`.
pub fn standing(kind: RoadVehicle) -> &'static Arc<Geometry> {
    // Whole stations are compared with the web without the new props.
    #[cfg(test)]
    if super::BARE.get() {
        use crate::scene::road_models::road_body as old;
        static OLD: LazyLock<Vec<Arc<Geometry>>> = LazyLock::new(|| {
            let far = |kind| matches!(kind, RoadVehicle::Sedan | RoadVehicle::Suv);
            RoadVehicle::ALL.iter().map(|kind| Arc::new(old(*kind, far(*kind), None).bound())).collect()
        });
        return &OLD[kind as usize];
    }
    shared(kind, false)
}

/// Standing cars show their full body up to here from the middle of their
/// cell. A car is then about 80 pixels long on a phone.
const NEAR: f64 = 70.;
const CELL: f64 = 24.;

/// Splits the standing vehicles of a batch into cells with one draw for each
/// distance band. Other draws are handed back as they are.
pub(crate) fn banded(draw: Draw) -> Vec<Draw> {
    let crate::model::Shape::Standard(shape) = &draw.shape else {
        return vec![draw];
    };
    if draw.material != FLEET {
        return vec![draw];
    }
    let Some(kind) = SHARED[0].iter().position(|g| Arc::ptr_eq(g, shape)) else {
        return vec![draw];
    };
    let mut cells = BTreeMap::<[i64; 2], Vec<_>>::new();
    for i in &draw.instances {
        let [x, _, z] = i.columns[3].map(f64::from);
        cells.entry([x, z].map(|v| (v / CELL).floor() as i64)).or_default().push(*i);
    }
    let mut out = vec![];
    for ([x, z], cars) in cells {
        let height = cars.iter().map(|i| f64::from(i.columns[3][1])).sum::<f64>() / cars.len() as f64;
        let center = v3((x as f64 + 0.5) * CELL, height, (z as f64 + 0.5) * CELL);
        for (bodies, near, far) in [(&SHARED[0], 0., NEAR), (&SHARED[1], NEAR, f64::INFINITY)] {
            let range = Some(Range { center, near, far, hysteresis: 0. });
            let (cast_shadow, receive_shadow) = (draw.cast_shadow, draw.receive_shadow);
            out.push(Draw { cast_shadow, receive_shadow, range, ..Draw::instanced(&bodies[kind], draw.material, cars.clone()) });
        }
    }
    out
}

/// Explicit bus selection for callers that know the service class.
pub fn bus_body(kind: Bus, distant: bool, route: Option<&str>) -> Geometry {
    let kit = road_kit(distant, true);
    bus::build(&kit, kind, distant, route);
    finished(kit, RoadVehicle::Blue, distant)
}

/// Save the real fleet vertices, atlas and per-vertex light channels for a
/// local camera comparison. No GPU, lane simulation or external images.
#[test]
#[ignore]
fn export_views() {
    use crate::geom::{ExtraData, color};
    use crate::material::Surfaces;
    use crate::scene::road_models::fleet_material;
    use crate::texture::Image;
    use RoadVehicle::*;
    use serde_json::json;
    use std::io::Write;

    let out = std::path::PathBuf::from(std::env::var_os("ROAD_CAR_VIEWS").expect("set ROAD_CAR_VIEWS to an empty directory"));
    let save = |file: &str, bytes: &[u8]| std::fs::File::create_new(out.join(file)).unwrap().write_all(bytes).unwrap();
    let surfaces = Surfaces::default();
    let material = surfaces.material(fleet_material(&surfaces));
    let map = material.map.as_ref().unwrap();
    let Image::Canvas(canvas) = &map.image else {
        panic!("expected the generated road atlas")
    };
    save("fleet.rgba", canvas.pixels().unwrap().as_slice());
    let texture = ("fleet.rgba", canvas.width, canvas.height, map.flip_y);
    let export = |kind: &str, distant: bool, route: Option<&str>, g: Geometry, rgb: u32| {
        let level = if distant { "far" } else { "near" };
        let channel = g.extra.iter().find(|e| e.name == "finish").unwrap();
        let ExtraData::F32(finish) = &channel.data else {
            panic!("expected fleet light and tint weights")
        };
        assert_eq!(finish.len(), 2 * g.vertices.len());
        let vertices: Vec<_> = g.vertices.iter().map(|v| (v.position, v.uv, v.color)).collect();
        let normals: Vec<_> = g.vertices.iter().map(|v| v.normal).collect();
        let data = json!([{
            "v":vertices,"i":g.indices,"normals":normals,"finish":finish,"texture":texture,
            "color":material.color.to_array(),"paint":color(rgb).to_array(),"kind":kind,"distant":distant,"route":route,
        }]);
        save(&format!("{kind}-{level}.json"), &serde_json::to_vec(&data).unwrap());
    };
    for distant in [false, true] {
        for kind in RoadVehicle::ALL {
            let paint = match kind {
                Taxi => 0xf17522,
                Truck => 0xf2f2eb,
                Van => 0xa7adb2,
                _ => 0xc7cbcd,
            };
            let digits = match kind {
                Blue => 3,
                Green => 4,
                _ => 0,
            };
            let route = if !distant && digits != 0 {
                bus_terminals()
                    .iter()
                    .map(|(r, _)| r.as_str())
                    .find(|r| r.len() == digits && r.bytes().all(|n| n.is_ascii_digit()) && endpoint(r).is_some())
            } else {
                None
            };
            export(kind.name(), distant, route, road_body(kind, distant, route), paint);
        }
        export("red", distant, None, bus_body(Bus::Red, distant, None), 0xffffff);
    }
}

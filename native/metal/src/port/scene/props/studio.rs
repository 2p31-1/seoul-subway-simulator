//! Arrangements of single models for the development capture `prop-studio`,
//! far quicker to look at than a place in the city. Not part of the app.
//! Local metres: y = 0 is the ground, +X the right of a viewer at +Z.
use super::platform_korail as korail;
use super::*;
use crate::geom::color;
use crate::model::{Draw, Instance, Model};
use crate::scene::road_models::{RoadVehicle, fleet_material};

/// Foot 0.34 m across, 1/75 taper.
static STUDIO_POLE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(crate::geom::CylinderGeometry(&[0.11, 0.17, 1., 24., 1.]).bound()));
const ASPHALT: u32 = 0x55585a;

/// None for an unknown name.
pub fn arrangement(course: &Arc<crate::course::Course>, kit: &Arc<crate::material::Surfaces>, name: &str) -> Option<Model> {
    let b = Batch::new(course, kit, "studio");
    b.block(Mat::BASE, 0., -0.1, 0., 90., 0.2, 90., ASPHALT, 0.);
    let (name, lod) = match name.strip_suffix("-far") {
        Some(name) => (name, Lod::Mid),
        None => (name, Lod::Near),
    };
    let mut out = Model::default();
    match name {
        "cars" => {
            let fleet = fleet_material(kit);
            for (i, kind) in RoadVehicle::ALL.into_iter().enumerate() {
                // Two rows: cars, then buses with the truck and the van.
                let long = matches!(kind, RoadVehicle::Blue | RoadVehicle::Green);
                let x = i as f64 * 4. - 14.;
                let shape = Arc::new(road_cars::street::road_body(kind, lod == Lod::Mid, long.then_some("143")).bound());
                let paint = [0x9aa0a4, 0x20262b, 0xe08a2a, 0xffffff, 0xffffff, 0x7c1f24, 0xe9eae6, 0x3f4d63][i];
                let m = *Matrix4::new().compose(v3(x, 0., if long { -3.5 } else { 0. }), Quaternion::default(), v3(1., 1., 1.));
                let mut draw = Draw::instanced(&shape, fleet, vec![Instance::new(&m, color(paint).to_array())]);
                (draw.cast_shadow, draw.receive_shadow) = (true, true);
                out.push(draw);
            }
            // The delivery bikes, on its stand and running, before them.
            for (parked, x) in [(true, -4.), (false, -1.)] {
                let m = *Matrix4::new().compose(v3(x, 0., 5.), Quaternion::default(), v3(1., 1., 1.));
                let shape = road_cars::street::delivery(lod == Lod::Mid, parked);
                let mut draw = Draw::instanced(shape, fleet, vec![Instance::new(&m, color(0xca3533).to_array())]);
                (draw.cast_shadow, draw.receive_shadow) = (true, true);
                out.push(draw);
            }
        }
        "street" => {
            // One row in the order of Street::ALL, 2.4 m apart.
            for (i, kind) in street_kr::Street::ALL.into_iter().enumerate() {
                let p = v3((i as f64 - 8.) * 2.4, 0., 0.);
                if kind == street_kr::Street::PoleGear {
                    b.solid(&STUDIO_POLE, Mat::BASE, p.x, 4.5, p.z, 1., 9., 1., 0x9b9a94, 0.);
                }
                street_kr::model(&b, p, 0., 1, lod, kind);
            }
        }
        "track" => {
            // On the ground in one row, then what belongs to a track, whose
            // rails lie 0.3 m above the slab.
            for (i, kind) in trackside_kr::Trackside::ALL.into_iter().enumerate() {
                let rails = i >= 7;
                let x = if rails { (i as f64 - 8.5) * 5. } else { (i as f64 - 3.) * 4.2 };
                let z = if rails { 0. } else { -9. };
                trackside_kr::model(&b, v3(x, if rails { 0.3 } else { 0. }, z), 0., lod, kind);
                if rails {
                    for s in [-1., 1.] {
                        b.block(Mat::STEEL, x + s * 0.75, 0.2235, 3.2, 0.065, 0.153, if i == 7 { 11.4 } else { 4.9 }, 0x7a7570, 0.);
                    }
                    for k in 0..9 {
                        b.block(Mat::BASE, x, 0.08, 5.4 - k as f64 * 0.62, 2.4, 0.14, 0.24, 0x8f8a80, 0.);
                    }
                }
            }
        }
        "shops" => {
            // A wall along X with every frame at its usual height.
            b.block(Mat::BASE, 0., 3., -0.15, 34., 6., 0.3, 0xb7aa98, 0.);
            for (i, kind) in shop_frames_kr::Frontage::ALL.into_iter().enumerate() {
                use shop_frames_kr::Frontage::*;
                let y = match kind {
                    Shutter => 0.,
                    Awning => 2.3,
                    _ => 3.,
                };
                let paint = [0x23395d, 0xf1efe6, 0x8a8f90, 0xf4f2ea, 0xeee6d2, 0x7a2f2a, 0xb9bdbb][i];
                let p = v3((i as f64 - 3.) * 4.6, y, 0.);
                shop_frames_kr::model(&b, p, 0., lod, kind, kind.usual(), paint, true);
            }
        }
        "stop" => {
            use crate::scene::{bus_routes::nearby_bus_stops, bus_shelter::{Berth, shelter}};
            let stop = nearby_bus_stops(0., 0., 1e5).into_iter().next()?;
            for (t, span) in [(-6., 6.64), (1., 1.58), (5., 0.)] {
                let berth = Berth { stop, road: 0, width: 10., sign: 1., t, span };
                // A road along X whose kerb lies at z = 5, seen from beyond it.
                let at = |t: f64, q: f64, y: f64| v3(t, y - 0.135, q);
                shelter(&b, &|_, p, yaw, w, h| b.block(Mat::PAINT, p.x, p.y, p.z, w, h, 0.09, 0xe9ebe6, yaw), &berth, &at, js::PI / 2.);
            }
        }
        "rescue" => {
            use crate::scene::emergency::{Emergency, Kind, Responder};
            let place = |kind, x: f64, yaw: f64| Responder { kind, x, y: 0., z: 0., yaw };
            let row = [(Kind::Engine, -10.), (Kind::Ambulance, -5.), (Kind::Police, -0.5)];
            let mut places: Vec<_> = row.iter().map(|(kind, x)| place(*kind, *x, 0.)).collect();
            places.extend(row.iter().map(|(kind, x)| place(*kind, x + 14.5, js::PI)));
            out.append(0, Emergency::new(kit, places).1);
        }
        "korail" => {
            for (i, (kind, size)) in [
                (korail::Kind::Arrival, korail::Housing::LAMPS),
                (korail::Kind::ArrivalScreen, korail::Housing::SCREEN),
            ]
            .into_iter()
            .enumerate()
            {
                let p = v3(i as f64 * 2. - 1., 3.4, 0.);
                korail::hang_sized(&b, p, 0., lod, kind, 0.55, size)?;
            }
        }
        _ => return None,
    }
    let mut ground = b.finish();
    // The caller moves the whole model, but ranges keep their old centres.
    // Everything here is near.
    ground.draws.retain(|d| d.range.as_ref().is_none_or(|r| r.near == 0.));
    ground.draws.iter_mut().for_each(|d| d.range = None);
    ground.append(0, out);
    Some(ground)
}

/// Triangles and extents of everything above, one line each, for the tables
/// in the documentation and the limits in the tests.
pub fn costs() -> Vec<String> {
    let mut out = vec![];
    for (lod, far) in [(Lod::Near, false), (Lod::Mid, true)] {
        let line = |name: String, made: &form::Made| {
            let [a, b] = made.bounds();
            format!("{name}\t{lod:?}\t{}\t{:.3} {:.3} {:.3}\t{a:.3?} {b:.3?}", made.triangles(), b[0] - a[0], b[1] - a[1], b[2] - a[2])
        };
        for kind in street_kr::Street::ALL {
            out.push(line(format!("{kind:?}"), &street_kr::mesh(kind, lod)));
        }
        for kind in trackside_kr::Trackside::ALL {
            out.push(line(format!("{kind:?}"), &trackside_kr::mesh(kind, lod)));
        }
        for kind in shop_frames_kr::Frontage::ALL {
            for (part, made) in ["", " fittings"].iter().zip(shop_frames_kr::meshes(kind, lod, kind.usual().map(|v| js::round(v / 0.05) as u32)).iter()) {
                out.push(line(format!("{kind:?}{part}"), made));
            }
        }
        for full in [false, true] {
            out.push(line(format!("shelter {full}"), shelter_kr::made(full, !far)));
        }
        for kind in RoadVehicle::ALL {
            let g = road_cars::street::road_body(kind, far, None);
            let n = if g.indices.is_empty() { g.vertices.len() } else { g.indices.len() } / 3;
            out.push(format!("{kind:?}\t{lod:?}\t{n}\t{} vertices", g.vertices.len()));
        }
    }
    use road_cars::service;
    for (name, made) in [("engine", service::engine()), ("ambulance", service::ambulance()), ("police", service::police())] {
        let axis = |i: usize| made.body.vertices.iter().map(move |v| v.position[i]);
        let span: Vec<_> = (0..3).map(|i| axis(i).fold(f32::MIN, f32::max) - axis(i).fold(f32::MAX, f32::min)).collect();
        out.push(format!("{name}\tNear\t{}\t{span:.3?}\t{} films", made.body.indices.len() / 3, made.films.indices.len() / 3));
    }
    out
}

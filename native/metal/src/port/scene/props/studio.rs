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
                let shape = Arc::new(road_cars::road_body(kind, lod == Lod::Mid, long.then_some("143")).bound());
                let paint = [0x9aa0a4, 0x20262b, 0xe08a2a, 0xffffff, 0xffffff, 0x7c1f24, 0xe9eae6, 0x3f4d63][i];
                let m = *Matrix4::new().compose(v3(x, 0., if long { -3.5 } else { 0. }), Quaternion::default(), v3(1., 1., 1.));
                let mut draw = Draw::instanced(&shape, fleet, vec![Instance::new(&m, color(paint).to_array())]);
                (draw.cast_shadow, draw.receive_shadow, draw.vertex_colors) = (true, true, true);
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
    ground.append(0, out);
    Some(ground)
}

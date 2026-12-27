//! Reusable local models. The station or street chooses the site, orientation
//! and level of detail. Dimensions are in metres; +Z faces the viewer.
use super::geometry::{Batch, UNITS};
use crate::geom::{Euler, Geometry, Matrix4, Order, Quaternion, Vector3, v3};
use crate::js;
use crate::material::Mat;
use std::sync::{Arc, LazyLock};

pub mod low_rise_kr;
pub mod road_cars;
pub mod roadside_kr;

mod monitor;
pub(crate) mod monitor_sites;
pub use monitor::{Split, cctv, update_cctv};
pub mod alley;
pub mod belongings;
pub mod board_kr;
pub mod priority_models_kr;
pub mod facade;
pub mod fittings_kr;
pub mod form;
pub(crate) mod facade_sites;
pub mod forecourt_cycles;
pub mod forecourt_kr;
pub mod forecourt_street;
pub mod forecourt_transit;
pub mod platform;
// 실행 파일에 회사 이름이 남지 않게 파일 이름만 다르다.
#[path = "rail_sites.rs"]
pub(crate) mod korail_sites;
#[path = "platform_rail.rs"]
pub mod platform_korail;
pub(crate) mod placing;
pub(crate) mod platform_sites;
pub mod shelter_kr;
pub mod shop_frames_kr;
pub mod station_fronts_kr;
pub mod street;
pub mod street_kr;
pub mod street_more_kr;
pub(crate) mod street_sites;
#[cfg(feature = "captures")]
pub mod studio;
pub mod trackside_kr;
pub mod yard_detail;
pub mod street_goods;
pub mod trees_kr;
pub mod yard_kr;
pub mod lineside_kr;
pub mod mast_kr;
pub(crate) mod door_table_kr;
pub mod floor_marks_kr;
pub mod hall_tiles_kr;
pub mod square_kr;
pub mod speaker_kr;
pub mod stop_sign_kr;
pub mod track_gear_kr;
pub mod verge_kr;
pub mod weathered;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lod {
    Near,
    Mid,
}

impl Lod {
    /// Return None beyond the reach of the model, or for an invalid distance.
    pub fn at(distance: f64) -> Option<Self> {
        match distance {
            0.0..25.0 => Some(Self::Near),
            25.0..=80.0 => Some(Self::Mid),
            _ => None,
        }
    }
}

/// Local +X points to the right when looking at the front of the object.
/// Unlike Batch::place, these coordinates are already in world space.
struct Frame<'a> {
    batch: &'a Batch,
    p: Vector3,
    yaw: f64,
    sin: f64,
    cos: f64,
}

impl<'a> Frame<'a> {
    fn new(batch: &'a Batch, p: Vector3, yaw: f64) -> Self {
        Self {
            batch,
            p,
            yaw,
            sin: js::sin(yaw),
            cos: js::cos(yaw),
        }
    }
    fn at(&self, x: f64, y: f64, z: f64) -> Vector3 {
        v3(
            self.p.x + self.cos * x + self.sin * z,
            self.p.y + y,
            self.p.z - self.sin * x + self.cos * z,
        )
    }
    fn block(&self, x: f64, y: f64, z: f64, w: f64, h: f64, d: f64, color: u32) {
        let p = self.at(x, y, z);
        self.batch.block(Mat::BASE, p.x, p.y, p.z, w, h, d, color, self.yaw);
    }
    fn panel(&self, mat: Mat, x: f64, y: f64, z: f64, w: f64, h: f64, color: u32) {
        let p = self.at(x, y, z);
        self.batch.solid(&UNITS.plane, mat, p.x, p.y, p.z, w, h, 1., color, self.yaw);
    }
    fn pad(&self, mat: Mat, x: f64, y: f64, z: f64, w: f64, d: f64, color: u32) {
        let rot = *Quaternion::default().set_from_euler(Euler::ordered(-js::PI / 2., self.yaw, 0., Order::YXZ));
        let m = *Matrix4::new().compose(self.at(x, y, z), rot, v3(w, d, 1.));
        self.batch.add(&UNITS.plane, mat, &m, color);
    }
    fn face(&self, x: f64, y: f64, z: f64, w: f64, h: f64, color: u32) {
        self.panel(Mat::BASE, x, y, z, w, h, color);
    }
    fn floor(&self, x: f64, y: f64, z: f64, w: f64, d: f64, color: u32) {
        self.pad(Mat::BASE, x, y, z, w, d, color);
    }
}

#[cfg(test)]
pub(crate) mod shine;
#[cfg(test)]
mod tests;

#[cfg(test)]
thread_local! {
    /// Leaves the details out while whole stations are compared with the web,
    /// which has none of them. Everything else there still has to be equal.
    pub(crate) static BARE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Keep a cluster in one distance band. Both batches own their sign keys,
/// while all instances of a given geometry and material share a draw per band.
pub(super) fn add_detail(b: &Batch, center: Vector3, name: &'static str, build: impl Fn(&Batch, Lod)) {
    add_changed(b, center, name, |key| key, build);
}
/// `add_detail` with another material for some of the draws.
pub(super) fn add_changed(b: &Batch, center: Vector3, name: &'static str, change: impl Fn(Mat) -> Mat, build: impl Fn(&Batch, Lod)) {
    #[cfg(test)]
    if BARE.get() {
        return;
    }
    for (lod, near, far) in [(Lod::Near, 0., 25.), (Lod::Mid, 25., 80.)] {
        let detail = Batch::new(&b.course, &b.kit, name);
        build(&detail, lod);
        let mut model = detail.finish();
        road_cars::street::one_band(&mut model);
        for draw in &mut model.draws {
            draw.material = change(draw.material);
            draw.range = Some(crate::model::Range {
                center,
                near,
                far,
                hysteresis: 0.,
            });
        }
        b.append(model);
    }
}
/// Middle of the wagons that stand on a siding at `d` for good, across the track. No train runs there.
pub fn parked_wagons(c: &crate::course::Course, d: f64) -> Vec<f64> {
    placing::seobinggo::parked(c, d)
}

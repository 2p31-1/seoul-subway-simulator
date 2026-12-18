//! src/scene/seoul-land.ts
use crate::memo::Memo;
use crate::scene::road_grade::{Roads, Row};

/// A side track outside the fully modelled cells, from its two rail levels.
#[derive(Clone, Debug)]
pub struct SideTrack {
    pub row: Row,
    pub x: f64,
    pub z: f64,
    pub u: f64,
    pub v: f64,
    pub dx: f64,
    pub dz: f64,
    pub cx: f64,
    pub cz: f64,
    pub y: f64,
    pub h: f64,
    pub length: f64,
}

/// What other modules ask of `SeoulLand`. Functions take `&dyn Land`, and
/// objects that keep it an `Rc<dyn Land>`. Only `ground` is required, so a
/// test can stand in with one closure's worth of terrain, as on the web.
pub trait Land {
    fn ground(&self, x: f64, z: f64) -> f64;
    /// `WeakMap<SeoulLand, …>`.
    fn memo(&self) -> &Memo;
    /// The terrain before roads were cut into it. `land.roadBase?.(x, z) ?? land.ground(x, z)`.
    fn road_base(&self, x: f64, z: f64) -> f64 {
        self.ground(x, z)
    }
    fn water(&self, _x: f64, _z: f64) -> bool {
        unimplemented!("water")
    }
    /// Whether a footprint touches a side track. `angle` in radians.
    fn on_track(&self, _x: f64, _z: f64, _w: f64, _l: f64, _angle: f64) -> bool {
        unimplemented!("on_track")
    }
    fn planting_clear(&self, _x: f64, _z: f64, _width: f64) -> bool {
        unimplemented!("planting_clear")
    }
    /// The web's `ignorePaths` defaults to false.
    fn rail_pier_clear(&self, _x: f64, _z: f64, _radius: f64, _ignore_paths: bool) -> bool {
        unimplemented!("rail_pier_clear")
    }
    /// `land.roofAt?.(x, z)`: none until the world sets it.
    fn roof_at(&self, _x: f64, _z: f64) -> Option<f64> {
        None
    }
    /// The generator of the side tracks in one 250 m cell.
    fn background_tracks(&self, _i: i32, _j: i32) -> Vec<SideTrack> {
        unimplemented!("background_tracks")
    }
    fn background_towers(&self) -> Roads {
        unimplemented!("background_towers")
    }
    fn building_roads(&self) -> Roads {
        unimplemented!("building_roads")
    }
}

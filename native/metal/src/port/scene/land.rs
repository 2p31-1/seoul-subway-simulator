//! The face `SeoulLand` shows to the other modules. On the web they import
//! its type from `seoul-land.ts`; a trait here keeps them from waiting for it.
use crate::js;
use crate::memo::Memo;
use crate::scene::geometry::Batch;
use crate::scene::road_grade::{Roads, Row};
use std::rc::Rc;

/// `{ground(x, z): number}`. A closure will do.
pub trait Surface {
    fn ground(&self, x: f64, z: f64) -> f64;
}
impl<F: Fn(f64, f64) -> f64> Surface for F {
    fn ground(&self, x: f64, z: f64) -> f64 {
        self(x, z)
    }
}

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
/// objects that keep it an `Rc<dyn Land>`. Only the ground and the
/// memo are required, so a test can stand in with little, as on the web.
pub trait Land: Surface {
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
    /// `land.traffic?.park(b, x, y, z, yaw, color, suv)`.
    fn park(&self, _b: &Batch, _x: f64, _y: f64, _z: f64, _yaw: f64, _color: u32, _suv: bool) {}
    /// `land.roofAt = roof`, set by the cityscape.
    fn set_roof_at(&self, _roof: Rc<dyn Fn(f64, f64) -> f64>) {
        unimplemented!("set_roof_at")
    }
}

/// A 32 m terrain vertex near a tunnel, with its place in the cross section.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TunnelNode {
    pub range: f64,
    pub x: f64,
    pub y: f64,
    pub inside: f64,
}
/// Keyed by `i * 65536 + j`. The web looks up fractional keys between the
/// vertices too, so the key stays a number.
pub type TerrainNodes = js::Map<js::Num, TunnelNode>;

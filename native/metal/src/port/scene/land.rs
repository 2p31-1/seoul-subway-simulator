//! The face `SeoulLand` shows to the other modules, and the plain data of
//! the terrain they share. Chunks are built on worker threads, so all of it
//! is `Send + Sync`.
use crate::material::KeyMap;
use std::collections::HashMap;

/// `{ground(x, z): number}`. A closure will do.
pub trait Surface: Send + Sync {
    fn ground(&self, x: f64, z: f64) -> f64;
    /// 냇물을 파기 전의 땅. 땅의 메시가 이 높이를 쓰므로 먼 땅의 가장자리도 여기에 맞춘다.
    fn uncut(&self, x: f64, z: f64) -> f64 {
        self.ground(x, z)
    }
    /// 언덕을 고른 자리에 든 64 m 격자점의 높이. 먼 땅도 거기서는 표고 대신 이 높이를 쓴다.
    fn leveled(&self, _i: i32, _j: i32) -> Option<f64> {
        None
    }
}
impl<F: Fn(f64, f64) -> f64 + Send + Sync> Surface for F {
    fn ground(&self, x: f64, z: f64) -> f64 {
        self(x, z)
    }
}

/// Index of a 250 m cell, `"i,j"` in the data files.
pub type Cell = (i32, i32);
/// Mapped side tracks as `[x, z, u, v]`, at most 18 m long.
pub type Yards = KeyMap<Cell, Box<[[f64; 4]]>>;
/// Distant towers as `[x, z, w, l, yaw, h]` by cell, in the order of the
/// file. Far off, walls in one plane are won by the first one drawn, so the
/// order shows on screen.
#[derive(Default)]
pub struct Towers {
    rows: Vec<Box<[[f64; 6]]>>,
    cells: HashMap<Cell, usize>,
}
impl Towers {
    pub fn get(&self, cell: &Cell) -> Option<&[[f64; 6]]> {
        self.cells.get(cell).map(|i| &*self.rows[*i])
    }
    pub fn values(&self) -> impl Iterator<Item = &[[f64; 6]]> {
        self.rows.iter().map(|r| &**r)
    }
}
impl FromIterator<(Cell, Box<[[f64; 6]]>)> for Towers {
    fn from_iter<I: IntoIterator<Item = (Cell, Box<[[f64; 6]]>)>>(list: I) -> Self {
        let mut out = Self::default();
        for (cell, rows) in list {
            out.cells.insert(cell, out.rows.len());
            out.rows.push(rows);
        }
        out
    }
}

/// A side track between its two rail levels `y` and `h`, or another line
/// with a level at each end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SideTrack {
    pub x: f64,
    pub z: f64,
    pub u: f64,
    pub v: f64,
    pub y: f64,
    pub h: f64,
}

/// What other modules ask of `SeoulLand`. Functions take `&dyn Land`, and
/// objects that keep it an `Arc<dyn Land>`. Only the ground is required, so
/// a test can stand in with little, as on the web.
pub trait Land: Surface {
    /// The terrain before roads were cut into it.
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
    /// The roof above a point: -∞ without one, and before the city is there.
    fn roof_at(&self, _x: f64, _z: f64) -> f64 {
        f64::NEG_INFINITY
    }
    /// The top of the pavement along a mapped street, -∞ away from one.
    fn paving(&self, _x: f64, _z: f64) -> f64 {
        f64::NEG_INFINITY
    }
    /// 둥근 모퉁이의 차도나 연석 위인가. 출구의 바닥은 여기까지 나오지 않는다.
    fn rounded_off(&self, _x: f64, _z: f64) -> bool {
        false
    }
    /// The top of the yards, lawns and squares laid on the terrain of a
    /// quarter, -∞ where there are none and before the city is there.
    fn covering(&self, _x: f64, _z: f64) -> f64 {
        f64::NEG_INFINITY
    }
    /// Whether something of this radius reaches the tactile strip of a street.
    fn tactile(&self, _x: f64, _z: f64, _radius: f64) -> bool {
        false
    }
    /// Whether the ground is open under an entrance, down to real stairs.
    fn dug(&self, e: &super::subway_entrances::Entry) -> bool {
        self.dug_to(e).is_some()
    }
    /// 문턱에서 그 구멍의 뒤끝까지. 구멍이 없으면 없다.
    fn dug_to(&self, _e: &super::subway_entrances::Entry) -> Option<f64> {
        None
    }
    /// 이 자리에 그려지는 측선의 레일 윗면. 측선이 없으면 없다.
    fn siding_rail(&self, _x: f64, _z: f64) -> Option<f64> {
        None
    }
    /// Whether the terrain itself has a hole here, over a cutting or a pit.
    fn hollow(&self, _x: f64, _z: f64) -> bool {
        false
    }
    /// 지하차도와 그리로 내려가는 길이 땅을 비운 자리인가. 역의 계단과 굴 어귀, 얕은 굴의 위는 아니다.
    fn sunken(&self, _x: f64, _z: f64) -> bool {
        false
    }
    /// 바깥 벽이 이 자리에서 `reach` 안에 드는 지하차도의 토막들.
    fn bores_about(&self, _x: f64, _z: f64, _reach: f64) -> Vec<super::underpass::Bore> {
        vec![]
    }
    /// 바닥이 `floor`에 놓인 건물이 지하차도의 하늘이 열린 칸을 막고 서는가. `covers`는 건물이 그 점을 덮는가이다.
    fn across_bore(&self, _floor: f64, _covers: &dyn Fn(f64, f64) -> bool) -> bool {
        false
    }
    /// The outer edges of the pavements that reach into a box from (x, z) to
    /// (u, v), each with the level of its top at both ends.
    fn pavement_edges(&self, _box: [f64; 4]) -> Vec<SideTrack> {
        vec![]
    }
    /// The side tracks of one cell that no detailed yard draws.
    fn background_tracks(&self, _cell: Cell) -> Vec<SideTrack> {
        unimplemented!("background_tracks")
    }
    fn background_towers(&self, _cell: Cell) -> &[[f64; 6]] {
        unimplemented!("background_towers")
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
/// By column and row of the 32 m grid.
pub type TerrainNodes = HashMap<(i32, i32), TunnelNode>;

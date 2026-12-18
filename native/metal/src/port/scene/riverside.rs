//! `src/scene/riverside.ts`.
use super::oksu_bank::oksu_path;
use super::ttukseom::{ttukseom_ground, ttukseom_park};
use crate::course::Course;
use crate::js::{self, Map};
use crate::lines::smoothstep;
use crate::seoul::cover::{Cover, Tiles};
use crate::three as T;
use serde::Deserialize;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

type XY = [f64; 2];
#[derive(Deserialize)]
pub struct Channel {
    pub banks: Vec<Vec<Vec<XY>>>,
    pub surface: Vec<Vec<Vec<XY>>>,
}
#[derive(Deserialize)]
struct WaterMap {
    han: Channel,
    jangam: Channel,
    tidal: Channel,
}
#[derive(Clone, Copy)]
struct Segment {
    x: f64,
    z: f64,
    u: f64,
    v: f64,
}
/// The cell of 128 m a coordinate falls in.
fn cell(x: f64) -> i64 {
    (x / 128.).floor() as i64
}
fn layer(x: f64, z: f64) -> i64 {
    cell(x) * 65536 + cell(z)
}
pub const HAN_LEVEL: f64 = 5.7;
// Approximate stage through the narrow Jungnangcheon reach at Jangam.
// The DEM mostly samples adjacent embankments, grading down to Dobongsan.
fn stream_level(z: f64) -> f64 {
    29. - (z + 14304.) * 0.0026
}

/// The 4096 m tile and the 16 m cell of a cell centre.
fn texel(x: f64, z: f64) -> ((i32, i32), usize) {
    let (u, v) = ((x / 4096.).floor(), (z / 4096.).floor());
    let id = (z - v * 4096. - 8.) * 16. + (x - u * 4096. - 8.) / 16.;
    ((u as i32, v as i32), id as usize)
}
// The tiles still shared with the original map are copied on their first
// change, which `Rc::make_mut` does for the comparison with `tiles[k]`.
fn paint_cell(out: &mut Tiles, shore: &mut Tiles, k: (i32, i32), id: usize, wet: bool) {
    Rc::make_mut(out.get_mut(&k).unwrap())[id] = if wet { 1 } else { 0 };
    // A real water mesh covers the channel. Leave the shader background
    // as riverbank soil instead of a second blue surface.
    Rc::make_mut(shore.get_mut(&k).unwrap())[id] = 0;
}

fn clear_land(out: &mut Tiles, shore: &mut Tiles, rect: [f64; 4], kind: u8, inside: impl Fn(f64, f64) -> bool) {
    let [west, north, east, south] = rect;
    let mut z = north;
    while z <= south {
        let mut x = west;
        while x <= east {
            let (k, id) = texel(x, z);
            if out.get(&k).is_some_and(|tile| tile[id] == kind) && inside(x, z) {
                paint_cell(out, shore, k, id, false);
            }
            x += 16.;
        }
        z += 16.;
    }
}

pub struct Banks {
    pub data: Channel,
    rows: Map<i64, Vec<Segment>>,
    scans: RefCell<HashMap<i64, Rc<[f64]>>>,
    grid: HashMap<i64, Vec<Segment>>,
}
impl Banks {
    fn new(data: Channel) -> Self {
        let mut rows: Map<i64, Vec<Segment>> = Map::new();
        let mut grid: HashMap<i64, Vec<Segment>> = HashMap::new();
        for ring in data.banks.iter().flatten() {
            let [mut x, mut z] = *ring.last().unwrap();
            for &[u, v] in ring {
                let segment = Segment { x, z, u, v };
                let (left, right) = (cell(js::min(x, u)), cell(js::max(x, u)));
                let (top, bottom) = (cell(js::min(z, v)), cell(js::max(z, v)));
                for j in top..=bottom {
                    rows.entry(j, Vec::new).push(segment);
                }
                // A narrow neighbour search at the terrain vertices. A land point
                // outside these buckets does not need its bank distance measured.
                // The Ttukseom terrace extends up to 298 m from the water.
                let r = if js::max(x, u) > 6650. && js::min(x, u) < 8800. && js::max(z, v) > 3300. && js::min(z, v) < 4660. {
                    3
                } else {
                    1
                };
                for i in left - r..=right + r {
                    for j in top - r..=bottom + r {
                        grid.entry(i * 65536 + j).or_default().push(segment);
                    }
                }
                x = u;
                z = v;
            }
        }
        Self { data, rows, scans: RefCell::default(), grid }
    }
    fn row(&self, b: f64) -> &[Segment] {
        self.rows.get(&cell(b)).map_or(&[], Vec::as_slice)
    }
    /// Only for whole `b`, as the results are kept.
    fn scan(&self, b: f64) -> Rc<[f64]> {
        if let Some(old) = self.scans.borrow().get(&(b as i64)) {
            return old.clone();
        }
        let mut hits = vec![];
        for &Segment { x, z, u, v } in self.row(b) {
            if (z > b) != (v > b) {
                hits.push(x + (u - x) * (b - z) / (v - z));
            }
        }
        js::sort_by(&mut hits, |a, b| a - b);
        let hits: Rc<[f64]> = hits.into();
        self.scans.borrow_mut().insert(b as i64, hits.clone());
        hits
    }
    // An even number of intersections puts a point back on dry land, also
    // inside islands and across separate arms of the river.
    pub fn wet(&self, a: f64, b: f64) -> bool {
        // Terrain and cover grids share rows. Avoid caching arbitrary positions.
        if b % 8. == 0. {
            return self.scan(b).iter().position(|hit| a < *hit).is_some_and(|i| i % 2 == 1);
        }
        let mut inside = false;
        for &Segment { x, z, u, v } in self.row(b) {
            if (z > b) != (v > b) && a < x + (u - x) * (b - z) / (v - z) {
                inside = !inside;
            }
        }
        inside
    }
    pub fn shore(&self, a: f64, b: f64) -> f64 {
        let mut best = f64::INFINITY;
        let park = a >= 7000. && a <= 8450. && b >= 3620. && b <= 4340.;
        for &Segment { x, z, u, v } in self.grid.get(&layer(a, b)).map_or(&[][..], Vec::as_slice) {
            let (dx, dz) = (u - x, v - z);
            let t = js::max(0., js::min(1., ((a - x) * dx + (b - z) * dz) / js::or(dx * dx + dz * dz, 1.)));
            best = js::min(best, js::pow(a - x - dx * t, 2.) + js::pow(b - z - dz * t, 2.));
        }
        if !park && best > 128. * 128. {
            best = f64::INFINITY;
        }
        (if self.wet(a, b) { -1. } else { 1. }) * best.sqrt()
    }
    fn paint(&self, tiles: &Cover, out: &mut Tiles, shore: &mut Tiles, margin: f64, clear_islands: bool) {
        // Replace water-class omissions under bridges and keep the 16 m atlas
        // from tinting the dry shore blue. Never mutate another course's cover.
        for row in self.rows.keys() {
            let mut z = *row as f64 * 128. + 8.;
            while z < (*row + 1) as f64 * 128. {
                let hits = self.scan(z);
                for i in (0..hits.len()).step_by(2) {
                    let a = hits[i] - margin;
                    let b = hits.get(i + 1).map_or(f64::NAN, |hit| hit + margin);
                    // The two tidal islands also contain inland WorldCover water
                    // pixels that would otherwise leave isolated blue pools on dry land.
                    let left = if clear_islands && i > 0 { hits[i - 1] } else { a - 24. };
                    let mut x = (left / 16.).floor() * 16. + 8.;
                    while x <= b + 24. {
                        let (k, id) = texel(x, z);
                        let wet = x >= a && x < b;
                        if tiles.get(k).is_some_and(|tile| wet || tile[id] == 1 && !self.wet(x, z)) {
                            paint_cell(out, shore, k, id, wet);
                        }
                        x += 16.;
                    }
                }
                z += 16.;
            }
        }
    }
}

#[derive(Default)]
struct Water {
    han: Option<Rc<Banks>>,
    jangam: Option<Rc<Banks>>,
    tidal: Option<Rc<Banks>>,
}
thread_local! {
    static WATER: RefCell<Water> = RefCell::default();
    /// Original cover, the one with the river painted in, and its shoulders.
    static COVERS: RefCell<Vec<(Weak<Tiles>, Cover, Cover)>> = const { RefCell::new(vec![]) };
}
fn han() -> Option<Rc<Banks>> {
    WATER.with_borrow(|w| w.han.clone())
}
fn jangam() -> Option<Rc<Banks>> {
    WATER.with_borrow(|w| w.jangam.clone())
}
fn tidal() -> Option<Rc<Banks>> {
    WATER.with_borrow(|w| w.tidal.clone())
}
pub fn shore_cover(tiles: &Cover) -> Cover {
    COVERS.with_borrow(|list| list.iter().find(|e| e.1.is(tiles)).map_or(tiles, |e| &e.2).clone())
}
/// The unpacked `seoul-han-water.bin`.
pub fn set_han_water(bytes: &[u8]) -> Result<(), serde_json::Error> {
    let data: WaterMap = serde_json::from_slice(bytes)?;
    WATER.set(Water {
        han: Some(Rc::new(Banks::new(data.han))),
        jangam: Some(Rc::new(Banks::new(data.jangam))),
        tidal: Some(Rc::new(Banks::new(data.tidal))),
    });
    COVERS.take();
    Ok(())
}
pub fn has_han_water() -> bool {
    WATER.with_borrow(|w| w.han.is_some())
}
pub fn han_shore(x: f64, z: f64) -> f64 {
    han().map_or(f64::INFINITY, |b| b.shore(x, z))
}
pub fn han_water(x: f64, z: f64) -> bool {
    han().is_some_and(|b| b.wet(x, z))
}
pub fn tidal_shore(x: f64, z: f64) -> f64 {
    if x < -35700. || x > -33450. || z < 1340. || z > 3100. {
        return f64::INFINITY;
    }
    tidal().map_or(f64::INFINITY, |b| b.shore(x, z))
}
// Only these two OSM islands have woodland confirmed below the normal
// 6 m canopy cutoff. Leave a buffer for the interpolated terrain edge.
fn island(x: f64, z: f64) -> bool {
    x >= -35580. && x <= -34360. && z >= 1890. && z <= 2360.
}
pub fn tidal_grove(x: f64, z: f64, radius: f64) -> bool {
    tidal().is_some_and(|b| island(x, z) && b.shore(x, z) > radius + 8.)
}
// Camera floor includes the small under-bank apron of the surface mesh.
pub fn river_surface(x: f64, z: f64) -> f64 {
    if han_shore(x, z) <= 14. {
        return HAN_LEVEL;
    }
    if jangam().is_some_and(|b| b.shore(x, z) <= 13.) {
        return stream_level(z);
    }
    if tidal_shore(x, z) < 0. {
        return 0.;
    }
    f64::NEG_INFINITY
}
pub fn river_cover(_c: &Course, tiles: &Cover) -> Cover {
    let (Some(han), Some(jangam)) = (han(), jangam()) else { return tiles.clone() };
    if let Some(old) = COVERS.with_borrow(|list| list.iter().find(|e| tiles.is_weak(&e.0)).map(|e| e.1.clone())) {
        return old;
    }
    let mut out = tiles.tiles().clone();
    let mut shore = out.clone();
    han.paint(tiles, &mut out, &mut shore, 0., false);
    jangam.paint(tiles, &mut out, &mut shore, 14., false);
    if let Some(tidal) = tidal() {
        tidal.paint(tiles, &mut out, &mut shore, 0., true);
    }
    // WorldCover mistakes some riverside lawns for paddies. Prevent field
    // ridges across the steps and paths without disturbing the water mask.
    clear_land(&mut out, &mut shore, [7144., 3640., 8360., 4266.], 3, ttukseom_park);
    clear_land(&mut out, &mut shore, [4104., 1688., 5144., 2496.], 3, oksu_path);
    // The slanting north bank of Nodeulseom leaves isolated water pixels
    // beyond the 24 m scanline margin. Keep the mapped channel intact.
    clear_land(&mut out, &mut shore, [-2040., 5208., -1368., 5544.], 1, |x, z| !han_water(x, z));
    let out = Cover::new(out);
    COVERS.with_borrow_mut(|list| {
        list.retain(|e| e.0.strong_count() > 0);
        list.push((tiles.downgrade(), out.clone(), Cover::new(shore)));
    });
    out
}

// Bring both banks to the same stage as the rendered surface, tapering
// to the original 32 m terrain mesh outside the immediate channel.
pub fn river_bed(c: &Course, x: f64, z: f64, h: f64) -> f64 {
    if x < -33000. && c.line.code == "Ke" {
        // The 64 m DEM samples Yeongjong Bridge as intermittent land. Only
        // lower its mapped tidal channel. The eastern island crosses the deck.
        // Fade back into the existing mudflats at the edge of the OSM window.
        let edge = js::min_of([x + 35700., -33450. - x, z - 1340., 3100. - z]);
        if edge <= 0. {
            return h;
        }
        let d = tidal_shore(x, z);
        if d > 0. && island(x, z) {
            return js::max(h * smoothstep(0., 48., d), js::min(7., 0.085 * d));
        }
        if d >= 64. {
            return h;
        }
        let y = js::max(-4., 0.085 * d);
        return h + (y - h) * smoothstep(0., 96., edge) * (1. - smoothstep(20., 64., d));
    }
    let stream = x > 5800. && x < 6900. && z < -11700. && z > -16450.;
    let d = if stream { jangam().map_or(f64::INFINITY, |b| b.shore(x, z)) } else { han_shore(x, z) };
    if d >= 64. {
        return if stream { h } else { ttukseom_ground(x, z, h, d) };
    }
    let stage = if stream { stream_level(z) } else { HAN_LEVEL };
    let bed = stage + js::max(if stream { -2.2 } else { -12. }, 0.1 * (d - if stream { 6. } else { 0. }));
    let y = bed + (h - bed) * smoothstep(32., 64., d);
    if !stream && d > 8. { ttukseom_ground(x, z, y, d) } else { y }
}

pub fn seoul_water(stream: bool, material: &T::Material) -> T::Object3D {
    let channel = if stream { jangam() } else { han() }.expect("Missing Seoul river data");
    let points = |ring: &Vec<XY>| ring.iter().map(|[x, z]| T::v2(*x, -*z)).collect::<Vec<_>>();
    let shapes: Vec<T::Shape> = channel
        .data
        .surface
        .iter()
        .map(|rings| {
            let mut shape = T::Shape::from_points(&points(&rings[0]));
            shape.holes = rings[1..].iter().map(|r| T::Path::from_points(&points(r))).collect();
            shape
        })
        .collect();
    let geometry = T::ShapeGeometries(&shapes, 12).rotate_x(-js::PI / 2.);
    let water = T::Mesh(&geometry, material);
    water.set_name(if stream { "Jungnangcheon" } else { "Han River" });
    if stream {
        let p = geometry.attribute("position");
        for i in 0..p.count() {
            p.set_y(i, stream_level(p.get_z(i)));
        }
    } else {
        water.set_position(0., HAN_LEVEL, 0.);
    }
    water
}

pub fn arakawa(c: &Course, d: f64) -> bool {
    c.line.code == "T" && (c.frame(d).x - 8800.).abs() < 590.
}

// Approximate pool levels from the local 64 m DEM median for WorldCover
// water cells within 1.28 km of the Gapyeong and Yangsu crossings.
pub fn water_level(c: &Course, a: f64, b: f64) -> f64 {
    let code = c.line.code.as_str();
    let tidal = code == "Ke" && c.frame((a + b) / 2.).x < -25000.;
    let pool = if tidal {
        0.
    } else if code.starts_with("Kf") {
        54.
    } else if code == "Kc" {
        28.
    } else if code.starts_with('K') {
        HAN_LEVEL
    } else {
        1.4
    };
    js::min(pool, js::min(c.frame(a).y, c.frame(b).y) - 2.85)
}

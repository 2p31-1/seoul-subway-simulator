//! `src/scene/riverside.ts`: the mapped banks of the Han, the Jungnangcheon
//! and the tidal channel at Yeongjong, and what they do to the terrain.
//!
//! `Riverside`, `flyovers` and `riverData` draw the Arakawa for the Tokyo
//! line T, which the Seoul edition does not offer. They are not ported.
use super::cheonggye::{cheonggye, cheonggye_bed, cheonggye_cover};
use super::gyeongan::{GYEONGAN_HALF, gyeongan, gyeongan_bed, gyeongan_cover};
use super::oksu_bank::oksu_path;
use super::stations::iris_garden_map::in_iris_garden;
use super::ttukseom::{ttukseom_ground, ttukseom_park};
use crate::course::Course;
use crate::geom::{Geometry, Path, Shape, ShapeGeometries, v2};
use crate::js;
use crate::lines::smoothstep;
use crate::material::WEB_LOOK;
use crate::seoul::city::unzip;
use crate::seoul::cover::Cover;
use serde::Deserialize;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, OnceLock};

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
fn cell(x: f64) -> i32 {
    (x / 128.).floor() as i32
}
pub const HAN_LEVEL: f64 = 5.7;
/// The 4096 m tile and the 16 m cell of a cell centre.
pub fn texel(x: f64, z: f64) -> ((i32, i32), usize) {
    let (column, row) = ((x / 16.).floor() as i32, (z / 16.).floor() as i32);
    ((column >> 8, row >> 8), ((row & 255) << 8 | column & 255) as usize)
}
/// The centres of 16 m cells from `lo`, up to and including `hi`.
fn centres(lo: f64, hi: f64) -> impl Iterator<Item = f64> {
    let n = if hi >= lo { ((hi - lo) / 16.).floor() as usize + 1 } else { 0 };
    (0..n).map(move |i| lo + 16. * i as f64)
}

/// The course's cover with the rivers drawn in, and the same for the
/// ground shader. A real water mesh covers the channel, so `shore` has
/// riverbank soil there instead of a second blue surface.
#[derive(Clone, Debug, Default)]
pub struct RiverCover {
    pub cover: Cover,
    pub shore: Cover,
}
impl RiverCover {
    fn paint(&mut self, k: (i32, i32), id: usize, wet: bool) {
        self.cover.tile_mut(k).unwrap()[id] = wet as u8;
        self.shore.tile_mut(k).unwrap()[id] = 0;
    }
    fn clear_land(&mut self, rect: [f64; 4], kind: u8, inside: impl Fn(f64, f64) -> bool) {
        let [west, north, east, south] = rect;
        for z in centres(north, south) {
            for x in centres(west, east) {
                let (k, id) = texel(x, z);
                if self.cover.tile(k).is_some_and(|tile| tile[id] == kind) && inside(x, z) {
                    self.paint(k, id, false);
                }
            }
        }
    }
}

/// Segments sorted into buckets, stored back to back.
#[derive(Default)]
struct Buckets<K> {
    ranges: HashMap<K, Range<u32>>,
    segments: Vec<Segment>,
}
impl<K: std::hash::Hash + Eq + Copy> Buckets<K> {
    fn new(entries: &[(K, Segment)]) -> Self {
        let mut lists: HashMap<K, Vec<Segment>> = HashMap::new();
        for (k, s) in entries {
            lists.entry(*k).or_default().push(*s);
        }
        let mut segments = Vec::with_capacity(entries.len());
        let ranges = lists
            .into_iter()
            .map(|(k, list)| {
                let start = segments.len() as u32;
                segments.extend(list);
                (k, start..segments.len() as u32)
            })
            .collect();
        Self { ranges, segments }
    }
    fn get(&self, k: K) -> &[Segment] {
        self.ranges.get(&k).map_or(&[], |r| &self.segments[r.start as usize..r.end as usize])
    }
}

pub struct Banks {
    /// The outlines of the water surface, each with its holes.
    pub surface: Vec<Vec<Vec<XY>>>,
    /// Segments by 128 m row.
    rows: Buckets<i32>,
    /// Crossings of the bank along z = 8 n, in ascending x, from the first
    /// row of cells on. Both the terrain and the cover sample these lines.
    scans: Vec<Vec<f64>>,
    first: i32,
    /// Segments near a 128 m cell.
    grid: Buckets<(i32, i32)>,
}
impl Banks {
    fn new(data: Channel) -> Self {
        let (mut rows, mut grid) = (vec![], vec![]);
        for ring in data.banks.iter().flatten() {
            let [mut x, mut z] = *ring.last().unwrap();
            for &[u, v] in ring {
                let segment = Segment { x, z, u, v };
                let (left, right) = (cell(x.min(u)), cell(x.max(u)));
                let (top, bottom) = (cell(z.min(v)), cell(z.max(v)));
                rows.extend((top..=bottom).map(|j| (j, segment)));
                // A narrow neighbour search at the terrain vertices. A land point
                // outside these buckets does not need its bank distance measured.
                // The Ttukseom terrace extends up to 298 m from the water.
                let wide = x.max(u) > 6650. && x.min(u) < 8800. && z.max(v) > 3300. && z.min(v) < 4660.;
                let r = if wide { 3 } else { 1 };
                for i in left - r..=right + r {
                    grid.extend((top - r..=bottom + r).map(|j| ((i, j), segment)));
                }
                x = u;
                z = v;
            }
        }
        let first = rows.iter().map(|r| r.0).min().unwrap_or(0);
        let last = rows.iter().map(|r| r.0).max().unwrap_or(-1);
        let rows = Buckets::new(&rows);
        let scans = (first * 16..(last + 1) * 16).map(|n| crossings(rows.get(n >> 4), n as f64 * 8.)).collect();
        Self { surface: data.surface, rows, scans, first, grid: Buckets::new(&grid) }
    }
    /// The crossings along z = 8 n.
    fn scan(&self, n: i32) -> &[f64] {
        usize::try_from(n - self.first * 16).ok().and_then(|i| self.scans.get(i)).map_or(&[], Vec::as_slice)
    }
    // An even number of intersections puts a point back on dry land, also
    // inside islands and across separate arms of the river.
    pub fn wet(&self, a: f64, b: f64) -> bool {
        if b % 8. == 0. {
            return self.scan((b / 8.) as i32).iter().position(|hit| a < *hit).is_some_and(|i| i % 2 == 1);
        }
        let mut inside = false;
        for &Segment { x, z, u, v } in self.rows.get(cell(b)) {
            if (z > b) != (v > b) && a < x + (u - x) * (b - z) / (v - z) {
                inside = !inside;
            }
        }
        inside
    }
    /// Metres to the bank, negative over water; infinite where it is far.
    pub fn shore(&self, a: f64, b: f64) -> f64 {
        let mut best = f64::INFINITY;
        for &Segment { x, z, u, v } in self.grid.get((cell(a), cell(b))) {
            let (dx, dz) = (u - x, v - z);
            let square = dx * dx + dz * dz;
            let along = (a - x) * dx + (b - z) * dz;
            let t = (along / if square == 0. { 1. } else { square }).clamp(0., 1.);
            let (p, q) = (a - x - dx * t, b - z - dz * t);
            best = best.min(p * p + q * q);
        }
        let park = (7000. ..=8450.).contains(&a) && (3620. ..=4340.).contains(&b);
        if !park && best > 128. * 128. {
            best = f64::INFINITY;
        }
        if self.wet(a, b) { -best.sqrt() } else { best.sqrt() }
    }
    fn paint(&self, tiles: &Cover, out: &mut RiverCover, margin: f64, clear_islands: bool) {
        // Replace water-class omissions under bridges and keep the 16 m atlas
        // from tinting the dry shore blue. Cell centres are on odd scans.
        for (n, hits) in self.scans.iter().enumerate().skip(1).step_by(2) {
            let z = (self.first * 16 + n as i32) as f64 * 8.;
            for i in (0..hits.len() / 2 * 2).step_by(2) {
                let (a, b) = (hits[i] - margin, hits[i + 1] + margin);
                // The two tidal islands also contain inland WorldCover water
                // pixels that would otherwise leave isolated blue pools on dry land.
                let left = if clear_islands && i > 0 { hits[i - 1] } else { a - 24. };
                for x in centres((left / 16.).floor() * 16. + 8., b + 24.) {
                    let (k, id) = texel(x, z);
                    let wet = x >= a && x < b;
                    if tiles.tile(k).is_some_and(|tile| wet || tile[id] == 1 && !self.wet(x, z)) {
                        out.paint(k, id, wet);
                    }
                }
            }
        }
    }
}
fn crossings(row: &[Segment], b: f64) -> Vec<f64> {
    let hits = row.iter().filter(|s| (s.z > b) != (s.v > b));
    let mut hits: Vec<f64> = hits.map(|s| s.x + (s.u - s.x) * (b - s.z) / (s.v - s.z)).collect();
    hits.sort_by(f64::total_cmp);
    hits
}

/// Approximate stage along Jungnangcheon, from Jangam to the Han at Seoul
/// Forest. The DEM mostly samples the embankments. Follow its lowest cells in
/// the channel and reach the pool of the Han at the confluence.
const STAGES: [XY; 8] = [
    [-11776., 22.427],
    [-10752., 20.4],
    [-8448., 16.2],
    [-5632., 13.2],
    [-3000., 12.4],
    [0., 10.8],
    [900., 7.4],
    [1400., HAN_LEVEL],
];
pub fn stream_level(z: f64) -> f64 {
    if z <= STAGES[0][0] {
        return 29. - (z + 14304.) * 0.0026;
    }
    for pair in STAGES.windows(2) {
        let [[a, h], [b, y]] = [pair[0], pair[1]];
        if z < b {
            return h + (y - h) * (z - a) / (b - a);
        }
    }
    HAN_LEVEL
}
// Only these two OSM islands have woodland confirmed below the normal
// 6 m canopy cutoff. Leave a buffer for the interpolated terrain edge.
fn island(x: f64, z: f64) -> bool {
    (-35580. ..=-34360.).contains(&x) && (1890. ..=2360.).contains(&z)
}
/// The mapped water of `seoul-han-water.bin`.
pub struct SeoulWater {
    pub han: Banks,
    pub jangam: Banks,
    tidal: Banks,
    everline: OnceLock<RiverCover>,
}
static SHARED: OnceLock<Arc<SeoulWater>> = OnceLock::new();
impl SeoulWater {
    /// `loadHanWater`: read on first use, then shared by every line.
    pub fn load() -> Result<Arc<Self>, String> {
        if let Some(water) = SHARED.get() {
            return Ok(water.clone());
        }
        let water = Self::decode(&unzip("data/seoul-han-water.bin")?).map_err(|e| e.to_string())?;
        Ok(SHARED.get_or_init(|| Arc::new(water)).clone())
    }
    pub fn decode(json: &[u8]) -> Result<Self, serde_json::Error> {
        let data: WaterMap = serde_json::from_slice(json)?;
        Ok(Self { han: Banks::new(data.han), jangam: Banks::new(data.jangam), tidal: Banks::new(data.tidal), everline: OnceLock::new() })
    }
    pub fn han_shore(&self, x: f64, z: f64) -> f64 {
        self.han.shore(x, z)
    }
    pub fn han_water(&self, x: f64, z: f64) -> bool {
        self.han.wet(x, z)
    }
    pub fn tidal_shore(&self, x: f64, z: f64) -> f64 {
        if !(-35700. ..=-33450.).contains(&x) || !(1340. ..=3100.).contains(&z) {
            return f64::INFINITY;
        }
        self.tidal.shore(x, z)
    }
    pub fn tidal_grove(&self, x: f64, z: f64, radius: f64) -> bool {
        island(x, z) && self.tidal.shore(x, z) > radius + 8.
    }
    // Camera floor includes the small under-bank apron of the surface mesh.
    pub fn river_surface(&self, x: f64, z: f64) -> f64 {
        if self.han_shore(x, z) <= 14. {
            HAN_LEVEL
        } else if self.jangam.shore(x, z) <= 13. {
            stream_level(z)
        } else if let Some(s) = cheonggye(x, z).filter(|s| !WEB_LOOK && s.shore < 1.) {
            s.stage
        } else if self.tidal_shore(x, z) < 0. {
            0.
        } else {
            gyeongan(x, z).filter(|s| s.away < GYEONGAN_HALF + 10.).map_or(f64::NEG_INFINITY, |s| s.stage)
        }
    }
    /// The land cover along EverLine, with Gyeongancheon alone.
    pub fn everline(&self) -> &RiverCover {
        self.everline.get_or_init(|| gyeongan_cover(&Cover::open()))
    }
    pub fn river_cover(&self, tiles: &Cover) -> RiverCover {
        let mut out = RiverCover { cover: tiles.clone(), shore: tiles.clone() };
        self.han.paint(tiles, &mut out, 0., false);
        self.jangam.paint(tiles, &mut out, 14., false);
        self.tidal.paint(tiles, &mut out, 0., true);
        // WorldCover mistakes some riverside lawns for paddies. Prevent field
        // ridges across the steps and paths without disturbing the water mask.
        out.clear_land([7144., 3640., 8360., 4266.], 3, ttukseom_park);
        out.clear_land([4104., 1688., 5144., 2496.], 3, oksu_path);
        // The Iris Garden at Dobongsan is a park with its own walks and trees.
        for kind in [2, 3, 4] {
            out.clear_land([6056., -13848., 6296., -13544.], kind, in_iris_garden);
        }
        // The slanting north bank of Nodeulseom leaves isolated water pixels
        // beyond the 24 m scanline margin. Keep the mapped channel intact.
        out.clear_land([-2040., 5208., -1368., 5544.], 1, |x, z| !self.han_water(x, z));
        if !WEB_LOOK {
            cheonggye_cover(self, &mut out);
        }
        out
    }

    // Bring both banks to the same stage as the rendered surface, tapering
    // to the original 32 m terrain mesh outside the immediate channel.
    pub fn river_bed(&self, c: &Course, x: f64, z: f64, h: f64) -> f64 {
        if c.line.code == "Kk" {
            return gyeongan_bed(x, z, h);
        }
        if x < -33000. && c.line.code == "Ke" {
            // The 64 m DEM samples Yeongjong Bridge as intermittent land. Only
            // lower its mapped tidal channel. The eastern island crosses the deck.
            // Fade back into the existing mudflats at the edge of the OSM window.
            let edge = js::min_of([x + 35700., -33450. - x, z - 1340., 3100. - z]);
            if edge <= 0. {
                return h;
            }
            let d = self.tidal_shore(x, z);
            if d > 0. && island(x, z) {
                return js::max(h * smoothstep(0., 48., d), js::min(7., 0.085 * d));
            }
            if d >= 64. {
                return h;
            }
            let y = js::max(-4., 0.085 * d);
            return h + (y - h) * smoothstep(0., 96., edge) * (1. - smoothstep(20., 64., d));
        }
        // 웹판에는 청계천이 없다.
        let h = if WEB_LOOK { h } else { cheonggye_bed(x, z, h) };
        let mut d = self.han_shore(x, z);
        let mut stream = false;
        if x > 5800. && x < 9200. && z > -16450. && z < 2500. {
            // Both channels overlap at the confluence. The deeper one shapes the bed.
            let u = self.jangam.shore(x, z);
            if u < d {
                d = u;
                stream = true;
            }
        }
        if d >= 64. {
            return if stream { h } else { ttukseom_ground(x, z, h, d) };
        }
        let stage = if stream { stream_level(z) } else { HAN_LEVEL };
        let bed = stage + js::max(if stream { -2.2 } else { -12. }, 0.1 * (d - if stream { 6. } else { 0. }));
        let y = bed + (h - bed) * smoothstep(32., 64., d);
        if !stream && d > 8. { ttukseom_ground(x, z, y, d) } else { y }
    }
}

/// The water surface of the Han, or of the Jungnangcheon with `stream`, in
/// world coordinates.
pub fn seoul_water(water: &SeoulWater, stream: bool) -> Geometry {
    let channel = if stream { &water.jangam } else { &water.han };
    let points = |ring: &Vec<XY>| ring.iter().map(|[x, z]| v2(*x, -*z)).collect::<Vec<_>>();
    let shape = |rings: &Vec<Vec<XY>>| {
        let mut shape = Shape::from_points(&points(&rings[0]));
        shape.holes = rings[1..].iter().map(|r| Path::from_points(&points(r))).collect();
        shape
    };
    let shapes: Vec<_> = channel.surface.iter().map(shape).collect();
    let mut geometry = ShapeGeometries(&shapes, 12).rotate_x(-js::PI / 2.);
    for v in &mut geometry.vertices {
        let level = if stream { stream_level(v.position[2] as f64) } else { v.position[1] as f64 + HAN_LEVEL };
        v.position[1] = level as f32;
    }
    geometry.bound()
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check, course};

    fn changed(tiles: &Cover, raw: &Cover) -> Value {
        let differ = |k: &(i32, i32)| !std::ptr::eq(tiles.tile(*k).unwrap(), raw.tile(*k).unwrap());
        let mut keys: Vec<_> = raw.keys().filter(differ).map(|k| (format!("{},{}", k.0, k.1), k)).collect();
        keys.sort();
        let cells = |k| Value::Int(tiles.tile(k).unwrap().iter().map(|c| *c as i64).collect());
        Value::Object(keys.into_iter().map(|(name, k)| (name, cells(k))).collect())
    }
    #[test]
    fn same_as_web() {
        let water = SeoulWater::load().unwrap();
        check("scene/riverside", |case, input| match case.split(' ').next().unwrap() {
            "bed" => {
                let (c, points) = (course(input), input["points"].nums());
                let points = || points.chunks_exact(3).map(|p| (p[0], p[1], p[2]));
                Value::object([
                    ("bed", Value::F64(points().map(|(x, z, h)| water.river_bed(&c, x, z, h)).collect())),
                    ("surface", Value::F64(points().map(|(x, z, _)| water.river_surface(x, z)).collect())),
                    ("wet", points().map(|(x, z, _)| water.han_water(x, z)).collect::<Vec<_>>().into()),
                    ("grove", points().map(|(x, z, _)| water.tidal_grove(x, z, 3.)).collect::<Vec<_>>().into()),
                ])
            }
            "level" => {
                let c = course(input);
                c.track.water.iter().flatten().map(|[a, b]| water_level(&c, *a, *b)).collect::<Vec<_>>().into()
            }
            "water" => (&seoul_water(&water, input["stream"].bool())).into(),
            "cover" => {
                let raw = Cover::open();
                let out = water.river_cover(&raw);
                Value::object([("cover", changed(&out.cover, &raw)), ("shore", changed(&out.shore, &raw))])
            }
            _ => panic!("{case}"),
        });
    }
}

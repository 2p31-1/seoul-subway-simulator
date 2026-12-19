//! `src/scene/seoul-land.ts`: the terrain of the Seoul lines.
//!
//! It is made in steps, each read-only for the next, so that chunks can be
//! built on any thread: `Heights` is the elevation raster cut for rivers and
//! railways, the road grades are solved on that, and `Ground` is the surface
//! that is drawn, carved by the roads. What other modules know about a line
//! comes in through `Rails`.
use super::far_land::{Key, Raster};
pub use super::land::{Land, SideTrack, Surface};
use super::hanyang_seoul::{HILL_GRID, campus_offset, hill_level, on_hanyang_hill, refine_hanyang};
use super::land::{TerrainNodes, TunnelNode, Yards};
use super::oksu_bank::oksu_ground;
use super::riverside::{SeoulWater, water_level};
use super::road_network::RoadNetwork;
use crate::course::Course;
use crate::geom::{Extra, Geometry, PlaneGeometry, v3};
use crate::js::{self, through, upto};
use crate::lines::{mix, smoothstep};
use crate::seoul::cover::Cover;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

const SIZE: f64 = 4096.;

/// What the cuts need to know from the modules of the line.
pub struct Rails<'a> {
    /// `mountainSection(c, d)`.
    pub mountain: &'a (dyn Fn(f64) -> bool + Sync),
    /// `anyangX(z)`, the middle of the Anyangcheon at Guil.
    pub anyang_x: fn(f64) -> f64,
    /// Whether the line has the tracks of the Yongsan junction.
    pub yongsan: bool,
    /// Vertices already masked by `gyeongwon_cutting` and `seobinggo_road_cut`.
    pub nodes: TerrainNodes,
}

/// `water(x, z)` of SeoulLand.
pub fn is_water(cover: &Cover, anyang_x: fn(f64) -> f64, x: f64, z: f64) -> bool {
    (z - 7750.).abs() < 224. && (x - anyang_x(z)).abs() < 35. || cover.at(x, z) == 1
}

/// Elevations every 64 m, in the same local metres as the track. Only the
/// surface around the railway is lowered; the rail profile is untouched.
pub struct Heights {
    raster: Arc<Raster>,
    pub cut: HashMap<(i32, i32), f64>,
    /// Signed place in the tunnel section of the 32 m vertices near one.
    pub nodes: TerrainNodes,
}
impl Heights {
    fn raw(&self, i: i32, j: i32) -> f64 {
        let (x, z, u, v) = (i >> 6, j >> 6, i & 63, j & 63);
        let at = |x: i32, z: i32, u: i32, v: i32| Some(self.raster.get(&(x, z))?[(v * 65 + u) as usize]);
        // The last row and column are shared with neighbouring DEM tiles.
        // Only fall back to them when a neighbouring tile is absent.
        at(x, z, u, v)
            .or_else(|| if u == 0 { at(x - 1, z, 64, v) } else { None })
            .or_else(|| if v == 0 { at(x, z - 1, u, 64) } else { None })
            .or_else(|| if u == 0 && v == 0 { at(x - 1, z - 1, 64, 64) } else { None })
            .unwrap_or(0.)
    }
    fn level(&self, i: i32, j: i32) -> f64 {
        self.cut.get(&(i, j)).copied().unwrap_or_else(|| self.raw(i, j))
    }
    pub fn road_base(&self, x: f64, z: f64) -> f64 {
        let (i, j) = ((x / 64.).floor(), (z / 64.).floor());
        let (u, v) = (x / 64. - i, z / 64. - j);
        let (i, j) = (i as i32, j as i32);
        mix(
            mix(self.level(i, j), self.level(i + 1, j), u),
            mix(self.level(i, j + 1), self.level(i + 1, j + 1), u),
            v,
        )
    }

    /// `shapeTerrain`.
    pub fn new(c: &Course, raster: &Arc<Raster>, cover: &Cover, rails: Rails) -> Self {
        let mut out = Self { raster: raster.clone(), cut: HashMap::new(), nodes: rails.nodes };
        let water = |x: f64, z: f64| is_water(cover, rails.anyang_x, x, z);
        out.cut_rivers(c, &water);
        out.cut_railway(c, rails.mountain);
        out.level_yeongdeungpo(c);
        // The local DEM includes the bridge deck and surrounding ramps.
        // Lower the bed under the narrow Anyangcheon channel at Guil only.
        if &*c.line.code == "K1" {
            for i in -151..=-148 {
                for j in 116..=127 {
                    let z = j as f64 * 64.;
                    let x = i as f64 * 64. - (rails.anyang_x)(z);
                    let edge = js::max(smoothstep(57., 114., x.abs()), smoothstep(212., 316., (z - 7750.).abs()));
                    if edge < 1. {
                        out.cut.insert((i, j), js::min(out.level(i, j), 7.5 + edge * 8.));
                    }
                }
            }
        }
        if rails.yongsan {
            // Keep the ground below the Gyeongui overpass at the Line 1 crossing.
            for i in -14..=-10 {
                for j in 53..=59 {
                    out.cut.insert((i, j), js::min(22.35, out.level(i, j)));
                }
            }
        }
        out
    }
    // The 64 m elevation raster records the water surface (or the
    // bridge deck) at different heights along the same reach. Submerge
    // only water-classified cells inside a rendered river rectangle.
    // WorldCover classifies the wide road deck over Cheongdam as built-up
    // land. Look beyond both edges of the deck to recover the channel, but
    // keep the Ttukseom park under the northern approach above the water.
    fn cut_rivers(&mut self, c: &Course, water: &dyn Fn(f64, f64) -> bool) {
        let cheongdam = &*c.line.code == "K7";
        for &[a, z] in c.track.water.iter().flatten() {
            let p = c.frame((a + z) / 2.);
            let bottom = water_level(c, a, z) - 1.15;
            let length = (z - a) / 2. + 500.;
            let range = (js::hypot(&[1770., length]) / 64.).ceil() as i32;
            let (i, j) = (js::round(p.x / 64.) as i32, js::round(p.z / 64.) as i32);
            for u in i - range..=i + range {
                for v in j - range..=j + range {
                    let (x, y) = (u as f64 * 64., v as f64 * 64.);
                    let (dx, dz) = (x - p.x, y - p.z);
                    if (dx * p.dx + dz * p.dz).abs() > length || (dx * p.dz - dz * p.dx).abs() > 1760. {
                        continue;
                    }
                    let across = |r: f64| water(x - r * p.dz, y + r * p.dx) && water(x + r * p.dz, y - r * p.dx);
                    if water(x, y) || across(32.) || cheongdam && across(64.) {
                        self.cut.insert((u, v), js::min(self.raw(u, v), bottom));
                    }
                }
            }
        }
    }
    fn cut_railway(&mut self, c: &Course, mountain: &dyn Fn(f64) -> bool) {
        let code = &*c.line.code;
        let (cheongdam, central) = (code == "K7", code == "Kc");
        let stop = |code: &str| c.stations.iter().find(|s| s.stop.code == code).filter(|_| central).map(|s| s.d);
        let yongsan = c.stations.iter().find(|s| s.stop.name == "용산").map(|s| s.d);
        let (hannam, wangsimni) = (stop("K113"), stop("K116"));
        let portals: Vec<f64> = c.track.zones.windows(2).filter(|z| z[0][1] != z[1][1]).map(|z| z[1][0]).collect();
        let near_portal = |d: f64, reach: f64| portals.iter().any(|p| (p - d).abs() < reach);
        let mut yard_range: HashMap<(i32, i32), f64> = HashMap::new();
        for d in upto(-128., c.length + 128., 24.) {
            // A DEM triangle crossing the track behind a tunnel mouth can
            // hide the rails. Continue the terrain cut through the visible
            // portal throat, until the tunnel itself occludes the surface.
            if c.closed_circuit() && (d < 0. || d > c.length) {
                continue;
            }
            let tunnel = c.tunnel(d);
            // Testing just two points misses short stretches of daylight
            // between adjoining cuts, for example south of Gimyujeong.
            if tunnel && !near_portal(d, 480.) {
                continue;
            }
            // The campus paths climb over the Wangsimni tunnel. Cutting the
            // whole hill to rail elevation leaves its roof exposed from above.
            if tunnel && (mountain(d) || c.closed_circuit() && c.nearest(d).stop.code == "209") {
                self.tunnel_clearance(c, d);
                if !near_portal(d, 24.) {
                    continue;
                }
            }
            let p = c.frame(d);
            // Upstream of the city the viaduct approaches cross fields and roads.
            // Only the classified channel above should be cut to the waterline.
            let upstream = cheongdam || ["Kc", "Ke", "Kf"].iter().any(|k| code.starts_with(k));
            let river = !upstream && c.track.water.iter().flatten().any(|[a, b]| a - 42. < d && d < b + 42.);
            let (i, j) = (js::round(p.x / 64.) as i32, js::round(p.z / 64.) as i32);
            let first = c.before(d);
            let plain = code.starts_with("K1")
                && (first.stop.name == "연천" || c.stations[first.index + 1].stop.name == "연천");
            // From the Baekbin approach to Hannam the transverse roads and the
            // station yards sit on the ground. Keep the adjacent DEM triangles
            // close to the ballast, preserving river banks beyond the railway.
            let from = |at: f64| (d - at) * c.dir;
            let gyeongwon = hannam.zip(yongsan).is_some_and(|(h, y)| from(y) >= 460. && from(h) < 150.)
                || wangsimni.is_some_and(|w| from(w) >= -155. && from(w) < 234.);
            let yard = code.starts_with("K1") && yongsan.is_some_and(|y| from(y) > -740. && from(y) < 510.);
            let target = if river {
                5.
            } else if plain {
                p.y - 2.1
            } else {
                js::min(p.y - 2., c.surface_level(d) - 0.6)
            };
            for u in i - 2..=i + 2 {
                for v in j - 2..=j + 2 {
                    let r = js::hypot(&[p.x - u as f64 * 64., p.z - v as f64 * 64.]);
                    if r > 130. {
                        continue;
                    }
                    let (k, raw) = ((u, v), self.raw(u, v));
                    let closest = r < yard_range.get(&k).copied().unwrap_or(f64::INFINITY);
                    if gyeongwon && r < 112. {
                        if closest {
                            let level = p.y - 0.78;
                            self.cut.insert(k, mix(level, js::min(level, raw), smoothstep(55., 112., r)));
                            yard_range.insert(k, r);
                        }
                    } else if yard {
                        // Adjacent track samples share terrain vertices. The closest
                        // sample controls the flat yard, including at oblique crossings.
                        if closest {
                            let level = p.y - 0.85;
                            self.cut.insert(k, mix(level, js::min(level, raw), smoothstep(65., 130., r)));
                            yard_range.insert(k, r);
                        }
                    } else if !yard_range.contains_key(&k) {
                        let slope = smoothstep(if tunnel { 95. } else { 66. }, 130., r);
                        let old = self.cut.get(&k).copied().unwrap_or(f64::INFINITY);
                        self.cut.insert(k, js::min_of([raw, mix(target, raw, slope), old]));
                    }
                }
            }
        }
    }
    // The station building in the DEM spans the entire rail fan. Level
    // the underlying ground across both sides, including the shuttle stub.
    fn level_yeongdeungpo(&mut self, c: &Course) {
        let Some(st) = c.stations.iter().find(|s| s.stop.code == "139").filter(|_| c.line.code.starts_with("K1")) else {
            return;
        };
        let base = c.frame(st.d).y - 0.7;
        for i in -106..=-89 {
            for j in 81..=94 {
                let (u, v) = (i as f64 * 64. + 6249.294, j as f64 * 64. - 5577.896);
                let (t, q) = (-0.89299 * u + 0.45008 * v, -0.45008 * u - 0.89299 * v);
                let r = (q + 31. + js::max(0., -t - 216.) * 0.33).abs();
                let edge = js::max(smoothstep(410., 503., t.abs()), smoothstep(130., 190., r));
                if edge < 1. {
                    self.cut.insert((i, j), mix(base, self.level(i, j), edge));
                }
            }
        }
    }
    // Keep the hill intact beyond the mouth. Only mask fragments that
    // intrude into the tunnel, for both textured and plain ground materials.
    // Signed offsets interpolate over the same triangles as the surface.
    fn tunnel_clearance(&mut self, c: &Course, d: f64) {
        let p = c.frame(d);
        let (i, j) = (js::round(p.x / 32.) as i32, js::round(p.z / 32.) as i32);
        for u in i - 2..=i + 2 {
            for v in j - 2..=j + 2 {
                let (dx, dz) = (u as f64 * 32. - p.x, v as f64 * 32. - p.z);
                let range = dx * dx + dz * dz;
                if range > 64. * 64. || self.nodes.get(&(u, v)).is_some_and(|n| range >= n.range) {
                    continue;
                }
                let x = (dz * p.dx - dx * p.dz) * c.layout_sign(d) - 1.93;
                let s = d + dx * p.dx + dz * p.dz;
                let inside = if c.tunnel(s) { 1. } else { -1. };
                self.nodes.insert((u, v), TunnelNode { range, x, y: c.frame(s).y, inside });
            }
        }
    }
}

/// `RoadGrade::cut`: the surface at a 32 m vertex, lowered under the roads.
pub type Carve = dyn Fn(f64, f64, f64) -> f64 + Send + Sync;
/// Vertices of a 1024 m square.
type Block = Box<[OnceLock<f64>; 1024]>;

/// The drawn surface. The road profile is solved against the original
/// railway cut; the excavated 32 m mesh is sampled once per vertex,
/// including shared tile edges.
pub struct Ground {
    course: Arc<Course>,
    heights: Arc<Heights>,
    water: Arc<SeoulWater>,
    carve: Arc<Carve>,
    /// For every tile of the raster and one around it.
    blocks: HashMap<(i32, i32), OnceLock<Block>>,
}
impl Ground {
    pub fn new(course: &Arc<Course>, heights: &Arc<Heights>, water: &Arc<SeoulWater>, carve: Arc<Carve>) -> Self {
        let around = |&(i, j): &Key| (i * 4 - 1..=i * 4 + 4).flat_map(move |u| (j * 4 - 1..=j * 4 + 4).map(move |v| (u, v)));
        let blocks = heights.raster.keys().flat_map(around).map(|k| (k, OnceLock::new())).collect();
        Self { course: course.clone(), heights: heights.clone(), water: water.clone(), carve, blocks }
    }
    fn node(&self, i: i32, j: i32) -> f64 {
        let sample = || {
            let (x, z) = (i as f64 * 32., j as f64 * 32.);
            let bed = self.water.river_bed(&self.course, x, z, self.heights.road_base(x, z));
            (self.carve)(x, z, oksu_ground(&self.course, x, z, bed))
        };
        let Some(block) = self.blocks.get(&(i >> 5, j >> 5)) else { return sample() };
        let block = block.get_or_init(|| Box::new([const { OnceLock::new() }; 1024]));
        *block[((j & 31) << 5 | i & 31) as usize].get_or_init(sample)
    }
    fn coarse(&self, x: f64, z: f64) -> f64 {
        let (i, j) = ((x / 32.).floor(), (z / 32.).floor());
        let (u, v) = (x / 32. - i, z / 32. - j);
        let (i, j) = (i as i32, j as i32);
        if u == 0. && v == 0. {
            return self.node(i, j);
        }
        // PlaneGeometry splits each cell on the (i+1,j)–(i,j+1) diagonal.
        let (right, bottom) = (self.node(i + 1, j), self.node(i, j + 1));
        if u + v <= 1. {
            (1. - u - v) * self.node(i, j) + u * right + v * bottom
        } else {
            (u + v - 1.) * self.node(i + 1, j + 1) + (1. - v) * right + (1. - u) * bottom
        }
    }
    /// The textured terrain of one tile, about its middle.
    pub fn mesh(&self, (i, j): Key) -> Geometry {
        let mut geometry = PlaneGeometry(&[SIZE, SIZE, 128., 128.]).rotate_x(-js::PI / 2.);
        let campus = self.course.closed_circuit();
        if campus && (i, j) == (1, 0) {
            geometry = refine_hanyang(geometry);
        }
        let (ox, oz) = ((i as f64 + 0.5) * SIZE, (j as f64 + 0.5) * SIZE);
        let mut frames = Vec::with_capacity(geometry.vertices.len() * 3);
        for vertex in &mut geometry.vertices {
            let p = vertex.p();
            let (x, z) = (ox + p.x, oz + p.z);
            vertex.set_p(v3(p.x, self.ground(x, z), p.z));
            let whole = x % 32. == 0. && z % 32. == 0.;
            let node = || self.heights.nodes.get(&((x / 32.) as i32, (z / 32.) as i32));
            let frame = if campus && on_hanyang_hill(x, z) && z > 954. && z < 1248. {
                // Mask the buried part of both platforms, leaving the roof garden.
                let span = if z < 1034. { 6.4 } else { 10.3 };
                [campus_offset(x, z) * 6.4 / span, 22.48, 1.]
            } else if let Some(q) = whole.then(node).flatten() {
                [q.x, q.y, q.inside]
            } else {
                [0., 0., -10.]
            };
            frames.extend(frame.map(|v| v as f32));
        }
        geometry.extra.push(Extra::f32("tunnelFrame", 3, frames));
        geometry.compute_vertex_normals().bound()
    }
}
impl Surface for Ground {
    fn ground(&self, x: f64, z: f64) -> f64 {
        if !self.course.closed_circuit() || !on_hanyang_hill(x, z) {
            return self.coarse(x, z);
        }
        let (a, b) = ((x / HILL_GRID).floor() * HILL_GRID, (z / HILL_GRID).floor() * HILL_GRID);
        let (u, v) = ((x - a) / HILL_GRID, (z - b) / HILL_GRID);
        let node = |x: f64, z: f64| hill_level(x, z, self.coarse(x, z));
        if u == 0. && v == 0. {
            return node(a, b);
        }
        let (right, bottom) = (node(a + HILL_GRID, b), node(a, b + HILL_GRID));
        if u + v <= 1. {
            (1. - u - v) * node(a, b) + u * right + v * bottom
        } else {
            (u + v - 1.) * node(a + HILL_GRID, b + HILL_GRID) + (1. - v) * right + (1. - u) * bottom
        }
    }
}

/// The 250 m cells around a point.
fn cells(x: f64, z: f64, reach: f64) -> impl Iterator<Item = (i32, i32)> {
    let range = move |q: f64| ((q - reach) / 250.).floor() as i32..=((q + reach) / 250.).floor() as i32;
    range(x).flat_map(move |i| range(z).map(move |j| (i, j)))
}
/// `railPierClear`: keep support columns out of the roads, and of the
/// service tracks in the yard overlay.
pub fn rail_pier_clear(roads: &RoadNetwork, yards: &Yards, x: f64, z: f64, radius: f64, ignore_paths: bool) -> bool {
    let clear = |[a, b, u, v]: [f64; 4], w: f64| {
        let (dx, dz) = (u - a, v - b);
        let t = ((x - a) * dx + (z - b) * dz) / js::or(dx * dx + dz * dz, 1.);
        let t = js::max(0., js::min(1., t));
        let (p, q, r) = (x - a - dx * t, z - b - dz * t, w * 0.5 + radius);
        p * p + q * q >= r * r
    };
    cells(x, z, radius + 50.).all(|cell| {
        roads.cell(cell).map(|id| &roads[id]).all(|r| {
            ignore_paths && r.forward == 0. && r.is_campus() || clear([r.x, r.z, r.u, r.v], r.width)
        }) && yards.get(&cell).is_none_or(|rows| rows.iter().all(|row| clear(*row, 4.)))
    })
}
/// `plantingClear`. The road renderer indexes only resident tiles. Check
/// the source segments here so even distant crowns and the first tile
/// loaded obey the same mask. roads.py splits at 48 m, with a maximum 34 m
/// carriageway.
pub fn planting_clear(
    water: impl Fn(f64, f64) -> bool, roads: &RoadNetwork, yards: &Yards, x: f64, z: f64, width: f64,
) -> bool {
    // Includes the maximum random stretch and bend in the foliage atlas.
    let radius = 0.63 * width;
    let cells = |q: f64| through(((q - radius) / 16.).floor(), ((q + radius) / 16.).floor(), 1.);
    !cells(x).any(|i| cells(z).any(|j| water(i * 16. + 8., j * 16. + 8.)))
        && rail_pier_clear(roads, yards, x, z, radius + 0.4, false)
}
/// `onTrack`, but for `gyeongwonBuilding`: whether a footprint touches a
/// side track.
pub fn on_track(yards: &Yards, x: f64, z: f64, w: f64, l: f64, angle: f64) -> bool {
    let (cs, sn) = (js::cos(angle), js::sin(angle));
    cells(x, z, (w + l) * 0.5 + 14.).filter_map(|cell| yards.get(&cell)).flat_map(|rows| rows.iter()).any(|[a, b, u, v]| {
        let (dx, dz) = ((a + u) / 2. - x, (b + v) / 2. - z);
        (dx * cs + dz * sn).abs() < w / 2. + 1.7 && (dz * cs - dx * sn).abs() < l / 2. + 1.7
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check, course};
    use crate::seoul::{city::unzip, cover::tile_key};

    #[test]
    fn same_as_web() {
        let water = SeoulWater::load().unwrap();
        let raster: HashMap<String, Box<[f64]>> =
            serde_json::from_slice(&unzip("data/seoul-dem.bin").unwrap()).unwrap();
        let raster: Raster = raster.into_iter().map(|(k, v)| (tile_key(&k).unwrap(), v)).collect();
        let raster = Arc::new(raster);
        let yards: HashMap<String, Box<[[f64; 4]]>> =
            serde_json::from_slice(&unzip("data/seoul-yards.bin").unwrap()).unwrap();
        let yards: Yards = yards.into_iter().map(|(k, v)| (tile_key(&k).unwrap(), v)).collect();
        let cover = water.river_cover(&Cover::decode(&unzip("data/seoul-cover.bin").unwrap()).unwrap()).cover;
        // `anyangX` of guil.ts, which is not part of this branch yet.
        let anyang_x = |z: f64| -9579. + js::max(0., 7540. - z) * 0.36 + js::max(0., z - 7750.) * 0.23;
        check("scene/seoul-land", |_, input| {
            let c = course(input);
            let mountain = input["mountain"].nums();
            let node = |row: &[f64]| {
                let key = (row[0] as i32, row[1] as i32);
                (key, TunnelNode { range: row[2], x: row[3], y: row[4], inside: row[5] })
            };
            let heights = Heights::new(&c, &raster, &cover, Rails {
                mountain: &|d| mountain.contains(&d),
                anyang_x,
                yongsan: input["yongsan"].bool(),
                nodes: input["nodes"].nums().chunks_exact(6).map(node).collect(),
            });
            let mut cut: Vec<_> = heights.cut.iter().map(|(k, h)| [k.0 as f64, k.1 as f64, *h]).collect();
            let order = |a: &[f64], b: &[f64]| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1]));
            cut.sort_by(|a, b| order(a, b));
            let nodes = heights.nodes.iter();
            let mut nodes: Vec<_> =
                nodes.map(|(k, n)| [k.0 as f64, k.1 as f64, n.range, n.x, n.y, n.inside]).collect();
            nodes.sort_by(|a, b| order(a, b));
            // The case file carves the same made-up hollows.
            let carve = |x: f64, z: f64, base: f64| js::min(base, 30. + (x * 3. + z * 5.) % 41.);
            let ground = Ground::new(&c, &Arc::new(heights), &water, Arc::new(carve));
            let points = input["points"].nums();
            let points = || points.chunks_exact(2).map(|p| (p[0], p[1]));
            let tiles = input["tiles"].nums();
            let tiles: Vec<Geometry> = std::thread::scope(|s| {
                let jobs: Vec<_> =
                    tiles.chunks_exact(2).map(|k| s.spawn(|| ground.mesh((k[0] as i32, k[1] as i32)))).collect();
                jobs.into_iter().map(|j| j.join().unwrap()).collect()
            });
            Value::object([
                ("cut", Value::F64(cut.concat())),
                ("nodes", Value::F64(nodes.concat())),
                ("base", Value::F64(points().map(|(x, z)| ground.heights.road_base(x, z)).collect())),
                ("ground", Value::F64(points().map(|(x, z)| ground.ground(x, z)).collect())),
                ("water", points().map(|(x, z)| is_water(&cover, anyang_x, x, z)).collect::<Vec<_>>().into()),
                ("onTrack", points().map(|(x, z)| on_track(&yards, x, z, 12., 30., x)).collect::<Vec<_>>().into()),
                ("clear", {
                    let wet = |x: f64, z: f64| is_water(&cover, anyang_x, x, z);
                    let none = RoadNetwork::default();
                    points().map(|(x, z)| planting_clear(wet, &none, &yards, x, z, 6.)).collect::<Vec<_>>().into()
                }),
                ("tiles", tiles.iter().map(Value::from).collect::<Vec<_>>().into()),
            ])
        });
    }
}

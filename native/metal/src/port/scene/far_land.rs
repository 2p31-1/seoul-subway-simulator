//! `src/scene/far-land.ts`: a low-detail ground for clear-weather views,
//! in whole 4096 m tiles that the textured terrain replaces near the train.
use super::land::Surface;
use super::riverside::SeoulWater;
use crate::course::Course;
use crate::geom::{Geometry, Has, Vertex};
use crate::seoul::cover::Cover;
use std::collections::HashMap;

pub type Key = (i32, i32);
/// Heights of the 4096 m tiles, 65 × 65 samples of 64 m.
pub type Raster = HashMap<Key, Box<[f64]>>;
/// 33 × 33 samples of 128 m, including the shared east and south edges.
/// The upper three bits are the land cover. The apron contains only tiles
/// that were absent from the detailed route grid.
pub type Hills = HashMap<Key, Box<[u16]>>;
const SIZE: f64 = 4096.;
const RADIUS: f64 = 12400.;

pub fn decode_hills(bytes: &[u8]) -> Result<Hills, String> {
    let stride = 4 + 33 * 33 * 2;
    if bytes.is_empty() || bytes.len() % stride != 0 {
        return Err("Invalid Seoul hills grid".into());
    }
    let tile = |tile: &[u8]| {
        let key = |i: usize| i16::from_le_bytes([tile[i], tile[i + 1]]) as i32;
        let samples = tile[4..].chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]]));
        ((key(0), key(2)), samples.collect())
    };
    Ok(bytes.chunks_exact(stride).map(tile).collect())
}

// Linear colours from the median of Seoul's Sentinel-2 texels for each
// WorldCover class, with the same exposure as the near satellite material.
const COLOURS: [[f64; 3]; 5] =
    [[0.148, 0.145, 0.101], [0.015, 0.034, 0.040], [0.009, 0.022, 0.008], [0.041, 0.061, 0.024], [0.062, 0.081, 0.036]];

/// What the tiles are made from. Tiles do not depend on each other, so
/// they can be built on any thread.
pub struct FarLand<'a, G: Surface + ?Sized> {
    pub course: &'a Course,
    pub ground: &'a G,
    pub raster: &'a Raster,
    pub cover: &'a Cover,
    pub hills: &'a Hills,
    pub water: &'a SeoulWater,
}
impl<G: Surface + ?Sized> FarLand<'_, G> {
    /// The tiles around a point, except those shown by the near terrain.
    pub fn wanted(&self, x: f64, z: f64, near: impl Fn(Key) -> bool) -> Vec<Key> {
        let cells = |q: f64| ((q - RADIUS) / SIZE).floor() as i32..=((q + RADIUS) / SIZE).floor() as i32;
        let gap = |i: i32, q: f64| (((i as f64 + 0.5) * SIZE - q).abs() - SIZE / 2.).max(0.);
        cells(x)
            .flat_map(|i| cells(z).map(move |j| (i, j)))
            .filter(|key| !near(*key) && (self.raster.contains_key(key) || self.hills.contains_key(key)))
            .filter(|&(i, j)| gap(i, x) * gap(i, x) + gap(j, z) * gap(j, z) <= RADIUS * RADIUS)
            .collect()
    }
    /// A tile in its own coordinates; its origin is at `key * 4096` metres.
    pub fn tile(&self, key: Key) -> Geometry {
        let (ox, oz) = (key.0 as f64 * SIZE, key.1 as f64 * SIZE);
        let tidal =
            self.course.line.code == "Ke" && ox < -33450. && ox + SIZE > -35700. && oz < 3100. && oz + SIZE > 1340.;
        let bank = tidal || ox < 18500. && ox + SIZE > -16500. && oz < 7500. && oz + SIZE > -7000.;
        let detail = self.raster.get(&key);
        let near = |di: i32, dj: i32| self.raster.contains_key(&(key.0 + di, key.1 + dj));
        let mut tile = Tile {
            data: self,
            key,
            origin: (ox, oz),
            detail,
            coarse: self.hills.get(&key).map_or(&[], |h| &h[..]),
            near: [near(-1, 0), near(1, 0), near(0, -1), near(0, 1)],
            bank,
            mesh: Geometry { has: Has { color: true, ..Has::default() }, ..Geometry::default() },
            seen: vec![0; 129 * 129],
        };
        // Keep the real 32 m edges of the detailed tiles and the mapped banks.
        // Cells between these and the 128 m interior fan out only on the
        // adjoining side. The two meshes then share every edge vertex.
        let mut fine = [Detail::Plain; 32 * 32];
        if bank {
            for (n, cell) in fine.iter_mut().enumerate() {
                let (x, z) = (ox + (n % 32) as f64 * 128. + 64., oz + (n / 32) as f64 * 128. + 64.);
                let d = if tidal { self.water.tidal_shore(x, z) } else { self.water.han_shore(x, z) };
                // Only the Han has a continuous distant water mesh. Keep the rendered
                // tidal bed beyond the detailed airport bridge scene.
                if !tidal && d < -128. {
                    *cell = Detail::Water;
                } else if d <= 128. {
                    *cell = Detail::Fine;
                }
            }
        }
        for (a, cell) in fine.iter().enumerate() {
            let (u, v) = (a % 32 * 4, a / 32 * 4);
            match cell {
                Detail::Water => {} // safely inside the separate water mesh
                Detail::Fine => {
                    for s in 0..4 {
                        for t in 0..4 {
                            tile.quad(u + s, v + t, 1);
                        }
                    }
                }
                Detail::Plain => {
                    let is_fine = |at: usize| fine[at] == Detail::Fine;
                    let left = u == 0 || is_fine(a - 1);
                    let down = v == 124 || is_fine(a + 32);
                    let right = u == 124 || is_fine(a + 1);
                    let up = v == 0 || is_fine(a - 32);
                    if !(left || down || right || up) {
                        tile.quad(u, v, 4);
                        continue;
                    }
                    let centre = tile.point(u + 2, v + 2);
                    tile.side(centre, left, |m| (u, v + m));
                    tile.side(centre, down, |m| (u + m, v + 4));
                    tile.side(centre, right, |m| (u + 4, v + 4 - m));
                    tile.side(centre, up, |m| (u + 4 - m, v));
                }
            }
        }
        tile.mesh.compute_vertex_normals().bound()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Detail {
    Plain,
    Fine,
    Water,
}
struct Tile<'a, G: Surface + ?Sized> {
    data: &'a FarLand<'a, G>,
    key: Key,
    origin: (f64, f64),
    detail: Option<&'a Box<[f64]>>,
    coarse: &'a [u16],
    /// Neighbours in the detailed grid: west, east, north and south.
    near: [bool; 4],
    bank: bool,
    mesh: Geometry,
    /// One more than the index of the vertex at a 32 m node.
    seen: Vec<u16>,
}
impl<G: Surface + ?Sized> Tile<'_, G> {
    fn point(&mut self, u: usize, v: usize) -> u32 {
        let index = v * 129 + u;
        if self.seen[index] == 0 {
            let (h, color) = self.sample(u, v);
            let position = [u as f32 * 32., h as f32, v as f32 * 32.];
            self.mesh.vertices.push(Vertex { position, color, ..Vertex::default() });
            self.seen[index] = self.mesh.vertices.len() as u16;
        }
        self.seen[index] as u32 - 1
    }
    fn sample(&self, u: usize, v: usize) -> (f64, [f32; 3]) {
        let data = self.data;
        let (x, z) = (self.origin.0 + u as f64 * 32., self.origin.1 + v as f64 * 32.);
        let border = u == 0 || v == 0 || u == 128 || v == 128;
        let [west, east, north, south] = self.near;
        let shared = border
            && (self.detail.is_some() || u == 0 && west || v == 0 && north || u == 128 && east || v == 128 && south);
        // All detailed samples between 128 m nodes are on an edge or on a bank.
        let surface = shared || self.detail.is_some() && (u & 1 != 0 || v & 1 != 0);
        let h = if surface {
            data.ground.ground(x, z)
        } else {
            let h = match self.detail {
                Some(detail) => detail[(v >> 1) * 65 + (u >> 1)],
                None => {
                    let (col, row) = ((u >> 2).min(31), (v >> 2).min(31));
                    let at = |i: usize| (self.coarse[row * 33 + col + i] & 8191) as f64;
                    let (f, g) = (u as f64 / 4. - col as f64, v as f64 / 4. - row as f64);
                    let top = (1. - f) * at(0) + f * at(1);
                    let bottom = (1. - f) * at(33) + f * at(34);
                    top * (1. - g) + bottom * g - 1024.
                }
            };
            if self.bank { data.water.river_bed(data.course, x, z, h) } else { h }
        };
        // The eastern or southern neighbour owns the colour on a shared edge,
        // even when one of the two meshes uses the lower-resolution grid.
        let owner = (self.key.0 + (u >> 7) as i32, self.key.1 + (v >> 7) as i32);
        let coarse = |hills: &[u16], u: usize, v: usize| (hills[(v >> 2) * 33 + (u >> 2)] >> 13) as usize;
        let beyond = || {
            let (a, b) = (u & 127, v & 127);
            let exact = data.cover.tile(owner).map(|classes| classes[b * 512 + a * 2] as usize);
            exact.or_else(|| data.hills.get(&owner).map(|hills| coarse(hills, a, b)))
        };
        let own = || match self.detail {
            Some(_) => {
                data.cover.tile(self.key).map_or(0, |classes| classes[(v * 2).min(255) * 256 + (u * 2).min(255)] as usize)
            }
            None => coarse(self.coarse, u, v),
        };
        let class = (owner != self.key).then(beyond).flatten().unwrap_or_else(own);
        let noise = (x as i32).wrapping_mul(15731) ^ (z as i32).wrapping_mul(789221);
        let shade = 0.82 + 0.36 * (noise as u32 >> 10 & 255) as f64 / 255.;
        (h, COLOURS.get(class).unwrap_or(&COLOURS[0]).map(|c| (c * shade) as f32))
    }
    fn quad(&mut self, u: usize, v: usize, step: usize) {
        let (a, b) = (self.point(u, v), self.point(u + step, v));
        let (c, d) = (self.point(u, v + step), self.point(u + step, v + step));
        self.mesh.indices.extend([a, c, b, c, d, b]);
    }
    /// The fan between the centre of a cell and one side, `at` metres / 32.
    fn side(&mut self, centre: u32, split: bool, at: impl Fn(usize) -> (usize, usize)) {
        let step = if split { 1 } else { 4 };
        for m in (0..4).step_by(step) {
            let (p, q) = (at(m), at(m + step));
            let (p, q) = (self.point(p.0, p.1), self.point(q.0, q.1));
            self.mesh.indices.extend([centre, p, q]);
        }
    }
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
        let raster = raster.into_iter().map(|(k, v)| (tile_key(&k).unwrap(), v)).collect();
        let hills = decode_hills(&unzip("data/seoul-hills.bin").unwrap()).unwrap();
        let cover = water.river_cover(&Cover::decode(&unzip("data/seoul-cover.bin").unwrap()).unwrap()).cover;
        // The case file has the same made-up ground.
        let ground = |x: f64, z: f64| x * 0.013 - z * 0.007 + ((x * 7. + z * 3.) % 97.) * 0.21;
        check("scene/far-land", |_, input| {
            let course = course(input);
            let far = FarLand {
                course: &course,
                ground: &ground,
                raster: &raster,
                cover: &cover,
                hills: &hills,
                water: &water,
            };
            let keys = far.wanted(input["x"].num(), input["z"].num(), |k| (k.0 + k.1) % 5 == 0);
            // On other threads than the one that read the data.
            let tiles: Vec<_> = std::thread::scope(|s| {
                let parts: Vec<_> = keys.iter().map(|key| s.spawn(|| far.tile(*key))).collect();
                parts.into_iter().map(|p| p.join().unwrap()).collect()
            });
            let tile = |(k, g): (&Key, &Geometry)| {
                Value::object([("tile", format!("{},{}", k.0, k.1).into()), ("geometry", g.into())])
            };
            keys.iter().zip(&tiles).map(tile).collect::<Vec<_>>().into()
        });
    }
}

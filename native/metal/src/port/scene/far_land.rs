//! src/scene/far-land.ts
use super::land::Land;
use super::materials::LightMode;
use super::riverside::{han_shore, river_bed, tidal_shore};
use super::seoul_landmarks::SKYLINE_FOG;
use crate::course::Course;
use crate::js::{self, Map, Set};
use crate::seoul::city::unzip;
use crate::seoul::cover::Cover;
use crate::three::{self as T, BufferGeometry, Float32BufferAttribute, Material, Object3D, Uniform};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

type Key = (i32, i32);
pub type Hills = Map<Key, Vec<u16>>;
/// Heights of the 4096 m tiles, 65 × 65 samples of 64 m.
pub type Raster = HashMap<Key, Vec<f64>>;
const SIZE: f64 = 4096.;
const RADIUS: f64 = 12400.;

// 33 x 33 samples, including the shared east and south edges. The apron
// contains only tiles that were absent from the detailed route grid.
pub fn decode_hills(bytes: &[u8]) -> Result<Hills, String> {
    let mut hills = Hills::new();
    let stride = 4 + 33 * 33 * 2;
    if bytes.is_empty() || bytes.len() % stride != 0 {
        return Err("Invalid Seoul hills grid".into());
    }
    for tile in bytes.chunks_exact(stride) {
        let key = |i: usize| i16::from_le_bytes([tile[i], tile[i + 1]]) as i32;
        hills.set((key(0), key(2)), tile[4..].chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect());
    }
    Ok(hills)
}

// Linear colours from the median of Seoul's Sentinel-2 texels for each
// WorldCover class, with the same exposure as the near satellite material.
const COLOURS: [[f64; 3]; 5] =
    [[0.148, 0.145, 0.101], [0.015, 0.034, 0.040], [0.009, 0.022, 0.008], [0.041, 0.061, 0.024], [0.062, 0.081, 0.036]];

struct Tile<'a> {
    course: &'a Course,
    land: &'a dyn Land,
    cover: &'a Cover,
    hills: &'a Hills,
    key: Key,
    ox: f64,
    oz: f64,
    detail: Option<&'a Vec<f64>>,
    /// Neighbours in the detailed grid: west, east, north and south.
    near: [bool; 4],
    bank: bool,
    vertices: Vec<f64>,
    colours: Vec<f64>,
    triangles: Vec<usize>,
    indices: Vec<u16>,
}
impl Tile<'_> {
    fn point(&mut self, u: usize, v: usize) -> usize {
        let index = v * 129 + u;
        if self.indices[index] != 0 {
            return self.indices[index] as usize - 1;
        }
        let (x, z) = (self.ox + u as f64 * 32., self.oz + v as f64 * 32.);
        let border = u == 0 || v == 0 || u == 128 || v == 128;
        let [west, east, north, south] = self.near;
        let shared = border
            && (self.detail.is_some() || u == 0 && west || v == 0 && north || u == 128 && east || v == 128 && south);
        let mut h;
        let mut k;
        if let Some(detail) = self.detail {
            h = detail[(v >> 1) * 65 + (u >> 1)];
            // All samples between 128 m nodes are on an edge or on a bank.
            if u & 1 != 0 || v & 1 != 0 || shared {
                h = self.land.ground(x, z);
            } else if self.bank {
                h = river_bed(self.course, x, z, h);
            }
            k = self.cover.get(self.key).map_or(0, |classes| classes[(v * 2).min(255) * 256 + (u * 2).min(255)] as usize);
        } else {
            let coarse = self.hills.get(&self.key).unwrap();
            let (col, row) = ((u >> 2).min(31), (v >> 2).min(31));
            let a = row * 33 + col;
            let level = |i: usize| (coarse[i] & 8191) as f64;
            let (f, g) = (u as f64 / 4. - col as f64, v as f64 / 4. - row as f64);
            let top = (1. - f) * level(a) + f * level(a + 1);
            let bottom = (1. - f) * level(a + 33) + f * level(a + 34);
            h = if shared { self.land.ground(x, z) } else { top * (1. - g) + bottom * g - 1024. };
            if !shared && self.bank {
                h = river_bed(self.course, x, z, h);
            }
            k = (coarse[(v >> 2) * 33 + (u >> 2)] >> 13) as usize;
        }
        // The eastern or southern neighbour owns the colour on a shared edge,
        // even when one of the two meshes uses the lower-resolution grid.
        if u == 128 || v == 128 {
            let owner = (self.key.0 + (u >> 7) as i32, self.key.1 + (v >> 7) as i32);
            let (a, b) = (u % 128, v % 128);
            if let Some(classes) = self.cover.get(owner) {
                k = classes[b * 512 + a * 2] as usize;
            } else if let Some(hills) = self.hills.get(&owner) {
                k = (hills[(b >> 2) * 33 + (a >> 2)] >> 13) as usize;
            }
        }
        let [r, g, b] = COLOURS.get(k).copied().unwrap_or(COLOURS[0]);
        let noise = (js::imul(js::to_int32(x), 15731) ^ js::imul(js::to_int32(z), 789221)) as u32;
        let shade = 0.82 + 0.36 * ((noise >> 10) & 255) as f64 / 255.;
        self.colours.extend([r * shade, g * shade, b * shade]);
        self.vertices.extend([u as f64 * 32., h, v as f64 * 32.]);
        let n = self.vertices.len() / 3;
        self.indices[index] = n as u16;
        n - 1
    }
    fn quad(&mut self, u: usize, v: usize, step: usize) {
        let (a, b) = (self.point(u, v), self.point(u + step, v));
        let (c, d) = (self.point(u, v + step), self.point(u + step, v + step));
        self.triangles.extend([a, c, b, c, d, b]);
    }
    fn side(&mut self, centre: usize, x: usize, z: usize, dx: i32, dz: i32, split: bool) {
        let at = |m: usize| ((x as i32 + m as i32 * dx) as usize, (z as i32 + m as i32 * dz) as usize);
        let step = if split { 1 } else { 4 };
        for m in (0..4).step_by(step) {
            let ((a, b), (c, d)) = (at(m), at(m + step));
            let (p, q) = (self.point(a, b), self.point(c, d));
            self.triangles.extend([centre, p, q]);
        }
    }
}

pub fn tile_geometry(
    i: i32, j: i32, course: &Course, land: &dyn Land, raster: &Raster, cover: &Cover, hills: &Hills,
) -> BufferGeometry {
    let (ox, oz) = (i as f64 * SIZE, j as f64 * SIZE);
    let tidal = course.line.code == "Ke" && ox < -33450. && ox + SIZE > -35700. && oz < 3100. && oz + SIZE > 1340.;
    let bank = tidal || ox < 18500. && ox + SIZE > -16500. && oz < 7500. && oz + SIZE > -7000.;
    let mut t = Tile {
        course,
        land,
        cover,
        hills,
        key: (i, j),
        ox,
        oz,
        detail: raster.get(&(i, j)),
        near: [(i - 1, j), (i + 1, j), (i, j - 1), (i, j + 1)].map(|k| raster.contains_key(&k)),
        bank,
        vertices: vec![],
        colours: vec![],
        triangles: vec![],
        indices: vec![0; 129 * 129],
    };
    // Keep the real 32 m edges of the detailed tiles and the mapped banks.
    // Cells between these and the 128 m interior fan out only on the
    // adjoining side. The two meshes then share every edge vertex.
    let mut fine = [0i8; 32 * 32];
    let shore = if tidal { tidal_shore } else { han_shore };
    if bank {
        for v in 0..32 {
            for u in 0..32 {
                let d = shore(ox + u as f64 * 128. + 64., oz + v as f64 * 128. + 64.);
                // Only the Han has a continuous distant water mesh. Keep the rendered
                // tidal bed beyond the detailed airport bridge scene.
                fine[v * 32 + u] = if !tidal && d < -128. {
                    -1
                } else if d <= 128. {
                    1
                } else {
                    0
                };
            }
        }
    }
    for v in (0..128).step_by(4) {
        for u in (0..128).step_by(4) {
            let a = v * 8 + u / 4;
            if fine[a] < 0 {
                continue; // safely inside the separate water mesh
            }
            if fine[a] != 0 {
                for s in 0..4 {
                    for n in 0..4 {
                        t.quad(u + s, v + n, 1);
                    }
                }
                continue;
            }
            let left = u == 0 || fine[a - 1] == 1;
            let down = v == 124 || fine[a + 32] == 1;
            let right = u == 124 || fine[a + 1] == 1;
            let up = v == 0 || fine[a - 32] == 1;
            if !left && !down && !right && !up {
                t.quad(u, v, 4);
                continue;
            }
            let centre = t.point(u + 2, v + 2);
            t.side(centre, u, v, 0, 1, left);
            t.side(centre, u, v + 4, 1, 0, down);
            t.side(centre, u + 4, v + 4, 0, -1, right);
            t.side(centre, u + 4, v, -1, 0, up);
        }
    }
    BufferGeometry::new()
        .set_attribute("position", Float32BufferAttribute(&t.vertices, 3))
        .set_attribute("color", Float32BufferAttribute(&t.colours, 3))
        .set_index(&t.triangles)
        .compute_vertex_normals()
}

thread_local!(static LOADED: RefCell<Option<Rc<Hills>>> = const { RefCell::new(None) });

/// A shared low-detail ground surface for clear-weather views. Hand off
/// whole tiles to SeoulLand when its textured terrain is loaded.
pub struct FarLand {
    scene: Object3D,
    course: Rc<Course>,
    raster: Rc<Raster>,
    cover: Cover,
    hills: RefCell<Rc<Hills>>,
    pub material: Material,
    lights: Uniform,
    tiles: RefCell<Map<Key, Object3D>>,
    last: Cell<Option<(bool, i32, i32)>>,
}
impl FarLand {
    pub fn new(scene: &Object3D, course: &Rc<Course>, raster: &Rc<Raster>, cover: &Cover) -> Self {
        let material = T::MeshLambertMaterial(|m| m.vertex_colors = true);
        let lights = Uniform::new(0.);
        material.set_program_key("seoul-distant-terrain");
        let town = lights.clone();
        material.on_before_compile(move |shader| {
            shader.set_uniform("townLight", &town);
            shader.fragment_shader = "uniform float townLight;\n".to_string()
                + &shader
                    .fragment_shader
                    .replacen(
                        "#include <emissivemap_fragment>",
                        "
          #include <emissivemap_fragment>
          totalEmissiveRadiance+=smoothstep(.078,.14,vColor.r)*townLight*vec3(1.,.75,.47);
        ",
                        1,
                    )
                    .replacen(
                        "#include <fog_fragment>",
                        &(SKYLINE_FOG.to_string()
                            + "
          #if defined(USE_FOG) && defined(FOG_EXP2)
            // At the horizon the sky panorama is darker than exp2 fog.
            // Keep ridgelines below it in luminance, even at the far clip.
            gl_FragColor.rgb*=1.-.15*smoothstep(6200.,11500.,vFogDepth);
          #endif
        "),
                        1,
                    );
        });
        Self {
            scene: scene.clone(),
            course: course.clone(),
            raster: raster.clone(),
            cover: cover.clone(),
            hills: RefCell::default(),
            material,
            lights,
            tiles: RefCell::default(),
            last: Cell::new(None),
        }
    }
    pub fn load(&self) -> Result<(), String> {
        let hills = match LOADED.with_borrow(Clone::clone) {
            Some(hills) => hills,
            None => Rc::new(decode_hills(&unzip("./data/seoul-hills.bin")?)?),
        };
        LOADED.set(Some(hills.clone()));
        *self.hills.borrow_mut() = hills;
        Ok(())
    }
    /// `land` is the ground given to the web's constructor. `near` tells
    /// whether SeoulLand shows a tile itself.
    pub fn update(&self, land: &dyn Land, near: &dyn Fn(Key) -> bool, x: f64, z: f64, mode: LightMode, visible: bool) {
        self.lights.set(match mode {
            LightMode::Night => 0.012,
            LightMode::Dusk => 0.006,
            _ => 0.,
        });
        let token = if visible { (true, (x / 250.).floor() as i32, (z / 250.).floor() as i32) } else { (false, 0, 0) };
        if self.last.replace(Some(token)) == Some(token) {
            return;
        }
        let mut tiles = self.tiles.borrow_mut();
        // A short tunnel should not force reconstruction of the entire horizon
        // at its exit. Retain at most the last visible neighbourhood.
        if !visible {
            for mesh in tiles.values() {
                mesh.visible.set(false);
            }
            return;
        }
        let hills = self.hills.borrow().clone();
        let mut keep: Set<Key> = Set::new();
        let cell = |q: f64| (q / SIZE).floor() as i32;
        for i in cell(x - RADIUS)..=cell(x + RADIUS) {
            for j in cell(z - RADIUS)..=cell(z + RADIUS) {
                let key = (i, j);
                if near(key) || !self.raster.contains_key(&key) && !hills.has(&key) {
                    continue;
                }
                let dx = js::max(0., ((i as f64 + 0.5) * SIZE - x).abs() - SIZE / 2.);
                let dz = js::max(0., ((j as f64 + 0.5) * SIZE - z).abs() - SIZE / 2.);
                if dx * dx + dz * dz > RADIUS * RADIUS {
                    continue;
                }
                keep.add(key);
                if let Some(old) = tiles.get(&key) {
                    old.visible.set(true);
                    continue;
                }
                let geometry = tile_geometry(i, j, &self.course, land, &self.raster, &self.cover, &hills);
                let mesh = T::Mesh(&geometry, &self.material);
                mesh.set_name(&format!("Far land {i},{j}"));
                mesh.set_position(i as f64 * SIZE, 0., j as f64 * SIZE);
                self.scene.add(&mesh);
                tiles.set(key, mesh);
            }
        }
        let gone: Vec<Key> = tiles.keys().filter(|k| !keep.has(*k)).copied().collect();
        for key in gone {
            drop_tile(&tiles.delete(&key).unwrap());
        }
    }
    pub fn dispose(&self) {
        self.tiles.take().values().for_each(drop_tile);
        self.material.dispose();
    }
}
fn drop_tile(mesh: &Object3D) {
    mesh.remove_from_parent();
    mesh.geometry().dispose();
}

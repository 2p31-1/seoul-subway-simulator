//! Rectangular near replacements. The tile owns distance, siting and yaw.
//! Seoul Institute photographs 07I01210Da10000진화 (stair glazing),
//! 06B03304Da80000 (house), 06L03011Dc70000 (shops), 06D01603Ab82000
//! (roofs) and the Singil walk O2w-twbAeRQ at 600–636 s (brick and
//! parking) inform the forms. Dimensions and utility sites are estimates.
use super::alley::{self, Alley};
use super::{Batch, Frame, Lod, Mat, UNITS, Vector3, facade_sites, js, v3};
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::geom::{CylinderGeometry, Geometry, Vertex, color, v2};
use crate::material::{Material, WEB_LOOK};
use crate::scene::{shop_map, storefronts};
use std::collections::VecDeque;
use std::sync::{Arc, LazyLock, Mutex, Weak};

pub mod seongsu;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Brick,
    Pilotis,
    Shop,
    House,
}

const TRIM: u32 = 0xdcdad0;
const SHADOW: u32 = 0x354147;
const RAIL: u32 = 0x777f80;
const GAS: u32 = 0x924d35;

// 동네 사진의 범위만 적용한다. 반경과 색·창틀 비례는 추정값이다.
// 기존 건물 유형, 문 위치와 벽 구멍은 그대로여서 SkinKey를 공유한다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Frontage {
    Common,
    Yongdap,
    Onsu,
    Sillim,
    Ttukseom,
}

impl Frontage {
    fn at(p: Vector3, kind: Kind) -> Self {
        if WEB_LOOK {
            return Self::Common;
        }
        let near = |x: f64, z: f64| (p.x - x).powi(2) + (p.z - z).powi(2) <= 300. * 300.;
        let area = match kind {
            Kind::Brick | Kind::Pilotis if near(6440., 430.) => Self::Yongdap,
            Kind::Brick | Kind::Pilotis if near(-13620., 8168.) => Self::Onsu,
            Kind::Shop if near(-4270., 9075.) => Self::Sillim,
            Kind::Shop if near(6135., 2083.) => Self::Ttukseom,
            _ => return Self::Common,
        };
        // 지정 점포의 간판과 입면은 건드리지 않는다.
        if !shop_map::shops_at(p.x, p.z).is_empty() || storefronts::SHOPS.iter().any(|&(x, z, ..)| (x, z) == (p.x as i32, p.z as i32)) {
            Self::Common
        } else {
            area
        }
    }
}

// 한 동의 기존 출입문 위에만 놓는 창작 간판. 지점별 재질을 만들지 않는다.
struct Fascias([Mat; 4]);

fn fascias(b: &Batch) -> &[Mat; 4] {
    let sheets = b.kit.memo.peek(|| {
        let designs = [
            ("갈피샘 문구", "#f9eecb", "#244d5b"),
            ("저녁결 국수", "#fcf1df", "#973f31"),
            ("누비달 수선", "#2f5961", "#fff5d3"),
            ("꽃자락 찻집", "#754734", "#ffeace"),
        ];
        Fascias(std::array::from_fn(|i| {
            let (title, ground, ink) = designs[i];
            let map = Arc::new(canvas_map(320., 64., |pen, w, h| {
                pen.set_fill_style(css(ground));
                pen.fill_rect(0., 0., w, h);
                pen.set_fill_style(css(ink));
                pen.fill_rect(0., h - 4., w, 4.);
                pen.set_text_align(Align::Center);
                pen.set_text_baseline(Baseline::Middle);
                pen.set_font(Font::new(&["Seoul", "sans-serif"], 700, 42.));
                pen.fill_text(title, w / 2., h / 2. - 2., w - 32.);
            }));
            let lit = Material { map: Some(map.clone()), emissive_map: Some(map), roughness: 0.58, ..Material::standard() };
            let face = Material { emissive: color(0xffffff), emissive_intensity: if i < 2 { 0.42 } else { 0.15 }, ..lit };
            b.kit.set_apart(&format!("low-rise fascia {i}"), face)
        }))
    });
    &sheets.0
}

// Per-scene, opaque and shared. Glass is a recessed, shaded backing to
// actual reveals. There are no duplicated transparent panes or signs.
struct Finishes {
    stone: Mat,
    glass: Mat,
}

fn finishes(b: &Batch) -> &Finishes {
    b.kit.memo.peek(|| {
        let mut stone = canvas_map(192., 128., |pen, w, h| {
            pen.set_fill_style(css("#766e67"));
            pen.fill_rect(0., 0., w, h);
            for (i, shade) in ["#ede8df", "#f7f3e9", "#f3efe6", "#e6e2d9"].into_iter().enumerate() {
                let x = 96. * (i % 2) as f64;
                let y = 64. * (i / 2) as f64;
                pen.set_fill_style(css(shade));
                pen.fill_rect(x + 1., y + 1., 95., 63.);
                pen.set_fill_style(css("#fffcf0"));
                pen.fill_rect(x + 1., y + 1., 95., 1.);
            }
        })
        .repeating();
        stone.repeat = v2(1. / 1.8, 1. / 1.2);
        let glass = canvas_map(64., 96., |pen, w, h| {
            for (y, shade) in [(0., "#647680"), (0.08, "#d0dae0"), (0.34, "#b9c7cd"), (0.58, "#98a6ac"), (0.76, "#707d85")] {
                pen.set_fill_style(css(shade));
                pen.fill_rect(0., y * h, w, (1. - y) * h);
            }
            pen.set_fill_style(css("#ffffff29"));
            pen.fill_rect(5., 8., 4., 84.);
            pen.fill_rect(11., 8., 1., 84.);
        });
        let surface = |name, map, roughness| b.kit.set_apart(name, Material { map: Some(Arc::new(map)), roughness, ..Material::standard() });
        Finishes { stone: surface("low-rise cut stone", stone, 0.83), glass: surface("low-rise glazing", glass, 0.24) }
    })
}

struct Plan {
    kind: Kind,
    frontage: Frontage,
    seed: u32,
    floors: usize,
    height: f64,
    w: f64,
    d: f64,
    skin: Mat,
    wall: u32,
    accent: u32,
}

#[derive(Clone, Copy, PartialEq)]
enum Face {
    Left,
    Front,
    Right,
    Back,
}

// Only the shop entrance changes the openings with seed. Position, yaw
// and wall tint belong to the instance. Compare the exact validated sizes:
// sharing a nearby size would separate the frame from the wall.
#[derive(Clone, Copy, PartialEq)]
struct SkinKey {
    kind: Kind,
    w: f64,
    d: f64,
    height: f64,
    floors: usize,
    entrance: usize,
}

const RECENT: usize = 64;
#[derive(Default)]
struct Skins(Mutex<VecDeque<(SkinKey, Weak<Geometry>)>>);

impl Skins {
    fn lookup(&self, key: SkinKey, insert: Option<&Arc<Geometry>>) -> Option<Arc<Geometry>> {
        let mut entries = self.0.lock().unwrap();
        if let Some(i) = entries.iter().position(|(k, _)| *k == key) {
            let (_, old) = entries.remove(i).unwrap();
            if let Some(g) = old.upgrade() {
                entries.push_front((key, old));
                return Some(g);
            }
        }
        if let Some(g) = insert {
            if entries.len() == RECENT {
                entries.pop_back();
            }
            entries.push_front((key, Arc::downgrade(g)));
        }
        None
    }
}

// Batch::quad starts its UVs at zero for each call. The skin unwraps
// once from the back-left corner. U follows the perimeter in metres and
// V is the height above grade, continuous at all four corners.
struct Skin {
    key: SkinKey,
    cached: Option<Arc<Geometry>>,
    mesh: Geometry,
}

impl Skin {
    fn strip(&mut self, face: Face, a: f64, b: f64, low: f64, high: f64) {
        if self.cached.is_some() {
            return;
        }
        let SkinKey { w, d, .. } = self.key;
        let i = self.mesh.vertices.len() as u32;
        for (x, y) in [(a, low), (b, low), (b, high), (a, high)] {
            let (p, u) = match face {
                Face::Left => ([-w / 2., y, x], d / 2. + x),
                Face::Front => ([x, y, d / 2.], d + w / 2. + x),
                Face::Right => ([w / 2., y, -x], d + w + d / 2. + x),
                Face::Back => ([-x, y, -d / 2.], 2. * d + w + w / 2. + x),
            };
            self.mesh.vertices.push(Vertex::at(p, [u, y]));
        }
        self.mesh.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }

    fn finish(mut self, cache: &Skins) -> Arc<Geometry> {
        if let Some(g) = self.cached {
            return g;
        }
        self.mesh.has.uv = true;
        let g = Arc::new(self.mesh.compute_vertex_normals().bound());
        // Tiles can load simultaneously. Recheck before publishing, with
        // all geometry and accessory work outside the lock.
        cache.lookup(self.key, Some(&g)).unwrap_or(g)
    }
}

impl Plan {
    fn accepts(kind: Kind, width: f64, depth: f64, floors: usize, height: f64) -> bool {
        let levels = match kind {
            Kind::Brick | Kind::Pilotis => 2..=5,
            Kind::Shop => 3..=5,
            Kind::House => 1..=2,
        };
        levels.contains(&floors)
            && (4.0..=32.).contains(&width)
            && (4.5..=36.).contains(&depth)
            && (2.45 * floors as f64..=4.8 * floors as f64).contains(&height)
    }

    fn pitch(&self) -> f64 {
        self.height / self.floors as f64
    }

    fn bays(&self) -> usize {
        ((self.w / 3.6).ceil() as usize).clamp(2, 6)
    }

    fn front(&self, f: &Frame<'_>, floor: usize, skin: &mut Skin) {
        let (h, w) = (self.pitch(), self.w);
        let y = h * floor as f64;
        let shop = self.kind == Kind::Shop;
        let house = self.kind == Kind::House;
        let entry = floor == 0;
        let mut openings = Vec::with_capacity(7);
        if shop {
            let n = self.bays();
            let bay = w / n as f64;
            for i in 0..n {
                let x = (i as f64 + 0.5) * bay - w / 2.;
                let door = entry && i == skin.key.entrance;
                let sill = if door {
                    0.06
                } else if entry {
                    0.24
                } else {
                    h * 0.29
                };
                let top = if entry { (h * 0.72).max(2.02) } else { h * 0.78 };
                openings.push(Opening { x, w: bay * 0.86, low: sill, high: top, door, stair: false });
            }
        } else {
            // A single, taller centre light between pairs of sliding sashes.
            let stair = (w * 0.155).clamp(1.40, 2.08);
            let central = !house || entry;
            let side = (w - stair) / 2.;
            let n = if side >= 3.7 { 2 } else { 1 };
            let high = (0.80 * h).max(2.05);
            if central {
                openings.push(Opening {
                    x: 0.,
                    w: stair - 0.19,
                    low: if entry { 0.12 } else { 0.19 },
                    high: h - 0.19,
                    door: entry,
                    stair: !entry,
                });
                for s in [-1., 1.] {
                    for i in 0..n {
                        let (left, cell) = if n == 1 {
                            (0., side)
                        } else if i == 0 {
                            (0., side * 0.36)
                        } else {
                            (side * 0.36, side * 0.64)
                        };
                        let x = s * (stair * 0.5 + left + cell * 0.5);
                        openings.push(Opening { x, w: (cell * 0.78).min(4.6), low: 0.31 * h, high, door: false, stair: false });
                    }
                }
            } else {
                let n = ((w / 3.0).round() as usize).clamp(2, 5);
                let pitch = w / n as f64;
                for i in 0..n {
                    openings.push(Opening {
                        x: (i as f64 + 0.5) * pitch - w * 0.5,
                        w: pitch * 0.81,
                        low: if i == 0 { 0.12 } else { h * 0.23 },
                        high,
                        door: false,
                        stair: false,
                    });
                }
            }
        }
        openings.sort_unstable_by(|a, b| a.x.total_cmp(&b.x));
        self.row(f, w, y, &openings, Face::Front, skin);
        if shop {
            let band = if entry { (h * 0.72).max(2.02) } else { h * 0.78 };
            // 신림은 아래층의 밝은 간판 띠, 뚝섬은 짧은 차양과 얇은 위층 인방.
            let bh = match (self.frontage, entry) {
                (Frontage::Sillim, false) => 0.21,
                (Frontage::Ttukseom, false) => 0.14,
                _ => (h - band - 0.13).min(0.70),
            };
            for (i, o) in openings.iter().enumerate() {
                let c = match (self.frontage, entry) {
                    (Frontage::Sillim, true) => [0xe7dbbe, 0xb37755, 0xe3ddd3][i % 3],
                    (Frontage::Ttukseom, true) => [0x415657, 0x925f4a, 0xc6bba5][i % 3],
                    (Frontage::Sillim | Frontage::Ttukseom, false) => SHADOW,
                    _ if (i + floor) % 2 == 0 => self.accent,
                    _ => 0xd9d2bd,
                };
                f.block(o.x, y + band + bh / 2. + 0.03, 0.064, o.w + 0.12, bh, 0.14, c);
                if o.door && matches!(self.frontage, Frontage::Sillim | Frontage::Ttukseom) {
                    let label = usize::from(self.frontage == Frontage::Ttukseom) * 2 + ((self.seed >> 5) & 1) as usize;
                    let width = o.w.min(5. * (bh - 0.07));
                    f.panel(fascias(f.batch)[label], o.x, y + band + bh / 2. + 0.03, 0.156, width, width / 5., 0xffffff);
                } else {
                    f.face(o.x, y + band + 0.064, 0.156, o.w + 0.09, 0.037, SHADOW);
                }
                if entry {
                    let z = match (self.frontage, o.door) {
                        (Frontage::Ttukseom, false) => 0.34 + 0.14 * (i % 2) as f64,
                        (_, true) => 0.87,
                        _ => 0.53,
                    };
                    f.block(o.x, y + band + 0.012, z * 0.5, o.w + 0.10, 0.085, z, self.accent);
                    f.block(o.x, y + band - 0.061, z - 0.024, o.w + 0.10, 0.074, 0.048, TRIM);
                }
            }
        } else if entry {
            let w = openings[openings.len() / 2].w;
            f.block(0., 0.06, 0.365, w + 0.32, 0.12, 0.73, 0x999a94);
            // The long balcony already shelters the entrance.
            if !house || self.floors == 1 {
                f.block(0., h - 0.14, 0.425, w + 0.62, 0.095, 0.89, 0x498080);
                for s in [-1., 1.] {
                    f.block(s * (w / 2. + 0.14), h - 0.235, 0.38, 0.065, 0.10, 0.78, SHADOW);
                }
            }
        } else if house {
            balcony(f, 0., y, w + 0.06, 0.81, true);
        } else {
            for o in [&openings[0], openings.last().unwrap()] {
                let full = self.kind == Kind::Brick && floor + 1 == self.floors;
                balcony(f, o.x, y, o.w + 0.10, if full { 0.65 } else { 0.24 }, false);
            }
        }
    }

    fn row(&self, f: &Frame<'_>, width: f64, y: f64, holes: &[Opening], face: Face, skin: &mut Skin) {
        let pitch = self.pitch();
        let mut x = -width * 0.5;
        for (index, o) in holes.iter().enumerate() {
            let (a, b) = (o.x - o.w * 0.5, o.x + o.w * 0.5);
            skin.strip(face, x, a, y, y + pitch);
            skin.strip(face, a, b, y, y + o.low);
            skin.strip(face, a, b, y + o.high, y + pitch);
            o.window(f, y, self, index, face == Face::Front);
            x = b;
        }
        skin.strip(face, x, width * 0.5, y, y + pitch);
    }

    fn elevations(&self, b: &Frame<'_>) {
        let (w, d, h) = (self.w, self.d, self.pitch());
        let pool = b.batch.kit.memo.peek(Skins::default);
        let key = SkinKey {
            kind: self.kind,
            w,
            d,
            height: self.height,
            floors: self.floors,
            entrance: if self.kind == Kind::Shop { self.seed as usize % self.bays() } else { 0 },
        };
        let mut skin = Skin { key, cached: pool.lookup(key, None), mesh: Geometry::default() };
        let view = |x, z, angle| Frame::new(b.batch, b.at(x, 0., z), b.yaw + angle);
        let front = view(0., d / 2., 0.);
        let rear = view(0., -d / 2., js::PI);
        let left = view(-w / 2., 0., -js::PI / 2.);
        let right = view(w / 2., 0., js::PI / 2.);
        let raised = self.kind == Kind::Pilotis;
        let first = if raised { 1 } else { 0 };
        let bottom = first as f64 * h;
        // An inset volume casts the main shadow without filling any opening.
        let core = self.height - bottom - 0.08;
        b.block(0., bottom + core * 0.5, 0., w - 0.90, core, d - 0.90, 0x575958);
        if raised {
            self.parking(b);
        }
        for floor in first..self.floors {
            let y = h * floor as f64;
            self.front(&front, floor, &mut skin);
            let mut back = Vec::new();
            let n = ((w / 4.).round() as usize).clamp(1, 4);
            for i in 0..n {
                let bay = w / n as f64;
                back.push(Opening {
                    x: (i as f64 + 0.5) * bay - w / 2.,
                    w: (bay * 0.54).min(2.6),
                    low: h * 0.32,
                    high: h * 0.75,
                    door: false,
                    stair: false,
                });
            }
            self.row(&rear, w, y, &back, Face::Back, &mut skin);
            for (face, side) in [(&left, Face::Left), (&right, Face::Right)] {
                let vent = Opening { x: 0.11 * d, w: (d * 0.24).min(1.34), low: h * 0.46, high: h * 0.78, door: false, stair: false };
                self.row(face, d, y, &[vent], side, &mut skin);
            }
            if floor != 0 && (self.kind != Kind::Brick || floor % 2 == 0) {
                let c = if raised { 0xa36352 } else { TRIM };
                b.block(0., y, 0., w + 0.068, 0.122, d + 0.068, c);
            }
        }
        b.batch.solid(&skin.finish(pool), self.skin, b.p.x, b.p.y, b.p.z, 1., 1., 1., self.wall, b.yaw);
        self.services(&right, bottom);
    }

    fn parking(&self, f: &Frame<'_>) {
        let (h, w, d) = (self.pitch(), self.w, self.d);
        // Open to the street. A stair and lift volume in the back corner,
        // two ranks of columns, parking stops and a shaded soffit.
        f.block(0., 0.034, 0., w, 0.068, d, 0x638273);
        f.block(0., h - 0.105, 0., w, 0.21, d, 0x918e85);
        let core = (w * 0.30).clamp(1.54, 3.2);
        let cx = (w - core) * 0.5;
        let back = -d * 0.12;
        let length = d * 0.5 + back;
        f.block(cx, (h - 0.21) / 2., (back - d / 2.) / 2., core, h - 0.21, length, 0xaaa79e);
        let door_h = (h - 0.48).min(2.19);
        f.block(cx, 0.078, back + 0.19, 1.36, 0.024, 0.38, 0x9a998f);
        f.panel(finishes(f.batch).glass, cx, door_h * 0.5 + 0.09, back + 0.03, 1.22, door_h, 0x799699);
        for dx in [-0.61, 0., 0.61] {
            f.block(cx + dx, door_h * 0.5 + 0.09, back + 0.06, 0.065, door_h, 0.07, SHADOW);
        }
        let cols = ((w / 5.).ceil() as usize).clamp(1, 5);
        let cw = (w * 0.074).clamp(0.32, 0.49);
        for i in 0..=cols {
            let x = (w - cw - 0.16) * (i as f64 / cols as f64 - 0.5);
            for z in [d * 0.5 - cw * 0.5 - 0.09, -d * 0.37] {
                if z < 0. && x + cw * 0.5 > w / 2. - core {
                    continue;
                }
                f.block(x, (h - 0.21) / 2., z, cw, h - 0.21, cw, 0xcac8bf);
                f.block(x, 0.32, z, cw + 0.04, 0.59, cw + 0.04, 0x48494a);
                f.block(x, 0.69, z, cw + 0.02, 0.085, cw + 0.02, 0xcb9443);
            }
            if i < cols {
                let mid = x + (w - cw - 0.16) / (2. * cols as f64);
                f.block(mid, h - 0.25, 0.28 * d, 0.76, 0.085, 0.16, 0xe8e4d4);
                if d > 5.5 && mid + 0.67 < w / 2. - core {
                    f.block(mid, 0.123, -d * 0.25, 1.19, 0.11, 0.17, 0x434747);
                    f.floor(mid - 0.89, 0.087, d * 0.06, 0.08, d * 0.76, 0xe4dccb);
                }
            }
        }
    }

    fn services(&self, f: &Frame<'_>, bottom: f64) {
        let x = -self.d * 0.5 + 0.64;
        // Carry both outlets from the existing meter unit. On pilotis
        // the runs start on the enclosed upper storey, never in open air.
        alley::model(f.batch, f.at(x, bottom + 0.06, 0.), f.yaw, self.seed, Lod::Mid, Alley::Meters);
        // Link the two lower inlets to a common return through the wall.
        f.block(x - 0.29, bottom + 0.073, 0.125, 0.45, 0.044, 0.048, GAS);
        f.block(x - 0.49, bottom + 0.073, 0.065, 0.05, 0.05, 0.15, GAS);
        for shift in [-0.334, -0.014] {
            let start = bottom + 2.11;
            let end = self.height - 0.13;
            f.block(x + shift, (start + end) / 2., 0.125, 0.037, end - start, 0.037, GAS);
            f.block(x + shift, end, 0.063, 0.037, 0.038, 0.15, GAS);
        }
        for i in usize::from(bottom > 0.)..self.floors {
            let y = i as f64 * self.pitch();
            f.block(x - 0.174, y + 2.19, 0.08, 0.44, 0.045, 0.17, RAIL);
            if (i as u32 + self.seed % 3) % 3 == 0 || i + 1 == self.floors {
                alley::model(f.batch, f.at(self.d * 0.11, y + 0.10, 0.), f.yaw, self.seed, Lod::Mid, Alley::Condenser);
            }
        }
        let drain = self.d * 0.5 - 0.16;
        f.block(drain, (bottom + self.height) * 0.5, 0.079, 0.10, self.height - bottom, 0.10, 0x8d9590);
        for y in [bottom + 0.18, self.height - 0.22] {
            f.block(drain, y, 0.069, 0.142, 0.063, 0.15, RAIL);
        }
    }

    fn roof(&self, f: &Frame<'_>, tank: bool) -> f64 {
        let (w, d, h) = (self.w, self.d, self.height);
        f.block(0., h - 0.075, 0., w + 0.17, 0.15, d + 0.18, TRIM);
        if self.kind == Kind::House && !tank && self.seed & 1 == 0 {
            return h + gable(f, w, d, h, self.accent);
        }
        // Flat waterproofed roof, coping, exposed pipe vents and stair head.
        f.floor(0., h + 0.014, 0., w - 0.12, d - 0.12, if self.seed & 2 == 0 { 0x6b9688 } else { 0xacaea2 });
        let curb = if self.kind == Kind::Shop { 0.84 } else { 0.53 };
        for s in [-1., 1.] {
            let z = s * (d / 2. - 0.087);
            f.block(0., h + curb / 2., z, w, curb, 0.174, self.wall);
            f.block(0., h + curb + 0.035, z, w + 0.068, 0.07, 0.245, TRIM);
            let x = s * (w / 2. - 0.087);
            f.block(x, h + curb / 2., 0., 0.174, curb, d - 0.348, self.wall);
            f.block(x, h + curb + 0.035, 0., 0.245, 0.07, d - 0.419, TRIM);
        }
        if self.kind != Kind::Shop {
            for z in [d / 2. - 0.087, -d / 2. + 0.087] {
                rails(f, 0., h + curb + 0.07, z, w - 0.22, 0.51, false);
            }
        }
        let mut extra: f64 = if self.kind == Kind::Shop { 0.91 } else { 1.11 };
        let room = (w * 0.26).clamp(1.95, 3.65);
        let center = if self.kind == Kind::Brick { 0. } else { (w - room) * 0.5 - 0.38 };
        if self.kind != Kind::House || (w > 5. && d > 5. && self.seed % 3 != 0) {
            let l = (d * 0.29).clamp(1.85, 3.32);
            let z = -d / 2. + 0.41 + l * 0.5;
            let ht = if self.kind == Kind::Shop { 2.45 } else { 2.15 };
            f.block(center, h + ht / 2., z, room, ht, l, 0xbeb9ab);
            f.block(center, h + ht + 0.064, z, room + 0.21, 0.128, l + 0.21, 0xcacbc3);
            f.block(center - 0.23, h + 0.97, z + l / 2. + 0.034, 0.88, 1.94, 0.086, 0x4f6564);
            f.block(center + 0.10, h + 0.97, z + l / 2. + 0.098, 0.055, 0.24, 0.055, TRIM);
            for j in 0..5 {
                f.face(center + 0.5, h + 1.43 + 0.074 * j as f64, z + l / 2. + 0.022, 0.35, 0.038, SHADOW);
            }
            extra = ht + 0.128;
        }
        // Modern flat roofs are mostly empty. Only some older residential
        // examples have a raised water tank.
        if tank {
            alley::model(f.batch, f.at(-w * 0.24, h + 0.014, d * 0.23), f.yaw, self.seed, Lod::Near, Alley::Tank);
            extra = extra.max(1.734);
        }
        for (i, x) in [0.26, 0.32].into_iter().enumerate() {
            let height = 0.47 + 0.19 * i as f64;
            let pos = f.at(w * x, h + height / 2., d * 0.29);
            f.batch.solid(&UNITS.tube, Mat::BASE, pos.x, pos.y, pos.z, 0.13, height, 0.13, RAIL, f.yaw);
            f.block(x * w, h + height, d * 0.29, 0.17, 0.074, 0.17, SHADOW);
        }
        h + extra
    }
}

struct Opening {
    x: f64,
    w: f64,
    low: f64,
    high: f64,
    door: bool,
    stair: bool,
}

impl Opening {
    fn window(&self, f: &Frame<'_>, y: f64, p: &Plan, index: usize, front: bool) {
        let (w, x) = (self.w, self.x);
        let height = self.high - self.low;
        let middle = y + (self.low + self.high) * 0.5;
        let frontage = if front { p.frontage } else { Frontage::Common };
        let setback = match (frontage, self.door) {
            (Frontage::Ttukseom, true) => 0.38,
            (_, true) => 0.33,
            (Frontage::Sillim, _) if y == 0. => 0.14,
            (Frontage::Ttukseom, _) if y == 0. => 0.16 + 0.07 * (index % 2) as f64,
            _ if p.kind == Kind::Shop => 0.21,
            _ => 0.135,
        };
        let trim = match frontage {
            _ if p.kind == Kind::Shop || self.door => SHADOW,
            Frontage::Yongdap => [0xebe8de, 0xaba898, 0x7b807b][(p.seed % 3) as usize],
            Frontage::Onsu => [0xb0b0aa, 0xe5e3dd, 0x8d8982][(p.seed % 3) as usize],
            _ => TRIM,
        };
        let left = x - w * 0.5;
        let right = x + w * 0.5;
        let corners = [(left, self.low), (right, self.low), (right, self.high), (left, self.high)];
        for i in 0..4 {
            let (a, b) = corners[i];
            let (c, d) = corners[(i + 1) % 4];
            // AB follows the outside perimeter. Inward depth gives each
            // reveal a normal directed into the opening.
            f.batch.quad(
                Mat::BASE,
                f.at(a, y + b, 0.),
                f.at(c, y + d, 0.),
                f.at(c, y + d, -setback),
                f.at(a, y + b, -setback),
                [0xb2aaa0, 0x86817a, 0x595452, 0x817c73][i],
                1.,
            );
        }
        let n = (p.seed as usize + index + (y * 4.) as usize) % 4;
        let shade = match frontage {
            Frontage::Sillim if y == 0. => [0xede1be, 0xe8dfd1, 0xdadcd4, 0xe8ccab][n],
            Frontage::Sillim | Frontage::Ttukseom => [0x586975, 0x495963, 0x697879, 0x536368][n],
            Frontage::Yongdap if self.stair => 0x809c97,
            Frontage::Onsu if self.stair => 0x6e8086,
            _ if self.stair => 0x71afae,
            _ => [0x74868d, 0x5a727d, 0xa2acac, 0x7a8d99][n],
        };
        f.panel(finishes(f.batch).glass, x, middle, -setback, w, height, shade);
        let panes = if self.door { 2 } else { (w / 0.98).ceil().clamp(1., 5.) as usize };
        let z = -setback + 0.04;
        // 같은 벽 개구 안에서 양옆 틀 너비로 유효 창폭을 나눈다.
        let jamb = match frontage {
            Frontage::Sillim => Some(if y == 0. { 0.055 } else { w * 0.08 }),
            Frontage::Ttukseom if self.door => Some(0.065),
            Frontage::Ttukseom => {
                let base = if y == 0. { 0.04 } else { 0.085 };
                Some(w * (base + 0.05 * (index % 2) as f64))
            }
            _ => None,
        };
        for i in 0..=panes {
            let u = left + w * i as f64 / panes as f64;
            let (center, thickness) = match jamb {
                Some(t) if i == 0 => (left + t / 2., t),
                Some(t) if i == panes => (right - t / 2., t),
                _ if i == 0 || i == panes => (u, 0.105),
                _ => (u, 0.047),
            };
            f.face(center, middle, z, thickness, height, trim);
        }
        for v in [self.low + 0.026, self.high - 0.026] {
            f.face(x, y + v, z + 0.017, w, 0.052, trim);
        }
        if self.stair && matches!(frontage, Frontage::Yongdap | Frontage::Onsu) {
            // 계단참 앞의 불투명 띠. 위아래 창틀과 같은 면에서 겹치지 않게 한다.
            let at = if frontage == Frontage::Yongdap { -0.15 } else { -0.04 };
            f.face(x, middle + height * at, z + 0.017, w, height * 0.16, trim);
        } else if self.stair || self.door || p.kind == Kind::Shop {
            f.face(x, middle + height * 0.24, z + 0.017, w, 0.056, trim);
        }
        if self.door {
            f.block(x, middle - 0.08, z + 0.025, 0.056, 0.47, 0.144, RAIL);
            if p.kind == Kind::Shop {
                f.block(x, y + self.low / 2., 0.108, w + 0.045, self.low, 0.216, 0x8b8a84);
            }
        } else if front && !self.stair {
            f.block(x, y + self.low - 0.033, -0.025, w + 0.116, 0.066, 0.22, trim);
            if y == 0. && p.kind == Kind::Brick {
                rails(f, x, y + self.low, 0.049, w + 0.028, height, true);
            }
        }
    }
}

fn rails(f: &Frame<'_>, x: f64, y: f64, z: f64, w: f64, h: f64, close: bool) {
    // Both ends are embedded in the sill/slab and handrail. Three faces
    // catch light from the front and both sides without hidden end caps.
    static BAR: LazyLock<Arc<Geometry>> =
        LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 3., 1., 1.]).to_non_indexed().compute_vertex_normals().bound()));
    for v in [0.18 * h, h - 0.018] {
        f.block(x, y + v, z, w + 0.040, 0.036, 0.041, RAIL);
    }
    let n = if close { (w / 0.19).ceil().clamp(4., 18.) as usize } else { (w / 1.35).ceil() as usize };
    for i in 0..=n {
        let u = x - w / 2. + w * i as f64 / n as f64;
        let p = f.at(u, y + h / 2. - 0.014, z);
        f.batch.solid(&BAR, Mat::BASE, p.x, p.y, p.z, 0.032, h - 0.008, 0.032, RAIL, f.yaw);
    }
}

fn balcony(f: &Frame<'_>, x: f64, y: f64, w: f64, d: f64, long: bool) {
    f.block(x, y + 0.027, d * 0.5, w + 0.05, 0.144, d + 0.03, TRIM);
    rails(f, x, y + 0.099, d - 0.032, w, 0.99, true);
    for s in [-1., 1.] {
        f.block(x + s * w / 2., y + 1.071, d / 2., 0.034, 0.036, d, RAIL);
    }
    if long {
        f.block(x, y - 0.079, d * 0.5, w + 0.05, 0.068, d, 0x877663);
    }
}

// A closed tiled pitch with a straight ridge along X. Each face owns its
// normals. The overhang and horizontal courses stay within the lot.
fn gable(f: &Frame<'_>, w: f64, d: f64, h: f64, tone: u32) -> f64 {
    static PITCH: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        let points = [[-0.5, 0., 0.5], [0.5, 0., 0.5], [0.5, 0., -0.5], [-0.5, 0., -0.5], [-0.5, 1., 0.], [0.5, 1., 0.]];
        let facets = [[0, 1, 5], [0, 5, 4], [2, 3, 4], [2, 4, 5], [1, 2, 5], [3, 0, 4], [0, 3, 2], [0, 2, 1]];
        let mut positions = Vec::new();
        for tri in facets {
            for i in tri {
                positions.extend(points[i]);
            }
        }
        let indices: Vec<usize> = (0..24).collect();
        Arc::new(Geometry::from_lists(&indices, &positions, None, None, None).compute_vertex_normals().bound())
    });
    let (a, b) = (w + 0.19, d + 0.25);
    let rise = (d * 0.198).min(1.67);
    let p = f.at(0., h, 0.);
    f.batch.solid(&PITCH, Mat::BASE, p.x, p.y, p.z, a, rise, b, tone, f.yaw);
    f.block(0., h + rise, 0., a, 0.15, 0.19, 0x54463e);
    for s in [-1., 1.] {
        f.block(0., h - 0.046, s * (b / 2. - 0.031), a, 0.115, 0.095, 0x675448);
        let rows = ((b * 0.5 / 0.275).round() as usize).clamp(4, 30);
        for i in 1..rows {
            let t = i as f64 / rows as f64;
            f.block(0., h + rise * t, s * b * (1. - t) / 2., a, 0.041, 0.052, 0x69584d);
        }
    }
    rise + 0.075
}

/// Place one near building instead of the generic block and its roof.
/// All dimensions are metres. Yaw is in radians, +Z faces the street;
/// p is the centre at grade, not the centre of the building volume.
/// Height runs to the main roof slab, floors includes open parking.
/// Supported rectangular sites are 4–32 m wide, 4.5–36 m deep, with
/// 2.45–4.8 m average storeys. Brick and Pilotis take 2–5 floors, Shop
/// takes 3–5, House 1–2. Use the existing block for other lots and slopes.
/// Returns the reserved XYZ size including roof fittings. Invalid or
/// unsupported lots return None without emitting geometry or materials.
pub fn model(b: &Batch, p: Vector3, yaw: f64, kind: Kind, width: f64, depth: f64, floors: usize, height: f64, seed: u32) -> Option<Vector3> {
    draw(b, p, yaw, kind, width, depth, floors, height, seed, false)
}

/// For documented or historical residential flat roofs only. This is an
/// alternative to model(), never an extra pass over the same building.
pub fn model_with_tank(
    b: &Batch,
    p: Vector3,
    yaw: f64,
    kind: Kind,
    width: f64,
    depth: f64,
    floors: usize,
    height: f64,
    seed: u32,
) -> Option<Vector3> {
    if !matches!(kind, Kind::Brick | Kind::House) || width < 5.60 || depth < 6.20 {
        return None;
    }
    draw(b, p, yaw, kind, width, depth, floors, height, seed, true)
}

fn draw(
    b: &Batch,
    p: Vector3,
    yaw: f64,
    kind: Kind,
    width: f64,
    depth: f64,
    floors: usize,
    height: f64,
    seed: u32,
    tank: bool,
) -> Option<Vector3> {
    if ![p.x, p.y, p.z].iter().all(|x| x.abs() <= 131_072.) || !yaw.is_finite() || !Plan::accepts(kind, width, depth, floors, height) {
        return None;
    }
    let index = (seed % 3) as usize;
    let frontage = Frontage::at(p, kind);
    let wall = match (frontage, kind) {
        // 용답의 밝은 미장과 갈색 벽돌, 온수의 짙은 연립 외벽.
        // 조적의 벽돌과 줄눈에 같은 색을 곱해 기존 줄눈 간격을 살린다.
        (Frontage::Yongdap, Kind::Brick) => [0x94857c, 0xb5b0a1, 0x817b76],
        (Frontage::Onsu, Kind::Brick) => [0x897970, 0x9a8279, 0x82726c],
        (Frontage::Yongdap, Kind::Pilotis) => [0xc7c5b8, 0xe1ded1, 0xb8b5ab],
        (Frontage::Onsu, Kind::Pilotis) => [0xafaca3, 0xc9c5bc, 0xa79c90],
        (Frontage::Sillim, Kind::Shop) => [0xa29085, 0xaba69e, 0x8b8a89],
        (Frontage::Ttukseom, Kind::Shop) => [0xa99583, 0xa29d93, 0x917e72],
        // The clay itself is redder than walls look. Sunlit brick in photo 1442
        // of the Kc-K115 study returns 2.0 to 2.3 times as much red as green.
        (_, Kind::Brick) => [0xa99c8e, 0x92867c, 0xb4a899],
        (_, Kind::House) => [0xb4aea0, 0xa1998a, 0x978d83],
        (_, Kind::Pilotis) => [0xccc7bd, 0xe5dfd5, 0xbebbbb],
        (_, Kind::Shop) => [0xb2b9b8, 0xd6cec1, 0x8e9699],
    }[index];
    let skin = match kind {
        Kind::Brick | Kind::House => facade_sites::masonry(&b.kit),
        Kind::Pilotis | Kind::Shop => finishes(b).stone,
    };
    let accent = if kind == Kind::House { [0x905043, 0x4f6266, 0x615858] } else { [0x3c6367, 0x844947, 0x424f5b] }[index];
    // Outboard allowances: left 110 mm, right 480 mm (condenser),
    // rear 170 mm, front 940 mm (balcony or entry canopy).
    let root = Frame::new(b, p, yaw);
    let f = Frame::new(b, root.at(-0.185, 0., -0.385), yaw);
    let plan = Plan { kind, frontage, seed, floors, height, w: width - 0.59, d: depth - 1.11, skin, wall, accent };
    plan.elevations(&f);
    let top = plan.roof(&f, tank);
    Some(v3(width, top, depth))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Matrix4;
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;

    #[test]
    fn neighbourhood_finishes_respect_the_lot_and_existing_shops() {
        assert_eq!(Frontage::at(v3(6440., 0., 430.), Kind::Shop), Frontage::Common);
        assert_eq!(Frontage::at(v3(-13620., 0., 8168.), Kind::House), Frontage::Common);
        assert_eq!(Frontage::at(v3(-13560., 0., 8090.), Kind::Brick), Frontage::Common);
        assert_eq!(Frontage::at(v3(6135., 0., 2083.), Kind::Pilotis), Frontage::Common);
        assert_eq!(Frontage::at(v3(-4270., 0., 9375.1), Kind::Shop), Frontage::Common);
        assert_eq!(Frontage::at(v3(-5680., 0., -9117.), Kind::Brick), Frontage::Common);
        if !WEB_LOOK {
            assert_eq!(Frontage::at(v3(6440.25, 0., 430.), Kind::Brick), Frontage::Yongdap);
            assert_eq!(Frontage::at(v3(-13620.25, 0., 8168.), Kind::Pilotis), Frontage::Onsu);
            assert_eq!(Frontage::at(v3(-4270.25, 0., 9075.), Kind::Shop), Frontage::Sillim);
            assert_eq!(Frontage::at(v3(6135.25, 0., 2083.), Kind::Shop), Frontage::Ttukseom);
        }
    }

    #[test]
    fn one_fascia_on_the_door_keeps_the_wall_and_triangle_budget() {
        let fixture = batch();
        let labels = *fascias(&fixture);
        let wall = finishes(&fixture).stone;
        let mut shared = None;
        for (p, seed, name) in [
            (v3(0., 0., 0.), 0, None),
            (v3(-4270.25, 0., 9075.), 0, Some(0)),
            (v3(-4270.25, 0., 9075.), 32, Some(1)),
            (v3(6135.25, 0., 2083.), 0, Some(2)),
            (v3(6135.25, 0., 2083.), 32, Some(3)),
        ] {
            let b = Batch::new(&fixture.course, &fixture.kit, "shop fascia");
            let size = model(&b, p, 0., Kind::Shop, 12., 16., 4, 14., seed).unwrap();
            assert_eq!((size.x, size.z), (12., 16.));
            let mut total = 0;
            let mut found = None;
            for draw in b.finish().draws {
                let Shape::Standard(g) = &draw.shape else { panic!("expected geometry") };
                let points = if g.indices.is_empty() { g.vertices.len() } else { g.indices.len() };
                total += points / 3 * draw.instances.len().max(1);
                if draw.material == wall {
                    assert!(Arc::ptr_eq(shared.get_or_insert_with(|| Arc::clone(g)), g));
                }
                if let Some(index) = labels.iter().position(|&m| m == draw.material) {
                    assert!(found.replace(index).is_none());
                    assert_eq!(draw.instances.len(), 1);
                    let [x, y, z] = draw.instances[0].columns[3].map(f64::from);
                    // Both seeds place the door in the first of four bays.
                    assert!((x - p.x + 0.185 + 11.41 * 0.375).abs() < 0.001);
                    assert!((y - 2.90).abs() < 0.001);
                    assert!((z - p.z - (8. - 0.94 + 0.156)).abs() < 0.001);
                }
            }
            assert!(shared.is_some());
            assert_eq!(total, 2280);
            assert_eq!(found, if WEB_LOOK { None } else { name });
        }
    }

    #[test]
    fn rejected_lots_emit_nothing() {
        let b = batch();
        let p = v3(0., 0., 0.);
        let before = b.kit.names().len();
        for (w, d, n, h) in [
            (3.999, 9., 2, 6.),
            (8., 4.499, 2, 6.),
            (32.1, 6., 2, 6.),
            (9., 36.1, 2, 6.),
            (0., 0., 0, 0.),
            (8., 6., 6, 18.),
            (6., 7., 2, 4.89),
            (6., 7., 2, 9.61),
            (f64::NAN, 9., 2, 6.),
            (9., f64::INFINITY, 2, 6.),
            (8., 6., 2, f64::NAN),
        ] {
            assert!(model(&b, p, 0., Kind::Brick, w, d, n, h, 0).is_none());
        }
        assert!(model(&b, p, f64::NAN, Kind::House, 7., 7., 1, 3., 0).is_none());
        assert!(model(&b, v3(0., 0., f64::INFINITY), 0., Kind::Brick, 9., 9., 2, 6., 0).is_none());
        assert!(model(&b, p, 0., Kind::Shop, 8., 9., 2, 6., 0).is_none());
        assert!(model_with_tank(&b, p, 0., Kind::Shop, 9., 9., 4, 14., 0).is_none());
        assert!(model_with_tank(&b, p, 0., Kind::Brick, 5.59, 7., 3, 9., 0).is_none());
        assert!(model_with_tank(&b, p, 0., Kind::House, 7., 6.19, 1, 3., 0).is_none());
        assert_eq!(before, b.kit.names().len());
        assert!(b.finish().draws.is_empty());
    }

    // Mesh draws have no instances. Non-indexed fittings use the vertex
    // count. Count all actual placements, even when the batch shares buffers.
    fn inspect(b: Batch, p: Vector3, yaw: f64, size: Vector3, kind: Kind, pitch: f64) -> usize {
        let glass = finishes(&b).glass;
        let wall = if matches!(kind, Kind::House | Kind::Brick) { facade_sites::masonry(&b.kit) } else { finishes(&b).stone };
        let mut checked = false;
        let (s, c) = js::sin_cos(yaw);
        let mut total = 0;
        let mut top = 0f64;
        let mut foot = [false; 2];
        let mut front_glass = false;
        let mut entrance = false;
        let facade = size.z / 2. - 0.94;
        for draw in b.finish().draws {
            let Shape::Standard(g) = &draw.shape else { panic!("expected geometry") };
            if draw.material == wall {
                assert_eq!(draw.instances.len(), 1);
                assert!(!checked);
                check_skin(g, size.x - 0.59, size.z - 1.11);
                checked = true;
            }
            let points = if g.indices.is_empty() { g.vertices.len() } else { g.indices.len() };
            assert!(points > 0 && points % 3 == 0 && g.has.normal);
            assert!(g.indices.iter().all(|&i| (i as usize) < g.vertices.len()));
            total += points / 3 * draw.instances.len().max(1);
            for v in &g.vertices {
                let [x, y, z] = v.normal;
                assert!((x.hypot(y).hypot(z) - 1.).abs() < 1e-4);
            }
            for i in 0..draw.instances.len().max(1) {
                let m = draw.instances.get(i).map_or_else(Matrix4::new, |inst| inst.matrix());
                for v in &g.vertices {
                    let q = *v.p().apply_matrix4(m);
                    let x = (q.x - p.x) * c - (q.z - p.z) * s;
                    let z = (q.x - p.x) * s + (q.z - p.z) * c;
                    let y = q.y - p.y;
                    assert!(x.abs() <= size.x / 2. + 0.00002 && z.abs() <= size.z / 2. + 0.00002, "{kind:?} {x} {z}");
                    assert!((-0.00002..=size.y + 0.00002).contains(&y), "{kind:?} {y} {:?}", size);
                    if y.abs() < 0.00002 {
                        foot[usize::from(x > 0.)] = true;
                    }
                    top = top.max(y);
                    if draw.material == glass && !draw.instances.is_empty() {
                        let inward = facade - z;
                        if (inward - 0.135).abs() < 0.00002 || (inward - 0.21).abs() < 0.00002 {
                            front_glass = true;
                            if kind == Kind::Pilotis {
                                assert!(y > pitch);
                            }
                        }
                        if (inward - 0.33).abs() < 0.00002 {
                            entrance = true;
                        }
                    }
                }
            }
        }
        assert!(checked);
        assert!(front_glass);
        assert_eq!(entrance, kind != Kind::Pilotis);
        assert_eq!(foot, [true, true]);
        assert!((size.y - top).abs() < 0.031, "{kind:?} {top} {}", size.y);
        total
    }

    #[test]
    fn dimensions_and_triangle_cost_per_building() {
        let fixture = batch();
        // Min, typical and max lots. Columns use the four seeds below.
        for (kind, tank, typical, min_n, max_n, cost) in [
            (Kind::Brick, false, (9., 12., 4, 11.6), 2, 5, [[1434, 1396, 1396, 1434], [2914; 4], [4932, 4894, 4894, 4932]]),
            (Kind::Pilotis, false, (11., 15., 5, 14.5), 2, 5, [[1240; 4], [3672; 4], [4516; 4]]),
            (Kind::Shop, false, (12., 16., 4, 14.), 3, 5, [[1286, 1248, 1286, 1286], [2280; 4], [3594, 3556, 3556, 3594]]),
            (Kind::House, false, (7.8, 9., 2, 5.8), 1, 2, [[722, 832, 722, 832], [1356, 1330, 1318, 1310], [2072, 1902, 2034, 1882]]),
            (Kind::Brick, true, (9., 12., 4, 11.6), 2, 5, [[2062, 2024, 2024, 2062], [3438; 4], [5456, 5418, 5418, 5456]]),
            (Kind::House, true, (7.8, 9., 2, 5.8), 1, 2, [[1378, 1436, 1436, 1378], [1834, 1854, 1854, 1834], [2406, 2426, 2426, 2406]]),
        ] {
            let (mw, md) = if tank { (5.6, 6.2) } else { (4., 4.5) };
            let lots = [(mw, md, min_n, 2.45 * min_n as f64), typical, (32., 36., max_n, 4.8 * max_n as f64)];
            for ((w, d, n, h), expected) in lots.into_iter().zip(cost) {
                for ((seed, yaw), triangles) in [(0, 0.), (1, 1.28), (2, -0.74), (u32::MAX, js::PI)].into_iter().zip(expected) {
                    let p = v3(3.7, -0.81, -6.93);
                    let b = Batch::new(&fixture.course, &fixture.kit, "low-rise cost");
                    let build = if tank { model_with_tank } else { model };
                    let size = build(&b, p, yaw, kind, w, d, n, h, seed).unwrap();
                    assert_eq!((size.x, size.z), (w, d));
                    let count = inspect(b, p, yaw, size, kind, h / n as f64);
                    println!("{kind:?} tank={tank} {w}x{d} floors={n} height={h} seed={seed} triangles={count}");
                    assert_eq!(count, triangles);
                }
            }
        }
    }

    #[test]
    fn one_skin_per_batch_and_reproducible_seed() {
        let fixture = batch();
        let p = v3(-8., 0., 13.);
        let build = |seed: u32| {
            let b = Batch::new(&fixture.course, &fixture.kit, "low-rise grouping");
            let glass = finishes(&b).glass;
            for i in 0..2 {
                let at = v3(p.x + 12. * i as f64, p.y, p.z);
                model(&b, at, 0., Kind::Brick, 9., 12., 4, 11.6, seed + i).unwrap();
            }
            let out = b.finish();
            let list: Vec<_> = out.draws.iter().filter(|d| d.material == glass).collect();
            assert_eq!(list.len(), 1);
            let wall = facade_sites::masonry(&fixture.kit);
            assert_eq!(out.draws.iter().filter(|d| d.material == wall).count(), 1);
            let outer = &out.draws.iter().find(|d| d.material == wall).unwrap().instances;
            assert_eq!(outer.len(), 2);
            assert_ne!(outer[0].color, outer[1].color);
            let material = fixture.kit.material(glass);
            assert!(material.map.is_some() && !material.transparent);
            list[0].instances.clone()
        };
        let first = build(17);
        let count = fixture.kit.names().len();
        assert!(!first.is_empty());
        assert_eq!(first, build(17));
        assert_ne!(first, build(18));
        assert_eq!(fixture.kit.names().len(), count);
    }
    fn check_skin(g: &Geometry, w: f64, d: f64) {
        assert!(g.has.uv && !g.has.color);
        let mut faces = [false; 4];
        for v in &g.vertices {
            let [x, y, z] = v.position.map(f64::from);
            let [nx, _, nz] = v.normal;
            let (index, distance, u) = if nz > 0.99 {
                (0, z - d / 2., d + x + w / 2.)
            } else if nx > 0.99 {
                (1, x - w / 2., d + w + d / 2. - z)
            } else if nz < -0.99 {
                (2, z + d / 2., 2. * d + w + w / 2. - x)
            } else {
                assert!(nx < -0.99);
                (3, x + w / 2., z + d / 2.)
            };
            faces[index] = true;
            assert!(distance.abs() < 2e-6);
            assert!((v.uv[0] as f64 - u).abs() < 1e-5);
            assert_eq!(v.uv[1] as f64, y);
        }
        assert!(faces.into_iter().all(|v| v));
    }

    #[test]
    fn skin_sharing_tracks_openings_and_lifetime() {
        let fixture = batch();
        let wall = finishes(&fixture).stone;
        let shop = |w, d, n, h, seed| {
            let b = Batch::new(&fixture.course, &fixture.kit, "skin sharing");
            model(&b, v3(-2., 0., 11.), 0.32, Kind::Shop, w, d, n, h, seed).unwrap();
            let out = b.finish();
            let draw = out.draws.iter().find(|draw| draw.material == wall).unwrap();
            let Shape::Standard(g) = &draw.shape else { panic!("expected a wall") };
            Arc::clone(g)
        };
        let g = shop(12., 16., 4, 14., 0);
        // Four shop bays. The next door position needs a different cut,
        // whereas a different tint and the same door can use the same mesh.
        assert!(Arc::ptr_eq(&g, &shop(12., 16., 4, 14., 4)));
        for other in [
            shop(12., 16., 4, 14., 1),
            shop(12.1, 16., 4, 14., 0),
            shop(12., 16.1, 4, 14., 0),
            shop(12., 16., 4, 14.1, 0),
            shop(12., 16., 5, 14., 0),
        ] {
            assert!(!Arc::ptr_eq(&g, &other));
        }
        let weak = Arc::downgrade(&g);
        drop(g);
        assert!(weak.upgrade().is_none());
        let restored = shop(12., 16., 4, 14., 0);
        check_skin(&restored, 11.41, 14.89);
        let pool = Skins::default();
        let mut key = SkinKey { kind: Kind::Shop, w: 11.41, d: 14.89, height: 14., floors: 4, entrance: 0 };
        for _ in 0..RECENT + 4 {
            assert!(pool.lookup(key, Some(&restored)).is_none());
            key.w += 0.1;
        }
        assert_eq!(pool.0.lock().unwrap().len(), RECENT);
    }
}

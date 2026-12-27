//! The ground before stations on the surface: bus loops, car parks, paved
//! squares and what stands on them.
//!
//! `scripts/seoul/plazas.py` cuts `data/plazas.json` out of OpenStreetMap, tile
//! by tile. Lanes, car parks and squares are where the map has them. The ends
//! of the paving, and every tree, lamp, bowl, shelter and parked car, are
//! estimates after photographs (19709, 19780 and 19782 of Sindun; 19785, 19786
//! and 34521 of Icheon; 19793, 19795 and 34520 of Sejongdaewangneung; 19799 and
//! 19802 of Yeoju; 19767 and 19768 of Gyeonggi Gwangju; 19790 and 23696 of
//! Bubal; for the Suin line 19043 and 34427 of Wolgot, 18703 of Soraepogu, 34424
//! of Incheonnonhyeon, 34420 and 38967 of Yeonsu, 32227 of Songdo, 26497 of
//! Darwol 42903 of Sari, and 25256 and 34421 of Namdong Induspark). Everything lies in map metres, whichever train one came with.
use crate::canvas::{Ink, Pen, canvas_map, css, hex};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::model::{Draw, Instance};
use crate::scene::campus::Floor;
use crate::scene::cityscape::Parking;
use crate::scene::geometry::{Batch, random};
use crate::scene::gyeongan::{GYEONGAN_HALF, gyeongan};
use crate::scene::land::Land;
use crate::scene::seoul_facades::tree;
use crate::scene::stations::plaza_walk::{covered, walks};
use crate::scene::town::{halve, split};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

type Tile = (i32, i32);
type Ring = Vec<[f64; 2]>;
const TILE: f64 = 176.;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Drive,
    Lot,
    /// Yellow line along the edge of a lane.
    Line,
    /// Guiding blocks behind the kerb.
    Tactile,
    /// Grey blocks with a tinge of mauve, darker ones strewn in: Sindun
    /// and Darwol.
    Mauve,
    /// Ochre, brick and grey blocks: Icheon.
    Ochre,
    /// Pale blocks: Yeoju, Gonjiam, Samdong, Wolgot and Sari.
    Pale,
    /// Rose blocks between grey ones: Gyeonggi Gwangju, Bubal, Soraepogu,
    /// Incheonnonhyeon, Yeonsu and Songdo.
    Rose,
    /// Dark slabs crossed by pale bands: Sejongdaewangneung.
    Slate,
    /// Terracotta blocks between crossing bands of grey-brown ones: Namdong
    /// Induspark (25256, 25257 and 34421).
    Brick,
}
impl Kind {
    /// Height over the terrain. Carriageways of the streets lie at 19 cm.
    fn rise(self) -> f64 {
        match self {
            Kind::Drive => 0.17,
            Kind::Lot => 0.15,
            Kind::Line => 0.18,
            Kind::Tactile => 0.292,
            _ => PAVING,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Kind::Drive => "Plaza asphalt",
            Kind::Lot => "Plaza car park",
            Kind::Line => "Plaza line",
            Kind::Tactile => "Plaza guiding blocks",
            Kind::Mauve => "Plaza mauve blocks",
            Kind::Ochre => "Plaza ochre blocks",
            Kind::Pale => "Plaza pale blocks",
            Kind::Rose => "Plaza rose blocks",
            Kind::Slate => "Plaza slate slabs",
            Kind::Brick => "Plaza brick blocks",
        }
    }
    fn material(self) -> Mat {
        match self {
            Kind::Drive => mat("Plaza asphalt"),
            Kind::Lot => mat("Plaza car park"),
            Kind::Line => mat("Plaza line"),
            Kind::Tactile => mat("Plaza guiding blocks"),
            Kind::Mauve => mat("Plaza mauve blocks"),
            Kind::Ochre => mat("Plaza ochre blocks"),
            Kind::Pale => mat("Plaza pale blocks"),
            Kind::Rose => mat("Plaza rose blocks"),
            Kind::Slate => mat("Plaza slate slabs"),
            Kind::Brick => mat("Plaza brick blocks"),
        }
    }
    /// Metres on one picture.
    fn span(self) -> f64 {
        match self {
            Kind::Tactile => 0.6,
            Kind::Slate => 6.,
            _ => 4.,
        }
    }
    /// Later layers are drawn a little nearer, or they flicker from afar.
    fn layer(self) -> f64 {
        match self {
            Kind::Lot => 1.,
            Kind::Drive => 2.,
            Kind::Line | Kind::Tactile => 4.,
            _ => 3.,
        }
    }
    fn draw(self, p: &Pen, size: f64) {
        let m = size / self.span();
        let rng = random(9100. + self as u8 as f64 * 37.);
        let pick = |tones: &[u32]| hex(tones[(rng.next() * tones.len() as f64) as usize]);
        match self {
            Kind::Drive | Kind::Lot => {
                p.set_fill_style(css(if self == Kind::Drive { "#55575a" } else { "#616366" }));
                p.fill_rect(0., 0., size, size);
                for _ in 0..26000 {
                    p.set_fill_style(css(["#8b8c8c40", "#2e303338", "#74767840"][(rng.next() * 3.) as usize]));
                    p.fill_rect(rng.next() * size, rng.next() * size, 2., 2.);
                }
            }
            Kind::Line => {
                p.set_fill_style(css("#d9a72e"));
                p.fill_rect(0., 0., size, size);
            }
            Kind::Tactile => {
                p.set_fill_style(css("#d7952c"));
                p.fill_rect(0., 0., size, size);
                p.set_fill_style(css("#b97c22"));
                for i in 0..2 {
                    let at = i as f64 * size / 2.;
                    p.fill_rect(at, 0., 2., size);
                    p.fill_rect(0., at, size, 2.);
                }
                p.set_fill_style(css("#e9b04c"));
                for i in 0..12 {
                    for j in 0..12 {
                        let s = size / 12.;
                        p.fill_rect((i as f64 + 0.3) * s, (j as f64 + 0.3) * s, s * 0.4, s * 0.4);
                    }
                }
            }
            Kind::Slate => {
                blocks(p, m, [0.6, 0.3], 0x55585a, |_, _| pick(&[0x7a7d7f, 0x727577, 0x828586, 0x6c6f72]));
                // Pale bands across the slabs, both ways.
                for (at, wide) in [(1.2, 0.3), (4.2, 0.3)] {
                    for k in 0..20 {
                        p.set_fill_style(pick(&[0xb9bab6, 0xc3c3be, 0xafb0ad]));
                        p.fill_rect(at * m, k as f64 * 0.3 * m + 1., wide * m, 0.3 * m - 2.);
                        p.set_fill_style(pick(&[0xb9bab6, 0xc3c3be, 0xafb0ad]));
                        p.fill_rect(k as f64 * 0.3 * m + 1., at * m, 0.3 * m - 2., wide * m);
                    }
                }
            }
            Kind::Mauve => blocks(p, m, [0.2, 0.2], 0x77716f, |_, _| {
                if rng.next() < 0.09 { hex(0x6a6668) } else { pick(&[0x9d9594, 0xa59d9b, 0x958e8f, 0xaca5a1]) }
            }),
            Kind::Pale => blocks(p, m, [0.4, 0.2], 0x8c8a85, |_, _| {
                if rng.next() < 0.05 { hex(0x92908c) } else { pick(&[0xb5b2ab, 0xbdbab3, 0xaeaba5, 0xc3c0b8]) }
            }),
            Kind::Rose => blocks(p, m, [0.2, 0.1], 0x8d807b, |u, _| {
                // A grey band half a metre wide in every four.
                if u > 3.4 { pick(&[0x8f8d8a, 0x989591, 0x868482]) } else { pick(&[0xb39a91, 0xbaa39b, 0xab928a, 0xb8a29a]) }
            }),
            // Along the map, so that the bands cross askew before the station.
            Kind::Brick => blocks(p, m, [0.2, 0.1], 0x86695a, |u, v| {
                if u % 2. > 1.6 || v % 2. > 1.6 { pick(&[0x857971, 0x7d726b, 0x8c8078]) } else { pick(&[0xb9876c, 0xc18f74, 0xb07e64, 0xbd8a68]) }
            }),
            Kind::Ochre => blocks(p, m, [0.2, 0.1], 0x857769, |u, v| {
                let far = js::abs(v - 2.) + js::abs(u - 2.) * 0.35;
                if far < 0.75 {
                    pick(&[0xb07465, 0xa86d5f, 0xb87d6d])
                } else if far < 0.95 {
                    pick(&[0x918f8b, 0x9a9893])
                } else {
                    pick(&[0xbfa684, 0xb89f7d, 0xc7b08f, 0xb09876])
                }
            }),
        }
        if self.rise() == PAVING {
            for _ in 0..2400 {
                p.set_fill_style(css(if rng.next() > 0.5 { "#ffffff14" } else { "#0000001c" }));
                let r = 1. + rng.next() * 5.;
                p.fill_rect(rng.next() * size, rng.next() * size, r, r * 0.7);
            }
        }
    }
}
/// Blocks in stretcher bond over a joint colour. `tone` gets the middle in metres.
fn blocks(p: &Pen, m: f64, [long, wide]: [f64; 2], joint: u32, tone: impl Fn(f64, f64) -> Ink) {
    p.set_fill_style(hex(joint));
    p.fill_rect(0., 0., 6. * m, 6. * m);
    let (rows, columns) = ((6. / wide) as i32, (6. / long) as i32);
    for j in 0..rows {
        let shift = if long > wide && j % 2 == 1 { 0.5 } else { 0. };
        for i in -1..columns {
            let (x, y) = ((i as f64 + shift) * long, j as f64 * wide);
            p.set_fill_style(tone(x + long / 2., y + wide / 2.));
            p.fill_rect(x * m + 0.8, y * m + 0.8, long * m - 1.6, wide * m - 1.6);
        }
    }
}
const PAVING: f64 = 0.28;

/// One city tile, in map metres.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Plaza {
    /// The outer ring first, then the holes.
    ground: Vec<(Kind, Vec<Ring>)>,
    kerbs: Vec<[f64; 4]>,
    /// Position, direction and whether a round bench runs about the trunk.
    trees: Vec<[f64; 4]>,
    lamps: Vec<[f64; 3]>,
    bowls: Vec<[f64; 3]>,
    /// Middle, direction, length, width and height.
    shelters: Vec<[f64; 6]>,
    /// Middle, direction away from the aisle and the car in it, 0 for none.
    stalls: Vec<[f64; 4]>,
}
static PLAZAS: LazyLock<HashMap<Tile, Plaza>> = LazyLock::new(|| {
    let list: HashMap<String, Plaza> = serde_json::from_str(include_str!("../../data/plazas.json")).unwrap();
    let key = |k: String| {
        let (i, j) = k.split_once(',').unwrap();
        (i.parse().unwrap(), j.parse().unwrap())
    };
    list.into_iter().map(|(k, p)| (key(k), p)).collect()
});

/// Whether a tile holds any of it. Some have no house of their own.
pub fn has(tile: Tile) -> bool {
    PLAZAS.contains_key(&tile)
}
/// The terrain, or the slope beside the cutting of Sindun that covers it.
struct Ground<'a> {
    land: &'a dyn Land,
    course: &'a crate::course::Course,
}
impl Ground<'_> {
    fn lawn(&self, x: f64, z: f64) -> Option<f64> {
        super::sindun::lawn(self.course, |x, z| self.land.ground(x, z), x, z)
    }
    fn ground(&self, x: f64, z: f64) -> f64 {
        let y = self.land.ground(x, z);
        self.lawn(x, z).map_or(y, |lawn| js::max(y, lawn))
    }
}
/// Cuts a polygon on a grid of 4 m, for slopes that the terrain does not know.
fn chop(polygon: Ring) -> Vec<Ring> {
    let mut pieces = vec![polygon];
    for axis in [|p: [f64; 2]| p[0], |p: [f64; 2]| p[1]] {
        let along = pieces.iter().flatten().map(|p| axis(*p));
        let (low, high) = along.fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (js::min(l, v), js::max(h, v)));
        let mut k = (js::floor(low / 4.) + 1.) * 4.;
        while k < high {
            pieces = pieces.iter().flat_map(|p| halve(p, axis, k)).filter(|p| p.len() > 2).collect();
            k += 4.;
        }
    }
    pieces
}

fn within(ring: &Ring, x: f64, z: f64) -> bool {
    let mut odd = false;
    let mut a = ring[ring.len() - 1];
    for &b in ring {
        if (a[1] > z) != (b[1] > z) && x < a[0] + (z - a[1]) * (b[0] - a[0]) / (b[1] - a[1]) {
            odd = !odd;
        }
        a = b;
    }
    odd
}
/// Whether something `width` metres wide would grow out of a lane or paving.
pub fn paved(x: f64, z: f64, width: f64) -> bool {
    let r = js::min(width / 2., 2.);
    [(0., 0.), (r, 0.), (-r, 0.), (0., r), (0., -r)].into_iter().any(|(u, v)| {
        let (x, z) = (x + u, z + v);
        PLAZAS.get(&((x / TILE).floor() as i32, (z / TILE).floor() as i32)).is_some_and(|p| {
            p.ground.iter().any(|(_, rings)| within(&rings[0], x, z) && !rings[1..].iter().any(|hole| within(hole, x, z)))
        })
    })
}
/// Whether a lane, its line, a guide path, a trunk, a lamp or a bowl is here.
#[cfg(test)]
pub(crate) fn in_use(x: f64, z: f64) -> bool {
    let near = |u: f64, v: f64, r: f64| js::hypot(&[u - x, v - z]) < r;
    PLAZAS.values().any(|p| {
        p.trees.iter().any(|t| near(t[0], t[1], 0.75))
            || p.bowls.iter().any(|t| near(t[0], t[1], 0.7))
            || p.lamps.iter().any(|t| near(t[0], t[1], 0.2))
            || p.ground.iter().any(|(kind, rings)| {
                let used = matches!(kind, Kind::Drive | Kind::Lot | Kind::Line | Kind::Tactile);
                used && within(&rings[0], x, z) && !rings[1..].iter().any(|hole| within(hole, x, z))
            })
    })
}

fn surface(b: &Batch, kind: Kind) -> Mat {
    let key = kind.material();
    if !b.kit.has(key) {
        let size = if kind == Kind::Line { 8. } else if kind == Kind::Tactile { 256. } else { 1024. };
        let map = canvas_map(size, size, |p, w, _| kind.draw(p, w));
        let layer = kind.layer();
        let roughness = if kind == Kind::Line { 0.6 } else { 0.9 };
        b.kit.set(kind.name(), Material {
            map: Some(Arc::new(map.repeating())),
            roughness,
            polygon_offset: Some([-layer, -4. * layer]),
            ..Material::standard()
        });
    }
    key
}

pub fn plaza(b: &Batch, land: &dyn Land, floor: Floor, tile: Tile, park: Parking) {
    let Some(plaza) = PLAZAS.get(&tile) else { return };
    let land = &Ground { land, course: &b.course };
    lay(b, plaza, land, floor);
    // 보평역 앞에서는 지도의 포장이 경안천의 물속까지 이어진다. 물에 잠기는 자리에는 아무것도 세우지 않는다.
    let wet = |x: f64, z: f64| gyeongan(x, z).is_some_and(|s| s.away < GYEONGAN_HALF + 12. && land.ground(x, z) < s.stage + 0.3);
    let clear = |x: f64, z: f64, r: f64| floor(x, z, r, r, 0.) <= land.ground(x, z) - 0.25 && !wet(x, z);
    for &[x, z, u, v] in &plaza.kerbs {
        let (mx, mz, long) = ((x + u) / 2., (z + v) / 2., js::hypot(&[u - x, v - z]));
        if !clear(mx, mz, 1.) {
            continue;
        }
        let foot = |x: f64, z: f64| v3(x, land.ground(x, z), z);
        bar(b, Mat::BASE, [foot(x, z), foot(u, v)], 0.09, [0., PAVING + 0.02], 0xb9b7b0);
    }
    for &[x, z, angle, car] in &plaza.stalls {
        if !clear(x, z, 4.) {
            continue;
        }
        let (c, s) = (js::cos(angle), js::sin(angle));
        for side in [-1.25, 1.25] {
            let p = |u: f64| {
                let (px, pz) = (x + c * u - s * side, z + s * u + c * side);
                v3(px, land.ground(px, pz), pz)
            };
            bar(b, Mat::PAINT, [p(-2.45), p(2.45)], 0.05, [0.162, 0.162], 0xdedfda);
        }
        if car > 0. {
            const TONES: [u32; 8] = [0xe9eae8, 0xe4e6e5, 0x2b2d30, 0x8f9498, 0xb9bdc0, 0x3c4654, 0x55595d, 0x7a2c2a];
            let turn = if car % 3. == 0. { 1. } else { -1. };
            let yaw = js::atan2(c * turn, s * turn);
            park(b, x, land.ground(x, z) + 0.15, z, yaw, TONES[(car as usize - 1) % 8], car as u32 % 2 == 0);
        }
    }
    let spots = |list: &'static [[f64; 3]], r: f64| list.iter().filter(move |p| clear(p[0], p[1], r) && !covered(p[0], p[1], r));
    for &[x, z, angle] in spots(&plaza.lamps, 1.) {
        lamp(b, v3(x, land.ground(x, z) + PAVING, z), angle);
    }
    for &[x, z, _] in spots(&plaza.bowls, 1.) {
        bowl(b, v3(x, land.ground(x, z) + PAVING, z));
    }
    for &[x, z, angle, bench] in plaza.trees.iter().filter(|p| clear(p[0], p[1], 2.) && !covered(p[0], p[1], 1.)) {
        planted(b, v3(x, land.ground(x, z) + PAVING, z), angle, bench > 0.);
    }
    for &[x, z, angle, long, wide, high] in &plaza.shelters {
        shelter(b, land, [x, z, angle], [long, wide, high]);
    }
    walks(b, |x, z| tile == ((x / TILE).floor() as i32, (z / TILE).floor() as i32), |x, z| land.ground(x, z) + PAVING);
}

/// A strip between two feet, `half` to each side, with its sides from `low` up.
fn bar(b: &Batch, key: Mat, [p, q]: [Vector3; 2], half: f64, [low, top]: [f64; 2], tone: u32) {
    let long = js::hypot(&[q.x - p.x, q.z - p.z]);
    if long < 0.05 {
        return;
    }
    let (nx, nz) = ((q.z - p.z) / long * half, -(q.x - p.x) / long * half);
    let at = |o: &Vector3, side: f64, h: f64| v3(o.x + nx * side, o.y + h, o.z + nz * side);
    b.quad(key, at(&p, -1., top), at(&q, -1., top), at(&q, 1., top), at(&p, 1., top), tone, 1.6);
    if top > low {
        b.quad(key, at(&p, -1., low), at(&q, -1., low), at(&q, -1., top), at(&p, -1., top), tone, 1.6);
        b.quad(key, at(&q, 1., low), at(&p, 1., low), at(&p, 1., top), at(&q, 1., top), tone, 1.6);
    }
}

fn lay(b: &Batch, plaza: &Plaza, land: &Ground, floor: Floor) {
    let mut sheets: Vec<(Kind, Geometry)> = vec![];
    for (kind, rings) in &plaza.ground {
        let at = sheets.iter().position(|s| s.0 == *kind).unwrap_or_else(|| {
            sheets.push((*kind, Geometry { has: Has { normal: true, uv: true, color: false }, ..Geometry::default() }));
            sheets.len() - 1
        });
        let g = &mut sheets[at].1;
        let (span, rise) = (kind.span(), kind.rise());
        // Texture coordinates start near the tile: far out an f32 is too coarse.
        let origin = rings[0][0].map(|v| js::floor(v / span) * span);
        let slope = rings[0].iter().any(|p| land.lawn(p[0], p[1]).is_some());
        for polygon in split(rings).into_iter().flat_map(|p| if slope { chop(p) } else { vec![p] }) {
            let n = polygon.len();
            let area: f64 = (0..n).map(|i| {
                let (p, q) = (polygon[i], polygon[(i + 1) % n]);
                p[0] * q[1] - q[0] * p[1]
            }).sum();
            let [x, z] = [0, 1].map(|k| polygon.iter().map(|p| p[k]).sum::<f64>() / n as f64);
            // Nothing covers the mouth of a tunnel or an open cutting.
            if area.abs() < 0.002 || floor(x, z, 1., 1., 0.) > land.ground(x, z) - 0.25 {
                continue;
            }
            let first = g.vertices.len() as u32;
            for p in &polygon {
                let uv = [(p[0] - origin[0]) / span, (p[1] - origin[1]) / span];
                g.vertices.push(Vertex::at([p[0], land.ground(p[0], p[1]) + rise, p[1]], uv));
            }
            for i in 1..n as u32 - 1 {
                // Seen from above, a positive area runs clockwise.
                let (p, q) = if area > 0. { (first + i + 1, first + i) } else { (first + i, first + i + 1) };
                g.indices.extend([first, p, q]);
            }
        }
    }
    for (kind, geometry) in sheets {
        if geometry.indices.is_empty() {
            continue;
        }
        let shape = Arc::new(geometry.compute_vertex_normals().bound());
        let mut draw = Draw::instanced(&shape, surface(b, kind), vec![Instance::new(&Matrix4::new(), color(0xffffff).to_array())]);
        draw.receive_shadow = true;
        b.push(draw);
    }
}

static ROUND: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 14.]).bound()));
static BOWL: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.2, 1., 16.]).bound()));
static BUSH: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(SphereGeometry(&[0.5, 10., 7.]).bound()));

/// Dark post with an arm to each side (19785 and 19786).
fn lamp(b: &Batch, p: Vector3, angle: f64) {
    let top = 7.2;
    let dark = 0x4b5053;
    b.solid(&ROUND, Mat::BASE, p.x, p.y + 0.18, p.z, 0.34, 0.36, 0.34, dark, 0.);
    b.solid(&ROUND, Mat::BASE, p.x, p.y + top / 2., p.z, 0.14, top, 0.14, dark, 0.);
    let (c, s) = (-js::sin(angle), js::cos(angle));
    for side in [-1., 1.] {
        let at = |u: f64, h: f64| v3(p.x + c * u * side, p.y + h, p.z + s * u * side);
        b.rod(Mat::BASE, at(0., top - 0.5), at(1.25, top), 0.045, dark, 0.);
        let yaw = -js::atan2(s, c);
        for (key, h, [w, tall, d], tone) in [(Mat::BASE, top + 0.05, [0.75, 0.09, 0.26], dark), (Mat::LAMP, top - 0.005, [0.55, 0.02, 0.18], 0xfff4dc)] {
            let head = at(1.45, h);
            b.block(key, head.x, head.y, head.z, w, tall, d, tone, yaw);
        }
    }
}
/// Bronze bowl of flowers on a short stem (19780 and 19782).
fn bowl(b: &Batch, p: Vector3) {
    let rng = random(p.x * 131. + p.z * 977.);
    b.solid(&ROUND, Mat::BASE, p.x, p.y + 0.06, p.z, 0.6, 0.12, 0.6, 0x6d5644, 0.);
    b.solid(&BOWL, Mat::BASE, p.x, p.y + 0.4, p.z, 1.25, 0.6, 1.25, 0x86684f, 0.);
    b.solid(&BUSH, Mat::BASE, p.x, p.y + 0.72, p.z, 1.1, 0.5, 1.1, 0x4f6d38, 0.);
    let bloom = [0xb8405c, 0xc65a7c, 0xd4a23a, 0x8d57a2][(rng.next() * 4.) as usize];
    for i in 0..10 {
        let (a, r) = (i as f64 * 2.4, 0.12 + 0.036 * i as f64);
        b.solid(&BUSH, Mat::BASE, p.x + js::cos(a) * r, p.y + 0.97 - r * 0.35, p.z + js::sin(a) * r, 0.15, 0.13, 0.15, bloom, 0.);
    }
}
/// Young tree in a square pit, on four props or inside a round bench.
fn planted(b: &Batch, p: Vector3, angle: f64, bench: bool) {
    let rng = random(p.x * 211. + p.z * 1319.);
    b.block(Mat::CEMENT, p.x, p.y + 0.01, p.z, 1.5, 0.06, 1.5, 0xa9a69e, -angle);
    b.block(Mat::BASE, p.x, p.y + 0.02, p.z, 1.2, 0.06, 1.2, 0x4b4138, -angle);
    let height = 4.8 + rng.next() * 2.2;
    tree(b, p.x, p.y, p.z, height, &rng, height * 0.62, false);
    let ring = |r: f64, h: f64, i: usize, n: usize| {
        let a = angle + i as f64 * js::PI * 2. / n as f64;
        v3(p.x + js::cos(a) * r, p.y + h, p.z + js::sin(a) * r)
    };
    if bench {
        for i in 0..10 {
            for r in [0.95, 1.12, 1.29] {
                b.rod(Mat::BASE, ring(r, 0.43, i, 10), ring(r, 0.43, i + 1, 10), 0.07, 0x8a6244, 0.);
            }
            if i % 2 == 0 {
                b.rod(Mat::STEEL, ring(1.12, 0., i, 10), ring(1.12, 0.4, i, 10), 0.03, 0x4b5053, 0.);
            }
        }
    } else {
        for i in 0..4 {
            b.rod(Mat::BASE, ring(0.72, 0., i, 4), ring(0.12, 1.5, i, 4), 0.035, 0x8d7355, 0.);
        }
    }
}
/// Dark flat roof on two rows of posts, with a bench under it (19709 and 23696).
fn shelter(b: &Batch, land: &Ground, [x, z, angle]: [f64; 3], [long, wide, high]: [f64; 3]) {
    let y = land.ground(x, z) + PAVING;
    if !y.is_finite() {
        return;
    }
    let (c, s) = (js::cos(angle), js::sin(angle));
    let at = |u: f64, v: f64| (x + c * u - s * v, z + s * u + c * v);
    let part = |key: Mat, u: f64, v: f64, h: f64, [w, tall, d]: [f64; 3], tone: u32| {
        let (px, pz) = at(u, v);
        b.block(key, px, y + h, pz, w, tall, d, tone, -angle);
    };
    let dark = 0x43474b;
    part(Mat::PAINT, 0., 0., high + 0.12, [long + 0.8, 0.1, wide + 0.7], 0x4b4f53);
    for v in [-wide / 2., wide / 2.] {
        part(Mat::PAINT, 0., v, high - 0.02, [long + 0.6, 0.18, 0.1], dark);
    }
    let bays = js::max(1., js::round(long / 4.));
    for i in js::range_to(0., bays) {
        let u = (long - 0.3) * (i / bays - 0.5);
        part(Mat::PAINT, u, 0., high - 0.02, [0.1, 0.14, wide], dark);
        for v in [-wide / 2., wide / 2.] {
            let (px, pz) = at(u, v);
            let foot = land.ground(px, pz) + PAVING - 0.05 - y;
            b.solid(&ROUND, Mat::PAINT, px, y + (foot + high) / 2., pz, 0.16, high - foot, 0.16, dark, 0.);
        }
        if i > 0. {
            let u = u - (long - 0.3) / bays / 2.;
            part(Mat::LAMP, u, 0., high + 0.04, [1.2, 0.04, 0.12], 0xf4f3e8);
            // Glass at the back in a dark frame, one bay in four left open and
            // a lit poster in the next (19767, 19691, 19316 and 23695).
            let pane = (long - 0.3) / bays - 0.2;
            if i % 4. != 3. {
                for h in [0.35, 2.35] {
                    part(Mat::PAINT, u, -wide / 2., h, [pane + 0.1, 0.07, 0.05], dark);
                }
                if i % 4. == 0. {
                    part(Mat::PAINT, u, -wide / 2., 1.35, [1.36, 1.94, 0.12], dark);
                    for o in [-0.066, 0.066] {
                        part(Mat::LIGHT, u, -wide / 2. + o, 1.35, [1.2, 1.76, 0.01], 0xc9d3d6);
                    }
                } else {
                    part(Mat::GLASS, u, -wide / 2., 1.35, [pane, 1.94, 0.02], 0xb9cdd0);
                }
            }
            // Benches in every other bay, back to the poster side.
            if i % 2. == 1. {
                part(Mat::BASE, u, -wide / 2. + 0.55, 0.45, [1.9, 0.06, 0.42], 0x8f6a4b);
                for e in [-0.75, 0.75] {
                    part(Mat::STEEL, u + e, -wide / 2. + 0.55, 0.21, [0.07, 0.42, 0.36], dark);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plaza_data_lies_in_its_tiles() {
        assert!(PLAZAS.len() > 20);
        for (&(i, j), p) in PLAZAS.iter() {
            let (x, z) = (i as f64 * TILE, j as f64 * TILE);
            for (kind, rings) in &p.ground {
                for q in rings.iter().flatten() {
                    assert!(q[0] > x - 0.1 && q[0] < x + TILE + 0.1 && q[1] > z - 0.1 && q[1] < z + TILE + 0.1, "{kind:?} {q:?} in {i},{j}");
                }
                assert!(rings.iter().all(|r| r.len() > 2), "{kind:?} in {i},{j}");
            }
        }
    }
    #[test]
    fn nothing_grows_on_the_lanes_of_icheon() {
        assert!(paved(41045., 33420., 1.) && !paved(41045., 33470., 1.));
    }
    /// The way out of each of these stations stays free of trees and lamps.
    #[test]
    fn the_doors_stay_free() {
        use crate::scene::subway_entrances::entrances;
        for e in entrances() {
            let (s, c) = (js::sin(e.yaw), js::cos(e.yaw));
            for v in [2., 4., 6.] {
                let (x, z) = (e.x - s * v, e.z - c * v);
                for p in PLAZAS.values() {
                    let things = p.trees.iter().map(|t| [t[0], t[1]]).chain(p.lamps.iter().chain(&p.bowls).map(|t| [t[0], t[1]]));
                    for t in things {
                        assert!(js::hypot(&[t[0] - x, t[1] - z]) > 1.5, "{} {t:?}", e.station);
                    }
                }
            }
        }
    }
}

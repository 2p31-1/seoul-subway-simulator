//! Geometry for a moving window of the native simulator. Distances are
//! metres along the exported running rail. Objects use the same Seoul
//! projection as scripts/seoul, so changing direction does not move the city.
use crate::{Frame, Mesh, Route, Stop};
use flate2::read::GzDecoder;
use glam::Vec3;
use serde::{
    Deserialize, Deserializer,
    de::{IgnoredAny, SeqAccess, Visitor},
};
use std::{collections::HashMap, fmt, io::Read, sync::OnceLock};

mod airport_t1;
mod airport_t2;
mod anyang;
mod apartment_design;
mod apartment_sites;
mod bokjeong;
mod bubal;
mod cheongdam;
mod dangsan;
mod distant_city;
mod dobong_banks;
mod dongho;
mod dongjak;
mod dongjak_bridge;
mod door_motion;
pub(crate) use door_motion::DoorMotion;
mod enclosed_shed;
mod facades;
#[cfg(test)]
mod footprint_audit;
mod gangnam_dx;
mod gapyeong;
mod geomdan;
mod gojan;
mod guro_depot;
mod guro_junction;
mod gyeyang;
mod han_rail;
mod han_revetment;
mod hanyang;
mod icheon;
mod incheon_skylight;
mod jamsil;
mod jayang;
mod k12_anyang;
mod k12_branch;
mod k12_bucheon;
mod k12_central;
mod k12_central_runs;
mod k12_cheonan;
mod k12_dobong;
mod k12_eulji;
mod k12_gangnam;
mod k12_gyeongbu_runs;
mod k12_hongdae;
mod k12_incheon;
mod k12_incheon_runs;
mod k12_north;
mod k12_north_runs;
mod k12_sadang;
mod k12_south_runs;
mod k12_suwon;
mod k12_yongsan;
mod k1_dongdaemun;
mod k1_dongmyo;
mod k1_exterior;
mod k1_gyeongin;
mod k1_jonggak;
mod k1_jongno3;
mod k1_sindorim_guro;
mod k2_gangbyeon;
mod k2_guui;
mod k2_jamsillaru;
mod k2_konkuk;
#[cfg(test)]
mod k2_konkuk_tests;
mod k2_seongsu_streets;
mod k2_sindaebang_guro;
mod k2_sinjeong;
mod k2_ttukseom;
mod k2_west_canopy;
mod k2_yongdap;
mod k3_anguk;
mod k3_chungmuro;
mod k3_garak;
mod k3_gyeongbokgung;
mod k3_wondang;
mod k4_changdong;
mod k4_daylight;
mod k4_north;
mod k4_twist;
mod k4_twist_finish;
mod k5_banghwa;
mod k5_glass;
mod k5_gwanghwamun;
mod k6_eungam;
mod k6_hangangjin;
mod k6_lights;
mod k6_sinnae;
mod k6_vault;
mod k7_gasan;
mod k7_jangam;
mod k7_seoknam;
mod k8_aisle;
mod k8_lights;
mod k8_screens;
mod k8_tactile;
mod k9_songpa;
mod kj_hoeryong_city_hall;
mod kj_skylight;
mod korail_led;
mod korail_signs;
mod light_rail_halls;
mod maglev;
mod maglev_t1;
mod midrise_windows;
mod noise;
mod noryangjin_market;
mod oksu;
mod oksu_exterior;
mod parked;
mod platform_doors;
#[cfg(test)]
mod station_art_tests;
pub(crate) use platform_doors::leaves as platform_leaves;
pub(crate) mod road_car;
pub(crate) mod road_traffic;
mod rooftops;
mod samdong;
mod sari;
mod seated;
mod seobinggo;
mod seongsu;
mod seongsu_blocks;
mod seonyudo;
mod shopfronts;
mod sinchon;
mod solan;
mod sorae;
#[cfg(test)]
mod south_tests;
mod stop_target;
#[cfg(test)]
mod stream_tests;
mod street_finish;
mod street_furniture;
mod street_trees;
pub(crate) mod street_walkers;
mod suseo;
mod tactile;
mod ttukseom;
mod yangsu;
mod yard_track;
mod yeoju;
mod yeongjong;
mod yeouido;
mod yeouido_park;
mod yeouinaru;

type Cell = (i32, i32);
type Rows<const N: usize> = HashMap<String, Vec<Row<N>>>;
const LIT: u32 = 0x1000000;
const REFLECT: u32 = 0x2000000;
const GRAIN: u32 = 0x4000000;
// A window combines the reflective flag with a patterned interior.
const WINDOW: u32 = GRAIN | REFLECT;
// Office glazing, chosen from the building's style rather than a shader
// hash. Like WINDOW it is reflective, and LIT still marks a ribbon (11).
// WINDOW | 8 would be 14, the paving flag, so 10 and 11 are used; no other
// material takes them.
const OFFICE_WINDOW: u32 = 0x0a000000;
const ASPHALT: u32 = 0x0c000000;
const GROUND: u32 = 0x10000000;
const LEAVES: u32 = 0x20000000;
// Bit 6 selects the material array; low bits index the build.rs pairs.
const GRANITE: u32 = 0x40000000;
const TILE: u32 = 0x41000000;
const CAST: u32 = 0x42000000;
// 0x43 is reserved for the transparent pass.
const BALLAST: u32 = 0x44000000;
const SLAB: u32 = 0x45000000;
// The two low flag bits select a tree image when bit 7 is set.
const TREE: u32 = 0x80000000;
const CONCRETE: u32 = 0x9e9d95;
const STEEL: u32 = 0x767f7d;
const INNER_RAIL: f32 = 1.435 / 2.;
const RAIL_HEAD: f32 = 0.07;
const TIE_PITCH: f32 = 0.64;

// Keep only the leading numeric fields. In particular, don't materialise
// 29 MB of street JSON, including names and turn metadata, as a DOM.
struct Row<const N: usize>([f32; N]);
impl<'de, const N: usize> Deserialize<'de> for Row<N> {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        struct Prefix<const K: usize>;
        impl<'de, const K: usize> Visitor<'de> for Prefix<K> {
            type Value = Row<K>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "map feature row")
            }
            fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<Self::Value, S::Error> {
                let mut v = [0.; K];
                for n in &mut v {
                    let Some(x) = seq.next_element::<f32>()? else {
                        return Ok(Row(v));
                    };
                    *n = x;
                }
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(Row(v))
            }
        }
        de.deserialize_seq(Prefix::<N>)
    }
}

fn bytes(name: &str) -> Vec<u8> {
    let load = || -> std::io::Result<Vec<u8>> {
        let data = std::fs::read(crate::data_path(name))?;
        let mut out = Vec::new();
        GzDecoder::new(&data[..]).read_to_end(&mut out)?;
        Ok(out)
    };
    load().unwrap_or_else(|e| {
        eprintln!("{name}: {e}");
        Vec::new()
    })
}
fn read<T: serde::de::DeserializeOwned + Default>(name: &str) -> T {
    serde_json::from_slice(&bytes(name)).unwrap_or_else(|e| {
        eprintln!("{name}: {e}");
        T::default()
    })
}
fn cell(k: &str) -> Option<Cell> {
    let (a, b) = k.split_once(',')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}
fn index<T>(src: HashMap<String, T>) -> HashMap<Cell, T> {
    src.into_iter()
        .filter_map(|(k, v)| Some((cell(&k)?, v)))
        .collect()
}
fn tile(x: f32, z: f32) -> Cell {
    ((x / 250.).floor() as i32, (z / 250.).floor() as i32)
}

// The 16 m land-cover map sees bridge decks as dry land. Use the vector
// shore instead, retaining inner rings (including Nodeulseom). Bins allow
// parity and local bank height queries without scanning the whole Han.
#[derive(Default)]
struct River {
    rows: HashMap<i32, Vec<[f32; 4]>>,
    shore: HashMap<Cell, Vec<[f32; 4]>>,
}
impl River {
    fn load() -> Self {
        type Rings = Vec<Vec<Vec<[f32; 2]>>>;
        let mut map: HashMap<String, HashMap<String, Rings>> = read("seoul-han-water.bin");
        let mut out = Self::default();
        if let Some(polys) = map.get_mut("han").and_then(|h| h.remove("banks")) {
            for ring in polys.into_iter().flatten() {
                for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                    let edge = [a[0], a[1], b[0], b[1]];
                    let x0 = a[0].min(b[0]);
                    let x1 = a[0].max(b[0]);
                    let z0 = a[1].min(b[1]);
                    let z1 = a[1].max(b[1]);
                    for j in (z0 / 32.).floor() as i32..=(z1 / 32.).floor() as i32 {
                        out.rows.entry(j).or_default().push(edge);
                    }
                    for i in ((x0 - 95.) / 96.).floor() as i32..=((x1 + 95.) / 96.).floor() as i32 {
                        for j in
                            ((z0 - 95.) / 96.).floor() as i32..=((z1 + 95.) / 96.).floor() as i32
                        {
                            out.shore.entry((i, j)).or_default().push(edge);
                        }
                    }
                }
            }
        }
        out
    }
    fn wet(&self, x: f32, z: f32) -> bool {
        let Some(edges) = self.rows.get(&((z / 32.).floor() as i32)) else {
            return false;
        };
        let mut inside = false;
        for &[a, b, u, v] in edges {
            if (b > z) != (v > z) && x < a + (u - a) * (z - b) / (v - b) {
                inside = !inside
            }
        }
        inside
    }
    fn distance(&self, x: f32, z: f32) -> f32 {
        let key = ((x / 96.).floor() as i32, (z / 96.).floor() as i32);
        let Some(edges) = self.shore.get(&key) else {
            return 96.;
        };
        let mut best = 96.0f32.powi(2);
        for &[a, b, u, v] in edges {
            let (dx, dz) = (u - a, v - b);
            let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz).max(0.01)).clamp(0., 1.);
            best = best.min((a + dx * t - x).powi(2) + (b + dz * t - z).powi(2))
        }
        best.sqrt()
    }
}

#[derive(Default)]
struct Atlas {
    river: River,
    terrain: HashMap<Cell, Vec<i16>>,
    hills: HashMap<Cell, Vec<u16>>,
    cover: HashMap<Cell, Vec<u8>>,
    buildings: HashMap<Cell, Vec<Row<8>>>,
    distant: distant_city::Skyline,
    roads: HashMap<Cell, Vec<Row<16>>>,
    seongsu: k2_seongsu_streets::Streets,
    yards: HashMap<Cell, Vec<Row<4>>>,
}
impl Atlas {
    fn load() -> Self {
        let mut a = Self {
            river: River::load(),
            terrain: index(read("seoul-dem.bin")),
            ..Default::default()
        };
        // scripts/seoul/hills.py exports the 128 m apron around the DEM.
        for row in bytes("seoul-hills.bin").chunks_exact(4 + 33 * 33 * 2) {
            let key = (
                i16::from_le_bytes([row[0], row[1]]) as i32,
                i16::from_le_bytes([row[2], row[3]]) as i32,
            );
            let words = row[4..]
                .chunks_exact(2)
                .map(|v| u16::from_le_bytes([v[0], v[1]]))
                .collect();
            a.hills.insert(key, words);
        }
        // seoul-cover.bin starts with a byte count and a JSON array of
        // keys. Each following block is a 256 x 256 grid of 16 m cells.
        let raw = bytes("seoul-cover.bin");
        if let Some(head) = raw.get(..4) {
            let n = u32::from_le_bytes(head.try_into().unwrap()) as usize;
            if let Some(keys) = raw
                .get(4..4 + n)
                .and_then(|s| serde_json::from_slice::<Vec<String>>(s).ok())
            {
                for (name, data) in keys.iter().zip(raw[4 + n..].chunks_exact(65536)) {
                    if let Some(k) = cell(name) {
                        a.cover.insert(k, data.to_vec());
                    }
                }
            }
        }
        for file in ["seoul-buildings.bin", "seoul-infill.bin"] {
            for row in read::<Vec<Row<8>>>(file) {
                a.buildings
                    .entry(tile(row.0[0], row.0[1]))
                    .or_default()
                    .push(row);
            }
        }
        let streets: Result<(Rows<19>, Rows<8>), _> =
            serde_json::from_slice(&bytes("seoul-streets.bin"));
        match streets {
            Ok((roads, towers)) => {
                a.roads = a.seongsu.index(index(roads));
                a.distant = distant_city::index(&a, towers);
            }
            Err(e) => eprintln!("seoul-streets.bin: {e}"),
        }
        a.yards = index(read("seoul-yards.bin"));
        a
    }
    fn cover(&self, x: f32, z: f32) -> u8 {
        let i = (x / 16.).floor() as i32;
        let j = (z / 16.).floor() as i32;
        self.cover
            .get(&(i >> 8, j >> 8))
            .map_or(0, |v| v[((j & 255) * 256 + (i & 255)) as usize])
    }
    fn dem(&self, x: f32, z: f32) -> f32 {
        let x = x / 64.;
        let z = z / 64.;
        let (i, j) = (x.floor() as i32, z.floor() as i32);
        let (u, v) = (x - i as f32, z - j as f32);
        let Some(values) = self.terrain.get(&(i >> 6, j >> 6)) else {
            return 0.;
        };
        let a = ((j & 63) * 65 + (i & 63)) as usize;
        let h = |n: usize| values.get(n).copied().unwrap_or(0) as f32;
        (1. - v) * ((1. - u) * h(a) + u * h(a + 1)) + v * ((1. - u) * h(a + 65) + u * h(a + 66))
    }
}

// A coordinate seed keeps colours, street trees and roof equipment stable
// when the scene window advances or the return service is selected.
fn hash(i: i32, j: i32) -> u32 {
    let mut h = (i as u32).wrapping_mul(0x9e3779b9) ^ (j as u32).wrapping_mul(0x7f4a7c15);
    h = (h ^ (h >> 16)).wrapping_mul(0x85ebca6b);
    h ^ (h >> 13)
}
fn shade(c: u32, k: f32) -> u32 {
    let rgb = |n: u32| ((((c >> n) & 255) as f32 * k).min(255.) as u32) << n;
    rgb(16) | rgb(8) | rgb(0)
}
fn offset(f: Frame) -> f32 {
    f.gap * f.side
}
// The outer pair is always first. Seongsu also boards the two inner lines.
fn track_axis(f: Frame, k: i32) -> f32 {
    match k {
        0 => 0.,
        1 => offset(f),
        2 => f.side * seongsu::split(f),
        _ => offset(f) - f.side * seongsu::split(f),
    }
}
fn axis(f: Frame) -> Vec3 {
    f.at(offset(f) * 0.5, 0., 0.)
}
fn width(f: Frame) -> f32 {
    f.gap * 0.5 + 2.65
}
fn block(m: &mut Mesh, f: Frame, pos: [f32; 3], size: [f32; 3], color: u32) {
    m.cuboid(
        f.at(pos[0], pos[1], pos[2]),
        f.r,
        f.up,
        f.f,
        size.into(),
        color,
    );
}
fn strip(m: &mut Mesh, a: Frame, b: Frame, x: f32, u: f32, y: f32, z: f32, w: f32, h: f32, c: u32) {
    m.quad(
        a.at(x, y, 0.),
        b.at(u, z, 0.),
        b.at(u + w, z + h, 0.),
        a.at(x + w, y + h, 0.),
        c,
    )
}
fn level(m: &mut Mesh, a: Frame, b: Frame, l: f32, r: f32, y: f32, c: u32) {
    strip(m, a, b, l, l, y, y, r - l, 0., c)
}
fn distance2(p: Vec3, x: f32, z: f32) -> f32 {
    (p.x - x).powi(2) + (p.z - z).powi(2)
}

// A detached city is one bounded window, not a rectangle stretching
// from the railway to the eye. Rail clearances still use Land::nearest.
#[derive(Clone, Copy, Default)]
struct City {
    eye: Option<Vec3>,
    buried: bool,
}

impl City {
    // Skyline culling only needs LOD. A detached eye doesn't need to
    // search every rail sample to decide which mesh owns a tower.
    fn lod_distance(self, x: f32, z: f32, rail: impl FnOnce() -> f32) -> f32 {
        self.eye
            .map_or_else(rail, |eye| distance2(eye, x, z).sqrt())
    }

    fn distances(self, land: &Land, x: f32, z: f32) -> (Frame, f32, f32) {
        let (frame, rail) = land.nearest(x, z);
        let lod = self.lod_distance(x, z, || rail);
        // A buried line doesn't reserve a strip of empty land overhead.
        let clearance = if self.buried { f32::INFINITY } else { rail };
        (frame, clearance, lod)
    }
}

#[test]
fn footprint_test_admits_only_blocks_clear_of_every_span() {
    use glam::Vec2;
    // Box/segment distance, including a crossing and an end-on approach.
    let h = Vec2::new(2., 1.);
    assert_eq!(segment_box(Vec2::new(-5., 0.), Vec2::new(5., 0.), h), 0.);
    assert!((segment_box(Vec2::new(5., -9.), Vec2::new(5., 9.), h) - 3.).abs() < 1e-5);
    assert!((segment_box(Vec2::new(5., 4.), Vec2::new(9., 4.), h) - 3f32.hypot(3.)).abs() < 1e-5);

    let atlas = Atlas::default();
    let rail = |x: f32, z: f32, f: Vec3| Frame {
        p: Vec3::new(x, 3., z),
        f,
        r: Vec3::new(f.z, 0., -f.x),
        up: Vec3::Y,
        tunnel: false,
        gap: 4.,
        side: 1.,
        wire: 0.,
        limit: 0.,
        grade: 0.,
    };
    let straight = |extra: Vec<Frame>| Land {
        atlas: &atlas,
        samples: (-6..=6)
            .map(|i| rail(0., i as f32 * 20., Vec3::Z))
            .chain(extra)
            .collect(),
        campus: None,
        konkuk: None,
    };
    let land = straight(Vec::new());
    let x = axis(land.samples[0]).x + 23.3;
    // The Guui case: 31 x 11 m, 23.3 m off the axis, 0.7 m inside the circle.
    // Its 11 m side faces the line: 23.3 - 7.1 leaves 16.2 m against 7.65 m.
    let end_on = [x, 0., 11., 31., 0., 9., 0., 3.];
    let (f, d) = land.nearest(end_on[0], end_on[1]);
    assert!(d < width(f) + 31f32.hypot(11.) * 0.5 + 3.);
    assert!(footprint_clear(&land, &end_on));
    // Broadside, the 31 m wall plus fascia would sit 6.2 m from the axis.
    assert!(!footprint_clear(&land, &[x, 0., 31., 11., 0., 9., 0., 3.]));
    // A junction road beside the far wall still vetoes the same block.
    let junction = straight(vec![rail(x + 8., 0., Vec3::Z)]);
    assert!(!footprint_clear(&junction, &end_on));
    // A sharp bend nearby adds its sagitta to the margin.
    let turn = Vec3::new(0.6, 0., 0.8);
    let bent = straight(vec![rail(axis(land.samples[0]).x + 3., 6., turn)]);
    let tight = [axis(land.samples[0]).x + 15.3, 0., 11., 31., 0., 9., 0., 3.];
    assert!(footprint_clear(&land, &tight));
    assert!(!footprint_clear(&bent, &tight));
}

#[test]
#[ignore = "loads the public Seoul atlas"]
fn guui_block_is_drawn_and_nothing_admitted_reaches_the_envelope() {
    let atlas = Atlas::load();
    let route = Route::catalog()
        .into_iter()
        .find(|r| r.code == "K2" && r.dir == 1)
        .unwrap();
    let stop = route.stops.iter().find(|s| s.code == "213").unwrap();
    let land = Land {
        atlas: &atlas,
        samples: (-20..=20)
            .map(|i| route.sample(stop.d + i as f32 * 20.))
            .collect(),
        campus: None,
        konkuk: None,
    };
    let mut admitted = 0;
    for rows in atlas.buildings.values() {
        for row in rows {
            let r = row.0;
            let (f, d) = land.nearest(r[0], r[1]);
            if d > 120. || d >= width(f) + r[2].hypot(r[3]) * 0.5 + 3. {
                continue;
            }
            if footprint_clear(&land, &r) {
                admitted += 1;
                let (right, fwd) = building_axes(r[4]);
                for s in &land.samples {
                    let c = axis(*s);
                    let local = |p: Vec3| {
                        glam::Vec2::new(
                            (p.x - r[0]) * right.x + (p.z - r[1]) * right.z,
                            (p.x - r[0]) * fwd.x + (p.z - r[1]) * fwd.z,
                        )
                    };
                    let half = glam::Vec2::new(r[2] * 0.5, r[3] * 0.5);
                    let gap = segment_box(local(c - s.f * 12.), local(c + s.f * 12.), half);
                    assert!(gap >= width(*s) + 3. + FASCIA_REACH, "{r:?} {gap}");
                }
            }
        }
    }
    let row = [9374., 3280., 31., 11., -266., 9., 0., 3.];
    assert!(footprint_clear(&land, &row));
    let mut mesh = Mesh::default();
    building_with_clearance(&mut mesh, &land, &row, None, City::default());
    assert!(!mesh.indices.is_empty());
    println!("admitted by the footprint test near 213: {admitted}");
}

#[test]
fn detached_lod_moves_without_moving_rail_clearance() {
    let atlas = Atlas::default();
    let rail = Frame {
        p: Vec3::new(-10000., 3., -10000.),
        f: Vec3::Z,
        r: Vec3::X,
        up: Vec3::Y,
        tunnel: false,
        gap: 4.,
        side: 1.,
        wire: 0.,
        limit: 0.,
        grade: 0.,
    };
    let land = Land {
        atlas: &atlas,
        samples: vec![rail],
        campus: None,
        konkuk: None,
    };
    let eye = rail.p + Vec3::X * 1800.;
    let city = City {
        eye: Some(eye),
        buried: false,
    };
    let building_at = |x, city| {
        let mut mesh = Mesh::default();
        building_with_clearance(
            &mut mesh,
            &land,
            &[x, eye.z, 10., 8., 0., 12., 0., 4.],
            None,
            city,
        );
        mesh.indices.len()
    };
    assert_eq!(building_at(eye.x, City::default()), 0);
    assert!(building_at(eye.x + 24., city) > building_at(eye.x + 350., city));
    assert!(building_at(eye.x + 490., city) > 0);
    assert_eq!(building_at(eye.x + 491., city), 0);
    let beside = City {
        eye: Some(rail.p + Vec3::X * 80.),
        buried: false,
    };
    assert_eq!(building_at(rail.p.x, beside), 0);
    let mut mesh = Mesh::default();
    let mut street = [0.; 16];
    street[..5].copy_from_slice(&[eye.x, eye.z, eye.x, eye.z + 10., 5.]);
    city_road(&mut mesh, &land, &street, City::default());
    assert!(mesh.indices.is_empty());
    city_road(&mut mesh, &land, &street, city);
    assert!(!mesh.indices.is_empty());
    let mut ground = Mesh::default();
    city_terrain(&mut ground, &land, eye, eye + Vec3::splat(32.), city);
    assert!(!ground.indices.is_empty());
}

struct Land<'a> {
    atlas: &'a Atlas,
    samples: Vec<Frame>,
    campus: Option<hanyang::Hill>,
    konkuk: Option<Frame>,
}
impl Land<'_> {
    fn new(route: &Route, samples: Vec<Frame>, start: f32, end: f32) -> Self {
        let mut land = Land {
            atlas: MAP.get_or_init(Atlas::load),
            samples,
            campus: None,
            konkuk: route
                .stops
                .iter()
                .find(|s| route.code == "K2" && s.code == "212")
                .map(|s| route.sample(s.d)),
        };
        let campus = |s: &crate::Stop| {
            s.code == "209" && s.d >= start - 250. && s.d <= end + 250. && route.code == "K2"
        };
        if land.samples.iter().any(|f| !f.tunnel) && route.stops.iter().any(campus) {
            land.campus = Some(hanyang::Hill::new(|x, z| land.coarse_ground(x, z)));
        }
        land
    }
    // Both K2 services share the junction; the Bundang tunnel below it
    // must not inherit surface works from the elevated railway.
    fn seongsu(&self) -> bool {
        self.konkuk.is_some()
            || self
                .samples
                .iter()
                .any(|f| !f.tunnel && k2_seongsu_streets::deck(f.p))
    }
    fn water(&self, x: f32, z: f32) -> bool {
        if let Some(stream) = guro_junction::anyangcheon(x, z) {
            return stream;
        }
        anyang::water(x, z)
            || gapyeong::channel(x, z)
            || yangsu::channel(x, z)
            || self.atlas.river.wet(x, z)
            || (self.atlas.cover(x, z) == 1 && self.atlas.river.distance(x, z) > 64.)
    }
    fn near_siding(&self, p: Vec3, radius: f32) -> bool {
        let (x, z) = tile(p.x, p.z);
        let here = glam::Vec2::new(p.x, p.z);
        for i in x - 1..=x + 1 {
            for j in z - 1..=z + 1 {
                let Some(yard) = self.atlas.yards.get(&(i, j)) else {
                    continue;
                };
                for row in yard {
                    let [a, b, c, d] = row.0;
                    let start = glam::Vec2::new(a, b);
                    let delta = glam::Vec2::new(c, d) - start;
                    let t = ((here - start).dot(delta) / delta.length_squared().max(0.001))
                        .clamp(0., 1.);
                    if (start + delta * t).distance_squared(here) < radius * radius {
                        let (f, dist) = self.nearest((a + c) * 0.5, (b + d) * 0.5);
                        if !f.tunnel && dist >= width(f) + 1.1 {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
    fn wet(&self, f: Frame) -> bool {
        let p = axis(f);
        self.water(p.x, p.z)
            || [15., 35.].into_iter().any(|r| {
                self.water(p.x - r * f.r.x, p.z - r * f.r.z)
                    && self.water(p.x + r * f.r.x, p.z + r * f.r.z)
            })
    }
    fn raised(&self, f: Frame) -> bool {
        if k2_seongsu_streets::deck(f.p)
            || k4_changdong::viaduct(f)
            || (self.konkuk.is_some() && jamsil::approach(f))
        {
            return !f.tunnel;
        }
        let mut grade = self.atlas.dem(f.p.x, f.p.z);
        if let Some(site) = self.konkuk {
            grade = k2_konkuk::street(site, f.p.x, f.p.z, grade);
        }
        !f.tunnel && (f.p.y - grade > 4.35 || self.wet(f))
    }
    fn nearest(&self, x: f32, z: f32) -> (Frame, f32) {
        let mut score = f32::MAX;
        let mut f = self.samples[0];
        for &s in &self.samples {
            let dist = distance2(axis(s), x, z);
            if dist < score {
                score = dist;
                f = s;
            }
        }
        let p = axis(f);
        let t = ((x - p.x) * f.f.x + (z - p.z) * f.f.z).clamp(-12., 12.);
        (f, distance2(p + f.f * t, x, z).sqrt())
    }
    fn ground(&self, x: f32, z: f32) -> f32 {
        if yangsu::channel(x, z) {
            return yangsu::POOL;
        }
        if let Some(y) = anyang::ground(self, x, z) {
            return y;
        }
        if let Some(hill) = &self.campus
            && hanyang::patch(x, z)
        {
            return hill.height(x, z);
        }
        let grade = self.coarse_ground(x, z);
        let grade = guro_depot::ground(x, z, grade);
        let grade = guro_junction::anyangcheon_bed(x, z, grade);
        if let Some(y) = k2_seongsu_streets::ground(x, z, grade)
            && self.seongsu()
        {
            return y;
        }
        if let Some(site) = self.konkuk {
            let grade = jamsil::ground(x, z, grade);
            return k2_konkuk::street(site, x, z, grade);
        }
        let grade = k4_changdong::ground(self, x, z, grade);
        oksu_exterior::ground(self, x, z, grade)
    }
    fn coarse_ground(&self, x: f32, z: f32) -> f32 {
        let (f, dist) = self.nearest(x, z);
        let h = self.atlas.dem(x, z);
        // A wholly underground window has no portal to cut through the
        // DEM. Never pull the street down to the tunnel floor.
        if f.tunnel && self.samples.iter().all(|s| s.tunnel) {
            return h;
        }
        // A portal and a tunnel can coexist in the same streamed window.
        // Preserve a full 32 m terrain-cell diagonal of clearance, so a
        // surface triangle cannot pierce the cab between sampled vertices.
        if f.tunnel && dist < 54. && h < f.p.y + 14.0 {
            return f.p.y - 1.6;
        }
        if self.atlas.river.wet(x, z) {
            return 5.7;
        }
        let bank = self.atlas.river.distance(x, z);
        if bank < 58. {
            let k = ((bank - 14.) / 44.).clamp(0., 1.);
            let shore = 5.95 + bank.min(14.) * 0.19;
            return (shore + (h - shore) * k).max(6.06).min(f.p.y - 1.);
        }
        if self.water(x, z) {
            return h.min(f.p.y - 2.).max(-0.3);
        }
        if dist > 64. {
            return h;
        }
        if self.raised(f) {
            return h.min(f.p.y - 2.3);
        }
        let grade = axis(f).y - 1.26;
        let k = ((dist - 29.) / 35.).clamp(0., 1.);
        grade + (h - grade) * k
    }
}

fn tree(m: &mut Mesh, base: Vec3, h: f32, seed: u32, near: bool) {
    let shrub = h <= 1.6;
    let base = if shrub {
        base - Vec3::Y * h * 0.40
    } else {
        base
    };
    let h = if shrub { h * 1.3 } else { h };

    // Each image has its base at a different horizontal coordinate.
    // Cross the vertical planes at the root, never at the image centre.
    let species = if shrub { 2 } else { (seed >> 7) % 4 };
    let (trunk, ratio) =
        [(0.455, 0.87), (0.48, 1.04), (0.59, 1.18), (0.51, 0.94)][species as usize];
    let count = if near { 3 } else { 2 };
    let tint = shade(0xd5e1cd, 0.82 + (seed % 26) as f32 * 0.012);
    for i in 0..count {
        let angle = (seed % 128) as f32 * 0.023 + std::f32::consts::PI * i as f32 / count as f32;
        let along = Vec3::new(angle.cos(), 0., angle.sin()) * h * ratio;
        let left = base - along * trunk;
        let right = left + along;
        let rise = Vec3::Y * h;
        m.quad(
            left,
            left + rise,
            right + rise,
            right,
            TREE | (species << 24) | tint,
        );
    }
}

fn horizon(m: &mut Mesh, atlas: &Atlas, lo: Vec3, hi: Vec3) {
    let center = (lo + hi) * 0.5;
    let gx = (center.x / 128.).round() as i32;
    let gz = (center.z / 128.).round() as i32;
    let sample = |i: i32, j: i32| {
        let (x, z) = ((128 * i) as f32, (128 * j) as f32);
        let (height, cover) = if let Some(tile) = atlas.hills.get(&(i >> 5, j >> 5)) {
            let word = tile[((j & 31) * 33 + (i & 31)) as usize];
            (f32::from(word & 8191) - 1024., (word >> 13) as u8)
        } else {
            (atlas.dem(x, z), atlas.cover(x, z))
        };
        let delta = (Vec3::new(x, lo.y, z) - Vec3::new(x, lo.y, z).clamp(lo, hi)).length();
        // Tuck the first coarse triangles underneath the detailed mesh.
        let y = height - ((1500. - delta) * 0.32).clamp(0., 150.);
        let y = yeouido_park::bed(x, z, y);
        let color = match cover {
            1 => 0x4e7187,
            2 => 0x385939,
            3 => 0x9e9756,
            _ => 0x73785e,
        };
        (Vec3::new(x, y, z), color, delta)
    };
    let row = |j| {
        (gx - 94..=gx + 94)
            .map(|i| sample(i, j))
            .collect::<Vec<_>>()
    };
    let mut a = row(gz - 94);
    for j in gz - 94..gz + 94 {
        let b = row(j + 1);
        for k in 0..a.len() - 1 {
            let corners = [a[k], b[k], b[k + 1], a[k + 1]];
            if corners.iter().all(|v| v.2 < 1100.) {
                continue;
            }
            m.tinted_quad(corners.map(|v| v.0), corners.map(|v| v.1));
        }
        a = b;
    }
}

#[cfg(test)]
fn terrain(m: &mut Mesh, land: &Land, lo: Vec3, hi: Vec3) {
    city_terrain(m, land, lo, hi, City::default())
}

fn city_terrain(m: &mut Mesh, land: &Land, lo: Vec3, hi: Vec3, city: City) {
    // Both terrain resolutions share cover samples. Interpolate the coarse
    // corner tints at the finer mesh border rather than drawing a green box.
    let terrain_colour = |v: Vec3| {
        let colour = match land.atlas.cover(v.x, v.z) {
            1 => 0x8a8867,
            2 => 0x47653b,
            3 => 0x98935d,
            4 => 0x707a4f,
            5 => 0x959180,
            _ if v.y > 72. => 0x607544,
            _ => 0x837f69,
        };
        let tone = 0.91 + (hash(v.x as i32, v.z as i32) % 50) as f32 * 0.003;
        shade(colour, tone) | GROUND
    };
    let x0 = (lo.x / 32.).floor() as i32;
    let z0 = (lo.z / 32.).floor() as i32;
    let x1 = (hi.x / 32.).ceil() as i32;
    let z1 = (hi.z / 32.).ceil() as i32;
    let row = |j: i32| {
        (x0..=x1)
            .map(|i| {
                let (x, z) = (i as f32 * 32., j as f32 * 32.);
                {
                    let wet = land.atlas.river.wet(x, z);
                    let h = if wet { 3.55 } else { land.ground(x, z) };
                    let h = yeouido_park::bed(x, z, h);
                    han_revetment::bed(&land.atlas.river, Vec3::new(x, h, z), wet)
                }
            })
            .collect::<Vec<_>>()
    };
    let mut a = row(z0);
    for j in z0..z1 {
        let b = row(j + 1);
        for (k, i) in (x0..x1).enumerate() {
            let x = i as f32 * 32. + 16.;
            let z = j as f32 * 32. + 16.;
            let (f, rail, d) = city.distances(land, x, z);
            if d > 1570. {
                continue;
            }
            let corners = [a[k], b[k], b[k + 1], a[k + 1]];
            if k2_seongsu_streets::paved(x, z) && land.seongsu() {
                m.quad(
                    a[k],
                    b[k],
                    b[k + 1],
                    a[k + 1],
                    ASPHALT | shade(0x918f89, 0.96 + (hash(i, j) % 9) as f32 * 0.01),
                );
                continue;
            }
            if anyang::terrain(m, land, corners) {
                continue;
            }
            if let Some(hill) = &land.campus
                && hanyang::patch(x, z)
            {
                // Restrict the two-metre mesh to the station. Interpolate
                // its base from the original cell to preserve its outline.
                let colours = [a[k], a[k + 1], b[k], b[k + 1]].map(|p| {
                    let c = terrain_colour(p);
                    Vec3::new(
                        (c >> 16 & 255) as f32,
                        (c >> 8 & 255) as f32,
                        (c & 255) as f32,
                    )
                });
                let point = |u: usize, v: usize| {
                    let (u, v) = (u as f32 / 16., v as f32 / 16.);
                    let p = a[k].lerp(a[k + 1], u).lerp(b[k].lerp(b[k + 1], u), v);
                    let y = hill.height(p.x, p.z);
                    let c = colours[0]
                        .lerp(colours[1], u)
                        .lerp(colours[2].lerp(colours[3], u), v)
                        .lerp(Vec3::new(121., 136., 90.), ((y - p.y) / 4.).clamp(0., 1.))
                        .round();
                    (
                        p.with_y(y),
                        GROUND | (c.x as u32) << 16 | (c.y as u32) << 8 | c.z as u32,
                    )
                };
                for u in 0..16 {
                    for v in 0..16 {
                        let corners = [
                            point(u, v),
                            point(u, v + 1),
                            point(u + 1, v + 1),
                            point(u + 1, v),
                        ];
                        let p = corners.map(|v| v.0);
                        let center = (p[0] + p[2]) * 0.5;
                        let east = center.x
                            - 5791.3
                            - (center.z - 1036.) * if center.z < 1036. { 0.092 } else { 0.127 };
                        // Keep the roof garden, but do not draw sloping
                        // terrain inside the station or the approach.
                        if center.z < 1248.
                            && east.abs() < if center.z < 1034. { 7. } else { 10.6 }
                            && p.iter().any(|v| v.y < 29.9)
                            && p.iter().any(|v| v.y > 21.6)
                        {
                            continue;
                        }
                        m.tinted_quad(p, corners.map(|v| v.1));
                    }
                }
                continue;
            }
            // A portal tile can share vertices with a much higher tunnel roof.
            // Remove intersecting surface triangles inside the hidden bore.
            if f.tunnel
                && rail < width(f) + 24.
                && [a[k], b[k], b[k + 1], a[k + 1]]
                    .iter()
                    .any(|p| p.y < f.p.y + 8.5)
            {
                continue;
            }
            let seed = hash(i, j);
            let cover = land.atlas.cover(x, z);
            let river = land.atlas.river.wet(x, z);
            let wet = land.water(x, z);
            let near = land.atlas.river.distance(x, z) < 24.;
            if dobong_banks::terrain_cell(m, corners)
                || samdong::terrain(m, corners, terrain_colour)
                || sorae::terrain(m, corners)
            {
                continue;
            }
            let [i0, i1, i2, i3] = corners.map(|v| v.with_y(HAN_LEVEL));
            if river || near {
                m.quad(i0, i1, i2, i3, 0x08446f84);
                if corners.iter().all(|p| p.y < HAN_LEVEL) {
                    continue;
                }
            }
            if wet && !near && !river {
                m.quad(a[k], b[k], b[k + 1], a[k + 1], 0x084a7889);
            } else {
                // Sample the land-use colour at shared vertices so a field
                // edge does not appear as an abrupt 32 m square.
                m.tinted_quad(corners, corners.map(terrain_colour));
            }
            if wet || near || rail < width(f) + 18. || d > 720. {
                continue;
            }
            // Keep fields open. Gather low shrubs and grass at a few
            // margins, and reserve the larger crowns for mapped woodland.
            let count = match cover {
                2 if d < 145. => 9,
                2 if d < 400. => 5,
                2 if seed % 3 != 0 => 1,
                3 | 4 if d < 185. && seed % 5 == 1 => 3,
                _ => 0,
            };
            for n in 0..count {
                let salt = hash(seed as i32, n);
                let (u, v) = if cover == 2 {
                    (
                        ((salt >> 8) % 30) as f32 + 1.,
                        ((salt >> 17) % 30) as f32 + 1.,
                    )
                } else {
                    (
                        4. + ((salt >> 8) % 8) as f32,
                        6. + ((salt >> 17) % 15) as f32,
                    )
                };
                let (tx, tz) = (x + u - 16., z + v - 16.);
                if land.atlas.cover(tx, tz) != cover
                    || land.water(tx, tz)
                    || yeouido_park::contains(tx, tz)
                {
                    continue;
                }
                let (line, clear) = land.nearest(tx, tz);
                if !line.tunnel && clear < width(line) + 10. {
                    continue;
                }
                // Interpolate on the rendered triangles. The DEM alone
                // can differ by metres on a hillside and leave trees afloat.
                let height = if u < v {
                    a[k].y + (b[k].y - a[k].y) * (v - u) / 32. + (b[k + 1].y - a[k].y) * u / 32.
                } else {
                    a[k].y + (a[k + 1].y - a[k].y) * (u - v) / 32. + (b[k + 1].y - a[k].y) * v / 32.
                };
                let p = Vec3::new(tx, height - 0.18, tz);
                let h = if cover == 2 {
                    7. + (salt % 93) as f32 * 0.117
                } else {
                    2.1 + (salt % 67) as f32 * 0.086
                };
                tree(m, p, h, salt, d < 105. && cover == 2);
                if d < 130. {
                    for k in 0..7 {
                        let q = hash(salt as i32, k);
                        let stem = p + Vec3::new(
                            (q % 400) as f32 * 0.01 - 2.,
                            0.,
                            ((q >> 12) % 480) as f32 * 0.01 - 2.4,
                        );
                        let c = if q % 3 == 0 { 0x8d844d } else { 0x63753a };
                        let tip = stem + Vec3::new(-0.11, 0.62 + (q % 48) as f32 * 0.01, 0.04);
                        let spread = if q & 1 == 0 { Vec3::X } else { Vec3::Z };
                        m.quad(
                            stem - spread * 0.42,
                            tip - spread * 0.09,
                            tip + spread * 0.10,
                            stem + spread * 0.37,
                            c,
                        );
                    }
                }
            }
        }
        a = b;
    }
}

// Map yaw is measured from +X towards +Z, not a rotation about +Y.
fn building_axes(yaw: f32) -> (Vec3, Vec3) {
    let (sin, cos) = (yaw * 0.001).sin_cos();
    (Vec3::new(cos, 0., sin), Vec3::new(-sin, 0., cos))
}

/// Lowest terrain under a rotated footprint. city_terrain is planar between
/// 32 m grid vertices of Land::ground, so its minimum over the box lies on
/// the outline (sampled every 8 m) or at a grid vertex inside it. A block
/// set from its centre alone floats over a cutting or hillside: at
/// (11265, 5588) beside the 잠실나루 descent the ground spans 10–28 m.
fn footprint_floor(land: &Land, base: Vec3, right: Vec3, fwd: Vec3, w: f32, l: f32) -> f32 {
    let (hw, hl) = (w * 0.5, l * 0.5);
    let mut floor = base.y;
    let mut probe = |p: Vec3| floor = floor.min(land.ground(p.x, p.z));
    let corner = |u: f32, v: f32| base + right * (hw * u) + fwd * (hl * v);
    for (a, b) in [
        (corner(-1., -1.), corner(1., -1.)),
        (corner(1., -1.), corner(1., 1.)),
        (corner(1., 1.), corner(-1., 1.)),
        (corner(-1., 1.), corner(-1., -1.)),
    ] {
        let n = (a.distance(b) / 8.).ceil().max(1.) as i32;
        for k in 0..n {
            probe(a.lerp(b, k as f32 / n as f32));
        }
    }
    let r = hw.hypot(hl);
    for i in ((base.x - r) / 32.).ceil() as i32..=((base.x + r) / 32.).floor() as i32 {
        for j in ((base.z - r) / 32.).ceil() as i32..=((base.z + r) / 32.).floor() as i32 {
            let p = Vec3::new(i as f32 * 32., base.y, j as f32 * 32.);
            let d = p - base;
            if d.dot(right).abs() <= hw && d.dot(fwd).abs() <= hl {
                probe(p);
            }
        }
    }
    floor
}

// Tenant blades reach 1.53 m from the wall (bracket 1.04 + half case 0.49);
// the generic canopy reaches 0.64 m. Apply the larger reach on every face.
const FASCIA_REACH: f32 = 1.6;

/// Second test for a block whose circumscribed circle reaches the track
/// envelope. It keeps width(f) and the full 3 m margin. The rotated
/// footprint plus fascia reach is measured against the ±12 m tangent span
/// of every nearby sample, as in Land::nearest, junction roads included.
/// Each span also gets the sagitta of the sharpest local bend and 1 m more
/// beside a raised deck. Any real encroachment still culls the block.
fn footprint_clear(land: &Land, row: &[f32; 8]) -> bool {
    let [x, z, w, l, yaw, ..] = *row;
    let (right, fwd) = building_axes(yaw);
    let half = glam::Vec2::new(w * 0.5 + FASCIA_REACH, l * 0.5 + FASCIA_REACH);
    let local = |p: Vec3| {
        let (dx, dz) = (p.x - x, p.z - z);
        glam::Vec2::new(dx * right.x + dz * right.z, dx * fwd.x + dz * fwd.z)
    };
    let heading = |f: Frame| glam::Vec2::new(f.f.x, f.f.z).normalize_or_zero();
    let reach = half.length() + 12. + 40.;
    for &s in &land.samples {
        let c = axis(s);
        if distance2(c, x, z) > reach * reach {
            continue;
        }
        // Curvature from any sample 1–30 m away; a reversed junction
        // road is parallel, not a bend.
        let mut bend = 0_f32;
        for &t in &land.samples {
            let d = distance2(axis(t), c.x, c.z).sqrt();
            if d > 1. && d < 30. {
                let turn = heading(s).dot(heading(t)).abs().min(1.).acos();
                bend = bend.max(turn / d);
            }
        }
        let need = width(s) + 3. + bend * 72. + if land.raised(s) { 1. } else { 0. };
        let a = local(c - s.f * 12.);
        let b = local(c + s.f * 12.);
        if segment_box(a, b, half) < need {
            return false;
        }
    }
    true
}

/// Distance from segment ab to the box |p| <= h; zero if they meet.
fn segment_box(a: glam::Vec2, b: glam::Vec2, h: glam::Vec2) -> f32 {
    let d = b - a;
    let (mut lo, mut hi, mut inside) = (0_f32, 1_f32, true);
    for (p, q) in [
        (-d.x, a.x + h.x),
        (d.x, h.x - a.x),
        (-d.y, a.y + h.y),
        (d.y, h.y - a.y),
    ] {
        if p == 0. {
            inside &= q >= 0.;
        } else if p < 0. {
            lo = lo.max(q / p);
        } else {
            hi = hi.min(q / p);
        }
    }
    if inside && lo <= hi {
        return 0.;
    }
    let to_box = |p: glam::Vec2| (p.abs() - h).max(glam::Vec2::ZERO).length();
    let to_segment = |p: glam::Vec2| {
        let t = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0., 1.);
        p.distance(a + d * t)
    };
    [
        h,
        -h,
        glam::Vec2::new(h.x, -h.y),
        glam::Vec2::new(-h.x, h.y),
    ]
    .into_iter()
    .map(to_segment)
    .chain([to_box(a), to_box(b)])
    .fold(f32::INFINITY, f32::min)
}

#[cfg(test)]
fn building(m: &mut Mesh, land: &Land, row: &[f32; 8]) {
    building_with_clearance(m, land, row, None, City::default());
}

fn building_with_clearance(
    m: &mut Mesh,
    land: &Land,
    row: &[f32; 8],
    west: Option<&seongsu_blocks::Clearance>,
    city: City,
) {
    if yeoju::hall(m, land, row) {
        return;
    }
    let [x, z, w, l, yaw, h, kind, floors] = *row;
    let (f, rail, d) = city.distances(land, x, z);
    if f.tunnel && rail < 40. {
        return;
    }
    if d > 1210. || w < 2. || l < 2. || w.max(l) > 210. {
        return;
    }
    if west.is_none() && rail < width(f) + w.hypot(l) * 0.5 + 3. && !footprint_clear(land, row) {
        return;
    }
    let seed = hash(x as i32, z as i32);
    let h = if west.is_some() {
        seongsu_blocks::height(row)
    } else if h > 0. {
        h
    } else if floors > 0. {
        floors * 3.1
    } else {
        5. + (seed % 6) as f32 * 2.7
    };
    if !distant_city::detailed(d, h) || land.water(x, z) {
        return;
    }
    let ground = land.ground(x, z);
    if west.is_none()
        && let Some(along) = yard_track::shed_axis(land, row)
    {
        yard_track::draw_shed(m, row, ground, along);
        return;
    }
    if let Some(west) = west {
        if !west.clear(land.atlas, row, ground) {
            return;
        }
        let ring = seongsu_blocks::fit(land.atlas, row);
        seongsu_blocks::draw(m, row, &ring, ground, h);
        return;
    }
    let (right, fwd) = building_axes(yaw);
    let up = Vec3::Y;
    let base = Vec3::new(x, ground, z);
    if seobinggo::apartments(m, row, base, right, fwd) {
        return;
    }
    let near = d < 100.;
    let style = facades::Style::new(kind, w, l, h);
    let glass = style == facades::Style::Office;
    let tone = if glass {
        0x708692
    } else if style == facades::Style::Apartment {
        [0xe2dfd6, 0xd6d6d0, 0xe7e6df][seed as usize % 3]
    } else {
        [0xc3b9ac, 0xc2c1bb, 0xd5d0c3, 0xa69a8d, 0x9b7564, 0xd6d1c4][seed as usize % 6]
    };
    // Extend foundations into the lowered street at the edge of the
    // Konkuk grade transition. Keep roofs and facade origins unchanged.
    // Also reach the lowest terrain under the footprint, with 0.5 m buried,
    // so a block on a slope or a cutting edge stands on its ground.
    let depth = land
        .konkuk
        .map_or(2., |site| {
            k2_konkuk::foundation(site, base, w.hypot(l) * 0.5)
        })
        .max(ground - footprint_floor(land, base, right, fwd, w, l) + 0.5);
    // Mapped complexes (apartment_sites) with a surveyed design replace the
    // generic shell. apartment_design rejects non-residential blocks itself.
    let observer = city.eye.unwrap_or_else(|| axis(f));
    if let Some(hit) = apartment_sites::lookup(x, z)
        && apartment_design::draw(m, hit, row, base, [right, fwd], h, depth, d, observer)
    {
        if d > 305. {
            midrise_windows::draw(m, row, base, [right, fwd], h, d, observer);
        }
        return;
    }
    m.cuboid(
        base + up * ((h - depth) * 0.5),
        right,
        up,
        fwd,
        Vec3::new(w, h + depth, l),
        if near && !glass { tone | GRAIN } else { tone },
    );
    if d > 305. {
        midrise_windows::draw(m, row, base, [right, fwd], h, d, observer);
        return;
    }
    if d < 210. || h > 38. {
        rooftops::draw(m, base + up * h, [right, fwd], [w, l], seed, glass, near);
    }
    let facade = facades::Facade::new(style, h, floors, tone, seed);
    let mut retail =
        kind != 1. && kind != 3. && h > 5. && h <= 26. && w * l >= 115. && facade.pitch >= 2.4;
    for (outward, depth, span) in [(right, w, l), (-right, w, l), (fwd, l, w), (-fwd, l, w)] {
        let facing = outward.dot(observer - base);
        // A wall seen end-on at the nearest sample is visible on approach
        // and departure. Give these oblique faces the cheaper ribbon mesh.
        if facing < -0.45 * d {
            continue;
        }
        let centre = base + outward * (depth * 0.5);
        // A 66 mm mullion projects to roughly half a pixel at 100 m
        // head-on. Scale that range by cos(view angle) = facing / d.
        let detailed = near && facing > 0.12 * d && facing * 100. > d * d;
        facade.wall(m, centre, outward, span, detailed);
        if retail && d < 150. && span > 8. && facing > 0.12 * d {
            retail = false;
            let side = up.cross(outward);
            let u = side * (span * 0.47);
            let p = centre + up * (facade.pitch - 0.92) + outward * 0.28;
            let c = [0x186140, 0x294677, 0x98312a, 0x553f2e][seed as usize % 4];
            m.quad(p - u, p + u, p + u + up * 0.92, p - u + up * 0.92, c);
            if near {
                m.cuboid(
                    p + outward * 0.04,
                    side,
                    up,
                    outward,
                    Vec3::new(span * 0.96, 0.14, 0.72),
                    shade(c, 0.74),
                );
            }
        }
    }
}

/// Both carriageways of Wangsimni-ro over Jungnangcheon (OSM bridge=yes,
/// 17 m each), 15–35 m west of the line 2 girder deck. Unlike Cheongdam,
/// Dongho, Dongjak or Jamsil, it is a separate bridge, not a shared deck.
fn seongdong_bridge(x: f32, z: f32) -> bool {
    (5795.0..5852.).contains(&x) && (1345.0..1600.).contains(&z)
}

#[cfg(test)]
fn road(m: &mut Mesh, land: &Land, row: &[f32; 16]) {
    city_road(m, land, row, City::default());
}

fn city_road(m: &mut Mesh, land: &Land, row: &[f32; 16], city: City) {
    let mut row = *row;
    let boulevard = land.campus.is_some()
        && (5700.0..5850.).contains(&row[0])
        && (940.0..1400.).contains(&row[1])
        && matches!(row[9] as i32, 242 | 3601);
    if boulevard {
        hanyang::road(&mut row);
    }
    if land.konkuk.is_some() {
        k2_konkuk::achasan(&mut row);
    }
    let local = row[5] == 0.
        && row[8] == 0.
        && k2_seongsu_streets::paved((row[0] + row[2]) * 0.5, (row[1] + row[3]) * 0.5)
        && land.seongsu();
    if local {
        k2_seongsu_streets::survey(&mut row);
    }
    let [
        x,
        z,
        u,
        v,
        w,
        bridge,
        _,
        _,
        freeway,
        _,
        _,
        _,
        _,
        _,
        lift_a,
        lift_b,
    ] = row;
    let (cx, cz) = ((x + u) * 0.5, (z + v) * 0.5);
    let (rail, clearance, dist) = city.distances(land, cx, cz);
    let len = (x - u).hypot(z - v);
    if dist > 405. || w < 2. || len < 1. || dist > 210. && w < 8. {
        return;
    }
    if land.atlas.river.wet(cx, cz) {
        // The integrated road/rail bridge has its own upper deck. The
        // separate Wangsimni-ro bridge beside line 2 is not part of it.
        if bridge == 0. || clearance < 48. && !seongdong_bridge(cx, cz) {
            return;
        }
    } else if bridge == 0. && land.water(cx, cz) {
        return;
    }
    let gap = width(rail) + w * 0.5;
    // The midpoint test uses the full segment envelope, including its
    // half length. Portal approaches must not inherit a hidden road deck.
    if !boulevard && rail.tunnel && clearance < gap + len * 0.5 + 5. {
        return;
    }
    let along = (rail.f.x * (u - x) + rail.f.z * (v - z)).abs() / len;
    if clearance < gap + 4. && along > 0.78 && !land.raised(rail) {
        return;
    }
    // Wangsimni-ro runs beside the girder deck and never crosses the line,
    // so its spans must not be lifted over the track.
    let separate = seongdong_bridge(cx, cz);
    let edge = |x: f32, z: f32, lift: f32| {
        let g = land.ground(x, z);
        let mut y = g + 0.19;
        if bridge != 0. {
            y += lift.max(35.) * 0.1
        }
        let (track, d) = land.nearest(x, z);
        if !city.buried && d < gap + 30. {
            if land.raised(track) && g < track.p.y - 6. {
                y = y.min(track.p.y - 6.5);
            } else if bridge != 0. && !separate {
                let k = ((gap + 30. - d) / 30.).clamp(0., 1.);
                y = y.max(g + (track.p.y + 8.25 - g) * k);
            }
        }
        Vec3::new(x, y, z)
    };
    let (a, b) = if local {
        let level = |x, z| Vec3::new(x, land.ground(x, z) + if w < 6. { 0.16 } else { 0.29 }, z);
        (level(x, z), level(u, v))
    } else {
        (edge(x, z, lift_a), edge(u, v, lift_b))
    };
    let mid = (a + b) * 0.5;
    if !boulevard && clearance < gap + len * 0.5 && mid.y < rail.p.y + 7.5 && mid.y > rail.p.y - 5.5
    {
        return;
    }
    let right = (b - a).cross(Vec3::Y).normalize();
    let f = (b - a).normalize();
    let edge = right * w * 0.5;
    let ext = f * if local {
        k2_seongsu_streets::overlap(&row, len)
    } else {
        0.26
    };
    if boulevard {
        hanyang::sidewalk(m, a, b, right, w);
    }
    m.quad(
        a - edge - ext,
        b - edge + ext,
        b + edge + ext,
        a + edge - ext,
        ASPHALT | 0x555658,
    );
    if bridge != 0. {
        m.beam(a - Vec3::Y * 0.43, b - Vec3::Y * 0.43, w, 0.82, 0x989b95);
    }
    if dist > 220. {
        return;
    }
    street_trees::plant(m, land, &row, a, b, right, dist);
    if dist <= street_walkers::RADIUS {
        street_walkers::paths(m, land, &row, a, b, local, boulevard, dist);
    }
    if local {
        land.atlas.seongsu.finish(m, &row, a, b);
    } else {
        street_finish::draw(m, land.atlas, &row, a, b, dist, boulevard);
    }
    // Moving cars replace the former parked-on-the-carriageway bodies.
    // Keep the old rail clearance; skip steep ramps and buried decks, as
    // the web lane filter does (seoul-roads.ts).
    if clearance > gap + 3.
        && w >= 6.
        && (a.y - b.y).abs() < len * 0.19
        && land.ground(mid.x, mid.z) < mid.y + 0.12
    {
        road_traffic::lanes(m, &row, a, b);
    }
    street_furniture::place(m, land, &row, a, b, dist, gap, freeway != 0.);
}

fn sidetrack(m: &mut Mesh, land: &Land, row: &[f32; 4]) {
    let Some((a, b)) = yard_track::ends(land, row) else {
        return;
    };
    let len = (a.x - b.x).hypot(a.z - b.z);
    let r = (b - a).cross(Vec3::Y).normalize();
    m.beam(
        a - Vec3::Y * 0.96,
        b - Vec3::Y * 0.96,
        3.42,
        1.26,
        0xc9b097 | BALLAST,
    );
    for sign in [-1., 1.] {
        let l = r * (sign * (INNER_RAIL + RAIL_HEAD * 0.5));
        m.beam(
            a + l - Vec3::Y * 0.09,
            b + l - Vec3::Y * 0.09,
            0.08,
            0.18,
            0x78533f,
        );
    }
    // Turnout timbers reach the sibling branch; see yard_track.
    let turnout = yard_track::Turnout::new(land, row);
    let dir = glam::Vec2::new(b.x - a.x, b.z - a.z) / len;
    let n = (len / 0.71).ceil() as i32;
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32) - Vec3::Y * 0.16;
        let Some((left, right)) = turnout.tie(glam::Vec2::new(p.x, p.z), dir) else {
            continue;
        };
        // r points to the right of travel.
        let (lo, hi) = (p - r * left, p + r * right);
        let foot = (b - a) * 0.235 / len;
        m.quad(lo, hi, hi + foot, lo + foot, 0x968b78);
    }
    let h = Vec3::Y * 5.28;
    m.beam(a + h, b + h, 0.04, 0.04, 0x4d422e);
    m.beam(a + h + Vec3::Y, b + h + Vec3::Y, 0.035, 0.035, 0x443d34);
    m.beam(a + h, a + h + Vec3::Y, 0.035, 0.035, 0x514937);
}

fn landscape(m: &mut Mesh, land: &Land, route: &Route, city: City) {
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    for f in &land.samples {
        lo = lo.min(f.p);
        hi = hi.max(f.p);
    }
    if let Some(eye) = city.eye {
        lo = eye;
        hi = eye;
    }
    horizon(m, land.atlas, lo, hi);
    distant_city::build(m, land, lo, hi, city);
    yeouido::skyline(m, land, lo, hi);
    yeouido_park::build(m, land, lo, hi);
    city_terrain(
        m,
        land,
        lo - Vec3::splat(1460.),
        hi + Vec3::splat(1460.),
        city,
    );
    guro_depot::build(m, land, city);
    if let Some(hill) = &land.campus {
        hill.landscape(m);
    }
    if lo.x < 26000. && hi.x > -26000. && lo.z < 11300. && hi.z > -11700. {
        for i in ((lo.x - 930.) / 96.).floor() as i32..=((hi.x + 930.) / 96.).ceil() as i32 {
            for j in ((lo.z - 930.) / 96.).floor() as i32..=((hi.z + 930.) / 96.).ceil() as i32 {
                riverbank(m, land, (i, j));
            }
        }
    }
    let (x0, z0) = tile(lo.x, lo.z);
    let (x1, z1) = tile(hi.x, hi.z);
    let west = seongsu_blocks::Clearance::new(route, lo, hi);
    if let Some(west) = &west {
        for row in &seongsu_blocks::WORKSHOPS {
            building_with_clearance(m, land, row, Some(west), city);
        }
    }
    for i in x0 - 5..=x1 + 5 {
        for j in z0 - 5..=z1 + 5 {
            let key = (i, j);
            if let Some(blocks) = land.atlas.buildings.get(&key) {
                for row in blocks {
                    if let Some(west) = &west
                        && seongsu_blocks::contains(row.0[0], row.0[1])
                    {
                        building_with_clearance(m, land, &row.0, Some(west), city);
                        continue;
                    }
                    if yeouido::replaces(&row.0)
                        || land.campus.is_some() && hanyang::patch(row.0[0], row.0[1])
                    {
                        continue;
                    }
                    // Rail and detached views share tenant fascias; the
                    // block resolves LOD and lettering from `city`.
                    shopfronts::draw_block(m, land, &row.0, city);
                }
            }
            if let Some(roads) = land.atlas.roads.get(&key) {
                for row in roads {
                    if !oksu_exterior::replaces(route, land, &row.0) {
                        city_road(m, land, &row.0, city);
                    }
                }
            }
            if let Some(yards) = land.atlas.yards.get(&key) {
                for row in yards {
                    sidetrack(m, land, &row.0);
                }
            }
        }
    }
}

// Both running faces are exactly 1435 mm apart. The rail head centre is
// farther out by half its width, including on superelevated curves.
fn track(m: &mut Mesh, a: Frame, b: Frame, track: f32, slab: bool, seed: u32) {
    let x = offset(a) * track;
    let u = offset(b) * track;
    // Gravel texture is already warm. Bury most of the tie sides and
    // grade the dusty centre out to lighter broken stone on the shoulder.
    let rock = shade(
        if slab { 0xb2b2ac } else { 0xbac7d9 },
        0.96 + (seed % 9) as f32 * 0.01,
    ) | if slab { SLAB } else { BALLAST };
    let edge = if slab { 1.5 } else { 1.6 };
    let bed = if slab { -0.31 } else { -0.242 };
    let centre = if slab {
        rock
    } else {
        shade(rock, 0.82) | BALLAST
    };
    for sign in [-1., 1.] {
        let rim = edge * sign;
        m.tinted_quad(
            [
                a.at(x, bed, 0.),
                b.at(u, bed, 0.),
                b.at(u + rim, bed, 0.),
                a.at(x + rim, bed, 0.),
            ],
            [centre, centre, rock, rock],
        );
        strip(
            m,
            a,
            b,
            x + edge * sign,
            u + edge * sign,
            bed,
            bed,
            0.49 * sign,
            -0.65 - bed,
            rock,
        );
        let off = sign * (INNER_RAIL + RAIL_HEAD * 0.5);
        let (p, q) = (x + off, u + off);
        // Rolled head, oxidised web and the darker foot of the rail.
        for s in [-1., 1.] {
            strip(
                m,
                a,
                b,
                p + s * 0.023,
                q + s * 0.023,
                -0.147,
                -0.147,
                0.,
                0.119,
                0x664539,
            );
            strip(
                m,
                a,
                b,
                p + s * 0.035,
                q + s * 0.035,
                -0.049,
                -0.049,
                0.,
                0.049,
                0x825847,
            );
        }
        strip(
            m,
            a,
            b,
            p - 0.078,
            q - 0.078,
            -0.145,
            -0.145,
            0.156,
            0.,
            0x694735,
        );
        // The polished running band stops short of the oxidised field edge.
        let gauge = -sign * RAIL_HEAD * 0.5;
        for (left, right, color) in [
            (gauge, sign * 0.016, 0xc2c1bf | REFLECT),
            (sign * 0.016, -gauge, 0x886e5e),
        ] {
            strip(m, a, b, p + left, q + left, 0., 0., right - left, 0., color);
        }
    }
}

mod track_detail;

fn sleeper(m: &mut Mesh, f: Frame, idx: i32, near: bool) {
    for (road, track) in [0., offset(f)]
        .into_iter()
        .take(if f.gap < 0.1 { 1 } else { 2 })
        .enumerate()
    {
        let noise = hash(idx, 341 + road as i32);
        let tone = shade(
            if f.tunnel { 0x827a70 } else { 0xa39a8f },
            0.83 + (noise % 26) as f32 * 0.01,
        );
        if near {
            track_detail::draw(m, f, track, tone, noise);
            continue;
        }
        let p = |x: f32, y: f32, z: f32| f.at(track + x, y, z);
        let top = -0.167;
        m.quad(
            p(-1.21, top, -0.116),
            p(1.21, top, -0.116),
            p(1.21, top, 0.116),
            p(-1.21, top, 0.116),
            tone | GRAIN,
        );
        for dir in [-1., 1.] {
            let z = dir * 0.116;
            m.quad(
                p(-1.21, top, z),
                p(-1.24, -0.325, z * 1.16),
                p(1.24, -0.325, z * 1.16),
                p(1.21, top, z),
                shade(tone, 0.75),
            );
        }
    }
}

// Plant on the shoulder triangles themselves. Keep the walkway and
// maintenance clearance empty, including on steeply canted curves.
fn verge(m: &mut Mesh, a: Frame, b: Frame, land: &Land<'_>) {
    for side in [-1., 1.] {
        let rim = |f: Frame| f.at(offset(f) * 0.5 + side * width(f), -0.65, 0.);
        let (p, q) = (rim(a), rim(b));
        let mid = (p + q) * 0.5;
        if land.water(mid.x, mid.z) || land.near_siding(mid, 5.8) {
            continue;
        }
        let seed = hash(mid.x.floor() as i32, mid.z.floor() as i32);
        let urban = land.atlas.cover(mid.x, mid.z) == 5;
        if seed % 100 < if urban { 48 } else { 20 } {
            continue;
        }
        let grass = [0x75783e, 0x8b824b, 0x808549, 0x526d35, 0x5d733d];
        let clusters = if urban { 2 } else { 4 };
        if !urban && seed % 9 < 3 {
            let bank = mid + a.r * side * 1.75;
            if matches!(land.atlas.cover(bank.x, bank.z), 2..=4) && !land.water(bank.x, bank.z) {
                let base = bank.with_y(land.ground(bank.x, bank.z) - 0.18);
                tree(m, base, 1.8 + (seed % 23) as f32 * 0.055, seed, true);
            }
        }
        for k in 0..clusters {
            let salt = hash(seed as i32, k);
            let t = 0.07 + 0.86 * ((salt >> 8) % 1000) as f32 * 0.001;
            let out = 0.13 + 0.56 * ((salt >> 18) % 500) as f32 * 0.002;
            let slope = |f: Frame| rim(f) + out * (f.r * side - f.up * (2.25 / 3.15));
            let root = slope(a).lerp(slope(b), t) - Vec3::Y * 0.053;
            let hue = grass[salt as usize % grass.len()];
            if !urban && salt.is_multiple_of(9) {
                tree(m, root, 0.76 + (salt % 37) as f32 * 0.017, salt, false);
            }
            for j in 0..9 {
                let bud = hash(salt as i32, j);
                let stem = root + a.f * ((bud % 101) as f32 - 50.) * 0.006;
                let dir = a.r * side;
                let h = 0.33 + ((bud >> 12) % 55) as f32 * 0.012;
                let tip = stem
                    + Vec3::Y * h
                    + dir * ((bud >> 20) % 32) as f32 * 0.007
                    + a.f * ((bud >> 7) % 48) as f32 * 0.002;
                let blade =
                    (a.f + dir * if bud & 1 == 0 { 0.91 } else { -0.8 }) * (0.011 + h * 0.039);
                m.quad(
                    stem - blade,
                    tip - blade * 0.07,
                    tip + blade * 0.05,
                    stem + blade,
                    LEAVES | shade(hue, 0.84 + 0.011 * (bud % 40) as f32),
                );
            }
        }
    }
}

fn base(m: &mut Mesh, a: Frame, b: Frame, raised: bool, station: bool) {
    let ya = if raised { -1.53 } else { -2.9 };
    let edge = |f: Frame, s: f32| offset(f) * 0.5 + s * width(f);
    m.quad(
        a.at(edge(a, -1.), -0.65, 0.),
        a.at(edge(a, 1.), -0.65, 0.),
        b.at(edge(b, 1.), -0.65, 0.),
        b.at(edge(b, -1.), -0.65, 0.),
        if raised { 0x87847a } else { 0x665d50 },
    );
    for s in [-1., 1.] {
        let x = edge(a, s);
        let u = edge(b, s);
        let extent = if raised { 0. } else { 3.15 * s };
        strip(
            m,
            a,
            b,
            x,
            u,
            -0.65,
            -0.65,
            extent,
            ya + 0.65,
            if raised { 0xa09787 } else { GROUND | 0x796a55 },
        );
        if station {
            continue;
        }
        strip(
            m,
            a,
            b,
            x - 0.84 * s,
            u - 0.84 * s,
            -0.49,
            -0.49,
            0.84 * s,
            0.,
            CONCRETE,
        );
        strip(
            m,
            a,
            b,
            x - 0.84 * s,
            u - 0.84 * s,
            -0.65,
            -0.65,
            0.,
            0.16,
            STEEL,
        );
        if raised {
            strip(m, a, b, x, u, -0.61, -0.61, 0., 0.83, 0x8a8980);
            for y in [0.51, 0.94] {
                strip(m, a, b, x, u, y, y, 0., 0.055, 0x6a766e)
            }
            m.beam(a.at(x, 0.19, 0.), a.at(x, 0.99, 0.), 0.077, 0.07, STEEL);
        } else {
            strip(
                m,
                a,
                b,
                x - 0.38 * s,
                u - 0.38 * s,
                -0.482,
                -0.482,
                0.046 * s,
                0.,
                0x524f4c,
            );
        }
    }
    if raised {
        m.quad(
            a.at(edge(a, -1.), ya, 0.),
            a.at(edge(a, 1.), ya, 0.),
            b.at(edge(b, 1.), ya, 0.),
            b.at(edge(b, -1.), ya, 0.),
            0x565951,
        );
    }
}

fn pier(m: &mut Mesh, land: &Land, f: Frame, river: bool, station: bool) {
    let p = axis(f);
    if land.konkuk.is_some() && k2_konkuk::pier(m, land, f, p) {
        return;
    }
    if k2_seongsu_streets::deck(p) {
        land.atlas.seongsu.support(m, land, &[p], f.f, width(f));
        return;
    }
    let foot = land.ground(p.x, p.z).min(p.y - 3.3) - 1.1;
    let h = p.y - foot;
    let width = if station { 19.4 } else { 2. * width(f) };
    let mid = offset(f) * 0.5;
    block(m, f, [mid, -2.04, 0.], [width, 1.21, 2.73], 0x96948b);
    for s in [-1., 1.] {
        let x = mid + s * 2.93;
        let high = f.at(x, -2.34, 0.);
        let foot = Vec3::new(high.x, foot, high.z);
        m.beam(foot, high, 1.84, 2.14, 0xada89c);
        m.beam(
            high - Vec3::Y * 1.85,
            f.at(x + s * 1.45, -2.39, 0.),
            1.25,
            2.1,
            CONCRETE,
        );
        if river {
            block(m, f, [x, -h + 1.68, 0.], [4.89, 2.65, 4.76], 0x68665f);
        }
    }
}

fn railway_bridge(m: &mut Mesh, a: Frame, b: Frame, code: &str, index: i32) {
    let mid = offset(a) * 0.5;
    let end = offset(b) * 0.5;
    match code {
        "K7" | "Ke" => {
            // Road deck above the lower rail level of Cheongdam and Yeongjong.
            let w = if code == "K7" { 12.6 } else { 19. };
            strip(m, a, b, mid - w, end - w, 7.45, 7.45, w * 2., 0., 0x47484b);
            strip(m, a, b, mid - w, end - w, 6.96, 6.96, w * 2., 0., 0x71878b);
            strip(
                m,
                a,
                b,
                mid - 0.18,
                end - 0.18,
                8.22,
                8.22,
                0.36,
                0.,
                CONCRETE,
            );
            strip(m, a, b, mid, end, 7.45, 7.45, 0., 0.77, CONCRETE);
            for s in [-1., 1.] {
                strip(
                    m,
                    a,
                    b,
                    mid + w * s,
                    end + w * s,
                    6.96,
                    6.96,
                    0.,
                    1.29,
                    0x9c9e94,
                );
                for k in 1..=3 {
                    let x = mid + s * (w - 0.5) * k as f32 / 3.;
                    if k == 3 || index % 2 == 0 {
                        strip(m, a, b, x, x, 7.48, 7.48, 0.118, 0., 0xebeadd)
                    }
                }
                let seed = hash(index, s as i32);
                if seed % 6 == 0 {
                    let lane = (seed % 3) as f32;
                    let x = mid + s * (lane + 0.5) * (w - 0.5) / 3.;
                    let c = [0xa7a7a5, 0xe2e0d9, 0x343a47, 0x626879][(seed >> 6) as usize % 4];
                    block(m, a, [x, 8.04, 0.], [1.84, 0.81, 4.46], c);
                    block(m, a, [x, 8.64, 0.], [1.72, 0.58, 2.68], REFLECT | 0x38424f);
                    block(m, a, [x, 8.93, 0.], [1.66, 0.11, 2.5], c);
                }
                if index.rem_euclid(6) == 0 {
                    block(
                        m,
                        a,
                        [mid + s * (w - 0.26), 11.29, 0.],
                        [0.131, 7.6, 0.131],
                        STEEL,
                    );
                    block(
                        m,
                        a,
                        [mid + s * (w - 1.15), 15.03, 0.],
                        [1.94, 0.12, 0.12],
                        STEEL,
                    );
                    block(
                        m,
                        a,
                        [mid + s * (w - 2.), 14.93, 0.],
                        [0.78, 0.15, 0.26],
                        LIT | 0xffebd2,
                    );
                }
                if code == "K7" {
                    continue; // Lower deck and supports belong to cheongdam::segment.
                }
                let x = mid + s * 4.62;
                strip(m, a, b, x, end + s * 4.62, 6.03, 6.03, 0., 0.95, 0x4d686c);
                if index.rem_euclid(8) == 0 {
                    block(m, a, [x, 2.98, 0.], [0.83, 7.8, 1.14], 0x758a88);
                    for k in [-1., 1.] {
                        m.beam(
                            a.at(x, 0.18, 0.),
                            a.at(x + s * 2.15, 6.7, k * 5.18),
                            0.62,
                            1.09,
                            0xb6b5ac,
                        )
                    }
                    block(m, a, [mid, 6.72, 0.], [2. * w, 0.58, 1.14], 0x6c7879);
                }
            }
        }
        "K1" | "K1S" | "K1D" | "K1G" | "Kc" | "K2" | "K2D" | "K2S" => {
            // Riveted through trusses on the Han railway crossing.
            let color = if code == "K2" { 0x729297 } else { 0x628179 };
            for s in [-1., 1.] {
                let x = mid + s * (width(a) + 0.21);
                let u = end + s * (width(b) + 0.21);
                strip(m, a, b, x, u, 7.68, 7.68, 0., 0.48, color);
                let (l, h) = if index & 1 == 0 {
                    (-0.6, 7.94)
                } else {
                    (7.94, -0.6)
                };
                m.beam(a.at(x, l, 0.), b.at(u, h, 0.), 0.265, 0.31, color);
                if index % 2 == 0 {
                    block(m, a, [x, 3.64, 0.], [0.32, 8.60, 0.35], color);
                    m.beam(
                        a.at(x, 5.73, 0.),
                        a.at(x - s * 1.92, 7.88, 0.),
                        0.18,
                        0.19,
                        color,
                    );
                }
            }
            if index % 2 == 0 {
                block(
                    m,
                    a,
                    [mid, 7.9, 0.],
                    [2. * width(a) + 0.87, 0.36, 0.48],
                    color,
                );
            }
        }
        _ => (),
    }
}

fn overhead(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    d: f32,
    indoor: bool,
    station: bool,
    rigid: bool,
    next_rigid: bool,
    inner_insets: Option<[f32; 2]>,
    vaulted: bool,
    cantilever: bool,
) {
    if a.wire <= 0. || b.wire <= 0. {
        return;
    }
    let zig = |d: f32, rigid: bool| {
        if rigid {
            0.
        } else {
            ((d.rem_euclid(80.) - 40.).abs() * 0.012) - 0.24
        }
    };
    let support = (d / 5.).round() as i32 % 8 == 0;
    let mid = offset(a) * 0.5;
    let contact = |f: Frame| f.wire;
    let count = if inner_insets.is_some() {
        4
    } else if a.gap.max(b.gap) < 0.1 {
        1
    } else {
        2
    };
    for k in 0..count {
        let (x, u) = match inner_insets {
            Some([p, q]) if k == 2 => (a.side * p, b.side * q),
            Some([p, q]) if k == 3 => (offset(a) - a.side * p, offset(b) - b.side * q),
            _ => (track_axis(a, k), track_axis(b, k)),
        };
        let p = a.at(x + zig(d, rigid), contact(a), 0.);
        let q = b.at(u + zig(d + 5., next_rigid), contact(b), 0.);
        m.beam(
            p,
            q,
            if rigid { 0.097 } else { 0.036 },
            if rigid { 0.10 } else { 0.031 },
            0x725035,
        );
        if rigid {
            strip(
                m,
                a,
                b,
                x - 0.065,
                u - 0.065,
                contact(a) + 0.08,
                contact(b) + 0.08,
                0.13,
                0.,
                0xb3b7b0,
            )
        } else {
            let sag = |d: f32| {
                let t = d.rem_euclid(40.) / 40.;
                0.85 - 1.84 * t * (1. - t)
            };
            let r = p + Vec3::Y * sag(d);
            m.beam(r, q + Vec3::Y * sag(d + 5.), 0.031, 0.031, 0x413b34);
            m.beam(p, r, 0.021, 0.021, 0x51463a);
        }
        if support {
            let s = if k % 2 == 0 { -a.side } else { a.side };
            // Chungmuro's rigid conductor hangs directly from the vault.
            // Its spring is at 3.23 m and its crown at 6.89 m.
            let top = if vaulted {
                let t = (a.gap * 0.5) / (width(a) + 0.75);
                3.23 + (6.89 - 3.23) * (1. - t * t).sqrt()
            } else if indoor || station {
                6.59
            } else {
                7.08
            };
            let h = (top - contact(a) - if rigid { 0.06 } else { 0.87 }).max(0.1);
            block(m, a, [x, top - h * 0.5, 0.], [0.112, h, 0.128], 0x675245);
            for i in 1..4 {
                block(
                    m,
                    a,
                    [x, top - h * (i as f32) * 0.25, 0.],
                    [0.231, 0.055, 0.231],
                    0x6e4937,
                );
            }
            m.beam(a.at(x, top - h, 0.), p, 0.044, 0.044, STEEL);
            if !indoor && !station && k < 2 {
                m.beam(
                    p,
                    a.at(x + s * 2.62, contact(a) + 0.21, 0.),
                    0.062,
                    0.071,
                    STEEL,
                )
            }
        }
    }
    if !support || vaulted {
        return;
    }
    let w = width(a);
    if indoor || station {
        block(m, a, [mid, 6.60, 0.], [2. * w, 0.19, 0.22], STEEL);
        return;
    }
    for s in [-1., 1.] {
        let x = mid + s * (w - 0.38);
        block(m, a, [x, 0.26, 0.], [0.55, 1.57, 0.57], 0x7b766d);
        block(m, a, [x, 4.42, 0.], [0.263, 7.02, 0.259], 0xa2a69e);
        block(m, a, [x, 4.42, 0.], [0.17, 6.95, 0.282], 0x7f8984);
        for y in [1.27, 1.61, 1.95] {
            block(m, a, [x, y, 0.], [0.275, 0.17, 0.27], 0x33332f);
            block(m, a, [x, y + 0.162, 0.], [0.275, 0.145, 0.27], 0xe7ab29);
        }
        m.beam(
            a.at(x, 4.9, 0.),
            a.at(x - s * 1.39, 7.16, 0.),
            0.13,
            0.12,
            STEEL,
        );
    }
    if cantilever {
        for side in [-1., 1.] {
            block(
                m,
                a,
                [mid + side * (w - 1.9), 7.08, 0.],
                [3.4, 0.14, 0.15],
                STEEL,
            );
        }
        return;
    }
    for y in [7.08, 7.74] {
        block(m, a, [mid, y, 0.], [2. * w, 0.134, 0.14], 0x909a98);
    }
    for i in 0..10 {
        let p = mid - w + i as f32 * 0.2 * w;
        let (y, h) = if i % 2 == 0 {
            (7.11, 7.72)
        } else {
            (7.72, 7.11)
        };
        m.beam(
            a.at(p, y, 0.),
            a.at(p + w * 0.2, h, 0.),
            0.069,
            0.073,
            STEEL,
        );
    }
}

fn tunnel(m: &mut Mesh, a: Frame, b: Frame, index: i32, round: bool, portal: bool) {
    let mid = offset(a) * 0.5;
    let end = offset(b) * 0.5;
    let half = width(a) + 0.44;
    let half_end = width(b) + 0.44;
    let wall = if round { 3.8 } else { 6.83 };
    let base_color = CAST | shade(0xb5b2ad, 1. + (index.rem_euclid(5) as f32 - 2.) * 0.012);
    for s in [-1., 1.] {
        let x = mid + s * half;
        let u = end + s * half_end;
        strip(m, a, b, x, u, -0.74, -0.74, 0., wall + 0.74, base_color);
        strip(
            m,
            a,
            b,
            x - s * 0.09,
            u - s * 0.09,
            0.22,
            0.22,
            0.,
            0.32,
            0x464e4b,
        );
        for h in [0.95, 1.24, 2.34] {
            strip(
                m,
                a,
                b,
                x - s * 0.19,
                u - s * 0.19,
                h,
                h,
                0.,
                0.088,
                0x3a3d41,
            )
        }
        block(m, a, [x - s * 0.13, 1.51, 0.], [0.26, 2.48, 0.11], 0x626667);
        if index.rem_euclid(3) == 0 {
            block(m, a, [x - s * 0.23, 3.03, 0.], [0.3, 0.22, 1.82], 0x60676a);
            block(
                m,
                a,
                [x - s * 0.38, 3.01, 0.],
                [0.03, 0.135, 1.57],
                LIT | 0xe5f5e5,
            );
        }
        if index.rem_euclid(19) == 1 {
            block(m, a, [x - s * 0.32, 1.52, 0.], [0.41, 0.74, 0.49], 0x973b32);
            block(
                m,
                a,
                [x - s * 0.56, 1.74, 0.],
                [0.12, 0.118, 0.16],
                LIT | 0xff3d28,
            );
        }
        if portal {
            block(m, a, [x, 3.13, 0.], [0.71, 7.88, 0.88], 0x918a7d)
        }
    }
    if round {
        let cap = |f: Frame, s: f32| {
            let t = std::f32::consts::PI * s / 10.;
            f.at(
                offset(f) * 0.5 + (width(f) + 0.44) * t.cos(),
                wall + 3.88 * t.sin(),
                0.,
            )
        };
        for i in 0..10 {
            let n = i as f32;
            m.quad(
                cap(a, n),
                cap(b, n),
                cap(b, n + 1.),
                cap(a, n + 1.),
                shade(base_color, 1. - (n - 5.).abs() * 0.025),
            );
        }
    } else {
        m.quad(
            a.at(mid - half, wall, 0.),
            a.at(mid + half, wall, 0.),
            b.at(end + half_end, wall, 0.),
            b.at(end - half_end, wall, 0.),
            base_color,
        );
        if index.rem_euclid(3) == 0 {
            block(
                m,
                a,
                [mid, wall - 0.08, 0.],
                [half * 2., 0.17, 0.21],
                0x646567,
            )
        }
    }
    if portal {
        block(
            m,
            a,
            [mid, 7.61, 0.],
            [2. * half + 1.65, 1.88, 0.85],
            0x8e8980,
        )
    }
}

fn circle_column(m: &mut Mesh, f: Frame, x: f32, y: f32, r: f32, h: f32, c: u32) {
    let p = |i: i32| {
        let angle = i as f32 * std::f32::consts::TAU / 10.;
        f.at(x + r * angle.cos(), y, r * angle.sin())
    };
    for i in 0..10 {
        let (a, b) = (p(i), p(i + 1));
        let up = f.up * h;
        m.quad(a, b, b + up, a + up, c)
    }
}

// Build the actual stop names from the local Korean typeface. One quad per
// horizontal ink run avoids a separate texture or text-rendering pipeline.
fn inscription(
    m: &mut Mesh,
    text: &str,
    origin: Vec3,
    right: Vec3,
    up: Vec3,
    w: f32,
    height: f32,
    color: u32,
) {
    inscription_at_scale(m, text, origin, right, up, w, height, color, 1.);
}

fn inscription_at_scale(
    m: &mut Mesh,
    text: &str,
    origin: Vec3,
    right: Vec3,
    up: Vec3,
    w: f32,
    height: f32,
    color: u32,
    scale: f32,
) {
    // Station names among these use the baked Seoul Namsan artwork.
    crate::fonts::name(
        m,
        Some(crate::fonts::Style::Seoul),
        text,
        origin,
        right,
        up,
        w,
        height,
        color,
        crate::fonts::INSCRIPTION * scale,
    );
}

fn nameplate(m: &mut Mesh, route: &Route, stop: &Stop, f: Frame, p: f32, side: f32, compact: bool) {
    if korail_signs::nameplate(m, route, stop, f, p, side, compact) {
        return;
    }
    let korail = crate::fonts::korail_sign(&route.code, f.tunnel);
    let (w, h) = if compact { (0.91, 0.99) } else { (3.2, 0.81) };
    let y = 2.89;
    let line = if korail { 0x215780 } else { route.color };
    block(m, f, [p, y, 0.], [0.112, h + 0.08, w + 0.08], 0x242d37);
    block(m, f, [p - side * 0.065, y, 0.], [0.035, h, w], 0xe8e9df);
    block(
        m,
        f,
        [p - side * 0.089, y - h * 0.41, 0.],
        [0.03, h * 0.18, w],
        line,
    );
    let center = f.at(p - side * 0.105, y + 0.066, 0.);
    let face = crate::fonts::station(&route.code, f.tunnel);
    let style = crate::fonts::station_style(&route.code, f.tunnel);
    if compact {
        crate::fonts::name(
            m,
            style,
            &stop.name,
            center + f.up * 0.073,
            -f.f * side,
            f.up,
            w * 0.84,
            0.27,
            0x22272b,
            24.,
        );
        crate::fonts::lettering(
            m,
            face,
            &stop.code,
            center - f.up * 0.14,
            -f.f * side,
            f.up,
            w * 0.73,
            0.145,
            line,
            24.,
        );
    } else {
        crate::fonts::name(
            m,
            style,
            &stop.name,
            center - f.f * side * 0.295,
            -f.f * side,
            f.up,
            w * 0.69,
            0.373,
            0x22272b,
            24.,
        );
        crate::fonts::lettering(
            m,
            face,
            &stop.code,
            center + f.f * side * 1.14,
            -f.f * side,
            f.up,
            0.61,
            0.242,
            line,
            24.,
        );
    }
}

fn platform_side(centre: Frame, stop: &Stop) -> f32 {
    if centre.gap < 2. || (stop.side == centre.side && centre.gap >= 6.) {
        stop.side
    } else {
        -centre.side
    }
}

// One five-metre bay per boarding face (half the deck for islands).
type PlatformBay = fn(&mut Mesh, Frame, Frame, f32, f32, f32, f32, f32, bool);

fn platform_bay(route: &str, stop: &str) -> Option<PlatformBay> {
    Some(match (route, stop) {
        ("K1" | "K1S" | "K1D", "127") => k1_dongmyo::bay,
        ("K1" | "K1S" | "K1D", "128") => k1_dongdaemun::bay,
        ("K1" | "K1S" | "K1D", "130") => k1_jongno3::bay,
        ("K1" | "K1S" | "K1D", "131") => k1_jonggak::bay,
        ("K2", "210") => k2_ttukseom::bay,
        ("K2", "212") => k2_konkuk::bay,
        ("K2", "213") => k2_guui::bay,
        ("K2", "214") => k2_gangbyeon::bay,
        ("K2", "215") => k2_jamsillaru::bay,
        ("K2", "231") => k2_sindaebang_guro::bay::<false>,
        ("K2", "232") => k2_sindaebang_guro::bay::<true>,
        ("K2", "233") => k2_west_canopy::bay::<false>,
        ("K2", "237") => k2_west_canopy::bay::<true>,
        ("K2S", "211-1") => k2_yongdap::bay,
        ("K3", "327") => k3_gyeongbokgung::bay,
        ("K3", "328") => k3_anguk::bay,
        ("K3", "331") => k3_chungmuro::bay,
        ("K3", "350") => k3_garak::bay,
        ("Ke", "A11") => airport_t2::bay,
        ("Kb", "I201" | "I202") => incheon_skylight::bay,
        _ => return None,
    })
}

// Extra Line 1/2 dressing for one five-metre bay of one boarding face. Drawn
// after the shared fittings and any dedicated hall above; skips outer faces.
type K12Bay = fn(&mut Mesh, &Route, &Stop, Frame, Frame, f32, f32, f32, f32, f32, bool, i32, bool);

fn k12_bay(route: &str, stop: &str) -> Option<K12Bay> {
    // "100-3" -> (100, 3); "P157-1" -> south (157, 1).
    let (south, body) = match stop.strip_prefix('P') {
        Some(rest) => (true, rest),
        None => (false, stop),
    };
    let mut parts = body.splitn(2, '-');
    let n: i32 = parts.next()?.parse().ok()?;
    let sub: i32 = match parts.next() {
        Some(s) => s.parse().ok()?,
        None => 0,
    };
    Some(match route {
        "K1" | "K1S" | "K1D" | "K1G" if south => match n {
            142..=150 if sub == 0 || (n == 144 && sub == 1) => k12_anyang::bay,
            151..=164 if sub == 0 || (n == 157 && sub == 1) => k12_suwon::bay,
            165..=177 if sub == 0 => k12_cheonan::bay,
            _ => return None,
        },
        "K1" | "K1S" | "K1D" | "K1G" => match n {
            // 100-3, 100-2, 100-1 and 100 share the north group.
            100 if sub <= 3 => k12_north::bay,
            101..=109 if sub == 0 => k12_north::bay,
            110..=123 if sub == 0 => k12_dobong::bay,
            124..=133 if sub == 0 => k12_central::bay,
            134..=141 if sub == 0 => k12_yongsan::bay,
            142..=151 if sub == 0 => k12_bucheon::bay,
            152..=161 if sub == 0 => k12_incheon::bay,
            _ => return None,
        },
        // Both branches, junction stops included; K2's own 234 stays Hongdae.
        "K2S" if !south && n == 211 && sub <= 4 => k12_branch::bay,
        "K2D" if !south && n == 234 && sub <= 4 => k12_branch::bay,
        "K2" if sub == 0 => match n {
            201..=208 => k12_eulji::bay,
            216..=223 => k12_gangnam::bay,
            224..=230 => k12_sadang::bay,
            234..=236 | 238..=243 => k12_hongdae::bay,
            _ => return None,
        },
        _ => return None,
    })
}

// Boarding faces the K12 dressing may touch. At Seongsu the K2S export
// runs on the outer pair, so faces 2 and 3 belong to the K2 main line. The
// K2D export stops at Sindorim on one road in both directions (face 0,
// Kkachisan-bound, Q43298_Sindorim_A04.JPG); the far face is unverified.
fn k12_face(route: &str, stop: &str, k: i32) -> bool {
    match (route, stop) {
        ("K2S", "211") => k < 2,
        ("K2D", "234") => k == 0,
        _ => true,
    }
}

// Height of an opaque K12 soffit spanning the face from at most 0.27 m off
// the edge, for stations whose module draws it unconditionally. Only these
// certainly bury the common aisle light (it hangs 0.33 m below the roof).
fn k12_soffit(route: &str, stop: &str, roof: f32) -> Option<f32> {
    match (route, stop) {
        // k12_eulji: `level(x(0.26), x(deck), roof - 1.26)` for 201..208.
        ("K2", "201" | "202" | "203" | "204" | "205" | "206" | "207" | "208") => Some(roof - 1.26),
        // k12_sadang: `level(x(0.27), x(deck), roof.min(5.52))` for 224..230.
        ("K2", "224" | "225" | "226" | "227" | "228" | "229" | "230") => Some(roof.min(5.52)),
        // k12_branch::soffit at roof - 0.59.
        ("K2S", "211-3" | "211-4") | ("K2D", "234" | "234-4") => Some(roof - 0.59),
        _ => None,
    }
}

// True when the renderer must also draw a separate set of sliding leaves.
fn station(m: &mut Mesh, route: &Route, stop: &Stop) -> bool {
    let screens = platform_doors::installed(route, stop);
    if screens {
        stop_target::build(m, route, stop);
    }
    // Guil is two-level; its roads, decks and platforms are one unit.
    if guro_junction::guil_station(m, route, stop) {
        return screens && stop.serve;
    }
    if light_rail_halls::station(m, route, stop) {
        // The depot has open gaps in a low rail, not sliding glass doors.
        return route.code == "Km" && stop.serve;
    }
    if suseo::station(m, route, stop) {
        return stop.serve;
    }
    if route.code == "Ka" && stop.code == "I110" {
        gyeyang::station(m, route, stop);
        return stop.serve;
    }
    if route.code == "Ke" && stop.code == "A10" {
        airport_t1::station(m, route, stop);
        return stop.serve;
    }
    gangnam_dx::station(m, route, stop);
    k4_changdong::crossing(m, route, stop);
    let changdong = k4_changdong::upper(route, stop);
    let changdong_islands = k4_changdong::islands(route, stop);
    let centre = seongsu::outer(route, stop.d);
    let exterior = k1_exterior::layout(&route.code, &stop.code);
    let yard = k1_sindorim_guro::faces(route, stop);
    let gyeongin = k1_gyeongin::Twin::at(route, stop);
    let detail = platform_bay(&route.code, &stop.code);
    let detailed_stop = detail.map(|_| stop.code.as_str());
    let terminal_two = detailed_stop == Some("A11");
    let skylight = matches!(detailed_stop, Some("I201" | "I202"));
    let konkuk = detailed_stop == Some("212");
    let wall_posts = matches!(detailed_stop, Some("231" | "232" | "233" | "237"));
    let line1_ceiling = detail.is_some() && matches!(route.code.as_str(), "K1" | "K1S" | "K1D");
    let dongdaemun = detailed_stop == Some("128");
    let line2_canopy = detail.is_some() && matches!(route.code.as_str(), "K2" | "K2S");
    let gyeongbokgung = detailed_stop == Some("327");
    let chungmuro = detailed_stop == Some("331");
    let garak = detailed_stop == Some("350");
    let oksu = route.code == "K3" && stop.code == "335";
    let seongsu = seongsu::matches(route, stop);
    let arched = oksu || seongsu;
    let sari = route.code == "Kd" && stop.code == "K250";
    let gojan = route.code == "Kd" && stop.code == "K253";
    let bubal = bubal::matches(route, stop);
    let maglev_hall = route.code == "Kp" && stop.code == "101";
    let daylight = k4_daylight::Roof::at(&route.code, &stop.code);
    let wondang = k3_wondang::matches(route, stop);
    let local_canopy = sari || gojan || bubal || maglev_hall || daylight.is_some() || wondang;
    let bokjeong = route.code == "K8" && stop.code == "820";
    let line5 = matches!(route.code.as_str(), "K5" | "K5M");
    let banghwa = line5 && stop.code == "510";
    let yeouinaru = line5 && stop.code == "527";
    let gwanghwamun = line5 && stop.code == "533";
    let line6_stop = (route.code == "K6").then_some(stop.code.as_str());
    let jangam = route.code == "K7" && stop.code == "709";
    let shed = enclosed_shed::Shed::at(&route.code, &stop.code);
    let kj = kj_skylight::Hall::at(&route.code, &stop.code);
    let gasan = route.code == "K7" && stop.code == "746";
    let seoknam = route.code == "K7" && stop.code == "761";
    let sinjeong = k2_sinjeong::Hall::at(&route.code, &stop.code);
    let open_aisle = gasan || dongdaemun || k8_aisle::matches(route, stop);
    let square_lights = k8_lights::matches(route, stop);
    let songpa = k9_songpa::Hall::at(route, stop);
    let door_pads =
        songpa.is_some() || route.code == "K8" && matches!(stop.code.as_str(), "807" | "808");
    let seonyudo = matches!(route.code.as_str(), "K9" | "K9X") && stop.code == "912";
    let dongjak = route.code == "K4" && stop.code == "431";
    let north = k4_north::Hall::at(&route.code, &stop.code);
    let jayang = route.code == "K7" && stop.code == "728";
    let custom_fittings = arched
        || north.is_some()
        || jayang
        || !yard.is_empty()
        || sinjeong.is_some()
        || seonyudo
        || dongjak
        || changdong
        || gasan
        || line1_ceiling
        || line2_canopy
        || kj.is_some()
        || exterior.is_some()
        || terminal_two
        || skylight;
    let custom_lights = custom_fittings || garak || local_canopy;
    // Yeokgok (146): k12_bucheon draws one central post row per island.
    let yeokgok = gyeongin.is_some() && stop.code == "146";
    let custom_supports = custom_fittings || local_canopy || open_aisle || gyeongbokgung || yeokgok;
    let campus = route.code == "K2" && stop.code == "209";
    if campus {
        hanyang::station(m, route, stop);
    }
    let underground = centre.tunnel;
    let start = ((stop.d - stop.length * 0.5) / 5.).round() as i32;
    let end = ((stop.d + stop.length * 0.5) / 5.).round() as i32;
    let single = centre.gap < 2.;
    let island = stop.side == centre.side && centre.gap >= 6.;
    let direction = if island || seongsu {
        centre.side
    } else if single {
        stop.side
    } else {
        -centre.side
    };
    let wall = if jayang {
        0x8bcbb6
    } else if underground {
        0xc0bdb2
    } else {
        0xbfc5c2
    };
    let trim = if jayang { 0x327c83 } else { route.color };
    let floor = if route.car_length < 17. { 1.03 } else { 1.13 };
    if maglev_hall {
        maglev_t1::hall(m, route, stop, start..end, floor);
    }
    // Seongsu and Bubal have two islands. Each pair of half-decks meets
    // at the post line; only the first pair of faces owns the canopies.
    let ends = if !yard.is_empty() {
        yard.len() as i32
    } else if seongsu || bubal || gyeongin.is_some() {
        4
    } else if single {
        1
    } else {
        2
    };
    let face = |f: Frame, k: i32| {
        if let Some(face) = yard.get(k as usize) {
            return (face.edge, face.side);
        }
        if bubal {
            return bubal::face(f, k);
        }
        if let Some(twin) = gyeongin {
            return twin.face(f, k);
        }
        let side = if k == 0 || k == 3 {
            direction
        } else {
            -direction
        };
        (track_axis(f, k) + side * 1.61, side)
    };
    let roof = if campus {
        6.57
    } else if shed.is_some() {
        enclosed_shed::BEARING
    } else if konkuk {
        // Track-spanning trusses clear the top of the 6.60 m overhead
        // crossbar (6.695 m), including the depth of their lower chords.
        7.3
    } else if detailed_stop == Some("214") {
        7.0
    } else if underground || jayang {
        6.89
    } else {
        OUTDOOR_ROOF
    };
    let k12 = k12_bay(&route.code, &stop.code);
    // Ganeung (109), Mangwolsa (112), HUFS (122): k12 modules draw the
    // outer wall above the deck; keep only the plain plinth beneath it.
    let open_wall = k12_north::replaces_wall(&route.code, &stop.code)
        || k12_dobong::replaces_wall(&route.code, &stop.code);
    for i in start..end {
        let d = i as f32 * 5.;
        let a = seongsu::outer(route, d);
        let b = seongsu::outer(route, d + 5.);
        let bay = i - start;
        if changdong {
            k4_changdong::bay(m, a, b, i == start, i + 1 == end);
        }
        let post = bay % 2 == 0 && !(oksu && (d - stop.d).abs() < 8.);
        let shared_roof = underground
            || jayang
            || (island
                && exterior.is_none()
                && !changdong_islands
                && yard.is_empty()
                && gyeongin.is_none()
                && !k12_north::replaces_roof(&route.code, &stop.code));
        // k1_exterior (Gaebong, Dongincheon) owns those two island roofs.
        if let Some(twin) = gyeongin.filter(|_| exterior.is_none()) {
            twin.roof(m, a, b, roof, post);
        }
        if !arched && !sari && !dongjak && !chungmuro && daylight.is_none() && shared_roof {
            let w = width(a)
                + if jayang {
                    2.51
                } else if island {
                    0.75
                } else {
                    5.94
                };
            let mid = offset(a) * 0.5;
            level(
                m,
                a,
                b,
                mid - w,
                mid + w,
                roof,
                if jayang { 0x507d80 } else { 0x77766f },
            );
            if post {
                block(m, a, [mid, roof - 0.24, 0.], [2. * w, 0.49, 0.48], 0x868482)
            }
            if underground && island {
                for s in [-1., 1.] {
                    let x = mid + s * w;
                    strip(m, a, b, x, x, -0.66, -0.66, 0., roof + 0.66, wall);
                    strip(
                        m,
                        a,
                        b,
                        x - s * 0.05,
                        x - s * 0.05,
                        2.52,
                        2.52,
                        0.,
                        0.46,
                        trim,
                    );
                }
            }
        }
        for k in 0..ends {
            let (edge, s) = face(a, k);
            let apron = yard.get(k as usize);
            let deck = if let Some(face) = apron {
                face.deck
            } else if bubal {
                bubal::HALF_DECK
            } else if let Some(twin) = gyeongin {
                twin.deck()
            } else if seongsu {
                seongsu::split(a) * 0.5 - 1.61
            } else if changdong_islands {
                k4_changdong::DECK
            } else if island {
                (a.gap * 0.5 - 1.61).max(1.18)
            } else if jayang {
                7.71
            } else {
                6.01
            };
            let outside = edge + s * deck;
            let outer = campus && s == -(route.dir as f32);
            let column = edge
                + s * if seongsu || bubal || yeokgok {
                    deck
                } else if let Some(profile) = daylight {
                    profile.post_inset(a)
                } else if island {
                    deck * 0.72
                } else if wall_posts {
                    // Set the shared benches against the window parapet.
                    deck - 0.88
                } else {
                    3.37
                };
            if let Some(hall) = sinjeong {
                hall.bay(m, stop, a, b, edge, s, deck, floor, bay);
            } else if let Some(draw) = detail {
                draw(m, a, b, edge, s, deck, floor, roof, post);
            } else if let Some(profile) = daylight {
                profile.bay(m, a, b, edge, s, floor, post, i + 1 == end);
            } else if bubal && k < 2 {
                bubal::canopy(m, a, b, column, floor, post, i + 1 == end);
            } else if gojan {
                gojan::bay(m, a, b, edge, s, floor, post, i + 1 == end);
            } else if wondang {
                k3_wondang::bay(m, a, b, edge, s, deck, floor, post, i + 1 == end);
            } else if seongsu && k < 2 {
                seongsu::canopy(m, a, b, edge, column, column + s * deck, floor, roof, post);
            } else if oksu {
                if k == 0 {
                    oksu_exterior::bay(m, a, b, outside, column, roof, i == start, i + 1 == end);
                }
                if i == start {
                    let (x, _) = face(centre, k);
                    oksu::parapet(m, centre, x, x + s * deck, floor);
                }
                oksu::canopy(m, a, b, edge, column, outside, floor, roof, post);
            } else if sari {
                sari::bay(
                    m,
                    a,
                    b,
                    [edge, column, outside],
                    floor,
                    roof,
                    post,
                    i + 1 == end,
                );
            } else if seonyudo {
                seonyudo::bay(m, a, b, edge, s, deck, column, floor, post);
            } else if dongjak {
                dongjak::bay(m, a, b, edge, s, post, i + 1 == end);
            } else if changdong_islands {
                k4_changdong::island(m, a, b, edge, s);
            }
            let bar = |m: &mut Mesh, t: f32, w: f32, y: f32, c: u32| {
                level(m, a, b, edge + s * t, edge + s * (t + w), y, c)
            };
            if !garak {
                bar(
                    m,
                    0.,
                    deck,
                    floor,
                    GRANITE | if jayang { 0xfffcf4 } else { 0xeee9dc },
                );
            }
            bar(m, 0., 0.23, floor + 0.013, 0x636668);
            if !campus && !door_pads {
                // On a narrow island the boxed posts at deck * 0.72 (0.58 m
                // with a k12 finish) reach over tactile::bay's guide line at
                // 2.01..2.32 m: Dongam, p1/057-154. Move the line itself to
                // 0.1 m inside the post where it still clears the warning
                // tiles by 0.6 m; elsewhere the shared layout is unchanged.
                let boxed = island
                    && !custom_supports
                    && songpa.is_none()
                    && !(bokjeong
                        || banghwa
                        || gwanghwamun
                        || yeouinaru
                        || line6_stop == Some("631"));
                let post_face = (column - edge) * s - 0.29;
                let guide = post_face - 0.1 - 0.31;
                if boxed && deck > 2.42 && post_face < 2.32 && guide > 0.84 + 0.6 {
                    // deck 2.42 keeps the warning tiles and drops the ribs.
                    tactile::bay(m, a, b, edge, s, floor, 2.42);
                    bar(m, guide, 0.31, floor + 0.017, 0xd59e38);
                    for rib in [0.047, 0.137, 0.227] {
                        bar(m, guide + rib, 0.036, floor + 0.022, 0xffcd61);
                    }
                } else {
                    tactile::bay(m, a, b, edge, s, floor, deck);
                }
            } else if campus && !outer {
                bar(m, 0.53, 0.31, floor + 0.019, 0xdca33d);
                if deck > 2.42 {
                    bar(m, 2.01, 0.31, floor + 0.017, 0xe3b84d)
                }
            }
            strip(
                m,
                a,
                b,
                edge,
                edge,
                -0.46,
                -0.46,
                0.,
                floor + 0.46,
                0x908980,
            );
            strip(
                m,
                a,
                b,
                edge - s * 0.037,
                edge - s * 0.037,
                floor - 0.21,
                floor - 0.21,
                0.,
                0.21,
                0xd4cfc2,
            );
            if apron.is_none() && !island && !campus && !local_canopy && !changdong {
                strip(
                    m,
                    a,
                    b,
                    outside,
                    outside,
                    -1.47,
                    -1.47,
                    0.,
                    floor + if seoknam || open_wall { 1.47 } else { 2.47 },
                    wall,
                );
                bar(m, 0., deck, -1.45, 0x76736e);
                if seoknam {
                    k7_seoknam::bay(m, a, b, edge, s, deck, floor, roof, post);
                } else if let Some(k1_exterior::Layout::Gwangmyeong) = exterior {
                    k1_exterior::wall(m, a, b, outside, s, floor, roof);
                } else if underground {
                    strip(
                        m,
                        a,
                        b,
                        outside,
                        outside,
                        floor + 1.,
                        floor + 1.,
                        0.,
                        roof - floor - 1.,
                        TILE | wall,
                    );
                    if !dongdaemun && sinjeong.is_none() {
                        strip(
                            m,
                            a,
                            b,
                            outside - s * 0.054,
                            outside - s * 0.054,
                            2.64,
                            2.64,
                            0.,
                            0.42,
                            route.color,
                        );
                    }
                } else if let Some(hall) = north {
                    hall.bay(m, a, b, outside, s, i + 1 == end);
                } else if let Some(shed) = shed {
                    shed.bay(m, a, b, outside, s, i + 1 == end);
                } else if jayang {
                    jayang::bay(
                        m,
                        a,
                        b,
                        [edge, column, outside],
                        [floor, roof],
                        post,
                        [i == start, i + 1 == end],
                    );
                } else if let Some(hall) = kj {
                    hall.bay(m, a, b, edge, s, deck, floor, post, i + 1 == end);
                } else if !line2_canopy && !skylight {
                    let screen = if arched {
                        crate::mesh::GLASS | 0xabbaaf
                    } else {
                        0x698792
                    };
                    if !open_wall {
                        strip(m, a, b, outside, outside, 2.09, 2.09, 0., 1.75, screen);
                        block(m, a, [outside, 3.06, 0.], [0.12, 2.12, 0.105], trim);
                    }
                    if jangam {
                        k7_jangam::bay(m, a, b, edge, s, deck, roof, i + 1 == end);
                    } else if !arched && !dongjak {
                        bar(m, -0.4, deck + 0.7, roof, 0x8b9493);
                        strip(
                            m,
                            a,
                            b,
                            edge - s * 0.41,
                            edge - s * 0.41,
                            roof - 0.32,
                            roof - 0.32,
                            0.,
                            0.38,
                            0x597581,
                        );
                    }
                }
            }
            if outer {
                continue;
            }
            if k == 0 {
                korail_led::platform_bay(m, route, stop, a, edge, s, deck, floor, roof, bay);
            }
            let mut buried_light = false;
            if let Some(dress) = k12.filter(|_| k12_face(&route.code, &stop.code, k)) {
                dress(
                    m, route, stop, a, b, edge, s, deck, floor, roof, post, bay, island,
                );
                // The light spans 1.665..1.855 m and hangs to roof - 0.389.
                buried_light = deck > 1.86
                    && k12_soffit(&route.code, &stop.code, roof).is_some_and(|y| y < roof - 0.40);
            }
            if let Some(face) = apron {
                face.bay(m, route, stop, a, b, floor, bay);
            } else if let Some(layout) = exterior {
                // One gable per whole island, from its local boarding face.
                match gyeongin {
                    Some(twin) if k < 2 => {
                        layout.bay(m, route, stop, a, b, edge, s, 2. * twin.deck(), floor, bay)
                    }
                    Some(_) => {}
                    None => layout.bay(m, route, stop, a, b, edge, s, deck, floor, bay),
                }
            } else if gasan {
                k7_gasan::bay(m, a, b, edge, s, deck, floor, roof, post);
                // Mount below the vault, clear of the stripe 54 mm off the wall.
                if bay % 8 == 4 {
                    nameplate(m, route, stop, a, outside - s * 0.12, s, false);
                }
            } else if maglev_hall {
                if bay % 8 == 4 {
                    nameplate(m, route, stop, a, outside - s * 0.12, s, false);
                }
            } else if bay % 8 == 3 && deck > 2.42 && !(bubal && k >= 2) {
                let x = edge + s * 1.89;
                if songpa.is_some() {
                    k9_songpa::sign(m, route, stop, a, x);
                } else if dongjak {
                    dongjak::display(m, a, x);
                } else if line2_canopy {
                    // Inset from the boarding edge, not world X: the opposite
                    // platform mirrors both the roof pitch and the hangers.
                    let (y, rods) = canopy_sign(&stop.code, deck, roof, a.gap);
                    let hangers = rods.map(|(inset, height)| (edge + s * inset, height));
                    suspended_sign(m, route, stop, a, x, y, 1.64, hangers, false);
                } else if local_canopy {
                    // Hang the board from two points on the sloped roof,
                    // rather than running equal-length rods through the skin.
                    let (y, mounts) = if let Some(profile) = daylight {
                        profile.sign()
                    } else if wondang {
                        (4.56, k3_wondang::mounts(deck, a.gap))
                    } else if gojan {
                        (4.98, [7.29, 6.95])
                    } else if sari {
                        (4.47, [6.34, 5.82])
                    } else {
                        (4.51, [6.36, 6.15])
                    };
                    let hangers = [(x - s * 1.04, mounts[0]), (x + s * 1.04, mounts[1])];
                    suspended_sign(m, route, stop, a, x, y, 1.64, hangers, false);
                } else {
                    let y = if seonyudo { floor + 2.98 } else { 4.98 };
                    hanging_sign(m, route, stop, a, x, y, jayang);
                }
            }
            if line6_stop == Some("610") {
                k6_eungam::bay(m, a, b, edge, s, deck, roof);
            } else if line6_stop == Some("648") {
                k6_sinnae::bay(m, a, b, edge, s, deck, roof);
            } else if matches!(line6_stop, Some("613" | "631" | "640")) {
                k6_vault::bay(m, a, b, edge, s, deck, roof);
                k6_lights::bay(m, a, b, edge, s, roof, &stop.code);
            } else if let Some(hall) = songpa {
                let index = if route.dir > 0 { bay } else { end - i - 1 };
                hall.bay(m, route, stop, a, b, edge, s, deck, floor, index, k);
            } else if square_lights {
                k8_lights::bay(m, a, edge, s, deck, roof);
            } else if !custom_lights && !buried_light {
                let light = edge + s * 1.76;
                let drop = if gyeongbokgung { 1. } else { 0.33 };
                block(
                    m,
                    a,
                    [light, roof - drop, 2.51],
                    [0.19, 0.117, 4.62],
                    LIT | 0xeaf8e9,
                );
            }
            let signed = bay % 8 == 4;
            if post && !custom_supports && songpa.is_none() {
                if bokjeong {
                    bokjeong::column(m, a, column, floor, roof, signed);
                } else if banghwa {
                    k5_banghwa::column(m, a, column, floor, roof);
                } else if gwanghwamun {
                    k5_gwanghwamun::column(m, a, column, floor, roof);
                } else if line6_stop == Some("631") {
                    k6_hangangjin::column(m, a, column, floor, roof);
                } else if yeouinaru {
                    yeouinaru::pillar(m, a, column, floor, roof, deck, bay);
                } else {
                    block(
                        m,
                        a,
                        [column, (floor + roof) * 0.5, 0.],
                        [0.51, roof - floor, 0.57],
                        wall,
                    );
                    block(m, a, [column, 1.47, 0.], [0.54, 0.68, 0.61], 0x6f7c80);
                    block(m, a, [column, 3.36, 0.], [0.56, 0.24, 0.61], trim);
                }
                if !chungmuro {
                    block(
                        m,
                        a,
                        [column - s * 0.86, roof - 0.33, 0.],
                        [4.79, 0.43, 0.41],
                        STEEL,
                    );
                }
            }
            if post
                && exterior.is_none()
                && !maglev_hall
                && songpa.is_none()
                && apron.is_none()
                && sinjeong.is_none()
            {
                if signed && kj.is_some() {
                    kj_skylight::post_sign(m, route, stop, a, outside, s);
                } else if signed && skylight {
                    nameplate(m, route, stop, a, outside - s * 0.12, s, false);
                } else if signed && !yeouinaru && !open_aisle {
                    let clearance = if detailed_stop == Some("127") {
                        0.63
                    } else if detailed_stop == Some("211-1") {
                        // Backing meets the 0.155 m half-width steel flanges.
                        0.21
                    } else if terminal_two {
                        airport_t2::RADIUS + 0.06
                    } else if gyeongbokgung {
                        0.50
                    } else if dongjak {
                        0.51
                    } else if banghwa {
                        0.55
                    } else if gwanghwamun {
                        0.52
                    } else if line6_stop == Some("631") {
                        k6_hangangjin::RADIUS + 0.06
                    } else if bokjeong {
                        bokjeong::RADIUS + 0.06
                    } else if let Some(profile) = daylight {
                        profile.radius() + 0.056
                    } else if gojan {
                        // The cranked post leans away from the boarding edge.
                        -0.11
                    } else if seonyudo {
                        0.82
                    } else {
                        0.31
                    };
                    // Seat the 112 mm backing against each wall post's inner face.
                    let backing = match detailed_stop {
                        Some("231" | "232") => outside - s * (0.28 + 0.26 + 0.056),
                        Some("233") => outside - s * (0.24 + 0.235 + 0.056),
                        Some("237") => outside - s * (0.24 + 0.23 + 0.056),
                        _ => column - s * clearance,
                    };
                    nameplate(
                        m,
                        route,
                        stop,
                        a,
                        backing,
                        s,
                        jayang || bokjeong || gyeongbokgung,
                    );
                }
                if bokjeong && bay % 8 == 2 {
                    bokjeong::bench(m, a, column, floor);
                } else if k < 2
                    && !bubal
                    && bay % 8 == 2
                    && deck > 3.
                    && !(oksu && (d + 2.14 - stop.d).abs() < 9.4)
                {
                    let x = column + s * 0.51;
                    let top = floor + 0.46;
                    block(m, a, [x, top - 0.075, 2.14], [0.55, 0.15, 2.8], 0x956b47);
                    block(
                        m,
                        a,
                        [x + s * 0.25, top + 0.205, 2.14],
                        [0.095, 0.54, 2.8],
                        0xa87348,
                    );
                    for t in [1.21, 3.04] {
                        block(m, a, [x, floor + 0.16, t], [0.37, 0.32, 0.076], STEEL)
                    }
                    if stop.serve && !island && !seongsu {
                        seated::bench(m, a, s, [x, top, 2.14], floor, 0.56);
                    }
                }
            }
            if campus {
                // Both faces, including the gates, belong to hanyang::station.
                continue;
            }
            let screens = screens && gyeongin.is_none_or(|t| t.screened(k));
            if gyeongin.is_some_and(|t| !t.screened(k)) {
                k1_gyeongin::fence(m, a, b, edge, s, floor, bay);
            }
            if screens && !konkuk && i == start {
                platform_doors::run(m, route, stop, k, s, floor, start..end, |f| face(f, k).0);
            }
            // Close the screen-door run at both ends, where the driver's
            // cab sits beyond the final passenger doorway. Include the
            // platform end wall, post, service gate and return railing.
            if i == start || i + 1 == end {
                let last = i + 1 == end;
                let frame = if last { b } else { a };
                let edge = if konkuk { edge } else { face(frame, k).0 };
                let panel = edge + s * 0.16;
                let dz = if last { -1. } else { 1. };
                let back = panel + s * (deck - 0.16) * 0.5;
                if konkuk {
                    k2_konkuk::end(m, frame, panel, back, deck, floor);
                    continue;
                }
                if screens {
                    block(m, frame, [panel, 2.49, 0.], [0.19, 2.84, 0.24], 0x929995);
                    block(
                        m,
                        frame,
                        [panel, 2.49, dz * platform_doors::GATE],
                        [0.145, 2.81, 0.091],
                        0x555b59,
                    );
                    block(
                        m,
                        frame,
                        [panel, 2.47, dz * 0.358],
                        [0.105, 1.96, 0.59],
                        0x698187,
                    );
                    block(
                        m,
                        frame,
                        [panel, 3.675, dz * 0.364],
                        [0.182, 0.365, 0.77],
                        0x566064,
                    );
                    block(
                        m,
                        frame,
                        [panel - s * 0.101, 3.67, dz * 0.367],
                        [0.018, 0.13, 0.26],
                        LIT | 0xffbc52,
                    );
                    block(
                        m,
                        frame,
                        [panel - s * 0.063, 2.35, dz * 0.37],
                        [0.036, 0.34, 0.39],
                        0xf6ede3,
                    );
                    block(
                        m,
                        frame,
                        [panel - s * 0.085, 2.45, dz * 0.37],
                        [0.018, 0.086, 0.39],
                        0xa62617,
                    );
                }
                let h = if underground { roof } else { floor };
                let low = if underground { 0. } else { -1.45 };
                block(
                    m,
                    frame,
                    [edge + s * deck * 0.5, (low + h) * 0.5, 0.],
                    [deck, h - low, 0.19],
                    wall,
                );
                if maglev_hall && last == (route.dir < 0) {
                    // The deck continues into the terminal through fare gates.
                    continue;
                }
                if !underground && !jayang {
                    if kj.is_some() {
                        kj_skylight::end_wall(m, frame, panel, outside, floor);
                        continue;
                    }
                    if skylight {
                        incheon_skylight::end_wall(m, frame, edge, s, deck, floor);
                    }
                    let n = (deck / 1.22).ceil() as i32;
                    for j in 0..=n {
                        let x = panel + s * (deck - 0.16) * j as f32 / n as f32;
                        block(m, frame, [x, floor + 0.68, 0.], [0.076, 1.41, 0.082], STEEL);
                    }
                    for h in [0.19, 0.72, 1.36] {
                        block(
                            m,
                            frame,
                            [back, floor + h, 0.],
                            [deck - 0.16, 0.073, 0.068],
                            STEEL,
                        );
                    }
                    if custom_supports {
                        continue;
                    }
                    block(
                        m,
                        frame,
                        [column, (floor + roof) * 0.5, 0.],
                        [0.48, roof - floor, 0.49],
                        wall,
                    );
                    block(
                        m,
                        frame,
                        [column - s * 0.83, roof - 0.19, 0.],
                        [4.99, 0.44, 0.34],
                        STEEL,
                    );
                }
            }
        }
    }
    if konkuk {
        platform_doors::special(m, route, stop);
    }
    if door_pads {
        for d in platform_doors::positions(route, stop) {
            let f = seongsu::outer(route, d);
            for k in 0..ends {
                let (edge, side) = face(f, k);
                k8_tactile::pad(m, f, edge, side, floor);
            }
        }
    }
    screens && stop.serve
}

const OUTDOOR_ROOF: f32 = 6.42;

// Board centre height and two (platform inset, roof height) anchors.
fn canopy_sign(stop: &str, deck: f32, roof: f32, gap: f32) -> (f32, [(f32, f32); 2]) {
    // Stay inside the continuous boarding-side lamps at Guui and Jamsillaru.
    let insets = match stop {
        "213" | "215" => [1.15, 2.63],
        _ => [0.85, 2.93],
    };
    let rods = insets.map(|d| {
        let mount = match stop {
            "210" => roof - 1.65 * d / deck,
            "212" => k2_konkuk::pitch(roof, gap, d),
            "213" => roof - 0.19 * (d + 0.4),
            "214" => roof + 1.05 * (deck - d) / (deck + 1.61 + gap * 0.5),
            "215" => roof - 0.78 * d / deck,
            "231" | "232" => k2_sindaebang_guro::pitch(roof, deck, d),
            "233" | "237" => k2_west_canopy::pitch(roof, d),
            _ => roof,
        };
        (d, mount)
    });
    // Ttukseom has a low suspended light along the middle of the board.
    let y = if stop == "210" { 4.83 } else { 4.98 };
    (y, rods)
}

// Passenger wayfinding hangs over the platform, not on the running side
// of the glass doors. A second face reads correctly on the return service.
fn hanging_sign(m: &mut Mesh, route: &Route, s: &Stop, f: Frame, x: f32, y: f32, park: bool) {
    // Keep the board below the local fixtures and terminate its rods at the soffit.
    let floor = 1.13;
    let (y, z, mount) = match (route.code.as_str(), s.code.as_str()) {
        ("K1" | "K1S" | "K1D", "127") => (floor + 2.75, 1.64, floor + 3.26),
        ("K1" | "K1S" | "K1D", "128") => (floor + 2.87, 1.64, floor + 3.72),
        // Hang between the two recessed diffuser rows at Jongno 3-ga.
        ("K1" | "K1S" | "K1D", "130") => (floor + 2.98, 2.5, floor + 3.55),
        ("K1" | "K1S" | "K1D", "131") => (floor + 2.68, 1.64, floor + 3.6),
        ("K4", "410" | "411") => (4.34, 0., k4_north::TIE),
        ("K4", "412") => (4.65, 0., 6.89),
        ("K1" | "K1S" | "K1D", "116") => (4.65, 1.64, 6.25),
        (line, code) if k2_sinjeong::Hall::at(line, code).is_some() => {
            (floor + 2.65, 1.64, floor + k2_sinjeong::HEIGHT)
        }
        // One third of the five-metre bay aligns with Jangam's canopy crossbar.
        ("K7", "709") => (y, 5. / 3., OUTDOOR_ROOF - k7_jangam::SIGN_DROP),
        ("K7", "710") | ("K8", "821") => (y, 0., enclosed_shed::BEARING),
        ("Ke", "A11") => (4.04, 1.64, airport_t2::SOFFIT),
        ("Kb", "I201" | "I202") => (4.35, 1.64, incheon_skylight::LIGHT_RAIL),
        (code, stop) if kj_skylight::Hall::at(code, stop).is_some() => {
            (4.35, 0., OUTDOOR_ROOF - 0.23)
        }
        _ => (y, 1.64, y + 1.95),
    };
    let hangers = [(x - 1.04, mount), (x + 1.04, mount)];
    suspended_sign(m, route, s, f, x, y, z, hangers, park);
}

fn suspended_sign(
    m: &mut Mesh,
    route: &Route,
    s: &Stop,
    f: Frame,
    x: f32,
    y: f32,
    z: f32,
    hangers: [(f32, f32); 2],
    park: bool,
) {
    if !park && korail_signs::suspended_sign(m, route, s, f, x, y, z, hangers, None) {
        return;
    }
    let color = if park { 0x5f7020 } else { route.color };
    let top = y + 0.39;
    for (rod, mount) in hangers {
        block(
            m,
            f,
            [rod, (top + mount) * 0.5, z],
            [0.049, mount - top, 0.049],
            0x51585a,
        )
    }
    block(m, f, [x, y, z], [3.13, 0.78, 0.141], 0x22272e);
    block(
        m,
        f,
        [x, y + 0.048, z],
        [3.05, 0.58, 0.158],
        if park { 0xdfe6dc } else { 0x1b2633 },
    );
    block(m, f, [x, y - 0.26, z], [3.04, 0.11, 0.162], color);
    for side in [-1., 1.] {
        let p = f.at(x, y + 0.035, z - side * 0.098);
        let r = f.r * side;
        let ink = if park { 0x18232e } else { LIT | 0xdce5df };
        let face = crate::fonts::station(&route.code, f.tunnel);
        crate::fonts::name(
            m,
            crate::fonts::station_style(&route.code, f.tunnel),
            &s.name,
            p + r * 0.36,
            r,
            f.up,
            2.11,
            0.375,
            ink,
            24.,
        );
        crate::fonts::lettering(
            m,
            face,
            &s.code,
            p - r * 1.03,
            r,
            f.up,
            0.66,
            0.29,
            ink,
            24.,
        );
    }
}

// Station-specific massing uses the same relative chainages as the web
// models. Dimensions below are photographic estimates, not survey data.
fn landmark(m: &mut Mesh, route: &Route, s: &Stop, land: &Land) {
    let dir = route.dir as f32;
    let at = |t: f32| route.sample(s.d + t * dir);
    let f = at(0.);
    let key = route.code.as_str();
    if f.tunnel {
        return;
    }
    if k3_wondang::matches(route, s) {
        k3_wondang::entrances(m, route, s, land);
        return;
    }
    if key == "K2" && s.code == "212" {
        k2_konkuk::concourse(m, route, s);
        return;
    }
    icheon::landmark(m, route, s, land);
    sinchon::landmark(m, route, s, land);
    geomdan::station(m, route, s, land);
    oksu_exterior::station(m, route, s, land);
    light_rail_halls::foundation(m, route, s, land);
    if key == "K7" && s.code == "728" {
        // Two blue concourses either side of Gangbyeonbuk-ro.
        for t in [-54., 55.] {
            let f = at(t);
            let mid = offset(f) * 0.5;
            block(m, f, [mid, -3.78, 0.], [24.9, 5.38, 60.1], 0x449cb5);
            block(m, f, [mid, -6.78, 0.], [25.32, 0.72, 60.36], 0x8d9da0);
            for side in [-1., 1.] {
                let x = mid + side * 12.5;
                block(m, f, [x, -4.86, 0.], [0.11, 1.61, 60.], REFLECT | 0x385368);
                for j in -15..=15 {
                    block(
                        m,
                        f,
                        [x + side * 0.06, -4.86, j as f32 * 1.95],
                        [0.053, 1.66, 0.064],
                        0xa0aba9,
                    );
                }
                inscription(
                    m,
                    "⑦ 자양역 (뚝섬한강공원)",
                    f.at(x + side * 0.12, -2.65, 0.),
                    f.f * side,
                    f.up,
                    22.,
                    1.44,
                    0x1c3557,
                );
                for k in [-20., 0., 20.] {
                    let p = f.at(mid + side * 8.95, -6.99, k);
                    let ground = land.ground(p.x, p.z) - 0.94;
                    m.beam(
                        p,
                        Vec3::new(p.x, ground.min(p.y - 0.2), p.z),
                        1.91,
                        1.91,
                        0xaca99e,
                    );
                }
            }
        }
        // The station is below the turnaround. Each carriageway has its
        // own curve and supports as it climbs out over the park.
        for i in -8..=8 {
            let a = at(i as f32 * 10.);
            let b = at(i as f32 * 10. + 10.);
            for s in [1., -1.] {
                let x = offset(a) * 0.5 + dir * (3.3 * s - 2.68);
                let z = offset(b) * 0.5 + dir * (3.3 * s - 2.68);
                let y = if s > 0. { 10.3 } else { 11.5 + i as f32 * 0.17 };
                let end = if s > 0. { 10.3 } else { y + 0.17 };
                strip(m, a, b, x - 3.25, z - 3.25, y, end, 6.5, 0., 0x454749);
                strip(
                    m,
                    a,
                    b,
                    x - 3.25,
                    z - 3.25,
                    y - 0.71,
                    end - 0.71,
                    6.5,
                    0.,
                    0x65716e,
                );
                for e in [-1., 1.] {
                    strip(
                        m,
                        a,
                        b,
                        x + e * 3.25,
                        z + e * 3.25,
                        y - 0.72,
                        end - 0.72,
                        0.,
                        1.64,
                        CONCRETE,
                    );
                }
                if i % 2 == 0 {
                    block(
                        m,
                        a,
                        [x, (y + 6.16) * 0.5, 0.],
                        [1.64, y - 6.81, 1.86],
                        CONCRETE,
                    )
                }
            }
        }
    }
    if !key.starts_with("K1") {
        return;
    }
    if s.code == "135" {
        // I'Park Mall straddles the tracks. Keep the southern throat open.
        let mid = offset(f) * 0.5 + dir * 11.;
        block(m, f, [mid, 9.91, -dir * 29.], [131., 4.8, 106.], 0xb9bab9);
        block(m, f, [mid, 17.18, -dir * 39.], [128., 10.37, 83.], 0xc7ccce);
        for y in [14.36, 18.72] {
            block(
                m,
                f,
                [mid, y, -dir * 39.],
                [128.2, 2.58, 83.19],
                REFLECT | 0x617884,
            );
        }
        for dx in [-58., -41., 39., 58.] {
            for z in [-65., -24., 16.] {
                block(
                    m,
                    f,
                    [mid + dir * dx, 2.51, dir * z],
                    [1.48, 10.07, 1.58],
                    0xaca99e,
                )
            }
        }
        for sign in [-1., 1.] {
            let p = f.at(mid, 10.04, -dir * 29. + sign * 53.16);
            crate::fonts::lettering(
                m,
                crate::fonts::station("K1", false),
                "용산역    I'PARK mall",
                p,
                f.r * sign,
                f.up,
                27.,
                2.51,
                0x1a324d,
                24.,
            );
        }
    }
    if s.code == "136" {
        // Disused conventional platform, kept bare. West of the entrance
        // the passenger bridge occupies only a short length of the station.
        for i in -9..9 {
            let a = at(i as f32 * 10.);
            let b = at((i + 1) as f32 * 10.);
            let x = offset(a) * 0.5 + dir * 22.;
            let z = offset(b) * 0.5 + dir * 22.;
            strip(m, a, b, x, z, 0.46, 0.46, 5.28 * dir, 0., 0x918b7e);
            for end in [0., 5.28] {
                strip(
                    m,
                    a,
                    b,
                    x + end * dir,
                    z + end * dir,
                    0.46,
                    0.46,
                    0.,
                    -1.72,
                    0x777267,
                )
            }
        }
        let f = at(-41.);
        block(
            m,
            f,
            [offset(f) * 0.5, 9.14, 0.],
            [54., 4.35, 14.46],
            0xaaa9a3,
        );
        block(
            m,
            f,
            [offset(f) * 0.5, 9.58, 0.],
            [54.1, 1.93, 14.61],
            REFLECT | 0x50687b,
        );
        block(
            m,
            f,
            [offset(f) * 0.5, 11.43, 0.],
            [55., 0.37, 15.2],
            0x53788c,
        );
    }
}

fn buffer_stop(m: &mut Mesh, f: Frame) {
    for side in [-1., 1.] {
        block(
            m,
            f,
            [side * 0.754, 0.54, 0.],
            [0.165, 1.32, 0.208],
            0x4d4d48,
        );
        m.beam(
            f.at(side * 0.754, 1., 0.),
            f.at(side * 0.754, 0.12, 1.46),
            0.19,
            0.17,
            0x584739,
        );
    }
    block(m, f, [0., 1., 0.], [2.56, 0.3, 0.22], 0xeee7da);
    for i in [-2, 0, 2] {
        block(
            m,
            f,
            [i as f32 * 0.487, 1., -0.14],
            [0.47, 0.3, 0.068],
            0xaa3029,
        )
    }
    block(m, f, [0., 1.42, 0.], [0.30, 0.36, 0.26], 0x323336);
    block(m, f, [0., 1.42, -0.16], [0.18, 0.19, 0.062], LIT | 0xff2d24);
}

fn third_rail(m: &mut Mesh, a: Frame, b: Frame, index: i32) {
    for k in 0..if a.gap > 0.5 { 2 } else { 1 } {
        let x = offset(a) * k as f32 + a.side * (1. - 2. * k as f32) * 1.22;
        let u = offset(b) * k as f32 + b.side * (1. - 2. * k as f32) * 1.22;
        strip(m, a, b, x - 0.09, u - 0.09, 0.22, 0.22, 0.18, 0., 0x997d49);
        strip(
            m,
            a,
            b,
            x - 0.085,
            u - 0.085,
            0.21,
            0.21,
            0.,
            -0.14,
            0x585954,
        );
        if index % 2 == 0 {
            block(m, a, [x, -0.035, 0.], [0.14, 0.46, 0.19], 0x6b4b35)
        }
    }
}

// B, A, D (local pair), C (main pair). Same OSM cross sections as
// src/scene/han.ts. Do not place the player's local on the main girders.
const HAN: [[f32; 7]; 13] = [
    [-300., -8.3, -3.9, 0., 4., 8.6, 13.1],
    [-200., -9., -4.5, 0., 4.4, 9., 13.5],
    [-100., -12.5, -8.5, 0., 4.2, 13.5, 17.6],
    [0., -14.8, -10.3, 0., 4.4, 17.1, 21.1],
    [150., -16.7, -12.6, 0., 4.4, 19.3, 23.4],
    [340., -33.8, -15.7, 0., 4.4, 21.9, 26.2],
    [475., -44.2, -17.8, 0., 4.4, 23.8, 28.2],
    [750., -53.7, -22.2, 0., 4.4, 27.6, 32.3],
    [1111., -57.5, -28.2, 0., 4.4, 32.3, 37.4],
    [1211., -58.2, -33.6, 0., 4.6, 28.7, 34.2],
    [1311., -45.4, -30.9, 0., 4.1, 19.5, 24.4],
    [1411., -29.9, -22.5, 0., 4.6, 17., 21.7],
    [1511., -24.4, -14.9, 0., 4.5, 16.7, 21.2],
];
fn local_axis(m: f32, road: usize, dir: f32) -> f32 {
    let k = HAN.partition_point(|p| p[0] < m).clamp(1, HAN.len() - 1);
    let (a, b) = (HAN[k - 1], HAN[k]);
    let u = ((m - a[0]) / (b[0] - a[0])).clamp(0., 1.);
    let row = |i: usize| a[i + 1] + (b[i + 1] - a[i + 1]) * u;
    (row(road) - row(if dir > 0. { 2 } else { 3 })) * dir
}

fn adjacent_bridges(m: &mut Mesh, r: &Route, north: f32, start: f32, end: f32) {
    let dir = r.dir as f32;
    // The first 45 percent is a girder bridge. The southern ten spans
    // have seven panels on A/B and eight on C/D.
    for (i, j) in [(0, 0), (1, 1), (4, 5)] {
        let single = i == j;
        let h = if single { 7.22 } else { 8.04 };
        let half = if single { 2.77 } else { 5.16 };
        let panels = if single { 7 } else { 8 };
        let chain = |k: i32| {
            if k <= 40 {
                1111. * 0.45 * k as f32 / 40.
            } else {
                1111. * (0.45 + 0.55 * (k - 40) as f32 / (10 * panels) as f32)
            }
        };
        for k in -29..40 + 10 * panels + 49 {
            let t = chain(k);
            let v = chain(k + 1);
            let da = north + t * dir;
            if da < start - 32. || da > end + 32. {
                continue;
            }
            let a = r.sample(da);
            let b = r.sample(north + v * dir);
            let u = (local_axis(t, i, dir) + local_axis(t, j, dir)) * 0.5;
            let q = (local_axis(v, i, dir) + local_axis(v, j, dir)) * 0.5;
            let bridge = k >= 0 && k < 40 + 10 * panels;
            let truss = bridge && k >= 40;
            let w = if single { 2.26 } else { 4.78 };
            strip(
                m,
                a,
                b,
                u - w,
                q - w,
                -0.33,
                -0.33,
                w * 2.,
                0.,
                GRAIN | 0x615549,
            );
            for road in i..=j {
                let x = local_axis(t, road, dir);
                let y = local_axis(v, road, dir);
                for s in [-1., 1.] {
                    let z = s * 0.7525;
                    strip(
                        m,
                        a,
                        b,
                        x + z - 0.05,
                        y + z - 0.05,
                        0.,
                        0.,
                        0.1,
                        0.,
                        REFLECT | 0x988475,
                    );
                }
                strip(m, a, b, x, y, 5.5, 5.5, 0.047, 0., 0x433933);
                strip(m, a, b, x, y, 6.19, 6.19, 0.041, 0., 0x52473b);
                m.quad(
                    a.at(x, 5.5, 0.),
                    a.at(x, 6.19, 0.),
                    a.at(x + 0.037, 6.19, 0.),
                    a.at(x + 0.037, 5.5, 0.),
                    0x433933,
                );
                let n = ((v - t) / 0.72).round() as i32;
                for l in 0..n {
                    let f = (l as f32 + 0.5) / n as f32;
                    let p = a.at(x, -0.149, 0.).lerp(b.at(y, -0.149, 0.), f);
                    let edge = a.r * 1.21;
                    let dz = a.f * 0.244;
                    m.quad(
                        p - edge,
                        p + edge,
                        p + edge + dz,
                        p - edge + dz,
                        GRAIN | 0x908177,
                    );
                }
            }
            let pole = if truss {
                (k - 40) % panels == 0
            } else {
                k % 3 == 0
            };
            if pole {
                for s in [-1., 1.] {
                    let x = u + s * half;
                    if x.abs() < 2.2 || (offset(a) - x).abs() < 2.2 {
                        continue;
                    }
                    block(m, a, [x, 3.38, 0.], [0.191, 7.51, 0.206], STEEL);
                }
                block(m, a, [u, 6.98, 0.], [half * 2., 0.18, 0.21], STEEL);
            }
            if !bridge {
                for s in [-1., 1.] {
                    strip(
                        m,
                        a,
                        b,
                        u + w * s,
                        q + w * s,
                        -0.33,
                        -0.33,
                        s * 1.01,
                        -2.63,
                        0x746456,
                    );
                }
                continue;
            }
            for s in [-1., 1.] {
                let x = u + half * s;
                let y = q + half * s;
                strip(
                    m,
                    a,
                    b,
                    u + w * s,
                    q + w * s,
                    -0.33,
                    -0.33,
                    0.,
                    -1.65,
                    0x487464,
                );
                // A and B share one walkway between their inner faces.
                if single
                    && s * dir == (if i == 0 { 1. } else { -1. })
                    && (local_axis(t, 0, dir) - local_axis(t, 1, dir)).abs() < 6.4
                {
                    continue;
                }
                han_rail::adjacent(m, a, b, x, y, s, h, k, truss);
            }
            if truss {
                block(
                    m,
                    a,
                    [u, han_rail::height(h, k), 0.],
                    [half * 2., 0.29, 0.31],
                    0x337659,
                )
            }
            if pole {
                let p = a.at(u, -2.1, 0.);
                let bottom = Vec3::new(p.x, 4.35, p.z);
                m.beam(p, bottom, 2. * w - 0.47, 2.72, 0xaaa494);
                block(m, a, [u, -2.16, 0.], [2. * w + 0.45, 0.89, 3.26], 0x97927f);
            }
        }
    }
}

// The walking and cycling paths are parallel to the mapped shoreline.
// The offsets and widths are indicative, the banks and islands are from
// seoul-han-water.bin. Exclude any feature crossing the running tracks.
fn riverbank(m: &mut Mesh, land: &Land, cell: Cell) {
    let Some(edges) = land.atlas.river.shore.get(&cell) else {
        return;
    };
    for &[x, z, u, v] in edges {
        let a = Vec3::new(x, 5.71, z);
        let b = Vec3::new(u, 5.71, v);
        if yeouido_park::replaces(a, b) {
            continue;
        }
        let length = a.distance(b);
        if !(1.2..=240.).contains(&length) {
            han_revetment::missing(m, land, cell, a, b);
            continue;
        }
        let p = (a + b) * 0.5;
        if ((p.x / 96.).floor() as i32, (p.z / 96.).floor() as i32) != cell {
            continue;
        }
        let (_, dist) = land.nearest(p.x, p.z);
        if !(20.0..900.0).contains(&dist) {
            continue;
        }
        let mut r = (b - a).cross(Vec3::Y).normalize();
        if land.atlas.river.wet(p.x + r.x, p.z + r.z) {
            r = -r
        }
        let side = |n: f32| r * n + Vec3::Y * (0.27 + n * 0.19);
        let run = (b - a).normalize() * 0.47;
        for (lo, hi, color) in [
            (0., 3.2, 0x969383),
            (3.2, 6.4, 0xa59f92),
            (6.4, 7.2, 0x768140),
            (7.2, 10.6, 0x965c4d),
        ] {
            m.quad(
                a - run + side(lo),
                b + run + side(lo),
                b + run + side(hi),
                a - run + side(hi),
                color,
            )
        }
        if dist < 420. && length > 14. {
            let n = (length / 14.).floor() as usize;
            for j in 0..n {
                let p = a.lerp(b, (j as f32 + 0.5) / n as f32) + r * 14.;
                if land.water(p.x, p.z) || land.nearest(p.x, p.z).1 < 15. {
                    continue;
                }
                let salt = hash(p.x as i32, p.z as i32);
                tree(
                    m,
                    p.with_y(land.ground(p.x, p.z) - 0.34),
                    5.1 + (salt % 37) as f32 * 0.1,
                    salt,
                    true,
                )
            }
        }
    }
}

fn marker(m: &mut Mesh, f: Frame, code: &str) {
    let x = if f.gap < 2. { 2.38 } else { -f.side * 2.39 };
    block(m, f, [x, 1.29, 0.], [0.114, 3.66, 0.12], 0x717778);
    block(m, f, [x, 0.13, 0.], [0.39, 0.91, 0.39], CONCRETE);
    block(m, f, [x, 3.34, 0.], [0.443, 1.24, 0.27], 0x22282a);
    for i in 0..3 {
        let y = 3.72 - i as f32 * 0.39;
        block(
            m,
            f,
            [x, y, -0.16],
            [0.295, 0.266, 0.078],
            if i == 0 {
                LIT | if code == "K1D" { 0x4ceab4 } else { 0x74ee85 }
            } else {
                0x211e1b
            },
        );
        block(m, f, [x, y + 0.16, -0.235], [0.33, 0.046, 0.24], 0x292a2a);
    }
    block(m, f, [x, 2.48, 0.], [0.38, 0.28, 0.14], 0xe1dfce);
}

static MAP: OnceLock<Atlas> = OnceLock::new();
pub(crate) const HAN_LEVEL: f32 = 5.70;

// Probe the same channel (including islands) used to build the water mesh.
pub(crate) fn han_in_view(eye: Vec3, forward: Vec3, right: Vec3, up: Vec3) -> bool {
    let Some(atlas) = MAP.get() else {
        return false;
    };
    let height = eye.y - HAN_LEVEL;
    if height <= 0.05 {
        return false;
    }
    for y in [-0.5, -0.12, 0., -0.93, 0.55] {
        for x in [0., -0.78, 0.78] {
            let ray = forward + up * y + right * x;
            if ray.y < -height / 2300. {
                let p = eye - ray * (height / ray.y);
                if atlas.river.wet(p.x, p.z) {
                    return true;
                }
            }
        }
    }
    false
}

/// What `build` actually emitted for one 5 m slice. Test builds only.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SpanTrace {
    pub d: f32,
    pub river: bool,
    pub walled: bool,
    pub custom_bridge: bool,
    pub jamsil: bool,
    /// `railway_bridge` or `jamsil::bridge` added geometry.
    pub truss: bool,
    /// Vertices `noise::screen` added.
    pub screen: usize,
}

#[cfg(test)]
thread_local! {
    pub(crate) static SPAN_TRACE: std::cell::RefCell<Option<Vec<SpanTrace>>> =
        const { std::cell::RefCell::new(None) };
}

/// A noise run overlaps the 5 m slice starting at `d`.
fn surveyed_screen(route: &Route, d: f32) -> bool {
    route.noise.iter().any(|r| r.first < d + 5. && r.last > d)
}

/// Surface height below an aerial camera near the distance d on the route.
pub fn ground_at(route: &Route, d: f32, x: f32, z: f32) -> f32 {
    let samples = (-40..=40)
        .map(|i| route.sample(d + i as f32 * 20.))
        .collect();
    Land::new(route, samples, d - 800., d + 800.).ground(x, z)
}

pub fn build(m: &mut Mesh, route: &Route, start: f32, end: f32, eye: Option<Vec3>) -> Vec<usize> {
    let mut moving = Vec::new();
    if !start.is_finite() || !end.is_finite() || end <= start {
        return moving;
    }
    // Terminal routes have only 240 m of extrapolated samples. Use the
    // mapped yard to its actual buffer stops, not the clamped tangent.
    let (mut start, mut end) = (start, end);
    if route.code == "K2S"
        && let Some(yard) = &route.east_yard
    {
        let far = yard.start + yard.sign * 5. * (yard.rows.len() - 1) as f32;
        if start <= yard.start && end >= yard.start {
            if yard.sign < 0. {
                start = far
            } else {
                end = far
            }
        }
    }
    let lo = (start / 5.).floor() as i32;
    let hi = (end / 5.).ceil() as i32;
    let bubal = route.stops.iter().find(|s| bubal::matches(route, s));
    let envelope = |f, d| bubal.map_or(f, |stop| bubal::outer(f, stop, d));
    let yards: Vec<_> = route
        .stops
        .iter()
        .filter(|s| !s.aprons.is_empty())
        .collect();
    let mut samples = (lo..=hi)
        .step_by(4)
        .filter(|i| {
            route
                .east_yard
                .as_ref()
                .is_none_or(|y| y.bay(*i as f32 * 5.).is_none())
        })
        .map(|i| {
            let d = i as f32 * 5.;
            let f = envelope(seongsu::outer(route, d), d);
            yards
                .iter()
                .find(|s| (d - s.d).abs() <= s.length * 0.5 + 15.)
                .map_or(f, |s| k1_sindorim_guro::clearance(f, s))
        })
        .collect::<Vec<_>>();
    let junctions = route.seongsu.iter().chain(route.east_yard.iter());
    for junction in junctions.clone() {
        junction.clearance(&mut samples, start, end);
    }
    let guro = guro_junction::find(route);
    if let Some(guro) = guro {
        guro.clearance(&mut samples, start, end);
    }
    let surface = samples.iter().any(|f| !f.tunnel);
    let land = Land::new(route, samples, start, end);
    if surface || eye.is_some() {
        landscape(
            m,
            &land,
            route,
            City {
                eye,
                buried: !surface,
            },
        );
    }
    if surface {
        kj_hoeryong_city_hall::build(m, route, &land, start, end);
        k12_central_runs::draw(m, route, start, end);
        k12_north_runs::draw(m, route, start, end);
        k12_incheon_runs::draw(m, route, start, end);
        k12_gyeongbu_runs::draw(m, route, start, end);
        k12_south_runs::draw(m, route, start, end);
        noryangjin_market::build(m, route, &land);
        ttukseom::build(m, &land);
        parked::build(m, &land);
        match route.code.as_str() {
            "Kc" => yangsu::bridge(m, &land),
            "Kd" => sorae::build(m, &land),
            _ => {}
        }
    }
    let mut stops = Vec::new();
    for (index, s) in route.stops.iter().enumerate() {
        if s.d + s.length * 0.5 < start || s.d - s.length * 0.5 > end {
            continue;
        }
        stops.push(s);
        if station(m, route, s) {
            moving.push(index);
        }
        if surface {
            landmark(m, route, s, &land)
        }
    }
    let end_buffer = route.length + route.car_length * route.cars as f32 * 0.5 + 18.;
    if start < end_buffer
        && end_buffer < end
        && route.code != "K2"
        && !(route.code == "K2S" && route.dir == -1)
    {
        buffer_stop(m, route.sample(end_buffer))
    }
    let code = route.code.as_str();
    let seongsu = route.stops.iter().find(|s| seongsu::matches(route, s));
    let near_split = |d: f32| seongsu.is_some_and(|s| (s.d - d).abs() < 280.);
    let jayang = route.stops.iter().find(|s| code == "K7" && s.code == "728");
    let sari = route
        .stops
        .iter()
        .find(|s| code == "Kd" && s.code == "K250");
    let rigid =
        |f: Frame, d: f32| f.tunnel || code == "Kg" || sari.is_some_and(|s| (s.d - d).abs() < 284.);
    let sample = |s: f32| {
        let mut f = seongsu::outer(route, s);
        if f.wire > 0. {
            f.wire = (-4..=4)
                .map(|k| route.sample(s + k as f32 * 5.).wire)
                .sum::<f32>()
                / 9.;
        }
        f
    };
    let north = route
        .stops
        .iter()
        .find(|s| code.starts_with("K1") && s.code == "135")
        .map(|s| s.d + route.dir as f32 * 995.4);
    if let Some(north) = north {
        adjacent_bridges(m, route, north, start, end)
    }
    let upper_deck = yeongjong::lower_decks(m, route, start, end);
    let dongjak = dongjak_bridge::draw(m, route, &land, start, end);
    let gapyeong = gapyeong::draw(m, route, &land, start, end);
    k4_twist::draw(m, route, start, end);
    let ungilsan = route
        .stops
        .iter()
        .find(|s| code == "Kc" && s.code == "K129");
    let mut raised = false;
    for i in lo..hi {
        let d = i as f32 * 5.;
        if let Some((junction, bay)) = junctions
            .clone()
            .find_map(|j| j.bay(d + 2.5).map(|i| (j, i)))
        {
            junction.draw(m, &land, bay);
            raised = true;
            continue;
        }
        if let Some(guro) = guro.filter(|g| g.contains(d + 2.5)) {
            guro.draw(m, &land, route, d);
            raised = true;
            continue;
        }
        let (a, b) = k4_twist::segment(route, d, sample(d), sample(d + 5.));
        let (outer_a, outer_b) = (envelope(a, d), envelope(b, d + 5.));
        let passing = outer_a.gap > a.gap || outer_b.gap > b.gap;
        let inner = near_split(d + 2.5) && (seongsu::split(a) > 0. || seongsu::split(b) > 0.);
        let throat = land.campus.is_some()
            && (1000.0..1038.).contains(&a.p.z)
            && hanyang::patch(a.p.x, a.p.z);
        let indoor = a.tunnel || throat;
        let station = stops
            .iter()
            .find(|s| ((s.d - d) - 2.5).abs() <= s.length * 0.5);
        let platform = station.is_some();
        let cheongdam = jayang.filter(|s| (85.0..990.0).contains(&((d - s.d) * route.dir as f32)));
        let river_crossing = north.map_or(-1., |n| (d - n) * route.dir as f32);
        let hangang = (0.0..1111.0).contains(&river_crossing);
        let jamsil = jamsil::contains(code, a, b);
        let dongho = !platform && dongho::contains(code, a, b);
        let on_dongjak = dongjak.contains(&(d + 2.5));
        let on_gapyeong = gapyeong.contains(&(d + 2.5));
        let dangsan = !indoor && !platform && dangsan::draw(m, route, d, a, b, &land);
        let covered = cheongdam.is_some() || upper_deck.contains(&(d + 2.5));
        let anyang = anyang::contains(code, a, b);
        let yangsu = ungilsan.is_some_and(|stop| yangsu::segment(m, route, stop.d, d, a, b, &land));
        let changdong = station.is_some_and(|s| k4_changdong::upper(route, s));
        let custom_bridge = on_dongjak || on_gapyeong || dangsan || yangsu;
        let crossing = covered || hangang || jamsil || dongho || anyang || custom_bridge;
        let viaduct = !indoor && surface && (land.raised(a) || crossing);
        let river = viaduct && land.wet(a);
        // docs/noise-walls/k2-east.md: line 2 crosses Jungnangcheon on a
        // walled girder deck, which the web draws without a water span.
        // Named crossings such as Jamsil and Dangsan stay open. Other
        // lines keep their riveted trusses (the Hantan approach on K1).
        let walled = river && code.starts_with("K2") && surveyed_screen(route, d);
        #[cfg(test)]
        let mut trace = SpanTrace {
            d,
            river,
            walled,
            custom_bridge,
            jamsil,
            ..SpanTrace::default()
        };
        if !dangsan {
            base(
                m,
                outer_a,
                outer_b,
                viaduct || indoor,
                platform || indoor || hangang,
            );
            if hangang {
                han_rail::walkway(m, a, b);
            }
        }
        if !passing && !indoor && !b.tunnel && !viaduct && !platform && a.gap.max(b.gap) < 6. {
            verge(m, a, b, &land);
        }
        if code == "Kp" {
            maglev::guideway(m, a, b, 0., 0.);
            if a.gap.max(b.gap) > 0.1 {
                maglev::guideway(m, a, b, offset(a), offset(b));
            }
        } else {
            // The single-track bores have a ballasted bed (2018 photograph).
            let slab = indoor && !k4_twist::bore(route, d);
            track(m, a, b, 0., slab, hash(i, 1));
            if a.gap.max(b.gap) > 0.1 {
                track(m, a, b, 1., indoor, hash(i, 2));
            }
            k1_gyeongin::tracks(m, route, d, a, b, indoor, i);
            if inner {
                let (a, b) = (seongsu::inner(a), seongsu::inner(b));
                track(m, a, b, 0., indoor, hash(i, 3));
                track(m, a, b, 1., indoor, hash(i, 4));
            } else if passing {
                track(m, outer_a, outer_b, 0., indoor, hash(i, 3));
                track(m, outer_a, outer_b, 1., indoor, hash(i, 4));
            }
        }
        if viaduct && dongho {
            dongho::segment(m, &land, a, b);
        } else if viaduct && !custom_bridge && !changdong {
            if let Some(stop) = cheongdam {
                cheongdam::segment(m, &land, route, stop, d, a, b);
            } else if (!raised || i.rem_euclid(8) == 0)
                && !samdong::clear_span(a)
                && !oksu_exterior::platform(code, station.copied())
            {
                pier(m, &land, outer_a, river, platform && !passing)
            }
            #[cfg(test)]
            let before = m.vertices.len();
            if jamsil {
                jamsil::bridge(m, a, b, i)
            } else if hangang && river_crossing >= 500. {
                han_rail::segment(m, route, d, river_crossing, eye)
            } else if covered || (river && !walled && !hangang && !anyang && code != "Ke") {
                railway_bridge(m, a, b, &route.code, i)
            }
            #[cfg(test)]
            {
                trace.truss = m.vertices.len() > before;
            }
        }
        raised = viaduct;
        if indoor && !platform {
            let portal = !throat && (!route.sample(d - 5.).tunnel || !b.tunnel);
            let round = matches!(
                route.code.as_str(),
                "K9" | "K9X" | "Kg" | "Ke" | "Ko" | "Ki" | "Kc" | "Kf" | "Kh"
            );
            if k4_twist::bore(route, d) {
                k4_twist_finish::draw(m, route, a, b, i)
            } else {
                tunnel(m, a, b, i, round, portal)
            }
        }
        if !indoor && !b.tunnel && (!river || walled) && !crossing && !platform {
            #[cfg(test)]
            let before = m.vertices.len();
            noise::screen(m, route, &land, outer_a, outer_b, d);
            #[cfg(test)]
            {
                trace.screen = m.vertices.len() - before;
            }
        }
        #[cfg(test)]
        SPAN_TRACE.with(|log| {
            if let Some(log) = log.borrow_mut().as_mut() {
                log.push(trace)
            }
        });
        if !indoor
            && !platform
            && i.rem_euclid(74) == 9
            && matches!(
                route.code.as_str(),
                "K1" | "K1S" | "K1D" | "K1G" | "Kc" | "Kf" | "Kd"
            )
        {
            marker(m, a, &route.code)
        }
        if code == "Kp" {
            continue;
        }
        if a.wire <= 0. || matches!(code, "Kb" | "Kj" | "KjD" | "Kk" | "Kl" | "Km" | "Kn") {
            third_rail(m, a, b, i)
        } else if !k4_twist::bore(route, d) {
            // One portal spans all four roads, including the approach tapers.
            let insets = if passing {
                Some([(outer_a.gap - a.gap) * 0.5, (outer_b.gap - b.gap) * 0.5])
            } else if inner {
                Some([seongsu::split(a), seongsu::split(b)])
            } else {
                None
            };
            overhead(
                m,
                outer_a,
                outer_b,
                d,
                indoor || covered,
                platform,
                rigid(a, d),
                rigid(b, d + 5.),
                insets,
                code == "K3" && station.is_some_and(|s| s.code == "331"),
                on_gapyeong,
            )
        }
    }
    if code == "Kp" {
        return moving;
    }
    let focus = (start + end) * 0.5;
    for i in (start / TIE_PITCH).floor() as i32..(end / TIE_PITCH).ceil() as i32 {
        let d = i as f32 * TIE_PITCH;
        if junctions.clone().any(|j| j.bay(d).is_some()) || guro.is_some_and(|g| g.contains(d)) {
            continue;
        }
        let f = seongsu::outer(route, d);
        let near = (d - focus).abs() < 360.;
        sleeper(m, f, i, near);
        let outer = envelope(f, d);
        if outer.gap - f.gap > 4.96 {
            sleeper(m, outer, i, near);
        }
        if near_split(d) && seongsu::split(f) > 2.48 {
            sleeper(m, seongsu::inner(f), i, near);
        }
        k1_gyeongin::ties(m, route, f, d, i, near);
    }
    moving
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jayang_and_sinnae_eaves_span_every_platform_bay() {
        let mut runs = 0;
        for route in Route::catalog() {
            // Outermost roof joint relative to each running track.
            let (code, reach, height) = match route.code.as_str() {
                "K7" => ("728", 1.61 + 7.71, 3.86),
                "K6" => ("648", 1.61 + 6.01 + 0.28, OUTDOOR_ROOF - 0.04),
                _ => continue,
            };
            let stop = route.stops.iter().find(|s| s.code == code).unwrap();
            let mut mesh = Mesh::default();
            assert!(station(&mut mesh, &route, stop));
            let start = ((stop.d - stop.length * 0.5) / 5.).round() * 5.;
            for i in 0..(stop.length / 5.).round() as usize {
                let d = start + 5. * i as f32;
                for k in 0..2 {
                    let joint = |f: Frame| {
                        let side = if k == 0 { -f.side } else { f.side };
                        f.at(track_axis(f, k) + side * reach, height, 0.)
                    };
                    let ends = [joint(route.sample(d)), joint(route.sample(d + 5.))];
                    assert!(
                        mesh.vertices.chunks_exact(4).any(|quad| {
                            ends.iter().all(|p| {
                                quad.iter()
                                    .any(|v| p.distance(Vec3::from(v.position)) < 0.01)
                            })
                        }),
                        "{code} direction {} face {k} bay {i}",
                        route.dir
                    );
                }
            }
            runs += 1;
        }
        assert_eq!(runs, 4);
    }

    #[test]
    fn canopy_signs_clear_lamps_and_reach_the_roof() {
        let (y, rods) = canopy_sign("213", 6.01, OUTDOOR_ROOF, 3.86);
        for (inset, mount) in rods {
            assert!(inset - 0.0245 > 0.84 + 0.16);
            assert!(mount > y + 0.39);
            assert!((mount - (6.344 - 0.19 * inset)).abs() < 0.001);
        }
        let (_, rods) = canopy_sign("212", 6.01, 7.3, 3.86);
        for (inset, mount) in rods {
            assert!((mount - (7.3 + 0.5 * (3.37 - inset) / 6.91)).abs() < 0.001);
        }
        let (_, rods) = canopy_sign("211-1", 6.01, OUTDOOR_ROOF, 3.86);
        assert!(rods.iter().all(|&(_, mount)| mount == OUTDOOR_ROOF));
        let (y, _) = canopy_sign("210", 6.01, OUTDOOR_ROOF, 3.86);
        let light_bottom = OUTDOOR_ROOF - 1.65 * 1.76 / 6.01 - 0.58 - 0.055 - 0.0175;
        assert!(y + 0.39 < light_bottom);
    }

    #[test]
    fn detailed_bays_match_both_directions_and_platform_layouts() {
        let mut count = 0;
        for route in Route::catalog() {
            let expected: &[&str] = match route.code.as_str() {
                "K1" | "K1S" | "K1D" => &["127", "128", "130", "131"],
                "K2" => &[
                    "210", "212", "213", "214", "215", "231", "232", "233", "237",
                ],
                "K2S" => &["211-1"],
                "K3" => &["327", "328", "331", "350"],
                "Ke" => &["A11"],
                "Kb" => &["I201", "I202"],
                _ => &[],
            };
            let mut found = 0;
            for stop in &route.stops {
                if platform_bay(&route.code, &stop.code).is_none() {
                    continue;
                }
                assert!(expected.contains(&stop.code.as_str()));
                let frame = route.sample(stop.d);
                assert_eq!(
                    frame.tunnel,
                    !matches!(route.code.as_str(), "K2" | "K2S" | "Kb")
                );
                assert_eq!(
                    frame.gap >= 6. && stop.side == frame.side,
                    matches!(stop.code.as_str(), "327" | "328" | "331" | "A11")
                );
                found += 1;
            }
            assert_eq!(found, expected.len(), "{} {}", route.code, route.dir);
            count += found;
        }
        assert_eq!(count, 2 * (3 * 4 + 10 + 4 + 1 + 2));
    }

    #[test]
    fn jungnang_girder_keeps_screens_while_jamsil_bridge_stays_open() {
        // docs/noise-walls/k2-east.md: both sides of the Jungnangcheon deck
        // after Hanyang carry walls; the Jamsil railway bridge body is open.
        for route in Route::catalog().iter().filter(|r| r.code == "K2") {
            let at = |code: &str| route.stops.iter().find(|s| s.code == code).unwrap().d;
            let lerp = |a: &str, b: &str, t: f32| at(a) + (at(b) - at(a)) * t;
            for t in [0.26, 0.3, 0.34] {
                let d = lerp("209", "210", t);
                assert!(surveyed_screen(route, d), "{} {t}", route.dir);
                let sides: Vec<f32> = route
                    .noise
                    .iter()
                    .filter(|r| r.first < d && r.last > d)
                    .map(|r| r.side)
                    .collect();
                assert!(
                    sides.contains(&-1.) && sides.contains(&1.),
                    "{} {t}",
                    route.dir
                );
            }
            for t in [0.2, 0.45, 0.7] {
                assert!(
                    !surveyed_screen(route, lerp("214", "215", t)),
                    "{} {t}",
                    route.dir
                );
            }
        }
    }

    #[test]
    fn wangsimni_ro_bridge_is_kept_beside_the_jungnang_girder() {
        // Rows from seoul-streets.bin (OSM). The 48 m shared-deck rule used
        // to drop exactly the wet spans, leaving both carriageways cut off
        // at the shoreline beside the line 2 bridge.
        let atlas = Atlas::load();
        let mut wet = 0;
        for rows in atlas.roads.values() {
            for row in rows {
                let r = row.0;
                let (x, z) = ((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);
                if !seongdong_bridge(x, z) {
                    continue;
                }
                if r[5] != 0. {
                    assert_eq!(r[4], 17., "{x} {z}");
                    wet += atlas.river.wet(x, z) as i32;
                }
            }
        }
        assert_eq!(wet, 4);
    }

    #[test]
    fn building_corner_matches_web_outline() {
        // A 20 x 10 m footprint at atan2(3, 4), rounded to milliradians.
        let (right, fwd) = building_axes(644.);
        let corner = right * 10. + fwd * 5.;
        assert!(corner.distance(Vec3::new(5., 0., 10.)) < 0.01);
    }

    #[test]
    fn map_rows_keep_the_numeric_prefix_only() {
        let row: Row<4> =
            serde_json::from_str(r#"[0,2,-3.5,5,"한강대로",{"oneway":true}]"#).unwrap();
        assert_eq!(row.0, [0., 2., -3.5, 5.]);
        let short: Row<4> = serde_json::from_str("[5,8]").unwrap();
        assert_eq!(short.0, [5., 8., 0., 0.]);
        assert_eq!(tile(-1., -251.), (-1, -2));
    }

    #[test]
    fn hangang_keeps_local_tracks_on_the_d_bridge_in_both_directions() {
        for t in (0..=1111).step_by(5) {
            let m = t as f32;
            assert_eq!(local_axis(m, 2, 1.), 0.);
            assert_eq!(local_axis(m, 3, -1.), 0.);
            assert!((local_axis(m, 3, 1.) - 4.4).abs() < 0.001);
            assert!((local_axis(m, 2, -1.) - 4.4).abs() < 0.001);
            for i in 0..5 {
                let span = local_axis(m, i + 1, 1.) - local_axis(m, i, 1.);
                let reverse = local_axis(m, i, -1.) - local_axis(m, i + 1, -1.);
                assert!(span > 3.9 && (span - reverse).abs() < 0.001);
            }
        }
    }

    #[test]
    fn han_mirror_requires_visible_water_above_the_surface() {
        MAP.get_or_init(Atlas::load);
        let eye = Vec3::new(-1730., 17., 5120.);
        let visible = |eye, direction| han_in_view(eye, direction, Vec3::X, Vec3::Z);
        assert!(visible(eye, -Vec3::Y));
        assert!(!visible(eye, Vec3::Y));
        assert!(!visible(eye.with_y(HAN_LEVEL), -Vec3::Y));
        assert!(!visible(Vec3::new(-1700., 17., 5340.), -Vec3::Y));
    }

    #[test]
    fn river_polygon_keeps_nodeulseom_dry() {
        let han = River::load();
        assert!(!han.wet(-1700., 5340.));
        assert!(han.wet(-1730., 5120.));
        assert!(han.wet(-1730., 5570.));
    }
}

#[cfg(test)]
mod span_trace_tests {
    //! Run the real `build` mesh path and check what each 5 m slice emitted.
    use super::*;

    fn traced(route: &Route, from: &str, to: &str, margin: f32) -> Vec<SpanTrace> {
        let at = |code: &str| route.stops.iter().find(|s| s.code == code).unwrap().d;
        let (a, b) = (at(from), at(to));
        let (start, end) = (a.min(b) - margin, a.max(b) + margin);
        SPAN_TRACE.with(|log| *log.borrow_mut() = Some(Vec::new()));
        let mut d = start;
        while d < end {
            let mut m = Mesh::default();
            build(&mut m, route, d, (d + 400.).min(end), None);
            assert!(!m.vertices.is_empty(), "{} {d}", route.code);
            d += 400.;
        }
        SPAN_TRACE.with(|log| log.borrow_mut().take().unwrap())
    }

    fn routes(code: &str) -> impl Iterator<Item = Route> {
        Route::catalog().into_iter().filter(move |r| r.code == code)
    }

    #[test]
    fn jungnang_girder_draws_screens_without_a_truss() {
        // docs/noise-walls/k2-east.md: walled girder deck after Hanyang.
        for route in routes("K2") {
            let spans = traced(&route, "209", "210", 0.);
            let deck: Vec<_> = spans.iter().filter(|t| t.river).collect();
            assert!(deck.len() >= 15, "{} {}", route.dir, deck.len());
            for t in deck {
                assert!(t.walled && !t.truss && t.screen > 0, "{} {t:?}", route.dir);
            }
        }
    }

    #[test]
    fn jamsil_and_dangsan_bridges_stay_open() {
        for route in routes("K2") {
            let jamsil: Vec<_> = traced(&route, "214", "215", 0.)
                .into_iter()
                .filter(|t| t.jamsil)
                .collect();
            assert!(jamsil.len() >= 200, "{} {}", route.dir, jamsil.len());
            assert!(jamsil.iter().all(|t| t.truss && !t.walled && t.screen == 0));
            let dangsan: Vec<_> = traced(&route, "237", "238", 0.)
                .into_iter()
                .filter(|t| t.custom_bridge)
                .collect();
            assert!(dangsan.len() >= 200, "{} {}", route.dir, dangsan.len());
            assert!(
                dangsan
                    .iter()
                    .all(|t| !t.truss && !t.walled && t.screen == 0)
            );
        }
    }

    #[test]
    fn gapyeong_custom_bridge_has_no_screens() {
        for route in routes("Kf") {
            let spans: Vec<_> = traced(&route, "P133", "P135", 0.)
                .into_iter()
                .filter(|t| t.custom_bridge)
                .collect();
            assert!(spans.len() >= 300, "{} {}", route.dir, spans.len());
            assert!(spans.iter().all(|t| !t.truss && !t.walled && t.screen == 0));
        }
    }

    #[test]
    fn hantan_and_han_crossings_keep_trusses_on_line_1() {
        for route in routes("K1") {
            let hantan: Vec<_> = traced(&route, "100-2", "100-1", 0.)
                .into_iter()
                .filter(|t| t.river)
                .collect();
            assert!(hantan.len() >= 40, "{} {}", route.dir, hantan.len());
            assert!(hantan.iter().all(|t| t.truss && !t.walled && t.screen == 0));
            let han: Vec<_> = traced(&route, "136", "135", 0.)
                .into_iter()
                .filter(|t| t.river)
                .collect();
            assert!(han.len() >= 150, "{} {}", route.dir, han.len());
            assert!(han.iter().any(|t| t.truss));
            assert!(han.iter().all(|t| !t.walled && t.screen == 0));
        }
    }

    #[test]
    fn guro_and_sindorim_platforms_stay_unscreened() {
        for route in routes("K1") {
            for code in ["140", "141"] {
                let stop = route.stops.iter().find(|s| s.code == code).unwrap();
                let half = stop.length * 0.5 - 5.;
                let spans: Vec<_> = traced(&route, code, code, half + 10.)
                    .into_iter()
                    .filter(|t| (t.d + 2.5 - stop.d).abs() < half)
                    .collect();
                assert!(spans.len() >= 10, "{code} {}", route.dir);
                assert!(spans.iter().all(|t| t.screen == 0 && !t.walled), "{code}");
            }
        }
    }
}

#[cfg(test)]
mod road_deck_tests {
    //! Feed OSM road rows through `city_road` with a real K2 rail corridor.
    use super::*;

    fn corridor(route: &Route, from: &str, to: &str) -> Land<'static> {
        let at = |code: &str| route.stops.iter().find(|s| s.code == code).unwrap().d;
        let (a, b) = (at(from).min(at(to)), at(from).max(at(to)));
        let samples = (0..=((b - a) / 20.) as i32)
            .map(|i| route.sample(a + i as f32 * 20.))
            .collect();
        let mut land = Land {
            atlas: MAP.get_or_init(Atlas::load),
            samples,
            campus: None,
            konkuk: None,
        };
        land.campus = Some(hanyang::Hill::new(|x, z| land.coarse_ground(x, z)));
        land
    }

    /// Wet bridge rows near the corridor: (shared deck, mesh indices).
    fn wet_decks(land: &Land) -> Vec<(bool, usize, f32, f32)> {
        let mut out = Vec::new();
        for rows in land.atlas.roads.values() {
            for row in rows {
                let r = row.0;
                let (x, z) = ((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);
                if r[5] == 0. || !land.atlas.river.wet(x, z) {
                    continue;
                }
                let (_, clearance, _) = City::default().distances(land, x, z);
                if clearance > 120. {
                    continue;
                }
                let mut m = Mesh::default();
                city_road(&mut m, land, &r, City::default());
                let shared = clearance < 48. && !seongdong_bridge(x, z);
                out.push((shared, m.indices.len(), x, z));
            }
        }
        out
    }

    #[test]
    fn wangsimni_ro_decks_reach_the_mesh_beside_the_jungnang_girder() {
        for route in Route::catalog().iter().filter(|r| r.code == "K2") {
            let land = corridor(route, "209", "210");
            let decks = wet_decks(&land);
            let seongdong: Vec<_> = decks
                .iter()
                .filter(|(_, _, x, z)| seongdong_bridge(*x, *z))
                .collect();
            assert_eq!(seongdong.len(), 4, "{}", route.dir);
            for (shared, indices, x, z) in seongdong {
                assert!(!shared && *indices > 0, "{} {x} {z}", route.dir);
            }
        }
    }

    #[test]
    fn shared_road_rail_decks_stay_with_their_bridge() {
        // Jamsil railway bridge and Cheongdam: roads within 48 m share the
        // structure, so no separate city road deck may be emitted.
        let mut checked = 0;
        for (code, from, to) in [("K2", "214", "215"), ("K7", "728", "729")] {
            for route in Route::catalog().iter().filter(|r| r.code == code) {
                let land = corridor(route, from, to);
                for (shared, indices, x, z) in wet_decks(&land) {
                    if shared {
                        assert_eq!(indices, 0, "{code} {} {x} {z}", route.dir);
                        checked += 1;
                    }
                }
            }
        }
        assert!(checked > 0);
    }
}

#[cfg(test)]
mod k12_tests {
    use super::*;

    fn id(f: Option<K12Bay>) -> Option<usize> {
        f.map(|f| f as usize)
    }

    #[test]
    fn line_one_and_two_codes_route_to_their_groups() {
        let north = Some(k12_north::bay as K12Bay as usize);
        let anyang = Some(k12_anyang::bay as K12Bay as usize);
        for code in ["100-3", "100-2", "100-1", "100", "101", "109"] {
            assert_eq!(id(k12_bay("K1", code)), north, "{code}");
        }
        assert_eq!(
            id(k12_bay("K1", "110")),
            Some(k12_dobong::bay as K12Bay as usize)
        );
        assert_eq!(
            id(k12_bay("K1D", "133")),
            Some(k12_central::bay as K12Bay as usize)
        );
        assert_eq!(
            id(k12_bay("K1", "142")),
            Some(k12_bucheon::bay as K12Bay as usize)
        );
        assert_eq!(
            id(k12_bay("K1", "161")),
            Some(k12_incheon::bay as K12Bay as usize)
        );
        for code in ["P142", "P144-1", "P150"] {
            assert_eq!(id(k12_bay("K1G", code)), anyang, "{code}");
        }
        assert_eq!(
            id(k12_bay("K2", "201")),
            Some(k12_eulji::bay as K12Bay as usize)
        );
        assert_eq!(
            id(k12_bay("K2", "230")),
            Some(k12_sadang::bay as K12Bay as usize)
        );
        assert_eq!(
            id(k12_bay("K2", "216")),
            Some(k12_gangnam::bay as K12Bay as usize)
        );
        assert_eq!(
            id(k12_bay("K1G", "139")),
            Some(k12_yongsan::bay as K12Bay as usize)
        );
        assert_eq!(
            id(k12_bay("K1D", "P157-1")),
            Some(k12_suwon::bay as K12Bay as usize)
        );
        let hongdae = Some(k12_hongdae::bay as K12Bay as usize);
        for code in ["234", "236", "238", "243"] {
            assert_eq!(id(k12_bay("K2", code)), hongdae, "{code}");
        }
        let branch = Some(k12_branch::bay as K12Bay as usize);
        for (route, code) in [
            ("K2S", "211"),
            ("K2S", "211-4"),
            ("K2D", "234"),
            ("K2D", "234-4"),
        ] {
            assert_eq!(id(k12_bay(route, code)), branch, "{route} {code}");
        }
        // Dedicated K2 halls keep their own bays only.
        for code in ["209", "210", "215", "231", "232", "233", "237"] {
            assert_eq!(k12_bay("K2", code).map(|_| ()), None, "{code}");
        }
        assert_eq!(
            id(k12_bay("K1S", "P165")),
            Some(k12_cheonan::bay as K12Bay as usize)
        );
        assert_eq!(
            id(k12_bay("K1S", "P177")),
            Some(k12_cheonan::bay as K12Bay as usize)
        );
        for code in ["P178", "P144-2", "P157-2", "100-4", "X1", ""] {
            assert_eq!(k12_bay("K1S", code).map(|_| ()), None, "{code}");
        }
        // Branch codes are strict: only each branch's own junction and stops.
        for (route, code) in [
            ("K2S", "211-5"),
            ("K2S", "234"),
            ("K2S", "P211"),
            ("K2S", "212"),
            ("K2D", "211"),
            ("K2D", "234-5"),
            ("K2D", "235"),
        ] {
            assert_eq!(k12_bay(route, code).map(|_| ()), None, "{route} {code}");
        }
    }

    // Written from the assignment ranges, independently of `k12_bay`.
    fn expected(route: &str, code: &str) -> Option<&'static str> {
        let range = |p: &'static str, lo: i32, hi: i32| (lo..=hi).map(move |n| format!("{p}{n}"));
        let groups: Vec<(&str, &[&str], Vec<String>)> = vec![
            ("north", &["K1", "K1S", "K1D", "K1G"], {
                let mut v: Vec<String> =
                    ["100-3", "100-2", "100-1", "100"].map(String::from).into();
                v.extend(range("", 101, 109));
                v
            }),
            (
                "dobong",
                &["K1", "K1S", "K1D", "K1G"],
                range("", 110, 123).collect(),
            ),
            (
                "central",
                &["K1", "K1S", "K1D", "K1G"],
                range("", 124, 133).collect(),
            ),
            (
                "yongsan",
                &["K1", "K1S", "K1D", "K1G"],
                range("", 134, 141).collect(),
            ),
            (
                "bucheon",
                &["K1", "K1S", "K1D", "K1G"],
                range("", 142, 151).collect(),
            ),
            (
                "incheon",
                &["K1", "K1S", "K1D", "K1G"],
                range("", 152, 161).collect(),
            ),
            ("anyang", &["K1", "K1S", "K1D", "K1G"], {
                let mut v: Vec<String> = range("P", 142, 150).collect();
                v.push("P144-1".into());
                v
            }),
            ("suwon", &["K1", "K1S", "K1D", "K1G"], {
                let mut v: Vec<String> = range("P", 151, 164).collect();
                v.push("P157-1".into());
                v
            }),
            (
                "cheonan",
                &["K1", "K1S", "K1D", "K1G"],
                range("P", 165, 177).collect(),
            ),
            ("eulji", &["K2"], range("", 201, 208).collect()),
            ("gangnam", &["K2"], range("", 216, 223).collect()),
            ("sadang", &["K2"], range("", 224, 230).collect()),
            (
                "hongdae",
                &["K2"],
                range("", 234, 236).chain(range("", 238, 243)).collect(),
            ),
            (
                "branch",
                &["K2S"],
                ["211", "211-1", "211-2", "211-3", "211-4"]
                    .map(String::from)
                    .into(),
            ),
            (
                "branch",
                &["K2D"],
                ["234", "234-1", "234-2", "234-3", "234-4"]
                    .map(String::from)
                    .into(),
            ),
        ];
        groups
            .into_iter()
            .find(|(_, routes, codes)| routes.contains(&route) && codes.iter().any(|c| c == code))
            .map(|(name, _, _)| name)
    }

    fn module(name: &str) -> usize {
        (match name {
            "north" => k12_north::bay as K12Bay,
            "dobong" => k12_dobong::bay,
            "central" => k12_central::bay,
            "yongsan" => k12_yongsan::bay,
            "bucheon" => k12_bucheon::bay,
            "incheon" => k12_incheon::bay,
            "anyang" => k12_anyang::bay,
            "suwon" => k12_suwon::bay,
            "cheonan" => k12_cheonan::bay,
            "eulji" => k12_eulji::bay,
            "gangnam" => k12_gangnam::bay,
            "sadang" => k12_sadang::bay,
            "hongdae" => k12_hongdae::bay,
            "branch" => k12_branch::bay,
            _ => unreachable!(),
        }) as usize
    }

    #[test]
    fn every_line_one_and_two_stop_is_routed_or_deliberately_excluded() {
        // K2 stations with their own dedicated halls keep only those.
        let dedicated = [
            "209", "210", "211", "212", "213", "214", "215", "231", "232", "233", "237",
        ];
        let mut routed = 0;
        for route in Route::catalog() {
            if !route.code.starts_with("K1") && !route.code.starts_with("K2") {
                continue;
            }
            for stop in &route.stops {
                let want = expected(&route.code, &stop.code);
                assert_eq!(
                    id(k12_bay(&route.code, &stop.code)),
                    want.map(module),
                    "{} {} -> {:?}",
                    route.code,
                    stop.code,
                    want
                );
                if want.is_some() {
                    routed += 1;
                } else {
                    assert!(
                        route.code == "K2" && dedicated.contains(&stop.code.as_str()),
                        "{} {} has no K12 group",
                        route.code,
                        stop.code
                    );
                }
            }
        }
        assert!(routed > 0);
    }

    #[test]
    fn branch_dressing_keeps_to_branch_faces() {
        let catalog = Route::catalog();
        for route in catalog
            .iter()
            .filter(|r| matches!(r.code.as_str(), "K2" | "K2S"))
        {
            let stop = route.stops.iter().find(|s| s.code == "211").unwrap();
            let f = seongsu::outer(route, stop.d);
            let raw = route.sample(stop.d).p;
            // K2 runs on the inner pair (face 2's track), K2S on the outer.
            let own = if route.code == "K2" { 2 } else { 0 };
            assert!(
                f.at(track_axis(f, own), 0., 0.).distance(raw) < 0.01,
                "{}",
                route.code
            );
        }
        assert!(k12_face("K2S", "211", 0) && k12_face("K2S", "211", 1));
        assert!(!k12_face("K2S", "211", 2) && !k12_face("K2S", "211", 3));
        // K2D uses one road at Sindorim in both directions: face 0 only.
        let ends: Vec<_> = catalog
            .iter()
            .filter(|r| r.code == "K2D")
            .map(|r| {
                r.sample(r.stops.iter().find(|s| s.code == "234").unwrap().d)
                    .p
            })
            .collect();
        assert_eq!(ends.len(), 2);
        assert!(ends[0].distance(ends[1]) < 0.05);
        assert!(k12_face("K2D", "234", 0) && !k12_face("K2D", "234", 1));
        assert!(k12_face("K2D", "234-1", 1) && k12_face("K2", "234", 1));
    }

    #[test]
    fn buried_aisle_lights_are_only_under_drawn_soffits() {
        for route in Route::catalog() {
            for stop in &route.stops {
                let roof = 6.89;
                let Some(y) = k12_soffit(&route.code, &stop.code, roof) else {
                    continue;
                };
                assert!(y < roof - 0.40, "{} {}", route.code, stop.code);
                let dress = k12_bay(&route.code, &stop.code).unwrap();
                let d = (stop.d / 5.).round() * 5.;
                let (a, b) = (route.sample(d), route.sample(d + 5.));
                let (edge, s) = (track_axis(a, 0) - a.side * 1.61, -a.side);
                let mut mesh = Mesh::default();
                dress(
                    &mut mesh, &route, stop, a, b, edge, s, 6.01, 1.13, roof, true, 4, false,
                );
                // Soffit vertices at the declared height must span the light
                // (1.665..1.855 m off the edge).
                let inset: Vec<f32> = mesh
                    .vertices
                    .iter()
                    .map(|v| Vec3::from(v.position) - a.p)
                    .filter(|p| (p.dot(a.up) - y).abs() < 0.002)
                    .map(|p| s * (p.dot(a.r) - edge))
                    .collect();
                let near = inset.iter().cloned().fold(f32::MAX, f32::min);
                let far = inset.iter().cloned().fold(f32::MIN, f32::max);
                assert!(
                    near <= 1.665 && far >= 1.855,
                    "{} {} soffit at {y}: {near}..{far}",
                    route.code,
                    stop.code
                );
            }
        }
    }

    #[test]
    fn north_replacements_drop_only_the_shared_roof_and_screen() {
        // Shared island roof and side-platform screen colours (station()).
        const ROOF: u32 = 0x77766f;
        const SCREEN: u32 = 0x698792;
        let has = |m: &Mesh, c: u32| m.vertices.iter().any(|v| v.color == c);
        let mut seen = [0; 4];
        let mut kept = [0; 2];
        for route in Route::catalog() {
            if !matches!(route.code.as_str(), "K1" | "K1S" | "K1D") {
                continue;
            }
            for stop in &route.stops {
                let Ok(n) = stop.code.parse::<u32>() else {
                    continue;
                };
                if !(101..=123).contains(&n) {
                    continue;
                }
                let f = route.sample(stop.d);
                let mut m = Mesh::default();
                station(&mut m, &route, stop);
                let tag = format!("{} {} {}", route.code, route.dir, stop.code);
                let roof = k12_north::replaces_roof(&route.code, &stop.code);
                let wall = k12_north::replaces_wall(&route.code, &stop.code)
                    || k12_dobong::replaces_wall(&route.code, &stop.code);
                if roof {
                    assert!(!has(&m, ROOF), "{tag}");
                    seen[0] += 1;
                } else if wall {
                    assert!(!has(&m, SCREEN), "{tag}");
                    seen[if stop.code == "109" { 1 } else { 2 }] += 1;
                } else if !f.tunnel && f.gap >= 6. && stop.side == f.side {
                    kept[0] += has(&m, ROOF) as usize;
                } else if !f.tunnel && f.gap >= 2. {
                    kept[1] += has(&m, SCREEN) as usize;
                }
                if roof || wall {
                    seen[3] += 1;
                }
            }
        }
        // 104 and 109 on K1/K1S both ways; 112 and 122 also on K1D.
        assert_eq!(seen, [4, 4, 12, 20]);
        // Neighbouring stations still draw the shared parts.
        assert!(kept.iter().all(|&n| n > 0), "{kept:?}");
    }

    #[test]
    fn every_line_one_and_two_station_builds_with_k12_dressing() {
        let mut drawn: HashMap<usize, usize> = HashMap::new();
        for route in Route::catalog() {
            if !route.code.starts_with("K1") && !route.code.starts_with("K2") {
                continue;
            }
            for stop in &route.stops {
                let Some(dress) = k12_bay(&route.code, &stop.code) else {
                    continue;
                };
                let mut mesh = Mesh::default();
                station(&mut mesh, &route, stop);
                for v in &mesh.vertices {
                    assert!(
                        v.position.iter().all(|c| c.is_finite()),
                        "{} {}",
                        route.code,
                        stop.code
                    );
                }
                // The module alone, on the middle bay of both faces.
                let d = (stop.d / 5.).round() * 5.;
                let (a, b) = (route.sample(d), route.sample(d + 5.));
                let mut extra = Mesh::default();
                for (k, side) in [(0, -a.side), (1, a.side)] {
                    let edge = track_axis(a, k) + side * 1.61;
                    dress(
                        &mut extra,
                        &route,
                        stop,
                        a,
                        b,
                        edge,
                        side,
                        6.01,
                        1.13,
                        OUTDOOR_ROOF,
                        true,
                        4,
                        false,
                    );
                }
                *drawn.entry(dress as usize).or_default() += extra.vertices.len();
            }
        }
        for (name, f) in [
            ("north", k12_north::bay as K12Bay),
            ("dobong", k12_dobong::bay),
            ("central", k12_central::bay),
            ("bucheon", k12_bucheon::bay),
            ("incheon", k12_incheon::bay),
            ("anyang", k12_anyang::bay),
            ("eulji", k12_eulji::bay),
            ("sadang", k12_sadang::bay),
            ("gangnam", k12_gangnam::bay),
            ("hongdae", k12_hongdae::bay),
            ("yongsan", k12_yongsan::bay),
            ("suwon", k12_suwon::bay),
            ("branch", k12_branch::bay),
            ("cheonan", k12_cheonan::bay),
        ] {
            assert!(
                drawn.get(&(f as usize)).copied().unwrap_or(0) > 0,
                "{name} drew nothing"
            );
        }
    }
}

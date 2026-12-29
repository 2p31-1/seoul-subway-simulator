//! The map around the lines as build.rs packs it: the roads, side tracks,
//! distant towers, power lines, elevations and land cover of `native/assets/data`, ready to use
//! without unzipping or reading JSON. Numbers are little-endian. Coordinates
//! are in tenths of a metre: the nearest double to a tenth is also what
//! JSON gives.
use super::cover::CoverTile;
use crate::material::KeyMap;
use crate::scene::far_land::Raster;
use crate::scene::land::{Towers, Yards};
use crate::scene::powerlines::{self, Support};
use crate::scene::road_network::{Cell, Road, RoadId};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

static STREETS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/streets.pack"));
static TOWERS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/towers.pack"));
static YARDS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/yards.pack"));
static DEM: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/dem.pack"));
static COVER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/cover.pack"));
static POWER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/power.pack"));

#[derive(Clone, Copy)]
struct Bytes(&'static [u8]);
impl Bytes {
    fn skip(&mut self, n: usize) -> &'static [u8] {
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        head
    }
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let (head, rest) = self.0.split_first_chunk().expect("a whole pack");
        self.0 = rest;
        *head
    }
    fn byte(&mut self) -> u8 {
        self.take::<1>()[0]
    }
    fn i16(&mut self) -> i16 {
        i16::from_le_bytes(self.take())
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.take())
    }
    fn i32(&mut self) -> i32 {
        i32::from_le_bytes(self.take())
    }
    fn count(&mut self) -> usize {
        u32::from_le_bytes(self.take()) as usize
    }
    fn cell(&mut self) -> Cell {
        (self.i16().into(), self.i16().into())
    }
    /// Both ends of a segment, the second as steps from the first.
    fn ends(&mut self) -> [f64; 4] {
        let (x, z) = (self.i32(), self.i32());
        let (u, v) = (x + i32::from(self.i16()), z + i32::from(self.i16()));
        [x, z, u, v].map(|v| f64::from(v) / 10.)
    }
}

/// Roads a block unpacks together.
pub const BLOCK: usize = 64;
/// The roads of the map. A block: for each road its ends, width, number of
/// column groups, flags and lanes, and then those groups.
#[derive(Clone, Debug)]
pub struct Streets {
    pub count: usize,
    starts: &'static [u8],
    names: Vec<Arc<str>>,
    rows: &'static [u8],
}
impl Streets {
    /// The roads, and which belong to each 250 m cell.
    pub fn open() -> (Self, HashMap<Cell, Range<RoadId>>) {
        let mut s = Bytes(STREETS);
        let (tiles, count, names) = (s.count(), s.count(), s.count());
        let (mut cells, mut first) = (HashMap::with_capacity(tiles), 0);
        for _ in 0..tiles {
            let (cell, end) = (s.cell(), first + s.count() as RoadId);
            cells.insert(cell, first..end);
            first = end;
        }
        let starts = s.skip(count.div_ceil(BLOCK) * 4);
        let names = (0..names).map(|_| {
            let length = s.byte().into();
            std::str::from_utf8(s.skip(length)).expect("names in UTF-8").into()
        });
        let names = names.collect();
        (Self { count, starts, names, rows: s.0 }, cells)
    }
    pub fn block(&self, i: usize) -> Box<[Road]> {
        let start = Bytes(&self.starts[i * 4..]).count();
        let mut s = Bytes(&self.rows[start..]);
        (i * BLOCK..self.count.min((i + 1) * BLOCK)).map(|_| self.road(&mut s)).collect()
    }
    fn road(&self, s: &mut Bytes) -> Road {
        let [x, z, u, v] = s.ends();
        let [width, detail, flags, lanes] = s.take();
        let mut r = Road {
            x,
            z,
            u,
            v,
            width: width.into(),
            bridge: flags & 1 != 0,
            freeway: flags & 2 != 0,
            divided: flags & 4 != 0,
            bus_lane: (flags >> 3 & 1).into(),
            crossing: (flags >> 4).into(),
            forward: (lanes & 15).into(),
            back: (lanes >> 4).into(),
            chained: detail >= 1,
            ..Road::default()
        };
        if detail >= 1 {
            (r.salt, r.chain) = (s.u16().into(), s.i32().into());
            [r.begin, r.end] = s.take().map(|b: u8| f64::from(b as i8));
        }
        if detail >= 2 {
            r.lift = s.take().map(|b: u8| b.into());
        }
        if detail >= 3 {
            [r.start, r.stop] = s.take().map(|b: u8| b.into());
            (r.centre, r.speed, r.turns) = (s.u16().into(), s.byte().into(), s.i32().into());
        }
        if detail >= 4 {
            let mut name = || s.u16().checked_sub(1).map(|i| self.names[usize::from(i)].clone());
            (r.name, r.english) = (name(), name());
        }
        r
    }
}

/// The cells in the order of the file.
fn grid<const N: usize, T: FromIterator<(Cell, Box<[[f64; N]]>)>>(bytes: &'static [u8], row: impl Fn(&mut Bytes) -> [f64; N]) -> T {
    let mut s = Bytes(bytes);
    let tiles = s.count();
    let cells = (0..tiles).map(|_| {
        let (cell, count) = (s.cell(), s.count());
        (cell, (0..count).map(|_| row(&mut s)).collect())
    });
    cells.collect()
}
/// 서울역(지상)으로 가는 선로는 급행이 달리는 곡선 그대로 놓는다(map/l1.rs).
pub fn yards() -> Yards {
    super::yard_curves::round_bends(super::map::l1::bend_bay(mapped_yards()))
}
pub(super) fn mapped_yards() -> Yards {
    grid(YARDS, Bytes::ends)
}
pub fn towers() -> Towers {
    grid(TOWERS, |s| {
        let (x, z) = (s.i32(), s.i32());
        let [w, l] = s.take::<2>();
        [x.into(), z.into(), w.into(), l.into(), s.i16().into(), s.byte().into()]
    })
}
pub fn raster() -> Raster {
    let tile = |tile: &'static [u8]| {
        let (key, samples) = tile.split_at(4);
        let samples = samples.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]));
        (Bytes(key).cell(), samples.collect())
    };
    DEM.chunks_exact(4 + 65 * 65 * 2).map(tile).collect()
}

/// Poles, towers and the spans between them, read from the pack as they are
/// asked for. Only the cells are listed at the start.
#[derive(Debug)]
pub struct Power {
    supports: &'static [[u8; 14]],
    /// The cells of the street lines and of the high voltage lines.
    pub grids: [KeyMap<i64, PowerCell>; 2],
}
/// Numbers of the supports in a cell and at the ends of its spans.
#[derive(Clone, Copy, Debug)]
pub struct PowerCell {
    supports: &'static [[u8; 4]],
    spans: &'static [[[u8; 4]; 2]],
}
impl PowerCell {
    pub fn supports(&self) -> impl ExactSizeIterator<Item = usize> {
        self.supports.iter().map(|n| u32::from_le_bytes(*n) as usize)
    }
    pub fn spans(&self) -> impl ExactSizeIterator<Item = [usize; 2]> {
        self.spans.iter().map(|s| s.map(|n| u32::from_le_bytes(n) as usize))
    }
}
impl Power {
    pub fn open() -> Self {
        let mut s = Bytes(POWER);
        let count = s.count();
        let supports = s.skip(count * 14).as_chunks().0;
        let grids = std::array::from_fn(|_| {
            let count = s.count();
            let cells = (0..count).map(|_| {
                let ((i, j), supports, spans) = (s.cell(), s.count(), s.count());
                let supports = s.skip(supports * 4).as_chunks().0;
                let spans = s.skip(spans * 8).as_chunks().0.as_chunks().0;
                (powerlines::key(i.into(), j.into()), PowerCell { supports, spans })
            });
            cells.collect()
        });
        Self { supports, grids }
    }
    pub fn count(&self) -> usize {
        self.supports.len()
    }
    pub fn support(&self, i: usize) -> Support {
        let mut s = Bytes(&self.supports[i]);
        // One pole stands at x = -0.
        let [x, z] = [s.i32(), s.i32()].map(|v| if v == i32::MIN { -0. } else { f64::from(v) / 10. });
        let (heading, height) = (s.i16().into(), s.i16().into());
        Support(x, z, heading, s.byte().into(), height, s.byte().into())
    }
}

/// The runs of every land cover tile.
pub fn cover() -> impl Iterator<Item = (Cell, &'static [u8])> {
    let mut s = Bytes(COVER);
    std::iter::from_fn(move || {
        (!s.0.is_empty()).then(|| {
            let (cell, length) = (s.cell(), s.count());
            (cell, s.skip(length))
        })
    })
}
/// The cells of a tile: a class and the length of its run less one, or 31
/// and another byte for the runs from 32.
pub fn unpack_cover(runs: &[u8]) -> Box<CoverTile> {
    let mut cells = vec![0; 65536];
    let (mut at, mut runs) = (0, runs.iter());
    while let Some(b) = runs.next() {
        let n = match b & 31 {
            31 => 32 + usize::from(*runs.next().expect("the length of a run")),
            n => usize::from(n) + 1,
        };
        cells[at..at + n].fill(b >> 5);
        at += n;
    }
    assert_eq!(at, cells.len(), "land cover runs");
    cells.into_boxed_slice().try_into().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::road_network::{RoadMap, tests::columns};
    use crate::seoul::city::unzip;
    use crate::seoul::cover::{Cover, tile_key};
    use serde::de::DeserializeOwned;

    fn json<T: DeserializeOwned>(name: &str) -> T {
        serde_json::from_slice(&unzip(&format!("data/seoul-{name}.bin")).unwrap()).unwrap()
    }
    fn tiles<T>(rows: HashMap<String, T>) -> HashMap<Cell, T> {
        rows.into_iter().map(|(k, v)| (tile_key(&k).unwrap(), v)).collect()
    }
    fn same<const N: usize>(a: &HashMap<Cell, Box<[[f64; N]]>>, b: &HashMap<Cell, Box<[[f64; N]]>>) {
        assert_eq!(a.len(), b.len());
        for (k, rows) in a {
            assert_eq!(rows.len(), b[k].len(), "{k:?}");
            assert!(rows.as_flattened().iter().zip(b[k].as_flattened()).all(|(a, b)| a.to_bits() == b.to_bits()), "{k:?}");
        }
    }
    /// Every value of the packs is the one JSON has.
    #[test]
    fn packs_equal_the_files() {
        let (roads, far): (RoadMap, HashMap<String, Box<[[f64; 6]]>>) = json("streets");
        // 차로는 자료를 푼 뒤에 고친다.
        let packed = RoadMap::open();
        let raw = packed.raw();
        assert_eq!(roads.len(), 419043);
        assert_eq!(roads.len(), packed.len());
        let cells: HashMap<Cell, _> = roads.cells().map(|c| (c, roads.range(c))).collect();
        assert_eq!(cells, packed.cells().map(|c| (c, packed.range(c))).collect());
        for id in 0..roads.len() as RoadId {
            let (a, b) = (&roads[id], &raw[id as usize]);
            assert!(columns(a).iter().zip(columns(b)).all(|(a, b)| a.to_bits() == b.to_bits()), "road {id}: {a:?} {b:?}");
            assert_eq!((&a.name, &a.english, a.chained, &a.kind), (&b.name, &b.english, b.chained, &b.kind), "road {id}");
        }
        let (far, packed): (HashMap<_, _>, _) = (tiles(far), towers());
        assert_eq!(far.len(), packed.values().count());
        for (k, rows) in &far {
            assert_eq!(Some(&**rows), packed.get(k), "{k:?}");
        }
        same(&tiles(json("yards")), &mapped_yards());
        let dem: HashMap<Cell, Box<[f64]>> = tiles(json("dem"));
        let raster = raster();
        assert_eq!(dem.len(), raster.len());
        for (k, tile) in &dem {
            assert!(tile.iter().copied().eq(raster[k].iter().map(|h| f64::from(*h))), "{k:?}");
        }
        let source = Cover::decode(&unzip("data/seoul-cover.bin").unwrap()).unwrap();
        let cover = Cover::open();
        assert_eq!((source.keys().count(), cover.keys().count()), (386, 386));
        assert!(source.keys().all(|k| source.tile(k) == cover.tile(k)));
    }
    /// 구내의 같은 토막이 두 번 들어 있지 않다. 수서 기지에서 두 way가 함께 지나는 8 m가 두 벌이라, 레일과 그 뒤의 분기기가 겹치고
    /// 앞의 분기기는 갈래가 셋으로 세어져 놓이지 않았다.
    #[test]
    fn no_piece_of_the_yards_is_there_twice() {
        let mut seen = std::collections::HashSet::new();
        let mut twice = vec![];
        for row in mapped_yards().values().flatten() {
            let [x, z, u, v] = row.map(f64::to_bits);
            if !seen.insert([x, z, u, v].min([u, v, x, z])) {
                twice.push(*row);
            }
        }
        assert!(seen.len() > 100_000, "{}", seen.len());
        assert!(twice.is_empty(), "{twice:?}");
    }
    /// 64 m 표고에는 고층 건물의 지붕이 땅으로 섞여 있다(역삼에서 58 m). towers.py가 고른 역의 땅은 서울교통공사가
    /// 공표한 높이에 가깝고, 둘레에 봉우리가 없다.
    #[test]
    fn towers_are_not_part_of_the_ground() {
        // 공표 높이에서, 그리고 역의 둘레 300 m에서 땅이 이만큼까지 다르다. 둘레의 값은 추정이다.
        const NEAR: f64 = 4.;
        const ROUND: f64 = 26.;
        let raster = raster();
        let at = |i: i32, j: i32| f64::from(raster[&(i >> 6, j >> 6)][((j & 63) * 65 + (i & 63)) as usize]);
        let rows = [
            ("2강변", 10270.3, 3334.1),
            ("5여의도", -4702.1, 4889.7),
            ("2잠실", 10688.4, 5891.4),
            ("1시청", -75.6, 135.8),
            ("2시청", -151.9, 235.),
            ("1종각", 363.5, -457.2),
            ("2을지로입구", 407., 8.4),
            ("2역삼", 5206.5, 7234.),
            ("5김포공항", -15620.1, 431.1),
        ];
        let heights: HashMap<String, Vec<f64>> = serde_json::from_str(include_str!("../data/height.json")).unwrap();
        for (station, x, z) in rows {
            let street = heights[station][0];
            let (i, j) = ((x / 64f64).floor(), (z / 64f64).floor());
            let (u, v) = (x / 64. - i, z / 64. - j);
            let (i, j) = (i as i32, j as i32);
            let ground = (at(i, j) * (1. - u) + at(i + 1, j) * u) * (1. - v) + (at(i, j + 1) * (1. - u) + at(i + 1, j + 1) * u) * v;
            assert!((ground - street).abs() < NEAR, "{station}: {ground:.1} m, 공표 {street} m");
            let highest = (-4..=5).flat_map(|a| (-4..=5).map(move |b| (a, b))).map(|(a, b)| at(i + a, j + b)).fold(f64::MIN, f64::max);
            assert!(highest - street < ROUND, "{station}: 둘레의 가장 높은 땅 {highest} m, 공표 {street} m");
        }
    }
    #[test]
    fn power_pack_equals_the_file() {
        type Lists = (Vec<usize>, Vec<[usize; 2]>);
        let (nodes, spans): (Vec<[f64; 6]>, Vec<[usize; 2]>) = json("power");
        let power = Power::open();
        assert_eq!((nodes.len(), spans.len(), power.count()), (117439, 92283, 117439));
        let mut grids: [HashMap<i64, Lists>; 2] = Default::default();
        let key = |x: f64, z: f64| powerlines::key((x / 250.).floor(), (z / 250.).floor());
        for (i, n) in nodes.iter().enumerate() {
            let p = power.support(i);
            assert_eq!(n.map(f64::to_bits), [p.0, p.1, p.2, p.3, p.4, p.5].map(f64::to_bits), "support {i}");
            grids[usize::from(n[3] >= 2.)].entry(key(n[0], n[1])).or_default().0.push(i);
        }
        for s in spans {
            let [a, b] = s.map(|i| nodes[i]);
            let cell = key((a[0] + b[0]) / 2., (a[1] + b[1]) / 2.);
            grids[usize::from(a[3].max(b[3]) >= 2.)].entry(cell).or_default().1.push(s);
        }
        let packed = power.grids.each_ref().map(|g| g.iter().map(|(k, c)| (*k, (c.supports().collect(), c.spans().collect()))).collect());
        assert!(grids == packed, "cells of the power lines");
    }
}

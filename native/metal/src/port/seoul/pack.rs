//! The map around the lines as build.rs packs it: the roads, side tracks,
//! distant towers, elevations and land cover of `public/data`, ready to use
//! without unzipping or reading JSON. Numbers are little-endian. Coordinates
//! are in tenths of a metre: the nearest double to a tenth is also what
//! JSON gives.
use super::cover::CoverTile;
use crate::scene::far_land::Raster;
use crate::scene::land::{Towers, Yards};
use crate::scene::road_network::{Cell, Road, RoadId};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

static STREETS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/streets.pack"));
static TOWERS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/towers.pack"));
static YARDS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/yards.pack"));
static DEM: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/dem.pack"));
static COVER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/cover.pack"));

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
#[derive(Debug)]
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

fn grid<const N: usize>(bytes: &'static [u8], row: impl Fn(&mut Bytes) -> [f64; N]) -> HashMap<Cell, Box<[[f64; N]]>> {
    let mut s = Bytes(bytes);
    let tiles = s.count();
    let mut out = HashMap::with_capacity(tiles);
    for _ in 0..tiles {
        let (cell, count) = (s.cell(), s.count());
        out.insert(cell, (0..count).map(|_| row(&mut s)).collect());
    }
    out
}
pub fn yards() -> Yards {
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
        let packed = RoadMap::open();
        assert_eq!(roads.len(), 418657);
        assert_eq!(roads.len(), packed.len());
        let cells: HashMap<Cell, _> = roads.cells().map(|c| (c, roads.range(c))).collect();
        assert_eq!(cells, packed.cells().map(|c| (c, packed.range(c))).collect());
        for id in 0..roads.len() as RoadId {
            let (a, b) = (&roads[id], &packed[id]);
            assert!(columns(a).iter().zip(columns(b)).all(|(a, b)| a.to_bits() == b.to_bits()), "road {id}: {a:?} {b:?}");
            assert_eq!((&a.name, &a.english, a.chained, &a.kind), (&b.name, &b.english, b.chained, &b.kind), "road {id}");
        }
        same(&tiles(far), &towers());
        same(&tiles(json("yards")), &yards());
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
}

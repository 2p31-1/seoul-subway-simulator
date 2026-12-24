//! The files of `data/town/`, in the order `scripts/seoul/town/pack.py`
//! writes them. All numbers are little-endian. Lengths are steps of 5 cm.
use crate::scene::seoul_facades::SeoulBlock;
use std::collections::HashMap;

const STEP: f64 = 0.05;
const TILE: f64 = 176.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Villa,
    House,
    Shop,
    Works,
    Flats,
    Farm,
    Greenhouse,
    Shed,
}
const KINDS: [Kind; 8] =
    [Kind::Villa, Kind::House, Kind::Shop, Kind::Works, Kind::Flats, Kind::Farm, Kind::Greenhouse, Kind::Shed];
/// Where an outline comes from. Kinds and most floors are estimates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Drawn by hand in OpenStreetMap.
    Mapped,
    /// Read from satellite pictures.
    Seen,
    /// Set into a built-up block whose single outlines are not known.
    Guessed,
}
#[derive(Clone, Debug)]
pub struct Home {
    pub row: SeoulBlock,
    pub kind: Kind,
    pub source: Source,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cover {
    /// The yards of the houses of a block, each of its own tone.
    Floor,
    Alley,
    Parking,
    Soil,
    Lawn,
    Beds,
    /// A school yard or pitch.
    Pitch,
    /// The paved square in front of a station.
    Plaza,
}
const COVERS: [Cover; 8] =
    [Cover::Floor, Cover::Alley, Cover::Parking, Cover::Soil, Cover::Lawn, Cover::Beds, Cover::Pitch, Cover::Plaza];
/// What stands on a station square.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Tree,
    Lamp,
    Planter,
    Bench,
    Bollard,
    Kiosk,
    Taxi,
    Shelter,
}
const THINGS: [Thing; 8] = [
    Thing::Tree, Thing::Lamp, Thing::Planter, Thing::Bench, Thing::Bollard, Thing::Kiosk, Thing::Taxi, Thing::Shelter,
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fence {
    Brick,
    Block,
    Render,
    Panel,
    /// The steel doors of a yard between two posts.
    Gate,
}
const FENCES: [Fence; 5] = [Fence::Brick, Fence::Block, Fence::Render, Fence::Panel, Fence::Gate];

/// One city tile, in map metres.
#[derive(Default)]
pub struct Plot {
    pub homes: Vec<Home>,
    /// Class, one of eight tones, and the outer ring followed by the holes.
    pub covers: Vec<(Cover, u8, Vec<Vec<[f64; 2]>>)>,
    pub fences: Vec<([f64; 4], Fence)>,
    /// Position and height.
    pub trees: Vec<[f64; 3]>,
    /// Position, direction and a number that decides the kind of car.
    pub cars: Vec<([f64; 3], u8)>,
    /// Middle and direction of a parking space.
    pub stalls: Vec<[f64; 3]>,
    /// Power poles of the alleys, with the direction of the alley.
    pub poles: Vec<[f64; 3]>,
    /// The two poles a bundle of wires hangs between.
    pub spans: Vec<[f64; 4]>,
    /// Position and direction. Kiosks and shelters open towards their +Z.
    pub things: Vec<([f64; 3], Thing)>,
}
pub struct Block {
    pub plots: Vec<Plot>,
}

struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let (head, rest) = self.0.split_first_chunk().ok_or("cut short")?;
        self.0 = rest;
        Ok(*head)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take::<1>()?[0])
    }
    fn u16(&mut self) -> Result<usize, String> {
        Ok(u16::from_le_bytes(self.take()?) as usize)
    }
    fn i16(&mut self) -> Result<f64, String> {
        Ok(i16::from_le_bytes(self.take()?) as f64)
    }
    fn of<T: Copy>(&mut self, list: &[T]) -> Result<T, String> {
        list.get(self.u8()? as usize).copied().ok_or_else(|| "unknown class".into())
    }
    fn point(&mut self, [x, z]: [f64; 2]) -> Result<[f64; 2], String> {
        Ok([x + self.i16()? * STEP, z + self.i16()? * STEP])
    }
    /// Thousandths of a radian.
    fn angle(&mut self) -> Result<f64, String> {
        Ok(self.i16()? * 0.001)
    }
}
/// Height of a storey, and of what stands above the last.
fn height(kind: Kind, floors: f64) -> f64 {
    match kind {
        Kind::Works => 3.2 + floors * 3.1,
        Kind::Shed => 2.5,
        Kind::Greenhouse => 1.4,
        Kind::Farm => 3.1,
        Kind::House => 0.5 + floors * 2.8,
        Kind::Shop => 0.9 + floors * 3.2,
        Kind::Villa | Kind::Flats => 0.8 + floors * 2.8,
    }
}
impl Block {
    /// `file` counts blocks of 16 by 16 tiles.
    pub fn parse(bytes: &[u8], file: (i32, i32)) -> Result<Self, String> {
        let mut r = Reader(bytes);
        if r.take::<5>()? != *b"TOWN3" {
            return Err("not a town file".into());
        }
        let mut plots = Vec::with_capacity(256);
        for n in 0..256 {
            let at = [(file.0 * 16 + n % 16) as f64 * TILE, (file.1 * 16 + n / 16) as f64 * TILE];
            let mut plot = Plot::default();
            let mut counts = [0; 9];
            for c in &mut counts {
                *c = r.u16()?;
            }
            let [homes, covers, fences, trees, cars, stalls, poles, spans, things] = counts;
            for _ in 0..homes {
                let [x, z] = r.point(at)?;
                let (w, l) = (r.u16()? as f64 * STEP, r.u16()? as f64 * STEP);
                let yaw = r.i16()?;
                let (kind, source) = (r.of(&KINDS)?, r.of(&[Source::Mapped, Source::Seen, Source::Guessed])?);
                let mut outline = vec![];
                for _ in 0..r.u8()? {
                    outline.extend(r.point([0.; 2])?);
                }
                let usage = match kind {
                    Kind::Works | Kind::Shed | Kind::Greenhouse => 3.,
                    Kind::Flats => 1.,
                    _ => 0.,
                };
                let outline = (!outline.is_empty()).then_some(outline);
                let row = SeoulBlock { x, z, w, l, yaw, kind: usage, outline, ..SeoulBlock::default() };
                plot.homes.push(Home { row, kind, source });
            }
            for _ in 0..covers {
                // The tone sits above the four bits of the class.
                let (class, rings) = (r.u8()?, r.u16()?);
                let cover = *COVERS.get(class as usize & 15).ok_or("unknown class")?;
                let mut list = Vec::with_capacity(rings);
                for _ in 0..rings {
                    let n = r.u16()?;
                    list.push((0..n).map(|_| r.point(at)).collect::<Result<_, _>>()?);
                }
                plot.covers.push((cover, class >> 4 & 7, list));
            }
            for _ in 0..fences {
                let ([x, z], [u, v]) = (r.point(at)?, r.point(at)?);
                plot.fences.push(([x, z, u, v], r.of(&FENCES)?));
            }
            for _ in 0..trees {
                let [x, z] = r.point(at)?;
                plot.trees.push([x, z, r.u8()? as f64 * 0.1]);
            }
            for _ in 0..cars {
                let [x, z] = r.point(at)?;
                plot.cars.push(([x, z, r.angle()?], r.u8()?));
            }
            for _ in 0..stalls {
                let [x, z] = r.point(at)?;
                plot.stalls.push([x, z, r.angle()?]);
            }
            for _ in 0..poles {
                let [x, z] = r.point(at)?;
                plot.poles.push([x, z, r.angle()?]);
            }
            for _ in 0..spans {
                let ([x, z], [u, v]) = (r.point(at)?, r.point(at)?);
                plot.spans.push([x, z, u, v]);
            }
            for _ in 0..things {
                let [x, z] = r.point(at)?;
                plot.things.push(([x, z, r.angle()?], r.of(&THINGS)?));
            }
            plots.push(plot);
        }
        // The floors stand apart, so surveyed ones can take their place.
        for home in plots.iter_mut().flat_map(|p| &mut p.homes) {
            let floors = r.u8()? as f64;
            home.row.floors = floors;
            home.row.h = height(home.kind, floors);
        }
        if r.0.is_empty() { Ok(Self { plots }) } else { Err("longer than its contents".into()) }
    }
}
/// `index.bin`: each file with a bit for every tile it fills.
pub fn read_index(bytes: &[u8]) -> HashMap<(i32, i32), [u8; 32]> {
    let int = |b: &[u8]| i16::from_le_bytes([b[0], b[1]]) as i32;
    bytes.chunks_exact(36).map(|b| ((int(b), int(&b[2..])), b[4..].try_into().unwrap())).collect()
}

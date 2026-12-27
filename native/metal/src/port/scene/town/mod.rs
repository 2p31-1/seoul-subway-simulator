//! Quarters the building records leave empty: villas, houses, workshops and
//! what lies between them. `scripts/seoul/town/` makes the files. This has no
//! counterpart on the web.
mod apron;
mod data;
mod ground;
mod homes;
mod low_rise;
mod room;
mod square;
mod wires;

use super::campus::Floor;
use super::land::Land;
use super::materials::LightMode;
use super::seoul_facades::{SeoulBlock, SeoulBlocks};
use crate::seoul::city::unzip;
pub use data::{Block, Kind, Plot, Source};
pub use ground::{SURFACES, halve, masked, split};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

type Key = (i32, i32);
/// City tiles along the side of one file.
const SPAN: i32 = 16;
fn file((i, j): Key) -> Key {
    (i.div_euclid(SPAN), j.div_euclid(SPAN))
}
/// The place of a tile in its file.
fn place((i, j): Key) -> usize {
    (j.rem_euclid(SPAN) * SPAN + i.rem_euclid(SPAN)) as usize
}
/// Files kept unpacked. The detailed tiles and the horizon touch nine.
const KEPT: usize = 16;
type Slot = Arc<OnceLock<Option<Arc<Block>>>>;

/// The quarters of the whole map, unpacked file by file where they are seen.
#[derive(Default)]
pub struct Town {
    /// Which of its 256 tiles a file fills.
    index: HashMap<Key, [u8; 32]>,
    /// By file, with the time of the last use.
    open: Mutex<(u64, HashMap<Key, (u64, Slot)>)>,
}
impl Town {
    /// Reads the index alone. Without one the map stays as it was.
    pub fn open() -> Self {
        let index = unzip("data/town/index.bin").map(|b| data::read_index(&b)).unwrap_or_default();
        Self { index, open: Mutex::default() }
    }
    pub fn has(&self, (i, j): Key) -> bool {
        let n = place((i, j));
        self.index.get(&file((i, j))).is_some_and(|m| m[n >> 3] >> (n & 7) & 1 == 1)
    }
    /// One tile of the city, or None where nothing was added.
    pub fn plot(&self, k: Key) -> Option<Tile> {
        if !self.has(k) {
            return None;
        }
        let file = file(k);
        let slot = {
            let mut open = self.open.lock().unwrap();
            let (clock, files) = &mut *open;
            *clock += 1;
            let slot = files.entry(file).or_default();
            slot.0 = *clock;
            let slot = slot.1.clone();
            if files.len() > KEPT {
                let oldest = *files.iter().min_by_key(|f| f.1.0).unwrap().0;
                files.remove(&oldest);
            }
            slot
        };
        let read = || {
            let name = format!("data/town/{}_{}.bin", file.0, file.1);
            match unzip(&name).and_then(|b| Block::parse(&b, file)) {
                Ok(block) => Some(Arc::new(block)),
                Err(e) => {
                    eprintln!("{name}: {e}");
                    None
                }
            }
        };
        let block = slot.get_or_init(read).clone()?;
        Some(Tile { block, n: place(k) })
    }
    /// How far the highest cover at a point of a tile lies above the terrain.
    pub fn cover(&self, k: Key, x: f64, z: f64) -> Option<f64> {
        let plot = self.plot(k)?;
        let laid = plot.covers.iter().filter(|(_, _, rings)| ground::within(rings, [x, z]));
        laid.map(|(cover, ..)| cover.rise()).max_by(f64::total_cmp)
    }
    /// The ground of a square that climbs to the pavement of its street, at a point of a tile.
    pub fn level(&self, k: Key, land: &dyn Land, x: f64, z: f64) -> Option<f64> {
        apron::level(land, &*self.plot(k)?, [x, z])
    }
    #[cfg(test)]
    fn files(&self) -> impl Iterator<Item = Key> {
        self.index.keys().copied()
    }
}
/// A tile that keeps its file open.
pub struct Tile {
    block: Arc<Block>,
    n: usize,
}
impl std::ops::Deref for Tile {
    type Target = Plot;
    fn deref(&self) -> &Plot {
        &self.block.plots[self.n]
    }
}

/// Everything added to a detailed tile.
pub fn draw(b: &mut SeoulBlocks, plot: &Plot, land: &dyn Land, floor: Floor, mode: LightMode) {
    let raised = apron::Raised::new(land, plot);
    ground::draw(&b.batch, plot, &raised, floor);
    let lanes = low_rise::Lanes::of(plot);
    for home in &plot.homes {
        let row = &home.row;
        let SeoulBlock { x, z, w, l, yaw, .. } = *row;
        let datum = land.ground(x, z);
        let low = floor(x, z, w + 0.2, l + 0.23, yaw * 0.001);
        if low <= datum && !land.hollow(x, z) && !land.on_track(x, z, w, l, yaw * 0.001) {
            if !b.on_station(row) && low_rise::draw(&b.batch, home, land, &lanes) {
                continue;
            }
            b.building(row, datum, mode, Some(land), low);
            homes::finish(&b.batch, home, datum, land);
        }
    }
    let clear = |x: f64, z: f64, r: f64| floor(x, z, r, r, 0.) <= land.ground(x, z) && !land.hollow(x, z);
    homes::fences(&b.batch, plot, land, &clear);
    homes::yards(&b.batch, plot, land, &clear);
    wires::draw(&b.batch, plot, land, &clear);
    square::draw(&b.batch, plot, &raised, &clear);
}

#[cfg(test)]
mod tests;

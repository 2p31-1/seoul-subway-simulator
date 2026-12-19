//! Land cover of `src/seoul/cover.ts`: 4096 m tiles of 16 m cells from
//! scripts/seoul/satellite.py.
use super::pack::{self, unpack_cover};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

/// Classes by row and column, 256 × 256.
pub type CoverTile = [u8; 65536];
/// Tiles by column and row. Cheap to clone: tiles are shared until one of
/// the copies changes them.
#[derive(Clone, Debug, Default)]
pub struct Cover {
    tiles: HashMap<(i32, i32), Arc<Tile>>,
}
/// Unpacked when it is first looked at: a ride sees few of them.
#[derive(Debug)]
struct Tile {
    runs: &'static [u8],
    cells: OnceLock<Box<CoverTile>>,
}
impl Tile {
    fn of(cells: Box<CoverTile>) -> Arc<Self> {
        Arc::new(Self { runs: &[], cells: cells.into() })
    }
    fn cells(&self) -> &CoverTile {
        self.cells.get_or_init(|| unpack_cover(self.runs))
    }
}

/// `"i,j"`, the tile names of the data files.
pub fn tile_key(name: &str) -> Option<(i32, i32)> {
    let (i, j) = name.split_once(',')?;
    Some((i.parse().ok()?, j.parse().ok()?))
}
impl Cover {
    /// The cover of the whole map.
    pub fn open() -> Self {
        let tile = |(key, runs)| (key, Arc::new(Tile { runs, cells: OnceLock::new() }));
        Self { tiles: pack::cover().map(tile).collect() }
    }
    /// The same from the file of the web edition.
    #[cfg(any(test, feature = "oracle"))]
    pub fn decode(data: &[u8]) -> Result<Self, String> {
        let bad = || "Invalid Seoul land cover size".to_string();
        let n = u32::from_le_bytes(data.get(..4).ok_or_else(bad)?.try_into().unwrap()) as usize;
        let names: Vec<String> = serde_json::from_slice(data.get(4..4 + n).ok_or_else(bad)?).map_err(|e| e.to_string())?;
        if 4 + n + 65536 * names.len() != data.len() {
            return Err(bad());
        }
        let cells = data[4 + n..].chunks_exact(65536);
        let tile = |(name, cells): (&String, &[u8])| -> Result<_, String> {
            let cells: Box<CoverTile> = cells.to_vec().into_boxed_slice().try_into().map_err(|_| bad())?;
            Ok((tile_key(name).ok_or_else(bad)?, Tile::of(cells)))
        };
        Ok(Self { tiles: names.iter().zip(cells).map(tile).collect::<Result<_, _>>()? })
    }
    pub fn tile(&self, key: (i32, i32)) -> Option<&CoverTile> {
        self.tiles.get(&key).map(|t| t.cells())
    }
    /// A tile to change, apart from the other holders of it.
    pub fn tile_mut(&mut self, key: (i32, i32)) -> Option<&mut CoverTile> {
        let tile = self.tiles.get_mut(&key)?;
        if Arc::get_mut(tile).is_none() {
            *tile = Tile::of(Box::new(*tile.cells()));
        }
        let tile = Arc::get_mut(tile)?;
        tile.cells();
        tile.cells.get_mut().map(|t| &mut **t)
    }
    pub fn keys(&self) -> impl Iterator<Item = (i32, i32)> {
        self.tiles.keys().copied()
    }
    /// The class at a point, 0 where nothing is mapped.
    pub fn at(&self, x: f64, z: f64) -> u8 {
        let (column, row) = ((x / 16.).floor() as i32, (z / 16.).floor() as i32);
        self.tile((column >> 8, row >> 8)).map_or(0, |t| t[((row & 255) << 8 | column & 255) as usize])
    }
}
/// `coverAt(tiles, x, z)`.
pub fn cover_at(tiles: &Cover, x: f64, z: f64) -> u8 {
    tiles.at(x, z)
}

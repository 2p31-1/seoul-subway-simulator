//! src/seoul/cover.ts
use std::collections::HashMap;
use std::rc::{Rc, Weak};

/// 4096 m tiles of 16 m cells from scripts/seoul/satellite.py, by column
/// and row (`"i,j"` in the web code).
pub type Tiles = HashMap<(i32, i32), Rc<Vec<u8>>>;
/// A shared handle to one set of tiles.
#[derive(Clone, Debug, Default)]
pub struct Cover(Rc<Tiles>);
impl Cover {
    pub fn new(tiles: Tiles) -> Self {
        Self(Rc::new(tiles))
    }
    pub fn tiles(&self) -> &Tiles {
        &self.0
    }
    pub fn get(&self, k: (i32, i32)) -> Option<&Rc<Vec<u8>>> {
        self.0.get(&k)
    }
    /// `a === b`.
    pub fn is(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
    /// For a `WeakMap<Cover, …>`.
    pub fn downgrade(&self) -> Weak<Tiles> {
        Rc::downgrade(&self.0)
    }
    pub fn is_weak(&self, other: &Weak<Tiles>) -> bool {
        other.upgrade().is_some_and(|o| Rc::ptr_eq(&self.0, &o))
    }
}

/// `"i,j"` to the key of a tile.
pub fn tile_key(name: &str) -> Option<(i32, i32)> {
    let (i, j) = name.split_once(',')?;
    Some((i.parse().ok()?, j.parse().ok()?))
}
pub fn decode_cover(data: &[u8]) -> Result<Cover, String> {
    let bad = || "Invalid Seoul land cover size".to_string();
    let n = u32::from_le_bytes(data.get(..4).ok_or_else(bad)?.try_into().unwrap()) as usize;
    let names: Vec<String> = serde_json::from_slice(data.get(4..4 + n).ok_or_else(bad)?).map_err(|e| e.to_string())?;
    if 4 + n + 65536 * names.len() != data.len() {
        return Err(bad());
    }
    names
        .iter()
        .zip(data[4 + n..].chunks_exact(65536))
        .map(|(name, tile)| Ok((tile_key(name).ok_or_else(bad)?, Rc::new(tile.to_vec()))))
        .collect::<Result<Tiles, String>>()
        .map(Cover::new)
}

pub fn cover_at(tiles: &Cover, x: f64, z: f64) -> u8 {
    let (i, j) = ((x / 4096.).floor(), (z / 4096.).floor());
    tiles.get((i as i32, j as i32)).map_or(0, |tile| {
        tile[(((z - j * 4096.) / 16.).floor() * 256. + ((x - i * 4096.) / 16.).floor()) as usize]
    })
}

//! `src/scene/infill.ts`: the building records of Seoul.
use super::seoul_facades::SeoulBlock;
use crate::seoul::city::unzip;
<<<<<<< HEAD
<<<<<<< HEAD
use std::sync::Arc;

fn read(file: &str) -> Result<Vec<Arc<SeoulBlock>>, String> {
    parse_blocks(&unzip(file)?).map_err(|e| format!("{file}: {e}"))
}
pub fn parse_blocks(json: &[u8]) -> serde_json::Result<Vec<Arc<SeoulBlock>>> {
    let rows: Vec<Vec<serde_json::Value>> = serde_json::from_slice(json)?;
    let block = |row: &Vec<serde_json::Value>| {
        let n = |i: usize| row.get(i).and_then(|v| v.as_f64()).unwrap_or(0.);
        let outline = row.get(9).and_then(|v| v.as_array()).map(|v| v.iter().map(|n| n.as_f64().unwrap()).collect());
        Arc::new(SeoulBlock {
            x: n(0),
            z: n(1),
            w: n(2),
            l: n(3),
            yaw: n(4),
            h: n(5),
            kind: n(6),
            floors: n(7),
            number: n(8),
            outline,
        })
    };
    Ok(rows.iter().map(block).collect())
=======
=======
>>>>>>> metal/p-world
use serde::de::{Deserialize, Deserializer, IgnoredAny, SeqAccess, Visitor};

/// The numbers of a record without its outline.
pub fn parse_block(n: &[f64]) -> SeoulBlock {
    let n = |i: usize| n.get(i).copied().unwrap_or(0.);
    SeoulBlock { x: n(0), z: n(1), w: n(2), l: n(3), yaw: n(4), h: n(5), kind: n(6), floors: n(7), number: n(8), outline: None }
}
/// Reads a row straight into the structure, without a list for each.
impl<'de> Deserialize<'de> for SeoulBlock {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Row;
        impl<'de> Visitor<'de> for Row {
            type Value = SeoulBlock;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a building record")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut row: A) -> Result<SeoulBlock, A::Error> {
                let mut n = [0.; 9];
                for slot in &mut n {
                    match row.next_element()? {
                        Some(v) => *slot = v,
                        None => return Ok(parse_block(&n)),
                    }
                }
                let outline = row.next_element()?;
                while row.next_element::<IgnoredAny>()?.is_some() {}
                Ok(SeoulBlock { outline, ..parse_block(&n) })
            }
        }
        d.deserialize_seq(Row)
    }
<<<<<<< HEAD
>>>>>>> metal/p-city-misc
=======
>>>>>>> metal/p-world
}

/// Both inputs have the same footprint schema. Keep one tile index so that
/// buildings follow the same track clearance, ground contact and LOD rules.
<<<<<<< HEAD
<<<<<<< HEAD
pub fn load_seoul_buildings(file: &str) -> Result<Vec<Arc<SeoulBlock>>, String> {
    let mut blocks = read(file)?;
    blocks.extend(read("./data/seoul-infill.bin")?);
=======
=======
>>>>>>> metal/p-world
pub fn load_seoul_buildings() -> Result<Vec<SeoulBlock>, String> {
    let read = |file: &str| -> Result<Vec<SeoulBlock>, String> {
        serde_json::from_slice(&unzip(file)?).map_err(|e| format!("{file}: {e}"))
    };
    let (blocks, extra) = rayon::join(|| read("./data/seoul-buildings.bin"), || read("./data/seoul-infill.bin"));
    let mut blocks = blocks?;
    blocks.extend(extra?);
<<<<<<< HEAD
>>>>>>> metal/p-city-misc
=======
>>>>>>> metal/p-world
    Ok(blocks)
}

//! `src/scene/infill.ts`: the building records of Seoul.
use super::seoul_facades::SeoulBlock;
use crate::seoul::city::unzip;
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
}

/// Both inputs have the same footprint schema. Keep one tile index so that
/// buildings follow the same track clearance, ground contact and LOD rules.
pub fn load_seoul_buildings(file: &str) -> Result<Vec<Arc<SeoulBlock>>, String> {
    let mut blocks = read(file)?;
    blocks.extend(read("./data/seoul-infill.bin")?);
    Ok(blocks)
}

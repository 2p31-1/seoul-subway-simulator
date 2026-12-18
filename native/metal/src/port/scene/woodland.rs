//! src/scene/woodland.ts
use super::geometry::{Random, random};
use crate::js::{PI, cos, imul, min, sin};
use crate::seoul::cover::Cover;
use std::collections::HashMap;

/// Sparse WorldCover woodland gaps confirmed in July 2025 Sentinel-2 tiles,
/// by 250 m tile. `scripts/seoul/woodland.py` excludes mapped buildings,
/// roads and other land uses.
pub type Woodland = HashMap<(i32, i32), Vec<[i32; 2]>>;

/// Reads the unpacked `seoul-woodland.bin`.
pub fn decode(data: &[u8]) -> Result<Woodland, String> {
    let rows: HashMap<String, Vec<[i32; 2]>> = serde_json::from_slice(data).map_err(|e| e.to_string())?;
    rows.into_iter()
        .map(|(name, points)| {
            let key = name.split_once(',').and_then(|(i, j)| Some((i.parse().ok()?, j.parse().ok()?)));
            Ok((key.ok_or_else(|| format!("Invalid woodland tile {name}"))?, points))
        })
        .collect()
}

/// Calls `plant(x, z, height, width, seed)` for the trees of a tile. Only the
/// near 250 m tile owns them. `SeoulLand::plant` also checks the track
/// clearance, source roads, yards, water and terrain height.
pub fn woodland(points: &Woodland, tiles: &Cover, tile: (i32, i32), mut plant: impl FnMut(f64, f64, f64, f64, &Random)) {
    for &[x, z] in points.get(&tile).into_iter().flatten() {
        let salt = imul(x, 71893) ^ imul(z, 193939);
        let (x, z) = (x as f64, z as f64);
        if tiles.at(x, z) != 2 {
            continue;
        }
        let seed = random(salt as f64);
        let h = 7.2 + seed.next() * 5.3;
        let angle = seed.next() * 2. * PI;
        let width = min(10., h * (0.75 + seed.next() * 0.37));
        plant(x, z, h, width, &random((salt ^ 0x146731) as f64));
        // The brush's furthest leaf is within 4.8 + .63*4.2 m of this cell
        // centre. Keep it inside the same checked 16 m WorldCover footprint.
        let n = if seed.next() < 0.46 { 2 } else { 1 };
        for t in 0..n {
            let a = angle + t as f64 * 2.4;
            let r = 3.9 + seed.next() * 0.9;
            let height = 1.8 + seed.next() * 2.1;
            let width = 2.6 + seed.next() * 1.6;
            plant(x + cos(a) * r, z + sin(a) * r, height, width, &random((salt ^ ((t + 1) * 99181)) as f64));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};
    use crate::scene::fields::flora;

    #[test]
    fn same_as_web() {
        let (cover, points) = (flora::cover(), decode(&flora::data("woodland")).unwrap());
        check("scene/woodland", |_, input| {
            let trees = |cell| {
                let mut out = vec![];
                woodland(&points, &cover, cell, |x, z, h, w, seed| out.extend([x, z, h, w, seed.next(), seed.next()]));
                Value::F64(out)
            };
            Value::List(flora::cells(input).into_iter().map(trees).collect())
        });
    }
}

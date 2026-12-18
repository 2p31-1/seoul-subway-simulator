//! src/scene/fields.ts. The ground shader of that file is translated from the
//! web source when the app is built; here are the mask it reads, the parcels
//! it shares with the planted geometry, and the earth bunds.
use crate::js::{atan, sin, through, upto};
use crate::seoul::cover::Cover;
use crate::texture::{Filter, Format, Texture};

/// Land use of a 4096 m tile for the ground shader, with a one-cell apron for
/// continuous filtering over the tile boundaries. Channels stay independent:
/// filtering raw tree and meadow IDs could create a strip of rice between them.
pub fn land_mask(tiles: &Cover, (i, j): (i32, i32)) -> Texture {
    const DIM: usize = 258;
    let mut data = vec![0u8; DIM * DIM * 4];
    let near: [[_; 3]; 3] = std::array::from_fn(|b| std::array::from_fn(|a| tiles.tile((i + a as i32 - 1, j + b as i32 - 1))));
    for (v, line) in data.chunks_exact_mut(DIM * 4).enumerate() {
        // Cells -1..=256 of the middle tile, so 255 of the one before, its
        // own 256, and 0 of the one after.
        let (b, row) = ((v + 255) / 256, (v + 255) % 256);
        for (u, texel) in line.chunks_exact_mut(4).enumerate() {
            let (a, column) = ((u + 255) / 256, (u + 255) % 256);
            let class = near[b][a].map_or(0, |t| t[row * 256 + column]);
            if class != 0 {
                texel[class as usize - 1] = 255;
            }
        }
    }
    let map = Texture::pixels(data, DIM as u32, DIM as u32, Format::Rgba8);
    Texture { min: Filter::Linear, mag: Filter::Linear, ..map }
}

/// Sentinel-2 1_-14 and 2_-14 show the long axis of the rectangular paddies
/// between Jeongok and Yeoncheon. Field boundaries and crop types are inferred.
pub const FIELD_SIN: f64 = 0.16;
/// `sqrt(1 - FIELD_SIN * FIELD_SIN)`, which cannot be worked out in a constant.
pub const FIELD_COS: f64 = 0.9871170143402453;

/// Keep integer products small enough that the shader and the planted
/// geometry choose the same parcels, even far from the map origin.
pub fn crop_index(u: i32, v: i32) -> i32 {
    let (a, b) = (u.rem_euclid(53), v.rem_euclid(53));
    (a * 17 + b * 31 + a * b * 7 + a * a * 3 + b * b) % 53
}

/// A raised earth bund with an irrigation lip and small irregular clumps of
/// sedges, as `emit(x, y, z, angle, grade, seed)` every 4 m along the parcel
/// edges of a 250 m tile. The ground shader uses the same field space.
pub fn embankments(
    tiles: &Cover, (i, j): (i32, i32), ground: impl Fn(f64, f64) -> f64, mut emit: impl FnMut(f64, f64, f64, f64, f64, f64),
) {
    let (u, v) = (i as f64 * 250., j as f64 * 250.);
    let (c, s) = (FIELD_COS, FIELD_SIN);
    let mut row = |a: f64, b: f64, along: bool| {
        let (x, z) = (c * a + s * b, -s * a + c * b);
        if x < u || x >= u + 250. || z < v || z >= v + 250. || tiles.at(x, z) != 3 {
            return;
        }
        let (dx, dz) = if along { (c, -s) } else { (s, c) };
        if tiles.at(x + 3. * dx, z + 3. * dz) != 3 || tiles.at(x - 3. * dx, z - 3. * dz) != 3 {
            return;
        }
        let h1 = ground(x - 2. * dx, z - 2. * dz);
        let h2 = ground(x + 2. * dx, z + 2. * dz);
        if (h1 - h2).abs() > 0.52 || (ground(x, z) - (h1 + h2) * 0.5).abs() > 0.14 {
            return;
        }
        let f = sin(a * 37. + b * 57.) * 32658.;
        emit(x, (h1 + h2) / 2., z, if along { 0.16073 } else { -1.41006 }, atan((h2 - h1) / 4.), f - f.floor());
    };
    let (min, max) = (c * u - s * (v + 250.), c * (u + 250.) - s * v);
    let low = ((s * u + c * v) / 92.).floor() as i32;
    let high = ((s * (u + 250.) + c * (v + 250.)) / 92.).floor() as i32;
    for strip in low..=high {
        let y = strip as f64;
        // Every third cross strip is a continuous access road in the shader.
        // Keep it clear through intersections as well as along its length.
        let road = strip % 3 == 0;
        if !road {
            for a in through((min / 4.).floor() * 4., max + 2., 4.) {
                row(a + 2., y * 92., true);
            }
        }
        let (start, end) = (if road { 6. } else { 2. }, if (strip + 1) % 3 == 0 { 88. } else { 92. });
        let edges = std::iter::successors(Some(((min + 13. * y) / 39.).ceil()), |k| Some(k + 1.));
        for a in edges.map(|k| k * 39. - 13. * y).take_while(|a| *a <= max) {
            for dy in upto(start, end, 4.) {
                row(a, y * 92. + dy, false);
            }
        }
    }
}

/// What scripts/port/cases/scene/flora.mjs makes up for the comparisons.
#[cfg(test)]
pub(super) mod flora {
    use crate::js::{cos, sin};
    use crate::oracle::Value;
    use crate::seoul::cover::Cover;
    use std::io::Read;

    pub fn data(name: &str) -> Vec<u8> {
        let path = format!("{}/../../../../public/data/seoul-{name}.bin", env!("CARGO_MANIFEST_DIR"));
        let mut out = vec![];
        flate2::read::GzDecoder::new(std::fs::File::open(path).unwrap()).read_to_end(&mut out).unwrap();
        out
    }
    pub fn cover() -> Cover {
        Cover::decode(&data("cover")).unwrap()
    }
    pub fn ground(kind: usize, x: f64, z: f64) -> f64 {
        match kind {
            0 => 20. + 3. * sin(x * 0.0071 + z * 0.0043),
            1 => 14. + 9. * sin(x * 0.0043 - z * 0.0031) + 2. * cos(z * 0.011),
            _ => 18. + 0.02 * x % 0.4 + (z / 170.).floor() % 2. * 0.3,
        }
    }
    pub fn clear(x: f64, z: f64, r: f64) -> bool {
        let w = 2. * r;
        (((x - w) / 70.).floor() + ((z - w) / 90.).floor()) % 3. != 0.
    }
    pub fn cells(v: &Value) -> Vec<(i32, i32)> {
        v.list().iter().map(cell).collect()
    }
    pub fn cell(v: &Value) -> (i32, i32) {
        (v[0].num() as i32, v[1].num() as i32)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};

    #[test]
    fn same_as_web() {
        let cover = flora::cover();
        check("scene/fields", |case, input| match case {
            "axis" => [FIELD_COS, FIELD_SIN].into(),
            "crops" => Value::F64((-160..160).flat_map(|u| (-110..110).map(move |v| crop_index(u, v) as f64)).collect()),
            "masks" => Value::List(flora::cells(input).into_iter().map(|c| (&land_mask(&cover, c)).into()).collect()),
            "bunds" => {
                let bunds = |kind: usize, cell| {
                    let mut out = vec![];
                    embankments(&cover, cell, |x, z| flora::ground(kind, x, z), |x, y, z, a, g, s| out.extend([x, y, z, a, g, s]));
                    Value::F64(out)
                };
                let cells = flora::cells(input);
                Value::List((0..3).map(|k| Value::List(cells.iter().map(|c| bunds(k, *c)).collect())).collect())
            }
            _ => panic!("{case}"),
        });
    }
}

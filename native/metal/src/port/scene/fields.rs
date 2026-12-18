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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_field_axis_is_a_unit_vector() {
        assert_eq!(FIELD_COS, (1. - FIELD_SIN * FIELD_SIN).sqrt());
    }
}

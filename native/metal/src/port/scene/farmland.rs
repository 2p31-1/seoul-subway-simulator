//! src/scene/farmland.ts
use super::fields::{FIELD_COS, FIELD_SIN, crop_index};
use super::geometry::{Batch, UNITS, random};
use crate::geom::*;
use crate::js::{self, atan, atan2, cos, hypot, imul, max, min, or, round, sin, upto};
use crate::material::{Mat, mat};
use crate::seoul::cover::Cover;
use std::sync::{Arc, LazyLock};

const GROVE_SHADE: Mat = mat("Grove shade");

struct Shapes {
    shed: Arc<Geometry>,
    beds: Arc<Geometry>,
}
static SHAPES: LazyLock<Shapes> =
    LazyLock::new(|| Shapes { shed: Arc::new(greenhouse().bound()), beds: Arc::new(vegetable_beds().bound()) });

/// Ground contact for a small group of trees. A slope-aware footprint
/// keeps shadows on the 32 m triangles, including at a tile boundary.
/// `height` is the `pavement` of the land.
pub fn soil_shade(b: &Batch, height: impl Fn(f64, f64) -> f64, x: f64, y: f64, z: f64, size: f64) {
    let r = size * 0.36;
    let sx = (height(x + r, z) - height(x - r, z)) / (2. * r);
    let sz = (height(x, z + r) - height(x, z - r)) / (2. * r);
    if sx.abs() + sz.abs() > 1. {
        return;
    }
    if !b.kit.has(GROVE_SHADE) {
        let mut material = b.kit.material(Mat::SHADOW).plain_copy();
        material.opacity = 0.38;
        b.kit.set("Grove shade", material);
    }
    let mut matrix = Matrix4::new();
    matrix.set([size, 0., 0., x, sx * size, -sz * size, 1., y + 0.035, 0., -size, 0., z, 0., 0., 0., 1.]);
    b.add(&UNITS.plane, GROVE_SHADE, &matrix, rgb(1., 1., 1.));
}

/// A long hoop house made from one shared extrusion. Tubular bows, vent
/// rails and end doors are instanced separately across a streamed tile.
fn greenhouse() -> Geometry {
    let mut shape = Shape::new();
    shape.move_to(-3.25, -1.24);
    shape.line_to(3.25, -1.24);
    shape.line_to(3.25, 1.42);
    shape.bezier_curve_to(3.25, 4.23, -3.25, 4.23, -3.25, 1.42);
    shape.close_path();
    let options = Extrude { depth: 1., bevel_enabled: false, curve_segments: 9, ..Extrude::default() };
    ExtrudeGeometry(&shape, options).translate(0., 0., -0.5)
}

/// A group of hoop houses side by side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Farm {
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub length: f64,
    pub rows: i32,
    pub pitch: f64,
    pub style: f64,
}

struct Parcel {
    crop: i32,
    u: i32,
    v: i32,
    x: f64,
    z: f64,
}
/// The cropland parcels whose centre lies in a 250 m tile.
fn parcels(tiles: &Cover, (i, j): (i32, i32)) -> impl Iterator<Item = Parcel> {
    let (c, s) = (FIELD_COS, FIELD_SIN);
    let (x0, z0) = (i as f64 * 250., j as f64 * 250.);
    let (min, max) = (c * x0 - s * (z0 + 250.), c * (x0 + 250.) - s * z0);
    let lo = ((s * x0 + c * z0) / 92.).floor() as i32;
    let hi = ((s * (x0 + 250.) + c * (z0 + 250.)) / 92.).floor() as i32;
    (lo..=hi).flat_map(move |v| {
        let row = v as f64;
        // The ends are whole numbers apart from the fraction cut off here.
        let first = ((min + 13. * row) / 39.).floor() as i32;
        let last = ((max + 13. * row) / 39.).floor() as i32;
        (first..=last).filter_map(move |u| {
            let (a, b) = ((u as f64 + 0.5) * 39. - 13. * row, (row + 0.5) * 92.);
            let (x, z) = (c * a + s * b, -s * a + c * b);
            let inside = x >= x0 && x < x0 + 250. && z >= z0 && z < z0 + 250. && tiles.at(x, z) == 3;
            inside.then(|| Parcel { crop: crop_index(u, v), u, v, x, z })
        })
    })
}

/// The cab views (vVKWyFbRGKY, 8810 s and xd6NO3G6Lh8, 1400 s)
/// show open paddy blocks and groups of pale roofs nearer the settlements.
/// Use the edges of the plain in Sentinel-2 tiles 1_-14, 2_-14 and 8_-4.
/// The exact greenhouses and cultivars are procedural.
pub fn farm_lots(
    tiles: &Cover, tile: (i32, i32), height: impl Fn(f64, f64) -> f64, clear: impl Fn(f64, f64, f64) -> bool,
) -> Vec<Farm> {
    let (c, s) = (FIELD_COS, FIELD_SIN);
    let mut lots = vec![];
    for Parcel { crop, u, v, x, z } in parcels(tiles, tile) {
        if crop < 7 {
            continue;
        }
        let rng = random((imul(v, 92989) ^ imul(u, 78571)) as f64);
        let plain = z < -52100. && z > -59200. && x > 7000. && x < 9000.;
        let riverside = x > 35200. && x < 39200. && z < -13000. && z > -18600.;
        let fringe = plain && (x < 7610. || x > 8220. || z > -52800. || z < -57700.);
        let density = if fringe || riverside {
            0.22
        } else if plain {
            0.075
        } else {
            0.105
        };
        if rng.next() > density {
            continue;
        }
        let rows = if rng.next() < 0.32 {
            3
        } else if rng.next() < 0.65 {
            2
        } else {
            1
        };
        let length = 26. + (rng.next() * 24.).floor();
        let r = length * 0.5;
        let left = height(x - s * r, z - c * r);
        let right = height(x + s * r, z + c * r);
        if (left - right).abs() > length * 0.046 {
            continue;
        }
        let (y, pitch) = ((left + right) * 0.5, (right - left) / length);
        // Cover the complete footprint including the centre between two
        // tunnels. A single long house can span several DEM triangles.
        let steps = (length / 8.).ceil();
        let valid = (0..=rows * 2).all(|k| {
            (0..=steps as i32).all(|t| {
                let (a, b) = (((k - rows) * 4) as f64, t as f64 * length / steps - r);
                let (tx, tz) = (x + a * c + b * s, z - a * s + b * c);
                tiles.at(tx, tz) == 3 && (height(tx, tz) - y - pitch * b).abs() <= 0.52 && clear(tx, tz, 5.)
            })
        });
        if valid {
            lots.push(Farm { x, z, y, length, rows, pitch, style: rng.next() });
        }
    }
    lots
}

// Vinyl houses on the low fields north of the bank between Daegok and Hwajeong,
// cab view yHWBW80aEOk 207-240 s. The video shows blocks of long pale roofs
// from the fields up to the expressway. Each block is an estimate. The middle
// line of the belt runs beside the track, `REACH` to either side of it.
const BELT: [[f64; 2]; 6] = [[-14420., -7390.], [-14250., -7380.], [-14120., -7420.], [-14000., -7510.], [-13900., -7630.], [-13830., -7710.]];
const REACH: f64 = 88.;
pub fn daegok_lots(
    tiles: &Cover, tile: (i32, i32), height: impl Fn(f64, f64) -> f64, clear: impl Fn(f64, f64, f64) -> bool,
) -> Vec<Farm> {
    let (c, s) = (FIELD_COS, FIELD_SIN);
    let mut lots = vec![];
    let (x0, z0) = (tile.0 as f64 * 250., tile.1 as f64 * 250.);
    if x0 + 250. < -14520. || x0 > -13720. || z0 + 250. < -7820. || z0 > -7280. {
        return lots;
    }
    let beside = |x: f64, z: f64| {
        let part = |p: &[[f64; 2]]| {
            let ([p, q], [u, v]) = (p[0], p[1]);
            let (dx, dz) = (u - p, v - q);
            let t = js::max(0., js::min(1., ((x - p) * dx + (z - q) * dz) / (dx * dx + dz * dz)));
            js::hypot(&[x - p - dx * t, z - q - dz * t])
        };
        js::min_of(BELT.windows(2).map(part))
    };
    let (min, max) = (c * x0 - s * (z0 + 250.), c * (x0 + 250.) - s * z0);
    let (lo, hi) = (((s * x0 + c * z0) / 70.).floor() as i32, ((s * (x0 + 250.) + c * (z0 + 250.)) / 70.).floor() as i32);
    for v in lo..=hi {
        for u in ((min / 32.).floor() as i32..).take_while(|&u| u as f64 <= max / 32.) {
            let (a, b) = ((u as f64 + 0.5) * 32., (v as f64 + 0.5) * 70.);
            let (x, z) = (c * a + s * b, -s * a + c * b);
            if x < x0 || x >= x0 + 250. || z < z0 || z >= z0 + 250. || beside(x, z) > REACH {
                continue;
            }
            let rng = random((imul(v, 92989) ^ imul(u, 78571)) as f64);
            if rng.next() < 0.22 {
                continue;
            }
            let length = 48. + (rng.next() * 10.).floor();
            let r = length / 2.;
            let [e, f] = [-1., 1.].map(|e| height(x + e * s * r, z + e * c * r));
            let (y, pitch) = ((e + f) / 2., (f - e) / length);
            let fits = |k: i32, t: i32| {
                let (p, q) = ((k * 12) as f64, t as f64 * r / 3.);
                let (tx, tz) = (x + p * c + q * s, z - p * s + q * c);
                js::abs(height(tx, tz) - y - pitch * q) <= 0.95 && tiles.at(tx, tz) != 2 && clear(tx, tz, 5.)
            };
            if js::abs(pitch) < 0.045 && (-1..=1).all(|k| (-3..=3).all(|t| fits(k, t))) {
                lots.push(Farm { x, z, y, length, rows: 3, pitch, style: 0.2 + rng.next() * 0.8 });
            }
        }
    }
    lots
}

/// Eight low ridges per 12 m square. The 1.5 m spacing matches the rows
/// drawn in the ground shader beyond the detailed scenery radius.
fn vegetable_beds() -> Geometry {
    let (mut vertices, mut indices) = (vec![], vec![]);
    for row in 0..8 {
        let row = row as f64;
        let x = (row - 3.5) * 1.5;
        // Let the ends return to the soil. A road, a bank or a change of
        // slope can remove the next section and expose its open cross section.
        let inset = 0.52 + 0.24 * cos(row * 17.);
        let stations = [-6., -6. + inset, -2., 2., 6. - inset, 6.];
        for (k, z) in stations.into_iter().enumerate() {
            let p = vertices.len() / 3;
            let end = k == 0 || k == 5;
            let h = if end { -0.16 } else { 0.2 + 0.045 * sin(row * 36. + k as f64 * 13.) };
            vertices.extend([x - 0.64, -0.16, z, x, h, z, x + 0.64, -0.16, z]);
            if k > 0 {
                indices.extend([p - 3, p, p - 2, p - 2, p, p + 1, p - 2, p + 1, p - 1, p - 1, p + 1, p + 2]);
            }
        }
    }
    Geometry::from_lists(&indices, &vertices, None, None, None).compute_vertex_normals()
}

pub fn plant_beds(
    b: &Batch, tiles: &Cover, tile: (i32, i32), height: impl Fn(f64, f64) -> f64, clear: impl Fn(f64, f64, f64) -> bool,
) {
    static GREENS: LazyLock<[Color; 3]> = LazyLock::new(|| [color(0x54662f), color(0x596a32), color(0x50612d)]);
    let (c, s) = (FIELD_COS, FIELD_SIN);
    for Parcel { crop, x, z, .. } in parcels(tiles, tile) {
        let green = match crop {
            0..3 => GREENS[0],
            3..5 => GREENS[1],
            5..7 => GREENS[2],
            _ => continue,
        };
        for a in [-6., 6.] {
            for d in [-30., -18., -6., 6., 18., 30.] {
                let (tx, tz) = (x + c * a + s * d, z - s * a + c * d);
                if tiles.at(tx, tz) != 3 || !clear(tx, tz, 8.5) {
                    continue;
                }
                let y = height(tx, tz);
                let at = |p: f64, q: f64| (tx + c * p + s * q, tz - s * p + c * q);
                let sample = |p: f64, q: f64| {
                    let (x, z) = at(p, q);
                    height(x, z)
                };
                let edge = [sample(6., 0.), sample(-6., 0.), sample(0., 6.), sample(0., -6.)];
                let (across, along) = ((edge[0] - edge[1]) / 12., (edge[2] - edge[3]) / 12.);
                if across.abs() + along.abs() > 0.12 {
                    continue;
                }
                let valid = [-6., 0., 6.].into_iter().all(|p| {
                    [-6., 0., 6.].into_iter().all(|q| {
                        let (x, z) = at(p, q);
                        tiles.at(x, z) == 3 && (height(x, z) - y - across * p - along * q).abs() <= 0.065
                    })
                });
                if !valid {
                    continue;
                }
                let mut matrix = Matrix4::new();
                matrix.set([c, 0., s, tx, across, 1., along, y, -s, 0., c, tz, 0., 0., 0., 1.]);
                b.add(&SHAPES.beds, super::season::turf(b, Mat::RUBBER), &matrix, green);
            }
        }
    }
}

/// Vegetable beds and hoop houses of a 250 m tile. `height` is the `pavement`
/// of the land. `clear(x, z, r)` holds when no street is within r, and no side
/// track or running clearance touches the square of side 2r.
pub fn farm_structures(
    b: &Batch, tiles: &Cover, tile: (i32, i32), height: impl Fn(f64, f64) -> f64, clear: impl Fn(f64, f64, f64) -> bool,
) {
    plant_beds(b, tiles, tile, &height, &clear);
    let vinyl = daegok_lots(tiles, tile, &height, &clear);
    let near = |p: &Farm| vinyl.iter().any(|q| js::hypot(&[p.x - q.x, p.z - q.z]) < 62.);
    for farm in farm_lots(tiles, tile, &height, &clear).iter().filter(|p| !near(p)).chain(&vinyl) {
        hoop_houses(b, farm);
    }
}

struct Paints {
    films: [Color; 3],
    rail: Color,
    sill: Color,
    end: Color,
    post: Color,
    bow: Color,
}
static PAINTS: LazyLock<Paints> = LazyLock::new(|| Paints {
    films: [color(0x596667), color(0xc0cac8), color(0xd7d6c8)],
    rail: color(0x495b4f),
    sill: color(0x444334),
    end: color(0x556267),
    post: color(0xd1d1c8),
    bow: color(0x808a80),
});

fn hoop_houses(b: &Batch, farm: &Farm) {
    let (c, s) = (FIELD_COS, FIELD_SIN);
    let &Farm { x, z, y, length, rows, pitch, style } = farm;
    let direction = *Quaternion::default().set_from_euler(Euler::ordered(-atan(pitch), atan2(s, c), 0., Order::YXZ));
    let paints = &*PAINTS;
    let film = paints.films[if style < 0.18 { 0 } else if style < 0.55 { 1 } else { 2 }];
    for k in 0..rows {
        let offset = (k as f64 - (rows - 1) as f64 * 0.5) * 8.7;
        let add = |shape: &Arc<Geometry>, key: Mat, [a, d, h]: [f64; 3], [w, t, l]: [f64; 3], color: Color| {
            let mut p = v3(a, h, d);
            p.apply_quaternion(direction);
            p.x += x + offset * c;
            p.y += y;
            p.z += z - offset * s;
            b.add(shape, key, Matrix4::new().compose(p, direction, v3(w, t, l)), color);
        };
        let shed = |at, size, color| add(&SHAPES.shed, Mat::PAINT, at, size, color);
        let beam = |at, size, color| add(&UNITS.unit_box, Mat::BASE, at, size, color);
        shed([0., 0., 0.], [1., 1., length], film);
        for sign in [-1., 1.] {
            beam([3.25 * sign, 0., 0.94], [0.12, 0.28, length + 0.23], paints.rail);
            beam([3.24 * sign, 0., 0.14], [0.19, 0.65, length + 0.12], paints.sill);
            beam([0., sign * length * 0.5, 0.91], [2.04, 2.53, 0.17], paints.end);
            beam([0., sign * length * 0.5, 1.23], [0.072, 2.09, 0.23], paints.post);
        }
        for d in upto(1., length, 3.3) {
            shed([0., d - length * 0.5, 0.], [1.025, 1.015, 0.078], paints.bow);
        }
    }
}

/// Pockets of roofs north of Jeongok, estimated from the July 2025
/// Sentinel-2 tiles 1_-13 and 2_-13. Individual lots and heights are
/// inferred. Leave the fields and the brownfield north of town intact.
const POCKETS: [[i32; 4]; 21] = [
    [7656, -52105, 2, 2], [7740, -51980, 5, 3], [7795, -51897, 5, 3],
    [7490, -51778, 4, 3], [7738, -51741, 5, 4], [7810, -51629, 6, 4],
    [8030, -52041, 3, 2], [8175, -51931, 6, 4], [8388, -52078, 4, 3],
    [8360, -51841, 6, 4], [8165, -51689, 5, 5], [7976, -51690, 3, 4],
    [8498, -51899, 4, 4], [8293, -51582, 4, 3], [7840, -51530, 6, 3],
    // Smaller houses near the field edges, leaving the meadow unbuilt.
    [7654, -52238, 3, 4], [7621, -51931, 4, 3], [8077, -51984, 5, 3],
    [8110, -51807, 5, 4], [7972, -51772, 4, 3], [7880, -51642, 4, 4],
];

/// A house lot: the first seven numbers of a `SeoulBlock`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lot {
    pub x: f64,
    pub z: f64,
    pub w: f64,
    pub l: f64,
    /// In thousandths of a radian.
    pub yaw: f64,
    pub h: f64,
    pub kind: i32,
}

/// `roads` gives the source segments `[x0, z0, x1, z1, width]` of a 250 m cell.
pub fn jeongok_lots<R: IntoIterator<Item = [f64; 5]>>(tiles: &Cover, roads: impl Fn((i32, i32)) -> R) -> Vec<Lot> {
    let mut result: Vec<Lot> = vec![];
    for [x0, z0, cols, rows] in POCKETS {
        let rng = random((x0 * 171 + z0) as f64);
        let small = x0 < 8100;
        let (x0, z0, half_cols, half_rows) = (x0 as f64, z0 as f64, cols as f64 / 2., rows as f64 / 2.);
        let angle = (rng.next() - 0.6) * 0.53;
        let spacing = if small { 21. } else { 25. };
        for i in 0..cols {
            for j in 0..rows {
                let (i, j) = (i as f64, j as f64);
                let x = round(x0 + (i - half_cols - j * angle) * spacing + rng.next() * 7.);
                let z = round(z0 + (j - half_rows + i * angle) * spacing + rng.next() * 7.);
                if rng.next() < 0.12 || tiles.at(x, z) != 0 || hypot(&[x - 7648., z + 51480.]) < 65. {
                    continue;
                }
                let w = if small { 9. } else { 11. } + round(rng.next() * 6.);
                let l = if small { 8. } else { 10. } + round(rng.next() * 6.);
                let yaw = angle + rng.next() * 0.18 - 0.09;
                let (c, s) = (cos(yaw), sin(yaw));
                let corners = [(-w / 2., -l / 2.), (-w / 2., l / 2.), (w / 2., -l / 2.), (w / 2., l / 2.)];
                if corners.iter().any(|(a, b)| tiles.at(x + a * c - b * s, z + a * s + b * c) != 0) {
                    continue;
                }
                let radius = hypot(&[w, l]) * 0.5 + 2.;
                if result.iter().any(|q| hypot(&[q.x - x, q.z - z]) < radius + hypot(&[q.w, q.l]) * 0.5) {
                    continue;
                }
                let (u, v) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
                let cells = (u - 1..=u + 1).flat_map(|a| (v - 1..=v + 1).map(move |b| (a, b)));
                let blocked = cells.flat_map(&roads).any(|[ox, oz, ex, ez, width]| {
                    let (dx, dz) = (ex - ox, ez - oz);
                    let t = max(0., min(1., ((x - ox) * dx + (z - oz) * dz) / or(dx * dx + dz * dz, 1.)));
                    hypot(&[x - ox - dx * t, z - oz - dz * t]) < radius + width * 0.5
                });
                if blocked {
                    continue;
                }
                let kind = if rng.next() < 0.29 {
                    3
                } else if !small && rng.next() < 0.16 {
                    2
                } else {
                    0
                };
                let h = match kind {
                    3 => 5.,
                    2 => 10.,
                    _ if rng.next() < if small { 0.84 } else { 0.62 } => 4.,
                    _ => 7.,
                };
                result.push(Lot { x, z, w, l, yaw: round(yaw * 1000.), h, kind });
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::oracle::{self, Value, check};
    use crate::scene::fields::flora;
    use std::collections::HashMap;

    /// `pavement` of seoul-landmarks.ts away from the Hanyang hill.
    fn pavement(kind: usize) -> impl Fn(f64, f64) -> f64 {
        move |x, z| {
            let ground = |x, z| flora::ground(kind, x, z);
            let (u, v) = ((x / 32.).floor() * 32., (z / 32.).floor() * 32.);
            let (a, b) = ((x - u) / 32., (z - v) / 32.);
            let (p, q) = (ground(u + 32., v), ground(u, v + 32.));
            if a + b <= 1. {
                ground(u, v) * (1. - a - b) + p * a + q * b
            } else {
                ground(u + 32., v + 32.) * (a + b - 1.) + p * (1. - b) + q * (1. - a)
            }
        }
    }

    #[test]
    fn same_as_web() {
        let (cover, kit) = (flora::cover(), Surfaces::open());
        check("scene/farmland", |case, input| match case {
            "structures" => {
                let (course, cells) = (oracle::course(&input["route"]), flora::cells(&input["cells"]));
                let farms = |kind| {
                    let b = Batch::new(&course, &kit, "farm");
                    for cell in &cells {
                        farm_structures(&b, &cover, *cell, pavement(kind), flora::clear);
                    }
                    oracle::model(&b.finish(), &kit)
                };
                Value::List((0..3).map(farms).collect())
            }
            "shades" => {
                let (b, rng) = (Batch::new(&oracle::course(input), &kit, "shades"), random(5.));
                for i in 0..900 {
                    let kind = i % 3;
                    let x = (rng.next() - 0.5) * 90000.;
                    let z = (rng.next() - 0.5) * 90000.;
                    soil_shade(&b, pavement(kind), x, flora::ground(kind, x, z), z, 3. + rng.next() * 9.);
                }
                let draws = oracle::model(&b.finish(), &kit);
                Value::object([("draws", draws), ("material", (&*kit.material(GROVE_SHADE)).into())])
            }
            "lots" => {
                let row = |r: &Value| <[f64; 5]>::try_from(r.nums()).unwrap();
                let roads: HashMap<_, Vec<_>> =
                    input.list().iter().map(|c| (flora::cell(&c["cell"]), c["rows"].list().iter().map(row).collect())).collect();
                let flat = |lots: Vec<Lot>| {
                    lots.iter().map(|q| [q.x, q.z, q.w, q.l, q.yaw, q.h, q.kind as f64]).collect::<Vec<_>>().into()
                };
                Value::List(vec![
                    flat(jeongok_lots(&cover, |_| None)),
                    flat(jeongok_lots(&cover, |c| roads.get(&c).into_iter().flatten().copied())),
                ])
            }
            _ => panic!("{case}"),
        });
    }
}

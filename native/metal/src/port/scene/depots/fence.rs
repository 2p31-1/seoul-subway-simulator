//! Fences around the depots.
use super::STABLED;
use super::car::Shell;
use crate::geom::{Geometry, Matrix4, color, v3};
use crate::material::{Mat, Material, Surfaces, mat};
use crate::model::{Draw, Instance, Range};
use crate::scene::geometry::Batch;
use crate::scene::land::{Cell, Surface};
use crate::scene::seoul_land::{SeoulLand, rail_pier_clear};
use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

const SHEET: Mat = mat("Depot fence sheet");
pub fn fence_material(kit: &Surfaces) {
    let mesh = Material { color: color(PAINT), roughness: 0.6, transparent: true, depth_write: false, opacity: 0.3, ..Material::standard() };
    kit.set("Depot fence sheet", mesh);
}

// The outlines of the depots: OpenStreetMap (ODbL), without the parts beside
// a station. That a fence stands on all of the outline, and its height,
// colour and wire, are estimates.
static LINES: LazyLock<Vec<Vec<[f64; 2]>>> = LazyLock::new(|| {
    let rows = include_str!("fences.txt").lines();
    rows.map(|row| {
        let n: Vec<f64> = row.split(' ').map(|p| p.parse().unwrap()).collect();
        n.chunks_exact(2).map(|p| [p[0], p[1]]).collect()
    })
    .collect()
});

const PAINT: u32 = 0x4b7f68;
const BAY: f64 = 2.5;
const HEIGHT: f64 = 2.;
/// Bays this close to each other change their detail together.
const GROUP: f64 = 62.5;
/// Metres to where the wires become a sheet, and to where the fence ends.
const REACH: [f64; 2] = [60., 420.];

/// One bay along z, with the post at its start.
fn frame() -> Geometry {
    let mut m = Shell::default();
    m.block([0., -0.6, -BAY / 2.], [0.06, HEIGHT + 0.6, 0.06], PAINT);
    for y in [0.08, HEIGHT - 0.08] {
        m.block([0., y, 0.], [0.03, 0.04, BAY], PAINT);
    }
    m.finish()
}
/// Upright wires, and barbed ones on arms that lean out.
fn wires() -> Geometry {
    let mut m = Shell::default();
    let paint = color(PAINT);
    let n = 24;
    for k in 1..n {
        let z = BAY * (k as f64 / n as f64 - 0.5);
        let (a, b, v) = (z - 0.004, z + 0.004, HEIGHT - 0.06);
        m.quad([[0., 0.1, b], [0., 0.1, a], [0., v, a], [0., v, b]], paint);
        m.quad([[0., 0.1, a], [0., 0.1, b], [0., v, b], [0., v, a]], paint);
    }
    let steel = 0x8d9391;
    for k in 0..3 {
        let t = k as f64 * 0.13;
        m.block([t, HEIGHT + t, -BAY / 2.], [0.13, 0.13, 0.035], PAINT);
        m.block([t + 0.05, HEIGHT + t + 0.13, 0.], [0.008, 0.008, BAY], steel);
    }
    m.finish()
}
fn sheet() -> Geometry {
    let mut m = Shell::default();
    let (a, b, white) = (-BAY / 2., BAY / 2., color(0xffffff));
    m.quad([[0., 0.1, b], [0., 0.1, a], [0., HEIGHT, a], [0., HEIGHT, b]], white);
    m.quad([[0., 0.1, a], [0., 0.1, b], [0., HEIGHT, b], [0., HEIGHT, a]], white);
    m.finish()
}

/// Whether a fence may stand here: off every road, path and track, and off
/// the slope of the line.
fn open(land: &SeoulLand, x: f64, z: f64) -> bool {
    let near = land.envelope.adjacent(x, z);
    let slope = 1.8 * (near.height - land.surface.ground(x, z)).abs().min(16.);
    near.distance > 4.5 + slope
        && land.envelope.floor(x, z, 2., 2., 0.) == f64::NEG_INFINITY
        && rail_pier_clear(&land.roads, &land.data.yards, x, z, 1., false)
}

/// The bays whose middle lies in a 250 m cell: start and end.
fn bays(cell: Cell) -> impl Iterator<Item = [[f64; 2]; 2]> {
    let sides = LINES.iter().flat_map(|line| line.windows(2));
    sides.flat_map(move |p| {
        let [[a, b], [u, v]] = [p[0], p[1]];
        let n = ((u - a).hypot(v - b) / BAY).round().max(1.);
        let at = move |k: f64| [a + (u - a) * k / n, b + (v - b) * k / n];
        (0..n as u32).map(move |k| [at(k.into()), at(f64::from(k) + 1.)]).filter(move |[p, q]| {
            let middle = [0, 1].map(|i| ((p[i] + q[i]) / 500.).floor() as i32);
            (middle[0], middle[1]) == cell
        })
    })
}

/// The fences of a 250 m cell.
pub fn fences(b: &Batch, land: &SeoulLand, cell: Cell) {
    // By group: the bays and the sum of their middles.
    let mut groups: BTreeMap<(i32, i32), (Vec<Instance>, [f64; 3])> = BTreeMap::new();
    for [p, q] in bays(cell) {
        if ![p, q].iter().all(|p| open(land, p[0], p[1])) {
            continue;
        }
        let [low, high] = [p, q].map(|[x, z]| land.surface.ground(x, z));
        // Every bay leans with the ground while its posts stay upright.
        let along = v3((q[0] - p[0]) / BAY, (high - low) / BAY, (q[1] - p[1]) / BAY);
        let long = along.x.hypot(along.z);
        if long < 0.2 || (high - low).abs() > 1.5 {
            continue;
        }
        let out = v3(along.z / long, 0., -along.x / long);
        let middle = [(p[0] + q[0]) / 2., (low + high) / 2., (p[1] + q[1]) / 2.];
        let mut m = *Matrix4::new().make_basis(out, v3(0., 1., 0.), along);
        m.set_position(middle[0], middle[1], middle[2]);
        let group = ((middle[0] / GROUP).floor() as i32, (middle[2] / GROUP).floor() as i32);
        let (bays, sum) = groups.entry(group).or_default();
        bays.push(Instance::new(&m, [1.; 3]));
        for (s, v) in sum.iter_mut().zip(middle) {
            *s += v;
        }
    }
    static SHAPES: LazyLock<[Arc<Geometry>; 3]> = LazyLock::new(|| [frame(), wires(), sheet()].map(Arc::new));
    let [frame, wires, sheet] = &*SHAPES;
    for (bays, sum) in groups.into_values() {
        let [x, y, z] = sum.map(|v| v / bays.len() as f64);
        let center = v3(x, y, z);
        for (shape, key, near, far) in [(frame, STABLED, 0., REACH[1]), (wires, STABLED, 0., REACH[0]), (sheet, SHEET, REACH[0], REACH[1])] {
            let mut draw = Draw::instanced(shape, key, bays.clone());
            draw.receive_shadow = true;
            draw.cast_shadow = near == 0. && far == REACH[1];
            b.push_within(draw, Range { center, near, far, hysteresis: 0. });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fences_enclose_the_depots() {
        let long = |l: &Vec<[f64; 2]>| l.windows(2).map(|p| (p[0][0] - p[1][0]).hypot(p[0][1] - p[1][1])).sum::<f64>();
        let all: f64 = LINES.iter().map(long).sum();
        assert!((30e3..80e3).contains(&all), "{all}");
        // Every bay belongs to exactly one cell.
        let [x, z] = LINES[0][0].map(|v| (v / 250.).floor() as i32);
        let near = (x - 8..=x + 8).flat_map(|i| (z - 8..=z + 8).map(move |j| (i, j)));
        let mut seen: Vec<_> = near.flat_map(bays).map(|p| p.map(|p| p.map(f64::to_bits))).collect();
        let n = seen.len();
        seen.sort();
        seen.dedup();
        assert!(n > 400 && seen.len() == n, "{n} {}", seen.len());
        assert!([frame(), wires(), sheet()].iter().all(|g| g.triangles() < 180));
    }
}

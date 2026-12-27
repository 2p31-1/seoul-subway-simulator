//! Roofs, yard walls, trees and standing cars of a quarter.
use super::data::{Cover, Fence, Home, Kind, Plot};
use super::room;
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, random};
use crate::scene::land::Land;
use crate::scene::props::{Lod, alley::{self, Alley}, placing};
use crate::scene::road_traffic::park_on;
use crate::scene::seoul_facades::{SeoulBlock, tree};
use crate::scene::seoul_landmarks::{pavement, ridge_roof};
use std::sync::{Arc, LazyLock};

/// Whether a square of a side about a point is free of the railway.
pub type Clear<'a> = &'a dyn Fn(f64, f64, f64) -> bool;

/// The skin of a hoop house, 1 by 1 by 1 with its foot at 0.
static HOOP: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let g = CylinderGeometry(&[0.5, 0.5, 1., 14., 1., 0., -js::PI / 2., js::PI]).rotate_x(-js::PI / 2.).scale(1., 2., 1.);
    Arc::new(g.compute_vertex_normals().bound())
});

fn seed(row: &SeoulBlock) -> f64 {
    (row.x * 20.).round() * 7919. + (row.z * 20.).round() * 104729.
}

/// What stands on top of the walls drawn by `SeoulBlocks::building`.
pub fn finish(b: &Batch, home: &Home, ground: f64, land: &dyn Land) {
    let row = &home.row;
    let SeoulBlock { x, z, w, l, yaw, h, .. } = *row;
    let rng = random(seed(row));
    let (angle, top) = (yaw * 0.001, ground + h);
    let (c, s) = (js::cos(angle), js::sin(angle));
    let part = |key: Mat, u: f64, v: f64, y: f64, size: [f64; 3], tone: u32| {
        b.block(key, x + c * u - s * v, y, z + s * u + c * v, size[0], size[1], size[2], tone, -angle);
    };
    let pick = |list: &[u32]| list[(rng.next() * list.len() as f64) as usize];
    if row.outline.is_some() {
        return;
    }
    match home.kind {
        Kind::House | Kind::Farm => {
            if home.kind == Kind::Farm || rng.next() < 0.46 {
                // The ridge runs along the longer side.
                let long = SeoulBlock { w: l, l: w, yaw: yaw + 1570.8, ..SeoulBlock { x, z, ..SeoulBlock::default() } };
                let turned = if w >= l { SeoulBlock { x, z, w, l, yaw, ..SeoulBlock::default() } } else { long };
                let tone = pick(&[0x7c4a3a, 0x8a4f3c, 0x3f5f78, 0x566a62, 0x4a4c50, 0x9a5b41]);
                ridge_roof(b, &turned, top, tone, js::min(1.9, turned.l * 0.2));
            } else if rng.next() < 0.7 {
                tank(b, row, top, &rng);
            }
        }
        Kind::Villa | Kind::Shop => {
            attached(b, home, ground, land);
            // A stairwell hut, a tank and the odd tin shelter on the flat roof.
            if w > 5. && l > 5. && !(w > 7. && l > 6.) {
                let deep = js::min(3.2, l * 0.4);
                part(Mat::BASE, 0., deep * 0.5 + 0.35 - l * 0.5, top + 1.15, [js::min(2.7, w * 0.5), 2.3, deep], 0xb3aca0);
            }
            if rng.next() < 0.55 {
                tank(b, row, top, &rng);
            }
            if l > 8. && rng.next() < 0.24 {
                let (u, v, tone) = (w * 0.24, l * 0.3, pick(&[0x4b7f94, 0x5c8f72, 0xa9aba6]));
                let (a, d) = (w * 0.42, js::min(4.2, l * 0.32));
                part(Mat::BASE, u, v, top + 2.28, [a, 0.09, d], tone);
                for (i, j) in [(-0.46, -0.46), (0.46, -0.46), (-0.46, 0.46), (0.46, 0.46)] {
                    part(Mat::STEEL, u + i * a, v + j * d, top + 1.1, [0.06, 2.3, 0.06], 0x8b9193);
                }
            }
            // Downpipes and gas pipes run the full height of a gable wall.
            for q in [-0.32, 0.36] {
                let side = if rng.next() < 0.5 { -1. } else { 1. };
                part(Mat::STEEL, side * (w * 0.5 + 0.06), q * l, ground + h * 0.5, [0.09, h, 0.09], pick(&[0xb9b6ab, 0xc9a14a, 0x9a9d9c]));
            }
        }
        Kind::Works => {
            let tone = pick(&[0x4f7f9c, 0x3c6a92, 0x5d8f7b, 0x9aa1a3, 0xb8bcb9, 0x7a5146]);
            let long = SeoulBlock { x, z, w: l, l: w, yaw: yaw + 1570.8, ..SeoulBlock::default() };
            let turned = if w >= l { SeoulBlock { x, z, w, l, yaw, ..SeoulBlock::default() } } else { long };
            // Wide halls carry several ridges side by side.
            let spans = js::max(1., js::round(turned.l / 19.));
            let (depth, a) = (turned.l / spans, turned.yaw * 0.001);
            for i in 0..spans as usize {
                let shift = (i as f64 + 0.5) * depth - turned.l * 0.5;
                let bay = SeoulBlock { x: x - shift * js::sin(a), z: z + shift * js::cos(a), l: depth, ..turned.clone() };
                ridge_roof(b, &bay, top, tone, js::min(2.6, depth * 0.14));
            }
            // A roller gate in the short wall.
            for side in [-1., 1.] {
                let gate = js::min(4.6, w * 0.4);
                part(Mat::BASE, 0., side * (l * 0.5 + 0.05), ground + 2.1, [gate, 3.8, 0.12], pick(&[0x7d8a92, 0x54707f, 0xa3a49e]));
            }
        }
        Kind::Shed => part(Mat::BASE, 0., 0., top + 0.06, [w + 0.4, 0.1, l + 0.4], pick(&[0x4b7f94, 0x5f6a70, 0xa9aba6, 0x6b4a3d])),
        Kind::Greenhouse => {
            let y = pavement(land, x, z) - 0.2;
            let (q, len) = (if w > l { -angle } else { -angle + js::PI / 2. }, js::max(w, l));
            let m = *Matrix4::new().make_rotation_y(q + js::PI / 2.).scale(v3(js::min(w, l), 1.6, len)).set_position(x, y, z);
            b.add(&HOOP, Mat::PAINT, &m, 0xd2d7d2);
        }
        Kind::Flats => {}
    }
}
/// A tile does not know how far away it is seen, so its many small things all
/// take the plain form.
pub const DETAIL: Lod = Lod::Mid;

/// Meters and condensers on the walls, and what stands at their foot.
fn attached(b: &Batch, home: &Home, ground: f64, land: &dyn Land) {
    let SeoulBlock { x, z, w, l, yaw, h, .. } = home.row;
    let rng = random(seed(&home.row) + 77.);
    let (angle, chance) = (yaw * 0.001, rng.next());
    let (c, s) = (js::cos(angle), js::sin(angle));
    let side = if rng.next() < 0.5 { -1. } else { 1. };
    // The wall across W, facing out along it.
    let face = js::atan2(side * c, side * s);
    let at = |v: f64, y: f64, out: f64| {
        let u = side * (w / 2. + out);
        v3(x + c * u - s * v, ground + y, z + s * u + c * v)
    };
    // The house stands level on the ground at its middle. What stands beside it
    // has ground of its own.
    let on = |v: f64, y: f64, out: f64| {
        let p = at(v, 0., out);
        v3(p.x, land.ground(p.x, p.z) + y, p.z)
    };
    let id = (rng.next() * 997.) as u32;
    let mut things = vec![];
    if chance < 0.6 {
        things.push((on(l * 0.41, 0.1, 0.02), face, id, Alley::Meters));
    }
    for floor in 0..js::min(5., (h / 2.8).floor()) as usize {
        if rng.next() < 0.45 {
            things.push((at(-l * 0.42, 0.9 + floor as f64 * 2.8, 0.02), face, id + floor as u32, Alley::Condenser));
        }
    }
    // Pots in a row, or bags put out for collection.
    let pots = rng.next();
    if pots < 0.3 {
        for i in 0..2 + (rng.next() * 3.) as usize {
            things.push((on(l * 0.2 - i as f64 * 0.74, 0.08, 0.42), face, id + i as u32, Alley::Planter));
        }
    } else if pots < 0.5 {
        for i in 0..2 {
            things.push((on(l * 0.12 + i as f64 * 0.46, 0.08, 0.3), face, id + i, Alley::Sack));
        }
    }
    placing::at_house(b, at(0., 1.5, 0.3), &things);
}
/// A plastic or steel water tank on its stand.
fn tank(b: &Batch, row: &SeoulBlock, top: f64, rng: &crate::scene::geometry::Random) {
    let (angle, r) = (row.yaw * 0.001, 0.55 + rng.next() * 0.35);
    let (c, s) = (js::cos(angle), js::sin(angle));
    let sign = if rng.next() < 0.5 { -1. } else { 1. };
    let (u, v) = (sign * (row.w * 0.5 - r - 0.7), row.l * (rng.next() * 0.5 - 0.35));
    let foot = v3(row.x + c * u - s * v, top, row.z + s * u + c * v);
    alley::model(b, foot, -angle, (rng.next() * 997.) as u32, DETAIL, Alley::Tank);
}

/// Walls round yards and works. A long wall steps down a slope.
pub fn fences(b: &Batch, plot: &Plot, land: &dyn Land, clear: Clear) {
    for &([x, z, u, v], kind) in &plot.fences {
        let (mx, mz) = ((x + u) / 2., (z + v) / 2.);
        if !clear(mx, mz, 1.) || b.on_street(mx, mz, 0.3) {
            continue;
        }
        let length = js::hypot(&[u - x, v - z]);
        // 긴 담은 가운데가 비켜도 끝이 선로에 닿는다.
        let n = js::ceil(length / 2.);
        if js::through(0., n, 1.).any(|i| !clear(x + (u - x) * i / n, z + (v - z) * i / n, 1.)) {
            continue;
        }
        let turn = -js::atan2(v - z, u - x);
        let ends = [pavement(land, x, z), pavement(land, u, v)];
        let (low, high) = (js::min(ends[0], ends[1]) - 0.3, js::max(ends[0], ends[1]));
        if kind == Fence::Gate {
            // Doors as wide as a wicket or a car come from the shared models.
            let id = js::abs(mx * 7. + mz * 13.) as u32;
            if alley::gate_between(b, v3(x, high, z), v3(u, high, v), id, DETAIL).is_none() {
                gate(b, [mx, high, mz], length, turn);
            }
            continue;
        }
        let (rise, wide, tone, key) = match kind {
            Fence::Gate => unreachable!(),
            Fence::Brick => (1.75, 0.2, 0x895f50, Mat::BASE),
            Fence::Block => (1.7, 0.17, 0xa9a69c, Mat::CEMENT),
            Fence::Render => (1.8, 0.2, 0xd8cdb8, Mat::BASE),
            Fence::Panel => (2.1, 0.07, 0x9fb0b4, Mat::BASE),
        };
        b.block(key, mx, (low + high + rise) / 2., mz, length, high + rise - low, wide, tone, turn);
        if kind != Fence::Panel {
            b.block(Mat::CEMENT, mx, high + rise + 0.04, mz, length, 0.09, wide + 0.1, 0xb6b2a7, turn);
        }
    }
}

/// Two posts and the painted steel doors between them, wide ones for a car.
fn gate(b: &Batch, [x, y, z]: [f64; 3], length: f64, turn: f64) {
    let rng = random(x * 57. + z * 331.);
    let tone = [0x2f5a45, 0x35506b, 0x6d3b30, 0x4c5053, 0x7f8586, 0x2f5a45][(rng.next() * 6.) as usize];
    let (c, s) = (js::cos(turn), -js::sin(turn));
    let part = |key: Mat, u: f64, h: f64, w: f64, height: f64, deep: f64, tone: u32| {
        b.block(key, x + c * u, y + h, z + s * u, w, height, deep, tone, turn);
    };
    for side in [-1., 1.] {
        part(Mat::BASE, side * (length / 2. - 0.14), 0.95, 0.3, 2.1, 0.3, 0x9a5f4b);
        part(Mat::CEMENT, side * (length / 2. - 0.14), 2.04, 0.38, 0.1, 0.38, 0xb6b2a7);
        part(Mat::BASE, side * (length / 4. - 0.07), 0.98, length / 2. - 0.32, 1.72, 0.06, tone);
    }
    if length < 1.8 {
        part(Mat::CEMENT, 0., 2.2, length + 0.3, 0.14, 0.9, 0xb6b2a7);
    }
}

/// Rise of the ground per metre along X and Z.
pub fn slope(land: &dyn Land, x: f64, z: f64) -> [f64; 2] {
    [(1., 0.), (0., 1.)].map(|(a, b)| (land.ground(x + a, z + b) - land.ground(x - a, z - b)) / 2.)
}

/// Trees, vegetable beds and standing cars.
pub fn yards(b: &Batch, plot: &Plot, land: &dyn Land, clear: Clear) {
    for &[x, z, height] in &plot.trees {
        if clear(x, z, height) && !land.on_track(x, z, height, height, 0.) {
            let rng = random(x * 131. + z * 1777.);
            tree(b, x, land.ground(x, z), z, height, &rng, height * 0.92, false);
        }
    }
    const PAINT: [u32; 9] = [0xe9eaea, 0xf4f4f1, 0x1d1f22, 0x2b2e33, 0x8d9296, 0xb9bdc0, 0x53585e, 0x27405f, 0x7a2a27];
    for ([x, z, angle], n) in room::cars(plot) {
        if !clear(x, z, 5.) || b.on_street(x, z, 1.) {
            continue;
        }
        let yaw = js::atan2(js::cos(angle), js::sin(angle));
        park_on(b, v3(x, land.ground(x, z) + 0.1, z), yaw, slope(land, x, z), PAINT[n as usize % PAINT.len()], n % 5 < 2);
    }
    for (cover, _, rings) in &plot.covers {
        if *cover == Cover::Beds {
            beds(b, &rings[0], land, clear);
        }
    }
}
/// Rows of vegetables across a small plot.
fn beds(b: &Batch, ring: &[[f64; 2]], land: &dyn Land, clear: Clear) {
    // Rows run along the longest edge.
    let edge = (0..ring.len()).map(|i| (ring[i], ring[(i + 1) % ring.len()]));
    let Some((p, q)) = edge.max_by(|a, b| {
        let d = |(p, q): &([f64; 2], [f64; 2])| js::hypot(&[q[0] - p[0], q[1] - p[1]]);
        d(a).total_cmp(&d(b))
    }) else { return };
    let turn = js::atan2(q[1] - p[1], q[0] - p[0]);
    let (c, s) = (js::cos(turn), js::sin(turn));
    let local: Vec<[f64; 2]> = ring.iter().map(|p| [p[0] * c + p[1] * s, p[1] * c - p[0] * s]).collect();
    let (low, high) = (js::min_of(local.iter().map(|p| p[1])), js::max_of(local.iter().map(|p| p[1])));
    let rng = random(low * 91. + high * 17.);
    let mut v = low + 0.7;
    while v < high - 0.4 {
        // The row crosses the outline an even number of times.
        let mut cuts: Vec<f64> = vec![];
        for i in 0..local.len() {
            let (a, b) = (local[i], local[(i + 1) % local.len()]);
            if (a[1] > v) != (b[1] > v) {
                cuts.push(a[0] + (b[0] - a[0]) * (v - a[1]) / (b[1] - a[1]));
            }
        }
        cuts.sort_by(f64::total_cmp);
        let tone = [0x4f7434, 0x6b8a3c, 0x3f6331, 0x86994d, 0x6e5a3c][(rng.next() * 5.) as usize];
        for pair in cuts.chunks_exact(2) {
            let (mut u, end) = (pair[0] + 0.5, pair[1] - 0.5);
            while u + 1. < end {
                let len = js::min(4., end - u);
                let m = u + len / 2.;
                let (x, z) = (m * c - v * s, m * s + v * c);
                let (a, e) = (land.ground(x - c * len / 2., z - s * len / 2.), land.ground(x + c * len / 2., z + s * len / 2.));
                if clear(x, z, len) {
                    b.rod(crate::scene::season::turf(b, Mat::RUBBER), v3(x - c * len / 2., a + 0.2, z - s * len / 2.), v3(x + c * len / 2., e + 0.2, z + s * len / 2.), 0.21, tone, 0.62);
                }
                u += len + 0.06;
            }
        }
        v += 1.15;
    }
}

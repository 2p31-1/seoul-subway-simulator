//! src/scene/hanyang-seoul.ts
use super::geometry::*;
use super::road_network::{Cell, Road, RoadId, RoadNetwork};
use crate::course::Platform;
use crate::geom::{Geometry, Vertex};
use crate::js;
use crate::lines::smoothstep;
use crate::material::Mat;
use std::collections::HashMap;

// Seoul Line 2, not Hanyang University at Ansan. Wangsimni-ro runs below
// the west windows; the east platform backs into the campus hillside.
// https://www.newshyu.com/news/articleView.html?idxno=17816
// https://commons.wikimedia.org/wiki/Category:Hanyang_University_Station
// Approximate the mapped centreline in city coordinates, independent of
// the departure station and which track the train is on.
pub const HILL_GRID: f64 = 2.;
pub fn on_hanyang_hill(x: f64, z: f64) -> bool {
    (5728. ..=5920.).contains(&x) && (896. ..=1280.).contains(&z)
}
pub fn campus_offset(x: f64, z: f64) -> f64 {
    x - 5791.3 - (z - 1036.) * (if z < 1036. { 0.092 } else { 0.127 })
}
// The extractor assigned five lanes to EACH carriageway. Moving both
// west clears the station but runs through the opposite block. Estimate
// three lanes per side here, closing the excess gap around the median.
pub fn hanyang_roads(roads: &mut RoadNetwork) {
    let shift = |z: f64| smoothstep(982., 1036., z) * (1. - smoothstep(1256., 1348., z));
    let yaw = |r: &Road| js::atan2(r.v - r.z, r.u - r.x);
    let mut cells: HashMap<Cell, Vec<RoadId>> = HashMap::new();
    // Carry the new lane distances to the end of each chain. Salts are
    // reused elsewhere, so restrict the search to the Wangsimni-ro tiles.
    for salt in [242., 3601.] {
        let mut chain = vec![];
        for i in 16..=23 {
            for j in 0..=6 {
                for (index, id) in roads.cell((i, j)).enumerate() {
                    if roads[id].chained && roads[id].salt == salt {
                        chain.push(((i, j), index, roads[id].clone()));
                    }
                }
            }
        }
        chain.sort_by(|a, b| a.2.chain.total_cmp(&b.2.chain));
        let mut prev: Option<RoadId> = None;
        let mut delta = 0.;
        for (cell, index, row) in chain {
            let Road { x, z, u, v, .. } = row;
            let offset = if salt == 242. { -1.15 } else { 5.48 };
            let dx = if x > 5700. && x < 5850. { offset * shift(z) } else { 0. };
            let du = if u > 5700. && u < 5850. { offset * shift(v) } else { 0. };
            let still = dx == 0. && du == 0.;
            if prev.is_none() && still && js::max(z, v) < 960. {
                continue;
            }
            let mut moved = Road { x: x - dx, u: u - du, chain: row.chain + js::round(delta * 10.), ..row.clone() };
            if !still && row.width == 17. && !row.bridge && row.forward == 5. && row.back == 0. {
                let lanes = 5. - js::round(shift((z + v) / 2.) * 2.);
                moved.width = lanes * 3.25 + 0.62;
                moved.forward = lanes;
            }
            delta += js::hypot(&[u - du - x + dx, v - z]) - js::hypot(&[u - x, v - z]);
            if let Some(prev) = prev {
                let before = roads.added_mut(prev);
                if before.u == moved.x && before.v == z && (!still || shift(before.z) != 0.) {
                    moved.begin = js::round(100. * (yaw(&moved) - yaw(before)));
                    before.end = moved.begin;
                }
            }
            let id = roads.add(moved);
            cells.entry(cell).or_insert_with(|| roads.cell(cell).collect())[index] = id;
            prev = Some(id);
        }
    }
    for (cell, list) in cells {
        roads.set_cell(cell, list);
    }
}
pub fn hill_level(x: f64, z: f64, base: f64) -> f64 {
    let east = campus_offset(x, z);
    // Keep the road cut west of the retaining wall. North of the platforms
    // the two tracks disappear into the hill together. At the south end the
    // bank falls away from the viaduct towards Jungnangcheon.
    let north = 1. - smoothstep(1000., 1028., z);
    let west = -5. - north * (5. + js::max(0., 1000. - z) * 0.2);
    let bank = smoothstep(west - (2. + 6. * north), west, east);
    let cover = 1. - smoothstep(1090., 1130., z);
    let shoulder = smoothstep(4., 10., east);
    let blend = bank
        * (1. - smoothstep(33., 65., east))
        * smoothstep(900., 954., z)
        * (1. - smoothstep(1215., 1260., z))
        * js::max(cover, shoulder);
    let crest = 31.2 + js::max(0., 1036. - z) * 0.09 + js::max(0., east - 9.) * 0.21;
    base + js::max(0., crest - base) * blend
}

// Refine only the cells under this hillside. Retain the surrounding DEM
// triangles, satellite UVs and the original terrain material/draw call.
/// The refined vertices lie at height 0 for `hill_level` to raise, and the
/// normals are to be worked out after that.
pub fn refine_hanyang(mut geometry: Geometry) -> Geometry {
    let source = std::mem::take(&mut geometry.indices);
    for cell in source.as_chunks::<6>().0 {
        let [x, _, z] = geometry.vertices[cell[0] as usize].position;
        if !on_hanyang_hill(x as f64 + 6144. + 16., z as f64 + 2048. + 16.) {
            geometry.indices.extend(cell);
        }
    }
    let stride = (192. / HILL_GRID) as u32 + 1;
    for z in js::through(896., 1280., HILL_GRID) {
        for x in js::through(5728., 5920., HILL_GRID) {
            let k = geometry.vertices.len() as u32;
            geometry.vertices.push(Vertex::at([x - 6144., 0., z - 2048.], [x / 4096. - 1., 1. - z / 4096.]));
            if x > 5728. && z > 896. {
                geometry.indices.extend([k - stride - 1, k - 1, k - stride, k - 1, k, k - stride]);
            }
        }
    }
    geometry.has.normal = false;
    geometry
}

/// The storey above both platforms: a pale flat roof over plain concrete with
/// small windows in groups of six. The southern part stands forward. Read from
/// the Seoul landscape record of 2019-20, seen from across Jungnangcheon.
/// The length and the width of about 20 m are from a Sentinel-2 image of July
/// 2025 with 10 m pixels: the white roof covers the platforms except for some
/// 12 m at the Wangsimni end. Photographs from the street of 2008 show the wall
/// divided into panels of about 1.2 m. Heights are estimates.
pub fn hanyang_hall(b: &Batch, st: &Platform, lo: f64, hi: f64) {
    let dir = b.course.dir;
    let (west, east) = if dir == 1. { (lo, hi) } else { (hi, lo) };
    let mid = (lo + hi) / 2.;
    let out = (west - mid).signum();
    let at = |t: f64| st.d + t * dir;
    let span = |from: f64, to: f64| (js::min(at(from), at(to)), js::max(at(from), at(to)));
    let (floor, eave) = (7.36, 12.2);
    let wall = 0xb9b3a6;
    // The glazed gate hall stands between the two halves of the wall.
    let gate = [-3.76, 7.76];
    let north = -st.half + 12.;
    let step = st.half - 62.;
    let street = |t: f64| west + out * if t > step { 1.35 } else { 0.24 };
    for (from, to) in [(north, gate[0]), (gate[1], step), (step, st.half)] {
        let (u, v) = span(from, to);
        let x = street((from + to) / 2.);
        b.sweep(Mat::BASE, u, v, &[P(west, floor), P(x, floor), P(x, eave)], wall, 3., 3.2);
        b.sweep(Mat::BASE, u, v, &[P(x + out * 0.03, 8.9), P(x + out * 0.03, 8.97)], 0x9c9586, 1., 3.2);
        // Joints of the facing panels. The bays have joints of their own.
        for y in [7.95, 9.45, 11.0, 11.6] {
            b.sweep(Mat::BASE, u, v, &[P(x + out * 0.006, y), P(x + out * 0.006, y + 0.035)], 0x8f897d, 1., 3.2);
        }
        // Bays of 10 m between shallow piers.
        let bays = js::max(1., js::round((to - from) / 10.));
        let bay = (to - from) / bays;
        for i in js::range_to(0., bays) {
            b.box_(Mat::BASE, at(from + i * bay), x + out * 0.06, (floor + eave) / 2., 0.24, eave - floor, 0.42, 0xaaa497);
        }
        for i in js::range(0., bays) {
            let centre = from + (i + 0.5) * bay;
            b.box_(Mat::BASE, at(centre), x + out * 0.05, 9.93, 0.16, 0.08, 7.0, 0x9d978b);
            for k in js::range(1., 8.) {
                for (y, h) in [(8.64, 2.44), (11.55, 1.26)] {
                    b.box_(Mat::BASE, at(from + i * bay + k * bay / 8.), x + out * 0.004, y, 0.012, h, 0.035, 0x8f897d);
                }
            }
            for k in js::range(0., 6.) {
                let d = at(centre + (k - 2.5) * 1.14);
                b.box_(Mat::STEEL, d, x + out * 0.012, 10.42, 0.05, 0.9, 0.88, 0x6d7373);
                b.box_(Mat::BASE, d, x + out * 0.03, 10.42, 0.04, 0.8, 0.78, 0x2c383f);
                b.box_(Mat::STEEL, d, x + out * 0.035, 10.42, 0.05, 0.8, 0.035, 0x6d7373);
            }
        }
    }
    // Side of the part that stands forward, and the two ends.
    b.box_(Mat::BASE, at(step), west + out * 0.68, (floor + eave) / 2., 1.36, eave - floor, 0.2, 0xb0a99c);
    for (t, wide) in [(north + 0.1, 0.24), (st.half - 0.1, 1.35)] {
        let x = west + out * wide;
        b.box_(Mat::BASE, at(t), (x + east) / 2., (floor + eave) / 2., js::abs(x - east), eave - floor, 0.2, wall);
    }
    for (from, to) in [(north, gate[0]), (gate[1], st.half)] {
        let (u, v) = span(from, to);
        b.sweep(Mat::BASE, u, v, &[P(east - out * 0.24, floor), P(east - out * 0.24, eave)], wall, 3., 3.2);
    }
    let (u, v) = span(gate[0], gate[1]);
    for (x, o) in [(west + out * 0.24, out), (east - out * 0.24, -out)] {
        b.sweep(Mat::BASE, u, v, &[P(x, 10.7), P(x, eave)], wall, 3., 3.2);
        // Canopy over each door.
        b.box_(Mat::PAINT, at(2.), x + o * 0.7, 10.62, 1.5, 0.16, 9.6, 0xe7e8e6);
    }
    for (from, to) in [(north - 0.5, step - 0.6), (step - 0.6, st.half + 0.6)] {
        let (u, v) = span(from, to);
        let (p, q) = (street(to) + out * 0.7, east - out * 0.8);
        let (l, r) = (js::min(p, q), js::max(p, q));
        b.sweep(Mat::BASE, u, v, &[P(l, eave), P(l, eave + 0.34), P(mid, eave + 0.5), P(r, eave + 0.34), P(r, eave), P(l, eave)], 0xa3a5a0, 4., 3.2);
        b.sweep(Mat::STEEL, u, v, &[P(p + out * 0.012, eave + 0.06), P(p + out * 0.012, eave + 0.32)], 0xa6aaa7, 1., 3.2);
        for d in js::upto(u + 6., v, 12.) {
            for x in [l, r] {
                let len = js::abs(x - mid) - 0.1;
                let tilt = js::atan2(0.16, js::abs(x - mid)) * (mid - x).signum();
                b.box_r(Mat::BASE, d, (x + mid) / 2., eave + 0.43, len, 0.07, 0.14, 0xa2a5a1, 0., 0., tilt);
            }
        }
        // Rain leaves a darker margin along both eaves.
        for (x, w) in [(l, 1.1), (l, 0.5), (r, -1.1), (r, -0.5)] {
            let rise = |x: f64| eave + 0.5 - 0.16 * js::abs(x - mid) / js::max(0.1, js::abs(if x < mid { l } else { r } - mid));
            let y = 0.006 + if js::abs(w) < 1. { 0.006 } else { 0. };
            b.sweep(Mat::BASE, u, v, &[P(js::min(x, x + w), rise(js::min(x, x + w)) + y), P(js::max(x, x + w), rise(js::max(x, x + w)) + y)], if js::abs(w) < 1. { 0x969993 } else { 0xa6a9a3 }, 1., 3.2);
        }
        for end in [u, v] {
            b.box_(Mat::BASE, end, (l + r) / 2., eave + 0.19, r - l, 0.38, 0.06, 0xb9bcb8);
        }
    }
    // Air handling plant along the campus side of the roof.
    for t in [-61., -24., 31., 64.] {
        b.box_(Mat::STEEL, at(t), east + out * 1.6, eave + 0.95, 1.5, 1.1, 2.3, 0xc3c8c8);
        b.box_(Mat::RUBBER, at(t), east + out * 2.36, eave + 0.95, 0.03, 0.8, 1.9, 0x4b5051);
    }
}

pub fn hanyang_seoul(b: &Batch, st: &Platform, lo: f64, hi: f64, f: f64) {
    let dir = b.course.dir;
    let west = if dir == 1. { lo } else { hi };
    let east = if dir == 1. { hi } else { lo };
    let a = st.d - st.half;
    let z = st.d + st.half;
    let mid = (lo + hi) / 2.;
    let at = |t: f64| st.d + t * dir;
    let cream = 0xead7b0;
    let band = 0x298564;
    let frame = 0x90968f;
    // Flat slab over both tracks. The only daylight at the north end
    // comes through the road-side windows, not a gap before the tunnel.
    let slab = |from: f64, to: f64, l: f64, r: f64| {
        b.sweep(Mat::CEMENT, from, to, &[P(l, 6.57), P(l, 7.42), P(r, 7.42), P(r, 6.57), P(l, 6.57)], 0xbdbbb0, 3., 3.2);
    };
    // Leave both stair flights open to the upper concourse, up to the last step.
    let left = (lo - st.edge) / 2.;
    let right = (hi + 2. * mid + st.edge) / 2.;
    slab(a, st.d - 3., lo - 0.32, hi + 0.32);
    slab(st.d - 3., st.d + 6.45, lo - 0.32, left - 1.18);
    slab(st.d - 3., st.d + 6.45, left + 1.18, right - 1.18);
    slab(st.d - 3., st.d + 6.45, right + 1.18, hi + 0.32);
    slab(st.d + 6.45, z, lo - 0.32, hi + 0.32);
    // Low coping and drainage seams on the part exposed towards Ttukseom.
    let start = at(9.);
    let end = at(st.half);
    for x in [lo, hi] {
        b.sweep(
            Mat::CEMENT,
            js::min(start, end),
            js::max(start, end),
            &[P(x - 0.17, 7.4), P(x - 0.17, 7.76), P(x + 0.17, 7.76), P(x + 0.17, 7.4)],
            0xd9d7cd,
            2.,
            3.2,
        );
    }
    for t in js::upto(12., st.half, 6.) {
        b.box_(Mat::BASE, at(t), mid, 7.428, hi - lo - 0.38, 0.031, 0.074, 0x797b74);
    }
    b.box_(Mat::BASE, st.d + 2., mid, 10.54, hi - lo + 0.47, 0.52, 11.5, 0xa59d8b);
    for side in [-1., 1.] {
        b.box_(Mat::TILE, st.d + 2. + side * 5.53, mid, 8.84, hi - lo + 0.2, 3.08, 0.28, cream);
        let x = mid + side * (hi - lo) / 2.;
        b.box_(Mat::GLASS, st.d + 2., x, 8.82, 0.22, 3.05, 11., 0x94bbbf);
        for j in js::through(-5., 5., 2.) {
            b.box_(Mat::STEEL, st.d + 2. + j, x, 8.82, 0.33, 3.05, 0.13, frame);
        }
    }
    b.sweep(Mat::TILE, a, z, &[P(east, -5.), P(east, 6.58)], cream, 2., 3.2);
    b.sweep(Mat::TILE, a, z, &[P(west, -5.), P(west, f + 1.01)], cream, 2., 3.2);
    b.sweep(Mat::GLASS, a, z, &[P(west, f + 1.01), P(west, f + 2.2)], 0xbed5d5, 1., 3.2);
    b.sweep(Mat::CEMENT, a, z, &[P(west, f + 2.2), P(west, 6.61)], 0xcdc8b9, 2., 3.2);
    // Continuous road elevation; the structure below the window sill is
    // set forward of the platform slab, not coplanar with the deck edge.
    let face = west - dir * 0.23;
    // Retaining wall along the bend in Wangsimni-ro. Return it into the
    // hillside north of the station rather than exposing a tunnel facade.
    let neck = at(-st.half);
    let tip = at(-st.half - 32.);
    let u = js::min(neck, tip);
    let v = js::max(neck, tip);
    b.sweep(Mat::CEMENT, u, v, &[P(face, -6.), P(face, 7.48), P(mid, 7.48)], 0xaba99c, 2.5, 3.2);
    for t in js::upto(0., 32., 4.) {
        b.box_(Mat::CEMENT, at(-st.half - t), face, 1.28, 0.39, 12.4, 0.39, 0x8b897e);
    }
    b.sweep(Mat::CEMENT, a, z, &[P(face, -5.), P(face, 0.92), P(west, 0.92)], 0x96958e, 2.6, 3.2);
    b.sweep(Mat::PAINT, a, z, &[P(face, 4.46), P(face, 4.68), P(west, 4.68)], band, 1., 3.2);
    b.sweep(Mat::PAINT, a, z, &[P(face, 6.12), P(face, 6.52), P(west, 6.52)], 0xd7d7cb, 1., 3.2);
    for y in [f + 1.01, f + 1.6, f + 2.2] {
        b.sweep(Mat::STEEL, a, z, &[P(west - 0.12, y), P(west + 0.12, y), P(west + 0.12, y + 0.09)], frame, 1., 3.2);
    }
    for t in js::through(-st.half, st.half, 2.5) {
        b.box_(Mat::STEEL, at(t), west, f + 1.605, 0.16, 1.19, 0.095, frame);
        if (t + st.half) % 5. != 0. {
            continue;
        }
        b.box_(Mat::PAINT, at(t), mid, 3.1, 0.34, 6.96, 0.4, 0x666c68);
        b.box_(Mat::CEMENT, at(t), mid, 6.21, 0.92, 0.73, 0.85, 0xaba99f);
        for x in [west, east] {
            b.box_(Mat::CEMENT, at(t), x, 2.91, 0.29, 7.4, 0.41, 0xb9b8ae);
        }
    }
    for x in [west, east] {
        let s = if x == west { dir } else { -dir };
        let inner = mid - s * 4.87;
        b.box_(Mat::TILE, at(-st.half), (x + inner) / 2., 3.1, js::abs(x - inner), 6.96, 0.35, cream);
        b.box_(Mat::TILE, at(st.half), (x + inner) / 2., 3.1, js::abs(x - inner), 6.96, 0.35, cream);
        let bay = (x + inner) / 2.;
        b.box_(Mat::BASE, at(st.half + 0.2), bay, 2.26, 1.42, 2.43, 0.11, 0x495457);
        b.box_(Mat::STEEL, at(st.half + 0.27), bay, 2.23, 1.25, 2.3, 0.071, 0x858c87);
        b.box_(Mat::BASE, at(st.half + 0.31), bay, 2.81, 0.85, 0.68, 0.042, 0x324749);
        for i in js::range(0., 5.) {
            b.box_(Mat::STEEL, at(st.half + 0.26), bay, 4.37 + i * 0.15, 2.62, 0.09, 0.23, 0x696e6a);
        }
    }
    let south = at(st.half);
    b.box_(Mat::CEMENT, south, mid, 6.23, hi - lo + 0.68, 0.69, 0.49, 0xb3b4ac);
    b.box_(Mat::PAINT, south + dir * 0.27, mid, 6.36, hi - lo + 0.76, 0.25, 0.14, band);
    for x in [west, east] {
        b.box_(Mat::STEEL, south + dir * 0.24, x, 3.11, 0.4, 6.3, 0.29, frame);
    }
}

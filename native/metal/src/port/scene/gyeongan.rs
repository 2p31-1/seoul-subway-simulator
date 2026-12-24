//! src/scene/gyeongan.ts
//!
//! Gyeongancheon beside the EverLine viaduct between the Yongin market and
//! Jeondae. The centre line follows OSM way 160461741. The satellite cover
//! has 16 m cells and reads most of this reach as riverside trees.
use crate::geom::{Geometry, Vertex};
use crate::js;
use crate::lines::smoothstep;
use crate::scene::riverside::{RiverCover, texel};
use crate::seoul::cover::Cover;
use std::sync::LazyLock;

static LINE: [[f64; 2]; 52] = [
    [20532., 36866.],
    [20504., 36809.],
    [20493., 36760.],
    [20487., 36598.],
    [20482., 36451.],
    [20533., 36373.],
    [20571., 36315.],
    [20643., 36213.],
    [20670., 36131.],
    [20689., 36113.],
    [20697., 36085.],
    [20696., 36060.],
    [20694., 35967.],
    [20727., 35893.],
    [20786., 35792.],
    [20870., 35617.],
    [20892., 35473.],
    [20912., 35294.],
    [20934., 35171.],
    [21014., 35045.],
    [21126., 34920.],
    [21255., 34815.],
    [21314., 34661.],
    [21296., 34466.],
    [21230., 34133.],
    [21223., 34109.],
    [21170., 33937.],
    [21074., 33704.],
    [20963., 33537.],
    [20958., 33529.],
    [20904., 33424.],
    [20859., 33382.],
    [20707., 33183.],
    [20631., 33049.],
    [20590., 32921.],
    [20577., 32788.],
    [20594., 32715.],
    [20659., 32664.],
    [20762., 32527.],
    [20831., 32439.],
    [20838., 32430.],
    [20998., 32238.],
    [21160., 32095.],
    [21314., 31964.],
    [21452., 31873.],
    [21632., 31831.],
    [21807., 31825.],
    [21977., 31804.],
    [22117., 31781.],
    [22154., 31764.],
    [22202., 31741.],
    [22282., 31632.],
];
// Water stage by distance along the centre line. It stays at or below the
// valley floor of the 64 m elevation raster and never rises downstream.
const STAGES: [[f64; 2]; 15] = [
    [0., 86.4],
    [280., 85.6],
    [425., 85.],
    [800., 80.4],
    [1170., 79.9],
    [1750., 78.8],
    [2300., 77.4],
    [2465., 76.2],
    [2915., 74.7],
    [3850., 73.6],
    [4320., 70.6],
    [4850., 69.6],
    [5970., 68.4],
    [6340., 66.5],
    [6900., 66.],
];
/// Half the width of the water, about 42 m between the photographed banks.
pub const GYEONGAN_HALF: f64 = 21.;
const APRON: f64 = 10.;
const REACH: f64 = 64.;
/// Distances along the centre line, and what it reaches on the map.
struct Course {
    start: Vec<f64>,
    west: f64,
    east: f64,
    north: f64,
    south: f64,
}
static COURSE: LazyLock<Course> = LazyLock::new(|| {
    let mut start = vec![0.];
    for p in LINE.windows(2) {
        start.push(start[start.len() - 1] + js::hypot(&[p[1][0] - p[0][0], p[1][1] - p[0][1]]));
    }
    let of = |i: usize| LINE.iter().map(move |p| p[i]);
    Course {
        start,
        west: js::min_of(of(0)) - REACH,
        east: js::max_of(of(0)) + REACH,
        north: js::min_of(of(1)) - REACH,
        south: js::max_of(of(1)) + REACH,
    }
});
fn stage(s: f64) -> f64 {
    let i = (1..STAGES.len() - 1).find(|&i| STAGES[i][0] >= s).unwrap_or(STAGES.len() - 1);
    let [a, h] = STAGES[i - 1];
    let [b, k] = STAGES[i];
    h + (k - h) * js::max(0., js::min(1., (s - a) / (b - a)))
}
pub struct Stream {
    pub away: f64,
    pub stage: f64,
}
/// Distance from the centre line and the water stage at the nearest point.
pub fn gyeongan(x: f64, z: f64) -> Option<Stream> {
    let c = &*COURSE;
    if x < c.west || x > c.east || z < c.north || z > c.south {
        return None;
    }
    let (mut best, mut s) = (REACH * REACH, -1.);
    for i in 1..LINE.len() {
        let [a, b] = LINE[i - 1];
        let (u, v) = (LINE[i][0] - a, LINE[i][1] - b);
        let t = js::max(0., js::min(1., ((x - a) * u + (z - b) * v) / (u * u + v * v)));
        let r = js::pow(x - a - u * t, 2.) + js::pow(z - b - v * t, 2.);
        if r < best {
            best = r;
            s = c.start[i - 1] + t * (c.start[i] - c.start[i - 1]);
        }
    }
    (s >= 0.).then(|| Stream { away: js::sqrt(best), stage: stage(s) })
}
// The channel has to survive a 32 m terrain mesh. Its bed is deep enough at
// the nearest vertices for the two shores to fall at the mapped width.
pub fn gyeongan_bed(x: f64, z: f64, h: f64) -> f64 {
    let Some(p) = gyeongan(x, z) else { return h };
    let shore = p.away - GYEONGAN_HALF;
    let bed = p.stage + js::max(-3., 0.2 * shore);
    bed + (js::max(h, p.stage + 0.5) - bed) * smoothstep(30., REACH, p.away)
}
/// The land cover with the channel, and its ground colours.
pub fn gyeongan_cover(tiles: &Cover) -> RiverCover {
    let mut out = RiverCover { cover: tiles.clone(), shore: tiles.clone() };
    let c = &*COURSE;
    for z in js::upto(js::floor(c.north / 16.) * 16. + 8., c.south, 16.) {
        for x in js::upto(js::floor(c.west / 16.) * 16. + 8., c.east, 16.) {
            let (key, id) = texel(x, z);
            let Some(kind) = tiles.tile(key).map(|t| t[id]) else { continue };
            let Some(p) = gyeongan(x, z) else { continue };
            // Mown banks line the water. Stray water cells further out are grass too.
            if p.away >= GYEONGAN_HALF + 18. && kind != 1 {
                continue;
            }
            out.cover.tile_mut(key).unwrap()[id] = if p.away < GYEONGAN_HALF { 1 } else { 4 };
            out.shore.tile_mut(key).unwrap()[id] = 4;
        }
    }
    out
}
pub fn gyeongan_water() -> Geometry {
    let start = &COURSE.start;
    let mut geometry = Geometry::default();
    for (i, &[x, z]) in LINE.iter().enumerate() {
        let [a, b] = LINE[i.saturating_sub(1)];
        let [c, d] = LINE[(i + 1).min(LINE.len() - 1)];
        let l = js::hypot(&[c - a, d - b]);
        let r = GYEONGAN_HALF + APRON;
        for side in [-1., 1.] {
            let at = [x - side * r * (d - b) / l, stage(start[i]), z + side * r * (c - a) / l];
            geometry.vertices.push(Vertex::at(at, [0.; 2]));
        }
        if i > 0 {
            let k = 2 * i as u32;
            geometry.indices.extend([k - 2, k - 1, k, k - 1, k + 1, k]);
        }
    }
    geometry.compute_vertex_normals().bound()
}

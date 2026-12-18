//! `src/scene/street-trees.ts`.
use super::clearance::Clearance;
use super::geometry::{Batch, Random};
use super::seoul_facades::tree;
use super::seoul_land::Land;
use super::street_finish::on_street;
use crate::js::{self, PI};
use crate::three::*;

/// The verge beside one side of a road segment.
pub struct Verge<'a> {
    /// The point at (t, q, y).
    pub at: &'a dyn Fn(f64, f64, f64) -> Vector3,
    pub edge: f64,
    pub sign: f64,
    pub side: f64,
    pub from: f64,
    pub to: f64,
    pub width: f64,
    pub yaw: f64,
    pub lamp_at: f64,
    pub crossing_at: f64,
    pub blocked: &'a dyn Fn(f64, f64) -> bool,
    pub seed: &'a Random,
}

/// A road may run beside a cutting even when its pavement clears the track.
/// Check each crown against both the active line and the mapped sidings.
/// The same 1.26 factor as SeoulLand.root covers the rotated, bent foliage.
pub fn street_tree_base(land: &dyn Land, clearance: &Clearance, p: Vector3, width: f64) -> Option<f64> {
    let Vector3 { x, z, .. } = p;
    let (y, span) = (land.ground(x, z), 1.26 * width);
    if js::abs(y - p.y) > 2.1 || land.water(x, z) || land.on_track(x, z, span, span, 0.) {
        return None;
    }
    // Keep street trees over deep tunnels where soil is above the clearance.
    if clearance.floor(x, z, span, span, 0.) > y {
        return None;
    }
    Some(y)
}

// Station centres in seoul.json. Denser rows near these campuses are an
// estimate, not surveyed tree positions. Small lanes retain a clear footway.
const CAMPUSES: [[f64; 2]; 10] = [
    [5803., 1141.], [8156., 2880.], [7547., -3289.], [6966., -2563.], [7432., -6349.],
    [-520., 29489.], [-9640., -4025.], [-29050., 12987.], [-4817., 1040.], [-2232., 9409.],
];
fn campus(p: Vector3) -> bool {
    CAMPUSES.iter().any(|[x, z]| (p.x - x) * (p.x - x) + (p.z - z) * (p.z - z) < 510. * 510.)
}

/// Gangbuk-gu cast iron tree pits with four panels and radial drainage slots.
/// https://ecotrail.co.kr/57/?bmode=view&idx=112339077
fn ironwork() -> BufferGeometry {
    let (mut pos, mut rgb, mut idx): (Vec<f64>, Vec<f64>, Vec<usize>) = Default::default();
    let mut quad = |a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3], tone: u32| {
        let (tint, k) = (color(tone), pos.len() / 3);
        for v in [a, b, c, d] {
            pos.extend(v);
            rgb.extend([tint.r, tint.g, tint.b]);
        }
        idx.extend([k, k + 2, k + 1, k, k + 3, k + 2]);
    };
    let circle = |a: f64, r: f64, y: f64| [js::cos(a) * r, y, js::sin(a) * r];
    let edge = |a: f64| circle(a, 0.47 / js::max(js::abs(js::cos(a)), js::abs(js::sin(a))), 0.023);
    quad([-0.5, 0., -0.5], [0.5, 0., -0.5], [0.5, 0., 0.5], [-0.5, 0., 0.5], 0x2b241d);
    // Bevel the frame down to the pavement inside the original pit footprint.
    for s in [-1., 1.] {
        let (o, i) = (0.5 * s, 0.47 * s);
        quad([-0.5 * s, 0., -0.5 * s], [o, 0., -0.5 * s], [i, 0.023, -0.47 * s], [-0.47 * s, 0.023, -0.47 * s], 0x70716b);
        quad([o, 0., -0.5 * s], [o, 0., o], [i, 0.023, i], [i, 0.023, -0.47 * s], 0x70716b);
    }
    for i in 0..16 {
        // Leave a narrow joint between castings and dish the collar into the soil.
        let a = i as f64 * PI / 8.;
        let b = (i + 1) as f64 * PI / 8. - if i % 4 == 3 { 0.035 } else { 0. };
        quad(edge(a), edge(b), circle(b, 0.4, 0.023), circle(a, 0.4, 0.023), if i % 8 < 4 { 0x555655 } else { 0x515250 });
        quad(circle(a, 0.39, 0.023), circle(b - 0.065, 0.39, 0.023), circle(b - 0.065, 0.242, 0.023), circle(a, 0.242, 0.023), 0x464846);
        quad(circle(a, 0.235, 0.023), circle(b, 0.235, 0.023), circle(b, 0.18, 0.), circle(a, 0.18, 0.), 0x696a63);
    }
    BufferGeometry::new()
        .set_attribute("position", Float32BufferAttribute(&pos, 3))
        .set_attribute("color", Float32BufferAttribute(&rgb, 3))
        .set_index(&idx)
        .compute_vertex_normals()
}

/// Reuse the two upright broadleaf trees in riverside-trees.png. The bottom
/// of the cards is cropped above the printed roots. Three curved planes
/// join the solid trunk and fork, leaving the footway visible underneath.
fn leaves() -> BufferGeometry {
    let (mut xyz, mut uv, mut colors, mut normals): (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) = Default::default();
    let mut idx = vec![];
    for i in 0..3 {
        let a = PI * i as f64 / 3.;
        let (c, s) = (js::cos(a), js::sin(a));
        for v in [0., 0.48, 1.] {
            for u in [-1., 0., 1.] {
                let x = u * if i == 1 { 0.45 } else { 0.5 } * if v == 0. { 0.81 } else { 1. };
                let z = x * x * if i == 2 { -0.53 } else { 0.46 };
                xyz.extend([c * x - s * z, v + if v == 0. && u != 0. { 0.074 } else { 0. }, s * x + c * z]);
                normals.extend([c * x, 0.9, s * x]);
                uv.extend([
                    if i == 1 { 0.763 + u * 0.207 } else { 0.263 + u * 0.229 },
                    if i == 1 { 0.578 + v * 0.28 } else { 0.572 + v * 0.428 },
                ]);
                let light = 0.53 + 0.66 * v;
                colors.extend([light, light, light * 0.96]);
                if u != -1. && v != 0. {
                    let k = xyz.len() / 3 - 1;
                    idx.extend([k - 4, k - 3, k, k - 4, k, k - 1]);
                }
            }
        }
    }
    BufferGeometry::new()
        .set_attribute("position", Float32BufferAttribute(&xyz, 3))
        .set_attribute("uv", Float32BufferAttribute(&uv, 2))
        .set_attribute("color", Float32BufferAttribute(&colors, 3))
        .set_attribute("normal", Float32BufferAttribute(&normals, 3))
        .set_index(&idx)
}
thread_local! {
    static GRATE: BufferGeometry = ironwork();
    static CROWN: BufferGeometry = leaves();
}
const UP: Vector3 = v3(0., 1., 0.);
fn avenue(b: &Batch, p: Vector3, o: &Verge, d: f64, width: f64, height: f64, school: bool) {
    let Verge { at, edge, yaw, seed, .. } = *o;
    if !b.kit.has("Street grate") {
        b.kit.set(
            "Street grate",
            &MeshStandardMaterial(|m| {
                m.vertex_colors = true;
                m.roughness = 0.78;
            }),
        );
    }
    let mut along = *at(d + 0.5, edge, 0.).sub(at(d - 0.5, edge, 0.));
    let mut across = v3(along.z, 0., -along.x);
    // makeBasis scales `along` in place, and the side branches reuse it.
    let mut matrix = *Matrix4::new().make_basis(*across.multiply_scalar(0.93), UP, *along.multiply_scalar(1.13));
    matrix.set_position(p.x, p.y, p.z);
    GRATE.with(|grate| b.add(grate, "Street grate", &matrix, 0xffffff));
    let up = |p: Vector3, y: f64| *p.clone().add_scaled_vector(UP, y);
    let radius = 0.085 + width * 0.013;
    let base = up(p, -0.12);
    let fork = up(p, 2.48 + seed.next() * 0.41);
    let key = if b.kit.has("Seoul bark") { "Seoul bark" } else { "base" };
    b.rod(key, base, fork, radius, 0x584c3d, 0.);
    b.rod(key, fork, up(p, 4.62), radius * 0.8, 0x594836, 0.);
    for sign in [-1., 1.] {
        let end = up(*p.clone().add_scaled_vector(along, sign * width * 0.146), 4.21 + seed.next() * 0.45);
        b.rod(key, fork, end, radius * 0.49, 0x61503f, 0.);
    }
    let y = 3.43 + seed.next() * 0.26;
    matrix.make_rotation_y(yaw + seed.next() * PI);
    matrix.scale(v3(width, height - y, width * if school { 0.91 } else { 0.76 }));
    matrix.set_position(p.x, p.y + y, p.z);
    let tone = match (school, seed.next()) {
        (true, r) => if r < 0.64 { 0x99ac80 } else { 0xa8b56d },
        (false, r) => if r < 0.5 { 0x8a9e76 } else { 0xabc19a },
    };
    CROWN.with(|crown| b.add(crown, "Seoul foliage", &matrix, tone));
}

pub fn street_trees(b: &Batch, land: &dyn Land, clearance: &Clearance, o: &Verge) {
    if !b.kit.has("Seoul foliage") {
        return;
    }
    let Verge { at, edge, side, sign, from, to, seed, .. } = *o;
    let school = campus(at((from + to) / 2., edge, 0.));
    let urban = side > 2. && o.width >= 10.;
    let spacing = if urban { if school { 7.9 } else { 9.1 } } else { 11.2 };
    let count = js::floor((to - from) / spacing);
    let mut i = -1.;
    while i + 1. < count {
        i += 1.;
        let d = from + (i + 0.5) * (to - from) / count + (seed.next() - 0.5) * 0.94;
        if js::abs(d - o.lamp_at) < 2.34 || js::abs(d - o.crossing_at) < 4.1 || (o.blocked)(d, 2.6) {
            continue;
        }
        // At 0.85 m from the kerb the 0.93 m pit leaves the tactile strip
        // (1.475–1.745 m) and the pedestrian side of the walk unobstructed.
        let p = at(d, edge + sign * if urban { 0.85 } else { side + 0.85 }, if urban { 0.146 } else { 0. });
        if on_street(&b.kit, p.x, p.z, if urban { 0.73 } else { 2.1 }) {
            continue;
        }
        let height =
            if urban { if school { 7.15 } else { 6.3 } + seed.next() * 1.74 } else { 4.7 + seed.next() * 4.1 };
        let width = if urban { if school { 4.24 } else { 3.45 } + seed.next() * 0.67 } else { height };
        let Some(y) = street_tree_base(land, clearance, p, width) else { continue };
        if urban {
            if y > p.y - 0.01 || p.y - y > 1.21 {
                continue;
            }
            avenue(b, p, o, d, width, height, school);
        } else {
            tree(b, p.x, y, p.z, height, seed, height, false);
            if seed.next() > 0.53 {
                let other = at(d + 1.76, edge + sign * (side + 0.64), 0.);
                if on_street(&b.kit, other.x, other.z, 1.43) {
                    continue;
                }
                if let Some(base) = street_tree_base(land, clearance, other, 3.6) {
                    tree(b, other.x, base, other.z, 1.32 + seed.next() * 0.74, seed, 3.6, true);
                }
            }
        }
    }
}

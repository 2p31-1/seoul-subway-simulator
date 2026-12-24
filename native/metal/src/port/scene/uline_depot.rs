//! `src/scene/uline-depot.ts`.
use super::geometry::{Batch, P, ProfilePoint, Sweep, random};
use super::guideway::tyre_guide;
use super::seoul_facades::{FOLIAGE, tree};
use super::verge::{creeper, grass_clump};
use super::way::gap_at;
use crate::course::Course;
use crate::geom::color;
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::seoul::noise::CREEPER;

// Yard of the U Line between the covered stop at the depot and the ramp up to
// the viaduct, from the front view BxtZRlTuhHQ 39-84 s (54968-54977). Metres
// run from the stop towards Tapseok and are read from the running time.
// Widths and heights are estimates.
const YARD: [f64; 2] = [24., 284.];
const MESH: Mat = mat("Depot mesh");

fn origin(c: &Course) -> Option<f64> {
    if c.line.code != "KjD" {
        return None;
    }
    c.stations.iter().find(|s| s.stop.name == "차량기지임시승강장").map(|s| s.d)
}
/// The yard lies level with the track, without the parapets of the viaduct.
pub fn on_depot_yard(c: &Course, d: f64) -> bool {
    origin(c).is_some_and(|from| {
        let u = (from - d) * c.dir;
        u > YARD[0] && u < YARD[1]
    })
}
/// Ends of the yard, where the track sections are split.
pub fn depot_ends(c: &Course) -> Vec<f64> {
    origin(c).map_or(vec![], |from| YARD.map(|u| from - c.dir * u).to_vec())
}

pub fn uline_depot(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some(from) = origin(c) else { return };
    let (p, q) = ((from - a) * c.dir, (from - z) * c.dir);
    let (near, far) = (js::max(YARD[0], js::min(p, q)), js::min(YARD[1], js::max(p, q)));
    if far <= near {
        return;
    }
    let at = |u: f64| from - c.dir * u;
    let span = |u: f64, v: f64| if c.dir < 0. { (at(u), at(v)) } else { (at(v), at(u)) };
    let (lo, hi) = span(near, far);
    // 1 on the right of the journey towards Tapseok.
    let right = -c.dir * c.layout_sign((lo + hi) / 2.);
    let edge = |d: f64, s: f64| if s * right > 0. { gap_at(c, d) } else { 0. };
    let strip = |key: Mat, s: f64, points: &[[f64; 2]], color: u32, tile: f64| {
        let side = s * right;
        let mut p: Vec<ProfilePoint> = points.iter().map(|&[x, y]| P(side * x, y)).collect();
        if side <= 0. {
            p.reverse();
        }
        b.sweep_with(key, lo, hi, &p, color, tile, 4., Sweep { shift: Some(&|d| edge(d, s)), uv_origin: from, ..Sweep::default() });
    };
    creeper(b);
    // Bank under the yard, paved on the left. On the right the paving carries
    // the lead from the sheds, then grass and two more roads on their own slab.
    strip(Mat::CEMENT, -1., &[[1.7, -0.44], [2.9, -0.44]], 0xa7a49a, 2.6);
    strip(CREEPER, -1., &[[2.9, -0.46], [8.6, -0.46], [17., -7.4]], 0xb0a97c, 1.4);
    strip(Mat::CEMENT, 1., &[[1.7, -0.44], [7., -0.44]], 0xa7a49a, 2.6);
    strip(CREEPER, 1., &[[7., -0.46], [10.8, -0.46]], 0xb0a97c, 1.4);
    strip(Mat::CEMENT, 1., &[[10.8, -0.44], [17.6, -0.44]], 0xa7a49a, 2.6);
    strip(CREEPER, 1., &[[17.6, -0.46], [19., -0.46], [28., -7.4]], 0xb0a97c, 1.4);
    // The lead closes in on the running road ahead of the ramp (54971-54973).
    let road = |p: f64, q: f64, offset: &dyn Fn(f64) -> f64| {
        let (u, v) = (js::max(p, near), js::min(q, far));
        if v > u {
            let (m, n) = span(u, v);
            tyre_guide(b, m, n, &|d| edge(d, 1.) + right * offset((from - d) * c.dir));
        }
    };
    road(24., 196., &|u| 4.6 - 1.2 * js::pow(js::max(0., u - 150.) / 46., 2.));
    for x in [12.5, 16.] {
        road(24., 250., &|_| x);
    }
    let fence = |s: f64, offset: f64, p: f64, q: f64, color: u32| {
        let side = s * right;
        let x = |d: f64| edge(d, s) + side * offset;
        let (u, v) = (js::max(p, near), js::min(q, far));
        if v <= u {
            return;
        }
        let (m, n) = span(u, v);
        let along = || Sweep { shift: Some(&x), ..Sweep::default() };
        for line in [[P(0., -0.44), P(0., 1.5)], [P(0., 1.5), P(0., -0.44)]] {
            b.sweep_with(MESH, m, n, &line, 0xffffff, 2., 2., along());
        }
        let rail = [P(-0.02, 1.48), P(-0.02, 1.53), P(0.02, 1.53), P(0.02, 1.48)];
        b.sweep_with(Mat::STEEL, m, n, &rail, color, 2., 2., along());
        for i in js::upto(js::ceil(u / 2.4), f64::INFINITY, 1.).take_while(|i| i * 2.4 < v) {
            b.box_(Mat::STEEL, at(i * 2.4), x(at(i * 2.4)), 0.53, 0.06, 1.98, 0.06, color);
        }
    };
    if !b.kit.has(mat("Depot mesh")) {
        b.kit.set(
            "Depot mesh",
            Material { color: color(0x6f9a85), roughness: 0.6, transparent: true, depth_write: false, opacity: 0.2, ..Material::standard() },
        );
    }
    // Green mesh beside the second track, dark pickets behind it, a second
    // mesh on the right just before the ramp.
    fence(-1., 3.1, 24., 150., 0x3f8f6c);
    fence(-1., 5.6, 60., 284., 0x6d7276);
    fence(1., 2.7, 236., 284., 0x9aa19c);
    fence(1., 7.8, 170., 240., 0x3f8f6c);
    // Bright bars between the walkway and the track.
    let (p, q) = (js::max(near, 122.), js::min(far, 168.));
    for i in js::upto(js::ceil(p / 0.24), f64::INFINITY, 1.).take_while(|i| i * 0.24 < q) {
        let d = at(i * 0.24);
        let x = edge(d, 1.) + right * 2.25;
        if i % 8. == 0. {
            b.box_(Mat::STEEL, d, x, 0.8, 0.07, 2.4, 0.07, 0xc9cdcf);
        } else {
            b.box_(Mat::STEEL, d, x, 0.8, 0.025, 1.9, 0.025, 0xc3c7c9);
        }
    }
    for y in [-0.12, 1.76, 1.98] {
        if q > p {
            let d = at((p + q) / 2.);
            b.box_(Mat::STEEL, d, edge(d, 1.) + right * 2.25, y, 0.06, 0.06, q - p, 0xc9cdcf);
        }
    }
    // Tall lighting masts with a ring of lamps.
    for [u, s, offset] in [[206., 1., 5.4], [262., -1., 7.4]] {
        if u < near || u >= far {
            continue;
        }
        let d = at(u);
        let x = edge(d, s) + s * right * offset;
        b.pole(Mat::STEEL, d, x, 9.6, 0.19, 20., 0xb9bdbd);
        b.pole(Mat::STEEL, d, x, 19.6, 0.95, 0.16, 0x8d9294);
        for k in js::range(0., 6.) {
            b.box_(Mat::STEEL, d + js::sin(k * 1.047) * 1.05, x + js::cos(k * 1.047) * 1.05, 19.4, 0.42, 0.22, 0.42, 0x5d6366);
        }
    }
    if !b.kit.has(FOLIAGE) {
        return;
    }
    // Pines behind the fence on the left, weeds on both sides.
    for i in js::upto(js::ceil(near / 4.6), f64::INFINITY, 1.).take_while(|i| i * 4.6 < far) {
        let rng = random(js::imul(i as i32 + 91, 2246822519_u32 as i32) as f64);
        let d = at(i * 4.6);
        if i * 4.6 > 70. && rng.next() < 0.9 {
            let p = b.coord(d, edge(d, -1.) - right * (7.2 + rng.next() * 1.1), -0.5);
            let h = 3.8 + js::pow(rng.next(), 2.) * 3.4;
            tree(b, p.x, p.y, p.z, h, &rng, h * 0.55, false);
        }
        for k in js::range(0., 4.) {
            for s in [-1., 1.] {
                let x = edge(d, s) + s * right * ((if s < 0. { 3.4 } else { 4.9 }) + rng.next() * 3.6);
                grass_clump(b, d + k * 1.1, x, -0.46, 0.12 + js::pow(rng.next(), 3.) * 0.5, &rng);
            }
        }
    }
}

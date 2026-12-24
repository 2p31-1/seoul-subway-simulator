//! src/scene/stations/shell-roof.ts
//!
//! Exit 2 of Jinjeop: a free glass roof on a triangular net of white tubes
//! over the stairs, carried by columns that fork like trees, with the lift
//! house at its low end (#23525, #23791, #29573, #31451). The size, the
//! height and the places of the columns are estimates.
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::platform_finish::Wall;
use crate::scene::stations::exit_form::Site;
use std::collections::HashMap;

const MIDDLE: [f64; 2] = [-1., 1.2];
const REACH: [f64; 2] = [11., 8.4];
const PITCH: f64 = 2.3;
const PALE: u32 = 0xe9ebe8;
/// Low beside the lift house, high towards the road, where the edge bends down.
pub fn shell_height(u: f64, v: f64) -> f64 {
    let q = js::min(1., js::max(0., (1. - (u - MIDDLE[0]) / REACH[0]) / 2.));
    let k = (v - MIDDLE[1]) / REACH[1];
    3.35 + 2.2 * js::sin(js::min(1., q / 0.72) * PI / 2.) - 1.35 * js::pow(js::max(0., (q - 0.72) / 0.28), 2.) - 0.55 * k * k
}
const SHELL_TRUNKS: [[f64; 2]; 4] = [[-5.4, -3.6], [-5.8, 4.9], [3.9, -4.1], [4.1, 6.2]];
/// Whether something of this radius would stand below the roof or in the lift house.
pub fn under_shell(u: f64, v: f64, radius: f64) -> bool {
    js::hypot(&[(u - MIDDLE[0]) / (REACH[0] + radius), (v - MIDDLE[1]) / (REACH[1] + radius)]) < 1.
        || js::abs(u - 11.4) < 2.2 + radius && js::abs(v - 1.6) < 2.9 + radius
}
#[derive(Clone, Copy)]
struct Node {
    u: f64,
    v: f64,
    rim: bool,
}
/// Corners and triangles of the net. The outer corners lie on the edge.
fn shell_net() -> (Vec<Node>, Vec<[usize; 3]>) {
    let mut nodes: Vec<Node> = vec![];
    let mut known = HashMap::new();
    let mut faces = vec![];
    let rise = PITCH * js::sqrt(3.) / 2.;
    let far = |u: f64, v: f64| js::hypot(&[(u - MIDDLE[0]) / REACH[0], (v - MIDDLE[1]) / REACH[1]]);
    let mut node = |i: i32, j: i32| {
        *known.entry((i, j)).or_insert_with(|| {
            let (i, j) = (i as f64, j as f64);
            let u = MIDDLE[0] + (i + j / 2.) * PITCH;
            let v = MIDDLE[1] + j * rise;
            let r = far(u, v);
            nodes.push(if r < 0.93 {
                Node { u, v, rim: false }
            } else {
                Node { u: MIDDLE[0] + (u - MIDDLE[0]) / r, v: MIDDLE[1] + (v - MIDDLE[1]) / r, rim: true }
            });
            nodes.len() - 1
        })
    };
    for j in -6..6 {
        for i in -10..10 {
            faces.push([node(i, j), node(i + 1, j), node(i, j + 1)]);
            faces.push([node(i + 1, j), node(i + 1, j + 1), node(i, j + 1)]);
        }
    }
    faces.retain(|t| t.iter().any(|&n| !nodes[n].rim));
    (nodes, faces)
}
pub fn shell_roof(b: &Batch, s: &Site) {
    let point = s.point;
    let (nodes, faces) = shell_net();
    let at = |n: usize, up: f64| {
        let Node { u, v, .. } = nodes[n];
        point(u, shell_height(u, v) + up, v)
    };
    // Two corners and the number of faces that meet there, in the order of drawing.
    let mut edges: Vec<(usize, usize, u32)> = vec![];
    let mut known = HashMap::new();
    for [p, q, r] in faces {
        // The fourth corner lies in the middle of one side.
        b.quad(Mat::GLASS, at(p, 0.09), at(q, 0.09), *at(q, 0.09).lerp(at(r, 0.09), 0.5), at(r, 0.09), 0x9cc6d6, 1.);
        for (m, n) in [(p, q), (q, r), (r, p)] {
            let id = *known.entry((m.min(n), m.max(n))).or_insert_with(|| {
                edges.push((m, n, 0));
                edges.len() - 1
            });
            edges[id] = (m, n, edges[id].2 + 1);
        }
    }
    // Tubes of the net, and a stout one along the edge.
    for (m, n, faces) in edges {
        b.rod(Mat::PAINT, at(m, 0.), at(n, 0.), if faces == 1 { 0.15 } else { 0.07 }, PALE, 0.);
    }
    for [u, v] in SHELL_TRUNKS {
        let foot = (s.ground)(u, v) - 0.3;
        let head = 2.05;
        b.rod(Mat::PAINT, point(u, foot, v), point(u, head, v), 0.17, PALE, 0.);
        b.rod(Mat::STEEL, point(u, foot, v), point(u, foot + 0.62, v), 0.23, 0x9aa0a0, 0.);
        for i in js::range(0., 4.) {
            let t = PI * (i + 0.5) / 2.;
            let x = u + js::cos(t) * 1.9;
            let z = v + js::sin(t) * 1.9;
            b.rod(Mat::PAINT, point(u, head - 0.08, v), point(x, shell_height(x, z) - 0.03, z), 0.1, PALE, 0.);
        }
    }
    lift_house(s);
}
fn lift_house(s: &Site) {
    let &Site { block, ground, .. } = s;
    let u = 11.4;
    let v = 1.6;
    let base = ground(u, v) - 0.4;
    let top = 5.1;
    let mid = (base + top) / 2.;
    let tall = top - base;
    block(Wall::Panel.material(), u, mid, v, 4., tall, 5.4, 0xd6d2c8);
    // Navy glass on the side of the stairs and round the door.
    block(Mat::BASE, u - 2.02, 2.3, v, 0.05, 3.9, 4.6, 0x1c3a63);
    block(Mat::GLASS, u - 2.06, 2.3, v, 0.03, 3.9, 4.6, 0x7fa6cf);
    block(Mat::BASE, u - 0.6, 2.3, v - 2.72, 2.6, 3.9, 0.05, 0x1c3a63);
    block(Mat::GLASS, u - 0.6, 2.3, v - 2.76, 2.6, 3.9, 0.03, 0x7fa6cf);
    for k in [-1., 0., 1.] {
        block(Mat::STEEL, u - 2.08, 2.3, v + k * 1.5, 0.05, 3.9, 0.06, 0x6b7f92);
        block(Mat::STEEL, u - 0.6 + k * 0.86, 2.3, v - 2.78, 0.06, 3.9, 0.05, 0x6b7f92);
    }
    for h in [1.35, 2.65] {
        block(Mat::STEEL, u - 2.08, h, v, 0.05, 0.05, 4.6, 0x6b7f92);
    }
    block(Mat::STEEL, u - 0.6, 1.2, v - 2.8, 1.1, 2.4, 0.06, 0xb9bfc1);
    block(Mat::BASE, u, top + 0.05, v, 4.14, 0.12, 5.54, 0xb5b2a9);
}

//! Street exits of the Shinbundang Line, only in this version.
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::exit_shape::{Board, frame_roof, prism};
use crate::scene::geometry::Batch;
use crate::scene::stations::exit_form::{Glaze, Site, TINTED};
use crate::scene::subway_entrances::Entrance;

const PIPE: u32 = 0xe6eae8;
const RED: u32 = 0xa8242d;
const GREEN: u32 = 0x8fc9b6;
/// Height of the name board under the second pipe.
const NAME: f64 = 2.6;

#[derive(Clone, Copy, PartialEq)]
pub enum Pipes {
    /// Broad leaning piers under a glass sheet on white pipes (19399, 27773,
    /// 24908, 30731, 33087).
    Gate,
    /// Glass over white ribs that swell out on one side only (430, 33093).
    Clam,
}
pub fn pipes(e: &Entrance) -> Option<Pipes> {
    match e.station {
        "동천" | "수지구청" | "성복" | "상현" | "광교중앙" => Some(Pipes::Gate),
        "청계산입구" => Some(Pipes::Clam),
        _ => None,
    }
}
pub fn pipe_board(e: &Entrance) -> Board {
    let width = js::min(e.width * 0.72, 2.6);
    Board {
        h: NAME,
        v: -e.length / 2. + 0.1,
        width,
        height: width / 8.,
        size: [512., 64.],
        back: true,
        blue: false,
    }
}
pub fn pipe_exit(b: &Batch, e: &Entrance, s: &Site, kind: Pipes) {
    // Green laminated glass, clearly coloured on every photograph.
    let s = &Site { glaze: Some(Glaze { roof: GREEN, side: Some(GREEN) }), ..*s };
    match kind {
        Pipes::Gate => pipe_gate(b, e, s),
        Pipes::Clam => clam(b, e, s),
    }
}

/// Two bent red bars on the glass, `u` beside it. They meet at the top, and on
/// Gate exits nearly at the foot too (19399). On Clam ones they stay apart (430).
fn red_frame(b: &Batch, s: &Site, u: f64, v: f64, top: f64, foot: f64) {
    let near = [(0.42, v - 0.08), (1.7, v - 0.3), (top, v)];
    let far = [(0.42, v + foot), (1.62, v + foot * 0.4 + 0.42), (top - 0.03, v + 0.08)];
    let bar = |a: (f64, f64), z: (f64, f64)| b.rod(Mat::PAINT, (s.point)(u, a.0, a.1), (s.point)(u, z.0, z.1), 0.035, RED, 0.09);
    for line in [near, far] {
        bar(line[0], line[1]);
        bar(line[1], line[2]);
    }
}
fn hangers(b: &Batch, s: &Site, v: f64, top: f64) {
    for u in [-0.8, 0., 0.8] {
        b.rod(Mat::STEEL, (s.point)(u, NAME + 0.17, v), (s.point)(u, top, v), 0.02, 0x2b2e31, 0.);
    }
}
fn pipe_gate(b: &Batch, e: &Entrance, s: &Site) {
    let (w, l) = (e.width, e.length);
    let (point, block, u) = (s.point, s.block, w / 2.);
    let (front, back) = (-l / 2., l / 2.);
    let room = |most: f64| js::min(most, e.apron[2] + 0.3);
    let lean = room(0.55);
    let reach = room(1.15);
    let sides = |side: f64, from: f64, to: f64| (js::min(side * from, side * to), js::max(side * from, side * to));
    for side in [-1., 1.] {
        // Panelled piers. Their joints show the darker core.
        let (a, z) = sides(side, u + 0.1, u - 0.36);
        let ring = |t: f64, inset: f64| {
            let (h, v) = (0.02 + 3.08 * t, front + 0.3 - lean * t);
            let (a, z, n, f) = (a + inset, z - inset, v + inset, v + 0.66 + 0.14 * t - inset);
            [[a, h, n], [z, h, n], [z, h, f], [a, h, f]]
        };
        prism(b, s, Mat::PAINT, ring(0., 0.012), ring(0.998, 0.012), 0x7f8587);
        for i in 0..5 {
            let i = i as f64;
            prism(
                b,
                s,
                Mat::PAINT,
                ring(i / 5. + 0.003, 0.),
                ring((i + 1.) / 5. - 0.003, 0.),
                0xd3d7d8,
            );
        }
        // Granite cheeks run down beside the steps.
        let (a, z) = if e.apron[if side > 0. { 1 } else { 0 }] > 0.4 {
            sides(side, u - 0.08, u + 0.36)
        } else {
            sides(side, u - 0.34, u + 0.1)
        };
        let end = front - js::min(1.3, js::max(0., e.apron[2] - 0.3));
        let face = |v: f64, top: f64| {
            let low = js::min((s.ground)(a, v), (s.ground)(z, v)) - 0.1;
            let top = js::max(top, low + 0.4);
            [[a, low, v], [z, low, v], [z, top, v], [a, top, v]]
        };
        if e.apron[2] > 1. {
            prism(b, s, Mat::BASE, face(front + 0.28, 0.5), face(front - 0.35, 0.5), 0xcbc9c4);
            prism(b, s, Mat::BASE, face(front - 0.35, 0.5), face(end, 0.06), 0xcbc9c4);
        }
        // The first pipe leaves the piers forwards and turns across.
        let run = [
            [u - 0.13, 2.94, front + 0.32 - lean],
            [u - 0.13, 3., front - reach + 0.32],
            [u - 0.36, 3., front - reach + 0.1],
        ];
        for pair in run.windows(2) {
            let p = |c: [f64; 3]| point(side * c[0], c[1], c[2]);
            b.rod(Mat::PAINT, p(pair[0]), p(pair[1]), 0.085, PIPE, 0.);
        }
        b.rod(
            Mat::PAINT,
            point(0., 2.96, front + 0.1),
            point(side * (u - 0.5), 3., front - reach + 0.1),
            0.05,
            PIPE,
            0.,
        );
    }
    b.rod(
        Mat::PAINT,
        point(-u + 0.33, 3., front - reach + 0.1),
        point(u - 0.33, 3., front - reach + 0.1),
        0.085,
        PIPE,
        0.,
    );
    b.rod(
        Mat::PAINT,
        point(-u + 0.2, 2.96, front + 0.1),
        point(u - 0.2, 2.96, front + 0.1),
        0.075,
        PIPE,
        0.,
    );
    hangers(b, s, front + 0.1, 2.9);
    let (tip, rear) = (front - room(1.4), front + 0.78);
    block(TINTED, 0., 3.2, (tip + rear) / 2., w + 0.36, 0.03, rear - tip, GREEN);
    for v in [front - reach + 0.1, front + 0.1] {
        for u in [-u + 0.5, 0., u - 0.5] {
            b.rod(Mat::STEEL, point(u, 3.02, v), point(u, 3.19, v), 0.016, 0x4b5052, 0.);
            block(Mat::STEEL, u, 3.178, v, 0.2, 0.014, 0.03, 0x4b5052);
        }
    }
    // Level over the landing, then down with the stairs.
    let from = front + 0.7;
    let height = |v: f64| 3.12 - 1.75 * js::pow(js::max(0., ((v - from) / (back - from) - 0.28) / 0.72), 1.1);
    frame_roof(b, e, s, &height, from, PIPE);
    let v = front + l * 0.4;
    for side in [-1., 1.] {
        red_frame(b, s, side * (u - 0.04), v, height(v) - 0.04, 0.14);
    }
}
/// Outline of a rib from the left wall to the tip on the right, going in.
const RIB: [[f64; 2]; 11] = [
    [0.02, 0.4],
    [0.36, 0.74],
    [0.56, 1.22],
    [0.55, 1.72],
    [0.3, 2.2],
    [-0.12, 2.6],
    [-0.75, 2.93],
    [-1.55, 3.1],
    [-2.35, 3.02],
    [-3.1, 2.76],
    [-3.72, 2.42],
];
fn clam(b: &Batch, e: &Entrance, s: &Site) {
    let (w, l) = (e.width, e.length);
    let (point, u) = (s.point, w / 2.);
    let front = -l / 2.;
    // Drawn for a mouth of 3.16 m.
    let scale = w / 3.16;
    let rib = |i: usize, out: f64, v: f64| {
        let [x, h] = RIB[i];
        let near = RIB[i.max(1) - 1];
        let next = RIB[(i + 1).min(RIB.len() - 1)];
        let (dx, dh) = (next[0] - near[0], next[1] - near[1]);
        let k = out / js::sqrt(dx * dx + dh * dh);
        point(u + x * scale + dh * k, h - dx * k, v)
    };
    let nose = js::min(0.6, e.apron[2]);
    let first = front - nose + 0.25;
    let last = l / 2. - 0.12;
    let count = 6;
    let at = |k: usize| first + (last - first) * k as f64 / count as f64;
    let post = -u - 0.36 * scale;
    for k in 0..=count {
        let v = at(k);
        for i in 0..RIB.len() - 1 {
            b.rod(Mat::PAINT, rib(i, 0., v), rib(i + 1, 0., v), 0.06, PIPE, 0.);
        }
        b.rod(Mat::PAINT, point(-u + 0.02, 0.4, v), point(post, 2.68, v), 0.065, PIPE, 0.);
        for i in [2, 5, 7, 9] {
            b.rod(Mat::STEEL, rib(i, 0.05, v), rib(i, 0.14, v), 0.022, 0x4b5052, 0.);
        }
        for foot in [u + 0.02, -u + 0.02] {
            b.rod(Mat::BASE, point(foot, 0.02, v), point(foot, 0.42, v), 0.1, 0xb9b8b3, 0.22);
        }
        if k == count {
            continue;
        }
        let next = at(k + 1);
        let (start, end) = (if k == 0 { front - nose } else { v }, next);
        for i in 0..RIB.len() - 1 {
            b.quad(
                TINTED,
                rib(i, 0.15, start),
                rib(i, 0.15, end),
                rib(i + 1, 0.15, end),
                rib(i + 1, 0.15, start),
                GREEN,
                1.,
            );
        }
        let side = |h: f64, v: f64| point(-u - 0.04 + (post + u) * (h - 0.4) / 2.28, h, v);
        b.quad(
            TINTED,
            side(0.45, v),
            side(2.6, v),
            side(2.6, next),
            side(0.45, next),
            GREEN,
            1.,
        );
        // Pipes between the ribs.
        for i in [2, 5, 9] {
            b.rod(Mat::PAINT, rib(i, 0., v), rib(i, 0., next), 0.035, PIPE, 0.);
        }
    }
    // The back is closed down to the wall.
    for i in 0..RIB.len() - 1 {
        let foot = |i: usize| point(js::max(-u, js::min(u, u + RIB[i][0] * scale)), 0.9, last);
        if RIB[i + 1][1] > 0.9 {
            b.quad(
                TINTED,
                foot(i),
                rib(i, 0., last),
                rib(i + 1, 0., last),
                foot(i + 1),
                GREEN,
                1.,
            );
        }
    }
    hangers(b, s, front + 0.1, 3.02);
    red_frame(b, s, u - 0.34, front + l * 0.2, 2.35, 0.6);
    red_frame(b, s, -u + 0.34, front + l * 0.2, 2.35, 0.6);
}

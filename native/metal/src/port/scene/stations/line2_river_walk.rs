//! Footbridge from exit 4 of Dangsan to the park on the Han River (172, 176,
//! 177, 179, 2338, 2359, OSM 1221654836). A boarded deck runs beside the
//! viaduct behind a wall of granite panels that carries half a roof, and ends
//! at a spiral stair around two round shafts with the lift. Widths and heights
//! are estimates in metres.
use crate::course::Platform;
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::geometry::*;
use crate::scene::platform_access::UNDERPASS_DROP;
use crate::scene::verge::verge_land;
use crate::scene::way::gap_at;
use crate::scene::wayside::cross_section;

const START: [f64; 2] = [-6617., 3402.4];
const END: [f64; 2] = [-6500.2, 3234.];
const DECK: f64 = 3.;
/// Nearest the deck comes to the axis of the next track.
const CLEAR: f64 = 4.9;
const CONCRETE: u32 = 0xb4b1a8;
const STEEL: u32 = 0xc3c7c8;
const RAIL: u32 = 0xa8553a;

pub fn river_walk(b: &Batch, st: &Platform, f: f64) {
    let c = &*b.course;
    if WEB_LOOK || c.line.code != "K2" || st.stop.code != "237" {
        return;
    }
    let long = js::hypot(&[END[0] - START[0], END[1] - START[1]]);
    let n = js::round(long / 6.);
    let gap = gap_at(c, st.d);
    let side = js::sign(cross_section(c, START[0], START[1], st.d).1 - gap / 2.);
    // Nodes on the edge by the wall: distance along the track, lateral place, level.
    let mut near = st.d;
    let nodes: Vec<[f64; 3]> = js::through(0., n, 1.)
        .map(|i| {
            let t = i / n;
            let (d, q) = cross_section(c, START[0] + (END[0] - START[0]) * t, START[1] + (END[1] - START[1]) * t, near);
            near = d;
            let track = if side > 0. { js::max(0., gap_at(c, d)) } else { js::min(0., gap_at(c, d)) };
            let edge = js::max(side * (q - track) - DECK / 2., CLEAR);
            [d, track + side * edge, f - UNDERPASS_DROP]
        })
        .collect();
    let at = |i: usize, out: f64, up: f64| b.coord(nodes[i][0], nodes[i][1] + side * out, nodes[i][2] + up);
    let land = verge_land(c);
    let street = st.ground.unwrap_or(c.frame(st.d).y - 10.);
    let ground = |x: f64, z: f64| land.as_ref().and_then(|l| l.ground.as_ref()).map_or(street, |g| g(x, z));
    let free = |x: f64, z: f64, r: f64| land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_none_or(|g| g(x, z, r));
    let both = |key: Mat, p: [Vector3; 4], color: u32, tile: f64| {
        b.quad(key, p[0], p[1], p[2], p[3], color, tile);
        b.quad(key, p[3], p[2], p[1], p[0], color, tile);
    };
    let last = nodes.len() - 1;
    for i in 0..last {
        let j = i + 1;
        let strip = |key: Mat, [o0, y0]: [f64; 2], [o1, y1]: [f64; 2], color: u32| {
            both(key, [at(i, o0, y0), at(j, o0, y0), at(j, o1, y1), at(i, o1, y1)], color, 1.6);
        };
        strip(Mat::BASE, [0., 0.], [DECK, 0.], 0x8d735c);
        strip(Mat::PAINT, [0.1, -0.5], [DECK - 0.1, -0.5], 0x9a9d9c);
        for o in [0.05, DECK + 0.05] {
            strip(Mat::PAINT, [o, -0.95], [o, 0.12], 0xd3d6d5);
        }
        // Granite on the side of the walk, plain concrete towards the trains.
        strip(Mat::GRANITE, [0.12, 0.], [0.12, 2.75], 0xaeaca5);
        strip(Mat::CEMENT, [-0.06, -0.3], [-0.06, 2.85], 0xc9c8c2);
        for (y, h) in [(1.9, 0.02), (0.98, 0.07)] {
            strip(Mat::PAINT, [if h > 0.05 { 0.2 } else { 0.126 }, y], [if h > 0.05 { 0.2 } else { 0.126 }, y + h], if h > 0.05 { RAIL } else { 0x77756f });
        }
        strip(Mat::PAINT, [-0.1, 2.75], [1.75, 2.62], 0xd9dbd8);
        strip(Mat::PAINT, [-0.1, 2.95], [1.8, 2.8], 0xb9bdbd);
        strip(Mat::PAINT, [1.8, 2.6], [1.8, 2.82], 0x8f9595);
        for k in [0.25, 0.75] {
            let mix = |o: f64, y: f64| {
                let (p, q) = (at(i, o, y), at(j, o, y));
                v3(p.x + (q.x - p.x) * k, p.y + (q.y - p.y) * k, p.z + (q.z - p.z) * k)
            };
            b.rod(Mat::STEEL, mix(0.127, 0.), mix(0.127, 2.75), 0.012, 0x77756f, 0.);
            b.rod(Mat::STEEL, mix(DECK, 0.), mix(DECK, 1.12), 0.045, STEEL, 0.);
            b.rod(Mat::PAINT, mix(0., -0.7), mix(DECK, -0.7), 0.1, 0x8f9392, 0.14);
        }
        for up in [0.22, 0.42, 0.62, 0.82] {
            b.rod(Mat::STEEL, at(i, DECK, up), at(j, DECK, up), 0.018, STEEL, 0.);
        }
        b.rod(Mat::PAINT, at(i, DECK, 1.14), at(j, DECK, 1.14), 0.045, RAIL, 0.);
        // Dark frames reach from the roof over the open side.
        if i % 2 == 0 {
            b.rod(Mat::PAINT, at(i, DECK + 0.12, 0.), at(i, DECK + 0.12, 2.9), 0.1, 0x3d4449, 0.2);
            b.rod(Mat::PAINT, at(i, 1.7, 2.85), at(i, DECK + 0.2, 2.85), 0.1, 0x3d4449, 0.2);
        }
        if i % 5 == 2 {
            let p = at(i, DECK / 2., -0.95);
            let foot = ground(p.x, p.z);
            if p.y - foot > 1.5 && free(p.x, p.z, 0.8) {
                b.rod(Mat::CEMENT, v3(p.x, foot - 0.8, p.z), v3(p.x, p.y - 0.4, p.z), 0.62, CONCRETE, 0.);
                b.rod(Mat::CEMENT, at(i, 0.1, -1.2), at(i, DECK - 0.1, -1.2), 0.28, CONCRETE, 0.9);
            }
        }
    }
    // The stair stands past the end, on the side away from the trains.
    let (p, q) = (at(last - 1, DECK / 2., 0.), at(last, DECK / 2., 0.));
    let step = js::hypot(&[q.x - p.x, q.z - p.z]);
    let (ux, uz) = ((q.x - p.x) / step, (q.z - p.z) / step);
    let middle = v3(q.x + ux * 3.4, q.y, q.z + uz * 3.4);
    let foot = ground(middle.x, middle.z);
    let rise = middle.y - foot;
    if !(2. ..30.).contains(&rise) {
        return;
    }
    let turn = js::atan2(-uz, -ux);
    let steps = js::ceil(rise / 0.17);
    let (inner, outer) = (1.25, 3.3);
    let on = |i: f64, r: f64, up: f64| {
        let a = turn + i * PI / 11.;
        v3(middle.x + js::cos(a) * r, middle.y - rise * i / steps + up, middle.z + js::sin(a) * r)
    };
    for i in js::range(0., steps) {
        let j = i + 1.;
        let flat = rise / steps;
        both(Mat::BASE, [on(i, inner, 0.), on(i, outer, 0.), on(j, outer, flat), on(j, inner, flat)], 0x8d735c, 1.6);
        both(Mat::CEMENT, [on(i, inner, -0.4), on(i, outer, -0.4), on(j, outer, -0.4), on(j, inner, -0.4)], CONCRETE, 1.6);
        both(Mat::CEMENT, [on(i, outer, -0.4), on(j, outer, -0.4), on(j, outer, 0.55), on(i, outer, 0.55)], CONCRETE, 1.6);
        both(Mat::CEMENT, [on(i, inner, -0.4), on(j, inner, -0.4), on(j, inner, 0.9), on(i, inner, 0.9)], CONCRETE, 1.6);
        for up in [0.75, 1.] {
            b.rod(Mat::STEEL, on(i, outer, up), on(j, outer, up), 0.025, STEEL, 0.);
        }
        b.rod(Mat::STEEL, on(i, outer, 0.5), on(i, outer, 1.), 0.02, STEEL, 0.);
    }
    let top = middle.y + 5.;
    for k in [-1., 1.] {
        let (x, z) = (middle.x - uz * k * 1.15 + ux * 4.6, middle.z + ux * k * 1.15 + uz * 4.6);
        b.rod(Mat::CEMENT, v3(x, foot - 0.8, z), v3(x, top - if k < 0. { 0.6 } else { 0. }, z), 1.05, 0xaaa69b, 0.);
    }
    let (x, z) = (middle.x + ux * 3.5, middle.z + uz * 3.5);
    b.rod(mat("dangsan-skylight"), v3(x, foot, z), v3(x, middle.y + 3.4, z), 0.95, 0xb6cbd0, 0.);
}

//! src/scene/gwangmyeong.ts
use crate::scene::wire_height::wire_height;
use crate::canvas::{canvas_map, css, Font, Pen, Stack};
use crate::course::Platform;
use crate::js;
use crate::lines::mix;
use crate::material::{mat, Mat};
use crate::scene::geometry::{Batch, Sweep, HALF, P, PI, WHITE as NO_TINT};
use crate::scene::open_station::{Apron, Bench};
use crate::scene::ballast::ballast;
use crate::scene::catenary::Overhead;
use crate::scene::catenary_parts::{Glaze, Lod, Site, arm};
use crate::scene::gwangmyeong_shell as shell;
use crate::scene::gwangmyeong_yard::{CENTRE, MESSENGER, MOUTHS, PLACES, WIDTH, WIRE, axis, headwall, sides, terminal, zigzag};
use crate::scene::boarding::Pose;
use crate::scene::platform_access::PlatformExit;
use crate::scene::signs::Signs;
use crate::scene::stations::moving_stairs::{Climb, Side};
use crate::scene::turnout::rail_centre;
use std::sync::Arc;

const SANS: Stack = &["sans-serif"];
const APPLE: Stack = &["Apple SD Gothic Neo", "sans-serif"];

// OSM ways 167713999, 167719091, 168404940 and 168405060. The shuttle
// stop_position nodes are 121.6 m apart along the line. Both fall on the
// outside roads, with the KTX islands and the two through roads in between.
/// How far past the middle of the hall the shuttle stops, southbound and northbound.
pub const STOPS: [f64; 2] = [65., 56.6];
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub center: f64,
    pub tracks: [f64; 8],
    pub start: f64,
    pub end: f64,
}
pub fn gwangmyeong_layout(d: f64, dir: f64) -> Layout {
    let center = d - STOPS[usize::from(dir != 1.)];
    let tracks = PLACES.map(|x| if dir == 1. { x } else { WIDTH - x });
    Layout { center, tracks, start: center - 222.5, end: center + 222.5 }
}

const WHITE: u32 = 0xdce0df;
const GREEN: u32 = 0x378a7c;
const NAVY: u32 = 0x1e477a;
fn track_hall(b: &Batch, &Layout { start, end, center, tracks }: &Layout) {
    let gauge = rail_centre(1.435);
    b.sweep(Mat::CEMENT, start, end, &[P(-14., -0.47), P(WIDTH + 14., -0.47)], 0x74767a, 2.8, 3.2);
    // The outer two running tracks continue through the ordinary way batches.
    // The through pair lies in ballast between its parapets, the platform
    // roads on raised concrete with a grated gutter beside them.
    let pair = [(tracks[2] + tracks[3]) / 2. + 0.16, (tracks[4] + tracks[5]) / 2. - 0.16];
    let stones = [P(pair[0], -0.3), P(tracks[3] - 1.4, -0.262), P(tracks[4] + 1.4, -0.262), P(pair[1], -0.3)];
    b.sweep(ballast(&b.kit), start, end, &stones, 0xd2d6d6, 1.48, 3.2);
    for &x in &tracks[1..7] {
        if x != tracks[3] && x != tracks[4] {
            let slab = [P(x - 1.6, -0.47), P(x - 1.6, -0.27), P(x + 1.6, -0.27), P(x + 1.6, -0.47)];
            b.sweep(Mat::CEMENT, start, end, &slab, 0x9a968c, 2.6, 3.2);
        }
        let near = x < 5.;
        for d in js::upto(start + 0.3, end, 0.625) {
            b.box_(Mat::SLEEPER, d, x, -0.212, 2.47, 0.124, 0.248, 0x888580);
            if near {
                for q in [x - gauge, x + gauge] {
                    b.box_(Mat::RUBBER, d, q, -0.147, 0.302, 0.024, 0.187, 0x312f2e);
                    for s in [-1., 1.] {
                        b.box_(Mat::GRIME, d, q + s * 0.093, -0.112, 0.047, 0.053, 0.112, 0x875f42);
                    }
                }
            }
        }
        for q in [x - gauge, x + gauge] {
            b.sweep(
                Mat::GRIME,
                start,
                end,
                &[
                    P(q - 0.064, -0.15),
                    P(q - 0.013, -0.11),
                    P(q - 0.013, -0.02),
                    P(q + 0.013, -0.02),
                    P(q + 0.013, -0.11),
                    P(q + 0.064, -0.15),
                ],
                0x80503a,
                1.,
                3.2,
            );
            b.sweep(
                Mat::CHROME,
                start,
                end,
                &[P(q - 0.0335, -0.024), P(q - 0.032, 0.), P(q + 0.032, 0.), P(q + 0.0335, -0.024)],
                0xd8d7cf,
                1.,
                3.2,
            );
        }
    }
    // The through pair is isolated from the platform roads by concrete
    // parapets capped with blue acoustic panels.
    for i in [2., 4.] {
        let x = (tracks[i as usize] + tracks[(i + 1.) as usize]) / 2.;
        b.sweep(
            Mat::CEMENT,
            start,
            end,
            &[P(x - 0.16, -0.47), P(x - 0.16, 1.62), P(x + 0.16, 1.62), P(x + 0.16, -0.47)],
            0x96958b,
            2.,
            3.2,
        );
        b.sweep(
            Mat::PAINT,
            start,
            end,
            &[P(x - 0.085, 1.62), P(x - 0.085, 2.15), P(x + 0.085, 2.15), P(x + 0.085, 1.62)],
            NAVY,
            1.,
            3.2,
        );
        for d in js::upto(start, end, 4.2) {
            b.box_(Mat::STEEL, d, x, 1.895, 0.2, 0.57, 0.074, 0x969698);
        }
    }
    hall_wires(b, &Layout { start, end, center, tracks });
}

// 6번 셔틀의 긴 가로봉은 1번 고속선의 팔 위를 지난다. 기둥에서 곧장 내려가면
// 고속선의 경사관과 드로퍼를 꿰므로, 6번 쪽 끝에서만 비스듬히 내려 건다.
// 가로봉 높이와 끝에서 물린 거리는 모형의 여유로 정한 추정치다.
fn plain_arm(q: f64, a: f64, west_shuttle: bool) -> (f64, [f64; 2], [f64; 2]) {
    if west_shuttle {
        let bar = 6.63;
        // 애자 아랫면은 조가선에 그대로 물리고 윗면만 가로봉과 함께 올린다.
        let (bottom, top) = (6.185, bar + 0.025);
        (bar, [a - (a - q).signum() * 1.4, bar], [(bottom + top) / 2., top - bottom])
    } else {
        (6.48, [q, 5.9], [6.345, 0.32])
    }
}

pub fn hall_wires(b: &Batch, &Layout { start, end, center, tracks }: &Layout) {
    // Twin cantilevers spring from the island edges and the centre barriers.
    let shuttle = |x: f64| x == tracks[0] || x == tracks[7];
    let height = |x: f64| if shuttle(x) { wire_height(&b.course, center) } else { WIRE };
    // 고속선의 전선은 기둥마다 좌우로 비켜 걸리고 그 사이를 곧게 지난다. 홀의 두 끝에서는 터널의
    // 전선과 가운데에서 만난다. 셔틀의 전선은 본선의 것을 그대로 잇는다.
    let west = if tracks[0] < tracks[7] { 1. } else { -1. };
    let held = |x: f64, j: f64| if shuttle(x) { x } else { x + west * zigzag(j) };
    for x in tracks {
        let h = height(x);
        // The outer commuter roads meet the banked approach wire at both
        // ends. The six intercity roads retain their higher contact line.
        let mut nodes: Vec<[f64; 2]> = (-7..=7).map(|j| [center + j as f64 * 30., held(x, j as f64)]).collect();
        nodes.insert(0, [start, x]);
        nodes.push([end, x]);
        for w in nodes.windows(2) {
            let [[p, u], [q, v]] = [w[0], w[1]];
            let off = |d: f64| mix(u, v, (d - p) / (q - p));
            // 조가선은 기둥에서 가장 높고, 고속선에서는 어귀를 지나며 터널의 높이로 내려간다.
            let low = if shuttle(x) { 0. } else { 6.19 - h - MESSENGER };
            let ends = [p, q].map(|d| if d == start || d == end { low } else { 0. });
            let sag = |d: f64| 4. * (d - p) * (q - d) / (30. * 30.) * 0.32 + mix(ends[0], ends[1], (d - p) / (q - p));
            b.sweep_with(
                Mat::STEEL,
                p,
                q,
                &[P(-0.013, h + 0.021), P(0., h), P(0.013, h + 0.021)],
                0x564c45,
                1.,
                2.,
                Sweep { shift: Some(&off), banked: shuttle(x), ..Default::default() },
            );
            let high = |d: f64, _: f64, y: f64| y - sag(d);
            let upper = Sweep { shift: Some(&off), height: Some(&high), ..Default::default() };
            b.sweep_with(Mat::STEEL, p, q, &[P(-0.013, 6.18), P(0., 6.201), P(0.013, 6.18)], 0x564c45, 1., 3.2, upper);
            for d in js::upto(p + if p == start { 6.5 } else { 0. }, q, 6.) {
                let (x, roll) = (off(d), if shuttle(x) { b.frame(d).roll * b.course.layout_sign(d) } else { 0. });
                b.rod(
                    Mat::STEEL,
                    b.coord(d, x - h * js::sin(roll), h * js::cos(roll) + 0.011),
                    b.coord(d, x, 6.19 - sag(d)),
                    0.007,
                    0x575854,
                    0.,
                );
            }
        }
    }
    for i in js::upto(0., 8., 2.) {
        let x = tracks[i as usize];
        let y = tracks[(i + 1.) as usize];
        let side = js::sign(y - x);
        // 셔틀과 그 옆 선로를 드는 기둥은 둘의 사이에 선다(24779, 26505). 서쪽의 두 선로는 지도에서 3 m밖에 떨어져 있지
        // 않아 기둥이 들어가지 않으므로 승강장 쪽에 남긴다.
        let q = if i == 0. {
            (x + y) / 2.
        } else {
            if i == 6. {
                x - side * 3.39
            } else {
                (x + y) / 2.
            }
        };
        for j in (-7..=7).map(f64::from) {
            let d = center + j * 30.;
            b.pole(Mat::BASE, d, q, 3.25, 0.105, 6.94, 0x919495);
            for a in [x, y] {
                let (h, a, fast) = (height(a), held(a, j), !shuttle(a));
                let roll = if fast { 0. } else { b.frame(d).roll * b.course.layout_sign(d) };
                let (at, y) = (a - h * js::sin(roll), h * js::cos(roll));
                let p = Overhead { axis: a, x: at, y, top: 6.19, feed: a, height: h, return_x: a, return_y: h, paired: false };
                let (site, root) = (Site { b, d, lod: Lod::Near }, q + js::sign(a - q) * 0.1);
                // 가운데의 고속 선로만 고속용 팔로 짐작했다. 셔틀의 휘는 팔은 26505에서 보인다.
                if fast && i != 0. && arm::high_speed(&site, &p, root, 6.7, 0., Glaze::Ac) || arm::cantilever(&site, &p, root, 6.7, 0., Glaze::Ac) {
                    continue;
                }
                let (bar, [sx, sy], [cy, height]) = plain_arm(q, a, i == 6. && !fast);
                b.rod(Mat::STEEL, b.coord(d, q, bar), b.coord(d, a, bar), 0.054, 0x858483, 0.095);
                b.rod(
                    Mat::STEEL,
                    b.coord(d, sx, sy),
                    b.coord(d, at, y + 0.011),
                    0.026,
                    0x888688,
                    0.,
                );
                b.box_(Mat::RUBBER, d, a, cy, 0.11, height, 0.115, 0x6c5948);
            }
        }
    }
}

// Wayfinding reconstructed from the blue overhead blades in the station
// photographs. Keep these specific to this hall and release them with it.
const BLADE: &str = "gwangmyeong-platform-";
fn blade(b: &Batch, n: usize) -> Mat {
    let name = format!("{BLADE}{n}");
    let key = mat(&name);
    if !b.kit.has(key) {
        b.kit.sign(&name, &Arc::new(canvas_map(640., 104., |g, w, h| paint_blade(g, w, h, n))), 0.92);
    }
    b.own_sign(key);
    key
}
fn paint_blade(g: &Pen, w: f64, h: f64, n: usize) {
    let text = [
        "",
        "서울 · 용산 방면",
        "부산 · 광주 · 목포 방면",
        "서울 · 용산 방면",
        "부산 · 광주 · 목포 방면",
        "광명행 전철 내리는 곳",
        "전철 타는 곳  구로 · 영등포",
    ];
    g.set_fill_style(css("#123e7c"));
    g.fill_rect(0., 0., w, h);
    g.set_fill_style(css("#ffdc52"));
    g.set_font(Font::new(SANS, 700, 82.));
    g.fill_text(&n.to_string(), 24., 81., None);
    g.set_fill_style(css("#fff"));
    g.fill_rect(90., 10., 3., h - 20.);
    g.set_font(Font::new(APPLE, 700, 48.));
    g.fill_text(text[n], 115., 70., 505.);
}

fn platform(b: &Batch, hall: &Layout, l: f64, r: f64, h: f64, numbers: &[f64], labels: &Signs, up: bool) {
    let &Layout { start, end, center, .. } = hall;
    let x = (l + r) / 2.;
    let shuttle = numbers.len() == 1;
    if shuttle {
        return shuttle_platform(b, hall, [l, r], h, numbers[0] as usize, labels, up);
    }
    b.sweep(Mat::CEMENT, start, end, &[P(l, -0.46), P(l, h - 0.16), P(r, h - 0.16), P(r, -0.46)], 0xaaa99f, 2.3, 3.2);
    b.sweep(shell::floor(b, true), start, end, &[P(l, h - 0.17), P(l, h), P(r, h), P(r, h - 0.17)], 0xf2f1ee, shell::SLABS, 3.2);
    for d in [start, end] {
        b.box_(Mat::CEMENT, d, x, h * 0.5 - 0.24, r - l, h + 0.48, 0.11, 0x9f9e98);
    }
    let edges = [-1., 1.];
    for (i, &s) in edges.iter().enumerate() {
        let i = i as f64;
        let edge = if s < 0. { l } else { r };
        let sign = blade(b, numbers[i as usize] as usize);
        let q = edge - s * 0.52;
        b.sweep(Mat::BUMPS, start, end, &[P(q - 0.143, h + 0.013), P(q + 0.143, h + 0.013)], 0xffdf72, 0.28, 3.2);
        b.sweep(Mat::PAINT, start, end, &[P(edge - s * 0.03, h + 0.008), P(edge - s * 0.18, h + 0.008)], 0xdedcd6, 1., 3.2);
        b.sweep(Mat::REFLECTION, start, end, &[P(edge - s * 1.4, h + 0.018), P(edge - s * 2.8, h + 0.018)], 0xbdd4e4, 1.7, 3.2);
        for j in (-4..=4).map(f64::from) {
            let d = center + j * 44. + 8.;
            let a = edge - s * 2.48;
            b.pole(Mat::STEEL, d, a, h + 1.51, 0.063, 3., 0x606872);
            b.box_(Mat::PAINT, d, a, h + 3., 3.2, 0.554, 0.139, NAVY);
            for k in [-1., 1.] {
                b.face(sign, d - k * (0.071 + b.print_gap(d)), a, h + 3., 3.14, 0.512, if k == 1. { 0. } else { PI }, NO_TINT, 0.);
            }
        }
    }
    for j in (-36..=36).map(f64::from) {
        let d = center + j * 6.;
        for k in [-1., 1.] {
            b.box_(Mat::PAINT, d, x + k * 1.66, h + 0.005, 1.13, 0.008, 1.13, 0x838881);
        }
    }
}

/// Half the length of the glazed hall.
const NAVE: f64 = 153.5;
/// The walk along the track of a shuttle platform, three steps down to the hall behind
/// it, and the row of columns on those steps (18856, 4789, 28593, 30654). Widths and
/// heights are estimates from the photographs.
const WALK: f64 = 3.1;
const STEP: [f64; 2] = [0.32, 0.16];
const SUNK: f64 = STEP[1] * 3.;
/// Half the length of the lower floor. Beyond it the platform lies under the open sky.
const LOW: f64 = 150.;
/// Distance between the columns, two in every bay of the vault.
const COLUMNS: f64 = 15.35 / 2.;
/// Underside of the ceiling over the lower floor, and the top of the deck on it.
const CEILING: f64 = 7.66;
const GALLERY: f64 = 8.51;
const BLUE: u32 = 0x2f5fa6;
/// The middle of the shuttle train along the axis, for the platform of road 5 and of road 6.
const TRAINS: [f64; 2] = [CENTRE + 65., CENTRE - 56.6];
/// Along the axis from the middle of the hall: the links with stairs, and the foot of those stairs.
const FLIGHTS: [f64; 4] = [-5., -3., 3., 5.];
const FOOT: f64 = 18.1;
const HEAD: f64 = 3.15;
fn foot(j: f64) -> f64 {
    j * 25. - js::sign(j) * FOOT
}
/// Whether the ceiling is open at `t` from the middle, over the upper part of a flight or round a lift.
fn open_above(t: f64) -> bool {
    FLIGHTS.iter().any(|&j| {
        let from = js::sign(j) * (j * 25. - t);
        from > 3.1 && from < 11.2
    }) || [-1., 1.].iter().any(|j| t > j * 25. + 3.1 && t < j * 25. + 9.)
}

/// How far below the edge of the platform somebody on their way out walks.
pub fn sunk(st: &Platform, exits: &[PlatformExit], p: &Pose) -> f64 {
    if st.stop.code != "P144-1" {
        return 0.;
    }
    let depth = js::abs(p.x) - st.edge - WALK;
    let level = SUNK * (depth / (STEP[0] * 2.)).clamp(0., 1.);
    // The first treads of the stairs begin on the lower floor.
    exits.iter().fold(level, |low, e| {
        let way = if e.end_d < e.d { -1. } else { 1. };
        let to = (e.d - p.d) * way;
        let along = to < 0.4 && to > -js::abs(e.end_d - e.d) && js::abs(p.x - e.x) < e.width / 2. + 0.2;
        if along { js::min(low, SUNK * (to / 0.4).clamp(0., 1.)) } else { low }
    })
}

/// Four seats in a row with their back to the wall (18856).
fn wall_seats(b: &Batch, d: f64, x: f64, floor: f64, side: f64) {
    for i in js::range(0., 4.) {
        let at = d + (i - 1.5) * 0.52;
        b.box_(Mat::PAINT, at, x, floor + 0.43, 0.44, 0.035, 0.48, 0xa9825f);
        b.box_r(Mat::PAINT, at, x - side * 0.25, floor + 0.67, 0.035, 0.4, 0.48, 0xa9825f, 0., 0., side * 0.16);
    }
    b.box_(Mat::STEEL, d, x, floor + 0.38, 0.07, 0.07, 2.06, 0x7d8285);
    for k in [-0.78, 0.78] {
        b.box_(Mat::STEEL, d + k, x, floor + 0.2, 0.06, 0.4, 0.06, 0x7d8285);
        b.box_(Mat::STEEL, d + k, x, floor + 0.025, 0.5, 0.05, 0.07, 0x7d8285);
    }
}

/// A steel railing from `a` to `z` along the platform, four bars between posts.
fn railing(b: &Batch, a: f64, z: f64, x: f64, h: f64) {
    for y in [0.22, 0.5, 0.78, 1.1] {
        let thick = if y > 1. { 0.055 } else { 0.034 };
        b.box_(Mat::CHROME, (a + z) / 2., x, h + y, thick, thick, z - a, 0xc3c6c6);
    }
    let n = js::max(1., js::ceil((z - a) / 1.9));
    for k in js::range_to(0., n) {
        b.pole(Mat::CHROME, a + (z - a) * k / n, x, h + 0.55, 0.026, 1.1, 0xb9bdbd);
    }
}

/// The platform of the shuttle: a walk along the track and a lower hall between a row
/// of thick columns and the panelled wall, under a cream ceiling with blue beams.
fn shuttle_platform(b: &Batch, hall: &Layout, [l, r]: [f64; 2], h: f64, number: usize, labels: &Signs, up: bool) {
    let &Layout { start, end, center, .. } = hall;
    let first = l < 0.;
    let side = if first { 1. } else { -1. };
    let (wall, edge) = if first { (l, r) } else { (r, l) };
    let low = h - SUNK;
    let back = edge - side * WALK;
    let (a, z) = (center - LOW, center + LOW);
    for (p, q) in [(start, a), (z, end)] {
        b.sweep(Mat::CEMENT, p, q, &[P(l, -0.46), P(l, h - 0.16), P(r, h - 0.16), P(r, -0.46)], 0xaaa99f, 2.3, 3.2);
        b.sweep(shell::floor(b, true), p, q, &[P(l, h - 0.17), P(l, h), P(r, h), P(r, h - 0.17)], 0xf2f1ee, shell::SLABS, 3.2);
        shell::wall(b, [p, q], wall, side, h, 7.83);
    }
    for d in [start, end] {
        b.box_(Mat::CEMENT, d, (l + r) / 2., h * 0.5 - 0.24, r - l, h + 0.48, 0.11, 0x9f9e98);
    }
    // From the wall to the track, or the other way round on the far side.
    let mut floor = vec![P(wall, low)];
    for k in [2., 1., 0.] {
        let x = back - side * STEP[0] * k;
        floor.extend([P(x, h - STEP[1] * (k + 1.)), P(x, h - STEP[1] * k)]);
    }
    floor.extend([P(edge, h), P(edge, h - 0.17)]);
    let mut mass = vec![P(back - side * 0.7, -0.46), P(back - side * 0.7, low - 0.02), P(back, h - 0.2), P(back + side * 0.01, h - 0.16), P(edge, h - 0.16), P(edge, -0.46)];
    if !first {
        floor.reverse();
        mass.reverse();
    }
    b.sweep(shell::floor(b, true), a, z, &floor, 0xf2f1ee, shell::SLABS, 3.2);
    b.sweep(Mat::CEMENT, a, z, &mass, 0xaaa99f, 2.3, 3.2);
    let deep = js::abs(back - wall);
    for (d, s) in [(a, -1.), (z, 1.)] {
        b.box_(Mat::CEMENT, d + s * 0.05, (wall + back) / 2., (h + low) / 2. - 0.02, deep, SUNK, 0.1, 0x9f9e98);
        for y in [0.5, 1.1] {
            b.box_(Mat::CHROME, d + s * 0.4, (wall + back) / 2., h + y, deep - 0.6, 0.05, 0.05, 0xc3c6c6);
        }
        for u in js::upto(0.3, deep, 1.9) {
            b.pole(Mat::CHROME, d + s * 0.4, wall + side * u, h + 0.55, 0.026, 1.1, 0xb9bdbd);
        }
    }
    shell::wall(b, [a, z], wall, side, low, 7.83);

    // The edge: a paving strip, and railings between the doors of the train.
    let q = edge - side * 0.52;
    b.sweep(Mat::BUMPS, start, end, &[P(q - 0.143, h + 0.013), P(q + 0.143, h + 0.013)], 0xffdf72, 0.28, 3.2);
    b.sweep(Mat::PAINT, start, end, &[P(edge - side * 0.03, h + 0.008), P(edge - side * 0.18, h + 0.008)], 0xdedcd6, 1., 3.2);
    b.sweep(Mat::REFLECTION, start, end, &[P(edge - side * 1.4, h + 0.018), P(edge - side * 2.8, h + 0.018)], 0xbdd4e4, 1.7, 3.2);
    let train = &b.course.line.train;
    let middle = TRAINS[usize::from(!first)];
    let mut doors: Vec<f64> = js::range(0., train.count)
        .flat_map(|i| train.doors.iter().map(move |dz| middle + (i - (train.count - 1.) / 2.) * train.length + dz))
        .collect();
    js::sort_by(&mut doors, |a, b| a - b);
    let tails = [doors[0] - 5.6, doors[doors.len() - 1] + 5.6];
    let gaps = doors.windows(2).map(|w| [w[0], w[1]]).chain([[tails[0] - 1.05, doors[0]], [doors[doors.len() - 1], tails[1] + 1.05]]);
    for [p, q] in gaps {
        if q - p > 3.4 {
            railing(b, p + 1.05, q - 1.05, edge - side * 0.25, h);
        }
    }

    // Columns on the steps, and railings between most of them.
    let line = back - side * 0.55;
    let count = js::ceil(LOW / COLUMNS) - 1.;
    for k in js::range_to(-count, count) {
        let d = center + k * COLUMNS;
        b.pole(Mat::CEMENT, d, line, (low + GALLERY) / 2., 0.43, GALLERY - low, 0xd9d6cb);
        if k % 2. == 0. {
            b.box_(Mat::RUBBER, d, line + side * 0.52, h + 3.1, 0.2, 0.42, 0.24, 0x24272a);
            b.box_(Mat::PAINT, d + 0.32, line + side * 0.44, h + 2.75, 0.14, 0.26, 0.2, 0xe4e3de);
        } else {
            b.rod(Mat::STEEL, b.coord(d, line + side * 0.4, h + 3.9), b.coord(d, line + side * 1.15, h + 4.05), 0.05, 0xb9bcbc, 0.);
            b.box_(Mat::PAINT, d, line + side * 1.2, h + 4.03, 0.42, 0.09, 0.26, 0xd9dad7);
            b.box_(Mat::STRIP, d, line + side * 1.2, h + 3.98, 0.34, 0.012, 0.2, 0xfff4dc);
        }
        let near = |t: f64| t > k * COLUMNS - 0.6 && t < (k + 1.) * COLUMNS + 0.6;
        let mouth = FLIGHTS.iter().any(|&j| near(foot(j) - js::sign(j) * 1.3));
        if k < count && !mouth && js::abs(k) % 4. != 1. {
            railing(b, d + 0.55, d + COLUMNS - 0.55, back + side * 0.06, h);
        }
    }

    // The ceiling between the wall and the columns, open over the stairs and the lifts.
    let rim = line - side * 0.6;
    let across = |u: f64, v: f64| if u < v { [u, v] } else { [v, u] };
    let [cl, cr] = across(wall, rim);
    let cuts: Vec<f64> = {
        let mut list: Vec<f64> = vec![-NAVE, NAVE];
        list.extend(FLIGHTS.iter().flat_map(|&j| [j * 25. - js::sign(j) * 3.1, j * 25. - js::sign(j) * 11.2]));
        list.extend([-1., 1.].iter().flat_map(|j| [j * 25. + 3.1, j * 25. + 9.]));
        js::sort_by(&mut list, |a, b| a - b);
        list
    };
    for w in cuts.windows(2).filter(|w| !open_above((w[0] + w[1]) / 2.)) {
        let (p, q) = (center + w[0], center + w[1]);
        b.sweep(Mat::PAINT, p, q, &[P(cr, CEILING), P(cl, CEILING)], 0xe9e1cd, 1., 3.2);
        b.sweep(Mat::CEMENT, p, q, &[P(cl, GALLERY), P(cr, GALLERY)], 0xb9b7b0, 2.3, 3.2);
        for d in [p, q] {
            b.box_(Mat::PAINT, d, (cl + cr) / 2., (CEILING + GALLERY) / 2. - 0.02, cr - cl, GALLERY - CEILING - 0.02, 0.12, 0xe4e2da);
        }
        // Joints of the panels, and small round lamps.
        for d in js::upto(p + 1.2, q, 1.2) {
            b.box_(Mat::RUBBER, d, (cl + cr) / 2., CEILING - 0.002, cr - cl, 0.004, 0.012, 0xb4ab97);
        }
        for u in [0.25, 0.5, 0.75] {
            b.box_(Mat::RUBBER, (p + q) / 2., wall + (rim - wall) * u, CEILING - 0.002, 0.012, 0.004, q - p, 0xb4ab97);
        }
        for d in js::upto(p + 1.8, q - 0.5, COLUMNS / 2.) {
            for u in [0.3, 0.7] {
                b.pole(Mat::STRIP, d, wall + (rim - wall) * u, CEILING - 0.01, 0.1, 0.02, 0xfff6e0);
            }
        }
    }
    // Blue beams: one along the columns, one along the wall and one from each column to a
    // concrete bracket on the wall (4789, 26505).
    for (u, half, foot, top) in [(rim, 0.14, CEILING - 0.62, GALLERY + 0.01), (wall + side * 0.16, 0.15, CEILING - 0.26, CEILING)] {
        let (p, q) = (u - half, u + half);
        let around = [P(p, top), P(q, top), P(q, foot), P(p, foot), P(p, top)];
        b.sweep(Mat::PAINT, center - NAVE, center + NAVE, &around, BLUE, 1., 3.2);
    }
    for k in js::range_to(-count, count) {
        let t = k * COLUMNS;
        if open_above(t) {
            continue;
        }
        let d = center + t;
        b.box_(Mat::PAINT, d, (wall + side * 0.9 + rim) / 2., CEILING - 0.2, js::abs(rim - wall) - 0.9, 0.4, 0.3, BLUE);
        b.box_r(Mat::CEMENT, d, wall + side * 0.5, CEILING - 0.42, 0.95, 0.62, 0.62, 0xd2d0c7, 0., 0., side * 0.5);
    }

    // Signs reach from posts at the wall towards the track.
    let sign = blade(b, number);
    for j in (-3..=3).map(f64::from) {
        let d = center + j * 44. + 8.;
        let post = wall + side * 2.3;
        b.pole(Mat::STEEL, d, post, low + 1.5, 0.075, 3., 0x4b545d);
        b.box_(Mat::STEEL, d, post + side * 1.5, low + 2.66, 3., 0.07, 0.09, 0xc4c7c8);
        b.box_(Mat::PAINT, d, post + side * 1.6, low + 2.98, 3.2, 0.554, 0.139, NAVY);
        for k in [-1., 1.] {
            b.face(sign, d - k * (0.071 + b.print_gap(d)), post + side * 1.6, low + 2.98, 3.14, 0.512, if k == 1. { 0. } else { PI }, NO_TINT, 0.);
        }
    }
    for j in (-4..=4).map(f64::from) {
        let d = center + j * 36.;
        let post = wall + side * 0.083;
        b.box_(Mat::STEEL, d, post, low + 1.99, 0.135, 0.876, 2.48, 0x545965);
        b.face(labels.name_for((side < 0.) != up), d, post + side * (0.071 + b.print_gap(d)), low + 1.99, 2.4, 0.8, side * HALF, NO_TINT, 0.);
        let map = j % 2. == 0.;
        let w = if map { 2.2 } else { 1.42 };
        b.box_(Mat::PAINT, d + 14., post, low + 1.72, 0.14, 1.45, w + 0.08, 0x555859);
        b.face(
            if map { labels.map } else { labels.ads[(js::abs(j) % 4.) as usize] },
            d + 14.,
            post + side * (0.073 + b.print_gap(d + 14.)),
            low + 1.72,
            w,
            1.34,
            side * HALF,
            NO_TINT,
            0.,
        );
        for o in [6.4, 22.4] {
            wall_seats(b, d + o, wall + side * 0.62, low, side);
        }
        if js::abs(j) <= 3. {
            b.pole(Mat::STEEL, d + 9., wall + side * 0.7, low + 0.41, 0.248, 0.82, 0xd3d4d1);
            b.pole(Mat::RUBBER, d + 9., wall + side * 0.7, low + 0.823, 0.192, 0.016, 0x292c32);
        }
    }
}

/// From the middle of the stairs of a shuttle platform to that of the escalator beside them.
const BELT: f64 = 2.15;
// Six transverse links, steel stringers and green-tinted glass balustrades.
// Ramp pitch and column bays are estimates from the interior photographs.
fn links(b: &Batch, center: f64, platforms: &[[f64; 3]], labels: &Signs) {
    let deck = 8.64;
    for j in [-5., -3., -1., 1., 3., 5.] {
        let d = center + j * 25.;
        b.box_(Mat::CEMENT, d, WIDTH / 2., deck - 0.44, WIDTH + 28., 0.88, 6.25, 0xcccdcb);
        for s in [-1., 1.] {
            let a = d + s * 3.13;
            let stairs = js::abs(j) > 1. && s == -js::sign(j);
            let lift = js::abs(j) == 1. && s == 1.;
            // On the shuttle platforms an escalator runs along the stairs, next to the wall.
            let openings: Vec<[f64; 2]> = platforms
                .iter()
                .filter(|_| stairs || lift)
                .map(|&[l, r, h]| {
                    let x = (l + r) / 2.;
                    let hw = if lift { 1.62 } else { 1.36 };
                    let belt = if stairs && h > 0.57 { BELT + 0.62 - hw } else { 0. };
                    if x < 0. { [x - hw - belt, x + hw] } else if x > WIDTH { [x - hw, x + hw + belt] } else { [x - hw, x + hw] }
                })
                .collect();
            let mut l = -14.;
            for [r, next] in openings.into_iter().chain([[WIDTH + 14., 0.]]) {
                let w = r - l;
                let x = (l + r) / 2.;
                b.box_(Mat::GLASS, a, x, deck + 0.65, w, 1.29, 0.08, 0x54b49e);
                b.box_(Mat::BASE, a, x, deck + 1.29, w, 0.089, 0.09, GREEN);
                b.box_(Mat::PAINT, a, x, deck + 0.94, w, 0.076, 0.092, 0xf6ce47);
                let count = js::ceil(w / 2.24);
                for k in js::range_to(0., count) {
                    b.box_(Mat::BASE, a, l + w * k / count, deck + 0.6, 0.061, 1.41, 0.113, GREEN);
                }
                l = next;
            }
            b.box_(Mat::STEEL, a, WIDTH / 2., deck - 0.48, WIDTH + 28., 0.15, 0.128, 0x8d9494);
        }
        for &[l, r, h] in platforms {
            let x = (l + r) / 2.;
            let shuttle = h > 0.57;
            // The columns along the walk carry the ends of the links.
            for side in [-1., 1.] {
                if shuttle {
                    break;
                }
                let q = x + side * 2.8;
                b.pole(Mat::BASE, d, q, (h + deck) / 2., 0.355, deck - h, WHITE);
                b.pole(Mat::STEEL, d, q, h + 0.162, 0.399, 0.324, 0xa0a3a4);
            }
            let h = if shuttle { h - SUNK } else { h };
            if js::abs(j) == 1. {
                b.box_(Mat::GLASS, d + 6., x, h + 5.45, 3.31, 10.9, 5.75, 0x95bdb6);
                for a in [-1., 1.] {
                    for k in [-1., 1.] {
                        b.box_(Mat::STEEL, d + 6. + a * 2.83, x + k * 1.62, h + 5.45, 0.178, 10.9, 0.172, 0x9a9d9d);
                    }
                }
                for y in [h + 0.31, h + 2.52, deck, deck + 2.52] {
                    b.box_(Mat::STEEL, d + 6., x, y, 3.38, 0.175, 5.77, 0x92999b);
                }
                b.box_(Mat::STEEL, d + 8.89, x, h + 1.13, 1.72, 2.25, 0.12, 0xb2b8b4);
                b.box_(Mat::RUBBER, d + 8.96, x, h + 1.13, 0.031, 2.25, 0.03, 0x424444);
                continue;
            }
            let sign = js::sign(j);
            let foot = d - sign * FOOT;
            let top = d - sign * HEAD;
            let count = 46.;
            for k in js::range(0., count) {
                let a = foot + (top - foot) * (k + 0.5) / count;
                let y = h + (deck - h) * (k + 1.) / count;
                b.box_(Mat::BASE, a, x, y - 0.139, 2.69, 0.276, 0.346, 0x9da1a2);
                b.box_(Mat::STEEL, a - sign * 0.14, x, y, 2.68, 0.018, 0.043, WHITE);
            }
            for s in [-1., 1.] {
                let q = x + s * 1.36;
                for (y, width, key, color) in
                    [(-0.234, 0.355, Mat::BASE, WHITE), (0.56, 0.533, Mat::GLASS, 0x5bb3a8), (1.14, 0.058, Mat::RUBBER, 0x33383c)]
                {
                    b.rod(key, b.coord(foot, q, h + y), b.coord(top, q, deck + y), width, color, 0.133);
                }
            }
            if shuttle {
                let run = (FOOT - HEAD) / count;
                let u = if x < 0. { x - BELT } else { x + BELT };
                let climb = Climb { b, d: foot, way: sign, f: h, steps: count, run, rise: (deck - h) / count, drift: 0., crest: true };
                climb.lane(u, 0.8);
                for s in [-1., 1.] {
                    climb.side(u + s * 0.5, Side::Tint(0x5bb3a8));
                }
                // The green truss below.
                b.rod(Mat::BASE, b.coord(foot, u, h - 0.62), b.coord(top, u, deck - 0.62), 0.38, GREEN, 0.96);
            }
            b.box_(Mat::PAINT, foot - sign * 0.78, x, h + 2.61, 2.87, 0.596, 0.12, 0x172a3f);
            b.face(labels.exit, foot - sign * 0.85, x, h + 2.61, 2.76, 0.548, if sign > 0. { 0. } else { PI }, NO_TINT, 0.);
            for k in [-1., 1.] {
                b.pole(Mat::STEEL, foot - sign * 0.78, x + k * 1.36, h + 1.21, 0.044, 2.42, 0x536071);
            }
        }
    }
}

// The central barrel vault spans the tracks. The two lower side galleries
// sit over the outside platforms, behind the steel lattice on each side.
// OSM building 371375388, 307 m. Steel and glazing proportions follow
// commons.wikimedia.org/wiki/File:Korail_Gwangmyeong_Station-Interior.JPG
// and File:Two_KTX_trains_and_two_metro_trains_in_Gwangmyeong_Station.JPG.
fn atrium(b: &Batch, &Layout { center, .. }: &Layout) {
    let a = center - 153.5;
    let z = center + 153.5;
    let axis = WIDTH / 2.;
    let sky = mat("gwangmyeong-glazing");
    if !b.kit.has(sky) {
        b.kit.set("gwangmyeong-glazing", b.kit.material(Mat::LIGHT).plain_copy());
    }
    let y = |u: f64| 34.8 - 0.00845 * u * u;
    for i in (-8..8).map(f64::from) {
        let u = i * 5.;
        let v = u + 5.;
        let key = if js::abs(u + 2.5) < 21. { sky } else { Mat::PAINT };
        b.sweep(key, a, z, &[P(axis + u, y(u)), P(axis + v, y(v))], if key == sky { 0xeffaff } else { 0x91999c }, 1., 6.);
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P(axis + u - 0.09, y(u)), P(axis + u - 0.09, y(u) - 0.43), P(axis + u + 0.09, y(u) - 0.43)],
            WHITE,
            1.,
            6.,
        );
        if key == sky {
            let h = (y(u) + y(v)) / 2.;
            b.sweep(
                Mat::BASE,
                a,
                z,
                &[P(axis + u + 2.5, h), P(axis + u + 2.5, h - 0.2), P(axis + u + 2.6, h - 0.2)],
                0xa3a6a4,
                1.,
                6.,
            );
            for k in (1..80).map(f64::from) {
                if k % 4. != 0. {
                    b.rod(
                        Mat::BASE,
                        b.coord(a + k * 307. / 80., axis + u, y(u) - 0.1),
                        b.coord(a + k * 307. / 80., axis + v, y(v) - 0.1),
                        0.059,
                        0x95999b,
                        0.109,
                    );
                }
            }
        }
    }
    for j in (-10..=10).map(f64::from) {
        let d = center + j * 15.35;
        for i in (-8..8).map(f64::from) {
            let u = i * 5.;
            let v = u + 5.;
            let p = b.coord(d, axis + u, y(u) - 0.31);
            let q = b.coord(d, axis + v, y(v) - 0.31);
            let w = b.coord(d, axis + u + 2.5, y(u + 2.5) - 1.96);
            b.rod(Mat::BASE, p, q, 0.163, WHITE, 0.);
            b.rod(Mat::BASE, b.coord(d, axis + u, y(u) - 1.95), b.coord(d, axis + v, y(v) - 1.95), 0.118, WHITE, 0.);
            b.rod(Mat::BASE, p, w, 0.079, WHITE, 0.);
            b.rod(Mat::BASE, w, q, 0.079, WHITE, 0.);
        }
        for s in [-1., 1.] {
            // The columns stand on the deck over the shuttle platforms. A short
            // corbel carries the arch foot inboard of it.
            let q = axis + s * 41.65;
            b.pole(Mat::BASE, d, q, (GALLERY + 22.7) / 2., 0.44, 22.7 - GALLERY, WHITE);
            b.rod(Mat::BASE, b.coord(d, q, 17.86), b.coord(d, axis + s * 40., y(40.) - 0.14), 0.234, WHITE, 0.);
            for t in [-1., 1.] {
                b.rod(Mat::BASE, b.coord(d, q, 13.27), b.coord(d, q + t * 3.44, 19.81), 0.25, WHITE, 0.);
            }
            if j < 10. {
                for t in [-1., 1.] {
                    b.rod(Mat::BASE, b.coord(d, q, 17.62 + t * 3.29), b.coord(d + 15.35, q, 17.62 - t * 3.29), 0.126, WHITE, 0.);
                }
            }
        }
    }
    for s in [-1., 1.] {
        let q = axis + s * 40.;
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P(q - s * 0.38, 13.3), P(q - s * 0.38, 14.2), P(q + s * 8., 14.2), P(q + s * 8., 21.7), P(q, 21.7)],
            WHITE,
            1.,
            6.,
        );
        b.sweep(Mat::PAINT, a, z, &[P(q - s * 0.396, 13.48), P(q - s * 0.396, 14.17)], NAVY, 1., 6.);
        b.sweep(Mat::GLASS, a, z, &[P(q + s * 3., 8.51), P(q + s * 3., 13.3)], 0xbadae3, 1., 6.);
        b.sweep(sky, a, z, &[P(q + s * 7., 8.5), P(q + s * 7., 13.3)], 0xa9c6d1, 1., 6.);
        b.sweep(Mat::STEEL, a, z, &[P(q + s * 1.65 - 0.15, 17.45), P(q + s * 1.65 + 0.12, 17.69)], 0xbbbbbb, 1., 6.);
        for d in js::through(a, z, 4.) {
            b.box_(Mat::BASE, d, q + s * 3., 10.94, 0.25, 4.85, 0.22, WHITE);
        }
        shell::curtain(b, if s < 0. { a } else { z }, s, 8.8, &y);
    }
    for x in [-13.8, WIDTH + 13.8] {
        b.sweep(Mat::CEMENT, a, z, &[P(x, -0.48), P(x, 8.76)], 0xc1bdb9, 2.2, 3.2);
        let s = js::sign(axis - x) * 0.16;
        b.sweep(Mat::STRIP, a, z, &[P(x + s, 6.14), P(x + s, 6.31)], 0xbfc8cf, 1., 6.);
    }
    sides(b, [a, z]);
    shell::eaves(b, [a, z]);
}

/// Between the glass front of the hall and the headwalls the station lies under
/// the open sky. Canopies cover the middle of the islands, and stairs lead up
/// from their ends. After File:Gwangmyeong_Station-Platform.JPG and
/// File:Busan-bound_KTX_emerging_from_Gwangmyeong_Station's_northern_tunnel.JPG
/// on Wikimedia Commons. Dimensions are read off the pictures.
fn open_ends(b: &Batch, &Layout { center, .. }: &Layout, platforms: &[[f64; 3]]) {
    for s in [-1., 1.] {
        let hall = center + s * 153.5;
        let mouth = center + s * 222.5;
        for (i, &[l, r, h]) in platforms.iter().enumerate() {
            let island = i == 1 || i == 2;
            let x = (l + r) / 2.;
            let far = mouth - s * if island { 24. } else { 4. };
            let (p, q) = (js::min(hall, far), js::max(hall, far));
            let (west, east) = (r - 0.9, l + 0.9);
            // Steel decking falls from both eaves to a gutter over the columns.
            let roof = [P(east, h + 4.45), P(x, h + 4.05), P(west, h + 4.45)];
            b.sweep(Mat::PAINT, p, q, &roof, 0x9ea2a5, 1., 3.);
            b.sweep(Mat::BASE, p, q, &roof.map(|[u, y, k]| [u, y + 0.13, k]), 0x868b8d, 1., 3.);
            for d in js::upto(p + 0.5, q, 1.) {
                for (from, to) in [(east, x), (x, west)] {
                    let y = |u: f64| h + if u == x { 4.21 } else { 4.61 };
                    b.rod(Mat::BASE, b.coord(d, from, y(from)), b.coord(d, to, y(to)), 0.03, 0x9ba0a2, 0.12);
                }
            }
            for u in [east, west] {
                let eave = [P(u - 0.09, h + 4.38), P(u - 0.09, h + 4.66), P(u + 0.09, h + 4.66), P(u + 0.09, h + 4.38)];
                b.sweep(Mat::BASE, p, q, &eave, 0xc9cccd, 1., 3.);
            }
            for d in js::upto(p + 4.5, q, 9.) {
                for u in [x - 2.3, x + 2.3] {
                    b.pole(Mat::BASE, d, u, h + 2.05, 0.2, 4.1, 0xb9bdc0);
                    b.pole(Mat::STEEL, d, u, h + 0.35, 0.215, 0.7, 0x8f9497);
                }
                for (from, to) in [(east, x), (x, west)] {
                    let y = |u: f64| h + if u == x { 3.86 } else { 4.28 };
                    b.rod(Mat::BASE, b.coord(d, from, y(from)), b.coord(d, to, y(to)), 0.24, 0xb4b8ba, 0.14);
                }
                b.box_(Mat::STRIP, d + 4.5, x, h + 3.98, 0.14, 0.08, 1.3, 0xf2efe0);
            }
            for d in js::upto(p + 1.5, q, 1.5) {
                for u in [east + 0.05, west - 0.05] {
                    b.box_(Mat::STEEL, d, u, h + 4.52, 0.26, 0.2, 0.16, 0x8f9496);
                }
            }
            if island {
                tower(b, mouth - s * 6.6, x, h, s);
                // The end of the platform, with a green railing and its gate.
                let end = mouth - s * 2.6;
                for y in [0.35, 0.72, 1.1] {
                    b.box_(Mat::BASE, end, x, h + y, r - l - 0.5, 0.05, 0.05, GREEN);
                }
                let count = js::ceil((r - l) / 1.8);
                for k in js::range_to(0., count) {
                    b.box_(Mat::BASE, end, l + 0.25 + (r - l - 0.5) * k / count, h + 0.55, 0.055, 1.1, 0.055, GREEN);
                }
            }
        }
    }
}
/// Emergency stairs in three flights between four round columns.
fn tower(b: &Batch, d: f64, x: f64, h: f64, s: f64) {
    let top = 10.9;
    for a in [-1., 1.] {
        for k in [-1., 1.] {
            b.pole(Mat::CEMENT, d + a * 3.6, x + k * 1.9, (h + top + 2.6) / 2., 0.29, top + 2.6 - h, 0xb7b4aa);
        }
    }
    let flights = 4.;
    let rise = (top - h) / flights;
    for k in js::range_to(0., flights - 1.) {
        let back = if k % 2. == 0. { 1. } else { -1. };
        let (from, to) = (d - s * back * 2.5, d + s * back * 2.5);
        let (low, high) = (h + rise * k, h + rise * (k + 1.));
        let u = x + back * 0.8;
        for i in js::range(0., 15.) {
            let t = (i + 0.5) / 15.;
            b.box_(Mat::CEMENT, mix(from, to, t), u, mix(low, high, t) - 0.02, 1.36, 0.17, 0.36, 0xaeaba2);
        }
        for q in [-0.7, 0.7] {
            b.rod(Mat::CEMENT, b.coord(from, u + q, low - 0.12), b.coord(to, u + q, high - 0.12), 0.3, 0xa7a49b, 0.1);
            for y in [0.5, 1.05] {
                b.rod(Mat::BASE, b.coord(from, u + q, low + y), b.coord(to, u + q, high + y), 0.045, GREEN, 0.);
            }
        }
        let landing = d + s * back * 3.1;
        b.box_(Mat::CEMENT, landing, x, high - 0.11, 3.5, 0.22, 1.3, 0xb2afa6);
        for y in [0.5, 1.05] {
            b.box_(Mat::BASE, landing + s * back * 0.62, x, high + y, 3.4, 0.05, 0.05, GREEN);
        }
    }
    // The blue barrel roof.
    let bend = |u: f64| top + 3.15 - 0.17 * u * u;
    for i in (-3..3).map(f64::from) {
        let (u, v) = (i * 0.85, (i + 1.) * 0.85);
        b.sweep(Mat::PAINT, d - 4.3, d + 4.3, &[P(x + u, bend(u)), P(x + v, bend(v))], 0x3f6fb5, 1., 4.);
    }
    for a in [-1., 1.] {
        b.box_(Mat::PAINT, d + a * 3.6, x, top + 2.45, 4.2, 0.2, 0.2, 0x35609f);
        b.box_(Mat::PAINT, d, x + a * 1.9, top + 2.45, 0.2, 0.2, 7.4, 0x35609f);
    }
}

pub fn gwangmyeong_station(b: &Batch, st: &Platform, _aprons: &[Apron], labels: &Signs, f: f64, _gap: f64, _bench: Bench) {
    // The hall is a place of the map: the same one for a train of either
    // direction. Distances run south, offsets west from road 5.
    let up = b.course.dir != 1.;
    let own = gwangmyeong_layout(st.d, b.course.dir);
    let line = |d: f64, x: f64| if up { (own.center + CENTRE - d, WIDTH - x) } else { (own.center - CENTRE + d, x) };
    let before = b.boxes.borrow().as_ref().map_or(0, Vec::len);
    let hall = Layout { center: CENTRE, tracks: PLACES, start: MOUTHS[0], end: MOUTHS[1] };
    let t = PLACES;
    let platforms =
        [[-13.65, -st.edge, f], [t[1] + 1.72, t[2] - 1.72, 0.57], [t[5] + 1.72, t[6] - 1.72, 0.57], [t[7] + st.edge, WIDTH + 13.65, f]];
    let numbers: [&[f64]; 4] = [&[5.], &[2., 4.], &[3., 1.], &[6.]];
    b.on_axis(axis, || {
        track_hall(b, &hall);
        for (i, &[l, r, h]) in platforms.iter().enumerate() {
            // The islands stop short of the headwalls.
            let cut = if numbers[i].len() == 2 { 2.5 } else { 0. };
            let part = Layout { start: hall.start + cut, end: hall.end - cut, ..hall };
            platform(b, &part, l, r, h, numbers[i], labels, up);
        }
        links(b, hall.center, &platforms, labels);
        atrium(b, &hall);
        open_ends(b, &hall, &platforms);
        headwall(b, 0);
        headwall(b, 1);
        terminal(b);
    });
    // The boxes are kept for whoever walks the platforms, by the line.
    for part in b.boxes.borrow_mut().iter_mut().flat_map(|list| &mut list[before..]) {
        (part.d, part.x) = line(part.d, part.x);
        if up {
            (part.rx, part.rz) = (-part.rx, -part.rz);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::catenary_parts::arm::Bracket;

    #[test]
    fn west_shuttle_stay_starts_beyond_the_fast_arm_and_dropper() {
        for dir in [1., -1.] {
            let tracks = gwangmyeong_layout(0., dir).tracks;
            let (q, a) = (tracks[6] - dir * 3.39, tracks[7]);
            let (bar, [sx, sy], _) = plain_arm(q, a, true);
            assert_eq!(sy, bar);
            assert!((a - sx) * dir > 1.3);
            for j in -7..=7 {
                let x = tracks[6] + dir * zigzag(f64::from(j));
                // The old stay went through the dropper and the rising tube.
                let old = |u: f64| 5.9 + (4.611 - 5.9) * (u - q) / (a - q);
                assert!(old(q + dir * 0.1) > WIRE - 0.17);
                assert!(old(x) > WIRE && old(x) < 6.19);
                // The whole new stay is on the shuttle side of both, including the clamps.
                assert!((sx - x) * dir - 0.026 - 0.044 > 1.3);
            }
        }
    }

    #[test]
    fn west_shuttle_bar_clears_the_upper_joint_and_keeps_both_ends_attached() {
        // Corner radius of the rectangular bar bounds every rotation of its section.
        let radius = 0.054_f64.hypot(0.095 / 2.);
        for dir in [1., -1.] {
            let tracks = gwangmyeong_layout(0., dir).tracks;
            let (q, a) = (tracks[6] - dir * 3.39, tracks[7]);
            let (bar, _, [cy, height]) = plain_arm(q, a, true);
            assert!(bar + radius < 3.25 + 6.94 / 2.);
            assert!(cy - height / 2. < 6.19 && cy + height / 2. > bar);
            for j in -7..=7 {
                let x = tracks[6] + dir * zigzag(f64::from(j));
                let p = Overhead { axis: x, x, y: WIRE, top: 6.19, feed: x, height: WIRE, return_x: x, return_y: WIRE, paired: false };
                let [_, high] = arm::mounting_heights(&p, q + dir * 0.1, 6.7, 0., Glaze::Ac, Bracket::HighSpeed).unwrap();
                assert!(bar - radius > high + Glaze::Ac.radius() + 0.020);
            }
            let east = (tracks[0] + tracks[1]) / 2.;
            assert_eq!(plain_arm(east, tracks[0], false), (6.48, [east, 5.9], [6.345, 0.32]));
        }
    }
}

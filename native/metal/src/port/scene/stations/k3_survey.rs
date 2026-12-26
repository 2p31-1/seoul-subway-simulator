//! Line 3 from Daehwa on, read station by station from the photographs named at
//! each piece: tile pictures of the ticket halls, the stained glass of Juyeop,
//! bent bands of Madu and Hwajeong, and the roofs of the exits in Ilsan. Places,
//! sizes and the order along a wall are estimates. Pictures are our own.
use super::exit_form::{PANE, Site, TINTED};
use super::hall_crown::{Crown, crown_oval};
use super::hall_fittings::print;
use super::line2_halls::Upper;
use super::line34_rest::Face;
use super::nine_ceiling::Room;

use super::wall_patterns::{FOOT, WallFace, paint_wall, wall_pattern};
use crate::canvas::{Pen, canvas_map, hex};
use crate::geom::{Vector3, v3};
use crate::js::{self, PI};
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::concourse::{Hall, MOUTH_WIDTH};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{GLOSS_PAVING, TILE_WIDTH, Wall, finish_materials, tile_shaft};
use crate::scene::station_plaques::text;
use crate::scene::subway_entrances::Entrance;
use std::sync::Arc;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code.starts_with("K3")
}
/// A flat piece seen from either side.
pub(super) fn sheet(b: &Batch, key: Mat, [p, q, r, s]: [Vector3; 4], color: u32, tile: f64) {
    b.quad(key, p, q, r, s, color, tile);
    b.quad(key, s, r, q, p, color, tile);
}

// ---- Bands that bend on a tiled wall ----

/// The lower edge of a band of tiles in metres along the wall, to the reader's
/// right, and above the floor. Slopes are at 45 degrees.
struct Bend {
    path: &'static [[f64; 2]],
    color: u32,
}
/// Depth of every band.
const DEEP: f64 = 0.2;
/// Height of a line of points at `u`, which rises along the line.
fn level(line: &[[f64; 2]], u: f64) -> f64 {
    let i = (1..line.len()).find(|&i| u <= line[i][0]).unwrap_or(line.len() - 1);
    let ([p, h], [q, k]) = (line[i - 1], line[i]);
    h + (k - h) * js::max(0., js::min(1., (u - p) / js::max(q - p, 1e-6)))
}
/// Upper edge of a band that is as deep on the slopes as on the level.
fn upper_edge(path: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let lean = |i: usize| js::atan2(path[i + 1][1] - path[i][1], path[i + 1][0] - path[i][0]);
    let last = path.len() - 1;
    (0..=last)
        .map(|i| {
            let (p, q) = (lean(i.max(1) - 1), lean(i.min(last - 1)));
            // The ends are cut upright.
            if i == 0 || i == last {
                return [path[i][0], path[i][1] + DEEP / js::cos(p)];
            }
            let (turn, half) = ((p + q) / 2., (q - p) / 2.);
            let out = DEEP / js::cos(half);
            [path[i][0] - js::sin(turn) * out, path[i][1] + js::cos(turn) * out]
        })
        .collect()
}
/// A wall for `ribbon`: `at` turns distance and height into the world and
/// `light` gives the brightness there. `foot` and `origin` keep the joints of
/// the tiles behind.
struct Ground<'a> {
    at: &'a dyn Fn(f64, f64) -> Vector3,
    light: &'a dyn Fn(f64, f64) -> f64,
    wall: Wall,
    foot: f64,
    origin: f64,
}
/// One band round `centre` on the stretch `run`. `way` is 1 where the reader's
/// right lies along the line. Heights count from `floor`.
fn ribbon(b: &Batch, g: &Ground, bend: &Bend, [centre, way, floor]: [f64; 3], run: [f64; 2]) {
    let upper = upper_edge(bend.path);
    let (first, last) = (bend.path[0][0], bend.path[bend.path.len() - 1][0]);
    let mut cuts: Vec<f64> = bend.path.iter().chain(&upper).map(|p| p[0]).collect();
    // Short pieces follow a wall that curves.
    cuts.extend(js::upto(first, last, 1.6));
    let ends = run.map(|d| (d - centre) * way);
    let (from, to) = (js::max(first, js::min(ends[0], ends[1])), js::min(last, js::max(ends[0], ends[1])));
    cuts.extend([from, to]);
    cuts.retain(|u| (from..=to).contains(u));
    cuts.sort_by(f64::total_cmp);
    let pitch = g.wall.pitch();
    let corner = |u: f64, h: f64| {
        let d = centre + u * way;
        ((g.at)(d, floor + h), [(floor + h - g.foot) / pitch, (d - g.origin) / pitch])
    };
    for pair in cuts.windows(2).filter(|p| p[1] - p[0] > 0.004) {
        let [u, v] = [pair[0], pair[1]];
        let tone = tint(bend.color, (g.light)(centre + (u + v) / 2. * way, floor + level(bend.path, u)));
        let face = [corner(u, level(bend.path, u)), corner(v, level(bend.path, v)), corner(v, level(&upper, v)), corner(u, level(&upper, u))];
        let [p, q, r, s] = face;
        b.quad_uv(g.wall.material(), [p, q, r, s], tone);
        b.quad_uv(g.wall.material(), [s, r, q, p], tone);
    }
}
/// Whether the right hand of somebody who faces a wall points along the line.
fn onward(b: &Batch, d: f64, x: f64, sign: f64) -> f64 {
    let o = b.coord(d, x, 0.);
    let (east, front) = (b.coord(d + 1., x, 0.) - o, b.coord(d, x + sign, 0.) - o);
    if v3(0., 1., 0.).cross(front).dot(east) > 0. { 1. } else { -1. }
}

const RUST: u32 = 0xa05c3e;
const ROSE: u32 = 0xc99c88;
/// Madu: beside every name board the brown band turns down in a paler tone, runs
/// low along the wall and climbs past its own height (33227, 47039, 42047, 5715,
/// 5716, 18750).
static MADU_WALL: [Bend; 5] = [
    Bend { path: &[[1.2, 1.6], [4., 1.6]], color: RUST },
    Bend { path: &[[1.2, 1.4], [1.6, 1.]], color: ROSE },
    Bend { path: &[[1.6, 1.], [3.4, 1.]], color: RUST },
    Bend { path: &[[3.4, 1.], [4.4, 2.]], color: ROSE },
    Bend { path: &[[4.4, 2.], [6.2, 2.]], color: RUST },
];
/// Called for every stretch of a platform wall, after the plain tiles and before
/// the layers of wall-patterns.json.
pub fn platform(b: &Batch, id: &str, face: &Face, boards: &[f64]) {
    if !ours(b) || id != "312" {
        return;
    }
    finish_materials(&b.kit);
    let &Face { a, z, x, sign, floor, centre, light, shade, .. } = face;
    let fall = |h: f64| {
        let i = (1..shade.len()).find(|&i| h <= shade[i].0).unwrap_or(shade.len() - 1);
        let ((p, k), (q, l)) = (shade[i - 1], shade[i]);
        k + (l - k) * js::max(0., js::min(1., (h - p) / (q - p)))
    };
    let wall = Wall::Square;
    let ground = Ground {
        at: &|d, h| b.coord(d, x + sign * 0.009, h),
        light: &|d, h| light(d, x, h) * fall(h),
        wall,
        foot: FOOT,
        origin: js::round(centre / wall.pitch()) * wall.pitch(),
    };
    let way = onward(b, centre, x, sign);
    // The bands lie on whole courses.
    let base = FOOT + js::round((floor - FOOT) / DEEP) * DEEP;
    for &d in boards {
        for bend in &MADU_WALL {
            ribbon(b, &ground, bend, [js::round(d / 0.2) * 0.2, way, base], [a, z]);
        }
    }
}

/// Madu: two brown bands and a dark green one below them. One of the brown ones
/// climbs and comes back, the green one dips to the floor (36376, 36378, 36382,
/// 31105, 31106).
static MADU_HALL: [Bend; 3] = [
    Bend { path: &[[-7., 1.6], [1., 1.6], [1.6, 2.2], [4.4, 2.2], [5., 1.6], [7., 1.6]], color: RUST },
    Bend { path: &[[-5.6, 1.2], [3.4, 1.2]], color: RUST },
    Bend { path: &[[-7., 0.8], [2.6, 0.8], [3.2, 0.2], [5.4, 0.2], [6., 0.8], [7., 0.8]], color: 0x2f4d49 },
];
/// Hwajeong: an orange band climbs under a green one (53731, 31096, 36347, 36356,
/// 36343, 31094).
static HWAJEONG_HALL: [Bend; 2] = [
    Bend { path: &[[-8., 0.6], [-2., 0.6], [-0.8, 1.8], [4., 1.8], [5.2, 0.6], [8., 0.6]], color: 0xd08a35 },
    Bend { path: &[[-8., 1.4], [-3.2, 1.4], [-2.4, 2.2], [4.8, 2.2], [5.6, 1.4], [8., 1.4]], color: 0x5aa58c },
];
/// Rows of the walls of halls in `hall-patterns.json`.
const ROWS: &str = "K3 hall";
/// Pictures on the free lengths of both side walls: `runs` holds those of the
/// left and of the right wall.
pub fn walls(b: &Batch, id: &str, hall: &Hall, top: f64, facing: Wall, runs: &[Vec<[f64; 2]>; 2]) {
    if !ours(b) {
        return;
    }
    let &Hall { y, gate, left, right, .. } = hall;
    let shade = [(y, 0.82), (y + 1.2, 1.), (top, 0.92)];
    let bends: (&[Bend], f64) = match id {
        "312" => (&MADU_HALL[..], 14.),
        "315" => (&HWAJEONG_HALL[..], 16.),
        _ => (&[], 1.),
    };
    if !bends.0.is_empty() {
        finish_materials(&b.kit);
    }
    for (i, (x, sign)) in [(left, 1.), (right, -1.)].into_iter().enumerate() {
        for &[a, z] in runs[i].iter().filter(|[a, z]| z - a > 0.3) {
            if id == "309" {
                weave(b, [a, z], x + sign * 0.006, [y, top]);
                continue;
            }
            if super::k3_centre::wall(b, id, [a, z], [x, sign], [y, top]) {
                continue;
            }
            if let Some(pattern) = wall_pattern(ROWS, id, 0.) {
                let half = js::max(js::abs(gate - a), js::abs(z - gate));
                let face = WallFace { a, z, x, sign, floor: y, foot: y, top, centre: gate, half, dir: 1., wall: facing, light: &|_| 1., shade: &shade };
                paint_wall(b, pattern, face);
            }
            let ground = Ground { at: &|d, h| b.coord(d, x + sign * 0.007, h), light: &|_, _| 0.98, wall: facing, foot: y, origin: 0. };
            let (list, every) = bends;
            let way = onward(b, gate, x, sign);
            for n in js::range_to(js::floor((a - gate) / every) - 1., js::ceil((z - gate) / every) + 1.) {
                for bend in list {
                    ribbon(b, &ground, bend, [js::round(gate / 0.2) * 0.2 + n * every, way, y], [a, z]);
                }
            }
        }
    }
    if id == "309" {
        far_weave(b, hall, top);
    }
}

// ---- Daehwa ----

/// Side of the picture of tiles, eight blocks of 0.3 m.
const WEAVE: f64 = 2.4;
/// Daehwa: long yellow tiles in pairs that lie and stand in turn, with brick red
/// ones thrown in (39424, 39413, 39414, 39418, 39420, 39425).
fn weave_tiles(b: &Batch) -> Mat {
    let name = "Daehwa woven tiles";
    let key = mat(name);
    if !b.kit.has(key) {
        let map = canvas_map(1024., 1024., |p, w, _| woven(p, w)).repeating();
        b.kit.set(name, Material { map: Some(Arc::new(map)), roughness: 0.31, metalness: 0.02, ..Material::standard() });
    }
    key
}
fn woven(p: &Pen, w: f64) {
    let rng = random(309.);
    p.set_fill_style(hex(0x4a4740));
    p.fill_rect(0., 0., w, w);
    let side = w / 8.;
    let gap = 2.2;
    for i in js::range(0., 8.) {
        for j in js::range(0., 8.) {
            for k in [0., 1.] {
                let (chance, tone) = (rng.next(), rng.next());
                let color = if chance < 0.09 { 0xb8775c } else { [0xe0d291, 0xdccd8b, 0xe5d89b, 0xd9ca86][(tone * 3.99) as usize] };
                p.set_fill_style(hex(color));
                let (u, v) = (i * side, j * side);
                let (thin, long) = (side / 2. - gap * 2., side - gap * 2.);
                if (i + j) % 2. == 0. {
                    p.fill_rect(u + k * side / 2. + gap, v + gap, thin, long);
                } else {
                    p.fill_rect(u + gap, v + k * side / 2. + gap, long, thin);
                }
            }
        }
    }
}
fn weave(b: &Batch, [a, z]: [f64; 2], x: f64, [y, top]: [f64; 2]) {
    let line = [P3(x, y, 0.82), P(x, y + 1.2), P3(x, top, 0.92)];
    b.sweep(weave_tiles(b), a, z, &line, WHITE, WEAVE, 3.2);
}
/// The same on the wall between the ways out.
fn far_weave(b: &Batch, hall: &Hall, top: f64) {
    let &Hall { y, z, left, right, mouths: [m, n], .. } = hall;
    let key = weave_tiles(b);
    let d = z - 0.006;
    let half = MOUTH_WIDTH / 2.;
    let (m, n) = (js::min(m, n), js::max(m, n));
    let head = y + 2.48;
    let parts = [
        ([left, m - half], [y + 0.13, top]),
        ([m + half, n - half], [y + 0.13, top]),
        ([n + half, right], [y + 0.13, top]),
        ([m - half, m + half], [head, top]),
        ([n - half, n + half], [head, top]),
    ];
    for ([l, r], [low, high]) in parts.into_iter().filter(|p| p.0[1] - p.0[0] > 0.02) {
        let at = |x: f64, h: f64| (b.coord(d, x, h), [(h - y) / WEAVE, (x - left) / WEAVE]);
        let tone = tint(0xffffff, 0.94);
        b.quad_uv(key, [at(l, low), at(r, low), at(r, high), at(l, high)], tone);
        b.quad_uv(key, [at(l, high), at(r, high), at(r, low), at(l, low)], tone);
    }
}

// ---- Columns ----

/// The dress of a column of a hall, `[d, x, y]` at its foot. `half` is its radius,
/// or that of concourse.rs from which it takes the side of a square one.
pub fn shaft(b: &Batch, id: &str, at: [f64; 3], half: f64, h: f64) {
    if !ours(b) {
        return;
    }
    match id {
        "309" => winding(b, at, half, h),
        // Baekseok has the flutes of `Clad::Rib` instead.
        "311" => fluted(b, at, half, h),
        "314" => stepped_foot(b, at, half * 0.8),
        _ => super::k3_north::shaft(b, id, at, half),
    }
}
/// Daehwa: brick red tiles climb round the yellow shaft in steps (30277, 32462,
/// 32463, 33863, 35241, 39412, 39416, 39419, 39423).
fn winding(b: &Batch, [d, x, y]: [f64; 3], r: f64, h: f64) {
    const RISE: f64 = 0.2;
    let around = js::round(2. * PI * r / TILE_WIDTH);
    let rows = js::floor((h - 0.1) / RISE);
    let o = r + 0.006;
    let p = |t: f64, k: f64| b.coord(d + js::cos(t) * o, x + js::sin(t) * o, y + k);
    for i in js::range(0., around) {
        // Two tiles to a step. The band starts again at the foot.
        let row = js::floor(i / 2.) % rows;
        let gap = 0.004;
        let turn = |k: f64| k * 2. * PI / around;
        let (s, t) = (turn(i) + gap / o, turn(i + 1.) - gap / o);
        let (low, high) = (js::max(0.15, row * RISE + gap), (row + 1.) * RISE - gap);
        sheet(b, Mat::BASE, [p(s, low), p(t, low), p(t, high), p(s, high)], 0xb8775c, 1.);
    }
}
/// Jeongbalsan: sheets with fine upright grooves over a black foot
/// (24404, 24407, 31109, 36391, 36399).
fn fluted(b: &Batch, [d, x, y]: [f64; 3], r: f64, h: f64) {
    b.pole(Mat::BASE, d, x, y + 0.075, r + 0.016, 0.15, 0x2a2829);
    for i in js::range(0., 24.) {
        let t = PI * i / 12.;
        b.box_(Mat::PAINT, d + js::cos(t) * r, x + js::sin(t) * r, y + (h + 0.07) / 2., 0.01, h - 0.23, 0.01, 0xa4a8ab);
    }
}
const TAUPE: u32 = 0x857c74;
/// Whether brown tiles take the place of the painted foot of walls and columns.
pub fn tiled_foot(b: &Batch, id: &str) -> bool {
    ours(b) && id == "314"
}
/// Daegok: the pale tiles of the square columns stand on brown ones with an
/// uneven edge (31381, 42313, 42314, 53922, 53923).
fn stepped_foot(b: &Batch, [d, x, y]: [f64; 3], half: f64) {
    let side = half * 2. + 0.014;
    b.box_(Mat::BASE, d, x, y + 0.345, side, 0.41, side, TAUPE);
    let wide = side / 4.;
    // Rows of two tiles in one or both of the next courses.
    for face in 0..4 {
        for i in 0..4 {
            let tall = [0.2, 0., 0.4, 0.2, 0., 0.2, 0., 0.4, 0.][(face * 4 + i) % 9];
            if tall == 0. {
                continue;
            }
            let u = (i as f64 + 0.5) * wide - side / 2.;
            let s = if face % 2 == 0 { side / 2. } else { -side / 2. };
            let (h, w) = (y + 0.55 + tall / 2., wide - 0.006);
            if face < 2 {
                b.box_(Mat::BASE, d + s, x + u, h, w, tall, 0.012, TAUPE);
            } else {
                b.box_(Mat::BASE, d + u, x + s, h, 0.012, tall, w, TAUPE);
            }
        }
    }
}

// ---- Halls ----

pub fn hall(b: &Batch, id: &str, upper: &Upper, room: &Room) {
    if !ours(b) || upper.hall.windows.is_some() || upper.hall.doors && id != "316" {
        return;
    }
    match id {
        "310" => {
            stained_glass(b, upper, room);
            hills(b, upper);
        }
        "316" => pine(b, upper),
        _ => super::k3_north::hall(b, id, upper, room),
    }
}
/// Juyeop: a round recess with a black rim and coloured glass, a tiled column
/// below its middle and dark rings in the floor (24085, 29334, 42355, 42362).
/// It fills the well that concourse.rs leaves open.
fn stained_glass(b: &Batch, upper: &Upper, room: &Room) {
    const PARTS: usize = 48;
    let o = crown_oval(Crown::Well, room.gate, room.z, room.left, room.right);
    if o.rd < 2. || o.rx < 2. {
        return;
    }
    let (y, top) = (room.y, room.top);
    let turn = |i: usize| PI * 2. * i as f64 / PARTS as f64;
    let p = |i: usize, k: f64, h: f64| b.coord(o.d - js::cos(turn(i)) * o.rd * k, o.x + js::sin(turn(i)) * o.rx * k, h);
    let black = 0x232427;
    let glass = print(b, "Juyeop stained glass", 1024., 1024., 1.05, |g| leaded(g, 1024.));
    let uv = |i: usize| [0.5 - js::cos(turn(i)) * 0.5, 0.5 + js::sin(turn(i)) * 0.5];
    let high = top + 0.3;
    let middle = (b.coord(o.d, o.x, high), [0.5, 0.5]);
    for i in 0..PARTS {
        let (q, r) = ((p(i, 0.995, high), uv(i)), (p(i + 1, 0.995, high), uv(i + 1)));
        b.quad_uv(glass, [middle, q, r, middle], WHITE);
        // The rim hangs a little below the ceiling.
        for k in [0.985, 1.045] {
            sheet(b, Mat::BASE, [p(i, k, top - 0.2), p(i + 1, k, top - 0.2), p(i + 1, k, top + 0.01), p(i, k, top + 0.01)], black, 1.);
        }
        sheet(b, Mat::BASE, [p(i, 0.985, top - 0.2), p(i + 1, 0.985, top - 0.2), p(i + 1, 1.045, top - 0.2), p(i, 1.045, top - 0.2)], black, 1.);
        for [k, l] in [[1., 0.92], [0.66, 0.58]] {
            let h = y + 0.006;
            b.quad(GLOSS_PAVING, p(i, k, h), p(i, l, h), p(i + 1, l, h), p(i + 1, k, h), 0x4f4b48, 1.6);
        }
    }
    let r = upper.posts.first().map_or(0.6, |post| post[2]);
    if js::abs(o.x - room.lane) < r + 0.4 {
        return;
    }
    let h = high - y;
    finish_materials(&b.kit);
    b.place(&tile_shaft(r, h, true, TILE_WIDTH), mat("post-tile"), o.d, o.x, y + h / 2., r * 2., h, r * 2., 0xa9cfe0);
    b.pole(Mat::BASE, o.d, o.x, y + 0.07, r + 0.012, 0.14, 0x2a2829);
    for at in JUYEOP_HOOPS {
        b.pole(Mat::PAINT, o.d, o.x, y + at, r + 0.007, 0.2, 0xa8663f);
    }
    b.pole(Mat::BASE, o.d, o.x, top + 0.13, r + 0.16, 0.34, black);
}
/// The bands of the other columns, see `paint` in concourse.rs.
const JUYEOP_HOOPS: [f64; 2] = [0.4, 2.6];
/// Rays, diamonds and arcs of coloured panes between black leads.
fn leaded(g: &Pen, w: f64) {
    const RAYS: usize = 16;
    let at = |t: f64, k: f64| {
        let a = PI * 2. * t / RAYS as f64;
        (w / 2. + js::cos(a) * k * w / 2., w / 2. + js::sin(a) * k * w / 2.)
    };
    let pane = |points: &[(f64, f64)], color: u32| {
        g.begin_path();
        for (i, &(t, k)) in points.iter().enumerate() {
            let (x, y) = at(t, k);
            if i == 0 { g.move_to(x, y) } else { g.line_to(x, y) }
        }
        let (x, y) = at(points[0].0, points[0].1);
        g.line_to(x, y);
        g.set_fill_style(hex(color));
        g.fill();
        g.set_stroke_style(hex(0x1b1d1c));
        g.set_line_width(5.);
        g.stroke();
    };
    g.set_fill_style(hex(0x1b1d1c));
    g.fill_rect(0., 0., w, w);
    const GREEN: [u32; 3] = [0x2f8f5b, 0x4fae72, 0x1f6f4c];
    const PALE: [u32; 3] = [0xe9efe2, 0xd6e6d4, 0xf3efd9];
    for i in 0..RAYS {
        let t = i as f64;
        // Out to the rim: pale panes, a green arc and a row of darker ones.
        pane(&[(t, 0.98), (t + 0.5, 1.), (t + 0.5, 0.84), (t, 0.82)], GREEN[i % 3]);
        pane(&[(t + 0.5, 1.), (t + 1., 0.98), (t + 1., 0.82), (t + 0.5, 0.84)], GREEN[(i + 1) % 3]);
        pane(&[(t, 0.82), (t + 0.5, 0.84), (t + 0.5, 0.6)], PALE[i % 3]);
        pane(&[(t + 0.5, 0.84), (t + 1., 0.82), (t + 0.5, 0.6)], PALE[(i + 1) % 3]);
        pane(&[(t - 0.5, 0.6), (t, 0.82), (t + 0.5, 0.6), (t, 0.42)], if i % 2 == 0 { 0xb52c2c } else { 0x3f9a63 });
        pane(&[(t, 0.42), (t + 0.5, 0.6), (t + 1., 0.42), (t + 0.5, 0.24)], PALE[(i + 2) % 3]);
        pane(&[(t - 0.5, 0.24), (t, 0.42), (t + 0.5, 0.24), (t, 0.)], GREEN[(i + 2) % 3]);
    }
}
/// Juyeop: hills in small squares, white, grey and black, on the walls beside the
/// stairs (31114, 36409). It hangs behind them, where the walls are free.
fn hills(b: &Batch, upper: &Upper) {
    let &Hall { a, y, left, right, well, .. } = upper.hall;
    for (side, wall, s) in [(0, left, 1.), (1, right, -1.)] {
        for i in 0..2 {
            let d = a + 1.3 + f64::from(i) * 1.7;
            if d + 0.6 > well[0] || !(upper.bare)(d, 0.6, side) {
                continue;
            }
            let key = print(b, &format!("Juyeop hills {i}"), 360., 280., 0.92, |p| hill_tiles(p, i));
            b.face(key, d, wall + s * 0.012, y + 1.5, 1.08, 0.84, s * HALF, WHITE, 0.);
        }
    }
}
fn hill_tiles(p: &Pen, turn: i32) {
    const COLUMNS: usize = 18;
    const ROWS: usize = 14;
    // Heights of the black and of the white hill, in tiles.
    const LOW: [usize; 9] = [3, 4, 5, 6, 6, 5, 4, 3, 3];
    const HIGH: [usize; 9] = [7, 7, 8, 9, 10, 10, 9, 8, 7];
    let rng = random(310. + f64::from(turn));
    p.set_fill_style(hex(0x77746d));
    p.fill_rect(0., 0., 360., 280.);
    for i in 0..COLUMNS {
        for j in 0..ROWS {
            let (k, l) = ((i + turn as usize * 4) % 9, (i + 5) % 9);
            let color = match j {
                0 => 0xb9b3a6,
                _ if j < LOW[k] => 0x45484a,
                _ if j < HIGH[l] => 0xe6e4dc,
                _ => 0xb7b1a3,
            };
            p.set_fill_style(hex(color));
            p.set_global_alpha(0.9 + rng.next() * 0.1);
            p.fill_rect(i as f64 * 20. + 1., 280. - (j + 1) as f64 * 20. + 1., 18., 18.);
        }
    }
    p.set_global_alpha(1.);
}
/// Wondang: a dark picture on tiles with a red trunk over yellow ground (31089,
/// 31090). The drawing is our own. Past the map on the left wall.
fn pine(b: &Batch, upper: &Upper) {
    let (y, wall) = (upper.hall.y, upper.hall.left);
    let half = 1.7;
    let d = upper.hall.gate + 13.6;
    if d + half > upper.hall.z - 0.4 || !(upper.bare)(d, half, 0) {
        return;
    }
    let key = print(b, "Wondang picture", 680., 360., 0.85, |p| {
        p.set_fill_style(hex(0x1f4a55));
        p.fill_rect(0., 0., 680., 360.);
        for (i, color) in [0x2f6a6e, 0x27596a, 0x3b7a68].into_iter().enumerate() {
            p.set_fill_style(hex(color));
            p.begin_path();
            p.arc(120. + i as f64 * 210., 330., 150., PI, PI * 2.);
            p.fill();
        }
        p.set_fill_style(hex(0xd8b23c));
        p.fill_rect(0., 300., 680., 60.);
        p.set_stroke_style(hex(0xa8372c));
        for (wide, line) in [(30., [[440., 310.], [420., 220.], [470., 140.], [450., 40.]]), (14., [[424., 226.], [370., 180.], [330., 170.], [300., 130.]])] {
            p.set_line_width(wide);
            p.begin_path();
            for (i, [x, y]) in line.into_iter().enumerate() {
                if i == 0 { p.move_to(x, y) } else { p.line_to(x, y) }
            }
            p.stroke();
        }
        p.set_fill_style(hex(0x2f5a3a));
        for [x, y, r] in [[450., 46., 46.], [520., 84., 38.], [300., 118., 42.], [366., 78., 34.]] {
            p.begin_path();
            p.arc(x, y, r, 0., PI * 2.);
            p.fill();
        }
        // Joints of tiles of 0.2 m.
        p.set_fill_style(hex(0x16282d));
        for i in js::range(1., 17.) {
            p.fill_rect(i * 40. - 1., 0., 2., 360.);
        }
        for i in js::range(1., 9.) {
            p.fill_rect(0., i * 40. - 1., 680., 2.);
        }
    });
    b.face(key, d, wall + 0.014, y + 1.45, half * 2., 1.8, HALF, WHITE, 0.);
}

// ---- Exits in Ilsan ----

#[derive(Clone, Copy, PartialEq)]
enum Roof {
    Juyeop,
    Madu,
    Gable,
    Daegok,
    Crown,
}
/// The arch of Juyeop is bright in daylight and looks dark against the sky (2029,
/// 23339, 29333).
const JUYEOP_METAL: u32 = 0x9ba1a8;
fn roof_of(e: &Entrance) -> Option<Roof> {
    if WEB_LOOK {
        return None;
    }
    Some(match (e.station, e.exit) {
        // 2029, 42345, 5790, 5789, 42340, 42339, 42348, 42343.
        ("주엽", _) => Roof::Juyeop,
        // 4392, 5709, 5710, 5711, 42018, 42022, 42025, 42027. The seventh has a flat
        // one (42020).
        ("마두", exit) if exit != "7" => Roof::Madu,
        // 42386, 42393, 47064.
        ("정발산", "2" | "3") => Roof::Gable,
        // 29531, 42315, 44181, 44187.
        ("대곡", _) => Roof::Daegok,
        // 29324, 30276.
        ("백석", "5") | ("대화", "4") => Roof::Crown,
        _ => return None,
    })
}
/// Whether an exit has a roof of this file. It brings its own posts and panes.
pub fn own_roof(e: &Entrance) -> bool {
    roof_of(e).is_some() || super::k3_north::own_roof(e)
}
pub fn roof(b: &Batch, e: &Entrance, s: &Site) {
    let Some(kind) = roof_of(e) else {
        return super::k3_north::roof(b, e, s);
    };
    let (w, front, back) = (e.width, -e.length / 2., e.length / 2.);
    let edge = w / 2. - 0.13;
    match kind {
        Roof::Juyeop => {
            // Green panes, with orange and olive ones among them.
            let pane = |i: usize, j: usize| -> u32 {
                match (i * 5 + j * 3) % 11 {
                    0 => 0xd98a34,
                    4 => 0x8aa04a,
                    7 => 0x55b58c,
                    _ => 0x2b8463,
                }
            };
            let vault = Vault { spring: 1.95, r: edge, rise: 1.08, bays: 6, rib: 0x4a4b4c, key: TINTED };
            vault.draw(b, s, [front, back], &pane);
            for side in [-1., 1.] {
                (s.block)(TINTED, side * edge, 1.51, 0., 0.03, 0.86, e.length - 0.2, 0x2b7a62);
                (s.block)(Mat::BASE, side * (w / 2. - 0.09), 0.97, front + 0.12, 0.26, 1.94, 0.34, 0x8f8a82);
                (s.block)(Mat::BASE, side * (w / 2. + 0.02), 1.98, front + 0.05, 0.36, 0.14, 0.9, JUYEOP_METAL);
            }
            let ring = Ring { inner: [w / 2. - 0.24, 1.08], outer: [w / 2. + 0.12, 1.46], spring: 1.95, leg: 1.95 };
            ring.draw(b, s, [front - 0.4, front + 0.5], JUYEOP_METAL);
            medal(b, e, s, [3.23, front - 0.4]);
        }
        Roof::Madu => {
            let vault = Vault { spring: 1.5, r: edge, rise: 1.36, bays: 12, rib: 0x35383a, key: TINTED };
            vault.draw(b, s, [front, back], &|_, _| 0x8dc3bb);
            for side in [-1., 1.] {
                (s.block)(TINTED, side * edge, 1.28, 0., 0.03, 0.44, e.length - 0.2, 0x8dc3bb);
            }
            let ring = Ring { inner: [w / 2. - 0.2, 1.38], outer: [w / 2. + 0.2, 1.8], spring: 1.5, leg: 0. };
            ring.draw(b, s, [front - 0.3, front + 0.35], 0x2c2b2e);
            medal(b, e, s, [3.09, front - 0.3]);
        }
        Roof::Daegok => {
            let vault = Vault { spring: 1.07, r: edge, rise: 1.5, bays: 7, rib: 0x39404a, key: TINTED };
            vault.draw(b, s, [front, back], &|_, _| 0xc98a45);
            let ring = Ring { inner: [edge - 0.05, 1.45], outer: [edge + 0.12, 1.62], spring: 1.07, leg: 1.07 };
            ring.draw(b, s, [front - 0.06, front + 0.12], 0x343b45);
            ring.draw(b, s, [back - 0.12, back + 0.03], 0x343b45);
            brick_foot(b, s, w, [front, back]);
        }
        Roof::Gable => gable(b, e, s),
        Roof::Crown => crown(b, e, s),
    }
}
/// A barrel of panes over the stairs with a fan of glass at the far end.
struct Vault {
    spring: f64,
    r: f64,
    rise: f64,
    bays: usize,
    rib: u32,
    key: Mat,
}
impl Vault {
    fn draw(&self, b: &Batch, s: &Site, [front, back]: [f64; 2], pane: &dyn Fn(usize, usize) -> u32) {
        const N: usize = 12;
        let &Vault { spring, r, rise, bays, rib, key } = self;
        let at = |i: usize, k: f64, v: f64| {
            let t = PI * i as f64 / N as f64;
            (s.point)(-r * k * js::cos(t), spring + rise * k * js::sin(t), v)
        };
        let step = (back - front) / bays as f64;
        for i in 0..N {
            for j in 0..bays {
                let (v, q) = (front + step * j as f64, front + step * (j + 1) as f64);
                b.quad(key, at(i, 1., v), at(i, 1., q), at(i + 1, 1., q), at(i + 1, 1., v), pane(i, j), 1.);
            }
            for j in 0..=bays {
                let v = js::max(front + 0.05, js::min(back - 0.05, front + step * j as f64));
                b.rod(Mat::STEEL, at(i, 1., v), at(i + 1, 1., v), 0.035, rib, 0.);
            }
            let v = back - 0.06;
            b.quad(key, at(i, 0., v), at(i, 1., v), at(i + 1, 1., v), at(i, 0., v), pane(i, bays), 1.);
            b.rod(Mat::STEEL, at(i, 0.5, v), at(i + 1, 0.5, v), 0.025, rib, 0.);
        }
        for i in [2, 4, 6, 8, 10] {
            b.rod(Mat::STEEL, at(i, 1., front), at(i, 1., back), 0.025, rib, 0.);
            b.rod(Mat::STEEL, at(i, 0.5, back - 0.06), at(i, 1., back - 0.06), 0.025, rib, 0.);
        }
    }
}
/// A thick arch before the mouth. `inner` and `outer` are half its width and its
/// rise over `spring`, `leg` is the height its legs start at.
struct Ring {
    inner: [f64; 2],
    outer: [f64; 2],
    spring: f64,
    leg: f64,
}
impl Ring {
    fn draw(&self, b: &Batch, s: &Site, [front, back]: [f64; 2], color: u32) {
        const N: usize = 20;
        let edge = |[half, rise]: [f64; 2]| -> Vec<[f64; 2]> {
            let bend = (0..=N).map(|i| {
                let t = PI * i as f64 / N as f64;
                [-half * js::cos(t), self.spring + rise * js::sin(t)]
            });
            let legs = self.leg < self.spring - 0.01;
            let foot = |u: f64| legs.then_some([u, self.leg]);
            foot(-half).into_iter().chain(bend).chain(foot(half)).collect()
        };
        let (inner, outer) = (edge(self.inner), edge(self.outer));
        let at = |[u, h]: [f64; 2], v: f64| (s.point)(u, h, v);
        for i in 0..inner.len() - 1 {
            let (p, q, r, t) = (inner[i], inner[i + 1], outer[i + 1], outer[i]);
            for v in [front, back] {
                sheet(b, Mat::BASE, [at(p, v), at(q, v), at(r, v), at(t, v)], color, 1.);
            }
            for (m, n) in [(p, q), (t, r)] {
                sheet(b, Mat::BASE, [at(m, front), at(n, front), at(n, back), at(m, back)], color, 1.);
            }
        }
    }
}
/// The number of the exit on a round plate, at a height and a distance.
fn medal(b: &Batch, e: &Entrance, s: &Site, [h, v]: [f64; 2]) {
    let cream = 0xeeece2;
    let p = |i: usize, r: f64| {
        let t = PI * i as f64 / 10.;
        (s.point)(js::cos(t) * r, h + js::sin(t) * r, v - 0.02)
    };
    for i in 0..20 {
        sheet(b, Mat::BASE, [p(i, 0.), p(i, 0.2), p(i + 1, 0.2), p(i, 0.)], cream, 1.);
    }
    let key = print(b, &format!("Ilsan exit number {}", e.exit), 96., 96., 0.92, |g| {
        g.set_fill_style(hex(cream));
        g.fill_rect(0., 0., 96., 96.);
        text(g, e.exit, 48., 50., 74., 90., hex(0x2c2c2e), 700, false);
    });
    (s.block)(key, 0., h, v - 0.028, 0.25, 0.25, 0.008, 0xffffff);
}
/// Baekseok 5 and Daehwa 4: posts on a stone wall carry a straight lintel all
/// round, and a half barrel of glass lies on it with a fan at both ends (29324,
/// 30276).
fn crown(b: &Batch, e: &Entrance, s: &Site) {
    const N: usize = 12;
    let (w, front, back) = (e.width, -e.length / 2., e.length / 2.);
    let metal = if e.station == "백석" { 0x8a8278 } else { 0x5f6161 };
    let edge = w / 2. - 0.13;
    let (r, spring, rise) = (w / 2. - 0.08, 2.84, 1.1);
    let at = |i: usize, k: f64, v: f64| {
        let t = PI * i as f64 / N as f64;
        (s.point)(-r * k * js::cos(t), spring + rise * k * js::sin(t), v)
    };
    let bays = 8;
    let step = (back - front) / f64::from(bays);
    let pane = 0x9fb5ae;
    for i in 0..N {
        sheet(b, TINTED, [at(i, 1., front), at(i, 1., back), at(i + 1, 1., back), at(i + 1, 1., front)], pane, 1.);
        for j in 1..bays {
            let v = front + step * f64::from(j);
            b.rod(Mat::STEEL, at(i, 1., v), at(i + 1, 1., v), 0.035, metal, 0.);
        }
        for v in [front + 0.02, back - 0.06] {
            sheet(b, TINTED, [at(i, 0., v), at(i, 1., v), at(i + 1, 1., v), at(i, 0., v)], pane, 1.);
            b.rod(Mat::STEEL, at(i, 0.5, v), at(i + 1, 0.5, v), 0.025, metal, 0.);
        }
    }
    for i in [2, 4, 6, 8, 10] {
        b.rod(Mat::STEEL, at(i, 1., front), at(i, 1., back), 0.025, metal, 0.);
        for v in [front + 0.02, back - 0.06] {
            b.rod(Mat::STEEL, at(i, 0., v), at(i, 1., v), 0.025, metal, 0.);
        }
    }
    let ring = Ring { inner: [r - 0.08, rise - 0.08], outer: [r + 0.1, rise + 0.12], spring, leg: spring };
    ring.draw(b, s, [front - 0.2, front + 0.14], metal);
    ring.draw(b, s, [back - 0.14, back + 0.02], metal);
    // The lintel, the posts under it and the panes between them.
    for v in [front - 0.03, back - 0.11] {
        (s.block)(Mat::BASE, 0., 2.71, v, w + 0.04, 0.26, 0.34, metal);
    }
    for side in [-1., 1.] {
        (s.block)(Mat::BASE, side * edge, 2.71, 0., 0.3, 0.26, e.length - 0.1, metal);
        (s.block)(Mat::GLASS, side * edge, 1.83, 0., 0.03, 1.5, e.length - 0.3, PANE);
        (s.block)(Mat::LAMP, side * (edge - 0.2), 2.6, 0., 0.08, 0.05, e.length * 0.6, 0xf3f4e6);
        for j in 0..=5 {
            let v = front + 0.1 + (e.length - 0.2) * f64::from(j) / 5.;
            (s.block)(Mat::BASE, side * edge, 1.82, v, 0.17, 1.52, 0.17, metal);
        }
    }
    medal(b, e, s, [2.88, front - 0.2]);
}
/// Daegok: the glass stands on a wall of red brick under a pale coping (42315,
/// 29531).
fn brick_foot(b: &Batch, s: &Site, w: f64, [front, back]: [f64; 2]) {
    finish_materials(&b.kit);
    let brick = Wall::Brick;
    let (key, pitch) = (brick.material(), brick.pitch());
    let (u, high) = (w / 2. + 0.012, 0.93);
    let at = |u: f64, h: f64, v: f64| (s.point)(u, h, v);
    // Courses run along the wall: the picture counts them across its first axis.
    for side in [-u, u] {
        sheet(b, key, [at(side, -0.1, front), at(side, high, front), at(side, high, back), at(side, -0.1, back)], 0xa4603f, pitch);
        (s.block)(Mat::BASE, side - side.signum() * 0.1, high + 0.05, 0., 0.26, 0.1, back - front + 0.04, 0xb9b4a8);
    }
    let v = back + 0.012;
    sheet(b, key, [at(-u, -0.1, v), at(-u, high, v), at(u, high, v), at(u, -0.1, v)], 0xa4603f, pitch);
    (s.block)(Mat::BASE, 0., high + 0.05, back - 0.09, w + 0.05, 0.1, 0.26, 0xb9b4a8);
}
/// Jeongbalsan: a steep gable of pale green glass on grey steel, open below its
/// eaves (42386, 42393).
fn gable(b: &Batch, e: &Entrance, s: &Site) {
    let (w, front, back) = (e.width, -e.length / 2., e.length / 2.);
    let edge = w / 2. - 0.13;
    let steel = 0x858b8a;
    let [left, right, ahead, _] = e.apron;
    // Eaves stay over the paving of the exit.
    let out = edge + 0.13 + js::max(0., js::min(0.3, js::min(left, right)));
    let tip = front - js::max(0., js::min(0.7, ahead - 0.3));
    let (low, ridge) = (2.25, 3.95);
    let at = |u: f64, v: f64| (s.point)(u, ridge - (ridge - low) * js::abs(u) / out, v);
    let bays = 6;
    let step = (back - tip) / f64::from(bays);
    for side in [-1., 1.] {
        for j in 0..bays {
            let (v, q) = (tip + step * f64::from(j), tip + step * f64::from(j + 1));
            sheet(b, TINTED, [at(side * out, v), at(0., v), at(0., q), at(side * out, q)], 0xb4d2c4, 1.);
        }
        for j in 0..=bays {
            let v = tip + step * f64::from(j);
            b.rod(Mat::STEEL, at(side * out, v), at(0., v), 0.05, steel, 0.);
        }
        for k in [0.33, 0.66, 1.] {
            b.rod(Mat::STEEL, at(side * out * k, tip), at(side * out * k, back), 0.04, steel, 0.);
        }
        // Posts on the walls beside the stairs, and panes between them.
        let head = ridge - (ridge - low) * edge / out;
        for j in 0..=4 {
            let v = front + 0.08 + (e.length - 0.16) * f64::from(j) / 4.;
            (s.block)(Mat::STEEL, side * edge, (1.03 + head) / 2., v, 0.1, head - 1.03, 0.1, steel);
        }
        (s.block)(Mat::GLASS, side * edge, (1.07 + head) / 2., 0., 0.03, head - 1.07, e.length - 0.2, PANE);
        (s.block)(Mat::STEEL, side * edge, head - 0.03, 0., 0.1, 0.1, e.length, steel);
        // The front eaves stand on posts of their own.
        (s.block)(Mat::STEEL, side * (out - 0.06), low / 2. - 0.1, tip + 0.07, 0.11, low + 0.2, 0.11, steel);
    }
    b.rod(Mat::STEEL, at(0., tip), at(0., back), 0.06, steel, 0.);
    // The tie of the front and the panes of the far end.
    let tie = 2.95;
    let half = out * (ridge - tie) / (ridge - low);
    for v in [tip, front + 0.08] {
        b.rod(Mat::STEEL, (s.point)(-half, tie, v), (s.point)(half, tie, v), 0.05, steel, 0.);
    }
    sheet(b, Mat::GLASS, [at(-out, back - 0.05), at(0., back - 0.05), at(out, back - 0.05), (s.point)(0., low, back - 0.05)], PANE, 1.);
    medal(b, e, s, [ridge - 0.02, tip - 0.06]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bands_run_on_and_keep_their_depth() {
        for bend in MADU_WALL.iter().chain(&MADU_HALL).chain(&HWAJEONG_HALL) {
            assert!(bend.path.windows(2).all(|p| p[0][0] < p[1][0]));
            let upper = upper_edge(bend.path);
            assert!(upper.windows(2).all(|p| p[0][0] < p[1][0]), "{:?}", bend.path);
            for i in 0..100 {
                let u = bend.path[0][0] + (bend.path[bend.path.len() - 1][0] - bend.path[0][0]) * f64::from(i) / 100.;
                let deep = level(&upper, u) - level(bend.path, u);
                assert!((DEEP - 1e-9..DEEP * 1.5).contains(&deep), "{u}: {deep}");
            }
        }
    }
    #[test]
    fn rows_of_the_halls_can_be_read() {
        for id in ["311", "313", "314", "316"] {
            assert!(wall_pattern(ROWS, id, 0.).is_some(), "{id}");
        }
    }
}

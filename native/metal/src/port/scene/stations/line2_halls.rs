//! What sets the ticket halls of Line 2 below the ground apart: tile patterns
//! on the walls, pictures, columns, ceilings and the paving of City Hall.
//! Colours and the order of the parts are read off the photographs named at
//! each piece. Where a piece stands in the hall and how large it is are
//! estimates.
use super::nine_ceiling::Room;
use super::wall_patterns::{WallFace, paint_wall, wall_pattern};
use crate::canvas::{canvas_map, css};
use crate::geom::{Color, Vector3};
use crate::js::{self, PI};
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::platform_finish::Wall;
use std::sync::Arc;

/// One side platform with its wall. `x` is the face of the wall and `sign`
/// points from it to the tracks.
pub struct Side<'a> {
    pub a: f64,
    pub z: f64,
    pub x: f64,
    pub sign: f64,
    pub floor: f64,
    pub ceiling: f64,
    /// The stopping place and half the length of the platform.
    pub centre: f64,
    pub half: f64,
    /// Middles of the name boards on the wall.
    pub boards: &'a [f64],
}
/// A finished hall. `bare` tells whether half a width round `d` is free on the
/// left (0) or right (1) wall, `posts` are `[d, x, radius, height]`.
pub struct Upper<'a> {
    pub hall: &'a Hall,
    pub top: f64,
    pub bare: &'a dyn Fn(f64, f64, usize) -> bool,
    pub posts: &'a [[f64; 4]],
}
/// The branch to Kkachisan.
fn on_branch(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "K2D"
}
pub fn side_platform(b: &Batch, id: &str, side: &Side) {
    if ours(b) {
        super::line2_euljiro::platform(b, id, side);
        super::line2_teheran::platform(b, id, side);
        super::line2_gwanak::platform(b, id, side);
        super::line2_sinchon::platform(b, id, side);
    }
    if on_branch(b) {
        super::line2_sinchon::platform(b, id, side);
    }
}
pub fn upper_hall(b: &Batch, id: &str, upper: &Upper) {
    if ours(b) {
        super::line2_euljiro::hall(b, id, upper);
        super::line2_teheran::hall(b, id, upper);
        super::line2_gwanak::hall(b, id, upper);
        super::line2_sinchon::hall(b, id, upper);
    }
    if on_branch(b) {
        super::line2_sinchon::hall(b, id, upper);
    }
}

/// Rows of the walls of halls in `hall-patterns.json`.
const ROWS: &str = "K2 hall";
const FANS: &str = "City Hall fans";
/// Side of one picture of the paving in metres.
pub const FANS_PITCH: f64 = 3.;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "K2"
}

/// Small setts in rings round common centres, and in arcs between the rings
/// (30529, 32813, 24544).
pub fn fans(b: &Batch, id: &str) -> Option<Mat> {
    // Anguk has them too (27352, 27402, 27445, 29556, 29557, 36992).
    let anguk = !WEB_LOOK && b.course.line.code.starts_with("K3") && id == "328";
    if !anguk && (!ours(b) || id != "201") {
        return None;
    }
    let key = mat(FANS);
    if !b.kit.has(key) {
        let map = canvas_map(1024., 1024., |p, w, h| {
            p.set_fill_style(css("#77736c"));
            p.fill_rect(0., 0., w, h);
            let tones = ["#ffffff", "#ebe8e2", "#dcd8d1", "#f4f1ec", "#d2cec7"].map(css);
            let ring = 36.;
            let rings = |x: f64, y: f64, count: usize| {
                for k in 0..count {
                    let (r, s) = (k as f64 * ring + 3., (k + 1) as f64 * ring - 3.);
                    let n = js::max(4., js::round(PI * (r + s) / 46.));
                    for i in js::range(0., n) {
                        let joint = 3. / js::max(r + s, 30.) * 2.;
                        let (from, to) = ((i / n) * 2. * PI + joint, ((i + 1.) / n) * 2. * PI - joint);
                        p.set_fill_style(tones[(k * 7 + i as usize * 3 + i as usize / 4) % 5]);
                        p.begin_path();
                        for t in 0..=3 {
                            let u = from + (to - from) * f64::from(t) / 3.;
                            let (px, py) = (x + js::cos(u) * s, y + js::sin(u) * s);
                            if t == 0 { p.move_to(px, py) } else { p.line_to(px, py) }
                        }
                        for t in (0..=3).rev() {
                            let u = from + (to - from) * f64::from(t) / 3.;
                            p.line_to(x + js::cos(u) * r, y + js::sin(u) * r);
                        }
                        p.fill();
                    }
                }
            };
            // The arcs from the corners fill the gaps between the full circles.
            for [x, y] in [[0., 0.], [w, 0.], [0., h], [w, h]] {
                rings(x, y, 14);
            }
            p.set_fill_style(css("#77736c"));
            p.begin_path();
            p.arc(w / 2., h / 2., 14. * ring + 4., 0., PI * 2.);
            p.fill();
            rings(w / 2., h / 2., 14);
        });
        b.kit.set(FANS, Material { map: Some(Arc::new(map.repeating())), roughness: 0.62, ..Material::standard() });
    }
    Some(key)
}

/// Tile patterns on the free lengths of both side walls: `runs` holds those of
/// the left and of the right wall.
pub fn hall_walls(b: &Batch, id: &str, hall: &Hall, top: f64, facing: Wall, runs: &[Vec<[f64; 2]>; 2]) {
    let Some(pattern) = wall_pattern(ROWS, id, 0.).filter(|_| ours(b) || on_branch(b)) else { return };
    let &Hall { y, gate, left, right, .. } = hall;
    let shade = [(y, 0.82), (y + 1.2, 1.), (top, 0.92)];
    for (i, (x, sign)) in [(left, 1.), (right, -1.)].into_iter().enumerate() {
        for &[a, z] in runs[i].iter().filter(|[a, z]| z - a > 0.3) {
            let half = js::max(js::abs(gate - a), js::abs(z - gate));
            let face = WallFace { a, z, x, sign, floor: y, foot: y, top, centre: gate, half, dir: 1., wall: facing, light: &|_| 1., shade: &shade };
            paint_wall(b, pattern, face);
        }
    }
}

/// A flat arch of brick that stands `DEEP` off the wall, over a niche of the
/// same brick. `at` turns metres along the wall, up it and off it into the
/// world. The real ones open into passages or stairs.
pub(super) struct Arch {
    /// Half the width of the opening and of the whole.
    pub(super) half: f64,
    pub(super) wide: f64,
    /// Heights of the springing, the crown and the top.
    pub(super) spring: f64,
    pub(super) crown: f64,
    pub(super) top: f64,
    pub(super) color: u32,
}
pub(super) const DEEP: f64 = 0.26;
pub(super) fn brick_arch(b: &Batch, arch: &Arch, at: &dyn Fn(f64, f64, f64) -> Vector3) {
    let &Arch { half, wide, spring, crown, top, color } = arch;
    let (key, pitch) = (Wall::Brick.material(), Wall::Brick.pitch());
    // Courses run along the wall: the picture counts them across its first axis.
    let quad = |p: [[f64; 3]; 4], uv: &dyn Fn([f64; 3]) -> [f64; 2], light: f64| {
        let tone = *Color::of(color).multiply_scalar(light);
        let corners = p.map(|q| (at(q[0], q[1], q[2]), uv(q).map(|v| v / pitch)));
        let [q, r, s, t] = corners;
        b.quad_uv(key, [q, r, s, t], tone);
        b.quad_uv(key, [t, s, r, q], tone);
    };
    let flat = |[u, h, _]: [f64; 3]| [h, u];
    let side = |[_, h, o]: [f64; 3]| [h, o];
    let front = |[l, r]: [f64; 2], [low, high]: [f64; 2]| quad([[l, low, DEEP], [r, low, DEEP], [r, high, DEEP], [l, high, DEEP]], &flat, 1.);
    // The back of the niche covers the bands of the wall behind.
    quad([[-half, 0., 0.03], [half, 0., 0.03], [half, crown, 0.03], [-half, crown, 0.03]], &flat, 0.62);
    for s in [-1., 1.] {
        let (l, r) = if s < 0. { (-wide, -half) } else { (half, wide) };
        front([l, r], [0., top]);
        for (u, high, light) in [(s * wide, top, 0.9), (s * half, spring, 0.72)] {
            quad([[u, 0., 0.], [u, 0., DEEP], [u, high, DEEP], [u, high, 0.]], &side, light);
        }
    }
    // An ellipse of twelve pieces between the piers.
    let bend = |k: f64| {
        let t = PI * k / 12.;
        [-half * js::cos(t), spring + (crown - spring) * js::sin(t)]
    };
    for k in js::range(0., 12.) {
        let ([u, h], [v, i]) = (bend(k), bend(k + 1.));
        quad([[u, h, DEEP], [v, i, DEEP], [v, top, DEEP], [u, top, DEEP]], &flat, 1.);
        let round = |[p, _, o]: [f64; 3]| [p, o];
        quad([[u, h, 0.], [v, i, 0.], [v, i, DEEP], [u, h, DEEP]], &round, 0.6);
        // A course of bricks on end follows the bend.
        let out = |[p, q]: [f64; 2], by: f64| {
            let n = [p / (half * half), (q - spring) / js::pow(crown - spring, 2.)];
            let l = n[0].hypot(n[1]);
            [p + n[0] / l * by, q + n[1] / l * by, DEEP + 0.014]
        };
        let (p, q) = ([u, h], [v, i]);
        let along = |[p, _, _]: [f64; 3]| [p, 0.1];
        quad([out(p, 0.), out(q, 0.), out(q, 0.2), out(p, 0.2)], &along, 0.84);
    }
}
/// Bays of 4.7 m from the middle of the platform with an arch at Sadang
/// (746, 5606, 25998, 31219).
pub fn arched_bay(b: &Batch, id: &str, bay: f64) -> bool {
    ours(b) && id == "226" && [-5., 3., 6.].contains(&bay)
}
pub fn platform_arch(b: &Batch, d: f64, x: f64, sign: f64, floor: f64, ceiling: f64) {
    let top = js::min(ceiling, 3.3);
    let arch = Arch { half: 1.55, wide: 2.05, spring: 1.75, crown: 2.45, top, color: 0x9c7860 };
    brick_arch(b, &arch, &|u, h, out| b.coord(d + u, x + sign * out, floor + h));
}

/// A flat picture: `at` turns metres along it and up it into the world.
/// Both sides are drawn, as the reader may come from either.
pub(super) struct Picture<'a> {
    pub(super) b: &'a Batch,
    pub(super) at: &'a dyn Fn(f64, f64) -> Vector3,
}
impl Picture<'_> {
    pub(super) fn quad(&self, p: [[f64; 2]; 4], color: u32, light: f64) {
        let [q, r, s, t] = p.map(|[u, h]| (self.at)(u, h));
        let tone = *Color::of(color).multiply_scalar(light);
        self.b.quad(Mat::PAINT, q, r, s, t, tone, 1.);
        self.b.quad(Mat::PAINT, t, s, r, q, tone, 1.);
    }
    pub(super) fn rect(&self, [l, r]: [f64; 2], [low, high]: [f64; 2], color: u32) {
        self.quad([[l, low], [r, low], [r, high], [l, high]], color, 1.);
    }
    /// A bar that tapers from the width `w0` to `w1`.
    pub(super) fn limb(&self, p: [f64; 2], q: [f64; 2], w0: f64, w1: f64, color: u32) {
        let (u, h) = (q[0] - p[0], q[1] - p[1]);
        let l = u.hypot(h);
        let n = [-h / l, u / l];
        let e = |o: [f64; 2], w: f64| [o[0] + n[0] * w / 2., o[1] + n[1] * w / 2.];
        self.quad([e(p, w0), e(p, -w0), e(q, -w1), e(q, w1)], color, 1.);
    }
}

/// Ends and radius of a part of a body, in metres from the feet.
pub(super) type Bone = ([f64; 2], [f64; 2], f64);
/// Poses of our own, not those of the pictures.
const RUNNER: [Bone; 9] = [
    ([0.14, 1.62], [0.15, 1.66], 0.12),
    ([0.08, 1.36], [-0.02, 0.95], 0.16),
    ([0.1, 1.38], [0.38, 1.16], 0.06),
    ([0.38, 1.16], [0.52, 1.38], 0.05),
    ([0.02, 1.38], [-0.3, 1.2], 0.06),
    ([-0.3, 1.2], [-0.3, 0.94], 0.05),
    ([0., 0.92], [0.34, 0.66], 0.1),
    ([0.34, 0.66], [0.2, 0.08], 0.07),
    ([-0.04, 0.92], [-0.46, 0.3], 0.08),
];
const THROWER: [Bone; 9] = [
    ([0.02, 1.64], [0.02, 1.68], 0.12),
    ([0., 1.4], [-0.06, 0.95], 0.17),
    ([-0.1, 1.4], [-0.42, 1.56], 0.06),
    ([-0.42, 1.56], [-0.3, 1.84], 0.05),
    ([0.1, 1.4], [0.46, 1.32], 0.06),
    ([0.46, 1.32], [0.68, 1.42], 0.05),
    ([-0.12, 0.92], [-0.3, 0.1], 0.09),
    ([0.02, 0.92], [0.32, 0.6], 0.1),
    ([0.32, 0.6], [0.36, 0.08], 0.07),
];
const DANCER: [Bone; 9] = [
    ([0., 1.62], [0., 1.66], 0.12),
    ([0., 1.38], [0.04, 0.95], 0.15),
    ([-0.1, 1.4], [-0.36, 1.68], 0.055),
    ([-0.36, 1.68], [-0.3, 2.], 0.05),
    ([0.1, 1.4], [0.36, 1.66], 0.055),
    ([0.36, 1.66], [0.42, 1.98], 0.05),
    ([-0.03, 0.92], [-0.24, 0.08], 0.085),
    ([0.08, 0.92], [0.34, 0.62], 0.09),
    ([0.34, 0.62], [0.24, 0.24], 0.065),
];
/// Where a body covers the height `h`, as spans from left to right.
pub(super) fn spans(body: &[Bone], h: f64) -> Vec<[f64; 2]> {
    let inside = |u: f64| {
        body.iter().any(|&([a, b], [c, d], r)| {
            let (p, q) = (c - a, d - b);
            let t = js::min(1., js::max(0., ((u - a) * p + (h - b) * q) / (p * p + q * q)));
            (u - a - p * t).hypot(h - b - q * t) < r
        })
    };
    const STEP: f64 = 0.02;
    let mut list: Vec<[f64; 2]> = vec![];
    for i in -50..=50 {
        let u = f64::from(i) * STEP;
        if !inside(u) {
            continue;
        }
        match list.last_mut().filter(|s| u - s[1] < STEP * 1.5) {
            Some(last) => last[1] = u,
            None => list.push([u, u]),
        }
    }
    list.into_iter().map(|[l, r]| [l - STEP / 2., r + STEP / 2.]).collect()
}
/// A body in rows of `rise`, of which `tall` is filled.
pub(super) fn figure(p: &Picture, body: &[Bone], [u, foot]: [f64; 2], flip: f64, [rise, tall]: [f64; 2], color: u32) {
    for k in js::range(0., js::ceil(2.1 / rise)) {
        let h = k * rise;
        for [l, r] in spans(body, h + tall / 2.) {
            let (l, r) = if flip < 0. { (-r, -l) } else { (l, r) };
            p.rect([u + l, u + r], [foot + h, foot + h + tall], color);
        }
    }
}
/// Athletes in grey blue bars on the white panels of Sports Complex, on the
/// platform beside a name board (3543, 3839, 5958) and in the hall (39189).
/// `turn` picks the pose.
pub fn athlete(b: &Batch, d: f64, x: f64, sign: f64, floor: f64, turn: usize) {
    let picture = Picture { b, at: &|u, h| b.coord(d + u, x + sign * 0.018, floor + h) };
    let body = [&RUNNER, &THROWER][turn % 2];
    figure(&picture, body, [0., 0.1], if turn % 4 < 2 { 1. } else { -1. }, [0.075, 0.052], 0x9fb0c2);
}
/// Beside every name board of the platform walls at Sports Complex.
pub fn platform_athletes(b: &Batch, id: &str, [a, z]: [f64; 2], x: f64, sign: f64, floor: f64, boards: &[f64]) {
    if !ours(b) || id != "218" {
        return;
    }
    for (i, d) in boards.iter().enumerate() {
        let d = d - 2.05 * b.course.dir;
        if d - 0.8 > a && d + 0.8 < z {
            athlete(b, d, x, sign, floor, i);
        }
    }
}

/// Bare trees on green panels behind the gates and by the stairs of
/// Jamsilsaenae (23560, 31751).
fn grove(p: &Picture, [left, right]: [f64; 2], top: f64) {
    p.rect([left, right], [0.14, top], 0x9fa04a);
    let n = js::round((right - left) / 1.2);
    let step = (right - left) / n;
    for i in js::range(1., n) {
        p.rect([left + i * step - 0.006, left + i * step + 0.006], [0.14, top], 0x6d6f35);
    }
    // Four shapes in turn: lean of the trunk, height of the fork and the reach
    // of the boughs.
    const TREES: [(f64, f64, [f64; 4]); 4] =
        [(0.12, 1.15, [-0.62, -0.2, 0.3, 0.7]), (-0.1, 0.8, [-0.5, -0.12, 0.42, 0.2]), (0.04, 1.4, [-0.4, 0.1, 0.36, 0.62]), (-0.16, 1., [-0.7, -0.34, 0.08, 0.5])];
    let count = js::floor((right - left - 0.8) / 1.15);
    for i in js::range(0., count) {
        let (lean, fork, reach) = TREES[i as usize % 4];
        let color = [0x4b4c3a, 0xb7baa2, 0x5a5b45][i as usize % 3];
        let u = left + 0.95 + i * (right - left - 1.9) / js::max(1., count - 1.);
        let knee = [u + lean, fork];
        p.limb([u, 0.14], knee, 0.17, 0.12, color);
        for (k, &o) in reach.iter().enumerate() {
            let from = [knee[0] + o * 0.08, fork - 0.05 + 0.1 * k as f64];
            let bend = [knee[0] + o * 0.6, fork + 0.5 + 0.12 * (k % 2) as f64];
            let tip = js::min(top - 0.02, fork + 1.35 + 0.2 * (k % 3) as f64);
            p.limb(from, bend, 0.085, 0.06, color);
            p.limb(bend, [knee[0] + o, tip], 0.06, 0.03, color);
            p.limb(bend, [bend[0] + if o < 0. { -0.22 } else { 0.22 }, js::min(top - 0.02, bend[1] + 0.5)], 0.045, 0.025, color);
        }
    }
}
/// People with raised arms in several blues beside the gates of Bongcheon (31997).
fn crowd(p: &Picture, [left, right]: [f64; 2], top: f64) {
    p.rect([left, right], [0.14, top], 0xc3d2d0);
    let n = js::floor((right - left - 1.) / 0.62);
    for i in js::range(0., n) {
        let color = [0x6fb2c6, 0x3f8fb8, 0x8cc3cc, 0x2c78a8][i as usize % 4];
        let u = left + 0.6 + i * 0.62;
        let body = [&DANCER, &THROWER, &RUNNER][i as usize * 2 % 3];
        figure(p, body, [u, 0.16 + 0.12 * (i % 3.)], if i % 2. == 0. { 1. } else { -1. }, [0.07, 0.07], color);
    }
}
/// White blossoms on a blue panel beside the gates of Mullae (37125).
fn blossoms(p: &Picture, [left, right]: [f64; 2], top: f64) {
    p.rect([left, right], [0.14, top], 0x2f8fb4);
    let disc = |u: f64, h: f64, r: f64, color: u32| {
        for i in js::range(0., 8.) {
            let at = |k: f64| [u + js::cos(k * PI / 8.) * r, h + js::sin(k * PI / 8.) * r];
            let (a, b) = (at(i), at(i + 1.));
            let low = |q: [f64; 2]| [q[0], 2. * h - q[1]];
            p.quad([a, b, low(b), low(a)], color, 1.);
        }
    };
    let mid = (left + right) / 2.;
    for (u, h, size) in [(mid - 0.3, 1.95, 0.34), (mid + 0.42, 1.2, 0.4), (mid - 0.5, 0.75, 0.28)] {
        for k in js::range(0., 5.) {
            let t = k * PI * 0.4 + 0.3;
            let (x, y) = (u + js::cos(t) * size * 0.8, h + js::sin(t) * size * 0.8);
            if x - size * 0.6 > left && x + size * 0.6 < right && y + size * 0.6 < top {
                disc(x, y, size * 0.6, 0xeef3f3);
            }
        }
        disc(u, h, size * 0.5, 0xd5e4e8);
    }
}
/// A spinning wheel on a low wooden stage beside the blossoms (37125).
fn spinning_wheel(b: &Batch, d: f64, x: f64, y: f64) {
    const WOOD: u32 = 0x5a4334;
    b.box_(Mat::PAINT, d, x, y + 0.11, 2., 0.22, 1.3, 0x8d6b4e);
    for o in [-0.16, 0.16] {
        b.box_(Mat::PAINT, d + o, x, y + 0.55, 0.09, 0.68, 0.06, WOOD);
    }
    b.box_(Mat::PAINT, d, x, y + 0.27, 1.3, 0.09, 0.4, WOOD);
    let hub = y + 0.92;
    b.rod(Mat::PAINT, b.coord(d - 0.22, x, hub), b.coord(d + 0.22, x, hub), 0.035, WOOD, 0.);
    for i in js::range(0., 6.) {
        let t = i * PI / 6.;
        let (u, h) = (js::cos(t) * 0.62, js::sin(t) * 0.62);
        // Two sets of spokes, a hand apart.
        for o in [-0.07, 0.07] {
            b.rod(Mat::PAINT, b.coord(d + o, x - u, hub - h), b.coord(d + o, x + u, hub + h), 0.022, WOOD, 0.);
        }
    }
}
/// Pictures on the walls. `bare` tells whether half a width round `d` is free
/// on the left or right wall.
pub fn hall_pictures(b: &Batch, id: &str, hall: &Hall, top: f64, bare: &dyn Fn(f64, f64, usize) -> bool) {
    if !ours(b) || hall.doors {
        return;
    }
    let &Hall { y, a, z, gate, left, right, mouths, .. } = hall;
    let high = top - y;
    let back = Picture { b, at: &|x, h| b.coord(a + 0.018, x, y + h) };
    let mid = (left + right) / 2.;
    match id {
        // Brick arches in a row (24544, 32813, 2949).
        "201" => {
            let count = js::floor((right - left - 0.4) / 4.2);
            for i in js::range(0., count) {
                let x = mid + (i - (count - 1.) / 2.) * 4.2;
                let arch = Arch { half: 1.55, wide: 2.1, spring: 1.6, crown: 2.3, top: high, color: 0xa0543e };
                brick_arch(b, &arch, &|u, h, out| b.coord(a + out, x + u, y + h));
            }
        }
        "217" => {
            grove(&back, [left + 0.05, right - 0.05], high);
            // Between both ways out as well.
            let front = Picture { b, at: &|x, h| b.coord(z - 0.018, x, y + h) };
            let [l, r] = mouths.map(|x| x + if x < mid { 1.45 } else { -1.45 });
            if r - l > 2.4 {
                grove(&front, [l, r], high);
            }
        }
        "218" => {
            for (i, (d, side)) in [(gate - 1.3, 0), (gate + 2.4, 1), (gate - 1.2, 1)].into_iter().enumerate() {
                if d - 0.8 > a && d + 0.8 < z && bare(d, 0.8, side) {
                    let (x, sign) = if side == 0 { (left, 1.) } else { (right, -1.) };
                    athlete(b, d, x, sign, y, i);
                }
            }
        }
        "229" => crowd(&back, [left + 0.05, right - 0.05], high),
        "235" => {
            blossoms(&back, [mid - 1.3, mid + 1.3], high);
            spinning_wheel(b, a + 1.3, mid + 2.6, y);
        }
        _ => {}
    }
}

/// Upright stripes round a column, `at` from the floor up to `to`.
pub(super) fn striped(b: &Batch, [d, x, y]: [f64; 3], r: f64, [at, to]: [f64; 2], count: f64, color: &dyn Fn(usize) -> u32) {
    let half = PI / count;
    let o = (r + 0.006) / js::cos(half);
    let p = |k: f64, h: f64| b.coord(d + js::cos(half * 2. * k) * o, x + js::sin(half * 2. * k) * o, y + h);
    for i in js::range(0., count) {
        let tone = color(i as usize);
        let [q, r, s, t] = [p(i, at), p(i + 1., at), p(i + 1., to), p(i, to)];
        b.quad(Mat::PAINT, q, r, s, t, tone, 1.);
        b.quad(Mat::PAINT, t, s, r, q, tone, 1.);
    }
}
/// The dress of the column number `k`, `h` high, `[d, x, y]` at its foot.
pub fn shaft(b: &Batch, id: &str, k: usize, at: [f64; 3], r: f64, h: f64) {
    if !ours(b) {
        return;
    }
    let top = h - 0.1;
    match id {
        // Three tiers of narrow pastel stripes, each tier turned against the
        // one below (27810, 38838, 32176).
        "224" => {
            const TONES: [u32; 11] = [0xa59c90, 0xd2c6b8, 0xc9a7a0, 0xa59c90, 0xcfca7a, 0xb9b1a5, 0xd2c6b8, 0xc9a7a0, 0xb9b1a5, 0xcfca7a, 0xa59c90];
            let tiers = [0.14, 0.14 + (top - 0.14) * 0.36, 0.14 + (top - 0.14) * 0.7, top];
            for (j, tier) in tiers.windows(2).enumerate() {
                striped(b, at, r, [tier[0], tier[1]], 40., &|i| TONES[(i * 3 + j * 4 + i / 11) % 11]);
            }
        }
        // Broad pink and blue stripes on some of them (24735, 24463).
        "229" if k % 4 < 2 => striped(b, at, r, [0.14, top], 24., &|i| if i / 3 % 2 == 0 { 0xe0a3b6 } else { 0x7fbcd2 }),
        // One stands out in red (30192).
        "218" if k == 2 => striped(b, at, r, [0.14, top], 24., &|_| 0xc02a26),
        _ => {}
    }
}

/// Coloured panels in the suspended ceiling, `aisle` from the walls to the rows
/// of columns.
pub fn hall_ceiling_panels(b: &Batch, id: &str, room: &Room, aisle: f64) {
    if !ours(b) {
        return;
    }
    let &Room { left, right, a, z, gate, top, .. } = room;
    let wide = right - left;
    let sky = Picture { b, at: &|d, x| b.coord(d, x, top - 0.006) };
    const LIGHT: f64 = 2.;
    match id {
        // Blue fields between white strips that carry the lamps and pass over
        // the columns (35193, 39190, 33794).
        "218" => {
            let files = [[left + 0.35, left + aisle - 0.3], [left + aisle + 0.3, right - aisle - 0.3], [right - aisle + 0.3, right - 0.35]];
            for k in js::range_to(-js::floor((gate - a - 1.5) / 3.), js::floor((z - gate - 1.5) / 3.)) {
                let d = gate + 1.5 + k * 3.;
                let (u, v) = (js::max(a + 0.2, d - 1.12), js::min(z - 0.2, d + 1.12));
                for [l, r] in files.into_iter().filter(|[l, r]| r - l > 0.4 && v - u > 0.4) {
                    sky.quad([[u, l], [v, l], [v, r], [u, r]], 0x2f78bd, LIGHT);
                }
            }
        }
        // A green strip across and a wedge that widens from it (24583, 28559).
        "230" => {
            let d = gate + 3.;
            if d + 5. < z {
                sky.quad([[d + 0.75, left], [d + 1.65, left], [d + 1.65, right], [d + 0.75, right]], 0x1f7a56, LIGHT);
                sky.quad([[d + 1.65, left], [d + 5., left], [d + 2.6, left + wide * 0.3], [d + 1.65, left + wide * 0.42]], 0x1f7a56, LIGHT);
            }
        }
        // Green bands that fork and turn sharply (29379, 33266). Their course
        // is our own.
        "239" => {
            let at = |t: f64, s: f64| [gate + 1.2 + t * js::min(9., z - gate - 2.4), left + wide * s];
            for (p, q, w) in [
                ([0., 0.06], [0.36, 0.5], 0.62),
                ([0.36, 0.5], [0.2, 0.9], 0.5),
                ([0.12, 0.3], [0.62, 0.36], 0.42),
                ([0.62, 0.36], [0.44, 0.72], 0.5),
                ([0.44, 0.72], [0.98, 0.84], 0.42),
                ([0.62, 0.36], [1., 0.1], 0.62),
                ([0.5, 0.94], [0.8, 0.56], 0.36),
            ] {
                let (p, q) = (at(p[0], p[1]), at(q[0], q[1]));
                let l = (q[0] - p[0]).hypot(q[1] - p[1]);
                let n = [-(q[1] - p[1]) / l * w / 2., (q[0] - p[0]) / l * w / 2.];
                let corners = [[p[0] - n[0], p[1] - n[1]], [q[0] - n[0], q[1] - n[1]], [q[0] + n[0], q[1] + n[1]], [p[0] + n[0], p[1] + n[1]]];
                sky.quad(corners.map(|[d, x]| [d, js::min(right - 0.05, js::max(left + 0.05, x))]), 0x23894f, LIGHT);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bodies_stand_on_the_ground_and_stay_narrow() {
        for body in [&RUNNER, &THROWER, &DANCER] {
            assert!(!spans(body, 0.1).is_empty());
            assert!(spans(body, 2.2).is_empty());
            for k in 0..22 {
                let row = spans(body, f64::from(k) * 0.1);
                assert!(row.iter().all(|[l, r]| *l > -0.85 && *r < 0.85 && l < r));
                assert!(row.windows(2).all(|w| w[0][1] < w[1][0]));
            }
        }
    }
    #[test]
    fn every_hall_row_can_be_read() {
        for id in ["202", "203", "204", "205", "217", "218", "222", "224", "225", "227", "228", "221", "230", "234-1", "234-3", "235", "236", "239", "241", "243"] {
            assert!(wall_pattern(ROWS, id, 0.).is_some(), "{id}");
        }
    }
}

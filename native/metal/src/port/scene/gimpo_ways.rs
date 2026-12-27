//! The west way from B3 of Gimpo Airport to Line 5: the second gates, two
//! escalators and a stair up 10.7 m, the landing where the way turns back to
//! the east, and the part of the Line 5 platform in front of its mouth.
//!
//! Places are read off plans A-101, A-102 and A-111: metres east of column X11
//! and from the road of Line 9 on B3 towards the airport railroad, good to
//! 0.3 m or so. The rise is reckoned from the ramp on the other side, the
//! treads and the length of the escalators, not a printed figure. The finish of
//! the way follows photographs 24831 and 31365, that of the platform 18777 and
//! 28662. No photograph of the landing was found: its ceiling, lamps and boards
//! are estimates. The stair from the unused platform is behind a shutter, and
//! the platform of Line 5 ends where the plan does. Its trains do not come. What
//! hangs on the walls, and the tracks, are in gimpo_walls.rs.
use super::geometry::*;
use super::gimpo_banks::{Place, escalators, tilted};
use super::gimpo_ceiling::{JOINT, joints, outlets};
use super::gimpo_fittings::{Equipment, Fitting};
use super::gimpo_hall::{Board, CEILING, GATE_HALF, gate_row, hang, hang_sized, lamps, shutter, wall};
use super::gimpo_walls::{BAND, BLUE, fit, lined, mouth, tracks};
use super::platform_finish::{PAVING, PAVING_PITCH};
use crate::canvas::{Align, Baseline, Font, Pen, Stack, canvas_map, css};
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::{Mat, mat};
use crate::operators::{self, Operator};
use std::sync::Arc;

/// Floor of the landing and of Line 5 over the platform of B3.
pub const RISE: f64 = 10.7;
pub const TOP: f64 = RISE + 2.8;
/// West end of the landing.
pub const WEST: f64 = -170.2;
/// Where the hall behind the first gates narrows.
pub const NECK: f64 = -112.5;
const GATES: f64 = -120.;
/// The housings of the second gates, across.
pub const SECOND: [f64; 6] = [12.9, 13.82, 14.74, 15.66, 16.58, 17.5];
/// The steps of the escalators begin behind a short level run.
const START: f64 = -139.76;
const SHAFT: [f64; 2] = [12.1, 17.76];
/// The opening in the landing.
const WELL: [f64; 2] = [-162.35, -150.8];
const MOUTH: [[f64; 2]; 2] = [[-138., 2.8], [-135.1, 10.77]];
pub const STONE: u32 = 0x868683;
pub const SOFFIT: u32 = 0xc4c6c3;

/// Line 5 is curved here. Metres east at each of these places across.
const ACROSS: [f64; 9] = [-23.9, -19.9, -15.9, -12.9, -10.7, 0.1, 4.1, 9.1, 13.1];
const WALL: [f64; 9] = [-146., -144.94, -143.87, -143.01, -142.37, -139.04, -137.5, -135.7, -134.5];
const EDGE: [f64; 9] = [-138.36, -137.24, -136.15, -135.31, -134.62, -131.24, -129.87, -128.12, -126.69];
const COLUMNS: [[f64; 2]; 9] =
    [[-142.1, -26.25], [-140.8, -21.3], [-139.45, -16.4], [-138., -11.4], [-136.6, -6.55], [-135., -1.7], [-133.4, 3.2], [-131.7, 8.], [-130.1, 12.8]];

/// East of the middle at `u` along one of the lines above.
fn along(line: &[f64; 9], u: f64) -> f64 {
    let i = ACROSS.partition_point(|a| *a <= u).clamp(1, 8) - 1;
    let t = (u - ACROSS[i]) / (ACROSS[i + 1] - ACROSS[i]);
    line[i] + (line[i + 1] - line[i]) * t
}

pub struct Way<'a>(pub &'a Place<'a>);
impl Way<'_> {
    pub fn point(&self, [east, u]: [f64; 2], y: f64) -> Vector3 {
        let p = self.0;
        p.b.coord(p.at(east), (p.x)(u), p.floor + y)
    }
    /// An upright box over the line between two points.
    pub fn beam(&self, key: Mat, a: [f64; 2], b: [f64; 2], w: f64, [low, high]: [f64; 2], color: u32) {
        let (p, q) = (self.point(a, (low + high) / 2.), self.point(b, (low + high) / 2.));
        let long = (q.x - p.x).hypot(q.z - p.z);
        let yaw = js::atan2(p.z - q.z, q.x - p.x);
        self.0.b.block(key, (p.x + q.x) / 2., p.y, (p.z + q.z) / 2., long, high - low, w, color, yaw);
    }
    /// A level sheet with corners in perimeter order.
    pub fn sheet(&self, key: Mat, corners: [[f64; 2]; 4], y: f64, color: u32, tile: f64) {
        self.0.b.quad_uv(key, corners.map(|c| (self.point(c, y), [c[0] / tile, c[1] / tile])), color);
    }
    /// Across from the middle of the island, as `Place::block` counts.
    pub fn from_mid(&self, u: f64) -> f64 {
        u - self.0.mid
    }
    /// A wall along the station whose face is at `u`; `s` points into it.
    pub fn wall(&self, run: [f64; 2], u: f64, s: f64, height: [f64; 2]) {
        wall(self.0, run, self.from_mid(u), s, height);
    }
    pub fn floor(&self, run: [f64; 2], u: [f64; 2], y: f64) {
        self.0.strip(PAVING, run, u[0], u[1], self.0.floor + y, STONE, PAVING_PITCH);
    }
    pub fn ceiling(&self, run: [f64; 2], u: [f64; 2], y: f64) {
        self.0.strip(Mat::LIGHT, run, u[0], u[1], self.0.floor + y, SOFFIT, 1.8);
        joints(self.0, run, u, y);
    }
    pub fn lamps(&self, run: [f64; 2], rows: &[f64], y: f64) {
        lamps(self.0, run, &rows.iter().map(|u| self.from_mid(*u)).collect::<Vec<_>>(), y);
    }
    /// A rail with green glass along a line on the floor.
    pub fn fence(&self, line: &[[f64; 2]], y: f64) {
        for pair in line.windows(2) {
            let h = |low: f64, high: f64| [y + low, y + high];
            self.beam(Mat::GLASS, pair[0], pair[1], 0.02, h(0.12, 0.92), 0x7da79a);
            self.beam(Mat::STEEL, pair[0], pair[1], 0.06, h(1.04, 1.1), 0xc3c7c8);
            self.beam(Mat::STEEL, pair[0], pair[1], 0.04, h(0.06, 0.1), 0xa8acad);
            let long = (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]);
            let n = js::max(1., js::ceil(long / 1.5));
            for i in js::range_to(0., n) {
                let at = |k: usize| pair[0][k] + (pair[1][k] - pair[0][k]) * i / n;
                self.0.block(Mat::STEEL, [at(0) - 0.025, at(0) + 0.025], self.from_mid(at(1)), 0.05, h(0., 1.06), 0xb7bbbc);
            }
        }
    }
    /// A plain wall across the station.
    pub fn cross(&self, east: [f64; 2], u: [f64; 2], height: [f64; 2]) {
        self.0.block(Mat::BASE, east, self.from_mid((u[0] + u[1]) / 2.), u[1] - u[0], height, 0xdfe1e0);
    }
}

/// From the neck of the hall to Line 5.
pub fn west(p: &Place) {
    let w = Way(p);
    hall(&w);
    climb(&w);
    landing(&w);
    line_five(&w, &WEST_SIDE);
    tracks(&w, &ACROSS, &|u| along(&EDGE, u), &|u| along(&EAST_SIDE.edge, u));
    super::gimpo_walls::west(&w);
}

/// B3 behind the first gates.
fn hall(w: &Way) {
    let p = w.0;
    let (north, south) = (6.1, 17.8);
    let shaft = SHAFT[0] - 0.4;
    w.floor([START, NECK], [north, south], 0.);
    w.floor([-153.6, START], [north, shaft], 0.);
    w.ceiling([-139., NECK], [north, south], CEILING);
    w.ceiling([-153.6, -139.], [north, shaft], CEILING);
    lined(w, [-153.6, NECK], north, 1., [0., CEILING]);
    lined(w, [-139., NECK], south, -1., [0., CEILING]);
    lined(w, [-153.6, -139.1], shaft, -1., [0., CEILING]);
    w.cross([NECK, NECK + 0.2], [3.4, 9.], [0., CEILING]);
    // The store at the end, and the lift up to the landing.
    w.cross([-153.8, -153.6], [north, shaft], [0., CEILING]);
    p.block(Mat::PAINT, [-153.6, -153.56], w.from_mid(8.9), 1.8, [0.02, 2.1], 0x8f9495);
    p.block(Mat::PAINT, [-153.57, -153.54], w.from_mid(8.9), 1.68, [0.02, 2.04], 0xd6d8d6);
    lift(w, north, 0.);
    w.lamps([-139., NECK], &[8.6, 14.6], CEILING);
    w.lamps([-153.6, -139.], &[8.9], CEILING);
    outlets(p, [-138.9, NECK], &[10.2, 16.4], CEILING);
    outlets(p, [-153.6, -139.], &[10.4], CEILING);
    // Long columns with round ends.
    for east in [-135., -127.5, GATES, NECK] {
        let (u, y) = (w.from_mid(11.75), [0., CEILING]);
        p.block(Mat::PAINT, [east - 0.825, east + 0.825], u, 1.45, y, 0xb0b3b4);
        p.block(Mat::RUBBER, [east - 0.825, east + 0.825], u, 1.48, [0., 0.18], 0x33363a);
        for o in [-0.825, 0.825] {
            let (d, x) = (p.at(east + o), (p.x)(11.75));
            p.b.pole(Mat::PAINT, d, x, p.floor + CEILING / 2., 0.725, CEILING, 0xb0b3b4);
            p.b.pole(Mat::RUBBER, d, x, p.floor + 0.09, 0.74, 0.18, 0x33363a);
        }
    }
    // Five lanes between the column and the wall, as many as on the plan.
    gate_row(p, GATES, 0., &SECOND, [SECOND[0] - GATE_HALF, south]);
    hang_sized(p, GATES, w.from_mid(15.2), 2.78, CEILING, 4.4, Some(Board::FiveEast), Some(Board::Back));
    // The way beside the gates is railed off.
    w.fence(&[[GATES, 11.1], [GATES, 10.3], [-118.7, 9.], [NECK, 9.]], 0.);
    hang(p, -97., 0., 2.72, CEILING, Some(Board::FiveEast), Some(Board::Back));
    hang_sized(p, -134., w.from_mid(14.9), 2.78, CEILING, 5.4, Some(Board::FiveEast), Some(Board::Back));
}

/// Steel doors of the lift between B3 and the landing, in the wall at `u`.
fn lift(w: &Way, u: f64, y: f64) {
    let p = w.0;
    let at = |t: f64| w.from_mid(u + t);
    p.block(Mat::STEEL, [-153.25, -151.65], at(0.02), 0.06, [y, y + 2.3], 0x9ba1a4);
    for o in [-0.275, 0.275] {
        p.block(Mat::STEEL, [-152.45 + o - 0.27, -152.45 + o + 0.27], at(0.055), 0.03, [y + 0.02, y + 2.1], 0xc3c7c8);
    }
    p.block(Mat::RUBBER, [-151.45, -151.33], at(0.03), 0.05, [y + 0.95, y + 1.2], 0x2a2d30);
    fit(w, [-152.45, u], [0., 1.], y, Fitting::Equipment(Equipment::LandingTrim), &[]);
}

/// Depth of every tread of the stair, landings among them.
fn treads() -> Vec<f64> {
    let (tread, rest) = (0.305, 1.11);
    let mut out = vec![];
    for (i, n) in [11, 17, 18, 16].into_iter().enumerate() {
        if i > 0 {
            out.push(rest);
        }
        out.extend(std::iter::repeat_n(tread, n));
    }
    out
}
const FOOT: f64 = -139.12;

/// A stair of stone that climbs west from `foot` by `rise`, with the rails of
/// photograph 24831 and posts under the one to the south.
pub fn stair(w: &Way, foot: f64, [north, south]: [f64; 2], base: f64, rise: f64, treads: &[f64]) {
    let p = w.0;
    let (mid, wide) = (w.from_mid((north + south) / 2.), south - north);
    let riser = rise / (treads.len() as f64 + 1.);
    let mut east = foot;
    let mut noses = vec![[foot, base]];
    for (i, depth) in treads.iter().enumerate() {
        let y = base + (i as f64 + 1.) * riser;
        // The granite of the other stairs is brown, this one pale.
        p.block(Mat::BASE, [east - depth, east], mid, wide, [y - 0.4, y], 0xc9c6bf);
        p.block(Mat::RUBBER, [east - 0.06, east - 0.02], mid, wide - 0.05, [y, y + 0.004], 0x55585a);
        if *depth > 1. {
            noses.push([east, y]);
            noses.push([east - depth, y]);
        }
        east -= depth;
    }
    noses.push([east, base + rise]);
    let rail = south - 0.05;
    for u in [north - 0.01, rail] {
        for over in [0.62, 0.92] {
            for pair in noses.windows(2) {
                let end = |[e, y]: [f64; 2]| w.point([e, u], y + over);
                p.b.rod(Mat::STEEL, end(pair[0]), end(pair[1]), 0.022, 0xc4c8c9, 0.);
            }
        }
    }
    for e in js::upto(east + 0.5, foot, 2.) {
        let y = noses.windows(2).find(|n| e <= n[0][0] && e >= n[1][0]).map_or(base, |n| n[0][1] + (n[1][1] - n[0][1]) * (n[0][0] - e) / (n[0][0] - n[1][0]));
        p.block(Mat::STEEL, [e - 0.02, e + 0.02], w.from_mid(rail), 0.04, [y, y + 0.92], 0xb7bbbc);
    }
}

/// The shaft with two escalators and the stair on the side of Line 9.
fn climb(w: &Way) {
    let p = w.0;
    escalators(p, START, 0., &[w.from_mid(15.1), w.from_mid(16.9)], [2.4, 2.5], RISE);
    stair(w, FOOT, [12.25, 14.1], 0., RISE, &treads());
    // Walls of the shaft. The one towards the hall ends at the landing.
    w.wall([WEST, -139.], SHAFT[1] + 0.04, 1., [0., TOP]);
    w.wall([WELL[0], -139.1], SHAFT[0], -1., [0., RISE]);
    w.wall([-151.7, -139.1], SHAFT[0], -1., [RISE, TOP]);
    w.cross([WELL[0] - 0.2, WELL[0]], SHAFT, [0., RISE - 0.3]);
    // The ceiling follows the steps until it meets the wall of the landing.
    let (low, high) = ([-139., CEILING], [WELL[1], CEILING + (-139. - WELL[1]) * tilted()]);
    let at = |t: f64, u: f64, y: f64| {
        let k = low.map(|v| v * (1. - t));
        w.point([k[0] + high[0] * t, u], k[1] + high[1] * t + y)
    };
    p.b.quad(Mat::LIGHT, at(0., SHAFT[0], 0.), at(1., SHAFT[0], 0.), at(1., SHAFT[1], 0.), at(0., SHAFT[1], 0.), SOFFIT, 1.8);
    for i in 0..5 {
        let t = 0.08 + f64::from(i) * 0.2;
        for (from, to) in [(12.7, 14.7), (15.3, 17.3)] {
            p.b.quad(Mat::STRIP, at(t, from, -0.02), at(t + 0.025, from, -0.02), at(t + 0.025, to, -0.02), at(t, to, -0.02), 0xfcfdf8, 1.);
        }
    }
    w.cross([WELL[1], WELL[1] + 0.2], [SHAFT[0] - 0.2, SHAFT[1]], [high[1] - 0.02, TOP]);
}

/// Over the hall: from the head of the steps around to the east.
fn landing(w: &Way) {
    let p = w.0;
    let (north, south) = (5.97, 10.77);
    // North of here is the stair of the platform where no train stops.
    let shut = 5.1;
    w.floor([WEST, WELL[0]], [north, SHAFT[1]], RISE);
    w.floor([WEST, -164.6], [shut, north], RISE);
    w.floor([WELL[0], -161.4], [SHAFT[0], 14.2], RISE);
    w.floor([WELL[0], -158.29], [14.2, SHAFT[1]], RISE);
    w.floor([WELL[0], -151.7], [north, SHAFT[0]], RISE);
    w.floor([-151.7, -146.5], [north, south], RISE);
    let fan = [[-146.5, north], MOUTH[0], MOUTH[1], [-146.5, south]];
    w.sheet(PAVING, fan, RISE, STONE, PAVING_PITCH);
    w.ceiling([WEST, WELL[1]], [shut, SHAFT[1]], TOP);
    w.ceiling([WELL[1], -146.5], [north, south], TOP);
    w.sheet(Mat::LIGHT, fan, TOP, SOFFIT, 1.8);
    w.lamps([WEST, -163.], &[7.5, 10., 13.4, 16.4], TOP);
    w.lamps([-162.4, -146.], &[8.4], TOP);
    w.lamps([-161.5, -151.5], &[14.9], TOP);
    w.lamps([-146., -138.6], &[6.6, 9.4], TOP);
    outlets(p, [WEST, -163.], &[8.75, 14.9], TOP);
    outlets(p, [-162.4, -146.5], &[9.7], TOP);

    let height = [RISE, TOP];
    lined(w, [-164.6, -146.5], north, 1., height);
    lift(w, north, RISE);
    w.cross([-164.6, -164.4], [shut, north], height);
    lined(w, [-151.7, MOUTH[1][0]], south, -1., height);
    w.cross([-151.7, -151.5], [south, SHAFT[0]], height);
    w.beam(Mat::BASE, [-146.5, north - 0.1], [MOUTH[0][0], MOUTH[0][1] - 0.1], 0.2, height, 0xe2e4e3);
    w.beam(Mat::BASE, [-146.5, north + 0.01], [MOUTH[0][0], MOUTH[0][1] + 0.01], 0.02, [RISE, RISE + 0.15], 0x3a3e41);
    w.cross([WEST - 0.2, WEST], [shut, SHAFT[1]], height);
    shutter(p, [WEST, -164.6], w.from_mid(shut), -1., height);
    // Between the way back and the well.
    for run in [[-164.4, -161.2], [-158.7, -154.3]] {
        p.block(Mat::BASE, run, w.from_mid(11.7), 0.8, height, 0xdfe1e0);
        p.block(Mat::BASE, run, w.from_mid(11.7), 0.84, [RISE, RISE + 0.15], 0x3a3e41);
    }
    for run in [[-161.2, -158.7], [-154.3, -151.7]] {
        p.rail(run, w.from_mid(12.05), RISE);
    }
    hang_sized(p, -165.8, w.from_mid(14.6), RISE + 2.3, TOP, 4.6, Some(Board::Turn), Some(Board::Back));
    hang_sized(p, -149., w.from_mid(8.37), RISE + 2.3, TOP, 4.4, Some(Board::Back), Some(Board::FiveEast));
}

const FIVE: Mat = mat("gimpo-line-five-board");
const SANS: Stack = &["sans-serif"];
/// The board over the platform of Line 5: photograph 18777.
fn board(ctx: &Pen, w: f64, h: f64) {
    ctx.set_fill_style(css("#f4f5f3"));
    ctx.fill_rect(0., 0., w, h);
    ctx.set_stroke_style(css("#24262a"));
    ctx.set_line_width(12.);
    ctx.begin_path();
    // Ahead, for either direction.
    for (i, (x, y)) in [(95., 148.), (95., 38.), (55., 78.), (95., 38.), (135., 78.)].into_iter().enumerate() {
        if i == 0 || i == 2 { ctx.move_to(x, y) } else { ctx.line_to(x, y) }
    }
    ctx.stroke();
    ctx.set_text_baseline(Baseline::Middle);
    let fields = [
        ("공항", "#1b8fd6", "서울역", "인천국제공항", 400.),
        ("9", "#a5814f", "개화", "중앙보훈병원", 400.),
        ("서해", "#5f9f45", "일산", "원시", 290.),
        (operators::badge(Operator::Gimpo), "#a07a52", "사우", "양촌", 290.),
    ];
    let mut left = 190.;
    for (name, color, up, down, wide) in fields {
        ctx.set_fill_style(css(color));
        ctx.fill_rect(left, 0., wide, h);
        ctx.set_fill_style(css("#ffffff"));
        ctx.begin_path();
        ctx.arc(left + 74., h / 2., 54., 0., PI * 2.);
        ctx.fill();
        ctx.set_fill_style(css(color));
        ctx.set_text_align(Align::Center);
        ctx.set_font(Font::new(SANS, 700, if name.chars().count() > 1 { 40. } else { 78. }));
        ctx.fill_text(name, left + 74., h / 2. + 3., 92.);
        ctx.set_fill_style(css("#ffffff"));
        ctx.set_text_align(Align::Left);
        ctx.set_font(Font::new(SANS, 700, 46.));
        ctx.fill_text(up, left + 146., 58., wide - 160.);
        ctx.fill_text(down, left + 146., 122., wide - 160.);
        left += wide;
    }
    ctx.set_fill_style(css("#24262a"));
    ctx.set_font(Font::new(SANS, 700, 62.));
    ctx.fill_text("갈아타는 곳", left + 30., 68., w - left - 50.);
    ctx.set_font(Font::new(SANS, 400, 34.));
    ctx.fill_text("Transfer", left + 30., 130., w - left - 50.);
}

/// One platform of Line 5 and the opening in its wall.
pub struct Five {
    wall: [f64; 9],
    edge: [f64; 9],
    columns: &'static [[f64; 2]],
    /// Both ends of the mouth and its pier, across.
    mouth: [f64; 2],
    pier: ([f64; 2], [f64; 2]),
    /// Where the boards hang, clear of the columns.
    boards: [f64; 2],
    /// 1 where the wall is west of the track.
    s: f64,
}
const WEST_SIDE: Five = Five { wall: WALL, edge: EDGE, columns: &COLUMNS, mouth: [2.8, 10.77], pier: ([-138., -136.4], [6.3, 7.5]), boards: [0.6, 12.6], s: 1. };
/// Away from its mouth the wall of the other platform is not on the plan. It is
/// taken to run beside the edge, 7.7 m from it, as it does there.
pub const EAST_SIDE: Five = Five {
    wall: [-122.4, -121.28, -120.16, -119.4, -118.4, -115.13, -113.71, -112.03, -110.46],
    edge: [-130.1, -128.98, -127.86, -126.92, -126.29, -122.83, -121.41, -119.73, -118.16],
    columns: &[[-124.6, -15.4], [-123.2, -10.7], [-121.7, -6.], [-120.1, -1.3]],
    mouth: [-13.2, -5.6],
    pier: ([-118.3, -116.1], [-10.15, -8.6]),
    boards: [-14.5, -3.7],
    s: -1.,
};

/// A platform of Line 5 on either side of the mouth.
pub fn line_five(w: &Way, five: &Five) {
    let s = five.s;
    let p = w.0;
    let b = p.b;
    let ends = [ACROSS[0], ACROSS[8]];
    let y = [RISE, TOP + 0.2];
    let wall_at = |u: f64| [along(&five.wall, u), u];
    // `t` metres from the edge of the platform towards the wall.
    let inward = |u: f64, t: f64| [along(&five.edge, u) - s * t, u];
    // Pieces short enough for the curve, with a joint at both posts of the mouth.
    let mut cuts: Vec<f64> = ACROSS.into_iter().chain(five.mouth).collect();
    cuts.sort_by(f64::total_cmp);
    for pair in cuts.windows(2) {
        let [a, z] = [pair[0], pair[1]];
        w.sheet(PAVING, [wall_at(a), wall_at(z), inward(z, 0.), inward(a, 0.)], RISE, 0xc0b3a0, PAVING_PITCH);
        w.sheet(Mat::LIGHT, [wall_at(a), wall_at(z), inward(z, -0.4), inward(a, -0.4)], y[1], 0xb8bab1, 1.2);
        // Panels as in gimpo_ceiling.rs, along the curve.
        for t in [0.8, 3.2, 4.4, 6.8] {
            w.beam(Mat::BASE, inward(a, t), inward(z, t), 0.014, [y[1] - 0.006, y[1] + 0.01], JOINT);
        }
        for u in js::upto(js::ceil(a / 2.4) * 2.4, z - 0.01, 2.4) {
            w.beam(Mat::BASE, inward(u, 0.1), wall_at(u), 0.014, [y[1] - 0.006, y[1] + 0.01], JOINT);
        }
        w.sheet(Mat::RIBS, [inward(a, 0.95), inward(z, 0.95), inward(z, 0.65), inward(a, 0.65)], RISE + 0.008, 0xe3b93a, 0.3);
        for t in [2., 5.6] {
            w.beam(Mat::LIGHT, inward(a, t), inward(z, t), 0.42, [y[1] - 0.12, y[1]], 0x9a9e9f);
            // Two tubes side by side.
            for o in [-0.09, 0.09] {
                w.beam(Mat::STRIP, inward(a, t + o), inward(z, t + o), 0.1, [y[1] - 0.145, y[1] - 0.12], 0xfcfdf8);
            }
        }
        let open = a >= five.mouth[0] - 1e-9 && z <= five.mouth[1] + 1e-9;
        let back = |u: f64| [along(&five.wall, u) - s * 0.1, u];
        if open {
            w.beam(Mat::BASE, back(a), back(z), 0.24, [RISE + 2.45, y[1]], 0xe9ebe8);
        } else {
            w.beam(Mat::BASE, back(a), back(z), 0.2, y, 0xe9ebe8);
            // Pale blue panels with a purple band over them: photograph 29520.
            let face = |u: f64| [along(&five.wall, u) + s * 0.015, u];
            w.beam(Mat::PAINT, face(a), face(z), 0.03, [RISE + 0.18, y[1]], BLUE);
            w.beam(Mat::PAINT, face(a), face(z), 0.036, [RISE + 2.12, RISE + 2.3], BAND);
            w.beam(Mat::STEEL, face(a), face(z), 0.04, [RISE, RISE + 0.18], 0x9a9ea0);
            for h in [0.72, 1.42] {
                w.beam(Mat::RUBBER, face(a), face(z), 0.034, [RISE + h, RISE + h + 0.01], 0x6f979e);
            }
            for u in js::upto(a + 0.9, z - 0.2, 0.9) {
                w.beam(Mat::RUBBER, face(u), face(u + 0.01), 0.034, [RISE + 0.18, RISE + 2.12], 0x6f979e);
            }
        }
        // White box over the doors.
        w.beam(Mat::PAINT, inward(a, 0.), inward(z, 0.), 0.34, [RISE + 2.2, RISE + 2.78], 0xeef0ee);
        w.beam(Mat::PAINT, inward(a, 0.18), inward(z, 0.18), 0.02, [RISE + 2.24, RISE + 2.32], 0x8a55b5);
        w.beam(Mat::BASE, inward(a, 0.), inward(z, 0.), 0.2, [RISE + 2.78, y[1]], 0xc9ccca);
        w.beam(Mat::STEEL, inward(a, 0.), inward(z, 0.), 0.16, [RISE, RISE + 0.12], 0x8d9295);
    }
    // Panes of the doors, a pair of leaves and the emergency panes beside them.
    let count = js::floor((ends[1] - ends[0]) / 1.16);
    let step = (ends[1] - ends[0]) / count;
    for i in js::range(0., count) {
        let (a, z) = (ends[0] + i * step, ends[0] + (i + 1.) * step);
        w.beam(Mat::GLASS, inward(a, 0.), inward(z, 0.), 0.03, [RISE + 0.12, RISE + 2.2], 0x46525a);
        w.beam(Mat::RUBBER, inward(a, 0.03), inward(z, 0.03), 0.02, [RISE + 0.12, RISE + 0.3], 0x23272a);
        // The dark frame of each pane.
        w.beam(Mat::PAINT, inward(a, 0.02), inward(z, 0.02), 0.05, [RISE + 2.06, RISE + 2.2], 0x25292c);
        for u in [a + 0.08, z - 0.05] {
            w.beam(Mat::PAINT, inward(u - 0.035, 0.02), inward(u + 0.035, 0.02), 0.05, [RISE + 0.12, RISE + 2.06], 0x25292c);
        }
        let post = |u: f64, wide: f64| w.beam(Mat::STEEL, inward(u - wide / 2., 0.), inward(u + wide / 2., 0.), 0.12, [RISE, RISE + 2.2], 0xc6cacb);
        post(a, if i % 2. == 0. { 0.16 } else { 0.05 });
        if i % 4. == 0. {
            w.beam(Mat::PAINT, inward(a + 0.3, 0.05), inward(z - 0.3, 0.05), 0.012, [RISE + 1.28, RISE + 1.4], 0xe0b42c);
        }
    }
    for [east, u] in five.columns.iter().copied().filter(|c| c[1] > ends[0] + 0.7 && c[1] < ends[1] - 0.2) {
        let (d, x) = (p.at(east), (p.x)(u));
        let f = p.floor;
        b.pole(Mat::PAINT, d, x, f + (y[0] + y[1]) / 2., 0.6, y[1] - y[0], 0xe8ebea);
        b.pole(Mat::STEEL, d, x, f + RISE + 0.08, 0.612, 0.16, 0x8f9496);
        for k in 1..4 {
            b.pole(Mat::RUBBER, d, x, f + RISE + 0.16 + f64::from(k) * 0.72, 0.603, 0.012, 0x4b5154);
        }
    }
    // The pier in the middle of the mouth.
    let (run, [from, to]) = five.pier;
    let pier = w.from_mid((from + to) / 2.);
    p.block(Mat::BASE, run, pier, to - from, y, 0xe2e4e3);
    p.block(Mat::BASE, [run[0] - 0.02, run[1] + 0.02], pier, to - from + 0.04, [RISE, RISE + 0.15], 0x3a3e41);
    let front = if s > 0. { [run[1], run[0]] } else { run };
    mouth(w, front, [from, to], s, five.mouth.map(wall_at));
    // The plan ends here, the platform does not.
    for (u, s) in [(ends[0], -1.), (ends[1], 1.)] {
        let (from, to) = (wall_at(u)[0], inward(u, 0.)[0]);
        shutter(p, [js::min(from, to), js::max(from, to)], w.from_mid(u), s, y);
    }
    if !b.kit.has(FIVE) {
        b.kit.sign("gimpo-line-five-board", &Arc::new(canvas_map(1900., 180., board)), 1.02);
    }
    b.own_sign(FIVE);
    // Across the platform on both sides of the mouth, for those who walk there.
    for (u, s) in [(five.boards[0], 1.), (five.boards[1], -1.)] {
        let (a, z) = (inward(u, 6.1), inward(u, 1.4));
        let mid = [(a[0] + z[0]) / 2., u];
        w.beam(Mat::RUBBER, a, z, 0.14, [RISE + 2.22, RISE + 2.71], 0x2a2d31);
        for t in [2.4, 5.] {
            w.beam(Mat::STEEL, inward(u, t + 0.02), inward(u, t - 0.02), 0.04, [RISE + 2.71, y[1]], 0x8c9194);
        }
        let (c, q) = (w.point(mid, RISE + 2.465), w.point([mid[0], u + s], RISE + 2.465));
        // The reader stands on the side away from the mouth and looks along `s`.
        let (nx, nz) = (c.x - q.x, c.z - q.z);
        let r = (nx * nx + nz * nz).sqrt();
        let (nx, nz) = (nx / r, nz / r);
        let half = 2.3;
        // Right of whoever looks against the normal.
        let (rx, rz) = (nz, -nx);
        let at = |side: f64, up: f64| v3(c.x + nx * 0.078 + rx * side * half, c.y + up * 0.218, c.z + nz * 0.078 + rz * side * half);
        b.quad_uv(FIVE, [(at(-1., -1.), [0., 0.]), (at(1., -1.), [1., 0.]), (at(1., 1.), [1., 1.]), (at(-1., 1.), [0., 1.])], WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_steps_reach_the_landing() {
        let treads = treads();
        // 65 or 66 risers on the plan.
        assert_eq!(treads.len(), 65);
        let head = FOOT - treads.iter().sum::<f64>();
        assert!((head - -161.4).abs() < 0.1, "{head}");
        let end = START - RISE / tilted();
        assert!((end - -158.29).abs() < 0.02, "{end}");
        // A person on the steps has room for the head under the sloping ceiling.
        let mut east = FOOT;
        for (i, depth) in treads.iter().enumerate() {
            let y = (i as f64 + 1.) * RISE / 66.;
            for e in [east, east - depth] {
                if e <= -139. && e > WELL[1] {
                    let over = CEILING + (-139. - e) * tilted() - y;
                    assert!(over > 2.2, "{e}: {over}");
                }
            }
            east -= depth;
        }
    }
    #[test]
    fn the_platform_of_line_five_is_wide_enough() {
        for u in ACROSS {
            let wide = along(&EDGE, u) - along(&WALL, u);
            assert!((7.3..8.3).contains(&wide), "{u}: {wide}");
        }
        for [east, u] in &COLUMNS[1..] {
            assert!(*east > along(&WALL, *u) + 1.5 && *east < along(&EDGE, *u) - 1.5, "{u}");
        }
        // The mouth lies in the wall.
        for [east, u] in MOUTH {
            assert!((east - along(&WALL, u)).abs() < 0.3, "{u}");
        }
    }
}

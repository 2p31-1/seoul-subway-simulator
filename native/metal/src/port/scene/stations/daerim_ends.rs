//! 대림(7호선) 두 승강장의 남구로 쪽 끝에 있는 계단.
//!
//! 끝 벽 자리가 트이고, 벽 쪽 보통 계단과 선로 쪽 에스컬레이터 두 줄이 나란히 남구로 쪽으로 오른다. 신풍 방면은
//! 47899~47909와 52075~52082, 남구로 방면은 위의 어귀(51187~51190, 52062, 52063)에서 보았다. 남구로 방면의
//! 발치를 본 사진은 없어 마주 보는 쪽과 같다고 둔다. 너비, 발치까지의 거리, 위의 계단참은 추정이다. 실제로는 위에서
//! 긴 복도가 가운데 대합실로 이어지지만 그 복도는 짓지 않고 계단참을 벽으로 닫는다.
use super::escalator_gates::{Gates, Posts, keep_right};
use super::floor_print::{PRINT, SHEET};
use super::moving_stairs::{Climb, Rig};
use super::platform_form::{GREEN_SIDE, LIFT_WIDTH};
use crate::course::{Course, Platform};
use crate::geom::Color;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;

const RISE: f64 = 0.157;
const RUN: f64 = 0.292;
/// 끝 벽에서 첫 단까지와 위 계단참의 길이.
const FOOT: f64 = 4.5;
const LANDING: f64 = 4.;
/// 선로 쪽 벽의 안쪽 면. 굴 어귀의 기둥이 -3.91 m까지 나온다.
const TRACK: f64 = -4.15;
const THICK: f64 = 0.28;
const WALL: u32 = 0xdcc3b2;
const DADO: u32 = 0xc8cccf;

/// 계단이 있는 끝이 거리가 느는 쪽이면 1, 주는 쪽이면 -1.
pub fn way(c: &Course, st: &Platform) -> Option<f64> {
    if WEB_LOOK || c.line.code != "K7" || st.stop.code != "744" || st.side > 0. {
        return None;
    }
    let ahead = c.stations.get(st.index + 1).is_some_and(|next| next.stop.name == "남구로");
    Some(if ahead { 1. } else { -1. })
}

/// 승강장의 끝. 가로 자리는 타는 쪽 승강장의 것이고, 건너편은 두 선로의 가운데에 대고 뒤집는다.
pub struct End {
    pub d: f64,
    pub out: f64,
    pub wall: f64,
    pub edge: f64,
    pub gap: f64,
    pub floor: f64,
    pub top: f64,
    /// 바닥에서 승강장 천장까지.
    pub ceiling: f64,
    pub count: f64,
    pub yellow: Color,
    pub exit: Mat,
    pub ad: Mat,
}

pub fn build(b: &Batch, e: &End, far: bool) {
    let &End { d, out, wall, edge, gap, floor: f, top, ceiling, count, yellow, exit, ad } = e;
    let x = |q: f64| if far { gap - q } else { q };
    let at = |t: f64| d + out * t;
    let (run, rise) = (count * RUN, count * RISE);
    let long = FOOT + run + LANDING;
    // 바닥과 단의 코를 잇는 선.
    let line = |t: f64| (t - FOOT).clamp(0., run) * RISE / RUN;
    let (middle, wide) = ((wall + TRACK) / 2., TRACK - wall);
    let slope = js::atan(RISE / RUN);
    let sloped = js::hypot(&[run, rise]);

    // 끝 벽에서 남는 것은 선로 쪽 조각과 천장 위다.
    b.box_(Mat::CEMENT, d, x((TRACK - edge) / 2.), (top + f) / 2., -edge - TRACK, top - f + 0.25, THICK, 0xa4a8a7);
    let head = top + 0.125 - f - ceiling;
    b.box_(Mat::CEMENT, d, x(middle), f + ceiling + head / 2., wide, head, THICK, 0xa4a8a7);

    b.box_(Mat::GRANITE, at(FOOT / 2.), x(middle), f - 0.15, wide, 0.3, FOOT, 0xd2d4cc);
    b.box_(Mat::GRANITE, at(long - LANDING / 2.), x(middle), f + rise - 0.15, wide, 0.3, LANDING, 0xd2d4cc);

    // 벽은 네 단마다 끊어 비탈 천장까지 세운다.
    let parts = js::ceil(long / (4. * RUN));
    let part = long / parts;
    for (q, from) in [(wall - 0.1, 0.), (TRACK + 0.1, THICK / 2.)] {
        for j in js::range(0., parts) {
            let (u, v) = (js::max(from, j * part), (j + 1.) * part);
            let (low, high) = (line(u) - 0.3, ceiling + line(v) + 0.1);
            b.box_(Mat::PAINT, at((u + v) / 2.), x(q), f + (low + high) / 2., 0.2, high - low, v - u, WALL);
        }
    }
    b.box_(Mat::PAINT, at(long + 0.1), x(middle), f + rise + ceiling / 2. - 0.1, wide + 0.4, ceiling + 0.4, 0.2, WALL);

    // 천장과 등.
    for (t, l, h) in [(FOOT / 2., FOOT, 0.), (long - LANDING / 2., LANDING, rise)] {
        b.box_(Mat::PAINT, at(t), x(middle), f + ceiling + h + 0.1, wide + 0.4, 0.2, l, 0xd9dad6);
    }
    let mid = FOOT + run / 2.;
    b.box_r(Mat::PAINT, at(mid), x(middle), f + ceiling + rise / 2. + 0.1 / js::cos(slope), wide + 0.4, 0.2, sloped + 0.1, 0xd9dad6, 0., out * slope, 0.);
    for q in [wall + wide * 0.27, wall + wide * 0.73] {
        b.box_r(Mat::LIGHT, at(mid), x(q), f + ceiling + rise / 2. - 0.03, 0.14, 0.04, sloped - 1., 0xfff3dc, 0., out * slope, 0.);
        for (t, h) in [(FOOT / 2., 0.), (long - LANDING / 2., rise)] {
            b.box_(Mat::LIGHT, at(t), x(q), f + ceiling + h - 0.03, 0.14, 0.04, 3., 0xfff3dc);
        }
    }

    // 돌로 댄 아래벽과 천장 밑의 두 색 띠.
    let rig = Rig { b, at: &|t, q, h| b.coord(at(t), x(q), f + h) };
    let proud = 0.012 + b.print_gap(d);
    for (q, from) in [(wall + proud, 0.), (TRACK - proud, THICK / 2.)] {
        for [u, v] in [[from, FOOT], [FOOT, FOOT + run], [FOOT + run, long]] {
            let eye = b.coord(at((u + v) / 2.), x(middle), f + line((u + v) / 2.) + 1.5);
            let strip = |key: Mat, low: f64, high: f64, color: u32| {
                let p = |t: f64, h: f64| (rig.at)(t, q, line(t) + h);
                rig.quad_to(key, [p(u, low), p(v, low), p(v, high), p(u, high)], eye, color);
            };
            strip(Mat::GRANITE, 0., 1.5, DADO);
            strip(Mat::PAINT, ceiling - 0.56, ceiling - 0.4, 0x5f7f4e);
            strip(Mat::PAINT, ceiling - 0.36, ceiling - 0.2, 0x9a9a55);
        }
    }
    let back = [(wall, 0.), (TRACK, 0.), (TRACK, 1.5), (wall, 1.5)].map(|(q, h)| (rig.at)(long - proud, q, rise + h));
    rig.quad_to(Mat::GRANITE, back, (rig.at)(long - 2., middle, rise + 1.), DADO);

    // 벽 쪽의 보통 계단.
    let stairs = js::min(2.4, wide - 2. * LIFT_WIDTH - 0.1);
    let q = wall + stairs / 2.;
    for j in js::range(0., count) {
        let (t, h) = (FOOT + (j + 0.5) * RUN, (j + 1.) * RISE);
        b.box_(Mat::BASE, at(t), x(q), f + h / 2., stairs, h, RUN + 0.002, 0xb5b1a8);
        b.box_(Mat::STEEL, at(t - RUN / 2. + 0.024), x(q), f + h, stairs, 0.014, 0.048, 0xc0b9aa);
    }
    for rail in [wall + 0.09, wall + stairs - 0.05] {
        b.rod(Mat::STEEL, (rig.at)(FOOT, rail, 0.88), (rig.at)(FOOT + run, rail, rise + 0.88), 0.022, 0xc9cbca, 0.);
    }
    b.box_(Mat::BUMPS, at(FOOT - 0.45), x(q), f + 0.012, stairs, 0.02, 0.6, yellow);

    // 선로 쪽의 에스컬레이터 두 줄.
    let lanes = [0.5, 1.5].map(|k| x(wall + stairs + k * LIFT_WIDTH));
    let climb = Climb { b, d: at(FOOT), way: out, f, steps: count, run: RUN, rise: RISE, drift: 0., crest: true };
    let half = LIFT_WIDTH / 2. - 0.09;
    for lane in lanes {
        climb.lane(lane, 0.94);
        for o in [-1., 1.] {
            climb.side(lane + o * half, GREEN_SIDE);
        }
    }
    // 단 밑과 벽 사이로 속이 보이지 않게 채운다. 두 단씩 묶어 걸을 수 있는 단으로 세지 않게 한다.
    let body = [wall + stairs, TRACK];
    for j in js::upto(2., count, 2.) {
        let h = (j + 1.) * RISE - 0.26;
        b.box_(Mat::CEMENT, at(FOOT + (j + 1.) * RUN), x((body[0] + body[1]) / 2.), f + h / 2., body[1] - body[0], h, 2. * RUN, 0x8a8c8b);
    }
    let edge_of = body[0] + 2. * LIFT_WIDTH - 0.02;
    if TRACK - edge_of > 0.03 {
        let (q, w) = ((edge_of + TRACK) / 2., TRACK - edge_of);
        b.box_r(Mat::STEEL, at(mid), x(q), f + rise / 2. + 0.02, w, 0.3, sloped, 0xb4b8b9, 0., out * slope, 0.);
    }
    let level = Rig { b, at: &|t, q, h| b.coord(at(FOOT + t), q, f + h) };
    let order = keep_right(&level, &lanes);
    Gates { posts: Posts::White, lanes: &order, half, outer: half, before: [1.75, 0.], print: 0.5, lift: SHEET - PRINT, studs: false }.foot(&level);

    // 발치 위의 안내판과 계단참 끝 벽의 안내판. 둘 다 오르는 사람을 본다.
    let yaw = if out > 0. { 0. } else { js::PI };
    let sign = |t: f64, h: f64| {
        b.box_(Mat::RUBBER, at(t), x(middle), f + h, 2.43, 0.56, 0.14, 0x22252a);
        b.plate(exit, at(t), x(middle), f + h, 2.33, 0.51, yaw, 0.076 + b.print_gap(d), WHITE);
    };
    sign(FOOT - 0.6, 2.93);
    sign(long - 0.08, rise + 2.2);
    for o in [-0.8, 0.8] {
        b.box_(Mat::STEEL, at(FOOT - 0.6), x(middle + o), f + (3.21 + ceiling) / 2., 0.04, js::max(0.02, ceiling - 3.21), 0.04, 0x8a8c8b);
    }
    // 발치 앞의 선로 쪽 벽에는 광고판이 걸려 있다.
    let turn = if far { js::PI / 2. } else { -js::PI / 2. };
    b.box_(Mat::STEEL, at(1.5), x(TRACK - 0.05), f + 1.6, 0.1, 1.59, 1.59, 0x565d64);
    b.face(ad, at(1.5), x(TRACK - 0.112 - b.print_gap(d)), f + 1.6, 1.47, 1.47, turn, tint(0xffffff, 0.69), 0.);
}

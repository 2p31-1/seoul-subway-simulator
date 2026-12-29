//! 가능(109)의 서쪽 정면. 사진 31609와 37565에서 읽었다.
//!
//! 흰 판의 높은 벽이 굵은 둥근 기둥 줄의 앞면까지 나와 있고, 기둥 줄은 평평한 천장 밑으로 들어가 있다. 1번 출구의 파란 띠가
//! 기둥 위에 걸린다. 바깥은 좁은 길이다. 사진에 고가는 보이지 않는다. 지도에서 승강장과 길 사이를 교외선의 고가 두 줄이 지나므로,
//! 위는 고가 바깥의 얇은 벽으로, 아래는 고가 밑으로 들어간 기둥 칸으로 본다. 벽의 자리, 칸의 깊이, 높이, 기둥의 굵기와 간격은 추정이다.
use super::street_face::{StreetFace, drum_post, entrance_board};
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const WHITE_PANEL: u32 = 0xdcdad2;
const JOINT: u32 = 0x9c9b95;
/// 레일에서 잰 천장의 윗면과 벽의 꼭대기. 고가 기둥의 머리는 레일 밑 2.11 m까지 내려온다.
const CEILING: f64 = -2.6;
const TOP: f64 = 3.1;
/// 바깥 고가의 기둥 뒤, 안쪽 고가의 기둥 앞에 유리가 선다.
const DEEP: f64 = 5.;
/// 정차점에서 서울 쪽으로 1번 출구까지(subway-entrances.json). 그 앞이 기둥 사이의 한가운데다.
pub const EXIT: f64 = 5.8;
const PITCH: f64 = 6.35;
const POST: f64 = 0.7;

/// 두 본선의 가운데에서 벽의 앞면까지. `a`는 정차점에서 서울 쪽으로 잰 거리다. 바깥 고가의 상판(가운데에서 18.9~20.7 m까지)과
/// 길의 안쪽 가장자리(+52 m부터 남쪽에서 21.9~22.8 m) 사이를, 북쪽으로 갈수록 벌어지는 고가를 따라 지난다.
pub fn wall(a: f64) -> f64 {
    20.835 - 0.0105 * a
}

/// `axis`는 벽의 앞면, `s`는 그 바깥쪽이다. `from`과 `to`는 `wall`의 `a`로 잰다.
pub fn ganeung_front(f: &StreetFace, axis: &dyn Fn(f64) -> f64, s: f64, [from, to]: [f64; 2], pillar: Mat) {
    let b = f.b;
    // 벽은 선로와 조금 비스듬하다. 긴 것은 상자로 나누지 않고 이어서 뜬다. 높이는 레일에서 잰다.
    let run = |key: Mat, [a, z]: [f64; 2], [u, v]: [f64; 2], [low, high]: [f64; 2], color: u32| {
        let (p, q) = (f.along(a), f.along(z));
        let line = [P(s * u, low), P(s * u, high), P(s * v, high), P(s * v, low), P(s * u, low)];
        b.sweep_with(key, js::min(p, q), js::max(p, q), &line, color, 2.4, 6., Sweep { shift: Some(axis), ..Default::default() });
    };
    let above = |y: f64| y - f.level;
    let (low, soffit, top) = (-1.2, above(CEILING - 0.1), above(TOP));
    // 고가 옆의 얇은 벽과 판의 이음매.
    run(PANEL, [from, to], [-0.3, 0.], [CEILING - 0.1, TOP], WHITE_PANEL);
    for y in js::upto(CEILING + 1.2, TOP - 0.2, 1.2) {
        run(Mat::BASE, [from, to], [0., 0.012], [y - 0.015, y + 0.015], JOINT);
    }
    for a in js::upto(from + 2.4, to - 0.5, 2.4) {
        f.box_(Mat::BASE, a, 0., (soffit + top) / 2., 0.03, top - soffit, 0.032, JOINT);
    }
    for a in [from, to] {
        f.quad(PANEL, [[a, -0.3, soffit], [a, 0., soffit], [a, 0., top], [a, -0.3, top]], WHITE_PANEL, 2.4);
    }
    run(Mat::BASE, [from, to], [-0.34, 0.45], [TOP, TOP + 0.14], 0x5d7580);
    // 고가 밑의 기둥 칸: 천장, 유리, 두 끝, 바닥.
    run(Mat::CEMENT, [from, to], [-DEEP, -0.3], [CEILING - 0.1, CEILING], 0xd9d4c8);
    let foot = above(-7.6);
    run(f.glass(), [from, to], [-DEEP - 0.05, -DEEP], [-7.6, CEILING - 0.1], 0x39474a);
    for y in [0.1, 1.3, 2.5] {
        run(Mat::PAINT, [from, to], [-DEEP - 0.01, -DEEP + 0.07], [f.level + y - 0.03, f.level + y + 0.03], 0x9ba1a3);
    }
    let n = js::round((to - from) / 2.2);
    for i in js::through(0., n, 1.) {
        f.box_(Mat::PAINT, from + (to - from) * i / n, -DEEP + 0.03, (foot + soffit) / 2., 0.07, soffit - foot, 0.12, 0x9ba1a3);
    }
    f.doorway([EXIT - 1.5, EXIT + 1.5], -DEEP + 0.12, 2.5, 0x55595b);
    for [p, q] in [[from, from + 0.3], [to - 0.3, to]] {
        f.slab(PANEL, [p, q], [-DEEP, 0.], [foot, soffit], WHITE_PANEL);
    }
    let (n, across) = (js::round((to - from) / 3.), [-DEEP, -3., -1., 0.9]);
    for i in js::range(0., n) {
        let [p, q] = [i, i + 1.].map(|i| from + (to - from) * i / n);
        for pair in across.windows(2) {
            let at = |a: f64, v: f64| f.at(a, v, f.ground(a, v));
            b.floor_quad(Mat::TILE, [at(p, pair[0]), at(q, pair[0]), at(q, pair[1]), at(p, pair[1])], 0xbfb9ae, 1.2);
        }
    }
    // 1번 출구의 앞이 비도록 기둥을 그 양옆에서부터 센다.
    let first = EXIT + PITCH / 2.;
    for i in js::through(js::ceil((from + 1.2 - first) / PITCH), js::floor((to - 1.2 - first) / PITCH), 1.) {
        drum_post(f, first + i * PITCH, -POST - 0.04, [low, soffit], POST, 0xd4d3cd);
    }
    // 파란 띠는 출구의 남쪽 기둥에서 끝나고 번호가 그 끝에 있다.
    let end = first + POST;
    run(Mat::PAINT, [end - 14.8, end], [0., 0.1], [CEILING - 0.15, CEILING + 0.85], 0x1d4f9e);
    let board = entrance_board(b, "ganeung-way-in", &[], ["가능역", "Ganeung Station", ""], "1");
    let (a, y) = (end - 4.3, above(CEILING + 0.35));
    f.box_(Mat::PAINT, a, 0.12, y, 8.5, 1., 0.1, 0x1d4f9e);
    f.sign(board, a, 0.19, y, 8.3, 0.95);
    // 이름 기둥은 길이 없는 1번 출구 쪽 마당에 선다(37565). 자리는 추정이다.
    let (a, v) = (22.3, 2.4);
    let y = f.ground(a, v);
    f.box_(Mat::GRANITE, a, v, y + 0.12, 1.7, 0.3, 0.75, 0x8f8d88);
    f.box_(Mat::PAINT, a, v, y + 3., 1.24, 5.7, 0.4, 0x2c3a4c);
    f.sign(pillar, a, v + 0.22, y + 3.75, 1.06, 2.915);
}

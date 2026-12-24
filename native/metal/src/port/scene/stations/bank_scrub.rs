//! src/scene/stations/bank-scrub.ts
//!
//! 경강선 둑길 양옆의 덤불. 운전실 영상 y1SC3C0GhiI 1662–1686초, 2226–2253초,
//! 2424–2439초, 2796–2850초에서 자갈 턱 바로 바깥부터 이어진다. 빽빽한 정도와
//! 키는 영상에서 어림했다. 논 위 둑과 역 구내는 비워 둔다.
use super::road_boxes::{Kind, road_boxes};
use crate::course::Course;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, random};
use crate::scene::rail_ground::{bank_surface, rail_foot};
use crate::scene::seoul_facades::{FOLIAGE, tree};
use crate::scene::turnout::platform_end;
use crate::scene::verge::{barriers, verge_land};
use std::sync::Arc;

const PITCH: f64 = 1.9;
/// 역, 여주 쪽으로 잰 앞뒤 끝, 여주 방향 기준의 쪽(1은 오른쪽), 높이, 콘크리트 턱의 높이.
// 덤불로 덮인 깎은 비탈과 그 앞의 낮은 콘크리트 턱: 2232–2241초 왼쪽,
// 2832–2847초 양쪽. 1206–1212초 왼쪽은 턱 없이 산비탈이 바로 내려온다.
// 2022–2043초는 이천 앞, 2583–2616초는 부발과 세종대왕릉 사이의 두 육교 둘레,
// 2820–2840초는 세종대왕릉 뒤 두 상자 사이다. 2904–2931초는 그 뒤 굴을 나온
// 다음이다. 거리는 도로 상자와 굴 입구를 지나는 시각 사이에서 나누었고 높이는
// 전차선 기둥에 견준 추정이다.
type Cut = (&'static str, f64, f64, f64, f64, f64);
#[rustfmt::skip]
const CUTS: [Cut; 16] = [
    ("K414", 2185., 2450., -1., 13., 0.), ("K417", 2860., 3075., -1., 6.5, 0.9),
    ("K419", 1672., 1800., -1., 7., 0.9), ("K419", 1672., 1800., 1., 7.5, 0.9),
    ("K419", 3183., 3655., 1., 8.6, 0.9), ("K419", 3270., 3600., -1., 7.4, 0.9), ("K419", 3785., 3965., -1., 6., 0.),
    ("K416", 7140., 7545., -1., 7., 0.9), ("K416", 7140., 7545., 1., 8., 0.9),
    ("K418", 5400., 5690., -1., 6.6, 0.9), ("K418", 5400., 5690., 1., 6.6, 0.9),
    ("K418", 5815., 5935., 1., 5.5, 0.), ("K418", 6060., 6300., -1., 6.6, 0.9), ("K418", 6060., 6300., 1., 6.8, 0.9),
    ("K419", 1055., 1598., -1., 7.6, 0.9), ("K419", 1055., 1598., 1., 7.8, 0.9),
];
const FOOT: f64 = 5.15;
const BROW: f64 = 13.5;
#[derive(Clone, Copy)]
pub struct CutBank {
    pub a: f64,
    pub z: f64,
    pub side: f64,
    pub height: f64,
    pub curb: f64,
}
struct Banks(Vec<CutBank>);
pub fn cut_banks(c: &Course) -> Vec<CutBank> {
    if c.line.code != "Kh" {
        return vec![];
    }
    let one = |&(code, from, to, side, height, curb): &Cut| {
        let st = c.stations.iter().find(|s| s.stop.code == code).expect("경강선은 모든 역에 선다");
        let (p, q) = (st.d + c.dir * from, st.d + c.dir * to);
        let (mut a, mut z) = (js::min(p, q), js::max(p, q));
        // Stop at the mouth of the bore.
        while z > a && c.tunnel(z) {
            z -= 1.;
        }
        while a < z && c.tunnel(a) {
            a += 1.;
        }
        CutBank { a, z, side: side * c.dir, height, curb }
    };
    CUTS.iter().map(one).collect()
}
fn banks(c: &Course) -> Arc<Banks> {
    c.memo.get(|| Banks(cut_banks(c)))
}
/// Height of the cut slope at distance d and offset x from the outer rail axis.
fn cut_rise(c: &Course, d: f64, side: f64, offset: f64) -> Option<f64> {
    let banks = banks(c);
    let cut = banks.0.iter().find(|r| r.side == side && d > r.a && d < r.z)?;
    if offset < FOOT {
        return None;
    }
    let ease = |v: f64| {
        let t = js::min(1., js::max(0., v / 32.));
        t * t * (3. - 2. * t)
    };
    let open = |q: f64| if c.tunnel(q) { 1. } else { 0. };
    let f = js::max(open(cut.a - 3.), ease(d - cut.a)) * js::max(open(cut.z + 3.), ease(cut.z - d));
    Some(
        cut.curb * js::min(1., f * 3.) - (if cut.curb != 0. { 0. } else { 0.45 })
            + (cut.height * (0.94 + 0.06 * js::sin(d * 0.09)) - cut.curb) * f * js::min(1., (offset - FOOT) / (BROW - FOOT)),
    )
}
type Axis<'a> = &'a dyn Fn(f64) -> f64;
fn cut_slope(b: &Batch, a: f64, z: f64, side: f64, axis: Axis) {
    let c = &*b.course;
    for cut in &banks(c).0 {
        let u = js::max(a, cut.a + 0.1);
        let v = js::min(z, cut.z - 0.1);
        if cut.side != side || v - u < 0.1 {
            continue;
        }
        let n = js::ceil((v - u) / 6.);
        let green = bank_surface(b);
        let flip = side * c.layout_sign(u) < 0.;
        let at = |d: f64, x: f64, y: f64| b.coord(d, axis(d) + side * x, y);
        for i in js::range(0., n) {
            let d = u + (v - u) * i / n;
            let e = u + (v - u) * (i + 1.) / n;
            let face = |key: Mat, x: f64, h: Axis, w: f64, k: Axis, color: u32, tile: f64| {
                let mut q = [at(d, x, h(d)), at(e, x, h(e)), at(e, w, k(e)), at(d, w, k(d))];
                if flip {
                    q.reverse();
                }
                b.quad(key, q[0], q[1], q[2], q[3], color, tile);
            };
            let rise = |x: f64| move |q: f64| cut_rise(c, q, side, x).unwrap_or(0.);
            if cut.curb != 0. {
                face(Mat::CEMENT, FOOT - 0.3, &|_| -1.6, FOOT - 0.3, &rise(FOOT), 0xbfc6ca, 2.5);
                face(Mat::CEMENT, FOOT - 0.3, &rise(FOOT), FOOT, &rise(FOOT), 0xcbd2d5, 2.5);
            }
            face(green, FOOT, &rise(FOOT), 9.3, &rise(9.3), 0xe2e0c4, 23.);
            face(green, 9.3, &rise(9.3), BROW, &rise(BROW), 0xe2e0c4, 23.);
            face(green, BROW, &rise(BROW), 20., &rise(BROW), 0xffffff, 23.);
            face(green, 20., &rise(BROW), 42., &|_| -4., 0xffffff, 23.);
        }
    }
}
/// Nearest offset, spread, lowest height and spread of the four rows on a cut
/// slope, and of the two on a bank.
const SLOPE: [[f64; 4]; 4] = [[5.6, 2.4, 0.7, 1.2], [7.8, 2.6, 0.9, 1.7], [10.2, 3.4, 1.2, 2.4], [13.6, 3.4, 4., 3.2]];
const BANK: [[f64; 4]; 2] = [[4.9, 1., 1., 1.6], [6.6, 2.2, 2., 2.7]];
pub fn bank_scrub(b: &Batch, a: f64, z: f64, side: f64, axis: Axis) {
    let c = &*b.course;
    if c.line.code != "Kh" {
        return;
    }
    cut_slope(b, a, z, side, axis);
    if !b.kit.has(FOLIAGE) {
        return;
    }
    let p = c.before((a + z) / 2.);
    let Some(q) = c.stations.get(p.index + 1) else { return };
    let land = verge_land(c);
    let origin = if c.dir > 0. { p.d } else { q.d };
    let from = platform_end(c, p, 1.) + 45.;
    let to = platform_end(c, q, -1.) - 45.;
    let bank = side * c.layout_sign((a + z) / 2.) * c.dir;
    let mut runs = barriers(c, a - 4., z + 4.);
    runs.retain(|r| r.side == 0. || r.side == side);
    let boxes = road_boxes(c);
    // The same place looks the same whichever way the train runs.
    let west = (if c.dir > 0. { p } else { q }).stop.code[1..].parse::<f64>().expect("K와 숫자") % 7.;
    let start = js::min((a - origin) * c.dir, (z - origin) * c.dir);
    let finish = start + z - a;
    // Fixed slots from the same station keep every bush in place both ways.
    let mut i = js::floor(start / PITCH);
    while i * PITCH < finish {
        let slot = i;
        i += 1.;
        let rng = random((js::imul(js::to_int32(slot + 7.), js::to_int32(2654435761.)) ^ if bank > 0. { 0x51f1 } else { 0x2c93 }) as f64);
        let s = (slot + rng.next()) * PITCH;
        let d = origin + c.dir * s;
        if d < a || d >= z || d < from || d > to || c.tunnel(d - 12.) || c.tunnel(d + 12.) {
            continue;
        }
        if runs.iter().any(|r| d > r.first - 3. && d < r.last + 3.)
            || boxes.iter().any(|r| {
                let m = if matches!(r.kind, Kind::Frame | Kind::Mapped) { 1.5 + js::abs(r.skew) * 9. } else { 14. };
                d > r.a - m && d < r.z + m
            })
        {
            continue;
        }
        // Long thickets with short open stretches between them.
        let cut = cut_rise(c, d, side, 9.).is_some_and(js::truthy);
        let cover = if cut { 2. } else { js::sin(s * 0.021 + bank * 2.1 + west) + js::sin(s * 0.13 + bank) * 0.45 };
        if cover < -0.8 + rng.next() * 0.5 {
            continue;
        }
        for &[near, spread, low, high] in if cut { &SLOPE[..] } else { &BANK[..] } {
            let offset = near + rng.next() * spread;
            let height = low + rng.next() * high;
            let width = 1.5 + height * 0.55 + rng.next() * 0.8;
            let salt = rng.next() * 4294967296.;
            // Every third slot has a full tree on the brow.
            if rng.next() < (if near > 13. { 0.66 } else { 0.18 }) {
                continue;
            }
            let x = axis(d) + side * offset;
            // The shoulder falls away on a bank and meets the ground in a field.
            let slope = if offset < 5.9 { -1.64 - (offset - 4.8) * 1.53 } else { -3.32 };
            let y = cut_rise(c, d, side, offset).unwrap_or_else(|| js::max(slope, js::min(2.5, rail_foot(c, d, x, slope, 0., 0.))));
            let at = b.coord(d, x, y);
            if land.as_ref().is_some_and(|land| !(land.planting_clear)(at.x, at.z, width)) {
                continue;
            }
            tree(b, at.x, at.y, at.z, height, &random(salt), width, true);
        }
    }
}

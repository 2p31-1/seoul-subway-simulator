//! 수색역 승강장의 물결 지붕과 대합실 앞 계단실의 층층 지붕.
//!
//! 사진 19351, 20087, 23220: 승강장마다 선로를 따라 출렁이는 파란 지붕이 덮고, 양쪽
//! 가장자리는 하늘색, 가운데는 짙은 파랑이다. 골마다 옅은 이음이 지나가고 처마에는 짙은 파란
//! 판이 물결을 따라 붙는다. 마루마다 가지 친 기둥이 한 그루씩 선다. 물결의 길이는
//! 19351에서 지붕 폭과 견주어 약 7.6 m로 재었고, 이는 기둥 한 칸이다. 높이는 어림이다.
use crate::course::Platform;
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;

const ROOF_DECK: Mat = mat("roof-deck");
const DARK: u32 = 0x2a669f;
const PALE: u32 = 0x82bddd;
const BOARD: u32 = 0x285d92;
const SEAM: u32 = 0xc3bfae;
/// Height from trough to crest.
const SWELL: f64 = 0.8;
/// How far the fascia hangs below the sheets.
const DROP: f64 = 0.56;

/// How far the roof stands above its lowest level at `d`. Every bay is one
/// wave with its crest over the frame.
pub fn ride(d: f64, a: f64, pitch: f64) -> f64 {
    SWELL * (0.5 + 0.5 * js::cos((d - a - pitch / 2.) * 2. * PI / pitch))
}

/// The sheets, their lining and the boards along both eaves from `u` to `v`.
/// `edges` are the ends of the section and `level` its height across, both from the
/// middle of the tracks; `s` is the side.
#[allow(clippy::too_many_arguments)]
pub fn waves(b: &Batch, [u, v]: [f64; 2], [a, pitch]: [f64; 2], edges: [f64; 2], s: f64, level: &dyn Fn(f64) -> f64, centre: &dyn Fn(f64) -> f64, ceiling: u32) {
    let [near, far] = edges;
    let wide = far - near;
    let lift = |d: f64, _: f64, y: f64| y + ride(d, a, pitch);
    let bright = |_: f64, _: f64, _: f64| 1.5;
    let along = || Sweep { shift: Some(centre), height: Some(&lift), ..Sweep::default() };
    let at = |t: f64, up: f64| P(s * (near + wide * t), level(near + wide * t) + up);
    const STEP: f64 = 0.7;
    for (from, to, color) in [(0., 0.27, PALE), (0.27, 0.73, DARK), (0.73, 1., PALE)] {
        b.sweep_with(Mat::PAINT, u, v, &[at(from, 0.), at((from + to) / 2., 0.), at(to, 0.)], color, 1., STEP, along());
    }
    let under = [0., 0.25, 0.5, 0.75, 1.].map(|t| at(t, -0.06));
    b.sweep_with(ROOF_DECK, u, v, &under, ceiling, 0.8, STEP, Sweep { lum: Some(&bright), ..along() });
    for t in [0., 1.] {
        let [x, y, _] = at(t, 0.);
        let board = [P(x - 0.05, y + 0.06), P(x - 0.05, y - DROP), P(x + 0.05, y - DROP), P(x + 0.05, y + 0.06), P(x - 0.05, y + 0.06)];
        b.sweep_with(Mat::PAINT, u, v, &board, BOARD, 1., STEP, along());
    }
    // A pale joint across the roof along every trough.
    for d in js::upto(a, v, pitch) {
        if d > u + 0.2 && d < v - 0.2 {
            b.sweep_with(Mat::BASE, d - 0.13, d + 0.13, &[at(0., 0.03), at(0.5, 0.03), at(1., 0.03)], SEAM, 1., 0.3, along());
        }
    }
}

/// The stepped roofs over the stairs of every platform, against the side of the hall
/// towards Munsan. `hall` is its middle.
pub fn stair_tiers(b: &Batch, st: &Platform, aprons: &[Apron], hall: f64, upper: Option<&Hall>) {
    if st.stop.code != "K317" {
        return;
    }
    let way = -b.course.dir;
    let end = upper.map_or(hall, |upper| if way > 0. { upper.z + 2.7 } else { upper.a - 0.6 });
    let face = way * js::max(way * end, way * hall + 7.5);
    for p in aprons {
        tiers(b, face, way, (p.left + p.right) / 2., js::min(p.right - p.left, 8.6));
    }
}

/// Three glazed storeys stepping down from the hall over the stairs of one
/// platform (19351, 20087). `d` is the face of the hall and
/// `way` leads away from it; `q` is the middle of the platform.
fn tiers(b: &Batch, d: f64, way: f64, q: f64, wide: f64) {
    const LONG: f64 = 6.6;
    const SHEET: u32 = 0x3f9dbb;
    for (i, top) in [12.5, 10.1, 7.7].into_iter().enumerate() {
        let from = d + way * i as f64 * (LONG - 0.7);
        let mid = from + way * LONG / 2.;
        let foot = top - 2.2;
        let (w, l) = (wide - 1.6, LONG - 1.2);
        b.box_(Mat::GLASS, mid, q, (foot + top) / 2., w, top - foot, l, 0x5c9f86);
        for s in [-1., 1.] {
            b.box_(Mat::PAINT, mid, q + s * w / 2., foot + 0.12, 0.1, 0.24, l + 0.1, 0xd9d6cc);
            b.box_(Mat::PAINT, mid, q + s * w / 2., top - 0.75, 0.08, 0.07, l, 0xdfe5e1);
            b.box_(Mat::PAINT, mid + s * l / 2., q, top - 0.75, w, 0.07, 0.08, 0xdfe5e1);
            for j in js::range_to(0., 3.) {
                b.box_(Mat::PAINT, mid + (j / 3. - 0.5) * l, q + s * w / 2., (foot + top) / 2., 0.08, top - foot, 0.07, 0xdfe5e1);
                b.box_(Mat::PAINT, mid + s * l / 2., q + (j / 3. - 0.5) * w, (foot + top) / 2., 0.07, top - foot, 0.08, 0xdfe5e1);
            }
        }
        // Ribbed sheets falling a little away from the hall, inside a pale rim.
        let fall = |d: f64| top + 0.22 - 0.3 * js::abs(d - from) / LONG;
        let p = |d: f64, o: f64, up: f64| b.coord(d, q + o, fall(d) + up);
        let (g, h, o) = (from, from + way * LONG, wide / 2.);
        b.quad(Mat::PAINT, p(g, -o, 0.), p(g, o, 0.), p(h, o, 0.), p(h, -o, 0.), SHEET, 1.);
        b.quad(Mat::PAINT, p(h, -o, -0.16), p(h, o, -0.16), p(g, o, -0.16), p(g, -o, -0.16), 0xb9bdb8, 1.);
        for (m, n, u, v) in [(g, h, -o, -o), (g, h, o, o), (g, g, -o, o), (h, h, -o, o)] {
            b.rod(Mat::PAINT, p(m, u, -0.07), p(n, v, -0.07), 0.1, 0xd6dcd9, 0.);
        }
        let ribs = js::round(wide / 0.6);
        for j in js::range(1., ribs) {
            let u = (j / ribs - 0.5) * wide;
            b.rod(Mat::PAINT, p(g, u, 0.02), p(h, u, 0.02), 0.035, 0x6fbdd2, 0.);
        }
    }
}

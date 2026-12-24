//! src/scene/stations/road-boxes.ts
//!
//! 경강선이 도로와 다른 선로 밑을 지나는 짧은 콘크리트 상자. 앞뒤 끝은
//! OpenStreetMap 터널 길 584256467, 584251566, 589046419, 547410966에서 읽었다.
//! 안쪽 폭과 높이, 벽 두께는 운전실 영상 y1SC3C0GhiI 2247초, 2430초,
//! 2814초, 2841초의 어림이다. `Kind::Frame`은 2916초에 밑을 지나는 농로 육교로,
//! 자리도 굴을 나온 시각(2903초)과 고가 끝(2957초) 사이에서 나눈 추정이다. 2590초,
//! 2611초, 2824초, 1673초, 1752초에도 같은 틀이 있다. `Kind::Mapped`는 상판이 지도의
//! 도로로 이미 그려지는 곳이라 다리와 옆벽만 세운다.
use crate::course::Course;
use crate::js;
use crate::material::Mat;
use crate::scene::catenary::suspension;
use crate::scene::geometry::{Batch, P, Sweep};
use crate::scene::rail_ground::bank_surface;
use crate::scene::way::gap_at;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// 벽 사이의 상자.
    Walls,
    /// 벽 대신 기둥이 선 상자.
    Pillars,
    Frame,
    Mapped,
}
use Kind::{Frame, Mapped, Pillars, Walls};
/// 역, 앞뒤 끝, 종류, 선로에 직각인 선에서 벗어난 기울기.
const SITES: [(&str, f64, f64, Kind, f64); 10] = [
    ("K417", 3200., 3252., Walls, 0.),
    ("K418", 1279., 1318., Pillars, 0.),
    ("K419", 899., 924., Walls, 0.),
    ("K419", 1602., 1648., Walls, 0.),
    ("K419", 3545., 3552., Frame, 0.),
    ("K415", 6638.5, 6645.5, Mapped, -0.5),
    ("K416", 143.5, 150.5, Mapped, 0.23),
    ("K418", 5588.5, 5595.5, Mapped, -0.03),
    ("K418", 6130.5, 6137.5, Frame, 0.),
    ("K419", 1151.5, 1158.5, Frame, 0.3),
];
const INNER: f64 = 3.3;
const THICK: f64 = 1.1;
const SOFFIT: f64 = 7.;
const ROOF: f64 = 8.;
// 도로가 올라오는 둑. 앞면은 날개벽 바깥에서 비탈로 내려온다. 크기는 추정이다.
const WING: f64 = 6.2;
const SHOULDER: f64 = 14.;
const TOE: f64 = 30.;
const FOOT: f64 = -3.;
pub struct RoadBox {
    pub a: f64,
    pub z: f64,
    pub kind: Kind,
    pub skew: f64,
}
pub fn road_boxes(c: &Course) -> Vec<RoadBox> {
    if c.line.code != "Kh" {
        return vec![];
    }
    SITES
        .iter()
        .map(|&(code, from, to, kind, skew)| {
            let st = c.stations.iter().find(|s| s.stop.code == code).expect("경강선은 모든 역에 선다");
            let (p, q) = (st.d + c.dir * from, st.d + c.dir * to);
            RoadBox { a: js::min(p, q), z: js::max(p, q), kind, skew }
        })
        .collect()
}
/// Inside a box the wires hang from its ceiling and no mast stands.
pub fn box_support(b: &Batch, d: f64, live: &[f64]) -> bool {
    if !road_boxes(&b.course).iter().any(|p| p.kind != Mapped && d > p.a - 2. && d < p.z + 2.) {
        return false;
    }
    let mid = (live[0] + live[live.len() - 1]) / 2.;
    for &x in live {
        suspension(b, d, x, if x < mid { -1. } else { 1. }, SOFFIT, None);
    }
    true
}
/// Farm road on a concrete frame: haunched corners, solid walls running into
/// the slopes of the cutting and a pole fence above the wires.
fn frame_bridge(b: &Batch, a: f64, z: f64, site: &RoadBox) {
    let c = &*b.course;
    let mapped = site.kind == Mapped;
    let m = (site.a + site.z) / 2.;
    let w = (site.z - site.a) / 2.;
    if m < a || m >= z {
        return;
    }
    let g = gap_at(c, m);
    let (pale, shade) = (0xd4dce0, 0xc3cbd0);
    let reach = 13.;
    let (lo, hi) = (-INNER, g + INNER);
    let (under, top) = if mapped { (6.75, 7.1) } else { (SOFFIT, ROOF + 0.7) };
    let hand = c.layout_sign(m);
    let at = |[v, x, y]: [f64; 3]| b.coord(m + v + (x - g / 2.) * site.skew, x, y);
    // The visible face looks along n, given as distance, offset and height.
    let face = |n: [f64; 3], color: u32, mut e: [[f64; 3]; 4]| {
        let [r, s, t, _] = e;
        let u = [s[0] - r[0], s[1] - r[1], s[2] - r[2]];
        let k = [t[0] - r[0], t[1] - r[1], t[2] - r[2]];
        let turn = (u[1] * k[2] - u[2] * k[1]) * n[0] + (u[2] * k[0] - u[0] * k[2]) * n[1] + (u[0] * k[1] - u[1] * k[0]) * n[2];
        if turn * hand >= 0. {
            e.reverse();
        }
        let [p, q, r, s] = e.map(at);
        b.quad(Mat::CEMENT, p, q, r, s, color, 2.5);
    };
    for out in [-1., 1.] {
        let v = out * w;
        let n = [out, 0., 0.];
        face(n, shade, [[v, lo - reach, -0.9], [v, lo, -0.9], [v, lo, top], [v, lo - reach, top]]);
        face(n, shade, [[v, hi, -0.9], [v, hi + reach, -0.9], [v, hi + reach, top], [v, hi, top]]);
        face(n, pale, [[v, lo, under], [v, hi, under], [v, hi, top], [v, lo, top]]);
        for [x, s] in [[lo, 1.], [hi, -1.]] {
            face(n, pale, [[v, x, under - 0.8], [v, x + s * 0.01, under - 0.8], [v, x + s * 1.3, under], [v, x, under]]);
        }
        if mapped {
            continue;
        }
        let q = v - out * 0.3;
        face([-out, 0., 0.], pale, [[q, lo - reach, ROOF], [q, hi + reach, ROOF], [q, hi + reach, top], [q, lo - reach, top]]);
        face([0., 0., 1.], pale, [[v, lo - reach, top], [v, hi + reach, top], [q, hi + reach, top], [q, lo - reach, top]]);
        for i in js::range_to(0., 11.) {
            let x = g / 2. + (i / 11. - 0.5) * (hi - lo + 1.);
            b.pole(Mat::STEEL, m + v - out * 0.15 + (x - g / 2.) * site.skew, x, top + 0.9, 0.045, 1.8, 0xd2d6d6);
        }
    }
    for [x, s] in [[lo, 1.], [hi, -1.]] {
        face([0., s, 0.], pale, [[-w, x, -0.9], [w, x, -0.9], [w, x, under - 0.8], [-w, x, under - 0.8]]);
        face([0., s, -1.], pale, [[-w, x, under - 0.8], [w, x, under - 0.8], [w, x + s * 1.3, under], [-w, x + s * 1.3, under]]);
    }
    face([0., 0., -1.], 0x9fa8ae, [[-w, lo + 1.3, under], [w, lo + 1.3, under], [w, hi - 1.3, under], [-w, hi - 1.3, under]]);
    if !mapped {
        face([0., 0., 1.], pale, [[-w, lo - reach, ROOF], [w, lo - reach, ROOF], [w, hi + reach, ROOF], [-w, hi + reach, ROOF]]);
    }
}
pub fn road_box(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let pale = 0xd4dce0;
    for site in road_boxes(c) {
        if matches!(site.kind, Frame | Mapped) {
            frame_bridge(b, a, z, &site);
            continue;
        }
        let RoadBox { a: p, z: q, kind, .. } = site;
        let pillars = kind == Pillars;
        let u = js::max(a, p);
        let v = js::min(z, q);
        if v - u < 0.05 {
            continue;
        }
        let edge = |side: f64| move |d: f64| (if side < 0. { 0. } else { gap_at(c, d) }) + side * INNER;
        let centre = |d: f64| gap_at(c, d) / 2.;
        let half = |d: f64| gap_at(c, d) / 2. + INNER + THICK;
        b.sweep_with(
            Mat::CEMENT,
            u,
            v,
            &[P(-1., SOFFIT), P(1., SOFFIT)],
            0xb8c0c5,
            2.5,
            2.5,
            Sweep { shift: Some(&centre), stretch: Some(&half), ..Default::default() },
        );
        b.sweep_with(
            Mat::CEMENT,
            u,
            v,
            &[P(1., ROOF), P(-1., ROOF)],
            pale,
            2.5,
            2.5,
            Sweep { shift: Some(&centre), stretch: Some(&half), ..Default::default() },
        );
        for side in [-1., 1.] {
            let x = edge(side);
            if pillars {
                // Open bays between square piers, on a low sill.
                let n = js::round((q - p) / 5.6);
                let pitch = (q - p) / n;
                b.sweep_with(
                    Mat::CEMENT,
                    u,
                    v,
                    &[P(0., -0.7), P(0., 0.35), P(side * THICK, 0.35), P(side * THICK, -0.7)],
                    pale,
                    2.5,
                    2.5,
                    Sweep { shift: Some(&x), ..Default::default() },
                );
                for i in js::range_to(0., n) {
                    let d = js::min(q - 0.5, js::max(p + 0.5, p + i * pitch));
                    if d >= a && d < z {
                        b.box_(Mat::CEMENT, d, x(d) + side * THICK / 2., (SOFFIT + 0.35) / 2., THICK, SOFFIT - 0.35, 1., pale);
                    }
                }
            } else {
                b.sweep_with(
                    Mat::CEMENT,
                    u,
                    v,
                    &[P(0., -0.7), P(0., SOFFIT)],
                    pale,
                    2.5,
                    2.5,
                    Sweep { shift: Some(&x), ..Default::default() },
                );
                let mut points = [[THICK, ROOF], [SHOULDER, ROOF], [TOE, FOOT]].map(|[m, y]| P(side * m, y));
                if side <= 0. {
                    points.reverse();
                }
                b.sweep_with(bank_surface(b), u, v, &points, 0xffffff, 23., 2.5, Sweep { shift: Some(&x), ..Default::default() });
            }
        }
        for [d, out] in [[p, -1.], [q, 1.]] {
            if d < a || d >= z {
                continue;
            }
            let w = 2. * half(d);
            let x = centre(d);
            // Beam over the mouth with a parapet, and stone wings holding the bank.
            b.box_(Mat::CEMENT, d - out * 0.3, x, (SOFFIT + ROOF) / 2. + 0.2, w + 0.3, ROOF - SOFFIT + 0.4, 0.62, pale);
            b.box_(Mat::CEMENT, d - out * 0.2, x, ROOF + 0.75, w + 13., 0.9, 0.3, pale);
            if pillars {
                continue;
            }
            for side in [-1., 1.] {
                let x0 = edge(side)(d);
                b.box_(Mat::CEMENT, d - out * 0.3, x0 + side * THICK / 2., (SOFFIT - 0.7) / 2., THICK, SOFFIT + 0.7, 0.6, pale);
                b.box_(Mat::CEMENT, d - out * 0.2, x0 + side * (THICK + WING / 2.), (ROOF - 0.9) / 2., WING, ROOF + 1., 0.4, 0xabb3b9);
                let at = |far: f64, m: f64, y: f64| b.coord(d + out * far, x0 + side * m, y);
                let near = THICK + WING;
                let slope = [at(0., near, ROOF), at(0., SHOULDER, ROOF), at(12., SHOULDER, FOOT), at(12., near + 3., FOOT)];
                let fall = [at(0., SHOULDER, ROOF), at(0., TOE, FOOT), at(8., TOE - 6., FOOT), at(12., SHOULDER, FOOT)];
                let cheek = [at(0., near, ROOF), at(12., near + 3., FOOT), at(12., near + 3., FOOT - 0.5), at(0., near, FOOT - 0.5)];
                for [q0, q1, q2, q3] in [slope, fall, cheek] {
                    if side * out * c.layout_sign(d) > 0. {
                        b.quad(bank_surface(b), q0, q1, q2, q3, 0xd8dccd, 1.);
                    } else {
                        b.quad(bank_surface(b), q3, q2, q1, q0, 0xd8dccd, 1.);
                    }
                }
            }
        }
    }
}

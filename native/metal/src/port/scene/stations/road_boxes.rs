//! src/scene/stations/road-boxes.ts
//!
//! 경강선이 도로와 다른 선로 밑을 지나는 짧은 콘크리트 상자. 앞뒤 끝은
//! OpenStreetMap 터널 길 584256467, 584251566, 589046419, 547410966에서 읽었다.
//! 안쪽 폭과 높이, 벽 두께는 운전실 영상 y1SC3C0GhiI 2247초, 2430초,
//! 2814초, 2841초의 어림이다.
use crate::course::Course;
use crate::js;
use crate::material::Mat;
use crate::scene::catenary::suspension;
use crate::scene::geometry::{Batch, P, Sweep};
use crate::scene::rail_ground::bank_surface;
use crate::scene::way::gap_at;

/// 역, 앞뒤 끝, 벽 대신 기둥이 선 상자.
const SITES: [(&str, f64, f64, bool); 4] =
    [("K417", 3200., 3252., false), ("K418", 1279., 1318., true), ("K419", 899., 924., false), ("K419", 1602., 1648., false)];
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
    pub pillars: bool,
}
pub fn road_boxes(c: &Course) -> Vec<RoadBox> {
    if c.line.code != "Kh" {
        return vec![];
    }
    SITES
        .iter()
        .map(|&(code, from, to, pillars)| {
            let st = c.stations.iter().find(|s| s.stop.code == code).expect("경강선은 모든 역에 선다");
            let (p, q) = (st.d + c.dir * from, st.d + c.dir * to);
            RoadBox { a: js::min(p, q), z: js::max(p, q), pillars }
        })
        .collect()
}
/// Inside a box the wires hang from its ceiling and no mast stands.
pub fn box_support(b: &Batch, d: f64, live: &[f64]) -> bool {
    if !road_boxes(&b.course).iter().any(|p| d > p.a - 2. && d < p.z + 2.) {
        return false;
    }
    let mid = (live[0] + live[live.len() - 1]) / 2.;
    for &x in live {
        suspension(b, d, x, if x < mid { -1. } else { 1. }, SOFFIT, None);
    }
    true
}
pub fn road_box(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let pale = 0xd0c8b8;
    for RoadBox { a: p, z: q, pillars } in road_boxes(c) {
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
            0xb9b2a4,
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
                b.box_(Mat::CEMENT, d - out * 0.2, x0 + side * (THICK + WING / 2.), (ROOF - 0.9) / 2., WING, ROOF + 1., 0.4, 0xaaa294);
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

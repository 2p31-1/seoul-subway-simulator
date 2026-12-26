//! 상록수~반월에서 4호선 위를 건너는 다리 둘. 운전실 영상 w82nya1_t0c의 108초에는
//! 둘째 굴과 긴 다리 사이에 둥근 교각의 높은 콘크리트 고가가, 162초에는 셋째 굴과
//! 반월 승강장 사이에 회색 보행 육교가 선로를 넘는다. 자리는 영상의 시간과 굴의
//! 자리로 어림했고, 높이와 폭, 교각의 간격은 화면에서 어림한 추정이다. 높은 고가는
//! 위에 선 기둥이 전주로 보여 철길로 그린다.
//! https://www.youtube.com/watch?v=w82nya1_t0c
use super::geometry::Batch;
use super::verge::verge_land;
use super::way::gap_at;
use crate::course::Course;
use crate::material::Mat;

/// 반월의 정차 자리(승강장 한가운데)에서 상록수 쪽으로 잰 거리. 육교는 지도의 보행교
/// 자리로, 승강장 끝에서 75 m쯤 밖이다.
const VIADUCT: f64 = 1300.;
const FOOTBRIDGE: f64 = 185.;
const PIER: u32 = 0xb4b2aa;
const DECK: u32 = 0xaaa9a3;
const GREY: u32 = 0x6f7375;

fn from_banwol(c: &Course, far: f64) -> Option<f64> {
    if c.line.code != "K4" {
        return None;
    }
    let st = c.stations.iter().find(|s| s.stop.code == "447" && !s.absent)?;
    Some(st.d + c.dir * far)
}
/// 선로 높이에서 잰 그 자리의 땅. 땅을 모르면 1 m 아래.
fn ground(c: &Course, b: &Batch, d: f64, x: f64) -> f64 {
    let p = b.coord(d, x, 0.);
    verge_land(c).as_ref().and_then(|l| l.ground.as_ref()).map_or(-1., |ground| ground(p.x, p.z) - c.frame(d).y)
}
/// `a`에서 `z`까지의 토막에 놓이는 것을 그린다.
pub fn banwol_crossings(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    if let Some(d) = from_banwol(c, VIADUCT).filter(|d| *d >= a && *d < z) {
        viaduct(c, b, d, gap_at(c, d) / 2.);
    }
    if let Some(d) = from_banwol(c, FOOTBRIDGE).filter(|d| *d >= a && *d < z) {
        footbridge(c, b, d, gap_at(c, d) / 2.);
    }
}
fn viaduct(c: &Course, b: &Batch, d: f64, mid: f64) {
    const UNDER: f64 = 9.;
    const DEPTH: f64 = 3.;
    const WIDE: f64 = 12.;
    const HALF: f64 = 45.;
    b.box_(Mat::CEMENT, d, mid, UNDER + DEPTH / 2., HALF * 2., DEPTH, WIDE - 2., DECK);
    b.box_(Mat::CEMENT, d, mid, UNDER + DEPTH + 0.15, HALF * 2., 0.3, WIDE, PIER);
    for o in [-1., 1.] {
        let e = d + o * (WIDE / 2. - 0.15);
        b.box_(Mat::CEMENT, e, mid, UNDER + DEPTH + 0.9, HALF * 2., 1.2, 0.3, PIER);
        for x in [-30., -10., 10., 30.] {
            let at = |h: f64| b.coord(d + o * (WIDE / 2. - 0.8), mid + x, h);
            b.rod(Mat::STEEL, at(UNDER + DEPTH), at(UNDER + DEPTH + 7.), 0.16, GREY, 0.);
        }
    }
    for x in [mid - 14., mid + 14.] {
        let foot = ground(c, b, d, x) - 1.;
        b.rod(Mat::CEMENT, b.coord(d, x, foot), b.coord(d, x, UNDER - 0.8), 1.6, PIER, 0.);
        b.box_(Mat::CEMENT, d, x, UNDER - 0.4, 4.4, 0.8, WIDE - 2., PIER);
    }
}
fn footbridge(c: &Course, b: &Batch, d: f64, mid: f64) {
    const UNDER: f64 = 7.2;
    const HALF: f64 = 10.5;
    const WIDE: f64 = 2.4;
    const STEPS: i32 = 12;
    const RUN: f64 = 0.5;
    const DROP: f64 = 0.22;
    let floor = UNDER + 0.9;
    b.box_(Mat::PAINT, d, mid, UNDER + 0.45, HALF * 2., 0.9, WIDE, GREY);
    for o in [-1., 1.] {
        let e = d + o * WIDE / 2.;
        let at = |x: f64, h: f64| b.coord(e, mid + x, h);
        b.rod(Mat::STEEL, at(-HALF, floor + 1.1), at(HALF, floor + 1.1), 0.04, GREY, 0.);
        for i in 0..=14 {
            let x = -HALF + f64::from(i) * HALF / 7.;
            b.rod(Mat::STEEL, at(x, floor), at(x, floor + 1.1), 0.03, GREY, 0.);
        }
    }
    for s in [-1., 1.] {
        let x = mid + s * HALF;
        let foot = ground(c, b, d, x) - 0.5;
        b.box_(Mat::CEMENT, d, x, (foot + UNDER) / 2., 0.6, UNDER - foot, 0.6, PIER);
        // 끝에서 비탈 쪽으로 내려가는 계단.
        for i in 0..STEPS {
            let out = x + s * RUN * (f64::from(i) + 0.5);
            let top = floor - DROP * f64::from(i + 1);
            b.box_(Mat::CEMENT, d, out, top - 0.2, RUN, 0.4, WIDE, DECK);
        }
        let (end, low) = (x + s * RUN * f64::from(STEPS), floor - DROP * f64::from(STEPS));
        for o in [-1., 1.] {
            let e = d + o * WIDE / 2.;
            b.rod(Mat::STEEL, b.coord(e, x, floor + 1.1), b.coord(e, end, low + 1.1), 0.04, GREY, 0.);
        }
        let under = ground(c, b, d, end) - 0.5;
        if under < low - 0.4 {
            b.box_(Mat::CEMENT, d, end, (under + low - 0.4) / 2., 0.5, low - 0.4 - under, 0.5, PIER);
        }
    }
}

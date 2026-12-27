//! 완행이 급행을 먼저 보낼 때만 서는 대피선 앞의 난간. 도봉산 1·4번.
//! 난간은 열차의 문 사이에만 있고 문 앞은 사슬로 막는다(#783, 2018년). 사슬의 높이와 늘어진 정도는 사진 추정이고,
//! 열차가 서면 사슬을 걷는다는 것은 난간의 틈에서 짐작한 것이다.
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::platform_finish::{Barrier, through_rail};

/// `width`는 문 너비, `open`은 사슬을 걷었는지다. 나머지는 `through_rail`과 같다.
#[allow(clippy::too_many_arguments)]
pub fn refuge_rail(b: &Batch, doors: &[f64], a: f64, z: f64, edge: f64, s: f64, floor: f64, width: f64, open: bool) {
    through_rail(b, doors, a, z, edge, s, floor, width, Barrier::Bars);
    if open {
        return;
    }
    // `through_rail`의 기둥 자리.
    let (x, half) = (edge + s * 0.21, width / 2. + 0.18);
    for &d in doors.iter().filter(|&&d| d - half > a && d + half < z) {
        const LINKS: f64 = 6.;
        let at = |k: f64| {
            let t = k / LINKS * 2. - 1.;
            b.coord(d + t * half, x, floor + 0.62 + 0.3 * t * t)
        };
        for k in js::range(0., LINKS) {
            b.rod(Mat::STEEL, at(k), at(k + 1.), 0.012, 0xb4b8b8, 0.);
        }
    }
}

//! 기준 선로가 아닌 선로 앞의 안전문. 열차는 제 선로의 길이로 20 m씩 떨어져 서므로, 굽은 승강장(신도림, 구로)에서
//! 기준 선로의 거리로 놓은 문은 옆 선로의 열차와 몇 m까지 어긋난다. 문은 그 앞 선로의 길이로 놓는다.
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::mix;
use crate::scene::way::gap_at;

/// 이보다 가까우면 같은 선로다. 승강장 끝선을 어림해 생기는 차이보다 크고 선로 사이보다 작다.
const SAME: f64 = 1.;
/// 역의 기준에서 양쪽으로 재는 거리(m). 구로 9번에서 10량의 끝 문이 102 m에 온다.
const REACH: usize = 130;

/// 승강장 끝선 `x`의 앞에 서는 열차의 문이 `c`의 어느 거리에 오는가. `s`는 끝선에서 승강장 쪽이다. 열차는 `c`의 것과
/// 같고 가운데가 역의 기준에 선다. `c`의 두 선로이면 `None`이고, 그때는 그 선로의 길이로 잰 값이 이미 있다.
/// 1호선의 모형에서만 쓴다. 다른 노선의 네 선로 역은 재지 않았다.
pub fn along_the_road(c: &Course, st: &Platform, x: f64, s: f64) -> Option<Vec<f64>> {
    let q = x - s * st.edge;
    if !c.line.shared || c.line.code != "K1" || js::abs(q) < SAME || js::abs(q - gap_at(c, st.d)) < SAME {
        return None;
    }
    let first = st.d - REACH as f64;
    let at = |i: usize| {
        let d = first + i as f64;
        c.place(d, q * c.layout_sign(d), 0.)
    };
    let mut run = vec![0.];
    let mut before = at(0);
    for i in 1..=2 * REACH {
        let p = at(i);
        run.push(run[i - 1] + js::hypot(&[p.x - before.x, p.z - before.z]));
        before = p;
    }
    let place = |metres: f64| {
        let to = run[REACH] + metres;
        let i = run.partition_point(|r| *r <= to).clamp(1, run.len() - 1) - 1;
        first + mix(i as f64, i as f64 + 1., (to - run[i]) / (run[i + 1] - run[i]))
    };
    let t = &c.line.train;
    let car = |i: usize| t.doors_of(i).map(move |dz| c.half_train - (i as f64 + 0.5) * t.length - dz);
    let mut doors: Vec<f64> = (0..t.count as usize).flat_map(car).map(place).collect();
    doors.sort_by(f64::total_cmp);
    Some(doors)
}

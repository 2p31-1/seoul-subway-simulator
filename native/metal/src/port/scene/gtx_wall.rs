//! 성남과 구성에서 GTX가 고속열차의 본선을 떠나 제 굴로 드는 막음벽.
//!
//! 동탄→성남 운전실 영상 SkpbnbSmwIE의 561~570초에 넓은 굴의 끝과 거기에 난 굴들이 보인다. 벽은 `bores::ring_wall`이
//! 세우고, 여기서는 본선 두 가닥이 지나는 가운데 굴의 어귀를 더한다. 두 본선을 한 굴로 둔 것은 추정이다. 지도에서는
//! 두 본선이 9 m 떨어져 있어 저마다의 굴일 수 있으나, 앱의 두 본선은 3.9 m로 나란하다.
use super::geometry::{Batch, PI};
use super::way::{far_siding_at, proportions, siding_at};
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::seoul::map::walls_of_gtx;
use std::sync::Arc;

/// 아치가 시작하는 높이와 그 위의 높이. 두 선로가 함께 쓰는 아치 굴과 같다(scene/seoul_tunnel.rs).
const SPRING: f64 = 2.54;
const RISE: f64 = 4.05;

/// `d`의 막음벽에서 `out` 쪽, 곧 네 선로가 함께 있는 넓은 굴에서 보이는 어두운 어귀.
pub fn mouth_of_mains(b: &Batch, d: f64, out: f64) {
    let c = &*b.course;
    if walls_of_gtx(c, c.nearest(d)).is_none() {
        return;
    }
    let side = proportions(c).side;
    let (low, high) = (siding_at(c, d) - side, far_siding_at(c, d) + side);
    let (mid, half) = ((low + high) / 2., (high - low) / 2.);
    let mut mouth = Shape::new();
    mouth.move_to(low, -0.4);
    for t in js::range_to(0., 24.).map(|i| PI * i / 24.) {
        mouth.line_to(mid - half * js::cos(t), SPRING + RISE * js::sin(t));
    }
    mouth.line_to(high, -0.4);
    mouth.close_path();
    let dark = ExtrudeGeometry(&mouth, Extrude { depth: 0.02, bevel_enabled: false, ..Default::default() }).translate(0., 0., -0.01);
    let (p, q, u) = (b.frame(d), b.coord(d, 0., 0.), b.coord(d, 1., 0.));
    let hand = if (u.x - q.x) * js::cos(p.yaw) - (u.z - q.z) * js::sin(p.yaw) < 0. { -1. } else { 1. };
    b.place(&Arc::new(dark.bound()), Mat::RUBBER, d + out * 0.215, 0., 0., hand, 1., 1., 0x090b0d);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::bores::{bore_ends, bore_form};
    use crate::scene::way::{gap_at, is_tube};
    use crate::seoul::map::walled_mains;
    use crate::seoul::network::Database;

    /// GTX는 분기기와 역 사이에서 제 굴을 달리고, 막음벽에서 어느 굴도 옆 굴과 겹치지 않는다. 두 방향의 벽은 한자리다.
    #[test]
    fn the_gtx_runs_in_a_bore_of_its_own_beside_the_mains() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut seen: Vec<Vec<[f64; 2]>> = vec![];
        for c in db.trunk("KoS") {
            let mut walls = vec![];
            for (code, reach) in [("X109", [376., 1160.]), ("X110", [463., 400.])] {
                let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
                let ends = walls_of_gtx(&c, st).unwrap();
                for (i, side) in [(0, -1.), (1, 1.)] {
                    let (d, toe) = (ends[i], reach[usize::from(side * c.dir > 0.)]);
                    let run = (d - st.d) * side;
                    println!("{code} {} {side}: 막음벽 {run:.0} m, 승강장 {:.0} m", c.dir, st.half);
                    assert!(run > st.half + 20. && run < toe - 40., "{code} {run}");
                    // 역 쪽은 둥근 굴, 바깥쪽은 네 선로의 굴이다.
                    assert!(is_tube(&c, d - side) && !is_tube(&c, d + side), "{code} {side}");
                    assert!(is_tube(&c, st.d + side * (st.half + 0.01)) && !is_tube(&c, st.d));
                    assert!(walled_mains(&c, d - side) && !walled_mains(&c, d + side));
                    let shape = proportions(&c);
                    let (near, far, gap) = (siding_at(&c, d), far_siding_at(&c, d), gap_at(&c, d));
                    assert!(near - shape.side > shape.tube_r && gap - far - shape.side > shape.tube_r, "{near} {far} {gap}");
                    let p = c.place(d, 0., 0.);
                    let q = c.place(d, gap * c.layout_sign(d), 0.);
                    walls.push([(p.x + q.x) / 2., (p.z + q.z) / 2.]);
                }
                assert!(bore_ends(&c).all(|d| !walled_mains(&c, d)), "{code}: 제 굴 안에 다른 단면이 있음");
                assert!(js::upto(ends[0] + 1., ends[1] - 1., 5.).all(|d| bore_form(&c, d).is_none()));
            }
            walls.sort_by(|p, q| p[1].total_cmp(&q[1]));
            seen.push(walls);
        }
        for (p, q) in seen[0].iter().zip(&seen[1]) {
            assert!((p[0] - q[0]).hypot(p[1] - q[1]) < 0.5, "{p:?} {q:?}");
        }
    }
}

//! 강동의 셋째 선로가 마천 쪽에서 5호선의 상자를 떠나는 끝벽과 굴 입구.
//!
//! 마천에서 오는 선로는 5호선의 두 선로 아래를 지나 섬식 승강장의 바깥쪽 면에 닿는다(OSM 641231853).
//! 끝벽의 자리와 모양은 추정이다. 이 자리의 사진은 찾지 못했다.
use super::geometry::Batch;
use super::way::{Proportions, far_siding_at, gap_at, proportions};
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::seoul::map::third_end;
use std::f64::consts::PI;
use std::sync::Arc;

/// 입구의 테두리 밖으로 벽이 상자의 옆벽에 물리는 길이.
const LAP: f64 = 0.3;
/// 5호선의 선로 칸 `a..z`에 그 벽을 세운다. 굴 안을 가리는 검은 면은 벽 너머의 칸에 둔다. 거기서 굴에 든
/// 마천지선 열차는 그 칸을 제 것으로 짓는다.
pub fn third_mouth(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    if c.line.code != "K5" {
        return;
    }
    let Some((st, end)) = c.stations.iter().find_map(|st| Some((st, third_end(c, st)?))) else { return };
    // 칸의 끝이 벽과 같으면 벽은 역 쪽의 칸에만 선다.
    let near = if c.dir > 0. { end > a && end <= z } else { end >= a && end < z };
    let beyond = if c.dir > 0. { end >= a && end < z } else { end > a && end <= z };
    if !near && !beyond {
        return;
    }
    let Proportions { side, tube_r: r, cy, .. } = proportions(c);
    let inside = end - c.dir * 0.01;
    let (gap, road) = (gap_at(c, inside), far_siding_at(c, inside));
    debug_assert!(road - gap > 2. * side, "{} {gap} {road}", st.stop.name);
    let q = b.coord(end, 0., 0.);
    let u = b.coord(end, 1., 0.);
    let yaw = b.frame(end).yaw;
    let hand = if (u.x - q.x) * js::cos(yaw) - (u.z - q.z) * js::sin(yaw) < 0. { -1. } else { 1. };
    let low = js::asin((cy + 0.38) / r);
    if near {
        let (from, to) = (gap + side, road + side + LAP);
        let mut face = Shape::from_points(&[v2(from, -0.45), v2(to, -0.45), v2(to, 7.), v2(from, 7.)]);
        let mut mouth = Path::new();
        mouth.absarc(road, cy, r, -low, PI + low, false);
        mouth.close_path();
        face.holes.push(mouth);
        let wall = ExtrudeGeometry(&face, Extrude { depth: 0.4, curve_segments: 28, bevel_enabled: false, ..Default::default() }).translate(0., 0., -0.2);
        b.place(&Arc::new(wall.bound()), Mat::CEMENT, end, 0., 0., hand, 1., 1., 0x8f8c84);
    }
    if beyond {
        b.box_(Mat::RUBBER, end + c.dir * 0.4, road, cy, 2. * r + 0.4, 2. * r + 0.6, 0.1, 0x090b0d);
    }
}

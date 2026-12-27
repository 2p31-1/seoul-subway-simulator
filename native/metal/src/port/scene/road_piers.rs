//! 고가도로의 교각. 토막마다 하나씩 서던 넓은 벽 대신, 간격을 두고 선 둥근 기둥과 그 위의 가로보다.
//! 청계천 어귀 간선도로의 사진 둘(21742, 21739)에서는 옅은 회색의 가는 기둥이 넓은 간격으로 서 있다.
//! 멀리서 찍은 사진이라 굵기와 간격은 읽지 못했다. 아래의 치수는 모두 추정이다.
use super::geometry::Batch;
use super::road_grade::RoadGrade;
use super::road_layers::beneath;
use super::road_network::Road;
use crate::geom::Vector3;
use crate::js;
use crate::material::Mat;

/// 교각 사이. 이어진 길을 따라 잰다.
const SPAN: f64 = 30.;
/// 밑을 지나는 길의 한가운데에서 비울 거리.
const STREET: f64 = 9.;
/// 이보다 낮은 상판 밑에는 가로보를 둘 자리가 없어 낮은 벽을 둔다.
const LOW: f64 = 3.4;
/// 바탕이 갈색인 `CEMENT`에서는 이 색도 갈색 벽돌처럼 보여, 선로 고가의 교각과 같은 재질을 쓴다.
const PALE: u32 = 0xb4b1a9;

/// 이 토막에서 교각이 설 자리.
pub fn stands(row: &Road, grade: &RoadGrade, yaw: f64) -> Vec<f64> {
    let length = row.length();
    if !row.chained {
        return vec![length / 2.];
    }
    let (dx, dz) = ((row.u - row.x) / length, (row.v - row.z) / length);
    let below: Vec<f64> = beneath(&grade.roads, row).into_iter().map(|[x, z]| (x - row.x) * dx + (z - row.z) * dz).collect();
    let free = |d: f64| {
        let (x, z) = (row.x + dx * d, row.z + dz * d);
        // 측선의 레일 사이에도 서지 않는다.
        below.iter().all(|s| js::abs(s - d) >= STREET) && grade.tracks.below(x, z, row.width * 0.58, 1.9, -yaw) == f64::NEG_INFINITY
    };
    spaced(row.chain * 0.1, length).into_iter().filter_map(|d| {
        [0., -5., 5., -10., 10.].into_iter().map(|s| d + s).find(|d| (1. ..=length - 1.).contains(d) && free(*d))
    }).collect()
}
/// 이어진 길의 `offset`에서 시작하는 토막에 드는 자리들.
fn spaced(offset: f64, length: f64) -> Vec<f64> {
    let first = js::ceil((offset - SPAN / 2.) / SPAN);
    js::upto((first + 0.5) * SPAN - offset, length, SPAN).collect()
}
/// `top`은 도로면 한가운데, `foot`은 땅.
pub fn pier(b: &Batch, top: Vector3, foot: f64, width: f64, yaw: f64) {
    let (low, high) = (foot - 1., top.y - 0.6);
    if top.y - foot < LOW {
        b.block(Mat::SEOUL_PIER, top.x, (low + high) / 2., top.z, width * 0.58, high - low, 1.4, PALE, yaw);
        return;
    }
    const CAP: f64 = 1.25;
    b.block(Mat::SEOUL_PIER, top.x, high - CAP / 2., top.z, width * 0.58, CAP, 1.9, PALE, yaw);
    let (gap, across) = if width > 12. { (width * 0.19, 1.7) } else { (0., 1.9) };
    let (s, c) = js::sin_cos(yaw);
    let tall = high - CAP * 0.5 - low;
    for q in if gap > 0. { vec![-gap, gap] } else { vec![0.] } {
        b.solid(&super::geometry::UNITS.pillar, Mat::SEOUL_PIER, top.x + c * q, low + tall / 2., top.z - s * q, across, tall, across, PALE, yaw);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 토막을 어떻게 나누어도 이어진 길을 따라 같은 간격으로 선다.
    #[test]
    fn piers_keep_their_spacing_over_short_pieces() {
        let (mut offset, mut all) = (0., vec![]);
        for length in [12., 41., 9., 73., 25., 30.] {
            all.extend(spaced(offset, length).into_iter().inspect(|d| assert!((0. ..length).contains(d))).map(|d| d + offset));
            offset += length;
        }
        assert_eq!(all, [15., 45., 75., 105., 135., 165.]);
    }
}

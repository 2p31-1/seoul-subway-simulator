//! 아산역의 동쪽 끝을 위로 넘는 경부고속선(천안아산역)의 고가. 선로는 지도의 다리(`siding_map`, OSM layer 4)를 그대로 놓고, 여기서는
//! 그 밑의 넓은 상판과 두 층의 기둥 틀을 놓는다. 사진 52907(상판, 난간, 기둥과 가운데 보), 6996과 45399(1호선 승강장 바로 옆의
//! 기둥과 머리 위의 보). 고속선 승강장과 지붕, 푸른 방음벽은 없다. 높이와 치수, 기둥의 간격은 모두 추정이다.
use super::geometry::Batch;
use super::siding_map::high_reach;
use crate::geom::{Geometry, Matrix4, Quaternion, v3};
use crate::js;
use crate::material::Mat;
use std::sync::Arc;

type P2 = [f64; 2];
/// 고가의 선로가 두 끝을 모두 두는 네모(x, z부터 x, z까지). 1호선의 다리(layer 1)는 동쪽이나 서쪽 끝이 이 밖이다.
const PLACE: [f64; 4] = [10990., 84770., 11470., 87010.];
/// 레일의 높이. 1호선의 레일(37.1 m)에서 10.1 m 위다. 앱의 아산역 지붕 용마루(레일 위 7.7 m)와 상판의 밑면 사이가 0.4 m 남는다.
/// 땅(30.6 m)에서 상판까지는 약 16 m로, 사진 52907에서 열차의 키로 거칠게 어림한 14 m보다 조금 높다. 기울기는 몰라 수평으로 둔다.
pub const RAIL: f64 = 47.2;
/// 상판의 윗면과 밑면. 선로마다 놓이는 바닥판의 밑을 0.1 m쯤 덮는다.
const TOP: f64 = RAIL - 0.8;
pub const UNDER: f64 = TOP - 1.2;
/// 바깥 선로에서 상판의 가장자리까지.
const EDGE: f64 = 3.4;
/// 고가가 달리는 쪽. 지도의 본선은 이 구간에서 1° 안으로 곧다.
const WAY: P2 = [0.2032, 0.9791];
/// 기둥 사이를 z로 잰 거리와 선로를 따라 잰 거리. 사진 52907에서 객차 하나에 두세 칸이다.
const STEP: f64 = 7.8;
const BAY: f64 = STEP / WAY[1];
/// 가로로 나란한 기둥의 가장 먼 간격과 기둥의 굵기.
const ROW: f64 = 8.5;
const POST: f64 = 1.5;
/// 상판의 밑면에서 가운데 보의 윗면까지와 보의 높이.
const MIDDLE: f64 = 6.;
const BEAM: f64 = 0.9;
/// 1호선 아산역의 가운데(지도의 두 본선 사이)와, 네 선로와 유리벽을 비우는 반너비. 이 사이에는 기둥을 세우지 않는다.
const STATION: [f64; 4] = [11442.9, 85843.7, 10716.8, 85991.4];
const CLEAR: f64 = 22.5;

/// 두 끝이 모두 고가의 네모 안인가.
pub fn high(ends: [P2; 2]) -> bool {
    ends.into_iter().all(|[x, z]| near(x, z, 0.))
}
fn near(x: f64, z: f64, room: f64) -> bool {
    let [a, b, u, v] = PLACE;
    // 고속선의 본선 하나는 지도에서 북쪽 끝이 꼭 이 네모의 변 위다.
    x > a - room && x < u + room && z >= b - room && z < v + room
}
/// 이 자리의 `room` 안이 고가의 밑인가.
pub fn over(x: f64, z: f64, room: f64) -> bool {
    near(x, z, 30.) && high_reach(z).is_some_and(|[a, b]| x > a - EDGE - room && x < b + EDGE + room)
}
/// 1호선 역의 선로와 승강장, 유리벽이 있는 자리인가.
pub fn in_station(x: f64, z: f64) -> bool {
    let [a, b, u, v] = STATION;
    let (dx, dz) = (u - a, v - b);
    js::abs((x - a) * dz - (z - b) * dx) < CLEAR * js::hypot(&[dx, dz])
}
/// 가운데가 250 m 칸 안에 있는 고가의 칸들. `shape`는 한 변이 1 m인 상자, `foot`은 기둥이 설 수 있는 자리의 땅 높이다.
pub fn draw(b: &Batch, shape: &Arc<Geometry>, cell: (i32, i32), foot: &dyn Fn(f64, f64) -> Option<f64>) {
    let (across, way) = (v3(WAY[1], 0., -WAY[0]), v3(WAY[0], 0., WAY[1]));
    let turn = *Quaternion::default().set_from_rotation_matrix(*Matrix4::new().make_basis(across, v3(0., 1., 0.), way));
    let count = js::floor((PLACE[3] - PLACE[1]) / STEP) as i32;
    for z in (0..count).map(|k| PLACE[1] + (f64::from(k) + 0.5) * STEP) {
        if js::floor(z / 250.) as i32 != cell.1 {
            continue;
        }
        let Some([left, right]) = high_reach(z) else { continue };
        let x = (left + right) / 2.;
        if js::floor(x / 250.) as i32 != cell.0 {
            continue;
        }
        let half = (right - left) / 2. * WAY[1] + EDGE;
        // 칸의 가운데에서 옆으로 `q`, 앞으로 `t`인 자리.
        let at = |q: f64, t: f64| [x + across.x * q + way.x * t, z + across.z * q + way.z * t];
        let block = |key: Mat, [q, t]: P2, [low, high]: P2, [w, l]: P2, color: u32| {
            let [x, z] = at(q, t);
            b.add(shape, key, Matrix4::new().compose(v3(x, (low + high) / 2., z), turn, v3(w, high - low, l)), color);
        };
        block(Mat::CEMENT, [0., 0.], [UNDER, TOP], [2. * half, BAY + 0.04], 0xa39f95);
        for side in [-1., 1.] {
            block(Mat::CEMENT, [side * (half - 0.15), 0.], [TOP, TOP + 0.9], [0.3, BAY + 0.04], 0xa8a59c);
        }
        let n = js::ceil((2. * half - 2.) / ROW);
        let gap = (2. * half - 2.) / n;
        let stands = |q: f64, t: f64| {
            let [x, z] = at(q, t);
            foot(x, z).filter(|ground| *ground < UNDER - 2.)
        };
        for i in 0..=n as i32 {
            let q = 1. - half + f64::from(i) * gap;
            let Some(ground) = stands(q, 0.) else { continue };
            block(Mat::COLUMN, [q, 0.], [ground - 0.8, UNDER], [POST, POST], 0xa6a399);
            block(Mat::CEMENT, [q, 0.], [UNDER - 0.7, UNDER], [1.9, 3.2], 0xa8a59c);
            // 가운데 보는 밑에 사람과 차가 지날 만큼 높을 때만 있다.
            let beam = [UNDER - MIDDLE - BEAM, UNDER - MIDDLE];
            if beam[0] < ground + 2.5 {
                continue;
            }
            if i < n as i32 && stands(q + gap, 0.).is_some() {
                block(Mat::CEMENT, [q + gap / 2., 0.], beam, [gap - POST, 0.9], 0xa39f95);
            }
            if (i == 0 || i == n as i32) && stands(q, BAY).is_some() {
                block(Mat::CEMENT, [q, BAY / 2.], beam, [0.9, BAY - POST], 0xa39f95);
            }
        }
    }
}

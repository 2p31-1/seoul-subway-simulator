//! `src/scene/building-clearance.ts`: building footprints cut back from the
//! carriageways of the road network.
use super::hanyang_seoul::on_hanyang_hill;
use super::road_network::{Road, RoadNetwork};
use super::seoul_facades::SeoulBlock;
use crate::js;

// All polygons use the same local offsets as seoul-buildings. Keep the
// building key, floor count, shop records and apartment identity intact.
fn outline(row: &SeoulBlock) -> Vec<f64> {
    let SeoulBlock { w, l, yaw, .. } = *row;
    if let Some(ring) = &row.outline {
        return ring.clone();
    }
    let (c, s) = (js::cos(yaw * 0.001) / 2., js::sin(yaw * 0.001) / 2.);
    let (a, b, d, e) = (w * c, w * s, l * s, l * c);
    vec![-a + d, -b - e, a + d, b - e, a - d, b + e, -a - d, -b + e]
}

pub fn inside_building(row: &SeoulBlock, mut x: f64, mut z: f64) -> bool {
    let SeoulBlock { x: cx, z: cz, w, l, yaw, .. } = *row;
    x -= cx;
    z -= cz;
    if js::max(x.abs(), z.abs()) > (w + l) * 0.5 + 2. {
        return false;
    }
    let Some(ring) = &row.outline else {
        let (c, s) = (js::cos(yaw * 0.001), js::sin(yaw * 0.001));
        return (x * c + z * s).abs() <= w * 0.5 && (z * c - x * s).abs() <= l * 0.5;
    };
    let mut inside = false;
    let mut j = ring.len().wrapping_sub(2);
    for i in (0..ring.len()).step_by(2) {
        let (a, b) = (ring[i + 1], ring[j + 1]);
        if (a > z) != (b > z) && x < ring[i] + (ring[j] - ring[i]) * (z - a) / (b - a) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn clip(p: &[f64], nx: f64, nz: f64, h: f64, single: bool) -> Vec<f64> {
    let mut out = vec![];
    let mut crossings = 0;
    let mut j = p.len().wrapping_sub(2);
    for i in (0..p.len()).step_by(2) {
        let a = nx * p[j] + nz * p[j + 1] - h;
        let b = nx * p[i] + nz * p[i + 1] - h;
        if a * b < 0. {
            // A half-plane can split a U-shaped footprint into separate wings.
            // Never join those pieces with a self-intersecting roof.
            if single {
                crossings += 1;
                if crossings > 2 {
                    return vec![];
                }
            }
            let t = a / (a - b);
            out.extend([p[j] + t * (p[i] - p[j]), p[j + 1] + t * (p[i + 1] - p[j + 1])]);
        }
        if b >= 0. {
            out.extend([p[i], p[i + 1]]);
        }
        j = i;
    }
    out
}

fn area(p: &[f64]) -> f64 {
    let mut sum = 0.;
    let mut j = p.len().wrapping_sub(2);
    for i in (0..p.len()).step_by(2) {
        sum += p[i] * p[j + 1] - p[j] * p[i + 1];
        j = i;
    }
    sum.abs() * 0.5
}

/// 윤곽 없이 네모로만 적혀 실제보다 큰 건물. 출구의 계단과 기둥이 그 속에 묻힌다. 건물의 가운데와,
/// 남길 쪽을 보는 방향, 그 방향으로 잰 새 벽의 자리다. 물린 거리는 어림이다.
const OVERSIZE: [([f64; 2], [f64; 2], f64); 1] = [
    // 둔전역 옆 상가. 계단과 건물 사이로 하늘이 보인다(25074).
    ([20865., 33195.], [0.996, 0.0896], -16.2),
];
/// 지도의 윤곽이 출구의 계단까지 덮는 건물. 건물의 가운데와, 계단이 서는 모서리를 도려낸 새 윤곽이다.
const NOTCHED: [([f64; 2], &[f64]); 1] = [
    // 건대입구 1번 출구 옆 19층. 지도(OSM)에서도 계단(way 1112204928)의 위 단이 윤곽 안으로 3.6 m 들어간다. 계단과 승강기와
    // 통로의 끝이 서는 남서쪽 모서리 약 8 m x 15 m만 비운다. 실제로 벽이 물러났는지, 위층이 계단을 덮는지는 확인하지
    // 못했다. 도려낸 크기는 앱의 계단에 0.9~1.1 m를 더한 추정이다.
    (
        [8050., 2795.],
        &[
            -26., -25., -13., -19., -16., -13., 28., 6., 26., 11., 31., 13., 27., 23., 22., 21., 21., 23., -25., 2.5, -19.4, -11., -26.6,
            -14., -25., -17., -29., -19.,
        ],
    ),
];
fn trimmed(row: &SeoulBlock) -> Option<Vec<f64>> {
    if let Some((_, ring)) = NOTCHED.iter().find(|(at, _)| !crate::material::WEB_LOOK && *at == [row.x, row.z]) {
        return Some(ring.to_vec());
    }
    let (_, [nx, nz], h) = OVERSIZE.iter().find(|(at, ..)| !crate::material::WEB_LOOK && *at == [row.x, row.z])?;
    Some(clip(&outline(row), *nx, *nz, *h, true))
}

/// Test the finite carriageway first. Extending every tangent into the
/// neighbouring block would cut off houses on bends and at T-junctions.
/// Returns the new outline, or none for a building clear of every road.
pub fn fit_building(row: &SeoulBlock, roads: &RoadNetwork) -> Option<Vec<f64>> {
    let SeoulBlock { x, z, w, l, .. } = *row;
    let campus = on_hanyang_hill(x, z);
    let radius = js::hypot(&[w, l]) * 0.5 + 1.;
    let reach = radius + 44.;
    let mut ring = trimmed(row);
    for i in ((x - reach) / 250.).floor() as i32..=((x + reach) / 250.).floor() as i32 {
        for j in ((z - reach) / 250.).floor() as i32..=((z + reach) / 250.).floor() as i32 {
            for id in roads.corrected((i, j)) {
                let road = &roads[id];
                let &Road { x: a, z: b, u, v, width, .. } = road;
                let walk = road.forward == 0. && road.back == 0.;
                if road.bridge || super::underpass::buried(road) || walk && !(campus && road.is_campus()) {
                    continue;
                }
                // Projecting apartment stairwells reach 1.32 m beyond the facade.
                let projection = if row.kind == 1. && row.h > 18. { 1.6 } else { 0.65 };
                let edge = width * 0.5
                    + projection
                    + if campus && road.divided && !road.freeway { if width >= 10. { 2.66 } else { 1.74 } } else { 0. };
                if x + radius + edge < js::min(a, u)
                    || x - radius - edge > js::max(a, u)
                    || z + radius + edge < js::min(b, v)
                    || z - radius - edge > js::max(b, v)
                {
                    continue;
                }
                let length = js::hypot(&[u - a, v - b]);
                if length < 0.1 {
                    continue;
                }
                let (dx, dz) = ((u - a) / length, (v - b) / length);
                let from = (a - x) * dx + (b - z) * dz;
                let to = from + length;
                let lateral = (a - x) * dz - (b - z) * dx;
                let sign = if lateral < 0. { -1. } else { 1. };
                if from >= radius || to <= -radius || lateral.abs() >= radius + edge {
                    continue;
                }
                let p = ring.clone().unwrap_or_else(|| outline(row));
                let (nx, nz, h) = (-dz * sign, dx * sign, edge - lateral.abs());
                let span = clip(&clip(&p, dx, dz, from, false), -dx, -dz, -to, false);
                if span.is_empty() || area(&clip(&clip(&span, -nx, -nz, -h, false), nx, nz, h - 2. * edge, false)) < 0.01 {
                    continue;
                }
                let mut best = clip(&p, nx, nz, h, true);
                // The mapped campus steps can bisect a coarse building rectangle.
                // Keep the larger wing even if the centre lies on the other side.
                if walk {
                    let other = clip(&p, -nx, -nz, edge + lateral.abs(), true);
                    if area(&other) > area(&best) {
                        best = other;
                    }
                }
                // At a road end the short return can preserve more of the facade.
                // Adjacent pieces of the same aligned street should produce one
                // continuous wall, not a notch at every centreline sample.
                let yaw = row.yaw * 0.001;
                let along = (dx * js::cos(yaw) + dz * js::sin(yaw)).abs();
                if (from > 0. || to < 0.) && (along < 0.96 || area(&best) < area(&p) * 0.35) {
                    let end = if from > 0. {
                        clip(&p, -dx, -dz, -from + 0.1, true)
                    } else {
                        clip(&p, dx, dz, to + 0.1, true)
                    };
                    if area(&end) > area(&best) {
                        best = end;
                    }
                }
                // Avoid slivers on real covered passages and mapped podiums.
                if area(&best) >= js::max(12., w * l * 0.23) {
                    ring = Some(best);
                }
            }
        }
    }
    ring
}

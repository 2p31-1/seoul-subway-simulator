//! 레일 윗면 기준 접촉선 높이에 맞춰 두 팔을 돌리고 습판은 수평으로 유지한다.
//! 모형의 기존 팔 길이와 무릎이 꺾인 쪽을 보존한다. 차량이나 바퀴의 좌표는 움직이지 않는다.
use super::fleet::TrainSpec;
use super::geometry::V;
use super::index::posed;
use crate::geom::{Euler, Matrix4, v3};

pub fn variable(code: &str) -> bool {
    matches!(code, "K1G" | "KoS")
}

/// 전동차 중심에서 두 습판 사이까지 앞쪽으로 간 거리. equipment::pantograph와 같은 좌표다.
pub fn shoe_offset(length: f64) -> f64 {
    length / 2. - 2.63 - 0.185
}

pub(super) fn hinges(f: &TrainSpec) -> [V; 3] {
    let z = -(f.length / 2. - 2.63);
    [
        [0., f.height + 0.195, z + 0.479],
        [0., f.height + (f.wire - f.height) * 0.504, z - 0.855],
        [0., f.wire - 0.139, z + 0.187],
    ]
}

/// 밑 관절과 머리의 위치를 잡고, 두 원의 교점 중 기존 팔꿈치와 같은 쪽을 고른다.
pub(super) fn raised([base, knee, mut head]: [V; 3], target: f64) -> [V; 3] {
    if (head[1] - target).abs() < 1e-10 {
        return [base, knee, head];
    }
    let sq = |p: V| (p[1] - knee[1]).powi(2) + (p[2] - knee[2]).powi(2);
    let (a, b) = (sq(base), sq(head));
    let sign = ((head[1] - base[1]) * (knee[2] - base[2]) - (head[2] - base[2]) * (knee[1] - base[1])).signum();
    head[1] = target;
    let (dy, dz) = (target - base[1], head[2] - base[2]);
    let span = dy.hypot(dz);
    let along = (a - b + span * span) / (2. * span);
    let across = sign * (a - along * along).max(0.).sqrt();
    let y = base[1] + (dy * along - dz * across) / span;
    let z = base[2] + (dz * along + dy * across) / span;
    [base, [knee[0], y, z], head]
}

/// 차체에 대한 각 팔의 회전 변화량.
pub(super) fn angles(rest: [V; 3], up: [V; 3]) -> [f64; 2] {
    let angle = |a: V, b: V| (b[2] - a[2]).atan2(b[1] - a[1]);
    [0, 1].map(|i| angle(up[i], up[i + 1]) - angle(rest[i], rest[i + 1]))
}

/// 전동차의 세 부품은 모두 차체에 직접 매단다. 팔 길이를 바꾸지 않고 각 부품의 원점을 이동한다.
pub(super) fn transforms(f: &TrainSpec, wire: f64) -> [Matrix4; 3] {
    let rest = hinges(f);
    let up = raised(rest, wire - 0.139);
    let [a, b] = angles(rest, up);
    [0, 1, 2].map(|i| {
        let turn = [a, b, 0.][i];
        let (s, c) = turn.sin_cos();
        let [_, y, z] = rest[i];
        posed(v3(0., up[i][1] - y * c + z * s, up[i][2] - y * s - z * c), Euler::new(turn, 0., 0.))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::fleet::get_train_spec;

    #[test]
    fn the_two_commuter_arms_stay_joined_and_the_shoes_touch() {
        for line in ["K1G", "KoS"] {
            let f = get_train_spec(line, None);
            let [base, knee, head] = hinges(&f);
            let point = |[x, y, z]: V, m| *v3(x, y, z).apply_matrix4(m);
            for i in 0..=48 {
                let wire = 4.6 + f64::from(i) * 0.01;
                let [a, b, c] = transforms(&f, wire);
                assert!(point(base, a).distance_to(point(base, Matrix4::new())) < 1e-8);
                assert!(point(knee, a).distance_to(point(knee, b)) < 1e-8);
                assert!(point(head, b).distance_to(point(head, c)) < 1e-8);
                for side in [-1., 1.] {
                    let shoe = [0., f.wire, -shoe_offset(f.length) + side * 0.14];
                    assert!((point(shoe, c).y - wire).abs() < 1e-8);
                }
            }
        }
    }
}

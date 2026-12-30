//! SHA-12 303편성에서 확인되는 두 와이퍼, 빗살, 자주색 두 줄과 객차의 독립 창.
//! 305편성 JUN-45는 옆 점검판의 비율만 참고했다. 303호의 정확한 축 간격과 회전각은 추정이다.
use super::*;

/// 같은 위치에 포개지던 두 축을 창 아래의 짧은 검정 받침 위로 나눈다.
pub(super) const PIVOT: f64 = 0.055;
pub(super) const SWEEP: f64 = 0.36;
pub(super) fn axis(s: f64) -> V {
    crate::train::intercity::normalize([s * 0.018, 0.50, -1.])
}

const SLATS: usize = 5;
const PITCH: f64 = 0.041;
fn slot(s: f64, u: f64, y: f64, out: f64) -> V {
    let x = s * (0.325 + 0.5375 * (y - 1.40) - u);
    [x, y, TIP + depth(x, y) - out]
}

fn grille(m: &CoachMesh, s: f64, near: bool) {
    // 폭 205mm인 빗살 무늬에서 어두운 각 홈의 중심은 반 피치에 있다.
    // 평면 띠 대신 앞머리의 깊이를 따라가고 가까이에서는 위로 접힌 금속 모서리도 보인다.
    let n = if near { 8 } else { 3 };
    for i in 0..SLATS {
        let center = (i as f64 + 0.5) * PITCH;
        let edge = |span: f64, out: f64| {
            (0..=n)
                .map(|k| slot(s, center + s * span, mix(1.435, 1.600, k as f64 / n as f64), out))
                .collect::<Vec<_>>()
        };
        let a = edge(-0.010, 0.006);
        let b = edge(0.010, 0.006);
        m.loft(RUBBERY, rgb(0x19191a), &b, &a, false);
        if near {
            for (d, bead) in [(-1., &a), (1., &b)] {
                let crest = edge(d * 0.012, 0.011);
                let back = edge(d * 0.016, -0.001);
                let join = |l: &[V], r: &[V], c| {
                    if d > 0. {
                        m.loft(COATED, c, l, r, false);
                    } else {
                        m.loft(COATED, c, r, l, false);
                    }
                };
                join(&crest, bead, rgb(0x79766d));
                join(&back, &crest, rgb(0xd6cdb9));
            }
        }
    }
}

fn stripe(d: f64) -> [f64; 3] {
    let bend = 1. - clamp((d - 5.66) / 1.94, 0., 1.);
    let y = if d < 5.66 {
        2.54 - 0.22 * (5.66 - d) - 0.09 * js::pow((2.8 - d).max(0.), 1.6)
    } else {
        2.71 - 0.17 * bend * bend
    };
    let fine = y + 0.05 + 0.05 * clamp((d - 1.5) / 1.5, 0., 1.);
    [y, 0.052 * clamp((d - 1.3) / 1.6, 0., 1.), fine]
}

fn enamel(m: &CoachMesh, s: f64, near: bool) {
    // 외피의 두 도장선을 따라가는 반광 코팅. 점검판 이음선과 승무원 출입문 손잡이는 피해 간다.
    for (a, b, n) in [
        (1.53_f64, 1.935, 4),
        (1.965, 2.735, 6),
        (2.765, 5.66, 12),
        (5.66, 6.255, 4),
        (7.145, 7.6, 2),
    ] {
        let n = if near { n * 2 } else { n };
        for thin in [false, true] {
            let start = if thin { a.max(1.70_f64) } else { a };
            let rim = |k: f64| {
                (0..=n)
                    .map(|j| {
                        let d = mix(start, b, j as f64 / n as f64);
                        let [y, w, fine] = stripe(d);
                        flank_at(s, d, if thin { fine + k * 0.009 } else { y + k * (w - 0.002) }, 0.004)
                    })
                    .collect::<Vec<_>>()
            };
            let c = if thin { rgb(0x231c22) } else { rgb(0x492a40) };
            m.loft(finish(0.22, 0.07, 0., 0.), c, &rim(s), &rim(-s), false);
        }
    }
}

pub(super) fn nose(m: &CoachMesh, near: bool) {
    for s in SIDES {
        grille(m, s, near);
        enamel(m, s, near);
        if !near {
            continue;
        }
        // 흰 점검판은 기존 도장 위에 가장자리와 잠금쇠만 붙인다. 창과 회사 표기는 없다.
        let hatch = |d, y| flank_at(s, d, y, 0.004);
        m.ring_with(RUBBERY, FRAME, &hatch, 3.86, 1.285, 0.288, 0.378, 0.054, 0.008, &hatch, 0.046, 4.);
        for d in [3.785, 3.935] {
            m.rod(IRON, GREY, hatch(d, 1.188), hatch(d, 1.225), 0.008, 6., 0.008, true);
        }
        m.housing(STEEL, DARK, hatch(3.866, 1.290), [0.016, 0.073, 0.026], 0.006, 'x', 2.);
        // 차호 바로 아래의 손톱 홈과 단부 나사.
        let notch = |d, y| flank_at(s, d, y, 0.008);
        m.rod(RUBBERY, DARK, notch(2.050, 1.180), notch(2.165, 1.180), 0.010, 6., 0.010, true);
        for d in [2.01, 2.69] {
            for y in [1.105, 1.955] {
                m.rod(STEEL, FRAME, flank_at(s, d, y, -0.004), notch(d, y), 0.011, 7., 0.011, true);
            }
        }
    }
}

/// 간단한 모형의 창. 기둥이 없는 유리만의 밝기. 산천의 그림에서 검은 기둥을 빼고 잰 값에 맞춘 추정이다.
const LONE_PANE: Finish = far_pane(0.55, 0.05, 0.55, 90.);
// 문에서 가장 가까운 창은 열리는 문짝과 95mm 떨어진다.
// 중·원경에서 창 사이의 불투명 차체 뒤에 유리를 겹치지 않는다.
pub(super) fn panes(m: &CoachMesh, kind: Kind, s: f64, near: bool) {
    for [a, b] in kind.bays() {
        if !near {
            flank(m, LONE_PANE, s, [1.866, 2.574], &[a - 0.009, b + 0.009], -0.014);
            continue;
        }
        let at = |z: f64, y: f64, out: f64| [s * (width(y) + out), y, z];
        let ring = |w: f64, out: f64| {
            let mut path = rounded((a + b) * 0.5, 2.220, b - a + 2. * w, 0.690 + 2. * w, 0.100 + w, 4.);
            if s > 0. {
                path.reverse();
            }
            // 세로 고무가 단면의 꺾임을 가로질러 차체 안으로 빠지지 않게 한다.
            let mut edge = Vec::with_capacity(path.len() + 2);
            for (&[z, y], &[_, next]) in path.iter().zip(path.iter().cycle().skip(1)) {
                edge.push(at(z, y, out));
                if y.min(next) < 2.35 && y.max(next) > 2.35 {
                    edge.push(at(z, 2.35, out));
                }
            }
            edge
        };
        let crown = ring(0.008, 0.008);
        m.loft(RUBBERY, rgb(0x302f33), &ring(0.023, 0.001), &crown, true);
        m.loft(RUBBERY, DARK, &crown, &ring(-0.002, -0.012), true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_wipers_clear_the_frame_and_each_others_half() {
        for s in SIDES {
            let (root, n, shape) = wiper(s, true);
            assert!((root[0] - s * PIVOT).abs() < 1e-8);
            let wipe = Motion::Turn(n, -s * SWEEP);
            let blade = shell::blade(s, root, 0.);
            for i in 0..=64 {
                let e = wipe.at(still(root), i as f64 / 64.).elements;
                let at = |[a, b, c]: V| -> V { std::array::from_fn(|k| a * e[k] + b * e[k + 4] + c * e[k + 8] + e[k + 12]) };
                // 허브의 양 끝 중심은 회전각과 무관하다. 양쪽이 다른 속도로 움직여도 반대편에 들어가지 않는다.
                for length in [-0.010, 0.050] {
                    let q = at(n.map(|v| v * length));
                    for k in 0..3 {
                        assert!((q[k] - root[k] - n[k] * length).abs() < 1e-8);
                    }
                }
                assert!(shape.body.vertices.iter().all(|v| s * at(v.position.map(f64::from))[0] > 0.010));
                for segment in blade.windows(2) {
                    for j in 0..=4 {
                        let [x, y, z] = at(along(segment[0], segment[1], j as f64 / 4.));
                        assert!(s * x > 0.033 && x.abs() < 0.825 - 0.045 * (y - 2.20) - 0.070);
                        assert!(y > 2.37 + 0.02 * x * x && y < 3.25 - 0.08 * x * x);
                        let (p, normal) = front(x, y);
                        let gap = (p[2] - z) * (-normal[2]);
                        assert!((0.002..0.024).contains(&gap), "{i} {gap}");
                    }
                }
            }
        }
    }

    #[test]
    fn diagonal_vents_end_before_the_headlight_and_stripe_clears_the_number() {
        for y in [1.435, 1.510, 1.600] {
            let seam = 0.385 + (0.605 - 0.385) * (y - 1.4) / (1.925 - 1.4);
            let [x, _, _] = slot(1., PITCH * 0.5 - 0.016, y, 0.);
            assert!(seam - x > 0.038);
        }
        for i in 0..=32 {
            let d = mix(2.07, 2.61, i as f64 / 32.);
            let [y, b, fine] = stripe(d);
            assert!(y - b > 1.510 + 0.135 + 0.020);
            assert!(fine - 0.011 > y + b);
        }
    }

    #[test]
    fn dark_backing_is_individual_and_clears_the_open_door() {
        for kind in [Kind::Middle, Kind::End, Kind::First] {
            let m = mesh();
            panes(&m, kind, 1., false);
            let geometry = m.take().body;
            let apertures = kind.bays();
            // 두 높이 구간의 네 삼각형, 한쪽 창당 4개다.
            assert_eq!(geometry.indices.len(), apertures.len() * 12);
            for tri in geometry.indices.chunks_exact(3) {
                let z = [0_usize, 1, 2].map(|k| {
                    let v = &geometry.vertices[tri[k] as usize];
                    assert_eq!(v.finish[3], 90);
                    f64::from(v.position[2])
                });
                assert!(z.iter().all(|p| *p > kind.door() + 1.20 + 0.62 + 0.080));
                assert!(apertures.iter().any(|[a, b]| z.iter().all(|p| *p > *a - 0.010 && *p < *b + 0.010)));
            }
        }
    }

    #[test]
    fn two_armed_cars_keep_the_lighting_and_triangle_budget() {
        let look = super::super::super::srt::LOOK;
        let n = |shape: &Shapes| shape.body.indices.len() / 3;
        let motion = arms().iter().map(n).sum::<usize>() + SIDES.into_iter().map(|s| n(&wiper(s, true).2)).sum::<usize>();
        for far in [false, true] {
            let shape = power_lod(&look, far);
            let count = n(&shape) + if far { 0 } else { motion };
            assert!(count < 9_000, "{count}");
            for (f, high) in [(2, true), (2, false), (3, false)] {
                assert!(
                    shape
                        .body
                        .vertices
                        .iter()
                        .any(|v| v.finish[3] == f && v.finish[2] > 0 && (v.position[1] > 3.20) == high)
                );
            }
        }
    }
}

//! 8200호대의 경사진 전두부와 장대형 객차의 외부 부품.
//! M10·M12의 모서리와 L1의 집전 장치, H9·M02의 문 위 렌즈를 참고한 형상 근사.
use super::*;

// 운전실 바깥쪽 완만한 두 모서리와 그 사이 사면. 각 점은 폭과 후퇴량을 0..1로 정규화한다.
const RETURN: [[f64; 2]; 6] = [[0., 0.], [0.10, 0.035], [0.255, 0.165], [0.79, 0.68], [0.95, 0.89], [1., 1.]];
const INNER: f64 = 1.18;
const CROWN: f64 = 3.86;

fn point(s: f64, d: f64, y: f64, extra: f64, [u, v]: [f64; 2]) -> V {
    let front = cab_nose(y) + extra;
    [s * (INNER + (cab_half(y) - INNER) * u), y, d * (front + v * (cab_edge(y) - front))]
}

// 창틀 아래는 기존 도장 높이를 유지한다. 윗단은 적색이 바깥쪽으로 갈수록
// 한 단씩 위로 감기도록 실제 삼각면 대각선에 맞춰 나눈다.
pub(super) fn panels(m: &CoachMesh, d: f64) {
    let sections = [
        (0.45, 0., BLUE),
        (1.32, 0., IVORY),
        (2.38, 0., RED),
        (2.78, 0., RED),
        (CAB_SHOULDER, 0., RED),
        (WINDSHIELD_TOP, 0., GREY),
        (LINING_TOP, 0.009, GREY),
        (3.78, -0.003, GREY),
        (3.833, -0.039, GREY),
        (CROWN, -0.116, GREY),
    ];
    for (i, pair) in sections.windows(2).enumerate() {
        let [(a, za, color), (b, zb, _)] = [pair[0], pair[1]];
        let lower = |s, k| point(s, d, a, za, RETURN[k]);
        let upper = |s, k| point(s, d, b, zb, RETURN[k]);
        if !(2.78..WINDSHIELD_TOP).contains(&a) {
            m.quad(PAINT, color, lower(-1., 0), lower(1., 0), upper(1., 0), upper(-1., 0), None, None, None);
        }
        for s in SIDES {
            for k in 0..RETURN.len() - 1 {
                let [p, q, r, t] = [lower(s, k), lower(s, k + 1), upper(s, k + 1), upper(s, k)];
                if a >= WINDSHIELD_TOP && i == 5 + k {
                    m.tri(PAINT, RED, p, q, r);
                    m.tri(PAINT, GREY, p, r, t);
                } else {
                    let coat = if a >= WINDSHIELD_TOP && i < 5 + k { RED } else { color };
                    m.quad(PAINT, coat, p, q, r, t, None, None, None);
                }
            }
        }
    }
}

// 위·아래 막음판도 전면 사면과 정점을 공유한다. 양 끝을 직사각 지붕으로 덮으면 귀가 튀어나온다.
pub(super) fn caps(m: &CoachMesh, d: f64) {
    for (y, extra, color) in [(0.45, 0., DARK), (CROWN, -0.116, GREY)] {
        for pair in RETURN.windows(2) {
            let p = |s, k| point(s, d, y, extra, pair[k]);
            m.quad(IRON, color, p(-1., 0), p(1., 0), p(1., 1), p(-1., 1), None, None, None);
        }
    }
}

pub(super) fn grab(m: &CoachMesh, s: f64, d: f64) {
    let foot = |y| point(s, d, y, 0., RETURN[2]);
    let rail = |y| [s * 1.29, y, d * 9.305];
    m.tube(STEEL, GREY, &[foot(1.736), rail(1.761), rail(2.012), foot(2.037)], 0.011, 7., false);
}

const PANES: usize = 6;
fn border(i: usize) -> f64 {
    0.06 + 1.09 * i as f64 / PANES as f64
}
pub(super) fn recess(x: f64) -> f64 {
    0.015 + 0.010 * x * x
}

#[cfg(test)]
pub(super) fn span(x: f64) -> [f64; 2] {
    let k = (0..PANES).find(|&i| x <= border(i + 1)).expect("창 바깥");
    [border(k), border(k + 1)]
}

pub(super) fn windshield(shell: &Shell, s: f64, d: f64) {
    let m = &shell.body;
    let skin = |x, y| [x, y, d * cab_nose(y)];
    // 고무의 끝을 유리보다 4mm 앞에 두어 긴 직선부의 현과 곡면이 교차하지 않게 한다.
    let lip = |x, y| [x, y, d * (cab_nose(y) - recess(x) + 0.004)];
    m.ring_with(RUBBERY, DARK, &skin, s * 0.607, 3.205, 1.146, 0.85, 0.002, 0.041, &lip, 0.018, 3.);
    let glazing = |x, y| [x, y, d * (cab_nose(y) - recess(x))];
    let pane = if shell.cab_interior { &shell.window } else { m };
    for i in 0..PANES {
        pane.sheet(COATED, PANE, &glazing, s * border(i), 2.81, s * border(i + 1), 3.60, None);
    }
    let pivot = wiper_origin(s, d);
    m.rod(
        STEEL,
        CAST,
        skin(pivot[0], pivot[1]),
        pivot,
        0.031,
        if shell.near { 9. } else { 6. },
        0.031,
        true,
    );
}

pub(super) fn pantograph_supports(m: &CoachMesh, near: bool) {
    for s in SIDES {
        if near {
            // 앞쪽 인입선은 접힌 팬터 받침의 단자에서 시작한다.
            let lead = |y| [s * 0.46, y, -4.62];
            m.rod(STEEL, GRIME, lead(4.084), lead(4.133), 0.031, 8., 0.022, true);
        } else {
            for z in [4.62, 5.86] {
                for x in [[s * 0.46, -z], [s * 0.42, z]] {
                    m.box_(IRON, rgb(0x693e31), [x[0], 3.963, x[1]], [0.129, 0.206, 0.129]);
                }
            }
            m.box_(STEEL, CAST, [s * 0.42, 4.077, 5.24], [0.058, 0.058, 1.51]);
        }
    }
    if !near {
        m.box_(STEEL, CAST, [0., 4.086, PIVOT[2]], [0.89, 0.066, 0.066]);
    }
}

// 렌즈 색만 관찰됐다. 문 개폐나 출발 신호를 가정해 자체 발광시키지 않는다.
pub(super) fn door_light(m: &CoachMesh, near: bool, s: f64, z: f64) {
    let at = |x| [s * x, 3.156, z];
    let n = if near { 12. } else { 6. };
    m.rod(IRON, DARK, at(1.598), at(1.627), 0.056, n, 0.053, true);
    if near {
        m.rod(STEEL, GREY, at(1.626), at(1.636), 0.046, n, 0.042, true);
    }
    m.rod(
        finish(0.18, 0.04, 0., 0.),
        rgb(0xd8882e),
        at(if near { 1.635 } else { 1.626 }),
        at(1.654),
        0.037,
        n,
        0.029,
        true,
    );
    if near {
        m.rod(COATED, rgb(0xffb54e), at(1.653), at(1.659), 0.029, n, 0.019, true);
    }
}

// 객차 대차의 축상과 제동부는 대차 틀에 남기고, 바퀴 자체는 회전 마디에서만 그린다.
// J3·J4·J6에 보이는 큰 스프링과 외측 지지점의 상대 위치를 기준으로 한다.
pub(super) fn suspension(m: &CoachMesh, near: bool, s: f64, z: f64, spacing: f64, r: f64) {
    let top = if r > 0.5 { 1.16 } else { 1.02 };
    let h = r + 0.11;
    for d in SIDES {
        let center = z + spacing * 0.125 * d;
        let axle = z + spacing * 0.5 * d;
        if near {
            for (y, p) in [(h, center), (top - 0.036, center + 0.28 * d)] {
                m.box_(IRON, CAST, [s * 1.158, y, p], [0.196, 0.083, 0.092]);
                m.rod(STEEL, GRIME, [s * 1.246, y, p], [s * 1.272, y, p], 0.033, 8., 0.029, true);
            }
            m.box_(IRON, DARK, [s * 1.105, r - 0.116, axle], [0.194, 0.043, 0.584]);
            // 제륜자 쪽 보강 링크와 아래 스프링 받침을 잇는다.
            m.rod(
                IRON,
                CAST,
                [s * 1.136, r - 0.119, axle + d * 0.242],
                [s * 1.159, h + 0.104, axle + d * 0.27],
                0.031,
                7.,
                0.034,
                true,
            );
        } else {
            let spring = |y| [s * 1.035, y, center];
            m.rod(RUBBERY, DARK, spring(h + 0.107), spring(top), 0.172, 6., 0.16, true);
            m.rod(IRON, GRIME, [s * 1.13, r, axle], [s * 1.271, r, axle], 0.153, 7., 0.119, true);
            m.box_(IRON, CAST, [s * 1.108, r - 0.092, axle], [0.155, 0.09, 0.592]);
        }
    }
}

// 박스 하단과 승강문 사이 이음. 밝은 하부 외판을 관통하지 않게 같은 곡선을 따라간다.
pub(super) fn coach_trim(m: &CoachMesh, s: f64) {
    let face = |z, y| [s * (coach_half(y) + 0.002), y, z];
    m.sheet(STEEL, rgb(0xabadad), &face, -10.508, 1.016, 10.508, 1.034, None);
    for sign in SIDES {
        let z = sign * 10.506;
        m.sheet(IRON, CAST, &face, z - 0.004, 1.034, z + 0.004, 1.89, None);
    }
    for i in 0..9 {
        let z = FIRST + PITCH * i as f64;
        // 유리 아래 얇은 압착 테와 하단의 배수 홈.
        m.box_(STEEL, CAST, [s * 1.606, 2.007, z], [0.016, 0.013, 1.45]);
        for d in SIDES {
            let p = z + d * 0.617;
            m.sheet(RUBBERY, DARK, &side_at(s * 1.615), p - 0.029, 2.004, p + 0.029, 2.010, None);
        }
    }
}

// K8의 노출 끝문. 가로 띠와 손잡이는 문짝에 고정한다.
// 첫 객차 기관차 쪽의 닫힌 끝문은 편성에 맞춘 추정이다.
fn end_leaf(shell: &Shell, d: f64, end: f64) {
    use crate::train::geometry::rounded;
    let m = &shell.body;
    let plane = |z: f64| flat_at(d * (end + z));
    let edge = |z, y, w, h, radius| {
        rounded(0., y, w, h, radius, 4.)
            .into_iter()
            .map(|[x, y]| plane(z)(x, y))
            .collect::<Vec<_>>()
    };
    let inner = edge(-0.074, 2.135, 0.865, 1.823, 0.102);
    let outer = edge(-0.055, 2.135, 0.865, 1.823, 0.102);
    let seal = edge(-0.054, 2.465, 0.452, 0.769, 0.094);
    let glass = edge(-0.065, 2.465, 0.398, 0.718, 0.085);
    let frame = |a: &[V], b: &[V]| m.loft(STEEL, rgb(0xbebebb), a, b, true);
    frame(&inner, &outer);
    frame(&outer, &seal);
    if shell.near {
        frame(&edge(-0.074, 2.465, 0.452, 0.769, 0.094), &inner);
    }
    m.loft(RUBBERY, DARK, &seal, &glass, true);
    if shell.near {
        m.loft(RUBBERY, DARK, &glass, &edge(-0.074, 2.465, 0.452, 0.769, 0.094), true);
        // 우리 전조등은 눈높이의 점 하나로 셈하므로, 곧은 유리에서는 되비친 빛이 창을 통째로 희게 채운다. 실제 등은 훨씬 낮아
        // 되비친 모습이 창 밑의 문짝에 놓인다. 면은 그대로 두고 노멀만 6도 숙여 그 빛이 창을 벗어나게 한다.
        let bent = [[0., -0.0995, 0.995]; 4];
        for i in (1..glass.len() - 2).step_by(2) {
            shell.window.quad(COATED, PANE, glass[0], glass[i], glass[i + 1], glass[i + 2], None, Some(&bent), None);
        }
    } else {
        // 중경에서는 뒷판 없이 근경의 유리와 같은 면에 불투명한 창 하나만 붙인다.
        let pane = if shell.lights.saloon { TAIL_PANE } else { DARK_TAIL_PANE };
        inlay(m, [(pane, AISLE, glass)]);
    }
    m.box_(STEEL, CAST, [0., 1.943, d * (end - 0.052)], [0.841, 0.027, 0.021]);
    m.box_(STEEL, CAST, [-d * 0.317, 2.064, d * (end - 0.026)], [0.037, 0.187, 0.063]);
}

pub(super) fn tail(shell: &Shell, d: f64, end: f64, detailed: bool) {
    let m = &shell.body;
    // 외부 물끊기 테에서 알루미늄 문틀까지 폭비 약 0.375.
    m.ring_with(
        STEEL,
        GREY,
        &flat_at(d * (end + 0.001)),
        0.,
        2.135,
        1.2,
        2.127,
        0.215,
        0.05,
        &flat_at(d * (end + 0.069)),
        0.183,
        4.,
    );
    if detailed {
        end_leaf(shell, d, end);
    } else {
        let edge = |z: f64, y, w, h, r| -> Vec<V> {
            crate::train::geometry::rounded(0., y, w, h, r, 4.).into_iter().map(|[x, y]| [x, y, d * (end - z)]).collect()
        };
        let pane = if shell.lights.saloon { TAIL_PANE } else { DARK_TAIL_PANE };
        inlay(
            m,
            [
                (STEEL, rgb(0xbebebb), edge(0.055, 2.134, 0.865, 1.823, 0.102)),
                (RUBBERY, DARK, edge(0.055, 2.465, 0.452, 0.769, 0.094)),
                (pane, AISLE, edge(0.055, 2.465, 0.398, 0.718, 0.085)),
            ],
        );
    }
}

pub(super) fn front_partition() -> Shapes {
    let shell = Shell::new(true);
    end_leaf(&shell, -1., END);
    shell.body.ring_with(
        RUBBERY,
        DARK,
        &flat_at(-END + 0.002),
        0.,
        2.135,
        1.024,
        1.963,
        0.145,
        0.089,
        &flat_at(-END + 0.062),
        0.092,
        4.,
    );
    shell.pack()
}

// 굽은 선로에서는 각 반쪽이 제 차량을 따른다. 기존 233mm 주름막 너머로 내밀지 않는다.
// 승객 보행이나 차간 연결판의 관절 구동은 별개다.
pub(super) fn passage(m: &CoachMesh, d: f64) {
    let z = d * (END + 0.110);
    m.box_(STEEL, rgb(0x797c7c), [0., FLOOR - 0.021, z], [0.96, 0.042, 0.246]);
    for k in 0..4 {
        let p = d * (END + 0.027 + 0.054 * k as f64);
        m.sheet(STEEL, GRIME, &top_at(FLOOR + 0.001), -0.423, p - 0.003, 0.423, p + 0.003, None);
    }
    for s in SIDES {
        m.box_(RUBBERY, CAST, [s * 0.501, 2.13, z], [0.046, 1.88, 0.246]);
    }
    m.box_(RUBBERY, CAST, [0., 3.082, z], [1.048, 0.028, 0.246]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_cabs_keep_the_front_panes_but_the_fallback_stays_opaque() {
        let near = locomotive(true, RUNNING);
        let middle = locomotive(false, RUNNING);
        let shell = Shell::new(false);
        locomotive_shell(&shell);
        let far = shell.pack();
        let front = |g: &CoachGeometry| {
            g.vertices
                .iter()
                .filter(|v| {
                    let [x, y, z] = v.position.map(f64::from);
                    (2.809..3.601).contains(&y) && (0.059..1.151).contains(&x.abs()) && (z.abs() - cab_nose(y) + recess(x)).abs() < 1e-5
                })
                .copied()
                .collect::<Vec<_>>()
        };
        assert_eq!(middle.glass.indices.len(), 4 * PANES * 6);
        assert_eq!(middle.glass.vertices.len(), 4 * PANES * 4);
        assert_eq!(front(&near.glass), middle.glass.vertices);
        assert!(front(&middle.body).is_empty() && front(&near.body).is_empty());
        assert!(far.glass.indices.is_empty() && far.text.indices.is_empty());
        assert!(front(&far.body).iter().map(|v| v.position).eq(middle.glass.vertices.iter().map(|v| v.position)));
    }

    #[test]
    fn front_glass_keeps_its_backing_with_the_cab_light_on_and_off() {
        // 앞창 안쪽을 정면으로 보았을 때 가장 먼저 만나는 면. 원화의 휘도는 따로 확인한다.
        fn hit(g: &CoachGeometry, d: f64, u: f64, y: f64) -> (f64, [u8; 4], [u8; 4]) {
            let q = [-d * u, y, 0.];
            let area = |a: V, b: V, c: V| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            let mut best = (0., [0; 4], [0; 4]);
            for t in g.indices.chunks_exact(3) {
                let [a, b, c] = [0_usize, 1, 2].map(|i| g.vertices[t[i] as usize].position.map(f64::from));
                let det = area(a, b, c);
                if det.abs() < 1e-10 {
                    continue;
                }
                let weights = [area(q, b, c), area(a, q, c), area(a, b, q)].map(|n| n / det);
                if weights.iter().any(|w| *w < -1e-7) {
                    continue;
                }
                let z = d * (weights[0] * a[2] + weights[1] * b[2] + weights[2] * c[2]);
                if z > best.0 && z < cab_nose(y) - recess(u) {
                    let v = &g.vertices[t[0] as usize];
                    best = (z, v.color, v.finish);
                }
            }
            best
        }
        for cab in [true, false] {
            let lights = Lights { cab, ..RUNNING };
            let near = locomotive(true, lights);
            let middle = locomotive(false, lights);
            for d in SIDES {
                let shade = cab_nose(3.44) - 0.161;
                for (u, y, depth) in [(-0.607, 3.44, shade), (0.607, 3.44, shade), (-0.49, 3.23, 5.964), (0.811, 3.082, 7.225)] {
                    let (z, color, finish) = hit(&near.body, d, u, y);
                    let (other, paint, surface) = hit(&middle.body, d, u, y);
                    assert!((z - depth).abs() < 1e-5 && (other - z).abs() < 1e-5, "{d} {u} {y} {z} {other}");
                    assert_eq!((paint, surface), (color, finish));
                    assert_eq!(surface[2] > 4, cab);
                }
            }
        }
    }

    #[test]
    fn windscreen_glass_and_cheek_boundaries() {
        for d in SIDES {
            for s in SIDES {
                let cabin = Shell::new(true);
                windshield(&cabin, s, d);
                let glass = cabin.pack().glass;
                assert_eq!(glass.indices.len(), PANES * 6);
                let mut boundaries = [false; PANES + 1];
                for v in &glass.vertices {
                    let [x, y, z] = v.position.map(f64::from);
                    let i = (0..=PANES).find(|&k| (s * x - border(k)).abs() < 1e-5).unwrap();
                    boundaries[i] = true;
                    assert!((cab_nose(y) - d * z - recess(x)).abs() < 1e-5);
                }
                assert!(boundaries.iter().all(|&hit| hit));
                for (y, extra) in [(0.45, 0.), (CAB_SHOULDER, 0.), (LINING_TOP, 0.009), (CROWN, -0.116)] {
                    let row = RETURN.map(|uv| point(s, d, y, extra, uv));
                    let [x, _, z] = row[row.len() - 1];
                    assert!((x * s - cab_half(y)).abs() < 1e-8 && (z * d - cab_edge(y)).abs() < 1e-8);
                    assert!(row.windows(2).all(|p| s * (p[1][0] - p[0][0]) > 0. && d * (p[0][2] - p[1][2]) > 0.));
                }
            }
        }
    }

    #[test]
    fn wheels_touch_the_rail_tread_at_rest() {
        for r in [0.43, 0.625] {
            for near in [false, true] {
                let shell = Shell::new(near);
                wheel_pair(&shell.body, near, r, 0., r);
                let geometry = shell.pack().body;
                for s in SIDES {
                    // 차륜 안쪽 플랜지의 더 낮은 정점은 접촉면에서 제외한다.
                    let at_rail = geometry.vertices.iter().filter_map(|v| {
                        let [x, y, _] = v.position.map(f64::from);
                        ((s * x - 0.83).abs() < 1e-5).then_some(y)
                    });
                    assert!(at_rail.fold(f64::INFINITY, f64::min).abs() < 1e-6);
                }
            }
        }
    }
}

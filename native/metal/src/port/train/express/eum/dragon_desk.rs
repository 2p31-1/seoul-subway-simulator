//! 2024년 4월 공개된 청룡 운전실 사진을 바탕으로 한 고정물.
//! https://www.news1.kr/photos/6611332
//! 거치 단말이 601호에 항상 붙어 있는지는 확인되지 않았다. 암의 관절과 높이는 모형 추정이다.
use super::super::cheongryong::LONG;
use super::*;

const TRIM: Finish = finish(0.60, 0.02, 0.20, 24.);

// 왼쪽 이중 바늘계 위. 표시부는 경사를 주지 않고 거치 암 쪽을 뒤로 둔다.
fn tablet(u: f64, v: f64, h: f64) -> V {
    let (s, c) = (-62_f64).to_radians().sin_cos();
    let r = 0.835 - h;
    [EYE[0] + s * r + c * u, 2.636 + v, EYE[2] - c * r + s * u]
}

fn mount(m: &CoachMesh) {
    let (s, c) = (-66_f64).to_radians().sin_cos();
    let joint = |h| [EYE[0] + 1.046 * s, h, EYE[2] - 1.046 * c];
    m.rod(RUBBERY, BLACK, joint(2.447), joint(2.473), 0.033, 10., 0.031, true);
    m.rod(TRIM, GREASE, joint(2.472), joint(2.565), 0.015, 8., 0.013, true);
    m.rod(IRON, BLACK, joint(2.545), joint(2.578), 0.023, 10., 0.023, true);
    let elbow = joint(2.561);
    let socket = tablet(-0.018, -0.015, -0.028);
    m.rod(TRIM, BLACK, elbow, socket, 0.013, 8., 0.015, true);
    m.rod(IRON, GREASE, socket, tablet(-0.018, -0.015, -0.006), 0.026, 10., 0.025, true);
    // 빈 유리면과 얇은 검은 프레임. 사진 속 화면·실제 상표는 넣지 않는다.
    let back = |u, v| tablet(u, v, -0.012);
    let front = |u, v| tablet(u, v, 0.005);
    let glass = |u, v| tablet(u, v, 0.003);
    m.round(TRIM, BLACK, &back, 0., 0., 0.264, 0.169, 0.014, 3.);
    m.ring_with(RUBBERY, BLACK, &back, 0., 0., 0.264, 0.169, 0.014, 0.002, &front, 0.012, 3.);
    m.ring_with(TRIM, SEAM, &front, 0., 0., 0.260, 0.165, 0.012, 0.012, &glass, 0.005, 3.);
    m.round(GLOSS, SMOKE, &glass, 0., 0., 0.236, 0.141, 0.005, 3.);
}

// 본체의 차양을 따라가는 덧판 두 개. 같은 지붕 곡면에서 안쪽으로 내려붙인다.
fn shades(m: &CoachMesh) {
    const TILES: usize = 5;
    let top = LONG.deck();
    let b = LONG.screen[1];
    for s in SIDES {
        let side = |d, x: f64| top(d, s * x);
        for (margin, back, face, tint) in [(0., -0.098, -0.109, FRAMES), (0.007, -0.108, -0.114, rgb(0xb7b9b9))] {
            let ds = span(b - 0.203 + margin, b - 0.073 - margin, 3);
            let inner = 0.126 + margin;
            let outer = |d| windscreen(&LONG, d) - 0.169 - margin;
            sheet(m, TRIM, tint, &side, &ds, &|_| inner, &outer, TILES, face);
            // 옆면도 표면과 같은 간격으로 나눠 차양과 덧판을 잇는다.
            let rim = |lift| {
                let point = |i: usize, j: usize| {
                    let d = ds[i];
                    raise(facing(&side, d, mix(inner, outer(d), j as f64 / TILES as f64)), lift)
                };
                (0..3)
                    .map(|i| point(i, 0))
                    .chain((0..TILES).map(|j| point(3, j)))
                    .chain((1..=3).rev().map(|i| point(i, TILES)))
                    .chain((1..=TILES).rev().map(|j| point(0, j)))
                    .collect::<Vec<_>>()
            };
            m.loft(TRIM, tint, &rim(back), &rim(face), true);
        }
    }
}

// 오른쪽 보조 상자 위, 기존 손잡이 뒤쪽의 빈 곳. 사진에는 녹색 키 일부만 보여 수량과 기능은 추정이다.
fn auxiliary(m: &CoachMesh) {
    let z = EYE[2] + 0.476;
    // 상판 안쪽 x=.885와 서류 왼쪽 끝 x=.995 사이.
    let x = 0.940;
    m.housing(TRIM, BLACK, [x, 2.140, z], [0.088, 0.050, 0.230], 0.012, 'y', 2.);
    m.box_(GLOSS, SMOKE, [x, 2.166, z - 0.052], [0.063, 0.005, 0.081]);
    for i in 0..3 {
        for j in 0..2 {
            let col = if j == 0 { rgb(0x53846c) } else { rgb(0x93a1a0) };
            m.box_(
                indoor(0.43),
                col,
                [x + 0.023 * (i as f64 - 1.), 2.169, z + 0.021 + 0.039 * j as f64],
                [0.017, 0.012, 0.026],
            );
        }
    }
}

fn seat(m: &CoachMesh) {
    // 청색 등판과 목 받침을 잇고, 팔걸이 아래에는 안쪽으로 꺾인 지지대를 둔다.
    for s in SIDES {
        // 좌판 뒤 끝과 등받이 하단 사이 45 mm를 잇는다.
        m.box_(TRIM, GREASE, [s * 0.128, CAB_FLOOR + 0.507, CHAIR + 0.223], [0.038, 0.136, 0.060]);
        let shaft = |h| [s * 0.086, CAB_FLOOR + h, CHAIR + 0.287];
        m.rod(STEEL, FRAMES, shaft(1.158), shaft(1.224), 0.009, 7., 0.009, true);
        let brace = [
            [s * 0.2, CAB_FLOOR + 0.406, CHAIR + 0.13],
            [s * 0.284, CAB_FLOOR + 0.437, CHAIR + 0.13],
            [s * 0.29, CAB_FLOOR + 0.666, CHAIR + 0.13],
        ];
        m.tube(TRIM, GREASE, &brace, 0.014, 7., false);
        m.housing(
            TRIM,
            rgb(0x385883),
            [s * 0.182, CAB_FLOOR + 0.867, CHAIR + 0.211],
            [0.071, 0.46, 0.050],
            0.021,
            'z',
            2.,
        );
    }
}

// 가로 표시기 아래 붉은 원형 단추 옆의 녹색 사각 둘.
// 기존 좌표와 경사에 맞추고, 고무 틀부터 윗면까지만 올린다.
fn switches(m: &CoachMesh) {
    for deg in [-31.5_f64, -27.] {
        let (s, c) = deg.to_radians().sin_cos();
        let point = |u: f64, v: f64, h: f64| {
            let r = 0.80 + v;
            [EYE[0] + s * r + c * u, 2.170 + (r - 0.50) * 0.083 + h, EYE[2] - c * r + s * u]
        };
        let ring = |w: f64, h: f64| [point(-w, -w, h), point(w, -w, h), point(w, w, h), point(-w, w, h)];
        let seat = ring(0.019, 0.008);
        let cap = ring(0.013, 0.017);
        m.loft(STEEL, FRAMES, &ring(0.020, -0.002), &seat, true);
        m.loft(RUBBERY, SEAM, &seat, &ring(0.014, 0.008), true);
        m.loft(TRIM, rgb(0x226341), &ring(0.014, 0.008), &cap, true);
        m.quad(indoor(0.55), rgb(0x57a670), cap[0], cap[1], cap[2], cap[3], None, None, None);
        m.sheet(indoor(0.4), IVORY, &|u, v| point(u, v, 0.002), -0.019, -0.038, 0.019, -0.028, None);
    }
}

pub(super) fn detail(m: &CoachMesh) {
    mount(m);
    shades(m);
    auxiliary(m);
    seat(m);
    switches(m);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tablet_clears_pressure_dial_and_centre_view() {
        let m = mesh();
        mount(&m);
        let mut down = 0_f64;
        for v in &m.take().body.vertices {
            let [x, y, z] = v.position.map(f64::from);
            let r = x.hypot(EYE[2] - z);
            assert!(x < -0.62 && x.abs() > EYE[2] - z);
            assert!(y < EYE[1] - 0.05 && y < LONG.deck()(z + CAB_HALF, x)[1] - 0.1);
            down = down.max((EYE[1] - y) / r);
        }
        let dial = panel_at(4);
        for i in 0..64 {
            let (s, c) = (i as f64 * js::PI / 32.).sin_cos();
            let [x, y, z] = dial(0.020 + s * 0.066, 0.075 + c * 0.066, 0.035);
            assert!(y + down * x.hypot(EYE[2] - z) < EYE[1] - 0.007);
        }
        shades(&m);
        assert!(m.take().body.vertices.iter().all(|v| f64::from(v.position[1]) > EYE[1] + 0.10));
    }

    #[test]
    fn both_ends_have_six_controls_and_separate_lights() {
        for index in [0, LONG.cars.len() - 1] {
            for lights in [RUNNING, Lights { cab: false, ..RUNNING }, Lights { desk: false, ..RUNNING }] {
                let (mut model, mut car, mut controls) = (Model::default(), Car::default(), Controls::new());
                car.turned = LONG.cars[index].turned;
                desk::install(&mut model, &mut car, &LONG, index, 0, lights, &mut controls);
                assert_eq!((controls.len(), car.near.len(), car.middle.len()), (6, 6, 0));
                for name in ["speed", "pressure_main", "pressure_brake", "reverser", "brake", "throttle"] {
                    let &(_, _, node, home, _) = controls.iter().find(|c| c.0 == index && c.1 == name).unwrap();
                    assert_eq!(home.elements, model.nodes[node].local.elements);
                    let draw = model.draws.iter().find(|d| d.node == node).unwrap();
                    let Shape::Coach(g) = &draw.shape else { panic!() };
                    let lit = g.vertices.iter().any(|v| v.finish[2] > 0);
                    assert_eq!(lit, if name == "speed" { lights.desk } else { lights.cab });
                }
            }
        }
    }

    #[test]
    fn dragon_accessories_use_their_own_circuits() {
        let m = mesh();
        auxiliary(&m);
        for v in &m.take().body.vertices {
            let [x, _, z] = v.position.map(f64::from);
            assert!((0.895..0.985).contains(&x) && z > EYE[2] + 0.28);
        }
        detail(&m);
        let body = Shapes::pack(m, mesh(), mesh()).body;
        assert!(body.indices.len() / 3 < 1100);
        for lights in [Lights { desk: false, ..RUNNING }, Lights { cab: false, ..RUNNING }] {
            let wired = lights.wire(&body, true);
            let lit = |part| wired.vertices.iter().any(|v| v.finish[3] == part && v.finish[2] > 0);
            assert_eq!(lit(24), lights.cab);
            assert_eq!(lit(1), lights.desk);
        }
    }
}

//! 이음과 청룡의 공통 운전대. 앞을 -Z로 본 제어차 안의 좌표이며 반대쪽은 제어차 전체가 돌아간다.
//! https://www.hyundaimotorgroup.com/ko/story/CONT0000000000220468
//! https://www.kr.or.kr/krphoto/view.do?boardID=1&cate2=025&seqNo=2021-003007
//! 사진에서 압력계와 두 세로판, 서류대 양옆의 손잡이, 오른쪽 주름대가 보인다.
//! 손잡이별 기능과 각도, 바늘의 색에 따른 회로 구분은 게임용 추정이다.
use super::*;

const DIM: Finish = finish(0.60, 0.02, 0.20, 24.);
const INK: f64 = rgb(0x15171a);
const AXIS_X: V = [1., 0., 0.];
const AXIS_Z: V = [0., 0., 1.];

// cockpit의 부채꼴 책상 위, 눈금판 윗면 중심. 손잡이는 슬롯의 긴 방향으로 돈다.
fn pivot(deg: f64, r: f64) -> V {
    let t = deg.to_radians();
    [EYE[0] + r * t.sin(), 2.180 + (r - 0.50) * 0.083, EYE[2] - r * t.cos()]
}

// 쇠줄기, 좁은 목, 손 안쪽으로 불룩한 짙은 손잡이. 고무캡은 끝으로 갈수록 다시 좁아진다.
fn handle(m: &CoachMesh, p: V, tip: V) {
    let along_bar = |u| along(p, tip, u);
    m.rod(STEEL, rgb(0x85888b), along_bar(-0.04), along_bar(0.70), 0.007, 8., 0.006, true);
    m.rod(DIM, INK, along_bar(0.60), along_bar(0.68), 0.009, 10., 0.013, true);
    m.rod(RUBBERY, BLACK, along_bar(0.68), along_bar(0.91), 0.013, 10., 0.018, false);
    m.rod(DIM, BLACK, along_bar(0.91), tip, 0.018, 10., 0.011, true);
}

// 하단 두 줄은 기능을 추측해 쓰지 않는다. 경사진 판 안에 밝은 테와 어두운 키를 넣는다.
fn keypad(m: &CoachMesh, k: usize) {
    let at = panel_at(k);
    let [_, _, _, w, h, _] = PANELS[k];
    for row in 0..2 {
        for col in 0..6 {
            let u = (col as f64 - 2.5) * 0.022;
            let v = -0.5 * h - 0.006 - row as f64 * 0.013;
            let ring = |x: f64, y: f64, d: f64| [at(u - x, v - y, d), at(u + x, v - y, d), at(u + x, v + y, d), at(u - x, v + y, d)];
            let top = ring(0.007, 0.004, 0.0155);
            m.loft(indoor(0.41), rgb(0x9eaaa8), &ring(0.0085, 0.0055, 0.0105), &top, true);
            let [a, b, c, d] = top;
            m.quad(DIM, INK, a, b, c, d, None, None, None);
            m.sheet(
                indoor(0.48),
                IVORY,
                &|x, y| at(x, y, 0.016),
                u - 0.002,
                v - 0.0008,
                u + 0.002,
                v + 0.0008,
                None,
            );
        }
    }
    // 양쪽 화면 위의 작은 녹색 표시창. 예비판도 화면과는 별도다.
    let lamp = |d| at(-0.5 * w + 0.010, 0.5 * h + 0.011, d);
    m.rod(DIM, BLACK, lamp(0.009), lamp(0.014), 0.0065, 8., 0.0055, true);
    m.rod(indoor(0.95), rgb(0x84ec96), lamp(0.014), lamp(0.0155), 0.0038, 8., 0.0035, true);
}

/// 기존 상판의 홈과 주름 덮개는 그대로 쓴다. 역할을 알 수 없는 두 봉은 고정 부품이다.
pub(super) fn detail(m: &CoachMesh, _text: &CoachMesh, _stock: &Stock) {
    for k in [1, 2] {
        keypad(m, k);
    }
    let [x, y, z] = pivot(-32.5, 0.66);
    handle(m, [x, y, z], [x, y + 0.14, z - 0.040]);
    let [x, y, z] = pivot(46., 0.62);
    handle(m, [x, y, z], [x, y + 0.12, z]);

    // 압력계 눈금 바깥의 네 고정 나사와 계기 테 안쪽의 어두운 턱.
    let at = panel_at(4);
    for s in SIDES {
        for d in SIDES {
            let screw = |h| at(0.020 + s * 0.053, 0.075 + d * 0.053, h);
            m.rod(STEEL, FRAMES, screw(0.009), screw(0.013), 0.0036, 6., 0.003, true);
        }
    }
    let rim = |h| at(0.020, 0.075, h);
    m.rod(DIM, INK, rim(0.034), rim(0.036), 0.061, 24., 0.059, true);
}

// 원점을 축 전면에 둔다. 먼저 판의 좌우 방향으로 돌린 뒤 그 축을 중심으로 기울인다.
// 오른쪽, 위, 바깥의 세 기저가 panel_at의 좌표계와 같아야 바늘이 유리를 뚫지 않는다.
fn dial_home(k: usize, [u, v, h]: V) -> Matrix4 {
    let [turn, _, _, _, _, lean] = PANELS[k];
    let [x, y, z] = panel_at(k)(u, v, h);
    let yaw = posed(v3(x, y, z), Euler::new(0., -turn.to_radians(), 0.));
    let tilt = posed(v3(0., 0., 0.), Euler::new(-lean.to_radians(), 0., 0.));
    *Matrix4::new().multiply_matrices(yaw, tilt)
}

// SPEED_ART(200×280)의 중심 화소 (88,96)를 베젤 안의 유효면에 맞춘다.
// 오른쪽 가로판의 설정속도와 별개로 speed=현재 km/h ÷ 400이다.
fn speed_centre() -> V {
    let [_, _, _, w, h, _] = PANELS[1];
    [(88. / 200. - 0.5) * (w - 0.024), (0.5 - 96. / 280.) * (h - 0.024), 0.021]
}

/// 물리 바늘은 두 높이로 교차한다. 전자 지침은 화면 위 2 mm에 둔다.
fn pointer(m: &CoachMesh, f: Finish, c: f64, angle: f64, reach: f64, depth: f64) {
    let (s, t) = angle.sin_cos();
    let at = |r: f64, w: f64| [-r * s + w * t, r * t + w * s, -depth];
    m.quad(
        f,
        c,
        at(-0.006, -0.0017),
        at(-0.006, 0.0017),
        at(reach, 0.0008),
        at(reach, -0.0008),
        None,
        None,
        None,
    );
}

// 제어 마디는 문·대차의 Joint 갱신과 분리한다. 모형 하나를 앞뒤 제어차에 달되
// 운전실 가까이에서만 보이며 기존 운전실/계기 조명 회로를 그대로 따른다.
pub(super) fn install(model: &mut Model, car: &mut Car, stock: &Stock, index: usize, node: usize, lights: Lights, controls: &mut Controls) {
    debug_assert!(stock.cars[index].cab);
    let mut mount = |name: &'static str, m: CoachMesh, home: Matrix4, motion: Motion| {
        let hinge = model.node(node, home);
        let parts = Shapes::pack(m, mesh(), mesh());
        let wired = Shapes {
            body: lights.wire(&parts.body, true),
            ..parts
        };
        pin(model, stock.desk, &mut car.near, &wired, hinge, car.turned);
        controls.push((index, name, hinge, home, motion));
    };
    // 역전기 -1..1, 나머지 0..1. 슬롯과 서류대 옆 지지봉 사이를 벗어나지 않는다.
    for (name, deg, r, length, rest, arc) in [
        ("reverser", -60., 0.68, 0.150, 0., -0.28),
        ("brake", -46., 0.68, 0.150, -0.14, 0.46),
        ("throttle", 26., 0.60, 0.170, 0.17, -0.46),
    ] {
        let m = mesh();
        handle(&m, [0.; 3], [0., length, 0.]);
        let [x, y, z] = pivot(deg, r);
        let home = posed(v3(x, y, z), Euler::new(rest, 0., 0.));
        mount(name, m, home, Motion::Turn(AXIS_X, arc));
    }
    let pressure = dial_home(4, [0.020, 0.075, 0.043]);
    for (name, c, depth, reach) in [("pressure_main", BLACK, 0.004, 0.046), ("pressure_brake", rgb(0xb02020), 0.002, 0.042)] {
        let m = mesh();
        pointer(&m, DIM, c, 2.36, reach, depth);
        mount(name, m, pressure, Motion::Turn(AXIS_Z, -4.72));
    }
    let m = mesh();
    let glow = indoor(0.92);
    pointer(&m, glow, WHITE, 0.75 * js::PI, 0.046, 0.004);
    m.rod(glow, WHITE, [0., 0., -0.0042], [0., 0., -0.0034], 0.0038, 10., 0.0038, true);
    mount("speed", m, dial_home(1, speed_centre()), Motion::Turn(AXIS_Z, -1.5 * js::PI));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(lights: Lights) -> (Model, Controls) {
        let mut model = Model::default();
        let mut car = Car::default();
        let mut controls = Controls::new();
        install(&mut model, &mut car, &EUM, 0, 0, lights, &mut controls);
        assert_eq!(car.near.len(), 6);
        assert!(car.middle.is_empty());
        assert_eq!(controls.len(), 6);
        (model, controls)
    }

    fn point(m: Matrix4, [x, y, z]: V) -> V {
        let p = *v3(x, y, z).apply_matrix4(m);
        [p.x, p.y, p.z]
    }

    #[test]
    fn needles_follow_the_panel_at_every_scale_mark() {
        let (model, controls) = fixture(RUNNING);
        for (_, name, node, home, motion) in controls {
            let (k, centre, scale, reach, depth) = match name {
                "pressure_main" => (4, [0.020, 0.075, 0.043], 2.36, 0.046, 0.004),
                "pressure_brake" => (4, [0.020, 0.075, 0.043], 2.36, 0.042, 0.002),
                "speed" => (1, speed_centre(), 0.75 * js::PI, 0.046, 0.004),
                _ => continue,
            };
            let [u, v, h] = centre;
            let Motion::Turn([x, y, z], arc) = motion else { panic!() };
            assert_eq!(model.nodes[node].local.elements, home.elements);
            let draw = model.draws.iter().find(|d| d.node == node).unwrap();
            let Shape::Coach(g) = &draw.shape else { panic!() };
            let tip = along(g.vertices[2].position.map(f64::from), g.vertices[3].position.map(f64::from), 0.5);
            let intervals = if k == 1 { 40 } else { 30 };
            for tick in 0..=intervals {
                let t = f64::from(tick) / f64::from(intervals);
                let mut spin = Matrix4::new();
                spin.make_rotation_axis(v3(x, y, z), t * arc);
                let actual = point(home, point(spin, tip));
                let angle = (2. * t - 1.) * scale;
                let goal = panel_at(k)(u + reach * angle.sin(), v + reach * angle.cos(), h - depth);
                assert!(js::hypot(&minus(actual, goal)) < 1e-6, "{name} {tick}: {actual:?}");
            }
        }
    }

    #[test]
    fn both_keypads_clear_the_document_tray() {
        // 서류대 양 모서리와 종이·글줄의 윗변을 실제 메시에서 찾는다.
        // 서류대는 눈에서 0.715 m까지다. 그 너머 0.83 m에는 오른쪽 판의 젖힘 스위치가 있다.
        let desk = den(&EUM, RUNNING);
        let edges: Vec<_> = desk
            .body
            .vertices
            .iter()
            .chain(&desk.text.vertices)
            .map(|v| v.position.map(f64::from))
            .filter(|&[x, y, z]| (0.19..0.241).contains(&x.abs()) && (2.24..2.35).contains(&y) && (0.65..0.72).contains(&(EYE[2] - z)))
            .collect();
        assert!(edges.iter().any(|p| (p[0].abs() - 0.24).abs() < 1e-5));
        for k in [1, 2] {
            let m = mesh();
            keypad(&m, k);
            let g = m.take().body;
            let mut gap = f64::INFINITY;
            for key in &g.vertices {
                let [_, y, z] = key.position.map(f64::from);
                for &[_, top, edge] in &edges {
                    let sight = mix(EYE[1], y, (edge - EYE[2]) / (z - EYE[2]));
                    gap = gap.min(sight - top);
                }
            }
            assert!(gap.is_finite() && gap > 0.009, "panel {k}: {gap} m");
        }
    }

    #[test]
    fn throttle_clears_tray_and_its_horizontal_support() {
        let (model, controls) = fixture(RUNNING);
        let (_, _, node, home, motion) = controls.into_iter().find(|c| c.1 == "throttle").unwrap();
        let Motion::Turn([x, y, z], arc) = motion else { panic!() };
        let draw = model.draws.iter().find(|d| d.node == node).unwrap();
        let Shape::Coach(g) = &draw.shape else { panic!() };
        for i in 0..=16 {
            let mut spin = Matrix4::new();
            spin.make_rotation_axis(v3(x, y, z), arc * f64::from(i) / 16.);
            for vertex in &g.vertices {
                let p = point(home, point(spin, vertex.position.map(f64::from)));
                assert!(p[0] > 0.241);
                assert!((p[1] - 2.199).hypot(p[2] - EYE[2] + 0.60) > 0.026);
                assert!(p[1] < EYE[1] - 0.4);
            }
        }
    }

    #[test]
    fn speed_pointer_is_on_the_desk_circuit() {
        for lights in [RUNNING, Lights { cab: false, ..RUNNING }, Lights { desk: false, ..RUNNING }] {
            let (model, controls) = fixture(lights);
            let node = controls.iter().find(|c| c.1 == "speed").unwrap().2;
            let draw = model.draws.iter().find(|d| d.node == node).unwrap();
            let Shape::Coach(g) = &draw.shape else { panic!() };
            assert!(!g.vertices.is_empty());
            for v in &g.vertices {
                assert!(v.position[2] < 0. && v.finish[3] == 1);
                assert_eq!(v.finish[2] > 0, lights.desk);
            }
        }
    }
}

//! 원형 KTX 033 동력차의 차체 곡면을 따르는 디테일.
use super::*;

// 033의 rts-012·015를 바탕으로 하고, 올록볼록한 부분의 두께와 광학계 안쪽 치수는 추정했다.
// 코끝에서 뒤로 가는 거리는 express.glsl의 d다. 유리는 이 겉면에서 12 mm 물린다.
const OPTICS: [(f64, f64, f64, Finish, f64); 2] = [(0.963, 1.813, 0.078, FRONT, rgb(0xfff4dc)), (0.765, 1.748, 0.055, TAIL, rgb(0xff2a1c))];
/// 전조등 유리 안쪽의 은빛 그릇.
pub(super) const BOWL: Finish = finish(0.5, 0.1, 0., 0.);
pub(super) const BOWL_TONE: u32 = 0xa3a8aa;
pub(super) const PLEATS: [(f64, f64); 2] = [(0.016, 0.081), (0.103, 0.168)];

pub(super) fn sections(from: f64, to: f64, coarse: bool) -> Vec<f64> {
    let all = stations(0., to);
    let n = all.len();
    all.into_iter()
        .enumerate()
        .filter_map(|(i, d)| {
            let keep = !coarse || i % 2 == 0 || d == 0.72 || d == 1.1 || i + 1 == n;
            (d >= from && keep).then_some(d)
        })
        .collect()
}

/// 날을 다섯 점으로 맞춘다. 양쪽 축을 마주 보게 기울여 쓸 때도 같은 쪽 창 안에 남긴다.
fn blade(s: f64) -> [V; 5] {
    let pivot = wiper_root(s);
    std::array::from_fn(|i| {
        let k = i as f64 / 4.;
        let lift = [0.003, 0.003, 0.003, 0.006, 0.012][i];
        let face = front(s * mix(0.46, 0.805, k), mix(2.746, 2.984, k), lift);
        std::array::from_fn(|j| face[j] - pivot[j])
    })
}

pub(super) fn wiper_arm(m: &CoachMesh, s: f64) {
    let strip = blade(s);
    let arm = rgb(0x303236);
    let back = strip.map(|[x, y, z]| [x, y + 0.010, z - 0.010]);
    m.tube(RUBBERY, DARK, &strip, 0.008, 6., false);
    m.tube(IRON, arm, &back, 0.007, 5., false);
    let [x, y, z] = back[2];
    m.rod(STEEL, arm, [x, y, z], [x, y + 0.026, z - 0.020], 0.017, 7., 0.012, true);
    for a in SIDES {
        let u = 0.012 * a;
        m.rod(IRON, DARK, [u, 0., 0.], [x + u, y + 0.024, z - 0.019], 0.009, 6., 0.007, false);
    }
    m.rod(RUBBERY, DARK, [0., -0.045, 0.07], [0., 0.011, -0.018], 0.030, 9., 0.024, true);
    m.rod(STEEL, arm, [0., 0., 0.], [0., 0.016, -0.026], 0.013, 7., 0.011, true);
}

/// 셋째 전조등도 곡률을 따른다. 한 장으로 끝과 끝을 이으면 가운데가 차체에 묻힌다.
fn upper_lamp(m: &CoachMesh) {
    for (k, out, f, c) in [(1.25, 0.012, RUBBERY, DARK), (1.0, 0.023, FRONT, rgb(0xfff4dc))] {
        let row = |j: usize| {
            let x = (j as f64 / 3. - 1.) * k;
            [front(0.31 * x, 3.65 - 0.05 * k, out), front(0.24 * x, 3.65 + 0.05 * k, out)]
        };
        let mut a = row(0);
        for j in 1..=6 {
            let b = row(j);
            m.loft(f, c, &a, &b, false);
            a = b;
        }
    }
}

/// 중·원경에서는 불투명한 유리면 앞에 은빛 바닥과 반사판, 발광면만 남긴다. 점등은 기존 앞뒤 회로가 결정한다.
pub(super) fn lamps_lod(m: &CoachMesh) {
    upper_lamp(m);
    for s in SIDES {
        // 가까이에서 유리 안으로 보이는 바닥과 같은 빛깔. 둘레에 남는 유리의 어두운 띠가 고무 테로 보인다.
        let ring = |k: f64| (0..12).map(|i| lamp_at(s, -s * TAU * i as f64 / 12., k, 0.004)).collect::<Vec<_>>();
        let (rim, half, centre) = (ring(0.94), ring(0.5), lamp_at(s, 0., 0., 0.004));
        m.loft(BOWL, rgb(BOWL_TONE), &rim, &half, true);
        for i in 0..12 {
            m.tri(BOWL, rgb(BOWL_TONE), centre, half[i], half[(i + 1) % 12]);
        }
        for lamp in OPTICS {
            optic(m, s, lamp, true);
        }
    }
}

fn optic(m: &CoachMesh, s: f64, (x, y, r, f, c): (f64, f64, f64, Finish, f64), coarse: bool) {
    let n = if coarse { 10 } else { 20 };
    let point = |i: usize, size: f64, out: f64| {
        let a = -s * TAU * i as f64 / n as f64;
        front(s * (x + size * r * js::cos(a)), y + 0.75 * size * r * js::sin(a), out)
    };
    let ring = |size, out| (0..n).map(|i| point(i, size, out)).collect::<Vec<_>>();
    let rim = ring(1.13, if coarse { 0.012 } else { -0.029 });
    let bulb = ring(0.75, if coarse { 0.017 } else { -0.066 });
    if coarse {
        m.loft(STEEL, rgb(0xb7b7b4), &rim, &bulb, true);
    } else {
        // 볼의 입구와 유리 안쪽 사이를 남긴다. 바깥의 고무, 안쪽 은색 테와 오목한 반사판.
        let lip = ring(0.99, -0.026);
        let bowl = ring(0.93, -0.032);
        m.loft(IRON, DARK, &rim, &lip, true);
        m.loft(STEEL, rgb(0xe0dfd8), &lip, &bowl, true);
        m.loft(finish(0.17, 0.84, 0., 0.), rgb(0xacaeaf), &bowl, &bulb, true);
    }
    let centre = front(s * x, y, if coarse { 0.022 } else { -0.053 });
    for i in 0..n {
        m.tri(f, c, centre, bulb[i], bulb[(i + 1) % n]);
    }
}

// lampEye의 회전·늘림을 반대로 적용한다. 아래쪽이 좁고 위 바깥쪽으로 갈수록 넓어진다.
fn lamp_edge(s: f64, t: f64) -> V {
    lamp_at(s, t, 1., 0.003)
}
/// 그 둘레를 `k`배로 줄인 점. 겉면에서 `out`만큼 나온다.
fn lamp_at(s: f64, t: f64, k: f64, out: f64) -> V {
    let u = 0.42 * js::cos(t);
    let v = 0.10 * u + (0.150 + 0.12 * u) * js::sin(t);
    let det = 0.940 * 0.940 + 0.342 * 0.342;
    let x = 0.775 + k * (0.940 * u - 0.342 * v) / det;
    let y = 1.745 + k * (0.342 * u + 0.940 * v) / det;
    front(s * x, y, out)
}

pub(super) fn lamps_near(m: &CoachMesh) {
    upper_lamp(m);
    for s in SIDES {
        let bezel: [V; 28] = std::array::from_fn(|i| lamp_edge(s, TAU * i as f64 / 28.));
        m.tube(RUBBERY, rgb(0x414849), &bezel, 0.009, 5., true);
        for lamp in OPTICS {
            optic(m, s, lamp, false);
        }
    }
}

// parts::mast와 같은 애자와 세로보 위치. 이 차종은 낮게 접힌 아래팔과 보조봉을 피하도록 횡보 중앙만 낮춘다.
const LOW_BEAM: f64 = 4.19;
const BEAM_R: f64 = 0.022;

pub(super) fn low_frame(m: &CoachMesh) {
    let [z, base] = MAST;
    let steel = rgb(0x4b4a47);
    for s in SIDES {
        let x = s * 0.42;
        for d in SIDES {
            let at = |y| [x, y, z + d * 0.62];
            m.rod(COATED, rgb(0x5f342b), at(4.045), at(base + 0.24), 0.029, 8., 0.029, false);
            for k in 0..4 {
                let h = base + 0.02 + k as f64 * 0.05;
                m.rod(COATED, rgb(0x6d3b2a), at(h), at(h + 0.028), 0.075, 12., 0.045, true);
            }
        }
        m.rod(
            STEEL,
            steel,
            [x, base + 0.24, z - 0.75],
            [x, base + 0.24, z + 0.75],
            0.028,
            8.,
            0.028,
            true,
        );
        let q = z + s * 0.62;
        let across = [[-0.42, base + 0.24, q], [-0.26, LOW_BEAM, q], [0.26, LOW_BEAM, q], [0.42, base + 0.24, q]];
        m.tube(STEEL, steel, &across, BEAM_R, 8., false);
    }
}

/// 앞창 하단 및 윗단과 비스듬한 바깥 변의 교차점. express.glsl의 windscreen과 쌍을 이룬다.
fn windscreen(s: f64) -> [V; 26] {
    let x0 = 0.035;
    let xb = 1.075 / 0.985;
    let xt = 2. * 0.853 / (1. + js::sqrt(1. - 0.12 * 0.853));
    let sill = |x| 2.70 - 0.05 * x;
    let lintel = |x| 3.44 - 0.10 * x * x;
    std::array::from_fn(|i| {
        let (x, y) = match i {
            0..=7 => {
                let x = mix(x0, xb, i as f64 / 8.);
                (x, sill(x))
            }
            8..=12 => {
                let t = (i - 8) as f64 / 5.;
                (mix(xb, xt, t), mix(sill(xb), lintel(xt), t))
            }
            13..=20 => {
                let x = mix(xt, x0, (i - 13) as f64 / 8.);
                (x, lintel(x))
            }
            _ => (x0, mix(lintel(x0), sill(x0), (i - 21) as f64 / 5.)),
        };
        front(s * x, y, 0.007)
    })
}

fn glazing(m: &CoachMesh, s: f64) {
    let bead = windscreen(s);
    m.tube(RUBBERY, rgb(0x202326), &bead, 0.012, 6., true);
    // 삼각창의 앞 변과 뒤 수직 변은 y=3.22보다 먼저 만난다.
    let mut y0 = 3.10;
    let mut y1 = 3.22;
    let point = |y| front(s * (1.135 - 0.30 * (y - 2.70)), y, 0.);
    for _ in 0..12 {
        let y = (y0 + y1) * 0.5;
        if point(y)[2] < TIP + 4.22 { y0 = y } else { y1 = y }
    }
    let triangle: [V; 11] = std::array::from_fn(|i| {
        let [_, y, z] = point(2.74);
        let (d, h) = match i {
            0..=2 => (mix(z - TIP, 4.22, i as f64 / 3.), y),
            3..=6 => (4.22, mix(y, y0, (i - 3) as f64 / 4.)),
            _ => {
                let h = mix(y0, y, (i - 7) as f64 / 4.);
                (point(h)[2] - TIP, h)
            }
        };
        power_side(s, d, h, 0.004)
    });
    m.tube(RUBBERY, DARK, &triangle, 0.010, 5., true);
    // 승무원문 앞 사다리꼴 옆창. 경사진 변은 d=4.44+.45(y−2.76).
    let window = [
        [4.47, 2.76],
        [4.88, 2.76],
        [5.27, 2.76],
        [5.306, 2.774],
        [5.32, 2.81],
        [5.32, 3.01],
        [5.32, 3.21],
        [5.306, 3.246],
        [5.27, 3.26],
        [4.96, 3.26],
        [4.665, 3.26],
        [4.59, 3.093],
        [4.515, 2.927],
        [4.45, 2.782],
    ]
    .map(|[d, y]| power_side(s, d, y, 0.005));
    m.tube(RUBBERY, DARK, &window, 0.012, 6., true);
}

/// 차체 아랫부분은 윗면과 다른 초타원 지수를 쓴다.
fn skirt(s: f64, d: f64, y: f64, out: f64) -> V {
    let n = mix(2.2, 6., clamp(d / 3., 0., 1.));
    let h = (BELT - y) / (BELT - curve(&LOW, d));
    let w = curve(&HALF, d) * js::pow((1. - js::pow(h, n)).max(0.), 1. / n);
    [s * (w + out), y, TIP + d]
}

fn lid(m: &CoachMesh, s: f64) {
    // 연결기 덮개 상단의 58mm 단차와 반경 555mm인 양쪽 귀.
    let line = rgb(0x474951);
    let end = power_side(s, 1.205, 1.50, 0.)[0].abs();
    let mut edge = vec![front(0., 1.558, 0.003), front(0.12 * s, 1.558, 0.003), front(0.245 * s, 1.558, 0.003)];
    edge.extend((1..=4).map(|i| {
        let u = i as f64 / 4.;
        front(s * mix(0.245, 0.300, u), 1.558 - 0.058 * u * u * (3. - 2. * u), 0.003)
    }));
    edge.extend((1..=7).map(|i| front(s * mix(0.30, end, i as f64 / 8.), 1.50, 0.003)));
    edge.extend((0..=10).map(|i| {
        let angle = js::PI * i as f64 / 20.;
        let d = 1.205 + 0.555 * js::sin(angle);
        let y = 0.945 + 0.555 * js::cos(angle);
        if y > BELT { power_side(s, d, y, 0.003) } else { skirt(s, d, y, 0.003) }
    }));
    edge.extend([0.86, 0.78, 0.69, 0.60, 0.52].map(|y| skirt(s, 1.76, y, 0.003)));
    m.tube(RUBBERY, line, &edge, 0.006, 5., false);
}

fn grille(m: &CoachMesh) {
    // 두 등 사이 통풍구. 칠해진 세로줄과 피치를 맞추고, 끝 두 장은 모서리에 맞춰 짧게 한다.
    for i in 0..10 {
        let x = (i as f64 - 4.5) * 0.049;
        let trim = if i == 0 || i == 9 { 0.013 } else { 0. };
        let edge = |dx: f64, out| -> [V; 5] { std::array::from_fn(|j| front(x + dx, mix(1.626 + trim, 1.874 - trim, j as f64 / 4.), out)) };
        let left = edge(-0.011, 0.004);
        let peak = edge(-0.003, 0.017);
        let right = edge(0.011, 0.004);
        m.loft(STEEL, rgb(0x858887), &left, &peak, false);
        m.loft(STEEL, rgb(0xc1c4c1), &peak, &right, false);
    }
}

// 하부 덮개 안쪽으로 접힌 판. 대차의 담퍼가 가장 바깥쪽에 오는 곳에서 복판 쪽으로 뻗지 않는다.
fn wells(m: &CoachMesh, s: f64) {
    for z in [5.64, 19.86] {
        let lip = |out| {
            [-1., 1.].map(|side| {
                [0.49, 0.55, 0.70, 0.80].map(|y| {
                    let a = 2.12 - 0.90 * (y - 0.55_f64).max(0.);
                    skirt(s, z + side * a, y, out)
                })
            })
        };
        let outline = |out| {
            let [a, b] = lip(out);
            [a[0], a[1], a[2], a[3], skirt(s, z, 0.80, out), b[3], b[2], b[1], b[0]]
        };
        let outer = outline(0.002);
        let inner = outline(-0.052);
        if s > 0. {
            m.loft(IRON, DARK, &outer, &inner, false)
        } else {
            m.loft(IRON, DARK, &inner, &outer, false)
        }
        m.tube(IRON, rgb(0x454444), &outer, 0.008, 5., false);
    }
}

fn roof_vents(m: &CoachMesh, s: f64) {
    // rts-015의 검은 가로살과 세로 칸막이. 열과 칸을 기존 도장과 맞춰 강한 역광에도 테가 남는다.
    for (start, end, count) in [(7.8, 12.6, 6), (20., 22., 3)] {
        for i in 0..=count {
            let d = f64::min(start + 0.80 * i as f64, end);
            let rib = [3.58, 3.72, 3.84, 3.92, 3.98].map(|y| power_side(s, d, y, 0.009));
            m.tube(STEEL, rgb(0x727377), &rib, 0.012, 5., false);
        }
        // 살을 둥근 봉으로 띄우지 않고 지붕에서 바깥으로 접어 낸다.
        for i in 0..=7 {
            let y = 3.585 + 0.055 * i as f64;
            let row = |h, out| {
                (0..=count)
                    .map(|k| {
                        let index = if s > 0. { k } else { count - k };
                        power_side(s, f64::min(start + 0.80 * index as f64, end), h, out)
                    })
                    .collect::<Vec<_>>()
            };
            let peak = row(y, 0.012);
            m.loft(IRON, rgb(0x4d4d4c), &row(y + 0.007, -0.004), &peak, false);
            m.loft(IRON, rgb(0x212327), &peak, &row(y - 0.007, -0.004), false);
        }
    }
    // 측창에서 승무원문 쪽으로 빠르게 올라가는 파란 띠의 아랫선.
    let edging: [V; 10] = std::array::from_fn(|i| {
        let d = mix(5.42, 6.70, i as f64 / 9.);
        let y = 3.46 - 0.42 * js::pow(1. - clamp((d - 5.36) / 1.34, 0., 1.), 2.2) - 0.062;
        power_side(s, d, y, 0.004)
    });
    m.tube(COATED, rgb(0x435887), &edging, 0.005, 4., false);
}

pub(super) fn trim(m: &CoachMesh, coarse: bool) {
    // 맨 앞 40 × 80 mm의 타원형 단면도 막는다.
    let tip = |s| half_ring(0., s, 0.).into_iter().step_by(2).map(|p| [p[0], p[1]]).collect::<Vec<UV>>();
    let mut profile = tip(-1.);
    profile.extend(tip(1.).into_iter().rev().skip(1).take(18));
    m.fill(COATED, rgb(0xcfcac0), &flat_at(TIP), &profile);
    // 중앙 기둥은 두 유리 사이의 폭 70mm 안에 머문다.
    let upright = |x| -> [V; 7] { std::array::from_fn(|j| front(x, mix(2.70, 3.44, j as f64 / 6.), 0.008)) };
    m.loft(COATED, rgb(0x959690), &upright(-0.024), &upright(0.024), false);
    if coarse {
        return;
    }
    grille(m);
    for s in SIDES {
        glazing(m, s);
        lid(m, s);
        wells(m, s);
        roof_vents(m, s);
    }
}

/// 끝 객차 흡기구. rts-019·020의 골판 가장자리에 가는 금속 틀과 검은 고정점이 보인다.
/// 보이지 않는 나머지 두 칸도 같은 모양으로 추정했다. 세로 살은 차체 도장을 그대로 쓴다.
pub(super) fn intake_frame(m: &CoachMesh, s: f64, z: f64) {
    for y in [1.13, 2.28] {
        m.box_(STEEL, rgb(0xa7a59c), [s * (width(y) + 0.006), y, z], [0.022, 0.022, 1.06]);
    }
    for d in SIDES {
        // 차체가 꺾이는 허리에서 바깥 면을 따라가되 위아래 가로틀과 포개지지 않는다.
        let p = z + 0.519 * d;
        let edge = |y| {
            let x = s * width(y);
            [[x, y, p - s * 0.011], [x + s * 0.013, y, p - s * 0.011], [x + s * 0.013, y, p + s * 0.011], [x, y, p + s * 0.011]]
        };
        let middle = edge(1.70);
        m.loft(STEEL, rgb(0x939089), &middle, &edge(1.141), false);
        m.loft(STEEL, rgb(0xa09e97), &edge(2.269), &middle, false);
        for y in [1.16, 1.70, 2.25] {
            let face = side_at(s * (width(y) + 0.014));
            m.sheet(COATED, rgb(0x3f403e), &face, p + s * 0.006, y - 0.006, p - s * 0.006, y + 0.006, None);
        }
    }
}

// 888mm 문짝을 닫았을 때 외판의 폭 900mm 틈을 안에서 받치는 고무. 문 안쪽(−45mm)보다 12mm 더 물린다.
// 상하 모서리와 수직면 모두 SECTION의 기울기를 그대로 쓴다.
const REBATE: f64 = 0.057;
const CLEAR: f64 = 0.430;
pub(super) fn door_rebate(m: &CoachMesh, s: f64, door: f64) {
    let strip = |z0, z1, y0, y1| {
        let mut ys = vec![y0];
        ys.extend(SECTION.iter().map(|p| p[0]).filter(|y| *y > y0 && *y < y1));
        ys.push(y1);
        let profile = |z| ys.iter().map(|&y| [s * (width(y) - REBATE), y, door + z]).collect::<Vec<_>>();
        let left = profile(z0);
        let right = profile(z1);
        if s > 0. {
            m.loft(RUBBERY, DARK, &left, &right, false)
        } else {
            m.loft(RUBBERY, DARK, &right, &left, false)
        }
    };
    strip(-0.465, -CLEAR, 0.78, 3.17);
    strip(CLEAR, 0.465, 0.78, 3.17);
    strip(-CLEAR, CLEAR, 0.78, 0.815);
    strip(-CLEAR, CLEAR, 3.135, 3.17);
}

// 문 안팎과 고무 옆면이 같은 높이에서 꺾인다. 안쪽을 한 장으로 덮으면 위 꺾임이 23mm 더 들어와
// 바깥으로 밀었다가 옆으로 여는 동안 문틀을 지난다. 실사로 확정 못한 문짝의 최대 폭과 행정은 유지한다.
const LINING: f64 = 0.045;
const LEAF_R: f64 = 0.039;
const LEAF_YS: [f64; 16] = [
    0.80, 0.805, 0.820, 0.839, 1.00, 1.70, 1.78, 2.40, 2.51, 2.715, 2.745, 3.05, 3.111, 3.130, 3.145, 3.15,
];
fn corners([a, b]: UV, y: f64) -> UV {
    let h = (LEAF_R - (y - 0.80).min(3.15 - y)).max(0.);
    let u = LEAF_R - js::sqrt((LEAF_R * LEAF_R - h * h).max(0.));
    [a + u, b - u]
}

pub(super) fn leaf_plate(m: &CoachMesh, s: f64, first: bool, zs: UV) {
    let outside = finish(0.3, 0.05, 0., if first { 15. } else { 14. });
    let panel = indoor(0.32);
    let backing = rgb(0xa2a86c);
    let seal = rgb(0x2b2c2e);
    let point = |y: f64, z: f64, t: f64| [s * (width(y) - t), y, z];
    let face = |f, c, mut quad: [V; 4]| {
        if s < 0. {
            quad.reverse();
        }
        let [a, b, c1, d] = quad;
        m.quad(f, c, a, b, c1, d, None, None, None);
    };
    for pair in LEAF_YS.windows(2) {
        let (lo, hi) = (pair[0], pair[1]);
        let [a, b] = corners(zs, lo);
        let [c, d] = corners(zs, hi);
        let [p, q, r, t] = [[lo, a], [hi, c], [hi, d], [lo, b]].map(|[y, z]| point(y, z, -0.002));
        let [u, v, w, x] = [[lo, a], [hi, c], [hi, d], [lo, b]].map(|[y, z]| point(y, z, LINING));
        face(outside, WHITE, [p, q, r, t]);
        face(RUBBERY, seal, [p, u, v, q]);
        face(RUBBERY, seal, [t, r, w, x]);
        if lo >= 1.78 && hi <= 2.51 {
            face(panel, backing, [u, point(lo, -6.67, LINING), point(hi, -6.67, LINING), v]);
            face(panel, backing, [point(lo, -6.25, LINING), x, w, point(hi, -6.25, LINING)]);
        } else {
            face(panel, backing, [u, x, w, v]);
        }
        if lo == 0.80 {
            face(RUBBERY, seal, [p, t, x, u]);
        }
        if hi == 3.15 {
            face(RUBBERY, seal, [q, v, w, r]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Matrix4;
    use crate::train::express::KTX_FOLD;
    use crate::train::express::rig::Motion;

    fn empty() -> CoachMesh {
        CoachMesh::new(false, false, false)
    }

    #[test]
    fn intake_surrounds_clear_the_door_and_follow_the_end_car() {
        let kind = Kind::End;
        for s in SIDES {
            let m = empty();
            for k in 0..3 {
                intake_frame(&m, s, -10.42 + 1.17 * k as f64 + 0.53);
            }
            let g = m.take().body;
            assert_eq!(g.indices.len() / 3, 3 * 60);
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                assert!((-0.006..0.018).contains(&(s * x - width(y))));
                assert!((-10.421..kind.door() - 1.02).contains(&z));
                assert!((1.11..2.30).contains(&y));
            }
        }
    }

    #[test]
    fn each_blade_stays_ahead_of_one_pane_through_the_sweep() {
        for s in SIDES {
            let root = wiper_root(s);
            let motion = wipe(s);
            let Motion::Turn(axis, angle) = motion else {
                panic!("와이퍼는 회전 마디다")
            };
            assert!((js::hypot(&axis) - 1.).abs() < 1e-10 && angle * s < 0.);
            let points = blade(s);
            for i in 0..=32 {
                let a = motion.at(Matrix4::new(), i as f64 / 32.).elements;
                for pair in points.windows(2) {
                    for j in 0..=8 {
                        let [u, v, w] = along(pair[0], pair[1], j as f64 / 8.);
                        let [x, y, z]: V = std::array::from_fn(|k| root[k] + u * a[k] + v * a[k + 4] + w * a[k + 8] + a[k + 12]);
                        let width = x * s;
                        assert!(width > 0.10 && width < 1.075 - 0.30 * (y - 2.70) - 0.044);
                        assert!(y > 2.70 - 0.05 * width + 0.044 && y < 3.44 - 0.10 * width * width - 0.044);
                        // 외판까지 z 방향 여유. 날 중심에서 본 값으로, 실제 유리는 안쪽에 있다.
                        let gap = front(x, y, 0.)[2] - z;
                        assert!((0.002..0.055).contains(&gap), "{s} {i} {gap}");
                    }
                }
            }
        }
    }

    #[test]
    fn body_and_glass_use_the_same_sections_and_apertures() {
        for (coarse, end) in [(false, 5.6), (true, 6.)] {
            let body = sections(0., REAR - TIP, coarse);
            let glass = sections(0.72, end, coarse);
            assert_eq!(glass, body.into_iter().filter(|d| (0.72..=end).contains(d)).collect::<Vec<_>>());
            assert!(glass[0] <= 0.72 && *glass.last().unwrap() > 5.32);
        }
        for s in SIDES {
            for [x, h, z] in windscreen(s) {
                let y = h - 0.45 * 0.007;
                let x = s * x;
                let side = (0.035 - x).max(x - 1.075 + 0.30 * (y - 2.70));
                let edge = (2.70 - 0.05 * x - y).max(y - 3.44 + 0.10 * x * x);
                assert!(side.max(edge).abs() < 1e-9 && z - TIP < 4.75);
            }
            for i in 0..28 {
                let [x, h, z] = lamp_edge(s, TAU * i as f64 / 28.);
                let (x, y) = (s * x - 0.775, h - 0.003 * 0.45 - 1.745);
                let (u, v) = (0.940 * x + 0.342 * y, 0.940 * y - 0.342 * x);
                assert!(((u / 0.42).hypot((v - 0.10 * u) / (0.150 + 0.12 * u)) - 1.).abs() < 1e-8);
                assert!((0.72..2.8).contains(&(z - TIP)));
            }
        }
    }

    #[test]
    fn powered_cars_have_separate_lights_and_bounded_mesh_cost() {
        for coarse in [true, false] {
            let lamp = empty();
            if coarse {
                lamps_lod(&lamp)
            } else {
                lamps_near(&lamp)
            }
            let g = lamp.take().body;
            let mut found = [false; 5];
            for v in &g.vertices {
                let [x, y, _] = v.position;
                let channel = v.finish[3];
                if !matches!(channel, 2 | 3) {
                    continue;
                }
                assert!(v.finish[2] > 0);
                if y > 3.5 {
                    assert_eq!(channel, 2);
                    found[4] = true;
                } else {
                    let i = usize::from(x > 0.) * 2 + usize::from(channel == 3);
                    found[i] = true;
                }
            }
            assert_eq!(found, [true; 5]);
            let trim_mesh = empty();
            trim(&trim_mesh, coarse);
            let trim_mesh = trim_mesh.take().body;
            let wipers: usize = SIDES.into_iter().map(|s| wiper(s).body.indices.len() / 3).sum();
            let n = (g.indices.len() + trim_mesh.indices.len()) / 3 + wipers;
            assert!(n <= if coarse { 700 } else { 6000 }, "{n}");
            assert!(
                g.vertices
                    .iter()
                    .chain(&trim_mesh.vertices)
                    .all(|p| p.position.iter().all(|v| v.is_finite()))
            );
        }
        let mid = power_mid();
        assert!(mid.body.indices.len() / 3 < 7000);
        assert!(mid.body.vertices.iter().all(|v| v.position[1] < 4.40));
    }

    #[test]
    fn folded_lower_arm_clears_the_lowered_crossmember() {
        let [root, knee, _] = hinges(MAST, 1.);
        let radius = 0.048;
        let beam_top = LOW_BEAM + BEAM_R;
        for i in 0..=32 {
            let angle = KTX_FOLD[0] * i as f64 / 32.;
            let y = |dy: f64, dz: f64| root[1] + dy * angle.cos() - dz * angle.sin();
            assert!(y(knee[1] - root[1], knee[2] - root[2]) - radius > beam_top);
            // 아래팔 옆 보조봉과 두 연결 핀
            assert!(y(0., 0.26) - 0.022 > beam_top);
            assert!(y(0.03, 1.16) - 0.022 > beam_top);
        }
        let m = empty();
        mast_base(&m);
        let base = m.take().body;
        for s in SIDES {
            for d in SIDES {
                let shaft = |p: [f32; 3]| (f64::from(p[0]) - s * 0.42).abs() < 0.031 && (f64::from(p[2]) - MAST[0] - d * 0.62).abs() < 0.031;
                assert!(base.vertices.iter().any(|v| shaft(v.position) && v.position[1] < 4.05));
                assert!(base.vertices.iter().any(|v| shaft(v.position) && v.position[1] > 4.31));
            }
        }
    }

    #[test]
    fn fixed_tread_stays_behind_the_shut_door_and_overlaps_the_step() {
        for (number, kind) in [(1, Kind::End), (2, Kind::First), (6, Kind::Middle)] {
            let m = empty();
            under(&m, kind);
            let fitted = m.take().body;
            for (i, s) in SIDES.into_iter().enumerate() {
                let mut outside = 0_f64;
                for v in &fitted.vertices {
                    let [x, y, z] = v.position.map(f64::from);
                    if (z - kind.door()).abs() < 0.41 && (0.85..0.89).contains(&y) && s * x > 1. {
                        outside = outside.max(s * x);
                        assert!(width(y) - LINING - s * x > 0.005);
                    }
                }
                let floors = ROOMS[number].floors;
                let edge = floors[3 + i].x[i];
                assert_eq!(edge, floors[5 + i].x[1 - i]);
                assert!((0.001..0.003).contains(&(outside - edge * s)));
                let low = step(s);
                let inner = low
                    .body
                    .vertices
                    .iter()
                    .filter(|p| p.position[1] > 0.632)
                    .map(|p| s * f64::from(p.position[0]))
                    .fold(f64::INFINITY, f64::min);
                assert!(inner < outside - 0.029);
            }
        }
    }

    #[test]
    fn fixed_window_backing_clears_open_door_and_lining_follows_the_skirt() {
        let zs = [LEAF[0] + 0.006, LEAF[1] - 0.006];
        let centre = Kind::Middle.door();
        assert!((zs[1] - zs[0] - 0.888).abs() < 1e-8);
        for y in LEAF_YS {
            let [a, b] = corners(zs, y);
            let x = (b - centre - 0.405).max(0.);
            let v = (0.835 - y).max(y - 3.115).max(0.);
            assert!(x.hypot(v) < 0.045);
            assert!((a + b - 2. * centre).abs() < 1e-8);
        }
        for s in SIDES {
            let m = empty();
            leaf_plate(&m, s, false, zs);
            let plate = m.take().body;
            for v in &plate.vertices {
                let [x, y, _] = v.position.map(f64::from);
                let inset = width(y) - s * x;
                assert!((inset - LINING).abs() < 1e-5 || (inset + 0.002).abs() < 1e-5);
                assert!(REBATE - inset > 0.011);
            }
        }
        for kind in [Kind::Middle, Kind::First, Kind::End] {
            let mid = coach_mid(kind, false);
            let first = kind.bays()[0];
            let mut min = f64::INFINITY;
            for p in mid.body.vertices.iter().filter(|v| v.finish[3] == 30) {
                min = min.min(f64::from(p.position[2]));
            }
            assert!(min <= first && min > kind.door() + 0.444 + 0.97);
        }
        assert!((0.56 - 2. * PLEATS[1].1 - 0.224).abs() < 1e-8);
    }
}

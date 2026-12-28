//! 일반실 마감. C15~18, F11의 팔걸이 안 접상과 머리 날개, C14·F12의 접힌 의자,
//! R0·R2·A5의 문 위 안내판과 층별 천장을 참조했다. 폭·돌출량은 사진 비례 추정.
use super::*;

// C15~18의 작은 점을 기존 객실용 직물 무늬(24 mm)로 근사한다.
// 좌석만 이 분류로 칠하고 무지 머리천은 분리한다. 소등은 dark_room에서 함께 처리한다.
pub(super) const VELOUR: f64 = 25.;
pub(super) fn velour(floor: f64, glow: f64) -> Finish {
    saloon_finish(floor).material(Skin::Cloth, finish(0.60, 0.02, glow, VELOUR))
}

// 창 구멍을 낸 판의 높이가 달라도 같은 창턱에서는 같은 빛으로 만난다.
// 양 층의 그늘은 각 층 바닥부터 시작한다. 뒷면인 바깥 은색 외판에는 적용하지 않는다.
const INNER: f64 = HALF - 0.072;
pub(super) fn lining(m: &CoachMesh, car: Coach, s: f64, span: [f64; 2], [bottom, top]: [f64; 2]) {
    let [a, b] = span;
    let side = side_at(s * INNER);
    let color = rgb(0xd5d6d1);
    let old = indoor(0.48);
    let Some(bay) = car.bays().iter().find(|bay| a < bay.ends[1] && b > bay.ends[0]) else {
        m.sheet(old, color, &side, a, bottom, b, top, None);
        return;
    };
    let [left, right] = [a.max(bay.ends[0]), b.min(bay.ends[1])];
    for (lo, hi) in [(a, left), (right, b)] {
        if hi > lo {
            m.sheet(old, color, &side, lo, bottom, hi, top, None);
        }
    }
    let (l, r) = if s > 0. { (left, right) } else { (right, left) };
    let level = |floor: f64, lo: f64, hi: f64| {
        let decor = saloon_finish(floor);
        let finish = decor.material(Skin::Wall, old);
        let shelf = if floor == ENTRY { 1.6045 } else { 1.69 };
        let section = [
            (lo, 0.79),
            (floor + 0.65, 0.95),
            (floor + shelf - 0.22, 1.05),
            (floor + shelf, 0.83),
            (hi, 0.83),
        ];
        for pair in section.windows(2) {
            let [(u, light), (v, shade)] = [pair[0], pair[1]];
            let (y0, y1) = (u.max(bottom), v.min(top));
            if y0 >= y1 {
                continue;
            }
            let weight = |y| mix(light, shade, (y - u) / (v - u));
            m.sheet(
                finish,
                color,
                &side,
                l,
                y0,
                r,
                y1,
                Some(&[weight(y0), weight(y0), weight(y1), weight(y1)]),
            );
        }
    };
    if car.double() {
        level(LOW, LOW - 0.098, HIGH);
        level(HIGH, HIGH, DOME - 0.27);
    } else {
        level(ENTRY, 0.946, ROOF - 0.27);
    }
}

// R0·R2·C16·C17. 두 창 사이 판 이음과 그 양옆의 가는 금속 장치.
// 좌우로 반 열씩 어긋난 복층 창과 선두차의 좁은 창도 실제 개구 폭을 따른다.
pub(super) fn mullions(m: &CoachMesh, car: Coach, s: f64, windows: &[Pane]) {
    for bay in car.bays() {
        for &floor in if car.double() { &[LOW, HIGH][..] } else { &[ENTRY][..] } {
            let mut previous = None;
            for &[z, y, w, h] in windows {
                if z <= bay.ends[0] || z >= bay.ends[1] || y <= floor || y > floor + 1.5 {
                    continue;
                }
                let left = z - 0.5 * w;
                if let Some(right) = previous {
                    let mid = (right + left) * 0.5;
                    let face = |depth| move |u, v| [s * (INNER - depth), v, mid + s * u];
                    let seam = face(0.001);
                    let underside = if floor == ENTRY { ENTRY + 1.6045 } else { floor + 1.69 };
                    m.sheet(indoor(0.40), VINYL, &seam, -0.003, floor + 0.152, 0.003, underside, None);
                    m.sheet(indoor(0.51), PEARL, &seam, 0.003, floor + 0.152, 0.009, underside, None);
                    for k in SIDES {
                        let u = 0.065 * k;
                        let y = y + 0.5 * h - 0.086;
                        m.sheet(indoor(0.34), MASK, &face(0.002), u - 0.014, y - 0.060, u + 0.014, y + 0.060, None);
                        m.sheet(
                            indoor(0.47),
                            SILVER,
                            &face(0.004),
                            u - 0.012,
                            y - 0.043,
                            u + 0.012,
                            y + 0.046,
                            Some(&[0.78, 0.78, 1.12, 1.12]),
                        );
                    }
                }
                previous = Some(z + 0.5 * w);
            }
        }
    }
}

// C18·F11 하단. 좌석 밑 벽 하단의 은회색 덮개, 두 줄의 긴 환기구와 윗면 빗살.
pub(super) fn heater(m: &CoachMesh, s: f64, floor: f64, a: f64, b: f64) {
    let material = saloon_finish(floor).material(Skin::Trim, indoor(0.36));
    let len = b - a - 0.056;
    m.box_(material, SILVER, [s * (INNER - 0.053), floor + 0.076, (a + b) * 0.5], [0.106, 0.152, len]);
    let face = |z: f64, h: f64| [s * (INNER - 0.108), floor + h, (a + b) * 0.5 + s * z];
    let slots = indoor(0.26);
    let end = len * 0.5 - 0.023;
    for h in [0.046, 0.085] {
        m.sheet(slots, STEEL_GREY, &face, -end, h, end, h + 0.026, Some(&[1., 1., 0.58, 0.58]));
    }
    let count = (2. * end / 0.030).floor() as usize;
    let at = top_at(floor + 0.1535);
    for j in 0..count {
        let z = a + 0.051 + (j as f64 + 0.5) * 0.030;
        m.sheet(slots, MASK, &at, s * 1.414, z + s * 0.006, s * 1.474, z - s * 0.006, None);
    }
}

pub(super) fn draw(sh: &Shell, car: Coach) {
    let m = &sh.body;
    for &bay in car.bays() {
        if car.double() {
            for (floor, ceiling) in [(LOW, 2.217), (HIGH, 4.252)] {
                seating(m, car, bay, floor);
                deck(m, bay, floor, ceiling);
            }
        } else {
            seating(m, car, bay, ENTRY);
            single(m, bay);
        }
    }
    for end in SIDES {
        if car.folding(end) {
            folded(m, end * (car.end() - 0.925));
        }
    }
    if car.0 == 3 {
        wheelchair(m);
    }
}

fn seating(m: &CoachMesh, car: Coach, bay: Bay, floor: f64) {
    let f = if car.plan().turned { 1. } else { -1. };
    let short = car.cab() && bay.rows == 3;
    for s in SIDES {
        for row in 0..bay.rows {
            let count = car.places(row, s);
            if count == 0 {
                continue;
            }
            let z = bay.first + PITCH * row as f64 - if car.double() { s * PITCH / 2. } else { 0. };
            for (i, x) in SEAT_X.into_iter().take(count).enumerate() {
                chair(m, [s * x, floor, z], f, if i == 0 { s } else { -s }, short);
            }
            // 휠체어 옆의 창가 한 자리는 양쪽 끝 모두 좁은 팔걸이다.
            for i in [0, count] {
                rail(m, [s * ARM_X[i], floor, z], f);
            }
            if count == 2 {
                tray(m, [s * ARM_X[1], floor, z], f);
            }
        }
    }
}

fn chair(m: &CoachMesh, [x, y, z]: V, f: f64, grip: f64, short: bool) {
    let back = |h: f64| z - f * (0.17 + (h - 0.40) * 0.27);
    // C18. 흰 천 밖에서 양옆으로 솟는 쿠션이다. 안쪽과 바깥쪽 끝은 등받이에 물린다.
    let cloth = if short { rgb(0x275e90) } else { rgb(0x214475) };
    for s in SIDES {
        let rows = [
            (0.916, [(0.140, 0.046), (0.158, 0.052), (0.186, 0.036), (0.205, 0.014)]),
            (0.995, [(0.131, 0.049), (0.172, 0.111), (0.203, 0.121), (0.224, 0.014)]),
            (1.096, [(0.131, 0.050), (0.179, 0.135), (0.216, 0.116), (0.238, 0.014)]),
            (1.158, [(0.136, 0.037), (0.159, 0.043), (0.178, 0.037), (0.212, 0.009)]),
        ]
        .map(|(h, row)| row.map(|(u, d)| [x + s * u, y + h, back(h) + f * d]).to_vec());
        skin(m, velour(y, 0.46), cloth, &rows, |p| [x + s * 0.178, p[1], back(p[1] - y) + f * 0.031]);
    }
    // 허리 절개선과 짧은 등주머니에서 살짝 나온 무지 속지.
    let face = |u: f64, h: f64| [x + f * u, y + h, back(h) + f * 0.066];
    m.sheet(indoor(0.37), rgb(0x162e55), &face, -0.133, 0.801, 0.133, 0.806, None);
    let paper = |d: f64| move |u: f64, h: f64| [x - f * u, y + h, back(h) - f * d];
    m.sheet(indoor(0.50), PEARL, &paper(0.082), -0.093, 0.633, 0.094, 0.694, None);
    m.sheet(indoor(0.46), rgb(0x59917d), &paper(0.083), -0.087, 0.676, 0.088, 0.686, None);

    // 기존 검은 육각 손잡이의 위 테두리를 그대로 잇는다.
    let at = |i: usize| {
        let a = js::PI * i as f64 / 3.;
        [x + grip * 0.158 - a.sin() * 0.013, y + 1.237, back(1.175) - a.cos() * 0.013]
    };
    for i in 0..6 {
        m.tri(indoor(0.40), MASK, [x + grip * 0.158, y + 1.239, back(1.175)], at(i), at(i + 1));
    }
}

fn rail(m: &CoachMesh, [x, y, z]: V, f: f64) {
    // 파란 팔걸이 밑으로 보이는 은회색 테가 앞 끝에서 가늘어진다.
    let section = |u, w: f64, bottom| [(-w, 0.591), (-w, bottom), (w, bottom), (w, 0.591)].map(|(dx, h)| [x + f * dx, y + h, z + f * u]);
    m.loft(indoor(0.49), LINER, &section(-0.071, 0.016, 0.542), &section(0.246, 0.021, 0.580), false);
}

fn tray(m: &CoachMesh, [x, y, z]: V, f: f64) {
    // 접은 상태. 가운데 팔걸이 앞쪽의 두 수납 홈만 위에서 앞면까지 잇는다.
    m.box_(indoor(0.51), PEARL, [x, y + 0.546, z + f * 0.1785], [0.052, 0.158, 0.156]);
    for d in SIDES {
        let a = x + d * 0.011;
        m.sheet(
            indoor(0.38),
            STEEL_GREY,
            &top_at(y + 0.626),
            a - 0.002,
            z + 0.1785 * f + 0.078,
            a + 0.002,
            z + 0.1785 * f - 0.078,
            None,
        );
        m.sheet(
            indoor(0.38),
            STEEL_GREY,
            &flat_at(z + 0.2575 * f),
            a - f * 0.002,
            y + 0.489,
            a + f * 0.002,
            y + 0.625,
            None,
        );
    }
}

// R0·C15·G4의 선반 위 둥근 점검판. x, 천장에서 내린 거리, 상대 밝기.
// 등 옆에서 밝고 선반 쪽은 꺾이면서 어두워진다. 선반 뒤끝은 벽에 맞춘다.
const COVE: [[f64; 3]; 8] = [
    [0.833, -0.0005, 1.13],
    [1.000, 0.012, 1.10],
    [1.160, 0.043, 1.06],
    [1.304, 0.097, 1.01],
    [1.410, 0.180, 0.97],
    [1.468, 0.290, 0.90],
    [1.485, 0.419, 0.82],
    [1.488, 0.5745, 0.77],
];
pub(super) fn cove(m: &CoachMesh, s: f64, ceiling: f64, bay: Bay) {
    let [a, b] = bay.ends;
    let at = |i: usize, z| [s * COVE[i][0], ceiling - COVE[i][1], z];
    let normals: [V; COVE.len()] = std::array::from_fn(|i| {
        let [x, h, _] = COVE[i.saturating_sub(1)];
        let [u, v, _] = COVE[(i + 1).min(COVE.len() - 1)];
        let length = (u - x).hypot(v - h);
        [s * (h - v) / length, (x - u) / length, 0.]
    });
    let panel = saloon_finish(ENTRY).material(Skin::Ceiling, indoor(0.50));
    let run = |lo: f64, hi: f64, seam: bool| {
        let [l, r] = if s > 0. { [lo, hi] } else { [hi, lo] };
        let (material, color) = if seam { (indoor(0.39), VINYL) } else { (panel, LINER) };
        for i in 0..COVE.len() - 1 {
            let j = i + 1;
            let weights = [COVE[i][2], COVE[j][2], COVE[j][2], COVE[i][2]];
            let n = [normals[i], normals[j], normals[j], normals[i]];
            m.quad(material, color, at(i, l), at(j, l), at(j, r), at(i, r), None, Some(&n), Some(&weights));
        }
    };
    // 이음 폭을 판에 포함해 같은 평면에 선을 덧씌우지 않는다. 구획 간격은 사진 비례 추정.
    let panels = bay.rows.div_ceil(2);
    let mut prev = a;
    for i in 1..panels {
        let z = a + (b - a) * i as f64 / panels as f64;
        run(prev, z - 0.004, false);
        run(z - 0.004, z + 0.004, true);
        prev = z + 0.004;
        for k in SIDES {
            let latch = |u, v| {
                [
                    s * (mix(1.304, 1.410, u) - 0.002),
                    ceiling - mix(0.097, 0.180, u) - 0.002,
                    z + k * 0.056 + s * v,
                ]
            };
            m.sheet(indoor(0.38), STEEL_GREY, &latch, 0.34, -0.012, 0.55, 0.012, None);
        }
    }
    run(prev, b, false);
}

// R0의 중앙 환기 덮개와 그 아래 원형 기구. 천장형 화면은 기존 위치를 사용한다.
pub(super) fn grille(m: &CoachMesh, ceiling: f64, a: f64, b: f64) {
    let z = (a + b) * 0.5;
    let len = b - a - 0.05;
    let trim = saloon_finish(ENTRY).material(Skin::Trim, indoor(0.49));
    m.box_(indoor(0.34), STEEL_GREY, [0., ceiling - 0.005, z], [0.427, 0.012, len]);
    for s in SIDES {
        for i in 0..9 {
            let x = s * (0.0115 + i as f64 * 0.023);
            m.box_(trim, SILVER, [x, ceiling - 0.014, z], [0.009, 0.009, len]);
        }
    }
    circle(m, trim, 0., ceiling - 0.0185, z);
}

fn circle(m: &CoachMesh, trim: Finish, x: f64, y: f64, z: f64) {
    let base = [x, y - 0.016, z];
    m.rod(trim, LINER, [x, y + 0.001, z], base, 0.074, 10., 0.068, true);
    m.rod(indoor(0.35), STEEL_GREY, base, [x, y - 0.020, z], 0.054, 10., 0.054, false);
    m.rod(trim, PEARL, [x, y - 0.020, z], [x, y - 0.025, z], 0.054, 10., 0.047, true);
}

pub(super) const ARCH: [[f64; 2]; 5] = [[0.391, -0.0005], [0.473, 0.005], [0.528, 0.02], [0.554, 0.041], [0.919, 0.041]];

// C16·C17·R2. 가로 이음은 중앙 띠에서 양쪽 분절등 사이까지 곡면을 따라 이어진다.
pub(super) fn deck_seams(m: &CoachMesh, decor: Decor, ceiling: f64, a: f64, b: f64) {
    let trim = decor.material(Skin::Trim, indoor(0.42));
    for end in SIDES {
        let z = (a + b) * 0.5 + end * (b - a) * 1.5 / 7.;
        let seam = |s: f64, v: f64| [[0.013, -0.0005], ARCH[0], ARCH[1], ARCH[2], ARCH[3]].map(|[x, h]| [s * x, ceiling - h - 0.002, z + s * v]);
        for s in SIDES {
            m.loft(trim, VINYL, &seam(s, -0.005), &seam(s, 0.005), false);
        }
        m.box_(trim, SILVER, [0., ceiling - 0.008, z], [0.067, 0.019, 0.081]);
        circle(m, trim, end * 0.251, ceiling, z + end * 0.51);
    }
}

// 복층 녹색 봉 위 2열은 위가 밝고 아래가 더 깊다. 모서리만 잘라낸 세 면으로
// 한 칸을 닫고 안쪽에서 위쪽 변으로 갈수록 빛이 적게 닿도록 한다.
pub(super) fn vents(m: &CoachMesh, s: f64, ceiling: f64, a: f64, b: f64) {
    for i in 0..40 {
        let z = a + 0.025 + (b - a - 0.050) * (i as f64 + 0.5) / 40.;
        for (h, color) in [(0.047, VINYL), (0.101, rgb(0x484c4e))] {
            let at = |u, v| [s * 0.915, ceiling - h + v, z + s * u];
            let edge = |u, inset: f64| [at(u, -0.047 + inset), at(u, -inset)];
            let points = [edge(-0.078, 0.012), edge(-0.066, 0.), edge(0.066, 0.), edge(0.078, 0.012)];
            for p in points.windows(2) {
                m.quad(
                    indoor(0.38),
                    color,
                    p[0][0],
                    p[1][0],
                    p[1][1],
                    p[0][1],
                    None,
                    None,
                    Some(&[1.08, 1.08, 0.64, 0.64]),
                );
            }
        }
    }
}

// R2·C16·D11의 상층은 객실에서 봤을 때 오른쪽, C17의 하층은 왼쪽이 깎였다.
// 양끝 방향은 계단이 꺾이는 쪽을 따른 추정이다. 기존 120×190 mm 절삭을
// 벽 두께까지 잇고 사선의 금속 문선 안쪽도 통로 반폭 330 mm를 넘지 않는다.
pub(super) const BEVEL: f64 = 0.190;
pub(super) fn portal(m: &CoachMesh, s: f64, end: f64, floor: f64, top: f64) -> f64 {
    let corner = if floor == HIGH { -s } else { s };
    let width = DOUBLE_PORTAL;
    let tip = width - 0.120;
    let cut = |depth: f64| {
        let at = flat_at(end + corner * depth);
        [at(corner * width, top - BEVEL), at(corner * width, top), at(corner * tip, top)]
    };
    let [a, b, c] = cut(0.0245);
    let [d, e, f] = cut(-0.0245);
    let wall = saloon_finish(floor).material(Skin::Wall, indoor(0.48));
    m.tri(wall, TEAL, a, b, c);
    m.tri(wall, TEAL, f, e, d);
    m.quad(wall, TEAL, a, c, f, d, None, None, None);
    let rim = |x: f64, y: f64| {
        let z = end - s * 0.039;
        [(-0.0115, -0.015), (-0.0115, 0.015), (0.0115, 0.015), (0.0115, -0.015)].map(|(u, v)| [x + u, y, z + v])
    };
    let toe = rim(corner * width, top - BEVEL);
    let crown = rim(corner * (tip + 0.0115), top);
    m.loft(STEEL, SILVER, &toe, &crown, true);
    m.quad(STEEL, SILVER, crown[0], crown[1], crown[2], crown[3], None, None, None);
    corner
}

// R2·D11·C16·17. 객실 정면에 보이는 계단 중앙벽의 짧은 손스침과 발막이.
// 첫 디딤판이 끝난 뒤의 폭 709 mm 벽 안으로만 고정한다.
pub(super) fn landing_return(m: &CoachMesh, end: f64) {
    for (floor, side) in [(LOW, -end), (HIGH, end)] {
        let rail = |x: f64, reach: f64| [side * x, floor + 0.775, end * (STAIR_CORE - reach)];
        m.rod(STEEL, SILVER, rail(-0.044, 0.072), rail(0.329, 0.072), 0.019, 8., 0.019, true);
        for x in [0.018, 0.272] {
            m.rod(STEEL, STEEL_GREY, rail(x, 0.068), rail(x, 0.), 0.013, 6., 0.013, false);
        }
        m.box_(STEEL, SILVER, [0., floor + 0.074, end * (STAIR_CORE - 0.002)], [0.702, 0.148, 0.004]);
    }
}

fn single(m: &CoachMesh, bay: Bay) {
    let [a, b] = bay.ends;
    for s in SIDES {
        // 선반 앞 띠의 황색·보라색은 살리고 얇은 위아래 테와 선반 이음쇠를 더한다.
        let (lo, hi) = if s < 0. { (b, a) } else { (a, b) };
        for h in [1.650, 1.728] {
            m.sheet(
                indoor(0.52),
                SILVER,
                &side_at(s * 0.928),
                lo,
                ENTRY + h - 0.004,
                hi,
                ENTRY + h + 0.004,
                None,
            );
        }
        for row in (1..bay.rows).step_by(2) {
            let z = bay.first + (row as f64 - 0.5) * PITCH;
            m.box_(indoor(0.52), SILVER, [s * 0.955, ENTRY + 1.686, z], [0.061, 0.100, 0.028]);
            m.sheet(
                indoor(0.40),
                STEEL_GREY,
                &top_at(ENTRY + 1.603),
                0.970 * s,
                z - s * 0.009,
                1.480 * s,
                z + s * 0.009,
                None,
            );
        }
    }
}

fn deck(m: &CoachMesh, bay: Bay, floor: f64, ceiling: f64) {
    let [a, b] = bay.ends;
    for s in SIDES {
        // A5·R2. 분절등의 짧은 테, 두 줄 환기구 사이의 가는 칸막이, 녹색 봉을 묶는 은색 띠.
        let span = (b - a) / 7.;
        for i in 0..7 {
            let center = a + span * (i as f64 + 0.5);
            for d in SIDES {
                let u = center + d * (span / 2. - 0.037);
                m.sheet(
                    indoor(0.47),
                    SILVER,
                    &top_at(ceiling - 0.056),
                    s * 0.573,
                    u - s * 0.005,
                    s * 0.817,
                    u + s * 0.005,
                    None,
                );
            }
        }
        for x in [0.566, 0.824] {
            m.sheet(
                indoor(0.36),
                STEEL_GREY,
                &top_at(ceiling - 0.0425),
                s * x - 0.005,
                a + 0.026,
                s * x + 0.005,
                b - 0.026,
                None,
            );
        }
        let at = side_at(s * 0.914);
        m.sheet(indoor(0.48), SILVER, &at, s * a, ceiling - 0.100, s * b, ceiling - 0.095, None);
        for i in 0..4 {
            let z = a + (b - a) * (i as f64 + 0.5) / 4.;
            m.box_(indoor(0.57), SILVER, [s * 0.902, ceiling - 0.180, z], [0.074, 0.062, 0.047]);
        }
        let end = if s < 0. { a } else { b };
        m.box_(STEEL, SILVER, [s * 0.831, floor + 0.548, end - s * 0.750], [0.798, 0.036, 0.040]);
    }
}

fn folded(m: &CoachMesh, z: f64) {
    // C14·F12. 접은 밑판 양쪽 경첩과 바닥의 긴 열풍구. 천 무늬나 문자는 전사하지 않는다.
    for s in SIDES {
        m.box_(STEEL, SILVER, [s * 1.369, ENTRY + 0.109, z], [0.242, 0.218, 1.495]);
        for i in 0..4 {
            let y = ENTRY + 0.051 + 0.035 * i as f64;
            m.sheet(indoor(0.30), MASK, &side_at(s * 1.246), z - s * 0.702, y, z + s * 0.702, y + 0.016, None);
        }
        for i in -1..=1 {
            let u = z + i as f64 * 0.493;
            for d in SIDES {
                let t = u + d * 0.188;
                m.sheet(STEEL, STEEL_GREY, &side_at(s * 1.256), t - s * 0.023, 1.453, t + s * 0.023, 1.487, None);
            }
            m.sheet(indoor(0.39), VINYL, &side_at(s * 1.256), u - s * 0.207, 1.759, u + s * 0.207, 1.772, None);
        }
    }
}

fn wheelchair(m: &CoachMesh) {
    // 3호 1A 고정구. 벽 받침과 레일 체결홈은 사진으로 간격까지 알 수 없어 기존 축을 따른다.
    for s in SIDES {
        let z = -2.441 + 0.412 * s;
        m.rod(
            STEEL,
            SILVER,
            [1.401, ENTRY + 0.632, z],
            [1.495, ENTRY + 0.632, z],
            0.015,
            6.,
            0.015,
            false,
        );
        let x = 0.954 + 0.305 * s;
        for i in -4..=4 {
            let z = -2.381 + 0.102 * i as f64;
            m.sheet(IRON, MASK, &top_at(ENTRY + 0.019), x - 0.013, z + 0.024, x + 0.013, z - 0.024, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upholstery_and_wall_inserts_follow_the_saloon_switch() {
        for floor in [LOW, ENTRY, HIGH] {
            for on in [true, false] {
                let sh = Shell::new(View::Near, Lights { saloon: on, ..RUNNING });
                upholstered_seat(&sh.body, [1.114, floor, 0.], 1., CLOTH, 1.);
                chair(&sh.body, [1.114, floor, 0.], 1., 1., false);
                lining(
                    &sh.body,
                    Coach(if floor == ENTRY { 2 } else { 5 }),
                    1.,
                    [-0.3, 0.3],
                    [floor, floor + 1.67],
                );
                let g = sh.pack().body;
                let woven = g.vertices.iter().filter(|v| v.finish[3] == VELOUR as u8).count();
                assert_eq!(woven > 0, on);
                for v in &g.vertices {
                    assert_eq!(v.finish[2] > 0, on);
                }
                // 흰 덮개에는 점을 찍지 않는다.
                let mut drape = g.vertices.iter().filter(|v| (f64::from(v.position[1]) - floor - 1.194).abs() < 1e-5);
                assert!(drape.clone().count() > 0 && drape.all(|v| v.finish[3] != VELOUR as u8));
            }
        }
    }

    #[test]
    fn wall_fittings_follow_the_staggered_openings() {
        for n in 1..=8 {
            let car = Coach(n);
            for s in SIDES {
                let panes = windows(car, s);
                let sh = Shell::new(View::Near, RUNNING);
                mullions(&sh.body, car, s, &panes);
                let g = sh.pack().body;
                assert_eq!(g.indices.len() / 3, 12 * [4, 5, 4, 6, 6, 4, 5, 4][n - 1]);
                for v in &g.vertices {
                    let [x, _, z] = v.position.map(f64::from);
                    assert!(x * s > 1.48 && x * s < INNER && f64::from(v.normal[0]) * s < 0.);
                    assert!(panes.iter().all(|&[u, _, w, _]| (z - u).abs() > w / 2. + 0.05));
                }
                for bay in car.bays() {
                    let [a, b] = bay.ends;
                    let sh = Shell::new(View::Near, RUNNING);
                    heater(&sh.body, s, 0., a, b);
                    let g = sh.pack().body;
                    assert!(g.indices.len() / 3 <= 800);
                    for v in &g.vertices {
                        let [x, y, z] = v.position.map(f64::from);
                        assert!(x * s > 1.37 && x * s <= INNER + 1e-6 && (-1e-6..0.154).contains(&y));
                        assert!(z > a + 0.0245 && z < b - 0.0245);
                    }
                }
            }
        }
    }

    #[test]
    fn liner_clearance_at_bags_screens_and_walkway() {
        for s in SIDES {
            let sh = Shell::new(View::Near, RUNNING);
            cove(&sh.body, s, 3.41, Coach(2).bays()[0]);
            let g = sh.pack().body;
            assert_eq!(g.indices.len() / 3, 174);
            for v in &g.vertices {
                let [x, y, _] = v.position.map(f64::from);
                assert!(x * s > 0.818 && f64::from(v.normal[0]) * s < 0. && v.normal[1] < 0);
                if x * s < 1.411 {
                    assert!(y > ENTRY + 1.819 + 0.263 / 2. + 0.12);
                }
            }
        }
        let [a, b] = Coach(2).bays()[0].ends;
        let sh = Shell::new(View::Near, RUNNING);
        grille(&sh.body, 3.41, a, b);
        let g = sh.pack().body;
        assert_eq!(g.indices.len() / 3, 328);
        for v in &g.vertices {
            let [x, y, z] = v.position.map(f64::from);
            assert!(x.abs() < 0.2175);
            // 화면 윗변보다 아래인 원형 기구는 객실 가운데에만 둔다.
            assert!(y > 3.41 - 0.02 || z.abs() < (b - a) * 0.27 - 0.041);
        }
        for (floor, ceiling) in [(LOW, 2.217), (HIGH, 4.252)] {
            let sh = Shell::new(View::Near, RUNNING);
            deck_seams(&sh.body, saloon_finish(floor), ceiling, -DOUBLE_END, DOUBLE_END);
            for s in SIDES {
                vents(&sh.body, s, ceiling, -DOUBLE_END, DOUBLE_END);
            }
            let g = sh.pack().body;
            assert_eq!(g.indices.len() / 3, 1216);
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                assert!(x.abs() > 0.33 || y - floor > 1.9);
                assert!(z.abs() < DOUBLE_END - 0.0245);
            }
        }
    }

    #[test]
    fn double_portal_and_recessed_rail_leave_the_steps_clear() {
        for end in SIDES {
            let sh = Shell::new(View::Near, RUNNING);
            landing_return(&sh.body, end);
            let g = sh.pack().body;
            assert_eq!(g.indices.len() / 3, 136);
            let first_end = DOUBLE_END + (LANDING - DOUBLE_END) / STEPS as f64;
            for v in &g.vertices {
                let [x, _, z] = v.position.map(f64::from);
                assert!(x.abs() < 0.3545 && z * end > first_end + 0.078 && z * end <= STAIR_CORE + 1e-6);
            }
            for (floor, ceiling, side) in [(LOW, 2.217, end), (HIGH, 4.252, -end)] {
                let sh = Shell::new(View::Near, RUNNING);
                let top = ceiling - LINTEL;
                assert_eq!(portal(&sh.body, end, end * DOUBLE_END, floor, top), side);
                let g = sh.pack().body;
                assert_eq!(g.indices.len() / 3, 14);
                for v in &g.vertices {
                    let [x, y, z] = v.position.map(f64::from);
                    assert!(x * side > 0.33 && x * side < 0.47 && y >= top - BEVEL - 1e-6 && y <= top + 1e-6);
                    assert!((z * end - DOUBLE_END).abs() < 0.055);
                }
            }
        }
    }

    #[test]
    fn seat_edges_stay_in_their_pitch_and_leave_the_aisle_clear() {
        for f in SIDES {
            for s in SIDES {
                let sh = Shell::new(View::Near, RUNNING);
                for (i, x) in SEAT_X.into_iter().enumerate() {
                    chair(&sh.body, [s * x, 0., 0.], f, if i == 0 { s } else { -s }, false);
                }
                for i in [0, 2] {
                    rail(&sh.body, [s * ARM_X[i], 0., 0.], f);
                }
                tray(&sh.body, [s * ARM_X[1], 0., 0.], f);
                let g = sh.pack().body;
                assert_eq!(g.indices.len() / 3, 128);
                for v in &g.vertices {
                    let [x, y, z] = v.position.map(f64::from);
                    assert!((0.339..1.388).contains(&(x * s)) && (0.46..1.24).contains(&y));
                    assert!(z.abs() < PITCH / 2.);
                }
            }
        }
    }

    #[test]
    fn all_levels_have_their_own_seats() {
        let mut hinges = 0;
        for n in 1..=8 {
            let car = Coach(n);
            let sh = Shell::new(View::Near, RUNNING);
            draw(&sh, car);
            let g = sh.pack().body;
            let tris = g.indices.len() / 3;
            assert!(tris < 4000);
            let mut crowns = [0; 3];
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                assert!(x.abs() < 1.50 && z > car.start() && z < car.end());
                if x.abs() < 0.33 {
                    assert!(!car.double() && y > ENTRY + 2.01);
                }
                for (i, floor) in [ENTRY, LOW, HIGH].into_iter().enumerate() {
                    if (y - floor - 1.239).abs() < 1e-5 {
                        crowns[i] += 1;
                    }
                }
                if (x.abs() - 1.256).abs() < 1e-5 && (y - 1.453).abs() < 1e-5 {
                    hinges += 1;
                }
            }
            // 손잡이마다 꼭짓점 6개.
            let count = [40, 48, 30, 48, 48, 40, 48, 40][n - 1];
            assert_eq!(crowns, if car.double() { [0, 144, 144] } else { [count * 6, 0, 0] });
        }
        assert_eq!(hinges, 60 * 4);
    }

    #[test]
    fn first_accessible_bay_has_no_table_or_fixed_seat_in_1a() {
        let sh = Shell::new(View::Near, RUNNING);
        let car = Coach(3);
        let bay = car.bays()[0];
        seating(&sh.body, car, bay, ENTRY);
        let g = sh.pack().body;
        assert_eq!(g.indices.len() / 3, 13 * 128 + 4 * 60);
        for v in &g.vertices {
            let [x, _, z] = v.position.map(f64::from);
            if x > 0. {
                assert!(z > bay.first + PITCH / 2.);
                if z < bay.first + 2.5 * PITCH {
                    assert!(x > 0.83);
                }
            }
        }
    }
}

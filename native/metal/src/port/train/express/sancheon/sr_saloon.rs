//! 303편성의 승강대와 객실. 손스침은 사진의 양쪽 기둥 대비 167/276, 192/317를 적용했다.
//! 특실·일반실의 모양과 재질은 공개 승차 사진을 참고한 추정이다. 해당 사진의 편성은 미확인이다.
//! https://2427junction.com/koreareportst.html
use super::*;

const RAIL: [f64; 2] = [1.320, 2.470];
const RADIUS: f64 = 0.014;
const PLATE: f64 = 2.720;

fn face(m: &CoachMesh, f: Finish, c: f64, mut p: [V; 4], sign: f64) {
    if sign < 0. {
        p.reverse();
    }
    m.quad(f, c, p[0], p[1], p[2], p[3], None, None, None);
}

/// 손스침은 기둥 안쪽 면 x=±1.15에 물린다. 문 양옆으로 각각 비상 손잡이와 호출부가 있다.
pub(super) fn grip(m: &CoachMesh, s: f64, z: f64, d: f64, pale: f64) {
    let [lo, hi] = [RAIL[0] + RADIUS, RAIL[1] - RADIUS];
    let at = |x: f64, h: f64, u: f64| [s * x, h, z + d * u];
    let points = [
        at(1.153, lo, 0.011),
        at(1.116, lo, 0.011),
        at(1.094, lo + 0.010, 0.014),
        at(1.088, lo + 0.035, 0.016),
        at(1.088, hi - 0.035, 0.016),
        at(1.094, hi - 0.010, 0.014),
        at(1.116, hi, 0.011),
        at(1.153, hi, 0.011),
    ];
    m.tube(STEEL, rgb(0xd1cec7), &points, RADIUS, 8., false);
    for y in [lo, hi] {
        m.rod(STEEL, SILVER, at(1.151, y, 0.011), at(1.142, y, 0.011), 0.025, 8., 0.022, false);
    }
    // 기둥 상단 y=3.01, 패널 상단 2.89, 하단 2.55. 관 상단과 80 mm 간격을 둔다.
    m.housing(
        indoor(0.46),
        tint(pale, 1.08),
        at(1.143, PLATE, 0.),
        [0.022, 0.340, 0.110],
        0.012,
        'x',
        2.,
    );
    let surface = |x: f64, y, h, w, c| m.box_(indoor(0.50), rgb(c), at(x, PLATE + y, 0.), [0.004, h, w]);
    if d > 0. {
        surface(1.131, 0., 0.252, 0.078, 0x76584b);
        surface(1.128, 0., 0.229, 0.067, 0x9f3026);
        surface(1.125, -0.063, 0.024, 0.047, 0xe8e1d1);
        m.rod(
            STEEL,
            SILVER,
            at(1.130, PLATE + 0.048, 0.),
            at(1.119, PLATE + 0.048, 0.),
            0.019,
            8.,
            0.016,
            true,
        );
    } else {
        surface(1.131, 0.091, 0.096, 0.081, 0xd8cdbc);
        for y in [0.068, 0.083, 0.098, 0.113] {
            m.sheet(
                indoor(0.28),
                FRAME,
                &side_at(s * 1.128),
                z - 0.025,
                PLATE + y - 0.002,
                z + 0.025,
                PLATE + y + 0.002,
                None,
            );
        }
        for (u, c) in [(0., 0x8e8474), (-0.055, 0x4c805f), (-0.110, 0xac5143)] {
            m.rod(
                indoor(0.54),
                rgb(c),
                at(1.133, PLATE + u, 0.),
                at(1.122, PLATE + u, 0.),
                0.019,
                8.,
                0.016,
                true,
            );
        }
    }
}

/// 통로 쪽 접이석의 등판 봉제선, 접힌 판의 돌출 턱과 아래 회전축.
pub(super) fn folding(m: &CoachMesh, s: f64, z: f64) {
    let x = s * 0.84;
    let grey = rgb(0xb1a99c);
    let front = flat_at(z + 0.117);
    m.sheet(indoor(0.41), grey, &front, x - 0.188, 1.737, x + 0.188, 1.748, None);
    m.sheet(indoor(0.24), DARK, &front, x - 0.051, 1.348, x + 0.051, 1.360, None);
    for u in SIDES {
        let p = x + u * 0.187;
        m.sheet(indoor(0.38), rgb(0x69203f), &flat_at(z + 0.077), p - 0.003, 1.792, p + 0.003, 1.904, None);
        m.box_(indoor(0.34), grey, [p, 1.349, z + 0.066], [0.024, 0.084, 0.051]);
        m.rod(STEEL, SILVER, [p, 1.339, z + 0.085], [p, 1.339, z + 0.118], 0.013, 8., 0.011, true);
    }
}

/// 특실 덮개의 세로 이음은 곡면을 따라 안쪽으로 2 mm 띄운다.
const LID: [UV; 8] = [
    [1.00, 2.800],
    [0.945, 2.825],
    [0.895, 2.88],
    [0.87, 2.95],
    [0.865, 3.03],
    [0.88, 3.11],
    [0.92, 3.18],
    [0.93, 3.21],
];
fn lid_x(h: f64) -> f64 {
    let i = LID.partition_point(|p| p[1] < h).clamp(1, LID.len() - 1);
    let [[x, a], [y, b]] = [LID[i - 1], LID[i]];
    mix(x, y, (h - a) / (b - a))
}
pub(super) fn lid(m: &CoachMesh, s: f64, z: f64, latch: Option<f64>) {
    for pair in LID.windows(2) {
        let edge = |[x, h]: UV, u| [s * (x - 0.002), h, z + u];
        face(
            m,
            indoor(0.32),
            rgb(0x79716a),
            [edge(pair[0], -0.003), edge(pair[0], 0.003), edge(pair[1], 0.003), edge(pair[1], -0.003)],
            s,
        );
    }
    let Some(mid) = latch else { return };
    // 아래쪽의 검은 손잡이는 덮개 경사가 크게 달라지는 곳에서 꺾인다.
    let band = |a, b, w: f64, inset: f64, c| {
        let p = |h, u| [s * (lid_x(h) - inset), h, mid + u];
        face(m, indoor(0.45), rgb(c), [p(a, -w), p(a, w), p(b, w), p(b, -w)], s);
    };
    band(2.909, 2.950, 0.032, 0.003, 0x353332);
    band(2.950, 3.016, 0.032, 0.003, 0xafa9a0);
    band(2.956, 2.969, 0.028, 0.006, 0x474543);
    band(2.978, 3.010, 0.025, 0.006, 0xe4dfd4);
    m.box_(indoor(0.22), DARK, [s * (lid_x(2.933) - 0.009), 2.933, mid], [0.017, 0.018, 0.057]);
}

fn shelf_y(x: f64) -> f64 {
    mix(2.995, 2.900, (x - 0.868) / (1.30 - 0.868))
}

/// 일반실 짐은 열린 선반에만 놓는다. 승객이나 짐의 난수 순서를 바꾸지 않는다.
pub(super) fn bag(m: &CoachMesh, s: f64, z: f64, w: f64, c: f64, bags: &mut Vec<[f64; 3]>) {
    let clear = |p: f64| {
        p.abs() + w * 0.5 < 6.90
            && bags
                .iter()
                .all(|&[side, at, width]| side != s || (p - at).abs() > 0.5 * (width + w) + 0.02)
    };
    let Some(z) = (0..=160).flat_map(|n| SIDES.map(move |d| z + d * n as f64 * 0.05)).find(|&p| clear(p)) else {
        return;
    };
    bags.push([s, z, w]);
    let rim = rounded(1.05, 0.052, 0.27, 0.104, 0.025, 2.);
    // 바닥의 평탄한 부분만 선반으로 1.5 mm 묻어 접점의 깜박임을 막는다.
    let at = |x: f64, h: f64, d: f64| [s * x, shelf_y(x) + if h.abs() < 1e-6 { -0.0015 } else { h }, z + d];
    let ring = |d| rim.iter().map(|&[x, h]| at(x, h, d)).collect::<Vec<V>>();
    let a = ring(-w * 0.5);
    let b = ring(w * 0.5);
    let lit = indoor(0.30);
    if s > 0. {
        m.loft(lit, c, &a, &b, true);
    } else {
        m.loft(lit, c, &b, &a, true);
    }
    for (cap, d) in [(&a, -s), (&b, s)] {
        for i in (1..cap.len() - 2).step_by(2) {
            face(m, lit, c, [cap[0], cap[i], cap[i + 1], cap[i + 2]], d);
        }
    }
    for e in SIDES {
        let d = e * w * 0.27;
        face(
            m,
            lit,
            tint(c, 1.55),
            [
                at(0.913, 0.024, d - 0.009),
                at(0.913, 0.024, d + 0.009),
                at(0.913, 0.081, d + 0.009),
                at(0.913, 0.081, d - 0.009),
            ],
            s,
        );
    }
}

pub(super) const LINTEL: f64 = 2.570;

/// JUN-33·34. 창 위의 덮개는 이어지지만 등은 각 창보다 짧고 창 사이 벽은 어둡다.
/// 창마다 길이의 72%를 비추는 것으로 어림한다. 끝 객차의 좁은 창도 같은 비율이다.
fn valance(m: &CoachMesh, kind: Kind, wall: f64) {
    let first = kind == Kind::First;
    let decor = Decor::Srt(first);
    let shade = decor.material(Skin::Wall, indoor(0.54));
    let lamp = if first { rgb(0xfff3de) } else { rgb(0xffecc5) };
    let [z0, z1] = kind.saloon();
    let span = |a: f64, b: f64, p: f64, q: f64, lit: bool| {
        for s in SIDES {
            m.sheet(shade, wall, &side_at(s * WALL), a, LINTEL, b, 2.680, Some(&[1., 1., q, p]));
        }
        let (f, c) = if lit { (indoor(2.08), lamp) } else { (indoor(0.36), tint(wall, 0.82)) };
        strip(m, f, c, [WALL, 2.680], [WALL - 0.020, 2.700], [a, b]);
    };
    let mut from = z0;
    for [a, b] in kind.bays() {
        let lip = (b - a) * 0.14;
        span(from, a, 0.78, 0.78, false);
        span(a, a + lip, 0.78, 1.52, false);
        span(a + lip, b - lip, 1.52, 1.52, true);
        span(b - lip, b, 1.52, 0.78, false);
        from = b;
    }
    span(from, z1, 0.78, 0.78, false);
}

/// 홈 안쪽의 등에서 판으로 번지는 빛. 등의 이음에는 짧은 그늘이 생기고
/// 통로에 가까운 쪽에서는 같은 은빛(특실) 또는 누런색(일반실)으로 모인다.
fn ceiling(m: &CoachMesh, [a, b]: UV, pitch: f64, first: bool) {
    let decor = Decor::Srt(first);
    let (light, glow, tint, shoulder, centre) =
        if first { (rgb(0xfff3dc), 3.2, rgb(0xcfccc5), 0.76, 0.64) } else { (rgb(0xffd9a0), 3.0, rgb(0xd6c09c), 0.74, 0.60) };
    let panel = decor.material(Skin::Ceiling, indoor(if first { 1.15 } else { 1.10 }));
    let seam = decor.material(Skin::Trim, indoor(0.32));
    let edge = |start: f64, end: f64, p: f64, q: f64| {
        if end <= start {
            return;
        }
        for s in SIDES {
            let rim = |z| [s * 0.735, 3.260, z];
            let join = |z| [s * 0.453, 3.273, z];
            m.quad(panel, tint, rim(start), rim(end), join(end), join(start), None, None, Some(&[p, q, shoulder, shoulder]));
        }
    };
    let n = ((b - a) / pitch) as usize;
    let start = (a + b - pitch * n as f64) / 2.;
    edge(a, start, 0.73, 0.73);
    for k in 0..n {
        let z = start + k as f64 * pitch;
        strip(m, indoor(glow), light, [0.815, 3.246], [0.735, 3.260], [z + 0.07, z + pitch - 0.07]);
        edge(z, z + pitch * 0.25, 0.73, 1.29);
        edge(z + pitch * 0.25, z + pitch * 0.75, 1.29, 1.29);
        edge(z + pitch * 0.75, z + pitch, 1.29, 0.73);
    }
    edge(start + n as f64 * pitch, b, 0.73, 0.73);
    // 휜 판의 면을 나눠 줄눈을 넣는다. 수평 막대는 중앙에 뜨고 양 끝은 판에 묻힌다.
    let side = [0.447, 3.273];
    let crown = [0., 3.280];
    strip(m, seam, tint, [0.453, 3.273], side, [a, b]);
    let step = if first { pitch } else { 2. * pitch };
    let count = ((b - a) / step) as usize;
    let mut from = a;
    for k in 0..=count {
        let z = (a + b) * 0.5 + step * (k as f64 - count as f64 * 0.5);
        if z - 0.003 <= a || z + 0.003 >= b {
            continue;
        }
        fade(m, panel, tint, side, crown, [shoulder, centre], [from, z - 0.003]);
        strip(m, seam, tint, side, crown, [z - 0.003, z + 0.003]);
        from = z + 0.003;
    }
    fade(m, panel, tint, side, crown, [shoulder, centre], [from, b]);
}

pub(super) fn room(m: &CoachMesh, kind: Kind, look: &Look) {
    debug_assert!(look.srt);
    let zs = kind.saloon();
    let first = kind == Kind::First;
    // 끊어진 간접등 사이에도 천장 뒷판이 연속되도록 홈을 막는다.
    let tan = if first { rgb(0xaaa79f) } else { rgb(0xbca585) };
    chain(
        m,
        indoor(0.46),
        tan,
        &[[0.815, 3.246], [0.815, 3.254], [0.735, 3.268], [0.735, 3.260]],
        zs,
    );
    if first {
        strip(m, indoor(0.60), rgb(0xf1e8d9), [0.935, 2.833], [0.922, 2.847], zs);
    } else {
        strip(m, indoor(0.35), tan, [1.30, 2.90], [1.31, 2.90], zs);
        strip(m, indoor(0.55), rgb(0xf3dfbd), [0.849, 2.957], [0.847, 2.972], zs);
    }
    valance(m, kind, look.wall);
    ceiling(m, zs, look.pitch[first as usize], first);
}

/// JUN-35. 뒤쪽에서 올라와 앞끝이 둥글게 내려가는 흰 기판과 그 위의 좁은 천.
fn pad(m: &CoachMesh, [x, y, z]: V, f: f64, s: f64, w: f64, cloth: f64) {
    let at = |u: f64, h: f64, d: f64| [x + u, y + h, z + f * d];
    let profile: [[f64; 4]; 5] = [
        [-0.147, 0.578, 0.636, 0.85],
        [-0.093, 0.592, 0.654, 0.98],
        [0.143, 0.594, 0.664, 1.],
        [0.229, 0.593, 0.658, 1.],
        [0.270, 0.599, 0.626, 0.76],
    ];
    let rings = profile.map(|[d, b, h, t]| {
        let u = w * t;
        vec![
            at(-u, b, d),
            at(u, b, d),
            at(u, h - 0.013, d),
            at(0.68 * u, h, d),
            at(-0.68 * u, h, d),
            at(-u, h - 0.013, d),
            at(-u, b, d),
        ]
    });
    let plastic = rgb(0xe0dacf);
    skin(m, indoor(0.46), plastic, &rings, |p| [x, y + 0.616, p[2]]);
    for (ring, dir) in [(&rings[0], -f), (&rings[4], f)] {
        for i in [1, 3] {
            face(m, indoor(0.46), plastic, [ring[0], ring[i], ring[i + 1], ring[i + 2]], dir);
        }
    }
    let cap = |[d, _, h, k]: [f64; 4]| SIDES.map(|side| at(side * w * k * 0.64, h + 0.002, d));
    for pair in profile[..4].windows(2) {
        let [a, b] = cap(pair[0]);
        let [c, d] = cap(pair[1]);
        face(m, indoor(0.40), cloth, [a, c, d, b], f);
    }
    // 자리 쪽의 옅은 회색 버튼판과 금속 조절부.
    let control = |d, h, t| at(-s * (w + t), h, d);
    face(
        m,
        indoor(0.39),
        rgb(0xb8b2a8),
        [
            control(0.027, 0.604, 0.001),
            control(0.027, 0.641, 0.001),
            control(0.179, 0.641, 0.001),
            control(0.179, 0.604, 0.001),
        ],
        -s * f,
    );
    for d in [0.049, 0.077, 0.105] {
        let button = |u, h| control(u, h, 0.0025);
        face(
            m,
            indoor(0.33),
            FRAME,
            [
                button(d - 0.006, 0.614),
                button(d - 0.006, 0.630),
                button(d + 0.006, 0.630),
                button(d + 0.006, 0.614),
            ],
            -s * f,
        );
    }
    m.rod(
        STEEL,
        SILVER,
        control(0.153, 0.622, 0.001),
        control(0.153, 0.622, 0.007),
        0.013,
        6.,
        0.011,
        true,
    );
}

pub(super) fn arm(m: &CoachMesh, [x, y, z]: V, f: f64, s: f64, first: bool, look: &Look) {
    debug_assert!(look.srt);
    let center = if first {
        (x - 0.59).abs() < 0.001
    } else {
        (x.abs() - PAIR).abs() < 0.001
    };
    if first && center {
        for dir in SIDES {
            pad(m, [x + dir * 0.022, y, z], f, -dir, 0.019, look.trim[1]);
        }
    } else {
        let cloth = if first { look.trim[1] } else { tint(look.cloth[1], 1.09) };
        pad(m, [x, y, z], f, s, 0.025, cloth);
    }
    // 통로 폭은 공용 치수에 고정한다. 받침의 아래쪽만 좌판 안쪽으로 굽힌다.
    let section = |h: f64, d: f64, a: f64, b: f64| {
        let p = |u, t| [x + u, y + h, z + f * t];
        let mut ring = [p(d - 0.012, a), p(d + 0.012, a), p(d + 0.012, b), p(d - 0.012, b)];
        if f < 0. {
            ring.reverse();
        }
        ring
    };
    let reach = if first { 0.127 } else { 0.099 };
    let offset = if center { 0. } else { -s * reach };
    let ribs = [
        section(0.613, 0., -0.117, -0.023),
        section(0.427, 0., -0.112, 0.050),
        section(0.314, offset, -0.104, 0.165),
    ];
    for p in ribs.windows(2) {
        m.loft(indoor(0.37), rgb(0xc8c2ba), &p[0], &p[1], true);
    }
    if center {
        m.box_(indoor(0.35), SILVER, [x, y + 0.31, z + f * 0.027], [reach * 2., 0.05, 0.28]);
        if first {
            face(m, indoor(0.30), FRAME, ribs[0], -1.);
        }
    }
}

fn outlet(m: &CoachMesh, x: f64, y: f64, z: f64, f: f64) {
    // 기존 두 좌석 사이 원통 위에 금속 링과 검은 안쪽 홈을 둔다.
    let ring = |r: f64, d: f64| -> [V; 10] {
        std::array::from_fn(|i| {
            let a = TAU * i as f64 / 10.;
            [x + f * r * js::cos(a), y + r * js::sin(a), z + f * d]
        })
    };
    let rim = ring(0.033, 0.244);
    let front = ring(0.030, 0.253);
    m.loft(indoor(0.41), SILVER, &rim, &front, true);
    m.loft(indoor(0.28), FRAME, &front, &ring(0.023, 0.250), true);
    for s in SIDES {
        let plane = flat_at(z + f * 0.250);
        m.sheet(
            indoor(0.12),
            rgb(0x060707),
            &plane,
            x + s * 0.010 - 0.003,
            y - 0.004,
            x + s * 0.010 + 0.003,
            y + 0.004,
            None,
        );
    }
}

pub(super) fn chair(m: &CoachMesh, [x, y, z]: V, f: f64, first: bool, look: &Look) {
    debug_assert!(look.srt);
    let back = |u: f64, h: f64, t: f64| [x + u, y + h, z + f * (t - 0.165 - (h - 0.42) * 0.31)];
    let cloth = look.cloth[!first as usize];
    let textile = finish(0.87, 0., 0.44, look.weave[!first as usize]);
    // 밝은 덮개 양옆의 짙은 특실 머리 날개, 일반실의 둥글게 좁아지는 붉은 봉제선.
    let profile = if first {
        [
            [0.986, 0.169, 0.264, 0.065],
            [1.025, 0.155, 0.275, 0.153],
            [1.112, 0.155, 0.285, 0.160],
            [1.197, 0.160, 0.282, 0.144],
            [1.226, 0.170, 0.260, 0.035],
        ]
    } else {
        [
            [0.816, 0.163, 0.207, 0.046],
            [0.931, 0.160, 0.214, 0.094],
            [1.058, 0.148, 0.203, 0.110],
            [1.145, 0.128, 0.190, 0.092],
            [1.203, 0.115, 0.164, 0.032],
        ]
    };
    for s in SIDES {
        let rows = profile.map(|[h, l, r, t]| {
            let p = |k, d| back(s * mix(l, r, k), h, d);
            vec![p(0., 0.017), p(0.26, 0.86 * t), p(0.70, t), p(0.92, 0.84 * t), p(1., 0.003)]
        });
        let color = if first { look.trim[0] } else { tint(cloth, 0.91) };
        skin(m, textile, color, &rows, |p| back(s * 0.170, p[1] - y, 0.));
        if first {
            // 진한 머리 옆띠에 좁은 가로 방향 요철이 비친다.
            for pair in rows[1..4].windows(2) {
                let bar = |j: usize, u: f64| {
                    let a = pair[0][j];
                    let b = pair[1][j];
                    [mix(a[0], b[0], u), mix(a[1], b[1], u), mix(a[2], b[2], u) + f * 0.0016]
                };
                face(
                    m,
                    indoor(0.38),
                    look.trim[1],
                    [bar(1, 0.39), bar(2, 0.39), bar(2, 0.47), bar(1, 0.47)],
                    s * f,
                );
            }
        }
    }
    // 좌판 앞단을 둥글게 말고 중앙을 살짝 눌러 양옆의 도톰한 부분과 잇는다.
    let half = if first { 0.255 } else { 0.215 };
    let nose = [
        [0.102, 0.433, 0.446],
        [0.204, 0.467, 0.481],
        [0.281, 0.458, 0.464],
        [0.330, 0.426, 0.420],
        [0.333, 0.411, 0.422],
    ];
    let rows = nose.map(|[d, mid, edge]| {
        let at = |u: f64, h| [x + half * u, y + h, z + f * d];
        vec![
            at(-0.89, edge - 0.022),
            at(-0.71, edge),
            at(0., mid),
            at(0.71, edge),
            at(0.89, edge - 0.022),
        ]
    });
    skin(m, textile, tint(cloth, 1.04), &rows, |p| [x, y + 0.382, p[2]]);
    if !first && x.abs() < 0.85 {
        outlet(m, PAIR * x.signum(), y + 0.24, z, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_lights_stop_at_each_pier_and_clear_the_glass() {
        let look = &super::super::super::srt::LOOK;
        for kind in [Kind::First, Kind::Middle, Kind::End] {
            let m = mesh();
            valance(&m, kind, look.wall);
            let g = m.take().body;
            assert!(g.vertices.iter().all(|v| v.finish[3] == 1 && v.position[1] > 2.565));
            let lights: Vec<_> = g.vertices.chunks_exact(4).filter(|q| q[0].finish[2] > 60).collect();
            assert_eq!(lights.len(), 2 * kind.bays().len());
            for ([a, b], pair) in kind.bays().into_iter().zip(lights.chunks_exact(2)) {
                for (q, side) in pair.iter().zip(SIDES) {
                    let [x, y, z] = q[0].position.map(f64::from);
                    assert!((x - side * WALL).abs() < 1e-5 && y > 2.67);
                    assert!((z - mix(a, b, 0.14)).abs() < 1e-5);
                    assert!((f64::from(q[1].position[2]) - mix(a, b, 0.86)).abs() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn ceiling_seams_share_the_panel_slope_without_a_second_layer() {
        let look = &super::super::super::srt::LOOK;
        for kind in [Kind::First, Kind::Middle, Kind::End] {
            let m = mesh();
            let [a, b] = kind.saloon();
            let first = kind == Kind::First;
            ceiling(&m, [a, b], look.pitch[first as usize], first);
            let g = m.take().body;
            let mut area = 0.;
            let mut shade = [u8::MAX, 0];
            for tri in g.indices.chunks_exact(3) {
                let [u, v, w] = [0, 1, 2].map(|i| g.vertices[tri[i] as usize].position.map(f64::from));
                if [u, v, w].iter().all(|p| p[0].abs() < 0.73501) {
                    area += ((v[0] - u[0]) * (w[2] - u[2]) - (v[2] - u[2]) * (w[0] - u[0])).abs() / 2.;
                }
            }
            assert!((area - 1.47 * (b - a)).abs() < 1e-4);
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                assert!(z >= a - 1e-5 && z <= b + 1e-5 && v.finish[3] == 1);
                if x.abs() <= 0.44701 {
                    assert!((y - mix(3.280, 3.273, x.abs() / 0.447)).abs() < 1e-5);
                }
                if (x.abs() - 0.735).abs() < 1e-5 && v.finish[2] < 60 {
                    shade = [shade[0].min(v.color[0]), shade[1].max(v.color[0])];
                }
            }
            assert!(shade[1].saturating_sub(shade[0]) > 50);
        }
    }

    #[test]
    fn handrail_clears_the_buttons_folded_seat_and_steps() {
        let ratio = (RAIL[1] - RAIL[0]) / 1.90;
        for measured in [167. / 276., 192. / 317.] {
            assert!((ratio - measured).abs() < 0.002);
        }
        for s in SIDES {
            for d in SIDES {
                let m = mesh();
                grip(&m, s, -0.66 * d, d, WHITE);
                let g = m.take().body;
                let (mut top, mut bottom) = (0_f64, 3_f64);
                let mut ends = [false; 2];
                for v in &g.vertices {
                    let [x, y, z] = v.position.map(f64::from);
                    assert!(x * s > 1.073 && x * s < 1.155 && z.abs() > 0.60);
                    if y > 2.5 {
                        bottom = bottom.min(y);
                        assert!(y < 2.891);
                    } else {
                        top = top.max(y);
                        for (i, h) in RAIL.iter().enumerate() {
                            // 굽은 팔각 관의 맨 윗점은 단면 회전으로 약 0.044 mm 낮아진다.
                            if (x * s - 1.153).abs() < 1e-5 && (y - h).abs() < 0.0001 {
                                ends[i] = true;
                            }
                        }
                    }
                }
                assert_eq!(ends, [true, true]);
                assert!(bottom - top > 0.068);
                folding(&m, s, -0.72);
                assert!(m.take().body.vertices.iter().all(|v| v.position[0].abs() < 1.06));
            }
        }
    }

    #[test]
    fn luggage_sits_on_the_slope_without_crossing_its_neighbour() {
        let m = mesh();
        let mut bags = Vec::new();
        for s in SIDES {
            for _ in 0..7 {
                bag(&m, s, 6.35, 0.60, DARK, &mut bags);
            }
        }
        assert_eq!(bags.len(), 14);
        for (i, &[s, z, w]) in bags.iter().enumerate() {
            for &[other, p, h] in &bags[..i] {
                assert!(s != other || (z - p).abs() > (w + h) * 0.5 + 0.019);
            }
        }
        let mut contact = 0;
        for v in &m.take().body.vertices {
            let [x, y, z] = v.position.map(f64::from);
            assert!((0.91..1.19).contains(&x.abs()) && z.abs() < 6.90);
            let gap = y - shelf_y(x.abs());
            assert!((-0.0016..0.105).contains(&gap) && y < 3.09);
            if gap < 0. {
                contact += 1;
            }
        }
        assert!(contact >= 4 * bags.len());
    }

    #[test]
    fn lid_seams_follow_the_closed_bins() {
        for s in SIDES {
            let m = mesh();
            lid(&m, s, 0., Some(0.53));
            let g = m.take().body;
            for v in &g.vertices {
                let [x, h, z] = v.position.map(f64::from);
                let inset = lid_x(h) - s * x;
                if z.abs() < 0.004 {
                    assert!((inset - 0.002).abs() < 1e-5);
                } else {
                    assert!((-0.003..0.022).contains(&inset));
                }
            }
            assert!(g.indices.len() / 3 < 64);
        }
    }

    #[test]
    fn seat_additions_leave_the_rotated_aisle_open() {
        let look = &super::super::super::srt::LOOK;
        assert_eq!(look.number, "303");
        assert_eq!(look.pitch, [0.96, 1.06]);
        assert_eq!(look.capacity[3..5], [56, 48]);
        for (xs, first) in [(&STANDARD[..], false), (&ACCESSIBLE[..], false), (&FIRST[..], true)] {
            let m = mesh();
            let mut arms = 0;
            for &x in xs {
                let single = xs.len() == 3 && x < 0.;
                for s in SIDES {
                    if !single && x.abs() > 0.85 && s * x < 0. {
                        continue;
                    }
                    arm(&m, [armrest(x, s, first, single), FLOOR, 0.], -1., s, first, look);
                    arms += 1;
                }
                chair(&m, [x, FLOOR, 0.], -1., first, look);
            }
            let g = m.take().body;
            let [a, b] = aisle(first);
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                let p = if first { -x } else { x };
                assert!(p.abs() < WALL && (p < a || p > b));
                assert!(z.abs() < 0.52 && y > FLOOR);
            }
            assert!(g.indices.len() / 3 <= 187 * arms + 50);
        }
    }
}

//! 일반실의 그물, 접상, 끝문은 133열차 승차 사진, 허리 곡선은 158열차 사진의 비례다.
//! 특실은 2015년 25편성의 단독석과 두 자리 사진을 형상에만 참고했다. 치수는 추정이다.
//! https://commons.wikimedia.org/wiki/File:KTX-I_first_01.jpg
//! https://commons.wikimedia.org/wiki/File:KTX-I_first_02.jpg
use super::*;

// 좌석 뒤를 보는 면은 좌석 진행 방향 f와 반대로, 막음판과 천은 겉으로 향하게 한다.
fn panel(m: &CoachMesh, finish: Finish, color: f64, mut points: [V; 4], direction: f64) {
    if direction < 0. {
        points.reverse();
    }
    let [a, b, c, d] = points;
    m.quad(finish, color, a, b, c, d, None, None, None);
}

/// 특실 팔걸이 한 개의 받침과 완충재. d는 좌석 앞쪽으로 갈수록 커진다.
fn pad(m: &CoachMesh, [x, y, z]: V, f: f64, cloth: f64, pair_side: f64) {
    let double = pair_side != 0.;
    let w = if double { 0.0175 } else { 0.034 };
    let at = |u: f64, h: f64, d: f64| [x + u, y + h, z + f * d];
    let sweep = |finish: Finish, c: f64, sections: [[f64; 4]; 4]| {
        let rows = sections.map(|[d, b, t, k]| [at(-w * k, b, d), at(w * k, b, d), at(w * k, t, d), at(-w * k, t, d)]);
        upholstery(m, &rows, true, f, finish, c);
        panel(m, finish, c, rows[0], -f);
        panel(m, finish, c, rows[3], f);
    };
    let base = if double { 0.565 } else { 0.496 };
    sweep(
        indoor(0.43),
        rgb(0xb4aea3),
        [
            [-0.213, 0.534, 0.643, 0.84],
            [-0.109, base, 0.628, 0.96],
            [0.203, base + 0.027, 0.631, 0.96],
            [0.246, 0.559, 0.623, 0.85],
        ],
    );
    // 두 개의 안쪽 팔걸이는 천이 각각 앞까지 감긴다. 바깥에는 금속 뚜껑이 드러난다.
    let end = if double { 0.249 } else { 0.169 };
    sweep(
        velour(0.40),
        cloth,
        [
            [-0.182, 0.613, 0.650, 0.88],
            [-0.148, 0.597, 0.682, 1.],
            [end - 0.029, 0.592, 0.683, 1.],
            [end, 0.604, 0.658, 0.91],
        ],
    );
    for s in SIDES {
        if s * pair_side < 0. {
            continue;
        }
        let side = |d, h| at(s * (w + 0.001), h, d);
        panel(
            m,
            indoor(0.40),
            SILVER,
            [side(0.054, 0.616), side(0.054, 0.650), side(0.121, 0.650), side(0.121, 0.616)],
            s * f,
        );
    }
    if !double {
        let lid = |d, h| [at(-0.031, h, d), at(0.031, h, d)];
        let [a, b] = lid(0.162, 0.668);
        let [c, d] = lid(0.239, 0.664);
        let [e, g] = lid(0.246, 0.614);
        panel(m, STEEL, SILVER, [a, c, d, b], f);
        panel(m, STEEL, rgb(0x8a8985), [c, e, g, d], f);
        for s in SIDES {
            let side = |h, d| at(s * 0.031, h, d);
            panel(
                m,
                STEEL,
                SILVER,
                [side(0.614, 0.162), side(0.668, 0.162), side(0.664, 0.239), side(0.614, 0.246)],
                s * f,
            );
        }
        panel(
            m,
            indoor(0.28),
            DARK,
            [
                at(-0.007, 0.670, 0.184),
                at(-0.007, 0.666, 0.238),
                at(0.007, 0.666, 0.238),
                at(0.007, 0.670, 0.184),
            ],
            f,
        );
    }
}

/// 두 자리 사이의 이중 팔걸이와 마지막 줄의 독립 팔걸이를 구별한다.
pub(super) fn first_arm(m: &CoachMesh, [x, y, z]: V, f: f64, cloth: f64, stands: bool, pair: bool) {
    if pair {
        for s in SIDES {
            pad(m, [x + s * 0.0195, y, z], f, cloth, s);
        }
        let foot = |u, h, d| [x + u, y + h, z + f * d];
        block(m, indoor(0.33), SILVER, &foot, f, [-0.059, 0.059], [0.302, 0.329], [-0.16, -0.072]);
        block(m, indoor(0.33), SILVER, &foot, f, [-0.016, 0.016], [0.319, 0.587], [-0.149, -0.083]);
        return;
    }
    // 통로 쪽 끝점은 옆의 스위치 1 mm까지 포함해 원래의 x±22 mm에 맞춘다.
    let mid = if stands { x + x.signum() * 0.013 } else { x };
    pad(m, [mid, y, z], f, cloth, 0.);
    if stands {
        let leg = |u: f64, h: f64, d: f64| [mid + u, y + h, z + f * (d - 0.02 - (h - 0.02) * 0.30)];
        block(m, indoor(0.35), rgb(0x89877f), &leg, f, [-0.016, 0.016], [0., 0.588], [-0.025, 0.04]);
    }
}

type Back<'a> = &'a dyn Fn(f64, f64, f64) -> V;

fn wings(m: &CoachMesh, at: Back<'_>, f: f64, cloth: f64) {
    for s in SIDES {
        // 흰 덮개의 반폭 0.245를 피해, 어깨에서 머리 옆을 지나 꼭대기 아래로 말아 넣는다.
        let sections = [
            [0.896, 0.418, 0.057],
            [0.960, 0.420, 0.099],
            [1.075, 0.422, 0.151],
            [1.137, 0.396, 0.144],
            [1.172, 0.353, 0.035],
        ]
        .map(|[h, edge, t]| {
            [
                at(s * 0.249, h, js::min(t * 0.9, 0.055)),
                at(s * 0.304, h, t - 0.010),
                at(s * (edge - 0.031), h, t),
                at(s * (edge - 0.022), h, 0.011),
            ]
        });
        upholstery(m, &sections, false, s * f, velour(0.42), cloth);
    }
    // 등 중간을 가로지르는 봉제선.
    let line = |u, h| at(u, h, 0.081);
    panel(
        m,
        velour(0.34),
        tint(cloth, 0.69),
        [line(-0.28, 0.777), line(0.28, 0.777), line(0.28, 0.781), line(-0.28, 0.781)],
        f,
    );
}

fn net_and_tray(m: &CoachMesh, at: Back<'_>, f: f64) {
    let patch = |a, b, p, q, d, c| panel(m, indoor(0.45), c, [at(a, p, d), at(b, p, d), at(b, q, d), at(a, q, d)], -f);
    for s in SIDES {
        let x = s * 0.42;
        // 철선의 고리와 나사 머리. 책자 앞에서 위쪽 끈이 가운데로 살짝 처진다.
        let rim = |i: f64| {
            let angle = js::PI * i / 3.;
            at(x + 0.018 * js::cos(angle), 0.925 + 0.008 * js::sin(angle), -0.082)
        };
        panel(m, STEEL, SILVER, [rim(0.), rim(1.), rim(2.), rim(3.)], -f);
        panel(m, STEEL, SILVER, [rim(0.), rim(3.), rim(4.), rim(5.)], -f);
        patch(x - 0.006, x + 0.006, 0.923, 0.927, -0.084, DARK);
        let top = |u, h| at(u, h, -0.080);
        panel(
            m,
            indoor(0.33),
            DARK,
            [top(0., 0.908), top(x, 0.923), top(x, 0.927), top(0., 0.912)],
            -s * f,
        );
        // 접상 양단 금속 경첩
        let u = 0.382 * s;
        patch(u - 0.036, u + 0.036, 0.361, 0.380, -0.096, SILVER);
        patch(u - 0.025, u + 0.025, 0.368, 0.373, -0.098, DARK);
    }
    patch(-0.061, 0.061, 0.579, 0.587, -0.097, SILVER);
    patch(-0.419, 0.419, 0.632, 0.637, -0.106, rgb(0xd1d2cd));
}

pub(super) fn chair(m: &CoachMesh, [x, y, z]: V, f: f64, cloth: f64, wide: f64, number: usize) {
    let first = (2..=4).contains(&number);
    let at = |u: f64, h: f64, d: f64| [x + wide * u, y + h, z + f * (d - 0.17 - (h - 0.40) * 0.27)];
    // 옆구리를 감싸고 어깨로 갈수록 안으로 들어가는 허리 단면. 일반실은 굴곡이 얕다.
    let bulge = if first { 0.042 } else { 0.016 };
    let lumbar = [
        [0.435, 0.414, 0.058],
        [0.593, 0.459, 0.065 + bulge],
        [0.773, 0.438, 0.077],
        [0.892, 0.400, 0.057],
    ]
    .map(|[h, w, t]| [at(-w, h, 0.026), at(-0.74 * w, h, t), at(0.74 * w, h, t), at(w, h, 0.026)]);
    upholstery(m, &lumbar, false, f, velour(0.44), cloth);
    if first {
        wings(m, &at, f, cloth);
    } else {
        net_and_tray(m, &at, f);
    }
}

/// 마주 보는 일반실 8·9열 사이. 접힌 두 겹 측면의 틈, 경첩과 통로 쪽 삼각형 단면.
pub(super) fn table(m: &CoachMesh, s: f64, z: f64) {
    let x = 0.831 * s;
    for k in SIDES {
        let edge = |u, h| [x + u, FLOOR + h, z + k * 0.093];
        panel(
            m,
            indoor(0.32),
            rgb(0x777872),
            [edge(-0.455, 0.737), edge(0.455, 0.737), edge(0.455, 0.740), edge(-0.455, 0.740)],
            k,
        );
        // 기존 경첩 몸통의 바깥 면은 중앙에서 95 mm다.
        let hinge = |u, h| [x + u, FLOOR + h, z + k * 0.097];
        for u in [-0.329, 0.329] {
            panel(
                m,
                STEEL,
                SILVER,
                [
                    hinge(u - 0.016, 0.727),
                    hinge(u + 0.016, 0.727),
                    hinge(u + 0.016, 0.735),
                    hinge(u - 0.016, 0.735),
                ],
                k,
            );
        }
        let end = |h, d| [x - s * 0.461, FLOOR + h, z + k * d];
        panel(
            m,
            indoor(0.40),
            rgb(0xb2b0a7),
            [end(0.720, 0.088), end(0.724, 0.091), end(0.755, 0.020), end(0.751, 0.016)],
            -s * k,
        );
    }
}

/// rts-025의 천장. 선반에서 등까지 이어지는 무광판 세 면과 중앙의 반사판을 구분한다.
#[derive(Clone, Copy)]
pub(super) enum Headliner {
    Slope,
    Shoulder,
    Cove,
    Crown,
}

impl Headliner {
    pub(super) fn draw(self, m: &CoachMesh, decor: Decor, old: Finish, color: f64, [a, b, c, d]: [V; 4]) {
        // 각 면의 시작과 끝이 같은 노출로 만나게 한다. 중앙판은 등으로 갈수록 좁게 빛난다.
        let (levels, roughness) = match self {
            Self::Slope => ([0.36, 0.41, 0.45, 0.49, 0.54], [0.84, 0.81, 0.79, 0.77]),
            Self::Shoulder => ([0.54, 0.60, 0.71, 0.87, 1.12], [0.76, 0.75, 0.73, 0.72]),
            Self::Cove => ([1.12, 1.23, 1.34, 1.47, 1.60], [0.71, 0.70, 0.68, 0.65]),
            Self::Crown => ([1.12, 0.99, 0.92, 0.97, 1.02], [0.41, 0.39, 0.37, 0.35]),
        };
        let mut base = decor.material(Skin::Ceiling, old);
        if !matches!(self, Self::Crown) {
            // 객실의 거리별 잔결 처리를 공유하되 광택은 펠트와 다르게 둔다.
            base.v[3] = 27.;
        }
        // 가로 이음 가까이만 반사가 약해진다. 긴 등 바로 옆에는 이음이 없다.
        let lip = (0.018 / (b[2] - a[2]).abs()).min(0.20);
        let cuts = [0., lip, 1. - lip, 1.];
        let dark = |i| match self {
            Self::Cove => 1.,
            Self::Shoulder if i == 4 => 1.,
            Self::Crown => 0.93,
            _ => 0.87,
        };
        let section = |i: usize| {
            let u = i as f64 * 0.25;
            let (l, r) = (along(a, d, u), along(b, c, u));
            cuts.map(|t| along(l, r, t))
        };
        let mut low = section(0);
        for i in 0..4 {
            let high = section(i + 1);
            let edge = |j| {
                let factor = |k| if j == 0 || j == 3 { dark(k) } else { 1. };
                [levels[i] * factor(i), levels[i + 1] * factor(i + 1)]
            };
            for j in 0..3 {
                let mut f = base;
                let joint = j != 1 && !matches!(self, Self::Cove);
                f.v[0] = roughness[i] + if joint { 0.08 } else { 0. };
                let [p, q] = edge(j);
                let [r, t] = edge(j + 1);
                m.quad(f, color, low[j], low[j + 1], high[j + 1], high[j], None, None, Some(&[p, r, t, q]));
            }
            low = high;
        }
    }
}

/// 끝판은 내부 폭을 다 채운다. KTX-I first 01·02의 창 옆 세로 마감은 선반에서 끊긴다.
pub(super) fn end_wall(m: &CoachMesh, z: f64) {
    // 옆 마개가 내벽과 같은 면에서 깜빡이지 않도록 벽 속으로 2 mm씩 물린다.
    m.box_(indoor(0.34), rgb(0x8fa7a1), [0., 2.08, z + 0.05], [2. * (WALL + 0.002), 2.04, 0.04]);
    for s in SIDES {
        let at = |out: f64, h| [s * (WALL - out), h, z + 0.010 + out];
        for (lo, hi) in [(1.78, 2.62), (SHELF, 2.964)] {
            let a = at(0., lo);
            let b = at(0.020, lo);
            let c = at(0.020, hi);
            let d = at(0., hi);
            panel(m, indoor(0.39), rgb(0xb2b5a9), [a, b, c, d], s);
        }
    }
}

/// 창 사이의 세로 덮개와 고정구 셋은 rtb-039, 전구색 등 아래의 밝은 띠는 rts-025.
/// 창을 자르는 분류와 판의 외곽은 유지하고 덮개 자리만큼 벽을 비운다.
pub(super) fn wall(m: &CoachMesh, s: f64, [near, end]: UV, bays: &[UV; 9], kind: Kind, decor: Decor) {
    let lining = finish(0.6, 0.02, 0.50, 20. + kind.code());
    let pale = rgb(0xd8d3c6);
    let at = side_at(s * WALL);
    let base = decor.material(Skin::Wall, lining);
    let mut start = near;
    for (i, &[a, b]) in bays.iter().enumerate() {
        let joint = bays.get(i + 1).map(|next| (b + next[0]) * 0.5);
        let stop = joint.map_or(end, |z| z - 0.012);
        // 창 위와 옷걸이 아래의 명암 차이. 등에서 먼 쪽은 더 거칠고 빛이 적게 닿는다.
        let (p, q) = if s > 0. { (stop, start) } else { (start, stop) };
        let mut y = 2.50;
        let mut light = 1.14;
        for (bottom, shade, rough) in [(2.32, 1.01, -0.05), (2.15, 0.90, 0.), (1.77, 0.82, 0.04), (0.85, 0.75, 0.08)] {
            let mut film = base;
            film.v[0] += rough;
            m.sheet(film, pale, &at, p, y, q, bottom, Some(&[light, light, shade, shade]));
            (y, light) = (bottom, shade);
        }
        let [left, right] = lamp_span(a, b);
        let spill = |lo, hi, l, r| {
            let (p, q, u, v) = if s > 0. { (hi, lo, r, l) } else { (lo, hi, l, r) };
            m.sheet(base, pale, &at, p, 2.62, q, 2.50, Some(&[u, v, 1.14, 1.14]));
        };
        let lit = 1.40;
        spill(start, left, 0.96, lit);
        if let Some([u, v]) = lamp_divider(kind, a, b) {
            let mid = (a + b) * 0.5;
            spill(left, u, lit, lit);
            spill(u, mid, lit, 0.93);
            spill(mid, v, 0.93, lit);
            spill(v, right, lit, lit);
        } else {
            spill(left, right, lit, lit);
        }
        spill(right, stop, lit, 0.96);
        let Some(z) = joint else { break };
        let face = side_at(s * (WALL - 0.002));
        let strip = |d, y| face(z + d, y);
        decor.panel(
            m,
            Skin::Wall,
            lining,
            rgb(0xcecabe),
            [strip(s * 0.009, 2.62), strip(-s * 0.009, 2.62), strip(-s * 0.009, 0.85), strip(s * 0.009, 0.85)],
        );
        for d in SIDES {
            let edge = z + d * 0.012;
            let lip = d * 0.009;
            panel(m, lining, rgb(0x9d988d), [at(edge, 2.62), strip(lip, 2.62), strip(lip, 0.85), at(edge, 0.85)], s * d);
        }
        start = z + 0.012;
        if kind == Kind::First {
            continue;
        }
        for y in [1.808, 1.975, 2.107] {
            let head = side_at(s * (WALL - 0.003));
            m.sheet(indoor(0.36), SILVER, &head, z - s * 0.005, y - 0.005, z + s * 0.005, y + 0.005, Some(&[0.5, 0.6, 1.2, 1.1]));
            m.sheet(indoor(0.25), DARK, &side_at(s * (WALL - 0.004)), z - s * 0.002, y - 0.002, z + s * 0.002, y + 0.002, None);
        }
    }
}

/// rtb-038에는 세로 덮개 양옆으로 옷걸이 판이 한 장씩, 판마다 걸쇠가 두 개다.
pub(super) fn hooks(m: &CoachMesh, s: f64, z: f64, kind: Kind) {
    for d in SIDES {
        if kind == Kind::First {
            let at = |out: f64, y: f64| [s * (WALL - out), y, z + d * 0.05];
            m.rod(indoor(0.42), rgb(0xb4b6b2), at(0.0, 2.27), at(0.008, 2.27), 0.016, 10., 0.014, true);
            m.tube(indoor(0.42), rgb(0xb4b6b2), &[at(0.004, 2.27), at(0.034, 2.262), at(0.046, 2.285)], 0.005, 6., false);
            continue;
        }
        let mid = z + d * 0.082;
        let coat = indoor(0.44);
        // 판의 아래 모서리를 좌석 덮개보다 4 mm 위에 두고 걸쇠도 판 중심에서 잰다.
        let y = 2.276;
        m.box_(coat, rgb(0xcac6ba), [s * (WALL - 0.003), y, mid], [0.006, 0.035, 0.098]);
        for side in SIDES {
            let at = |out: f64, h: f64, w: f64| [s * (WALL - out), y + h, mid + 0.033 * side + s * w];
            let ring = |u, v, a, b| [at(u, v, -0.010), at(a, b, -0.010), at(a, b, 0.010), at(u, v, 0.010)];
            let root = ring(0.005, 0.004, 0.005, -0.007);
            let bend = ring(0.030, -0.006, 0.036, -0.015);
            let tip = ring(0.038, 0.015, 0.047, 0.013);
            m.loft(coat, rgb(0xd1cdc4), &root, &bend, true);
            m.loft(coat, rgb(0xdfdcd1), &bend, &tip, true);
            panel(m, coat, SILVER, tip, 1.);
        }
    }
}

/// rts-025의 화면 앞 원형 살. 폭은 중앙판의 약 1/4로, 두 번째 위치는 대칭으로 추정했다.
pub(super) fn ceiling_grilles(m: &CoachMesh, bays: &[UV; 9]) {
    for [a, b] in [bays[2], bays[6]] {
        let z = (a + b) * 0.5;
        let rim = |radius: f64, y| {
            std::array::from_fn::<_, 16, _>(|i| {
                let angle = TAU * i as f64 / 16.;
                [radius * js::cos(angle), y, z + radius * js::sin(angle)]
            })
        };
        let face = rim(0.071, 3.072);
        let back = rim(0.071, 3.076);
        m.loft(indoor(0.54), rgb(0xb4afa6), &rim(0.082, 3.079), &face, true);
        m.loft(indoor(0.34), rgb(0x7a7870), &face, &back, true);
        for k in 1..15 {
            m.tri(indoor(0.25), DARK, back[0], back[k], back[k + 1]);
        }
        for k in -4..=4 {
            let x = k as f64 * 0.014;
            let tip = |u: f64, d: f64| [u, 3.073, z + d * js::sqrt(0.0715 * 0.0715 - u * u)];
            let (l, r) = (x - 0.003, x + 0.003);
            panel(m, indoor(0.50), rgb(0xc9c4b8), [tip(l, -1.), tip(r, -1.), tip(r, 1.), tip(l, 1.)], 1.);
        }
    }
}

fn lamp_span(a: f64, b: f64) -> UV {
    let inset = (b - a) * 0.14;
    [a + inset, b - inset]
}

// 25편성 특실 양쪽 모두 큰 창 위에 등이 두 곳으로 갈린다. 간격은 창 너비의 1/5로 추정했다.
fn lamp_divider(kind: Kind, a: f64, b: f64) -> Option<UV> {
    (kind == Kind::First && b - a > 1.).then(|| [mix(a, b, 0.40), mix(a, b, 0.60)])
}

/// 선반의 유리빛 테와 창 위 짧은 전구색 등. 기존 발광판과 독서등은 유지한다.
pub(super) fn shelf(m: &CoachMesh, s: f64, [z0, z1]: UV, bays: &[UV], kind: Kind) {
    let face = |z, h| [s * 0.842, h, z];
    panel(m, STEEL, SILVER, [face(z0, 2.691), face(z1, 2.691), face(z1, 2.702), face(z0, 2.702)], s);
    let cap = |a, b| {
        let at = |x: f64, z| [s * x, 2.617, z];
        panel(
            m,
            indoor(0.46),
            rgb(0x97958a),
            [at(1.201, a), at(1.295, a), at(1.295, b), at(1.201, b)],
            s,
        );
    };
    let mut last = z0;
    for &[a, b] in bays {
        let [left, right] = lamp_span(a, b);
        cap(last, left);
        if let Some([start, end]) = lamp_divider(kind, a, b) {
            cap(start, end);
        }
        last = right;
    }
    cap(last, z1);
}

/// 객실의 고정된 양 끝문. 승하차용 외부 슬라이딩 문과 독립된 안쪽 손잡이다.
pub(super) fn door(m: &CoachMesh, z: f64, d: f64) {
    let at = |x, y, t| [x, y, z + d * t];
    let plate = |w: f64, h: f64, t: f64| {
        let x = 0.362;
        let y = 2.375;
        let r = 0.007;
        let mut rim = [
            [-w + r, -h],
            [w - r, -h],
            [w, -h + r],
            [w, h - r],
            [w - r, h],
            [-w + r, h],
            [-w, h - r],
            [-w, -h + r],
        ]
        .map(|[u, v]| at(x + u, y + v, t));
        if d < 0. {
            rim.reverse();
        }
        rim
    };
    let base = plate(0.032, 0.110, 0.010);
    let top = plate(0.031, 0.109, 0.026);
    let rim = plate(0.017, 0.077, 0.026);
    let inset = plate(0.013, 0.073, 0.014);
    m.loft(indoor(0.35), rgb(0x686961), &base, &top, true);
    m.loft(STEEL, SILVER, &top, &rim, true);
    m.loft(indoor(0.26), rgb(0x555852), &rim, &inset, true);
    for j in [1, 3, 5] {
        m.quad(indoor(0.23), DARK, inset[0], inset[j], inset[j + 1], inset[j + 2], None, None, None);
    }
    for s in SIDES {
        let trim = |x: f64, y| at(s * x, y, 0.015);
        panel(
            m,
            STEEL,
            SILVER,
            [trim(0.397, 1.153), trim(0.405, 1.153), trim(0.405, 2.958), trim(0.397, 2.958)],
            s * d,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty() -> CoachMesh {
        CoachMesh::new(false, false, false)
    }

    #[test]
    fn light_falls_on_the_lining_and_the_fixings_stay_between_windows() {
        for kind in [Kind::End, Kind::Middle, Kind::First] {
            let bays = window_bays(kind);
            let first = kind == Kind::First;
            let near = if kind == Kind::End { -7. } else { -kind.stop() + 0.05 };
            for s in SIDES {
                let m = empty();
                wall(&m, s, [near, kind.stop() - 0.02], &bays, kind, Decor::Ktx(first));
                let g = m.take().body;
                assert_eq!(g.indices.len() / 3, if first { 270 } else { 318 });
                let code = (20. + kind.code()) as u8;
                for v in &g.vertices {
                    let [x, _, z] = v.position.map(f64::from);
                    if v.finish[3] == code {
                        assert!(v.normal[0] as f64 * s < 0.);
                        assert_eq!(v.finish[2], 16);
                    } else {
                        assert!(!first && s * x < WALL - 0.002);
                        assert!(bays.windows(2).any(|pair| pair[0][1] < z && z < pair[1][0]));
                    }
                }
                for &[a, b] in &bays {
                    for edge in lamp_span(a, b) {
                        let mut lit = g.vertices.iter().filter(|v| (f64::from(v.position[2]) - edge).abs() < 1e-5);
                        let bright = lit.clone().find(|v| v.position[1] == 2.62).unwrap();
                        let shade = lit.find(|v| v.position[1] == 2.50).unwrap();
                        assert!(bright.color[0] > shade.color[0] && bright.color[1] > shade.color[1]);
                        assert!(bright.color[..3].iter().all(|&c| c < 255));
                    }
                }
            }
        }
    }

    #[test]
    fn paired_hooks_clear_the_trim_and_the_nearest_seat() {
        for s in SIDES {
            let m = empty();
            hooks(&m, s, 0., Kind::Middle);
            let g = m.take().body;
            assert_eq!(g.indices.len() / 3, 96);
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                assert!(s * x >= WALL - 0.048 && s * x <= WALL + 1e-5);
                assert!(y > FLOOR + CREST[4][0] + CLOTH_THICKNESS);
                assert!((0.012..0.14).contains(&z.abs()));
            }
        }
    }

    #[test]
    fn ceiling_grilles_stay_on_the_centre_panels_away_from_the_screens() {
        for kind in [Kind::Middle, Kind::End] {
            let bays = window_bays(kind);
            let m = empty();
            ceiling_grilles(&m, &bays);
            let g = m.take().body;
            assert_eq!(g.indices.len() / 3, 192);
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                assert!(x.abs() < 0.09 && (3.071..3.080).contains(&y));
                assert!(hung(kind).iter().all(|&d| (d - z).abs() > 1.));
                assert!(bays.windows(2).all(|p| (z - (p[0][1] + p[1][0]) / 2.).abs() > 0.1));
            }
        }
    }

    #[test]
    fn first_class_arms_keep_the_aisle_and_the_last_row_single() {
        for number in 2..=4 {
            let aisle = ROOMS[number].floors[1].x;
            seat_rows(number, |row| {
                let (m, old) = (empty(), empty());
                for &x in row.arms {
                    let stands = row.arms.iter().all(|other| other * x <= 0. || other.abs() >= x.abs());
                    first_arm(&m, [x, FLOOR, row.z], row.facing, WHITE, stands, row.places.len() == 3 && x == -0.71);
                    armrest(&old, [x, FLOOR, row.z], row.facing, WHITE, stands);
                }
                let arm = m.take().body;
                let mut gap = f64::INFINITY;
                for v in &arm.vertices {
                    let [x, y, z] = v.position.map(f64::from);
                    assert!(x < aisle[0] || x > aisle[1]);
                    assert!(x.abs() < 1.297 && y >= FLOOR - 1e-5 && (z - row.z).abs() < 0.26);
                    if y > FLOOR + 0.680 {
                        gap = gap.min((x + 0.71).abs());
                    }
                }
                if row.index == 11 {
                    assert!(gap > 0.015);
                } else {
                    assert!((gap - 0.002).abs() < 1e-5);
                }
                for &x in row.places {
                    chair(&m, [x, FLOOR, row.z], row.facing, WHITE, 0.52, number);
                }
                let delta = (arm.indices.len() + m.take().body.indices.len() - old.take().body.indices.len()) / 3;
                assert!(delta <= 140 * row.places.len());
            });
        }
    }

    #[test]
    fn wings_clear_the_cover_and_do_not_extend_to_converted_car_five() {
        for number in [2, 3, 4, 5, 6, 18] {
            let first = (2..=4).contains(&number);
            let wide = if first { 0.52 } else { 0.45 };
            for f in SIDES {
                let m = empty();
                chair(&m, [0.; 3], f, WHITE, wide, number);
                let g = m.take().body;
                let mut sides = [false; 2];
                for v in &g.vertices {
                    let [x, h, z] = v.position.map(f64::from);
                    assert!(x.abs() < wide * 0.47 && h < 1.18);
                    let front = f * z + 0.17 + (h - 0.40) * 0.27;
                    if h > 0.95 && front > 0.10 {
                        assert!(x.abs() > 0.245 * wide);
                        sides[usize::from(x > 0.)] = true;
                    }
                }
                assert_eq!(sides, [first; 2]);
                if !first {
                    assert!(g.indices.len() / 3 <= 60);
                }
            }
        }
    }

    #[test]
    fn door_pull_is_recessed_and_faces_the_saloon() {
        for d in SIDES {
            let m = empty();
            door(&m, 0., d);
            let g = m.take().body;
            assert!(g.indices.len() / 3 <= 80);
            for p in [[0.331, 2.273, 0.026], [0.393, 2.477, 0.026], [0.349, 2.309, 0.014]] {
                assert!(g.vertices.iter().any(|v| {
                    let [x, y, z] = v.position.map(f64::from);
                    (x - p[0]).abs() < 1e-5 && (y - p[1]).abs() < 1e-5 && (d * z - p[2]).abs() < 1e-5
                }));
            }
        }
    }

    #[test]
    fn folded_tables_keep_the_hinges_exposed_and_the_aisle_open() {
        for s in SIDES {
            let m = empty();
            table(&m, s, 0.);
            let g = m.take().body;
            for v in &g.vertices {
                let [x, _, z] = v.position.map(f64::from);
                assert!(s * x > 0.33 && x.abs() < WALL && z.abs() < 0.10);
            }
            for u in [-0.329, 0.329] {
                for d in SIDES {
                    assert!(g.vertices.iter().any(|v| {
                        let [x, y, z] = v.position.map(f64::from);
                        (x - s * 0.831 - u).abs() < 0.017 && y < FLOOR + 0.736 && d * z > 0.095
                    }));
                }
            }
        }
    }
}

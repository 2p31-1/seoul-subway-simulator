//! 110000호대 16호 객실. 2024년 교체한 24편성의 공개 시안에서 색과 가로 무늬의 비율을 어림했다.
//! 16호의 교체일과 개별 색 견본은 확인되지 않았다. 구형 실내 사진은 팔걸이와 선반의 형태를 참고했다.
//! 140000호대 사진에서 공통으로 보이는 천장과 창 위의 명암, 문 필름의 비율만 옮겼다.
//! https://sonicrailgarden.sakura.ne.jp/seat_korail-140000ktxsancheon.html
//! https://info.korail.com/info/selectBbsNttView.do?bbsNo=199&key=911&nttNo=22250
//! https://www.asiatime.co.kr/article/20240619500353
//! http://www.trainfrontview.net/ktx/he.kr_ktx2.htm
use super::*;

pub(super) const CLOTH: [f64; 2] = [rgb(0x99877c), rgb(0x133664)];
pub(super) const TRIM: [f64; 2] = [CLOTH[0], rgb(0x523e34)];

pub(super) fn wall(kind: Kind) -> f64 {
    if kind == Kind::First { rgb(0xa17a57) } else { rgb(0xd1d3d1) }
}

/// 좌우 벽과 등받이 등, 반대 방향에서도 바깥을 향하는 면.
fn panel(m: &CoachMesh, finish: Finish, c: f64, mut p: [V; 4], sign: f64) {
    if sign < 0. {
        p.reverse();
    }
    m.quad(finish, c, p[0], p[1], p[2], p[3], None, None, None);
}

/// 앞쪽이 아래로 말린 팔걸이. 폭은 공용 통로를 고정하는 52 mm 안에 둔다.
fn cushion(m: &CoachMesh, [x, y, z]: V, f: f64, s: f64, w: f64, first: bool, cloth: f64) {
    let at = |u: f64, h: f64, d: f64| [x + u, y + h, z + f * d];
    let stations: [[f64; 4]; 5] = [
        [-0.156, 0.570, 0.640, 0.78],
        [-0.104, 0.581, 0.655, 1.],
        [0.160, 0.589, 0.657, 1.],
        [0.236, 0.582, 0.649, 0.97],
        [0.271, 0.582, 0.611, 0.74],
    ];
    let sections = stations.map(|[d, b, t, k]| {
        let a = w * k;
        vec![
            at(-a, b, d),
            at(a, b, d),
            at(a, t - 0.011, d),
            at(a * 0.68, t, d),
            at(-a * 0.68, t, d),
            at(-a, t - 0.011, d),
            at(-a, b, d),
        ]
    });
    let resin = rgb(0xd6d5ce);
    skin(m, indoor(0.43), resin, &sections, |p| [x, y + 0.608, p[2]]);
    for (row, side) in [(&sections[0], -f), (&sections[4], f)] {
        for i in [1, 3] {
            panel(m, indoor(0.43), resin, [row[0], row[i], row[i + 1], row[i + 2]], side);
        }
    }
    let top = |[d, _, h, k]: [f64; 4]| SIDES.map(|side| at(side * w * 0.65 * k, h + 0.0018, d));
    for pair in stations[1..].windows(2) {
        let [a, b] = top(pair[0]);
        let [c, d] = top(pair[1]);
        panel(m, indoor(0.43), cloth, [a, c, d, b], f);
    }
    if first {
        // 구형 실내 사진의 좌석 쪽 조절판과 둥근 손잡이. 글자나 상표는 생략한다.
        let side = |d, h, t| at(-s * (w + t), h, d);
        panel(
            m,
            indoor(0.27),
            DARK,
            [
                side(-0.067, 0.601, 0.001),
                side(-0.067, 0.636, 0.001),
                side(0.106, 0.636, 0.001),
                side(0.106, 0.601, 0.001),
            ],
            -s * f,
        );
        let rim: [V; 8] = std::array::from_fn(|i| {
            let a = i as f64 * js::PI / 4.;
            side(0.076 + 0.013 * js::cos(a), 0.618 + 0.013 * js::sin(a), 0.003)
        });
        for i in [1, 3, 5] {
            panel(m, STEEL, SILVER, [rim[0], rim[i], rim[i + 1], rim[i + 2]], s * f);
        }
        panel(
            m,
            indoor(0.50),
            rgb(0xb65140),
            [
                side(-0.045, 0.612, 0.002),
                side(-0.045, 0.625, 0.002),
                side(-0.038, 0.625, 0.002),
                side(-0.038, 0.612, 0.002),
            ],
            -s * f,
        );
    }
}

/// 3호차 두 자리 사이는 둘로 나뉜 팔걸이, 일반실 두 자리 사이는 하나를 공유한다.
pub(super) fn arm(m: &CoachMesh, [x, y, z]: V, f: f64, s: f64, first: bool, look: &Look) {
    debug_assert!(!look.srt);
    let centre = if first { (x - 0.59).abs() < 1e-5 } else { (x.abs() - PAIR).abs() < 1e-5 };
    let cloth = look.cloth[!first as usize];
    if first && centre {
        for side in SIDES {
            cushion(m, [x + side * 0.022, y, z], f, -side, 0.019, true, cloth);
        }
    } else {
        cushion(m, [x, y, z], f, s, 0.025, first, cloth);
    }
    // 휘어진 받침은 팔걸이 안에서 시작해 좌판 아래 가로대와 만난다.
    let leg = |h: f64, lo: f64, hi: f64| {
        let mut rim = [
            [x - 0.012, y + h, z + f * lo],
            [x + 0.012, y + h, z + f * lo],
            [x + 0.012, y + h, z + f * hi],
            [x - 0.012, y + h, z + f * hi],
        ];
        if f < 0. {
            rim.reverse();
        }
        rim
    };
    let rings = [leg(0.602, -0.128, 0.002), leg(0.469, -0.113, 0.045), leg(0.318, -0.145, 0.076)];
    for p in rings.windows(2) {
        m.loft(indoor(0.41), rgb(0xc5c6c2), &p[0], &p[1], true);
    }
    if first && centre {
        panel(m, indoor(0.35), FRAME, rings[0], -1.);
    }
    let reach = if first { 0.121 } else { 0.097 };
    let side = if centre { reach } else { 0.015 };
    m.box_(
        indoor(0.38),
        rgb(0xbabbb7),
        [x + s * (side - reach) * 0.5, y + 0.31, z - f * 0.035],
        [side + reach, 0.044, 0.225],
    );
}

/// 등판 앞면의 좌표. u는 좌우 거리, h는 바닥에서의 높이, t는 기울어진 등판 중심부터의 돌출량이다.
type Face<'a> = &'a dyn Fn(f64, f64, f64) -> V;

fn wings(m: &CoachMesh, at: Face<'_>, first: bool, look: &Look) {
    let sections = if first {
        [
            [0.940, 0.175, 0.244, 0.062],
            [0.993, 0.182, 0.263, 0.143],
            [1.091, 0.181, 0.287, 0.171],
            [1.181, 0.179, 0.282, 0.152],
            [1.223, 0.172, 0.261, 0.036],
        ]
    } else {
        [
            [0.914, 0.138, 0.201, 0.051],
            [0.988, 0.137, 0.218, 0.097],
            [1.081, 0.137, 0.225, 0.110],
            [1.161, 0.132, 0.217, 0.096],
            [1.210, 0.119, 0.179, 0.033],
        ]
    };
    let woven = finish(0.85, 0., 0.43, look.weave[!first as usize]);
    for s in SIDES {
        let rows = sections.map(|[h, a, b, t]| {
            let p = |u: f64, d: f64| at(s * mix(a, b, u), h, d);
            vec![p(0., 0.012), p(0.18, t * 0.81), p(0.73, t), p(0.94, t * 0.82), p(1., 0.008)]
        });
        skin(m, woven, look.cloth[!first as usize], &rows, |p| {
            at(s * 0.165, p[1] - rows[0][0][1] + sections[0][0], 0.)
        });
    }
}

fn lumbar(m: &CoachMesh, at: Face<'_>, f: f64, first: bool, look: &Look) {
    let (w, t): (f64, f64) = if first { (0.153, 0.102) } else { (0.126, 0.087) };
    let sections = [
        [0.432, 0.048],
        [0.546, t],
        [0.702, t - 0.009],
        [0.853, 0.072],
        // 특실 윗단 모서리에서 기존 등판이 70.09 mm까지 올라온다.
        [0.901, if first { 0.070 } else { 0.067 }],
        [0.932, 0.039],
    ];
    let rows = sections.map(|[h, u]| vec![at(-w * 1.36, h, 0.026), at(-w, h, u), at(w, h, u), at(w * 1.36, h, 0.026)]);
    skin(
        m,
        finish(0.84, 0., 0.44, look.weave[!first as usize]),
        look.cloth[!first as usize],
        &rows,
        |p| at(0., p[1] - rows[0][0][1] + sections[0][0], 0.),
    );
    let (light, accent) = if first {
        (rgb(0xd3c6ae), rgb(0xc38a48))
    } else {
        (rgb(0x8eacbf), rgb(0x248887))
    };
    // 좌석 기울기를 따라 짧은 가로단이 엇갈린다. 접합선에 걸치지 않게 각 빗면에서 보간한다.
    let n = if first { 4 } else { 6 };
    for (i, pair) in sections[1..5].windows(2).enumerate() {
        let [[a, ta], [b, tb]] = [pair[0], pair[1]];
        for k in 0..n {
            let u = w * ((k as f64 + 0.5) * 2. / n as f64 - 1.);
            let hw = if first { 0.024 } else { 0.011 };
            let h = mix(a, b, if (k + i) % 2 == 0 { 0.27 } else { 0.68 });
            let p = |x, y| at(x, y, mix(ta, tb, (y - a) / (b - a)) + 0.0016);
            let c = if (k + 2 * i) % 3 == 0 { accent } else { light };
            panel(
                m,
                indoor(0.43),
                c,
                [p(u - hw, h - 0.006), p(u + hw, h - 0.006), p(u + hw, h + 0.006), p(u - hw, h + 0.006)],
                f,
            );
        }
    }
}

pub(super) fn chair(m: &CoachMesh, [x, y, z]: V, f: f64, first: bool, look: &Look) {
    debug_assert!(!look.srt);
    let at = |u: f64, h: f64, t: f64| [x + u, y + h, z + f * (t - 0.165 - (h - 0.42) * 0.31)];
    wings(m, &at, first, look);
    lumbar(m, &at, f, first, look);
    // 좌판 앞쪽 단면의 v=0.92인 중앙 띠. 0.20~0.29 m 사이의 경사를 그대로 따른다.
    let seat = |u: f64, d: f64| [x + u, y + mix(0.45936, 0.4486, (d - 0.20) / 0.09) + 0.0016, z + f * d];
    let hw = if first { 0.023 } else { 0.012 };
    for u in [-0.073, 0., 0.073] {
        let d = if u == 0. { 0.253 } else { 0.218 };
        let c = if first { rgb(0xc38a48) } else { rgb(0x248887) };
        panel(
            m,
            indoor(0.43),
            c,
            [seat(u - hw, d), seat(u - hw, d + 0.014), seat(u + hw, d + 0.014), seat(u + hw, d)],
            f,
        );
    }
    // 접힌 상의 아래 단과 걸쇠. 뒷자리에서 보이도록 등판의 기울기를 따라 눕힌다.
    let w: f64 = if first { 0.174 } else { 0.139 };
    for (a, b, h, t, c) in [(-w, w, 0.610, 0.081, 0xa0a4a3), (-0.017, 0.017, 0.888, 0.094, 0x424648)] {
        panel(
            m,
            indoor(0.36),
            rgb(c),
            [at(a, h - 0.004, -t), at(b, h - 0.004, -t), at(b, h + 0.004, -t), at(a, h + 0.004, -t)],
            -f,
        );
    }
}

/// SRG-02·39. 선반은 벽에서 통로 쪽으로 높아진다. 받침과 독서등함은
/// 같은 기울기에 맞춰 유리 바로 밑에서 끝난다. 높이 차 30 mm는 사진 추정.
fn glass_y(x: f64) -> f64 {
    mix(2.985, 2.955, (x - 0.88) / (WALL - 0.88))
}

/// 양쪽 유리 받침과 그 뒤의 독서등함 범위. 마지막 받침 뒤에는 등이 없다.
fn rack_frames([a, b]: UV) -> impl Iterator<Item = (f64, Option<UV>)> {
    let pitch = LOOK.pitch[0];
    let n = ((b - a - 0.30) / (2. * pitch)) as usize;
    (0..=n).map(move |k| {
        let z = a + 0.14 + 2. * pitch * k as f64;
        let centre = z + pitch;
        (z, (k < n).then_some([centre - 0.81, centre + 0.81]))
    })
}

pub(super) const LINTEL: f64 = 2.575;

/// SRG-39. 창 위에서 독서등함 밑면으로 갈수록 그늘이 깊어지고 상자 사이에서는 다시 밝아진다.
pub(super) fn header(m: &CoachMesh, zs: UV, wall: f64, decor: Decor) {
    let base = decor.material(Skin::Wall, indoor(0.50));
    let mut last = (zs[0], 0.80);
    let mut span = |z: f64, light: f64| {
        let (a, p) = last;
        for s in SIDES {
            let at = side_at(s * WALL);
            let (a, b, p, q) = if s > 0. { (a, z, p, light) } else { (z, a, light, p) };
            let (l, r) = (0.75 + 0.3 * p, 0.75 + 0.3 * q);
            let mut f = base;
            f.v[0] -= 0.016;
            m.sheet(f, wall, &at, a, LINTEL, b, 2.66, Some(&[1.11, 1.11, r, l]));
            m.sheet(base, wall, &at, a, 2.66, b, 2.75, Some(&[l, r, q, p]));
            f.v[0] = base.v[0] + 0.06;
            m.sheet(f, wall, &at, a, 2.75, b, 2.98, Some(&[p, q, 0.65, 0.65]));
        }
        last = (z, light);
    };
    for (z, case) in rack_frames(zs) {
        span(z, 0.99);
        if let Some([a, b]) = case {
            span(a + 0.10, 0.67);
            span(b - 0.10, 0.67);
        }
    }
    span(zs[1], 0.80);
}

pub(super) fn glass_rack(m: &CoachMesh, zs: UV, wall: f64, decor: Decor) {
    let glass = finish(0.12, 0.05, 0.62, 1.);
    let green = rgb(0xb3cebf);
    let glass_at = |x| [x, glass_y(x)];
    fade(m, glass, green, glass_at(WALL), glass_at(1.16), [0.57, 0.90], zs);
    fade(m, glass, green, glass_at(1.16), glass_at(0.93), [0.90, 1.16], zs);
    fade(m, glass, green, glass_at(0.93), glass_at(0.88), [1.16, 0.62], zs);
    let metal = decor.material(Skin::Trim, indoor(0.50));
    chain(m, metal, rgb(0xc7cbc8), &[[0.88, 2.965], [0.845, 2.975], [0.845, 3.005], [0.88, 3.01], [0.88, 2.965]], zs);
    let rail = decor.material(Skin::Shelf, indoor(0.40));
    let case = decor.material(Skin::Shelf, indoor(0.46));
    let pitch = LOOK.pitch[0];
    let rib = [[WALL, glass_y(WALL) - 0.018], [0.88, glass_y(0.88) - 0.018], glass_at(0.88), glass_at(WALL)];
    let profile = [[WALL, 2.750], [1.212, 2.750], [1.198, 2.765], glass_at(1.185), glass_at(WALL)];
    let caps = |f, c, section: &[UV], span: UV| {
        for s in SIDES {
            for z in span {
                m.fill(f, c, &|x, y| [s * x, y, z], section);
            }
        }
    };
    for (z, span) in rack_frames(zs) {
        let joint = [z - 0.009, z + 0.009];
        strip(m, rail, GREY, rib[0], rib[1], joint);
        caps(rail, GREY, &rib, joint);
        let Some(span) = span else { break };
        let centre = z + pitch;
        let pale = tint(wall, 0.97);
        strip(m, case, tint(wall, 0.78), profile[0], profile[1], span);
        strip(m, metal, pale, profile[1], profile[2], span);
        fade(m, case, pale, profile[2], profile[3], [1.05, 0.73], span);
        caps(case, pale, &profile, span);
        for s in SIDES {
            for d in SIDES {
                let x = s * 1.254;
                let row = centre + d * pitch * 0.5;
                m.box_(indoor(0.22), rgb(0x63676a), [x, 2.745, row], [0.075, 0.012, 0.26]);
                for e in SIDES {
                    m.box_(indoor(1.7), rgb(0xfff0cf), [x, 2.737, row + e * 0.07], [0.034, 0.006, 0.034]);
                }
            }
        }
    }
}

/// SRG-02·39. 광원 옆의 밝은 절곡판과 무광 중앙판. 판 너비와 이음 간격은 기존 모형을
/// 따르고, 이음은 겹쳐 그리던 검은 상자 대신 같은 표면 안의 폭 6 mm 줄눈으로 추정한다.
pub(super) fn ceiling(m: &CoachMesh, [a, b]: UV, decor: Decor) {
    // 단면의 가로 위치, 높이, 선형색 밝기. 0.66~0.84 m는 별도의 연속등 자리다.
    let outer = [[0.92, 3.26, 0.78], [0.84, 3.258, 1.16]];
    let lip = [[0.66, 3.274, 1.19], [0.44, 3.275, 0.99], [0.42, 3.225, 0.82]];
    let centre = [[0.42, 3.225, 0.82], [0.386, 3.225, 0.73], [0.21, 3.225, 0.56], [0., 3.225, 0.49]];
    let metal = decor.material(Skin::Ceiling, indoor(1.06));
    let screens = screen_centres([a, b]);
    // 화면을 매단 밝은 덮개 근처에만 보이는 반사. 가운데로 갈수록 도드라진다.
    let bounce = |z: f64| {
        let d = (z - screens[0]).abs().min((z - screens[1]).abs());
        (1. - d / 0.48).max(0.)
    };
    let span = |from, to, seam: bool| {
        for (section, rough) in [(&outer[..], -0.05), (&lip[..], -0.10), (&centre[..], 0.09)] {
            let mut f = metal;
            f.v[0] += if seam { 0.17 } else { rough };
            let color = if seam { rgb(0xb9bdbc) } else { rgb(0xe3e5e4) };
            for pair in section.windows(2) {
                let [[x, y, p], [u, v, q]] = [pair[0], pair[1]];
                for s in SIDES {
                    let (l, r) = if s > 0. { (from, to) } else { (to, from) };
                    let k = |x: f64, z| 1. + (0.42 - x).max(0.) * bounce(z);
                    let w = [p * k(x, l), p * k(x, r), q * k(u, r), q * k(u, l)];
                    m.quad(f, color, [s * x, y, l], [s * x, y, r], [s * u, v, r], [s * u, v, l], None, None, Some(&w));
                }
            }
        }
    };
    let mut start = a;
    let mut joint = a + 1.78;
    loop {
        let end = if joint + 0.003 < b { joint - 0.003 } else { b };
        for z in screens {
            for cut in [z - 0.48, z, z + 0.48] {
                if start < cut && cut < end {
                    span(start, cut, false);
                    start = cut;
                }
            }
        }
        span(start, end, false);
        if end == b {
            break;
        }
        start = joint + 0.003;
        span(end, start, true);
        joint += 1.78;
    }
}

/// SRG-49·54. 유리문 아래 약 7할은 위쪽에 빛이 퍼지고 바닥 쪽이 어두운 필름.
/// 기존 창의 폭 700 mm와 모서리 반경 30 mm를 따르며 위쪽 유리는 비워 둔다.
pub(super) fn film(m: &CoachMesh, at: Surface<'_>) {
    let frost = finish(0.54, 0., 0.48, 1.);
    let section = [
        [1.20, 0.32, 0.28],
        [1.209, 0.341, 0.30],
        [1.23, 0.35, 0.31],
        [1.90, 0.35, 0.35],
        [2.22, 0.35, 0.52],
        [2.43, 0.35, 0.95],
        [2.451, 0.341, 0.97],
        [2.46, 0.32, 0.98],
    ];
    for pair in section.windows(2) {
        let [[a, x, p], [b, y, q]] = [pair[0], pair[1]];
        m.quad(frost, rgb(0xa8b0b0), at(-x, a), at(x, a), at(y, b), at(-y, b), None, None, Some(&[p, p, q, q]));
    }
}

pub(super) fn room(m: &CoachMesh, kind: Kind) {
    let zs = kind.saloon();
    let [a, b] = zs;
    let trim = wall(kind);
    // 초록 선반의 얇은 유리 단면, 앞턱의 밝은 테와 양쪽 천장 등 옆의 금속선.
    strip(m, finish(0.16, 0.03, 0.69, 1.), rgb(0xbbdace), [0.931, 2.980], [0.882, 2.983], zs);
    strip(m, indoor(0.58), rgb(0xdee1dd), [0.843, 2.979], [0.843, 2.989], zs);
    strip(m, indoor(0.43), rgb(0xb4b7b5), [0.851, 3.256], [0.839, 3.255], zs);
    strip(m, indoor(0.38), rgb(0x909797), [0.435, 3.255], [0.424, 3.226], zs);
    for s in SIDES {
        // 창 사이 벽판은 창 유리와 비상표지를 가리지 않는다.
        for pair in kind.bays().windows(2) {
            let z = (pair[0][1] + pair[1][0]) * 0.5;
            let face = side_at(s * (WALL - 0.002));
            m.sheet(indoor(0.43), tint(trim, 0.73), &face, z - 0.004, 1.685, z + 0.004, 2.716, None);
            for u in [-0.067, 0.067] {
                m.sheet(indoor(0.51), SILVER, &face, z + u - 0.012, 2.431, z + u + 0.012, 2.522, None);
            }
        }
        for (z, d) in [(a, 1.), (b, -1.)] {
            let edge = flat_at(z + d * 0.015);
            m.sheet(indoor(0.48), SILVER, &edge, s * 0.354, 1.202, s * 0.373, 2.930, None);
            let sheen = |u: f64, h| edge(s * u, h);
            panel(
                m,
                indoor(0.47),
                rgb(0x747e7f),
                [sheen(0.114, 2.552), sheen(0.128, 2.552), sheen(0.234, 2.904), sheen(0.213, 2.904)],
                s * d,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ceiling_and_header_close_around_the_lights_and_windows() {
        for kind in [Kind::First, Kind::Middle, Kind::End] {
            let m = mesh();
            let [a, b] = kind.saloon();
            let decor = Decor::Sancheon(kind == Kind::First);
            for roof in [true, false] {
                if roof {
                    ceiling(&m, [a, b], decor);
                } else {
                    header(&m, [a, b], wall(kind), decor);
                }
                let g = m.take().body;
                let mut area = 0.;
                for tri in g.indices.chunks_exact(3) {
                    let [[x, y, z], [u, v, w], [p, q, r]] =
                        [0_usize, 1, 2].map(|i| g.vertices[tri[i] as usize].position.map(f64::from));
                    let cross = if roof {
                        (u - x) * (r - z) - (p - x) * (w - z)
                    } else {
                        x.signum() * ((w - z) * (q - y) - (r - z) * (v - y))
                    };
                    assert!(cross > 0.);
                    area += cross / 2.;
                }
                let width = if roof { 0.92 - (0.84 - 0.66) } else { 2.98 - LINTEL };
                assert!((area - 2. * width * (b - a)).abs() < 1e-5);
                let sample = |x: f64, y: f64, z: f64| {
                    g.vertices
                        .iter()
                        .find(|v| {
                            let [u, v, w] = v.position.map(f64::from);
                            (x - u).abs() < 1e-5 && (y - v).abs() < 1e-5 && (z - w).abs() < 1e-5
                        })
                        .unwrap()
                };
                if roof {
                    let middle = sample(0., 3.225, a);
                    let edge = sample(0.66, 3.274, a);
                    let reflected = sample(0., 3.225, screen_centres([a, b])[0]);
                    assert!(middle.finish[0] > edge.finish[0]);
                    assert!(middle.color[1] < reflected.color[1] && reflected.color[1] < edge.color[1]);
                } else {
                    let (z, case) = rack_frames([a, b]).next().unwrap();
                    let shaded = sample(WALL, 2.75, case.unwrap()[0] + 0.10);
                    assert!(shaded.color[1] < sample(WALL, 2.75, z).color[1]);
                }
                for v in &g.vertices {
                    let [x, y, z] = v.position.map(f64::from);
                    assert!(z >= a - 1e-5 && z <= b + 1e-5 && v.finish[3] == 1);
                    if roof {
                        assert!(x.abs() <= 0.66001 || x.abs() >= 0.83999);
                        assert!(y > guide::hung(false) + 0.160);
                    } else {
                        assert!((x.abs() - WALL).abs() < 1e-5 && y > 2.56);
                    }
                }
            }
        }
    }

    #[test]
    fn frost_stays_below_the_clear_pane_and_darkens_towards_the_floor() {
        let m = mesh();
        film(&m, &flat_at(0.013));
        let g = m.take().body;
        assert!(g.vertices.iter().all(|v| {
            let [x, y, _] = v.position;
            x.abs() <= 0.35 && (1.20..=2.46).contains(&y) && v.finish[3] == 1
        }));
        let low = g.vertices.iter().find(|v| v.position[1] == 1.20).unwrap();
        let high = g.vertices.iter().find(|v| v.position[1] == 2.46).unwrap();
        assert!(low.color[1] < high.color[1] / 2);
    }

    #[test]
    fn reading_cases_and_ribs_touch_the_sloped_glass() {
        for kind in [Kind::First, Kind::Middle, Kind::End] {
            let m = mesh();
            let [a, b] = kind.saloon();
            glass_rack(&m, [a, b], wall(kind), Decor::Sancheon(kind == Kind::First));
            let g = m.take().body;
            let mut joints = [0; 2];
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                assert!(x.abs() <= WALL + 1e-5 && z >= a - 1e-5 && z <= b + 1e-5);
                if x.abs() > 0.881 {
                    let gap = glass_y(x.abs()) - y;
                    assert!(gap > -1e-5 && y > 2.73);
                    if (x.abs() - 1.185).abs() < 1e-5 {
                        assert!(gap.abs() < 1e-5);
                        joints[usize::from(x > 0.)] += 1;
                    }
                }
            }
            assert!(joints.into_iter().all(|n| n >= 14));
        }
    }

    #[test]
    fn reupholstered_rows_keep_the_pair_spacing_and_aisle() {
        for (xs, first) in [(&STANDARD[..], false), (&ACCESSIBLE[..], false), (&FIRST[..], true)] {
            let m = mesh();
            let mut arms = 0;
            for &x in xs {
                let single = xs.len() == 3 && x < 0.;
                for s in SIDES {
                    if !single && x.abs() > 0.85 && s * x < 0. {
                        continue;
                    }
                    arm(&m, [armrest(x, s, first, single), FLOOR, 0.], -1., s, first, &LOOK);
                    arms += 1;
                }
                chair(&m, [x, FLOOR, 0.], -1., first, &LOOK);
            }
            let g = m.take().body;
            let [a, b] = aisle(first);
            let mut clearance = f64::INFINITY;
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                let local = if first { -x } else { x };
                assert!(local.abs() < WALL && (local < a || local > b));
                assert!(z.abs() < 0.52 && y > FLOOR);
                if first && y > FLOOR + 0.640 && y < FLOOR + 0.680 {
                    clearance = clearance.min((x - 0.59).abs());
                }
            }
            if first {
                assert!((clearance - 0.003).abs() < 1e-5);
            }
            // 공용 의자에서 산천만 생략한 팔걸이 하나는 사출물 두 개와 삼각면 셋이다.
            assert!(g.indices.len() / 3 <= arms * 187 + 40);
        }
    }

    #[test]
    fn renewal_colours_and_wings_are_distinct_in_both_directions() {
        assert_eq!(LOOK.number, "16");
        assert_eq!(LOOK.pitch, [0.98, 1.12]);
        assert_eq!(LOOK.cloth, CLOTH);
        assert_eq!(LOOK.trim, TRIM);
        assert_ne!(CLOTH[0], CLOTH[1]);
        assert_ne!(wall(Kind::First), wall(Kind::Middle));
        for first in [false, true] {
            for f in SIDES {
                let m = mesh();
                chair(&m, [0.; 3], f, first, &LOOK);
                let g = m.take().body;
                let mut max = [0_f64; 2];
                let mut top_bars = 0;
                for v in &g.vertices {
                    let [x, h, z] = v.position.map(f64::from);
                    let t = f * z + 0.165 + (h - 0.42) * 0.31;
                    if h > 0.94 {
                        let k = usize::from(x > 0.);
                        max[k] = max[k].max(t);
                        assert!(x.abs() > if first { 0.1275 } else { 0.1075 });
                    }
                    if (0.854..0.900).contains(&h) && t > 0. {
                        // 특실은 x=±138.75 mm의 가장자리까지 기존 등판보다 1.4 mm 이상 앞이다.
                        assert!(t > if first { 0.0715 } else { 0.068 });
                        top_bars += 1;
                    }
                }
                assert_eq!(top_bars, if first { 16 } else { 24 });
                for depth in max {
                    let expected = if first { 0.171 } else { 0.110 };
                    assert!((depth - expected).abs() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn shelf_trim_is_inside_the_room_and_clear_of_windows() {
        for kind in [Kind::First, Kind::Middle, Kind::End] {
            let m = mesh();
            room(&m, kind);
            let g = m.take().body;
            let [a, b] = kind.saloon();
            assert!(!g.indices.is_empty() && g.indices.len() / 3 <= 200);
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                assert!(x.abs() < WALL && z >= a - 1e-5 && z <= b + 1e-5);
                if x.abs() > 1.3 && y < 2.56 {
                    assert!(kind.bays().iter().all(|[from, to]| z < *from || z > *to));
                }
            }
        }
    }
}

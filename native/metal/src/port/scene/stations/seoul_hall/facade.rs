//! 서울역 지상 역사 외피. 시가지 사진 53182·20066의 개방형 주차층과 돌출 계단실,
//! 21482의 동광장 유리 세 면, 24015·27370의 주출입구, 23221·21177의 남면.
//! 주 경간 수와 높이·후퇴량은 사진 비례를 기존 덮개와 선로 한계에 맞춘 근삿값이다.
//! 남쪽은 대합실 끝에서 닫고, 그 뒤의 세 갈래 승강장 지붕 아래는 비워 둔다.
use super::*;

const CORE: [f64; 2] = [-670., -610.];
const PORTAL: [f64; 2] = [1316., 1328.];
const RECESS: f64 = 1.;
const HEAD: f64 = DECK + 2.5;
const AWNING: f64 = DECK + 4.;
const ASH: u32 = 0xcad0cf;
const SASH: u32 = 0x405157;

/// 위에서 보아 북면 서쪽에서 시계방향으로 도는 경간. u는 경간의 비율, d는 바깥쪽 m.
#[derive(Clone, Copy)]
struct Bay {
    a: [f64; 2],
    b: [f64; 2],
    out: [f64; 2],
}

impl Bay {
    fn new(a: [f64; 2], b: [f64; 2]) -> Self {
        let (x, z) = (b[0] - a[0], b[1] - a[1]);
        let w = x.hypot(z);
        Self {
            a,
            b,
            out: [z / w, -x / w],
        }
    }

    fn at(self, u: f64, h: f64, d: f64) -> [f64; 3] {
        let [x, z] = self.a;
        [
            x + (self.b[0] - x) * u + self.out[0] * d,
            h,
            z + (self.b[1] - z) * u + self.out[1] * d,
        ]
    }

    fn face(self, s: &Site<'_>, mat: Mat, [lo, hi]: [f64; 2], d: f64, color: u32) {
        let p = |u, y| self.at(u, y, d);
        let [a, b, c, e] = [p(0., lo), p(0., hi), p(1., hi), p(1., lo)];
        s.quad(mat, [a, b, c, e], color);
        // 승강장에서 올라와 보는 면에도 같은 유리와 패널을 쓴다.
        s.quad(mat, [e, c, b, a], color);
    }

    fn rail(self, s: &Site<'_>, h: f64, d: f64, width: f64, height: f64, color: u32) {
        s.bar(
            Mat::PAINT,
            self.at(0., h, d),
            self.at(1., h, d),
            width,
            height,
            color,
        );
    }

    fn post(self, s: &Site<'_>, u: f64, [lo, hi]: [f64; 2], d: f64, width: f64, color: u32) {
        s.block(
            Mat::PAINT,
            self.at(u, (lo + hi) / 2., d),
            [width, hi - lo, width],
            color,
        );
    }

    fn span(self, a: f64, b: f64) -> Self {
        let p = |u| {
            let [x, _, z] = self.at(u, 0., 0.);
            [x, z]
        };
        Self::new(p(a), p(b))
    }

    fn parts(self, n: u32, mut emit: impl FnMut(Self)) {
        let u = |i| f64::from(i) / f64::from(n);
        for i in 0..n {
            emit(self.span(u(i), u(i + 1)));
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Front {
    Parking,
    Tower,
    Wing,
    Round,
    Green,
    Door,
    Clear,
    West,
    South,
}

/// 각 접점을 한 번 정하고 장변을 작은 경간으로 끊는다. 북서측 1m 단차도 닫힌다.
fn perimeter([[a, b, w, e], [_, c, l, r], _]: [[f64; 4]; 3], mut emit: impl FnMut(Front, Bay)) {
    use Front::*;
    let mut start = [w, a];
    let mut run = |end, n, kind| {
        Bay::new(start, end).parts(n, |bay| emit(kind, bay));
        start = end;
    };
    // 안으로 2m 들어간 주차층이 모서리에서 포개지지 않도록 끝기둥을 먼저 둔다.
    run([w + 2.2, a], 1, Tower);
    for (x, n) in CORE.into_iter().zip([4, 6]) {
        run([x - 5., a], n, Parking);
        run([x - 5., a - 3.], 1, Tower);
        run([x + 5., a - 3.], 1, Tower);
        run([x + 5., a], 1, Tower);
    }
    run([e - 2.2, a], 2, Parking);
    run([e, a], 1, Tower);
    run([e, a + 63.], 9, Parking);
    run([e, b], 10, Wing);
    run([r - 0.45, b], 6, Wing);
    // 동광장 사진 21482에서 북→남으로 둥근 부분 23%, 직선 39%, 투명홀 38%.
    // 첫 78m만 아래층까지 내려간다. 더 남쪽으로는 급행 선로가 들어온다.
    for i in 1..=8 {
        let t = f64::from(i) / 8.;
        run([r - 0.45 + 0.67 * 4. * t * (1. - t), b + 24. * t], 1, Round);
    }
    run([r, b + 30.], 1, Green);
    run([r, b + 60.], 5, Green);
    run([r, PORTAL[0]], 1, Clear);
    run([r, PORTAL[1]], 2, Door);
    run([r, c - 0.45], 3, Clear);
    // 지붕 아래 남면은 주기둥 13경간. 양끝을 안쪽으로 당기고 데크 끝선은 그대로 둔다.
    for i in 1..=13 {
        let t = f64::from(i) / 13.;
        // 2층 두 연결통로에 걸리는 주기둥은 통로 바깥 50cm로 옮긴다.
        let x = match i {
            6 => LINKS[1][1] + 0.5,
            11 => LINKS[0][0] - 0.5,
            _ => r + (l - r) * t,
        };
        let t = (x - r) / (l - r);
        run([x, c - 0.45 * (2. * t - 1.).powi(2)], 1, South);
    }
    run([l, b + 60.], 5, West);
    run([l, b + 10.], 9, West);
    run([l, b], 1, Wing);
    run([w, b], 1, Tower);
    run([w, a + 63.], 10, Wing);
    run([w, a], 9, Parking);
}

/// 외벽에서 들어간 두 면과 천장. 출입문 아래는 원래 대합실 바닥을 노출한다.
fn recess(s: &Site<'_>, bay: Bay, [lo, hi]: [f64; 2], depth: f64, floor: bool) {
    let p = |u, y, d| bay.at(u, y, d);
    let a = p(0., lo, 0.);
    let b = p(1., lo, 0.);
    let c = p(1., hi, 0.);
    let d = p(0., hi, 0.);
    let e = p(0., lo, -depth);
    let f = p(1., lo, -depth);
    let g = p(1., hi, -depth);
    let h = p(0., hi, -depth);
    let side = if floor { 0x52585a } else { 0xadb4b2 };
    s.quad(Mat::BASE, [a, d, h, e], side);
    s.quad(Mat::BASE, [b, f, g, c], side);
    s.quad(Mat::BASE, [d, c, g, h], side);
    if floor {
        s.quad(Mat::CEMENT, [a, e, f, b], 0x666a6b);
    }
}

// 계단실의 두 가느다란 수평창과 그 사이로 이어지는 두 층의 열린 틈.
fn garage(s: &Site<'_>, bay: Bay, tower: bool) {
    let z = s.sides[0][0];
    if tower && bay.a[1] == z - 3. && bay.b[1] == bay.a[1] {
        let [a, b] = [bay.a[0], bay.b[0]];
        s.quad(
            Mat::CEMENT,
            [
                [a, SOFFIT, z - 3.],
                [b, SOFFIT, z - 3.],
                [b, SOFFIT, z],
                [a, SOFFIT, z],
            ],
            0x888e90,
        );
    }
    let slots = if tower {
        [[10.45, 11.3], [15.65, 16.5]]
    } else {
        [[9.7, 12.9], [14.85, 18.05]]
    };
    let mut prev = SOFFIT;
    for [lo, hi] in slots {
        bay.face(s, Mat::BASE, [prev, lo], 0., ASH);
        if tower {
            bay.face(s, Mat::PAINT, [lo, hi], 0., 0x344049);
        } else {
            // 모서리의 계단실 면과 후퇴부 측판이 같은 평면에 놓이지 않게 한다.
            let inset = 0.045 / (bay.b[0] - bay.a[0]).hypot(bay.b[1] - bay.a[1]);
            let shade = bay.span(inset, 1. - inset);
            recess(s, shade, [lo, hi], 2., true);
            shade.face(s, Mat::BASE, [lo, hi], -2., 0x202629);
            bay.post(s, 0.5, [lo, hi], -1.4, 0.31, 0x787e7e);
            bay.rail(s, lo + 0.9, -0.16, 0.075, 0.085, 0x909696);
        }
        bay.rail(s, lo - 0.11, 0.04, 0.11, 0.16, 0xb0b8b9);
        prev = hi;
    }
    bay.face(s, Mat::BASE, [prev, ROOF], 0., ASH);
    bay.post(
        s,
        0.,
        [SOFFIT, ROOF],
        0.,
        if tower { 0.12 } else { 0.29 },
        0xb3bcbc,
    );
    s.detail(bay.at(0.5, 13., 0.), |s| {
        for [lo, hi] in slots {
            if tower {
                for u in [0.25, 0.5, 0.75] {
                    bay.post(s, u, [lo, hi], 0.015, 0.045, 0x515f66);
                }
            } else {
                for u in [0.18, 0.5, 0.82] {
                    bay.post(s, u, [lo, lo + 0.9], -0.16, 0.06, 0x898f90);
                }
                bay.rail(s, lo + 0.48, -0.16, 0.045, 0.05, 0x898f90);
            }
        }
    });
}

/// 북관과 광장 쪽 짙은 청록 유리. 밝은 상부 판 아래 수평 창 다섯 단.
fn green(s: &Site<'_>, bay: Bay, kind: Front) {
    let wing = kind == Front::Wing;
    let top = if wing { 16.2 } else { 17.5 };
    let stride = (top - DECK) / 5.;
    let tint = if wing { 0x325059 } else { 0x205a60 };
    bay.face(s, Mat::PAINT, [DECK, top], -0.15, tint);
    bay.face(s, Mat::GLASS, [DECK, top], 0., 0x99cfd1);
    bay.face(s, Mat::BASE, [top, ROOF], 0., ASH);
    for j in 0..=5 {
        bay.rail(s, DECK + stride * f64::from(j), 0.025, 0.08, 0.10, 0x839d9e);
    }
    let n = if kind == Front::Round {
        2
    } else if wing {
        5
    } else {
        4
    };
    for j in 0..n {
        let u = f64::from(j) / f64::from(n);
        bay.post(s, u, [DECK, top], 0., 0.082, 0x375958);
    }
    bay.rail(s, top + 0.18, 0.02, 0.19, 0.24, 0xe1e2df);
    s.detail(bay.at(0.5, 15., 0.), |s| {
        for u in [0., 0.5] {
            bay.post(s, u, [top + 0.31, ROOF], 0.01, 0.038, 0x929b9e);
        }
        bay.rail(s, (top + ROOF) / 2., 0.015, 0.04, 0.036, 0x929b9e);
    });
}

/// 동광장 계단 위 쌍출입구 두 칸. 좌우로 열린 잎은 옆 유리 뒤에 겹치며
/// 문 중앙 절반에는 유리도 문지방도 깔지 않는다.
fn entrance(s: &Site<'_>, bay: Bay) {
    recess(s, bay, [DECK, AWNING], RECESS, false);
    let color = if bay.a[1] == PORTAL[0] {
        0x236497
    } else {
        0xffca41
    };
    bay.face(s, Mat::PAINT, [HEAD, AWNING], -RECESS, 0xbec5c6);
    bay.rail(s, HEAD + 0.215, -RECESS + 0.055, 0.14, 0.41, color);
    for u in [0., 0.75] {
        let fixed = bay.span(u, u + 0.25);
        fixed.face(s, Mat::GLASS, [DECK, HEAD], -RECESS, 0x99bfce);
        for t in [0., 1.] {
            if t != 1. || fixed.b[1] != (PORTAL[0] + PORTAL[1]) * 0.5 {
                fixed.post(s, t, [DECK, HEAD], -RECESS, 0.115, ASH);
            }
        }
        s.detail(bay.at(u, HEAD, 0.), |s| {
            fixed.face(s, Mat::GLASS, [DECK, HEAD], -RECESS - 0.105, 0xc2dedf);
            fixed.rail(s, DECK + 1.08, -RECESS + 0.02, 0.07, 0.095, 0xdee2e1);
            fixed.rail(s, DECK + 0.1, -RECESS, 0.1, 0.18, SASH);
            fixed.post(s, 0.5, [DECK, HEAD], -RECESS - 0.105, 0.065, SASH);
        });
    }
    // 얇은 유리 차양의 바깥 도리와 벽에서 뻗은 사선 버팀대.
    let p = |u, d| bay.at(u, AWNING, d);
    let [a, b, c, d] = [p(0., 0.), p(1., 0.), p(1., 2.65), p(0., 2.65)];
    s.quad(Mat::GLASS, [a, b, c, d], 0xb9ceca);
    s.quad(Mat::GLASS, [d, c, b, a], 0xb9ceca);
    bay.rail(s, AWNING, 2.65, 0.17, 0.22, ASH);
    for u in [0.03, 0.97] {
        s.bar(
            Mat::PAINT,
            bay.at(u, DECK + 0.2, 0.),
            p(u, 2.3),
            0.17,
            0.20,
            ASH,
        );
        s.bar(Mat::PAINT, p(u, 0.), p(u, 2.7), 0.19, 0.16, ASH);
    }
    s.detail(bay.at(0.5, AWNING, 0.), |s| {
        for u in [0.25, 0.5, 0.75] {
            s.bar(Mat::STEEL, p(u, 0.), p(u, 2.65), 0.085, 0.13, 0x829192);
        }
        for u in [0.25, 0.75] {
            s.block(
                Mat::LAMP,
                bay.at(u, AWNING - 0.085, 1.85),
                [0.26, 0.05, 0.19],
                0xffedc2,
            );
        }
    });
}

// 2층 안내도의 두 승강장 통로에 맞춘 개구. 유리와 창살 모두 아래쪽을 잘라낸다.
const LINK_HEAD: f64 = DECK + 2.9;

fn passage(bay: Bay) -> Option<[f64; 2]> {
    LINKS.into_iter().find_map(|[west, east]| {
        let [x, y] = [east - 0.6, west + 0.6];
        let (left, right) = (bay.a[0], bay.b[0]);
        (left > x && right < y).then(|| [(x - left) / (right - left), (y - left) / (right - left)])
    })
}

/// 동쪽 주 경간은 4열, 두 배 폭의 남쪽은 8열. 포털 위에는 다섯 단이 남는다.
fn clear(s: &Site<'_>, bay: Bay, kind: Front) {
    let south = kind == Front::South;
    let gap = if south { passage(bay) } else { None };
    let tint = if south { 0x5faaa9 } else { 0x8fb8c5 };
    let bottom = if kind == Front::Door {
        entrance(s, bay);
        AWNING
    } else if let Some([u, v]) = gap {
        for side in [bay.span(0., u), bay.span(v, 1.)] {
            side.face(s, Mat::GLASS, [DECK, LINK_HEAD], 0., tint);
        }
        let offset = 0.07 / (bay.a[0] - bay.b[0]);
        for r in [u - offset, v + offset] {
            bay.post(s, r, [DECK, LINK_HEAD], 0., 0.14, ASH);
        }
        bay.span(u, v)
            .rail(s, LINK_HEAD + 0.08, 0., 0.23, 0.16, SASH);
        LINK_HEAD
    } else {
        DECK
    };
    bay.face(s, Mat::GLASS, [bottom, ROOF], 0., tint);
    bay.post(s, 0., [DECK, ROOF], -0.12, 0.34, 0xd5deda);
    // 매 경간의 안쪽 주기둥과 후퇴한 보를 유리 너머로 보이게 한다.
    bay.rail(s, ROOF - 0.36, -0.18, 0.34, 0.44, 0x829596);
    let cols = if south { 8 } else { 4 };
    for i in 1..cols {
        let u = f64::from(i) / f64::from(cols);
        let low = if gap.is_some_and(|[a, b]| u <= a || u >= b) {
            DECK
        } else {
            bottom
        };
        bay.post(s, u, [low, ROOF], 0.055, 0.095, SASH);
    }
    for row in 0..5 {
        bay.rail(
            s,
            AWNING + (ROOF - AWNING) * f64::from(row) / 5.,
            0.07,
            0.09,
            0.09,
            SASH,
        );
    }
    if bottom == DECK {
        bay.rail(s, DECK + 1.98, 0.07, 0.10, 0.1, SASH);
    }
    s.detail(bay.at(0.5, 15., 0.), |s| {
        for u in [0., 1.] {
            s.bar(
                Mat::PAINT,
                bay.at(u, ROOF - 2.2, -0.26),
                bay.at(0.5, ROOF - 0.4, -0.26),
                0.105,
                0.135,
                0xb0bfc3,
            );
        }
        bay.rail(s, AWNING + 0.15, -0.235, 0.13, 0.19, ASH);
        bay.post(s, 0., [DECK, ROOF], 0.11, 0.088, SASH);
    });
}

fn plaza(kind: Front) -> bool {
    matches!(
        kind,
        Front::Round | Front::Green | Front::Door | Front::Clear
    )
}

/// 21482의 둥근 상부 아래 흰 기둥은 바깥에 두고 지상층 유리만 물린다.
/// 남쪽 급행선 위로는 이 지상층을 잇지 않는다.
fn lower_wall([north, _, _, east]: [f64; 4], kind: Front, bay: Bay) -> Option<Bay> {
    let low = |[_, z]: [f64; 2]| [east - if z <= north + 24. { 1.50 } else { 0.10 }, z];
    (plaza(kind) && bay.a[1] >= north && bay.b[1] <= PORTAL[1])
        .then(|| Bay::new(low(bay.a), low(bay.b)))
}

/// 지붕 앞의 데크 단면은 SOFFIT 위에서만 닫는다. 광장 쪽만 원래의 지상 유리벽을 잇는다.
fn base_strip(s: &Site<'_>, bay: Bay, kind: Front) {
    let [_, middle, _] = s.sides;
    let grade = -1.2 - LIFT;
    let edge = if kind == Front::South {
        Bay::new([bay.a[0], middle[1]], [bay.b[0], middle[1]])
    } else {
        bay
    };
    edge.face(s, Mat::BASE, [SOFFIT, DECK], 0., 0x939e9d);
    if plaza(kind) {
        // 둥근 유리벽의 최대 돌출 22cm를 덮는 돌림띠.
        edge.rail(
            s,
            (SOFFIT + DECK) / 2.,
            -0.13,
            0.63,
            DECK - SOFFIT - 0.04,
            ASH,
        );
        if let Some(glass) = lower_wall(middle, kind, bay) {
            glass.face(s, Mat::DARK_GLASS, [grade, SOFFIT], 0., 0xacc8c9);
            let start = if bay.a[1] == middle[0] {
                0.13 / (bay.b[1] - bay.a[1])
            } else {
                0.
            };
            bay.post(s, start, [grade, SOFFIT], 0.015, 0.24, ASH);
            glass.rail(s, 3.9, 0.05, 0.14, 0.2, 0x889897);
            if bay.b[1] == PORTAL[1] {
                bay.post(
                    s,
                    1. - 0.13 / (bay.b[1] - bay.a[1]),
                    [grade, SOFFIT],
                    0.015,
                    0.24,
                    ASH,
                );
            }
            s.detail(bay.at(0.5, 3., 0.), |s| {
                for u in [0.25, 0.5, 0.75] {
                    glass.post(s, u, [grade, SOFFIT], 0.04, 0.07, SASH);
                }
            });
        }
    }
    if kind == Front::South {
        for x in [bay.a[0], bay.b[0]] {
            if x == middle[2] || x == middle[3] {
                let [a, b] = if x == middle[2] {
                    [middle[1], middle[1] - 0.45]
                } else {
                    [middle[1] - 0.45, middle[1]]
                };
                Bay::new([x, a], [x, b]).face(s, Mat::BASE, [SOFFIT, DECK], 0., 0x939e9d);
            }
        }
    }
}

pub(super) fn draw(s: &Site<'_>) {
    perimeter(s.sides, |kind, bay| {
        if matches!(kind, Front::Parking | Front::Tower) {
            garage(s, bay, kind == Front::Tower);
        } else {
            base_strip(s, bay, kind);
            if matches!(kind, Front::Round | Front::Green | Front::Wing) {
                green(s, bay, kind);
            } else {
                clear(s, bay, kind);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_outline_stops_at_the_platform_roofs() {
        let mut last = [SIDES[0][2], SIDES[0][0]];
        let mut cores = Vec::new();
        let mut counts = [0; 4];
        let mut lower = [-554.5, 1250.];
        perimeter(SIDES, |kind, bay| {
            let dist = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]);
            assert!(dist(bay.a, last) < 1e-8);
            assert!((0.99..=14.).contains(&dist(bay.a, bay.b)));
            assert!((bay.out[0].hypot(bay.out[1]) - 1.).abs() < 1e-9);
            assert!((-707.0..=-552.77).contains(&bay.a[0]));
            assert!((1088.0..=1345.).contains(&bay.a[1]));
            if bay.a[1] == 1088. && bay.b[1] == 1088. {
                cores.push(bay.at(0.5, 0., 0.)[0]);
            }
            if let Some(glass) = lower_wall(SIDES[1], kind, bay) {
                assert!(dist(glass.a, lower) < 1e-8);
                assert!(glass.a[1] < glass.b[1] && glass.b[1] <= 1328.);
                lower = glass.b;
            }
            match kind {
                Front::Parking => counts[0] += 1,
                Front::Round => counts[1] += 1,
                Front::Green => counts[2] += 1,
                Front::South => {
                    assert!(bay.out[1] > 0.999);
                    counts[3] += 1;
                }
                _ => (),
            }
            last = bay.b;
        });
        assert_eq!(last, [SIDES[0][2], SIDES[0][0]]);
        assert_eq!(cores, CORE);
        assert_eq!(lower, [-553.1, 1328.]);
        assert_eq!(counts, [30, 8, 6, 13]);
    }

    #[test]
    fn two_plaza_doors_and_two_clear_passages() {
        let mut doors = Vec::new();
        let mut gaps = Vec::new();
        perimeter(SIDES, |kind, bay| {
            if kind == Front::Door {
                doors.push([bay.a[1], bay.b[1]]);
                assert_eq!(bay.at(0.5, DECK, -RECESS)[0], -554.);
                assert!((bay.b[1] - bay.a[1]) * 0.5 - 0.115 > 2.88);
            }
            if kind == Front::South
                && let Some([u, v]) = passage(bay)
            {
                let edge = |t| bay.at(t, DECK, 0.)[0];
                let [w, e] = [edge(v), edge(u)];
                assert!((e - w - 4.8).abs() < 1e-8);
                // 양쪽 유효폭 안쪽은 보조 창살이 문 상부에서 멈추는 범위다.
                for post in 0..=8 {
                    let t = f64::from(post) / 8.;
                    if t <= u || t >= v {
                        let x = bay.at(t, DECK, 0.055)[0];
                        assert!(x < w - 0.17 || x > e + 0.17);
                    }
                }
                gaps.push([w, e]);
            }
        });
        assert_eq!(doors, [[1316., 1322.], [1322., 1328.]]);
        assert_eq!(gaps.len(), LINKS.len());
        for ([west, east], [w, e]) in LINKS.into_iter().zip(gaps.into_iter().rev()) {
            assert!((w - west - 0.6).abs() < 1e-8 && (east - e - 0.6).abs() < 1e-8);
        }
        assert!((LINK_HEAD - DECK - 2.9).abs() < 1e-8 && (HEAD - DECK - 2.5).abs() < 1e-8);
    }
}

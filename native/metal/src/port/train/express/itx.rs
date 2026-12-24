//! ITX-새마을 210000호대. Tc–M′–M–T–M′–Tc. 앞이 -z, 높이는 레일 윗면 기준.
//! 한국철도공사 차량 소개와 철도산업정보센터 차량도감의 편성 길이 143 m, 폭 3.15 m,
//! 지붕 3.82 m, 선두차 23.905 m, 중간차 23 m를 기준으로 했다. 유리, 도장 경계,
//! 하부 및 옥상 기기 위치는 측면과 사선 사진에서 읽은 근삿값이다.
use super::parts::*;
use super::{BODY, Car, Detail, Draw, Euler, Mat, Material, Matrix4, Model, Shape, Shapes, Side, Surfaces, mat, posed, v3};
use crate::js;
use crate::train::geometry::{CoachMesh, Finish, SIDES, Surface, V, clamp, flat_at, mix, side_at, top_at};
use crate::train::util::rgb;

const WINDOW: Mat = mat("itx window");
const RED: f64 = rgb(0xd3253c);
const MASK: f64 = rgb(0x303440);
const BLACK: f64 = rgb(0x12151b);
const LIP: f64 = rgb(0xebeae4);
const SILVER: f64 = rgb(0x9ea8b2);
const SMOKE: f64 = rgb(0x273844);
const GREASE: f64 = rgb(0x302e2c);
const FRAME: f64 = rgb(0x494745);
const PRIMER: f64 = rgb(0x6f5140);
const ENAMEL: Finish = finish(0.25, 0.13, 0., 0.);
const GLAZE: Finish = finish(0.11, 0.20, 0., 0.);
const MID_PANE: Finish = finish(0.08, 0., 1.0, 30.);
const HALF: f64 = 1.575;
const FLOOR: f64 = 1.16;
const ROOF: f64 = 3.82;
const JOIN: f64 = -8.87;
const PITCH: f64 = 0.98;
const DOOR: f64 = 0.94;
const SILL: f64 = 1.93;
const HEAD: f64 = 2.85;
const BAND: f64 = 3.04;

fn mesh() -> CoachMesh {
    CoachMesh::new(false, false, false)
}

#[derive(Clone, Copy)]
struct Coach {
    number: usize,
}
impl Coach {
    fn cab(self) -> bool {
        matches!(self.number, 1 | 6)
    }
    fn collector(self) -> bool {
        matches!(self.number, 2 | 5)
    }
    fn motor(self) -> bool {
        self.collector() || self.number == 3
    }
    fn turned(self) -> bool {
        self.number >= 4
    }
    fn half(self) -> f64 {
        if self.cab() { 12.25 } else { 11.75 }
    }
    fn end(self) -> f64 {
        self.half() - 0.25
    }
    fn start(self) -> f64 {
        if self.cab() { JOIN } else { -self.end() }
    }
    // 1호차의 문은 2호차 쪽. 나머지는 1호차 쪽에 한 쌍씩 있다.
    fn door(self) -> f64 {
        let sign = if matches!(self.number, 2 | 3) { -1. } else { 1. };
        sign * (self.end() - 1.06)
    }
    fn rows(self) -> usize {
        match self.number {
            1 | 6 => 15,
            2 | 5 => 19,
            3 => 14,
            _ => 16,
        }
    }
    fn row(self, n: usize) -> f64 {
        let start = match self.number {
            1 | 6 => -6.51,
            2 | 5 => -8.82,
            3 => -5.62,
            _ => -7.35,
        };
        start + n as f64 * PITCH
    }
    fn pair(self, row: usize, side: f64) -> bool {
        let first = if self.turned() { self.rows() - 1 - row } else { row };
        let right = if self.turned() { side < 0. } else { side > 0. };
        match self.number {
            1 => first < 14 || right,
            3 => first > 2 || (first == 2 && right),
            _ => first > 0 || !right,
        }
    }
    // 한 창에 두 줄. 홀수 줄인 차는 출입구 쪽 마지막 한 줄만 작은 창이다.
    fn windows(self) -> Vec<(f64, f64)> {
        let mut result = vec![];
        let mut row = 0;
        while row < self.rows() {
            let single = (self.number == 2 && row == 0) || row + 1 == self.rows();
            let half = if single { 0.39 } else { 0.807 };
            let z = self.row(row) + if single { 0. } else { PITCH * 0.5 };
            result.push((z - half, z + half));
            row += if single { 1 } else { 2 };
        }
        result
    }
}

// 앞머리 수평 단면의 높이, 반폭, 앞끝 좌표. 아래턱은 앞이 둥글고, 앞유리부터
// 지붕 쪽으로 점점 많이 눕는다. 맨 뒤 단면은 차체의 둥근 어깨와 일치한다.
const PROFILE: &[[f64; 3]] = &[
    [0.56, 1.23, -11.74],
    [0.64, 1.34, -11.86],
    [0.90, 1.53, -11.905],
    [1.12, HALF, -11.905],
    [1.39, HALF, -11.85],
    [1.52, HALF, -11.78],
    [1.76, HALF, -11.61],
    [2.18, HALF, -11.27],
    [2.56, HALF, -10.91],
    [2.95, HALF, -10.50],
    [3.24, HALF, -10.16],
    [3.42, 1.555, -9.92],
    [3.58, 1.501, -9.67],
    [3.70, 1.397, -9.43],
    [3.77, 1.237, -9.21],
    [3.81, 0.91, -9.01],
    [ROOF, 0.001, JOIN - 0.001],
];
fn section(y: f64) -> (f64, f64) {
    let i = PROFILE.partition_point(|r| r[0] < y).clamp(1, PROFILE.len() - 1);
    let ([a, aw, az], [b, bw, bz]) = (PROFILE[i - 1], PROFILE[i]);
    let t = clamp((y - a) / (b - a), 0., 1.);
    (mix(aw, bw, t), mix(az, bz, t))
}
// u=0은 마스크 중심, ±1은 운전실 옆면. 앞쪽 수직 접합선과 유리·등화도 같은 식을 쓴다.
fn nose(u: f64, y: f64, relief: f64) -> V {
    let (half, tip) = section(y);
    let angle = u * js::PI * 0.5;
    let (sin, cos) = (js::sin(angle), js::cos(angle));
    let tail = JOIN - 1.07 * clamp((0.90 - y) / 0.34, 0., 1.);
    [
        (half + relief) * sin * (1. + 0.075 * cos * cos),
        y,
        tail + (tip - tail - relief) * cos,
    ]
}
fn chin(u: f64) -> f64 {
    1.52 + 0.43 * clamp((u.abs() - 0.27) / 0.73, 0., 1.).powi(2)
}
fn wind(y: f64) -> f64 {
    let shoulder = (1. - ((y - 2.69).abs() - 0.395).max(0.).powi(2) / 0.105f64.powi(2)).max(0.).sqrt();
    0.335 + 0.046 * (y - 2.19) + 0.047 * shoulder
}

fn face(m: &CoachMesh, glass: &CoachMesh, near: bool) {
    let n = if near { 20 } else { 10 };
    let axis = |p: V| [0., p[1], JOIN];
    let corners = [2.19, 2.204, 2.24, 2.295, 2.56, 2.95, 3.085, 3.14, 3.176, 3.19];
    // 유리 개구의 양 끝에서 면 분할점을 맞춰 유리와 마스크 사이에 틈이 없게 한다.
    let angular = |t: f64, y: f64| {
        if t < 0.5 { 2. * t * wind(y) } else { mix(wind(y), 1., 2. * t - 1.) }
    };
    for s in SIDES {
        let angles = |y: f64| (0..=n).map(move |i| s * angular(i as f64 / n as f64, y));
        let plain = |y| angles(y).map(|u| nose(u, y, 0.)).collect::<Vec<_>>();
        let seam = angles(2.19).map(|u| nose(u, chin(u), 0.)).collect::<Vec<_>>();
        let mut red = [0.56, 0.64, 0.9, 1.12, 1.39].map(plain).to_vec();
        red.push(seam.clone());
        skin(m, ENAMEL, RED, &red, axis);
        skin(m, ENAMEL, MASK, &[seam, plain(2.19)], axis);
        let upper = [3.19, 3.24, 3.42, 3.58, 3.70, 3.77, 3.81, ROOF].map(plain);
        skin(m, ENAMEL, MASK, &upper, axis);
        let cheek = corners.map(|y| angles(y).skip(n / 2).map(|u| nose(u, y, 0.)).collect());
        skin(m, ENAMEL, MASK, &cheek, axis);
        let frame = corners.map(|y| vec![nose(s * wind(y), y, 0.), nose(s * wind(y), y, -0.026)]);
        skin(m, RUBBERY, BLACK, &frame, axis);
        let pane = corners.map(|y| angles(y).take(n / 2 + 1).map(|u| nose(u, y, -0.026)).collect());
        skin(if near { glass } else { m }, GLAZE, SMOKE, &pane, axis);
        let rim = corners.map(|y| nose(s * wind(y), y, 0.003));
        m.tube(RUBBERY, BLACK, &rim, 0.022, 6., false);
        for y in [2.19, 3.19] {
            let edge = angles(y).take(n / 2 + 1).map(|u| nose(u, y, 0.002)).collect::<Vec<_>>();
            m.tube(RUBBERY, BLACK, &edge, 0.023, 6., false);
        }
        // 아랫면과 치마 끝.
        for pair in red[0].windows(2) {
            m.tri(IRON, GREASE, pair[0], pair[1], [0., 0.56, -9.94]);
        }
        lamps(m, glass, s, near);
        if near {
            nose_detail(m, s);
        }
    }
    if near {
        // 비스듬히 세워 둔 외팔 와이퍼. 바닥 쪽 회전축과 지지대가 서로 다르다.
        for k in [0., 0.019] {
            let arm = [nose(k, 2.035, 0.045), nose(k - 0.09, 2.37, 0.077), nose(k - 0.15, 2.53, 0.083)];
            m.tube(IRON, BLACK, &arm, 0.011, 6., false);
        }
        m.tube(
            RUBBERY,
            BLACK,
            &[nose(-0.073, 2.235, 0.089), nose(-0.15, 2.53, 0.092), nose(-0.249, 2.97, 0.088)],
            0.017,
            8.,
            false,
        );
        m.rod(IRON, BLACK, nose(0., 2.035, 0.005), nose(0., 2.035, 0.083), 0.044, 10., 0.03, true);
        let seam = [0.58, 0.64, 0.90, 1.12, 1.39, 1.52, 1.76, 1.92].map(|y| nose(0., y, 0.004));
        m.tube(RUBBERY, FRAME, &seam, 0.005, 5., false);
        m.box_(STEEL, SILVER, [0., 1.08, -11.912], [0.119, 0.087, 0.015]);
        m.box_(indoor(0.3), BLACK, [0., 2.01, -10.47], [2.1, 0.28, 0.61]);
        m.housing(indoor(0.32), FRAME, [0., 2.18, -10.56], [1.14, 0.15, 0.32], 0.05, 'x', 2.);
        seat(m, [0.26, FLOOR, -9.51], -1., MASK, 0.51);
        m.box_(indoor(0.22), MASK, [0., 2.21, -7.61], [2.95, 2.15, 0.08]);
        m.box_(indoor(0.26), BLACK, [0., 1.42, -9.23], [2.5, 0.21, 1.18]);
    }
}

// 등기구는 위로 가며 뒤로 휘는 검은 하우징 속에 아래 전조등, 위 후미등 순서로 들어간다.
fn lamps(m: &CoachMesh, glass: &CoachMesh, s: f64, near: bool) {
    let lens = |u: f64, y: f64, depth: f64| nose(s * u, y, depth);
    let bounds = [
        [1.62, 0.391, 0.416],
        [1.66, 0.384, 0.535],
        [1.77, 0.413, 0.620],
        [1.91, 0.465, 0.676],
        [2.04, 0.532, 0.706],
        [2.19, 0.613, 0.741],
        [2.32, 0.684, 0.750],
        [2.41, 0.739, 0.744],
    ];
    let panel = |d| bounds.map(|[y, a, b]| (0..=5).map(|j| lens(mix(a, b, j as f64 / 5.), y, d)).collect::<Vec<_>>());
    skin(m, ENAMEL, BLACK, &panel(0.033), |p| [0., p[1], JOIN]);
    if near {
        let cover = panel(0.089);
        skin(glass, GLAZE, rgb(0x96978f), &cover, |p| [0., p[1], JOIN]);
        for edge in [0, 5] {
            let lip: Vec<_> = cover.iter().map(|r| r[edge]).collect();
            m.tube(RUBBERY, BLACK, &lip, 0.015, 6., false);
        }
    }
    // 2중 반사경. u의 단위는 모선 각도의 비율이므로 세로와 가로 축척이 다르다.
    for (u, y, r, f, paint) in [
        (0.515, 1.808, 0.125, FRONT, rgb(0xfff3d5)),
        (0.645, 2.105, 0.076, TAIL, rgb(0xff1712)),
    ] {
        let at = |d| move |x: f64, dy: f64| lens(u + x / 3.65 + dy * 0.25, y + dy, d);
        if near {
            m.round(STEEL, SILVER, &at(0.052), 0., 0., r * 2.6, r * 2.6, r * 1.3, 4.);
            m.ring(IRON, FRAME, &at(0.061), 0., 0., r * 2.45, r * 2.45, r * 1.22, r * 0.19);
        }
        m.round(f, paint, &at(0.071), 0., 0., r * 2., r * 2., r, if near { 4. } else { 2. });
    }
    // 운전실 쪽창의 아래는 평평하고 윗변은 앞유리를 따라 기운다.
    let quarter = [
        [2.34, 0.836, 0.966],
        [2.39, 0.807, 0.986],
        [2.51, 0.805, 0.986],
        [2.86, 0.897, 0.986],
        [2.95, 0.943, 0.983],
        [2.97, 0.964, 0.974],
    ];
    let side = quarter.map(|[y, a, b]| (0..=4).map(|j| lens(mix(a, b, j as f64 / 4.), y, 0.022)).collect::<Vec<_>>());
    skin(m, GLAZE, SMOKE, &side, |p| [0., p[1], JOIN]);
    if near {
        let rim: Vec<_> = side.iter().map(|r| r[0]).chain(side.iter().rev().map(|r| r[4])).collect();
        m.tube(RUBBERY, BLACK, &rim, 0.027, 6., true);
    }
}

fn nose_detail(m: &CoachMesh, s: f64) {
    // 연결기 덮개, 작은 걸쇠와 힌지, 앞쪽 원형 통풍구 두 개.
    let line = |pts: &[[f64; 2]], radius| {
        let path = pts.iter().map(|[u, y]| nose(s * u, *y, 0.014)).collect::<Vec<_>>();
        m.tube(RUBBERY, GREASE, &path, radius, 5., false);
    };
    line(
        &[
            [0., 1.92],
            [0.09, 1.915],
            [0.18, 1.90],
            [0.26, 1.87],
            [0.32, 1.81],
            [0.36, 1.70],
            [0.373, 1.52],
            [0.373, 1.39],
            [0.373, 1.12],
            [0.373, 0.90],
            [0.373, 0.64],
        ],
        0.006,
    );
    line(
        &[
            [0.373, 1.12],
            [0.46, 1.12],
            [0.55, 1.12],
            [0.64, 1.12],
            [0.73, 1.12],
            [0.82, 1.12],
            [0.91, 1.12],
            [1., 1.12],
        ],
        0.006,
    );
    for (u, y) in [(0.133, 1.83), (0.166, 1.629), (0.328, 0.806)] {
        let latch = |x: f64, dy: f64| nose(s * (u + x * 0.4), y + dy, 0.037);
        m.round(RUBBERY, BLACK, &latch, 0., 0., 0.119, 0.047, 0.009, 2.);
        m.rod(STEEL, SILVER, latch(-0.033, 0.01), latch(0.033, 0.01), 0.01, 6., 0.01, true);
    }
    let grille = |d| move |x: f64, dy: f64| nose(s * (0.101 + x * 0.405), 0.87 + dy, d);
    m.round(RUBBERY, rgb(0x4d181c), &grille(0.023), 0., 0., 0.248, 0.248, 0.124, 4.);
    m.ring(ENAMEL, rgb(0x9b1e2c), &grille(0.03), 0., 0., 0.276, 0.276, 0.138, 0.018);
    for i in -4..=4 {
        let y = i as f64 * 0.024;
        let r = (0.0139 - y * y).sqrt();
        m.sheet(ENAMEL, rgb(0x8f2028), &grille(0.035), -r, y - 0.005, r, y + 0.005, None);
    }
}

// 객실 쪽 세로 분할. 문과 창의 모서리에 구멍이 남지 않도록 바깥은 사각으로,
// 유리 쪽으로 안팎 두 겹의 고무와 경사진 둥근 테를 두른다.
fn pane<F: Fn(f64, f64) -> V>(m: &CoachMesh, glass: &CoachMesh, at: impl Fn(f64) -> F, z: f64, y: f64, w: f64, h: f64, near: bool) {
    let r = if w < 0.55 { 0.108 } else { 0.139 };
    let outside = at(0.);
    if near {
        m.ring_with(COATED, MASK, &outside, z, y, w, h, 0., 0.011, &at(0.004), r, 3.);
        m.ring_with(
            RUBBERY,
            BLACK,
            &at(0.004),
            z,
            y,
            w - 0.022,
            h - 0.022,
            r,
            0.049,
            &at(-0.024),
            r - 0.037,
            3.,
        );
        glass.round(GLAZE, SMOKE, &at(-0.024), z, y, w - 0.12, h - 0.12, r - 0.037, 3.);
    } else {
        m.ring_with(ENAMEL, MASK, &outside, z, y, w, h, 0., 0.038, &outside, r, 2.);
        m.round(MID_PANE, SMOKE, &outside, z, y, w - 0.076, h - 0.076, r, 2.);
    }
}

// 아래쪽에는 열 줄 가까운 은회색 요철, 그 위에는 꺾여 올라가는 흰 띠가 있다.
// 승강문 닫힘 상태에도 골 높이가 차체와 이어진다.
fn fluting(m: &CoachMesh, side: Surface, start: f64, end: f64, cab: bool, near: bool) {
    let taper = |y: f64| if cab { -5.97 + (y - 0.9) * 1.26 } else { start };
    let point = |z, y, lift: f64| {
        let mut p = side(z, y);
        p[0] += p[0].signum() * lift;
        p
    };
    let strip = |f, c, y: f64, top: f64, lo: f64, hi: f64| {
        m.quad(
            f,
            c,
            point(taper(y), y, lo),
            point(end, y, lo),
            point(end, top, hi),
            point(taper(top), top, hi),
            None,
            None,
            None,
        );
    };
    let n = if near { 9 } else { 5 };
    let ridge = if near { 0.004 } else { 0. };
    for j in 0..n {
        let y = 0.90 + 0.84 * j as f64 / n as f64;
        let h = 0.84 / n as f64;
        strip(STEEL, rgb(0x7b8591), y, y + h * 0.48, 0., ridge);
        strip(STEEL, SILVER, y + h * 0.48, y + h, ridge, 0.);
    }
    strip(COATED, LIP, 1.74, 1.89, 0., 0.);
    if cab {
        m.quad(
            COATED,
            LIP,
            side(-6.29, 0.90),
            side(-5.97, 0.90),
            side(taper(1.74), 1.74),
            side(taper(1.89) - 0.24, 1.89),
            None,
            None,
            None,
        );
        m.tri(
            COATED,
            LIP,
            side(taper(1.89) - 0.24, 1.89),
            side(taper(1.74), 1.74),
            side(taper(1.89), 1.89),
        );
    }
}

fn crew(m: &CoachMesh, s: f64, near: bool) {
    let side = |d| side_at(s * (HALF + d));
    let z = -8.408;
    // 붉은 띠는 운전실 승강문의 손잡이와 쪽창 사이를 비스듬하게 가른다.
    let at = side(0.005);
    m.fill(
        ENAMEL,
        RED,
        &at,
        &[[JOIN, 1.20], [-6.91, 2.94], [-6.69, BAND], [-7.63, BAND], [JOIN, 1.95]],
    );
    m.fill(ENAMEL, MASK, &at, &[[JOIN, 1.95], [-7.63, BAND], [-7.40, 3.24], [JOIN, 3.24]]);
    m.ring_with(
        RUBBERY,
        BLACK,
        &side(0.014),
        z,
        2.251,
        0.651,
        1.997,
        0.021,
        0.031,
        &side(0.01),
        0.01,
        2.,
    );
    m.round(RUBBERY, BLACK, &side(0.014), z, 2.746, 0.337, 0.772, 0.023, 2.);
    m.round(GLAZE, SMOKE, &side(0.017), z, 2.746, 0.287, 0.713, 0.012, 2.);
    if !near {
        return;
    }
    let chrome = side(0.043);
    for v in [z - 0.325, z + 0.325] {
        m.rod(STEEL, SILVER, chrome(v, 1.45), chrome(v, 2.88), 0.015, 7., 0.015, true);
    }
    m.box_(IRON, BLACK, chrome(z, 3.271), [0.078, 0.033, 0.721]);
    m.box_(STEEL, SILVER, chrome(z, 1.303), [0.07, 0.042, 0.496]);
    m.round(IRON, rgb(0x711828), &side(0.025), z + 0.166, 2.119, 0.232, 0.213, 0.015, 2.);
    m.rod(
        STEEL,
        LIP,
        chrome(z + 0.062, 2.132),
        chrome(z + 0.24, 2.132),
        0.019,
        7.,
        0.019,
        true,
    );
    let joint = side(0.013);
    m.tube(
        IRON,
        GREASE,
        &[joint(-7.77, 2.39), joint(-7.77, 3.2), joint(-7.14, 3.2)],
        0.005,
        5.,
        false,
    );
    for i in 0..4 {
        m.rod(
            STEEL,
            FRAME,
            joint(-7.77, 2.47 + i as f64 * 0.22),
            side(0.02)(-7.77, 2.47 + i as f64 * 0.22),
            0.011,
            6.,
            0.011,
            true,
        );
    }
    // 승무원용 사다리.
    for d in SIDES {
        m.rod(
            STEEL,
            FRAME,
            [s * 1.41, 0.57, z + 0.21 * d],
            [s * 1.41, 0.91, z + 0.21 * d],
            0.014,
            6.,
            0.014,
            true,
        );
    }
    for y in [0.58, 0.754] {
        m.box_(STEEL, FRAME, [s * 1.411, y, z], [0.09, 0.022, 0.43]);
    }
}

fn shell(m: &CoachMesh, glass: &CoachMesh, car: Coach, s: f64, near: bool) {
    let (a, b, door) = (car.start(), car.end(), car.door());
    let (left, right) = (door - DOOR * 0.5, door + DOOR * 0.5);
    let at = |extra| side_at(s * (HALF + extra));
    let wall = at(0.);
    for (z0, z1) in [(a, left), (right, b)] {
        let mut cursor = z0;
        let fill = |cursor: f64, to: f64| {
            m.sheet(ENAMEL, MASK, &wall, cursor, SILL, to, HEAD, None);
        };
        for (lo, hi) in car.windows() {
            if lo < z0 || hi > z1 {
                continue;
            }
            fill(cursor, lo);
            pane(m, glass, at, (lo + hi) * 0.5, (SILL + HEAD) * 0.5, hi - lo, HEAD - SILL, near);
            cursor = hi;
        }
        fill(cursor, z1);
        m.sheet(ENAMEL, MASK, &wall, z0, 0.90, z1, SILL, None);
        m.sheet(ENAMEL, MASK, &wall, z0, HEAD, z1, BAND, None);
        m.sheet(ENAMEL, RED, &wall, z0, BAND, z1, 3.24, None);
        fluting(m, &at(0.003), z0, z1, car.cab() && z0 == a, near);
        if near {
            m.sheet(indoor(0.43), rgb(0xd5d4ca), &at(-0.117), z0, FLOOR, z1, SILL, None);
            m.sheet(indoor(0.43), LIP, &at(-0.117), z0, HEAD, z1, 3.24, None);
        }
    }
    if car.cab() {
        crew(m, s, near);
    }
    // 어깨를 지붕까지 감는다. 전두부 맨 위의 검은 도색은 운전실 뒤에서 끝난다.
    let mut front = vec![];
    let mut roof = vec![];
    for &[y, x, _] in &PROFILE[10..] {
        let cut = if car.cab() { -7.40 - (y - 3.24) * 1.30 } else { a };
        if car.cab() {
            front.push(vec![[s * x, y, a], [s * x, y, cut]]);
        }
        roof.push(vec![[s * x, y, cut], [s * x, y, b]]);
    }
    let axis = |p: V| [0., 3.21, p[2]];
    if car.cab() {
        skin(m, ENAMEL, MASK, &front, axis);
    }
    skin(m, ENAMEL, RED, &roof, axis);
    // 문틀과 계단실. 닫힌 문짝과 상단 레일은 별도 마디.
    let jamb = at(0.005);
    for (z, dir) in [(left, -1.), (right, 1.)] {
        m.box_(RUBBERY, BLACK, jamb(z + dir * 0.024, 1.98), [0.053, 2.48, 0.048]);
        if near {
            m.box_(STEEL, SILVER, [s * 1.286, 1.98, z + dir * 0.04], [0.57, 2.43, 0.076]);
            let grab = |x, y| [s * x, y, z - dir * 0.047];
            m.tube(
                STEEL,
                LIP,
                &[grab(1.42, 1.435), grab(1.416, 1.475), grab(1.416, 2.351), grab(1.42, 2.387)],
                0.016,
                7.,
                false,
            );
        }
    }
    m.box_(IRON, rgb(0x71202d), jamb(door, 3.234), [0.091, 0.041, 1.115]);
    m.sheet(ENAMEL, RED, &wall, left, 3.215, right, 3.24, None);
    m.box_(IRON, GREASE, [s * 1.237, 0.544, door], [0.563, 0.327, 0.909]);
    if near {
        for j in 0..3 {
            let x = s * (1.47 - j as f64 * 0.19);
            let y = 0.799 + j as f64 * 0.18;
            m.box_(STEEL, SILVER, [x, y - 0.091, door], [0.19, 0.18, DOOR]);
            m.box_(STEEL, LIP, [x, y, door], [0.195, 0.021, DOOR]);
            for d in SIDES {
                m.box_(RUBBERY, FRAME, [x + d * 0.044, y + 0.013, door], [0.012, 0.005, 0.88]);
            }
        }
        m.box_(STEEL, LIP, [s * 1.34, 0.65, door + door.signum() * 0.783], [0.347, 0.321, 0.271]);
        m.ring(IRON, BLACK, &jamb, door + door.signum() * 0.764, 1.312, 0.173, 0.147, 0.012, 0.009);
    }
}

// Car::doors의 양의 z 이동을 항상 객실 쪽으로 돌린다. x축 180도 회전으로 좌우를
// 그대로 두고 문짝을 만들 때 y와 z를 역변환한다. 카드는 고정된 벽 쪽에 붙는다.
fn leaf(s: f64, reverse: bool, near: bool) -> Shapes {
    let (m, glass) = (mesh(), mesh());
    let at = |extra: f64| {
        move |z: f64, y: f64| {
            let x = s * (HALF + 0.009 + extra);
            if reverse { [x, 4. - y, -z] } else { [x, y, z] }
        }
    };
    let w = DOOR * 0.5;
    let panel = at(0.);
    for (a, b, bottom, top, color) in [
        (-w, w, 0.74, 0.9, FRAME),
        (-w, w, 1.89, 1.96, MASK),
        (-w, -0.202, 1.96, 2.686, MASK),
        (0.202, w, 1.96, 2.686, MASK),
        (-w, w, 2.686, BAND, MASK),
        (-w, w, BAND, 3.218, RED),
    ] {
        m.sheet(ENAMEL, color, &panel, a, bottom, b, top, None);
    }
    fluting(&m, &panel, -w, w, false, near);
    pane(&m, &glass, at, 0., 2.323, 0.404, 0.726, near);
    if near {
        for d in SIDES {
            m.quad(
                RUBBERY,
                BLACK,
                panel(d * w, 0.74),
                panel(d * w, 3.218),
                at(-0.047)(d * w, 3.218),
                at(-0.047)(d * w, 0.74),
                None,
                None,
                None,
            );
        }
        let sign = if reverse { -1. } else { 1. };
        m.sheet(IRON, BLACK, &at(0.003), 0.339 * sign, 1.138, 0.365 * sign, 1.255, None);
        m.round(STEEL, FRAME, &at(0.005), 0.239 * sign, 1.299, 0.047, 0.047, 0.022, 2.);
        m.round(STEEL, LIP, &at(0.008), 0.239 * sign, 1.299, 0.02, 0.02, 0.01, 2.);
    }
    Shapes::pack(m, glass, mesh())
}

const LABEL: Mat = mat("itx labels");
fn fittings(kit: &Surfaces) {
    if !kit.has(WINDOW) {
        kit.set(
            "itx window",
            Material {
                vertex_colors: true,
                transparent: true,
                depth_write: false,
                opacity: 0.53,
                side: Side::Double,
                roughness: 0.103,
                metalness: 0.105,
                ..Material::standard()
            },
        );
    }
    if kit.has(LABEL) {
        return;
    }
    // 승강장에 보이는 차호와 호차판, 행선지와 무관한 고정 안내. 도안·로고는 넣지 않는다.
    use super::{Align, Arc, Baseline, Font, LETTERS, canvas_map, color, hex};
    let atlas = |lit| {
        canvas_map(512., 512., |c, w, h| {
            c.clear_rect(0., 0., w, h);
            if lit {
                c.set_fill_style(hex(0x000000));
                c.fill_rect(0., 0., w, h);
            }
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            let write = |s: &str, x, y, size, tint| {
                c.set_fill_style(hex(tint));
                c.set_font(Font::new(LETTERS, 700, size));
                c.fill_text(s, x, y, None);
            };
            for (i, n) in [0, 1, 2, 3, 4, 9].into_iter().enumerate() {
                let y = i as f64 * 80.;
                if !lit {
                    write(&format!("21060{n}"), 102., y + 40., 47., 0xf3f1e8);
                    c.set_fill_style(hex(0x204b91));
                    c.fill_rect(212., y + 3., 84., 74.);
                    c.set_fill_style(hex(0xf0eee3));
                    c.fill_rect(212., y + 45., 84., 32.);
                    write(&format!("{}호차", i + 1), 254., y + 24., 25., 0xffffff);
                    write("일반실", 254., y + 61., 20., 0x13273f);
                    c.set_fill_style(hex(0x171513));
                    c.fill_rect(307., y + 2., 201., 76.);
                }
                write(&format!("{}호차  CAR {}", i + 1, i + 1), 407., y + 23., 29., 0xe9bd50);
                write("일 반 실", 407., y + 57., 29., 0xff5041);
                c.set_fill_style(hex(0x181513));
                for j in 0..16 {
                    c.fill_rect(308., y + j as f64 * 5., 199., 0.78);
                }
            }
            if !lit {
                write("06", 245., 496., 29., 0xa5a6a7);
            }
        })
    };
    kit.set(
        "itx labels",
        Material {
            map: Some(Arc::new(atlas(false))),
            emissive_map: Some(Arc::new(atlas(true))),
            emissive: color(0xffffff),
            emissive_intensity: 1.4,
            side: Side::Double,
            roughness: 0.44,
            polygon_offset: Some([-1., -2.]),
            transparent: true,
            depth_write: false,
            ..Material::standard()
        },
    );
}

fn markings(m: &CoachMesh, text: &CoachMesh, car: Coach, s: f64) {
    let d = car.door();
    let side = |extra| side_at(s * (HALF + extra));
    let label = |left, width, z, y, w, h, offset| {
        let uv = [left, (car.number - 1) as f64 * 80., width, 80.].map(|v| v / 512.);
        text.sticker(COATED, uv, &|u, h| side(offset)(z - s * u, h), 0., y, w, h);
    };
    let panel = d - 1.842 * d.signum();
    let panel_y = if car.collector() { 1.47 } else { 2.34 };
    m.round(RUBBERY, BLACK, &side(0.01), panel, panel_y, 0.541, 0.244, 0.027, 3.);
    m.ring(STEEL, FRAME, &side(0.013), panel, panel_y, 0.527, 0.233, 0.021, 0.013);
    label(305., 205., panel, panel_y, 0.46, 0.185, 0.017);
    label(210., 88., d + 0.811 * d.signum(), 1.992, 0.202, 0.163, 0.013);
    label(0., 205., 0., 1.356, 0.592, 0.181, 0.01);
    if car.cab() {
        text.sticker(
            COATED,
            [219., 480., 52., 32.].map(|v| v / 512.),
            &|u, y| nose(0.797 * s - u / 3.85, y, 0.022),
            0.,
            2.063,
            0.171,
            0.123,
        );
    }
    // 3등 측등과 작은 환기 그릴.
    m.box_(STEEL, FRAME, side(0.027)(0., 3.228), [0.05, 0.216, 0.101]);
    for i in 0..3 {
        let y = 3.153 + 0.07 * i as f64;
        m.rod(
            GLAZE,
            [RED, rgb(0xcc922e), rgb(0x9eafab)][i],
            side(0.047)(0., y),
            side(0.068)(0., y),
            0.023,
            8.,
            0.021,
            true,
        );
    }
    m.box_(STEEL, FRAME, side(0.014)(0.47, 3.219), [0.026, 0.137, 0.283]);
    for j in 0..5 {
        let y = 3.165 + 0.024 * j as f64;
        m.sheet(STEEL, SILVER, &side(0.029), 0.335, y, 0.608, y + 0.012, None);
    }
}

// 2+2 회전식 좌석. 출입문 바깥에서 보일 수 있는 부분만 만든다.
fn cabin(m: &CoachMesh, car: Coach) {
    let (first, last) = (car.row(0) - 0.578, car.row(car.rows() - 1) + 0.578);
    let (len, center) = (last - first, (last + first) * 0.5);
    let f = if car.turned() { 1. } else { -1. };
    m.box_(indoor(0.38), LIP, [0., 3.322, center], [2.93, 0.1, len]);
    for s in SIDES {
        // 수화물 선반과 간접 조명.
        m.box_(indoor(0.46), SILVER, [s * 1.174, 2.967, center], [0.537, 0.051, len]);
        m.box_(indoor(0.42), LIP, [s * 0.891, 2.986, center], [0.061, 0.114, len]);
        m.box_(indoor(1.73), rgb(0xfff8eb), [s * 0.633, 3.25, center], [0.117, 0.046, len]);
        let case = [s * 1.124, 3.089, center + s * 1.39];
        m.housing(
            indoor(0.33),
            if s > 0. { rgb(0x7b4133) } else { rgb(0x354559) },
            case,
            [0.389, 0.18, 0.584],
            0.044,
            'x',
            2.,
        );
        for (i, (lo, hi)) in car.windows().iter().copied().enumerate() {
            let at = side_at(s * (HALF - 0.101));
            let z = (lo + hi) * 0.5;
            let amount = if (i + car.number) % 5 == 2 { 0.363 } else { 0.096 };
            m.sheet(indoor(0.43), LIP, &at, lo, HEAD - amount, hi, HEAD, None);
            m.box_(indoor(0.36), SILVER, [s * 1.447, HEAD - amount, z], [0.039, 0.028, hi - lo]);
            for d in SIDES {
                let end = if d < 0. { lo } else { hi };
                m.box_(indoor(0.42), LIP, [s * 1.491, 2.406, end + d * 0.057], [0.139, 0.972, 0.166]);
            }
            m.box_(indoor(0.42), LIP, [s * 1.484, SILL, z], [0.139, 0.059, hi - lo]);
        }
        for row in 0..car.rows() {
            if !car.pair(row, s) {
                continue;
            }
            let z = car.row(row);
            for k in 0..2 {
                let x = (0.598 + k as f64 * 0.542) * s;
                seat(m, [x, FLOOR, z], f, rgb(0x252e52), 0.515);
                // 등받이의 붉은 가로줄. 머리 덮개와 짐받이는 공용 좌석에 있다.
                for h in [0.683, 0.817, 0.951] {
                    let back = z - f * (0.17 + (h - 0.4) * 0.27 - 0.068);
                    m.sheet(
                        indoor(0.48),
                        rgb(0xbb3339),
                        &flat_at(back),
                        x - 0.208,
                        FLOOR + h,
                        x + 0.208,
                        FLOOR + h + 0.009,
                        None,
                    );
                }
            }
            if (row + car.number * 3 + (s > 0.) as usize * 5) % 8 == 2 {
                let coat = [rgb(0x3a5159), rgb(0x765441), rgb(0x6d6a67), rgb(0x755762)][(row + car.number) % 4];
                passenger(m, [s * 1.14, FLOOR, z], f, coat, rgb(0x211e1b));
            }
        }
    }
    for z in [first, last] {
        for s in SIDES {
            m.box_(indoor(0.45), LIP, [s * 0.941, 2.211, z], [1.021, 2.114, 0.039]);
        }
        m.box_(indoor(0.33), rgb(0x43454c), [0., 2.145, z], [0.868, 1.974, 0.034]);
        m.box_(indoor(0.4), LIP, [0., 3.073, z], [0.877, 0.392, 0.049]);
        m.box_(indoor(0.69), rgb(0x324858), [0., 3.081, z], [0.462, 0.237, 0.061]);
    }
    let entry = car.door() - car.door().signum() * 0.92;
    m.box_(indoor(0.46), LIP, [1.02, 2.126, entry], [0.883, 1.919, 0.173]);
    m.box_(indoor(0.33), BLACK, [1.076, 1.74, entry], [0.36, 0.734, 0.19]);
    m.rod(
        COATED,
        rgb(0xa52624),
        [1.071, 1.391, entry],
        [1.071, 1.92, entry],
        0.139,
        9.,
        0.118,
        true,
    );
}

// 일반형 2축 대차. 차축 간격 2.5 m와 차륜 지름 0.86 m는 사진 비례값.
// 관절 대차와 달리 두 대차가 각 차의 양끝에 따로 있다.
fn running_gear(m: &CoachMesh, z: f64, motor: bool, near: bool) {
    let r = 0.43;
    for s in SIDES {
        m.box_(IRON, FRAME, [s * 1.047, 0.633, z], [0.189, 0.194, 3.025]);
        if near {
            m.rod(RUBBERY, GREASE, [s * 0.97, 0.732, z], [s * 0.97, 0.917, z], 0.266, 12., 0.267, true);
            for d in SIDES {
                m.rod(
                    STEEL,
                    FRAME,
                    [s * 1.158, 0.538, z + d * 0.594],
                    [s * 1.158, 0.831, z + d * 0.653],
                    0.061,
                    8.,
                    0.047,
                    true,
                );
            }
            let tube = |a: f64, b: f64, radius, c| {
                m.rod(
                    STEEL,
                    c,
                    [s * 1.239, 0.546 + a * 0.045, z + a],
                    [s * 1.239, 0.546 + b * 0.045, z + b],
                    radius,
                    8.,
                    radius,
                    true,
                );
            };
            tube(-0.49, 0.23, 0.059, rgb(0x767571));
            tube(0.23, 0.51, 0.029, SILVER);
        }
    }
    for d in SIDES {
        let pos = z + d * 1.25;
        if near {
            m.rod(IRON, FRAME, [-0.743, r, pos], [0.743, r, pos], 0.087, 8., 0.087, true);
            if motor {
                m.rod(
                    IRON,
                    GREASE,
                    [-0.58, r, pos - d * 0.364],
                    [0.58, r, pos - d * 0.364],
                    0.277,
                    10.,
                    0.277,
                    true,
                );
            }
        }
        for s in SIDES {
            let wheel = |f, c, x, to, rad, n| {
                m.rod(f, c, [s * x, r, pos], [s * to, r, pos], rad, n, rad, true);
            };
            wheel(STEEL, GREASE, 0.696, 0.824, r, if near { 24. } else { 10. });
            wheel(IRON, FRAME, 0.824, 0.883, 0.315, if near { 16. } else { 8. });
            wheel(IRON, FRAME, 0.89, 1.205, 0.133, 8.);
            if !near {
                continue;
            }
            wheel(STEEL, rgb(0x77736c), 0.680, 0.696, 0.453, 24.);
            wheel(STEEL, PRIMER, 0.883, 0.89, 0.235, 14.);
            wheel(STEEL, rgb(0x62605d), 1.205, 1.234, 0.103, 12.);
            for i in 0..6 {
                let t = js::PI * i as f64 / 3.;
                let (h, at) = (r + 0.08 * js::cos(t), pos + 0.08 * js::sin(t));
                m.rod(IRON, GREASE, [s * 1.232, h, at], [s * 1.248, h, at], 0.014, 5., 0.014, true);
            }
            // 축상 스프링과 제동 슈, 센서 케이블.
            let coil: Vec<_> = (0..=27)
                .map(|i| {
                    let u = i as f64 / 27.;
                    [
                        s * 1.021 + 0.121 * js::sin(u * 6. * js::PI),
                        0.467 + u * 0.305,
                        pos - 0.288 * d + 0.121 * js::cos(u * 6. * js::PI),
                    ]
                })
                .collect();
            m.tube(IRON, GREASE, &coil, 0.018, 5., false);
            m.box_(IRON, PRIMER, [s * 0.905, 0.402, pos - d * 0.301], [0.126, 0.258, 0.107]);
            m.tube(
                RUBBERY,
                GREASE,
                &[
                    [s * 1.207, 0.502, pos],
                    [s * 1.228, 0.332, pos + d * 0.174],
                    [s * 1.231, 0.321, pos + d * 0.313],
                    [s * 1.208, 0.51, pos + d * 0.427],
                    [s * 1.15, 0.834, pos + d * 0.388],
                ],
                0.014,
                6.,
                false,
            );
        }
    }
}

fn underside(m: &CoachMesh, car: Coach, near: bool) {
    let (a, b) = (car.start(), car.end());
    let center = (a + b) * 0.5;
    let d = car.door();
    m.box_(IRON, GREASE, [0., 0.895, center], [1.91, 0.252, b - a]);
    m.box_(indoor(0.3), rgb(0x555456), [0., 1.036, center], [1.988, 0.245, b - a]);
    for s in SIDES {
        running_gear(m, s * if car.cab() { 8.43 } else { 8.16 }, car.motor(), near);
        for (lo, hi) in [(a, d - 0.47), (d + 0.47, b)] {
            m.box_(IRON, FRAME, [s * 1.265, 1.03, (lo + hi) * 0.5], [0.58, 0.257, hi - lo]);
            m.box_(RUBBERY, GREASE, [s * 1.439, 0.87, (lo + hi) * 0.5], [0.17, 0.06, hi - lo]);
        }
        if near {
            m.rod(
                IRON,
                FRAME,
                [s * 0.441, 0.779, -7.87],
                [s * 0.441, 0.779, 7.87],
                0.047,
                7.,
                0.047,
                true,
            );
        }
    }
    // 주 변환기와 축전지 함. 동력차만 중앙에 방열 그릴을 단다.
    for (i, (z, w)) in [
        (-5.31, 1.31),
        (-3.879, 1.415),
        (-1.677, 2.613),
        (0.703, 1.8),
        (2.44, 1.201),
        (4.679, 2.84),
    ]
    .into_iter()
    .enumerate()
    {
        let depth = if i == 2 && car.motor() { 2.793 } else { 2.419 };
        let h = if i % 2 == 0 { 0.53 } else { 0.409 };
        m.box_(
            IRON,
            if i % 2 == 0 { FRAME } else { GREASE },
            [0., 0.898 - h * 0.5, z],
            [depth, h, w],
        );
        if !near {
            continue;
        }
        for s in SIDES {
            let panel = side_at(s * (depth * 0.5 + 0.005));
            m.ring_with(
                IRON,
                GREASE,
                &panel,
                z,
                0.88 - h * 0.5,
                w - 0.11,
                h - 0.081,
                0.02,
                0.021,
                &panel,
                0.009,
                1.,
            );
            for k in SIDES {
                m.box_(
                    STEEL,
                    PRIMER,
                    panel(z + k * (w * 0.5 - 0.172), 0.88 - h * 0.5),
                    [0.033, 0.125, 0.047],
                );
            }
            if i == 2 && car.motor() {
                for k in 0..8 {
                    let y = 0.446 + k as f64 * 0.041;
                    m.sheet(IRON, BLACK, &panel, z - 0.761, y, z + 0.761, y + 0.021, None);
                }
            }
        }
    }
}

fn connection(m: &CoachMesh, d: f64, end: f64, near: bool) {
    let z = d * end;
    let face = flat_at(z);
    for (a, b, paint) in [(0.9, 1.74, SILVER), (1.74, 1.89, LIP), (1.89, BAND, MASK), (BAND, 3.24, RED)] {
        m.sheet(ENAMEL, paint, &face, -HALF, a, HALF, b, None);
    }
    for pair in PROFILE[10..].windows(2) {
        let ([a, x, _], [b, y, _]) = (pair[0], pair[1]);
        m.quad(ENAMEL, RED, face(-x, a), face(x, a), face(y, b), face(-y, b), None, None, None);
    }
    m.box_(RUBBERY, BLACK, [0., 2.144, z + 0.125 * d], [2.01, 2.338, 0.25]);
    m.box_(IRON, FRAME, [0., 0.736, z + 0.125 * d], [0.429, 0.267, 0.25]);
    if !near {
        return;
    }
    for i in 0..5 {
        m.housing(
            RUBBERY,
            rgb(0x29292b),
            [0., 2.144, z + (0.027 + i as f64 * 0.049) * d],
            [2.156, 2.417, 0.023],
            0.168,
            'z',
            2.,
        );
    }
    for s in SIDES {
        // 전기 점퍼와 공기 호스가 처진 모양. 중앙면에서 이웃 차와 만난다.
        for k in 0..2 {
            let x = s * (0.53 + k as f64 * 0.218);
            let path = [
                [x, 0.87, z - d * 0.193],
                [x, 0.673, z - d * 0.092],
                [x, 0.541, z + d * 0.065],
                [x, 0.509, z + d * 0.139],
                [x, 0.501, z + d * 0.249],
            ];
            m.tube(RUBBERY, BLACK, &path, 0.027, 6., false);
            m.rod(STEEL, PRIMER, path[1], path[2], 0.039, 8., 0.039, true);
        }
    }
}

fn roof(m: &CoachMesh, car: Coach, near: bool) {
    let base = if car.cab() { 1.29 } else { 0.52 };
    m.box_(IRON, FRAME, [0., 3.843, base], [1.96, 0.104, 5.28]);
    for d in SIDES {
        let z = base + d * 1.309;
        m.housing(
            IRON,
            SILVER,
            [0., 4.013, z],
            [1.961, 0.317, 2.594],
            0.144,
            'x',
            if near { 5. } else { 2. },
        );
        for s in SIDES {
            let vent = z + d * 0.458;
            let side = side_at(s * 0.985);
            m.sheet(IRON, BLACK, &side, vent - 0.527, 3.927, vent + 0.527, 4.128, None);
            if !near {
                continue;
            }
            for j in 0..5 {
                let y = 3.931 + 0.041 * j as f64;
                m.box_(STEEL, SILVER, side(vent, y), [0.017, 0.013, 1.065]);
            }
            for j in 0..7 {
                let z = vent - 0.519 + j as f64 * 0.171;
                m.box_(IRON, SILVER, side(z, 4.027), [0.018, 0.205, 0.012]);
            }
            m.box_(IRON, BLACK, side(z - d * 0.58, 3.997), [0.021, 0.069, 0.357]);
        }
        if near {
            m.round(IRON, BLACK, &top_at(4.175), 0., z, 1.28, 1.28, 0.64, 5.);
            for j in -9..=9 {
                let x = j as f64 * 0.066;
                let r = (0.404 - x * x).sqrt();
                m.box_(STEEL, FRAME, [x, 4.185, z], [0.018, 0.023, r * 2.]);
            }
            m.rod(IRON, SILVER, [0., 4.181, z], [0., 4.211, z], 0.147, 12., 0.147, true);
        }
    }
    if car.cab() {
        for z in [-7.273, -6.59, 10.819] {
            m.rod(IRON, FRAME, [0., 3.814, z], [0., 3.91, z], 0.09, 9., 0.064, true);
            m.rod(IRON, SILVER, [0., 3.91, z], [0., 4.018, z], 0.025, 7., 0.009, true);
        }
        m.box_(IRON, FRAME, [0., 3.873, -5.711], [0.83, 0.109, 0.543]);
    }
    if !car.collector() {
        return;
    }
    // 2·5호차 운전실 가까운 쪽. 집전판은 공용 전차선 높이 4.6 m에 맞춘다.
    let z = -9.13;
    for s in SIDES {
        m.box_(IRON, rgb(0x8e3038), [s * 0.666, 3.854, z], [0.135, 0.129, 4.022]);
    }
    if near {
        pantograph(m, z, 1., ROOF);
        m.housing(IRON, SILVER, [0., 4.016, -10.646], [1.071, 0.29, 0.581], 0.059, 'y', 2.);
        for k in 0..4 {
            let x = if k % 2 == 0 { -0.626 } else { 0.626 };
            let at = if k < 2 { -10.971 } else { -7.477 };
            m.rod(IRON, FRAME, [x, 3.894, at], [x, 4.237, at], 0.045, 7., 0.035, true);
            for j in 0..5 {
                let y = 3.941 + 0.049 * j as f64;
                m.rod(COATED, rgb(0x652b29), [x, y, at], [x, y + 0.024, at], 0.077, 8., 0.043, true);
            }
            m.tube(
                STEEL,
                FRAME,
                &[[x, 4.218, at], [x * 0.9, 4.265, at + 0.149], [x * 0.45, 4.141, z]],
                0.017,
                6.,
                false,
            );
        }
    } else {
        m.tube(
            STEEL,
            FRAME,
            &[[0., 3.89, z - 0.42], [0., 4.31, z + 0.78], [0., 4.5, z - 0.32]],
            0.046,
            5.,
            false,
        );
        m.box_(IRON, FRAME, [0., 4.566, z - 0.32], [1.571, 0.056, 0.221]);
    }
}

fn coach(car: Coach, near: bool) -> Shapes {
    let (body, glass, text) = (mesh(), mesh(), mesh());
    if car.cab() {
        face(&body, &glass, near);
    } else {
        connection(&body, -1., car.end(), near);
    }
    connection(&body, 1., car.end(), near);
    for s in SIDES {
        shell(&body, &glass, car, s, near);
        if near {
            markings(&body, &text, car, s);
        }
    }
    if near {
        cabin(&body, car);
    }
    underside(&body, car, near);
    roof(&body, car, near);
    Shapes::pack(body, glass, text)
}

fn attach(model: &mut Model, list: &mut Vec<usize>, shapes: &Shapes, node: usize, tail: bool) {
    let paint = BODY[tail as usize];
    for (g, material) in [(&shapes.body, paint), (&shapes.glass, WINDOW), (&shapes.text, LABEL)] {
        if g.indices.is_empty() {
            continue;
        }
        let mut draw = Draw::new(Shape::Coach(g.clone()), material);
        (draw.node, draw.visible, draw.receive_shadow) = (node, false, true);
        draw.cast_shadow = material == paint;
        list.push(model.push(draw));
    }
}

pub(super) fn make(kit: &Surfaces) -> Detail {
    fittings(kit);
    consist()
}

fn consist() -> Detail {
    let mut model = Model::default();
    // 기존 먼 모형과 동일한 마디 1..6을 먼저 만든 뒤 뒤집힘과 출입문을 자식으로 잇는다.
    for _ in 0..6 {
        model.node(0, Matrix4::new());
    }
    let leaves = [false, true].map(|reverse| SIDES.map(|s| [true, false].map(|near| leaf(s, reverse, near))));
    let mut cars = Vec::with_capacity(6);
    for number in 1..=6 {
        let spec = Coach { number };
        let turned = spec.turned();
        let mut car = Car { turned, ..Car::default() };
        let node = if turned {
            model.node(number, posed(v3(0., 0., 0.), Euler::new(0., js::PI, 0.)))
        } else {
            number
        };
        attach(&mut model, &mut car.near, &coach(spec, true), node, turned);
        attach(&mut model, &mut car.middle, &coach(spec, false), node, turned);
        let d = spec.door();
        let reverse = d > 0.;
        let home = if reverse {
            posed(v3(0., 4., d), Euler::new(js::PI, 0., 0.))
        } else {
            posed(v3(0., 0., d), Euler::new(0., 0., 0.))
        };
        car.leaves = Some([0, 1].map(|slot| {
            let hinge = model.node(node, home);
            let [near, mid] = &leaves[reverse as usize][slot];
            // 서로 다른 그리기 번호를 써야 한 단계의 숨김이 다른 단계를 덮어쓰지 않는다.
            attach(&mut model, &mut car.near, near, hinge, turned);
            attach(&mut model, &mut car.middle, mid, hinge, turned);
            (hinge, home)
        }));
        cars.push(car);
    }
    Detail { model, cars }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::HashMap, sync::Arc};

    #[test]
    fn openings_seats_and_formation() {
        let lengths = crate::train::intercity::intercity_lengths(super::super::IntercityKind::Itx);
        assert_eq!(lengths.len(), 6);
        assert_eq!(lengths.iter().sum::<f64>(), 143.);
        for (i, len) in lengths.iter().enumerate() {
            let car = Coach { number: i + 1 };
            assert_eq!(*len, 2. * car.half());
            let windows = car.windows();
            assert_eq!(windows.len(), [8, 10, 7, 8, 10, 8][i]);
            assert!(windows.windows(2).all(|w| w[0].1 < w[1].0));
            for (lo, hi) in windows {
                assert!(lo > car.start() && hi < car.end());
                assert!(hi < car.door() - DOOR / 2. || lo > car.door() + DOOR / 2.);
            }
            let count: usize = (0..car.rows()).map(|r| SIDES.iter().filter(|s| car.pair(r, **s)).count() * 2).sum();
            assert_eq!(count, [58, 74, 46, 62, 74, 58][i]);
        }
    }

    #[test]
    fn train_fits_and_leaves_slide_towards_cabin() {
        let set = consist();
        assert_eq!(set.cars.len(), 6);
        let mut bytes = HashMap::new();
        for (i, car) in set.cars.iter().enumerate() {
            let spec = Coach { number: i + 1 };
            assert_eq!(set.model.nodes[i + 1].parent, Some(0));
            assert_eq!(car.turned, i >= 3);
            assert!(car.near.iter().all(|d| !car.middle.contains(d)));
            let shut = car.doors([0., 0.]).unwrap();
            for slot in 0..2 {
                let mut open = [0.; 2];
                open[if spec.turned() { 1 - slot } else { slot }] = 1.;
                let slide = car.doors(open).unwrap();
                let a = shut[slot].1.elements;
                let b = slide[slot].1.elements;
                assert!((a[14] - spec.door()).abs() < 1e-6);
                assert!((b[14] - a[14] + spec.door().signum() * 0.97).abs() < 1e-6);
                assert!((b[12] - a[12] - SIDES[slot] * 0.075).abs() < 1e-6);
                assert!(b[14].abs() + DOOR * 0.5 < spec.end());
                assert_eq!(shut[1 - slot].1.elements, slide[1 - slot].1.elements);
            }
            for (list, limit) in [(&car.near, 170_000), (&car.middle, 9_000)] {
                let mut tris = 0;
                for &d in list {
                    let draw = &set.model.draws[d];
                    assert!(!draw.visible);
                    let Shape::Coach(g) = &draw.shape else { panic!() };
                    tris += g.indices.len() / 3;
                    bytes.insert(
                        Arc::as_ptr(g),
                        g.vertices.len() * std::mem::size_of::<crate::model::CoachVertex>() + g.indices.len() * 4,
                    );
                    assert!(g.vertices.iter().all(|v| v.position.iter().all(|n| n.is_finite())));
                    let b = draw.shape.bounding_box();
                    assert!(b.min.y > -0.05 && b.max.y < 4.75, "{i} {b:?}");
                    assert!(b.min.x > -1.68 && b.max.x < 1.68, "{i} {b:?}");
                    assert!(b.min.z >= -spec.half() - 0.005 && b.max.z <= spec.half() + 0.005, "{i} {b:?}");
                }
                println!("{}호차 {tris} triangles", spec.number);
                assert!(tris < limit, "car {i} {tris}/{limit}");
            }
        }
        let total = bytes.values().sum::<usize>();
        println!("ITX {total} bytes");
        assert!(total < 40_000_000, "{total}");
    }
}

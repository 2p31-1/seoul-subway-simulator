//! 시내 간선·지선과 광역 좌석형. +Z 전방, -X 승객 출입면, 도로 y=0, 단위 m.
//! 저상 기준 치수는 https://www.hyundai.com/kr/ko/c/products/bus/elec-city 의
//! 폭 2.49, 높이 3.40, 축거 5.40에 맞췄다. 차체 길이는 기존 교통 점유 범위에 맞춘다.
//! https://www.etnews.com/20220418000180 및 발산역 사진의 출입구·기기함 위치 참고.
//! 고상형의 앞문 하나와 차축 위치는 광명 운행 차량 사진, 지붕은 당산 사진을 참고했다.
//! https://cm.asiae.co.kr/en/article/2025073110571978504
//! https://mediahub.seoul.go.kr/archives/2012136
//! 별도 차종의 창 분할, 차축과 덮개 치수는 실측값이 아닌 도로용 근사다.
use super::*;

const BASE: f64 = 1.19;
const END: f64 = 5.43;
const PAPER: i32 = 0xf2f2ed;
const EDGE: i32 = 0x0e1920;

struct Coach {
    kind: Bus,
    paint: i32,
    half: f64,
    rear: f64,
    front: f64,
    tire: f64,
    sill: f64,
    eave: f64,
    rake: f64,
    roof: f64,
    height: f64,
    // 외곽 문틀의 양끝. 승객 쪽 뒷문부터.
    doors: &'static [[f64; 2]],
    // 유리창 양 끝의 z 좌표. 출입구 쪽은 문틀 자리를 비운다.
    curb: &'static [[f64; 2]],
    street: &'static [[f64; 2]],
}

fn coach(kind: Bus) -> Coach {
    match kind {
        Bus::Blue => Coach {
            kind,
            paint: 0x185ec1,
            half: 1.245,
            rear: -2.91,
            front: 2.49,
            tire: 0.478,
            sill: 1.32,
            eave: 2.86,
            rake: 0.128,
            roof: 3.065,
            height: 3.40,
            doors: &[[-0.63, 0.75], [3.81, 5.125]],
            curb: &[[-5.16, -3.97], [-3.88, -2.29], [-2.20, -0.72], [0.84, 2.18], [2.27, 3.72]],
            street: &[
                [-5.16, -3.97],
                [-3.88, -2.29],
                [-2.20, -0.72],
                [-0.63, 0.75],
                [0.84, 2.18],
                [2.27, 3.72],
                [3.81, 5.13],
            ],
        },
        Bus::Green => Coach {
            kind,
            paint: 0x5eb430,
            half: 1.233,
            rear: -2.94,
            front: 2.58,
            tire: 0.479,
            sill: 1.398,
            eave: 2.79,
            rake: 0.069,
            roof: 3.00,
            height: 3.23,
            doors: &[[-0.94, 0.36], [3.94, 5.16]],
            curb: &[[-5.10, -3.79], [-3.72, -2.37], [-2.30, -1.04], [0.46, 2.19], [2.27, 3.84]],
            street: &[
                [-5.10, -3.79],
                [-3.72, -2.37],
                [-2.30, -1.04],
                [-0.96, 0.38],
                [0.46, 2.19],
                [2.27, 3.84],
                [3.94, 5.15],
            ],
        },
        // 서울 적색차에는 중문형도 있다. 여기서는 고상 앞문 한 곳인 광역 좌석형을 선택한다.
        // 적백 전두부와 지붕 팬은 당산 경유 경기 광역 사진의 조합이다.
        Bus::Red => Coach {
            kind,
            paint: 0xc73443,
            half: 1.245,
            rear: -2.67,
            front: 3.14,
            tire: 0.49,
            sill: 1.678,
            eave: 2.986,
            rake: 0.214,
            roof: 3.19,
            height: 3.39,
            doors: &[[4.205, 5.048]],
            curb: &[[-5.06, -3.23], [-3.17, -1.49], [-1.43, 0.26], [0.32, 1.99], [2.05, 4.10]],
            street: &[
                [-5.06, -3.23],
                [-3.17, -1.49],
                [-1.43, 0.26],
                [0.32, 1.99],
                [2.05, 3.85],
                [3.93, 5.00],
            ],
        },
    }
}

impl Coach {
    fn nose(&self, y: f64) -> f64 {
        END - self.rake * ((y - BASE) / (self.eave - BASE)).clamp(0., 1.)
    }

    fn lower(&self) -> i32 {
        if self.kind == Bus::Red { PAPER } else { self.paint }
    }
}

pub(super) fn build(kit: &RoadKit, kind: Bus, distant: bool, route: Option<&str>) {
    let c = coach(kind);
    let w = c.half;
    let outer = w - 0.014;
    let floor = [
        [0.305, w, -5.36, 5.354, 0.18, 0.11],
        [c.tire, w, -END, END, 0.16, 0.08],
        [BASE, w, -END, END, 0.16, 0.08],
    ];
    common::arched_body(
        kit,
        distant,
        c.lower(),
        &floor,
        &[[c.rear, c.tire, outer - 0.594], [c.front, c.tire, outer - 0.299]],
    );
    wheels::axle(kit, distant, c.rear, c.tire, outer, 0.275, wheels::WheelKind::Dual);
    wheels::axle(kit, distant, c.front, c.tire, outer, 0.275, wheels::WheelKind::Steel);

    // 사면의 유리와 전광판은 같은 경사를 따른다. 어깨와 지붕의 절단면을 포개지 않는다.
    common::body(
        kit,
        distant,
        TRIM,
        &[
            [BASE - 0.006, w - 0.001, -END + 0.001, END - 0.001, 0.16, 0.08],
            [c.eave, w, -END, END - c.rake, 0.16, 0.11],
        ],
    );
    roof(kit, &c, distant);
    let number = route.filter(|v| matches!(v.len(), 3 | 4) && v.bytes().all(|b| b.is_ascii_digit()));
    for s in [-1., 1.] {
        flank(kit, &c, distant, s, number);
    }
    for &[a, b] in c.doors {
        door(kit, &c, distant, a, b);
    }
    ends(kit, &c, distant, number);
}

// 유리와 전광판은 기존 단일 도로 재질의 UV 칸을 쓴다. 차종에 붙는 고정 노선은 없다.
#[allow(clippy::too_many_arguments)]
fn blind(kit: &RoadKit, c: &Coach, distant: bool, number: Option<&str>, face: f64, z: f64, y: f64, width: f64, h: f64) {
    kit_macros!(kit);
    let front = face > 5.;
    // Across, from and to in height, colour, light and tile.
    let cell = |x: f64, w: f64, y: f64, h: f64, col: i32, light: f64, tile: f64| {
        if front {
            let p = |x, y| [x, y, c.nose(y) + if distant { 0.05 } else { 0.021 }];
            let (l, r) = (x - w * 0.5, x + w * 0.5);
            panel!(p(l, y), p(r, y), p(r, y + h), p(l, y + h), col, light, tile);
        } else if face < -5. {
            end!(face, -x, y, w, h, col, light, tile);
        } else {
            side!(face, z - face.signum() * x, y, w, h, col, light, tile);
        }
    };
    if distant {
        // The letters run together: a bright number and dimmer stops, for any route.
        if c.kind != Bus::Red {
            let long = if width > 1.2 { 0.62 } else { 0. };
            let digits = 0.62 * h * 2.2;
            cell(-0.5 * long * width, digits, y + 0.2 * h, 0.6 * h, 0x8a9a55, 0.55, 0.);
            if long > 0. {
                cell(0.19 * width, 0.44 * width, y + 0.27 * h, 0.46 * h, 0x6f683c, 0.4, 0.);
            }
        }
        return;
    }
    let draw = |x: f64, w: f64, tile: f64, light: f64| cell(x, w, y, h, 0xffffff, light, tile);
    let Some(digits) = number else {
        if c.kind != Bus::Red {
            draw(0., width, 2., 0.61);
        }
        return;
    };
    let stops = if front { endpoint(digits) } else { None };
    let step = (h * 0.73).min(width / digits.len() as f64);
    let len = step * digits.len() as f64;
    let start = -0.5 * if stops.is_some() { width } else { len };
    for (i, d) in digits.bytes().enumerate() {
        draw(start + (i as f64 + 0.5) * step, step, 32. + (d - b'0') as f64, 1.34);
    }
    if let Some(index) = stops {
        draw(0.5 * len, width - len, 42. + index, 0.93);
    }
}

fn roof(kit: &RoadKit, c: &Coach, distant: bool) {
    kit_macros!(kit);
    let red = c.kind == Bus::Red;
    let (w, h) = (c.half, c.roof);
    let nose = END - c.rake;
    common::body(
        kit,
        distant,
        if red { PAPER } else { c.paint },
        &[
            [c.eave - 0.009, w - 0.005, -END + 0.01, nose - 0.012, 0.163, 0.114],
            [h - 0.069, w - 0.023, -END + 0.062, nose - 0.083, 0.194, 0.15],
            [h, w - 0.123, -END + 0.156, nose - 0.191, 0.214, 0.189],
        ],
    );
    for s in [-1., 1.] {
        side!(
            (w + 0.001) * s,
            -0.021,
            c.eave - 0.017,
            10.05 - c.rake,
            0.082,
            if red { c.paint } else { CHROME }
        );
    }
    if red {
        // 당산 사례의 운전실 위 붉은 지붕, 뒤로 이어지는 흰 부분과 앞쪽 냉방기.
        common::body(
            kit,
            distant,
            c.paint,
            &[
                [c.eave + 0.02, w - 0.007, 3.334, nose - 0.006, 0.179, 0.041],
                [h + 0.007, w - 0.104, 3.38, nose - 0.174, 0.215, 0.054],
            ],
        );
    }
    let (z, length, width, count) = match c.kind {
        Bus::Blue => (-0.36, 8.81, 2.085, 4),
        Bus::Green => (0.18, 4.06, 1.816, 3),
        Bus::Red => (2.20, 2.92, 1.756, 5),
    };
    let top = c.height - if distant { 0. } else { 0.002 };
    // 모서리를 접어 올린 전지·냉방기 덮개. 멀리서는 긴 외피만 남긴다.
    let back = z - length * 0.5;
    let front = z + length * 0.5;
    let half = width * 0.5;
    common::body(
        kit,
        distant,
        if c.kind == Bus::Blue { 0xd6e1e7 } else { 0xe1e4df },
        &[
            [h - 0.012, half, back, front, 0.143, 0.146],
            [top, half - 0.063, back + 0.139, front - 0.17, 0.196, 0.19],
        ],
    );
    if distant {
        return;
    }
    for s in [-1., 1.] {
        for bay in 0..3 {
            let center = z - 0.264 * length + bay as f64 * length * 0.264;
            let p = |a: f64, t: f64| {
                [
                    s * (half - 0.063 * t + 0.004),
                    h - 0.012 + t * (top - h + 0.012),
                    center + a * length,
                ]
            };
            common::quad(
                kit,
                0x4b5964,
                [p(-0.11, 0.19), p(0.11, 0.19), p(0.11, 0.72), p(-0.11, 0.72)],
                [s, 0., 0.],
            );
            for n in 0..7 {
                let v = -0.10 + n as f64 * 0.032;
                let l = |a, t| {
                    let [x, y, z] = p(a, t);
                    [x + 0.003 * s, y, z]
                };
                common::quad(
                    kit,
                    CHROME,
                    [l(v, 0.19), l(v + 0.006, 0.19), l(v + 0.012, 0.72), l(v + 0.006, 0.72)],
                    [s, 0., 0.],
                );
            }
        }
    }
    let center = if c.kind == Bus::Blue { 0.74 } else { z };
    let y = top + 0.002;
    for i in 0..count {
        let f = center + (i as f64 - (count - 1) as f64 * 0.5) * 0.46;
        let at = |a: f64, r: f64, dy: f64| [a.cos() * r, y + dy, f + a.sin() * r];
        for j in 0..12 {
            let a = j as f64 * std::f64::consts::TAU / 12.;
            let b = a + std::f64::consts::TAU / 12.;
            panel!(at(a, 0.193, 0.), at(b, 0.193, 0.), at(b, 0.211, 0.), at(a, 0.211, 0.), CHROME);
            panel!(
                at(a, 0.042, 0.),
                at(b, 0.042, 0.),
                at(b, 0.193, 0.),
                at(a, 0.193, 0.),
                if j % 2 == 0 { TRIM } else { 0x46515c }
            );
        }
        panel!(
            [-0.042, y - 0.001, f - 0.042],
            [-0.042, y - 0.001, f + 0.042],
            [0.042, y - 0.001, f + 0.042],
            [0.042, y - 0.001, f - 0.042],
            0x65717c
        );
    }
    for j in 0..11 {
        let x = (j as f64 - 5.) * 0.076;
        let p = |x, t: f64| [x, h - 0.012 + (top - h + 0.012) * t, back - 0.005 + 0.139 * t];
        panel!(p(x + 0.019, 0.23), p(x - 0.019, 0.23), p(x - 0.019, 0.77), p(x + 0.019, 0.77), TRIM);
    }
}

fn flank(kit: &RoadKit, c: &Coach, distant: bool, s: f64, number: Option<&str>) {
    kit_macros!(kit);
    let red = c.kind == Bus::Red;
    let blue = c.kind == Bus::Blue;
    let x = |d: f64| s * (c.half + d);
    let upper = c.eave - 0.112;
    let windows = if s < 0. { c.curb } else { c.street };
    // 창 아래 허리선. 후방 차축 뒤 환기구까지 도색을 이어 준다.
    side!(x(0.003), -0.03, 1.111, 10.32, c.sill - 1.157, c.paint);
    let glass = if red {
        0xaec1c6
    } else if blue {
        0xb5cdd4
    } else {
        0xb3cec1
    };
    let board = if red { 3.197 } else { 3.01 };
    if distant {
        // The same panes as nearby, so that a lit bus stays lit at night.
        for (i, &[a, b]) in windows.iter().enumerate() {
            let driver = s > 0. && i + 1 == windows.len();
            side!(x(0.012), (a + b) * 0.5, c.sill, b - a, upper - c.sill, glass, 0., if red || driver { 10. } else { 9. });
        }
        if !red {
            side!(x(0.03), board, upper - 0.438, 1.117, 0.417, 0x101817);
            blind(kit, c, true, number, x(0.05), board, upper - 0.405, 1.046, 0.337);
        }
    } else {
        for (i, &[a, b]) in windows.iter().enumerate() {
            let z = (a + b) * 0.5;
            let span = b - a;
            let driver = s > 0. && i + 1 == windows.len();
            let sill = if driver { 1.227 } else { c.sill };
            let h = upper - sill;
            // 9번은 손잡이·봉·좌석이 비치는 입석창, 10번은 좌석 등받이가 보이는 광역창.
            // 운전석 유리에서는 봉과 출입용 그림을 제외한다.
            side!(x(0.007), z, sill, span, h, glass, 0., if red || driver { 10. } else { 9. });
            side!(x(0.009), z, sill - 0.025, span + 0.013, 0.026, EDGE);
            side!(x(0.009), a - 0.013, sill, 0.026, h, EDGE);
            side!(x(0.009), b + 0.013, sill, 0.026, h, EDGE);
            if red && !driver {
                // 좌석창 안쪽 커튼과 한 줄에 두 좌석씩 비치는 머리받침.
                for j in 0..3 {
                    side!(
                        x(0.011),
                        a + 0.031 + 0.024 * j as f64,
                        sill + 0.017,
                        0.024,
                        h - 0.034,
                        if j == 1 { 0x495455 } else { 0x39454b }
                    );
                }
                for offset in [0.31, 0.72] {
                    let p = a + span * offset;
                    let at = |d: f64, t: f64| [x(0.012), sill + t, p - d * s];
                    panel!(at(-0.148, 0.015), at(0.148, 0.015), at(0.121, 0.251), at(-0.115, 0.251), 0x202d35);
                    panel!(at(-0.115, 0.251), at(0.121, 0.251), at(0.106, 0.287), at(-0.102, 0.287), 0x52636a);
                }
            } else {
                let y = upper - if blue { 0.352 } else { 0.411 };
                side!(x(0.011), z, y, span, 0.037, EDGE);
                side!(x(0.011), z, y + 0.037, 0.037, upper - y - 0.037, TRIM);
                side!(x(0.012), z + span * 0.088, y + 0.007, 0.112, 0.008, CHROME);
            }
        }
        // 문짝과 겹치지 않는 전축 위 행선 표시.
        let y = upper - 0.438;
        side!(x(0.016), board, y, 1.117, 0.417, 0x101817);
        blind(kit, c, false, number, x(0.02), board, y + 0.033, 1.046, 0.337);
        if red {
            // 높은 바닥 아래 개별 수하물 도어와 작은 손잡이.
            for [a, b] in [[-1.92, -0.51], [-0.46, 0.96], [1.01, 2.40]] {
                let z = (a + b) * 0.5;
                side!(x(0.004), z, 0.43, b - a, 0.593, 0x9da3a7);
                side!(x(0.007), z, 0.442, b - a - 0.026, 0.57, PAPER);
                side!(x(0.011), z, 0.891, 0.166, 0.045, TRIM);
                side!(x(0.013), z, 0.922, 0.126, 0.01, CHROME);
            }
        } else {
            let [a, b] = c.doors[0];
            for z in [c.rear + 0.65, a - 0.116, b + 0.123, c.front - 0.675] {
                side!(x(0.006), z, 0.353, 0.013, 0.717, 0x36434d);
            }
            // 무상표 저상·친환경 안내. 출입구와 휠아치 안쪽에는 붙이지 않는다.
            side!(x(0.011), -3.25, 1.065, 2.53, 0.192, 0xffffff, 0., if blue { 3. } else { 4. });
        }
        let aft = -4.603;
        for offset in [-0.326, 0.326] {
            side!(x(0.005), aft + offset, 0.451, 0.594, 0.476, EDGE);
            for j in 0..6 {
                side!(x(0.009), aft + offset, 0.486 + j as f64 * 0.073, 0.55, 0.023, 0x45535c);
            }
        }
        for z in [-5.108, c.rear + 0.633, c.front - 0.642, c.front + 0.794] {
            side!(x(0.014), z, 0.574, 0.131, 0.053, 0xf5a631, 0.63);
        }
    }
    // 연속 몰딩이 휠하우스를 가로질러 바퀴를 덮지 않도록 축 사이에서만 잇는다.
    if !distant {
        for [a, b] in [[-5.24, c.rear - 0.57], [c.rear + 0.57, c.front - 0.57], [c.front + 0.57, 5.12]] {
            side!(x(0.008), (a + b) * 0.5, 0.33, b - a, 0.064, TRIM);
        }
    }
}

fn door(kit: &RoadKit, c: &Coach, distant: bool, a: f64, b: f64) {
    kit_macros!(kit);
    let red = c.kind == Bus::Red;
    let front = a > 0.;
    let sliding = c.kind == Bus::Green && !front;
    let center = (a + b) * 0.5;
    let width = b - a;
    let top = c.eave - 0.044;
    let x = |d: f64| -c.half - 0.018 - d;
    side!(x(0.), center, 0.317, width, top - 0.317, EDGE);
    if red || sliding {
        // 높은 계단이 통유리 아래로 비치는 단일 앞문 / 지선의 차체색 미닫이 중문.
        side!(x(0.003), center, 0.359, width - 0.082, top - 0.423, c.paint);
        let base = if red { 0.643 } else { c.sill + 0.058 };
        let h = top - base - 0.226;
        side!(x(0.006), center, base, width - 0.246, h, TRIM);
        side!(
            x(0.009),
            center,
            base + 0.038,
            width - 0.327,
            h - 0.076,
            0x9cb6bc,
            0.,
            10.
        );
        if !distant && red {
            for j in 0..3 {
                let rise = 0.716 + 0.177 * j as f64;
                side!(x(0.012), center, rise, width - 0.33, 0.117, 0x28363c);
                side!(x(0.013), center, rise + 0.115, width - 0.33, 0.018, 0xb5a157);
            }
            side!(x(0.014), center - 0.242, 0.763, 0.027, 1.103, 0xdbc070);
        }
    } else {
        for s in [-1., 1.] {
            let z = center + s * width * 0.235;
            let w = width * 0.426;
            side!(x(0.004), z, 0.544, w, top - 0.765, WINDOW);
            if !distant {
                side!(x(0.008), z, 1.569, w, 0.046, RUBBER);
                side!(x(0.011), z + s * 0.129, 0.636, 0.029, 0.993, 0xf2b932);
                side!(x(0.012), z - s * 0.157, 1.568, 0.102, 0.069, 0x9ca9ae);
            }
        }
    }
    if distant {
        return;
    }
    for p in [a + 0.035, b - 0.035] {
        side!(x(0.011), p, 0.438, 0.017, top - 0.478, 0x51616b);
    }
    side!(x(0.013), center, 0.343, width - 0.091, 0.054, CHROME);
    side!(x(0.014), center, 0.391, width - 0.105, 0.039, 0xeab638);
    side!(
        x(0.015),
        center,
        top - 0.192,
        0.535,
        0.116,
        0xffffff,
        0.11,
        if front { 23. } else { 6. }
    );
}

fn ends(kit: &RoadKit, c: &Coach, distant: bool, number: Option<&str>) {
    kit_macros!(kit);
    let red = c.kind == Bus::Red;
    let green = c.kind == Bus::Green;
    let deck = c.eave - 0.413;
    let glass = |x, y, d| [x, y, c.nose(y) + d];
    let half = if green { 1.035 } else { 1.067 };
    panel!(
        glass(-half, 1.209, 0.008),
        glass(half, 1.209, 0.008),
        glass(1.02, deck, 0.008),
        glass(-1.02, deck, 0.008),
        0xffffff,
        0.,
        8.
    );
    let band = |x: f64, w: f64, y: f64, h: f64, col| {
        let (l, r) = (x - 0.5 * w, x + 0.5 * w);
        panel!(
            glass(l, y, 0.015),
            glass(r, y, 0.015),
            glass(r, y + h, 0.015),
            glass(l, y + h, 0.015),
            col
        );
    };
    band(0., 2.06, deck, 0.34, EDGE);
    end!(-5.435, 0., 1.217, 2.196, 0.352, c.paint);
    let rear = if red { 1.968 } else { 1.573 };
    if red {
        end!(-5.435, 0., 1.569, 2.196, rear - 1.569, c.paint);
        band(0., 0.033, 1.209, deck - 1.209, EDGE);
    }
    end!(
        -5.438,
        0.,
        rear,
        2.079,
        c.eave - rear - 0.115,
        if red { 0xaec1c6 } else { WINDOW },
        0.,
        if red { 10. } else { 0. }
    );
    end!(-5.443, 0., deck - 0.084, 1.607, 0.349, EDGE);
    blind(kit, c, distant, number, END, 0., deck + 0.018, 2.003, 0.303);
    blind(kit, c, distant, number, if distant { -5.47 } else { -5.448 }, 0., deck - 0.066, 1.565, 0.311);
    if !distant {
        end!(-5.438, 0., 0.753, 1.791, 0.373, 0x141c22, 0., 18.);
        for j in 0..5 {
            end!(-5.443, 0., 0.779 + j as f64 * 0.071, 1.79, 0.026, c.lower());
        }
        end!(-5.434, 0., 0.474, 2.187, 0.032, RUBBER);
        end!(-5.442, 0., c.eave - 0.074, 0.552, 0.041, 0xc52a26, 0.63);
        end!(5.435, 0., 0.81, 1.31, 0.097, EDGE);
        end!(5.439, 0., 0.883, 1.04, 0.018, CHROME);
        if !red {
            end!(5.437, 0., 0.983, 0.807, 0.131, 0xffffff, 0., if green { 15. } else { 14. });
        }
    }
    if red {
        end!(5.435, 0., 1.048, 2.14, 0.141, c.paint);
    }
    for s in [-1., 1.] {
        let p = |x: f64, y: f64| [s * x, y, 5.437];
        let lens = if red {
            0.862
        } else if green {
            0.741
        } else {
            0.695
        };
        let w = if green { 0.252 } else { 0.296 };
        let h = if green { 0.277 } else { 0.134 };
        if !distant {
            let next = if red { 0.998 } else { 0.93 };
            common::quad(
                kit,
                EDGE,
                [p(0.686, lens - h * 0.63), p(1.076, 0.505), p(1.066, next), p(0.714, lens + 0.086)],
                [0., 0., 1.],
            );
            end!(5.444, 0.976 * s, 0.515, 0.109, 0.061, 0xfff3db, 0.79);
            end!(5.445, 1.038 * s, lens + 0.062, 0.066, 0.057, 0xf8a037, 0.67);
            end!(-5.442, 1.08 * s, 1.147, 0.124, 0.045, 0xffa53a, 0.54);
            end!(-5.442, 0.946 * s, c.eave - 0.075, 0.148, 0.055, 0xe03227, 0.77);
            // 각 와이퍼의 두 팔은 앞창의 경사를 따라가며 전광판 밑에서 끝난다.
            let wiper = |x: f64, y, d| glass(x * s, y, d);
            let arm = if red { 1.527 } else { 1.915 };
            let top = if red { 1.613 } else { 2.213 };
            common::quad(
                kit,
                RUBBER,
                [
                    wiper(0.865, 1.177, 0.015),
                    wiper(0.889, 1.202, 0.015),
                    wiper(0.282, arm + 0.032, 0.015),
                    wiper(0.264, arm, 0.015),
                ],
                [0., 0., 1.],
            );
            common::quad(
                kit,
                EDGE,
                [
                    wiper(0.458, 2. * arm - top, 0.018),
                    wiper(0.478, 2. * arm - top + 0.022, 0.018),
                    wiper(0.088, top + 0.021, 0.018),
                    wiper(0.068, top, 0.018),
                ],
                [0., 0., 1.],
            );
            let y = c.eave - 0.05;
            end!(c.nose(y) + 0.009, s * 0.95, y, 0.122, 0.038, 0xf5bf67, 0.61);
        }
        parts::head(kit, distant, [s * 0.887, lens, 5.449], w, h);
        parts::tail(kit, distant, [s * 1.08, 0.89, -5.449], 0.13, 0.49);
        parts::mirror_painted(kit, distant, [s * 1.338, 2.43, 5.045], [0.156, 0.429, 0.13], TRIM);
        parts::plate(kit, distant, [0., 0.619, s * 5.439], 12.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doors_clear_arch_lips_and_curb_windows() {
        for kind in Bus::ALL {
            let c = coach(kind);
            assert_eq!(c.doors.len(), if kind == Bus::Red { 1 } else { 2 });
            for &[a, b] in c.doors {
                assert!(a < b && b <= c.nose(c.eave) - 0.16);
                assert!(c.curb.iter().all(|&[lo, hi]| hi + 0.026 < a || lo - 0.026 > b));
                for axle in [c.front, c.rear] {
                    let margin = c.tire + 0.045 + 0.015;
                    assert!(axle + margin < a || axle - margin > b);
                }
            }
            assert!(c.doors.last().unwrap()[0] > c.front);
        }
    }

    #[test]
    fn upper_shell_ring_caps_and_curb_normals() {
        for kind in Bus::ALL {
            let c = coach(kind);
            for distant in [false, true] {
                let mesh = bus_body(kind, distant, None);
                let at = |a: f64, b: f64| (a - b).abs() < 0.00001;
                let mut ring = Vec::new();
                let mut caps = [0; 3];
                let mut doors = 0;
                // Panels share vertices, two triangles for each.
                for t in mesh.indices.chunks_exact(6) {
                    let q = [t[0], t[1], t[2], t[5]].map(|i| mesh.vertices[i as usize]);
                    let (low, high) = (BASE - 0.006, c.eave);
                    if q[..2].iter().all(|v| at(v.p().y, low)) && q[2..].iter().all(|v| at(v.p().y, high)) {
                        assert!(q.iter().all(|v| v.n().x * v.p().x + v.n().z * v.p().z > 0.9));
                        ring.push(([q[0].position, q[3].position], [q[1].position, q[2].position]));
                    }
                    for (i, y) in [low, high, c.height].into_iter().enumerate() {
                        if q.iter().all(|v| at(v.p().y, y)) {
                            let sign = if i == 0 { -1. } else { 1. };
                            // The light runs on over the folds beside a cap.
                            assert!(q.iter().all(|v| v.n().y * sign > 0.5));
                            caps[i] += 1;
                        }
                    }
                    if at(q[0].p().y, 0.317) && at(q[3].p().y, c.eave - 0.044) {
                        assert!(q.iter().all(|v| v.n().x < -0.99 && v.p().x < -c.half));
                        doors += 1;
                    }
                }
                assert_eq!(doors, c.doors.len());
                assert_eq!(ring.len(), if distant { 4 } else { 16 });
                // 한 단면의 모든 위·아래 모서리 쌍이 같은 방향으로 정확히 한 번씩 이어진다.
                for (_, end) in &ring {
                    assert_eq!(ring.iter().filter(|(start, _)| start == end).count(), 1);
                }
                assert!(caps.into_iter().all(|faces| faces > 0));
            }
        }
    }
}

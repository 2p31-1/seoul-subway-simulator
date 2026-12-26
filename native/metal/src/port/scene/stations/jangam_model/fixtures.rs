//! 2026년 10월 말 장암 임시 승강장. 도봉산 쪽이 +t, 차량기지 쪽이 +x.
//! 난간 안에서 역명판을 보면 도봉산이 왼쪽이다. 본체와 점자블록, 안전문, 표지 글자는 별도로 둔다.
//! 판의 비례와 마감은 현장 사진을 따르고 기둥의 어느 칸에 놓을지는 사진에서 추정했다.
//! https://m.blog.naver.com/gtree5115/224459922924 (5·6·8·10)
//! https://m.blog.naver.com/digmon2001/224473517417 (5·8~14·69~71)
use super::*;

const SILVER: u32 = 0xc7cac9;
const SHADE: u32 = 0x858d91;
const FRAME: u32 = 0x24262b;
const NAME: u32 = 0x45484d;
const WAY: u32 = 0x303036;
const EXIT: u32 = 0xe2a42e;
const DISPLAY: u32 = 0x111722;
const TOP: f64 = 1.88;
const MID: f64 = 1.126;
const LOW: f64 = 0.08;
const INSET: f64 = 0.07;
const PITCH: f64 = 0.224;

fn post(s: &Site<'_>, t: f64, x: f64, half: f64) {
    s.part(Mat::STEEL, t - half, t + half, x - half, x + half, s.f, s.f + TOP, SILVER);
}

// 개구부 양쪽 가로대는 공용 곡선의 현을 따라 잇는다. 세로살을 두 면으로 접어
// 난간을 따라 걸을 때도 가느다란 반사면이 보이게 한다.
fn rail(s: &Site<'_>, t: f64, u: f64) {
    let x = s.back - INSET;
    let len = u - t;
    if len < 0.08 {
        return;
    }
    let at = |a: f64, b: f64, y: f64| [t + a, x + b, s.f + y];
    let strip = |a: f64, b: f64, c: f64, d: f64, h0: f64, h1: f64, color| {
        s.sheet(Mat::STEEL, [at(a, b, h0), at(c, d, h0), at(c, d, h1), at(a, b, h1)], color);
    };
    if s.near {
        s.bar(Mat::CHROME, at(0., 0., TOP), at(len, 0., TOP), 0., 0.06, SILVER);
        for (h, r) in [(MID, 0.022), (LOW, 0.017)] {
            s.part(Mat::STEEL, t, u, x - r, x + r, s.f + h - r, s.f + h + r, SILVER);
        }
    } else {
        for (h, r) in [(TOP, 0.033), (MID, 0.023), (LOW, 0.018)] {
            strip(0., 0., len, 0., h - r, h + r, SILVER);
        }
    }
    let count = (len / PITCH).round().max(1.) as usize;
    for j in 1..count {
        let a = j as f64 * len / count as f64;
        if s.near {
            strip(a - 0.011, 0.006, a, -0.01, LOW, TOP - 0.016, SILVER);
            strip(a, -0.01, a + 0.011, 0.006, LOW, TOP - 0.016, SHADE);
        } else if j % 3 == 1 {
            strip(a - 0.018, 0.013, a + 0.018, -0.013, LOW, TOP, SILVER);
        }
    }
}

fn fence(s: &Site<'_>) {
    let back = s.back - INSET;
    let (lo, hi) = (s.lo + 0.07, s.hi - 0.07);
    // 통로 쪽 끝기둥의 바깥 면은 정확히 개구부의 경계다. 통로 안의 난간은 계단 쪽에서 잇는다.
    for (a, b) in [(lo, s.entry - 0.04), (s.exit + 0.04, hi)] {
        if b <= a {
            continue;
        }
        rail(s, a, b);
        post(s, a, back, 0.04);
        post(s, b, back, 0.04);
        if s.near {
            for i in 0..s.bay_count() {
                let t = s.bay(i);
                if t > a + 0.22 && t < b - 0.22 {
                    post(s, t, back, 0.029);
                }
            }
        }
    }
}

const SEAT: f64 = 0.445;
const DEPTH: f64 = 0.474;
const REAR: f64 = 0.185;
const HALF_SEAT: f64 = 0.84;
const PAIR: f64 = 0.955;

fn bench(s: &Site<'_>, t: f64) {
    let front = s.back - REAR - DEPTH;
    let top = s.f + SEAT;
    let (a, b) = (t - HALF_SEAT, t + HALF_SEAT);
    let bottom = top - 0.096;
    if s.near {
        for (j, paint) in [0xc65d2b, 0xd37438, 0xd8793d, 0xc96730].into_iter().enumerate() {
            let x = front + j as f64 * (DEPTH + 0.005) / 4.;
            let crown = if j == 0 || j == 3 { 0.007 } else { 0. };
            s.part(Mat::PAINT, a, b, x, x + (DEPTH - 0.015) / 4., bottom, top - crown, paint);
        }
    } else {
        s.part(Mat::PAINT, a, b, front, front + DEPTH, bottom, top, 0xd16b31);
    }
    // 두 개의 ㄷ자 받침이 좌판 네 줄을 받친다. 좌판과 발 아래의 바닥이 모두 보인다.
    for u in [a + 0.18, b - 0.18] {
        let (x0, x1) = (front + 0.047, front + DEPTH - 0.047);
        if s.near {
            for (x, w) in [(x0, 0.035), (x1 - 0.035, 0.035)] {
                s.part(Mat::STEEL, u - 0.022, u + 0.022, x, x + w, s.f + 0.03, bottom - 0.019, SILVER);
            }
            s.part(Mat::STEEL, u - 0.023, u + 0.023, x0, x1, s.f, s.f + 0.03, SHADE);
            s.part(Mat::STEEL, u - 0.027, u + 0.027, x0, x1, bottom - 0.019, bottom, SHADE);
        } else {
            s.sheet(Mat::STEEL, [[u, x0, s.f], [u, x1, s.f], [u, x1, bottom], [u, x0, bottom]], SHADE);
        }
    }
}

// 뒷난간 가장자리의 표지. 승강장 쪽 글자 면의 왼쪽 아래가 첫 점이고 오른쪽이 -t다.
fn vertical(s: &Site<'_>, t: f64, x: f64, center: f64, [w, h]: [f64; 2], color: u32, sign: Option<Sign>) {
    let (a, b) = (t + 0.5 * w, t - 0.5 * w);
    let (lo, hi) = (s.f + center - 0.5 * h, s.f + center + 0.5 * h);
    let panel = [[a, x, lo], [b, x, lo], [b, x, hi], [a, x, hi]];
    s.sheet(Mat::BASE, panel, color);
    if let Some(kind) = sign {
        s.label(kind, panel);
    }
}

fn name_board(s: &Site<'_>, t: f64, exit: bool) {
    // 실물에서 난간 여섯 칸, 폭:높이 약 2:1. 역명판과 나가는 곳 안내판의 틀이 같다.
    let x = s.back - 0.155;
    let y = (MID + TOP) * 0.5;
    s.part(
        Mat::STEEL,
        t - 0.696,
        t + 0.696,
        x + 0.004,
        s.back - 0.066,
        s.f + y - 0.354,
        s.f + y + 0.354,
        SILVER,
    );
    if exit {
        vertical(s, t + 0.46, x, y, [0.44, 0.68], FRAME, Some(Sign::ExitNumber));
        vertical(s, t - 0.22, x, y, [0.92, 0.68], EXIT, Some(Sign::Exit));
    } else {
        vertical(s, t, x, y, [1.36, 0.68], NAME, Some(Sign::Station));
    }
}

fn directory(s: &Site<'_>, t: f64) {
    // 종합안내도의 남색 머리판과 개별 지도 네 장을 끼우는 금속틀.
    let x = s.back - 0.227;
    s.part(
        Mat::STEEL,
        t - 1.914,
        t + 1.914,
        x + 0.009,
        s.back - 0.114,
        s.f + 0.663,
        s.f + 2.063,
        SILVER,
    );
    vertical(s, t, x, 1.926, [3.78, 0.22], 0x292e50, Some(Sign::Directory));
    for (i, color) in [0xd4cfbd, 0xc1ccd2, 0xe0dfd4, 0xc3d1cf].into_iter().enumerate() {
        vertical(
            s,
            t + (1.5 - i as f64) * 0.95,
            x,
            1.248,
            [0.928, 1.109],
            color,
            Some(Sign::Map(i as u8)),
        );
    }
    for d in [-1., 1.] {
        let a = t + d * 1.72;
        s.part(
            Mat::STEEL,
            a - 0.025,
            a + 0.025,
            s.back - 0.166,
            s.back - 0.066,
            s.f + 0.81,
            s.f + TOP,
            SHADE,
        );
    }
}

fn emergency(s: &Site<'_>, t: f64) {
    // 사진에서 통로 부근에 보이는 적색 비상설비. 표찰 문구와 장비 종류는 미확인.
    let x = s.back - 0.358;
    s.part(Mat::PAINT, t - 0.125, t + 0.125, x, x + 0.207, s.f, s.f + 1.856, 0xb4312c);
    if s.near {
        vertical(s, t, x - 0.006, 1.58, [0.152, 0.13], 0xf3eade, Some(Sign::Emergency));
        vertical(s, t, x - 0.006, 1.193, [0.17, 0.242], 0x76342f, None);
        s.bar(Mat::STEEL, [t, x, s.f + 1.175], [t, x - 0.027, s.f + 1.175], 0., 0.067, SILVER);
        s.part(Mat::STEEL, t - 0.145, t + 0.145, x - 0.018, x + 0.23, s.f, s.f + 0.066, FRAME);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Board {
    Route,
    Exit,
    Monitor,
}

fn suspended(s: &Site<'_>, t: f64, kind: Board) {
    let x = (s.edge + s.back) * 0.5;
    let (w, h, mount, depth, paint) = match kind {
        Board::Route | Board::Exit => {
            let width = (s.back - s.edge - 1.4).clamp(0.9, 2.55);
            (width, width / 8.8, 2.93, 0.056, if kind == Board::Exit { EXIT } else { WAY })
        }
        Board::Monitor => (0.97, 0.706, 2.739, 0.084, DISPLAY),
    };
    let (left, right) = (x - 0.5 * w, x + 0.5 * w);
    let (bot, top) = (s.f + mount - 0.5 * h, s.f + mount + 0.5 * h);
    let border = if kind == Board::Monitor { 0.052 } else { 0.024 };
    s.part(
        Mat::BASE,
        t - depth,
        t + depth,
        left - border,
        right + border,
        bot - border,
        top + border,
        FRAME,
    );
    for d in [-1., 1.] {
        let u = t + d * (depth + 0.004);
        let (l, r) = if d < 0. { (left, right) } else { (right, left) };
        let panel = [[u, l, bot], [u, r, bot], [u, r, top], [u, l, top]];
        s.sheet(Mat::BASE, panel, paint);
        let sign = match kind {
            Board::Route => Sign::Direction,
            Board::Exit => Sign::Exit,
            Board::Monitor => Sign::Monitor,
        };
        s.label(sign, panel);
        let a = x + d * 0.34 * w;
        if s.near {
            s.part(Mat::STEEL, t - 0.02, t + 0.02, a - 0.018, a + 0.018, top + border, s.f + 3.3, SHADE);
        } else {
            s.sheet(
                Mat::STEEL,
                [
                    [t, a - 0.023, top + border],
                    [t, a + 0.023, top + border],
                    [t, a + 0.023, s.f + 3.3],
                    [t, a - 0.023, s.f + 3.3],
                ],
                SHADE,
            );
        }
    }
}

fn camera(s: &Site<'_>, t: f64, d: f64) {
    // 보에서 내려온 흰 ㄱ자 지지대와 승강장을 따라 보는 렌즈.
    let x = s.edge + 1.075;
    let y = s.f + 2.94;
    s.part(Mat::PAINT, t - 0.02, t + 0.02, x - 0.02, x + 0.02, y, s.f + 3.3, SILVER);
    s.part(Mat::PAINT, t - 0.025, t + 0.025, x - 0.266, x + 0.025, y - 0.035, y + 0.004, SILVER);
    s.part(
        Mat::PAINT,
        t - 0.129,
        t + 0.129,
        x - 0.305,
        x - 0.17,
        y - 0.155,
        y - 0.035,
        0xeeeae2,
    );
    s.bar(
        Mat::RUBBER,
        [t + d * 0.128, x - 0.237, y - 0.098],
        [t + d * 0.16, x - 0.237, y - 0.098],
        0.,
        0.083,
        FRAME,
    );
}

const GAP: f64 = 2.42;

// 주기둥 두 개의 중앙에만 가구를 둔다. 통로 양옆 보강기둥, 배수관과 간섭하지 않도록
// 폭이 가장 넓은 안내판의 반폭 1.914 m보다 큰 여유를 두고, 처음 온전한 칸부터 센다.
fn rank(t: f64, entry: f64, exit: f64, pitch: f64) -> Option<(f64, usize)> {
    let (dir, distance) = if t < entry { (-1., entry - t) } else { (1., t - exit) };
    if distance < GAP || pitch < 4.4 {
        return None;
    }
    Some((dir, ((distance - GAP) / pitch + 1e-8).floor() as usize))
}

fn fittings(s: &Site<'_>, t: f64, pitch: f64) {
    let Some((dir, k)) = rank(t, s.entry, s.exit, pitch) else { return };
    match k {
        0 => {
            name_board(s, t + dir * 0.964, false);
            emergency(s, t - dir * 0.947);
        }
        2 if dir > 0. => directory(s, t),
        2 | 6 => name_board(s, t + dir * 0.964, true),
        _ if k % 4 == 1 => {
            bench(s, t - PAIR);
            bench(s, t + PAIR);
        }
        _ if k % 4 == 3 => name_board(s, t + dir * 0.964, false),
        _ => {}
    }
}

pub(super) fn draw(s: &Site<'_>) {
    fence(s);
    let n = s.bay_count();
    let pitch = (s.hi - s.lo) / n as f64;
    let center = 0.5 * (s.entry + s.exit);
    let access = (((center - s.lo) / pitch).floor() as usize).min(n - 1);
    for i in 0..n {
        let t = s.bay(i);
        if i > 0 {
            fittings(s, (t + s.bay(i - 1)) * 0.5, pitch);
        }
        // 표지와 모니터는 횡등이 달린 칸 중앙을 피해 횡보 바로 아래에 매단다.
        match i.abs_diff(access) {
            0 | 7 => suspended(s, t, Board::Exit),
            3 | 13 => suspended(s, t, Board::Monitor),
            5 | 11 | 17 => suspended(s, t, Board::Route),
            1 | 9 if s.near => camera(s, t, if i > access { -1. } else { 1. }),
            _ => {}
        }
    }
}

/// 끝벽을 역 본체가 공급하지 않을 때만 호출한다. 북쪽(-t)의 비상 출입문과
/// 유리 두 면, 황흑 모서리를 기준으로 했다. 반대쪽에 같은 문이 있는지는 확인하지 못했다.
pub(super) fn end_wall(s: &Site<'_>, dobongsan: bool) {
    let (t, inward) = if dobongsan { (s.hi - 0.07, -1.) } else { (s.lo + 0.07, 1.) };
    let (a, b) = (s.edge + 0.38, s.back - 0.11);
    let at = |u| a + (b - a) * u;
    let (lo, mid, hi) = (at(0.19), at(0.49), at(0.89));
    let wall = |l, r, y, top, color| {
        s.part(Mat::BASE, t - 0.06, t + 0.06, l, r, s.f + y, s.f + top, color);
    };
    wall(a, lo, 0., 2.23, 0xdbdcd8);
    wall(hi, b, 0., 2.23, 0xdbdcd8);
    wall(a, b, 2.23, 2.74, 0xced0cd);
    for (l, r) in [(lo, lo + 0.064), (mid - 0.058, mid + 0.058), (hi - 0.064, hi)] {
        s.part(Mat::STEEL, t - 0.034, t + 0.034, l, r, s.f, s.f + 2.23, SHADE);
    }
    for (left, right) in [(lo + 0.064, mid - 0.058), (mid + 0.058, hi - 0.064)] {
        for (y, top) in [(0., 0.255), (2.046, 2.23)] {
            s.part(Mat::STEEL, t - 0.03, t + 0.03, left, right, s.f + y, s.f + top, SILVER);
        }
        s.sheet(
            Mat::GLASS,
            [
                [t, left, s.f + 0.255],
                [t, right, s.f + 0.255],
                [t, right, s.f + 2.046],
                [t, left, s.f + 2.046],
            ],
            0x99aeae,
        );
    }
    if s.near {
        let face = t + inward * 0.21;
        let post = |l, r, y, top, color| {
            s.part(Mat::BASE, t + inward * 0.06, face, l, r, s.f + y, s.f + top, color);
        };
        post(a, a + 0.159, 0., 2.27, FRAME);
        post(b - 0.363, b - 0.041, 1.115, 1.717, SHADE);
        for i in 0..12 {
            let y = s.f + 0.048 + 0.176 * i as f64;
            let u = face + inward * 0.004;
            s.sheet(
                Mat::PAINT,
                [[u, a, y], [u, a + 0.159, y + 0.111], [u, a + 0.159, y + 0.196], [u, a, y + 0.085]],
                0xe1b32d,
            );
        }
    }
}

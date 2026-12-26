//! 장암 임시역사에서 임시 승강장까지. 구 청록색 육교와 별개인 붉은 철골 통로.
//! 계단의 접힘과 승강기 위치는 역 이용 안내도와 공사·개통 사진을 따랐다.
//! 폭·경간·높이·단수는 점자띠와 난간을 척도로 한 근사치다.
use super::*;

// 레일 상대 모형값. 주보 아래 7.20 m, 선로에서 벗어난 교각 가로보 아래 7.04 m.
const DECK: f64 = 8.10;
const PIER_X: f64 = -8.25;
const HALF: f64 = 2.;
const FLIGHT: f64 = 3.2;
const RUN: f64 = 6.56;
const TURN: f64 = 2.30;
const RED: u32 = 0x95483d;
const WALK: u32 = 0xa85140;
const BEAM: u32 = 0x593931;
const STEEL: u32 = 0xb8b9b8;
const POST: u32 = 0x71787b;
const ZINC: u32 = 0xc0c3c3;
const BLUE: u32 = 0x255b9b;
const GUIDE: u32 = 0xe2b74e;

// u는 진행 방향의 좌표, v는 그에 수직인 좌표. 동서 두 곳의 꺾인 계단을 같은 단면으로 만든다.
#[derive(Clone, Copy)]
struct Run {
    t: f64,
    x: f64,
    across: bool,
    dir: f64,
}

impl Run {
    fn p(self, u: f64, v: f64, y: f64) -> [f64; 3] {
        if self.across { [self.t + v, self.x + self.dir * u, y] } else { [self.t + self.dir * u, self.x + v, y] }
    }

    fn block(self, s: &Site<'_>, m: Mat, [a, b]: [f64; 2], [l, r]: [f64; 2], [lo, hi]: [f64; 2], c: u32) {
        let [t, x, _] = self.p(a, l, lo);
        let [u, v, _] = self.p(b, r, hi);
        s.part(m, t, u, x, v, lo, hi, c);
    }

    fn plane(self, s: &Site<'_>, m: Mat, [a, b]: [f64; 2], [l, r]: [f64; 2], [lo, hi]: [f64; 2], c: u32) {
        s.sheet(m, [self.p(a, l, lo), self.p(a, r, lo), self.p(b, r, hi), self.p(b, l, hi)], c);
    }

    fn wall(self, s: &Site<'_>, m: Mat, [a, b]: [f64; 2], v: f64, height: [f64; 2], c: u32) {
        self.band(s, m, [a, b], v, [0., 0.], height, c);
    }

    #[allow(clippy::too_many_arguments)]
    fn band(self, s: &Site<'_>, m: Mat, [a, b]: [f64; 2], v: f64, [p, q]: [f64; 2], [lo, hi]: [f64; 2], c: u32) {
        s.sheet(m, [self.p(a, v, p + lo), self.p(b, v, q + lo), self.p(b, v, q + hi), self.p(a, v, p + hi)], c);
    }
}

fn stair(s: &Site<'_>, r: Run, lane: f64, a: f64, b: f64, n: usize) {
    let w = FLIGHT * 0.5 - 0.055;
    let span = [lane - w, lane + w];
    let ab = [0., RUN];
    let level = |u: f64| a + (b - a) * u / RUN;
    if s.near {
        for i in 0..n {
            let step = RUN / n as f64;
            let u = step * i as f64;
            let v = step * (i + 1) as f64;
            let (from, to) = if a < b { (u, v) } else { (v, u) };
            let h = level(to);
            let edge = from + (to - from).signum() * 0.037;
            let p = |d, x, y| r.p(d, x, y);
            s.sheet(
                Mat::STEEL,
                [p(from, span[0], level(from)), p(from, span[1], level(from)), p(from, span[1], h), p(from, span[0], h)],
                RED,
            );
            r.plane(s, Mat::STEEL, [from, edge], span, [h; 2], STEEL);
            r.plane(s, Mat::BASE, [edge, to], span, [h; 2], WALK);
        }
        r.plane(s, Mat::STEEL, ab, span, [a - 0.18, b - 0.18], BEAM);
    } else {
        r.plane(s, Mat::BASE, ab, span, [a, b], WALK);
    }
    // 외측 보와 청색 방호망, 가로 띠, 은회색 지붕. 바닥 기준 높이를 양단에서 같이 올린다.
    r.plane(s, Mat::STEEL, ab, [lane - 1.6, lane + 1.6], [a + 3.09, b + 3.09], ZINC);
    for d in [-1., 1.] {
        let v = lane + d * w;
        for (range, color) in [([-0.34, 0.245], RED), ([2.55, 3.09], ZINC)] {
            r.band(s, Mat::STEEL, ab, v, [a, b], range, color);
        }
        r.band(s, Mat::GLASS, ab, v, [a, b], [0.245, 2.55], BLUE);
        for h in [0.87, 1.54, 2.21] {
            r.band(s, Mat::STEEL, ab, v + d * 0.025, [a, b], [h, h + 0.055], RED);
        }
        for i in 0..=4 {
            let u = RUN * i as f64 / 4.;
            let y = level(u);
            if s.near {
                r.block(s, Mat::STEEL, [u - 0.044, u + 0.044], [v - 0.045, v + 0.045], [y - 0.18, y + 2.94], RED);
            } else {
                r.wall(s, Mat::STEEL, [u - 0.045, u + 0.045], v + d * 0.033, [y, y + 2.61], RED);
            }
        }
        if s.near {
            let rail = v - d * 0.08;
            s.bar(Mat::CHROME, r.p(0., rail, a + 1.01), r.p(RUN, rail, b + 1.01), 0.046, 0.046, STEEL);
            for i in 0..=4 {
                let u = RUN * i as f64 / 4.;
                r.plane(s, Mat::STEEL, [u - 0.022, u + 0.022], [rail, v], [level(u) + 1.008; 2], STEEL);
            }
            let center = lane + d * 0.066;
            s.bar(Mat::CHROME, r.p(0., center, a + 1.), r.p(RUN, center, b + 1.), 0.043, 0.043, STEEL);
            for i in 0..=3 {
                let u = RUN * i as f64 / 3.;
                let y = level(u);
                r.block(s, Mat::CHROME, [u - 0.018, u + 0.018], [center - 0.018, center + 0.018], [y, y + 1.], STEEL);
            }
        }
    }
    if s.near {
        for u in [0., RUN] {
            let y = level(u);
            r.block(s, Mat::CHROME, [u - 0.022, u + 0.022], [lane - 0.066, lane + 0.066], [y + 0.978, y + 1.022], STEEL);
        }
        r.band(s, Mat::STEEL, ab, lane, [a, b], [2.91, 3.09], POST);
        r.plane(s, Mat::LAMP, [0.24, RUN - 0.24], [lane - 0.045, lane + 0.045], [level(0.24) + 2.91, level(RUN - 0.24) + 2.91], 0xfff9eb);
    }
}

fn return_stairs(s: &Site<'_>, r: Run, foot: f64, deck: f64) {
    // 첫 줄과 반대쪽 줄은 같은 중간참의 서로 다른 반폭에서 만난다.
    let mid = (foot + deck) * 0.5;
    // 사진에서 보이는 약 20단 너머는 지붕과 간판이 가린다. 단높이 약 174 mm 기준으로 추정.
    let n = ((mid - foot) / 0.174).round().max(1.) as usize;
    stair(s, r, 0., foot, mid, n);
    stair(s, r, FLIGHT, deck, mid, n);
    let span = [RUN, RUN + TURN];
    let sides = [-FLIGHT / 2., 1.5 * FLIGHT];
    r.block(s, Mat::STEEL, span, sides, [mid - 0.34, mid], WALK);
    r.block(s, Mat::STEEL, span, sides, [mid + 2.99, mid + 3.09], ZINC);
    let end = Run { t: r.p(span[1], 0., 0.)[0], x: r.p(span[1], 0., 0.)[1], across: !r.across, dir: 1. };
    for (face, lane, width) in [(r, sides[0], span), (r, sides[1], span), (end, 0., sides)] {
        face.wall(s, Mat::GLASS, width, lane, [mid, mid + 2.55], BLUE);
        face.wall(s, Mat::STEEL, width, lane, [mid + 2.55, mid + 3.09], ZINC);
        for h in [0.04, 0.9, 1.59, 2.27] {
            face.wall(s, Mat::STEEL, width, lane + 0.012, [mid + h, mid + h + 0.066], RED);
        }
    }
    for lane in [sides[0] + 0.08, sides[1] - 0.08] {
        let u = RUN + TURN - 0.11;
        r.block(s, Mat::STEEL, [u - 0.084, u + 0.084], [lane - 0.08, lane + 0.08], [s.ground - 0.1, mid + 3.05], BEAM);
    }
    if s.near {
        for v in [0., FLIGHT] {
            r.plane(s, Mat::PAINT, [RUN + 0.17, RUN + 0.47], [v - 1.32, v + 1.32], [mid + 0.008; 2], GUIDE);
        }
    }
}

// 승강기 유리 상자는 계단 면과 반대쪽에 붙는다. 탑승구는 양쪽 모두 위·아래 같은 쪽이다.
fn lift(s: &Site<'_>, r: Run, floor: f64, deck: f64) {
    let top = deck + 3.46;
    let width = [-1.34, 1.34];
    let depth = [0., 2.58];
    for x in width {
        r.wall(s, Mat::GLASS, depth, x, [floor, top], 0x568398);
        for u in depth {
            r.block(s, Mat::STEEL, [u - 0.068, u + 0.068], [x - 0.069, x + 0.069], [floor, top], POST);
        }
    }
    let front = Run { t: r.t, x: r.x, across: true, dir: 1. };
    front.wall(s, Mat::GLASS, width, depth[1] * r.dir, [floor, top], 0x568398);
    front.wall(s, Mat::GLASS, width, 0., [floor, top], 0x44687c);
    r.block(s, Mat::STEEL, depth, width, [top - 0.34, top], 0x62696c);
    for y in [floor, deck] {
        front.wall(s, Mat::STEEL, [-0.86, 0.86], -0.025 * r.dir, [y + 0.01, y + 2.29], 0x4b5154);
        for d in [-1., 1.] {
            front.wall(s, Mat::STEEL, [d * 0.012, d * 0.77], -0.033 * r.dir, [y + 0.02, y + 2.17], STEEL);
        }
        if s.near {
            r.block(s, Mat::STEEL, depth, width, [y - 0.135, y - 0.007], POST);
            front.wall(s, Mat::PAINT, [0.94, 1.06], -r.dir * 0.033, [y + 0.87, y + 1.23], BEAM);
        }
    }
    if !s.near {
        return;
    }
    for x in [-1.14, 1.14] {
        r.block(s, Mat::STEEL, [1.23, 1.36], [x - 0.058, x + 0.058], [floor, top - 0.31], POST);
    }
    for i in 1..=5 {
        let y = floor + (top - floor) * i as f64 / 6.;
        for d in [-1., 1.] {
            r.wall(s, Mat::STEEL, depth, d * 1.356, [y - 0.046, y + 0.046], STEEL);
        }
        front.wall(s, Mat::STEEL, width, r.dir * 2.595, [y - 0.046, y + 0.046], STEEL);
    }
}

// 선로 위 본체. 양 끝은 계단과 승강기를 위해 뚫고, 철골 주보와 기둥은 진로 밖에 놓는다.
fn crossing(s: &Site<'_>, center: f64, left: f64, right: f64, floor: f64, y: f64) {
    let r = Run { t: center, x: 0., across: true, dir: 1. };
    let span = [left, right];
    let sides = [-HALF, HALF];
    r.block(s, Mat::STEEL, span, sides, [y - 0.218, y], WALK);
    r.block(s, Mat::STEEL, span, sides, [y + 2.99, y + 3.09], ZINC);
    r.plane(s, Mat::PAINT, [left + 4.65, right - 1.45], [-0.15, 0.15], [y + 0.012; 2], GUIDE);
    let bays = ((right - left) / 1.72).round().max(1.) as usize;
    let pitch = (right - left) / bays as f64;
    for d in [-1., 1.] {
        let v = HALF * d;
        let z = v - 0.18 * d;
        r.block(s, Mat::STEEL, span, [z - 0.076, z + 0.076], [y - 0.82, y - 0.218], BEAM);
        r.block(s, Mat::STEEL, span, [z - 0.19, z + 0.19], [y - 0.9, y - 0.818], BEAM);
        r.wall(s, Mat::STEEL, span, v, [y + 2.47, y + 3.09], ZINC);
        let rail = [left + 6.4, right - FLIGHT];
        for w in [[left, left + 3.2], rail] {
            r.wall(s, Mat::GLASS, w, v, [y + 0.07, y + 2.47], BLUE);
            r.wall(s, Mat::PAINT, w, v + d * 0.015, [y + 2.12, y + 2.47], 0x264972);
            for h in [0.04, 0.76, 1.41, 2.058] {
                r.wall(s, Mat::STEEL, w, v + d * 0.03, [y + h, y + h + 0.067], RED);
            }
            if s.near {
                r.block(s, Mat::STEEL, w, [v - d * 0.103, v - d * 0.142], [y + 0.95, y + 0.988], STEEL);
            }
        }
        for i in 0..=bays {
            let x = left + i as f64 * pitch;
            let open = (x > left + 3.2 && x < left + 6.4) || (x > right - FLIGHT && x < right);
            if !open {
                if s.near {
                    r.block(s, Mat::STEEL, [x - 0.04, x + 0.04], [v - 0.054, v + 0.054], [y - 0.12, y + 3.], RED);
                } else {
                    r.wall(s, Mat::STEEL, [x - 0.05, x + 0.05], v + d * 0.04, [y, y + 2.53], RED);
                }
            }
            if s.near {
                r.wall(s, Mat::STEEL, [x - 0.024, x + 0.024], v + d * 0.012, [y + 2.47, y + 3.09], 0x8f9596);
                r.wall(s, Mat::STEEL, [x - 0.028, x + 0.028], z + d * 0.087, [y - 0.818, y - 0.218], 0x785046);
            }
        }
    }
    for x in span {
        let wall = Run { x, t: center, across: false, dir: 1. };
        wall.wall(s, Mat::GLASS, sides, 0., [y, y + 2.55], BLUE);
        wall.wall(s, Mat::STEEL, sides, 0., [y + 2.55, y + 3.09], ZINC);
        for h in [0.24, 0.94, 1.67, 2.39] {
            wall.wall(s, Mat::STEEL, sides, 0.012, [y + h, y + h + 0.059], RED);
        }
    }
    for x in [left + 0.10, left + 6.28, PIER_X, right - 6.29, right - 0.12] {
        r.block(s, Mat::STEEL, [x - 0.22, x + 0.22], [-1.93, 1.93], [y - 1.06, y - 0.90], BEAM);
        for d in [-1., 1.] {
            let z = 1.68 * d;
            let low = if x > PIER_X { floor } else { s.ground };
            if s.near {
                s.bar(Mat::STEEL, r.p(x, z, low), r.p(x, z, y - 1.06), 0., 0.31, 0x494443);
            } else {
                r.block(s, Mat::STEEL, [x - 0.15, x + 0.15], [z - 0.15, z + 0.15], [low, y - 1.06], BEAM);
            }
        }
    }
    if !s.near {
        return;
    }
    // 횡보 아래로 조명 한 줄, 한쪽 구석에는 케이블 트레이가 이어진다.
    r.wall(s, Mat::STEEL, span, 0., [y + 2.87, y + 2.99], POST);
    for i in 0..bays {
        let x = left + i as f64 * pitch;
        r.block(s, Mat::STEEL, [x, x + 0.07], sides, [y + 2.873, y + 2.99], RED);
        r.block(s, Mat::LAMP, [x + 0.164, x + pitch - 0.164], [-0.058, 0.058], [y + 2.795, y + 2.877], 0xfff9ee);
    }
    for v in [1.14, 1.47] {
        r.block(s, Mat::STEEL, span, [v - 0.018, v + 0.018], [y + 2.69, y + 2.818], POST);
        r.wall(s, Mat::STEEL, span, v, [y + 2.817, y + 2.89], POST);
    }
    for i in 0..(bays * 3) {
        let x = left + (i as f64 + 0.5) * pitch / 3.;
        r.plane(s, Mat::STEEL, [x - 0.019, x + 0.019], [1.14, 1.47], [y + 2.694; 2], POST);
    }
}

// 지상 통로: 개찰구 옆에서 직각으로 돌아, 주차장과 측선 사이를 따라 낮은 지붕 아래로 간다.
// 실측 선형은 없어 두 끝의 간격을 유지하며 측선 쪽으로 조금씩 이동시킨다.
fn corridor(s: &Site<'_>, c: f64, stair_x: f64) {
    let (h, wall, y) = (s.hall_t, s.hall_x, s.ground);
    let w = 1.70;
    let bend = wall + 3.6;
    let floor = 0xc8bdb2;
    let entry = Run { t: h, x: 0., across: true, dir: 1. };
    let rect = [wall, bend + w];
    entry.block(s, Mat::BASE, rect, [-w, w], [y - 0.16, y], floor);
    entry.block(s, Mat::STEEL, rect, [-w, w], [y + 2.885, y + 3.], ZINC);
    entry.plane(s, Mat::PAINT, [wall, bend + 0.15], [-0.15, 0.15], [y + 0.012; 2], GUIDE);
    entry.plane(s, Mat::PAINT, [bend - 0.15, bend + 0.15], [-w, -0.15], [y + 0.012; 2], GUIDE);
    for d in [-1., 1.] {
        let end = bend + d * w;
        for a in [0.10, 0.91, 1.51, 2.41] {
            entry.wall(s, Mat::STEEL, [wall, end], d * w, [y + a, y + a + 0.042], STEEL);
        }
        entry.wall(s, Mat::STEEL, [wall, end], d * w, [y + 2.46, y + 3.], POST);
        if d > 0. {
            entry.block(s, Mat::STEEL, [end - 0.044, end + 0.044], [d * w - 0.04, d * w + 0.04], [y, y + 2.89], POST);
        }
    }
    let corner = Run { t: h, x: bend + w, across: false, dir: 1. };
    for a in [0.10, 0.91, 1.51, 2.42] {
        corner.wall(s, Mat::STEEL, [-w, w], 0., [y + a, y + a + 0.042], STEEL);
    }
    let length = h - w - (c + HALF);
    let bays = (length / 3.04).round().max(2.) as usize;
    let pitch = length / bays as f64;
    // 옛 초록 계단이 끝나는 -52.5 m를 지난 다음 승강장 쪽으로 비스듬히 옮긴다. 벽·지붕·점자선도 같은 칸에서 나눈다.
    let knee = ((h - w + 52.5) / pitch).ceil().clamp(1., (bays - 1) as f64) * pitch;
    let spans = [[0., knee], [knee, length]];
    let p = |u: f64, v: f64, a: f64| {
        let f = (u - knee).max(0.) / (length - knee);
        [h - w - u, bend + (stair_x - bend) * f + v, y + a]
    };
    let flat = |key, a: f64, b: f64, l, r, k, color| {
        s.sheet(key, [p(a, l, k), p(a, r, k), p(b, r, k), p(b, l, k)], color);
    };
    for [u, v] in spans {
        flat(Mat::BASE, u, v, -w, w, 0., floor);
        flat(Mat::PAINT, u, v, -0.15, 0.15, 0.012, GUIDE);
        flat(Mat::STEEL, u, v, -w, w, 3., ZINC);
        if s.near {
            s.sheet(Mat::STEEL, [p(u, 0., 2.673), p(v, 0., 2.673), p(v, 0., 3.), p(u, 0., 3.)], POST);
        }
    }
    for d in [-1., 1.] {
        let v = w * d;
        for (a, b, color) in [(-0.16, 0., POST), (2.46, 3., POST), (0.13, 0.17, STEEL), (0.92, 0.964, STEEL), (1.61, 1.653, STEEL)] {
            for [l, r] in spans {
                s.sheet(Mat::STEEL, [p(l, v, a), p(r, v, a), p(r, v, b), p(l, v, b)], color);
            }
        }
        for i in 0..=bays {
            let u = pitch * i as f64;
            if s.near {
                s.bar(Mat::STEEL, p(u, v, 0.), p(u, v, 2.98), 0.099, 0.099, POST);
                flat(Mat::STEEL, u - 0.018, u + 0.018, v, v - d * 0.155, 0.877, STEEL);
            } else {
                s.sheet(Mat::STEEL, [p(u, v, 0.), p(u + 0.08, v, 0.), p(u + 0.08, v, 2.46), p(u, v, 2.46)], POST);
            }
        }
    }
    if !s.near {
        return;
    }
    // 주차장 쪽은 세로살, 반대쪽은 휜 가로 난간. 통로 중심의 연속 유도선은 두 번 꺾인다.
    let bars = (length / 0.183).round().max(1.) as usize;
    for i in 0..bars {
        let u = length * (i as f64 + 0.5) / bars as f64;
        s.sheet(Mat::STEEL, [p(u, -w, 0.04), p(u + 0.02, -w, 0.04), p(u + 0.02, -w, 2.46), p(u, -w, 2.46)], STEEL);
    }
    for i in 0..bays {
        let a = pitch * i as f64;
        let b = a + pitch;
        for (u, v) in [(a, a + pitch * 0.5), (b, a + pitch * 0.5)] {
            for h in [0.46, 0.96, 1.38] {
                s.sheet(Mat::STEEL, [p(u, w, h), p(v, w, h + 0.28), p(v, w, h + 0.33), p(u, w, h + 0.05)], STEEL);
            }
        }
        s.bar(Mat::STEEL, p(a, -w, 2.49), p(a, 0., 2.935), 0.062, 0.062, POST);
        s.bar(Mat::STEEL, p(a, 0., 2.935), p(a, w, 2.49), 0.062, 0.062, POST);
        flat(Mat::LAMP, a + 0.065, b - 0.065, -0.055, 0.055, 2.673, 0xfffdf5);
    }
    for v in [-w + 0.155, w - 0.155] {
        for [l, r] in spans {
            s.bar(Mat::CHROME, p(l, v, 0.88), p(r, v, 0.88), 0.047, 0.047, STEEL);
        }
    }
    let rows = bays * 6;
    for i in 0..rows {
        let a = length * i as f64 / rows as f64;
        let b = length * (i + 1) as f64 / rows as f64;
        for j in (i % 2..6).step_by(2) {
            let v = -1.50 + j as f64 * 0.50;
            flat(Mat::BASE, a, b, v, v + 0.5, 0.005, 0xb68b80);
        }
    }
}

// 임시 승강장의 확폭부. 이동하는 승강장 바깥 모서리만 레일을 따라가고 바깥쪽은 직선이다.
fn apron(s: &Site<'_>, center: f64, inner: f64, y: f64) {
    let [a, left] = s.rear(s.entry);
    let [b, right] = s.rear(s.exit);
    let outer = inner + 2. * FLIGHT;
    let face = Run { t: 0., x: 0., across: false, dir: 1. };
    let stone = 0xb8b4ab;
    let steps = ((s.exit - s.entry) / 2.5).ceil().max(1.) as usize;
    let mut last = [a, left, s.rear_y(s.entry)];
    for i in 1..=steps {
        let [u, x, low] = last;
        let t = if i == steps { s.exit } else { s.entry + (s.exit - s.entry) * i as f64 / steps as f64 };
        let [v, z] = s.rear(t);
        let high = s.rear_y(t);
        s.sheet(Mat::BASE, [[u, x, low], [u, inner, y], [v, inner, y], [v, z, high]], stone);
        s.sheet(Mat::STEEL, [[u, x - 0.045, low + 2.96], [u, inner, y + 3.105], [v, inner, y + 3.105], [v, z - 0.045, high + 2.96]], ZINC);
        if s.near {
            s.bar(Mat::STEEL, [u, x, low + 2.893], [u, inner, y + 3.055], 0.096, 0.096, POST);
        }
        last = [v, z, high];
    }
    face.block(s, Mat::CEMENT, [a, b], [inner, outer], [s.ground - 0.12, y - 0.16], 0x7b7b77);
    face.block(s, Mat::BASE, [a, b], [inner, outer], [y - 0.16, y], stone);
    // 덧지붕은 계단과 승강기 위를 막지 않도록 잘라 낸다.
    let cut = center - HALF - 2.58;
    for (t0, t1, x0, x1) in
        [(a, cut, inner, outer), (cut, center - HALF, inner, outer - FLIGHT), (center - HALF, center + HALF, inner, outer)]
    {
        if t1 > t0 {
            face.block(s, Mat::STEEL, [t0, t1], [x0, x1], [y + 2.97, y + 3.105], ZINC);
        }
    }
    // 기존 세로살 난간 끝과 연결. 중앙 접근부에는 가로재를 두지 않는다.
    let fence = |r: Run, u: f64, v: f64, x: f64, start: f64| {
        for (h, w) in [(0.08, 0.042), (1.126, 0.045), (1.88, 0.06)] {
            r.band(s, Mat::STEEL, [u, v], x, [start, y], [h - 0.5 * w, h + 0.5 * w], STEEL);
        }
        if s.near {
            let n = ((v - u) / 0.224).round().max(1.) as usize;
            for i in 0..n {
                let p = (i as f64 + 0.5) / n as f64;
                let t = u + (v - u) * p;
                let level = start + (y - start) * p;
                r.wall(s, Mat::STEEL, [t - 0.01, t + 0.01], x + 0.009, [level + 0.08, level + 1.88], STEEL);
            }
        }
    };
    for (t, x, edge_y) in [(a, left, s.rear_y(s.entry)), (b, right, s.rear_y(s.exit))] {
        fence(Run { t, x: 0., across: true, dir: 1. }, x - 0.07, inner, 0., edge_y);
        fence(Run { t, x: 0., across: true, dir: 1. }, inner, outer, 0., y);
        s.sheet(Mat::CEMENT, [[t, x, s.ground], [t, inner, s.ground], [t, inner, y], [t, x, edge_y]], 0x7b7b77);
    }
    fence(face, a, b, outer, y);
    for t in [a + 0.082, cut - 0.12, center + HALF - 0.18] {
        for x in [inner, outer - 0.06] {
            face.block(s, Mat::STEEL, [t - 0.05, t + 0.05], [x - 0.05, x + 0.05], [y, y + 3.04], POST);
        }
    }
    let stair_x = inner + FLIGHT * 0.5;
    let turn = center + 0.45;
    let [u, x] = s.rear(turn);
    let strip = Run { t: u, x: 0., across: true, dir: 1. };
    strip.plane(s, Mat::PAINT, [x + 0.03, inner], [-0.15, 0.15], [s.rear_y(turn) + 0.011, y + 0.011], GUIDE);
    strip.plane(s, Mat::PAINT, [inner, stair_x + 0.15], [-0.15, 0.15], [y + 0.011; 2], GUIDE);
    face.plane(s, Mat::PAINT, [u + 0.15, center + HALF - 0.51], [stair_x - 0.15, stair_x + 0.15], [y + 0.011; 2], GUIDE);
}

pub(super) fn draw(s: &Site<'_>) {
    // 역사에서 주차장과 측선 사이의 길을 돌아 첫 계단으로. 횡단 위치와 높이는 추정.
    let center = s.crossing();
    let floor_y = s.rear_y(center);
    // 종단 기울기가 있는 경우에도 선로 위 주보는 접점 중 높은 쪽 레일을 기준으로 올린다.
    let deck = DECK + (s.rear_y(center - 3.).max(floor_y).max(s.rear_y(center + 3.)) - s.f).max(0.);
    let east = -35.8;
    let west = s.rear(s.exit)[1] + 0.54;
    let east_x = east + 0.5 * FLIGHT;
    let west_x = west + 0.5 * FLIGHT;
    let t0 = center - HALF;
    let t1 = center + HALF;
    corridor(s, center, east_x);
    apron(s, center, west, floor_y);
    let lobby = Run { t: 0., x: 0., across: false, dir: 1. };
    lobby.block(s, Mat::BASE, [t0, t1], [east_x - 1.7, east + 2. * FLIGHT], [s.ground - 0.16, s.ground], 0xc8bdb2);
    lobby.block(s, Mat::STEEL, [t0, t1], [east_x - 1.7, east + 2. * FLIGHT], [s.ground + 2.885, s.ground + 3.], ZINC);
    lobby.plane(s, Mat::PAINT, [t0 + 0.51, t1], [east_x - 0.15, east_x + 0.15], [s.ground + 0.012; 2], GUIDE);
    for x in [east_x - 1.70, east + 2. * FLIGHT] {
        for h in [0.13, 0.96, 1.53, 2.4] {
            lobby.wall(s, Mat::STEEL, [t0, t1], x, [s.ground + h, s.ground + h + 0.053], STEEL);
        }
    }
    crossing(s, center, east, west + 2. * FLIGHT, floor_y, deck);
    for (dir, x, floor) in [(-1., east_x, s.ground), (1., west_x, floor_y)] {
        let foot = center + dir * HALF;
        return_stairs(s, Run { t: foot, x, across: false, dir }, floor, deck);
        lift(s, Run { t: center - dir * HALF, x: x + FLIGHT, across: false, dir: -dir }, floor, deck);
        let stop = |z: f64, y: f64| {
            lobby.plane(s, Mat::PAINT, [foot - dir * 0.21, foot - dir * 0.51], [z - 1.31, z + 1.31], [y + 0.012; 2], GUIDE);
        };
        stop(x, floor);
        stop(x + FLIGHT, deck);
        lobby.plane(
            s,
            Mat::PAINT,
            [center + dir * 0.15, foot - dir * 0.51],
            [x + FLIGHT - 0.15, x + FLIGHT + 0.15],
            [deck + 0.012; 2],
            GUIDE,
        );
    }
}

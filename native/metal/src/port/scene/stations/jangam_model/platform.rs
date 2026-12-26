//! 2026-10-31부터 쓰는 장암 임시 승강장의 아연도금 철골과 얕은 박공지붕.
//! 10월 31일 사진 6·10, 11월 사진 5·9~12·14·60·69·71. 철골 치수는 원근이 있는 사진의 비례로 추정했다.
//! https://m.blog.naver.com/gtree5115/224459922924
//! https://m.blog.naver.com/digmon2001/224473517417
use super::*;
use crate::course::Course;
use crate::simulation::ARRIVAL_WINDOW;

const ZINC: u32 = 0x9ba0a0;
const EDGE: u32 = 0xbcc0bd;
const WEB: u32 = 0x72797a;
const SOFFIT: u32 = 0xb9bdb9;
const BOTTOM: f64 = 3.30;
const FOOT: f64 = 0.105;
const CLEAR: f64 = 0.085;

struct Canopy {
    // 선로 쪽과 기지 쪽의 기둥 축, 양쪽 처마 끝, 용마루 중심선.
    posts: [f64; 2],
    eaves: [f64; 2],
    ridge: f64,
    seat: f64,
    slope: f64,
    start: f64,
    end: f64,
}

impl Canopy {
    fn new(s: &Site<'_>) -> Self {
        let posts = [s.edge + 0.47, s.back - 0.48];
        let span = posts[1] - posts[0];
        // 10월 31일 사진 6. 폭 355 px의 횡보 양끝에서 약 70 px, 중앙에서 약 88 px 높이다.
        // 양단 문과 지붕 끝의 수평 거리는 확인되지 않아 양끝 모두 같은 간격을 남긴다.
        let pitch = (s.hi - s.lo) / s.bay_count() as f64;
        let inset = 0.90_f64.min(0.3 * pitch);
        Self {
            posts,
            eaves: [s.edge + 0.12, s.back + 0.11],
            ridge: (posts[0] + posts[1]) * 0.5,
            seat: s.f + BOTTOM + (span * 0.20).clamp(0.56, 0.70),
            slope: (0.46 / span).min(0.10),
            start: s.lo + inset,
            end: s.hi - inset,
        }
    }

    /// 상현재의 중심. 같은 식에서 처마, 마룻대, 지붕판의 높이를 구한다.
    fn top(&self, x: f64) -> f64 {
        self.seat + self.slope * (self.ridge - self.posts[0] - (x - self.ridge).abs())
    }
}

/// 선로를 따르는 절곡판. 공통 좌표 변환에서 지붕과 철골을 같은 호 길이로 나눈다.
fn profile(s: &Site<'_>, c: &Canopy, material: Mat, [x, y]: [f64; 2], [u, v]: [f64; 2], color: u32) {
    let (a, b) = (c.start, c.end);
    s.sheet(material, [[a, x, y], [b, x, y], [b, u, v], [a, u, v]], color);
}

fn skin(s: &Site<'_>, c: &Canopy) {
    let (a, b) = (c.start, c.end);
    let strip = |x, y, u, v, color| profile(s, c, Mat::BASE, [x, y], [u, v], color);
    let peak = c.top(c.ridge);
    for (i, e) in c.eaves.into_iter().enumerate() {
        let side = if i == 0 { -1. } else { 1. };
        let h = c.top(e);
        strip(e, h + 0.128, c.ridge, peak + 0.128, 0xc6c9c6);
        strip(c.ridge, peak + 0.060, e, h + 0.060, SOFFIT);
        // 처마의 절곡 물받이. 열차 쪽은 안전문 위의 열린 틈으로 안쪽 턱까지 보인다.
        let lip = if s.near { e + side * 0.098 } else { e };
        strip(lip, h - 0.025, lip, h + if s.near { 0.115 } else { 0.128 }, EDGE);
        for t in [a, b] {
            s.sheet(Mat::STEEL, [[t, e, h + 0.06], [t, e, h + 0.128], [t, c.ridge, peak + 0.128], [t, c.ridge, peak + 0.06]], ZINC);
        }
        if s.near {
            strip(e, h + 0.129, e, h - 0.025, WEB);
            strip(e, h - 0.025, lip, h - 0.025, ZINC);
            strip(lip, h + 0.115, lip - side * 0.023, h + 0.115, 0xd2d4cf);
            strip(c.ridge, peak + 0.149, c.ridge + side * 0.115, peak + 0.121, EDGE);
            // 11월 사진 60, 육교에서 내려다본 밝은 골판. 용마루에 직각이고 반복 간격은 추정이다.
            let n = 8 * s.bay_count();
            for k in 1..n {
                let t = a + (b - a) * k as f64 / n as f64;
                s.sheet(
                    Mat::STEEL,
                    [[t, e, h + 0.133], [t + 0.054, e, h + 0.133], [t + 0.054, c.ridge, peak + 0.133], [t, c.ridge, peak + 0.133]],
                    0x9a9d9c,
                );
            }
        }
    }
    // 긴 각재는 승강장에서 보이는 아랫면과 두 옆면만 쓴다.
    for x in c.posts {
        let y = s.f + BOTTOM;
        for (w, low, high) in [(0.063, y + 0.007, y + 0.123), (0.051, c.seat - 0.045, c.seat + 0.056)] {
            if s.near {
                strip(x - w, low, x + w, low, ZINC);
                strip(x - w, low, x - w, high, WEB);
                strip(x + w, low, x + w, high, WEB);
            } else {
                strip(x, low, x, high, WEB);
            }
        }
    }
    if s.near {
        for x in [(c.posts[0] + c.ridge) / 2., c.ridge, (c.posts[1] + c.ridge) / 2., s.back - 0.07] {
            let y = c.top(x);
            strip(x - 0.034, y - 0.019, x + 0.034, y - 0.019, EDGE);
            strip(x, y - 0.019, x, y + 0.062, WEB);
        }
    }
}

/// 선로 쪽에는 고정창 사이와 편성 양 끝에 기둥을 둔다. 6 m 등간격 횡보에 맞춰
/// 그대로 기둥을 내리면 170 m 승강장에서는 여섯 곳이 정차한 열차의 문을 가린다.
/// 고정된 안전문과 두 정차 한계에서의 차량문을 모두 피한다. 실제 기둥 위치는 미상이다.
fn front_posts(course: &Course, station: f64, start: f64, end: f64) -> Vec<f64> {
    let train = &course.line.train;
    // station::Core::platform_doors와 같은 개구폭과 차별 문 중심.
    let screen = (train.door_width + 0.44).max(1.96) * 0.5;
    let door = train.door_width * 0.5;
    let mut blocked = Vec::new();
    for car in 0..train.count as usize {
        for z in train.doors_of(car) {
            let at = |error: f64| {
                let center = course.car(station + error, car as f64);
                (course.shift(center, -z) - station) * course.dir
            };
            let (a, b, target) = (at(-ARRIVAL_WINDOW), at(ARRIVAL_WINDOW), at(0.));
            let low = (target - screen).min(a.min(b) - door);
            let high = (target + screen).max(a.max(b) + door);
            blocked.push([low - FOOT - CLEAR, high + FOOT + CLEAR]);
        }
    }
    blocked.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
    let mut positions = Vec::with_capacity(blocked.len() + 1);
    let mut from = start + FOOT;
    let stop = end - FOOT;
    for (i, [left, right]) in blocked.into_iter().enumerate() {
        let to = left.min(stop);
        if from < to {
            let t = if i == 0 { (-course.half_train).clamp(from, to) } else { (from + to) * 0.5 };
            positions.push(t);
        }
        from = from.max(right);
    }
    if from < stop {
        positions.push(course.half_train.clamp(from, stop));
    }
    positions
}

fn post(s: &Site<'_>, c: &Canopy, t: f64, x: f64) {
    let top = if x < c.ridge { s.f + BOTTOM + 0.014 } else { c.seat + 0.012 };
    s.part(Mat::STEEL, t - 0.070, t + 0.070, x - 0.070, x + 0.070, s.f, top, ZINC);
    if s.near {
        s.part(Mat::STEEL, t - FOOT, t + FOOT, x - FOOT, x + FOOT, s.f, s.f + 0.028, 0x666b68);
        // 네모 기둥 옆의 밝은 접힘선과 상부 이음판.
        let side = if x < c.ridge { 1. } else { -1. };
        let face = x + side * 0.071;
        let tint = |l, r, u, v, paint| {
            s.sheet(Mat::STEEL, [[l, face, u], [r, face, u], [r, face, v], [l, face, v]], paint);
        };
        tint(t - 0.069, t - 0.056, s.f + 0.028, s.f + BOTTOM - 0.12, EDGE);
        tint(t - 0.07, t + 0.07, s.f + BOTTOM - 0.12, s.f + BOTTOM, WEB);
    }
}

/// 수직재 다섯 곳과 용마루를 향해 모이는 사선 네 개. 승하차 공간과 독립적으로 횡보 간격을 유지한다.
fn bent(s: &Site<'_>, c: &Canopy, t: f64) {
    let [front, rear] = c.posts;
    let y = s.f + BOTTOM;
    let opening = (s.entry - 0.2..=s.exit + 0.2).contains(&t);
    if !opening {
        post(s, c, t, rear);
    }
    s.part(Mat::STEEL, t - 0.052, t + 0.052, front, rear, y, y + 0.104, ZINC);
    if !s.near {
        return;
    }
    // 선로 쪽 기둥은 종보 밑에서 끝난다. 횡보마다 ㄷ형강으로 종보와 서까래를 잇는다.
    let corner = |d, dx, h| [t + d, front + dx, h];
    let web = |l, u, r, v| {
        s.sheet(Mat::STEEL, [corner(l, u, y + 0.096), corner(r, v, y + 0.096), corner(r, v, c.seat), corner(l, u, c.seat)], ZINC);
    };
    web(-0.035, 0.035, 0.035, 0.035);
    for d in [-0.035, 0.035] {
        web(d, -0.035, d, 0.035);
    }
    for e in c.eaves {
        s.bar(Mat::STEEL, [t, e, c.top(e)], [t, c.ridge, c.top(c.ridge)], 0.091, 0.096, ZINC);
    }
    let x = |i: usize| front + (rear - front) * i as f64 / 4.;
    for i in 1..=if opening { 4 } else { 3 } {
        s.part(Mat::STEEL, t - 0.035, t + 0.035, x(i) - 0.035, x(i) + 0.035, y + 0.096, c.top(x(i)), ZINC);
    }
    for (i, j) in [(0, 1), (1, 2), (3, 2), (4, 3)] {
        let side = if i < j { 1. } else { -1. };
        let a = x(i) + 0.040 * side;
        let b = x(j) - 0.038 * side;
        s.bar(Mat::STEEL, [t, a, c.top(a) - 0.014], [t, b, y + 0.081], 0.058, 0.058, WEB);
    }
}

/// 안전문 머리와 지붕 사이를 판으로 막지 않는다. 두 줄의 보 사이로 하늘이 보인다.
fn bay(s: &Site<'_>, c: &Canopy, a: f64, b: f64) {
    let t = (a + b) * 0.5;
    let y = s.f + BOTTOM;
    if !(s.entry - 0.2..=s.exit + 0.2).contains(&t) {
        let x = s.back - 0.07;
        s.part(Mat::STEEL, t - 0.0425, t + 0.0425, x - 0.0425, x + 0.0425, s.f, c.top(x), 0xa8adad);
    }
    for x in c.posts {
        let z = |i: usize| a + (b - a) * i as f64 / 4.;
        for i in 0..4 {
            let (l, r) = if i % 2 == 0 { (z(i), z(i + 1)) } else { (z(i + 1), z(i)) };
            // 길이 방향 가새는 ㄱ형강의 두 날개다. 횡보의 사각 강관과 단면이 다르다.
            let (low, high) = (y + 0.101, c.seat - 0.028);
            let u = x + if x < c.ridge { 0.046 } else { -0.046 };
            s.sheet(Mat::STEEL, [[l, x, low], [r, x, high], [r, u, high], [l, u, low]], ZINC);
            s.sheet(Mat::STEEL, [[l, x, low], [r, x, high], [r, x, high + 0.05], [l, x, low + 0.05]], WEB);
        }
        for i in 1..4 {
            let (l, r) = (z(i) - 0.028, z(i) + 0.028);
            s.sheet(Mat::STEEL, [[l, x, y + 0.12], [r, x, y + 0.12], [r, x, c.seat], [l, x, c.seat]], ZINC);
        }
    }
    // 역명판을 매단 횡보를 피해서 칸 중앙에 횡등을 단다. 길이 방향의 등은 안전문 위에 이어진다.
    let half = ((c.ridge - c.posts[0]) * 0.5).min(0.84);
    for x in [c.ridge - half, c.ridge + half] {
        s.part(Mat::STEEL, t - 0.012, t + 0.012, x - 0.012, x + 0.012, y - 0.022, c.top(x) + 0.06, WEB);
    }
    s.part(Mat::BASE, t - 0.071, t + 0.071, c.ridge - half - 0.06, c.ridge + half + 0.06, y - 0.061, y - 0.009, WEB);
    s.part(Mat::LAMP, t - 0.052, t + 0.052, c.ridge - half, c.ridge + half, y - 0.081, y - 0.06, 0xfff4df);
}

fn services(s: &Site<'_>, c: &Canopy) {
    let [front, rear] = c.posts;
    let y = s.f + BOTTOM;
    let strip = |p, q, color| profile(s, c, Mat::STEEL, p, q, color);
    profile(s, c, Mat::STRIP, [front - 0.148, y - 0.082], [front - 0.074, y - 0.082], 0xf7f9f4);
    strip([front - 0.074, y - 0.082], [front - 0.038, y + 0.039], WEB);
    if !s.near {
        return;
    }
    strip([front - 0.148, y - 0.082], [front - 0.16, y + 0.039], WEB);
    strip([front - 0.16, y + 0.039], [front - 0.038, y + 0.039], ZINC);
    // 횡보 위 전선관은 아래와 옆에서 보이는 폭을 유지하는 두 면으로 접는다.
    for x in [front + 0.125, rear - 0.139, rear - 0.098] {
        strip([x - 0.017, y + 0.137], [x, y + 0.103], 0x494e50);
        strip([x, y + 0.103], [x + 0.017, y + 0.137], 0x686b6a);
    }
    let tray = rear + 0.137;
    strip([rear + 0.055, y + 0.065], [tray + 0.082, y + 0.065], 0x797c79);
    strip([tray + 0.082, y + 0.065], [tray + 0.082, y + 0.164], EDGE);
    // 물받이에서 내려오는 관의 수와 위치는 추정이다. 통로와 겹치는 낙수관은 생략한다.
    let n = s.bay_count();
    for i in 0..n {
        if i != 0 && i != n - 1 && i != n / 2 {
            continue;
        }
        let t = s.bay(i);
        if (s.entry - 0.3..=s.exit + 0.3).contains(&t) {
            continue;
        }
        let x = c.eaves[1] + 0.044;
        let h = c.top(c.eaves[1]);
        let drain = s.back - 0.168;
        s.bar(Mat::STEEL, [t, x, h - 0.015], [t, drain, h - 0.213], 0., 0.075, ZINC);
        s.bar(Mat::STEEL, [t, drain, h - 0.206], [t, drain, s.f], 0., 0.075, ZINC);
        for k in [0.42, 2.26] {
            s.part(Mat::STEEL, t - 0.023, t + 0.023, rear, drain + 0.025, s.f + k, s.f + k + 0.038, WEB);
        }
    }
}

pub(super) fn draw(s: &Site<'_>) {
    let c = Canopy::new(s);
    skin(s, &c);
    for t in front_posts(&s.b.course, s.station, c.start, c.end) {
        post(s, &c, t, c.posts[0]);
    }
    let n = s.bay_count();
    for i in 0..n {
        bent(s, &c, s.bay(i));
        if s.near && i > 0 {
            bay(s, &c, s.bay(i - 1), s.bay(i));
        }
    }
    // 뒤쪽 통로로 이어지는 칸에는 보 아래에 기둥을 두지 않는다. 양 옆의 보를 받친다.
    for t in [s.entry - 0.26, s.exit + 0.26] {
        if (c.start..c.end).contains(&t)
            && !(0..n).any(|i| {
                let u = s.bay(i);
                (u - t).abs() < 0.48 && !(s.entry - 0.2..=s.exit + 0.2).contains(&u)
            })
        {
            post(s, &c, t, c.posts[1]);
        }
    }
    services(s, &c);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::Database;

    #[test]
    fn front_post_bases_clear_every_k7_door_throughout_the_stop_window() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        let mut directions = [false; 2];
        for c in db.trunk("K7") {
            let st = c.stations.iter().find(|s| s.stop.code == "709").unwrap();
            directions[usize::from(c.dir > 0.)] = true;
            let train = &c.line.train;
            for length in [164., 166., 168., 170.] {
                let end = length * 0.5 - 0.9;
                let posts = front_posts(&c, st.d, -end, end);
                assert_eq!(posts.len(), 33);
                assert!(posts.iter().all(|t| t.abs() + FOOT < end));
                assert!(posts.windows(2).all(|p| (4.4..6.1).contains(&(p[1] - p[0]))));
                for step in -5..=5 {
                    let offset = ARRIVAL_WINDOW * step as f64 / 5.;
                    // 정차 중심에서는 차량문보다 넓은 고정 안전문 개구를 검사한다.
                    let half = if step == 0 { (train.door_width + 0.44).max(1.96) * 0.5 } else { train.door_width * 0.5 };
                    for car in 0..train.count as usize {
                        let center = c.car(st.d + offset, car as f64);
                        for z in train.doors_of(car) {
                            let door = (c.shift(center, -z) - st.d) * c.dir;
                            for &post in &posts {
                                let gap = (post - door).abs() - FOOT - half;
                                assert!(
                                    gap >= CLEAR,
                                    "dir {}, length {length}, offset {offset}, door {door}, post {post}, gap {gap}",
                                    c.dir
                                );
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(directions, [true; 2]);
    }
}

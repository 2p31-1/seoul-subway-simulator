//! 선로마다 자기 중심선. 다른 선로에서 떨어진 거리로 만들지 않고 지도의 way에 바로 맞춘 선이다
//! (scripts/seoul/centrelines.py). 곧은 선, 원곡선, 완화곡선으로만 되어 있어 지도의 점이 흔들려도 S자로 굽지 않는다.
//!
//! 옆 선로까지의 거리가 필요한 곳은 `Beside`로 두 선에서 재어 쓴다. docs/rail-map.md의 "선로마다 자기 중심선" 참고.
use crate::course::Course;
use crate::js;
use std::sync::{LazyLock, OnceLock};

/// 중심선의 한 줄: 거리, 자리, 방위(atan2(dz, dx)), 곡률(1/m, +는 오른쪽으로 돈다).
#[derive(Clone, Copy, Debug)]
struct Knot {
    s: f64,
    x: f64,
    z: f64,
    heading: f64,
    bend: f64,
}
/// 중심선 위의 한 자리.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub x: f64,
    pub z: f64,
    /// 달리는 쪽.
    pub dx: f64,
    pub dz: f64,
}
/// 한 선로의 중심선.
pub struct Centre {
    pub line: &'static str,
    pub road: &'static str,
    knots: Vec<Knot>,
    /// 가까운 자리를 어림할 때 훑는 `LOOK`마다의 자리.
    marks: OnceLock<Vec<[f64; 2]>>,
}
const LOOK: f64 = 40.;
static ALL: LazyLock<Vec<Centre>> = LazyLock::new(|| read(include_str!("../../data/centrelines.txt")));
/// 자료의 글을 읽는다. 앱에 싣지 않는 자료(data/centrelines-more.txt)는 시험이 이것으로 읽는다.
pub fn read(text: &'static str) -> Vec<Centre> {
    let mut out: Vec<Centre> = vec![];
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        if let Some(name) = line.strip_prefix("@ ") {
            let (line, road) = name.split_once(' ').expect("a road without its line");
            out.push(Centre { line, road, knots: vec![], marks: OnceLock::new() });
            continue;
        }
        let mut row = line.split(' ').map(|v| v.parse::<f64>().expect("a number"));
        let mut next = || row.next().expect("a short row");
        let knot = Knot { s: next(), x: next(), z: next(), heading: next(), bend: next() };
        out.last_mut().expect("a row before its road").knots.push(knot);
    }
    out
}
/// 묶음과 선로의 이름으로 찾은 중심선(scripts/seoul/centreline-ways.txt).
pub fn centre(line: &str, road: &str) -> &'static Centre {
    find(line, road).unwrap_or_else(|| panic!("no centre line {line} {road}"))
}
/// 자료에 없을 수도 있는 선로.
pub fn find(line: &str, road: &str) -> Option<&'static Centre> {
    ALL.iter().find(|c| c.line == line && c.road == road)
}
/// 한 방향 본선의 구간들. 땅 위로 여러 번 나오는 노선은 `down`, `down2`처럼 구간마다 나뉘어 있다.
pub fn sections(line: &str, way: &str) -> Vec<&'static Centre> {
    let part = |road: &str| road.strip_prefix(way).is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()));
    ALL.iter().filter(|c| c.line == line && part(c.road)).collect()
}
impl Centre {
    pub fn length(&self) -> f64 {
        self.knots[self.knots.len() - 1].s
    }
    /// 두 줄 사이는 자리, 방위, 곡률을 모두 잇는 5차식이다.
    pub fn at(&self, s: f64) -> Spot {
        let i = self.knots.partition_point(|k| k.s <= s).clamp(1, self.knots.len() - 1);
        let (a, b) = (&self.knots[i - 1], &self.knots[i]);
        let run = b.s - a.s;
        let t = (s - a.s) / run;
        let end = |k: &Knot| {
            let (sin, cos) = js::sin_cos(k.heading);
            let turn = k.bend * run * run;
            [[k.x, cos * run, -sin * turn], [k.z, sin * run, cos * turn]]
        };
        let (from, to) = (end(a), end(b));
        let [(x, dx), (z, dz)] = [0, 1].map(|k| {
            let ([p, v, f], [q, w, g]) = (from[k], to[k]);
            let c3 = 10. * (q - p) - 6. * v - 4. * w - 1.5 * f + 0.5 * g;
            let c4 = -15. * (q - p) + 8. * v + 7. * w + 1.5 * f - g;
            let c5 = 6. * (q - p) - 3. * (v + w) - 0.5 * (f - g);
            (p + t * (v + t * (f / 2. + t * (c3 + t * (c4 + t * c5)))), v + t * (f + t * (3. * c3 + t * (4. * c4 + t * 5. * c5))))
        });
        let long = js::hypot(&[dx, dz]);
        Spot { x, z, dx: dx / long, dz: dz / long }
    }
    /// 점에 가장 가까운 자리를 `LOOK` 간격으로 어림한 거리.
    pub fn nearest(&self, [x, z]: [f64; 2]) -> f64 {
        let spot = |s: f64| {
            let p = self.at(s);
            [p.x, p.z]
        };
        let marks = self.marks.get_or_init(|| js::through(0., self.length(), LOOK).map(spot).collect());
        let far = |[a, b]: [f64; 2]| (a - x) * (a - x) + (b - z) * (b - z);
        let (i, _) = marks.iter().enumerate().min_by(|a, b| far(*a.1).total_cmp(&far(*b.1))).expect("a road of no length");
        i as f64 * LOOK
    }
    /// 이 자리에서 도는 빠르기(1/m). 두 줄 사이에서는 고르게 바뀐다.
    pub fn bend(&self, s: f64) -> f64 {
        let i = self.knots.partition_point(|k| k.s <= s).clamp(1, self.knots.len() - 1);
        let (a, b) = (&self.knots[i - 1], &self.knots[i]);
        a.bend + (b.bend - a.bend) * js::max(0., js::min(1., (s - a.s) / (b.s - a.s)))
    }
}

/// 한 선형에서 옆 선로까지의 거리를 `PITCH`마다 잰 것. 오른쪽이 +다. 수직선이 그 선로와 만나지 않는 곳은 비어 있다.
#[derive(Default)]
pub struct Beside(Vec<Part>);
struct Part {
    from: f64,
    at: Vec<f64>,
}
const PITCH: f64 = 5.;
/// 이보다 멀면 옆 선로로 보지 않는다.
const REACH: f64 = 200.;
impl Beside {
    pub fn of(c: &Course, road: &Centre) -> Self {
        let marks: Vec<(f64, Spot)> = js::through(0., road.length(), LOOK).map(|s| (s, road.at(s))).collect();
        // 가장 가까운 점까지의 어림(제곱)과, 그 점이 옆 선로로 볼 만큼 가까우면 그 거리.
        let nearest = |x: f64, z: f64| {
            let far = |p: &Spot| js::hypot(&[p.x - x, p.z - z]);
            // 노선마다 수백만 번 재므로 제곱으로 먼저 거른다. 반올림으로 차례가 바뀔 만큼 가까운 것만 거리로 견주어 고르는 것은 같다.
            let square = |p: &Spot| (p.x - x) * (p.x - x) + (p.z - z) * (p.z - z);
            let least = marks.iter().map(|m| square(&m.1)).fold(f64::INFINITY, f64::min);
            if least > (REACH + LOOK) * (REACH + LOOK) * (1. + 1e-9) {
                return (least, None);
            }
            let close = marks.iter().filter(|m| square(&m.1) <= least * (1. + 1e-9));
            (least, close.min_by(|a, b| far(&a.1).total_cmp(&far(&b.1))).filter(|m| far(&m.1) < REACH + LOOK).map(|m| m.0))
        };
        let mut out: Vec<Part> = vec![];
        let mut last: Option<f64> = None;
        // 마지막으로 훑은 자리와 거기서 가장 가까운 점까지의 거리. 그만큼 다가가기 전에는 다시 훑지 않아도 답이 없다.
        let mut away: Option<([f64; 2], f64)> = None;
        // 종점의 승강장은 선형의 두 끝 밖까지 이어진다.
        const OUT: f64 = 300.;
        let count = ((c.length + 2. * OUT) / PITCH) as usize;
        for i in 0..=count {
            let d = i as f64 * PITCH - OUT;
            if last.is_none() && i % 10 != 0 {
                continue;
            }
            let p = c.frame(d);
            // 상행의 선형에서 재면 중심선을 거꾸로 따라간다.
            let guess = last.or_else(|| {
                if let Some(([x, z], far)) = away {
                    let gone = ((p.x - x) * (p.x - x) + (p.z - z) * (p.z - z)).sqrt();
                    // 1 m는 반올림의 여유다.
                    if gone + REACH + LOOK + 1. < far {
                        return None;
                    }
                }
                let (least, found) = nearest(p.x, p.z);
                away = Some(([p.x, p.z], least.sqrt()));
                found
            });
            let found = guess.and_then(|s| across(road, s, [p.x, p.z], [p.dx, p.dz]));
            let Some((s, x)) = found else {
                last = None;
                continue;
            };
            if last.is_none() {
                out.push(Part { from: d, at: vec![] });
            }
            last = Some(s);
            out.last_mut().expect("a part was just added").at.push(x * c.layout_sign(d));
        }
        Self(out)
    }
    /// `d`에서 이 선로가 옆에 있는 구간의 끝까지. 없는 곳에서는 0이다.
    pub fn room(&self, d: f64) -> f64 {
        let ends = self.0.iter().map(|p| js::min(d - p.from, p.from + (p.at.len() - 1) as f64 * PITCH - d));
        ends.fold(0., js::max)
    }
    /// 거리 `d`에서 잰 값. 이웃한 네 값을 지나는 매끄러운 곡선으로 읽는다.
    pub fn at(&self, d: f64) -> Option<f64> {
        let part = self.0.iter().find(|p| d >= p.from && d <= p.from + (p.at.len() - 1) as f64 * PITCH)?;
        let last = part.at.len() - 1;
        if last == 0 {
            return Some(part.at[0]);
        }
        let t = (d - part.from) / PITCH;
        let i = (t as usize).min(last - 1);
        let t = t - i as f64;
        let (p, q) = (part.at[i], part.at[i + 1]);
        let u = if i > 0 { (q - part.at[i - 1]) / 2. } else { q - p };
        let v = if i + 2 <= last { (part.at[i + 2] - p) / 2. } else { q - p };
        let (t2, t3) = (t * t, t * t * t);
        Some(p * (2. * t3 - 3. * t2 + 1.) + u * (t3 - 2. * t2 + t) + q * (3. * t2 - 2. * t3) + v * (t3 - t2))
    }
}
/// `p`에서 `way`에 수직인 선이 중심선과 만나는 거리와, 거기까지의 오른쪽 거리.
pub fn across(road: &Centre, mut s: f64, p: [f64; 2], way: [f64; 2]) -> Option<(f64, f64)> {
    for _ in 0..12 {
        let q = road.at(s);
        let left = (q.x - p[0]) * way[0] + (q.z - p[1]) * way[1];
        let toward = q.dx * way[0] + q.dz * way[1];
        // 60도 넘게 돌아선 선로는 나란하지 않다.
        if js::abs(toward) < 0.5 {
            return None;
        }
        s -= left / toward;
        if s < 0. || s > road.length() {
            return None;
        }
        if js::abs(left) < 1e-4 {
            let q = road.at(s);
            let x = (q.z - p[1]) * way[0] - (q.x - p[0]) * way[1];
            return (js::abs(x) < REACH).then_some((s, x));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::way::{far_siding_at, gap_at, siding_at};
    use super::super::l1::{fast, four, laid_beside, passing_mains, suwon_yard};
    use crate::seoul::network::Database;

    /// 줄기를 짓는 동안 옆 노선을 물으면 그 노선이 다시 이 줄기를 지어 스택이 넘친다. 노선마다 처음부터 지어 본다.
    #[test]
    fn a_trunk_is_built_without_asking_the_lines_beside_it() {
        let read = || Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for (key, name) in [("K1S", "수원"), ("K1", "용산"), ("Kc", "용산")] {
            let [c, back] = read().trunk(key);
            let d = c.stations.iter().find(|s| s.stop.name == name).unwrap().d - 280.;
            println!("{key} {name} 북쪽 280 m: 상행 {:.2} m, 옮긴 자리 {:.2} m", gap_at(&c, d), c.frame(d).onto(gap_at(&c, d) * c.layout_sign(d)));
            assert!(back.length > 0. && !c.track.others.as_ref().unwrap().courses().is_empty());
        }
    }
    /// 줄과 줄 사이에서도 길이가 거리와 맞고, 적은 곡률보다 급히 돌지 않는다.
    #[test]
    fn the_centre_lines_run_smoothly() {
        assert!(ALL.len() >= 6);
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut open: std::collections::HashMap<&str, std::collections::HashSet<(i32, i32)>> = Default::default();
        let cell = |x: f64, z: f64| ((x / 50.).floor() as i32, (z / 50.).floor() as i32);
        for key in super::super::pairs::LINES {
            let [c, _] = db.trunk(key);
            let spots = open.entry(key).or_default();
            for d in js::through(0., c.length, 20.).into_iter().filter(|d| !c.tunnel(*d)) {
                let p = c.frame(d);
                let (i, j) = cell(p.x, p.z);
                spots.extend((-1..=1).flat_map(|u| (-1..=1).map(move |v| (i + u, j + v))));
            }
        }
        for c in ALL.iter() {
            let mut worst: (f64, f64) = (0., 0.);
            let mut before = c.at(0.);
            for s in js::through(1., c.length() - 1., 1.) {
                let p = c.at(s);
                let step = js::hypot(&[p.x - before.x, p.z - before.z]);
                assert!((step - 1.).abs() < 0.02, "{} {} {s}: {step}", c.line, c.road);
                let turn = before.dx * p.dz - before.dz * p.dx;
                let off = (turn - c.bend(s - 0.5)).abs();
                if off > worst.0 {
                    worst = (off, s);
                }
                // 두 선로 노선의 중심선은 앱이 쓰지 않는 굴 안까지 이어져 있고, 거기에는 더 급한 곳이 있다. 땅 위의 옆 선로에는
                // 분기기의 꺾임이 든다.
                let least = match c.line {
                    line if line.starts_with("gyeong") => 180.,
                    // 경전철은 거리의 모퉁이를 30 m 언저리로 돈다.
                    "Kb" | "KjD" => 25.,
                    _ => 40.,
                };
                let used = open.get(c.line).is_none_or(|spots| spots.contains(&cell(p.x, p.z)));
                assert!(!used || turn.abs() < 1. / least, "{} {} {s}: R {:.0}", c.line, c.road, 1. / turn);
                before = p;
            }
            assert!(worst.0 < 4e-4, "{} {}: {worst:?}", c.line, c.road);
        }
    }
    /// 옆 거리로 되짚은 자리가 중심선 위에 있다.
    #[test]
    fn a_distance_beside_leads_back_to_the_road() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1S");
        for name in ["main1-down", "main1-up", "main2-up"] {
            let road = centre("gyeongbu", name);
            let beside = Beside::of(&c, road);
            let mut count = 0;
            for d in js::through(0., c.length, 23.) {
                let Some(x) = beside.at(d) else { continue };
                // 땅에서 잰 거리라 배치의 좌표로 되돌려 놓는다.
                let p = c.place(d, c.frame(d).flat(x * c.layout_sign(d)), 0.);
                let (_, off) = across(road, road.nearest([p.x, p.z]), [p.x, p.z], [p.dx, p.dz]).expect("beside the road");
                assert!(off.abs() < 0.03, "{name} {d}: {off}");
                count += 1;
            }
            assert!(count > 3000, "{name}: {count}");
        }
    }
    type Road = (&'static str, fn(&Course, f64) -> f64);
    /// 한 역에서 옆 선로의 중심선 이름과, 장면이 그 선로를 두는 자리.
    fn laid(key: &str, code: &str) -> Vec<Road> {
        // 경원선의 역 번호는 124까지다.
        if key == "K1" && code.parse::<u32>().is_ok_and(|n| n < 125) {
            return vec![("down", |_, _| 0.), ("up", gap_at)];
        }
        if key == "K1" {
            return vec![("local-down", |_, _| 0.), ("fast-down", |c, d| fast(c, d)[0]), ("fast-up", |c, d| fast(c, d)[1]), ("local-up", gap_at)];
        }
        let up: Road = ("main2-up", gap_at);
        match code {
            // 안쪽의 두 선로는 3번과 8번이고 본선은 그 사이를 지난다.
            "P155" => vec![("main2-down", |_, _| 0.), ("main1-down", |c, d| suwon_yard(c, d).unwrap()[1]), ("main1-up", |c, d| suwon_yard(c, d).unwrap()[2]), ("fast-down", |c, d| laid_beside(c, d)[0]), ("fast-up", |c, d| laid_beside(c, d)[1]), up],
            // 완행은 1번에 서고 급행이 2번의 본선에 선다.
            "P157" => vec![("byeongjeom-1", |_, _| 0.), ("main1-down", |c, d| passing_mains(c, d).unwrap()[0]), ("main1-up", |c, d| passing_mains(c, d).unwrap()[1]), up],
            "P168" => vec![("main2-down", |_, _| 0.), ("main1-down", |c, d| passing_mains(c, d).unwrap()[0]), ("main1-up", |c, d| passing_mains(c, d).unwrap()[1]), up],
            // 천안부터는 완행만 이 줄기를 달리고, 옆 선로는 역마다 따로 잰 대피선이다.
            "P169" | "P170" | "P171" | "P172" | "P173" | "P174" | "P175" | "P176" | "P177" => vec![("main2-down", |_, _| 0.), up],
            _ => vec![("main2-down", |_, _| 0.), ("main1-down", |c, d| laid_beside(c, d)[0]), ("main1-up", |c, d| laid_beside(c, d)[1]), up],
        }
    }
    /// 한 역의 앞뒤에서 장면의 선로가 제 중심선에서 벗어난 거리(m)와 방향의 차이(도) 가운데 가장 큰 것과 그 자리, 잰 점의 수.
    /// 중심선이 끝난 뒤는 세지 않는다.
    fn strays(c: &Course, st: &crate::course::Platform, name: &str, lateral: fn(&Course, f64) -> f64, reach: f64) -> ([[f64; 2]; 2], usize) {
        let line = match (c.line.code.as_str(), name) {
            ("K1", "down" | "up") => "gyeongwon",
            ("K1", _) => "gyeongin",
            (_, "fast-down" | "fast-up") => "suwon",
            _ => "gyeongbu",
        };
        let road = centre(line, name);
        let spot = |d: f64| {
            let p = c.place(d, lateral(c, d) * c.layout_sign(d), 0.);
            [p.x, p.z]
        };
        let (mut worst, mut count) = ([[0f64; 2]; 2], 0);
        for d in js::through(st.d - reach, st.d + reach, 5.) {
            let ([a, b], [x, z]) = ([spot(d - 5.), spot(d + 5.)], spot(d));
            let run = js::hypot(&[b[0] - a[0], b[1] - a[1]]);
            let way = [(b[0] - a[0]) / run, (b[1] - a[1]) / run];
            let Some((s, off)) = across(road, road.nearest([x, z]), [x, z], way) else { continue };
            count += 1;
            let q = road.at(s);
            let turn = js::abs(way[0] * q.dz - way[1] * q.dx).to_degrees();
            for (w, v) in worst.iter_mut().zip([js::abs(off), turn]) {
                if v > w[0] {
                    *w = [v, d - st.d];
                }
            }
        }
        (worst, count)
    }
    /// 네 선로 역의 승강장 옆과 앞뒤 200 m에서 급행 두 선로와 상행이 제 중심선을 달린다. 방향이 0.2도 안으로 같으면
    /// 지도에 없는 S자도 없다.
    #[test]
    fn the_roads_beside_a_platform_keep_to_their_own_lines() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut bad = vec![];
        let mut look = |key: &str, c: &Course, st: &crate::course::Platform, name: &str, lateral, reach: f64| {
            let ([[off, at], [turn, there]], count) = strays(c, st, name, lateral, reach);
            let told = format!("{key} {} {name}: {off:.2} m ({at:+.0}), {turn:.2}도 ({there:+.0}), {count}점", st.stop.name);
            println!("{told}");
            if off > 0.3 || turn > 0.2 || count == 0 {
                bad.push(told);
            }
        };
        // 용산~구로는 구내의 시험이 본다.
        for (key, least) in [("K1S", 20), ("K1", 40)] {
            let [c, _] = db.trunk(key);
            let elsewhere = |s: &crate::course::Platform| {
                let code = s.stop.code.as_str();
                if key == "K1" { c.tunnel(s.d) || matches!(code, "134" | "135" | "136" | "137" | "138" | "139" | "140" | "141" | "161") } else { four(&c, s.d).is_none() && laid(key, code).len() > 2 && code != "P157" }
            };
            let mut seen = 0;
            for st in c.stations.iter().filter(|s| !elsewhere(s) && crate::seoul::trunk::beside_view(&c, s.d).is_none()) {
                let roads = laid(key, &st.stop.code);
                // 소요산의 북쪽에는 중심선이 없다.
                let (name, lateral) = *roads.last().expect("a station without roads");
                if strays(&c, st, name, lateral, 0.).1 == 0 {
                    println!("{key} {}: 중심선이 없음", st.stop.name);
                    continue;
                }
                seen += 1;
                for (name, lateral) in roads {
                    look(key, &c, st, name, lateral, 200.);
                }
            }
            assert!(seen >= least, "{key} {seen}");
            // 급행이 서는 병점의 2번도 본선이다.
            if let Some(st) = c.stations.iter().find(|s| s.stop.code == "P157") {
                look(key, &c, st, "main2-down", siding_at, 100.);
            }
        }
        assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
    }
    /// 용산~구로의 구내에서도 여섯 선로가 제 중심선에 있다. 구내의 두 끝 100 m는 옆 모형에서 옮겨 오는 자리다.
    #[test]
    fn the_roads_of_the_yards_keep_to_their_own_lines() {
        use super::super::l1::{main_line, south};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1");
        let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
        let (from, to) = (at("134") + 100., at("141") + 45.);
        let mut bad = vec![];
        for (name, lateral) in [
            ("main2-down", (|c, d| south(c, d)[0]) as fn(&Course, f64) -> f64),
            ("main2-up", |c, d| south(c, d)[1]),
            ("main3-down", |c, d| fast(c, d)[0]),
            ("main3-up", |c, d| fast(c, d)[1]),
            ("main1-down", |c, d| main_line(c, d)[0]),
            ("main1-up", |c, d| main_line(c, d)[1]),
        ] {
            let (mut count, mut last) = (0, f64::NEG_INFINITY);
            for d in js::through(from, to, 5.) {
                // 급행은 구로 앞에서 경인선의 선로로 간다. 경부3선의 상행은 6번에서 온 선로다.
                let road = match name {
                    "main3-down" if d > at("141") - 510. => centre("gyeongin", "fast-down"),
                    "main3-up" if d > at("141") - 510. => centre("gyeongin", "fast-up"),
                    _ => centre("gyeongbu", name),
                };
                let p = c.place(d, lateral(&c, d) * c.layout_sign(d), 0.);
                // 급행 선로는 용산의 승강장에서 끝난다.
                let Some((_, off)) = across(road, road.nearest([p.x, p.z]), [p.x, p.z], [p.dx, p.dz]) else { continue };
                count += 1;
                if js::abs(off) > 0.1 {
                    println!("{name} {:.0} m: 배치 {:.2}, 옆 선로 {:.2?}, 벗어남 {off:+.2} m", d - at("135"), lateral(&c, d), super::super::l1::own_places(&c, d).unwrap_or_default());
                }
                if js::abs(off) > 0.3 {
                    if d - last > 5.5 {
                        let st = c.nearest(d);
                        bad.push(format!("{name} {} {:+.0} m부터 {off:+.2} m", st.stop.name, d - st.d));
                    }
                    last = d;
                }
            }
            assert!(count > 1000, "{name}: {count}");
        }
        assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
    }
    /// 용산의 승강장 북쪽에서 급행 상행의 중심선이 시작하는 자리. 배치에서 중심선으로 옮겨 가는 동안에도 지도의 선로를 벗어나지 않는다.
    #[test]
    fn the_up_express_road_before_yongsan_keeps_to_its_own_line() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1");
        let yongsan = c.stations.iter().find(|s| s.stop.code == "135").unwrap().d;
        let road = centre("gyeongbu", "main3-up");
        let (mut count, mut bad) = (0, vec![]);
        for t in js::through(-170., -120., 5.) {
            let d = yongsan + t;
            let p = c.place(d, fast(&c, d)[1] * c.layout_sign(d), 0.);
            let Some((_, off)) = across(road, road.nearest([p.x, p.z]), [p.x, p.z], [p.dx, p.dz]) else { continue };
            count += 1;
            if js::abs(off) > 0.2 {
                bad.push(format!("{t:+} m: {off:+.2} m"));
            }
        }
        assert!(count >= 10, "{count}");
        assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
    }
    /// 남영의 승강장 옆과 그 북쪽에서도 완행 상행과 두 본선이 제 중심선에 있다. 배치의 간격을 그대로 땅에 놓으면 승강장 북쪽 끝에서
    /// 완행 상행이 본선 하행에 3.5 m까지 붙는다. 지도에서는 4 m가 넘는다.
    #[test]
    fn the_roads_beside_namyeong_keep_to_their_own_lines() {
        use super::super::l1::{main_line, south};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1");
        let namyeong = c.stations.iter().find(|s| s.stop.code == "134").unwrap().d;
        let mut bad = vec![];
        for t in js::through(-230., 100., 5.) {
            let d = namyeong + t;
            let ([_, up], [down, far]) = (south(&c, d), main_line(&c, d));
            let [up, down, far] = [up, down, far].map(|x| c.place(d, x * c.layout_sign(d), 0.));
            for (name, p) in [("main2-up", &up), ("main1-down", &down), ("main1-up", &far)] {
                let road = centre("gyeongbu", name);
                let (_, off) = across(road, road.nearest([p.x, p.z]), [p.x, p.z], [p.dx, p.dz]).expect("the line runs past Namyeong");
                if js::abs(off) > 0.1 {
                    bad.push(format!("{name} {t:+} m: {off:+.2} m"));
                }
            }
            let apart = js::hypot(&[up.x - down.x, up.z - down.z]);
            if apart < 3.9 {
                bad.push(format!("{t:+} m: 완행 상행과 본선 하행의 사이 {apart:.2} m"));
            }
        }
        assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
    }
    /// 상행 열차가 달리는 자리도 같은 중심선이고, 거기서 본 이웃 선로도 같은 자리다.
    #[test]
    fn both_ways_see_the_same_lines() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut worst: (f64, String) = (0., String::new());
        for key in ["K1S", "K1"] {
            let [c, back] = db.trunk(key);
            for st in c.stations.iter().filter(|s| super::super::l1::own_places(&c, s.d).is_some()) {
                for d in js::through(st.d - 200., st.d + 200., 10.) {
                    let there = c.length - d;
                    for x in [0., siding_at(&c, d), far_siding_at(&c, d), gap_at(&c, d)] {
                        let p = c.place(d, x * c.layout_sign(d), 0.);
                        let q = back.place(there, (gap_at(&c, d) - x) * back.layout_sign(there), 0.);
                        // 두 선로가 벌어지는 곳에서는 상행의 수직선이 기울어, 같은 선로의 조금 앞뒤를 잰다. 선로를 가로질러 견준다.
                        let r = c.place(d + 1., x * c.layout_sign(d), 0.);
                        let run = js::hypot(&[r.x - p.x, r.z - p.z]);
                        let off = js::abs((q.z - p.z) * (r.x - p.x) - (q.x - p.x) * (r.z - p.z)) / run;
                        if off > worst.0 {
                            worst = (off, format!("{key} {} {:+.0} m {x:.1}", st.stop.name, d - st.d));
                        }
                    }
                }
            }
        }
        assert!(worst.0 < 0.02, "{worst:?}");
    }
    /// 줄기를 타는 계통의 장면도 줄기와 같은 자리에 네 선로를 놓는다.
    #[test]
    fn the_lines_on_a_trunk_see_the_same_places() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut worst: (f64, String) = (0., String::new());
        for key in ["K1S", "K1D"] {
            let [c, _] = db.trunk(key);
            let mut count = 0;
            for d in js::through(0., c.length, 50.) {
                let Some((trunk, at, own)) = crate::seoul::trunk::beside_view(&c, d) else { continue };
                if own != 0. {
                    continue;
                }
                count += 1;
                let turn = trunk.layout_sign(at) * c.layout_sign(d);
                for x in [-5., 5., gap_at(trunk, at), 20.] {
                    let p = trunk.place(at, x * trunk.layout_sign(at), 0.);
                    let q = c.place(d, x * turn * c.layout_sign(d), 0.);
                    let off = js::hypot(&[p.x - q.x, p.z - q.z]);
                    if off > worst.0 {
                        worst = (off, format!("{key} {} {:+.0} m {x:.1}", c.nearest(d).stop.name, d - c.nearest(d).d));
                    }
                }
            }
            assert!(count > 800, "{key}: {count}");
        }
        assert!(worst.0 < 0.02, "{worst:?}");
    }
    /// 신길의 승강장 옆에서 간선열차가 달리는 두 본선이, 어느 계통의 어느 쪽에서 보아도 제 중심선에 있다. 본선을 옮기는 목록에 한
    /// 표본에서 들이면 줄기와 표본이 어긋난 신창 방면의 두 방향에서만 0.3 m 가까이 벗어나, 열차가 옆으로 튄다.
    #[test]
    fn the_mains_at_singil_are_in_the_same_place_from_every_train() {
        use super::super::l1::open_roads;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut worst: (f64, String) = (0., String::new());
        for key in ["K1", "K1S"] {
            for c in db.trunk(key) {
                let st = c.stations.iter().find(|s| s.stop.code == "138").unwrap();
                for t in js::through(-80., 80., 1.) {
                    let d = st.d + t * c.dir;
                    let [.., down, up] = open_roads(&c, d).expect("the mains run past Singil");
                    for (name, [x, _]) in [("main1-down", down), ("main1-up", up)] {
                        let p = c.place(d, x * c.layout_sign(d), 0.);
                        let road = centre("gyeongbu", name);
                        let (_, off) = across(road, road.nearest([p.x, p.z]), [p.x, p.z], [p.dx, p.dz]).expect("beside the road");
                        if js::abs(off) > worst.0 {
                            worst = (js::abs(off), format!("{key} {:+} {name} {t:+.0} m", c.dir));
                        }
                    }
                }
            }
        }
        assert!(worst.0 < 0.1, "{worst:?}");
    }
    /// 수원 북쪽에서 간선열차가 달리는 두 본선이, 어느 쪽에서 보아도 제 중심선에 있다.
    #[test]
    fn the_mains_north_of_suwon_keep_to_their_own_lines() {
        use crate::scene::wide_yards::suwon_main;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut worst: (f64, String) = (0., String::new());
        for c in db.trunk("K1S") {
            let st = c.stations.iter().find(|s| s.stop.code == "P155").unwrap();
            for t in js::through(-1050., 200., 5.) {
                let d = st.d + t * c.dir;
                for (name, down) in [("main1-down", true), ("main1-up", false)] {
                    let p = c.place(d, suwon_main(&c, st, d, down).unwrap() * c.layout_sign(d), 0.);
                    let road = centre("gyeongbu", name);
                    let (_, off) = across(road, road.nearest([p.x, p.z]), [p.x, p.z], [p.dx, p.dz]).expect("beside the road");
                    if js::abs(off) > worst.0 {
                        worst = (js::abs(off), format!("{} {name} {t:+.0} m", c.dir));
                    }
                }
            }
        }
        assert!(worst.0 < 0.3, "{worst:?}");
    }
}

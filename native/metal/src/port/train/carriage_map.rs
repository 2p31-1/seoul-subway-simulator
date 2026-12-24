//! src/train/carriage-map.ts: the printed line maps of the cars.
use super::carriage_diagram::{interchange, strip_positions};
use super::passenger_art::{index_of, line_ink, line_of, route};
use super::printing::StopLabel;
use crate::canvas::*;
use crate::js;
use crate::lines::{Line, Network};
use crate::operators::{self, Operator, Slot};
use crate::seoul::network::boardable;
use crate::seoul::stock::{seoul_label, stock};
use std::borrow::Cow;
use std::collections::HashMap;

// Keep the existing portrait labels and line 2 fleet-number UVs intact.
// The long route strip has a separate row at its installed aspect ratio.
pub const STRIP_HEIGHT: f64 = 396.;
pub const ATLAS_HEIGHT: f64 = 4096.;

const INK: Ink = css("#202730");
const PAPER: Ink = css("#fafaf8");
const METRO: Stack = &["서울알림체", "Seoul Alrim", "Seoul", "Apple SD Gothic Neo", "Noto Sans KR", "sans-serif"];
const RAIL: Stack = &["Rail", "Apple SD Gothic Neo", "Noto Sans KR", "sans-serif"];
fn colour(key: &str) -> Ink {
    line_ink(line_of(key)).unwrap_or(css("#253944"))
}
fn is_korail(key: &str) -> bool {
    matches!(line_of(key), "K1" | "Kc" | "Kd" | "Kf" | "Kh" | "Ki")
}

/// A station as a map prints it.
struct Mark<'a> {
    name: &'a str,
    en: &'a str,
    code: &'a str,
    /// Lines to change to, in order.
    links: Vec<&'a str>,
}
struct Printed<'a> {
    main: Vec<Mark<'a>>,
    branches: Vec<Vec<Mark<'a>>>,
}
// The printed map survives reversals, skips and short workings. Never draw
// through a branch by concatenating the booked train's calling points.
fn printed_routes<'a>(code: &'a str, stops: &'a [StopLabel], network: Option<&'a Network>) -> Printed<'a> {
    let line = line_of(code);
    let row = |key: &str| match route(network, key) {
        Some(l) => &l.stops[..],
        None if key == code => stops,
        None => &[],
    };
    let base = if row(line).is_empty() { stops } else { row(line) };
    let mut main: Vec<&StopLabel> = base.iter().collect();
    let mut branches: Vec<Vec<&StopLabel>> = Vec::new();
    let branch = |branches: &mut Vec<Vec<&'a StopLabel>>, key: &str, name: &str, back: bool| {
        let row = row(key);
        if std::ptr::eq(row, base) || !base.iter().any(|s| s.name == name) {
            return;
        }
        let Some(index) = row.iter().position(|s| s.name == name) else { return };
        let part: Vec<_> = if back { row[..=index].iter().rev().collect() } else { row[index..].iter().collect() };
        if part.len() > 1 {
            branches.push(part);
        }
    };
    match line {
        "K1" => {
            branch(&mut branches, "K1S", "구로", false);
            for (key, junction) in [("K1D", "병점"), ("K1G", "금천구청")] {
                let start = branches.first().and_then(|b| b.iter().find(|s| s.name == junction)).copied();
                if let (Some(start), Some(last)) = (start, row(key).last()) {
                    branches.push(vec![start, last]);
                }
            }
        }
        "K2" => {
            branch(&mut branches, "K2S", "성수", false);
            branch(&mut branches, "K2D", "신도림", false);
        }
        "K5" => branch(&mut branches, "K5M", "강동", false),
        "Kc" => {
            branch(&mut branches, "KcS", "가좌", false);
            let (border, tour) = (row("KcN"), row("KcD"));
            if let (Some(first), Some(last)) = (border.first(), border.last())
                && main.first().is_some_and(|s| s.name == first.name)
            {
                let tour = if tour.first().is_some_and(|s| s.name == last.name) { &tour[1..] } else { &[] };
                main = tour.iter().rev().chain(border[1..].iter().rev()).chain(main).collect();
            }
        }
        "Kf" => branch(&mut branches, "KfG", "상봉", true),
        "Kj" if !row("KjD").is_empty() => main = row("KjD").iter().collect(),
        "Ko" if code == "KoS" => main = stops.iter().collect(),
        _ => {}
    }

    let mut stations: HashMap<Cow<str>, Vec<&str>> = HashMap::new();
    for other in network.into_iter().flatten() {
        let variant = line_of(&other.code);
        if variant == line || variant == "Kp" || other.code == "K9X" {
            continue;
        }
        for s in &other.stops {
            let lines = stations.entry(interchange(&other.code, &s.name)).or_default();
            if !lines.contains(&variant) {
                lines.push(variant);
            }
        }
    }
    let marks = |row: Vec<&'a StopLabel>| -> Vec<Mark<'a>> {
        let mark = |s: &'a StopLabel| {
            let mut links = stations.get(&interchange(line, &s.name)).cloned().unwrap_or_default();
            for c in s.transfers.iter().flatten() {
                let group = line_of(c);
                if group != line && group != "Kp" && stock(group).is_some() && !links.contains(&group) {
                    links.push(group);
                }
            }
            links.sort();
            Mark { name: &s.name, en: &s.en, code: &s.code, links }
        };
        row.into_iter().map(mark).collect()
    };
    Printed { main: marks(main), branches: branches.into_iter().map(marks).collect() }
}

/// One station of the system map, whatever the number of lines there.
struct Node<'a> {
    name: &'a str,
    pos: [f64; 2],
    lines: Vec<&'a str>,
    /// Some line other than the circle ends here.
    terminal: bool,
}
#[derive(Default)]
struct Nodes<'a> {
    list: Vec<Node<'a>>,
    at: HashMap<Cow<'a, str>, usize>,
}
impl<'a> Nodes<'a> {
    fn find(&self, id: &str) -> Option<usize> {
        self.at.get(id).copied()
    }
    fn add(&mut self, id: Cow<'a, str>, name: &'a str, pos: [f64; 2]) -> usize {
        let at = self.list.len();
        self.list.push(Node { name, pos, lines: Vec::new(), terminal: false });
        self.at.insert(id, at);
        at
    }
}

fn print(p: &Pen, family: Stack, msg: impl AsRef<str>, x: f64, y: f64, size: f64, color: Ink, max: f64, bold: f64) {
    p.set_font(Font::new(family, bold as u16, size));
    p.set_fill_style(color);
    p.fill_text(msg.as_ref(), x, y, max);
}
fn line(p: &Pen, color: Ink, w: f64, points: &[[f64; 2]]) {
    p.set_stroke_style(color);
    p.set_line_width(w);
    p.begin_path();
    for (i, &[x, y]) in points.iter().enumerate() {
        if i != 0 { p.line_to(x, y) } else { p.move_to(x, y) }
    }
    p.stroke();
}
fn dot(p: &Pen, x: f64, y: f64, r: f64, color: Ink) {
    p.set_fill_style(color);
    p.begin_path();
    p.arc(x, y, r, 0., 2. * js::PI);
    p.fill();
}
fn badge(p: &Pen, key: &str, x: f64, y: f64, r: f64) {
    let id = seoul_label(key).short;
    dot(p, x, y, r, colour(key));
    print(p, METRO, id, x, y + 0.4, r * 1.37, css("#fff"), r * 1.8, 800.);
}
fn span(i: f64, n: f64, x0: f64, x1: f64) -> f64 {
    x0 + (x1 - x0) * i / js::max(1., n - 1.)
}
// The Line 2 marker board above the doors is asymmetric. The two branches
// turn up the left and right edges. The upper track steps down at Euljiro.
// https://sanjeff.pixnet.net/blog/posts/30581442
fn circle_strip<'a>(p: &Pen, main: &'a [Mark<'a>], branches: &'a [Vec<Mark<'a>>]) {
    let family = METRO;
    let tint = css("#087f47");
    let left = 430.;
    let right = 1760.;
    let ring = match main {
        [first, rest @ .., last] if first.name == last.name => &main[..=rest.len()],
        _ => main,
    };
    let find = |name: &str| ring.iter().position(|s| s.name == name).expect("a station of the circle");
    let track = |a: &str, b: &str| -> Vec<&Mark> {
        let (i, j) = (find(a), find(b));
        if i <= j { ring[i..=j].iter().collect() } else { ring[i..].iter().chain(&ring[..=j]).collect() }
    };
    // In the order of drawing. A stop of a branch is another one than its
    // namesake on the circle.
    let mut coords: Vec<(&Mark, [f64; 2])> = Vec::new();
    fn set<'a>(coords: &mut Vec<(&'a Mark<'a>, [f64; 2])>, stop: &'a Mark<'a>, at: [f64; 2]) {
        match coords.iter_mut().find(|c| std::ptr::eq(c.0, stop)) {
            Some(c) => c.1 = at,
            None => coords.push((stop, at)),
        }
    }
    let mut row = |stops: Vec<&'a Mark<'a>>, x0: f64, x1: f64, y: f64| {
        let n = stops.len() as f64;
        for (i, s) in stops.into_iter().enumerate() {
            set(&mut coords, s, [span(i as f64, n, x0, x1), y]);
        }
    };
    let [seongsu, sinjeong] = branches else { return };
    row(track("문래", "을지로3가"), left, 1264., 116.);
    row(track("을지로4가", "성수"), 1334., right, 195.);
    for (name, x, y) in [("건대입구", right, 260.), ("대림", left, 260.), ("신도림", left, 195.)] {
        row(vec![&ring[find(name)]], x, x, y);
    }
    row(track("구의", "구로디지털단지"), right, left, 326.);
    row(seongsu[1..2].iter().collect(), right, right, 135.);
    row(seongsu[2..].iter().collect(), right, 1600., 78.);
    row(sinjeong[1..4].iter().collect(), left - 84., 182., 195.);
    row(sinjeong[4..].iter().collect(), 182., 182., 116.);
    let route = |coords: &[(&Mark, [f64; 2])], stops: &[&Mark]| {
        let at = |s: &Mark| coords.iter().find(|c| std::ptr::eq(c.0, s)).expect("a placed station").1;
        let positions: Vec<[f64; 2]> = stops.iter().map(|s| at(s)).collect();
        line(p, tint, 16., &positions);
        for pair in positions.windows(2) {
            let ([a, b], [x, y]) = (pair[0], pair[1]);
            p.save();
            p.translate((a + x) / 2., (b + y) / 2.);
            p.rotate(js::atan2(y - b, x - a));
            for d in [-1., 1.] {
                p.set_fill_style(css("#a2d5ad"));
                p.begin_path();
                p.move_to(d * 12., 0.);
                p.line_to(d * 4., 5.);
                p.line_to(d * 4., -5.);
                p.fill();
            }
            p.restore();
        }
    };
    let around: Vec<&Mark> = ring.iter().chain(&ring[..1]).collect();
    route(&coords, &around);
    for (branch, x) in [(seongsu, right), (sinjeong, left)] {
        coords.push((&branch[0], [x, 195.]));
        route(&coords, &branch.iter().collect::<Vec<_>>());
        coords.pop();
    }
    for &(s, [x, y]) in &coords {
        let links = &s.links;
        dot(p, x, y, 14., if !links.is_empty() { css("#152a42") } else { tint });
        dot(p, x, y, 11., if !links.is_empty() { css("#f4df90") } else { css("#f6f7ea") });
        print(p, family, s.code, x, y + 1., 10., INK, 20., 650.);
        p.save();
        p.translate(x + 8., y - 16.);
        p.rotate(-0.74);
        p.set_text_align(Align::Left);
        let limit = if x == right {
            85.
        } else if y == 78. {
            60.
        } else if y == 195. {
            106.
        } else {
            109.
        };
        print(p, family, s.name, 0., 0., 18., INK, limit, if !links.is_empty() { 800. } else { 660. });
        print(p, family, s.en, 0., 15., 10., css("#3c4650"), limit, 560.);
        p.restore();
        let side = x == right || x == left || x == 182.;
        for (i, k) in links.iter().enumerate() {
            let i = i as f64;
            badge(
                p,
                k,
                if side { x - 29. - 21. * i } else { x + (i - (links.len() as f64 - 1.) * 0.5) * 21. },
                if side { y } else { y + 29. },
                10.,
            );
        }
    }
    p.set_fill_style(css("#e6efdb"));
    p.fill_rect(1865., 15., 167., 365.);
    badge(p, "K2", 1915., 67., 38.);
    print(p, family, "Line 2", 1988., 81., 20., tint, 69., 650.);
    print(p, family, "을지로순환선", 1949., 133., 21., tint, 147., 650.);
    for (i, name) in ["일반역", "환승역"].into_iter().enumerate() {
        let i = i as f64;
        let y = 169. + 32. * i;
        line(p, tint, 9., &[[1882., y], [1920., y]]);
        dot(p, 1901., y, 12., if i != 0. { css("#152a42") } else { tint });
        dot(p, 1901., y, 8., if i != 0. { css("#f4df90") } else { PAPER });
        print(p, family, name, 1975., y, 17., INK, 86., 650.);
    }
    for i in 0..9 {
        let i = i as f64;
        badge(p, &format!("K{}", i + 1.), 1894. + i % 3. * 45., 247. + js::floor(i / 3.) * 42., 16.);
    }
    print(p, family, operators::en(Operator::City), 158., 318., 32., css("#164585"), 238., 860.);
    print(p, family, operators::ko(Operator::City), 158., 350., 20., INK, 193., 650.);
}
fn korail_key(p: &Pen, key: &str, w: f64, tint: Ink) {
    let family = RAIL;
    let title = seoul_label(key);
    p.set_fill_style(css("#e2e8e9"));
    p.fill_rect(12., 21., w, 354.);
    operators::word(p, Operator::Rail, Slot::Word, [23., 44., w - 22., 46.], css("#174796"));
    p.set_fill_style(tint);
    p.fill_rect(12., 105., w, 72.);
    print(p, family, format!("{} 노선도", title.name), 12. + w / 2., 129., 23., PAPER, w - 18., 770.);
    print(p, family, title.en, 12. + w / 2., 156., 15., PAPER, w - 20., 650.);
    for (i, name) in ["일반역", "환승역", "역번호"].into_iter().enumerate() {
        let i = i as f64;
        let y = 216. + i * 42.;
        let x = 12. + w * 0.228;
        if i == 2. {
            print(p, family, "123", x, y, 16., INK, 43., 650.);
        } else {
            line(p, tint, 8., &[[x - 21., y], [x + 21., y]]);
            dot(p, x, y, 11., tint);
            dot(p, x, y, 7., if i != 0. { css("#f7d54e") } else { PAPER });
        }
        print(p, family, name, 12. + w * 0.677, y, 18., INK, w * 0.47, 650.);
    }
    print(p, family, operators::ko(Operator::Rail), 12. + w / 2., 344., 18., css("#174796"), w - 26., 810.);
}
// The 311834 panel prints Incheon on the left, with two returning
// tracks. Keep the current northern extension and both suburban spurs.
// https://sanjeff.pixnet.net/blog/posts/30109488
// The coloured stops are examples from K1-0.bin, not a claim that all
// variations of the same express service make the same stops.
const EXPRESS_SAMPLES: [(&str, &str, Ink, &str); 4] = [
    (
        "K1005",
        "경인 급행",
        css("#b32b36"),
        "용산 노량진 대방 신길 영등포 신도림 구로 개봉 역곡 부천 송내 부평 동암 주안 제물포 동인천",
    ),
    ("K1603", "경원 급행", css("#b32b36"), "동두천 동두천중앙 지행 덕정 덕계 양주 의정부 회룡 도봉산 창동 광운대"),
    (
        "K1901",
        "경부 급행",
        css("#b32b36"),
        "구로 가산디지털단지 안양 금정 성균관대 수원 병점 오산 서정리 평택 성환 두정 천안 봉명 쌍용 아산 탕정 배방 온양온천 신창",
    ),
    ("K1945", "서울 급행", css("#368049"), "서울역 금천구청 안양 군포 의왕 성균관대 수원 병점 오산 서정리 평택 성환 두정 천안"),
];

fn line_one_strip<'a>(p: &Pen, main: &'a [Mark<'a>], branches: &'a [Vec<Mark<'a>>]) {
    let family = RAIL;
    let blue = css("#193578");
    let left = 238.;
    let right = 1932.;
    let y = 94.;
    let mid = 195.;
    let bottom = 323.;
    korail_key(p, "K1", 157., blue);
    let row: Vec<&Mark> = main.iter().rev().collect();
    let find = |list: &[&Mark], name: &str| list.iter().position(|s| s.name == name).map_or(-1., |i| i as f64);
    let split = find(&row, "도봉산") + 1.;
    let gx = span(find(&row, "구로"), split, left, right);
    let [south, spurs @ ..] = branches else { return };
    let south: Vec<&Mark> = south.iter().collect();
    let fold = find(&south, "세마");
    let mut points: HashMap<&str, [f64; 2]> = HashMap::new();
    // Stations at equal distances from x0 to x1.
    let mut place = |list: &[&Mark<'a>], path: &mut Vec<[f64; 2]>, x: &dyn Fn(f64) -> f64, y: f64| {
        for (i, s) in list.iter().enumerate() {
            let at = [x(i as f64), y];
            points.insert(s.name, at);
            path.push(at);
        }
    };
    let (top, low) = row.split_at(split as usize);
    let mut path = Vec::new();
    place(top, &mut path, &|i| span(i, split, left, right), y);
    path.extend([[1970., y], [2002., y + 34.], [2002., bottom - 34.], [1970., bottom]]);
    place(low, &mut path, &|i| span(i, row.len() as f64 - split, right, 1245.), bottom);
    line(p, blue, 13., &path);
    let (top, low) = south[1..].split_at(fold as usize);
    let mut path = vec![[gx, y], [gx, mid - 21.], [gx - 21., mid]];
    place(top, &mut path, &|i| span(i + 1. - 1., fold, gx - 43., left), mid);
    path.extend([[left - 27., mid + 27.], [left - 27., bottom - 27.], [left, bottom]]);
    place(low, &mut path, &|i| span(i, south.len() as f64 - fold - 1., left + 17., gx), bottom);
    line(p, blue, 13., &path);
    for (i, (num, label, tint, sequence)) in EXPRESS_SAMPLES.into_iter().enumerate() {
        let i = i as f64;
        let Some(pts) = sequence.split(' ').map(|id| points.get(id).copied()).collect::<Option<Vec<_>>>() else { continue };
        let dx = if i == 3. { 25. } else { 14. };
        let mut path = Vec::new();
        for (j, &[a, b]) in pts.iter().enumerate() {
            let c = if b == bottom { b - dx } else { b + dx };
            if j > 0 {
                let [_, v] = pts[j - 1];
                if b == y && v == bottom {
                    path.extend([[1975., bottom - dx], [2002. - dx, bottom - 28.], [2002. - dx, y + 32.], [1975., y + dx]]);
                }
                if b == mid && v == y {
                    path.extend([[gx + dx, y + dx], [gx + dx, c]]);
                }
                if b == bottom && v == mid {
                    path.extend([[left, mid + dx], [left, bottom - dx]]);
                }
            }
            path.push([a, c]);
        }
        line(p, tint, 3., &path);
        for &[a, b] in &pts {
            let c = if b == bottom { b - dx } else { b + dx };
            dot(p, a, c, 5.2, tint);
            dot(p, a, c, 2.7, PAPER);
        }
        let a = 1066. + 206. * (i % 2.);
        let b = 212. + 34. * js::floor(i / 2.);
        line(p, tint, 4., &[[a, b], [a + 32., b]]);
        print(p, family, format!("{}  {}", label, num), a + 110., b, 16., INK, 136., 650.);
    }
    print(p, family, "급행 정차역 예시", 1254., 181., 18., blue, 340., 800.);
    for s in row.iter().chain(&south[1..]) {
        let [a, b] = points[s.name];
        let links = &s.links;
        let first = b == y;
        let center = b == mid;
        dot(p, a, b, 10., blue);
        dot(p, a, b, 6., if !links.is_empty() { css("#f7d54e") } else { PAPER });
        let has_spur = spurs.iter().any(|spur| spur[0].name == s.name);
        print(
            p,
            family,
            s.code,
            a + (if has_spur { 15. } else { 0. }),
            b + (if first {
                -19.
            } else if center {
                -18.
            } else {
                16.
            }),
            11.,
            INK,
            if has_spur { 22. } else { 31. },
            650.,
        );
        p.save();
        p.translate(
            a + 3.,
            b + (if first {
                -30.
            } else if center {
                36.
            } else {
                25.
            }),
        );
        p.rotate(if first { -1.06 } else { 0.94 });
        p.set_text_align(Align::Left);
        print(
            p,
            family,
            s.name,
            0.,
            0.,
            17.,
            INK,
            if first {
                66.
            } else if center {
                63.
            } else {
                46.
            },
            if !links.is_empty() { 800. } else { 650. },
        );
        p.restore();
        for (i, k) in links.iter().enumerate() {
            let i = i as f64;
            badge(
                p,
                k,
                a + (i - (links.len() as f64 - 1.) / 2.) * 15.,
                b + (if first {
                    40.
                } else if center {
                    -37.
                } else {
                    -35.
                }),
                7.4,
            );
        }
    }
    for spur in spurs {
        let (end, [a, b]) = (&spur[1], points[spur[0].name]);
        line(p, blue, 5., &[[a, b - 7.], [a, b - 35.], [a + 12., b - 47.], [a + 18., b - 47.]]);
        dot(p, a + 18., b - 47., 7., blue);
        dot(p, a + 18., b - 47., 4., PAPER);
        print(p, family, end.name, a + 47., b - 47., 14., INK, 40., 650.);
        print(p, family, end.code, a + 47., b - 32., 11., INK, 40., 650.);
    }
}
// A river band on the modern single-line posters sits in the gap between
// adjacent stations. Use station pairs so reversing a service cannot put a
// crossing one station too early.
fn river_legs(line: &str) -> &'static [[&'static str; 2]] {
    match line {
        "K3" => &[["옥수", "압구정"]],
        "K4" => &[["이촌", "동작"]],
        "K5" => &[["여의나루", "마포"], ["광나루", "천호"]],
        "K8" => &[["장자호수공원", "암사역사공원"]],
        "Ki" => &[["능곡", "김포공항"]],
        _ => &[],
    }
}

// https://news.seoul.go.kr/culture/archives/527598
// Seoul's 2025 single-line map guide specifies route colours, station
// numbers and stacked transfer discs. The older 7119 print folds back at
// the right edge to avoid reducing the lettering on a 53-station route.
pub fn strip_map(p: &Pen, code: &str, stops: &[StopLabel], network: Option<&Network>) {
    let key = line_of(code);
    let tint = colour(key);
    let ko = is_korail(key);
    let Printed { main, branches } = &printed_routes(code, stops, network);
    let family = if ko { RAIL } else { METRO };
    let title = seoul_label(key);
    p.set_line_join(Join::Round);
    p.set_line_cap(Cap::Round);
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    if main.is_empty() {
        return;
    }
    let ink_line = if ko { css("#173b78") } else { tint };
    p.set_fill_style(if ko { css("#f2f6f8") } else { PAPER });
    p.fill_rect(0., 0., 2048., STRIP_HEIGHT);
    if key == "K2" && main.len() as f64 > 25. && branches.len() == 2 {
        return circle_strip(p, main, branches);
    }
    if key == "K1" && main.len() as f64 > 60. && branches.len() == 3 {
        return line_one_strip(p, main, branches);
    }
    let fold = main.len() as f64 > 25. && (key == "K7" || key == "Kc" || key == "Kd");
    let header = !fold;
    if header {
        p.set_fill_style(ink_line);
        p.fill_rect(0., 0., 2048., 8.);
        p.set_text_align(Align::Left);
        print(p, family, format!("{}  {}", title.name, title.en), 35., 37., 29., ink_line, 437., 800.);
        p.set_text_align(Align::Right);
        print(p, family, if ko { operators::ko(Operator::Rail) } else { title.operator }, 2008., 37., 25., ink_line, 267., 800.);
        p.set_text_align(Align::Center);
        if key == "K9" {
            dot(p, 1280., 38., 9., css("#d8473a"));
            print(p, family, "급행 정차역   Express stop", 1442., 38., 20., INK, 286., 650.);
        }
    }
    let mark = |stop: &Mark, x: f64, y: f64, up: bool, fs: f64, rotation: f64, inline: bool| {
        let links = &stop.links;
        let side = if up { -1. } else { 1. };
        dot(p, x, y, if !links.is_empty() { 13. } else { 9.5 }, tint);
        dot(p, x, y, if !links.is_empty() { 9.5 } else { 6.4 }, PAPER);
        if key == "K9" && boardable("K9X", stop.name) {
            dot(p, x, y, 6., css("#d8473a"));
        }
        p.save();
        p.translate(x + 8., y + side * 19.);
        p.rotate(rotation * side);
        p.set_text_align(Align::Left);
        let room = js::min(190., (if up { y - (if header { 53. } else { 9. }) } else { STRIP_HEIGHT - 9. - y }) - 19.)
            / js::sin(rotation);
        print(p, family, stop.name, 0., 0., fs, INK, js::max(25., room - 9.), if !links.is_empty() { 800. } else { 630. });
        if !fold && fs >= 20. {
            print(
                p,
                family,
                stop.en,
                0.,
                side * (fs - 4.),
                if fs == 20. { 9. } else { 11. },
                css("#465160"),
                js::max(20., room - 20.),
                490.,
            );
        }
        p.restore();
        let gajwa = key == "Kc" && stop.name == "가좌";
        print(
            p,
            family,
            stop.code,
            x + (if gajwa { 17. } else { 0. }),
            y - side * 22.,
            13.,
            INK,
            if gajwa { 22. } else { 29. },
            660.,
        );
        for (i, other) in links.iter().enumerate() {
            let i = i as f64;
            let pitch = if fold { 15. } else { 19. };
            if inline {
                badge(p, other, x + (i - (links.len() as f64 - 1.) / 2.) * pitch, y - side * 40., pitch * 0.48);
            } else {
                badge(p, other, x, y - side * (42. + 20. * i), 9.7);
            }
        }
    };
    let bend = |a: [f64; 2], b: [f64; 2]| line(p, tint, 10., &[a, b]);
    // KORAIL's horizontal Gyeongui–Jungang print has a left-hand legend
    // and a return at the right. The Seoul-bound branch leaves at Gajwa.
    // https://www.takeo-traveler.com/2016/01/blog-post_24.html
    if fold {
        let count = js::ceil(main.len() as f64 / 2.);
        let left = if ko { 395. } else { 134. };
        let right = 1864.;
        let high = if ko { 116. } else { 126. };
        let low = 394. - high;
        // Rounded corners match the compressed ceiling-panel silhouette.
        p.set_stroke_style(tint);
        p.set_line_width(11.);
        p.begin_path();
        p.move_to(left, high);
        p.line_to(right, high);
        p.arc(right, 197., 197. - high, -js::PI / 2., js::PI / 2.);
        p.line_to(left, low);
        p.stroke();
        let position = |i: f64| {
            if i < count {
                [span(i, count, left, right), high]
            } else {
                [span(i - count, main.len() as f64 - count, right, left), low]
            }
        };
        for (i, s) in main.iter().enumerate() {
            let i = i as f64;
            let [x, y] = position(i);
            mark(s, x, y, i < count, 20., 0.85, ko);
        }
        if ko {
            korail_key(p, key, 324., if key == "Kc" { css("#217967") } else { css("#906416") });
            for branch in branches {
                let [x, y] = position(index_of(main, |s| s.name == branch[0].name));
                line(p, tint, 5., &[[x, y + 9.], [x, 174.], [x - 25., 197.], [x - 293., 197.]]);
                for (i, s) in branch[1..].iter().enumerate() {
                    let i = i as f64;
                    let a = x - 68. - i * 225.;
                    dot(p, a, 197., 10., tint);
                    dot(p, a, 197., 6., PAPER);
                    p.set_fill_style(css("#f2f6f8"));
                    p.fill_rect(a - 104., 185., 91., 24.);
                    print(p, family, s.name, a - 41., 197., 16., INK, 50., 650.);
                    print(p, family, s.code, a - 84., 197., 12., INK, 31., 650.);
                    for (j, k) in s.links.iter().enumerate() {
                        let j = j as f64;
                        badge(p, k, a + 22. + 20. * j, 197., 9.7);
                    }
                }
            }
        } else {
            for y in [high, low] {
                badge(p, key, 71., y, 31.);
            }
            print(p, family, format!("{}   {}", title.name, title.en), 1035., 197., 24., tint, 250., 800.);
        }
        return;
    }
    let loop6 =
        if key == "K6" { main.iter().skip(1).position(|s| s.name == main[0].name).map_or(-1., |i| i as f64 + 1.) } else { -1. };
    let mut left = 73.;
    if loop6 > 0. {
        left = 376.;
        let dots: Vec<[f64; 2]> = (0..loop6 as usize)
            .map(|i| {
                let a = -(i as f64) * 2. * js::PI / loop6;
                return [218. + 158. * js::cos(a), 220. + 99. * js::sin(a)];
            })
            .collect();
        let round: Vec<_> = dots.iter().chain(&dots[..1]).copied().collect();
        line(p, tint, 10., &round);
        for (i, &[x, y]) in dots.iter().enumerate() {
            let stop = &main[i];
            dot(p, x, y, 11., tint);
            dot(p, x, y, 7., PAPER);
            let pos = if i < 4 { -1. } else { 1. };
            print(p, family, stop.name, x, y + pos * 25., 21., INK, 108., 650.);
            print(p, family, stop.code, x, y - pos * 21., 13., INK, 46., 650.);
            for (j, k) in stop.links.iter().enumerate() {
                let j = j as f64;
                badge(p, k, x + 25. + j * 24., y - pos * 21., 10.);
            }
        }
        print(p, family, "응암순환", 209., 215., 21., tint, 116., 800.);
        line(p, tint, 5., &[[168., 244.], [236., 244.]]);
        line(p, tint, 5., &[[221., 234.], [236., 244.], [221., 254.]]);
    }
    let row = &main[js::max(0., loop6) as usize..];
    let n = row.len() as f64;
    let last = 1915.;
    let split = !branches.is_empty();
    let y = if split { 151. } else { 220. };
    let fs = if n > 56. {
        18.
    } else if n > 43. {
        20.
    } else {
        22.
    };
    let main_x = |i: f64| span(i, n, left, last);
    for [a, b] in river_legs(key) {
        let Some(i) = row.windows(2).position(|pair| pair[0].name == *a && pair[1].name == *b) else { continue };
        let i = i as f64;
        let x = main_x(i + 0.5);
        let base = y + 83.;
        p.set_fill_style(css("#cfeaf6"));
        p.fill_rect(x - 11., 65., 22., base - 65.);
        print(p, family, "한강", x, base + 12., 14., css("#3887ad"), 42., 600.);
    }
    bend([left, y], [last, y]);
    for (i, s) in row.iter().enumerate() {
        let i = i as f64;
        if i == 0. && loop6 > 0. {
            continue;
        }
        mark(s, main_x(i), y, true, fs, if n > 43. { 1.06 } else { 0.99 }, n < 36. || (split && key != "K1" && n < 45.));
    }
    if !split {
        if loop6 < 0. {
            badge(p, key, left, 322., 33.);
        }
        print(
            p,
            family,
            format!("{}     ↔     {}", main[0].name, main[main.len() - 1].name),
            1080.,
            344.,
            24.,
            ink_line,
            550.,
            650.,
        );
        for (i, n) in ["일반역   Station", "환승역   Transfer"].iter().enumerate() {
            let i = i as f64;
            let x = 1585. + i * 214.;
            line(p, tint, 7., &[[x - 21., 355.], [x + 21., 355.]]);
            dot(p, x, 355., if i != 0. { 13. } else { 9.5 }, tint);
            dot(p, x, 355., if i != 0. { 9.5 } else { 6.4 }, PAPER);
            print(p, family, n, x + 106., 355., 16., INK, 141., 650.);
        }
    } else if key == "K5" {
        badge(p, key, 74., 324., 34.);
        print(p, family, "방화    ↔    하남검단산  ·  마천", 354., 324., 23., tint, 419., 650.);
    }
    for branch in branches {
        let idx = index_of(row, |s| s.name == branch[0].name);
        if idx < 0. {
            continue;
        }
        let junction = main_x(idx);
        let reverse = key == "K1" || key == "Kf";
        let start = junction + (if reverse { -1. } else { 1. }) * (if key == "Kf" { 94. } else { 68. });
        let finish = if key == "K1" {
            79.
        } else if key == "Kf" {
            112.
        } else if key == "K5" {
            last
        } else {
            start + 220.
        };
        let level = 273.;
        let along = |i: f64| span(i - 1., branch.len() as f64 - 1., start, finish);
        line(
            p,
            tint,
            8.,
            &[
                [junction, y + (if !branch[0].links.is_empty() { 13. } else { 9. })],
                [start + (if reverse { 25. } else { -25. }), level],
                [along(branch.len() as f64 - 1.), level],
            ],
        );
        for (i, stop) in branch[1..].iter().enumerate() {
            let i = i as f64;
            let x = along(i + 1.);
            let spur = branches.iter().find(|b| b[0].name == stop.name);
            if let Some(spur) = spur {
                line(p, tint, 4., &[[x, level], [x, 343.], [x + 23., 369.], [x + 46., 369.]]);
                dot(p, x + 46., 369., 7., tint);
                dot(p, x + 46., 369., 4., PAPER);
                print(p, family, spur[1].name, x + 85., 369., 16., INK, 52., 650.);
                print(p, family, spur[1].code, x + 85., 386., 11., INK, 52., 650.);
            }
            mark(stop, x, level, false, if branch.len() as f64 > 18. { 17. } else { 20. }, 1.06, branch.len() < 14);
        }
    }
}
// This small poster beside the windows is distinct from the strip over a
// door. Use map coordinates and shared transfer nodes. Compress the outskirts
// to keep the central interchanges legible on a 640 × 320 backing.
pub fn system_map(p: &Pen, code: &str, stops: &[StopLabel], network: Option<&Network>, wide: bool) {
    let Some((network, circle)) = network.and_then(|n| Some((n, &route(Some(n), "K2")?.stops))) else {
        p.save();
        p.translate(0., 85.);
        p.scale(640. / 2048., 150. / STRIP_HEIGHT);
        strip_map(p, code, stops, network);
        p.restore();
        return;
    };
    // The KORAIL system strip over the doors has its legend on the left.
    // File:Suin–Bundang Line (Korail Class 319000) 20240713 (01).jpg
    let width = if wide { 1260. } else { 520. };
    let family = if is_korail(code) { RAIL } else { METRO };
    if wide {
        p.save();
        p.scale(640. / 1600., 1.);
        p.translate(340., 0.);
    }
    let project = |x: f64, y: f64| [268. + 70. * js::asinh((x - 1500.) / 3900.), 149. + 37. * js::asinh((y - 4200.) / 3700.)];
    let mut anchors: Vec<[f64; 4]> = Vec::new();
    let distort = |anchors: &[[f64; 4]], x: f64, y: f64| {
        let [u, v] = project(x, y);
        let mut dx = 0.;
        let mut dy = 0.;
        let mut weight = 0.001;
        for &[a, b, m, n] in anchors {
            let k = 1. / (1. + js::pow(a - u, 2.) + js::pow(b - v, 2.));
            dx += m * k;
            dy += n * k;
            weight += k;
        }
        return [u + dx / weight, v + dy / weight];
    };
    let mut nodes = Nodes::default();
    let metro: Vec<&Line> =
        network.iter().map(|l| &**l).filter(|l| l.code.starts_with('K') && l.code != "K9X" && l.code != "Kp").collect();
    let positions = if wide { strip_positions(&metro) } else { HashMap::new() };
    p.set_line_join(Join::Round);
    p.set_line_cap(Cap::Round);
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    // Anchor the circle line before attaching each interchange. This also
    // prevents the two directional platforms from being printed separately.
    if !wide {
        for (i, s) in circle[..circle.len() - 1].iter().enumerate() {
            let i = i as f64;
            let a = -2.03 + i * 2. * js::PI / (circle.len() as f64 - 1.);
            let pos = [268. + 87. * js::cos(a), 149. + 53. * js::sin(a)];
            let [u, v] = project(s.x, s.y);
            anchors.push([u, v, pos[0] - u, pos[1] - v]);
            nodes.add(interchange("K2", &s.name), &s.name, pos);
        }
    }
    let river = [
        [-16400., -2700.],
        [-10100., 600.],
        [-6600., 3480.],
        [-1700., 5340.],
        [1750., 5890.],
        [6170., 3990.],
        [7800., 4750.],
        [10300., 5200.],
        [14750., 2610.],
        [17600., 1400.],
    ];
    if !wide {
        line(p, css("#cceaf6"), 6., &river.map(|[x, y]| distort(&anchors, x, y)));
    }
    let mut groups: Vec<&str> = Vec::new();
    let mut drawn: HashMap<(usize, usize), Vec<&str>> = HashMap::new();
    for route in &metro {
        let k = line_of(&route.code);
        let last = route.stops.len() - 1;
        let mut ids = Vec::with_capacity(route.stops.len());
        for (i, s) in route.stops.iter().enumerate() {
            let id = interchange(k, &s.name);
            let at = match nodes.find(&id) {
                Some(at) => at,
                None => {
                    let pos = positions.get(&*id).copied().unwrap_or_else(|| distort(&anchors, s.x, s.y));
                    let name = if id == "이수" { "이수" } else { &s.name };
                    nodes.add(id, name, pos)
                }
            };
            let n = &mut nodes.list[at];
            if !n.lines.contains(&k) {
                n.lines.push(k);
            }
            n.terminal |= (i == 0 || i == last) && route.code != "K2";
            ids.push(at);
        }
        if !groups.contains(&k) {
            groups.push(k);
        }
        for pair in ids.windows(2) {
            // Preserve both colours on shared sections (K4/Kd, Kc/Ki, Kc/Kf).
            let used = drawn.entry((pair[0].min(pair[1]), pair[0].max(pair[1]))).or_default();
            if used.contains(&k) {
                continue;
            }
            let ([x, y], [u, v]) = (nodes.list[pair[0]].pos, nodes.list[pair[1]].pos);
            let offset = used.len() as f64 * (if wide { 2.5 } else { 1.6 });
            let dx = if js::abs(u - x) < js::abs(v - y) { offset } else { 0. };
            let dy = offset - dx;
            line(
                p,
                colour(k),
                if k == line_of(code) {
                    2.4
                } else if wide {
                    1.8
                } else {
                    1.36
                },
                &[[x + dx, y + dy], [u + dx, v + dy]],
            );
            used.push(k);
        }
    }
    for Node { pos: [x, y], lines, .. } in &nodes.list {
        let (x, y, linked) = (*x, *y, lines.len() > 1);
        dot(
            p,
            x,
            y,
            if linked {
                if wide { 2.9 } else { 1.9 }
            } else if wide {
                1.72
            } else {
                0.92
            },
            if linked { INK } else { colour(lines[0]) },
        );
        dot(
            p,
            x,
            y,
            if linked {
                if wide { 2. } else { 1.3 }
            } else if wide {
                0.9
            } else {
                0.46
            },
            PAPER,
        );
    }
    let mut occupied = if wide { Vec::new() } else { vec![[0., 0., 166., 36.]] };
    const PRIORITIES: &str = "서울역 용산 옥수 자양 강남 잠실 고속터미널 신도림 구로 청량리 김포공항 연신내 왕십리 인천 부평 수원 인천공항2터미널 신창 연천 춘천";
    let priorities: Vec<&str> = PRIORITIES.split(' ').collect();
    // The important ones take their places first.
    let mut labels: Vec<usize> = Vec::with_capacity(nodes.list.len());
    let major = |n: &Node| n.terminal || n.lines.len() > 1;
    let first = priorities.iter().filter_map(|id| nodes.find(id));
    let then = (0..nodes.list.len()).filter(|i| major(&nodes.list[*i]));
    for at in first.chain(then).chain(0..nodes.list.len()) {
        if !labels.contains(&at) {
            labels.push(at);
        }
    }
    for at in labels {
        let n = &nodes.list[at];
        let (name, [x, y]) = (n.name, n.pos);
        let size = if priorities.contains(&name) {
            if wide { 8.8 } else { 6.8 }
        } else if major(n) {
            if wide { 7.4 } else { 5.65 }
        } else if wide {
            5.65
        } else {
            4.35
        };
        let w = js::length(name) as f64 * size + 2.;
        let h = size + 2.;
        for [dx, dy] in [[-w / 2., -h - 3.], [-w / 2., 3.], [3., -h / 2.], [-w - 3., -h / 2.]] {
            let l = x + dx;
            let t = y + dy;
            if l < 5. || t < 6. || t + h > 312. || l + w > width - 2. {
                continue;
            }
            if occupied.iter().any(|&[a, b, c, d]| l < a + c && l + w > a && t < b + d && t + h > b) {
                continue;
            }
            let cx = l + w / 2.;
            let cy = t + h / 2.;
            occupied.push([l, t, w, h]);
            p.set_stroke_style(PAPER);
            p.set_line_width(1.8);
            print(p, family, name, cx, cy, size, INK, w, 650.);
            p.stroke_text(name, cx, cy, w);
            print(p, family, name, cx, cy, size, INK, w, 650.);
            break;
        }
    }
    groups.sort();
    if wide {
        p.set_fill_style(css("#e6ebef"));
        p.fill_rect(-332., 6., 321., 308.);
        let dx = code == "Kg";
        print(
            p,
            family,
            if dx { "신분당선" } else { operators::ko(Operator::Rail) },
            -256.,
            35.,
            32.,
            if dx { colour(code) } else { css("#154189") },
            132.,
            850.,
        );
        print(p, family, "광역전철 노선도", -106., 35., 18., INK, 163., 650.);
        for (i, &k) in groups.iter().enumerate() {
            let i = i as f64;
            let x = -309. + i % 2. * 154.;
            let y = 69. + js::floor(i / 2.) * 19.;
            line(p, colour(k), 4., &[[x - 10., y], [x + 15., y]]);
            dot(p, x + 1., y, 8.8, colour(k));
            print(p, family, seoul_label(k).short, x + 1., y, 10., css("#fff"), 14., 650.);
            p.set_text_align(Align::Left);
            print(p, family, seoul_label(k).name, x + 26., y, 14., INK, 110., 650.);
            p.set_text_align(Align::Center);
        }
        p.restore();
        return;
    }
    p.set_text_align(Align::Left);
    p.set_fill_style(PAPER);
    p.fill_rect(5., 5., 160., 30.);
    print(p, family, "수도권 전철 노선도", 10., 15., 13., INK, 153., 800.);
    print(p, family, "Seoul Metropolitan Subway", 10., 28., 7.8, INK, 147., 560.);
    p.set_fill_style(css("#f0f2f4"));
    p.fill_rect(527., 4., 109., 312.);
    let dy = 298. / js::max(1., groups.len() as f64);
    for (i, &k) in groups.iter().enumerate() {
        let i = i as f64;
        let y = 10. + dy * (i + 0.5);
        line(p, colour(k), 2.3, &[[533., y], [555., y]]);
        dot(p, 544., y, 4.5, colour(k));
        p.set_text_align(Align::Center);
        print(p, family, seoul_label(k).short, 544., y, 6., css("#fff"), 8., 650.);
        p.set_text_align(Align::Left);
        print(p, family, seoul_label(k).name, 562., y, 7.6, INK, 71., 650.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::lcd::cases::{calls, network, text};

    #[test]
    fn maps_equal_the_web() {
        let web = seoul_canvas::trace::Web::run("maps");
        let net = network(&web.values["network"]);
        web.check_all("strip.", |p, _, _, v| {
            strip_map(p, text(&v["code"]), &calls(&net, v), (v["network"] == true).then_some(&net));
        });
        web.check_all("system.", |p, _, _, v| {
            system_map(p, text(&v["code"]), &calls(&net, v), (v["network"] == true).then_some(&net), v["wide"] == true);
        });
    }
}

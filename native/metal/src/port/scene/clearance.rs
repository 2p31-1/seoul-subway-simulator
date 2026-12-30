//! `src/scene/clearance.ts`.
use super::arex_west::susaek_rails;
use super::gwangmyeong_yard;
use super::han::{han_layout, han_siding};
use super::mapped_roads::mapped_axes;
use super::other_lines::{CLEAR, along, dug, rails_beside_mangu, rails_over_haengdang};
use super::way::{far_siding_at, gap_at, proportions, siding_at};
use crate::seoul::map::l1::{calling_road, open_roads, yard_links};
use crate::seoul::map::{leads, terminal_yards};
use crate::course::Course;
use crate::js;
use crate::seoul::seongsu::{seongsu_cell, yard_cell};
use crate::seoul::track_spacing::shared_route;
use crate::material::KeyMap;

const SIZE: f64 = 60.;
fn cell(a: f64, b: f64) -> u64 {
    (a * 4096. + b) as i64 as u64
}
struct Sample {
    x: f64,
    z: f64,
    roof: f64,
    r: f64,
    rail: f64,
    /// 선로인가. 승강장이 서는 자리를 비우려고 둔 것이면 거짓이다.
    track: bool,
    /// 굴 안의 선로인가. 땅 위의 길은 그 위를 지난다.
    bored: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Adjacent {
    pub distance: f64,
    pub height: f64,
}

/// 배경 선로 밑을 지나는 선로의 한 자리.
#[derive(Clone, Copy, Debug)]
pub struct Beneath {
    pub along: f64,
    pub x: f64,
    pub z: f64,
    pub rail: f64,
}
/// 두 레일의 높이가 이만큼 다르면 한 선로가 다른 선로의 위를 건넌다.
const HEADROOM: f64 = 5.;

/// The scenery footprint files contain plan rectangles only. Limit the
/// vertical extent of those approximations using the two running clearances.
/// In particular a building over an underground station must end above it.
/// The physical course, elevations and train clearance are read-only here.
#[derive(Default)]
pub struct Clearance {
    // Never iterated, so the order of the keys does not matter.
    bins: KeyMap<u64, Vec<Sample>>,
    /// 굴의 깊이만 함께 정하는 옆 노선의 선로. `lower_track`만 본다. 땅과 건물, 측선은 이 선로를 모른다.
    beside: Vec<Sample>,
    #[cfg(test)]
    sampled: Option<Box<Floor>>,
}
#[cfg(test)]
type Floor = dyn Fn(f64, f64, f64, f64, f64) -> f64 + Send + Sync;
/// 노선의 양 끝 너머로 달리는 선로의 여유를 두는 거리.
const ROOM: f64 = 180.;
/// 땅의 점 하나가 선로의 단면에서 높이를 받는 거리(`SeoulLand::cut_railway`).
const SPREAD: f64 = 130.;
/// 노선의 양 끝 너머로 땅과 둘레를 선로에 맞추는 거리. 여주에서는 역 뒤의 옆 선로가 약 570 m까지
/// 평평하게 이어지므로(사진 19802), 선형을 아는 끝(500 m)까지 맞춘다. 짧으면 그 선로가 언덕을 오른다.
pub fn past_ends(c: &Course, usual: f64) -> [f64; 2] {
    let end = |s: Option<&crate::course::Platform>| {
        // 광교 너머에서는 두 본선이 배경의 구내 선로로 넘어가기 앞까지다. 장암처럼 더 멀리서 넘기면 여유는 거기까지 잇고, 땅은 늘
        // 맞추던 데서 멈춘다. 땅의 단면은 앞뒤 `SPREAD`까지 듣는다. 그보다도 먼 데서 넘기는 신창에서는 땅도 거기까지 맞춘다. 멈추면
<<<<<<< metal/claude0/55-midnight
        // 역에서 370 m쯤부터 선로가 밭에 묻힌다.
        if let Some(reach) = s.and_then(|s| terminal_yards::reach(c, s)) {
            return if usual < ROOM && reach < usual + SPREAD { js::min(usual, reach) } else { reach };
=======
        // 역에서 370 m쯤부터 선로가 밭에 묻힌다. 땅이 레일보다 높은 신내도 그렇다.
        if let Some(reach) = s.and_then(|s| terminal_yards::reach(c, s)) {
            let sunk = s.is_some_and(|s| terminal_yards::sunk(c, s));
            return if usual < ROOM && reach < usual + SPREAD && !sunk { js::min(usual, reach) } else { reach };
>>>>>>> metal/claude0/55-next8
        }
        if c.line.code == "Kh" && s.is_some_and(|s| s.stop.code == "K420") { 490. } else { usual }
    };
    [-end(c.stations.first()), c.length + end(c.stations.last())]
}
/// 한 선형의 `from`~`to`를 지나는 선로들.
fn run(c: &Course, [from, to]: [f64; 2], top: f64, push: &mut dyn FnMut(Sample)) {
    let mut d = -ROOM;
    if c.line.code == "Kh" || terminal_yards::ends(c).any(|[face, _]| face < from) {
        d -= 3. * js::ceil(js::max(0., d - from) / 3.);
    }
    while d < to {
        if d < from {
            d += 3.;
            continue;
        }
        let (p, s) = (c.frame(d), c.nearest(d));
        let (gap, bored) = (gap_at(c, d), c.tunnel(d));
        let station = js::abs(s.d - d) < s.half + 3.;
        let wide = c.line.code.starts_with("K1") && matches!(&*s.stop.code, "P155" | "P168");
        let mut offsets = if wide {
            let extra = siding_at(c, d);
            vec![0., extra, far_siding_at(c, d), gap]
        } else if station {
            vec![0., gap * 0.5, gap]
        } else {
            vec![0., gap]
        };
        if c.line.code == "Ke" {
            offsets.extend(susaek_rails(c, d));
        }
        offsets.extend(mapped_axes(c, d));
        if let Some(han) = han_layout(c, d) {
            offsets.extend(han.positions);
            offsets.extend(han_siding(c, d));
        }
        let fillers = if station { [gap * 0.5, -3.6, gap + 3.6].map(|x| if x == gap || x == 0. { f64::NAN } else { x }) } else { [f64::NAN; 3] };
        if station && s.layout.as_deref() == Some("stacked") && c.line.shared && shared_route(c, s.d, 0.) {
            // One road at one platform, on the same side for both directions.
            offsets.push(3.6 * s.side.signum());
        } else if station && s.side < 0. {
            offsets.extend([-3.6, gap + 3.6]);
        }
        for local in offsets {
            let dx = local * c.layout_sign(d);
            let (x, z) = (p.x - p.dz * p.onto(dx), p.z + p.dx * p.onto(dx));
            // 두 선로의 높이가 다르면 옆 땅과 유치선은 가까운 쪽 선로의 높이를 따른다.
            let rail = if local == gap && gap != 0. { p.y + c.beside(d) } else { p.y };
            push(Sample { x, z, rail, roof: rail + top, r: if station { 3.85 } else { 3.27 }, track: !fillers.contains(&local), bored });
        }
        for [x, rise] in open_roads(c, d).into_iter().flatten() {
            let p = c.place(d, x * c.layout_sign(d), 0.);
            push(Sample { x: p.x, z: p.z, rail: p.y + rise, roof: p.y + rise + top, r: 3.27, track: true, bored });
        }
        // It lies on the level of the mains, the last of the roads above.
        if let Some(r) = open_roads(c, d) {
            for x in yard_links(c, d).into_iter().chain([calling_road(c, d)]).flatten() {
                let p = c.place(d, x * c.layout_sign(d), 0.);
                let rail = p.y + r[3][1];
                push(Sample { x: p.x, z: p.z, rail, roof: rail + top, r: 3.27, track: true, bored });
            }
        }
        d += 3.;
    }
}
impl Clearance {
    /// The stand-in `{floor: ...}` of the case files.
    #[cfg(test)]
    pub fn sampled(floor: impl Fn(f64, f64, f64, f64, f64) -> f64 + Send + Sync + 'static) -> Self {
        Self { sampled: Some(Box::new(floor)), ..Self::default() }
    }
    pub fn new(c: &Course) -> Self {
        let mut bins: KeyMap<u64, Vec<Sample>> = KeyMap::default();
        let mut push = |s: Sample| bins.entry(cell(js::floor(s.x / SIZE), js::floor(s.z / SIZE))).or_default().push(s);
        let top = proportions(c).roof + 0.83;
        let junctions = [
            seongsu_cell(c, 0., c.length).map(|j| j.rows.clone()),
            yard_cell(c, -500., c.length + 500.).map(|j| j.rows.clone()),
        ];
        for rows in junctions.into_iter().flatten() {
            for row in rows {
                for [x, y, z, _] in row {
                    push(Sample { x, z, rail: y, roof: y + top, r: 3.85, track: true, bored: false });
                }
            }
        }
        if c.line.code == "K1G" {
            // No building stands on the open strips of Gwangmyeong. Their level is
            // that of the kerb, so that streets nearby keep to the ground.
            let rail = c.frame(c.stations.iter().find(|s| s.stop.code == "P144-1").expect("no Gwangmyeong").d).y;
            for [x, z] in gwangmyeong_yard::strips() {
                push(Sample { x, z, rail, roof: rail + 14.2, r: 3., track: false, bored: false });
            }
        }
        run(c, past_ends(c, ROOM), top, &mut push);
        // 지축의 기지선. 구내 선로에 잇는 끝에서는 그 선로가 가려지지 않게 멈춘다.
        for (i, lead) in super::jichuk::home(c).map_or(&[][..], leads).iter().enumerate() {
            let c = super::jichuk::home(c).unwrap_or(c);
            let [from, to] = lead.span();
            for d in js::upto(from + 4., to, 3.) {
                let p = c.place(d, lead.at(d) * c.layout_sign(d), 0.);
                let rail = p.y - super::jichuk::fall(c, i, d);
                push(Sample { x: p.x, z: p.z, rail, roof: rail + top, r: 3.27, track: true, bored: false });
            }
        }
        // 옹벽 사이로 내려가는 옆 노선. 두 노선의 장면에서 같은 땅과 건물이 보이게 한다.
        for (o, span) in dug(c) {
            run(&o, span, top, &mut push);
        }
        // 상봉과 망우 사이의 구내는 경춘선에서 보아도 가까운 경의중앙선의 높이에 놓인다. 높이만 재고 아무것도 비우지 않는다. 망우의
        // 통과선처럼 경의중앙선의 장면만 따로 그리는 선로가 있어, 여유로 가리면 경춘선의 장면에서 그 선로가 사라진다.
        if let Some((o, [from, to])) = rails_beside_mangu(c) {
            for d in js::upto(from, to, 3.) {
                for (x, rise) in [(0., 0.), (gap_at(&o, d), o.beside(d))] {
                    let p = o.place(d, x * o.layout_sign(d), 0.);
                    push(Sample { x: p.x, z: p.z, rail: p.y + rise, roof: f64::NEG_INFINITY, r: f64::NEG_INFINITY, track: false, bored: false });
                }
            }
        }
        // 경의선의 네 선로 옆 차량기지는 어느 두 선로를 달리든 같은 높이에 놓인다.
        if matches!(&*c.line.code, "Kc" | "KcS") {
            let home = c.track.lane.as_ref().map_or(c, |lane| &lane.course);
            for row in along(home).iter().filter(|row| matches!(&*row.course.line.code, "Kc" | "KcS")) {
                for [_, [u, v]] in &row.spans {
                    run(&row.course, [js::min(*u, *v), js::max(*u, *v)], top, &mut push);
                }
            }
        }
        let mut beside = vec![];
        if let Some((o, span)) = rails_over_haengdang(c) {
            run(&o, span, top, &mut |s| beside.push(s));
        }
        Self { bins, beside, ..Self::default() }
    }
    /// 달리는 노선의 선로 가운데가 이 자리에서 `room` 안을 지나는가. 표본은 3 m마다 있다.
    pub fn on_track(&self, x: f64, z: f64, room: f64) -> bool {
        let bin = |a: f64| js::floor(a / SIZE) as i64;
        let cells = (bin(x - room)..=bin(x + room)).flat_map(|a| (bin(z - room)..=bin(z + room)).map(move |b| cell(a as f64, b as f64)));
        cells.filter_map(|at| self.bins.get(&at)).flatten().any(|p| p.track && js::hypot(&[p.x - x, p.z - z]) < room)
    }
    pub fn adjacent(&self, x: f64, z: f64) -> Adjacent {
        let mut out = Adjacent { distance: 60., height: 0. };
        let (i, j) = (js::floor(x / SIZE), js::floor(z / SIZE));
        for a in [i - 1., i, i + 1.] {
            for b in [j - 1., j, j + 1.] {
                for p in self.bins.get(&cell(a, b)).into_iter().flatten() {
                    let (dx, dz) = (p.x - x, p.z - z);
                    // 한 좌표만으로 이미 더 먼 표본.
                    if js::abs(dx) >= out.distance || js::abs(dz) >= out.distance {
                        continue;
                    }
                    let r = js::hypot(&[dx, dz]);
                    if r < out.distance {
                        out = Adjacent { distance: r, height: p.rail };
                    }
                }
            }
        }
        out
    }
    /// `level`에 놓인 상판의 기둥이 `x`, `z`에 설 때 그 밑을 달리는 열차에 닿는가. `other_lines::blocks`와 같은 잣대다.
    pub fn road_below(&self, x: f64, z: f64, level: f64) -> bool {
        let bin = |a: f64| js::floor(a / SIZE) as i64;
        let cells = (bin(x - CLEAR)..=bin(x + CLEAR)).flat_map(|a| (bin(z - CLEAR)..=bin(z + CLEAR)).map(move |b| cell(a as f64, b as f64)));
        cells.filter_map(|at| self.bins.get(&at)).flatten().any(|p| p.rail < level - 3. && js::hypot(&[p.x - x, p.z - z]) < CLEAR)
    }
    /// 배경 선로 한 칸의 밑을 지나는 선로들: 칸의 시작에서 잰 거리와 레일의 높이. `level`은 칸의 레일 높이,
    /// `reach`는 칸의 가운데에서 옆으로 살필 거리다. 열차가 지날 만큼 낮은 선로만 센다.
    pub fn under(&self, [x, z, u, v]: [f64; 4], level: f64, reach: f64) -> Vec<Beneath> {
        let length = js::hypot(&[u - x, v - z]);
        let (dx, dz) = ((u - x) / length, (v - z) / length);
        let bin = |a: f64| js::floor(a / SIZE) as i64;
        let mut out = vec![];
        for a in bin(js::min(x, u) - reach)..=bin(js::max(x, u) + reach) {
            for b in bin(js::min(z, v) - reach)..=bin(js::max(z, v) + reach) {
                for p in self.bins.get(&cell(a as f64, b as f64)).into_iter().flatten() {
                    let (t, q) = ((p.x - x) * dx + (p.z - z) * dz, (p.z - z) * dx - (p.x - x) * dz);
                    if level - p.rail > HEADROOM && q.abs() < reach && t > -reach && t < length + reach {
                        out.push(Beneath { along: t, x: p.x, z: p.z, rail: p.rail });
                    }
                }
            }
        }
        out
    }
    /// 배경 선로 한 칸이 이 장면이 이미 그리는 선로와 같은 자리인가. 비스듬히 건너는 선로와 가리려고 두 끝에서
    /// 12 m씩 더 나간 자리까지 본다. 지도와 다듬은 선형은 1 m쯤 어긋난다.
    pub fn traces(&self, [x, z, u, v]: [f64; 4]) -> bool {
        const BEYOND: f64 = 12.;
        const NEAR: f64 = 1.6;
        let length = js::hypot(&[u - x, v - z]);
        let (dx, dz) = ((u - x) / length, (v - z) / length);
        let on = |t: f64| {
            let (px, pz) = (x + dx * t, z + dz * t);
            let around = |a: f64| js::floor((a - 3.) / SIZE) as i64..=js::floor((a + 3.) / SIZE) as i64;
            let samples = around(px).flat_map(|a| around(pz).map(move |b| cell(a as f64, b as f64))).filter_map(|k| self.bins.get(&k)).flatten();
            // 표본은 3 m마다 있다. 옆으로 벗어난 거리만 잰다.
            samples.into_iter().any(|p| js::abs((p.x - px) * dx + (p.z - pz) * dz) < 1.8 && js::abs((p.z - pz) * dx - (p.x - px) * dz) < NEAR)
        };
        [-BEYOND, 0., length / 2., length, length + BEYOND].into_iter().all(on)
    }
    /// 배경 선로 한 칸이 달리는 선로들에서 옆으로 `least`보다 떨어져 있고, 승강장이 서는 자리에도 걸리지 않는가. 승강장의 잣대는
    /// `floor`에 너비 5 m를 준 것과 같다.
    pub fn apart(&self, [x, z, u, v]: [f64; 4], least: f64) -> bool {
        // 표본은 3 m마다 있다.
        const BESIDE: f64 = 1.8;
        const REACH: f64 = 7.;
        let length = js::hypot(&[u - x, v - z]);
        let (dx, dz) = ((u - x) / length, (v - z) / length);
        let bins = |a: f64, b: f64| js::floor((js::min(a, b) - REACH) / SIZE) as i64..=js::floor((js::max(a, b) + REACH) / SIZE) as i64;
        let near = bins(x, u).flat_map(|a| bins(z, v).map(move |b| cell(a as f64, b as f64))).filter_map(|k| self.bins.get(&k)).flatten();
        !near.into_iter().any(|p| {
            let (t, q) = ((p.x - x) * dx + (p.z - z) * dz, js::abs((p.z - z) * dx - (p.x - x) * dz));
            t > -BESIDE && t < length + BESIDE && q < if p.track { least } else { 2.5 + p.r }
        })
    }
    /// 너비가 `wide`인 이 칸이 달리는 선로의 여유에 걸리는가. 잣대는 `floor`와 같고, 승강장이 서는 자리만 세지 않는다.
    pub fn by_track(&self, [x, z, u, v]: [f64; 4], wide: f64) -> bool {
        const REACH: f64 = 7.;
        let length = js::hypot(&[u - x, v - z]);
        let (dx, dz, cx, cz) = ((u - x) / length, (v - z) / length, (x + u) / 2., (z + v) / 2.);
        let bins = |a: f64, b: f64| js::floor((js::min(a, b) - REACH) / SIZE) as i64..=js::floor((js::max(a, b) + REACH) / SIZE) as i64;
        let mut near = bins(x, u).flat_map(|a| bins(z, v).map(move |b| cell(a as f64, b as f64))).filter_map(|k| self.bins.get(&k)).flatten();
        near.any(|p| {
            let (t, q) = ((p.x - cx) * dx + (p.z - cz) * dz, (p.z - cz) * dx - (p.x - cx) * dz);
            p.track && js::abs(t) <= length / 2. + p.r && js::abs(q) <= wide / 2. + p.r
        })
    }
    /// 이 자리의 바로 위를, 곁의 다른 선로보다 뚜렷이 낮게 지나는 선로 가운데 가장 낮은 것의 꼭대기. 없으면 None. `floor`는 가장 높은
    /// 선로만 알려 준다. 서동탄 상행은 병점 남쪽에서 하행보다 1 m쯤 낮고, 구로와 구일 사이의 하행 완행은 옆의 선로보다 8.8 m 높다.
    /// 행당지하보차도에서는 옆 노선의 선로(`beside`)도 센다.
    pub fn lower_track(&self, x: f64, z: f64, w: f64, l: f64, rotation: f64) -> Option<f64> {
        /// 굴의 지붕이 선로의 자갈에 닿기 시작하는 높이 차이(0.44 m)보다 조금 작다.
        const APART: f64 = 0.4;
        /// 한 비탈에 나란한 선로는 떨어진 만큼 높이가 달라 보인다. 어느 노선의 비탈보다도 넉넉하다.
        const SLOPE: f64 = 0.06;
        /// `floor`가 살피는 가장 넓은 둘레.
        const REACH: f64 = 4.;
        let (cs, sn) = (js::cos(rotation), js::sin(rotation));
        let out = js::hypot(&[w, l]) * 0.5 + REACH;
        let bins = |q: f64| js::floor((q - out) / SIZE) as i64..=js::floor((q + out) / SIZE) as i64;
        let cells = bins(x).flat_map(|a| bins(z).map(move |b| cell(a as f64, b as f64)));
        let inside = |p: &Sample, room: f64| {
            let (dx, dz) = (p.x - x, p.z - z);
            js::abs(dx * cs + dz * sn) <= w * 0.5 + room && js::abs(dz * cs - dx * sn) <= l * 0.5 + room
        };
        let samples = cells.filter_map(|at| self.bins.get(&at)).flatten().chain(&self.beside);
        let near: Vec<&Sample> = samples.filter(|p| p.track && !p.bored && inside(p, p.r)).collect();
        let below = |p: &&Sample| near.iter().any(|q| q.roof - p.roof > APART + SLOPE * js::hypot(&[q.x - p.x, q.z - p.z]));
        near.iter().copied().filter(|p| inside(p, 0.)).filter(below).map(|p| p.roof).reduce(js::min)
    }
    pub fn floor(&self, x: f64, z: f64, w: f64, l: f64, rotation: f64) -> f64 {
        #[cfg(test)]
        if let Some(floor) = &self.sampled {
            return floor(x, z, w, l, rotation);
        }
        assert!((x + z + w + l + rotation).is_finite(), "Invalid scenery footprint");
        let (cs, sn) = (js::cos(rotation), js::sin(rotation));
        let ex = (js::abs(cs) * w + js::abs(sn) * l) * 0.5 + 4.;
        let ez = (js::abs(sn) * w + js::abs(cs) * l) * 0.5 + 4.;
        let mut y = f64::NEG_INFINITY;
        let (right, last) = (js::floor((x + ex) / SIZE), js::floor((z + ez) / SIZE));
        let mut a = js::floor((x - ex) / SIZE);
        while a <= right {
            let mut b = js::floor((z - ez) / SIZE);
            while b <= last {
                for p in self.bins.get(&cell(a, b)).into_iter().flatten() {
                    let (dx, dz) = (p.x - x, p.z - z);
                    if js::abs(dx * cs + dz * sn) > w * 0.5 + p.r || js::abs(dz * cs - dx * sn) > l * 0.5 + p.r {
                        continue;
                    }
                    if p.roof > y {
                        y = p.roof;
                    }
                }
                b += 1.;
            }
            a += 1.;
        }
        y
    }
}

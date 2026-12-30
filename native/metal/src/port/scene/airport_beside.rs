//! 인천2호선의 장면에서 검암 둘레를 지나는 공항철도의 선로. 지도의 배경 선로를 공항철도의 기준 선형에 맞는 높이와 자리에 놓고,
//! 그 밑에 네 선로를 함께 받치는 둑을 짓는다. 배경 선로를 따로 짓지 않으므로 레일과 전차선은 한 벌이다.
//! 공항철도의 장면에서 인천2호선을 그리는 것은 crossing_line.rs다. 공항철도의 검암역은 인천2호선의 검암역에 함께 붙고
//! (`crossing_line::station_beside`), 여기서는 둑과 전주가 그 자리를 비운다. 열차는 그리지 않는다.
//!
//! 둑의 비탈과 어깨의 폭은 추정이다. 땅의 메시는 돋우지 않는다. 32 m 칸이라 돋우면 옆의 길과 역 밑의 땅까지 함께 오른다.
use super::ballast::shoulder_stone;
use super::geometry::Batch;
use super::land::{Cell, SideTrack, Yards};
use super::rail_ground::bank_surface;
use super::sidetrack_support::{RAIL_TOP, joined};
use super::turnout::platform_end;
use super::wayside::road_axes;
use super::yard_joins::{beside, on_course};
use crate::course::Course;
use crate::geom::{Vector3, v3};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{Mat, WEB_LOOK};
use std::sync::Arc;

/// 검암에서 청라 쪽으로 잰 구간. 두 끝에서는 땅이 공항철도의 노반보다 높아(셈: 1.1 m, 7 m) 배경 선로가 땅을 따르므로, 둘 가운데
/// 높은 쪽을 고르면 턱 없이 이어진다. 땅과 노반은 -1060 m와 +770 m쯤에서 만난다.
const SPAN: [f64; 2] = [-1160., 900.];
/// 선형의 자리로 옮기는 구간과, 그 밖에서 지도의 자리로 돌아가는 길이.
const MOVED: [f64; 2] = [-1100., 790.];
const FADE: f64 = 60.;
/// 하행 선로에서 옆으로 이 안에 있는 선로. 바깥 본선 둘과 청라 쪽의 유치선이 든다.
const ACROSS: [f64; 2] = [-16., 32.];
/// 위의 구간이 다 드는 상자: x와 z의 두 끝. 다른 구내를 싸게 거른다.
const AROUND: [[f64; 2]; 2] = [[-27_900., -25_650.], [-450., -260.]];
/// 지도의 선로가 이만큼 안에서 나란하면 선형의 그 선로다. 가장 멀리 옮기는 곳은 승강장 옆의 1.1 m다(셈).
const NEAR: f64 = 1.5;
/// 1 m 가는 동안 이보다 많이 다가가거나 멀어지면 건넘선이다.
const DRIFT: f64 = 0.05;

/// 이 선형의 밑을 지나는 공항철도의 기준 선형. 인천2호선에만 있다.
pub fn airport(c: &Course) -> Option<&Arc<Course>> {
    if WEB_LOOK {
        return None;
    }
    let home = c.track.lane.as_ref().map_or(c, |lane| &*lane.course);
    home.track.beneath.as_ref()?.courses().first()
}
/// 공항철도에서 본 자리.
pub struct Spot<'a> {
    pub course: &'a Arc<Course>,
    /// 기준 선형의 거리와 하행 선로에서 옆으로 떨어진 거리.
    pub d: f64,
    pub x: f64,
    /// 검암에서 청라 쪽으로 간 거리.
    pub t: f64,
}
pub fn on_line(c: &Course, x: f64, z: f64) -> Option<Spot<'_>> {
    let [across, along] = AROUND;
    if !(across[0]..across[1]).contains(&x) || !(along[0]..along[1]).contains(&z) {
        return None;
    }
    let course = airport(c)?;
    let [d, q] = on_course(course, x, z)?;
    let t = (d - middle(course)?) * course.dir;
    ((SPAN[0]..SPAN[1]).contains(&t) && (ACROSS[0]..ACROSS[1]).contains(&q)).then_some(Spot { course, d, x: q, t })
}
fn middle(o: &Course) -> Option<f64> {
    o.stations.iter().find(|s| s.stop.code == "A07").map(|s| s.d)
}
/// 검암의 둥근 지붕(stations/arex_geomam.rs)의 벽 밑 턱이 바깥 선로의 중심에서 나온 거리.
const WALL: f64 = 3.5;
/// 남쪽 대합실(stations/arex_hall_geomam.rs): 역의 가운데에서 앞뒤로 벽의 끝까지, 바깥 선로에서 차양의 끝까지.
const HALL: [f64; 2] = [52., 17.1];
/// 공항철도 검암역의 건물이 덮는 자리인가. 둥근 지붕과 남쪽 대합실이다. `room`은 더 비울 거리.
pub fn in_station(c: &Course, x: f64, z: f64, room: f64) -> bool {
    let [across, along] = AROUND;
    if !(across[0]..across[1]).contains(&x) || !(along[0]..along[1]).contains(&z) {
        return false;
    }
    let inside = || {
        let o = airport(c)?;
        let st = o.stations.iter().find(|s| s.stop.code == "A07")?;
        let [d, q] = on_course(o, x, z)?;
        let axes = || road_axes(o, st.d, false).into_iter().filter(|axis| axis.is_finite());
        let (left, right) = (js::min_of(axes()), js::max_of(axes()));
        let roof = d > platform_end(o, st, -1.) - room && d < platform_end(o, st, 1.) + room && q > left - WALL - room && q < right + WALL + room;
        let hall = js::abs(d - st.d) < HALL[0] + room && q > left - HALL[1] - room && q < left;
        Some(roof || hall)
    };
    inside().unwrap_or(false)
}
/// 이 자리를 지나는 공항철도의 노반 높이(`SideTrack::y`). 네 선로와 유치선은 한 노반에 있다고 본다(추정). 광교 너머에서는
/// 두 본선을 이어받는 구내 선로의 노반이다.
pub fn bed(c: &Course, x: f64, z: f64) -> Option<f64> {
    on_line(c, x, z).map(|p| p.course.frame(p.d).y - RAIL_TOP).or_else(|| crate::seoul::map::terminal_yards::bed(c, x, z))
}
/// 가장 가까운 선로와, 거기서 오른쪽으로 벗어난 거리.
fn aside(o: &Course, d: f64, x: f64) -> Option<(f64, f64)> {
    let axes = road_axes(o, d, false).into_iter().filter(|axis| axis.is_finite());
    axes.map(|axis| (axis, x - axis)).min_by(|p, q| js::abs(p.1).total_cmp(&js::abs(q.1)))
}
/// 지도의 마디를 공항철도의 선로 위로 옮긴 자리. 마디만으로 정해지므로 만나는 조각들이 같은 곳에서 만난다.
fn onto(c: &Course, yards: &Yards, [x, z]: [f64; 2]) -> [f64; 2] {
    let moved = || {
        let p = on_line(c, x, z)?;
        let part = smoothstep(MOVED[0] - FADE, MOVED[0], p.t) * (1. - smoothstep(MOVED[1], MOVED[1] + FADE, p.t));
        let (_, off) = aside(p.course, p.d, p.x).filter(|(_, off)| part > 0. && js::abs(*off) < NEAR)?;
        // 그 선로를 따라가는 조각이 하나라도 이 마디에 닿아야 한다. 건넘선의 가운데 마디는 그대로 둔다.
        let follows = |&[a, b, u, v]: &[f64; 4]| {
            let [px, pz] = if a == x && b == z { [u, v] } else { [a, b] };
            let [d, q] = beside(p.course, px, pz, p.d);
            aside(p.course, d, q).is_some_and(|(_, next)| js::abs(next - off) < DRIFT * js::abs(d - p.d))
        };
        if !joined(yards, x, z).any(follows) {
            return None;
        }
        let q = p.course.place(p.d, (p.x - off * part) * p.course.layout_sign(p.d), 0.);
        Some([q.x, q.z])
    };
    moved().unwrap_or([x, z])
}
pub fn onto_road(c: &Course, yards: &Yards, [x, z, u, v]: [f64; 4]) -> [f64; 4] {
    let ([x, z], [u, v]) = (onto(c, yards, [x, z]), onto(c, yards, [u, v]));
    [x, z, u, v]
}
/// `onto_road`가 선로 위로 옮긴 끝 `at`에서 `own` 쪽으로 나가는 레일의 방향. 분기기 둘레에서도 본선의 레일이 갈래 쪽으로 굽지
/// 않는다(`wide_yards::refuge_way`와 같은 까닭이다).
pub fn way(c: &Course, at: [f64; 2], own: [f64; 2]) -> Option<[f64; 2]> {
    const ON: f64 = 0.02;
    const HALF: f64 = 0.5;
    /// 약 8도. 이보다 비끼면 그 선로를 따라 나가는 레일이 아니다.
    const ALONG: f64 = 0.99;
    let p = on_line(c, at[0], at[1])?;
    aside(p.course, p.d, p.x).filter(|(_, off)| js::abs(*off) < ON)?;
    let spot = |d: f64| {
        let (axis, _) = aside(p.course, d, p.x)?;
        Some(p.course.place(d, axis * p.course.layout_sign(d), 0.))
    };
    let (from, to) = (spot(p.d - HALF)?, spot(p.d + HALF)?);
    let (dx, dz) = (to.x - from.x, to.z - from.z);
    let long = js::hypot(&[dx, dz]);
    let along = (dx * own[0] + dz * own[1]) / long;
    let sign = js::sign(along);
    (js::abs(along) > ALONG).then_some([dx / long * sign, dz / long * sign])
}

/// 둑의 단면을 재는 간격.
const STEP: f64 = 5.;
/// 바깥 선로의 중심에서 둑의 어깨까지. 선로 받침의 반너비 2.44 m에 조금 더한 값이다. 추정.
const SHOULDER: f64 = 2.6;
/// 노반의 높이에서 둑의 윗면까지. 옆 선로의 자갈 둑(`siding_slopes`)의 비탈이 시작하는 높이와 같다.
const UNDER: f64 = 0.21;
/// 1 m 내려갈 때 옆으로 나가는 거리. 옆 선로의 자갈 둑과 같다. 추정.
const RUN: f64 = 1.5;
/// 비탈의 이 높이까지는 자갈이고 그 밑은 풀이다. 공항철도 제 장면의 둑(`rail_ground`)은 레일에서 3.32 m 밑에서 바뀐다.
const GRAVEL: f64 = 3.32 - RAIL_TOP - UNDER;
/// 비탈의 끝을 찾아 나가는 걸음과 한도.
const REACH: f64 = 0.5;
const WIDEST: f64 = 14.;
/// 남쪽 대합실의 뒷벽은 바깥 선로에서 3.55 m에 있다. 그 앞에서는 비탈이 이만큼만 나가고 옹벽이 받친다.
const BEHIND: f64 = 0.5;
/// 승강장의 계단이 둑 속으로 내려가는 구간. 역의 가운데에서 앞뒤로 넉넉히 잡은 추정이다.
const WELLS: f64 = 15.;
/// 거기서 어깨에 남기는 윗면의 너비. 역의 바닥판(`lay_deck`)은 바깥 선로에서 2.3 m까지라 그 밑으로 조금 들어간다.
const LIP: f64 = 0.6;
/// 비탈의 끝을 땅속에 묻는 깊이.
const SUNK: f64 = 0.3;
/// 검암의 `Stretch::origin`.
const ORIGIN: [f64; 2] = [-26_762., -358.];

/// 나란한 배경 선로들을 한 둑이 받치는 구간. 신도림 서쪽의 1호선(line_one_beside.rs)도 이 둑을 쓴다.
pub struct Stretch {
    /// 배경 선로가 따르는 기준 선형.
    pub course: Arc<Course>,
    /// `Spot::t`를 재는 역의 거리와, 거기서 잰 구간.
    pub middle: f64,
    pub span: [f64; 2],
    /// 구간이 다 드는 상자: x와 z의 두 끝.
    pub around: [[f64; 2]; 2],
    /// 무늬를 재는 바탕. 좌표가 커서 무늬가 떨리지 않게 한다.
    pub origin: [f64; 2],
    /// `middle`의 역에서 대합실과 계단이 둑에 걸리는가.
    pub station: bool,
    pub on: for<'a> fn(&'a Course, f64, f64) -> Option<Spot<'a>>,
    /// 기준 선형의 거리에서 노반의 높이.
    pub bed: fn(&Course, f64) -> f64,
}
impl Stretch {
    /// 둑이 받치는 선로가 들어 있는 칸들.
    pub fn cells(&self) -> impl Iterator<Item = Cell> + use<> {
        let [i, j] = self.around.map(|[a, z]| (a / 250.).floor() as i32..=(z / 250.).floor() as i32);
        i.flat_map(move |i| j.clone().map(move |j| (i, j)))
    }
}
/// 검암 둘레의 공항철도.
pub fn stretch(c: &Course) -> Option<Stretch> {
    let course = airport(c)?.clone();
    let middle = middle(&course)?;
    Some(Stretch { course, middle, span: SPAN, around: AROUND, origin: ORIGIN, station: true, on: on_line, bed: |o, d| o.frame(d).y - RAIL_TOP })
}
struct Section {
    /// 어깨의 자리, 비탈의 너비, 비탈 밑 옹벽의 발치. 왼쪽과 오른쪽.
    edges: [f64; 2],
    runs: [f64; 2],
    feet: [f64; 2],
    /// 윗면의 높이.
    level: f64,
}
/// 배경 선로들을 함께 받치는 둑. 선로마다 옹벽을 세우면 그 사이가 도랑이 된다.
pub struct Bank {
    stretch: Stretch,
    first: f64,
    sections: Vec<Option<Section>>,
}
fn point(o: &Course, d: f64, x: f64) -> [f64; 2] {
    let p = o.place(d, x * o.layout_sign(d), 0.);
    [p.x, p.z]
}
impl Bank {
    /// `tracks`는 `Stretch::cells`의 칸들에 그려지는 배경 선로다. `clear`는 그 자리에 그 높이의 흙이 있어도 되는가다. 비탈은 길과 물 앞에서
    /// 멈추고 거기서부터 옹벽이다.
    pub fn new(c: &Course, stretch: Stretch, tracks: &[SideTrack], ground: &dyn Fn(f64, f64) -> f64, clear: &dyn Fn(f64, f64, f64) -> bool) -> Option<Self> {
        let (course, own, on_line) = (stretch.course.clone(), stretch.middle, stretch.on);
        let ends = stretch.span.map(|t| own + t * course.dir);
        let (first, last) = (js::min(ends[0], ends[1]), js::max(ends[0], ends[1]));
        let spot = |x: f64, z: f64, y: f64| on_line(c, x, z).map(|p| [p.d, p.x, y]);
        let pieces: Vec<[[f64; 3]; 2]> = tracks.iter().filter_map(|t| Some([spot(t.x, t.z, t.y)?, spot(t.u, t.v, t.h)?])).collect();
        let section = |d: f64| {
            let bed = (stretch.bed)(&course, d);
            let on = |[a, z]: &[[f64; 3]; 2]| {
                if d < js::min(a[0], z[0]) || d >= js::max(a[0], z[0]) {
                    return None;
                }
                let t = (d - a[0]) / (z[0] - a[0]);
                (js::abs(mix(a[2], z[2], t) - bed) < 0.3).then(|| mix(a[1], z[1], t))
            };
            let axes: Vec<f64> = pieces.iter().filter_map(on).collect();
            if axes.is_empty() {
                return None;
            }
            let edges = [js::min_of(axes.iter().copied()) - SHOULDER, js::max_of(axes.iter().copied()) + SHOULDER];
            let level = bed - UNDER;
            let soil = |x: f64| {
                let [x, z] = point(&course, d, x);
                ground(x, z)
            };
            // 땅이 더 높으면 둑이 없다.
            if [edges[0], (edges[0] + edges[1]) / 2., edges[1]].into_iter().all(|x| soil(x) >= level) {
                return None;
            }
            let run = |side: usize| {
                let out = [-1., 1.][side];
                if soil(edges[side]) >= level {
                    return 0.;
                }
                // 거리의 왼쪽이 남쪽이다.
                let widest = if stretch.station && side == 0 && js::abs(d - own) <= HALL[0] + STEP { BEHIND } else { WIDEST };
                let mut run = 0.;
                while run + REACH <= widest {
                    let next = run + REACH;
                    let ([x, z], y) = (point(&course, d, edges[side] + out * next), level - next / RUN);
                    if !clear(x, z, y) {
                        break;
                    }
                    run = next;
                    if y <= ground(x, z) {
                        break;
                    }
                }
                run
            };
            Some(Section { edges, runs: [run(0), run(1)], feet: [0.; 2], level })
        };
        let mut sections: Vec<Option<Section>> = js::through(first, last, STEP).map(section).collect();
        // 길 앞에서 비탈이 갑자기 끊기지 않게, 1 m 가는 동안 1 m까지만 넓어지고 좁아진다.
        let count = sections.len();
        for (i, from) in (1..count).map(|i| (i, i - 1)).chain((1..count).rev().map(|i| (i - 1, i))) {
            let Some(most) = sections[from].as_ref().map(|s| s.runs.map(|run| run + STEP)) else { continue };
            if let Some(s) = &mut sections[i] {
                s.runs = [js::min(s.runs[0], most[0]), js::min(s.runs[1], most[1])];
            }
        }
        for (i, s) in sections.iter_mut().enumerate() {
            let Some(s) = s else { continue };
            let d = first + i as f64 * STEP;
            s.feet = [0, 1].map(|side| {
                let [x, z] = point(&course, d, s.edges[side] + [-1., 1.][side] * s.runs[side]);
                js::min(s.level - s.runs[side] / RUN, ground(x, z)) - SUNK
            });
        }
        Some(Self { stretch, first, sections })
    }
    /// 이 자리의 둑 윗면. 비탈과 둑 밖에는 없다.
    pub fn top(&self, c: &Course, x: f64, z: f64) -> Option<f64> {
        let p = (self.stretch.on)(c, x, z)?;
        let at = (p.d - self.first) / STEP;
        let i = usize::try_from(at.floor() as i64).ok()?;
        let (s, t) = (self.sections.get(i)?.as_ref()?, self.sections.get(i + 1)?.as_ref()?);
        let part = at - i as f64;
        let edge = |side: usize| mix(s.edges[side], t.edges[side], part);
        (edge(0)..edge(1)).contains(&p.x).then(|| mix(s.level, t.level, part))
    }
    /// 한 칸에 드는 둑. 토막은 가운데가 놓인 칸이 그린다.
    pub fn draw(&self, b: &Batch, cell: Cell) {
        let Stretch { course, middle, origin, station, .. } = &self.stretch;
        let o = &**course;
        for (i, pair) in self.sections.windows(2).enumerate() {
            let [Some(s), Some(t)] = pair else { continue };
            let d = self.first + i as f64 * STEP;
            let [x, z] = point(o, d + STEP / 2., 0.);
            if ((x / 250.).floor() as i32, (z / 250.).floor() as i32) != cell {
                continue;
            }
            // 왼쪽 발치에서 오른쪽 발치까지: 발치, 비탈의 끝, 자갈의 끝, 어깨.
            let outline = |s: &Section, d: f64| {
                let half = |side: usize| {
                    let (out, run) = ([-1., 1.][side], s.runs[side]);
                    let stone = js::min(run, GRAVEL * RUN);
                    [(run, s.feet[side]), (run, s.level - run / RUN), (stone, s.level - stone / RUN), (0., s.level)].map(|(q, y)| {
                        let [x, z] = point(o, d, s.edges[side] + out * q);
                        v3(x, y, z)
                    })
                };
                let ([a, b, c, e], [p, q, r, s]) = (half(0), half(1));
                [a, b, c, e, s, r, q, p]
            };
            let (from, to) = (outline(s, d), outline(t, d + STEP));
            let (stone, tone) = shoulder_stone(&b.kit, 0x988b75);
            let mut strips: Vec<(usize, [Vector3; 4])> = (0..7).map(|k| (k, [from[k], from[k + 1], to[k + 1], to[k]])).collect();
            if *station && js::abs(d + STEP / 2. - middle) < WELLS {
                // 계단이 지나는 데서는 윗면을 두 어깨에만 둔다. 그 사이는 역의 바닥판이 덮는다.
                let (_, [a, b, c, e]) = strips.remove(3);
                let inward = |p: Vector3, q: Vector3| {
                    let part = LIP / p.distance_to(q);
                    v3(mix(p.x, q.x, part), mix(p.y, q.y, part), mix(p.z, q.z, part))
                };
                strips.push((3, [a, inward(a, b), inward(e, c), e]));
                strips.push((3, [inward(b, a), b, c, inward(c, e)]));
            }
            for (k, corners) in strips {
                if js::max(corners[0].distance_to(corners[1]), corners[3].distance_to(corners[2])) < 0.01 {
                    continue;
                }
                let wall = k == 0 || k == 6;
                let (key, color, tile) = match k {
                    0 | 6 => (Mat::CEMENT, 0x9b988f, 2.5),
                    1 | 5 => (bank_surface(b), 0xe4e4e4, 23.),
                    _ => (stone, tone, 2.15),
                };
                // 옹벽은 둑의 바깥을, 나머지는 위를 본다.
                let toward = if wall {
                    let (out, back) = if k == 0 { (from[3], from[4]) } else { (from[4], from[3]) };
                    v3(out.x - back.x, 0., out.z - back.z)
                } else {
                    v3(0., 1., 0.)
                };
                let along = [d, d, d + STEP, d + STEP].map(|d| d - self.first);
                let place = |i: usize| {
                    let p = corners[i];
                    let uv = if wall { [along[i] / tile, p.y / tile] } else { [(p.x - origin[0]) / tile, (p.z - origin[1]) / tile] };
                    (p, uv)
                };
                let order = if faces(&corners, toward) { [0, 1, 2, 3] } else { [1, 0, 3, 2] };
                b.quad_uv(key, order.map(place), color);
            }
        }
    }
}
/// 네 꼭짓점을 도는 차례가 `toward`에서 보이는 쪽인가. 한 변이 접힌 사각형도 가리도록 두 대각선으로 잰다.
fn faces([a, b, c, d]: &[Vector3; 4], toward: Vector3) -> bool {
    let (p, q) = ([c.x - a.x, c.y - a.y, c.z - a.z], [d.x - b.x, d.y - b.y, d.z - b.z]);
    let n = [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]];
    n[0] * toward.x + n[1] * toward.y + n[2] * toward.z >= 0.
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::Database;

    /// 공항철도의 선형은 인천2호선에만 달려 있고, 구간은 상자 안에 다 든다.
    #[test]
    fn only_incheon_two_knows_the_line_beneath() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let c = &db.trunk("Kb")[0];
        let o = airport(c).expect("공항철도가 없다");
        assert_eq!(&*o.line.code, "Ke");
        assert!(airport(o).is_none());
        let own = middle(o).unwrap();
        for t in js::through(SPAN[0] + 1., SPAN[1] - 1., 10.) {
            let d = own + t * o.dir;
            for x in [ACROSS[0] + 0.1, 0., ACROSS[1] - 0.1] {
                let [x, z] = point(o, d, x);
                assert!(on_line(c, x, z).is_some_and(|p| js::abs(p.t - t) < 0.1), "{t}: {x:.0} {z:.0}");
            }
        }
    }
    #[test]
    fn a_folded_quad_still_faces_up() {
        let [a, b, c, d] = [v3(0., 0., 0.), v3(0., 0., 1.), v3(1., 0., 1.), v3(1., 0., 0.)];
        let up = v3(0., 1., 0.);
        assert!(faces(&[a, b, c, d], up) && !faces(&[b, a, d, c], up));
        assert!(faces(&[a, a, c, d], up) && faces(&[a, b, c, c], up));
    }
}

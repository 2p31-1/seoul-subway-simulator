//! `src/scene/turnout.ts`.
use super::geometry::{Batch, Lift, P, Sweep};
use super::other_lines::{axis, crosses, one_hall, other_roads, rise};
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::platform_access::{BACK_ACCESS, stairs_back};
use crate::scene::points::lay_blades;
use crate::scene::way::{far_siding_at, gap_at, siding_at};
use crate::seoul::map::l1::{CROSSOVER, crossed_at, crossing_diamonds, crossing_toes, sinnae_crossover};
use crate::seoul::map::{leaving_by, nose, uneven};
use crate::seoul::rail_map::GYEONGBU_ENDS;

// Projected platform outlines (OSM 627907293/4, 628199122/5 and
// 628199084/7) relative to each formation centre. The 5 m clearance
// at the front of a train is a modelling allowance.
pub fn platform_reach(c: &Course, st: &Platform, side: f64) -> f64 {
    if let Some([north, south]) = st.reach {
        return js::max(st.half, if side * c.dir < 0. { north } else { south });
    }
    if st.stop.code == "K119" {
        return 105.;
    }
    // OSM 226245427 at Gaehwa. Both spare cars are at the airport end.
    if c.line.code == "K9" && st.stop.code == "901" && side * c.dir > 0. {
        return 107.6;
    }
    // EverLine halls are about 40 m long for a single 16 m car.
    if c.line.code == "Kk" {
        return js::max(st.half, 20.);
    }
    if c.line.code != "Kh" || !st.outside {
        return st.half;
    }
    match st.stop.code.as_str() {
        "K415" => js::max(st.half, 69.),
        "K418" => js::max(st.half, if side * c.dir < 0. { 107.6 } else { 72.6 }),
        "K419" => js::max(st.half, 70.),
        "K420" => js::max(st.half, 70.7),
        _ => js::max(st.half, 72.),
    }
}
/// Where a station has a third road and no fourth: 1 where it lies `siding_at`
/// from the own road, 2 where it lies as far from the opposite one.
pub fn lone_road(st: &Platform) -> Option<u8> {
    match st.siding.as_deref() {
        Some("beside" | "behind") => Some(1),
        Some("across" | "beyond") => Some(2),
        _ => None,
    }
}
/// A station with an island on both sides of the opposite road and the third road beyond, seen
/// from the road that has none behind its platform (International Business District).
pub fn between_islands(st: &Platform) -> bool {
    lone_road(st) == Some(2) && st.layout.as_deref() == Some("island")
}
pub fn platform_end(c: &Course, st: &Platform, side: f64) -> f64 {
    st.d + side * platform_reach(c, st, side)
}

// The loop at Gunpo is left of the line, the second road from there to
// Dangjeong on its right. One ends at a turnout midway before the other
// begins. Length of that turnout, or none where the roads run through.
pub fn swap_length(c: &Course, st: &Platform, side: f64) -> Option<f64> {
    let next = c.stations.get(st.index.checked_add_signed(side as isize)?)?;
    let flank = |p: &Platform| p.siding.as_deref() == Some("flank");
    if st.siding.is_none() || !st.parallel || !next.parallel || next.siding.is_none() || flank(st) == flank(next) {
        return None;
    }
    Some(if flank(st) { 140. } else { 240. })
}

// OSM 405047350 and 405047349 share the same two junctions with the
// inner roads. From the platform centre, Hoegi is west and Sangbong east.
/// How much later than usual the roads draw together past a station. South of Pyeongtaek the low
/// islands reach 233 m, and in OSM the two Line 1 roads are still 27 m apart there and 18 m at 390 m.
pub fn long_yard(c: &Course, st: &Platform, side: f64) -> f64 {
    if c.line.code.starts_with("K1") && st.stop.code == "P165" && side * c.dir > 0. { 121. } else { 0. }
}
pub fn turnout_end(c: &Course, st: &Platform, side: f64) -> f64 {
    if swap_length(c, st, side).is_some() {
        let next = &c.stations[(st.index as f64 + side) as usize];
        return st.d + side * (js::abs(next.d - st.d) / 2. - 20.);
    }
    if st.stop.code == "K119" {
        if c.line.shared {
            return st.d + side * crate::seoul::map::jungnang::toe(side * c.dir);
        }
        return st.d + side * if side * c.dir < 0. { 185. } else { 239. };
    }
    crate::seoul::map::fit_turnout(c, st, side, platform_end(c, st, side) + side * (164. + long_yard(c, st, side)))
}

/// The same for the loop of the opposite road.
pub fn far_turnout_end(c: &Course, st: &Platform, side: f64) -> f64 {
    crate::seoul::map::fit_far_turnout(c, st, side, turnout_end(c, st, side))
}

/// The middle of the stairs.
pub fn platform_access(c: &Course, st: &Platform) -> f64 {
    // One building stands over both pairs of tracks at Susaek (OSM), 29 m towards
    // Munsan from the platforms for Yongsan and 9 m from those for Seoul Station.
    let susaek = one_hall(c, &st.stop.name) && st.stop.code == "K317";
    match bridge_house(c, st).or(susaek.then_some([-7290.17, -1645.83])) {
        Some([x, z]) => super::wayside::cross_section(c, x, z, st.d).0,
        None if stairs_back(st) => st.d + c.dir * BACK_ACCESS,
        None => st.d,
    }
}
/// The middle of a building over the tracks that stands away from the middle of
/// the platforms. At Digital Media City OSM has it 30 m towards Munsan, one block
/// across the tracks of both services, so its place comes from the ground.
pub fn bridge_house(c: &Course, st: &Platform) -> Option<[f64; 2]> {
    (st.stop.code == "K316" && matches!(&*c.line.code, "Kc" | "KcS") && c.line.shared).then_some([-6869., -1321.3])
}

pub const HEAD_WIDTH: f64 = 0.067;
/// 텅레일이 시작하는 곳의 두 선로 사이.
pub const TIP: f64 = 0.012;
pub fn rail_centre(gauge: f64) -> f64 {
    (gauge + HEAD_WIDTH) / 2.
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Switch {
    pub sign: f64,
    pub toe: f64,
    /// 텅레일의 끝. `toe`에서는 레일 둘이 이미 머리 폭만큼 벌어져 있다.
    pub tip: f64,
    pub crossing: f64,
    pub dir: f64,
}
pub type Axis<'a> = &'a dyn Fn(f64) -> f64;

// Solve for the visible blade and the crossing along the same easing curve
// used by the centre lines. All offsets are in the local layout frame.
pub fn switch_geometry(start: f64, end: f64, delta: Axis, gauge: f64) -> Switch {
    let sign = js::sign(delta(end));
    let at = |x: f64| {
        let (mut a, mut z) = (start, end);
        for _ in 0..24 {
            let d = (a + z) / 2.;
            if delta(d) * sign < x {
                a = d;
            } else {
                z = d;
            }
        }
        (a + z) / 2.
    };
    Switch { sign, toe: at(0.069), tip: at(TIP), crossing: at(2. * rail_centre(gauge)), dir: js::sign(end - start) }
}

/// 갈라지는 두 선로를 배치 좌표로 가리킨다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Road {
    Own,
    Gap,
    Siding,
    Far,
    /// `other_roads`의 번호.
    Line(usize),
    /// 강동을 지나 5호선에서 갈라지는 마천지선.
    Macheon,
    /// 두정과 천안, 병점의 건넘선, 거기서 붙는 경부1선의 본선. `crossed_at`의 번호. 서동탄의 장면에서는 건넘선도 옆 노선의
    /// 선로라, `CROSSOVER`에 `other_roads`의 번호를 더한 것이다.
    Crossed(usize),
}
impl Road {
    pub fn at(self, c: &Course, d: f64) -> f64 {
        match self {
            Self::Own => 0.,
            Self::Gap => gap_at(c, d),
            Self::Siding => siding_at(c, d),
            Self::Far => far_siding_at(c, d),
            Self::Line(i) => axis(c, i, d),
            Self::Crossed(i) if c.line.code == "K1D" => axis(c, i - CROSSOVER, d),
            Self::Crossed(i) => crossed_at(c, d, i),
            Self::Macheon => match &c.track.lane {
                Some(lane) => gap_at(c, d) + leaving_by(&lane.course, lane.reference(d)),
                None => -leaving_by(c, d),
            },
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turnout {
    pub start: f64,
    pub end: f64,
    pub main: Road,
    pub branch: Road,
    /// 텅레일이 따로 움직인다.
    pub moves: bool,
}
struct Turnouts(Vec<Turnout>);
/// 노선의 역과 단선 끝, 다른 노선과 갈라지는 곳의 분기기. 구내의 분기기는 구내가 놓는다.
pub fn turnouts(c: &Course) -> &[Turnout] {
    &c.memo.peek(|| {
        let mut list = station_turnouts(c);
        list.extend(inner_turnouts(c, &list));
        list.extend(macheon_turnout(c));
        if c.line.shared {
            list.extend(line_forks(c).iter().map(|f| Turnout { start: f.start, end: f.end, main: f.main, branch: Road::Line(f.road), moves: true }));
        }
        // 벌어지지 않는 갈림에는 놓을 텅레일도 크로싱도 없다.
        list.retain(|t| js::abs(t.end - t.start) > 1. && js::abs(t.branch.at(c, t.end) - t.main.at(c, t.end)) > 0.5);
        // 고무 바퀴와 자기부상에는 텅레일이 없다. 높이가 다른 선로의 레일은 따로 들어 올려 그린다.
        let railed = !matches!(&*c.line.train.code, "Kj" | "Kn" | "Kp");
        for t in &mut list {
            t.moves &= railed && c.beside(t.start) == 0.;
        }
        Turnouts(list)
    }).0
}
/// 두정 북쪽과 천안, 병점 남쪽의 건넘선과 6호선 신내 앞의 건넘선에 딸린 분기기. 장면을 짓는 기준 선형에만 있다. 신호의 진로와 지상자, 전선이 읽는 `turnouts`에는
/// 넣지 않는다: 건넘선으로 가는 열차가 없어 진로로 세면 안 된다. 장내신호기의
/// 자리(home_signals.rs)만 이것도 본다. 서동탄의 장면에는 가지가 떠난 뒤의 병점 건넘선 셋이 들어 있다. 두 끝이 모두 옆 노선의
/// 선로라 그 신호기의 자리와는 상관없다.
pub fn crossing_turnouts(c: &Course) -> &[Turnout] {
    struct Crossings(Vec<Turnout>);
    let road = |i: usize| match i {
        0 => Road::Own,
        3 => Road::Gap,
        4 => Road::Siding,
        5 => Road::Far,
        _ => Road::Crossed(i),
    };
    let own = |(start, way, roads): (f64, f64, [usize; 2])| crossing_turnout(c, start, way, roads.map(road), c.beside(start) == 0.);
    &c.memo.peek(|| Crossings(crossing_toes(c).into_iter().filter_map(own).chain(crossings_beside(c)).collect())).0
}
/// `start`에서 `way` 쪽으로 벌어지는 건넘선의 분기기.
fn crossing_turnout(c: &Course, start: f64, way: f64, [main, branch]: [Road; 2], moves: bool) -> Option<Turnout> {
    const LONGEST: f64 = 100.;
    const APART: f64 = 2.2;
    let apart = |d: f64| js::abs(branch.at(c, d) - main.at(c, d));
    let end = js::through(10., LONGEST, 1.).map(|u| start + way * u).find(|d| apart(*d) > APART)?;
    Some(Turnout { start, end, main, branch, moves })
}
/// 서동탄의 장면에서 옆 노선의 두 선로를 잇는 건넘선의 분기기. 건넘선의 끝마다 거기서 만나는 선로가 곧은 쪽이다.
fn crossings_beside(c: &Course) -> Vec<Turnout> {
    /// 건넘선은 본선에서 1~2 cm 떨어진 데서 시작한다.
    const NEAR: f64 = 0.05;
    if c.line.code != "K1D" || c.track.lane.is_some() {
        return vec![];
    }
    let (links, roads): (Vec<_>, Vec<_>) = other_roads(c).partition(|(i, _)| crosses(c, *i));
    let mut out = vec![];
    for (i, [from, to]) in links {
        for (start, way) in [(from, 1.), (to, -1.)] {
            let meets = |(j, [a, z]): &&(usize, [f64; 2])| {
                (*a..=*z).contains(&start) && js::abs(axis(c, *j, start) - axis(c, i, start)) < NEAR && js::abs(rise(c, *j, start) - rise(c, i, start)) < 0.2
            };
            let main = roads.iter().find(meets).map(|(j, _)| Road::Line(*j));
            out.extend(main.and_then(|main| crossing_turnout(c, start, way, [main, Road::Crossed(CROSSOVER + i)], true)));
        }
    }
    out
}
/// 옆 노선의 선로에 놓이는 분기기의 높이. 그 선로의 레일과 같다.
fn beside_level(t: &Turnout) -> Option<Lift> {
    if let Road::Line(i) = t.main { Some((i, rise)) } else { None }
}
/// 마천지선이 5호선의 하행에서 갈라지는 분기기. 상행에서는 반대 선로에 있다.
fn macheon_turnout(c: &Course) -> Option<Turnout> {
    let down = c.track.lane.as_ref().map_or(c, |lane| &lane.course);
    let [from, end] = nose(down)?;
    let heel = js::through(from, end, 1.).into_iter().find(|d| leaving_by(down, *d) > 2.2)?;
    // 선로의 토막도 `from`에서 나뉜다.
    let at = |d: f64| c.track.lane.as_ref().map_or(d, |lane| lane.reference(d));
    let main = if c.track.lane.is_some() { Road::Gap } else { Road::Own };
    Some(Turnout { start: at(from + 0.01), end: at(heel), main, branch: Road::Macheon, moves: true })
}
/// 내 선로나 반대 선로(`opposite`)에서 텅레일 끝부터 크로싱까지의 구간. 앞의 값이 늘 작다.
/// 레일 사이에 놓는 물건이 비켜야 할 자리다. 가드레일의 몫은 들어 있지 않다.
pub fn turnout_spans(c: &Course, opposite: bool) -> Vec<[f64; 2]> {
    let half = rail_centre(c.line.train.gauge);
    let road = |d: f64| if opposite { gap_at(c, d) } else { 0. };
    let here = |t: &&Turnout| [t.main, t.branch].iter().any(|r| (r.at(c, t.start) - road(t.start)).abs() < 0.15);
    let span = |t: &Turnout| {
        let s = switch_geometry(t.start, t.end, &|d| t.branch.at(c, d) - t.main.at(c, d), half * 2. - HEAD_WIDTH);
        [js::min(s.tip, s.crossing), js::max(s.tip, s.crossing)]
    };
    turnouts(c).iter().filter(here).map(span).collect()
}
/// 줄기의 장면이 직접 그리는 안쪽 두 선로의 분기기. 대곡 서쪽에서 서해선이 갈라지는 곳이다.
fn inner_turnouts(c: &Course, known: &[Turnout]) -> Vec<Turnout> {
    const LONGEST: f64 = 130.;
    let mut out: Vec<Turnout> = vec![];
    for toe in crate::seoul::map::inner_toes(c) {
        for (main, branch) in [(Road::Own, Road::Siding), (Road::Gap, Road::Far)] {
            let apart = |d: f64| (branch.at(c, d) - main.at(c, d)).abs();
            for way in [-1., 1.] {
                // 텅레일 쪽으로는 붙어 있고, 다른 쪽으로는 차량 한 대만큼 벌어져야 분기기다.
                if apart(toe) > 0.1 || apart(toe - way * 4.) > 0.05 {
                    continue;
                }
                let Some(end) = js::through(10., LONGEST, 1.).map(|u| toe + way * u).find(|d| apart(*d) > 2.2) else { continue };
                let twice = |t: &Turnout| t.main == main && (t.start - toe).abs() < 20. && (t.end - t.start) * way > 0.;
                // 선로가 한자리에서 건너뛰면 분기기가 아니다. 텅레일 자리의 토막이 선로 사이를 가로질러 눕는다.
                if glides(apart, toe, end) && !known.iter().chain(&out).any(twice) {
                    out.push(Turnout { start: toe, end, main, branch, moves: true });
                }
            }
        }
    }
    out
}
/// `from`에서 `to`까지 두 선로 사이가 1 m에 1 m 넘게 뛰지 않는가.
fn glides(out: impl Fn(f64) -> f64, from: f64, to: f64) -> bool {
    js::through(0., (to - from).abs(), 1.).map(|x| out(from + js::sign(to - from) * x)).is_sorted_by(|p, q| (p - q).abs() < 1.)
}
/// 텅레일 쪽 끝에서 두 선로가 이보다 떨어져 있으면 분기기가 아니다. 추정.
const PARTED: f64 = 1.;
fn station_turnouts(c: &Course) -> Vec<Turnout> {
    let mut list = vec![];
    if !c.line.code.starts_with('K') || c.line.code == "Kp" {
        return list;
    }
    let mut add = |start: f64, end: f64, main: Road, branch: Road, moves: bool| list.push(Turnout { start, end, main, branch, moves });
    // Two sections share one single road where a station has no loop.
    let mut roads: Vec<[f64; 2]> = c.track.sections.iter().flatten().filter_map(|r| r.single).collect();
    roads.dedup();
    for [p, q] in roads {
        let throat = crate::seoul::track_spacing::throat(c, [p, q]);
        add(p, p - throat, Road::Own, Road::Gap, true);
        add(q, q + throat, Road::Own, Road::Gap, true);
    }
    for st in &c.stations {
        if st.siding.is_none() || st.stop.code == "211" {
            continue;
        }
        for side in [-1., 1.] {
            let (d, other) = (turnout_end(c, st, side), far_turnout_end(c, st, side));
            let heel = |d: f64| if st.stop.code == "K119" { platform_end(c, st, side) } else { d - side * swap_length(c, st, side).unwrap_or(140.) };
            let joins = |d: f64, main: Road, branch: Road| {
                let out = |d: f64| branch.at(c, d) - main.at(c, d);
                // South of Gangmae the inner pair passes to the line beside with 10 m still between the
                // roads. That is no turnout: its blades would lie straight across the ballast.
                out(d).abs() <= 0.01 && out(heel(d)).abs() >= 2. && (!c.line.shared || glides(out, d, heel(d)))
            };
            // The road beside or behind an island joins one running road only.
            let lone = lone_road(st);
            let opposite = if other == d { joins(other, Road::Own, Road::Siding) } else { joins(other, Road::Gap, Road::Far) };
            if uneven(&c.line) && lone != Some(1) && opposite {
                add(other, heel(other), Road::Gap, Road::Far, true);
            }
            let own = joins(d, Road::Own, Road::Siding);
            // 두정의 남쪽에서는 하행 쪽 대피선만 완행에 붙고, 상행 쪽은 완행에서 5.5 m 떨어진 채 경부1선으로 간다(OSM 571156272).
            // 상행에서 보면 제 선로에는 붙는 것이 없고 반대 선로에만 있다.
            let k1 = c.line.code.starts_with("K1");
            if !own && !(k1 && lone.is_none() && joins(d, Road::Gap, Road::Far)) {
                continue;
            }
            let end = heel(d);
            // Where one road ends nearer to the platform than the other, its turnout does too.
            let mut join = |main: Road, branch: Road| {
                let apart = |x: f64| (branch.at(c, x) - main.at(c, x)).abs() > 0.01;
                let near = js::through(0., (d - platform_end(c, st, side)).abs(), 2.).map(|x| d - side * x).find(|x| apart(*x));
                let start = near.filter(|x| (x - d).abs() > 10. && c.line.shared).unwrap_or(d);
                if k1 && (branch.at(c, start) - main.at(c, start)).abs() > PARTED {
                    return;
                }
                add(start, start + end - d, main, branch, true);
            };
            if own && lone != Some(2) {
                join(Road::Own, Road::Siding);
            }
            if lone != Some(1) && !uneven(&c.line) {
                join(Road::Gap, Road::Far);
            }
            if st.siding.as_deref() == Some("middle") {
                add(end, d, Road::Siding, Road::Far, false);
            }
        }
    }
    list
}
pub fn switches(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    // Tyres run over the crossover at Balgok without blades or a frog.
    if c.line.train.code == "Kj" {
        return;
    }
    for t in turnouts(c).iter().chain(crossing_turnouts(c)).filter(|t| t.start >= a && t.start < z) {
        let draw = || junction(b, t.start, t.end, &|d| t.main.at(c, d), &|d| t.branch.at(c, d));
        match beside_level(t) {
            Some(lift) => b.raised(lift, draw),
            None => draw(),
        }
    }
    for (near, [r, t]) in crossing_diamonds(c).into_iter().filter(|(near, _)| *near >= a && *near < z) {
        diamond(b, near, &|d| crossed_at(c, d, r), &|d| crossed_at(c, d, t), None);
    }
    // 텅레일은 레일을 비운 토막마다 제 몫을 놓는다. 시작점과 다른 토막에 걸치기도 한다.
    // 옆 노선의 건넘선이 있는 토막에는 이 노선의 분기기가 없으므로 통째로 그 높이에 놓는다.
    let across = |t: &&Turnout| js::min(t.start, t.end) < z && js::max(t.start, t.end) > a;
    match crossing_turnouts(c).iter().filter(across).find_map(beside_level) {
        Some(lift) => b.raised(lift, || lay_blades(b, a, z)),
        None => lay_blades(b, a, z),
    }
}

/// A road of another line that leaves one of this line's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fork {
    /// By its number in `other_roads`.
    pub road: usize,
    /// 그 선로가 떠나는 이 노선의 선로.
    pub main: Road,
    pub start: f64,
    /// Where the two are a loading gauge apart.
    pub end: f64,
}
/// The turnouts between two lines. The other road is drawn from the place on where
/// it has left the common rails, so its ends tell where the blades are. One that takes
/// longer than any turnout to part is no turnout but two tables that differ.
pub fn line_forks(c: &Course) -> Vec<Fork> {
    const LONGEST: f64 = 130.;
    const APART: f64 = 2.2;
    // 금천구청의 남쪽에서 광명셔틀은 완행의 선로를 떠나 경부 본선에 올랐다가, 시흥연결선으로 본선을 다시 떠난다. 완행의 장면에서
    // 본선은 `Siding`과 `Far`다. 영등포와 구로에서도 본선을 떠나지만 거기는 구내의 모형이 분기기를 놓는다.
    let geumcheon = c.stations.iter().find(|s| s.stop.code == "P144").filter(|_| matches!(&*c.line.code, "K1S" | "K1D")).map(|s| s.d);
    let on_mains = |d: f64| geumcheon.is_some_and(|at| (GYEONGBU_ENDS[0]..GYEONGBU_ENDS[1]).contains(&((d - at) * c.dir)));
    let mut out: Vec<Fork> = vec![];
    for (road, [from, to]) in other_roads(c) {
        for (start, way) in [(from, 1.), (to, -1.)] {
            let level = |main: Road| if matches!(main, Road::Gap | Road::Far) { c.beside(start) } else { 0. };
            let meets = |main: &Road| {
                js::abs(axis(c, road, start) - main.at(c, start)) < 0.15 && js::abs(rise(c, road, start) - level(*main)) < 0.2
            };
            let mains: &[Road] = if on_mains(start) { &[Road::Own, Road::Gap, Road::Siding, Road::Far] } else { &[Road::Own, Road::Gap] };
            let Some(main) = mains.iter().copied().find(meets) else { continue };
            let within = |u: &f64| *u <= to - from;
            let mut ends = js::through(10., LONGEST, 1.).filter(within).map(|u| start + way * u);
            let Some(end) = ends.find(|d| js::abs(axis(c, road, *d) - main.at(c, *d)) > APART) else { continue };
            // Two lines beside this one can share the road that leaves it.
            if !out.iter().any(|f| f.main == main && js::abs(f.start - start) < 3. && (f.end - f.start) * way > 0.) {
                out.push(Fork { road, main, start, end });
            }
        }
    }
    out
}
/// 두 본선 사이에서 X로 엇갈리는 두 건넘선(가위 모양)과 그 두 본선, 두 건넘선이 만나는 자리. 여섯 크로싱이 몇 미터 안에 모여, 저마다
/// 가드레일을 다 놓으면 옆 크로싱의 레일과 가드레일을 가로지른다.
#[derive(Clone, Copy)]
pub struct Scissors<'a> {
    pub mains: [Axis<'a>; 2],
    pub links: [Axis<'a>; 2],
    pub middle: f64,
}
impl Scissors<'_> {
    /// `crossing`에서 잰 `reach` 가운데, 선로 `route`의 `side` 쪽 가드레일이 다른 레일과 다른 건넘선의 가드레일에 닿지 않는 토막들.
    fn clear(&self, route: Axis, side: f64, crossing: f64, [from, to]: [f64; 2], half: f64) -> Vec<[f64; 2]> {
        /// 다른 레일의 가운데까지. 레일 머리와 가드레일의 반 너비에 바퀴의 플랜지가 지나는 틈 0.045 m(추정)를 더했다.
        const RAIL: f64 = 0.11;
        /// 다른 건넘선의 가드레일이 놓일 자리의 가운데까지. 두 가드레일의 너비 0.064 m에 끝이 벌어지는 몫을 더한 추정이다.
        const GUARD: f64 = 0.16;
        /// 이보다 짧은 토막은 놓지 않는다. 추정이다.
        const LEAST: f64 = 0.8;
        /// 두 건넘선이 만나는 자리에서 이만큼은 가운데의 무딘 크로싱이 제 가드레일을 놓는다(`blunt_guards`).
        const BLUNT: f64 = 2.7;
        const STEP: f64 = 0.05;
        let free = |u: f64| {
            let d = crossing + u;
            let (own, x) = (route(d), route(d) + guard_offset(side, half, u));
            let apart = |roads: &[Axis], rail: f64, room: f64| {
                let others = roads.iter().map(|r| r(d)).filter(|r| js::abs(r - own) > 1e-9);
                others.flat_map(|r| [r - rail, r + rail]).all(|q| js::abs(q - x) >= room)
            };
            let linked = self.links.iter().any(|r| js::abs(r(d) - own) <= 1e-9);
            let theirs = linked && crossing != self.middle && js::abs(d - self.middle) < BLUNT;
            !theirs && apart(&self.mains, half, RAIL) && apart(&self.links, half, RAIL) && apart(&self.links, half - 0.125, GUARD)
        };
        let count = js::ceil((to - from) / STEP);
        let at = |n: f64| from + (to - from) * n / count;
        let mut out: Vec<[f64; 2]> = vec![];
        for n in js::range(0., count).filter(|n| free(at(n + 0.5))) {
            match out.last_mut() {
                Some(last) if last[1] == at(n) => last[1] = at(n + 1.),
                _ => out.push([at(n), at(n + 1.)]),
            }
        }
        out.retain(|[u, v]| v - u >= LEAST);
        out
    }
}
pub fn junction(b: &Batch, start: f64, end: f64, main: Axis, branch: Axis) {
    junction_among(b, start, end, main, branch, None);
}
/// `junction`과 같고, 가위 모양에 든 분기기면(`among`) 가드레일이 거기의 다른 레일을 비킨다.
pub(super) fn junction_among(b: &Batch, start: f64, end: f64, main: Axis, branch: Axis, among: Option<&Scissors>) {
    let half = rail_centre(b.course.line.train.gauge);
    let Switch { sign: s, toe, tip, crossing, dir } = switch_geometry(start, end, &|d| branch(d) - main(d), half * 2. - HEAD_WIDTH);
    let h = |d: f64, x: f64| js::sin(b.frame(d).roll) * b.course.layout_sign(d) * x;
    // 전철기와 간은 텅레일 끝의 옆에 있다. 0.3 m는 추정.
    let toe = if WEB_LOOK { toe } else { tip + dir * 0.3 };
    // The switch machine and throw rods sit outside/below the two running surfaces.
    // On Incheon Line 2 the third rail takes that side, and the machines lie between the roads (D0nF5q4J4-s 2970 s).
    let beside = if super::incheon2_track::slab_line(b.course.as_ref()) { s } else { -s };
    let own = super::props::placing::point_machine(b, toe, main(toe), beside);
    let outside = main(toe) + beside * (half + 0.84);
    if !own {
        b.box_(Mat::CEMENT, toe, outside, -0.254, 0.71, 0.19, 1.38, 0x837e75);
        b.box_(Mat::GRIME, toe, outside, -0.108, 0.604, 0.18, 1.15, 0x46433c);
        b.box_(Mat::STEEL, toe, outside, 0.011, 0.61, 0.075, 1.18, 0x787774);
        for shift in [-0.47, -0.36, 0.36, 0.47] {
            b.box_(Mat::RUBBER, toe + shift, outside, 0.053, 0.585, 0.023, 0.034, 0x312e29);
        }
    }
    // The machine brings its own rods.
    for u in if own { &[][..] } else { &[-0.16, 0.16] } {
        let d = toe + u;
        let x = main(d);
        b.box_(Mat::STEEL, d, x - s * 0.38, -0.102, 2. * half + 0.83, 0.043, 0.045, 0x6c665f);
        for k in [-1., 1.] {
            b.box_(Mat::GRIME, d, x + k * half, -0.131, 0.21, 0.045, 0.128, 0x52483e);
        }
    }
    // The blades are the inner rails of the two roads themselves, drawn along
    // their own curves. The web laid one more beside them in short straight
    // blocks, a third rail 136 mm inside the gauge.
    if WEB_LOOK {
        for i in 0..13 {
            let i = i as f64;
            let d = toe + dir * (i + 0.5) * 0.56;
            let x = main(d) + s * (half - 0.136 - i * 0.008);
            b.box_(Mat::GRIME, d, x, h(d, x - main(d)) - 0.072, 0.013 + i * 0.0043, 0.14, 0.568, 0x745944);
            b.box_(Mat::STEEL, d, x, h(d, x - main(d)) - 0.008, 0.012 + i * 0.004, 0.016, 0.568, 0xababa6);
        }
    }
    frog(b, crossing, s, main, branch, among);
}
/// 가드레일 하나: 선로와 그 선로의 어느 쪽 레일, 기준이 되는 크로싱의 자리, 거기서 잰 두 끝.
type Guard<'a> = (Axis<'a>, f64, f64, [f64; 2]);
/// 뾰족한 크로싱의 맞은편 두 레일에 놓는 가드레일.
fn frog_guards<'a>(crossing: f64, s: f64, main: Axis<'a>, branch: Axis<'a>) -> [Guard<'a>; 2] {
    [(main, -s, crossing, [-3.2, 3.2]), (branch, s, crossing, [-3.2, 3.2])]
}
/// 두 선로가 엇갈리는 가운데의 무딘 크로싱에 놓는 가드레일. 상대의 레일이 바깥으로 나간 쪽에만 놓을 자리가 있다.
fn blunt_guards<'a>(middle: f64, sign: f64, r: Axis<'a>, t: Axis<'a>) -> [Guard<'a>; 4] {
    let reach = |way: f64| if way > 0. { [-0.2, 2.6] } else { [-2.6, 0.2] };
    [(r, -1., middle, reach(-sign)), (t, -1., middle, reach(sign)), (r, 1., middle, reach(sign)), (t, 1., middle, reach(-sign))]
}
/// 뾰족한 크로싱의 받침과, 맞은편 두 레일의 가드레일. `branch`는 `main`의 `s` 쪽에 있다.
fn frog(b: &Batch, crossing: f64, s: f64, main: Axis, branch: Axis, among: Option<&Scissors>) {
    let centre = main(crossing) + s * rail_centre(b.course.line.train.gauge);
    // One tie plate on each sleeper, not a single sheet across the ballast.
    for j in -3..=3 {
        b.box_(Mat::STEEL, crossing + j as f64 * 0.625, centre, -0.146, 0.56, 0.022, 0.176, 0x57463a);
    }
    for guard in frog_guards(crossing, s, main, branch) {
        check_rails(b, guard, among);
    }
}
/// 선로의 가운데에서 `side` 쪽 가드레일의 가운데까지. 크로싱에서 `u`를 간 자리이고, 2.38 m를 넘은 데는 안쪽으로 벌어진다.
fn guard_offset(side: f64, half: f64, u: f64) -> f64 {
    side * (half - 0.125 - 0.087 * js::max(0., u.abs() - 2.38))
}
/// 가드레일 하나를 놓는다. 가위 모양에서는 다른 레일에 닿지 않는 토막만 놓는다.
fn check_rails(b: &Batch, (route, side, crossing, reach): Guard, among: Option<&Scissors>) {
    let half = rail_centre(b.course.line.train.gauge);
    let parts = among.map_or_else(|| vec![reach], |s| s.clear(route, side, crossing, reach, half));
    for part in parts {
        check_rail(b, route, side, crossing, part);
    }
}
/// 선로 `route`의 `side` 쪽 레일 안쪽에 놓는 가드레일과 그 받침. 두 끝은 `crossing`에서 잰다.
fn check_rail(b: &Batch, route: Axis, side: f64, crossing: f64, [from, to]: [f64; 2]) {
    let half = rail_centre(b.course.line.train.gauge);
    // 신내의 건넘선은 두 본선의 사이가 땅에서 달라지는 데를 지나 레일을 땅의 궤간에 놓는다(way.rs). 가드레일도 거기에 맞춘다.
    let true_gauge = sinnae_crossover(&b.course, crossing);
    let shift = |d: f64| {
        let q = guard_offset(side, half, d - crossing);
        if true_gauge { super::askew::beside_on_ground(b, d, route(d), q) } else { route(d) + q }
    };
    b.sweep_with(
        Mat::GRIME,
        crossing + from,
        crossing + to,
        &[P(-0.055, -0.157), P(-0.031, -0.038), P(0.031, -0.038), P(0.055, -0.157)],
        0x694637,
        0.8,
        0.25,
        Sweep { shift: Some(&shift), banked: true, ..Sweep::default() },
    );
    b.sweep_with(
        Mat::STEEL,
        crossing + from,
        crossing + to,
        &[P(-0.032, -0.038), P(-0.032, -0.018), P(0.032, -0.018), P(0.032, -0.038)],
        0xa89987,
        1.,
        0.25,
        Sweep { shift: Some(&shift), banked: true, ..Sweep::default() },
    );
    for u in (-3..=3).map(|j| j as f64 * 0.625).filter(|u| *u >= from && *u <= to) {
        b.box_(Mat::STEEL, crossing + u, shift(crossing + u), -0.131, 0.247, 0.025, 0.189, 0x634c39);
    }
}
/// `near` 둘레에서 두 선로가 평면으로 엇갈리는 자리: 가운데, 그 앞과 뒤의 뾰족한 크로싱. 뒤에서 `t`는 `r`의 돌려주는 부호 쪽에 있다.
fn diamond_places(near: f64, r: Axis, t: Axis, gauge: f64) -> ([f64; 3], f64) {
    /// 두 뾰족한 크로싱이 이 안에 든다. 천안에서 가운데로부터 10~13 m다.
    const REACH: f64 = 16.;
    let apart = |d: f64| t(d) - r(d);
    let sign = js::sign(apart(near + REACH));
    let (mut a, mut z) = (near - REACH, near + REACH);
    for _ in 0..30 {
        let d = (a + z) / 2.;
        if apart(d) * sign < 0. { a = d } else { z = d }
    }
    let middle = (a + z) / 2.;
    let [before, after] = [-1., 1.].map(|way| switch_geometry(middle, middle + way * REACH, &apart, gauge).crossing);
    ([middle, before, after], sign)
}
/// 두 선로가 평면으로 엇갈리는 자리의 부품. 앞뒤의 뾰족한 크로싱은 분기기의 것이고, 가운데의 무딘 크로싱에는 상대의 레일이
/// 바깥으로 나간 쪽에만 같은 가드레일을 놓을 자리가 있다. 용산 북쪽의 교차와 같은 배치이고 길이는 추정이다.
pub(super) fn diamond(b: &Batch, near: f64, r: Axis, t: Axis, among: Option<&Scissors>) {
    let half = rail_centre(b.course.line.train.gauge);
    let ([middle, before, after], sign) = diamond_places(near, r, t, half * 2. - HEAD_WIDTH);
    frog(b, before, -sign, r, t, among);
    frog(b, after, sign, r, t, among);
    for guard in blunt_guards(middle, sign, r, t) {
        check_rails(b, guard, among);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::{Database, departure_of};

    /// OSM의 분기 자리: 망우선은 상봉 앞, 상봉 3번 승강장의 대피선은 경춘선 상행에서 상봉 앞 139.5 m의 마디에서
    /// 갈라지고(텅레일은 그보다 호의 절반만큼 앞이다), 서울역 계통은 능곡 앞에서 갈라진다. 대곡 서쪽의
    /// 서해선은 줄기가 제 안쪽 선로로 그려, 다른 노선의 분기기로 나오지 않는다.
    #[test]
    fn lines_part_at_their_turnouts() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for (key, places) in [("Kf", &[("상봉", -305.), ("상봉", -309.), ("상봉", -165.), ("상봉", -150.)][..]), ("Kc", &[("대곡", 2119.), ("대곡", 2147.)])] {
            let (plan, tracks) = departure_of(&db, key);
            let c = Course::new(&plan.line, 1., &tracks);
            let forks = line_forks(&c);
            for f in &forks {
                let s = c.nearest(f.start);
                println!("{key} {} {:+.0} m, {:.0} m {}", s.stop.name, f.start - s.d, f.end - f.start, if f.main == Road::Gap { "상행" } else { "하행" });
            }
            for (name, at) in places {
                let d = c.stations.iter().find(|s| s.stop.name == *name).unwrap().d + at;
                assert!(forks.iter().any(|f| (f.start - d).abs() < 12.), "{key} {name} {at}: {forks:?}");
            }
        }
    }

    /// 금천구청 남쪽에서 시흥연결선은 경부 본선의 두 선로에서 저마다 분기기로 갈라지고, 그 앞에서 완행의 선로로부터 온 건넘선도
    /// 분기기로 본선에 붙는다. 어느 노선, 어느 방향에서 봐도 같다. 광명셔틀 자신의 장면은 지도의 선로(mapped_roads.rs)로 놓아 여기에
    /// 나오지 않는다.
    #[test]
    fn the_siheung_link_leaves_the_mains_by_turnouts() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong = vec![];
        for c in ["K1S", "K1D"].into_iter().flat_map(|key| db.trunk(key)) {
            let name = format!("{} {:+}", c.line.code, c.dir);
            let station = c.stations.iter().find(|s| s.stop.name == "금천구청").unwrap().d;
            // 역에서 남쪽으로 잰 거리.
            let south = |d: f64| (d - station) * c.dir;
            let list: Vec<Turnout> = turnouts(&c).iter().filter(|t| (300. ..560.).contains(&south(t.start))).copied().collect();
            for t in &list {
                println!("{name} {:+.0} m에서 {:+.0} m까지 {:?}", south(t.start), south(t.end), t.main);
            }
            for main in [Road::Siding, Road::Far] {
                // 남쪽으로 벌어지는 연결선과 북쪽으로 벌어지는 건넘선.
                for (what, way) in [("연결선", 1.), ("건넘선", -1.)] {
                    let found: Vec<_> = list.iter().filter(|t| t.main == main && (south(t.end) - south(t.start)) * way > 0.).collect();
                    let laid = |t: &&Turnout| {
                        let s = switch_geometry(t.start, t.end, &|d| t.branch.at(&c, d) - t.main.at(&c, d), c.line.train.gauge);
                        let ours = matches!(t.branch, Road::Line(i) if super::super::other_lines::line_code(&c, i) == Some("K1G"));
                        // 텅레일이 움직이고, 크로싱이 두 끝 사이에 있다.
                        ours && t.moves && super::super::points::blades(&c, t).is_some() && (s.crossing - s.tip) * s.dir > 10. && (t.end - s.crossing) * s.dir > 0.
                    };
                    if found.len() != 1 || !found.iter().all(laid) {
                        wrong.push(format!("{name} {what} {main:?}: {found:?}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// 강매 남쪽에서 안쪽 두 선로가 옆 노선의 장면으로 넘어가는 자리에는 분기기가 없다.
    #[test]
    fn no_turnout_where_the_inner_roads_are_handed_over() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure_of(&db, "Kc");
        let c = Course::new(&plan.line, 1., &tracks);
        let over = c.stations.iter().find(|s| s.stop.name == "강매").unwrap().d + 187.;
        let inner = |t: &&Turnout| matches!(t.branch, Road::Siding | Road::Far);
        let near = |t: &&Turnout| js::min(t.start, t.end) < over + 4. && js::max(t.start, t.end) > over - 4.;
        let there: Vec<_> = turnouts(&c).iter().filter(inner).filter(near).collect();
        assert!(there.is_empty(), "{there:?}");
    }

    /// 두정과 천안, 병점의 건넘선은 갈라지는 끝마다 분기기가 하나씩 있고, 텅레일과 크로싱이 건넘선 안에 든다. 천안의 두 시저스는
    /// 가운데에서 마름모로 엇갈린다. 역의 분기기와 겹치지 않는다.
    #[test]
    fn the_crossovers_of_dujeong_and_cheonan_have_their_points() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1S");
        let st = c.stations.iter().find(|s| s.stop.code == "P169").unwrap().d;
        let (list, gauge) = (crossing_turnouts(&c), c.line.train.gauge);
        let mut bad = vec![];
        // 건넘선 아홉의 두 끝, 두정의 대피선에서 측선으로 나가는 갈래 둘, 천안에서 줄기의 선로끼리 갈라지는 다섯.
        if list.len() != 25 {
            bad.push(format!("분기기 {}곳", list.len()));
        }
        for t in list {
            let apart = |d: f64| t.branch.at(&c, d) - t.main.at(&c, d);
            let s = switch_geometry(t.start, t.end, &apart, gauge);
            let (toe, long) = (js::abs(apart(t.start)), js::abs(s.crossing - s.tip));
            println!("천안에서 {:+.1} m {t:?}: 텅레일에서 크로싱까지 {long:.1} m", t.start - st);
            // 셈으로는 25~45 m다.
            if !t.moves || toe > 0.03 || !(10. ..60.).contains(&long) || super::super::points::blades(&c, t).is_none() {
                bad.push(format!("{t:?}: 시작 {toe:.3} m, 크로싱까지 {long:.1} m"));
            }
            let twice = |u: &&Turnout| js::abs(u.start - t.start) < 20. && (u.main, u.branch) == (t.main, t.branch);
            if let Some(u) = turnouts(&c).iter().find(twice) {
                bad.push(format!("{t:?}: 역의 분기기 {u:?}와 겹침"));
            }
        }
        let places = crossing_diamonds(&c);
        if places.len() != 2 {
            bad.push(format!("마름모 {}곳", places.len()));
        }
        for (near, [i, j]) in places {
            let (r, t) = (|d: f64| crossed_at(&c, d, i), |d: f64| crossed_at(&c, d, j));
            let ([middle, before, after], sign) = diamond_places(near, &r, &t, gauge);
            println!("천안에서 {:+.1} m 마름모, 크로싱 {:+.1} m {:+.1} m", middle - st, before - st, after - st);
            let wide = 2. * rail_centre(gauge);
            let off = [(middle, 0.), (before, -sign * wide), (after, sign * wide)].map(|(d, x)| js::abs(t(d) - r(d) - x));
            // 두 선로가 정말로 만나고 궤간의 두 배로 벌어지는 자리인가. 적어 둔 자리는 지도의 마디에서 왔다.
            if off.iter().any(|x| *x > 0.01) || js::abs(middle - near) > 5. {
                bad.push(format!("마름모 {:+.0} m: {off:?}", middle - st));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// 가위 모양의 여섯 크로싱에 놓는 가드레일은 다른 레일을 가로지르지 않고 서로 겹치지도 않는다. 가위 모양이 아닌 곳의 가드레일은
    /// 자르지 않는다. 두 본선의 사이와 분기기의 번호는 지도의 가위 모양에 나오는 범위다.
    #[test]
    fn the_guard_rails_of_a_scissors_crossing_keep_apart() {
        /// 가드레일의 너비와 레일 머리의 너비.
        const WIDTH: f64 = 0.064;
        let half = rail_centre(1.435);
        let mut bad = vec![];
        for side in [-1., 1.] {
            for (gap, number) in [(4., 10.), (4.2, 9.), (4.3, 14.5), (4.3, 16.), (4.6, 12.), (4.9, 9.4), (5.2, 9.), (6.4, 9.)] {
                let (far, long) = (side * gap, gap * number);
                // 분기기의 곡선은 20 m에 걸쳐 휜다.
                let ramp = |d: f64| js::through(-10., 10., 1.).map(|u| (d + u).clamp(0., long)).sum::<f64>() / 21. / long * far;
                let (own, other): (Axis, Axis) = (&|_| 0., &|_| far);
                let (a, z): (Axis, Axis) = (&ramp, &|d| far - ramp(d));
                let ([middle, before, after], sign) = diamond_places(long / 2., a, z, half * 2. - HEAD_WIDTH);
                let scissors = Scissors { mains: [own, other], links: [a, z], middle };
                let mut guards: Vec<Guard> = vec![];
                for (start, main, branch) in [(-10., own, a), (long + 10., other, a), (long + 10., own, z), (-10., other, z)] {
                    let s = switch_geometry(start, long / 2., &|d| branch(d) - main(d), half * 2. - HEAD_WIDTH);
                    guards.extend(frog_guards(s.crossing, s.sign, main, branch));
                }
                guards.extend(frog_guards(before, -sign, a, z));
                guards.extend(frog_guards(after, sign, a, z));
                guards.extend(blunt_guards(middle, sign, a, z));
                let laid: Vec<(Guard, Vec<[f64; 2]>)> = guards.into_iter().map(|g| (g, scissors.clear(g.0, g.1, g.2, g.3, half))).collect();
                let name = format!("{side:+} {gap} m 1:{number}");
                // 두 본선의 가드레일은 바깥쪽 레일에 있어 다 놓인다.
                for (g, parts) in &laid[..8] {
                    let main = js::abs(g.0(long / 2.) - far / 2.) > 0.1;
                    if main && (parts.len() != 1 || js::abs(parts[0][0] + 3.2) > 1e-6 || js::abs(parts[0][1] - 3.2) > 1e-6) {
                        bad.push(format!("{name}: 본선의 가드레일 {parts:?}"));
                    }
                }
                if laid.iter().filter(|(_, parts)| !parts.is_empty()).count() < 12 {
                    bad.push(format!("{name}: 가드레일이 놓인 레일이 적다"));
                }
                for d in js::through(-10., long + 10., 0.05) {
                    let there = |(g, parts): &(Guard, Vec<[f64; 2]>)| parts.iter().any(|[u, v]| (*u..=*v).contains(&(d - g.2))).then(|| g.0(d) + guard_offset(g.1, half, d - g.2));
                    let here: Vec<f64> = laid.iter().filter_map(there).collect();
                    for (i, x) in here.iter().enumerate() {
                        let rails = [own, other, a, z].into_iter().flat_map(|r| [r(d) - half, r(d) + half]);
                        let rail = js::min_of(rails.map(|q| js::abs(q - x)));
                        let guard = here[..i].iter().map(|q| js::abs(q - x)).fold(f64::INFINITY, js::min);
                        if rail < (WIDTH + HEAD_WIDTH) / 2. || guard < WIDTH {
                            bad.push(format!("{name} {:+.2} m: 레일까지 {rail:.3} m, 다른 가드레일까지 {guard:.3} m", d - middle));
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
    }

    /// 병점 남쪽의 건넘선 셋은 서동탄의 장면에서도 신창 계통의 장면과 땅 위의 같은 자리에 분기기가 하나씩 있다. 텅레일은 가지가
    /// 아니라 경부선의 레일 높이에 놓이고, 같은 토막에 이 노선의 분기기는 없다. 신호가 읽는 `turnouts`에는 들지 않는다.
    #[test]
    fn the_crossovers_beside_the_seodongtan_branch_have_the_same_points() {
        use crate::material::Surfaces;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let ([map, _], [branch, _]) = (db.trunk("K1S"), db.trunk("K1D"));
        let stop = |c: &Course| c.stations.iter().find(|s| s.stop.code == "P157").unwrap().d;
        let (st, there) = (stop(&map), stop(&branch));
        // 텅레일 끝의 본선과, 크로싱의 두 선로.
        let places = |c: &Course, t: &Turnout| {
            let s = switch_geometry(t.start, t.end, &|d| t.branch.at(c, d) - t.main.at(c, d), c.line.train.gauge);
            [(s.tip, t.main), (s.crossing, t.main), (s.crossing, t.branch)].map(|(d, road)| {
                let p = c.place(d, road.at(c, d) * c.layout_sign(d), 0.);
                [p.x, p.z]
            })
        };
        let far = |p: [f64; 2], q: [f64; 2]| js::hypot(&[p[0] - q[0], p[1] - q[1]]);
        let here: Vec<[[f64; 2]; 3]> = crossing_turnouts(&map).iter().filter(|t| (380. ..620.).contains(&(t.start - st))).map(|t| places(&map, t)).collect();
        let list = crossing_turnouts(&branch);
        assert_eq!((here.len(), list.len()), (6, 6), "{list:?}");
        let mut bad = vec![];
        for p in &here {
            let away = list.iter().map(|t| {
                let q = places(&branch, t);
                [far(p[0], q[0]), js::max(far(p[1], q[1]), far(p[2], q[2]))]
            });
            let best = away.min_by(|a, b| a[1].total_cmp(&b[1])).unwrap();
            println!("텅레일 끝 {:.2} m, 크로싱 {:.2} m 차이", best[0], best[1]);
            // 옮긴 선로는 4 m마다의 점이라, 1 cm로 재는 텅레일 끝은 셈으로 0.8 m까지 움직인다.
            if best[0] > 1.5 || best[1] > 0.5 {
                bad.push(format!("{p:?}: {best:.2?}"));
            }
        }
        for t in list {
            if !t.moves || super::super::points::blades(&branch, t).is_none() {
                bad.push(format!("{t:?}: 텅레일이 없음"));
            }
        }
        let (from, to) = (there + 370., there + 620.);
        for t in turnouts(&branch) {
            let near = js::max(t.start, t.end) > from && js::min(t.start, t.end) < to;
            if near || [t.main, t.branch].iter().any(|r| matches!(r, Road::Crossed(_))) {
                bad.push(format!("{t:?}: 신호가 읽는 목록에 있음"));
            }
        }
        let kit = Surfaces::open();
        let b = Batch::new(&branch, &kit, "Track");
        switches(&b, from, to);
        let model = b.finish();
        // 전철기의 모형은 보이는 거리가 따로 있다.
        let heads = model.draws.iter().filter(|d| d.material == Mat::CHROME && d.range.is_none()).flat_map(|d| &d.instances);
        let heads: Vec<[f64; 3]> = heads.map(|i| i.columns[3].map(f64::from)).collect();
        for t in list {
            let tip = places(&branch, t)[0];
            if !heads.iter().any(|h| far([h[0], h[2]], tip) < 2.) {
                bad.push(format!("{t:?}: 그린 텅레일이 없음"));
            }
        }
        for [x, y, z] in &heads {
            let d = super::super::other_lines::settle(&map, st + 480., *x, *z);
            let up = y - map.frame(d).y;
            // 머리의 가운데는 레일의 윗면에서 7 mm 밑이다.
            if js::abs(up + 0.007) > 0.03 {
                bad.push(format!("병점에서 {:+.1} m의 텅레일: 경부선의 레일에서 {up:+.3} m", d - st));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// 완행의 두 선로에서 지상자는 건넘선의 분기기와 마름모 교차에 걸리지 않는다. 지상자의 계획은 그 분기기를 모르므로, 신호기의
    /// 자리가 바뀌면 여기서 걸린다.
    #[test]
    fn no_beacon_lies_in_the_crossovers_of_line_one() {
        use crate::scene::wayside_plan::{WaysidePlan, WaysideSite};
        // 가드레일은 크로싱의 3.2 m 앞뒤까지이고, 지상자의 길이는 반이 0.32 m다.
        const PAST: f64 = 3.2 + 0.32;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [map, up] = db.trunk("K1S");
        let gauge = map.line.train.gauge;
        let mut spans: Vec<(Road, [f64; 2])> = vec![];
        for t in crossing_turnouts(&map) {
            let s = switch_geometry(t.start, t.end, &|d| t.branch.at(&map, d) - t.main.at(&map, d), 2. * rail_centre(gauge) - HEAD_WIDTH);
            let end = s.crossing + s.dir * PAST;
            spans.extend([t.main, t.branch].map(|road| (road, [js::min(t.start, end), js::max(t.start, end)])));
        }
        for (near, [i, j]) in crossing_diamonds(&map) {
            let ([_, before, after], _) = diamond_places(near, &|d| crossed_at(&map, d, i), &|d| crossed_at(&map, d, j), gauge);
            // 두 마름모 가운데 완행의 선로에 있는 것은 상행의 하나다.
            let road = if i == 3 || j == 3 { Road::Gap } else { Road::Siding };
            spans.push((road, [before - PAST, after + PAST]));
        }
        let (mut bad, mut least) = (vec![], f64::INFINITY);
        for c in [&map, &up] {
            let lane = c.track.lane.as_ref();
            for site in &WaysidePlan::of(c).sites {
                let WaysideSite::Beacon(beacon) = site else { continue };
                let d = lane.map_or(beacon.d, |lane| lane.reference(beacon.d));
                let road = if beacon.reverse == lane.is_some() { Road::Own } else { Road::Gap };
                for (_, [a, z]) in spans.iter().filter(|(on, _)| *on == road) {
                    let away = js::max(a - d, d - z);
                    least = js::min(least, away);
                    if away < 0. {
                        bad.push(format!("{} {:+.1} m {road:?}", map.nearest(d).stop.name, d - map.nearest(d).d));
                    }
                }
            }
        }
        println!("가장 가까운 지상자까지 {least:.1} m");
        assert!(least.is_finite() && bad.is_empty(), "{bad:#?}");
    }

    /// 1호선의 어느 분기기도 두 선로가 이미 떨어진 자리에서 시작하지 않는다. 다른 노선의 것은 적기만 한다. 두정의 남쪽에서는
    /// 하행 쪽 대피선만 완행에 붙고, 두 방향의 열차가 그 분기기를 같은 자리로 안다.
    #[test]
    fn turnouts_start_where_the_roads_touch() {
        use crate::seoul::network::{departure, seoul_network};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut bad = vec![];
        for line in &seoul_network(&db) {
            for dir in [1., -1.] {
                let (plan, tracks) = departure(&db, &line.code, if dir > 0. { 0 } else { line.stops.len() - 1 }, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                for t in turnouts(&c).iter().chain(crossing_turnouts(&c)) {
                    let apart = (t.branch.at(&c, t.start) - t.main.at(&c, t.start)).abs();
                    if apart > PARTED {
                        let st = c.nearest(t.start);
                        let what = format!("{} {dir:+} {} {:+.0} m {apart:.2} m {t:?}", line.code, st.stop.name, (t.start - st.d) * dir);
                        println!("{what}");
                        if line.code.starts_with("K1") {
                            bad.push(what);
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
        let trunk = db.trunk("K1S");
        for (c, pair) in trunk.iter().zip([(Road::Own, Road::Siding), (Road::Gap, Road::Far)]) {
            let st = c.stations.iter().find(|s| s.stop.code == "P168").unwrap();
            let south: Vec<_> = turnouts(c).iter().filter(|t| (100. ..500.).contains(&((t.start - st.d) * c.dir))).collect();
            assert!(south.len() == 1 && (south[0].main, south[0].branch) == pair, "{:+} {south:?}", c.dir);
            // 지도의 마디는 역에서 +265.8 m다.
            assert!(((south[0].start - st.d) * c.dir - 265.8).abs() < 5., "{:+} {south:?}", c.dir);
        }
    }

    /// 역의 분기기와 다른 노선의 분기기가 한자리에 두 번 놓이지 않는다.
    #[test]
    fn no_turnout_is_laid_twice() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut twice = vec![];
        for key in ["K1", "K1S", "K4", "Kd", "K9", "K9X", "Ke", "Kc", "KcS", "KcD", "KcN", "Kf", "KfG", "Ki"] {
            let (plan, tracks) = departure_of(&db, key);
            let c = Course::new(&plan.line, 1., &tracks);
            let list = turnouts(&c);
            println!("{key} {}곳", list.len());
            let spans = [false, true].map(|opposite| turnout_spans(&c, opposite));
            assert!(spans.iter().flatten().all(|[a, z]| z - a > 2. && z - a < 130.), "{key} {spans:?}");
            for (i, t) in list.iter().enumerate() {
                for u in &list[i + 1..] {
                    let way = js::sign(t.end - t.start);
                    if (t.start - u.start).abs() >= 3. || way != js::sign(u.end - u.start) {
                        continue;
                    }
                    let d = if way > 0. { js::min(t.end, u.end) } else { js::max(t.end, u.end) };
                    let ways = |t: &Turnout| [t.main, t.branch].map(|r| r.at(&c, d));
                    let ([a, b], [p, q]) = (ways(t), ways(u));
                    let near = |x: f64, y: f64| (x - y).abs() < 0.3;
                    if near(a, p) && near(b, q) || near(a, q) && near(b, p) {
                        let s = c.nearest(t.start);
                        twice.push(format!("{key} {} {:+.0} m {t:?} {u:?}", s.stop.name, t.start - s.d));
                    }
                }
            }
        }
        assert!(twice.is_empty(), "{twice:#?}");
    }
}

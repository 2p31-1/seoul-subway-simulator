//! 여러 계통이 함께 쓰는 줄기.
//!
//! 한 계통의 기준 선형(seoul/lanes.rs)이 다른 계통의 기준 선형 위를 지나는 구간을
//! 적으면, 그 구간의 평면, 높이, 승강장 끝, 옆 선로의 거리를 줄기의 `Course`에서
//! 가져온다. 거리는 줄기의 거리에 상수를 더한 값이므로 `역 + 몇 m`도 같은 자리다.
//! 반대 방향의 열차는 기준 선형의 차선이라 따로 적지 않는다. docs/rail-map.md 참고.
use super::map;
use super::network::{Database, Label, Legs, XY};
use super::rail_map::mapped_roads;
use crate::course::{Course, MARGIN, Platform, Track};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::scene::turnout::{far_turnout_end, lone_road, turnout_end};
use crate::scene::way::{gap_at, far_siding_at, siding_at};
use std::sync::Arc;

/// 줄기의 `Course`와 거리에서 [하행, 상행] 열차가 달리는 선로를 배치 좌표의 좌우 거리로
/// 돌려준다. 하행이 0인 곳은 줄기의 선로 그대로다.
pub type Roads = fn(&Course, f64) -> [f64; 2];
/// 그 두 선로의 레일 높이. None이면 줄기의 높이다.
pub type Levels = fn(&Course, f64) -> Option<[f64; 2]>;
/// 줄기의 선로.
pub fn main_road(c: &Course, d: f64) -> [f64; 2] {
    [0., gap_at(c, d)]
}
/// 줄기의 대피선. 좌우 대칭인 네 선로에서 나머지 둘이다.
pub fn siding(c: &Course, d: f64) -> [f64; 2] {
    [siding_at(c, d), far_siding_at(c, d)]
}
/// 줄기를 함께 쓰는 구간. `Shared::new(..)`에 필요한 것만 이어 적는다.
#[derive(Clone, Copy, Debug)]
pub struct Shared {
    pub key: &'static str,
    pub on: &'static str,
    /// `key`의 하행 순서로 첫 역과 끝 역의 이름. 한 역이면 같은 이름이다.
    pub from: &'static str,
    pub to: &'static str,
    pub roads: Roads,
    pub levels: Levels,
    /// 이 종별의 열차만. 각역 열차는 `"일반"`이다. 비우면 모두.
    pub kinds: &'static [&'static str],
    /// 첫 역과 끝 역의 중심에서 바깥으로 몇 m까지 줄기를 따르는가. 실제 분기기까지 적는다.
    /// 음수면 역은 두고 사이의 선로만 함께 쓴다.
    pub reach: [f64; 2],
    /// 정차 위치가 줄기의 역 가운데와 다르다. 거리를 역이 아니라 가까운 점에서 맞춘다.
    pub own_stops: bool,
    /// 줄기를 떠난 뒤 자기 선형으로 옮겨 가는 길이. 두 점열이 거기서 같으면 짧아도 된다.
    pub taper: [f64; 2],
    /// 줄기 옆을 달리면서 자기 대피선이 따로 있는 역의 이름.
    pub loops: &'static [&'static str],
}
impl Shared {
    pub const fn new(key: &'static str, on: &'static str, from: &'static str, to: &'static str) -> Self {
        Self { key, on, from, to, roads: main_road, levels: |_, _| None, kinds: &[], reach: [160.; 2], own_stops: false, taper: [TAPER; 2], loops: &[] }
    }
    pub const fn beside(self, roads: Roads) -> Self {
        Self { roads, ..self }
    }
    pub const fn levels(self, levels: Levels) -> Self {
        Self { levels, ..self }
    }
    pub const fn only(self, kinds: &'static [&'static str]) -> Self {
        Self { kinds, ..self }
    }
    pub const fn loops(self, loops: &'static [&'static str]) -> Self {
        Self { loops, ..self }
    }
    pub const fn own_stops(self) -> Self {
        Self { own_stops: true, ..self }
    }
    pub const fn taper(self, taper: f64) -> Self {
        Self { taper: [taper; 2], ..self }
    }
    /// 처음과 끝에서 옮겨 가는 길이가 다를 때. 분기기마다 번수가 다르다.
    pub const fn tapers(self, taper: [f64; 2]) -> Self {
        Self { taper, ..self }
    }
    /// 역은 따로 있고 사이의 선로만 함께 쓰는가.
    pub fn between(&self) -> bool {
        self.own_stops || self.reach.iter().any(|r| *r < 0.)
    }
    pub const fn reach(self, before: f64, after: f64) -> Self {
        Self { reach: [before, after], ..self }
    }
}
/// 줄기를 떠난 뒤 자기 선형으로 옮겨 가는 길이. 추정.
pub const TAPER: f64 = 200.;

/// 기준 선형의 한 구간이 지나는 줄기.
#[derive(Clone)]
pub struct On {
    /// 이 선형과 같은 쪽으로 달리는 줄기의 `Course`.
    pub course: Arc<Course>,
    row: &'static Shared,
    /// 줄기를 따르는 거리.
    from: f64,
    to: f64,
    /// 줄기의 거리에서 이 선형의 거리를 뺀 값.
    shift: f64,
    /// 급행을 먼저 보내려고 대피선에 서는 역. 줄기의 역 번호다.
    waits: Vec<usize>,
    one_stop: bool,
}
impl std::fmt::Debug for On {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "On({} {:.0}..{:.0} {:+.1})", self.course.line.code, self.from, self.to, self.shift)
    }
}
/// 같은 계통의 다른 운행이 달리는 선로를 그대로 따른다(seoul/eungam.rs).
static WHOLE: Shared = Shared::new("", "", "", "");
impl On {
    pub fn whole(course: Arc<Course>, from: f64, to: f64, shift: f64) -> Self {
        Self { course, row: &WHOLE, from, to, shift, waits: vec![], one_stop: false }
    }
    /// 한 역의 선로만 옮긴 것인가. 그 열차는 다른 곳에서는 줄기의 열차와 다를 것이 없다.
    pub fn one_stop(&self) -> bool {
        self.one_stop
    }
    /// 줄기를 따르는 첫 거리.
    pub fn start(&self) -> f64 {
        self.from
    }
    /// 줄기를 따르는 마지막 거리.
    pub fn end(&self) -> f64 {
        self.to
    }
    /// 줄기에서 같은 자리의 거리.
    pub fn at(&self, d: f64) -> f64 {
        d + self.shift
    }
    /// 표에서 `kind`로 다니는 열차의 줄이면, 줄기를 온전히 따르기 시작하는 거리.
    pub fn start_of(&self, kind: &str) -> Option<f64> {
        self.row.kinds.contains(&kind).then_some(self.from)
    }
    /// 줄기를 얼마나 따르는가. 1이면 줄기 그대로, 0이면 자기 선형이다.
    pub fn weight(&self, d: f64) -> f64 {
        let at = self.at(d);
        if at < -MARGIN || at > self.course.length + MARGIN {
            return 0.;
        }
        let [first, last] = self.row.taper;
        js::min(1. - smoothstep(0., first, self.from - d), 1. - smoothstep(0., last, d - self.to))
    }
    /// `c`의 `a`부터 `z`까지가 비키는 완행이 대피선으로 드나드는 끝에 걸치는가. 그 밖에서는 두 선형이 같으므로 이 토막도
    /// 줄기에서 짓는다. 완행의 선형에서 지으면 대피선이 벌어지기 시작한 데서 안쪽 본선이 빠지고, 토막이 바뀌는 자리에서
    /// 레일이 끊긴다.
    fn enters_refuge(&self, c: &Course, a: f64, z: f64) -> bool {
        let refuge = self.one_stop && self.course.line.code == c.line.code && map::l1::on_mapped_refuge(self.row);
        refuge && z > self.from && a < self.to
    }
    /// `a`부터 `z`까지 줄기의 선로를 그대로 달리는가.
    fn keeps_main(&self, a: f64, z: f64) -> bool {
        js::through(a, z, 10.).into_iter().chain([z]).all(|d| self.roads(d)[0] == 0.)
    }
    /// 달리는 선로와 반대 선로. 줄기의 배치 좌표.
    fn roads(&self, d: f64) -> [f64; 2] {
        self.roads_at(self.at(d))
    }
    /// 거리는 줄기의 것이다. 대피하는 역에서는 반대 선로도 대피선이다. 역 모형을 좌우 대칭인
    /// 네 선로로 보는 것이고, 마주 오는 열차는 scene/traffic.rs가 본선에 둔다.
    fn roads_at(&self, at: f64) -> [f64; 2] {
        let waits = !self.waits.is_empty() && self.waits.contains(&self.course.nearest(at).index);
        if waits { siding(&self.course, at) } else { (self.row.roads)(&self.course, at) }
    }
    fn levels(&self, d: f64) -> Option<[f64; 2]> {
        (self.row.levels)(&self.course, self.at(d))
    }
    /// 줄기의 역 `there`에서 [하행, 상행]이 그 역에 서는 열차와 같은 선로로 들어가는가. 자기 대피선이나
    /// 자기 승강장이 있는 역에서는 아니다.
    pub fn joins(&self, there: &Platform) -> [bool; 2] {
        let own = self.row.between() || self.one_stop || self.row.loops.contains(&&*there.stop.name);
        let [down, up] = self.roads_at(there.d);
        let same = |x: f64, road: f64| !own && js::abs(x - road) < 0.05;
        [same(down, 0.), same(up, gap_at(&self.course, there.d))]
    }
    /// 두 방향이 줄기의 한 선로로 드나드는 역인가.
    pub fn single(&self, there: &Platform) -> bool {
        let [down, up] = self.roads_at(there.d);
        js::abs(down - up) < 0.05
    }
    /// 줄기의 배치 좌표를 `c`의 것으로 바꾸는 부호.
    pub fn turn(&self, c: &Course, d: f64) -> f64 {
        self.course.layout_sign(self.at(d)) * c.layout_sign(d)
    }
    /// 평면 위치와 레일 높이, 그리고 그 자리의 `warp`.
    pub fn laid(&self, d: f64) -> ([f64; 3], crate::warp::Warp) {
        let at = self.at(d);
        let p = self.course.place(at, self.roads(d)[0] * self.course.layout_sign(at), 0.);
        ([p.x, p.z, self.levels(d).map_or(p.y, |y| y[0])], p.warp)
    }
    /// 줄기가 배치를 옮기는 것을 이 선형의 선로에서 본 것.
    pub fn warp(&self, d: f64) -> crate::warp::Warp {
        let at = self.at(d);
        self.course.frame(at).warp.aside(self.roads(d)[0] * self.course.layout_sign(at))
    }
    /// 옆 선로를 달리는 `c`의 수직선이 줄기의 다른 선로와 만나는 자리까지, `c`의 배치 좌표.
    /// 두 선로가 벌어지는 곳에서는 수직선의 방향이 줄기와 달라 좌우 거리의 차와 같지 않다.
    fn across(&self, c: &Course, d: f64, road: impl Fn(f64) -> f64) -> f64 {
        let p = c.frame(d);
        let mut at = self.at(d);
        // 두 선로가 비스듬히 갈라지는 곳에서는 네 번으로 모자란다.
        for _ in 0..16 {
            let x = road(at) * self.course.layout_sign(at);
            let q = self.course.place(at, x, 0.);
            let run = (q.x - p.x) * p.dx + (q.z - p.z) * p.dz;
            at -= run;
            if js::abs(run) < 1e-4 {
                break;
            }
        }
        let x = road(at) * self.course.layout_sign(at);
        let q = self.course.place(at, x, 0.);
        p.flat((q.z - p.z) * p.dx - (q.x - p.x) * p.dz) * c.layout_sign(d)
    }
    /// 자기 대피선이 따로 있는 역에서는 분기기까지 그 대피선이고, 지나면 줄기의 선로다.
    fn looped(&self, c: &Course, d: f64, trunk: f64, own: impl Fn() -> f64) -> f64 {
        let s = c.nearest(d);
        if !self.row.loops.contains(&&*s.stop.name) {
            return trunk;
        }
        let side = if d < s.d { -1. } else { 1. };
        let end = js::max(side * (turnout_end(c, s, side) - s.d), side * (far_turnout_end(c, s, side) - s.d));
        mix(own(), trunk, smoothstep(end, end + 100., js::abs(d - s.d)))
    }
    /// 거리가 레일을 따라 잰 길이인가. 줄기의 옆 선로나 차선에서는 아니다.
    pub fn measured(&self) -> bool {
        self.waits.is_empty() && std::ptr::fn_addr_eq(self.row.roads, main_road as Roads) && !self.course.has_run()
    }
}
/// 이 자리에서 가장 많이 따르는 줄기와 그 몫. 상행은 기준 선형이 대신 답한다.
fn on(c: &Course, d: f64) -> Option<(&On, f64)> {
    on_trunk(&c.track.trunks, d)
}
pub fn on_trunk(trunks: &[On], d: f64) -> Option<(&On, f64)> {
    let all = trunks.iter().map(|on| (on, on.weight(d)));
    all.filter(|(_, w)| *w > 0.).max_by(|a, b| a.1.total_cmp(&b.1))
}
/// 줄기 위에 있는 자리를 줄기에서 본 것: 줄기, 거기서의 거리, 달리는 선로의 좌우 거리.
pub fn beside_view(c: &Course, d: f64) -> Option<(&Arc<Course>, f64, f64)> {
    let (on, _) = on(c, d).filter(|(_, w)| *w == 1.)?;
    Some((&on.course, on.at(d), on.roads(d)[0]))
}
/// 줄기를 조금이라도 따르는 자리인가.
pub fn shares(c: &Course, d: f64) -> bool {
    on(c, d).is_some()
}
/// 줄기와 거기서의 거리, 이 계통의 하행과 상행이 달리는 선로.
pub fn trunk_roads(c: &Course, d: f64) -> Option<(&Arc<Course>, f64, [f64; 2])> {
    let (on, _) = on(c, d).filter(|(_, w)| *w == 1.)?;
    Some((&on.course, on.at(d), on.roads(d)))
}
/// `trunk_roads`에서 줄기가 `code`인 곳만. 다른 줄기의 선로는 재지 않는다.
pub fn roads_over<'a>(c: &'a Course, d: f64, code: &str) -> Option<(&'a Arc<Course>, f64, [f64; 2])> {
    let (on, _) = on(c, d).filter(|(on, w)| *w == 1. && on.course.line.code == *code)?;
    Some((&on.course, on.at(d), on.roads(d)))
}
/// `own`은 줄기가 없을 때의 값이다.
pub fn trunk_gap(c: &Course, d: f64, own: impl Fn() -> f64) -> f64 {
    let Some((on, w)) = on(c, d) else { return own() };
    let [down, up] = on.roads(d);
    // 두 방향이 한 선로로 달리면 줄기에서 멀어지는 동안에도 사이가 없다.
    let gap = if down == up { 0. } else if down == 0. { up * on.turn(c, d) } else { on.across(c, d, |at| on.roads_at(at)[1]) };
    if w == 1. {
        return gap;
    }
    if std::ptr::fn_addr_eq(on.row.roads, map::l1::south as Roads) && let Some(gap) = map::l1::past_the_yard(c, d, gap) {
        return gap;
    }
    // 수인분당선의 하행은 청량리를 나와 경의중앙선 하행을 건너 상행으로 옮겨 간다. 상행은 그 건너는
    // 자리에서 단선이 될 때까지 경의중앙선의 하행을 그대로 달리므로, 옮겨 가는 하행에서 그 선로까지 잰다.
    if c.line.shared && c.line.code == "Kd" && c.nearest(d).stop.name == "청량리" {
        return js::max(0., on.across(c, d, |at| on.roads_at(at)[1]));
    }
    // 경춘선의 상행은 하행이 떠난 뒤에도 경의중앙선의 상행 위라, `fit_gap`이 그 선로까지 잰다(map/east.rs).
    if c.line.shared && c.line.code == "Kf" && on.row.on == "Kc" {
        return own();
    }
    mix(own(), gap, w)
}
/// 하행이 줄기 `on`을 떠난 뒤에도 상행이 남아 있는 곳에서, 줄기의 상행까지. `c`의 배치 좌표.
pub fn trunk_up(c: &Course, d: f64, on: &str) -> Option<f64> {
    let on = c.track.trunks.iter().find(|t| t.row.on == on)?;
    Some(on.across(c, d, |at| gap_at(&on.course, at)))
}
/// 줄기를 함께 쓰면서 자기 대피선이 따로 있는 역인가.
pub fn keeps_loop(c: &Course, name: &str) -> bool {
    c.track.trunks.iter().any(|on| on.row.loops.contains(&name))
}
/// 가까운 역의 두 대피선이 모두 분기기로 끝난 뒤인가.
fn past_toes(c: &Course, d: f64) -> bool {
    let s = c.nearest(d);
    let side = if d < s.d { -1. } else { 1. };
    s.siding.is_some() && [turnout_end, far_turnout_end].iter().all(|end| side * (d - end(c, s, side)) > 0.)
}
/// 옆 선로를 달리는 열차에게는 줄기의 선로가 대피선 자리에 있다.
pub fn trunk_siding(c: &Course, d: f64, own: impl Fn() -> f64) -> f64 {
    let Some((on, w)) = on(c, d) else { return own() };
    // 줄기를 떠나며 바로 제 굴에 드는 선로 옆에는 줄기의 선로가 없다.
    if w < 1. && crate::seoul::map::own_bores(c, d) {
        return own();
    }
    // 서울역에서 오는 급행이 줄기에 닿기 전에는 1호선의 두 선로가 옆 노선의 선로로 따로 놓인다.
    if w < 1. && d < on.from && crate::seoul::map::l1::from_seoul(c) {
        return own();
    }
    let [x, up] = on.roads(d);
    let (trunk, at) = (&on.course, on.at(d));
    // 줄기를 떠나 자기 분기기까지 지나면, 줄기의 본선은 이 노선의 대피선이 아니라 옆 노선의 선로다.
    if x != 0. && w < 1. && on.row.loops.is_empty() && crate::seoul::map::uneven(&c.line) && past_toes(c, d) {
        return own();
    }
    let siding = if x != 0. {
        on.looped(c, d, on.across(c, d, |_| 0.), &own)
    } else if on.row.between() || lone_road(trunk.nearest(at)) != Some(2) || js::abs(up - gap_at(trunk, at)) < 1e-6 {
        siding_at(trunk, at) * on.turn(c, d)
    } else {
        // 돌아오는 열차가 줄기의 셋째 선로에 서면, 이 열차에게는 줄기의 상행 선로가 셋째다.
        (up - gap_at(trunk, at)) * on.turn(c, d)
    };
    // 몇 미터 만에 줄기를 떠나는 곳은 지도의 선로가 바로 이어받는 이음매다. 거기서 대피선을 옮기면 옆으로 미끄러진다.
    const JOINT: f64 = 10.;
    let short = on.row.taper[usize::from(d > on.to)] < JOINT;
    if w == 1. || short && w >= 0.5 {
        siding
    } else if short {
        own()
    } else {
        mix(own(), siding, w)
    }
}
/// 옆 선로를 달리는 열차에서 줄기의 반대 선로까지. 줄기의 선로를 달리면 None.
/// `own`은 줄기가 없을 때 반대 방향의 대피선이고, 자기 대피선이 있는 역에서 쓴다.
pub fn trunk_far(c: &Course, d: f64, own: impl Fn() -> f64) -> Option<f64> {
    // 하행은 줄기의 선로 그대로이고 상행만 옆 선로를 달리는 역(망우)도 있다.
    let aside = |on: &On| {
        let [down, up] = on.roads(d);
        // 수원에서는 하행이 2번, 상행이 완행의 9번이 아닌 8번에 선다.
        let own = on.one_stop || on.row.on == on.row.key && crate::seoul::map::uneven(&c.line) || crate::seoul::map::l1::joined_at_suwon(&on.course, on.at(d), true);
        down != 0. || own && js::abs(up - gap_at(&on.course, on.at(d))) > 1e-6
    };
    let (on, _) = on(c, d).filter(|(on, w)| *w == 1. && aside(on))?;
    let trunk = on.across(c, d, |at| gap_at(&on.course, at));
    Some(on.looped(c, d, trunk, own))
}
pub fn trunk_rise(c: &Course, d: f64, own: f64) -> f64 {
    let Some((on, w)) = on(c, d) else { return own };
    let rise = match on.levels(d) {
        Some([down, up]) => up - down,
        None if on.roads(d)[0] == 0. => on.course.beside(on.at(d)),
        None => 0.,
    };
    mix(own, rise, w)
}
/// 이 역에서 상행만 줄기의 상행이 아닌 선로로 비켜 서는 열차인가. 그 옆 선로는 하행 쪽 셋째 선로가 아니라 줄기의 상행이다.
pub fn up_aside(c: &Course, d: f64) -> bool {
    on(c, d).filter(|(on, w)| *w == 1. && on.one_stop).is_some_and(|(on, _)| {
        let [down, up] = on.roads(d);
        down == 0. && js::abs(up - gap_at(&on.course, on.at(d))) > 1e-6
    })
}
/// 줄기에서 정한 승강장 끝선.
pub fn trunk_edge(trunks: &[On], d: f64) -> Option<f64> {
    let (on, _) = on_trunk(trunks, d).filter(|(on, w)| *w == 1. && !on.row.between())?;
    on.course.stations.iter().find(|s| js::abs(s.d - on.at(d)) < 0.5).map(|s| s.edge)
}
/// 선로와 연선을 지을 `Course`. 거리 `d`는 거기서 `sign * d + shift`다. 상행은 기준
/// 선형에서, 줄기를 함께 쓰는 구간은 줄기에서 짓는다. `common`은 두 선로가 한 구조물에
/// 있는 구간인가를 묻는다.
#[derive(Clone)]
pub struct Home {
    pub course: Arc<Course>,
    sign: f64,
    shift: f64,
}
impl std::fmt::Debug for Home {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Home({} {:+.0} {:+.1})", self.course.line.code, self.sign, self.shift)
    }
}
impl Home {
    pub fn own(c: &Arc<Course>) -> Self {
        Self { course: c.clone(), sign: 1., shift: 0. }
    }
    /// 이 선형의 거리 `d`에 해당하는 `course`의 거리.
    pub fn reference(&self, d: f64) -> f64 {
        self.sign * d + self.shift
    }
    /// `course`가 반대로 달리는 쪽이라 좌우와 앞뒤가 바뀌어 보이는가.
    pub fn mirrored(&self) -> bool {
        self.sign < 0.
    }
    /// 반대 방향의 선형으로. 차선이면 기준 선형, 기준 선형이면 차선이다.
    pub fn turned(&self) -> Option<Self> {
        let c = &self.course;
        let other = c.track.lane.as_ref().map(|lane| &lane.course).or(c.track.facing.as_ref().map(|f| &f.0))?;
        Some(Self { course: other.clone(), sign: -self.sign, shift: c.length - self.shift })
    }
    /// 나란히 선 다른 노선의 선형으로. 지금 선형의 거리 `at`이 거기서는 `there`이고, `sign`은 두
    /// 노선이 같은 쪽으로 달리는가다. 그 둘레에서만 맞는다.
    pub fn across(&self, course: Arc<Course>, sign: f64, at: f64, there: f64) -> Self {
        Self { course, sign: sign * self.sign, shift: sign * (self.shift - at) + there }
    }
    /// 이 자리에서 따르는 줄기와, 거기서 본 열차의 선로의 좌우 거리. 0이면 줄기의 선로
    /// 그대로다. `at`은 `course`의 거리다.
    pub fn on_trunk(&self, at: f64) -> Option<(Self, f64)> {
        let (on, _) = on(&self.course, at).filter(|(on, w)| *w == 1. && !on.row.between())?;
        let home = Self { course: on.course.clone(), sign: self.sign, shift: self.shift + on.shift };
        Some((home, on.roads(at)[0]))
    }
    /// `course`에서 본 열차의 선로까지, 레일의 오른쪽으로 잰 거리. `d`는 열차의 거리다.
    pub fn road(&self, train: &Course, d: f64) -> f64 {
        let (p, q) = (self.course.frame(self.reference(d)), train.frame(d));
        p.flat((q.z - p.z) * p.dx - (q.x - p.x) * p.dz)
    }
    /// `course`의 선로에서 오른쪽으로 `x`인 자리를 열차의 선로에서 잰다.
    pub fn beside(&self, train: &Course, d: f64, x: f64) -> f64 {
        let road = self.road(train, d);
        if self.mirrored() { road - x } else { x - road }
    }
    pub fn of(c: &Arc<Course>, a: f64, z: f64, common: impl Fn(&Course, f64, f64) -> bool) -> Self {
        let mut home = Self::own(c);
        loop {
            let [from, to] = home.span(a, z);
            let c = home.course.clone();
            if let Some(next) = home.turned().filter(|_| c.track.lane.is_some()) {
                if !common(&c, from, to) {
                    return home;
                }
                home = next;
                continue;
            }
            let Some(on) = held_by(&c, from, to) else { return home };
            if !on.keeps_main(from, to) && !common(&c, from, to) {
                return home;
            }
            home = Self { course: on.course.clone(), sign: home.sign, shift: home.shift + on.shift };
        }
    }
    /// 이 선형의 구간을 `course`의 거리로. 작은 값이 먼저다.
    pub fn span(&self, a: f64, z: f64) -> [f64; 2] {
        let [a, z] = [a, z].map(|d| self.sign * d + self.shift);
        if a <= z { [a, z] } else { [z, a] }
    }
    /// `span`의 반대.
    pub fn back(&self, a: f64, z: f64) -> [f64; 2] {
        let [a, z] = [a, z].map(|d| (d - self.shift) * self.sign);
        if a <= z { [a, z] } else { [z, a] }
    }
}

/// `a`부터 `z`까지의 토막을 통째로 줄기에서 지을 수 있으면 그 줄기.
fn held_by(c: &Course, a: f64, z: f64) -> Option<&On> {
    c.track.trunks.iter().find(|on| on.weight(a) == 1. && on.weight(z) == 1. || on.enters_refuge(c, a, z))
}
/// 기준 선형 `c`가 이 토막의 선로와 전주를 줄기에 맡기지 않고 스스로 놓는가. `Home::of`가 `c`에서 멈추는 조건이다.
pub fn lays_itself(c: &Course, a: f64, z: f64, common: impl Fn(&Course, f64, f64) -> bool) -> bool {
    held_by(c, a, z).is_none_or(|on| !on.keeps_main(a, z) && !common(c, a, z))
}

/// 배경(땅, 건물, 지도의 측선)을 지을 선형. 두 방향이 한 벌을 쓴다. 급행을 먼저 보내는 완행의 기준 선형은 그 역에서 대피선으로
/// 옮겨 가는데, 줄기는 그 대피선을 그리지 않고 지도의 측선에 맡긴다. 배경까지 그 선형에서 지으면 측선은 열차가 달리는 자리라
/// 가려지고 열차 밑에 레일이 없다. 그래서 줄기의 땅을 쓴다. 다른 곳에서는 두 선형이 같다.
pub fn scenery(c: &Arc<Course>) -> Home {
    let home = Home::own(c).turned().filter(|_| c.track.lane.is_some()).unwrap_or_else(|| Home::own(c));
    let own = home.course.clone();
    let aside = |on: &&On| on.one_stop && on.course.line.code == own.line.code && map::l1::takes_refuge(on.row);
    match own.track.trunks.iter().find(aside) {
        Some(on) => Home { course: on.course.clone(), sign: home.sign, shift: home.shift + on.shift },
        None => home,
    }
}

/// 어느 역부터 어느 역까지 어느 줄기를 따르는가. 역은 하행 순서의 번호다.
pub struct Plan {
    row: &'static Shared,
    course: Arc<Course>,
    first: usize,
    last: usize,
    /// 첫 역의 줄기에서의 번호.
    at: usize,
    waits: Vec<usize>,
    /// 선로를 따르는 것이 아니라 이 열차가 한 역에서 서는 선로만 옮긴다.
    one_stop: bool,
}
impl Plan {
    /// 이미 승강장의 가운데에 있는 역. 자기 핀으로 다시 옮기지 않는다.
    pub fn holds(&self, i: usize) -> bool {
        !self.one_stop && !self.row.between() && (self.first..=self.last).contains(&i)
    }
}
fn reversed(c: &Course) -> bool {
    c.dir < 0.
}
/// 줄기의 역 사이 점열. `c`가 달리는 쪽의 순서이고 기준 선형의 것이다.
fn leg(c: &Course, i: usize) -> Vec<XY> {
    let n = c.stations.len();
    let down = c.track.lane.as_ref().map_or(c, |lane| &lane.course);
    let i = if reversed(c) { n - 2 - i } else { i };
    let (a, z) = (down.stations[i].d, down.stations[i + 1].d);
    // 역의 중심은 점열의 꼭짓점이 아니므로 양 끝의 점을 사이에서 구한다.
    let path = &down.track.path;
    let end = |d: f64| -> XY {
        let i = path.partition_point(|p| p[2] < d).clamp(1, path.len() - 1);
        let ([x, z, a], [u, v, b]) = (path[i - 1], path[i]);
        let t = (d - a) / (b - a);
        [mix(x, u, t), mix(z, v, t)]
    };
    let inside = path.iter().filter(|p| p[2] > a + 1e-3 && p[2] < z - 1e-3).map(|p| [p[0], p[1]]);
    let mut leg: Vec<XY> = std::iter::once(end(a)).chain(inside).chain([end(z)]).collect();
    if reversed(c) {
        leg.reverse();
    }
    leg
}
/// 다른 자리로 옮긴 역에 이웃 구간을 부드럽게 잇는다. `end`는 구간의 끝을 옮겼는지다.
fn meet(leg: &mut [XY], to: XY, end: bool) {
    const RUN: f64 = 240.;
    let n = leg.len();
    let index = |k: usize| if end { n - 1 - k } else { k };
    let [x, z] = leg[index(0)];
    let (dx, dz) = (to[0] - x, to[1] - z);
    let (mut d, mut before) = (0., [x, z]);
    for k in 0..n {
        let p = leg[index(k)];
        d += js::hypot(&[p[0] - before[0], p[1] - before[1]]);
        before = p;
        let f = 1. - smoothstep(0., RUN, d);
        leg[index(k)] = [p[0] + dx * f, p[1] + dz * f];
    }
}
/// 완행이 급행을 먼저 보내려고 바깥 대피선에 드는 계통의 종별. 평소에는 안쪽 본선에 선다.
pub const REFUGE: &str = "대피";
/// 이 열차가 줄기의 대피선에 서는 역이면 줄기와 거기서의 거리. 상행은 기준 선형에서 본다.
pub fn refuge(c: &Course, d: f64) -> Option<(&Arc<Course>, f64)> {
    let (down, at) = c.track.lane.as_ref().map_or((c, d), |lane| (&*lane.course, lane.reference(d)));
    if down.track.trunks.iter().all(|on| on.waits.is_empty()) {
        return None;
    }
    let (on, _) = on(down, at).filter(|(on, w)| *w == 1. && on.waits.contains(&on.course.nearest(on.at(at)).index))?;
    Some((&on.course, on.at(at)))
}
/// `key`의 구간을 줄기의 점열로 바꾼다. `kind`는 열차의 종별이고 `waits`는 대피하는 역이다. `own_rows`는 이 열차만
/// 한 역에서 옮겨 서는 선로이고, 표의 줄보다 뒤에 놓여 그 역에서는 이긴다.
pub fn over_trunks(db: &Arc<Database>, key: &str, kind: Option<&str>, stops: &[Label], waits: &[String], own_rows: &[&'static Shared], forward: &mut Legs) -> Vec<Plan> {
    let kind = kind.unwrap_or("일반");
    let mut out = vec![];
    let table = map::shared(key).filter(|row| row.kinds.is_empty() || row.kinds.contains(&kind));
    // 줄기는 각역 열차의 선형이다.
    let table = table.filter(|row| !(row.on == key && kind == "일반"));
    for (row, one_stop) in table.map(|row| (row, false)).chain(own_rows.iter().map(|&row| (row, true))) {
        let find = |name: &str, from: usize| {
            let i = stops[from..].iter().position(|s| s.name == name);
            from + i.unwrap_or_else(|| panic!("{key}: no station {name} on the way along {}", row.on))
        };
        let first = find(row.from, 0);
        let last = find(row.to, first);
        let pair = db.trunk(row.on);
        let seek = |c: &Course, name: &str| {
            c.stations.iter().position(|s| s.stop.name == name).unwrap_or_else(|| panic!("{}: no station {name}", row.on))
        };
        let [down, up] = &pair;
        let backward = if first == last {
            // 한 역이면 달리는 쪽을 점열에서 본다.
            let near = first.min(forward.len() - 1);
            let (a, z) = (forward[near][0], *forward[near].last().unwrap());
            let p = down.frame(down.stations[seek(down, row.from)].d);
            (z[0] - a[0]) * p.dx + (z[1] - a[1]) * p.dz < 0.
        } else {
            seek(down, row.from) > seek(down, row.to)
        };
        let course = if backward { up } else { down }.clone();
        let at = seek(&course, row.from);
        let own = row.on[..2] == key[..2] && !row.between();
        // 승강장이 이미 대피선에 붙은 역(중랑)에서는 그대로 선다.
        let on_main = |i: usize| course.stations[at + i - first].siding.as_deref() == Some("inner");
        let waits = (first..=last).filter(|&i| own && waits.contains(&stops[i].name) && on_main(i)).map(|i| at + i - first).collect();
        for i in first..=last {
            let there = course.stations.get(at + i - first).map(|s| &s.stop.name);
            assert_eq!(there, Some(&stops[i].name), "{key} does not call where {} does", row.on);
        }
        if row.between() {
            out.push(Plan { row, course, first, last, at, waits, one_stop });
            continue;
        }
        for i in first..last {
            forward[i] = leg(&course, at + i - first);
        }
        if first < last {
            let (a, z) = (forward[first][0], *forward[last - 1].last().unwrap());
            if first > 0 {
                meet(&mut forward[first - 1], a, true);
            }
            if last < forward.len() && last + 1 == forward.len() && mapped_roads(key, 1.).is_some() {
                // 지도에서 온 선로의 점은 옮기지 않는다.
                forward[last][0] = z;
            } else if last < forward.len() {
                meet(&mut forward[last], z, false);
            }
        }
        out.push(Plan { row, course, first, last, at, waits, one_stop });
    }
    out
}
/// 하행 `track`에 줄기를 잇는다. 정차 위치의 거리는 그대로 두고, 역의 자리에 딸린 값은
/// 줄기의 것을 쓴다.
pub fn join_trunks(plans: Vec<Plan>, track: &mut Track) {
    for Plan { row, course, first, last, at, waits, one_stop } in plans {
        let (a, z) = (track.stops[first].d, track.stops[last].d);
        // 줄기의 열차와 다른 자리에 서는 역(구로의 광명셔틀)은 빼고 가운데 역에서 맞춘다.
        let apart = |i: usize| course.stations[at + i - first].d - track.stops[i].d;
        let mut shift = apart(first);
        if !row.between() {
            let mut all: Vec<f64> = (first..=last).map(apart).collect();
            all.sort_by(f64::total_cmp);
            let middle = all[all.len() / 2];
            if js::abs(middle - shift) > 0.5 {
                shift = middle;
            }
        }
        if row.between() {
            // 역의 자리는 다르고 선로의 점은 같다. 가운데의 점에서 잰다.
            let middle = (a - row.reach[0] + z + row.reach[1]) / 2.;
            let p = track.path.iter().min_by(|p, q| js::abs(p[2] - middle).total_cmp(&js::abs(q[2] - middle))).unwrap();
            let mut d = p[2] + shift;
            for _ in 0..12 {
                let q = course.frame(d);
                d += (p[0] - q.x) * q.dx + (p[1] - q.z) * q.dz;
            }
            shift = d - p[2];
        } else {
            let here: Vec<usize> = (first..=last).filter(|&i| js::abs(apart(i) - shift) < 0.5).collect();
            for i in here {
                let there = &course.stations[at + i - first].track;
                let own = &mut track.stops[i];
                own.span = there.span;
                // 옆에 따로 있는 승강장(능곡의 서해선)은 제 길이를 지닌다.
                own.platform_length = if row.loops.contains(&course.stations[at + i - first].stop.name.as_str()) {
                    own.platform_length.or(there.platform_length)
                } else {
                    there.platform_length
                };
                own.reach = there.reach;
                own.ground = there.ground;
                own.rail_z = there.rail_z;
                own.platform_depth = there.platform_depth;
                own.elevation_source = there.elevation_source.clone();
            }
        }
        // 굴 입구의 비율은 정차 노드 사이에서 잰 것이라, 역의 가운데에서 자른 구간에는 맞지 않는다.
        if !row.between() && first < last {
            // 줄기와 다른 높이로 달리는 곳(서울 급행의 대방 지하차도)의 입구는 제 것이다.
            let split = |d: f64| {
                let [at, lay] = [d + shift, course.place(d + shift, 0., 0.).y];
                (row.levels)(&course, at).is_some_and(|y| js::abs(y[0] - lay) > 1.5)
            };
            let limit = |inside: f64, own: f64| track.zones.iter().find(|q| q[1] == inside).map_or(own, |q| q[2]);
            let mouths: Vec<[f64; 3]> = course
                .track
                .zones
                .iter()
                .map(|q| [q[0] - shift, q[1], limit(q[1], q[2])])
                .filter(|q| q[0] > a && q[0] < z && !split(q[0]))
                .collect();
            track.zones.retain(|q| q[0] <= a || q[0] >= z || split(q[0]));
            track.zones.extend(mouths);
            track.zones.sort_by(|p, q| p[0].total_cmp(&q[0]));
        }
        let far = |edge: bool, reach: f64| if edge && !row.between() { f64::INFINITY } else { reach };
        track.trunks.push(On {
            from: a - far(first == 0, row.reach[0]),
            to: z + far(last + 1 == track.stops.len(), row.reach[1]),
            course,
            row,
            shift,
            waits,
            one_stop,
        });
    }
}

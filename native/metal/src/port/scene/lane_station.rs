//! Which course a station is modelled on. Trains on a lane (seoul/lanes.rs) and
//! those of the lines that run over the same rails (seoul/trunk.rs) share it.
use crate::course::{Course, Platform};
use crate::scene::gyeongin_station::EXPRESS_STOPS;
use crate::scene::other_lines::{Others, apart, other_roads, settle};
use crate::scene::platform_access::Face;
use crate::scene::stop_guide::indicator_distance;
use crate::scene::turnout::{between_islands, lone_road, platform_end, platform_reach};
use crate::scene::wayside::cross_section;
use crate::js;
use crate::material::WEB_LOOK;
use crate::seoul::eungam::approach;
use crate::seoul::lanes::Lane;
use crate::seoul::track_spacing::shared_route;
use crate::seoul::trunk::Home;
use std::sync::Arc;

/// Stations with models of their own that place the train by its direction.
/// They are still built once for each direction.
const APART: [&str; 3] = ["902", "A05", "P144-1"];
/// Models with every road and platform at its real place, whichever of them the
/// train uses.
const WHOLE: [&str; 13] = ["U110", "P140", "K137", "119", "122", "135", "136", "139", "140", "141", "142", "161", "P157"];

/// One island between the roads of two lines that share no rails: the line and the stop of the
/// guest at the far face, then those of the line that has the model. At Cheongnyangni the
/// Suin-Bundang Line has platform 1 and the Gyeongchun Line platform 2 (OSM 623814227).
const ISLAND: [&str; 4] = ["Kd", "K209", "Kf", "K117"];
fn over_the_island(own: &Home, st: &Platform) -> Option<(Home, Platform)> {
    let c = &own.course;
    let [line, code, host, stop] = ISLAND;
    if !c.line.shared || (&*c.line.code, &*st.stop.code) != (line, code) {
        return None;
    }
    let host = c.track.others.as_ref()?.courses().iter().find(|o| o.line.code == host && o.line.shared)?;
    let there = host.stations.iter().find(|s| s.stop.code == stop)?;
    let p = c.frame(st.d);
    let d = settle(host, there.d, p.x, p.z);
    let q = host.frame(d);
    let way = js::sign(p.dx * q.dx + p.dz * q.dz);
    Some((own.across(host.clone(), way, st.d, d), there.clone()))
}
/// Whether another line has the far face of the island here, seen from the line of the model.
pub fn hosts_island(c: &Course, st: &Platform) -> bool {
    c.line.shared && (&*c.line.code, &*st.stop.code) == (ISLAND[2], ISLAND[3])
}
/// That face on the course of the model.
pub fn far_face(c: &Course, st: &Platform) -> Option<Face> {
    if !hosts_island(c, st) {
        return None;
    }
    let guest = c.track.others.as_ref()?.courses().iter().find(|o| o.line.code == ISLAND[0])?;
    let at = guest.stations.iter().find(|s| s.stop.code == ISLAND[1])?;
    let p = guest.place(at.d, at.side * at.edge * guest.layout_sign(at.d), 0.);
    Some(Face { x: cross_section(c, p.x, p.z, st.d).1, s: -st.side })
}

/// The lane a train runs on at a station. Trains bound for the Eungam loop
/// follow one as far as Eungam.
pub fn lane_at<'a>(c: &'a Course, st: &Platform) -> Option<&'a Arc<Lane>> {
    c.track.lane.as_ref().or_else(|| approach(c, st.d)?.track.lane.as_ref())
}
/// The course of the trains on the opposite road and their platform here.
fn counterpart(c: &Course, st: &Platform) -> Option<(Arc<Course>, Platform)> {
    let other = c.track.lane.as_ref().map(|lane| &lane.course).or(c.track.facing.as_ref().map(|f| &f.0))?;
    Some((other.clone(), other.stations[other.stations.len() - 1 - st.index].clone()))
}
fn alike(a: &Platform, b: &Platform) -> bool {
    a.layout == b.layout && a.siding == b.siding && a.side == b.side && a.parallel == b.parallel
}
/// The same for a train down the trunk and its trunk. At Gangdong the trains from Macheon stop at
/// the third road, and those from Hanam leave it behind the island: one station either way.
fn alike_down(a: &Platform, b: &Platform) -> bool {
    let third = lone_road(a) == Some(2) && lone_road(b) == Some(2);
    a.layout == b.layout && (a.siding == b.siding || third) && a.side == b.side && a.parallel == b.parallel
}
/// Whether the model shows the station as the train on the lane sees it. `None`
/// where each direction has a model of its own.
fn on_lane(c: &Course, down: &Platform, up: &Platform) -> Option<bool> {
    let d = if c.track.lane.is_some() { up.d } else { down.d };
    // Guil has its roads on two levels, and its model knows both.
    let level = c.beside(d) == 0. || WHOLE.contains(&&*down.stop.code);
    if !level || down.absent || up.absent || APART.contains(&&*down.stop.code) {
        return None;
    }
    if [down, up].iter().any(|s| s.layout.as_deref() == Some("stacked")) {
        // One road at one platform, as at Jangam and Sinnae.
        return (shared_route(c, d, 0.) && down.side == -up.side).then_some(false);
    }
    // Two islands and three roads, of which the other two lie on one side of this one.
    if between_islands(down) {
        return Some(false);
    }
    // 역 모형의 계단은 모형이 선 선형의 앞쪽으로 오르고 개찰구도 그쪽에 선다. 대림(7호선)은 두 승강장의 계단이 모두
    // 신풍 쪽으로 오르고 개찰구도 신풍 쪽이라(83, 45885, 52096~52109) 신풍으로 가는 상행의 선형에 짓는다.
    // 삼산체육관은 개찰구가 상동 쪽(41895, 31209, 44860), 산곡은 부평구청 쪽(44406, 31913)이라 역시 상행의 선형에 짓는다.
    // 상봉은 두 승강장 모두 중화 쪽으로 오르는 보통 계단이 하나씩이다(석남행 33187, 29254, 장암행 20166, 24903). 면목
    // 쪽으로 오르는 계단은 보이지 않는다. 개찰구 하나는 중화 쪽에 있는 5번과 6번 출구로 나간다(26395).
    if !WEB_LOOK && c.line.code == "K7" && matches!(&*down.stop.code, "720" | "744" | "757" | "760") {
        return Some(true);
    }
    // The island beside a third road is modelled by the train that stops there.
    if lone_road(up) == Some(1) {
        return Some(true);
    }
    (alike(down, up) || lone_road(down) == Some(1) || WHOLE.contains(&&*down.stop.code)).then_some(false)
}
/// Where a station is built, and the platform there of the train on that course.
#[derive(Clone, Debug)]
pub struct Stand {
    pub home: Home,
    pub st: Platform,
    /// The train runs on another road than the trains of `home`: an express on
    /// the through road, or a line of its own at the other face of the island.
    pub aside: bool,
    /// The station belongs to another line or to the local trains.
    pub guest: bool,
}
impl Stand {
    fn turned(&self) -> Option<Self> {
        let (_, st) = counterpart(&self.home.course, &self.st)?;
        Some(Self { home: self.home.turned()?, st, ..*self })
    }
    /// The same station on the line whose rails this one uses.
    fn on_trunk(&self) -> Option<Self> {
        let back = self.home.course.track.lane.is_some();
        let on_reference = if back { self.turned()? } else { self.clone() };
        let Self { home: own, st, aside, .. } = on_reference;
        if let Some((home, st)) = over_the_island(&own, &st) {
            return Some(Self { home, st, aside: true, guest: true });
        }
        let (home, road) = own.on_trunk(st.d)?;
        // Its trains have platforms of their own beside those of the trunk.
        if apart(&own.course, &own.course.line.code, &home.course.line.code, &st.stop.name) {
            return None;
        }
        // Trains of the Eungam loop call at Eungam twice.
        let d = st.d + home.reference(0.) - own.reference(0.);
        let named = home.course.stations.iter().filter(|s| s.stop.name == st.stop.name);
        let there = named.min_by(|a, b| js::abs(a.d - d).total_cmp(&js::abs(b.d - d)))?.clone();
        // The model has the platforms at every road, whichever the train is on.
        // A train that only passes has no platform of its own beside it.
        // 서울 급행의 본선에는 대방과 신길의 승강장이 없지만, 옆 선로와 함께 역도 줄기의 것을 짓는다. 줄기는 그
        // 구간의 노반을 역 모형에 맡기므로, 역이 빠지면 네 선로가 허공에 뜬다.
        let passes = st.siding.as_deref() == Some("bypass") || st.absent;
        let beside = if road == 0. { alike_down(&there, &st) } else { there.siding.is_some() || passes };
        // The trains back may have another road there than those of the trunk.
        let third = back && road == 0. && lone_road(&there) == Some(2) && there.siding != st.siding;
        // An express back that goes past Mangu, where only its own way has a loop.
        let past = back && road == 0. && self.st.siding.as_deref() == Some("bypass");
        let same = beside || WHOLE.contains(&&*st.stop.code);
        // 수원의 상행은 하행이 제 선로에 있는 동안에도 완행의 안쪽 선로(8번)에 선다.
        let inner = back && road == 0. && self.st.siding.as_deref() == Some("inner") && there.siding.as_deref() == Some("outer");
        // 오산과 평택의 상행 완행은 급행을 먼저 보낼 때만 섬 너머의 대피선에, 병점에서는 4번에 선다.
        let held = back && road == 0. && self.st.siding.as_deref() == Some("outer") && matches!(there.siding.as_deref(), Some("through" | "beside"));
        let aside = aside || road != 0. || third || past || inner || held || st.absent;
        ((same || st.absent) && !there.absent).then_some(Self { home, st: there, aside, guest: true })
    }
    /// Whether the model is on the lane of the pair this course belongs to.
    fn on_lane(&self) -> Option<bool> {
        let (c, st) = (&self.home.course, &self.st);
        let (_, other) = counterpart(c, st)?;
        if c.track.lane.is_some() { on_lane(c, &other, st) } else { on_lane(c, st, &other) }
    }
    /// Where the model is, for a train that stops at `st` of `c`.
    fn of(c: &Arc<Course>, st: &Platform) -> Self {
        let mut here = Self { home: Home::own(c), st: st.clone(), aside: false, guest: false };
        while let Some(trunk) = here.on_trunk() {
            here = trunk;
        }
        let lane = here.home.course.track.lane.is_some();
        let turn = match here.on_lane() {
            Some(on_lane) => on_lane != lane,
            // Each direction has its own, and the player sees that of the same way.
            None => here.home.mirrored(),
        };
        if turn { here.turned().unwrap_or(here) } else { here }
    }
}
/// The course and its station that the model here is built on, where that is not
/// the train's own.
pub fn on_map(c: &Arc<Course>, st: &Platform) -> Option<Stand> {
    Some(Stand::of(c, st)).filter(|s| !Arc::ptr_eq(&s.home.course, c))
}
/// From the middle of each station to the ends of the platforms that are drawn there.
struct Reaches(Vec<[f64; 2]>);
/// `platform_reach` as far as the platform is drawn. A short train that runs over the rails
/// of another line calls at the platforms of that one, which are longer than its own data
/// has them: four cars of the Seohae Line at Daegok, six of the Suin–Bundang Line between
/// Hanyang Univ. at Ansan and Oido.
pub fn drawn_reach(c: &Course, st: &Platform, side: f64) -> f64 {
    let own = platform_reach(c, st, side);
    let lane = c.track.lane.as_ref().or_else(|| c.track.facing.as_ref()?.0.track.lane.as_ref());
    let Some(map) = lane.map(|lane| &lane.course) else { return own };
    let turned = c.track.lane.is_some();
    // Both ways share the ends, measured from the station on the course they share.
    let measure = |at: &Platform| {
        // 열차의 선로 옆에는 승강장이 없다.
        if at.absent {
            return [-1., 1.].map(|side| platform_reach(map, at, side));
        }
        let Stand { home, st: there, .. } = Stand::of(map, at);
        let [a, z] = [-1., 1.].map(|side| platform_end(&home.course, &there, side));
        let [a, z] = home.back(a, z);
        [at.d - a, z - at.d]
    };
    let all = c.memo.peek(|| Reaches(map.stations.iter().map(measure).collect()));
    let i = if turned { all.0.len() - 1 - st.index } else { st.index };
    // The trains back stop farther along at Incheon (`map::set_back`).
    let late = c.track.lane.as_ref().map_or(0., |lane| lane.reference(st.d) - map.stations[i].d);
    let late = if js::abs(late) < 1. { 0. } else if side > 0. { late } else { -late };
    js::max(own, all.0[i][((side > 0.) != turned) as usize] + late)
}
impl Stand {
    /// The train that stops at the model's own platform in the direction of travel.
    pub fn local(&self) -> Option<(Arc<Course>, Platform)> {
        let own = if self.home.mirrored() { self.turned()? } else { self.clone() };
        Some((own.home.course, own.st))
    }
    /// An express on a road of its own that does not stop here. The nonstop
    /// trains to the airport have no calls between the two terminals.
    pub fn passes(&self, train: &Course, st: &Platform) -> bool {
        // Behind a flank road there is no platform at all.
        let loops = [&self.st, st].iter().any(|s| s.siding.as_deref() == Some("flank"));
        // The loops outside the platforms of Gunpo.
        let loops = loops || crate::seoul::map::l1::on_loops(train, st.d);
        self.aside && (loops || st.absent || st.siding.as_deref() == Some("bypass") || train.line.code == "Ke")
    }
    /// The trains of other lines that call at these platforms, both ways.
    pub fn guests(&self) -> Vec<(Arc<Course>, Platform)> {
        let c = self.home.course.track.lane.as_ref().map_or(&self.home.course, |lane| &lane.course);
        let name = &self.st.stop.name;
        let at = |name: &str| c.stations.iter().position(|s| s.stop.name == name);
        let mut out = vec![];
        for Guests { from, to, courses } in &c.track.guests {
            let (Some(a), Some(z), Some(here)) = (at(from), at(to), at(name)) else { continue };
            if !(a.min(z)..=a.max(z)).contains(&here) {
                continue;
            }
            for guest in courses.courses() {
                let Some(st) = guest.stations.iter().find(|s| s.stop.name == *name && !s.absent) else { continue };
                if Stand::of(guest, st).home.course.line.code == c.line.code {
                    out.push((guest.clone(), st.clone()));
                }
            }
        }
        out
    }
    /// The platform edge at the train's road, seen from the course of the model.
    pub fn face(&self, train: &Course, st: &Platform) -> Face {
        let sign = self.home.course.layout_sign(self.home.reference(st.d));
        let way = train.layout_sign(st.d) * if self.home.mirrored() { -1. } else { 1. };
        let s = st.side * way * sign;
        Face { x: self.home.road(train, st.d) * sign + s * st.edge, s }
    }
}
/// The trains of another line on the rails of this one, between two of its stations.
#[derive(Clone, Debug)]
pub struct Guests {
    pub from: &'static str,
    pub to: &'static str,
    pub courses: Arc<Others>,
}
/// Every train that calls at the station of this one and belongs to another line.
pub fn guests(c: &Arc<Course>, st: &Platform) -> Vec<(Arc<Course>, Platform)> {
    Stand::of(c, st).guests()
}
/// The Line 1 expresses, both ways, where they stop at the inner faces between Noryangjin
/// and Dongincheon. Most of these stations are none of `Guests`, for the trains bring only
/// the numbers at their doors there.
pub fn expresses(c: &Arc<Course>, st: &Platform) -> Vec<(Arc<Course>, Platform)> {
    if !EXPRESS_STOPS.contains(&&*st.stop.code) && st.stop.code != "136" {
        return vec![];
    }
    let home = Stand::of(c, st).home.course;
    let trunk = home.track.lane.as_ref().map_or(&home, |lane| &lane.course);
    // Those of the last call are the expresses alone.
    let Some(row) = trunk.track.guests.iter().find(|g| trunk.line.code == "K1" && g.from == "동인천") else { return vec![] };
    let here = |c: &Arc<Course>| {
        let st = c.stations.iter().find(|s| s.stop.code == st.stop.code && !s.absent)?;
        Some((c.clone(), st.clone()))
    };
    row.courses.courses().iter().filter_map(here).collect()
}
/// Work out what building this station asks for first: the runs of the trains of other lines
/// that call here, and the roads beside theirs. Each is kept once made.
pub fn prepare(c: &Arc<Course>, st: &Platform) {
    let home = Stand::of(c, st);
    let mut callers = guests(c, st);
    callers.extend(guests(&home.home.course, &home.st));
    callers.extend(expresses(c, st));
    callers.push((c.clone(), st.clone()));
    callers.push((home.home.course.clone(), home.st.clone()));
    for (train, _) in callers {
        other_roads(&train).for_each(drop);
    }
}
/// Whether the timetable of the train has a call here. Without one it does.
pub fn calls(c: &Course, st: &Platform) -> bool {
    c.track.service.as_ref().is_none_or(|t| t.times.contains_key(&st.i))
}
/// Whether two trains stop with their heads at the same spot, so that one sign serves both.
/// The courses of two trains on one road differ by up to a metre or two in a bend or beside
/// a loop. Signs that close would stand in front of each other.
pub fn same_head(a: (&Course, &Platform), b: (&Course, &Platform)) -> bool {
    const CLOSE: f64 = 2.5;
    let [p, q] = [a, b].map(|(c, st)| c.frame(c.shift(st.berth, c.half_train)));
    let [m, n] = [a, b].map(|(c, st)| {
        let d = indicator_distance(c, st);
        c.place(d, st.side * st.edge * c.layout_sign(d), 0.)
    });
    (p.x - q.x).hypot(p.z - q.z) < 0.5 || p.dx * q.dx + p.dz * q.dz > 0. && (m.x - n.x).hypot(m.z - n.z) < CLOSE
}
/// Whether the first of two trains brings the signs of both: they stop with their heads at one
/// spot, and the second is no longer than it.
pub fn covers(a: (&Course, &Platform), b: (&Course, &Platform)) -> bool {
    a.0.line.train.count >= b.0.line.train.count && same_head(a, b)
}
/// The trains on the opposite road and their platform, where both directions
/// share the station. Their stop signs stand there for either train.
pub fn facing(c: &Arc<Course>, st: &Platform) -> Option<(Arc<Course>, Platform)> {
    let stand = Stand::of(c, st);
    stand.on_lane()?;
    let Stand { home, st, .. } = if stand.home.mirrored() { stand } else { stand.turned()? };
    Some((home.course, st))
}

/// The furniture of these stations of Line 2 is counted from one end of the platforms, so it
/// stands at one place only where both directions are shown the same model.
#[test]
fn line_two_shows_one_model_both_ways() {
    // 방향마다 제 선형으로 달리는 동안에는 모형도 방향마다 하나다.
    if !crate::seoul::map::on("K2") {
        return println!("2호선은 아직 한 지도로 옮기지 않음");
    }
    use crate::seoul::network::{Database, departure, seoul_network};
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let line = seoul_network(&db).iter().find(|line| &*line.code == "K2").expect("no Line 2").clone();
    let courses = [1., -1.].map(|dir| {
        let (plan, tracks) = departure(&db, "K2", 0, dir, None, None);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    });
    let mut wrong = vec![];
    for code in ["210", "212", "213", "214", "215", "231", "232", "233"] {
        let models = courses.each_ref().map(|c| {
            let st = c.stations.iter().find(|s| &*s.stop.code == code).unwrap_or_else(|| panic!("{}: no {code}", line.code));
            let home = Stand::of(c, st);
            (home.home.course.dir, home.st.stop.code.to_string(), home.home.course.frame(home.st.d))
        });
        let [(down, _, p), (up, _, q)] = &models;
        if down != up || (p.x - q.x).hypot(p.z - q.z) > 0.5 {
            wrong.push(format!("{code}: {down} {up} {:.2} m", (p.x - q.x).hypot(p.z - q.z)));
        }
    }
    assert!(wrong.is_empty(), "두 방향이 다른 모형을 보는 역 {wrong:#?}");
}

/// The room at Sindorim is measured at the stop itself. There the outer roads must be as far
/// away as a step before and after, and the loop must lay the road of the branch.
#[test]
fn outer_roads_of_sindorim_hold_at_the_stop() {
    use crate::scene::way::{laid, siding_at};
    use crate::seoul::network::{Database, departure, seoul_network};
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    for key in ["K2", "K2D"] {
        if !crate::seoul::map::on(key) {
            println!("{key}: 아직 한 지도로 옮기지 않음");
            continue;
        }
        let line = seoul_network(&db).iter().find(|line| &*line.code == key).expect("no such line").clone();
        for dir in [1., -1.] {
            let start = if dir > 0. || key == "K2" { 0 } else { line.stops.len() - 1 };
            let (plan, tracks) = departure(&db, key, start, dir, None, None);
            // 상행의 장면도 하행의 기준 선형에서 짓는다.
            let c = std::sync::Arc::new(Course::new(&plan.line, dir, &tracks)).map();
            let d = c.stations.iter().find(|s| &*s.stop.code == "234").expect("no Sindorim").d;
            let near = [-1., 0., 1.].map(|by| siding_at(&c, d + by));
            assert!(near.iter().all(|x| (x - near[0]).abs() < 0.02 && x.abs() > 4.), "{key} {dir}: {near:?}");
            assert!([-10., 0., 10.].iter().all(|by| laid(&c, d + by)), "{key} {dir}: 2호선이 3번 선로를 놓지 않음");
        }
    }
}

/// Trains of one length that run the same way along one platform edge stop
/// with their heads at one spot. A sign for each, a little apart, would hide
/// the lit indicator behind one that is out.
#[test]
fn trains_of_one_platform_share_a_stop_sign() {
    use crate::seoul::network::{Database, departure, seoul_network};
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let (mut pairs, mut wrong) = (0, vec![]);
    for line in seoul_network(&db).iter() {
        let key = &*line.code;
        for dir in [1., -1.] {
            let start = if dir > 0. || key == "K2" { 0 } else { line.stops.len() - 1 };
            let (plan, tracks) = departure(&db, key, start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            for st in c.stations.iter().filter(|st| !st.absent) {
                // The head of the train from where the distances of the line have it.
                let off = c.shift(st.d, c.half_train) - st.d - c.half_train;
                if js::abs(off) > 0.3 {
                    println!("{key} {dir:+} {} {}: head {off:+.2} m along,", st.stop.code, st.stop.name);
                }
                let place = |c: &Course, st: &Platform| {
                    let d = indicator_distance(c, st);
                    let f = c.frame(d);
                    (c.place(d, st.side * st.edge * c.layout_sign(d), 0.), [f.dx, f.dz])
                };
                let (own, way) = place(&c, st);
                for (guest, at) in guests(&c, st) {
                    let (its, its_way) = place(&guest, &at);
                    if way[0] * its_way[0] + way[1] * its_way[1] < 0. || guest.half_train != c.half_train {
                        continue;
                    }
                    let (x, z) = (its.x - own.x, its.z - own.z);
                    let (along, across) = (x * way[0] + z * way[1], x * way[1] - z * way[0]);
                    if js::abs(across) > 1. || js::abs(along) > 6. {
                        continue;
                    }
                    pairs += 1;
                    if js::abs(along) > 0.5 {
                        println!("{key} {dir:+} {} {}: {} {along:+.2} m along, {across:+.2} m across", st.stop.code, st.stop.name, guest.line.code);
                    }
                    if !same_head((&c, st), (&guest, &at)) {
                        wrong.push(format!("{key} {dir:+} {} {}: {} {along:+.2} m", st.stop.code, st.stop.name, guest.line.code));
                    }
                }
            }
        }
    }
    println!("{pairs} pairs");
    assert!(pairs > 0, "no two trains at one edge");
    assert!(wrong.is_empty(), "{} of {pairs}: {wrong:#?}", wrong.len());
}

/// The stop indicator lights up for the train that has just stopped, at every
/// station of every line in both directions. Stations with a passing siding
/// are not looked at.
#[test]
fn every_stop_indicator_lights_up() {
    use crate::material::Surfaces;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    // A part of the lines, `K5,Kh`, when only those are of interest.
    let only = std::env::var("LINES").ok();
    let wanted = |code: &str| only.as_ref().is_none_or(|list| list.split(',').any(|c| c == code));
    let trips: Vec<_> = net.iter().filter(|l| wanted(&l.code)).flat_map(|l| [(l.clone(), 1.), (l.clone(), -1.)]).collect();
    let (next, seen, dark) = (AtomicUsize::new(0), AtomicUsize::new(0), Mutex::new(vec![]));
    // How far each lit panel lies before its case, in the 32 bits the renderer gets.
    let gaps = Mutex::new(vec![]);
    let work = || {
        while let Some((line, dir)) = trips.get(next.fetch_add(1, Ordering::Relaxed)) {
            let (key, dir) = (&*line.code, *dir);
            let start = if dir > 0. || key == "K2" { 0 } else { line.stops.len() - 1 };
            let (plan, tracks) = departure(&db, key, start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            for st in c.stations.iter().filter(|st| !st.absent && st.siding.is_none()) {
                let kit = Arc::new(Surfaces::open());
                // The city sets this one. Incheon has trees of its own.
                kit.set("Seoul foliage", crate::material::Material::standard());
                let mut s = super::station::Station::new(&c, &kit, st, &net);
                let Some(key_of) = s.labels.indicator else { continue };
                seen.fetch_add(1, Ordering::Relaxed);
                let hung = s.model.draws.iter().filter(|d| d.material == key_of).count();
                if hung == 0 || !s.labels.update_guide(st.berth, 0., 0.) {
                    dark.lock().unwrap().push(format!("{key} {dir:+} {} {}: {hung} panels", st.stop.code, st.stop.name));
                }
                let of = |shape: &Arc<crate::geom::Geometry>, m| {
                    let shape = shape.clone();
                    let same = move |d: &&crate::model::Draw| {
                        d.material == m && matches!(&d.shape, crate::model::Shape::Standard(g) if Arc::ptr_eq(g, &shape))
                    };
                    s.model.draws.iter().filter(same).flat_map(|d| &d.instances)
                };
                let size = |v: [f32; 3]| v.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>().sqrt();
                for p in of(&crate::scene::geometry::UNITS.plane, key_of) {
                    let gap = of(&crate::scene::geometry::UNITS.unit_box, crate::material::Mat::RUBBER)
                        .filter(|b| (size(b.columns[0]) - 0.582).abs() < 0.001 && (size(b.columns[2]) - 0.102).abs() < 0.001)
                        .map(|b| {
                            let by: [f64; 3] = std::array::from_fn(|i| f64::from(p.columns[3][i]) - f64::from(b.columns[3][i]));
                            let out = (0..3).map(|i| by[i] * f64::from(b.columns[2][i]) / 0.102).sum::<f64>() - 0.051;
                            (size(by.map(|v| v as f32)), out * 1000.)
                        })
                        .min_by(|a, b| a.0.total_cmp(&b.0))
                        .map_or(f64::NAN, |o| o.1);
                    gaps.lock().unwrap().push((gap, format!("{key} {dir:+} {} {}", st.stop.code, st.stop.name)));
                }
            }
        }
    };
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(work);
        }
    });
    let mut gaps = gaps.into_inner().unwrap();
    gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (i, (gap, name)) in gaps.iter().enumerate() {
        if i < 40 || !(*gap >= 1.) || ["경기광주", "초월", "김포공항"].iter().any(|n| name.ends_with(n)) {
            println!("panel {gap:.2} mm before its case: {name}");
        }
    }
    let mut dark = dark.into_inner().unwrap();
    dark.sort();
    println!("{} indicators, {} dark: {dark:#?}", seen.load(Ordering::Relaxed), dark.len());
    assert!(seen.load(Ordering::Relaxed) > 0);
    assert!(dark.is_empty());
}

/// The island of platforms 1 and 2 at Cheongnyangni is one model, and the trains of both
/// lines find their own edge of it along its whole length.
#[test]
fn two_lines_stand_at_one_island_of_cheongnyangni() {
    use crate::seoul::network::{Database, departure};
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let course = |key: &str, dir: f64| {
        let start = if dir > 0. { 0 } else { db.route(key).stops.len() - 1 };
        let (plan, tracks) = departure(&db, key, start, dir, None, None);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    };
    let stop = |c: &Course| c.stations.iter().find(|s| s.stop.name == "청량리").unwrap().clone();
    let host = course("Kf", 1.);
    let st = stop(&host);
    let far = far_face(&host, &st).expect("no face for the other line");
    println!("Kf edge {:.2}, far face {far:?}", st.side * st.edge);
    assert!((js::abs(far.x) - st.edge - st.width.unwrap()).abs() < 0.3, "the island is {:.2} m wide", js::abs(far.x) - st.edge);
    for dir in [1., -1.] {
        let c = course("Kd", dir);
        let at = stop(&c);
        let stand = on_map(&c, &at).expect("a model of its own");
        assert_eq!((&*stand.home.course.line.code, stand.home.course.dir, stand.home.mirrored()), ("Kf", 1., dir > 0.));
        let face = stand.face(&c, &at);
        println!("Kd {dir:+}: stops at {:+.1} m of the other, {face:?}", stand.home.reference(at.d) - stand.st.d);
        assert_eq!(face.s, far.s);
        for u in js::through(-c.half_train, c.half_train, 10.) {
            let p = c.place(at.d + u, at.side * at.edge * c.layout_sign(at.d), 0.);
            let x = cross_section(&stand.home.course, p.x, p.z, stand.st.d).1;
            assert!(js::abs(x - far.x) < 0.05, "Kd {dir:+} {u:+.0} m: {x:.2}, not {:.2}", far.x);
        }
        let [own, other] = [&c, &host].map(|c| guests(c, &stop(c)).iter().filter(|(c, _)| c.line.code == "Kd").count());
        assert_eq!([own, other], [2, 2]);
    }
}

/// 줄기가 역 모형에 노반을 맡기는 구간마다 그 장면에 역이 있어야 한다. 서울 급행의 장면에서 대방과 신길이 빠져
/// 네 선로가 받침 없이 떠 있었다.
#[test]
fn every_station_of_the_trunk_stands_beside_the_expresses() {
    use crate::seoul::network::{Database, departure};
    use crate::seoul::service::{Booking, read_runs, runs_file};
    if !crate::seoul::map::on("K1S") {
        return println!("1호선은 아직 한 지도로 옮기지 않음");
    }
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let runs = read_runs(&crate::seoul::city::read(&format!("data/{}", runs_file("K1S", 0.))).unwrap(), "K1S").unwrap();
    let mut wrong = vec![];
    for dir in [1., -1.] {
        let run = runs.iter().find(|r| r.key == "K1S" && r.type_ == "서울 급행" && r.dir == dir).expect("서울 급행이 없음");
        let booking = Booking { run: run.clone(), day: 0., at: 0, runs: runs.clone() };
        let (plan, tracks) = departure(&db, "K1S", run.calls[0].station as usize, dir, Some(&booking), None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        let passed: Vec<_> = c.stations.iter().filter(|st| st.absent).collect();
        assert!(passed.iter().any(|st| &*st.stop.name == "대방"), "{dir}: 대방에 승강장이 있음");
        for st in passed {
            let built = on_map(&c, st).is_some_and(|stand| !stand.st.absent && stand.passes(&c, st) && stand.home.course.line.code == "K1");
            if !built {
                wrong.push(format!("{dir} {}", st.stop.name));
            }
        }
    }
    assert!(wrong.is_empty(), "역이 빠진 장면 {wrong:#?}");
}

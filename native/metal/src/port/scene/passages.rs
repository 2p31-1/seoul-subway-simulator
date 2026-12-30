//! src/scene/passages.ts
use super::concourse::{Hall, MOUTH_WIDTH, RISER, station_hall};
use super::gimpo_concourse::{at_the_shutters, way_out};
use super::land::Land;
use super::person::{Person, Terrain};
use super::platform_access::{PlatformExit, platform_exits};
use super::stations::arex_hall_cheongna::{at_the_house, passage_end};
use super::stations::incheon2_underground::{LANDING, turns_back};
use super::subway_entrances::{Entry, doorstep, entrance_levels, entrances, entrances_near};
use crate::course::{Course, Platform};
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::WEB_LOOK;
use std::sync::Arc;

/// Where someone comes out: feet, facing, and the distance along the track.
/// `way` leads there from the platform. Come out as far along as it is open.
#[derive(Clone, Debug, PartialEq)]
pub struct Arrival {
    pub feet: Vector3,
    pub yaw: f64,
    pub d: f64,
    pub way: Option<Vec<Vector3>>,
}

/// Longest hall behind the end of the stairs.
const HALL: f64 = 24.;
/// Those of Line 1 are up to 30 m long.
fn longest_hall(c: &Course) -> f64 {
    if !WEB_LOOK && c.line.code.starts_with("K1") { 31. } else { HALL }
}
/// Farthest exit of a station. Two pairs of stations share a name.
const REACH: f64 = 500.;

/// The way between the street and the platforms. The model has the mouths of
/// the exits and the stairs from the platforms, but not the halls and
/// corridors between them, so one leads straight to the other.
#[derive(Clone, Debug, Default)]
pub struct Passages {
    last: Option<&'static Entry>,
    /// The stairs climbed last, or those one came in by: the station and where along the track they start.
    climbed: Option<(usize, f64)>,
    /// 마주 보는 에스컬레이터가 있는 계단참에 어느 쪽에서 올라왔는지: 역, 계단이 시작하는 자리, 계단으로 왔으면
    /// 참이고 에스컬레이터로 왔으면 거짓.
    landing: Option<(usize, f64, bool)>,
}
fn place(c: &Course, d: f64, x: f64, y: f64) -> Vector3 {
    let p = c.place(d, x, y);
    v3(p.x, p.y, p.z)
}
impl Passages {
    fn stairs(c: &Course, st: &Platform) -> Arc<Vec<PlatformExit>> {
        platform_exits(c, st)
    }
    /// Only stations that are built can be entered.
    pub fn through(&mut self, c: &Course, land: &dyn Land, around: &impl Terrain, who: &mut Person, built: impl Fn(usize) -> bool) -> Option<Arrival> {
        self.down(c, land, who, &built).or_else(|| self.up(c, land, around, who, &built))
    }
    fn near(c: &Course, st: &Platform, e: &Entry) -> bool {
        let p = c.frame(st.d);
        (p.x - e.x) * (p.x - e.x) + (p.z - e.z) * (p.z - e.z) < REACH * REACH
    }
    fn down(&mut self, c: &Course, land: &dyn Land, who: &Person, built: &impl Fn(usize) -> bool) -> Option<Arrival> {
        let (x, z) = (who.eye.x, who.eye.z);
        for e in entrances_near(x, z) {
            let (dx, dz, s, k) = (x - e.x, z - e.z, js::sin(e.yaw), js::cos(e.yaw));
            let (u, v) = (k * dx - s * dz, s * dx + k * dz);
            // A high step or a post in the mouth: press on.
            let from = if who.stuck >= 0.25 && who.wish.0 * s + who.wish.1 * k > 0.5 { -1.2 } else { js::min(1.9, e.length / 2.) };
            if u < -e.width / 2. || u > super::stations::maglev_exit::outer(e) || v < from - e.length / 2. || v > e.length / 2. {
                continue;
            }
            let Some([low, high]) = entrance_levels(land, e) else { continue };
            // The pavement in front can lie higher than the exit.
            // Real stairs go down behind the threshold.
            let below = if land.dug(e) { 3. } else { 0.5 };
            if who.feet < low - below || who.feet > high + 2.6 {
                continue;
            }
            let Some(st) = c.stations.iter().find(|st| st.stop.name == e.station && built(st.index) && Self::near(c, st, e)) else { continue };
            self.last = Some(e);
            let arrival = Self::inside(c, land, st, Some(e));
            // Whoever turns round at the top of these stairs leaves again the way they came.
            self.climbed = Self::stairs(c, st).iter().find(|r| r.end_d == arrival.d).map(|r| (st.index, r.d));
            self.landing = self.climbed.map(|(index, d)| (index, d, true));
            return Some(arrival);
        }
        None
    }
    /// The ticket hall of a station, where it fits under the street.
    fn hall(c: &Course, land: &dyn Land, st: &Platform) -> Option<Arc<Hall>> {
        station_hall(c, st).filter(|hall| hall.buried(c, |x, z| land.ground(x, z)))
    }
    /// The bottom and the top of the stairs at one end of a ticket hall.
    fn mouth(c: &Course, hall: &Hall, i: usize) -> [Vector3; 2] {
        let (x, top) = (hall.mouths[i], hall.z + hall.mouth_run() - 0.5);
        [hall.place(c, hall.z + 0.3, x, hall.y), hall.place(c, top, x, hall.y + hall.climb() * RISER)]
    }
    fn nearest_mouth(c: &Course, hall: &Hall, e: &Entry) -> usize {
        let far = [0, 1].map(|i| {
            let [_, p] = Self::mouth(c, hall, i);
            (p.x - e.x) * (p.x - e.x) + (p.z - e.z) * (p.z - e.z)
        });
        usize::from(far[1] < far[0])
    }
    /// On the stairs of a station that an exit is nearest to.
    pub fn inside(c: &Course, land: &dyn Land, st: &Platform, e: Option<&Entry>) -> Arrival {
        if let Some(hall) = Self::hall(c, land, st) {
            let [foot, end] = Self::mouth(c, &hall, e.map_or(0, |e| Self::nearest_mouth(c, &hall, e)));
            return Arrival { feet: end, yaw: js::atan2(end.x - foot.x, end.z - foot.z), d: hall.track_d(hall.z), way: Some(vec![foot, end]) };
        }
        if let Some((way, d)) = way_out(c, st) {
            let [foot, end] = way;
            return Arrival { feet: end, yaw: js::atan2(end.x - foot.x, end.z - foot.z), d, way: Some(way.to_vec()) };
        }
        let mut best = None;
        let mut range = f64::INFINITY;
        for r in Self::stairs(c, st).iter() {
            let p = c.place(r.end_d, r.end_x, 0.);
            let far = e.map_or(0., |e| ((p.x - e.x) * (p.x - e.x) + (p.z - e.z) * (p.z - e.z)).sqrt());
            if far < range {
                range = far;
                best = Some(*r);
            }
        }
        let Some(r) = best else {
            let x = st.side * (st.edge + 1.3) * c.layout_sign(st.d);
            return Arrival { feet: place(c, st.d, x, c.line.train.floor), yaw: c.frame(st.d).yaw, d: st.d, way: None };
        };
        let (foot, end) = (place(c, r.d, r.x, r.y), place(c, r.end_d, r.end_x, r.end_y));
        let (dx, dz) = (end.x - foot.x, end.z - foot.z);
        let k = 1.5 / (dx * dx + dz * dz).sqrt();
        let way = Some(vec![foot, end, v3(end.x + dx * k, end.y, end.z + dz * k)]);
        Arrival { feet: end, yaw: js::atan2(dx, dz), d: r.end_d, way }
    }
    fn up(&mut self, c: &Course, land: &dyn Land, around: &impl Terrain, who: &mut Person, built: &impl Fn(usize) -> bool) -> Option<Arrival> {
        let (x, z, feet, wish, stuck) = (who.eye.x, who.eye.z, who.feet, who.wish, who.stuck);
        for st in c.stations.iter().filter(|st| built(st.index)) {
            let upper = Self::hall(c, land, st);
            if let Some(above) = &upper {
                for i in 0..above.mouths.len() {
                    let [foot, p] = Self::mouth(c, above, i);
                    let (dx, dz) = (p.x - foot.x, p.z - foot.z);
                    let run = (dx * dx + dz * dz).sqrt();
                    let (u, v) = (dx / run, dz / run);
                    let on = (x - foot.x) * u + (z - foot.z) * v;
                    let off = (x - foot.x) * v - (z - foot.z) * u;
                    // 어귀 바로 뒤에도 바닥이 있으면 그 벽 너머에 선 사람은 나가는 것이 아니다.
                    let wall = if above.back.is_some() { 0.5 } else { 1. };
                    if on < run * 0.6 || on > run + wall || off.abs() > MOUTH_WIDTH / 2. || wish.0 * u + wish.1 * v < 0.5 {
                        continue;
                    }
                    if feet < foot.y - 0.5 || feet > p.y + 1.5 {
                        continue;
                    }
                    // Back to where one came from, if by the same stairs.
                    let back = |e: &&Entry| e.station == st.stop.name && Self::near(c, st, e) && Self::nearest_mouth(c, above, e) == i;
                    let last = self.last.filter(back);
                    let Some(e) = last.or_else(|| Self::outside(c, st, p, land)) else { continue };
                    self.last = Some(e);
                    return Some(Self::street(e, above.track_d(above.z), land));
                }
            }
            // Halls one can walk all the way through: their stairs lead nowhere else.
            if let Some((way, d)) = way_out(c, st) {
                let last = self.last.filter(|e| e.station == st.stop.name);
                if at_the_shutters(way, [x, feet, z], wish)
                    && let Some(e) = last.or_else(|| Self::outside(c, st, way[1], land))
                {
                    self.last = Some(e);
                    return Some(Self::street(e, d, land));
                }
                continue;
            }
            // 청라국제도시의 옆 통로는 역사의 벽에서 끝난다. 계단에서 멀어 아래의 계단 규칙이 닿지 않는다.
            if let Some((way, d)) = passage_end(c, st)
                && at_the_house(way, [x, feet, z], wish)
                && let Some(e) = self.last.filter(|e| e.station == st.stop.name).or_else(|| Self::outside(c, st, way[1], land))
            {
                self.last = Some(e);
                self.climbed = None;
                return Some(Self::street(e, d, land));
            }
            let stairs = Self::stairs(c, st);
            for r in stairs.iter() {
                // These stairs of the platform lead into the hall.
                if upper.as_ref().is_some_and(|hall| hall.feet().any(|d| (hall.track_d(d) - r.d).abs() < 1.)) {
                    continue;
                }
                let p = place(c, r.end_d, r.end_x, r.end_y);
                if (p.x - x).abs() > 40. || (p.z - z).abs() > 40. {
                    continue;
                }
                let foot = place(c, r.d, r.x, r.y);
                let (dx, dz) = (p.x - foot.x, p.z - foot.z);
                let run = (dx * dx + dz * dz).sqrt();
                let (u, v) = (dx / run, dz / run);
                let on = (x - foot.x) * u + (z - foot.z) * v;
                let off = (x - foot.x) * v - (z - foot.z) * u;
                // Any wall ahead in the hall will do.
                let side = if on > run { 8. } else { r.width / 2. + 0.3 };
                if js::abs(on - run) < 1.5 && off.abs() <= r.width / 2. + 0.3 && wish.0 * u + wish.1 * v > 0.5 {
                    self.climbed = Some((st.index, r.d));
                }
                // 계단참 너머가 마주 보는 에스컬레이터인 계단. 위에 대합실이 없으므로, 어느 쪽으로 올라왔든 반대쪽으로
                // 도로 내려가기 전에 나간다. 거리에서 막 들어온 사람은 올라온 것이 아니므로 그대로 내려간다.
                let mut landing = false;
                let near = on > run - 1.6 && on < run + LANDING + 1.5 && off.abs() < 8. && (feet - p.y).abs() < 1.;
                // 대합실이 땅에 맞지 않아 쓰지 않는 역에서도 그 대합실로 오르는 계단은 하던 대로 둔다.
                let to_hall = || station_hall(c, st).is_some_and(|hall| hall.feet().any(|d| (hall.track_d(d) - r.d).abs() < 1.));
                if !WEB_LOOK && near && turns_back(c, r) && !to_hall() {
                    let heading = wish.0 * u + wish.1 * v;
                    if on < run + 0.1 && heading > 0.5 {
                        self.landing = Some((st.index, r.d, true));
                    } else if on > run + LANDING && heading < -0.5 {
                        self.landing = Some((st.index, r.d, false));
                    }
                    landing = match self.landing {
                        Some((index, d, by_stairs)) if index == st.index && d == r.d => {
                            // 에스컬레이터의 한 줄은 끝 발판에서 머리가 위의 등에 닿는다. 거기서 막혀도 나간다.
                            let end = if stuck >= 0.25 { LANDING + 1.5 } else { LANDING - 0.6 };
                            if by_stairs { heading > 0.5 && on > run + 0.6 } else { heading < -0.5 && on < run + end }
                        }
                        _ => false,
                    };
                }
                if !landing && (on < 0.6 || on > run + longest_hall(c) || off.abs() > side || wish.0 * u + wish.1 * v < 0.5) {
                    continue;
                }
                let level = |on: f64| foot.y + (p.y - foot.y) * js::min(1., on / run);
                // Go on to where the model ends. Many stairs run into a deck,
                // or lie under a lid. Others end in a hall: press against its
                // wall.
                let above = feet - level(on);
                let ahead = |m: f64| (x + u * m, level(on + m) + 0.1, z + v * m);
                // Some stairs go on for a few steps. The street may lie as high.
                let high = if on > run && (feet - land.ground(x, z)).abs() > 1. { 3.6 } else { 1.6 };
                // Down on the ground past the open end of a level way (Gaehwa).
                let out = r.steps == 0. && on > run && above < -0.6 && above > -3.;
                if !out && (above < -0.9 || above > high) {
                    continue;
                }
                let shut = if on + 0.7 < run {
                    let (x, y, z) = ahead(0.7);
                    who.footing(around, x, y, z, 0.7, None).is_none()
                } else {
                    // Past the gates at the end of the island of Terminal 1 the floor goes on
                    // under the dome, with no wall to press against.
                    let gates = c.line.code == "Kp" && st.stop.code == "101" && on > run - 0.3;
                    // A slit behind the last step is no end.
                    gates || landing || on <= run + 0.5 && [0.4, 0.7].map(ahead).into_iter().all(|(x, y, z)| who.brink(around, x, y, z))
                };
                // At Oksu the stairs from both halves of the platform meet in one hall. Somebody
                // who climbs one and walks straight on would go down the other again.
                let facing = !WEB_LOOK
                    && c.line.code.starts_with("Kc")
                    && st.stop.code == "K114"
                    && on > run
                    && self.climbed == Some((st.index, r.d))
                    && stairs.iter().any(|q| {
                        let (low, top) = (place(c, q.d, q.x, q.y), place(c, q.end_d, q.end_x, q.end_y));
                        let (dx, dz) = (low.x - top.x, low.z - top.z);
                        let long = (dx * dx + dz * dz).sqrt();
                        let (u2, v2) = (dx / long, dz / long);
                        let past = (x - top.x) * u2 + (z - top.z) * v2;
                        let aside = (x - top.x) * v2 - (z - top.z) * u2;
                        // The two flights may lie on different halves of the hall.
                        u2 * u + v2 * v > 0.9 && past > -1. && past < 1.5 && aside.abs() < 3.
                    });
                // Time to look around the hall before its wall lets one out.
                if !out && !shut && !facing && stuck < if on > run - 1. { 0.8 } else { 0.25 } {
                    continue;
                }
                let last = self.last.filter(|e| e.station == st.stop.name);
                let Some(e) = last.or_else(|| Self::outside(c, st, p, land)) else { continue };
                self.last = Some(e);
                self.climbed = None;
                self.landing = None;
                return Some(Self::street(e, r.end_d, land));
            }
        }
        None
    }
    /// In front of an exit, looking away from it.
    pub fn street(e: &Entry, d: f64, land: &dyn Land) -> Arrival {
        let (s, c, v) = (js::sin(e.yaw), js::cos(e.yaw), -e.length / 2. - 1.3);
        let (x, z) = (e.x + s * v, e.z + c * v);
        Arrival { feet: v3(x, doorstep(land, e, x, z) + 0.2, z), yaw: e.yaw, d, way: None }
    }
    fn outside(c: &Course, st: &Platform, p: Vector3, land: &dyn Land) -> Option<&'static Entry> {
        let mut best = None;
        let mut range = f64::INFINITY;
        for e in entrances().filter(|e| e.station == st.stop.name && Self::near(c, st, e)) {
            let far = (e.x - p.x) * (e.x - p.x) + (e.z - p.z) * (e.z - p.z);
            if far < range && entrance_levels(land, e).is_some() {
                range = far;
                best = Some(e);
            }
        }
        best
    }
}

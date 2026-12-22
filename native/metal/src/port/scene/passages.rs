//! src/scene/passages.ts
use super::land::Land;
use super::person::{Person, Terrain};
use super::platform_access::{PlatformExit, platform_exits};
use super::subway_entrances::{Entry, entrance_levels, entrances, entrances_near};
use crate::course::{Course, Platform};
use crate::geom::{Vector3, v3};
use crate::js;
use std::sync::Arc;

/// Where someone comes out: feet, facing, and the distance along the track.
/// `way` leads there from the platform. Come out as far along as it is open.
#[derive(Clone, Debug, PartialEq)]
pub struct Arrival {
    pub feet: Vector3,
    pub yaw: f64,
    pub d: f64,
    pub way: Option<[Vector3; 3]>,
}

/// Longest hall behind the end of the stairs.
const HALL: f64 = 24.;
/// Farthest exit of a station. Two pairs of stations share a name.
const REACH: f64 = 500.;

/// The way between the street and the platforms. The model has the mouths of
/// the exits and the stairs from the platforms, but not the halls and
/// corridors between them, so one leads straight to the other.
#[derive(Clone, Debug, Default)]
pub struct Passages {
    last: Option<&'static Entry>,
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
            let from = if who.stuck >= 0.25 && who.wish.0 * s + who.wish.1 * k > 0.5 { -1. } else { js::min(1.9, e.length / 2.) };
            if u.abs() > e.width / 2. || v < from - e.length / 2. || v > e.length / 2. {
                continue;
            }
            let Some([low, high]) = entrance_levels(land, e) else { continue };
            if who.feet < low - 0.5 || who.feet > high + 1.8 {
                continue;
            }
            let Some(st) = c.stations.iter().find(|st| st.stop.name == e.station && built(st.index) && Self::near(c, st, e)) else { continue };
            self.last = Some(e);
            return Some(Self::inside(c, st, Some(e)));
        }
        None
    }
    /// On the stairs of a station that an exit is nearest to.
    pub fn inside(c: &Course, st: &Platform, e: Option<&Entry>) -> Arrival {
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
        let way = Some([foot, end, v3(end.x + dx * k, end.y, end.z + dz * k)]);
        Arrival { feet: end, yaw: js::atan2(dx, dz), d: r.end_d, way }
    }
    fn up(&mut self, c: &Course, land: &dyn Land, around: &impl Terrain, who: &mut Person, built: &impl Fn(usize) -> bool) -> Option<Arrival> {
        let (x, z, feet, wish, stuck) = (who.eye.x, who.eye.z, who.feet, who.wish, who.stuck);
        for st in c.stations.iter().filter(|st| built(st.index)) {
            for r in Self::stairs(c, st).iter() {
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
                if on < 0.6 || on > run + HALL || off.abs() > side || wish.0 * u + wish.1 * v < 0.5 {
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
                if above < -0.9 || above > high {
                    continue;
                }
                let shut = if on + 0.7 < run {
                    let (x, y, z) = ahead(0.7);
                    who.footing(around, x, y, z, 0.7, None).is_none()
                } else {
                    // A slit behind the last step is no end.
                    on <= run + 0.5 && [0.4, 0.7].map(ahead).into_iter().all(|(x, y, z)| who.brink(around, x, y, z))
                };
                // Time to look around the hall before its wall lets one out.
                if !shut && stuck < if on > run - 1. { 0.8 } else { 0.25 } {
                    continue;
                }
                let last = self.last.filter(|e| e.station == st.stop.name);
                let Some(e) = last.or_else(|| Self::outside(c, st, p, land)) else { continue };
                self.last = Some(e);
                return Some(Self::street(e, r.end_d, land));
            }
        }
        None
    }
    /// In front of an exit, looking away from it.
    pub fn street(e: &Entry, d: f64, land: &dyn Land) -> Arrival {
        let (s, c, v) = (js::sin(e.yaw), js::cos(e.yaw), -e.length / 2. - 1.3);
        let (x, z) = (e.x + s * v, e.z + c * v);
        Arrival { feet: v3(x, land.ground(x, z) + 0.2, z), yaw: e.yaw, d, way: None }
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

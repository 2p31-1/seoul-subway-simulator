//! src/scene/concourse.ts
//!
//! The ticket hall above a Seoul underground platform. One plan for every
//! station: stairs, paid area, gates, open area and two exits. The kit of
//! parts is read off photographs. The plan and the sizes are estimates.
//! It is only built for a person on foot. See docs/seoul-concourse.md.
use super::airport_stations::DAYLIGHT;
use super::board_sizes::face_width;
use super::floor_mirror::{Floor, Hole, mirror_lamps};
use super::geometry::*;
use super::gimpo_hall::within_passage;
use super::korean_signs::{is_korail, station_font};
use super::platform_finish::{BOSS_PITCH, CEILING, CEILING_BOSS, CEILING_PITCH, CEILING_SCALE, Clad, Finish, GLOSS_PAVING, GRAIN_PITCH, HALL_GLOW, PAVING, PAVING_PITCH, SCALE_PITCH, SLATE_PAVING, TACTILE_TINT, TILE_WIDTH, Wall, tile_shaft};
use super::signs::{Sheet, Signs};
use super::stations::gate_fence;
use super::stations::globe_lamp::globe;
use super::stations::hall_decks;
use super::stations::hall_garden::{Garden, hall_garden};
use super::stations::hall_fittings::{Overhead, hall_fittings};
use super::stations::hall_stands::{HEAD, hall_bays, hall_free, hall_lanes, hall_plan, hall_stands, plain_halls, small_hall, whole_wall};
use super::stations::inner_floor::{inner_fields, inner_floor};
use super::stations::hall_crown::{COFFER_RISE, Crown, Oval, barrel, coffers, crown_ceiling, crown_oval, hall_crown, in_oval};
use super::stations::hall_rest::{long_strips, spotted_row};
use super::stations::landing::within_room;
use super::stations::neighbour::to_other_line;
use super::stations::platform_form::{GREEN_SIDE, LIFT_WIDTH, escalator};
use super::stations::line34_halls::{above_coves, jinjeop, line_hall, tree_dome};
use super::stations::line56_halls::{leaning_shaft, line56_hall};
use super::stations::nine_ceiling::{Room, Skip, nine_beds, nine_ceiling, nine_clear, nine_column, nine_vault};
use super::stations::floor_hue;
use super::stations::nine_desk::{nine_desk, nine_mural};
use super::stations::fare_machines;
use super::stations::fire_case::{Coat, fire_case};
use super::stations::hall_walls::{Shaft, column_notes, hall_walls};
use super::stations::metro_gates;
use super::stations::metro_kit::extinguisher;
use super::stations::nine_late;
use super::stations::nine_sheet;
use super::stations::nine_wells;
use super::stations::rail_halls::{self, Ends, rail_hall};
use super::stations::bowed_gate;
use super::stations::turnstile::{self, Front};
use super::stations::slat_tile::{slat_shaft, slats};
use super::stations::plastic_seats::{STONE_RADIUS, stone_shaft};
use super::stations::own_halls::{Post, own_ceiling, own_hall};
use super::stations::uline_hall::{in_uline_oval, u_line_adjuster, u_line_floor, u_line_office, u_line_oval, u_line_ring};
use super::stations::bridge_hall::hall_footing;
use super::stations::line34_halls::Way;
use super::stations::line2_halls::{self, FANS_PITCH};
use super::stations::line1_halls::{self, charcoal_boards, slat_ceiling, slat_hall, steel_heads};
use super::stations::line1_roofs::{self, Roof};
use super::subway_entrances::entrances;
use super::way::gap_at;
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::course::{Course, Platform};
use crate::geom::{Color, Shade, Vector3, color, rgb};
use crate::js::{self, PI};
use crate::lines::smoothstep;
use crate::material::{Mat, Material, Surfaces, WEB_LOOK, mat};
use crate::model::Model;
use crate::seoul::line1_boards::board_names;
use crate::seoul::network::platform_number;
use crate::seoul::trunk::Home;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, OnceLock, RwLock};

pub const RISER: f64 = 0.157;
const TREAD: f64 = 0.292;
/// Clear height of the hall.
pub const ROOM: f64 = 2.95;
/// Behind the stairs, from the stairs to the gates, and on to the exits.
const BACK: f64 = 5.;
const PAID: f64 = 8.6;
const FREE: f64 = 17.5;
pub const MOUTH_WIDTH: f64 = 2.8;
const GATE_ARM: Mat = mat("gate-arm");

#[derive(Clone, Copy, Debug)]
pub struct Flight {
    /// Middle of the first tread, and of the stairs across the track.
    pub d: f64,
    pub x: f64,
    pub width: f64,
    /// Treads up to the ceiling of the platform, and up to the hall.
    pub low: f64,
    pub count: f64,
}
/// The ceiling of the platform is left out over the whole of the stairs.
#[derive(Clone, Copy, Debug)]
pub struct Open {
    /// How far the opening goes from both walls.
    pub reach: f64,
    /// Where the way up crosses.
    pub middle: f64,
    /// Height of the ceiling of the platform.
    pub under: f64,
}
/// What the land leaves of a hall.
#[derive(Clone, Copy, Debug)]
struct Fit {
    /// Treads of the exits, as many as fit under the street. -1 where the
    /// hall would break through it.
    climb: f64,
    tall: Option<f64>,
    /// Depth of the ground above the ceiling.
    spare: Option<f64>,
}
#[derive(Clone, Debug, Default)]
pub struct Hall {
    /// Rail-relative height of its floor.
    pub y: f64,
    pub a: f64,
    pub gate: f64,
    pub z: f64,
    pub left: f64,
    pub right: f64,
    pub flights: Vec<Flight>,
    /// The opening above the stairs.
    pub well: [f64; 2],
    /// A second opening behind the landing, over escalators that come up from
    /// the other side.
    pub moving: Option<[f64; 2]>,
    /// The opening above the same flights again, turned round the middle of
    /// the platform: these come up from its other half.
    pub rear: Option<[f64; 2]>,
    pub mouths: [f64; 2],
    /// 반대쪽 끝에서도 계단이 올라오는 대합실에서 그 앞의 개찰구와 끝 벽의 자리. 나가는 어귀는 `z`에 그대로 있고,
    /// 두 어귀 사이가 그 개찰구로 트여 있다.
    pub back: Option<[f64; 2]>,
    pub open: Option<Open>,
    /// The stairs climb outside the hall and end at doors in its back wall.
    pub doors: bool,
    /// It lies under the platforms, where no ground may cross it.
    pub under: bool,
    /// The land has a hole where the hall is (pits.rs).
    pub cut: bool,
    /// Lengths of the left and the right wall with windows, in halls above the
    /// street. No ground lies over those.
    pub windows: Option<[[f64; 2]; 2]>,
    /// Outside the gates the hall is this much higher, up to a second storey.
    pub tall: Option<f64>,
    /// Clear height of the whole hall where it is not the usual one.
    pub high: Option<f64>,
    /// The hall lies towards the start of the line: its own distances run
    /// backwards from this one, and its sides change places.
    pub turn: Option<f64>,
    /// The hall was built on another course: the reference, for a train on the
    /// lane beside it, or the line whose rails this one uses. Its distances are those of that course.
    pub lane: Option<Arc<Home>>,
    /// Unknown until the land has been asked.
    pub(super) fit: OnceLock<Fit>,
}
impl Hall {
    /// A hall over the tracks fits under any street.
    pub fn above(self) -> Self {
        let _ = self.fit.set(Fit { climb: 0., tall: self.tall, spare: None });
        self
    }
    pub fn climb(&self) -> f64 {
        self.fit.get().map_or(0., |f| f.climb)
    }
    /// Extra height outside the gates, where the ground leaves room for it.
    fn rise(&self) -> f64 {
        self.fit.get().map_or(self.tall, |f| f.tall).unwrap_or(0.)
    }
    /// Depth of the ground above the ceiling, where it has been asked.
    fn spare(&self) -> Option<f64> {
        self.fit.get().and_then(|f| f.spare)
    }
    /// Distance along the track of a place in the hall.
    pub fn track_d(&self, d: f64) -> f64 {
        let d = self.turn.map_or(d, |at| 2. * at - d);
        self.lane.as_ref().map_or(d, |lane| lane.back(d, d)[0])
    }
    /// The reverse of `track_d`.
    fn hall_d(&self, d: f64) -> f64 {
        let d = self.lane.as_ref().map_or(d, |lane| lane.reference(d));
        self.turn.map_or(d, |at| 2. * at - d)
    }
    /// For `Batch::turned`.
    pub fn turned(&self) -> Option<[f64; 2]> {
        self.turn.map(|at| [at, self.left + self.right])
    }
    /// `x` to the right of the line as the hall sees it.
    pub fn place(&self, c: &Course, d: f64, x: f64, y: f64) -> Vector3 {
        let c = self.lane.as_ref().map_or(c, |lane| &lane.course);
        let turn = self.turned();
        coord(&turned_frame(c, turn, d), x * turned_sign(c, turn, d), y)
    }
    /// Sides of the openings in the floor, in order.
    pub fn holes(&self) -> Vec<[f64; 2]> {
        if let Some(open) = self.open {
            return vec![[self.left, self.left + open.reach], [self.right - open.reach, self.right]];
        }
        // Stairs against a wall end there.
        let side = |f: &Flight| [js::max(self.left, f.x - f.width / 2. - 0.11), js::min(self.right, f.x + f.width / 2. + 0.11)];
        let mut holes: Vec<_> = self.flights.iter().map(side).collect();
        js::sort_by(&mut holes, |p, q| p[0] - q[0]);
        holes
    }
    /// The openings in the floor along the hall.
    pub(super) fn wells(&self) -> impl Iterator<Item = [f64; 2]> {
        [self.well].into_iter().chain(self.moving).chain(self.rear)
    }
    /// 그 가운데 대합실의 바닥에 실제로 난 구멍. 끝 벽의 문으로 드는 계단의 것은 길이가 없다.
    fn openings(&self) -> impl Iterator<Item = [f64; 2]> {
        self.wells().filter(move |[u, v]| !self.doors || v > u)
    }
    /// 벽 `side`(0 왼쪽, 1 오른쪽)에 기대어 `d`의 앞뒤로 `half`씩 차지하는 깊은 물건이 그 벽을 따라 난 계단의
    /// 구멍이나 바로 그 꼭대기에 서는지. 벽에 거는 얇은 판은 묻지 않는다.
    pub(super) fn over_stairs(&self, d: f64, half: f64, side: usize) -> bool {
        // 가장 깊은 물건, 난간 쪽과 사람이 나오는 쪽에 비워 둘 길이.
        const DEEP: f64 = 0.9;
        const BACK: f64 = 0.2;
        const HEAD: f64 = 0.3;
        if WEB_LOOK {
            return false;
        }
        let beside = self.holes().iter().any(|&[l, r]| if side == 0 { l - self.left < DEEP } else { self.right - r < DEEP });
        // 첫 구멍은 앞으로, 나머지는 뒤로 나온다.
        beside && self.wells().enumerate().filter(|(_, [u, v])| v > u).any(|(i, [u, v])| {
            let [from, to] = if i == 0 { [u - BACK, v + HEAD] } else { [u - HEAD, v + BACK] };
            d + half > from && d - half < to
        })
    }
    /// Where the flights that lead up into it start.
    pub fn feet(&self) -> impl Iterator<Item = f64> {
        let back = self.rear.map(|rear| rear[0] + self.well[1]).or(self.back.map(|[_, end]| self.a + end));
        self.flights.iter().flat_map(move |f| [Some(f.d), back.map(|sum| sum - f.d)]).flatten()
    }
    /// The same flights lead up from the other half of the platform round
    /// `middle` as well.
    pub fn both_ways(mut self, middle: f64) -> Self {
        let [from, to] = self.well.map(|d| 2. * middle - d);
        self.rear = Some([to, from]);
        self.a = to - BACK;
        self
    }
    /// 같은 계단이 `middle`의 건너편에서도 마주 보며 올라온다. 두 계단의 꼭대기가 서로 보고, 개찰구는 둘째 구멍의
    /// 바로 밖에 선다. 하남시청(42813, 44438), 산곡(44406, 31913), 삼산체육관(41895, 31209), 마두(42037, 42038)에서
    /// 개찰구 곁의 두 옆벽에 그 구멍이 보인다. 구멍에서 개찰구까지의 거리는 추정이다. 마두의 개찰구는 실제로는 그
    /// 구멍의 안쪽 끝 곁에 선다.
    pub fn heads_together(mut self, middle: f64) -> Self {
        const PAST: f64 = 3.4;
        let [far, near] = self.well.map(|d| 2. * middle - d);
        self.rear = Some([near, far]);
        let on = far + PAST - self.gate;
        self.gate += on;
        self.z += on;
        self
    }
    /// 둘째 구멍이 첫 구멍보다 개찰구에 가까울 때 그 구멍. `both_ways`의 구멍은 뒤에 있다.
    pub fn opposite(&self) -> Option<[f64; 2]> {
        self.rear.filter(|rear| rear[0] > self.well[1])
    }
    /// 마주 보는 두 계단의 가운데.
    pub fn middle(&self) -> Option<f64> {
        self.opposite().map(|[near, _]| (self.well[1] + near) / 2.)
    }
    /// 그 둘째 계단의 꼭대기와 발치.
    pub fn opposite_flight(&self) -> Option<[f64; 2]> {
        let Flight { d, count, .. } = *self.flights.first()?;
        self.middle().map(|middle| [2. * middle - d - count * TREAD, 2. * middle - d])
    }
    /// 승강장 천장의 구멍들.
    pub fn overhead(&self) -> impl Iterator<Item = [f64; 2]> {
        [self.well].into_iter().chain(self.opposite())
    }
    /// Where the higher part starts, clear of the signs over the gates.
    fn loft(&self) -> f64 {
        self.gate + 3.4
    }
    fn measure(&self, c: &Course, ground: impl Fn(f64, f64) -> f64) -> Fit {
        let Self { a, z, left, right, .. } = *self;
        let cover = |d: f64, x: f64| {
            let p = self.place(c, d, x, self.y);
            ground(p.x, p.z) - p.y
        };
        if self.under {
            let free = |over: f64| over < -0.05 || over > ROOM + 0.05;
            let fits = [0., 0.25, 0.5, 0.75, 1.]
                .into_iter()
                .all(|t| [left, (left + right) / 2., right].into_iter().all(|x| self.cut || free(cover(a + (z + 1.7 - a) * t, x))));
            return Fit { climb: if fits { 0. } else { -1. }, tall: self.tall, spare: None };
        }
        let (mut least, mut exits, mut upper) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
        for i in js::range_to(0., 6.) {
            for x in [left, (left + right) / 2., right] {
                least = js::min(least, cover(a + (z - a) * i / 6., x));
            }
        }
        // A second storey needs its own cover, or the plain ceiling goes on.
        if self.tall.is_some() {
            let loft = self.loft();
            for i in js::range_to(0., 4.) {
                for x in [left, right] {
                    upper = js::min(upper, cover(loft - LEDGE + (z - loft + LEDGE) * i / 4., x));
                }
            }
        }
        let low = upper < ROOM + self.tall.unwrap_or(0.) + 0.45;
        for x in self.mouths {
            exits = js::min(exits, cover(z + 5., x));
        }
        // An unknown height counts as too low.
        let clear = exits > ROOM + 0.45;
        let climb = if least < ROOM + 0.45 || !clear { -1. } else { js::min(13., js::floor((exits - 2.95) / RISER)) };
        Fit { climb, tall: self.tall.filter(|_| !low), spare: Some(least - ROOM) }
    }
    /// Whether the hall lies under the street all along.
    pub fn buried(&self, c: &Course, ground: impl Fn(f64, f64) -> f64) -> bool {
        self.fit.get_or_init(|| self.measure(c, ground)).climb >= 0.
    }
    /// The treads of its exits if `free` metres of floor lay outside the gates.
    #[cfg(test)]
    pub(crate) fn climb_with(&self, c: &Course, free: Option<f64>, ground: impl Fn(f64, f64) -> f64) -> f64 {
        let z = free.map_or(self.z, |free| self.gate + free);
        let hall = Hall { z, fit: OnceLock::new(), ..self.clone() };
        hall.measure(c, ground).climb
    }
    /// The same hall without the part behind that `both_ways` added.
    #[cfg(test)]
    pub(crate) fn ahead_only(&self) -> Self {
        Self { a: self.well[0] - BACK, rear: None, fit: OnceLock::new(), ..self.clone() }
    }
    /// Length of the stairs of an exit, with the landing behind them.
    pub fn mouth_run(&self) -> f64 {
        0.6 + self.climb() * 0.3 + 1.1
    }
    /// 바닥이 끝나는 자리. 반대쪽 개찰구 안까지 친다.
    pub fn end(&self) -> f64 {
        self.back.map_or(self.z, |[_, end]| end)
    }
    /// 어귀 뒤에서 반대쪽 개찰구 앞의 바닥이 양옆으로 넓어지는 자리.
    pub fn behind(&self) -> f64 {
        self.z + self.mouth_run() + BEHIND
    }
}
/// Clear width and height of the doors at the top of outside stairs.
pub fn door_span(f: &Flight) -> [f64; 2] {
    [f.x - f.width / 2., f.x + f.width / 2.]
}
pub const DOOR_HEAD: f64 = 2.46;
/// 나가는 어귀의 벽과 그 뒤 바닥 쪽 벽 사이의 두께.
pub const BEHIND: f64 = 0.06;

/// By platform index: the web keys a `WeakMap` with the platform object.
#[derive(Default)]
struct Halls(RwLock<HashMap<usize, Arc<Hall>>>);
fn halls(c: &Course) -> Arc<Halls> {
    c.memo.get(Halls::default)
}
pub fn station_hall(c: &Course, st: &Platform) -> Option<Arc<Hall>> {
    halls(c).0.read().unwrap().get(&st.index).cloned()
}
/// 1 for an eye well inside the hall of a station or a room without gates, 0
/// outside them.
pub fn within_hall(c: &Course, st: &Platform, eye: Vector3, at: f64) -> f64 {
    js::max(js::max(within_plan(c, st, eye, at), within_room(c, eye)), within_passage(c, st, eye))
}
/// It fades over the last three metres before the doors and over the top of the
/// stairs.
fn within_plan(c: &Course, st: &Platform, eye: Vector3, at: f64) -> f64 {
    let Some(hall) = station_hall(c, st) else { return 0. };
    // The plan of a hall seen from the lane beside it is that of the reference.
    let (c, at) = hall.lane.as_ref().map_or((c, at), |lane| (&*lane.course, lane.reference(at)));
    let p = c.frame(at);
    let [u, v] = [eye.x - p.x, eye.z - p.z];
    let d = at + u * p.dx + v * p.dz;
    let d = hall.turn.map_or(d, |at| 2. * at - d);
    let x = p.flat(v * p.dx - u * p.dz) * c.layout_sign(at);
    let up = eye.y - p.y - hall.y;
    if x < hall.left || x > hall.right || up > 6.4 {
        return 0.;
    }
    smoothstep(0., 3., js::min(d - hall.a, hall.end() - d)) * smoothstep(-0.6, 1., up)
}
/// The track beside an eye inside the hall of a station, raised to the floor there.
pub fn hall_level(c: &Course, st: &Platform, eye: Vector3, at: f64) -> Option<crate::course::Frame> {
    if within_plan(c, st, eye, at) < 0.5 {
        return None;
    }
    let hall = station_hall(c, st)?;
    let (c, at) = hall.lane.as_ref().map_or((c, at), |lane| (&*lane.course, lane.reference(at)));
    let mut p = c.frame(at);
    p.y += hall.y;
    Some(p)
}
/// Whether the hall of a station lies over or under this point of the track.
pub fn along_hall(c: &Course, st: &Platform, at: f64) -> bool {
    station_hall(c, st).is_some_and(|hall| {
        let d = hall.hall_d(at);
        d > hall.a && d < hall.end()
    })
}

/// Treads from the platform to its ceiling, and to the hall above that.
pub fn flight(d: f64, x: f64, width: f64, rise: f64) -> Flight {
    let low = js::ceil(rise / RISER);
    Flight {
        d,
        x,
        width,
        low,
        count: low + 3.,
    }
}
pub fn keep_hall(c: &Course, st: &Platform, hall: Hall) -> Arc<Hall> {
    let hall = Arc::new(hall);
    halls(c).0.write().unwrap().insert(st.index, hall.clone());
    hall
}
/// The opening of a bank of stairs with escalators behind the landing.
#[derive(Clone, Copy, Debug)]
pub struct Bank {
    pub from: f64,
    pub moving: [f64; 2],
}
#[allow(clippy::too_many_arguments)]
pub fn plan_hall(
    c: &Course, st: &Platform, f: f64, ceiling: f64, left: f64, right: f64, flights: Vec<Flight>, bank: Option<Bank>, tall: Option<f64>,
) -> Arc<Hall> {
    keep_hall(c, st, hall_over(c, st, f, ceiling, left, right, flights, bank, tall))
}
#[allow(clippy::too_many_arguments)]
pub fn hall_over(
    c: &Course, st: &Platform, f: f64, ceiling: f64, left: f64, right: f64, flights: Vec<Flight>, bank: Option<Bank>, tall: Option<f64>,
) -> Hall {
    let Flight { d, count, .. } = flights[0];
    let moving = bank.map(|b| b.moving);
    let end = d + (count - 0.5) * TREAD;
    // Keep two metres and more over the lower treads.
    let start = bank.map_or_else(|| d + js::max(0., (ceiling - f - 2.9) / RISER) * TREAD, |b| b.from);
    let gate = moving.map_or(end, |m| m[1]) + PAID;
    let off = js::min(4.1, (right - left) * 0.24);
    let mid = (left + right) / 2.;
    let (code, id) = (&*c.line.code, &*st.stop.code);
    // Parts of some halls count on the usual length.
    let whole = tall.is_some()
        || matches!(code.get(..2), Some("K9" | "Ke" | "Km" | "Kl"))
        || paint(code, id).is_some_and(|p| p.crown.is_some() || p.garden.is_some() || p.gallery.is_some() || p.atrium.is_some() || p.arch.is_some());
    let exits = (!whole).then(|| exit_count(c, st, &exit_numbers(c, st)));
    Hall {
        y: f + count * RISER,
        a: start - BACK,
        gate,
        z: gate + hall_free(code, id, exits, FREE),
        left,
        right,
        flights,
        well: [start, end],
        moving,
        mouths: [mid - off, mid + off],
        tall,
        ..Hall::default()
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Pattern {
    /// Cross bands.
    #[default]
    Cross,
    /// Bands both ways.
    Grid,
    /// A chequerboard.
    Check,
    /// Small groups of dark slabs far apart.
    Patch,
    /// Short dark dashes.
    Dash,
    /// Longer dark strips that lie both ways.
    Strips,
    /// Slim dark slabs across the hall, far apart.
    Splints,
    /// Loose dark stones.
    Scatter,
    /// Broad bands that wind across each other.
    Curve,
    /// One line along the hall.
    Line,
    /// Long dashes far apart.
    Strew,
    /// Narrow lines across.
    Rungs,
    /// Long slabs far apart.
    Slabs,
    /// A close net of narrow dark lines.
    Net,
    /// Single large dark slabs far apart.
    Blocks,
    /// The same with every other slab in brown.
    Motley,
    /// Grey bands both ways with small black stones where they meet.
    Lattice,
    /// Small dark stones at the corners of plain slabs.
    Studs,
    /// Pale lines both ways with a small dark stone where they meet.
    Knots,
    /// Grey bands across that start from either wall in turn.
    Steps,
    /// Narrow strips that lie along the hall.
    Streaks,
    /// No inlay at all.
    Plain,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Lights {
    /// Square panels.
    Panel,
    /// Tubes along the hall.
    Along,
    /// Unbroken rows of them.
    Line,
    /// Unbroken rows across the hall.
    Strip,
    /// Downlights.
    Spot,
}
/// Fare gates where they differ from those of the operator.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Gates {
    Arms,
    /// Arms of bare steel, on Korail beside a wide gate under a blue rail.
    Bars,
    Steel,
    /// Those of Korail.
    Blue,
    /// Slim steel housings with lit flaps in the colour of the line.
    Flap,
}
/// An upper floor that looks down into the high part over a railing.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Gallery {
    Glass,
    Bars,
}
/// Shape of the columns where they differ from the platform's.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Column {
    Round,
    Square,
    None,
}
/// Dark stone let into the floor round the columns.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Pad {
    Square,
    Round,
    /// A frame round the foot, clear of it: Hwajeong (31095).
    Frame,
}
/// Depth of the upper floor behind its railing.
const LEDGE: f64 = 3.4;
/// Between the columns of the usual halls.
const BAY: f64 = 5.2;
/// 간석의 둥근 쇠기둥 반지름, 굵은 것과 가는 것. 29167의 사람 키(1.7 m로 봄)로 어림했다.
pub const STEEL_SHAFTS: [f64; 2] = [0.34, 0.23];
/// Repeat of the veined slabs in metres.
const MARBLE_PITCH: f64 = 2.4;
/// Lines whose halls are not laid out one by one.
fn hall_metro(route: &str) -> bool {
    !matches!(route.get(..2), Some("K9" | "Ke" | "Km"))
}
#[derive(Clone, Copy, Default, Deserialize)]
#[serde(default)]
struct Paints {
    pattern: Pattern,
    lights: Option<Lights>,
    /// A round bench hugs a column.
    bench: bool,
    /// Matt tiles of 0.4 m instead of polished slabs.
    tiled: bool,
    /// Veined marble on the floor and the foot of the walls and columns:
    /// Daerim (51165, 52102, 52122).
    marbled: bool,
    tall: Option<f64>,
    column: Option<Column>,
    /// Facing of the columns.
    shell: Option<Clad>,
    /// The columns do not take on the darker lower part of the wall.
    clean: bool,
    /// Radius of the columns in metres.
    girth: Option<f64>,
    pad: Option<Pad>,
    /// Height of the stone along the foot of the walls.
    #[serde(rename = "dadoTop")]
    dado_top: Option<f64>,
    /// Deep pyramids in a concrete ceiling.
    coffer: bool,
    /// The staff room has glass doors in steel frames.
    pane: bool,
    /// Ceiling panels pressed with rings.
    boss: bool,
    /// Ceiling of thin glossy sheets pressed with small waves (30864, 29167, 35792).
    scale: bool,
    /// Height of a barrel over the open area between the columns.
    arch: Option<f64>,
    /// One large feature in the ceiling of the open area.
    crown: Option<Crown>,
    gates: Option<Gates>,
    /// Large wall panels where the platform has tiles.
    cladding: Option<Wall>,
    gallery: Option<Gallery>,
    /// Number of narrow fare gates at most.
    lanes: Option<f64>,
    /// 개찰구가 가운데 기둥의 양쪽으로 갈리는 역.
    split: Option<Split>,
    /// Heights of the coloured collar of the columns.
    reach: Option<[f64; 2]>,
    /// Rise of a vault over the paid side.
    rise: Option<f64>,
    /// Upright lamps on the screen behind the stairs.
    bars: Option<f64>,
    /// Radius of columns much thicker than those of the platform.
    stout: Option<f64>,
    /// Height of the walls under a glazed vault over the way out.
    atrium: Option<f64>,
    /// Gates with three arms and red ends.
    turn: bool,
    /// Shafts with eight sides.
    eight: bool,
    /// Side of dark stones let into the floor, in metres.
    spot: Option<f64>,
    /// Length of long strips in the floor, for `Pattern::Strew`.
    strew: Option<f64>,
    /// Round lamps on the columns.
    globe: bool,
    #[serde(skip)]
    garden: Option<Garden>,
    #[serde(skip)]
    shades: Shades,
    /// Hoops round every column: height above the floor, depth and colour.
    #[serde(skip)]
    hoops: &'static [(f64, f64, u32)],
    /// Coloured fields of the ceiling, from and to as shares of the width.
    #[serde(skip)]
    fields: &'static [(f64, f64, u32)],
    /// No booth stands beside the gates.
    #[serde(skip)]
    open: bool,
    /// No coloured stripe along the walls.
    #[serde(skip)]
    bare: bool,
    /// Broad shafts that lean out to the walls, see line56_halls.rs.
    #[serde(skip)]
    leaning: bool,
    /// 개찰구 안쪽과 바로 바깥의 기둥은 가운데에 한 줄로 선다. 하남시청은 안쪽에만 있다(`columns`).
    #[serde(skip)]
    spine: bool,
}
/// 가운데 기둥의 양쪽으로 갈린 개찰구. 넓은 칸은 오른쪽 무리의 바깥 끝에 있다.
#[derive(Clone, Copy, Debug, Deserialize)]
struct Split {
    /// 왼쪽과 오른쪽 무리의 좁은 칸.
    left: f64,
    right: f64,
    /// 두 무리 사이의 틈.
    gap: f64,
}
#[derive(Clone, Copy, Default)]
struct Shades {
    wall: Option<u32>,
    floor: Option<u32>,
    inlay: Option<u32>,
    post: Option<u32>,
    /// Every other column.
    mate: Option<u32>,
    stripe: Option<u32>,
    ceiling: Option<u32>,
    booth: Option<u32>,
    door: Option<u32>,
    /// Stone along the foot of the walls and columns.
    dado: Option<u32>,
    /// Tall panel beside the way down.
    guide: Option<u32>,
    /// Sill of a square ticket office.
    counter: Option<u32>,
    /// Frames of the windows.
    frame: Option<u32>,
    /// Columns dressed as trees.
    tree: Option<u32>,
    /// Coloured bands across the ceiling through the rows of columns.
    lattice: Option<u32>,
    crown: Option<u32>,
    /// Dark ground of the hanging boards.
    board: Option<u32>,
    /// Ground of the boards to the way out.
    way: Option<u32>,
    /// Tops of the fare gates.
    lid: Option<u32>,
    /// Metal foot of the columns.
    foot: Option<u32>,
    /// Collar of the columns.
    cap: Option<u32>,
    /// Screen behind the stairs, under a vault.
    screen: Option<u32>,
    /// Board over the gates, where it has its own colour.
    over: Option<u32>,
    /// Glass beside the gates.
    rail: Option<u32>,
    /// Ticket machines.
    machine: Option<u32>,
    /// A zigzag round the columns.
    wave: Option<u32>,
    /// Stone columns with eight sides by the exits.
    far: Option<u32>,
    /// Every other upright tile of a belt round the walls and columns.
    staves: Option<u32>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Row<'a> {
    route: &'a str,
    ids: Vec<&'a str>,
    band: Option<&'a str>,
    #[serde(flatten)]
    paint: Paints,
    wall: Option<&'a str>,
    floor: Option<&'a str>,
    inlay: Option<&'a str>,
    post: Option<&'a str>,
    mate: Option<&'a str>,
    stripe: Option<&'a str>,
    ceiling: Option<&'a str>,
    booth: Option<&'a str>,
    door: Option<&'a str>,
    dado: Option<&'a str>,
    guide: Option<&'a str>,
    counter: Option<&'a str>,
    frame: Option<&'a str>,
    tree: Option<&'a str>,
    board: Option<&'a str>,
    way: Option<&'a str>,
    lid: Option<&'a str>,
    foot: Option<&'a str>,
    cap: Option<&'a str>,
    screen: Option<&'a str>,
    over: Option<&'a str>,
    rail: Option<&'a str>,
    machine: Option<&'a str>,
    wave: Option<&'a str>,
    far: Option<&'a str>,
    garden: Option<&'a str>,
    #[serde(default)]
    hoops: Vec<(f64, f64, &'a str)>,
    #[serde(default)]
    fields: Vec<(f64, f64, &'a str)>,
    staves: Option<&'a str>,
    lattice: Option<&'a str>,
    crown_color: Option<&'a str>,
}
static PAINTS: LazyLock<HashMap<(&str, &str), Paints>> = LazyLock::new(|| {
    let rows: Vec<Row<'static>> = serde_json::from_str(include_str!("../data/concourse.json")).unwrap();
    let color = |s: Option<&str>| s.and_then(|s| s.strip_prefix('#')).map(|s| u32::from_str_radix(s, 16).unwrap());
    let mut paints = HashMap::new();
    for row in rows {
        let shades = Shades {
            wall: color(row.wall),
            floor: color(row.floor),
            inlay: color(row.inlay),
            post: color(row.post),
            mate: color(row.mate),
            stripe: color(row.stripe),
            ceiling: color(row.ceiling),
            booth: color(row.booth),
            door: color(row.door),
            dado: color(row.dado),
            guide: color(row.guide),
            counter: color(row.counter),
            frame: color(row.frame),
            tree: color(row.tree),
            lattice: color(row.lattice),
            crown: color(row.crown_color),
            board: color(row.board),
            way: color(row.way),
            lid: color(row.lid),
            foot: color(row.foot),
            cap: color(row.cap),
            screen: color(row.screen),
            over: color(row.over),
            rail: color(row.rail),
            machine: color(row.machine),
            wave: color(row.wave),
            far: color(row.far),
            staves: color(row.staves),
        };
        let triples = |list: &[(f64, f64, &str)]| -> &'static [(f64, f64, u32)] {
            list.iter().map(|&(at, deep, c)| (at, deep, color(Some(c)).unwrap())).collect::<Vec<_>>().leak()
        };
        let (hoops, fields) = (triples(&row.hoops), triples(&row.fields));
        let garden = row.garden.map(|kind| if kind == "basin" { Garden::Basin } else { Garden::Curb });
        let paint = Paints { shades, hoops, fields, garden, open: row.booth == Some("none"), bare: row.band == Some("none"), ..row.paint };
        for id in row.ids {
            paints.insert((row.route, id), paint);
        }
    }
    paints
});
/// Foot and head of the belt of upright tiles over the floor, by photograph 25811.
const STAVES: [f64; 2] = [1.15, 2.05];
/// Open joints of columns clad in large panels.
const PANEL_JOINTS: &[(f64, f64, u32)] = &[(0.75, 0.014, 0x77787a), (1.48, 0.014, 0x77787a), (2.21, 0.014, 0x77787a)];
/// Lines that share a prefix share a row, as `K5` and `K5M`.
fn paint(route: &str, id: &str) -> Option<Paints> {
    let line = route.get(..2).unwrap_or(route);
    // No row of the file holds the EverLine, as only the app has its halls.
    if line == "Kk" && !WEB_LOOK {
        return Some(everline_paint(id));
    }
    let mut paint = PAINTS.get(&(line, id)).copied()?;
    // Only the app has these. The rows of the file are compared with the web.
    if !crate::material::WEB_LOOK {
        match (line, id) {
            // Sinnae: windows in brown frames. 32847.
            ("Kf", "P122") => paint.shades.frame = Some(0x8b6b50),
            // Gimpo Airport: pale blue walls, sea green bands between cream panels. 31363, 36885.
            ("K5", "512") => {
                paint.leaning = true;
                paint.shades.wall = Some(0xc2d8d8);
                paint.shades.lattice = Some(0xa9c2bc);
                paint.shades.floor = Some(0xa39d95);
                // A blue band at the foot. 36879, 36884, 36886.
                paint.shades.dado = Some(0x5f9fb5);
                paint.dado_top = Some(0.5);
                paint.clean = true;
            }
            // Noksapyeong: a glass dome over floors with glass railings, green
            // glass walls and coppery columns. 20892, 20894, 25805.
            ("K6", "629") => {
                paint.tall = Some(3.);
                paint.crown = Some(Crown::Eye);
                paint.gallery = Some(Gallery::Glass);
                paint.cladding = Some(Wall::Panel);
                paint.shell = Some(Clad::Steel);
                paint.girth = Some(0.6);
                paint.shades.wall = Some(0xa3bdab);
                paint.shades.post = Some(0xb87a50);
                paint.shades.crown = Some(0xcfcabd);
            }
            // Incheon Gajwa: a white oval strewn with small lamps. 19333, 35499, 40651.
            ("Kb", "I215") => {
                paint.crown = Some(Crown::Dots);
                paint.shades.crown = Some(0xe9e9e6);
            }
            // Seokbawi Market: small lamps in an oval, on one photograph. 30685.
            ("Kb", "I220") => {
                paint.crown = Some(Crown::Dots);
                paint.shades.crown = Some(0xe9e9e6);
            }
            // Incheon Grand Park: round columns. 18892, 25596, 26180.
            ("Kb", "I226") => paint.column = Some(Column::Round),
            // Gaehwasan: salmon tiles at the foot of the walls. 38136, 38138, 38143.
            ("K5", "511") => {
                paint.shades.dado = Some(0xc79a80);
                paint.dado_top = Some(0.6);
                paint.clean = true;
            }
            // Mokdong: its benches stand clear of the columns, see k5_west.rs. 35237, 30272.
            ("K5", "520") => paint.bench = false,
            // Songjeong: plain granite. The yellow is the tactile path. 29842, 29843, 35014.
            ("K5", "513") => paint.pattern = Pattern::Plain,
            // Yangpyeong: the pale blue tiles of the platform. 25291, 29825, 35004.
            ("K5", "522") => paint.shades.wall = Some(0xc9d3d3),
            // Gongdeok: pale lemon tiles. 24297, 24298.
            ("K5", "529") => paint.shades.wall = Some(0xe2dfb4),
            // Gunja: mint tiles, plain grey granite. 25986 and 21397, 21398.
            ("K5", "544") => {
                paint.pattern = Pattern::Plain;
                paint.shades.wall = Some(0xbdd0cb);
            }
            // Achasan: brown slabs in the grey floor. 29668, 34909, 34910, 34912.
            ("K5", "545") => {
                paint.pattern = Pattern::Blocks;
                paint.shades.inlay = Some(0xa58b78);
            }
            // Gubeundari: cream tiles. 30409, 32638, 35318.
            ("K5", "550") => paint.shades.wall = Some(0xdcdcc4),
            // Itaewon: thin grey bands. The yellow is the tactile path. 26817, 30320.
            ("K6", "630") => paint.shades.inlay = Some(0x7d7a76),
            // Gil-dong: round white columns in steel up to a man's height. 18885, 19874, 30413.
            ("K5", "549") => {
                paint.column = Some(Column::Round);
                paint.hoops = &[(0.97, 1.66, 0x9a9c9b), (1.82, 0.04, 0x6f7375)];
            }
            // Hanam Geomdansan: a blue sky strewn with round lamps, a round bench hugs
            // a column. 42581, 45721, 45724, 45734, 46723.
            ("K5", "558") => {
                paint.crown = Some(Crown::Dots);
                paint.shades.crown = Some(0x4f87ad);
                paint.bench = true;
            }
            // Olympic Park: a bright green band at the foot of the walls. 35303, 39792, 39793.
            ("K5", "P550") => {
                paint.shades.dado = Some(0x86a035);
                paint.dado_top = Some(0.42);
                paint.clean = true;
            }
            // Ogeum: a flat barrel over the way to the gates. 41625, 41626, 41627.
            ("K5", "P552") => paint.arch = Some(0.9),
            // Macheon: open to a storey with glass railings above. 30377, 39736, 46762.
            ("K5", "P555") => {
                paint.tall = Some(3.);
                paint.gallery = Some(Gallery::Glass);
            }
            // Gwanghwamun: white panels with three open joints. 27884, 30064.
            ("K5", "533") => {
                paint.shell = Some(Clad::Panel);
                paint.hoops = PANEL_JOINTS;
            }
            // Hangangjin: yellow enamel panels with thin dark joints. 18546, 25389.
            ("K6", "631") => {
                paint.shell = Some(Clad::Panel);
                paint.hoops = &[(0.62, 0.016, 0x3d3626), (1.5, 0.016, 0x3d3626), (2.38, 0.016, 0x3d3626)];
            }
            // Gangdong: grey granite under beige boards, columns as on the
            // platform, no dark bands. 29412, 29413.
            ("K5", "548") => {
                paint.pattern = Pattern::Plain;
                paint.shades.floor = Some(0xc0b4a8);
                paint.shades.ceiling = Some(0xd6bd9f);
            }
            // Daehwa: yellow tiles round the shafts, single black and brown slabs in
            // the floor. 30277, 32463, 39412, 39416, 39418. See k3_survey.rs.
            ("K3", "309") => {
                paint.shell = Some(Clad::Tile);
                paint.pattern = Pattern::Motley;
                paint.shades.stripe = None;
                paint.shades.inlay = Some(0x34322f);
            }
            // Juyeop: brown hoops at the head and the foot, a round recess with
            // stained glass. 24087, 36412, 42355 and 24085, 29334, 42362.
            ("K3", "310") => {
                paint.shell = Some(Clad::Tile);
                paint.hoops = &[(0.4, 0.2, 0xa8663f), (2.6, 0.2, 0xa8663f)];
                paint.crown = Some(Crown::Well);
                paint.shades.crown = Some(0x232427);
                paint.shades.stripe = None;
            }
            // Jeongbalsan and Baekseok: grooved sheets. 24405, 36386, 36394, 36398
            // and 31098, 31100, 36364.
            ("K3", "311") => paint.cladding = Some(Wall::Ribbed),
            ("K3", "313") => {
                paint.cladding = Some(Wall::Ribbed);
                paint.shell = Some(Clad::Panel);
                paint.column = Some(Column::Round);
            }
            // Madu: hoops at the head and the foot, dark stone round the columns.
            // 42042, 42043, 36380 and 36377, 36381, 36383. 개찰구의 안팎에서 기둥은 가운데에 한 줄이고 개찰구가 그
            // 양쪽으로 갈린다(42037, 42038, 42042, 42044). 더 바깥은 여러 줄이다(29329, 42041).
            ("K3", "312") => {
                paint.spine = true;
                paint.shell = Some(Clad::Tile);
                paint.hoops = &[(0.4, 0.2, 0xa5553c), (2.6, 0.2, 0xa5553c)];
                paint.pad = Some(Pad::Square);
                paint.shades.stripe = None;
            }
            // Daegok and Wondang: pale tiles and square columns. 31381, 36910, 42313
            // and 29319, 31089, 36335.
            ("K3", "314") => {
                paint.cladding = Some(Wall::Upright);
                paint.shell = Some(Clad::Tile);
                paint.column = Some(Column::Square);
                paint.shades.wall = Some(0xdfdccd);
                paint.shades.post = Some(0xdfdccd);
            }
            ("K3", "316") => {
                paint.cladding = Some(Wall::Square);
                paint.shell = Some(Clad::Tile);
                paint.column = Some(Column::Square);
                paint.shades.wall = Some(0xe1dcce);
                paint.shades.post = Some(0xe1dcce);
            }
            // Hwajeong: dark stone and a bench round the columns, large black slabs.
            // 29322, 36350, 36354 and 31095, 36348, 36356.
            ("K3", "315") => {
                paint.shell = Some(Clad::Tile);
                paint.pad = Some(Pad::Square);
                paint.pattern = Pattern::Blocks;
                paint.bench = true;
            }
            // Wonheung: white panels round the shafts. 4384, 24957, 34720, 36284.
            ("K3", "317") => {
                paint.shell = Some(Clad::Panel);
                paint.column = Some(Column::Round);
            }
            // Samsong: grooved sheets, dark stone round the columns, reddish slabs
            // here and there. 31066, 33217, 36264, 36268 and 29306, 34716, 36265.
            ("K3", "318") => {
                paint.cladding = Some(Wall::Ribbed);
                paint.pad = Some(Pad::Square);
                paint.pattern = Pattern::Motley;
            }
            // Jichuk: cream brick. 25532, 30285, 33870, 39452, 39454, 54018.
            ("K3", "319") => {
                paint.cladding = Some(Wall::Brick);
                paint.shades.wall = Some(0xe0d6bc);
            }
            // Gupabal: brown brick with cream figures, square columns in white
            // panels. 36955, 36961, 36962, 53928 and 31418, 36957, 36959, 36960.
            ("K3", "320") => {
                paint.cladding = Some(Wall::Brick);
                paint.column = Some(Column::Square);
                paint.hoops = PANEL_JOINTS;
                paint.shades.wall = Some(0x93694f);
            }
            // Yeonsinnae: round white shafts. 3328, 24330, 24335.
            ("K3", "321") => {
                paint.shell = Some(Clad::Panel);
                paint.column = Some(Column::Round);
            }
            // Bulgwang: orange tiles on edge round the shafts. 41555, 41556.
            ("K3", "322") => {
                paint.cladding = Some(Wall::Square);
                paint.shell = Some(Clad::Tile);
            }
            // Nokbeon: tiles on edge with brown rows up the wall. 32478, 39457, 39460.
            ("K3", "323") => paint.cladding = Some(Wall::Upright),
            // Hongje: tiled shafts with brown hoops. 24960, 29551, 36971, 36975, 36985.
            ("K3", "324") => {
                paint.cladding = Some(Wall::Upright);
                paint.shell = Some(Clad::Tile);
                paint.column = Some(Column::Round);
                paint.hoops = &[(0.4, 0.2, 0xa5633c), (2.4, 0.2, 0xa5633c)];
            }
            // Muakjae: tiled round shafts. 30291, 30292, 35243, 39465.
            ("K3", "325") => {
                paint.shell = Some(Clad::Tile);
                paint.column = Some(Column::Round);
            }
            // None of the walls below has the stripe of the line, but for Euljiro 3-ga.
            // Dongnimmun: small white tiles, round shafts with a dark and a red hoop at the
            // head. 30295, 32486, 39471, 39473.
            ("K3", "326") => {
                paint.cladding = Some(Wall::Mosaic);
                paint.shell = Some(Clad::Tile);
                paint.column = Some(Column::Round);
                paint.hoops = &[(2.32, 0.1, 0xb5453f), (2.56, 0.12, 0x33363a)];
                paint.shades.stripe = None;
                paint.bare = true;
            }
            // Gyeongbokgung: shafts of grey stone with cut corners, smooth slabs on the
            // walls across. 18880, 26269, 26316, 26317, 27292 and 26333, 27401, 39484.
            ("K3", "327") => {
                paint.cladding = Some(Wall::Granite);
                paint.eight = true;
                paint.bare = true;
            }
            // Anguk: pale upright tiles, setts in rings, a white head on the shafts.
            // 27402, 36988, 36991 and 27352, 27445, 29556, 29557, 36992 and 31425, 34837.
            ("K3", "328") => {
                paint.cladding = Some(Wall::Upright);
                paint.pattern = Pattern::Plain;
                paint.hoops = &[(2.62, 0.3, 0xdcdad2)];
                paint.shades.wall = Some(0xb3a08c);
                paint.bare = true;
            }
            // Jongno 3-ga: brick, square shafts in pale tiles. 29418, 31267, 41369.
            ("K3", "329") => {
                paint.cladding = Some(Wall::Brick);
                paint.shell = Some(Clad::Tile);
                paint.column = Some(Column::Square);
                paint.shades.post = Some(0xb9b6ad);
                paint.bare = true;
            }
            // Euljiro 3-ga: square shafts, the orange tiles are in k3_centre.rs. 25811, 31646.
            ("K3", "330") => {
                paint.column = Some(Column::Square);
                paint.shades.stripe = None;
            }
            // Chungmuro: small white tiles, round shafts with blue hoops. 23838, 29206
            // and 35918, 35920, 35921.
            ("K3", "331") => {
                paint.cladding = Some(Wall::Mosaic);
                paint.shell = Some(Clad::Tile);
                paint.column = Some(Column::Round);
                paint.shades.post = Some(0xe6e5e0);
                paint.bare = true;
            }
            // Dongguk University: brick on the walls and the square shafts. 26783, 29683,
            // 37627, 37630.
            ("K3", "332") => {
                paint.cladding = Some(Wall::Brick);
                paint.shell = Some(Clad::Brick);
                paint.bare = true;
                paint.column = Some(Column::Square);
            }
            // None of the walls below has the stripe of the line.
            // Geumho: files of upright tiles, a brown hoop at the foot. 30316, 39551, 39553.
            ("K3", "334") => {
                paint.cladding = Some(Wall::Upright);
                paint.shell = Some(Clad::Tile);
                paint.column = Some(Column::Round);
                paint.hoops = &[(0.5, 0.25, 0x8a5236)];
                paint.bare = true;
            }
            // Apgujeong: upright tiles, one brown hoop round the shafts. 25665, 25787 and
            // 39534, 39536, 39539.
            ("K3", "336") => {
                paint.cladding = Some(Wall::Upright);
                paint.shell = Some(Clad::Tile);
                paint.column = Some(Column::Round);
                paint.hoops = &[(1.5, 0.2, 0xb5825f)];
                paint.shades.stripe = None;
                paint.bare = true;
            }
            // Sinsa: round white shafts. 29929, 31967, 38366.
            ("K3", "337") => {
                paint.column = Some(Column::Round);
                paint.bare = true;
            }
            // Jamwon: 39524, 39525, 39528, 39529.
            ("K3", "338") => paint.bare = true,
            // Nambu Bus Terminal: small brown tiles on the shafts, two steel rings at the
            // head. 25356, 30001, 32067, 38577 and 32068, 38580, 38581.
            ("K3", "341") => {
                paint.cladding = Some(Wall::Square);
                paint.shell = Some(Clad::Tile);
                paint.hoops = &[(2.3, 0.05, 0xb9bbbb), (2.66, 0.05, 0xb9bbbb)];
                paint.bare = true;
            }
            // Yangjae: white tiles on round shafts, orange hoops. 27469, 38331, 38336.
            ("K3", "342") => {
                paint.cladding = Some(Wall::Square);
                paint.shell = Some(Clad::Tile);
                paint.column = Some(Column::Round);
                paint.hoops = &[(1.1, 0.3, 0xc4622f), (2.45, 0.2, 0xc4622f)];
                paint.shades.stripe = None;
                paint.bare = true;
            }
            // None of the walls below has the stripe of the line.
            // Maebong: bricks on their side in files, white panels round the shafts.
            // 39515, 39516, 39517 and 30307, 39519, 39520.
            ("K3", "343") => {
                paint.cladding = Some(Wall::Course);
                paint.shell = Some(Clad::Panel);
                paint.column = Some(Column::Round);
                paint.hoops = PANEL_JOINTS;
                paint.bare = true;
            }
            // Dogok: the same bricks, upright tiles round the shafts. 40051, 40057, 40060
            // and 30476, 30477, 40050, 40055.
            ("K3", "344") => {
                paint.cladding = Some(Wall::Course);
                paint.shell = Some(Clad::Tile);
                paint.column = Some(Column::Round);
                paint.bare = true;
            }
            // Daechi: square white tiles, pale panels round the shafts between two steel
            // rings. 39506, 39509, 39511 and 30304, 30305, 47133.
            ("K3", "345") => {
                paint.cladding = Some(Wall::Square);
                paint.shell = Some(Clad::Panel);
                paint.column = Some(Column::Round);
                paint.hoops = &[(0.5, 0.05, 0xb9bbbb), (2.3, 0.05, 0xb9bbbb)];
                paint.bare = true;
            }
            // Hangnyeoul: upright white tiles, pale blue panels round the shafts between two
            // steel rings. 39493, 39495, 39497, 39499 and 30302, 32495, 35249, 39494.
            ("K3", "346") => {
                paint.cladding = Some(Wall::Upright);
                paint.shell = Some(Clad::Panel);
                paint.column = Some(Column::Round);
                paint.hoops = &[(0.7, 0.05, 0xb9bbbb), (2.3, 0.05, 0xb9bbbb)];
                paint.bare = true;
            }
            // Daecheong: square cream tiles, orange ones round the shafts. 31214, 36572,
            // 36573, 36577 and 29388, 29389, 36571, 36578.
            ("K3", "347") => {
                paint.cladding = Some(Wall::Square);
                paint.shell = Some(Clad::Tile);
                paint.column = Some(Column::Round);
                paint.bare = true;
            }
            // Irwon: square white tiles, upright ones round the shafts. 38591, 38592, 34395
            // and 27762, 35076, 35078, 38593.
            ("K3", "348") => {
                paint.cladding = Some(Wall::Square);
                paint.shell = Some(Clad::Tile);
                paint.column = Some(Column::Round);
                paint.bare = true;
            }
            // National Police Hospital and Ogeum: large glazed panels on walls and shafts.
            // 32076, 38596, 38597, 38600, 41437 and 30387, 39768, 39772, 39773, 46962.
            ("K3", "351" | "352") => {
                paint.cladding = Some(Wall::Panel);
                paint.shell = Some(Clad::Panel);
                paint.hoops = PANEL_JOINTS;
                paint.bare = true;
            }
            // Yangjeong: pale granite below the tiles, the green shafts reach the floor.
            // 37827, 37828 and 31723.
            ("Kc", "K125") => {
                paint.shades.dado = Some(0xb5b3ae);
                paint.dado_top = Some(1.15);
                paint.clean = true;
            }
            // Dark stone round the feet of the columns. 45175, 6902 and 40519, 40521, 32999.
            ("Kh", "K410" | "K417") => paint.pad = Some(Pad::Round),
            // Lamps lie across the hall. 24631, 47393 and 25880, 24585.
            ("Ke", "A02") => paint.lights = None,
            ("Ke", "A03") => paint.lights = Some(Lights::Strip),
            // Its panels beside the stairs are in shinbundang_sites.rs.
            ("Kg", _) => paint.shades.guide = None,
            _ => {}
        }
        if line == "K5" {
            line_five(&mut paint, id);
        }
    }
    Some(paint)
}
/// More of what sets the halls of Line 5 apart, by photograph.
fn line_five(paint: &mut Paints, id: &str) {
    // The walls have no violet line under the ceiling: 40903 and 41021, 41033 and
    // 41066, 24297, 29704, 30067 and 38784, 41379, 32833, 28368, 34937. In the west 38138,
    // 36886, 29842, 38118, 38097, 38089, 39408, 39400, 39386, 31829, 41074 and 30075.
    if matches!(id, "511" | "512" | "513" | "514" | "516" | "517" | "519" | "520" | "521" | "522" | "524" | "528")
        || matches!(id, "526" | "527" | "529" | "531" | "532" | "534" | "535" | "536" | "538")
    {
        paint.bare = true;
    }
    match id {
        // Round steel columns along the vault. 26924, 41927. The square ones beside the
        // stairs (31858, 41928) are left out.
        "510" => paint.column = Some(Column::Round),
        // A dark desk took the place of the green one. 38118.
        "514" => paint.shades.booth = Some(0x2b2d2f),
        // Pale mint tiles. 31832, 38089, 38090.
        "517" => paint.shades.wall = Some(0xb9c6c2),
        // Ochre and slate stones among grey ones. 29823.
        "523" => {
            paint.pattern = Pattern::Scatter;
            paint.shades.floor = Some(0x9a9486);
            paint.shades.inlay = Some(0x5e6066);
        }
        // 29808, 31806.
        "525" => paint.shades.floor = Some(0xb8b4ac),
        // Pink tiles and white tiled columns. 24632, 40903, 40907, 41021 and 40902, 41020.
        "526" => {
            paint.cladding = Some(Wall::Square);
            paint.shades.wall = Some(0xdcc3b4);
            paint.shell = Some(Clad::Tile);
        }
        // The orange band runs along the walls, not round the columns. 24297, 24298.
        "529" => paint.shades.stripe = None,
        // Apricot tiles. 30067, 38784, 38786.
        "532" => paint.shades.wall = Some(0xe2d2c4),
        // Pink tiles. 34937, 37690, 37691.
        "538" => paint.shades.wall = Some(0xe0c6b6),
        // Mint tiles. 3453, 29710, 31660.
        "539" => paint.shades.wall = Some(0xc5dad3),
        // Two storeys high, white round columns in steel up to a man's height. 30417,
        // 47123, 47124. The height is an estimate.
        "543" => {
            paint.tall = Some(3.);
            paint.gallery = Some(Gallery::Glass);
            paint.column = Some(Column::Round);
            paint.hoops = &[(0.97, 1.66, 0x9a9c9b)];
        }
        // Lemon tiles. 31608, 34909, 34912, 37554.
        "545" => paint.shades.wall = Some(0xd5d6b0),
        // Coarse black and white granite with a course of pale stone at the height of the
        // hands, no stripe. 31260, 31262, 36656, 36660, 36665.
        "548" => {
            paint.cladding = Some(if WEB_LOOK { Wall::Granite } else { Wall::Coarse });
            paint.shades.wall = Some(if WEB_LOOK { 0x857b74 } else { 0xe2dcd6 });
            paint.bare = !WEB_LOOK;
        }
        // A flat barrel. 18885, 19874, 39846.
        "549" => paint.arch = Some(0.9),
        // Grey stone at the foot of the walls. 42777, 42825, 42826 and 42949, 42950.
        "554" | "556" => {
            paint.shades.dado = Some(if id == "554" { 0x8f8e8b } else { 0x858585 });
            paint.dado_top = Some(if id == "554" { 0.8 } else { 0.75 });
            paint.clean = true;
        }
        // Glass railings round the upper floor. 42768, 44440.
        // 안쪽 기둥은 가운데에 한 줄이다. 42813, 42946과 6683, 44441.
        "557" => {
            paint.gallery = Some(Gallery::Glass);
            paint.spine = !WEB_LOOK;
        }
        // Small beige tiles round the feet of the columns. 42581, 45724, 45734.
        "558" => paint.hoops = &[(0.45, 0.9, 0xa89c86)],
        _ => {}
    }
}
/// Every hall of the EverLine has the same finish: grey glazed panels 0.6 m wide on the walls
/// and the square columns, a cream ceiling with square lamps, pale granite with pinkish
/// bands, steel gates with teal glass and boards in the colour of the station
/// (18903 to 18911, 25069, 25072, 25073, 25107, 25301, 25727). Four lanes, more at
/// Giheung. The shades are read off photographs in different light.
fn everline_paint(id: &str) -> Paints {
    Paints {
        pattern: Pattern::Grid,
        lights: Some(Lights::Panel),
        column: Some(Column::Square),
        shell: Some(Clad::Panel),
        girth: Some(0.35),
        clean: true,
        gates: Some(Gates::Steel),
        cladding: Some(Wall::Panel),
        lanes: Some(if id == "Y110" { 5. } else { 3. }),
        open: true,
        bare: true,
        shades: Shades {
            wall: Some(0xaaa39d),
            post: Some(0xaaa39d),
            floor: Some(0xc2bfb8),
            inlay: Some(0xa58f84),
            ceiling: Some(0xddd3bd),
            board: Some(super::korean_signs::everline_hue(id)),
            counter: Some(0x34373b),
            frame: Some(0xa9a69c),
            rail: Some(0x5fa79b),
            machine: Some(0x9a9fa0),
            ..Shades::default()
        },
        ..Paints::default()
    }
}
/// Extra height of a hall outside its gates.
pub fn hall_rise(route: &str, id: &str) -> Option<f64> {
    paint(route, id)?.tall
}
/// Halls above the street nobody has described yet.
fn bare_hall() -> Paints {
    Paints {
        pattern: Pattern::Plain,
        open: true,
        bare: true,
        lights: Some(Lights::Panel),
        shades: Shades { floor: Some(0xbab8b2), ..Shades::default() },
        ..Paints::default()
    }
}
/// Beige tiles, square tiled columns, blue boards and steel gates with violet
/// tops at the airport maglev: 44093, 44096, 44105, 43791, 43221, 44035, 44039.
fn maglev_look(paint: &mut Paints, id: &str) {
    paint.cladding = Some(Wall::Panel);
    paint.column = Some(Column::Square);
    paint.shell = Some(Clad::Tile);
    paint.girth = Some(0.42);
    paint.lanes = Some(if id == "104" { 4. } else { 3. });
    // Broad dark bands across at 102, lines both ways at 103 and 106.
    paint.pattern = match id {
        "102" => Pattern::Cross,
        "103" | "106" => Pattern::Grid,
        _ => Pattern::Plain,
    };
    paint.shades = Shades {
        wall: Some(if id == "105" { 0xdcdcd0 } else { 0xe6e0d2 }),
        floor: Some(if id == "102" { 0xa3a19d } else { 0xb9b6b0 }),
        inlay: Some(0x424143),
        post: Some(0xd2cab8),
        board: Some(0x2a4fc4),
        lid: Some(0x5a5fa6),
        ..Shades::default()
    };
}
/// Ceilings are lit by the floor, which turns them brown. Photographs show
/// them nearly as pale as the walls.
fn pale(ceiling: u32) -> Color {
    let mut c = color(ceiling);
    let g = (c.r + c.g + c.b) / 3.;
    *c.lerp(rgb(g, g, g), 0.35).multiply(rgb(0.92, 0.98, 1.12))
}
/// Coloured or dark panels over the platforms of Lines 5 to 7 end there. The
/// halls above them have cream ones: photographs 29826, 30075, 27466, 27884,
/// 30490, 21398, 29668, 30409, 30393 and 30380. Beige goes on into the hall
/// as at Gaehwasan (26925).
pub fn hall_ceiling(code: &str, color: u32) -> u32 {
    let [r, g, b] = [color >> 16, color >> 8 & 255, color & 255];
    let most = r.max(g).max(b);
    let odd = g > r || most - r.min(g).min(b) > 70 || most < 140;
    if odd && matches!(code.as_bytes(), [b'K', b'5'..=b'7', ..]) { 0xcfcabb } else { color }
}

pub struct Dress {
    pub finish: Finish,
    pub wall: u32,
    pub post: u32,
    pub ceiling: u32,
    pub floor: u32,
    pub line: u32,
    pub round: bool,
}

pub(super) fn rect(p: &Pen, color: &str, x: f64, y: f64, w: f64, h: f64) {
    p.set_fill_style(css(color));
    p.fill_rect(x, y, w, h);
}
pub(super) fn write(p: &Pen, text: &str, x: f64, y: f64, size: f64, width: f64, color: &str, weight: u16) {
    p.set_fill_style(css(color));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, text), weight, size));
    p.fill_text(text, x, y, Some(width));
}
pub(super) fn arrow(p: &Pen, x: f64, y: f64, r: f64, turn: f64, color: &str) {
    p.save();
    p.translate(x, y);
    p.rotate(turn);
    p.set_stroke_style(css(color));
    p.set_line_width(r * 0.3);
    p.begin_path();
    p.move_to(0., r);
    p.line_to(0., -r * 0.8);
    p.move_to(-r * 0.72, -r * 0.12);
    p.line_to(0., -r * 0.86);
    p.line_to(r * 0.72, -r * 0.12);
    p.stroke();
    p.restore();
}
fn disc(p: &Pen, color: &str, x: f64, y: f64, r: f64) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}
/// Exits of a station, in the order of their numbers.
pub fn exit_numbers(c: &Course, st: &Platform) -> Vec<&'static str> {
    let p = c.frame(st.d);
    // `parseFloat`: a side exit such as 3-1 counts as its main number.
    let number = |exit: &str| -> Option<u32> { exit.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok() };
    let mut list: Vec<&str> = vec![];
    for e in entrances() {
        let near = (e.x - p.x) * (e.x - p.x) + (e.z - p.z) * (e.z - p.z) < 250000.;
        if e.station == st.stop.name && near && number(e.exit).is_some() && !list.contains(&e.exit) {
            list.push(e.exit);
        }
    }
    list.sort_by_key(|e| number(e));
    list.truncate(12);
    list
}
/// 표지에 적는 출구 번호. 송내는 지도에 번호 있는 출구가 없고, 사진의 표지에서 읽은 것은 남광장의 1번뿐이다(27761, 34223,
/// 30886). 북쪽 출구의 번호는 읽지 못해 적지 않는다. 대합실의 크기를 정하는 출구 수에는 넣지 않는다.
fn board_exits(c: &Course, st: &Platform) -> Vec<&'static str> {
    let list = exit_numbers(c, st);
    if list.is_empty() && !WEB_LOOK && c.line.code.starts_with("K1") && &*st.stop.code == "150" { vec!["1"] } else { list }
}
/// How many exits a station has, 0 where that is not known. The map lacks many
/// of them, so the highest number counts, and a few only where none is missing.
fn exit_count(c: &Course, st: &Platform, exits: &[&str]) -> usize {
    let numbers: Vec<usize> = exits.iter().filter_map(|e| e.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()).collect();
    let most = numbers.iter().copied().max().unwrap_or(0);
    let change = c.line.stops.iter().any(|s| s.code == st.stop.code && s.transfers.as_ref().is_some_and(|t| !t.is_empty()));
    if most < 4 && (change || !(1..=most).all(|n| numbers.contains(&n))) { 0 } else { most }
}
struct Prints {
    tracks: Mat,
    gates: Mat,
    /// Over stairs that lead to one platform only: the opposite one, then the train's own.
    each: Option<[Mat; 2]>,
    out: Mat,
    /// 개찰구를 등지고 오르는 계단의 꼭대기에 거는 나가는 곳. 화살표가 왼쪽과 오른쪽이다.
    back: Option<[Mat; 2]>,
    booth: Mat,
    machine: Mat,
    office: Mat,
    guide: Option<Mat>,
}
/// Whether stairs at `x` in the hall lead to the platform of the opposite track. That
/// track has positive x, and a turned hall sees both sides exchanged.
fn leads_across(c: &Course, st: &Platform, hall: &Hall, x: f64) -> bool {
    let x = if hall.turn.is_some() { hall.left + hall.right - x } else { x };
    x > gap_at(c, st.d) / 2.
}
/// Where the boards of a hall point when each platform has stairs of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ways {
    /// The platform of the train lies on the right as seen from outside the gates.
    pub own_right: bool,
    /// Angles of the left and the right arrow, 0 for up. Stairs behind the board
    /// itself keep the arrow that points down.
    pub aim: [f64; 2],
}
impl Ways {
    /// 반대쪽 끝의 개찰구 앞에서 본 것. 돌아서서 보니 좌우가 바뀐다.
    fn behind(self) -> Ways {
        let flip = |aim: f64| if aim == PI { PI } else { -aim };
        let [l, r] = self.aim;
        Ways { own_right: !self.own_right, aim: [flip(r), flip(l)] }
    }
}
/// None where the same stairs serve both directions.
///
/// 바깥 선로가 있는 역(`outer`, `beside`)도 `layout`은 섬이지만, 방향마다 제 섬이 있고 계단도 따로다. 이런 지상역의
/// 표지는 두 쪽을 나누어 가리킨다(31893, 31688, 31703, 31560, 33755). 지하역은 사진으로 보지 못해 두었다.
pub fn hall_ways(c: &Course, st: &Platform, hall: &Hall) -> Option<Ways> {
    let apart = st.outside && matches!(st.siding.as_deref(), Some("outer" | "beside"));
    if WEB_LOOK || st.layout.as_deref() == Some("island") && !apart {
        return None;
    }
    // From outside one looks back along the hall, so what lies right of it is on the left.
    let hand = -turned_sign(c, hall.turned(), hall.gate);
    let middle = (hall.left + hall.right) / 2.;
    let mean = |across: bool| {
        let list: Vec<f64> = hall.flights.iter().map(|f| f.x).filter(|x| leads_across(c, st, hall, *x) == across).collect();
        (!list.is_empty()).then(|| (list.iter().sum::<f64>() / list.len() as f64 - middle) * hand)
    };
    let (own, other) = (mean(false)?, mean(true)?);
    let own_right = own > other;
    let [l, r] = if own_right { [other, own] } else { [own, other] };
    // Under the platforms of Line 1 both flights are seen straight ahead, and the boards say so
    // (32210, 32199, 31351, 31543, 30868). So do those of Uijeongbu and Anyang (30993, 31692).
    let ahead = (hall.under || matches!(&*st.stop.code, "110" | "P147")) && c.line.code.starts_with("K1");
    let aim = |at: f64| if ahead || js::abs(at) < 2.2 { PI } else { js::sign(at) * HALF };
    Some(Ways { own_right, aim: [aim(l), aim(r)] })
}
/// The numbers of the opposite platform and of the train's own.
pub fn platform_pair(c: &Course, st: &Platform) -> [Option<u32>; 2] {
    // The boards over these gates name the directions only (34778, 31245, 4426, 31358, 31351,
    // 31280, 31692, 31580).
    let bare = matches!(&*st.stop.code, "100-3" | "100-2" | "100-1" | "112" | "114" | "121" | "P147" | "P162");
    if bare && c.line.code.starts_with("K1") {
        return [None, None];
    }
    // At Nokcheon the board over the gates counts 3 and 4, those on the platforms 1 and 2
    // (31491, 37157).
    if !WEB_LOOK && &*st.stop.code == "117" && c.line.code.starts_with("K1") {
        return if c.dir > 0. { [Some(4), Some(3)] } else { [Some(3), Some(4)] };
    }
    let own: Option<u32> = st.platform.as_deref().and_then(|n| n.parse().ok());
    // Beside the pair of the expresses the table of the line gives the local one.
    let express = matches!(own, Some(1 | 2)) && c.line.code == "K1" && matches!(&*st.stop.code, "137" | "138");
    let listed = platform_number(&c.line.code, &st.stop.code, c.dir < 0.).filter(|_| !express);
    let other = listed.or(if express { own.map(|n| 3 - n) } else { None }).or(match own {
        Some(n @ 1..=4) if st.layout.as_deref() == Some("twin") => Some(5 - n),
        Some(n @ 1..=2) if st.siding.is_none() => Some(3 - n),
        _ => None,
    });
    [other.filter(|n| Some(*n) != own), own]
}
/// `turn` is set in a hall that lies towards the start of the line. `back`는 반대쪽 끝의 개찰구에 거는 것으로,
/// 같은 역의 앞쪽 표지와 이름이 겹치지 않게 한다.
fn hall_signs(b: &Batch, st: &Platform, shades: &Shades, turn: bool, ways: Option<Ways>, facing: bool, back: bool) -> Prints {
    const INK: &str = "#1c2024";
    let c = &*b.course;
    let line = &c.line;
    let (route, code) = (&*line.code, &*st.stop.code);
    let ink_of = |color: u32| format!("#{color:06x}");
    let (board, over) = (shades.board.map(ink_of), shades.over.map(ink_of));
    let way = ink_of(shades.way.unwrap_or(0xf6c21c));
    let id = format!("Hall {} {} {}{}", route, code, js::string(c.dir), if back { " back" } else { "" });
    let color = &*line.color;
    let number = route.strip_prefix('K').and_then(|n| n.get(..1)).filter(|n| matches!(n.as_bytes()[0], b'1'..=b'9'));
    let short: String = line.name.chars().take(2).collect();
    let (short, size) = number.map_or((&*short, 26.), |n| (n, 54.));
    let sign = |name: &str, w: f64, h: f64, draw: &dyn Fn(&Pen)| {
        let key = mat(name);
        if !b.kit.has(key) {
            b.kit.sign(name, &Arc::new(canvas_map(w, h, |p, _, _| draw(p))), 1.05);
        }
        b.own_sign(key);
        key
    };
    let mut ends = [&*line.stops[0].name, &*line.stops[line.stops.len() - 1].name];
    // The terminus of the train, where its platform is known to lie on one side.
    if ways.map_or(turn, |w| w.own_right != (c.dir > 0.)) {
        ends.reverse();
    }
    // From the last station trains run one way only, and not to the station itself
    // (4685).
    if !WEB_LOOK {
        let own = &*st.stop.name;
        if ends[0] == own {
            ends[0] = ends[1];
        } else if ends[1] == own {
            ends[1] = ends[0];
        }
    }
    // Korail prints the whole beam navy, the number in a disc of the line colour.
    let rail = is_korail(line, code, st.outside);
    // Its boards name the platforms, not the line (30864, 795, 31491). `[left, right]`.
    let own_right = ways.map_or((c.dir > 0.) != turn, |w| w.own_right);
    let numbers = (!WEB_LOOK && rail).then(|| {
        let [other, own] = platform_pair(c, st);
        if own_right { [other, own] } else { [own, other] }
    });
    // Straight on is up there (30868, 31351), and down on the boards of the others.
    let ahead = if numbers.is_some() { 0. } else { PI };
    let aim = ways.map_or([PI, PI], |w| w.aim).map(|turn| if turn == PI { ahead } else { turn });
    // The next stop and the terminus either way, as they print them there.
    let toward = |next: Option<&Platform>, last: Option<&Platform>| {
        let mut list: Vec<&str> = next.into_iter().chain(last).map(|s| &*s.stop.name).filter(|name| *name != &*st.stop.name).collect();
        list.dedup();
        list.join("  ")
    };
    let mut names = [
        toward(st.index.checked_sub(1).and_then(|i| c.stations.get(i)), c.stations.first()),
        toward(c.stations.get(st.index + 1), c.stations.last()),
    ];
    // Line 1 prints the same names as over its platforms (30864).
    if route.starts_with("K1") {
        for (names, down) in names.iter_mut().zip([c.dir < 0., c.dir > 0.]) {
            if let Some(list) = board_names(code, down).filter(|_| !names.is_empty()) {
                *names = list.join(" ");
            }
        }
    }
    if !own_right {
        names.reverse();
    }
    // Long lists are set smaller, not squeezed.
    let fitted = |text: &str, size: f64, room: f64| js::min(size, room / js::max(1., text.chars().map(|c| if c == ' ' { 0.35 } else { 0.95 }).sum()));
    let plate = |p: &Pen, n: Option<u32>, x: f64| {
        if let Some(n) = n {
            write(p, &n.to_string(), x, 50., 70., 60., "#fff", 700);
        }
    };
    // Line 9 hangs charcoal beams with white lettering, and yellow for the way
    // out: photographs 30247, 32379, 27494 and 24128.
    // So do the extensions of Lines 7 and 8 (25222, 41502, 18674, 18662), but
    // the way out keeps a yellow field there. The first sections of both lines
    // hang white boards with a panel in the line colour (25211, 25403, 26823).
    let seven = route.starts_with("K7");
    let eight = route.starts_with("K8");
    let old = seven && code < "751" || eight && code >= "810" && !super::stations::k8_south::dark_boards(code);
    // The Sillim line (45319, 45353, 45247) and GTX-A (6291, 43332, 20219) have
    // the same dark boards.
    let dark = matches!(route.as_bytes(), [b'K', b'7' | b'8' | b'n' | b'o', ..]);
    let late = !old && dark || charcoal_boards(route, code) || jinjeop(route, code) || super::stations::k5_centre::dark_beams(route, code);
    let shade = if seven {
        "#647a3c"
    } else if old {
        "#bf3f78"
    } else {
        color
    };
    // The Gimpo Goldline has black beams (32860, 32876), and
    // so has the airport railway below ground (24863, 43722).
    let black = match route {
        "Km" => Some("#232326"),
        "Ke" => Some("#2b2d33"),
        _ if route.starts_with("K9") => Some("#403e3d"),
        _ => None,
    };
    // The U Line hangs amber boards throughout (31117, 44756, 43868).
    let amber = route.starts_with("Kj");
    let nine = black.is_some();
    let beam = black.unwrap_or(if amber {
        "#e08a22"
    } else if rail {
        "#263f80"
    } else if late {
        "#34363b"
    } else {
        color
    });
    let plain = beam == color;
    let red = route == "Kg";
    let white = super::stations::k5_survey::white_beams(route, code);
    let circle = |p: &Pen, x: f64, r: f64| {
        p.begin_path();
        p.arc(x, 48., r, 0., PI * 2.);
        p.stroke();
    };
    let tracks = sign(&format!("{id} tracks"), 1536., 96., &|p| {
        if let Some(ground) = &board {
            // White print on a dark ground, as on the Incheon and Seohae lines.
            rect(p, ground, 0., 0., 1536., 96.);
            write(p, "타는 곳", 690., 50., 62., 240., "#fff", 700);
            rect(p, "#fff", 815., 24., 3., 48.);
            write(p, "Tracks", 905., 50., 34., 150., "#fff", 500);
            for ((end, (x, s)), aim) in ends.iter().zip([(300., -1.), (1236., 1.)]).zip(aim) {
                write(p, end, x, 50., 48., 300., "#fff", 700);
                arrow(p, x + s * 230., 48., 30., aim, "#fff");
            }
        } else if red {
            // One dark board with the line's name in a red disc at both ends.
            rect(p, "#26272b", 0., 0., 1536., 96.);
            write(p, "타는 곳", 690., 48., 62., 240., "#fff", 700);
            write(p, "Tracks", 890., 48., 34., 130., "#fff", 500);
            for ((end, s), aim) in ends.iter().zip([-1., 1.]).zip(aim) {
                disc(p, "#d4232f", 768. + s * 560., 48., 38.);
                write(p, "신분당", 768. + s * 560., 50., 26., 66., "#fff", 700);
                write(p, end, 768. + s * 400., 48., 48., 230., "#fff", 700);
                arrow(p, 768. + s * 690., 48., 30., aim, "#fff");
            }
        } else if old || white {
            rect(p, "#f1f1ec", 0., 0., 1536., 96.);
            write(p, "타는 곳", 690., 48., 66., 250., INK, 700);
            write(p, "Tracks", 900., 48., 36., 140., INK, 500);
            for ((end, s), aim) in ends.iter().zip([-1., 1.]).zip(aim) {
                let x = 768. + s * 445.;
                rect(p, shade, x - 190., 0., 380., 96.);
                write(p, end, x - s * 50., 50., 50., 230., "#fff", 700);
                p.set_stroke_style(css("#fff"));
                p.set_line_width(5.);
                circle(p, x + s * 130., 34.);
                write(p, number.unwrap_or(""), x + s * 130., 50., 48., 50., "#fff", 700);
                arrow(p, 768. + s * 700., 48., 34., aim, INK);
            }
        } else {
            rect(p, beam, 0., 0., 1536., 96.);
            if plain {
                rect(p, "#f7f7f3", 560., 0., 416., 96.);
            }
            let ink = if plain { INK } else { "#fff" };
            write(p, "타는 곳", 700., 48., 62., 240., ink, 700);
            write(p, "Tracks", 898., 48., 34., 130., ink, 500);
            for (i, (end, (x, s))) in ends.iter().zip([(270., -1.), (1266., 1.)]).enumerate() {
                if let Some(numbers) = numbers {
                    // No train leaves that way from a terminus.
                    if names[i].is_empty() {
                        continue;
                    }
                    arrow(p, 768. + s * 706., 48., 32., aim[i], "#fff");
                    plate(p, numbers[i], 768. + s * 620.);
                    write(p, &names[i], 768. + s * 420., 50., fitted(&names[i], 50., 330.), 330., "#fff", 700);
                    continue;
                }
                write(p, end, x, 48., 50., 300., "#fff", 700);
                let o = x + s * (-215.);
                let fill = if plain {
                    "#fff"
                } else if late {
                    shade
                } else {
                    color
                };
                disc(p, fill, o, 48., 36.);
                write(p, short, o, 50., size, 58., if plain { color } else { "#fff" }, 700);
                arrow(p, x + s * 215., 48., 30., aim[i], "#fff");
            }
        }
    });
    // Over the gates the arrival display fills the middle of the board, so the
    // words stand on either side of it. The display scales with the board.
    // The one over the gates of Incheon Line 2 is orange (19325, 27396, 33046).
    let ground = over.as_deref().or(board.as_deref()).unwrap_or(beam);
    let gates = sign(&format!("{id} gates"), 1536., 96., &|p| {
        if white {
            return super::stations::k5_survey::gate_beam(p, ends, short, color);
        }
        rect(p, if red { "#26272b" } else { ground }, 0., 0., 1536., 96.);
        for (i, (end, s)) in ends.iter().zip([-1., 1.]).enumerate() {
            let at = |u: f64| 768. + s * u;
            if let Some(numbers) = numbers {
                // No train leaves that way from a terminus.
                if names[i].is_empty() {
                    continue;
                }
                arrow(p, at(706.), 48., 32., aim[i], "#fff");
                plate(p, numbers[i], at(620.));
                write(p, &names[i], at(480.), 50., fitted(&names[i], 48., 210.), 215., "#fff", 700);
                write(p, "타는 곳", at(305.), 36., 36., 130., "#fff", 700);
                write(p, "Tracks", at(305.), 71., 22., 110., "#fff", 500);
                continue;
            }
            let fill = if red {
                "#d4232f"
            } else if ground == color {
                "#fff"
            } else {
                color
            };
            disc(p, fill, at(716.), 48., 37.);
            if red {
                write(p, "신분당", at(716.), 50., 25., 64., "#fff", 700);
            } else {
                write(p, short, at(716.), 50., size, 58., if ground == color { color } else { "#fff" }, 700);
            }
            write(p, end, at(565.), 48., 48., 200., "#fff", 700);
            write(p, "타는 곳", at(383.), 36., 36., 140., "#fff", 700);
            write(p, "Tracks", at(383.), 71., 22., 120., "#fff", 500);
            arrow(p, at(272.), 48., 28., aim[i], "#fff");
        }
    });
    // Over the stairs of one platform only its own trains are named.
    let each = ways.map(|w| {
        let own = usize::from(w.own_right);
        [1 - own, own].map(|side| {
            sign(&format!("{id} stairs {side}"), 1536., 96., &|p| {
                let pale = old || white;
                let ink = if pale { INK } else { "#fff" };
                rect(p, if red { "#26272b" } else if pale { "#f1f1ec" } else { board.as_deref().unwrap_or(beam) }, 0., 0., 1536., 96.);
                arrow(p, 120., 48., 32., PI, ink);
                match numbers {
                    Some(numbers) => plate(p, numbers[side], 230.),
                    None if red || board.is_some() => {}
                    None => {
                        disc(p, if plain { "#fff" } else if pale || late { shade } else { color }, 230., 48., 36.);
                        write(p, short, 230., 50., size, 58., if plain { color } else { "#fff" }, 700);
                    }
                }
                write(p, "타는 곳", 440., 48., 62., 240., ink, 700);
                write(p, "Tracks", 640., 48., 34., 130., ink, 500);
                let to = if numbers.is_some() && !names[side].is_empty() { &*names[side] } else { ends[side] };
                let to = format!("{to} 방면");
                write(p, &to, 1080., 50., fitted(&to, 54., 620.), 640., ink, 700);
            })
        })
    });
    let list = board_exits(c, st);
    let way_out = |name: &str, to: f64| sign(&format!("{id} {name}"), 1024., 96., &|p| {
        let ink = if nine { "#ffc91c" } else { INK };
        let dark = nine || late && !super::stations::k8_end::white_way_out(code) || amber;
        if board.is_some() {
            rect(p, &way, 0., 0., 1024., 96.);
        } else {
            rect(p, if nine || amber { beam } else { "#ffc91c" }, 0., 0., 430., 96.);
            // Without numbered exits the whole board has one colour.
            if !list.is_empty() {
                rect(p, if dark { beam } else { "#f7f7f3" }, 430., 0., 594., 96.);
            } else {
                rect(p, if nine || amber { beam } else { "#ffc91c" }, 430., 0., 594., 96.);
            }
        }
        write(p, "나가는 곳", 150., 48., 58., 240., ink, 700);
        write(p, "Way Out", 342., 48., 34., 140., ink, 500);
        let pitch = js::min(72., 470. / js::max(1., list.len() as f64));
        for (i, e) in list.iter().enumerate() {
            let x = 476. + pitch * i as f64;
            if board.is_some() {
                rect(p, INK, x - pitch * 0.41, 18., pitch * 0.82, 60.);
            } else if dark {
                rect(p, "#ffc91c", x - pitch * 0.41, 18., pitch * 0.82, 60.);
            } else {
                p.set_stroke_style(css(ink));
                p.set_line_width(3.);
                p.stroke_rect(x - pitch * 0.41, 18., pitch * 0.82, 60.);
            }
            write(p, e, x, 50., pitch * 0.66, pitch * 0.74, if board.is_some() { &way } else { INK }, 700);
        }
        arrow(p, 984., 48., 30., to, if dark && !(list.is_empty() && late) { "#fff" } else { ink });
    });
    let out = way_out("out", 0.);
    let back = facing.then(|| [way_out("out left", -HALF), way_out("out right", HALF)]);
    let booth = sign(&format!("{id} booth"), 512., 64., &|p| {
        rect(p, "#eef1ef", 0., 0., 512., 64.);
        disc(p, "#2b4f9e", 120., 32., 24.);
        write(p, "i", 120., 33., 38., 20., "#fff", 700);
        write(p, &format!("{}  안내", st.stop.name), 290., 33., 38., 280., "#23303c", 700);
    });
    // Printed once for each colour.
    let kiosk = ink_of(shades.machine.unwrap_or(0x2456a6));
    let name = if kiosk == "#2456a6" { "Hall ticket machine".into() } else { format!("Hall ticket machine {kiosk}") };
    let mut machine = sign(&name, 256., 512., &|p| {
        rect(p, "#c9cdcf", 0., 0., 256., 512.);
        rect(p, &kiosk, 0., 0., 256., 64.);
        write(p, "교통카드 발매·충전", 128., 33., 25., 236., "#fff", 700);
        rect(p, "#10202c", 28., 86., 200., 140.);
        rect(p, "#3f8fd0", 36., 94., 184., 124.);
        for i in 0..6 {
            let color = if i % 3 == 1 { "#f2c94a" } else { "#eef4f8" };
            rect(p, color, 44. + (i % 3 * 58) as f64, 104. + (i / 3 * 56) as f64, 50., 46.);
        }
        rect(p, "#5b6469", 30., 250., 92., 16.);
        rect(p, "#5b6469", 30., 284., 92., 16.);
        rect(p, "#d9443a", 150., 246., 74., 58.);
        rect(p, "#22282c", 158., 254., 58., 42.);
        rect(p, "#6d767b", 28., 340., 200., 72.);
        rect(p, "#2a3135", 40., 352., 176., 48.);
        rect(p, "#a4abaf", 0., 440., 256., 72.);
    });
    if route.starts_with("K9") {
        machine = sign("Hall ticket machine nine", 256., 512., &|p| {
            // Grey cabinets let into the wall, with a dark head: photograph 39257.
            rect(p, "#a5a8a9", 0., 0., 256., 512.);
            rect(p, "#26282b", 0., 0., 256., 58.);
            write(p, "교통카드 판매·충전", 128., 30., 25., 236., "#f4f4f0", 700);
            rect(p, "#1a1d20", 14., 72., 150., 122.);
            rect(p, "#dfe6ea", 20., 78., 138., 110.);
            for i in 0..4 {
                let color = if i == 1 { "#f0b93a" } else { "#5d9ed2" };
                rect(p, color, (28 + i % 2 * 66) as f64, (102 + i / 2 * 44) as f64, 58., 36.);
            }
            for (color, x, y, w, h) in [
                ("#e9e2c8", 176., 72., 66., 60.),
                ("#d6503c", 180., 144., 58., 20.),
                ("#2a2d30", 180., 172., 58., 24.),
                ("#8b8f91", 0., 208., 256., 5.),
                ("#2a2d30", 28., 226., 86., 40.),
                ("#2a2d30", 146., 226., 86., 16.),
                ("#46b45a", 146., 250., 30., 14.),
                ("#f1ead2", 22., 286., 92., 86.),
                ("#f1ead2", 142., 286., 92., 86.),
                ("#c9a13c", 22., 286., 92., 16.),
                ("#c9a13c", 142., 286., 92., 16.),
                ("#54585a", 40., 392., 176., 46.),
                ("#8b8f91", 0., 452., 256., 60.),
            ] {
                rect(p, color, x, y, w, h);
            }
        });
    }
    if super::stations::kw_ui::ours(route) {
        machine = sign("Ui ticket front", 256., 512., &|p| super::stations::kw_ui::machine(p, "승차권 발매 · 충전"));
    }
    if super::stations::kw_gimpo::ours(route) {
        machine = sign("Gimpo ticket front", 256., 512., &super::stations::kw_gimpo::tickets);
    }
    let office = if over.is_some() {
        sign("Hall office dark", 256., 64., &|p| {
            rect(p, "#2c2a2b", 0., 0., 256., 64.);
            p.set_stroke_style(css("#ef8a22"));
            p.set_line_width(5.);
            p.begin_path();
            p.arc(28., 32., 16., 0., PI * 2.);
            p.stroke();
            write(p, "i", 28., 33., 24., 14., "#ef8a22", 700);
            write(p, "고객안내센터", 112., 33., 24., 122., "#fff", 700);
            rect(p, "#ef8a22", 180., 16., 2., 32.);
            write(p, "Information", 218., 25., 12., 66., "#fff", 500);
            write(p, "Center", 218., 41., 12., 66., "#fff", 500);
        })
    } else {
        sign("Hall office", 256., 64., &|p| {
            rect(p, "#7d868b", 0., 0., 256., 64.);
            disc(p, "#23303c", 38., 32., 20.);
            write(p, "i", 38., 33., 30., 16., "#fff", 700);
            write(p, "고객안전실", 156., 33., 34., 170., "#fff", 700);
        })
    };
    // Tall panel beside the way down, as on Incheon Line 2 (33071, 33068, 33041).
    let guide = shades.guide.map(|tint| {
        sign(&format!("Hall guide {} {}", route, js::string(c.dir)), 256., 1024., &|p| {
            rect(p, &format!("#{tint:06x}"), 0., 0., 256., 1024.);
            arrow(p, 72., 92., 44., PI * 1.25, "#fff");
            p.set_fill_style(css("#fff"));
            p.begin_path();
            p.move_to(136., 132.);
            for i in js::range(0., 4.) {
                p.line_to(136. + i * 22., 132. - i * 21.);
                p.line_to(136. + i * 22., 111. - i * 21.);
            }
            p.line_to(224., 48.);
            p.line_to(224., 132.);
            p.fill();
            write(p, "타는 곳", 128., 214., 62., 214., "#fff", 700);
            write(p, "Tracks", 128., 274., 36., 200., "#fff", 500);
            rect(p, "#fff", 28., 330., 200., 4.);
            for (i, end) in ends.iter().enumerate() {
                write(p, end, 128., (392 + i * 66) as f64, 42., 206., "#fff", 700);
            }
        })
    });
    Prints { tracks, gates, each, out, back, booth, machine, office, guide }
}

/// Kinds of housing on Line 9. Most first-stage gates have grey bodies with
/// raked ends and a pale disc on each side (photographs 32396, 32383). Some
/// stations have square steel ones under a tan lid (32424, 32429, 32409, 47126,
/// 27494, 40869, 41001, 41275, 50523), and the later stages have the same box
/// edged in champagne (24128, 32316).
#[derive(Clone, Copy, PartialEq)]
pub(super) enum NineGate {
    Disc,
    Steel,
    Champagne,
}
impl NineGate {
    fn of(id: &str) -> Self {
        match id {
            "903" | "904" | "905" | "906" | "908" | "913" | "915" | "916" | "917" => Self::Steel,
            _ if id.parse().is_ok_and(|n: f64| n > 925.) => Self::Champagne,
            _ => Self::Disc,
        }
    }
}
/// Halls of the airport railway whose round shafts have no level joints:
/// photographs 18627, 24631, 24863, 43077 and 27372.
fn plain_shaft(id: &str) -> bool {
    matches!(id, "A01" | "A02" | "A03" | "A04" | "A11")
}
/// One housing. `open` tells which end shows the green arrow.
pub(super) fn nine_gate(b: &Batch, g: f64, x: f64, y: f64, kind: NineGate, open: impl Fn(f64) -> bool) {
    // Brushed steel, matched on screen to the mid grey of the photographs.
    let square = kind != NineGate::Disc;
    let champagne = kind == NineGate::Champagne;
    let w = 0.14;
    let side = tint(0xc8c6c2, 0.8);
    let edge = if champagne { tint(0xd0c4a8, 0.95) } else { tint(0xc0c1c0, 0.95) };
    let lid = match kind {
        NineGate::Champagne => edge,
        NineGate::Steel => tint(0xcdb995, 0.85),
        NineGate::Disc => color(0xc0c3c4),
    };
    let line: [[f64; 2]; 6] = if square {
        [[-0.72, 0.03], [-0.72, 0.93], [-0.64, 1.], [0.64, 1.], [0.72, 0.93], [0.72, 0.03]]
    } else {
        [[-0.64, 0.03], [-0.7, 0.72], [-0.42, 1.], [0.42, 1.], [0.7, 0.72], [0.64, 0.03]]
    };
    let at = |[t, h]: [f64; 2], o: f64| b.coord(g + t, x + o * w, y + h);
    for o in [-1., 1.] {
        b.quad(Mat::BASE, at(line[0], o), at(line[5], o), at(line[4], o), at(line[1], o), side, 1.);
        b.quad(Mat::BASE, at(line[1], o), at(line[4], o), at(line[3], o), at(line[2], o), if square { lid } else { side }, 1.);
        if square {
            for s in [-1., 1.] {
                b.box_(Mat::RUBBER, g + s * 0.36, x + o * (w + 0.004), y + 0.62, 0.008, 0.27, 0.3, 0x2b2f34);
                b.box_(Mat::PAINT, g + s * 0.69, x + o * (w + 0.003), y + 0.48, 0.008, 0.9, 0.055, edge);
            }
        } else {
            for (r, h, c) in [(0.12, 0.01, 0xd8cba6), (0.075, 0.016, 0x8b8d8e)] {
                // Not solid: a foot would find a step on its lower edge and go up over the housing.
                b.rod(GATE_ARM, b.coord(g, x + o * w, y + 0.62), b.coord(g, x + o * (w + h), y + 0.62), r, c, 0.);
            }
        }
    }
    for (i, pair) in line.windows(2).enumerate() {
        let c = if i == 0 || i == 4 { edge } else { lid };
        // The fronts lean out: a foot under one would find a step there and go up over the housing.
        // The sides and the top stop a person.
        let key = if !square && (i == 0 || i == 4) { GATE_ARM } else { Mat::BASE };
        b.quad(key, at(pair[0], -1.), at(pair[0], 1.), at(pair[1], 1.), at(pair[1], -1.), c, 1.);
    }
    for s in [-1., 1.] {
        let (t, h) = if square { (0.727, 0.66) } else { (0.695, 0.58) };
        b.box_(GATE_ARM, g + s * t, x, y + h, 0.13, 0.2, 0.012, 0x15191b);
        let (lamp, color) = if open(s) { (Mat::LIGHT, 0x35e070) } else { (Mat::RED, 0xffffff) };
        b.box_(lamp, g + s * (t + 0.008), x, y + h, 0.075, 0.075, 0.008, color);
        // Card reader on the top, under a small pale plate.
        let (top, lean) = if square { (1.006, 0.) } else { (0.945, -s * 0.785) };
        b.box_r(Mat::RUBBER, g + s * 0.5, x, y + top, 0.2, 0.014, 0.16, 0x20262a, 0., lean, 0.);
        b.box_(Mat::PAINT, g + s * 0.3, x, y + 1.03, 0.13, 0.06, 0.09, if champagne { 0xd8b338 } else { 0xd9b07c });
    }
}
/// How the gates of a hall differ from the common ones.
struct Lane {
    /// Three arms instead of flaps.
    arms: bool,
    line: u32,
    /// Fronts of the turnstiles.
    front: Front,
    /// Lit flaps between slim housings.
    flap: bool,
    /// Only the wide gate has the blue rail.
    wide: bool,
    /// No way beside the gates is left for a booth.
    closed: bool,
    /// Housings of Line 9.
    kind: NineGate,
    /// Blue ends and rails of Korail.
    rail: bool,
    /// How the ends of Korail's gates are finished.
    ends: Ends,
    /// Narrow gates at most.
    most: f64,
    /// Colour of the tops.
    lid: Option<u32>,
    /// Glass beside the gates.
    pane: u32,
    /// Red flaps under a dark bow on Incheon Line 1.
    turn: bool,
    /// Railings of upright bars and an emergency gate instead of panes.
    bars: bool,
    split: Option<Split>,
}
const GATE_PITCH: f64 = 0.92;
const GATE_WIDE: f64 = 1.36;
/// Number of narrow gates, `most` at most, and both ends of the row with the
/// wide one at the right.
fn gate_row(left: f64, right: f64, most: f64) -> (f64, [f64; 2]) {
    let from = left + 1.5;
    let to = right - 4.6;
    let lanes = js::min(most, js::max(2., js::floor((to - from - GATE_WIDE) / GATE_PITCH)));
    let total = lanes * GATE_PITCH + GATE_WIDE;
    let start = (from + to) / 2. - total / 2.;
    (lanes, [start, start + total])
}
/// 개찰구 몸통의 가운데들. 갈린 줄이면 왼쪽 무리의 마지막 몸통이 몇째인지도 준다. 그 다음 몸통까지는 칸이 아니라 틈이다.
fn gate_posts(left: f64, right: f64, most: f64, split: Option<Split>) -> (Vec<f64>, Option<usize>) {
    let Some(split) = split else {
        let (lanes, [x0, end]) = gate_row(left, right, most);
        let mut posts: Vec<f64> = js::range(0., lanes + 1.).map(|i| x0 + i * GATE_PITCH).collect();
        posts.push(x0 + (end - x0));
        return (posts, None);
    };
    let middle = (left + right) / 2.;
    // 벽 쪽에 난간이 설 자리를 남긴다.
    let half = js::min(split.gap / 2., (right - left) / 2. - split.right * GATE_PITCH - GATE_WIDE - 0.6);
    let mut posts: Vec<f64> = js::range(0., split.left + 1.).map(|i| middle - half - (split.left - i) * GATE_PITCH).collect();
    let cut = posts.len() - 1;
    posts.extend(js::range(0., split.right + 1.).map(|i| middle + half + i * GATE_PITCH));
    posts.push(middle + half + split.right * GATE_PITCH + GATE_WIDE);
    (posts, Some(cut))
}
/// 웹의 모습에는 갈린 개찰구가 없다.
fn gate_split(code: &str, id: &str) -> Option<Split> {
    paint(code, id).and_then(|p| p.split).filter(|_| !WEB_LOOK)
}
/// 칸마다 그 가운데. 넓은 칸이 마지막이다.
pub fn gate_lanes(c: &Course, st: &Platform, hall: &Hall) -> Vec<f64> {
    let (posts, cut) = gate_posts(hall.left, hall.right, gate_most(c, st), gate_split(&c.line.code, &st.stop.code));
    posts.windows(2).enumerate().filter(|(i, _)| cut != Some(*i)).map(|(_, p)| (p[0] + p[1]) / 2.).collect()
}
/// 갈린 개찰구의 넓은 칸은 계단 구멍의 바로 바깥에 선다. 안쪽에서는 구멍 옆을 `x`로 지나고, 개찰구 앞 `BEND`에서 옆으로 꺾는다.
const BEND: f64 = 2.;
fn beside_holes(hall: &Hall, lane: f64) -> f64 {
    let middle = (hall.left + hall.right) / 2.;
    let edge = hall.holes().iter().map(|hole| hole[0]).filter(|&l| l > middle).fold(f64::INFINITY, js::min);
    js::min(lane, edge - 1.)
}
/// 안쪽의 `from`에서 넓은 개찰구를 지나 밖까지 걷는 줄. 점자블록과 같은 길이다.
pub fn way_through_gates(c: &Course, st: &Platform, hall: &Hall, from: f64) -> Vec<[f64; 2]> {
    let lane = wide_gate(c, st, hall);
    let out = [hall.gate + 2.5, lane];
    if gate_split(&c.line.code, &st.stop.code).is_none() {
        return vec![[from, lane], out];
    }
    let (x, turn) = (beside_holes(hall, lane), hall.gate - BEND);
    vec![[from, x], [turn, x], [turn, lane], out]
}
/// 넓은 개찰구의 가운데.
pub fn wide_gate(c: &Course, st: &Platform, hall: &Hall) -> f64 {
    gate_span(c, st, hall)[1] - GATE_WIDE / 2.
}
fn gate_most(c: &Course, st: &Platform) -> f64 {
    let (code, id) = (&*c.line.code, &*st.stop.code);
    paint(code, id).and_then(|p| p.lanes).unwrap_or_else(|| hall_lanes(code, id, exit_count(c, st, &exit_numbers(c, st))))
}
/// Both ends of the fare gates of a hall of Line 9.
pub(super) fn gate_span(c: &Course, st: &Platform, hall: &Hall) -> [f64; 2] {
    let split = gate_split(&c.line.code, &st.stop.code);
    if split.is_some() {
        let (posts, _) = gate_posts(hall.left, hall.right, 0., split);
        return [posts[0], posts[posts.len() - 1]];
    }
    gate_row(hall.left, hall.right, gate_most(c, st)).1
}
/// Fare gates, 1.25 m long. Old lines turn three arms, newer ones have
/// flaps that stand open. Nobody has to pay, so arms do not block the way.
/// Returns the ends of the row across the hall.
fn gates(b: &Batch, hall: &Hall, Lane { arms, line, front, flap, wide, closed, kind, rail, ends, most, lid, pane, turn, bars, split }: Lane) -> [f64; 2] {
    const STEEL: u32 = 0xb4b9ba;
    let c = &*b.course;
    let code = c.line.code.get(..2).unwrap_or(&c.line.code);
    let id = &*c.nearest(hall.track_d(hall.gate)).stop.code;
    let metro = metro_gates::body(code, id, turn, lid);
    let (nine, suin) = (code == "K9", code == "Kd");
    let arex = if code == "Ke" { bowed_gate::notes(id) } else { None };
    let &Hall { y, gate: g, left, right, .. } = hall;
    let pitch = GATE_PITCH;
    let (posts, cut) = gate_posts(left, right, if code == "Kj" { 4. } else { most }, split);
    let ends_at = [posts[0], posts[posts.len() - 1]];
    for (i, &x) in posts.iter().enumerate() {
        let end = i == posts.len() - 1;
        // Green arrow for the way through, red for the other.
        let open = |s: f64| end || if i % 3 == 0 { s < 0. } else { s > 0. };
        let signal = |d: f64, h: f64, s: f64| {
            let (lamp, color) = if open(s) { (Mat::LIGHT, 0x35e070) } else { (Mat::RED, 0xffffff) };
            b.box_(lamp, d, x, y + h, 0.075, 0.075, 0.008, color);
        };
        if flap {
            flap_gate(b, g, x, y, line, open);
            continue;
        }
        if code == "Km" && !WEB_LOOK {
            super::stations::gurae_gates::housing(b, g, x, y, i, posts.len());
            continue;
        }
        if let Some(notes) = arex {
            bowed_gate::bowed_gate(b, g, x, y, notes, [i > 0, !end], open);
            continue;
        }
        if let Some(body) = metro {
            metro_gates::metro_gate(b, g, x, y, body, i + 2 >= posts.len(), open);
            continue;
        }
        // Those of the national railway. Yadang has plain steel ones without a rail
        // (33096, 25431), and some stations of Line 1 have silver ones with arms
        // ("gates" in concourse.json).
        let beside = i + 2 >= posts.len();
        if rail || wide && beside {
            metro_gates::metro_gate(b, g, x, y, metro_gates::rail_body(ends, suin, beside), beside, open);
            continue;
        }
        if nine {
            nine_gate(b, g, x, y, kind, open);
        }
        // Rows with arms on Lines 1 to 4.
        let old = arms && matches!(code, "K1" | "K2" | "K3" | "K4");
        if old {
            turnstile::turnstile(b, g, x, y, front, i, open);
        }
        for s in [-1., 1.].into_iter().filter(|_| !nine && !old) {
            b.box_(Mat::STEEL, g + s * 0.46, x, y + 0.49, 0.27, 0.98, 0.32, STEEL);
            b.box_(Mat::RUBBER, g + s * 0.622, x, y + 0.8, 0.15, 0.25, 0.012, 0x15191b);
            signal(g + s * 0.631, 0.81, s);
            b.box_(Mat::STEEL, g + s * 0.36, x, y + 0.12, 0.275, 0.24, 0.5, 0x90979a);
        }
        if !nine && !old {
            b.box_(Mat::STEEL, g, x, y + 0.72, 0.25, 0.42, 0.68, STEEL);
            let (key, color) = lid.map_or((Mat::STEEL, 0xd4d7d6), |lid| (Mat::PAINT, lid));
            b.box_(key, g, x, y + 1., 0.29, 0.055, 1.27, color);
            // Lines 3 and 4: one closed housing down to the floor (26324, 32817, 23365).
            if matches!(code, "K3" | "K4") {
                b.box_(Mat::STEEL, g, x, y + 0.49, 0.272, 0.96, 1.18, STEEL);
            }
            b.box_(Mat::RUBBER, g + 0.3, x, y + 1.031, 0.2, 0.012, 0.3, 0x20262a);
        }
        if end || cut == Some(i) {
            continue;
        }
        let last = i + 2 == posts.len();
        let gap = if last { GATE_WIDE } else { pitch };
        if last || !arms {
            // Low flaps folded back against the housings.
            // They stay inside the housing on Line 9.
            for o in [0.17, gap - 0.17].into_iter().filter(|_| !nine) {
                // Black paddles on Line 1, at the wide gate too (31245, 31185, 30753).
                let color = if last && !suin && !matches!(code, "K1" | "K4") { 0x3a4f96 } else { 0x31383c };
                b.box_(GATE_ARM, g, x + o, y + 0.74, 0.022, 0.44, 0.3, color);
            }
            continue;
        }
        let hub = b.coord(g + 0.05, x + 0.15, y + 0.78);
        for (dx, dy, dz) in [(0.52, 0.02, 0.), (0.2, -0.36, -0.26), (0.16, -0.3, 0.3)] {
            b.rod(GATE_ARM, hub, b.coord(g + 0.05 + dz, x + 0.15 + dx, y + 0.78 + dy), 0.02, line, 0.);
        }
    }
    // 두 무리 사이는 기둥 옆까지 세로살 난간으로 막힌다(42813, 42946, 42038, 36381).
    if let Some(i) = cut {
        gate_fence::railing(b, g, [posts[i] + 0.17, posts[i + 1] - 0.17], y);
    }
    if bars {
        let near = [posts[0] - 0.17, posts[posts.len() - 1] + 0.17];
        let sides = [[near[1], if closed { right - 0.06 } else { right - 3.62 }], [left + 0.06, near[0]]];
        // Only one emergency gate, by the wide one where there is room.
        let mut swing = false;
        for (span, near) in sides.into_iter().zip([near[1], near[0]]) {
            let (at, rest) = if swing { (None, span) } else { gate_fence::split(span, near) };
            if let Some(at) = at {
                gate_fence::swing(b, g, at, y);
                swing = true;
            }
            gate_fence::railing(b, g, rest, y);
        }
        if !closed {
            gate_fence::railing(b, g, [right - 0.72, right - 0.06], y);
        }
        return ends_at;
    }
    // Bent tube barriers with glass close the rest of the line.
    let fence = |u: f64, v: f64| {
        if v - u < 0.35 {
            return;
        }
        let n = js::max(1., js::round((v - u) / 1.35));
        let l = (v - u) / n;
        for i in js::range(0., n) {
            let m = u + (i + 0.5) * l;
            let w = l - 0.09;
            for s in [-1., 1.] {
                b.pole(Mat::STEEL, g, m + s * w / 2., y + 0.54, 0.024, 1.08, 0xc3c8c9);
            }
            b.box_(Mat::STEEL, g, m, y + 1.08, w, 0.045, 0.045, 0xc3c8c9);
            b.box_(Mat::STEEL, g, m, y + 0.2, w, 0.035, 0.035, 0xc3c8c9);
            b.box_(Mat::GLASS, g, m, y + 0.62, w - 0.14, 0.7, 0.014, pane);
        }
    };
    fence(left + 0.06, posts[0] - 0.17);
    fence(posts[posts.len() - 1] + 0.17, if closed { right - 0.06 } else { right - 3.62 });
    if !closed {
        fence(right - 0.72, right - 0.06);
    }
    ends_at
}
/// 하남시청의 1회용 발매기와 보증금 환급기는 벽이 아니라 갈린 개찰구 사이의 난간 바로 밖에 나란히 서서 밖을 본다(42813, 42946,
/// 44438). 밖에서 보아 왼쪽이 발매기다. 꼴과 크기는 9호선 뒤 구간의 것이고 난간에서 띄운 거리는 추정이다.
fn machines_amid_gates(b: &Batch, hall: &Hall) {
    let &Hall { y, gate, left, right, .. } = hall;
    // 앞면의 그림만 만든다. 벽에는 세우지 않는다.
    nine_late::tickets(b, left, y, gate, 1., |_, _| false);
    let hand = -turned_sign(&b.course, hall.turned(), gate);
    let back = gate + 0.12;
    const GAP: f64 = 0.02;
    let mut at = -(0.9 + GAP + 0.65) / 2.;
    for (face, wide) in [(mat("nine-late-ticket"), 0.9), (mat("nine-late-refund"), 0.65)] {
        let x = (left + right) / 2. + hand * (at + wide / 2.);
        at += wide + GAP;
        b.box_(Mat::PAINT, back + 0.33, x, y + 0.985, wide - 0.02, 1.93, 0.66, 0x2d3b7c);
        b.box_(Mat::STEEL, back + 0.68, x, y + 0.985, wide, 1.95, 0.05, 0xc3c7c8);
        b.box_(Mat::RUBBER, back + 0.34, x, y + 0.012, wide - 0.06, 0.024, 0.68, 0x3a3c3e);
        b.face(face, back + 0.7075, x, y + 0.985, wide - 0.012, 1.94, PI, WHITE, 0.);
    }
}
/// New gates of Seoul Metro: slim steel housings with black tops that slope to
/// both ends, a blue lamp and an arrow on the ends, a dark plate for the cards,
/// and flaps lit along the edge (photographs 28780, 31440 and 31417).
fn flap_gate(b: &Batch, g: f64, x: f64, y: f64, line: u32, open: impl Fn(f64) -> bool) {
    const STEEL: u32 = 0xbcc0c1;
    const HALF_WIDE: f64 = 0.1;
    let heart = b.coord(g, x, y + 0.5);
    let outward = |key: Mat, mut p: [Vector3; 4], c: u32| {
        let mut normal = p[1] - p[0];
        normal.cross(p[3] - p[0]);
        if normal.dot(p[0] - heart) < 0. {
            p.reverse();
        }
        b.quad(key, p[0], p[1], p[2], p[3], c, 1.);
    };
    b.box_(Mat::STEEL, g, x, y + 0.42, 0.17, 0.84, 0.52, STEEL);
    for s in [-1., 1.] {
        b.box_(Mat::STEEL, g + s * 0.5, x, y + 0.43, HALF_WIDE * 2., 0.86, 0.5, STEEL);
        let at = |d: f64, side: f64, h: f64| b.coord(g + s * d, x + side * HALF_WIDE, y + h);
        for side in [-1., 1.] {
            outward(Mat::STEEL, [at(0.25, side, 0.86), at(0.25, side, 1.), at(0.75, side, 0.88), at(0.75, side, 0.86)], STEEL);
            b.box_(Mat::RUBBER, g + s * 0.47, x + side * 0.102, y + 0.62, 0.006, 0.2, 0.17, 0x232a42);
        }
        outward(Mat::RUBBER, [at(0.25, -1., 1.), at(0.25, 1., 1.), at(0.75, 1., 0.88), at(0.75, -1., 0.88)], 0x1b1e21);
        outward(Mat::STEEL, [at(0.25, -1., 0.86), at(0.25, 1., 0.86), at(0.25, 1., 1.), at(0.25, -1., 1.)], STEEL);
        b.box_(Mat::LIGHT, g + s * 0.752, x, y + 0.872, 0.17, 0.022, 0.012, 0x3f86ff);
        b.box_(Mat::RUBBER, g + s * 0.752, x, y + 0.74, 0.12, 0.16, 0.008, 0x15191b);
        let (lamp, color) = if open(s) { (Mat::LIGHT, 0x35e070) } else { (Mat::RED, 0xffffff) };
        b.box_(lamp, g + s * 0.757, x, y + 0.75, 0.075, 0.075, 0.006, color);
    }
    // The flaps stand open inside the housing and show above its middle.
    for o in [-0.06, 0.06] {
        b.box_(Mat::PAINT, g, x + o, y + 0.91, 0.01, 0.15, 0.4, line);
        b.box_(Mat::LIGHT, g, x + o, y + 0.99, 0.014, 0.016, 0.42, line);
        for d in [-0.2, 0.2] {
            b.box_(Mat::LIGHT, g + d, x + o, y + 0.91, 0.014, 0.15, 0.014, line);
        }
    }
}
/// A row of gates with fences and signs, in a room that is not a `Hall`. The way
/// out lies towards `out` along the line. Returns the middle of the wide gate.
pub fn gate_line(b: &Batch, st: &Platform, labels: &Signs, [gate, out]: [f64; 2], y: f64, [left, right]: [f64; 2], most: f64, blue: bool) -> f64 {
    let hall = Hall { y, gate, left, right, ..Hall::default() };
    // Silver ones with arms at 19203 and 19190, flaps under blue rails at 32234.
    let [x0, x1] = gates(b, &hall, Lane {
        arms: !blue,
        line: 0xc3c8c9,
        front: Front::Label,
        flap: false,
        wide: false,
        closed: true,
        kind: NineGate::Disc,
        rail: blue,
        ends: if blue { Ends::Blue } else { Ends::Steel },
        most,
        lid: None,
        pane: 0xa9d3cd,
        turn: false,
        bars: false,
        split: None,
    });
    let print = hall_signs(b, st, &Shades::default(), out < 0., None, false, false);
    let middle = (x0 + x1) / 2.;
    // Each side reads its own board: blue to the trains, yellow to the way out.
    for (side, key, w, h) in [(out, print.gates, 6.4, 0.4), (-out, print.out, 4.6, 0.43)] {
        let d = gate + side * 1.1;
        b.box_(Mat::RUBBER, d, middle, y + 2.42, w + 0.06, h + 0.06, 0.12, 0x24282b);
        b.face(key, d + side * 0.078, middle, y + 2.42, w, h, if side > 0. { PI } else { 0. }, WHITE, 0.);
        for o in [-0.42, 0.42] {
            b.box_(Mat::STEEL, d, middle + o * w, y + 2.72, 0.035, 0.18, 0.035, 0x7f888b);
        }
    }
    let d = gate + out * 1.2;
    let wide = face_width(&b.course, st, 1.73);
    b.box_(Mat::RUBBER, d, middle, y + 2.44, wide + 0.06, 0.55, 0.17, 0x131719);
    b.face(labels.led, d + out * 0.103, middle, y + 2.44, wide, 0.49, if out > 0. { PI } else { 0. }, WHITE, 0.);
    x1 - 0.68
}
/// Round glass booth beside the gates. Those of Seoul Metro have a brown base,
/// broad white uprights from the plinth to a flat round lid, and a glass door
/// between two of them: photographs 38748, 39647, 39519 and 36960. The blue
/// ones of Korail keep a white ledge under the glass and stand between blue
/// uprights under a deep white crown (36282, 36914).
fn booth(b: &Batch, hall: &Hall, color: u32, print: Mat) {
    const PALE: u32 = 0xf0f0ec;
    let &Hall { y, gate: d, right, .. } = hall;
    let x = right - 2.15;
    let r = 1.36;
    let blue = (color & 255) > (color >> 16) + 60;
    let [head, sill] = if blue { [2.16, 1.06] } else { [2.42, 1.04] };
    // A bent sheet round the booth, seen from outside.
    let bent = |key: Mat, [from, to]: [f64; 2], [low, high]: [f64; 2], out: f64, c: u32| {
        let n = js::max(1., js::ceil((to - from) / 0.3));
        let at = |t: f64, h: f64| b.coord(d + js::cos(t) * (r + out), x + js::sin(t) * (r + out), y + h);
        for i in js::range(0., n) {
            let t = from + (to - from) * i / n;
            let u = from + (to - from) * (i + 1.) / n;
            let mut p = [at(t, low), at(t, high), at(u, high), at(u, low)];
            let mut normal = p[1] - p[0];
            normal.cross(p[3] - p[0]);
            if normal.dot(p[0] - b.coord(d, x, y + low)) < 0. {
                p.reverse();
            }
            b.quad(key, p[0], p[1], p[2], p[3], c, 1.);
        }
    };
    b.pole(Mat::PAINT, d, x, y + 0.08, r + 0.14, 0.16, PALE);
    b.pole(Mat::PAINT, d, x, y + (0.16 + sill) / 2., r, sill - 0.16, color);
    b.pole(Mat::GLASS, d, x, y + (sill + head) / 2., r - 0.03, head - sill, 0xbfd9da);
    if blue {
        b.pole(Mat::PAINT, d, x, y + 0.26, r + 0.03, 0.2, PALE);
        b.pole(Mat::PAINT, d, x, y + 0.97, r + 0.06, 0.2, PALE);
        b.pole(Mat::PAINT, d, x, y + 2.31, r + 0.1, 0.3, PALE);
        for yaw in [PI, 0.] {
            b.wrap(print, d, x, y + 2.31, r + 0.108, 0.27, yaw, WHITE);
        }
    } else {
        b.pole(Mat::PAINT, d, x, y + 2.47, r + 0.2, 0.1, PALE);
        for yaw in [PI, 0.] {
            b.wrap(print, d, x, y + 2.25, r - 0.02, 0.2, yaw, WHITE);
        }
    }
    for i in js::range(0., 8.) {
        let t = PI * (i + 0.5) / 4.;
        b.pole(Mat::STEEL, d + js::cos(t) * r, x + js::sin(t) * r, y + (sill + head) / 2., 0.014, head - sill, 0xbfc5c6);
    }
    // Uprights on both sides of the door and of the window opposite.
    let half = if blue { 0.12 } else { 0.085 };
    for at in [0., PI] {
        for s in [-1., 1.] {
            let t = at + s * 0.46;
            let (out, tone) = if blue { (0.1, color) } else { (0.025, PALE) };
            bent(Mat::PAINT, [t - half, t + half], [0.16, head], out, tone);
        }
    }
    if !blue {
        bent(Mat::STEEL, [-0.37, 0.37], [0.18, sill], 0.012, 0xa9b2b3);
    }
    b.box_(Mat::PAINT, d, x, y + 1.1, 1.4, 0.05, 0.6, 0x9a8068);
    b.face(Mat::SHADOW, d, x, y + 0.03, 4., 4., 0., 0xffffff, -HALF);
}

/// Ticket office beside the gates: white boards, a coloured sill and
/// windows to all sides. Read off photographs 25040, 23688 and 30712.
fn office(b: &Batch, hall: &Hall, shade: u32, print: Mat) {
    let &Hall { y, gate, right, .. } = hall;
    let (a, z) = (gate - 1.9, gate + 2.2);
    let (l, r) = (right - 3.45, right - 0.02);
    let top = y + ROOM;
    let mid = (l + r) / 2.;
    let (sill, low, high) = (y + 0.94, y + 1.12, y + 2.08);
    const GROOVE: u32 = 0x83868a;
    let pale = tint(0xe9e9e4, 1.22);
    let across = |key: Mat, d: f64, u: f64, v: f64, c: Color| {
        b.quad(key, b.coord(d, l, u), b.coord(d, l, v), b.coord(d, r, v), b.coord(d, r, u), c, 1.);
    };
    // White boards lapped like weatherboarding, 10 cm each (18891, 19324).
    for [u, v] in [[y + 0.13, sill], [high, top]] {
        b.sweep(Mat::BASE, a, z, &[P(l, u), P(l, v)], pale, 1., 3.2);
        for d in [a, z] {
            across(Mat::BASE, d, u, v, pale);
        }
        for h in js::upto(u + 0.1, v - 0.02, 0.1) {
            b.sweep(Mat::BASE, a - 0.004, z + 0.004, &[P(l - 0.004, h), P(l - 0.004, h + 0.022)], GROOVE, 1., 3.2);
            for d in [a - 0.004, z + 0.004] {
                across(Mat::BASE, d, h, h + 0.022, color(GROOVE));
            }
        }
    }
    b.box_(Mat::BASE, gate + 0.15, mid, y + 0.065, r - l + 0.02, 0.13, z - a + 0.02, 0x2a2829);
    b.box_(Mat::PAINT, gate + 0.15, mid, (sill + low) / 2., r - l + 0.06, low - sill, z - a + 0.06, shade);
    // Behind the glass a lit room with a counter.
    b.box_(Mat::PAINT, gate + 0.15, mid + 0.5, (low + high) / 2., r - l - 1.1, high - low, z - a - 1., 0xd9dad6);
    b.sweep(Mat::GLASS, a, z, &[P(l, low), P(l, high)], 0xb9cdd2, 1., 3.2);
    for d in [a, z] {
        across(Mat::GLASS, d, low, high, color(0xb9cdd2));
    }
    for d in [a + 0.03, gate + 0.15, z - 0.03] {
        b.box_(Mat::STEEL, d, l + 0.02, (low + high) / 2., 0.06, high - low, 0.06, 0xc3c8c9);
    }
    for d in [a + 0.02, z - 0.02] {
        for x in [mid, r - 0.03] {
            b.box_(Mat::STEEL, d, x, (low + high) / 2., 0.06, high - low, 0.06, 0xc3c8c9);
        }
    }
    b.face(print, z + 0.012, mid, y + 2.36, 1.7, 0.36, PI, WHITE, 0.);
    b.face(print, a - 0.012, mid, y + 2.36, 1.7, 0.36, 0., WHITE, 0.);
    b.face(print, gate + 0.15, l - 0.012, y + 2.36, 1.7, 0.36, -HALF, WHITE, 0.);
}
/// Height of the vault over the paid side, a segment of a circle.
fn vault_at(&Hall { y, left, right, .. }: &Hall, rise: f64) -> impl Fn(f64) -> f64 + use<> {
    let half = (right - left) / 2.;
    let mid = (left + right) / 2.;
    let r = (half * half + rise * rise) / 2. / rise;
    move |x| y + ROOM + js::sqrt(js::max(0., r * r - js::pow(x - mid, 2.))) - r + rise
}
/// Vault with ribs, ducts and a row of spotlights. The suspended ceiling
/// outside the gates ends at `z` in a lattice girder (photographs 31906, 19324,
/// 33046).
#[allow(clippy::too_many_arguments)]
fn arched(b: &Batch, hall: &Hall, z: f64, rise: f64, wall: Color, key: Mat, pitch: f64, screen: Option<u32>, bars: f64) {
    const N: usize = 12;
    let &Hall { y, a, left, right, .. } = hall;
    let top = y + ROOM;
    let mid = (left + right) / 2.;
    let at = vault_at(hall, rise);
    let xs: [f64; N + 1] = std::array::from_fn(|i| left + (right - left) * i as f64 / N as f64);
    // A gable between the ceiling and the vault.
    let gable = |d: f64, key: Mat, c: Color, tile: f64| {
        for p in xs.windows(2) {
            b.quad(key, b.coord(d, p[0], top), b.coord(d, p[0], at(p[0])), b.coord(d, p[1], at(p[1])), b.coord(d, p[1], top), c, tile);
        }
    };
    if rise < 2. {
        // A shallow one of white slats with dark joints and a few downlights
        // (Galsan, photograph 23939).
        b.sweep(Mat::BASE, a, z, &xs.map(|x| P3(x, at(x), 1.7)), 0xdfe2dd, 1., 3.2);
        for d in js::upto(a + 0.5, z - 0.2, 0.9) {
            b.sweep(Mat::BASE, d, d + 0.03, &xs.map(|x| P(x, at(x) - 0.008)), 0x34383a, 1., 3.2);
        }
        for d in js::upto(a + 2.75, z - 1., 2.7) {
            for u in [-0.55, -0.2, 0.2, 0.55] {
                let x = mid + u * (right - mid);
                b.box_(Mat::LAMP, d, x, at(x) - 0.03, 0.2, 0.03, 0.2, 0xf4f6ff);
            }
        }
        for d in [a, z] {
            gable(d, key, wall, pitch);
        }
        return;
    }
    let skin = xs.map(|x| P3(x, at(x), 1.5 + 0.35 * js::abs(x - mid) / (right - mid)));
    b.sweep(Mat::BASE, a, z, &skin, 0xb4b8b3, 1., 3.2);
    let bay = (z - a) / js::round((z - a) / 2.4);
    for d in js::upto(a + bay / 2., z - 0.2, bay) {
        let (u, v) = (d - 0.09, d + 0.09);
        b.sweep(Mat::BASE, u, v, &xs.map(|x| P3(x, at(x) - 0.2, 1.55)), 0xc3c7c1, 1., 3.2);
        for p in xs.windows(2) {
            let (l, r) = (p[0], p[1]);
            for e in [u, v] {
                let (low, high) = (b.coord(e, l, at(l) - 0.2), b.coord(e, l, at(l)));
                b.quad(Mat::BASE, low, high, b.coord(e, r, at(r)), b.coord(e, r, at(r) - 0.2), 0xa3a7a2, 1.);
            }
        }
        // Braces lean from the ribs to the duct along the crown.
        if d + bay < z {
            for s in [-1., 1.] {
                let x = mid + s * (right - left) * 0.24;
                for foot in [d, d + bay] {
                    let head = b.coord(d + bay / 2., mid + s * 0.5, at(mid) - 0.3);
                    b.rod(Mat::BASE, b.coord(foot, x, at(x) - 0.2), head, 0.05, 0xc3c7c1, 0.);
                }
            }
        }
    }
    let h = at(mid);
    let duct = [P(mid - 0.5, h), P3(mid - 0.4, h - 0.42, 1.5), P3(mid + 0.4, h - 0.42, 1.5), P(mid + 0.5, h)];
    b.sweep(Mat::BASE, a, z, &duct, 0xc9ccc7, 1., 3.2);
    for s in [-1., 1.] {
        let x = mid + s * (right - left) * 0.37;
        let c = at(x) - 0.5;
        let pipe: [ProfilePoint; 9] = std::array::from_fn(|i| {
            let t = i as f64 * PI / 4.;
            P3(x + js::cos(t) * 0.32, c + js::sin(t) * 0.32, 1.25 - 0.3 * js::sin(t))
        });
        b.sweep(Mat::BASE, a, z, &pipe, 0xc3c7c2, 1., 3.2);
    }
    for d in js::upto(a + 0.8, z - 0.4, 1.25) {
        b.box_(Mat::LAMP, d, mid, h - 0.43, 0.24, 0.03, 0.24, 0xf4f6ff);
    }
    // Dark gable behind the end wall, panels over the edge of the low ceiling.
    gable(a, Mat::BASE, color(0x6a6d6c), 1.);
    gable(z, key, wall, pitch);
    for g in [0.02, 0.28] {
        b.box_(Mat::STEEL, z - 0.05, mid, top - g, right - left, 0.05, 0.06, 0x8b9092);
    }
    let parts = js::round((right - left) / 0.5);
    for i in js::range(0., parts) {
        let l = left + (right - left) * i / parts;
        let r = left + (right - left) * (i + 1.) / parts;
        let (p, q) = if i % 2. != 0. { (0.04, 0.27) } else { (0.27, 0.04) };
        b.rod(Mat::STEEL, b.coord(z - 0.05, l, top - p), b.coord(z - 0.05, r, top - q), 0.018, 0x8b9092, 0.);
    }
    b.box_(Mat::PAINT, z - 0.6, mid, top + 0.06, right - left, 0.24, 0.2, 0xe9ebe8);
    if let Some(screen) = screen {
        let (at, high) = (y + 0.13 + (ROOM - 0.23) / 2., ROOM - 0.23);
        b.box_(Mat::PAINT, a + 0.05, mid, at, 5.4, high, 0.08, screen);
        for i in js::range(1., 6.) {
            b.box_(Mat::RUBBER, a + 0.093, mid - 2.7 + i * 0.9, at, 0.02, high, 0.006, 0x6d6a62);
        }
        for i in js::range(0., bars) {
            b.box_(Mat::LAMP, a + 0.12, mid + (i - (bars - 1.) / 2.) * 0.72, y + 1.5, 0.12, 2.4, 0.05, 0xf4f6ff);
        }
    }
}
/// Panes that look bright from below.
fn skylight(b: &Batch) {
    if !b.kit.has(DAYLIGHT) {
        b.kit.set("arex-skylight", Material { color: color(0xc5e7ff), ..Material::basic() });
    }
}
/// The way out under a glazed vault: high white walls, beams across and a grid
/// of green steel (Incheon Bus Terminal, photographs 23972, 23987, 29106).
fn atrium(b: &Batch, hall: &Hall, a: f64, tall: f64) {
    const N: usize = 12;
    const TEAL: u32 = 0x86aca3;
    const PALE: u32 = 0xecedea;
    let &Hall { y, z, left, right, .. } = hall;
    let top = y + ROOM;
    let high = y + tall;
    let mid = (left + right) / 2.;
    skylight(b);
    let arc = vault_at(hall, 3.);
    let at = |x: f64| arc(x) + (high - top);
    let xs: [f64; N + 1] = std::array::from_fn(|i| left + (right - left) * i as f64 / N as f64);
    for x in [left, right] {
        b.sweep(PAVING, a, z, &[P3(x, top, 1.1), P3(x, high, 1.25)], PALE, PAVING_PITCH, 3.2);
    }
    b.sweep(DAYLIGHT, a, z, &xs.map(|x| P(x, at(x))), 0xfff6ea, 1., 3.2);
    for &x in &xs[1..N] {
        let bar = [P(x - 0.045, at(x) - 0.02), P(x - 0.045, at(x) - 0.15), P(x + 0.045, at(x) - 0.15), P(x + 0.045, at(x) - 0.02)];
        b.sweep(Mat::BASE, a, z, &bar, TEAL, 1., 3.2);
    }
    let bays = js::round((z - a) / 1.05);
    for i in js::range_to(0., bays) {
        let d = a + (z - a) * i / bays;
        let (w, deep) = if i % 4. != 0. { (0.045, 0.14) } else { (0.1, 0.24) };
        b.sweep(Mat::BASE, js::max(a, d - w), js::min(z, d + w), &xs.map(|x| P3(x, at(x) - deep, 1.15)), TEAL, 1., 3.2);
    }
    for (d, key, tone) in [(a, PAVING, PALE), (z, Mat::BASE, 0xc9d2cf)] {
        for p in xs.windows(2) {
            let (l, r) = (p[0], p[1]);
            b.quad(key, b.coord(d, l, top), b.coord(d, l, at(l)), b.coord(d, r, at(r)), b.coord(d, r, top), tone, PAVING_PITCH);
        }
    }
    // Beams bow slightly and run from wall to wall under the glass.
    let across = js::max(1., js::round((z - a) / 5.4));
    let bow = |x: f64| high - 0.75 + 0.35 * (1. - js::pow((x - mid) / (right - mid), 2.));
    for i in js::range(0., across) {
        let d = a + (z - a) * (i + 0.6) / across;
        for (h, k) in [(0., 0.85), (0.78, 1.1)] {
            b.sweep(Mat::BASE, d - 0.45, d + 0.45, &xs.map(|x| P3(x, bow(x) + h, k)), TEAL, 1., 3.2);
        }
        for e in [d - 0.45, d + 0.45] {
            for p in xs.windows(2) {
                let (l, r) = (p[0], p[1]);
                let (low, up) = (b.coord(e, l, bow(l)), b.coord(e, l, bow(l) + 0.78));
                b.quad(Mat::BASE, low, up, b.coord(e, r, bow(r) + 0.78), b.coord(e, r, bow(r)), TEAL, 1.);
            }
        }
    }
    // Round floodlights along both walls.
    for d in js::upto(a + 1.5, z - 1., 3.) {
        for (x, s) in [(left, 1.), (right, -1.)] {
            b.box_(Mat::STEEL, d, x + s * 0.1, top + 0.45, 0.2, 0.2, 0.2, 0xc3c8c9);
            b.box_(Mat::LAMP, d, x + s * 0.21, top + 0.45, 0.02, 0.15, 0.15, 0xf4f6ff);
        }
    }
}
/// Platform walls that go on through the ceiling to the floor of the hall.
fn open_walls(b: &Batch, hall: &Hall, wall: Color, key: Mat, pitch: f64) {
    let Some(open) = hall.open else { return };
    let [w0, w1] = hall.well;
    for x in [hall.left, hall.right] {
        b.sweep(key, w0, w1, &[P(x, open.under - 0.02), P3(x, hall.y, 0.8)], wall, pitch, 3.2);
    }
}

/// A tiled sheet across the hall.
struct Sheets<'a>(&'a Batch);
#[allow(clippy::too_many_arguments)]
impl Sheets<'_> {
    fn draw<'c>(&self, key: Mat, d: f64, l: f64, r: f64, low: f64, high: f64, color: impl Into<Shade<'c>>, tile: f64) {
        let b = self.0;
        b.quad(
            key,
            b.coord(d, l, low),
            b.coord(d, l, high),
            b.coord(d, r, high),
            b.coord(d, r, low),
            color,
            tile,
        );
    }
}
/// How clearly the stone of a hall shows the lamps. In the halls of lines 1 to 8
/// they are hardly more than a soft sheen (29668, 30074, 21443). Polished
/// platforms go on upstairs, and the Bundang line and others show crisp
/// images (30170, 30473, 25855).
fn hall_shine(code: &str, id: &str) -> f64 {
    if let Some(own) = floor_hue::hall(code, id) {
        return own.shine;
    }
    if plain_halls() {
        return 3.;
    }
    floor_hue::hall_stone(code, id, paint(code, id).is_some_and(|p| p.tiled)).1
}
/// What a worker needs to build the hall of a finished station.
pub struct Upstairs {
    pub hall: Arc<Hall>,
    /// The station on the course of the hall.
    pub st: Platform,
    pub dress: Dress,
    pub labels: Signs,
    /// The route map and the posters, painted here where no wall of the
    /// platform carries them.
    pub sheets: Vec<Sheet>,
    pub outdoor: bool,
}
impl Upstairs {
    /// `ground` is the height of the terrain.
    pub fn build(&self, c: &Arc<Course>, kit: &Arc<Surfaces>, ground: &dyn Fn(f64, f64) -> f64) -> Model {
        let c = self.hall.lane.as_ref().map_or(c, |lane| &lane.course);
        let b = Batch::new(c, kit, "Ticket hall").turned(self.hall.turned());
        *b.lamps.borrow_mut() = Some(vec![]);
        let hall = &*self.hall;
        build_hall(&b, &self.st, hall, &self.dress, &self.labels);
        let lamps = b.lamps.take().unwrap_or_default();
        let wells = hall.openings();
        let sides = hall.holes();
        let holes: Vec<_> = wells.flat_map(|[from, to]| sides.iter().map(move |&[left, right]| Hole { from, to, left, right })).collect();
        mirror_lamps(&b, &lamps, &[Floor { left: hall.left, right: hall.right, a: hall.a, z: hall.end() }], hall.y, hall_shine(&c.line.code, &self.st.stop.code), &holes);
        hall_footing(&b, &self.st, hall, ground);
        for sheet in self.sheets.iter().filter(|s| b.uses(s.key) && !kit.has(s.key)) {
            sheet.paint(kit);
        }
        let mut model = b.finish();
        // Above the ground the walls and the ceiling keep the sun out.
        if self.outdoor {
            for draw in &mut model.draws {
                if draw.receive_shadow && !kit.material(draw.material).transparent {
                    draw.cast_shadow = true;
                }
            }
        }
        model
    }
}
/// The middle of the aisle beside the openings between `left` and `right`
/// that is nearest to `lane` of those at least a metre and a half wide, or of
/// the widest.
pub(super) fn free_aisle(left: f64, right: f64, holes: &[[f64; 2]], lane: f64) -> f64 {
    let edges: Vec<_> = [left].into_iter().chain(holes.iter().flatten().copied()).chain([right]).collect();
    let gaps: Vec<_> = edges.chunks_exact(2).map(|e| (e[1] - e[0], (e[0] + e[1]) / 2.)).collect();
    let near = |p: &&(f64, f64), q: &&(f64, f64)| js::abs(p.1 - lane).total_cmp(&js::abs(q.1 - lane));
    let wide = gaps.iter().filter(|g| g.0 > 1.5).min_by(near);
    wide.or_else(|| gaps.iter().max_by(|p, q| p.0.total_cmp(&q.0))).map_or(lane, |g| g.1)
}
/// Everything above the platform ceiling, apart from the stairs.
pub fn build_hall(b: &Batch, st: &Platform, hall: &Hall, dress: &Dress, labels: &Signs) {
    let &Hall { y, a, z, gate, left, right, well: [w0, w1], mouths, moving, rear, open, .. } = hall;
    let flights = &hall.flights;
    let finish = &dress.finish;
    let line = &b.course.line;
    let (code, id) = (&*line.code, &*st.stop.code);
    let mut paint = paint(code, id).unwrap_or_else(|| if hall.doors || hall.windows.is_some() || super::stations::gyeongui_rooms::over_tracks(code, id) { bare_hall() } else { Paints::default() });
    if super::stations::maglev_hall::here(code) {
        maglev_look(&mut paint, id);
    }
    let rail = rail_hall(code, id);
    if let Some(rail) = rail {
        paint.shades.wall = rail.wall.or(paint.shades.wall);
        paint.shades.post = rail.post.or(paint.shades.post);
        if rail.painted {
            paint.shell = Some(Clad::Panel);
        }
        if rail.square {
            paint.column = Some(Column::Square);
        }
        if rail.clear {
            paint.column = Some(Column::None);
        }
        paint.pattern = rail.pattern.unwrap_or(paint.pattern);
        paint.spot = rail.spot.or(paint.spot);
        paint.shades.inlay = rail.inlay.or(paint.shades.inlay);
        // Not warmed: made yellower here, red was 1.32 of blue on screen, against
        // 1.11 in photographs of 46 halls (linear, medians).
        paint.shades.floor = Some(rail.floor.or(paint.shades.floor).unwrap_or(dress.floor));
        paint.shades.wall = Some(rail_halls::wall_shade(paint.shades.wall.unwrap_or(dress.wall)));
        paint.shades.machine = super::stations::gyeongui_sites::cabinet(code, id).or(paint.shades.machine);
        if let Some(color) = super::stations::gyeongui_sites::desk(code, id) {
            paint.open = false;
            paint.shades.booth = Some(color);
        }
    }
    // The tubes of Deungchon lie across the hall: 32396, 32397, 39311.
    if !WEB_LOOK && code.starts_with("K9") && id == "909" {
        paint.lights = None;
    }
    if code.starts_with("K9") && nine_wells::granite_foot(id) {
        paint.shades.dado = Some(nine_wells::DADO);
        paint.dado_top = Some(nine_wells::DADO_TOP);
        paint.clean = true;
    }
    let paint = paint;
    let shades = &paint.shades;
    let dado_top = paint.dado_top.unwrap_or(1.2);
    // Pale walls of the Incheon lines without a stripe come out greyer than photographed.
    let wall = shades.wall.unwrap_or(dress.wall);
    let wall = if paint.bare && matches!(code, "Ka" | "Kb" | "Ki") { tint(wall, 1.24) } else { color(wall) };
    let grain = floor_hue::hall(code, id);
    let slate = grain.map(|g| g.floor).filter(|_| grain.is_some_and(|g| g.stone == SLATE_PAVING));
    let slab = slate.or(shades.floor).or(grain.map(|g| g.floor)).unwrap_or(dress.floor);
    let measured = slate.is_none() && matches!(code.get(..2), Some("K1" | "Kc" | "Kf"));
    let slab = if measured && is_korail(line, id, st.outside) { rail_halls::cool_stone(slab) } else { slab };
    // Two lines with halls of their own, see own_halls.rs.
    let own = matches!(code, "Ke" | "Km");
    // A short hall has no room for some of the parts along its walls.
    let fits = |d: f64, half: f64| d - half > a && d + half < z;
    let top = y + hall.high.unwrap_or(ROOM);
    let facing = rail.and_then(|r| r.cladding).or(paint.cladding).unwrap_or(finish.wall);
    let (key, pitch) = (facing.material(), facing.pitch());
    let mut print = hall_signs(b, st, shades, hall.turn.is_some(), hall_ways(&b.course, st, hall), hall.opposite().is_some(), false);
    // Whether the stairs of the train's own platform, those nearest its track,
    // lie to the right of the others as seen from outside the gates.
    let track = if hall.turn.is_some() { left + right } else { 0. };
    let own_stairs = flights.iter().map(|f| f.x).min_by(|p, q| js::abs(p - track).total_cmp(&js::abs(q - track))).unwrap_or(0.);
    let swap = own_stairs < flights.iter().map(|f| f.x).sum::<f64>() / js::max(1., flights.len() as f64);
    let rail_print = rail.map(|_| rail_halls::rail_prints(b, st, &board_exits(&b.course, st), swap));
    if let Some(own) = &rail_print {
        print.tracks = own.tracks;
        print.each = None;
        print.out = own.out;
    }
    if let Some([tracks, gates]) = rail_halls::neunggok_boards(b, st, swap) {
        print.tracks = tracks;
        print.each = None;
        print.gates = gates;
    }
    // Distance of both rows of columns from the walls.
    let over = line1_roofs::roof_of(code, id);
    let aisle = (right - left) * line1_roofs::aisle_share(over).unwrap_or(if flights.len() == 1 { 0.27 } else { 0.34 });
    // Polished 0.6 m slabs, or matt tiles of 0.4 m.
    if paint.marbled || paint.shell == Some(Clad::Brick) {
        super::platform_finish::finish_materials(&b.kit);
    }
    let (dado_key, dado_pitch) = if paint.marbled { (mat("wall-marble"), MARBLE_PITCH) } else { (PAVING, PAVING_PITCH) };
    let (stone, slabs) = match &grain {
        _ if paint.marbled => (dado_key, dado_pitch),
        _ if let Some(fans) = line2_halls::fans(b, id) => (fans, FANS_PITCH),
        Some(own) => (own.stone, GRAIN_PITCH),
        None if WEB_LOOK && paint.tiled => (PAVING, PAVING_PITCH),
        None => (floor_hue::hall_stone(code, id, paint.tiled).0, if paint.tiled { PAVING_PITCH } else { 2.4 }),
    };
    let [ground_light, roof_light] = grain.map_or([1.; 2], |g| [g.ground, g.roof]);
    let holes = hall.holes();
    // Where the last opening ends.
    let opposite = hall.opposite();
    let landing = opposite.or(moving).map_or(w1, |m| m[1]);
    // Light falls off slightly between the rows of tubes and towards the walls.
    let lit = |d: f64, _: f64, _: f64| ground_light * (1.02 + 0.1 * js::cos((d - gate) * PI / 1.5));
    let inner = inner_floor(code, id);
    let lay = |u: f64, v: f64, l: f64, r: f64, h: f64| {
        // Counted from the wall, or the joints would jump beside the openings of the stairs.
        let u_start = if WEB_LOOK { 0. } else { l - left };
        let shine = Sweep { lum: Some(&lit), u_start, ..Sweep::default() };
        match inner.filter(|_| u < gate) {
            None => b.sweep_with(stone, u, v, &[P(l, h), P(r, h)], slab, slabs, 3.2, shine),
            Some(inner) => {
                let change = js::min(v, gate);
                b.sweep_with(stone, u, change, &[P(l, h), P(r, h)], inner, slabs, 3.2, Sweep { lum: Some(&lit), u_start, ..Sweep::default() });
                b.sweep_with(stone, change, v, &[P(l, h), P(r, h)], slab, slabs, 3.2, shine);
            }
        }
    };
    match rear {
        Some([r0, _]) if opposite.is_some() => {
            lay(a, w0, left, right, y);
            lay(w1, r0, left, right, y);
        }
        Some([r0, r1]) => {
            lay(a, r0, left, right, y);
            lay(r1, w0, left, right, y);
        }
        None => lay(a, w0, left, right, y),
    }
    lay(landing, z, left, right, y);
    let wells: Vec<[f64; 2]> = hall.openings().collect();
    for &[u, v] in &wells {
        let mut from = left;
        for &[l, r] in holes.iter().chain([&[right, right]]) {
            if l > from + 0.01 {
                lay(u, v, from, l, y);
            }
            from = r;
        }
    }
    // The landing between the two openings lies just over that of the stairs.
    if let Some(moving) = moving {
        lay(w1, moving[0], left, right, y + 0.003);
    }
    inlays(b, hall, &paint, stone, slabs, landing, inner.is_some());
    if inner.is_some() {
        inner_fields(b, hall, landing, stone, slabs);
    }
    // Tactile path from the stairs through the wide gate to both exits.
    let ochre = b.course.line.code.starts_with("K9") && !WEB_LOOK;
    let ribs = floor_hue::stone_way(code, id);
    let guide = |key: Mat, u: f64, v: f64, l: f64, r: f64| {
        let (key, tone) = match key {
            Mat::BUMPS if ochre => (Mat::OCHRE_BUMPS, 0xfff7ea),
            Mat::RIBS if ochre => (Mat::OCHRE_RIBS, 0xfff7ea),
            Mat::RIBS if let Some(tone) = ribs => (Mat::STONE_RIBS, tone),
            _ => (key, TACTILE_TINT),
        };
        b.sweep(key, u, v, &[P(l, y + 0.012), P(r, y + 0.012)], tone, 0.3, 3.2);
    };
    let across = |u: f64, v: f64, p: f64, q: f64| guide(Mat::RIBS, u, v, js::min(p, q) - 0.15, js::max(p, q) + 0.15);
    let number = id.parse::<f64>().unwrap_or(f64::NAN);
    let digit = code.strip_prefix('K').and_then(|n| n.bytes().next()).unwrap_or(0);
    let korail = matches!(digit, b'1' | b'c' | b'f' | b'h') && is_korail(line, id, st.outside);
    let nine = digit == b'9';
    let exits_here = exit_numbers(&b.course, st);
    let exits_known = exit_count(&b.course, st, &exits_here);
    let split = paint.split.filter(|_| !WEB_LOOK);
    let row = |at: &Hall| gates(b, at, Lane {
        arms: paint.gates.map_or(!korail && (paint.turn || matches!(digit, b'1'..=b'4')), |g| matches!(g, Gates::Arms | Gates::Bars)),
        line: match paint.gates {
            _ if paint.turn => 0xa8322c,
            Some(Gates::Bars) => 0xc3c8c9,
            _ if code.starts_with("K1") => turnstile::ARMS,
            _ => dress.line,
        },
        front: turnstile::front_of(id, korail),
        flap: paint.gates == Some(Gates::Flap),
        // Ganseok has steel ones only (30864).
        wide: korail && matches!(paint.gates, Some(Gates::Bars | Gates::Arms)) && (WEB_LOOK || !code.starts_with("K1") || id != "155"),
        // 갈린 개찰구는 안내소의 자리까지 뻗는다. 하남시청의 개찰구 곁에는 안내소가 없다(42813, 44438).
        closed: split.is_some() || paint.open && shades.counter.is_none(),
        kind: NineGate::of(id),
        rail: paint.gates.map_or(korail, |g| g == Gates::Blue),
        ends: rail.map_or_else(|| line1_halls::gate_ends(code, id), |r| r.ends),
        most: paint.lanes.unwrap_or_else(|| hall_lanes(code, id, exits_known)),
        lid: shades.lid,
        pane: shades.rail.unwrap_or(0xa9d3cd),
        turn: paint.turn,
        // Guri has panes of glass (31051).
        bars: korail && matches!(code.get(..2), Some("K1" | "Kc" | "Kf")) && id != "K123",
        split,
    });
    let [x0, x1] = row(hall);
    let lane = x1 - 0.68;
    // 계단에서 개찰구 앞까지 가는 줄. 갈린 개찰구에서만 넓은 칸의 줄과 다르다.
    let approach = if split.is_some() { beside_holes(hall, lane) } else { lane };
    // 계단 앞에서 옆으로 꺾는 줄의 두 가장자리.
    let [out, past] = opposite.map_or([2.4, 2.7], |[r0, _]| {
        let out = js::min(2.4, (r0 - w1) / 2. - 0.15);
        [out, out + 0.3]
    });
    if let Some(Open { reach, middle, .. }) = open {
        // From the tops of both short flights to the middle, then on to the gates.
        let x = (left + right) / 2.;
        guide(Mat::RIBS, middle - 0.15, middle + 0.15, left + reach + 0.3, right - reach - 0.3);
        for o in [-1., 1.] {
            let at = x + o * ((right - left) / 2. - reach - 0.17);
            guide(Mat::BUMPS, middle - 1., middle + 1., at - 0.15, at + 0.15);
        }
        guide(Mat::RIBS, middle + 0.15, w1 + 2.4, x - 0.15, x + 0.15);
        if js::abs(x - lane) > 0.3 {
            across(w1 + 2.4, w1 + 2.7, x, lane);
        }
    } else {
        for flight in flights.iter().filter(|_| nine_wells::ours(b)) {
            let share = super::nine_station::share(hall, flight, id, 1.);
            for [u, v, x, wide] in nine_wells::pads(&share) {
                guide(Mat::BUMPS, w1 + u, w1 + v, x - wide / 2., x + wide / 2.);
            }
            let x = share.walk();
            if share.stairs.is_some() {
                guide(Mat::RIBS, w1 + 0.6, w1 + 2.4, x - 0.15, x + 0.15);
            }
            across(w1 + 2.4, w1 + 2.7, x, lane);
        }
        for &Flight { x, width, .. } in flights.iter().filter(|_| !nine_wells::ours(b)) {
            guide(Mat::BUMPS, w1 + 0.3, w1 + 0.6, x - width / 2., x + width / 2.);
            if moving.is_some() {
                across(w1 + 0.8, w1 + 1.1, x, lane);
                continue;
            }
            guide(Mat::RIBS, w1 + 0.6, w1 + out, x - 0.15, x + 0.15);
            if js::abs(x - approach) > 0.3 {
                across(w1 + out, w1 + past, x, approach);
            }
        }
    }
    if let Some([r0, _]) = opposite {
        // 마주 보는 두 계단의 길은 그 가운데의 같은 줄에서 만난다.
        for &Flight { x, width, .. } in flights {
            guide(Mat::BUMPS, r0 - 0.6, r0 - 0.3, x - width / 2., x + width / 2.);
            guide(Mat::RIBS, r0 - out, r0 - 0.6, x - 0.15, x + 0.15);
        }
    } else if let Some([r0, _]) = rear {
        // Round the parapet of the flights behind, and on between both rows to
        // the path from those ahead.
        let aside = free_aisle(left, right, &holes, lane);
        for flight in flights.iter().filter(|_| nine_wells::ours(b)) {
            let share = super::nine_station::share(hall, flight, id, -1.);
            for [u, v, x, wide] in nine_wells::pads(&share) {
                guide(Mat::BUMPS, r0 - v, r0 - u, x - wide / 2., x + wide / 2.);
            }
            let x = share.walk();
            if share.stairs.is_some() {
                guide(Mat::RIBS, r0 - 2.4, r0 - 0.6, x - 0.15, x + 0.15);
            }
            across(r0 - 2.7, r0 - 2.4, x, aside);
        }
        for &Flight { x, width, .. } in flights.iter().filter(|_| !nine_wells::ours(b)) {
            guide(Mat::BUMPS, r0 - 0.6, r0 - 0.3, x - width / 2., x + width / 2.);
            guide(Mat::RIBS, r0 - 2.4, r0 - 0.6, x - 0.15, x + 0.15);
            across(r0 - 2.7, r0 - 2.4, x, aside);
        }
        guide(Mat::RIBS, r0 - 2.4, w1 + 2.4, aside - 0.15, aside + 0.15);
        across(w1 + 2.4, w1 + 2.7, aside, lane);
    }
    let start = if moving.is_some() { w1 + 1.1 } else { w1 + past };
    if split.is_some() {
        let turn = gate - BEND;
        guide(Mat::RIBS, start, turn - 0.15, approach - 0.15, approach + 0.15);
        across(turn - 0.15, turn + 0.15, approach, lane);
        guide(Mat::RIBS, turn + 0.15, gate - 0.9, lane - 0.15, lane + 0.15);
    } else {
        guide(Mat::RIBS, start, gate - 0.9, lane - 0.15, lane + 0.15);
    }
    guide(Mat::RIBS, gate + 0.9, z - 3.3, lane - 0.15, lane + 0.15);
    guide(Mat::RIBS, z - 3.3, z - 3., js::min(lane, mouths[0]) - 0.15, js::max(lane, mouths[1]) + 0.15);
    for x in mouths {
        guide(Mat::RIBS, z - 3., z - 0.7, x - 0.15, x + 0.15);
        guide(Mat::BUMPS, z - 0.6, z - 0.3, x - MOUTH_WIDTH / 2., x + MOUTH_WIDTH / 2.);
    }
    // Shops are let into the walls outside the gates.
    let plan = hall_plan(code, id).filter(|_| paint.garden.is_none());
    let bays = hall_bays(hall, plan.as_deref());
    // Whether `half` on both sides of `d` is free on the left or right wall.
    // 마주 보는 계단이 있으면 두 구멍과 그 사이의 벽도 비워 둔다. 끝 벽의 문으로 들면 첫 구멍이 없으므로 문 뒤의 벽은 쓴다.
    let shut = opposite.map(|[r0, r1]| [if hall.doors { r0 } else { w0 } - 0.2, r1 + 0.2]);
    // 사진대로 세우는 안쪽 승강기의 자리에는 광고와 노선도를 걸지 않는다.
    let shaft = super::stations::k4_gwacheon::inner_lift(code, id).map(|at| [gate + at - 1.3, gate + at + 1.3]);
    // 충무로에서는 왼쪽 벽에만 선다.
    let lone = super::stations::k4_centre::inner_lift(code, id).map(|at| [gate + at - 1.3, gate + at + 1.3]);
    let bare = |d: f64, half: f64, side: usize| {
        bays[side].iter().all(|bay| d + half < bay.u || d - half > bay.v)
            && shut.iter().chain(&shaft).chain(lone.iter().filter(|_| side == 0)).all(|&[u, v]| d + half < u || d - half > v)
    };
    // Walls with a black skirting and a stripe of the line colour.
    for (i, (x, s)) in [(left, 1.), (right, -1.)].into_iter().enumerate() {
        let [u, v] = hall.windows.map_or([z, z], |w| w[i]);
        let whole = [P3(x, y, 0.82), P(x, y + 1.2), P3(x, top, 0.92)];
        for [p, q] in whole_wall(&bays[i], a, u) {
            b.sweep(key, p, q, &whole, wall, pitch, 3.2);
        }
        for bay in bays[i].iter().filter(|bay| bay.stand.shop()) {
            b.sweep(key, bay.u, bay.v, &[P(x, y + HEAD), P3(x, top, 0.92)], wall, pitch, 3.2);
        }
        if v > u {
            let frame = shades.frame.unwrap_or(0xe9ebea);
            // Tall windows run from the floor to the ceiling of a high hall.
            let (sill, head) = if hall.high.is_some() { (y + 0.16, top - 0.3) } else { (y + 0.86, y + 2.42) };
            let n = js::round((v - u) / 1.4);
            b.sweep(key, v, z, &whole, wall, pitch, 3.2);
            b.sweep(key, u, v, &[P3(x, y, 0.82), P(x, sill)], wall, pitch, 3.2);
            b.sweep(key, u, v, &[P(x, head), P3(x, top, 0.92)], wall, pitch, 3.2);
            b.sweep(Mat::GLASS, u, v, &[P(x, sill), P(x, head)], 0xc4d6d8, 1., 3.2);
            for h in [sill, head] {
                b.box_(Mat::PAINT, (u + v) / 2., x + s * 0.03, h, 0.16, 0.06, v - u, frame);
            }
            for j in js::range_to(0., n) {
                b.box_(Mat::PAINT, u + (v - u) * j / n, x + s * 0.01, (sill + head) / 2., 0.1, head - sill, 0.07, frame);
            }
        }
        for [p, q] in whole_wall(&bays[i], a, z) {
            b.sweep(Mat::BASE, p, q, &[P(x + s * 0.012, y), P(x + s * 0.012, y + 0.13)], foot_color(b), 1., 3.2);
        }
        if !paint.bare {
            let stripe = [P(x + s * 0.012, top - 0.4), P(x + s * 0.012, top - 0.28)];
            b.sweep(Mat::PAINT, a, z, &stripe, dress.line, 1., 3.2);
        }
    }
    if let Some(color) = shades.staves {
        // Groups of five, as on the walls of Euljiro 3-ga (25811).
        let [low, high] = STAVES;
        for (i, (x, s)) in [(left, 1.), (right, -1.)].into_iter().enumerate() {
            for d in js::range(0., js::floor((z - a - 1.) / 2.4)).flat_map(|k| js::range(0., 5.).map(move |j| a + 0.6 + k * 2.4 + j * 0.2)) {
                if whole_wall(&bays[i], a, z).into_iter().any(|[p, q]| d > p && d + 0.1 < q) {
                    b.sweep(Mat::PAINT, d, d + 0.1, &[P(x + s * 0.008, y + low), P(x + s * 0.008, y + high)], color, 1., 3.2);
                }
            }
        }
    }
    if let (Some(rail), Some(stripe)) = (rail, shades.stripe) {
        rail_halls::rail_belts(b, hall, rail.belts, stripe, hall.windows.unwrap_or([[z, z]; 2]));
    }
    if hall.windows.is_none() {
        line2_halls::hall_walls(b, id, hall, top, facing, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        super::stations::k6_centre::walls(b, id, hall, top, facing, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        super::stations::k6_west::walls(b, id, hall, top, facing, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        super::stations::k6_end::walls(b, id, hall, facing, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        super::stations::k4_centre::walls(b, id, hall, top, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        super::stations::k1i_survey::walls(b, id, hall, top, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        super::stations::ki1_survey::walls(b, id, hall, top, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        super::stations::ki1_centre::walls(b, id, hall, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        super::stations::ki1_songdo::walls(b, id, hall, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        super::stations::k1i_bupyeong::walls(b, id, hall, top, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        super::stations::k1i_incheon::walls(b, id, hall, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        super::stations::ki2_survey::walls(b, id, hall, top, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        super::stations::ki2_south::walls(b, id, hall, top, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        super::stations::k3_survey::walls(b, id, hall, top, facing, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        super::stations::k1s_survey::walls(b, id, hall, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        super::stations::k1s_anyang::walls(b, id, hall, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        super::stations::k1s_cheonan::walls(b, id, hall, &[0, 1].map(|i| whole_wall(&bays[i], a, z)));
        line2_halls::hall_pictures(b, id, hall, top, &bare);
    }
    if let Some(stripe) = shades.stripe.filter(|_| rail.is_none()) {
        rail_halls::rail_belts(b, hall, line1_halls::wall_belts(code, id), stripe, hall.windows.unwrap_or([[z, z]; 2]));
    }
    open_walls(b, hall, wall, key, pitch);
    let sheets = Sheets(b);
    // Some halls have stone along the foot of the walls and columns.
    if let Some(dado) = shades.dado {
        // Tiles with an uneven edge stand there at Daegok.
        let tiled = hall.windows.is_none() && super::stations::k3_survey::tiled_foot(b, id);
        for (i, (x, s)) in [(left, 1.), (right, -1.)].into_iter().enumerate().filter(|_| !tiled) {
            for [p, q] in whole_wall(&bays[i], a, z) {
                b.sweep(dado_key, p, q, &[P(x + s * 0.008, y + 0.13), P(x + s * 0.008, y + dado_top)], dado, dado_pitch, 3.2);
            }
        }
        // 계단이 문으로 드는 벽에서는 문 사이에만 붙인다(오류동). 문을 가로지르면 그 높이의 턱이 길을 막는다.
        if WEB_LOOK || !hall.doors {
            sheets.draw(dado_key, a + 0.008, left, right, y + 0.13, y + dado_top, dado, dado_pitch);
        }
    }
    // Outside the gates some halls are open to the storey above. A pale beam
    // runs round the opening at the height of its floor.
    let tall = hall.rise();
    let loft = if tall > 0. { hall.loft() } else { z };
    let top_at = |d: f64| if d > loft { top + tall } else { top };
    // Only the hall of Line 9 with a storey above has a vault instead of columns.
    let vault = nine && tall > 0.;
    if tall > 0. {
        // The walls of the Goldline go up without a beam.
        let beam = (!own).then_some(if vault { 0xc9cbca } else { 0xdcd3b8 });
        storey(b, hall, paint.gallery, loft, top, top + tall, beam, wall, key, pitch);
    }
    let mut side = left;
    let mut doors: Vec<[f64; 2]> = if hall.doors { flights.iter().map(door_span).collect() } else { vec![] };
    js::sort_by(&mut doors, |p, q| p[0] - q[0]);
    let panes = line1_halls::end_windows(code, id, hall);
    for [l, r] in doors.into_iter().chain([[right, right]]) {
        let mut from = side;
        for &[u, v] in panes.iter().filter(|p| p[0] > side && p[1] < l) {
            sheets.draw(key, a, from, u, y, top, wall, pitch);
            sheets.draw(key, a, u, v, y, y + line1_halls::SILL, wall, pitch);
            sheets.draw(key, a, u, v, y + DOOR_HEAD, top, wall, pitch);
            line1_halls::end_window(b, hall, [u, v]);
            from = v;
        }
        sheets.draw(key, a, from, l, y, top, wall, pitch);
        sheets.draw(Mat::BASE, a + 0.012, side, l, y, y + 0.13, foot_color(b), 1.);
        if let Some(dado) = shades.dado.filter(|_| !WEB_LOOK && hall.doors && l - side > 0.01) {
            sheets.draw(dado_key, a + 0.008, side, l, y + 0.13, y + dado_top, dado, dado_pitch);
        }
        if r > l {
            sheets.draw(key, a, l, r, y + DOOR_HEAD, top, wall, pitch);
            for x in [l, r] {
                b.box_(Mat::STEEL, a - 0.08, x, y + DOOR_HEAD / 2., 0.08, DOOR_HEAD, 0.24, 0xb9bdbe);
            }
            b.box_(Mat::STEEL, a - 0.08, (l + r) / 2., y + DOOR_HEAD, r - l + 0.08, 0.08, 0.24, 0xb9bdbe);
        }
        side = r;
    }
    let mut from = left;
    let head = y + 2.48;
    for (k, x) in mouths.into_iter().chain([right + MOUTH_WIDTH / 2.]).enumerate() {
        let l = x - MOUTH_WIDTH / 2.;
        // 반대쪽 개찰구로 트인 자리.
        if k == 1 && hall.back.is_some() {
            sheets.draw(key, z, l, l + MOUTH_WIDTH, head, top, wall, pitch);
            from = l + MOUTH_WIDTH;
            continue;
        }
        sheets.draw(key, z, from, l, y, top, wall, pitch);
        sheets.draw(Mat::BASE, z - 0.012, from, l, y, y + 0.13, foot_color(b), 1.);
        if let Some(dado) = shades.dado.filter(|_| l - from > 0.01) {
            sheets.draw(dado_key, z - 0.008, from, l, y + 0.13, y + dado_top, dado, dado_pitch);
        }
        if l < right {
            sheets.draw(key, z, l, l + MOUTH_WIDTH, head, top, wall, pitch);
        }
        from = l + MOUTH_WIDTH;
    }
    // Under a vault the suspended ceiling begins outside the gates.
    let rise = paint.rise.unwrap_or(0.);
    let edge = if rise > 0. { gate + 2.25 } else { a };
    let sky = if paint.atrium.is_some() { gate + 3.2 } else { z };
    let dome = paint.atrium.map(|own| if jinjeop(code, id) { super::stations::survey_rest::dome(id, own, ROOM, hall.spare()) } else { own });
    if let Some(high) = dome {
        if jinjeop(code, id) {
            skylight(b);
            tree_dome(b, &Room { left, right, a: sky, z, gate, y, top, lane }, DAYLIGHT, y + high);
            super::stations::survey_rest::slots(b, [sky, z], [left, right], [top, y + high]);
        } else {
            atrium(b, hall, sky, high);
        }
    }
    let arc = (rise > 0.).then(|| {
        arched(b, hall, edge, rise, wall, key, pitch, shades.screen, paint.bars.unwrap_or(0.));
        vault_at(hall, rise)
    });
    let room = Room { left, right, a, z, gate, y, top, lane };
    // The inner faces of the columns, square ones at their corners too.
    let ribbed = line1_roofs::vault_of(over, &room, aisle + paint.stout.unwrap_or(paint.girth.unwrap_or(finish.radius)));
    let roof = |d: f64, x: f64| match &arc {
        Some(arc) if d < edge => arc(x),
        _ if hall.back.is_some() && d > z => top,
        _ if d > sky => y + dome.unwrap_or(ROOM) - 0.4,
        _ => ribbed.and_then(|v| v.over(d, x)).unwrap_or_else(|| top_at(d)),
    };
    // Stout columns of these lines keep off the tactile path.
    let girth = paint.girth.unwrap_or(finish.radius);
    let beam = paint.stout.unwrap_or(girth * 0.95);
    let off = if paint.stout.is_some() {
        js::min(aisle, right - lane - beam - 0.4)
    } else if (own || hall.back.is_some()) && js::abs(right - aisle - lane) < girth + 0.7 {
        // 송내의 열두 칸 줄에서는 점자블록이 기둥 줄 위로 지났다.
        right - lane + girth + 0.7
    } else if split.is_some() && js::abs(right - aisle - lane) > beam + 0.9 {
        // 점자블록이 바깥 기둥 줄과 벽 사이로 간다.
        aisle
    } else if paint.spine {
        // 기둥을 두른 의자(0.42 m)와 넓은 개찰구에서 나온 점자블록 사이로 지나간다.
        js::min(aisle, right - lane - beam - 0.9)
    } else {
        aisle
    };
    // The barrel needs earth above it, and leaves the columns alone.
    let vaulted = js::min(paint.arch.unwrap_or(0.), hall.spare().unwrap_or(9.) - 0.3);
    let canopy = hall_decks::canopy(code, id).filter(|_| tall == 0.);
    let arch = (tall == 0. && (vaulted > 0.6 || canopy.is_some())).then(|| [left + off + girth + 0.35, right - off - girth - 0.35]);
    let nave = [canopy.map_or_else(|| hall.loft(), |c| c.from(a, gate)), z - 2.4];
    // The hangers of the boards go on to the slats.
    let roof = |d: f64, x: f64| match (canopy, arch) {
        (Some(c), Some(span)) if d > nave[0] && d < nave[1] => roof(d, x) + c.over(span, x),
        _ => roof(d, x),
    };
    // Suspended panels, cross tubes in rows.
    let rim = shades.ceiling.unwrap_or_else(|| hall_ceiling(code, dress.ceiling));
    let lid = pale(rim);
    // 간석의 천장은 광택 있는 쇠판이라 등과 바닥의 빛을 되비쳐 밝다(29167, 30864). 배율은 추정이다.
    let roof_light = if paint.scale { roof_light * 2.4 } else { roof_light };
    let bright = |d: f64, _: f64, _: f64| HALL_GLOW * roof_light * (2.2 + 0.12 * js::cos((d - gate) * PI / 1.5));
    let sheet = |u: f64, v: f64, l: f64, r: f64, h: f64, lid: Color| {
        // Pieces beside an opening keep the joints of the whole ceiling.
        let glow = Sweep { lum: Some(&bright), u_start: if WEB_LOOK { 0. } else { l - left }, ..Sweep::default() };
        let boss = paint.boss || rail.is_some_and(|r| r.boss) || super::stations::k4_ansan::dished(code, id);
        let (deck, pitch) = if paint.scale { (CEILING_SCALE, SCALE_PITCH) } else if boss { (CEILING_BOSS, BOSS_PITCH) } else { (CEILING, CEILING_PITCH) };
        b.sweep_with(deck, u, v, &[P(l, h), P(r, h)], lid, pitch, 1.5, glow);
    };
    let panels = |u: f64, v: f64, l: f64, r: f64, h: f64| sheet(u, v, l, r, h, lid);
    // The disc of Onam has no column under it (#23530).
    let onam = matches!((code, id), ("K4", "406"));
    let crown = paint.crown.map(|kind| if onam { Crown::Bloom } else { kind }).map(|kind| (kind, crown_oval(kind, if tall > 0. { loft } else { gate }, z, left, right)));
    let flush = (code.starts_with("Kj") && hall.under).then(|| u_line_oval(hall));
    if let Some(flush) = &flush {
        u_line_ring(b, flush, top);
        u_line_office(b, hall);
        u_line_adjuster(b, hall);
        u_line_floor(b, hall, shades.inlay.unwrap_or(0x77756f));
    }
    let slats = if tall == 0. { slat_hall(code, id) } else { None };
    // The barrel of Bugae takes the place of its boards and of the disc.
    let deck = hall_decks::deck(code, id).filter(|_| tall == 0. && arch.is_none());
    // Hoops and the disc hang below a whole ceiling.
    let recess = matches!(paint.crown, Some(Crown::Louver | Crown::Halo | Crown::Well | Crown::Eye));
    match &crown {
        Some((_, oval)) if recess || matches!(paint.crown, Some(Crown::Dots | Crown::Steps)) => {
            if tall > 0. {
                panels(a, loft, left, right, top);
            }
            if tall > 0. && paint.gallery.is_some() {
                panels(loft - LEDGE, loft, left, right, top + tall);
            }
            crown_ceiling(oval, if tall > 0. { loft } else { a }, z, left, right, |u, v, l, r| panels(u, v, l, r, top + tall));
        }
        _ if paint.coffer => coffers(b, [a, z, gate], left, right, top, lid, |u, v, l, r| panels(u, v, l, r, top)),
        _ if slats.is_some() => slat_ceiling(b, &room, aisle),
        _ if over == Some(Roof::Grid) => line1_roofs::grid_ceiling(b, &room),
        _ if over == Some(Roof::Frame) => line1_roofs::space_frame(b, &room, hall.end()),
        _ if ribbed.is_some() => {
            let vault = ribbed.unwrap();
            panels(a, vault.u, left, right, top);
            panels(vault.v, z, left, right, top);
            panels(vault.u, vault.v, left, vault.l, top);
            panels(vault.u, vault.v, vault.r, right, top);
            line1_roofs::barrel(b, &vault, top);
            line1_roofs::gate_beam(b, &vault, &room);
        }
        _ if arch.is_some() => {
            let [l, r] = arch.unwrap();
            let [u, v] = nave;
            panels(a, u, left, right, top);
            panels(v, z, left, right, top);
            panels(u, v, left, l, top);
            panels(u, v, r, right, top);
            match canopy {
                Some(canopy) => canopy.draw(b, nave, [l, r], top, lid, HALL_GLOW * 2.2 * roof_light),
                None => barrel(b, nave, [l, r], top, vaulted, lid),
            }
        }
        _ if deck.is_some() => {
            hall_decks::fields(deck.unwrap(), &room, &|[u, v], [l, r], tint, boss| {
                let (key, pitch) = if boss { (CEILING_BOSS, hall_decks::PANEL) } else { (CEILING, CEILING_PITCH) };
                b.sweep_with(key, u, v, &[P(l, top), P(r, top)], pale(tint), pitch, 1.5, Sweep { lum: Some(&bright), uv_origin: a, ..Sweep::default() });
            });
            hall_decks::below(b, deck.unwrap(), &room);
        }
        _ if !paint.fields.is_empty() && tall == 0. && rise == 0. => {
            for &(from, to, tone) in paint.fields {
                let at = |share: f64| left + (right - left) * share;
                sheet(a, js::min(z, sky), at(from), at(to), top, pale(tone));
            }
        }
        _ => {
            panels(edge, js::min(loft, sky), left, right, top);
            let start = if paint.gallery.is_some() && tall > 0. { loft - LEDGE } else { loft };
            panels(start, z, left, right, top + tall);
        }
    }
    if let Some((kind, oval)) = &crown {
        let clear = |d: f64| d > a + 1.6 && d < z - 2. && js::abs(d - gate) > 1.8;
        hall_crown(b, *kind, oval, top + tall, shades.crown.unwrap_or(rim), rim, clear);
    }
    if let Some(color) = shades.lattice.filter(|_| tall == 0.) {
        const W: f64 = 0.24;
        let strip = |u: f64, v: f64, l: f64, r: f64| b.sweep(Mat::PAINT, u, v, &[P(l, top - 0.006), P(r, top - 0.006)], color, 1., 3.2);
        for x in [left + aisle, right - aisle] {
            strip(a, z, x - W, x + W);
        }
        for k in js::range(0., 8.) {
            for s in [-1., 1.] {
                let d = gate + s * (3.9 + k * 7.);
                if d > a + 1. && d < z - 1. {
                    strip(d - W, d + W, left, right);
                }
            }
        }
    }
    if tall == 0. {
        line2_halls::hall_ceiling_panels(b, id, &room, aisle);
    }
    if vault {
        nine_vault(b, left, right, loft, z, top, top + tall);
    }
    // Where the ordinary lamps are left out.
    let dark: Option<Skip> = if vault {
        Some(Box::new(move |d, _| d > loft))
    } else if nine {
        nine_ceiling(b, id, &room)
    } else if own {
        own_ceiling(b, id, &room)
    } else if super::stations::kx_gtx::slatted(b, id) {
        super::stations::kx_gtx::ceiling(b, id, &room)
    } else if slats.is_some() || over == Some(Roof::Frame) {
        Some(Box::new(|_, _| true))
    } else if let Some(vault) = ribbed {
        Some(Box::new(move |d, x| vault.covers(d, x, 0.75)))
    } else if let Some(deck) = deck {
        Some(Box::new(hall_decks::dark(deck, &room)))
    } else if over == Some(Roof::Spread) {
        Some(Box::new(move |d, x| !line1_roofs::clear_of_beams(gate, [left + off, right - off], BAY, d, x)))
    } else {
        None
    };
    if nine {
        nine_beds(b, id, &room, mouths[0]);
    }
    let tubes = js::max(3., js::round((right - left) / 3.4));
    // 가운데에 기둥이 서면 등줄은 그 양쪽으로만 간다(42037, 42038, 42042, 42044).
    let tubes = if paint.spine { tubes - tubes % 2. } else { tubes };
    let [w, l] = match paint.lights {
        Some(Lights::Panel) => [0.33, 0.33],
        Some(Lights::Along) => [0.15, 0.66],
        Some(Lights::Line) => [0.15, 1.5],
        Some(Lights::Strip) => [(right - left) / tubes / 2. - 0.12, 0.12],
        Some(Lights::Spot) => [0.1, 0.1],
        None => [0.66, 0.15],
    };
    let tray = |u: f64, v: f64, x: f64, h: f64| {
        b.sweep(Mat::STEEL, u, v, &[P(x - w, h), P(x - w, h - 0.045), P(x + w, h - 0.045), P(x + w, h)], 0xc6c9c8, 1., 3.2);
    };
    let rows = paint.lights == Some(Lights::Line);
    if rows {
        for [u, v, h] in [[a, loft, top], [loft, z, top + tall]] {
            if v <= u {
                continue;
            }
            for i in js::range(0., tubes) {
                let x = left + (right - left) * (i + 0.5) / tubes;
                if spotted_row(b, id, [u + 0.4, v - 0.4], x, w, h) {
                    continue;
                }
                tray(u + 0.4, v - 0.4, x, h);
                b.sweep(Mat::LAMP, u + 0.45, v - 0.45, &[P(x - w + 0.05, h - 0.06), P(x + w - 0.05, h - 0.06)], 0xe8f0ff, 1., 3.2);
            }
        }
    }
    let trim = if paint.lights == Some(Lights::Spot) { 0.04 } else { 0.1 };
    for d in js::upto(gate - js::floor((gate - a - 1.) / 3.) * 3., z - 0.8, 3.) {
        if rise > 0. && d < edge + 0.5 || d > sky - 0.4 {
            continue;
        }
        for i in js::range(0., tubes) {
            let x = left + (right - left) * (i + 0.5) / tubes;
            if crown.as_ref().is_some_and(|(kind, oval)| *kind == Crown::Rings || in_oval(oval, d, x, 0.8)) {
                continue;
            }
            if above_coves(code, id, x, left, right) || dark.as_ref().is_some_and(|dark| dark(d, x)) || flush.as_ref().is_some_and(|flush| in_uline_oval(flush, d, x)) {
                continue;
            }
            if nine_wells::in_wall(b, id, hall, d, x, w) {
                continue;
            }
            if arch.is_some_and(|[l, r]| d > nave[0] - 0.4 && d < z - 2. && x > l - 0.7 && x < r + 0.7) {
                continue;
            }
            // Swept, as a box would drop a shadow on the floor below.
            if !rows {
                let h = top_at(d);
                tray(d - l, d + l, x, h);
                b.box_(Mat::LAMP, d, x, h - 0.052, w * 2. - trim, 0.02, l * 2. - trim, 0xe8f0ff);
            }
        }
    }
    let since = if rise > 0. { edge + 1. } else { f64::NEG_INFINITY };
    let until = if vault {
        loft - 0.8
    } else if paint.atrium.is_some() {
        sky - 1.
    } else {
        f64::INFINITY
    };
    let posts = columns(b, hall, id, dress, &paint, off, landing, [since, until], &crown, &|d| top_at(d) - y);
    if slats.is_some_and(|slats| slats.steel) {
        steel_heads(b, &room, &posts);
    }
    if over == Some(Roof::Spread) {
        line1_roofs::spread_heads(b, &room, &posts);
    }
    // Tiled parapets round the stairs, with a rail on top.
    // Halls open to the platform have glass round the opening (ui_atrium.rs).
    let railed = open.is_none()
        && (super::stations::line2_rest::balustrades(b, id, y, &wells, &holes) || super::stations::k4_south::rails(b, id, y, &wells, &holes)
            || nine_wells::wells(b, id, hall, &wells, &holes, &nine_wells::Finish { key, pitch, color: wall, foot: foot_color(b), top }, &labels.ads));
    for (i, &[u, v]) in wells.iter().enumerate().filter(|_| open.is_none() && !railed) {
        for &[l, r] in &holes {
            // People come out at `way`, where the parapet ends.
            let (shut, way, out) = if i > 0 || hall.doors { (v, u, 1.) } else { (u, v, -1.) };
            for (x, s) in [(l, -1.), (r, 1.)] {
                b.sweep(key, u, v, &[P(x, y - 0.55), P(x, y + 1.02), P(x + s * 0.12, y + 1.02), P(x + s * 0.12, y)], wall, pitch, 3.2);
                let rail = [P(x + s * 0.03, y + 1.02), P(x + s * 0.03, y + 1.07), P(x + s * 0.09, y + 1.07), P(x + s * 0.09, y + 1.02)];
                b.sweep(Mat::STEEL, u, v, &rail, 0xc3c8c9, 1., 3.2);
                sheets.draw(key, way, js::min(x, x + s * 0.12), js::max(x, x + s * 0.12), y, y + 1.02, wall, pitch);
            }
            sheets.draw(key, shut, l - 0.12, r + 0.12, y - 0.55, y + 1.02, wall, pitch);
            sheets.draw(key, shut + out * 0.12, l - 0.12, r + 0.12, y, y + 1.02, wall, pitch);
            b.box_(Mat::STEEL, shut + out * 0.06, (l + r) / 2., y + 1.045, r - l + 0.24, 0.05, 0.14, 0xc3c8c9);
        }
    }
    if let Some(guide) = print.guide {
        for &Flight { x, .. } in flights {
            let (s, side) = if x - left < right - x { (1., left) } else { (-1., right) };
            b.face(guide, w1 + 0.62, side + s * 0.02, y + 1.4, 0.63, 2.52, s * HALF, WHITE, 0.);
        }
    }
    if let Some(color) = shades.counter {
        office(b, hall, color, print.office);
    }
    if !paint.open && split.is_none() {
        booth(b, hall, shades.booth.unwrap_or(0x8f7e70), print.booth);
    }
    // Suspended signs over the gates. Each side reads its own. A few millimetres
    // between face and case are lost far from the origin, so leave 18.
    let hang = |d: f64, x: f64, h: f64, w: f64, high: f64, front: Option<Mat>, rear: Option<Mat>| {
        b.box_(Mat::RUBBER, d, x, h, w + 0.06, high + 0.06, 0.12, 0x24282b);
        if let Some(front) = front {
            b.face(front, d - 0.078, x, h, w, high, 0., WHITE, 0.);
        }
        if let Some(rear) = rear {
            b.face(rear, d + 0.078, x, h, w, high, PI, WHITE, 0.);
        }
        for o in [-0.42, 0.42] {
            let up = roof(d, x + o * w);
            b.box_(Mat::STEEL, d, x + o * w, (h + high / 2. + up) / 2., 0.035, up - h - high / 2., 0.035, 0x7f888b);
        }
    };
    let span = js::min(8.8, x1 - x0 + 0.8);
    let centre = (x0 + x1) / 2.;
    if let (Some(rail), Some(own)) = (rail, &rail_print) {
        let ends = [x0, x1];
        rail_halls::rail_boards(b, hall, ends, own, labels.led, face_width(&b.course, st, 1.), top, rail.screen, swap);
        rail_halls::rail_wide_gate(b, hall, x1, own);
        if rail.screen {
            rail_halls::rail_screen(b, hall, gate - 2.2, x0, lane, top);
        }
        if let Some(over) = rail.over {
            rail_halls::rail_over(b, hall, top, over);
        }
        if let Some(color) = rail.ribs {
            rail_halls::rail_ribs(b, hall, top, color);
        }
        if let Some(color) = rail.runner {
            rail_halls::rail_runner(b, hall, lane, color);
        }
        if fits(gate + 7.7, 2.) && bare(gate + 7.7, 2., 1) && hall.windows.is_none() {
            rail_halls::rail_notices(b, hall, own, gate + 7.7);
        }
    } else if !super::stations::ku_survey::here(code) {
        hang(gate + 1.1, centre, y + 2.42, span, span / 16., None, Some(print.gates));
        hang(gate - 1.1, centre, y + 2.42, span * 0.72, span * 0.72 * 96. / 1024., Some(print.out), flush.is_some().then_some(print.tracks));
        if let Some(strip) = metro_gates::lane_lights(code.get(..2).unwrap_or(code), id, paint.turn, shades.lid) {
            let n = js::round((x1 - x0 - GATE_WIDE) / GATE_PITCH);
            for (s, under) in [(1., 2.42 - span / 32.), (-1., 2.42 - span * 0.72 * 48. / 1024.)] {
                let lanes: Vec<(f64, bool)> = js::range(0., n + 1.)
                    .map(|i| if i == n { (x1 - GATE_WIDE / 2., true) } else { (x0 + (i + 0.5) * GATE_PITCH, (i % 3. == 0.) == (s < 0.)) })
                    .collect();
                metro_gates::hang_lights(b, gate + s * 1.1, s, [y + under - 0.17, y + under], &lanes, strip);
            }
        }
    }
    let ways: Vec<f64> = if open.is_some() { vec![centre] } else { flights.iter().map(|f| f.x).collect() };
    for x in ways {
        hang(w1 + 0.5, x, y + 2.45, 3.2, 0.3, Some(print.out), None);
        let change = if to_other_line(&b.course, st, x, own_stairs) { rail_halls::transfer_board(b, st) } else { None };
        let own = print.each.filter(|_| open.is_none()).map_or(print.tracks, |each| each[usize::from(!leads_across(&b.course, st, hall, x))]);
        b.face(change.unwrap_or(own), w1 + 0.578, x, y + 2.45, 3.2, 0.2, PI, WHITE, 0.);
        if let Some([r0, _]) = rear {
            // 마주 보는 둘째 계단은 개찰구를 등지고 오른다. 옆으로 돌아 나가는 쪽을 가리킨다.
            let hand = -turned_sign(&b.course, hall.turned(), r0);
            let out = print.back.map_or(print.out, |back| back[usize::from((lane - x) * hand > 0.)]);
            hang(r0 - 0.5, x, y + 2.45, 3.2, 0.3, None, Some(out));
            b.face(own, r0 - 0.578, x, y + 2.45, 3.2, 0.2, 0., WHITE, 0.);
        }
    }
    for x in mouths {
        hang(z - 1.6, x, y + 2.5, 2.7, 0.253, Some(print.out), None);
    }
    // 반대쪽 끝의 계단 앞. 같은 개찰구가 한 줄 더 서고, 그 안쪽 끝 벽에 계단이 닿는다.
    if let Some([row_at, end]) = hall.back {
        let foot = hall.behind();
        let lamp = [w, l];
        let [l, r] = [mouths[0] + MOUTH_WIDTH / 2. + BEHIND, mouths[1] - MOUTH_WIDTH / 2. - BEHIND];
        lay(z, foot, l, r, y);
        lay(foot, end, left, right, y);
        // 어귀 사이를 지나는 벽과 어귀 뒤의 벽, 양옆의 벽.
        for (u, v, x, s) in [(z, foot, l, 1.), (z, foot, r, -1.), (foot, end, left, 1.), (foot, end, right, -1.)] {
            b.sweep(key, u, v, &[P3(x, y, 0.82), P(x, y + 1.2), P3(x, top, 0.92)], wall, pitch, 3.2);
            b.sweep(Mat::BASE, u, v, &[P(x + s * 0.012, y), P(x + s * 0.012, y + 0.13)], foot_color(b), 1., 3.2);
        }
        for [u, v] in [[l - BEHIND, l], [r, r + BEHIND]] {
            sheets.draw(key, z, u, v, y, top, wall, pitch);
        }
        for [u, v] in [[left, l], [r, right]] {
            sheets.draw(key, foot, u, v, y, top, wall, pitch);
            sheets.draw(Mat::BASE, foot + 0.012, u, v, y, y + 0.13, foot_color(b), 1.);
        }
        let mut doors: Vec<[f64; 2]> = flights.iter().map(door_span).collect();
        js::sort_by(&mut doors, |p, q| p[0] - q[0]);
        let mut side = left;
        for [u, v] in doors.into_iter().chain([[right, right]]) {
            sheets.draw(key, end, side, u, y, top, wall, pitch);
            sheets.draw(Mat::BASE, end - 0.012, side, u, y, y + 0.13, foot_color(b), 1.);
            if v > u {
                sheets.draw(key, end, u, v, y + DOOR_HEAD, top, wall, pitch);
                lay(end, end + 0.2, u, v, y);
                for x in [u, v] {
                    b.box_(Mat::STEEL, end + 0.08, x, y + DOOR_HEAD / 2., 0.08, DOOR_HEAD, 0.24, 0xb9bdbe);
                }
                b.box_(Mat::STEEL, end + 0.08, (u + v) / 2., y + DOOR_HEAD, v - u + 0.08, 0.08, 0.24, 0xb9bdbe);
            }
            side = v;
        }
        // 천장은 대합실의 것이 이어진다.
        let beyond = Room { left, right, a: z, z: end, gate: row_at, y, top, lane };
        match deck {
            Some(deck) => {
                hall_decks::fields(deck, &beyond, &|[u, v], [l, r], tint, boss| {
                    let (key, pitch) = if boss { (CEILING_BOSS, hall_decks::PANEL) } else { (CEILING, CEILING_PITCH) };
                    b.sweep_with(key, u, v, &[P(l, top), P(r, top)], pale(tint), pitch, 1.5, Sweep { lum: Some(&bright), uv_origin: z, ..Sweep::default() });
                });
                hall_decks::below(b, deck, &beyond);
            }
            // 안양의 트러스는 앞쪽에서 끝 벽까지 한 번에 지었다.
            None if over == Some(Roof::Frame) => {}
            None => panels(z, end, left, right, top),
        }
        // 길게 이은 등은 한 줄로 긋는다. 어귀 뒤의 벽을 지나지 않는다.
        if rows {
            for i in js::range(0., tubes) {
                let x = left + (right - left) * (i + 0.5) / tubes;
                let from = if x < l + 0.5 || x > r - 0.5 { foot + 0.4 } else { z + 0.4 };
                tray(from, end - 0.4, x, top);
                b.sweep(Mat::LAMP, from + 0.05, end - 0.45, &[P(x - lamp[0] + 0.05, top - 0.06), P(x + lamp[0] - 0.05, top - 0.06)], 0xe8f0ff, 1., 3.2);
            }
        }
        for d in js::upto(z + 0.9, end - 0.8, 2.5).filter(|_| !rows && over != Some(Roof::Frame)) {
            for i in js::range(0., tubes) {
                let x = left + (right - left) * (i + 0.5) / tubes;
                if d < foot + 0.5 && (x < l + 0.5 || x > r - 0.5) {
                    continue;
                }
                tray(d - lamp[1], d + lamp[1], x, top);
                b.box_(Mat::LAMP, d, x, top - 0.052, lamp[0] * 2. - trim, 0.02, lamp[1] * 2. - trim, 0xe8f0ff);
            }
        }
        row(&Hall { gate: row_at, ..hall.clone() });
        // 밖에서는 타는 곳을, 계단에서는 나가는 곳을 읽는다.
        let facing = hall_signs(b, st, shades, hall.turn.is_none(), hall_ways(&b.course, st, hall).map(Ways::behind), false, true);
        hang(row_at - 1.1, centre, y + 2.42, span, span / 16., Some(facing.gates), None);
        // 앞쪽 줄처럼 표지 가운데에 전광판을 단다.
        let k = js::min(span / 8.8, 0.87);
        let (head, wide) = (y + 2.44 + 0.36 * k, face_width(&b.course, st, 2.38 * k));
        b.box_(Mat::RUBBER, row_at - 1.2, centre, y + 2.44, wide + 0.08 * k, 0.75 * k, 0.17, 0x131719);
        b.face(labels.led, row_at - 1.303, centre, y + 2.44, wide, 0.67 * k, 0., WHITE, 0.);
        for o in [-0.3, 0.3] {
            b.box_(Mat::STEEL, row_at - 1.2, centre + o * wide, (head + top) / 2., 0.035, top - head, 0.035, 0x7f888b);
        }
        hang(row_at + 1.1, centre, y + 2.42, span * 0.72, span * 0.72 * 96. / 1024., None, Some(print.out));
        guide(Mat::RIBS, z - 3., row_at - 0.9, lane - 0.15, lane + 0.15);
        guide(Mat::RIBS, row_at + 0.9, end - 2.7, lane - 0.15, lane + 0.15);
        for &Flight { x, width, .. } in flights {
            guide(Mat::BUMPS, end - 0.6, end - 0.3, x - width / 2., x + width / 2.);
            guide(Mat::RIBS, end - 2.4, end - 0.6, x - 0.15, x + 0.15);
            across(end - 2.7, end - 2.4, x, lane);
            hang(end - 0.5, x, y + 2.45, 3.2, 0.3, None, Some(print.out));
            let board = print.each.map_or(print.tracks, |each| each[usize::from(!leads_across(&b.course, st, hall, x))]);
            b.face(board, end - 0.578, x, y + 2.45, 3.2, 0.2, 0., WHITE, 0.);
        }
    }
    if !plain_halls() && rail.is_none() {
        // A longer board half way to the exits reads on from the one at the gates
        // (19320, 30087), with the way to the trains on its back (25211, 25403).
        let (at, wide) = (gate + 6.5, 3.6);
        if z - gate > 13.5 && right - left > 9. {
            let x = js::max(left + 2.6, js::min(right - 2.6, lane - 0.6));
            hang(at, x, y + 2.42, wide, wide * 96. / 1024., Some(print.out), None);
            b.face(print.tracks, at + 0.078, x, y + 2.42, wide, wide / 16., PI, WHITE, 0.);
        }
        let whole = !vault && !own && !nine && over.is_none() && slats.is_none() && arch.is_none() && flush.is_none() && !paint.coffer && rise == 0.;
        let flat = |d: f64, x: f64| whole && !super::stations::kx_gtx::covered(b, id, &room, x) && d < sky - 0.4 && crown.as_ref().is_none_or(|(_, oval)| !in_oval(oval, d, x, 0.7));
        hall_fittings(b, id, hall, &Overhead { roof: &roof, flat: &flat, rows: tubes, lane, posts: &posts });
    }
    if rail.is_none() && !super::stations::ku_survey::here(code) {
        // Set into the board, so that it hides none of the words.
        let k = span / 8.8;
        let k = js::min(k, 0.87);
        let head = y + 2.44 + 0.36 * k;
        let wide = face_width(&b.course, st, 2.38 * k);
        b.box_(Mat::RUBBER, gate + 1.2, centre, y + 2.44, wide + 0.08 * k, 0.75 * k, 0.17, 0x131719);
        b.face(labels.led, gate + 1.303, centre, y + 2.44, wide, 0.67 * k, PI, WHITE, 0.);
        for o in [-0.3, 0.3] {
            let up = ribbed.and_then(|v| v.over(gate + 1.2, centre + o * wide)).unwrap_or(top);
            b.box_(Mat::STEEL, gate + 1.2, centre + o * wide, (head + up) / 2., 0.035, up - head, 0.035, 0x7f888b);
        }
    }
    // Ticket machines, prints and the network map along the walls.
    let cabinet = if let Some(machine) = shades.machine {
        machine
    } else if super::stations::kw_ui::ours(code) {
        0x5d6265
    } else if nine {
        0x9a9d9e
    } else if super::stations::kw_gimpo::ours(code) {
        0xa9adae
    } else if code == "Km" {
        0x7d6434
    } else if code == "Kb" {
        // Pale cabinets under a navy head (27826, 18891, 40619).
        0xc4c8ca
    } else {
        0x24406f
    };
    let count = rail.map_or(if code == "Kk" || super::stations::kw_ui::ours(code) || super::stations::kw_gimpo::ours(code) || small_hall(code, id, exits_known) { 2. } else { 4. }, |r| r.machines);
    if let Some(own) = &rail_print
        && fits(gate + 3. + (count - 1.) * 0.47, 1.2)
    {
        rail_halls::rail_tickets(b, hall, own, gate + 2.55, gate + 2.55 + count * 0.94);
    }
    // Seoul Metro runs Line 9 from Eonju on, with machines and offices of its own.
    let metro = nine && number > 925. && !WEB_LOOK;
    // So does the Shinbundang Line.
    let shin = super::stations::kn_survey::tickets(b, id, [left, y, gate + 2.55], count, fits)
        || super::stations::kx_sillim::tickets(b, [left, y, gate + 2.55], fits)
        || super::stations::kx_gtx::tickets(b, id, [left, y, gate + 2.55], fits);
    // The Sillim Line hangs a lit board of its own and no advertisements (45354, 45294).
    let sillim = super::stations::kx_sillim::ours(b);
    if metro {
        nine_late::tickets(b, left, y, gate + 2.55, 2., fits);
        if fits(gate - 1.9, 0.4) && bare(gate - 1.9, 0.4, 0) {
            nine_late::adjuster(b, gate - 1.9, left, y);
        }
    }
    // Lines with machines of their own keep them.
    let kept = metro || shin || super::stations::maglev_hall::here(code) || super::stations::ku_survey::here(code);
    let sold = if kept {
        None
    } else if code == "Ki" && shades.machine.is_some() {
        Some(fare_machines::Make::West)
    } else {
        fare_machines::make(&b.course.line, id)
    };
    if split.is_some() && id == "557" {
        machines_amid_gates(b, hall);
    } else if let Some(make) = sold {
        fare_machines::machines(b, make, [left, y], gate + 2.55, count, fits);
    }
    for i in js::range(0., if kept || sold.is_some() { 0. } else { count }) {
        let d = gate + 3. + i * 0.94;
        if !fits(d, 0.45) {
            continue;
        }
        b.box_(Mat::PAINT, d, left + 0.36, y + 0.95, 0.68, 1.9, 0.9, cabinet);
        b.face(print.machine, d, left + 0.704, y + 0.97, 0.84, 1.68, HALF, WHITE, 0.);
    }
    let board = |d: f64, s: f64, key: Mat, w: f64, h: f64| {
        if !fits(d, w / 2.) || !bare(d, w / 2. + 0.1, usize::from(s < 0.)) {
            return;
        }
        let x = if s > 0. { left } else { right };
        b.box_(Mat::STEEL, d, x + s * 0.03, y + 1.55, 0.06, h + 0.1, w + 0.1, 0x5e666b);
        b.face(key, d, x + s * 0.078, y + 1.55, w, h, s * HALF, WHITE, 0.);
    };
    if hall.windows.is_none() && !sillim && !super::stations::kx_gtx::ours(b) && paint.garden != Some(Garden::Basin) {
        board(gate + 9.6, 1., labels.map, 4.4, 1.1);
    }
    board(gate - 4.4, -1., labels.map, 4.4, 1.1);
    // Not the same sheet in the same place at every station.
    let turn = if plain_halls() { 0 } else { id.bytes().map(usize::from).sum() };
    let art = own && own_hall(b, id, &room, &posts, tall);
    let upper = super::stations::incheon_halls::Upper { tall, loft, machines: [gate + 2.55, gate + 2.55 + count * 0.94] };
    super::stations::incheon_halls::incheon_hall(b, (code.get(..2).unwrap_or(code), id), &room, &posts, &upper);
    if code == "Ki" && !matches!(id, "S13" | "S14" | "S15") {
        let runs = [0, 1].map(|i| whole_wall(&bays[i], a, hall.windows.map_or(z, |w| w[i][0])));
        super::stations::seohae_halls::seohae_hall(b, id, &room, &posts, &runs);
    }
    // Noksapyeong has screens and art on these walls instead of advertisements,
    // Dongmyo a row of framed pictures on the right one.
    let screens = !WEB_LOOK && code.starts_with("K6") && matches!(id, "629" | "636");
    if hall.windows.is_none() && !art && !sillim && rail.is_none() && !screens {
        for i in 0..labels.ads.len() {
            let ad = labels.ads[(i + turn) % labels.ads.len()];
            let d = gate + 5.6 + i as f64 * 2.1;
            // Clear of the hydrant beside the staff room.
            if z - gate > FREE - 0.1 || d + 0.8 < z - 4.9 {
                board(d, -1., ad, 1.5, 1.5);
            }
        }
    }
    let broad = nine_wells::broad_ad(b, id, hall);
    for (i, &ad) in labels.ads[1..3].iter().enumerate().filter(|_| rail.is_none() && !paint.leaning && !sillim && !broad) {
        board(gate - 3.4 - i as f64 * 2.1, 1., ad, 1.5, 1.5);
    }
    let up = y + hall.climb() * RISER;
    let ways = mouths.map(|x| Way { l: x - MOUTH_WIDTH / 2., r: x + MOUTH_WIDTH / 2., z, end: z + hall.mouth_run(), top: up + 2.48 });
    let above = line2_halls::Upper { hall, top, bare: &bare, posts: &posts };
    line2_halls::upper_hall(b, id, &above);
    super::stations::line2_rest::hall(b, id, &above);
    super::stations::line1_jongno_sites::hall(b, id, &above);
    super::stations::line1_rest::hall(b, id, &above);
    super::stations::k6_survey::hall(b, id, &above);
    super::stations::k9_survey::hall(b, id, &above);
    super::stations::k9_west::hall(b, id, &above);
    super::stations::k9_centre::hall(b, id, &above);
    super::stations::k9_east::hall(b, id, &above);
    super::stations::k9_end::hall(b, id, &above);
    super::stations::k8_survey::hall(b, id, &above);
    super::stations::k8_end::hall(b, id, &above);
    super::stations::k8_south::hall(b, id, &above);
    super::stations::k1n_survey::hall(b, id, &above);
    super::stations::k7_survey::hall(b, id, &above);
    super::stations::k7_east::hall(b, id, &above);
    super::stations::k7_river::hall(b, id, &above);
    super::stations::k7_south::hall(b, id, &above);
    super::stations::k7_west::hall(b, id, &above);
    super::stations::k7_bucheon::hall(b, id, &above);
    super::stations::k7_end::hall(b, id, &above);
    super::stations::k6_end::hall(b, id, &above);
    super::stations::k1n_north::hall(b, id, &above);
    super::stations::k1n_far::hall(b, id, &above);
    super::stations::k1i_survey::hall(b, id, &above);
    super::stations::ki1_survey::hall(b, id, &above);
    super::stations::ki1_north::hall(b, id, &above);
    super::stations::ki1_centre::hall(b, id, &above);
    super::stations::ki1_songdo::hall(b, id, &above);
    super::stations::ki_survey::hall(b, id, &above);
    super::stations::ki_south::hall(b, id, &above);
    super::stations::k1i_bupyeong::hall(b, id, &above);
    super::stations::k1i_incheon::hall(b, id, &above);
    super::stations::ki2_survey::hall(b, id, &above);
    super::stations::ki2_centre::hall(b, id, &above);
    super::stations::ki2_south::hall(b, id, &above);
    super::stations::k1s_survey::hall(b, id, &above);
    super::stations::k1s_anyang::hall(b, id, &above);
    super::stations::k1s_cheonan::hall(b, id, &above);
    super::stations::shinbundang_sites::hall(b, id, &above);
    super::stations::kn_survey::hall(b, id, &above);
    super::stations::kn_suji::hall(b, id, &above);
    super::stations::kx_sillim::hall(b, id, &above);
    super::stations::kx_gtx::hall(b, id, &above, &room);
    super::stations::bundang_sites::hall(b, id, &above);
    super::stations::ksb_survey::hall(b, id, &above);
    super::stations::ksb_bundang::hall(b, id, &above);
    super::stations::kw_ui::hall(b, id, &above);
    super::stations::kw_gimpo::hall(b, id, &above);
    super::stations::ksb_yongin::hall(b, id, &above);
    super::stations::ksb_suwon::hall(b, id, &above);
    super::stations::ksb_incheon::hall(b, id, &above);
    super::stations::gyeongchun_sites::hall(b, id, &above, [x0, x1], count);
    super::stations::gyeongchun_rooms::hall(b, id, &above, count);
    super::stations::arex_city_sites::hall(b, id, &above);
    super::stations::ka_survey::hall(b, id, &above);
    super::stations::ka_airport::hall(b, id, &above);
    super::stations::gyeongui_sites::hall(b, id, &above);
    super::stations::gyeongui_rooms::hall(b, st, &above);
    super::stations::jungang_sites::hall(b, id, &above);
    super::stations::jungang_rooms::hall(b, id, &above);
    super::stations::wangsimni_room::hall(b, id, &above);
    super::stations::k4_survey::hall(b, id, &above, &room);
    super::stations::k4_north::hall(b, id, &above);
    super::stations::k4_centre::hall(b, id, &above);
    super::stations::k4_south::hall(b, id, &above);
    super::stations::k4_gwacheon::hall(b, id, &above);
    super::stations::k4_dongjak::hall(b, id, &above);
    super::stations::k4_ansan::hall(b, id, &above);
    super::stations::line1_east_sites::hall(b, id, &above);
    super::stations::k3_survey::hall(b, id, &above, &room);
    super::stations::k5_survey::hall(b, id, &above);
    super::stations::ku_survey::hall(b, st, &above);
    super::stations::maglev_hall::hall(b, id, &above);
    line_hall(b, (code.get(..2).unwrap_or(code), id), &room, &posts, &ways);
    if !crate::material::WEB_LOOK {
        line56_hall(b, (code.get(..2).unwrap_or(code), id), &room, tall);
    }
    if metro {
        nine_late::office(b, id, right, y, top, gate);
    } else if nine && number < 927. && !nine_clear(id) {
        nine_desk(b, right, y, gate);
    }
    if nine {
        nine_mural(b, id, (left + right) / 2., y, a);
        nine_wells::floor_exits(b, hall, lane);
    }
    if let Some(garden) = paint.garden {
        let seed = id.get(1..).and_then(|n| n.parse().ok()).filter(|n| *n != 0.).unwrap_or(1.);
        hall_garden(b, hall, garden, seed);
    }
    hall_stands(b, id, hall, plan.as_deref(), &bays, &posts, &labels.ads, dress.line, &exits_here);
    if nine && number <= 925. && !exits_here.is_empty() && plan.as_deref().is_none_or(|p| !p.wraps()) {
        let near = posts.iter().filter(|p| p[0] > gate + 1.5 && p[2] > 0.3).map(|p| p[0]).fold(f64::INFINITY, js::min);
        for &[d, x, r, _] in posts.iter().filter(|p| p[2] > 0.3 && p[0] < near + 0.5 && p[0] > gate + 1.5) {
            nine_sheet::exit_band(b, id, &exits_here, [d, x, y], r);
        }
    }
    let banded = nine && number <= 925. && !exits_here.is_empty();
    if !banded && !paint.globe && paint.shades.far.is_none() && paint.shades.tree.is_none() && plan.as_deref().is_none_or(|p| !p.wraps()) {
        let round = paint.column.map_or(dress.round, |c| c == Column::Round);
        let shaft = if paint.eight { Shaft::Eight } else if round { Shaft::Round } else { Shaft::Square };
        // 네모 기둥에 맞춘 안내문은 간석의 둥근 기둥에 붙이지 않는다.
        let flat: Vec<Post> = posts.iter().copied().filter(|p| !paint.scale || !STEEL_SHAFTS.contains(&p[2])).collect();
        column_notes(b, id, hall, &flat, shaft, &exits_here);
    }
    // Staff room, extinguishers and a hydrant.
    let door = z - 2.6;
    b.box_(Mat::STEEL, door, right - 0.03, y + 1.12, 0.06, 2.24, 1.86, 0x8a9296);
    for o in [-0.45, 0.45] {
        if paint.pane {
            // Frosted panes with pull bars (#36335, #37054, #38608, #38679).
            b.box_(Mat::PAINT, door + o, right - 0.065, y + 1.09, 0.03, 1.96, 0.74, 0xb7c9c8);
            for [u, h, tall, long] in [[-0.4, 1.05, 2.08, 0.06], [0.4, 1.05, 2.08, 0.06], [0., 0.07, 0.12, 0.74], [0., 2.05, 0.08, 0.74]] {
                b.box_(Mat::STEEL, door + o + u, right - 0.07, y + h, 0.05, tall, long, 0xc2c6c8);
            }
            b.box_(Mat::CHROME, door + o * 0.27, right - 0.12, y + 1.1, 0.03, 0.62, 0.03, 0xd7dadb);
            continue;
        }
        b.box_(Mat::PAINT, door + o, right - 0.065, y + 1.05, 0.05, 2.08, 0.86, shades.door.unwrap_or(0x6d777c));
    }
    // The office beside the gates carries the name there.
    if !metro {
        b.face(print.office, door, right - 0.1, y + 2.36, 1.5, 0.34, -HALF, WHITE, 0.);
    }
    fire_case(b, door - 1.9, right - 0.02, -1., y, Coat::Steel, [0.8, 1.42, 0.18]);
    for d in [if paint.garden.is_some() { gate + 15.2 } else { gate + 7.6 }, gate - 6.6].into_iter().filter(|&d| fits(d, 0.1) && bare(d, 0.1, 0)) {
        extinguisher(b, d, left + 0.2, y);
    }
    if paint.garden.is_none() && !paint.open {
        hall_walls(b, id, hall, &bare, rail.is_none().then_some(x0), shades.door.unwrap_or(0x6d777c), top);
    }
    // Bright steel lines the stairs of Dongdaemun (32807).
    let lining = (digit == b'4' && id == "421").then_some(Mat::STEEL);
    // Two escalators and no steps lead to one of the exits (44293, 45930, 45944,
    // 45620, 45680, 27367, 27539). Which of the
    // two openings has them is an estimate.
    let belts = !WEB_LOOK && matches!((code, id), ("K8", "804") | ("Kl", "S116" | "S117") | ("Ki", "S19" | "S23" | "S25" | "S26"));
    exits(b, hall, wall, facing, lining, matches!(digit, b'3' | b'4'), belts);
}
/// A darker border and bands across the open area. `landing` is where the
/// openings in the floor end.
fn inlays(b: &Batch, hall: &Hall, paint: &Paints, stone: Mat, slabs: f64, landing: f64, own: bool) {
    let &Hall { y, a, z, gate, left, right, .. } = hall;
    let color = paint.shades.inlay.unwrap_or(0x77756f);
    let band = |u: f64, v: f64, l: f64, r: f64| b.sweep_with(stone, u, v, &[P(l, y + 0.004), P(r, y + 0.004)], color, slabs, 3.2, Sweep { u_start: if WEB_LOOK { 0. } else { l - left }, ..Sweep::default() });
    let l0 = left + 0.42;
    let r0 = right - 0.42;
    let borderless = matches!(
        paint.pattern,
        Pattern::Scatter | Pattern::Plain | Pattern::Net | Pattern::Blocks | Pattern::Motley | Pattern::Lattice | Pattern::Studs | Pattern::Knots | Pattern::Steps | Pattern::Streaks | Pattern::Splints
    );
    if !borderless {
        // It stops at the openings of the stairs, as the floor does.
        let mut wells: Vec<[f64; 2]> = hall.openings().collect();
        js::sort_by(&mut wells, |p, q| p[0] - q[0]);
        let holes = hall.holes();
        for [l, r] in [[left, l0], [r0, right]] {
            let mut from = a;
            for &[u, v] in &wells {
                band(from, u, l, r);
                let mut x = l;
                for &[p, q] in &holes {
                    if js::min(p, r) > x + 0.01 {
                        band(u, v, x, js::min(p, r));
                    }
                    x = js::max(x, q);
                }
                if r > x + 0.01 {
                    band(u, v, x, r);
                }
                from = v;
            }
            band(from, z, l, r);
        }
    }
    let bands = paint.spot.is_none() && matches!(paint.pattern, Pattern::Cross | Pattern::Grid);
    if bands {
        for d in js::upto(gate + 3.2, z - 1., 4.8) {
            band(d, d + 0.6, l0, r0);
        }
    }
    // Dark bands run on inside the gates too (29474, 29136, 26010).
    let inside = paint.shades.board.is_some();
    if bands && inside && paint.shades.inlay.is_some() {
        let rows = std::iter::successors(Some(gate - 2.4), |d| Some(d - 4.8));
        for d in rows.take_while(|d| d - 0.6 > landing + 0.3) {
            band(d - 0.6, d, l0, r0);
        }
    }
    let odd = |i: usize| (i % 2) as f64;
    // Rows of slabs that are `long`, every `step` from `from`, up to `to`.
    let fill = |from: f64, step: f64, long: f64, to: f64| js::upto(from, f64::INFINITY, step).take_while(move |v| v + long <= to);
    // Whole squares on both sides of the gates, clear of the stairs.
    let near = paint.spot.is_some() || matches!(paint.pattern, Pattern::Strew | Pattern::Curve);
    let fields = [[landing + if near { 0.7 } else { 3.2 }, gate - 1.4], [gate + 1.4, z - 0.8]];
    // Single dark stones scattered over the paving, or small ones at its corners
    // (23939, 25421, 19380, 29092). Their order is an estimate.
    if let Some(spot) = paint.spot {
        for [u, v] in fields {
            for (i, d) in js::upto(u + 0.6, v - 0.4, 1.6).enumerate() {
                for x in js::upto(l0 + 0.6 + (i * 5 % 4) as f64 * 0.8, r0 - 0.4, 3.2) {
                    b.face(Mat::BASE, d, x, y + 0.005, spot, spot, 0., color, -HALF);
                }
            }
        }
    }
    match paint.pattern {
        Pattern::Cross | Pattern::Plain => {}
        Pattern::Grid => {
            for x in [left + (right - left) * 0.36, left + (right - left) * 0.64].into_iter().filter(|_| inside) {
                band(fields[0][0], gate - 1.4, x - 0.2, x + 0.2);
            }
            for x in [left + (right - left) * 0.36, left + (right - left) * 0.64] {
                band(gate + 1.4, z - 0.8, x - 0.2, x + 0.2);
            }
        }
        // Pyeongtaek (#24567, #23771): narrow dark lines across pale stone.
        Pattern::Rungs => {
            for d in js::upto(gate + 2.4, z - 0.8, 1.8) {
                band(d, d + 0.2, l0, r0);
            }
        }
        // Daeseongni (#29621, #26905): dark lines round every two slabs.
        Pattern::Net => {
            for [u, v] in fields {
                for d in js::upto(u + 0.5, v - 0.2, 1.32) {
                    band(d, d + 0.12, l0, r0);
                }
                for x in js::upto(l0 + 0.5, r0 - 0.2, 1.32) {
                    band(u, v, x, x + 0.12);
                }
            }
        }
        // Paldang (#29799, #38006) and Gangchon (#29676). Which slabs are dark
        // is an estimate.
        Pattern::Blocks | Pattern::Motley => {
            let brown = 0x9a8470;
            for [u, v] in fields {
                for (i, d) in fill(u + 0.4, 1.8, 0.6, v).enumerate() {
                    let long = if i % 3 == 2 { 0.6 } else { 1.2 };
                    for (j, x) in fill(l0 + 0.6 + (i * 5 % 8) as f64 * 0.6, 4.8, long, r0).enumerate() {
                        let shade = if paint.pattern == Pattern::Motley && (i + j) % 2 == 1 { brown } else { color };
                        b.sweep(stone, d, d + 0.6, &[P(x, y + 0.004), P(x + long, y + 0.004)], shade, slabs, 3.2);
                    }
                }
            }
        }
        // Digital Media City (#26879, #26581).
        Pattern::Lattice => {
            for [u, v] in fields {
                let rows: Vec<f64> = fill(u + 0.6, 2.7, 0.3, v).collect();
                let files: Vec<f64> = fill(l0 + 0.9, 2.7, 0.3, r0).collect();
                for &d in &rows {
                    band(d, d + 0.3, l0, r0);
                }
                for &x in &files {
                    // Between the bands across, so that no two lie on each other.
                    let mut from = u;
                    for &d in rows.iter().chain([&(v + 0.3)]) {
                        band(from, js::min(d, v), x, x + 0.3);
                        from = d + 0.3;
                    }
                }
                for (i, &d) in rows.iter().enumerate() {
                    for (j, &x) in files.iter().enumerate() {
                        if (i + j) % 2 == 0 {
                            b.face(Mat::BASE, d + 0.15, x + 0.15, y + 0.007, 0.3, 0.3, 0., 0x24262a, -HALF);
                        }
                    }
                }
            }
        }
        // Pyeongchon (#25629, #25747). The slabs measure about 0.6 m beside the gates.
        Pattern::Studs => {
            for [u, v] in fields {
                for d in fill(u + 0.3, 0.6, 0.2, v) {
                    for x in fill(l0 + 0.3, 0.6, 0.2, r0) {
                        b.face(Mat::BASE, d, x, y + 0.005, 0.17, 0.17, 0., color, -HALF);
                    }
                }
            }
        }
        // Maebong (#32502, #39519): lines of one tile, 1.8 m apart.
        Pattern::Knots => {
            for [u, v] in fields {
                let files: Vec<f64> = fill(l0 + 0.9, 1.8, 0.2, r0).collect();
                let line = |u: f64, v: f64, l: f64, r: f64| b.sweep(stone, u, v, &[P(l, y + 0.004), P(r, y + 0.004)], 0xc3c2bc, slabs, 3.2);
                let mut from = u;
                for d in fill(u + 0.6, 1.8, 0.2, v) {
                    line(d, d + 0.2, l0, r0);
                    for &x in &files {
                        line(from, d, x, x + 0.2);
                        b.face(Mat::BASE, d + 0.1, x + 0.1, y + 0.007, 0.2, 0.2, 0., color, -HALF);
                    }
                    from = d + 0.2;
                }
                for &x in &files {
                    line(from, v, x, x + 0.2);
                }
            }
        }
        // Yadang (#40790).
        Pattern::Steps => {
            let w = r0 - l0;
            for [u, v] in fields {
                for (i, d) in fill(u + 0.6, 1.5, 0.3, v).enumerate() {
                    let (l, r) = if i % 2 == 0 { (l0, l0 + w * 0.68) } else { (l0 + w * 0.32, r0) };
                    band(d, d + 0.3, l, r);
                }
            }
        }
        // Gangmae (#30282, #39444).
        Pattern::Streaks => {
            for [u, v] in fields {
                for (i, x) in fill(l0 + 0.9, 1.8, 0.24, r0).enumerate() {
                    for d in fill(u + 0.4 + odd(i) * 1.2, 4.2, 2.4, v) {
                        band(d, d + 2.4, x, x + 0.24);
                    }
                }
            }
        }
        // Seodongtan (#30608, #32922): a few long dark slabs, far apart.
        Pattern::Slabs => {
            for [u, v] in fields {
                for (i, d) in fill(u + 0.6, 3., 1.2, v).enumerate() {
                    for x in fill(l0 + 0.6 + (i % 3) as f64 * 1.8, 6.6, 3., r0) {
                        band(d, d + 1.2, x, x + 3.);
                    }
                }
            }
        }
        // A single dark line along the hall (30704). It passes the opening of the
        // stairs and runs on under the gates.
        Pattern::Line => {
            let mut x = l0 + (r0 - l0) * 0.36;
            for [l, r] in hall.holes() {
                if x + 0.3 > l - 0.3 && x < r + 0.3 {
                    x = r + 0.55;
                }
            }
            if x + 0.4 < r0 {
                band(a + 0.6, z - 0.8, x, x + 0.3);
            }
        }
        // Longer dashes far apart (19322, 30697).
        Pattern::Strew => {
            for [u, v] in fields {
                if let Some(long) = paint.strew {
                    long_strips(b, long, [u, v], [l0, r0], y, color);
                    continue;
                }
                for (i, d) in fill(u + 0.3, 1.2, 0.1, v).enumerate() {
                    for x in js::upto(l0 + 0.5 + odd(i) * 1.2, f64::INFINITY, 2.4).take_while(|x| x + 0.8 < r0) {
                        b.face(Mat::BASE, d, x + 0.4, y + 0.005, 0.8, 0.15, 0., color, -HALF);
                    }
                }
            }
        }
        // Arcs of one width that cross each other, with a few straight ties
        // (30688, 30685, 30673). Their centres are estimates.
        Pattern::Curve => {
            const H: f64 = 0.17;
            let w = r0 - l0;
            let on = |[d, x]: [f64; 2]| x > l0 - 0.12 && x < r0 + 0.12 && fields.iter().any(|&[u, v]| d > u && d < v);
            let strip = |at: &dyn Fn(f64, f64) -> [f64; 2], n: f64, lift: f64| {
                let p = |t: f64, o: f64| {
                    let [d, x] = at(t / n, o);
                    b.coord(d, x, y + lift)
                };
                for i in js::range(0., n) {
                    if on(at((i + 0.5) / n, 0.)) {
                        b.quad(stone, p(i, -H), p(i, H), p(i + 1., H), p(i + 1., -H), color, PAVING_PITCH);
                    }
                }
            };
            let from = fields[0][0];
            for i in js::range_to(0., js::ceil((z - from) / 5.)) {
                let d = from + i * 5.;
                let (x, side) = if i % 2. == 0. { (l0 + w * 0.12, 1.) } else { (r0 - w * 0.12, -1.) };
                let r = w * if i % 3. == 0. { 0.68 } else { 0.5 };
                let arc = |t: f64, o: f64| {
                    let q = (t - 0.5) * PI * 1.1;
                    [d + js::sin(q) * (r + o), x + side * js::cos(q) * (r + o)]
                };
                strip(&arc, 26., 0.004 + i % 3. * 0.0008);
                // A tie leans from this arc to the far wall.
                strip(&|t, o| [d + 2.1 + t * 1.5 + o * 0.96, x + side * w * (0.3 + t * 0.46) - side * o * 0.28], 8., 0.0068);
            }
        }
        Pattern::Check => {
            for [u, v] in fields {
                for (i, d) in fill(u, 0.6, 0.6, v).enumerate() {
                    for x in fill(l0 + odd(i) * 0.6, 1.2, 0.6, r0) {
                        band(d, d + 0.6, x, x + 0.6);
                    }
                }
            }
        }
        Pattern::Strips => {
            for [u, v] in fields {
                for (i, d) in fill(u + 0.6, 2.4, 1.8, v).enumerate() {
                    for (j, x) in fill(l0 + 0.6 + odd(i) * 1.8, 3.6, 1.8, r0).enumerate() {
                        if (i + j) % 2 == 1 {
                            band(d, d + 1.8, x, x + 0.3);
                        } else {
                            band(d, d + 0.3, x, x + 1.8);
                        }
                    }
                }
            }
        }
        Pattern::Patch => {
            // A floor of its own inside the gates has fields of its own.
            for [u, v] in fields.into_iter().skip(own as usize) {
                for (i, d) in fill(u + 0.9, 4.2, 1.8, v).enumerate() {
                    for x in fill(l0 + 1.2 + odd(i) * 2.4, 4.8, 1.8, r0) {
                        for [p, q] in [[0., 0.6], [0.6, 0.], [0.6, 1.2], [1.2, 0.6]] {
                            band(d + p, d + p + 0.6, x + q, x + q + 0.6);
                        }
                    }
                }
            }
        }
        Pattern::Scatter => {
            for [u, v] in fields {
                for (i, d) in fill(u, 0.6, 0.6, v).enumerate() {
                    // Two in seven rows of stones, in short staggered runs.
                    let first = l0 + (i * 7 % 11) as f64 * 0.6;
                    let wide = if i % 3 == 0 { 1.2 } else { 0.6 };
                    if i % 7 < 5 {
                        for x in fill(first, 6.6, wide, r0) {
                            band(d, d + 0.6, x, x + wide);
                        }
                    }
                }
            }
        }
        // Sinnae (25397, 32847, 40241): all lie across the hall, each row a slab
        // further than the last.
        Pattern::Splints => {
            for [u, v] in fields {
                for (i, d) in fill(u + 0.4, 1.8, 0.16, v).enumerate() {
                    for x in fill(l0 + 0.4 + (i % 4) as f64 * 1.2, 4.8, 1.2, r0) {
                        band(d, d + 0.16, x, x + 1.2);
                    }
                }
            }
        }
        Pattern::Dash => {
            for [u, v] in fields {
                for (i, d) in fill(u, 0.6, 0.6, v).enumerate() {
                    for x in js::upto(l0 + 0.3 + odd(i) * 0.6, f64::INFINITY, 1.2).take_while(|x| x + 0.5 < r0) {
                        b.face(Mat::BASE, d, x + 0.25, y + 0.005, 0.5, 0.09, 0., color, -HALF);
                    }
                }
            }
        }
    }
}
/// Foot of the walls: low grey stone on the Sillim Line (45348, 32044, 23718, 45290).
fn foot_color(b: &Batch) -> u32 {
    if !WEB_LOOK && b.course.line.code == "Kn" { 0x9a9893 } else { 0x2a2829 }
}
/// Walls of the storey above, from `top` to `high`, and the beam at its floor.
#[allow(clippy::too_many_arguments)]
fn storey(b: &Batch, hall: &Hall, gallery: Option<Gallery>, loft: f64, top: f64, high: f64, beam: Option<u32>, wall: Color, key: Mat, pitch: f64) {
    let &Hall { z, left, right, .. } = hall;
    let sheets = Sheets(b);
    for (x, s) in [(left, 1.), (right, -1.)] {
        b.sweep(key, loft, z, &[P(x, top), P(x, high)], wall, pitch, 3.2);
        let Some(beam) = beam else { continue };
        let edge = [P(x, top - 0.02), P(x + s * 0.14, top - 0.02), P(x + s * 0.14, top + 0.95), P(x, top + 0.95)];
        b.sweep(Mat::BASE, loft, z, &edge, beam, 1., 3.2);
        b.sweep(Mat::STEEL, loft, z, &[P(x + s * 0.143, top + 0.44), P(x + s * 0.143, top + 0.47)], 0x8f8b80, 1., 3.2);
    }
    sheets.draw(Mat::BASE, loft, left, right, top - 0.02, top + 0.95, beam.unwrap_or(0xe4e4e0), 1.);
    if let Some(gallery) = gallery {
        let back = loft - LEDGE;
        let rail = top + 1.95;
        let n = js::max(2., js::round((right - left) / 1.5));
        let l = (right - left) / n;
        let mid = (left + right) / 2.;
        sheets.draw(key, back, left, right, top, high, wall, pitch);
        for x in [left, right] {
            b.sweep(key, back, loft, &[P(x, top), P(x, high)], wall, pitch, 3.2);
        }
        b.sweep(Mat::BASE, back, loft, &[P(left, top + 0.95), P(right, top + 0.95)], 0xb9b4aa, 1., 3.2);
        b.box_(Mat::STEEL, loft - 0.1, mid, rail, right - left, 0.06, 0.06, 0xb9bdbe);
        for i in js::range_to(0., n) {
            b.box_(Mat::STEEL, loft - 0.1, left + i * l, (top + 0.95 + rail) / 2., 0.05, rail - top - 0.95, 0.05, 0xb9bdbe);
        }
        if gallery == Gallery::Glass {
            b.box_(Mat::GLASS, loft - 0.1, mid, top + 1.44, right - left, 0.8, 0.016, 0xa9c9c6);
        } else {
            for k in js::range(1., 5.) {
                b.box_(Mat::STEEL, loft - 0.1, mid, top + 0.95 + k * 0.2, right - left, 0.03, 0.03, 0xa7a19a);
            }
        }
        for i in js::range(0., 4.) {
            b.box_(Mat::LAMP, back + 1.6, left + (right - left) * (i + 0.5) / 4., high - 0.03, 1.3, 0.03, 0.24, 0xe8f0ff);
        }
    } else {
        sheets.draw(key, loft, left, right, top + 0.95, high, wall, pitch);
    }
    sheets.draw(key, z, left, right, top, high, wall, pitch);
    let Some(beam) = beam else { return };
    sheets.draw(Mat::BASE, z - 0.14, left, right, top - 0.02, top + 0.95, beam, 1.);
    for h in [-0.02, 0.95] {
        b.sweep(Mat::BASE, z - 0.14, z, &[P(left, top + h), P(right, top + h)], beam, 1., 3.2);
    }
}
/// A column dressed as a tree: upright fins round the shaft lean out into a
/// round canopy under the ceiling. Read from photograph 29896 of Sangok.
fn tree_column(b: &Batch, d: f64, x: f64, y: f64, h: f64, color: u32) {
    b.pole(Mat::PAINT, d, x, y + h / 2., 0.42, h, color);
    b.pole(Mat::PAINT, d, x, y + h - 0.07, 1.5, 0.14, color);
    for i in js::range(0., 10.) {
        let u = i / 10. * PI * 2.;
        let at = |r: f64, t: f64| b.coord(d + js::cos(u) * r, x + js::sin(u) * r, y + t);
        b.rod(Mat::PAINT, at(0.44, 0.), at(0.44, h * 0.62), 0.07, color, 0.);
        b.rod(Mat::PAINT, at(0.44, h * 0.6), at(0.72, h * 0.82), 0.07, color, 0.);
        b.rod(Mat::PAINT, at(0.7, h * 0.8), at(1.42, h - 0.1), 0.07, color, 0.);
    }
    b.face(Mat::SHADOW, d, x, y + 0.016, 2.6, 2.6, 0., 0xffffff, -HALF);
}
/// Two rows of columns clear of the stairs, the gates and the way out, `off`
/// from the walls. They stand between `since` and `until`, clear of the vaults, and `height` tells the
/// clear height at a distance.
#[allow(clippy::too_many_arguments)]
fn columns(
    b: &Batch, hall: &Hall, id: &str, dress: &Dress, paint: &Paints, off: f64, landing: f64, [since, until]: [f64; 2], crown: &Option<(Crown, Oval)>,
    height: &dyn Fn(f64) -> f64,
) -> Vec<Post> {
    let &Hall { y, a, z, gate, left, right, well: [w0, w1], .. } = hall;
    let shades = &paint.shades;
    let tint = shades.post.unwrap_or(dress.post);
    let round = paint.column.map_or(dress.round, |c| c == Column::Round);
    let shell = paint.shell.unwrap_or(dress.finish.clad);
    let r = paint.stout.unwrap_or(paint.girth.unwrap_or(dress.finish.radius) * 0.95);
    // On Lines 3 and 4 brick only where a row names it: their other halls have
    // not been compared.
    let skin = match shell {
        Clad::Steel => Mat::STEEL,
        Clad::Brick if paint.shell.is_some() || !matches!(b.course.line.code.get(..2), Some("K3" | "K4")) => {
            mat(if round { "post-brick" } else { "post-brick-flat" })
        }
        // Narrow tiles on end: Bulgwang (41556) and Nambu Bus Terminal (25356).
        Clad::Bond if paint.shell.is_some() && round => mat("post-bond"),
        Clad::Rib if round => mat("post-rib"),
        // Glossy sheets as on the platforms, not plaster (#26324, #28368, #29413,
        // #30096, #38366).
        Clad::Panel if !WEB_LOOK => mat("post-enamel"),
        _ => Mat::BASE,
    };
    // A column carries the disc or stands under the oval.
    let middle = crown.as_ref().filter(|(kind, _)| matches!(kind, Crown::Halo | Crown::Drop)).map(|c| &c.1);
    let mut posts = vec![];
    let nine = b.course.line.code.starts_with("K9");
    // Samjeon: square ones with round corners (30189, 32322, 33791, 39178).
    let soft = !WEB_LOOK && nine && id == "931";
    if paint.column == Some(Column::None) || nine && nine_clear(id) {
        return posts;
    }
    // Five photographs taken with telephones (30462, 29808, 29721, 29833 and
    // 30431) come to four to five and a half metres between columns, taking
    // the usual lens and 2.9 m of height. Ceilings laid out for the wider
    // spacing keep it.
    let set = crown.is_some() || paint.coffer || shades.lattice.is_some() || shades.tree.is_some() || !hall_metro(&b.course.line.code);
    // 하남시청의 굵은 기둥은 개찰구 곁에 하나(42813, 42946), 첫 구멍들 사이의 끝 벽 앞에 하나 보인다(6683, 44441).
    // 개찰구 밖의 높은 천장 밑에는 없다(44434, 44438, 46670). 두 기둥의 간격은 구멍의 자리에 맞춘 추정이다.
    let sparse = paint.spine && paint.gallery.is_some();
    // 끝 벽의 문과 둘째 계단 사이의 바닥은 두 길이 만나 가로지르는 자리라 기둥이 서지 않는다.
    let first = hall.opposite().filter(|_| hall.doors).map_or(a + 1.2, |[r0, _]| r0);
    let pitch = if sparse {
        2. * BAY
    } else if plain_halls() || set {
        7.
    } else {
        BAY
    };
    for k in js::range(0., 8.) {
        for s in [-1., 1.] {
            if sparse && (s > 0. || k > 1.) {
                continue;
            }
            let centre = middle.filter(|_| k == 7. && s > 0.);
            let d = centre.map_or(gate + s * 3.9 + s * k * pitch, |o| o.d);
            if d < first || d > z - 2.4 || d < since || d > until {
                continue;
            }
            let row = match centre {
                Some(o) => vec![o.x],
                None if paint.spine && (s < 0. || k < 1.) => vec![(left + right) / 2.],
                None => vec![left + off, right - off],
            };
            let lift = if matches!(crown, Some((Crown::Halo, _))) && centre.is_some() {
                0.28
            } else if paint.coffer {
                COFFER_RISE
            } else if crown.as_ref().is_some_and(|(kind, _)| *kind == Crown::Steps) {
                super::stations::hall_crown::STEPS_RISE
            } else {
                0.
            };
            for x in row {
                if let Some(tree) = shades.tree.filter(|_| centre.is_none() && s > 0. && (k == 1. || k == 2.)) {
                    let near = |f: &Flight| js::abs(x - f.x) < f.width / 2. + 2. && d > w0 - 2. && d < w1 + 3.;
                    if !hall.flights.iter().any(near) {
                        tree_column(b, d, x, y, height(d - 0.8), tree);
                        continue;
                    }
                }
                let h = height(d - 0.8) + lift;
                // Out by the exits the shafts may be of stone with eight sides (29110).
                let far = shades.far.filter(|_| s > 0. && k > 0.);
                let eight = paint.eight || far.is_some();
                let post = far.or(shades.mate.filter(|_| k % 2. != 0.)).unwrap_or(tint);
                if centre.is_none() && crown.as_ref().is_some_and(|(kind, oval)| !matches!(kind, Crown::Rings | Crown::Steps) && in_oval(oval, d, x, 0.6)) {
                    continue;
                }
                // None stands in the way of the stairs, where islands lie off the middle.
                let blocks = |f: &Flight| js::abs(x - f.x) < f.width / 2. + r + 0.3;
                let behind = hall.rear.is_some_and(|[r0, r1]| d > r0 - 1.5 && d < r1 + r + 0.2);
                if (behind || d > w0 - r - 0.2 && d < landing + 1.5) && hall.flights.iter().any(blocks) {
                    continue;
                }
                if paint.leaning {
                    leaning_shaft(b, d, x, y, h, if x < (left + right) / 2. { -1. } else { 1. }, post);
                    posts.push([d, x, 0.5, h]);
                    continue;
                }
                // 간석의 개찰구 밖에는 둥근 쇠기둥이 선다(29167). 안쪽 줄은 굵고 출구 쪽은 가늘다.
                // 어느 줄부터 둥근지는 추정이다.
                if paint.scale && s > 0. && k > 0. {
                    let r = STEEL_SHAFTS[if k == 1. { 0 } else { 1 }];
                    b.pole(Mat::STEEL, d, x, y + h / 2., r, h, 0xb9bbbb);
                    b.pole(Mat::STEEL, d, x, y + 0.05, r + 0.02, 0.1, 0x8f9293);
                    b.pole(Mat::STEEL, d, x, y + h - 0.22, r + 0.012, 0.07, 0x9a9c9d);
                    // 감싼 판이 맞닿는 세로 이음매.
                    b.box_(Mat::BASE, d, x, y + h / 2., (r + 0.004) * 2., h - 0.2, 0.012, 0x3c3d3f);
                    b.face(Mat::SHADOW, d, x, y + 0.016, r * 5., r * 5., 0., 0xffffff, -HALF);
                    posts.push([d, x, r, h]);
                    continue;
                }
                if shell == Clad::Stone && paint.eight {
                    stone_shaft(b, d, x, y, y + h, post);
                    posts.push([d, x, STONE_RADIUS, h]);
                    continue;
                }
                let part = |key: Mat, at: f64, tall: f64, grow: f64, color: u32| {
                    if soft {
                        super::stations::k9_east::soft_shaft(b, key, [d, x], at, r + grow, tall, color);
                    } else if eight {
                        b.octagon(key, d, x, at, r + grow, tall, color);
                    } else if round {
                        b.pole(key, d, x, at, r + grow, tall, color);
                    } else {
                        b.box_(key, d, x, at, (r + grow) * 1.6, tall, (r + grow) * 1.6, color);
                    }
                };
                if shell == Clad::Slat && !eight {
                    let q = if round { r } else { r * 0.8 };
                    b.place(&slat_shaft(q, h), slats(b), d, x, y + h / 2., q * 2., h, q * 2., post);
                } else if shell == Clad::Tile && !eight {
                    // The tiles keep their size on every column.
                    let q = if round { r } else { r * 0.8 };
                    let staves = round && super::platform_finish::staves(&b.course.line.code, id);
                    let tile = mat(if staves { "post-stave" } else if round { "post-tile" } else { "post-tile-flat" });
                    let post = if staves { 0xffffff } else { post };
                    let wide = r * if round { 2. } else { 1.6 };
                    b.place(&tile_shaft(q, h, round, TILE_WIDTH), tile, d, x, y + h / 2., wide, h, wide, post);
                } else {
                    part(skin, y + h / 2., h, 0., post);
                }
                // Slabs of stone round eight sides, with dark joints (29173, 29175).
                if eight {
                    for at in [0.8, 1.45, 2.1, 2.75] {
                        part(Mat::BASE, y + at, 0.012, 0.003, 0x6f6963);
                    }
                }
                let faced = matches!(shell, Clad::Tile | Clad::Slat | Clad::Bond | Clad::Rib);
                // The curved panels of Line 9 stand on a slim metal foot.
                if let Some(foot) = shades.foot.filter(|_| far.is_none()) {
                    // Large panels over a metal foot, with open joints between them.
                    part(Mat::STEEL, y + 0.075, 0.15, 0.012, foot);
                    for at in [0.95, 1.75, 2.55].into_iter().filter(|_| !faced) {
                        if round && !soft {
                            b.hoop(Mat::BASE, d, x, y + at, r + 0.007, 0.012, 0x8c8f90);
                        } else {
                            part(Mat::BASE, y + at, 0.012, 0.007, 0x8c8f90);
                        }
                    }
                } else if shell == Clad::Panel && round && nine_wells::ours(b) {
                    // A bright sheet, not the mirror of a dark room: 30242, 32350.
                    part(Mat::PAINT, y + 0.055, 0.11, 0.008, 0xbfc2c3);
                } else if shell == Clad::Panel && round {
                    part(Mat::STEEL, y + 0.07, 0.14, 0.008, 0xb4b6b7);
                } else {
                    part(Mat::BASE, y + 0.07, 0.14, 0.012, 0x2a2829);
                }
                // The panels of Line 9 run up to the ceiling (30242, 32346, 32350).
                if !nine_wells::ours(b) {
                    part(Mat::STEEL, y + h - 0.04, 0.08, 0.02, 0x9a9c9d);
                }
                line2_halls::shaft(b, id, posts.len(), [d, x, y], r, h);
                // Curved sheets meet at upright joints too (#27396, #30064, #29412,
                // #30096, #38366). Four to a shaft is an estimate.
                // The shafts that k3_survey.rs dresses have none.
                let dressed = soft || b.course.line.code.starts_with("K3") && matches!(id, "309" | "311" | "313");
                let sheets = round && !dressed && !eight && !faced && far.is_none() && (dress.finish.clad == Clad::Panel || shades.foot.is_some());
                if sheets && !WEB_LOOK && !nine && !plain_shaft(id) && b.course.line.code != "Ki" {
                    let across = (r + 0.007) * 2.;
                    for [w, l] in [[across, 0.01], [0.01, across]] {
                        b.box_(Mat::BASE, d, x, y + h / 2., w, h - 0.2, l, 0x6a6b6d);
                    }
                }
                super::stations::k3_survey::shaft(b, id, [d, x, y], r, h);
                // Joints of the curved panels.
                if nine {
                    nine_column(b, id, d, x, y, r, h, round && !faced);
                }
                let smooth = nine && id == "935" || plain_shaft(id) || !WEB_LOOK && b.course.line.code.starts_with("K3") && matches!(id, "311" | "313");
                if !smooth && shades.foot.is_none() && !eight && !faced && dress.finish.clad == Clad::Panel && (dress.round || !WEB_LOOK && b.course.line.code == "Kn") {
                    // Tens of kilometres out, places hold to some four
                    // millimetres, and a thinner joint sank into the shaft.
                    let proud = if rail_hall(&b.course.line.code, id).is_some() { 0.01 } else { 0.004 };
                    for at in [0.75, 1.48, 2.21] {
                        // At 4 mm the joints sank into the shaft here and there.
                        part(Mat::BASE, y + at, 0.01, js::max(proud, 0.007), 0x6a6b6d);
                    }
                }
                if let Some(cap) = shades.cap {
                    let [u, v] = paint.reach.unwrap_or([2.2, 2.55]);
                    part(Mat::BASE, y + (u + v) / 2., v - u, 0.006, cap);
                    for at in [u, v] {
                        part(Mat::STEEL, y + js::min(at, ROOM - 0.1), 0.05, 0.014, 0xc3c5c2);
                    }
                }
                // A pale drum and lamps on brackets over the stone shaft (29097).
                if paint.globe || far.is_some() {
                    if far.is_none() {
                        b.pole(Mat::BASE, d, x, y + (2.3 + h) / 2., r + 0.03, h - 2.3, 0xd9dcdd);
                    }
                    for k in [-1., 1.] {
                        b.box_(Mat::RUBBER, d + k * (r + 0.1), x, y + 2.12, 0.05, 0.05, 0.24, 0x2c2e30);
                        globe(b, d + k * (r + 0.2), x, y + 2.3, 0.155);
                    }
                }
                // A zigzag of tiles low on the shaft (29127). Short chords, held off
                // the tiles so that none dips into the shaft.
                if let Some(wave) = shades.wave {
                    let o = (r + 0.008) / js::cos(PI / 24.);
                    let p = |j: f64, k: f64| b.coord(d + js::cos(PI * j / 12.) * o, x + js::sin(PI * j / 12.) * o, y + k);
                    let at = |j: f64| 1.15 - 0.2 * js::abs(j % 8. - 4.);
                    for i in js::range(0., 24.) {
                        let (low, high) = (at(i), at(i + 1.));
                        b.quad(Mat::BASE, p(i, low), p(i + 1., high), p(i + 1., high + 0.16), p(i, low + 0.16), wave, 1.);
                    }
                }
                if let Some(stripe) = shades.stripe {
                    let line = &*b.course.line.code;
                    // One band at Euljiro 4-ga (32833).
                    let belts = if !WEB_LOOK && line.starts_with("K5") && id == "535" { &[2.24][..] } else { &[0.62, 2.24][..] };
                    for &at in rail_hall(line, id).map_or(belts, |r| r.belts) {
                        part(Mat::PAINT, y + at, 0.2, if rail_hall(line, id).is_some() { 0.014 } else { 0.006 }, stripe);
                    }
                }
                for &(at, deep, c) in paint.hoops.iter().filter(|hoop| hoop.0 + hoop.1 / 2. < h - 0.1) {
                    part(Mat::PAINT, y + at, deep, 0.007, c);
                }
                if let Some(color) = shades.staves {
                    let [low, high] = STAVES;
                    if round {
                        let n = js::max(6., js::round(PI * r / 0.1));
                        let o = (r + 0.008) / js::cos(PI / n / 2.);
                        let p = |j: f64, k: f64| b.coord(d + js::cos(PI * j / n) * o, x + js::sin(PI * j / n) * o, y + k);
                        for i in js::range(0., n) {
                            b.quad(Mat::PAINT, p(i * 2., low), p(i * 2. + 1., low), p(i * 2. + 1., high), p(i * 2., high), color, 1.);
                        }
                    }
                }
                if let Some(dado) = shades.dado.filter(|_| !paint.clean && !super::stations::k3_survey::tiled_foot(b, id)) {
                    let top = paint.dado_top.unwrap_or(1.2);
                    part(if paint.marbled { mat("post-marble") } else { Mat::BASE }, y + (0.14 + top) / 2., top - 0.14, 0.004, dado);
                }
                if id == "D14" && k % 2. != 0. && round {
                    diamonds(b, d, x, y, r, h);
                }
                match paint.pad {
                    Some(Pad::Round) => b.pole(Mat::BASE, d, x, y + 0.004, r + 0.42, 0.012, 0x34353a),
                    Some(Pad::Square) => {
                        let e = r + 0.4;
                        b.sweep(GLOSS_PAVING, d - e, d + e, &[P(x - e, y + 0.01), P(x + e, y + 0.01)], 0x34353a, PAVING_PITCH, 3.2);
                    }
                    Some(Pad::Frame) => {
                        let (e, w) = (r + 0.9, 0.42);
                        let strip = |u: f64, v: f64, l: f64, r: f64| b.sweep(GLOSS_PAVING, u, v, &[P(l, y + 0.01), P(r, y + 0.01)], 0x34353a, PAVING_PITCH, 3.2);
                        strip(d - e, d - e + w, x - e, x + e);
                        strip(d + e - w, d + e, x - e, x + e);
                        strip(d - e + w, d + e - w, x - e, x - e + w);
                        strip(d - e + w, d + e - w, x + e - w, x + e);
                    }
                    None => {}
                }
                b.face(Mat::SHADOW, d, x, y + 0.016, 2., 2., 0., 0xffffff, -HALF);
                posts.push([d, x, r, h]);
                // A round bench hugs the second pair of columns outside the gates where one is photographed.
                if s > 0. && k == 1. && round && paint.bench {
                    b.pole(Mat::BASE, d, x, y + 0.19, r + 0.1, 0.38, 0x4a4644);
                    b.pole(Mat::PAINT, d, x, y + 0.41, r + 0.42, 0.055, 0x9a6f45);
                }
            }
        }
    }
    posts
}
/// Tall diamonds in greens on a shaft that stands in a white bench, only in this
/// version (30737).
fn diamonds(b: &Batch, d: f64, x: f64, y: f64, r: f64, h: f64) {
    let o = (r + 0.012) / js::cos(PI / 24.);
    let p = |j: f64, k: f64| b.coord(d + js::cos(PI * j / 12.) * o, x + js::sin(PI * j / 12.) * o, y + k);
    let (low, high) = (0.5, h - 0.12);
    for (i, color) in (0..12).zip([0xb9cf7a, 0x8fbfae, 0xd5dca0, 0x4f8a3c].into_iter().cycle()) {
        let j = 2. * i as f64;
        let middle = low + (high - low) * if i % 2 == 0 { 0.38 } else { 0.62 };
        for q in [j - 0.8, j + 0.8] {
            b.quad(Mat::PAINT, p(q, middle), p(j, low), p(j, high), p(j, high), color, 1.);
            b.quad(Mat::PAINT, p(q, middle), p(j, high), p(j, low), p(j, low), color, 1.);
        }
    }
    b.pole(Mat::BASE, d, x, y + 0.2, r + 0.34, 0.4, 0xe9eae6);
    b.pole(Mat::PAINT, d, x, y + 0.42, r + 0.46, 0.05, 0xf1f2ee);
}
/// Two flights up to the street. The way out goes on from their landing.
/// `lit` adds a line of tubes that climbs along both walls and a lower rail for
/// children (25163, 32503, 32807).
fn exits(b: &Batch, hall: &Hall, wall: Color, tile: Wall, lining: Option<Mat>, lit: bool, moving: bool) {
    let (face, wall) = lining.map_or((tile.material(), wall), |steel| (steel, color(0xb9bdbe)));
    let &Hall { y, z, mouths, .. } = hall;
    let n = hall.climb();
    let run = hall.mouth_run();
    let up = y + n * RISER;
    let head = 2.48;
    for (k, x) in mouths.into_iter().enumerate() {
        let l = x - MOUTH_WIDTH / 2.;
        let r = x + MOUTH_WIDTH / 2.;
        let belts = moving && k == 1;
        if belts {
            // Their treads are a little shorter, so they begin later and end at the landing.
            let foot = z + 0.6 + n * (0.3 - 0.292);
            b.sweep(PAVING, z + 0.6, foot, &[P(l, y), P(r, y)], 0xc9c7c2, PAVING_PITCH, 3.2);
            for o in [-1., 1.] {
                escalator(b, foot + 0.146, x + o * LIFT_WIDTH / 2., y, n as usize, GREEN_SIDE);
            }
            // Gate posts with a red and a green light.
            for (o, light) in [(-1.24, 0xd23a34), (-0.12, 0xd23a34), (0.12, 0x35b36a), (1.24, 0x35b36a)] {
                b.box_(Mat::STEEL, z + 0.2, x + o, y + 0.5, 0.14, 1., 0.14, 0xc3c6c7);
                b.box_(Mat::LIGHT, z + 0.125, x + o, y + 0.9, 0.09, 0.09, 0.01, light);
            }
        }
        b.sweep(PAVING, z, z + 0.6, &[P(l, y), P(r, y)], 0xc9c7c2, PAVING_PITCH, 3.2);
        for i in js::range(0., if belts { 0. } else { n }) {
            let d = z + 0.75 + i * 0.3;
            // Grey stone in the photographs of Lines 3 and 4 (46204, 32674, 24619). The
            // scanned granite is dark brown.
            // On the Sillim Line as well (45355, 45348).
            let (stone, tone) = if lit || !WEB_LOOK && b.course.line.code == "Kn" { (Mat::CEMENT, if i % 2. == 0. { 0xaeaca6 } else { 0xa6a49e }) } else { (Mat::GRANITE, 0xb9b6b0) };
            b.box_(stone, d, x, y + (i + 0.5) * RISER, MOUTH_WIDTH, RISER, 0.3, tone);
            b.box_(
                Mat::STEEL,
                d - 0.13,
                x,
                y + (i + 1.) * RISER + 0.002,
                MOUTH_WIDTH - 0.06,
                0.008,
                0.04,
                if lit { 0x77756f } else { 0xd9ad48 },
            );
        }
        // Solid below the treads, so nobody sees through the flight.
        b.sweep(PAVING, z + 0.6 + n * 0.3, z + run, &[P(l, up), P(r, up)], 0xc9c7c2, PAVING_PITCH, 3.2);
        for (side, s) in [(l, 1.), (r, -1.)] {
            b.sweep(face, z, z + run, &[P(side, y), P(side, up + head)], wall, tile.pitch(), 3.2);
            b.rod(
                Mat::STEEL,
                b.coord(z + 0.5, side + s * 0.09, y + 0.86),
                b.coord(z + 0.6 + n * 0.3, side + s * 0.09, up + 0.86),
                0.022,
                0xc3c8c9,
                0.,
            );
            if lit {
                let at = |d: f64, off: f64, h: f64| b.coord(d, side + s * off, h);
                let (foot, top) = (z + 0.6, z + 0.6 + n * 0.3);
                b.rod(Mat::STEEL, at(z + 0.5, 0.09, y + 0.62), at(top, 0.09, up + 0.62), 0.018, 0xc3c8c9, 0.);
                b.rod(Mat::STEEL, at(foot, 0.05, y + 2.12), at(top, 0.05, up + 2.12), 0.05, 0xd5d8d8, 0.);
                b.rod(Mat::LAMP, at(foot, 0.1, y + 2.1), at(top, 0.1, up + 2.1), 0.022, 0xf2f5ff, 0.);
            }
        }
        // The ceiling climbs with the stairs.
        let low = |d: f64| head - 0.02 + (up - y) * js::min(1., js::max(0., (d - z - 0.6) / js::max(0.3, n * 0.3)));
        b.sweep_with(
            CEILING,
            z,
            z + run,
            &[P(l, y), P(r, y)],
            0xdedcd6,
            CEILING_PITCH,
            0.6,
            Sweep {
                height: Some(&|d, _, _| y + low(d)),
                ..Sweep::default()
            },
        );
        Sheets(b).draw(face, z + run, l, r, up, up + head, wall, tile.pitch());
        b.box_(Mat::LAMP, z + run - 0.5, x, up + head - 0.06, 1.22, 0.03, 0.2, 0xe8f0ff);
        b.box_(Mat::LAMP, z + run - 0.02, x, up + 2., 0.9, 0.3, 0.02, 0x9fe8b4);
    }
}
/// Lining of the stairs as far as it can be seen from the platform, for as
/// long as there is no hall.
pub fn build_shaft(b: &Batch, hall: &Hall, wall: u32, finish: &Finish, ceiling: u32) {
    if hall.doors {
        // A lobby behind each door hides the empty building.
        let y = hall.y;
        let high = y + DOOR_HEAD;
        let (key, pitch) = (finish.wall.material(), finish.wall.pitch());
        // 끝 벽에서 안쪽으로 잰다. 반대쪽 끝에도 계단이 있으면 거기에도 짓는다.
        for (at, into) in [(hall.a, 1.)].into_iter().chain(hall.back.map(|[_, end]| (end, -1.))) {
            let inner = at + into * 3.;
            let [a, z] = if into > 0. { [at - 0.2, inner] } else { [inner, at + 0.2] };
            for [l, r] in hall.flights.iter().map(door_span) {
                b.sweep(PAVING, a, z, &[P(l, y + 0.004), P(r, y + 0.004)], 0xc9c8c3, PAVING_PITCH, 3.2);
                for x in [l, r] {
                    b.sweep(key, a, z, &[P(x, y), P3(x, high, 0.8)], wall, pitch, 3.2);
                }
                Sheets(b).draw(key, inner, l, r, y, high, wall, pitch);
                b.sweep(CEILING, a, z, &[P(l, high), P(r, high)], ceiling, CEILING_PITCH, 3.2);
                b.box_(Mat::LAMP, at + into * 1.4, (l + r) / 2., high - 0.03, 1.2, 0.03, 0.2, 0xe8f0ff);
            }
        }
        // 건물 밑에서 되돌아 올라오는 계단의 구멍과 그 꼭대기의 바닥.
        if let Some([r0, r1]) = hall.opposite() {
            let from = r0 - 1.1;
            for flight in &hall.flights {
                let [l, r] = [-1., 1.].map(|s| flight.x + s * (flight.width / 2. + 0.11));
                b.sweep(PAVING, from, r0, &[P(l, y + 0.004), P(r, y + 0.004)], 0xc9c8c3, PAVING_PITCH, 3.2);
                well_lining(b, (key, pitch, wall), [from, r1], flight, [y - 0.52, y + 2.7], ceiling);
            }
        }
        return;
    }
    let [w0, w1] = hall.well;
    let end = hall.moving.map_or(w1 + 2.4, |m| m[1]);
    // 마주 보는 두 계단의 안벽은 그 가운데에서 끝난다.
    let middle = hall.middle();
    let end = middle.map_or(end, |middle| js::min(end, middle - 0.02));
    open_walls(b, hall, color(wall), finish.wall.material(), finish.wall.pitch());
    if let Some(Open { reach, .. }) = hall.open {
        // The part of the hall that is seen from the platform and the trains.
        let &Hall { y, left, right, .. } = hall;
        let (key, pitch) = (finish.wall.material(), finish.wall.pitch());
        let (a, z, high) = (w0 - 3., w1 + 3., y + ROOM);
        for x in [left, right] {
            b.sweep(key, a, z, &[P(x, y), P3(x, high, 0.8)], wall, pitch, 3.2);
        }
        for d in [a, z] {
            Sheets(b).draw(key, d, left, right, y, high, wall, pitch);
        }
        for [u, v, l, r] in [[a, w0, left, right], [w1, z, left, right], [w0, w1, left + reach, right - reach]] {
            b.sweep(PAVING, u, v, &[P(l, y), P(r, y)], 0xd8d8d4, PAVING_PITCH, 3.2);
        }
        let bright = Sweep { lum: Some(&|_, _, _| 2. * HALL_GLOW), ..Sweep::default() };
        b.sweep_with(CEILING, a, z, &[P(left, high), P(right, high)], pale(ceiling), CEILING_PITCH, 1.5, bright);
        for d in js::upto(a + 1.5, z, 3.) {
            for x in [left + 1.6, left + 4.4, (left + right) / 2., right - 4.4, right - 1.6] {
                b.box_(Mat::LAMP, d, x, high - 0.02, 0.6, 0.02, 0.6, 0xe8f0ff);
            }
        }
        return;
    }
    let top = hall.y + 2.7;
    let (key, pitch) = (finish.wall.material(), finish.wall.pitch());
    for flight in &hall.flights {
        let low = hall.y - 0.52;
        for span in [[w0, end]].into_iter().chain(hall.rear.map(|[r0, r1]| [middle.map_or(r0 - 2.4, |middle| js::max(r0 - 2.4, middle + 0.02)), r1])) {
            well_lining(b, (key, pitch, wall), span, flight, [low, top], ceiling);
        }
    }
}
/// 한 계단의 구멍 둘레를 막는 벽과 천장, 그 등.
fn well_lining(b: &Batch, (key, pitch, wall): (Mat, f64, u32), [u, v]: [f64; 2], &Flight { x, width, .. }: &Flight, [low, top]: [f64; 2], ceiling: u32) {
    let l = x - width / 2. - 0.11;
    let r = x + width / 2. + 0.11;
    for side in [l, r] {
        b.sweep(key, u, v, &[P(side, low), P3(side, top, 0.8)], wall, pitch, 3.2);
    }
    for d in [u, v] {
        Sheets(b).draw(key, d, l, r, low, top, wall, pitch);
    }
    b.sweep(CEILING, u, v, &[P(l, top), P(r, top)], ceiling, CEILING_PITCH, 3.2);
    for d in js::upto(u + 1.5, v, 2.6) {
        b.box_(Mat::LAMP, d, x, top - 0.03, 1.2, 0.03, 0.2, 0xe8f0ff);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::seoul::network::{Database, departure};

    #[test]
    fn an_eye_in_the_hall_is_indoors() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
        let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "K3", 5, 1., None, None);
        let c = Course::new(&plan.line, plan.dir, &tracks);
        let st = &c.stations[3];
        let d = st.d;
        for turn in [None, Some(d)] {
            let hall = Hall { y: -6., a: d + 10., gate: d + 30., z: d + 50., left: -5., right: 7., turn, ..Hall::default() };
            // Its own distances run backwards when it is turned.
            let hall = keep_hall(&c, st, hall);
            let around = |own: f64, x: f64, y: f64| within_hall(&c, st, hall.place(&c, own, x, y), hall.track_d(own));
            assert_eq!(around(d + 30., 6., -4.4), 1.);
            assert_eq!(around(d + 30., -6., -4.4), 0., "beside it");
            assert_eq!(around(d + 30., 1., 1.6), 0., "on the platform above");
            assert_eq!(around(d + 60., 1., -4.4), 0., "beyond its end");
            let exit = around(d + 48.5, 1., -4.4);
            assert!(exit > 0. && exit < 1., "{exit}");
        }
    }
    #[test]
    fn a_wall_is_clear_where_nothing_was_drawn() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
        let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "K3", 5, 1., None, None);
        let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
        let d = c.stations[3].d;
        let kit = Arc::new(Surfaces::default());
        let b = Batch::new(&c, &kit, "test");
        let clear = |at: f64, s: f64| b.clear(at, 5. * -s, s, 0.6, [0.012, 0.8], [0.2, 2.3]);
        for s in [-1., 1.] {
            // The wall itself and a line painted on it leave it free.
            b.sweep(Mat::BASE, d - 20., d + 20., &[P(5. * -s, 0.), P(5. * -s, 3.)], 0xffffff, 1., 3.2);
            b.sweep(Mat::BASE, d - 20., d + 20., &[P(-5. * s + s * 0.007, 1.), P(-5. * s + s * 0.007, 1.2)], 0xffffff, 1., 3.2);
            assert!(clear(d, s));
            b.face(Mat::BASE, d + 1., -5. * s + s * 0.02, 1.5, 1., 1., s * HALF, WHITE, 0.);
            b.sweep(Mat::BASE, d - 9., d - 3., &[P(-5. * s + s * 0.03, 1.), P(-5. * s + s * 0.03, 2.)], 0xffffff, 1., 3.2);
            assert!(!clear(d, s), "a poster");
            assert!(!clear(d - 5., s), "a panel longer than the space");
            assert!(clear(d - 1.5, s) && clear(d + 3., s));
        }
    }
    #[test]
    fn deep_things_keep_off_the_stairs_along_a_wall() {
        if WEB_LOOK {
            return;
        }
        let flights = [-5.5, 9.5].map(|x| flight(0., x, 2.4, 5.));
        let hall = Hall { a: -5., gate: 15., z: 32., left: -7., right: 11., flights: flights.to_vec(), well: [0., 6.4], ..Hall::default() };
        for side in [0, 1] {
            assert!(hall.over_stairs(6.5, 0.5, side), "on the last treads");
            assert!(hall.over_stairs(0.2, 0.5, side), "over the first ones");
            assert!(!hall.over_stairs(7.4, 0.5, side) && !hall.over_stairs(-1., 0.5, side));
        }
        // 마주 보는 계단은 뒤로 나온다.
        let both = Hall { rear: Some([10., 16.4]), ..hall.clone() };
        assert!(both.over_stairs(9.3, 0.5, 0) && !both.over_stairs(9., 0.5, 0) && !both.over_stairs(17.2, 0.5, 0));
        // 가운데의 계단은 벽의 물건과 겹치지 않는다.
        let island = Hall { flights: vec![flight(0., 2., 2.4, 5.)], ..hall };
        assert!(!island.over_stairs(3., 0.5, 0) && !island.over_stairs(3., 0.5, 1));
    }
    /// 하남시청의 기둥은 개찰구 안쪽의 가운데에 둘뿐이고(42813, 6683, 44441), 두 계단에서 넓은 개찰구로 가는 길을 비킨다.
    #[test]
    fn the_columns_of_hanam_city_hall_stand_in_the_middle() {
        use crate::scene::station::Station;
        use crate::seoul::network::seoul_network;
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let line = net.iter().find(|l| l.code == "K5").unwrap();
        let from = line.stops.iter().position(|s| s.code == "556").unwrap();
        for dir in [1., -1.] {
            let from = if dir > 0. { from } else { from + 2 };
            let (plan, tracks) = departure(&db, "K5", from, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let kit = Surfaces::open();
            // The city sets this one.
            kit.set("Seoul foliage", Material::standard());
            let st = c.stations.iter().find(|st| st.stop.code == "557").unwrap();
            let station = Station::new(&c, &kit, st, &net);
            let up = station.upstairs.as_ref().unwrap();
            let hall = &*up.hall;
            let b = Batch::new(&c, &kit, "Ticket hall").turned(hall.turned());
            let paint = paint("K5", "557").unwrap();
            let crown = Some((Crown::Well, crown_oval(Crown::Well, hall.gate, hall.z, hall.left, hall.right)));
            let landing = hall.opposite().unwrap()[1];
            let aisle = (hall.right - hall.left) * 0.34;
            let posts = columns(&b, hall, "557", &up.dress, &paint, aisle, landing, [f64::NEG_INFINITY, f64::INFINITY], &crown, &|_| 3.);
            assert_eq!(posts.len(), 2, "{dir}: {posts:?}");
            let (middle, lane) = (hall.middle().unwrap(), wide_gate(&c, st, hall));
            for [d, x, r, _] in posts {
                assert!(d < hall.gate && js::abs(x - (hall.left + hall.right) / 2.) < 0.01, "{dir}: {:.2}, {x:.2}", d - hall.gate);
                // 몸의 반지름은 0.22 m다. 두 꼭대기 사이를 가로지르는 줄과 넓은 개찰구로 가는 줄.
                assert!(js::abs(d - middle) > r + 0.22 + 0.35, "{dir}: 건너는 길에서 {:.2}", js::abs(d - middle));
                assert!(d < middle || js::abs(x - lane) > r + 0.22 + 0.3, "{dir}: 개찰구로 가는 길에서 {:.2}", js::abs(x - lane));
            }
            // 발매기와 환급기는 두 무리 사이의 난간 바로 밖에 서고, 개찰구의 몸통에서 사람이 지날 만큼 떨어진다.
            *b.boxes.borrow_mut() = Some(vec![]);
            machines_amid_gates(&b, hall);
            let boxes = b.boxes.take().unwrap();
            let gap = gate_split("K5", "557").unwrap().gap;
            assert_eq!(boxes.len(), 6, "{dir}");
            for q in boxes {
                let aside = js::abs(q.x - (hall.left + hall.right) / 2.) + js::abs(q.w) / 2.;
                assert!(aside < gap / 2. - 0.17 - 0.6, "{dir}: 옆으로 {aside:.2}");
                assert!(q.d - q.l / 2. > hall.gate + 0.05 && q.d + q.l / 2. < hall.gate + 1., "{dir}: {:.2}", q.d - hall.gate);
            }
        }
    }
    /// 갈리지 않은 줄은 붙은 한 줄 그대로이고, 갈린 줄은 두 역에만 있다.
    #[test]
    fn only_two_rows_of_gates_part() {
        let mut parted: Vec<_> = PAINTS.iter().filter(|(_, p)| p.split.is_some()).map(|(key, _)| *key).collect();
        parted.sort();
        assert_eq!(parted, [("K3", "312"), ("K5", "557")]);
        for (left, right, most) in [(-6.9, 11.1, 6.), (-6.9, 11.1, 8.), (-8.85, 12.71, 9.), (-5., 6.3, 14.)] {
            let (lanes, [x0, end]) = gate_row(left, right, most);
            let (posts, cut) = gate_posts(left, right, most, None);
            assert!(cut.is_none() && posts.len() == lanes as usize + 2);
            assert!(posts[..posts.len() - 1].iter().enumerate().all(|(i, &x)| x == x0 + i as f64 * GATE_PITCH));
            assert_eq!(posts[posts.len() - 1], x0 + (end - x0));
        }
        let split = Split { left: 3., right: 4., gap: 4. };
        let (posts, cut) = gate_posts(-7., 11., 0., Some(split));
        assert_eq!((posts.len(), cut), (4 + 6, Some(3)));
        assert!(js::abs(posts[3]) < 1e-9 && js::abs(posts[4] - 4.) < 1e-9, "{posts:?}");
        // 좁은 대합실에서는 틈이 준다.
        let (posts, _) = gate_posts(-5., 7., 0., Some(split));
        assert!(posts[posts.len() - 1] < 7. - 0.5 && posts[4] > posts[3], "{posts:?}");
    }
    /// 하남시청(42813, 44438)과 마두(42042, 36377)의 개찰구는 가운데 기둥의 양쪽으로 갈린다. 넓은 칸으로 가는 길은 계단의
    /// 구멍과 가운데 기둥을 비킨다. 사람의 반지름은 0.22 m다.
    #[test]
    fn the_gates_part_round_the_column_in_the_middle() {
        use crate::scene::station::Station;
        use crate::seoul::network::seoul_network;
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        for (code, id, narrow) in [("K5", "557", [3, 3]), ("K3", "312", [4, 4])] {
            let line = net.iter().find(|l| l.code == code).unwrap();
            let at = line.stops.iter().position(|s| s.code == id).unwrap();
            for dir in [1., -1.] {
                let from = if dir > 0. { at - 1 } else { at + 1 };
                let (plan, tracks) = departure(&db, code, from, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let kit = Surfaces::open();
                // The city sets this one.
                kit.set("Seoul foliage", Material::standard());
                let st = c.stations.iter().find(|st| st.stop.code == id).unwrap();
                let station = Station::new(&c, &kit, st, &net);
                let hall = &*station.upstairs.as_ref().unwrap().hall;
                let (middle, gap) = ((hall.left + hall.right) / 2., gate_split(code, id).unwrap().gap);
                let lanes = gate_lanes(&c, st, hall);
                let sides = [lanes.iter().filter(|x| **x < middle).count(), lanes.iter().filter(|x| **x > middle).count() - 1];
                assert_eq!(sides, narrow, "{id} {dir}: {lanes:?}");
                for x in &lanes {
                    assert!(js::abs(x - middle) > gap / 2. + GATE_PITCH / 2. - 1e-6, "{id} {dir}: {x:.2}, 틈 {gap}");
                }
                let [start, end] = gate_span(&c, st, hall);
                assert!(start > hall.left + 0.5 && end < hall.right - 0.5, "{id} {dir}: {start:.2}, {end:.2}");
                assert!(js::abs(lanes[lanes.len() - 1] - wide_gate(&c, st, hall)) < 1e-6);
                // 대합실을 지나는 승객의 길은 9호선에만 있다. 두 역에 생기면 그 길도 갈린 칸을 따라야 한다.
                assert!(crate::scene::hall_places::hall_places(&c, st, hall).is_none());
                let way = way_through_gates(&c, st, hall, hall.middle().unwrap());
                for leg in way.windows(2) {
                    for i in 0..=40 {
                        let [d, x] = [0, 1].map(|k| leg[0][k] + (leg[1][k] - leg[0][k]) * f64::from(i) / 40.);
                        // 구멍 둘레의 난간은 0.12 m다.
                        let near = |[u, v]: [f64; 2], p: f64| p > u - 0.12 - 0.22 && p < v + 0.12 + 0.22;
                        let falls = hall.wells().any(|well| near(well, d)) && hall.holes().iter().any(|hole| near(*hole, x));
                        assert!(!falls, "{id} {dir}: 구멍 곁 {:.2}, {x:.2}", d - hall.gate);
                        assert!(d > hall.gate - 1. || js::abs(x - middle) > 0.7 + 0.42 + 0.22, "{id} {dir}: 기둥 곁 {x:.2}");
                    }
                }
            }
        }
    }
    /// 대합실에 놓은 물건이 계단의 구멍 위에 서지 않는다. 모든 노선을 한 방향으로 지으며 대합실의 네모난 상자만 본다.
    /// 땅과 거리, 열차는 짓지 않는다. 둥근 물건과 0.3 m보다 얇은 판, 난간은 세지 않는다. 한 노선만 보려면 `LINES=K7`.
    #[test]
    fn nothing_stands_over_the_stairs() {
        use crate::scene::station::Station;
        use crate::seoul::network::seoul_network;
        use std::sync::Mutex;
        use std::sync::atomic::{AtomicUsize, Ordering};
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let only = std::env::var("LINES").ok();
        let lines: Vec<_> = net.iter().filter(|l| only.as_ref().is_none_or(|list| list.split(',').any(|c| c == l.code))).collect();
        let (next, seen, found) = (AtomicUsize::new(0), AtomicUsize::new(0), Mutex::new(vec![]));
        let work = || {
            while let Some(line) = lines.get(next.fetch_add(1, Ordering::Relaxed)) {
                let code = &*line.code;
                // 끝 역이 타는 곳이 아닌 노선은 다음 역에서 떠난다.
                let begin = |i| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| departure(&db, code, i, 1., None, None))).ok();
                let Some((plan, tracks)) = (0..line.stops.len()).find_map(begin) else {
                    println!("{code}: 떠날 수 없음");
                    continue;
                };
                let c = Arc::new(Course::new(&plan.line, 1., &tracks));
                let kit = Arc::new(Surfaces::open());
                // The city sets this one.
                kit.set("Seoul foliage", Material::standard());
                for st in c.stations.iter().filter(|st| !st.absent) {
                    let station = Station::new(&c, &kit, st, &net);
                    let Some(up) = station.upstairs.as_ref().filter(|up| !up.hall.doors || up.hall.rear.is_some()) else { continue };
                    let hall = &*up.hall;
                    let own = hall.lane.as_ref().map_or(&c, |lane| &lane.course);
                    let b = Batch::new(own, &kit, "Ticket hall").turned(hall.turned());
                    *b.boxes.borrow_mut() = Some(vec![]);
                    build_hall(&b, &up.st, hall, &up.dress, &up.labels);
                    seen.fetch_add(1, Ordering::Relaxed);
                    let holes = hall.holes();
                    let ceiling = hall.high.unwrap_or(ROOM);
                    let boxes = b.boxes.take().unwrap_or_default();
                    // 안쪽 승강기의 단추 판. 물건이 구멍 뒤의 벽을 다 채우면 승강기가 설 자리가 없다.
                    let call = |q: &BoxCall| (js::abs(q.w), js::abs(q.h), js::abs(q.l)) == (0.004, 0.09, 0.08) && q.d < hall.gate;
                    let full = [("K4", "423"), ("K4", "427"), ("K4", "439"), ("K7", "723"), ("K7", "731"), ("K7", "732"), ("K7", "735"), ("K7", "744"), ("K7", "747")];
                    if full.contains(&(code, &*st.stop.code)) && !boxes.iter().any(call) {
                        found.lock().unwrap().push((false, format!("{code} {} {}: 안쪽 승강기가 없음", st.stop.code, st.stop.name)));
                    }
                    let over = |at: f64, size: f64, [low, high]: [f64; 2]| at + js::abs(size) / 2. > low + 0.05 && at - js::abs(size) / 2. < high - 0.05;
                    for q in boxes {
                        let (low, high) = (q.y - js::abs(q.h) / 2. - hall.y, q.y + js::abs(q.h) / 2. - hall.y);
                        // 아래에서 올라오는 계단이나 머리 위의 표지가 아니다.
                        let stands = low > -0.1 && low < 1.9 && high > 0.3 && js::abs(q.w) > 0.3 && js::abs(q.l) > 0.3;
                        // 응암과 연신내에서 계단을 따라 층층이 내려오는 천장. 바닥에서 떨어져 천장까지 이어진다.
                        let hangs = low > 0.05 && high > ceiling - 0.05;
                        // 둘레의 계단으로 드나드는 대합실은 길이가 없는 구멍을 적는다.
                        if stands && !hangs && hall.wells().filter(|[u, v]| v > u).any(|well| over(q.d, q.l, well)) && holes.iter().any(|&hole| over(q.x, q.w, hole)) {
                            let what = format!("{code} {} {}: {:.2}×{:.2}×{:.2} m, 개찰구에서 {:+.2}, 옆으로 {:.2}", st.stop.code, st.stop.name, q.l, q.h, q.w, q.d - hall.gate, q.x);
                            found.lock().unwrap().push((apart(code, &st.stop.name), what));
                        }
                    }
                }
            }
        };
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(work);
            }
        });
        let mut found = found.into_inner().unwrap();
        found.sort();
        let (later, wrong): (Vec<_>, Vec<_>) = found.into_iter().partition(|f| f.0);
        println!("{} halls, {} on stairs elsewhere: {later:#?}", seen.load(Ordering::Relaxed), later.len());
        assert!(only.is_some() || seen.load(Ordering::Relaxed) > 100);
        assert!(wrong.is_empty(), "{}: {wrong:#?}", wrong.len());
    }

    /// 따로 맞추고 있는 역. 흠은 적기만 한다.
    fn apart(code: &str, name: &str) -> bool {
        code.starts_with("K9") || code.starts_with("Kc") || code == "Km" || code.starts_with("K1") && matches!(name, "구로" | "영등포" | "용산" | "남영")
    }
    /// 계단을 낮은 끝에서 높은 끝까지 디딤을 따라 오르며, 디딤 위 2 m 안을 가로막는 것을 적는다. `width`를 다섯 줄로 나누어 재고,
    /// 이웃한 두 줄이 같은 자리에서 막힐 때만 센다. 난간과 이동계단의 옆판은 한 줄에만 걸린다.
    fn covered(shown: &[crate::scene::solids::Shell], ends: [Vector3; 2], width: f64) -> Option<String> {
        const CLEAR: f64 = 2.;
        const STEP: f64 = 0.15;
        /// 이만큼 갈 때마다 둘레의 삼각형을 새로 모은다.
        const FRESH: usize = 20;
        let [low, high] = if ends[0].y < ends[1].y { ends } else { [ends[1], ends[0]] };
        let (dx, dz) = (high.x - low.x, high.z - low.z);
        let run = (dx * dx + dz * dz).sqrt();
        let (dx, dz) = (dx / run, dz / run);
        let at = |t: f64, o: f64| [low.x + dx * t - dz * o, low.z + dz * t + dx * o];
        let mut level = [low.y; 5];
        let mut solids = crate::scene::solids::Solids::default();
        let mut found: Vec<String> = vec![];
        for k in 0usize.. {
            let t = (k + 1) as f64 * STEP;
            if t > run - 0.05 {
                break;
            }
            if k % FRESH == 0 {
                let [x, z] = at(t + STEP * FRESH as f64 / 2., 0.);
                solids.clear(x, level[2], z, 0);
                shown.iter().for_each(|shell| solids.add(shell));
            }
            let mut room = [f64::INFINITY; 5];
            for (i, y) in level.iter_mut().enumerate() {
                let [x, z] = at(t, (i as f64 - 2.) * 0.15 * width);
                let tread = solids.floor(x, z, *y + 0.35);
                // 디딤이 끊기면 그 높이에 머문다. 끝까지 이어지지 않으면 아래에서 걸린다.
                if tread > *y - 0.35 {
                    *y = tread;
                }
                room[i] = solids.ceiling(x, z, *y + 0.3) - *y;
            }
            if room.windows(2).any(|pair| pair[0] < CLEAR && pair[1] < CLEAR) {
                found.push(format!("{t:.1} m 올라가 {:.2} m 높이에서 여유 {:.2}", level[2] - low.y, room.into_iter().fold(f64::INFINITY, f64::min)));
            }
        }
        level.sort_by(f64::total_cmp);
        if js::abs(level[2] - high.y) > 0.5 {
            found.push(format!("디딤이 끝까지 이어지지 않음: 끝보다 {:+.2} m", level[2] - high.y));
        }
        let (first, last) = (found.first()?, found.last()?);
        Some(format!("{}곳: {first} ~ {last}", found.len()))
    }
    /// 대합실이 있는 역의 모든 계단에서 디딤 위 2 m 안을 바닥판, 벽의 밑면, 천장, 지붕, 보가 가로막지 않는다. 승강장과 대합실을
    /// 실제로 지어 삼각형으로 본다. 승강장의 계단은 대합실이 보일 때와, 멀리서 그 대신 구멍의 안벽만 보일 때를 저마다 재고, 마주 보는
    /// 둘째 계단과 대합실에서 나가는 계단도 잰다. 승강장의 계단은 타고 온 쪽의 것만 적히므로 두 방향으로 짓는다.
    /// 보통은 대표 노선만 본다. 다른 노선은 `PLACES=K7,Ka`, 전 노선은 `PLACES=all`. 문으로 드는 대합실의 둘째 계단(오류동, 성환)은
    /// `gyeongin.rs`의 시험이 본다. 땅과 거리의 출구는 짓지 않는다.
    #[test]
    fn nothing_covers_the_stairs_of_any_hall() {
        use crate::scene::platform_access::platform_exits;
        use crate::scene::solids::shells;
        use crate::scene::station::Station;
        use crate::seoul::network::seoul_network;
        use std::sync::Mutex;
        use std::sync::atomic::{AtomicUsize, Ordering};
        /// 보통의 땅속 역과 고가역, 마주 보는 계단, 계단참이 있는 은행, 대합실로 가지 않는 짧은 계단이 이 노선들에 있다.
        const USUAL: &str = "K3,K7,Ka,Kd";
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let wanted = std::env::var("PLACES").unwrap_or(USUAL.into());
        let lines: Vec<_> = net.iter().filter(|l| wanted == "all" || wanted.split(',').any(|w| w == l.code)).collect();
        for w in wanted.split(',').filter(|w| *w != "all") {
            assert!(lines.iter().any(|l| l.code == w), "없는 노선: {w}");
        }
        let jobs: Vec<_> = lines.into_iter().flat_map(|l| [(l, 1.), (l, -1.)]).collect();
        let (next, halls, flights, found) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0), Mutex::new(vec![]));
        let work = || {
            while let Some(&(line, dir)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                let code = &*line.code;
                // 끝 역이 타는 곳이 아닌 노선은 다음 역에서 떠난다.
                let count = line.stops.len();
                let begin = |i| {
                    let from = if dir > 0. { i } else { count - 1 - i };
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| departure(&db, code, from, dir, None, None))).ok()
                };
                let Some((plan, tracks)) = (0..count).find_map(begin) else {
                    found.lock().unwrap().push((false, format!("{code} {dir}: 떠날 수 없음")));
                    continue;
                };
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let spot = |d: f64, x: f64, y: f64| {
                    let p = c.place(d, x, y);
                    Vector3 { x: p.x, y: p.y, z: p.z }
                };
                let kit = Surfaces::open();
                // 이 재질은 도시가 만든다.
                kit.set("Seoul foliage", Material::standard());
                for st in c.stations.iter().filter(|st| !st.absent) {
                    let station = Station::new(&c, &kit, st, &net);
                    let Some(up) = &station.upstairs else { continue };
                    let hall = &*up.hall;
                    halls.fetch_add(1, Ordering::Relaxed);
                    // 땅이 깊다고 보아 나가는 계단이 끝까지 선다.
                    hall.buried(&c, |_, _| 1e3);
                    let mut ways: Vec<(String, [Vector3; 2], f64)> = vec![];
                    for (i, e) in platform_exits(&c, st).iter().enumerate().filter(|(_, e)| e.steps > 0.) {
                        ways.push((format!("승강장 {i}"), [spot(e.d, e.x, e.y), spot(e.end_d, e.end_x, e.end_y)], e.width));
                    }
                    if let Some(rear) = hall.rear.filter(|rear| !hall.doors && rear[1] > rear[0]) {
                        let f = c.line.train.floor - 0.026;
                        for (i, flight) in hall.flights.iter().enumerate().filter(|(_, flight)| flight.count > 0.) {
                            let foot = rear[0] + hall.well[1] - flight.d;
                            let top = foot - flight.count * TREAD;
                            ways.push((format!("둘째 {i}"), [hall.place(&c, foot, flight.x, f), hall.place(&c, top, flight.x, hall.y)], flight.width));
                        }
                    }
                    let platform = ways.len();
                    let climb = hall.climb();
                    for (i, x) in hall.mouths.into_iter().enumerate().filter(|_| climb > 0.) {
                        let foot = hall.z + 0.6;
                        ways.push((format!("나가는 {i}"), [hall.place(&c, foot, x, hall.y), hall.place(&c, foot + climb * 0.3, x, hall.y + climb * RISER)], MOUTH_WIDTH));
                    }
                    flights.fetch_add(ways.len(), Ordering::Relaxed);
                    let body = shells(&station.model);
                    let upstairs = up.build(&c, &kit, &|_, _| 0.);
                    let states = [("대합실이 보일 때", Some(&upstairs), ways.len()), ("안벽만 보일 때", station.shaft.as_ref(), platform)];
                    for (state, over, count) in states {
                        let Some(over) = over else { continue };
                        let shown: Vec<_> = body.iter().cloned().chain(shells(over)).collect();
                        for (name, ends, width) in &ways[..count] {
                            if let Some(what) = covered(&shown, *ends, *width) {
                                let what = format!("{code} {} {} {dir} {name}, {state}, {what}", st.stop.code, st.stop.name);
                                found.lock().unwrap().push((apart(code, &st.stop.name), what));
                            }
                        }
                    }
                }
            }
        };
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(work);
            }
        });
        let mut found = found.into_inner().unwrap();
        found.sort();
        let (later, wrong): (Vec<_>, Vec<_>) = found.into_iter().partition(|f| f.0);
        let (halls, flights) = (halls.into_inner(), flights.into_inner());
        println!("{wanted}: 대합실 {halls}곳, 계단 {flights}개. 따로 맞추는 역 {}: {later:#?}", later.len());
        assert!(halls > 0 && flights > 0, "{wanted}: 잰 계단이 없다");
        assert!(wrong.is_empty(), "가로막힌 계단 {}: {wrong:#?}", wrong.len());
    }

}

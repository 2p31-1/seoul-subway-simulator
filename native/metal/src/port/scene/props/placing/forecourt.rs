//! Small things on the squares in front of the ways in: roofs over bicycles,
//! telephone boxes, a town map, stone blocks, planters, bowls of flowers and a
//! bench round a tree. Only exits whose number can be read in a photograph, or that stand
//! alone in it, have a row. What stands there and on which side was seen.
//! The metres are estimates from the photographs, measured against the door,
//! and none of these objects is a surveyed one.
//!
//! Bicycles and their rail are those of `street_kr`. The curved roofs of
//! `stations::forecourts` belong to the houses of the eastern lines and need
//! their site, so the roof here is one of its own. Fittings that look unlike
//! these on single squares are in `square_kr`.
use super::super::Frame;
use super::super::fittings_kr::Fitting;
use super::super::form::{Form, GLOSSY, MATTE, METAL};
use super::super::square_kr::{self, Stand};
use super::super::street_kr::{Street, mesh, mesh_of};
use super::super::street_more_kr::More;
use super::cycles::{self, Detail, model, rack};
use super::left_cycles::{self, Row};
use super::paving::{Aprons, LEAST};
use super::sites::WITH_STREETS;
use super::sites_fittings;
use super::sites_gyeongui;
use super::sites_l1::{DOORS, Door, bin, kiosk};
use super::sites_metro::{self, Extra, METRO};
use super::sites_metro_b::METRO_B;
use super::sites_metro_c::METRO_C;
use super::sites_metro_d::METRO_D;
use super::sites_metro_e::METRO_E;
use super::sites_metro_f::METRO_F;
use super::sites_metro_g::{self, METRO_G};
use super::sites_metro_h::{self, METRO_H};
use super::sites_left;
use super::sites_outer::{self, FRONTS, MOUTHS};
use super::sites_rest;
use super::sites_street;
use super::sites_suin;
use super::sites_turned;
use super::sites_under;
use super::sites_viaduct;
use super::sites_viaduct_b;
use super::*;
use crate::course::Course;
use crate::geom::{Geometry, Has, Matrix4, Vertex};
use crate::material::Mat;
use crate::model::Range;
use crate::scene::avenue_trees::{self, WOOD};
use crate::scene::building_clearance::inside_building;
use crate::scene::clipped_leaves::LEAVES;
use crate::scene::flora::{Shrub, pose};
use crate::scene::geometry::random;
use crate::scene::land::Land;
use crate::scene::props::trees_kr::Species;
use crate::scene::season::turf;
use crate::scene::seoul_facades::{FOLIAGE, SeoulBlock, tree};
use crate::scene::street_finish::{LED, road_light_material};
#[cfg(test)]
use crate::scene::subway_entrances::ground_levels;
use crate::scene::subway_entrances::{Entry, entrances as every_exit};
use std::sync::{Arc, LazyLock, RwLock};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Thing {
    /// This many bays of a roof over bicycles, side by side.
    Rack(u32),
    /// The same number under a dark flat roof.
    Shed(u32),
    /// The same with a pale board along the front of a green roof.
    Hood(u32),
    /// `Rack` with a dark band behind the cycles and discs on its posts.
    Banded(u32),
    /// A telephone box and the colour of its frame. The front of the dark one
    /// carries a board.
    Phone(u32),
    /// A closed blue booth with two doors.
    Cabin,
    /// A map and a board of pictures on three posts, without any lettering.
    Map,
    /// A map in one tall slab with a blue edge.
    Slab,
    /// A long pink wall with pictures before and a map behind.
    Gallery,
    /// A low block of concrete that keeps cars out.
    Stone,
    /// A wooden box with a small tree.
    Planter,
    /// A low wooden box with shrubs.
    Trough,
    /// A round bench with a back, about a tree.
    Ring,
    /// A wide bowl on a foot and its colour. The copper ones are not planted.
    Bowl(u32),
    /// A block of granite and its colour, turned by an eighth.
    Cube(u32),
    /// A steel post.
    Post,
    /// A street bin and the colour of its round top.
    Bin(u32),
    /// A closed kiosk of the city and the colour of its walls.
    Kiosk(u32),
    /// What stands around the exits of underground stations.
    Metro(Extra),
    /// Things of the pavement that several stations have.
    Other(More),
    /// A bench, a bin, a pavilion or a hydrant.
    Fitted(Fitting),
}
use Thing::*;

/// Width of one bay of the roof.
const BAY: f64 = 3.7;
impl Thing {
    /// Half the width and half the depth on the ground.
    fn half(self) -> [f64; 2] {
        match self {
            Rack(n) | Shed(n) | Hood(n) | Banded(n) => [f64::from(n) * BAY / 2., 1.],
            Phone(_) => [0.48, 0.48],
            Cabin => Stand::Cabin.half(),
            Map => [1.18, 0.12],
            Slab => Stand::Map.half(),
            Gallery => Stand::Wall.half(),
            Stone => [0.45, 0.22],
            Planter => [0.8, 0.8],
            Trough => Stand::Trough.half(),
            Ring => [1.12, 1.12],
            Bowl(_) => [0.58, 0.58],
            Cube(_) => [0.72, 0.72],
            Post => [0.12, 0.12],
            Bin(_) => [0.3, 0.25],
            Kiosk(_) => [1.25, 0.95],
            Metro(extra) => extra.half(),
            Other(more) => more.half(),
            Fitted(fitting) => fitting.half(),
        }
    }
}
/// Where the front of a thing looks.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Look {
    /// The way people leave the exit.
    Out,
    /// To the right of somebody who looks at the door.
    Right,
    /// Back to the door.
    Door,
    Left,
}
impl Look {
    fn turn(self) -> f64 {
        js::PI / 2. * [Look::Out, Look::Right, Look::Door, Look::Left].iter().position(|l| *l == self).unwrap() as f64
    }
}
/// A thing, the metres from the middle of the door to its middle, to the
/// right of somebody who looks at the door and out from it, and its front.
/// Beside the house the way out is negative.
/// A row that was measured by a wall, a kerb or a tree goes along when the table of the exits
/// moves or turns the door, and has to be measured again then. Those known to stand so are in
/// `rows_by_a_wall_or_a_kerb_stay_when_the_door_moves`.
pub(super) type Spot = (Thing, f64, f64, Look);
pub(super) struct Square {
    pub(super) station: &'static str,
    pub(super) exit: &'static str,
    pub(super) spots: &'static [Spot],
}
pub(super) const DARK: u32 = 0x45403c;
const CREAM: u32 = 0xd8c9ae;
const COPPER: u32 = 0x7c4a35;
static SQUARES: &[Square] = &[
    // A row on either side of the lane between the trees (#19726, #27028).
    Square { station: "이촌", exit: "4", spots: &[(Hood(5), -3.8, 15.3, Look::Right), (Hood(4), 4.7, 13.5, Look::Left)] },
    // Blue, behind the foot of the ramp (#46570).
    Square { station: "반월", exit: "1", spots: &[(Cabin, 7., 2.8, Look::Out)] },
    // Two rows back to back along the kerb (#34491) and four blocks across
    // the way in for cars (#19732).
    Square {
        station: "서빙고",
        exit: "1",
        spots: &[
            (Rack(2), 9.5, 12.5, Look::Left),
            (Rack(2), 11.6, 12.5, Look::Right),
            (Stone, 3., 18.5, Look::Out),
            (Stone, 5., 18.5, Look::Out),
            (Stone, 7., 18.5, Look::Out),
            (Stone, 9., 18.5, Look::Out),
        ],
    },
    // The roof along the street and the plane tree between it and the
    // station (#34348, #34349). The door looks along the street, away from both.
    Square { station: "석수", exit: "1", spots: &[(Banded(4), -12.3, -15.6, Look::Right), (Ring, -10., -9.9, Look::Out)] },
    // Two boxes before the beds along the noise wall, which is on the left of the door (#34221,
    // #45589). They stand some 5 m from that wall, short of the viaduct. The metres are estimates.
    Square { station: "부개", exit: "1", spots: &[(Planter, 2., 9., Look::Out), (Planter, 2., 12., Look::Out)] },
    // The map beside the right post of the porch (#19789) and the bowls in
    // front of the steel cube, along the kerb (#19790, #23697).
    Square {
        station: "부발",
        exit: "1",
        spots: &[
            (Slab, 7.5, 6.3, Look::Out),
            (Bowl(CREAM), 6.3, 19.3, Look::Out),
            // `plaza` has the next one, and a lane and a guide path beyond it.
            (Bowl(CREAM), 9.4, 19.7, Look::Out),
        ],
    },
    // Six bowls before the windows on the left, up to the doors (#19784).
    // The door of the map lies 12 m inside the outline of the house.
    Square {
        station: "이천",
        exit: "1",
        spots: &[
            (Bowl(CREAM), -24., 17.9, Look::Out),
            (Bowl(CREAM), -21., 17.5, Look::Out),
            (Bowl(CREAM), -18., 17.2, Look::Out),
            (Bowl(CREAM), -15., 16.8, Look::Out),
            (Bowl(CREAM), -12., 16.5, Look::Out),
            (Bowl(CREAM), -9., 16.1, Look::Out),
        ],
    },
    // Along the kerb, past the end of the glass roof (#19795, #19793).
    Square {
        station: "세종대왕릉",
        exit: "1",
        spots: &[(Bowl(COPPER), -7.4, 18.7, Look::Out), (Bowl(COPPER), -5.4, 18.7, Look::Out), (Bowl(COPPER), -3.4, 18.7, Look::Out)],
    },
    // Two pairs of wooden boxes before the wall on the right (#46487).
    Square {
        station: "곤지암",
        exit: "1",
        spots: &[
            (Trough, 11.1, 4.6, Look::Out),
            (Trough, 12.9, 4.6, Look::Out),
            (Trough, 20.2, 4.1, Look::Out),
            (Trough, 22., 4.1, Look::Out),
        ],
    },
    // Beside the steps, along the foot of the slope (#34424), inside the trees
    // of `plaza`.
    Square { station: "인천논현", exit: "2", spots: &[(Shed(4), 7.5, -14.4, Look::Left)] },
    // On the left, before the trees along the platform (#53699, #46321).
    Square { station: "오이도", exit: "2", spots: &[(Shed(3), -4.8, 17.3, Look::Right)] },
    // Left of the glass roof, at the crossing. The pictures look at the road
    // (#44505) and the map at the door (#44507).
    Square { station: "영종", exit: "1", spots: &[(Gallery, -7., 3., Look::Out)] },
];

/// The squares of all tables. The switch of the street stations takes away
/// those of the underground ones too.
fn squares() -> impl Iterator<Item = &'static Square> {
    SQUARES.iter().chain(METRO.iter().chain(METRO_B)
        .chain(METRO_C).chain(METRO_D).chain(METRO_E).chain(METRO_F).chain(METRO_G).chain(MOUTHS).chain(sites_suin::SQUARES).chain(sites_left::SQUARES).chain(sites_rest::SQUARES).chain(sites_street::SQUARES).chain(sites_viaduct_b::SQUARES).chain(sites_fittings::SQUARES.iter().filter(|_| sites_fittings::ON))
        .chain(METRO_H.iter().filter(|_| sites_metro_h::ON)).filter(|_| WITH_STREETS))
}

/// On the ground before an entrance: the place `right` and `out` of its door.
fn before(e: &Entry, right: f64, out: f64) -> [f64; 2] {
    let (s, c) = js::sin_cos(e.yaw);
    let v = -e.length / 2. - out;
    [e.x - c * right + s * v, e.z + s * right + c * v]
}
/// The same for a point `u` to the right and `v` to the front of a thing.
fn of_spot(e: &Entry, &(_, right, out, look): &Spot, u: f64, v: f64) -> [f64; 2] {
    let (s, c) = js::sin_cos(look.turn());
    before(e, right + u * c + v * s, out - u * s + v * c)
}
/// The middles of the parts of a thing, each on ground of its own.
fn parts(thing: Thing) -> impl Iterator<Item = f64> {
    let (n, bay) = match thing {
        Rack(n) | Shed(n) | Hood(n) | Banded(n) => (n, BAY),
        Metro(extra) => extra.row(),
        _ => (1, 0.),
    };
    (0..n).map(move |i| (f64::from(i) - f64::from(n - 1) / 2.) * bay)
}
/// The door of the map, as an exit without any steps.
fn at_door(d: &Door) -> Option<Entry> {
    let first = every_exit().find(|e| e.station == d.station)?;
    Some(Entry { x: d.at[0], z: d.at[1], yaw: d.yaw, length: 0., ..*first })
}
/// None when the streets of the lines on the surface are left bare.
fn doors() -> impl Iterator<Item = &'static Door> {
    DOORS.iter().chain(FRONTS).chain(sites_suin::DOORS).chain(sites_gyeongui::DOORS).chain(sites_left::DOORS).chain(sites_rest::DOORS).chain(sites_viaduct::DOORS).chain(sites_under::DOORS).chain(sites_metro_g::DOORS).chain(sites_fittings::DOORS.iter().filter(|_| sites_fittings::ON))
        .chain(sites_turned::DOORS.iter().filter(|_| sites_turned::ON)).filter(|_| WITH_STREETS)
}
/// Corners, edges and middle of the ground one part takes.
fn footprint(thing: Thing) -> impl Iterator<Item = [f64; 2]> {
    let [half, deep] = match thing {
        Rack(_) | Shed(_) | Hood(_) | Banded(_) => Rack(1).half(),
        Metro(extra) => extra.one().half(),
        _ => thing.half(),
    };
    [-1., -0.5, 0., 0.5, 1.].into_iter().flat_map(move |i| [-1., 0., 1.].map(|j| [i * half, j * deep]))
}

/// The ground of one row before its exit, part by part.
#[cfg(test)]
pub(super) fn ground_of(e: &Entry, spot: &Spot) -> Vec<[f64; 2]> {
    parts(spot.0).flat_map(|along| footprint(spot.0).map(move |[u, v]| [along + u, v])).map(|[u, v]| of_spot(e, spot, u, v)).collect()
}

/// The ground that every table gives to its things, station by station. Things
/// that the land takes away when they are drawn are among them.
#[cfg(test)]
pub(super) fn grounds() -> Vec<(&'static str, Vec<[f64; 2]>)> {
    let mut out = vec![];
    for s in squares() {
        let e = every_exit().find(|e| e.station == s.station && e.exit == s.exit).unwrap_or_else(|| panic!("{} {}", s.station, s.exit));
        out.extend(s.spots.iter().map(|spot| (s.station, ground_of(e, spot))));
    }
    for d in doors() {
        let e = at_door(d).unwrap_or_else(|| panic!("{}", d.station));
        out.extend(d.spots.iter().map(|spot| (d.station, ground_of(&e, spot))));
    }
    out.extend(taxi::grounds());
    out
}

/// The ground of one row: its middle, the way to its right and to its front,
/// and half its width and depth.
struct Room {
    at: [f64; 2],
    right: [f64; 2],
    front: [f64; 2],
    half: [f64; 2],
}
fn room(e: &Entry, spot: &Spot) -> Room {
    let at = of_spot(e, spot, 0., 0.);
    let way = |u: f64, v: f64| {
        let p = of_spot(e, spot, u, v);
        [p[0] - at[0], p[1] - at[1]]
    };
    Room { at, right: way(1., 0.), front: way(0., 1.), half: spot.0.half() }
}

/// `false` lets rain and snow lie under the roofs over the cycles as well.
const DRY: bool = true;
/// The ground under the roof of a row of cycles, as `Room`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LowRoof {
    pub at: [f64; 2],
    pub right: [f64; 2],
    pub front: [f64; 2],
    pub half: [f64; 2],
}
impl LowRoof {
    /// The longest run of bays that are drawn, if any is.
    fn over(e: &Entry, spot: &Spot, places: &[Seat]) -> Option<Self> {
        if !matches!(spot.0, Rack(_) | Shed(_) | Hood(_) | Banded(_)) {
            return None;
        }
        let Room { at, right, front, .. } = room(e, spot);
        let along = |s: &Seat| (s.at.x - at[0]) * right[0] + (s.at.z - at[1]) * right[1];
        let run = places.chunk_by(|a, b| along(b) - along(a) < 1.5 * BAY).max_by_key(|run| run.len())?;
        let middle = (along(&run[0]) + along(&run[run.len() - 1])) / 2.;
        let at = [at[0] + right[0] * middle, at[1] + right[1] * middle];
        // The panes end before the wheels do.
        Some(Self { at, right, front, half: [run.len() as f64 * BAY / 2., 0.8] })
    }
}
/// A row of the tables, by its station and its middle, and what is drawn of it.
struct Drawn {
    station: &'static str,
    row: [f64; 2],
    roof: LowRoof,
}
/// The roofs drawn along a course, noted as `stand` puts them there. A row that
/// the land takes away leaves no dry ground.
#[derive(Default)]
struct LowRoofs(RwLock<Vec<Drawn>>);
fn note_roof(c: &Course, e: &Entry, spot: &Spot, places: &[Seat]) {
    if room_for(spot.0) != cycles::BAY {
        return;
    }
    let row = of_spot(e, spot, 0., 0.);
    let slot = c.memo.get(LowRoofs::default);
    let mut all = slot.0.write().unwrap();
    all.retain(|d| d.row != row);
    if let Some(roof) = LowRoof::over(e, spot, places) {
        all.push(Drawn { station: e.station, row, roof });
        // In whatever order the tiles come.
        all.sort_by(|a, b| a.row[0].total_cmp(&b.row[0]).then(a.row[1].total_cmp(&b.row[1])));
    }
}
/// Those drawn at the station around a place. The shader has room for two. They
/// stay the same ones, so that nothing jumps as a train passes.
pub(crate) fn low_roofs(c: &Course, x: f64, z: f64) -> Vec<LowRoof> {
    // The city stands on the course of the map.
    let map = c.track.lane.as_ref().map_or(c, |lane| &lane.course);
    let slot = map.memo.get(LowRoofs::default);
    let all = slot.0.read().unwrap();
    let far = |d: &Drawn| js::hypot(&[d.roof.at[0] - x, d.roof.at[1] - z]);
    let near = all.iter().filter(|d| DRY && far(d) < 400.).min_by(|a, b| far(a).total_cmp(&far(b)));
    let Some(here) = near.map(|d| d.station) else { return vec![] };
    all.iter().filter(|d| d.station == here).take(2).map(|d| d.roof).collect()
}

static ROOMS: LazyLock<Vec<Room>> = LazyLock::new(|| {
    let exit = |s: &Square| every_exit().find(|e| e.station == s.station && e.exit == s.exit);
    let surveyed = squares().filter_map(|s| exit(s).map(|e| (s, e))).flat_map(|(s, e)| s.spots.iter().map(move |spot| room(e, spot)));
    let more = doors().filter_map(|d| Some((d, at_door(d)?))).flat_map(|(d, e)| d.spots.iter().map(move |spot| room(&e, spot)));
    surveyed.chain(more).collect()
});
/// Whether something of this radius would stand in or against a thing on a
/// square. For trees, lamps and refuse, which come after the squares.
pub(crate) fn taken(x: f64, z: f64, radius: f64) -> bool {
    #[cfg(test)]
    if super::super::BARE.get() {
        return false;
    }
    ROOMS.iter().any(|r| {
        let (dx, dz) = (x - r.at[0], z - r.at[1]);
        let reach = r.half[0] + r.half[1] + radius;
        js::abs(dx) < reach
            && js::abs(dz) < reach
            && js::abs(dx * r.right[0] + dz * r.right[1]) < r.half[0] + radius
            && js::abs(dx * r.front[0] + dz * r.front[1]) < r.half[1] + radius
    }) || taxi::at_stand(x, z, radius)
}

/// The steepest square a row of cycles follows.
const STEEP: f64 = 0.25;
/// The ground below a hedge is a step and no slope from here on.
const STEP: f64 = 0.05;
/// How deep a thing may be in the paving of an exit, so that it does not hang
/// over the lower side.
const DEEP: f64 = 0.3;
/// Where one part stands: the ground at its middle, and how that rises to its
/// right and to its front. Only cycles, carts, hedges and beds ask for the slope.
#[derive(Clone, Copy)]
struct Seat {
    at: Vector3,
    rise: [f64; 2],
}
impl Seat {
    fn of(e: &Entry, spot: &Spot, along: f64, level: impl Fn(f64, f64) -> f64) -> Self {
        let y = |u: f64, v: f64| {
            let [x, z] = of_spot(e, spot, along + u, v);
            level(x, z)
        };
        let [x, z] = of_spot(e, spot, along, 0.);
        let slope = |low: f64, high: f64, run: f64| js::max(-STEEP, js::min(STEEP, (high - low) / run));
        // Asked no further out than the part stands: the end of a pavement beside a
        // single cycle is no slope.
        let [w, d] = footprint(spot.0).fold([0.; 2], |[w, d], [u, v]| [js::max(w, js::abs(u)), js::max(d, js::abs(v))]);
        let rise = match spot.0 {
            _ if wheeled(spot.0) => [slope(y(-w, 0.), y(w, 0.), 2. * w), slope(y(0., -d), y(0., d), 2. * d)],
            _ if planted(spot.0) => {
                // They are level over a step, which is off the straight line in the middle.
                let middle = 2. * y(0., 0.);
                let even = |low: f64, high: f64, run: f64| if js::abs(low + high - middle) < STEP { slope(low, high, run) } else { 0. };
                [even(y(-w, 0.), y(w, 0.), 2. * w), even(y(0., -d), y(0., d), 2. * d)]
            }
            _ => [0.; 2],
        };
        let mut at = v3(x, y(0., 0.), z);
        if wheeled(spot.0) || planted(spot.0) {
            // Wheels show a gap. Where the ground bends below them they are half in it.
            let over: Vec<f64> = footprint(spot.0).map(|[u, v]| y(u, v) - (at.y + rise[0] * u + rise[1] * v)).collect();
            at.y += (js::min_of(over.iter().copied()) + js::max_of(over.iter().copied())) / 2.;
        } else if foot(spot.0) > 0. {
            // Level at the high side of a slope, where its foot shows on the low one.
            at.y = js::max_of(footprint(spot.0).map(|[u, v]| y(u, v)));
        }
        Self { at, rise }
    }
    /// The same on the paving of the exits, if any of it reaches under the part.
    fn paved(self, e: &Entry, spot: &Spot, along: f64, level: impl Fn(f64, f64) -> f64, aprons: &Aprons) -> Self {
        let top = |x: f64, z: f64| js::max(level(x, z), aprons.top(x, z).unwrap_or(f64::NEG_INFINITY));
        let foot = || footprint(spot.0).map(move |[u, v]| ([u, v], of_spot(e, spot, along + u, v)));
        if foot().all(|(_, [x, z])| top(x, z) - level(x, z) < LEAST) {
            return self;
        }
        let mut seat = Self::of(e, spot, along, top);
        let over = |([u, v], [x, z]): ([f64; 2], [f64; 2])| top(x, z) - (seat.at.y + seat.rise[0] * u + seat.rise[1] * v);
        let (low, high) = (js::min_of(foot().map(over)), js::max_of(foot().map(over)));
        // Rather a little in the paving than above it.
        seat.at.y += js::max(low, high - DEEP);
        seat
    }
    /// A thing `u` to the right and `v` to the front, upright but with its foot along the
    /// slope. `turned` looks to the back.
    fn pose(&self, yaw: f64, u: f64, v: f64, turned: bool) -> Matrix4 {
        let (s, c) = js::sin_cos(yaw);
        let ([right, front], way) = (self.rise, if turned { -1. } else { 1. });
        let mut m = *Matrix4::new().make_basis(
            v3(way * c, way * right, -way * s),
            v3(0., 1., 0.),
            v3(way * s, way * front, way * c),
        );
        m.set_position(self.at.x + c * u + s * v, self.at.y + right * u + front * v, self.at.z - s * u + c * v);
        m
    }
}

/// How far off a planter still shows. Its tree would hang in the air alone.
const FAR: f64 = 300.;

/// What stands on the square of this exit. Anything on a road, a track, water,
/// a tactile strip, under a roof or in the way of an entrance is left out.
pub(crate) fn square(b: &Batch, land: &dyn Land, e: &Entry) {
    #[cfg(test)]
    if super::super::BARE.get() {
        return;
    }
    // An exit may have a row in `sites_street` besides its own.
    for square in squares().filter(|s| s.station == e.station && s.exit == e.exit) {
        stand(b, land, e, square.spots);
    }
}
/// The same before the doors of `sites_l1`. The exits of those stations are
/// estimates and lie elsewhere, so their squares come with the first of them.
pub(crate) fn street_doors(b: &Batch, land: &dyn Land, e: &Entry) {
    #[cfg(test)]
    if super::super::BARE.get() {
        return;
    }
    for d in doors().filter(|d| d.station == e.station) {
        if every_exit().find(|o| o.station == e.station).is_some_and(|o| std::ptr::eq(o, e))
            && let Some(door) = at_door(d)
        {
            stand(b, land, &door, d.spots);
        }
    }
    taxi::stands(b, land, e);
}
/// The records of the stations at Jayang, Anyang and Sinchang, which reach over the
/// squares before them, and at Saemal, which stands on a viaduct with cycles below it
/// (#44748). The stations are drawn there instead.
fn drawn_station(x: f64, z: f64) -> bool {
    let records = [
        [7845., 3824., 168., 29., -1224.],
        [-4860., 18271., 112., 72., -2157.],
        [-2454., 88391., 115., 43., 2733.],
        [7581., -20295., 38., 17., -312.],
    ];
    records.into_iter().any(|[cx, cz, w, l, yaw]| inside_building(&SeoulBlock { x: cx, z: cz, w, l, yaw, ..SeoulBlock::default() }, x, z))
}
/// The parts of a thing that have room, and where they stand.
fn seats(b: &Batch, land: &dyn Land, aprons: &Aprons, e: &Entry, spot: &Spot) -> Vec<Seat> {
    let free = |along: f64| {
        // A tactile strip is narrow enough to lie between the middle and the end of a cycle.
        footprint(spot.0).flat_map(|[u, v]| [[u, v], [u, v / 2.]]).all(|[u, v]| {
            let [x, z] = of_spot(e, spot, along + u, v);
            land.rail_pier_clear(x, z, 0.05, false)
                && !land.water(x, z)
                && !land.on_track(x, z, 0.5, 0.5, 0.)
                && !at_entrance(x, z, 0.2)
                && !land.tactile(x, z, 0.1)
                && (land.roof_at(x, z) == f64::NEG_INFINITY || drawn_station(x, z))
        })
    };
    let level = |x: f64, z: f64| level(b, land, x, z);
    parts(spot.0).filter(|u| free(*u)).map(|u| Seat::of(e, spot, u, level).paved(e, spot, u, level, aprons)).collect()
}
/// The top of what the land and the stations lay on the ground.
fn level(b: &Batch, land: &dyn Land, x: f64, z: f64) -> f64 {
    let laid = [land.paving(x, z), land.covering(x, z)].into_iter().find(|y| y.is_finite());
    sites_outer::floor(&b.course, x, z, laid.unwrap_or_else(|| land.ground(x, z)))
}
/// The middles of the parts before a door that have room, on the map.
#[cfg(test)]
pub(super) fn feet(b: &Batch, land: &dyn Land, d: &Door) -> Vec<[f64; 2]> {
    let door = at_door(d).unwrap_or_else(|| panic!("{} has no exit", d.station));
    let aprons = Aprons::around(b, land, &door);
    d.spots.iter().flat_map(|spot| seats(b, land, &aprons, &door, spot)).map(|s| [s.at.x, s.at.z]).collect()
}
/// Every row of the stations asked for, with how many of its parts are drawn on
/// this land and how many the table has. Without its exit a square has nothing.
#[cfg(test)]
pub(super) fn kept(b: &Batch, land: &dyn Land, asked: impl Fn(&str) -> bool) -> Vec<(&'static str, String, [usize; 2])> {
    let mut out = vec![];
    let mut count = |station: &'static str, exit: &str, e: &Entry, spots: &[Spot], drawn: bool| {
        let aprons = Aprons::around(b, land, e);
        for spot in spots {
            let room = if drawn { seats(b, land, &aprons, e, spot).len() } else { 0 };
            out.push((station, format!("{exit} {spot:?}"), [room, parts(spot.0).count()]));
        }
    };
    for s in squares().filter(|s| asked(s.station)) {
        for e in every_exit().filter(|e| e.station == s.station && e.exit == s.exit) {
            count(s.station, s.exit, e, s.spots, ground_levels(land, e, false).is_some());
        }
    }
    for d in doors().filter(|d| asked(d.station)) {
        let door = at_door(d).unwrap_or_else(|| panic!("{} has no exit", d.station));
        count(d.station, "door", &door, d.spots, true);
    }
    out.extend(taxi::kept(land, asked).map(|(station, free)| (station, "taxi stand".to_string(), [usize::from(free), 1])));
    out
}
/// One part as it stands on this land.
#[cfg(test)]
pub(super) struct Stood {
    pub station: &'static str,
    /// The exit and the thing.
    pub row: String,
    /// Whether it stands on wheels, as cycles and carts do. All others have a foot that goes on for
    /// `FOOT` below the ground.
    pub loose: bool,
    /// How far it goes on below the ground, if it stays level.
    pub foot: f64,
    /// Whether the paving of an exit reaches under it.
    pub paved: bool,
    /// How far the ground lies above it, least and most. Below 0 it hangs.
    pub deep: [f64; 2],
}
/// Every part of the stations asked for that has room.
#[cfg(test)]
pub(super) fn stood(b: &Batch, land: &dyn Land, asked: impl Fn(&str) -> bool) -> Vec<Stood> {
    let mut out = vec![];
    let mut add = |station: &'static str, exit: &str, e: &Entry, spots: &[Spot]| {
        let aprons = Aprons::around(b, land, e);
        for spot in spots {
            let ([mx, mz], way) = (of_spot(e, spot, 0., 0.), of_spot(e, spot, 1., 0.));
            for seat in seats(b, land, &aprons, e, spot) {
                let along = (seat.at.x - mx) * (way[0] - mx) + (seat.at.z - mz) * (way[1] - mz);
                let (mut paved, mut deep) = (false, [f64::INFINITY, f64::NEG_INFINITY]);
                for [u, v] in footprint(spot.0) {
                    let [x, z] = of_spot(e, spot, along + u, v);
                    let ground = level(b, land, x, z);
                    let top = js::max(ground, aprons.top(x, z).unwrap_or(f64::NEG_INFINITY));
                    paved |= top - ground >= LEAST;
                    let over = top - (seat.at.y + seat.rise[0] * u + seat.rise[1] * v);
                    deep = [js::min(deep[0], over), js::max(deep[1], over)];
                }
                let loose = wheeled(spot.0);
                out.push(Stood { station, row: format!("{exit} {:?}", spot.0), loose, foot: foot(spot.0), paved, deep });
            }
        }
    };
    for s in squares().filter(|s| asked(s.station)) {
        for e in every_exit().filter(|e| e.station == s.station && e.exit == s.exit) {
            if ground_levels(land, e, false).is_some() {
                add(s.station, s.exit, e, s.spots);
            }
        }
    }
    for d in doors().filter(|d| asked(d.station)) {
        add(d.station, "door", &at_door(d).unwrap(), d.spots);
    }
    out
}
/// The triangles that a station shows from `near` metres on: from close by those
/// of the things that somebody can stand within 25 m of at once, from further
/// away those of all.
#[cfg(test)]
pub(super) fn seen_at_once(draws: &[crate::model::Draw], near: f64) -> usize {
    let band: Vec<_> = draws
        .iter()
        .filter_map(|d| {
            let at = d.range.filter(|r| r.near == near)?.center;
            let crate::model::Shape::Standard(g) = &d.shape else { panic!("a mesh of its own") };
            Some((at, g.triangles() * d.instances.len()))
        })
        .collect();
    let around = |at: Vector3| -> usize {
        let close = |p: Vector3| near > 0. || js::hypot(&[p.x - at.x, p.z - at.z]) < 50.;
        band.iter().filter(|(p, _)| close(*p)).map(|(_, n)| n).sum()
    };
    band.iter().map(|(p, _)| around(*p)).max().unwrap_or(0)
}
/// How far a thing that stays level goes on below the ground. Nothing for those that
/// follow it, for wheels, for thin posts and for the box for letters.
fn foot(thing: Thing) -> f64 {
    match thing {
        Post | Metro(Extra::Bollard) | Other(More::Letters) => 0.,
        _ if wheeled(thing) || planted(thing) => 0.,
        Gallery => square_kr::WALL_FOOT,
        _ => FOOT,
    }
}
/// Hedges and beds, which follow the ground.
fn planted(thing: Thing) -> bool {
    matches!(thing, Metro(Extra::Hedge(_) | Extra::Bed(_) | Extra::Bank(_)))
}
/// Cycles and carts, whose wheels stand on the slope.
fn wheeled(thing: Thing) -> bool {
    room_for(thing) > 0 || thing == Metro(Extra::Cart)
}
/// How many cycles one part has room for.
fn room_for(thing: Thing) -> usize {
    match thing {
        Rack(_) | Shed(_) | Hood(_) | Banded(_) => cycles::BAY,
        Metro(Extra::Cycles(_)) => 1,
        _ => 0,
    }
}
fn stand(b: &Batch, land: &dyn Land, e: &Entry, spots: &[Spot]) {
    let aprons = Aprons::around(b, land, e);
    let rows: Vec<Vec<Seat>> = spots.iter().map(|spot| seats(b, land, &aprons, e, spot)).collect();
    for (spot, places) in spots.iter().zip(&rows) {
        note_roof(&b.course, e, spot, places);
    }
    let door = before(e, 0., 2.);
    let off = |p: &Seat| js::hypot(&[p.at.x - door[0], p.at.z - door[1]]);
    let parts = spots.iter().zip(&rows).flat_map(|(spot, row)| {
        let n = room_for(spot.0);
        row.iter().map(move |p| (off(p), n))
    });
    let plan = cycles::Plan::new(parts.collect());
    for (spot, places) in spots.iter().zip(&rows) {
        let thing = spot.0;
        let yaw = e.yaw + js::PI + spot.3.turn();
        let Some(&Seat { at: middle, .. }) = places.get(places.len() / 2) else { continue };
        if thing == Planter {
            for (lod, near, far) in [(Lod::Near, 0., 25.), (Lod::Mid, 25., FAR)] {
                let part = Batch::new(&b.course, &b.kit, "Station planter");
                for p in places {
                    draw(&part, p, yaw, seed(p.at), (lod, [Detail::Plain; 2]), thing, Row::default());
                    grown(&part, p.at, yaw, thing);
                }
                let mut model = part.finish();
                super::verge::limit(&mut model, Range { center: middle, near, far, hysteresis: 0. });
                b.append(model);
            }
            continue;
        }
        for p in places {
            grown(b, p.at, yaw, thing);
        }
        let front = if let Metro(extra) = thing { extra.shines() } else { None };
        let pools: Vec<_> = places.iter().filter_map(|p| pool(b, land, &aprons, p, yaw, front?)).collect();
        let row = if let Metro(Extra::Cycles(n)) = thing { Row::of(e.station, n) } else { Row::default() };
        add_detail(b, middle, "Station square", |b, lod: Lod| {
            for (shape, m) in &pools {
                b.add(shape, road_light_material(&b.kit), m, 0xffffff);
            }
            for p in places {
                // Only the first bay has its roof and its rack in full.
                let own = if room_for(thing) == cycles::BAY && !plan.close(off(p)) { Lod::Mid } else { lod };
                draw(b, p, yaw, seed(p.at), (own, [plan.rack(off(p), lod), plan.detail(off(p), lod)]), thing, row);
            }
        });
    }
}
/// The tree of a thing, which is seen from further away than the thing.
fn grown(b: &Batch, p: Vector3, yaw: f64, thing: Thing) {
    if thing == Ring {
        old_tree(b, p, yaw);
    }
    let (height, width, up) = match thing {
        Planter => (2.6, 1.5, 1.3),
        // 갈라진 굵은 가지의 끝에 `old_tree`가 수관을 얹는다.
        Ring if !b.kit.has(WOOD) => (8., 5., 0.),
        _ => return,
    };
    if b.kit.has(FOLIAGE) {
        tree(b, p.x, p.y + up, p.z, height, &random(p.x * 211. + p.z * 1319.), width, false);
    }
}

/// The other details are those of the racks and of the cycles, see `cycles`.
fn draw(b: &Batch, seat: &Seat, yaw: f64, seed: u32, (lod, [racks, cycles]): (Lod, [Detail; 2]), thing: Thing, row: Row) {
    let p = seat.at;
    let f = Frame::new(b, p, yaw);
    match thing {
        Rack(_) | Shed(_) | Hood(_) | Banded(_) => {
            let over = match thing {
                Shed(_) => square_kr::mesh(Stand::Roof, lod),
                Hood(_) => square_kr::mesh(Stand::Hood, lod),
                _ => mesh_of("bicycle roof", lod, roof),
            };
            over.put(b, p, yaw);
            if let Banded(_) = thing {
                // All of it is below the roof.
                square_kr::mesh(Stand::Band, lod).sheltered(b, p, yaw, 0xffffff);
            }
            // The rack and the cycles are under it. The roof is level, they lie on the slope.
            rack(racks).sheltered_at(b, &seat.pose(yaw, 0., -0.45, false), 0xffffff);
            // One place in five is free. The tints make the cycles of the
            // city into those of other people.
            for i in 0..5 {
                if chance(seed, 30 + i, 0.8) {
                    let tint = left_cycles::own(seed, 73 + i);
                    // The rail holds the wheel, the rest stands as it was left.
                    let pose = askew(&seat.pose(yaw, (f64::from(i) - 2.) * 0.75, 0.08, true), 0., sway(seed, 50 + i, 0.05));
                    model(cycles).sheltered_at(b, &pose, tint);
                }
            }
        }
        Phone(frame) => {
            mesh_of(&format!("telephone box {frame:x}"), lod, |f, near| phone(f, near, frame)).put(b, p, yaw);
            mesh_of("telephone", lod, telephone).sheltered(b, p, yaw, 0xffffff);
            for (x, z, w, d) in [(0., -0.42, 0.72, 0.012), (-0.42, 0., 0.012, 0.72), (0.42, 0., 0.012, 0.72)] {
                let q = f.at(x, 1.28, z);
                b.block(Mat::GLASS, q.x, q.y, q.z, w, 1.44, d, 0xb8d1cf, yaw);
            }
        }
        Cabin => {
            square_kr::mesh(Stand::Cabin, lod).lit(b, p, yaw, SCREEN);
            square_kr::inside(lod).sheltered(b, p, yaw, 0xffffff);
            for (x, y, z, w, h, d) in
                [(0., 1.1, 0.6, 1.6, 1.8, 0.012), (-0.87, 1.475, 0., 0.012, 0.67, 1.1), (0.87, 1.475, 0., 0.012, 0.67, 1.1)]
            {
                let q = f.at(x, y, z);
                b.block(Mat::GLASS, q.x, q.y, q.z, w, h, d, 0x9fb4b8, yaw);
            }
        }
        Map => mesh_of("town map", lod, map).put(b, p, yaw),
        Slab => square_kr::mesh(Stand::Map, lod).put(b, p, yaw),
        Gallery => square_kr::mesh(Stand::Wall, lod).put(b, p, yaw),
        Stone => mesh_of("concrete block", lod, stone).put(b, p, yaw),
        Planter => {
            mesh_of("wooden planter", lod, planter).put(b, p, yaw);
            // Its grass is straw in winter.
            b.block(turf(b, Mat::BASE), p.x, p.y + 0.79, p.z, 1.26, 0.04, 1.26, 0x55713a, yaw);
        }
        // The same box from both sides, but not the same shrubs.
        Trough => {
            let turn = yaw + sites_metro::half_turn(seed);
            square_kr::mesh(Stand::Trough, lod).scaled(b, p, turn, v3(1., 1., 1.), left_cycles::shade(seed));
            for (k, [x, wide, high]) in [[-0.44, 0.66, 0.44], [0.04, 0.72, 0.57], [0.46, 0.62, 0.4]].into_iter().enumerate() {
                let place = [x, 0.66, 0.];
                Shrub::Azalea.over(b, &pose(p, turn, [1.; 3]), place, f64::from(seed % 7) + k as f64, [wide, high, 0.7], 0.95, lod != Lod::Near);
            }
        }
        Ring => mesh_of("round bench", lod, ring).put(b, p, yaw),
        Bowl(shell) => {
            mesh_of(&format!("flower bowl {shell:x}"), lod, |f, near| bowl(f, near, shell)).put(b, p, yaw);
            if shell != COPPER {
                // They come and go with the leaves of the street trees, and
                // no two bowls turn the same side of the bed to the front.
                let turn = yaw + f64::from(seed % 16) * js::PI / 8.;
                mesh_of("flower bed", lod, flowers).clad(b, p, turn, if b.kit.has(LEAVES) { LEAVES } else { MATTE });
            }
        }
        Cube(tint) => mesh_of(&format!("granite cube {tint:x}"), lod, |f, near| cube(f, near, tint)).put(b, p, yaw),
        Post => mesh(Street::BollardSteel, lod).put(b, p, yaw),
        Bin(dome) => mesh_of(&format!("street bin {dome:x}"), lod, |f, near| bin(f, near, dome)).put(b, p, yaw),
        Kiosk(wall) => mesh_of(&format!("street kiosk {wall:x}"), lod, |f, near| kiosk(f, near, wall)).put(b, p, yaw),
        Metro(Extra::Cycles(n)) => sites_metro::cycle(b, &seat.pose(yaw, 0., 0., true), seed, cycles, n, row),
        Metro(extra) if wheeled(thing) => extra.roll(b, &seat.pose(yaw, 0., 0., false), seed, lod),
        Metro(extra) if planted(thing) => extra.lie(b, |turned| seat.pose(yaw, 0., 0., turned), seed, lod),
        Metro(extra) => extra.draw(b, p, yaw, seed, lod),
        Other(more) => more.draw(b, p, yaw, seed, lod),
        Fitted(fitting) => fitting.draw(b, p, yaw, lod),
    }
}

/// The screens of the machines in a booth. They burn with the street lamps, a
/// little over white at night (#53958, #42969).
const SCREEN: u32 = 0x9fb0b8;
/// The light of a low lamp on the ground after dark, 5 m across, est. (#2564,
/// #2562). It is that of the street lamps, which `street_lighting` puts out by
/// day. It lies on the paving of the exits and leaves out their stairs.
fn pool(b: &Batch, land: &dyn Land, aprons: &Aprons, seat: &Seat, yaw: f64, front: f64) -> Option<(Arc<Geometry>, Matrix4)> {
    const WIDE: f64 = 5.;
    // A cell at the edge of an exit ends below its side wall, which reaches 0.24 m in.
    const CELL: f64 = 0.23;
    const OVER: f64 = 0.06;
    if !b.kit.has(LED) {
        return None;
    }
    let top = |x: f64, z: f64| js::max(level(b, land, x, z), aprons.top(x, z).unwrap_or(f64::NEG_INFINITY));
    let (s, c) = js::sin_cos(yaw);
    let (mx, mz) = (seat.at.x + s * front, seat.at.z + c * front);
    let y = top(mx, mz);
    let n = (WIDE / CELL).ceil() as usize + 1;
    let at = |i: usize| (i as f64 - n as f64 / 2.) * CELL;
    // Whether each corner is in an exit.
    let mut inside = vec![];
    let mut g = Geometry { has: Has { normal: true, uv: true, ..Has::default() }, ..Geometry::default() };
    for (u, v) in (0..=n).flat_map(|j| (0..=n).map(move |i| (i, j))).map(|(i, j)| (at(i), at(j))) {
        let (dx, dz) = (c * u + s * v, c * v - s * u);
        // Not up a wall nor down a bank.
        let most = 0.1 + STEEP * js::hypot(&[u, v]);
        let rise = js::max(-most, js::min(most, top(mx + dx, mz + dz) - y));
        g.vertices.push(Vertex::at([dx, rise, dz], [0.5 + u / WIDE, 0.5 - v / WIDE]).with_normal([0., 1., 0.]));
        inside.push(aprons.inside(mx + dx, mz + dz));
    }
    for (i, j) in (0..n).flat_map(|j| (0..n).map(move |i| (i, j))) {
        let near = |k: usize| js::min(js::abs(at(k)), js::abs(at(k + 1)));
        let corners = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)].map(|(i, j)| j * (n + 1) + i);
        if js::hypot(&[near(i), near(j)]) < WIDE / 2. && !corners.iter().all(|k| inside[*k]) {
            g.indices.extend([0, 1, 2, 0, 2, 3].map(|k: usize| corners[k] as u32));
        }
    }
    let m = *Matrix4::new().make_translation(mx, y + OVER, mz);
    (!g.indices.is_empty()).then(|| (Arc::new(g.bound()), m))
}

/// How far the feet go on below the ground, for squares that slope.
pub(super) const FOOT: f64 = 0.3;

/// One bay: two bent tubes behind the wheels and green panes over them.
/// 2.3 m high, est.
fn roof(f: &mut Form, near: bool) {
    let steel = 0xb9bfc1;
    let n = if near { 8 } else { 3 };
    // From the head of the post over the row: out and up.
    let arc: Vec<[f64; 2]> = (0..=n)
        .map(|i| {
            let t = js::PI * (0.02 + 0.66 * f64::from(i) / f64::from(n));
            [0.15 - 1.05 * js::cos(t), 1.4 + 0.86 * js::sin(t)]
        })
        .collect();
    for x in [-1.7, 1.7] {
        let path: Vec<[f64; 3]> = std::iter::once([x, -FOOT, arc[0][0]]).chain(arc.iter().map(|[z, y]| [x, *y, *z])).collect();
        f.tube(METAL, steel, &path, [0.032; 2], if near { 10 } else { 4 });
    }
    f.rod(METAL, steel, [-1.7, 0.5, arc[0][0]], [1.7, 0.5, arc[0][0]], 0.018, if near { 8 } else { 3 });
    let half = BAY / 2. - 0.01;
    for pair in arc.windows(2) {
        let [[z, y], [w, h]] = [pair[0], pair[1]];
        let corners = |up: f64| [[-half, y + up, z], [half, y + up, z], [half, h + up, w], [-half, h + up, w]];
        let [a, b, c, d] = corners(0.05);
        f.quad(GLOSSY, 0x3f9a7c, [d, c, b, a]);
        let [a, b, c, d] = corners(0.042);
        f.quad(GLOSSY, 0x357f68, [a, b, c, d]);
    }
}
/// 0.9 m square and 2.3 m high, est. The front is open but for the dark one. The panes are drawn
/// by the caller, since these finishes are opaque.
fn phone(f: &mut Form, near: bool, frame: u32) {
    let edge = if near { 0.01 } else { 0. };
    f.block(MATTE, 0x8f8d88, [0., 0.05 - FOOT / 2., 0.], [0.94, 0.1 + FOOT, 0.94], 0.);
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        f.block(GLOSSY, frame, [x * 0.42, 1.08, z * 0.42], [0.08, 1.98, 0.08], edge);
    }
    f.block(GLOSSY, frame, [0., 2.17, 0.], [0.94, 0.22, 0.94], edge);
    f.block(GLOSSY, frame, [0., 0.33, -0.42], [0.76, 0.42, 0.04], 0.);
    for x in [-0.42, 0.42] {
        f.block(GLOSSY, frame, [x, 0.33, 0.], [0.04, 0.42, 0.76], 0.);
    }
    if frame == DARK {
        // The board of the box at Hannam, left blank (#27031).
        f.block(GLOSSY, 0x17191c, [0., 1.36, 0.43], [0.74, 1.36, 0.03], 0.);
        f.block(GLOSSY, frame, [0., 0.33, 0.42], [0.76, 0.42, 0.04], 0.);
    }
}
/// What the box keeps dry: its floor and the set on a shelf, with the handset on
/// the left.
fn telephone(f: &mut Form, near: bool) {
    let edge = if near { 0.01 } else { 0. };
    f.block(MATTE, 0x8f8d88, [0., 0.104, 0.], [0.8, 0.016, 0.8], 0.);
    f.block(METAL, 0x9da2a4, [0., 0.95, -0.3], [0.6, 0.03, 0.2], 0.);
    f.block(GLOSSY, 0xaeb3b5, [0.06, 1.24, -0.31], [0.32, 0.52, 0.17], edge);
    f.block(MATTE, 0x26282a, [-0.16, 1.27, -0.27], [0.06, 0.24, 0.07], edge);
    if near {
        f.block(MATTE, 0x3b4a45, [0.08, 1.41, -0.222], [0.18, 0.06, 0.006], 0.);
        for i in 0..12 {
            let (x, y) = (f64::from(i % 3) * 0.045, f64::from(i / 3) * 0.045);
            f.block(METAL, 0xdfe2e2, [0.035 + x, 1.18 + y, -0.222], [0.032, 0.032, 0.008], 0.002);
        }
    }
}
/// 2.3 m wide and 2.4 m high, est. (#23656). Fields and lines stand for the
/// map on the left and the pictures on the right.
fn map(f: &mut Form, near: bool) {
    let (post, board) = (0x3d2d28, 0x34383b);
    for x in [-1.1, 0., 1.1] {
        f.block(MATTE, post, [x, 1.2 - FOOT / 2., 0.], [0.09, 2.4 + FOOT, 0.12], if near { 0.012 } else { 0. });
    }
    for x in [-0.55, 0.55] {
        f.block(MATTE, board, [x, 1.55, 0.], [1.01, 1.5, 0.05], 0.);
    }
    f.block(GLOSSY, 0xdfe8ea, [-0.55, 1.64, 0.029], [0.93, 1.14, 0.008], 0.);
    // Five rows of two pictures.
    for i in 0..if near { 10 } else { 0 } {
        let tint = [0x7fa3bd, 0x8a9a5c, 0xb58a5a, 0x5f86a0, 0x9c6a52, 0x6f8f62][i as usize * 5 % 6];
        let (x, y) = (0.33 + 0.44 * f64::from(i % 2), 2.12 - 0.27 * f64::from(i / 2));
        f.block(GLOSSY, tint, [x, y, 0.029], [0.38, 0.2, 0.008], 0.);
    }
    if near {
        let fields = [
            (-0.66, 1.84, 0.44, 0.5, 0xb9cfa4),
            (-0.38, 1.48, 0.42, 0.46, 0xc5d6b0),
            (-0.72, 1.34, 0.4, 0.3, 0xe6d9b8),
            (-0.55, 1.62, 0.86, 0.03, 0x86b4d0),
            (-0.5, 1.64, 0.026, 1.04, 0xe9b45a),
            (-0.62, 1.55, 0.05, 0.05, 0xc23b33),
        ];
        for (i, (x, y, w, h, tint)) in fields.into_iter().enumerate() {
            // Later fields lie over earlier ones.
            let front = 0.038 + 0.0025 * i as f64;
            f.block(GLOSSY, tint, [x, y, (0.032 + front) / 2.], [w, h, front - 0.032], 0.);
        }
    } else {
        f.block(GLOSSY, 0x7f8f84, [0.55, 1.58, 0.029], [0.82, 1.28, 0.008], 0.);
    }
}
fn stone(f: &mut Form, near: bool) {
    f.block(MATTE, 0xa39d92, [0., 0.225 - FOOT / 2., 0.], [0.88, 0.45 + FOOT, 0.42], if near { 0.025 } else { 0. });
}
/// 1 m square and 0.62 m high with a groove below the top, est. (#37572).
fn cube(f: &mut Form, near: bool, tint: u32) {
    let edge = if near { 0.012 } else { 0. };
    f.at([0.; 3], js::PI / 4., |f| {
        f.block(MATTE, tint, [0., 0.2 - FOOT / 2., 0.], [1., 0.4 + FOOT, 1.], edge);
        f.block(MATTE, 0x3c3b39, [0., 0.415, 0.], [0.95, 0.03, 0.95], 0.);
        f.block(MATTE, tint, [0., 0.525, 0.], [1., 0.19, 1.], edge);
    });
}
/// 1.5 m square and 0.85 m high, est.
fn planter(f: &mut Form, near: bool) {
    let (wood, dark) = (0x5f382c, 0x4b2b22);
    f.block(MATTE, dark, [0., 0.4 - FOOT / 2., 0.], [1.36, 0.76 + FOOT, 1.36], 0.);
    if near {
        for i in 0..5 {
            let y = 0.12 + f64::from(i) * 0.145;
            f.block(MATTE, wood, [0., y, 0.], [1.42, 0.13, 1.42], 0.008);
        }
    }
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        f.block(MATTE, wood, [x * 0.69, 0.42, z * 0.69], [0.1, 0.8, 0.1], 0.);
    }
    for s in [-1., 1.] {
        f.block(MATTE, wood, [0., 0.82, s * 0.69], [1.5, 0.06, 0.12], 0.);
        f.block(MATTE, wood, [s * 0.69, 0.82, 0.], [0.12, 0.06, 1.26], 0.);
    }
    f.rod(MATTE, 0x6d5a48, [0., 0.8, 0.], [0., 2.1, 0.], 0.035, if near { 8 } else { 4 });
}
/// 2.1 m across, est. The seat is one ring of boards and the back leans in to the tree
/// (#34349). The tint is that of the photograph, a little lighter.
fn ring(f: &mut Form, near: bool) {
    let wood = 0x8a6867;
    let (n, gap) = if near { (24, 0.012) } else { (16, 0.) };
    // Radius and height, seen from the end of a board.
    let seat = [[1.06, 0.42], [0.62, 0.42], [0.62, 0.465], [1.06, 0.465]];
    let back = [[0.72, 0.44], [0.68, 0.44], [0.535, 0.8], [0.575, 0.8]];
    for i in 0..n {
        let at = |i: f64| js::sin_cos(i / f64::from(n) * 2. * js::PI);
        for board in [seat, back] {
            let end = |(s, c): (f64, f64)| board.map(|[r, y]| [r * s, y, r * c]).to_vec();
            f.loft(MATTE, wood, &[end(at(f64::from(i) + gap)), end(at(f64::from(i) + 1. - gap))], [true; 2]);
        }
    }
    for i in 0..8 {
        f.at([0.; 3], f64::from(i) / 4. * js::PI, |f| {
            f.block(METAL, 0x8b9093, [0., 0.21 - FOOT / 2., 0.93], [0.05, 0.42 + FOOT, 0.05], 0.);
        });
    }
    if near {
        let hoop: Vec<[f64; 3]> = (0..=24).map(|i| js::sin_cos(f64::from(i % 24) / 12. * js::PI)).map(|(s, c)| [0.99 * s, 0.4, 0.99 * c]).collect();
        f.pipe(METAL, 0x5c6062, &hoop, [0.025; 2], 6);
    }
}

/// 석수역 앞 벤치 가운데의 늙은 나무. 껍질이 있는 굵은 줄기가 위로 가며 조금 가늘어졌다가 2 m 위에서 두 가지로
/// 갈라진다(#34349). 치수는 벤치의 너비를 2.1 m로 보고 사진에서 잰 어림이고, 사진 밖인 3 m 위는 추정이다. 한 줄은
/// 높이, 가운데의 옆과 앞, 옆과 앞의 반너비다. 옆의 -쪽에 자전거 지붕이 있다.
const STEM: [[f64; 5]; 8] = [
    [-FOOT, 0., 0., 0.57, 0.56],
    [0., 0., 0., 0.55, 0.54],
    [0.35, 0., 0., 0.49, 0.49],
    [0.85, 0., 0., 0.47, 0.47],
    [1.3, 0.03, 0., 0.47, 0.46],
    [1.7, 0.12, 0., 0.56, 0.45],
    [2., 0.2, 0., 0.6, 0.41],
    [2.2, 0.25, 0., 0.42, 0.28],
];
const LIMBS: [[[f64; 5]; 8]; 2] = [
    [
        [1.2, 0.02, 0., 0.36, 0.36],
        [1.75, -0.1, 0.02, 0.42, 0.4],
        [2.3, -0.24, 0.04, 0.43, 0.41],
        [2.9, -0.32, 0.07, 0.39, 0.38],
        [3.35, -0.4, 0.1, 0.31, 0.31],
        [3.7, -0.47, 0.12, 0.23, 0.23],
        [4.05, -0.54, 0.14, 0.155, 0.155],
        [4.3, -0.58, 0.15, 0.115, 0.115],
    ],
    [
        [1.2, 0.08, 0., 0.32, 0.34],
        [1.75, 0.42, -0.02, 0.36, 0.36],
        [2.3, 0.8, -0.05, 0.36, 0.36],
        [2.9, 1.02, -0.08, 0.33, 0.33],
        [3.35, 1.09, -0.1, 0.27, 0.27],
        [3.7, 1.14, -0.12, 0.2, 0.2],
        [4.05, 1.19, -0.14, 0.145, 0.145],
        [4.3, 1.22, -0.15, 0.115, 0.115],
    ],
];
/// 가지 끝에 얹는 수관의 너비와 높이. 모형의 줄기는 반지름이 너비의 0.03배라 가지의 끝과 이어진다.
const CROWN: [f64; 2] = [3.4, 3.7];
fn old_trunk(f: &mut Form, near: bool) {
    let sides = if near { 18 } else { 9 };
    let limbs = LIMBS.iter().map(|limb| &limb[..]);
    for (part, rings) in std::iter::once(&STEM[..]).chain(limbs).enumerate() {
        let rings: Vec<Vec<[f64; 3]>> = rings
            .iter()
            .map(|&[y, x, z, wide, deep]| {
                (0..sides)
                    .map(|i| {
                        let turn = f64::from(i) / f64::from(sides) * 2. * js::PI;
                        // 늙은 줄기의 골과 혹.
                        let knots = 1. + 0.05 * js::sin(3. * turn + 1.7 * y + part as f64) + 0.03 * js::sin(5. * turn - 2.9 * y);
                        let (s, c) = js::sin_cos(turn);
                        [x + s * wide * knots, y, z + c * deep * knots]
                    })
                    .collect()
            })
            .collect();
        f.loft(MATTE, 0x94897c, &rings, [false, true]);
    }
}
/// 줄기는 수관이 보이는 데까지 보인다. 껍질의 결은 가로수의 목질 재질이 낸다.
fn old_tree(b: &Batch, p: Vector3, yaw: f64) {
    let bark = if b.kit.has(WOOD) { WOOD } else { MATTE };
    for (lod, range) in [(Lod::Near, [0., 45.]), (Lod::Mid, [45., 1e6])] {
        super::verge::ranged(b, p, "Old tree", range, |b| mesh_of("old forked trunk", lod, old_trunk).clad(b, p, yaw, bark));
    }
    if bark == WOOD {
        let (f, chance) = (Frame::new(b, p, yaw), random(p.x * 211. + p.z * 1319.));
        for [.., [y, x, z, ..]] in LIMBS {
            avenue_trees::graft(b, Species::Plane, f.at(x, y, z), CROWN, [chance.next(), chance.next()]);
        }
    }
}
/// 1.1 m across and 0.72 m high without the flowers, est.
fn bowl(f: &mut Form, near: bool, shell: u32) {
    let sides = if near { 20 } else { 10 };
    let foot = if shell == COPPER { COPPER } else { 0x2b2927 };
    f.turned(MATTE, foot, [0.; 3], &[(0.33, -FOOT), (0.33, 0.03), (0.18, 0.14), (0.2, 0.26)], sides);
    let side = [(0.18, 0.24), (0.38, 0.34), (0.5, 0.5), (0.55, 0.68), (0.55, 0.72), (0.49, 0.72), (0.49, 0.64)];
    f.turned(MATTE, shell, [0.; 3], &side, sides);
    // Bare earth, which is all that is left in winter.
    f.turned(MATTE, 0x4d4034, [0.; 3], &[(0.485, 0.62), (0.485, 0.66)], sides);
}
/// The plants of a bowl. Their red is stronger than their blue throughout, by
/// which the shader of the leaves tells what falls.
fn flowers(f: &mut Form, near: bool) {
    let sides = if near { 20 } else { 10 };
    f.turned(MATTE, 0x587a3b, [0.; 3], &[(0.46, 0.64), (0.42, 0.76), (0.24, 0.86), (0., 0.89)], sides);
    if near {
        for i in 0..26 {
            // A spiral spreads them evenly over the leaves.
            let r = 0.43 * js::sqrt((f64::from(i) + 0.5) / 26.);
            let (s, c) = js::sin_cos(f64::from(i) * 2.4);
            let tint = [0xc8323c, 0xe6bf3a, 0xd9688f, 0xe8e2d4][i as usize % 4];
            f.block(MATTE, tint, [r * s, 0.91 - 0.55 * r * r, r * c], [0.07, 0.08, 0.07], 0.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::sites_l1::{ASH, SLATE};
    use super::*;
    use crate::scene::land::Surface;
    use crate::scene::storefronts::testing::batch;

    /// Level ground, all of it free or all of it road.
    struct Plain(bool);
    impl Surface for Plain {
        fn ground(&self, _: f64, _: f64) -> f64 {
            5.
        }
    }
    impl Land for Plain {
        fn water(&self, _: f64, _: f64) -> bool {
            false
        }
        fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
            false
        }
        fn rail_pier_clear(&self, _: f64, _: f64, _: f64, _: bool) -> bool {
            self.0
        }
    }
    fn entry(s: &Square) -> &'static Entry {
        let mut found = entrances().filter(|e| e.station == s.station && e.exit == s.exit);
        let e = found.next().unwrap_or_else(|| panic!("{} {}", s.station, s.exit));
        assert!(found.next().is_none(), "{} {} twice", s.station, s.exit);
        e
    }

    /// The boxes of Bugae stand by the noise wall and the roof and the bench of Seoksu by the
    /// street, not by the door. The table of the exits moved the one door by 9 m, which put the
    /// boxes on the outermost track, and turned the other by 90 degrees. The shed of Incheon
    /// Nonhyeon stands along the foot of the slope, and its door went 5.4 m out with the stairs.
    #[test]
    fn rows_by_a_wall_or_a_kerb_stay_when_the_door_moves() {
        const KEPT: [(&str, &str, &[[f64; 2]]); 3] = [
            ("부개", "1", &[[-21040., 8621.2], [-21043., 8620.9]]),
            ("석수", "1", &[[-6643.4, 14621.6], [-6646.6, 14616.3]]),
            ("인천논현", "2", &[[-22576.7, 18375.8]]),
        ];
        for (station, exit, places) in KEPT {
            let s = SQUARES.iter().find(|s| s.station == station && s.exit == exit).unwrap();
            assert_eq!(s.spots.len(), places.len(), "{station}");
            for (spot, [x, z]) in s.spots.iter().zip(places) {
                let at = before(entry(s), spot.1, spot.2);
                let off = js::hypot(&[at[0] - x, at[1] - z]);
                assert!(off < 1., "{station} {exit}: {at:.1?} is {off:.1} m from {x} {z}; measure the row again");
            }
        }
    }
    /// The stairs of the viaducts have mouths of their own, so `square` never
    /// comes to these exits, and what stood in the way of a flight is left out.
    #[test]
    fn nothing_hangs_on_the_stairs_of_the_viaducts_or_stands_in_them() {
        use crate::scene::stations::line2_exits::{at_viaduct_stairs, viaduct_stairs};
        let lost: Vec<_> = squares().filter(|s| viaduct_stairs(s.station, s.exit)).map(|s| (s.station, s.exit)).collect();
        assert!(lost.is_empty(), "{lost:?}");
        for (station, ground) in grounds() {
            for [x, z] in ground {
                assert!(!at_viaduct_stairs(x, z, 0.2), "{station} at {x:.1} {z:.1}");
            }
        }
    }
    /// The squares of `stations::plaza` have lanes, guide paths and trees.
    #[test]
    fn things_stand_beside_the_lanes_and_trees_of_the_plazas() {
        use crate::scene::stations::plaza::in_use;
        let mut wrong = vec![];
        for (station, ground) in grounds() {
            wrong.extend(ground.iter().filter(|p| in_use(p[0], p[1])).map(|p| format!("{station} at {:.1} {:.1}", p[0], p[1])));
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// Level ground with something in the way at single places.
    struct Holes(Vec<[f64; 2]>);
    impl Surface for Holes {
        fn ground(&self, _: f64, _: f64) -> f64 {
            5.
        }
    }
    impl Land for Holes {
        fn water(&self, _: f64, _: f64) -> bool {
            false
        }
        fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
            false
        }
        fn rail_pier_clear(&self, x: f64, z: f64, _: f64, _: bool) -> bool {
            !self.0.iter().any(|h| js::hypot(&[x - h[0], z - h[1]]) < 0.6)
        }
    }
    /// The ground is dry under the bays that are drawn and under no others.
    #[test]
    fn no_dry_ground_without_a_roof() {
        let roofed = |spot: &&Spot| room_for(spot.0) == cycles::BAY;
        let mut rows: Vec<(Entry, &Spot)> = vec![];
        for s in squares() {
            rows.extend(s.spots.iter().filter(roofed).map(|spot| (Entry { ..*entry(s) }, spot)));
        }
        for d in doors() {
            rows.extend(d.spots.iter().filter(roofed).map(|spot| (at_door(d).unwrap(), spot)));
        }
        let (mut whole, mut cut) = (0_usize, 0_usize);
        for (e, spot) in &rows {
            let b = batch();
            let [x, z] = of_spot(e, spot, 0., 0.);
            let bays: Vec<f64> = parts(spot.0).collect();
            // Nothing in the way, then the first bay, one in the middle, all of them, and nothing again.
            let hole = |i: usize| of_spot(e, spot, bays[i], 0.);
            let all = (0..bays.len()).map(hole).collect();
            for holes in [vec![], vec![hole(0)], vec![hole(bays.len() / 2)], all, vec![]] {
                let (land, none) = (Holes(holes), Aprons::around(&b, &Plain(true), e));
                stand(&b, &land, e, std::slice::from_ref(*spot));
                let drawn = seats(&b, &land, &none, e, spot);
                let roofs = low_roofs(&b.course, x, z);
                assert_eq!(roofs.len(), usize::from(!drawn.is_empty()), "{} {spot:?}", e.station);
                let mut dry = 0_usize;
                for r in &roofs {
                    let n = (2. * r.half[0] / BAY).round() as usize;
                    for i in 0..n {
                        let u = (i as f64 + 0.5_f64) * BAY - r.half[0];
                        let p = [r.at[0] + r.right[0] * u, r.at[1] + r.right[1] * u];
                        let under = drawn.iter().any(|s| js::hypot(&[s.at.x - p[0], s.at.z - p[1]]) < 0.01);
                        assert!(under, "{} {spot:?}: dry without a roof at {p:?}", e.station);
                        dry += 1;
                    }
                }
                if drawn.len() == bays.len() {
                    assert_eq!(dry, bays.len(), "{} {spot:?}", e.station);
                    whole += 1;
                } else {
                    cut += 1;
                }
            }
        }
        if WITH_STREETS {
            assert!(rows.len() > 40_usize && whole > rows.len() && cut > 2 * rows.len(), "{} {whole} {cut}", rows.len());
        }
        assert!(low_roofs(&batch().course, 0., 0.).is_empty());
    }
    /// A station has more rows than the shader has room for. Tiles come in any order.
    #[test]
    fn the_same_two_roofs_in_any_order() {
        // Away from every exit of the map.
        let e = &Entry { x: 1e5, z: 1e5, yaw: 0.4, ..*entry(&SQUARES[0]) };
        let spots = [0., 5., 10., 15.].map(|out| (Shed(1), 8., 20. + out, Look::Out));
        let place = |order: [usize; 4]| {
            let b = batch();
            for i in order {
                stand(&b, &Plain(true), e, &spots[i..=i]);
            }
            let [x, z] = of_spot(e, &spots[3], 0., 0.);
            let found: Vec<[f64; 2]> = low_roofs(&b.course, x, z).iter().map(|r| r.at).collect();
            assert!(low_roofs(&b.course, x + 1000., z).is_empty());
            found
        };
        let two = place([0, 1, 2, 3]);
        assert_eq!(two.len(), 2);
        assert_eq!(two, place([3, 1, 0, 2]));
    }

    #[test]
    fn right_and_out_are_those_of_somebody_before_the_door() {
        // At yaw 0 the steps begin at -Z, so one looks along +Z and has -X on
        // the right.
        let e = entry(&SQUARES[0]);
        let e = Entry { x: 0., z: 0., yaw: 0., length: 2., ..*e };
        let near = |p: [f64; 2], x: f64, z: f64| js::abs(p[0] - x) < 1e-9 && js::abs(p[1] - z) < 1e-9;
        assert!(near(before(&e, 3., 4.), -3., -5.));
        // The turn of the drawn thing agrees with its room.
        for look in [Look::Out, Look::Right, Look::Door, Look::Left] {
            let spot = (Map, 3., 4., look);
            let yaw = e.yaw + js::PI + look.turn();
            let [[x, z], [u, w]] = [of_spot(&e, &spot, 0., 0.), of_spot(&e, &spot, 0., 1.)];
            assert!(near([u - x, w - z], js::sin(yaw), js::cos(yaw)), "{look:?}");
            let [u, w] = of_spot(&e, &spot, 1., 0.);
            assert!(near([u - x, w - z], js::cos(yaw), -js::sin(yaw)), "{look:?}");
        }
    }

    #[test]
    fn things_keep_off_the_doors_and_each_other() {
        let mut wrong = std::collections::BTreeSet::new();
        for s in squares() {
            let e = entry(s);
            let mut taken: Vec<(usize, [f64; 2])> = vec![];
            for (i, spot) in s.spots.iter().enumerate() {
                if js::hypot(&[spot.1, spot.2]) >= 30. {
                    wrong.insert(format!("{} {} {spot:?} is far off", s.station, s.exit));
                }
                for along in parts(spot.0) {
                    for [u, v] in footprint(spot.0) {
                        let p = of_spot(e, spot, along + u, v);
                        if at_entrance(p[0], p[1], 0.2) {
                            wrong.insert(format!("{} {} {spot:?} is in an entrance or a lift", s.station, s.exit));
                        }
                        taken.push((i, p));
                    }
                }
            }
            for (i, spot) in s.spots.iter().enumerate() {
                let [half, deep] = spot.0.half();
                let [x, z] = of_spot(e, spot, 0., 0.);
                let axis = |u: f64, v: f64| {
                    let p = of_spot(e, spot, u, v);
                    [p[0] - x, p[1] - z]
                };
                let (right, front) = (axis(1., 0.), axis(0., 1.));
                for (j, p) in taken.iter().filter(|(j, _)| *j != i) {
                    let d = [p[0] - x, p[1] - z];
                    let (u, v) = (d[0] * right[0] + d[1] * right[1], d[0] * front[0] + d[1] * front[1]);
                    if js::abs(u) <= half && js::abs(v) <= deep {
                        wrong.insert(format!("{} {} {spot:?} stands in {:?}", s.station, s.exit, s.spots[*j]));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Both wheels of every cycle and the ends of its rack touch a square that slopes.
    #[test]
    fn cycles_stand_on_a_slope() {
        struct Hill;
        let height = |x: f64, z: f64| 5. + 0.09 * x - 0.07 * z;
        impl Surface for Hill {
            fn ground(&self, x: f64, z: f64) -> f64 {
                5. + 0.09 * x - 0.07 * z
            }
        }
        impl Land for Hill {
            fn water(&self, _: f64, _: f64) -> bool {
                false
            }
            fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
                false
            }
            fn rail_pier_clear(&self, _: f64, _: f64, _: f64, _: bool) -> bool {
                true
            }
        }
        for (station, least) in [("이촌", 30), ("인천논현", 12), ("주엽", 3)] {
            let s = squares().find(|s| s.station == station).unwrap();
            let b = batch();
            square(&b, &Hill, entry(s));
            let aprons = Aprons::around(&b, &Hill, entry(s));
            // A bay that the paving of an exit reaches lies along that and not along the hill, with
            // all of its cycles: the first ones of Ichon begin 6 m before the door, and the walk
            // goes on for 7.5 m.
            let mut bays = vec![];
            for spot in squares().filter(|o| o.station == s.station && o.exit == s.exit).flat_map(|o| o.spots) {
                let yaw = entry(s).yaw + js::PI + spot.3.turn();
                for seat in seats(&b, &Hill, &aprons, entry(s), spot) {
                    let on = |[u, v]: [f64; 2]| *v3(u, 0., v).apply_matrix4(seat.pose(yaw, 0., 0., false));
                    let paved = footprint(spot.0).map(on).any(|p| aprons.top(p.x, p.z).is_some_and(|y| y - height(p.x, p.z) >= LEAST));
                    bays.push((seat, yaw, paved));
                }
            }
            let bed = |middle: Vector3, q: Vector3| {
                let away = |seat: &Seat| js::hypot(&[middle.x - seat.at.x, middle.z - seat.at.z]);
                let (seat, yaw, paved) = bays.iter().min_by(|a, b| away(&a.0).total_cmp(&away(&b.0))).unwrap();
                let ((sin, cos), dx, dz) = (js::sin_cos(*yaw), q.x - seat.at.x, q.z - seat.at.z);
                let (u, v) = (dx * cos - dz * sin, dx * sin + dz * cos);
                if *paved { seat.at.y + seat.rise[0] * u + seat.rise[1] * v } else { height(q.x, q.z) }
            };
            let mut feet = 0;
            for draw in &b.finish().draws {
                let crate::model::Shape::Standard(shape) = &draw.shape else { continue };
                let kinds = [Detail::Full, Detail::Row, Detail::Far, Detail::Plain];
                let ends = if kinds.iter().any(|kind| model(*kind).first(shape)) {
                    [[0., -0.55], [0., 0.55]]
                } else if kinds.iter().any(|kind| rack(*kind).first(shape)) {
                    [[-1.5, 0.], [1.5, 0.]]
                } else {
                    continue;
                };
                // What reaches the paving of an exit is no part of this plane. The test
                // below looks at it.
                let wide = if ends[0][0] == 0. { 0.45 } else { 1.7 };
                let paved = |m: Matrix4| {
                    let corner = |x: f64, z: f64| *v3(x * wide, 0., z).apply_matrix4(m);
                    let around = [-1., 0., 1.].into_iter().flat_map(|x| [-1., 0., 1.].map(|z| corner(x, z)));
                    around.into_iter().any(|q| aprons.top(q.x, q.z).is_some())
                };
                for m in draw.instances.iter().map(|i| i.matrix()).filter(|m| !paved(*m)) {
                    for [x, z] in ends {
                        let q = *v3(x, 0., z).apply_matrix4(m);
                        // The bay of its middle: a wheel may be nearer to the next one.
                        let middle = *v3(0., 0., 0.).apply_matrix4(m);
                        let level = bed(middle, q);
                        // The matrices are of single precision.
                        assert!(js::abs(q.y - level) < 0.01, "{station}: {:.3} m", q.y - level);
                        feet += 1;
                    }
                }
            }
            assert!(feet > least, "{station} {feet}");
        }
    }

    #[test]
    fn a_square_is_taken_where_its_things_stand() {
        for s in squares() {
            let e = entry(s);
            for spot in s.spots {
                let [half, deep] = spot.0.half();
                let at = |u: f64, v: f64, r: f64| {
                    let [x, z] = of_spot(e, spot, u, v);
                    taken(x, z, r)
                };
                assert!(at(0., 0., 0.) && at(half - 0.01, deep - 0.01, 0.), "{} {spot:?}", s.station);
                assert!(at(half + 0.4, 0., 0.5) && at(0., -deep - 0.4, 0.5), "{} {spot:?}", s.station);
            }
            // The way out of the door stays free, and so does the far side.
            let [x, z] = before(e, 0., 1.);
            assert!(!taken(x, z, 0.5), "{}", s.station);
            let [x, z] = before(e, 0., 60.);
            assert!(!taken(x, z, 1.5), "{}", s.station);
        }
    }

    /// The booth and the cart stand beside the ramps around their exits, which
    /// are too steep for them.
    #[test]
    fn heavy_things_stand_beside_the_ramps() {
        let (b, land) = (batch(), Plain(true));
        for s in squares().filter(|s| matches!((s.station, s.exit), ("종각", "5") | ("서울대입구", "3"))) {
            let e = entry(s);
            let aprons = Aprons::around(&b, &land, e);
            for spot in s.spots {
                for [u, v] in footprint(spot.0) {
                    let [x, z] = of_spot(e, spot, u, v);
                    assert!(aprons.apron(x, z).is_none(), "{} {} {u} {v}", s.station, s.exit);
                }
            }
        }
    }

    /// What one place shows to somebody who stands near it, and what from
    /// further away, with the light on the ground. The tree in a bench is not
    /// counted.
    #[test]
    fn every_place_stays_below_forty_thousand_triangles() {
        // One set of materials for all, with those of the street.
        let first = batch();
        let pools = road_light_material(&first.kit);
        let batch = || Batch::new(&first.course, &first.kit, "");
        let (mut wrong, mut lights) = (vec![], 0_usize);
        let mut count = |b: Batch, name: &str| {
            let draws = b.finish().draws;
            lights += draws.iter().filter(|d| d.material == pools).count();
            for band in [0., 25.] {
                let sum = seen_at_once(&draws, band);
                if sum == 0 || sum > 40_000 {
                    wrong.push(format!("{name} from {band} m: {sum}"));
                }
            }
        };
        for s in squares() {
            let b = batch();
            square(&b, &Plain(true), entry(s));
            count(b, &format!("{} {}", s.station, s.exit));
        }
        for d in doors() {
            let b = batch();
            street_doors(&b, &Plain(true), every_exit().find(|e| e.station == d.station).unwrap());
            count(b, d.station);
        }
        assert!(lights > 30_usize, "{lights}");
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The box and the tree in it end at the same distance.
    #[test]
    fn planters_show_as_far_as_their_trees() {
        let s = SQUARES.iter().find(|s| s.station == "부개").unwrap();
        let b = batch();
        square(&b, &Plain(true), entry(s));
        let draws = b.finish().draws;
        let far = |d: &crate::model::Draw| d.range.as_ref().unwrap().far;
        assert!(draws.iter().all(|d| [25., FAR].contains(&far(d))));
        assert!(draws.iter().any(|d| far(d) == FAR));
    }

    #[test]
    fn models_fit_their_room_and_stand_on_the_ground() {
        let things = [
            Rack(1),
            Shed(1),
            Hood(1),
            Banded(1),
            Phone(DARK),
            Cabin,
            Map,
            Slab,
            Gallery,
            Stone,
            Planter,
            Trough,
            Ring,
            Bowl(CREAM),
            Bowl(COPPER),
            Cube(CREAM),
            Bin(CREAM),
            Kiosk(SLATE),
            Kiosk(ASH),
        ];
        for thing in things {
            let [half, deep] = thing.half();
            for (lod, most) in [(Lod::Near, 6000), (Lod::Mid, 1500)] {
                let made = match thing {
                    Rack(_) => mesh_of("bicycle roof", lod, roof),
                    Shed(_) => square_kr::mesh(Stand::Roof, lod),
                    Hood(_) => square_kr::mesh(Stand::Hood, lod),
                    Banded(_) => square_kr::mesh(Stand::Band, lod),
                    Cabin => square_kr::mesh(Stand::Cabin, lod),
                    Phone(frame) => mesh_of(&format!("telephone box {frame:x}"), lod, |f, near| phone(f, near, frame)),
                    Map => mesh_of("town map", lod, map),
                    Slab => square_kr::mesh(Stand::Map, lod),
                    Gallery => square_kr::mesh(Stand::Wall, lod),
                    Stone => mesh_of("concrete block", lod, stone),
                    Planter => mesh_of("wooden planter", lod, planter),
                    Trough => square_kr::mesh(Stand::Trough, lod),
                    Ring => mesh_of("round bench", lod, ring),
                    Bowl(shell) => mesh_of(&format!("flower bowl {shell:x}"), lod, |f, near| bowl(f, near, shell)),
                    Cube(tint) => mesh_of(&format!("granite cube {tint:x}"), lod, |f, near| cube(f, near, tint)),
                    Post => mesh(Street::BollardSteel, lod),
                    Bin(dome) => mesh_of(&format!("street bin {dome:x}"), lod, |f, near| bin(f, near, dome)),
                    Kiosk(wall) => mesh_of(&format!("street kiosk {wall:x}"), lod, |f, near| kiosk(f, near, wall)),
                    Metro(_) | Other(_) | Fitted(_) => unreachable!("tested beside its table"),
                };
                let [low, high] = made.bounds();
                assert!(low[0] >= -half && high[0] <= half && low[2] >= -deep && high[2] <= deep, "{thing:?} {low:?} {high:?}");
                assert!(low[1] >= -js::max(foot(thing), FOOT) - 1e-6 && low[1] <= 0. && high[1] < 3., "{thing:?} {low:?} {high:?}");
                assert!(made.triangles() <= most, "{thing:?} {lod:?} {}", made.triangles());
            }
        }
        // The cycles too, with their handlebars.
        let [low, high] = mesh(Street::Cycle, Lod::Near).bounds();
        assert!(1.5 + high[0].max(-low[0]) < BAY / 2. && 0.08 + high[2].max(-low[2]) <= 1.);
    }

    /// 석수의 늙은 나무: 굵은 줄기가 벤치 위에서 두 가지로 갈라지고, 가지는 가늘어지며 수관으로 이어진다.
    #[test]
    fn the_old_tree_of_seoksu_forks_into_its_crowns() {
        use crate::material::WEB_LOOK;
        use crate::scene::seoul_facades::load_seoul_trees;
        if WEB_LOOK {
            return;
        }
        let s = SQUARES.iter().find(|s| s.station == "석수").unwrap();
        let b = batch();
        load_seoul_trees(&b.kit);
        square(&b, &Plain(true), entry(s));
        let draws = b.finish().draws;
        let mut reach = 0.;
        for (lod, most) in [(Lod::Near, 1000), (Lod::Mid, 500)] {
            let made = mesh_of("old forked trunk", lod, old_trunk);
            assert!(made.triangles() <= most && super::super::super::form::volume(&made) > 0., "{lod:?} {}", made.triangles());
            let own: Vec<_> = draws.iter().filter(|d| matches!(&d.shape, crate::model::Shape::Standard(shape) if made.has(shape))).collect();
            assert!(own.len() == 1 && own[0].instances.len() == 1 && own[0].material == WOOD, "{lod:?} {}", own.len());
            // 두 모형이 틈 없이 이어 보인다.
            let range = own[0].range.unwrap();
            assert_eq!(range.near, reach);
            reach = range.far;
            let m = own[0].instances[0].matrix();
            for [.., [y, x, z, ..]] in LIMBS {
                let tip = *v3(x, y, z).apply_matrix4(m);
                let grafted = draws.iter().filter(|d| d.material == WOOD).flat_map(|d| &d.instances).any(|i| {
                    let [x, y, z] = i.columns[3].map(f64::from);
                    tip.distance_to(v3(x, y, z)) < 0.1
                });
                assert!(grafted, "{lod:?} {tip:?}");
            }
        }
        assert!(reach > 1e5, "{reach}");
        // 벤치의 등받이 안에 들고, 갈라진 뒤에는 두 가지 사이가 비고, 끝은 밑동보다 훨씬 가늘다.
        assert!(STEM.iter().filter(|r| (0.3..0.9).contains(&r[0])).all(|r| r[3] * 1.08 < 0.535));
        let [[left, _], [_, right]] = LIMBS.map(|limb| [1., -1.].map(|side| limb[3][1] + side * limb[3][3] * 1.08));
        assert!(right - left > 0.2, "{left} {right}");
        for limb in LIMBS {
            assert!(limb[2..].windows(2).all(|r| r[1][3] < r[0][3]) && limb[7][3] < STEM[3][3] / 3.);
        }
    }
    /// 둥근 벤치의 앉는 판은 고리 하나이고 등받이는 나무 쪽으로 기운다. 빛깔은 바랜 분홍 갈색이다(#34349).
    #[test]
    fn the_round_bench_has_a_leaning_back_and_a_faded_tint() {
        for lod in [Lod::Near, Lod::Mid] {
            let made = mesh_of("round bench", lod, ring);
            assert!(super::super::super::form::volume(&made) > 0.);
            let b = batch();
            made.put(&b, v3(0., 0., 0.), 0.);
            let draws = b.finish().draws;
            let boards = draws.iter().find(|d| d.material == MATTE).unwrap();
            let crate::model::Shape::Standard(shape) = &boards.shape else { panic!("a mesh of its own") };
            let radii = |low: f64, high: f64| -> Vec<f64> {
                shape.vertices.iter().map(|v| v.p()).filter(|p| (low..high).contains(&p.y)).map(|p| js::hypot(&[p.x, p.z])).collect()
            };
            let (top, foot) = (radii(0.79, 0.81), radii(0.435, 0.445));
            assert!(!top.is_empty() && js::max_of(top.iter().copied()) < 0.6 && js::min_of(foot.iter().copied()) > 0.65, "{top:?} {foot:?}");
            assert!(shape.vertices.iter().all(|v| v.color[0] < 2.2 * v.color[1]));
        }
    }

    /// Neither rain nor snow gets into a telephone box, but both lie on its top.
    #[test]
    fn the_telephone_stays_dry_in_its_box() {
        let s = squares().find(|s| s.spots.iter().any(|spot| matches!(spot.0, Phone(_)))).unwrap();
        let b = batch();
        square(&b, &Plain(true), entry(s));
        let draws = b.finish().draws;
        for lod in [Lod::Near, Lod::Mid] {
            let set = mesh_of("telephone", lod, telephone);
            let [low, high] = set.bounds();
            assert!(low[1] > 0.09_f64 && high[1] < 2.06_f64, "{low:?} {high:?}");
            assert!([0, 2].iter().all(|i| low[*i] > -0.42_f64 && high[*i] < 0.42_f64), "{low:?} {high:?}");
            let inside: Vec<_> = draws.iter().filter(|d| matches!(&d.shape, crate::model::Shape::Standard(shape) if set.has(shape))).collect();
            assert!(!inside.is_empty());
            for d in inside {
                let wet = [MATTE, GLOSSY, METAL].contains(&d.material);
                assert_eq!(wet, crate::material::WEB_LOOK, "{lod:?} {:?}", d.material);
            }
        }
        assert!(draws.iter().any(|d| d.material == GLOSSY));
    }

    /// The machines of a booth, the bench of a bus shelter and the band behind a
    /// row of cycles are dry, and the roofs over them are not.
    #[test]
    fn what_a_small_roof_covers_stays_dry() {
        use super::super::super::form::Made;
        use super::super::super::street_more_kr::{self, More};
        type Kind = fn(Lod) -> Arc<Made>;
        let cases: [(&str, &str, Kind, Kind); 3] = [
            ("반월", "1", |lod| square_kr::mesh(Stand::Cabin, lod), square_kr::inside),
            ("석수", "1", |lod| mesh_of("bicycle roof", lod, roof), |lod| square_kr::mesh(Stand::Band, lod)),
            ("원인재", "6", |lod| street_more_kr::mesh(More::Shelter, lod), street_more_kr::below),
        ];
        for (station, exit, over, under) in cases {
            let b = batch();
            square(&b, &Plain(true), entry(squares().find(|s| s.station == station && s.exit == exit).unwrap()));
            let draws = b.finish().draws;
            // Whether any of it, and whether all of it, takes the weather.
            let wet = |made: &Made| {
                let own = draws.iter().filter(|d| matches!(&d.shape, crate::model::Shape::Standard(shape) if made.has(shape)));
                let open: Vec<_> = own.map(|d| [MATTE, GLOSSY, METAL].contains(&d.material)).collect();
                assert!(!open.is_empty(), "{station}");
                [open.contains(&true), !open.contains(&false)]
            };
            for lod in [Lod::Near, Lod::Mid] {
                let (over, under) = (over(lod), under(lod));
                assert!(wet(&over)[0], "{station} {lod:?}");
                assert_eq!(wet(&under), [crate::material::WEB_LOOK; 2], "{station} {lod:?}");
                let ([low, high], [a, z]) = (over.bounds(), under.bounds());
                assert!([0, 2].iter().all(|i| a[*i] > low[*i] - 0.01 && z[*i] < high[*i] + 0.01), "{station} {a:?} {z:?}");
                assert!(z[1] < high[1] - 0.2, "{station} {a:?} {z:?}");
            }
        }
    }

    /// The lamps of the exits and the bulbs of the stalls light the ground with
    /// those of the street, and the machines of a booth shine after dark.
    #[test]
    fn what_shines_at_night_is_out_by_day() {
        use crate::scene::materials::LightMode;
        use crate::scene::street_finish::{street_lighting, street_materials};
        let drawn = |station: &str, exit: &str| {
            let b = batch();
            street_materials(&b.kit);
            let s = squares().find(|s| s.station == station && s.exit == exit).unwrap();
            square(&b, &Plain(true), entry(s));
            (b.kit.clone(), s, b.finish().draws)
        };
        let count = |draws: &[crate::model::Draw], key: Mat, near: f64| -> usize {
            let band = draws.iter().filter(|d| d.material == key && d.range.is_some_and(|r| r.near == near));
            band.map(|d| d.instances.len()).sum()
        };
        let lamps = [
            ("한성백제", "1"),
            ("송파나루", "1"),
            ("삼각지", "3"),
            ("마두", "1"),
            ("불광", "7"),
        ];
        for (station, exit) in lamps {
            let (kit, s, draws) = drawn(station, exit);
            let pools = road_light_material(&kit);
            let lamps = s.spots.iter().filter(|spot| matches!(spot.0, Metro(extra) if extra.shines().is_some())).count();
            assert!(lamps > 0, "{station} {exit}");
            for near in [0., 25.] {
                assert_eq!(count(&draws, pools, near), lamps, "{station} {exit} from {near} m");
                assert!(count(&draws, LED, near) >= lamps, "{station} {exit} from {near} m");
            }
            for draw in draws.iter().filter(|d| d.material == pools) {
                for q in draw.instances.iter().map(|i| *v3(0., 0., 0.).apply_matrix4(i.matrix())) {
                    assert!(q.y > 5_f64 && q.y < 5.2_f64, "{station} {exit} {}", q.y);
                }
            }
            for (mode, lit) in [(LightMode::Day, false), (LightMode::Dusk, true), (LightMode::Night, true)] {
                street_lighting(&kit, mode, 0.);
                assert_eq!(kit.material(pools).visible, lit);
                assert_eq!(kit.material(LED).color.r > 1_f64, lit);
            }
        }
        assert!(count(&drawn("반월", "1").2, LED, 0.) > 0);
    }

    /// Land that falls by a tenth.
    struct Hill;
    impl Surface for Hill {
        fn ground(&self, x: f64, z: f64) -> f64 {
            40. + 3. * js::sin(x * 0.03) + 0.5 * js::cos(z * 0.09)
        }
    }
    impl Land for Hill {
        fn water(&self, _: f64, _: f64) -> bool {
            false
        }
        fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
            false
        }
        fn rail_pier_clear(&self, _: f64, _: f64, _: f64, _: bool) -> bool {
            true
        }
    }
    /// Nothing is deep in the paving of an exit, or hangs over it where it could
    /// be lower. The light of the lamps lies on it and not over the stairs.
    #[test]
    fn things_and_their_light_lie_on_the_paving_of_the_exits() {
        use crate::scene::street_finish::street_materials;
        let mut wrong: Vec<String> = vec![];
        let (mut paved, mut pools) = (0_usize, 0_usize);
        for land in [&Plain(true) as &dyn Land, &Hill] {
            for s in squares() {
                let (b, e) = (batch(), entry(s));
                street_materials(&b.kit);
                let aprons = Aprons::around(&b, land, e);
                let top = |x: f64, z: f64| js::max(level(&b, land, x, z), aprons.top(x, z).unwrap_or(f64::NEG_INFINITY));
                for spot in s.spots {
                    let name = format!("{} {} {:?}", s.station, s.exit, spot.0);
                    for seat in seats(&b, land, &aprons, e, spot) {
                        let [mx, mz] = of_spot(e, spot, 0., 0.);
                        let way = of_spot(e, spot, 1., 0.);
                        let along = (seat.at.x - mx) * (way[0] - mx) + (seat.at.z - mz) * (way[1] - mz);
                        let foot: Vec<_> = footprint(spot.0).map(|[u, v]| ([u, v], of_spot(e, spot, along + u, v))).collect();
                        if foot.iter().all(|(_, [x, z])| top(*x, *z) - level(&b, land, *x, *z) < LEAST) {
                            continue;
                        }
                        paved += 1;
                        let deep = foot.iter().map(|([u, v], [x, z])| top(*x, *z) - (seat.at.y + seat.rise[0] * u + seat.rise[1] * v));
                        let (low, high) = (js::min_of(deep.clone()), js::max_of(deep));
                        if high > 0.301_f64 || low < -0.001_f64 && high < 0.299_f64 {
                            wrong.push(format!("{name}: {low:.2} to {high:.2} m in the paving"));
                        }
                        let Metro(extra) = spot.0 else { continue };
                        let Some(front) = extra.shines() else { continue };
                        let Some((g, m)) = pool(&b, land, &aprons, &seat, e.yaw + js::PI + spot.3.turn(), front) else { continue };
                        pools += 1;
                        let (mut shown, mut off) = (0_usize, 0_usize);
                        for t in g.indices.chunks_exact(3) {
                            let [i, j, k] = [t[0], t[1], t[2]].map(|i| *g.vertices[i as usize].p().apply_matrix4(m));
                            let [x, y, z] = [(i.x + j.x + k.x) / 3., (i.y + j.y + k.y) / 3., (i.z + j.z + k.z) / 3.];
                            let (sin, cos) = js::sin_cos(e.yaw);
                            let (u, v) = ((x - e.x) * cos - (z - e.z) * sin, (x - e.x) * sin + (z - e.z) * cos);
                            if js::abs(u) < e.width / 2. - 0.24 && js::abs(v) < e.length / 2. - 0.24 {
                                wrong.push(format!("{name}: light over the stairs at {u:.2} {v:.2}"));
                            }
                            if !aprons.inside(x, z) {
                                shown += 1;
                                off += usize::from(y < top(x, z) || y > top(x, z) + 0.2_f64);
                            }
                        }
                        // A third of the round at least. The paving breaks off at its edge.
                        if shown < 240 || off * 5 > shown {
                            wrong.push(format!("{name}: {off} of {shown} triangles of light off the paving"));
                        }
                    }
                }
            }
        }
        assert!(paved > 300_usize && pools > 30_usize, "{paved} {pools}");
        assert!(wrong.is_empty(), "{} {:#?}", wrong.len(), &wrong[..wrong.len().min(20)]);
    }

    /// From December to March the bowls stand with bare earth.
    #[test]
    fn flowers_leave_with_the_leaves_and_the_bowls_stay() {
        use crate::material::WEB_LOOK;
        use crate::scene::season::{dress, season};
        use crate::scene::seoul_facades::load_seoul_trees;
        for name in ["부발", "이천", "세종대왕릉"] {
            let s = SQUARES.iter().find(|s| s.station == name).unwrap();
            let b = batch();
            load_seoul_trees(&b.kit);
            square(&b, &Plain(true), entry(s));
            let kit = b.kit.clone();
            let draws = b.finish().draws;
            for lod in [Lod::Near, Lod::Mid] {
                let bed = mesh_of("flower bed", lod, flowers);
                let beds: Vec<_> = draws
                    .iter()
                    .filter(|d| matches!(&d.shape, crate::model::Shape::Standard(shape) if bed.has(shape)))
                    .collect();
                let planted = s.spots.iter().filter(|spot| spot.0 == Bowl(CREAM)).count();
                assert_eq!(beds.iter().map(|d| d.instances.len()).sum::<usize>(), planted, "{name}");
                assert!(beds.iter().all(|d| d.material == if WEB_LOOK { MATTE } else { LEAVES }));
                let [low, high] = bed.bounds();
                assert!([0, 2].into_iter().all(|i| js::max(-low[i], high[i]) < Bowl(CREAM).half()[0]) && low[1] > 0.6 && high[1] < 1.);
                if !WEB_LOOK {
                    for (day, shown) in [((1, 15), false), ((3, 1), false), ((5, 20), true), ((7, 15), true), ((10, 20), true)] {
                        dress(&kit, std::iter::empty(), season(day));
                        assert!(beds.iter().all(|d| kit.material(d.material).visible == shown), "{day:?}");
                        assert!(kit.material(MATTE).visible);
                    }
                }
            }
        }
    }

    #[test]
    fn only_listed_exits_get_things_and_roads_stay_free() {
        let mut wrong = vec![];
        for s in squares() {
            for free in [true, false] {
                let b = batch();
                square(&b, &Plain(free), entry(s));
                if b.finish().draws.is_empty() == free {
                    wrong.push(format!("{} {}, free {free}", s.station, s.exit));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        let other = entrances().find(|e| squares().all(|s| s.station != e.station)).unwrap();
        let b = batch();
        square(&b, &Plain(true), other);
        assert!(b.finish().draws.is_empty());
    }

    /// The doors of `sites_l1` lie off the exits of their stations.
    #[test]
    fn things_before_the_doors_of_the_map_stand_apart_and_are_drawn_once() {
        for d in doors() {
            let door = at_door(d).unwrap_or_else(|| panic!("{} has no exit", d.station));
            let points = |spot: &Spot| -> Vec<[f64; 2]> {
                parts(spot.0).flat_map(|along| footprint(spot.0).map(move |[u, v]| [along + u, v])).map(|[u, v]| of_spot(&door, spot, u, v)).collect()
            };
            for (i, spot) in d.spots.iter().enumerate() {
                let own = points(spot);
                assert!(own.iter().all(|[x, z]| taken(*x, *z, 0.01)), "{} {spot:?}", d.station);
                // Nobody who leaves the door walks into it.
                let [half, deep] = spot.0.half();
                let room = js::max(half, deep);
                assert!(js::abs(spot.1) > 2. + room || spot.2 > 8. + room, "{} {spot:?}", d.station);
                for other in &d.spots[i + 1..] {
                    let [wide, deep] = other.0.half();
                    let [x, z] = of_spot(&door, other, 0., 0.);
                    let axis = |u: f64, v: f64| {
                        let p = of_spot(&door, other, u, v);
                        [p[0] - x, p[1] - z]
                    };
                    let (right, front) = (axis(1., 0.), axis(0., 1.));
                    for p in &own {
                        let q = [p[0] - x, p[1] - z];
                        let (u, v) = (q[0] * right[0] + q[1] * right[1], q[0] * front[0] + q[1] * front[1]);
                        assert!(js::abs(u) > wide || js::abs(v) > deep, "{} {spot:?} {other:?}", d.station);
                    }
                }
            }
            let drawn = every_exit().filter(|e| e.station == d.station).filter(|e| {
                let b = batch();
                street_doors(&b, &Plain(true), e);
                !b.finish().draws.is_empty()
            });
            assert_eq!(drawn.count(), 1, "{}", d.station);
        }
        assert_eq!(doors().count() > 0, WITH_STREETS);
    }

    /// Things come with the tile of the first exit, however far off they stand.
    /// The city is built three tiles around the viewer, so that tile has to be
    /// there before the viewer is near enough to see them.
    #[test]
    fn things_far_from_their_exit_are_built_before_they_are_seen() {
        let (mut most, mut stations) = (0_f64, std::collections::HashSet::new());
        for e in every_exit().filter(|e| stations.insert(e.station)) {
            let b = batch();
            street_doors(&b, &Plain(true), e);
            for r in b.finish().draws.iter().filter_map(|d| d.range) {
                let reach = js::hypot(&[r.center.x - e.x, r.center.z - e.z]) + r.far;
                assert!(reach < 3_f64 * crate::scene::cityscape::TILE, "{} {reach:.0}", e.station);
                most = js::max(most, reach);
            }
        }
        assert_eq!(most > 200_f64, WITH_STREETS);
    }

    /// Where the nearest exit of the app looks aside from the door of the map,
    /// nothing is placed by that exit: Hannam.
    #[test]
    fn exits_that_look_aside_place_nothing() {
        for d in doors() {
            let far = |e: &Entry| js::hypot(&[e.x - d.at[0], e.z - d.at[1]]);
            let e = every_exit().filter(|e| e.station == d.station).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
            if (e.yaw - d.yaw).cos() < 30_f64.to_radians().cos() {
                let b = batch();
                square(&b, &Plain(true), e);
                assert!(b.finish().draws.is_empty(), "{} {}", e.station, e.exit);
            }
        }
    }

    /// Nothing stands in a fence of `town`, in a tree or a post of its squares.
    #[test]
    fn things_keep_off_the_fences_and_squares_of_the_town() {
        const SIDE: f64 = 176_f64;
        let town = crate::scene::town::Town::open();
        let mut wrong = std::collections::BTreeSet::new();
        for (station, ground) in grounds() {
            let [i, j] = ground[0].map(|v| (v / SIDE).floor() as i32);
            for plot in (-1..=1_i32).flat_map(|a| (-1..=1_i32).map(move |b| (i + a, j + b))).filter_map(|k| town.plot(k)) {
                for [x, z] in &ground {
                    let fence = plot.fences.iter().any(|([a, b, u, v], _)| {
                        let (dx, dz) = (u - a, v - b);
                        let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0_f64, 1_f64);
                        js::hypot(&[x - a - dx * t, z - b - dz * t]) < 0.15_f64
                    });
                    if fence || plot.things.iter().any(|([a, b, _], _)| js::hypot(&[x - a, z - b]) < 0.5_f64) {
                        wrong.insert(format!("{station} at {x:.1} {z:.1}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// What has a foot stands at the high side of a slope, and the foot that is drawn
    /// reaches the ground on the low one.
    #[test]
    fn feet_reach_down_a_slope() {
        let mut seen = 0_usize;
        for s in squares() {
            let e = entry(s);
            let fall = |x: f64, z: f64| 10_f64 + (x - e.x) * 0.03_f64 + (z - e.z) * 0.04_f64;
            for spot in s.spots.iter().filter(|spot| foot(spot.0) > 0_f64) {
                let seat = Seat::of(e, spot, 0_f64, fall);
                let ground: Vec<f64> = footprint(spot.0).map(|[u, v]| of_spot(e, spot, u, v)).map(|[x, z]| fall(x, z)).collect();
                let (low, high) = (js::min_of(ground.iter().copied()), js::max_of(ground.iter().copied()));
                assert!(js::abs(seat.at.y - high) < 1e-9_f64 && seat.rise == [0_f64; 2], "{} {:?}", s.station, spot.0);
                let b = batch();
                draw(&b, &seat, e.yaw + js::PI + spot.3.turn(), 7_u32, (Lod::Near, [Detail::Plain; 2]), spot.0, Row::default());
                let mut bottom = f64::INFINITY;
                for d in &b.finish().draws {
                    let crate::model::Shape::Standard(shape) = &d.shape else { continue };
                    for i in &d.instances {
                        bottom = shape.vertices.iter().map(|v| v.p().apply_matrix4(i.matrix()).y).fold(bottom, js::min);
                    }
                }
                assert!(js::abs(high - foot(spot.0) - bottom) < 0.03_f64 && bottom < low, "{} {:?} {bottom} {low}", s.station, spot.0);
                seen += 1_usize;
            }
        }
        assert!(seen > 0_usize || !WITH_STREETS);
    }

    /// A hedge leans with a steady slope and stays level over a step. What is drawn
    /// has its foot on the ground from end to end, whichever way it is turned.
    #[test]
    fn hedges_follow_a_slope_and_no_step() {
        let s = squares().find(|s| s.spots.iter().any(|spot| planted(spot.0)));
        assert_eq!(s.is_some(), WITH_STREETS);
        let Some(s) = s else { return };
        let (e, spot) = (entry(s), s.spots.iter().find(|spot| planted(spot.0)).unwrap());
        let half = footprint(spot.0).fold(0_f64, |w, [u, _]| js::max(w, u));
        let [[ax, az], [bx, bz]] = [0_f64, 1_f64].map(|u| of_spot(e, spot, u, 0_f64));
        // How far a point lies to the right of the middle.
        let right = |x: f64, z: f64| (x - ax) * (bx - ax) + (z - az) * (bz - az);
        let slope = Seat::of(e, spot, 0_f64, |x, z| 10_f64 + right(x, z) * 0.2_f64);
        assert!((slope.rise[0] - 0.2_f64).abs() < 1e-9_f64 && slope.rise[1].abs() < 1e-9_f64, "{:?}", slope.rise);
        let step = Seat::of(e, spot, 0_f64, |x, z| if right(x, z) > half / 2_f64 { 10.2_f64 } else { 10_f64 });
        assert_eq!(step.rise, [0_f64; 2]);
        let yaw = e.yaw + js::PI + spot.3.turn();
        for seed in 0..8_u32 {
            let b = batch();
            draw(&b, &slope, yaw, seed, (Lod::Mid, [Detail::Plain; 2]), spot.0, Row::default());
            let draws = b.finish().draws;
            assert!(!draws.is_empty());
            for i in draws.iter().flat_map(|d| &d.instances) {
                for u in [-half, half] {
                    let p = *v3(u, 0_f64, 0_f64).apply_matrix4(i.matrix());
                    assert!((p.y - 10_f64 - right(p.x, p.z) * 0.2_f64).abs() < 0.01_f64, "{seed} {u}: {}", p.y);
                }
            }
        }
    }

    /// A closed cart takes the slope of the ground as a cycle there does, and its four
    /// wheels are drawn on the ground, whichever way its place turns it.
    #[test]
    fn carts_stand_on_a_slope_like_cycles() {
        let cart = Metro(Extra::Cart);
        let mut carts: Vec<(Entry, &Spot)> = vec![];
        for s in squares() {
            carts.extend(s.spots.iter().filter(|spot| spot.0 == cart).map(|spot| (Entry { ..*entry(s) }, spot)));
        }
        for d in doors() {
            carts.extend(d.spots.iter().filter(|spot| spot.0 == cart).map(|spot| (at_door(d).unwrap(), spot)));
        }
        assert_eq!(!carts.is_empty(), WITH_STREETS);
        for (e, spot) in &carts {
            // As steep as the squares of Seoul Nat'l Univ. and of Suwon, and steeper.
            for [along, across] in [[0.013_f64, 0.069_f64], [0.055_f64, -0.008_f64], [-0.1_f64, 0.1_f64]] {
                let ground = |x: f64, z: f64| 10_f64 + (x - e.x) * along + (z - e.z) * across;
                let seat = Seat::of(e, spot, 0_f64, ground);
                let cycle = Seat::of(e, &(Metro(Extra::Cycles(1)), spot.1, spot.2, spot.3), 0_f64, ground);
                assert!((0..2).all(|k| (seat.rise[k] - cycle.rise[k]).abs() < 1e-9_f64), "{:?} {:?}", seat.rise, cycle.rise);
                assert!((seat.at.y - cycle.at.y).abs() < 1e-9_f64, "{} {}", seat.at.y, cycle.at.y);
                let yaw = e.yaw + js::PI + spot.3.turn();
                for seed in 0..8_u32 {
                    let b = batch();
                    draw(&b, &seat, yaw, seed, (Lod::Near, [Detail::Plain; 2]), spot.0, Row::default());
                    let mut least = [f64::INFINITY; 4];
                    for d in &b.finish().draws {
                        let crate::model::Shape::Standard(shape) = &d.shape else { panic!() };
                        for (i, v) in d.instances.iter().flat_map(|i| shape.vertices.iter().map(move |v| (i, v.p()))) {
                            let p = *v3(v.x, v.y, v.z).apply_matrix4(i.matrix());
                            let wheel = usize::from(v.x > 0_f64) + 2 * usize::from(v.z > 0_f64);
                            least[wheel] = js::min(least[wheel], p.y - ground(p.x, p.z));
                        }
                    }
                    assert!(least.iter().all(|gap| gap.abs() < 0.01_f64), "{} {seed}: {least:?}", e.station);
                }
            }
        }
    }

    /// What people leave differs from place to place, and what stands in ranks
    /// does not. Somebody who comes back or walks up to a row finds the same one.
    #[test]
    fn rows_differ_by_their_place_and_nothing_else() {
        // The cycles from close by and from further away, as matrix and colour.
        let seen = |build: &dyn Fn(&Batch)| -> [Vec<([u32; 12], [u32; 3])>; 2] {
            let b = batch();
            build(&b);
            let draws = b.finish().draws;
            [0_f64, 25_f64].map(|near| {
                let mut all = vec![];
                for d in draws.iter().filter(|d| d.range.is_some_and(|r| r.near == near)) {
                    let crate::model::Shape::Standard(shape) = &d.shape else { continue };
                    if [Detail::Full, Detail::Row, Detail::Far, Detail::Plain].iter().any(|kind| model(*kind).first(shape)) {
                        let bits = |i: &crate::model::Instance| -> [u32; 12] { std::array::from_fn(|k| i.columns[k / 3][k % 3].to_bits()) };
                        all.extend(d.instances.iter().map(|i| (bits(i), i.color.map(f32::to_bits))));
                    }
                }
                all.sort_unstable();
                all
            })
        };
        let tints = |all: &[([u32; 12], [u32; 3])]| all.iter().map(|c| c.1).collect::<std::collections::HashSet<_>>().len();
        let (mut free, mut lists) = (0_usize, std::collections::HashSet::new());
        let mut check = |station: &'static str, e: &Entry, spots: &[Spot]| {
            for spot in spots {
                let Metro(Extra::Cycles(n)) = spot.0 else { continue };
                let one = std::slice::from_ref(spot);
                let [close, away] = seen(&|b| stand(b, &Plain(true), e, one));
                assert_eq!(close, away, "{station} {n}");
                assert_eq!(close, seen(&|b| stand(b, &Plain(true), e, one))[0], "{station} {n}");
                let row = Row::of(station, n);
                let b = batch();
                let places = seats(&b, &Plain(true), &Aprons::around(&b, &Plain(true), e), e, spot).len();
                assert!(close.len() == places || row.gaps && close.len() < places && !close.is_empty(), "{station} {n}: {}", close.len());
                free += places - close.len();
                if row.hired.is_some() {
                    assert_eq!(tints(&close), 1, "{station} {n}");
                } else if close.len() > 6 {
                    assert!(tints(&close) > 1, "{station} {n}");
                }
                lists.insert((station, n));
            }
        };
        for s in squares() {
            check(s.station, entry(s), s.spots);
        }
        for d in doors() {
            check(d.station, &at_door(d).unwrap(), d.spots);
        }
        if WITH_STREETS {
            assert!(free > 3_usize, "{free}");
            // No line of the two lists has lost its row.
            for key in left_cycles::GAPS.into_iter().chain(left_cycles::HIRED.map(|h| h.0)) {
                assert!(lists.contains(&key), "{key:?}");
            }
        }
        // Forty places in one batch take no more draws than one, and as many
        // tints as people have a hand in.
        for (thing, varied) in [
            (Metro(Extra::Hedge(1)), true),
            (Metro(Extra::Cone), true),
            (Trough, true),
            (Metro(Extra::Cycles(1)), true),
            (Metro(Extra::Ball), false),
            (Metro(Extra::Bollard), false),
            (Post, false),
            (Stone, false),
        ] {
            let many = |n: u32| {
                let b = batch();
                for i in 0..n {
                    let seat = Seat { at: v3(f64::from(i) * 3., 0., 0.), rise: [0.; 2] };
                    draw(&b, &seat, 0., i * 7919, (Lod::Near, [Detail::Row; 2]), thing, Row::default());
                }
                b.finish().draws
            };
            let (single, all) = (many(1), many(40));
            assert_eq!(single.len(), all.len(), "{thing:?}");
            assert!(single.iter().zip(&all).all(|(a, b)| a.material == b.material), "{thing:?}");
            let colors: std::collections::HashSet<_> = all[0].instances.iter().map(|i| i.color.map(f32::to_bits)).collect();
            assert_eq!(colors.len() > 3, varied, "{thing:?} {}", colors.len());
        }
    }
}

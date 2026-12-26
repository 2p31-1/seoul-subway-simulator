//! `src/scene/mapped-roads.ts`.
//!
//! South of Geumcheon-gu Office the shuttle changes from the outside road to
//! the Gyeongbu main and takes the Siheung link, which drops between the
//! mains into its tunnel. All roads lie where the map has them. The trough
//! and its walls are estimates.
use super::ballast::{ballast, shoulder_stone};
use super::catenary::{support, supports_on, suspension};
use super::geometry::{Batch, P, P3, Sweep};
use super::gwangmyeong::gwangmyeong_layout;
use super::turnout::{Axis, junction};
use super::way::{gap_at, rails, siding_at};
use crate::course::Course;
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{KeyMap, Mat, WEB_LOOK};
use crate::seoul::rail_map::{BACK, rail_section, road_offset, road_rise, shares_line_one};
use std::cell::RefCell;

/// The surface roads, from the player's side across: a road of Line 1, the
/// two of the Gyeongbu main, and the other road of Line 1.
const ROADS: std::ops::Range<usize> = 0..4;
const APART: f64 = 0.05;
/// Length over which the gravel between the roads begins beside the station. An estimate.
const THIN: f64 = 45.;
/// Least distance between two roads with a mast in the middle: 1.7 m of train to both sides and the
/// footing.
const NO_MAST: f64 = 4.2;
/// Underside of the beam of a portal over its rails.
const BEAM: f64 = 6.36;
struct Plan {
    a: f64,
    z: f64,
    /// Offsets of the four roads at the platforms.
    station: [f64; 4],
    /// From here on the link lies in a trough below the surface roads.
    trough: f64,
    mouth: f64,
    /// Last distance with surface roads, over the tunnel.
    end: f64,
}
fn mapped_plan(c: &Course) -> Option<&Plan> {
    struct Known(Option<Plan>);
    let find = || {
        let s = rail_section(c)?;
        let gate = if c.dir == 1. { s.a } else { s.z };
        let at = |o: f64| gate + c.dir * o;
        let (gap, inner) = (gap_at(c, gate), siding_at(c, gate));
        let mut o = 60.;
        while road_rise(c, 1, at(o)) < 0.03 {
            o += 2.;
        }
        let trough = at(o);
        let inside = |d: f64| (d - trough) * c.dir > 0. && d > s.a && d < s.z;
        let mouth = c.track.zones.iter().map(|z| z[0]).find(|&d| inside(d)).expect("no tunnel mouth");
        while ROADS.into_iter().all(|r| road_offset(c, r, at(o + 4.)).is_finite()) {
            o += 2.;
        }
        Some(Plan { a: s.a, z: s.z, station: [0., inner, gap - inner, gap], trough, mouth, end: at(o) })
    };
    c.memo.peek(|| Known(find())).0.as_ref()
}
impl Plan {
    /// The four roads of the station ease into the map over 60 m.
    fn x(&self, c: &Course, road: usize, d: f64) -> f64 {
        let o = rail_section(c).map_or(0., |s| s.out(d));
        let station = self.station[road];
        if o <= 0. {
            return station;
        }
        let x = road_offset(c, road, d);
        // The roads of Line 1 have left its platforms already.
        if o < 60. && !shares_line_one(c) { mix(station, x, smoothstep(0., 60., o)) } else { x }
    }
}
fn rise(c: &Course, road: usize, d: f64) -> f64 {
    if rail_section(c).is_none_or(|s| s.out(d) <= 0.) { 0. } else { road_rise(c, road, d) }
}
/// Offset of the opposite shuttle road between the two stations.
pub fn mapped_gap(c: &Course, d: f64) -> Option<f64> {
    let s = rail_section(c).filter(|s| d > s.a && d < s.z)?;
    let hall = gwangmyeong_layout(c.stations.iter().find(|s| s.stop.code == "P144-1").expect("no Gwangmyeong").d, c.dir);
    let left = ((if c.dir == 1. { hall.start } else { hall.end }) - d) * c.dir;
    if left <= 0. {
        return None;
    }
    let (x, o) = (road_offset(c, BACK, d), s.out(d));
    if o < 60. && shares_line_one(c) {
        return Some(mix(road_offset(c, 3, d), x, smoothstep(0., 60., o)));
    }
    if o < 60. {
        return Some(mix(mapped_plan(c)?.station[3], x, smoothstep(0., 60., o)));
    }
    Some(x)
}
/// The plan where the roads are those of the map.
fn plan_at(c: &Course, d: f64) -> Option<&Plan> {
    rail_section(c).filter(|s| d > s.a && d < s.z)?;
    mapped_plan(c).filter(|p| (d - p.end) * c.dir < 0.)
}
/// Whether the roads here are those of the map instead of the usual layout.
pub fn on_map(c: &Course, d: f64) -> bool {
    plan_at(c, d).is_some()
}
/// Whether the player's own rails lie below the roads beside them.
pub fn in_trough(c: &Course, d: f64) -> bool {
    plan_at(c, d).is_some_and(|p| (d - p.trough) * c.dir > 0.)
}
/// Offsets of the surface roads that have parted from the player's pair.
pub fn mapped_axes(c: &Course, d: f64) -> impl Iterator<Item = f64> + use<> {
    let axes = plan_at(c, d).map(|p| {
        let gap = gap_at(c, d);
        [0, 1, 2, 3].map(|r| Some(p.x(c, r, d)).filter(|x| js::min(x.abs(), (x - gap).abs()) > APART))
    });
    axes.into_iter().flatten().flatten()
}
/// All four with their levels above the player's rails.
pub fn mapped_levels(c: &Course, d: f64) -> Vec<[f64; 2]> {
    plan_at(c, d).map_or(vec![], |p| ROADS.map(|r| [p.x(c, r, d), rise(c, r, d)]).collect())
}
/// Outermost roads of the formation at the player's level.
pub fn mapped_edges(c: &Course, d: f64) -> Option<[f64; 2]> {
    let p = plan_at(c, d)?;
    let gap = gap_at(c, d);
    let beside = ((d - p.trough) * c.dir <= 0.).then(|| mapped_axes(c, d)).into_iter().flatten();
    Some(beside.fold([js::min(0., gap), js::max(0., gap)], |[a, z], x| [js::min(a, x), js::max(z, x)]))
}
/// Offset from a shuttle road to the nearest that shares its sleepers.
pub fn mapped_bearer(c: &Course, d: f64, x: f64) -> Option<f64> {
    let mut best: Option<f64> = None;
    for y in mapped_axes(c, d) {
        if (y - x).abs() < best.unwrap_or(2.47).abs() {
            best = Some(y - x);
        }
    }
    best
}
/// Whether this section draws a mapped row of the background itself.
pub fn mapped_row(c: &Course, x: f64, z: f64) -> bool {
    struct Lines(KeyMap<u64, Vec<[f64; 2]>>);
    let Some(p) = mapped_plan(c) else { return false };
    let id = |i: i32, j: i32| (i as u32 as u64) << 32 | j as u32 as u64;
    let cell = |q: f64| js::floor(q / 16.) as i32;
    let lines = c.memo.peek(|| {
        let mut cells: KeyMap<u64, Vec<[f64; 2]>> = KeyMap::default();
        let mut d = if c.dir == 1. { p.a } else { p.z };
        while (d - p.end) * c.dir < 0. {
            for x in ROADS.map(|r| p.x(c, r, d)).chain([0., gap_at(c, d)]) {
                let q = c.place(d, x * c.layout_sign(d), 0.);
                cells.entry(id(cell(q.x), cell(q.z))).or_default().push([q.x, q.z]);
            }
            d += 4. * c.dir;
        }
        Lines(cells)
    });
    let (i, j) = (cell(x), cell(z));
    let near = |[a, b]: &[f64; 2]| (a - x) * (a - x) + (b - z) * (b - z) < 9.;
    (i - 1..=i + 1).any(|u| (j - 1..=j + 1).any(|v| lines.0.get(&id(u, v)).is_some_and(|list| list.iter().any(near))))
}
pub fn mapped_cuts(c: &Course) -> impl Iterator<Item = f64> + use<> {
    mapped_plan(c).map(|p| [if c.dir == 1. { p.a } else { p.z }, p.trough, p.end]).into_iter().flatten()
}

/// The roads beside the shuttle pair, on their own level, and the trough.
pub fn draw_mapped(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let mid = (a + z) / 2.;
    let Some(p) = plan_at(c, mid) else { return };
    let trough = in_trough(c, mid);
    let open = trough && (mid - p.mouth) * c.dir < 0.;
    for road in ROADS {
        let x = |d: f64| p.x(c, road, d);
        // Leave out what the shuttle's own rails already are. The blades of
        // the points close the last centimetres.
        let clear = |d: f64| js::min(x(d).abs(), (x(d) - gap_at(c, d)).abs()) > 0.069;
        let draw = |from: f64, to: f64| b.raised((road, rise), || rails(b, from, to, true, 0, Some(&x)));
        let n = js::max(1., js::ceil((z - a) / 2.));
        let mut from = clear(a).then_some(a);
        for i in js::through(1., n, 1.) {
            let d = a + (z - a) * i / n;
            let on = clear(d);
            match from {
                None if on => from = Some(d),
                Some(start) if !on => {
                    draw(start, d);
                    from = None;
                }
                _ => {}
            }
        }
        if let Some(from) = from {
            draw(from, z);
        }
    }
    let memo: RefCell<KeyMap<u64, [f64; 2]>> = RefCell::default();
    let edges = |d: f64| {
        *memo.borrow_mut().entry(d.to_bits() ^ d.to_bits() >> 32).or_insert_with(|| {
            let gap = gap_at(c, d);
            ROADS.map(|r| p.x(c, r, d)).fold([js::min(0., gap), js::max(0., gap)], |[a, z], x| [js::min(a, x), js::max(z, x)])
        })
    };
    let lo = |d: f64| edges(d)[0];
    let hi = |d: f64| edges(d)[1];
    // Gravel between the roads, open over the trough.
    let fill = |left: Axis, right: Axis| {
        let along = Sweep {
            shift: Some(&|d| (left(d) + right(d)) / 2.),
            stretch: Some(&|d| js::max(0.01, right(d) - left(d))),
            ..Sweep::default()
        };
        b.sweep_with(ballast(&b.kit), a, z, &[P(-0.5, -0.45), P(0.5, -0.45)], 0xb9b2a4, 1.48, 2., along);
    };
    if !trough {
        let gate = if c.dir == 1. { p.a } else { p.z };
        let out = |d: f64| js::max(0., (d - gate) * c.dir);
        if WEB_LOOK || js::min(out(a), out(z)) >= THIN {
            return fill(&lo, &hi);
        }
        // Towards the station the fill thins out along the beds of the roads and leaves the soil between them.
        let at = |i: usize, d: f64| {
            let mut x = [0, 1, 2, 3].map(|r| p.x(c, r, d));
            js::sort_by(&mut x, |p, q| p - q);
            x[i]
        };
        for i in 0..3 {
            for side in [1., -1.] {
                let own = |d: f64| at(if side > 0. { i } else { i + 1 }, d);
                let wide = |d: f64| {
                    let (half, w) = ((at(i + 1, d) - at(i, d)) / 2., smoothstep(0., THIN, out(d)));
                    let ragged = 0.22 * (js::sin(d * 0.9 + side) + js::sin(d * 2.3 + i as f64)) * w * (1. - w) * 4.;
                    js::min(half, mix(js::min(half, 1.6), half, w) + ragged)
                };
                let height = |d: f64, x: f64, y: f64| if x.abs() > 0.99 { y - 0.35 * (1. - smoothstep(0., THIN, out(d))) } else { y };
                let along = Sweep { shift: Some(&own), stretch: Some(&wide), height: Some(&height), ..Sweep::default() };
                let half = if side > 0. { [P(0., -0.45), P(0.8, -0.45), P(1., -0.45)] } else { [P(-1., -0.45), P(-0.8, -0.45), P(0., -0.45)] };
                b.sweep_with(ballast(&b.kit), a, z, &half, 0xb9b2a4, 1.48, 2., along);
            }
        }
        return;
    }
    // Where the link has only just parted there is no room for a mast on either side of it
    // (3.1 to 3.4 m between the roads on OSM). One portal reaches over all six there.
    let tight = |d: f64| {
        let gap = gap_at(c, d);
        let x = ROADS.map(|r| p.x(c, r, d)).fold(f64::INFINITY, |least, x| js::min(least, js::max(js::min(0., gap) - x, x - js::max(0., gap))));
        c.line.shared && open && x < NO_MAST
    };
    let near = |d: f64| -wall_at(c, d, -1.);
    let far = |d: f64| gap_at(c, d) + wall_at(c, d, 1.);
    b.raised((1, rise), || {
        if open {
            fill(&lo, &near);
            fill(&far, &hi);
        } else {
            fill(&lo, &hi);
        }
        for side in [-1., 1.] {
            let edge: Axis = if side < 0. { &lo } else { &hi };
            let bank = if side < 0. {
                [P3(-5.2, -2.4, 0.6), P(-3.2, -0.6), P(-2.6, -0.5), P3(-1.6, -0.33, 0.6)]
            } else {
                [P3(1.6, -0.33, 0.6), P(2.6, -0.5), P(3.2, -0.6), P3(5.2, -2.4, 0.6)]
            };
            let (stone, tone) = shoulder_stone(&b.kit, 0x988b75);
            b.sweep_with(stone, a, z, &bank, tone, 2.15, 2.5, Sweep { shift: Some(edge), ..Sweep::default() });
            let fence = |d: f64| edge(d) + side * 4.;
            for y in [-0.3, 0.18, 0.64] {
                let rail = [P(0., y - 0.019), P(0., y + 0.019), P(side * 0.03, y + 0.019)];
                b.sweep_with(Mat::STEEL, a, z, &rail, 0x888782, 1., 2., Sweep { shift: Some(&fence), ..Sweep::default() });
            }
            let mut d = js::ceil(a / 3.2) * 3.2;
            while d < z - 1e-5 {
                b.box_(Mat::STEEL, d, fence(d), -0.4, 0.07, 2.2, 0.07, 0x767971);
                d += 3.2;
            }
        }
        supports_on(c, a, z, |d, _| {
            let mut x = [0, 1, 2, 3].map(|r| p.x(c, r, d));
            js::sort_by(&mut x, |p, q| p - q);
            if tight(d) {
                return support(b, d, &x, x[0] - 2.2, x[3] + 2.2);
            }
            // Where the shuttle comes close, the masts of both stand halfway.
            let gap = gap_at(c, d);
            let (first, last) = (js::min(0., gap), js::max(0., gap));
            let room = |next: f64| if c.line.shared && open { js::min(2.2, next / 2.) } else { 2.2 };
            support(b, d, &x[..2], x[0] - 2.41, x[1] + room(first - x[1]));
            support(b, d, &x[2..], x[2] - room(x[2] - last), x[3] + 2.41);
        });
    });
    if !open {
        return;
    }
    let floor = Sweep { shift: Some(&|d| gap_at(c, d) / 2.), stretch: Some(&|d| far(d) - near(d)), ..Sweep::default() };
    b.sweep_with(Mat::CEMENT, a, z, &[P(-0.5, -0.45), P(0.5, -0.45)], 0xacaaa2, 2., 3., floor);
    let walls: [Axis; 2] = [&near, &far];
    for x in walls {
        // From the floor of the trough to a low coping over the gravel.
        let top = |d: f64, _: f64, y: f64| if y > -0.9 { y + rise(c, 1, d) } else { y };
        let wall = [
            P(-0.15, -1.),
            P(-0.15, -0.12),
            P(-0.21, -0.12),
            P(-0.21, 0.02),
            P(0.21, 0.02),
            P(0.21, -0.12),
            P(0.15, -0.12),
            P(0.15, -1.),
        ];
        b.sweep_with(Mat::CEMENT, a, z, &wall, 0x9b958a, 2.4, 2., Sweep { shift: Some(x), height: Some(&top), ..Sweep::default() });
    }
    supports_on(c, a, z, |d, _| {
        // 0.2 m in front of the wall, or halfway between the roads where those are close.
        let off = |wall: f64| if c.line.shared { js::max(wall - 0.2, js::min(wall, 2.41)) } else { wall - 0.2 };
        let gap = gap_at(c, d);
        if tight(d) {
            for (q, side) in [(0., js::sign(gap)), (gap, -js::sign(gap))] {
                suspension(b, d, q, side, BEAM + rise(c, 1, d), None);
            }
            return;
        }
        support(b, d, &[0., gap], -off(-near(d)), gap + off(far(d) - gap));
    });
}
// Halfway to the next road where that is close, and no further than the
// retaining walls of other cuts.
fn wall_at(c: &Course, d: f64, side: f64) -> f64 {
    let own = if side < 0. { 0. } else { gap_at(c, d) };
    let next = mapped_axes(c, d).map(|x| (x - own) * side).filter(|&x| x > 1.).fold(f64::INFINITY, js::min);
    js::min(2.83, next / 2.)
}

/// Turnouts are where one of the two shuttle roads parts from another road.
struct Point {
    toe: f64,
    end: f64,
    main: usize,
    opposite: bool,
}
fn branch(c: &Course, opposite: bool, d: f64) -> f64 {
    if opposite { gap_at(c, d) } else { 0. }
}
fn points(c: &Course) -> &[Point] {
    struct Points(Vec<Point>);
    let find = || {
        let mut list = vec![];
        let Some(p) = mapped_plan(c) else { return list };
        let gate = if c.dir == 1. { p.a } else { p.z };
        let at = |o: f64| gate + c.dir * o;
        for (main, opposite) in [(0, false), (1, false), (2, true), (3, true)] {
            let off = |o: f64| (p.x(c, main, at(o)) - branch(c, opposite, at(o))).abs();
            let mut o = 2.;
            while (at(o) - p.trough) * c.dir < 0. {
                let together = off(o) <= APART;
                if together != (off(o - 2.) <= APART) {
                    let way = if together { -1. } else { 1. };
                    let mut e = o;
                    while off(e) < 2.2 && (e - o).abs() < 140. {
                        e += 2. * way;
                    }
                    list.push(Point { toe: at(o), end: at(e), main, opposite });
                }
                o += 2.;
            }
        }
        list
    };
    &c.memo.peek(|| Points(find())).0
}
pub fn mapped_points(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    for q in points(c).iter().filter(|q| q.toe >= a && q.toe < z) {
        let p = mapped_plan(c).unwrap();
        junction(b, q.toe, q.end, &|d| p.x(c, q.main, d), &|d| branch(c, q.opposite, d));
    }
}

//! Where the plain retaining walls of `way.rs` stand, 2.83 m from the outer tracks. They hold
//! land that lies higher than 0.8 m below the rails. The web asks once for every box of 4 m, so
//! that they begin, end and climb in steps, and the wire fence runs on behind them. The app asks
//! in the same places whichever section is built, leaves out what would stand alone, and ends the
//! fence at the wall. Where a wall of the tables stands in the same place, it is the only one.
use super::cut_sides::{land_rise, own_sides};
use super::geometry::Batch;
use super::gwangun_verge::gwangun_cover;
use super::gyeongwon_yard::spur_beside;
use super::off_tracks::on_siding;
use super::other_lines::line_beside;
use super::road_rail::flat_at_level;
use super::sindap_bank::banked;
use super::stations::neighbour::road_beside;
use super::stations::pungsan::stone_cut;
use super::stations::sindun::{open_fields, walled_cut};
use super::turnout::{Axis, platform_reach};
use super::verge::{free_of_tables, in_tables};
use super::way::{FENCE, gap_at, outer_axis};
use super::yard_joins::join_openings;
use crate::course::Course;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::seoul::map::l1::open_roads;
use crate::seoul::map::own_decks;

/// A wall of the tables comes from films and photographs, the height of the land here is an
/// estimate. Where both would stand within a metre, the plain wall leaves the place to the other
/// (`verge.rs`). `false` draws both again.
pub const ONE_WALL: bool = true;
/// From the outer track to the middle of a wall.
pub const OFF: f64 = 2.83;
/// Length of the pieces, counted along the line.
pub const PIECE: f64 = 4.;
/// Fewer pieces than this in a row are left out, unless land lies behind them.
const ROW: usize = 3;
/// The terrain comes up to the walls where it lies higher than this (`seoul_land.rs`). Below, it
/// is lowered beside the track and nothing leans on them.
pub(super) const LAND: f64 = 0.8;

/// The land above the rails. It comes down to where there are no walls.
pub fn rise(c: &Course, d: f64) -> f64 {
    land_rise(c, d)
}
/// Whether a wall at `x` on one side has land to hold and nothing else stands or runs there.
/// The main line comes down to Yeongdeungpo in the open, which is asked apart.
pub fn holds(c: &Course, d: f64, side: f64, x: f64) -> bool {
    // No wall where the express pair or the mains of Line 1 run through its place.
    let mains = |d: f64| open_roads(c, d).into_iter().flatten().any(|[r, up]| js::abs(r - x) < 2.2 && js::abs(up) < 4.);
    rise(c, d) > -0.8
        && !flat_at_level(c, d, rise(c, d))
        && walled_cut(c, d).is_none()
        && !open_fields(c, d)
        && stone_cut(c, d).is_none()
        && own_sides(c, d).is_none()
        && !gwangun_cover(c, d, side)
        && !banked(c, d, side)
        && join_openings(c, d, d + 0.01, side).is_empty()
        && !before_siding(c, d, side, x)
        && !line_beside(c, d, x)
        && !spur_beside(c, d, x)
        && road_beside(c, d, x).is_none()
        && ![d - PIECE / 2. + 0.01, d, d + PIECE / 2. - 0.01].into_iter().any(mains)
}
/// 벽 바로 뒤가 나란한 측선이고 받칠 땅이 낮은가. 양평 서쪽에서는 본선과 측선 사이에 흰 턱이 홀로 섰다.
fn before_siding(c: &Course, d: f64, side: f64, x: f64) -> bool {
    rise(c, d) <= LAND && [0., 2.].into_iter().any(|out| on_siding(c, d, x + side * out))
}
/// The middle of the wall on one side of a bed (`way::beds`). `apart` where each track has a
/// bed of its own.
pub fn foot(c: &Course, d: f64, bed: usize, apart: bool, side: f64) -> f64 {
    let edge = if !apart { outer_axis(c, d, side) } else if bed == 0 { 0. } else { gap_at(c, d) };
    edge + side * OFF
}
fn number(d: f64) -> f64 {
    js::floor(d / PIECE + 1e-9)
}
fn middle(i: f64) -> f64 {
    (i + 0.5) * PIECE
}
fn held(c: &Course, i: f64, bed: usize, side: f64) -> bool {
    let d = middle(i);
    let apart = own_decks(c, d);
    (bed == 0 || apart)
        && rise(c, d) > -0.8
        && !(c.line.code.starts_with("K1") && c.nearest(d).stop.code == "139")
        && holds(c, d, side, foot(c, d, bed, apart, side))
}
/// Whether piece `i` stands: in a row of `ROW` at least, or before land that needs it. `land` is
/// how high that lies at a piece with a wall.
fn kept(i: f64, land: impl Fn(f64) -> Option<f64>) -> bool {
    let Some(own) = land(i) else { return false };
    let mut row = vec![own];
    for way in [-1., 1.] {
        let mut k = i + way;
        while row.len() < ROW
            && let Some(up) = land(k)
        {
            row.push(up);
            k += way;
        }
    }
    row.len() >= ROW || row.iter().any(|up| *up > LAND)
}
/// Whether a wall of the tables has the place at `d`.
fn taken(c: &Course, d: f64, bed: usize, side: f64) -> bool {
    in_tables(c, d, side, foot(c, d, bed, own_decks(c, d), side))
}
/// Whether the piece at `d` is there.
pub fn stands(c: &Course, d: f64, bed: usize, side: f64) -> bool {
    let land = |i: f64| (held(c, i, bed, side) && !taken(c, middle(i), bed, side)).then(|| rise(c, middle(i)));
    kept(number(d), land) && !taken(c, d, bed, side)
}
/// The pieces between `a` and `z`.
pub fn pieces(c: &Course, a: f64, z: f64, bed: usize, side: f64) -> Vec<(f64, f64)> {
    let shown = |i: f64| {
        // A row goes on up to a wall of the tables that begins in the middle of a piece.
        let next = || held(c, i, bed, side) && [-1., 1.].into_iter().any(|way| stands(c, middle(i + way), bed, side));
        stands(c, middle(i), bed, side) || taken(c, middle(i), bed, side) && next()
    };
    let parts = |i: f64| {
        let (u, v) = (js::max(a, i * PIECE), js::min(z, (i + 1.) * PIECE));
        if v - u <= 1e-4 || !shown(i) {
            return vec![];
        }
        let d = (u + v) / 2.;
        free_of_tables(c, u, v, side, foot(c, d, bed, own_decks(c, d), side))
    };
    js::range(number(a), js::ceil(z / PIECE - 1e-9)).flat_map(parts).collect()
}

/// Whether such a wall, or one of the tables in its place, is drawn at `d` before the fence
/// `FENCE` outside of `x0`.
fn before_fence(c: &Course, d: f64, side: f64, x0: Axis) -> bool {
    /// The fence of another edge, beyond a siding or a ramp, is not behind this wall.
    const SAME: f64 = 0.3;
    let st = c.nearest(d);
    if c.tunnel(d) || !st.absent && js::abs(d - st.d) < platform_reach(c, st, d - st.d) {
        return false;
    }
    let apart = own_decks(c, d);
    let near = |bed: usize| js::abs(foot(c, d, bed, apart, side) - x0(d) - side * OFF) < SAME;
    let there = |bed: usize| stands(c, d, bed, side) || taken(c, d, bed, side) && held(c, number(d), bed, side);
    (0..if apart { 2 } else { 1 }).any(|bed| near(bed) && there(bed))
}
/// The parts of the wire fence between `a` and `z` that have no such wall before them.
pub fn clear_of(c: &Course, a: f64, z: f64, side: f64, x0: Axis) -> Vec<(f64, f64)> {
    if WEB_LOOK {
        return vec![(a, z)];
    }
    let mut out: Vec<(f64, f64)> = vec![];
    for i in js::range(number(a), js::ceil(z / PIECE - 1e-9)) {
        let (u, v) = (js::max(a, i * PIECE), js::min(z, (i + 1.) * PIECE));
        if v - u < 1e-4 || before_fence(c, (u + v) / 2., side, x0) {
            continue;
        }
        match out.last_mut() {
            Some(last) if u - last.1 < 0.01 => last.1 = v,
            _ => out.push((u, v)),
        }
    }
    out
}
/// Closes the fence that stands from `a` to `z` against the wall that begins or ends there: a
/// post at the end, and its rails turned in to the back of the wall.
pub fn close_fence(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) {
    /// Half the wall, and a little into it.
    const BACK: f64 = OFF + 0.15;
    if WEB_LOOK {
        return;
    }
    for (d, way) in [(a, -1.), (z, 1.)] {
        if !before_fence(&b.course, d + way * 0.05, side, x0) {
            continue;
        }
        let at = d - way * 0.035;
        b.box_(Mat::STEEL, at, x0(at) + side * FENCE, -0.52, 0.07, 2.11, 0.07, 0x767971);
        for y in [-0.44, 0.03, 0.48] {
            b.box_(Mat::STEEL, d + way * 0.05, x0(d) + side * (BACK + FENCE) / 2., y, FENCE - BACK + 0.035, 0.038, 0.032, 0x888782);
        }
    }
}

#[cfg(test)]
mod tests;

//! Where the plain retaining walls of `way.rs` stand, 2.83 m from the outer tracks. They hold
//! land that lies higher than 0.8 m below the rails. The web asks once for every box of 4 m, so
//! that they begin, end and climb in steps, and the wire fence runs on behind them. The app asks
//! in the same places whichever section is built, leaves out what would stand alone, and ends the
//! fence at the wall. Where a wall of the tables stands in the same place, it is the only one.
use super::cut_sides::{land_rise, own_sides};
use super::geometry::Batch;
use super::gwangun_verge::gwangun_cover;
use super::gyeongwon_yard::{spur_beside, yard_wall_beside};
use super::off_tracks::on_siding;
use super::geumjeong_links::level_with_line_one;
use super::other_lines::line_beside;
use super::road_rail::flat_at_level;
use super::sindap_bank::banked;
use super::stations::neighbour::road_beside;
use super::stations::pungsan::stone_cut;
use super::stations::sindun::{open_fields, walled_cut};
use super::turnout::{Axis, platform_reach};
use super::verge::{free_of_tables, in_tables};
use super::way::{gap_at, metro_deck, outer_axis};
use super::yard_joins::join_openings;
use crate::course::Course;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::seoul::map::l1::open_roads;
use crate::seoul::map::{dives, own_decks};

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
/// Over an underpass shorter than this the walls go on. An estimate: it is the length up to which
/// `rail_ground.rs` rests a deck on its two abutments alone.
const UNDERPASS: f64 = 18.;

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
        && !level_with_line_one(c, d, side, x)
        && !spur_beside(c, d, x)
        && !yard_wall_beside(c, d, x)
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
/// The bridge under the whole of piece `i`, if it is longer than an underpass.
fn bridge(c: &Course, i: f64) -> Option<(f64, f64)> {
    let under = |a: f64, z: f64| z - a >= UNDERPASS && a <= i * PIECE + 1e-6 && z >= (i + 1.) * PIECE - 1e-6;
    let deck = super::rail_ground::rail_decks(c).iter().find(|p| under(p.a, p.z)).map(|p| (p.a, p.z));
    deck.or_else(|| super::bridges::spans(c).iter().find(|p| under(p.a, p.b)).map(|p| (p.a, p.b)))
}
/// Whether nothing around piece `i` needs a wall. `land` is how high it lies at the pieces of the
/// same bridge that would have one. A slope that climbs past `LAND` keeps its walls as a whole,
/// because the terrain comes up to them.
fn low(i: f64, land: impl Fn(f64) -> Option<f64>) -> bool {
    [-1., 1.].iter().all(|way| {
        let mut k = i;
        while let Some(up) = land(k) {
            if up > LAND {
                return false;
            }
            k += way;
        }
        true
    })
}
/// Whether piece `i` would stand on the deck of a bridge, which has parapets of its own. The walls
/// begin again at the abutment.
fn on_bridge(c: &Course, i: f64) -> bool {
    let Some(own) = bridge(c, i) else { return false };
    let land = |k: f64| {
        let up = rise(c, middle(k));
        (up > -0.8 && own.0 <= k * PIECE + 1e-6 && own.1 >= (k + 1.) * PIECE - 1e-6).then_some(up)
    };
    low(i, land)
}
fn held(c: &Course, i: f64, bed: usize, side: f64) -> bool {
    let d = middle(i);
    let apart = own_decks(c, d);
    // 병점 남쪽에서 내려가는 서동탄 상행은 제 옹벽(byeongjeom_dive.rs) 사이를 달린다. 여기서 세우면 하행의 높이에 뜬다.
    (bed == 0 || apart && !dives(c, d))
        && rise(c, d) > -0.8
        && !(c.line.code.starts_with("K1") && c.nearest(d).stop.code == "139")
        && holds(c, d, side, foot(c, d, bed, apart, side))
        && !on_bridge(c, i)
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
/// `way.rs`가 난간이 있는 제 상판을 놓아 여기의 벽을 그리지 않는 다리(2, 3, 4, 7호선이 강을 건너는 다리)를 뺀 부분.
/// 벽은 상판의 끝에서 시작한다. 동호대교의 남쪽 끝에서는 땅이 상판 위에서부터 레일 높이로 올라온다.
fn off_metro(c: &Course, part: (f64, f64)) -> Vec<(f64, f64)> {
    let mut out = vec![part];
    for span in super::bridges::spans(c).iter().filter(|s| metro_deck(c, s.mid)) {
        let rest = |(u, v): (f64, f64)| [(u, js::min(v, span.a)), (js::max(u, span.b), v)];
        out = out.into_iter().flat_map(rest).filter(|(u, v)| v - u > 1e-4).collect();
    }
    out
}
/// Whether the piece at `d` is there.
pub fn stands(c: &Course, d: f64, bed: usize, side: f64) -> bool {
    !metro_deck(c, d) && in_row(c, d, bed, side)
}
/// 상판이 그 자리를 차지하는지는 보지 않는다. 상판 끝에 걸친 조각의 나머지도 줄에 든다.
fn in_row(c: &Course, d: f64, bed: usize, side: f64) -> bool {
    let land = |i: f64| (held(c, i, bed, side) && !taken(c, middle(i), bed, side)).then(|| rise(c, middle(i)));
    kept(number(d), land) && !taken(c, d, bed, side)
}
/// The pieces between `a` and `z`.
pub fn pieces(c: &Course, a: f64, z: f64, bed: usize, side: f64) -> Vec<(f64, f64)> {
    let shown = |i: f64| {
        // A row goes on up to a wall of the tables that begins in the middle of a piece.
        let next = || held(c, i, bed, side) && [-1., 1.].into_iter().any(|way| in_row(c, middle(i + way), bed, side));
        in_row(c, middle(i), bed, side) || taken(c, middle(i), bed, side) && next()
    };
    let parts = |i: f64| {
        let (u, v) = (js::max(a, i * PIECE), js::min(z, (i + 1.) * PIECE));
        if v - u <= 1e-4 || !shown(i) {
            return vec![];
        }
        let d = (u + v) / 2.;
        let free = free_of_tables(c, u, v, side, foot(c, d, bed, own_decks(c, d), side));
        free.into_iter().flat_map(|part| off_metro(c, part)).collect()
    };
    js::range(number(a), js::ceil(z / PIECE - 1e-9)).flat_map(parts).collect()
}

/// Whether such a wall, or one of the tables in its place, is drawn at `d` before the fence
/// `FENCE` outside of `x0`.
fn before_fence(c: &Course, d: f64, side: f64, x0: Axis) -> bool {
    /// The fence of another edge, beyond a siding or a ramp, is not behind this wall.
    const SAME: f64 = 0.3;
    let st = c.nearest(d);
    if c.tunnel(d) || metro_deck(c, d) || !st.absent && js::abs(d - st.d) < platform_reach(c, st, d - st.d) {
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
/// `clear_of`가 비우는 곳 가운데 땅이 레일보다 낮아 갓돌이 다리의 난간보다 낮은 부분. 표의 벽은 제 높이가 있으므로 뺀다.
pub fn low_walls(c: &Course, a: f64, z: f64, side: f64, x0: Axis) -> Vec<(f64, f64)> {
    if WEB_LOOK {
        return vec![];
    }
    let mut out: Vec<(f64, f64)> = vec![];
    for i in js::range(number(a), js::ceil(z / PIECE - 1e-9)) {
        let (u, v) = (js::max(a, i * PIECE), js::min(z, (i + 1.) * PIECE));
        let d = (u + v) / 2.;
        if v - u < 1e-4 || rise(c, d) >= 0. || !before_fence(c, d, side, x0) || in_tables(c, d, side, x0(d) + side * OFF) {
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
/// `line` is the place of the fence.
pub fn close_at(b: &Batch, a: f64, z: f64, side: f64, x0: Axis, line: Axis) {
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
        b.box_(Mat::STEEL, at, line(at), -0.52, 0.07, 2.11, 0.07, 0x767971);
        let out = (line(d) - x0(d)) * side;
        for y in [-0.44, 0.03, 0.48] {
            b.box_(Mat::STEEL, d + way * 0.05, x0(d) + side * (BACK + out) / 2., y, out - BACK + 0.035, 0.038, 0.032, 0x888782);
        }
    }
}

#[cfg(test)]
mod tests;

//! Lineside equipment on the ground: a concrete cable trough on the shoulder
//! of the ballast with a relay case at each signal, point machines, and the
//! stops at the ends of sidings. Which side carries the cables is an estimate;
//! it changes from one stretch between stations to the next.
use super::super::trackside_kr::{RAILING, TROUGH, Trackside, mesh};
use super::foot_room::{self, tables};
use super::*;
use crate::course::Course;
use crate::geom::Matrix4;
use crate::material::WEB_LOOK;
use crate::model::Range;
use crate::scene::ground_walls;
use crate::scene::lane_station::drawn_reach;
use crate::scene::other_lines::line_beside;
use crate::scene::rail_ground::{Axis, clear_of_stairs, rail_decks, shoulder_level};
use crate::scene::rail_signals::places::mast;
use crate::scene::verge::{Barrier, barriers, nearest_face};
use crate::scene::stations::neighbour::neighbour_roads;
use crate::scene::wayside::road_axes;
use crate::scene::way::beds;
use crate::scene::yongsan_north_yard::yongsan_north_axes;
use crate::seoul::trunk::on_trunk;
use crate::scene::wayside_plan::{BeaconKind, SignalRole, WaysidePlan, WaysideSite};

/// From the outermost track centre to the middle of the trough. The masts
/// stand inside of it and the shoulder ends at 3.06 m.
pub(super) const LINE: f64 = 2.84;
/// Level of the shoulder there, below the rail.
pub(super) const GROUND: f64 = -0.46;
/// Half the depth of the deepest thing there, the relay case.
const DEPTH: f64 = 0.33;
/// A wall whose foot ends below this leaves the trough alone, though its side walls begin there.
const TOP: f64 = -0.41;
/// No part comes nearer to any track centre. The structure gauge of the
/// national railway is 2.1 m on straight track; curves need a little more.
const GAUGE: f64 = 2.35;

/// Which side of a stretch has the cables, the same for both directions and for
/// every line over the same ground: the line that owns the rails tells it, also
/// where another one is just leaving them.
pub(super) fn cable_side(c: &Course, d: f64) -> f64 {
    let (mut line, mut at, turned) = match &c.track.lane {
        Some(lane) => (&*lane.course, lane.reference(d), -1.),
        None => (c, d, 1.),
    };
    while let Some((on, _)) = on_trunk(&line.track.trunks, at) {
        at = on.at(at);
        line = &*on.course;
    }
    let p = line.before(at);
    let q = line.stations.get(p.index + 1).unwrap_or(p);
    // Past Geumcheon-gu Office the shuttle keeps between the tracks of Line 1.
    let next = if line.line.code == "K1G" && p.stop.code == "P144" { "석수" } else { &*q.stop.name };
    let sum = |s: &str| s.bytes().fold(7u32, |n, b| n.wrapping_mul(31).wrapping_add(b.into()));
    let odd = (sum(&p.stop.name) ^ sum(next)).count_ones() % 2;
    let side = if odd == 1 { 1. } else { -1. };
    side * line.dir * turned * c.layout_sign(d)
}

/// Middle and half width of the wall that `way.rs` puts beside a cutting, from
/// the outermost track. It takes the place of the trough.
const WALL: [f64; 2] = [2.83, 0.23];
/// Whether that wall leaves no room at `x`. The conditions are those of `way.rs`,
/// which asks them in the middle of pieces of up to 4 m.
pub(crate) fn cut_wall(c: &Course, d: f64, x: f64) -> bool {
    const PIECE: f64 = 2.;
    let half = TROUGH / 2. + PIECE;
    [-half, -half / 2., 0., half / 2., half].iter().any(|o| {
        let d = d + o;
        if c.line.code.starts_with("K1") && c.nearest(d).stop.code == "139" || ground_walls::rise(c, d) <= -0.8 {
            return false;
        }
        beds(c, d).into_iter().enumerate().flat_map(|(bed, [l, r])| [(bed, -1., l - WALL[0]), (bed, 1., r + WALL[0])]).any(|(bed, side, wall)| {
            js::abs(wall - x) < WALL[1] + DEPTH
                && if WEB_LOOK { ground_walls::holds(c, d, side, wall) } else { ground_walls::stands(c, d, bed, side) }
        })
    })
}

/// Half the width of what stands on the shoulder.
pub(super) const WIDE: f64 = 0.21;
/// Whether the shoulder as drawn still carries a thing `off` from the outermost
/// track with its foot at `foot`. A lower road beside the bank makes it narrower.
fn carried(c: &Course, d: f64, side: f64, outer: Axis, off: f64, foot: f64) -> bool {
    /// More air than this under the outer edge shows.
    const AIR: f64 = 0.08;
    /// The shoulder is drawn in pieces of this length, straight in between.
    const PIECE: f64 = 2.5;
    let half = TROUGH / 2. + PIECE;
    shoulder_level(c, d - half, d + half, side, outer, off + WIDE) > foot - AIR && clear_of_stairs(c, d - TROUGH / 2., d + TROUGH / 2., side, outer, off + WIDE)
}

/// Whether nothing on rails, no platform, bridge, street or wall needs the place
/// `off` from the outermost track, and the shoulder reaches under it.
pub(super) fn free(b: &Batch, d: f64, side: f64, outer: Axis, off: f64, foot: f64) -> bool {
    let c = &*b.course;
    let x = outer(d) + side * off;
    let st = c.nearest(d);
    if c.tunnel(d) || js::abs(d - st.d) < drawn_reach(c, st, d - st.d) + 6. {
        return false;
    }
    if rail_decks(c).iter().any(|s| d > s.a - 3. && d < s.z + 3.) || cut_wall(c, d, x) {
        return false;
    }
    let near = |axis: f64| js::abs(axis - x) < GAUGE + DEPTH;
    [d - TROUGH / 2., d, d + TROUGH / 2.].iter().all(|d| {
        !road_axes(c, *d, true).into_iter().any(near)
            && !neighbour_roads(c, d - 0.1, d + 0.1).iter().any(|r| near(r.axis(c, *d)))
            // The yard north of Yongsan has more roads than the six of the bridge, which answer for it near the platforms.
            && !yongsan_north_axes(c, *d).into_iter().flatten().any(near)
            && b.streets.as_ref().is_none_or(|on| {
                let p = b.coord(*d, x, 0.);
                !on(p.x, p.z, 0.6)
            })
    }) && carried(c, d, side, outer, off, foot)
}

/// Whether a wall or a fence of the tables takes the room behind the trough between `a` and `z`.
fn walled(c: &Course, a: f64, z: f64, side: f64, outer: Axis) -> bool {
    /// From the middle of the box or of the pipe rail there to its back.
    const BACK: f64 = 0.25;
    let near = |r: &Barrier| {
        let d = js::max(a, js::min(z, (r.a + r.z) / 2.));
        side * (nearest_face(c, r, side, d) - outer(d)) < LINE + BEHIND + BACK
    };
    !WEB_LOOK && barriers(c, a, z).iter().any(|r| (r.side == 0. || r.side == side) && near(r))
}

/// Whether a line has concrete troughs along its banks. On the Gyeonggang Line
/// the stones end in the grass on both sides (y1SC3C0GhiI 1119, 2205-2217 and
/// 2460 s), so its cases and boxes stand there alone.
pub(crate) fn ducted(c: &Course) -> bool {
    #[cfg(test)]
    if super::super::BARE.get() {
        return true;
    }
    c.line.code != "Kh"
}

/// Where the lengths of the trough are counted from: the station that a train down the
/// line has passed last, also for one that runs up it.
fn grid(c: &Course, d: f64) -> f64 {
    let p = c.before(d);
    if c.dir > 0. { p.d } else { c.stations.get(p.index + 1).unwrap_or(p).d }
}

/// The shoulder on one `side` between `a` and `z`, beside the outermost track
/// there. False on the side without the cables, which keeps its plain drain.
pub(crate) fn shoulder(b: &Batch, a: f64, z: f64, side: f64, outer: Axis) -> bool {
    let c = &*b.course;
    #[cfg(test)]
    if super::super::BARE.get() {
        return false;
    }
    if side != cable_side(c, (a + z) / 2.) {
        return false;
    }
    let from = grid(c, (a + z) / 2.);
    let first = js::ceil((a - from) / TROUGH - 0.5);
    let mut d = from + (first + 0.5) * TROUGH;
    let walls = tables(c, a, z);
    while d < z {
        if d >= a && !overhangs(c, d, [a, z], side, outer) && free(b, d, side, outer, LINE, GROUND) {
            // A case takes the place of one length of the trough.
            let case = case_off(b, d, side, outer);
            let at = case.is_some();
            let kind = if at { Trackside::RelayCase } else { Trackside::Trough };
            let right = side * c.layout_sign(d);
            // Counted down the line from the station, and the lids lie that way or the other.
            let own = super::unlike::unit(c, (a + z) / 2., side, (d - from) * c.dir / TROUGH - 0.5);
            // The front of a case looks at the track.
            let about = if at { right > 0. } else { (c.dir < 0.) != super::unlike::swapped(own) };
            let turned = if about { js::PI } else { 0. };
            // The lids lie askew by 8 mm and more.
            let trough = || foot_room::fit(foot_room::reach(c, &walls, d, side, outer, TOP), 0.217);
            if let Some([off, deep]) = case.or_else(trough) {
                let line = |d: f64| outer(d) + side * off;
                let cased = at && super::lineside::cases(b, d, right, |d| along_line(b, d, &line, GROUND, turned, [a, z]));
                if !cased && (at || ducted(c)) {
                    let high = if at { super::unlike::height(own) } else { 1. };
                    let mut pose = along_line(b, d, &line, GROUND, turned, [a, z]);
                    pose.multiply(*Matrix4::new().make_scale(1., high, deep));
                    mesh(kind, Lod::Mid).stained(b, &pose, super::unlike::tone(own));
                }
            }
            // The coil between the rails is wired to a box behind the trough.
            if coil_box(b, d, side, outer) {
                let out = if right > 0. { js::PI } else { 0. };
                let line = |d: f64| outer(d) + side * (LINE + BEHIND);
                mesh(Trackside::JunctionBox, Lod::Mid).set(b, &along_line(b, d, &line, SLOPE, out, [a, z]));
            }
        }
        d += TROUGH;
    }
    guard(b, a, z, side, outer);
    true
}
/// From the trough to the box, on the slope that begins there.
pub(super) const BEHIND: f64 = 0.5;
pub(super) const SLOPE: f64 = -0.74;
/// Whether the length of the trough at `d` has the box of a coil behind it.
fn coil_box(b: &Batch, d: f64, side: f64, outer: Axis) -> bool {
    let c = &*b.course;
    coil_beside(b, d - TROUGH / 2., d + TROUGH / 2.)
        && carried(c, d, side, outer, LINE + BEHIND, SLOPE)
        && !walled(c, d - 0.5, d + 0.5, side, outer)
}
/// Where `shoulder` puts the cases and the boxes within `reach` of `d`: along the course and
/// across it.
pub(super) fn cabinets(b: &Batch, d: f64, side: f64, outer: Axis, reach: f64) -> Vec<[f64; 2]> {
    let c = &*b.course;
    if side != cable_side(c, d) {
        return vec![];
    }
    let from = grid(c, d);
    let mut at = from + (js::ceil((d - reach - from) / TROUGH - 0.5) + 0.5) * TROUGH;
    let mut out = vec![];
    while at < d + reach {
        let offs = [case_off(b, at, side, outer), coil_box(b, at, side, outer).then_some([LINE + BEHIND, 1.])];
        if offs.iter().any(Option::is_some) && free(b, at, side, outer, LINE, GROUND) {
            out.extend(offs.iter().flatten().map(|[off, _]| [at, outer(at) + side * off]));
        }
        at += TROUGH;
    }
    out
}

/// A pipe rail where the path beside the trough comes up to a bridge, over
/// the last `RUN` metres of the bank. The length is an estimate.
fn guard(b: &Batch, a: f64, z: f64, side: f64, outer: Axis) {
    const RUN: f64 = 12.;
    let c = &*b.course;
    for (end, way) in rail_decks(c).iter().flat_map(|s| [(s.a, -1.), (s.z, 1.)]) {
        for i in 0..(RUN / RAILING) as usize {
            let d = end + way * (3. + (i as f64 + 0.5) * RAILING);
            let line = |d: f64| outer(d) + side * (LINE + BEHIND);
            let half = RAILING / 2. + 0.1;
            if d >= a && d < z && free(b, d, side, outer, LINE + BEHIND, SLOPE) && !walled(c, d - half, d + half, side, outer) {
                mesh(Trackside::Railing, Lod::Mid).set(b, &along_line(b, d, &line, SLOPE, 0., [a, z]));
            }
        }
    }
}

/// A plate for a speed on its steel post. `foot` is below the rail.
pub(crate) fn speed_post(b: &Batch, d: f64, x: f64) -> bool {
    lettered(b, d, x, SPEED_FOOT, Trackside::SpeedPost)
}
/// The foot that keeps the plate as high as the older sign had it.
const SPEED_FOOT: f64 = -0.23;
/// A low concrete post with the figures of a curve, seen like the board.
pub(crate) fn curve_post(b: &Batch, d: f64, x: f64) -> bool {
    lettered(b, d, x, GROUND, Trackside::CurvePost)
}
fn lettered(b: &Batch, d: f64, x: f64, foot: f64, kind: Trackside) -> bool {
    #[cfg(test)]
    if super::super::BARE.get() {
        return false;
    }
    // The run of the track is +X, so a quarter turn has +Z look back at the train.
    mesh(kind, Lod::Mid).set(b, along_track(b, d, x, foot, 0.).multiply(*Matrix4::new().make_rotation_y(-js::PI / 2.)));
    true
}
pub(super) fn coil_in(c: &Course, a: f64, z: f64) -> bool {
    WaysidePlan::of(c).sites_in(a, z).iter().any(|s| matches!(s, WaysideSite::Beacon(b) if b.kind == BeaconKind::Ats && !b.reverse))
}
/// The same beside the track of `b`, where the coils can be those of a train of another line.
fn coil_beside(b: &Batch, a: f64, z: f64) -> bool {
    let coil = |s: &WaysideSite, turned: bool| matches!(s, WaysideSite::Beacon(b) if b.kind == BeaconKind::Ats && b.reverse == turned);
    any_site(b, a, z, coil)
}
/// Whether `wayside` has such a site between `a` and `z` of the track of `b`. `ask` is also
/// told whether the train runs against the distances of that track.
fn any_site(b: &Batch, a: f64, z: f64, ask: impl Fn(&WaysideSite, bool) -> bool) -> bool {
    let Some((train, home)) = &b.train else {
        return WaysidePlan::of(&b.course).sites_in(a, z).iter().any(|s| ask(s, false));
    };
    let [a, z] = home.back(a, z);
    WaysidePlan::of(train).sites_in(a, z).iter().any(|s| ask(s, home.mirrored()))
}
/// Whether the case of a signal takes the place of the length at `d`: the one the
/// signal is in or, where a mast has its concrete there, the next one on that side.
fn case_at(b: &Batch, d: f64) -> bool {
    /// The pair of `lineside` reaches this far past what `mast` asks.
    const PAIR: f64 = 0.3;
    let c = &*b.course;
    let held = |d: f64| mast(c, d - PAIR) || mast(c, d + PAIR);
    let half = TROUGH / 2.;
    if held(d) {
        return false;
    }
    let (before, after) = (d - TROUGH, d + TROUGH);
    signal_in(b, d - half, d + half)
        || held(before) && signal_in(b, before, before + half)
        || held(after) && signal_in(b, after - half, after)
}
/// How far from the outermost track the middle of the case at `d` stands, and its share of the
/// full depth. None where there is none. Before a wall the pair moves up to the track. The
/// relay case is too deep for that: its front stays, and its back ends before the wall.
fn case_off(b: &Batch, d: f64, side: f64, outer: Axis) -> Option<[f64; 2]> {
    /// Half the depth of the pair.
    const SLIM: f64 = 0.28;
    if !case_at(b, d) {
        return None;
    }
    let c = &*b.course;
    let room = foot_room::reach(c, &tables(c, d, d), d, side, outer, f64::NEG_INFINITY);
    if super::lineside::paired_at(b, d, side * c.layout_sign(d)) {
        let off = js::min(LINE, room - SLIM);
        return (off - SLIM >= GAUGE).then_some([off, 1.]);
    }
    foot_room::fit(room, DEPTH)
}
fn signal_in(b: &Batch, a: f64, z: f64) -> bool {
    any_site(b, a, z, |s, _| matches!(s, WaysideSite::Signal(h) if h.role != SignalRole::Circuit))
}

/// Whether the length of the trough at `d` reaches past the end of the shoulder between `a` and `z`, on to
/// the bed that two lines share. `flank` in `way.rs` asks for that bed in the middle of a piece, and lays no
/// shoulder along the whole of it.
fn overhangs(c: &Course, d: f64, [a, z]: [f64; 2], side: f64, outer: Axis) -> bool {
    let (end, way) = if d + TROUGH / 2. > z {
        (z, 1.)
    } else if d - TROUGH / 2. < a {
        (a, -1.)
    } else {
        return false;
    };
    // The next piece is at most a section of 60 m long.
    [1., 10., 20., 30.].iter().any(|on| line_beside(c, end + way * on, outer(end) + side * LINE))
}
/// `along_track` for a thing on the line `x`, which leaves the track where the outermost road turns off
/// from it. `x` holds between `a` and `z`.
fn along_line(b: &Batch, d: f64, x: Axis, y: f64, turned: f64, [a, z]: [f64; 2]) -> Matrix4 {
    /// Metres across for one along. Turnouts stay below it. More is a line that begins or ends.
    const STEEP: f64 = 0.2;
    let at = js::max(a, js::min(z, d));
    let (u, v) = (js::max(a, at - 0.5), js::min(z, at + 0.5));
    let bend = (x(v) - x(u)) / (v - u);
    aligned(b, d, x(d), if js::abs(bend) < STEEP { bend } else { 0. }, y, turned)
}
/// +X runs along the track and climbs with it, +Z points to its right.
pub(super) fn along_track(b: &Batch, d: f64, x: f64, y: f64, turned: f64) -> Matrix4 {
    aligned(b, d, x, 0., y, turned)
}
/// The same, `bend` metres to the right for each along the track.
fn aligned(b: &Batch, d: f64, x: f64, bend: f64, y: f64, turned: f64) -> Matrix4 {
    let [p, q] = [-0.5, 0.5].map(|s| b.coord(d + s, x + bend * s, y));
    let run = *q.clone().sub(p).normalize();
    let right = *Vector3::default().cross_vectors(run, v3(0., 1., 0.)).normalize();
    let up = *Vector3::default().cross_vectors(right, run);
    let middle = b.coord(d, x, y);
    let mut m = *Matrix4::new().make_basis(run, up, right);
    m.set_position(middle.x, middle.y, middle.z);
    m.multiply(*Matrix4::new().make_rotation_y(turned));
    m
}

/// The machine of a turnout beside the rail on `side` of the track at `x`.
/// False where the caller has to draw its own.
pub(crate) fn point_machine(b: &Batch, d: f64, x: f64, side: f64) -> bool {
    #[cfg(test)]
    if super::super::BARE.get() {
        return false;
    }
    // The model has the machine at +X of a train that comes along +Z.
    let mut pose = along_track(b, d, x, 0., 0.);
    let turn = if side * b.course.layout_sign(d) > 0. { -js::PI / 2. } else { js::PI / 2. };
    pose.multiply(*Matrix4::new().make_rotation_y(turn));
    banded(b, b.coord(d, x, 0.), Trackside::PointMachine, &pose);
    true
}

/// The stop at the end of a siding. `p` is on the rail head at the face of
/// the pads and `yaw` looks at the train.
pub(crate) fn siding_stop(b: &Batch, p: Vector3, yaw: f64) {
    let kind = [Trackside::BufferRail, Trackside::BufferConcrete, Trackside::BufferRail, Trackside::BufferHydraulic][seed(p) as usize % 4];
    banded(b, p, kind, Matrix4::new().make_rotation_y(yaw).set_position(p.x, p.y, p.z));
}

/// The full model nearby and the plain one at any distance beyond.
fn banded(b: &Batch, center: Vector3, kind: Trackside, pose: &Matrix4) {
    for (lod, near, far) in [(Lod::Near, 0., 25.), (Lod::Mid, 25., f64::INFINITY)] {
        let part = Batch::new(&b.course, &b.kit, "Lineside equipment");
        mesh(kind, lod).set(&part, pose);
        let mut model = part.finish();
        for draw in &mut model.draws {
            draw.range = Some(Range { center, near, far, hysteresis: 0. });
        }
        b.append(model);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::model::Shape;
    use crate::scene::way::track_section;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure, make_departure};
    use crate::seoul::trunk::Home;
    use std::sync::Arc;

    /// The sections of a stretch have the trough beside the Gyeongchun Line and
    /// none beside the Gyeonggang Line. Each stretch lies on a bank.
    #[test]
    fn the_gyeonggang_line_has_no_trough() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let trough = mesh(Trackside::Trough, Lod::Mid);
        for (line, there) in [("Kh", false), ("Kf", true)] {
            let (plan, tracks) = departure(&data, line, 0, 1., None, None);
            let c = Arc::new(Course::new(&plan.line, 1., &tracks));
            let kit = Surfaces::open();
            let mut banks = 0;
            let mut found = 0;
            for i in 0..(c.length / 60.) as usize {
                let [a, z] = [i, i + 1].map(|i| i as f64 * 60.);
                let b = Batch::new(&c, &kit, "");
                let side = cable_side(&c, (a + z) / 2.);
                let outer = |d: f64| crate::scene::way::outer_axis(&c, d, side);
                let clear = [a, (a + z) / 2., z].iter().all(|d| free(&b, *d, side, &outer, LINE, GROUND));
                if !clear || banks == 20 {
                    continue;
                }
                banks += 1;
                let model = track_section(&c, &kit, a, z).model;
                let units = model.draws.iter().filter(|d| matches!(&d.shape, Shape::Standard(shape) if trough.first(shape)));
                found += units.map(|d| d.instances.len()).sum::<usize>();
            }
            println!("{line}: {found} lengths in {banks} sections");
            assert!(banks > 0 && (found > 0) == there, "{line}");
        }
    }

    /// Nothing on the shoulder stands beside a platform as it is drawn, where a line with
    /// short trains calls at the long platforms of another. The things are those that the
    /// sections have, and the ends are those of the course that the station is built on.
    #[test]
    fn the_shoulder_is_clear_beside_the_platforms_that_are_drawn() {
        use super::super::super::form::Made;
        use super::super::super::lineside_kr::{self, Lineside};
        use super::super::shared_ground::courses;
        use crate::scene::lane_station::on_map;
        use crate::scene::turnout::{platform_end, platform_reach};
        use crate::scene::wayside::cross_section;
        const SECTION: f64 = 60.;
        /// Built to each side of a station.
        const AROUND: f64 = 420.;
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kinds: Vec<(String, Arc<Made>)> = [Trackside::Trough, Trackside::RelayCase, Trackside::JunctionBox, Trackside::Railing]
            .map(|k| (format!("{k:?}"), mesh(k, Lod::Mid)))
            .into_iter()
            .chain([Lineside::TallCase, Lineside::ShortCase].map(|k| (format!("{k:?}"), lineside_kr::mesh(k, Lod::Mid))))
            .collect();
        let (mut wrong, mut found) = (vec![], 0);
        for (line, names) in [
            ("Ki", &["일산", "풍산", "백마", "곡산", "대곡", "능곡"][..]),
            ("Kd", &["한대앞", "중앙", "고잔", "초지", "안산", "신길온천", "정왕", "오이도"][..]),
        ] {
            for c in [1., -1.].into_iter().flat_map(|dir| courses(&db, line, dir)) {
                let (dir, shared) = (c.dir, c.line.shared);
                let kit = Surfaces::open();
                let mut longer = 0;
                for name in names {
                    let st = c.stations.iter().find(|s| s.stop.name == *name && !s.absent);
                    let st = st.unwrap_or_else(|| panic!("{line} {dir:+} has no {name}"));
                    let stand = on_map(&c, st);
                    let (home, there) = stand.as_ref().map_or((&c, st), |s| (&s.home.course, &s.st));
                    let [a, z] = [-1., 1.].map(|side| platform_end(home, there, side));
                    let own = platform_reach(&c, st, -1.) + platform_reach(&c, st, 1.);
                    longer += usize::from(z - a > own + 5.);
                    let from = js::max(0., st.d - AROUND) / SECTION;
                    let to = js::min(c.length, st.d + AROUND) / SECTION;
                    for i in from as usize..to as usize {
                        let model = track_section(&c, &kit, i as f64 * SECTION, (i + 1) as f64 * SECTION).model;
                        for draw in &model.draws {
                            let Shape::Standard(shape) = &draw.shape else { continue };
                            let Some((kind, _)) = kinds.iter().find(|(_, made)| made.first(shape)) else { continue };
                            for at in &draw.instances {
                                let [x, z_] = [0, 2].map(|k| f64::from(at.columns[3][k]));
                                let off = |d: f64| js::hypot(&[home.frame(d).x - x, home.frame(d).z - z_]);
                                let near = (-60..=60).map(|k| there.d + f64::from(k) * 10.).min_by(|p, q| off(*p).total_cmp(&off(*q)));
                                let d = cross_section(home, x, z_, near.unwrap()).0;
                                found += 1;
                                // Half a length of the trough is 1.5 m.
                                if d > a - 2. && d < z + 2. {
                                    wrong.push(format!("{line} {dir:+} shared {shared} {name}: {kind} at {:+.1} m, platform {:+.1} to {:+.1} m", d - there.d, a - there.d, z - there.d));
                                }
                            }
                        }
                    }
                }
                println!("{line} {dir:+} shared {shared}: {longer} platforms longer than those of the line itself");
                // Without these the test would say nothing. Only on the shared map does the
                // line call at the platforms of another.
                if shared && longer == 0 {
                    wrong.push(format!("{line} {dir:+}: no platform is longer than those of the line itself"));
                }
            }
        }
        println!("{found} things on the shoulders");
        assert!(found > 0 && wrong.is_empty(), "{wrong:#?}");
    }

    /// No case stands in the concrete of a mast, and no signal goes without one.
    #[test]
    fn cases_keep_off_the_masts() {
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        for line in ["K1", "Kc", "Kf"] {
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let b = Batch::new(&c, &kit, "");
                let (mut cases, mut moved) = (0, 0);
                for n in 2..(c.length / TROUGH) as usize - 2 {
                    let d = (n as f64 + 0.5) * TROUGH;
                    if case_at(&b, d) {
                        cases += 1;
                        assert!(!mast(&c, d), "{line} {dir:+} {d}");
                    } else if signal_in(&b, d - TROUGH / 2., d + TROUGH / 2.) {
                        moved += 1;
                        assert!(case_at(&b, d - TROUGH) || case_at(&b, d + TROUGH), "{line} {dir:+} {d} has no case");
                    }
                }
                println!("{line} {dir:+}: {cases} cases, {moved} beside a mast");
                assert!(cases > 10 && moved < cases, "{line} {dir:+} {cases} {moved}");
            }
        }
    }

    /// The cases differ in height and in tone and are the same when a section is built again.
    /// They keep the width of the model and are never higher, so that they take no room from
    /// the trains and the masts and hide no more of a signal. Before a wall they are less deep.
    #[test]
    fn cases_are_not_all_alike_and_keep_their_room() {
        use crate::scene::rail_signals::places::sites;
        use crate::scene::rail_signals::{Kind, Mount};
        use std::collections::HashSet;
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let made = mesh(Trackside::RelayCase, Lod::Mid);
        let roof: f64 = GROUND + made.bounds()[1][1];
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { db.route("Kf").stops.len() - 1 };
            let (plan, tracks) = departure(&db, "Kf", start, dir, None, None);
            // Each time from a course of its own, as after a new start.
            let [first, again] = [0, 1].map(|_| {
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let kit = Surfaces::open();
                let plan = WaysidePlan::of(&c);
                let at = |s: &WaysideSite| if let WaysideSite::Signal(h) = s { Some((h.d / 60.0_f64) as usize) } else { None };
                let mut sections: Vec<usize> = plan.sites_in(0.0_f64, c.length).iter().filter_map(at).collect();
                sections.dedup();
                let mut found = vec![];
                for i in sections.into_iter().take(120) {
                    let [a, z] = [i, i + 1].map(|i| i as f64 * 60.0_f64);
                    for draw in &track_section(&c, &kit, a, z).model.draws {
                        if matches!(&draw.shape, Shape::Standard(shape) if made.first(shape)) {
                            found.extend(draw.instances.iter().map(|at| (at.columns, at.color)));
                        }
                    }
                }
                // The dwarf signals are lower than any case.
                let heads: Vec<_> =
                    sites(&c, 0.0_f64, c.length).into_iter().filter(|s| matches!(s.kind, Kind::Main { .. }) && s.mount != Mount::Ground).collect();
                assert!(!heads.is_empty());
                for s in &heads {
                    assert!(s.low > roof, "{dir:+} {:.0}: a lamp at {:.2} m, the roof of a case at {roof:.2} m", s.d, s.low);
                }
                found
            });
            assert!(first.len() > 10 && first == again, "{dir:+}: {} and {} cases", first.len(), again.len());
            let long = |v: [f32; 3]| f64::from(v[0]).hypot(f64::from(v[1])).hypot(f64::from(v[2]));
            let (mut low, mut tones) = (0_usize, HashSet::new());
            for (columns, color) in &first {
                let [wide, tall, deep] = [0, 1, 2].map(|k| long(columns[k]));
                // Before a wall the back is cut off, at most down to 0.25 of 0.66 m.
                assert!((wide - 1.0_f64).abs() < 1e-4_f64 && (0.378_f64..1.0001_f64).contains(&deep), "{wide} {deep}");
                assert!((0.8_f64..1.0001_f64).contains(&tall), "{tall}");
                low += usize::from(tall < 0.99_f64);
                tones.insert(color[0].to_bits());
            }
            println!("{dir:+}: {} cases, {low} low ones, {} tones", first.len(), tones.len());
            assert!(low > 0 && low < first.len() && tones.len() > 3, "{low} {}", tones.len());
        }
    }

    /// On the shared map the track is laid by the trunk and the signals are those of the
    /// train. Each signal over the rails of another course has a case, and each case that a
    /// section draws has a signal of the train.
    #[test]
    fn cases_stand_at_the_signals_of_the_train() {
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let made = mesh(Trackside::RelayCase, Lod::Mid);
        let (mut wrong, mut signals, mut drawn): (Vec<String>, usize, usize) = (vec![], 0, 0);
        // The stretch whose sections are built, in metres from the station.
        for (line, name) in [("K1S", "의정부"), ("K1D", "의정부"), ("K1G", ""), ("Kd", "중앙")] {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0.0_f64 { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = make_departure(&db, line, start, dir, None, None, true);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let plan = WaysidePlan::of(&c);
                let all: Vec<f64> = plan
                    .sites
                    .iter()
                    .filter_map(|s| if let WaysideSite::Signal(h) = s { (h.role != SignalRole::Circuit).then_some(h.d) } else { None })
                    .collect();
                for &d in &all {
                    let home = Home::of(&c, d, d, |_, _, _| true);
                    if Arc::ptr_eq(&home.course, &c) {
                        continue;
                    }
                    signals += 1;
                    let mut b = Batch::new(&home.course, &kit, "");
                    b.train = Some((c.clone(), home.clone()));
                    let at: f64 = home.reference(d);
                    let from: f64 = grid(&home.course, at);
                    let piece: f64 = from + (((at - from) / TROUGH).floor() + 0.5_f64) * TROUGH;
                    if ![-1.0_f64, 0.0_f64, 1.0_f64].iter().any(|n| case_at(&b, piece + n * TROUGH)) {
                        wrong.push(format!("{line} {dir:+} {d:.1}: a signal without a case"));
                    }
                }
                let Some(st) = c.stations.iter().find(|s| s.stop.name == name) else { continue };
                for i in -20..20 {
                    let [a, z] = [i, i + 1].map(|i| st.d + f64::from(i) * 60.0_f64);
                    if a < 0.0_f64 || z > c.length {
                        continue;
                    }
                    let model = track_section(&c, &kit, a, z).model;
                    for draw in &model.draws {
                        let Shape::Standard(shape) = &draw.shape else { continue };
                        if !made.first(shape) {
                            continue;
                        }
                        for at in &draw.instances {
                            let [x, y] = [0, 2].map(|k| f64::from(at.columns[3][k]));
                            let d: f64 = crate::scene::wayside::cross_section(&c, x, y, (a + z) / 2.0_f64).0;
                            drawn += 1;
                            // One length to the side of a mast, and half of one for the grid.
                            if !all.iter().any(|h| js::abs(h - d) < 1.5_f64 * TROUGH + 0.2_f64) {
                                wrong.push(format!("{line} {dir:+} {:+.1} m from {name}: a case without a signal", d - st.d));
                            }
                        }
                    }
                }
            }
        }
        println!("{signals} signals, {drawn} cases drawn");
        assert!(signals > 100 && drawn > 0 && wrong.is_empty(), "{signals} {drawn} {wrong:#?}");
    }
}

//! Lineside equipment on the ground: a concrete cable trough on the shoulder
//! of the ballast with a relay case at each signal, point machines, and the
//! stops at the ends of sidings. Which side carries the cables is an estimate;
//! it changes from one stretch between stations to the next.
use super::super::trackside_kr::{RAILING, TROUGH, Trackside, mesh};
use super::*;
use crate::course::Course;
use crate::geom::Matrix4;
use crate::model::Range;
use crate::scene::gwangun_verge::gwangun_cover;
use crate::scene::other_lines::line_beside;
use crate::scene::rail_ground::{Axis, rail_decks};
use crate::scene::sindap_bank::banked;
use crate::scene::stations::neighbour::{neighbour_roads, road_beside};
use crate::scene::stations::pungsan::stone_cut;
use crate::scene::stations::sindun::{open_fields, walled_cut};
use crate::scene::turnout::platform_reach;
use crate::scene::wayside::road_axes;
use crate::scene::verge::verge_land;
use crate::scene::way::beds;
use crate::scene::yard_joins::join_openings;
use crate::scene::wayside_plan::{BeaconKind, SignalRole, WaysidePlan, WaysideSite};

/// From the outermost track centre to the middle of the trough. The masts
/// stand inside of it and the shoulder ends at 3.06 m.
const LINE: f64 = 2.84;
/// Level of the shoulder there, below the rail.
const GROUND: f64 = -0.46;
/// Half the depth of the deepest thing there, the relay case.
const DEPTH: f64 = 0.33;
/// No part comes nearer to any track centre. The structure gauge of the
/// national railway is 2.1 m on straight track; curves need a little more.
const GAUGE: f64 = 2.35;

/// Which side of a stretch has the cables, the same for both directions.
fn cable_side(c: &Course, d: f64) -> f64 {
    let p = c.before(d);
    let q = c.stations.get(p.index + 1).unwrap_or(p);
    let sum = |s: &str| s.bytes().fold(7u32, |n, b| n.wrapping_mul(31).wrapping_add(b.into()));
    let odd = (sum(&p.stop.name) ^ sum(&q.stop.name)).count_ones() % 2;
    let side = if odd == 1 { 1. } else { -1. };
    side * c.dir * c.layout_sign(d)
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
        if c.surface_level(d) - c.frame(d).y <= -0.8
            || c.line.code.starts_with("K1") && c.nearest(d).stop.code == "139"
            || walled_cut(c, d).is_some()
            || open_fields(c, d)
            || stone_cut(c, d).is_some()
        {
            return false;
        }
        beds(c, d).into_iter().flat_map(|[l, r]| [(-1., l - WALL[0]), (1., r + WALL[0])]).any(|(side, wall)| {
            js::abs(wall - x) < WALL[1] + DEPTH
                && join_openings(c, d, d + 0.01, side).is_empty()
                && !gwangun_cover(c, d, side)
                && !banked(c, d, side)
                && !line_beside(c, d, wall)
                && road_beside(c, d, wall).is_none()
        })
    })
}

/// Whether nothing on rails, no platform, bridge, street or wall needs the place.
fn free(b: &Batch, d: f64, x: f64) -> bool {
    let c = &*b.course;
    let st = c.nearest(d);
    if c.tunnel(d) || js::abs(d - st.d) < platform_reach(c, st, d - st.d) + 6. {
        return false;
    }
    if rail_decks(c).iter().any(|s| d > s.a - 3. && d < s.z + 3.) || cut_wall(c, d, x) {
        return false;
    }
    let near = |axis: f64| js::abs(axis - x) < GAUGE + DEPTH;
    [d - TROUGH / 2., d, d + TROUGH / 2.].iter().all(|d| {
        !road_axes(c, *d, true).into_iter().any(near)
            && !neighbour_roads(c, d - 0.1, d + 0.1).iter().any(|r| near(r.axis(c, *d)))
            && b.streets.as_ref().is_none_or(|on| {
                let p = b.coord(*d, x, 0.);
                !on(p.x, p.z, 0.6)
            })
    })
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
    let from = c.before((a + z) / 2.).d;
    let first = js::ceil((a - from) / TROUGH - 0.5);
    let mut d = from + (first + 0.5) * TROUGH;
    while d < z {
        let x = outer(d) + side * LINE;
        if d >= a && free(b, d, x) {
            // A case takes the place of one length of the trough.
            let at = signal_in(c, d - TROUGH / 2., d + TROUGH / 2.);
            let kind = if at { Trackside::RelayCase } else { Trackside::Trough };
            let turned = if at && side * c.layout_sign(d) > 0. { js::PI } else { 0. };
            if !(at && super::lineside::cases(b, d, |d| along_track(b, d, x, GROUND, turned))) {
                mesh(kind, Lod::Mid).set(b, &along_track(b, d, x, GROUND, turned));
            }
            // The coil between the rails is wired to a box behind the trough.
            if coil_in(c, d - TROUGH / 2., d + TROUGH / 2.) {
                let out = if side * c.layout_sign(d) > 0. { js::PI } else { 0. };
                mesh(Trackside::JunctionBox, Lod::Mid).set(b, &along_track(b, d, x + side * BEHIND, SLOPE, out));
            }
        }
        d += TROUGH;
    }
    guard(b, a, z, side, outer);
    room(b, a, z, side, outer);
    super::yard::mast(b, a, z, side, outer);
    true
}
/// From the trough to the box, on the slope that begins there.
const BEHIND: f64 = 0.5;
const SLOPE: f64 = -0.74;

/// A pipe rail where the path beside the trough comes up to a bridge, over
/// the last `RUN` metres of the bank. The length is an estimate.
fn guard(b: &Batch, a: f64, z: f64, side: f64, outer: Axis) {
    const RUN: f64 = 12.;
    let c = &*b.course;
    for (end, way) in rail_decks(c).iter().flat_map(|s| [(s.a, -1.), (s.z, 1.)]) {
        for i in 0..(RUN / RAILING) as usize {
            let d = end + way * (3. + (i as f64 + 0.5) * RAILING);
            let x = outer(d) + side * (LINE + BEHIND);
            if d >= a && d < z && free(b, d, x) {
                mesh(Trackside::Railing, Lod::Mid).set(b, &along_track(b, d, x, SLOPE, 0.));
            }
        }
    }
}

/// The electrical room of a station, on level ground beyond the end of its
/// platforms. Left out where the map has no such place.
fn room(b: &Batch, a: f64, z: f64, side: f64, outer: Axis) {
    let c = &*b.course;
    let Some(land) = verge_land(c) else { return };
    let Some(ground) = land.ground.as_ref() else { return };
    let st = c.nearest((a + z) / 2.);
    let way = if (a + z) / 2. < st.d { -1. } else { 1. };
    let reach = platform_reach(c, st, way);
    if js::abs((a + z) / 2. - st.d) > reach + 25. + 84. + (z - a) {
        return;
    }
    for i in 0..8 {
        let d = st.d + way * (reach + 25. + i as f64 * 12.);
        let Some(site) = room_site(b, d, outer(d), side, &land, ground) else { continue };
        // Every chunk looks along the same places and only one builds it.
        if d >= a && d < z {
            let yaw = if side * c.layout_sign(d) > 0. { js::PI } else { 0. };
            let mut pose = along_track(b, d, outer(d) + side * OUT, 0., yaw);
            pose.set_position(site.x, site.y, site.z);
            mesh(Trackside::PowerRoom, Lod::Mid).set(b, &pose);
        }
        return;
    }
}
/// From the outermost track to the middle of the room.
const OUT: f64 = 8.5;
type Ground = Box<dyn Fn(f64, f64) -> f64 + Send + Sync>;
fn room_site(b: &Batch, d: f64, outer: f64, side: f64, land: &crate::scene::verge::VergeLand, ground: &Ground) -> Option<Vector3> {
    let c = &*b.course;
    if c.tunnel(d) || rail_decks(c).iter().any(|s| d > s.a - 12. && d < s.z + 12.) {
        return None;
    }
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for u in [-3.2, 0., 3.2] {
        for v in [-2.2, 0., 2.2] {
            let x = outer + side * (OUT + v);
            let near = |axis: f64| js::abs(axis - x) < GAUGE + 1.;
            if road_axes(c, d + u, true).into_iter().any(near) || neighbour_roads(c, d + u - 0.1, d + u + 0.1).iter().any(|r| near(r.axis(c, d + u))) {
                return None;
            }
            let p = b.coord(d + u, x, 0.);
            let taken = !(land.planting_clear)(p.x, p.z, 1.)
                || land.street.as_ref().is_some_and(|on| on(p.x, p.z))
                || land.yard.as_ref().is_some_and(|on| on(p.x, p.z))
                || land.water.as_ref().is_some_and(|on| on(p.x, p.z))
                || land.roof_at.as_ref().is_some_and(|at| at(p.x, p.z) != f64::NEG_INFINITY)
                || b.streets.as_ref().is_some_and(|on| on(p.x, p.z, 0.6));
            if taken {
                return None;
            }
            let y = ground(p.x, p.z);
            (low, high) = (js::min(low, y), js::max(high, y));
        }
    }
    let p = b.coord(d, outer + side * OUT, 0.);
    // The plinth is 0.3 m high, and the bank must not have buried the place.
    (high - low < 0.28 && js::abs(high - p.y) < 1.5).then(|| v3(p.x, low, p.z))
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
fn coil_in(c: &Course, a: f64, z: f64) -> bool {
    WaysidePlan::of(c).sites_in(a, z).iter().any(|s| matches!(s, WaysideSite::Beacon(b) if b.kind == BeaconKind::Ats && !b.reverse))
}
fn signal_in(c: &Course, a: f64, z: f64) -> bool {
    WaysidePlan::of(c).sites_in(a, z).iter().any(|s| matches!(s, WaysideSite::Signal(h) if h.role != SignalRole::Circuit))
}

/// +X runs along the track and climbs with it, +Z points to its right.
fn along_track(b: &Batch, d: f64, x: f64, y: f64, turned: f64) -> Matrix4 {
    let [p, q] = [-0.5, 0.5].map(|s| b.coord(d + s, x, y));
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

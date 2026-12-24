//! src/seoul/turnouts.ts
//!
//! The turnouts the train runs over, read from the roads the scene draws.
//! Nothing here is a survey of switch numbers.
use crate::course::Course;
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::scene::gaehwa::scissors_axes;
use crate::scene::geumjeong::geumjeong_through;
use crate::scene::hanyang_yard::{hanyang_outer, hanyang_side};
use crate::scene::incheon_terminal::incheon_start;
use crate::scene::oryu_yard::oryu_axes;
use crate::scene::stations::everline_yard::everline_axes;
use crate::scene::tunnel_links::link_axes;
use crate::scene::turnout::{platform_reach, rail_centre};
use crate::scene::verge::verge_land;
use crate::scene::way::depot_lead;
use crate::scene::wayside::road_axes;
use crate::scene::yard_joins::{Join, join_offset, joins_between};
use crate::scene::yongsan_north_yard::yongsan_north_roads;
use crate::seoul::seongsu::yard_cell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turnout {
    /// Distance along the course of the tip of the blades.
    pub toe: f64,
    /// And of the crossing.
    pub frog: f64,
    /// The other road lies on this side of travel in the layout.
    pub side: f64,
    /// 1 or -1 when the train takes the curved road to the left or right.
    pub turn: f64,
    /// Cotangent of the angle of the crossing.
    pub number: f64,
}

// Offsets of the roads beside the player's. Some are drawn by modules of their
// own: the loops at Hanyang Univ. at Ansan, the yards at Oryu-dong and
// Seongsu, the points outside Gaehwa, the through tracks at Geumjeong, the
// crossovers of the EverLine and the sidings which come from the map. Those are only drawn in part. `whole` asks
// for all of their length.
fn axes(c: &Course, joins: &[Join], d: f64, whole: bool) -> Vec<f64> {
    let mut out = yongsan_north_roads(c, d).unwrap_or_else(|| road_axes(c, d, false));
    let side = hanyang_side(c, d, -1.);
    if side != 0. {
        out.push(hanyang_outer(c, d) - side);
    }
    out.extend(oryu_axes(c, d));
    out.extend(scissors_axes(c, d));
    out.extend(depot_lead(c, d));
    out.extend(geumjeong_through(c, d).into_iter().flatten());
    everline_axes(c, d, &mut out);
    seongsu_links(c, d, &mut out);
    out.extend(link_axes(c, d));
    if joins.is_empty() {
        return out;
    }
    // way.ts lays the mapped sidings in the open, clear of the platforms and
    // of the terminal at Incheon.
    let st = c.nearest(d);
    let terminal = || incheon_start(c).is_some_and(|start| (d - start) * c.dir >= 0.);
    if whole || !c.tunnel(d) && !terminal() && (st.absent || (d - st.d).abs() >= platform_reach(c, st, d - st.d)) {
        for j in joins {
            let (from, to) = (j.points[0][0], j.points[j.points.len() - 1][0]);
            // Some come from another level and meet the running road beyond.
            if d >= from && d <= to && mix(j.rise[0], j.rise[1], smoothstep(from, to, d)).abs() < 0.4 {
                out.push(join_offset(j, d));
            }
        }
    }
    out
}
// The crossovers east of Seongsu are laid in world coordinates.
fn seongsu_links(c: &Course, d: f64, out: &mut Vec<f64>) {
    let Some(cell) = yard_cell(c, d, d + 0.01) else { return };
    let Some(yard) = &cell.yard else { return };
    let p = c.frame(d);
    let row = (d - cell.start) * cell.sign / 5.;
    for link in &yard.links {
        let i = link.i as f64;
        let n = (row - i).floor();
        let t = row - i - n;
        if n < 0. || n + 1. >= link.path.len() as f64 {
            continue;
        }
        let ([x, _, z, _], [u, _, v, _]) = (link.path[n as usize], link.path[n as usize + 1]);
        out.push(((mix(z, v, t) - p.z) * p.dx - (mix(x, u, t) - p.x) * p.dz) * c.layout_sign(d));
    }
}

const STEP: f64 = 2.;
/// The visible tip of a blade opens this far (see `switch_geometry`).
const BLADE: f64 = 0.069;

/// Other roads on one side, nearest first. One on the same rails is no other.
type Roads = Vec<f64>;
fn beside(axes: &[f64], side: f64) -> Roads {
    let mut out: Roads = axes.iter().map(|x| x * side).filter(|x| *x > 0.0005).collect();
    js::sort_by(&mut out, |p, q| p - q);
    out
}
fn nearest(list: &[f64], x: f64) -> f64 {
    list.iter().fold(f64::INFINITY, |p, q| if (q - x).abs() < (p - x).abs() { *q } else { p })
}
fn find(c: &Course, a: f64, z: f64) -> Vec<Turnout> {
    let mut out = vec![];
    let gauge = 2. * rail_centre(c.line.train.gauge);
    let joins = joins_between(c, a - 130., z + 130.);
    let at = |d: f64, side: f64, whole: bool| beside(&axes(c, &joins, d, whole), side);
    let both = |d: f64| {
        let axes = axes(c, &joins, d, false);
        [beside(&axes, -1.), beside(&axes, 1.)]
    };
    let within = |list: &[f64]| list.iter().rfind(|x| **x < gauge).copied().unwrap_or(f64::NEG_INFINITY);
    let beyond = |list: &[f64]| list.iter().find(|x| **x >= gauge).copied().unwrap_or(f64::INFINITY);
    // How many are about to pass the point where the rails cross.
    let count = |list: &[f64], least: f64| list.iter().filter(|x| **x > least && **x < gauge).count();
    let mut last = both(a);
    let mut d = a + STEP;
    while d <= z {
        let now = both(d);
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            let (p, q) = (&last[i], &now[i]);
            // One road can come in while another goes on to its blade.
            let least = if count(p, 0.7) == count(q, 0.7) { 0.35 } else { 0.7 };
            let (n, m) = (count(p, least), count(q, least));
            let opens = if n > m && beyond(q) - within(p) < 1. {
                1.
            } else if n < m && beyond(p) - within(q) < 1. {
                -1.
            } else {
                continue;
            };
            let (mut from, mut to) = if opens > 0. { (d - STEP, d) } else { (d, d - STEP) };
            for _ in 0..16 {
                let mid = (from + to) / 2.;
                if count(&at(mid, side, false), least) >= n.max(m) {
                    from = mid;
                } else {
                    to = mid;
                }
            }
            let frog = (from + to) / 2.;
            // Follow the same road back to where its blade meets the stock rail,
            // which can be under a platform. Where it runs into a third road that
            // opens again, their meeting is the nearest it comes.
            let (mut toe, mut gap, mut pace) = (frog, gauge, 0.);
            while gap >= BLADE && (frog - toe) * opens < 120. {
                let next = nearest(&at(toe - opens, side, true), gap - pace);
                if (next - gap + pace).abs() > 0.6 || gap <= 0.7 && next > gap {
                    break;
                }
                pace = gap - next;
                toe -= opens;
                gap = next;
            }
            if gap > 0.7 || toe == frog {
                continue;
            }
            let slope = (nearest(&at(frog + opens, side, false), gauge) - nearest(&at(frog - opens, side, false), gauge)).abs() / 2.;
            // The road that turns away from the other one takes the curve.
            let bend = c.frame(js::max(toe, frog)).yaw - c.frame(js::min(toe, frog)).yaw;
            let away = side * c.layout_sign(frog) * opens;
            let turn = if bend * away > slope / 2. { bend.signum() } else { 0. };
            out.push(Turnout { toe, frog, side, turn, number: js::min(18., js::max(8., 1. / slope)) });
        }
        last = now;
        d += STEP;
    }
    out
}

const LENGTH: f64 = 500.;
#[derive(Default)]
struct Known {
    land: bool,
    parts: HashMap<i64, Arc<Vec<Turnout>>>,
}
#[derive(Default)]
struct Cache(Mutex<Known>);

/// Turnouts on the player's road with a part between a and z, in order.
pub fn turnouts_between(c: &Course, a: f64, z: f64) -> Vec<Turnout> {
    // Rubber tyres and the maglev have none that a wheel would hit.
    if !c.line.code.starts_with('K') || matches!(c.line.train.code.as_str(), "Kj" | "Kn" | "Kp") {
        return vec![];
    }
    // The mapped sidings are only known once the land is there.
    let land = verge_land(c).is_some_and(|l| l.joins.is_some());
    let mut known = c.memo.peek(Cache::default).0.lock().unwrap();
    if known.land != land {
        *known = Known { land, ..Known::default() };
    }
    let mut out = vec![];
    let mut i = js::max(0., ((a - 130.) / LENGTH).floor());
    while i * LENGTH <= z + 130. && i * LENGTH < c.length {
        let part = known.parts.entry(i as i64).or_insert_with(|| Arc::new(find(c, i * LENGTH, (i + 1.) * LENGTH)));
        out.extend(part.iter().filter(|t| js::max(t.toe, t.frog) >= a && js::min(t.toe, t.frog) <= z));
        i += 1.;
    }
    out
}

#[cfg(test)]
pub(crate) fn rows(list: &[Turnout]) -> Vec<f64> {
    list.iter().flat_map(|t| [t.toe, t.frog, t.side, t.turn, t.number]).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check, course, joined};

    #[test]
    fn same_as_web() {
        check("seoul/turnouts", |_, input| {
            let c = if input["roads"].some().is_some() { joined(input) } else { course(input) };
            Value::F64(rows(&turnouts_between(&c, 0., c.length)))
        });
    }
}

//! Signals of the roads of a station by the rules. A starting signal stands left of
//! its road beyond the platform and before the points where the road meets another.
//! A road without trains has a shunting signal there. Where the road parts, a route
//! indicator hangs under the starting signal. It stays dark like the signal.
use super::table::{Road, SAME, Use, roads};
use super::{Placed, all_heads, fit, free, level, plan_head, rails, top, width};
use crate::course::{Course, Platform};
use crate::js;
use crate::scene::off_tracks::touches;
use crate::scene::oryu_yard::oryu_axes;
use crate::scene::rail_signals::models::layout::ROUND;
use crate::scene::rail_signals::{Kind, Mount, Plate, Site, Watch};
use crate::scene::turnout::platform_end;
use crate::scene::wayside::road_axes;

const STEP: f64 = 2.;
/// First cross section beyond the platform, and how far the roads are followed.
const FIRST: f64 = 4.;
const REACH: f64 = 420.;
/// Trains on two roads closer than this touch.
const FOUL: f64 = 3.55;
/// A road that turns up this close has just left at a facing point. It is `OPEN`
/// apart 2 to 7 m beyond the blades, and that much further back the head stands.
const PARTED: f64 = 1.;
const OPEN: f64 = 0.02;
const BLADES: usize = 4;
/// Shunting signals stand 12 m before the blades, so some sections more. Est.
const SHUNT: usize = 2;
/// The signals of the block plan stand 26 m beyond the platform.
const USUAL: usize = 11;
/// So many sections farther out are tried before those nearer to the platform.
const MORE: usize = 24;
/// As all heads have in the photographs whose lamps could be counted, at Sangbong,
/// Hoegi, Gwangundae and Cheongnyangni.
const LAMPS: u8 = 3;
/// Lowest lamp of the narrow heads that stand on the ground between two roads.
const LOW: f64 = 0.3;

struct Section {
    d: f64,
    own: Vec<f64>,
    all: Vec<f64>,
}
/// A road followed away from the platform.
struct Trace {
    x: Vec<f64>,
    /// Where another road comes too close, and that road.
    meets: Option<[f64; 2]>,
    /// Whether that is a facing point, where the road has more than one way.
    parts: bool,
}
fn follow(road: &Road, sections: &[Section]) -> Trace {
    let mut x: Vec<f64> = vec![];
    let mut last = road.x;
    let mut split: Option<usize> = None;
    for s in sections {
        let Some(at) = s.own.iter().copied().min_by(|a, b| (a - last).abs().total_cmp(&(b - last).abs())) else { break };
        if (at - last).abs() > 0.9 {
            break;
        }
        let near = s.own.iter().copied().filter(|o| (SAME..FOUL).contains(&(o - at).abs())).min_by(|a, b| (a - at).abs().total_cmp(&(b - at).abs()));
        if let Some(other) = near {
            let parts = !x.is_empty() && (other - at).abs() < PARTED;
            if parts {
                x.truncate(split.unwrap_or(x.len()).saturating_sub(BLADES));
            }
            return Trace { x, meets: Some([s.d, other]), parts };
        }
        let opening = s.own.iter().any(|o| (OPEN..SAME).contains(&(o - at).abs()));
        split = if opening { split.or(Some(x.len())) } else { None };
        x.push(at);
        last = at;
    }
    Trace { x, meets: None, parts: false }
}

pub(super) fn station(c: &Course, st: &Platform, posts: &[[f64; 2]]) -> Vec<Placed> {
    let mut out: Vec<Placed> = vec![];
    let ends = [0, c.stations.len() - 1];
    for side in [-1., 1.] {
        // Nothing starts towards the buffer stops of a terminal.
        if st.index == ends[(side > 0.) as usize] {
            continue;
        }
        let terminal = st.index == ends[(side < 0.) as usize];
        let start = platform_end(c, st, side) + side * FIRST;
        let sections: Vec<Section> = js::upto(0., REACH, STEP)
            .map(|k| start + side * k)
            .take_while(|d| (0. ..c.length).contains(d) && !c.tunnel(*d))
            .map(|d| Section { d, own: [road_axes(c, d, true), oryu_axes(c, d)].concat(), all: rails(c, d) })
            .collect();
        let roads = roads(c, st, start);
        // Where it was seen, the signals of all roads stand near one cross section.
        let usual = super::table::starting(c, st, side).map_or(USUAL, |u| ((u - (start - st.d) * side) / STEP).max(0.) as usize);
        // What was seen on the post of a road here, and whether that has a shunting signal.
        let seen = |main: bool| super::table::post(&c.line.code, &st.stop.name, side * c.dir, main);
        let shunts = |main: bool| seen(main).is_some_and(|p| p.shunt);
        for road in roads.iter().filter(|r| r.used != Use::Other) {
            let trace = follow(road, &sections);
            let starts = match road.used {
                Use::Run(way) => terminal || way == side,
                Use::Both => true,
                _ => false,
            };
            // The ways of these roads are not counted, so there are no letters.
            let shown = seen(road.main).and_then(|p| p.route).filter(|k| *k == Kind::RouteArrows).unwrap_or(Kind::RouteRows);
            // The number of a road with a low shunting signal beside its starting signal.
            let low_one = super::table::beside(&c.line.code, &st.stop.name, side * c.dir, road.used == Use::Run(side)).filter(|_| road.main && starts);
            let number = road.number.or(low_one);
            // Nor is there an indicator where the photographs show the post without one.
            let bare = low_one.is_some() || seen(road.main).is_some_and(|p| p.route.is_none());
            let running = |[d, x]: [f64; 2]| super::table::roads(c, st, d).iter().any(|r| r.used != Use::Yard && (r.x - x).abs() < SAME);
            let n = trace.x.len();
            // The first of these that finds room, the last word for a route indicator.
            let (forms, order): (Vec<(Kind, Mount, f64, bool)>, Vec<usize>) = if starts {
                let order = (usual..n.min(usual + MORE)).chain((0..n.min(usual)).rev()).collect();
                // The post at Daegok comes from the other line. This one is for maps without it.
                let known = shunts(road.main);
                let main = Kind::Main { lamps: seen(road.main).map_or(LAMPS, |p| p.lamps) };
                let tall = |ways: bool| (main, Mount::Post, if road.main || known { plan_head::MAIN } else { plan_head::LOOP }, ways);
                let forms = (trace.parts && !bare).then(|| tall(true)).into_iter().chain([tall(false), (main, Mount::Ground, LOW, false)]);
                (forms.collect(), order)
            } else if let (Use::Yard, Some(other)) = (road.used, trace.meets)
                && !shunts(false)
            {
                // Towards a road with trains a signal, within the yard only a marker.
                let route = running(other);
                let mount = if route { Mount::Post } else { Mount::Ground };
                let form = (Kind::Shunt { low: !route, route }, mount, if route { 1. } else { 0.725 }, false);
                let n = if trace.parts { n.saturating_sub(SHUNT) } else { n };
                (vec![form], (0..n).rev().take(20).collect())
            } else {
                continue;
            };
            let tries = || forms.iter().flat_map(|form| order.iter().map(move |i| (*form, *i)));
            // 그려지는 측선의 열차에 닿지 않는 자리를 모두 본 뒤에야 닿는 자리를 본다.
            let find = |strict: bool| tries().find_map(|((kind, mount, low, ways), i)| {
                let (s, axis) = (&sections[i], trace.x[i]);
                // Room for a sign of 0.50 m, as in the specification of `plate`.
                let half = js::max(width(kind, mount), if starts && number.is_some() { 0.255 } else { 0. });
                let half = if ways { js::max(half, ROUND + 0.005) } else { half };
                let x = fit(c, s.d, axis, side, half, top(kind, mount, low), &s.all)?;
                let clear = free(c, s.d, x, posts) && !out.iter().any(|p| (p.site.d - s.d).abs() < 1.2 && (p.site.x - x).abs() < 0.9);
                (clear && !(strict && touches(c, s.d, x, half))).then_some((kind, mount, low, ways, i, x))
            });
            let place = find(true).or_else(|| find(false));
            let Some((kind, mount, low, ways, i, x)) = place else { continue };
            let (d, axis) = (sections[i].d, trace.x[i]);
            let up = level(c, d, axis);
            let plate = number.filter(|_| starts).map(|n| Plate { text: n.to_string(), dark: true });
            let ladder = seen(road.main).map_or(-1., |p| p.ladder);
            let mut site = Site { d, x, dir: side, kind, mount, base: up - 0.27, low: up + low, top: 0., ladder, plate, control: Watch::Rest };
            // The number of the road goes below it. `build` looks for it right after its signal.
            let under = ways.then(|| {
                let low = up + plan_head::hang(low, &[shown])[0];
                Site { kind: shown, mount: Mount::Shared, low, plate: site.plate.take(), ..site.clone() }
            });
            let below = (starts && mount == Mount::Post && shunts(road.main)).then(|| {
                let kind = Kind::Shunt { low: false, route: false };
                Site { kind, mount: Mount::Shared, low: up + plan_head::shunt(low), plate: None, ..site.clone() }
            });
            // By itself a few metres before the post, on the same side. Est.
            let before = low_one.and_then(|_| {
                let heads = all_heads(c);
                let (kind, mount, low) = (Kind::Shunt { low: true, route: false }, Mount::Ground, 0.725);
                (1..=6).filter_map(|k| i.checked_sub(k)).find_map(|j| {
                    let (s, axis) = (&sections[j], trace.x[j]);
                    let x = fit(c, s.d, axis, side, width(kind, mount), top(kind, mount, low), &s.all)?;
                    let up = level(c, s.d, axis);
                    let site = Site { d: s.d, x, kind, mount, base: up - 0.27, low: up + low, plate: None, ..site.clone() };
                    // Not beyond the post that the block plan has on the road. 거리표나 곡선표는 그 앞이든 뒤든 상관없고,
                    // 기둥이 겹치는지만 `free`가 본다.
                    let after = heads.iter().any(|p| (p[1] - x).abs() < 0.6 && (-13. ..0.).contains(&((p[0] - s.d) * side)));
                    (!after && free(c, s.d, x, posts)).then_some(Placed { site, road: axis, straight: None })
                })
            });
            out.extend([Some(site), under, below].into_iter().flatten().map(|site| Placed { site, road: axis, straight: None }));
            out.extend(before);
        }
    }
    out
}

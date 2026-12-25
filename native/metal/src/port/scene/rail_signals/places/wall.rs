//! The walls of the tunnels that signals hang on. The signal keeps its post where a road
//! lies between it and the wall, and where the two roads run one above the other.
use super::korail;
use crate::course::Course;
use crate::js;
use crate::material::WEB_LOOK;
use crate::scene::mountain_tunnel::{mountain_section, vault_reach};
use crate::scene::nine_loop::loop_width;
use crate::scene::rail_signals::plan_head::other_operator;
use crate::scene::seoul_tunnel::shared_arch;
use crate::scene::stations::neighbour::neighbour_roads;
use crate::scene::way::{far_siding_at, gap_at, is_tube, proportions, siding_at};
use crate::scene::wayside::road_axes;
use crate::scene::wayside_plan::{Control, Signal, SignalRole};
use crate::seoul::track_spacing::shared_route;

#[cfg(all(test, feature = "app-look"))]
mod tests;

/// Every road in the same tunnel. Other lines pass over or under it.
fn roads(c: &Course, d: f64) -> Vec<f64> {
    let mut out = road_axes(c, d, true);
    if c.line.shared {
        let level = neighbour_roads(c, d - 0.1, d + 0.1).into_iter().filter(|r| r.rise(c, d).abs() < 4.);
        out.extend(level.map(|r| r.axis(c, d)));
    }
    out
}
/// Where the wall to the left of a driver is at the height `y`, across the course.
pub(crate) fn wall(c: &Course, d: f64, reverse: bool, y: f64) -> Option<f64> {
    if !korail(c) || !c.tunnel(d) || other_operator(c, d) || c.nearest(d).layout.as_deref() == Some("stacked") {
        return None;
    }
    let (dim, gap) = (proportions(c), gap_at(c, d));
    // Both ways share the only road of a single section.
    let axis = if reverse && !shared_route(c, d, 0.) { gap } else { 0. };
    let s = if reverse { 1. } else { -1. };
    let reach = if is_tube(c, d) {
        js::sqrt(js::max(0., js::pow(dim.tube_r, 2.) - js::pow(y - dim.cy, 2.)))
    } else {
        // A road outside of the running one moves the wall away.
        let beyond = if reverse { far_siding_at(c, d) - gap } else { -siding_at(c, d) };
        if beyond > 0.04 || loop_width(c, d).abs() > 0.01 {
            return None;
        }
        if mountain_section(c, d) {
            vault_reach(gap, y)
        } else if shared_arch(c, d) {
            return None;
        } else {
            // The outer walls are the same where the roads differ in level.
            dim.side
        }
    };
    // Nothing reaches over the road of another line.
    let crossed = |x: &f64| (0.5..reach + 1.7).contains(&((x - axis) * s));
    (!roads(c, d).iter().any(crossed)).then_some(axis + s * reach)
}
/// The wall that holds a signal of the block plan whose lamps are around the height `y`.
/// 철도건설공사 전문시방서 (신호편, 2017.7) has brackets there and no posts.
pub(crate) fn holds(c: &Course, h: &Signal, y: f64) -> Option<f64> {
    let ours = matches!(h.control, Control::Ats | Control::Atp) && !matches!(h.role, SignalRole::Circuit | SignalRole::Route);
    if WEB_LOOK || !ours { None } else { wall(c, h.d, h.reverse, y) }
}

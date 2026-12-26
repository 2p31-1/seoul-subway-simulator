//! What the heads of `places` show. The indication of the signal itself comes from
//! `signal_traffic.rs`, so nothing here can differ from the lamps of `wayside.rs`.
use super::{Bulb, Display, Kind, Site, Watch, places};
use crate::geom::{Color, rgb};
use crate::scene::signal_traffic::{Aspect, SignalState, aspect_on, gyeongin_road};
use crate::scene::wayside_plan::{WaysidePlan, WaysideSite};

const AMBER: Color = rgb(3.45, 1.3, 0.036);
const GREEN: Color = rgb(0.014, 2.75, 0.29);
const RED: Color = rgb(3.54, 0.037, 0.012);
const WHITE: Color = rgb(2.25, 2.45, 2.53);
/// Shunting signals proceed with a blue lamp. Relative tint for readability.
const BLUE: Color = rgb(0.03, 0.55, 3.1);

/// The indication of the block plan's signal at `at`, if there is one.
fn aspect(site: &Site, at: f64, sim: &SignalState) -> Option<Aspect> {
    let plan = WaysidePlan::of(sim.course);
    let signal = plan.sites_in(at - 0.01, at + 0.01).iter().find_map(|s| match s {
        WaysideSite::Signal(h) if h.reverse == (site.dir < 0.) => Some(h),
        _ => None,
    })?;
    Some(aspect_on(signal, sim, false, gyeongin_road(sim.course, signal.d, false)))
}
/// The way that is set beyond the signal of a route indicator, from the left. The
/// only place that knows it: for now the way of the player's line, read from the
/// roads of the station.
fn way(site: &Site, _sim: &SignalState) -> Option<u8> {
    match site.control {
        Watch::Way { own, ways, .. } => (own < ways).then_some(own),
        _ => None,
    }
}
/// The row for a way: left, upright or right of the one that goes straight on.
fn row(site: &Site, way: u8, sim: &SignalState) -> u8 {
    if site.kind == Kind::RouteArrows {
        // The left and the right of two.
        return way * 2;
    }
    if site.kind != Kind::RouteRows {
        return way;
    }
    match way.cmp(&places::straight(sim.course, site.d, site.dir).unwrap_or(1)) {
        std::cmp::Ordering::Less => 0,
        std::cmp::Ordering::Equal => 1,
        std::cmp::Ordering::Greater => 2,
    }
}
pub fn display(site: &Site, sim: &SignalState) -> Display {
    let aspect = match site.control {
        Watch::Plan { at } | Watch::With { at } | Watch::Way { at, .. } => aspect(site, at, sim),
        Watch::Rest => Some(Aspect::R),
    };
    match site.kind {
        // Dark while its signal is at danger.
        Kind::RouteRows | Kind::RouteText | Kind::RouteArrows => {
            // Est.: two arrows say nothing of one way or of three.
            let told = site.kind != Kind::RouteArrows || matches!(site.control, Watch::Way { ways: 2, .. });
            let open = told && aspect.is_some_and(|a| a != Aspect::R);
            let way = if open { way(site, sim).map(|w| row(site, w, sim)) } else { None };
            // The ways share the lamps in the middle and below it.
            Display { aspect: aspect.filter(|_| way.is_some()), way, ..Display::default() }
        }
        Kind::Shunt { .. } => Display { shunt: Some(false), ..Display::default() },
        // Nothing in the simulation calls a train on to an occupied road.
        Kind::Calling => Display::default(),
        Kind::Main { .. } | Kind::Repeater => Display { aspect, ..Display::default() },
    }
}
/// The colour of a lamp or None while it is out.
pub fn colour(bulb: Bulb, shown: &Display) -> Option<Color> {
    use Aspect::{G, R, Y, YG, YY};
    let aspect = |on: &[Aspect]| shown.aspect.is_some_and(|a| on.contains(&a));
    let (on, tint) = match bulb {
        Bulb::Green => (aspect(&[G, YG]), GREEN),
        Bulb::Red => (aspect(&[R]), RED),
        Bulb::Yellow => (aspect(&[Y, YY, YG]), AMBER),
        Bulb::Second => (aspect(&[YY]), AMBER),
        // Level at danger, slanting for every restriction, upright for proceed.
        // Every row of a route indicator shares two such lamps too.
        Bulb::Centre => (shown.aspect.is_some() || shown.way.is_some(), WHITE),
        Bulb::Level => (aspect(&[R]), WHITE),
        Bulb::Slant => (aspect(&[Y, YY, YG]), WHITE),
        Bulb::Upright => (aspect(&[G]), WHITE),
        Bulb::Row(i) => (shown.way == Some(i), WHITE),
        Bulb::Letter => (shown.way.is_some(), AMBER),
        Bulb::ShuntStop => (shown.shunt == Some(false), RED),
        Bulb::ShuntGo => (shown.shunt == Some(true), BLUE),
        Bulb::ShuntRoute => (shown.shunt == Some(true), WHITE),
        Bulb::Calling => (shown.calling, WHITE),
    };
    on.then_some(tint)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lit(aspect: Aspect) -> Vec<Bulb> {
        let shown = Display { aspect: Some(aspect), ..Display::default() };
        let all = [Bulb::Green, Bulb::Red, Bulb::Yellow, Bulb::Second, Bulb::Level, Bulb::Slant, Bulb::Upright];
        all.into_iter().filter(|b| colour(*b, &shown).is_some()).collect()
    }
    #[test]
    fn repeaters_follow_every_indication() {
        assert_eq!(lit(Aspect::R), [Bulb::Red, Bulb::Level]);
        assert_eq!(lit(Aspect::YY), [Bulb::Yellow, Bulb::Second, Bulb::Slant]);
        assert_eq!(lit(Aspect::Y), [Bulb::Yellow, Bulb::Slant]);
        assert_eq!(lit(Aspect::YG), [Bulb::Green, Bulb::Yellow, Bulb::Slant]);
        assert_eq!(lit(Aspect::G), [Bulb::Green, Bulb::Upright]);
        assert_eq!(colour(Bulb::Centre, &Display::default()), None);
    }
    #[test]
    fn one_row_shows_the_way() {
        let shown = Display { way: Some(1), ..Display::default() };
        assert_eq!([0, 1, 2].map(|i| colour(Bulb::Row(i), &shown).is_some()), [false, true, false]);
        assert_eq!(colour(Bulb::Row(0), &Display::default()), None);
    }
}

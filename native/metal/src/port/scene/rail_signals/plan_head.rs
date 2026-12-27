//! The heads of the block plan (`wayside_plan.rs`) on the national railway, with the
//! same bodies, posts and plates as the other signals of `models`. `wayside.rs`
//! draws the glass and sets the colours, and keeps its own heads for everybody else.
use super::models::layout::{Body, DROP, PILL, ROUND, layout};
use super::models::{Stages, Stand};
use super::places::{fit, known, level, rails};
use super::{Kind, Lens, Mount, Plate, Site, Watch};
use crate::course::{Course, Platform};
use crate::js;
use crate::material::Mat;
use crate::scene::guil::gyeongin_axes;
use crate::scene::signal_traffic::gyeongin_road;
use crate::scene::way::gap_at;
use crate::scene::wayside::{cross_section, drawn_beside, drawn_level, drawn_roads, laid_road, post_beside};
use crate::scene::wayside_plan::{Control, Signal, SignalRole};
use crate::seoul::daebang_profile::{NORTH, SOUTH, UNDERPASS_LEVEL};
use crate::seoul::network::platform_number;

/// The lowest lamp over the rails on main roads and on loops. 운전취급규정, copy of 2020.
pub const MAIN: f64 = 4.2;
pub const LOOP: f64 = 3.3;
/// The same for the narrow head on the ground, est. from a photograph of Sangbong.
const GROUND: f64 = 0.30;
/// Room to either side of the post for the wide plate and a number beside the post:
/// 0.235 m and 5 mm to spare. The narrow head needs 0.18 m and stands where the older heads stood.
pub const WIDE: f64 = 0.24;
pub const SLIM: f64 = 0.231;
/// The same for a route indicator, which can hang under a home or starting signal.
const DISC: f64 = ROUND + 0.005;
/// A signal is higher than the coaches, but only they lean towards it.
pub(super) const COACH: f64 = 3.8;
/// Between heads on the same post.
const GAP: f64 = 0.10;
/// From the lowest lamp down to the end of the cable box under the plate.
const BELOW: f64 = 0.38;

/// Whether the national railway looks after a signal beside the track in the open.
///
/// Its lines have ATS or ATP here (`control_at`). ATS of Seoul Metro is `MetroAts`
/// between Seoul Station and Cheongnyangni and `Mixed` on Line 2; lines with cab
/// signals and driverless lines have no colour lights. Sosa to Wonsi on the Seohae
/// line belongs to another operator, who also maintains it.
pub fn applies(c: &Course, h: &Signal) -> bool {
    matches!(h.control, Control::Ats | Control::Atp)
        && matches!(h.role, SignalRole::Home | SignalRole::Departure | SignalRole::Block)
        && national(c, h.d)
}
/// The same for the road itself, whatever stands there. Only where the signals
/// are ATS or ATP: K4 and Kd have parts with cab signals, too.
pub fn national(c: &Course, d: f64) -> bool {
    let line = matches!(c.line.code.get(..2), Some("K1" | "K4" | "Kc" | "Kd" | "Kf" | "Kh" | "Ki"));
    line && !c.tunnel(d) && !other_operator(c, d)
}
/// Whether the road there belongs to another operator: between two stations from
/// Sosa (S16) on.
pub(crate) fn other_operator(c: &Course, d: f64) -> bool {
    let i = c.before(d).index;
    let south = |i: usize| {
        let number = c.stations.get(i).and_then(|s| s.stop.code.strip_prefix('S')).and_then(|n| n.parse::<u32>().ok());
        number.is_some_and(|n| n >= 16)
    };
    c.line.code.starts_with("Ki") && south(i) && south(i + 1)
}

/// Whether two heads at one distance are not in each other's place: side by side, or one on
/// the viaduct over the other.
pub fn apart(a: Place, b: Place) -> bool {
    let up = |p: Place| p.up.unwrap_or(0.);
    (a.x - b.x).abs() > 0.6 || (up(a) - up(b)).abs() > 6.
}
/// Where the post stands, and whether there is room for the wide plate up on it.
/// Otherwise a narrow head stands close to the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f64,
    pub tall: bool,
    /// The rails it belongs to above those of this road, where `level` does not know them.
    pub up: Option<f64>,
}
/// The other road for the same way where the Gyeongin Line has four, and the height of its
/// rails. Around Guil the road to Incheon runs 8.8 m above the other three, and the two in
/// the middle do not lie even between the outer ones.
pub fn second_road(c: &Course, d: f64, reverse: bool) -> Option<[f64; 2]> {
    if c.line.code != "K1" {
        return None;
    }
    let Some(roads) = gyeongin_axes(c, d) else { return laid_road(c, d, reverse, true) };
    let own = (0..4).min_by(|a, b| roads[*a].x.abs().total_cmp(&roads[*b].x.abs()))?;
    // The two of one way lie side by side.
    let q = roads[if reverse { 3 - (own ^ 1) } else { own ^ 1 }];
    // The model of the fork lays it square to this road.
    let laid = drawn_roads(c, d, q.y).into_iter().filter(|r| (r[0] - q.x).abs() < 1.5 && (r[1] - q.y).abs() < 1.);
    Some(laid.min_by(|a, b| (a[0] - q.x).abs().total_cmp(&(b[0] - q.x).abs())).unwrap_or([q.x, q.y]))
}
/// The roads that a post beside rails at the height `y` has to keep clear of. Where the
/// models of the fork south of Guro and of Guil lay them, those and no others.
pub fn roads(c: &Course, d: f64, y: f64) -> Vec<f64> {
    if drawn_beside(c, d).is_empty() && drawn_roads(c, d, y).is_empty() {
        return rails(c, d);
    }
    let mut all: Vec<f64> = drawn_roads(c, d, y).iter().map(|q| q[0]).collect();
    if (-5. ..7.).contains(&-y) {
        all.push(0.);
    }
    all
}
/// The road of the trains the other way, and the height of its rails above those of this one.
pub fn back_road(c: &Course, d: f64) -> [f64; 2] {
    laid_road(c, d, true, false).unwrap_or_else(|| {
        let gap = gap_at(c, d);
        [gap, level(c, d, gap)]
    })
}
/// The road of the trains the other way where the models of the fork south of Guro and of
/// Guil draw the roads of the shared map. The roads beside a post there are those that they
/// draw at its own height, not all of `post_beside`.
fn modelled_back_road(c: &Course, d: f64) -> Option<[f64; 2]> {
    let road = c.line.shared.then(|| back_road(c, d))?;
    (!drawn_roads(c, d, road[1]).is_empty()).then_some(road)
}
/// A place left of a road, or else right of it, clear of all at its height.
fn beside(c: &Course, d: f64, [x, y]: [f64; 2], reverse: bool, room: f64) -> Option<f64> {
    let all = roads(c, d, y);
    let dir = if reverse { -1. } else { 1. };
    let at = |dir: f64| fit(c, d, x, dir, room, COACH, &all);
    at(dir).or_else(|| at(-dir))
}
/// Whether the mains run under Daebang here. A head on a post would reach into the deck.
/// No photograph shows the signals there: the low head is an estimate.
fn under_daebang(c: &Course, d: f64) -> bool {
    if crate::material::WEB_LOOK || !c.line.code.starts_with("K1") || c.frame(d).y > UNDERPASS_LEVEL + 0.5 {
        return false;
    }
    let Some(st) = c.stations.iter().find(|s| s.stop.code == "137") else { return false };
    let [a, b] = [NORTH, SOUTH].map(|[x, z]| cross_section(c, x, z, st.d).0);
    (a.min(b)..a.max(b)).contains(&d)
}
pub fn place(c: &Course, h: &Signal, adjacent: bool) -> Option<Place> {
    let low = under_daebang(c, h.d);
    let back = || modelled_back_road(c, h.d).filter(|_| h.reverse);
    let laid = if adjacent { second_road(c, h.d, h.reverse) } else { laid_road(c, h.d, h.reverse, false).or_else(back) };
    if let Some(road) = laid
        && let Some(slim) = beside(c, h.d, road, h.reverse, SLIM)
    {
        let wide = |room: f64| beside(c, h.d, road, h.reverse, room).filter(|x| !low && (x - slim).abs() < 0.3);
        let disc = (!adjacent && matches!(h.role, SignalRole::Home | SignalRole::Departure)).then(|| wide(DISC)).flatten();
        let tall = disc.or_else(|| wide(WIDE));
        // A road back that is level with this one leaves the height to `site`, as before.
        let own_height = adjacent || !c.line.shared || road[1].abs() > 0.3;
        return Some(Place { x: tall.unwrap_or(slim), tall: tall.is_some(), up: own_height.then_some(road[1]) });
    }
    let drawn = drawn_beside(c, h.d);
    let at = |room: f64| post_beside(c, h.d, h.reverse, room, COACH, adjacent, &drawn);
    let slim = at(SLIM)?;
    // Not on the other side of the road for the sake of a wider plate.
    let wide = |room: f64| at(room).filter(|x| !low && (x - slim).abs() < 0.3);
    let disc = matches!(h.role, SignalRole::Home | SignalRole::Departure).then(|| wide(DISC)).flatten();
    Some(match disc.or_else(|| wide(WIDE)) {
        Some(x) => Place { x, tall: true, up: None },
        None => Place { x: slim, tall: false, up: None },
    })
}
/// The lowest lamps of the heads that share the post of a wide head, in the order of
/// `kinds`. A route indicator hangs `DROP` below the signal and a calling-on signal
/// in the middle between the two, before the cable box, as the specification of
/// `layout` asks for.
pub fn hang(low: f64, kinds: &[Kind]) -> Vec<f64> {
    let route = kinds.iter().find(|k| matches!(k, Kind::RouteRows | Kind::RouteText | Kind::RouteArrows)).map(|&kind| {
        let shape = layout(kind, Mount::Shared);
        let top = shape.body.edges()[2];
        // One in a box counts from its upper edge.
        let at = low - DROP - if matches!(shape.body, Body::Letter | Body::Arrows { .. }) { top } else { shape.lamps[0].at[1] };
        [at, at + top]
    });
    let place = |&kind: &Kind| {
        let [_, under, over] = layout(kind, Mount::Shared).body.edges();
        match (kind, route) {
            (Kind::RouteRows | Kind::RouteText | Kind::RouteArrows, Some([at, _])) => at,
            (_, Some([_, top])) => (top + low - PILL - under - over) / 2.,
            _ => low - BELOW - GAP - over,
        }
    };
    kinds.iter().map(place).collect()
}
/// The lower lamp of a shunting signal on the post of a starting signal, whose lowest
/// lamp is at `low`. It hangs below the number: 2.8 m under the signal in both
/// photographs of Daegok, by the width of the plate. Est.: no lower than 0.95 m, which
/// keeps its box off the ballast on loops.
pub fn shunt(low: f64) -> f64 {
    js::max(low - 2.8, 0.95)
}
/// The head of the plan as a site of `models`. `low` is for the wide head only and
/// counts from the rails of its own road.
///
/// A starting signal has the number of its road, white on black, in the photographs.
/// That of the way back is known to the course of the trains that run there, or else to the
/// table of the platforms. Beside four tracks, and where neither has it, there is no plate.
pub fn site(c: &Course, h: &Signal, at: Place, count: usize, low: f64) -> Site {
    let seen = known(c, h);
    let sign = seen.and_then(|p| p.sign);
    let plate = match h.role {
        SignalRole::Departure if sign.is_some() => sign.map(|text| Plate { text: text.into(), dark: false }),
        // Seen at Sangbong as "2장내", black on white.
        SignalRole::Home => Some(Plate { text: "장내".into(), dark: false }),
        SignalRole::Departure => {
            let known = gyeongin_road(c, h.d, false).is_none();
            let st = c.stations.get(h.station).filter(|_| known);
            let number = st.and_then(|s| if h.reverse { opposite(c, s) } else { s.platform.clone() });
            number.map(|text| Plate { text, dark: true })
        }
        _ => Some(Plate { text: js::string(h.id), dark: false }),
    };
    let up = if h.reverse { level(c, h.d, gap_at(c, h.d)) } else { 0. };
    // A block signal has nothing on its post that `places` hangs by `level` alone.
    let beside = if h.reverse && h.role == SignalRole::Block && up == 0. { drawn_level(c, h.d, at.x) } else { None };
    let up = at.up.or(beside).unwrap_or(up);
    Site {
        d: h.d,
        x: at.x,
        dir: if h.reverse { -1. } else { 1. },
        kind: Kind::Main { lamps: count as u8 },
        mount: if at.tall { Mount::Post } else { Mount::Ground },
        base: up - 0.27,
        low: up + if at.tall { low } else { GROUND },
        top: 0.,
        ladder: seen.map_or(-1., |p| p.ladder),
        plate,
        control: Watch::Plan { at: h.d },
    }
}
/// The platform at this station of the trains the other way.
fn opposite(c: &Course, st: &Platform) -> Option<String> {
    let Some(back) = c.track.lane.as_ref().map(|l| &l.course).or(c.track.facing.as_ref().map(|f| &f.0)) else {
        // The expresses to Seoul Station have platforms that the table does not know.
        let main = c.track.han.as_ref().is_some_and(|h| &*h.road == "main");
        return platform_number(&c.line.code, &st.stop.code, c.dir < 0.).filter(|_| !main).map(|n| n.to_string());
    };
    back.stations.iter().find(|s| s.stop.name == st.stop.name)?.platform.clone()
}
/// Draws a head with post, ladder, plate and relay case. `lamp` gets yellow, red,
/// green and, of four, the second yellow, as `Lamps::update` expects them. `under` is
/// the lowest head that hangs on the same post: the name goes below it.
#[allow(clippy::too_many_arguments)]
pub fn draw(stages: &Stages, h: &Signal, at: Place, count: usize, low: f64, under: Option<(Kind, f64)>, lamp: &mut dyn FnMut(Lens)) {
    let mut own = site(stages.course(), h, at, count, low);
    // Numbers are on a disc beside the post, where nothing hangs.
    let name = if h.role == SignalRole::Block { None } else { under.and_then(|u| own.plate.take().map(|p| (u, p))) };
    stages.draw(&own, lamp);
    if let Some(((kind, low), name)) = name {
        stages.name(&Site { kind, mount: Mount::Shared, low, ..own.clone() }, &name);
    }
    if h.role != SignalRole::Block {
        cased(stages, &own);
    }
}
/// What `draw` adds to a starting signal of the plan, for one that another line lends
/// (`places::lent`). `under` is the indicator on its post.
pub(super) fn dress(stages: &Stages, own: &Site, under: &Site, name: Option<Plate>) {
    if let Some(name) = name {
        stages.name(&Site { kind: under.kind, mount: Mount::Shared, low: under.low, plate: None, ..own.clone() }, &name);
    }
    cased(stages, own);
}
fn cased(stages: &Stages, own: &Site) {
    let [near, far] = stages.stands(own);
    relay_case(&near, own.base, true);
    relay_case(&far, own.base, false);
}
/// The case behind the post, as at the older heads: folded lid, door and latch. From
/// afar the case and its lid.
fn relay_case(s: &Stand, base: f64, near: bool) {
    s.block(Mat::BASE, [0., base + 0.413, -0.61], [0.317, 0.71, 0.286], 0x8e9592);
    // Painted sheet, which is no mirror for the headlamps.
    s.block(Mat::BASE, [0., base + 0.78, -0.61], [0.355, 0.037, 0.323], 0xb0b6b4);
    if !near {
        return;
    }
    s.block(Mat::BASE, [0., base + 0.395, -0.76], [0.259, 0.596, 0.021], 0xbfc2bc);
    s.block(Mat::RUBBER, [0.08, base + 0.41, -0.781], [0.026, 0.11, 0.028], 0x40454c);
    s.block(Mat::RUBBER, [0., base + 0.095, -0.28], [0.081, 0.093, 0.544], 0x303539);
}

#[cfg(test)]
mod tests {
    use super::super::Bulb;
    use super::super::models;
    use super::*;
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;
    use crate::scene::wayside_plan::{WaysidePlan, WaysideSite};
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::{Arc, LazyLock};

    const LINES: [&str; 10] = ["K1", "K1S", "Kc", "Kd", "Kf", "Kh", "Ki", "K4", "K2", "K3"];
    static COURSES: LazyLock<Vec<Arc<Course>>> = LazyLock::new(|| {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let network = seoul_network(&db);
        let course = |key: &str, dir: f64| {
            let line = network.iter().find(|l| l.code == key).unwrap();
            let start = if dir > 0. { 0 } else { line.stops.len() - 1 };
            let (plan, tracks) = departure(&db, key, start, dir, None, None);
            Arc::new(Course::new(&plan.line, dir, &tracks))
        };
        LINES.iter().flat_map(|key| [course(key, 1.), course(key, -1.)]).collect()
    });
    fn signals(c: &Course) -> Vec<Signal> {
        let plan = WaysidePlan::of(c);
        plan.sites.iter().filter_map(|s| if let WaysideSite::Signal(h) = s { Some(*h) } else { None }).collect()
    }
    fn signal(role: SignalRole, reverse: bool) -> Signal {
        Signal {
            d: 500.,
            role,
            control: Control::Ats,
            station: 0,
            reverse,
            id: 3.,
            end: 900.,
            following: 1300.,
            beyond: 1300.,
            single: None,
        }
    }

    #[test]
    fn only_open_lines_of_the_national_railway() {
        for c in COURSES.iter() {
            let ours = signals(c).iter().filter(|h| applies(c, h)).count();
            let other = matches!(c.line.code.as_str(), "K2" | "K3");
            assert_eq!(ours == 0, other, "{}: {ours}", c.line.code);
            for h in signals(c).iter().filter(|h| applies(c, h)) {
                assert!(!c.tunnel(h.d));
                if c.line.code == "Ki" {
                    let i = c.before(h.d).index;
                    let north = |i: usize| c.stations[i].stop.code.as_str() < "S16";
                    assert!(north(i) || north(i + 1), "{h:?}");
                }
                if c.line.code == "K4" {
                    assert!(c.stations[c.before(h.d).index].stop.code.as_str() >= "443", "{h:?}");
                }
            }
        }
    }
    /// The whole width of every head leaves the coaches on all roads their room.
    #[test]
    fn heads_leave_the_trains_their_room() {
        let (mut wide, mut narrow, mut wrong) = (0, 0, vec![]);
        for c in COURSES.iter() {
            for h in signals(c).iter().filter(|h| applies(c, h)) {
                for adjacent in [false, true] {
                    let Some(at) = place(c, h, adjacent) else { continue };
                    if at.tall { wide += 1 } else { narrow += 1 }
                    // The lid of the relay case is 0.178 m to either side.
                    let half = js::max(models::half(&site(c, h, at, 4, MAIN)), 0.178);
                    assert!(half <= if at.tall { WIDE } else { SLIM }, "{half}: {at:?}");
                    // The second road exists only on parts of the line.
                    if adjacent {
                        continue;
                    }
                    let up = site(c, h, at, 4, MAIN).base + 0.27;
                    let near = roads(c, h.d, up).iter().map(|x| (x - at.x).abs()).fold(f64::INFINITY, js::min);
                    if near < c.line.train.width / 2. + half + 0.04 {
                        wrong.push(format!("{} {:+} {near:.3} {at:?} {h:?}", c.line.code, c.dir));
                    }
                }
            }
        }
        println!("{wide} wide and {narrow} narrow heads");
        assert!(wide > narrow, "{wide} wide and {narrow} narrow heads");
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// South of Guro the roads of the fork rise and fall one by one.
    #[test]
    fn block_signals_of_the_way_back_follow_their_road_at_the_fork() {
        use crate::scene::guro_junction::guro_beside;
        let mut seen = 0;
        for c in COURSES.iter().filter(|c| matches!(c.line.code.as_str(), "K1" | "K1S")) {
            for h in signals(c).iter().filter(|h| applies(c, h) && h.reverse && h.role == SignalRole::Block) {
                let Some(at) = place(c, h, false) else { continue };
                let roads = guro_beside(c, h.d);
                // On the shared map the way back is where the gap has it, over or under others.
                let [x, y] = back_road(c, h.d);
                let there = roads.iter().filter(|q| c.line.shared && (q[0] - x).abs() < 1.);
                let shared = there.min_by(|a, b| (a[1] - y).abs().total_cmp(&(b[1] - y).abs()));
                // Elsewhere the road of the post is the only one so close to it.
                let near = || roads.iter().find(|q| !c.line.shared && (q[0] - at.x).abs() < 2.4);
                let Some(road) = shared.or_else(near) else { continue };
                if !c.line.shared && (at.x.abs() < 2.4 || road[1].abs() > 4. || gap_at(c, h.d) <= 0. || c.beside(h.d) != 0.) {
                    continue;
                }
                seen += 1;
                let base = site(c, h, at, 4, MAIN).base;
                assert!((base + 0.27 - road[1]).abs() < 0.05, "{} {:+} {:.0}: {base:.2} beside {road:?}", c.line.code, c.dir, h.d);
            }
        }
        assert!(seen > 0);
    }
    /// A starting signal has the same number for the trains of both ways.
    #[test]
    fn both_ways_read_the_same_number() {
        let number = |c: &Course, h: &Signal| {
            let at = Place { x: -2.2, tall: true, up: None };
            site(c, h, at, 4, MAIN).plate.map(|p| p.text)
        };
        let mut met = 0;
        for pair in COURSES.chunks(2).filter(|pair| pair[1].track.lane.is_some()) {
            for (c, back) in [(&pair[0], &pair[1]), (&pair[1], &pair[0])] {
                let starts = |c: &Course| signals(c).into_iter().filter(|h| applies(c, h) && h.role == SignalRole::Departure).collect::<Vec<_>>();
                let theirs = starts(back);
                for h in starts(c).iter().filter(|h| h.reverse) {
                    let name = &c.stations[h.station].stop.name;
                    let Some(own) = theirs.iter().find(|o| !o.reverse && back.stations[o.station].stop.name == *name) else { continue };
                    assert_eq!(number(c, h), number(back, own), "{} {:+} {name}", c.line.code, c.dir);
                    met += number(c, h).is_some() as usize;
                }
            }
        }
        assert!(met > 20, "{met}");
    }
    #[test]
    fn lamps_come_in_the_order_of_their_colours() {
        use Bulb::{Green, Red, Second, Yellow};
        for reverse in [false, true] {
            for tall in [true, false] {
                for count in [3, 4] {
                    let mut lenses = vec![];
                    let at = Place { x: -2.2, tall, up: None };
                    let h = signal(SignalRole::Block, reverse);
                    draw(&Stages::new(&batch(), 500., 500.), &h, at, count, MAIN, None, &mut |l| lenses.push(l));
                    let bulbs: Vec<Bulb> = lenses.iter().map(|l| l.bulb).collect();
                    assert_eq!(bulbs, [Yellow, Red, Green, Second][..count]);
                    assert!(lenses.windows(2).all(|p| p[0].y > p[1].y));
                    let low = if tall { MAIN } else { GROUND };
                    assert!((lenses[count - 1].y - low).abs() < 1e-3);
                    // On the side that the trains come from.
                    assert!(lenses.iter().all(|l| (h.d - l.d) * if reverse { -1. } else { 1. } > 0.1));
                }
            }
        }
    }
    #[test]
    fn heads_are_light_and_stay_below_the_feeder() {
        for role in [SignalRole::Home, SignalRole::Departure, SignalRole::Block] {
            for (tall, under) in [(true, None), (true, Some((Kind::RouteRows, 3.22))), (false, None)] {
                let b = batch();
                let at = Place { x: -2.2, tall, up: None };
                let stages = Stages::new(&b, 500., 500.);
                draw(&stages, &signal(role, false), at, 4, MAIN, under, &mut |_| ());
                stages.finish();
                let (f, kit) = (b.frame(500.), b.kit.clone());
                let (mut triangles, mut top) = (0, 0.);
                let draws = b.finish().draws;
                crate::scene::props::shine::dull("signal", &draws, &kit, Some([f.dx, f.dz]));
                for draw in &draws {
                    let Shape::Standard(g) = &draw.shape else { panic!("a coach") };
                    triangles += g.triangles() * draw.instances.len();
                    for i in &draw.instances {
                        let m = i.matrix();
                        for v in &g.vertices {
                            let mut p = v.p();
                            p.apply_matrix4(m);
                            let x = f.flat((p.z - f.z) * f.dx - (p.x - f.x) * f.dz);
                            assert!((x - at.x).abs() <= if tall { WIDE } else { SLIM }, "{x} {role:?} {tall}");
                            top = js::max(top, p.y - f.y);
                        }
                    }
                }
                assert!((300..=2500).contains(&triangles), "{triangles} triangles: {role:?} {tall}");
                // Lowest sag of the feeder in `catenary.rs`.
                assert!(top < 5.735 - 0.015, "{top}");
            }
        }
    }
    #[test]
    fn heads_on_one_post_do_not_touch() {
        for kinds in [&[Kind::RouteRows, Kind::Calling][..], &[Kind::RouteText, Kind::Calling], &[Kind::RouteArrows, Kind::Calling], &[Kind::Calling]] {
            for low in [MAIN, LOOP] {
                let mut heads: Vec<_> = kinds.iter().zip(hang(low, kinds)).collect();
                heads.sort_by(|a, b| b.1.total_cmp(&a.1));
                let mut edge = low - PILL;
                for (kind, at) in heads {
                    let [_, under, over] = layout(*kind, Mount::Shared).body.edges();
                    assert!(at + over < edge - 0.005 && at + under > 1., "{kind:?} at {at}");
                    edge = at + under;
                }
            }
        }
        // The sign with the number ends 0.78 m below the head over it, cable box included.
        for low in [MAIN, LOOP] {
            let [_, under, over] = layout(Kind::Shunt { low: false, route: false }, Mount::Shared).body.edges();
            assert!(shunt(low) + under > 0.5);
            for kind in [None, Some(Kind::RouteRows), Some(Kind::RouteText)] {
                let edge = kind.map_or(low - PILL, |k| hang(low, &[k])[0] + layout(k, Mount::Shared).body.edges()[1]);
                assert!(shunt(low) + over < edge - 0.78 - 0.1, "{kind:?} at {low}");
            }
        }
        let near = |a: Vec<f64>, b: &[f64]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.01);
        assert!(near(hang(MAIN, &[Kind::RouteRows, Kind::Calling]), &[3.22, 3.783]));
        assert!(near(hang(MAIN, &[Kind::RouteText, Kind::Calling]), &[3.37, 3.728]));
    }
}

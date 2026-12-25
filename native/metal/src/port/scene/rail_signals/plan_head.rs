//! The heads of the block plan (`wayside_plan.rs`) on the national railway, with the
//! same bodies, posts and plates as the other signals of `models`. `wayside.rs`
//! draws the glass and sets the colours, and keeps its own heads for everybody else.
use super::models::layout::{Body, DROP, PILL, ROUND, layout};
use super::models::{Stages, Stand};
use super::places::level;
use super::{Kind, Lens, Mount, Plate, Site, Watch};
use crate::course::Course;
use crate::js;
use crate::material::Mat;
use crate::scene::signal_traffic::gyeongin_road;
use crate::scene::way::gap_at;
use crate::scene::wayside::{drawn_beside, post_beside};
use crate::scene::wayside_plan::{Control, Signal, SignalRole};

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
const COACH: f64 = 3.8;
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
pub(super) fn other_operator(c: &Course, d: f64) -> bool {
    let i = c.before(d).index;
    let south = |i: usize| {
        let number = c.stations.get(i).and_then(|s| s.stop.code.strip_prefix('S')).and_then(|n| n.parse::<u32>().ok());
        number.is_some_and(|n| n >= 16)
    };
    c.line.code.starts_with("Ki") && south(i) && south(i + 1)
}

/// Where the post stands, and whether there is room for the wide plate up on it.
/// Otherwise a narrow head stands close to the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f64,
    pub tall: bool,
}
pub fn place(c: &Course, h: &Signal, adjacent: bool) -> Option<Place> {
    let drawn = drawn_beside(c, h.d);
    let at = |room: f64| post_beside(c, h.d, h.reverse, room, COACH, adjacent, &drawn);
    let slim = at(SLIM)?;
    // Not on the other side of the road for the sake of a wider plate.
    let wide = |room: f64| at(room).filter(|x| (x - slim).abs() < 0.3);
    let disc = matches!(h.role, SignalRole::Home | SignalRole::Departure).then(|| wide(DISC)).flatten();
    Some(match disc.or_else(|| wide(WIDE)) {
        Some(x) => Place { x, tall: true },
        None => Place { x: slim, tall: false },
    })
}
/// The lowest lamps of the heads that share the post of a wide head, in the order of
/// `kinds`. A route indicator hangs `DROP` below the signal and a calling-on signal
/// in the middle between the two, before the cable box, as the specification of
/// `layout` asks for.
pub fn hang(low: f64, kinds: &[Kind]) -> Vec<f64> {
    let route = kinds.iter().find(|k| matches!(k, Kind::RouteRows | Kind::RouteText)).map(|&kind| {
        let shape = layout(kind, Mount::Shared);
        let top = shape.body.edges()[2];
        // One with letters counts from its upper edge.
        let at = low - DROP - if shape.body == Body::Letter { top } else { shape.lamps[0].at[1] };
        [at, at + top]
    });
    let place = |&kind: &Kind| {
        let [_, under, over] = layout(kind, Mount::Shared).body.edges();
        match (kind, route) {
            (Kind::RouteRows | Kind::RouteText, Some([at, _])) => at,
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
/// The course knows the road of its own trains only. Where the number is not known, as
/// on the way back or beside four tracks, there is no plate.
pub fn site(c: &Course, h: &Signal, at: Place, count: usize, low: f64) -> Site {
    let plate = match h.role {
        // Seen at Sangbong as "2장내", black on white.
        SignalRole::Home => Some(Plate { text: "장내".into(), dark: false }),
        SignalRole::Departure => {
            let known = !h.reverse && gyeongin_road(c, h.d, false).is_none();
            let number = c.stations.get(h.station).filter(|_| known).and_then(|s| s.platform.clone());
            number.map(|text| Plate { text, dark: true })
        }
        _ => Some(Plate { text: js::string(h.id), dark: false }),
    };
    let up = if h.reverse { level(c, h.d, gap_at(c, h.d)) } else { 0. };
    Site {
        d: h.d,
        x: at.x,
        dir: if h.reverse { -1. } else { 1. },
        kind: Kind::Main { lamps: count as u8 },
        mount: if at.tall { Mount::Post } else { Mount::Ground },
        base: up - 0.27,
        low: up + if at.tall { low } else { GROUND },
        top: 0.,
        plate,
        control: Watch::Plan { at: h.d },
    }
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
    s.block(Mat::STEEL, [0., base + 0.78, -0.61], [0.355, 0.037, 0.323], 0xb0b6b4);
    if !near {
        return;
    }
    s.block(Mat::STEEL, [0., base + 0.395, -0.76], [0.259, 0.596, 0.021], 0xbfc2bc);
    s.block(Mat::RUBBER, [0.08, base + 0.41, -0.781], [0.026, 0.11, 0.028], 0x40454c);
    s.block(Mat::RUBBER, [0., base + 0.095, -0.28], [0.081, 0.093, 0.544], 0x303539);
}

#[cfg(test)]
mod tests {
    use super::super::Bulb;
    use super::super::models;
    use super::super::places::rails;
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
                    let near = rails(c, h.d).iter().map(|x| (x - at.x).abs()).fold(f64::INFINITY, js::min);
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
    #[test]
    fn lamps_come_in_the_order_of_their_colours() {
        use Bulb::{Green, Red, Second, Yellow};
        for reverse in [false, true] {
            for tall in [true, false] {
                for count in [3, 4] {
                    let mut lenses = vec![];
                    let at = Place { x: -2.2, tall };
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
                let at = Place { x: -2.2, tall };
                let stages = Stages::new(&b, 500., 500.);
                draw(&stages, &signal(role, false), at, 4, MAIN, under, &mut |_| ());
                stages.finish();
                let f = b.frame(500.);
                let (mut triangles, mut top) = (0, 0.);
                for draw in &b.finish().draws {
                    let Shape::Standard(g) = &draw.shape else { panic!("a coach") };
                    triangles += g.triangles() * draw.instances.len();
                    for i in &draw.instances {
                        let m = i.matrix();
                        for v in &g.vertices {
                            let mut p = v.p();
                            p.apply_matrix4(m);
                            let x = (p.z - f.z) * f.dx - (p.x - f.x) * f.dz;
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
        for kinds in [&[Kind::RouteRows, Kind::Calling][..], &[Kind::RouteText, Kind::Calling], &[Kind::Calling]] {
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

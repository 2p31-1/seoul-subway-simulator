//! Tests that leave room around the things of the Korail platforms. A station
//! gives the upright boxes it was drawn from, the same list its exits are read
//! from, so the seats, waiting rooms, boards and machines need no notes of
//! their own. Round columns, bent sheets and turned boxes are not in the list
//! or are left out, and neither are the small props in the tables themselves.
use super::{PLACED, ahead, along, behind, counted, fit, gate, gate_side, vending, walled};
use crate::course::{Course, Platform};
use crate::js;
use crate::material::Surfaces;
use crate::scene::geometry::BoxCall;
use crate::scene::station::Station;
use crate::scene::way::gap_at;
use crate::seoul::network::{Database, departure, seoul_network};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

/// Name, metres along and across the line.
pub(crate) type Thing = (&'static str, f64, f64);
/// The left and right edge of an island.
type Span = [f64; 2];
/// A model and the course it was drawn on. The trains of the other direction,
/// and of a second line, are often shown the model of the first course. What
/// was noted is in the distances of that one, not in those of the train.
pub(crate) struct Drawn {
    pub(crate) c: Arc<Course>,
    pub(crate) st: Platform,
    pub(crate) boxes: Vec<BoxCall>,
    pub(crate) things: Vec<Thing>,
    spans: Vec<Span>,
    /// The platforms with a railing of `end_gate`, islands or not.
    ends: Vec<Span>,
    /// Columns of an island in `under_island.rs`: distance, lateral place, radius.
    pub(super) posts: Vec<[f64; 3]>,
    /// Lateral places of the guiding strips on those islands.
    pub(super) strips: Vec<f64>,
    /// Where a thing looks: metres along and across the line, and the way in the same sense.
    pub(super) looks: Vec<Look>,
    /// Every platform of the model. None where it lays its own (Incheon, Yeongdeungpo).
    pub(super) floors: Vec<Span>,
    /// Machines side by side across an island, which are not in the list of boxes.
    pub(super) across: Vec<[f64; 2]>,
    /// Flights up to a hall over the tracks: foot, head, the middle across the line and how
    /// far the strip before the foot reaches.
    pub(super) flights: Vec<[f64; 4]>,
}
type Look = (f64, f64, [f64; 2]);
impl Drawn {
    /// How many things of a name stand on each platform. Those on a wall count too.
    /// Without a list of the platforms there is one number for the whole model.
    pub(crate) fn each(&self, name: &str) -> Vec<usize> {
        let count = |on: &dyn Fn(f64) -> bool| self.things.iter().filter(|p| p.0 == name && on(p.2)).count();
        if self.floors.is_empty() {
            return vec![count(&|_| true)];
        }
        self.floors.iter().map(|&[left, right]| count(&|x| x > left - 0.01 && x < right + 0.01)).collect()
    }
}
thread_local! {
    static DRAWN: RefCell<Option<Drawn>> = const { RefCell::new(None) };
    static ISLANDS: RefCell<Vec<Span>> = const { RefCell::new(vec![]) };
    static ENDS: RefCell<Vec<Span>> = const { RefCell::new(vec![]) };
    static POSTS: RefCell<Vec<[f64; 3]>> = const { RefCell::new(vec![]) };
    static STRIPS: RefCell<Vec<f64>> = const { RefCell::new(vec![]) };
    static LOOKS: RefCell<Vec<Look>> = const { RefCell::new(vec![]) };
    static ACROSS: RefCell<Vec<[f64; 2]>> = const { RefCell::new(vec![]) };
    static FLIGHTS: RefCell<Vec<[f64; 4]>> = const { RefCell::new(vec![]) };
}
/// Called for each flight up to a hall, with its foot and its head. `strip` is where the
/// tactile strip before the foot ends, 0 without one.
pub(crate) fn flight([foot, head]: [f64; 2], x: f64, strip: f64) {
    FLIGHTS.with_borrow_mut(|list| list.push([foot, head, x, strip]));
}
/// Called for each machine of a row across an island.
pub(super) fn across(at: [f64; 2]) {
    ACROSS.with_borrow_mut(|list| list.push(at));
}
/// Called for a thing at a column and for a row of machines.
pub(super) fn look(d: f64, x: f64, way: [f64; 2]) {
    LOOKS.with_borrow_mut(|list| list.push((d, x, way)));
}
/// Called with the columns where things stand at them, and the guiding strips.
pub(super) fn posts(list: &[[f64; 3]], strips: Vec<f64>) {
    POSTS.set(list.to_vec());
    STRIPS.set(strips);
}
/// Called for the railing at each end of a platform.
pub(super) fn end(span: Span) {
    ENDS.with_borrow_mut(|list| {
        if !list.contains(&span) {
            list.push(span);
        }
    });
}
/// Called where the bays of an island are counted, by its roof and by its floor.
pub(crate) fn island(span: Span) {
    ISLANDS.with_borrow_mut(|list| {
        if !list.contains(&span) {
            list.push(span);
        }
    });
}
/// Called by the station once it is drawn, before the platforms of the lines
/// beside it, whose distances run along courses of their own. `c` and `st` are
/// those it was drawn on.
pub(crate) fn note(c: &Arc<Course>, st: &Platform, boxes: &[BoxCall], floors: &[Span]) {
    let (things, spans, ends) = (PLACED.with_borrow(Vec::clone), ISLANDS.take(), ENDS.take());
    let (posts, strips, looks) = (POSTS.take(), STRIPS.take(), LOOKS.take());
    let (across, flights) = (ACROSS.take(), FLIGHTS.take());
    DRAWN.set(Some(Drawn { c: c.clone(), st: st.clone(), boxes: boxes.to_vec(), things, spans, ends, posts, strips, looks, floors: floors.to_vec(), across, flights }));
}
/// The model drawn last, once.
pub(crate) fn drawn() -> Option<Drawn> {
    // Those of the platforms beside it came after its own. Left there, they would be taken for
    // things of the station that is drawn next.
    ISLANDS.take();
    ENDS.take();
    POSTS.take();
    STRIPS.take();
    LOOKS.take();
    ACROSS.take();
    FLIGHTS.take();
    DRAWN.take()
}

/// What has to stay free in front of a thing.
const FRONT: f64 = 1.5;
/// Half the width of the way to it.
const WAY: f64 = 0.35;

fn near(a: f64, b: f64) -> bool {
    js::abs(a - b) < 0.001
}
/// Whether a box stands in the way of a person between two distances.
pub(super) fn bars(b: &BoxCall, [d0, d1]: [f64; 2], [x0, x1]: [f64; 2], floor: f64) -> bool {
    let over = |at: f64, size: f64, low: f64, high: f64| at + js::abs(size) / 2. > low && at - js::abs(size) / 2. < high;
    let upright = b.ry == 0. && b.rx == 0. && b.rz == 0.;
    upright && over(b.y, b.h, floor + 0.15, floor + 1.9) && over(b.d, b.l, d0, d1) && over(b.x, b.w, x0, x1)
}
/// One machine or store cupboard of `vendors`, or an end of a red or amber stand.
fn machine(b: &BoxCall) -> bool {
    near(b.w, 0.78) && near(b.h, 1.84) && near(b.l, 1.14) || near(b.w, 1.68) && near(b.h, 2.04) && near(b.l, 0.04)
}
/// The side a row of machines at `d` faces, by the shallow front of one of them. The black
/// fronts, with bottles on spirals or pictures of cups, are a little thinner than the others.
pub(super) fn facing(boxes: &[BoxCall], d: f64, x: f64) -> Option<f64> {
    let front = |b: &&BoxCall| [[0.02, 0.395], [0.016, 0.394]].iter().any(|[w, out]| near(b.w, *w) && near(js::abs(b.x - x), *out));
    boxes.iter().filter(|b| js::abs(b.d - d) < 3.).find(front).map(|b| js::sign(b.x - x))
}
/// What a box is a part of, if it stands on the floor of an island.
fn named(b: &BoxCall) -> Option<&'static str> {
    let sized = |w: f64, h: f64, l: f64| near(b.w, w) && near(b.h, h) && near(b.l, l);
    if machine(b) || sized(0.8, 1.84, 1.12) || sized(0.8, 1.84, 1.08) {
        Some("machine")
    } else if sized(2.18, 0.42, 5.36) || sized(2.74, 0.6, 5.04) {
        Some("room")
    } else if sized(0.46, 0.07, 1.8) || sized(0.155, 0.06, 1.86) || sized(0.44, 0.09, 1.7) {
        Some("bench")
    } else {
        sized(0.84, 1.88, 0.9).then_some("cupboard")
    }
}
/// The middle of a platform on the ground, and what stands on it: metres along the
/// platform and across it from the middle, both in the sense of the first course.
/// Not on the ground, since the two tracks of a station are surveyed apart and are
/// not parallel: by 100 m from the middle they part by up to 3.4 m (Seokgye).
type Island = ([f64; 2], Vec<(&'static str, [f64; 2])>);
fn grounded(c: &Course, at: f64, spans: &[Span], all: &[Thing]) -> Vec<Island> {
    let ground = |d: f64, x: f64| {
        let p = c.place(d, x * c.layout_sign(d), 0.);
        [p.x, p.z]
    };
    let island = |&[left, right]: &Span| {
        let middle = (left + right) / 2.;
        let on = all.iter().filter(|p| p.2 > left && p.2 < right);
        let list = on.map(|&(name, d, x)| (name, [(d - at) * c.dir, (x - middle) * c.layout_sign(d) * c.dir]));
        (ground(at, middle), list.collect::<Vec<_>>())
    };
    spans.iter().map(island).collect()
}
fn apart(p: [f64; 2], q: [f64; 2]) -> f64 {
    (p[0] - q[0]).hypot(p[1] - q[1])
}
/// Islands this near are one, drawn from trains of either direction.
const SAME: f64 = 3.;
/// The two courses may differ a little in the length and the width of an island.
const SLACK: f64 = 0.4;

const GATES: [&str; 15] =
    ["K114", "K119", "K124", "K126", "K259", "K316", "K412", "K413", "K417", "P129", "P131", "P134", "P136", "114", "120"];
/// The other direction may be shown the same model. This holds for any.
#[test]
fn the_railings_keep_their_side() {
    const GAP: f64 = 4.2;
    for stop in GATES {
        assert!(gate(stop).is_some(), "{stop}");
        for [left, right] in [[1.65, 7.45], [-3.25, 2.55], [GAP + 1.65, GAP + 7.45], [-7.45, -1.65]] {
            for way in [1., -1.] {
                let here = gate_side(stop, GAP / 2., [left, right], way);
                let there = gate_side(stop, GAP / 2., [GAP - right, GAP - left], -way);
                assert!(js::abs(here) == 1. && here == -there, "{stop} {left} {way}: {here} and {there}");
            }
        }
    }
}

/// Every station is drawn from trains of both directions, once for each. It
/// also checks that the things of an island keep their places on the ground, and
/// the doors and plates in the railings at the ends of any platform.
#[test]
fn the_things_of_the_platforms_have_room() {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let kit = Surfaces::open();
    // The app has the trees before any station (`Grounds::new`).
    crate::scene::seoul_facades::load_seoul_trees(&kit);
    let mut wrong = BTreeSet::new();
    let mut moved = BTreeSet::new();
    let mut compared = 0;
    let mut railed = BTreeSet::new();
    // The things of the islands, and the railings.
    let mut before: HashMap<String, [Vec<Island>; 2]> = HashMap::new();
    for line in ["K1", "K1S", "K1D", "K1G", "Kc", "KcS", "KcD", "KcN", "Kd", "Kf", "KfG", "K3", "K4", "Kh"] {
        // The trains of two lines share an island at these.
        before.retain(|code, _| matches!(code.as_str(), "K316" | "K318"));
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(&db, line, start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            for st in &c.stations {
                let code = st.stop.code.as_str();
                let sold = vending(line, code);
                if fit(line, code).is_none() && sold.is_none() && gate(code).is_none() {
                    continue;
                }
                PLACED.with_borrow_mut(Vec::clear);
                drop(drawn());
                drop(Station::new(&c, &kit, st, &net));
                // From here on `c` and `st` are those of the model.
                let Drawn { c, st, boxes, things, spans, ends, .. } = DRAWN.take().unwrap_or_else(|| panic!("{line} {code} gave no boxes"));
                let floor = c.line.train.floor - 0.026;
                let placed = things.iter().filter(|p| !matches!(p.0, "camera" | "gate" | "steps" | "stripes" | "hut" | "danger" | "warning")).copied();
                let all: Vec<Thing> = boxes.iter().filter_map(|b| Some((named(b)?, b.d, b.x))).chain(placed).collect();
                let gates: Vec<Thing> = things.iter().filter(|p| p.0 == "gate").copied().collect();
                let here = [grounded(&c, st.d, &spans, &all), grounded(&c, st.d, &ends, &gates)];
                for (k, (mid, list)) in here.iter().enumerate().flat_map(|(k, list)| list.iter().map(move |p| (k, p))) {
                    let Some((_, other)) = before.get(code).and_then(|all| all[k].iter().find(|p| apart(p.0, *mid) < SAME)) else {
                        continue;
                    };
                    if k == 0 {
                        compared += 1;
                    } else {
                        railed.insert(code.to_string());
                    }
                    for (one, two, seen) in [(list, other, dir), (other, list, -dir)] {
                        for (name, p) in one {
                            let off = two.iter().filter(|q| q.0 == *name).map(|q| apart(q.1, *p)).fold(f64::INFINITY, js::min);
                            if off > SLACK {
                                moved.insert(format!("{line} {code} {}: {name} seen from {seen:+} is {off:.1} m from the other", st.stop.name));
                            }
                        }
                    }
                }
                for (all, list) in before.entry(code.to_string()).or_default().iter_mut().zip(here) {
                    all.extend(list);
                }
                let gap = gap_at(&c, st.d);
                let mut bad = |what: String| wrong.insert(format!("{line} {dir:+} {code} {}: {what}", st.stop.name));
                for &(name, d, x) in &things {
                    if name == "wall stop" {
                        // On the screens at the edge, facing the platform.
                        let s = js::sign(if js::abs(x) <= js::abs(x - gap) { x } else { x - gap });
                        let (from, to) = (x + s * 0.45, x + s * (0.45 + FRONT));
                        let across = [js::min(from, to), js::max(from, to)];
                        if let Some(b) = boxes.iter().find(|b| bars(b, [d - WAY, d + WAY], across, floor)) {
                            bad(format!("{name} at {:.1} looks at {:.2}×{:.2}×{:.2} at {:.1}", d - st.d, b.w, b.h, b.l, b.d - st.d));
                        }
                        continue;
                    }
                    // The side of the column it is on, and how far it stands out.
                    let hydrant = things.iter().any(|q| q.0 == "hydrant" && near(q.1, d) && near(q.2, x));
                    let way = counted(&c, code);
                    let (way, out) = match name {
                        "phone" => (way, 0.45),
                        "bottle" => (if hydrant || behind(code) { -way } else { way }, 0.45),
                        "stop" | "hydrant" => (-way, 0.45),
                        "basket" if !walled(line, code) => (-way, 0.8),
                        _ => continue,
                    };
                    let (from, to) = (d + way * out, d + way * (out + FRONT));
                    let reach = [js::min(from, to), js::max(from, to)];
                    // The foot of its own column may be wider than the shaft.
                    let own = |b: &BoxCall| js::abs(b.d - d) <= b.l / 2. && js::abs(b.x - x) <= b.w / 2.;
                    // Thin sheets and posts of a wall right behind the column.
                    let wall = |b: &BoxCall| js::abs(b.w) < 0.1 && js::abs(b.x - x) > 0.15;
                    if let Some(b) = boxes.iter().find(|b| !own(b) && !wall(b) && bars(b, reach, [x - WAY, x + WAY], floor)) {
                        bad(format!("{name} at {:.1} looks at {:.2}×{:.2}×{:.2} at {:.1}", d - st.d, b.w, b.h, b.l, b.d - st.d));
                    }
                    // The doors and the tactile strip before them.
                    let edge = js::min(js::abs(x), js::abs(x - gap)) - js::abs(st.edge);
                    if edge < 1. {
                        bad(format!("{name} at {:.1} is {edge:.2} m from the edge", d - st.d));
                    }
                }
                let rows: Vec<Thing> = things.iter().filter(|p| p.0 == "vending").copied().collect();
                let half = sold.map_or(0., |paint| paint.len() as f64 * 0.62);
                for &(_, d, x) in &rows {
                    let island = spans.iter().find(|p| x > p[0] && x < p[1]);
                    // A row across the island looks along it, and so does the red
                    // booth of Uiwang, the way the trains of the down line go.
                    let across = ahead(line, code).map(|way| way * island.map_or(1., |&span| along(&c, &st, span, 0., false)));
                    let across = if code == "P152" { Some(c.dir) } else { across };
                    if let Some(s) = across {
                        let (from, to) = (d + s * 0.46, d + s * (0.46 + FRONT));
                        let reach = [js::min(from, to), js::max(from, to)];
                        // Side by side across the platform they stand closer.
                        let wide = half / 0.62 * 0.58 - 0.07;
                        if let Some(b) = boxes.iter().find(|b| bars(b, reach, [x - wide, x + wide], floor)) {
                            bad(format!("machines at {:.1} look at {:.2}×{:.2}×{:.2} at {:.1}", d - st.d, b.w, b.h, b.l, b.d - st.d));
                        }
                        continue;
                    }
                    let Some(s) = facing(&boxes, d, x) else {
                        bad(format!("machines at {:.1} have no front", d - st.d));
                        continue;
                    };
                    let (from, to) = (x + s * 0.6, x + s * (0.6 + FRONT));
                    let across = [js::min(from, to), js::max(from, to)];
                    if let Some(b) = boxes.iter().find(|b| bars(b, [d - 0.5, d + 0.5], across, floor)) {
                        bad(format!("machines at {:.1} look at {:.2}×{:.2}×{:.2} at {:.1}", d - st.d, b.w, b.h, b.l, b.d - st.d));
                    }
                    // One row on a platform.
                    let second = |b: &&BoxCall| {
                        machine(b) && js::abs(b.x - x) < 3.5 && !rows.iter().any(|q| js::abs(b.x - q.2) < 0.2 && js::abs(b.d - q.1) < half + 0.7)
                    };
                    if let Some(b) = boxes.iter().find(second) {
                        bad(format!("machines at {:.1} and again at {:.1}", d - st.d, b.d - st.d));
                    }
                }
            }
        }
    }
    assert!(compared > 40, "only {compared} islands were seen from both directions");
    for code in GATES {
        assert!(railed.contains(code), "the railings of {code} were not seen from both directions");
    }
    assert!(wrong.is_empty() && moved.is_empty(), "{wrong:#?}\n{moved:#?}");
}

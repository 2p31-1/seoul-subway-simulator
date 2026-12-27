//! Lines that call at the same platforms and draw a model of the station each: the same
//! things have to stand at the same places and look the same way. `one_model.rs` has the
//! platforms that Line 4 and the Suin-Bundang Line share.
use super::super::shared_ground::courses;
use super::PLACED;
use super::clear::{Drawn, drawn};
use crate::course::Course;
use crate::js;
use crate::material::{Surfaces, WEB_LOOK};
use crate::scene::lane_station::on_map;
use crate::scene::station::Station;
use crate::seoul::network::{Database, seoul_network};
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

/// The two tracks of a station are surveyed apart. The limit of `both_things.rs`.
const SAME: f64 = 5.;
/// Platforms of their own under one number, not the same ones seen twice: at Gajwa those
/// of the trains for Yongsan are below ground, at Susaek the pairs are 27 m apart.
const OWN: [&str; 2] = ["K315", "K317"];
/// Digital Media City and Korea Aerospace University: only the island of platforms 2 and 3
/// is one for the trains for Seoul Station and those for Yongsan.
const ISLAND: [&str; 2] = ["K316", "K318"];
/// How far the middles of one island may be apart in two models, as in `clear.rs`.
const ISLE: f64 = 3.;
/// The middle of Munsan is the stop node of the leading cab, at one end of the platforms
/// for the trains to Seoul and at the other for those to Imjingang (187 m).
const ELSEWHERE: [&str; 1] = ["K335"];

#[derive(Clone, Copy)]
struct Seen {
    name: &'static str,
    ground: [f64; 2],
    /// Metres along the travel from the middle of the station and to the right of it from the
    /// middle of the platform.
    here: [f64; 2],
    platform: usize,
    /// Which way it looks, along and to the right. Nothing for a mere place.
    look: Option<[f64; 2]>,
}
struct Model {
    by: String,
    middle: [f64; 2],
    ahead: [f64; 2],
    platforms: usize,
    /// The middle of each platform on the ground.
    mids: Vec<[f64; 2]>,
    list: Vec<Seen>,
}
fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn apart(a: [f64; 2], b: [f64; 2]) -> f64 {
    js::hypot(&[a[0] - b[0], a[1] - b[1]])
}
fn model(by: String, Drawn { c, st, things, looks, floors, .. }: Drawn) -> Model {
    let frame = c.frame(st.d);
    let (middle, ahead) = ([frame.x, frame.z], [frame.dx, frame.dz]);
    // From left to right of the train.
    let mut floors: Vec<[f64; 2]> = floors.iter().map(|f| f.map(|x| x * c.layout_sign(st.d))).map(|[p, q]| [js::min(p, q), js::max(p, q)]).collect();
    floors.sort_by(|p, q| p[0].total_cmp(&q[0]));
    floors.dedup_by(|p, q| apart(*p, *q) < 0.01_f64);
    let place = |name: &'static str, d: f64, x: f64, look: Option<[f64; 2]>| {
        let side = c.layout_sign(d);
        let p = c.place(d, x * side, 0.);
        let right = x * side;
        // The gap between the tracks may change along a platform: the nearest one.
        let off = |f: &[f64; 2]| js::max(0., js::max(f[0] - right, right - f[1]));
        let platform = (0..floors.len()).min_by(|&i, &j| off(&floors[i]).total_cmp(&off(&floors[j]))).unwrap_or(0);
        let axis = floors.get(platform).map_or(0., |f| (f[0] + f[1]) / 2.);
        Seen { name, ground: [p.x, p.z], here: [d - st.d, right - axis], platform, look: look.map(|[u, v]| [u, v * side]) }
    };
    // The ends of the screen doors go by the length of the train.
    let still = things.iter().filter(|t| !matches!(t.0, "closing" | "wall stop"));
    let mut list: Vec<Seen> = still.map(|&(name, d, x)| place(name, d, x, None)).collect();
    list.extend(looks.iter().map(|&(d, x, way)| place("the way of a thing", d, x, Some(way))));
    let mid = |f: &[f64; 2]| {
        let p = c.place(st.d, (f[0] + f[1]) / 2., 0.);
        [p.x, p.z]
    };
    Model { by, middle, ahead, platforms: floors.len(), mids: floors.iter().map(mid).collect(), list }
}
/// Of two models the platforms that both have, and what is on them.
fn common(a: &Model, b: &Model) -> [Model; 2] {
    [(a, b), (b, a)].map(|(own, other)| {
        let both = |i: &usize| other.mids.iter().any(|q| apart(own.mids[*i], *q) < ISLE);
        let kept: Vec<usize> = (0..own.platforms).filter(both).collect();
        let on = |p: &Seen| kept.iter().position(|i| *i == p.platform).map(|platform| Seen { platform, ..*p });
        Model {
            by: own.by.clone(),
            middle: own.middle,
            ahead: own.ahead,
            platforms: kept.len(),
            mids: kept.iter().map(|&i| own.mids[i]).collect(),
            list: own.list.iter().filter_map(on).collect(),
        }
    })
}
/// What differs between two models, by their places on the ground or, if one of them stands
/// `shifted` along the line, by those from the middle of the station.
fn differ(a: &Model, b: &Model, shifted: bool) -> Vec<String> {
    let turned = dot(a.ahead, b.ahead) < 0.;
    let turn = if turned { -1. } else { 1. };
    let between = dot([b.middle[0] - a.middle[0], b.middle[1] - a.middle[1]], a.ahead);
    let one = |p: &Seen, q: &Seen| {
        let near = if !shifted {
            apart(p.ground, q.ground)
        } else if a.platforms > 0 {
            let there = if turned { b.platforms - 1 - q.platform } else { q.platform };
            if there != p.platform {
                return false;
            }
            apart(p.here, q.here.map(|v| v * turn))
        } else {
            // No list of the platforms: along the line only the shift is taken off.
            let back: [f64; 2] = std::array::from_fn(|k| q.ground[k] - a.ahead[k] * between);
            apart(p.ground, back)
        };
        let alike = match (p.look, q.look) {
            (Some(l), Some(m)) => dot(l, m.map(|v| v * turn)) > 0.9,
            _ => true,
        };
        p.name == q.name && near < SAME && alike
    };
    let mut out = vec![];
    if a.platforms != b.platforms {
        out.push(format!("{} platforms of {}, {} of {}", a.platforms, a.by, b.platforms, b.by));
        return out;
    }
    let names: HashSet<&str> = a.list.iter().chain(&b.list).map(|p| p.name).collect();
    for name in names {
        let [m, n] = [a, b].map(|m| m.list.iter().filter(|p| p.name == name).count());
        if m != n {
            out.push(format!("{name}: {m} for {}, {n} for {}", a.by, b.by));
        }
    }
    let gone = |p: &Seen, by: &str| format!("{} of {by} at {:.1}, {:.1} of platform {}", p.name, p.here[0], p.here[1], p.platform);
    out.extend(a.list.iter().filter(|p| !b.list.iter().any(|q| one(p, q))).map(|p| gone(p, &a.by)));
    out.extend(b.list.iter().filter(|q| !a.list.iter().any(|p| one(p, q))).map(|q| gone(q, &b.by)));
    out
}

/// Draws the stations that two of the `lines` call at, once for each model, and holds all of
/// a station against the one of the first line that runs the same way. `on`: as on the shared
/// map, also the lines that are not on it yet. `least`: stations and things.
fn same(lines: &[&str], part: fn(&str) -> bool, on: bool, least: [usize; 2]) {
    if WEB_LOOK {
        return;
    }
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let kit = Surfaces::open();
    // The app has the trees before any station (`Grounds::new`).
    crate::scene::seoul_facades::load_seoul_trees(&kit);
    let calls = |code: &str| lines.iter().filter(|line| db.route(line).stops.iter().any(|s| s.code == code)).count();
    let mut seen = HashSet::new();
    let mut models: BTreeMap<String, Vec<(bool, Model)>> = BTreeMap::new();
    let mut met = HashSet::new();
    for (&line, dir) in lines.iter().flat_map(|line| [(line, 1_f64), (line, -1_f64)]) {
        let mut courses: Vec<Arc<Course>> = courses(&db, line, dir);
        let c = if on { courses.pop().expect("a course") } else { courses.swap_remove(0) };
        for st in c.stations.iter().filter(|st| !st.absent && !OWN.contains(&&*st.stop.code) && part(&st.stop.code) && calls(&st.stop.code) > 1) {
            let code = st.stop.code.clone();
            met.insert(code.clone());
            let stand = on_map(&c, st);
            let key = stand.as_ref().map_or_else(
                || (c.line.code.clone(), c.dir > 0., st.index),
                |s| (s.home.course.line.code.clone(), s.home.course.dir > 0., s.st.index),
            );
            if !seen.insert(key) {
                continue;
            }
            PLACED.with_borrow_mut(Vec::clear);
            drop(drawn());
            drop(Station::new(&c, &kit, st, &net));
            let drawn = drawn().unwrap_or_else(|| panic!("{line} {dir:+} {code}: nothing drawn"));
            models.entry(code).or_default().push((drawn.c.line.shared, model(format!("{line} {dir:+}"), drawn)));
        }
    }
    let (mut wrong, mut held) = (vec![], 0_usize);
    for (code, list) in &models {
        for (i, (shared, b)) in list.iter().enumerate().skip(1) {
            let before = &list[..i];
            let line = |m: &Model| m.by.split(' ').next().map(str::to_string);
            // Both directions of a line are for `both_ways.rs` and `clear.rs`.
            let others: Vec<&Model> = before.iter().map(|m| &m.1).filter(|a| line(a) != line(b)).collect();
            let Some(&a) = others.iter().find(|a| dot(a.ahead, b.ahead) > 0.).or(others.first()) else { continue };
            let island = ISLAND.contains(&&**code).then(|| common(a, b));
            let (a, b) = island.as_ref().map_or((a, b), |[a, b]| (a, b));
            if island.is_some() && a.platforms != 1 {
                wrong.push(format!("{code}: {} platforms are common to {} and {}", a.platforms, a.by, b.by));
                continue;
            }
            held += a.list.len();
            let shift = dot([b.middle[0] - a.middle[0], b.middle[1] - a.middle[1]], a.ahead);
            let ground = differ(a, b, false);
            if ground.is_empty() {
                continue;
            }
            let own = differ(a, b, true);
            // The model itself stands on other ground, which is no fault of the things.
            if own.is_empty() && js::abs(shift) > 1. && (!shared || ELSEWHERE.contains(&&**code)) {
                println!("{code}: the model of {} stands {shift:.1} m along from that of {}", b.by, a.by);
                continue;
            }
            let list = if js::abs(shift) > 1. { own } else { ground };
            wrong.push(format!("{code}, {} against {}, {shift:.1} m along: {list:#?}", b.by, a.by));
        }
    }
    println!("{lines:?} on the shared map {on}: {} stations, {held} things held against others", met.len());
    // 모두 한 지도를 쓰면 역마다 모형이 하나라 견줄 짝이 없다.
    let shared = models.values().flatten().all(|m| m.0);
    let least = [least[0], if shared { 0 } else { least[1] }];
    assert!(met.len() >= least[0] && held >= least[1], "{lines:?}: {} stations, {held} things", met.len());
    assert!(wrong.is_empty(), "{wrong:#?}");
}

const LINE_ONE: [&str; 4] = ["K1", "K1S", "K1D", "K1G"];
fn north(code: &str) -> bool {
    code.starts_with("10") || code.starts_with("11")
}
fn south(code: &str) -> bool {
    code.starts_with('P')
}
// One test for each group of lines, so that they run at the same time.
#[test]
fn munsan_looks_the_same_from_the_trains_to_seoul_and_to_imjingang() {
    same(&["Kc", "KcS", "KcN", "KcD"], |_| true, false, [19, 8]);
}
#[test]
fn the_branches_of_line_1_see_the_same_things_north_of_seokgye() {
    same(&LINE_ONE, north, false, [23, 20]);
}
#[test]
fn the_branches_of_line_1_see_the_same_things_in_the_city() {
    same(&LINE_ONE, |code| !north(code) && !south(code), false, [22, 20]);
}
#[test]
fn the_branches_of_line_1_see_the_same_things_south_of_guro() {
    same(&LINE_ONE, south, false, [16, 20]);
}
#[test]
fn the_branches_of_line_1_see_the_same_things_on_the_shared_map() {
    same(&LINE_ONE, |_| true, true, [61, 0]);
}
#[test]
fn the_other_branches_see_the_same_things() {
    same(&["Kf", "KfG"], |_| true, false, [21, 0]);
    same(&["Kc", "Kf"], |code| matches!(code, "K118" | "K119"), false, [2, 0]);
    same(&["Kj", "KjD"], |_| true, false, [15, 0]);
    same(&["K5", "K5M"], |_| true, false, [39, 0]);
}
/// What is at the columns of the first station with this number, on the ground, and from
/// that model: is a place within the length and the width of its platforms.
fn at_columns(c: &Arc<Course>, code: &str, db: &Arc<Database>, kit: &Arc<Surfaces>) -> (Vec<(&'static str, [f64; 2])>, impl Fn([f64; 2]) -> bool + use<>) {
    const COLUMN: [&str; 7] = ["phone", "stop", "hydrant", "bottle", "basket", "camera", "speaker"];
    let st = c.stations.iter().find(|st| st.stop.code == code).expect("a station with this number");
    PLACED.with_borrow_mut(Vec::clear);
    drop(drawn());
    drop(Station::new(c, kit, st, &seoul_network(db)));
    let Drawn { c, st, things, floors, .. } = drawn().expect("a model");
    let list = things.iter().filter(|t| COLUMN.contains(&t.0)).map(|&(name, d, x)| {
        let p = c.place(d, x * c.layout_sign(d), 0.);
        (name, [p.x, p.z])
    });
    let list = list.collect();
    let within = move |p: [f64; 2]| {
        let f = c.frame(st.d);
        let (ahead, off) = ([f.dx, f.dz], [p[0] - f.x, p[1] - f.z]);
        let x = (off[1] * ahead[0] - off[0] * ahead[1]) * c.layout_sign(st.d);
        js::abs(dot(off, ahead)) < st.half && floors.iter().any(|f| x > js::min(f[0], f[1]) && x < js::max(f[0], f[1]))
    };
    (list, within)
}
/// Seongsu: the trains of the branch stop at the outer faces of the two islands of the loop,
/// 99 m from the middle or, on the shared map, in the middle, and draw the part of the islands
/// beside them as a model of their own, also on the shared map (`own_stops`). On that part stands what the loop has there, and
/// nothing else.
#[test]
fn the_branch_at_seongsu_sees_the_things_of_the_islands_of_line_2() {
    if WEB_LOOK {
        return;
    }
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let kit = Surfaces::open();
    let mut wrong = vec![];
    for dir in [1_f64, -1_f64] {
        let [loops, branches] = ["K2", "K2S"].map(|line| courses(&db, line, dir));
        // As the trains run now, and on the shared map.
        for (map, a, b) in [("now", loops.first(), branches.first()), ("shared", loops.last(), branches.last())] {
            let (a, b) = (a.expect("a course"), b.expect("a course"));
            let (there, _) = at_columns(a, "211", &db, &kit);
            let (here, within) = at_columns(b, "211", &db, &kit);
            assert!(["phone", "basket"].iter().all(|name| there.iter().any(|t| t.0 == *name)), "{map} {dir:+}: {there:?}");
            let missing = |p: &(&str, [f64; 2]), list: &[(&str, [f64; 2])]| !list.iter().any(|q| q.0 == p.0 && apart(p.1, q.1) < SAME);
            wrong.extend(here.iter().filter(|p| missing(p, &there)).map(|p| format!("{map} {dir:+}: only the branch has {p:?}")));
            wrong.extend(there.iter().filter(|p| within(p.1) && missing(p, &here)).map(|p| format!("{map} {dir:+}: the branch lacks {p:?}")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

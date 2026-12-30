//! Lines whose two directions have a model of their own at each station: the
//! same things have to stand on the same ground in both.
use super::clear::{Drawn, drawn};
use super::{PLACED, fit, shop, vending};
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::Network;
use crate::material::Surfaces;
use crate::scene::geometry::BoxCall;
use crate::scene::lane_station::on_map;
use crate::scene::other_lines::partners;
use crate::scene::platform_access::below_concourse;
use crate::scene::station::Station;
use crate::scene::stations::gyeongin_halls::form_of;
use crate::scene::way::gap_at;
use crate::seoul::network::{Database, departure, make_departure, seoul_network};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

fn courses(db: &Arc<Database>, line: &str) -> [Arc<Course>; 2] {
    [1., -1.].map(|dir| {
        let start = if dir > 0. || line == "K2" { 0 } else { db.route(line).stops.len() - 1 };
        let (plan, tracks) = departure(db, line, start, dir, None, None);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    })
}
/// The course a station is drawn on. The lane of a pair counts as its own.
fn home(c: &Arc<Course>, st: &Platform) -> String {
    let stand = on_map(c, st);
    let c = stand.as_ref().map_or(c, |s| &s.home.course);
    let lane = if c.track.lane.is_some() { " lane" } else { "" };
    format!("{} {:+}{lane}", c.line.code, c.dir)
}

/// A list to read: `cargo test … where_each_station_is_drawn -- --ignored --nocapture`.
#[test]
#[ignore]
fn where_each_station_is_drawn() {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    // The models of one station, over all the lines that call there.
    let mut models: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for line in seoul_network(&db).iter() {
        let [down, up] = courses(&db, &line.code);
        for st in &down.stations {
            let key = format!("{} {}", st.stop.code, st.stop.name);
            // The stations of the Eungam loop are on the way once or twice.
            let back = up.stations.iter().filter(|s| s.stop.code == st.stop.code && s.stop.name == st.stop.name);
            let one = home(&down, st);
            let two: BTreeSet<String> = back.map(|s| home(&up, s)).collect();
            let both = two.contains(&one);
            let two: Vec<_> = two.into_iter().collect();
            let beside: BTreeSet<_> = partners(&down, &st.stop.name).iter().map(|(o, _)| o.line.code.clone()).collect();
            let absent = if st.absent { ", no platform" } else { "" };
            println!("{}\t{key}\t{}\t{one} | {}\tbeside {beside:?}{absent}", line.code, if both { "shared" } else { "apart" }, two.join(", "));
            models.entry(key).or_default().extend(two.into_iter().chain([one]));
        }
    }
    println!("\nstations with more than one model:");
    for (key, list) in models.iter().filter(|(_, list)| list.len() > 1) {
        println!("{key}\t{}", list.iter().cloned().collect::<Vec<_>>().join(", "));
    }
}

type Seen = (&'static str, f64, f64);
/// Metres from the middle of the station towards the end of the line, and across.
fn ground(c: &Course, st: &Platform, d: f64, x: f64) -> [f64; 2] {
    [(d - st.d) * c.dir, (x - gap_at(c, st.d) / 2.) * c.layout_sign(d) * c.dir]
}
/// The things of the tables, and the machines drawn as boxes of `vendors`.
fn things(c: &Arc<Course>, st: &Platform, kit: &Arc<Surfaces>, net: &Network) -> Vec<Seen> {
    PLACED.with_borrow_mut(Vec::clear);
    drop(drawn());
    drop(Station::new(c, kit, st, net));
    let Some(Drawn { c, st, boxes, things, .. }) = drawn() else { return vec![] };
    let kinds = ["vending", "shop", "basket", "phone", "stop", "hydrant", "bottle"];
    let near = |a: f64, b: f64| js::abs(a - b) < 0.001;
    let machines = boxes.iter().filter(|b| near(b.w, 0.78) && near(b.h, 1.84) && near(b.l, 1.14)).map(|b| ("machine", b.d, b.x));
    let listed = things.iter().filter(|t| kinds.contains(&t.0)).copied();
    let on_ground = |(name, d, x): Seen| {
        let [u, v] = ground(&c, &st, d, x);
        (name, u, v)
    };
    listed.chain(machines).map(on_ground).collect()
}
/// Side platforms, and Ichon, whose machines stand by the walls below ground.
#[test]
fn the_things_by_the_walls_stand_still() {
    // The two tracks are surveyed apart, and a machine keeps clear of the posters.
    const ALONG: f64 = 5.;
    const ACROSS: f64 = 1.5;
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let kit = Surfaces::open();
    // The app has the trees before any station (`Grounds::new`).
    crate::scene::seoul_facades::load_seoul_trees(&kit);
    let (mut compared, mut moved, mut ichon) = (0, vec![], 0);
    for line in ["K1", "K1S", "K4", "Kd"] {
        let [down, up] = courses(&db, line);
        for st in &down.stations {
            let code = &*st.stop.code;
            let side = |s: &Platform| s.outside && s.layout.as_deref() == Some("side");
            let Some(back) = up.stations.iter().find(|s| s.stop.code == st.stop.code) else { continue };
            let known = fit(line, code).is_some() || vending(line, code).is_some() || shop(code).is_some();
            if code != "430" && !(known && side(st) && side(back)) {
                continue;
            }
            let [one, two] = [(&down, st), (&up, back)].map(|(c, st)| things(c, st, &kit, &net));
            compared += one.len();
            if code == "430" {
                ichon += one.len().min(two.len());
            }
            for (here, there, way) in [(&one, &two, 1), (&two, &one, -1)] {
                for t in here {
                    let same = |o: &&Seen| o.0 == t.0 && js::abs(o.1 - t.1) < ALONG && js::abs(o.2 - t.2) < ACROSS;
                    if !there.iter().any(|o| same(&o)) {
                        moved.push(format!("{line} {code} {}: {} at {:.1}, {:.1} is seen from {way:+} only", st.stop.name, t.0, t.1, t.2));
                    }
                }
            }
        }
    }
    println!("{compared} things");
    assert!(compared > 0 && ichon > 0, "{compared} things, {ichon} at Ichon");
    assert!(moved.is_empty(), "{} moved: {moved:#?}", moved.len());
}

/// What is sold or stored, by the size of its box.
fn stored(b: &BoxCall) -> Option<&'static str> {
    let near = |a: f64, b: f64| js::abs(a - b) < 0.001;
    let sized = |w: f64, h: f64, l: f64| near(b.w, w) && near(b.h, h) && (l == 0. || near(b.l, l));
    if sized(0.78, 1.84, 1.14) || sized(0.8, 1.84, 1.12) {
        Some("machine")
    } else if sized(0.04, 2.14, 0.) {
        Some("booth")
    } else if sized(2., 0.14, 3.4) {
        Some("shop")
    } else {
        sized(0.56, 1.95, 0.92).then_some("locker")
    }
}
/// The stairs of `open_station::stairs` take 7.8 m on either side of the middle
/// of the platform, and the strip before their foot ends at 9.07 m. They rise or
/// fall the way the train goes, so their foot may be at either end. Nothing
/// that is sold or stored stands within two metres of that strip, at whichever
/// end it is.
#[test]
fn nothing_is_sold_before_the_stairs() {
    const ROOM: f64 = 11.07;
    // Stairs and rows of their own, which count along the line already.
    const OWN: [&str; 7] = ["136", "139", "140", "141", "142", "161", "P149"];
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let kit = Surfaces::open();
    // The app has the trees before any station (`Grounds::new`).
    crate::scene::seoul_facades::load_seoul_trees(&kit);
    let mut nearest: BTreeMap<String, f64> = BTreeMap::new();
    let mut close = vec![];
    for line in ["K1", "K1S", "K1D", "K4", "Kd"] {
        for c in courses(&db, line) {
            for st in &c.stations {
                let code = &*st.stop.code;
                // The flights of a hall over the tracks stand still already. They are asked in
                // `nothing_is_sold_before_the_stairs_of_a_hall`.
                let hall = line.starts_with("K1") && !below_concourse(st) && form_of(code).is_some_and(|form| form.hall.is_some());
                if st.absent || hall || OWN.contains(&code) || &*st.stop.name == "금정" || !st.outside && code != "430" {
                    continue;
                }
                PLACED.with_borrow_mut(Vec::clear);
                drop(drawn());
                drop(Station::new(&c, &kit, st, &net));
                let Some(Drawn { st, boxes, floors, .. }) = drawn() else { continue };
                // The machines on the square before the station (`station_front`)
                // are no part of a platform.
                let on = |x: f64| floors.is_empty() || floors.iter().any(|p| x > p[0] - 0.01 && x < p[1] + 0.01);
                for b in boxes.iter().filter(|b| on(b.x)) {
                    let Some(what) = stored(b) else { continue };
                    let free = js::abs(b.d - st.d) - b.l / 2.;
                    let least = nearest.entry(format!("{line} {} {} {what}", st.stop.code, st.stop.name)).or_insert(f64::INFINITY);
                    *least = js::min(*least, free);
                    if free < ROOM {
                        close.push(format!("{line} {:+} {} {}: {what} at {:.1}", c.dir, st.stop.code, st.stop.name, b.d - st.d));
                    }
                }
            }
        }
    }
    for (thing, free) in &nearest {
        println!("{thing}: {free:.1} m from the middle of the stairs");
    }
    for code in ["100", "412", "430", "450", "455"] {
        assert!(nearest.keys().any(|k| k.split(' ').nth(1) == Some(code)), "nothing seen at {code}");
    }
    assert!(close.is_empty(), "{} too close: {close:#?}", close.len());
}

/// The stairs to a hall over the tracks of Line 1 are asked where they are drawn, those of
/// Noryangjin, Yeongdeungpo, Sindorim, Guro and Geumjeong too, which have files of their own.
/// Guil and Incheon have none on the platforms. Nothing that is sold or stored, and none of the
/// things at the end of a platform, stands in the flight or within two metres of the strip
/// before its foot, or of the foot where there is no strip. What stands beyond the head, below the
/// hall, blocks nobody, but it is seen all the same. The panel of the gate at the edge of a
/// platform is in the way only where it reaches in front of the flight.
#[test]
fn nothing_is_sold_before_the_stairs_of_a_hall() {
    const OWN: [&str; 6] = ["136", "139", "140", "141", "P149", "443"];
    const FREE: f64 = 2.;
    const ENDS: [&str; 7] = ["gate", "steps", "stripes", "hut", "danger", "warning", "closing"];
    // Half of the widest flight of `gyeongin.rs` (`flight_width`, 3.8 m), with the rails outside it.
    const HALF: f64 = 3.8 / 2. + 0.24;
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let kit = Surfaces::open();
    // The app has the trees before any station (`Grounds::new`).
    crate::scene::seoul_facades::load_seoul_trees(&kit);
    let mut nearest: BTreeMap<String, f64> = BTreeMap::new();
    // Stations with a thing on the platform of a flight, wherever it stands along it.
    let mut seen = BTreeSet::new();
    let mut asked = BTreeSet::new();
    let mut unasked = BTreeSet::new();
    let mut close = vec![];
    for line in ["K1", "K1S", "K1D", "K4"] {
        for c in courses(&db, line) {
            for st in &c.stations {
                let code = &*st.stop.code;
                let hall = line != "K4" && !below_concourse(st) && form_of(code).is_some_and(|form| form.hall.is_some());
                if st.absent || !hall && !OWN.contains(&code) {
                    continue;
                }
                PLACED.with_borrow_mut(Vec::clear);
                drop(drawn());
                drop(Station::new(&c, &kit, st, &net));
                let Some(Drawn { st, boxes, floors, flights, things, .. }) = drawn() else { continue };
                if flights.is_empty() {
                    unasked.insert(format!("{line} {} {}", st.stop.code, st.stop.name));
                    continue;
                }
                asked.insert(st.stop.code.to_string());
                let floor = |x: f64| floors.iter().position(|p| x > p[0] - 0.01 && x < p[1] + 0.01);
                let sold = boxes.iter().filter_map(|b| Some((stored(b)?, b.d, b.x, b.l / 2.)));
                let ends = things.iter().filter(|p| ENDS.contains(&p.0)).map(|p| (p.0, p.1, p.2, 0.));
                for (what, d, x, half) in sold.chain(ends) {
                    // The machines on the square before the station are on no platform.
                    if !floors.is_empty() && floor(x).is_none() {
                        continue;
                    }
                    // Yeongdeungpo gives no list of its platforms.
                    let same = |u: f64| if floors.is_empty() { js::abs(u - x) < 6. } else { floor(u) == floor(x) };
                    for &[foot, head, middle, strip] in flights.iter().filter(|p| same(p[2])) {
                        seen.insert(code.to_string());
                        // The width of the flights with files of their own is not known here.
                        if what == "warning" && !OWN.contains(&code) && js::abs(x - middle) > HALF {
                            continue;
                        }
                        let before = foot + js::sign(foot - head) * strip;
                        // Beyond the head there is the wall of the hall.
                        let past = js::sign(foot - head) * (d - before) - half;
                        let behind = js::sign(head - foot) * (d - head) - half;
                        if behind > -0.01 {
                            continue;
                        }
                        let least = nearest.entry(format!("{line} {} {} {what}", st.stop.code, st.stop.name)).or_insert(f64::INFINITY);
                        *least = js::min(*least, past);
                        if past < FREE {
                            let (at, foot) = (d - st.d, foot - st.d);
                            close.push(format!("{line} {:+} {} {}: {what} at {at:.1}, foot at {foot:.1}", c.dir, st.stop.code, st.stop.name));
                        }
                    }
                }
            }
        }
    }
    for (thing, free) in &nearest {
        println!("{thing}: {free:.1} m from the strip");
    }
    println!("{} asked, without flights of their own: {unasked:?}", asked.len());
    for code in OWN {
        assert!(asked.contains(code), "no flight seen at {code}: {asked:?}");
    }
    for code in ["143", "144", "149", "150", "151", "158", "P142", "P150", "P151", "P159", "P164"] {
        assert!(asked.contains(code), "no flight seen at {code}: {asked:?}");
        assert!(seen.contains(code), "nothing seen at {code}");
    }
    assert!(close.is_empty(), "{} too close: {close:#?}", close.len());
}

/// Both directions see one platform with a wall on the shared map, so its bays are counted one
/// way there, whether or not the trains of the line run on that map yet.
#[test]
fn bays_beside_a_wall_are_counted_one_way_on_the_shared_map() {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let mut wrong: Vec<String> = vec![];
    for line in ["K1", "K1S", "K4", "Kd"] {
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { db.route(line).stops.len() - 1 };
            let (plan, tracks) = make_departure(&db, line, start, dir, None, None, true);
            let c = Course::new(&plan.line, dir, &tracks);
            for st in c.stations.iter().filter(|st| !st.absent) {
                let way: f64 = super::along(&c, st, [-30.0_f64, 30.0_f64], 1.0_f64, false);
                if way != 1.0_f64 {
                    wrong.push(format!("{line} {dir} {}: {way}", st.stop.name));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

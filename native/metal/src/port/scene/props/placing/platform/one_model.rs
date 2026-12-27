//! Stations that trains of two lines call at, and the walls of the stations that both
//! directions see in one model. On the shared map Line 4 lays the platforms from Hanyang
//! University at Ansan to Oido for the Suin-Bundang Line as well.
use super::super::shared_ground::courses;
use super::PLACED;
use super::clear::{Drawn, drawn};
use super::under::{beside_board, things};
use crate::course::Course;
use crate::js;
use crate::lines::Network;
use crate::material::{Surfaces, WEB_LOOK};
use crate::scene::station::Station;
use crate::scene::wayside::cross_section;
use crate::seoul::network::{Database, seoul_network};
use std::sync::Arc;

/// The course on the shared map, whether or not the trains run on it yet.
fn shared(db: &Arc<Database>, line: &str, dir: f64) -> Arc<Course> {
    courses(db, line, dir).pop().expect("a course")
}
/// The station as it is drawn for a train of the course, and what stands on its platforms.
fn built(c: &Arc<Course>, name: &str, kit: &Arc<Surfaces>, net: &Network) -> (Station, Drawn) {
    let st = c.stations.iter().find(|s| s.stop.name == name && !s.absent).unwrap_or_else(|| panic!("{} has no {name}", c.line.code));
    PLACED.with_borrow_mut(Vec::clear);
    drop(drawn());
    let station = Station::new(c, kit, st, net);
    (station, drawn().unwrap_or_else(|| panic!("{} {name}: no platforms", c.line.code)))
}
/// Where a place of a model lies on the ground.
fn ground(model: &Drawn, d: f64, x: f64) -> [f64; 2] {
    let p = model.c.place(d, x * model.c.layout_sign(d), 0.0_f64);
    [p.x, p.z]
}
fn apart(p: [f64; 2], q: [f64; 2]) -> f64 {
    js::hypot(&[p[0] - q[0], p[1] - q[1]])
}

/// Trains of both lines and of both directions pass the same things at the same places, and
/// each of them is there once.
#[test]
fn two_lines_see_one_set_of_things() {
    const NAMES: [&str; 8] = ["한대앞", "중앙", "고잔", "초지", "안산", "신길온천", "정왕", "오이도"];
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let kit = Surfaces::open();
    crate::scene::seoul_facades::load_seoul_trees(&kit);
    let trains = [("K4", 1.0_f64), ("K4", -1.0_f64), ("Kd", 1.0_f64), ("Kd", -1.0_f64)].map(|(line, dir)| (line, dir, shared(&db, line, dir)));
    let mut wrong: Vec<String> = vec![];
    for name in NAMES {
        let mut first: Vec<(&str, [f64; 2])> = vec![];
        for (line, dir, c) in &trains {
            let (_, model) = built(c, name, &kit, &net);
            let all: Vec<(&str, [f64; 2])> = model.things.iter().map(|t| (t.0, ground(&model, t.1, t.2))).collect();
            println!("{line} {dir:+} {name}: {} things on {} {:+}", all.len(), model.c.line.code, model.c.dir);
            if &*model.c.line.code != "K4" || all.is_empty() {
                wrong.push(format!("{line} {dir:+} {name}: {} things on {}", all.len(), model.c.line.code));
            }
            for (i, (what, p)) in all.iter().enumerate() {
                if all[..i].iter().any(|(other, q)| other == what && apart(*p, *q) < 0.1_f64) {
                    wrong.push(format!("{line} {dir:+} {name}: {what} twice at {p:.1?}"));
                }
            }
            if first.is_empty() {
                first = all;
                continue;
            }
            for (here, there, whose) in [(&all, &first, "is new"), (&first, &all, "is missing")] {
                for (what, p) in here {
                    if !there.iter().any(|(other, q)| other == what && apart(*p, *q) < 0.05_f64) {
                        wrong.push(format!("{line} {dir:+} {name}: {what} at {p:.1?} {whose}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Wangsimni has an island of its own for each line, and the scene of either has both.
#[test]
fn the_islands_of_wangsimni_lie_side_by_side() {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let kit = Surfaces::open();
    crate::scene::seoul_facades::load_seoul_trees(&kit);
    let [suin, jungang] = ["Kd", "Kc"].map(|line| built(&shared(&db, line, 1.0_f64), "왕십리", &kit, &net).1);
    assert!(!suin.floors.is_empty() && !jungang.floors.is_empty());
    let mut wrong: Vec<String> = vec![];
    for [left, right] in &suin.floors {
        for x in [left + 0.3_f64, (left + right) / 2.0_f64, right - 0.3_f64] {
            for off in [-60.0_f64, -30.0_f64, 0.0_f64, 30.0_f64, 60.0_f64] {
                let p = ground(&suin, suin.st.d + off, x);
                let (e, y) = cross_section(&jungang.c, p[0], p[1], jungang.st.d);
                let on = |span: &[f64; 2]| y > span[0] && y < span[1];
                if (e - jungang.st.d).abs() < jungang.st.half && jungang.floors.iter().any(on) {
                    wrong.push(format!("{off:+.0} m, {x:.1} across is on a platform of the other line at {y:.1}"));
                }
            }
        }
    }
    for t in &suin.things {
        let p = ground(&suin, t.1, t.2);
        if let Some(o) = jungang.things.iter().find(|o| apart(p, ground(&jungang, o.1, o.2)) < 0.6_f64) {
            wrong.push(format!("{} and {} at {p:.1?}", t.0, o.0));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What the table of the walls puts beside or under a name board has one there. Trains of
/// both directions see one model, so the boards of the other direction are none.
#[test]
fn things_beside_a_name_board_have_one() {
    // Those of Line 4 that are listed without metres.
    const CODES: [&str; 10] = ["405", "406", "413", "415", "416", "418", "420", "427", "432", "435"];
    if WEB_LOOK {
        return;
    }
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let kit = Surfaces::open();
    crate::scene::seoul_facades::load_seoul_trees(&kit);
    let c = shared(&db, "K4", 1.0_f64);
    let mut wrong: Vec<String> = vec![];
    let mut looked: usize = 0;
    for code in CODES {
        let name = c.stations.iter().find(|s| &*s.stop.code == code).unwrap().stop.name.clone();
        let (station, model) = built(&c, &name, &kit, &net);
        let keys = [false, true].map(|other| station.labels.name_for(other));
        let mut boards: Vec<[f64; 3]> = vec![];
        for i in station.model.draws.iter().filter(|d| keys.contains(&d.material)).flat_map(|d| &d.instances) {
            let [x, z] = [0, 2].map(|k| f64::from(i.columns[3][k]));
            let (d, x) = cross_section(&model.c, x, z, model.st.d);
            boards.push([d, x, js::hypot(&i.columns[0].map(f64::from))]);
        }
        for t in model.things.iter().filter(|t| t.0.starts_with("under ")) {
            // Those on the same wall.
            let near = boards.iter().filter(|b| (b[1] - t.2).abs() < 1.0_f64);
            let off = near.map(|b| (b[0] - t.1).abs() - b[2] / 2.0_f64).fold(f64::INFINITY, js::min);
            println!("{code} {}: {:+.1}, {off:.2} m from the end of a board", t.0, t.1 - model.st.d);
            if off.is_finite() {
                looked += 1;
            }
            let reach = things("K4", code).iter().find(|(thing, _)| thing.name() == t.0).map_or(1.6, |&(thing, _)| beside_board(thing));
            if off.is_finite() && off > reach {
                wrong.push(format!("{code} {} at {:+.1}: {off:.2} m from a name board", t.0, t.1 - model.st.d));
            }
        }
    }
    // Both walls of most stations.
    assert!(looked >= 16, "only {looked} things on walls with boards");
    assert!(wrong.is_empty(), "{wrong:#?}");
}

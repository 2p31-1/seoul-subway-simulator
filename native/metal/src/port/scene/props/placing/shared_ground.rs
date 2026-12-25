//! Lines that share their ground pass the same things: what the scene of one has
//! built stands at the same place on the map in the scene of the other, once.
use super::super::form::Made;
use super::super::track_gear_kr::{self, Gear};
use super::super::yard_kr::{self, Yard};
use super::clipped::models;
use super::track::cable_side;
use crate::course::Course;
use crate::material::{Surfaces, WEB_LOOK};
use crate::model::Shape;
use crate::scene::clearance::Clearance;
use crate::scene::props::Lod;
use crate::scene::seoul_land::{LandData, SeoulLand};
use crate::scene::way::track_section;
use crate::seoul::city;
use crate::seoul::map::on;
use crate::seoul::network::{Database, make_departure};
use std::sync::Arc;

/// Length of the sections that the world builds.
const SECTION: f64 = 60.;

/// The course of a line as its trains run now and, while the line is not yet on the
/// map that it shares with the others and with its other direction, the one it has there.
/// Off that map each direction keeps rails of its own.
pub(super) fn courses(data: &Arc<Database>, line: &str, dir: f64) -> Vec<Arc<Course>> {
    let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
    let now = on(line);
    let course = |shared: bool| {
        let (plan, tracks) = make_departure(data, line, start, dir, None, None, shared);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    };
    if now { vec![course(true)] } else { vec![course(false), course(true)] }
}
fn station(c: &Course, name: &str) -> f64 {
    c.stations.iter().find(|s| s.stop.name == name).unwrap_or_else(|| panic!("{} has no {name}", c.line.code)).d
}
/// Where the things stand on the map that the sections from `a` to `z` hold.
fn feet(c: &Arc<Course>, made: &[Arc<Made>], [a, z]: [f64; 2]) -> Vec<[f64; 2]> {
    let kit = Surfaces::open();
    let cells = (a / SECTION).floor() as i64..=(z / SECTION).floor() as i64;
    let mut out = vec![];
    for i in cells {
        let model = track_section(c, &kit, i as f64 * SECTION, (i + 1) as f64 * SECTION).model;
        for draw in &model.draws {
            let Shape::Standard(shape) = &draw.shape else { continue };
            if made.iter().any(|m| m.first(shape)) {
                out.extend(draw.instances.iter().map(|i| [i.columns[3][0], i.columns[3][2]].map(f64::from)));
            }
        }
    }
    out
}

#[test]
fn lines_over_one_ground_pass_the_same_things() {
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let maps = LandData::load().unwrap();
    let mast = vec![yard_kr::mesh(Yard::RingMast, Lod::Mid)];
    let coil = vec![track_gear_kr::mesh(Gear::Coil)];
    let shrubs: Vec<Arc<Made>> = models().iter().flatten().cloned().collect();
    // Lines, station and metres from it, how many there are at least, and
    // whether only the app has them.
    let rows = [
        ("ring mast", &mast, ["Kc", "KcS"], "디지털미디어시티", [-60., -40.], 1, false),
        ("coil", &coil, ["K1", "K1D"], "노량진", [-120., 120.], 1, false),
        ("coil", &coil, ["Kc", "Ki"], "풍산", [-160., 160.], 1, false),
        ("coil", &coil, ["Kc", "KcS"], "디지털미디어시티", [-160., 160.], 1, true),
        ("shrub", &shrubs, ["K1G", "K1S"], "금천구청", [170., 200.], 2, true),
        ("shrub", &shrubs, ["K1S", "K1D"], "금천구청", [170., 200.], 2, true),
        ("shrub", &shrubs, ["K1", "K1S"], "신도림", [-160., -130.], 3, true),
    ];
    let mut wrong = vec![];
    for (what, made, lines, name, [a, z], least, app) in rows {
        if app && WEB_LOOK {
            continue;
        }
        let [ours, others] = lines.map(|line| courses(&data, line, 1.));
        // Both as they run now, then both on the shared map.
        let mut pairs = vec![[ours[0].clone(), others[0].clone()]];
        if ours.len().max(others.len()) > 1 {
            pairs.push([&ours, &others].map(|list| list[list.len() - 1].clone()));
        }
        for [p, q] in pairs {
            let shared = p.line.shared && q.line.shared;
            // Off the shared map Line 1 does not know the shuttle, and its rails lie elsewhere.
            if name == "금천구청" && !shared {
                println!("{what} {name} {lines:?}: not on the shared map, not compared");
                continue;
            }
            // The masts stand on the land.
            let _land = (what == "ring mast").then(|| {
                [&p, &q].map(|c| {
                    let land = SeoulLand::new(c, &maps, &Arc::new(Clearance::new(c)));
                    land.attach_verges();
                    land
                })
            });
            for (here, there) in [(&p, &q), (&q, &p)] {
                let (d, e) = (station(here, name), station(there, name));
                let own = feet(here, made, [d + a, d + z]);
                // The sections do not begin at the same places.
                let theirs = feet(there, made, [e + a - 2. * SECTION, e + z + 2. * SECTION]);
                println!("{what} {name} {} shared {shared}: {own:.1?}", here.line.code);
                if own.len() < least {
                    wrong.push(format!("{what} {name} {} shared {shared}: only {}", here.line.code, own.len()));
                }
                for p in &own {
                    let same = theirs.iter().filter(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < 0.5).count();
                    if same != 1 {
                        wrong
                            .push(format!("{what} {name} shared {shared} at {p:.1?} of {}: {same} in {}", here.line.code, there.line.code));
                    }
                }
            }
        }
    }
    // The cables keep to one side of the ground that the shuttle shares.
    let sides = ["K1G", "K1S"].map(|line| {
        let side = |c: &Arc<Course>| {
            let d = station(c, "금천구청") + 300.;
            cable_side(c, d) * c.layout_sign(d) * c.dir
        };
        courses(&data, line, 1.).iter().map(side).collect::<Vec<f64>>()
    });
    if sides[0] != sides[1] {
        wrong.push(format!("cables past Geumcheon-gu Office: {sides:?}"));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

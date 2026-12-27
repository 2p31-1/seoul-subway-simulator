//! Nothing before a station stands in the way of a train or against a platform.
//! The land knows the side tracks of the map alone (`seoul-yards`), so a place
//! on a running road passes every check that leaves things out when they are
//! drawn. This looks at the roads that each line draws, in both directions.
//! No land asks for the running roads of all lines: which of them lie in the
//! open and how high takes a `Course` of each, and most of the streets that run
//! along a road do so below a viaduct, where the things belong.
use super::foot::foot;
use super::forecourt::grounds;
use super::site;
use crate::course::{Course, Platform};
use crate::geom::v3;
use crate::js;
use crate::scene::clearance::Clearance;
use crate::scene::geometry::Batch;
use crate::scene::land::{Land, Surface};
use crate::scene::nine_loop::loop_roads;
use crate::scene::other_lines::{axis, other_roads, rise};
use crate::scene::pits::platforms;
use crate::scene::storefronts::testing::batch;
use crate::scene::way::gap_at;
use crate::scene::wayside::{cross_section, drawn_beside, road_axes};
use crate::seoul::city;
use crate::seoul::network::{Database, ROUTES, departure};
use crate::seoul::pack;
use std::collections::HashMap;

/// From the middle of a track, and from the edge of a platform.
const CLEAR: f64 = 2.35;
const ROOM: f64 = 1.;
/// A platform this far above or below the street is not beside the things on it.
const STOREY: f64 = 4.7;
/// Things further from the line than this are nowhere near its tracks.
const NEAR: f64 = 70.;

type Ground = (&'static str, Vec<[f64; 2]>);

/// Every track that the scene of a line draws at a distance along it, but for those a storey
/// or more above the street. Things stand below them, such as the cycles before exit 1 of
/// Hoeryong (#41807, #41809), and `off_the_piers` looks at what carries them.
fn roads(c: &Course, d: f64) -> Vec<f64> {
    let above = c.frame(d).y - c.surface_level(d);
    let mut out = vec![];
    if above < STOREY {
        out.extend(road_axes(c, d, true));
        out.extend(drawn_beside(c, d));
        out.extend(loop_roads(c, d));
    }
    let others = other_roads(c).filter(|(i, [a, z])| (*a..=*z).contains(&d) && above + rise(c, *i, d) < STOREY);
    out.extend(others.map(|(i, _)| axis(c, i, d)));
    out
}
/// What stands too close to the tracks and the platforms of one line.
fn faults(c: &Course, things: &[Ground]) -> Vec<String> {
    let mut nearest: Vec<(f64, f64)> = vec![(NEAR, 0.); things.len()];
    for d in js::upto(0., c.length, 20.) {
        let p = c.frame(d);
        for ((_, ground), best) in things.iter().zip(&mut nearest) {
            let [x, z] = ground[ground.len() / 2];
            let far = js::hypot(&[x - p.x, z - p.z]);
            if far < best.0 {
                *best = (far, d);
            }
        }
    }
    let beside = |st: &Platform, d: f64, q: f64| {
        let level = st.outside && !st.absent && st.platform_depth.is_some_and(|y| js::abs(y) < STOREY);
        level && js::abs(d - st.d) < st.half + ROOM && platforms(c, st).iter().any(|[left, right]| q > left - ROOM && q < right + ROOM)
    };
    let mut out = vec![];
    for ((station, ground), (_, near)) in things.iter().zip(nearest).filter(|(_, best)| best.0 < NEAR) {
        for &[x, z] in ground {
            let (d, q) = cross_section(c, x, z, near);
            if !(0. ..=c.length).contains(&d) || c.tunnel(d) {
                continue;
            }
            let gap = roads(c, d).into_iter().map(|road| js::abs(road - q)).fold(f64::INFINITY, js::min);
            if gap < CLEAR {
                out.push(format!("{} {} {station}: {gap:.2} m from a track at {x:.1}, {z:.1}", c.line.code, c.dir));
            }
            if beside(c.nearest(d), d, q) {
                out.push(format!("{} {} {station}: against a platform at {x:.1}, {z:.1}", c.line.code, c.dir));
            }
        }
    }
    out
}

/// Both directions of every line of the file, one after the other.
pub(super) fn each_course(mut look: impl FnMut(&str, Course)) {
    let file = city::read("data/seoul.json").unwrap();
    // The express of line 9 has no rails of its own in the file.
    let listed: HashMap<String, serde::de::IgnoredAny> = serde_json::from_slice(&file).unwrap();
    let without: Vec<&str> = ROUTES.iter().map(|r| r.0).filter(|key| !listed.contains_key(*key)).collect();
    assert_eq!(without, ["K9X"]);
    let db = Database::read(&file).unwrap();
    let mut seen = 0_usize;
    for (key, ..) in ROUTES.into_iter().filter(|r| listed.contains_key(r.0)) {
        for dir in [1_f64, -1_f64] {
            // The circle of line 2 begins at the same station both ways.
            let start = if dir > 0. || key == "K2" { 0_usize } else { db.route(key).stops.len() - 1_usize };
            let (plan, tracks) = departure(&db, key, start, dir, None, None);
            look(key, Course::new(&plan.line, dir, &tracks));
            seen += 1_usize;
        }
    }
    assert_eq!((listed.len(), seen), (37_usize, 74_usize));
}

#[test]
fn things_before_stations_stand_off_the_running_roads() {
    let things = grounds();
    assert!(things.len() > 40_usize);
    // The place of a cycle at exit 3 of Sosa that stood on the road back, and
    // one on the island beside it.
    let known: [Ground; 2] = [("track", vec![[-16154.5, 9224.8]]), ("island", vec![[-16154.5, 9230.3]])];
    let mut wrong = vec![];
    each_course(|key, c| {
        wrong.extend(faults(&c, &things));
        if key == "K1" {
            let [track, island] = known.each_ref().map(|k| faults(&c, std::slice::from_ref(k)));
            assert!(track.iter().any(|f| f.contains("from a track")), "{}: {track:?}", c.dir);
            assert!(island.iter().any(|f| f.contains("against a platform")), "{}: {island:?}", c.dir);
        }
    });
    assert!(wrong.is_empty(), "{} places\n{}", wrong.len(), wrong.join("\n"));
}

/// Level ground with nothing on it.
struct Open;
impl Surface for Open {
    fn ground(&self, _: f64, _: f64) -> f64 {
        5.
    }
}
impl Land for Open {
    fn water(&self, _: f64, _: f64) -> bool {
        false
    }
    fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
        false
    }
    fn rail_pier_clear(&self, _: f64, _: f64, _: f64, _: bool) -> bool {
        true
    }
}
/// A pole of the street lines and what `foot` puts beside it.
struct Pole {
    at: [f64; 2],
    things: Vec<[f64; 2]>,
}
/// Side of the squares by which the poles are found.
const CELL: f64 = 100.;
fn cell([x, z]: [f64; 2]) -> (i32, i32) {
    (js::floor(x / CELL) as i32, js::floor(z / CELL) as i32)
}
/// Every pole of the map near a station of the tables that has things.
fn dressed() -> HashMap<(i32, i32), Vec<Pole>> {
    let (power, host) = (pack::Power::open(), batch());
    let mut out: HashMap<(i32, i32), Vec<Pole>> = HashMap::new();
    for p in (0..power.count()).map(|i| power.support(i)).filter(|p| p.3 < 2_f64) {
        let at = v3(p.0, 5., p.1);
        if site(at).is_none() {
            continue;
        }
        let b = Batch::new(&host.course, &host.kit, "Poles");
        let turn = p.2 * 0.001_f64;
        foot(&b, at, [js::cos(turn), js::sin(turn)], &Open);
        let draws = b.finish().draws;
        let things: Vec<_> = draws.iter().flat_map(|d| &d.instances).map(|i| [i.columns[3][0], i.columns[3][2]].map(f64::from)).collect();
        if !things.is_empty() {
            out.entry(cell([p.0, p.1])).or_default().push(Pole { at: [p.0, p.1], things });
        }
    }
    out
}

/// The land takes no notice of a running road, but the train space of the line
/// leaves out the poles near it. What stands beside the others has to reach no
/// further than that leaves free, on a viaduct as well as on the ground.
#[test]
fn things_beside_poles_stand_off_the_running_roads() {
    let poles = dressed();
    assert!(poles.values().map(Vec::len).sum::<usize>() > 1000_usize);
    let (mut wrong, mut looked) = (vec![], 0_usize);
    each_course(|key, c| {
        let space = Clearance::new(&c);
        // The poles within 30 m, each with the nearest place of the line.
        let mut near: HashMap<[u64; 2], (f64, f64, &Pole)> = HashMap::new();
        for d in js::upto(0., c.length, 10.) {
            let p = c.frame(d);
            let (i, j) = cell([p.x, p.z]);
            for pole in (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).filter_map(|k| poles.get(&k)).flatten() {
                let far = js::hypot(&[pole.at[0] - p.x, pole.at[1] - p.z]);
                if far < 30_f64 {
                    let best = near.entry(pole.at.map(f64::to_bits)).or_insert((far, d, pole));
                    if far < best.0 {
                        *best = (far, d, pole);
                    }
                }
            }
        }
        for (_, d, pole) in near.into_values() {
            // As `powerlines` asks before it draws one.
            if c.tunnel(d) || space.floor(pole.at[0], pole.at[1], 3.2, 3.2, 0.) != f64::NEG_INFINITY {
                continue;
            }
            looked += 1_usize;
            for &[x, z] in &pole.things {
                let (d, q) = cross_section(&c, x, z, d);
                let gap = js::min(js::abs(q), js::abs(q - gap_at(&c, d)));
                if gap < CLEAR {
                    wrong.push(format!("{key} {}: {gap:.2} m from a track at {x:.1}, {z:.1}", c.dir));
                }
            }
        }
    });
    assert!(looked > 100_usize, "{looked}");
    assert!(wrong.is_empty(), "{} things\n{}", wrong.len(), wrong.join("\n"));
}

/// The side tracks of the map, which no line draws as its own.
#[test]
fn things_before_stations_stand_off_the_side_tracks() {
    let off = |[a, b, u, v]: [f64; 4], [x, z]: [f64; 2]| {
        let (dx, dz) = (u - a, v - b);
        let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / js::max(dx * dx + dz * dz, 1e-9_f64)));
        js::hypot(&[x - a - dx * t, z - b - dz * t])
    };
    let things = grounds();
    let mut seen = 0_usize;
    for row in pack::yards().values().flatten() {
        let reach = js::hypot(&[row[2] - row[0], row[3] - row[1]]) + 30_f64;
        for (station, ground) in things.iter().filter(|(_, g)| js::hypot(&[g[0][0] - row[0], g[0][1] - row[1]]) < reach) {
            for p in ground {
                seen += 1;
                assert!(off(*row, *p) > CLEAR, "{station}: {p:.1?} is {:.2} m from a side track", off(*row, *p));
            }
        }
    }
    assert!(seen > 0, "nothing stands near a side track");
}

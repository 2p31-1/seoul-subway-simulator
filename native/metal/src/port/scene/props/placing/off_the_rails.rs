//! Nothing before a station stands in the way of a train or against a platform.
//! The land knows the side tracks of the map alone (`seoul-yards`), so a place
//! on a running road passes every check that leaves things out when they are
//! drawn. This looks at the roads that each line draws, in both directions.
use super::forecourt::grounds;
use crate::course::{Course, Platform};
use crate::js;
use crate::scene::nine_loop::loop_roads;
use crate::scene::other_lines::{axis, other_roads};
use crate::scene::pits::platforms;
use crate::scene::wayside::{cross_section, drawn_beside, road_axes};
use crate::seoul::city;
use crate::seoul::network::{Database, ROUTES, departure};
use crate::seoul::pack;

/// From the middle of a track, and from the edge of a platform.
const CLEAR: f64 = 2.35;
const ROOM: f64 = 1.;
/// A platform this far above or below the street is not beside the things on it.
const STOREY: f64 = 4.7;
/// Things further from the line than this are nowhere near its tracks.
const NEAR: f64 = 70.;

type Ground = (&'static str, Vec<[f64; 2]>);

/// Every track that the scene of a line draws at a distance along it.
fn roads(c: &Course, d: f64) -> Vec<f64> {
    let mut out = road_axes(c, d, true);
    out.extend(drawn_beside(c, d));
    out.extend(loop_roads(c, d));
    out.extend(other_roads(c).filter(|(_, [a, z])| (*a..=*z).contains(&d)).map(|(i, _)| axis(c, i, d)));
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

#[test]
fn things_before_stations_stand_off_the_running_roads() {
    let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let things = grounds();
    assert!(things.len() > 40_usize);
    // The place of a cycle at exit 3 of Sosa that stood on the road back, and
    // one on the island beside it.
    let known: [Ground; 2] = [("track", vec![[-16154.5, 9224.8]]), ("island", vec![[-16154.5, 9230.3]])];
    let mut wrong = vec![];
    for (key, ..) in ROUTES {
        for dir in [1_f64, -1_f64] {
            // The circle of line 2 begins at the same station both ways.
            let start = if dir > 0. || key == "K2" { 0_usize } else { db.route(key).stops.len() - 1_usize };
            let (plan, tracks) = departure(&db, key, start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            wrong.extend(faults(&c, &things));
            if key == "K1" {
                let [track, island] = known.each_ref().map(|k| faults(&c, std::slice::from_ref(k)));
                assert!(track.iter().any(|f| f.contains("from a track")), "{dir}: {track:?}");
                assert!(island.iter().any(|f| f.contains("against a platform")), "{dir}: {island:?}");
            }
        }
    }
    assert!(wrong.is_empty(), "{} places\n{}", wrong.len(), wrong.join("\n"));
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
    for row in pack::yards().values().flatten() {
        let reach = js::hypot(&[row[2] - row[0], row[3] - row[1]]) + 30_f64;
        for (station, ground) in things.iter().filter(|(_, g)| js::hypot(&[g[0][0] - row[0], g[0][1] - row[1]]) < reach) {
            for p in ground {
                assert!(off(*row, *p) > CLEAR, "{station}: {p:.1?} is {:.2} m from a side track", off(*row, *p));
            }
        }
    }
}

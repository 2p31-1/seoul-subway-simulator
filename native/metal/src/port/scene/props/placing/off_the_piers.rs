//! No pier of a viaduct and no post of a station on it stands in or against a
//! thing before that station. The piers are those of the finished models, in
//! both directions: the sections of the track as the app cuts them, the bridges
//! and the stations. Each is built once for all things near it.
use super::forecourt::grounds;
use super::off_the_rails::each_course;
use crate::geom::Matrix4;
use crate::js;
use crate::material::{Surfaces, WEB_LOOK};
use crate::model::{Model, Shape};
use crate::scene::bridges::spans;
use crate::scene::clearance::Clearance;
use crate::scene::geometry::{Batch, UNITS};
use crate::scene::land::Surface;
use crate::scene::magok::magok_bridge;
use crate::scene::seoul_bridges::seoul_bridge;
use crate::scene::seoul_facades::load_seoul_trees;
use crate::scene::seoul_land::{LandData, SeoulLand};
use crate::scene::station::Station;
use crate::scene::way::track_section;
use crate::seoul::city;
use crate::seoul::network::{Database, seoul_network};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Piers stand up to 34 m beside the line, and a row is up to 30 m long.
const REACH: f64 = 60.;
/// The line is looked at this often.
const STEP: f64 = 20.;
/// Length of the pieces in which the app builds the track.
const SECTION: f64 = 60.;
/// The rails are at least this high above a thing below a viaduct.
const LIFT: f64 = 2.5;
/// A pier is at least this high above the ground, and as thick as this. Lamps
/// and masts are thinner, walls longer.
const HIGH: f64 = 3.;
const THICK: std::ops::RangeInclusive<f64> = 0.6..=4.5;
/// From the skin of a pier to a thing.
const ROOM: f64 = 0.1;

/// The ground of one row.
#[derive(Clone, Copy)]
struct Plot {
    station: &'static str,
    at: [f64; 2],
    /// The way across the row, of length one.
    front: [f64; 2],
    /// Half its length and half its depth.
    half: [f64; 2],
}
impl Plot {
    /// The points come in threes across the row.
    fn new(station: &'static str, points: &[[f64; 2]]) -> Self {
        let [dx, dz]: [f64; 2] = std::array::from_fn(|k| points[1][k] - points[0][k]);
        let long = js::hypot(&[dx, dz]);
        let mut plot = Self { station, at: points[0], front: [dx / long, dz / long], half: [0_f64; 2] };
        let [right, front] = plot.axes();
        let [(u, half), (v, deep)] = [right, front].map(|axis| {
            let along = || points.iter().map(|p| dot([p[0] - points[0][0], p[1] - points[0][1]], axis));
            let (low, high) = (along().fold(f64::INFINITY, js::min), along().fold(f64::NEG_INFINITY, js::max));
            ((low + high) / 2_f64, (high - low) / 2_f64)
        });
        plot.at = std::array::from_fn(|k| points[0][k] + right[k] * u + front[k] * v);
        plot.half = [half, deep];
        plot
    }
    fn axes(&self) -> [[f64; 2]; 2] {
        [[self.front[1], -self.front[0]], self.front]
    }
    /// The room between it and a pier, less than nothing where they overlap.
    fn gap(&self, post: &Post) -> f64 {
        let way = [post.at[0] - self.at[0], post.at[1] - self.at[1]];
        let [right, front] = self.axes();
        if post.round {
            let [u, v] = [(right, self.half[0]), (front, self.half[1])].map(|(axis, half)| js::max(js::abs(dot(way, axis)) - half, 0_f64));
            return js::hypot(&[u, v]) - js::hypot(&post.sides[0]);
        }
        let own = [right.map(|v| v * self.half[0]), front.map(|v| v * self.half[1])];
        let unit = |v: [f64; 2]| v.map(|q| q / js::hypot(&v));
        // Along one of the sides two boxes are apart, or they are not at all.
        let apart = |axis: [f64; 2]| js::abs(dot(way, axis)) - own.iter().chain(&post.sides).map(|side| js::abs(dot(*side, axis))).sum::<f64>();
        [right, front, unit(post.sides[0]), unit(post.sides[1])].into_iter().map(apart).fold(f64::NEG_INFINITY, js::max)
    }
}
fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// What stands on the ground and carries something.
struct Post {
    at: [f64; 2],
    /// From the middle to the middle of two of its faces.
    sides: [[f64; 2]; 2],
    round: bool,
}
/// The upright boxes and drums of a model that are as thick as a pier and go
/// from the ground to well above it.
fn posts(model: &Model, ground: impl Fn(f64, f64) -> f64) -> Vec<Post> {
    let mut out = vec![];
    // The details and the things themselves are shown from nearby only.
    for draw in model.draws.iter().filter(|d| d.range.as_ref().is_none_or(|r| r.near != 25_f64 && r.far > 25_f64)) {
        let Shape::Standard(shape) = &draw.shape else { continue };
        let round = [&UNITS.tube, &UNITS.pillar, &UNITS.octagon].into_iter().any(|unit| Arc::ptr_eq(unit, shape));
        if !round && !Arc::ptr_eq(&UNITS.unit_box, shape) {
            continue;
        }
        let world = model.world(draw.node);
        for i in &draw.instances {
            let m = *Matrix4::new().multiply_matrices(world, i.matrix());
            let column = |k: usize| [m.elements[4 * k], m.elements[4 * k + 1], m.elements[4 * k + 2]];
            let [a, up, b, [x, y, z]] = [0, 1, 2, 3].map(column);
            let high = js::hypot(&up);
            if js::abs(up[1]) < 0.99_f64 * high || ![a, b].iter().all(|side| THICK.contains(&js::hypot(side))) {
                continue;
            }
            let level = ground(x, z);
            if y - high / 2_f64 < level + 0.5_f64 && y + high / 2_f64 > level + HIGH {
                out.push(Post { at: [x, z], sides: [a, b].map(|side| [side[0] / 2_f64, side[2] / 2_f64]), round });
            }
        }
    }
    out
}

#[test]
fn things_before_stations_stand_clear_of_the_piers() {
    if WEB_LOOK {
        return;
    }
    let plots: Vec<Plot> = grounds().iter().map(|(station, points)| Plot::new(station, points)).collect();
    assert!(plots.len() > 400_usize, "{}", plots.len());
    // The kiosk that stood in the pillar of the gate at Changdong, and the cycles
    // around a column of Buramsan, at both of their former places.
    let known = [
        Plot { station: "창동", at: [6260.57, -9713.23], front: [0.2838, 0.9589], half: [1.25, 0.95] },
        Plot { station: "불암산", at: [8916.02, -11532.13], front: [0.81, 0.5865], half: [1.05, 0.95] },
        Plot { station: "불암산", at: [8917.49, -11534.15], front: [0.81, 0.5865], half: [1.05, 0.95] },
    ];
    let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let (net, maps, kit) = (seoul_network(&db), LandData::load().unwrap(), Surfaces::open());
    load_seoul_trees(&kit);
    let (mut wrong, mut close) = (vec![], BTreeMap::<String, f64>::new());
    let (mut stood, mut looked) = (0_usize, BTreeSet::<&str>::new());
    each_course(|key, c| {
        let c = Arc::new(c);
        let mut near: Vec<(&Plot, f64)> = vec![];
        for d in js::upto(0_f64, c.length, STEP).filter(|d| !c.tunnel(*d)) {
            let p = c.frame(d);
            near.extend(plots.iter().filter(|plot| js::hypot(&[plot.at[0] - p.x, plot.at[1] - p.z]) < REACH).map(|plot| (plot, d)));
        }
        if near.is_empty() {
            return;
        }
        let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
        // The piers ask this land for room.
        land.attach_verges();
        near.retain(|(plot, d)| c.frame(*d).y - land.ground(plot.at[0], plot.at[1]) > LIFT);
        if near.is_empty() {
            return;
        }
        let ground = |x: f64, z: f64| land.ground(x, z);
        let mut piers: Vec<Post> = vec![];
        let sections: BTreeSet<i64> = near.iter().map(|(_, d)| js::floor(d / SECTION) as i64).collect();
        for k in sections {
            let a = k as f64 * SECTION;
            piers.extend(posts(&track_section(&c, &kit, a, a + SECTION).model, ground));
        }
        // The exits, halls and gates of a station reach past its platforms.
        let beside = |a: f64, z: f64| near.iter().any(|(_, d)| *d > a - REACH && *d < z + REACH);
        for st in c.stations.iter().filter(|st| !st.absent && beside(st.d - st.half, st.d + st.half)) {
            let station = Station::new(&c, &kit, st, &net);
            for model in station.shaft.iter().chain([&station.model]) {
                piers.extend(posts(model, ground));
            }
        }
        for span in spans(&c).iter().filter(|span| beside(span.a, span.b)) {
            let b = Batch::new(&c, &kit, "River crossing");
            let magok = c.line.code == "Ke" && c.frame((span.a + span.b) / 2_f64).x > -25000_f64;
            let bridge = if magok { magok_bridge(b, span.a, span.b) } else { seoul_bridge(b, span.a, span.b) };
            piers.extend(posts(&bridge, ground));
        }
        stood += piers.len();
        let nearest = |plot: &Plot| piers.iter().map(|post| (plot.gap(post), post.at)).min_by(|a, b| a.0.total_cmp(&b.0));
        let mut seen = BTreeSet::new();
        for (plot, _) in &near {
            if !seen.insert(plot.at.map(f64::to_bits)) {
                continue;
            }
            looked.insert(plot.station);
            let Some((gap, [x, z])) = nearest(plot) else { continue };
            let least = close.entry(format!("{key} {}", plot.station)).or_insert(gap);
            *least = js::min(*least, gap);
            if gap < ROOM {
                let [u, v] = plot.at;
                wrong.push(format!("{key} {:+} {}: {gap:.2} m between {u:.1}, {v:.1} and a pier at {x:.1}, {z:.1}", c.dir, plot.station));
            }
        }
        if key == "K4" {
            for plot in &known {
                let gap = nearest(plot).map_or(f64::INFINITY, |(gap, _)| gap);
                assert!(gap < 0_f64, "{key} {:+} {}: {gap:.2} m where a pier stood in the way", c.dir, plot.station);
            }
        }
    });
    let mut close: Vec<(String, f64)> = close.into_iter().collect();
    close.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (place, gap) in close.iter().take(20_usize) {
        println!("{place}: {gap:.2} m");
    }
    println!("{stood} piers, {} stations", looked.len());
    assert!(stood > 300_usize, "{stood}");
    for station in ["창동", "신대방", "불암산", "구의", "새말", "강남대", "방학"] {
        assert!(looked.contains(station), "{station}");
    }
    assert!(wrong.is_empty(), "{} places\n{}", wrong.len(), wrong.join("\n"));
}

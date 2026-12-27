//! The ivy beside the line: the same from the trains of both directions, dry in January and
//! white under snow.
use super::geometry::Batch;
use super::gyeongwon_verge::gyeongwon_verge;
use super::season::{dress, season};
use super::seoul_facades::load_seoul_trees;
use super::stations::baegun_cutting::baegun_cutting;
use super::verge::{Barrier, barrier, barriers};
use super::way::outer_axis;
use super::weather::WeatherEffects;
use crate::course::Course;
use crate::material::{Mat, Param, Surfaces, WEB_LOOK, mat};
use crate::model::Shape;
use crate::seoul::city;
use crate::seoul::network::{Database, departure};
use std::sync::Arc;

const CREEPER: Mat = mat("creeper");
const SHOOTS: Mat = mat("Gyeongwon ivy");

fn ways(data: &Arc<Database>, line: &str) -> [Arc<Course>; 2] {
    [1.0_f64, -1.0_f64].map(|dir| {
        let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
        let (plan, tracks) = departure(data, line, start, dir, None, None);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    })
}
fn station(c: &Course, code: &str) -> f64 {
    c.stations.iter().find(|s| s.stop.code == code).unwrap_or_else(|| panic!("no {code}")).d
}
fn baegun(c: &Arc<Course>, kit: &Arc<Surfaces>) -> Batch {
    let b = Batch::new(c, kit, "");
    let st = c.stations.iter().find(|s| s.stop.code == "153").unwrap();
    baegun_cutting(&b, st, &|_| 0.0_f64, 12.0_f64);
    b
}
/// Part of the wall between Eungbong and Wangsimni.
fn eungbong(c: &Arc<Course>, kit: &Arc<Surfaces>) -> Batch {
    let b = Batch::new(c, kit, "");
    let [p, q] = [170.0_f64, 330.0_f64].map(|t| station(c, "K115") + c.dir * t);
    gyeongwon_verge(&b, p.min(q), p.max(q));
    b
}
fn kit() -> Arc<Surfaces> {
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    kit
}

/// Metres down the line from the station, metres above the rail, the place in the print
/// along the wall, the brightness, and the side of the line.
type Leaf = [f64; 5];
fn leaves(b: Batch, c: &Course, from: f64, key: Mat) -> Vec<Leaf> {
    let model = b.finish();
    let mut out: Vec<Leaf> = vec![];
    for draw in model.draws.iter().filter(|r| r.material == key && r.instances.is_empty()) {
        let Shape::Standard(g) = &draw.shape else { continue };
        for v in &g.vertices {
            let [x, y, z] = v.position.map(f64::from);
            let mut d: f64 = from;
            for _ in 0..12 {
                let p = c.frame(d);
                d += (x - p.x) * p.dx + (z - p.z) * p.dz;
            }
            let p = c.frame(d);
            let right: f64 = p.flat((z - p.z) * p.dx - (x - p.x) * p.dz);
            out.push([(d - from) * c.dir, y - p.y, f64::from(v.uv[1]), f64::from(v.color[1]), (right * c.dir).signum()]);
        }
    }
    out
}
/// How many of `these` have no leaf of `those` at their place. The web turns the print round.
fn alone(these: &[Leaf], those: &[Leaf]) -> usize {
    let same = |p: &Leaf, q: &Leaf| (0..5).all(|i| (p[i] - q[i]).abs() < 0.03_f64 || WEB_LOOK && i == 2);
    these.iter().filter(|p| !those.iter().any(|q| same(p, q))).count()
}

#[test]
fn ivy_is_the_same_both_ways() {
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let kit = kit();
    let [k1, kc] = ["K1", "Kc"].map(|line| ways(&data, line));
    let wall = k1.each_ref().map(|c| leaves(baegun(c, &kit), c, station(c, "153"), CREEPER));
    let shoots = kc.each_ref().map(|c| leaves(eungbong(c, &kit), c, station(c, "K115"), SHOOTS));
    for (name, [out, back]) in [("Baegun", &wall), ("Eungbong", &shoots)] {
        assert!(!out.is_empty() && out.len() == back.len(), "{name}: {} and {}", out.len(), back.len());
        assert_eq!([alone(out, back), alone(back, out)], [0_usize; 2], "{name} of {}", out.len());
    }
    if WEB_LOOK {
        return;
    }
    // The ivy of Baegun ends in no straight line, and it bares more of the wall near the hall.
    // The wall is higher than the bank on the other side.
    let side: f64 = wall[0].iter().fold([0.0_f64; 5], |top, p| if p[1] > top[1] { *p } else { top })[4];
    let edge = |low: f64, high: f64| {
        let here = |t: f64| {
            let near = wall[0].iter().filter(|p| p[4] == side && (p[0] - t).abs() < 0.8_f64 && p[1] > 0.0_f64);
            near.map(|p| p[1]).fold(f64::INFINITY, f64::min)
        };
        let all: Vec<f64> = (0..12).map(|i| here(low + (high - low) * f64::from(i) / 11.0_f64)).collect();
        assert!(all.iter().all(|y| y.is_finite()), "{all:?}");
        let (least, most) = (all.iter().copied().fold(f64::INFINITY, f64::min), all.iter().copied().fold(0.0_f64, f64::max));
        (all.iter().sum::<f64>() / 12.0_f64, most - least)
    };
    let (hall, far) = (edge(-20.0_f64, 10.0_f64), edge(70.0_f64, 100.0_f64));
    assert!(hall.0 > far.0 + 1.0_f64 && hall.1 > 0.3_f64, "{hall:?} and {far:?}");
}

/// The creeper south of the tracks before Oido is not one print over and over.
#[test]
fn the_creeper_on_a_fence_changes_along_it() {
    if WEB_LOOK {
        return;
    }
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let kit = kit();
    for c in ways(&data, "K4") {
        let run = barriers(&c, 0.0_f64, c.length).into_iter().find(|r| r.style == "ivyBank").unwrap();
        let b = Batch::new(&c, &kit, "");
        let part = Barrier { z: run.z.min(run.a + 80.0_f64), ..run };
        barrier(&b, &part, run.side, &|d| outer_axis(&c, d, run.side), None);
        let all = leaves(b, &c, run.a, CREEPER);
        let top = all.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max);
        let row: Vec<f64> = all.iter().filter(|p| p[1] > top - 0.05_f64).map(|p| p[3]).collect();
        let (least, most) = (row.iter().copied().fold(f64::INFINITY, f64::min), row.iter().copied().fold(0.0_f64, f64::max));
        assert!(row.len() > 10_usize && most > least * 1.1_f64, "{:+} {} {least:.3} {most:.3}", c.dir, row.len());
    }
}

/// The web has neither, so the default run only sees that nothing changes there.
#[test]
fn ivy_dries_up_and_takes_the_snow() {
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let kit = kit();
    baegun(&ways(&data, "K1")[0], &kit).finish();
    let model = eungbong(&ways(&data, "Kc")[0], &kit).finish();
    assert!(model.draws.iter().any(|d| d.material == SHOOTS && d.vertex_colors));
    let january = season((1, 15));
    dress(&kit, std::iter::empty(), january);
    let snow = WeatherEffects { ground: [0.0_f64, 1.0_f64], ..WeatherEffects::default() };
    snow.cover_ground(&kit, std::iter::empty(), None);
    for key in [CREEPER, SHOOTS] {
        // Swept walls are drawn with the copy that has vertex colours.
        let m = kit.vertex_material(key);
        let dry = m.params.iter().any(|p| p.0 == "season" && p.1 == Param::from(january.to_vec()));
        assert_eq!((dry, m.weather.is_some()), (!WEB_LOOK, !WEB_LOOK), "{key:?}");
    }
}

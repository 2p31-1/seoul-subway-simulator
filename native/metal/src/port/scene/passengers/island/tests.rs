use super::super::look::look;
use super::super::rig::add;
use super::*;
use crate::geom::v3;
use crate::scene::boarding::{Doorway, Phase};
use crate::scene::intercity::IntercityTraffic;
use crate::seoul::intercity_schedule::clock_of;
use crate::seoul::network::{Database, departure, seoul_network};
use crate::seoul::service::{Booking, corridor, read_runs, runs_file};
use std::collections::HashMap;
use std::sync::Arc;

/// Every island with the courses that pass it. The express to Seoul takes a road of the trains out
/// of town at Yeongdeungpo, and these then take the others.
fn courses() -> Vec<(usize, Arc<Course>)> {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let mut out = vec![];
    for (key, express) in [("Kc", None), ("Kf", None), ("K1", None), ("K1S", Some("서울 급행"))] {
        for dir in [1., -1.] {
            let booking = express.map(|kind| {
                let runs = read_runs(&crate::seoul::city::read(&format!("data/{}", runs_file(key, 0.))).unwrap(), key).unwrap();
                let run = runs.iter().find(|r| r.key == corridor(key) && r.dir == dir && r.type_ == kind).unwrap().clone();
                Booking { run, at: 0, day: 0., runs: runs.clone() }
            });
            let last = seoul_network(&db).iter().find(|l| l.code == key).unwrap().stops.len() - 1;
            let from = booking.as_ref().map_or(if dir > 0. { 0 } else { last }, |b| b.run.calls[0].station as usize);
            let (plan, tracks) = departure(&db, key, from, dir, booking.as_ref(), None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let sites: &[usize] = if key.starts_with("K1") { &[1, 2] } else { &[0] };
            out.extend(sites.iter().map(|site| (*site, c.clone())));
        }
    }
    out
}
/// One thread for each island, line and direction.
fn on_each(test: fn(usize, Arc<Course>)) {
    std::thread::scope(|s| courses().into_iter().for_each(|(site, c)| drop(s.spawn(move || test(site, c)))));
}
fn motion(c: &Arc<Course>, position: f64, clock: f64) -> Motion<'_> {
    let doorway = Doorway { elapsed: clock, stage: 0., phase: Phase::Open, doors: 1., speed: 0., position, current: 0, last: c.stations.len() - 1 };
    Motion { doorway, target: 0, course: c, clock }
}
type Shown = HashMap<u64, (V3, f64, act_::Stance, bool, f64)>;
mod act_ {
    pub use super::super::super::rig::Stance;
}
fn live(i: &mut Island, c: &Arc<Course>, clock: f64, eye: V3) -> Shown {
    let mut out = Shown::new();
    let position = c.stations.iter().find(|s| s.stop.code == SITES[i.site].station).unwrap().d;
    i.update(&motion(c, position, clock), Some(Some(0.)), v3(eye[0], eye[1], eye[2]), 0.7, 11, &mut |n| look(n, false), &mut |l, s, lap| {
        assert!(out.insert(l.phase.to_bits(), (s.at, s.yaw, s.stance, lap, l.build.height)).is_none(), "the same person twice");
    });
    out
}
/// Along and across the island and up, from a place in the world.
fn local(g: &Ground, c: &Course, at: V3) -> V3 {
    let p = c.frame(g.stop);
    let mut t = ((at[0] - p.x) * p.dx + (at[2] - p.z) * p.dz) * c.dir;
    for _ in 0..4 {
        let (a, b) = (g.world(c, t, 0., 0.), g.world(c, t + 1., 0., 0.));
        t += (at[0] - a[0]) * (b[0] - a[0]) + (at[2] - a[2]) * (b[2] - a[2]);
    }
    let (a, b) = (g.world(c, t, 0., 0.), g.world(c, t, 1., 0.));
    [t, at[1] - a[1], (at[0] - a[0]) * (b[0] - a[0]) + (at[2] - a[2]) * (b[2] - a[2])]
}

/// The doors people walk to are those that open on the model of the train.
#[test]
fn people_walk_to_the_doors_that_open() {
    use crate::geom::Matrix4;
    use crate::model::Shape;
    let kit = crate::material::Surfaces::open();
    for (kind, stock) in [(IntercityKind::Eum, Stock::Eum), (IntercityKind::Mugunghwa, Stock::Mugunghwa), (IntercityKind::Itx, Stock::Itx)] {
        let detail = express::make_detail(&kit, stock).unwrap();
        let lengths = kind.lengths();
        let half = lengths.iter().sum::<f64>() / 2.;
        let mut real: Vec<f64> = vec![];
        for (i, car) in detail.cars.iter().enumerate() {
            let middle = half - lengths[..i].iter().sum::<f64>() - lengths[i] / 2.;
            // On the left, where the island is.
            let shut: Vec<_> = car.opened([0.; 2]).collect();
            for ((node, local), (_, before)) in car.opened([1., 0.]).zip(shut) {
                if local.elements == before.elements {
                    continue;
                }
                let (mut at, mut up) = (before, detail.model.nodes[node].parent);
                while let Some(n) = up.filter(|n| *n != i + 1) {
                    at = *Matrix4::new().multiply_matrices(detail.model.nodes[n].local, at);
                    up = detail.model.nodes[n].parent;
                }
                let mut ends = [f64::MAX, f64::MIN];
                for draw in detail.model.draws.iter().filter(|d| d.node == node) {
                    let Shape::Coach(g) = &draw.shape else { continue };
                    for v in &g.vertices {
                        let [x, y, z] = v.position.map(f64::from);
                        let z = v3(x, y, z).apply_matrix4(at).z;
                        ends = [ends[0].min(z), ends[1].max(z)];
                    }
                }
                if ends[1] - ends[0] > 0.7 {
                    real.push(middle - (ends[0] + ends[1]) / 2.);
                }
            }
        }
        real.sort_by(f64::total_cmp);
        real.dedup_by(|a, b| (*a - *b).abs() < 0.5);
        for forward in [1., -1.] {
            let mut ours: Vec<f64> = doors(kind, forward).iter().map(|d| d.t * forward).collect();
            ours.sort_by(f64::total_cmp);
            println!("{kind:?}: {real:.2?}\n{ours:.2?}");
            assert_eq!(ours.len(), real.len());
            assert!(ours.iter().zip(&real).all(|(a, b)| (a - b).abs() < 0.25));
        }
    }
}

/// The first and last seconds of every train that calls: it stands there with its doors open while
/// people get in and out.
#[test]
fn the_trains_are_there_when_people_board() {
    use crate::seoul::intercity_schedule::tests::{plan, state};
    on_each(|site, c| {
        let g = Ground::new(&SITES[site], &c).unwrap();
        let mut traffic = IntercityTraffic::new(&c).unwrap();
        let plan = plan(&c, None);
        let (mut stands, mut missed) = (0, vec![]);
        for (i, s) in g.services.iter().enumerate() {
            // Nobody waits for a KTX.
            assert!(!s.doors.is_empty() || site > 0 && !matches!(s.path.kind, IntercityKind::Itx | IntercityKind::Mugunghwa), "{:?}", s.path.kind);
            if s.doors.is_empty() {
                continue;
            }
            for [from, to] in stands_at(&s.path, g.stop, None, 43200.) {
                if !(0. ..86400.).contains(&from) {
                    continue;
                }
                stands += 1;
                for t in [from + OPEN, to - SHUT] {
                    // The game sets out at nine.
                    let sim = state(&c, &plan, t - 32400., g.stop);
                    let clock = crate::seoul::intercity_schedule::intercity_clock(&sim);
                    let own = clock_of(None, t);
                    assert_eq!((clock.day, clock.time), (own.day, own.time));
                    traffic.update(&sim, &[], None);
                    // With the doors on this side of the train.
                    let there = traffic.trains().iter().any(|t| t.opened().is_some_and(|o| o.1 > 0.8) && t.edge.is_some_and(|e| {
                        let [along, _, across] = local(&g, &c, e);
                        along.abs() < 2. && (3.5..g.road(&c, 0.)).contains(&(across * s.side))
                    }));
                    if !there {
                        missed.push((i, s.path.number, s.path.kind, t));
                    }
                }
            }
        }
        println!("{} {} {site}: {stands} stands, missed {missed:?}", c.line.code, c.dir);
        assert!((stands > 15 || site > 0) && missed.is_empty(), "{missed:?}");
    });
}

/// Over two hours nobody walks into anybody or anything, jumps, or turns up in sight.
#[test]
fn nobody_on_the_island_is_in_the_way() {
    on_each(|site, c| {
        let g = Ground::new(&SITES[site], &c).unwrap();
        let eye = g.world(&c, 60., 0., 2.2);
        let mut i = Island { site, ..Island::default() };
        let ground = g.site;
        let mut last = Shown::new();
        let (mut most, mut all, mut sat, mut cases, mut n) = (0, 0, 0, 0, 0);
        let mut worst = std::time::Duration::ZERO;
        // What is wrong, how often, and the first of each.
        let mut wrong: std::collections::BTreeMap<&str, (usize, String)> = Default::default();
        let mut check = |ok: bool, what: &'static str, how: &dyn Fn() -> String| {
            if !ok {
                wrong.entry(what).or_insert_with(|| (0, how())).0 += 1;
            }
        };
        let rate = 10.;
        for k in 0..(5400. * rate) as usize {
            let clock = 8.4 * 3600. + k as f64 / rate;
            let begun = std::time::Instant::now();
            let now = live(&mut i, &c, clock, eye);
            if k > 0 {
                worst = worst.max(begun.elapsed());
            } else {
                println!("{} people at first in {:?}", i.count(), begun.elapsed());
            }
            let places: Vec<(&u64, V3)> = now.iter().map(|(who, p)| (who, local(&g, &c, p.0))).collect();
            if k % 5 == 0 {
                n += 1;
                most = most.max(now.len());
                all += now.len();
                sat += now.values().filter(|p| p.2.hips[1] < 0.7 * p.4).count();
                cases += now.values().filter(|p| p.2.load.is_some()).count();
                for (j, (_, a)) in places.iter().enumerate() {
                    for (_, b) in &places[..j] {
                        let gap = ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
                        check(gap > 0.45 || (a[1] - b[1]).abs() > 1.6, "together", &|| format!("at {clock}: {a:.2?} and {b:.2?}"));
                    }
                }
            }
            for (who, [t, y, q]) in &places {
                let inside = *y > ground.floor + 0.02;
                if !inside {
                    // Columns, the escalators and the edge.
                    let near = ((t - COLUMNS[0]) / COLUMNS[1]).round();
                    let column = near * COLUMNS[1] + COLUMNS[0];
                    let stands = site == 0 && !(column > -12. && column < COLUMNS[0]);
                    check(!stands || (t - column).hypot(*q) > 0.46 + 0.22, "in a column", &|| format!("{t:.2} {q:.2}"));
                    let post = (t / 9. + 66. / 9.).round() * 9. - 66.;
                    let stands = site > 0 && !(-31. ..2.).contains(&post);
                    check(!stands || (t - post).hypot(*q) > 0.55 + 0.1, "in a post", &|| format!("{t:.2} {q:.2}"));
                    check(!(ground.foot - 1.6..ground.foot + ground.run + 1.4).contains(t) || q.abs() > 1.3 || *t < ground.foot + 0.05, "in the escalators", &|| format!("{t:.2} {q:.2}"));
                    let doors = g.services.iter().flat_map(|s| s.doors.iter().filter(|d| s.side * q > 0. && (d.t - t).abs() < 0.5)).count();
                    check(q.abs() < g.half(&c, *t) - 1. || doors > 0, "over the edge", &|| format!("{t:.2} {q:.2}"));
                    let more = if site > 0 { 3.7 } else { 0. };
                    check((ground.ends[0] - more..ground.ends[1] + more).contains(t), "off the island", &|| format!("{t:.2}"));
                }
                match last.get(who) {
                    Some(old) => {
                        let speed = length(sub(now[who].0, old.0)) * rate;
                        // A tread goes up all at once.
                        check(speed < 3.2 + 0.31 * rate, "jumps", &|| format!("{speed:.2} m/s at {t:.2} {y:.2} {q:.2}"));
                        let hips = |p: &(V3, f64, act_::Stance, bool, f64)| add(p.0, crate::scene::passengers::rig::Turn::y(p.1).apply(p.2.hips));
                        let speed = length(sub(hips(&now[who]), hips(old))) * rate;
                        check(speed < 3.4, "hips", &|| {
                            let tell = |p: &(V3, f64, act_::Stance, bool, f64)| format!("{:.3?} yaw {:.2} hips {:.3?} height {:.2}", local(&g, &c, p.0), p.1, p.2.hips, p.4);
                            format!("{speed:.2} m/s at {clock}: {} -> {}", tell(old), tell(&now[who]))
                        });
                    }
                    None if k > 0 => check(*y > 5. || q.abs() > 5.4, "turns up", &|| format!("{t:.2} {y:.2} {q:.2}")),
                    None => {}
                }
            }
            for (_, p) in last.iter().filter(|p| !now.contains_key(p.0)) {
                let [t, y, q] = local(&g, &c, p.0);
                check(y > 5. || q.abs() > 5.4, "is gone", &|| format!("{t:.2} {y:.2} {q:.2}"));
            }
            last = now;
        }
        println!("{} {} {site}: at most {most}, {:.1} on average, {:.1} on benches, {:.1} with things, {worst:?} a frame", c.line.code, c.dir, all as f64 / n as f64, sat as f64 / n as f64, cases as f64 / n as f64);
        assert!(wrong.is_empty(), "{} {} {site}: {wrong:#?}", c.line.code, c.dir);
        assert!(most > 0 && (site > 0 || most > 10 && sat > 0 && cases > 0));
    });
}

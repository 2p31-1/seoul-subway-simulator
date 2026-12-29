use crate::start;
use seoul_port::course::Course;
use seoul_port::geom::Vector3;
use seoul_port::scene::derailment::{Incident, Pose, Surroundings, Wreck, battery, mains};
use seoul_port::simulation::{Cause, Mode};
use std::sync::{Arc, LazyLock};

/// Nothing around the line, or a wall to the right of the train.
struct Around(Option<f64>);
impl Surroundings for Around {
    fn ground(&self, _: f64, _: f64) -> f64 {
        f64::NAN
    }
    fn roof(&self, _: f64, _: f64) -> f64 {
        f64::NEG_INFINITY
    }
    fn beside(&self, _: f64, side: f64) -> Option<f64> {
        self.0.filter(|_| side > 0.)
    }
}
static LINE: LazyLock<Arc<Course>> = LazyLock::new(|| start("K1", 1., Some("동두천중앙"), Mode::Drive).course);
const CAUSES: [Cause; 3] = [Cause::Overspeed, Cause::Collision, Cause::Buffer];

/// On open line, 600 m beyond a station.
fn place() -> f64 {
    LINE.stations.iter().find(|p| p.stop.name == "동두천중앙").unwrap().d + 600.
}
fn wreck(cause: Cause, speed: f64, side: f64) -> Wreck {
    Wreck::new(&LINE, &Incident { cause, speed, position: place(), side, car: 0 }, &Around(None))
}
fn pose(w: &Wreck, i: usize, t: f64) -> Pose {
    w.pose(i, t, 3.12)
}
/// How far a point is to the right of the track.
fn lateral(c: &Course, start: f64, p: Vector3) -> f64 {
    let mut d = start;
    let mut q = c.frame(d);
    for _ in 0..8 {
        q = c.frame(d);
        d += (p.x - q.x) * q.dx + (p.z - q.z) * q.dz;
    }
    (p.z - q.z) * q.dx - (p.x - q.x) * q.dz
}
struct Shape {
    /// Largest angle between two neighbouring cars.
    bend: f64,
    /// How far a car strays, and how many do.
    stray: f64,
    off: usize,
}
fn shape(w: &Wreck, c: &Course, at: f64) -> Shape {
    let poses: Vec<_> = (0..w.cars).map(|i| pose(w, i, 99.)).collect();
    let head = |p: &Pose| {
        let v = p.point(0., 0., -1.);
        (v.x - p.position.x).atan2(v.z - p.position.z)
    };
    let apart = |i: usize| w.broken.is_some_and(|b| i == b || i - 1 == b);
    let turn = |a: f64, b: f64| f64::cos(a - b).clamp(-1., 1.).acos();
    let bend = (1..w.cars).filter(|i| !apart(*i)).map(|i| turn(head(&poses[i]), head(&poses[i - 1])));
    let strays: Vec<f64> = poses.iter().map(|p| lateral(c, at, p.position).abs()).collect();
    Shape {
        bend: bend.fold(0., f64::max),
        stray: strays.iter().copied().fold(0., f64::max),
        off: strays.iter().filter(|s| **s > 0.6).count(),
    }
}

#[test]
fn the_same_derailment_is_the_same_at_any_moment_and_in_any_order() {
    let (a, b) = (wreck(Cause::Overspeed, 110., 1.), wreck(Cause::Overspeed, 110., 1.));
    let bits = |w: &Wreck, i, t| pose(w, i, t).matrix().elements.map(f64::to_bits);
    for i in (0..=a.cars).rev() {
        bits(&b, i, 50.);
    }
    for t in [3., 0.4, 99., 1.7] {
        for i in 0..=a.cars {
            assert_eq!(bits(&a, i, t), bits(&b, i, t));
        }
    }
    assert_eq!(format!("{:?} {:?}", a.impacts, a.damage), format!("{:?} {:?}", b.impacts, b.damage));
}

#[test]
fn cars_start_where_they_ran_and_stay_coupled() {
    let half = LINE.length_of_car / 2.;
    for cause in CAUSES {
        for speed in [38., 72., 112.] {
            for side in [-1., 1.] {
                let w = wreck(cause, speed, side);
                for i in 0..w.cars {
                    let p = LINE.coach(place() + LINE.half_train - LINE.length_of_car * (i as f64 + 0.5));
                    let q = pose(&w, i, 0.).position;
                    assert!((q.x - p.x).hypot(q.y - p.y).hypot(q.z - p.z) < 1e-6);
                }
                for step in 0.. {
                    let t = 0.6 + 0.4 * f64::from(step);
                    if t >= w.duration {
                        break;
                    }
                    for i in (1..w.cars).filter(|i| w.broken.is_none_or(|b| *i != b && i - 1 != b)) {
                        let a = pose(&w, i - 1, t).point(0., 0., half);
                        let b = pose(&w, i, t).point(0., 0., -half);
                        // Ends give way by up to 1.2 m, and a car on its side lies higher.
                        assert!((a.x - b.x).hypot(a.z - b.z) < 1.7, "{cause:?} {speed} {t} {i}");
                    }
                }
            }
        }
    }
}

/// 굽은 곳에서 탈선해도 달리던 자리에서 앞으로 미끄러진다. 거리로 더한 앞머리에서 시작하면 반 초 안에 몇 m를
/// 거슬러 옮겨 갔다.
#[test]
fn a_derailed_train_slides_on_from_where_it_ran_in_bends() {
    let c = start("K3", 1., Some("종로3가"), Mode::Drive).course;
    let slip = |d: f64| c.shift(d, c.half_train) - d - c.half_train;
    let bent: Vec<f64> = (10..(c.length / 40.) as usize - 10).map(|k| 40. * k as f64).filter(|d| slip(*d) > 5.).collect();
    assert!(!bent.is_empty());
    for at in bent {
        let w = Wreck::new(&c, &Incident { cause: Cause::Overspeed, speed: 36., position: at, side: 1., car: 0 }, &Around(None));
        let from = c.coach(c.car(at, 0.));
        let gone = |t| {
            let p = pose(&w, 0, t).position;
            (p.x - from.x) * from.dx + (p.z - from.z) * from.dz
        };
        // 10 m/s로 반 초를 넘지 못한다.
        assert!(gone(0.).abs() < 1e-6 && (1. ..5.5).contains(&gone(0.5)), "{at}: {:.2} m, {:.2} m apart", gone(0.5), slip(at));
    }
}

#[test]
fn a_slow_train_barely_leaves_the_rails_and_a_fast_one_folds() {
    let (slow, fast) = (wreck(Cause::Overspeed, 36., 1.), wreck(Cause::Overspeed, 114., 1.));
    let (a, b) = (shape(&slow, &LINE, place()), shape(&fast, &LINE, place()));
    assert!(a.off <= 3 && a.stray < 4., "{} {}", a.off, a.stray);
    assert!(b.off >= 5 && b.stray > 4. && b.bend > 0.55, "{} {} {}", b.off, b.stray, b.bend);
    assert_eq!(slow.broken, None);
    assert!(fast.broken.is_some_and(|i| i > 0));
    assert!(fast.duration > slow.duration);
    let most = |w: &Wreck| w.damage.iter().map(|d| d.force).fold(0., f64::max);
    assert!(most(&fast) > most(&slow));
}

#[test]
fn walls_and_other_trains_hold_the_cars_back() {
    let c = start("K1", 1., Some("종로3가"), Mode::Drive).course;
    let at = c.stations.iter().find(|p| p.stop.name == "종로3가").unwrap().d + 300.;
    let incident = |speed, position| Incident { cause: Cause::Overspeed, speed, position, side: 1., car: 0 };
    let tunnel = Wreck::new(&c, &incident(90., at), &Around(None));
    assert!(tunnel.closed);
    assert!(shape(&tunnel, &c, at).stray < 0.5);
    let beside = Wreck::new(&LINE, &incident(112., place()), &Around(Some(0.8)));
    for i in 0..beside.bodies() {
        for t in [1., 3., 99.] {
            assert!(lateral(&LINE, place(), pose(&beside, i, t).position) < 0.95, "{i} {t}");
        }
    }
}

#[test]
fn blows_come_in_order_and_end_before_the_train_rests() {
    for cause in CAUSES {
        let w = wreck(cause, 90., 1.);
        assert!(w.impacts.len() > 3);
        assert!(w.impacts.iter().all(|k| k.force > 0. && k.force <= 1. && k.at < w.duration));
        assert!(w.impacts.is_sorted_by_key(|k| k.at));
        assert!((3.6..=11.4).contains(&w.duration));
    }
}

#[test]
fn the_lights_flicker_go_out_and_leave_the_battery_lamps() {
    assert_eq!(mains(0.), 1.);
    let seen: std::collections::BTreeSet<u64> = (0..60).map(|i| mains(f64::from(i) / 40.).to_bits()).collect();
    assert!(seen.len() > 8);
    assert_eq!(mains(1.6), 0.);
    assert_eq!(battery(1.5), 0.);
    assert_eq!(battery(3.), 1.);
}

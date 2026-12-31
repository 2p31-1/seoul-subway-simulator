//! The reference chainage and the distance along the facing rails diverge
//! at the GTX passing loops and the Seodongtan dive. Keep the scheduled
//! fraction of each leg, measured along the lane the train actually uses.
use super::{CarPose, Course, at_shoe};
use crate::course::{MARGIN, STEP};

pub(super) fn facing(c: &Course, at: f64) -> Option<&Course> {
    if c.dir <= 0. || !c.line.shared || c.track.beside_run.is_none() {
        return None;
    }
    match c.line.code.as_str() {
        "KoS" => {}
        "K1D" if c.stations.iter().rev().find(|s| s.stop.code == "P157").is_some_and(|s| at >= s.meets) => {}
        _ => return None,
    }
    let other = &c.track.facing.as_ref()?.0;
    (other.dir < 0. && other.line.code == c.line.code && other.has_run()).then_some(other.as_ref())
}

/// The uphill main between Cheonan and Bongmyeong has its own surveyed
/// chainage. The running line remains selected by opposite(), including
/// its original height, direction, and platform face.
fn main_interval(c: &Course, at: f64) -> Option<(f64, f64)> {
    if c.line.code != "K1S" || c.dir <= 0. || !c.line.shared || c.track.beside_run.is_none()
        || super::seoul_bay(c).is_some() || super::refuge(c, at).is_some()
    {
        return None;
    }
    let other = &c.track.facing.as_ref()?.0;
    if other.dir >= 0. || other.line.code != c.line.code || !other.has_run() {
        return None;
    }
    let i = c.stations.partition_point(|s| s.meets < at);
    let (a, b) = (c.stations.get(i.checked_sub(1)?)?, c.stations.get(i)?);
    (a.stop.code == "P169" && b.stop.code == "P170" && at < b.meets).then_some((a.meets, b.meets))
}

/// Measure the offset of each coach along the same rails as the centre.
/// At the two platform marks keep the existing door alignments exactly.
/// Blend the offset only while a portion of the train straddles a mark.
pub(super) fn measured_fraction(c: &Course, at: f64) -> f64 {
    let Some((a, b)) = main_interval(c, at) else { return 0. };
    let f = ((at - a).min(b - at) / c.half_train).clamp(0., 1.);
    f * f * (3. - 2. * f)
}

pub(super) fn coach_centre(c: &Course, at: f64, length: f64, car: usize, measure: f64) -> f64 {
    let raw = at - c.half_train + length * (car as f64 + 0.5);
    if measure == 0. { return raw; }
    let lane = c.shift_beside(at, raw - at);
    raw + measure * (lane - raw)
}

/// The sample table in seoul/lanes.rs starts at the opposite end. Its
/// values are cumulative actual metres, including the changes in offset.
/// Inverting it between the two opposing stop markers keeps both calls
/// fixed and leaves the block timetable and the driver's course alone.
pub(super) fn along_rails(c: &Course, at: f64) -> f64 {
    if facing(c, at).is_none() && main_interval(c, at).is_none() {
        return at;
    }
    let Some(run) = c.track.beside_run.as_deref().filter(|r| r.len() >= 2) else { return at };
    let i = c.stations.partition_point(|s| s.meets < at);
    if i == 0 || i == c.stations.len() {
        return at;
    }
    let (a, b) = (c.stations[i - 1].meets, c.stations[i].meets);
    if at == b || b <= a {
        return at;
    }
    let measure = |d: f64| {
        let u = ((c.length - d + MARGIN) / STEP).clamp(0., (run.len() - 1) as f64);
        let j = (u as usize).min(run.len() - 2);
        run[j] + (u - j as f64) * (run[j + 1] - run[j])
    };
    let (lo, hi) = (measure(a), measure(b));
    let length = lo + (hi - lo) * ((at - a) / (b - a));
    let j = run.partition_point(|s| *s < length).clamp(1, run.len() - 1);
    let step = run[j] - run[j - 1];
    if step <= 0. {
        return at;
    }
    let sample = (j - 1) as f64 + (length - run[j - 1]) / step;
    c.length + MARGIN - STEP * sample
}

/// Both bogies, the grade and the wire follow the opposing track. Use the
/// same chord as a coach viewed while driving the facing train.
pub(super) fn pose(other: &Course, centre: f64, car: usize) -> CarPose {
    let p = other.coach(centre);
    CarPose {
        car,
        wire: at_shoe(other, centre, true),
        position: [p.x, p.y, p.z],
        rotation: [p.pitch, p.yaw, p.roll],
    }
}

#[cfg(test)]
mod continuity {
    use super::*;
    use crate::scene::turnout::{crossing_turnouts, turnouts};
    use crate::seoul::network::{Database, departure_course};

    #[test]
    fn cheonan_up_main_keeps_every_coach_on_its_measured_arc() {
        use crate::seoul::service::{counterpart, free_trains, read_runs, runs_file};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (_, c) = departure_course(&db, "K1S", 0, 1., None, None);
        let file = crate::seoul::city::read(&format!("data/{}", runs_file("K1S", 0.))).unwrap();
        let runs = read_runs(&file, "K1S").unwrap();
        let rows = free_trains(&runs, &c.line, 1., 0, &c.track, true);
        let calls = &rows.iter().find(|q| q.number == "K1908").unwrap().calls;
        let leg = calls.windows(2).find(|p| p[0].dep == 29400. && p[1].arr == 29520.).unwrap();
        let a = c.on_the_way(leg[0].station, true);
        let b = c.on_the_way(leg[1].station, true);
        let site = crossing_turnouts(&c).into_iter().find(|q| (q.start - 165327.57).abs() < 0.01).unwrap().start;
        let pass = leg[0].dep + (leg[1].arr - leg[0].dep) * ((site - a) / (b - a));
        let lane = |p| super::super::opposite(&c, None, p, false, false);
        let dist = |[x, y, z]: [f64; 3], p: [f64; 3]| (x - p[0]).hypot(y - p[1]).hypot(z - p[2]);
        let n = c.line.train.count as usize;
        let mut worst = [f64::NEG_INFINITY; 2];
        for tick in -2..2 {
            let t = pass + f64::from(tick) * 0.1;
            let pair = [t, t + 0.1].map(|s| counterpart(calls, s, true).unwrap());
            let bound = 0.1 * pair[0].v.max(pair[1].v) + 0.5 * 1.6 * 0.1 * 0.1 + 0.10;
            for car in 0..n {
                for changed in [false, true] {
                    let [p, q] = pair.map(|pos| {
                        let raw = c.on_the_way(pos.at, true);
                        let centre = if changed { along_rails(&c, raw) } else { raw };
                        let part = if changed { measured_fraction(&c, centre) } else { 0. };
                        lane(coach_centre(&c, centre, c.length_of_car, car, part))
                    });
                    let excess = dist(p, q) - bound;
                    let i = usize::from(changed);
                    worst[i] = worst[i].max(excess);
                    if changed { assert!(excess <= 0., "K1908 t={t:.9} car={car} excess={excess:.9}"); }
                }
            }
        }
        eprintln!("K1908 Cheonan t={pass:.9} cars={n} maximum excess before/after={worst:.9?}");
        assert!(worst[0] > 0. && worst[1] <= 0.);
        for stop in [a, b] {
            assert_eq!(along_rails(&c, stop), stop);
            for car in 0..n {
                let place = |d| {
                    let at = along_rails(&c, d);
                    lane(coach_centre(&c, at, c.length_of_car, car, measured_fraction(&c, at)))
                };
                assert!(dist(place(stop - 0.01), place(stop + 0.01)) < 0.04);
            }
        }
    }

    #[test]
    fn opposing_cars_measure_the_curve_without_moving_the_stop_markers() {
        let bytes = crate::seoul::city::read("data/seoul.json").unwrap();
        let db = Database::read(&bytes).unwrap();
        for key in ["KoS", "K1D"] {
            let (_, c) = departure_course(&db, key, 0, 1., None, None);
            for st in &c.stations {
                assert_eq!(along_rails(&c, st.meets), st.meets);
            }
            let sites = if key == "KoS" { turnouts(&c) } else { crossing_turnouts(&c) };
            let mut tested = 0;
            for site in sites {
                let at = site.start;
                if key == "KoS" && c.nearest(at).stop.code != "X110" || key == "K1D" && c.nearest(at).stop.code != "P157" {
                    continue;
                }
                let other = facing(&c, at).expect("shared up track");
                // Exercise every car whether or not the player can see it.
                // The scheduled camera sweep separately checks visible slots.
                let speed = c.limit(at) / 3.6;
                let delta = speed * 0.1;
                let point = |d: f64, car: usize| {
                    let centre = other.car(c.length - along_rails(&c, d), car as f64);
                    pose(other, centre, car).position
                };
                let distance = |[x, y, z]: [f64; 3], p: [f64; 3]| (x - p[0]).hypot(y - p[1]).hypot(z - p[2]);
                for tick in -2..2 {
                    let d = at - f64::from(tick) * delta;
                    let mut previous = None;
                    for car in 0..c.line.train.count as usize {
                        let p = point(d, car);
                        let moved = distance(p, point(d - delta, car));
                        assert!(moved <= delta + 0.5 * 1.6 * 0.1 * 0.1 + 0.10, "{key} {d} {car} {moved}");
                        if let Some(q) = previous {
                            assert!((distance(q, p) - c.length_of_car).abs() < 0.75, "{key} {d} {car}");
                        }
                        previous = Some(p);
                        tested += 1;
                    }
                }
            }
            assert!(tested > 0, "missing {key} turnout");
        }
    }
}

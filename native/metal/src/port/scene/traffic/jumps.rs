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

/// The sample table in seoul/lanes.rs starts at the opposite end. Its
/// values are cumulative actual metres, including the changes in offset.
/// Inverting it between the two opposing stop markers keeps both calls
/// fixed and leaves the block timetable and the driver's course alone.
pub(super) fn along_rails(c: &Course, at: f64) -> f64 {
    if facing(c, at).is_none() {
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

//! A common timetable cut at a pass has no terminal arrival. Keep only
//! passengers' trains for which the shared road can be identified.
use super::{Call, Run};
use crate::lines::Line;

pub(super) fn opposing<'a>(line: &Line, dir: f64, other: &'a Run) -> Option<&'a [Call]> {
    let calls = other.calls.as_slice();
    if !calls.last().is_some_and(|c| c.arr == 0. && c.dep > 0.) {
        return Some(calls);
    }
    match (line.code.as_str(), other.key.as_str(), other.type_.as_str()) {
        // A Seoul express starting on the surface must not enter K1's local
        // pair just because it passes Yongsan at the same station index.
        ("K1", "K1S", "서울 급행") => None,
        ("Kc", "KcS", "급행") => {
            // Southbound past Neunggok the Seoul trains have their own roads.
            // A following train would require an onward path at the pass.
            if !line.shared || dir >= 0. || other.dir <= 0. || line.stops.first()?.code != "K335" {
                return None;
            }
            let end = line.stops.iter().position(|s| s.code == "K321")?;
            let part = calls.get(..=end)?;
            (end > 0 && part[0].arr == 0. && part[end].arr == 0.
                && part.iter().enumerate().all(|(i, c)| c.station == i as f64 && c.dep > 0.))
                .then_some(part)
        }
        _ => Some(calls),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::{Database, departure};
    use crate::seoul::service::{booked_counterpart, place_calls, read_runs, runs_file};

    #[test]
    fn free_branches_keep_the_actual_pass_and_the_original_service() {
        let db = Database::read(include_bytes!("../../../../../assets/data/seoul.json")).unwrap();
        for (key, guest, station, expected) in [("Kc", "KcS", "대곡", 3), ("K1", "K1S", "용산", 1)] {
            let start = db.route(key).stops.iter().position(|s| s.name == station).unwrap();
            let (plan, tracks) = departure(&db, key, start, -1., None, None);
            let line = &plan.line;
            let c = crate::course::Course::new(line, -1., &tracks);
            for day in [0., 1.] {
                let bytes = crate::seoul::city::read(&format!("data/{}", runs_file(key, day))).unwrap();
                let runs = read_runs(&bytes, key).unwrap();
                let source = read_runs(&bytes, guest).unwrap();
                let mut clipped = 0;
                for r in runs.iter() {
                    let part = opposing(line, -1., r);
                    if r.key != guest || r.calls.last().unwrap().arr != 0. {
                        assert_eq!(part, Some(r.calls.as_slice()));
                        continue;
                    }
                    clipped += 1;
                    let full = source.iter().find(|s| s.key == guest && s.number == r.number).unwrap();
                    assert!(full.calls.last().unwrap().arr > 0.);
                    assert!(opposing(line, 1., r).is_none());
                    if key == "K1" {
                        assert!(part.is_none());
                        assert!(r.calls.iter().any(|p| line.stops[p.station as usize].name == station && p.arr == 0.));
                        continue;
                    }
                    let part = part.unwrap();
                    assert_eq!(part, &full.calls[..part.len()]);
                    assert_eq!(line.stops[part.len() - 1].name, "능곡");
                    assert!(part.len() < r.calls.len());
                    let placed = place_calls(part, key, -1., &c.track);
                    let at = |time| booked_counterpart(key, &placed, time, true);
                    for name in ["백마", "대곡"] {
                        let i = line.stops.iter().position(|s| s.name == name).unwrap();
                        let t = (part[i].arr + part[i].dep) * 0.5;
                        assert!(at(t).is_some_and(|v| v.dwell > 0. && v.at == placed[i].station));
                    }
                    let pass = part.last().unwrap().dep;
                    assert!(at(pass - 0.25).is_some_and(|v| v.v > 0. && v.dwell == 0.));
                    assert!(at(pass).is_none() && at(r.calls.last().unwrap().dep).is_none());
                    let mut broken = (**r).clone();
                    broken.calls.remove(1);
                    assert!(opposing(line, -1., &broken).is_none());
                }
                assert_eq!(clipped, if day == 0. { expected } else { 0 });
            }
        }
    }
}

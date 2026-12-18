//! src/seoul/yongsan-profile.ts
use crate::js;

// The two Yongsan-line bridges (OSM 308993307/311) cross over the
// Gyeongbu tracks, whose modelled rail level is about 23.3 m here.
// Estimated crest and underground approach, not survey elevations.
// Both inclines include the station flats and eased changes of grade.
pub const YONGSAN_CREST: f64 = 560.;
pub const YONGSAN_HEIGHT: f64 = 33.35;
pub const HYOCHANG_HEIGHT: f64 = 11.;

// The sparse OSM approaches to the two small underpasses (847193799/801)
// converge to ~2.7 m. Shift only these vertices normal to the pair; retain
// the original chainages, portal and high bridge abutments.
const RAMP: [[f64; 3]; 8] = [
    [-824.2, 3388.5, 0.72], [-810.4, 3412., 0.53], [-804.5, 3422.9, 0.38], [-795.9, 3440.5, 0.2],
    [-823., 3395.1, -0.72], [-813.1, 3413.5, -0.53], [-808., 3423.9, -0.38], [-799.2, 3441.9, -0.2],
];
pub fn align_ramp(x: &mut f64, z: &mut f64) {
    if *z < 3388. || *z > 3442. {
        return;
    }
    if let Some(r) = RAMP.iter().find(|r| r[0] == *x && r[1] == *z) {
        *x += 0.87 * r[2];
        *z -= 0.49 * r[2];
    }
}

/// `labels` are the names of the stops.
pub fn yongsan_profile(profile: &mut Vec<[f64; 3]>, labels: &[&str], distances: &[f64], path: Option<&mut [[f64; 3]]>) {
    let Some(y) = labels.iter().position(|s| *s == "용산") else { return };
    let Some(h) = labels.iter().position(|s| *s == "효창공원앞") else { return };
    if h.abs_diff(y) != 1 {
        return;
    }
    let Some(station) = profile.iter_mut().find(|p| p[0] == distances[h]) else { return };
    station[1] = HYOCHANG_HEIGHT;
    let d = distances[y] + js::sign(h as f64 - y as f64) * YONGSAN_CREST;
    // splice(-1, …) goes before the last entry when none lies beyond.
    let at = profile.iter().position(|p| p[0] > d).unwrap_or(profile.len() - 1);
    profile.insert(at, [d, YONGSAN_HEIGHT, 0.]);
    for p in path.into_iter().flatten() {
        let [x, z, _] = p;
        align_ramp(x, z);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};

    #[test]
    fn same_as_web() {
        check("seoul/yongsan-profile", |_, input| {
            let triples = |v: &Value| v.list().iter().map(|p| [p[0].num(), p[1].num(), p[2].num()]).collect::<Vec<_>>();
            let labels: Vec<_> = input["labels"].list().iter().map(Value::text).collect();
            let mut profile = triples(&input["profile"]);
            let mut path = input["path"].some().map(triples);
            yongsan_profile(&mut profile, &labels, &input["distances"].nums(), path.as_deref_mut());
            Value::object([("profile", profile.into()), ("path", path.into())])
        });
    }
}

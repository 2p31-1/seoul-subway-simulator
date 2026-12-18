//! src/scene/yongsan-traffic.ts
use crate::course::Course;
use crate::js;
use crate::scene::yongsan_tracks::{yongsan_train_path, TrainPath, YongsanPoint};

// Distance references relative to Yongsan in the game's network. The Line 1
// and Gyeongui–Jungang station centres supply the *lengths* of the two legs,
// never the geometry of the flyover. There is no published intermediate time.
const SEOUL: f64 = -3150.;
const CHEONGNYANGNI: f64 = 12753.;
pub struct Row {
    pub number: String,
    pub type_: String,
    pub line: String,
    pub days: String,
    pub stops: Vec<(String, f64)>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub at: f64,
    pub time: f64,
}
/// Always a KTX-Eum: `kind` is fixed in the web record.
#[derive(Clone, Debug, PartialEq)]
pub struct YongsanPassage {
    pub number: String,
    pub kind: &'static str,
    pub days: String,
    pub forward: f64,
    pub calls: [Call; 2],
}
pub struct YongsanTraffic {
    pub rail: TrainPath,
    pub paths: Vec<YongsanPassage>,
}

pub fn yongsan_passages(rows: &[Row]) -> Vec<YongsanPassage> {
    let mut paths: js::Map<String, YongsanPassage> = js::Map::new();
    for row in rows.iter() {
        if row.type_ != "KTX-이음" || row.line != "강릉선" && row.line != "중앙선" {
            continue;
        }
        let find = |name: &str| row.stops.iter().position(|s| s.0 == name);
        let (Some(i), Some(j)) = (find("서울역"), find("청량리")) else { continue };
        if i.abs_diff(j) != 1 {
            continue;
        }
        let start = row.stops[i].1;
        let end = row.stops[j].1;
        let forward = if i < j { 1. } else { -1. };
        if (end - start) * forward <= 0. {
            continue;
        }
        // A coupled Gangneung/Jungang train has two numbers but uses the
        // same single track at the same time. Keep one background model.
        let key = format!("{}/{}", js::string(start), js::string(end));
        if let Some(shared) = paths.get_mut(&key) {
            let mut days = js::Set::new();
            for day in shared.days.chars().chain(row.days.chars()) {
                days.add(day);
            }
            shared.days = days.keys().collect();
            continue;
        }
        let mut calls = [Call { at: SEOUL, time: start }, Call { at: CHEONGNYANGNI, time: end }];
        if forward < 0. {
            calls.reverse();
        }
        paths.set(key, YongsanPassage { number: row.number.clone(), kind: "eum", days: row.days.clone(), forward, calls });
    }
    paths.values().cloned().collect()
}

pub fn yongsan_traffic(c: &Course, rows: &[Row]) -> Option<YongsanTraffic> {
    if c.track.han.is_none() && &*c.line.code != "Kc" {
        return None;
    }
    let mut rail = yongsan_train_path(c)?;
    // Leave the final turnout empty. The branch comes within 3.5 m of
    // the commuter road 269 m north of Yongsan, before the nominal rail end.
    rail.track.end = js::min(rail.track.end, -310.);
    Some(YongsanTraffic { rail, paths: yongsan_passages(rows) })
}

// Both directions share one bridge. Keep a whole formation inside the
// mapped alignment, with the body supported by the two bogie pivots.
///
/// The bogie points of every car, in order.
pub fn yongsan_cars(rail: &TrainPath, path: &YongsanPassage, at: f64, lengths: &[f64]) -> Option<Vec<[YongsanPoint; 2]>> {
    let rail = &rail.track;
    let mut remaining = lengths.iter().fold(0., |total, length| total + length) / 2.;
    if at - remaining < rail.start || at + remaining > rail.end {
        return None;
    }
    Some(
        lengths
            .iter()
            .map(|length| {
                let centre = at + path.forward * (remaining - length / 2.);
                remaining -= length;
                let pivot = 0.35 * length * path.forward;
                [rail.point(centre - pivot), rail.point(centre + pivot)]
            })
            .collect(),
    )
}

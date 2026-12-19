//! src/scene/yongsan-traffic.ts
use crate::course::Course;
use crate::js;
use crate::scene::intercity::{Days, Row};
use crate::scene::yongsan_tracks::{yongsan_train_path, TrainPath, YongsanPoint};

// Distance references relative to Yongsan in the game's network. The Line 1
// and Gyeongui–Jungang station centres supply the *lengths* of the two legs,
// never the geometry of the flyover. There is no published intermediate time.
const SEOUL: f64 = -3150.;
const CHEONGNYANGNI: f64 = 12753.;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Call {
    pub at: f64,
    pub time: f64,
}
/// A KTX-Eum over the single track.
#[derive(Clone, Debug, PartialEq)]
pub struct YongsanPassage {
    pub number: &'static str,
    pub days: Days,
    pub forward: f64,
    pub calls: [Call; 2],
}
pub struct YongsanTraffic {
    pub rail: TrainPath,
    pub paths: Vec<YongsanPassage>,
}

pub fn yongsan_passages(rows: &[Row]) -> Vec<YongsanPassage> {
    let mut paths: Vec<YongsanPassage> = vec![];
    for row in rows {
        if row.type_ != "KTX-이음" || row.line != "강릉선" && row.line != "중앙선" {
            continue;
        }
        let find = |name: &str| row.stops.iter().position(|s| s.0 == name);
        let (Some(i), Some(j)) = (find("서울역"), find("청량리")) else { continue };
        if i.abs_diff(j) != 1 {
            continue;
        }
        let (start, end) = (row.stops[i].1, row.stops[j].1);
        let forward = if i < j { 1. } else { -1. };
        if (end - start) * forward <= 0. {
            continue;
        }
        let mut calls = [Call { at: SEOUL, time: start }, Call { at: CHEONGNYANGNI, time: end }];
        if forward < 0. {
            calls.reverse();
        }
        // A coupled Gangneung/Jungang train has two numbers but uses the
        // same single track at the same time. Keep one background model.
        if let Some(shared) = paths.iter_mut().find(|p| p.calls == calls) {
            shared.days = Days(shared.days.0 | row.days.0);
            continue;
        }
        paths.push(YongsanPassage { number: row.number, days: row.days, forward, calls });
    }
    paths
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::Value;
    use crate::scene::guro_yard::fixture::course;
    use crate::scene::intercity::ROWS;

    #[test]
    fn same_as_web() {
        let point = |p: &YongsanPoint| Value::from([p.s, p.x, p.y, p.z, p.dx, p.dz, p.yaw, p.pitch]);
        crate::oracle::check("scene/yongsan-traffic", |_, input| {
            let c = course(input);
            let Some(traffic) = yongsan_traffic(&c, &ROWS) else { return Value::Null };
            let (rail, lengths) = (&traffic.rail, input["lengths"].nums());
            let path = |p: &YongsanPassage| {
                let calls = p.calls.map(|q| [q.at, q.time]);
                Value::List(vec![p.number.into(), (p.days.0 as u32).into(), p.forward.into(), calls.into()])
            };
            let cars = |forward: f64| {
                let path = traffic.paths.iter().find(|p| p.forward == forward).unwrap();
                let places = input["places"].nums().into_iter();
                let pivots = |pair: [YongsanPoint; 2]| Value::from(pair.map(|p| point(&p)));
                let row = |at| yongsan_cars(rail, path, at, &lengths).map(|row| row.into_iter().map(pivots).collect::<Vec<_>>());
                places.map(row).collect::<Vec<_>>()
            };
            Value::object([
                ("rail", [rail.track.start, rail.track.end, rail.yongsan, rail.from, rail.to].into()),
                ("paths", Value::List(traffic.paths.iter().map(path).collect())),
                ("cars", [cars(1.), cars(-1.)].into()),
            ])
        });
    }
}

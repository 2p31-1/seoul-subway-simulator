//! src/scene/riverbus-route.ts
use crate::geom::{CatmullRomCurve3, Curve, Vector3, v3};
use crate::js;
use std::sync::OnceLock;

pub struct Pier {
    pub name: &'static str,
    pub latin: &'static str,
    pub x: f64,
    pub z: f64,
    pub angle: f64,
    pub width: f64,
    pub depth: f64,
    pub levels: f64,
    pub lands: &'static [(f64, f64, f64)],
}

// Centre and along-shore bearing in the Seoul metre grid. Local +Z faces
// the channel. Projected OSM outlines cross-checked with operator maps.
// The final shore ramp height is estimated from the rendered terrain.
pub const PIERS: [Pier; 8] = [
    Pier {
        name: "마곡",
        latin: "MAGOK",
        x: -11850.,
        z: -1002.,
        angle: -2.52,
        width: 45.,
        depth: 20.,
        levels: 1.,
        lands: &[(-11884., 7.2, -975.), (-11869., 7.2, -964.)],
    },
    Pier {
        name: "망원",
        latin: "MANGWON",
        x: -7366.,
        z: 1268.,
        angle: 0.806,
        width: 45.,
        depth: 22.,
        levels: 3.,
        lands: &[(-7336., 7.15, 1241.), (-7349., 7.15, 1231.)],
    },
    Pier {
        name: "여의도",
        latin: "YEOUIDO",
        x: -3846.,
        z: 4116.,
        angle: -2.37,
        width: 64.,
        depth: 24.,
        levels: 3.,
        lands: &[(-3886., 7.15, 4140.), (-3872., 7.15, 4155.)],
    },
    Pier {
        name: "압구정",
        latin: "APGUJEONG",
        x: 3400.,
        z: 4364.,
        angle: 2.317,
        width: 42.,
        depth: 22.,
        levels: 3.,
        lands: &[(3428., 8., 4405.), (3440., 8., 4393.)],
    },
    Pier {
        name: "옥수",
        latin: "OKSU",
        x: 3533.,
        z: 3019.,
        angle: -0.978,
        width: 40.,
        depth: 10.,
        levels: 1.,
        lands: &[(3485.4, 8.06, 2997.8)],
    },
    Pier {
        name: "서울숲",
        latin: "SEOUL FOREST",
        x: 5576.,
        z: 3144.,
        angle: 0.47,
        width: 37.,
        depth: 13.,
        levels: 1.,
        lands: &[(5577., 7.25, 3099.)],
    },
    Pier {
        name: "뚝섬",
        latin: "TTUKSEOM",
        x: 7821.,
        z: 4126.,
        angle: 0.35,
        width: 47.,
        depth: 14.,
        levels: 3.,
        lands: &[(7827., 7.4, 4093.), (7843., 7.4, 4099.)],
    },
    Pier {
        name: "잠실",
        latin: "JAMSIL",
        x: 9439.,
        z: 5242.,
        angle: 3.011,
        width: 41.,
        depth: 15.,
        levels: 3.,
        lands: &[(9438., 8.4, 5291.), (9455., 8.4, 5288.)],
    },
];

// Two lateral pairs and intermediate yellow buoys on Jamsil's approach.
// Estimated from Seoul photographs, aligned to the rendered bend.
// https://mediahub.seoul.go.kr/archives/2018112
pub const JAMSIL_BUOYS: [(f64, f64, u32); 8] = [
    (9234., 5086., 0xd6241b),
    (9259., 5019., 0x009755),
    (9294., 5119., 0xffb310),
    (9337., 5065., 0xffb310),
    (9330., 5155., 0xffb310),
    (9387., 5116., 0xffb310),
    (9359., 5198., 0xd6241b),
    (9420., 5164., 0x009755),
];

// Seoul winter timetable, 2026-12-01 to 2027-02-28. Each direction has
// eight hourly departures. Segment times exclude the five-minute dwell.
// https://scpm.seoul.go.kr/seoul-policy/evt0324
pub struct RiverLine {
    pub first: f64,
    pub from: usize,
    pub to: usize,
}
pub const RIVER_LINES: [RiverLine; 4] = [
    RiverLine { first: 11. * 60. + 22., from: 0, to: 2 },
    RiverLine { first: 13. * 60., from: 2, to: 0 },
    RiverLine { first: 12. * 60. + 22., from: 2, to: 7 },
    RiverLine { first: 11. * 60., from: 7, to: 2 },
];
const MINUTES: [f64; 7] = [19., 18., 29., 10., 14., 15., 14.];

// OSM ways 1490035963, 1441742054, 1527717246, 1527378115, 1527378114
// and 1443233864 at Jamsu. Waypoints approximate the route for scenery.
// Passage through the islands and between piers follows the rendered
// bridges. The approach to each landing is parallel to the pontoon.
const VIA: [&[(f64, f64)]; 7] = [
    &[
        (-11706., -1062.),
        (-11502., -970.),
        (-9667., 342.),
        (-9103., 698.),
        (-8190., 1114.),
        (-7770., 1232.),
        (-7568., 1327.),
        (-7490., 1346.),
    ],
    &[
        (-7284., 1579.),
        (-6322., 2543.),
        (-6113., 2672.),
        (-5847., 2818.),
        (-4779., 3238.),
        (-4243., 3502.),
        (-4009., 3661.),
        (-3809., 3868.),
        (-3784., 3948.),
    ],
    &[
        (-3714., 4065.),
        (-3609., 4094.),
        (-2657., 5067.),
        (-2410., 5280.),
        (-2162., 5469.),
        (-2053., 5537.),
        (-1343., 5854.),
        (-806., 5985.),
        (366., 6025.),
        (552., 5980.),
        (1175., 5853.),
        (1608., 5644.),
        (1782., 5520.),
        (2701., 4736.),
        (3190., 4445.),
    ],
    &[(3261., 4174.), (3228., 3967.), (3274., 3864.), (3500., 3480.), (3560., 3310.), (3580., 3140.)],
    &[
        (3610., 3067.),
        (3647., 3098.),
        (3693., 3091.),
        (3780., 3044.),
        (4065., 3093.),
        (4730., 3328.),
        (5020., 3389.),
        (5120., 3369.),
        (5380., 3210.),
    ],
    &[(5667., 3347.), (5763., 3434.), (6406., 3875.), (7095., 4266.), (7220., 4285.), (7566., 4160.), (7720., 4171.)],
    &[(7880., 4622.), (7970., 4744.), (8094., 4820.), (8668., 5012.), (9252., 5057.), (9352., 5136.)],
];
pub const HULL_LENGTH: f64 = 35.;
pub const BEAM: f64 = 9.5;
fn alongside(p: &Pier, s: f64, extra: f64) -> Vector3 {
    let off = p.depth * 0.5 + BEAM * 0.5 + 1.9 + extra;
    v3(p.x + s * js::cos(p.angle) - off * js::sin(p.angle), 0., p.z + s * js::sin(p.angle) + off * js::cos(p.angle))
}
fn path(i: usize) -> &'static CatmullRomCurve3 {
    static PATHS: [OnceLock<CatmullRomCurve3>; 7] = [const { OnceLock::new() }; 7];
    PATHS[i].get_or_init(|| {
        let (a, b) = (&PIERS[i], &PIERS[i + 1]);
        let ahead = |p: &Pier| js::sign(js::cos(p.angle));
        let mut points = vec![
            alongside(a, 0., 0.),
            alongside(a, ahead(a) * 12., 2.5),
            if i == 4 {
                alongside(a, 16., 42.)
            } else if i == 6 {
                alongside(a, 24., 58.)
            } else {
                alongside(a, ahead(a) * 36., 17.)
            },
        ];
        points.extend(VIA[i].iter().map(|&(x, z)| v3(x, 0., z)));
        points.extend([
            if i == 0 { alongside(b, -16., 50.) } else { alongside(b, -ahead(b) * 36., 17.) },
            alongside(b, -ahead(b) * 12., 2.5),
            alongside(b, 0., 0.),
        ]);
        // Align length samples to the spline knots. Mixing a long reach and
        // a short berth approach in one sample otherwise jolts the hull.
        let divisions = (points.len() - 1) * 128;
        let mut curve = CatmullRomCurve3::new(points);
        curve.arc_length_divisions = divisions;
        curve
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sailing {
    pub line: usize,
    pub trip: usize,
    pub section: usize,
    pub x: f64,
    pub z: f64,
    pub heading: f64,
    pub speed: f64,
    pub boarding: f64,
    pub at: Option<usize>,
}
fn ease(t: f64) -> f64 {
    t * t * (3. - 2. * t)
}
// Ten per cent of a run at each end is spent accelerating / braking.
// Scale both phases so that each arrival still hits the published minute.
fn position(line: usize, trip: usize, i: usize, t: f64, reverse: bool, at: Option<usize>) -> Sailing {
    let curve = path(i);
    let ramp = 0.1;
    let s = if t < ramp {
        t * t / (2. * ramp)
    } else if t > 1. - ramp {
        1. - ramp - (1. - t) * (1. - t) / (2. * ramp)
    } else {
        t - ramp * 0.5
    };
    let u = s / (1. - ramp);
    let dir = if reverse { -1. } else { 1. };
    let len = curve.get_length();
    let p = curve.get_point_at(u);
    let v = *curve.get_point_at(js::min(1., u + 22. / len)).sub(curve.get_point_at(js::max(0., u - 22. / len))).normalize();
    // Approach the common span at Dangsan and Hannam. Opposing trips
    // meet away from these two crossings on the published timetable.
    let gap = match i {
        1 => js::abs(p.x + 6150.),
        2 => js::abs(p.x - 3190.),
        _ => f64::INFINITY,
    };
    let lane = dir
        * (3. + 5. * ease(js::min(1., gap / 135.)))
        * ease(js::min(1., js::max(0., js::min(u, 1. - u) * len - 65.) / 130.));
    let speed = len * js::min_of([1., t / ramp, (1. - t) / ramp]) / ((1. - ramp) * MINUTES[i] * 60.);
    // The catamaran crabs sideways on the last boat length instead of
    // pivoting its bow or stern into the floating pontoon.
    let distance = js::min(u, 1. - u) * len;
    let dock = PIERS[if u < 0.5 { i } else { i + 1 }].angle;
    let forward = dock + if js::cos(dock) < 0. { js::PI } else { 0. };
    let target = js::atan2(v.z, v.x);
    let turn = js::atan2(js::sin(target - forward), js::cos(target - forward));
    let heading = forward + turn * ease(js::min(1., distance / 62.)) + if reverse { js::PI } else { 0. };
    Sailing { line, trip, section: i, x: p.x - lane * v.z, z: p.z + lane * v.x, heading, speed, at, boarding: 0. }
}

// KST seconds on the same service clock as the metro. The predeparture
// and end-of-trip berth windows are illustrative, not fleet assignments.
/// Refills `out`.
pub fn river_sailings(clock: f64, out: &mut Vec<Sailing>) {
    out.clear();
    let now = ((clock % 86400.) + 86400.) % 86400.;
    if now < 10. * 3600. || now > 22. * 3600. {
        return;
    }
    for (line, &RiverLine { first, from, to }) in RIVER_LINES.iter().enumerate() {
        let reverse = to < from;
        for trip in 0..8 {
            let mut elapsed = now - (first + trip as f64 * 60.) * 60.;
            if elapsed < -105. {
                break;
            }
            let mut start = from;
            while start != to {
                let end = if reverse { start - 1 } else { start + 1 };
                let section = start.min(end);
                let run = MINUTES[section] * 60.;
                let depart = run + if end == to { 105. } else { 300. };
                if elapsed <= depart {
                    let t = js::max(0., js::min(1., elapsed / run));
                    let at = if t == 0. {
                        Some(start)
                    } else if t == 1. {
                        Some(end)
                    } else {
                        None
                    };
                    let mut ship = position(line, trip, section, if reverse { 1. - t } else { t }, reverse, at);
                    if ship.at.is_some() {
                        let left = if t == 0. { -elapsed } else { js::min(elapsed - run, depart - elapsed) };
                        ship.boarding = ease(js::min(1., left / 3.));
                    }
                    out.push(ship);
                    break;
                }
                elapsed -= run + 300.;
                start = end;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::Value;

    fn row(s: &Sailing) -> Value {
        let ids = [s.line, s.trip, s.section].map(Value::from);
        let numbers = [s.x, s.z, s.heading, s.speed, s.boarding].map(Value::from);
        Value::List(ids.into_iter().chain(numbers).chain([s.at.into()]).collect())
    }
    /// The models are compared in riverbus.rs.
    pub(in crate::scene) fn sailings(input: &Value) -> Value {
        let mut list = vec![];
        Value::List(
            input
                .nums()
                .into_iter()
                .map(|clock| {
                    river_sailings(clock, &mut list);
                    Value::List(list.iter().map(row).collect())
                })
                .collect(),
        )
    }
}
#[cfg(test)]
pub(super) use tests::sailings;

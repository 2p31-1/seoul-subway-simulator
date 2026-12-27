//! Escalators down from the raised platforms of the airport railway. The openings in the
//! slab, the deck and the ground read their places here through platform_access.rs.
//! Gyeyang (#24696, #973, #41293, #33163), Geomam (#27863, #42419) and Unseo (#19213, #30748).
//! Widths and distances are estimates, read against the doors and people.
use super::moving_stairs::{Climb, Side};
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::platform_access::UNDERPASS_DROP;
use crate::scene::signs::Signs;

/// Half the length of the opening.
const RUN: f64 = 7.;
const GREEN: u32 = 0x5fa79b;
const RAIL: u32 = 0xcdd3d4;

#[derive(Clone, Copy)]
pub struct Belts {
    /// Middle of either belt from the middle of the opening.
    lane: f64,
    /// Half the width of the opening.
    pub half: f64,
}
pub fn belts(c: &Course, st: &Platform) -> Option<Belts> {
    if WEB_LOOK || c.line.code != "Ke" {
        return None;
    }
    match &*st.stop.code {
        "A06" | "A08" => Some(Belts { lane: 0.6, half: 1.2 }),
        // One on either side of the row of columns.
        "A07" => Some(Belts { lane: 0.95, half: 1.55 }),
        _ => None,
    }
}
/// How far the opening lies from the middle of the platform towards the outer wall. `right`
/// is the platform on the right of the course.
pub fn outward(c: &Course, st: &Platform, right: bool) -> f64 {
    if belts(c, st).is_none() {
        return 0.;
    }
    match &*st.stop.code {
        // For Seoul they lie between the doors and the thick columns.
        "A06" if right == (c.dir > 0.) => 0.05,
        "A06" => 1.1,
        "A08" => 1.05,
        _ => 0.,
    }
}

/// The belts run down from `d - RUN` to the landing under `d + RUN`.
pub fn descend(b: &Batch, x: f64, f: f64, d: f64, roof: f64, labels: &Signs, Belts { lane, half }: Belts) {
    let low = f - UNDERPASS_DROP;
    let n = js::round(UNDERPASS_DROP / 0.2);
    let run = UNDERPASS_DROP / js::tan(PI / 6.);
    let head = d - RUN + 1.05;
    let foot = head + run;
    let climb = Climb { b, d: foot, way: -1., f: low, steps: n, run: run / n, rise: UNDERPASS_DROP / n, drift: 0., crest: true };
    for k in [-1., 1.] {
        let q = x + k * lane;
        for i in js::range(0., n) {
            // Wide enough to be read as a way out (register_exits).
            let h = f - UNDERPASS_DROP * (i + 1.) / n;
            b.box_(Mat::RUBBER, head + run * (i + 0.5) / n, q, h - 0.13, 1., 0.2, run / n + 0.006, 0x1f2325);
        }
        climb.treads(q, 0.84);
        climb.plate(q, 0.9);
        for o in [-0.5, 0.5] {
            climb.side(q + o, Side::Tint(0x2f7a62));
        }
        // White posts with a black head and a yellow notice stand before the belts, a rail
        // of steel hoops between them (#27863, #30748).
        let gate = d - RUN - 1.15;
        let edge = x + k * (half + 0.02);
        b.box_(Mat::PAINT, gate, edge, f + 0.46, 0.15, 0.92, 0.12, 0xe9ebe9);
        b.box_(Mat::RUBBER, gate, edge, f + 0.99, 0.15, 0.14, 0.12, 0x202325);
        b.box_(Mat::PAINT, gate - 0.063, edge, f + 0.5, 0.1, 0.3, 0.008, 0xe0b428);
        for y in [0.45, 0.95] {
            b.rod(Mat::CHROME, b.coord(gate + 0.06, edge, f + y), b.coord(d - RUN, edge, f + y), 0.022, RAIL, 0.);
        }
        b.box_(Mat::CEMENT, d, x + k * half, f - 3., 0.052, 6., 2. * RUN, 0xa9adab);
        // Green glass on a kerb under a steel rail.
        let guard = x + k * (half + 0.06);
        b.box_(Mat::GRANITE, d, guard, f + 0.06, 0.12, 0.12, 2. * RUN + 0.1, 0xa9a9a5);
        b.box_(Mat::GLASS, d, guard, f + 0.57, 0.02, 0.9, 2. * RUN, GREEN);
        b.pipe(Mat::CHROME, d - RUN, d + RUN, guard, f + 1.08, 0.032, RAIL);
        for i in js::range_to(0., 7.) {
            b.box_(Mat::STEEL, d - RUN + 2. * i, guard + k * 0.03, f + 0.56, 0.04, 1., 0.06, 0xb7babb);
        }
    }
    let gate = d - RUN - 1.15;
    b.box_(Mat::PAINT, gate, x, f + 0.46, 0.15, 0.92, 0.12, 0xe9ebe9);
    b.box_(Mat::RUBBER, gate, x, f + 0.99, 0.15, 0.14, 0.12, 0x202325);
    b.box_(Mat::PAINT, gate - 0.063, x, f + 0.5, 0.1, 0.3, 0.008, 0xe0b428);
    let wide = 2. * half;
    if lane > 0.7 {
        // The floor goes on between the belts, under the columns.
        b.box_(Mat::GRANITE, d, x, f - 0.09, 2. * (lane - 0.57), 0.18, 2. * RUN, 0xb2b3b1);
    }
    b.box_(Mat::RUBBER, (foot + d + RUN) / 2., x, low - 0.066, wide, 0.132, d + RUN - foot + 0.3, 0x313339);
    b.box_(Mat::RUBBER, d, x, low - 0.24, wide, 0.039, 2. * RUN, 0x202423);
    // The cut face of the slab over the foot, and the tiled passage that turns away there.
    let end = d + RUN;
    b.box_(Mat::CEMENT, end + 0.05, x, (f - 0.15 + low + 2.5) / 2., wide, f - 0.15 - low - 2.5, 0.1, 0xa9adab);
    b.box_(Mat::GRANITE, end + 1.3, x, low - 0.066, wide, 0.132, 2.6, 0xb7b7b2);
    b.box_(Mat::BASE, end + 1.3, x, low + 2.56, wide, 0.12, 2.6, 0xd8d8d2);
    b.box_(Mat::LAMP, end + 1.3, x, low + 2.48, 0.16, 0.04, 1.8, 0xf6f3e8);
    b.box_(Mat::BASE, end + 2.6, x, low + 1.25, wide, 2.5, 0.1, 0xd5d3ca);
    for k in [-1., 1.] {
        b.box_(Mat::BASE, end + 1.3, x + k * half, low + 1.25, 0.06, 2.5, 2.6, 0xd5d3ca);
    }
    b.box_(Mat::GLASS, end, x, f + 0.57, wide + 0.12, 0.9, 0.02, GREEN);
    b.box_(Mat::CHROME, end, x, f + 1.08, wide + 0.18, 0.06, 0.06, RAIL);
    b.box_(Mat::BUMPS, d - RUN - 0.4, x, f + 0.013, wide, 0.025, 0.4, WHITE);
    for o in [-0.8, 0.8] {
        b.box_(Mat::STEEL, d - 7.15, x + o, (roof + f + 2.39) / 2., 0.047, roof - f - 2.39, 0.044, 0x777f89);
    }
    b.box_(Mat::RUBBER, d - 7.15, x, f + 2.39, 2.35, 0.57, 0.19, 0x141e26);
    b.face(labels.exit, d - 7.25, x, f + 2.39, 2.28, 0.535, 0., WHITE, 0.);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::platform_access::stair_holes;
    use crate::scene::way::gap_at;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// The opening leaves room beside the doors and stays inside the platform, and is at one
    /// place for the trains of both directions.
    #[test]
    fn openings_leave_a_passage_beside_the_doors() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for code in ["A06", "A07", "A08"] {
            let mut seen: Vec<[f64; 2]> = vec![];
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0.0_f64 { 0 } else { data.route("Ke").stops.len() - 1 };
                let (plan, tracks) = departure(&data, "Ke", start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
                // The platform of the train is on the left in layout coordinates.
                assert_eq!(st.side, -1.0_f64, "{code} {dir}");
                let holes = stair_holes(&c, st, gap_at(&c, st.d));
                let half = gap_at(&c, st.d) / 2.0_f64;
                for [l, r] in &holes {
                    let (near, far) = (l.abs().min(r.abs()) - half - st.edge, l.abs().max(r.abs()) - half - st.edge);
                    assert!(near > 1.1_f64, "{code} {dir} {near}");
                    assert!(far < st.width.unwrap() - 0.3_f64, "{code} {dir} {far}");
                }
                // Mirrored for the other direction.
                let own = if dir > 0.0_f64 { holes[1] } else { [-holes[0][1], -holes[0][0]] };
                seen.push(own);
            }
            assert!((seen[0][0] - seen[1][0]).abs() < 0.05_f64, "{code} {seen:?}");
        }
    }
}

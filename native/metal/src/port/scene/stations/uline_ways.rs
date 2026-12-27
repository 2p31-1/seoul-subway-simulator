//! Which way the stairs of a U Line station go down. They, the lift beyond
//! their foot and the hall below stay where they are for trains of both
//! directions.
use super::uline::u_line_hall;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, P};
use crate::scene::platform_access::{UNDERPASS_DROP, below_concourse};
use crate::scene::platform_finish::toned_way;

/// Metres from the middle of the platform towards the foot of the stairs.
pub const LIFT: f64 = 10.9;
pub const BOARD: f64 = 3.4;
/// Against the wall between the foot of the stairs and the lift (#29351,
/// #29353, #29355, #44711, #7226). The distance is an estimate.
const MACHINE: f64 = 8.5;
const TONE: u32 = 0xffffff;

/// The stairs go down towards Balgok, the first stop, at City Hall (#29337),
/// Jungang (#44711, #44713), Dongo (#7226, #45991), Hyoja (#29349), Gonje
/// (#29351), Eoryong (#29353) and Songsan (#29355). The provincial office
/// (#29347) and Heungseon (#8963) are less clear. At Balgok they lead towards the buffers
/// (#26457, #34112, #446), at Tapseok back along the line (#43852, #43853).
fn towards_balgok(stop: &str) -> bool {
    matches!(stop, "U110" | "U114" | "U115" | "U117" | "U118" | "U120" | "U121" | "U122" | "U123" | "U124" | "U125")
}
/// 1 where they go down the way the train runs, else -1. Towards Tapseok they
/// do so at LRT Uijeongbu (#6459, #43835) and Saemal (#6771, #6774). At Beomgol
/// that is an estimate.
pub fn foot(c: &Course, st: &Platform) -> f64 {
    if WEB_LOOK || !u_line_hall(&c.line.code, &st.stop.code) {
        return 1.;
    }
    if towards_balgok(&st.stop.code) { -c.dir } else { c.dir }
}
/// At City Hall (#31118, #33231), Dongo (#45991, #7230) and the provincial office (#31139,
/// #33241) an escalator runs beside the stairs, on the side of the windows. Half the width of
/// the opening for both. The widths are estimates.
pub fn belt_well(st: &Platform) -> Option<f64> {
    (!WEB_LOOK && matches!(&*st.stop.code, "U114" | "U118" | "U120")).then_some(BELT_WELL)
}
const BELT_WELL: f64 = BELT_STEPS + 0.6;
/// Half the width of the stairs there.
pub const BELT_STEPS: f64 = 0.875;
/// From the middle of that opening to the middle of the stairs and of the escalator.
pub const BELT_OFFS: [f64; 2] = [BELT_WELL - BELT_STEPS, BELT_WELL - 0.6];
/// Distance from the wall to the middle of the opening.
pub fn off_wall(st: &Platform) -> f64 {
    belt_well(st).map_or(1.62, |half| 0.54 + half)
}
/// The end of the station from which the street is reached: 1 towards larger `d`, else -1.
/// Where the photographs show no stairs outside, it is taken to be that of the lift.
pub fn way_out(c: &Course, st: &Platform) -> f64 {
    super::uline_street::single_end(&st.stop.code).map_or_else(|| foot(c, st), |end| end * c.dir)
}
/// Where the drink machine stands. Without stairs it is in the first `bay`, as
/// the trains for Tapseok count them.
pub fn machine(c: &Course, st: &Platform, bay: f64) -> f64 {
    match () {
        _ if WEB_LOOK => bay,
        _ if below_concourse(st) => st.d + foot(c, st) * MACHINE,
        _ => st.d + c.dir * (bay - st.d),
    }
}
/// The wall over the way out at the foot, on the other side of the well than
/// `underpass_end` has it.
pub fn turned_end(b: &Batch, d: f64, x: f64, f: f64, half: f64, way: f64) {
    let head = f - UNDERPASS_DROP + 2.5;
    b.box_(Mat::CEMENT, d + way * 7.05, x, (f - 0.15 + head) / 2., 2. * half + 0.05, f - 0.15 - head, 0.1, 0xa9adab);
}
/// Ribbed slabs from one door to the head of the stairs whose middle is at
/// `well`. Gives the door they start at.
pub fn way_to_stairs(b: &Batch, doors: &[f64], [from, x]: [f64; 2], well: f64, way: f64, f: f64) -> Option<f64> {
    let to = well - way * 7.52;
    if way > 0. {
        return toned_way(b, doors, from, x, to, f, TONE);
    }
    let door = doors.iter().copied().filter(|&d| d > to + 0.5).fold(f64::INFINITY, js::min);
    if !door.is_finite() || js::abs(x - from) < 0.4 {
        return None;
    }
    let (h, turn) = (f + 0.018, x - js::sign(x - from) * 0.15);
    let p = |d: f64, x: f64| b.coord(d, x, h);
    b.quad(Mat::RIBS, p(door - 0.15, from), p(door + 0.15, from), p(door + 0.15, turn), p(door - 0.15, turn), TONE, 0.3);
    let strip = [P(x - 0.15, h), P(x + 0.15, h)];
    b.sweep(Mat::BUMPS, door - 0.15, door + 0.15, &strip, TONE, 0.3, 3.2);
    b.sweep(Mat::RIBS, to, door - 0.15, &strip, TONE, 0.3, 3.2);
    Some(door)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::concourse::station_hall;
    use crate::scene::geometry::BoxCall;
    use crate::scene::props::placing::platform::clear;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;

    /// Trains of both directions find the lift, the board, the machine, the foot
    /// of the stairs and the gates at the same place on the ground.
    #[test]
    fn the_stairs_and_lifts_of_the_u_line_stay_where_they_are() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        // The app has the trees before any station (`Grounds::new`).
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let near = |a: f64, b: f64| js::abs(a - b) < 0.001;
        let sized = |b: &BoxCall, [w, h, l]: [f64; 3]| near(b.w, w) && near(b.h, h) && near(b.l, l);
        let mut halls = 0;
        // Towards Tapseok, the last stop, or towards Balgok.
        for (code, side) in [("U113", 1.), ("U119", 1.), ("U117", -1.), ("U118", -1.), ("U124", -1.)] {
            let mut seen: Vec<Vec<(&str, [f64; 2])>> = vec![];
            let mut own: Vec<([[f64; 2]; 3], [f64; 2])> = vec![];
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route("Kj").stops.len() - 1 };
                let (plan, tracks) = departure(&db, "Kj", start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|st| &*st.stop.code == code).unwrap();
                // On its own course, which the model often is not drawn on.
                let spots = [foot(&c, st) * LIFT, foot(&c, st) * BOARD, machine(&c, st, st.d) - st.d].map(|k| {
                    let p = c.place(st.d + k, 0., 0.);
                    [p.x, p.z]
                });
                let axis = c.frame(st.d);
                own.push((spots, [axis.dx, axis.dz]));
                drop(clear::drawn());
                drop(Station::new(&c, &kit, st, &net));
                let model = clear::drawn().unwrap();
                let (c, st, f) = (&model.c, &model.st, c.line.train.floor - 0.026);
                let all = |on: &dyn Fn(&BoxCall) -> bool| model.boxes.iter().filter(|b| on(b)).copied().collect::<Vec<_>>();
                let lifts = all(&|b| near(b.w, 2.2) && near(b.l, 2.4) && b.h > 3.);
                let by_lift = |b: &BoxCall| lifts.iter().any(|l| js::abs(b.d - l.d) < 1.4 && js::abs(b.x - l.x) < 1.2);
                let doors = all(&|b| sized(b, [0.98, 2.02, 0.02]) && by_lift(b));
                let boards = all(&|b| sized(b, [1.62, 0.46, 0.16]));
                let machines = all(&|b| sized(b, [0.78, 1.84, 1.14]));
                let feet = all(&|b| near(b.w, 2.2) && near(b.l, 0.24) && b.y < f - 5.);
                let hall = station_hall(c, st);
                let mut things = vec![("lift", &lifts), ("lift door", &doors), ("board", &boards), ("machine", &machines)];
                if hall.is_some() {
                    things.push(("foot", &feet));
                }
                let mut list = vec![];
                for (name, boxes) in things {
                    assert_eq!(boxes.len(), 2, "{code} {dir:+}: {name}");
                    for b in boxes {
                        let along = (b.d - st.d) * c.dir * side;
                        assert!(along > 0., "{code} {dir:+}: the {name} is {along:.1} m from the middle");
                        let p = c.place(b.d, b.x * c.layout_sign(b.d), 0.);
                        list.push((name, [p.x, p.z]));
                    }
                }
                // The machine stands clear of the stairs, the lift and the piers.
                let piers = all(&|b| near(b.w, 0.44) && near(b.l, 0.49));
                for m in &machines {
                    assert!(js::abs(m.d - st.d) - m.l / 2. > 7.1, "{code} {dir:+}: the machine is beside the stairs");
                    for b in piers.iter().chain(&lifts) {
                        let apart = |a: f64, b: f64, size: f64| js::abs(a - b) > size / 2.;
                        assert!(apart(m.d, b.d, m.l + b.l) || apart(m.x, b.x, m.w + b.w), "{code} {dir:+}: the machine is in something");
                    }
                }
                if let Some(hall) = hall {
                    halls += 1;
                    let p = hall.place(c, hall.gate, (hall.left + hall.right) / 2., 0.);
                    list.push(("gate", [p.x, p.z]));
                    let along = (hall.track_d(hall.gate) - st.d) * c.dir * side;
                    assert!(along > 7., "{code} {dir:+}: the gates are {along:.1} m from the middle");
                }
                seen.push(list);
            }
            for (p, q) in own[0].0.iter().zip(&own[1].0) {
                let [dx, dz] = own[0].1;
                let off = js::abs((p[0] - q[0]) * dx + (p[1] - q[1]) * dz);
                assert!(off < 2., "{code}: {off:.1} m along between the places on the two tracks");
            }
            // The two tracks are surveyed apart and differ along the line.
            for (name, p) in &seen[0] {
                let off = |q: &(&str, [f64; 2])| (p[0] - q.1[0]).hypot(p[1] - q.1[1]);
                let off = seen[1].iter().filter(|q| q.0 == *name).map(off).fold(f64::INFINITY, js::min);
                assert!(off < 3.5, "{code}: the {name} is {off:.1} m from the one of the other direction");
            }
        }
        assert!(halls > 0, "no hall below the stairs");
    }
}

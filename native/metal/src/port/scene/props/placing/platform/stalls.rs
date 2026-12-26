//! The bays of the shops and the waiting room on the islands of Line 1. Which
//! one they take in reality was not seen from near, so it is an estimate.
//!
//! The boards over the platform hang 2.29 to 2.45 m above the floor, and the
//! roof of a shop is 2.57 m high, that of the room 2.9 m. Of four bays the
//! first has the name of the station, the second the arrivals and the third
//! the direction. Only the fourth is free, and it has a seat.
use super::bare;
use crate::js;
use crate::material::WEB_LOOK;

/// The one of the bays `free` of stairs nearest to the ninth. Arrival boards
/// that would hang over stairs go to the bays beside them, so those two bays on
/// from a bay at which `stairs` is true are out. A bay with a column that
/// `stands` in the way comes last.
pub(crate) fn stall_bay(free: &[f64], stairs: impl Fn(f64) -> bool, stands: impl Fn(f64) -> bool) -> Option<f64> {
    let nearest = |p: &f64, q: &f64| js::abs(p - 9.).total_cmp(&js::abs(q - 9.));
    let any = free.iter().copied().min_by(nearest);
    if WEB_LOOK || bare() {
        return any;
    }
    let clear: Vec<f64> = free.iter().copied().filter(|i| i % 4. == 3. && !stairs(i - 2.) && !stairs(i + 2.)).collect();
    let open = clear.iter().copied().filter(|&i| !stands(i)).min_by(nearest);
    open.or_else(|| clear.iter().copied().min_by(nearest)).or(any)
}

#[cfg(test)]
mod tests {
    use super::super::clear::{Drawn, drawn};
    use super::*;
    use crate::course::Course;
    use crate::material::Surfaces;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::collections::BTreeSet;
    use std::sync::Arc;

    #[test]
    fn a_shop_takes_the_bay_of_a_seat() {
        if WEB_LOOK {
            return;
        }
        let bays: Vec<f64> = (0..21).map(f64::from).collect();
        let none = |_: f64| false;
        assert_eq!(stall_bay(&bays, none, none), Some(7.));
        // Stairs in the middle send the boards of the ninth bay to those beside it.
        assert_eq!(stall_bay(&bays, |i| (8_f64..=12_f64).contains(&i), none), Some(3.));
        assert_eq!(stall_bay(&bays, none, |i| i == 7_f64), Some(11.));
        // With a column in every bay it is still not under a board.
        assert_eq!(stall_bay(&bays, none, |_| true), Some(7.));
        assert_eq!(stall_bay(&[4., 5.], none, none), Some(5.));
        assert_eq!(stall_bay(&[], none, none), None);
    }

    /// No board hangs into the roof of a shop or of the waiting room, on the
    /// finished models. Whatever lies wholly inside is a part of the thing.
    #[test]
    fn no_board_hangs_into_a_shop() {
        if WEB_LOOK {
            return;
        }
        // The fascia, across, up and along, and its middle above the floor.
        const ROOFS: [([f64; 3], f64); 2] = [([2.12, 0.42, 3.52], 2.36), ([2.74, 0.6, 5.04], 2.6)];
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        // The app has the trees before any station (`Grounds::new`).
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let (mut seen, mut wrong) = (BTreeSet::new(), vec![]);
        for line in ["K1", "K1S", "Kc"] {
            for dir in [1_f64, -1_f64] {
                let start: usize = if dir > 0_f64 { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                for st in &c.stations {
                    drop(drawn());
                    drop(Station::new(&c, &kit, st, &net));
                    let Some(Drawn { st, boxes, .. }) = drawn() else { continue };
                    let near = |a: f64, b: f64| js::abs(a - b) < 0.001_f64;
                    for (roof, ([w, h, l], up)) in boxes.iter().flat_map(|b| ROOFS.map(|r| (b, r))) {
                        if !(near(roof.w, w) && near(roof.h, h) && near(roof.l, l)) {
                            continue;
                        }
                        let code = st.stop.code.as_str();
                        seen.insert(code.to_string());
                        let floor = roof.y - up;
                        let top = roof.y + h / 2_f64;
                        for b in &boxes {
                            let foot = b.y - js::abs(b.h) / 2_f64;
                            // Hung, and not a column or a wall.
                            if foot < floor + 1.5_f64 || b.rx != 0_f64 || b.ry != 0_f64 || b.rz != 0_f64 {
                                continue;
                            }
                            let along = (js::abs(b.l) + l) / 2_f64 - js::abs(b.d - roof.d);
                            let across = (js::abs(b.w) + w) / 2_f64 - js::abs(b.x - roof.x);
                            let deep = js::min(js::min(along, across), top - foot);
                            let own = js::abs(b.d - roof.d) + js::abs(b.l) / 2_f64 < l / 2_f64 + 0.03_f64
                                && js::abs(b.x - roof.x) + js::abs(b.w) / 2_f64 < w / 2_f64 + 0.03_f64
                                && b.y + js::abs(b.h) / 2_f64 < top + 0.03_f64;
                            if deep > 0.01_f64 && !own {
                                let at = b.d - st.d;
                                wrong.push(format!("{line} {dir:+} {code}: {:.2}×{:.2}×{:.2} at {at:+.1}, {deep:.2} m deep", b.w, b.h, b.l));
                            }
                        }
                    }
                }
            }
        }
        println!("{seen:?}");
        for code in ["140", "K111", "K118"] {
            assert!(seen.contains(code), "no shop at {code}: {seen:?}");
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}

//! Things before exits of stations on viaducts that no other table had for want
//! of a model or of a closer look at the pictures. The exit is read in the
//! photograph or, where a station has only one, known by its door. What stands
//! there and on which side was seen. The metres are estimates against the door.
use super::super::street_more_kr::More::Shelter;
use super::forecourt::{Look, Square, Thing::*};
use super::sites_l1::SLATE;
use super::sites_metro::Extra::{Bollard, Cycles};

pub(super) static SQUARES: &[Square] = &[
    // Shared cycles in one row on the right (#18991, #24420).
    Square { station: "초지", exit: "4", spots: &[(Metro(Cycles(4)), 5., 0.2, Look::Out)] },
    // Along the wall left of the gate (#18464, #2529).
    Square { station: "방학", exit: "1", spots: &[(Metro(Cycles(2)), -3., -1., Look::Out)] },
    // Along the kerb on the right, from the steps to the back (#28312).
    Square {
        station: "신대방",
        exit: "1",
        spots: &[(Metro(Bollard), 2.4, -1.5, Look::Out), (Metro(Bollard), 2.5, -2.3, Look::Out), (Metro(Bollard), 2.6, -3.1, Look::Out)],
    },
    // On the right, its shutter to the path (#21567). It stands further from the
    // path than in the picture, past the pillar of the gate under the deck.
    Square { station: "창동", exit: "1", spots: &[(Kiosk(SLATE), 8.6, -0.4, Look::Left)] },
    // Behind the roof of the exit, open to the road on the right (#4296).
    Square { station: "원인재", exit: "6", spots: &[(Other(Shelter), 4.2, -12.5, Look::Right)] },
    // The roofed racks along the hedge, across the square on the right (#49371,
    // #49376).
    Square { station: "신답", exit: "", spots: &[(Shed(2), 15., 12.6, Look::Left)] },
];

#[cfg(test)]
mod tests {
    use super::super::forecourt::{grounds, square};
    use super::super::sites::WITH_STREETS;
    use super::*;
    use crate::geom::v3;
    use crate::js;
    use crate::scene::land::{Land, Surface};
    use crate::scene::storefronts::testing::batch;
    use crate::scene::subway_entrances::entrances;

    /// Level ground, all of it free.
    struct Free;
    impl Surface for Free {
        fn ground(&self, _: f64, _: f64) -> f64 {
            5.
        }
    }
    impl Land for Free {
        fn water(&self, _: f64, _: f64) -> bool {
            false
        }
        fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
            false
        }
        fn rail_pier_clear(&self, _: f64, _: f64, _: f64, _: bool) -> bool {
            true
        }
    }

    /// Everything on the list is drawn on ground of its own, apart from what
    /// other tables have at the station.
    #[test]
    fn each_thing_stands_on_its_own_ground() {
        let all = grounds();
        for s in SQUARES {
            let rows: Vec<_> = all.iter().filter(|(station, _)| *station == s.station).map(|(_, points)| points).collect();
            assert!(!WITH_STREETS || rows.len() >= s.spots.len(), "{}", s.station);
            for (i, row) in rows.iter().enumerate() {
                for other in &rows[i + 1..] {
                    let gaps = row.iter().flat_map(|p| other.iter().map(move |q| js::hypot(&[p[0] - q[0], p[1] - q[1]])));
                    assert!(gaps.fold(f64::INFINITY, js::min) > 0.05, "{}", s.station);
                }
            }
            let e = entrances().find(|e| e.station == s.station && e.exit == s.exit).unwrap();
            let b = batch();
            square(&b, &Free, e);
            let draws = b.finish().draws;
            let near = draws.iter().filter(|d| d.range.is_some_and(|r| r.near == 0.));
            let seats: Vec<_> = near.flat_map(|d| d.instances.iter().map(|i| *v3(0., 0., 0.).apply_matrix4(i.matrix()))).collect();
            let filled = rows.iter().filter(|row| {
                let n = row.len() as f64;
                let [x, z] = [0, 1].map(|k| row.iter().map(|p| p[k]).sum::<f64>() / n);
                seats.iter().any(|q| js::hypot(&[q.x - x, q.z - z]) < 1.6)
            });
            assert!(filled.count() >= if WITH_STREETS { s.spots.len() } else { 0 }, "{}", s.station);
        }
    }
}

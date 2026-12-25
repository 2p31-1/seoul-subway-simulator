//! Stations of lines 1 and 4 on the surface whose squares were still empty.
//! The number of every exit is read in a photograph, or the station has only
//! one. What stands there and on which side was seen. The metres are estimates
//! from the photographs, measured against the door.
use super::forecourt::{Look, Square, Thing};
use super::sites_l1::Door;
use super::sites_metro::Extra;
use Thing::{Metro, Phone, Rack};

/// Frames of the telephone boxes before Dongam.
const TEAL: u32 = 0x3f8f97;

pub(super) static SQUARES: &[Square] = &[
    // Single cycles along the trees left of the round roof, and a roof over more
    // of them further in (#3701). Their number is an estimate.
    Square { station: "온수", exit: "2", spots: &[(Metro(Extra::Cycles(6)), -5.6, -1.2, Look::Right), (Rack(1), -6., -6., Look::Right)] },
    // Two boxes side by side at the wall, left of the three doors (#18976).
    Square { station: "동암", exit: "2", spots: &[(Phone(TEAL), -8., 0.8, Look::Out), (Phone(TEAL), -9., 0.8, Look::Out)] },
    // Two stalls under bright parasols, left of the mouth (#24894).
    Square {
        station: "동작",
        exit: "5",
        spots: &[(Metro(Extra::Rainbow), -4.6, 1., Look::Out), (Metro(Extra::Rainbow), -7.3, 0.4, Look::Out)],
    },
];

/// Doors that the front of the station draws, or that look another way than the
/// exit of the app.
pub(super) static DOORS: &[Door] = &[
    // Exit 2. Cycles under the eaves, past the round column on the right (#28447).
    Door { station: "불암산", at: [8911.32, -11529.73], yaw: -2.1975, spots: &[(Metro(Extra::Cycles(3)), 4.7, 2.4, Look::Out)] },
    // The only exit, from the foot of the stairs on the map. Stalls on the side
    // of the district office and a bed across the way (#26992). The stalls have
    // awnings, the carts here are the nearest thing to them.
    Door {
        station: "금천구청",
        at: [-7391.99, 12209.64],
        yaw: -1.2724,
        spots: &[
            (Metro(Extra::Cart), 5.2, 8., Look::Left),
            (Metro(Extra::Cart), 5.2, 10.4, Look::Left),
            (Metro(Extra::Bed(4)), -5.2, 9., Look::Right),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::super::Batch;
    use super::super::forecourt::{square, street_doors};
    use super::super::sites::WITH_STREETS;
    use super::*;
    use crate::model::Shape;
    use crate::scene::land::{Land, Surface};
    use crate::scene::storefronts::testing::batch;
    use crate::scene::subway_entrances::entrances;

    /// Level ground, all of it free or all of it road.
    struct Ground(bool);
    impl Surface for Ground {
        fn ground(&self, _: f64, _: f64) -> f64 {
            5.
        }
    }
    impl Land for Ground {
        fn water(&self, _: f64, _: f64) -> bool {
            false
        }
        fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
            false
        }
        fn rail_pier_clear(&self, _: f64, _: f64, _: f64, _: bool) -> bool {
            self.0
        }
    }

    /// Every station of the two tables gets its things from the same calls as
    /// the app, with room to spare below the 40,000 triangles of one place.
    #[test]
    fn empty_squares_are_filled_with_room_to_spare() {
        for station in SQUARES.iter().map(|s| s.station).chain(DOORS.iter().map(|d| d.station)) {
            let drawn = |free: bool| {
                let b = batch();
                for e in entrances().filter(|e| e.station == station) {
                    square(&b, &Ground(free), e);
                    street_doors(&b, &Ground(free), e);
                }
                b.finish().draws
            };
            assert!(drawn(false).is_empty(), "{station} on a road");
            let draws = drawn(true);
            for band in [0., 25.] {
                let count: usize = draws
                    .iter()
                    .filter(|d| d.range.as_ref().unwrap().near == band)
                    .map(|d| {
                        let Shape::Standard(g) = &d.shape else { panic!("a mesh of its own") };
                        g.triangles() * d.instances.len()
                    })
                    .sum();
                assert!(count <= 39_000 && (count > 0) == WITH_STREETS, "{station} from {band} m: {count}");
            }
        }
    }
}

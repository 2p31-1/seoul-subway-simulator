//! Stations of lines 1 and 4 on the surface whose squares were still empty.
//! The number of every exit is read in a photograph, or the station has only
//! one, or the text at the row says how it was told. What stands there and on
//! which side was seen. The metres are estimates
//! from the photographs, measured against the door.
use super::forecourt::{Look, Square, Thing};
use super::sites_l1::{Door, SLATE};
use super::sites_metro::Extra;
use Thing::{Bowl, Kiosk, Metro, Phone, Rack};

/// Frames of the telephone boxes before Dongam.
const TEAL: u32 = 0x3f8f97;
/// The round white pot at Hwaseo.
const WHITE: u32 = 0xe6e4dd;
/// Frames of the telephone boxes before Anyang (#37773).
const TAUPE: u32 = 0x5d534b;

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
    // A round pot with a small tree between the wide mouth and the narrow one of
    // exit 6 (#46455).
    Square { station: "화서", exit: "5", spots: &[(Bowl(WHITE), -2.4, 0.6, Look::Out)] },
    // Two cycles against the flank of the stairs, on the side of the sign (#20831).
    Square { station: "금정", exit: "7", spots: &[(Metro(Extra::Cycles(2)), -2.9, -3., Look::Out)] },
    // Two boxes at the kerb, open toward the station, and cycles beside them
    // (#26995, #37773). The number is an estimate, as at the door of Anyang below.
    Square {
        station: "안양",
        exit: "1",
        spots: &[
            (Phone(TAUPE), 3.5, 18.5, Look::Door),
            (Phone(TAUPE), 4.5, 18.5, Look::Door),
            (Metro(Extra::Cycles(2)), 2.1, 18.1, Look::Door),
        ],
    },
    // The green roof across the end of the square, past the seats about the
    // trees that `sinchang_front` builds (#34318, the number in #31528).
    Square { station: "신창", exit: "1", spots: &[(Rack(3), -26., 6., Look::Right)] },
];

/// Doors that the front of the station draws, or that look another way than the
/// exit of the app.
pub(super) static DOORS: &[Door] = &[
    // Exit 2. Cycles under the eaves, past the round column on the right (#28447).
    Door { station: "불암산", at: [8911.32, -11529.73], yaw: -2.1975, spots: &[(Metro(Extra::Cycles(3)), 8.9, 2.4, Look::Out)] },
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
    // Exit 2. A few cycles right of the steps (#19267). The door looks north by
    // estimate: the platform roofs are on the left in the photograph.
    Door { station: "독산", at: [-7869.56, 11048.39], yaw: 0.325, spots: &[(Metro(Extra::Cycles(3)), 5.5, 4., Look::Left)] },
    // Exit 5, at the end of its roof away from the tracks. Cycles at the right
    // post, by the road (#42050). The booth out on the left would stand alone.
    Door { station: "석계", at: [7759.1, -5303.2], yaw: 1.902, spots: &[(Metro(Extra::Cycles(4)), 4.6, 0., Look::Out)] },
    // The way in from the square, exit 1 by estimate: the map has no other on
    // that side of the hall. Cycles at the dark wall on the right (#47142), past
    // the piers of the way in and behind the raking pylon.
    Door { station: "안양", at: [-4899.84, 18277.16], yaw: 2.149, spots: &[(Metro(Extra::Cycles(6)), 11.6, -0.9, Look::Out)] },
    // Exit 7. It looks away from exit 8 by estimate: the department store is on
    // the right in the photographs. A stall on the side of the shops, a closed
    // booth on the side of the road (#42506, #42507).
    Door {
        station: "수원",
        at: [2072.74, 33169.74],
        yaw: 0.55,
        spots: &[(Metro(Extra::Cart), -3.5, 1.5, Look::Right), (Kiosk(SLATE), 3.9, 0.6, Look::Out)],
    },
];

#[cfg(test)]
mod tests {
    use super::super::Batch;
    use super::super::forecourt::{ground_of, grounds, square, street_doors};
    use super::super::sites::WITH_STREETS;
    use super::super::sites_street;
    use super::*;
    use crate::js;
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

    #[test]
    fn rows_that_waited_for_their_exit_leave_its_way_free() {
        for (station, exit) in [("금정", "7"), ("안양", "1"), ("신창", "1")] {
            let e = entrances().find(|e| e.station == station && e.exit == exit).unwrap();
            let (s, c) = (js::sin(e.yaw), js::cos(e.yaw));
            // The posts of `sites_street` before Geumjeong stand in the way in the photograph too.
            let own = sites_street::SQUARES.iter().filter(|s| s.station == e.station && s.exit == e.exit);
            let posts: Vec<_> = own.flat_map(|s| s.spots).map(|spot| ground_of(e, spot)).collect();
            let rows: Vec<_> = grounds().into_iter().filter(|(name, points)| *name == station && !posts.contains(points)).collect();
            assert_eq!(!rows.is_empty(), WITH_STREETS, "{station}");
            for [x, z] in rows.into_iter().flat_map(|(_, points)| points) {
                let (x, z) = (x - e.x, z - e.z);
                let (aside, out) = (x * c - z * s, -(x * s + z * c) - e.length / 2.);
                assert!(js::abs(aside) > e.width / 2. + 0.2 || !(-e.length..10.).contains(&out), "{station} {aside} {out}");
            }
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

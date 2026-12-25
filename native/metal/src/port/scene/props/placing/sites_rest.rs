//! Stations on the surface away from lines 1 and 4 whose squares were still
//! empty: lines 2, 6 and 9, the Gimpo Goldline, the EverLine and the U Line.
//! The number of every exit is read in a photograph. What stands there and on
//! which side was seen. The metres are estimates from the photographs, measured
//! against the door.
use super::forecourt::{Look, Square, Thing};
use super::sites_l1::Door;
use super::sites_metro::Extra;
use Thing::{Metro, Shed};

/// Exits of the app that look the way their door does.
pub(super) static SQUARES: &[Square] = &[
    // Behind the mouth, between its glass and the shops (#19334).
    Square { station: "구의", exit: "1", spots: &[(Metro(Extra::Cycles(3)), -3.2, -4.5, Look::Left)] },
    // At the right post, before the railing (#23756, #31681).
    Square { station: "신대방", exit: "4", spots: &[(Metro(Extra::Cycles(2)), 3.1, 1.2, Look::Out)] },
    // A crowd of them along the green fence on the right, a few at the pillar
    // by the kerb (#28570).
    Square { station: "대림", exit: "10", spots: &[(Metro(Extra::Cycles(7)), 4.6, 5.5, Look::Left), (Metro(Extra::Cycles(2)), -3.2, 8.5, Look::Out)] },
    // One leans at the foot of the stairs on the left (#44699). Those at the
    // pillar on the right (#44701) have no room, the pavement is too narrow.
    Square { station: "의정부중앙", exit: "2", spots: &[(Metro(Extra::Cycles(1)), -3., -0.6, Look::Out)] },
];

/// Doors of the map, where the app has no exit of that number.
pub(super) static DOORS: &[Door] = &[
    // Exit 1. A long row under the fence on the right, from the door to the
    // street, and a single one across from it (#20095, #24295).
    Door {
        station: "개화",
        at: [-15881.41, -1399.53],
        yaw: -1.2368,
        spots: &[(Metro(Extra::Cycles(9)), 5.3, 5., Look::Left), (Metro(Extra::Cycles(1)), -4.2, 9., Look::Right)],
    },
    // Exit 1, at the north end of the house. Behind the pillar on the side of
    // the road (#45550, #45547).
    Door { station: "양촌", at: [-32127.2, -8405.8], yaw: 0.504, spots: &[(Metro(Extra::Cycles(5)), 3.9, 9.5, Look::Left)] },
    // Exit 1, in the west wall. The roof on the left runs out from the wall
    // (#45516, #45518, #27065).
    Door { station: "신내", at: [11046.96, -5177.25], yaw: 1.21, spots: &[(Shed(2), -6.5, 7.5, Look::Right)] },
    // Exit 1. At the wall left of the way in (#20283, #27098).
    Door { station: "용답", at: [6486.75, 388.95], yaw: -1.245, spots: &[(Metro(Extra::Cycles(1)), -4., 0.6, Look::Right)] },
    // Exit 1. On the right, before the pillar (#18467). They stand in a line, as
    // there is only a metre between the tactile strip and the kerb.
    Door {
        station: "성수",
        at: [6817.74, 2326.37],
        yaw: 1.2165,
        spots: &[
            (Metro(Extra::Cycles(1)), 3.1, 4.4, Look::Out),
            (Metro(Extra::Cycles(1)), 3.1, 6.4, Look::Out),
            (Metro(Extra::Cycles(1)), 3.1, 8.4, Look::Out),
        ],
    },
    // Exits 1 and 2 on the side of the town: at the right pillar of either
    // porch and at the left one of exit 2 (#28309, #28310).
    Door { station: "잠실나루", at: [11116.27, 4987.56], yaw: -1.193, spots: &[(Metro(Extra::Cycles(1)), 5.4, 1.2, Look::Out)] },
    Door {
        station: "잠실나루",
        at: [11146.69, 5051.48],
        yaw: -1.193,
        spots: &[(Metro(Extra::Cycles(2)), 5.6, 1.2, Look::Out), (Metro(Extra::Cycles(1)), -5.4, 1.2, Look::Out)],
    },
    // Exit 4, across the hall. The bin of grit before the left pane (#28315).
    Door { station: "잠실나루", at: [11095.95, 4997.41], yaw: 1.949, spots: &[(Metro(Extra::Grit), -3.7, 0.9, Look::Out)] },
    // Exit 1. The end of the roof is seen right of the stairs (#45144), and the
    // map has it there.
    Door { station: "강남대", at: [13073.86, 32797.97], yaw: 0.836, spots: &[(Shed(2), 5.8, 1.4, Look::Left)] },
    // Exit 1. Between the cycle track and the wall of the station, east of the
    // footbridge (#19054, #25458, #46448). The roof is brown and curved.
    Door { station: "어정", at: [14648.22, 32280.21], yaw: -1.277, spots: &[(Shed(2), -7.6, 13.6, Look::Right)] },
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

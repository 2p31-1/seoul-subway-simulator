//! Still more rows of the table in `sites_metro`, under the same rules: stations
//! of Lines 2 to 9 with two or three photographs, then those of the other lines
//! with the most. The number of each exit was read in the picture or in its
//! title, and the road, where the picture has it, lies on the same side of the
//! door in both. What stands there and on which side was seen. Metres and
//! numbers are estimates.
use super::forecourt::{
    Look, Square,
    Thing::{Banded, Metro, Phone, Rack, Shed},
};
use super::sites_metro::Extra::{Cart, Cycles, Hedge, Lamp, Stall, Tub, Twin};

const BLACK: u32 = 0x2b2d2f;
const STEEL: u32 = 0x9aa0a3;
const TEAL: u32 = 0x3f8f97;

pub(super) static METRO_C: &[Square] = &[
    // Beside the pillar on the right (#30335, #1123).
    Square { station: "양천구청", exit: "2", spots: &[(Metro(Cycles(1)), 2.3, -1.9, Look::Out)] },
    Square { station: "화곡", exit: "4", spots: &[(Metro(Cycles(1)), 2.3, -2.2, Look::Out)] },
    // A long row at the kerb on the right (#3691). The pavement is narrower here, so
    // three stand along it.
    Square {
        station: "문정",
        exit: "1",
        spots: &[
            (Metro(Cycles(1)), 1.95, 4.4, Look::Out),
            (Metro(Cycles(1)), 1.95, 6.5, Look::Out),
            (Metro(Cycles(1)), 1.95, 8.6, Look::Out),
        ],
    },
    // At the kerb on the left (#28433).
    Square { station: "문정", exit: "2", spots: &[(Metro(Cycles(1)), -4.6, 2.2, Look::Out), (Metro(Cycles(1)), -4.6, 4.3, Look::Out)] },
    // Against the rail of the road on the right (#30246).
    Square { station: "양천향교", exit: "3", spots: &[(Metro(Cycles(1)), 3.55, 1.6, Look::Out)] },
    // A row from the pillar along the glass, and one behind the other pillar (#19128).
    Square {
        station: "발산", exit: "3", spots: &[(Metro(Cycles(7)), -2.78, -1.6, Look::Left), (Metro(Cycles(1)), 2.5, -1.8, Look::Out)]
    },
    // Across the pavement on the right, half under the snow (#3685).
    Square { station: "동대입구", exit: "6", spots: &[(Metro(Cycles(2)), 5.6, -2.4, Look::Right)] },
    // Across the pavement on the left (#18716).
    Square { station: "가양", exit: "1", spots: &[(Metro(Hedge(4)), -5., -2., Look::Right)] },
    // A tub and a row behind it along the glass (#30354).
    Square { station: "용두", exit: "3", spots: &[(Metro(Tub), -2.6, -1.7, Look::Left), (Metro(Cycles(7)), -2.78, -5.2, Look::Left)] },
    // Behind the pillar on the left (#1184, #20802, #29989).
    Square { station: "연신내", exit: "4", spots: &[(Metro(Cycles(1)), -2.3, -1.4, Look::Out)] },
    Square { station: "반포", exit: "6", spots: &[(Metro(Cycles(1)), -2.3, -1.8, Look::Out)] },
    Square { station: "중계", exit: "1", spots: &[(Metro(Cycles(1)), -2.3, -1.8, Look::Out)] },
    // A few beside the pillar on the right (#3703). Their green roof has no room
    // before the road.
    Square {
        station: "미아사거리",
        exit: "1",
        spots: &[(Metro(Cycles(1)), 2.6, -1.8, Look::Out), (Metro(Cycles(1)), 2.6, -3.9, Look::Out)],
    },
    // Its head hangs over the railing on the left (#1127).
    Square { station: "개롱", exit: "4", spots: &[(Metro(Lamp(STEEL)), -1.95, -3.2, Look::Right)] },
    // Behind the far end of the stairs (#1162).
    Square { station: "창신", exit: "4", spots: &[(Metro(Twin(BLACK)), 0.3, -8.4, Look::Out)] },
    // At the foot of the high wall on the right (#28541).
    Square { station: "버티고개", exit: "3", spots: &[(Metro(Hedge(5)), 6.2, -1.5, Look::Left)] },
    // Two at the corner of the steps, and a hedge from behind the pillar to the back
    // (#19129).
    Square {
        station: "내방",
        exit: "5",
        spots: &[
            (Metro(Cycles(1)), 2.6, 3.1, Look::Out),
            (Metro(Cycles(1)), 3.6, 3.2, Look::Out),
            (Metro(Hedge(4)), 2.3, -3.9, Look::Right),
        ],
    },
    // At the kerb on the left (#29716, #30060).
    Square { station: "내방", exit: "4", spots: &[(Metro(Cycles(1)), -4.2, 4.5, Look::Out)] },
    Square { station: "쌍문", exit: "2", spots: &[(Metro(Cycles(1)), -1.7, 4.4, Look::Out), (Metro(Cycles(1)), -1.7, 6.5, Look::Out)] },
    // Left of the way to the door (#4710).
    Square { station: "길음", exit: "3", spots: &[(Metro(Hedge(3)), -4., 3.4, Look::Right)] },
    // A row beyond the wall on the right (#20764).
    Square { station: "중곡", exit: "3", spots: &[(Metro(Cycles(6)), 3.9, -2.6, Look::Right)] },
    // A blue parasol further back on the left (#28408).
    Square { station: "숭실대입구", exit: "3", spots: &[(Metro(Stall), -4.4, -7., Look::Out)] },
    // A clipped hedge from the pillar to the left (#30468, #28460).
    Square { station: "개포동", exit: "2", spots: &[(Metro(Hedge(1)), -3.2, 0.4, Look::Out)] },
    Square { station: "개포동", exit: "4", spots: &[(Metro(Hedge(3)), -5.1, -0.4, Look::Out)] },
    // Along the kerb on the left (#30464).
    Square { station: "대모산입구", exit: "2", spots: &[(Metro(Hedge(5)), -7.85, 1., Look::Right)] },
    // Left of the way to the door (#3741).
    Square { station: "구룡", exit: "4", spots: &[(Metro(Hedge(4)), -3.9, 2.6, Look::Right)] },
    // Against the rail on the left (#20851).
    Square { station: "구룡", exit: "5", spots: &[(Metro(Cycles(2)), -4.55, 3.4, Look::Out)] },
    // Two bays under a dark roof in line with the door (#27270).
    Square { station: "선부", exit: "3", spots: &[(Shed(2), -6.9, -1.6, Look::Out)] },
    // Behind the pillar on the right (#4445).
    Square { station: "신천", exit: "1", spots: &[(Metro(Cycles(1)), 2.35, -1.9, Look::Out)] },
    // A bay with a dark board behind it, against the wall on the left (#27288).
    Square { station: "신천", exit: "3", spots: &[(Banded(1), -4.8, -2., Look::Out)] },
    // Beside the pillar on the right (#24709).
    Square { station: "가재울", exit: "2", spots: &[(Metro(Cycles(1)), 2.75, -1.6, Look::Out)] },
    // A long green roof beside the wall on the right (#24858).
    Square { station: "센트럴파크", exit: "4", spots: &[(Rack(2), 3.7, -4.9, Look::Right)] },
    // A row from the door to the sign on the right (#2031, #23379). Hired ones and
    // scooters among them are left out.
    Square { station: "아라", exit: "1", spots: &[(Metro(Cycles(5)), 4.7, 3.9, Look::Right)] },
    // One at the wall on the left and two at the sign on the right (#29226).
    Square {
        station: "아라", exit: "5", spots: &[(Metro(Cycles(1)), -2.35, -1.6, Look::Out), (Metro(Cycles(2)), 4.4, 1.8, Look::Right)]
    },
    // A telephone box on the left (#28509). It is at the pillar there, but here
    // the ramp around the exit is too steep for it.
    Square { station: "종각", exit: "5", spots: &[(Phone(TEAL), -4.6, -1., Look::Out)] },
    // Along the road on the left (#28507).
    Square { station: "종각", exit: "6", spots: &[(Metro(Hedge(4)), -6., -3., Look::Right)] },
    // A stall under its cover, left of the steps (#3708).
    Square { station: "동대문", exit: "6", spots: &[(Metro(Cart), -3., 2., Look::Out)] },
    // A few behind the pillar on the left, and one at the fence on the right (#3698).
    Square {
        station: "서울숲",
        exit: "2",
        spots: &[(Metro(Cycles(3)), -2.78, -1.9, Look::Left), (Metro(Cycles(1)), 3.6, -2.6, Look::Out)],
    },
    // A lamp behind the wall on the right (#27267).
    Square { station: "시흥시청", exit: "1", spots: &[(Metro(Lamp(STEEL)), 2.7, -2.6, Look::Left)] },
    // Along the wall on the right (#29460), here one behind the other, as the
    // pavement beside it lies higher and has its strip.
    Square {
        station: "시흥시청",
        exit: "2",
        spots: &[
            (Metro(Cycles(1)), 2.6, -1.85, Look::Out),
            (Metro(Cycles(1)), 2.6, -3.95, Look::Out),
            (Metro(Cycles(1)), 2.6, -6.05, Look::Out),
        ],
    },
    // At the corner on the right, towards the road (#29428).
    Square { station: "미금", exit: "1", spots: &[(Metro(Cycles(1)), 2.6, 1.6, Look::Out), (Metro(Cycles(1)), 2.6, 3.7, Look::Out)] },
    // Behind the sign on the right, and a lamp at the wall (#4447).
    Square {
        station: "시흥대야",
        exit: "1",
        spots: &[(Metro(Cycles(1)), 3.3, 0.6, Look::Out), (Metro(Twin(STEEL)), 2.1, -1.6, Look::Out)],
    },
    // Two behind the pillar on the left, one far back along the wall on the right
    // and a row across the path from it (#24490, #29147).
    Square {
        station: "송도달빛축제공원",
        exit: "2",
        spots: &[
            (Metro(Cycles(1)), -2.35, -1.9, Look::Out),
            (Metro(Cycles(1)), -3.3, -1.8, Look::Out),
            (Metro(Cycles(1)), 2.3, -5., Look::Out),
            (Metro(Cycles(5)), 6.6, -6., Look::Left),
        ],
    },
    // One beside each pillar (#24492), without the scooters.
    Square {
        station: "송도달빛축제공원",
        exit: "3",
        spots: &[(Metro(Cycles(1)), -2.35, -1.9, Look::Out), (Metro(Cycles(1)), 2.35, -1.9, Look::Out)],
    },
    // From the wall on the right (#24491).
    Square { station: "송도달빛축제공원", exit: "4", spots: &[(Metro(Hedge(4)), 5.4, -1.6, Look::Out)] },
    // Against the rail of the road on the left (#27248).
    Square { station: "아시아드경기장", exit: "2", spots: &[(Metro(Cycles(1)), -4.6, 3.1, Look::Out)] },
    // From the steps towards the road (#30711, #27246).
    Square { station: "독정", exit: "1", spots: &[(Metro(Hedge(5)), 6.95, -0.4, Look::Out)] },
    Square { station: "독정", exit: "2", spots: &[(Metro(Hedge(4)), -5.5, 0.6, Look::Out)] },
    // A low strip along the wall on the left (#29967), behind the pillar (#24799).
    Square { station: "보라매공원", exit: "2", spots: &[(Metro(Hedge(4)), -2.2, -3.9, Look::Left)] },
];

#[cfg(test)]
mod tests {
    use super::super::sites::WITH_STREETS;
    use super::super::sites_metro::METRO;
    use super::super::sites_metro_b::METRO_B;
    use super::super::sites_outer::MOUTHS;
    use super::super::{sites_left, sites_rest, sites_suin};
    use super::*;
    use crate::js;
    use crate::scene::land::{Land, Surface};
    use crate::scene::storefronts::testing::batch;
    use crate::scene::subway_entrances::entrances;

    /// Level ground, free but for the tactile strip if there is one.
    struct Street(bool);
    impl Surface for Street {
        fn ground(&self, _: f64, _: f64) -> f64 {
            5.
        }
    }
    impl Land for Street {
        fn water(&self, _: f64, _: f64) -> bool {
            false
        }
        fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
            false
        }
        fn rail_pier_clear(&self, _: f64, _: f64, _: f64, _: bool) -> bool {
            true
        }
        fn tactile(&self, _: f64, _: f64, _: f64) -> bool {
            self.0
        }
    }

    /// Every exit is a way down that no other row has, gets its things on free
    /// ground and none of them on a tactile strip.
    #[test]
    fn exits_with_few_pictures_get_their_things_off_the_strip() {
        for s in METRO_C {
            let e = entrances().find(|e| e.station == s.station && e.exit == s.exit).unwrap();
            assert!(!e.above, "{} {}", s.station, s.exit);
            let rows = METRO.iter().chain(METRO_B).chain(METRO_C).filter(|q| q.station == s.station && q.exit == s.exit);
            assert_eq!(rows.count(), 1, "{} {}", s.station, s.exit);
            for strip in [false, true] {
                let b = batch();
                super::super::forecourt::square(&b, &Street(strip), e);
                assert_eq!(b.finish().draws.is_empty(), strip, "{} {}", s.station, s.exit);
            }
        }
    }

    /// In photographs the sign pillars of these exits stand on the right of the
    /// door (#24492, #19301, #46126, #29460). Neither side is taken there.
    #[test]
    fn a_pillar_has_room_on_both_sides_of_the_door() {
        for (station, exit) in [("송도달빛축제공원", "3"), ("독정", "1"), ("시흥시청", "2")] {
            let e = entrances().find(|e| e.station == station && e.exit == exit).unwrap();
            let (s, c) = js::sin_cos(e.yaw);
            // The two places beside the door that `pole_place` has.
            for side in [-1., 1.] {
                let [u, v] = [side * (e.width / 2. + 0.55_f64), 0.45_f64 - e.length / 2.];
                let [x, z] = [e.x + c * u + s * v, e.z - s * u + c * v];
                assert!(!super::super::forecourt::taken(x, z, 0.3_f64), "{station} {exit} {side}");
            }
        }
    }

    /// The hedges at these exits begin behind the sign pillar (#19129, #24799).
    #[test]
    fn hedges_leave_the_pillar_its_place() {
        for (station, exit, right) in [("내방", "5", 1.), ("보라매공원", "2", -1.)] {
            let e = entrances().find(|e| e.station == station && e.exit == exit).unwrap();
            let (s, c) = js::sin_cos(e.yaw);
            // Beside the door, `back` metres behind its front. Someone who walks
            // in has the local -u on the right.
            let taken = |back: f64, radius: f64| {
                let [u, v] = [-right * (e.width / 2. + 0.55_f64), back - e.length / 2.];
                super::super::forecourt::taken(e.x + c * u + s * v, e.z - s * u + c * v, radius)
            };
            // The pillar stands where `pole_place` has it.
            assert!(!taken(0.45_f64, 0.3_f64), "{station} {exit}");
            assert_eq!(taken(3.9_f64, 0.), WITH_STREETS, "{station} {exit}");
        }
    }

    /// All the rows of an exit are drawn, so the tables that list what stands
    /// around whole exits do not share one. `sites_street` adds single things.
    #[test]
    fn no_other_table_has_the_same_exits() {
        let others = || MOUTHS.iter().chain(sites_suin::SQUARES).chain(sites_left::SQUARES).chain(sites_rest::SQUARES);
        assert!(others().count() > 10_usize);
        let twice: Vec<String> = METRO_C
            .iter()
            .filter(|s| others().any(|q| q.station == s.station && q.exit == s.exit))
            .map(|s| format!("{} {}", s.station, s.exit))
            .collect();
        assert!(twice.is_empty(), "{twice:?}");
    }
}

//! More rows of the table in `sites_metro`, under the same rules: stations of
//! Lines 5 to 9 with fewer photographs. The number of each exit was read in the
//! picture, and the road lies on the same side of the door in both. What stands
//! there and on which side was seen. Metres and numbers are estimates.
use super::forecourt::{Look, Square, Thing::Metro};
use super::sites_metro::Extra::{Bed, Bollard, Cycles, Hedge};

pub(super) static METRO_B: &[Square] = &[
    // One at the corner of the wall and more under the trees on the right (#6167).
    Square {
        station: "마곡나루", exit: "5", spots: &[(Metro(Cycles(1)), 2.68, -0.3, Look::Out), (Metro(Cycles(3)), 7.6, 1.2, Look::Out)]
    },
    // Against the rail of the road (#30240, #433), turned along it.
    Square { station: "증미", exit: "3", spots: &[(Metro(Cycles(1)), 2., 4.6, Look::Out)] },
    Square { station: "증미", exit: "4", spots: &[(Metro(Cycles(1)), -2.75, 4.4, Look::Out), (Metro(Cycles(1)), -2.75, 7.6, Look::Out)] },
    // Behind the low end of the house (#439).
    Square { station: "광흥창", exit: "4", spots: &[(Metro(Cycles(3)), -0.1, -9., Look::Left)] },
    // Against the wall on the left (#28407).
    Square { station: "남성", exit: "1", spots: &[(Metro(Cycles(3)), -2.78, -1.9, Look::Left)] },
    // At the kerb on the left (#1138), beside the lamp on the right (#1141).
    Square { station: "남성", exit: "2", spots: &[(Metro(Cycles(1)), -1.85, 4.5, Look::Out), (Metro(Cycles(1)), -1.85, 6.6, Look::Out)] },
    Square { station: "남성", exit: "3", spots: &[(Metro(Cycles(1)), 2.7, 3.1, Look::Out)] },
    // Against the wall on the left (#28413), without the cycles for hire.
    Square { station: "천왕", exit: "1", spots: &[(Metro(Cycles(2)), -2.78, -1.6, Look::Left)] },
    // Between the way in and the road (#3687), open before the door, est.
    Square { station: "천왕", exit: "3", spots: &[(Metro(Hedge(1)), 3., -0.95, Look::Right), (Metro(Hedge(2)), 3., 3.6, Look::Right)] },
    // One against the wall and a hedge beyond the path on the left (#28415).
    Square { station: "천왕", exit: "4", spots: &[(Metro(Cycles(1)), -2.3, -2.6, Look::Out), (Metro(Hedge(6)), -7., -0.5, Look::Right)] },
    // Behind the corner on the left (#4268).
    Square { station: "부평구청", exit: "6", spots: &[(Metro(Cycles(4)), -2.78, -2.2, Look::Left)] },
    // A long row from the wall to the left (#3700, #4719).
    Square { station: "용마산", exit: "1", spots: &[(Metro(Cycles(9)), -6.1, -1.2, Look::Out)] },
    // At the kerb on the right (#28478). The tree in it is left out.
    Square { station: "용마산", exit: "3", spots: &[(Metro(Bed(2)), 3.55, -1.5, Look::Right)] },
    // Along the wall on the right, a hedge behind them (#432, #2191).
    Square {
        station: "신반포", exit: "4", spots: &[(Metro(Cycles(5)), 3.2, -2.9, Look::Right), (Metro(Hedge(4)), 5., -3.2, Look::Right)]
    },
    // Before the door on the left (#20783).
    Square { station: "응암", exit: "4", spots: &[(Metro(Bollard), -1.1, 3.6, Look::Out), (Metro(Bollard), -1.3, 5.6, Look::Out)] },
    // Along the rail of the road (#4634).
    Square {
        station: "중앙보훈병원",
        exit: "1",
        spots: &[
            (Metro(Cycles(1)), 5.55, -0.8, Look::Out),
            (Metro(Cycles(1)), 5.55, 1.4, Look::Out),
            (Metro(Cycles(1)), 5.55, 3.6, Look::Out),
            (Metro(Cycles(1)), 5.55, 6.4, Look::Out),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::super::sites_metro::METRO;
    use super::*;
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
    fn more_exits_get_their_things_off_the_strip() {
        for s in METRO_B {
            let e = entrances().find(|e| e.station == s.station && e.exit == s.exit).unwrap();
            assert!(!e.above, "{} {}", s.station, s.exit);
            let rows = METRO.iter().chain(METRO_B).filter(|q| q.station == s.station && q.exit == s.exit);
            assert_eq!(rows.count(), 1, "{} {}", s.station, s.exit);
            for strip in [false, true] {
                let b = batch();
                super::super::forecourt::square(&b, &Street(strip), e);
                assert_eq!(b.finish().draws.is_empty(), strip, "{} {}", s.station, s.exit);
            }
        }
    }
}

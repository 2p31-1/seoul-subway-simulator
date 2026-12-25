//! The last rows of the table in `sites_metro`, under the same rules: stations
//! outside Lines 2 to 9 with one or two photographs. The number of each exit was
//! read in the picture or its title, and the road, where both have it, lies on
//! the same side of the door in both. What stands there and on which side was
//! seen. Metres and numbers are estimates. Hired cycles, scooters and motorcycles
//! are left out.
use super::forecourt::{
    Look, Square,
    Thing::{Metro, Rack},
};
use super::sites_metro::Extra::{Cone, Cycles, Hedge};

pub(super) static METRO_E: &[Square] = &[
    // A green roof before the noise wall, right of the way to the door (#4792).
    Square { station: "인천가좌", exit: "1", spots: &[(Rack(2), 3.9, 7.6, Look::Left)] },
    // At the sign on the left (#4488, #29578).
    Square { station: "갈산", exit: "2", spots: &[(Metro(Cycles(1)), -4.6, 4.4, Look::Out)] },
    Square { station: "작전", exit: "2", spots: &[(Metro(Cycles(1)), -4.4, 4.2, Look::Out)] },
    // Beside the pillar on the right (#29144).
    Square { station: "국제업무지구", exit: "2", spots: &[(Metro(Cycles(1)), 2.6, -1.4, Look::Out)] },
    // Two behind the motorcycles along the rail on the right (#29950).
    Square { station: "관악산", exit: "1", spots: &[(Metro(Cycles(1)), 6.2, -0.6, Look::Out), (Metro(Cycles(1)), 6.2, -2.8, Look::Out)] },
    // A row before the wall on the left (#29886).
    Square { station: "매탄권선", exit: "4", spots: &[(Metro(Cycles(5)), -4.9, 2.2, Look::Right)] },
    // Against the rail of the road on the right (#4790, #30568).
    Square { station: "모래내시장", exit: "1", spots: &[(Metro(Cycles(1)), 4.6, 1.8, Look::Out)] },
    Square { station: "운양", exit: "1", spots: &[(Metro(Cycles(1)), 6.4, 1.4, Look::Out)] },
    // A row along the ramp on the left (#29953).
    Square { station: "서울대벤처타운", exit: "2", spots: &[(Metro(Cycles(6)), -4.6, -1.6, Look::Left)] },
    // Shrubs along the pavement on the left (#30681).
    Square { station: "석천사거리", exit: "1", spots: &[(Metro(Hedge(4)), -3.6, 1.8, Look::Right)] },
    // A long row at the kerb, across the pavement on the left (#29112).
    Square { station: "선학", exit: "2", spots: &[(Metro(Cycles(8)), -9.5, 0.5, Look::Right)] },
    // A green roof along the wall on the right (#29115).
    Square { station: "신연수", exit: "1", spots: &[(Rack(2), 3.6, -5.2, Look::Right)] },
    // From the pillar to the left, and to the right (#29101, #4301).
    Square { station: "예술회관", exit: "8", spots: &[(Metro(Hedge(2)), -3.9, -1.3, Look::Out)] },
    Square { station: "테크노파크", exit: "1", spots: &[(Metro(Hedge(3)), 4.6, -1.2, Look::Out)] },
    // Two conifers left of the door (#30634). One of them had withered.
    Square { station: "화계", exit: "2", spots: &[(Metro(Cone), -3.4, -1.2, Look::Out), (Metro(Cone), -4.6, -1.2, Look::Out)] },
];

#[cfg(test)]
mod tests {
    use super::super::sites_metro::METRO;
    use super::super::sites_metro_b::METRO_B;
    use super::super::sites_metro_c::METRO_C;
    use super::super::sites_outer::MOUTHS;
    use super::super::{sites_left, sites_rest, sites_suin};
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

    /// Every exit is a way down that no other table has, for only the first row of
    /// an exit is drawn. It gets its things on free ground and none on a strip.
    #[test]
    fn the_last_exits_have_rows_of_their_own_and_things_off_the_strip() {
        for s in METRO_E {
            let e = entrances().find(|e| e.station == s.station && e.exit == s.exit).unwrap();
            assert!(!e.above, "{} {}", s.station, s.exit);
            let metro = METRO.iter().chain(METRO_B).chain(METRO_C).chain(METRO_E);
            let rows = metro.chain(MOUTHS).chain(sites_suin::SQUARES).chain(sites_left::SQUARES).chain(sites_rest::SQUARES);
            assert_eq!(rows.filter(|q| q.station == s.station && q.exit == s.exit).count(), 1, "{} {}", s.station, s.exit);
            for strip in [false, true] {
                let b = batch();
                super::super::forecourt::square(&b, &Street(strip), e);
                assert_eq!(b.finish().draws.is_empty(), strip, "{} {}", s.station, s.exit);
            }
        }
    }
}

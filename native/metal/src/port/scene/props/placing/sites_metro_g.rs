//! The last exits of underground stations with a picture that shows something
//! before them and nothing in the other tables. The number of each was read in
//! the picture, and the road lies on the same side of the door in both. The rules
//! are those of `sites_metro`: what stands there and on which side was seen.
//! Metres and numbers are estimates. Hired cycles, scooters and motorcycles are
//! left out.
//!
//! `DOORS` has stations on the surface whose exits in the app are estimates. Which
//! door a picture shows follows there from the map: from the side the road, the
//! tracks and the houses lie on, and from the light. Where the exit of the app
//! looks another way than that door, nothing is placed.
use super::forecourt::{
    Look, Square,
    Thing::{Bowl, Metro, Rack, Stone},
};
use super::sites_l1::Door;
use super::sites_metro::Extra::{Cycles, Hedge};

pub(super) static METRO_G: &[Square] = &[
    // A row at the kerb on the left (#18479), more of them there and side by side.
    // The map in a slim pillar is left out.
    Square {
        station: "강동구청",
        exit: "2",
        spots: &[(Metro(Cycles(1)), -2., 4.4, Look::Out), (Metro(Cycles(1)), -2., 6.5, Look::Out), (Metro(Cycles(1)), -2., 8.6, Look::Out)],
    },
    // By the sign on the left (#20788).
    Square { station: "강동구청", exit: "3", spots: &[(Metro(Cycles(5)), -2.9, 3., Look::Right)] },
    // At the road on the left, across the strip, and against the wall on the right
    // (#28414).
    Square {
        station: "남구로", exit: "2", spots: &[(Metro(Cycles(5)), -5.1, 3.6, Look::Right), (Metro(Cycles(2)), 2.6, -0.4, Look::Out)]
    },
    // Under the sign on the left (#29905).
    Square { station: "이촌", exit: "2", spots: &[(Metro(Cycles(3)), -3., 3.4, Look::Right)] },
    // Behind the sign on the left (#28294).
    Square { station: "성신여대입구", exit: "2", spots: &[(Metro(Cycles(2)), -3.8, 1.6, Look::Out)] },
    // Two on the left before the steps (#20250), here along the road.
    Square { station: "명일", exit: "4", spots: &[(Metro(Cycles(1)), -2., 4.4, Look::Out), (Metro(Cycles(1)), -2., 6.5, Look::Out)] },
    // Against the rail of the road on the left (#18566).
    Square { station: "미사", exit: "2", spots: &[(Metro(Cycles(1)), -3.2, 1.8, Look::Out)] },
    // Behind the sign on the right (#18564).
    Square { station: "인덕원", exit: "8", spots: &[(Metro(Cycles(2)), 3., -1.7, Look::Right)] },
    // Beside the steps on the right, before the sign pillar (#29814).
    Square { station: "영등포시장", exit: "4", spots: &[(Metro(Cycles(1)), 2.45, 1.1, Look::Out)] },
    // Between the wall and the road on the right (#18573).
    Square { station: "작전", exit: "1", spots: &[(Metro(Cycles(3)), 2.8, -2., Look::Right)] },
    // Between the sign and the wall on the left (#19018).
    Square { station: "남동구청", exit: "2", spots: &[(Metro(Cycles(1)), -3.4, -0.4, Look::Out)] },
    // Round the foot of the sign on the left (#19341).
    Square { station: "시흥능곡", exit: "1", spots: &[(Metro(Cycles(2)), -3.6, 1.6, Look::Out)] },
    // Along the green fence on the left, and a hedge at the kerb on the right (#18993).
    Square { station: "마곡", exit: "1", spots: &[(Metro(Cycles(4)), -4.6, -0.2, Look::Out), (Metro(Hedge(3)), 6.4, 0., Look::Left)] },
    // A low hedge along the pavement on the right (#19005).
    Square { station: "신중동", exit: "1", spots: &[(Metro(Hedge(5)), 6.5, 1., Look::Left)] },
    // Low shrubs along the wall on the right (#19007).
    Square { station: "굴포천", exit: "1", spots: &[(Metro(Hedge(4)), 3., -3.6, Look::Right)] },
    // Shrubs left of the pillar (#19337).
    Square { station: "장지", exit: "3", spots: &[(Metro(Hedge(2)), -3.4, -1.6, Look::Right)] },
    // Shrubs right of the steps (#27259).
    Square { station: "인천시청", exit: "7", spots: &[(Metro(Hedge(2)), 3.6, -1.6, Look::Left)] },
    // Shrubs left of the steps (#27260).
    Square { station: "인천시청", exit: "8", spots: &[(Metro(Hedge(2)), -4.2, -1.6, Look::Right)] },
    // One shrub past the sign on the right (#30450).
    Square { station: "오리", exit: "6", spots: &[(Metro(Hedge(1)), 4.6, 1.2, Look::Left)] },
    // A crowd along the glass on the right, off the road (#23343, #46412).
    Square { station: "인천대입구", exit: "1", spots: &[(Metro(Cycles(8)), 3., -3.4, Look::Right)] },
];

const BROWN: u32 = 0x4a3b33;
/// Doors of the map.
pub(super) static DOORS: &[Door] = &[
    // Exit 1. Two bowls side by side on the right (#34329), before the house.
    Door {
        station: "진위",
        at: [7491.72, 50621.31],
        yaw: -1.6634,
        spots: &[(Bowl(BROWN), 5.6, -2.4, Look::Out), (Bowl(BROWN), 5.7, -0.9, Look::Out)],
    },
    // Exit 1. Cycles along the noise wall on the right, then a roof (#34228, #35861).
    Door {
        station: "역곡",
        at: [-14676.2, 8988.04],
        yaw: -2.75,
        spots: &[(Metro(Cycles(4)), 21.5, -6.5, Look::Out), (Rack(2), 27.2, -6.5, Look::Out)],
    },
    // Exit 1. Cycles before the shrubs on the right and four stones along the kerb
    // (#25182).
    Door {
        station: "정왕",
        at: [-20796.8, 23784.05],
        yaw: 2.7934,
        spots: &[
            (Metro(Cycles(6)), 8.9, 0., Look::Out),
            (Stone, -3.9, 14.2, Look::Out),
            (Stone, -0.4, 14.2, Look::Out),
            (Stone, 3.3, 14.2, Look::Out),
            (Stone, 7., 14.2, Look::Out),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::super::forecourt::{Thing, feet, square};
    use super::super::sites::WITH_STREETS;
    use super::super::sites_metro::METRO;
    use super::super::sites_metro_b::METRO_B;
    use super::super::sites_metro_c::METRO_C;
    use super::super::sites_metro_d::METRO_D;
    use super::super::sites_metro_e::METRO_E;
    use super::super::sites_metro_f::METRO_F;
    use super::super::sites_outer::MOUTHS;
    use super::super::{sites_left, sites_rest, sites_street, sites_suin, sites_viaduct_b};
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

    /// No other table has one of these exits. Each is a way down that gets its
    /// things on free ground and none on a strip.
    #[test]
    fn the_last_exits_had_nothing_before_and_keep_the_strip_free() {
        assert!(!METRO_G.is_empty());
        for s in METRO_G {
            let e = entrances().find(|e| e.station == s.station && e.exit == s.exit).unwrap();
            assert!(!e.above, "{} {}", s.station, s.exit);
            let metro = METRO.iter().chain(METRO_B).chain(METRO_C).chain(METRO_D).chain(METRO_E).chain(METRO_F).chain(METRO_G);
            let rows = metro.chain(MOUTHS).chain(sites_suin::SQUARES).chain(sites_left::SQUARES).chain(sites_rest::SQUARES);
            let rows = rows.chain(sites_street::SQUARES).chain(sites_viaduct_b::SQUARES);
            assert_eq!(rows.filter(|q| q.station == s.station && q.exit == s.exit).count(), 1, "{} {}", s.station, s.exit);
            for strip in [false, true] {
                let b = batch();
                square(&b, &Street(strip), e);
                assert_eq!(b.finish().draws.is_empty(), strip || !WITH_STREETS, "{} {}", s.station, s.exit);
            }
        }
    }

    /// All that stands before the doors has room beside the exits of the app, and
    /// nothing is left on a strip. The exit of the app is near and looks the same way.
    #[test]
    fn things_before_the_doors_of_the_surface_all_have_room() {
        assert!(!DOORS.is_empty());
        for d in DOORS {
            let parts = |thing: Thing| match thing {
                Rack(n) | Metro(Cycles(n) | Hedge(n)) => n as usize,
                _ => 1,
            };
            let b = batch();
            let all: usize = d.spots.iter().map(|spot| parts(spot.0)).sum();
            assert_eq!(feet(&b, &Street(false), d).len(), all, "{}", d.station);
            assert!(feet(&b, &Street(true), d).is_empty(), "{}", d.station);
            let off = |e: &crate::scene::subway_entrances::Entry| (e.x - d.at[0]).hypot(e.z - d.at[1]);
            let e = entrances().filter(|e| e.station == d.station).min_by(|a, b| off(a).total_cmp(&off(b))).unwrap();
            assert!(off(e) < 20. && (e.yaw - d.yaw).cos() > 0.98, "{}", d.station);
        }
    }
}

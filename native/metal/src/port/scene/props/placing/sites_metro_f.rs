//! Exits of busy underground stations that no other table has. The number of
//! each was read in the picture or its title, and the road, where both have one,
//! lies on the same side of the door in both. The rules are those of
//! `sites_metro`: what stands there and on which side was seen. Metres and
//! numbers are estimates. Hired cycles, scooters and motorcycles are left out.
use super::super::street_more_kr::More::Letters;
use super::forecourt::{
    Look, Square,
    Thing::{Bowl, Kiosk, Metro, Other, Trough},
};
use super::sites_l1::{ASH, SLATE};
use super::sites_metro::Extra::{Bed, Bollard, Cycles, Grit, Hedge};

/// The stone of the bowl at Yeokchon.
const STONE: u32 = 0x9b9a97;

/// The busiest stations first, est.
pub(super) static METRO_F: &[Square] = &[
    // Two against the end of the wall on the right, the yellow bin behind them
    // and one more beyond (#28650).
    Square {
        station: "잠실",
        exit: "2",
        spots: &[(Metro(Cycles(2)), 4., 0., Look::Right), (Metro(Grit), 3.4, -2.7, Look::Out), (Metro(Cycles(1)), 4.95, -1.5, Look::Right)],
    },
    // On the right, before the sign pillar (#28658, #46897).
    Square { station: "잠실", exit: "10", spots: &[(Metro(Cycles(4)), 3., 1.4, Look::Right)] },
    // Along the wall on the right (#28626).
    Square { station: "사당", exit: "2", spots: &[(Metro(Grit), 2.45, -1.6, Look::Right)] },
    // At the kerb on the left (#20859).
    Square { station: "사당", exit: "3", spots: &[(Metro(Grit), -3.9, 1.6, Look::Right)] },
    // Along the wall on the right, by night (#18555).
    Square { station: "서울대입구", exit: "5", spots: &[(Metro(Cycles(1)), 2.6, -1.5, Look::Out)] },
    // On the left (#23778). It begins before the door there. Here the kerb leaves
    // room only beside the house.
    Square { station: "서울대입구", exit: "6", spots: &[(Metro(Hedge(2)), -3., -4.8, Look::Right)] },
    // Closed, behind the pillar on the left (#28345).
    Square { station: "신촌", exit: "2", spots: &[(Kiosk(ASH), -3.4, -2.5, Look::Out)] },
    // Closed, right behind the pillar on the right (#28346).
    Square { station: "신촌", exit: "3", spots: &[(Kiosk(ASH), 3.4, -1.9, Look::Out)] },
    // At the kerb on the left, before the door (#24655).
    Square { station: "교대", exit: "2", spots: &[(Other(Letters), -2.1, 3.4, Look::Right)] },
    // A wooden box with shrubs on the right (#28353).
    Square { station: "수유", exit: "8", spots: &[(Trough, 2.9, -0.2, Look::Out)] },
    // Along the wall on the left and round the sign on the right (#3737), here
    // before the sign.
    Square {
        station: "천호", exit: "7", spots: &[(Metro(Cycles(3)), -2.85, -2.8, Look::Left), (Metro(Cycles(5)), 2.7, 5.4, Look::Right)]
    },
    // On the right, side on (#28362).
    Square { station: "화곡", exit: "3", spots: &[(Metro(Cycles(1)), 4.1, -0.8, Look::Right)] },
    // Against the rail of the road (#28287).
    Square {
        station: "성신여대입구",
        exit: "1",
        spots: &[
            (Metro(Cycles(1)), 5.9, 0.7, Look::Out),
            (Metro(Cycles(1)), 5.9, 2.8, Look::Out),
            (Metro(Cycles(1)), 5.9, 4.9, Look::Out),
            (Metro(Cycles(1)), 5.9, 7., Look::Out),
        ],
    },
    // At the rail of the road on the left (#28394), further out and turned along
    // it since the pavement is narrower here.
    Square { station: "총신대입구", exit: "2", spots: &[(Metro(Cycles(1)), -1.7, 4.4, Look::Out)] },
    // A box with shrubs and a cycle on its left (#20701).
    Square { station: "영등포구청", exit: "1", spots: &[(Trough, 3.9, 2.4, Look::Right), (Metro(Cycles(1)), 2.9, 2.6, Look::Out)] },
    // Between the trees at the kerb on the left (#20804, #29819).
    Square { station: "영등포구청", exit: "3", spots: &[(Metro(Cycles(1)), -5., 3., Look::Out)] },
    // Against the wall behind the right post (#24629).
    Square { station: "목동", exit: "7", spots: &[(Metro(Cycles(1)), 2.4, -1.5, Look::Out)] },
    // Dark and closed, left of the house (#28576).
    Square { station: "청량리", exit: "4", spots: &[(Kiosk(SLATE), -3.4, -1.9, Look::Out)] },
    // Beside the foot of the stairs on the right (#4272).
    Square { station: "당산", exit: "6", spots: &[(Metro(Cycles(2)), 2.8, 3.9, Look::Right)] },
    // On the left before the steps (#28561), here along the road.
    Square { station: "군자", exit: "6", spots: &[(Metro(Cycles(1)), -1.7, 4.4, Look::Out)] },
    // Right of the steps, the wheels to the way (#20730).
    Square { station: "장한평", exit: "5", spots: &[(Metro(Cycles(3)), 2.9, 1.7, Look::Right)] },
    // A bed on the right and posts at the kerb on the left (#28337).
    Square {
        station: "역삼",
        exit: "8",
        spots: &[(Metro(Bed(4)), 4.7, -3.4, Look::Left), (Metro(Bollard), -2.4, 0.6, Look::Out), (Metro(Bollard), -2.4, 1.5, Look::Out)],
    },
    // Between the wall and the road on the right, as long as the wall (#28311).
    Square { station: "종로5가", exit: "3", spots: &[(Metro(Hedge(4)), 3.2, -4.4, Look::Left)] },
    // Before the steps on the right (#20736), one of two for the strip.
    Square { station: "길동", exit: "2", spots: &[(Metro(Cycles(1)), 2.05, 4.4, Look::Out)] },
    // One against the pillar on the left, shrubs along the wall on the right (#28381).
    Square {
        station: "굽은다리",
        exit: "2",
        spots: &[(Metro(Cycles(1)), -2.85, -0.2, Look::Out), (Metro(Hedge(2)), 2.85, -3.8, Look::Left)],
    },
    // The cycle at exit 4 of Godeok (#20251) has no place: the land has water all
    // around that exit.
    // Beside the right pillar and at the rail of the road (#28409).
    Square {
        station: "장승배기", exit: "5", spots: &[(Metro(Cycles(1)), 2.9, -0.2, Look::Out), (Metro(Cycles(1)), -3.2, 2.5, Look::Out)]
    },
    // Right of the steps (#28410).
    Square { station: "장승배기", exit: "6", spots: &[(Trough, 3.4, -0.8, Look::Out)] },
    // A row at the road on the left and a hedge on the right (#1173, #2189). The row
    // begins further out here, on this side of the strip.
    Square { station: "신풍", exit: "3", spots: &[(Metro(Cycles(5)), -0.6, 6.6, Look::Left), (Metro(Hedge(3)), 3.6, 1.8, Look::Left)] },
    // By the sign on the right (#20812, #23812).
    Square { station: "신풍", exit: "4", spots: &[(Metro(Cycles(1)), 2.3, 2.4, Look::Out)] },
    // Behind the right pillar (#28551).
    Square { station: "신풍", exit: "5", spots: &[(Metro(Cycles(3)), 3., -2.3, Look::Right)] },
    // Before the sign on the right and behind the pillar on the left (#20753).
    Square { station: "면목", exit: "2", spots: &[(Metro(Cycles(5)), 3., 3.7, Look::Right), (Metro(Cycles(2)), -2.9, -1.6, Look::Left)] },
    // Along the rail on the right (#24651).
    Square { station: "구산", exit: "3", spots: &[(Metro(Cycles(1)), 3., 3., Look::Out), (Metro(Cycles(1)), 4.2, 3.6, Look::Out)] },
    // A row along the wall on the right (#24652).
    Square { station: "구산", exit: "4", spots: &[(Metro(Cycles(5)), 2.9, -2.7, Look::Right)] },
    // Shrubs on both sides of the door and flowers further left (#28392).
    Square {
        station: "역촌",
        exit: "4",
        spots: &[
            (Metro(Hedge(1)), -3.45, -0.8, Look::Left),
            (Bowl(STONE), -5.6, -1.5, Look::Out),
            (Metro(Hedge(1)), 3.4, -0.9, Look::Right),
        ],
    },
    // Along the wall on the right, far apart (#28383). The empty hoops are left out.
    Square { station: "상수", exit: "2", spots: &[(Metro(Cycles(1)), 2.6, -3.4, Look::Out), (Metro(Cycles(1)), 2.6, -6.2, Look::Out)] },
    // On the left before the steps (#19009), fewer than there and along the road.
    Square { station: "석촌", exit: "6", spots: &[(Metro(Cycles(1)), -2., 4.4, Look::Out), (Metro(Cycles(1)), -2., 6.5, Look::Out)] },
    // Behind the left pillar, and at the sign on the right (#28428).
    Square { station: "송파", exit: "1", spots: &[(Metro(Cycles(2)), -3., -1.5, Look::Left), (Metro(Cycles(1)), 4.9, 3., Look::Out)] },
    // At the sign on the right (#28466).
    Square { station: "가락시장", exit: "1", spots: &[(Metro(Cycles(1)), 5.5, 1.2, Look::Out)] },
    // Behind the left pillar (#18558).
    Square { station: "대화", exit: "1", spots: &[(Metro(Cycles(1)), -1.94, -1.2, Look::Out)] },
];

#[cfg(test)]
mod tests {
    use super::super::super::Lod;
    use super::super::super::street_kr::mesh_of;
    use super::super::forecourt::{square, taken};
    use super::super::sites::WITH_STREETS;
    use super::super::sites_l1::kiosk;
    use super::super::sites_metro::METRO;
    use super::super::sites_metro_b::METRO_B;
    use super::super::sites_metro_c::METRO_C;
    use super::super::sites_metro_d::METRO_D;
    use super::super::sites_metro_e::METRO_E;
    use super::super::sites_outer::MOUTHS;
    use super::super::{sites_left, sites_rest, sites_street, sites_suin, sites_viaduct_b};
    use super::*;
    use crate::geom::color;
    use crate::js;
    use crate::model::Shape;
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
    fn busy_exits_had_nothing_before_and_keep_the_strip_free() {
        assert!(!METRO_F.is_empty());
        for s in METRO_F {
            let e = entrances().find(|e| e.station == s.station && e.exit == s.exit).unwrap();
            assert!(!e.above, "{} {}", s.station, s.exit);
            let metro = METRO.iter().chain(METRO_B).chain(METRO_C).chain(METRO_D).chain(METRO_E).chain(MOUTHS).chain(METRO_F);
            let rows = metro.chain(sites_suin::SQUARES).chain(sites_left::SQUARES).chain(sites_rest::SQUARES);
            let rows = rows.chain(sites_street::SQUARES).chain(sites_viaduct_b::SQUARES);
            assert_eq!(rows.filter(|q| q.station == s.station && q.exit == s.exit).count(), 1, "{} {}", s.station, s.exit);
            for strip in [false, true] {
                let b = batch();
                square(&b, &Street(strip), e);
                assert_eq!(b.finish().draws.is_empty(), strip || !WITH_STREETS, "{} {}", s.station, s.exit);
            }
        }
    }

    /// The sign pillar stands on the right of the steps at exit 10 of Jamsil
    /// (#28658, #46897), and the cycles stand clear of it.
    #[test]
    fn cycles_at_jamsil_leave_the_pillar_its_place() {
        let e = entrances().find(|e| e.station == "잠실" && e.exit == "10").unwrap();
        let (s, c) = js::sin_cos(e.yaw);
        // As `pole_place` has it. Someone who walks in has the local -u on the right.
        let at = |u: f64, v: f64| [e.x + c * u + s * v, e.z - s * u + c * v];
        let [x, z] = at(-e.width / 2. - 0.55, -e.length / 2. + 0.45);
        assert!(!taken(x, z, 0.3_f64));
        // The cycles are still there, nearer to the street.
        let [x, z] = at(-3., -e.length / 2. - 1.4);
        assert_eq!(taken(x, z, 0.), WITH_STREETS);
    }

    /// The kiosks at Sinchon are pale and the one at Cheongnyangni is dark. The
    /// colour is all that differs.
    #[test]
    fn pale_kiosks_have_the_shape_of_the_dark_ones() {
        let seen = |station, exit| {
            let e = entrances().find(|e| e.station == station && e.exit == exit).unwrap();
            let b = batch();
            square(&b, &Street(false), e);
            let mut tints = vec![];
            for d in b.finish().draws {
                let Shape::Standard(shape) = &d.shape else { panic!("a mesh of its own") };
                tints.extend(shape.vertices.iter().map(|v| v.color));
            }
            [ASH, SLATE].map(|wall| {
                let c = color(wall);
                tints.contains(&[c.r as f32, c.g as f32, c.b as f32])
            })
        };
        for (station, exit, pale) in [("신촌", "2", true), ("신촌", "3", true), ("청량리", "4", false)] {
            assert_eq!(seen(station, exit), [pale && WITH_STREETS, !pale && WITH_STREETS], "{station} {exit}");
        }
        for lod in [Lod::Near, Lod::Mid] {
            let [pale, dark] = [ASH, SLATE].map(|wall| mesh_of(&format!("street kiosk {wall:x}"), lod, |f, near| kiosk(f, near, wall)));
            assert_eq!((pale.bounds(), pale.triangles()), (dark.bounds(), dark.triangles()), "{lod:?}");
        }
    }
}

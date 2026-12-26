//! Stations on the surface away from lines 1 and 4 whose squares were still
//! empty: lines 2, 7 and 9, line 1 of Incheon, the Gimpo Goldline, the EverLine
//! and the U Line.
//! The number of every exit is read in a photograph. What stands there and on
//! which side was seen. The metres are estimates from the photographs, measured
//! against the door.
use super::forecourt::{Look, Square, Thing};
use super::sites_l1::Door;
use super::sites_metro::Extra;
use Thing::{Metro, Shed};

/// Exits of the app that look the way their door does.
pub(super) static SQUARES: &[Square] = &[
    // At the right post, before the railing (#23756, #31681).
    // Here beside the wall behind it, half a metre off the retaining wall of the
    // road that dips below the viaduct.
    Square { station: "신대방", exit: "4", spots: &[(Metro(Extra::Cycles(2)), 3.1, -3.6, Look::Out)] },
    // A crowd of them along the green fence on the right, a few at the pillar
    // by the kerb (#28570).
    Square { station: "대림", exit: "10", spots: &[(Metro(Extra::Cycles(7)), 4.6, 4.1, Look::Left), (Metro(Extra::Cycles(2)), -3.2, 8.5, Look::Out)] },
    // One leans at the foot of the stairs on the left (#44699). Those at the
    // pillar on the right (#44701) have no room, the pavement is too narrow.
    Square { station: "의정부중앙", exit: "2", spots: &[(Metro(Extra::Cycles(1)), -3., -0.6, Look::Out)] },
    // The only exit. A yellow bin of grit at the foot of its wall, on the right
    // (#41918).
    Square { station: "귤현", exit: "", spots: &[(Metro(Extra::Grit), 2.9, -1.5, Look::Out)] },
];

/// Doors of the map, where the app has no exit of that number.
pub(super) static DOORS: &[Door] = &[
    // Exit 1. Behind the mouth, between its glass and the shops (#19334). The
    // foot of the flight in `line2_exits`.
    Door { station: "구의", at: [9466.93, 3217.78], yaw: 1.8589, spots: &[(Metro(Extra::Cycles(3)), -3.8, -4.5, Look::Left)] },
    // Exit 1. A long row on the right, from the door to the street (#20095,
    // #24295). Past the canopy of the app and off its slab.
    Door { station: "개화", at: [-15881.41, -1399.53], yaw: -1.2368, spots: &[(Metro(Extra::Cycles(9)), 3.3, 11.2, Look::Left)] },
    // Exit 1, at the north end of the house. Behind the pillar on the side of
    // the road (#45550, #45547).
    Door { station: "양촌", at: [-32127.2, -8405.8], yaw: 0.504, spots: &[(Metro(Extra::Cycles(5)), 3.9, 9.5, Look::Left)] },
    // Exit 1. At the wall left of the way in (#20283, #27098), with room for the
    // stone that stands out before it.
    Door { station: "용답", at: [6486.75, 388.95], yaw: -1.245, spots: &[(Metro(Extra::Cycles(1)), -3.8, 0.8, Look::Right)] },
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
    // Exits 1 and 2 on the side of the town: at the right pillar of exit 1 and
    // the left one of exit 2 (#28309, #28310). The two at the right pillar of
    // exit 2 are the first of the long row in `sites_viaduct`. At the doors that
    // the app draws, 22 m from those of the map, between the columns and the
    // guide path.
    Door { station: "잠실나루", at: [11106.11, 4967.3], yaw: -1.153, spots: &[(Metro(Extra::Cycles(1)), 5.4, 1.7, Look::Out)] },
    Door { station: "잠실나루", at: [11152.42, 5071.15], yaw: -1.149, spots: &[(Metro(Extra::Cycles(1)), -5.4, 1.7, Look::Out)] },
    // Exit 4, across the hall. The bin of grit before the left pane, clear of the
    // column beside it (#28315).
    Door { station: "잠실나루", at: [11088.53, 4975.11], yaw: 1.988, spots: &[(Metro(Extra::Grit), -3., 0.8, Look::Out)] },
    // Exit 1. Between the mouth and the pillar, beside the viaduct (#23805).
    Door { station: "자양", at: [7877.77, 3781.], yaw: -0.33, spots: &[(Metro(Extra::Cycles(8)), 4.9, 6.5, Look::Left)] },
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
    use super::super::forecourt::{feet, seen_at_once, square, street_doors};
    use super::super::sites::WITH_STREETS;
    use super::super::sites_left::DOORS as DOORS_LEFT;
    use super::*;
    use crate::scene::building_clearance::inside_building;
    use crate::scene::infill::load_seoul_buildings;
    use crate::scene::land::{Land, Surface};
    use crate::scene::seoul_facades::SeoulBlock;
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
                let count = seen_at_once(&draws, band);
                assert!(count <= 39_000 && (count > 0) == WITH_STREETS, "{station} from {band} m: {count}");
            }
        }
    }

    /// Free ground with a house over all of it.
    struct Housed;
    impl Surface for Housed {
        fn ground(&self, x: f64, z: f64) -> f64 {
            Ground(true).ground(x, z)
        }
    }
    impl Land for Housed {
        fn water(&self, x: f64, z: f64) -> bool {
            Ground(true).water(x, z)
        }
        fn on_track(&self, x: f64, z: f64, w: f64, l: f64, angle: f64) -> bool {
            Ground(true).on_track(x, z, w, l, angle)
        }
        fn rail_pier_clear(&self, x: f64, z: f64, radius: f64, ignore_paths: bool) -> bool {
            Ground(true).rail_pier_clear(x, z, radius, ignore_paths)
        }
        fn roof_at(&self, _: f64, _: f64) -> f64 {
            20.
        }
    }
    /// The records of these two stations are no houses. Any other keeps things out.
    #[test]
    fn only_the_record_of_a_drawn_station_is_no_roof() {
        for (station, open) in [("자양", true), ("성수", false), ("석계", false)] {
            let b = batch();
            entrances().filter(|e| e.station == station).for_each(|e| street_doors(&b, &Housed, e));
            assert_eq!(!b.finish().draws.is_empty(), open && WITH_STREETS, "{station}");
        }
    }

    /// Free ground with the houses of these records.
    struct Recorded(Vec<SeoulBlock>);
    impl Surface for Recorded {
        fn ground(&self, x: f64, z: f64) -> f64 {
            Ground(true).ground(x, z)
        }
    }
    impl Land for Recorded {
        fn water(&self, x: f64, z: f64) -> bool {
            Ground(true).water(x, z)
        }
        fn on_track(&self, x: f64, z: f64, w: f64, l: f64, angle: f64) -> bool {
            Ground(true).on_track(x, z, w, l, angle)
        }
        fn rail_pier_clear(&self, x: f64, z: f64, radius: f64, ignore_paths: bool) -> bool {
            Ground(true).rail_pier_clear(x, z, radius, ignore_paths)
        }
        fn roof_at(&self, x: f64, z: f64) -> f64 {
            if self.0.iter().any(|house| inside_building(house, x, z)) { 20. } else { f64::NEG_INFINITY }
        }
    }
    /// The row at Anyang stands across the edge of the record, 0.7 m of every
    /// cycle outside. So the houses here are those of the map.
    #[test]
    fn the_row_at_anyang_stands_across_the_edge_of_the_record() {
        let door = DOORS_LEFT.iter().find(|d| d.station == "안양").unwrap();
        let near = |r: &SeoulBlock| (r.x - door.at[0]).abs() < 300_f64 && (r.z - door.at[1]).abs() < 300_f64;
        let land = Recorded(load_seoul_buildings().unwrap().into_iter().filter(near).collect());
        let row = feet(&batch(), &land, door);
        assert_eq!(row.len(), 6_usize);
        assert!(row.iter().all(|[x, z]| land.roof_at(*x, *z) == 20_f64), "{row:.1?}");
    }

    /// The map has a house over the hall at Sinchang and the square before it.
    /// The app draws the hall alone, so the green roof is not indoors.
    #[test]
    fn the_roof_at_sinchang_stands_on_the_square_of_the_hall() {
        let e = entrances().find(|e| e.station == "신창" && e.exit == "1").unwrap();
        let near = |r: &SeoulBlock| (r.x - e.x).abs() < 300_f64 && (r.z - e.z).abs() < 300_f64;
        let land = Recorded(load_seoul_buildings().unwrap().into_iter().filter(near).collect());
        assert_eq!(land.roof_at(e.x, e.z), 20_f64);
        let drawn = |land: &dyn Land| {
            let b = batch();
            square(&b, land, e);
            seen_at_once(&b.finish().draws, 0_f64)
        };
        assert_eq!(drawn(&land), drawn(&Ground(true)));
        assert_eq!(drawn(&land) > 0, WITH_STREETS);
    }

    /// The road below the viaduct at Sindaebang and the guide path of the square
    /// at Sindun are not in the land that takes things away.
    #[test]
    fn nothing_stands_on_the_road_or_the_path_beside_it() {
        use super::super::forecourt::grounds;
        use crate::js;
        // The middle of the road or path, and half its width with room beside it.
        // At Sindaebang the ledge and the retaining wall of `underpass`, 1.13 m.
        let ways: [(&str, [f64; 4], f64); 2] =
            [("신대방", [-5726., 8749., -5769., 8705.], 8.13), ("신둔도예촌", [37728.05, 27808., 37728.2, 27810.3], 0.25)];
        for (station, [x, z, u, v], half) in ways {
            let points: Vec<_> = grounds().into_iter().filter(|(name, _)| *name == station).flat_map(|(_, ground)| ground).collect();
            assert!(!points.is_empty(), "{station}");
            for [a, b] in points {
                let (dx, dz) = (u - x, v - z);
                let t = (((a - x) * dx + (b - z) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                let away = js::hypot(&[a - x - dx * t, b - z - dz * t]);
                assert!(away > half, "{station} at {a:.1} {b:.1}: {away:.2}");
            }
        }
    }
}

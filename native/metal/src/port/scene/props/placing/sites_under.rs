//! What stands below and against stations on viaducts of the lines of the
//! national railway and of the U Line, where the app has no exit at that place,
//! and beside three stations of Line 4.
//! What there is and on which side was seen in photographs. The places of the
//! ways through at Jungnang and of the exits of the U Line are those of the
//! map, the metres before them are estimates.
use super::forecourt::{Look, Thing};
use super::sites_l1::Door;
use super::sites_metro::Extra::{Cone, Cycles};
use Thing::{Map, Metro, Phone, Post, Shed, Slab};

/// The frames of the telephone boxes (#3694).
const TURQUOISE: u32 = 0x4aa0ad;

#[rustfmt::skip]
pub(super) static DOORS: &[Door] = &[
    // Exit 1, a way below the tracks. Two boxes before the pillar in its middle
    // and three bollards at the kerb (#3694). The door is 5 m left of the way.
    Door {
        station: "중랑", at: [8604.04, -3205.87], yaw: 0.2712,
        spots: &[
            (Phone(TURQUOISE), 3.8, 1.2, Look::Out), (Phone(TURQUOISE), 4.8, 1.2, Look::Out),
            (Post, 2.7, 2.3, Look::Out), (Post, 6.2, 2.3, Look::Out), (Post, 7.7, 2.3, Look::Out),
        ],
    },
    // Exit 4, its other end. One cycle at the fence on the left and bollards on
    // both sides of the pillar (#3695).
    Door {
        station: "중랑", at: [8609.55, -3178.65], yaw: -2.8704,
        spots: &[(Metro(Cycles(1)), -5.8, 0.9, Look::Out), (Post, -3.5, 1.8, Look::Out), (Post, 2.7, 1.8, Look::Out)],
    },
    // Exit 1. A short dark roof with a few cycles far to the left, against the
    // last pillars before the wood (#34428, #34427). It may be 15 m off.
    Door { station: "월곶", at: [-20814.21, 19344.54], yaw: 2.2125, spots: &[(Shed(1), -50., 2.2, Look::Out)] },
    // Exit 1. A pale map and a dark one with pictures behind it, on the far side
    // of the path from the road (#43845, #43846, #43851). They stood 2 m nearer,
    // where the road of the other direction runs above.
    Door {
        station: "탑석", at: [9795.56, -18622.96], yaw: 0.2939,
        spots: &[(Slab, -7.5, 4., Look::Right), (Map, -7.4, 7.2, Look::Right)],
    },
    // Exit 1. A board before the hedge on the left (#46005). The real one has two
    // posts and is narrower. It stood 0.6 m nearer, against the road above.
    Door { station: "동오", at: [6954.02, -19864.25], yaw: 2.3385, spots: &[(Map, -4.9, 4.9, Look::Right)] },
    // Exit 1. The long row below the house, at the fence above the stream
    // (#44748). The door is 4.5 m left of the real one. The row stood up to 3 m
    // further right, against the piers.
    Door {
        station: "새말", at: [7605.88, -20289.48], yaw: -1.2890,
        spots: &[(Metro(Cycles(8)), 5.05, -12.6, Look::Left), (Metro(Cycles(8)), 5.05, -19.2, Look::Left)],
    },
    // Exit 1, the one of the app. One leans at the wall of the road (#44715). Here
    // it stands at the kerb, past the tactile strip.
    Door { station: "송산", at: [9646.74, -18992.06], yaw: -2.8029, spots: &[(Metro(Cycles(1)), 4.3, 1.8, Look::Out)] },
    // Exit 1, the one of the app, but measured from the end of the house on the
    // left. One row at that wall (#46571), one at the foot of the slope beyond
    // it (#34399).
    Door {
        station: "반월", at: [-6557.85, 28221.80], yaw: -2.1790,
        spots: &[(Metro(Cycles(10)), -27.6, -6.5, Look::Left), (Metro(Cycles(8)), -27.6, 6., Look::Right)],
    },
    // Exit 3. Cycles between the painted piers past the end of the wall (#34397).
    // The photograph looks west: the sun comes in from the square on the left.
    // The last row is on the square, towards exit 1 (#34396). It may be 5 m off.
    Door {
        station: "상록수", at: [-9905.54, 29224.03], yaw: 3.0410,
        spots: &[
            (Metro(Cycles(5)), -15.5, -1.2, Look::Out), (Metro(Cycles(5)), -22., -1.2, Look::Out),
            (Metro(Cycles(8)), 28., 12., Look::Out),
        ],
    },
    // Exit 3. A conifer at the kerb (#44249). The real one stands in a black bowl.
    Door { station: "수리산", at: [-4648.11, 23913.62], yaw: -0.2469, spots: &[(Metro(Cone), 2.45, 2.5, Look::Out)] },
];

#[cfg(test)]
mod tests {
    use super::super::forecourt::feet;
    use super::super::viaduct::tests::courses;
    use super::*;
    use crate::js;
    use crate::material::Surfaces;
    use crate::scene::clearance::Clearance;
    use crate::scene::land::Surface;
    use crate::scene::rail_ground::rail_pier_site;
    use crate::scene::seoul_facades::load_seoul_trees;
    use crate::scene::seoul_land::{LandData, SeoulLand};
    use crate::scene::solids::{Solids, shells};
    use crate::scene::station::Station;
    use crate::scene::storefronts::testing::batch;
    use crate::scene::way::gap_at;
    use crate::seoul::network::{Database, seoul_network};
    use std::sync::Arc;

    /// On the real streets everything has room, from both directions and on
    /// every line that passes, and no pier can come to stand there.
    #[test]
    fn everything_below_the_stations_has_room() {
        let maps = LandData::load().unwrap();
        let rows = [
            ("Kf", "중랑", 8_usize),
            ("Kc", "중랑", 8_usize),
            ("Kd", "월곶", 1_usize),
            ("Kj", "탑석", 2_usize),
            ("Kj", "동오", 1_usize),
            ("Kj", "새말", 16_usize),
            ("Kj", "송산", 1_usize),
            ("K4", "반월", 18_usize),
            ("K4", "상록수", 18_usize),
            ("K4", "수리산", 1_usize),
        ];
        for (line, station, count) in rows {
            for c in courses(line) {
                let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
                // The piers ask this land for room.
                land.attach_verges();
                let own = DOORS.iter().filter(|d| d.station == station);
                let all: Vec<[f64; 2]> = own.flat_map(|d| feet(&batch(), &*land, d)).collect();
                assert_eq!(all.len(), count, "{line} {} {station}", c.dir);
                let at = c.stations.iter().find(|s| s.stop.name == station).unwrap().d;
                let centre = |d: f64| gap_at(&c, d) / 2_f64;
                // The pitch of the piers changes with the bridge, so any place.
                for i in js::range(0_f64, 80_f64) {
                    let d = at - 120_f64 + i * 3_f64;
                    // Tapseok is the end of its line.
                    if !(0_f64..=c.length).contains(&d) {
                        continue;
                    }
                    let Some(site) = rail_pier_site(&c, d, &centre, &[0_f64]) else { continue };
                    let p = c.frame(site.d);
                    for post in &site.posts {
                        let q = (centre(site.d) + post) * c.layout_sign(site.d);
                        let [u, v] = [p.x - p.dz * p.onto(q), p.z + p.dx * p.onto(q)];
                        for [x, z] in &all {
                            // Half the diagonals of a roof and of a pier.
                            let off = js::hypot(&[u - x, v - z]);
                            assert!(off > 2.11_f64 + 1.51_f64, "{line} {} at {x:.1} {z:.1}: pier {off:.1} m off", c.dir);
                        }
                    }
                }
            }
        }
    }

    /// Nor do the walls, posts and stairs that the station itself is drawn with
    /// touch anything. The last number is the room one thing needs around it.
    #[test]
    fn the_stations_stand_clear_of_what_is_below_them() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (net, maps, kit) = (seoul_network(&db), LandData::load().unwrap(), Surfaces::open());
        load_seoul_trees(&kit);
        let rows = [
            ("Kj", "탑석", 1.2_f64),
            ("Kj", "동오", 1.2_f64),
            ("Kj", "새말", 1.02_f64),
            ("Kj", "송산", 1.02_f64),
            ("K4", "반월", 1.02_f64),
            ("K4", "상록수", 1.02_f64),
            ("K4", "수리산", 0.42_f64),
        ];
        let mut wrong = vec![];
        for (line, station, room) in rows {
            for c in courses(line) {
                let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
                land.attach_verges();
                let st = c.stations.iter().find(|s| s.stop.name == station).unwrap();
                let parts = shells(&Station::new(&c, &kit, st, &net).model);
                let mut near = Solids::default();
                for [x, z] in DOORS.iter().filter(|d| d.station == station).flat_map(|d| feet(&batch(), &*land, d)) {
                    let y = land.ground(x, z);
                    near.clear(x, y, z, 0_u64);
                    parts.iter().for_each(|part| near.add(part));
                    if let Some((off, ..)) = near.touch(x, z, y + 0.3_f64, y + 1.9_f64, room) {
                        wrong.push(format!("{line} {} {station} at {x:.1} {z:.1}: {off:.2} m off", c.dir));
                    }
                    // The rows of Saemal are below the hall, so the model is where it belongs.
                    let under = near.ceiling(x, z, y + 1.9_f64).is_finite();
                    assert!(under || station != "새말", "{line} {} nothing above {x:.1} {z:.1}", c.dir);
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}

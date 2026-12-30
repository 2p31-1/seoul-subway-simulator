//! Cycles in rows below and beside the stations on viaducts of Lines 2 and 4.
//! The side of the street and the order along it were seen in films of people
//! who walk there. Metres and numbers are estimates, within 15 m or so along
//! the street. In the films the rows stand between the piers at the kerb. Here
//! they stand behind the slabs and the tactile strip of the pavement and
//! behind the places where the host may put a pier.
//!
//! No exit of the map lies beside them, so the door of a row is a place on the
//! street a few metres before its end. The rules are those of `forecourt`.
use super::forecourt::{Look, Thing::Metro};
use super::sites_l1::Door;
use super::sites_metro::Extra::Cycles;

#[rustfmt::skip]
pub(super) static DOORS: &[Door] = &[
    // South side, towards the stairs at the east end (#13280 to #13287). The row
    // ends 11 m before the foot of exit 6.
    Door { station: "뚝섬", at: [6169.39, 2118.05], yaw: 2.7443, spots: &[(Metro(Cycles(20)), 9.4, 0., Look::Out)] },
    // North side, west of exit 1 (#15492 to #15498).
    Door { station: "건대입구", at: [8002.04, 2796.16], yaw: -0.3934, spots: &[(Metro(Cycles(15)), 7.7, 0., Look::Out)] },
    // North side: below the stairs of exit 1 (#18420) and two rows towards
    // Gangbyeon (#13890, #13867). The film shows the metres walked between
    // them. One more past the bus stop (#13899) would cost too much from afar.
    // The doors look the way exit 1 does. The first row stands where its flight
    // is high enough to walk below.
    Door { station: "구의", at: [9486.25, 3208.52], yaw: 1.8763, spots: &[(Metro(Cycles(8)), 5.2, 0., Look::Left)] },
    Door { station: "구의", at: [9681.33, 3141.9], yaw: 1.8705, spots: &[(Metro(Cycles(17)), 8.3, 0., Look::Left)] },
    Door { station: "구의", at: [9768.9, 3113.69], yaw: 1.8705, spots: &[(Metro(Cycles(17)), 8.3, 0., Look::Left)] },
    // South side, before the west end of the platforms (#13373 to #13380).
    Door { station: "성수", at: [6818.53, 2366.42], yaw: 2.7843, spots: &[(Metro(Cycles(20)), 9.4, 0., Look::Out)] },
    // Along the beds of the office block, up to exit 4 (#14311 to #14317).
    Door { station: "대림", at: [-7416.84, 7961.06], yaw: 1.8597, spots: &[(Metro(Cycles(24)), 10.8, 0., Look::Out)] },
    // From the right pillar of exit 2 along the brick wall (#52243, #52245,
    // #34312). The door is the one that the app draws, as in `sites_rest`, and
    // the row stands outside the guide path along the wall.
    Door {
        station: "잠실나루", at: [11152.42, 5071.15], yaw: -1.149,
        spots: &[(Metro(Cycles(24)), 14.1, 4.4, Look::Out), (Metro(Cycles(24)), 31.5, 4.4, Look::Out)]
    },
    // Along the railing of the road before exit 2, most of them side on
    // (#27616). In the app 1.5 m of pavement lie between the wall and the road,
    // so they stand in a line along the kerb.
    Door {
        station: "상계", at: [8416.29, -10506.77], yaw: 0.9236,
        spots: &[
            (Metro(Cycles(1)), 26.5, 1.35, Look::Left), (Metro(Cycles(1)), 29., 1.35, Look::Left),
            (Metro(Cycles(1)), 31.5, 1.4, Look::Right), (Metro(Cycles(1)), 34.4, 1.35, Look::Left),
            (Metro(Cycles(1)), 36.9, 1.4, Look::Left), (Metro(Cycles(1)), 39.4, 1.35, Look::Right),
            (Metro(Cycles(1)), 42.2, 1.4, Look::Left), (Metro(Cycles(1)), 44.7, 1.4, Look::Left),
            (Metro(Cycles(1)), 47.2, 1.35, Look::Right), (Metro(Cycles(1)), 50.1, 1.4, Look::Left),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::super::forecourt::{feet, grounds};
    use super::super::sites::WITH_STREETS;
    use super::super::viaduct::tests::courses;
    use super::*;
    use crate::js;
    use crate::material::{WEB_LOOK, mat};
    use crate::scene::clearance::Clearance;
    use crate::scene::korean_stalls::{below, korean_stalls};
    use crate::scene::rail_ground::{grid_start, rail_pier_site};
    use crate::scene::seongsu::junction_piers;
    use crate::scene::seoul_land::{LandData, SeoulLand};
    use crate::scene::storefronts::testing::batch;
    use crate::scene::way::gap_at;
    use crate::scene::wayside::cross_section;
    use std::sync::Arc;

    fn number(d: &Door) -> usize {
        d.spots.iter().map(|s| if let Metro(Cycles(n)) = s.0 { n as usize } else { panic!("{:?}", s.0) }).sum()
    }
    /// On the real streets nearly every place is free of roads, strips and
    /// exits, at the same spot in both directions, and no pier stands there.
    #[test]
    fn rows_and_stalls_have_room_between_the_streets_and_the_piers() {
        let maps = LandData::load().unwrap();
        for (line, stalls) in [("K2", true), ("K4", false)] {
            let seen = courses(line).map(|c| {
                let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
                // The piers ask this land for room.
                land.attach_verges();
                let piers = |d: f64| {
                    let mut out = junction_piers(&c, d - 400., d + 400.);
                    let centre = |d: f64| gap_at(&c, d) / 2.;
                    // The viaduct counts its piers from here, which is not 0 for the up trains.
                    let start = grid_start(&c, 27.);
                    let first = js::floor((d - 400. - start) / 27.);
                    for i in js::range(0., 30.) {
                        let Some(site) = rail_pier_site(&c, start + (first + i) * 27., &centre, &[0.]) else { continue };
                        out.extend(site.posts.iter().map(|x| {
                            let (p, at) = (c.frame(site.d), (centre(site.d) + x) * c.layout_sign(site.d));
                            [p.x - p.dz * p.onto(at), p.z + p.dx * p.onto(at)]
                        }));
                    }
                    assert!(out.len() > 9, "{line} {d}");
                    out
                };
                let mut all = vec![];
                for d in DOORS {
                    let Some(st) = c.stations.iter().find(|s| s.stop.name == d.station) else { continue };
                    let row = feet(&batch(), &*land, d);
                    assert!(row.len() * 4 >= number(d) * 3, "{} {:?}: {} of {}", d.station, d.at, row.len(), number(d));
                    let [a, z] = [row[0], row[1]];
                    let long = js::hypot(&[z[0] - a[0], z[1] - a[1]]);
                    let [s, k] = [(z[0] - a[0]) / long, (z[1] - a[1]) / long];
                    let piers = piers(st.d);
                    for [x, z] in &row {
                        for [u, v] in &piers {
                            let (dx, dz) = (u - x, v - z);
                            // Half a pier and half a cycle.
                            let free = js::abs(dx * s + dz * k) > 0.96 + 0.35 || js::abs(dx * k - dz * s) > 1.16 + 0.95;
                            assert!(free, "{} {} at {x:.1} {z:.1}: pier at {u:.1} {v:.1}", d.station, c.dir);
                        }
                    }
                    all.extend(row);
                }
                if stalls && !WEB_LOOK {
                    let b = batch();
                    let [x, z] = below()[0];
                    korean_stalls(&b, &*land, js::floor(x / 250.), js::floor(z / 250.));
                    let draws = b.finish().draws;
                    let glow = draws.iter().filter(|d| d.material == mat("Market counter glow"));
                    // Every stall has a pool of light on the ground and one at either lamp.
                    assert_eq!(glow.map(|d| d.instances.len()).sum::<usize>(), 3_usize * below().len());
                    let at = c.stations.iter().find(|s| s.stop.name == "구로디지털단지").unwrap().d;
                    for [u, v] in piers(at) {
                        for [x, z] in below() {
                            // Half the diagonals of a stall and of a pier.
                            let off = js::hypot(&[u - x, v - z]);
                            assert!(off > 3.43 + 1.51, "{} at {x:.1} {z:.1}: pier {off:.1} m off", c.dir);
                        }
                    }
                }
                all
            });
            assert!(!seen[0].is_empty() && seen[0] == seen[1], "{line}");
        }
    }
    /// Below these two platforms the app draws a wall on the street. Between it and
    /// the nearest corner of a cycle, which may stand along the wall, there is room
    /// for what hangs on the wall, at Jamsillaru for the guide path as well.
    #[test]
    fn rows_stand_outside_the_walls_of_the_stations() {
        let maps = LandData::load().unwrap();
        let [half, deep] = Cycles(1).half();
        let mut wrong = vec![];
        for (line, station, room) in [("K2", "잠실나루", 3.17_f64), ("K4", "상계", 0.3_f64)] {
            for c in courses(line) {
                let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
                let st = c.stations.iter().find(|s| s.stop.name == station).unwrap();
                let wall = st.edge + st.width.unwrap();
                for d in DOORS.iter().filter(|d| d.station == station) {
                    let mut stood = 0_usize;
                    for spot in d.spots {
                        // Beside the door a cycle lies along its wall, otherwise out from it.
                        let [w, l] = if matches!(spot.3, Look::Left | Look::Right) { [deep, half] } else { [half, deep] };
                        let (s, k) = js::sin_cos(d.yaw);
                        let alone = Door { station: d.station, at: d.at, yaw: d.yaw, spots: std::slice::from_ref(spot) };
                        for [x, z] in feet(&batch(), &*land, &alone) {
                            stood += 1;
                            let corners = [[-w, -l], [-w, l], [w, -l], [w, l]].map(|[u, v]| {
                                let (at, q) = cross_section(&c, x + u * k + v * s, z - u * s + v * k, st.d);
                                js::max(-q, q - gap_at(&c, at)) - wall
                            });
                            let off = js::min_of(corners);
                            if off <= room {
                                wrong.push(format!("{station} {} at {x:.1} {z:.1}: {off:.2} m from the wall", c.dir));
                            }
                        }
                    }
                    assert!(stood > 0, "{station} {}", c.dir);
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// The long rows keep clear of what the other tables have at their stations.
    #[test]
    fn long_rows_and_other_things_stand_apart() {
        let all = grounds();
        // Fifteen points for every cycle, half a metre or less between them. At
        // Sanggye every cycle of the line is a row of its own.
        let long = |i: usize| (all[i].1.len() >= 15 * 8 || all[i].0 == "상계") && DOORS.iter().any(|d| d.station == all[i].0);
        let rows: Vec<usize> = (0..all.len()).filter(|i| long(*i)).collect();
        let listed: usize = DOORS.iter().map(|d| d.spots.len()).sum();
        assert_eq!(rows.len(), if WITH_STREETS { listed } else { 0 });
        for i in rows {
            for j in (0..all.len()).filter(|j| *j != i && all[*j].0 == all[i].0) {
                for [x, z] in &all[i].1 {
                    let near = all[j].1.iter().any(|[u, v]| js::hypot(&[u - x, v - z]) < 0.51);
                    assert!(!near, "{} at {x:.1} {z:.1}", all[i].0);
                }
            }
        }
    }
}

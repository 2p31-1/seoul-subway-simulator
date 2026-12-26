//! Things before doors of the map whose exits in the app once looked another way.
//! What stands there and on which side was seen in the photographs; the metres are
//! estimates. Those of Onyang are worked out from two photographs against the
//! front, those of Seonghwan from one.
use super::super::fittings_kr::Fitting::Arbor;
use super::forecourt::{
    Look,
    Thing::{Bowl, Fitted, Metro, Rack, Stone},
};
use super::sites_l1::Door;
use super::sites_metro::Extra::{Cycles, Hedge};
use crate::material::WEB_LOOK;

/// `false` leaves the ground before these doors as it was.
pub(super) const ON: bool = !WEB_LOOK;

/// Grey metal under yellow flowers.
const GREY: u32 = 0x7b766c;

pub(super) static DOORS: &[Door] = &[
    // Exit 1. Five bowls from the middle of the square towards the house (#27007,
    // #27008) and three of the row along the edge of the brick (#27007). Cycles along
    // the outer side of the dark wall (#53691).
    Door {
        station: "온양온천",
        at: [2245.4, 87159.16],
        yaw: -0.202,
        spots: &[
            (Bowl(GREY), -30.6, 49.5, Look::Out),
            (Bowl(GREY), -29.4, 47.6, Look::Out),
            (Bowl(GREY), -26.8, 41.5, Look::Out),
            (Bowl(GREY), -24.3, 33.7, Look::Out),
            (Bowl(GREY), -21.3, 22.5, Look::Out),
            (Bowl(GREY), -33.8, 11.5, Look::Out),
            (Bowl(GREY), -29.3, 14., Look::Out),
            (Bowl(GREY), -25.3, 16.5, Look::Out),
            (Metro(Cycles(8)), 10., 3.3, Look::Right),
        ],
    },
    // Exit 1. Shrubs along the wall from the right post of the porch (#46926).
    Door { station: "서정리", at: [6669.61, 56480.91], yaw: -1.6301, spots: &[(Metro(Hedge(5)), 7.4, 1.4, Look::Out)] },
    // Exit 1. A green roof along the glass on the left (#34322), at the near end of the
    // front (#24954).
    Door { station: "봉명", at: [13988.08, 84878.61], yaw: -2.56, spots: &[(Rack(4), -12.5, -1.6, Look::Out)] },
    // Exit 1, square to the front of the car park. Cycles left of the way in for cars,
    // and blocks to sit on between the red path and the pier (#41807, #41809). The real
    // ones are hollow below.
    Door {
        station: "회룡",
        at: [6054.29, -17658.39],
        yaw: 1.2142,
        spots: &[
            (Metro(Cycles(5)), -8.4, 1.4, Look::Out),
            (Stone, -9.1, 6., Look::Right),
            (Stone, -9.1, 8.2, Look::Right),
            (Stone, -9.1, 10.4, Look::Right),
            (Stone, -9.1, 12.6, Look::Right),
            (Stone, -9.1, 14.8, Look::Right),
        ],
    },
    // Exit 2. One long green roof across the north side of the square (#34325). The map
    // has three roofs for cycles in that line.
    Door { station: "평택", at: [9439.04, 63870.78], yaw: 2.2209, spots: &[(Rack(6), 33.1, 32.8, Look::Left)] },
    // Exit 1. Two pavilions on green posts, on the right (#34324). The far one is
    // some 6 m further on, clear of the porch that the hall has here.
    Door {
        station: "성환",
        at: [13206.76, 72158.82],
        yaw: -1.5767,
        spots: &[(Fitted(Arbor), 31.3, 8.8, Look::Out), (Fitted(Arbor), 11., 15.8, Look::Out)],
    },
];

#[cfg(test)]
mod tests {
    use super::super::forecourt::feet;
    use super::super::sites::WITH_STREETS;
    use super::super::viaduct::tests::courses;
    use super::*;
    use crate::scene::clearance::Clearance;
    use crate::scene::seoul_land::{LandData, SeoulLand};
    use crate::scene::storefronts::testing::batch;
    use std::sync::Arc;

    /// On the real streets every part has room beside the exits, from both
    /// directions of the lines that call there.
    #[test]
    fn everything_before_the_turned_doors_has_room() {
        if !ON || !WITH_STREETS {
            return;
        }
        let maps = LandData::load().unwrap();
        let mut seen = 0_usize;
        for (line, stations) in [("K1S", &["서정리", "평택", "성환", "봉명", "온양온천"][..]), ("Kj", &["회룡"][..])] {
            for c in courses(line) {
                let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
                land.attach_verges();
                for d in DOORS.iter().filter(|d| stations.contains(&d.station)) {
                    let all: usize = d
                        .spots
                        .iter()
                        .map(|spot| match spot.0 {
                            Rack(n) | Metro(Cycles(n) | Hedge(n)) => n as usize,
                            _ => 1,
                        })
                        .sum();
                    assert_eq!(feet(&batch(), &*land, d).len(), all, "{line} {} {}", c.dir, d.station);
                    seen += 1;
                }
            }
        }
        assert_eq!(seen, 2 * DOORS.len());
    }
}

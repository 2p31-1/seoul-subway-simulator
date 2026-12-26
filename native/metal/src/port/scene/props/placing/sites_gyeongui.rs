//! Stations of the Gyeongui-Jungang line on the surface: the streets around
//! them and what stands before their doors, as in `sites_l1`. The amounts and
//! the places are estimates from photographs, not counts.
use super::forecourt::{DARK, Look, Thing};
use super::sites_l1::Door;
use super::sites_metro::Extra;
use super::{Site, site_of};
use Thing::{Hood, Metro, Phone, Rack, Shed};

/// Cables, refuse, bins and posts, as in `sites`.
pub(super) const GYEONGUI: &[Site] = &[
    // Paved square and a lane beside the viaduct, no lines (#32942).
    site_of("금릉", 0.2, 0.3, 0.1, 0.2),
    // Wide paved square, lanes not seen (#38550).
    site_of("행신", 0.2, 0.3, 0.1, 0.3),
    // Low shops across the street, few lines (#30984).
    site_of("한국항공대", 0.4, 0.4, 0.1, 0.3),
    // Wide street with trees, few lines (#27020).
    site_of("가좌", 0.3, 0.3, 0.1, 0.3),
    // Wide street with trees, no lines (#31782).
    site_of("양수", 0.2, 0.2, 0.1, 0.3),
    // Lane along the house with short posts at its kerb (#34365).
    site_of("국수", 0.3, 0.3, 0.1, 0.5),
    // Car park and trees, posts at the lane (#37952).
    site_of("아신", 0.2, 0.2, 0.1, 0.4),
    // Shrubs and trees, lanes not seen (#34363).
    site_of("오빈", 0.2, 0.2, 0.1, 0.2),
    // Few houses, lines along the road (#36944).
    site_of("운천", 0.5, 0.1, 0.1, 0.2),
    // Paved square with pines, no lines (#34510).
    site_of("금촌", 0.2, 0.3, 0.1, 0.2),
    // Wide square for buses, posts at its kerbs (#32946).
    site_of("운정", 0.1, 0.2, 0.1, 0.4),
    // Paved street with shops, no lines (#34516).
    site_of("탄현", 0.1, 0.4, 0.1, 0.3),
    // Lines over a lane between flats and a car park (#19737).
    site_of("한남", 0.6, 0.5, 0.1, 0.2),
    // Many lines across the main street (#19732).
    site_of("서빙고", 0.6, 0.4, 0.1, 0.2),
    // Lines over a lane beside the noise wall (#25100).
    site_of("양원", 0.4, 0.3, 0.1, 0.2),
    // Poles with lines and dark posts along the street (#37011).
    site_of("덕소", 0.6, 0.4, 0.1, 0.5),
    // Wide pavement with trees, few lines (#38009).
    site_of("도심", 0.2, 0.3, 0.1, 0.2),
    // Lines at the crossing, few houses (#37989).
    site_of("운길산", 0.5, 0.2, 0.1, 0.3),
];

/// Doors of the map. Most stations here have the roofs of their
/// photographs from `stations::forecourts`, so those are left out.
pub(super) static DOORS: &[Door] = &[
    // Exit 1. A brown roof along the wall of the platform (#34393, #38550).
    Door { station: "행신", at: [-12686.42, -5148.3], yaw: -1.5708, spots: &[(Shed(3), -3.3, 14.5, Look::Right)] },
    // Exit 1. Cycles along the pavement (#27020). They stand at the
    // rail of the kerb there, here behind the tactile strip.
    Door { station: "가좌", at: [-5584.8, -263.67], yaw: -2.0908, spots: &[(Metro(Extra::Cycles(5)), 0.6, 14., Look::Right)] },
    // Exit 1. A roof along the green fence, past the east end of the house
    // (#34364).
    Door { station: "아신", at: [41107.09, 5813.49], yaw: 2.8369, spots: &[(Rack(3), 46.8, -16.8, Look::Out)] },
    // Exit 2. Cycles at the kerb, before the pole with the name (#38009).
    Door { station: "도심", at: [21644.9, -1489.12], yaw: 2.8075, spots: &[(Metro(Extra::Cycles(5)), -16., 3.3, Look::Out)] },
    // Exit 1. A parasol before the crossing (#37011).
    Door { station: "덕소", at: [20426.96, -2356.61], yaw: -0.6185, spots: &[(Metro(Extra::Rainbow), 12.6, 4.5, Look::Out)] },
    // Exit 1. The box right of the door (#27031, #19736), the roof along the
    // wall of the lane further out and cycles along the white fence across
    // from it (#27032). The exit of the app looks a quarter turn aside.
    Door {
        station: "한남",
        at: [2646.4, 4052.9],
        yaw: 0.3759,
        spots: &[
            (Phone(DARK), 4.2, 0.7, Look::Out),
            (Hood(2), 2.7, 12., Look::Left),
            (Metro(Extra::Cycles(8)), -3.6, 12., Look::Right),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::super::sites::{WITH_STREETS, listed};
    use super::*;
    use crate::js;
    use crate::scene::subway_entrances::{Entry, entrances};

    /// The doors of the map lie off the exits of the app, but not at another
    /// station, and no other table has the same station.
    #[test]
    fn every_door_is_near_an_exit_of_a_station_listed_once() {
        for d in DOORS {
            let near = |e: &Entry| js::hypot(&[e.x - d.at[0], e.z - d.at[1]]) < 100.;
            assert!(entrances().any(|e| e.station == d.station && near(e)), "{}", d.station);
            assert_eq!(listed().filter(|s| s.station == d.station).count(), usize::from(WITH_STREETS), "{}", d.station);
        }
    }
}

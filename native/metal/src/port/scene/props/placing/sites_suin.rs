//! The Ansan line and the surface stations of the Suin line: the streets around
//! them and what stands before their doors. Only what a photograph shows is
//! here. All distances are estimates from the photographs, measured against
//! the door, and the amounts are estimates too, not counts.
use super::super::street_more_kr::More;
use super::forecourt::{Look, Square, Thing};
use super::sites_l1::Door;
use super::sites_metro::Extra;
use super::{Site, site_of};
use Thing::{Bowl, Cabin, Hood, Metro, Other, Rack, Trough};

/// Cables, refuse, bins and posts, as in `sites`. Stations that no photograph
/// shows from the street are left out.
pub(super) const SUIN: &[Site] = &[
    // Shops under poles with many lines (#59811), papers stuck to the posts (#59818).
    site_of("남동인더스파크", 0.7, 0.4, 0.1, 0.3),
    // Few poles in the fields, banded posts and a railing (#24747, #26491).
    site_of("달월", 0.4, 0.1, 0., 0.5),
    // Wide streets without lines, lanes not seen (#59746, #59747).
    site_of("소래포구", 0.2, 0.3, 0.1, 0.3),
    // Shops, no lines over the street (#39007).
    site_of("월곶", 0.2, 0.3, 0.1, 0.2),
    // Wide street, lanes not seen (#32227).
    site_of("송도", 0.3, 0.2, 0.1, 0.3),
];

/// The head of the lamps before Namdong.
const STEEL: u32 = 0x9aa0a3;
/// Glazed pots before Soraepogu.
const CLAY: u32 = 0x94643a;

/// Exits whose number is read in the photograph. They lie some metres before
/// the front that is drawn, so things at its wall have a negative distance.
pub(super) static SQUARES: &[Square] = &[
    // Roofs along the wall of the platform (#25838, #34429) and two boxes at
    // the kerb (#32249).
    Square {
        station: "달월",
        exit: "2",
        spots: &[
            (Rack(2), 19.4, 11.25, Look::Left),
            (Trough, -2.4, 12., Look::Left),
            (Trough, -2.4, 14.2, Look::Left),
        ],
    },
    // Pots on both sides of the doors and cycles along the wall (#24746).
    Square {
        station: "소래포구",
        exit: "1",
        spots: &[
            (Bowl(CLAY), -3.7, -0.9, Look::Out),
            (Bowl(CLAY), -5.7, -0.9, Look::Out),
            (Bowl(CLAY), -7.2, -0.9, Look::Out),
            (Bowl(CLAY), -8.9, -0.9, Look::Out),
            (Bowl(CLAY), 3.9, -0.5, Look::Out),
            (Bowl(CLAY), 5.8, -0.5, Look::Out),
            // Between a tree and a bowl of `plaza`.
            (Metro(Extra::Cycles(5)), 12.9, -0.9, Look::Out),
        ],
    },
    // The green roof right of the front and the lamps before it (#25258, #59812).
    // It stands before the pillars of the front, which lie 1.8 m further out for
    // the trains from Incheon.
    Square {
        station: "남동인더스파크",
        exit: "1",
        spots: &[
            (Rack(3), 22., 3.75, Look::Out),
            (Metro(Extra::Lamp(STEEL)), -6.3, 2.2, Look::Out),
            (Metro(Extra::Lamp(STEEL)), 9., 2.2, Look::Out),
        ],
    },
    // The same on the left, and a booth right of the door (#25257, #34422).
    Square {
        station: "남동인더스파크",
        exit: "2",
        spots: &[
            (Rack(3), -20., 2.5, Look::Out),
            (Cabin, 6.6, 2.2, Look::Out),
            (Metro(Extra::Lamp(STEEL)), 3.4, 3., Look::Out),
        ],
    },
];

/// Doors where the app draws a front of its own, or where its exit lies off
/// the door of the map.
pub(super) static DOORS: &[Door] = &[
    // Exit 2. A roof that runs out from the front past the bed (#26061, #25983)
    // and a booth at the wall on the left (#42725).
    Door {
        station: "고잔",
        at: [-13664.96, 27667.45],
        yaw: 3.076,
        spots: &[(Hood(3), 11., 18., Look::Left), (Cabin, -7.3, 0.2, Look::Out)],
    },
    // Exit 2. The long roof at the edge of the square (#25551, #46475).
    Door {
        station: "한대앞",
        at: [-11048.13, 28477.25],
        yaw: 2.229,
        spots: &[(Hood(3), 16., 11., Look::Out)],
    },
    // Exit 1. A roof along the wall of the platform (#28873, #42904).
    Door {
        station: "야목",
        at: [-8320.92, 33779.94],
        yaw: 0.859,
        spots: &[(Rack(3), 9.8, 6., Look::Left)],
    },
    // Exit 1. Two posts with pale bands on the way to the street (#24739).
    Door {
        station: "어천",
        at: [-6120.98, 35078.38],
        yaw: 2.707,
        spots: &[
            (Other(More::Ringed), -3., 11., Look::Out),
            (Other(More::Ringed), 0., 11., Look::Out),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::super::Batch;
    use super::super::forecourt::{square, street_doors};
    use super::super::sites::WITH_STREETS;
    use super::*;
    use crate::model::Shape;
    use crate::scene::land::{Land, Surface};
    use crate::scene::storefronts::testing::batch;
    use crate::scene::street_finish::street_materials;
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

    /// Every row of the tables is drawn with less than the triangles of one
    /// exit at each distance, and nothing of it stands on a tactile strip.
    #[test]
    fn exits_are_drawn_below_forty_thousand_triangles_and_off_the_strip() {
        let check = |name: &str, draw: &dyn Fn(&Batch, &dyn Land)| {
            let b = batch();
            draw(&b, &Street(true));
            assert!(b.finish().draws.is_empty(), "{name} on the strip");
            let b = batch();
            // The light on the ground counts too.
            street_materials(&b.kit);
            draw(&b, &Street(false));
            let draws = b.finish().draws;
            for band in [0., 25.] {
                let count: usize = draws
                    .iter()
                    .filter(|d| d.range.as_ref().unwrap().near == band)
                    .map(|d| {
                        let Shape::Standard(g) = &d.shape else {
                            panic!("a mesh of its own")
                        };
                        g.triangles() * d.instances.len()
                    })
                    .sum();
                assert!(count <= 40_000 && (count > 0) == WITH_STREETS, "{name} from {band} m: {count}");
            }
        };
        for s in SQUARES {
            let e = entrances().find(|e| e.station == s.station && e.exit == s.exit).unwrap();
            check(s.station, &|b, land| square(b, land, e));
        }
        for d in DOORS {
            let e = entrances().find(|e| e.station == d.station).unwrap();
            check(d.station, &|b, land| street_doors(b, land, e));
        }
    }
}

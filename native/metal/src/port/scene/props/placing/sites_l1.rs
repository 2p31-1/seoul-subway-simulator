//! Stations of line 1 on the surface, from Hoegi to the north: the streets
//! around them and what stands before their doors. The amounts are estimates from
//! photographs, not counts. Most exits that the app has for them are
//! estimates too, so the squares are measured from a door of the map.
use super::super::form::{Form, GLOSSY, MATTE};
use super::forecourt::{FOOT, Look, Spot, Thing};
use super::sites_metro::Extra;
use super::{Site, site_of};
use Thing::{Bin, Bowl, Cube, Hood, Map, Metro, Post, Rack, Shed, Trough};

/// Cables, refuse, bins and posts, as in `sites`.
pub(super) const LINE_1: &[Site] = &[
    // Wide square with rows of posts, lanes not seen.
    site_of("녹양", 0.5, 0.4, 0.1, 0.8),
    // Lines over the main street, lanes not seen.
    site_of("덕정", 0.8, 0.5, 0.1, 0.4),
    // Beds with pines between the station and wide streets.
    site_of("지행", 0.3, 0.3, 0.1, 0.3),
    // Beds and a crossing, lanes not seen.
    site_of("동두천중앙", 0.6, 0.4, 0.1, 0.5),
    // A street of low shops under some lines.
    site_of("보산", 0.8, 0.6, 0.1, 0.4),
    // Poles with many lines along the main street.
    site_of("소요산", 1., 0.6, 0.1, 0.3),
    // Restaurants under some lines beside the viaduct.
    site_of("가능", 0.8, 0.7, 0.1, 0.4),
    // Brick square, lanes not seen.
    site_of("덕계", 0.4, 0.3, 0.1, 0.3),
    // Apartments among trees.
    site_of("녹천", 0.3, 0.3, 0.1, 0.3),
];

/// A door of the map. At yaw 0 people leave it toward -Z.
pub(super) struct Door {
    pub station: &'static str,
    pub at: [f64; 2],
    pub yaw: f64,
    pub spots: &'static [Spot],
}
const PALE: u32 = 0xada59b;
const DARK: u32 = 0x55585b;
const IRON: u32 = 0x3b3431;
/// Domes of the bins.
const OLIVE: u32 = 0xb5a52e;
pub(super) static DOORS: &[Door] = &[
    // Exit 1. Posts in a ring on the round square and blocks of two colours
    // around it (#37572). The size of the ring and the number are estimates.
    Door {
        station: "녹양",
        at: [5661.56, -21466.43],
        yaw: 1.5493,
        spots: &[
            (Post, -0.3, 25.3, Look::Out),
            (Post, 2.6, 23.6, Look::Out),
            (Post, 4.3, 20.7, Look::Out),
            (Post, 4.3, 17.3, Look::Out),
            (Post, 2.6, 14.4, Look::Out),
            (Post, -0.3, 12.7, Look::Out),
            (Post, -3.7, 12.7, Look::Out),
            (Post, -6.6, 14.4, Look::Out),
            (Post, -8.3, 17.3, Look::Out),
            (Post, -8.3, 20.7, Look::Out),
            (Post, -6.6, 23.6, Look::Out),
            (Post, -3.7, 25.3, Look::Out),
            (Cube(PALE), -0.4, 10.1, Look::Out),
            (Cube(DARK), -7.2, 11.6, Look::Out),
            (Cube(DARK), -6.5, 26.8, Look::Out),
            (Cube(PALE), -0.4, 27.9, Look::Out),
            (Cube(DARK), 4.9, 24.8, Look::Out),
        ],
    },
    // Exit 1. Between the station and the main street, faces somebody who
    // walks along it (#38890).
    Door { station: "덕정", at: [7411.07, -30804.23], yaw: -1.6469, spots: &[(Map, 11., 13.5, Look::Left)] },
    // Exit 1. A long roof with the station behind it (#34414). Which side of
    // the door is not seen.
    Door { station: "지행", at: [6852.78, -36190.07], yaw: 1.5208, spots: &[(Hood(5), 33., -0.5, Look::Out)] },
    // Exit 1. Right of the steps, along the wall that stands back (#34415).
    Door { station: "동두천중앙", at: [6910.05, -37271.34], yaw: 1.5708, spots: &[(Hood(5), 29., -9.5, Look::Out)] },
    // Exit 2, on the side of the main street. Boxes, then two bowls, along the
    // wall (#38908). How far from the door is an estimate.
    Door {
        station: "보산",
        at: [7022.14, -38628.77],
        yaw: -1.6575,
        spots: &[
            (Trough, 9., -4., Look::Out),
            (Trough, 11., -4., Look::Out),
            (Bowl(IRON), 14.5, -4., Look::Out),
            (Bowl(IRON), 16.7, -4., Look::Out),
        ],
    },
    // Exit 1. Two boards at the pavement, past the way from the door (#36053).
    Door { station: "소요산", at: [7361.61, -42396.39], yaw: -1.4786, spots: &[(Map, -9., 10.2, Look::Right), (Map, -9.4, 6.8, Look::Right)] },
    // Exit 5. Dark roofs over cycles on the east square (#34237), where the map
    // has two parks for them.
    Door {
        station: "의정부",
        at: [6057.96, -19176.08],
        yaw: -1.4724,
        spots: &[
            (Shed(4), 2.7, 46.4, Look::Left),
            (Shed(5), -3.8, 48.5, Look::Right),
        ],
    },
    // Exit 1. A long green roof with its back to the fence of the car park,
    // across the street (#34276).
    Door {
        station: "신이문",
        at: [7917.17, -4080.81],
        yaw: 1.6413,
        spots: &[
            (Rack(9), 2., 25.3, Look::Door),
        ],
    },
    // Exit 1. A bowl and a wooden box at the crossing (#27013, #27014).
    Door {
        station: "회기",
        at: [7037.97, -2655.79],
        yaw: 0.5713,
        spots: &[
            (Bowl(IRON), 4.5, 8.4, Look::Out),
            (Trough, 6.7, 9.9, Look::Out),
        ],
    },
    // Exit 2, est.: the wall runs straight on from the door, as in #34412. The
    // roof stands along it.
    Door {
        station: "덕계",
        at: [6963.12, -28033.25],
        yaw: -1.8833,
        spots: &[
            (Rack(8), 34., 1.6, Look::Out),
        ],
    },
    // Exit 1. A wooden box on the left, cycles before the windows (#41180), a
    // stall and a bin at the kerb (#27055).
    Door {
        station: "도봉산",
        at: [5998.59, -13655.8],
        yaw: 1.71,
        spots: &[
            (Trough, -3.8, 3.2, Look::Out),
            (Metro(Extra::Cycles(5)), 14., 1.1, Look::Out),
            (Metro(Extra::Stall), 6.3, 8.8, Look::Out),
            (Bin(OLIVE), 3., 8.6, Look::Out),
        ],
    },
];

/// A dark street bin with a slot below its round top, 0.55 m wide and 1.25 m
/// high, est. (#27055).
pub(super) fn bin(f: &mut Form, near: bool, dome: u32) {
    let dark = 0x3b3f40;
    f.block(MATTE, dark, [0., 0.46 - FOOT / 2., 0.], [0.55, 0.92 + FOOT, 0.45], if near { 0.012 } else { 0. });
    f.block(GLOSSY, dome, [0., 0.94, 0.], [0.57, 0.04, 0.47], 0.);
    // Three steps make the round top.
    for (y, w) in [(1.03, 0.55), (1.14, 0.47), (1.215, 0.3)].into_iter().take(if near { 3 } else { 2 }) {
        f.block(GLOSSY, dome, [0., y, 0.], [w, if w > 0.5 { 0.14 } else { 0.08 }, 0.45], 0.);
    }
    f.block(MATTE, 0x141516, [0., 1.03, 0.226], [0.36, 0.08, 0.006], 0.);
}

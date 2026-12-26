//! src/scene/stations/bundang.ts
use super::fitout::{Across, Between, COLUMNS, Columns, FIT, Fit, Inlay, Lamp, Median, Pairs, Shaft, Stripe};
use crate::scene::platform_finish::Wall;

// Suin–Bundang platforms below ground, one row per station.
// docs/seoul-bundang-platforms.md lists the photographs. The railway fitted
// the same screens everywhere: pale enamel leaning out to a lit joint in the
// ceiling, yellow pads at the doors and an amber stripe over them. Most of the
// platforms from Seolleung to Migeum also have a yellow line along the doors. Walls,
// columns and floors belong to the individual stations. Sizes are estimates.
const AMBER: u32 = 0xe3a22b;
const SLATE: u32 = 0x605f62;
// Pale green round the stairs from Sanggal to Maetan-Gwonseon.
const MINT: u32 = 0xa9c79f;
const BASE: Fit = Fit {
    floor: 0xc6c2ba,
    pads: true,
    pad: 0xf2dcee,
    level: 1.88,
    wall: 0xe2e1dc,
    panel: [1.5, 0.75],
    joint: Some(0x6f7072),
    skirt: 0.16,
    roof: 3.24,
    ceiling: 0xdbdbd8,
    lining: Some(0xe0e3e4),
    row: true,
    lights: &[(2.5, Lamp::Cross, 2.4), (-1.3, Lamp::Cross, 4.8)],
    wells: Some(16.),
    bench: Some([0x9a5a34, 0x55585b]),
    pairs: Some(Pairs::Plain),
    shops: true,
    ..FIT
};
// White enamelled columns about 1.2 m across from Singal to Suwon.
const WHITE: Columns = Columns { r: 0.6, pitch: 8.4, color: 0xe8e8e4, u: 3.15, base: 0x26272a, style: Shaft::Rings, bare: true, ..COLUMNS };
const CORNICE: (f64, f64, u32) = (2.98, 0.4, 0xe2b422);
const SIGN: (f64, f64, u32) = (1.88, 0.36, AMBER);
/// Sanggal to Mangpo: the lit joint does most of the work, with a few square
/// lamps behind the columns (photographs 366, 23298, 27892, 30145 and 30148).
const SPARSE: &[(f64, Lamp, f64)] = &[(-1.2, Lamp::Panel, 4.8)];
const SUWON: Fit = Fit {
    wall: 0xe6e5e1,
    dado: Some((1.28, SLATE)),
    joint: Some(0x77787a),
    columns: Some(WHITE),
    lights: &[(2.5, Lamp::Panel, 2.6), (-1.2, Lamp::Panel, 5.2)],
    ..BASE
};
const SUIN: Fit = Fit {
    floor: 0xd0cec9,
    slate: Some(0x6a6e71),
    upright: true,
    inlay: Some((Inlay::Lines, 0x5e6164)),
    wall: 0xdfe0de,
    dado: Some((0.52, 0xa9a6a1)),
    panel: [1.8, 0.8],
    lights: &[(2.2, Lamp::Panel, 2.2), (3.6, Lamp::Panel, 2.2)],
    ..BASE
};
// Unpainted concrete between the tracks, one bay to each 3.4 m of platform.
const SLAB: Median = Median { form: Between::Slab, length: 1.15, pitch: 3.4, color: 0xb9beb9 };
const SHAFT: Median = Median { form: Between::Round, ..SLAB };
pub fn bundang(code: &str) -> Option<Fit> {
    Some(match code {
        // Seoul Forest: tall grey enamel below, shallow courses above.
        "K211" => Fit { wall: 0xc4c9cc, panel: [1.25, 0.82], floor: 0xbab7b0, ..BASE },
        "K212" => Fit { vents: Some((0.36, 0x7f8482)), wall: 0xd6dad4, panel: [1.5, 0.62], floor: 0xc5b9ac, joint: Some(0x9a9f9b), ..BASE },
        // Gangnam-gu Office: speckled granite on the walls and the wide columns, dark
        // bars in the floor.
        "K213" => Fit {
            wings: [0.75, 0.9],
            veins: true,
            grain: true,
            wall: 0xb0b1b3,
            panel: [1.2, 0.6],
            joint: Some(0xa2a09c),
            floor: 0xb8b4ae,
            inlay: Some((Inlay::Bars, 0x5a5957)),
            crossing: Some((0.4, 0xc08d78)),
            lights: &[(2.5, Lamp::Panel, 4.2), (-1.3, Lamp::Panel, 4.2)],
            columns: Some(Columns { color: 0x98938a, ..WHITE }),
            ..BASE
        },
        // Seonjeongneung: speckled granite, a dark slab spreading behind each board,
        // amber and slate floor squares.
        "K214" => Fit {
            wings: [0.75, 0.9],
            grain: true,
            wall: 0xb0b1b3,
            panel: [1.2, 0.6],
            joint: Some(0x86837f),
            flare: Some(0x34383d),
            floor: 0xb6ada2,
            inlay: Some((Inlay::Rows, 0x2c2a29)),
            crossing: Some((0.45, 0xb8876c)),
            lights: &[(2.5, Lamp::Panel, 3.), (-1.3, Lamp::Panel, 6.)],
            ..BASE
        },
        // Seolleung: granite cut by an amber and a green line, green columns and
        // dark slabs along the floor. In July 2026 the ceiling was open for works;
        // the finished ceiling of 2025 is shown.
        "K215" => Fit { behind: true, pads: false, median: Some(SLAB), pairs: Some(Pairs::Back),
            grain: true,
            dado: Some((0.78, 0x9f958e)),
            wall: 0xb0b0b2,
            panel: [1.2, 0.6],
            joint: Some(0x8d887f),
            bands: &[SIGN, (2.1, 0.07, 0x3f8f55)],
            floor: 0xa99f92,
            inlay: Some((Inlay::Planks, 0x3d3c3d)),
            lights: &[(2.4, Lamp::Cross, 2.4), (-1.3, Lamp::Cross, 4.8)],
            columns: Some(Columns { r: 0.55, color: 0x5c8a45, base: 0x5b5e5c, ..WHITE }),
            ..BASE
        },
        // Hanti: rough granite, red square columns and a floor in three tones.
        "K216" => Fit { behind: true, pads: false, stems: true, median: Some(SLAB),
            grain: true,
            wall: 0xa9a8a8,
            panel: [1.2, 0.5],
            joint: Some(0x716d66),
            bands: &[SIGN],
            pairs: Some(Pairs::Back),
            floor: 0xc4beb4,
            inlay: Some((Inlay::Frames, 0x4a4a4c)),
            columns: Some(Columns { square: true, r: 0.46, color: 0xa02c2a, style: Shaft::Plain, base: 0x3d3b3c, ..WHITE }),
            ..BASE
        },
        // Dogok: one island with yellow columns, an orange ring on each.
        "K217" => Fit {
            behind: true,
            pads: false,
            wall: 0xb9b5aa,
            floor: 0xc8c5bc,
            inlay: Some((Inlay::Bands, 0x57565a)),
            plinth: Some(0x2c2b2d),
            lights: &[(2.2, Lamp::Along, 1.5)],
            crossing: Some((0.3, 0xd9b24a)),
            columns: Some(Columns { bare: false, r: 0.8, pitch: 9.6, color: 0xc19a3e, ring: Some((2.05, 0.2, 0xc9632f)), base: 0x2a2a28, ..WHITE }),
            ..BASE
        },
        // Guryong: grey granite cut by black uprights, an amber strip at the signs.
        "K218" => Fit { median: Some(SLAB), pairs: Some(Pairs::Back),
            escape: true,
            grain: true,
            wall: 0xb2b4b7,
            panel: [0.8, 0.9],
            joint: Some(0x7f7d77),
            strips: Some([0.3, 8.]),
            bands: &[SIGN],
            floor: 0xc3beb3,
            ..BASE
        },
        "K219" => Fit { median: Some(SLAB), pairs: Some(Pairs::Back), dado: Some((0.42, 0xa9a7a2)), wall: 0xe4e2dd, panel: [1.2, 0.62], bands: &[SIGN], floor: 0xc3beb4, ..BASE },
        "K220" => Fit { behind: true, median: Some(SLAB),
            pairs: Some(Pairs::Back),
            wall: 0xe4e4df,
            dado: Some((1.68, 0xcdc3a2)),
            panel: [1.2, 0.62],
            bands: &[SIGN],
            floor: 0xc8c3b9,
            ..BASE
        },
        // Suseo: small cream tiles with blue courses, diagonal dark bars on the floor.
        "K221" => Fit { median: Some(SLAB),
            tile: Some(Wall::Square),
            wall: 0xe6dfc8,
            arcs: true,
            bands: &[CORNICE],
            floor: 0xcbc6be,
            inlay: Some((Inlay::Chevron, 0x4b4d50)),
            lights: &[(2.5, Lamp::Along, 1.5), (-1.4, Lamp::Along, 3.6)],
            columns: Some(Columns {
                r: 0.5,
                pitch: 8.4,
                u: 3.15,
                color: 0xe6e1d2,
                base: 0x23497a,
                hoops: &[(0.54, 0.8, 0x3f86bb)],
                style: Shaft::Tiled,
                bare: true,
                ..COLUMNS
            }),
            ..BASE
        },
        // Bokjeong: one island with coral columns ringed by timber seats.
        "K222" => Fit {
            red: true,
            pads: false,
            wall: 0xd8cfc2,
            floor: 0xc9bdb0,
            inlay: Some((Inlay::Squares, 0x8d857b)),
            lights: &[(2.4, Lamp::Along, 1.35)],
            columns: Some(Columns { bare: false, r: 0.8, pitch: 9.6, color: 0xa84a42, seat: Some(0x8a5a35), base: 0x7d2f2b, ..WHITE }),
            ..BASE
        },
        // Gachon Univ.: straw tiles crossed by white courses, three greys on the floor.
        "K223" => Fit { median: Some(SLAB),
            tile: Some(Wall::Square),
            wall: 0xdfc089,
            bands: &[CORNICE, (2.44, 0.3, 0xecebe3), (1.18, 0.3, 0xecebe3)],
            stripe: Some(Stripe { width: 0.3, pitch: 3.2, color: 0xecebe3, caps: [0xecebe3; 2] }),
            floor: 0xcbc7bc,
            inlay: Some((Inlay::Weave, 0x8b8a86)),
            ..BASE
        },
        // Taepyeong: herringbone brick. Yatap: plain courses under an amber cornice.
        "K224" => Fit { guide: true, median: Some(SLAB),
            tile: Some(Wall::Herringbone),
            wall: 0x7c4436,
            dado: Some((0.6, 0x9d988f)),
            // Large granite slabs beside the stairs and paler staves (#561).
            core: Some(0xaea89d),
            floor: 0xccc3b7,
            inlay: Some((Inlay::Staves, 0x9f9d98)),
            // 561, 4233, 30460, 32722, 40018.
            lights: &[(2.3, Lamp::Along, 1.8), (-1.2, Lamp::Along, 1.8)],
            ..BASE
        },
        "K225" => {
            Fit { red: true, pads: false, median: Some(SLAB), wall: 0xe3e0db, panel: [1.5, 0.72], floor: 0xc7bbad, inlay: Some((Inlay::Hoops, 0x8f918b)), lights: &[(2.4, Lamp::Along, 1.5), (-1.2, Lamp::Along, 3.)], ..BASE }
        }
        "K226" => Fit { red: true, pads: false, guide: true, median: Some(SLAB),
            tile: Some(Wall::Brick),
            // Dark brick, a third as bright as the floor, and cream tiles at the stairs (#562).
            wall: 0x6a4845,
            core: Some(0xc4c1ae),
            arches: Some(0x5f3c38),
            bands: &[CORNICE],
            floor: 0xc9c6be,
            inlay: Some((Inlay::Checker, 0x5f6665)),
            lights: &[(2.4, Lamp::Along, 1.8), (-1.2, Lamp::Along, 3.6)],
            ..BASE
        },
        // Imae: narrow cream stripes with brown caps on grey tile, white columns.
        "K227" => Fit { pads: false, behind: true, median: Some(SLAB),
            pairs: Some(Pairs::Back),
            wall: 0xb3b9c1,
            panel: [1.05, 0.8],
            stripe: Some(Stripe { width: 0.36, pitch: 1.05, color: 0xe2dcca, caps: [0x4b4844, 0x8c867b] }),
            bands: &[(1.88, 0.36, 0xdfc940)],
            floor: 0xbcb0a5,
            columns: Some(Columns { r: 0.46, color: 0xe6e4df, ..WHITE }),
            ..BASE
        },
        // Seohyeon: stepped brown tiles round the boards, one row of tiled columns and
        // two rows of tubes along a white ceiling (photographs 4755, 6020, 28704 and
        // 33977). Photograph 18822, without ceiling panels, was taken during works.
        "K228" => Fit { behind: true, pads: false, median: Some(SLAB),
            pairs: Some(Pairs::Back),
            steps: true,
            tile: Some(Wall::Square),
            wall: 0xddd5c8,
            bands: &[CORNICE],
            floor: 0xb9aa9a,
            inlay: Some((Inlay::Grid, 0x7d7d7c)),
            crossing: Some((0.5, 0xcf9f4e)),
            lights: &[(2.2, Lamp::Along, 2.4), (-1.5, Lamp::Along, 1.25)],
            columns: Some(Columns {
                r: 0.52,
                color: 0xe2ddd0,
                hoops: &[(0.5, 0.26, 0xa9683c), (2.86, 0.24, 0xbd8a4c)],
                style: Shaft::Tiled,
                base: 0x9a9c9b,
                ..WHITE
            }),
            ..BASE
        },
        // Sunae: white tiles with two sky blue courses under an amber cornice. Clay
        // strips in rose, brown and cream cover the columns.
        "K229" => Fit { pads: false, guide: true, median: Some(SLAB),
            tile: Some(Wall::Upright),
            wall: 0xe4e2da,
            bands: &[CORNICE, (2.37, 0.2, 0x67a5c8), (1.08, 0.22, 0x67a5c8)],
            floor: 0xbdb2a8,
            columns: Some(Columns { r: 0.55, color: 0xa67960, style: Shaft::Clay, base: 0xa9acad, ..WHITE }),
            ..BASE
        },
        // Jeongja and Migeum: cream tiles, dark squares and square tiled posts at
        // Jeongja, an amber cornice with the route over the name boards.
        "K230" => Fit { median: Some(SLAB),
            tile: Some(Wall::Square),
            wall: 0xdcd6c0,
            bands: &[CORNICE, (2.27, 0.1, 0x86a878), (1.6, 0.1, 0x86a878)],
            floor: 0xc3beb7,
            inlay: Some((Inlay::Blocks, 0x47484a)),
            crossing: Some((0.6, 0xdcae78)),
            lights: &[(2.3, Lamp::Cross, 1.8), (-1.2, Lamp::Cross, 3.6)],
            columns: Some(Columns { square: true, r: 0.5, u: 3.6, color: 0xdcd6c0, base: 0x5c5b58, style: Shaft::Tiled, ..WHITE }),
            ..BASE
        },
        "K231" => Fit { red: true, smoke: true, pads: false, guide: true, median: Some(SLAB),
            tile: Some(Wall::Square),
            wall: 0xe3dfcf,
            wave: true,
            crossing: Some((0.3, 0xc79a72)),
            bands: &[CORNICE],
            floor: 0xc8c3b7,
            lights: &[(2.4, Lamp::Along, 1.8), (-1.4, Lamp::Along, 3.6)],
            ..BASE
        },
        // Ori: two islands with lilac tiled columns and lime rings. Trains use the
        // middle pair, with columns and round plates between them. The outer walls
        // have lime tiles over a sky blue foot (photographs 2063, 23412 and 25440).
        "K232" => Fit {
            median: Some(SLAB),
            wall: 0xc9cf9c,
            floor: 0xc9bdae,
            lights: &[(1.24, Lamp::Along, 1.9)],
            border: Some((1.5, 2.2, 0xd79a55)),
            across: Some(Across { wall: 0xd3d8ab, foot: (1., 0x6ea3cf), bands: &[(1.06, 0.1, 0x7a2340), (1.26, 0.1, 0x7a2340), (2.98, 0.34, 0xe2c02e)] }),
            columns: Some(Columns {
                bare: false,
                r: 0.6,
                pitch: 9.6,
                color: 0xcdb0ba,
                hoops: &[(0.62, 0.2, 0xb5c777), (2.72, 0.24, 0xb5c777)],
                base: 0x9a9b9b,
                style: Shaft::Tiled,
                ..WHITE
            }),
            ..BASE
        },
        // Bojeong: grey panels below pale ones with light joints, ochre ones only
        // round the stairs (photographs 949, 3505, 28707 and 28808).
        "K234" => Fit {
            wall: 0xd9d8cf,
            joint: Some(0xcdd8dc),
            dado: Some((1.05, 0x82817c)),
            core_dado: Some((1.4, 0xa28052)),
            panel: [1.5, 0.8],
            floor: 0xb9b9af,
            ..BASE
        },
        // Guseong: white columns with a dark foot, plain ochre ones at the stairs
        // (photographs 20188, 28809 and 30159).
        "K235" => Fit {
            smoke: true,
            wall: 0xa3a19c,
            panel: [1.2, 0.62],
            joint: Some(0x858480),
            dado: Some((1.18, 0x77767a)),
            floor: 0xb9b8b0,
            core: Some(0xcbc8b6),
            core_dado: Some((1.3, 0xa07c4c)),
            columns: Some(Columns { exit: Some(0xc3a660), base: 0x747267, ring: Some((0.52, 0.76, 0x8b8a84)), ..WHITE }),
            ..BASE
        },
        // Singal: a plain pale floor and light joints (photographs 950, 951, 30156).
        "K236" => Fit {
            smoke: true,
            wall: 0xd6d7cd,
            joint: Some(0xcdd8dc),
            dado: Some((0.95, 0x8b897b)),
            core_dado: Some((1.1, 0x857d68)),
            panel: [1.4, 0.72],
            floor: 0xb7b7ae,
            lights: &[(2.5, Lamp::Panel, 2.8), (-1.2, Lamp::Panel, 5.6)],
            ..BASE
        },
        // Giheung: olive panels at the foot of the walls, two islands.
        "K237" => Fit {
            wall: 0xd6dacf,
            dado: Some((1.08, 0x8d8c45)),
            floor: 0xb5b4ab,
            lights: &[(2.2, Lamp::Cross, 2.4)],
            columns: Some(Columns { pitch: 9.6, ring: Some((0.62, 0.96, 0x96978c)), ..WHITE }),
            ..BASE
        },
        "K238" => Fit { smoke: true, median: Some(SHAFT), wall: 0xe3e3de, core: Some(MINT), dado: Some((1.28, 0x8a8c8e)), floor: 0xb5aeab, lights: SPARSE, columns: Some(WHITE), ..BASE },
        "K239" => Fit { median: Some(SHAFT), wall: 0xdee2d9, core: Some(MINT), dado: Some((1.18, 0x555d5a)), floor: 0xc3bcb2, lights: SPARSE, columns: Some(WHITE), ..BASE },
        "K240" => Fit { median: Some(SHAFT), wall: 0xdfe0d9, dado: Some((1.28, SLATE)), floor: 0xafb2ae, lights: SPARSE, columns: Some(WHITE), ..BASE },
        // Mangpo: light blue panels and columns round the stairs (photographs 4623, 6021 and 366).
        "K241" => Fit {
            floor: 0xb7b5b2,
            lights: &[(2.4, Lamp::Panel, 4.8)],
            core: Some(0x9fbcc6),
            columns: Some(Columns { bare: false, pitch: 9.6, exit: Some(0x86adb8), ..WHITE }),
            ..SUWON
        },
        "K242" => Fit { smoke: true, median: Some(SHAFT), floor: 0xbcb8b2, core: Some(MINT), columns: Some(Columns { exit: Some(0x9ac08d), ..WHITE }), ..SUWON },
        "K243" => Fit { median: Some(SHAFT), floor: 0xc3beb6, ..SUWON },
        // Maegyo and Suwon have orange and rose panels round the stairs.
        "K244" => Fit { smoke: true, median: Some(SHAFT), floor: 0xb4b3af, dado: Some((1.28, 0x6a6668)), core: Some(0xcf8a50), ..SUWON },
        "K245" => {
            Fit { median: Some(SHAFT), wall: 0xe1dcd7, core: Some(0xd8bdb9), floor: 0xc0bab2, dado: Some((1.28, 0x6a6668)), columns: Some(Columns { pitch: 9.6, ..WHITE }), ..SUWON }
        }
        "K246" => Fit {
            wings: [0.9, 1.05],
            smoke: true,
            upright: true,
            floor: 0xc5beb4,
            lights: &[(2.2, Lamp::Panel, 2.6)],
            bench: Some([0x7d4a34, 0xd6d4ce]),
            columns: Some(Columns { pitch: 9.6, color: 0x737a88, other: Some(0xe8e8e4), ..WHITE }),
            ..SUWON
        },
        // Omokcheon: a low mid-grey foot and a short grey course behind each board
        // (photographs 370, 100 and 42899).
        "K247" => Fit {
            wings: [0.9, 1.05],
            upright: true,
            floor: 0xc8c1b9,
            dado: Some((0.82, 0x83817d)),
            tab: Some((3., 0.2, 0x8f8f90)),
            columns: None,
            ..SUWON
        },
        // The Incheon end of 2016: pale panels over a granite foot, slate slabs at
        // the doors and slate courses across the floor.
        "K269" => Fit { smoke: true, guide: true, dado: Some((0.74, 0x838281)), columns: Some(Columns { base: 0x8a8b8c, ..WHITE }), ..SUIN },
        // Sungui and Sinpo: four curved stone ribs in one bay of the wall, blue glass
        // between them at Sinpo (photographs 3036, 30119, 382 and 25260).
        "K270" => Fit { ribs: Some((0x9a9b99, 0x82868a)), ..SUIN },
        "K271" => Fit { wings: [0.75, 0.9], ribs: Some((0x9a9b99, 0x5f9cc0)), ..SUIN },
        // Incheon: brick arches along the middle of the island, and a dark line in
        // the floor along the panels round the stairs (383).
        "K272" => Fit {
            wings: [0.75, 0.9],
            trim: Some(0x55565a),
            upright: false,
            arcade: true,
            lights: &[(2.2, Lamp::Panel, 2.2)],
            columns: Some(Columns { r: 0.72, pitch: 12., color: 0xddd6d3, base: 0x5a5452, ..WHITE }),
            ..SUIN
        },
        _ => return None,
    })
}

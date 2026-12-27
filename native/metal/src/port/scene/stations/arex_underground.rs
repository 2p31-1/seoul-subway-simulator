//! src/scene/stations/arex-underground.ts
use super::fitout::{COLUMNS, Columns, FIT, Fit, Form, Inlay, Lamp, Shaft};
use crate::material::WEB_LOOK;

// Airport railway platforms below ground. docs/seoul-arex-underground.md
// lists the photographs. Gimpo Int'l Airport shares its island with Line 9
// and stays in gimpo-transfer.ts.
const STEEL: Option<u32> = Some(0x9a9ea2);
pub fn arex_underground(code: &str) -> Option<Fit> {
    Some(match code {
        // Seoul Station: slate floor, one light over the doors, and broad
        // grey columns with fine upright grooves. Photos 24980, 26714 and 27788.
        "A01" => Fit {
            floor: 0x5c5954,
            wall: 0x8f9496,
            panel: [1.2, 0.9],
            bond: true,
            skirt: 0.12,
            roof: 3.35,
            ceiling: 0x9d9e9d,
            lining: STEEL,
            row: true,
            pads: true,
            lights: &[(2.7, Lamp::Cross, 3.6)],
            wells: Some(14.),
            columns: Some(Columns { r: 1.12, pitch: 8.4, color: 0xbfc1bf, style: Shaft::Fluted, ..COLUMNS }),
            ..FIT
        },
        // Gongdeok: walls of dark and light stone strips, ribbed white columns.
        "A02" => Fit {
            floor: 0x706c64,
            wall: 0xa3a5a4,
            second: Some(0x5a5d60),
            panel: [0.62, 3.4],
            skirt: 0.1,
            roof: 3.35,
            ceiling: 0xbdbebc,
            lining: STEEL,
            row: true,
            pads: true,
            lights: &[(1.75, Lamp::Along, 3.), (3., Lamp::Along, 3.), (-1.2, Lamp::Along, 5.4)],
            wells: Some(16.),
            columns: Some(Columns { r: 1., pitch: 9.6, color: 0xcfd1cf, u: 3.9, style: Shaft::Fluted, ..COLUMNS }),
            cubes: true,
            ..FIT
        },
        // Hongik Univ.: grey stone from wall to floor, tube pairs along the track.
        // Photos 29383, 4415 and 3072.
        "A03" => Fit {
            floor: 0x68645f,
            wall: 0x64676a,
            panel: [1.8, 0.9],
            bond: true,
            joint: Some(0x424547),
            skirt: 0.1,
            roof: 3.3,
            ceiling: 0x9b9a97,
            lining: STEEL,
            row: true,
            pads: true,
            lights: &[(1.9, Lamp::Along, 2.7), (3.5, Lamp::Along, 2.7), (-1.3, Lamp::Along, 2.7)],
            wells: Some(16.),
            ..FIT
        },
        // Digital Media City: dark slate floor, thick ribbed columns, beige-grey
        // stone and a lit cove along the columns. Photo 24642.
        "A04" => Fit {
            machine: true,
            soffit: true,
            floor: 0x5b5954,
            wall: 0xa6a29a,
            panel: [1.8, 0.9],
            skirt: 0.12,
            roof: 3.35,
            ceiling: 0xc0c0bd,
            lining: STEEL,
            row: true,
            pads: true,
            lights: &[(2.6, Lamp::Cross, 2.7), (3.4, Lamp::Line, 1.)],
            wells: Some(14.),
            columns: Some(Columns { r: 0.9, pitch: 9.6, color: 0xc4c1b9, style: Shaft::Fluted, ..COLUMNS }),
            ..FIT
        },
        // Magongnaru: beige panels rounded into the ceiling, charcoal hoops.
        "A042" => Fit {
            floor: 0xcfcdc8,
            inlay: Some((Inlay::Bands, 0x6b6c6e)),
            wall: 0xd3ccc1,
            panel: [1.8, 1.15],
            skirt: 0.14,
            roof: 3.35,
            ceiling: 0xcfd0d0,
            form: Some(Form::Round),
            lining: Some(0x84878c),
            row: true,
            // No guide line along the platform (#972, #6408).
            pads: true,
            lights: &[(1.75, Lamp::Spot, 2.4), (2.7, Lamp::Panel, 4.8)],
            wells: Some(16.),
            ..FIT
        },
        // Cargo Terminal: a lit cove above a fluted band, stone seats.
        "A09" => Fit {
            pads: true,
            floor: 0xaca59f,
            inlay: Some((Inlay::Bands, 0x5f6062)),
            wall: 0xc3c4c3,
            panel: [2.4, 0.78],
            skirt: 0.1,
            roof: 3.4,
            ceiling: 0xd2d3d2,
            form: Some(Form::Arch),
            lining: Some(0xaeb1b3),
            row: true,
            lights: &[(1.75, Lamp::Spot, 1.8), (2.8, Lamp::Spot, 3.6)],
            wells: Some(16.),
            cubes: true,
            ..FIT
        },
        // Terminal 1: tall room, air drums cased in steel, polished pale floor.
        "A10" => Fit {
            floor: 0xb8b4aa,
            wall: 0x8b8d8a,
            panel: [2.4, 1.2],
            skirt: 0.1,
            roof: 5.25,
            ceiling: 0x9c9a94,
            form: Some(Form::Hall),
            lining: Some(0x9da1a4),
            lights: &[(2.05, Lamp::Spot, 2.7)],
            wells: Some(14.),
            columns: Some(Columns { r: 0.7, pitch: 12., color: 0xbcbdba, style: Shaft::Steel, ..COLUMNS }),
            cubes: true,
            ..FIT
        },
        // Terminal 2: white tiled columns under short crosswise lights.
        "A11" => Fit {
            pads: true,
            floor: 0xbab7b1,
            wall: 0xdadad6,
            panel: [1.8, 0.9],
            bond: true,
            skirt: 0.12,
            roof: 3.4,
            ceiling: 0xc9cbca,
            // Brushed steel, two even rows of narrow tubes and a foot in the colour
            // of the floor (526).
            lining: if WEB_LOOK { Some(0xb4b7b9) } else { Some(0x8f9396) },
            lights: if WEB_LOOK { &[(2., Lamp::Cross, 1.8), (3.3, Lamp::Cross, 3.6)] } else { &[(2., Lamp::Cross, 1.8), (3.7, Lamp::Cross, 1.8)] },
            wells: Some(14.),
            columns: Some(Columns {
                r: 0.72,
                pitch: 10.8,
                color: 0xe6e6e3,
                style: Shaft::Rings,
                base: if WEB_LOOK { COLUMNS.base } else { 0xa5a39c },
                ..COLUMNS
            }),
            ..FIT
        },
        _ => return None,
    })
}

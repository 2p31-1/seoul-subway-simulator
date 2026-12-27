//! src/scene/stations/shinbundang.ts
use crate::material::WEB_LOOK;
use super::fitout::{Between, COLUMNS, Columns, FIT, Fit, Inlay, Lamp, Median, Shaft};

// Shinbundang platforms below ground. docs/seoul-shinbundang-platforms.md
// lists the photographs. White enamel panels, thick round columns and polished
// pale granite are common to the line. The 2011 stations between Gangnam and
// Jeongja have dark bars in the floor. Sizes are estimated from the doors.
const YELLOW: u32 = 0xd9a51c;
/// Panels at the stairs of the two stations of 2022 (photographs 24110 and 31965).
const AMBER: u32 = 0xe0921f;
// Smoke glass before the stairs: photographs 119, 6425, 6779, 34177 and 41845.
// Guide lines to the stairs: 6435, 6779, 6788 and 30730.
/// Pairs of tubes end to end over the wide aisle behind the columns.
const PAIRED: &[(f64, Lamp, f64)] = &[(1.35, Lamp::Spot, 1.6), (5.05, Lamp::Cross, 3.6), (6.3, Lamp::Cross, 3.6)];
/// The southern stations have one row on each side of the columns.
const SPLIT: &[(f64, Lamp, f64)] = &[(1.35, Lamp::Spot, 1.6), (2.35, Lamp::Cross, 2.4), (5.6, Lamp::Cross, 2.4)];
const BASE: Fit = Fit {
    floor: 0xb9b4ae,
    pads: true,
    pad: 0xe9cdf0,
    wall: 0xe9e9e6,
    panel: [1.2, 0.62],
    // Hardly darker than the enamel south of Jeongja (584, 586, 3592), grey before it (3854, 2883).
    joint: Some(if WEB_LOOK { 0x85868a } else { 0xe4e5e6 }),
    skirt: 0.16,
    roof: 3.24,
    ceiling: 0xe2e3e2,
    lining: Some(0xecedec),
    lights: &[(1.35, Lamp::Spot, 1.6), (2.45, Lamp::Cross, 2.4), (-1.3, Lamp::Cross, 4.8)],
    wells: Some(16.),
    bench: Some([0xc6a983, 0xa9aaa8]),
    // Close rows of deep columns between the tracks, seen from the cab.
    median: Some(Median { form: Between::Slab, length: 1., pitch: 3., color: 0x8f8b80 }),
    ..FIT
};
/// Bare concrete closes the space above the doors (cab video, 276 to 1119 s).
const EARLY: Fit = Fit { joint: Some(if WEB_LOOK { 0x85868a } else { 0xbfc0c2 }), inlay: Some((Inlay::Long, 0x5b5c5e)), shell: Some(0x8a877f), bench: Some([0xd9d5ca, 0xc6c3ba]), ..BASE };
const SOUTHERN: Fit = Fit { inlay: Some((Inlay::Long, 0x6b6c6d)), lights: SPLIT, ..BASE };
const THICK: Columns = Columns { r: 0.64, pitch: 9.6, color: 0xe6e6e3, u: 3.3, base: 0x9a9b9b, style: Shaft::Rings, bare: true, ..COLUMNS };
pub fn shinbundang(code: &str) -> Option<Fit> {
    Some(match code {
        // Sinsa and Sinnonhyeon opened in 2022, with columns only near the stairs.
        "D04" => Fit { columns: Some(Columns { pitch: 19.2, ..THICK }), ..BASE },
        // One wide island at Nonhyeon. Broad white columns stand in two rows with a
        // line of benches between them (photographs 7472, 25023 and 41848). Photographs 7472 and
        // 24422 show a broad way between them and the doors. The island here is narrower than the
        // real one seems to be, so the rows stand closer and the shafts are those of the line.
        "D05" => Fit {
            smoke: true,
            lights: &[(1.35, Lamp::Spot, 1.6), (2.5, Lamp::Cross, 2.4)],
            columns: Some(Columns { pitch: 8.4, twin: Some(2.), ..THICK }),
            exit_corner: Some(AMBER),
            ..BASE
        },
        // Sinnonhyeon has one wall between the tracks instead. A round
        // column by the aisle is in photograph 24423; its place is assumed.
        "D06" => Fit { smoke: true, columns: Some(Columns { sparse: true, ..THICK }), exit_corner: Some(AMBER), median: Some(Median { form: Between::Wall, length: 0., pitch: 0., color: 0x8f8b80 }), ..BASE },
        "D07" => Fit { lights: PAIRED, columns: Some(THICK), ..EARLY },
        "D08" => Fit { lights: PAIRED, columns: Some(THICK), ..EARLY },
        // Wall reliefs of plum trees between the magenta name panels.
        "D09" => Fit { lights: PAIRED, columns: Some(Columns { exit: Some(YELLOW), ..THICK }), forest: true, ..EARLY },
        "D10" => Fit { smoke: true, lights: PAIRED, blind: Some((14., 0x8a877f, false)), columns: Some(Columns { exit: Some(YELLOW), ..THICK }), ..EARLY },
        "D11" => Fit { lights: PAIRED, columns: Some(THICK), ..EARLY },
        // A narrow gallery in front of a long bare wall. Only the stairs have
        // columns, and those are yellow (photograph 6425).
        "D12" => Fit { smoke: true, columns: Some(Columns { exit: Some(YELLOW), sparse: true, ..THICK }), blind: Some((14., 0x8f8c80, true)), ..EARLY },
        "D13" => Fit { guide: true, inlay: Some((Inlay::Long, 0x6b6c6d)), lights: &[(1.35, Lamp::Spot, 1.6), (2.7, Lamp::Cross, 1.9), (4.4, Lamp::Cross, 1.9)], ..BASE },
        // The southern extension of 2016 marks its stairs with yellow columns.
        "D14" => Fit { columns: Some(Columns { exit: Some(YELLOW), ..THICK }), ..SOUTHERN },
        "D15" => Fit { smoke: true, guide: true, columns: Some(Columns { exit: Some(YELLOW), ..THICK }), ..SOUTHERN },
        "D16" => Fit { guide: true, columns: Some(Columns { exit: Some(YELLOW), ..THICK }), ..SOUTHERN },
        "D17" => Fit { guide: true, columns: Some(Columns { exit: Some(YELLOW), ..THICK }), ..SOUTHERN },
        "D18" => Fit { columns: Some(Columns { exit: Some(YELLOW), ..THICK }), ..BASE },
        _ => return None,
    })
}

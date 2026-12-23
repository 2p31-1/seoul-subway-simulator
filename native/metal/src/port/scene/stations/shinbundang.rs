//! src/scene/stations/shinbundang.ts
use super::fitout::{Between, COLUMNS, Columns, FIT, Fit, Inlay, Lamp, Median, Shaft};

// Shinbundang platforms below ground. docs/seoul-shinbundang-platforms.md
// lists the photographs. White enamel panels, thick round columns and polished
// pale granite are common to the line. The 2011 stations between Gangnam and
// Jeongja have dark bars in the floor. Sizes are estimated from the doors.
const YELLOW: u32 = 0xd9a51c;
const BASE: Fit = Fit {
    floor: 0xb9b4ae,
    pads: true,
    pad: 0xe9cdf0,
    wall: 0xe9e9e6,
    panel: [1.2, 0.62],
    joint: Some(0x85868a),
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
const EARLY: Fit = Fit { inlay: Some((Inlay::Long, 0x5b5c5e)), shell: Some(0x8a877f), ..BASE };
const THICK: Columns = Columns { r: 0.64, pitch: 9.6, color: 0xe6e6e3, u: 3.3, base: 0x9a9b9b, style: Shaft::Rings, bare: true, ..COLUMNS };
pub fn shinbundang(code: &str) -> Option<Fit> {
    Some(match code {
        // Sinsa and Sinnonhyeon opened in 2022, with columns only near the stairs.
        "D04" => Fit { columns: Some(Columns { pitch: 19.2, ..THICK }), ..BASE },
        // One wide island at Nonhyeon. Broad white columns stand in two rows with a
        // line of benches between them (photographs 7472, 25023 and 41848).
        "D05" => Fit {
            lights: &[(1.35, Lamp::Spot, 1.6), (2.5, Lamp::Cross, 2.4)],
            columns: Some(Columns { r: 0.7, pitch: 8.4, twin: Some(2.25), ..THICK }),
            ..BASE
        },
        // Sinnonhyeon has one wall between the tracks instead.
        "D06" => Fit { median: Some(Median { form: Between::Wall, length: 0., pitch: 0., color: 0x8f8b80 }), ..BASE },
        "D07" => Fit { columns: Some(THICK), ..EARLY },
        "D08" => Fit { columns: Some(THICK), ..EARLY },
        // Wall reliefs of plum trees between the magenta name panels.
        "D09" => Fit { columns: Some(Columns { exit: Some(YELLOW), ..THICK }), forest: true, ..EARLY },
        "D10" => Fit { blind: Some((14., 0x8a877f, false)), columns: Some(Columns { exit: Some(YELLOW), ..THICK }), ..EARLY },
        "D11" => Fit { columns: Some(THICK), ..EARLY },
        // A narrow gallery without columns in front of a long bare wall.
        "D12" => Fit { blind: Some((14., 0x8f8c80, true)), ..EARLY },
        "D13" => Fit { inlay: Some((Inlay::Long, 0x6b6c6d)), lights: &[(1.35, Lamp::Spot, 1.6), (2.7, Lamp::Cross, 1.9)], ..BASE },
        // The southern extension of 2016 marks its stairs with yellow columns.
        "D14" => Fit { columns: Some(Columns { exit: Some(YELLOW), ..THICK }), ..BASE },
        "D15" => Fit { columns: Some(Columns { exit: Some(YELLOW), ..THICK }), ..BASE },
        "D16" => Fit { columns: Some(Columns { exit: Some(YELLOW), ..THICK }), ..BASE },
        "D17" => Fit { columns: Some(Columns { exit: Some(YELLOW), ..THICK }), ..BASE },
        "D18" => Fit { columns: Some(Columns { exit: Some(YELLOW), ..THICK }), ..BASE },
        _ => return None,
    })
}

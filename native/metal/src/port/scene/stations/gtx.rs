//! src/scene/stations/gtx.ts
use super::fitout::{Between, COLUMNS, Columns, FIT, Fit, Form, Lamp, Median, Pairs, Pilaster, Shaft};
use crate::material::WEB_LOOK;

// GTX-A platforms. docs/seoul-gtx-platforms.md lists the photographs. The
// northern section of 2024 has one unbroken line of light over the doors,
// a second one along the middle of the ceiling, timber slats between it and the
// wall in front of the stairs (photographs 415, 6284, 6287, 123, 24386) and
// orange fire cabinets. The southern section shares pale stone panels, and Guseong is lined with ribbed steel.
// Its taupe wall is darker than the floor (6284, 6287, 28403), between the white of a name board
// and the dado (2864). The dull stone is a warm grey (121, 123, 24386).
const NORTH: Fit = Fit {
    floor: if WEB_LOOK { 0xcbc8c2 } else { 0xb7b4ae },
    pads: true,
    wall: if WEB_LOOK { 0xcfcac3 } else { 0xa8a49e },
    panel: [1.5, 0.74],
    joint: Some(0x4d4b49),
    skirt: 0.1,
    dado: Some((0.74, if WEB_LOOK { 0x9b9792 } else { 0x918d88 })),
    roof: 3.36,
    ceiling: 0xd9d9d6,
    lining: Some(0xeceae7),
    row: true,
    lights: &[(-2.8, Lamp::Line, 0.), (-1.2, Lamp::Cross, 4.8)],
    wells: Some(20.),
    timber: Some((0xb39877, 16.)),
    cabinet: Some(0xe06420),
    bench: Some([0x54575a, 0x3d4043]),
    ..FIT
};
const SOUTH: Fit = Fit {
    floor: 0xcac7c1,
    pads: true,
    wall: 0xd9d3c9,
    panel: [1.4, 0.74],
    joint: Some(0x5a5754),
    skirt: 0.16,
    roof: 3.3,
    ceiling: 0xdcdcd9,
    lining: Some(0xeeecea),
    lights: &[(1.45, Lamp::Spot, 2.4), (2.6, Lamp::Along, 2.4)],
    wells: Some(20.),
    bench: Some([0x8a4a2f, 0x4b4e52]),
    ..FIT
};
// Columns between the platform tracks and the passing tracks.
const MEDIAN: Option<Median> = Some(Median { form: Between::Slab, length: 1., pitch: 3.2, color: 0x8f8f8b });
/// Glowing green strip along the foot of the wall (photographs 2915, 9101, 9109).
const STRIP: &[(f64, f64, u32)] = &[(0.5, 0.05, 0x2f8f74)];
pub fn gtx(code: &str) -> Option<Fit> {
    Some(match code {
        "X101" => NORTH,
        // Kintex: the ceiling stays white almost up to the stairs (photograph 122).
        "X102" => Fit { bands: STRIP, timber: Some((0xb39877, 8.4)), ..NORTH },
        "X103" => Fit { timber: Some((if WEB_LOOK { 0x8c6147 } else { 0x8a6b55 }, 16.)), ..NORTH },
        "X105" => Fit { bands: STRIP, guide: true, ..NORTH },
        // Seoul Station: polished stone, two more rows of light over the queue.
        "X106" => Fit { floor: if WEB_LOOK { 0xc4c1ba } else { 0xbab7b0 }, timber: Some((0xa58d70, 8.4)), row: false, lights: &[(1.2, Lamp::Along, 2.4), (-2.8, Lamp::Line, 0.), (-1.2, Lamp::Cross, 2.4)], ..NORTH },
        // Suseo: one island shared by both directions, broad pale columns.
        // Yellow soles wait before the doors (video 6_cw6XyzUj0, 0 s).
        "X108" => Fit {
            feet: !WEB_LOOK,
            lights: &[(1.45, Lamp::Spot, 2.4), (2.7, Lamp::Cross, 2.4)],
            columns: Some(Columns { r: 0.62, pitch: 9.6, color: 0xdedbd4, base: 0x6a6865, style: Shaft::Rings, bare: true, ..COLUMNS }),
            ..SOUTH
        },
        // Seongnam: each platform track runs in a smooth lining of its own, and the
        // passing tracks lie out of sight (cab video SkpbnbSmwIE, 618 to 645 s).
        // The wall bends into the ceiling, with taupe pilasters (photographs 2884, 24118 and 45157).
        "X109" => Fit {
            feet: true,
            bore: Some(0xaaa499),
            form: Some(Form::Round),
            pilaster: Pilaster::Flat(0x9c8a76),
            lights: &[(1.45, Lamp::Along, 2.4), (2.6, Lamp::Along, 2.4), (-1.9, Lamp::Along, 2.4)],
            pairs: Some(Pairs::Plain),
            ..SOUTH
        },
        // Guseong: ribbed steel walls with taupe uprights and a rail near the top, over a black floor
        // (photographs 2035, 2037 and 25251).
        "X110" => {
            Fit {
                median: MEDIAN,
                floor: 0x45474a,
                wall: 0xb9bcbe,
                ribbed: true,
                strips: Some([0.36, 6.4]),
                strip_color: Some(0x8a8078),
                bands: &[(2.72, 0.1, 0xb7b0a4)],
                lights: &[(1.45, Lamp::Spot, 2.4), (2.3, Lamp::Cross, 3.2), (3.5, Lamp::Cross, 3.2)],
                ..SOUTH
            }
        }
        // Dongtan: no wall behind the platform but gates, broad columns and the lower floor
        // beside the high speed trains. dongtan.rs draws them.
        // Yellow soles wait before the doors (126, 6297, 6304, 6309).
        "X111" => Fit {
            lower: true,
            guide: true,
            feet: !WEB_LOOK,
            floor: 0xb7b5b0,
            wall: 0xbdb5ac,
            ceiling: 0xc6c5c2,
            row: true,
            lights: &[(1.45, Lamp::Spot, 4.8), (2.1, Lamp::Cross, 4.8), (3.3, Lamp::Cross, 4.8)],
            ..SOUTH
        },
        _ => return None,
    })
}

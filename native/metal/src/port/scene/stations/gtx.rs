//! src/scene/stations/gtx.ts
use super::fitout::{Between, COLUMNS, Columns, FIT, Fit, Lamp, Median, Shaft};

// GTX-A platforms. docs/seoul-gtx-platforms.md lists the photographs. The
// northern section of 2024 has one unbroken line of light over the doors,
// timber slats in front of the stairs and orange fire cabinets. The southern
// section shares pale stone panels, and Guseong is lined with ribbed steel.
const NORTH: Fit = Fit {
    floor: 0xcbc8c2,
    pads: true,
    wall: 0xcfcac3,
    panel: [1.5, 0.74],
    joint: Some(0x4d4b49),
    skirt: 0.1,
    dado: Some((0.74, 0x9b9792)),
    roof: 3.36,
    ceiling: 0xd9d9d6,
    lining: Some(0xeceae7),
    row: true,
    lights: &[(-1.2, Lamp::Cross, 4.8)],
    wells: Some(20.),
    timber: Some(0x9c6236),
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
        "X102" => Fit { bands: STRIP, ..NORTH },
        "X103" => NORTH,
        "X105" => Fit { bands: STRIP, ..NORTH },
        // Seoul Station: polished stone, two more rows of light over the queue.
        "X106" => Fit { floor: 0xc4c1ba, lights: &[(2.6, Lamp::Cross, 2.4), (-1.2, Lamp::Cross, 4.8)], ..NORTH },
        // Suseo: one island shared by both directions, broad pale columns.
        "X108" => Fit {
            lights: &[(1.45, Lamp::Spot, 2.4), (2.7, Lamp::Cross, 2.4)],
            columns: Some(Columns { r: 0.62, pitch: 9.6, color: 0xdedbd4, base: 0x6a6865, style: Shaft::Rings, bare: true, ..COLUMNS }),
            ..SOUTH
        },
        // Seongnam: each platform track runs in a smooth lining of its own, and the
        // passing tracks lie out of sight (cab video SkpbnbSmwIE, 618 to 645 s).
        "X109" => Fit { bore: Some(0xaaa499), ..SOUTH },
        // Guseong: ribbed steel walls over a black floor.
        "X110" => {
            Fit { median: MEDIAN, floor: 0x45474a, wall: 0xb9bcbe, ribbed: true, lights: &[(1.45, Lamp::Spot, 2.4), (2.6, Lamp::Cross, 2.4)], ..SOUTH }
        }
        // Dongtan: broad grey columns before the wall, with upright stripes in green,
        // pink or blue by section, and grey stone behind them.
        "X111" => Fit {
            median: MEDIAN,
            floor: 0xb7b5b0,
            wall: 0xbdb5ac,
            ceiling: 0xc6c5c2,
            row: true,
            lights: &[(1.45, Lamp::Spot, 4.8), (2.4, Lamp::Cross, 3.2)],
            columns: Some(Columns {
                r: 0.92,
                pitch: 9.6,
                u: 4.35,
                color: 0x9d948c,
                base: 0x8d8b87,
                style: Shaft::Rings,
                bare: true,
                slats: Some((1.95, 0.95, &[0x9dc05a, 0xc78fb0, 0x8fa9c4])),
                ..COLUMNS
            }),
            ..SOUTH
        },
        _ => return None,
    })
}

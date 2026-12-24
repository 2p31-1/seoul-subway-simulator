//! src/scene/stations/gyeonggang.ts
use super::fitout::{Between, COLUMNS, Columns, FIT, Fit, Form, Lamp, Median, Pairs, Pilaster, Shaft};

// Gyeonggang Line platforms below ground, opened together in 2016. All four
// have large off-white panels on a black skirt and a blue stripe over the
// doors. docs/seoul-gyeonggang-platforms.md lists the photographs. Sizes are
// estimates from the doors and the name boards.
const BASE: Fit = Fit {
    floor: 0xc4c1bb,
    pads: true,
    pad: 0xe9cdf0,
    wall: 0xe3e0d9,
    panel: [1.5, 0.74],
    joint: Some(0x55565a),
    skirt: 0.14,
    roof: 3.24,
    ceiling: 0xdcdcd9,
    shell: Some(0xaba9a3),
    lining: Some(0xe3e6e7),
    row: true,
    lights: &[(2.4, Lamp::Panel, 3.), (-1.3, Lamp::Panel, 6.)],
    wells: Some(16.),
    bench: Some([0x9a6a3e, 0x4f5255]),
    pairs: Some(Pairs::Plain),
    shops: true,
    ..FIT
};
const WHITE: Columns = Columns { r: 0.62, pitch: 9.6, color: 0xe6e4de, base: 0x9d9c98, style: Shaft::Rings, bare: true, ..COLUMNS };
pub fn gyeonggang(code: &str) -> Option<Fit> {
    Some(match code {
        // Pangyo: a grey stone course above and below the panels, and long walls
        // with narrow openings between the roads (cab video, 15 and 24 s). The guide
        // line runs along the doors (photographs 6030 and 19684).
        "K409" => Fit {
            pads: false,
            wall: 0xe2ded5,
            bands: &[(2.98, 0.5, 0x9c9a95)],
            dado: Some((0.42, 0x98958f)),
            columns: Some(Columns { color: 0xdedbd4, ..WHITE }),
            median: Some(Median { form: Between::Slab, length: 8.2, pitch: 9.6, color: 0xa8a49b }),
            ..BASE
        },
        // Seongnam: grey stone discs around broad columns, crossing lamps
        // (photographs 6902, 6904 and 6906).
        "K410" => Fit {
            floor: 0xd2d0ca,
            wall: 0xe4dfd4,
            lights: &[(2.4, Lamp::Cross, 2.4), (-1.3, Lamp::Cross, 4.8)],
            columns: Some(Columns { r: 0.72, base: 0x7f807f, disc: Some(0x77787a), ..WHITE }),
            ..BASE
        },
        // Imae: grey uprights between the bays, granite floor, a guide line along it.
        // Long concrete walls stand between the roads, with narrow openings.
        "K411" => Fit {
            pads: false,
            wall: 0xe2dfd8,
            strips: Some([0.3, 6.]),
            strip_color: Some(0x9a9ba4),
            floor: 0xbdb7af,
            median: Some(Median { form: Between::Slab, length: 7.2, pitch: 9., color: 0xa8a294 }),
            ..BASE
        },
        // Chowol: dark green mosaic at the stairs, a grey course along the foot, and
        // walls that bend into the ceiling (photograph 2147).
        "K414" => Fit {
            form: Some(Form::Round),
            pilaster: Pilaster::None,
            wall: 0xe6e5e1,
            dado: Some((0.62, 0x9d9a98)),
            floor: 0xb4b3b0,
            columns: Some(Columns { exit: Some(0x4d6655), mosaic: true, ..WHITE }),
            ..BASE
        },
        _ => return None,
    })
}

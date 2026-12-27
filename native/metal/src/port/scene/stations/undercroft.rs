//! `src/scene/stations/undercroft.ts`.
use super::over_halls::{HallLook, hall_look};
use crate::course::{Course, Platform};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, P3};

// Where the concourse crosses the platforms the canopy gives way to its slab
// on stout piers. Haengsin (photographs 29995, 18815 and 26583) and Baengma
// (353) have a ribbed ceiling, Deokso (18819) and Donong (25606) a flat white
// one, and Goksan (393) bare concrete. The lengths are estimates.
struct Croft {
    reach: f64,
    /// Colour of a flat ceiling in place of the ribs.
    flat: Option<u32>,
    pier: u32,
    size: f64,
    /// Distance of the two rows of piers from the middle, or 0 for one row.
    row: f64,
    round: bool,
    band: Option<u32>,
    /// Colour above the ribs.
    dark: u32,
    /// Pitch of small closed coffers of pressed metal.
    cell: Option<f64>,
}
const TILED: Croft = Croft {
    reach: 21.,
    flat: None,
    pier: 0xd8d0c2,
    size: 0.9,
    row: 1.75,
    round: false,
    band: None,
    dark: 0x9b968c,
    cell: None,
};
fn croft(c: &Course, st: &Platform) -> Option<Croft> {
    let single = Croft { row: 0., ..TILED };
    Some(match &*st.stop.code {
        _ if !c.line.code.starts_with("Kc") => return None,
        "K320" => TILED,
        "K324" => Croft {
            reach: 23.,
            pier: 0xd9d8d0,
            size: 1.04,
            round: true,
            cell: Some(0.6),
            ..single
        },
        "K126" => Croft {
            reach: 25.,
            flat: Some(0xd9d5ca),
            pier: 0xeceded,
            size: 0.86,
            round: true,
            band: Some(0x2f5f86),
            ..single
        },
        "K124" => Croft {
            reach: 24.,
            flat: Some(0xdedcd2),
            pier: 0xe6e3d8,
            ..single
        },
        "K323" => Croft {
            reach: 14.,
            flat: Some(0x9d978c),
            pier: 0xdcdad2,
            // Two piers stand either side of the escalators (5774).
            size: 0.78,
            row: 1.62,
            ..single
        },
        _ => return None,
    })
}
/// Reach of the slab on either side of the stairs, or 0.
pub fn undercroft(c: &Course, st: &Platform) -> f64 {
    croft(c, st).map_or(0., |croft| croft.reach)
}
const UNDER: f64 = 5.02;
const DECK: f64 = 6.46;
const JOINT: u32 = 0xb9b1a4;

#[allow(clippy::too_many_arguments)]
pub fn croft_bay(b: &Batch, st: &Platform, from: f64, to: f64, left: f64, right: f64, f: f64) {
    let Croft {
        flat,
        pier,
        size,
        row,
        round,
        band,
        dark,
        cell,
        ..
    } = croft(&b.course, st).unwrap_or(TILED);
    let (mid, w) = ((left + right) / 2., (right - left) / 2. + 0.5);
    b.sweep(
        Mat::BASE,
        from,
        to,
        &[P3(mid + w, UNDER + 0.42, 1.2), P3(mid - w, UNDER + 0.42, 1.2)],
        dark,
        2.,
        3.2,
    );
    b.sweep(
        Mat::BASE,
        from,
        to,
        &[P(mid - w, UNDER), P(mid - w, DECK), P(mid + w, DECK), P(mid + w, UNDER)],
        0xb8b3a8,
        2.,
        3.2,
    );
    if let Some(cell) = cell {
        // Shallow trays between thin ribs (353). The pitch is read off the
        // slabs of the floor below.
        b.sweep(Mat::BASE, from, to, &[P3(mid + w, UNDER + 0.13, 1.3), P3(mid - w, UNDER + 0.13, 1.3)], 0xb2b1aa, 2., 3.2);
        let count = js::round(2. * w / cell);
        let step = 2. * w / count;
        let n = js::round((to - from) / cell);
        let pitch = (to - from) / n;
        for i in js::range_to(0., count) {
            let x = mid - w + i * step;
            let rib = [
                P3(x + 0.035, UNDER + 0.13, 0.8),
                P3(x + 0.035, UNDER, 1.2),
                P3(x - 0.035, UNDER, 1.2),
                P3(x - 0.035, UNDER + 0.13, 0.8),
            ];
            b.sweep(Mat::BASE, from, to, &rib, 0xd0cfc8, 2., 3.2);
        }
        for i in js::range_to(0., n) {
            b.box_(Mat::BASE, from + i * pitch, mid, UNDER + 0.066, 2. * w, 0.128, 0.07, 0xc9c8c1);
        }
    } else if let Some(flat) = flat {
        b.sweep(Mat::BASE, from, to, &[P3(mid + w, UNDER, 1.4), P3(mid - w, UNDER, 1.4)], flat, 2., 3.2);
        for x in js::upto(mid - w + 0.6, mid + w, 0.6) {
            b.sweep(
                Mat::STEEL,
                from,
                to,
                &[P(x + 0.012, UNDER - 0.006), P(x - 0.012, UNDER - 0.006)],
                0x8d897f,
                2.,
                3.2,
            );
        }
    } else {
        let ribs = js::round(2. * w / 1.5);
        let step = 2. * w / ribs;
        for i in js::range_to(0., ribs) {
            let x = mid - w + i * step;
            let rib = [
                P3(x + 0.13, UNDER + 0.44, 0.8),
                P3(x + 0.13, UNDER, 0.9),
                P3(x - 0.13, UNDER, 0.9),
                P3(x - 0.13, UNDER + 0.44, 0.8),
            ];
            b.sweep(Mat::BASE, from, to, &rib, 0xd9d4c8, 2., 3.2);
        }
        let n = js::round((to - from) / 1.5);
        let pitch = (to - from) / n;
        for i in js::range_to(0., n) {
            b.box_(Mat::BASE, from + i * pitch, mid, UNDER + 0.22, 2. * w, 0.44, 0.26, 0xd9d4c8);
        }
    }
    let piers = js::max(1., js::round((to - from) / 8.));
    for i in js::range(0., piers) {
        let d = from + (i + 0.5) * (to - from) / piers;
        // Two rows, clear of the doors, or one along the middle.
        let pair = [mid - row, mid + row];
        for &x in if row > 0. { &pair[..] } else { std::slice::from_ref(&mid) } {
            let h = UNDER - f;
            if round {
                b.pole(Mat::PAINT, d, x, (UNDER + f) / 2., size / 2., h, pier);
                b.pole(Mat::PAINT, d, x, f + 2.05, size / 2. + 0.012, 0.22, band.unwrap_or(pier));
                b.pole(Mat::RUBBER, d, x, f + 0.09, size / 2. + 0.012, 0.18, 0x2e2c2b);
                if cell.is_some() {
                    // Small floodlights on arms, high on the columns of Baengma, and no
                    // strips in the ceiling (353, 46467). The height is an estimate.
                    for s in [-1., 1.] {
                        let at = x + s * (size / 2. + 0.2);
                        b.box_(Mat::STEEL, d, x + s * (size / 2. + 0.06), f + 3.6, 0.14, 0.04, 0.04, 0x8d9295);
                        b.box_(Mat::STEEL, d, at, f + 3.6, 0.2, 0.06, 0.28, 0xb9bdbf);
                        b.box_(Mat::LAMP, d, at, f + 3.56, 0.17, 0.03, 0.24, 0xfff4de);
                    }
                }
                continue;
            }
            b.box_(Mat::BASE, d, x, (UNDER + f) / 2., size, h, size, pier);
            b.box_(Mat::RUBBER, d, x, f + 0.09, size + 0.02, 0.18, size + 0.02, 0x2e2c2b);
            for y in js::upto(f + 0.75, UNDER - 0.2, 0.75) {
                b.box_(Mat::BASE, d, x, y, size + 0.006, 0.012, size + 0.006, JOINT);
            }
        }
    }
    let strips: &[f64] = match flat {
        _ if cell.is_some() => &[],
        None => &[-0.62, 0.62],
        Some(_) => &[-0.72, -0.26, 0.26, 0.72],
    };
    for &k in strips {
        let x = mid + k * w;
        b.sweep(
            Mat::LAMP,
            from + 0.3,
            to - 0.3,
            &[P(x + 0.06, UNDER - 0.05), P(x - 0.06, UNDER - 0.05)],
            0xfff4de,
            1.,
            3.2,
        );
    }
}

/// Concourse on either side of the common 14 m bridge.
pub fn croft_hall(b: &Batch, st: &Platform, d: f64, left: f64, right: f64, reach: f64) {
    const PLAIN: HallLook = HallLook {
        wall: 0xc9c8c1,
        glass: 0x9fb8bd,
        trim: 0xaeb3b3,
        frame: None,
        vault: None,
        gable: None,
    };
    let HallLook {
        wall, glass, trim, frame, ..
    } = hall_look(&b.course, st).unwrap_or(PLAIN);
    let frame = frame.unwrap_or(0xd5d8d6);
    let (x, span, length) = ((left + right) / 2., right - left + 2.6, reach - 7.1);
    for s in [-1., 1.] {
        let (at, end) = (d + s * (7.1 + length / 2.), d + s * reach);
        b.box_(Mat::CEMENT, at, x, 7.04, span, 1.16, length, 0x8b8984);
        b.box_(Mat::BASE, at, x, 11.86, span + 0.4, 0.22, length + 0.3, trim);
        // Glazed long walls and gables over a pale sill.
        for k in [-1., 1.] {
            let q = x + k * (span / 2. - 0.25);
            b.box_(Mat::BASE, at, q, 8.1, 0.24, 0.96, length, wall);
            b.box_(Mat::GLASS, at, q, 10.1, 0.06, 3.1, length, glass);
            let n = js::round(length / 2.3);
            for i in js::range_to(0., n) {
                b.box_(Mat::PAINT, at + (i / n - 0.5) * length, q, 10.1, 0.16, 3.3, 0.14, frame);
            }
        }
        b.box_(Mat::BASE, end, x, 8.1, span - 0.4, 0.96, 0.24, wall);
        b.box_(Mat::GLASS, end, x, 10.1, span - 0.5, 3.1, 0.06, glass);
        let n = js::round(span / 2.3);
        for i in js::range_to(0., n) {
            b.box_(Mat::PAINT, end, x + (i / n - 0.5) * (span - 0.5), 10.1, 0.14, 3.3, 0.16, frame);
        }
    }
}

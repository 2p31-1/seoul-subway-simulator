//! src/scene/stations/hannam.ts
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::gyeongwon_station::board;
use crate::scene::open_concrete;
use crate::scene::open_station::Apron;
use crate::scene::way::gap_at;

pub fn hannam_station(route: &str, id: &str) -> bool {
    route == "Kc" && id == "K113"
}
/// Two lean-to roofs rise from the glazed outside walls and stop short of
/// each other, leaving a strip of sky over the tracks. Cross ribs tie the two
/// ridges together and carry the contact line. Read from the platform photos
/// of October 2019 and January 2022 and the street view across Seobinggo-ro
/// (docs/seoul-station-survey.md). Heights above the rail are estimates.
const SLIT: f64 = 1.9;
const RIDGE: f64 = 7.35;
const KNEE: f64 = 5.5;
fn slope(r: f64, q: f64) -> f64 {
    RIDGE - (RIDGE - KNEE) * (q - SLIT) / (r - 0.9 - SLIT)
}
pub const HANNAM_HANGER: f64 = 7.24;
pub const HANNAM_INSET: f64 = 3.35;
#[allow(clippy::too_many_arguments)]
pub fn hannam_shed(b: &Batch, st: &Platform, aprons: &[Apron], a: f64, z: f64, f: f64, paint: u32, ceiling: u32) {
    let c = &b.course;
    let gap = gap_at(c, st.d);
    let centre = |d: f64| gap_at(c, d) / 2.;
    let bays = js::ceil((z - a) / 7.3);
    let pitch = (z - a) / bays;
    for &Apron { left, right, .. } in aprons {
        let mid = (left + right) / 2.;
        let s = if mid > gap / 2. { 1. } else { -1. };
        let r = js::abs((if s > 0. { right } else { left }) - gap / 2.);
        let post = js::abs(mid - gap / 2.);
        let skin = [P(s * SLIT, RIDGE), P(s * (r - 0.9), KNEE), P(s * (r - 0.25), 5.2), P(s * (r + 0.1), 4.8), P(s * (r + 0.14), 3.98)];
        b.sweep_with(open_concrete::sheet(b, &skin), a, z, &skin, 0xc6cbca, 2., 3.2, Sweep { shift: Some(&centre), ..Sweep::default() });
        b.sweep_with(
            Mat::BASE,
            a,
            z,
            &skin.iter().map(|&[x, y, _]| P(x - s * 0.03, y - 0.07)).collect::<Vec<_>>(),
            ceiling,
            2.,
            3.2,
            Sweep { shift: Some(&centre), ..Sweep::default() },
        );
        // Ridge trim, purlins and the gutter over the windows.
        b.sweep_with(
            Mat::PAINT,
            a,
            z,
            &[P(s * SLIT, RIDGE + 0.05), P(s * SLIT, RIDGE - 0.27), P(s * (SLIT + 0.09), RIDGE - 0.27)],
            paint,
            1.,
            3.2,
            Sweep { shift: Some(&centre), ..Sweep::default() },
        );
        for i in js::range(1., 5.) {
            let q = SLIT + (r - 0.9 - SLIT) * i / 5.;
            let y = slope(r, q) - 0.08;
            b.sweep_with(
                Mat::PAINT,
                a,
                z,
                &[P(s * q - 0.04, y), P(s * q - 0.04, y - 0.11), P(s * q + 0.04, y - 0.11), P(s * q + 0.04, y)],
                paint,
                1.,
                3.2,
                Sweep { shift: Some(&centre), ..Sweep::default() },
            );
        }
        b.sweep_with(
            Mat::STEEL,
            a,
            z,
            &[P(s * (r + 0.15), 4.07), P(s * (r + 0.29), 4.07), P(s * (r + 0.29), 3.93), P(s * (r + 0.15), 3.93)],
            0x9ca3a5,
            1.,
            3.2,
            Sweep { shift: Some(&centre), ..Sweep::default() },
        );
        for i in js::range_to(0., bays) {
            // Keep the frames in line with the row of columns, plus one at each gable.
            let d = if i == bays { a + 0.16 } else { a + (i + 0.5) * pitch };
            let x = centre(d);
            let at = |q: f64, y: f64| b.coord(d, x + s * q, y);
            b.rod(Mat::PAINT, at(SLIT, RIDGE - 0.27), at(r - 0.86, KNEE - 0.23), 0.13, paint, 0.15);
            b.rod(Mat::PAINT, at(r - 0.86, KNEE - 0.23), at(r - 0.08, 4.68), 0.1, paint, 0.15);
            if i == bays {
                continue;
            }
            b.box_(Mat::PAINT, d, x + s * (post + r - 0.05) / 2., 4.58, r - post - 0.05, 0.17, 0.13, paint);
            b.box_(Mat::PAINT, d, x + s * post, (5.4 + slope(r, post) - 0.15) / 2., 0.3, slope(r, post) - 5.55, 0.3, paint);
            if s > 0. {
                b.box_(Mat::PAINT, d, x, RIDGE - 0.17, 2. * SLIT, 0.22, 0.15, paint);
            }
        }
        b.rod(
            Mat::PAINT,
            b.coord(z - 0.16, centre(z) + s * SLIT, RIDGE - 0.27),
            b.coord(z - 0.16, centre(z) + s * (r - 0.86), KNEE - 0.23),
            0.13,
            paint,
            0.15,
        );
        // The street side stands on a red brick retaining wall with a pale coping.
        if s != -c.dir {
            continue;
        }
        let face = |d: f64| centre(d) + s * (r + 0.24);
        b.sweep_with(
            Mat::BASE,
            a - 9.,
            z + 9.,
            &[P(0., -3.1), P(0., f - 0.42), P(-s * 0.23, f - 0.42)],
            0x82463a,
            1.2,
            3.2,
            Sweep { shift: Some(&face), ..Sweep::default() },
        );
        b.sweep_with(
            Mat::BASE,
            a - 9.,
            z + 9.,
            &[P(s * 0.05, f - 0.42), P(s * 0.05, f - 0.3), P(-s * 0.23, f - 0.3)],
            0xb5aba0,
            1.2,
            3.2,
            Sweep { shift: Some(&face), ..Sweep::default() },
        );
        for d in js::upto(a - 9., z + 9., 3.65) {
            b.box_(Mat::BASE, d, face(d) + s * 0.05, (f - 3.52) / 2., 0.13, f + 2.68, 0.4, 0x743d33);
        }
        // Roof sign towards the road, over the Seobinggo end.
        let d = st.d - c.dir * (st.half - 13.);
        let q = centre(d) + s * (r - 1.25);
        let y = 7.55;
        let sign = board(b, "한 남 역", "Hannam Station");
        b.box_(Mat::STEEL, d, q, y, 0.2, 2.02, 4.9, 0x23407c);
        b.face(sign, d, q + s * 0.112, y + 0.1, 4.66, 1.02, s * HALF, WHITE, 0.);
        for k in [-1., 1.] {
            b.box_(Mat::STEEL, d + k * 1.7, q, 6.02, 0.12, 1.3, 0.12, 0x59626a);
            b.rod(Mat::STEEL, b.coord(d + k * 1.7, q - s * 0.1, 7.6), b.coord(d + k * 1.7, q - s * 1.2, 6.0), 0.045, 0x59626a, 0.);
        }
    }
}

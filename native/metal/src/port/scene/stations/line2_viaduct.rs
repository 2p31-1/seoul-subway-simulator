//! src/scene/stations/line2-viaduct.ts
use super::line2_finish::{LINE_TWO_HALL, Tile, finish};
use crate::course::Platform;
use crate::scene::rail_ground::Axis;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::props::placing::over_walk;
use crate::scene::verge::verge_land;

/// Beams under the platform slabs beyond either end of the ticket hall.
/// Spacing was read from the street photographs of Guui.
pub fn shed_girders(b: &Batch, a: f64, z: f64, st: &Platform, left: Axis, right: Axis) {
    let reach = st.edge + st.width.unwrap_or(5.8) - 0.5;
    let near = left(st.d) - reach;
    let far = right(st.d) + reach;
    for (from, to) in [(a, js::min(z, st.d - LINE_TWO_HALL)), (js::max(a, st.d + LINE_TWO_HALL), z)] {
        if to - from < 0.1 {
            continue;
        }
        let n = 7.;
        for i in js::range(0., n) {
            let x = near + (far - near) * i / (n - 1.);
            b.sweep(
                Mat::CEMENT,
                from,
                to,
                &[P(x - 0.24, -1.5), P(x - 0.24, -2.38), P(x + 0.24, -2.38), P(x + 0.24, -1.5)],
                0xaaa79d,
                2.,
                3.2,
            );
        }
        for k in js::range(js::ceil(from / 9.), js::ceil(to / 9.)) {
            b.box_(Mat::CEMENT, k * 9., (near + far) / 2., -1.86, far - near, 0.62, 0.26, 0xa19e95);
        }
    }
}

/// Two concrete box girders, one below each track, carry the line from
/// Ttukseom to Jamsillaru. The deck overhangs their outer webs.
pub fn east_girders(b: &Batch, a: f64, z: f64, left: Axis, right: Axis) {
    let c = &b.course;
    if c.line.code != "K2" {
        return;
    }
    if !c.nearest((a + z) / 2.).stop.code.parse::<u32>().is_ok_and(|code| (210..=215).contains(&code)) {
        return;
    }
    for axis in [left, right] {
        b.sweep_with(
            Mat::CEMENT,
            a,
            z,
            &[P(-1.26, -1.5), P(-1.02, -2.4), P(1.02, -2.4), P(1.26, -1.5)],
            0xb0ada3,
            2.,
            2.5,
            Sweep { shift: Some(axis), ..Default::default() },
        );
    }
}

/// Yellow and black collar at road level.
pub fn hazard_band(b: &Batch, d: f64, x: f64) {
    let Some(land) = verge_land(&b.course) else { return };
    let Some(ground) = &land.ground else { return };
    let p = b.coord(d, x, 0.);
    let y = ground(p.x, p.z) - p.y;
    if y > -5. {
        return;
    }
    let y = y + over_walk(&b.course, p.x, p.z, p.y + y);
    b.pole(finish(&b.kit, Tile::Hazard), d, x, y + 1.45, 1.085, 1.9, WHITE);
}

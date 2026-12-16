//! Commons: `20240810 8호선 구리역 승강장.jpg` and
//! `Jangja_Lake_Park_station_platform.jpg` show separate yellow boarding pads.

use super::{Frame, Mesh};

/// Use the screen-door frame, not the five-metre platform bay: door pitch
/// changes at car ends. Six nominal 300 mm tiles span the two jambs.
pub(super) fn pad(m: &mut Mesh, f: Frame, edge: f32, side: f32, floor: f32) {
    const STUDS: u32 = 72 << 24; // scene.wgsl: 60 mm stud grid
    let near = edge + side * 0.53;
    let far = edge + side * 0.83;
    let row = |m: &mut Mesh, start, end, y, colour| {
        m.quad(
            f.at(near, y, start),
            f.at(near, y, end),
            f.at(far, y, end),
            f.at(far, y, start),
            colour,
        );
    };
    row(m, -0.90, 0.90, floor + 0.014, 0x936828);
    for i in -3..3 {
        let z = i as f32 * 0.30;
        row(m, z + 0.003, z + 0.297, floor + 0.019, STUDS | 0xffcb43);
    }
}

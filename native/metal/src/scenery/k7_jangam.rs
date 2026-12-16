//! Line 7, Jangam (709). Wikimedia Commons:
//! File:Seoul-metro-709-Jangam-station-platform-20181122-130516.jpg
//! The platform view shows pale translucent panels, close crossbars and
//! deeper painted steel rails. Pitch and dimensions are estimates fitted
//! to the generic roof envelope, not measurements. The entrance wall in
//! the foreground is not evidence for a wall along the whole platform.
use super::level;
use super::{Frame, Mesh};
use crate::mesh::GLASS;

const BAR_DROP: f32 = 0.035;
const BAR_HEIGHT: f32 = 0.065;
pub(super) const SIGN_DROP: f32 = BAR_DROP + BAR_HEIGHT * 0.5;

pub(super) fn bay(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    s: f32,
    deck: f32,
    _floor: f32,
    roof: f32,
    _post: bool,
) {
    let near = edge - s * 0.4;
    let far = edge + s * (deck + 0.3);
    level(m, a, b, near, far, roof, GLASS | 0xcbd4dd);

    // Narrow edge rails replace the solid fascia. The station builder
    // supplies the main transverse beam, columns and lights below this grid.
    for i in 0..=4 {
        let x = near + (far - near) * (i as f32 / 4.);
        let width = if i == 0 || i == 4 { 0.14 } else { 0.075 };
        m.beam(
            a.at(x, roof - 0.10, 0.),
            b.at(x, roof - 0.10, 0.),
            width,
            0.10,
            0xbcbab1,
        );
    }

    // Share the end crossbar with the next five-metre bay.
    let ends = |f: Frame| [near, far].map(|x| f.at(x, roof - BAR_DROP, 0.));
    let [an, af] = ends(a);
    let [bn, bf] = ends(b);
    for i in 0..6 {
        let t = i as f32 / 6.;
        m.beam(an.lerp(bn, t), af.lerp(bf, t), 0.055, BAR_HEIGHT, 0x928f87);
    }
}

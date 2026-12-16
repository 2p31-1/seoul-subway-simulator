//! Garak Market, Line 3: panel ceiling, recessed lamp rows and floor inlays.
//! https://commons.wikimedia.org/wiki/File:Seoul-metro-350-Garak-market-station-platform-20181124-163118.jpg

use super::{Frame, LIT, Mesh, REFLECT, level};

/// One five-metre side-platform bay. The caller supplies edging and tactile paving.
pub(super) fn bay(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    s: f32,
    deck: f32,
    floor: f32,
    roof: f32,
    _post: bool,
) {
    let x = |inset| edge + s * inset;
    let mut patch = |left, right, start, end, y, color| {
        let point = |u, z: f32| a.at(x(u), y, 0.).lerp(b.at(x(u), y, 0.), z / 5.);
        m.quad(
            point(left, start),
            point(left, end),
            point(right, end),
            point(right, start),
            color,
        );
    };

    // Split the polished surface so the transverse band sits flush.
    let pale = REFLECT | 0xece9e1;
    patch(0., deck, 0., 2.34, floor, pale);
    patch(0., deck, 2.34, 2.66, floor, REFLECT | 0x484849);
    patch(0., deck, 2.66, 5., floor, pale);

    // Fill the ceiling from the screen header to the back wall. Leave real
    // openings in the panel plane for the two rows of recessed diffusers.
    let y = roof - 1.10;
    let pitch = (deck - 0.16) / 5.;
    let panel = 0xdad9d4;
    for col in 0..5 {
        let u = 0.16 + col as f32 * pitch;
        let left = u + 0.009;
        let right = u + pitch - 0.009;
        for row in 0..4 {
            let z = row as f32 * 1.25;
            if (col == 1 || col == 3) && row % 2 == 0 {
                patch(left, right, z + 0.009, z + 0.40, y, panel);
                patch(left, right, z + 0.85, z + 1.241, y, panel);
                patch(left, right, z + 0.40, z + 0.85, y + 0.06, LIT | 0xfffdf5);
            } else {
                patch(left, right, z + 0.009, z + 1.241, y, panel);
            }
        }
    }
    // Dark backing visible through the joints and around the lamp recesses.
    level(m, a, b, x(0.16), x(deck), y + 0.09, 0x656564);
}

use super::*;

pub(super) const RADIUS: f32 = 0.51;

pub(super) fn column(m: &mut Mesh, a: Frame, x: f32, floor: f32, roof: f32) {
    const YELLOW: u32 = 0xe6c75b;
    const JOINT: u32 = 0x806a36;

    // Continue the cladding through the curved vault so it meets every panel.
    let mut y = floor;
    for (top, color) in [
        (floor + 0.12, 0x535457),
        (floor + 0.66, YELLOW),
        (floor + 0.68, JOINT),
        (floor + 2.10, YELLOW),
        (floor + 2.12, JOINT),
        (roof, YELLOW),
    ] {
        circle_column(m, a, x, y, RADIUS, top - y, color);
        y = top;
    }
}

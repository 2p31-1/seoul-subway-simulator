use super::{Frame, Mesh};

// Commons: 20210522_7호선_석남역_승강장.jpg, left wall only. The photo shows
// a dark plinth, sloping pale courses and a rounded ceiling return. Their
// dimensions, colours and repetition beyond this view are estimates, not a
// survey. The caller owns the structure below floor and all platform fixtures.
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
    let outside = edge + s * deck;
    let toe = outside - s * 0.56;
    let base = floor + 0.18;
    let spring = roof - 0.76;
    let (mut left, mut y) = (toe, floor);
    let mut band = |right, top, color| {
        super::strip(m, a, b, left, left, y, y, right - left, top - y, color);
        left = right;
        y = top;
    };
    band(toe, base, 0x454446);

    // Cut the horizontal joints into the incline rather than overlaying it.
    let x = |y| toe + (outside - toe) * (y - base) / (spring - base);
    let mut bottom = base;
    for (top, color) in [
        (floor + 1.03, 0xaaa9a7),
        (floor + 2.05, 0xdad7d1),
        (floor + 3.07, 0xdedbd5),
        (floor + 4.09, 0xdad7d1),
        (spring, 0xdedbd5),
    ] {
        let seam = bottom + 0.016;
        band(x(seam), seam, 0x686767);
        band(x(top), top, color);
        bottom = top;
    }

    // Facet the cove back toward the platform, ending flush with the shared roof.
    band(outside - s * 0.06, roof - 0.43, 0xd3d0ca);
    band(outside - s * 0.26, roof - 0.16, 0xd3d0ca);
    band(outside - s * 0.62, roof, 0xd3d0ca);
}

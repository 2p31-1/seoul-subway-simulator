use super::{Frame, Mesh, level};

/// One five-metre platform bay. Hanyang supplies its own paving on both sides.
pub(super) fn bay(m: &mut Mesh, a: Frame, b: Frame, edge: f32, side: f32, floor: f32, deck: f32) {
    let x = |inset: f32| edge + side * inset;

    // Reuse Hanyang's 60 mm stud pattern (scene.wgsl) rather than meshing
    // individual bumps. Interpolate along the deck chord so the joints stay
    // aligned with the slab on curves and grades.
    const STUDS: u32 = 72 << 24;
    let y = floor + 0.019;
    let (l, r) = (x(0.53), x(0.84));
    level(m, a, b, l, r, y - 0.005, 0x936828);
    let point = |x, t| a.at(x, y, 0.).lerp(b.at(x, y, 0.), t);
    for i in 0..16 {
        let start = i as f32 / 16.;
        let end = (i + 1) as f32 / 16. - 0.006 / 5.;
        let ochre = [0xf2ba55, 0xedb652, 0xf0b853, 0xf5bd59][i % 4];
        m.quad(
            point(l, start),
            point(l, end),
            point(r, end),
            point(r, start),
            STUDS | ochre,
        );
    }

    // Continuous directional ribs away from the warning blocks.
    if deck > 2.42 {
        level(m, a, b, x(2.01), x(2.32), floor + 0.017, 0xd59e38);
        for inset in [2.057, 2.147, 2.237] {
            level(m, a, b, x(inset), x(inset + 0.036), floor + 0.022, 0xffcd61);
        }
    }
}

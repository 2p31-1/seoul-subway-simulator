use super::{CAST, Frame, Mesh, strip};

pub(super) fn guideway(m: &mut Mesh, a: Frame, b: Frame, x: f32, u: f32) {
    // Sweep the exposed faces relative to each end's track centre.
    let mut beam = |left: f32, width: f32, bottom: f32, top: f32, colour: u32| {
        let (p, q) = (x + left, u + left);
        strip(m, a, b, p, q, bottom, bottom, 0., top - bottom, colour);
        strip(m, a, b, p, q, top, top, width, 0., colour);
        let (r, s) = (p + width, q + width);
        strip(m, a, b, r, s, top, top, 0., bottom - top, colour);
    };

    // Keep the steel faces at railhead height, below the wrap-around skirt.
    beam(-1.12, 2.24, -0.67, -0.17, 0xa7a8a9 | CAST);
    for centre in [-0.88, 0.88] {
        beam(centre - 0.16, 0.32, -0.17, 0., 0x58595b);
    }
}

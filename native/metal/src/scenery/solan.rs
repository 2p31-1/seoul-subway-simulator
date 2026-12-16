use super::{CAST, Frame, GRANITE, Land, Mesh, STEEL, axis, block, hash, offset, strip, tree};

// https://potter1007.tistory.com/1236 — looking east along the dirt path
// (37.487664, 126.757645). The park is north of the railway, ending at
// the pedestrian subway. Limit the treatment to the park frontage, inside
// the longer Songnae → Jung-dong grey run in src/scene/verge.ts.
pub(super) fn screen(m: &mut Mesh, land: &Land, a: Frame, b: Frame, side: f32) -> bool {
    let mid = (axis(a) + axis(b)) * 0.5;
    if side * a.r.z >= 0.
        || !(-19590.0..-19395.0).contains(&mid.x)
        || !(8700.0..8750.0).contains(&mid.z)
    {
        return false;
    }

    // Keep the wall outside the local tracks even when riding the inner pair.
    let wall = |f: Frame| offset(f) * 0.5 + side * ((f.gap * 0.5).max(6.) + 3.36);
    let (x, u) = (wall(a), wall(b));
    let band = |m: &mut Mesh, inset, y, h, color| {
        strip(
            m,
            a,
            b,
            x + side * inset,
            u + side * inset,
            y,
            y,
            0.,
            h,
            color,
        );
    };
    band(m, 0., -1.58, 1.86, GRANITE | 0x99988a);
    band(m, 0., 0.28, 2.90, CAST | 0xaab8ba);
    for row in 1..6 {
        band(m, -0.02, 0.28 + row as f32 * 2.90 / 6., 0.035, 0x697577);
    }
    for y in [0.22, 3.12] {
        band(m, -0.06, y, 0.07, STEEL);
    }
    block(m, a, [x, 1.72, 0.], [0.18, 2.96, 0.12], STEEL);

    // The narrow path lies between two rows of mature trees.
    strip(
        m,
        a,
        b,
        x + side * 2.,
        u + side * 2.,
        -1.18,
        -1.18,
        side * 2.2,
        0.,
        0x94795a,
    );
    for (row, setback) in [1.1, 6.2].into_iter().enumerate() {
        let seed = hash(mid.x.round() as i32, row as i32);
        if seed % 5 == 0 {
            continue;
        }
        let mut p = a.at(x + side * setback, 0., 0.5 + (seed % 40) as f32 * 0.1);
        p.y = land.ground(p.x, p.z);
        tree(m, p, 8. + (seed % 45) as f32 * 0.1, seed, true);
    }
    true
}

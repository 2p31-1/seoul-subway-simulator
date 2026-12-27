//! 도농. 주차장 쪽의 두 줄 창과 오른쪽 경사 유리 덮개. 통로 내부는 포함하지 않는다.
use super::{Batch, Frame, Lod, Vector3, glazing, ribbon, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let stone = 0xd7d3ca;
    let seam = 0x9c9a95;
    let mullion = 0xc1c6c1;
    // 끝의 한 칸은 창이 없다. 아래층은 그늘 안으로 물린다.
    f.block(-6., 1.39, -2.0, 24., 2.78, 2.6, 0xaaa79e);
    f.block(-6., 7.49, -1.65, 24., 9.42, 3.3, stone);
    for level in [2.95, 6.14, 9.71] {
        f.block(-6., level, 0.082, 24.04, 0.132, 0.2, 0xa79a95);
    }
    for i in 0..7 {
        let x = -15.98 + 2.79 * f64::from(i) + if i == 6 { 0.52 } else { 0. };
        for y in [4.77, 8.32] {
            glazing(&f, [x, y, 0.032], [1.71, 1.44], [1, 2], [if i == 0 && y < 5. { 0x646661 } else { 0x345766 }, mullion], lod);
        }
        if i > 0 && i < 6 {
            glazing(&f, [x, 1.78, -0.67], [1.52, 0.7], [2, 1], [0x405259, seam], lod);
        }
    }
    if lod == Lod::Near {
        for i in 1..16 {
            f.face(-18. + f64::from(i) * 1.5, 7.5, 0.013, 0.021, 9.36, seam);
        }
        for i in 1..10 {
            f.face(-6., 2.79 + 0.94 * f64::from(i), 0.022, 23.98, 0.022, seam);
        }
    }
    // 유리 덮개는 벽에서 광장으로 낮아진다. 아치 앞뒤에 똑같은 단면을 쓴다.
    let arch = [
        (-5.45, 0.),
        (-5.12, 1.04),
        (-4.18, 1.85),
        (-2.37, 2.37),
        (0., 2.54),
        (2.37, 2.37),
        (4.18, 1.85),
        (5.12, 1.04),
        (5.45, 0.),
    ];
    let floor = |z: f64| 8.5 - 0.409 * z;
    let edge = |z: f64, (x, h): (f64, f64)| [11.94 + x, floor(z) + h, z];
    let front = 12.;
    f.block(12., 10.02, -1.54, 12., 3.04, 3.08, stone);
    f.block(17.72, 4.25, -1.54, 0.56, 8.5, 3.08, stone);
    for pair in arch.windows(2) {
        sheet(&f, [edge(0., pair[0]), edge(front, pair[0]), edge(front, pair[1]), edge(0., pair[1])], 0x427c78);
    }
    let ribs = if lod == Lod::Near { 8 } else { 2 };
    for i in 0..=ribs {
        let z = front * f64::from(i) / f64::from(ribs);
        let spine = |a| {
            let [x, y, _] = edge(z, a);
            [x, y]
        };
        for (k, pair) in arch.windows(2).enumerate() {
            let depth = (if i == ribs { 0.24 } else { 0.115 }) + if k % 2 == 0 { 0.034 } else { 0. };
            ribbon(&f, spine(pair[0]), spine(pair[1]), z, 0.118, depth, mullion);
        }
    }
    for x in [6.49, 17.39] {
        sheet(&f, [[x, 0., 0.], [x, 0., front], [x, floor(front), front], [x, floor(0.), 0.]], 0x477069);
        for i in 0..=4 {
            let z = f64::from(i) * 3.;
            f.block(x, floor(z) / 2., z, 0.17, floor(z), 0.18, mullion);
        }
    }
    f.block(11.94, 3.48, front, 10.92, 0.23, 0.25, 0xbcc2bd);
}

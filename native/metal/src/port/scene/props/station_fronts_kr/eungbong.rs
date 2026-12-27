//! 응봉. 길 쪽에서 보이는 상층 유리 통로와 두 경사의 덮개. 계단과 바닥은 제외한다.
use super::{Batch, Frame, Lod, Vector3, glazing, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let ivory = 0xd2d1c6;
    let steel = 0x818989;
    // 두 세로 유리 칸을 얇은 다리보다 앞으로 내민다.
    f.block(0., 7.55, -1.6, 14., 3.1, 3.2, ivory);
    f.block(0., 9.2, -1.6, 14.4, 0.2, 3.54, 0x546661);
    glazing(&f, [0., 7.62, 0.026], [13.82, 2.52], [17, 2], [0x485860, ivory], lod);
    for s in [-1., 1.] {
        let x = 2.98 * s;
        f.block(x, 4.8, -0.91, 1.64, 9.6, 2.78, 0x9a9e98);
        glazing(&f, [x, 5.1, 0.51], [1.44, 8.71], [2, 5], [0x37484e, steel], lod);
        f.block(s * 6.6, 3., -0.36, 0.46, 6., 0.55, ivory);
        f.block(s * 6.6, 3., -2.8, 0.46, 6., 0.55, ivory);
    }
    f.block(0., 2.2, -2.44, 12.82, 0.46, 0.6, ivory);
    // 입구의 반원통이 꺾이지 않도록 경사와 수평참에서 같은 단면을 쓴다.
    let canopy = [(-22., 2.24), (-15.7, 5.1), (-13.65, 5.1), (-7., 8.15)];
    let curve = [(-2.96, 0.), (-2.66, 0.48), (-2.13, 0.78), (-1.6, 0.86), (-1.07, 0.78), (-0.54, 0.48), (-0.24, 0.)];
    for span in canopy.windows(2) {
        let ((a, y), (c, h)) = (span[0], span[1]);
        for pair in curve.windows(2) {
            let ((z, t), (w, u)) = (pair[0], pair[1]);
            sheet(&f, [[a, y + t, z], [a, y + u, w], [c, h + u, w], [c, h + t, z]], 0x6f899e);
        }
        for (lo, hi, col) in [(-2.03, -1.32, 0xacbdc7), (-1.32, -0.15, 0x425864), (-0.15, 0., ivory)] {
            sheet(&f, [[a, y + lo, -0.24], [c, h + lo, -0.24], [c, h + hi, -0.24], [a, y + hi, -0.24]], col);
        }
        sheet(&f, [[a, y, -2.96], [c, h, -2.96], [c, h - 2.03, -2.96], [a, y - 2.03, -2.96]], 0x42505b);
        if lod == Lod::Near {
            let n = if c - a > 3. { 6 } else { 2 };
            for i in 0..n {
                let t = (f64::from(i) + 0.5) / f64::from(n);
                let (x, e) = (a + (c - a) * t, y + (h - y) * t);
                f.face(x, e - 0.74, -0.217, 0.065, 1.18, 0x754943);
                for pair in curve.windows(2) {
                    let ((z, r), (w, s)) = (pair[0], pair[1]);
                    let rib = |d: f64, j: f64, k: f64| [x + d, e + j + 0.022 + d * (h - y) / (c - a), k];
                    sheet(&f, [rib(-0.031, r, z), rib(-0.031, s, w), rib(0.031, s, w), rib(0.031, r, z)], ivory);
                }
            }
        }
    }
    for (x, y) in [(-21.91, 2.26), (-15.57, 5.1), (-13.75, 5.1)] {
        f.block(x, y * 0.5, -0.37, 0.18, y, 0.25, ivory);
        f.block(x, y * 0.5, -2.83, 0.18, y, 0.25, ivory);
    }
}

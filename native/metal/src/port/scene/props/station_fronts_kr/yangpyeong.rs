//! 양평 1번 주외벽 한 칸. 기존 포치의 파란 차양·가로 핀과 안내판은 여기에 포함하지 않는다.
use super::{Batch, Frame, Lod, Vector3, ribbon, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    // 기존 상부 홀 길이 84 m를 나눈 아홉 칸 중 문이 있는 한 칸이다.
    let bay = 84. / 9.;
    let porcelain = 0xe3e3df;
    let joint = 0x979fa5;
    let inside = 0xadb6bc;
    f.block(0., 6.345, -1.48, bay, 5.69, 2.96, porcelain);
    for sign in [-1., 1.] {
        let x = sign * (bay * 0.5 - 0.5);
        f.block(x, 1.75, -1.48, 1., 3.5, 2.96, porcelain);
        f.block(sign * (bay * 0.5 - 0.14), 4.32, 0.038, 0.24, 8.64, 0.12, 0xcaced0);
        // 안쪽 접힌 벽은 밝은 사각 판과 안으로 꺾이는 회색 줄눈이다.
        let side = sign * (bay * 0.5 - 1. - 0.014);
        let tile = |lo, hi, a, z, col| sheet(&f, [[side, lo, a], [side, lo, z], [side, hi, z], [side, hi, a]], col);
        for i in 0..3 {
            for j in 0..3 {
                let (y, z) = (0.076 + f64::from(i) * 1.05, -2.92 + f64::from(j) * 0.96);
                tile(y, y + 1.022, z, z + 0.929, inside);
            }
        }
        for y in [0.75, 1.64, 2.53] {
            f.face(x, y, 0.018, 0.99, 0.031, joint);
        }
    }
    // 기존 가로 핀 뒤의 어두운 가로 줄눈과 양단의 돌아 들어간 받침.
    for i in 0..9 {
        f.face(0., 3.625 + 0.62 * f64::from(i), 0.013, bay - 0.6, 0.027, joint);
    }
    for i in -3..=3 {
        f.face(f64::from(i) * 1.18, 6.34, 0.024, 0.022, 5.56, joint);
    }
    // 바깥에서 보이는 출입부 반자. 띠 간격은 원근을 감안한 추정.
    f.block(0., 3.444, -1.48, bay - 2.01, 0.115, 2.94, 0x5b6062);
    let bars = if lod == Lod::Near { 18 } else { 9 };
    for i in 0..=bars {
        let x = (f64::from(i) / f64::from(bars) - 0.5) * (bay - 2.12);
        f.block(x, 3.365, -1.47, 0.042, 0.052, 2.87, 0xb8bec2);
    }
    for i in 0..7 {
        f.block(0., 3.354, -0.15 - 0.42 * f64::from(i), bay - 2.06, 0.045, 0.049, 0x959c9e);
    }
    // 안내판 밑으로 드러나는 마름모살을 별개 깊이에 걸어 교차점을 살린다.
    let cells = if lod == Lod::Near { 22 } else { 10 };
    let pitch = (bay - 2.08) / f64::from(cells);
    for i in 0..cells {
        let x = (f64::from(i) - 0.5 * f64::from(cells)) * pitch;
        ribbon(&f, [x, 3.112], [x + pitch, 3.343], -0.139, 0.022, 0.018, 0x737a80);
        ribbon(&f, [x, 3.343], [x + pitch, 3.112], -0.165, 0.022, 0.018, 0x8c9499);
    }
    f.block(0., 3.112, -0.15, bay - 1.99, 0.035, 0.07, 0x676e72);
}

//! 사릉. 야간에 드러난 은색 출입부와 그 아래 반자만 다룬다.
//! 뒤편 승강장의 빛나는 선과 예전 역사의 벽돌 박공은 이 입면에 붙이지 않는다.
use super::{Batch, Frame, Lod, Vector3, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let metal = 0xa6a9aa;
    let edge = 0xd6d6d0;
    let shade = 0x696d6d;
    // 하부 기둥 사이의 안쪽 통로를 열어 둔다. 겹수와 깊이는 추정이다.
    for s in [-1., 1.] {
        for i in 0..4 {
            let x = s * 4.58;
            let z = -0.42 - 2.27 * f64::from(i);
            f.block(x, 1.92, z, 0.72, 3.84, 0.77, if i == 0 { 0xe0dfd8 } else { 0xbcb9ae });
            f.block(x, 0.21, z, 0.78, 0.42, 0.85, 0x686b6a);
            if lod == Lod::Near {
                f.block(x, 3.68, z, 0.91, 0.28, 0.99, 0xd0cec4);
            }
        }
    }
    f.block(0., 4.12, -3.8, 10.4, 0.56, 7.6, 0x878986);
    // 모서리가 접힌 차양 턱. 위아래 은색 선 사이에 뒤로 물린 회색 판이 놓인다.
    f.block(0., 4.26, 1.18, 10.4, 0.84, 2.36, metal);
    f.block(0., 4.29, 2.387, 10.32, 0.63, 0.078, shade);
    for (y, col) in [(3.89, 0xcccdca), (4.68, edge)] {
        f.block(0., y, 2.402, 10.6, 0.115, 0.2, col);
        for x in [-5.245, 5.245] {
            f.block(x, y, 1.122, 0.11, 0.118, 2.36, col);
        }
    }
    for i in -4..=4 {
        f.face(f64::from(i) * 1.06, 4.29, 2.443, 0.034, 0.62, metal);
    }
    // 흰 반자판의 짧은 변과 길게 이어지는 금속 홈을 나눈다.
    let rows = if lod == Lod::Near { 8 } else { 4 };
    let pitch = 9.76 / f64::from(rows);
    for j in 0..rows {
        let z = 2.3 - pitch * f64::from(j);
        let low = z - pitch + 0.035;
        sheet(
            &f,
            [[-5.16, 3.813, z], [5.16, 3.813, z], [5.16, 3.813, low], [-5.16, 3.813, low]],
            if j % 2 == 0 { 0xd0cdc1 } else { 0xe1ded4 },
        );
    }
    for x in [-3.39, -1.13, 1.13, 3.39] {
        f.block(x, 3.809, -2.55, 0.084, 0.075, 9.74, shade);
        if lod == Lod::Near {
            for z in [-6., -3.48, -0.96, 1.56] {
                f.block(x + 0.24, 3.798, z, 0.18, 0.102, 0.76, 0xfff6d6);
            }
        }
    }
}

//! 남춘천. 육교가 닿는 두 층의 열린 회랑과 단차가 있는 상부 띠창.
//! 육교와 연결 계단은 제외하고 전면의 중간층 바닥 높이만 남긴다.
use super::{Batch, Frame, Lod, Vector3, glazing};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let pearl = 0xccc9c2;
    let trim = 0xaeadaa;
    let vent = 0x555c5c;
    let window = 0x3c555c;
    // 개구부 열의 뒤에 보이는 경사로와 계단을 가리지 않는다.
    for i in -5..=5 {
        let x = 4.8 * f64::from(i);
        f.block(x, 3.4, -1.24, 0.78, 6.8, 1.42, pearl);
        if lod == Lod::Near {
            for h in [0.82, 1.62, 2.42, 4.97, 5.79, 6.59] {
                f.face(x, h, -0.51, 0.77, 0.026, 0x868482);
            }
        }
    }
    f.block(0., 3.5, -1.85, 48.92, 1.06, 2.28, pearl);
    f.block(0., 4.08, -0.82, 48.94, 0.10, 0.3, trim);
    // 창 아래 연속 환기띠와, 폭이 달라지는 위쪽 환기구.
    f.block(0., 11.22, -1.65, 49., 8.84, 3.3, pearl);
    f.block(0., 8.17, 0.09, 49.14, 0.23, 0.28, 0xd9d7d0);
    f.block(0., 15.73, -1.53, 49.3, 0.18, 3.8, trim);
    for (x, w, h, cols) in [(-18., 12., 2.24, 8), (-6., 12., 1.14, 8), (4.5, 9., 2.24, 6), (12., 6., 1.14, 4), (19.5, 9., 2.24, 6)]
    {
        glazing(&f, [x, 9.48 + h / 2., 0.032], [w - 0.034, h], [cols, if h > 2. { 4 } else { 2 }], [window, trim], lod);
        if h > 2. {
            f.block(x, 12.63, 0.095, w - 0.06, 0.16, 0.24, trim);
        }
    }
    glazing(&f, [0., 9.12, 0.046], [48., 0.63], [32, if lod == Lod::Near { 6 } else { 2 }], [vent, trim], lod);
    for i in 0..8 {
        let x = -21. + f64::from(i) * 6.;
        glazing(&f, [x, 14.96, 0.026], [5.41, 0.73], [3, if lod == Lod::Near { 5 } else { 1 }], [0x777973, trim], lod);
    }
    if lod == Lod::Near {
        for i in -7..=7 {
            f.face(3. * f64::from(i), 11.18, 0.014, 0.024, 8.66, 0xaba59e);
        }
        for i in 0..5 {
            f.face(0., 11.99 + 0.535 * f64::from(i), 0.023, 48.86, 0.026, 0xb0aca6);
        }
        for i in -5..5 {
            f.block((f64::from(i) + 0.5) * 4.8, 4.48, -0.92, 4.05, 0.054, 0.07, 0x888e8d);
            for u in [1.42, 3.38] {
                f.block(4.8 * f64::from(i) + u, 4.3, -0.91, 0.05, 0.38, 0.056, 0xadb4b3);
            }
        }
    }
}

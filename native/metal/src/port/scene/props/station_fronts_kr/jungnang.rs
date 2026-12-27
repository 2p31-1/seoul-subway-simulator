//! 중랑 1번. 고가 아래 이중 개구부와 석재 기둥. 선로 위 유리 통로는 기존 구조를 쓴다.
use super::{Batch, Frame, Lod, Vector3, sheet};
use std::f64::consts::TAU;

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let tile = 0xd8cfc0;
    let joint = 0x958f87;
    let trim = 0xc4c6c3;
    // 양옆은 두꺼운 직사각 벽. 기둥 뒤 양쪽 통로는 막지 않는다.
    for side in [-1., 1.] {
        let x = side * 9.9;
        f.block(x, 2.55, -2.82, 7.2, 5.1, 5.64, tile);
        f.block(x, 0.24, 0.036, 7.21, 0.48, 0.112, 0x8a8887);
        if lod == Lod::Near {
            for k in 1..6 {
                f.face(side * (6.3 + f64::from(k) * 1.2), 2.78, 0.017, 0.024, 4.58, joint);
            }
            for k in 1..5 {
                f.face(x, 0.48 + 0.92 * f64::from(k), 0.026, 7.18, 0.024, joint);
            }
        }
    }
    f.block(0., 5.92, -2.785, 27., 1.64, 5.71, tile);
    f.block(0., 6.89, -2.72, 27.24, 0.30, 5.96, trim);
    f.block(0., 7.68, -2.72, 27., 1.28, 5.76, 0xafb1ae);
    for i in -6..=6 {
        f.block(f64::from(i) * 2.2, 7.68, 0.244, 0.16, 1.276, 0.196, 0xd1d1ca);
    }
    f.block(0., 8.42, -2.72, 27.3, 0.2, 6.2, 0xe0dfda);
    // 둥근 피복의 세로 이음과 기둥 뿌리. 중앙 기둥은 두 진입로를 가른다.
    let n = if lod == Lod::Near { 16 } else { 10 };
    for x in [-6.13, 0., 6.13] {
        for i in 0..n {
            let point = |j: i32, y: f64| {
                let angle = TAU * f64::from(j) / f64::from(n);
                [x + 0.56 * angle.sin(), y, -0.36 + 0.56 * angle.cos()]
            };
            let band = |lo, hi, col| sheet(&f, [point(i, lo), point(i + 1, lo), point(i + 1, hi), point(i, hi)], col);
            band(0., 0.38, 0x96938f);
            band(0.38, 5.1, if i % 4 == 0 { 0xcfc5b5 } else { 0xe0d7c9 });
            if lod == Lod::Near && (i < 4 || i >= n - 4) {
                for y in [1.67, 3.05, 4.43] {
                    let cut = |j, h| {
                        let [u, v, w] = point(j, h);
                        [x + (u - x) * 1.032, v, -0.36 + (w + 0.36) * 1.032]
                    };
                    sheet(&f, [cut(i, y), cut(i + 1, y), cut(i + 1, y + 0.021), cut(i, y + 0.021)], joint);
                }
            }
        }
    }
    if lod == Lod::Near {
        for i in -10..=10 {
            f.face(f64::from(i) * 1.22, 5.92, 0.095, 0.026, 1.61, joint);
        }
        for j in 0..8 {
            f.block(0., 5.044, -0.35 - f64::from(j) * 0.69, 12.52, 0.113, 0.072, 0x827f78);
        }
        for x in [-3.06, 3.06] {
            f.block(x, 5.023, -2.82, 0.22, 0.15, 5.5, 0xece7cf);
        }
    }
}

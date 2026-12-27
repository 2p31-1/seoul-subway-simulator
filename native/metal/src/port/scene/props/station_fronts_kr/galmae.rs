//! 갈매. 1번 출입 층에서 올려다본 둥근 띠창과 그 아래로 후퇴하는 흰 외피.
use super::{Batch, Frame, Lod, Vector3, glazing, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let metal = 0xc5ccd0;
    let pale = 0xe8e7e1;
    let sand = 0xbfb1a1;
    // 좌우 날개를 물리고, 석재 문틀 위의 은색 외벽에서부터 둥글게 내민다.
    for s in [-1., 1.] {
        f.block(s * 12.25, 1.92, -2.05, 11.5, 3.84, 2.28, pale);
        f.block(s * 6., 1.92, -1.45, 1., 3.84, 2.9, sand);
        f.block(s * 5.02, 1.92, -1.42, 0.97, 3.84, 0.22, metal);
        glazing(&f, [s * 5.02, 1.9, -1.27], [0.96, 3.68], [2, 4], [0x304951, metal], lod);
    }
    f.block(0., 4.56, -1.595, 13.02, 1.44, 3.19, sand);
    f.block(0., 5.18, -2.01, 35.84, 2.68, 2.2, pale);
    // [높이, 돌출] 단면. 어깨를 타고 가는 창살도 같은 절점을 지난다.
    let section = [
        (3.84, -0.91),
        (4.36, 0.04),
        (5.18, 0.68),
        (6.08, 0.92),
        (7.14, 0.93),
        (8.18, 0.81),
        (9.12, 0.45),
        (9.6, -0.28),
        (9.79, -1.64),
        (9.8, -3.18),
    ];
    for (i, pair) in section.windows(2).enumerate() {
        let ((y, z), (h, d)) = (pair[0], pair[1]);
        let glass = (3..6).contains(&i);
        let color = if glass {
            [0x203851, 0x192f44, 0x243e59][i - 3]
        } else if i < 3 {
            0xd1d4d3
        } else {
            pale
        };
        // 아래 세 구간은 중앙 문틀에서 잘라 낸다.
        let inner = if i < 3 { 6.51 } else { 0. };
        for (l, r) in [(-18., -inner), (inner, 18.)] {
            sheet(&f, [[l, y, z], [r, y, z], [r, h, d], [l, h, d]], color);
        }
        for x in [-18., 18.] {
            sheet(&f, [[x, y, z], [x, h, d], [x, h, -3.22], [x, y, -3.22]], 0x9facb1);
        }
        if glass {
            let n = if lod == Lod::Near { 24 } else { 12 };
            for j in 0..=n {
                let x = (f64::from(j) / f64::from(n) - 0.5) * 35.9;
                sheet(
                    &f,
                    [[x - 0.034, y, z + 0.031], [x + 0.034, y, z + 0.031], [x + 0.034, h, d + 0.031], [x - 0.034, h, d + 0.031]],
                    metal,
                );
            }
            f.block(0., y, z + 0.016, 36.12, 0.064, 0.12, metal);
        }
    }
    // 문틀 양옆은 곡면이 앞으로 튀어나온 깊이만큼 접어 막는다.
    for x in [-6.51, 6.51] {
        sheet(&f, [[x, 4.36, 0.04], [x, 5.18, 0.68], [x, 5.18, 0.], [x, 4.36, 0.]], 0xb5b3aa);
    }
    f.block(0., 5.59, -0.104, 13., 0.99, 2.03, 0xd8cfbf);
    // 안으로 들어간 전면의 투명 차양과 흰 가로보. 앞단과 벽 사이에 네 칸을 둔다.
    f.block(0., 3.77, 0.99, 11., 0.14, 2., 0x7096a7);
    for x in [-5.4, -2.7, 0., 2.7, 5.4] {
        f.block(x, 3.68, 0.99, 0.165, 0.19, 2.08, metal);
    }
    for z in [0.14, 1.87] {
        f.block(0., 3.64, z, 11.15, 0.22, 0.18, pale);
    }
    if lod == Lod::Near {
        for i in -5..=5 {
            f.face(f64::from(i) * 1.13, 4.48, 0.022, 0.024, 1.21, 0x897f74);
        }
        f.face(0., 4.44, 0.033, 12.94, 0.026, 0x8c8072);
        for x in [-7.5, 7.5] {
            glazing(&f, [x, 2.48, -0.885], [1.13, 0.82], [2, 1], [0x384947, metal], lod);
        }
    }
}

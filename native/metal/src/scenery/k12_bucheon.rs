//! K1 구일–부개. docs/photo-audit/k1.md 경인선 표의 Commons 사진 대조.
//! 색과 단면은 사진에서 보이는 마감의 근사치다. 치수·간격은 기존 5 m 모듈에
//! 맞춘 것이며 실측값이 아니다. 국소 시설은 대표 한 칸만 표현하고 위치·수량,
//! 사진에 없는 승강장 번호나 과거 난간의 현재 존치 여부는 재구성하지 않는다.
use super::*;

/// Called after the outer-face skip. `deck` already stops at the island seam.
pub(super) fn bay(
    m: &mut Mesh,
    route: &Route,
    stop: &Stop,
    a: Frame,
    b: Frame,
    edge: f32,
    s: f32,
    deck: f32,
    floor: f32,
    roof: f32,
    post: bool,
    bay: i32,
    island: bool,
) {
    if route.code != "K1" {
        return;
    }
    let x = |t: f32| edge + s * t;
    let run = |m: &mut Mesh, t, y, w, h, color| {
        m.beam(a.at(x(t), y, 0.), b.at(x(t), y, 0.), w, h, color);
    };
    // Fit the standard post, including its wider foot and line-colour collar.
    let col = if island { deck * 0.72 } else { 3.37 };
    let jacket = |m: &mut Mesh, low: f32, high: f32, color| {
        if post && col + 0.29 <= deck {
            block(
                m,
                a,
                [x(col), (high + low) * 0.5, 0.],
                [0.58, high - low, 0.63],
                color,
            );
        }
    };
    // Use an unsigned post without a bench (scenery.rs uses slots 4 and 2).
    let feature = post && bay == (stop.length / 80.).round() as i32 * 8;
    let paving = |m: &mut Mesh, tint: u32| {
        level(m, a, b, x(0.85), x(deck), floor + 0.006, GRANITE | tint);
    };
    let canopy = |m: &mut Mesh, sheet, steel| {
        let y = roof - 0.06;
        level(m, a, b, x(0.), x(deck), y, sheet);
        for t in [0.14, deck * 0.5, deck - 0.14] {
            run(m, t, y - 0.1, 0.11, 0.2, steel);
        }
        // Exposed lower flange beneath the shared crossbeam.
        if post {
            block(
                m,
                a,
                [x(deck * 0.5), roof - 0.57, 0.],
                [deck, 0.06, 0.47],
                steel,
            );
        }
    };
    match stop.code.as_str() {
        // Korail_guil_station_platform_1st_floor.jpg (연도 미상): 하층 녹청색
        // 지주와 짙은 처마, 가장자리 둥근 등. 선로 건너 창·상층은 별도 구조.
        "142" => {
            canopy(m, 0x37434a, 0x526766);
            jacket(m, floor + 0.12, roof - 0.54, 0x548081);
            if post {
                let y = roof - 0.6;
                block(m, a, [x(0.57), y - 0.06, 0.], [0.33, 0.12, 0.33], 0x515756);
                circle_column(m, a, x(0.57), y - 0.31, 0.14, 0.19, LIT | 0xe6e4cd);
                circle_column(m, a, x(0.57), y - 0.37, 0.095, 0.06, LIT | 0xdadcca);
            }
        }
        // 20240914_개봉역_승강장.jpg (2024-09-14 파일명): 4·3번 사이.
        // k1_exterior::Gaebong owns both post rows, pitched roof and lights.
        // Pick out the blue folded sheet between its existing pale purlins.
        "143" => {
            paving(m, 0xb6aaa0);
            let ridge = deck * 0.5;
            for end in [-0.24, deck - 0.24] {
                for i in 1..10 {
                    let t = ridge + (end - ridge) * i as f32 / 10.;
                    if t > 0.03 && t < deck - 0.03 {
                        let y = floor + 4.96 - (t - ridge).abs() * 0.14;
                        level(m, a, b, x(t - 0.023), x(t + 0.023), y - 0.025, 0x24466d);
                    }
                }
            }
        }
        // 144oryudong.jpg (2008-09-15): 청록 테두리의 시간표와 밝은 포장.
        // 표의 개별 시각은 읽을 수 없어 행 구분만 표시한다.
        "144" => {
            paving(m, 0xd4d0c8);
            if feature && col > 2.5 {
                let y = floor + 1.53;
                block(m, a, [x(col), y, 1.52], [0.13, 1.46, 2.42], 0x166078);
                block(m, a, [x(col - 0.075), y, 1.52], [0.03, 1.3, 2.25], 0xe2e0d7);
                for row in 0..6 {
                    block(
                        m,
                        a,
                        [x(col - 0.1), y + 0.45 - row as f32 * 0.18, 1.52],
                        [0.025, 0.035, 2.25],
                        if row == 0 { 0x446486 } else { 0xc79d58 },
                    );
                }
            }
        }
        // 20240608_1호선_온수역_승강장.jpg (2024-06-08 파일명): 푸른
        // 지붕과 연녹색 보, 문 위 밝은 가장자리. 채광부 재질은 판정 불가.
        "145" => {
            canopy(m, 0x294b72, 0x99afa2);
            run(m, 0.19, roof - 0.38, 0.18, 0.22, 0xd6ddd9);
            paving(m, 0xb4aaa1);
        }
        // 서울 방면 _MG_3552.png (2023-04-07 게시, 촬영일 미확인)
        // https://m.blog.naver.com/kimhr91/223067926720
        // 중앙 종보에서 처마로 올라가는 청색 판과 회색 사재. 반대편 구조나
        // 급행선 위치는 추론하지 않고 주어진 승차면 폭 안에서만 구성한다.
        "146" => {
            let span = if island { deck } else { deck * 0.5 };
            let mid = x(span);
            let steel = 0x969e9c;
            let y = roof - 0.08 - span * 0.16;
            // Each half owns its half of the spine and central support.
            for wing in [-1., 1.] {
                if island && wing > 0. {
                    break;
                }
                let side = s * wing;
                strip(m, a, b, mid, mid, y, y, side * span, span * 0.16, 0x1d405d);
                run(m, span + wing * 0.13, y - 0.16, 0.26, 0.32, steel);
                for f in [0.32, 0.62, 0.91] {
                    let d = span * f;
                    run(m, span + wing * d, y + d * 0.16 - 0.07, 0.1, 0.14, steel);
                }
                if post {
                    block(
                        m,
                        a,
                        [mid + side * 0.13, (floor + y) * 0.5, 0.],
                        [0.26, y - floor, 0.57],
                        0x808b8a,
                    );
                    let joint = a.at(mid + side * 0.13, y - 0.42, 0.);
                    let tie =
                        |frame: Frame, d: f32| frame.at(mid + side * d, y + d * 0.16 - 0.14, 0.);
                    m.beam(joint, tie(a, span * 0.91), 0.13, 0.12, steel);
                    m.beam(joint, tie(b, span * 0.62), 0.09, 0.1, steel);
                }
            }
            // 146yeokgok.jpg (2008-09-15): 기존 양면 안내판 하단 색띠만 보강.
            if bay % 8 != 3 || deck <= 2.42 {
                return;
            }
            let width = (deck - 0.37).min(3.04);
            let centre = x(0.37 + width * 0.5);
            for face in [-1., 1.] {
                let z = 1.64 + face * 0.087;
                block(m, a, [centre, 4.72, z], [width, 0.15, 0.01], 0x193c79);
                block(
                    m,
                    a,
                    [centre, 4.69, z + face * 0.01],
                    [width - 0.11, 0.046, 0.012],
                    0xffd735,
                );
            }
        }
        // 20260703_1호선_소사역_승강장.jpg (2026-07-03 파일명): 청록 각주,
        // 검은 굽과 황색 띠, 뒤쪽 낮은 흰 칸막이. 내부 용도는 불명.
        "147" => {
            canopy(m, 0x24476a, 0x8d897a);
            jacket(m, floor, floor + 0.2, 0x272c30);
            jacket(m, floor + 0.2, floor + 1.39, 0x84aeac);
            jacket(m, floor + 1.39, floor + 1.55, 0xd39231);
            jacket(m, floor + 1.55, roof - 0.54, 0x84aeac);
            if feature && col > 2.42 {
                block(
                    m,
                    a,
                    [x((col + deck) * 0.5), floor + 0.61, 0.39],
                    [deck - col, 1.22, 0.14],
                    TILE | 0xe0ded9,
                );
            }
        }
        // 20240608_1호선_부천역_승강장.jpg (2024-06-08 파일명): 백색
        // 타일 각주와 검은 굽, 줄무늬 평천장·양옆 선형등, 밝은 바닥의 짙은 삽입재.
        "148" => {
            paving(m, 0xf3f1eb);
            jacket(m, floor, floor + 0.09, 0x292828);
            jacket(m, floor + 0.09, roof - 0.54, TILE | 0xf0ede8);
            let y = roof - 0.57;
            level(m, a, b, x(0.), x(deck), y, 0xb7b2ac);
            for i in 0..10 {
                block(
                    m,
                    a,
                    [x(deck * 0.5), y - 0.013, 0.25 + i as f32 * 0.5],
                    [deck, 0.026, 0.033],
                    0x787575,
                );
            }
            if deck > 1.9 {
                run(m, 1.76, y - 0.08, 0.22, 0.12, 0x555659);
                run(m, 1.76, y - 0.16, 0.14, 0.05, LIT | 0xfffaf2);
            }
            if col > 2.85 {
                block(
                    m,
                    a,
                    [x(col - 0.37), floor + 0.006, 2.5],
                    [0.31, 0.008, 0.41],
                    0x48454a,
                );
            }
        }
        // 149jungdong.jpg (2008-09-15): 기둥 옆 녹색 설비와 회색 하부,
        // 청록 하단과 적색 띠. 기기 종류·맞은편 지붕은 적용하지 않는다.
        "149" => {
            jacket(m, floor, floor + 1.47, 0x426e80);
            jacket(m, floor + 1.47, floor + 1.59, 0xb54352);
            if feature && col > 2.72 {
                block(m, a, [x(col), floor + 1., 0.82], [0.52, 2., 0.95], 0x53a239);
                block(
                    m,
                    a,
                    [x(col - 0.27), floor + 1.21, 0.82],
                    [0.035, 1.17, 0.71],
                    0xc7caba,
                );
                block(
                    m,
                    a,
                    [x(col - 0.27), floor + 0.22, 0.82],
                    [0.035, 0.42, 0.86],
                    0x777c7c,
                );
            }
        }
        // Q490524_Songnae_A02.JPG (2014-08-15): 녹색 보와 검은 기둥 굽,
        // 매점의 녹색 틀·주황색 창면만 표현. 점포 깊이와 현재 영업 여부는 불명.
        "150" => {
            canopy(m, 0x233c4d, 0x61826b);
            jacket(m, floor, floor + 0.18, 0x25292c);
            jacket(m, floor + 0.18, roof - 0.54, 0x78978a);
            if feature && deck > 3. {
                let t = deck - 0.15;
                block(
                    m,
                    a,
                    [x(t), floor + 1.43, 2.5],
                    [0.14, 2.86, 4.18],
                    0x226959,
                );
                for z in [1.16, 2.5, 3.84] {
                    block(
                        m,
                        a,
                        [x(t - 0.08), floor + 1.13, z],
                        [0.04, 2., 1.25],
                        0xd66d37,
                    );
                    block(
                        m,
                        a,
                        [x(t - 0.08), floor + 2.4, z],
                        [0.04, 0.46, 1.25],
                        0x404843,
                    );
                }
            }
        }
        // Bugae_Station_(2).JPG (2014-11-01): 어두운 덮개 아래 가로보,
        // 밝은 타일 기둥과 황갈색 굽. 덮개의 선로 횡단 범위·고가 연결은 미확인.
        "151" => {
            level(m, a, b, x(0.), x(deck), roof - 0.08, 0x363431);
            for z in [1.25, 3.75] {
                block(
                    m,
                    a,
                    [x(deck * 0.5), roof - 0.27, z],
                    [deck, 0.39, 0.24],
                    0x494640,
                );
            }
            jacket(m, floor, floor + 0.17, 0x937957);
            jacket(m, floor + 0.17, roof - 0.54, TILE | 0xe4e1dc);
        }
        _ => {}
    }
}

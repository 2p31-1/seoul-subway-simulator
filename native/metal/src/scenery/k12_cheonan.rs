//! K1S 평택–신창. docs/photo-audit/k1.md P165–P177 및 아래 Commons 파일 직접 대조.
//! P175는 노선 데이터에 없다. 설명과 사진이 다를 때는 보이는 면을 우선한다.
//! 색은 사진의 상대색, 치수와 반복은 공통 5 m 베이 기준이며 실측값이 아니다.
//! 옛 사진의 선로 배치, 안전문 유무, 역번호·인접역 변경은 재현하지 않는다.
use super::*;

// Blue Korail faces on the existing station boards. Use the current stopping
// order, not the pre-Tangjeong names and numbers in the 2014 photographs.
fn blue_board(m: &mut Mesh, route: &Route, stop: &Stop, a: Frame, column: f32, s: f32) {
    let Some(i) = route.stops.iter().position(|st| st.code == stop.code) else {
        return;
    };
    let x = column - s * 0.43;
    let right = -a.f * s;
    let ink = 0xf5f5ed;
    block(m, a, [x, 2.89, 0.], [0.018, 0.83, 3.22], 0x154582);
    let centre = a.at(x - s * 0.019, 2.89, 0.);
    let text = |m: &mut Mesh, name: &str, dx: f32, dy: f32, w, h| {
        inscription(
            m,
            name,
            centre + right * dx + a.up * dy,
            right,
            a.up,
            w,
            h,
            ink,
        );
    };
    text(m, &stop.name, 0., 0.13, 1., 0.32);
    text(m, &stop.code, -0.68, 0.13, 0.31, 0.11);
    for step in [-1, 1] {
        if let Some(other) = route.stops.get(i.wrapping_add_signed(step)) {
            text(m, &other.name, -s * step as f32 * 1.16, -0.035, 0.73, 0.145);
        }
    }
    let toward = if s == stop.side { 1. } else { -1. };
    let tip = centre + a.f * (toward * 1.51) - a.up * 0.2;
    let yellow = 0xf7bc40;
    m.beam(tip - a.f * (toward * 3.02), tip, 0.012, 0.045, yellow);
    m.beam(
        tip,
        tip - a.f * (toward * 0.12) - a.up * 0.12,
        0.012,
        0.045,
        yellow,
    );
}

/// Called after the outer-face exclusion. `deck` already ends at the island axis.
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
    if route.code != "K1S" {
        return;
    }
    let code = stop.code.as_str();
    let x = |d: f32| edge + s * d;
    let column = x(if island { deck * 0.72 } else { 3.37 });
    // Members hung flush (drop = h / 2) would share the roof soffit plane and
    // each other's top faces. Seat runs 3 mm and cross members 8 mm lower.
    let run = |m: &mut Mesh, d, drop: f32, w, h, color| {
        let p = x(d);
        let drop = drop + 0.003;
        m.beam(
            a.at(p, roof - drop, 0.),
            b.at(p, roof - drop, 0.),
            w,
            h,
            color,
        );
    };
    let cross = |m: &mut Mesh, z, drop: f32, h, w, color| {
        block(
            m,
            a,
            [x(deck * 0.5), roof - drop - 0.008, z],
            [deck, h, w],
            color,
        );
    };
    // Finish the common slab below the tactile ribs, leaving the nosing intact.
    let paving = |m: &mut Mesh, color| {
        level(m, a, b, x(0.23), x(deck), floor + 0.008, GRANITE | color);
    };
    let casing = |m: &mut Mesh, color| {
        strip(m, a, b, x(0.275), x(0.275), 3.45, 3.45, 0., 0.45, color);
        strip(m, a, b, x(0.276), x(0.276), 3.48, 3.48, 0., 0.042, 0x203568);
    };

    if post && bay % 8 == 4 && matches!(code, "P167" | "P168" | "P170" | "P171" | "P174") {
        blue_board(m, route, stop, a, column, s);
    }

    // (post finish, round sleeve, transverse rib). Keep the existing foot,
    // bearing and signage positions; no independent row of columns.
    let (paint, round, rib) = match code {
        // 20201003_평택역_승강장.jpg — 2020-10-03. Broad square grid;
        // only its soffit over the platform, not a new roof over the tracks.
        "P165" => {
            paving(m, 0xb8a99f);
            casing(m, 0xe9e8e4);
            for i in 1..4 {
                run(m, deck * i as f32 / 4., 0.13, 0.13, 0.26, 0xadb2ac);
            }
            for z in [1.25, 2.5, 3.75] {
                cross(m, z, 0.09, 0.18, 0.095, 0xbfc3bd);
            }
            (0x605456, false, 0xb5bab5)
        }
        // Seonghwan_Station_Platform_20240720_(2).jpg — 2024-07-20.
        // Glazed back and thin yellow stripe. No extra trackside fence or
        // blue post finish: those are not clear in the linked thumbnail.
        "P166" => {
            run(m, 0.23, 0.17, 0.19, 0.34, 0x899494);
            if !island {
                let p = x(deck - 0.18);
                strip(
                    m,
                    a,
                    b,
                    p,
                    p,
                    floor + 1.,
                    floor + 1.,
                    0.,
                    2.1,
                    crate::mesh::GLASS | 0xc4d2cc,
                );
                run(m, deck - 0.18, roof - floor - 1.32, 0.06, 0.064, 0xe8bd42);
                for z in [0., 2.5] {
                    block(m, a, [p, floor + 1.55, z], [0.074, 3.1, 0.074], 0x879599);
                }
            }
            (0xbabbb4, true, 0xa3adaa)
        }
        // Jiksan_Stn._nameplate.jpg + Jiksan_Stn._platform.jpg — 2014-05-06.
        // Bongmyeong_Stn._Nameplate.jpg + Bongmyeong_Stn._Platform.jpg — 2014-05-06.
        // Q167606_Baebang_A01.JPG — 2014-08-15; Baebang_Stn._platform.jpg — 2014-05-06.
        // The sign closeups alone give no evidence for the roof section.
        "P167" => {
            paving(m, 0xe0d4bd);
            run(m, 0.18, 0.14, 0.15, 0.28, 0x77828b);
            (0xa5a7a3, true, 0x788384)
        }
        "P170" | "P174" => {
            let bong = code == "P170";
            paving(m, if bong { 0xb5afa7 } else { 0xaaa9a1 });
            if !island {
                let p = x(deck - 0.22);
                strip(
                    m,
                    a,
                    b,
                    p,
                    p,
                    floor + 0.32,
                    floor + 0.32,
                    0.,
                    roof - floor - 0.32,
                    crate::mesh::GLASS | if bong { 0x93bcaf } else { 0xa0bfcb },
                );
                for z in [0., 2.5] {
                    block(
                        m,
                        a,
                        [p, (roof + floor) * 0.5, z],
                        [0.1, roof - floor, 0.072],
                        0x687579,
                    );
                }
                for h in [0.32, 1.48, 2.64] {
                    run(m, deck - 0.22, roof - floor - h, 0.075, 0.06, 0x667478);
                }
            }
            if bong {
                run(m, 0.34, 0.16, 0.16, 0.32, 0xb9bfbf);
                (0xc9ccc7, true, 0xb9c0bf)
            } else {
                for d in [0.12, 0.35, 0.58] {
                    run(m, d, 0.06, 0.055, 0.12, 0x939c9d);
                }
                (0xbcc5c6, true, 0x9ba5a7)
            }
        }
        // 2008-11-08_-_Dujeong_Station_Tracks.JPG: distant track ends only.
        // 두정역20200711_191300.jpg — 2020-07-11: boarding side, not the yard.
        // 20210612_두정역_역명판.jpg — 2021-06-12: blue board and green beam.
        "P168" => {
            casing(m, 0xe2e4e0);
            run(m, 0.3, 0.15, 0.18, 0.3, 0x8fa67e);
            (0x9aaf8d, false, 0x94af89)
        }
        // 20240826_천안역_승강장(광운대_방면).jpg — 2024-08-26.
        // Green framing in the linked file, not the red/blue in the audit.
        // Keep that finish on the Gwangwoon Univ. face in either cab direction.
        "P169" => {
            if (s == stop.side) != (route.dir < 0) {
                return;
            }
            paving(m, 0xaaa69b);
            for d in [0.18, deck * 0.56] {
                run(m, d, 0.18, 0.15, 0.36, 0x537967);
                run(m, d, 0.37, 0.24, 0.045, 0x406353);
            }
            casing(m, 0xe7e7e5);
            (0x4e8067, true, 0x537561)
        }
        // 쌍용역20200529_194059.jpg — 2020-05-29. Despite the audit's street
        // description the file shows white uprights and a blue-lined PSD.
        // Q167598_Ssangyong_A01.JPG — 2014-08-15: blue board only.
        "P171" => {
            casing(m, 0xe8e9e6);
            paving(m, 0xc7c2b8);
            for d in [0.22, 0.88] {
                run(m, d, 0.17, 0.1, 0.34, 0xb7c0c2);
            }
            (0xe2e4df, true, 0xc8cecb)
        }
        // 20211209_아산역_1호선_승강장.jpg — 2021-12-09. Grey uprights,
        // blue floor marking and alternating light strips across the roof.
        "P172" => {
            casing(m, 0xebeae7);
            paving(m, 0xb19c90);
            if deck > 2.75 {
                level(m, a, b, x(2.54), x(2.74), floor + 0.014, 0x315f87);
            }
            cross(m, 2.5, 0.035, 0.05, 0.86, LIT | 0xe9ede8);
            for z in [2.04, 2.96] {
                cross(m, z, 0.13, 0.26, 0.08, 0x8c9391);
            }
            (0xc2c5c0, true, 0x929a98)
        }
        // Tangjeong_station_platform_(2).jpg — 2021-12-17.
        // Bright horizontal band above the doors; no inferred luminance.
        "P173" => {
            paving(m, 0xe2dfd7);
            let p = x(0.32);
            strip(
                m,
                a,
                b,
                p,
                p,
                3.91,
                3.91,
                0.,
                0.73,
                crate::mesh::GLASS | 0xcbd7df,
            );
            strip(m, a, b, p, p, 4.64, 4.64, 0., roof - 4.64, TILE | 0xc1c3bd);
            run(m, 0.38, 0.24, 0.12, 0.48, 0x858c88);
            run(m, 1.76, 0.21, 0.21, 0.14, 0xa6aaa7);
            // No clear post section in this view. Leave its cladding alone.
            cross(m, 0., 0.34, 0.45, 0.43, 0x868e8b);
            return;
        }
        // 온양온천역-20200705_200149.jpg — 2020-07-05. High platform only:
        // white header, dark blue line, exposed lattice above. No post visible.
        "P176" => {
            casing(m, 0xf1f0eb);
            if bay % 4 == 2 {
                inscription(
                    m,
                    &stop.name,
                    a.at(x(0.294), 3.72, 2.5),
                    a.f * s,
                    a.up,
                    1.,
                    0.18,
                    0x21252b,
                );
            }
            for d in [deck * 0.24, deck * 0.76] {
                for drop in [0.05, 0.45] {
                    run(m, d, drop, 0.09, 0.08, 0x807c70);
                }
                let node = |i: i32| {
                    let y = roof - if i % 2 == 0 { 0.05 } else { 0.45 };
                    a.at(x(d), y, 0.).lerp(b.at(x(d), y, 0.), i as f32 / 10.)
                };
                for i in 0..10 {
                    m.beam(node(i), node(i + 1), 0.04, 0.04, 0x79776b);
                }
            }
            return;
        }
        // 신창역_승강장.JPG — 2009-06. Rounded haunch at the post, grey
        // soffit and round shafts. Do not reinstate the old trackside fence.
        "P177" => {
            paving(m, 0xa29f99);
            for d in [0.09, deck * 0.43, deck * 0.9] {
                run(m, d, 0.09, 0.095, 0.18, 0x959b99);
            }
            if post {
                let point = |i: i32| {
                    let t = i as f32 / 6.;
                    a.at(x(deck * 0.72 * t), roof - 0.57 - 0.49 * t.powi(4), 0.)
                };
                for i in 0..6 {
                    m.beam(point(i), point(i + 1), 0.29, 0.19, 0xaeb4b1);
                }
            }
            (0xcdd1cd, true, 0xa7aeac)
        }
        _ => return,
    };
    if post {
        cross(m, 0., 0.34, 0.45, 0.43, rib);
        if round {
            // Clear the corners of the 0.51 × 0.57 core; stop short of the
            // sign face and leave the existing shoe visible below.
            circle_column(
                m,
                a,
                column,
                floor + 0.68,
                0.407,
                roof - floor - 0.68,
                paint,
            );
        } else {
            block(
                m,
                a,
                [column, (floor + 0.68 + roof) * 0.5, 0.],
                [0.54, roof - floor - 0.68, 0.59],
                paint,
            );
        }
    } else {
        cross(m, 0., 0.12, 0.24, 0.14, rib);
    }
}

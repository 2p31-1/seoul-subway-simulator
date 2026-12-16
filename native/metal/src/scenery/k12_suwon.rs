//! Boarding-face finishes only, after the caller's `outer` skip. References:
//! docs/photo-audit/k1.md and the Commons photographs named below unless noted.
//! Colours and profiles are visual approximations, not measurements. Reuse the
//! existing five-metre grid, post rows, seating, doors and wall backing. `deck`
//! ends at the centre of an island; never mirror across it or add a wall there.
use super::*;

#[allow(clippy::too_many_arguments)]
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
    if !matches!(route.code.as_str(), "K1S" | "K1D") || deck < 1.18 {
        return;
    }
    let x = |t: f32| edge + s * t;
    let column = if island { deck * 0.72 } else { 3.37 };
    let run = |m: &mut Mesh, t, y, w, h, color| {
        m.beam(a.at(x(t), y, 0.), b.at(x(t), y, 0.), w, h, color);
    };
    let skin = |m: &mut Mesh, t, y, h, color| {
        strip(m, a, b, x(t), x(t), y, y, 0., h, color);
    };
    let soffit = |m: &mut Mesh, field, rib| {
        level(m, a, b, x(0.), x(deck), roof - 0.045, field);
        // Narrow folds parallel to the edge, below the generic flat roof.
        let n = (deck / 0.25).floor() as i32;
        for i in 0..n {
            let t = (i as f32 + 0.5) * deck / n as f32;
            strip(
                m,
                a,
                b,
                x(t),
                x(t),
                roof - 0.045,
                roof - 0.045,
                s * 0.045,
                -0.045,
                rib,
            );
        }
    };
    let frame = |m: &mut Mesh, color| {
        run(m, column, roof - 0.23, 0.24, 0.42, color);
        if post {
            block(
                m,
                a,
                [x(deck * 0.5), roof - 0.56, 0.],
                [deck, 0.12, 0.52],
                color,
            );
        }
    };
    let jacket = |m: &mut Mesh, color| {
        if post && deck - column >= 0.30 {
            block(
                m,
                a,
                [x(column), (floor + roof) * 0.5, 0.],
                [0.58, roof - floor, 0.64],
                color,
            );
        }
    };
    let windows = |m: &mut Mesh, sill: f32, top: f32, frame: u32| {
        if island {
            return;
        }
        // Retain the common opaque windbreak behind the glazing.
        skin(
            m,
            deck - 0.075,
            sill,
            top - sill,
            crate::mesh::GLASS | 0xb5c8c6,
        );
        for y in [sill, sill + (top - sill) * 0.35, top] {
            run(m, deck - 0.10, y, 0.07, 0.065, frame);
        }
        for z in [0., 2.5] {
            block(
                m,
                a,
                [x(deck - 0.10), (sill + top) * 0.5, z],
                [0.08, top - sill, 0.075],
                frame,
            );
        }
    };
    // Face the existing wide nameplate, rather than installing another row.
    // Omit directional arrowheads and destinations: not verified for both sides.
    let blue_board = |m: &mut Mesh, yellow: bool| {
        if bay % 8 != 4 || column < 0.5 {
            return;
        }
        let p = column - 0.44;
        // Stop short of the shared plate's station number, lettered at
        // z = s * (1.14 +- 0.305) and 0.415 m in from the post: the board
        // spans z = s * (-1.615 .. 0.795) and leaves the number exposed.
        let (z, length) = (-s * 0.41, 2.41);
        block(m, a, [x(p), 2.89, z], [0.038, 0.84, length], 0x254984);
        if yellow {
            block(
                m,
                a,
                [x(p - 0.026), 2.70, z],
                [0.012, 0.045, length - 0.05],
                0xeab83e,
            );
        }
        inscription(
            m,
            &stop.name,
            a.at(x(p - 0.032), 3.02, z),
            -a.f * s,
            a.up,
            1.9,
            0.32,
            0xf4f4e9,
        );
    };

    match stop.code.as_str() {
        // Q137229_Dangjeong_A01.jpg (2014-07-03): framed panes behind blue sign.
        // Korail_Line_1_train_at_Dangjeong.JPG (2012-10-05): pale ribbed underside.
        "P151" => {
            windows(m, floor + 1., roof - 0.45, 0x959e9c);
            soffit(m, 0xd6d5cb, 0x9c9f9c);
            blue_board(m, true);
        }
        // 1호선_uiwang_platform.JPG (2013-02-23): dark underside with parallel
        // cable runs and deep cross members. No additional roads or catenary.
        "P152" => {
            frame(m, 0x405c4a);
            jacket(m, 0x466450);
            for t in [0.66, 0.79, 0.92] {
                run(m, t, roof - 0.23, 0.065, 0.085, 0x464a49);
            }
        }
        // 20230712_성균관대역_승강장.jpg (2023-07-12, filename): green posts
        // and rafters, contrasting grey corrugations; train obscures far side.
        "P153" => {
            soffit(m, 0xb4b5ae, 0x747e79);
            frame(m, 0x487954);
            jacket(m, 0x52835c);
            if post && deck - column >= 0.32 {
                block(
                    m,
                    a,
                    [x(column), floor + 0.34, 0.],
                    [0.64, 0.68, 0.70],
                    0x599456,
                );
                for (h, tint) in [(2.03, 0xd5ab42), (2.13, 0xaf6540)] {
                    block(m, a, [x(column), floor + h, 0.], [0.60, 0.10, 0.66], tint);
                }
            }
        }
        // 수원_화서역_섬_플랫폼.jpg (2026-11-16): stairs and segmented white
        // hood are across the tracks, not assigned to this boarding face.
        // Hwaseo_Station_column.jpg (2017-03-25): teal upright and yellow bands.
        "P154" => {
            jacket(m, 0x508e94);
            if post && deck - column >= 0.30 {
                for y in [1.03, 1.12] {
                    block(
                        m,
                        a,
                        [x(column), floor + y, 0.],
                        [0.60, 0.05, 0.66],
                        0xe3b63a,
                    );
                }
            }
        }
        // Korail-P155-Suwon-station-platform-20181127-111254.jpg (2018-11-27,
        // filename): green curved haunches, pale roof ribs and blue board.
        "P155" => {
            soffit(m, 0xd7d6c9, 0x969d94);
            jacket(m, 0xe3e5da);
            blue_board(m, false);
            run(m, column, roof - 0.34, 0.40, 0.63, 0x65896d);
            if post {
                for end in [0.10, deck - 0.10] {
                    let arch = |i: i32| {
                        let u = i as f32 / 6.;
                        a.at(
                            x(column + (end - column) * u),
                            roof - 0.62 - 0.90 * (1. - u).powi(3),
                            0.,
                        )
                    };
                    for i in 0..6 {
                        m.beam(arch(i), arch(i + 1), 0.33, 0.15, 0x588261);
                    }
                }
            }
        }
        // Korail-P156-Seryu-station-platform-20191021-150330.jpg (2019-10-21,
        // filename): white supports, low rail. Do not bake shadows into paving
        // or cut away the shared wall to simulate the open background.
        "P156" => {
            jacket(m, 0xe5e4dd);
            frame(m, 0x73695c);
            blue_board(m, true);
            if !island {
                for h in [0.44, 0.76, 1.05] {
                    run(m, deck - 0.17, floor + h, 0.06, 0.052, 0x9caaab);
                }
                for z in [0., 2.5] {
                    block(
                        m,
                        a,
                        [x(deck - 0.17), floor + 0.53, z],
                        [0.07, 1.06, 0.07],
                        0xb7bfbd,
                    );
                }
            }
        }
        // Korail-P157-Byeongjeom-station-platform-20181127-104600.jpg
        // (2018-11-27, filename): brown square frames in grey paving,
        // pale blue-green centre steelwork and dark roof. Do not move posts.
        "P157" => {
            soffit(m, 0x675f57, 0x474842);
            frame(m, 0x779592);
            jacket(m, 0x84a6a8);
            if deck > 2.42 {
                let y = floor + 0.006;
                level(m, a, b, x(0.85), x(deck), y, GRANITE | 0xa6a09c);
                let p = |t, u| a.at(x(t), y + 0.005, 0.).lerp(b.at(x(t), y + 0.005, 0.), u);
                let w = (deck - 0.88).min(2.4) / 4.;
                for i in 0..4 {
                    for j in 0..4 {
                        if (1..3).contains(&i) && (1..3).contains(&j) {
                            continue;
                        }
                        let t = deck - i as f32 * w;
                        let u = 0.5 + (j as f32 - 2.) * w / 5.;
                        let v = u + w / 5. - 0.002;
                        m.quad(
                            p(t, u),
                            p(t, v),
                            p(t - w + 0.01, v),
                            p(t - w + 0.01, u),
                            GRANITE | 0x92776a,
                        );
                    }
                }
            }
        }
        // Korail-P157-1-Seodongtan-station-platform-20191021-153142.jpg
        // (2019-10-21, filename): round white posts with dark feet, warm ribs.
        // No stair opening: neither chainage nor a deck cutout is available.
        "P157-1" => {
            soffit(m, 0xb7ad96, 0x807966);
            frame(m, 0x928b79);
            blue_board(m, true);
            if post && deck - column >= 0.44 {
                circle_column(m, a, x(column), floor, 0.43, roof - floor - 0.55, 0xe1e0d9);
                circle_column(m, a, x(column), floor, 0.44, 0.24, 0x414441);
            }
        }
        // 202403_Tracks_and_Platforms_of_Sema_Station.jpg (2024-03-18):
        // sky2788.tistory.com/230, 2603C146532069250C, 26714B465320692613
        // (EXIF 2014-02-02): blue posts and green crossmembers. The overhead
        // light strip above the tracks lies outside the boarding face.
        "P158" => {
            frame(m, 0x477747);
            jacket(m, 0x22637a);
            blue_board(m, true);
        }
        // Osandaesta.jpg (2013-07-27) shows only the plaza. Platform evidence:
        // sky2788.tistory.com/231, 2452F83453206BA611 and 2461C63453206BA70D
        // (EXIF 2014-02-02): green framing, small square base tiles and glazing.
        "P159" => {
            windows(m, floor + 1.14, roof - 0.43, 0x758480);
            frame(m, 0x4d873d);
            jacket(m, 0x579148);
            soffit(m, 0xbac7a9, 0x738565);
            blue_board(m, true);
            if !island {
                skin(m, deck - 0.08, floor, 1.14, 0xc5c7c1);
                for i in 1..8 {
                    skin(m, deck - 0.09, floor + i as f32 * 0.14, 0.009, 0x898f8a);
                }
                for i in 0..36 {
                    let z = i as f32 * 5. / 36.;
                    let p = a.at(x(deck - 0.095), floor, z);
                    let q = p + a.f * 0.009;
                    m.quad(p, q, q + a.up * 1.14, p + a.up * 1.14, 0x898f8a);
                }
            }
        }
        // 20260905_오산역_전철_승강장.jpg (2026-09-05, filename): two rows
        // of square tiled piers, dark bases and flat panel joints. Do not
        // project the high windows onto an island centreline.
        "P160" => {
            level(m, a, b, x(0.), x(deck), roof - 0.06, 0x767978);
            level(m, a, b, x(0.85), x(deck), floor + 0.006, GRANITE | 0x828181);
            for i in 1..=4 {
                let t = deck * i as f32 / 5.;
                level(m, a, b, x(t), x(t + 0.022), roof - 0.07, 0x878983);
            }
            jacket(m, 0xd7d6cb);
            if post && deck - column >= 0.30 {
                block(
                    m,
                    a,
                    [x(column), floor + 0.16, 0.],
                    [0.60, 0.32, 0.66],
                    0x575956,
                );
                for i in 1..=4 {
                    let y = floor + (roof - floor) * i as f32 / 5.;
                    let (height, tint) = if i == 3 {
                        (0.16, 0xa66a55)
                    } else {
                        (0.022, 0x797971)
                    };
                    block(m, a, [x(column), y, 0.], [0.59, height, 0.65], tint);
                }
            }
        }
        // Korail_Gyeongbu_Line_Jinwi_Station5.jpg (2008-10-10): direction
        // board only. Station6.jpg (same date) shows green beam, pipes and
        // window frame; do not reproduce the old platform number.
        "P161" => {
            blue_board(m, true);
            windows(m, floor + 1.15, roof - 0.55, 0x77907c);
            run(m, 1.42, roof - 0.28, 0.28, 0.47, 0x43793f);
            for dy in [0.16, 0.25, 0.34] {
                run(m, 1.24, roof - dy, 0.072, 0.064, 0x62905f);
            }
        }
        // 송탄역_승강장_스크린도어.jpg (2026-09-16): green structure and
        // white header with thin blue lower edge. No door numbering inferred.
        "P162" => {
            frame(m, 0x56805d);
            jacket(m, 0x63906a);
            skin(m, 0.28, 3.46, 0.43, 0xe7e8e5);
            skin(m, 0.29, 3.46, 0.033, 0x26406a);
            level(m, a, b, x(0.85), x(deck), floor + 0.006, GRANITE | 0x9e9d98);
        }
        // Seojeong-ri_Station_3.JPG (2005-09-04): blue sign, yellow rule.
        // 202403_Tracks_at_Seojeong-ri_Station.jpg (2024-03-18): green
        // fascia and splayed braces. No transfer of historical stopping data.
        "P163" => {
            blue_board(m, true);
            skin(m, 0.04, roof - 0.35, 0.35, 0x569564);
            frame(m, 0x577d61);
            if post {
                for t in [0.18, deck - 0.18] {
                    m.beam(
                        a.at(x(column), roof - 1.28, 0.),
                        a.at(x(t), roof - 0.56, 0.),
                        0.19,
                        0.17,
                        0x638568,
                    );
                }
            }
        }
        // 202403_Southbound_Line_1_Platform_of_PyeongtaekJije_Station.jpg
        // (2024-03-18): southbound only. No SRT or northbound extrapolation.
        "P164" if !island && s == -(route.dir as f32) => {
            windows(m, floor + 1.12, roof - 0.44, 0x697975);
            skin(m, deck - 0.08, floor, 1.12, 0xb7bab5);
            soffit(m, 0xb9beb0, 0x7b8577);
            frame(m, 0x64886a);
            jacket(m, 0x719779);
            blue_board(m, true);
        }
        _ => {}
    }
}

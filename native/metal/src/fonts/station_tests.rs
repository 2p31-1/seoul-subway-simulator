//! Build-time station-name artwork against the run-time lettering path.
use super::*;
use crate::Mesh;

fn mesh(draw: impl FnOnce(&mut Mesh)) -> Vec<u8> {
    let mut m = Mesh::default();
    draw(&mut m);
    bytemuck::cast_slice(&m.vertices).to_vec()
}

fn sign(m: &mut Mesh, style: Option<Style>, text: &str, size: f32) {
    name(
        m,
        style,
        text,
        Vec3::ZERO,
        Vec3::X,
        Vec3::Y,
        2.,
        0.3,
        0x22272b,
        size,
    );
}

fn letters(m: &mut Mesh, face: &FontArc, text: &str, size: f32) {
    lettering(
        m,
        face,
        text,
        Vec3::ZERO,
        Vec3::X,
        Vec3::Y,
        2.,
        0.3,
        0x22272b,
        size,
    );
}

// Built with SEOUL_METAL_STATION_ART=0: the missing-face build.
fn disabled() -> bool {
    option_env!("SEOUL_METAL_STATION_ART") == Some("0")
}

// The build machine is the test machine, so a local face means artwork.
fn local(style: Style) -> bool {
    !disabled() && installed(style.files()).is_some()
}

#[test]
fn line_one_plates_follow_the_korail_exceptions() {
    // Seoul Metro's underground Line 1 (124 Cheongnyangni–132 City Hall)
    // and the underground Seoul Station platforms use Seoul Namsan.
    for code in ["124", "131", "132"] {
        assert!(!korail_plates("K1", code, true), "{code}");
        assert_eq!(station_style("K1", true), Some(Style::Seoul));
    }
    assert!(!korail_plates("K1", "133", true));
    assert!(korail_plates("K1", "133", false));
    // Underground Gwangmyeong (P144-1) still carries the Korail plates.
    assert!(korail_plates("K1G", "P144-1", true));
    assert_eq!(station_style("K1G", false), Some(Style::Korail));
    // Korail lines are Korail in tunnels too; Metro lines never are.
    assert_eq!(station_style("Kd", true), Some(Style::Korail));
    assert_eq!(station_style("K4", false), Some(Style::Seoul));
    assert_eq!(station_style("K9", true), None);
    assert_eq!(rules::plate_paths("K1", "141"), ["K1S", "K1", "K1G", "K1"]);
}

#[test]
fn selection_comes_from_the_route_data() {
    let wanted: Vec<_> = requested().collect();
    let has = |style, size, text| wanted.contains(&(style, size, text));
    // Joint stations: one name, both faces where both operators sign it.
    // 서울역: Metro plates at the underground 133 (the exported platforms
    // are all in tunnel, so no Korail plate) and 426; Korail as 남영's
    // neighbour and on the Gyeongui-Jungang nameplate.
    assert!(has(Style::Seoul, 24., "서울역"));
    assert!(!has(Style::Korail, PLATE_MAIN, "서울역"));
    assert!(has(Style::Korail, PLATE_SMALL, "서울역"));
    assert!(has(Style::Korail, 24., "서울역"));
    // 청량리 (124) is Metro on Line 1 but 회기's Korail plate names it.
    assert!(has(Style::Seoul, 24., "청량리"));
    assert!(!has(Style::Korail, PLATE_MAIN, "청량리"));
    assert!(has(Style::Korail, PLATE_SMALL, "청량리"));
    assert!(has(Style::Korail, PLATE_MAIN, "광명")); // P144-1 underground
    assert!(has(Style::Korail, PLATE_SMALL, "금천구청")); // its neighbour
    // Guro's faces read three services' neighbours.
    for near in ["신도림", "구일", "가산디지털단지"] {
        assert!(has(Style::Korail, PLATE_SMALL, near), "{near}");
    }
    assert!(has(Style::Seoul, 24., "종각")); // 131: Metro, not a plate
    assert!(!has(Style::Korail, PLATE_MAIN, "종각"));
    assert!(!has(Style::Korail, PLATE_SMALL, "종각"));
    assert!(has(Style::Korail, 24., "수원")); // Suin-Bundang nameplate
    assert!(has(Style::Seoul, INSCRIPTION, "여의나루"));
    // Only station names from the data: no wayfinding copy, line labels
    // or stop numbers.
    let stops: Vec<_> = crate::Route::catalog()
        .into_iter()
        .flat_map(|r| r.stops.into_iter().map(|s| s.name))
        .collect();
    for (_, _, text) in &wanted {
        assert!(stops.iter().any(|s| s == text), "{text}");
    }
    for text in ["나가는 곳", "갈아타는 곳", "의정부선", "경의중앙"] {
        assert!(!wanted.iter().any(|w| w.2 == text), "{text}");
    }
    let leds = requested_leds();
    assert!(leds.contains(&"영등포") && leds.contains(&"광명"));
}

#[test]
fn baked_names_match_the_installed_faces() {
    let mut report = Vec::new();
    for style in Style::ALL {
        let wanted: Vec<_> = requested().filter(|w| w.0 == style).collect();
        let baked: Vec<_> = baked().filter(|b| b.0 == style).collect();
        report.push(format!(
            "{style:?}: {} of {} names baked",
            baked.len(),
            wanted.len()
        ));
        if !local(style) {
            assert!(baked.is_empty(), "{style:?} baked without a local face");
            continue;
        }
        let face = style.face();
        for &(_, size, text) in &wanted {
            // Every name the face can set must be baked, nothing skipped.
            assert_eq!(
                bake::covers(face, text),
                baked.contains(&(style, size, text)),
                "{style:?} {size} {text}"
            );
        }
        for &(_, size, text) in &baked {
            let art = station_art(style, size, text).unwrap();
            let live = bake::label(face, text, size).unwrap();
            assert_eq!((art.width, art.height), (live.width, live.height), "{text}");
            assert!(art.spans().eq(live.spans.iter().copied()), "{text}");
            // The drawn quads are the very ones `lettering` emits.
            assert_eq!(
                mesh(|m| sign(m, Some(style), text, size)),
                mesh(|m| letters(m, face, text, size)),
                "{text}"
            );
        }
    }
    let leds = requested_leds();
    let lit: Vec<_> = baked_leds().collect();
    report.push(format!(
        "Korail LED: {} of {} destinations baked",
        lit.len(),
        leds.len()
    ));
    if local(Style::Korail) {
        assert_eq!(lit, leds);
        for text in leds {
            let cells: Vec<_> = text
                .chars()
                .map(|ch| led_cell(Style::Korail.face(), ch))
                .collect();
            assert_eq!(led(text).unwrap(), cells, "{text}");
        }
    } else {
        assert!(lit.is_empty());
    }
    println!("{}", report.join("\n"));
}

#[test]
fn unbaked_text_falls_back_to_lettering() {
    // Another size, free text and a non-signage style: run-time path,
    // identical to calling `lettering` with the style's (fallback) face.
    for (style, text, size) in [
        (Style::Seoul, "서울역", 31.),
        (Style::Korail, "갈아타는 곳", PLATE_MAIN),
        (Style::Korail, "의정부선", PLATE_SMALL),
    ] {
        assert!(station_art(style, size, text).is_none());
        assert_eq!(
            mesh(|m| sign(m, Some(style), text, size)),
            mesh(|m| letters(m, style.face(), text, size))
        );
    }
    assert_eq!(
        mesh(|m| sign(m, None, "개화", 24.)),
        mesh(|m| letters(m, Weight::Bold.face(), "개화", 24.))
    );
    // A syllable missing from the face switches the whole label to the
    // system face, so mixed-face names never appear.
    let rare = "똠뷁";
    if !bake::covers(Style::Korail.face(), rare) {
        assert!(!mesh(|m| sign(m, Some(Style::Korail), rare, 24.)).is_empty());
    }
    assert!(led("행").is_none());
}

#[test]
fn joint_stations_keep_both_faces() {
    for style in Style::ALL {
        if !local(style) {
            return;
        }
    }
    for (text, korail_size) in [
        ("서울역", 24.),
        ("금정", PLATE_MAIN),
        ("청량리", PLATE_SMALL),
    ] {
        let korail = station_art(Style::Korail, korail_size, text).unwrap();
        let seoul = station_art(Style::Seoul, 24., text).unwrap();
        assert!(!korail.spans().eq(seoul.spans()), "{text}");
    }
}

// STATION_ART_PREVIEW=/path/preview.png cargo test --lib station_art_preview
// -- --ignored: the quads each sign emits, rasterized flat. Left, what the
// app draws (artwork where baked); right, the same box from the bold UI
// face, i.e. the app built without the signage faces.
#[test]
#[ignore = "writes a PNG; set STATION_ART_PREVIEW"]
fn station_art_preview() {
    let Some(path) = std::env::var_os("STATION_ART_PREVIEW") else {
        return;
    };
    let rows: [(Option<Style>, &str, f32, f32, f32); 9] = [
        (Some(Style::Seoul), "서울역", 24., 2.2, 0.373),
        (Some(Style::Korail), "서울역", 24., 2.2, 0.373),
        (Some(Style::Korail), "금정", PLATE_MAIN, 2.2, 0.373),
        (Some(Style::Seoul), "금정", 24., 2.2, 0.373),
        (
            Some(Style::Korail),
            "가산디지털단지",
            PLATE_MAIN,
            2.2,
            0.373,
        ),
        (Some(Style::Korail), "청량리", PLATE_SMALL, 2.2, 0.25),
        (Some(Style::Seoul), "여의나루", INSCRIPTION, 2.2, 0.373),
        (
            Some(Style::Seoul),
            "인천공항2터미널",
            INSCRIPTION,
            2.2,
            0.373,
        ),
        (Some(Style::Korail), "수원", 24., 2.2, 0.373),
    ];
    let (scale, pitch) = (240., 0.5);
    let (width, height) = (
        (4.8 * scale) as usize,
        (rows.len() as f32 * pitch * scale) as usize,
    );
    let mut image = vec![255u8; width * height * 3];
    for (i, &(style, text, size, w, h)) in rows.iter().enumerate() {
        let y = -(i as f32 + 0.5) * pitch;
        let mut m = Mesh::default();
        let (left, right) = (Vec3::new(1.2, y, 0.), Vec3::new(3.6, y, 0.));
        name(
            &mut m,
            style,
            text,
            left,
            Vec3::X,
            Vec3::Y,
            w,
            h,
            0x1a1a1a,
            size,
        );
        lettering(
            &mut m,
            Weight::Bold.face(),
            text,
            right,
            Vec3::X,
            Vec3::Y,
            w,
            h,
            0x7a3020,
            size,
        );
        for quad in m.vertices.chunks_exact(4) {
            let p: Vec<Vec3> = quad.iter().map(|v| Vec3::from_array(v.position)).collect();
            let lo = p.iter().fold(Vec3::splat(f32::MAX), |a, b| a.min(*b)) * scale;
            let hi = p.iter().fold(Vec3::splat(f32::MIN), |a, b| a.max(*b)) * scale;
            let ink = quad[0].color.to_be_bytes();
            for py in (-hi.y).round() as usize..(-lo.y).round() as usize {
                for px in lo.x.round() as usize..hi.x.round() as usize {
                    image[(py * width + px) * 3..][..3].copy_from_slice(&ink[1..]);
                }
            }
        }
        let baked = style.and_then(|s| station_art(s, size, text)).is_some();
        println!(
            "{style:?} {size} {text}: {}",
            if baked { "artwork" } else { "run time" }
        );
    }
    let file = std::fs::File::create(path).unwrap();
    let mut png = png::Encoder::new(std::io::BufWriter::new(file), width as u32, height as u32);
    png.set_color(png::ColorType::Rgb);
    png.write_header()
        .unwrap()
        .write_image_data(&image)
        .unwrap();
}

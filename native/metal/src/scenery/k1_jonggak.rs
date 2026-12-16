use super::{Frame, GRANITE, LIT, Mesh, STEEL, block, level, strip};

// 131 종각 — Commons: Seoul-metro-131-Jonggak-station-platform-20181125-171906.jpg
// Repeat finishes and fittings, not the stairs and exit signs at the photographed bay.
pub(super) fn bay(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    s: f32,
    deck: f32,
    floor: f32,
    roof: f32,
    post: bool,
) {
    let x = |inset: f32| edge + s * inset;
    let band = |m: &mut Mesh, inset, y, h, color| {
        strip(m, a, b, x(inset), x(inset), y, y, 0., h, color);
    };
    // Grey paving below the shared tactile strips, buff stone over dark skirting.
    let ceiling = (floor + 3.6).min(roof);
    let height = ceiling - floor;
    // Keep the granite shader's reflected light strip; distinguish the
    // paler polished boarding lane from the dark border by the pillars.
    for (l, r, color) in [
        (0.23, 3.0, 0xbcb9b5),
        (3.0, 3.1, 0x585655),
        (3.1, deck, 0xa8a49d),
    ] {
        level(m, a, b, x(l), x(r), floor + 0.007, GRANITE | color);
    }
    band(m, deck - 0.08, floor, height, GRANITE | 0xc7bda5);
    band(m, deck - 0.1, floor, 0.16, 0x29242a);
    for z in [0., 1.25, 2.5, 3.75] {
        block(
            m,
            a,
            [x(deck - 0.09), floor + 0.5 * height, z],
            [0.012, height, 0.012],
            0x756d60,
        );
    }
    let course = height / 5.;
    for i in 1..5 {
        band(m, deck - 0.09, floor + course * i as f32, 0.012, 0x756d60);
    }

    // Exposed services and paired fluorescent tubes below a dark ceiling.
    level(m, a, b, x(0.24), x(deck), ceiling, 0x343336);
    for inset in [0.5, 1.96, 2.12, 2.24] {
        band(m, inset, ceiling - 0.17, 0.17, STEEL);
        level(m, a, b, x(inset), x(inset + 0.07), ceiling - 0.17, STEEL);
    }
    for inset in [1.22, deck - 0.92] {
        let y = ceiling - 0.35;
        for z in [0.5, 4.5] {
            block(m, a, [x(inset), y + 0.18, z], [0.024, 0.36, 0.024], STEEL);
        }
        block(m, a, [x(inset), y, 2.5], [0.24, 0.055, 4.95], 0x56565b);
        for offset in [-0.055, 0.055] {
            block(
                m,
                a,
                [x(inset + offset), y - 0.05, 2.5],
                [0.045, 0.045, 4.86],
                LIT | 0xf9faff,
            );
        }
    }

    if post {
        // Commons 20240413_종각역_승강장.jpg. Keep the double-sided
        // direction board between the doors and pier, off the black
        // station-name boards (those hang in non-post bays).
        if board_post(a) {
            direction_board(m, a, x(1.68), s, floor, ceiling);
        }
        // Keep the shared nameplate clear of the stone courses. The surface
        // conduit runs down the end face rather than the track-facing side.
        let column = x(3.37);
        let mid = floor + height * 0.5;
        block(m, a, [column, mid, 0.], [0.58, height, 0.62], 0x665d50);
        for i in 0..5 {
            block(
                m,
                a,
                [column, floor + (i as f32 + 0.5) * course, 0.],
                [0.6, course - 0.012, 0.64],
                GRANITE | 0xbeb197,
            );
        }
        block(m, a, [column, mid, 0.34], [0.028, height, 0.028], STEEL);
        for h in [0.32, 1.42, 2.52] {
            block(
                m,
                a,
                [column, floor + h, 0.34],
                [0.056, 0.025, 0.04],
                0x616263,
            );
        }
    }
}

// Jonggak runs east-west. Use the nearest piers to three fixed positions
// along the platform, so changing cab direction does not swap the signs.
fn board_post(a: Frame) -> bool {
    [410., 460., 510.].iter().any(|x| (a.p.x - x).abs() < 5.)
}

fn destinations(a: Frame, s: f32) -> &'static str {
    if (a.r * s).z < 0. {
        "동대문·청량리·광운대·연천"
    } else {
        "시청·서울역·용산·구로"
    }
}

fn direction_board(m: &mut Mesh, a: Frame, x: f32, s: f32, floor: f32, ceiling: f32) {
    let text = destinations(a, s);
    let y = floor + 2.72;
    let drop = ceiling - y - 0.24;
    for dx in [-0.99, 0.99] {
        block(
            m,
            a,
            [x + dx, ceiling - drop * 0.5, 0.],
            [0.035, drop, 0.035],
            STEEL,
        );
    }
    block(m, a, [x, y, 0.], [2.63, 0.48, 0.14], 0x27272a);
    block(m, a, [x, y, 0.], [2.56, 0.41, 0.16], 0xfffcf5);
    let face = crate::fonts::seoul();
    for side in [-1., 1.] {
        let p = a.at(x, y, -side * 0.09);
        let right = a.r * side;
        let badge = p - right * 1.07;
        for i in 0..8 {
            let point = |angle: f32| {
                let (sin, cos) = angle.sin_cos();
                badge + (right * cos + a.up * sin) * 0.165
            };
            let angle = i as f32 * std::f32::consts::FRAC_PI_4;
            m.quad(
                badge,
                point(angle),
                point(angle + std::f32::consts::FRAC_PI_8),
                point(angle + std::f32::consts::FRAC_PI_4),
                0x123e91,
            );
        }
        crate::fonts::lettering(
            m,
            face,
            "1",
            badge - a.f * side * 0.008,
            right,
            a.up,
            0.14,
            0.24,
            LIT | 0xffffff,
            20.,
        );
        crate::fonts::lettering(
            m,
            face,
            text,
            p + right * 0.2,
            right,
            a.up,
            1.98,
            0.19,
            0x16151a,
            20.,
        );
    }
}

#[test]
fn boards_follow_both_platforms_across_services() {
    for route in crate::Route::catalog()
        .into_iter()
        .filter(|r| matches!(r.code.as_str(), "K1" | "K1S" | "K1D"))
    {
        let stop = route.stops.iter().find(|s| s.code == "131").unwrap();
        let start = ((stop.d - stop.length * 0.5) / 5.).round() * 5.;
        let mut count = 0;
        for i in 0..(stop.length / 10.) as i32 {
            let a = route.sample(start + i as f32 * 10.);
            if board_post(a) {
                count += 1;
                assert_eq!(
                    destinations(a, stop.side).starts_with("시청"),
                    route.dir == 1
                );
                assert_eq!(
                    destinations(a, -stop.side).starts_with("동대문"),
                    route.dir == 1
                );
            }
        }
        assert_eq!(count, 3);
    }
}

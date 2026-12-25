//! Lit, opaque materials. All variants share one set per scene, including
//! both distance bands. No downloaded imagery, street addresses or brands.
use super::*;

pub(super) struct Blocks {
    pub long: Mat,
    pub short: Mat,
    pub grate: Mat,
}

fn panel(b: &Batch, key: &str, w: f64, h: f64, roughness: f64, paint: impl FnOnce(&Pen, f64, f64)) -> Mat {
    let map = Arc::new(canvas_map(w, h, paint));
    b.kit.set_apart(
        key,
        Material {
            map: Some(map),
            roughness,
            ..Material::standard()
        },
    )
}

fn glass(b: &Batch, name: &str, count: i32) -> Mat {
    // 200 mm pitch. Draw highlights inside each cell, so there is no
    // extra transparent mesh for every glass brick or a sorted back face.
    panel(b, name, f64::from(count * 24), 96., 0.34, |pen, w, h| {
        pen.set_fill_style(hex(0x9d9787));
        pen.fill_rect(0., 0., w, h);
        for j in 0..4 {
            for i in 0..count {
                let (x, y) = (f64::from(i * 24), f64::from(j * 24));
                let n = ((i * 11 + j * 3 + i * j) % 5) as usize;
                let tone = [0x73796f, 0x646d64, 0x7d8980, 0x6c7769, 0x818579][n];
                for (dx, dy, width, height, tint) in [
                    (1., 1., 22., 22., 0x555e53),
                    (2., 2., 20., 20., 0xaab0a0),
                    (3., 3., 18., 18., tone),
                    (5., 4., 9., 1., 0xb6c4b5),
                    (3., 6., 1., 10., 0x899585),
                    (18., 18., 2., 2., 0xc5ccbe),
                    (8., 20., 11., 1., 0x4f584d),
                    (20., 8., 1., 9., 0x4f584d),
                ] {
                    pen.set_fill_style(hex(tint));
                    pen.fill_rect(x + dx, y + dy, width, height);
                }
                let k = n as f64;
                pen.set_fill_style(hex(0x919989));
                pen.begin_path();
                pen.move_to(x + 6., y + 8. + k);
                pen.line_to(x + 16., y + 6.);
                pen.line_to(x + 11. + k, y + 10.);
                pen.line_to(x + 7., y + 17.);
                pen.close_path();
                pen.fill();
            }
        }
    })
}

pub(super) fn blocks(b: &Batch) -> &Blocks {
    b.kit.memo.peek(|| Blocks {
        long: glass(b, "forecourt-glass-blocks-long", 30),
        short: glass(b, "forecourt-glass-blocks-short", 8),
        grate: panel(b, "forecourt-vent-grid", 600., 150., 0.63, |pen, w, h| {
            pen.set_fill_style(hex(0x303433));
            pen.fill_rect(0., 0., w, h);
            for i in 0..120 {
                pen.set_fill_style(hex(0x8b8f89));
                pen.fill_rect(f64::from(i) * 5., 0., 1.4, h);
            }
            for j in 0..15 {
                pen.set_fill_style(hex(0x74796e));
                pen.fill_rect(0., f64::from(j) * 10., w, 1.);
            }
        }),
    })
}

struct Notices([Mat; 7]);

pub(super) fn notices(b: &Batch) -> &[Mat; 7] {
    &b.kit
        .memo
        .peek(|| {
            let lines = [
                ("책 나눔 장터", "나눔", 0x356b62, 0xe8e8d8),
                ("생활 체육 교실", "건강", 0x355277, 0xe4e7e8),
                ("주민 작품 전시", "문화", 0x874f48, 0xeee2cb),
                ("마을 공원 산책", "녹지", 0x526d42, 0xe1e6cd),
                ("분리배출 안내", "환경", 0x336978, 0xeae5d9),
                ("동네 사진전", "전시", 0x614c72, 0xece5db),
                ("알 림 마 당", "", 0xe4e3db, 0x505e61),
            ];
            Notices(std::array::from_fn(|i| {
                let (title, tag, ink, paper) = lines[i];
                let name = format!("forecourt-notice-{i}");
                panel(b, &name, 504., 60., 0.86, |pen, w, h| {
                    pen.set_fill_style(hex(paper));
                    pen.fill_rect(0., 0., w, h);
                    if tag.is_empty() {
                        platform::label(pen, title, 252., 29., 260., 33., ink);
                        return;
                    }
                    pen.set_fill_style(hex(ink));
                    pen.fill_rect(7., 6., 78., 48.);
                    pen.fill_rect(88., 50., 406., 2.);
                    platform::label(pen, tag, 46., 29., 68., 24., paper);
                    platform::label(pen, title, 269., 28., 328., 37., ink);
                    for j in 0..3 {
                        let x = 446. + 16. * f64::from(j);
                        pen.fill_rect(x, 14. + 6. * f64::from(j), 9., 24.);
                    }
                })
            }))
        })
        .0
}

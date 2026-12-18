use super::{Bold, Canvas, Center, Left, MINT, MUTED, Medium, PANEL, Right, WHITE};
use crate::{Drive, Route};

pub(crate) const PAUSE_COUNT: usize = 15;

// Indices are shared with the keyboard focus and action dispatch in app.
// Keep both drawing and picking in menu_point's centered design coordinates.
struct Button {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    key: &'static str,
    label: &'static str,
}

fn buttons() -> [Button; PAUSE_COUNT] {
    let button = |x, y, w, h, key, label| Button {
        x,
        y,
        w,
        h,
        key,
        label,
    };
    [
        button(268, 160, 366, 70, "Esc", "계속 운전"),
        button(646, 160, 366, 70, "", "멈춘 채 둘러보기"),
        button(268, 483, 240, 62, "Tab", "운행 선택"),
        button(268, 557, 366, 62, "H", "UI 숨기기"),
        button(520, 483, 240, 62, "G", "노선도"),
        button(772, 483, 240, 62, "F1", "조작 도움말"),
        button(646, 557, 366, 62, "Y", "마우스 따라보기"),
        button(268, 298, 177, 62, "2", "운전실"),
        button(457, 298, 177, 62, "3", "전방"),
        button(646, 298, 177, 62, "4", "추적"),
        button(835, 298, 177, 62, "8", "드론"),
        button(268, 372, 177, 62, "6", "승강장"),
        button(457, 372, 177, 62, "7", "객실"),
        button(646, 372, 177, 62, "9", "자유"),
        button(835, 372, 177, 62, "0", "비행"),
    ]
}

/// Labels in action order, for native accessibility and menus.
pub(crate) fn pause_labels() -> [&'static str; PAUSE_COUNT] {
    buttons().map(|b| b.label)
}

pub(crate) fn pause_hit(x: f64, y: f64) -> Option<usize> {
    buttons().iter().position(|b| {
        (b.x as f64..(b.x + b.w) as f64).contains(&x)
            && (b.y as f64..(b.y + b.h) as f64).contains(&y)
    })
}

impl Canvas {
    pub(super) fn pause_menu(&mut self, drive: &Drive, route: &Route, focus: usize) {
        // Dim even the extra space on ultrawide displays, not just the design rect.
        for pixel in self.pixels.chunks_exact_mut(4) {
            pixel.copy_from_slice(&[3, 8, 18, 116]);
        }
        self.panel(236, 50, 808, 620, 24, 0x0c1623, 251);
        self.panel(268, 88, 9, 39, 4, route.color, 255);
        self.label(Left(293..477), 107, 39., Bold, "일시정지", WHITE);
        self.label(
            Right(480..1012),
            107,
            25.,
            Medium,
            &format!(
                "{}  ·  {}  ·  {:.0} km/h",
                route.name,
                drive.camera_title(),
                drive.speed * 3.6
            ),
            MUTED,
        );
        self.label(Left(268..455), 266, 27., Bold, "시점 선택", WHITE);
        self.label(
            Right(455..1012),
            266,
            22.,
            Medium,
            "선택하면 멈춘 채 전환  ·  P 운전 재개",
            MUTED,
        );
        self.panel(268, 457, 744, 2, 0, 0x2a3c50, 255);
        self.label(
            Center(268..1012),
            645,
            21.,
            Medium,
            "↑ ↓ 이동    ·    Enter 선택    ·    Esc 계속 운전",
            MUTED,
        );

        for (i, b) in buttons().into_iter().enumerate() {
            let active = i == 7 + drive.camera_index();
            let (bg, fg, key_color) = if i == 0 {
                (MINT, PANEL, PANEL)
            } else if active {
                (0x154541, MINT, MINT)
            } else {
                (0x223448, WHITE, MUTED)
            };
            if i == focus {
                self.panel(b.x - 3, b.y - 3, b.w + 6, b.h + 6, 15, WHITE, 255);
            }
            self.panel(b.x, b.y, b.w, b.h, 12, bg, 255);
            let mid = b.y + b.h / 2;
            let label = match i {
                3 if !drive.hud => "UI 표시하기",
                6 if drive.follow => "마우스 따라보기 끄기",
                6 => "마우스 따라보기 켜기",
                _ => b.label,
            };
            let left = if b.key.is_empty() {
                b.x + 12
            } else {
                self.label(Center(b.x + 8..b.x + 58), mid, 23., Bold, b.key, key_color);
                self.panel(
                    b.x + 61,
                    mid - 13,
                    2,
                    26,
                    0,
                    if i == 0 { 0x27997f } else { 0x476178 },
                    255,
                );
                b.x + 70
            };
            self.label(
                Center(left..b.x + b.w - 12),
                mid,
                if i <= 1 { 29. } else { 25. },
                Bold,
                label,
                fg,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{hud::menu_point, render::Renderer};
    use std::{path::PathBuf, sync::Arc};

    const SCREENS: [(u32, u32, f64); 4] = [
        (800, 450, 1.),
        (1440, 810, 1.),
        (2880, 1620, 2.),
        (2560, 1080, 1.),
    ];

    #[test]
    fn physical_clicks_match_every_pause_button() {
        let routes = Route::catalog();
        let route = &routes[0];
        let stop = route.default_stop;
        let mut drive = Drive::new(&route.stops[stop]);
        drive.hud = false;
        drive.pause_menu = Some(0);
        for (w, h, dpi) in SCREENS {
            let mut canvas = Canvas::new(w, h, dpi);
            canvas.update(&drive, route, route, stop);
            for (i, b) in buttons().into_iter().enumerate() {
                let py = (canvas.origin.1 + (b.y + b.h / 2) as f32 * canvas.scale).round();
                for x in [b.x + 5, b.x + b.w / 2, b.x + b.w - 5, b.x + b.w + 5] {
                    let px = (canvas.origin.0 + x as f32 * canvas.scale).round();
                    let (mx, my) = menu_point(w, h, dpi, px.into(), py.into());
                    let inside = x < b.x + b.w;
                    assert_eq!(pause_hit(mx, my), inside.then_some(i));
                    let alpha = canvas.pixels[(py as usize * w as usize + px as usize) * 4 + 3];
                    assert_eq!(alpha == 255, inside);
                }
            }
        }
    }

    #[test]
    #[ignore = "set METAL_HUD_CAPTURE_DIR to capture the pause menu on Metal"]
    fn metal_pause_captures() {
        let out = PathBuf::from(std::env::var_os("METAL_HUD_CAPTURE_DIR").unwrap());
        std::fs::create_dir_all(&out).unwrap();
        let routes = Arc::new(Route::catalog());
        let stop = routes[0].default_stop;
        let mut drive = Drive::new(&routes[0].stops[stop]);
        drive.paused = true;
        drive.pause_menu = Some(0);
        drive.hud = false;
        let mut renderer = Renderer::new(None, 800, 450);
        for (w, h, dpi) in SCREENS {
            renderer.resize(w, h, dpi);
            let file = out.join(format!("pause-{w}x{h}.png"));
            renderer.draw(&routes, 0, &drive, (0, stop), Some(&file), None);
        }
    }
}

use crate::fonts::Weight::{self, Bold, Medium, Regular};
use crate::{Drive, Route, Stop, sim::STOP_TOLERANCE};
use Column::{Center, Left, Right};
use ab_glyph::{Font, ScaleFont, point};
use std::ops::Range;
use winit::keyboard::KeyCode;

mod pause;
pub mod route_map;
mod touch;
pub(crate) use pause::{PAUSE_COUNT, pause_hit, pause_labels};
pub use touch::TouchHud;

pub fn map_button(x: f64, y: f64) -> bool {
    (515.0..675.).contains(&x) && (108.0..150.).contains(&y)
}

const MAP_CONTROLS: &[(i32, i32, &str, KeyCode)] = &[
    (16, 138, "G  닫기", KeyCode::KeyG),
    (148, 258, "0  전체", KeyCode::Digit0),
    (268, 323, "−", KeyCode::Minus),
    (333, 388, "+", KeyCode::Equal),
    (398, 528, "R  선택역", KeyCode::KeyR),
    (550, 640, "← 계통", KeyCode::ArrowLeft),
    (650, 740, "계통 →", KeyCode::ArrowRight),
    (750, 858, "V  방향", KeyCode::KeyV),
    (868, 958, "↑ 이전역", KeyCode::ArrowUp),
    (968, 1058, "↓ 다음역", KeyCode::ArrowDown),
    (1080, 1264, "Enter  출발", KeyCode::Enter),
];

pub fn map_control(x: f32, y: f32) -> Option<KeyCode> {
    if !(665.0..709.).contains(&y) {
        return None;
    }
    MAP_CONTROLS
        .iter()
        .find_map(|&(left, right, _, key)| (left as f32..right as f32).contains(&x).then_some(key))
}

enum Column {
    Left(Range<i32>),
    Center(Range<i32>),
    Right(Range<i32>),
}

const WHITE: u32 = 0xf4f7fc;
const MUTED: u32 = 0xc3d2e1;
const PANEL: u32 = 0x101b29;
const MINT: u32 = 0x57e4c1;
const ORANGE: u32 = 0xffac65;
const W: f64 = 1280.;
const H: f64 = 720.;
pub const STATION_CENTER: i32 = 380;
pub const STATION_STEP: i32 = 43;
pub const ROUTE_BUTTONS: [(i32, i32); 3] = [(244, 374), (382, 512), (520, 675)];

fn map_scale(width: u32, height: u32) -> f64 {
    (width.max(1) as f64 / W).min(height.max(1) as f64 / H)
}

// Fit smaller windows, but cap logical size on large displays. Rasterize at
// the device scale rather than resampling a fixed-resolution overlay.
fn design_scale(width: u32, height: u32, scale_factor: f64) -> f64 {
    map_scale(width, height).min(scale_factor.max(1.) * 0.9)
}

pub fn menu_point(width: u32, height: u32, scale_factor: f64, x: f64, y: f64) -> (f64, f64) {
    centered_point(
        width,
        height,
        design_scale(width, height, scale_factor),
        x,
        y,
    )
}

pub fn map_point(width: u32, height: u32, x: f64, y: f64) -> (f64, f64) {
    centered_point(width, height, map_scale(width, height), x, y)
}

fn centered_point(width: u32, height: u32, scale: f64, x: f64, y: f64) -> (f64, f64) {
    (
        (x - width as f64 * 0.5) / scale + W * 0.5,
        (y - height as f64 * 0.5) / scale + H * 0.5,
    )
}

fn guidance<'a>(drive: &Drive, route: &'a Route) -> (&'a Stop, String, u32) {
    let sign = if drive.reverser < 0 { -1. } else { 1. };
    let offset = |s: &Stop| (drive.position - f64::from(s.d)) * sign;
    if let Some(stop) = drive.nearby(route) {
        return (stop, format!("정위치 {:+.2} m", offset(stop)), MINT);
    }
    // Keep the mark in view while braking past it or stopped on the
    // platform. Once powering away, show the next served stop instead.
    if drive.notch < 0 || (drive.speed == 0. && drive.notch == 0) {
        if let Some(stop) = route.stops.iter().find(|s| {
            s.serve && offset(s) > STOP_TOLERANCE && offset(s) <= f64::from(s.length) * 0.5
        }) {
            return (stop, format!("초과 {:+.1} m", offset(stop)), ORANGE);
        }
    }
    let stop = drive.next(route);
    let distance = -offset(stop);
    let remaining = if distance >= 1000. {
        format!("남음 {:.2} km", distance / 1000.)
    } else if distance >= 100. {
        format!("남음 {distance:.0} m")
    } else {
        format!("남음 {distance:.1} m")
    };
    (stop, remaining, MINT)
}

pub struct Canvas {
    pub pixels: Vec<u8>,
    width: i32,
    height: i32,
    scale: f32,
    origin: (f32, f32),
    /// Desktop scale; touch layouts recompute `scale` every update.
    base_scale: f32,
    scale_factor: f64,
    /// Free-area insets in pixels (top, left, bottom, right); zero on desktop.
    inset: [f32; 4],
    /// Touch host: no keyboard or mouse wording.
    touch: bool,
    /// Design units every cluster moves up (strip layouts trim the margin).
    lift: f32,
}
impl Canvas {
    pub fn new(width: u32, height: u32, scale_factor: f64) -> Self {
        let scale = design_scale(width, height, scale_factor) as f32;
        Self {
            pixels: vec![0; width as usize * height as usize * 4],
            width: width as i32,
            height: height as i32,
            scale,
            origin: (0., 0.),
            base_scale: scale,
            scale_factor,
            inset: [0.; 4],
            touch: false,
            lift: 0.,
        }
    }

    /// Move the current cluster by design units after `anchor`.
    fn shift(&mut self, dx: f32, dy: f32) {
        self.origin.0 += dx * self.scale;
        self.origin.1 += dy * self.scale;
    }

    // Anchor each cluster independently in the extra viewport space.
    fn anchor(&mut self, x: f32, y: f32) {
        let [top, left, bottom, right] = self.inset;
        self.origin = (
            left + x * (self.width as f32 - left - right - W as f32 * self.scale),
            top + y * (self.height as f32 - top - bottom - H as f32 * self.scale)
                - self.lift * self.scale,
        );
    }

    // The shader expects straight alpha. Preserve the underlying panel
    // wherever an antialiased edge only partially covers a pixel.
    fn blend(&mut self, x: i32, y: i32, c: u32, coverage: f32) {
        if coverage <= 0. || !(0..self.width).contains(&x) || !(0..self.height).contains(&y) {
            return;
        }
        let i = (y as usize * self.width as usize + x as usize) * 4;
        let pixel = &mut self.pixels[i..i + 4];
        let base = pixel[3] as f32 * (1. - coverage) / 255.;
        let alpha = coverage + base;
        for (dst, src) in pixel.iter_mut().zip(&c.to_be_bytes()[1..]) {
            *dst = ((*src as f32 * coverage + *dst as f32 * base) / alpha).round() as u8;
        }
        pixel[3] = (alpha * 255.).round() as u8;
    }
    fn panel(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32, a: u8) {
        // Touch HUDs sit over bright cab gauges: keep dark panels opaque
        // enough for small text.
        let a = if self.touch && a >= 200 {
            a.max(248)
        } else {
            a
        };
        let left = (self.origin.0 + x as f32 * self.scale).round() as i32;
        let top = (self.origin.1 + y as f32 * self.scale).round() as i32;
        let w = (w as f32 * self.scale).round() as i32;
        let h = (h as f32 * self.scale).round() as i32;
        let radius = (r as f32 * self.scale).min(w.min(h) as f32 * 0.5);
        let rgba = [(c >> 16) as u8, (c >> 8) as u8, c as u8, a];
        for j in 0..h {
            let dy = radius - j.min(h - 1 - j) as f32 - 0.5;
            let edge = if dy > 0. { radius.floor() as i32 } else { 0 };
            for i in 0..edge {
                let dx = radius - i as f32 - 0.5;
                let coverage = (radius + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0., 1.);
                let alpha = coverage * a as f32 / 255.;
                self.blend(left + i, top + j, c, alpha);
                self.blend(left + w - 1 - i, top + j, c, alpha);
            }
            let y = top + j;
            let start = (left + edge).max(0);
            let end = (left + w - edge).min(self.width);
            if (0..self.height).contains(&y) && start < end {
                let row = y as usize * self.width as usize;
                for pixel in self.pixels[(row + start as usize) * 4..(row + end as usize) * 4]
                    .chunks_exact_mut(4)
                {
                    pixel.copy_from_slice(&rgba);
                }
            }
        }
    }
    fn label(
        &mut self,
        column: Column,
        mid_y: i32,
        size: f32,
        weight: Weight,
        s: &str,
        c: u32,
    ) -> i32 {
        let (span, align) = match column {
            Left(span) => (span, 0.),
            Center(span) => (span, 0.5),
            Right(span) => (span, 1.),
        };
        let font = weight.face();
        // Measure and position in font units so fitting preserves pair kerning.
        let layout = |place: &mut dyn FnMut(ab_glyph::GlyphId, f32)| {
            let mut prev = None;
            let mut pen = 0.;
            for ch in s.chars() {
                let id = font.glyph_id(ch);
                if let Some(left) = prev {
                    pen += font.kern_unscaled(left, id);
                }
                place(id, pen);
                pen += font.h_advance_unscaled(id);
                prev = Some(id);
            }
            pen
        };
        let width = layout(&mut |_, _| {});
        let available = (span.end - span.start) as f32;
        let scale = (size / font.height_unscaled()).min(available / width.max(1.));
        let face = font.as_scaled(scale * font.height_unscaled() * self.scale);
        let x = span.start as f32 + (available - width * scale) * align;
        let baseline =
            (self.origin.1 + mid_y as f32 * self.scale + (face.ascent() + face.descent()) * 0.5)
                .round();
        layout(&mut |id, offset| {
            let px = self.origin.0 + (x + offset * scale) * self.scale;
            let glyph = id.with_scale_and_position(face.scale(), point(px, baseline));
            if let Some(shape) = face.outline_glyph(glyph) {
                let bounds = shape.px_bounds().min;
                shape.draw(|u, v, coverage| {
                    let px = u as i32 + bounds.x as i32;
                    let py = v as i32 + bounds.y as i32;
                    self.blend(px, py, c, coverage.clamp(0., 1.));
                });
            }
        });
        (x + width * scale).ceil() as i32
    }
    fn guide(&mut self, d: &Drive, r: &Route) {
        let flight = d.flight_speed();
        let extended = d.speed == 0. || flight.is_some();
        let height = if extended { 158 } else { 86 };
        // Keep the cab's train location display visible below the windscreen.
        let top = if d.view == crate::View::Cab {
            76 + 47 * i32::from(d.fps.is_some()) + 42 * i32::from(d.muted)
        } else {
            700 - height
        };
        self.anchor(1., if d.view == crate::View::Cab { 0. } else { 1. });
        self.panel(1011, top, 248, height, 12, PANEL, 239);
        let mut y = top + 19;
        let mut entry = |keys: &str, text: &str| {
            self.label(Left(1025..1112), y, 19., Bold, keys, MINT);
            self.label(Left(1120..1247), y, 19., Medium, text, WHITE);
            y += 24;
        };
        if let Some(speed) = flight {
            entry("WASD", "이동");
            entry("E / Space", "상승");
            entry("Q / Shift", "하강");
            entry("휠 / − / +", &format!("{speed:.1} m/s"));
            entry("V", "시점 전환");
            entry("F1   ·   H", "도움말 · 숨기기");
            return;
        }
        if extended {
            entry("W / S", "가속 · 제동");
            entry(
                "Space",
                if d.ato.is_some() || d.notch > 0 {
                    "수동 조작 불가"
                } else if d.doors {
                    "출입문 닫기"
                } else if d.auto_doors && d.nearby(r).is_some() {
                    "수동 재개방"
                } else if d.nearby(r).is_some() {
                    "출입문 열기"
                } else {
                    "정차 위치 확인"
                },
            );
            entry(
                "↑ / ↓",
                match d.reverser {
                    -1 => "역전기  후진",
                    0 => "역전기  중립",
                    _ => "역전기  전진",
                },
            );
        }
        entry(
            "X",
            if d.auto_doors {
                "출입문  자동"
            } else {
                "출입문  수동"
            },
        );
        entry("V", "시점 전환");
        entry("F1   ·   H", "도움말 · 숨기기");
    }
    fn advisory(&mut self, d: &Drive, r: &Route, limit: f32) {
        let at = d.position as f32;
        let sign = if d.reverser < 0 { -1. } else { 1. };
        let mut y = 134;
        let next = d.next(r);
        let bypass = r
            .stops
            .iter()
            .filter(|s| !s.serve && (s.d - at) * sign > 0. && (s.d - next.d) * sign < 0.)
            .min_by(|a, b| (a.d - at).abs().total_cmp(&(b.d - at).abs()));
        if let Some(s) = bypass {
            self.panel(20, y, 315, 42, 12, PANEL, 226);
            self.label(Left(34..75), y + 21, 21., Bold, "통과", ORANGE);
            self.label(Left(81..220), y + 21, 23., Medium, &s.name, WHITE);
            self.label(
                Left(230..322),
                y + 21,
                21.,
                Medium,
                &format!("{:.0} m", (s.d - at).abs()),
                MUTED,
            );
            y += 51;
        }
        for step in 1..=200 {
            let distance = step as f32 * 4.;
            let p = at + sign * distance;
            if !(0.0..=r.length).contains(&p) {
                break;
            }
            let after = r.sample(p).limit;
            if (limit - after).abs() >= 1. {
                self.panel(20, y, 277, 42, 12, PANEL, 222);
                self.label(
                    Left(34..130),
                    y + 21,
                    21.,
                    Medium,
                    &format!("{distance:.0} m 후"),
                    WHITE,
                );
                self.label(
                    Left(140..285),
                    y + 21,
                    21.,
                    Bold,
                    &format!("제한  {after:.0} km/h"),
                    if after < limit { ORANGE } else { MINT },
                );
                break;
            }
        }
    }
    pub fn update(&mut self, drive: &Drive, r: &Route, selected: &Route, stop: usize) {
        self.pixels.fill(0);
        let touch = drive.touch.is_some();
        self.touch = touch;
        match drive.touch {
            Some(t) => {
                self.inset = t.insets.map(|v| if v.is_finite() { v.max(0.) } else { 0. });
                self.scale = touch::scale(
                    self.width as u32,
                    self.height as u32,
                    self.scale_factor,
                    self.inset,
                );
            }
            None => {
                self.inset = [0.; 4];
                self.scale = self.base_scale;
            }
        }
        let tier = if touch {
            touch::tier(
                self.width as f32,
                self.height as f32,
                self.inset,
                self.scale,
            )
        } else {
            touch::Tier::Wide
        };
        // Strip rows start 6 units below the free area instead of 20.
        self.lift = if matches!(tier, touch::Tier::Strip { .. }) {
            14.
        } else {
            0.
        };
        if let Some(map) = &drive.map {
            // Map picking assumes the whole viewport, as on the desktop.
            self.inset = [0.; 4];
            self.lift = 0.;
            // Unlike the compact HUD the map fills the available 16:9 area.
            let hud_scale = self.scale;
            self.scale = map_scale(self.width as u32, self.height as u32) as f32;
            self.anchor(0.5, 0.5);
            route_map::draw(self, &map.routes, map.data, &map.view, map.train);
            self.panel(0, 654, 1280, 66, 0, PANEL, 255);
            if touch {
                // The host draws its own map controls over this band.
                self.scale = hud_scale;
                return;
            }
            for &(l, r, label, key) in MAP_CONTROLS {
                let start = key == KeyCode::Enter;
                self.panel(
                    l,
                    665,
                    r - l,
                    44,
                    9,
                    if start { MINT } else { 0x25394d },
                    255,
                );
                self.label(
                    Center(l + 6..r - 6),
                    687,
                    21.,
                    Bold,
                    label,
                    if start { PANEL } else { WHITE },
                );
            }
            self.scale = hud_scale;
            return;
        }
        self.anchor(0.5, 0.5);
        if drive.menu && touch {
            self.touch_selector(selected, stop, drive);
            return;
        }
        if drive.help && touch {
            self.touch_help();
            return;
        }
        if drive.pause_menu.is_some() && touch {
            self.touch_pause(drive, r);
            return;
        }
        if drive.menu {
            self.selector(selected, stop, drive);
            self.panel(515, 108, 160, 42, 9, 0x25394d, 255);
            self.label(Center(520..670), 129, 22., Bold, "G  노선도", MINT);
            return;
        }
        if drive.help {
            self.controls();
            return;
        }
        if let Some(focus) = drive.pause_menu {
            self.pause_menu(drive, r, focus);
            return;
        }
        if drive.hud && tier == touch::Tier::Minimal {
            let limit = r.sample(drive.position as f32).limit;
            let notch = match drive.notch {
                -9 => "EB".to_owned(),
                0 => "N".to_owned(),
                n if n < 0 => format!("B{}", -n),
                n => format!("P{n}"),
            };
            self.touch_minimal(drive, limit, &notch);
            return;
        }
        if drive.hud {
            self.anchor(0., 0.);
            let (target, distance, accent) = guidance(drive, r);
            let speed = drive.speed * 3.6;
            let here = r.sample(drive.position as f32);
            self.panel(20, 20, 315, 103, 15, PANEL, 232);
            let badge = self.label(Left(75..201), 46, 25., Bold, &r.name, WHITE);
            self.panel(32, 30, 33, 32, 16, r.color, 255);
            let badge_text = if r.code.as_bytes()[1].is_ascii_digit() {
                &r.code[1..2]
            } else {
                &r.code[..2]
            };
            self.label(Center(35..62), 46, 24., Bold, badge_text, WHITE);
            self.label(
                Left(badge + 14..322),
                46,
                21.,
                Medium,
                &format!(
                    "{}행",
                    if drive.reverser < 0 {
                        &r.stops[0].name
                    } else {
                        &r.stops.last().unwrap().name
                    }
                ),
                MUTED,
            );
            self.label(Left(34..173), 91, 28., Bold, &target.name, WHITE);
            self.label(Right(181..321), 81, 21., Bold, &distance, accent);
            self.label(
                Right(181..321),
                105,
                19.,
                Medium,
                if target.side < 0. {
                    "왼쪽 문"
                } else {
                    "오른쪽 문"
                },
                MUTED,
            );
            let strip = matches!(tier, touch::Tier::Strip { .. });
            if !strip {
                self.advisory(drive, r, here.limit);
            }
            self.anchor(1., 0.);
            let clock = drive.clock as u32;
            // Compact: the clock sits under the status panel. Narrow: the
            // status moves to the bottom column and the clock is dropped.
            // Strip: one row on top; clock and status only where they fit.
            let (show_clock, show_status) = match tier {
                touch::Tier::Narrow => (false, true),
                touch::Tier::Strip { clock, status } => (clock, status),
                _ => (true, true),
            };
            if tier == touch::Tier::Compact {
                self.shift(1143. - 885., 56.);
            }
            if show_clock {
                self.panel(885, 20, 116, 46, 13, PANEL, 225);
                self.label(
                    Center(894..992),
                    43,
                    23.,
                    Bold,
                    &format!(
                        "{:02}:{:02}:{:02}",
                        clock / 3600,
                        clock / 60 % 60,
                        clock % 60
                    ),
                    WHITE,
                );
            }
            self.anchor(1., 0.);
            // Touch hosts show follow and mute on their own toggles.
            if drive.follow && tier == touch::Tier::Wide {
                self.panel(885, 75, 116, 34, 9, PANEL, 225);
                let text = if touch {
                    "따라보기"
                } else {
                    "Y   따라보기"
                };
                self.label(Center(892..994), 92, 20., Medium, text, MINT);
            }
            if tier == touch::Tier::Narrow {
                // Above the speed panel, left column.
                self.anchor(0., 1.);
                self.shift(20. - 1011., 527. - 20.);
            }
            if show_status {
                self.panel(1011, 20, 248, 46, 13, PANEL, 225);
                self.label(
                    Center(1021..1077),
                    43,
                    21.,
                    Medium,
                    drive.camera_title(),
                    WHITE,
                );
                self.label(
                    Center(1085..1163),
                    43,
                    21.,
                    Bold,
                    if drive.paused {
                        "일시정지"
                    } else if drive.buzzer > 0. {
                        "출발 대기"
                    } else if drive.doors {
                        "문 열림"
                    } else if drive.ato.is_some() {
                        "ATO"
                    } else if drive.reverser < 0 {
                        "후진"
                    } else {
                        if drive.reverser == 0 {
                            "중립"
                        } else {
                            "전진"
                        }
                    },
                    if drive.paused || drive.reverser != 1 || drive.doors || drive.buzzer > 0. {
                        ORANGE
                    } else {
                        MINT
                    },
                );
            }
            if !touch {
                self.label(Center(1171..1249), 43, 20., Medium, "Esc 메뉴", MUTED);
            }
            self.anchor(0., 1.);
            if strip {
                // Beside the route panel on the top row.
                self.anchor(0., 0.);
                self.shift(345. - 20., 20. - 583.);
            }
            self.panel(20, 583, 246, 117, 15, PANEL, 235);
            let danger = speed > here.limit as f64 + 0.5;
            let x = self.label(
                Left(36..138),
                621,
                64.,
                Bold,
                &format!("{speed:.0}"),
                if danger { ORANGE } else { WHITE },
            );
            self.label(Left(x + 6..190), 631, 20., Medium, "km/h", MUTED);
            self.panel(197, 595, 52, 52, 26, 0xf5584c, 255);
            self.panel(201, 599, 44, 44, 22, WHITE, 255);
            self.label(
                Center(205..241),
                621,
                24.,
                Bold,
                &format!("{:.0}", here.limit),
                PANEL,
            );
            let notch = match drive.notch {
                -9 => "EB".to_owned(),
                0 => "N".to_owned(),
                n if n < 0 => format!("B{}", -n),
                n => format!("P{n}"),
            };
            let accent = if drive.notch < 0 { ORANGE } else { MINT };
            self.panel(36, 655, 53, 30, 8, accent, 255);
            self.label(Center(40..85), 670, 23., Bold, &notch, PANEL);
            self.label(
                Center(95..171),
                670,
                20.,
                Medium,
                &format!("{:+.1}‰", here.grade * 1000.),
                WHITE,
            );
            self.label(
                Center(178..256),
                670,
                20.,
                Medium,
                match (drive.lights, drive.fog_lights) {
                    (true, true) => "전조+안개",
                    (false, true) => "안개등",
                    (true, false) => "전조등",
                    _ => "소등",
                },
                MUTED,
            );
            if drive.muted && tier == touch::Tier::Wide {
                self.anchor(1., 0.);
                let y = if drive.fps.is_some() { 123 } else { 76 };
                self.panel(1158, y, 100, 32, 9, PANEL, 225);
                let text = if touch { "음소거" } else { "M  음소거" };
                self.label(Center(1165..1251), y + 16, 20., Medium, text, MUTED);
            }
            // Keyboard hints only make sense with a keyboard; touch hosts
            // label their own buttons.
            if !touch {
                self.guide(drive, r);
            }
            if strip {
                // No room for the banner: the route panel names the stop
                // and the status panel shows doors and departure.
            } else if drive.speed == 0. && tier != touch::Tier::Wide {
                if let Some(stop) = drive.nearby(r) {
                    self.touch_banner(drive, r, stop, tier);
                }
            } else if drive.speed == 0. {
                self.anchor(0.5, 1.);
                if touch {
                    // The legibility floor can widen the clusters past the
                    // free width: keep the banner clear of the speed panel.
                    let speed_right = self.inset[1] + (266. + 12.) * self.scale;
                    let left = self.origin.0 + 427. * self.scale;
                    if left < speed_right {
                        self.origin.0 += speed_right - left;
                    }
                }
                if let Some(stop) = drive.nearby(r) {
                    self.panel(427, 643, 426, 57, 13, PANEL, 231);
                    self.label(Center(442..590), 672, 27., Bold, &stop.name, WHITE);
                    self.panel(601, 658, 1, 27, 0, MUTED, 115);
                    let timing;
                    let message = if touch {
                        timing = touch::stop_message(drive, r, stop);
                        &timing
                    } else if drive.buzzer > 0. {
                        timing = format!("출발 부저  ·  {:.1}초", drive.buzzer);
                        &timing
                    } else if drive.doors && drive.auto_doors {
                        timing = format!("자동 닫힘까지  {:.1}초", drive.dwell);
                        &timing
                    } else if drive.doors {
                        "출입문 열림  ·  Space 닫기"
                    } else if stop.d >= r.length - 1. {
                        "종착역  ·  Tab 운행 선택"
                    } else if drive.reverser == 0 {
                        "역전기 중립  ·  ↑ 전진"
                    } else if drive.reverser < 0 {
                        "후진  ·  최고 5 km/h"
                    } else if drive.ato.is_some() {
                        "ATO 운전  ·  F 해제"
                    } else if drive.notch < 0 {
                        "N  제동 완해"
                    } else if Drive::supports_ato(r) {
                        "W 직접  ·  F 자동운전"
                    } else {
                        "정차  ·  W 출발"
                    };
                    self.label(
                        Center(613..841),
                        672,
                        21.,
                        Medium,
                        message,
                        if drive.doors || drive.buzzer > 0. {
                            ORANGE
                        } else {
                            MINT
                        },
                    );
                }
            }
            if let Some(fps) = drive
                .fps
                .filter(|_| matches!(tier, touch::Tier::Wide | touch::Tier::Compact))
            {
                self.anchor(1., 0.);
                if tier == touch::Tier::Compact {
                    self.shift(0., 56.);
                }
                self.panel(1100, 79, 159, 35, 8, PANEL, 229);
                self.label(
                    Center(1109..1250),
                    96,
                    20.,
                    Medium,
                    &format!("Metal   {fps:.0} FPS"),
                    MINT,
                );
            }
        }
    }
    fn selector(&mut self, r: &Route, stop: usize, d: &Drive) {
        self.panel(210, 83, 860, 554, 22, 0x0c1623, 249);
        self.label(Left(244..675), 129, 35., Bold, "운행 선택", WHITE);
        self.label(
            Right(700..1033),
            129,
            21.,
            Medium,
            "출발역 선택 후 Enter로 확정",
            MUTED,
        );
        self.panel(243, 168, 435, 86, 13, 0x1d3043, 255);
        self.panel(243, 168, 7, 86, 3, r.color, 255);
        self.label(Left(268..655), 193, 30., Bold, &r.name, WHITE);
        self.label(Left(268..660), 228, 22., Medium, &r.title, MUTED);
        self.label(
            Left(245..671),
            277,
            22.,
            Regular,
            &format!(
                "{}    {}량 편성     {:.1} km",
                r.model,
                r.cars,
                r.length / 1000.
            ),
            WHITE,
        );
        for ((left, right), text) in
            ROUTE_BUTTONS
                .into_iter()
                .zip(["← 이전 노선", "다음 노선 →", "V  방향 전환"])
        {
            self.panel(left, 298, right - left, 42, 9, 0x24435d, 255);
            self.label(Center(left + 8..right - 8), 319, 21., Bold, text, MINT);
        }
        self.label(Left(245..330), 367, 21., Medium, "출발 시각", MUTED);
        let time = if d.menu_digits.is_empty() {
            format!("{:02}:{:02}", d.menu_minutes / 60, d.menu_minutes % 60)
        } else {
            let padded = format!("{:_<4}", d.menu_digits);
            format!("{}:{}", &padded[..2], &padded[2..])
        };
        self.label(Left(338..452), 367, 30., Bold, &time, WHITE);
        for (i, label) in ["H -시", "J +시", "K -분", "L +분"].iter().enumerate() {
            let x = 464 + 52 * i as i32;
            self.panel(x, 348, 48, 38, 8, 0x24435d, 255);
            self.label(Center(x + 3..x + 45), 367, 20., Bold, label, MINT);
        }
        self.panel(244, 397, 428, 38, 8, 0x1d3043, 255);
        self.label(
            Left(257..590),
            416,
            21.,
            Medium,
            "Y   마우스 따라보기",
            WHITE,
        );
        self.label(
            Center(602..660),
            416,
            21.,
            Bold,
            if d.menu_follow { "켜짐" } else { "꺼짐" },
            if d.menu_follow { MINT } else { MUTED },
        );
        self.label(Left(244..282), 461, 21., Medium, "출발", MUTED);
        self.label(Center(290..454), 461, 26., Bold, &r.stops[stop].name, WHITE);
        self.label(Center(461..491), 461, 24., Medium, "→", MINT);
        self.label(
            Center(500..674),
            461,
            26.,
            Bold,
            &r.stops.last().unwrap().name,
            WHITE,
        );
        self.panel(244, 489, 429, 4, 2, 0x42586b, 255);
        let x0 = 244 + (429. * r.stops[stop].d / r.length) as i32;
        self.panel(x0, 489, 673 - x0, 4, 2, r.color, 255);
        for s in r.stops.iter().filter(|s| s.serve) {
            let x = 244 + (429. * s.d / r.length) as i32;
            self.panel(x - 3, 488, 6, 6, 3, if x < x0 { MUTED } else { WHITE }, 255);
        }
        self.panel(x0 - 6, 485, 12, 12, 6, MINT, 255);

        self.panel(244, 529, 431, 66, 13, MINT, 255);
        self.label(
            Center(258..661),
            562,
            26.,
            Bold,
            if d.menu_digits.is_empty() {
                "Enter   운전 시작"
            } else {
                "출발 시각 네 자리를 입력하세요"
            },
            PANEL,
        );
        self.label(
            Left(704..1033),
            175,
            21.,
            Medium,
            "↑ ↓   출발역 선택",
            MUTED,
        );
        for (i, s) in r.stops.iter().enumerate() {
            let offset = i as i32 - stop as i32;
            let y = STATION_CENTER + offset * STATION_STEP;
            if !(-4..=4).contains(&offset) {
                continue;
            }
            let selectable = s.serve && i + 1 < r.stops.len();
            if selectable {
                self.panel(
                    698,
                    y - 19,
                    335,
                    38,
                    8,
                    if i == stop { 0x24435d } else { 0x18293b },
                    255,
                );
            }
            self.label(
                Left(711..782),
                y,
                21.,
                Medium,
                &s.code,
                if i == stop { MINT } else { MUTED },
            );
            self.label(
                Left(792..964),
                y,
                23.,
                if i == stop { Bold } else { Medium },
                &s.name,
                if selectable { WHITE } else { MUTED },
            );
            if !s.serve {
                self.label(Center(974..1022), y, 20., Bold, "통과", ORANGE);
            } else if i + 1 == r.stops.len() {
                self.label(Center(974..1022), y, 20., Medium, "종점", MUTED);
            } else if i == stop {
                self.label(Center(974..1022), y, 20., Bold, "선택", MINT);
            }
        }
    }
    fn controls(&mut self) {
        self.panel(236, 50, 808, 620, 18, PANEL, 249);
        self.label(Left(268..685), 90, 32., Bold, "운전 조작", WHITE);
        self.label(Right(700..1012), 90, 23., Medium, "F1   닫기", MUTED);
        for (i, (key, action)) in [
            ("W / S", "가속 · 제동 한 단계"),
            ("Z / A / Q", "역행 · 중립 쪽 한 단계 · 제동"),
            ("↑ / ↓", "정차 및 N에서 역전기 한 단계 이동"),
            (r"[   \   ]", "전진 · 중립 · 후진 직접 선택"),
            ("X", "출입문 자동 · 수동 전환 (±1.25 m)"),
            ("N / 1", "중립 · 비상제동 (B 또는 / 도 가능)"),
            (", / . / Space", "완해 · 제동 · 출입문"),
            ("Esc / V", "일시정지 메뉴 · 시점 순환"),
            ("2 / 3 / 4 / 6 / 7", "운전실 · 전방 · 추적 · 승강장 · 객실"),
            ("8 / 9 / 0", "드론 · 자유 · 비행"),
            ("WASD / 휠", "자유·비행에서 이동 · 속도 조절"),
            ("E 또는 Space / Q 또는 Shift", "자유·비행에서 상승 · 하강"),
            ("Y", "마우스 따라보기 켜기 · 끄기"),
            ("← → / 드래그 / 휠", "시선 회전 · 확대 및 축소"),
            ("Shift + ↑ ↓ / R", "상하 시선 · 시점 초기화"),
            ("Page Up / Down", "높이 조절 · 운전실은 앞뒤 (Shift로 높이)"),
            ("U / O / L", "전조등 · 안개등 · 주야간 전환"),
            ("P / H / F3 / M", "일시정지 · HUD · FPS · 음소거"),
            ("G / Tab / F1", "노선도 · 운행 선택 · 조작법 닫기"),
            ("F", "지원 계통 한 역 ATO · 다시 눌러 해제"),
        ]
        .iter()
        .enumerate()
        {
            let y = 130 + i as i32 * 27;
            self.label(Left(268..478), y, 23., Bold, key, MINT);
            self.label(Left(490..1012), y, 23., Regular, action, WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_hud_clears_previous_frame_including_fps() {
        let routes = Route::catalog();
        let route = &routes[0];
        let index = route.default_stop;
        let mut drive = Drive::new(&route.stops[index]);
        drive.fps = Some(60.);
        drive.follow = true;
        drive.muted = true;
        let mut canvas = Canvas::new(800, 450, 1.);
        canvas.update(&drive, route, route, index);
        assert!(canvas.pixels.iter().any(|&v| v != 0));
        drive.hud = false;
        for paused in [false, true] {
            drive.paused = paused;
            canvas.update(&drive, route, route, index);
            assert!(canvas.pixels.iter().all(|&v| v == 0));
        }
    }

    #[test]
    fn physical_menu_coordinates_and_round_edges() {
        for (w, h, dpi) in [(800, 600, 1.), (1920, 1080, 1.5), (3200, 1800, 2.)] {
            let mut canvas = Canvas::new(w, h, dpi);
            assert_eq!(canvas.pixels.len(), (w * h * 4) as usize);
            canvas.anchor(0.5, 0.5);
            let x = canvas.origin.0 + 244. * canvas.scale;
            let y = canvas.origin.1 + 529. * canvas.scale;
            let (mx, my) = menu_point(w, h, dpi, x as f64, y as f64);
            assert!((mx - 244.).abs() < 0.001 && (my - 529.).abs() < 0.001);
            canvas.panel(244, 529, 431, 66, 13, MINT, 255);
            let alpha = |i, j| canvas.pixels[((j * w + i) * 4 + 3) as usize];
            let (left, top) = (x.round() as u32, y.round() as u32);
            assert_eq!(alpha(left, top), 0);
            assert_eq!(alpha(left + 40, top + 10), 255);
            assert!((left..left + 30).any(|i| (1..255).contains(&alpha(i, top))));
        }
        assert_eq!(design_scale(3840, 2160, 2.), design_scale(5120, 2880, 2.));
    }

    #[test]
    fn apgujeong_stop_mark_departure_and_bypass() {
        let mut route = Route::catalog()
            .into_iter()
            .find(|r| r.code == "K3" && r.stops.last().unwrap().name == "오금")
            .unwrap();
        let i = route.stops.iter().position(|s| s.name == "압구정").unwrap();
        let mut drive = Drive::new(&route.stops[i]);
        let mark = drive.position;
        drive.notch = -4;
        for delta in [-STOP_TOLERANCE, STOP_TOLERANCE] {
            drive.position = mark + delta;
            assert!(guidance(&drive, &route).1.starts_with("정위치"));
        }
        drive.position = mark - 8.5;
        assert_eq!(guidance(&drive, &route).1, "남음 8.5 m");
        drive.position = mark + 8.5;
        let (stop, status, color) = guidance(&drive, &route);
        assert_eq!(stop.name, "압구정");
        assert_eq!(status, "초과 +8.5 m");
        assert_eq!(color, ORANGE);
        assert!(drive.nearby(&route).is_none());
        drive.reverser = -1;
        assert_eq!(guidance(&drive, &route).1, "남음 8.5 m");
        drive.reverser = 1;
        drive.notch = 3;
        drive.speed = 2.;
        assert!(guidance(&drive, &route).0.d > route.stops[i].d);
        drive.notch = -4;
        route.stops[i].serve = false;
        for delta in [-8.5, 0., 8.5] {
            drive.position = mark + delta;
            assert!(guidance(&drive, &route).0.d > route.stops[i].d);
        }
    }
}

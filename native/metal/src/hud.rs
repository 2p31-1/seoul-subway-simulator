use crate::{Drive, Route};
use ab_glyph::{Font, FontArc, PxScale, ScaleFont, point};
use std::sync::OnceLock;

// The system face is read locally, never included in the binary.
pub fn font() -> &'static FontArc {
    static FACE: OnceLock<FontArc> = OnceLock::new();
    FACE.get_or_init(|| {
        [
            "/System/Library/Fonts/AppleSDGothicNeo.ttc",
            "/System/Library/Fonts/Supplemental/AppleGothic.ttf",
        ]
        .into_iter()
        .find_map(|path| FontArc::try_from_vec(std::fs::read(path).ok()?).ok())
        .expect("A Korean system font is required")
    })
}

const WHITE: u32 = 0xf4f7fc;
const MUTED: u32 = 0xb2c3d3;
const PANEL: u32 = 0x101b29;
const MINT: u32 = 0x57e4c1;
const ORANGE: u32 = 0xffac65;
pub const W: usize = 1280;
pub const H: usize = 720;
pub struct Canvas {
    pub pixels: Vec<u8>,
}
impl Canvas {
    pub fn new() -> Self {
        Self {
            pixels: vec![0; W * H * 4],
        }
    }
    fn pixel(&mut self, x: i32, y: i32, c: u32, a: u8) {
        if !(0..W as i32).contains(&x) || !(0..H as i32).contains(&y) {
            return;
        }
        let i = (y as usize * W + x as usize) * 4;
        self.pixels[i..i + 4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, a]);
    }
    fn panel(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32, a: u8) {
        for j in 0..h {
            let d = (r - j).max(j + r - h + 1).max(0);
            let edge = r - ((r * r - d * d).max(0) as f32).sqrt().round() as i32;
            for i in edge..w - edge {
                self.pixel(x + i, y + j, c, a)
            }
        }
    }
    fn text(&mut self, x: i32, y: i32, size: f32, s: &str, c: u32) -> i32 {
        let face = font().as_scaled(PxScale::from(size));
        let mut pen = point(x as f32, y as f32 + face.ascent());
        for ch in s.chars() {
            let glyph = face.scaled_glyph(ch);
            let id = glyph.id;
            let glyph = ab_glyph::Glyph {
                position: pen,
                ..glyph
            };
            if let Some(shape) = face.outline_glyph(glyph) {
                let bounds = shape.px_bounds().min;
                shape.draw(|u, v, coverage| {
                    let px = u as i32 + bounds.x as i32;
                    let py = v as i32 + bounds.y as i32;
                    if !(0..W as i32).contains(&px) || !(0..H as i32).contains(&py) {
                        return;
                    }
                    let i = (py as usize * W + px as usize) * 4;
                    let glyph = [(c >> 16) as u8, (c >> 8) as u8, c as u8];
                    let base = self.pixels[i + 3] as f32 / 255.;
                    let alpha = coverage + base * (1. - coverage);
                    if alpha <= 0. {
                        return;
                    }
                    for (j, f) in glyph.iter().enumerate() {
                        self.pixels[i + j] = ((*f as f32 * coverage
                            + self.pixels[i + j] as f32 * base * (1. - coverage))
                            / alpha) as u8;
                    }
                    self.pixels[i + 3] = (alpha * 255.) as u8;
                });
            }
            pen.x += face.h_advance(id);
        }
        pen.x as i32
    }
    fn fit(&mut self, x: i32, y: i32, size: f32, width: f32, s: &str, c: u32) -> i32 {
        let face = font().as_scaled(PxScale::from(size));
        let natural = s
            .chars()
            .map(|ch| face.h_advance(face.glyph_id(ch)))
            .sum::<f32>();
        let scale = size * (width / natural.max(width));
        self.text(x, y + ((size - scale) * 0.5) as i32, scale, s, c)
    }
    fn guide(&mut self, d: &Drive, r: &Route) {
        let extended = d.speed < 0.1;
        let top = if extended { 502 } else { 591 };
        self.panel(985, top, 274, 700 - top, 14, PANEL, 246);
        let mut y = top + 12;
        let mut entry = |keys: &str, text: &str| {
            self.text(1003, y, 17., keys, MINT);
            self.text(1121, y, 17., text, WHITE);
            y += 29;
        };
        if extended {
            entry("W / S", "가속 · 제동");
            entry(
                "Space",
                if d.doors {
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
        entry("2  3  4  5", "시점 전환");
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
            self.text(34, y + 11, 17., "통과", ORANGE);
            self.fit(81, y + 9, 20., 130., &s.name, WHITE);
            self.text(
                230,
                y + 11,
                17.,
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
                self.text(34, y + 11, 17., &format!("{distance:.0} m 후"), WHITE);
                self.text(
                    140,
                    y + 11,
                    17.,
                    &format!("제한  {after:.0} km/h"),
                    if after < limit { ORANGE } else { MINT },
                );
                break;
            }
        }
    }
    pub fn update(&mut self, drive: &Drive, r: &Route, selected: &Route, stop: usize) {
        self.pixels.fill(0);
        if drive.menu {
            self.selector(selected, stop, drive);
            return;
        }
        if drive.help {
            self.controls();
            return;
        }
        if drive.hud {
            let next = drive.next(r);
            let dist = (next.d - drive.position as f32).abs();
            let speed = drive.speed * 3.6;
            let here = r.sample(drive.position as f32);
            self.panel(20, 20, 315, 103, 15, PANEL, 232);
            let badge = self.fit(75, 31, 22., 126., &r.name, WHITE);
            self.panel(32, 30, 33, 32, 16, r.color, 255);
            self.text(36, 35, 19., &r.code[..2], WHITE);
            self.fit(
                badge + 14,
                34,
                18.,
                (308 - badge) as f32,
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
            self.text(34, 78, 16., "다음", MUTED);
            self.fit(74, 71, 28., 153., &next.name, WHITE);
            let distance = if dist >= 1000. {
                format!("{:.2} km", dist / 1000.)
            } else {
                format!("{dist:.0} m")
            };
            self.text(237, 79, 17., &distance, MINT);
            self.advisory(drive, r, here.limit);
            let clock = drive.clock as u32;
            self.panel(885, 20, 116, 46, 13, PANEL, 225);
            self.text(
                898,
                32,
                20.,
                &format!(
                    "{:02}:{:02}:{:02}",
                    clock / 3600,
                    clock / 60 % 60,
                    clock % 60
                ),
                WHITE,
            );
            if drive.follow {
                self.panel(885, 75, 116, 34, 9, PANEL, 225);
                self.text(898, 82, 16., "Y   따라보기", MINT);
            }
            self.panel(1011, 20, 248, 46, 13, PANEL, 225);
            self.text(1026, 32, 18., drive.view.title(), WHITE);
            self.text(
                1093,
                32,
                18.,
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
            self.text(1172, 32, 18., "Tab 운행", MUTED);
            self.panel(20, 583, 246, 117, 15, PANEL, 235);
            let danger = speed > here.limit as f64 + 0.5;
            let x = self.text(
                36,
                590,
                58.,
                &format!("{speed:.0}"),
                if danger { ORANGE } else { WHITE },
            );
            self.text(x + 6, 622, 16., "km/h", MUTED);
            self.panel(197, 595, 52, 52, 26, 0xf5584c, 255);
            self.panel(201, 599, 44, 44, 22, WHITE, 255);
            self.text(
                if here.limit >= 100. { 205 } else { 210 },
                610,
                21.,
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
            self.text(48, 660, 20., &notch, PANEL);
            self.text(
                102,
                659,
                17.,
                &format!("{:+.1}‰", here.grade * 1000.),
                WHITE,
            );
            self.fit(
                178,
                659,
                17.,
                78.,
                match (drive.lights, drive.fog_lights) {
                    (true, true) => "전조+안개",
                    (false, true) => "안개등",
                    (true, false) => "전조등",
                    _ => "소등",
                },
                MUTED,
            );
            if drive.muted {
                let y = if drive.fps.is_some() { 123 } else { 76 };
                self.panel(1158, y, 100, 32, 9, PANEL, 225);
                self.text(1170, y + 5, 17., "M   음소거", MUTED);
            }
            self.guide(drive, r);
            if drive.speed < 0.1 {
                if let Some(stop) = drive.nearby(r) {
                    self.panel(427, 640, 426, 57, 13, PANEL, 231);
                    let x = self.fit(446, 655, 24., 184., &stop.name, WHITE);
                    let timing;
                    let message = if drive.buzzer > 0. {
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
                    self.text(
                        x + 16,
                        660,
                        17.,
                        message,
                        if drive.doors || drive.buzzer > 0. {
                            ORANGE
                        } else {
                            MINT
                        },
                    );
                }
            }
        }
        if let Some(fps) = drive.fps {
            self.panel(1100, 79, 159, 35, 8, PANEL, 229);
            self.text(1110, 87, 17., &format!("Metal    {fps:.0} FPS"), MINT);
        }
    }
    fn selector(&mut self, r: &Route, stop: usize, d: &Drive) {
        self.panel(210, 83, 860, 554, 22, 0x0c1623, 249);
        self.text(244, 113, 30., "운행 선택", WHITE);
        self.text(854, 121, 17., "Esc   운전으로 돌아가기", MUTED);
        self.panel(243, 168, 435, 86, 13, 0x1d3043, 255);
        self.panel(243, 168, 7, 86, 3, r.color, 255);
        self.text(268, 177, 26., &r.name, WHITE);
        self.fit(268, 214, 18., 385., &r.title, MUTED);
        self.fit(
            245,
            266,
            18.,
            426.,
            &format!(
                "{}    {}량 편성     {:.1} km",
                r.model,
                r.cars,
                r.length / 1000.
            ),
            WHITE,
        );
        self.text(245, 305, 19., "←   노선   →         V   방향 전환", MUTED);
        self.text(245, 355, 18., "출발 시각", MUTED);
        let time = if d.menu_digits.is_empty() {
            format!("{:02}:{:02}", d.menu_minutes / 60, d.menu_minutes % 60)
        } else {
            let padded = format!("{:_<4}", d.menu_digits);
            format!("{}:{}", &padded[..2], &padded[2..])
        };
        self.text(338, 350, 26., &time, WHITE);
        for (i, label) in ["H -시", "J +시", "K -분", "L +분"].iter().enumerate() {
            let x = 464 + 52 * i as i32;
            self.panel(x, 348, 48, 38, 8, 0x24435d, 255);
            self.text(x + 6, 358, 15., label, MINT);
        }
        self.panel(244, 397, 428, 38, 8, 0x1d3043, 255);
        self.text(257, 405, 18., "Y   마우스 따라보기", WHITE);
        self.text(
            614,
            405,
            18.,
            if d.menu_follow { "켜짐" } else { "꺼짐" },
            if d.menu_follow { MINT } else { MUTED },
        );
        self.text(244, 455, 18., "출발", MUTED);
        self.fit(290, 449, 24., 164., &r.stops[stop].name, WHITE);
        self.text(461, 455, 20., "→", MINT);
        self.fit(500, 449, 24., 174., &r.stops.last().unwrap().name, WHITE);
        self.panel(244, 489, 429, 4, 2, 0x42586b, 255);
        let x0 = 244 + (429. * r.stops[stop].d / r.length) as i32;
        self.panel(x0, 489, 673 - x0, 4, 2, r.color, 255);
        for s in r.stops.iter().filter(|s| s.serve) {
            let x = 244 + (429. * s.d / r.length) as i32;
            self.panel(x - 3, 488, 6, 6, 3, if x < x0 { MUTED } else { WHITE }, 255);
        }
        self.panel(x0 - 6, 485, 12, 12, 6, MINT, 255);

        self.panel(244, 529, 431, 66, 13, MINT, 255);
        self.text(
            270,
            548,
            23.,
            if d.menu_digits.is_empty() {
                "Enter   운전 시작"
            } else {
                "출발 시각 네 자리를 입력하세요"
            },
            PANEL,
        );
        self.text(704, 168, 17., "↑ ↓   출발역 선택", MUTED);
        for (i, s) in r.stops.iter().enumerate() {
            let y = 366 + (i as i32 - stop as i32) * 43;
            if !(195..570).contains(&y) {
                continue;
            }
            if i == stop {
                self.panel(698, y - 5, 335, 38, 8, 0x24435d, 255)
            }
            self.text(711, y, 17., &s.code, if i == stop { MINT } else { MUTED });
            self.fit(
                792,
                y,
                20.,
                172.,
                &s.name,
                if s.serve { WHITE } else { MUTED },
            );
            if !s.serve {
                self.text(976, y + 3, 15., "통과", ORANGE);
            } else if i + 1 == r.stops.len() {
                self.text(976, y + 3, 15., "종점", MUTED);
            }
        }
    }
    fn controls(&mut self) {
        self.panel(290, 55, 700, 610, 22, PANEL, 249);
        self.text(324, 104, 32., "운전 조작", WHITE);
        for (i, (key, action)) in [
            ("W / S", "가속 · 제동 한 단계"),
            ("Z / A / Q", "역행 · 중립 쪽 한 단계 · 제동"),
            ("↑ / ↓", "정차 및 N에서 역전기 한 단계 이동"),
            (r"[   \   ]", "전진 · 중립 · 후진 직접 선택"),
            ("X", "출입문 자동 · 수동 전환 (±1.25 m)"),
            ("N / 1", "중립 · 비상제동 (B 또는 / 도 가능)"),
            (", / . / Space", "완해 · 제동 · 출입문"),
            ("2 / 3 / 4 / 5", "운전실 · 전방 · 외부 · 드론"),
            ("Y", "마우스 따라보기 켜기 · 끄기"),
            ("← → / 드래그 / 휠", "시선 회전 · 확대 및 축소"),
            ("Shift + ↑ ↓ / R", "상하 시선 · 시점 초기화"),
            ("Page Up / Down", "운전실 앞뒤 이동 · Shift로 높이 조절"),
            ("U / O / L", "전조등 · 안개등 · 주야간 전환"),
            ("P / H / F3 / M", "일시정지 · HUD · FPS · 음소거"),
            ("Tab / F1", "운행 선택 · 조작법 닫기"),
            ("F", "지원 계통 한 역 ATO · 다시 눌러 해제"),
        ]
        .iter()
        .enumerate()
        {
            let y = 148 + i as i32 * 31;
            self.text(324, y, 21., key, MINT);
            self.fit(565, y, 21., 400., action, WHITE);
        }
    }
}

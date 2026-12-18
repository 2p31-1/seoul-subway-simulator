//! Line 1 platform plates. Compared the actual photographs:
//! https://commons.wikimedia.org/wiki/File:140_신도림.JPG (blue, outlined
//! numbers, yellow right hook), https://commons.wikimedia.org/wiki/File:Guro_station_sign.jpg
//! (P142, rules, left hook), https://commons.wikimedia.org/wiki/File:Sindorim_Station_sign_line_1.jpg
//! (dark illuminated board, subdued trailing station) and
//! https://commons.wikimedia.org/wiki/File:Korail-113-Dobongsan-station-sign-20181122-124532.jpg
//! (white door header, blue strip and black arrow; adapted here to walls).
//! Contrast https://commons.wikimedia.org/wiki/File:20210606_1호선_동대문역_역명판.jpg
//! (Metro dotted diagram). https://m.blog.naver.com/jaddong31/221749295317
//! describes a surviving black “Kuro” pillar, not the standard blue replacement.
//! https://www.youtube.com/watch?v=r99yPDF2kCs description/transcript only:
//! 139–142, Incheon direction, Line 2 interchange; not visual evidence of type.
//! Dimensions, type weights, era assignment and transfer chips are approximations;
//! no claim of surveyed installation dates, exact logos or multilingual fine print.

use super::{Frame, LIT, Mesh, Route, Stop, Vec3, block};
use crate::fonts::{self, PLATE_MAIN, PLATE_SMALL, Weight};
use std::sync::OnceLock;

const BLUE: u32 = 0x103f89;
const WHITE: u32 = 0xf6f6ef;
const INK: u32 = 0x212931;

fn applies(line: &str, code: &str, tunnel: bool) -> bool {
    // Underground Gwangmyeong is Korail. Only the surface Seoul Station
    // platforms would be Korail at 133 (same distinction as koreanSigns.ts).
    fonts::korail_plates(line, code, tunnel)
}

// Native Stop has no English field. Keep only the four physical stop lists
// after the first lookup; never derive a neighbour by adding to a number
// (100-1, P144-1, P157-1, P174 -> P176) or by skipping non-served stops.
type Name = [String; 3]; // number, Korean, English

fn stations(line: &str) -> &'static [Name] {
    const LINES: [&str; 4] = ["K1", "K1S", "K1D", "K1G"];
    static LISTS: OnceLock<[Vec<Name>; 4]> = OnceLock::new();
    let lists = LISTS.get_or_init(|| {
        let mut db: serde_json::Value =
            serde_json::from_str(include_str!("../../../../public/data/seoul.json")).unwrap();
        LINES.map(|key| serde_json::from_value(db[key]["stops"].take()).unwrap())
    });
    &lists[LINES.iter().position(|&key| key == line).unwrap()]
}

struct Board {
    here: &'static Name,
    behind: Option<&'static Name>,
    ahead: Option<&'static Name>,
    direction: i32,
}

fn board(line: &str, code: &str, direction: i32, face: Option<usize>) -> Option<Board> {
    // Face.number survives faces.swap(0, active); vector indices do not.
    // Only assign directions known from guroPlayer / sindorimAprons. Don't
    // print the player's branch on an unrelated siding or turnback road.
    let (path, dir) = match (code, face) {
        ("141", Some(1)) => ("K1S", -1),
        ("141", Some(2)) => ("K1", -1),
        ("141", Some(3)) => ("K1S", 1),
        ("141", Some(4)) => ("K1", 1),
        ("141", Some(5)) => ("K1G", -1),
        ("141", Some(9)) => ("K1G", 1),
        ("140", Some(1 | 3)) => (line, -1),
        ("140", Some(2 | 4)) => (line, 1),
        (_, Some(_)) => (line, 0),
        (_, None) => (line, direction),
    };
    let stops = stations(path);
    let i = stops.iter().position(|s| s[0] == code)?;
    let prev = i.checked_sub(1).map(|j| &stops[j]);
    let next = stops.get(i + 1);
    let (behind, ahead) = match dir {
        1 => (prev, next),
        -1 => (next, prev),
        _ => (None, None),
    };
    Some(Board {
        here: &stops[i],
        behind,
        ahead,
        direction: dir,
    })
}

// Passenger lines, not service variants (e.g. K2D is not a third line at 140).
fn transfers(code: &str) -> &'static [(&'static str, u32)] {
    match code {
        "111" => &[("의정부", 0xf29432)],
        "113" | "145" | "P142" => &[("7", 0x788424)],
        "116" | "P149" => &[("4", 0x00a4d8)],
        "119" => &[("경춘", 0x168979)],
        "120" => &[("6", 0xb86628)],
        "123" => &[("경의중앙", 0x76bdae), ("경춘", 0x168979)],
        "135" => &[("경의중앙", 0x76bdae)],
        "136" => &[("9", 0xba9e63)],
        "137" => &[("신림", 0x617eaa)],
        "138" => &[("5", 0x9365c4)],
        "140" => &[("2", 0x00a85a)],
        "147" => &[("서해", 0x84b641)],
        "152" => &[("인천1", 0x769ed0)],
        "156" => &[("인천2", 0xf6a947)],
        "161" | "P155" => &[("수인분당", 0xe6b112)],
        _ => &[],
    }
}

// Horizontal scale for the main Korean name in the 0.94 x 0.231 box: about
// four Hangul fit at full height. Beyond that, condense, at most to 75%.
fn condense(name: &str) -> f32 {
    (4. / name.chars().count() as f32).clamp(0.75, 1.)
}

// Local right/up are always the reader's, including on the back of a sign.
struct Panel {
    p: Vec3,
    right: Vec3,
    up: Vec3,
}

impl Panel {
    fn at(&self, x: f32, y: f32, depth: f32) -> Vec3 {
        self.p + self.right * x + self.up * y + self.right.cross(self.up) * depth
    }

    fn rect(&self, m: &mut Mesh, x: f32, y: f32, w: f32, h: f32, color: u32) {
        let p = self.at(x, y, 0.);
        let r = self.right * (w * 0.5);
        let u = self.up * (h * 0.5);
        m.quad(p - r - u, p + r - u, p + r + u, p - r + u, color);
    }

    fn text(&self, m: &mut Mesh, s: &str, x: f32, y: f32, w: f32, h: f32, color: u32) {
        let (p, size) = (
            self.at(x, y, 0.009),
            if h > 0.14 { PLATE_MAIN } else { PLATE_SMALL },
        );
        if s.is_ascii() {
            fonts::lettering(
                m,
                Weight::Medium.face(),
                s,
                p,
                self.right,
                self.up,
                w,
                h,
                color,
                size,
            );
        } else {
            // Station names come baked; transfer labels use the installed face.
            let korail = Some(fonts::Style::Korail);
            fonts::name(m, korail, s, p, self.right, self.up, w, h, color, size);
        }
    }

    fn badge(&self, m: &mut Mesh, s: &str, x: f32, y: f32, r: f32, color: u32) {
        let p = self.at(x, y, 0.004);
        let ring = |i: usize| {
            let (sin, cos) = (i as f32 * std::f32::consts::TAU / 20.).sin_cos();
            p + self.right * (r * cos) + self.up * (r * sin)
        };
        for i in (0..20).step_by(2) {
            m.quad(p, ring(i), ring(i + 1), ring(i + 2), color);
        }
        self.text(m, s, x, y, r * 1.69, r * 0.91, WHITE | (color & LIT));
    }

    fn pillar(&self, m: &mut Mesh, here: &Name) {
        self.rect(m, 0., 0., 0.72, 1.01, BLUE);
        self.badge(m, &here[0], 0., 0.286, 0.159, 0x1376a8);
        self.text(m, &here[1], 0., -0.03, 0.66, 0.195, WHITE);
        self.text(m, &here[2], 0., -0.202, 0.65, 0.079, WHITE);
        let links = transfers(&here[0]);
        for (i, &(label, color)) in links.iter().enumerate() {
            let x = (2. * i as f32 + 1. - links.len() as f32) * 0.106;
            self.badge(m, label, x, -0.374, 0.092, color);
        }
        if links.is_empty() {
            self.text(m, "KORAIL", 0., -0.397, 0.23, 0.041, WHITE);
        }
    }

    fn wide(&self, m: &mut Mesh, board: &Board, to: f32, hanging: bool) {
        let classic = hanging && board.here[0] == "141";
        let (paper, ink, faint, stripe) = if !hanging {
            (0xe8e9e4, INK, 0x70767a, BLUE)
        } else if classic {
            (BLUE, WHITE, WHITE, 0xf6b622)
        } else {
            (0x102650, WHITE | LIT, 0x9caabe, 0xffc62c | LIT)
        };
        self.rect(m, 0., 0., 3.05, 0.718, paper);
        let badge = if classic { 0x1378ab } else { 0x1654ab };
        let [number, ko, en] = board.here;
        self.badge(m, number, -0.521, 0.137, 0.126, badge);
        // Long names keep the same box and narrow their glyphs instead of
        // shrinking to near the neighbours' height (가산디지털단지).
        let k = condense(ko);
        Self {
            right: self.right * k,
            ..*self
        }
        .text(m, ko, 0.118 / k, 0.14, 0.94 / k, 0.231, ink);
        self.text(m, en, 0.118, -0.065, 0.998, 0.102, ink);
        if classic {
            self.rect_at_depth(m, 0.118, 0.005, 0.99, 0.008, ink);
        }
        for (station, side, hue) in [(board.behind, -to, faint), (board.ahead, to, ink)] {
            let Some([code, name, english]) = station else {
                continue;
            };
            let x = side * 1.073;
            self.badge(m, code, x, 0.224, 0.084, badge);
            self.text(m, name, x, 0.06, 0.73, 0.116, hue);
            self.text(m, english, x, -0.075, 0.755, 0.067, hue);
        }
        self.rect_at_depth(m, 0., -0.186, 2.946, 0.047, stripe);
        if board.ahead.is_some() {
            // A single hooked end on suspended boards; the white header
            // instead uses a separate arrow next to the onward number.
            if hanging {
                let pt = |x: f32, y| self.at(x * to, y, 0.004);
                let mut points = [
                    pt(1.366, -0.269),
                    pt(1.413, -0.269),
                    pt(1.473, -0.2095),
                    pt(1.426, -0.2095),
                ];
                if to < 0. {
                    points.reverse()
                }
                m.quad(points[0], points[1], points[2], points[3], stripe);
            } else {
                self.text(
                    m,
                    if to > 0. { "→" } else { "←" },
                    to * 1.341,
                    0.219,
                    0.17,
                    0.114,
                    INK,
                );
            }
        }
        self.text(m, "KORAIL", 0., -0.284, 0.329, 0.056, ink);
    }

    fn rect_at_depth(&self, m: &mut Mesh, x: f32, y: f32, w: f32, h: f32, color: u32) {
        let layer = Self {
            p: self.at(0., 0., 0.004),
            ..*self
        };
        layer.rect(m, x, y, w, h, color);
    }
}

/// Same arguments as scenery::nameplate. False leaves the mesh untouched.
pub(super) fn nameplate(
    m: &mut Mesh,
    route: &Route,
    stop: &Stop,
    f: Frame,
    p: f32,
    side: f32,
    compact: bool,
) -> bool {
    if !applies(&route.code, &stop.code, f.tunnel) {
        return false;
    }
    let dir = if side == stop.side {
        route.dir
    } else {
        -route.dir
    };
    let Some(b) = board(&route.code, &stop.code, dir, None) else {
        return false;
    };
    let (w, h) = if compact {
        (0.765, 1.055)
    } else {
        (3.13, 0.78)
    };
    block(m, f, [p, 2.89, 0.], [0.112, h, w], 0x49545e);
    let panel = Panel {
        p: f.at(p - side * 0.062, 2.89, 0.),
        right: -f.f * side,
        up: f.up,
    };
    if compact {
        panel.pillar(m, b.here);
    } else {
        panel.wide(m, &b, -side * (dir * route.dir) as f32, false);
    }
    true
}

/// Call before the generic housing/rods. Pass Some(self.number) from
/// k1_sindorim_guro::Face::bay, None for the usual pair of boarding roads.
pub(super) fn suspended_sign(
    m: &mut Mesh,
    route: &Route,
    stop: &Stop,
    f: Frame,
    x: f32,
    y: f32,
    z: f32,
    hangers: [(f32, f32); 2],
    face: Option<usize>,
) -> bool {
    if !applies(&route.code, &stop.code, f.tunnel) {
        return false;
    }
    let gap = super::offset(f);
    let opposite = gap.abs() >= 2. && (x - gap).abs() < x.abs();
    let dir = if opposite { -route.dir } else { route.dir };
    let Some(b) = board(&route.code, &stop.code, dir, face) else {
        return false;
    };
    let top = y + 0.39;
    for (rod, mount) in hangers {
        if mount > top {
            block(
                m,
                f,
                [rod, (top + mount) * 0.5, z],
                [0.049, mount - top, 0.049],
                0x51585a,
            );
        }
    }
    block(m, f, [x, y, z], [3.13, 0.78, 0.141], 0x22272e);
    for side in [-1., 1.] {
        let panel = Panel {
            p: f.at(x, y, z - side * 0.077),
            right: f.r * side,
            up: f.up,
        };
        // Switching cabs reverses both Frame axes. Keep the arrow on the
        // same physical end of a given yard sign, not the same screen end.
        let to = side * (b.direction * route.dir) as f32;
        panel.wide(m, &b, to, true);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operator_is_not_the_tunnel_flag() {
        assert!(applies("K1G", "P144-1", true));
        assert!(applies("K1", "123", true));
        assert!(!applies("K1", "124", false));
        assert!(!applies("K1D", "133", true));
        assert!(applies("K1S", "134", false));
        assert!(!applies("K2", "234", false));
    }

    #[test]
    fn only_long_main_names_are_condensed() {
        assert_eq!(condense("독산"), 1.);
        assert_eq!(condense("금천구청"), 1.);
        assert_eq!(condense("가산디지털단지"), 0.75);
        assert!(condense("영등포") == 1. && condense("신도림") == 1.);
    }

    #[test]
    fn branch_and_terminal_are_directional() {
        for (line, branch) in [
            ("K1", "142"),
            ("K1S", "P142"),
            ("K1G", "P142"),
            ("K1D", "P142"),
        ] {
            let out = board(line, "141", 1, None).unwrap();
            let back = board(line, "141", -1, None).unwrap();
            assert_eq!(out.ahead.unwrap()[0], branch);
            assert_eq!(out.ahead, back.behind);
            assert_eq!(back.ahead.unwrap()[0], "140");
            let last = &stations(line).last().unwrap()[0];
            assert!(board(line, last, 1, None).unwrap().ahead.is_none());
            assert!(board(line, last, -1, None).unwrap().behind.is_none());
        }
        assert_eq!(
            board("K1", "141", -1, Some(3)).unwrap().ahead.unwrap()[0],
            "P142"
        );
        assert_eq!(
            board("K1D", "141", 1, Some(4)).unwrap().ahead.unwrap()[0],
            "142"
        );
        assert_eq!(
            board("K1G", "140", 1, Some(3)).unwrap().ahead.unwrap()[0],
            "139"
        );
        assert!(board("K1", "141", 1, Some(7)).unwrap().ahead.is_none());
    }
}

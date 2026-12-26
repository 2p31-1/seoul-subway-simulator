//! Boards beside the lines of the national railway, with the shapes of the signs in use.
//!
//! Shapes and the 0.60 m of the speed, release and control boards: J. Korean Soc. Saf.
//! 31(5), 2016, p. 172, figures 1 and 2. Places: 운전취급규정 (2020.1.7), articles 247, 248 and
//! 258 to 261. The shades and the size of the boards of the overhead line are estimates.
use super::props::placing::low_plates;
use super::wayside_plan::{Control, Marker, MarkerKind, PowerAction};
use crate::canvas::{Align, Baseline, Font, Outline, Pen, css};
use crate::course::Course;
use crate::js;
use crate::material::WEB_LOOK;

/// From the warning to the board where the section without power begins (article 259).
pub const FOREWARNED: f64 = 400.;
/// From the board for coasting to that place: the middle of the 150 to 200 m between AC and DC
/// (article 260).
pub const COASTING: f64 = 175.;

const BLACK: &str = "#111214";
const WHITE: &str = "#f4f5ec";
const RED: &str = "#e01212";
const GREY: &str = "#8b9092";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Face {
    Limit(f64),
    Release,
    Forewarned,
    Coast,
    Section,
    Resume,
    /// The other train control comes soon.
    Soon(Control),
}
/// What a board shows in place of the face of the web.
pub fn face(c: &Course, m: &Marker) -> Option<Face> {
    if WEB_LOOK {
        return None;
    }
    match m.kind {
        MarkerKind::Speed { limit } if low_plates(c, m.post.unwrap_or(m.d)) => {
            Some(if limit >= c.line.max { Face::Release } else { Face::Limit(limit) })
        }
        MarkerKind::Power { action, .. } => Some(match action {
            PowerAction::Warning => Face::Forewarned,
            PowerAction::Coast => Face::Coast,
            PowerAction::Section => Face::Section,
            PowerAction::Resume => Face::Resume,
        }),
        MarkerKind::Transition { to } => Some(Face::Soon(to)),
        _ => None,
    }
}
impl Face {
    pub fn name(self) -> String {
        match self {
            Face::Limit(limit) => format!("kr-line-limit-{}", js::string(limit)),
            Face::Release => "kr-line-release".into(),
            Face::Forewarned => "kr-line-forewarned".into(),
            Face::Coast => "kr-line-coast".into(),
            Face::Section => "kr-line-section".into(),
            Face::Resume => "kr-line-resume".into(),
            Face::Soon(to) => format!("kr-line-soon-{}", to.name()),
        }
    }
    /// Width and height in metres.
    pub fn plate(self) -> (f64, f64) {
        match self {
            Face::Limit(_) | Face::Release | Face::Soon(_) => (0.6, 0.6),
            _ => (0.64, 0.64),
        }
    }
    pub fn round(self) -> bool {
        !matches!(self, Face::Section | Face::Soon(_))
    }
    /// The sheet behind the face, as parts of its width and height. That of the hexagon stays
    /// inside of its slanted sides.
    pub fn sheet(self) -> (f64, f64) {
        if self == Face::Section { (0.66, 0.84) } else { (1., 1.) }
    }
    pub fn paint(self, p: &Pen, w: f64, h: f64) {
        let disc = |colour: &str, r: f64| {
            p.set_fill_style(css(colour));
            p.begin_path();
            p.arc(w / 2., h / 2., w * r, 0., 2. * js::PI);
            p.fill();
        };
        // A bar that rises to the right, between two distances from the centre.
        let bar = |colour: &str, from: f64, to: f64, rise: f64| {
            p.save();
            p.translate(w / 2., h / 2.);
            p.rotate(-rise);
            p.set_fill_style(css(colour));
            p.fill_rect(-w, h * from, w * 2., h * (to - from));
            p.restore();
        };
        let ring = || {
            p.set_stroke_style(css(GREY));
            p.set_line_width(3.);
            p.begin_path();
            p.arc(w / 2., h / 2., w * 0.49, 0., 2. * js::PI);
            p.stroke();
        };
        match self {
            Face::Limit(_) | Face::Release => {
                disc(WHITE, 0.495);
                disc(if self == Face::Release { "#0b6a1c" } else { "#ffe100" }, 0.425);
                disc(WHITE, 0.245);
                ring();
                if let Face::Limit(limit) = self {
                    write(p, &js::string(limit), [w * 0.5, h * 0.5], h * 0.3, w * 0.42, BLACK);
                }
            }
            Face::Forewarned | Face::Coast => {
                p.save();
                p.begin_path();
                p.arc(w / 2., h / 2., w * 0.495, 0., 2. * js::PI);
                p.clip();
                p.set_fill_style(css(if self == Face::Coast { WHITE } else { "#ff5a0a" }));
                p.fill_rect(0., 0., w, h);
                if self == Face::Coast {
                    bar(BLACK, -0.113, 0.113, js::PI / 4.);
                } else {
                    bar(BLACK, -0.265, -0.095, js::PI / 4.);
                    bar(BLACK, 0.095, 0.265, js::PI / 4.);
                }
                p.restore();
                ring();
            }
            Face::Section => {
                let six = Outline::svg("M43 14H213L252 128L213 242H43L4 128Z");
                p.save();
                p.clip_path(&six);
                p.set_fill_style(css(RED));
                p.fill_rect(0., 0., w, h);
                bar(WHITE, -0.168, -0.015, 0.726);
                bar(WHITE, 0.044, 0.156, 0.726);
                p.restore();
                p.set_stroke_style(css(BLACK));
                p.set_line_width(7.);
                p.stroke_path(&six);
            }
            Face::Resume => {
                disc(WHITE, 0.495);
                ring();
                p.set_fill_style(css(BLACK));
                p.fill_rect(w * 0.21, h * 0.21, w * 0.58, h * 0.58);
                p.set_fill_style(css(WHITE));
                p.fill_rect(w * 0.29, h * 0.29, w * 0.42, h * 0.42);
                write(p, "동", [w * 0.5, h * 0.5], h * 0.37, w * 0.4, RED);
            }
            Face::Soon(to) => {
                p.set_fill_style(css(BLACK));
                p.fill_rect(0., 0., w, h);
                p.set_fill_style(css(WHITE));
                p.fill_rect(w * 0.1, h * 0.1, w * 0.8, h * 0.8);
                write(p, &to.name().to_uppercase(), [w * 0.5, h * 0.35], h * 0.28, w * 0.7, BLACK);
                write(p, "예고", [w * 0.5, h * 0.67], h * 0.28, w * 0.7, BLACK);
            }
        }
    }
}
fn write(p: &Pen, text: &str, [x, y]: [f64; 2], size: f64, wide: f64, colour: &str) {
    p.set_fill_style(css(colour));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(super::wayside_boards::FACE, 700, size));
    p.fill_text(text, x, y + size * 0.032, wide);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::wayside_plan::{WaysidePlan, WaysideSite};
    use crate::seoul::changeover::{CHANGEOVER_WARNING, changeover_sections};
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    fn both_ways(line: &str) -> [Course; 2] {
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        [1.0_f64, -1.0_f64].map(|dir| {
            let start = if dir > 0.0_f64 { 0 } else { db.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(&db, line, start, dir, None, None);
            Course::new(&plan.line, dir, &tracks)
        })
    }
    fn markers(c: &Course) -> Vec<Marker> {
        WaysidePlan::of(c).sites.iter().filter_map(|s| if let WaysideSite::Marker(m) = s { Some(*m) } else { None }).collect()
    }

    /// Four boards at each section without power, in the order of the rules, for both ways.
    #[test]
    fn boards_of_a_section_without_power_stand_where_the_rules_say() {
        if WEB_LOOK {
            return;
        }
        for (line, sections) in [("K1S", 2), ("K4", 1)] {
            for c in both_ways(line) {
                let found: Vec<(f64, Face)> = markers(&c)
                    .iter()
                    .filter(|m| matches!(m.kind, MarkerKind::Power { .. }))
                    .map(|m| (m.d, face(&c, m).unwrap()))
                    .collect();
                let mut told: Vec<(f64, Face)> = vec![];
                for s in changeover_sections(&c).iter().filter(|s| s.power.is_some()) {
                    let (entry, exit): (f64, f64) = (s.start + c.half_train, s.end + c.half_train);
                    told.extend([
                        (entry - 400.0_f64, Face::Forewarned),
                        (entry - 175.0_f64, Face::Coast),
                        (entry, Face::Section),
                        (exit, Face::Resume),
                    ]);
                }
                assert_eq!(told.len(), 4 * sections, "{line} {:+}", c.dir);
                assert_eq!(found, told, "{line} {:+}", c.dir);
                // The cab speaks of it after the driver has seen the first board.
                assert!(FOREWARNED > CHANGEOVER_WARNING);
            }
        }
    }

    /// Where a limit of the national railway ends, the green ring stands and no figure.
    #[test]
    fn a_limit_ends_with_the_green_ring() {
        if WEB_LOOK {
            return;
        }
        let (mut limits, mut ends) = (0_usize, 0_usize);
        for c in both_ways("K1S").iter().chain(&both_ways("Kc")) {
            for m in markers(c) {
                let MarkerKind::Speed { limit } = m.kind else { continue };
                match face(c, &m) {
                    Some(Face::Limit(shown)) => {
                        limits += 1;
                        assert!(shown == limit && limit < c.line.max, "{} {:.0}", c.line.code, m.d);
                    }
                    Some(Face::Release) => {
                        ends += 1;
                        assert!(c.limit(m.d - 3.0_f64) < c.limit(m.d + 3.0_f64), "{} {:.0}", c.line.code, m.d);
                    }
                    // Seoul Metro has boards of its own.
                    other => assert!(other.is_none() && !low_plates(c, m.post.unwrap_or(m.d))),
                }
            }
        }
        println!("{limits} limits, {ends} ends");
        assert!(limits > 0 && ends > 0);
    }

    /// A board for the grade stands at the change of grade itself, so those of the two ways
    /// stand side by side.
    #[test]
    fn grades_are_told_where_they_change() {
        if WEB_LOOK {
            return;
        }
        let mut seen: usize = 0;
        for c in both_ways("K1S") {
            let boards: Vec<f64> = markers(&c).iter().filter(|m| matches!(m.kind, MarkerKind::Grade { .. })).map(|m| m.d).collect();
            assert!(!boards.is_empty());
            for d in boards {
                let i = c.track.profile.partition_point(|p| p[0] <= d).max(1) - 1;
                let [a, _, level]: [f64; 3] = c.track.profile[i];
                if level == 0.0_f64 {
                    seen += 1;
                    assert!((d - a).abs() < 1e-9_f64, "{:+} {d:.1}: the grade changes at {a:.1}", c.dir);
                }
            }
        }
        println!("{seen} boards between the stations");
        assert!(seen > 0);
    }

    /// The stripes rise to the right, and the colours are where they belong.
    #[test]
    fn faces_look_like_the_signs() {
        const SIZE: f64 = 256.;
        let at = |f: Face, x: f64, y: f64| {
            let p = Pen::new(SIZE, SIZE);
            f.paint(&p, SIZE, SIZE);
            let c = p.read((x * SIZE) as i32, (y * SIZE) as i32, 1, 1);
            let high = |i: usize| c[i] > 128_u8;
            (high(0), high(1), high(2), high(3))
        };
        let (black, white) = ((false, false, false, true), (true, true, true, true));
        let (red, yellow) = ((true, false, false, true), (true, true, false, true));
        assert_eq!([at(Face::Coast, 0.7, 0.3), at(Face::Coast, 0.3, 0.3)], [black, white]);
        assert_eq!([at(Face::Forewarned, 0.63, 0.12), at(Face::Forewarned, 0.5, 0.5)], [black, red]);
        assert_eq!([at(Face::Section, 0.3, 0.3), at(Face::Section, 0.5, 0.42)], [red, white]);
        assert_eq!([at(Face::Release, 0.5, 0.5), at(Face::Release, 0.5, 0.16)], [white, black]);
        assert_eq!([at(Face::Limit(80.), 0.5, 0.16), at(Face::Limit(80.), 0.5, 0.04)], [yellow, white]);
        // The corners of the discs and of the hexagon stay clear.
        for f in [Face::Limit(80.), Face::Release, Face::Coast, Face::Forewarned, Face::Section, Face::Resume] {
            assert!(!at(f, 0.02, 0.02).3, "{f:?}");
        }
    }
}

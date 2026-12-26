//! Sign pillars at the exits of Lines 7 and 8, after photographs of both kinds.
//!
//! The older one stands in three parts on a bolted plate: a yellow head, the
//! number, and the name with the line below (1418, 20750, 20763, 20812). The
//! extensions of 2012 to 2024 have a slimmer, taller one in a single piece, with
//! everything printed down one strip (5706, 24678, 29285, 29288, 41972, 44420).
//! Heights and widths are scaled against the canopies and steps beside them.
use super::exit_form::Site;
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::Batch;
use crate::scene::sign_readings::readings;
use crate::scene::subway_entrances::Entrance;
use std::sync::Arc;

/// Label, number of the station and colour of one line.
type Spot = (&'static str, &'static str, &'static str);
/// The lines of each station whose pillars are black in exit-form.json or exit-shape.json.
const STATIONS: [(&str, &[Spot]); 47] = [
    ("수락산", &[("7호선", "711", "#6f7a35")]),
    ("마들", &[("7호선", "712", "#6f7a35")]),
    ("중계", &[("7호선", "714", "#6f7a35")]),
    ("하계", &[("7호선", "715", "#6f7a35")]),
    ("공릉", &[("7호선", "716", "#6f7a35")]),
    ("먹골", &[("7호선", "718", "#6f7a35")]),
    ("중화", &[("7호선", "719", "#6f7a35")]),
    ("상봉", &[("7호선", "720", "#6f7a35")]),
    ("면목", &[("7호선", "721", "#6f7a35")]),
    ("사가정", &[("7호선", "722", "#6f7a35")]),
    ("용마산", &[("7호선", "723", "#6f7a35")]),
    ("중곡", &[("7호선", "724", "#6f7a35")]),
    ("어린이대공원", &[("7호선", "726", "#6f7a35")]),
    ("내방", &[("7호선", "735", "#6f7a35")]),
    ("남성", &[("7호선", "737", "#6f7a35")]),
    ("숭실대입구", &[("7호선", "738", "#6f7a35")]),
    ("보라매", &[("7호선", "742", "#6f7a35")]),
    ("신풍", &[("7호선", "743", "#6f7a35")]),
    ("가산디지털단지", &[("7호선", "746", "#6f7a35")]),
    ("철산", &[("7호선", "747", "#6f7a35")]),
    ("천왕", &[("7호선", "749", "#6f7a35")]),
    ("온수", &[("1호선", "145", "#0052a4"), ("7호선", "750", "#6f7a35")]),
    ("부천종합운동장", &[("7호선", "752", "#6f7a35")]),
    ("춘의", &[("7호선", "753", "#6f7a35")]),
    ("신중동", &[("7호선", "754", "#6f7a35")]),
    ("상동", &[("7호선", "756", "#6f7a35")]),
    ("삼산체육관", &[("7호선", "757", "#6f7a35")]),
    ("굴포천", &[("7호선", "758", "#6f7a35")]),
    ("산곡", &[("7호선", "760", "#6f7a35")]),
    ("별내", &[("8호선", "804", "#e0357f"), ("경춘선", "", "#3a9aa8")]),
    ("다산", &[("8호선", "805", "#e0357f")]),
    ("동구릉", &[("8호선", "806", "#e0357f")]),
    ("장자호수공원", &[("8호선", "808", "#e0357f")]),
    ("암사역사공원", &[("8호선", "809", "#e0357f")]),
    ("암사", &[("8호선", "810", "#e0357f")]),
    ("강동구청", &[("8호선", "812", "#e0357f")]),
    ("몽촌토성", &[("8호선", "813", "#e0357f")]),
    ("석촌", &[("8호선", "815", "#e0357f"), ("9호선", "933", "#bdb092")]),
    ("송파", &[("8호선", "816", "#e0357f")]),
    ("가락시장", &[("3호선", "350", "#ef7c1c"), ("8호선", "817", "#e0357f")]),
    ("문정", &[("8호선", "818", "#e0357f")]),
    ("장지", &[("8호선", "819", "#e0357f")]),
    ("복정", &[("8호선", "820", "#e0357f")]),
    ("산성", &[("8호선", "822", "#e0357f")]),
    ("남한산성입구", &[("8호선", "823", "#e0357f")]),
    ("단대오거리", &[("8호선", "824", "#e0357f")]),
    ("신흥", &[("8호선", "825", "#e0357f")]),
];
fn spots(e: &Entrance) -> Option<&'static [Spot]> {
    STATIONS.iter().find(|s| s.0 == e.station).map(|s| s.1)
}

/// How the lower third of a slim pillar is finished.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Foot {
    /// Fine level grooves, west of Onsu.
    Level,
    /// Upright flutes, north of Amsa.
    Upright,
    /// Sangok and Seongnam.
    Plain,
}
fn slim(e: &Entrance) -> Option<Foot> {
    Some(match e.station {
        "까치울" | "부천종합운동장" | "춘의" | "신중동" | "부천시청" | "상동" | "삼산체육관" | "굴포천" => Foot::Level,
        "별내" | "다산" | "동구릉" | "구리" | "장자호수공원" | "암사역사공원" => Foot::Upright,
        "산곡" | "석남" => Foot::Plain,
        _ => return None,
    })
}

const FACE: [&str; 5] = ["Seoul", "Noto Sans JP Variable", "Noto Sans KR", "Malgun Gothic", "sans-serif"];
const WHITE: &str = "#f1f0ec";
const YELLOW: &str = "#f2b21c";

/// Writing down the middle of a face `w` metres wide, in metres from the top.
struct Strip<'a> {
    pen: &'a Pen,
    w: f64,
    px: f64,
}
impl Strip<'_> {
    fn text(&self, t: &str, y: f64, size: f64, color: &str, weight: u16) {
        self.pen.set_fill_style(css(color));
        self.pen.set_font(Font::new(&FACE, weight, size * self.px));
        self.pen.fill_text(t, self.w / 2. * self.px, y * self.px, (self.w - 0.035) * self.px);
    }
    fn fill(&self, color: &str, x: f64, y: f64, w: f64, h: f64) {
        self.pen.set_fill_style(css(color));
        self.pen.fill_rect(x * self.px, y * self.px, w * self.px, h * self.px);
    }
    /// The number of the exit, heavier than the typeface goes.
    fn number(&self, t: &str, y: f64, size: f64) {
        self.pen.set_stroke_style(css(YELLOW));
        self.pen.set_line_width(size * 0.035 * self.px);
        self.text(t, y, size, YELLOW, 700);
        self.pen.stroke_text(t, self.w / 2. * self.px, y * self.px, (self.w - 0.035) * self.px);
    }
    /// Two people below a pair of arrows, for a lift.
    fn lift(&self, y: f64) {
        for (x, up) in [(-0.034, 1.), (0.034, -1.)] {
            let at = |u: f64, v: f64| ((self.w / 2. + x + u) * self.px, (y + v) * self.px);
            let c = self.pen;
            c.set_fill_style(css(WHITE));
            c.begin_path();
            for (i, (u, v)) in [(0., -0.012 * up), (0.017, 0.01 * up), (-0.017, 0.01 * up)].into_iter().enumerate() {
                let (u, v) = at(u, v + 0.02);
                if i == 0 { c.move_to(u, v) } else { c.line_to(u, v) }
            }
            c.close_path();
            c.fill();
            let (u, v) = at(0., 0.058);
            c.begin_path();
            c.arc(u, v, 0.0125 * self.px, 0., 2. * js::PI);
            c.fill();
            self.fill(WHITE, self.w / 2. + x - 0.022, y + 0.075, 0.044, 0.042);
            self.fill(WHITE, self.w / 2. + x - 0.013, y + 0.115, 0.026, 0.048);
        }
    }
    /// A yellow panel with a plain train seen from the front.
    fn head(&self, y: f64, width: f64, side: f64) {
        self.fill(YELLOW, (self.w - width) / 2., y, width, side);
        let x = (self.w - side) / 2.;
        let part = |color: &str, u: f64, v: f64, w: f64, h: f64| self.fill(color, x + u * side, y + v * side, w * side, h * side);
        let ink = "#2b2a2a";
        part(ink, 0.27, 0.14, 0.46, 0.52);
        part(YELLOW, 0.33, 0.24, 0.34, 0.17);
        part(YELLOW, 0.34, 0.52, 0.07, 0.06);
        part(YELLOW, 0.59, 0.52, 0.07, 0.06);
        part(ink, 0.22, 0.72, 0.56, 0.045);
        part(ink, 0.17, 0.82, 0.66, 0.045);
    }
    /// The name down the strip, then its other scripts. Returns the end.
    fn name(&self, e: &Entrance, top: f64, pitch: f64, size: f64, room: f64, small: f64) -> f64 {
        let pitch = js::min(pitch, room / e.station.chars().count() as f64);
        let mut y = top;
        for t in e.station.chars() {
            self.text(t.encode_utf8(&mut [0; 4]), y + pitch / 2., js::min(size, pitch * 0.92), WHITE, 700);
            y += pitch;
        }
        y += small * 0.75;
        self.text(e.en, y, small, WHITE, 500);
        for t in readings(e.station).unwrap_or_default().split("   ") {
            y += small * 1.12;
            self.text(t.trim(), y, small * 0.8, WHITE, 500);
        }
        y + small * 0.6
    }
    /// One disc for each line, with the number of the station over its name.
    fn discs(&self, list: &[Spot], mut y: f64, r: f64) -> f64 {
        for &(label, code, color) in list {
            self.pen.set_fill_style(css(color));
            self.pen.begin_path();
            self.pen.arc(self.w / 2. * self.px, y * self.px, r * self.px, 0., 2. * js::PI);
            self.pen.fill();
            if code.is_empty() {
                self.text(label, y, r * 0.55, WHITE, 700);
            } else {
                self.text(code, y - r * 0.36, r * 0.48, WHITE, 500);
                self.text(label, y + r * 0.24, r * 0.6, WHITE, 700);
            }
            y += r * 2.25;
        }
        y - r
    }
}

const OLD: [f64; 2] = [0.455, 3.66];
const SLIM: [f64; 2] = [0.32, 4.1];
/// Where the grooves of a slim pillar begin, from its top.
const FLUTES: f64 = 2.76;

fn old_print(c: &Pen, e: &Entrance, list: &[Spot], px: f64) {
    let [w, h] = OLD;
    let s = Strip { pen: c, w, px };
    s.fill("#343235", 0., 0., w, h);
    // Each part has a raised rim, and a shadow parts it from the next.
    for [from, to] in [[0., 0.345], [0.365, 1.], [1.02, h]] {
        s.fill("#45434a", 0.012, from + 0.012, w - 0.024, to - from - 0.024);
        s.fill("#302e32", 0.02, from + 0.02, w - 0.04, to - from - 0.04);
    }
    for y in [0.345, 1.] {
        s.fill("#0f0e10", 0., y, w, 0.02);
    }
    s.head(0.03, w - 0.06, 0.285);
    s.text("출입구", 0.465, 0.075, WHITE, 700);
    s.number(e.exit, 0.665, 0.25);
    s.text("EXIT", 0.875, 0.095, WHITE, 700);
    let end = s.name(e, 1.1, 0.42, 0.185, 1.26, 0.085);
    s.discs(list, js::max(end + 0.16, 2.3), 0.112);
}
fn slim_print(c: &Pen, e: &Entrance, foot: Foot, list: &[Spot], px: f64) {
    let [w, h] = SLIM;
    let s = Strip { pen: c, w, px };
    let (body, dark, light) = if foot == Foot::Upright { ("#35312e", "#201d1b", "#4a4541") } else { ("#4d4b48", "#353331", "#5e5b57") };
    s.fill(body, 0., 0., w, h);
    s.head(0.05, w - 0.09, w - 0.09);
    s.number(e.exit, 0.42, 0.19);
    s.text("출입구", 0.555, 0.058, YELLOW, 700);
    s.text("Entrance", 0.62, 0.042, YELLOW, 500);
    let end = s.name(e, 0.72, 0.19, 0.15, 0.96, 0.05);
    let y = s.discs(list, js::max(end + 0.12, 2.05), 0.085);
    if foot == Foot::Upright {
        s.lift(y + 0.02);
    }
    let step = 0.04;
    match foot {
        Foot::Level => {
            for i in 0..((h - FLUTES) / step) as usize {
                let y = FLUTES + i as f64 * step;
                s.fill(dark, 0., y, w, 0.013);
                s.fill(light, 0., y + 0.013, w, 0.006);
            }
        }
        Foot::Upright => {
            for i in 0..(w / step) as usize {
                let x = (i as f64 + 0.35) * step;
                s.fill(dark, x, FLUTES, 0.016, h - FLUTES);
                s.fill(light, x + 0.016, FLUTES, 0.006, h - FLUTES);
            }
        }
        Foot::Plain => {}
    }
}

/// Whether the pillar of this exit is one of these.
pub fn serves(e: &Entrance) -> bool {
    spots(e).is_some()
}
/// The pillar at `u`, `v` beside an exit. `name` is the key of its print.
pub fn exit_pillar(b: &Batch, e: &Entrance, s: &Site, u: f64, v: f64, name: &str) {
    let list = spots(e).unwrap_or_default();
    let foot = slim(e);
    let [w, h] = if foot.is_some() { SLIM } else { OLD };
    let key = mat(name);
    if !b.kit.has(key) {
        let px = 440.;
        let map = canvas_map(js::round(w * px), js::round(h * px), |c, _, _| {
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            match foot {
                Some(foot) => slim_print(c, e, foot, list, px),
                None => old_print(c, e, list, px),
            }
        });
        b.kit.sign(name, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    let (y, block) = ((s.ground)(u, v), s.block);
    if foot.is_some() {
        block(key, u, y + h / 2., v, w, h, w, 0xffffff);
        block(Mat::PAINT, u, y + h + 0.012, v, w + 0.006, 0.025, w + 0.006, 0x2c2a29);
        block(Mat::PAINT, u, y - 0.05, v, w - 0.02, 0.2, w - 0.02, 0x2c2a29);
        return;
    }
    // Plate and bolts, then the parts with a gap below the head and the number.
    block(Mat::STEEL, u, y + 0.015, v, 0.62, 0.05, 0.62, 0x4a4643);
    for (p, q) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        block(Mat::STEEL, u + p * 0.265, y + 0.06, v + q * 0.265, 0.035, 0.05, 0.035, 0x5d5a57);
    }
    block(Mat::PAINT, u, y + 0.055, v, w - 0.05, 0.05, w - 0.05, 0x29272a);
    block(key, u, y + 0.07 + h / 2., v, w, h, w, 0xffffff);
    block(Mat::PAINT, u, y + 0.07 + h + 0.012, v, w + 0.006, 0.025, w + 0.006, 0x29272a);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::exit_shape::exit_shape;
    use crate::scene::stations::exit_form::Totem;
    use crate::scene::subway_entrances::entrances;

    /// Every listed black pillar of the two lines finds its lines, and no
    /// station is listed in vain.
    #[test]
    fn every_station_of_the_table_has_a_pillar() {
        let black: Vec<_> = entrances().filter(|e| exit_shape(e).pole == Some(Totem::Black)).map(|e| e.station).collect();
        for (station, list) in STATIONS {
            assert!(!list.is_empty() && black.contains(&station), "{station}");
        }
        for station in ["중곡", "신풍", "춘의", "별내", "산곡"] {
            assert!(STATIONS.iter().any(|s| s.0 == station), "{station}");
        }
    }
}

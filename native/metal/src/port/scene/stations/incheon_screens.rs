//! src/scene/stations/incheon-screens.ts
//!
//! Prints on the glass of the full-height screens. None of these lines has a
//! bar across the panes: emergency panes and sliding leaves carry strips,
//! notices and warnings instead. Heights are read off the doors, 2.3 m high.
//! Incheon 1: a red strip with a yellow middle and a long yellow plate with
//! round ends and a thin red rim on the emergency panes, blue priority strips
//! on the leaves (#29125, #4832, #6590, #6268, #6120, #18531). The plates and
//! their strips are green from Campus Town to the International Business
//! District (#4303, #2038, #4815, #4816); the panes without a plate keep the
//! red strip there (#4811, #4815).
//! Incheon 2: a green strip and a round lock in a broad black stile, an
//! orange-red strip on the leaves (#23130, #20479, #1977).
//! Seohae: rows of white dots over a red strip, a pale strip and a yellow
//! notice at the foot of the leaves (#19295, #513, #390, #6166).
use super::incheon1_guide::seoul;
use crate::canvas::{Align, Baseline, Pen, canvas_map, css, rgba};
use crate::course::Platform;
use crate::js::{self, PI, abs, min};
use crate::material::mat;
use crate::scene::geometry::{Batch, HALF, WHITE, random};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Old,
    Green,
    Two,
    Seohae,
}
pub fn screen_look(route: &str, st: &Platform) -> Option<Look> {
    let id = &*st.stop.code;
    match route {
        "Kb" => Some(Look::Two),
        "Ka" => Some(if id > "I132" || id < "I110" { Look::Green } else { Look::Old }),
        "Ki" if !st.outside && id >= "S13" => Some(Look::Seohae),
        _ => None,
    }
}
impl Look {
    /// Paint of the frames and of the sill under the panes.
    pub fn frame(self) -> [u32; 2] {
        match self {
            Look::Old => [0xa3abb2, 0x9ba2a7],
            Look::Green => [0xaab0b4, 0xa3a8aa],
            Look::Two => [0x9b9fa3, 0xc6c7c3],
            Look::Seohae => [0xa9b2ba, 0xa9b2ba],
        }
    }
    /// Pale silver of the head, on which the names are printed directly
    /// (#955, #513, #516, #5570). Line 2 has a white head of its own.
    pub fn head(self) -> Option<u32> {
        match self {
            Look::Old => Some(0xdde4ea),
            Look::Green => Some(0xe4e6e6),
            Look::Seohae => Some(0xe6e9ea),
            Look::Two => None,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Look::Old => "old",
            Look::Green => "green",
            Look::Two => "two",
            Look::Seohae => "seohae",
        }
    }
}

const W: f64 = 512.;
const H: f64 = 720.;
const LOW: f64 = 0.195;
const TALL: f64 = 2.02;
/// Picture row of a height over the platform.
fn row(h: f64) -> f64 {
    (LOW + TALL - h) / TALL * H
}
fn strip(p: &Pen, h: f64, deep: f64, from: f64, to: f64, color: &str) {
    p.set_fill_style(css(color));
    p.fill_rect(from, row(h + deep / 2.), to - from, deep / TALL * H);
}
#[allow(clippy::too_many_arguments)]
fn words(p: &Pen, text: &str, x: f64, h: f64, size: f64, color: &str, width: f64, align: Align) {
    p.set_fill_style(css(color));
    p.set_text_align(align);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(seoul(700, size));
    p.fill_text(text, x, row(h), width);
}
fn ring(p: &Pen, x: f64, h: f64, r: f64, fill: Option<&str>, edge: &str) {
    p.set_fill_style(fill.map_or(rgba(0., 0., 0., 0.), css));
    p.set_stroke_style(css(edge));
    p.set_line_width(r * 0.24);
    p.begin_path();
    p.arc(x, row(h), r, 0., PI * 2.);
    p.fill();
    p.stroke();
}
fn triangle(p: &Pen, x: f64, h: f64, r: f64, color: &str, mark: &str) {
    let y = row(h);
    p.set_fill_style(css(color));
    p.begin_path();
    p.move_to(x, y - r);
    p.line_to(x + r * 1.1, y + r * 0.85);
    p.line_to(x - r * 1.1, y + r * 0.85);
    p.fill();
    p.set_fill_style(css(mark));
    p.fill_rect(x - r * 0.1, y - r * 0.4, r * 0.2, r * 0.65);
    p.fill_rect(x - r * 0.1, y + r * 0.42, r * 0.2, r * 0.2);
}
#[allow(clippy::too_many_arguments)]
fn notice(p: &Pen, x: f64, h: f64, w: f64, k: f64, top: &str, sheet: &str) {
    let y = row(h);
    p.set_fill_style(css(sheet));
    p.fill_rect(x - w / 2., y - k / 2., w, k);
    p.set_fill_style(css(top));
    p.fill_rect(x - w / 2., y - k / 2., w, k * 0.27);
    p.set_fill_style(css("#6b6b66"));
    for i in 0..4 {
        p.fill_rect(x - w * 0.38, y - k * 0.12 + i as f64 * k * 0.14, w * if i == 3 { 0.5 } else { 0.76 }, 2.5);
    }
}
#[allow(clippy::too_many_arguments)]
fn dots(p: &Pen, h: f64, rows: u32, from: f64, to: f64, color: &str, r: f64, gap: f64) {
    p.set_fill_style(css(color));
    for j in 0..rows {
        let y = row(h) + (j as f64 - (rows - 1) as f64 / 2.) * gap;
        let mut x = from;
        while x <= to {
            disc(p, x, y, r);
            x += gap;
        }
    }
}
fn disc(p: &Pen, x: f64, y: f64, r: f64) {
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}

/// The side of the stile shared by a pair of emergency panes.
#[derive(Clone, Copy, PartialEq)]
enum Inner {
    Left,
    Right,
    None,
}

/// One emergency pane.
fn pane(p: &Pen, look: Look, inner: Inner, extra: bool, green: bool) {
    let at = |u: f64| if inner == Inner::Left { W - u } else { u };
    let span = |u: f64, v: f64| if at(u) < at(v) { (at(u), at(v)) } else { (at(v), at(u)) };
    match look {
        Look::Two => {
            if inner != Inner::None {
                let (a, b) = span(W - 86., W);
                p.set_fill_style(css("#141517"));
                p.fill_rect(a, 0., b - a, H);
                ring(p, at(W - 44.), 1.04, 19., Some("#b9bcbc"), "#7f8384");
                notice(p, at(W - 128.), 1.1, 56., 82., "#e9d32a", "#eeeeea");
            }
            let (a, b) = span(24., if inner == Inner::None { W - 24. } else { W - 100. });
            strip(p, 0.9, 0.072, a, b, "#63bd45");
            strip(p, 0.9, 0.072, a + (b - a) * 0.3, a + (b - a) * 0.78, "#e9b43a");
            words(p, "비상시 사용하는 문", a + (b - a) * 0.54, 0.9, 20., "#2a2a28", (b - a) * 0.44, Align::Center);
            if extra {
                let (c, d) = span(8., if inner == Inner::None { W - 8. } else { W - 92. });
                network(p, c, d);
            }
        }
        Look::Seohae => {
            dots(p, 1.3, 6, 64., W - 64., "#dfe4e2", 4., 14.);
            strip(p, 1.08, 0.074, 44., W - 44., "#b9303a");
            words(p, "비상문   EMERGENCY EXIT DOOR   非常門", W / 2., 1.08, 19., "#f4eeee", W - 130., Align::Center);
            notice(p, at(W - 60.), 1.72, 54., 84., "#c93a40", "#e7ecd9");
            if extra {
                let (a, w, y) = (W * 0.2, W * 0.52, row(1.98));
                let k = row(1.52) - y;
                p.set_fill_style(css("#f3f5f0"));
                p.fill_rect(a, y, w, k);
                p.set_fill_style(css("#8cc63f"));
                p.fill_rect(a, y, w * 0.36, k * 0.2);
                p.fill_rect(a + w * 0.08, y + k * 0.58, w * 0.84, 5.);
                p.set_fill_style(css("#55585a"));
                for i in 0..12 {
                    p.fill_rect(a + w * (0.09 + 0.074 * i as f64), y + k * if i % 2 > 0 { 0.66 } else { 0.38 }, 4., k * 0.16);
                }
                ring(p, a + w * 0.34, 1.86, 13., Some("#c8323c"), "#ffffff");
            }
        }
        Look::Old | Look::Green => {
            // `extra` panes have the plate of `GlassMarks::plate` over the strip.
            if green {
                strip(p, 0.93, 0.06, 30., W - 30., "#5fa535");
                words(p, "비상시 사용하는 문", W / 2., 0.93, 21., "#1f3a16", W * 0.5, Align::Center);
            } else {
                strip(p, 0.93, 0.06, 30., W - 30., "#d23a32");
                strip(p, 0.93, 0.06, W * 0.27, W * 0.77, "#f0b840");
                words(p, "비상시 사용하는 문", W * 0.52, 0.93, 20., "#4a2a1c", W * 0.42, Align::Center);
            }
            notice(p, at(W - 62.), 1.72, 60., 92., "#e6c440", "#efead2");
        }
    }
}
/// Metres of the plate on the emergency panes of Incheon 1, scaled on the strip
/// 0.93 m over the platform in #6590.
const PLATE: [f64; 2] = [0.485, 0.19];
const PLATE_AT: f64 = 1.385;
/// Whether the plates of a station are green.
fn green_plates(id: &str) -> bool {
    ("I133"..="I138").contains(&id)
}
/// The plate itself: round ends, a thin red rim, letters of a dark green.
fn exit_plate(p: &Pen, green: bool) {
    let (w, h) = (p.width(), p.height());
    let pill = |edge: f64, color: &str| {
        let r = h / 2. - edge;
        p.set_fill_style(css(color));
        p.begin_path();
        p.arc(edge + r, h / 2., r, PI * 0.5, PI * 1.5);
        p.arc(w - edge - r, h / 2., r, PI * 1.5, PI * 2.5);
        p.fill();
    };
    pill(2., if green { "#9a3a22" } else { "#dd3f2b" });
    pill(2. + h * 0.07, if green { "#62bd1c" } else { "#f2e81e" });
    p.set_fill_style(css("#1d3b17"));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(seoul(700, h * 0.42));
    for (i, text) in ["비", "상", "문"].into_iter().enumerate() {
        p.fill_text(text, w * (0.5 + 0.215 * (i as f64 - 1.)), h * 0.42, None);
    }
    p.set_font(seoul(500, h * 0.17));
    p.fill_text("Emergency Door", w / 2., h * 0.735, w * 0.56);
}
/// Network map over the upper half of the pane.
fn network(p: &Pen, c: f64, d: f64) {
    const COLORS: [&str; 14] = [
        "#1d4f9c", "#3ba547", "#e8782a", "#4aa3cf", "#8b4f99", "#c0851f", "#6b7a2a", "#d3557e", "#1f9a8a", "#b0302f", "#77a8d8", "#4c5a8a",
        "#c9a227", "#5aa9a0",
    ];
    let y = row(2.18);
    let k = row(1.3) - y;
    p.set_fill_style(css("#f2f3f1"));
    p.fill_rect(c, y, d - c, k);
    p.set_fill_style(css("#26282b"));
    p.fill_rect(c, y, d - c, k * 0.09);
    p.set_fill_style(css("#e4e6e4"));
    p.fill_rect(c + (d - c) * 0.03, y + k * 0.035, (d - c) * 0.3, k * 0.03);
    // Thin lines that turn by eighths, with stops along them (23130).
    let rng = random(23130.);
    let (dx, dy) = ((d - c) / 26., k * 0.86 / 17.);
    let g = |m: i32, n: i32| (c + dx * m as f64, y + k * 0.12 + dy * n as f64);
    p.set_line_width(1.8);
    for (i, color) in COLORS.into_iter().enumerate() {
        let mut u = 1 + (rng.next() * 3.).floor() as i32;
        let mut v = 1 + (i as i32 * 5 + 2) % 15;
        let mut stops = vec![g(u, v)];
        p.set_stroke_style(css(color));
        p.begin_path();
        p.move_to(stops[0].0, stops[0].1);
        while u < 24 {
            let run = 2 + (rng.next() * 4.).floor() as i32;
            let way = if v < 4 {
                1
            } else if v > 12 {
                -1
            } else if rng.next() < 0.5 {
                -1
            } else {
                1
            };
            let turn = if rng.next() < 0.62 { way } else { 0 };
            for _ in 0..run {
                if u >= 25 || turn != 0 && !(1..16).contains(&(v + turn)) {
                    break;
                }
                u += 1;
                v += turn;
                stops.push(g(u, v));
            }
            if turn != 0 && (v <= 1 || v >= 15) {
                u += 1;
                stops.push(g(u, v));
            }
            let (x, y) = g(u, v);
            p.line_to(x, y);
        }
        p.stroke();
        p.set_fill_style(css("#fdfdfb"));
        for (x, y) in stops {
            disc(p, x, y, 2.2);
            p.set_line_width(1.);
            p.stroke();
            p.set_line_width(1.8);
        }
    }
}

/// One sliding leaf. `right` is the leaf on the reader's right.
fn leaf(p: &Pen, look: Look, right: bool, plate: bool) {
    let at = |u: f64| if right { u } else { W - u };
    let arrow = |x: f64, h: f64, r: f64, ink: &str| {
        ring(p, x, h, r, None, ink);
        let k = if right { 1. } else { -1. };
        let y = row(h);
        p.set_fill_style(css(ink));
        p.begin_path();
        p.move_to(x + k * r * 0.5, y);
        p.line_to(x - k * r * 0.32, y - r * 0.5);
        p.line_to(x - k * r * 0.32, y + r * 0.5);
        p.fill();
    };
    match look {
        Look::Two => {
            strip(p, 1.09, 0.125, 26., W - 26., "#dd672b");
            arrow(at(66.), 1.09, 17., "#2a2422");
            if right {
                for i in 0..3 {
                    ring(p, W - 66. - i as f64 * 42., 1.09, 15., Some("#efe4dc"), "#a83232");
                }
            }
            triangle(p, 72., 0.36, 22., "#c9d22e", "#1c1d1a");
            let text = if right { "Please, Mind the gap" } else { "발빠짐 주의" };
            words(p, text, 106., 0.36, 38., "#c9d22e", W - 160., Align::Left);
        }
        Look::Seohae => {
            strip(p, 1.24, 0.095, 26., W - 26., "#b4c2c0");
            if right {
                for i in 0..3 {
                    ring(p, 86. + i as f64 * 46., 1.24, 15., Some("#e9ecea"), "#b9363c");
                }
                p.set_fill_style(css("#ffffff"));
                for i in 0..4 {
                    p.fill_rect(230., row(1.275) + i as f64 * 8., W - 262., 3.5);
                }
            } else {
                dots(p, 1.24, 3, 40., W * 0.4, "#23282a", 4., 12.);
                words(p, "타는 곳", W * 0.6, 1.24, 28., "#23282a", 110., Align::Center);
            }
            arrow(if right { 46. } else { W - 62. }, 1.24, 15., "#23282a");
            strip(p, 0.36, 0.17, 34., W - 34., "#f0c223");
            triangle(p, 76., 0.36, 26., "#1f1f1d", "#f0c223");
            let [first, second] = if right {
                ["무리한 승하차 금지", "사고와 열차 지연의 원인이 됩니다"]
            } else {
                ["발빠짐 주의", "열차와 승강장 사이가 넓습니다"]
            };
            words(p, first, 114., 0.395, 36., "#b3282c", W - 170., Align::Left);
            words(p, second, 114., 0.325, 23., "#1f1f1d", W - 170., Align::Left);
        }
        Look::Old | Look::Green => {
            strip(p, 0.93, 0.1, 24., W - 24., "#23479b");
            for x in [56., W - 56.] {
                ring(p, x, 0.93, 16., Some("#f1f3f6"), "#f1f3f6");
                p.set_fill_style(css("#23479b"));
                disc(p, x, row(0.93) - 7., 4.);
                p.fill_rect(x - 4., row(0.93) - 3., 8., 12.);
            }
            let text = if right { "교통약자를 배려해 주세요" } else { "유모차를 먼저 태워주세요" };
            words(p, text, W / 2., 0.93, 26., "#f1f3f6", W - 170., Align::Center);
            notice(p, at(W - 70.), 1.55, 58., 84., "#e6b83a", "#f0ead6");
            if plate {
                // A solid yellow warning right under the strip (#5569, #5629).
                strip(p, 0.72, 0.29, 30., W - 30., "#f3c81c");
                triangle(p, 104., 0.72, 40., "#1f1f1d", "#f3c81c");
                words(p, "발빠짐 주의", 164., 0.77, 56., "#b3282c", 300., Align::Left);
                words(p, "Please, Mind the gap", 166., 0.655, 28., "#1f1f1d", 290., Align::Left);
                return;
            }
            triangle(p, W * 0.3, 0.4, 22., "#e8a033", "#1f1f1d");
            words(p, "발빠짐 주의", W * 0.3 + 36., 0.4, 38., "#e8a033", 230., Align::Left);
            words(p, "Please, Mind the gap", W * 0.3 + 36., 0.33, 17., "#e8a033", 220., Align::Left);
        }
    }
}

/// Marks for the panes and leaves of one edge. `x` lies on the glass and `s`
/// leads to the platform.
pub struct GlassMarks<'a> {
    b: &'a Batch,
    pub look: Look,
    st: &'a Platform,
    s: f64,
    f: f64,
    /// Whether chainage grows towards the right of somebody facing the doors.
    forward: bool,
}
pub fn glass_marks<'a>(b: &'a Batch, look: Look, st: &'a Platform, x: f64, s: f64, f: f64) -> GlassMarks<'a> {
    let d = st.d;
    let (o, view, along) = (b.coord(d, x, 0.), b.coord(d, x - s, 0.), b.coord(d + 1., x, 0.));
    let forward = (view.x - o.x) * (along.z - o.z) - (view.z - o.z) * (along.x - o.x) > 0.;
    GlassMarks { b, look, st, s, f, forward }
}
impl GlassMarks<'_> {
    fn print(&self, to: &Batch, name: &str, draw: impl FnOnce(&Pen), [at, q, l]: [f64; 3]) {
        let name = format!("Incheon screen {} {name}", self.look.name());
        let key = mat(&name);
        let kit = &self.b.kit;
        if !kit.has(key) {
            kit.sign(&name, &Arc::new(canvas_map(W, H, |p, _, _| draw(p))), 0.8);
            kit.edit(key, false, |m| m.alpha_test = 0.48);
        }
        to.own_sign(key);
        // One sheet on the platform side. Two would show side by side through the
        // glass; the driver sees the back of this one, as in life.
        to.face(key, at, q + self.s * (0.018 + to.print_gap(at)), self.f + LOW + TALL / 2., l, TALL, self.s * HALF, WHITE, 0.);
    }
    /// The emergency pane number `j` of `count`, `l` metres long.
    pub fn pane(&self, at: f64, q: f64, l: f64, j: f64, count: f64, extra: bool) {
        if l < 0.6 {
            return;
        }
        let look = self.look;
        // One pane in a long run of doors carries the map.
        let extra = extra
            && (look != Look::Two || j == min(1., count - 1.) && abs(js::round((at - self.st.d) / 5.)) % 4. == 2.);
        let (inner, name) = if count % 2. == 1. {
            (Inner::None, "none")
        } else if (j % 2. == 0.) == self.forward {
            (Inner::Right, "right")
        } else {
            (Inner::Left, "left")
        };
        let own = matches!(look, Look::Old | Look::Green);
        // Every pane of the stations of 2025 has a plate (#6268, #6590, #2050).
        let extra = extra || own && &*self.st.stop.code < "I110";
        let green = own && extra && green_plates(&self.st.stop.code);
        let name = format!("pane {name}{}", if green { " green" } else if extra && !own { " print" } else { "" });
        self.print(self.b, &name, |p| pane(p, look, inner, extra, green), [at, q, l]);
        if own && extra {
            self.plate(at, q, green);
        }
    }
    /// The sheet of the pane is clear here, so both can share one plane.
    fn plate(&self, at: f64, q: f64, green: bool) {
        let name = format!("Incheon exit plate {}", if green { "green" } else { "yellow" });
        let key = mat(&name);
        let kit = &self.b.kit;
        if !kit.has(key) {
            let [w, h] = PLATE.map(|v| js::round(v * 1056.));
            kit.sign(&name, &Arc::new(canvas_map(w, h, |p, _, _| exit_plate(p, green))), 0.8);
            kit.edit(key, false, |m| m.alpha_test = 0.48);
        }
        self.b.own_sign(key);
        self.b.face(key, at, q + self.s * (0.018 + self.b.print_gap(at)), self.f + PLATE_AT, PLATE[0], PLATE[1], self.s * HALF, WHITE, 0.);
    }
    /// The sliding leaf on side `o` of a doorway.
    pub fn leaf(&self, to: &Batch, at: f64, q: f64, l: f64, o: f64) {
        let look = self.look;
        let right = (o > 0.) == self.forward;
        // Solid yellow warnings (#5629, #5569).
        let plate = look == Look::Old && matches!(&*self.st.stop.code, "I114" | "I115");
        let name = format!("{}{}", if plate { "plated " } else { "" }, if right { "leaf right" } else { "leaf left" });
        self.print(to, &name, |p| leaf(p, look, right, plate), [at, q, l]);
    }
}

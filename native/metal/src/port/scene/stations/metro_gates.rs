//! Fare gates with flaps of Seoul Metro's Lines 5 to 8, Incheon Line 1 and the
//! newer lines, each of which has its own.
//! Sizes are estimates, taking a metre for the height of the front.
use super::hall_stands::write;
use super::rail_halls::{Ends, gate_blue, sign};
use crate::canvas::css;
use crate::geom::Vector3;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Body {
    /// Plain steel with ends cut back at the foot and red flaps in green
    /// frames (23435, 25212, 27466, 23489).
    Cut,
    /// Two panes of colour between steel strips on the ends, black flaps and a
    /// bow in the same colour: orange with dark sides on Line 6 (27386, 24850),
    /// olive with pale ones on Line 7 (25907, 25218, 26517). On the national
    /// railway the head above the panes is of steel (`head`), and the flaps are
    /// red where the panes are navy (31435, 25605, 31596).
    Twin { color: u32, side: u32, flap: u32, head: bool },
    /// Slim and rounded, the top olive (41502, 25222) or steel (24994, 18674, 18887).
    Slim { olive: bool },
    /// A head that stands out over a narrow foot, with red flaps (25035, 19380).
    /// Round Songdo everything but the flaps is blue (18890, 20214).
    Head { blue: bool },
    /// Wide with cut corners, a pale blue band and rings on the U Line (31117, 44756).
    Banded,
    Trim(Trim),
}
/// Slim steel housings of the newest lines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trim {
    /// Black ends with red edges on the Shinbundang Line (41850).
    Red,
    /// Blue tops on the Sillim Line (32020, 41276, 23719).
    Blue,
    /// Lime ends under a black top on the Ui Line (23931, 32956).
    Lime,
    /// Black tops with a bronze bow on the Gimpo Goldline (32860, 43659).
    Bronze,
    /// Lit strips on the ends on GTX-A (43332, 20219, 43386).
    Violet,
    /// Black ends and tops with a yellow edge on Incheon Line 2 (18891, 27396, 19326).
    Amber,
    /// A rounded top of colour, on some the ends as well: green or blue tops on
    /// the Seohae Line (24945, 19330, 28887), blue ones with a bow on the
    /// national railway (25614, 31512, 31235) and blue all over (32054, 31402, 31780).
    Topped { top: u32, ends: bool, bow: bool },
}
/// Where Line 7 is plain see 25212; which other stations are is not known.
/// `turn` and `lid` are those of `Paint` and `Shades`.
pub fn body(code: &str, id: &str, turn: bool, lid: Option<u32>) -> Option<Body> {
    Some(match code {
        "K5" if ("554"..="558").contains(&id) => Body::Slim { olive: false },
        "K8" if id < "810" || id == "821" => Body::Slim { olive: false },
        "K7" if ("751"..="761").contains(&id) => Body::Slim { olive: true },
        "K5" | "K8" => Body::Cut,
        "K7" if id == "720" => Body::Cut,
        "K7" => Body::Twin { color: 0x5f7a34, side: 0xb4b8b8, flap: 0x1f2326, head: false },
        "K6" => Body::Twin { color: 0xd98a35, side: 0x74787a, flap: 0x1f2326, head: false },
        // 28719 at Gyulhyeon.
        "Ka" if turn || lid.is_some() || id == "I111" => Body::Head { blue: lid.is_some() && !turn },
        "Kb" => Body::Trim(Trim::Amber),
        "Ki" if let Some(top) = lid => Body::Trim(Trim::Topped { top, ends: false, bow: matches!(id, "S13" | "S15") }),
        "Kj" => Body::Banded,
        "Kg" => Body::Trim(Trim::Red),
        "Kn" => Body::Trim(Trim::Blue),
        "Kl" => Body::Trim(Trim::Lime),
        "Km" => Body::Trim(Trim::Bronze),
        "Ko" => Body::Trim(Trim::Violet),
        _ => return None,
    })
}
/// Housings of the national railway. `suin` for the Bundang Line, which has blue
/// ends at the wide gate only (18898, 25515, 18897), as Namyeong has (31235).
pub fn rail_body(ends: Ends, suin: bool, wide: bool) -> Body {
    let top = gate_blue(ends);
    match ends {
        Ends::Navy => Body::Twin { color: top, side: 0xb4b8b8, flap: 0xa83a3a, head: true },
        Ends::Blue if !suin => Body::Twin { color: top, side: 0xb4b8b8, flap: 0x1f2326, head: true },
        Ends::Rim | Ends::Sky => Body::Trim(Trim::Topped { top, ends: true, bow: true }),
        Ends::Bare => Body::Trim(Trim::Topped { top: 0xc3c7c7, ends: false, bow: false }),
        Ends::Blue | Ends::Steel | Ends::Wide => Body::Trim(Trim::Topped { top, ends: wide, bow: true }),
    }
}

const DARK: u32 = 0x15191b;
/// Place in the world of `u` along the way through, `o` across and `h` over the
/// floor, all from the foot of the housing.
type Frame<'a> = &'a dyn Fn(f64, f64, f64) -> Vector3;
struct Kit<'a> {
    b: &'a Batch,
    at: Frame<'a>,
}
impl Kit<'_> {
    fn at(&self, u: f64, o: f64, h: f64) -> Vector3 {
        (self.at)(u, o, h)
    }
    /// A pane that looks away from `heart`.
    fn pane(&self, key: Mat, heart: Vector3, mut p: [Vector3; 4], color: u32) {
        let mut normal = p[1] - p[0];
        normal.cross(p[3] - p[0]);
        if normal.dot(p[0] - heart) < 0. {
            p.reverse();
        }
        self.b.quad(key, p[0], p[1], p[2], p[3], color, 1.);
    }
    fn block(&self, key: Mat, [u, o, h]: [f64; 3], [w, tall, l]: [f64; 3], color: u32) {
        let heart = self.at(u, o, h);
        let c = |i: f64, j: f64, k: f64| self.at(u + i * l / 2., o + j * w / 2., h + k * tall / 2.);
        for s in [-1., 1.] {
            self.pane(key, heart, [c(s, -1., -1.), c(s, 1., -1.), c(s, 1., 1.), c(s, -1., 1.)], color);
            self.pane(key, heart, [c(-1., s, -1.), c(1., s, -1.), c(1., s, 1.), c(-1., s, 1.)], color);
            self.pane(key, heart, [c(-1., -1., s), c(1., -1., s), c(1., 1., s), c(-1., 1., s)], color);
        }
    }
    /// The ends and the top of a housing between two places across, `lift`
    /// proud of it. `line` holds half the length at each height, upwards.
    fn ends(&self, line: &[(f64, f64)], lift: f64, [from, to]: [f64; 2], color: u32, key: Mat) {
        let heart = self.at(0., (from + to) / 2., 0.55);
        for p in line.windows(2) {
            for s in [-1., 1.] {
                let q = |(u, h): (f64, f64), o: f64| self.at(s * (u + lift), o, h);
                self.pane(key, heart, [q(p[0], from), q(p[0], to), q(p[1], to), q(p[1], from)], color);
            }
        }
        let (u, h) = line[line.len() - 1];
        let q = |s: f64, o: f64| self.at(s * (u + lift), o, h + lift);
        self.pane(key, heart, [q(-1., from), q(1., from), q(1., to), q(-1., to)], color);
    }
    fn shell(&self, line: &[(f64, f64)], half: f64, side: u32, end: u32) {
        self.ends(line, 0., [-half, half], end, Mat::STEEL);
        let heart = self.at(0., 0., 0.55);
        for p in line.windows(2) {
            for o in [-half, half] {
                let q = |s: f64, (u, h): (f64, f64)| self.at(s * u, o, h);
                self.pane(Mat::STEEL, heart, [q(-1., p[0]), q(1., p[0]), q(1., p[1]), q(-1., p[1])], side);
            }
        }
    }
    /// A flat bar from `p` to `q`, both along the line and upwards.
    fn bar(&self, key: Mat, [p, q]: [(f64, f64); 2], o: f64, wide: f64, thick: f64, color: u32) {
        let (du, dh) = (q.0 - p.0, q.1 - p.1);
        let l = js::max(1e-6, (du * du + dh * dh).sqrt());
        let (nu, nh) = (-dh / l * thick / 2., du / l * thick / 2.);
        let heart = self.at((p.0 + q.0) / 2., o, (p.1 + q.1) / 2.);
        let c = |(u, h): (f64, f64), e: f64, side: f64| self.at(u + e * nu, o + side * wide / 2., h + e * nh);
        for e in [-1., 1.] {
            self.pane(key, heart, [c(p, e, -1.), c(q, e, -1.), c(q, e, 1.), c(p, e, 1.)], color);
            self.pane(key, heart, [c(p, -1., e), c(q, -1., e), c(q, 1., e), c(p, 1., e)], color);
        }
        for t in [p, q] {
            self.pane(key, heart, [c(t, -1., -1.), c(t, 1., -1.), c(t, 1., 1.), c(t, -1., 1.)], color);
        }
    }
    fn bow(&self, line: &[(f64, f64)], o: f64, wide: f64, thick: f64, color: u32) {
        for p in line.windows(2) {
            self.bar(Mat::PAINT, [p[0], p[1]], o, wide, thick, color);
        }
    }
    /// Lit arrow down to the way through, or the red disc.
    fn lamp(&self, s: f64, face: f64, o: f64, h: f64, r: f64, open: bool, green: u32) {
        let u = s * face;
        if open {
            let left = s;
            self.block(Mat::LIGHT, [u, o + left * r * 0.62, h - r * 0.12], [r * 0.36, r * 1.5, 0.006], green);
            self.block(Mat::LIGHT, [u, o + left * r * 0.1, h - r * 0.68], [r * 1.4, r * 0.36, 0.006], green);
            self.b.rod(Mat::LIGHT, self.at(u, o + left * r * 0.5, h - r * 0.55), self.at(u, o - left * r * 0.75, h + r * 0.72), r * 0.19, green, 0.);
        } else {
            self.b.rod(Mat::RED, self.at(u - 0.003, o, h), self.at(u + 0.003, o, h), r, 0xffffff, 0.);
            self.block(Mat::LIGHT, [u + s * 0.005, o, h], [r * 1.2, r * 0.3, 0.004], 0xffe9e4);
        }
    }
}

/// One housing. `wide` marks both beside the wide lane, `open` tells which end
/// shows the arrow.
pub fn metro_gate(b: &Batch, d: f64, x: f64, y: f64, body: Body, wide: bool, open: impl Fn(f64) -> bool) {
    metro_gate_at(b, &|u, o, h| b.coord(d + u, x + o, y + h), body, wide, open);
}
/// The same in any frame, such as that of a hall that lies across the tracks.
pub fn metro_gate_at(b: &Batch, at: Frame, body: Body, wide: bool, open: impl Fn(f64) -> bool) {
    // Prints and arrows need `o` on the right of someone who walks towards `u`.
    let foot = at(0., 0., 0.);
    let mut right = at(1., 0., 0.) - foot;
    right.cross(at(0., 0., 1.) - foot);
    let hand = if right.dot(at(0., 1., 0.) - foot) < 0. { -1. } else { 1. };
    let turned = |u: f64, o: f64, h: f64| at(u, o * hand, h);
    let k = Kit { b, at: &turned };
    match body {
        Body::Cut => cut(&k, open),
        Body::Twin { color, side, flap, head } => twin(&k, [color, side, flap], head, open),
        Body::Slim { olive } => slim(&k, olive, open),
        Body::Head { blue } => head(&k, blue, open),
        Body::Banded => banded(&k, open),
        Body::Trim(trim) => trimmed(&k, trim, wide, open),
    }
}

/// Whether signals for the lanes hang below the boards, and whether they are
/// one dark strip. Cases of their own on Lines 5 and 7 (26361, 23489, 25218, 26517), gone
/// by now at other stations (23435, 25212). The strip was seen at three stations
/// of Incheon Line 1 (25035, 19380, 18890) and is taken to be in all with these gates.
pub fn lane_lights(code: &str, id: &str, turn: bool, lid: Option<u32>) -> Option<bool> {
    match code {
        "K5" if matches!(id, "526" | "546") => Some(false),
        "K7" if matches!(id, "729" | "734") => Some(false),
        "Ka" => matches!(body(code, id, turn, lid), Some(Body::Head { .. })).then_some(true),
        _ => None,
    }
}
/// Hangs them at `d`, seen from the side `s`, with their middle at the height
/// `y` under a board whose lower edge is at `under`. `lanes` holds the middle of each lane and
/// whether it may be entered from this side.
pub fn hang_lights(b: &Batch, d: f64, s: f64, [y, under]: [f64; 2], lanes: &[(f64, bool)], strip: bool) {
    // `coord` turns `x` where the line runs on the other hand. `o` is on the right either way.
    let place = |x: f64| x * b.layout_sign(d);
    let at = |u: f64, o: f64, h: f64| b.coord(d + u, place(o), y + h);
    let k = Kit { b, at: &at };
    let [Some(first), Some(last)] = [lanes.first(), lanes.last()].map(|l| l.map(|l| l.0)) else {
        return;
    };
    if strip {
        k.block(Mat::RUBBER, [0., place((first + last) / 2.), 0.], [js::abs(last - first) + 1., 0.2, 0.1], 0x23272a);
    }
    for &(x, open) in lanes {
        let o = place(x);
        for e in [-0.24, 0.24] {
            k.block(Mat::STEEL, [0., o + e, (0.09 + under - y) / 2.], [0.02, js::max(0.01, under - y - 0.09), 0.02], 0x7f888b);
        }
        if !strip {
            k.block(Mat::PAINT, [0., o, 0.], [0.66, 0.24, 0.12], 0x9a9f9f);
            k.block(Mat::RUBBER, [s * 0.058, o, 0.], [0.46, 0.17, 0.012], DARK);
            k.lamp(s, 0.067, o, 0., 0.062, open, 0xc6e01e);
        } else if open {
            // Straight on, with two short strokes below the head.
            const GREEN: u32 = 0x35d060;
            let at = |e: f64, h: f64| k.at(s * 0.054, o + e, h);
            for e in [-1., 1.] {
                b.rod(Mat::LIGHT, at(0., 0.07), at(e * 0.05, 0.02), 0.009, GREEN, 0.);
                b.rod(Mat::LIGHT, at(e * 0.022, -0.03), at(e * 0.05, -0.065), 0.008, GREEN, 0.);
            }
            k.block(Mat::LIGHT, [s * 0.054, o, 0.01], [0.016, 0.09, 0.006], GREEN);
        } else {
            k.lamp(s, 0.054, o, 0., 0.06, false, 0);
        }
    }
}

fn cut(k: &Kit, open: impl Fn(f64) -> bool) {
    const HALF: f64 = 0.135;
    k.block(Mat::RUBBER, [0., 0., 0.015], [0.24, 0.03, 1.1], 0x33373a);
    k.shell(&[(0.57, 0.02), (0.75, 0.31), (0.735, 0.95), (0.46, 1.03)], HALF, 0xa6aaaa, 0xb8bcbc);
    let note = sign(k.b, "Metro gate note", 160., 208., &|p| {
        p.set_fill_style(css("#f1f2ef"));
        p.fill_rect(0., 0., 160., 208.);
        p.set_stroke_style(css("#c93a30"));
        p.set_line_width(9.);
        p.begin_path();
        p.arc(80., 66., 40., 0., PI * 2.);
        p.move_to(52., 38.);
        p.line_to(108., 94.);
        p.stroke();
        write(p, "뛰지", 80., 136., 38., 130., "#2a2d30");
        write(p, "마세요", 80., 176., 38., 130., "#2a2d30");
    });
    for s in [-1., 1.] {
        for o in [-1., 1.] {
            // Frame, its dark bottom and the flap with rounded corners.
            k.block(Mat::PAINT, [s * 0.4, o * HALF, 0.71], [0.01, 0.29, 0.38], 0x2f8f45);
            k.block(Mat::RUBBER, [s * 0.4, o * HALF, 0.705], [0.014, 0.22, 0.31], 0x1c2320);
            k.block(Mat::PAINT, [s * 0.4, o * (HALF + 0.004), 0.71], [0.022, 0.2, 0.22], 0xb53239);
            k.block(Mat::PAINT, [s * 0.4, o * (HALF + 0.004), 0.71], [0.021, 0.15, 0.28], 0xb53239);
            for i in 0..4 {
                k.block(Mat::RUBBER, [s * (0.06 + 0.12 * f64::from(i)), o * HALF, 0.945], [0.006, 0.014, 0.024], 0x2a2e30);
            }
        }
        k.block(Mat::RUBBER, [s * 0.742, 0., 0.615], [0.105, 0.32, 0.012], DARK);
        k.lamp(s, 0.751, 0., 0.54, 0.04, open(s), 0x35c04a);
        k.block(Mat::PAINT, [s * 0.746, -s * 0.092, 0.37], [0.05, 0.05, 0.008], 0x27367c);
        k.block(Mat::PAINT, [s * 0.735, 0., 0.885], [0.042, 0.032, 0.012], 0x2b50a8);
        k.bar(Mat::RUBBER, [(s * 0.68, 0.982), (s * 0.5, 1.034)], 0., 0.17, 0.028, 0x27395e);
        k.bar(Mat::PAINT, [(s * 0.46, 1.02), (s * 0.33, 1.28)], 0., 0.045, 0.035, 0x9ba1a1);
        k.block(Mat::PAINT, [s * 0.462, 0., 1.13], [0.1, 0.13, 0.006], 0xe9ebe8);
        // The left hand of the reader lies at `s`.
        let q = |e: f64, v: f64| (k.at(s * 0.468, -s * e * 0.048, 1.13 + (v - 0.5) * 0.125), [(e + 1.) / 2., v]);
        k.b.quad_uv(note, [q(-1., 0.), q(1., 0.), q(1., 1.), q(-1., 1.)], WHITE);
    }
    k.bar(Mat::PAINT, [(-0.345, 1.285), (0.345, 1.285)], 0., 0.05, 0.035, 0x2f6b3f);
}

fn twin(k: &Kit, [color, side, flap]: [u32; 3], head: bool, open: impl Fn(f64) -> bool) {
    const HALF: f64 = 0.16;
    const LINE: [(f64, f64); 7] = [(0.69, 0.05), (0.69, 0.38), (0.735, 0.45), (0.735, 0.48), (0.7, 0.5), (0.7, 0.94), (0.65, 1.)];
    k.block(Mat::RUBBER, [0., 0., 0.025], [0.3, 0.05, 1.4], 0x26292b);
    k.shell(&LINE, HALF, side, 0xb9bdbd);
    for [from, to] in [[-0.145, -0.022], [0.022, 0.145]] {
        if head {
            k.ends(&[LINE[0], LINE[1], LINE[2], LINE[3], LINE[4], (0.7, 0.8)], 0.004, [from, to], color, Mat::PAINT);
        } else {
            k.ends(&LINE, 0.004, [from, to], color, Mat::PAINT);
        }
    }
    for s in [-1., 1.] {
        let left = s;
        // Joints under the head and in the sides.
        k.block(Mat::RUBBER, [s * 0.7, 0., 0.88], [0.322, 0.008, 0.012], 0x3a3d3e);
        for o in [-1., 1.] {
            k.block(Mat::RUBBER, [0., o * HALF, 0.47], [0.004, 0.006, 1.36], 0x3a3d3e);
            k.block(Mat::RUBBER, [s * 0.24, o * HALF, 0.52], [0.004, 0.9, 0.006], 0x3a3d3e);
            // The flap behind a steel rim.
            k.block(Mat::STEEL, [s * 0.5, o * HALF, 0.685], [0.012, 0.32, 0.34], 0xc3c7c7);
            k.block(Mat::PAINT, [s * 0.505, o * (HALF + 0.006), 0.685], [0.034, 0.27, 0.29], flap);
            k.block(Mat::PAINT, [s * 0.705, o * 0.084, 0.925], [0.036, 0.026, 0.01], 0x2b3f86);
        }
        k.block(Mat::RUBBER, [s * 0.702, left * 0.084, 0.69], [0.088, 0.24, 0.018], DARK);
        k.lamp(s, 0.713, left * 0.084, 0.7, 0.036, open(s), 0xc6e01e);
        k.b.rod(Mat::STEEL, k.at(s * 0.7, -left * 0.084, 0.56), k.at(s * 0.712, -left * 0.084, 0.56), 0.012, 0xc9cccc, 0.);
        k.block(Mat::STEEL, [s * 0.692, -left * 0.084, 0.3], [0.066, 0.042, 0.014], 0xb1b5b5);
        k.block(Mat::RUBBER, [s * 0.696, -left * 0.084, 0.3], [0.042, 0.012, 0.014], 0x35393a);
        // Readers beside the foot of the bow.
        k.bar(Mat::RUBBER, [(s * 0.63, 1.008), (s * 0.45, 1.026)], left * 0.09, 0.115, 0.03, 0x2b3348);
        k.bar(Mat::PAINT, [(s * 0.6, 1.0265), (s * 0.49, 1.0375)], left * 0.09, 0.07, 0.01, 0xbfc8d2);
    }
    for s in [-1., 1.] {
        k.bar(Mat::PAINT, [(s * 0.69, 0.95), (s * 0.53, 1.345)], 0., 0.045, 0.05, color);
    }
    k.bar(Mat::PAINT, [(-0.545, 1.355), (0.545, 1.355)], 0., 0.045, 0.045, color);
    k.block(Mat::PAINT, [0., 0., 1.329], [0.03, 0.01, 0.98], 0x2b2e2c);
}

fn slim(k: &Kit, olive: bool, open: impl Fn(f64) -> bool) {
    const HALF: f64 = 0.078;
    k.block(Mat::RUBBER, [0., 0., 0.025], [0.13, 0.05, 1.4], 0x2a2e30);
    k.shell(&[(0.73, 0.04), (0.745, 0.5), (0.745, 0.93), (0.6, 1.), (0.3, 1.035)], HALF, 0xa9adad, 0xc3c7c7);
    // The rounded top laps over.
    let cap = if olive { 0x6d8a35 } else { 0xcfd2d2 };
    k.bow(&[(-0.765, 0.93), (-0.6, 1.005), (-0.3, 1.045), (0.3, 1.045), (0.6, 1.005), (0.765, 0.93)], 0., 0.185, 0.035, cap);
    for s in [-1., 1.] {
        for o in [-1., 1.] {
            k.block(Mat::RUBBER, [s * 0.42, o * HALF, 0.7], [0.012, 0.2, 0.26], 0x1d2124);
            k.block(Mat::RUBBER, [s * 0.42, o * HALF, 0.7], [0.011, 0.24, 0.21], 0x1d2124);
        }
        if olive {
            k.block(Mat::PAINT, [s * 0.744, 0., 0.49], [0.094, 0.86, 0.012], 0x5f7a34);
        }
        k.block(Mat::RUBBER, [s * 0.748, 0., 0.72], [0.1, 0.16, 0.014], DARK);
        k.lamp(s, 0.758, 0., 0.72, 0.034, open(s), 0x35e070);
        k.block(Mat::PAINT, [s * 0.748, 0., 0.585], [0.04, 0.04, 0.014], 0x2b3f6a);
        k.bar(Mat::RUBBER, [(s * 0.72, 0.973), (s * 0.55, 1.038)], 0., 0.13, 0.022, 0x26304a);
        k.block(Mat::LIGHT, [s * 0.728, 0., 0.965], [0.11, 0.012, 0.012], 0x3f86ff);
    }
}

fn head(k: &Kit, blue: bool, open: impl Fn(f64) -> bool) {
    const HALF: f64 = 0.135;
    const LONG: f64 = 0.7;
    let (front, bow) = if blue { (0x2f5fae, 0x2f5fae) } else { (0xc0c4c4, 0x24282a) };
    k.block(Mat::RUBBER, [0., 0., 0.02], [0.2, 0.04, 1.02], 0x33373a);
    // The foot, the body between the heads, and the lid.
    k.shell(&[(0.54, 0.02), (0.54, 0.5)], 0.11, 0xadb1b0, 0xb9bdbc);
    k.block(Mat::STEEL, [0., 0., 0.66], [HALF * 2. - 0.01, 0.36, 0.84], 0xb1b5b4);
    k.shell(&[(LONG, 0.78), (LONG - 0.005, 0.93), (LONG - 0.07, 0.975)], HALF, 0xb7bbba, 0xc3c7c6);
    let key = if blue { Mat::PAINT } else { Mat::STEEL };
    k.ends(&[(LONG, 0.78), (LONG - 0.005, 0.93)], 0.003, [-HALF, HALF], front, key);
    for s in [-1., 1.] {
        k.block(Mat::RUBBER, [s * 0.555, 0., 0.64], [HALF * 2. + 0.012, 0.28, 0.3], 0x1b1f21);
        for o in [-1., 1.] {
            k.block(Mat::PAINT, [s * 0.555, o * (HALF + 0.006), 0.645], [0.012, 0.225, 0.235], 0xb02a33);
        }
        k.lamp(s, 0.709, 0., 0.645, 0.044, open(s), 0x35c04a);
        if blue {
            k.block(Mat::PAINT, [s * 0.535, 0., 0.27], [0.2, 0.44, 0.02], front);
            k.block(Mat::PAINT, [s * 0.535, 0., 0.29], [0.09, 0.3, 0.026], 0xe9ebe8);
        }
        k.bar(Mat::RUBBER, [(s * 0.63, 0.984), (s * 0.43, 0.992)], s * 0.045, 0.14, 0.025, 0x272d3a);
        k.bar(Mat::PAINT, [(s * 0.59, 0.9985), (s * 0.48, 1.003)], s * 0.045, 0.09, 0.006, 0x9db2cc);
        k.bar(Mat::PAINT, [(s * 0.5, 0.97), (s * 0.4, 1.28)], -0.08, 0.04, 0.045, bow);
    }
    k.bar(Mat::PAINT, [(-0.415, 1.29), (0.415, 1.29)], -0.08, 0.04, 0.04, bow);
}

fn banded(k: &Kit, open: impl Fn(f64) -> bool) {
    const HALF: f64 = 0.15;
    const SKY: u32 = 0x5b9ad6;
    k.block(Mat::RUBBER, [0., 0., 0.015], [0.27, 0.03, 1.18], 0x33373a);
    k.shell(&[(0.6, 0.02), (0.72, 0.3), (0.72, 0.84), (0.62, 0.97), (0.36, 1.05)], HALF, 0xa29f9a, 0xb9b9b6);
    for o in [-1., 1.] {
        k.block(Mat::PAINT, [0., o * HALF, 0.8], [0.008, 0.07, 1.444], SKY);
    }
    for s in [-1., 1.] {
        k.block(Mat::PAINT, [s * 0.72, 0., 0.8], [HALF * 2. + 0.008, 0.07, 0.008], SKY);
        for o in [-1., 1.] {
            // A ring round the flap, rounded by a second piece.
            k.block(Mat::PAINT, [s * 0.42, o * HALF, 0.59], [0.01, 0.29, 0.3], SKY);
            k.block(Mat::PAINT, [s * 0.42, o * HALF, 0.59], [0.009, 0.35, 0.22], SKY);
            k.block(Mat::RUBBER, [s * 0.42, o * HALF, 0.59], [0.018, 0.17, 0.15], 0x1d2124);
            k.block(Mat::RUBBER, [s * 0.42, o * HALF, 0.59], [0.017, 0.21, 0.1], 0x1d2124);
        }
        k.block(Mat::PAINT, [s * 0.72, 0., 0.5], [0.15, 0.26, 0.006], 0xd9dad6);
        k.block(Mat::RUBBER, [s * 0.722, 0., 0.5], [0.1, 0.13, 0.01], DARK);
        k.lamp(s, 0.73, 0., 0.5, 0.036, open(s), 0xc6e01e);
        // Reader and a printed sheet on the slope.
        k.bar(Mat::PAINT, [(s * 0.6, 0.982), (s * 0.4, 1.043)], s * 0.05, 0.13, 0.012, 0xe9ebe8);
        k.bar(Mat::PAINT, [(s * 0.57, 0.9935), (s * 0.5, 1.0145)], s * 0.05, 0.1, 0.012, 0x3f7fc8);
    }
}

/// The dark panel in a side, with stepped corners.
fn panel(k: &Kit, u: f64, o: f64, h: f64, [tall, long]: [f64; 2]) {
    k.block(Mat::RUBBER, [u, o, h], [0.012, tall - 0.05, long], 0x1d2124);
    k.block(Mat::RUBBER, [u, o, h], [0.011, tall, long - 0.06], 0x1d2124);
}

fn trimmed(k: &Kit, trim: Trim, wide: bool, open: impl Fn(f64) -> bool) {
    const HALF: f64 = 0.082;
    const BLACK: u32 = 0x1d1f22;
    let line: &[(f64, f64)] = match trim {
        Trim::Red => &[(0.78, 0.03), (0.78, 0.92), (0.7, 1.01), (0.4, 1.05)],
        Trim::Blue => &[(0.74, 0.04), (0.74, 0.95), (0.7, 1.)],
        // The ends lean out.
        Trim::Lime => &[(0.74, 0.03), (0.8, 0.92), (0.66, 1.), (0.3, 1.03)],
        Trim::Bronze => &[(0.74, 0.04), (0.74, 0.92), (0.62, 0.99), (0.3, 1.02)],
        Trim::Violet => &[(0.74, 0.04), (0.74, 0.9), (0.6, 1.), (0.3, 1.03)],
        Trim::Amber => &[(0.74, 0.03), (0.74, 0.87), (0.6, 1.)],
        Trim::Topped { .. } => &[(0.74, 0.04), (0.74, 0.92), (0.6, 0.98), (0.3, 1.)],
    };
    k.block(Mat::RUBBER, [0., 0., 0.02], [0.14, 0.04, 1.42], 0x2a2e30);
    k.shell(line, HALF, 0xa9adad, 0xc3c7c7);
    // What covers the ends from side to side.
    let coat = match trim {
        Trim::Red => Some(BLACK),
        Trim::Lime => Some(0x9cbf1f),
        Trim::Amber => Some(BLACK),
        Trim::Topped { top, ends: true, .. } => Some(top),
        Trim::Bronze if wide => Some(0x86692f),
        Trim::Violet if wide => Some(0xa04a7e),
        _ => None,
    };
    if let Some(color) = coat {
        k.ends(&line[..2], 0.004, [-HALF - 0.002, HALF + 0.002], color, Mat::PAINT);
    }
    // Tops.
    let cap = |wide: f64, tall: f64, color: u32| {
        let turned = line[1..].iter().map(|&(u, h)| (u + 0.012, h + tall / 2.));
        let points: Vec<_> = turned.clone().map(|(u, h)| (-u, h)).chain(turned.rev()).collect();
        k.bow(&points, 0., wide, tall, color);
    };
    match trim {
        Trim::Red => cap(0.17, 0.02, BLACK),
        Trim::Blue => {
            k.bow(&[(-0.52, 1.01), (-0.43, 1.05), (0.43, 1.05), (0.52, 1.01)], 0., 0.135, 0.05, 0x3f68b4);
            k.block(Mat::RUBBER, [0., 0., 1.077], [0.05, 0.004, 0.8], 0x26304a);
        }
        Trim::Lime => cap(0.2, 0.05, BLACK),
        Trim::Bronze => {
            cap(0.185, 0.035, BLACK);
            const BOW: u32 = 0x86692f;
            for s in [-1., 1.] {
                k.bar(Mat::PAINT, [(s * 0.24, 1.03), (s * 0.24, 1.25)], 0., 0.05, 0.03, BOW);
            }
            k.bar(Mat::PAINT, [(-0.255, 1.262), (0.255, 1.262)], 0., 0.05, 0.03, BOW);
        }
        Trim::Violet => {}
        Trim::Amber => {
            cap(0.17, 0.02, 0xd9a51e);
            cap(0.13, 0.03, BLACK);
        }
        Trim::Topped { top, bow, .. } => {
            cap(0.185, 0.035, top);
            if bow {
                k.bow(&[(-0.3, 1.01), (-0.24, 1.28), (0.38, 1.28), (0.46, 1.01)], 0., 0.05, 0.036, top);
            }
        }
    }
    for s in [-1., 1.] {
        for o in [-1., 1.] {
            let size = if trim == Trim::Red { [0.2, 0.19] } else { [0.26, 0.27] };
            panel(k, s * 0.4, o * HALF, if trim == Trim::Red { 0.6 } else { 0.68 }, size);
            if trim == Trim::Lime {
                k.block(Mat::PAINT, [s * 0.4, o * HALF, 0.68], [0.016, 0.12, 0.05], 0x9cbf1f);
            }
            if trim == Trim::Red {
                k.block(Mat::PAINT, [s * 0.4, o * HALF, 0.6], [0.016, 0.07, 0.07], 0xe4e6e4);
                k.block(Mat::RUBBER, [s * 0.762, o * HALF, 0.475], [0.006, 0.89, 0.042], BLACK);
                k.block(Mat::PAINT, [s * 0.785, o * 0.056, 0.38], [0.012, 0.62, 0.006], 0xc22a33);
            }
        }
        // Height of the lit window and the end's place there.
        let (h, face, r) = match trim {
            Trim::Red => (0.8, 0.786, 0.034),
            Trim::Blue => (0.62, 0.742, 0.046),
            Trim::Lime => (0.78, 0.796, 0.038),
            Trim::Bronze => (0.68, 0.744, 0.04),
            Trim::Violet => (0.79, 0.744, 0.036),
            Trim::Amber => (0.76, 0.746, 0.034),
            Trim::Topped { .. } => (0.68, 0.746, 0.04),
        };
        let tall = if trim == Trim::Bronze { 0.34 } else { r * 3.2 };
        k.block(Mat::RUBBER, [s * face, 0., h + (tall - r * 3.2) / 2.], [r * 2.8, tall, 0.014], DARK);
        k.lamp(s, face + 0.01, 0., h, r, open(s), if trim == Trim::Lime { 0x7fe03a } else { 0x4fe05a });
        match trim {
            Trim::Red => k.block(Mat::RED, [s * 0.786, 0., 0.89], [0.034, 0.034, 0.008], 0xffffff),
            Trim::Violet | Trim::Topped { ends: true, .. } if wide => {
                // White pictures on the wide gate.
                let color = coat.unwrap_or(0xa04a7e);
                for i in 0..4 {
                    k.block(Mat::PAINT, [s * 0.746, 0., 0.1 + 0.125 * f64::from(i)], [0.07, 0.075, 0.006], 0xe9dfe6);
                    k.block(Mat::PAINT, [s * 0.747, 0., 0.1 + 0.125 * f64::from(i)], [0.055, 0.06, 0.008], color);
                }
            }
            Trim::Violet => k.block(Mat::LIGHT, [s * 0.742, 0., 0.41], [0.086, 0.56, 0.01], 0xcfe6ee),
            Trim::Bronze => k.block(Mat::LIGHT, [s * 0.75, 0., 0.83], [0.08, 0.014, 0.01], 0xe6eef0),
            _ => {}
        }
        // Card reader, and the sheet stuck beside it.
        let (from, to) = (line[1], line[2]);
        let lift = if matches!(trim, Trim::Lime | Trim::Bronze | Trim::Topped { .. }) { 0.052 } else { 0.022 };
        let on = |t: f64| (s * (from.0 + (to.0 - from.0) * t), from.1 + (to.1 - from.1) * t + lift);
        match trim {
            Trim::Blue => k.bar(Mat::PAINT, [(s * 0.7, 1.008), (s * 0.55, 1.012)], 0., 0.13, 0.016, 0x3f68b4),
            Trim::Red | Trim::Lime => {
                k.bar(Mat::PAINT, [on(0.1), on(0.42)], 0., 0.1, 0.014, 0xe2cf2a);
                k.bar(Mat::RUBBER, [on(0.5), on(0.95)], 0., 0.11, 0.014, 0x2f4a78);
            }
            _ => k.bar(Mat::RUBBER, [on(0.15), on(0.9)], 0., 0.12, 0.016, 0x2f3c58),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_line_has_its_own_housing() {
        assert_eq!(body("K5", "532", false, None), Some(Body::Cut));
        assert_eq!(body("K5", "555", false, None), Some(Body::Slim { olive: false }));
        assert_eq!(body("K7", "758", false, None), Some(Body::Slim { olive: true }));
        assert!(matches!(body("K7", "736", false, None), Some(Body::Twin { .. })));
        assert_eq!(body("Ka", "I119", true, None), Some(Body::Head { blue: false }));
        assert_eq!(rail_body(Ends::Blue, true, false), rail_body(Ends::Steel, false, false));
        assert!(matches!(rail_body(Ends::Navy, false, false), Body::Twin { head: true, .. }));
        assert!(matches!(rail_body(Ends::Bare, false, true), Body::Trim(Trim::Topped { ends: false, bow: false, .. })));
        assert_eq!(body("K9", "915", false, None), None);
    }
}

//! The fare gates at both ends of the island of Gurae (G101), the glass doors
//! behind them and what shows through those.
//!
//! Three narrow lanes between slim steel housings with a bronze rail, a wide one
//! with paddles between two bronze fronts, a swing gate and green glass:
//! photographs 32857, 43557, 43559, 43560 and 43570. Sizes are read against the
//! height of the housings and the doors. The room behind the doors is a picture.
use super::nine_desk::sign;
use crate::canvas::{Pen, css};
use crate::geom::{Color, Shade};
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::{Batch, WHITE};

const STEEL: u32 = 0xb4b8ba;
const TUBE: u32 = 0xc3c8c9;
const BRONZE: u32 = 0x7f6330;
/// Drawn, but nobody runs into it or steps on it.
const AIRY: Mat = mat("gate-arm");
/// Middles of the housings from the middle of the island: the narrow lanes, and
/// the wide one towards the `right` side.
const POSTS: [f64; 4] = [-1.17, -0.39, 0.39, 1.17];
const WIDE: [f64; 2] = [1.33, 2.46];
/// Half the width and the length of a housing.
const HALF_POST: f64 = 0.085;
const LONG: f64 = 0.62;
/// Middle of the wide lane, for those who walk out.
pub const LANE: f64 = (WIDE[0] + WIDE[1]) / 2.;

pub struct Gates<'a> {
    pub b: &'a Batch,
    /// The line of the gates, and which way the street lies.
    pub gate: f64,
    pub out: f64,
    pub centre: f64,
    /// 1 or -1: the side of the wide lane.
    pub right: f64,
    pub floor: f64,
    /// Half the width of the island.
    pub half: f64,
}
/// The housing at `x` of a row of `n` in the hall of another station, whose
/// last lane is the wide one: 32860 and 43659.
pub fn housing(b: &Batch, gate: f64, x: f64, floor: f64, i: usize, n: usize) {
    let at = Gates { b, gate, out: 1., centre: x, right: 1., floor, half: 0. };
    if i + 1 < n {
        at.post(0., at.signals(i, n - 1, at.lamps()));
    }
    if i + 2 == n {
        at.front(WIDE[0] - POSTS[3], 1.);
    } else if i + 1 == n {
        at.front(0., -1.);
    }
}
impl Gates<'_> {
    /// A box about `t` metres towards the street and `v` to the right.
    fn put<'b>(&self, key: Mat, [t, v, y]: [f64; 3], [w, h, l]: [f64; 3], color: impl Into<Shade<'b>>) {
        self.b.box_(key, self.gate + self.out * t, self.centre + self.right * v, self.floor + y, w, h, l, color);
    }
    /// A picture that looks to the street (`s` = 1) or to the trains.
    fn show(&self, key: Mat, s: f64, [t, v, y]: [f64; 3], [w, h]: [f64; 2]) {
        let yaw = if s * self.out > 0. { PI } else { 0. };
        self.b.face(key, self.gate + self.out * t, self.centre + self.right * v, self.floor + y, w, h, yaw, WHITE, 0.);
    }
    fn bar(&self, key: Mat, a: [f64; 3], z: [f64; 3], r: f64, color: u32) {
        let at = |[t, v, y]: [f64; 3]| self.b.coord(self.gate + self.out * t, self.centre + self.right * v, self.floor + y);
        self.b.rod(key, at(a), at(z), r, color, 0.);
    }

    /// -1 where who comes from the street has the wide lane at the left, else 1.
    fn left(&self) -> f64 {
        -self.out * self.right
    }
    /// What the housing `i` of `n` shows to the trains and to the street: red
    /// on the leftmost one as seen from there, for those who come the other way.
    fn signals(&self, i: usize, n: usize, [go, no]: [Mat; 2]) -> [Mat; 2] {
        let ends = if self.left() < 0. { [0, n - 1] } else { [n - 1, 0] };
        ends.map(|red| if i == red { no } else { go })
    }
    /// Pictures of the arrow and of the red sign.
    fn lamps(&self) -> [Mat; 2] {
        let go = sign(self.b, "Goldline gate arrow", 128., 160., 1.6, |p| {
            rect(p, "#101312", 0., 0., 128., 160.);
            p.set_stroke_style(css("#b4e03a"));
            p.set_line_width(17.);
            p.begin_path();
            for (i, (x, y)) in [(98., 42.), (34., 110.), (34., 58.), (34., 114.), (88., 114.)].into_iter().enumerate() {
                if i == 0 || i == 2 { p.move_to(x, y) } else { p.line_to(x, y) }
            }
            p.stroke();
        });
        let no = sign(self.b, "Goldline gate closed", 128., 160., 1.6, |p| {
            rect(p, "#101312", 0., 0., 128., 160.);
            p.set_fill_style(css("#e8301f"));
            p.begin_path();
            p.arc(64., 80., 46., 0., PI * 2.);
            p.fill();
            rect(p, "#1c1210", 30., 70., 68., 20.);
        });
        [go, no]
    }
    pub fn row(&self) {
        let [go, no] = self.lamps();
        for (i, v) in POSTS.into_iter().enumerate() {
            self.post(v, self.signals(i, POSTS.len(), [go, no]));
        }
        self.front(WIDE[0], 1.);
        self.front(WIDE[1], -1.);
        self.fences();
    }
    /// One housing; `lamps` towards the trains and towards the street.
    fn post(&self, v: f64, lamps: [Mat; 2]) {
        self.put(Mat::STEEL, [0., v, 0.47], [HALF_POST * 2., 0.94, LONG * 2.], STEEL);
        self.put(Mat::RUBBER, [0., v, 0.965], [0.19, 0.05, LONG * 2. + 0.2], 0x26292c);
        for (s, lamp) in [(-1., lamps[0]), (1., lamps[1])] {
            let t = s * LONG;
            self.b.pole(Mat::STEEL, self.gate + self.out * t, self.centre + self.right * v, self.floor + 0.47, HALF_POST, 0.94, 0xc0c4c5);
            let front = t + s * HALF_POST;
            self.put(Mat::PAINT, [front, v, 0.915], [0.12, 0.03, 0.012], 0x4c4a94);
            self.put(AIRY, [front, v, 0.79], [0.11, 0.028, 0.012], 0x1b1e20);
            self.put(AIRY, [front, v, 0.66], [0.12, 0.165, 0.012], 0x15181a);
            self.show(lamp, s, [front + s * 0.008, v, 0.66], [0.11, 0.14]);
            // Pockets the flaps slide into.
            for o in [-1., 1.] {
                self.put(AIRY, [s * 0.4, v + o * (HALF_POST + 0.002), 0.67], [0.006, 0.26, 0.13], 0x1d2023);
                self.put(AIRY, [s * 0.4, v + o * (HALF_POST + 0.003), 0.67], [0.006, 0.2, 0.17], 0x1d2023);
            }
            // The rail over the top.
            self.bar(Mat::PAINT, [s * 0.2, v, 0.98], [s * 0.2, v, 1.24], 0.019, BRONZE);
            self.put(Mat::PAINT, [s * 0.47, v, 1.02], [0.085, 0.07, 0.1], 0xd4d5d1);
            self.put(Mat::RUBBER, [s * 0.47, v, 1.057], [0.07, 0.008, 0.08], 0x24282b);
        }
        self.bar(Mat::PAINT, [-0.215, v, 1.24], [0.215, v, 1.24], 0.019, BRONZE);
        for o in [-1., 1.] {
            self.put(Mat::RUBBER, [0., v + o * (HALF_POST + 0.0005), 0.47], [0.002, 0.92, 0.005], 0x85898b);
        }
    }
    /// A bronze front of the lane for wheelchairs and bags, which lies to its
    /// `inward` side: on one end four signs, on the other the reader.
    fn front(&self, v: f64, inward: f64) {
        // From either side the signs are on the left and the reader on the right.
        let signs = inward * self.left();
        let who = sign(self.b, "Goldline wide gate", 96., 512., 0.5, |p| {
            rect(p, "#7f6330", 0., 0., 96., 512.);
            for i in 0..4 {
                let y = 34. + f64::from(i) * 118.;
                p.set_stroke_style(css("#f2efe6"));
                p.set_line_width(4.);
                p.stroke_rect(14., y, 68., 74.);
                rect(p, "#f2efe6", 42., y + 12., 12., 12.);
                match i {
                    // A wheelchair, a stick, a child held by the hand, a pram.
                    0 => {
                        rect(p, "#f2efe6", 40., y + 26., 8., 22.);
                        rect(p, "#f2efe6", 40., y + 42., 24., 7.);
                        rect(p, "#f2efe6", 32., y + 54., 28., 7.);
                    }
                    1 => {
                        rect(p, "#f2efe6", 42., y + 26., 12., 36.);
                        rect(p, "#f2efe6", 62., y + 34., 4., 28.);
                    }
                    2 => {
                        rect(p, "#f2efe6", 40., y + 26., 16., 36.);
                        rect(p, "#f2efe6", 62., y + 40., 10., 22.);
                    }
                    _ => {
                        rect(p, "#f2efe6", 34., y + 26., 12., 36.);
                        rect(p, "#f2efe6", 50., y + 40., 24., 14.);
                        rect(p, "#f2efe6", 54., y + 58., 16., 6.);
                    }
                }
            }
        });
        self.put(Mat::STEEL, [0., v, 0.43], [0.14, 0.86, LONG * 2. - 0.04], STEEL);
        self.put(Mat::STEEL, [0., v, 0.87], [0.15, 0.03, LONG * 2. - 0.04], 0xc6cacb);
        self.put(Mat::PAINT, [signs * LONG, v, 0.45], [0.15, 0.9, 0.06], BRONZE);
        self.show(who, signs, [signs * (LONG + 0.034), v, 0.5], [0.135, 0.72]);
        // The reader leans back over a steel foot.
        let s = -signs;
        self.put(Mat::STEEL, [s * LONG, v, 0.2], [0.15, 0.4, 0.05], STEEL);
        let lean = |key: Mat, out: f64, y: f64, w: f64, h: f64, l: f64, color: u32| {
            let t = s * (LONG - 0.03 + out - (y - 0.4) * 0.2);
            self.b.box_r(key, self.gate + self.out * t, self.centre + self.right * v, self.floor + y, w, h, l, color, 0., s * self.out * 0.2, 0.);
        };
        lean(Mat::PAINT, 0., 0.7, 0.15, 0.62, 0.06, BRONZE);
        lean(Mat::RUBBER, 0.033, 0.88, 0.11, 0.13, 0.01, 0x1b1e20);
        lean(Mat::PAINT, 0.039, 0.9, 0.085, 0.05, 0.01, 0xd8dad6);
        lean(AIRY, 0.033, 0.66, 0.11, 0.12, 0.01, 0x15181a);
        lean(Mat::LIGHT, 0.04, 0.66, 0.05, 0.05, 0.008, 0xb4e03a);
        // The paddles nearly meet. They open for everybody.
        for (from, long, h) in [(0.07, 0.3, 0.17), (0.37, 0.05, 0.12)] {
            self.put(AIRY, [0., v + inward * (from + long / 2.), 0.68], [long, h, 0.045], 0x1f2226);
        }
    }
    /// The swing gate with its card post, and glass to both walls.
    fn fences(&self) {
        let edge = self.half - 0.32;
        let post = |v: f64, h: f64| self.put(Mat::STEEL, [0., v, h / 2.], [0.07, h, 0.07], TUBE);
        let glass = |from: f64, to: f64| {
            let (v, w) = ((from + to) / 2., to - from);
            self.put(Mat::GLASS, [0., v, 0.56], [w - 0.1, 0.84, 0.014], 0x3f7f6c);
            self.put(Mat::STEEL, [0., v, 1.06], [w, 0.05, 0.05], TUBE);
            self.put(Mat::STEEL, [0., v, 0.12], [w, 0.035, 0.035], TUBE);
            post(from, 1.06);
            post(to, 1.06);
        };
        glass(WIDE[1] + 0.13, edge);
        glass(-edge, -2.62);
        // Post with the reader for the swing gate.
        self.put(Mat::STEEL, [0., -1.36, 0.52], [0.13, 1.04, 0.16], STEEL);
        self.put(Mat::RUBBER, [0., -1.36, 1.17], [0.11, 0.26, 0.09], 0x1d2023);
        for s in [-1., 1.] {
            self.put(Mat::LIGHT, [s * 0.047, -1.36, 1.25], [0.05, 0.018, 0.006], 0x4be07c);
        }
        post(-2.46, 1.02);
        for (y, r) in [(0.92, 0.021), (0.36, 0.021)] {
            self.bar(Mat::STEEL, [0., -1.47, y], [0., -2.42, y], r, TUBE);
        }
        for v in [-1.47, -2.42] {
            self.bar(Mat::STEEL, [0., v, 0.36], [0., v, 0.92], 0.021, TUBE);
        }
        self.put(Mat::STEEL, [0., -1.95, 0.52], [0.52, 0.22, 0.012], 0xaeb3b5);
        let notice = sign(self.b, "Goldline swing gate", 384., 176., 0.25, |p| {
            rect(p, "#eef0ee", 0., 0., 384., 176.);
            p.set_stroke_style(css("#c22f28"));
            p.set_line_width(14.);
            p.begin_path();
            p.arc(62., 74., 40., 0., PI * 2.);
            p.stroke();
            rect(p, "#2c3034", 44., 68., 38., 12.);
            write(p, "일반 승객 통행 금지", 240., 56., 32., 250., "#24282b", 700);
            write(p, "교통약자 전용 통로입니다", 240., 104., 24., 250., "#c22f28", 700);
            write(p, "Authorized passengers only", 192., 150., 20., 340., "#5a6066", 400);
        });
        for s in [-1., 1.] {
            self.show(notice, s, [s * 0.028, -1.95, 0.8], [0.56, 0.257]);
        }
    }

    /// The glass doors at `t` metres beyond the gates, under the wall that
    /// carries the board, `top` high.
    pub fn doors(&self, t: f64, top: f64, wall: Color) {
        const HEAD: f64 = 2.32;
        const CLEAR: f64 = 2.66;
        let edge = self.half - 0.4;
        for v in [-edge, -2.3, -1.02, 1.02, 2.3, edge] {
            self.put(Mat::STEEL, [t, v, CLEAR / 2.], [0.07, CLEAR, 0.09], STEEL);
        }
        self.put(Mat::STEEL, [t, 0., HEAD], [edge * 2., 0.15, 0.13], 0xbfc3c4);
        self.put(Mat::STEEL, [t, 0., CLEAR], [edge * 2., 0.08, 0.1], STEEL);
        self.put(Mat::RUBBER, [t - 0.07, 0., HEAD - 0.02], [0.2, 0.05, 0.02], 0x1d2023);
        self.put(Mat::GLASS, [t, 0., CLEAR / 2.], [edge * 2., CLEAR - 0.06, 0.02], 0xb4cbc8);
        self.put(Mat::STEEL, [t, 0., 1.1], [0.05, 2.2, 0.045], 0xc3c8c9);
        for (y, color) in [(1.1, 0x9c8a3a), (1.15, 0x3a62a0)] {
            self.put(Mat::PAINT, [t, 0., y], [edge * 2. - 0.1, 0.035, 0.026], color);
        }
        // White panels over the doors.
        self.put(Mat::PAINT, [t, 0., (CLEAR + 0.04 + top) / 2.], [edge * 2. + 0.1, top - CLEAR, 0.08], wall);
        for v in [-3.6, -2.4, -1.2, 0., 1.2, 2.4, 3.6] {
            if js::abs(v) < edge {
                self.put(Mat::BASE, [t - 0.041, v, (CLEAR + 0.04 + top) / 2.], [0.008, top - CLEAR, 0.004], 0x8f9394);
            }
        }
        let board = sign(self.b, "Gurae way out", 1408., 128., 0.8, way_out);
        self.put(Mat::RUBBER, [t - 0.06, 0., CLEAR + 0.27], [3.04, 0.3, 0.05], 0x2b2e33);
        self.show(board, -1., [t - 0.087, 0., CLEAR + 0.27], [2.97, 0.27]);
        let exit = sign(self.b, "Gurae exit lamp", 128., 128., 1.25, |p| {
            rect(p, "#e6f6ea", 0., 0., 128., 128.);
            rect(p, "#1d9a5a", 0., 0., 128., 34.);
            rect(p, "#1d9a5a", 72., 44., 40., 74.);
            rect(p, "#1d9a5a", 34., 50., 14., 14.);
            rect(p, "#1d9a5a", 28., 66., 24., 28.);
            rect(p, "#1d9a5a", 20., 92., 14., 22.);
            rect(p, "#1d9a5a", 46., 92., 14., 22.);
        });
        for v in [-2.3, 0., 2.3] {
            self.put(Mat::PAINT, [t - 0.2, v, 2.52], [0.25, 0.25, 0.05], 0xd8dcda);
            self.show(exit, -1., [t - 0.227, v, 2.52], [0.23, 0.23]);
            self.put(Mat::STEEL, [t - 0.12, v, 2.62], [0.03, 0.03, 0.16], 0xb7bbbc);
        }
        let room = sign(self.b, "Gurae hall behind", 1280., 416., 0.62, room);
        self.put(Mat::PAINT, [t + 0.27, 0., top / 2.], [edge * 2. + 0.3, top, 0.04], wall);
        self.show(room, -1., [t + 0.24, 0., 1.33], [edge * 2., CLEAR]);
    }
}

fn way_out(p: &Pen) {
    rect(p, "#2f3238", 0., 0., 1408., 128.);
    rect(p, "#f0c42c", 330., 0., 360., 128.);
    rect(p, "#f0c42c", 1080., 0., 328., 128.);
    let up = |x: f64, ink: &str| {
        p.set_stroke_style(css(ink));
        p.set_line_width(12.);
        p.begin_path();
        for (i, (u, v)) in [(0., 104.), (0., 26.), (-30., 56.), (0., 26.), (30., 56.)].into_iter().enumerate() {
            if i == 0 || i == 2 { p.move_to(x + u, v) } else { p.line_to(x + u, v) }
        }
        p.stroke();
    };
    up(56., "#f4f4f0");
    write(p, "1 · 2번 출구", 210., 46., 38., 210., "#f4f4f0", 700);
    write(p, "Exit 1, 2", 210., 92., 26., 200., "#f4f4f0", 400);
    write(p, "나가는 곳", 470., 64., 64., 250., "#20242b", 700);
    write(p, "Way Out", 638., 64., 24., 90., "#20242b", 400);
    write(p, "3 · 4번 출구", 830., 46., 38., 220., "#f4f4f0", 700);
    write(p, "Exit 3, 4", 830., 92., 26., 200., "#f4f4f0", 400);
    up(1010., "#f4f4f0");
    write(p, "승강기 · 화장실", 1206., 46., 34., 210., "#20242b", 700);
    write(p, "Elevator, Toilet", 1206., 92., 24., 210., "#20242b", 400);
    up(1358., "#20242b");
}
/// The hall beyond the doors with its escalator, as from the platform.
fn room(p: &Pen) {
    let shape = |ink: &str, points: &[(f64, f64)]| {
        p.set_fill_style(css(ink));
        p.begin_path();
        for (i, (x, y)) in points.iter().enumerate() {
            if i == 0 { p.move_to(*x, *y) } else { p.line_to(*x, *y) }
        }
        p.fill();
    };
    rect(p, "#d9dad6", 0., 0., 1280., 416.);
    // Ceiling with lamps, walls with joints, floor.
    rect(p, "#a9acac", 0., 0., 1280., 66.);
    for x in [150., 390., 850., 1090.] {
        shape("#fbfcf8", &[(x, 22.), (x + 90., 22.), (x + 82., 40.), (x + 8., 40.)]);
    }
    for i in 1..14 {
        rect(p, "#b9bbb8", f64::from(i) * 92., 66., 2., 226.);
    }
    for y in [140., 214.] {
        rect(p, "#b9bbb8", 0., y, 1280., 2.);
    }
    rect(p, "#4a4d4f", 0., 286., 1280., 10.);
    shape("#8b8a86", &[(0., 296.), (1280., 296.), (1280., 416.), (0., 416.)]);
    for i in 0..4 {
        rect(p, "#7b7a76", 0., 306. + f64::from(i * i) * 11., 1280., 2.);
    }
    shape("#b98a3e", &[(628., 296.), (652., 296.), (664., 416.), (616., 416.)]);
    // The way up: steps between steel sides, dark towards the top.
    shape("#8e9394", &[(566., 66.), (714., 66.), (748., 306.), (532., 306.)]);
    shape("#141617", &[(590., 66.), (690., 66.), (706., 300.), (574., 300.)]);
    for i in 0..12 {
        let t = f64::from(i) / 12.;
        let (y, half) = (292. - t * 180., 63. - t * 13.);
        rect(p, if i == 0 { "#c9a227" } else { "#3c4042" }, 640. - half, y, half * 2., 4.);
    }
    for s in [-1., 1.] {
        shape("#23272a", &[(640. + s * 54., 66.), (640. + s * 62., 66.), (640. + s * 86., 300.), (640. + s * 72., 300.)]);
    }
    // Machines and a notice on the left, a lending machine for books on the right.
    for x in [96., 168.] {
        rect(p, "#8c9193", x, 150., 58., 146.);
        rect(p, "#8a6a2c", x + 50., 150., 8., 146.);
        rect(p, "#d8ecf2", x + 8., 172., 34., 30.);
    }
    rect(p, "#eef0ec", 300., 150., 64., 120.);
    rect(p, "#c8a02c", 300., 150., 64., 14.);
    rect(p, "#2f6fa8", 940., 140., 190., 156.);
    rect(p, "#dfe9ee", 956., 172., 62., 96.);
    rect(p, "#1d2428", 1034., 172., 80., 96.);
    write(p, "스마트 도서관", 1035., 156., 20., 160., "#f4f6f6", 700);
    rect(p, "#2f3238", 560., 78., 160., 22.);
    rect(p, "#f0c42c", 600., 78., 80., 22.);
}

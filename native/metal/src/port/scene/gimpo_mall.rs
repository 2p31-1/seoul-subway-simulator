//! The shopping passage on B1 of Gimpo Airport, from outside the gates to the
//! foot of a stair up to the street.
//!
//! Photographs 26798, 19149 and 34295 to 34297 show what it is made of: pale
//! polished granite, two rows of white panelled piers that lean over the way,
//! beige beams across it, a line of lamps along either edge, low aisles with
//! shops and shutters behind the piers, and coloured boards over the way. The
//! width, the pitch of the piers, the heights and which shop stands where are
//! estimates. The real passage is longer and parts for every exit. Here one
//! stair stands for all of them. The names over the shops say only what is sold.
use super::concourse::{rect, write};
use super::gimpo_hall::{end_wall, shutter};
use super::gimpo_walls::picture;
use super::gimpo_ways::{Way, stair};
use super::platform_finish::{PAVING, PAVING_PITCH};
use super::stations::nine_desk::sign;
use crate::canvas::{Pen, css};
use crate::js;
use crate::material::{Mat, mat};
use crate::operators::{self, Operator};

/// The west end, where the stair begins, and the middle of the way.
pub const END: f64 = -96.;
pub const MID: f64 = 10.55;
/// From wall to wall.
pub const SIDES: [f64; 2] = [-0.5, 21.6];
const BAY: f64 = 7.5;
/// Half the width of the high part, its ceiling and that of the aisles.
const EDGE: f64 = 5.2;
const TALL: f64 = 3.7;
/// Half the width of the green band in the ceiling.
const GREEN: f64 = 0.95;
const LOW: f64 = 2.85;
/// Half the width of the stair and its height.
const STAIR: f64 = 3.;
const CLIMB: f64 = 4.5;
/// Drawn, but neither stood on nor bumped into: a leaning face would be climbed.
const SKIN: Mat = mat("gate-arm");
const WHITE_PANEL: u32 = 0xe3e4e1;
const BEIGE: u32 = 0xdccdb0;

/// `floor` is that of B1 over the platform of B3, `from` where the hall ends and `roof` its ceiling.
pub fn passage(w: &Way, from: f64, floor: f64, roof: f64) {
    let m = Mall { w, from, floor };
    m.shell(roof);
    m.lights();
    let mut east = from - BAY / 2. - 1.75;
    while east > END {
        for s in [-1., 1.] {
            m.pier(east, s);
        }
        east -= BAY;
    }
    m.sides();
    m.way_up();
    m.boards();
}

struct Mall<'a> {
    w: &'a Way<'a>,
    from: f64,
    floor: f64,
}
impl Mall<'_> {
    fn block(&self, key: Mat, run: [f64; 2], u: [f64; 2], [low, high]: [f64; 2], color: u32) {
        let mid = self.w.from_mid((u[0] + u[1]) / 2.);
        self.w.0.block(key, run, mid, js::abs(u[1] - u[0]), [self.floor + low, self.floor + high], color);
    }
    /// The same on the side `s` of the way, counted from its middle.
    fn beside(&self, key: Mat, run: [f64; 2], s: f64, [a, b]: [f64; 2], h: [f64; 2], color: u32) {
        self.block(key, run, [MID + s * a, MID + s * b], h, color);
    }

    fn shell(&self, roof: f64) {
        let (w, p, run) = (self.w, self.w.0, [END, self.from]);
        let level = |h: f64| p.floor + self.floor + h;
        p.strip(PAVING, run, SIDES[0], SIDES[1], level(0.), 0xd4cbbc, PAVING_PITCH);
        // The guiding strip is of pale stone here, not yellow: 19149 and 26798.
        p.strip(Mat::GRANITE, run, MID + 2.5, MID + 2.8, level(0.008), 0xddd4c4, 0.3);
        // Brown panels with a dark green band along the middle: 19149.
        p.strip(Mat::LIGHT, run, MID - EDGE, MID + EDGE, level(TALL), 0x8a7f60, 1.8);
        p.strip(Mat::LIGHT, run, MID - GREEN, MID + GREEN, level(TALL - 0.006), 0x465a47, 1.8);
        for k in [-4., -3., -2., -1., 1., 2., 3., 4.] {
            let u = MID + k * 1.2;
            p.strip(Mat::PAINT, run, u - 0.006, u + 0.006, level(TALL - 0.01), 0x4c4636, 1.);
        }
        for (s, side) in [(-1., SIDES[0]), (1., SIDES[1])] {
            let edge = MID + s * EDGE;
            p.strip(Mat::LIGHT, run, js::min(edge, side), js::max(edge, side), level(LOW), 0xc3bda9, 1.8);
            self.beside(Mat::BASE, run, s, [EDGE, EDGE + 0.1], [LOW, TALL], 0xe0e2e1);
            // Over the aisle, where the higher hall ends.
            w.cross([self.from - 0.1, self.from + 0.1], [js::min(edge, side), js::max(edge, side)], [self.floor + LOW, roof]);
        }
        w.cross([self.from - 0.1, self.from + 0.1], [MID - EDGE, MID + EDGE], [self.floor + TALL - 0.6, roof]);
        // Beams across the way, in panels.
        for east in js::upto(END + 2.25, self.from - 1., BAY / 2.) {
            let (l, h) = (0.28, [LOW + 0.24, TALL]);
            self.block(Mat::BASE, [east - l, east + l], [MID - EDGE, MID + EDGE], h, BEIGE);
            self.block(Mat::PAINT, [east - l - 0.01, east + l + 0.01], [MID - EDGE, MID + EDGE], [h[0] - 0.03, h[0] + 0.03], 0xe6e5df);
            for k in js::range(-2., 3.) {
                let u = MID + k * 2.08;
                self.block(Mat::BASE, [east - l - 0.012, east + l + 0.012], [u - 0.008, u + 0.008], [h[0], h[1]], 0x776d57);
            }
        }
    }

    /// A line of lamps along either edge of the high part, and a few in the aisles.
    fn lights(&self) {
        for s in [-1., 1.] {
            for east in js::upto(END + 0.75, self.from - 0.6, 1.5) {
                let run = [east - 0.7, east + 0.7];
                self.beside(Mat::STEEL, run, s, [EDGE - 0.3, EDGE], [LOW + 0.05, LOW + 0.1], 0xc9cccb);
                for a in [0.07, 0.2] {
                    self.beside(Mat::STRIP, run, s, [EDGE - a - 0.05, EDGE - a], [LOW + 0.015, LOW + 0.05], 0xfffdf4);
                }
            }
            // Beside the green band, from beam to beam.
            for east in js::upto(END + 4.125, self.from - 1.5, BAY / 2.) {
                let run = [east - 1.25, east + 1.25];
                self.beside(Mat::STEEL, run, s, [GREEN, GREEN + 0.24], [TALL - 0.07, TALL - 0.012], 0xc9cccb);
                self.beside(Mat::STRIP, run, s, [GREEN + 0.05, GREEN + 0.19], [TALL - 0.085, TALL - 0.07], 0xfffdf4);
            }
            for east in js::upto(END + 3.75, self.from - 2., 3.75) {
                self.beside(Mat::STRIP, [east - 0.6, east + 0.6], s, [8.6, 8.76], [LOW - 0.03, LOW - 0.01], 0xfffdf4);
            }
        }
    }

    /// Eight-sided, a good two metres along the way, leaning over it.
    fn pier(&self, east: f64, s: f64) {
        let w = self.w;
        let b = w.0.b;
        // Corners at the share `t` of the height, `out` before the panels.
        let ring = |t: f64, out: f64| {
            let (mid, half) = (MID + s * (6.75 - 0.65 * t), 0.65 - 0.1 * t + out);
            let (l, cut) = (1.05 + out, 0.32);
            [[l, half - cut], [l, cut - half], [l - cut, -half], [cut - l, -half], [-l, cut - half], [-l, half - cut], [cut - l, half], [l - cut, half]]
                .map(|[e, u]| w.point([east + e, mid + u], self.floor + LOW * t))
        };
        let band = |low: f64, high: f64, out: f64, color: u32| {
            let (a, z) = (ring(low, out), ring(high, out));
            for i in 0..8 {
                let k = (i + 1) % 8;
                b.quad(SKIN, a[i], a[k], z[k], z[i], color, 1.8);
            }
        };
        band(0., 1., 0., WHITE_PANEL);
        band(0., 0.04, 0.012, 0x4b4a47);
        for t in [0.36, 0.7] {
            band(t, t + 0.005, 0.01, 0x7d807f);
        }
        // Upright joints on the broad faces.
        let (a, z) = (ring(0.04, 0.01), ring(1., 0.01));
        for (i, k) in [(2, 3), (6, 7)] {
            for t in [0.33, 0.67] {
                let at = |r: &[crate::geom::Vector3; 8], t: f64| {
                    let (p, q) = (r[i], r[k]);
                    crate::geom::v3(p.x + (q.x - p.x) * t, p.y, p.z + (q.z - p.z) * t)
                };
                b.quad(SKIN, at(&a, t - 0.004), at(&a, t + 0.004), at(&z, t + 0.004), at(&z, t - 0.004), 0x7d807f, 1.8);
            }
        }
        // What stops whoever walks against it, hidden inside.
        for (l, u, h) in [(0.72, [6.12, 6.88], [0., 1.9]), (1., [6.44, 6.56], [0., 1.9]), (0.7, [5.92, 6.2], [1.25, 1.9])] {
            self.beside(Mat::BASE, [east - l, east + l], s, u, h, WHITE_PANEL);
        }
        // A fire extinguisher at the foot.
        let (d, x) = (w.0.at(east + 1.2), (w.0.x)(MID + s * 6.75));
        b.pole(SKIN, d, x, w.0.floor + self.floor + 0.3, 0.075, 0.46, 0xc3271f);
        b.pole(SKIN, d, x, w.0.floor + self.floor + 0.57, 0.03, 0.08, 0x2a2c2e);
    }

    fn sides(&self) {
        let n = js::round((self.from - END) / BAY);
        for i in js::range(0., n) {
            let run = [END + i * BAY, END + (i + 1.) * BAY];
            for (s, u) in [(-1., SIDES[0]), (1., SIDES[1])] {
                match (i as usize, s > 0.) {
                    (1, false) | (0, true) => self.shop(run, u, s, &GOODS[0]),
                    (2, true) => self.shop(run, u, s, &GOODS[1]),
                    (3, false) => self.shop(run, u, s, &GOODS[2]),
                    _ => {
                        shutter(self.w.0, run, self.w.from_mid(u), s, [self.floor, self.floor + LOW]);
                        self.block(Mat::PAINT, [run[0] + 0.75, run[1] - 0.75], [u, u - s * 0.06], [2.44, 2.8], 0x3a3d40);
                    }
                }
            }
        }
    }

    /// An open front with a lit board over it. `s` points into the shop.
    fn shop(&self, [a, z]: [f64; 2], u: f64, s: f64, goods: &Goods) {
        let p = self.w.0;
        let deep = 2.6;
        let at = |from: f64, to: f64| [u + s * from, u + s * to];
        let level = |h: f64| p.floor + self.floor + h;
        let [near, far] = at(0., deep);
        p.strip(PAVING, [a, z], js::min(near, far), js::max(near, far), level(0.), 0xc9c4b8, PAVING_PITCH);
        p.strip(Mat::LIGHT, [a, z], js::min(near, far), js::max(near, far), level(2.6), 0xe9e8e2, 1.8);
        self.block(Mat::BASE, [a, z], at(deep, deep + 0.1), [0., 2.6], 0xe7e3d8);
        for run in [[a, a + 0.45], [z - 0.45, z]] {
            self.block(Mat::BASE, run, at(0., deep), [0., LOW], 0xd9d9d4);
        }
        self.block(Mat::PAINT, [a, z], at(-0.08, 0.1), [2.38, LOW], 0x34373b);
        let board = sign(p.b, goods.name, 1280., 88., 0.9, |pen| {
            rect(pen, goods.ground, 0., 0., 1280., 88.);
            write(pen, goods.ko, 640., 34., 46., 900., "#ffffff", 700);
            write(pen, goods.en, 640., 70., 22., 900., "#ffffff", 400);
        });
        let mid = (a + z) / 2.;
        picture(self.w, board, [mid, u - s * 0.1], [0., -s], self.floor + 2.62, [5.8, 0.4]);
        for o in [-2., 0., 2.] {
            self.block(Mat::STRIP, [mid + o - 0.6, mid + o + 0.6], at(1.1, 1.3), [2.55, 2.58], 0xfffaf0);
        }
        if goods.hang {
            // Clothes on rails, one before the other.
            for (row, depth) in [0.75, 2.15].into_iter().enumerate() {
                let y = 1.5 + row as f64 * 0.12;
                let ends = [a + 0.9, z - 0.9 - row as f64 * 1.6];
                self.block(Mat::STEEL, ends, at(depth - 0.015, depth + 0.015), [y, y + 0.03], 0xc3c7c8);
                for e in ends {
                    self.block(Mat::STEEL, [e - 0.015, e + 0.015], at(depth - 0.015, depth + 0.015), [0., y], 0xc3c7c8);
                }
                for (i, e) in js::upto(ends[0] + 0.12, ends[1] - 0.1, 0.13).enumerate() {
                    let long = [0.72, 0.95, 0.64, 0.84][(i / 5 + row) % 4];
                    let color = goods.colors[(i * 7 + i / 4 + row * 3) % goods.colors.len()];
                    self.block(Mat::BASE, [e - 0.028, e + 0.028], at(depth - 0.21, depth + 0.21), [y - 0.04 - long, y - 0.04], color);
                }
            }
        } else {
            // Shelves along the back, and a row on the floor.
            for y in [0.72, 1.4, 2.06] {
                self.block(Mat::PAINT, [a + 0.5, z - 0.5], at(deep - 0.5, deep), [y, y + 0.03], 0xf0eee6);
            }
            for (row, (y, depth)) in [(0., 0.8), (0.75, 2.3), (1.43, 2.3)].into_iter().enumerate() {
                for (i, e) in js::upto(a + 0.95, z - 0.9, 0.56).enumerate() {
                    let (tall, half) = ([0.62, 0.55, 0.6][(i + row) % 3] + if row == 0 { 0.1 } else { -0.02 }, 0.2);
                    let color = goods.colors[(i * 3 + row * 2) % goods.colors.len()];
                    self.block(Mat::PAINT, [e - half, e + half], at(depth - 0.13, depth + 0.13), [y + 0.04, y + tall], color);
                    if row == 0 {
                        for o in [-0.09, 0.09] {
                            self.block(Mat::STEEL, [e + o - 0.008, e + o + 0.008], at(depth - 0.01, depth + 0.01), [y + tall, y + tall + 0.24], 0xaeb2b4);
                        }
                        self.block(Mat::RUBBER, [e - 0.1, e + 0.1], at(depth - 0.015, depth + 0.015), [y + tall + 0.23, y + tall + 0.26], 0x25282a);
                    }
                }
            }
        }
    }

    /// The end of the way: shutters beside a stair up to daylight.
    fn way_up(&self) {
        let (w, p) = (self.w, self.w.0);
        let sides = [MID - STAIR, MID + STAIR];
        for [from, to] in [[SIDES[0], sides[0]], [sides[1], SIDES[1]]] {
            end_wall(p, END, 1., w.from_mid((from + to) / 2.), to - from, [self.floor, self.floor + TALL]);
        }
        let head = 3.;
        w.cross([END - 0.2, END], sides, [self.floor + head, self.floor + TALL]);
        let treads = vec![0.3; 26];
        let (foot, top) = (END - 1.4, END - 1.4 - 7.8);
        let back = top - 2.;
        w.floor([foot, END], sides, self.floor);
        stair(w, foot, sides, self.floor, CLIMB, &treads);
        w.floor([back, top], sides, self.floor + CLIMB);
        for (u, s) in [(sides[0], -1.), (sides[1], 1.)] {
            w.wall([back, END], u, s, [self.floor, self.floor + CLIMB + head]);
        }
        let slope = |e: f64, u: f64, h: f64| w.point([e, u], self.floor + h);
        p.b.quad(
            Mat::LIGHT,
            slope(END, sides[0], head),
            slope(top, sides[0], head + CLIMB),
            slope(top, sides[1], head + CLIMB),
            slope(END, sides[1], head),
            0xd5d4cd,
            1.8,
        );
        w.ceiling([back, top], sides, self.floor + CLIMB + head);
        for i in 0..4 {
            let t = 0.12 + f64::from(i) * 0.24;
            let e = |t: f64| END + (top - END) * t;
            let (a, z) = (t, t + 0.12);
            for u in [MID - 1.6, MID + 1.6] {
                p.b.quad(
                    Mat::STRIP,
                    slope(e(a), u - 0.08, head + CLIMB * a - 0.02),
                    slope(e(z), u - 0.08, head + CLIMB * z - 0.02),
                    slope(e(z), u + 0.08, head + CLIMB * z - 0.02),
                    slope(e(a), u + 0.08, head + CLIMB * a - 0.02),
                    0xfffdf4,
                    1.,
                );
            }
        }
        let day = sign(p.b, "Gimpo street door", 512., 256., 0.95, |pen| {
            rect(pen, "#dfeaf0", 0., 0., 512., 256.);
            rect(pen, "#c9d3cf", 0., 150., 512., 60.);
            rect(pen, "#aeb1ae", 0., 206., 512., 50.);
            for x in [0., 124., 250., 376., 500.] {
                rect(pen, "#6f7678", x, 0., 12., 256.);
            }
            rect(pen, "#6f7678", 0., 52., 512., 8.);
        });
        w.cross([back - 0.2, back], sides, [self.floor + CLIMB, self.floor + CLIMB + head]);
        picture(w, day, [back + 0.02, MID], [1., 0.], self.floor + CLIMB + head / 2., [2. * STAIR, head]);
    }

    fn boards(&self) {
        let b = self.w.0.b;
        let out = sign(b, "Gimpo mall way out", 1920., 128., 0.95, way_out);
        let back = sign(b, "Gimpo mall to the trains", 1920., 128., 0.95, to_the_trains);
        let y = LOW - 0.02;
        for east in [self.from - 4.5, self.from - 19.5] {
            self.block(Mat::RUBBER, [east - 0.08, east + 0.08], [MID - 3.04, MID + 3.04], [y - 0.24, y + 0.24], 0x2b2e33);
            for u in [-2.4, 0., 2.4] {
                self.block(Mat::STEEL, [east - 0.02, east + 0.02], [MID + u - 0.02, MID + u + 0.02], [y + 0.24, TALL], 0x8c9194);
            }
            picture(self.w, out, [east + 0.09, MID], [1., 0.], self.floor + y, [6., 0.4]);
            picture(self.w, back, [east - 0.09, MID], [-1., 0.], self.floor + y, [6., 0.4]);
        }
        self.block(Mat::RUBBER, [END, END + 0.1], [MID - 2.04, MID + 2.04], [3.12, 3.44], 0x2b2e33);
        picture(self.w, out, [END + 0.11, MID], [1., 0.], self.floor + 3.28, [4., 0.267]);
    }
}

struct Goods {
    name: &'static str,
    ko: &'static str,
    en: &'static str,
    ground: &'static str,
    hang: bool,
    colors: &'static [u32],
}
const GOODS: [Goods; 3] = [
    Goods {
        name: "Gimpo mall clothes",
        ko: "여성 의류",
        en: "Clothing",
        ground: "#5b3a63",
        hang: true,
        colors: &[0x7b2f3a, 0xc7b79c, 0x2f3440, 0x8a5a3c, 0xd9d4c8, 0x4f5f52, 0xa88a4a, 0x59424f, 0x9aa3ab],
    },
    Goods {
        name: "Gimpo mall bags",
        ko: "여행 가방",
        en: "Travel Bags",
        ground: "#2f4a63",
        hang: false,
        colors: &[0x23262b, 0x7e2730, 0x31507a, 0xb9bcc0, 0x4a4540, 0x9c7f62, 0x2f5e57],
    },
    Goods {
        name: "Gimpo mall knitwear",
        ko: "등산복 · 양말",
        en: "Outdoor Wear, Socks",
        ground: "#48573a",
        hang: true,
        colors: &[0x2c4d7c, 0xb23a2e, 0x24282c, 0xd07b2c, 0x3f6a4a, 0x8c9196, 0x5a3f7a, 0xd4cfb9],
    },
];

fn ahead(p: &Pen, x: f64, ink: &str) {
    p.set_stroke_style(css(ink));
    p.set_line_width(12.);
    for points in [[(0., 104.), (0., 28.), (0., 28.)], [(-30., 58.), (0., 26.), (30., 58.)]] {
        p.begin_path();
        for (i, (u, v)) in points.into_iter().enumerate() {
            if i == 0 { p.move_to(x + u, v) } else { p.line_to(x + u, v) }
        }
        p.stroke();
    }
}
/// White, with the way out in yellow.
fn way_out(p: &Pen) {
    rect(p, "#f3f4f1", 0., 0., 1920., 128.);
    rect(p, "#f0c42c", 0., 0., 560., 128.);
    let ink = "#1e2126";
    ahead(p, 64., ink);
    write(p, "나가는 곳", 330., 46., 58., 400., ink, 700);
    write(p, "Way Out", 330., 98., 30., 400., ink, 400);
    for (x, ko, en) in [(560., "국내선", "Domestic Terminal"), (1010., "국제선", "International Terminal"), (1460., "버스정류장", "Bus Stop")] {
        rect(p, "#8e9294", x, 16., 3., 96.);
        ahead(p, x + 58., ink);
        write(p, ko, x + 270., 46., 50., 330., ink, 700);
        write(p, en, x + 270., 98., 28., 330., ink, 400);
    }
}
/// A coloured field for every line.
fn to_the_trains(p: &Pen) {
    let wide = 1920. / 5.;
    for (i, (ground, name, ko, en)) in [
        ("#1d62ae", "공항", "서울역 · 인천공항", operators::en(Operator::Airport)),
        ("#8f7838", "9", "개화 · 중앙보훈병원", operators::en(Operator::Nine)),
        ("#7a4aa5", "5", "방화 · 하남검단산", "Line 5"),
        ("#5f9c3a", "서해", "일산 · 원시", "Seohae Line"),
        ("#a8722c", operators::badge(Operator::Gimpo), "양촌", operators::en(Operator::Gimpo)),
    ]
    .into_iter()
    .enumerate()
    {
        let x = i as f64 * wide;
        rect(p, ground, x, 0., wide, 128.);
        ahead(p, x + 44., "#ffffff");
        p.set_fill_style(css("#ffffff"));
        p.begin_path();
        p.arc(x + 130., 64., 42., 0., js::PI * 2.);
        p.fill();
        write(p, name, x + 130., 66., if name.len() > 1 { 32. } else { 62. }, 78., ground, 700);
        write(p, ko, x + 278., 46., 34., 196., "#ffffff", 700);
        write(p, en, x + 278., 94., 24., 196., "#ffffff", 400);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_piers_leave_the_way_and_the_aisles_free() {
        // Foot and head of a pier, from the middle of the way.
        assert!(6.75 - 0.65 > EDGE + 0.8 && 6.1 - 0.55 > EDGE);
        for side in SIDES {
            assert!(js::abs(side - MID) - (6.75 + 0.65) > 2.);
        }
    }
}

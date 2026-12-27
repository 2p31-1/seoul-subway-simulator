//! What hangs on the walls of the ways to Line 5 at Gimpo Airport, and the
//! tracks between its two platforms.
//!
//! The kinds of things and their sizes follow photographs of this station:
//! 24835, 29523 and 43636 the lit portrait advertisements, the boards with
//! notices, the banded corners of the piers and the green lamps, 31365 the
//! banners and the strips for the blind at the second gates, 29520 the blue
//! wall with a purple band and the board on the pier in the mouth. Their places
//! along the ways are estimates, the text of the advertisements is made up.
//! The piers between the tracks are read off plan A-101. How deep the tracks
//! lie and how high the ceiling is over them are the usual figures of Line 5,
//! not measured here.
use super::geometry::*;
use super::gimpo_banks::UP;
use super::gimpo_fittings::{Anchor, Display, Equipment, Fitting, Wall, draw};
use super::gimpo_hall::{CEILING, bare};
use super::gimpo_ways::{NECK, RISE, TOP, WEST, Way};
use super::korean_signs::{poster, station_font};
use super::stations::{ceiling_props::exit_lamp, metro_kit::extinguisher, wall_calls};
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::js;
use crate::material::{Mat, mat};
use crate::operators::{self, Operator};
use std::sync::Arc;

fn printed(w: &Way, name: &str, size: [f64; 2], glow: f64, draw: impl Fn(&Pen, f64, f64)) -> Mat {
    let (b, key) = (w.0.b, mat(name));
    if !b.kit.has(key) {
        b.kit.sign(name, &Arc::new(canvas_map(size[0], size[1], draw)), glow);
    }
    b.own_sign(key);
    key
}
fn words(p: &Pen, text: &str, [x, y]: [f64; 2], size: f64, wide: f64, align: Align, ink: &str) {
    p.set_text_align(align);
    p.set_text_baseline(Baseline::Middle);
    p.set_fill_style(css(ink));
    p.set_font(Font::new(station_font(false, text), 700, size));
    p.fill_text(text, x, y, wide);
}

/// A picture that hangs with its middle at `[east, u]`, `y` over B3, and faces along `n`.
pub fn picture(w: &Way, key: Mat, at: [f64; 2], n: [f64; 2], y: f64, [wide, high]: [f64; 2]) {
    let c = w.point(at, y);
    let q = w.point([at[0] + n[0], at[1] + n[1]], y);
    let (nx, nz) = (q.x - c.x, q.z - c.z);
    let r = nx.hypot(nz);
    // Right of whoever looks at it.
    let (rx, rz) = (nz / r * wide / 2., -nx / r * wide / 2.);
    let corner = |s: f64, t: f64| (crate::geom::v3(c.x + rx * s, c.y + t * high / 2., c.z + rz * s), [(s + 1.) / 2., (t + 1.) / 2.]);
    w.0.b.quad_uv(key, [corner(-1., -1.), corner(1., -1.), corner(1., 1.), corner(-1., 1.)], WHITE);
}

/// How far the plates stand out from the wall behind them.
const FACE: f64 = 0.016;
/// A fitting with its back at `at`, which looks along `n`, and what is printed on it.
pub fn fit(w: &Way, at: [f64; 2], n: [f64; 2], y: f64, kind: Fitting, art: &[Mat]) {
    let faces = draw(w.0.b, |at, y| w.point(at, y), Anchor { at, facing: n, y }, kind).unwrap_or_default();
    for (face, key) in faces.iter().zip(art) {
        face.paint(w.0.b, *key);
    }
}
/// A wall along the station under pale plates: its face is at `u` and `room`
/// points away from it. In pieces short enough for the curve.
pub fn lined(w: &Way, [from, to]: [f64; 2], u: f64, room: f64, [low, high]: [f64; 2]) {
    bare(w.0, [from, to], w.from_mid(u), -room, [low, high]);
    let n = js::ceil((to - from) / 3.75);
    let width = (to - from) / n;
    for i in js::range(0., n) {
        plates(w, from + (i + 0.5) * width, width, [u, room], [low, high]);
    }
}
fn plates(w: &Way, east: f64, width: f64, [u, room]: [f64; 2], [low, high]: [f64; 2]) {
    fit(w, [east, u], [0., room], low, Fitting::Wall(Wall::Panel { width, height: high - low }), &[]);
}

/// A wall along the station: its face, the way into the room and the floor before it.
struct Side<'a> {
    w: &'a Way<'a>,
    u: f64,
    room: f64,
    y: f64,
}
impl Side<'_> {
    fn put(&self, east: f64, up: f64, kind: Fitting, art: &[Mat]) {
        fit(self.w, [east, self.u + self.room * FACE], [0., self.room], self.y + up, kind, art);
    }
    /// A lit portrait case in a dark steel frame.
    fn ad(&self, east: f64, id: usize) {
        self.ad_over(east, id, 0.73);
    }
    fn ad_over(&self, east: f64, id: usize, up: f64) {
        self.put(east, up, Fitting::Display(Display::Poster), &[ad(self.w, id)]);
    }
    /// The case for maps and notices, a grey board with sheets of paper.
    fn board(&self, east: f64) {
        let sheets = printed(self.w, "gimpo-notices", [1024., 620.], 0.8, notices);
        self.put(east, 0.85, Fitting::Display(Display::Directory), &[sheets]);
    }
    fn wall_thing(&self, east: f64, make: fn(&Batch, f64, f64, f64, f64)) {
        let p = self.w.0;
        let s = js::sign((p.x)(self.u + self.room) - (p.x)(self.u));
        make(p.b, p.at(east), (p.x)(self.u + self.room * FACE), s, p.floor + self.y);
    }
    fn hydrant(&self, east: f64) {
        let words = printed(self.w, "gimpo-hydrant", [128., 376.], 0.6, |p, wide, high| {
            p.set_fill_style(css("#e4e2dc"));
            p.fill_rect(0., 0., wide, high);
            for (i, text) in ["소", "화", "전"].into_iter().enumerate() {
                words(p, text, [wide / 2., 78. + i as f64 * 110.], 92., 110., Align::Center, "#b02a22");
            }
        });
        self.put(east, 0.3, Fitting::Equipment(Equipment::Hydrant), &[words]);
        self.bottle(east + 0.72, 0.16);
    }
    fn bottle(&self, east: f64, out: f64) {
        let p = self.w.0;
        extinguisher(p.b, p.at(east), (p.x)(self.u + self.room * out), p.floor + self.y);
    }
    fn notice(&self, east: f64) {
        self.wall_thing(east, wall_calls::notice);
    }
    /// A grey steel door of a staff room.
    fn door(&self, east: f64) {
        self.put(east, 0., Fitting::Equipment(Equipment::ServiceDoor), &[]);
    }
}

/// Square artwork of the platforms over a strip of words.
fn ad(w: &Way, id: usize) -> Mat {
    const LINES: [[&str; 3]; 4] = [
        ["#0d5c86", "바다가 보이는 역까지", "환승 한 번이면 도착"],
        ["#27303c", "오늘도 안전한 하루", "계단에서는 한 줄씩 천천히"],
        ["#7d3355", "해 질 무렵의 한강", "이번 주말, 가볍게 걸어요"],
        ["#e7e2d6", "책 한 권의 여행", "역 안 작은 도서관"],
    ];
    let id = id % LINES.len();
    let [ground, title, below] = LINES[id];
    let ink = if id == 3 { "#2c2a27" } else { "#ffffff" };
    printed(w, &format!("gimpo-ad-{id}"), [512., 768.], 1.25, |p, wide, high| {
        p.set_fill_style(css(ground));
        p.fill_rect(0., 0., wide, high);
        poster(p, id);
        p.set_fill_style(css(ground));
        p.fill_rect(0., 512., wide, high - 512.);
        words(p, title, [wide / 2., 606.], 50., 460., Align::Center, ink);
        words(p, below, [wide / 2., 684.], 30., 460., Align::Center, ink);
    })
}
fn notices(p: &Pen, w: f64, h: f64) {
    p.set_fill_style(css("#6d7478"));
    p.fill_rect(0., 0., w, h);
    // A map of the station, then two rows of sheets.
    let paper = |x: f64, y: f64, u: f64, v: f64, title: &str, head: &str| {
        p.set_fill_style(css("#f0eee7"));
        p.fill_rect(x, y, u, v);
        p.set_fill_style(css(head));
        p.fill_rect(x, y, u, 40.);
        words(p, title, [x + u / 2., y + 21.], 25., u - 16., Align::Center, "#ffffff");
        p.set_fill_style(css("#85847f"));
        for (i, line) in js::upto(y + 62., y + v - 16., 17.).enumerate() {
            p.fill_rect(x + 14., line, (u - 28.) * if i % 4 == 3 { 0.55 } else { 1. }, 4.);
        }
    };
    paper(40., 44., 470., 532., "역 안내도", "#2d5f8c");
    p.set_fill_style(css("#dfe6e3"));
    p.fill_rect(54., 100., 442., 330.);
    for (i, color) in ["#8a55b5", "#a5814f", "#1b8fd6", "#5f9f45"].into_iter().enumerate() {
        p.set_fill_style(css(color));
        p.fill_rect(84., 140. + i as f64 * 70., 382. - i as f64 * 46., 26.);
    }
    for (i, (title, head)) in [("이용 안내", "#8e2f2a"), ("막차 시각", "#31343a"), ("안전 수칙", "#2f7a55"), ("분실물", "#31343a")].into_iter().enumerate() {
        paper(548. + (i % 2) as f64 * 224., 44. + (i / 2) as f64 * 274., 204., 258., title, head);
    }
}

/// Yellow and black bands over an upright corner. `out` points away from both faces.
fn guard(w: &Way, [east, u]: [f64; 2], out: [f64; 2], y: f64) {
    let bands = printed(w, "gimpo-guard", [64., 1024.], 0.8, |p, wide, high| {
        p.set_fill_style(css("#e3b21e"));
        p.fill_rect(0., 0., wide, high);
        p.set_fill_style(css("#1d1f21"));
        for y in js::upto(-128., high, 128.) {
            p.begin_path();
            p.move_to(0., y + 64.);
            p.line_to(wide, y);
            p.line_to(wide, y + 64.);
            p.line_to(0., y + 128.);
            p.close_path();
            p.fill();
        }
    });
    let (wide, high, y) = (0.09, 1.5, y + 1.1);
    let core = |c: f64, o: f64| [js::min(c - o * wide, c + o * 0.01), js::max(c - o * wide, c + o * 0.01)];
    let across = core(u, out[1]);
    w.0.block(Mat::RUBBER, core(east, out[0]), w.from_mid((across[0] + across[1]) / 2.), across[1] - across[0], [y - high / 2., y + high / 2.], 0x2a2c2e);
    picture(w, bands, [east + out[0] * 0.013, u - out[1] * wide / 2.], [out[0], 0.], y, [wide, high]);
    picture(w, bands, [east - out[0] * wide / 2., u + out[1] * 0.013], [0., out[1]], y, [wide, high]);
}

/// A strip for the blind along the station, or across it.
fn strip(w: &Way, run: [f64; 2], u: [f64; 2], y: f64) {
    w.0.strip(Mat::RIBS, run, u[0], u[1], w.0.floor + y + 0.008, 0xe3b93a, 0.3);
}
fn exit(w: &Way, [east, u]: [f64; 2], y: f64, top: f64) {
    let p = w.0;
    exit_lamp(p.b, p.at(east), (p.x)(u), p.floor + y, p.floor + top);
}

/// Everything on the west way: the hall at its foot, the landing and the mouth.
pub fn west(w: &Way) {
    let side = |u: f64, room: f64, y: f64| Side { w, u, room, y };
    // Behind the second gates: 31365.
    let south = side(17.8, -1., 0.);
    south.door(-123.4);
    south.hydrant(-126.2);
    south.notice(-128.6);
    for (i, east) in [-131., -133.4, -135.8, -114.6, -117.].into_iter().enumerate() {
        south.ad(east, i);
    }
    let north = side(6.1, 1., 0.);
    for (i, east) in [-114.8, -117., -128., -130.2, -132.4].into_iter().enumerate() {
        north.ad(east, i + 2);
    }
    north.board(-120.4);
    north.hydrant(-125.2);
    north.notice(-137.5);
    north.door(-142.5);
    north.board(-147.);
    // Banners at the end of the gates.
    for (k, u) in [12.02, 11.28].into_iter().enumerate() {
        let art = banner(w, k);
        fit(w, [-122.44, u], [1., 0.], 0., Fitting::Display(Display::Banner), &[art, art]);
    }
    strip(w, [-137.2, NECK], [16.75, 17.05], 0.);
    strip(w, [-137.8, -137.2], [12.3, 17.7], 0.);
    exit(w, [-125.5, 14.9], 2.75, CEILING);
    exit(w, [-146., 8.9], 2.75, CEILING);

    // The landing. No photograph shows it.
    let north = side(5.97, 1., RISE);
    for (i, east) in [-162.8, -160.6, -158.4, -156.2].into_iter().enumerate() {
        north.ad(east, i + 1);
    }
    north.hydrant(-149.6);
    let south = side(10.77, -1., RISE);
    for (i, east) in [-149.6, -147.4, -145.2].into_iter().enumerate() {
        south.ad(east, i);
    }
    south.board(-142.2);
    south.notice(-139.4);
    exit(w, [-157., 8.4], RISE + 2.35, TOP);
    exit(w, [-144.4, 8.4], RISE + 2.35, TOP);
    for run in [[-164.4, -161.2], [-158.7, -154.3]] {
        for (east, o) in [(run[0], -1.), (run[1], 1.)] {
            guard(w, [east, 11.3], [o, -1.], RISE);
            guard(w, [east, 12.1], [o, 1.], RISE);
        }
        let mid = (run[0] + run[1]) / 2.;
        for (u, room) in [(11.3, -1.), (12.1, 1.)] {
            plates(w, mid, run[1] - run[0] - 0.2, [u, room], [RISE, TOP]);
        }
        side(11.3, -1., RISE).ad(mid, if run[0] < -160. { 0 } else { 3 });
    }
    // Where the way back turns to the steps: 53920.
    let back = printed(w, "gimpo-way-back", [430., 770.], 1., turning);
    fit(w, [WEST, 8.4], [1., 0.], RISE + 0.62, Fitting::Display(Display::Direction), &[back]);
    strip(w, [-168.4, -141.], [8.25, 8.55], RISE);
    strip(w, [-168.4, -168.1], [8.55, 14.9], RISE);
}

/// The walls of the hall on B2 and of the ramp beside it.
pub fn concourse(w: &Way, [north, south]: [f64; 2], ramp: &dyn Fn(f64) -> f64, sides: [f64; 2]) {
    let side = |u: f64, room: f64, y: f64| Side { w, u, room, y };
    // Under the gallery and its ledge.
    let wall = side(north, 1., UP);
    for (i, east) in [-69., -66.8, -64.6, -50., -47.8, -45.6, -38., -35.8, -10., -7.8, -5.6, 12., 14.2, 16.4].into_iter().enumerate() {
        wall.ad(east, i);
    }
    for east in [-61.4, -27., 4.] {
        wall.hydrant(east);
        wall.notice(east + 2.);
    }
    for east in [-54.6, -20.] {
        wall.board(east);
    }
    let wall = side(south, -1., UP);
    for east in [-29.6, 41.4] {
        wall.hydrant(east);
    }
    wall.board(-36.);
    // The tall yellow case of photograph 43634, and the post of 24834 beside the aisle.
    let yellow = printed(w, "gimpo-yellow-ad", [512., 1024.], 1.3, |p, wide, high| {
        p.set_fill_style(css("#f3e23a"));
        p.fill_rect(0., 0., wide, high);
        p.set_fill_style(css("#fbf6cf"));
        p.begin_path();
        p.arc(wide / 2., 430., 190., 0., js::PI * 2.);
        p.fill();
        words(p, "봄", [wide / 2., 440.], 230., 300., Align::Center, "#2f6a35");
        words(p, "김포 들꽃 축제", [wide / 2., 150.], 62., 460., Align::Center, "#33402a");
        words(p, "걸어서 만나는 봄날", [wide / 2., 760.], 44., 460., Align::Center, "#33402a");
    });
    w.0.block(Mat::STEEL, [-15.62, -14.28], w.from_mid(south - 0.06), 0.12, [UP + 0.2, UP + 2.8], 0x8d9396);
    picture(w, yellow, [-14.95, south - 0.126], [0., -1.], UP + 1.5, [1.22, 2.44]);
    post(w, [-13., 2.5]);
    // Seams on the two columns beside the steps.
    for u in [6.04, 15.06] {
        for s in [-1., 1.] {
            fit(w, [-22.5, u + s * 0.5], [0., s], UP, Fitting::Wall(Wall::Pier { height: 11. }), &[]);
        }
    }
    // Over the ticket machines: 27561.
    let heads = ["노선도 · 운임 안내", "교통카드 발매 · 충전"].map(|text| {
        printed(w, &format!("gimpo-fares-{text}"), [1090., 79.], 0.9, |p, wide, high| {
            p.set_fill_style(css("#2f333a"));
            p.fill_rect(0., 0., wide, high);
            words(p, text, [wide / 2., high / 2. + 2.], 52., 900., Align::Center, "#f4f4f0");
        })
    });
    fit(w, [-71.6, 8.9], [1., 0.], UP + 2.14, Fitting::Display(Display::FareMap), &heads);
    for u in [-3., 10.6, 18.2] {
        exit(w, [-66., u], UP + 3.3, UP + 4.2);
    }
    // Two cases to a slope, and what is for fires where it is level.
    let on = |east: f64, u: f64, room: f64| side(u, room, ramp(east));
    for (i, foot) in [-74.6, -84.6, -94.3, -104.].into_iter().enumerate() {
        for (k, east) in [foot - 3.2, foot - 5.6].into_iter().enumerate() {
            // Over the upper rail.
            on(east, sides[0], 1.).ad_over(east, i + k, 1.02);
            on(east, sides[1], -1.).ad_over(east, i + k + 2, 1.02);
        }
    }
    for (i, east) in [-84., -93.7, -103.4].into_iter().enumerate() {
        if i == 1 {
            // A shallow case behind the rails. The bottle stands on the level part.
            let wall = on(east, sides[0], 1.);
            wall.wall_thing(east, wall_calls::hydrant);
            wall.bottle(-93.27, 0.2);
        } else {
            on(east, sides[1], -1.).notice(east);
        }
        exit(w, [east, (sides[0] + sides[1]) / 2.], ramp(east) + 2.6, ramp(east) + 3.1);
    }
}

/// A white post that points to the lines, read from both ends of the hall.
fn post(w: &Way, [east, u]: [f64; 2]) {
    w.0.block(Mat::PAINT, [east - 0.13, east + 0.13], w.from_mid(u), 0.62, [UP + 0.08, UP + 2.15], 0xe9e6e1);
    w.0.block(Mat::RUBBER, [east - 0.15, east + 0.15], w.from_mid(u), 0.66, [UP, UP + 0.08], 0x2b2e31);
    let art = printed(w, "gimpo-hall-post", [360., 1200.], 0.85, |p, wide, high| {
        p.set_fill_style(css("#efece7"));
        p.fill_rect(0., 0., wide, high);
        p.set_fill_style(css("#23262b"));
        p.fill_rect(0., 0., wide, 130.);
        words(p, "갈아타는 곳", [wide / 2., 66.], 56., 320., Align::Center, "#ffffff");
        for (i, (text, color)) in [("9호선", "#a5814f"), ("공항철도", "#1b8fd6"), ("5호선", "#8a55b5")].into_iter().enumerate() {
            let y = 200. + i as f64 * 290.;
            p.set_fill_style(css(color));
            p.fill_rect(30., y, 300., 96.);
            words(p, text, [wide / 2., y + 50.], 58., 270., Align::Center, "#ffffff");
            // Down the steps for the first two, along the hall for the third.
            words(p, ["타는 곳 아래층", "타는 곳 아래층", "방화 방면 경사로"][i], [wide / 2., y + 160.], 40., 310., Align::Center, "#2b2d30");
        }
    });
    for o in [-1., 1.] {
        picture(w, art, [east + o * 0.134, u], [o, 0.], UP + 1.14, [0.58, 1.93]);
    }
}

/// Print of a banner on a stand: yellow or white, as beside the gates at 31365.
fn banner(w: &Way, kind: usize) -> Mat {
    printed(w, &format!("gimpo-banner-{kind}"), [360., 1080.], 0.85, |g, wide, high| {
        g.set_fill_style(css(if kind == 0 { "#f2f0ea" } else { "#f0b91d" }));
        g.fill_rect(0., 0., wide, high);
        let ink = if kind == 0 { "#a3322c" } else { "#2a2723" };
        for (i, text) in if kind == 0 { ["갈아타는", "곳이", "바뀝니다"] } else { ["걸어서", "오르내려", "주세요"] }.into_iter().enumerate() {
            words(g, text, [wide / 2., 130. + i as f64 * 92.], 74., 320., Align::Center, ink);
        }
        for (i, (text, color)) in [("5호선", "#8a55b5"), ("9호선", "#a5814f"), ("공항철도", "#1b8fd6"), ("서해선", "#5f9f45")].into_iter().enumerate() {
            let y = 470. + i as f64 * 118.;
            g.set_fill_style(css(color));
            g.begin_path();
            g.round_rect(40., y - 42., 280., 84., 40.);
            g.fill();
            words(g, text, [wide / 2., y], 48., 240., Align::Center, "#ffffff");
        }
        words(g, "문의 고객센터", [wide / 2., 1000.], 32., 300., Align::Center, ink);
    })
}

/// The way from Line 5 to the other lines goes on to the left: 53920.
fn turning(p: &Pen, w: f64, h: f64) {
    p.set_fill_style(css("#343b44"));
    p.fill_rect(0., 0., w, h);
    p.set_stroke_style(css("#ffffff"));
    p.set_line_width(16.);
    p.begin_path();
    for (i, (x, y)) in [(300., 74.), (130., 74.), (178., 30.), (130., 74.), (178., 118.)].into_iter().enumerate() {
        if i == 0 || i == 2 { p.move_to(x, y) } else { p.line_to(x, y) }
    }
    p.stroke();
    let named = |who, color| (operators::ko(who), operators::en(who), color);
    let rows = [named(Operator::Nine, "#a58b69"), named(Operator::Airport, "#287cb9"), named(Operator::Gimpo, "#9a7147"), ("서해선", "Seohae Line", "#739947")];
    let tall = (h - 150.) / 4.;
    for (i, (ko, en, color)) in rows.into_iter().enumerate() {
        let y = 150. + i as f64 * tall;
        p.set_fill_style(css(color));
        p.fill_rect(0., y, w, tall - 4.);
        words(p, ko, [34., y + tall * 0.4], 54., w - 60., Align::Left, "#ffffff");
        words(p, en, [34., y + tall * 0.75], 27., w - 60., Align::Left, "#ffffff");
    }
}
/// Frames, long windows and a list of the floors on the lifts of B2.
pub fn lift_fronts(w: &Way) {
    let head = printed(w, "gimpo-lift-head", [1136., 200.], 0.9, |p, wide, high| {
        p.set_fill_style(css("#23262b"));
        p.fill_rect(0., 0., wide, high);
        words(p, "승강기", [wide * 0.28, high / 2.], 104., 420., Align::Center, "#ffffff");
        words(p, "타는 곳 B3 · B4", [wide * 0.72, high * 0.36], 62., 560., Align::Center, "#ffffff");
        words(p, "나가는 곳 B1", [wide * 0.72, high * 0.76], 50., 560., Align::Center, "#f3c21b");
    });
    let here = printed(w, "gimpo-lift-floor", [370., 370.], 0.9, |p, wide, high| {
        p.set_fill_style(css("#2b5f8f"));
        p.fill_rect(0., 0., wide, high);
        words(p, "B2", [wide / 2., high / 2.], 210., 320., Align::Center, "#ffffff");
    });
    let list = printed(w, "gimpo-lift-list", [500., 630.], 0.9, |p, wide, high| {
        p.set_fill_style(css("#eeefeb"));
        p.fill_rect(0., 0., wide, high);
        let rows = [("B1", "나가는 곳"), ("B2", "대합실 · 5호선"), ("B3", "서울역 · 중앙보훈병원"), ("B4", "인천공항 · 개화")];
        for (i, (floor, text)) in rows.into_iter().enumerate() {
            let y = 84. + i as f64 * 154.;
            words(p, floor, [28., y], 78., 110., Align::Left, "#2b5f8f");
            words(p, text, [150., y], 44., 330., Align::Left, "#2b2d30");
            p.set_fill_style(css("#b9bdbd"));
            p.fill_rect(24., y + 74., wide - 48., 3.);
        }
    });
    let part = |kind| Fitting::Equipment(kind);
    for (shaft, s) in [(8.14, -1.), (13.11, 1.)] {
        for east in [-57.55, -54.95] {
            fit(w, [east, shaft], [0., s], UP, part(Equipment::LiftTrim), &[head]);
            for o in [-0.23, 0.23] {
                fit(w, [east + o, shaft + s * 0.09], [0., s], UP + 0.53, part(Equipment::LiftWindow), &[]);
            }
        }
        fit(w, [-56.25, shaft + s * 0.05], [0., s], UP + 1.21, part(Equipment::LiftDirectory), &[here, list]);
    }
}

/// The pier in the mouth of Line 5 from its platform, whose face is at `east`
/// and looks along `s`: 29520.
pub fn mouth(w: &Way, [east, back]: [f64; 2], [from, to]: [f64; 2], s: f64, posts: [[f64; 2]; 2]) {
    let p = w.0;
    let mid = (from + to) / 2.;
    let y = [RISE, TOP + 0.2];
    let skin = [js::min(east, east + s * 0.02), js::max(east, east + s * 0.02)];
    p.block(Mat::PAINT, skin, w.from_mid(mid), to - from, [RISE + 0.15, y[1]], BLUE);
    p.block(Mat::PAINT, [skin[0] - 0.004, skin[1] + 0.004], w.from_mid(mid), to - from + 0.01, [RISE + 2.12, RISE + 2.3], BAND);
    let board = printed(w, "gimpo-five-pier", [440., 940.], 1., pier);
    picture(w, board, [east + s * 0.03, mid], [s, 0.], RISE + 1.28, [0.72, 1.54]);
    for (u, o) in [(from, -1.), (to, 1.)] {
        guard(w, [east + s * 0.02, u], [s, o], RISE);
        // Doors against fire stand open against both sides of the pier.
        let run = [js::min(east - s * 0.25, back), js::max(east - s * 0.25, back)];
        p.block(Mat::STEEL, run, w.from_mid(u + o * 0.03), 0.06, [RISE + 0.02, RISE + 2.45], 0x8b9194);
    }
    for [e, u] in posts {
        p.block(Mat::STEEL, [e - 0.2, e + 0.2], w.from_mid(u), 0.22, [RISE, RISE + 2.6], 0x6d7477);
    }
}
pub const BLUE: u32 = 0x9ccbd4;
pub const BAND: u32 = 0x7d4f9c;
/// Black for those who change, yellow for the way out.
fn pier(p: &Pen, w: f64, h: f64) {
    let split = h * 0.68;
    p.set_fill_style(css("#23262b"));
    p.fill_rect(0., 0., w, split);
    p.set_fill_style(css("#f0bf2a"));
    p.fill_rect(0., split, w, h - split);
    words(p, "갈아타는 곳", [30., 72.], 56., 290., Align::Left, "#ffffff");
    words(p, "Transfer", [30., 128.], 30., 290., Align::Left, "#ffffff");
    let arrow = |x: f64, y: f64, turn: f64, ink: &str| {
        p.save();
        p.translate(x, y);
        p.rotate(turn);
        p.set_stroke_style(css(ink));
        p.set_line_width(10.);
        p.begin_path();
        for (i, (x, y)) in [(0., 40.), (0., -38.), (-30., -8.), (0., -38.), (30., -8.)].into_iter().enumerate() {
            if i == 0 || i == 2 { p.move_to(x, y) } else { p.line_to(x, y) }
        }
        p.stroke();
        p.restore();
    };
    arrow(378., 92., 0., "#ffffff");
    let rows = [("공항", "#1b8fd6", "서울역 · 인천국제공항"), ("9", "#a5814f", "개화 · 중앙보훈병원"), (operators::badge(Operator::Gimpo), "#a07a52", "사우 · 양촌"), ("서해", "#5f9f45", "일산 · 원시")];
    for (i, (line, color, ends)) in rows.into_iter().enumerate() {
        let y = 222. + i as f64 * 112.;
        words(p, ends, [30., y], 34., 290., Align::Left, "#ffffff");
        p.set_fill_style(css(color));
        p.begin_path();
        p.arc(378., y, 40., 0., js::PI * 2.);
        p.fill();
        words(p, line, [378., y + 2.], if line == "9" { 54. } else { 30. }, 70., Align::Center, "#ffffff");
    }
    words(p, "나가는 곳", [30., split + 96.], 60., 290., Align::Left, "#23262b");
    words(p, "Exit", [30., split + 164.], 36., 290., Align::Left, "#23262b");
    arrow(372., split + 112., js::PI / 2., "#23262b");
}

/// Piers between the two tracks, 5 m apart.
const PIERS: [[f64; 2]; 8] =
    [[-134.1, -23.2], [-132.73, -18.3], [-131.3, -13.45], [-129.9, -8.67], [-128.4, -3.9], [-126.7, 0.9], [-125.1, 5.6], [-123.4, 10.4]];
const BED: f64 = RISE - 1.52;
const RAILS: f64 = RISE - 1.13;
const VAULT: f64 = RISE + 3.9;

/// Two tracks between the edges of the platforms, `west` and `east` of them at
/// each place `across`. The model ends where the plan does.
pub fn tracks(w: &Way, across: &[f64], west: &dyn Fn(f64) -> f64, east: &dyn Fn(f64) -> f64) {
    let ends = [across[0], across[across.len() - 1]];
    for pair in across.windows(2) {
        let [a, z] = [pair[0], pair[1]];
        let corners = [[west(a), a], [west(z), z], [east(z), z], [east(a), a]];
        w.sheet(Mat::CEMENT, corners, BED, 0x5a5a56, 3.);
        w.sheet(Mat::CEMENT, corners, VAULT, 0x6c6d69, 3.);
        for (edge, s) in [(west, 1.), (east, -1.)] {
            let at = |u: f64, t: f64| [edge(u) + s * t, u];
            // Under the edge of the platform, and over its doors.
            w.beam(Mat::CEMENT, at(a, -0.1), at(z, -0.1), 0.2, [BED, RISE - 0.05], 0x77776f);
            w.beam(Mat::CEMENT, at(a, -0.1), at(z, -0.1), 0.2, [TOP + 0.23, VAULT], 0x74746f);
            w.beam(Mat::STEEL, at(a, 0.02), at(z, 0.02), 0.05, [RISE - 0.12, RISE], 0x8d9295);
            // Cables along the wall.
            for y in [0.5, 0.66] {
                w.beam(Mat::RUBBER, at(a, 0.04), at(z, 0.04), 0.05, [BED + y, BED + y + 0.05], 0x1d1e20);
            }
        }
        let mid = |u: f64| [(west(u) + east(u)) / 2., u];
        w.beam(Mat::CEMENT, mid(a), mid(z), 0.5, [VAULT - 0.45, VAULT], 0x74756f);
    }
    // Points on the middle line of a track, `t` metres to its right.
    let lines = [(west, 1.), (east, -1.)].map(|(edge, s)| {
        move |u: f64, t: f64| {
            let slope = (edge(u + 0.05) - edge(u - 0.05)) / 0.1;
            let r = slope.hypot(1.);
            [edge(u) + s * 1.65 * r + t / r, u - t * slope / r]
        }
    });
    let inner = [ends[0] + 0.1, ends[1] - 0.1];
    for line in &lines {
        for u in js::upto(inner[0] + 0.5, inner[1] - 0.5, 0.62) {
            w.beam(Mat::SLEEPER, line(u, -1.2), line(u, 1.2), 0.25, [BED, RAILS - 0.16], 0x86847c);
        }
        let n = 24.;
        for i in js::range(0., n) {
            let [a, z] = [i, i + 1.].map(|k| inner[0] + (inner[1] - inner[0]) * k / n);
            for t in [-0.755, 0.755] {
                w.beam(Mat::RAIL_WEB, line(a, t), line(z, t), 0.12, [RAILS - 0.17, RAILS - 0.14], 0x55432f);
                w.beam(Mat::RAIL_WEB, line(a, t), line(z, t), 0.03, [RAILS - 0.14, RAILS - 0.03], 0x5e4a38);
                w.beam(Mat::STEEL, line(a, t), line(z, t), 0.068, [RAILS - 0.03, RAILS], 0xaeb1b2);
            }
            // The rigid bar over the train.
            w.beam(Mat::STEEL, line(a, 0.), line(z, 0.), 0.08, [VAULT - 0.52, VAULT - 0.42], 0xa7abac);
        }
        for u in js::upto(inner[0] + 2., inner[1], 5.) {
            w.beam(Mat::STEEL, line(u, -0.3), line(u, 0.3), 0.05, [VAULT - 0.42, VAULT - 0.36], 0x888d8f);
            for t in [-0.27, 0.27] {
                w.beam(Mat::STEEL, line(u, t - 0.02), line(u, t + 0.02), 0.04, [VAULT - 0.36, VAULT], 0x888d8f);
            }
        }
    }
    for [e, u] in PIERS {
        let lean = (west(u + 0.8) + east(u + 0.8) - west(u - 0.8) - east(u - 0.8)) / 4.;
        w.beam(Mat::CEMENT, [e - lean, u - 0.8], [e + lean, u + 0.8], 0.42, [BED, VAULT], 0x8b8b85);
    }
    for u in ends {
        w.beam(Mat::RUBBER, [west(u) - 0.3, u], [east(u) + 0.3, u], 0.06, [BED, VAULT], 0x0b0d0f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_second_gates_stand_between_the_column_and_the_wall() {
        let row = super::super::gimpo_ways::SECOND;
        let half = super::super::gimpo_hall::GATE_HALF;
        // The foot of the column, and the wall with its plates.
        assert!(row[0] - half > 11.75 + 0.74 && row[5] + half < 17.8 - 0.026);
        // The strip for the blind runs through the last lane.
        assert!(row[4] + half < 16.75 && row[5] - half > 17.05);
    }
    #[test]
    fn a_train_fits_under_the_bar_and_beside_the_piers() {
        assert!(VAULT - 0.52 - RAILS > 4.4);
        assert!(RAILS - BED > 0.3);
        // Along one row, about 5 m apart.
        for pair in PIERS.windows(2) {
            let step = (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]);
            assert!((4.7..5.3).contains(&step), "{step}");
        }
    }
}

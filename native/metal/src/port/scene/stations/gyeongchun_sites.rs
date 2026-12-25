//! What sets the ticket halls of the Gyeongchun and Gyeonggang lines apart
//! once their plan and paint are right: office windows, shop fronts, coloured
//! wall panels, murals and boards. Shapes and colours are read off the
//! photographs named at each piece. Places along the walls and sizes are
//! estimates, and the pictures are our own.
use super::globe_lamp::BALL;
use super::landing::{HEAD, Landing, paving};
use super::line2_halls::Upper;
use super::nine_desk::sign;
use crate::canvas::{Pen, css};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, rect, write};
use crate::scene::geometry::*;
use crate::scene::platform_finish::GLOSS_PAVING;

const BLUE: &str = "#2857a8";
const FRAME: u32 = 0xaab0b2;
const LIME: u32 = 0x9ccb3b;
const TEAL: u32 = 0x3f9aa6;
const RUST: u32 = 0xa8482a;
const ORANGE: u32 = 0xe39a35;

/// A stretch of wall round the distance `d`. `s` points from its face at `x`
/// into the room, `y` is the floor.
#[derive(Clone, Copy)]
struct Site<'a> {
    b: &'a Batch,
    d: f64,
    x: f64,
    s: f64,
    y: f64,
}
impl Site<'_> {
    /// Middle along the wall and up it, then length, height and depth, from
    /// the wall outwards.
    fn block(&self, key: Mat, [u, h]: [f64; 2], [l, tall, deep]: [f64; 3], color: u32) {
        self.block_at(key, [u, h, deep / 2.], [l, tall, deep], color);
    }
    /// The third place is the distance of its middle from the wall.
    fn block_at(&self, key: Mat, [u, h, o]: [f64; 3], [l, tall, deep]: [f64; 3], color: u32) {
        self.b.box_(key, self.d + u, self.x + self.s * o, self.y + h, deep, tall, l, color);
    }
    /// A print that faces the room, `o` off the wall.
    fn sheet(&self, key: Mat, [u, h, o]: [f64; 3], [l, tall]: [f64; 2]) {
        self.b.face(key, self.d + u, self.x + self.s * o, self.y + h, l, tall, self.s * HALF, WHITE, 0.);
    }
}

/// The ticket hall, after everything the lines share. `ends` are the two ends
/// of the row of gates, `machines` the number of ticket machines.
pub fn hall(b: &Batch, id: &str, upper: &Upper, ends: [f64; 2], machines: f64) {
    if WEB_LOOK {
        return;
    }
    let line = &*b.course.line.code;
    let (kf, kh) = (line.starts_with("Kf"), line.starts_with("Kh"));
    if !kf && !kh {
        return;
    }
    let &Hall { y, a, z, gate, left, right, .. } = upper.hall;
    // A place on the left (0) or right (1) wall, `u` metres outside the gates,
    // unless a shop is let into the wall there.
    let site = |side: usize, u: f64, half: f64| {
        let (x, s) = if side == 0 { (left, 1.) } else { (right, -1.) };
        (upper.bare)(gate + u, half, side).then_some(Site { b, d: gate + u, x, s, y })
    };
    if kh {
        monitors(b, id, upper, ends);
        gyeonggang(b, id, upper, &site, machines);
        return;
    }
    // Two machines end 4.4 m from the gates. The office is next to them.
    let office = site(0, 5.9, 1.15).filter(|_| machines < 3.);
    let free = site(1, 3.3, 1.65);
    match id {
        // 40241.
        "P122" => {
            if let Some(w) = site(0, 5.45, 0.85) {
                office_doors(&w);
            }
        }
        "P123" => {
            // A pinkish course of stone at the height of the hand (31990, 38411).
            for (x, s) in [(left, 1.), (right, -1.)] {
                b.sweep(Mat::BASE, a, z, &[P(x + s * 0.005, y + 1.), P(x + s * 0.005, y + 1.2)], 0xc9b6aa, 1., 3.2);
            }
            if let Some(w) = free {
                navy_doors(&w);
            }
        }
        // 37271, and one in a corner at Gulbongsan.
        "P127" | "P135" => {
            if let Some(w) = free {
                vending(&w);
            }
        }
        "P130" => {
            if let Some(w) = free {
                shop(&w);
            }
        }
        "P131" => {
            if let Some(w) = site(0, 5.6, 1.15) {
                window(&w, false);
            }
            if let Some(w) = site(0, 1.35, 0.3) {
                clock(&w);
            }
            if let Some(w) = site(1, 3.4, 1.75) {
                painted_panels(&w);
            }
        }
        "P132" => {
            if let Some(w) = office {
                window(&w, false);
            }
            if let Some(w) = free {
                nursery(&w);
            }
        }
        // 37234, 37235; 37614; 37606.
        "P133" | "P136" | "P137" | "P138" => {
            if let Some(w) = office {
                window(&w, id == "P133");
            }
            if id == "P137" {
                carpets(b, upper.hall, ends);
                if let Some(w) = site(0, -4.4, 1.7) {
                    film(&w);
                }
            }
            if id == "P138"
                && let Some(w) = free
            {
                vending(&w);
            }
        }
        _ => {}
    }
}

// ---- Gyeongchun Line ----

/// Blue board over a door or window.
fn head(w: &Site, [u, h]: [f64; 2], l: f64, ko: &str, en: &str) {
    let tall = l / 5.;
    let key = sign(w.b, &format!("Gyeongchun head {ko}"), 640., 128., 1.05, |p| {
        rect(p, BLUE, 0., 0., 640., 128.);
        write(p, ko, 320., 48., 58., 590., "#fff", 700);
        write(p, en, 320., 100., 30., 560., "#fff", 500);
    });
    w.block(Mat::PAINT, [u, h], [l + 0.04, tall + 0.04, 0.09], 0x2857a8);
    w.sheet(key, [u, h, 0.094], [l, tall]);
}
/// The counter of the station office: a lit window over a black sill (37261,
/// 23672), at Sangcheon with three flower pots (37234).
fn window(w: &Site, pots: bool) {
    let key = sign(w.b, "Gyeongchun office window", 512., 288., 1.05, |p| {
        rect(p, "#b9c4c1", 0., 0., 512., 288.);
        rect(p, "#dfe6e2", 0., 0., 512., 62.);
        for i in 0..3 {
            rect(p, "#fbfdfc", 30. + f64::from(i) * 166., 20., 110., 12.);
        }
        rect(p, "#8f9a98", 20., 96., 120., 192.);
        rect(p, "#a7b1ae", 158., 126., 90., 162.);
        // Frosted sheet with coloured squares.
        rect(p, "#d5e6ec", 268., 40., 226., 248.);
        for (i, c) in ["#d98aa5", "#5f8fc4", "#e3b14a", "#6fae7c", "#8a7fb8", "#d8785a"].into_iter().enumerate() {
            rect(p, c, 288. + (i % 3) as f64 * 64., 64. + (i / 3) as f64 * 64., 44., 44.);
        }
        rect(p, "#5f8fc4", 288., 212., 172., 12.);
        rect(p, "#8fa9bd", 288., 238., 130., 10.);
    });
    w.block(Mat::STEEL, [0., 1.53], [2.06, 1.16, 0.04], FRAME);
    w.sheet(key, [0., 1.53, 0.045], [1.96, 1.06]);
    w.block(Mat::RUBBER, [0., 0.92], [2.2, 0.1, 0.3], 0x202224);
    head(w, [0., 2.34], 1.4, "역무실", "Station Office");
    if pots {
        for k in [-0.7, -0.35, 0.] {
            w.block_at(Mat::PAINT, [k, 1.05, 0.17], [0.17, 0.16, 0.17], 0xa85c3c);
            w.b.place(&BALL, Mat::PAINT, w.d + k, w.x + w.s * 0.17, w.y + 1.23, 0.26, 0.26, 0.26, 0x4c7a3a);
        }
    }
}
/// Two frosted leaves in a steel frame (40241).
fn office_doors(w: &Site) {
    w.block(Mat::STEEL, [0., 1.08], [1.6, 2.16, 0.05], FRAME);
    for u in [-0.38, 0.38] {
        w.block(Mat::PAINT, [u, 1.07], [0.7, 2.02, 0.06], 0xd3dcda);
        w.block(Mat::PAINT, [u, 1.02], [0.7, 0.05, 0.064], 0x4a76b8);
        w.block(Mat::STEEL, [u * 0.24, 1.05], [0.03, 0.5, 0.11], 0xd6dadb);
    }
    head(w, [0., 2.36], 1.5, "고객지원실", "Information");
}
/// Dark blue panels and double doors in a steel frame (38410, 18901).
fn navy_doors(w: &Site) {
    const NAVY: u32 = 0x262a63;
    w.block(Mat::STEEL, [0., 1.4], [3.2, 2.8, 0.04], FRAME);
    for (u, l) in [(-1.18, 0.7), (-0.4, 0.74), (0.38, 0.74), (1.17, 0.72)] {
        // Two panels one over the other, except in the leaves.
        let leaf = l > 0.73;
        w.block(Mat::PAINT, [u, if leaf { 1.08 } else { 0.62 }], [l, if leaf { 2.04 } else { 1.12 }, 0.055], NAVY);
        if !leaf {
            w.block(Mat::PAINT, [u, 1.68], [l, 0.84, 0.055], NAVY);
        }
        w.block(Mat::GLASS, [u, 2.46], [l, 0.56, 0.055], 0x6f8790);
    }
    for u in [-0.08, 0.06] {
        w.block(Mat::STEEL, [u, 1.1], [0.03, 0.42, 0.11], 0xd6dadb);
    }
}
/// A kiosk under a slate head, without a name (35335).
fn shop(w: &Site) {
    let key = sign(w.b, "Gyeongchun kiosk", 768., 512., 1.05, |p| {
        rect(p, "#4a4b4e", 0., 0., 768., 512.);
        rect(p, "#e9dcc2", 14., 14., 460., 484.);
        rect(p, "#fff7e3", 14., 14., 460., 34.);
        const GOODS: [&str; 6] = ["#b5473a", "#d9a63c", "#4f86a8", "#5f9a5b", "#e8e4da", "#8a5a86"];
        for row in 0..4 {
            let y = 78. + f64::from(row) * 72.;
            rect(p, "#8b7a62", 30., y + 50., 428., 8.);
            for k in 0..17 {
                rect(p, GOODS[(k * 5 + row as usize * 2) % 6], 34. + k as f64 * 25., y + (k % 3) as f64 * 6., 19., 50. - (k % 3) as f64 * 6.);
            }
        }
        rect(p, "#b7653a", 14., 372., 460., 126.);
        rect(p, "#7d8a8c", 490., 14., 126., 484.);
        rect(p, "#c9652f", 632., 14., 122., 484.);
        rect(p, "#f0e6d2", 648., 60., 90., 130.);
        rect(p, "#f0e6d2", 648., 220., 90., 90.);
    });
    w.block(Mat::PAINT, [0., 1.08], [3.2, 2.16, 0.05], 0x4a4b4e);
    w.sheet(key, [0., 1.08, 0.055], [3.1, 2.07]);
    let board = sign(w.b, "Gyeongchun kiosk head", 1024., 128., 1., |p| {
        rect(p, "#4d4e52", 0., 0., 1024., 128.);
        write(p, "매점", 512., 68., 74., 400., "#f2efe8", 700);
    });
    w.block(Mat::PAINT, [0., 2.38], [3.3, 0.42, 0.22], 0x4d4e52);
    w.sheet(board, [0., 2.38, 0.224], [3.2, 0.4]);
}
/// White dial in a black rim (19385, 26906). Above the gates there is no
/// room under the lower ceiling of the model.
fn clock(w: &Site) {
    let key = sign(w.b, "Gyeongchun clock", 256., 256., 1., |p| {
        rect(p, "#1c1e20", 0., 0., 256., 256.);
        p.set_fill_style(css("#f3f4f2"));
        p.begin_path();
        p.arc(128., 128., 112., 0., PI * 2.);
        p.fill();
        for i in 0..12 {
            let t = f64::from(i) * PI / 6.;
            stroke(p, "#1c1e20", 7., [128. + 88. * js::sin(t), 128. - 88. * js::cos(t)], [128. + 102. * js::sin(t), 128. - 102. * js::cos(t)]);
        }
        stroke(p, "#1c1e20", 11., [128., 128.], [92., 92.]);
        stroke(p, "#1c1e20", 7., [128., 128.], [158., 54.]);
    });
    w.block(Mat::RUBBER, [0., 2.3], [0.5, 0.5, 0.06], 0x1c1e20);
    w.sheet(key, [0., 2.3, 0.065], [0.5, 0.5]);
}
fn stroke(p: &Pen, color: &str, wide: f64, from: [f64; 2], to: [f64; 2]) {
    p.set_stroke_style(css(color));
    p.set_line_width(wide);
    p.begin_path();
    p.move_to(from[0], from[1]);
    p.line_to(to[0], to[1]);
    p.stroke();
}
fn shape(p: &Pen, color: &str, points: &[[f64; 2]]) {
    p.set_fill_style(css(color));
    p.begin_path();
    for (i, &[x, y]) in points.iter().enumerate() {
        if i == 0 { p.move_to(x, y) } else { p.line_to(x, y) }
    }
    p.fill();
}
/// Four bright pictures in a row (29621, 37262). Hills, a train of blocks, a
/// river and a sun of our own.
fn painted_panels(w: &Site) {
    let key = sign(w.b, "Daeseongni panels", 1360., 480., 1., |p| {
        for (i, sky) in ["#7fc4dd", "#f2c14e", "#9ed3b4", "#e88f6a"].into_iter().enumerate() {
            let x = i as f64 * 340.;
            rect(p, "#e9e7e0", x, 0., 340., 480.);
            rect(p, sky, x + 10., 10., 320., 460.);
            shape(p, "#4f9a5e", &[[x + 10., 470.], [x + 10., 300.], [x + 120., 190. + i as f64 * 22.], [x + 230., 310.], [x + 330., 240.], [x + 330., 470.]]);
            shape(p, "#2f7f8f", &[[x + 10., 470.], [x + 10., 400.], [x + 180., 350.], [x + 330., 410.], [x + 330., 470.]]);
            p.set_fill_style(css(if i % 2 == 0 { "#f7e27a" } else { "#fbf6ea" }));
            p.begin_path();
            p.arc(x + 90. + i as f64 * 48., 100., 40., 0., PI * 2.);
            p.fill();
        }
        for k in 0..5 {
            rect(p, "#d8483f", 366. + f64::from(k) * 58., 330., 50., 40.);
            rect(p, "#f4f1e6", 374. + f64::from(k) * 58., 338., 34., 16.);
        }
    });
    w.block(Mat::PAINT, [0., 1.55], [3.4, 1.2, 0.03], 0xd9d7d0);
    w.sheet(key, [0., 1.55, 0.034], [3.4, 1.2]);
}
/// Door of the nursing room in a yellow panel (207, 37247).
fn nursery(w: &Site) {
    w.block(Mat::PAINT, [0., 1.4], [2.6, 2.54, 0.02], 0xe5b93e);
    w.block(Mat::STEEL, [0.5, 1.06], [1.04, 2.12, 0.04], FRAME);
    w.block(Mat::PAINT, [0.5, 1.05], [0.94, 2.02, 0.05], 0xf1efe8);
    w.block(Mat::STEEL, [0.14, 1.02], [0.12, 0.03, 0.1], 0xc9cdce);
    head(w, [0.5, 2.36], 1.1, "수유실", "Nursery");
}
/// Two drinks machines without a maker's mark (37271, 37598).
fn vending(w: &Site) {
    const CANS: [u32; 6] = [0xb03b32, 0x2f6e9c, 0xd6b13c, 0x3b8a57, 0xe3e3de, 0x7a4a33];
    for (i, u) in [-0.5, 0.5].into_iter().enumerate() {
        w.block_at(Mat::PAINT, [u, 0.96, 0.4], [0.95, 1.8, 0.74], 0xdfe1e0);
        w.block_at(Mat::BASE, [u, 0.03, 0.38], [0.9, 0.06, 0.66], 0x26282a);
        w.block_at(Mat::RUBBER, [u, 1.32, 0.776], [0.8, 0.92, 0.012], 0x1b2126);
        for row in 0..3 {
            let h = 0.94 + f64::from(row) * 0.3;
            w.block_at(Mat::LIGHT, [u, h, 0.784], [0.78, 0.018, 0.012], 0xe8edf0);
            for k in 0..6 {
                let can = CANS[(k * 2 + row as usize * 3 + i) % 6];
                w.block_at(Mat::PAINT, [u + (k as f64 - 2.5) * 0.125, h + 0.11, 0.786], [0.07, 0.17, 0.012], can);
            }
        }
        w.block_at(Mat::STEEL, [u + 0.28, 0.7, 0.778], [0.2, 0.24, 0.014], 0x9a9fa3);
        w.block_at(Mat::RUBBER, [u - 0.12, 0.38, 0.778], [0.5, 0.2, 0.014], 0x1b1d1f);
    }
    w.b.face(Mat::SHADOW, w.d, w.x + w.s * 0.5, w.y + 0.018, 1.7, 2.4, 0., WHITE, -HALF);
}
/// Inside the gates of Gangchon red carpets lie beside the tactile paths, with
/// green mats at their ends and wooden benches between them (34922, 31626,
/// 52858).
fn carpets(b: &Batch, hall: &Hall, [x0, x1]: [f64; 2]) {
    let &Hall { y, a, gate, .. } = hall;
    const HALF_WIDE: f64 = 0.6;
    // Beside the tactile path, and behind the second door of the glass wall.
    let lane = x1 - 0.68;
    let (near, far) = (lane - 0.3 - HALF_WIDE, x0 + 1.25);
    let two = near - far > 2. * HALF_WIDE + 1.;
    let lay = |[u, v]: [f64; 2], x: f64, color: u32| {
        b.sweep(Mat::BASE, u, v, &[P(x - HALF_WIDE, y + 0.009), P(x + HALF_WIDE, y + 0.009)], color, 1., 3.2);
    };
    // The way across from the doors ends 2.7 m from the back wall.
    let (from, to) = (a + 3.8, gate - 3.2);
    if to - from < 1. {
        return;
    }
    for x in if two { vec![near, far] } else { vec![near] } {
        lay([from, to], x, 0x9c2f31);
        for k in [0., 0.44] {
            lay([a + 2.9 + k, a + 3.2 + k], x, 0x2f7a45);
        }
    }
    if !two || near - far < 2. * HALF_WIDE + 1.3 {
        return;
    }
    let x = (near + far) / 2.;
    let n = js::floor((to - from) / 2.1);
    for i in js::range(0., n) {
        let d = from + (to - from) * (i + 0.5) / n;
        b.box_(Mat::PAINT, d, x, y + 0.43, 0.42, 0.06, 1.6, 0xa9683a);
        for k in [-0.55, 0.55] {
            b.box_(Mat::STEEL, d + k, x, y + 0.2, 0.34, 0.4, 0.12, 0x8f9597);
        }
    }
}
/// A tilted strip of film with pictures of water and hills (53961).
fn film(w: &Site) {
    let key = sign(w.b, "Gangchon film", 960., 640., 1., |p| {
        rect(p, "#c5c4be", 0., 0., 960., 640.);
        // Edges of the strip across the sheet.
        let top = |x: f64| 150. - x * 0.14;
        let low = |x: f64| 610. - x * 0.14;
        shape(p, "#7d8184", &[[0., top(0.)], [960., top(960.)], [960., low(960.)], [0., low(0.)]]);
        for i in 0..16 {
            let x = 16. + f64::from(i) * 60.;
            for y in [top(x) + 18., low(x) - 42.] {
                shape(p, "#f1f1ec", &[[x, y], [x + 26., y - 3.6], [x + 26., y + 20.], [x, y + 23.6]]);
            }
        }
        for (i, [sky, hill, water]) in [["#8fbcd0", "#3f6a55", "#2f6f8a"], ["#b9d3dc", "#5b7f4a", "#4a8ea6"], ["#6f9fc0", "#2f5a5a", "#27607f"]].into_iter().enumerate() {
            let (l, r) = (24. + i as f64 * 312., 312. + i as f64 * 312.);
            let y = |x: f64, t: f64| (top(x) + 62.) * (1. - t) + (low(x) - 62.) * t;
            shape(p, sky, &[[l, y(l, 0.)], [r, y(r, 0.)], [r, y(r, 1.)], [l, y(l, 1.)]]);
            shape(p, hill, &[[l, y(l, 0.55)], [l + 90., y(l, 0.28)], [l + 170., y(l, 0.5)], [r - 40., y(r, 0.3)], [r, y(r, 0.45)], [r, y(r, 0.7)], [l, y(l, 0.7)]]);
            shape(p, water, &[[l, y(l, 0.66)], [r, y(r, 0.66)], [r, y(r, 1.)], [l, y(l, 1.)]]);
        }
    });
    w.sheet(key, [0., 1.5, 0.012], [3.2, 2.13]);
}

/// The passage over the tracks at Cheonmasan: dark slabs in polished stone,
/// slanted struts between the windows and a double rail along both sides
/// (38870). `middles` are those of the windows.
pub fn passage(b: &Batch, room: &Landing, middles: &[f64]) {
    if WEB_LOOK {
        return;
    }
    let ([a, z], [left, right], y) = (room.d, room.x, room.floor);
    let holes = room.holes();
    // Whether the floor is whole there and nobody comes up the stairs.
    let whole = |[u, v]: [f64; 2], [l, r]: [f64; 2]| {
        v < room.open[0] - 0.1 || u > room.open[1] + 0.1 || holes.iter().all(|h| r < h[0] - 0.15 || l > h[1] + 0.15)
    };
    let slab = |u: f64, v: f64, l: f64, r: f64| {
        if whole([u, v], [l, r]) {
            paving(b, [u, v], [l, r], y + 0.005, 0x3a3b3e);
        }
    };
    for (i, x) in js::upto(left + 1.2, right - 1.2, 2.4).enumerate() {
        let d = a + (z - a) * if i % 2 == 0 { 0.32 } else { 0.6 };
        slab(d, d + 1.8, x - 0.3, x + 0.3);
    }
    for (d, s) in [(a, 1.), (z, -1.)] {
        for pair in middles.windows(2) {
            let x = (pair[0] + pair[1]) / 2.;
            if whole([d, d], [x - 0.6, x + 0.6]) {
                let at = d + s * 0.12;
                b.rod(Mat::PAINT, b.coord(at, x - 0.42, y), b.coord(at, x + 0.42, y + HEAD), 0.075, 0xc9cfd1, 0.);
            }
        }
        let at = d + s * 0.3;
        let n = js::max(1., js::round((right - left - 1.) / 1.5));
        let pitch = (right - left - 1.) / n;
        for i in js::range(0., n) {
            let (l, r) = (left + 0.5 + i * pitch, left + 0.5 + (i + 1.) * pitch);
            let span = [js::min(d, at), js::max(d, at)];
            if !whole(span, [l, r]) {
                continue;
            }
            for h in [0.68, 0.9] {
                b.rod(Mat::STEEL, b.coord(at, l, y + h), b.coord(at, r, y + h), 0.02, 0xc7c9c5, 0.);
            }
            b.pole(Mat::STEEL, at, l, y + 0.45, 0.02, 0.9, 0x9a9f9f);
        }
    }
}

// ---- Gyeonggang Line ----

/// Two screens beside the board over the gates (667, 19282, 19703, 19711).
fn monitors(b: &Batch, id: &str, upper: &Upper, [x0, x1]: [f64; 2]) {
    const WIDE: f64 = 0.96;
    const TALL: f64 = 0.54;
    let &Hall { y, gate, left, right, .. } = upper.hall;
    let stops = &b.course.stations;
    let far = [stops.first(), stops.last()];
    let own = far.iter().position(|s| s.is_some_and(|s| *s.stop.code == *id));
    let centre = (x0 + x1) / 2.;
    // As wide as the board in between, see `build_hall`.
    let board = js::min(8.8, x1 - x0 + 0.8);
    let (d, h) = (gate + 1.2, y + 2.42);
    for (i, k) in [-1., 1.].into_iter().enumerate() {
        let x = centre + k * (board / 2. + 0.66);
        if x - WIDE / 2. < left + 0.1 || x + WIDE / 2. > right - 0.1 {
            continue;
        }
        // At the end of the line both show the way back.
        let Some(to) = far[if own == Some(i) { 1 - i } else { i }] else { continue };
        let to = to.stop.name.clone();
        let key = sign(b, &format!("Gyeonggang screen {to}"), 512., 288., 1.15, |p| {
            rect(p, "#14122c", 0., 0., 512., 288.);
            rect(p, "#4a35b0", 0., 0., 512., 62.);
            write(p, &format!("{to} 방면"), 150., 33., 42., 270., "#fff", 700);
            for (i, line) in ["열차가 도착할 때에는", "안전선 뒤에서", "기다려 주시기 바랍니다"].into_iter().enumerate() {
                write(p, line, 256., 100. + i as f64 * 52., 36., 480., if i == 1 { "#ffb03a" } else { "#f4f3fb" }, 600);
            }
            for i in 0..4 {
                rect(p, "#8f86d8", 34. + f64::from(i) * 118., 252., 90., 20.);
            }
        });
        b.box_(Mat::RUBBER, d, x, h, WIDE + 0.1, TALL + 0.1, 0.1, 0x17181b);
        b.face(key, d + 0.056, x, h, WIDE, TALL, PI, WHITE, 0.);
        let foot = h + TALL / 2. + 0.05;
        for o in [-0.25, 0.25] {
            b.box_(Mat::RUBBER, d, x + o, (foot + upper.top) / 2., 0.05, js::max(0.02, upper.top - foot), 0.05, 0x2a2c2e);
        }
    }
}
fn gyeonggang<'a>(b: &'a Batch, id: &str, upper: &Upper, site: &dyn Fn(usize, f64, f64) -> Option<Site<'a>>, machines: f64) {
    let &Hall { z, gate, left, right, .. } = upper.hall;
    let high = upper.top - upper.hall.y;
    // The row of machines starts 2.55 m from the gates.
    let run = machines * 0.94;
    if let Some(w) = site(0, 2.55 + run / 2., run / 2. + 0.4) {
        match id {
            // A frame of blue-green panels (19764).
            "K412" => {
                for k in [-1., 1.] {
                    w.block(Mat::PAINT, [k * (run / 2. + 0.17), 1.], [0.3, 2., 0.73], TEAL);
                }
                w.block(Mat::PAINT, [0., 2.02], [run + 0.64, 0.2, 0.73], TEAL);
            }
            // Rust-red panels run on past the machines (19792, 23701).
            "K418" => {
                let end = 7.2 - (2.55 + run / 2.);
                let start = -run / 2. - 0.95;
                w.block(Mat::PAINT, [(start + end) / 2., (0.13 + high) / 2.], [end - start, high - 0.14, 0.016], RUST);
                for h in [0.75, 1.4, 2.05, 2.7] {
                    w.block(Mat::PAINT, [(start + end) / 2., h], [end - start, 0.012, 0.019], 0x7a3018);
                }
            }
            _ => {}
        }
        tickets(&w, js::min(run, 2.3), if id == "K412" { 2.3 } else { 2.09 });
    }
    // Round the door of the staff room, 2.6 m before the wall of the exits.
    let door = z - 2.6 - gate;
    let surround = |color: u32| {
        if let Some(w) = site(1, door, 1.35) {
            for k in [-1.15, 1.15] {
                w.block(Mat::PAINT, [k, high / 2.], [0.42, high - 0.02, 0.04], color);
            }
            w.block(Mat::PAINT, [0., (2.25 + high) / 2.], [1.88, high - 2.27, 0.04], color);
        }
    };
    let strip = |side: usize, u: f64, wide: f64, color: u32| {
        if let Some(w) = site(side, u, wide / 2.) {
            w.block(Mat::PAINT, [0., (0.13 + high) / 2.], [wide, high - 0.14, 0.014], color);
        }
    };
    let free = site(1, 3.25, 1.55);
    match id {
        // 40565.
        "K412" => surround(TEAL),
        "K413" => {
            // Upright green panels on both sides of the gates (19282, 31526).
            for (side, u) in [(0, 1.45), (0, -1.45), (1, -1.35)] {
                strip(side, u, 0.9, LIME);
            }
            // Slats under the ceiling (19282, 29627). The real one is a vault.
            let h = upper.top - 0.005;
            for d in js::upto(gate + 0.8, z - 0.8, 0.36) {
                b.sweep(Mat::PAINT, d, d + 0.08, &[P(left, h), P(right, h)], 0x7f8486, 1., 3.2);
            }
            if let Some(w) = free {
                landscape(&w);
            }
        }
        "K415" => {
            // 40539.
            surround(LIME);
            if let Some(w) = free {
                clay_panels(&w);
            }
            if let Some(w) = site(0, 13.3, 1.1) {
                showcase(&w);
            }
        }
        "K417" => {
            // Orange strips between the panels (19713).
            for (side, u) in [(0, 1.3), (0, 12.6), (0, -1.6), (1, 3.2), (1, -1.3)] {
                strip(side, u, 0.36, ORANGE);
            }
            floor_ring(b, upper);
        }
        "K418" => {
            let middle = 2.55 + run / 2.;
            if let Some(w) = site(0, if machines < 3. { 5.95 } else { middle }, 1.1) {
                departures(&w, machines < 3.);
            }
            for (side, u) in [(0, 13.7), (1, 3.2)] {
                if let Some(w) = site(side, u, 1.6) {
                    staggered(&w, high);
                }
            }
        }
        "K420" => {
            // Dark brown boards round a door with an orange frame (24783, 40474).
            surround(0xc06a3c);
            for (u, half) in [(-1.81, 0.44), (1.92, 0.56)] {
                strip(1, door + u, half * 2., 0x4f3d36);
            }
            if let Some(w) = free {
                motifs(&w);
            }
        }
        _ => {}
    }
}
/// Blue head over the ticket machines (19711, 19792, 19718).
fn tickets(w: &Site, l: f64, h: f64) {
    let key = sign(w.b, "Gyeonggang tickets", 1024., 160., 1.05, |p| {
        rect(p, BLUE, 0., 0., 1024., 160.);
        write(p, "승차권 자동발매기", 540., 62., 74., 720., "#fff", 700);
        write(p, "Ticketing Machine", 540., 126., 38., 600., "#fff", 500);
        rect(p, "#fff", 56., 44., 92., 72.);
        rect(p, BLUE, 68., 74., 68., 10.);
    });
    let tall = l * 160. / 1024.;
    w.block(Mat::PAINT, [0., h], [l + 0.04, tall + 0.03, 0.74], 0x2857a8);
    w.sheet(key, [0., h, 0.745], [l, tall]);
}
/// Wall of coloured tiles beside the gates (19282, 31526): hills, a river and
/// a sun of our own. It hangs outside the gates, where the wall is free.
fn landscape(w: &Site) {
    const N: [f64; 2] = [30., 18.];
    let key = sign(w.b, "Gyeonggi Gwangju tiles", 960., 576., 1., |p| {
        rect(p, "#e8e6de", 0., 0., 960., 576.);
        let rng = random(413.);
        for i in js::range(0., N[0]) {
            for j in js::range(0., N[1]) {
                let hill = 9. + 3. * js::sin(i * 0.42) + 1.4 * js::sin(i * 0.9 + 1.);
                let river = 14.5 + 1.2 * js::sin(i * 0.3 + 2.);
                let sun = (i - 22.) * (i - 22.) + (j - 4.) * (j - 4.) < 9.;
                let two = if sun {
                    ["#f0a92e", "#f3bf45"]
                } else if j > river {
                    ["#2f7fae", "#3b93bf"]
                } else if j > hill {
                    if i % 9. < 4. { ["#7fb241", "#96c04b"] } else { ["#3f8f58", "#4d9f62"] }
                } else {
                    ["#f2d35a", "#a9d4e2"]
                };
                rect(p, two[usize::from(rng.next() < 0.4)], i * 32. + 1., j * 32. + 1., 30., 30.);
            }
        }
    });
    w.block(Mat::STEEL, [0., 1.5], [3.1, 1.9, 0.03], 0x9aa0a2);
    w.sheet(key, [0., 1.5, 0.034], [3., 1.8]);
}
/// Tan panels with drawings of pottery (40544, 46485).
fn clay_panels(w: &Site) {
    let key = sign(w.b, "Gonjiam panels", 1200., 480., 1., |p| {
        rect(p, "#d8bd86", 0., 0., 1200., 480.);
        rect(p, "#e6e4df", 760., 0., 60., 480.);
        // A bowl of rings on the wide panel, two jars on the narrow one.
        for (r, c) in [(150., "#8c5a36"), (128., "#b78354"), (96., "#9c6a41"), (58., "#c79a68"), (24., "#8c5a36")] {
            p.set_fill_style(css(c));
            p.begin_path();
            p.arc(520., 240., r, 0., PI * 2.);
            p.fill();
        }
        for i in 0..7 {
            rect(p, "#a98650", 60., 90. + f64::from(i) * 34., 210. - f64::from(i % 3) * 40., 8.);
        }
        for y in [90., 270.] {
            shape(p, "#7d5233", &[[960., y], [1050., y], [1090., y + 60.], [1040., y + 130.], [970., y + 130.], [920., y + 60.]]);
        }
    });
    w.sheet(key, [0., 1.5, 0.014], [2.9, 1.16]);
}
/// A model of the country under glass on a black base (40544, 46484). The real
/// one is larger and stands in the middle of the room.
fn showcase(w: &Site) {
    w.block_at(Mat::BASE, [0., 0.36, 0.55], [2., 0.72, 0.86], 0x232527);
    w.block_at(Mat::PAINT, [0., 0.74, 0.55], [1.92, 0.05, 0.78], 0xc2a878);
    let rng = random(415.);
    for _ in 0..16 {
        let (u, o, r) = (rng.next() * 1.6 - 0.8, 0.3 + rng.next() * 0.5, 0.1 + rng.next() * 0.12);
        w.b.place(&BALL, Mat::PAINT, w.d + u, w.x + w.s * o, w.y + 0.76, r, r * 0.6, r, if rng.next() < 0.7 { 0x5f7a43 } else { 0x9a8250 });
    }
    w.block_at(Mat::GLASS, [0., 0.94, 0.55], [2., 0.38, 0.86], 0xc9dcdc);
    w.b.face(Mat::SHADOW, w.d, w.x + w.s * 0.55, w.y + 0.018, 1.7, 2.6, 0., WHITE, -HALF);
}
/// A broad dark ring in the floor of the round room (19711, 30658).
fn floor_ring(b: &Batch, upper: &Upper) {
    const R: [f64; 2] = [2.35, 2.85];
    const N: f64 = 48.;
    let &Hall { y, z, gate, left, right, .. } = upper.hall;
    let (d, x) = (gate + 7.4, (left + right) / 2.);
    if d + R[1] > z - 3.6 || right - left < 2. * R[1] + 2. {
        return;
    }
    // Over the inlays, under the tactile path.
    let p = |i: f64, r: f64| b.coord(d + js::sin(i * 2. * PI / N) * r, x + js::cos(i * 2. * PI / N) * r, y + 0.008);
    for i in js::range(0., N) {
        let q = [p(i, R[0]), p(i, R[1]), p(i + 1., R[1]), p(i + 1., R[0])];
        b.quad(GLOSS_PAVING, q[0], q[1], q[2], q[3], 0x45444a, 2.4);
        b.quad(GLOSS_PAVING, q[3], q[2], q[1], q[0], 0x45444a, 2.4);
    }
}
/// The long board of departures (23701, 23702), over the window of the office
/// where there is room for one.
fn departures(w: &Site, office: bool) {
    let key = sign(w.b, "Bubal departures", 1024., 256., 1.1, |p| {
        rect(p, "#0f1a33", 0., 0., 1024., 256.);
        write(p, "열차 운행 안내", 512., 32., 38., 600., "#fff", 700);
        for i in 0..4 {
            rect(p, if i % 2 == 0 { "#1d4f93" } else { "#2a62a8" }, 16., 60. + f64::from(i) * 47., 992., 43.);
        }
        for (x, words) in [(110., "열차"), (330., "행선지"), (560., "출발"), (790., "타는 곳")] {
            write(p, words, x, 82., 26., 160., "#dce8f7", 500);
        }
    });
    w.block(Mat::RUBBER, [0., 2.6], [2.2, 0.58, 0.24], 0x1a1c20);
    w.sheet(key, [0., 2.6, 0.245], [2.1, 0.52]);
    if office {
        let pane = sign(w.b, "Bubal office window", 512., 288., 1.05, |p| {
            rect(p, "#dfe7e0", 0., 0., 512., 288.);
            rect(p, "#f8fbf6", 0., 0., 512., 50.);
            rect(p, "#b8c3bd", 40., 170., 150., 118.);
            rect(p, "#2c3135", 90., 130., 80., 56.);
            for x in [250., 330., 400.] {
                rect(p, "#8fb4d2", x, 190., 54., 70.);
            }
        });
        w.block(Mat::STEEL, [0., 1.52], [1.96, 1.16, 0.04], 0xd3d7d8);
        w.sheet(pane, [0., 1.52, 0.045], [1.88, 1.06]);
        w.block(Mat::PAINT, [0., 0.88], [2.1, 0.14, 0.3], 0xe9e9e6);
    }
}
/// Blocks in grey, orange and cream that step along the upper wall (23700,
/// 46845).
fn staggered(w: &Site, high: f64) {
    const TINTS: [u32; 4] = [0x8d8a86, 0xc9753f, 0xd8c9a6, 0x6f6c6a];
    for k in 0..8 {
        let l = 0.39;
        let u = (k as f64 - 3.5) * l;
        let low = [2., 2.35, 2.12, 2.5][k % 4];
        w.block(Mat::PAINT, [u, (low + high) / 2.], [l - 0.01, high - low - 0.02, 0.02], TINTS[k * 3 % 4]);
        w.block(Mat::PAINT, [u, low - 0.13], [l - 0.01, 0.24, 0.02], TINTS[(k * 3 + 1) % 4]);
    }
}
/// Tiles in earth colours in a dark frame (19723, 47587). The real ones carry
/// letters, ours circles, squares and bars.
fn motifs(w: &Site) {
    let key = sign(w.b, "Yeoju tiles", 1152., 640., 1., |p| {
        rect(p, "#3a2c26", 0., 0., 1152., 640.);
        const TINTS: [&str; 8] = ["#8f2f2a", "#c9622f", "#d8c36a", "#6f6a66", "#a99a86", "#4a3a34", "#d9d2c2", "#7f8a5a"];
        let rng = random(420.);
        for i in js::range(0., 18.) {
            for j in js::range(0., 10.) {
                let (x, y) = (i * 64., j * 64.);
                let ground = js::floor(rng.next() * 8.) as usize % 8;
                let ink = TINTS[(ground + 1 + js::floor(rng.next() * 7.) as usize % 7) % 8];
                rect(p, TINTS[ground], x + 2., y + 2., 60., 60.);
                match js::floor(rng.next() * 4.) as i32 {
                    0 => {
                        for (r, c) in [(21., ink), (10., TINTS[ground])] {
                            p.set_fill_style(css(c));
                            p.begin_path();
                            p.arc(x + 32., y + 32., r, 0., PI * 2.);
                            p.fill();
                        }
                    }
                    1 => {
                        rect(p, ink, x + 13., y + 13., 38., 38.);
                        rect(p, TINTS[ground], x + 23., y + 23., 18., 18.);
                    }
                    2 => {
                        for k in [14., 28., 42.] {
                            rect(p, ink, x + 12., y + k, 40., 7.);
                        }
                    }
                    _ => shape(p, ink, &[[x + 32., y + 12.], [x + 52., y + 32.], [x + 32., y + 52.], [x + 12., y + 32.]]),
                }
            }
        }
    });
    w.block(Mat::PAINT, [0., 1.55], [3.06, 1.74, 0.03], 0x3a2c26);
    w.sheet(key, [0., 1.55, 0.034], [2.95, 1.64]);
}

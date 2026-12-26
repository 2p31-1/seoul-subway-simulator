//! What sets the underground stations of the Shinbundang line apart: a relief
//! and drinks machines on the platform walls, tall coloured panels at the top
//! of the stairs, and one large piece on a wall of the ticket hall. Shapes and
//! colours are read off the photographs named at each piece. Places along the
//! wall and sizes are estimates, and the pictures are our own.
use super::line2_halls::Upper;
use super::nine_desk::sign;
use crate::canvas::{Pen, css};
use crate::geom::Vector3;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, arrow, rect, write};
use crate::scene::geometry::*;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "Kg"
}

/// A stretch of wall round the distance `d`. `s` points from its face at `x`
/// into the room, `y` is the floor.
#[derive(Clone, Copy)]
struct Site<'a> {
    b: &'a Batch,
    d: f64,
    x: f64,
    s: f64,
    y: f64,
    /// Paint on the platforms needs more light than in the halls.
    lit: f64,
}
impl Site<'_> {
    /// Metres along the wall, up it and off it.
    fn at(&self, [u, h, o]: [f64; 3]) -> Vector3 {
        self.b.coord(self.d + u, self.x + self.s * o, self.y + h)
    }
    /// Both sides, as the reader may come from either.
    fn quad(&self, key: Mat, p: [[f64; 3]; 4], color: u32, shade: f64) {
        let [q, r, s, t] = p.map(|p| self.at(p));
        let tone = tint(color, self.lit * shade);
        self.b.quad(key, q, r, s, t, tone, 1.);
        self.b.quad(key, t, s, r, q, tone, 1.);
    }
    fn rect(&self, [l, r]: [f64; 2], [low, high]: [f64; 2], o: f64, color: u32) {
        self.quad(Mat::PAINT, [[l, low, o], [r, low, o], [r, high, o], [l, high, o]], color, 1.);
    }
    /// A block from the wall outwards: middle along it and up it, then length,
    /// height and depth.
    fn block(&self, key: Mat, [u, h]: [f64; 2], [l, tall, deep]: [f64; 3], color: u32) {
        self.block_at(key, [u, h, deep / 2.], [l, tall, deep], color);
    }
    fn block_at(&self, key: Mat, [u, h, o]: [f64; 3], [l, tall, deep]: [f64; 3], color: u32) {
        self.b.box_(key, self.d + u, self.x + self.s * o, self.y + h, deep, tall, l, tint(color, self.lit));
    }
    /// A flat bar between two places, `o` off the wall.
    fn bar(&self, key: Mat, p: [f64; 2], q: [f64; 2], [w0, w1]: [f64; 2], o: f64, color: u32) {
        let (u, h) = (q[0] - p[0], q[1] - p[1]);
        let l = u.hypot(h);
        let n = [-h / l / 2., u / l / 2.];
        let e = |a: [f64; 2], w: f64| [a[0] + n[0] * w, a[1] + n[1] * w, o];
        self.quad(key, [e(p, w0), e(p, -w0), e(q, -w1), e(q, w1)], color, 1.);
    }
}

// ---- Platforms ----

/// The wall of a side platform: `centre` is the stopping place. Between the
/// name boards eight metres from it and the fittings in the middle the wall is
/// free from 5.7 to 1 m behind the centre, and from 33.5 to 37.7 m ahead.
pub fn platform(b: &Batch, id: &str, [centre, x]: [f64; 2], s: f64, f: f64) {
    if !ours(b) {
        return;
    }
    let site = |u: f64| Site { b, d: centre + u, x, s, y: f, lit: 1.5 };
    let (near, far) = (site(-3.35), site(35.6));
    const RED: u32 = 0xb3262a;
    match id {
        // White machines and a red cooler (407, 38355).
        "D07" => vending(&near, [0xe2e3e2, 0xe2e3e2], RED),
        // Red ones: 960 and 38340, 20347 and 40811, 36302, 961 and 6430.
        // 35528 shows the edge of one at Cheonggyesan.
        "D08" | "D10" | "D11" | "D13" => vending(&near, [RED; 2], RED),
        // The plum reliefs leave three metres.
        "D09" => vending(&Site { d: centre - 4.1, ..near }, [RED; 2], RED),
        "D12" => {
            hills(&near);
            // 39107, with two wire baskets beside them.
            vending(&far, [RED; 2], RED);
            baskets(&Site { d: far.d + 1.95, ..far });
        }
        "D15" => ring(&near),
        _ => {}
    }
    // Red baskets after the cooler (38355, 38340, 35528).
    if matches!(id, "D07" | "D08" | "D10") {
        baskets(&Site { d: near.d + 1.85, ..near });
    }
    // Slatted seats on bent steel frames, in front of the name board at Pangyo
    // (2739, 2883) and beside it elsewhere (19406, 35528, 35530).
    match id {
        "D11" => wave_bench(&site(8.)),
        "D08" | "D09" | "D10" | "D12" => wave_bench(&site(11.6)),
        _ => {}
    }
}

/// Two drinks machines and a closed cooler, without a maker's mark.
fn vending(w: &Site, bodies: [u32; 2], cooler: u32) {
    const CANS: [u32; 6] = [0xb03b32, 0x2f6e9c, 0xd6b13c, 0x3b8a57, 0xe3e3de, 0x7a4a33];
    let w = &Site { lit: 1., ..*w };
    for (i, color) in [bodies[0], bodies[1], cooler].into_iter().enumerate() {
        let u = (i as f64 - 1.) * 0.96;
        w.block_at(Mat::PAINT, [u, 0.96, 0.4], [0.93, 1.8, 0.74], color);
        w.block_at(Mat::BASE, [u, 0.03, 0.38], [0.88, 0.06, 0.66], 0x26282a);
        if i == 2 {
            // A pale sweep across the plain door.
            w.bar(Mat::PAINT, [u - 0.2, 0.2], [u + 0.22, 1.75], [0.07, 0.16], 0.774, 0xeeeeea);
            continue;
        }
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
    w.b.face(Mat::SHADOW, w.d, w.x + w.s * 0.5, w.y + 0.026, 1.7, 3.3, 0., WHITE, -HALF);
}
/// Two open baskets of red wire (39107).
fn baskets(w: &Site) {
    let w = &Site { lit: 1., ..*w };
    const RED: u32 = 0xa8232a;
    for k in [-0.2, 0.2] {
        for h in [0.06, 0.48, 0.86] {
            for o in [0.12, 0.48] {
                w.block_at(Mat::PAINT, [k, h, o], [0.38, 0.03, 0.03], RED);
            }
            for u in [-0.18, 0.18] {
                w.block_at(Mat::PAINT, [k + u, h, 0.3], [0.03, 0.03, 0.36], RED);
            }
        }
        for u in [-0.18, 0.18] {
            for o in [0.12, 0.48] {
                w.block_at(Mat::PAINT, [k + u, 0.45, o], [0.03, 0.85, 0.03], RED);
            }
        }
        w.block_at(Mat::PAINT, [k, 0.26, 0.3], [0.33, 0.4, 0.33], 0xcfd3d2);
    }
}

/// Two purple hills with a stepped outline, squares standing out of them and
/// others that scatter over the wall beside them (6426).
fn hills(w: &Site) {
    const STEP: f64 = 0.1;
    const DISCS: [[f64; 3]; 2] = [[-0.55, 1.5, 1.2], [1., 1.1, 1.3]];
    for k in js::range(0., 41.) {
        let u = -1.75 + (k + 0.5) * STEP;
        let (mut low, mut high) = (f64::INFINITY, 0.);
        for [c, h, r] in DISCS {
            let rest = r * r - (u - c) * (u - c);
            if rest > 0. {
                low = js::min(low, h - js::sqrt(rest));
                high = js::max(high, h + js::sqrt(rest));
            }
        }
        let [low, high] = [js::max(0.16, low), high].map(|h| js::round(h / STEP) * STEP);
        let low = js::max(0.16, low);
        if high < low + STEP {
            continue;
        }
        let [l, r] = [u - STEP / 2., u + STEP / 2.];
        w.rect([l, r], [low, high], 0.02, 0x8d3f9b);
        // The shade under the edge of the real recess.
        w.rect([l, r], [high - 0.07, high], 0.024, 0x4f2160);
    }
    // Middle, side and depth.
    const BLOCKS: [[f64; 4]; 14] = [
        [-1., 1.95, 0.42, 0.12], [-0.72, 1.35, 0.5, 0.16], [-0.16, 1.45, 0.32, 0.08], [-0.06, 0.88, 0.42, 0.14], [0.76, 1.12, 0.46, 0.16],
        [0.68, 1.72, 0.22, 0.06], [1.3, 1.72, 0.3, 0.08], [1.52, 1.32, 0.22, 0.06], [1.42, 0.98, 0.2, 0.05], [0.88, 0.52, 0.26, 0.07],
        [0.34, 0.6, 0.2, 0.05], [-1.3, 1.3, 0.16, 0.04], [-1.2, 0.85, 0.14, 0.04], [-0.3, 2.1, 0.14, 0.04],
    ];
    for (i, [u, h, side, deep]) in BLOCKS.into_iter().enumerate() {
        w.block(Mat::PAINT, [u, h], [side, side, deep], if i % 3 == 1 { 0x4a3183 } else { 0x59307c });
    }
    let rng = random(6426.);
    for _ in 0..16 {
        let (u, h, side) = (-2.3 + 0.5 * rng.next(), 1.3 + 0.8 * rng.next(), 0.05 + 0.07 * rng.next());
        w.rect([u, u + side], [h, h + side], 0.02, if rng.next() < 0.5 { 0x3b2350 } else { 0x6b4a86 });
    }
}

/// An upright ring like the outline of an egg, blue and white in turn, that
/// leans on the wall (6778, 35523).
fn ring(w: &Site) {
    const N: f64 = 36.;
    // `k` runs from the outer edge to the inner one.
    let p = |i: f64, k: f64, back: f64| {
        let t = 2. * PI * i / N;
        let (a, r) = (0.74 - 0.3 * k, 1. - 0.3 * k);
        let h = 1.02 + 0.05 * k + r * js::sin(t);
        let u = a * js::cos(t) * (1. - 0.22 * js::sin(t)) - 0.16 * (h - 1.02);
        [u, h, 0.46 - 0.14 * h - back]
    };
    for i in js::range(0., N) {
        for (k, colors) in [[0x3d8fc4, 0x3585ba], [0xeef3f3, 0xbfdcea], [0x55a4d2, 0x4b9aca], [0xe4ecee, 0xa9cfe2]].into_iter().enumerate() {
            let (k, color) = (k as f64 / 4., colors[i as usize % 2]);
            w.quad(Mat::PAINT, [p(i, k, 0.), p(i + 1., k, 0.), p(i + 1., k + 0.25, 0.), p(i, k + 0.25, 0.)], color, 1.);
        }
        for (k, shade) in [(0., 0.8), (1., 0.66)] {
            w.quad(Mat::PAINT, [p(i, k, 0.), p(i + 1., k, 0.), p(i + 1., k, 0.13), p(i, k, 0.13)], 0x3d8fc4, shade);
        }
    }
    w.b.face(Mat::SHADOW, w.d, w.x + w.s * 0.4, w.y + 0.026, 0.8, 1.5, 0., WHITE, -HALF);
}

/// Brown slats on a frame of grey steel that bends once along its two metres.
fn wave_bench(w: &Site) {
    let w = &Site { lit: 1., ..*w };
    const N: f64 = 14.;
    const LONG: f64 = 2.;
    let bend = |u: f64| 0.36 + 0.07 * js::cos(PI * 2. * u / LONG);
    for i in js::range(0., N) {
        let [l, r] = [i, i + 1.].map(|k| -LONG / 2. + LONG * k / N);
        let u = (l + r) / 2.;
        w.block_at(Mat::PAINT, [u, 0.445, bend(u)], [LONG / N - 0.02, 0.03, 0.38], 0x7d5038);
        for o in [-0.21, 0.21] {
            let rail = |u: f64, h: f64| w.at([u, h, bend(u) + o]);
            w.b.rod(Mat::STEEL, rail(l, 0.44), rail(r, 0.44), 0.022, 0xaeb2b4, 0.);
            w.b.rod(Mat::STEEL, rail(l, 0.24), rail(r, 0.24), 0.012, 0xaeb2b4, 0.);
            let (low, high) = if i % 2. == 0. { (0.24, 0.44) } else { (0.44, 0.24) };
            w.b.rod(Mat::STEEL, rail(l, low), rail(r, high), 0.008, 0xaeb2b4, 0.);
        }
    }
    for u in [-LONG / 2., LONG / 2.] {
        w.block_at(Mat::STEEL, [u, 0.23, bend(u)], [0.06, 0.4, 0.1], 0x9fa4a6);
        w.block_at(Mat::STEEL, [u, 0.02, bend(u)], [0.07, 0.04, 0.5], 0x9fa4a6);
    }
    w.b.face(Mat::SHADOW, w.d, w.x + w.s * 0.36, w.y + 0.026, 0.9, 2.4, 0., WHITE, -HALF);
}

// ---- Ticket halls ----

/// What stands beside the panel with the way to the trains.
enum Beside {
    Bare,
    /// The glass of the name boards.
    Glass,
    /// The same picture on another ground: ground, first and second colour.
    Pale([u32; 3]),
    /// Fine brown rays on pale green.
    Rays,
    /// The way out in amber.
    Out,
}
/// Colour of the panel nearest to the stairs, and what follows it.
fn panels(id: &str) -> Option<(u32, Beside)> {
    Some(match id {
        "D04" => (0x2d2768, Beside::Glass), // 31971, 41707
        // Grey, like the panels to the other line (41846).
        "D05" => (0x46464b, Beside::Bare),
        "D06" => (0x1f4a80, Beside::Glass), // 31964, 42578
        "D07" => (0x1f74b8, Beside::Bare),  // 31955 shows only an edge
        "D08" => (0xbf8838, Beside::Bare),  // 31947
        "D09" => (0xd64a83, Beside::Pale([0xb9ddcf, 0x8a6f9c, 0x8a6f9c])), // 33101
        "D10" => (0x4a9438, Beside::Bare),  // 40785
        "D11" => (0x1a62b4, Beside::Pale([0xbcdcd8, 0x5b8fc4, 0x93bcd8])), // 31076
        "D12" => (0x74479a, Beside::Bare),  // 32286
        "D13" => (0x9c2530, Beside::Out),   // 20524
        "D14" => (0x439a30, Beside::Pale([0xb9dcae, 0x8ba558, 0x8ba558])), // 33092, 40773
        "D15" => (0x2a69aa, Beside::Pale([0xc4e3dc, 0x8fc6dc, 0xa6d2de])), // 6786, 33089
        "D16" => (0x7b4d2d, Beside::Rays),  // 6787, 40759
        "D17" => (0x217f68, Beside::Pale([0xa0d5b8, 0x5fae90, 0x7cc2a4])), // 33083
        "D18" => (0x7d2130, Beside::Out),   // 46643
        _ => return None,
    })
}

pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) {
        return;
    }
    stair_panels(b, id, upper);
    clock(b, upper);
    let &Hall { y, gate, z, left, right, .. } = upper.hall;
    // Past the map on the left wall, where 5.2 m are free before the end.
    let d = gate + 14.7;
    if d + 2.65 < z && (upper.bare)(d, 2.6, 0) {
        let w = Site { b, d, x: left, s: 1., y, lit: 1. };
        match id {
            "D07" => dials(&w),
            "D10" => trees(&w),
            "D13" => comb(&w),
            "D15" => tank(&w),
            "D16" => stars(&w),
            "D18" => bus_doors(&w),
            _ => {}
        }
    }
    if id == "D10" {
        // Out by the exits and away from the tactile path, which runs on the right.
        let far = |p: &&[f64; 4]| p[0] > gate + 9. && p[1] < (left + right) / 2.;
        if let Some(&[d, x, r, _]) = upper.posts.iter().find(far) {
            round_bench(b, d, x, r, y);
        }
    }
}

/// Panels from the skirting to the ceiling on the wall beside the stairs.
fn stair_panels(b: &Batch, id: &str, upper: &Upper) {
    const HIGH: f64 = 2.78;
    const FOOT: f64 = 0.13;
    let Some((color, beside)) = panels(id) else { return };
    let &Hall { y, left, right, well: [_, w1], ref flights, .. } = upper.hall;
    let line = &b.course.line;
    let ends = [&*line.stops[0].name, &*line.stops[line.stops.len() - 1].name];
    let mut done = [false; 2];
    for flight in flights {
        let (s, x, side) = if flight.x - left < right - flight.x { (1., left, 0) } else { (-1., right, 1) };
        if done[side] || !(upper.bare)(w1 + 1.05, 0.95, side) {
            continue;
        }
        done[side] = true;
        // Whether the stairs lie to the left of a person who faces the wall.
        let to_left = s * b.layout_sign(w1) > 0.;
        let way = if to_left { "left" } else { "right" };
        let high = if FOOT + HIGH > upper.top - y { upper.top - y - FOOT } else { HIGH };
        let face = |key: Mat, d: f64, w: f64| b.face(key, d, x + s * 0.022, y + FOOT + high / 2., w, high, s * HALF, WHITE, 0.);
        let solid = sign(b, &format!("Shinbundang way {id} {way}"), 288., 1000., 1., |p| {
            rect(p, &format!("#{color:06x}"), 0., 0., 288., 1000.);
            for (i, end) in ends.iter().enumerate() {
                write(p, end, 144., 236. + i as f64 * 58., 40., 230., "#fff", 600);
            }
            // The southern stations point down the stairs, the others along the wall.
            let down = matches!(id, "D09" | "D14" | "D15" | "D16" | "D17");
            let turn = if down { 1.25 } else { 1.5 } * PI;
            let (own, other) = if to_left { (80., 196.) } else { (208., 92.) };
            arrow(p, own, 390., 34., if to_left { turn } else { 2. * PI - turn }, "#fff");
            escalator(p, other, 390., 36., to_left);
        });
        face(solid, w1 + 0.52, 0.8);
        let name = format!("Shinbundang beside {id} {way}");
        let glass = |inks: Option<[u32; 3]>| {
            sign(b, &format!("Shinbundang glass {id}"), 348., 1020., 1., |p| super::express_plaques::wall_art(p, id, 348., 1020., inks))
        };
        let next = match beside {
            Beside::Bare => continue,
            Beside::Glass => glass(None),
            Beside::Pale(inks) => glass(Some(inks)),
            Beside::Rays => sign(b, &format!("Shinbundang glass {id}"), 348., 1020., 1., rays),
            Beside::Out => sign(b, &name, 348., 1020., 1., |p| {
                rect(p, "#eeb02a", 0., 0., 348., 1020.);
                arrow(p, if to_left { 262. } else { 86. }, 240., 40., if to_left { 0.5 } else { 1.5 } * PI, "#1c2024");
                write(p, "나가는 곳", 174., 350., 58., 290., "#1c2024", 700);
                write(p, "Way Out", 174., 408., 32., 240., "#1c2024", 500);
            }),
        };
        face(next, w1 + 1.395, 0.95);
    }
}
/// A person on moving stairs, in a square outline.
fn escalator(p: &Pen, x: f64, y: f64, r: f64, to_left: bool) {
    let k = if to_left { -1. } else { 1. };
    p.set_stroke_style(css("#fff"));
    p.set_line_width(4.);
    p.stroke_rect(x - r, y - r, r * 2., r * 2.);
    p.set_line_width(8.);
    p.begin_path();
    p.move_to(x - k * r * 0.7, y - r * 0.05);
    p.line_to(x - k * r * 0.4, y - r * 0.05);
    p.line_to(x + k * r * 0.35, y + r * 0.65);
    p.line_to(x + k * r * 0.7, y + r * 0.65);
    p.stroke();
    p.begin_path();
    p.move_to(x + k * r * 0.05, y - r * 0.4);
    p.line_to(x + k * r * 0.05, y + r * 0.1);
    p.stroke();
    p.set_fill_style(css("#fff"));
    p.fill_rect(x + k * r * 0.05 - 5., y - r * 0.72, 10., 10.);
}
/// Squares crossed by fine brown lines, some with a star (6787, 40759).
fn rays(p: &Pen) {
    rect(p, "#c3e6da", 0., 0., 348., 1020.);
    let s = 174.;
    p.set_stroke_style(css("#a07a48"));
    for j in 0..6 {
        for i in 0..2 {
            let (x, y) = ((f64::from(i) + 0.5) * s, (f64::from(j) + 0.5) * s);
            p.set_line_width(3.);
            p.stroke_rect(x - s / 2., y - s / 2., s, s);
            p.set_line_width(5.);
            for k in 0..4 {
                let t = PI * (0.25 + 0.5 * f64::from(k));
                p.begin_path();
                p.move_to(x, y);
                p.line_to(x + s * 0.7 * js::cos(t), y + s * 0.7 * js::sin(t));
                p.stroke();
            }
        }
    }
    p.set_fill_style(css("#8f6532"));
    for y in [s, s * 3., s * 5.] {
        for k in 0..8 {
            let t = PI / 4. * f64::from(k);
            let r = if k % 2 == 0 { 78. } else { 52. };
            p.begin_path();
            p.move_to(s + r * js::cos(t), y + r * js::sin(t));
            p.line_to(s + 9. * js::cos(t + 1.2), y + 9. * js::sin(t + 1.2));
            p.line_to(s + 9. * js::cos(t - 1.2), y + 9. * js::sin(t - 1.2));
            p.fill();
        }
    }
}

/// A square clock with two faces on a pole behind the gates (18896, 19686,
/// 33085, 40751, 40758, 40765, 40772, 40782, 40808, 44763). It stands still.
fn clock(b: &Batch, upper: &Upper) {
    let &Hall { y, gate, left, right, .. } = upper.hall;
    let (d, x, h) = (gate + 3.8, (left + right) / 2. - 0.9, y + 2.42);
    if upper.posts.iter().any(|p| (p[0] - d).hypot(p[1] - x) < p[2] + 0.5) {
        return;
    }
    b.box_(Mat::PAINT, d, x, h, 0.56, 0.56, 0.18, 0xb9bdbe);
    b.box_(Mat::STEEL, d, x, (h + 0.28 + upper.top) / 2., 0.045, upper.top - h - 0.28, 0.045, 0xaeb3b5);
    let dial = sign(b, "Shinbundang clock", 256., 256., 1.05, |p| {
        rect(p, "#f6f8f7", 0., 0., 256., 256.);
        p.set_stroke_style(css("#1c2024"));
        let hand = |t: f64, from: f64, to: f64, w: f64| {
            p.set_line_width(w);
            p.begin_path();
            p.move_to(128. + js::sin(t) * from, 128. - js::cos(t) * from);
            p.line_to(128. + js::sin(t) * to, 128. - js::cos(t) * to);
            p.stroke();
        };
        for k in 0..12 {
            hand(PI / 6. * f64::from(k), 92., 110., if k % 3 == 0 { 9. } else { 5. });
        }
        hand(PI * 2. * (10. + 9. / 60.) / 12., -10., 60., 9.);
        hand(PI * 2. * 9. / 60., -14., 92., 6.);
    });
    b.face(dial, d - 0.094, x, h, 0.5, 0.5, 0., WHITE, 0.);
    b.face(dial, d + 0.094, x, h, 0.5, 0.5, PI, WHITE, 0.);
}

/// Two violet dials in broad steel rims, with white hands (28330). The signs
/// round their edge are left as plain marks.
fn dials(w: &Site) {
    const N: f64 = 32.;
    for (c, middle, r, [hour, minute]) in [(-1.3, 1.42, 1.18, [0.4, 2.2]), (1.25, 1.62, 1.12, [5.3, 1.75])] {
        let p = |t: f64, k: f64, o: f64| [c + js::sin(t) * r * k, middle + js::cos(t) * r * k, o];
        for i in js::range(0., N) {
            let [t, v] = [i, i + 1.].map(|k| 2. * PI * k / N);
            w.quad(Mat::PAINT, [p(t, 0., 0.05), p(t, 0.94, 0.05), p(v, 0.94, 0.05), p(v, 0., 0.05)], 0x3a22c4, 1.);
            w.quad(Mat::STEEL, [p(t, 0.93, 0.1), p(t, 1.02, 0.1), p(v, 1.02, 0.1), p(v, 0.93, 0.1)], 0xaab0b4, 1.);
            w.quad(Mat::STEEL, [p(t, 1.02, 0.), p(t, 1.02, 0.1), p(v, 1.02, 0.1), p(v, 1.02, 0.)], 0x83898d, 1.);
            w.quad(Mat::STEEL, [p(t, 0.93, 0.05), p(t, 0.93, 0.1), p(v, 0.93, 0.1), p(v, 0.93, 0.05)], 0x83898d, 1.);
        }
        let flat = |t: f64, k: f64| [p(t, k, 0.)[0], p(t, k, 0.)[1]];
        for k in js::range(0., 12.) {
            let t = PI * k / 6.;
            w.bar(Mat::STRIP, flat(t, 0.76), flat(t, 0.86), [0.03; 2], 0.056, 0xf4f4ff);
        }
        for (t, long) in [(hour, 0.46), (minute, 0.68)] {
            w.bar(Mat::STRIP, flat(t, 0.), flat(t, long), [0.03; 2], 0.058, 0xf4f4ff);
        }
    }
    // Slanted lines of light on the wall between them.
    for (p, q) in [([-2.5, 0.5], [-2.2, 0.75]), ([-0.35, 0.3], [0.25, 0.95])] {
        w.bar(Mat::STRIP, p, q, [0.05; 2], 0.02, 0xf4f6ff);
    }
}

/// A dark way in below a lit sill, between two tree shapes, with a green panel
/// beside it (40780, 40781). The real way in is a room, here it is a picture.
fn trees(w: &Site) {
    w.rect([-0.85, 0.85], [0., 2.2], 0.02, 0x2b2c27);
    w.rect([-0.85, 0.85], [0., 0.3], 0.024, 0x4a463a);
    for k in 0..5 {
        let u = -0.68 + 0.34 * f64::from(k);
        w.bar(Mat::PAINT, [u, 0.3], [u + if k % 2 == 0 { 0.08 } else { -0.06 }, 2.2], [0.05, 0.03], 0.026, 0x4c5638);
    }
    w.block(Mat::STEEL, [0., 2.24], [1.8, 0.08, 0.07], 0xa9aead);
    w.block(Mat::PAINT, [1.2, 1.44], [0.56, 2.6, 0.08], 0x4a8a35);
    let rng = random(4078.);
    let leaf = |[u, h]: [f64; 2], size: f64, color: u32| {
        w.quad(Mat::PAINT, [[u - size, h, 0.034], [u, h - size * 0.7, 0.034], [u + size, h + size * 0.2, 0.034], [u + size * 0.1, h + size, 0.034]], color, 1.);
    };
    for (c, k) in [(-1.75, 1.), (2.1, -0.62)] {
        let limb = |p: [f64; 2], q: [f64; 2], wide: [f64; 2]| w.bar(Mat::PAINT, [c + k * p[0], p[1]], [c + k * q[0], q[1]], wide, 0.03, 0x1c211c);
        limb([0., 0.13], [0.03, 1.1], [0.24, 0.17]);
        limb([0.03, 1.06], [-0.1, 2.75], [0.17, 0.06]);
        limb([0.02, 0.9], [0.72, 1.3], [0.12, 0.05]);
        limb([0., 1.5], [0.6, 2.3], [0.1, 0.04]);
        limb([-0.03, 1.75], [-0.6, 2.4], [0.09, 0.03]);
        for _ in 0..70 {
            let (t, r) = (rng.next() * 2. * PI, js::sqrt(rng.next()));
            let spot = [c + k * (0.05 + 0.72 * r * js::cos(t)), 2.25 + 0.55 * r * js::sin(t)];
            leaf(spot, 0.05 + 0.05 * rng.next(), if rng.next() < 0.6 { 0x3f6a33 } else { 0x27452a });
        }
    }
    // Stones round a low bed on the side of the exits.
    for i in 0..9 {
        let u = 1.62 + 0.115 * f64::from(i);
        w.block_at(Mat::GRANITE, [u, 0.07, 0.44], [0.1, 0.12 + 0.03 * rng.next(), 0.12], 0xa7a49b);
    }
    for _ in 0..34 {
        let (u, o, h) = (1.62 + 0.92 * rng.next(), 0.06 + 0.3 * rng.next(), 0.2 + 0.4 * rng.next());
        let lean = 0.16 * (rng.next() - 0.5);
        let green = if rng.next() < 0.5 { 0x3e6b34 } else { 0x5a8a42 };
        w.quad(Mat::PAINT, [[u - 0.05, 0.05, o], [u + 0.05, 0.05, o], [u + 0.02 + lean, h, o + 0.05], [u - 0.02 + lean, h, o + 0.05]], green, 1.);
    }
}

/// Flattened hexagons across the wall: plain tan ones, raised grey and gold
/// ones, one lit green and two bent lines of light (20600, 43730, 43731).
fn comb(w: &Site) {
    // Column, row and kind.
    const TILES: [(f64, f64, u8); 15] = [
        (-2., 1., 0), (-2., 2., 0), (-1., 0., 0), (-1., 1., 1), (-1., 2., 1), (0., 0., 2), (0., 1., 0), (0., 2., 3), (0., 3., 1),
        (1., 1., 2), (1., 2., 0), (1., 0., 0), (2., 1., 0), (2., 2., 2), (2., 3., 1),
    ];
    const RIM: [[f64; 2]; 6] = [[0.52, 0.], [0.26, 0.28], [-0.26, 0.28], [-0.52, 0.], [-0.26, -0.28], [0.26, -0.28]];
    for (i, j, kind) in TILES {
        let (u, h) = (i * 0.82, 0.72 + j * 0.6 + if js::abs(i) == 1. { 0.3 } else { 0. });
        let (key, color, deep) = match kind {
            0 => (Mat::PAINT, 0xaa9a8f, 0.03),
            1 => (Mat::PAINT, 0x8d9497, 0.11),
            2 => (Mat::PAINT, 0xb08a3e, 0.12),
            _ => (Mat::STRIP, 0x9fe08a, 0.05),
        };
        for k in 0..6 {
            let (p, q) = (RIM[k], RIM[(k + 1) % 6]);
            let shade = if kind == 1 || kind == 2 { [0.92, 1.12, 1.02, 0.84, 0.7, 0.78][k] } else { 1. };
            let at = |r: [f64; 2], o: f64| [u + r[0], h + r[1], o];
            w.quad(key, [at(p, 0.03), at(q, 0.03), [u, h, deep], [u, h, deep]], color, shade);
            w.quad(Mat::PAINT, [at(p, 0.), at(q, 0.), at(q, 0.03), at(p, 0.03)], color, 0.6);
        }
    }
    // Small cells on the green one.
    for [u, h] in [[-0.2, 0.], [0., 0.1], [0.2, 0.], [0., -0.1]] {
        w.rect([u - 0.05, u + 0.05], [1.92 + h - 0.04, 1.92 + h + 0.04], 0.056, 0x4d9a4a);
    }
    for (c, h, k) in [(0.42, 1.36, 1.), (1.25, 2.3, -1.)] {
        w.bar(Mat::STRIP, [c - k * 0.2, h + 0.26], [c + k * 0.12, h], [0.13; 2], 0.13, 0xffffff);
        w.bar(Mat::STRIP, [c + k * 0.12, h], [c - k * 0.2, h - 0.26], [0.13; 2], 0.13, 0xffffff);
    }
}

/// A dark blue tank on two blue steps under a white lid (44764, 44765, 44766).
/// The real one stands free.
fn tank(w: &Site) {
    w.block(Mat::PAINT, [0., 0.3], [4.9, 0.56, 1.1], 0x2f8fae);
    w.block(Mat::PAINT, [0., 0.68], [5., 0.2, 1.16], 0x3b9dbb);
    w.block(Mat::STEEL, [0., 0.02], [4.8, 0.04, 1.04], 0x8d9294);
    w.block(Mat::PAINT, [0., 1.56], [4.7, 1.56, 0.98], 0x1d5068);
    w.block(Mat::PAINT, [0., 2.44], [4.96, 0.2, 1.16], 0xeef0ef);
    // Pale currents behind the glass.
    let o = 0.985;
    for (h, lift, color) in [(1.12, 0.1, 0x2c6f88), (1.4, -0.12, 0x26647c), (1.72, 0.16, 0x357f97), (2.06, -0.08, 0x5fa9b8)] {
        const N: f64 = 14.;
        let p = |k: f64| [-2.3 + 4.6 * k / N, h + lift * js::sin(k / N * PI * 2.)];
        for k in js::range(0., N) {
            w.bar(Mat::PAINT, p(k), p(k + 1.), [0.07; 2], o, color);
        }
    }
    for u in [-2.35, -0.02, 2.35] {
        w.block_at(Mat::STEEL, [u, 1.56, 0.985], [0.03, 1.56, 0.02], 0x39515c);
    }
    w.b.face(Mat::SHADOW, w.d, w.x + w.s * 0.7, w.y + 0.016, 1.7, 5.4, 0., WHITE, -HALF);
}

/// A glazed wall in a white grid with points of light on deep blue (44797, 44798).
fn stars(w: &Site) {
    let (low, high) = (0.2, 2.62);
    w.rect([-2.45, 2.45], [low, high], 0.02, 0x34399a);
    // Darker towards the sides.
    for [l, r] in [[-2.45, -1.4], [1.45, 2.45]] {
        w.rect([l, r], [low, high], 0.024, 0x272a78);
    }
    let rng = random(4479.);
    for i in 0..70 {
        let (u, h) = (-2.38 + 4.76 * rng.next(), low + 0.05 + (high - low - 0.1) * rng.next());
        let r = if i % 6 == 0 { 0.024 } else { 0.011 };
        w.quad(Mat::STRIP, [[u - r, h, 0.03], [u, h - r, 0.03], [u + r, h, 0.03], [u, h + r, 0.03]], 0xf2f5ff, 1.);
        if i % 6 == 0 {
            w.bar(Mat::STRIP, [u - 0.07, h], [u + 0.07, h], [0.006; 2], 0.03, 0xd6ddff);
            w.bar(Mat::STRIP, [u, h - 0.07], [u, h + 0.07], [0.006; 2], 0.03, 0xd6ddff);
        }
    }
    for h in [low, 0.78, 2.16, high] {
        w.block(Mat::PAINT, [0., h], [4.98, 0.07, 0.09], 0xeceeed);
    }
    for u in [-2.45, -1.4, -0.85, 0.3, 1.45, 2.45] {
        w.block(Mat::PAINT, [u, (low + high) / 2.], [0.07, high - low, 0.09], 0xeceeed);
    }
}

/// Red walls round glazed doors to the buses, and windows beside them (19459,
/// 27835, 46643, 46644). They belong to the bus station next to the hall.
fn bus_doors(w: &Site) {
    for c in [-1.35, 1.35] {
        w.block(Mat::PAINT, [c - 0.18, 1.46], [1.9, 2.66, 0.06], 0xc02a26);
        w.rect([c - 0.75, c + 0.35], [0.02, 2.14], 0.066, 0x6f8583);
        w.rect([c - 0.75, c + 0.35], [0.02, 0.5], 0.07, 0x4c5554);
        w.rect([c - 0.75, c + 0.35], [1.02, 1.1], 0.074, 0x33383a);
        for u in [c - 0.77, c - 0.2, c + 0.37] {
            w.block(Mat::STEEL, [u, 1.08], [0.05, 2.14, 0.1], 0xc3c8c9);
        }
        w.block(Mat::STEEL, [c - 0.2, 2.18], [1.19, 0.1, 0.1], 0xc3c8c9);
        // A darker board over the doors and a screen beside them.
        w.block(Mat::PAINT, [c - 0.2, 2.5], [0.8, 0.26, 0.085], 0x7d1f1f);
        w.block(Mat::RUBBER, [c + 0.58, 1.5], [0.3, 0.9, 0.09], 0x22282d);
        w.rect([c + 0.46, c + 0.7], [1.1, 1.9], 0.094, 0x5f8fa6);
    }
    // Windows of the hall between the red walls and past them.
    for [l, r] in [[-0.28, 0.2], [2.16, 2.55]] {
        w.rect([l, r], [0.8, 2.3], 0.02, 0x7c9290);
        for h in [0.8, 2.3] {
            w.block(Mat::STEEL, [(l + r) / 2., h], [r - l, 0.05, 0.06], 0xb9bebf);
        }
    }
}

/// Slats on steel round three quarters of a column (35525).
fn round_bench(b: &Batch, d: f64, x: f64, r: f64, y: f64) {
    const N: f64 = 34.;
    let (inner, outer) = (r + 0.14, r + 0.54);
    let p = |k: f64, q: f64, h: f64| {
        let t = PI * (0.25 + 1.5 * k / N);
        b.coord(d + js::cos(t) * q, x + js::sin(t) * q, y + h)
    };
    for k in js::range(0., N) {
        let (from, to) = (k + 0.08, k + 0.92);
        let slat = [p(from, inner, 0.46), p(to, inner, 0.46), p(to, outer, 0.46), p(from, outer, 0.46)];
        let [q, r, s, t] = slat;
        b.quad(Mat::PAINT, q, r, s, t, 0x7d5038, 1.);
        b.quad(Mat::PAINT, t, s, r, q, 0x7d5038, 1.);
        for rail in [inner, outer] {
            b.rod(Mat::STEEL, p(k, rail, 0.44), p(k + 1., rail, 0.44), 0.024, 0xaeb2b4, 0.);
            b.rod(Mat::STEEL, p(k, rail, 0.26), p(k + 1., rail, 0.26), 0.012, 0xaeb2b4, 0.);
        }
        b.rod(Mat::STEEL, p(k, outer, 0.26), p(k, outer, 0.44), 0.008, 0xaeb2b4, 0.);
    }
    for k in [0., N / 3., N * 2. / 3., N] {
        for rail in [inner, outer] {
            b.rod(Mat::STEEL, p(k, rail, 0.02), p(k, rail, 0.44), 0.03, 0x9fa4a6, 0.);
        }
        b.rod(Mat::STEEL, p(k, inner, 0.03), p(k, outer, 0.03), 0.03, 0x9fa4a6, 0.);
    }
}

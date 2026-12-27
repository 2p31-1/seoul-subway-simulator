//! src/scene/stations/centre-wall.ts
use super::platform_form::Form;
use crate::scene::platform_finish::Wall;
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::js;
use crate::lines::Stop;
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::geometry::*;
use std::sync::Arc;

// An island split by a wall down its middle, so each platform faces one row
// of doors. Dimensions are estimates from photographs of Singeumho, see
// docs/seoul-platform-form.md.
pub const WALL_HALF: f64 = 0.9;
pub struct Hall {
    pub a: f64,
    pub z: f64,
    pub d: f64,
    pub x: f64,
    pub f: f64,
    pub stairs: f64,
}

/// Lit boards with both neighbours, for the faces towards -x and +x.
/// The next stop is on the right on either face: trains keep right, so a
/// passenger facing this wall sees them leave that way.
pub fn centre_boards(b: &Batch, here: &Stop, back: Option<&Stop>, next: Option<&Stop>) -> [Mat; 2] {
    [(back, next), (next, back)].map(|(left, right)| {
        let name = format!("Centre wall {} {}", here.code, right.map_or("", |s| &s.name));
        let key = mat(&name);
        if !b.kit.has(key) {
            b.kit.sign(&name, &Arc::new(canvas_map(512., 288., |c, w, h| board(c, w, h, here, left, right))), 0.92);
        }
        b.own_sign(key);
        key
    })
}
fn board(c: &Pen, w: f64, h: f64, here: &Stop, left: Option<&Stop>, right: Option<&Stop>) {
    const PALE: &str = "#f4f2fb";
    const DIM: &str = "#8f87cc";
    c.set_fill_style(css("#3b2f9b"));
    c.fill_rect(0., 0., w, h);
    c.set_stroke_style(css("#d6d5d0"));
    c.set_line_width(8.);
    c.stroke_rect(4., 4., w - 8., h - 8.);
    c.set_text_align(Align::Center);
    c.set_text_baseline(Baseline::Middle);
    let text = |s: &str, x: f64, y: f64, size: f64, width: f64, color: &str| {
        c.set_fill_style(css(color));
        c.set_font(Font::new(&["Seoul", "Malgun Gothic", "sans-serif"], 700, size));
        c.fill_text(s, x, y, width);
    };
    text(&here.name, 256., 82., 62., 250., PALE);
    text(&here.code, 398., 56., 26., 70., PALE);
    text(&here.en, 256., 136., 30., 260., PALE);
    if let Some(left) = left {
        text(&left.name, 120., 212., 34., 190., DIM);
        text(&left.en, 120., 244., 19., 190., DIM);
    }
    if let Some(right) = right {
        text(&right.name, 392., 212., 38., 190., PALE);
        text(&right.en, 392., 246., 21., 190., PALE);
        c.set_fill_style(css("#f3c93c"));
        c.begin_path();
        c.move_to(396., 86.);
        c.line_to(420., 100.);
        c.line_to(396., 114.);
        c.fill();
    }
}

pub struct Sign<'a> {
    pub keys: [Mat; 2],
    pub width: f64,
    pub height: f64,
    pub y: f64,
    pub frame: Option<u32>,
    /// Height, width and colour.
    pub bands: &'a [(f64, f64, u32)],
}
/// Namtaeryeong: broad upright stripes in three colours on a wall that bows
/// back towards the top, below a blue band, with a handrail along it.
/// Stripe width and bow are estimates from photographs 3831, 18921 and 23428.
const STRIPES: [u32; 3] = [0x6f9482, 0xd8bf92, 0xc06a45];
const STRIPE_WIDTH: f64 = 1.25;
const BOW: [[f64; 2]; 5] = [[0.12, 0.], [0.9, 0.03], [1.7, 0.12], [2.4, 0.27], [2.78, 0.38]];
/// The same stripes, upright, on the outside of the stairs.
pub fn stripe_flank(b: &Batch, x: f64, u: f64, v: f64, f: f64, y: f64) {
    for (i, p) in js::upto(u, v - 0.02, STRIPE_WIDTH).enumerate() {
        b.sweep(Mat::BASE, p, js::min(v, p + STRIPE_WIDTH), &[P(x, f), P(x, y)], STRIPES[i % 3], 1., STRIPE_WIDTH);
    }
}
/// Wall with name signs on both faces. Singeumho has metal panels over a
/// stone base. Gwangheungchang lies in two bores, so its panels bend over the
/// platform and end at openings near the stairs.
pub fn centre_wall(b: &Batch, form: &Form, colour: u32, h: &Hall, map: Mat, sign: &Sign) {
    let &Hall { a, z, f, x, .. } = h;
    let top = f + form.height + 0.04;
    let joint = 0x66686c;
    let rail = f + if form.dado.is_none() { 0.12 } else { form.dado_height };
    let (base, stone) = form.dado.map_or((Mat::BASE, 0x2a2829), |dado| (Wall::Granite.material(), dado));
    let (spring, reach) = (f + 2.05, 1.25);
    // The wall stops short of the stairs, which climb between the two halves.
    let spans = [(a, h.stairs - 4.2), (h.stairs + 9.5, z)];
    for (u, v) in spans {
        if v - u < 4. {
            continue;
        }
        for s in [-1., 1.] {
            let face = x + s * WALL_HALF;
            if form.stripes {
                b.sweep(Mat::BASE, u, v, &[P3(face + s * 0.004, f, 0.5), P(face + s * 0.004, rail)], 0x2a2829, 1.6, 3.2);
                let lean = BOW.map(|[y, q]| P3(face - s * q, f + y, 1.02 - 0.05 * y));
                let [q, y, _] = lean[4];
                let from = js::ceil((u - h.d) / STRIPE_WIDTH) as i64;
                let to = js::floor((v - h.d) / STRIPE_WIDTH) as i64;
                for i in from - 1..=to {
                    let p = js::max(u, h.d + i as f64 * STRIPE_WIDTH);
                    let r = js::min(v, h.d + (i + 1) as f64 * STRIPE_WIDTH);
                    if r - p > 0.02 {
                        b.sweep(Mat::BASE, p, r, &lean, STRIPES[i.rem_euclid(3) as usize], 1., STRIPE_WIDTH);
                    }
                }
                for (k, o) in [(1, 0.62), (2, 1.32), (3, 2.06)] {
                    let ([w, m, _], [e, n, _]) = (lean[k - 1], lean[k]);
                    let t = (f + o - m) / (n - m);
                    let at = w + (e - w) * t + s * 0.006;
                    b.sweep(Mat::BASE, u, v, &[P(at, f + o), P(at, f + o + 0.012)], 0x8b8375, 1., 6.4);
                }
                let head = js::min(top, y + 0.26);
                b.sweep(Mat::PAINT, u, v, &[P3(q + s * 0.05, y - 0.02, 0.9), P3(q + s * 0.05, head, 0.9), P(q, head)], 0x3f8fcc, 1., 6.4);
                if y + 0.26 < top {
                    b.sweep(Mat::BASE, u, v, &[P3(q, y + 0.26, 0.7), P3(q, top, 0.6)], 0x8d8a84, 1., 6.4);
                }
                // Name strip behind the pill signs.
                let strip = [(0.03, -0.1), (0.06, 0.1)].map(|(q, o)| P3(face - s * q + s * 0.03, sign.y + o, 0.9));
                b.sweep(Mat::PAINT, u, v, &strip, 0x3f8fcc, 1., 6.4);
                let handrail =
                    [P3(face + s * 0.07, f + 0.83, 0.7), P(face + s * 0.11, f + 0.85), P(face + s * 0.11, f + 0.89), P3(face + s * 0.07, f + 0.9, 1.1)];
                b.sweep(Mat::STEEL, u, v, &handrail, 0xb9bcbd, 1., 6.4);
                continue;
            }
            b.sweep(base, u, v, &[P3(face + s * 0.004, f, 0.5), P(face + s * 0.004, rail)], stone, 1.6, 3.2);
            if form.dado.is_some() {
                let cap =
                    [P3(face, rail - 0.09, 0.8), P(face + s * 0.03, rail - 0.08), P3(face + s * 0.03, rail, 1.1), P(face, rail + 0.012)];
                b.sweep(Mat::STEEL, u, v, &cap, 0xa9abac, 1., 3.2);
            }
            let bend: Vec<_> = (0..if form.bore { 7 } else { 0 })
                .map(|i| {
                    let t = HALF * i as f64 / 6.;
                    P3(face + s * reach * (1. - js::cos(t)), spring + (top - 0.05 - spring) * js::sin(t), 1.02 - 0.2 * js::sin(t))
                })
                .collect();
            let mut panels = vec![P3(face, rail, 0.95)];
            if form.bore {
                panels.extend(&bend);
            } else {
                panels.extend([P3(face, f + 2.3, 1.05), P3(face, top, 0.85)]);
            }
            b.sweep(Mat::BASE, u, v, &panels, colour, 1., 3.2);
            let mut seam = vec![P(face + s * 0.006, rail + 0.01)];
            if form.bore {
                seam.extend(bend.iter().map(|p| P(p[0] + s * 0.006, p[1] - 0.004)));
            } else {
                seam.push(P(face + s * 0.006, top));
                for y in [f + 1.72, f + 2.52] {
                    b.sweep(Mat::BASE, u, v, &[P(face + s * 0.006, y), P(face + s * 0.006, y + 0.012)], joint, 1., 6.4);
                }
            }
            let pitch = if form.bore { 1.4 } else { 2.35 };
            for d in js::upto(h.d - js::floor((h.d - u) / pitch) * pitch, v, pitch) {
                if d > u {
                    b.sweep(Mat::BASE, d - 0.007, d + 0.007, &seam, joint, 1., 3.2);
                }
            }
            for &(y, size, tone) in sign.bands {
                if y < spring + 0.7 {
                    let band = [P3(face + s * 0.022, y - size / 2., 0.647), P3(face + s * 0.022, y + size / 2., 0.647)];
                    b.sweep(Mat::STRIP, u, v, &band, tone, 1., 3.2);
                }
            }
            // Close the hollow behind the bend at either end of the wall.
            for d in [u, v] {
                for pair in bend.windows(2) {
                    let ([p, y, _], [q, k, _]) = (pair[0], pair[1]);
                    let ring = [b.coord(d, p, y), b.coord(d, q, k), b.coord(d, q, top), b.coord(d, p, top)];
                    let [q0, q1, q2, q3] = if d == u { ring } else { [ring[1], ring[0], ring[3], ring[2]] };
                    b.quad(Mat::BASE, q0, q1, q2, q3, colour, 1.);
                }
            }
        }
        // Ends of each half: stone below, the same panels above.
        for d in [u + 0.05, v - 0.05] {
            b.box_(base, d, x, (f + rail) / 2., WALL_HALF * 2. - 0.004, rail - f, 0.1, stone);
            if form.stripes {
                // The end follows the bow of both faces.
                for pair in BOW.windows(2) {
                    let ([y0, q0], [y1, q1]) = (pair[0], pair[1]);
                    if !WEB_LOOK {
                        // Boxes left steps along the edge (23428, 28419).
                        let (end, out) = if d < (u + v) / 2. { (u, -1.) } else { (v, 1.) };
                        let at = |y: f64, q: f64, side: f64| b.coord(end, x + side * out * (WALL_HALF - q), f + y);
                        b.quad(Mat::BASE, at(y0, q0, -1.), at(y0, q0, 1.), at(y1, q1, 1.), at(y1, q1, -1.), colour, 1.);
                        continue;
                    }
                    b.box_(Mat::BASE, d, x, f + (y0 + y1) / 2., (WALL_HALF - (q0 + q1) / 2.) * 2. - 0.02, y1 - y0, 0.1, colour);
                }
                let [y, q] = BOW[4];
                b.box_(Mat::BASE, d, x, (f + y + top) / 2., (WALL_HALF - q) * 2., top - f - y, 0.1, 0x3f8fcc);
            } else {
                b.box_(Mat::BASE, d, x, (rail + top) / 2., WALL_HALF * 2. - 0.004, top - rail, 0.1, colour);
            }
        }
    }
    let clear = |d: f64, m: f64| spans.iter().any(|(u, v)| d > u + m && d < v - m);
    let &Sign { keys, width, height, y, frame, .. } = sign;
    for (s, key) in [(-1., keys[0]), (1., keys[1])] {
        let face = x + s * WALL_HALF;
        for n in js::range_to(-4., 4.) {
            let d = h.d + n * 18.8 + 4.7;
            if clear(d, width / 2. + 0.3) {
                if let Some(frame) = frame {
                    b.box_(Mat::STEEL, d, face + s * 0.02, y, 0.05, height + 0.07, width + 0.06, frame);
                }
                b.face(key, d, face + s * 0.048, y, width, height, s * HALF, WHITE, 0.);
            }
            let e = d + 9.4;
            if n % 2. == 0. && clear(e, 2.4) {
                b.box_(Mat::STEEL, e, face + s * 0.03, f + 1.5, 0.06, 0.9, 3.4, 0xb4b8ba);
                b.face(map, e, face + s * 0.063, f + 1.5, 3.32, 0.83, s * HALF, WHITE, 0.);
            }
        }
    }
}

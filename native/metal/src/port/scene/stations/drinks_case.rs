//! Fronts of the drinks machines on the platforms, printed on sheets that every
//! station shares. The usual one has a lit window with three shelves over a
//! rounded card, the coin and card slots and a flap (38634, 36442, 39957,
//! 38603, 36448, 37965, 40417). The other is a black frame round one tall pane
//! with rows of bottles on spirals (39272, 39329). Bottles, cans and words are
//! made up. Sizes are read off the photographs against a height of 1.83 m.
use super::hall_stands::write;
use crate::canvas::{Gradient, Pen, canvas_map, css};
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::*;
use std::sync::Arc;

/// Pixels to a metre.
const DOTS: f64 = 640.;
/// Window and lower part of the usual machine, metres.
const WINDOW: [f64; 2] = [1., 0.84];
const LOWER: [f64; 2] = [1., 0.84];
/// Print on the side.
const SIDE: [f64; 2] = [0.66, 1.66];
/// The pane with the spirals.
const PANE: [f64; 2] = [0.8, 1.34];

fn rect(p: &Pen, color: &str, x: f64, y: f64, w: f64, h: f64) {
    p.set_fill_style(css(color));
    p.fill_rect(x, y, w, h);
}
fn round(p: &Pen, color: &str, [x, y, w, h]: [f64; 4], r: f64) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.round_rect(x, y, w, h, r);
    p.fill();
}
/// Body, label, the mark on the label and the cap.
type Brew = [&'static str; 4];
const BREWS: [Brew; 12] = [
    ["#2f8a4f", "#1d6a39", "#f2f6ee", "#e9ecea"],
    ["#5a2f1c", "#c22f2a", "#f6f0ea", "#c22f2a"],
    ["#cfe4ee", "#2f74b8", "#f4f8fa", "#f2f4f5"],
    ["#dfe9ec", "#3a9ac0", "#ffffff", "#3a78b0"],
    ["#e39a2c", "#f0d23c", "#c8571f", "#e8762a"],
    ["#c9a35c", "#4b7a3a", "#f1ead2", "#2f5f36"],
    ["#3a2417", "#8a6a44", "#f0e4cc", "#241a14"],
    ["#e8c9cf", "#d2557a", "#fdf3f5", "#f3f0f0"],
    ["#20356e", "#2b58ab", "#e9eef7", "#d9dde2"],
    ["#d9d2bd", "#b48a3c", "#5b3b1e", "#ece9df"],
    ["#b5332c", "#8f1f1f", "#f5e9dc", "#e6e8e8"],
    ["#e7ebe6", "#7fae3f", "#ffffff", "#5a8f34"],
];
/// Light from the left and shade on the right of something round.
fn shaded(p: &Pen, [x, y, w, h]: [f64; 4]) {
    let g = Gradient::linear(x, 0., x + w, 0.)
        .stop(0., css("#00000038"))
        .stop(0.22, css("#ffffff66"))
        .stop(0.42, css("#ffffff00"))
        .stop(1., css("#00000058"));
    p.set_fill_style(g);
    p.fill_rect(x, y, w, h);
}
/// A bottle standing on `foot`, `w` wide and `h` high.
fn bottle(p: &Pen, [body, label, mark, cap]: Brew, x: f64, foot: f64, w: f64, h: f64) {
    let (top, neck) = (foot - h, w * 0.42);
    let shoulder = top + h * 0.3;
    p.set_fill_style(css(body));
    p.begin_path();
    p.move_to(x - w / 2., foot);
    p.line_to(x - w / 2., shoulder);
    p.quadratic_curve_to(x - w / 2., top + h * 0.17, x - neck / 2., top + h * 0.1);
    p.line_to(x + neck / 2., top + h * 0.1);
    p.quadratic_curve_to(x + w / 2., top + h * 0.17, x + w / 2., shoulder);
    p.line_to(x + w / 2., foot);
    p.fill();
    rect(p, cap, x - neck * 0.56, top, neck * 1.12, h * 0.1);
    let at = top + h * 0.38;
    rect(p, label, x - w / 2., at, w, h * 0.34);
    p.set_fill_style(css(mark));
    p.begin_path();
    p.ellipse(x, at + h * 0.17, w * 0.34, h * 0.09, -0.35, 0., js::PI * 2.);
    p.fill();
    shaded(p, [x - w / 2., shoulder, w, foot - shoulder]);
}
/// A can, its label upright or across.
fn can(p: &Pen, [body, label, mark, _]: Brew, x: f64, foot: f64, w: f64, h: f64, slant: bool) {
    let top = foot - h;
    round(p, "#c4c9cc", [x - w * 0.44, top, w * 0.88, h], 2.);
    rect(p, body, x - w / 2., top + h * 0.05, w, h * 0.9);
    p.set_fill_style(css(label));
    p.begin_path();
    if slant {
        p.move_to(x - w / 2., top + h * 0.62);
        p.line_to(x + w / 2., top + h * 0.3);
        p.line_to(x + w / 2., top + h * 0.7);
        p.line_to(x - w / 2., top + h * 0.95);
    } else {
        p.rect(x - w / 2., top + h * 0.55, w, h * 0.4);
    }
    p.fill();
    p.set_fill_style(css(mark));
    p.begin_path();
    p.ellipse(x, top + h * 0.42, w * 0.32, h * 0.13, -0.3, 0., js::PI * 2.);
    p.fill();
    shaded(p, [x - w / 2., top + h * 0.05, w, h * 0.9]);
}
/// Window with bottles above, small bottles and cans below. One to three of a
/// kind stand together.
fn window(p: &Pen, w: f64, h: f64, seed: usize) {
    round(p, "#23292d", [0., 0., w, h], 30.);
    let g = Gradient::linear(0., 0., 0., h).stop(0., css("#f4faff")).stop(0.5, css("#dce9f4")).stop(1., css("#e9f2f8"));
    p.set_fill_style(g);
    p.begin_path();
    p.round_rect(9., 9., w - 18., h - 18., 24.);
    p.fill();
    let rng = random(seed as f64 * 71. + 11.);
    let (left, wide, step) = (34., w - 68., (h - 44.) / 3.);
    const N: usize = 10;
    let pitch = wide / N as f64;
    for row in 0..3 {
        let shelf = 26. + step * (row as f64 + 1.) - 44.;
        // The back wall is darkest below the shelf above.
        rect(p, "#8fa6b81c", 9., shelf - step + 46., w - 18., step * 0.3);
        let (mut left_of, mut brew, mut tall) = (0, 0, 0.);
        for k in 0..N {
            if left_of == 0 {
                left_of = 1 + (rng.next() * 3.) as usize;
                brew = (rng.next() * BREWS.len() as f64) as usize;
                tall = rng.next();
            }
            left_of -= 1;
            let x = left + pitch * (k as f64 + 0.5);
            // A soft shade behind each one.
            rect(p, "#5c708024", x - pitch * 0.36, shelf - step * 0.5, pitch * 0.82, step * 0.5);
            let room = step - 58.;
            match row {
                0 => bottle(p, BREWS[brew], x, shelf, pitch * (0.62 + tall * 0.1), room * (0.9 + tall * 0.1)),
                1 if tall < 0.6 => bottle(p, BREWS[brew], x, shelf, pitch * 0.6, room * (0.74 + tall * 0.12)),
                1 => can(p, BREWS[brew], x, shelf, pitch * 0.62, room * 0.74, brew % 2 == 0),
                _ => can(p, BREWS[brew], x, shelf, pitch * (0.58 + tall * 0.1), room * (0.58 + tall * 0.14), brew % 2 == 0),
            }
        }
        // Rail with the prices, and the buttons under them.
        rect(p, "#4f86bd", 9., shelf, w - 18., 13.);
        rect(p, "#8fb7dc", 9., shelf, w - 18., 3.);
        rect(p, "#cdd8e0", 9., shelf + 13., w - 18., 17.);
        for k in 0..N {
            let x = left + pitch * (k as f64 + 0.5);
            rect(p, "#f7f8f4", x - 17., shelf + 1., 34., 11.);
            rect(p, "#3c4248", x - 11., shelf + 4., 22., 5.);
            round(p, "#2a3036", [x - 13., shelf + 15., 26., 12.], 5.);
            round(p, "#7fc4ee", [x - 9., shelf + 17., 18., 8.], 3.);
        }
    }
    // Tubes down both sides.
    for x in [13., w - 22.] {
        rect(p, "#ffffff", x, 26., 9., h - 52.);
    }
}
const CARDS: [[&str; 4]; 3] = [
    ["#1d8a4c", "#5cc07c", "#f4fbf4", "시원한 사이다"],
    ["#e9f2f8", "#2f74c0", "#1f5da8", "이온 음료"],
    ["#c8302a", "#ec7a4c", "#fff3e6", "따뜻한 커피"],
];
/// The card of the lower part. A tube behind it lights it (40348, 40397, 42969, 40330).
fn card(p: &Pen, seed: usize) {
    let [ground, sweep, ink, words] = CARDS[seed % CARDS.len()];
    p.save();
    p.begin_path();
    p.round_rect(43., 27., 292., 248., 18.);
    p.clip();
    rect(p, ground, 43., 27., 292., 248.);
    p.set_fill_style(css(sweep));
    p.begin_path();
    p.move_to(43., 210.);
    p.quadratic_curve_to(180., 250., 335., 96.);
    p.line_to(335., 160.);
    p.quadratic_curve_to(190., 290., 43., 246.);
    p.fill();
    write(p, words, 189., 128., 46., 260., ink);
    p.restore();
}
/// Card, slots and flap. What is left clear shows the body of the machine.
fn lower(p: &Pen, w: f64, _h: f64, seed: usize) {
    round(p, "#aeb6b9", [36., 20., 306., 262.], 24.);
    card(p, seed);
    // Price, notes, coins and the reader of cards.
    round(p, "#1b1d20", [370., 24., 86., 34.], 5.);
    rect(p, "#e2362c", 384., 34., 50., 14.);
    round(p, "#24272b", [370., 76., 92., 76.], 8.);
    rect(p, "#0b0c0d", 382., 104., 68., 9.);
    rect(p, "#5fbf6a", 386., 124., 20., 8.);
    round(p, "#2a2d31", [492., 40., 104., 86.], 34.);
    p.set_fill_style(css("#9da3a6"));
    p.begin_path();
    p.arc(556., 82., 26., 0., js::PI * 2.);
    p.fill();
    rect(p, "#17191b", 551., 66., 9., 32.);
    round(p, "#e0862a", [474., 152., 116., 84.], 12.);
    round(p, "#1d2023", [486., 162., 92., 54.], 6.);
    rect(p, "#8fd0a0", 496., 170., 72., 24.);
    round(p, "#f1f1ec", [372., 172., 84., 60.], 4.);
    for (y, c) in [(182., "#c23a34"), (196., "#4a5055"), (208., "#4a5055"), (220., "#8b9195")] {
        rect(p, c, 382., y, 64., 5.);
    }
    round(p, "#f3eed6", [474., 250., 132., 44.], 4.);
    rect(p, "#4a5055", 484., 262., 100., 5.);
    rect(p, "#4a5055", 484., 276., 78., 5.);
    // The flap in its recess, with the light on its lower edge.
    round(p, "#8d9396", [60., 356., 420., 112.], 10.);
    round(p, "#0d0f11", [68., 364., 404., 96.], 6.);
    let g = Gradient::linear(0., 392., 0., 452.).stop(0., css("#3a3f43")).stop(0.8, css("#7d8488")).stop(1., css("#c4cacc"));
    p.set_fill_style(g);
    p.fill_rect(78., 392., 384., 60.);
    round(p, "#6d7377", [526., 384., 44., 34.], 4.);
    round(p, "#23272a", [534., 392., 28., 18.], 3.);
    rect(p, "#00000050", 8., 326., w - 16., 3.);
}
/// Bottles or packets on five shelves behind one pane.
fn pane(p: &Pen, w: f64, h: f64, packets: bool) {
    let g = Gradient::linear(0., 0., 0., h).stop(0., css("#fbfff6")).stop(0.18, css("#dfe8dc")).stop(1., css("#b9c4bb"));
    p.set_fill_style(g);
    p.fill_rect(0., 0., w, h);
    let rng = random(if packets { 5. } else { 23. });
    const ROWS: usize = 5;
    let n = if packets { 6 } else { 8 };
    let (step, pitch) = ((h - 60.) / ROWS as f64, (w - 28.) / n as f64);
    for row in 0..ROWS {
        let shelf = 50. + step * (row as f64 + 1.) - 26.;
        rect(p, "#3f4b451e", 0., shelf - step + 40., w, step * 0.4);
        let mut brew = 0;
        for k in 0..n {
            if k % 2 == 0 {
                brew = (rng.next() * BREWS.len() as f64) as usize;
            }
            let x = 14. + pitch * (k as f64 + 0.5);
            let tall = step - 44.;
            rect(p, "#1f28243a", x - pitch * 0.42, shelf - tall * 0.92, pitch * 0.84, tall * 0.92);
            if packets {
                let [body, label, mark, _] = BREWS[brew];
                let (q, t) = (pitch * 0.76, tall * 0.8);
                rect(p, body, x - q / 2., shelf - t, q, t);
                rect(p, label, x - q / 2., shelf - t * 0.62, q, t * 0.4);
                p.set_fill_style(css(mark));
                p.begin_path();
                p.ellipse(x, shelf - t * 0.45, q * 0.34, t * 0.12, -0.2, 0., js::PI * 2.);
                p.fill();
                // Crimped ends.
                rect(p, "#ffffff4d", x - q / 2., shelf - t, q, 5.);
                rect(p, "#ffffff4d", x - q / 2., shelf - 5., q, 5.);
                shaded(p, [x - q / 2., shelf - t, q, t]);
            } else {
                bottle(p, BREWS[brew], x, shelf, pitch * 0.66, tall * 0.92);
            }
            // The spiral in front.
            p.set_stroke_style(css("#5a6368"));
            p.set_line_width(3.);
            p.begin_path();
            p.ellipse(x, shelf - 8., pitch * 0.36, 9., 0., 0., js::PI);
            p.stroke();
        }
        rect(p, "#7d868a", 0., shelf, w, 9.);
        rect(p, "#24282b", 0., shelf + 9., w, 13.);
        for k in 0..n {
            rect(p, "#f2f3ee", 14. + pitch * (k as f64 + 0.5) - 13., shelf + 10., 26., 10.);
        }
    }
    rect(p, "#ffffff", 0., 8., w, 14.);
}
/// A sheet all stations share. Lit ones shine by themselves.
fn sheet(b: &Batch, name: &str, size: [f64; 2], lit: Option<f64>, draw: impl FnOnce(&Pen, f64, f64)) -> Mat {
    let key = mat(name);
    if !b.kit.has(key) {
        let map = Arc::new(canvas_map(size[0] * DOTS, size[1] * DOTS, draw));
        let base = match lit {
            Some(glow) => Material { color: crate::geom::rgb(glow, glow, glow), ..Material::basic() },
            None => Material { roughness: 0.36, metalness: 0.04, ..Material::standard() },
        };
        b.kit.set(name, Material { map: Some(map), alpha_test: 0.5, ..base });
    }
    b.own_sign(key);
    key
}
/// The lower part, whose card shines by itself.
fn front(b: &Batch, n: usize) -> Mat {
    let name = format!("Drinks front {n}");
    let key = mat(&name);
    if !b.kit.has(key) {
        let [w, h] = LOWER.map(|v| v * DOTS);
        let map = Arc::new(canvas_map(w, h, |p, w, h| lower(p, w, h, n)));
        let lit = Arc::new(canvas_map(w, h, |p, w, h| {
            rect(p, "#000", 0., 0., w, h);
            card(p, n);
        }));
        let glow = crate::geom::rgb(0.6, 0.6, 0.6);
        b.kit.set(
            &name,
            Material { map: Some(map), emissive_map: Some(lit), emissive: glow, alpha_test: 0.5, roughness: 0.36, metalness: 0.04, ..Material::standard() },
        );
    }
    b.own_sign(key);
    key
}
/// Window and lower part of the usual front, for a machine that places them itself.
pub fn fronts(b: &Batch, seed: usize) -> [Mat; 2] {
    let n = seed % 3;
    [
        sheet(b, &format!("Drinks window {n}"), WINDOW, Some(1.06), |p, w, h| window(p, w, h, n)),
        front(b, n),
    ]
}
/// The usual front on the plane `x` of a machine 1.84 m high and `wide` metres
/// across, looking to the side `s`. `seed` picks the bottles and the card.
#[allow(clippy::too_many_arguments)]
pub fn drinks(b: &Batch, d: f64, x: f64, s: f64, f: f64, wide: f64, seed: usize) {
    let (yaw, k) = (s * HALF, (wide - 0.1) / WINDOW[0]);
    let [win, low] = fronts(b, seed);
    b.face(win, d, x + s * 0.008, f + 1.37, WINDOW[0] * k, WINDOW[1], yaw, WHITE, 0.);
    b.face(low, d, x + s * 0.008, f + 0.51, LOWER[0] * k, LOWER[1], yaw, WHITE, 0.);
    // Pictures leave no box. The tests of the platforms tell the kinds of a row by one of a size
    // that no other front has, and find the side it looks to by it.
    #[cfg(test)]
    if let Some(list) = &mut *b.boxes.borrow_mut() {
        list.push(crate::scene::geometry::BoxCall { key: win, d, x: x + s * 0.005, y: f + 1.37, w: 0.02, h: 0.98, l: 0.74, ry: 0., rx: 0., rz: 0. });
    }
}
/// Print on both sides of a green machine `wide` metres across: a paler sweep and
/// a white word on end (36442, 38330, 25173). The word is made up.
pub fn sides(b: &Batch, d: f64, x: f64, f: f64, wide: f64) {
    let key = sheet(b, "Drinks side", SIDE, None, |p, w, h| {
        p.set_fill_style(css("#57b877"));
        p.begin_path();
        p.move_to(0., h * 0.62);
        p.quadratic_curve_to(w * 0.7, h * 0.52, w, h * 0.12);
        p.line_to(w, h * 0.34);
        p.quadratic_curve_to(w * 0.75, h * 0.66, 0., h * 0.76);
        p.fill();
        p.set_fill_style(css("#9ad8a8"));
        p.begin_path();
        p.move_to(0., h * 0.79);
        p.quadratic_curve_to(w * 0.8, h * 0.7, w, h * 0.4);
        p.line_to(w, h * 0.43);
        p.quadratic_curve_to(w * 0.82, h * 0.74, 0., h * 0.82);
        p.fill();
        p.translate(w * 0.5, h * 0.48);
        p.rotate(-js::PI / 2.);
        write(p, "시원한 사이다", 0., 0., w * 0.46, h * 0.86, "#f7fbf6");
    });
    for o in [-1., 1.] {
        b.face(key, d + o * (wide / 2. + 0.005), x, f + 0.98, SIDE[0], SIDE[1], if o < 0. { 0. } else { js::PI }, WHITE, 0.);
    }
}
/// A black front with one tall pane, for a machine `wide` metres across.
pub fn spirals(b: &Batch, d: f64, x: f64, s: f64, f: f64, wide: f64, packets: bool) {
    let yaw = s * HALF;
    // The keys are at the right hand of the viewer.
    let right = s * b.layout_sign(d);
    let across = js::min(PANE[0], wide - 0.28);
    let o = -right * (wide * 0.5 - 0.06 - across * 0.5);
    b.box_(Mat::RUBBER, d, x + s * 0.004, f + 0.95, 0.016, 1.78, wide - 0.03, 0x1b1d20);
    let name = if packets { "Snack pane" } else { "Drinks pane" };
    let key = sheet(b, name, PANE, Some(0.9), |p, w, h| pane(p, w, h, packets));
    b.face(key, d + o, x + s * 0.02, f + 1.12, across, PANE[1], yaw, WHITE, 0.);
    b.box_(Mat::STEEL, d + o, x + s * 0.016, f + 0.29, 0.02, 0.17, across * 0.8, 0x3f4549);
    let keys = d + right * (wide * 0.5 - 0.1);
    b.box_(Mat::STEEL, keys, x + s * 0.016, f + 1.2, 0.02, 0.5, 0.11, 0x33383c);
    b.box_(Mat::LIGHT, keys, x + s * 0.028, f + 1.34, 0.008, 0.06, 0.08, 0x86c0e6);
    b.box_(Mat::RUBBER, keys, x + s * 0.028, f + 1.1, 0.008, 0.14, 0.07, 0x0d0e10);
}

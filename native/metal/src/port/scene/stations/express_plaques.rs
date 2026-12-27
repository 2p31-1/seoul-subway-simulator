//! src/scene/stations/express-plaques.ts
use crate::canvas::{Align, Baseline, Font, Ink, Join, Outline, Pen, css, hex};
use crate::js;
use crate::lines::{Line, Stop};
use crate::material::WEB_LOOK;
use crate::scene::geometry::{PI, WRAP_ANGLE, random};
use crate::scene::korean_signs::{same, station_font};
use crate::scene::sign_readings::readings;
use crate::scene::station_plaques::{INK, Panel, WHITE, arrow, pill, spread};

// Name panels of the Shinbundang line and GTX-A, drawn from the photographs
// listed in docs/seoul-shinbundang-platforms.md and docs/seoul-gtx-platforms.md.
// The backgrounds are new patterns in the observed colours.
const DIM: Ink = hex(0x8d8f94);
const PLAIN: u32 = 0xe9e9e6;

#[allow(clippy::too_many_arguments)]
fn write(p: &Pen, t: &str, x: f64, y: f64, size: f64, w: f64, color: Ink, weight: u16, align: Align) {
    p.set_fill_style(color);
    p.set_font(Font::new(station_font(false, t), weight, size));
    p.set_text_align(align);
    p.set_text_baseline(Baseline::Middle);
    p.fill_text(t, x, y, w);
}
#[allow(clippy::too_many_arguments)]
fn text(p: &Pen, t: &str, x: f64, y: f64, size: f64, w: f64, color: Ink, weight: u16) {
    write(p, t, x, y, size, w, color, weight, Align::Center);
}
fn reading(name: &str) -> &'static str {
    readings(name).unwrap_or_default()
}
fn hanja(name: &str) -> &'static str {
    reading(name).split("   ").next().unwrap_or_default()
}
fn spaced(name: &str) -> String {
    if js::length(name) == 2 { spread(name, "   ") } else { name.to_string() }
}
/// Institutions named below the station on the panels.
fn aside(code: &str) -> Option<(&'static str, &'static str)> {
    Some(match code {
        "D08" => ("서초구청", "Seocho-gu Office"),
        "D09" => ("매헌", "Maeheon"),
        "D11" => ("판교테크노밸리", "Pangyo Techno Valley"),
        "D13" => ("분당서울대병원", "Seoul National University Bundang Hospital"),
        "D18" => ("아주대", "Ajou Univ."),
        "D19" => ("경기대", "Kyonggi Univ."),
        _ => return None,
    })
}
fn latin(s: &Stop) -> String {
    match aside(&s.code) {
        Some((_, english)) => format!("{} ({english})", s.en),
        None => s.en.to_string(),
    }
}
/// The neighbours with the side they are written on.
fn neighbours<'a>(side: f64, prev: Option<&'a Stop>, next: Option<&'a Stop>) -> impl Iterator<Item = (&'a Stop, f64)> {
    [(prev, -side), (next, side)].into_iter().filter_map(|(stop, o)| Some((stop?, o)))
}

/// Background of a panel in its own colours.
#[derive(Clone, Copy)]
struct Art {
    ground: Ink,
    tone: Ink,
    light: Ink,
    board: Ink,
    draw: fn(&Pen, f64, f64, Ink, Ink),
}
fn ring(p: &Pen, x: f64, y: f64, r: f64, width: f64) {
    p.set_line_width(width);
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.stroke();
}
fn dot(p: &Pen, x: f64, y: f64, r: f64) {
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}
fn hexagon(p: &Pen, x: f64, y: f64, r: f64) {
    p.begin_path();
    for i in 0..6 {
        let t = i as f64 * PI / 3.;
        p.line_to(x + r * js::cos(t), y + r * js::sin(t));
    }
    p.close_path();
}
fn honeycomb(w: f64, h: f64, r: f64, paint: impl Fn(f64, f64)) {
    for i in js::upto(0., f64::INFINITY, 1.).take_while(|i| i * r * 1.5 < w + r) {
        for j in js::upto(0., f64::INFINITY, 1.).take_while(|j| j * r * 1.732 < h + r * 2.) {
            paint(i * r * 1.5, (j + i % 2. / 2.) * r * 1.732);
        }
    }
}
/// Long stems that sway and cross, dark over pale, and a rose drawn in turning
/// bows in the lower half (19406, 19078).
fn briars(p: &Pen, w: f64, h: f64, tone: Ink, light: Ink) {
    // A stem: foot, two handles and head, in shares of the sheet, and its width.
    let stem = |q: [f64; 8], wide: f64, ink: Ink| {
        p.set_stroke_style(ink);
        p.set_line_width(wide);
        p.begin_path();
        p.move_to(q[0] * w, q[1] * h);
        p.bezier_curve_to(q[2] * w, q[3] * h, q[4] * w, q[5] * h, q[6] * w, q[7] * h);
        p.stroke();
    };
    stem([0.02, 0.92, 0.3, 0.72, 0.26, 0.56, 0.12, 0.3], 15., light);
    stem([0.94, 0.98, 0.62, 0.8, 0.46, 0.64, 0.3, 0.55], 24., light);
    stem([0.72, 1., 0.84, 0.82, 0.96, 0.7, 1.02, 0.55], 18., light);
    stem([0.3, 0., 0.04, 0.14, 0.16, 0.3, 0.02, 0.44], 12., light);
    stem([0.58, 0.42, 0.78, 0.28, 0.7, 0.14, 0.9, 0.], 13., light);
    // The rose: each bow starts where the last one ended, a little further in.
    let (cx, cy) = (0.63 * w, 0.75 * h);
    let at = |i: f64, r: f64| (cx + r * js::cos(i * PI * 0.4), cy + r * js::sin(i * PI * 0.4));
    p.set_stroke_style(light);
    for i in js::range(0., 15.) {
        let r = 0.3 * w * js::pow(0.86, i);
        let ((x0, y0), (x1, y1), (u, v)) = (at(i, r), at(i + 1., r * 0.86), at(i + 0.5, r * 1.2));
        p.set_line_width(9. - i * 0.4);
        p.begin_path();
        p.move_to(x0, y0);
        p.quadratic_curve_to(u, v, x1, y1);
        p.stroke();
    }
    // Part of another above the name.
    for [x, y, r, from] in [[0.66, 0.2, 0.3, 0.2], [0.6, 0.18, 0.2, 2.4], [0.7, 0.16, 0.13, 4.3]] {
        p.set_line_width(7.);
        p.begin_path();
        p.arc(x * w, y * h, r * w, from, from + 2.1);
        p.stroke();
    }
    stem([0.06, 1., 0.3, 0.8, 0.02, 0.66, 0.14, 0.46], 17., tone);
    stem([0.03, 0.96, 0.18, 0.82, 0.42, 0.68, 0.34, 0.5], 22., tone);
    stem([0.8, 1., 0.74, 0.82, 0.98, 0.7, 0.86, 0.52], 19., tone);
    stem([0.22, 0., 0.32, 0.14, 0.14, 0.28, 0.24, 0.46], 17., tone);
    stem([0.13, 0., 0.08, 0.16, 0.24, 0.26, 0.2, 0.42], 11., tone);
    stem([0.8, 0., 0.72, 0.14, 0.94, 0.28, 0.86, 0.46], 16., tone);
}
/// Crooked pale trunks that fork upwards, thin darker stems between them
/// (18855).
fn forks(p: &Pen, w: f64, h: f64, tone: Ink, light: Ink) {
    let rng = random(1010.);
    // A bough from its foot to its head, in shares of the sheet, that bends twice.
    let bough = |[x0, y0, x1, y1]: [f64; 4], wide: f64, sway: f64, ink: Ink| {
        let (dx, dy) = ((x1 - x0) * w, (y1 - y0) * h);
        p.set_stroke_style(ink);
        p.set_line_width(wide);
        p.begin_path();
        p.move_to(x0 * w, y0 * h);
        p.bezier_curve_to(x0 * w + dx * 0.33 + sway, y0 * h + dy * 0.33, x0 * w + dx * 0.66 - sway, y0 * h + dy * 0.66, x1 * w, y1 * h);
        p.stroke();
    };
    for x in [0.06, 0.13, 0.33, 0.52, 0.76, 0.9] {
        let lean = (rng.next() - 0.5) * 0.08;
        bough([x, 1., x + lean, 0.], 13. + rng.next() * 8., (rng.next() - 0.5) * 70., tone);
    }
    // A trunk in two lengths, a branch from the joint and one higher up.
    for [foot, joint, wide] in [[0.3, 0.2, 34.], [0.68, 0.66, 58.], [0.84, 0.88, 30.]] {
        let k = if foot < 0.5 { -1. } else { 1. };
        bough([foot, 1., joint, 0.55], wide, 45. * k, light);
        bough([joint, 0.56, joint - 0.05 * k, 0.], wide * 0.75, -50. * k, light);
        bough([joint, 0.58, joint - 0.24 * k, 0.04], wide * 0.45, 60. * k, light);
        bough([joint - 0.03 * k, 0.3, joint + 0.13 * k, 0.], wide * 0.3, -30. * k, light);
    }
}
/// Leaning purple tiles that widen towards the middle.
fn leaning(p: &Pen, w: f64, h: f64, tone: Ink, light: Ink) {
    for j in (0..).take_while(|&j| j as f64 * 47. < h) {
        for i in -1..9 {
            let (u, v) = (i as f64, j as f64);
            let x = u * w / 7.5 + (v - 9.) * 2.1;
            let q = w / 7.5 * (0.62 + 0.12 * js::sin(v * 0.5 + u));
            p.set_fill_style(if (i + j) % 3 != 0 { tone } else { light });
            p.begin_path();
            p.move_to(x, v * 47. + 5.);
            p.line_to(x + q, v * 47. + 1.);
            p.line_to(x + q - 5., v * 47. + 36.);
            p.line_to(x - 7., v * 47. + 39.);
            p.fill();
        }
    }
}
fn cells(p: &Pen, w: f64, h: f64, tone: Ink, light: Ink) {
    let rng = random(906.);
    honeycomb(w, h, 62., |x, y| {
        let k = rng.next();
        if k < 0.62 {
            p.set_fill_style(if k < 0.36 { tone } else { light });
            hexagon(p, x, y, 60.);
            p.fill();
        }
        p.set_stroke_style(hex(0x7fb0b8));
        p.set_line_width(1.6);
        hexagon(p, x, y, 62.);
        p.stroke();
    });
}
fn hoops(p: &Pen, w: f64, h: f64, tone: Ink, light: Ink) {
    for [x, y, r, t] in [[0.2, 0.16, 95., 9.], [0.18, 0.82, 120., 13.], [0.74, 0.9, 82., 8.], [0.86, 0.3, 54., 5.], [0.55, 0.62, 150., 4.]] {
        p.set_stroke_style(if t == 5. { light } else { tone });
        ring(p, x * w, y * h, r, t);
    }
}
fn grids(p: &Pen, w: f64, h: f64, tone: Ink, _: Ink) {
    p.set_fill_style(tone);
    // Five grids of squares, two of them fine and faint (photograph 18854):
    // corner, pitch, turn, columns, rows and strength.
    for ([x, y, q, t], [n, m], ink) in [
        ([0.56, 0.143, 0.029, -0.32], [10, 12], 0.5),
        ([0.4, 0.195, 0.0115, 0.14], [10, 10], 0.35),
        ([0.2, 0.63, 0.0125, 0.72], [9, 9], 0.35),
        ([-0.03, 0.712, 0.029, 0.12], [13, 13], 0.75),
        ([0.424, 0.7, 0.038, -0.28], [18, 16], 1.),
    ] {
        let pitch = q * w;
        let side = pitch * 0.64;
        p.save();
        p.set_global_alpha(ink);
        p.translate(x * w, y * h);
        p.rotate(t);
        for i in 0..n {
            for j in 0..m {
                p.fill_rect(i as f64 * pitch, j as f64 * pitch, side, side);
            }
        }
        p.restore();
    }
}
fn ripples(p: &Pen, w: f64, h: f64, tone: Ink, light: Ink) {
    for (x, y, n) in [(0.12, 0.9, 5), (0.86, 0.78, 5), (0.6, 0.12, 3), (0.88, 0.36, 4), (0.2, 0.38, 3), (0.42, 0.95, 3)] {
        for i in 1..=n {
            let odd = i % 2 == 1;
            p.set_stroke_style(if odd { tone } else { light });
            ring(p, x * w, y * h, i as f64 * 24., if odd { 4. } else { 9. });
        }
    }
}
fn comb(p: &Pen, w: f64, h: f64, tone: Ink, _: Ink) {
    p.set_stroke_style(tone);
    honeycomb(w, h, 58., |x, y| {
        p.set_line_width(4.);
        hexagon(p, x, y, 52.);
        p.stroke();
    });
}
fn twists(p: &Pen, w: f64, h: f64, tone: Ink, _: Ink) {
    p.set_stroke_style(tone);
    p.set_line_width(7.);
    for i in 0..8 {
        for s in [-1., 1.] {
            p.begin_path();
            for y in js::through(0., h, 12.) {
                p.line_to((i as f64 + 0.5) * w / 7. + s * w / 28. * js::sin(y / h * PI * 9.), y);
            }
            p.stroke();
        }
    }
}
fn slants(p: &Pen, w: f64, h: f64, tone: Ink, light: Ink) {
    for i in 0..9 {
        let u = i as f64;
        p.set_stroke_style(if i % 2 == 1 { tone } else { light });
        p.set_line_width(3. + (i % 3 * 5) as f64);
        p.begin_path();
        p.move_to(0., h * (0.04 + u * 0.13));
        p.line_to(w, h * (u * 0.13 - 0.09 + (i % 2) as f64 * 0.05));
        p.stroke();
    }
}
/// Pale hexagons two across the sheet, two cells wide and three tall, tip to
/// tip up each column with plain ground between the columns. Fine lines of the
/// ground cross them: upright, level and both ways aslant (34172, 6791).
fn petals(p: &Pen, w: f64, h: f64, tone: Ink, _: Ink) {
    // The side of one cell of the lines, and the tip of the first whole hexagon.
    let c = w / 5.;
    let top = 0.6 * c;
    p.set_fill_style(tone);
    for j in (-1..).take_while(|&j| top + j as f64 * 3. * c < h) {
        for x in [c, 4. * c] {
            let y = top + j as f64 * 3. * c;
            p.begin_path();
            p.move_to(x, y);
            for (u, v) in [(1., 1.), (1., 2.), (0., 3.), (-1., 2.), (-1., 1.)] {
                p.line_to(x + u * c, y + v * c);
            }
            p.close_path();
            p.fill();
        }
    }
    p.set_stroke_style(hex(0xa45f2c));
    p.set_line_width(3.);
    let line = |x0: f64, y0: f64, x1: f64, y1: f64| {
        p.begin_path();
        p.move_to(x0, y0);
        p.line_to(x1, y1);
        p.stroke();
    };
    for i in 1..5 {
        line(i as f64 * c, 0., i as f64 * c, h);
    }
    for k in (-6..).take_while(|&k| top + k as f64 * c < h + w) {
        let y = top + k as f64 * c;
        line(0., y, w, y);
        line(0., y, w, y + w);
        line(0., y, w, y - w);
    }
}
fn targets(p: &Pen, w: f64, h: f64, tone: Ink, light: Ink) {
    let s = w / 4.;
    for j in (0..).take_while(|&j| (j as f64) * s < h + s) {
        for i in 0..5 {
            for r in [0.43, 0.29, 0.15] {
                p.set_stroke_style(if (i * 2 + j) % 5 == 0 { light } else { tone });
                ring(p, (i as f64 + 0.4) * s, (j as f64 + 0.3) * s, s * r, 8.);
            }
        }
    }
}
fn blocks(p: &Pen, w: f64, h: f64, tone: Ink, light: Ink) {
    let rng = random(918.);
    for j in (0..).map(|j| j as f64 * 64.).take_while(|&y| y < h) {
        for i in 0..14 {
            p.set_fill_style(if rng.next() < 0.28 { light } else { tone });
            p.set_global_alpha(0.35 + rng.next() * 0.6);
            p.fill_rect(i as f64 * w / 14. + 3., j + 3., w / 14. - 6., 58.);
        }
    }
    p.set_global_alpha(1.);
}
/// Panel, pattern, second pattern colour and name strip. The lit scene deepens
/// saturated colours, so strong greens, blues and purples start paler here.
/// Panel, pattern, second pattern colour and name strip. The lit scene deepens
/// saturated colours, so strong greens, blues and purples start paler here.
fn art(code: &str) -> Option<Art> {
    let art = |ground, tone, light, board, draw| {
        let [ground, tone, light, board] = [ground, tone, light, board].map(hex);
        Some(Art { ground, tone, light, board, draw })
    };
    match code {
        "D04" => art(0xa68591, 0x43378a, 0x5d4c9b, 0x2d2768, leaning),
        "D06" => art(0x4c8791, 0x1d4c7f, 0x3b7489, 0x143c8a, cells),
        "D08" => art(0xc79d61, 0xd9ba8b, 0xb5813f, 0xa9692b, hoops),
        "D09" => art(0x96529a, 0x54285a, 0xbd62ba, 0x55155a, grids),
        "D10" => art(0x477348, 0x3a6040, 0x87a38f, 0x2a4c2e, forks),
        "D11" => art(0x1240d0, 0x6f9df2, 0x2c60ea, 0x111c66, ripples),
        "D12" => art(0x94699f, 0x452a7e, 0x8f86b6, 0x3a2144, briars),
        "D13" => art(0xb3752c, 0x93601f, 0xc98d45, 0x7f2f20, comb),
        "D14" => art(0x79a06f, 0x5f6b3a, 0x6a8f61, 0x43643f, twists),
        "D15" => art(0x3b7397, 0x5c94b0, 0x33698a, 0x23508a, slants),
        "D16" => art(0xa45f2c, 0xefe2d0, 0xc08a5c, 0x8d6138, petals),
        "D17" => art(0x4aa58e, 0x27796a, 0xa9cfbb, 0x155d4d, targets),
        "D18" => art(0x36405f, 0x4d5a82, 0x7c7f9c, 0x2a3b60, blocks),
        _ => None,
    }
}

/// The picture of a name panel alone, for the walls of the halls. `inks`
/// replaces the ground and both colours of the pattern.
pub(super) fn wall_art(p: &Pen, code: &str, w: f64, h: f64, inks: Option<[u32; 3]>) {
    let Some(Art { ground, tone, light, draw, .. }) = art(code) else { return };
    let [ground, tone, light] = inks.map_or([ground, tone, light], |inks| inks.map(hex));
    p.set_fill_style(ground);
    p.fill_rect(0., 0., w, h);
    draw(p, w, h, tone, light);
}
/// 2011: a glass panel two sheets wide with the name on a dark strip and the
/// neighbours printed on the enamel beside it.
fn wide(stop: Stop, Art { ground, tone, light, board, draw }: Art) -> Panel {
    Panel::new(4.4, 3.04, 1610., 1112., move |p, side, prev, next| {
        p.set_fill_style(hex(PLAIN));
        p.fill_rect(0., 0., 1610., 1112.);
        p.set_fill_style(hex(0x8d8e90));
        for i in 1..5 {
            p.fill_rect(0., 1112. - i as f64 * 227., 1610., 3.);
        }
        p.save();
        p.translate(375., 0.);
        p.begin_path();
        p.rect(0., 0., 860., 1112.);
        p.clip();
        p.set_fill_style(ground);
        p.fill_rect(0., 0., 860., 1112.);
        draw(p, 860., 1112., tone, light);
        p.restore();
        p.set_fill_style(board);
        p.fill_rect(375., 468., 860., 172.);
        p.set_fill_style(hex(0xc42332));
        p.fill_rect(375., 640., 860., 19.);
        p.set_fill_style(hex(0xc9cbcc));
        for x in [396., 805., 1214.] {
            for y in [21., 446., 680., 1090.] {
                dot(p, x, y, 5.);
            }
        }
        let note = |code: &str| aside(code).map_or(String::new(), |(korean, _)| format!(" ({korean})"));
        text(p, &stop.code, 424., 520., 30., 60., WHITE, 500);
        let size = if aside(&stop.code).is_some() { 54. } else { 66. };
        write(p, &(spaced(&stop.name) + &note(&stop.code)), 470., 538., size, 740., WHITE, 600, Align::Left);
        write(p, &latin(&stop), 470., 598., 26., 400., WHITE, 500, Align::Left);
        write(p, hanja(&stop.name), 1210., 598., 24., 200., WHITE, 500, Align::Right);
        for (station, o) in neighbours(side, prev, next) {
            let ahead = same(station, next);
            let x = 805. + o * 611.;
            let c = if ahead { INK } else { hex(0x83868a) };
            text(p, &station.code, x - 112., 524., 18., 40., c, 500);
            write(p, &(station.name.to_string() + &note(&station.code)), x - 84., 530., 34., 190., c, 600, Align::Left);
            write(p, &latin(station), x - 84., 565., 17., 200., c, 500, Align::Left);
            write(p, hanja(&station.name), x - 84., 589., 15., 150., c, 500, Align::Left);
            if ahead {
                arrow(p, x + o * 142., 530., o, 44., c);
            }
        }
    })
}

/// 2016 and 2022: one sheet of glass with a square board holding both neighbours.
fn narrow(stop: Stop, Art { ground, tone, light, board, draw }: Art) -> Panel {
    Panel::new(1.22, 3.04, 448., 1116., move |p, side, prev, next| {
        p.save();
        p.begin_path();
        p.rect(0., 0., 448., 1116.);
        p.clip();
        p.set_fill_style(ground);
        p.fill_rect(0., 0., 448., 1116.);
        draw(p, 448., 1116., tone, light);
        p.restore();
        p.set_fill_style(board);
        p.fill_rect(0., 318., 448., 372.);
        p.set_fill_style(hex(0xa52430));
        p.fill_rect(0., 690., 448., 14.);
        p.set_fill_style(hex(0xc9cbcc));
        for x in [22., 426.] {
            for y in [22., 296., 340., 668., 726., 1094.] {
                dot(p, x, y, 5.);
            }
        }
        let note = aside(&stop.code);
        write(p, &stop.code, 34., 356., 29., 70., hex(0xc3c8d2), 500, Align::Left);
        let (y, size) = if note.is_some() { (410., 62.) } else { (428., 70.) };
        text(p, &spaced(&stop.name), 224., y, size, 390., WHITE, 700);
        if let Some((korean, _)) = note {
            text(p, &format!("({korean})"), 224., 461., 30., 330., WHITE, 600);
            text(p, &latin(&stop), 224., 500., 26., 400., WHITE, 500);
            text(p, hanja(&stop.name), 224., 527., 20., 240., WHITE, 500);
        } else {
            text(p, &format!("{}   {}", latin(&stop), hanja(&stop.name)), 224., 500., 26., 400., WHITE, 500);
        }
        p.set_fill_style(css("#ffffff80"));
        p.fill_rect(223., 556., 2., 104.);
        for (station, o) in neighbours(side, prev, next) {
            let x = 224. + o * 110.;
            let c = if same(station, next) { WHITE } else { css("#ffffff70") };
            text(p, &station.name, x, 582., 38., 190., c, 600);
            text(p, &station.en, x, 618., 19., 190., c, 500);
            text(p, hanja(&station.name), x, 645., 17., 170., c, 500);
        }
    })
}

/// Northern GTX-A: a speech balloon over a dark board with both neighbours.
fn balloon(stop: Stop) -> Panel {
    Panel::new(3.3, 1.21, 1310., 480., move |p, side, prev, next| {
        let slate = hex(0x3a3c41);
        pill(p, 0., 26., 1310., 325., 15., slate);
        for (station, o) in neighbours(side, prev, next) {
            let ahead = same(station, next);
            let x = 662. + o * 471.;
            let c = if ahead { WHITE } else { DIM };
            pill(p, x - 41., 104., 82., 32., 5., c);
            text(p, &station.code, x, 121., 23., 71., slate, 600);
            text(p, &station.name, x, 183., 52., 170., c, 600);
            text(p, &station.en, x, 228., 21., 179., c, 500);
            text(p, reading(&station.name), x, 254., 17., 181., c, 500);
            if ahead {
                arrow(p, x + o * 121., 181., o, 64., WHITE);
            }
        }
        p.set_fill_style(WHITE);
        p.set_stroke_style(hex(0x8a4a80));
        p.set_line_width(13.);
        p.set_line_join(Join::Round);
        let bubble = Outline::svg("M388 10H939Q958 10 958 30V456L864 363H388Q368 363 368 343V30Q368 10 388 10Z");
        p.fill_path(&bubble);
        p.stroke_path(&bubble);
        pill(p, 600., 45., 126., 50., 9., INK);
        text(p, &stop.code, 663., 71., 37., 104., WHITE, 600);
        let name = if js::length(&stop.name) == 2 { spread(&stop.name, " ") } else { stop.name.to_string() };
        text(p, &name, 663., 167., 91., 430., INK, 600);
        text(p, &stop.en, 663., 248., 35., 360., INK, 500);
        text(p, reading(&stop.name), 663., 296., 27., 400., INK, 500);
    })
}

/// Southern GTX-A: a white capsule in a purple ring between dark wings.
fn capsule(stop: Stop) -> Panel {
    Panel::new(3.6, 0.56, 1600., 248., move |p, side, prev, next| {
        let slate = hex(0x40434a);
        pill(p, 0., 41., 1600., 166., 83., slate);
        pill(p, 392., 0., 816., 248., 124., hex(0x8d4a83));
        pill(p, 414., 22., 772., 204., 102., hex(0xefeeec));
        p.set_fill_style(hex(0x8f3f6f));
        dot(p, 507., 124., 62.);
        text(p, &stop.code, 507., 126., 42., 104., WHITE, 600);
        text(p, &spread(&stop.name, " "), 820., 105., 82., 440., INK, 600);
        text(p, &stop.en, 820., 176., 36., 420., INK, 500);
        for (station, o) in neighbours(side, prev, next) {
            let ahead = same(station, next);
            let x = 800. + o * 598.;
            let c = if ahead { WHITE } else { DIM };
            p.set_fill_style(c);
            dot(p, x - 88., 108., 27.);
            text(p, &station.code, x - 88., 109., 17., 46., slate, 600);
            text(p, &station.name, x + 10., 108., 48., 130., c, 600);
            text(p, &station.en, x + 10., 152., 22., 150., c, 500);
            if ahead {
                arrow(p, x + o * 132., 120., o, 54., WHITE);
            }
        }
    })
}

/// Suin–Bundang in amber and Gyeonggang in blue: a capsule with wings for the
/// neighbouring stops. The institutions some boards add in brackets are left out.
fn rail_capsule(stop: Stop, blue: bool, wings: bool) -> Panel {
    let (tone, ahead, behind) = if blue { (hex(0x22459b), WHITE, hex(0xaebbdc)) } else { (hex(0xeaa623), INK, hex(0xfff1cf)) };
    Panel::new(3.6, 0.525, 1536., 224., move |p, side, prev, next| {
        for (station, o) in neighbours(side, prev, next).filter(|_| wings) {
            p.save();
            p.translate(768., 112.);
            p.scale(o, 1.);
            p.set_fill_style(tone);
            p.fill_path(&Outline::svg("M417 -76H690A76 76 0 0 1 690 76H417Q478 0 417 -76Z"));
            p.restore();
            let x = 768. + o * 570.;
            let c = if same(station, next) { ahead } else { behind };
            text(p, &station.code, x, 68., 24., 94., c, 500);
            text(p, &station.name, x, 110., 44., 190., c, 700);
            text(p, &station.en, x, 150., 20., 180., c, 500);
            // The boards of the Gyeonggang Line point to the next stop.
            if blue && same(station, next) {
                arrow(p, 768. + o * 716., 110., o, 40., WHITE);
            }
        }
        pill(p, 335., 4., 866., 216., 108., tone);
        pill(p, 358., 27., 820., 170., 85., WHITE);
        pill(p, 382., 47., 130., 130., 65., tone);
        text(p, &stop.code, 447., 115., 52., 118., ahead, 600);
        if !wings {
            // Name above, romanised name and hanja side by side below it.
            text(p, &spaced(&stop.name), 820., 88., 84., 420., INK, 700);
            text(p, &stop.en, 760., 158., 46., 250., INK, 600);
            text(p, hanja(&stop.name), 975., 158., 42., 170., INK, 500);
            return;
        }
        let (x, size, width) = if js::length(&stop.name) > 3 { (690., 84., 330.) } else { (670., 92., 270.) };
        text(p, &spaced(&stop.name), x, 112., size, width, INK, 700);
        text(p, &stop.en, 1006., 84., 50., 290., INK, 600);
        text(p, hanja(&stop.name), 1006., 146., 42., 260., INK, 500);
    })
}

/// Upright plates of the Suin–Bundang line: number and name above, the
/// neighbours below. They hang on the island columns of Dogok, Bokjeong, Ori
/// and Mangpo and on the walls from Gosaek and at the Incheon end.
#[derive(Clone, Copy)]
struct Upright {
    ground: Ink,
    frame: Ink,
    badge: Ink,
    rule: Ink,
    single: bool,
}
fn upright(code: &str) -> Option<Upright> {
    const AMBER: Ink = hex(0xf2b41d);
    const NAVY: Ink = hex(0x1d2657);
    const RIM: Ink = hex(0xe6a91f);
    let kind = Upright { ground: WHITE, frame: RIM, badge: WHITE, rule: INK, single: false };
    Some(match code {
        "K217" => Upright { ground: AMBER, frame: NAVY, rule: NAVY, ..kind },
        "K241" => Upright { ground: AMBER, frame: hex(0xeeb01c), ..kind },
        "K222" | "K232" => Upright { badge: hex(0xdc9a22), ..kind },
        "K246" | "K247" => Upright { badge: hex(0xe0a025), rule: RIM, single: true, ..kind },
        // The yellow plates with the numbers of before 2020 are gone at this end.
        "K269" | "K270" | "K271" => Upright { frame: hex(0xe08a3c), badge: hex(0xe0843a), rule: WHITE, single: true, ..kind },
        _ => return None,
    })
}
pub fn island_plate(stop: &Stop) -> Option<Panel> {
    let Upright { ground, frame, badge: disc, rule, single } = upright(&stop.code)?;
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        p.set_fill_style(frame);
        p.fill_rect(0., 0., 480., 648.);
        p.set_fill_style(ground);
        p.fill_rect(14., 14., 452., 620.);
        let badge = |code: &str, x: f64, y: f64, r: f64, c: Ink| {
            p.begin_path();
            p.arc(x, y, r, 0., PI * 2.);
            p.set_fill_style(disc);
            p.fill();
            text(p, code, x, y + 1., r * 0.72, r * 1.7, c, 600);
        };
        let apart = |name: &str, gap: &str| if js::length(name) == 2 { spread(name, gap) } else { name.to_string() };
        badge(&stop.code, 240., 88., 58., INK);
        text(p, &apart(&stop.name, "  "), 240., 206., 100., 380., INK, 700);
        text(p, &stop.en, 240., 290., 52., 380., INK, 600);
        text(p, hanja(&stop.name), 240., 348., 38., 240., INK, 500);
        p.set_fill_style(rule);
        p.fill_rect(14., 384., 452., if single { 10. } else { 4. });
        if !single {
            p.fill_rect(238., 384., 4., 250.);
        }
        for (station, o) in neighbours(side, prev, next) {
            let ahead = same(station, next);
            let x = 240. + o * if single { 142. } else { 113. };
            let c = if ahead { INK } else { hex(0xa58c5c) };
            let w = if single { 150. } else { 200. };
            badge(&station.code, x, 436., 34., c);
            text(p, &apart(&station.name, " "), x, 510., 56., w, c, 700);
            text(p, &station.en, x, 564., 27., w, c, 500);
            text(p, hanja(&station.name), x, 602., 25., w * 0.75, c, 500);
            if ahead && single {
                arrow(p, 240., 490., side, 84., INK);
            } else if ahead {
                arrow(p, x + o * 72., 436., o, 46., INK);
            }
        }
    };
    Some(Panel::new(0.86, 1.16, 480., 648., paint))
}

// Bundang stations of 1994 with a tiled wall. The capsule has no wings where
// the amber course above it names the neighbours. Seohyeon's course is blank.
fn lettered(code: &str) -> Option<bool> {
    match code {
        "K221" | "K223" | "K226" | "K230" | "K231" => Some(false),
        "K229" => Some(true),
        _ => None,
    }
}
/// Capsule with the lettered course 1.1 m above it, as one picture.
fn under_course(stop: &Stop, wings: bool) -> Panel {
    let plate = rail_capsule(stop.clone(), false, wings);
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        p.set_fill_style(hex(0xe2b422));
        p.fill_rect(0., 0., 1536., 171.);
        for (station, x, size) in [(prev, 768. - side * 510., 60.), (Some(&stop), 690., 86.), (next, 768. + side * 390., 60.)] {
            let Some(station) = station else { continue };
            p.set_fill_style(WHITE);
            dot(p, x - size * 2., 86., size * 0.62);
            text(p, &station.code, x - size * 2., 87., size * 0.42, size * 1.1, INK, 600);
            text(p, &spaced(&station.name), x, 88., size, size * 2.7, INK, 700);
            text(p, &station.en, x + size * 2.35, 72., size * 0.4, size * 1.9, INK, 500);
            text(p, hanja(&station.name), x + size * 2.35, 106., size * 0.36, size * 1.9, INK, 500);
        }
        if next.is_some() {
            arrow(p, 768. + side * 690., 88., side, 84., INK);
        }
        p.save();
        p.translate(0., 443.);
        (plate.paint)(p, side, prev, next);
        p.restore();
    };
    Panel { lift: Some(0.519), ..Panel::new(3.6, 1.5625, 1536., 667., paint) }
}

/// Seolleung, Hanti, Guryong, Gaepo-dong and Daemosan: a capsule on the amber
/// course, which itself carries the neighbours in the same row.
fn course_capsule(stop: Stop) -> Panel {
    let tone = hex(0xeaa623);
    Panel::new(6., 0.6, 2048., 205., move |p, side, prev, next| {
        p.set_fill_style(tone);
        p.fill_rect(0., 41., 2048., 123.);
        for (station, x) in [(prev, 1024. - side * 715.), (next, 1024. + side * 660.)] {
            let Some(station) = station else { continue };
            p.set_fill_style(WHITE);
            dot(p, x - 190., 102., 46.);
            text(p, &station.code, x - 190., 104., 34., 84., INK, 600);
            text(p, &spaced(&station.name), x - 20., 102., 72., 220., INK, 700);
            text(p, &station.en, x + 165., 84., 28., 140., INK, 500);
            text(p, hanja(&station.name), x + 165., 120., 28., 130., INK, 500);
            if same(station, next) {
                arrow(p, if side > 0. { x + 300. } else { x - 285. }, 102., side, 74., INK);
            }
        }
        pill(p, 624., 0., 800., 205., 102., tone);
        // Cream at Seolleung (3056).
        let ground = if !WEB_LOOK && &*stop.code == "K215" { hex(0xf0dc9a) } else { WHITE };
        pill(p, 646., 22., 756., 161., 80., ground);
        pill(p, 668., 40., 125., 125., 62., tone);
        text(p, &stop.code, 730., 104., 50., 112., INK, 600);
        let long = js::length(&stop.name) > 3;
        let (x, size, room) = if long { (985., 84., 350.) } else { (965., 92., 270.) };
        text(p, &spaced(&stop.name), x, 103., size, room, INK, 700);
        text(p, &stop.en, 1262., 78., if long { 38. } else { 46. }, 220., INK, 500);
        text(p, hanja(&stop.name), 1262., 132., 40., 200., INK, 500);
    })
}

/// Blue strip bent round the canopy posts of Gonjiam and Yeoju: the name one
/// letter under another and the English below.
pub fn strip_wraps(code: &str) -> bool {
    matches!(code, "K415" | "K420")
}
/// Its radius and height.
pub const STRIP: (f64, f64) = (0.169, 0.9);
pub fn post_strip(stop: &Stop) -> Option<Panel> {
    if !strip_wraps(&stop.code) {
        return None;
    }
    let stop = stop.clone();
    let px = 256.;
    let width = STRIP.0 * WRAP_ANGLE;
    let py = js::round(px * STRIP.1 / width);
    Some(Panel::new(width, STRIP.1, px, py, move |p, _, _, _| {
        p.set_fill_style(hex(0x1c4fa8));
        p.fill_rect(0., 0., px, py);
        let step = 130.;
        let top = py * 0.45 - (js::length(&stop.name) as f64 - 1.) * step / 2.;
        for (i, letter) in stop.name.chars().enumerate() {
            text(p, letter.encode_utf8(&mut [0; 4]), px / 2., top + i as f64 * step, 118., 200., WHITE, 600);
        }
        text(p, &stop.en, px / 2., py * 0.8, 46., 220., WHITE, 500);
    }))
}

/// None at Nonhyeon, whose wall panel no photograph shows, and at Gangnam,
/// Seoul Station and Gwanggyo, which have their own boards.
pub fn express_plaque(line: &Line, stop: &Stop) -> Option<Panel> {
    let code = &*stop.code;
    match &*line.code {
        "Kg" => {
            let art = art(code)?;
            let panel = if matches!(code, "D08" | "D09" | "D10" | "D11" | "D12") { wide } else { narrow };
            Some(Panel { panels: Some((0.62, 4., PLAIN)), ..panel(stop.clone(), art) })
        }
        "Kd" => match lettered(code) {
            Some(wings) => Some(under_course(stop, wings)),
            None if matches!(code, "K215" | "K216" | "K218" | "K219" | "K220") => Some(course_capsule(stop.clone())),
            None => (code < "K248" || code > "K268").then(|| rail_capsule(stop.clone(), false, code != "K228")),
        },
        "Kh" => matches!(code, "K409" | "K410" | "K411" | "K414").then(|| rail_capsule(stop.clone(), true, true)),
        route if route.starts_with("Ko") && code != "X106" => {
            Some(if code < "X106" { balloon(stop.clone()) } else { capsule(stop.clone()) })
        }
        _ => None,
    }
}

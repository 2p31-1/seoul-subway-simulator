//! What is printed on the floor before the doors of the underground stations of
//! Line 9, after one close photograph of nearly every station (39354 at Airport
//! Market to 39123 at VHS Medical Center): the car and the door in gold on the
//! middle triangle, a seated or a wheelchair user on an outer one, and in six
//! stations of the first phase a yellow sheet for waiting in four rows.
//!
//! Car 1 is at the end towards VHS Medical Center on both platforms. The door at
//! the near end of the platform for Gaehwa at Sapyeong is 6-2 (7378), and the
//! numbers run on to the right of whoever faces the doors in 48 as well.
//! Sizes are read against the studded tiles of 0.3 m.
use crate::canvas::{Align, Baseline, Cap, Font, LATIN, Pen, css};
use crate::js::PI;
use crate::material::Mat;
use crate::scene::geometry::{Batch, HALF, WHITE};
use crate::scene::korean_signs::station_font;
use crate::scene::stations::{hall_fittings, line2_campus::print};

const GOLD: &str = "#c7ab62";
const INK: &str = "#2b369c";

/// Numbers of six cars with four doors, then the two seats.
const CELL: [f64; 2] = [208., 80.];
const COLUMNS: usize = 4;
const ROWS: usize = 7;
const ELDERLY: usize = 24;
const WHEELCHAIR: usize = 25;
/// Metres to a pixel.
const FINE: f64 = 0.05 / CELL[1];

/// The doors with the yellow sheet. The short ones leave the guiding strip in the
/// middle free. The arrows show two rows on either side going in.
#[derive(Clone, Copy, PartialEq)]
enum Sheet {
    /// Gayang, Yeomchang and Dangsan: 39327, 39309 and 29066.
    Pair,
    /// Deungchon, Noryangjin and Sinnonhyeon: 39313, 39271 and 38362. The ground
    /// of the last two is more orange.
    Whole { orange: bool },
}
fn sheet_of(code: u32) -> Option<Sheet> {
    match code {
        907 | 910 | 913 => Some(Sheet::Pair),
        909 => Some(Sheet::Whole { orange: false }),
        917 | 925 => Some(Sheet::Whole { orange: true }),
        _ => None,
    }
}

fn numbers(p: &Pen, _: f64, _: f64) {
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_fill_style(css(GOLD));
    let middle = |i: usize| [(i % COLUMNS) as f64 * CELL[0] + CELL[0] / 2., (i / COLUMNS) as f64 * CELL[1] + CELL[1] / 2.];
    p.set_font(Font::new(LATIN, 700, 74.));
    for i in 0..ELDERLY {
        let [x, y] = middle(i);
        p.fill_text(&format!("{}-{}", i / 4 + 1, i % 4 + 1), x, y + 4., 190.);
    }
    p.set_stroke_style(css(GOLD));
    p.set_line_cap(Cap::Round);
    let figure = |i: usize, head: [f64; 2], lines: &[(f64, &[[f64; 2]])]| {
        let [x, y] = middle(i);
        p.begin_path();
        p.arc(x + head[0], y + head[1], 8., 0., PI * 2.);
        p.fill();
        for (wide, points) in lines {
            p.set_line_width(*wide);
            p.begin_path();
            for (k, q) in points.iter().enumerate() {
                if k == 0 { p.move_to(x + q[0], y + q[1]) } else { p.line_to(x + q[0], y + q[1]) }
            }
            p.stroke();
        }
    };
    figure(
        ELDERLY,
        [0., -28.],
        &[
            (13., &[[2., -12.], [8., 12.]]),
            (9., &[[6., 14.], [-14., 14.], [-18., 34.]]),
            (10., &[[6., 30.], [26., 30.]]),
            (5., &[[-22., -4.], [-34., 34.]]),
        ],
    );
    figure(WHEELCHAIR, [-4., -28.], &[(9., &[[-4., -12.], [-2., 8.], [16., 8.], [24., 28.]])]);
    let [x, y] = middle(WHEELCHAIR);
    p.set_line_width(5.);
    p.begin_path();
    p.arc(x - 2., y + 16., 19., 0.1 * PI, 1.3 * PI);
    p.stroke();
}

/// A thick arrow of `long` pixels with its middle at `at`, turned by `turn` from
/// pointing up, clockwise.
fn arrow(p: &Pen, at: [f64; 2], long: f64, turn: f64) {
    p.save();
    p.translate(at[0], at[1]);
    p.rotate(turn);
    p.set_stroke_style(css(INK));
    p.set_line_cap(Cap::Butt);
    p.set_line_width(long * 0.17);
    let h = long / 2.;
    p.begin_path();
    p.move_to(0., h);
    p.line_to(0., -h * 0.72);
    p.stroke();
    p.begin_path();
    p.move_to(-h * 0.62, -h * 0.1);
    p.line_to(0., -h * 0.8);
    p.line_to(h * 0.62, -h * 0.1);
    p.stroke();
    p.restore();
}
fn ground(p: &Pen, w: f64, h: f64, color: &str) {
    p.set_fill_style(css("#e9e6d2"));
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(css(color));
    p.fill_rect(5., 5., w - 10., h - 10.);
}
fn left(p: &Pen, w: f64, h: f64) {
    ground(p, w, h, "#dfcb1f");
    for x in [0.27, 0.77] {
        arrow(p, [w * x, h * 0.5], h * 0.78, 0.9);
    }
}
fn right(p: &Pen, w: f64, h: f64) {
    ground(p, w, h, "#dfcb1f");
    for x in [0.23, 0.73] {
        arrow(p, [w * x, h * 0.5], h * 0.78, -0.9);
    }
}
fn whole(p: &Pen, w: f64, h: f64, color: &str) {
    ground(p, w, h, color);
    for (x, turn) in [(0.045, 0.75), (0.125, 0.75), (0.875, -0.75), (0.955, -0.75)] {
        arrow(p, [w * x, h * 0.48], h * 0.62, turn);
    }
    for x in [0.42, 0.5, 0.58] {
        arrow(p, [w * x, h * 0.33], h * 0.42, PI);
    }
    let text = "(네 줄로 서시면 빠르고 편리하게 타실 수 있습니다)";
    p.set_fill_style(css("#3a3550"));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, text), 600, h * 0.17));
    p.fill_text(text, w / 2., h * 0.79, w * 0.36);
}

/// A door by its place along the line, seen from the edge of the platform at `edge`
/// with the floor on the side of `s`.
pub struct Door {
    pub d: f64,
    pub edge: f64,
    pub s: f64,
    pub floor: f64,
}
impl Door {
    /// Tops of the studs and of the prints on them, over the floor.
    pub fn marks(&self, b: &Batch, code: u32, [car, door]: [usize; 2], cars: usize, pad: f64, over: f64) {
        let &Self { d, edge, s, floor } = self;
        // The right hand of whoever faces the doors.
        let hand = s * b.layout_sign(d);
        let y = floor + pad + 2. * over;
        let picture = print(b, "nine-door-numbers", CELL[0] * COLUMNS as f64, CELL[1] * ROWS as f64, numbers);
        let put = |cell: usize, d: f64, u: f64, wide: f64| {
            let (w, h) = (CELL[0] * wide, CELL[1]);
            let [column, row] = [cell % COLUMNS, cell / COLUMNS].map(|v| v as f64);
            let centre = (column + 0.5) / COLUMNS as f64;
            let half = wide / 2. / COLUMNS as f64;
            let at = |o: f64, t: f64| {
                let p = b.coord(d + hand * o * w / 2. * FINE, edge + s * (u - t * h / 2. * FINE), y);
                (p, [centre + o * half, 1. - (row + 0.5 - t / 2.) / ROWS as f64])
            };
            b.quad_uv(picture, [at(-1., -1.), at(1., -1.), at(1., 1.), at(-1., 1.)], WHITE);
        };
        if car <= 6 && (1..=4).contains(&door) {
            put((car - 1) * 4 + door - 1, d, 0.622, 1.);
        }
        // Towards the next car, as at 914, 921, 932 to 934 and 936 to 938. The one
        // for a wheelchair is at 1-4 (39154).
        let to_first = b.course.dir;
        let outer = |way: f64, cell: usize| put(cell, d + way * 0.746, 0.845, 0.55);
        if door == 1 && car > 1 {
            outer(to_first, ELDERLY);
        }
        if door == 4 && car < cars {
            outer(-to_first, ELDERLY);
            if car == 1 {
                outer(to_first, WHEELCHAIR);
            }
        }
        let low = floor + pad + over;
        match sheet_of(code) {
            Some(Sheet::Pair) => {
                for (o, name, draw) in [(-1., "nine-rows-left", left as fn(&Pen, f64, f64)), (1., "nine-rows-right", right as fn(&Pen, f64, f64))] {
                    let sheet = print(b, name, 456., 160., draw);
                    b.face(sheet, d + hand * o * 0.82, edge + s * 0.99, low, 0.57, 0.2, s * HALF, WHITE, -HALF);
                }
            }
            Some(Sheet::Whole { orange }) => {
                let sheet = if orange {
                    print(b, "nine-rows-orange", 1680., 192., |p, w, h| whole(p, w, h, "#e5a52a"))
                } else {
                    print(b, "nine-rows-yellow", 1680., 192., |p, w, h| whole(p, w, h, "#dfcb1f"))
                };
                b.face(sheet, d, edge + s * 1.01, low, 2.1, 0.24, s * HALF, WHITE, -HALF);
            }
            None => {}
        }
    }
}

/// Lit plates in the floor of the first phase, a green arrow to the stairs in a dark
/// frame a little before the doors: 39243, 39235, 23480, 734, 531 and 232. One to a
/// car, which is about 20 m, is an estimate.
pub fn exit_lights(b: &Batch, cars: &[f64], long: f64, edge: f64, s: f64, floor: f64, mid: f64) {
    for car in cars {
        let d = car + long / 2. - 1.1;
        let (x, y) = (edge + s * 1.32, floor + 0.0065);
        // To the reader who faces the doors.
        let to_right = (mid - d) * s * b.layout_sign(d) > 0.;
        let name = if to_right { "nine-floor-exit-right" } else { "nine-floor-exit-left" };
        let plate = hall_fittings::print(b, name, 336., 208., 0.95, |p| {
            p.set_fill_style(css("#17181b"));
            p.fill_rect(0., 0., 336., 208.);
            p.set_fill_style(css("#eefcf8"));
            p.fill_rect(56., 52., 224., 104.);
            let way = if to_right { 1. } else { -1. };
            p.set_stroke_style(css("#1fae7b"));
            p.set_line_width(15.);
            let at = |x: f64| 168. + way * x;
            p.begin_path();
            p.move_to(at(-46.), 104.);
            p.line_to(at(84.), 104.);
            p.stroke();
            p.begin_path();
            p.move_to(at(50.), 70.);
            p.line_to(at(88.), 104.);
            p.line_to(at(50.), 138.);
            p.stroke();
            p.set_fill_style(css("#1fae7b"));
            p.fill_rect(at(-78.) - 14., 78., 28., 52.);
        });
        b.face(plate, d, x, y, 0.42, 0.26, s * HALF, WHITE, -HALF);
    }
}

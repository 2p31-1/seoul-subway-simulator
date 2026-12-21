//! src/train/airport-display.ts. AREX 223. The left and right TCMS pages flank
//! a smaller, hard-key DMI.
use super::cab_speed::express_speed;
use super::geometry::Rect;
use super::tgis::{
    CabState, DISPLAY_HEIGHT, GENERAL_KEYS, boxed, braking, cab_time, car_digits, general_page, powering, rect, round_rect, text,
    text_left, text_right, whole,
};
use crate::canvas::{Ink, Pen, css};
use crate::js;

const WIDTHS: [f64; 3] = [340., 344., 340.];
const OFFSETS: [f64; 3] = [0., 340., 684.];
const fn page(offset: f64, width: f64) -> Rect {
    [(offset + 2.) / 1152., 2. / DISPLAY_HEIGHT, (width - 4.) / 1152., 336. / DISPLAY_HEIGHT]
}
/// Reuse the entire 1024×340 cab strip of the existing display texture.
pub const AIRPORT_SCREENS: [Rect; 3] =
    [page(OFFSETS[0], 340.), page(OFFSETS[1], 344.), page(OFFSETS[2], 340.)];
const WHITE: Ink = css("#f2f5f5");

/// The bar page of the right monitor, filmed on the delivery run
/// (PnVALjQA0xU, 01:58). Its header is the one of the general page.
fn brake_page(p: &Pen, s: &CabState) {
    let back = css("#1b1c1e");
    let green = css("#8fc93a");
    let yellow = css("#f4ee57");
    let n = s.train.count;
    rect(p, 0., 0., 512., 340., back);
    for (x, w) in [(0., 80.), (80., 132.), (212., 146.), (358., 154.)] {
        boxed(p, x, 1., w, 46., css("#53b9c4"), back, 1.);
    }
    text(p, if s.ato { "자동" } else { "수동" }, 40., 25., 25., WHITE, 72.);
    text_left(p, "시각:", 84., 15., 13., WHITE, 40.);
    text_right(p, s.now.map(cab_time).unwrap_or_default(), 208., 15., 14., WHITE, 86.);
    text_left(p, "열차번호:", 84., 34., 13., WHITE, 60.);
    text_right(p, s.number, 208., 34., 14., yellow, 70.);
    text_left(p, "역행:", 218., 15., 13., WHITE, 50.);
    text_right(p, format!("{} %", js::string(powering(s.notch))), 352., 15., 14., WHITE, 70.);
    text_left(p, "제동:", 218., 34., 13., WHITE, 50.);
    text_right(p, format!("{} %", js::string(braking(s.notch))), 352., 34., 14., WHITE, 70.);
    text(p, format!("{} km/h", whole(s.speed)), 435., 25., 22., WHITE, 144.);
    text_left(p, "제동상태", 6., 57., 11., WHITE, 120.);
    let x = 96.;
    let dx = 396. / n;
    p.set_fill_style(css("#f0f3f3"));
    round_rect(p, x, 64., n * dx, 20., [9., 9., 0., 0.]);
    p.fill();
    for (i, name) in car_digits(s.train).iter().enumerate() {
        let u = x + i as f64 * dx;
        let car = s.brakes.and_then(|b| b.cars.get(i));
        let mid = u + dx / 2.;
        if i > 0 {
            rect(p, u, 64., 1., 20., css("#1c1e22"));
        }
        text(p, name, mid, 75., 15., css("#16181c"), dx - 3.);
        let mr = car.map_or(900., |c| c.mr);
        let bc = car.map_or(0., |c| c.bc);
        for (y, h, value, full, color) in [(98., 66., mr, 1000., yellow), (188., 56., bc, 500., green)] {
            rect(p, mid - 14., y, 28., h, css("#3a3d42"));
            rect(p, mid - 14., y + h, 28., -h * js::min(1., value / full), color);
            text(p, whole(value), mid, y + h + 11., 14., WHITE, dx - 3.);
        }
        let motor = car.filter(|c| c.motor);
        let share = motor.map_or("-".to_owned(), |c| format!("{} %", whole(c.regen * 100.)));
        text(p, share, mid, 270., 14., if car.is_some_and(|c| c.regen != 0.) { green } else { WHITE }, dx - 3.);
    }
    for (name, y) in [("MR", 120.), ("BC", 208.), ("회생제동", 270.)] {
        text_right(p, name, 86., y, 14., WHITE, 80.);
    }
    text_right(p, "(kPa)", 86., 137., 11., WHITE, 60.);
    text_right(p, "(kPa)", 86., 225., 11., WHITE, 60.);
    rect(p, 0., 281., 512., 20., css("#a4c93a"));
    let station = format!("{}{}", if s.stopped { "정차역  " } else { "다음역  " }, s.next);
    text(p, station, 256., 292., 14., css("#20260f"), 490.);
    for (u, name) in GENERAL_KEYS {
        boxed(p, u, 303., 69., 35., css("#9fbcf0"), css("#3b62b8"), 1.);
        text(p, name, u + 34.5, 321., 12.5, WHITE, 65.);
    }
}

/// Both monitors keep the shape of a 4:3 screen in their narrower part.
pub fn airport_display(p: &Pen, s: &CabState) {
    for (i, (x, w)) in OFFSETS.into_iter().zip(WIDTHS).enumerate() {
        p.save();
        p.begin_path();
        p.rect(x, 0., w, 340.);
        p.clip();
        p.translate(x, 0.);
        if i == 1 {
            express_speed(p, s, 0.8, w, 120.);
        } else {
            p.scale(w / 512., 1.);
            if i > 0 { brake_page(p, s) } else { general_page(p, s, true) }
        }
        p.restore();
    }
}

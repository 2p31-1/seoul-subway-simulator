//! `decals` of src/train/photo/K2.ts: what is printed on line 2 sets.
use super::carriage_map::ATLAS_HEIGHT;
use super::fleet::{TrainSpec, rear_number};
use super::passenger_art::number;
use super::printing::{PLACARD, Rect, StopLabel};
use crate::canvas::*;
use crate::js;

// A static operator plaque fits in the service slot. The red LED combines
// the train number and destination on a single board.
pub const LOGO: Rect = [770. / 2048., 2. / ATLAS_HEIGHT, 252. / 2048., 124. / ATLAS_HEIGHT];
/// The fifth batch of Dawonsys.
fn newer(f: &TrainSpec) -> bool {
    f.count == 6.
}
pub fn line_two_decals(c: &Pen, f: &TrainSpec, destination: &str, service: &str, code: &str, stops: &[StopLabel]) {
    let refresh = newer(f);
    let draw = |rect: Rect, bg: Ink, paint: &dyn Fn()| {
        let [x, y, w, h] = rect;
        c.save();
        c.translate(x * 2048., y * ATLAS_HEIGHT);
        c.set_fill_style(bg);
        c.fill_rect(-2., -2., w * 2048. + 4., h * ATLAS_HEIGHT + 4.);
        c.scale(w * 2048. / 768., h * ATLAS_HEIGHT / 192.);
        c.begin_path();
        c.rect(0., 0., 768., 192.);
        c.clip();
        c.set_text_baseline(Baseline::Middle);
        c.set_text_align(Align::Center);
        paint();
        c.restore();
    };
    let text = |msg: &str, x: f64, y: f64, px: f64, colour: Ink, max: f64| {
        c.set_fill_style(colour);
        c.set_font(Font::new(&["Noto Sans KR", "Apple SD Gothic Neo", "sans-serif"], 700, px));
        c.fill_text(msg, x, y, max);
    };
    // Use the direction of the actual traversal, including the 243 → 201 wrap.
    let mut title = destination;
    if code == "K2"
        && f.count == 10.
        && stops.len() > 1
        && (destination.is_empty() || destination == stops[0].name || destination == "순환")
    {
        let difference = number(&stops[1].code) - number(&stops[0].code);
        if js::abs(difference) == 1. || js::abs(difference) == 42. {
            title = if difference == 1. || difference == -42. { "내선순환" } else { "외선순환" };
        }
    }
    // The first three or four digits in a row.
    let train = service.split(|c: char| !c.is_ascii_digit()).find(|s| s.len() >= 3).map(|s| &s[..s.len().min(4)]);
    let digits = train.filter(|s| *s != f.number).map_or(String::new(), |s| format!("{s:0>4}"));
    draw(PLACARD.destination, css("#141b20"), &|| {
        let red = if refresh { css("#ff4735") } else { css("#ff513b") };
        text(
            title,
            if !digits.is_empty() { 241. } else { 384. },
            98.,
            if refresh { 153. } else { 132. },
            red,
            if !digits.is_empty() { 447. } else { 710. },
        );
        if !digits.is_empty() {
            text(&digits, 622., 98., if refresh { 139. } else { 119. }, red, 265.);
        }
        c.set_fill_style(css("#13161d72"));
        for v in js::upto(0., 192., 8.) {
            c.fill_rect(0., v, 768., 1.65);
        }
        for u in js::upto(0., 768., 6.) {
            c.fill_rect(u, 0., 1.1, 192.);
        }
    });
    for rear in [false, true] {
        let num = if rear { rear_number(f) } else { f.number.clone() };
        draw(
            if rear { PLACARD.tail_number } else { PLACARD.number },
            if refresh { css("#0ca467") } else { css("#52c99b") },
            &|| {
                c.save();
                c.scale(1.8, 1.);
                text(&num, 384. / 1.8, 98., 163., css("#f5f6f3"), 399.);
                c.restore();
            },
        );
    }
    draw(LOGO, css("#24262a"), &|| {
        c.save();
        c.translate(384., 50.);
        c.scale(1.1, 0.56);
        c.set_fill_style(css("#19479c"));
        c.begin_path();
        c.arc(0., 0., 78., 0., js::PI * 2.);
        c.fill();
        c.transform(1., 0., -0.35, 1., 0., 0.);
        c.set_stroke_style(css("#fff"));
        c.set_line_width(21.);
        c.begin_path();
        c.move_to(66., -44.);
        c.line_to(-20., -44.);
        c.bezier_curve_to(-59., -44., -59., 0., -20., 0.);
        c.line_to(20., 0.);
        c.bezier_curve_to(59., 0., 59., 44., 20., 44.);
        c.line_to(-66., 44.);
        c.stroke();
        c.restore();
        if refresh {
            return;
        }
        c.save();
        c.scale(1.72, 1.);
        text("서울교통공사", 384. / 1.72, 146., 80., css("#ffdc62"), 414.);
        c.restore();
    });
}

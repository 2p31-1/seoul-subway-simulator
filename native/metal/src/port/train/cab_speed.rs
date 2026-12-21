//! src/train/cab-speed.ts: speed and signalling displays beside the train
//! monitors. Dials keep their shape on the glass: the texture is 512×340
//! while each desk has its own width of screen, so `squash` is the ratio by
//! which a circle has to be flattened here.
use super::tgis::{CabState, WIDE, arc, boxed, cab_time, dot, handle, line, rect, ring, text, text_left, text_right, weighted, whole};
use crate::canvas::{Align, Ink, Pen, css};
use crate::js;

const WHITE: Ink = css("#f2f5f5");

/// The distance to the stop as the displays show it, so that a change that
/// cannot be seen does not draw them again.
pub fn shown_distance(m: f64) -> f64 {
    let step = if m >= 1000. {
        50.
    } else if m >= 100. {
        10.
    } else {
        1.
    };
    js::max(0., js::round(m / step) * step)
}
fn opened(s: &CabState) -> bool {
    s.left > 0.01 || s.right > 0.01
}
fn over(s: &CabState) -> bool {
    s.speed > s.limit + 0.4
}
const SEGMENTS: [u8; 10] = [63, 6, 91, 79, 102, 109, 125, 7, 127, 111];
/// Seven-segment figures, right aligned in `count` places.
#[allow(clippy::too_many_arguments)]
fn digits(p: &Pen, n: f64, count: usize, x: f64, y: f64, w: f64, h: f64, on: Ink, off: Ink, t: f64) {
    let s = format!("{:>count$}", whole(n));
    for (i, figure) in s.bytes().take(count).enumerate() {
        let u = x + i as f64 * w * 1.35;
        let mask = if figure == b' ' { 0 } else { SEGMENTS[(figure - b'0') as usize] };
        let c = h / 2.;
        let bars = [
            [2., 0., w - 2., 0.],
            [w, 2., w, c - 2.],
            [w, c + 2., w, h - 2.],
            [2., h, w - 2., h],
            [0., c + 2., 0., h - 2.],
            [0., 2., 0., c - 2.],
            [2., c, w - 2., c],
        ];
        for (j, [a, b, d, e]) in bars.into_iter().enumerate() {
            line(p, if mask & 1 << j != 0 { on } else { off }, t, &[[u + a, y + b], [u + d, y + e]]);
        }
    }
}
fn spun(p: &Pen, cx: f64, cy: f64, squash: f64, draw: impl FnOnce()) {
    p.save();
    p.translate(cx, cy);
    p.scale(1., squash);
    draw();
    p.restore();
}
fn polar(a: f64, r: f64) -> [f64; 2] {
    [js::cos(a) * r, js::sin(a) * r]
}
fn door_mark(p: &Pen, x: f64, y: f64, open: bool, c: Ink) {
    p.set_fill_style(c);
    for d in [-1., 1.] {
        p.begin_path();
        p.move_to(x + d * 20., y);
        p.line_to(x + d * 13., y - 7.);
        p.line_to(x + d * 13., y + 7.);
        p.close_path();
        p.fill();
        p.fill_rect(x + d * (if open { 9. } else { 5. }) - 3., y - 8., 6., 16.);
    }
}

/// Line 2: the pale ATP display, photographed on set 279.
fn pale_speed(p: &Pen, s: &CabState, squash: f64) {
    let cyan = css("#19d8b8");
    let ink = css("#22282c");
    rect(p, 0., 0., 512., 340., css("#b4c0c6"));
    boxed(p, 4., 4., 276., 244., css("#7f8b91"), css("#dfe7ea"), 2.);
    rect(p, 0., 256., 512., 84., css("#f1f5f4"));
    spun(p, 142., 132., squash, || {
        let at = |v: f64| js::PI * (0.83 + js::min(v, 100.) / 100. * 1.34);
        arc(p, 0., 0., 128., css("#8d9aa1"), 9., at(0.), at(100.));
        if s.limit != 0. {
            arc(p, 0., 0., 128., css("#e8402f"), 9., at(s.limit) - 0.03, at(s.limit) + 0.03);
        }
        for v in js::through(0., 100., 10.) {
            let major = v % 20. == 0.;
            let a = at(v);
            line(p, ink, if major { 2.5 } else { 1.5 }, &[polar(a, 122.), polar(a, if major { 106. } else { 113. })]);
            if major && v != 0. {
                let [x, y] = polar(a, 86.);
                weighted(p, js::string(v), x, y, 20., ink, 48., Align::Center, 500);
            }
        }
        let a = at(s.speed);
        let [x, y] = polar(a, 111.);
        let [u, v] = polar(a + js::PI / 2., 6.);
        p.begin_path();
        p.move_to(u, v);
        p.line_to(x * 0.88 + u, y * 0.88 + v);
        p.line_to(x, y);
        p.line_to(x * 0.88 - u, y * 0.88 - v);
        p.line_to(-u, -v);
        p.close_path();
        p.set_fill_style(css("#ffe81c"));
        p.fill();
        p.set_stroke_style(css("#7a7420"));
        p.set_line_width(1.5);
        p.stroke();
        dot(p, 0., 0., 19., css("#30363a"));
    });
    text(p, format!("{} km/h", whole(s.speed)), 142., 220., 21., ink, 130.);
    let edge = css("#6d797f");
    boxed(p, 290., 6., 40., 24., edge, cyan, 2.);
    text(p, or_dash(s.limit), 310., 19., 17., ink, 36.);
    text(p, "km/h", 350., 19., 11., ink, WIDE);
    // Distance to the stopping point on the logarithmic scale of the real display.
    boxed(p, 292., 36., 24., 208., edge, css("#f6f9f9"), 2.);
    let at = |m: f64| 241. - 202. * js::log(js::max(1., js::min(750., m))) / js::log(750.);
    for m in [750., 500., 200., 100., 50., 20., 10., 5., 2., 1.] {
        line(p, ink, 1.5, &[[318., at(m)], [324., at(m)]]);
        text_left(p, js::string(m), 328., at(m), if m == 500. { 10. } else { 11. }, ink, 30.);
    }
    if s.remaining.is_finite() {
        rect(p, 296., at(s.remaining), 16., 242. - at(s.remaining), css("#3a4348"));
    }
    for i in 0..10 {
        let fill = if i == 5 && opened(s) { css("#ffd23a") } else { cyan };
        boxed(p, 364. + (i % 2) as f64 * 73., 5. + (i / 2) as f64 * 49., 70., 45., edge, fill, 2.);
    }
    text(p, if s.ato { "ATO" } else { "수동" }, 399., 28., 19., ink, 62.);
    text(p, "Y", 472., 28., 20., ink, WIDE);
    door_mark(p, 399., 126., opened(s), css("#1c3a38"));
    text(p, handle(s.notch), 472., 126., 21., ink, 62.);
    if s.limit != 0. && over(s) {
        text(p, "속도초과", 399., 175., 16., css("#c6281c"), 64.);
    }
    if let Some(now) = s.now {
        text_left(p, cab_time(now), 16., 280., 23., ink, 120.);
    }
    text_left(p, "Ver. 1.0.0", 16., 318., 13., css("#5d686d"), 90.);
    let (rim, paper) = (css("#7d888d"), css("#fff"));
    text_left(p, "Destination No", 150., 280., 14., ink, 110.);
    boxed(p, 268., 268., 116., 22., rim, paper, 1.);
    text_right(p, s.next, 378., 280., 13., ink, 106.);
    text_left(p, "Trip No.", 150., 308., 14., ink, 90.);
    boxed(p, 268., 297., 116., 22., rim, paper, 1.);
    text_right(p, s.number, 378., 309., 13., ink, 106.);
    boxed(p, 424., 272., 74., 46., rim, css("#f8fbfa"), 2.);
    text(p, "MENU", 461., 296., 17., ink, 66.);
}
fn or_dash(v: f64) -> String {
    if v != 0. { js::string(v) } else { "-".into() }
}

/// Lines 3 to 5: a dark dial with the figure in the middle, as on set 307.
fn dark_speed(p: &Pen, s: &CabState, squash: f64) {
    let cream = css("#e8dcae");
    let green = css("#7cc65a");
    let amber = css("#f0a53a");
    rect(p, 0., 0., 512., 340., css("#101318"));
    spun(p, 256., 158., squash, || {
        let at = |v: f64| js::PI * (0.75 + js::min(v, 120.) / 80.);
        arc(p, 0., 0., 172., cream, 3., at(0.), at(120.));
        if s.limit != 0. {
            arc(p, 0., 0., 164., css("#d8402f"), 7., at(s.limit), at(120.));
        }
        arc(p, 0., 0., 164., css("#59c25a"), 7., at(0.), at(js::min(s.speed, js::or(s.limit, 120.))));
        for v in js::through(0., 120., 5.) {
            let major = v % 20. == 0.;
            let a = at(v);
            let width = if major {
                4.
            } else if v % 10. != 0. {
                1.5
            } else {
                2.5
            };
            line(p, cream, width, &[polar(a, 158.), polar(a, if major { 136. } else { 146. })]);
            if major {
                let [x, y] = polar(a, 113.);
                text(p, js::string(v), x, y, 21., cream, 50.);
            }
        }
        line(p, amber, 6., &[polar(at(s.speed), 70.), polar(at(s.speed), 154.)]);
        let c = if s.limit != 0. && over(s) { css("#ff5a40") } else { css("#f5f2e4") };
        text(p, whole(s.speed), 0., 4., 66., c, 120.);
        text(p, "km/h", 0., 52., 17., cream, WIDE);
    });
    let lamp = |x: f64, name: &str, on: bool, c: Ink| {
        boxed(p, x, 298., 92., 32., css("#77796f"), if on { c } else { css("#1b1e22") }, 2.);
        text(p, name, x + 46., 315., 17., if on { css("#10140f") } else { css("#8d9084") }, 84.);
    };
    lamp(14., if s.ato { "ATO" } else { "수동" }, true, green);
    lamp(112., &format!("제한 {}", or_dash(s.limit)), true, css("#d8c45a"));
    lamp(308., "출입문", opened(s), css("#f0c13a"));
    lamp(406., &handle(s.notch), s.notch != 0., if s.notch < 0. { amber } else { green });
}

/// Lines 6 to 8: LED segments around a red figure, with a lamp at each code.
fn arc_speed(p: &Pen, s: &CabState, squash: f64) {
    rect(p, 0., 0., 512., 340., css("#17191d"));
    spun(p, 256., 176., squash, || {
        let at = |v: f64| js::PI * (0.7 + js::min(v, 100.) / 100. * 1.6);
        let print = css("#d9d9d2");
        arc(p, 0., 0., 164., css("#c9c9c2"), 1.5, at(0.), at(100.));
        arc(p, 0., 0., 144., css("#c9c9c2"), 1.5, at(0.), at(100.));
        for v in js::upto(0., 100., 2.) {
            let c = if v < js::round(s.speed) { css("#ff5a36") } else { css("#2a2526") };
            arc(p, 0., 0., 154., c, 16., at(v) + 0.008, at(v + 2.) - 0.008);
        }
        for v in js::through(0., 100., 10.) {
            let a = at(v);
            line(p, print, 2., &[polar(a, 144.), polar(a, 132.)]);
            let [x, y] = polar(a, 112.);
            text(p, js::string(v), x, y, 17., print, 40.);
            if v < 20. {
                continue;
            }
            let [u, w] = polar(a, 185.);
            let on = s.limit == v || s.limit > v - 10. && s.limit < v;
            dot(p, u, w, 10., if on { css("#ffc24a") } else { css("#3a3c40") });
            ring(p, u, w, 10., css("#a8a9a4"), 1.5);
        }
        boxed(p, -58., -46., 116., 76., css("#b9b9b2"), css("#120b0c"), 2.);
        digits(p, s.speed, 2, -33., -33., 28., 50., css("#ff3b2c"), css("#2b1215"), 7.);
        text(p, "Km/h", 0., 46., 17., print, WIDE);
        // The six legends below the figure are dark unless their state holds.
        let states = [
            ("ATO", s.ato),
            ("수동", !s.ato),
            ("역행", s.notch > 0.),
            ("제동", s.notch < 0.),
            ("출입문", opened(s)),
            ("비상", s.notch == -9.),
        ];
        for (i, (name, on)) in states.into_iter().enumerate() {
            let x = -50. + (i % 2) as f64 * 52.;
            let y = 60. + (i / 2) as f64 * 22.;
            let lit = match i {
                5 => css("#e23a2a"),
                4 => css("#ffc24a"),
                _ => css("#4fbf63"),
            };
            boxed(p, x, y, 48., 19., css("#8b8c88"), if on { lit } else { css("#1d1f23") }, 1.5);
            text(p, name, x + 24., y + 10., 12.5, if on { css("#0d120e") } else { css("#8b8c88") }, 44.);
        }
    });
}

/// Line 9 and, with blue figures, the Shinbundang line.
fn adu_speed(p: &Pen, s: &CabState, squash: f64, blue: bool) {
    let amber = if blue { css("#ff9a2e") } else { css("#e8dc3a") };
    let grey = css("#8b8d90");
    let note = css("#c9cbcc");
    let lime = css("#dcf03a");
    let doors = if opened(s) { css("#ffc23a") } else { css("#33d6a0") };
    rect(p, 0., 0., 512., 340., css("#0b0c0e"));
    let legend = |name: &str, x: f64, y: f64| text(p, name, x, y, 12.5, note, 84.);
    legend("운전모드", 52., 12.);
    boxed(p, 10., 22., 84., 28., grey, css("#17150c"), 1.);
    text(p, if s.ato { "AUTO" } else { "MCS" }, 52., 37., 22., lime, 78.);
    legend("출입문", 146., 12.);
    boxed(p, 106., 22., 80., 28., grey, css("#17181b"), 1.);
    door_mark(p, 146., 36., opened(s), doors);
    legend("목표거리", 52., 62.);
    boxed(p, 10., 72., 84., 28., grey, css("#17150c"), 1.);
    let far = if s.remaining.is_finite() { js::string(js::round(s.remaining / 10.) * 10.) } else { "----".into() };
    text(p, far, 52., 87., 21., lime, 78.);
    legend("PSD", 146., 62.);
    boxed(p, 106., 72., 80., 28., grey, css("#17181b"), 1.);
    door_mark(p, 146., 86., opened(s), doors);
    let states = [
        ("ATC 1", true),
        ("ATC 2", false),
        ("정차", s.speed < 0.5),
        ("ATO", s.ato),
        ("역행", s.notch > 0.),
        ("제동", s.notch < 0.),
        ("속도초과", s.limit > 0. && over(s)),
        ("비상제동", s.notch == -9.),
    ];
    for (i, (name, on)) in states.into_iter().enumerate() {
        let x = 10. + (i % 2) as f64 * 92.;
        let y = 112. + (i / 2) as f64 * 36.;
        let lit = match i {
            6 | 7 => css("#ff4a38"),
            5 => css("#ffc23a"),
            _ => css("#45e58c"),
        };
        boxed(p, x, y, 84., 29., grey, if on { lit } else { css("#2a2c30") }, 1.);
        text(p, name, x + 42., y + 15., 14.5, if on { css("#10231a") } else { css("#9b9da0") }, 78.);
    }
    boxed(p, 10., 262., 176., 24., grey, css("#1a190c"), 1.);
    text(p, s.next, 98., 275., 16., lime, 166.);
    spun(p, 352., 172., squash, || {
        let max = if blue { 120. } else { 100. };
        let at = |v: f64| js::PI * (0.68 + js::min(v, max) / max * 1.64);
        arc(p, 0., 0., 122., css("#3c4045"), 17., at(0.), at(max));
        arc(p, 0., 0., 131., css("#a6a9ab"), 1.5, at(0.), at(max));
        arc(p, 0., 0., 113., css("#a6a9ab"), 1.5, at(0.), at(max));
        if s.speed > 0.2 {
            arc(p, 0., 0., 122., css("#f4e9f4"), 14., at(0.), at(s.speed));
        }
        if s.limit != 0. {
            line(p, css("#ff3d4a"), 5., &[polar(at(s.limit), 109.), polar(at(s.limit), 136.)]);
        }
        for v in js::through(0., max, 10.) {
            let [x, y] = polar(at(v), 149.);
            text(p, js::string(v), x, y, 14., amber, 34.);
        }
        let red = css("#ff4a5c");
        text(p, "목표속도", 0., -74., 12., note, WIDE);
        boxed(p, -38., -64., 76., 34., grey, css("#170f12"), 1.);
        digits(p, s.limit, 3, -27., -58., 13., 22., red, css("#33181e"), 3.5);
        text(p, "현재속도", 0., -19., 12., note, WIDE);
        boxed(p, -38., -9., 76., 34., grey, css("#0e1514"), 1.);
        let (on, off) = if blue { (css("#4a7dff"), css("#161d38")) } else { (css("#36e08a"), css("#11291f")) };
        digits(p, s.speed, 3, -27., -3., 13., 22., on, off, 3.5);
        text(p, "Km/h", 0., 35., 12., note, WIDE);
        boxed(p, -36., 45., 72., 24., grey, css("#1c0d10"), 1.);
        text(p, if s.notch == -9. { "EMG".into() } else { handle(s.notch) }, 0., 58., 18., red, 64.);
        boxed(p, -36., 76., 72., 24., grey, css("#17150c"), 1.);
        text(p, s.number, 0., 89., 17., lime, 66.);
    });
    if let Some(now) = s.now {
        text(p, cab_time(now), 98., 312., 21., note, 130.);
    }
}

/// Incheon 2: the driverless display of the CBTC, filmed in regular service.
fn driverless_speed(p: &Pen, s: &CabState, squash: f64) {
    let grid = css("#2f3ca8");
    let lime = css("#a8f03a");
    let dark = css("#101116");
    let red = css("#ff4a3a");
    let amber = css("#ffc23a");
    rect(p, 0., 0., 512., 340., dark);
    let rule = |a: [f64; 2], b: [f64; 2]| line(p, grid, 2., &[a, b]);
    rule([96., 0.], [96., 340.]);
    rule([404., 0.], [404., 340.]);
    rule([0., 46.], [512., 46.]);
    rule([0., 268.], [404., 268.]);
    rule([96., 304.], [404., 304.]);
    rule([178., 0.], [178., 46.]);
    rule([300., 0.], [300., 46.]);
    for y in [92., 138., 176., 226.] {
        rule([404., y], [512., y]);
    }
    let docked = s.speed < 0.5 && s.remaining < 1.;
    text_left(p, "Docking Status", 6., 11., 12., WHITE, 88.);
    text(p, if docked { "Docked" } else { "not Docked" }, 50., 31., 15., if docked { lime } else { red }, 88.);
    text_left(p, "Dwell Time", 102., 11., 12., WHITE, 72.);
    text(p, if opened(s) { "Open" } else { "0 sec" }, 138., 31., 16., WHITE, 72.);
    text_left(p, "Train Length", 306., 11., 12., WHITE, 90.);
    text(p, "2-Car", 352., 31., 18., WHITE, 84.);
    text_left(p, "ATP", 412., 11., 12., WHITE, 60.);
    text(p, "Forward", 462., 31., 17., css("#c9ccd4"), 92.);
    text_left(p, "Target Point", 6., 57., 12., WHITE, 84.);
    let far = if s.remaining.is_finite() { format!("{} m", whole(s.remaining)) } else { "-".into() };
    text_right(p, far, 90., 74., 15., css("#ffd23a"), 80.);
    let at = |m: f64| 258. - 164. * (js::min(1000., js::max(0., m)) / 1000.).sqrt();
    for m in [1000., 500., 400., 300., 200., 50., 0.] {
        text_right(p, js::string(m), 46., at(m), 12.5, WHITE, 40.);
        line(p, WHITE, 2., &[[50., at(m)], [60., at(m)]]);
    }
    if s.remaining.is_finite() {
        rect(p, 68., at(s.remaining), 14., 258. - at(s.remaining), WHITE);
    }
    if let Some(now) = s.now {
        text(p, cab_time(now), 48., 322., 16., WHITE, 88.);
    }
    spun(p, 250., 158., squash, || {
        p.scale(0.9, 0.9);
        let a = |v: f64| js::PI * (0.75 + js::min(v, 120.) / 80.);
        for v in js::through(0., 120., 10.) {
            let major = v % 20. == 0.;
            line(p, WHITE, if major { 2.5 } else { 2. }, &[polar(a(v), if major { 84. } else { 90. }), polar(a(v), 102.)]);
            if major && v != 0. {
                let [x, y] = polar(a(v), 66.);
                text(p, js::string(v), x, y, 17., WHITE, 34.);
            }
        }
        if s.limit != 0. {
            arc(p, 0., 0., 116., if over(s) { red } else { amber }, 8., a(0.), a(s.limit));
            line(p, css("#fff"), 5., &[polar(a(s.limit), 104.), polar(a(s.limit), 120.)]);
        }
        line(p, WHITE, 8., &[[0., 0.], polar(a(s.speed), 62.)]);
        line(p, WHITE, 3., &[polar(a(s.speed), 60.), polar(a(s.speed), 84.)]);
        dot(p, 0., 0., 26., WHITE);
        text(p, whole(s.speed), 0., 1., 24., dark, 44.);
    });
    boxed(p, 186., 240., 128., 24., grid, dark, 2.);
    text(p, if s.ato { "Driverless" } else { "Manual" }, 250., 253., 17., lime, 118.);
    let emergency = s.notch == -9.;
    let order = if emergency { "Emergency brake".into() } else { handle(s.notch) };
    text_left(p, order, 110., 287., 16., if emergency { red } else { WHITE }, 280.);
    text_left(p, "Next Platform", 410., 57., 12., WHITE, 98.);
    text(p, s.next, 458., 77., 16., WHITE, 100.);
    text_left(p, "Trip No.", 410., 103., 12., WHITE, 98.);
    text(p, s.number, 458., 123., 16., WHITE, 100.);
    for (name, y) in [("PSD", 148.), ("Train Door", 186.)] {
        text_left(p, name, 410., y, 12., WHITE, 98.);
        for (side, x, mark, at) in [(s.left, 424., "L", 416.), (s.right, 470., "R", 502.)] {
            text(p, mark, at, y + 17., 13., WHITE, WIDE);
            for d in [0., 9.] {
                rect(p, x + d, y + 9., 8., 15., if side > 0.01 { amber } else { lime });
            }
        }
    }
    for (i, name) in ["TCMS", "VOBC 1", "VOBC 2"].into_iter().enumerate() {
        text(p, name, 458., 240. + i as f64 * 22., 16., lime, 96.);
    }
    rect(p, 410., 304., 98., 32., css("#c4c5e4"));
    text(p, "Setup", 459., 321., 16., css("#26283c"), WIDE);
}

/// GTX-A: the ERTMS arrangement, with a planning area on the right. The
/// airport line has the same display with its own scale.
pub fn express_speed(p: &Pen, s: &CabState, squash: f64, width: f64, max: f64) {
    let grey = css("#c9ccd2");
    let dim = css("#3c4148");
    rect(p, 0., 0., width, 340., css("#0e1016"));
    p.save();
    p.scale(width / 512., 1.);
    let bar = |m: f64| 170. * (js::min(4000., js::max(0., m)) / 4000.).sqrt();
    if s.remaining.is_finite() {
        let far = if s.remaining >= 1000. { js::to_fixed(s.remaining / 1000., 1) + "k" } else { whole(s.remaining) };
        text(p, far, 30., 74., 15., grey, 54.);
        rect(p, 30., 260. - bar(s.remaining), 13., bar(s.remaining), grey);
        for i in js::through(0., 10., 1.) {
            let long = i % 5. == 0.;
            line(p, grey, if long { 2.5 } else { 1. }, &[[if long { 12. } else { 18. }, 260. - 17. * i], [24., 260. - 17. * i]]);
        }
    }
    spun(p, 152., 156., squash, || {
        p.scale(0.88, 0.88);
        let at = |v: f64| js::PI * (0.8 + js::min(v, max) / max * 1.4);
        let step = if max > 150. { 50. } else { 30. };
        for v in js::through(0., max, 10.) {
            let major = v % step == 0.;
            line(p, grey, if major { 2.5 } else { 1.5 }, &[polar(at(v), if major { 92. } else { 102. }), polar(at(v), 112.)]);
            if major {
                let [x, y] = polar(at(v), 76.);
                text(p, js::string(v), x, y, 17., grey, 44.);
            }
        }
        let over = s.limit > 0. && over(s);
        let warm = css("#e8782a");
        arc(p, 0., 0., 122., if over { warm } else { css("#9aa0a8") }, 9., at(0.), at(js::or(s.limit, max)));
        if s.limit != 0. {
            let a = at(s.limit);
            line(p, grey, 6., &[polar(a, 108.), polar(a, 127.)]);
        }
        let c = if over { warm } else { css("#dfe1e4") };
        line(p, c, 9., &[[0., 0.], polar(at(s.speed), 62.)]);
        line(p, c, 3.5, &[polar(at(s.speed), 60.), polar(at(s.speed), 100.)]);
        dot(p, 0., 0., 30., c);
        text(p, whole(s.speed), 0., 1., 28., css("#15171c"), 52.);
    });
    boxed(p, 116., 262., 72., 28., css("#6d727b"), css("#171a21"), 1.);
    text(p, handle(s.notch), 152., 277., 19., if s.notch < 0. { css("#ffc23a") } else { grey }, 66.);
    text(p, if s.ato { "ATO" } else { "FS" }, 222., 277., 18., grey, 56.);
    // Planning area: the way ahead up to the stopping point.
    rect(p, 330., 14., 8., 236., grey);
    rect(p, 340., 14., 92., 236., css("#28306e"));
    if s.remaining.is_finite() {
        rect(p, 340., 250. - 1.36 * bar(s.remaining), 92., 1.36 * bar(s.remaining), css("#4150b8"));
    }
    for m in [4000., 2000., 1000., 500., 0.] {
        let y = 250. - 1.36 * bar(m);
        line(p, grey, if m % 4000. != 0. { 1. } else { 2.5 }, &[[290., y], [328., y]]);
        text_right(p, js::string(m), 286., y, 13., grey, 40.);
    }
    for (i, name) in ["Main", "Override", "Data", "Special", "Setup"].into_iter().enumerate() {
        boxed(p, 440., 6. + i as f64 * 50., 70., 47., dim, css("#13161c"), 1.);
        text(p, name, 475., 30. + i as f64 * 50., 14., grey, 64.);
    }
    line(p, dim, 1.5, &[[0., 298.], [512., 298.]]);
    text_left(p, s.next, 10., 317., 17., grey, 170.);
    door_mark(p, 250., 317., opened(s), if opened(s) { css("#ffc23a") } else { css("#7cc65a") });
    if let Some(now) = s.now {
        text_right(p, cab_time(now), 500., 317., 18., grey, 130.);
    }
    p.restore();
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dial {
    Pale,
    Dark,
    Arc,
    Adu,
    AduBlue,
    Driverless,
    Express,
}
impl Dial {
    /// Trains without a photograph of the display keep the common dial.
    pub fn of(code: &str) -> Option<Dial> {
        Some(match code {
            "K2" => Dial::Pale,
            "K3" | "K4" | "K5" => Dial::Dark,
            "K6" | "K7" | "K8" => Dial::Arc,
            "K9" => Dial::Adu,
            "Kg" => Dial::AduBlue,
            "Kb" => Dial::Driverless,
            "Ko" => Dial::Express,
            _ => return None,
        })
    }
    /// Whether the way to the next stop is on it.
    pub fn shows_distance(self) -> bool {
        !matches!(self, Dial::Dark | Dial::Arc)
    }
}
pub fn train_speed(p: &Pen, dial: Dial, s: &CabState, squash: f64) {
    match dial {
        Dial::Pale => pale_speed(p, s, squash),
        Dial::Dark => dark_speed(p, s, squash),
        Dial::Arc => arc_speed(p, s, squash),
        Dial::Adu => adu_speed(p, s, squash, false),
        Dial::AduBlue => adu_speed(p, s, squash, true),
        Dial::Driverless => driverless_speed(p, s, squash),
        Dial::Express => express_speed(p, s, squash, 512., 200.),
    }
}

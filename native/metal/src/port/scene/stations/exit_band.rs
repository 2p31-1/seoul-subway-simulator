//! Words on the emergency panes of the platform doors. Each operator has its
//! own: a yellow piece in the middle of the red bar (Seoul Metro 1 to 4 and
//! Shinbundang), one white line along the bar (Korail, Seohae, GTX-A, Line 9,
//! Ui-Sinseol), a red plate at the end of the bar (Seoul Metro 5 to 8, Sillim).
//! Incheon has its prints in `incheon_screens`, the Goldline in `goldline`.
use super::line2_campus::print;
use crate::canvas::{Align, Baseline, Font, Pen, css};
use crate::js::{min, round};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, HALF, WHITE};
use crate::scene::korean_signs::station_font;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Words {
    /// Dark words on a yellow piece in the middle of the bar.
    Middle,
    /// The exit in three languages, white on the bar.
    Names,
    Nine,
    Ui,
    /// Red plate of two lines at the end next to the door.
    Plate,
}

/// The words of a station, or none where no photograph shows them: the airport
/// railway (19371, 525), Uijeongbu (447) and the maglev (1005). A station
/// without a photograph has those of its operator, which is an estimate.
pub fn words(route: &str, id: &str, korail: bool) -> Option<Words> {
    if WEB_LOOK {
        return None;
    }
    // Korail has yellow pieces at some stations: 24938, 243, 752, 205, 87, 368, 7290.
    if korail && matches!(id, "120" | "143" | "P143" | "K313" | "K225" | "K245" | "439") {
        return Some(Words::Middle);
    }
    match route.as_bytes() {
        // 28451, 10, 850, 20121, 501, 777.
        [b'K', b'1'..=b'4', ..] if !korail => Some(Words::Middle),
        // 117, 119, 999, 961, 582.
        [b'K', b'g'] => Some(Words::Middle),
        // 72, 20, 785, 29, 358, 20626, 90, 628, 23903, 2148.
        [b'K', b'1' | b'3' | b'4' | b'c' | b'd' | b'f' | b'h' | b'i' | b'o', ..] => Some(Words::Names),
        // 7, 233, 496.
        [b'K', b'9', ..] => Some(Words::Nine),
        // 408, 964, 1071.
        [b'K', b'l'] => Some(Words::Ui),
        // 103, 28803.
        [b'K', b'n'] => Some(Words::Plate),
        _ => None,
    }
}
/// Whether a notice with a red head hangs over the handle: 628, 28 and 515 on
/// the Seohae Line, 953 and 89 at the Gyeongchun Line, 18829 at Pangyo, 121,
/// 415, 416, 124, 125 and 126 on GTX-A.
pub fn has_notice(route: &str) -> bool {
    !WEB_LOOK && matches!(route.as_bytes(), [b'K', b'f' | b'h' | b'i' | b'o', ..])
}

fn text(p: &Pen, words: &str, color: &str, x: f64, y: f64, size: f64, wide: f64) {
    p.set_fill_style(css(color));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, words), 700, size));
    p.fill_text(words, x, y, Some(wide));
}
fn fill(p: &Pen, color: &str, y: f64, h: f64) {
    p.set_fill_style(css(color));
    p.fill_rect(0., y, p.width(), h);
}
fn middle(p: &Pen, w: f64, h: f64) {
    fill(p, "#e9bd3c", 0., h);
    text(p, "비상시 사용하는 문", "#2b2220", w / 2., h / 2. + 2., h * 0.74, w * 0.8);
}
fn names(p: &Pen, w: f64, h: f64) {
    text(p, "비상문   EMERGENCY EXIT DOOR   非常門", "#f6f0ee", w / 2., h / 2. + 2., h * 0.8, w * 0.96);
}
fn nine(p: &Pen, w: f64, h: f64) {
    text(p, "비상시 사용하는 문입니다", "#f6f0ee", w / 2., h / 2. + 2., h * 0.8, w * 0.96);
}
fn ui(p: &Pen, w: f64, h: f64) {
    text(p, "Emergency Exit   비상시 사용하는 문입니다", "#f6f0ee", w / 2., h / 2. + 2., h * 0.8, w * 0.96);
}
fn plate(p: &Pen, w: f64, h: f64) {
    fill(p, "#b3262c", 0., h);
    text(p, "비상문", "#ffffff", w / 2., h * 0.4, h * 0.5, w * 0.8);
    text(p, "Emergency Door", "#ffffff", w / 2., h * 0.8, h * 0.18, w * 0.8);
}
fn notice(p: &Pen, w: f64, h: f64) {
    fill(p, "#f1ead0", 0., h);
    fill(p, "#c02a30", 0., h * 0.33);
    text(p, "비상문", "#ffffff", w / 2., h * 0.13, h * 0.17, w * 0.8);
    text(p, "EXIT", "#ffffff", w / 2., h * 0.27, h * 0.08, w * 0.6);
    p.set_fill_style(css("#4c4a46"));
    for i in 0..4 {
        p.fill_rect(w * 0.1, h * (0.42 + 0.14 * f64::from(i)), w * if i == 3 { 0.5 } else { 0.8 }, h * 0.035);
    }
}

/// Print on the bar `h` high whose middle is `y`. `q` is the middle of the
/// glass, `l` the length of the pane and `o` the end next to the door.
#[allow(clippy::too_many_arguments)]
pub fn on_bar(b: &Batch, words: Words, d: f64, q: f64, s: f64, y: f64, h: f64, l: f64, o: f64) {
    let bar = |name: &'static str, w: f64, draw: fn(&Pen, f64, f64)| print(b, name, 1024., round(1024. * 0.045 / w), draw);
    let (key, wide, high) = match words {
        Words::Middle => (bar("exit band middle", 0.5, middle), 0.5, 0.045),
        Words::Names => (bar("exit band names", 0.85, names), 0.85, 0.045),
        Words::Nine => (bar("exit band nine", 0.7, nine), 0.7, 0.045),
        Words::Ui => (bar("exit band ui", 0.85, ui), 0.85, 0.045),
        Words::Plate => {
            if l > 0.7 {
                plate_at(b, d, q, s, y, l, o);
            }
            return;
        }
    };
    // Shrink both ways, so that letters keep their shape.
    let k = min(1., min(h / high, (l - 0.2) / wide));
    if l > 0.7 {
        b.face(key, d, q + s * (0.019 + b.print_gap(d)), y, wide * k, high * k, s * HALF, WHITE, 0.);
    }
}
/// Red plate with the word at the end `o` of a pane.
#[allow(clippy::too_many_arguments)]
pub fn plate_at(b: &Batch, d: f64, q: f64, s: f64, y: f64, l: f64, o: f64) {
    let key = print(b, "exit band plate", 384., 192., plate);
    b.face(key, d + o * (l / 2. - 0.19), q + s * (0.021 + b.print_gap(d)), y, 0.22, 0.11, s * HALF, WHITE, 0.);
}
/// The notice over the handle, `y` its middle.
pub fn notice_at(b: &Batch, d: f64, q: f64, s: f64, y: f64, l: f64, o: f64) {
    if l > 0.7 {
        let key = print(b, "exit band notice", 240., 288., notice);
        b.face(key, d + o * (l / 2. - 0.14), q + s * 0.024, y, 0.15, 0.18, s * HALF, WHITE, 0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_operator_has_its_own_words() {
        for (route, id, korail, want) in [
            ("K2", "205", false, Some(Words::Middle)),
            ("K3", "309", true, Some(Words::Names)),
            ("K4", "438", true, Some(Words::Names)),
            ("K4", "439", true, Some(Words::Middle)),
            ("Kd", "K213", true, Some(Words::Names)),
            ("Kg", "D10", false, Some(Words::Middle)),
            ("Ko", "X110", false, Some(Words::Names)),
            ("K9", "927", false, Some(Words::Nine)),
            ("Kl", "S111", false, Some(Words::Ui)),
            ("Kn", "S402", false, Some(Words::Plate)),
            ("Ke", "A02", false, None),
        ] {
            assert_eq!(words(route, id, korail), want.filter(|_| !WEB_LOOK), "{route}/{id}");
        }
    }
}

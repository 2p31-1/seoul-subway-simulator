//! The way down from the ticket halls of Line 9, after one photograph of nearly
//! every station (32430 at Airport Market to 32296 at VHS Medical Center). None
//! has the low tiled parapet of the common hall. The flights go down between
//! whole walls, or behind glass between steel posts on a granite kerb. Bright
//! tubes follow the steps down the wall, or short lamps come down it in stages.
//! Heights are read against the panels of the walls and the handrails.
use crate::canvas::{Align, Baseline, Font, Pen, css};
use crate::geom::{Color, Shade};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Flight, Hall, RISER};
use crate::scene::geometry::{Batch, HALF, P, P3, PI, WHITE};
use crate::scene::korean_signs::station_font;
use crate::scene::platform_finish::{PAVING, PAVING_PITCH};
use crate::scene::stations::hall_fittings::print;

/// Drop of the flights for a metre along the hall.
const FALL: f64 = RISER / 0.292;
/// Thickness of the walls beside a flight.
const THICK: f64 = 0.24;
const KERB: f64 = 0.28;
/// Nearer to the wall of the hall than this a flight needs no side of its own.
const NEAR: f64 = 0.3;
/// Granite along the foot of the walls, over the black skirting.
pub const DADO: u32 = 0xa9a7a1;
pub const DADO_TOP: f64 = 0.62;

#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// Walls up to the ceiling: 32415, 32405, 32401, 32397, 32393, 32388, 32384,
    /// 32380, 32376, 32363 and 32347. At 905, 909, 911, 912 and 917 only the
    /// end of the wall is in the picture.
    Walls,
    /// Glass above a lower handrail: 30260, 32425, 32410, 32367, 32359, 32351,
    /// 32343 and 31959. Saetgang (32041) is too dark to tell.
    Glass,
    /// Glass under a round top rail: 32335, 32331, 32309, 32621 and 32296. The
    /// others from Eonju on follow them.
    Rail,
}
fn way(id: &str) -> Way {
    match id {
        "905" | "907" | "908" | "909" | "910" | "911" | "912" | "914" | "917" | "919" | "922" => Way::Walls,
        _ if id > "925" => Way::Rail,
        _ => Way::Glass,
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Lamps {
    /// 32430, 32425, 32415, 32410, 32405, 32401, 32397, 32393, 32388, 32380,
    /// 32367, 32347, 32343, 32339, 32335 and 32317.
    Slanted,
    /// 32376, 32363, 32359, 32351, 31176 and 31166.
    Staged,
    None,
}
fn lamps(id: &str) -> Lamps {
    match id {
        "903" | "904" | "905" | "906" | "907" | "908" | "909" | "910" | "911" | "914" | "918" | "922" | "924" | "928" | "929" | "933" => Lamps::Slanted,
        "917" | "919" | "920" | "921" | "926" | "927" => Lamps::Staged,
        _ => Lamps::None,
    }
}
/// Halls with granite along the foot of the walls: all of the first phase, and
/// 31176 and 31166 after it.
pub fn granite_foot(id: &str) -> bool {
    !WEB_LOOK && id <= "927"
}

/// What the walls of the hall are made of.
pub struct Finish {
    pub key: Mat,
    pub pitch: f64,
    pub color: Color,
    pub foot: u32,
    pub top: f64,
}
/// What the common hall has to leave out for these flights.
pub fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code.starts_with("K9")
}

fn across<'a>(b: &Batch, key: Mat, d: f64, [l, r]: [f64; 2], [low, high]: [f64; 2], color: impl Into<Shade<'a>>, pitch: f64) {
    if r - l > 0.005 {
        b.quad(key, b.coord(d, l, low), b.coord(d, l, high), b.coord(d, r, high), b.coord(d, r, low), color, pitch);
    }
}

/// The sides of the openings in the floor. False where the common ones stay.
pub fn wells(b: &Batch, id: &str, hall: &Hall, wells: &[[f64; 2]], holes: &[[f64; 2]], look: &Finish, ads: &[Mat]) -> bool {
    if !ours(b) {
        return false;
    }
    let y = hall.y;
    let kind = way(id);
    let mut shown = 0;
    for (i, &[u, v]) in wells.iter().enumerate() {
        // People come out at `mouth` and walk on along `e`.
        let (shut, mouth, e) = if i > 0 { (v, u, -1.) } else { (u, v, 1.) };
        for &[l, r] in holes {
            let near = [l - hall.left < NEAR, hall.right - r < NEAR];
            for (k, (x, s)) in [(l, -1.), (r, 1.)].into_iter().enumerate() {
                b.sweep(Mat::BASE, u, v, &[P(x, y - 0.55), P(x, y)], 0xb9b7b2, 1., 3.2);
                if near[k] {
                    continue;
                }
                if kind == Way::Walls {
                    wall(b, [u, v], x, s, y, look);
                    let block = if matches!(id, "908" | "919" | "922") { (hall.right - hall.left) * 0.34 - 3.5 } else { 0. };
                    let out = x + s * THICK;
                    across(b, look.key, mouth, [js::min(x, out), js::max(x, out)], [y, look.top], look.color, look.pitch);
                    foot(b, mouth + e * 0.01, [js::min(x, out), js::max(x, out)], y, look);
                    if block > 1.2 {
                        // The train of 32401, and upright sheets in 32363 and 32347.
                        let wide = js::min(block, 2.6);
                        let ad = if id == "908" {
                            Some((print(b, "nine-ad-train", 1024., 568., 1.15, train_sheet), [wide - 0.3, (wide - 0.3) * 568. / 1024.]))
                        } else {
                            ads.get(shown % ads.len().max(1)).map(|&key| (key, [js::min(1.5, wide - 0.3); 2]))
                        };
                        screen(b, mouth, e, out, s, wide, y, look, ad);
                        shown += 1;
                    }
                } else {
                    glazed(b, [u, v], x, s, y, kind);
                }
            }
            // The closed end, as far as the wall of the hall.
            let grow = if kind == Way::Walls { THICK } else { KERB };
            let l0 = if near[0] { hall.left } else { l - grow };
            let r0 = if near[1] { hall.right } else { r + grow };
            across(b, Mat::BASE, shut, [l, r], [y - 0.55, y], 0xb9b7b2, 1.);
            if kind == Way::Walls {
                let back = shut - e * THICK;
                across(b, look.key, shut, [l0, r0], [y, look.top], look.color, look.pitch);
                across(b, look.key, back, [l0, r0], [y, look.top], look.color, look.pitch);
                foot(b, back - e * 0.01, [l0, r0], y, look);
            } else {
                closed(b, shut, e, [l0, r0], y, kind);
            }
            for (k, (x, s)) in [(l, -1.), (r, 1.)].into_iter().enumerate() {
                if near[k] || kind == Way::Walls && matches!(id, "907" | "914") {
                    light(b, id, mouth, e, v - u, x, s, y, near[k]);
                }
            }
        }
    }
    true
}
/// Skirting and granite on a sheet across the hall.
fn foot(b: &Batch, d: f64, span: [f64; 2], y: f64, look: &Finish) {
    across(b, Mat::BASE, d, span, [y, y + 0.13], look.foot, 1.);
    across(b, PAVING, d, span, [y + 0.13, y + DADO_TOP], DADO, PAVING_PITCH);
}
fn wall(b: &Batch, [u, v]: [f64; 2], x: f64, s: f64, y: f64, look: &Finish) {
    let out = x + s * THICK;
    for q in [x, out] {
        b.sweep(look.key, u, v, &[P3(q, y, 0.82), P(q, y + 1.2), P3(q, look.top, 0.92)], look.color, look.pitch, 3.2);
    }
    for (q, o) in [(x, -s), (out, s)] {
        b.sweep(Mat::BASE, u, v, &[P(q + o * 0.012, y), P(q + o * 0.012, y + 0.13)], look.foot, 1., 3.2);
        b.sweep(PAVING, u, v, &[P(q + o * 0.008, y + 0.13), P(q + o * 0.008, y + DADO_TOP)], DADO, PAVING_PITCH, 3.2);
    }
}
/// The wall between both ways down faces those who come from the gates with a lit
/// advertisement: 32401, 32363 and 32347. How far it reaches is an estimate that
/// keeps the columns free.
#[allow(clippy::too_many_arguments)]
fn screen(b: &Batch, mouth: f64, e: f64, from: f64, s: f64, wide: f64, y: f64, look: &Finish, ad: Option<(Mat, [f64; 2])>) {
    let to = from + s * wide;
    let span = [js::min(from, to), js::max(from, to)];
    let back = mouth - e * 0.6;
    for (d, o) in [(mouth, e), (back, -e)] {
        across(b, look.key, d, span, [y, look.top], look.color, look.pitch);
        foot(b, d + o * 0.01, span, y, look);
    }
    let (p, q) = (js::min(mouth, back), js::max(mouth, back));
    b.sweep(look.key, p, q, &[P(to, y), P(to, look.top)], look.color, look.pitch, 3.2);
    b.sweep(Mat::BASE, p, q, &[P(to + s * 0.012, y), P(to + s * 0.012, y + 0.13)], look.foot, 1., 3.2);
    b.sweep(PAVING, p, q, &[P(to + s * 0.008, y + 0.13), P(to + s * 0.008, y + DADO_TOP)], DADO, PAVING_PITCH, 3.2);
    if let Some((ad, [long, high])) = ad {
        let mid = (from + to) / 2.;
        b.box_(Mat::RUBBER, mouth + e * 0.05, mid, y + 1.62, long + 0.1, high + 0.1, 0.1, 0x3b3c3e);
        b.face(ad, mouth + e * 0.112, mid, y + 1.62, long, high, if e > 0. { PI } else { 0. }, WHITE, 0.);
    }
}
/// Posts, panes and rails above the kerb, by the kind.
fn heights(kind: Way) -> (f64, f64, [f64; 2]) {
    if kind == Way::Glass { (1.26, 1.3, [0.98, 0.022]) } else { (1.02, 1.08, [1.1, 0.03]) }
}
const POST: u32 = 0xb4b8ba;
const PANE: u32 = 0xb5d3cc;
fn glazed(b: &Batch, [u, v]: [f64; 2], x: f64, s: f64, y: f64, kind: Way) {
    let out = x + s * KERB;
    b.sweep(Mat::PAINT, u, v, &[P(x, y), P(x, y + 0.15), P(out, y + 0.15), P(out, y + 0.05)], 0xc3c0b9, 1., 3.2);
    b.sweep(Mat::RUBBER, u, v, &[P(out, y), P(out, y + 0.05)], 0x2a2b2c, 1., 3.2);
    for d in [u, v] {
        across(b, Mat::PAINT, d, [js::min(x, out), js::max(x, out)], [y, y + 0.15], 0xb9b6af, 1.);
    }
    let (pane, post, [rail, r]) = heights(kind);
    let at = x + s * KERB / 2.;
    b.sweep(Mat::GLASS, u + 0.03, v - 0.03, &[P(at, y + 0.2), P(at, y + pane)], PANE, 1., 3.2);
    // Towards the hall, or on top of the posts.
    let q = if kind == Way::Glass { at + s * 0.07 } else { at };
    b.sweep(Mat::PAINT, u, v, &tube(q, y + rail, r), POST, 1., 3.2);
    let n = js::max(1., js::ceil((v - u) / 1.3));
    for k in js::range_to(0., n) {
        let d = js::min(v - 0.04, js::max(u + 0.04, u + (v - u) * k / n));
        b.box_(Mat::PAINT, d, at, y + (0.15 + post) / 2., 0.07, post - 0.15, 0.03, POST);
    }
}
fn tube(q: f64, h: f64, r: f64) -> Vec<crate::scene::geometry::ProfilePoint> {
    (0..=8).map(|i| PI * f64::from(i) / 4.).map(|a| P(q + r * js::cos(a), h + r * js::sin(a))).collect()
}
fn closed(b: &Batch, shut: f64, e: f64, [l, r]: [f64; 2], y: f64, kind: Way) {
    let (d, mid, wide) = (shut - e * KERB / 2., (l + r) / 2., r - l);
    b.box_(Mat::PAINT, d, mid, y + 0.1, wide, 0.1, KERB, 0xc3c0b9);
    b.box_(Mat::RUBBER, d, mid, y + 0.025, wide, 0.05, KERB, 0x2a2b2c);
    let (pane, post, [rail, rr]) = heights(kind);
    b.box_(Mat::GLASS, d, mid, y + (0.2 + pane) / 2., wide - 0.1, pane - 0.2, 0.012, PANE);
    let q = if kind == Way::Glass { d - e * 0.07 } else { d };
    b.rod(Mat::PAINT, b.coord(q, l + 0.05, y + rail), b.coord(q, r - 0.05, y + rail), rr, POST, 0.);
    let n = js::max(1., js::ceil(wide / 1.3));
    for k in js::range_to(0., n) {
        let x = js::min(r - 0.05, js::max(l + 0.05, l + wide * k / n));
        b.box_(Mat::PAINT, d, x, y + (0.15 + post) / 2., 0.03, post - 0.15, 0.07, POST);
    }
}
/// Lamps on the wall beside a flight, some 2.2 m above the steps. The wall of the
/// hall lies a little behind the lining of the shaft below its floor.
#[allow(clippy::too_many_arguments)]
fn light(b: &Batch, id: &str, mouth: f64, e: f64, long: f64, edge: f64, s: f64, y: f64, outer: bool) {
    const OVER: f64 = 2.2;
    let lift = |t: f64| y + OVER - t * FALL;
    let plane = |t: f64| if lift(t) < y + 0.1 { edge - s * 0.06 } else { edge + if outer { s * 0.03 } else { 0. } };
    match lamps(id) {
        Lamps::Slanted => {
            const TUBE: f64 = 1.22;
            for k in js::range(0., js::floor((long - 0.5) / TUBE)) {
                let (p, q) = (0.3 + k * TUBE, 0.3 + (k + 1.) * TUBE - 0.03);
                let wall = plane(q);
                let at = |t: f64, off: f64| b.coord(mouth - e * t, wall - s * off, lift(t));
                b.rod(Mat::PAINT, at(p, 0.04), at(q, 0.04), 0.05, 0xd9dbda, 0.);
                b.rod(Mat::LAMP, at(p + 0.03, 0.095), at(q - 0.03, 0.095), 0.03, 0xf4f9ff, 0.);
            }
        }
        Lamps::Staged => {
            for t in js::upto(0.7, long - 0.7, 1.9) {
                let wall = plane(t + 0.45);
                b.box_(Mat::PAINT, mouth - e * t, wall - s * 0.03, lift(t), 0.06, 0.17, 0.9, 0xd9dbda);
                b.box_(Mat::LAMP, mouth - e * t, wall - s * 0.068, lift(t), 0.02, 0.13, 0.86, 0xf4f9ff);
            }
        }
        Lamps::None => {}
    }
}

/// Whether a lamp of the ceiling would run into one of the walls.
pub fn in_wall(b: &Batch, id: &str, hall: &Hall, d: f64, x: f64, half: f64) -> bool {
    ours(b) && way(id) == Way::Walls && {
        let along = hall.wells().any(|[u, v]| d > u - 0.7 && d < v + 0.4);
        along && hall.holes().into_iter().flatten().any(|q| q - hall.left > NEAR && hall.right - q > NEAR && js::abs(x - q) < half + THICK + 0.03)
    }
}

/// How a flight is split between fixed stairs and escalators, as nine_station.rs
/// builds them.
#[derive(Clone, Copy)]
pub struct Share {
    /// Middle and width of the fixed stairs.
    pub stairs: Option<[f64; 2]>,
    /// Middle and width of the escalators together, and how many.
    pub belts: Option<([f64; 2], f64)>,
}
impl Share {
    /// Where people walk up or down.
    pub fn walk(&self) -> f64 {
        match (self.stairs, self.belts) {
            (Some([x, _]), _) => x,
            (None, Some(([x, wide], n))) => x - wide / 2. + wide / n / 2.,
            _ => 0.,
        }
    }
}
/// Where the tactile strips before a flight lie: from and to beyond its end,
/// middle and width. The escalators have theirs before the posts.
pub fn pads(share: &Share) -> Vec<[f64; 4]> {
    let mut list = vec![];
    if let Some([x, wide]) = share.stairs {
        list.push([0.3, 0.6, x, wide]);
    }
    if let Some(([x, wide], _)) = share.belts {
        list.push([2.02, 2.32, x, wide]);
    }
    list
}
/// Side of the fixed stairs: away from the wall, as in nine_station.rs.
pub fn away(hall: &Hall, f: &Flight) -> f64 {
    let (l, r) = (f.x - f.width / 2. - hall.left, hall.right - f.x - f.width / 2.);
    if l < NEAR && l < r { 1. } else { -1. }
}

/// Dark plates in the floor of the hall between the posts and the comb, and the
/// granite kerb that parts them from the stairs: 32425, 32410, 32401, 32397,
/// 32393, 32347 and 30230. `at` counts from the last step down the flight.
pub fn landing(b: &Batch, at: &dyn Fn(f64) -> f64, y: f64, [x, wide]: [f64; 2], kerb: Option<f64>) {
    let (p, q) = (at(-1.86), at(-0.98));
    let (p, q) = (js::min(p, q), js::max(p, q));
    b.sweep(Mat::PAINT, p, q, &[P(x - wide / 2., y + 0.004), P(x + wide / 2., y + 0.004)], 0x62666a, 1., 3.2);
    if let Some(k) = kerb {
        let (p, q) = (at(-1.8), at(-0.98));
        b.box_(Mat::PAINT, (p + q) / 2., k, y + 0.085, 0.24, 0.13, js::abs(q - p), 0xc3c0b9);
        b.box_(Mat::RUBBER, (p + q) / 2., k, y + 0.0125, 0.24, 0.025, js::abs(q - p), 0x2a2b2c);
    }
}

/// One broad lit advertisement on the wall between the gates and the way down:
/// 32430, 32425, 32410, 32401, 32376, 32363 and 32351. True where it hangs. The
/// two sheets are our own, flowers on a pale ground (32363, 32351) and a train
/// (32401). The width is read against the panels beside it.
pub fn broad_ad(b: &Batch, id: &str, hall: &Hall) -> bool {
    if !ours(b) || !matches!(id, "903" | "904" | "906" | "908" | "917" | "919" | "921") {
        return false;
    }
    const WIDE: f64 = 3.1;
    const HIGH: f64 = 1.72;
    let trains = matches!(id, "904" | "908" | "917");
    let key = advert(b, trains);
    let (d, x, h) = (hall.gate - 4.45, hall.left, hall.y + 1.72);
    b.box_(Mat::RUBBER, d, x + 0.05, h, 0.1, HIGH + 0.12, WIDE + 0.12, 0x37383a);
    b.face(key, d, x + 0.108, h, WIDE, HIGH, HALF, WHITE, 0.);
    true
}
/// One of the two lit sheets of our own.
pub fn advert(b: &Batch, trains: bool) -> Mat {
    if trains { print(b, "nine-ad-train", 1024., 568., 1.15, train_sheet) } else { print(b, "nine-ad-flowers", 1024., 568., 1.15, flower_sheet) }
}
fn say(p: &Pen, text: &str, x: f64, y: f64, size: f64, ink: &str) {
    p.set_fill_style(css(ink));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, text), 600, size));
    p.fill_text(text, x, y, None);
}
fn dot(p: &Pen, x: f64, y: f64, r: f64, ink: &str) {
    p.set_fill_style(css(ink));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}
fn flower_sheet(p: &Pen) {
    p.set_fill_style(css("#f3f1ec"));
    p.fill_rect(0., 0., 1024., 568.);
    // Blooms along the left edge and at the lower right corner.
    let blooms = [(70., 80., 62.), (180., 60., 44.), (60., 220., 50.), (150., 170., 58.), (40., 350., 46.), (110., 440., 60.), (230., 490., 48.), (930., 490., 66.), (820., 510., 42.), (980., 380., 40.)];
    for (i, &(x, y, r)) in blooms.iter().enumerate() {
        for k in 0..7 {
            let a = f64::from(k) * PI * 2. / 7. + i as f64;
            dot(p, x + js::cos(a) * r * 1.15, y + js::sin(a) * r * 1.15, r * 0.3, ["#7fa36c", "#93b27f"][k as usize % 2]);
        }
        for k in 0..6 {
            let a = f64::from(k) * PI / 3. + i as f64 * 0.7;
            dot(p, x + js::cos(a) * r * 0.55, y + js::sin(a) * r * 0.55, r * 0.46, ["#f4c9cf", "#fbf6e6", "#f0d36b", "#e79ba8"][i % 4]);
        }
        dot(p, x, y, r * 0.3, ["#d98a45", "#e5b437", "#b9713a", "#f3dc8a"][i % 4]);
    }
    say(p, "광고 문의", 590., 220., 118., "#3b3a38");
    say(p, "이 자리에 광고를 싣습니다", 590., 340., 42., "#6a6762");
}
fn train_sheet(p: &Pen) {
    p.set_fill_style(css("#f0eee6"));
    p.fill_rect(0., 0., 1024., 568.);
    for i in 0..9 {
        p.set_fill_style(css(["#e6e2d6", "#ebe8de", "#e1ddd0"][i % 3]));
        let h = 90. + (i * 53 % 7) as f64 * 22.;
        p.fill_rect(460. + i as f64 * 64., 380. - h, 58., h);
    }
    // A train of the line, seen from the side.
    let body = |x: f64, y: f64, w: f64, h: f64, ink: &str| {
        p.set_fill_style(css(ink));
        p.begin_path();
        p.round_rect(x, y, w, h, 12.);
        p.fill();
    };
    body(430., 250., 640., 170., "#d9dadb");
    body(430., 356., 640., 26., "#bfa24a");
    for i in 0..5 {
        let x = 470. + f64::from(i) * 118.;
        body(x, 284., 82., 58., "#3a4a5a");
    }
    p.set_fill_style(css("#8b8a84"));
    p.fill_rect(380., 428., 644., 8.);
    say(p, "마음을 잇는", 215., 150., 66., "#3d3a36");
    say(p, "우리 동네 지하철", 250., 240., 66., "#3d3a36");
    say(p, "오늘도 안전하게", 205., 330., 34., "#7b7770");
}

/// Green plates let into the floor of the hall, a runner beside an arrow in a steel
/// frame: 32397, 32387, 32350, 32346, 30242, 30230, 30226, 30215 and 30189. They
/// lie beside the guiding strip. The distances are an estimate.
pub fn floor_exits(b: &Batch, hall: &Hall, lane: f64) {
    if !ours(b) {
        return;
    }
    let name = "nine-hall-floor-exit";
    let plate = print(b, name, 416., 224., 0.95, |p| {
        p.set_fill_style(css("#8d9193"));
        p.fill_rect(0., 0., 416., 224.);
        p.set_fill_style(css("#f0fbf6"));
        p.fill_rect(26., 26., 364., 172.);
        p.set_stroke_style(css("#1fa673"));
        p.set_fill_style(css("#1fa673"));
        p.set_line_width(17.);
        let line = |points: &[[f64; 2]]| {
            p.begin_path();
            p.move_to(points[0][0], points[0][1]);
            points[1..].iter().for_each(|q| p.line_to(q[0], q[1]));
            p.stroke();
        };
        // The runner: head, body with both arms, and both legs.
        p.begin_path();
        p.arc(160., 56., 14., 0., PI * 2.);
        p.fill();
        line(&[[152., 76.], [132., 122.]]);
        line(&[[112., 98.], [148., 82.], [178., 104.]]);
        line(&[[132., 118.], [164., 138.], [154., 178.]]);
        line(&[[134., 122.], [112., 150.], [76., 152.]]);
        line(&[[232., 112.], [346., 112.]]);
        line(&[[304., 72.], [348., 112.], [304., 152.]]);
    });
    let y = hall.y + 0.006;
    for d in [hall.gate - 3.4, hall.gate + 3.6, hall.gate + 9.8] {
        if d < hall.z - 4. {
            b.face(plate, d, lane - 1.1, y, 0.52, 0.28, b.layout_sign(d) * HALF, WHITE, -HALF);
        }
    }
}

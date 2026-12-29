//! Gyeonggang Line, Pangyo to Yeoju: parts found by comparing the twelve
//! stations with their photographs. Numbers are photographs in the ledger.
//! Places and sizes that no photograph fixes are marked as estimates.
use super::gyeonggang_fronts::Plot;
use super::platform_furniture::litter_basket;
use crate::canvas::{Pen, canvas_map, hex};
use crate::course::{Course, Platform};
use crate::geom::*;
use crate::js;
use crate::lines::Stop;
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::geometry::Batch;
use crate::scene::korean_signs::station_reading;
use crate::scene::props::korail_sites::text;
use crate::scene::signs::Signs;
use crate::scene::turnout::platform_reach;
use crate::scene::way::gap_at;
use std::sync::{Arc, LazyLock};

const WHITE: u32 = 0xf7f8f6;
const INK: u32 = 0x1c1f22;
const LEMON: u32 = 0xe9e73a;

fn here(line: &str) -> bool {
    !WEB_LOOK && line == "Kh"
}
/// Middles of the cars past the trains of four, at Pangyo, Seongnam and Chowol.
/// The screens have doors there (6905, 6908, 40558; at Pangyo KTX-Eum boards at
/// them, 36305 and 4861). One car at each end is an estimate.
pub fn idle_cars(c: &Course, st: &Platform) -> Vec<f64> {
    if !here(&c.line.code) || !matches!(&*st.stop.code, "K409" | "K410" | "K414") {
        return vec![];
    }
    let length = c.line.train.length;
    let room = |way: &f64| platform_reach(c, st, *way) >= c.half_train + length;
    [-1., 1.].into_iter().filter(room).map(|way| st.d + way * (c.half_train + length / 2.)).collect()
}
/// The station whose stopping place is nearest to `d`.
fn stop_at(b: &Batch, d: f64) -> Option<&Stop> {
    let stations = b.course.stations.iter();
    stations.min_by(|p, q| js::abs(p.d - d).total_cmp(&js::abs(q.d - d))).map(|st| &st.stop)
}

/// One of the two bands: chevrons on the leaf towards the train, stripes on the
/// other one, both at the outer edge. `left` is where the train is for the
/// reader.
fn notice(p: &Pen, ground: u32, left: bool, ahead: bool, [ko, en]: [&str; 2]) {
    p.set_fill_style(hex(ground));
    p.fill_rect(0., 0., 840., 170.);
    p.set_fill_style(hex(WHITE));
    // Room for the marks, which are on the left of one leaf in either case.
    let x = match (ahead, left) {
        (true, true) => 480.,
        (true, false) => 360.,
        (false, true) => 400.,
        (false, false) => 440.,
    };
    text(p, ko, x, 66., 640., 58., 700);
    text(p, en, x, 130., 600., 36., 500);
    p.set_stroke_style(hex(WHITE));
    p.set_line_width(20.);
    for i in 0..3 {
        if ahead {
            let at = 30. + 40. * f64::from(i);
            let (tip, tail) = if left { (at, at + 36.) } else { (840. - at, 804. - at) };
            line(p, &[[tail, 28.], [tip, 85.], [tail, 142.]]);
        } else {
            let at = 750. + 34. * f64::from(i);
            let x = if left { at } else { 840. - at };
            line(p, &[[x, 20.], [x, 150.]]);
        }
    }
}
/// Bands across the glass of the leaves past the trains: orange at Seongnam
/// (6905, 6908), red at Chowol (40558). `doors` are those of one idle car.
/// Pangyo had them before KTX-Eum came (660, still numbered K410) and has none
/// at the bays of its cars (36305). The height and size are estimates against
/// the leaf, and so is the English of Chowol.
#[allow(clippy::too_many_arguments)]
pub fn notices(b: &Batch, st: &Platform, doors: &[f64], edge: f64, s: f64, f: f64, width: f64) {
    if !here(&b.course.line.code) || !matches!(&*st.stop.code, "K410" | "K414") {
        return;
    }
    let (ground, en) = if &*st.stop.code == "K414" {
        (0xb8453c, ["Please, move forward", "The train does not stop at this location"])
    } else {
        (0xd9602e, ["Please move forward", "Trains do not stop at this spot"])
    };
    let ko = ["앞쪽으로 이동하여 주시기 바랍니다", "이곳은 열차가 정차하지 않습니다"];
    for &d in doors {
        let train = js::sign(st.d - d);
        // Whether the train is to the left of somebody facing the screens.
        let left = train * s * b.layout_sign(d) < 0.;
        for (leaf, ahead) in [(train, true), (-train, false)] {
            let id = format!("Gyeonggang idle door {ground} {left} {ahead}");
            let key = mat(&id);
            if !b.kit.has(key) {
                let words = usize::from(!ahead);
                let map = canvas_map(840., 170., |p, _, _| notice(p, ground, left, ahead, [ko[words], en[words]]));
                b.kit.sign(&id, &Arc::new(map), 0.92);
            }
            b.face(key, d + leaf * width * 0.25, edge + s * 0.255, f + 1.98, 0.84, 0.17, s * js::PI / 2., 0xffffff, 0.);
        }
    }
}

/// Seongnam: yellow warnings low on both sliding leaves of the doorways where
/// the train of four stops (6902, 6903, 6906), none on those past it (6908).
/// The words are those of the same sticker at Pangyo (18829), where they can be
/// read. The size and height are estimates.
pub fn foot_label(leaf: &Batch, st: &Platform, door: f64, mid: f64, px: f64, s: f64, f: f64) {
    let c = &*leaf.course;
    if !here(&c.line.code) || &*st.stop.code != "K410" || js::abs(door - st.d) > c.half_train {
        return;
    }
    let id = "Gyeonggang Seongnam door warning";
    let key = mat(id);
    if !leaf.kit.has(key) {
        let map = canvas_map(800., 200., |p, w, h| {
            p.set_fill_style(hex(0xf2cf1d));
            p.fill_rect(0., 0., w, h);
            p.set_stroke_style(hex(INK));
            p.set_line_width(12.);
            line(p, &[[95., 40.], [160., 155.], [30., 155.], [95., 40.]]);
            line(p, &[[95., 80.], [95., 122.]]);
            p.set_fill_style(hex(0xb8231c));
            text(p, "발 빠짐 주의", 480., 50., 560., 66., 700);
            p.set_fill_style(hex(INK));
            text(p, "열차와 타는 곳 사이가 넓습니다.", 480., 118., 580., 44., 600);
            text(p, "Watch the gap between the train and platform.", 480., 168., 580., 30., 500);
        });
        leaf.kit.sign(id, &Arc::new(map), 0.92);
    }
    leaf.face(key, mid, px + s * (0.017 + leaf.print_gap(mid)), f + 0.32, 0.76, 0.19, s * js::PI / 2., 0xffffff, 0.);
}

/// The college under the name: Gonjiam (674, 7408, 34119, 19773, 46491),
/// Sindundoyechon (6087, 19313, 19781, 25455) and Yeoju (19797, 26139).
pub fn college(line: &str, code: &str) -> Option<&'static str> {
    if !here(line) {
        return None;
    }
    match code {
        "K415" => Some("(동원대)"),
        "K416" => Some("(한국관광대)"),
        "K420" => Some("(여주대)"),
        _ => None,
    }
}
fn stacked(code: &str) -> bool {
    !WEB_LOOK && matches!(code, "K415" | "K420")
}
/// Picture of the letters on the front. Gonjiam and Yeoju have three rows.
pub fn face_size(code: &str) -> (usize, usize) {
    (1280, if stacked(code) { 436 } else { 256 })
}
/// Height of those letters as a share of their width.
pub fn face_share(b: &Batch, d: f64) -> f64 {
    let tall = here(&b.course.line.code) && stop_at(b, d).is_some_and(|stop| stacked(&stop.code));
    if tall { 0.34 } else { 0.2 }
}
/// Letters of a front that names a college. False for the others.
pub fn face(p: &Pen, line: &str, stop: &Stop) -> bool {
    let Some(college) = college(line, &stop.code) else { return false };
    let (name, en) = (format!("{}역", stop.name), format!("{} Station", stop.en));
    p.set_fill_style(hex(0x234a86));
    if stacked(&stop.code) {
        text(p, &name, 640., 96., 1000., 165., 700);
        text(p, college, 640., 246., 760., 118., 700);
        text(p, &en, 640., 372., 900., 62., 600);
    } else {
        text(p, &name, 440., 94., 790., 132., 700);
        text(p, college, 1056., 102., 400., 88., 700);
        text(p, &en, 560., 214., 900., 56., 600);
    }
    true
}

fn line(p: &Pen, points: &[[f64; 2]]) {
    p.begin_path();
    for (i, &[x, y]) in points.iter().enumerate() {
        if i == 0 { p.move_to(x, y) } else { p.line_to(x, y) }
    }
    p.stroke();
}
/// Thin arrow of these boards. `to` is the way it points.
fn arrow(p: &Pen, x: f64, y: f64, [u, v]: [f64; 2], size: f64) {
    p.set_stroke_style(hex(WHITE));
    p.set_line_width(size * 0.24);
    let at = |along: f64, across: f64| [x + (u * along - v * across) * size, y + (v * along + u * across) * size];
    line(p, &[at(-1., 0.), at(0.92, 0.)]);
    line(p, &[at(0.22, -0.74), at(0.96, 0.), at(0.22, 0.74)]);
}
fn disc(p: &Pen, x: f64, y: f64, r: f64, ground: Option<u32>, words: &[&str]) {
    p.begin_path();
    p.arc(x, y, r, 0., 2. * js::PI);
    if let Some(ground) = ground {
        p.set_fill_style(hex(ground));
        p.fill();
    } else {
        p.set_stroke_style(hex(WHITE));
        p.set_line_width(r * 0.07);
        p.stroke();
    }
    p.set_fill_style(hex(WHITE));
    for (i, word) in words.iter().enumerate() {
        let row = i as f64 - (words.len() - 1) as f64 / 2.;
        text(p, word, x, y + row * r * 0.62, r * 1.64, r * 0.56, 700);
    }
}

/// Numbered board above a street entrance. The line, the station and the
/// number: Samdong 19307 33009 47618, Gyeonggi Gwangju 19309 31525, Gonjiam
/// 19774 33003, Sindundoyechon 27264 27265 33001, Icheon 27287 32998, Bubal
/// 27266, Sejongdaewangneung 19316 32995 and Yeoju 19800 47602.
pub fn door(b: &Batch, plain: Mat, d: f64, number: &str) -> Mat {
    if !here(&b.course.line.code) {
        return plain;
    }
    let Some(stop) = stop_at(b, d) else { return plain };
    let id = format!("Gyeonggang gate {} {number}", stop.code);
    let key = mat(&id);
    if !b.kit.has(key) {
        let map = canvas_map(1280., 160., |p, w, h| {
            p.set_fill_style(hex(0x1a4fc0));
            p.fill_rect(0., 0., w, h);
            disc(p, 104., 80., 56., None, &[stop.code.as_str(), "경강선"]);
            p.set_fill_style(hex(WHITE));
            text(p, &stop.name, 430., 82., 460., 92., 700);
            text(p, &stop.en, 850., 54., 340., 40., 500);
            text(p, station_reading(stop), 850., 110., 340., 34., 500);
            text(p, "출입구", 1106., 56., 116., 38., 600);
            text(p, "Entrance", 1106., 108., 116., 27., 500);
            text(p, number, 1214., 83., 90., 112., 600);
        });
        b.kit.sign(&id, &Arc::new(map), 0.92);
    }
    key
}
/// Sindundoyechon: the lettered face of the board at the end `o` of the hall.
/// It looks along the railway. Which end has which number is an estimate from
/// the map and the yellow cheek beside the stairs (27264, 27265).
pub fn end_door(b: &Batch, plain: Mat, d: f64, x: f64, y: f64, o: f64) {
    if !here(&b.course.line.code) {
        return;
    }
    let out = b.course.dir * o;
    let key = door(b, plain, d, if o < 0. { "1" } else { "2" });
    b.face(key, d + out * 0.086, x, y, 4.96, 0.62, if out > 0. { js::PI } else { 0. }, 0xffffff, 0.);
}

/// Bubal, over the platform for Pangyo: two tracks on one board (37288). The
/// wording beside the 1 is in English on the board, but not legible.
pub fn bubal_up(p: &Pen, side: f64) -> bool {
    if WEB_LOOK {
        return false;
    }
    p.set_fill_style(hex(0x24479c));
    p.fill_rect(0., 0., 1024., 192.);
    arrow(p, 512. + side * 450., 96., [side, 0.], 40.);
    arrow(p, 512. - side * 456., 96., [-side, 0.], 34.);
    disc(p, 512. + side * 274., 96., 50., None, &["경강선"]);
    p.set_fill_style(hex(WHITE));
    text(p, "2", 512. + side * 366., 98., 70., 104., 700);
    text(p, "1", 512. - side * 386., 98., 60., 88., 700);
    // Pangyo is next to the disc.
    let (ko, en) = if side < 0. { ("판교  이매", "Pangyo     Imae") } else { ("이매  판교", "Imae     Pangyo") };
    text(p, ko, 512. + side * 108., 80., 220., 58., 700);
    text(p, en, 512. + side * 108., 136., 210., 25., 500);
    text(p, "가남 · 충주 방면", 512. - side * 204., 82., 270., 44., 700);
    text(p, "Ganam · Chungju", 512. - side * 204., 136., 250., 23., 500);
    true
}

/// Names on the hanging boards below ground, from the one next to the arrow:
/// Imae 4633, Chowol 30664, Seongnam 6903. Pangyo has those of its transfer
/// gates (663). No photograph shows the boards for Pangyo: an estimate.
fn names(code: &str, down: bool) -> &'static [&'static str] {
    match (code, down) {
        ("K409", _) => &["이매", "이천", "여주"],
        ("K410", true) => &["이매", "부발", "여주"],
        ("K411", true) => &["경기광주", "이천", "여주"],
        ("K414", true) => &["부발", "여주"],
        ("K414", false) => &["이매", "판교"],
        _ => &["판교"],
    }
}
fn way(p: &Pen, b: &Batch, code: &str, down: bool, right: bool) {
    let at = |x: f64| if right { 1280. - x } else { x };
    let to = if right { 1. } else { -1. };
    let dark = code == "K410";
    p.set_fill_style(hex(if dark { 0x1b1c20 } else { 0x1d2c66 }));
    p.fill_rect(0., 0., 1280., 256.);
    arrow(p, at(108.), 128., [to, 0.], 62.);
    if code == "K409" && !down {
        // The other line at the arrival platform (6030, 18829). Its place on
        // this side is an estimate.
        disc(p, 640., 128., 92., Some(0xd8364a), &["신분당선"]);
        p.set_fill_style(hex(WHITE));
        for (x, stops) in [(at(360.), [("신사", "Sinsa"), ("강남", "Gangnam")]), (at(900.), [("광교", "Gwanggyo"), ("정자", "Jeongja")])] {
            for ((ko, en), y) in stops.into_iter().zip([42., 158.]) {
                text(p, ko, x, y, 220., 58., 700);
                text(p, en, x, y + 46., 220., 28., 500);
            }
        }
        // A turn back, 25 m behind the reader.
        p.set_stroke_style(hex(WHITE));
        p.set_line_width(15.);
        let x = at(1150.);
        line(p, &[[x - 34., 170.], [x - 34., 96.], [x - 18., 66.], [x + 18., 66.], [x + 34., 96.], [x + 34., 186.]]);
        line(p, &[[x + 2., 154.], [x + 34., 188.], [x + 66., 154.]]);
        return;
    }
    let stops: Vec<&Stop> = names(code, down).iter().filter_map(|name| b.course.line.stops.iter().find(|s| s.name == *name)).collect();
    if dark {
        disc(p, at(286.), 128., 84., Some(0x2f62c4), &["경강선"]);
        // The other line below the same roof, straight on.
        arrow(p, at(1172.), 128., [0., -1.], 62.);
        disc(p, at(1010.), 128., 84., Some(0x8c4f9f), &["GTX", "A"]);
    } else {
        disc(p, at(296.), 128., 84., None, &["경강선"]);
    }
    p.set_fill_style(hex(WHITE));
    let (from, to) = if dark { (390., 900.) } else { (400., 1250.) };
    let step = js::min(300., (to - from) / stops.len() as f64);
    for (i, stop) in stops.iter().enumerate() {
        let x = at(from + step * (i as f64 + 0.5));
        text(p, &stop.name, x, 100., step - 24., if dark { 76. } else { 96. }, 700);
        text(p, &stop.en, x, 184., step - 20., 36., 500);
    }
}
/// Front and back of a board hung across the platform. The arrow points to the
/// track on both. `label` stays on every other board.
pub fn ways(b: &Batch, st: &Platform, labels: &Signs, label: Mat, d: f64, x: f64) -> [Mat; 2] {
    let near = label == labels.platform;
    if !here(&b.course.line.code) || !near && Some(label) != labels.far_platform {
        return [label; 2];
    }
    let code = &*st.stop.code;
    let down = (b.course.dir > 0.) == near;
    let track = if near { 0. } else { gap_at(&b.course, st.d) };
    let right = (track - x) * b.layout_sign(d) > 0.;
    [right, !right].map(|right| {
        let id = format!("Gyeonggang way {code} {down} {right}");
        let key = mat(&id);
        if !b.kit.has(key) {
            let map = canvas_map(1280., 256., |p, _, _| way(p, b, code, down, right));
            b.kit.sign(&id, &Arc::new(map), 1.1);
        }
        key
    })
}

/// Seongnam: the transfer on black, then the five exits and stairs on lemon
/// (6904, 6908). False elsewhere.
pub fn exit(p: &Pen, route: &str, code: &str) -> bool {
    if !here(route) || code != "K410" {
        return false;
    }
    p.set_fill_style(hex(0x1b1c20));
    p.fill_rect(0., 0., 1024., 256.);
    arrow(p, 88., 128., [0., -1.], 62.);
    disc(p, 250., 128., 78., Some(0x8c4f9f), &["GTX", "A"]);
    p.set_fill_style(hex(LEMON));
    p.fill_rect(366., 0., 658., 256.);
    for (n, x, y) in [("1", 480., 72.), ("2", 580., 72.), ("3", 680., 72.), ("4", 580., 184.), ("5", 680., 184.)] {
        p.set_fill_style(hex(INK));
        p.fill_rect(x - 42., y - 48., 84., 96.);
        p.set_fill_style(hex(LEMON));
        text(p, n, x, y + 3., 70., 80., 700);
    }
    p.set_stroke_style(hex(INK));
    p.set_line_width(15.);
    line(p, &[[780., 212.], [828., 212.], [828., 166.], [874., 166.], [874., 120.], [920., 120.], [920., 74.], [968., 74.]]);
    line(p, &[[782., 142.], [866., 58.]]);
    line(p, &[[806., 54.], [870., 54.], [870., 118.]]);
    true
}

/// Clear litter baskets beside the seats of Pangyo (34724) and Seongnam (6901).
/// `x` is the wall and `s` the way out of it. The distance is an estimate.
pub fn basket(b: &Batch, code: &str, d: f64, x: f64, s: f64, f: f64) {
    if here(&b.course.line.code) && matches!(code, "K409" | "K410") {
        litter_basket(b, d, x + s * 0.34, f, true);
    }
}

static BALL: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(SphereGeometry(&[1., 24., 16.]).bound()));
static MOUND: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let outline = [[2.4, 0.], [2.15, 0.9], [1.6, 1.8], [1.15, 2.5], [0.85, 3.1], [0., 3.1]];
    Arc::new(LatheGeometry(&outline.map(|[x, y]| v2(x, y)), &[11.]).bound())
});
/// Sculptures in the squares of Icheon (18851, 19787, 40515) and Yeoju (19797,
/// 54055), as plain shapes without their figures and letters. Places are
/// estimates; sizes follow the doors and people beside them.
pub fn square(b: &Batch, code: &str, plot: Plot) {
    if !here(&b.course.line.code) {
        return;
    }
    let (d, x) = (|u: f64| plot.d + plot.s * u, |v: f64| plot.front + plot.s * v);
    let at = |u: f64, v: f64, h: f64| b.coord(d(u), x(v), plot.ground + h);
    match code {
        "K417" => {
            let (u, v) = (-36., 8.);
            let round = |t: f64, r: f64, h: f64| at(u + js::sin(t) * r, v + js::cos(t) * r, h);
            b.pole(Mat::GRANITE, d(u), x(v), plot.ground + 0.2, 3.5, 0.4, 0xb9b8b2);
            b.pole(Mat::BASE, d(u), x(v), plot.ground + 0.23, 3.2, 0.4, 0x5f7a45);
            b.place(&MOUND, Mat::BASE, d(u), x(v), plot.ground + 0.4, 1., 1., 1., 0x6b4a34);
            for i in 0..13 {
                let t = f64::from(i) * js::PI * 2. / 13.;
                b.rod(Mat::BASE, round(t, 2.5, 0.4), round(t + 0.2, 1.7, 1.9), 0.2, 0x7a553b, 0.);
                b.rod(Mat::BASE, round(t + 0.2, 1.75, 1.7), round(t, 0.95, 3.4), 0.16, 0x5d402d, 0.);
            }
            let (r, middle) = (1.42, 4.75);
            b.place(&BALL, Mat::STEEL, d(u), x(v), plot.ground + middle, r - 0.1, r - 0.1, r - 0.1, 0x5d6a72);
            for i in 0..14 {
                let t = f64::from(i) * js::PI / 7.;
                let on = |k: i32| {
                    let a = js::PI * f64::from(k) / 8.;
                    round(t, js::sin(a) * r, middle - js::cos(a) * r)
                };
                for k in 0..8 {
                    b.rod(Mat::STEEL, on(k), on(k + 1), 0.05, 0xc6ccd0, 0.);
                }
            }
            b.pole(Mat::PAINT, d(u), x(v), plot.ground + middle - 0.1, r + 0.06, 0.26, 0x3b444c);
        }
        "K420" => {
            // One steel band, rising by about a turn and a half.
            let (u, v) = (14.5, 6.);
            let on = |i: i32, edge: f64| {
                let t = f64::from(i) / 30.;
                let (a, r) = (t * js::PI * 2.8, 1.35 - 0.55 * t + edge * 0.28);
                at(u + js::sin(a) * r, v + js::cos(a) * r, 0.05 + 4.3 * t + if edge > 0. { 0.85 } else { 0. })
            };
            for i in 0..30 {
                let (p, q, r, s) = (on(i, 0.), on(i + 1, 0.), on(i + 1, 1.), on(i, 1.));
                b.quad(Mat::STEEL, p, q, r, s, 0xc3c8ca, 1.);
                b.quad(Mat::STEEL, s, r, q, p, 0xa9afb2, 1.);
            }
            for q in [-0.25, 0.25] {
                b.rod(Mat::STEEL, at(u + q, v, 0.), at(u + q * 0.6, v, 3.9), 0.05, 0xb5babc, 0.);
            }
        }
        _ => {}
    }
}

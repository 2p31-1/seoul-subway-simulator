//! Gyeongui Line from Korea Aerospace University to Hyochang Park, the branch to
//! Seoul Station, Uncheon and Imjingang: parts found by comparing the stations
//! with their photographs. Numbers are photographs in the ledger. Places and
//! sizes that no photograph fixes are marked as estimates.
use super::canopies::vendors;
use super::gyeongui_rooms::UNCHEON;
use super::hall_fittings::print;
use super::house_parts::{Site, Spot};
use super::kcw_goyang::{Face, hang};
use super::kcw_survey::here;
use super::platform_furniture::litter_basket;
use crate::canvas::{Pen, hex};
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, HALF, random};
use crate::scene::props::korail_sites::{english, text};
use crate::scene::seoul_facades::{FOLIAGE, tree};
use crate::scene::wayside::cross_section;

const WHITE: u32 = 0xffffff;
const INK: u32 = 0x181f26;
const BLUE: u32 = 0x24509f;
const NAVY: u32 = 0x202b63;
const AMBER: u32 = 0xeb9d22;
const LEMON: u32 = 0xffd327;
const TEAL: u32 = 0x4aa58d;
/// Stock cabinets of the drink machines.
const CREAM: u32 = 0xe3dcae;

/// Number of a boarding side and its names, from the one beside the number.
type Way = (&'static str, &'static [&'static str]);

/// Boards over one edge. Only the sides that a photograph shows have one.
fn way(line: &str, code: &str, down: bool) -> Option<Way> {
    let way: Way = match (line, code, down) {
        // 358.
        ("Kc", "K318", true) => ("3", &["공덕", "용산", "용문"]),
        // 4577.
        ("KcS", "K317", false) => ("2", &["화전", "일산", "문산"]),
        // 24824.
        ("Kc", "K316", false) => ("4", &["수색", "일산", "문산"]),
        // 7485. The picture cuts off the last name but for its second letter.
        ("KcS", "K316", false) => ("2", &["행신", "대곡", "문산"]),
        // 4777.
        ("Kc", "K315", true) => ("3", &["용산", "청량리", "용문"]),
        // 4416.
        ("Kc", "K314", true) => ("2", &["용산", "청량리", "양평", "용문"]),
        // 30552.
        ("Kc", "K311", true) => ("2", &["용산", "용문"]),
        _ => return super::kce_survey::way(line, code, down),
    };
    Some(way)
}
/// One board across an island, the side of track 1 first.
fn across(line: &str, code: &str) -> Option<[Way; 2]> {
    let ends: [Way; 2] = match (line, code) {
        // 30595, 30596.
        ("KcS", "K315") => [("1", &["서울역", "신촌"]), ("2", &["디지털미디어시티", "대곡", "문산"])],
        // 29900, with the words of the board over the escalators (31919).
        ("KcS", "P314") => [("1", &["가좌", "일산", "문산"]), ("2", &["서울역"])],
        _ => return None,
    };
    Some(ends)
}
const FIRST: f64 = 600.;
const STEP: f64 = 300.;
fn dot(p: &Pen, x: f64) {
    p.begin_path();
    p.arc(x, 130., 6., 0., 2. * js::PI);
    p.fill();
}
/// Arrow, boxed number and names.
fn boxed(face: &Face, (number, names): Way) {
    face.ground(BLUE);
    face.arrow(44., false);
    face.boxed(number, 330.);
    for (i, name) in names.iter().enumerate() {
        let x = FIRST + STEP * i as f64;
        face.name(name, x, 126., if name.chars().count() > 2 { 90. } else { 104. }, 256.);
        if i > 0 {
            dot(face.p, face.at(x - STEP / 2.));
        }
    }
}
/// Width of one side of a board across the island.
fn share(names: &[&str]) -> f64 {
    360. + 220. * names.len() as f64
}
const MIDDLE: f64 = 470.;
/// Track 1 is always at the end without the mirror, so that both faces point to
/// the same tracks.
fn double(face: &Face, ends: &[Way; 2]) {
    let p = face.p;
    face.ground(BLUE);
    for (k, &(number, names)) in ends.iter().enumerate() {
        let far = k == 1;
        let at = |x: f64| if far { face.wide - x } else { x };
        face.arrow(at(44.), far);
        face.boxed(number, at(270.));
        for (i, &name) in names.iter().enumerate() {
            let x = at(470. + 220. * i as f64);
            if name == "디지털미디어시티" {
                for (word, y) in [("디지털", 84.), ("미디어시티", 148.)] {
                    text(p, word, face.at(x), y, 200., 56., 600);
                }
                text(p, english(name), face.at(x), 222., 200., 34., 500);
            } else {
                face.name(name, x, 126., 84., 196.);
            }
            if i > 0 {
                dot(p, face.at(at(470. + 220. * i as f64 - 110.)));
            }
        }
        p.fill_rect(face.at(at(share(names))) - 3., 70., 6., 180.);
    }
    // A train on an amber square beside "to the trains".
    let mid = share(ends[0].1) + MIDDLE / 2.;
    let x = face.at(mid - 150.);
    p.set_fill_style(hex(AMBER));
    p.begin_path();
    p.round_rect(x - 58., 102., 116., 116., 14.);
    p.fill();
    p.set_fill_style(hex(INK));
    p.begin_path();
    p.round_rect(x - 32., 118., 64., 74., 12.);
    p.fill();
    p.set_fill_style(hex(AMBER));
    p.fill_rect(x - 22., 130., 44., 26.);
    p.set_fill_style(hex(INK));
    for o in [-26., 16.] {
        p.fill_rect(x + o, 196., 10., 12.);
    }
    p.set_fill_style(hex(WHITE));
    text(p, "타는 곳", face.at(mid + 70.), 130., 280., 88., 600);
    text(p, "Tracks  站台  のりば", face.at(mid + 70.), 212., 280., 38., 500);
}
/// Hyochang Park: the way out stands on the same board, on lemon yellow (30552).
fn with_exit(face: &Face, way: Way) {
    let p = face.p;
    boxed(face, way);
    let (u, v) = (face.at(1010.), face.at(face.wide));
    p.set_fill_style(hex(LEMON));
    p.fill_rect(js::min(u, v), 0., js::abs(v - u), 320.);
    p.set_fill_style(hex(INK));
    text(p, "나가는 곳", face.at(1370.), 130., 520., 130., 600);
    text(p, "Exit  出口", face.at(1370.), 238., 400., 56., 500);
    let x = face.at(1770.);
    p.set_stroke_style(hex(INK));
    p.set_line_width(22.);
    p.begin_path();
    p.move_to(x - 62., 146.);
    p.line_to(x, 84.);
    p.line_to(x + 62., 146.);
    p.move_to(x, 88.);
    p.line_to(x, 240.);
    p.stroke();
}
/// The boards of these stations in the common row of signs over a surface
/// platform. False where no photograph shows them.
#[allow(clippy::too_many_arguments)]
pub fn way_boards(b: &Batch, code: &str, down: bool, center: f64, side: f64, room: f64, island: bool, d: f64, soffit: f64, y: f64) -> bool {
    let line = &*b.course.line.code;
    if !here(line) {
        return false;
    }
    if let Some(ends) = across(line, code) {
        if !island || room < 5. {
            return false;
        }
        // Track 1 leads to Seoul Station at Gajwa and to Munsan at Sinchon.
        let first = if down == (code == "K315") { -side } else { side };
        let wide = share(ends[0].1) + MIDDLE + share(ends[1].1);
        hang(b, &format!("{code} across"), d, center, first, [wide * 0.0016, 0.512, wide], soffit, y, &|face| double(face, &ends));
        return true;
    }
    if matches!(code, "K336" | "K337") && line != "Kc" && line != "KcS" {
        north(b, code, down, center, side, d, soffit, y);
        return true;
    }
    let Some(way) = way(line, code, down) else { return false };
    let out = if island { js::max(1.2, js::min(1.9, room / 2. - 1.6)) } else { 0.55 };
    let wide = FIRST + STEP * way.1.len() as f64 - 100.;
    hang(b, &format!("{line} {code} {}", way.0), d, center - side * out, -side, [wide * 0.00157, 0.502, wide], soffit, y, &|face| boxed(face, way));
    if let Some(number) = super::kce_east::far(line, code, way.0).filter(|_| island) {
        hang(b, &format!("{line} {code} {number}"), d, center + side * out, side, [wide * 0.00157, 0.502, wide], soffit, y, &|face| {
            boxed(face, (number, way.1));
        });
    }
    true
}
/// Boards with a disc of the line. Imjingang has a pair at every other column,
/// both to the only track, and only trains for Munsan (2101, 4936, 7506, 33354).
/// Uncheon has one narrow board. The one for Imjingang is in 29543, the wording
/// of the other is an estimate.
#[allow(clippy::too_many_arguments)]
fn north(b: &Batch, code: &str, down: bool, center: f64, side: f64, d: f64, soffit: f64, y: f64) {
    let start = |face: &Face| {
        face.ground(NAVY);
        face.arrow(44., false);
        face.disc(300., 160., 78., TEAL, &["경의", "중앙선"]);
    };
    if code == "K337" {
        for o in [-1., 1.] {
            hang(b, "K337", d, center + side * o * 1.2, -side, [1.95, 0.512, 1220.], soffit, y, &|face| {
                start(face);
                face.name("문산", 520., 126., 104., 260.);
                text(face.p, "타는 곳", face.at(920.), 126., 440., 112., 600);
                text(face.p, "Tracks  站台  のりば", face.at(920.), 218., 440., 44., 500);
            });
        }
        return;
    }
    let to = if down { "임진강" } else { "문산" };
    hang(b, &format!("K336 {down}"), d, center - side * 0.8, -side, [1.36, 0.512, 850.], soffit, y, &|face| {
        start(face);
        face.name(to, 600., 126., 104., 380.);
    });
}
/// The same boards below ground: Gajwa (4777), Hongik University (4416) and
/// Hyochang Park (30552). `s` points away from the track.
pub fn boarding(b: &Batch, code: &str, down: bool, [d, x, h]: [f64; 3], ceiling: f64, s: f64) -> bool {
    let line = &*b.course.line.code;
    if !here(line) {
        return false;
    }
    let Some(way) = way(line, code, down) else { return false };
    let exit = code == "K311";
    let wide = if exit { 1900. } else { FIRST + STEP * way.1.len() as f64 - 100. };
    let w = js::min(2.6, wide * 0.00157);
    let x = x + s * (w / 2. - 0.95);
    hang(b, &format!("{line} {code} {}", way.0), d, x, -s, [w, w * 320. / wide, wide], ceiling, h, &|face| {
        if exit { with_exit(face, way) } else { boxed(face, way) }
    });
    true
}

/// Platforms without advertising stands: Uncheon (19318, 29543, 33353, 34832),
/// Imjingang (2101, 29546, 34834), Gajwa on the surface (935, 26730, 30595,
/// 35426), Sinchon (936, 26681, 29900) and Seoul Station (937, 19679, 24969).
pub fn no_ads(line: &str, code: &str) -> bool {
    here(line) && (super::kce_survey::no_ads(code) || matches!(code, "K336" | "K337" | "P313" | "P314") || line == "KcS" && code == "K315")
}
/// Imjingang has round pendant lamps and no lines of tubes (4936, 7506, 33354,
/// 46838).
pub fn pendants(line: &str, code: &str) -> bool {
    here(line) && code == "K337" || super::kf_survey::pendants(line, code) || super::kf_chuncheon::pendants(line, code)
}
/// Things in one bay of the platform: its column, its middle and the ceiling.
/// True where they take the place of the bench or the board there.
pub fn bay(b: &Batch, code: &str, [i, bays]: [f64; 2], [d, mid, access]: [f64; 3], [x, f, h]: [f64; 3], tube: Mat) -> bool {
    let line = &*b.course.line.code;
    if !here(line) {
        return false;
    }
    if pendants(line, code) {
        // Two to a bay. Their distance from the columns is an estimate.
        for o in [-1.5, 1.5] {
            let d = d + 1.4;
            b.box_(Mat::STEEL, d, x + o, h - 0.2, 0.03, 0.4, 0.03, 0x6d7276);
            b.pole(Mat::PAINT, d, x + o, h - 0.44, 0.09, 0.1, 0x3b4044);
            b.pole(Mat::PAINT, d, x + o, h - 0.52, 0.17, 0.07, 0x3b4044);
            b.pole(tube, d, x + o, h - 0.562, 0.14, 0.02, 0xdce8f9);
        }
        return false;
    }
    if code == "P314" && i % 2. == 1. {
        column(b, d, x, f, h);
    }
    if js::abs(mid - access) < 13. {
        return false;
    }
    // Their places along the platform are estimates.
    let paint: &[u32] = match code {
        // 38281.
        "P314" if i == bays - 4. => &[CREAM, 0xa4abb0],
        // 40323.
        "P313" if i == 4. => &[CREAM, 0x9fa3ab],
        _ => return false,
    };
    vendors(b, mid, x, f, 1., paint, true);
    litter_basket(b, mid + 1.75, x, f, true);
    true
}
/// Sinchon: white square columns in one row under the hung ceiling, with a green
/// timetable on the side along the platform (936, 26681). Their pitch is an
/// estimate.
fn column(b: &Batch, d: f64, x: f64, f: f64, h: f64) {
    b.box_(Mat::BASE, d, x, (f + h) / 2., 0.56, h - f, 0.56, 0xe1dcd7);
    b.box_(Mat::BASE, d, x, f + 0.06, 0.59, 0.12, 0.59, 0x6d6f70);
    for o in [-1., 1.] {
        b.box_(Mat::PAINT, d + o * 0.3, x, f + 1.6, 0.66, 1.2, 0.04, 0x2c8a63);
        b.box_(Mat::PAINT, d + o * 0.315, x, f + 1.54, 0.58, 0.98, 0.03, 0xeceeea);
        for j in 0..7 {
            b.box_(Mat::PAINT, d + o * 0.332, x, f + 1.16 + 0.125 * f64::from(j), 0.5, 0.05, 0.004, 0x9aa7a1);
        }
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.5, 1.5, 0., WHITE, -HALF);
}
/// Uncheon: the name of the station stands on dark blue pylons by the glass fence
/// (19318, 33353). They are as far apart as the common boards, and none stands
/// before the gates. `wall` is the edge of the platform there. False elsewhere.
pub fn pylon(b: &Batch, st: &Platform, d: f64, wall: f64, fence: f64, f: f64) -> bool {
    let c = &*b.course;
    if st.stop.code != "K336" || !here(&c.line.code) || fence == 0. {
        return false;
    }
    let gates = cross_section(c, UNCHEON[0], UNCHEON[1], d).0;
    if js::abs(d - gates) < 10.5 {
        return true;
    }
    let x = wall - fence * 0.36;
    b.box_(Mat::STEEL, d, x, f + 0.02, 0.34, 0.04, 1.16, 0x5d6266);
    b.box_(Mat::PAINT, d, x, f + 1.17, 0.22, 2.3, 1.06, 0x2b303b);
    // The names stay on the side of their stations, whichever way the train goes.
    let ahead = c.stations.iter().any(|o| o.stop.code == "K337" && o.d > st.d);
    let left = ahead == (fence * b.layout_sign(d) > 0.);
    let key = print(b, &format!("Uncheon pylon {left}"), 480., 640., 0.9, |p| {
        p.set_fill_style(hex(NAVY));
        p.fill_rect(0., 0., 480., 640.);
        p.set_fill_style(hex(WHITE));
        text(p, "운 천", 240., 150., 400., 140., 600);
        text(p, "Uncheon", 240., 262., 400., 58., 500);
        text(p, "雲泉", 240., 326., 400., 40., 500);
        let ends = if left { ["임진강", "문산"] } else { ["문산", "임진강"] };
        for (name, x) in ends.into_iter().zip([125., 365.]) {
            text(p, name, x, 424., 200., 60., 600);
            text(p, english(name), x, 474., 200., 30., 500);
        }
        p.set_stroke_style(hex(AMBER));
        p.set_line_width(20.);
        p.begin_path();
        p.move_to(130., 520.);
        p.line_to(60., 556.);
        p.line_to(420., 556.);
        p.line_to(350., 592.);
        p.stroke();
    });
    b.face(key, d, x - fence * 0.115, f + 1.62, 1., 1.333, -fence * HALF, WHITE, 0.);
    true
}

/// Susaek: trees in tapered wooden tubs with a planted bench beside them, on the
/// paving before the house (1360, 34394). Their places on it are estimates.
pub fn square(s: &Site, front: f64, land: &dyn Fn(f64, f64) -> f64) {
    if s.stop.code != "K317" || !here(&s.b.course.line.code) {
        return;
    }
    let b = s.b;
    let rng = random(js::abs(s.x) + js::abs(s.z));
    for (u, out) in [(-14., 8.), (-2., 13.), (11., 8.)] {
        let v = front + out;
        let p = s.at([u, v, 0.]);
        if b.on_street(p.x, p.z, 1.6) {
            continue;
        }
        let y = land(u, v);
        let ring = |r: f64, h: f64| -> [Spot; 4] { [[u - r, v - r, y + h], [u + r, v - r, y + h], [u + r, v + r, y + h], [u - r, v + r, y + h]] };
        let (low, high) = (ring(0.58, 0.12), ring(0.82, 1.05));
        s.box_(Mat::BASE, u, v, y + 0.06, 1., 1., 0.12, 0x4a3027);
        for i in 0..4 {
            let j = (i + 1) % 4;
            for q in [[low[i], low[j], high[j], high[i]], [high[i], high[j], low[j], low[i]]] {
                s.quad(0x74402f, &q);
            }
            s.rod(low[i], high[i], 0.05, 0x5b3125);
            s.rod(high[i], high[j], 0.06, 0x5b3125);
        }
        s.box_(Mat::BASE, u, v, y + 0.96, 1.52, 1.52, 0.06, 0x54452f);
        s.box_(Mat::BASE, u + 2.6, v, y + 0.28, 2.4, 0.62, 0.56, 0x5e3a2d);
        s.box_(Mat::BASE, u + 2.6, v, y + 0.57, 2.2, 0.44, 0.03, 0x5d6b3c);
        if b.kit.has(FOLIAGE) {
            tree(b, p.x, s.at([u, v, y + 0.95]).y, p.z, 4.6, &rng, 3.2, false);
        }
    }
}

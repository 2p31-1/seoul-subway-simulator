//! Gyeongchun Line from Sangbong to Pyeongnae-Hopyeong: parts found by comparing
//! the stations with their photographs. Numbers are photographs in the ledger.
//! Places and sizes that no photograph fixes are marked as estimates.
use super::canopies::{vendors, waiting_room};
use super::hall_fittings::print;
use super::kcw_goyang::{Face, hang};
use super::platform_furniture::litter_basket;
use crate::canvas::hex;
use crate::course::Platform;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, HALF};
use crate::scene::props::korail_sites::{english, text};

const WHITE: u32 = 0xffffff;
const BLUE: u32 = 0x1c50a6;
const GREEN: u32 = 0x2f9f98;
const LINE: &[&str] = &["경춘선"];

fn line_here(line: &str) -> bool {
    !WEB_LOOK && line.starts_with("Kf")
}
/// The platforms of the Gyeongchun Line whose direction boards are drawn here.
pub fn here(line: &str, code: &str) -> bool {
    line_here(line) && matches!(code, "K120" | "K121" | "P122" | "P123" | "P124" | "P125" | "P126" | "P127" | "P128")
}

/// Boards over one edge of a platform.
enum Way {
    /// Arrow, number in a frame and names in reading order. The second number is
    /// the one over the other edge of an island beside a refuge track.
    Boxed(&'static str, Option<&'static str>, &'static [&'static str]),
    /// Arrow, disc of the line and names from there outwards.
    Disc(&'static [&'static str]),
    /// Number, disc and two rows of names, then the way to Line 8.
    Transfer(&'static str, [&'static str; 2]),
}
use Way::{Boxed, Disc, Transfer};
fn way(code: &str, down: bool) -> Option<Way> {
    Some(match (code, down) {
        // 41758, without the mark of the express trains.
        ("K120", true) => Boxed("5", None, &["퇴계원", "가평", "춘천"]),
        // 25016, 29258, where a second pair of names belongs to the express trains.
        ("K120", false) => Disc(&["중랑", "청량리"]),
        // 4486, 6010. The names of the other side are an estimate.
        ("K121", false) => Disc(&["상봉", "청량리"]),
        ("K121", true) => Disc(&["신내", "춘천"]),
        // 4773. The other after the board of the hall (31990).
        ("P122", true) => Boxed("1", None, &["갈매", "가평", "춘천"]),
        ("P122", false) => Boxed("2", None, &["망우", "상봉"]),
        // 4570, 6027. The names of the other side are an estimate.
        ("P123", false) => Disc(&["신내", "상봉", "청량리"]),
        ("P123", true) => Disc(&["별내", "가평", "춘천"]),
        // 89 and the older 3646.
        ("P124", false) => Transfer("2", ["청량리", "갈매"]),
        ("P124", true) => Boxed("1", None, &["퇴계원", "평내호평", "춘천"]),
        // 23969, worded after the board of the hall (25614).
        ("P125", false) => Boxed("3", Some("4"), &["갈매", "상봉"]),
        ("P125", true) => Boxed("2", Some("1"), &["사릉", "춘천"]),
        // 2104. The other after the boards of the hall (31485, 34856).
        ("P126", true) => Boxed("2", Some("1"), &["금곡", "춘천"]),
        ("P126", false) => Boxed("3", Some("4"), &["퇴계원", "청량리", "용산"]),
        // 567. The other after the board of the hall (31521).
        ("P127", false) => Boxed("2", None, &["사릉", "상봉"]),
        ("P127", true) => Boxed("1", None, &["평내호평", "가평", "춘천"]),
        // Read from blurred boards of the hall (32905, 32906), an estimate.
        ("P128", false) => Boxed("3", Some("4"), &["금곡", "청량리", "용산"]),
        ("P128", true) => Boxed("2", Some("1"), &["마석", "가평", "춘천"]),
        _ => return None,
    })
}
fn name(face: &Face, name: &str, x: f64, y: f64) {
    face.name(name, x, y, if name.chars().count() > 3 { 78. } else { 100. }, 300.);
}
/// Shares after 2104 and 4773.
fn boxed(face: &Face, number: &str, names: &[&str]) {
    face.ground(BLUE);
    face.arrow(44., false);
    face.boxed(number, 340.);
    let places: &[f64] = if names.len() > 2 { &[610., 990., 1370.] } else { &[720., 1300.] };
    for (i, &x) in places.iter().enumerate() {
        // The names read from the left on both faces.
        let k = if face.left { i } else { names.len() - 1 - i };
        name(face, names[k], x, 126.);
        if i > 0 {
            face.p.begin_path();
            face.p.arc(face.at((x + places[i - 1]) / 2.), 140., 9., 0., 2. * PI);
            face.p.fill();
        }
    }
}
/// Shares after 4486 and 4570.
fn disc(face: &Face, names: &[&str]) {
    face.ground(BLUE);
    face.arrow(90., false);
    face.disc(420., 160., 88., GREEN, LINE);
    let places: &[f64] = if names.len() > 2 { &[650., 930., 1250.] } else { &[780., 1160.] };
    for (word, &x) in names.iter().zip(places) {
        name(face, word, x, 126.);
    }
}
/// Shares after 89.
fn transfer(face: &Face, number: &str, names: [&str; 2]) {
    let p = face.p;
    face.ground(0x203175);
    let edge = [face.at(941.), face.at(face.wide)];
    p.set_fill_style(hex(0x6d6e74));
    p.fill_rect(js::min(edge[0], edge[1]), 0., face.wide - 941., 320.);
    p.set_fill_style(hex(WHITE));
    text(p, number, face.at(130.), 168., 170., 240., 600);
    face.disc(350., 160., 102., GREEN, LINE);
    for (word, y) in names.into_iter().zip([74., 220.]) {
        face.name(word, 610., y, 82., 250.);
    }
    let x = face.at(1140.);
    p.set_fill_style(hex(0xe0568f));
    p.begin_path();
    p.arc(x, 160., 104., 0., 2. * PI);
    p.fill();
    p.set_fill_style(hex(WHITE));
    text(p, "8", x, 168., 130., 160., 600);
    // An arrow that turns back.
    let x = face.at(1445.);
    p.set_stroke_style(hex(WHITE));
    p.set_line_width(24.);
    p.begin_path();
    p.move_to(x - 84., 258.);
    p.line_to(x - 84., 128.);
    p.arc(x - 22., 128., 62., PI, 2. * PI);
    p.line_to(x + 40., 250.);
    p.move_to(x - 24., 188.);
    p.line_to(x + 40., 252.);
    p.line_to(x + 104., 188.);
    p.stroke();
}
/// The boards of these stations in the common row of signs over a platform. False
/// elsewhere.
#[allow(clippy::too_many_arguments)]
pub fn way_boards(b: &Batch, code: &str, down: bool, center: f64, side: f64, room: f64, island: bool, d: f64, soffit: f64, y: f64) -> bool {
    if !here(&b.course.line.code, code) {
        return false;
    }
    let Some(way) = way(code, down) else { return false };
    let out = if island { js::max(1.3, js::min(2.1, room / 2. - 1.4)) } else { 0.55 };
    let one = |k: f64, number: &str| {
        let wide = match way {
            Boxed(_, _, names) if names.len() < 3 => 1520.,
            Boxed(..) => 1560.,
            Disc(_) => 1440.,
            Transfer(..) => 1616.,
        };
        // Two boards share the width of an island.
        let w = js::min(wide * 0.0016, if island { 2. * out - 0.14 } else { js::max(1.8, room - 0.8) });
        hang(b, &format!("Kf {code} {down} {number}"), d, center + k * out, k, [w, w * 320. / wide, wide], soffit, y, &|face| match way {
            Boxed(_, _, names) => boxed(face, number, names),
            Disc(names) => disc(face, names),
            Transfer(_, names) => transfer(face, number, names),
        });
    };
    match way {
        Boxed(near, far, _) => {
            one(-side, near);
            if let Some(far) = far.filter(|_| island) {
                one(side, far);
            }
        }
        Disc(_) => one(-side, ""),
        Transfer(number, _) => one(-side, number),
    }
    true
}

/// Amber exit boards: Sangbong (41759), Mangu (19369, 26728), Sinnae (18827,
/// 45535, 45536), Byeollae (26074), Geumgok (567) and Pyeongnae-Hopyeong (385,
/// 26756, 30603).
pub fn amber_exit(line: &str, code: &str) -> bool {
    line_here(line) && matches!(code, "K120" | "K121" | "P122" | "P124" | "P127" | "P128")
}
/// Platforms without advertising stands: Mangu (4486, 6010), Sinnae (4773, 7053,
/// 26755), Galmae (6027, 33643, 38415), Byeollae (89, 3646, 6011, 26074),
/// Toegyewon (90, 25733, 29662, 37536), Sareung (2104, 34857, 37142), Geumgok
/// (567, 33412, 37276) and Pyeongnae-Hopyeong (385, 26756, 30603, 40332).
pub fn no_ads(line: &str, code: &str) -> bool {
    here(line, code) && code != "K120"
}
/// Sinnae has a round lamp on either side of each column and no lines of tubes
/// (7053, 18827, 26755).
pub fn pendants(line: &str, code: &str) -> bool {
    line_here(line) && code == "P122"
}
/// Ribbed pale heads on the glass waiting rooms: Galmae (38415), Toegyewon
/// (37536) and Sareung (37142).
pub fn pale_head(line: &str, code: &str) -> bool {
    line_here(line) && matches!(code, "P123" | "P125" | "P126")
}

/// Things in one bay of the platforms without a roof of their own shape: the
/// lamps and clear litter baskets of Sinnae (7053, 45535), the baskets beside the
/// lamp posts (6027) and the waiting room by the wall (38415) of Galmae. The
/// pitch of the baskets and the place of the room are estimates. True where the
/// room takes the place of the common parts.
#[allow(clippy::too_many_arguments)]
pub fn bay(b: &Batch, code: &str, [i, bays]: [f64; 2], [d, mid, access]: [f64; 3], [x, w, fence]: [f64; 3], [f, h]: [f64; 2], tube: Mat) -> bool {
    if !line_here(&b.course.line.code) || !matches!(code, "P122" | "P123") {
        return false;
    }
    let dir = b.course.dir;
    // The same place on the ground from either direction.
    let i = if dir > 0. { i } else { bays - 2. - i };
    let clear = js::abs(d - access) > 11.;
    if code == "P122" {
        for o in [-0.95, 0.95] {
            b.box_(Mat::STEEL, d, x + o, h - 0.13, 0.05, 0.26, 0.05, 0x6d7276);
            b.pole(Mat::PAINT, d, x + o, h - 0.3, 0.31, 0.08, 0x4a4f50);
            b.pole(tube, d, x + o, h - 0.347, 0.24, 0.014, 0xdce8f9);
        }
        if clear && i % 5. == 3. {
            litter_basket(b, d + 0.82, x, f, true);
        }
        return false;
    }
    if clear && i % 5. == 3. {
        litter_basket(b, d + 0.62, x, f, true);
    }
    let away = |k: f64| js::abs(mid + (k - i) * 2. * (mid - d) * dir - access);
    let place = if away(5.) > 13. { 5. } else { 11. };
    if i != place || fence == 0. {
        return false;
    }
    waiting_room(b, mid, x + fence * (w / 2. - 1.3), f, 0xa9c0c6);
    true
}
/// Clear litter baskets with a green bag beside the columns of Toegyewon (37536),
/// Sareung (2104, 37142) and Pyeongnae-Hopyeong (34067, 40332). Their pitch is an
/// estimate. `x` is the axis of column `i`.
pub fn post_things(b: &Batch, code: &str, d: f64, x: f64, f: f64, i: f64) {
    if line_here(&b.course.line.code) && matches!(code, "P125" | "P126" | "P128") && i % 5. == 3. {
        litter_basket(b, d + 0.66, x, f, true);
    }
}
/// Machines beside their stock cabinets: a grey pair at Sareung (37141), one at
/// Toegyewon (37535). False elsewhere.
pub fn machines(b: &Batch, code: &str, d: f64, x: f64, f: f64, s: f64) -> bool {
    if !line_here(&b.course.line.code) {
        return false;
    }
    let paint: &[u32] = match code {
        "P125" => &[0xb9bec1, 0xd3d6d5],
        "P126" => &[0xe0dcae, 0xb9bec1, 0xb9bec1],
        _ => return false,
    };
    vendors(b, d, x, f, s, paint, true);
    true
}

/// Pyeongnae-Hopyeong: the names stand on the platform, on blue over charcoal
/// beside a dark pipe (385, 3199, 34067). Their places along the platform and the
/// size are estimates. `down` is the direction of the trains there. False
/// elsewhere.
pub fn pylon(b: &Batch, st: &Platform, d: f64, x: f64, f: f64, down: bool) -> bool {
    let c = &*b.course;
    if !line_here(&c.line.code) || st.stop.code != "P128" {
        return false;
    }
    b.box_(Mat::PAINT, d, x, f + 0.46, 0.12, 0.92, 1.2, 0x3a3d42);
    b.box_(Mat::PAINT, d, x, f + 1.55, 0.12, 1.26, 1.2, BLUE);
    b.pole(Mat::PAINT, d - 0.68, x, f + 1.15, 0.075, 2.3, 0x35332f);
    b.pole(Mat::STEEL, d - 0.68, x, f + 2.33, 0.085, 0.06, 0x8b8a84);
    let ahead = c.stations.iter().any(|o| o.stop.code == "P129" && o.d > st.d);
    for o in [-1., 1.] {
        // The names stay on the side of their stations.
        let first = ahead == (-o * b.layout_sign(d) > 0.);
        let ends = if first { [("P129", "천마산"), ("P127", "금곡")] } else { [("P127", "금곡"), ("P129", "천마산")] };
        let next = if down { "천마산" } else { "금곡" };
        let key = print(b, &format!("Pyeongnae pylon {first} {down}"), 608., 640., 0.9, |p| {
            p.set_fill_style(hex(BLUE));
            p.fill_rect(0., 0., 608., 640.);
            let ring = |x: f64, y: f64, r: f64, code: &str, ink: u32| {
                p.set_stroke_style(hex(ink));
                p.set_line_width(4.);
                p.begin_path();
                p.arc(x, y, r, 0., 2. * PI);
                p.stroke();
                p.set_fill_style(hex(ink));
                text(p, code, x, y + 2., r * 1.7, r * 0.72, 500);
            };
            ring(304., 78., 46., "P128", WHITE);
            text(p, "평내호평", 304., 206., 500., 112., 600);
            text(p, "PyeongnaeHopyeong  坪內好坪", 304., 298., 480., 42., 500);
            for ((code, name), x) in ends.into_iter().zip([112., 496.]) {
                // The station the train has left is paler.
                let ink = if name == next { WHITE } else { 0x8fb0dc };
                ring(x, 406., 30., code, ink);
                text(p, name, x, 476., 190., 54., 600);
                text(p, english(name), x, 520., 190., 28., 500);
            }
            // The arrow points to the next station.
            let left = ends[0].1 == next;
            let at = |x: f64| if left { x } else { 608. - x };
            p.set_fill_style(hex(0xefa71f));
            p.begin_path();
            p.move_to(at(36.), 566.);
            p.line_to(at(576.), 566.);
            p.line_to(at(576.), 586.);
            p.line_to(at(96.), 586.);
            p.line_to(at(112.), 616.);
            p.fill();
        });
        b.face(key, d, x + o * 0.066, f + 1.55, 1.18, 1.242, o * HALF, WHITE, 0.);
    }
    true
}

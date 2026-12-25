//! Gyeongui Line from Ilsan to Gangmae: parts found by comparing the stations
//! with their photographs. Numbers are photographs in the ledger. Places and
//! sizes that no photograph fixes are marked as estimates.
use super::canopies::vendors;
use super::hall_fittings::print;
use super::house_parts::{Site, Spot};
use super::houses_plaza::drum;
use super::kcw_survey::{self, here};
use super::metro_kit::extinguisher;
use super::platform_furniture::{litter_basket, post_phone};
use crate::canvas::{Pen, hex};
use crate::course::Course;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::props::korail_sites::{english, text};

const WHITE: u32 = 0xffffff;
const NAVY: u32 = 0x1d2c6b;
const BLUE: u32 = 0x1c50a6;
/// Discs of the Gyeongui–Jungang and Seohae lines.
const TEAL: u32 = 0x4aa58d;
const GREEN: u32 = 0x7ab648;

/// The exit boards from Goksan to Ilsan have no part for a transfer, although
/// two lines call there (29491, 31323, 33317, 36817).
pub fn plain_exit(line: &str, code: &str) -> bool {
    here(line) && ("K323"..="K326").contains(&code) || super::kce_east::plain_exit(line, code)
}

/// Boards over a platform, named from the track they point to outwards.
enum Way {
    /// Both lines in two rows, with "to the trains" at the far end.
    Rows(&'static str),
    /// Arrow, number, disc and names.
    Arrow(&'static str, &'static [&'static str]),
}
use Way::{Arrow, Rows};
/// The board of the station's own track, and the one of the other edge of an
/// island. Only the side of the trains for Yongmun can be read.
fn ways(code: &str) -> Option<(Way, Option<Way>)> {
    const SEOUL: &[&str] = &["서울역", "용산", "용문"];
    Some(match code {
        // 4456, 4454, 4453, 4452.
        "K326" => (Rows("3"), None),
        "K325" | "K323" => (Rows("1"), None),
        "K324" => (Rows("2"), None),
        // 4468, 355. The board of the Seohae Line has no legible number.
        "K322" => (Arrow("1", &["서울", "용문", "용산"]), None),
        // 4465, 6000.
        "K321" => (Arrow("2", SEOUL), Some(Arrow("1", SEOUL))),
        // 4576, 29996.
        "K320" => (Arrow("1", &["용문", "용산"]), Some(Arrow("2", &["서울역", "신촌"]))),
        _ => return None,
    })
}
/// Pictures are drawn with the track on the left. `at` mirrors the places of
/// the parts, not the parts.
pub(super) struct Face<'a> {
    pub(super) p: &'a Pen,
    pub(super) wide: f64,
    pub(super) left: bool,
}
impl Face<'_> {
    pub(super) fn at(&self, x: f64) -> f64 {
        if self.left { x } else { self.wide - x }
    }
    pub(super) fn ground(&self, color: u32) {
        self.p.set_fill_style(hex(color));
        self.p.fill_rect(0., 0., self.wide, 320.);
        self.p.set_fill_style(hex(WHITE));
    }
    pub(super) fn name(&self, name: &str, x: f64, y: f64, size: f64, width: f64) {
        text(self.p, name, self.at(x), y, width, size, 600);
        text(self.p, english(name), self.at(x), y + size * 0.82, width, size * 0.42, 500);
    }
    pub(super) fn disc(&self, x: f64, y: f64, r: f64, color: u32, words: &[&str]) {
        let p = self.p;
        p.set_fill_style(hex(color));
        p.begin_path();
        p.arc(self.at(x), y, r, 0., 2. * PI);
        p.fill();
        p.set_fill_style(hex(WHITE));
        for (i, word) in words.iter().enumerate() {
            let row = i as f64 - (words.len() as f64 - 1.) / 2.;
            text(p, word, self.at(x), y + row * r * 0.62, r * 1.7, r * 0.6, 600);
        }
    }
    /// An arrow towards the track, its point at `x`. `end` says that it stands
    /// at the far end and points the other way.
    pub(super) fn arrow(&self, x: f64, end: bool) {
        let back = if end { -1. } else { 1. };
        let p = self.p;
        p.set_stroke_style(hex(WHITE));
        p.set_line_width(26.);
        p.begin_path();
        p.move_to(self.at(x + back * 72.), 88.);
        p.line_to(self.at(x), 160.);
        p.line_to(self.at(x + back * 72.), 232.);
        p.move_to(self.at(x), 160.);
        p.line_to(self.at(x + back * 150.), 160.);
        p.stroke();
    }
    pub(super) fn boxed(&self, number: &str, x: f64) {
        let p = self.p;
        p.set_line_width(12.);
        p.begin_path();
        p.round_rect(self.at(x) - 70., 90., 140., 140., 16.);
        p.stroke();
        text(p, number, self.at(x), 166., 120., 124., 600);
    }
    fn rows(&self, number: &str) {
        self.ground(NAVY);
        text(self.p, number, self.at(96.), 168., 170., 240., 600);
        self.disc(262., 88., 62., TEAL, &["경의", "중앙선"]);
        self.disc(262., 232., 62., GREEN, &["서해선"]);
        for (name, x) in [("용산", 420.), ("용문", 590.), ("서울역", 780.)] {
            self.name(name, x, 66., 68., 200.);
        }
        for (name, x) in [("김포공항", 450.), ("소사", 650.), ("원시", 810.)] {
            self.name(name, x, 210., 68., 236.);
        }
        text(self.p, "타는 곳", self.at(1330.), 112., 700., 142., 600);
        text(self.p, "Platforms   站台   のりば", self.at(1330.), 234., 720., 66., 500);
    }
    fn arrowed(&self, number: &str, names: &[&str]) {
        self.ground(NAVY);
        self.arrow(44., false);
        text(self.p, number, self.at(268.), 168., 130., 210., 600);
        self.disc(430., 160., 84., TEAL, &["경의", "중앙선"]);
        let places: &[f64] = if names.len() > 2 { &[650., 920., 1210.] } else { &[720., 1060.] };
        for (name, &x) in names.iter().zip(places) {
            self.name(name, x, 124., 112., 262.);
        }
        // Trains for Seoul Station leave the line before Yongsan.
        if names[0] == "서울" {
            self.p.fill_rect(self.at(785.) - 3., 70., 6., 180.);
        }
    }
    /// Gangmae: one board across the island, with a number at both ends.
    fn across(&self, down: bool) {
        self.ground(BLUE);
        let (own, other) = if down { ("1", "2") } else { ("4", "3") };
        let end = self.wide;
        self.arrow(44., false);
        self.boxed(own, 292.);
        self.arrow(end - 44., true);
        self.boxed(other, end - 292.);
        let dot = |x: f64| {
            self.p.begin_path();
            self.p.arc(self.at(x), 130., 6., 0., 2. * PI);
            self.p.fill();
        };
        if down {
            for (name, x) in [("화전", 480.), ("용산", 730.), ("용문", 980.), ("화전", end - 480.), ("신촌", end - 730.), ("서울역", end - 1000.)] {
                self.name(name, x, 126., 96., 220.);
            }
            for x in [605., 855., end - 605., end - 855.] {
                dot(x);
            }
            self.p.fill_rect(end / 2. - 4., 76., 8., 168.);
        } else {
            for (name, x) in [("행신", 860.), ("일산", end / 2.), ("문산", end - 860.)] {
                self.name(name, x, 126., 104., 280.);
            }
            for x in [1110., end - 1110.] {
                dot(x);
            }
        }
    }
}
/// A flat lit box on two rods. `way` is the side of its track in x.
#[allow(clippy::too_many_arguments)]
pub(super) fn hang(b: &Batch, name: &str, d: f64, x: f64, way: f64, size: [f64; 3], soffit: f64, y: f64, paint: &dyn Fn(&Face)) {
    let [w, h, wide] = size;
    b.box_(Mat::RUBBER, d, x, y, w + 0.06, h + 0.06, 0.13, 0x23272c);
    for o in [-1., 1.] {
        // From the near side of the board the reader looks along the course.
        let left = way * b.course.layout_sign(d) * o > 0.;
        let key = print(b, &format!("Goyang way {name} {left}"), wide, 320., 1.1, |p| paint(&Face { p, wide, left }));
        b.face(key, d + o * 0.085, x, y, w, h, if o > 0. { PI } else { 0. }, WHITE, 0.);
        let rod = soffit - y - h / 2.;
        if rod > 0. {
            b.box_(Mat::STEEL, d, x + o * w * 0.34, soffit - rod / 2., 0.035, rod, 0.035, 0x5c6165);
        }
    }
}
/// The boards of these stations in the common row of signs. False where the
/// words are not known. The size is read off the photographs.
#[allow(clippy::too_many_arguments)]
pub fn way_boards(b: &Batch, code: &str, down: bool, center: f64, side: f64, room: f64, island: bool, d: f64, soffit: f64, y: f64) -> bool {
    if !here(&b.course.line.code) {
        return false;
    }
    if super::kcw_seoul::way_boards(b, code, down, center, side, room, island, d, soffit, y) {
        return true;
    }
    // Trains for Seoul Station use the other edge of these two islands.
    let side = if b.course.line.code == "KcS" && matches!(code, "K319" | "K320") { -side } else { side };
    if code == "K319" {
        // 53665 and 357.
        if !island || room < 5.4 {
            return false;
        }
        hang(b, &format!("K319 {down}"), d, center, -side, [3.9, 0.46, 2720.], soffit, y, &|face| face.across(down));
        return true;
    }
    let Some((own, other)) = ways(code).filter(|_| down) else { return false };
    let out = if island { js::max(1.2, js::min(1.9, room / 2. - 1.6)) } else { 0.55 };
    let one = |way: &Way, k: f64| {
        let x = center + k * out;
        match way {
            Rows(number) => hang(b, &format!("{code} {number}"), d, x, k, [2.5, 0.455, 1760.], soffit, y, &|face| face.rows(number)),
            Arrow(number, names) => {
                hang(b, &format!("{code} {number}"), d, x, k, [2.2, 0.478, 1472.], soffit, y, &|face| face.arrowed(number, names));
            }
        }
    };
    one(&own, -side);
    if let Some(other) = other.filter(|_| island) {
        one(&other, side);
    }
    true
}

/// Machines: a single one beside a grey stock cabinet at Baengma (4453, 36810),
/// two and a cabinet at Gangmae (39449), a drink and a coffee machine beside a
/// cream cabinet at Digital Media City (28971), litter baskets at Daegok (4236,
/// 36922).
#[allow(clippy::too_many_arguments)]
pub fn machines(b: &Batch, code: &str, d: f64, x: f64, f: f64, s: f64, paint: &[u32]) {
    if super::kce_east::machines(b, code, d, x, f, s) || super::kf_survey::machines(b, code, d, x, f, s) {
        return;
    }
    match code {
        "K324" if here(&b.course.line.code) => vendors(b, d, x, f, s, &[0x9fa3ab, 0xd3d6d5], true),
        "K319" if here(&b.course.line.code) => vendors(b, d, x, f, s, &[0x8d9396, 0x4b5054, 0x4b5054], true),
        "K316" if here(&b.course.line.code) => vendors(b, d, x, f, s, &[0xe3dcae, 0x9fa3ab, 0xd9a02a], true),
        _ => kcw_survey::machines(b, code, d, x, f, s, paint),
    }
    if code == "K322" && here(&b.course.line.code) {
        for (o, clear) in [(1.55, true), (2.12, false)] {
            litter_basket(b, d + o, x, f, clear);
        }
    }
}
/// Emergency telephones on the columns of Neunggok (46560), Goksan (33317),
/// Baengma (36809) and Pungsan (352, 5998), an orange rescue box under the one
/// of Goksan and an extinguisher beside a column of Gangmae (39450). Which
/// columns carry them is an estimate. `s` points away from the middle tracks.
#[allow(clippy::too_many_arguments)]
pub fn post_things(b: &Batch, code: &str, d: f64, x: f64, s: f64, f: f64, i: f64, clad: bool) {
    if !here(&b.course.line.code) {
        return;
    }
    if matches!(code, "K321" | "K323" | "K324" | "K325") && i % 9. == 4. {
        post_phone(b, d, x - s * if clad { 0.16 } else { 0.06 }, -s, f);
        if code == "K323" {
            b.box_(Mat::PAINT, d, x - s * 0.33, f + 0.9, 0.2, 0.52, 0.32, 0xd8562b);
            b.box_(Mat::BASE, d, x - s * 0.434, f + 1.06, 0.008, 0.06, 0.18, 0xe9ebe6);
        }
    }
    if code == "K319" && i % 5. == 2. {
        b.box_(Mat::STEEL, d + 0.5, x, f + 0.11, 0.3, 0.22, 0.3, 0x74797b);
        extinguisher(b, d + 0.5, x, f + 0.22);
    }
}

/// Roof edge and ribs of the glass waiting rooms: ribbed grey sheet at Pungsan
/// (352, 36817), Baengma (36809) and Gangmae (357, 39450), darker at Haengsin (38563).
pub fn booth_head(c: &Course, d: f64) -> [u32; 2] {
    if let Some(head) = super::kf_chuncheon::booth_head(&c.line.code, &c.nearest(d).stop.code) {
        return head;
    }
    match &*c.nearest(d).stop.code {
        "K319" | "K324" | "K325" | "K135" if here(&c.line.code) => [0x9a9ea0, 0xc0c4c5],
        "K320" if here(&c.line.code) => [0x73787c, 0x9a9fa3],
        code if super::kf_survey::pale_head(&c.line.code, code) => [0xc3c8ca, 0xe2e5e5],
        _ => [0x343b43, 0x5a626a],
    }
}
/// Pungsan: a louvred plant cabin leans on the waiting room, on the side of the
/// stone wall (352, 36817). `room` is the width of the platform.
#[allow(clippy::too_many_arguments)]
pub fn plant_cabin(b: &Batch, code: &str, d: f64, x: f64, s: f64, f: f64, room: f64) {
    if !matches!(code, "K325" | "K136") || !here(&b.course.line.code) || room < 6.4 {
        return;
    }
    let (wide, long) = (0.9, 5.2);
    let x = x + s * (1.1 + wide / 2.);
    b.box_(Mat::BASE, d, x, f + 1.17, wide, 2.34, long, 0x8f9396);
    b.box_(Mat::BASE, d, x, f + 2.56, wide + 0.1, 0.42, long + 0.16, 0x9a9ea0);
    for o in [-1., 1.] {
        b.box_(Mat::RUBBER, d + o * (long / 2. + 0.01), x, f + 1.12, 0.62, 1.96, 0.02, 0x2b2e30);
        for i in 0..12 {
            b.box_(Mat::STEEL, d + o * (long / 2. + 0.025), x, f + 0.22 + 0.16 * f64::from(i), 0.6, 0.05, 0.02, 0xa6aaac);
        }
    }
}

/// Height of the ground floor of a house. Pungsan stands above the cutting, level
/// with its square (27758, 34289, 46861). The land under the middle of the plan
/// belongs to the slope, so the square decides. `at` is the ground at v.
pub fn footing(line: &str, code: &str, own: f64, at: &dyn Fn(f64) -> f64) -> f64 {
    if !here(line) || code != "K325" {
        return own;
    }
    [14., 20., 26.].into_iter().fold(own, |y, v| js::max(y, at(v)))
}
/// Baengma: glass on steel ribs, hung from the wall above the doors, with the
/// name under it (46463, 52883). `v` is the wall. False leaves the bronze roof.
pub fn baengma_porch(s: &Site, v: f64) -> bool {
    if !here(&s.b.course.line.code) {
        return false;
    }
    let steel = 0x9c958d;
    s.box_(Mat::GLASS, 1., v + 1.9, 4.02, 40., 3.9, 0.03, 0xcfdcda);
    for (at, high) in [(0.1, 0.22), (2., 0.12), (3.8, 0.18)] {
        s.box_(Mat::STEEL, 1., v + at, 3.92, 40., 0.12, high, steel);
    }
    for i in js::range_to(0., 16.) {
        let u = -19. + 2.5 * i;
        s.box_(Mat::STEEL, u, v + 1.95, 3.9, 0.1, 3.9, 0.16, steel);
        if i % 2. == 0. {
            s.rod([u, v + 0.1, 6.1], [u, v + 3.6, 4.05], 0.03, 0xb9bdbc);
        }
    }
    s.band(1., v + 0.55, 3.35, 5.6, 0.12, 0.56, 0x2357a5);
    true
}
/// Parts of the square in front of a station. `front` is the front of the house,
/// `land` the ground at u, v.
pub fn square(s: &Site, front: f64, land: &dyn Fn(f64, f64) -> f64) {
    if !here(&s.b.course.line.code) {
        return;
    }
    match &*s.stop.code {
        // The house is lifted off the slope: its footing goes down into it.
        "K325" => s.box_(Mat::BASE, -3., -1., -4.1, 34., 13., 7.2, 0xb4b0a6),
        "K324" => clock(s, 13., front + 13., land),
        _ => {}
    }
}
/// Station clock on a post in a round brick bed (24270). Its place on the square
/// is an estimate.
fn clock(s: &Site, u: f64, v: f64, land: &dyn Fn(f64, f64) -> f64) {
    let p = s.at([u, v, 0.]);
    if s.b.on_street(p.x, p.z, 1.6) {
        return;
    }
    let y = land(u, v);
    let ring = |r: f64, lo: f64, w: f64, hi: f64, color: u32| drum(s, u, v, r, -PI, PI, y + lo, y + hi, 16., &|_| color, w);
    ring(1.2, -0.3, 1.2, 0.55, 0x96604c);
    ring(1.28, 0.55, 1.28, 0.65, 0xb9b4a8);
    ring(1.28, 0.65, 1., 0.65, 0xb9b4a8);
    ring(1., 0.6, 0., 0.72, 0x5d6b3c);
    let black = 0x24282a;
    s.rod([u, v, y + 0.6], [u, v, y + 1.3], 0.16, black);
    s.rod([u, v, y + 1.3], [u, v, y + 3.1], 0.07, black);
    let point = |k: f64, r: f64, o: f64| -> Spot {
        let t = 2. * PI * k / 16.;
        [u + r * js::sin(t), v + o, y + 3.5 + r * js::cos(t)]
    };
    for o in [-1., 1.] {
        for k in js::range(0., 16.) {
            s.quad(0xefeee6, &[point(k, 0., o * 0.13), point(k, 0.34, o * 0.13), point(k + 1., 0.34, o * 0.13)]);
            s.quad(black, &[point(k, 0.34, o * 0.14), point(k + 1., 0.34, o * 0.14), point(k + 1., 0.43, o * 0.14), point(k, 0.43, o * 0.14)]);
        }
        // Ten past ten.
        for (t, r) in [(-1.05, 0.17), (1.05, 0.26)] {
            s.rod([u, v + o * 0.145, y + 3.5], [u + r * js::sin(t), v + o * 0.145, y + 3.5 + r * js::cos(t)], 0.014, black);
        }
    }
    for k in js::range(0., 16.) {
        s.quad(black, &[point(k, 0.43, 0.14), point(k + 1., 0.43, 0.14), point(k + 1., 0.43, -0.14), point(k, 0.43, -0.14)]);
    }
}

//! Stations whose signals beside the player's road are placed, and what is known
//! of their roads. No list of signals with their places is public, and OSM has none
//! within 2 km of these stations. Distances follow from the rules in `yard.rs` and from
//! the roads that the scene draws, but for the few in `STARTING`.
use crate::course::{Course, Platform};
use crate::scene::guro_yard::guro_layout;
use crate::scene::han::{han_layout, han_siding};
use crate::scene::oryu_yard::oryu_axes;
use crate::scene::rail_signals::Kind;
use crate::scene::turnout::lone_road;
use crate::scene::way::{far_siding_at, gap_at, siding_at};
use crate::scene::wayside::road_axes;
use crate::seoul::map::l1::open_roads;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    /// From the rules alone.
    Rule,
    /// The signals were seen in a photograph.
    Seen,
}
#[derive(Clone, Copy, Debug)]
pub struct Row {
    /// Line that the roads belong to, by the start of its code.
    pub line: &'static str,
    pub name: &'static str,
    pub basis: Basis,
    /// Calling-on lamps under the home signals. Only where they were seen.
    pub calling: bool,
}
const fn rule(line: &'static str, name: &'static str) -> Row {
    Row { line, name, basis: Basis::Rule, calling: false }
}
pub const STATIONS: &[Row] = &[
    rule("K1", "의정부"),
    // Seen: three lamps, a letter indicator, the figure 4 and a shunting signal on one
    // post (blog.naver.com/ianhan/221521921872). The third road, the only one that gets
    // its signals from here, is drawn on the shared map alone.
    Row { line: "K1", name: "광운대", basis: Basis::Seen, calling: false },
    rule("K1", "용산"),
    rule("K1", "구로"),
    // Seen: at the end of the platform towards Dongincheon, left of the road, three
    // lamps with the figure 2 and a low shunting signal of two lamps beside them
    // (photo 3636). The other roads are not seen.
    Row { line: "K1", name: "인천", basis: Basis::Seen, calling: false },
    rule("Kc", "용산"),
    rule("Kc", "청량리"),
    // Seen: yellow and green lit together, without an indicator, between the lines
    // (blog.naver.com/ianhan/220826410416). Est.: for the road to Jungnang.
    Row { line: "Kc", name: "회기", basis: Basis::Seen, calling: false },
    // Seen: a home signal "2장내" with a route indicator of five lamps, and a low one
    // of three lamps between the roads (ko.wikipedia 상봉역_신호기.JPG). Which road
    // they are for is not known, so the places still follow from the rules.
    Row { line: "Kc", name: "상봉", basis: Basis::Seen, calling: false },
    rule("Kc", "망우"),
    rule("Kf", "청량리"),
    // Seen: three lamps left of the outermost road with a low shunting signal beside
    // it, and a head with two arrows under the canopy (blog.naver.com/ianhan/221521921872).
    Row { line: "Kf", name: "상봉", basis: Basis::Seen, calling: false },
    rule("Kf", "망우"),
    // The same post as at K1.
    Row { line: "Kf", name: "광운대", basis: Basis::Seen, calling: false },
    // Incheon of this line is underground, where no signal here is placed.
    rule("Kd", "청량리"),
];
pub fn row(line: &str, name: &str) -> Option<&'static Row> {
    STATIONS.iter().chain(super::more::MORE).find(|r| line.starts_with(r.line) && r.name == name)
}

/// What photographs show on the post of one starting signal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Post {
    /// The start of the code of the line, and the station.
    pub line: &'static str,
    pub name: &'static str,
    /// The way along the line from its first station.
    pub way: f64,
    /// Whether the road is the one the trains of the line run on.
    pub own: bool,
    pub lamps: u8,
    pub route: Option<Kind>,
    /// A shunting signal lower on it.
    pub shunt: bool,
    /// A white plate in the place of the number of the road.
    pub sign: Option<&'static str>,
    /// Three low shunting lamps without a box by themselves next to it.
    pub aside: bool,
    /// The side of the ladder as in `Site`.
    pub ladder: f64,
}
/// A post with nothing on it but the signal and the number.
const fn seen(line: &'static str, name: &'static str, way: f64, lamps: u8) -> Post {
    Post { line, name, way, own: true, lamps, route: None, shunt: false, sign: None, aside: false, ladder: -1. }
}
/// Seen in two photographs of the second road of Daegok towards Neunggok (Commons
/// Seohae_line_39111.jpg and Korail_391000, 2024-04-08). The trains of the Seohae line
/// run on it, and it is a loop to those of `Kc`.
///
/// Both photographs show four lamps and an indicator with letters on that post, too. The
/// line whose own trains run there places the post, and the other one gets it from there.
///
/// Two arrows were seen at Sangbong, in three photographs of a signal under the canopy
/// (blog.naver.com/ianhan/221521921872). Est.: that of road 4, whose sign is in one of
/// them. The trains of the Gyeongchun Line leave there for Cheongnyangni.
///
/// One photograph each shows such a post with the figure 3 at Bubal (sta.nuttari.net), with
/// an indicator, and with the figure 4 at Hanyang Univ. at Ansan (Commons, Seoul Metro
/// 4000, 2024-04-06), without. Est.: the way, from the number of the platform. One at
/// Gwangundae has the figure 4, and nobody knows which way its trains go.
///
/// Geumjeong has two. The one with "ATS" (Commons, Q54303 Geumjeong Station F01) stands by
/// the outermost road, whose platform is on the right. Line 4 changes over from ATC there
/// on the way to Sanbon. The one with the figure 3 (Commons, Seoul Metro Line 1 train
/// leaving Geumjeong) is that of the third platform, where the local trains go south.
///
/// Oido has the figure 3 (see `BESIDE`), and Hoegi neither an indicator nor a sign
/// (`STATIONS`). Three lamps can show every indication of a starting signal here, for the
/// second yellow one is only lit at the home signal of the last station.
const POSTS: &[Post] = &[
    Post { route: Some(Kind::RouteText), shunt: true, ..seen("Ki", "대곡", 1., 4) },
    Post { own: false, route: Some(Kind::RouteText), shunt: true, ..seen("Kc", "대곡", 1., 4) },
    Post { route: Some(Kind::RouteText), shunt: true, ..seen("Kh", "부발", 1., 4) },
    Post { shunt: true, ..seen("Kd", "한대앞", 1., 3) },
    Post { route: Some(Kind::RouteArrows), ladder: 1., ..seen("Kf", "상봉", -1., 3) },
    Post { route: Some(Kind::RouteText), sign: Some("ATS"), aside: true, ..seen("K4", "금정", 1., 3) },
    seen("K1S", "금정", 1., 3),
    seen("K1D", "금정", 1., 3),
    seen("K4", "오이도", -1., 3),
    seen("Kc", "회기", 1., 3),
    seen("Kf", "회기", 1., 3),
];
pub fn post(line: &str, name: &str, way: f64, own: bool) -> Option<&'static Post> {
    POSTS.iter().find(|p| line.starts_with(p.line) && p.name == name && p.way == way && p.own == own)
}

/// Starting signals whose place was worked out from pictures through the front window of a
/// train, in metres from the middle of the station: the line, the station and the way as in
/// `POSTS`. The signals of all roads stand near one cross section, 50 to 95 m before the
/// roads join, and not 26 m beyond the platform. Accurate to 15 or 20 m.
///
/// Chuncheon and Gapyeong are fitted to the points of the map. The way down at Gapyeong is
/// from the back of the signal. Pyeongnae-Hopyeong has no map of its sidings on that side, so
/// it is 103 m, as seen, beyond the platform that is drawn. At Bubal the loop is 5.7 m from
/// the running road at the signal. At Cheongpyeong the pictures give 210 m, and a photograph
/// (Commons, Track of Cheongpyeong Station for Seongbuk) 230 m from the same points.
///
/// Gimyujeong, Sareung, Toegyewon, Samdong and Gonjiam are fitted to the points of the map
/// as well, and Icheon to the end of its platform, within 25 m.
const STARTING: [(&str, &str, f64, f64); 12] = [
    ("Kf", "춘천", -1., 223.),
    ("Kf", "가평", -1., 248.),
    ("Kf", "가평", 1., 248.),
    ("Kf", "청평", -1., 215.),
    ("Kf", "평내호평", -1., 188.),
    ("Kh", "부발", 1., 165.),
    ("Kf", "김유정", -1., 270.),
    ("Kf", "사릉", -1., 245.),
    ("Kf", "퇴계원", -1., 275.),
    ("Kh", "삼동", 1., 155.),
    ("Kh", "곤지암", 1., 145.),
    ("Kh", "이천", 1., 190.),
];
/// Whether they stand there. A train is held at the platform only by a signal within 30 m
/// (`Signals::held`). Before these it would close its doors, leave on red and stop out on the
/// line, so they wait for a rule that looks at the signal itself.
pub const STARTING_AS_SEEN: bool = false;
/// The distance towards `side` along the course, on the shared map.
pub fn starting(c: &Course, st: &Platform, side: f64) -> Option<f64> {
    let here = |s: &&(&str, &str, f64, f64)| c.line.code.starts_with(s.0) && s.1 == st.stop.name && s.2 == side * c.dir;
    STARTING.iter().find(here).filter(|_| STARTING_AS_SEEN && c.line.shared).map(|s| s.3)
}

/// Starting signals with a low shunting signal of two lamps by itself beside them, as in
/// `POSTS`, but whether trains with passengers leave on the road that way, and its number.
/// Seen at Incheon, beside the road that they come in on (photo 3636), and at Oido
/// (Commons, Seoul Metro Class 4000 EMU set 483). Est.: the way at Oido, from the number.
const BESIDE: [(&str, &str, f64, bool, u8); 2] = [("K1", "인천", -1., false, 2), ("K4", "오이도", -1., true, 3)];
/// The number of the road, if it has one of these.
pub fn beside(line: &str, name: &str, way: f64, leaves: bool) -> Option<u8> {
    BESIDE.iter().find(|b| line.starts_with(b.0) && (b.1, b.2, b.3) == (name, way, leaves)).map(|b| b.4)
}

/// Whether such a signal stands at the station, on whichever road.
pub fn attends(line: &str, name: &str, way: f64) -> bool {
    [false, true].iter().any(|leaves| beside(line, name, way, *leaves).is_some())
}

/// Whether another line that runs beside such a post, `c`, gets it from this one.
pub fn lends(line: &str, c: &Course) -> bool {
    let calls = |p: &Post| c.stations.iter().any(|s| s.stop.name == p.name);
    POSTS.iter().any(|p| p.own && p.shunt && line.starts_with(p.line) && calls(p))
}

/// What a road is used for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Use {
    /// Trains run one way, 1 along the course and -1 against it.
    Run(f64),
    /// Trains start both ways.
    Both,
    /// No trains with passengers.
    Yard,
    /// Belongs to another line, whose own course places its signals.
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Road {
    pub x: f64,
    pub used: Use,
    pub number: Option<u8>,
    /// A main road, whose signals stand higher than those of a loop.
    pub main: bool,
}
/// Directions of the roads of `guro_layout`: 1 to 9, then the long-distance pair.
const GURO: [f64; 11] = [-1., -1., 1., 1., -1., -1., -1., 1., 1., -1., 1.];
/// Of the six roads of `han_layout`: express, local and main, down and up each.
const HAN: [f64; 6] = [1., -1., 1., -1., 1., -1.];

/// Roads closer than this are one.
pub const SAME: f64 = 0.3;
/// The roads of the station in a cross section, from left to right.
pub fn roads(c: &Course, st: &Platform, d: f64) -> Vec<Road> {
    let mut out: Vec<Road> = vec![];
    let mut push = |x: f64, used: Use, number: Option<u8>, main: bool| {
        if x.is_finite() && !out.iter().any(|r| (r.x - x).abs() < SAME) {
            out.push(Road { x, used, number, main });
        }
    };
    if let Some(roads) = super::more::yeongdeungpo(c, st, d) {
        for r in roads {
            push(r.x, r.used, r.number, r.main);
        }
    } else if let Some(guro) = guro_layout(c, d) {
        for (i, x) in guro.positions.into_iter().enumerate() {
            push(x, Use::Run(GURO[i] * c.dir), (i < 9).then_some(i as u8 + 1), true);
        }
    } else if let Some(han) = han_layout(c, d) {
        for (x, way) in han.positions.into_iter().zip(HAN) {
            push(x, Use::Run(way * c.dir), None, true);
        }
        // The first two are those of the Gyeongui-Jungang Line, the last two only
        // exist at Noryangjin.
        for (i, x) in han_siding(c, d).into_iter().enumerate() {
            push(x, if (2..8).contains(&i) { Use::Both } else { Use::Other }, None, false);
        }
    } else {
        let gap = gap_at(c, d);
        push(0., Use::Run(1.), None, true);
        push(gap, Use::Run(-1.), None, true);
        for [down, up] in open_roads(c, d).into_iter().flat_map(|r| [[r[0][0], r[1][0]], [r[2][0], r[3][0]]]) {
            push(down, Use::Run(c.dir), None, true);
            push(up, Use::Run(-c.dir), None, true);
        }
        let lone = lone_road(st);
        if st.siding.is_some() {
            if lone != Some(2) {
                push(siding_at(c, d), if lone.is_some() { Use::Both } else { Use::Run(1.) }, None, false);
            }
            if lone != Some(1) {
                push(far_siding_at(c, d), if lone.is_some() { Use::Both } else { Use::Run(-1.) }, None, false);
            }
        }
        // The freight roads of Oryu-dong are not among the axes of the line.
        for x in road_axes(c, d, true).into_iter().chain(oryu_axes(c, d)) {
            push(x, Use::Yard, None, false);
        }
    }
    out.sort_by(|a, b| a.x.total_cmp(&b.x));
    out
}

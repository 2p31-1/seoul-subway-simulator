//! Stations whose signals beside the player's road are placed, and what is known
//! of their roads. Distances are not here: no list of signals with their places is
//! public, and OSM has none within 2 km of these stations. They follow from the
//! rules in `yard.rs` and from the roads that the scene draws.
use crate::course::{Course, Platform};
use crate::scene::guro_yard::guro_layout;
use crate::scene::han::{han_layout, han_siding};
use crate::scene::oryu_yard::oryu_axes;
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

/// Starting signals with a shunting signal lower on the same post: the start of the
/// code of the line, the station, the way along the line from its first station, and
/// whether the road is the one its own trains run on.
///
/// Seen in two photographs of the second road of Daegok towards Neunggok (Commons
/// Seohae_line_39111.jpg and Korail_391000, 2024-04-08). The trains of the Seohae line
/// run on it, and it is a loop to those of `Kc`. One photograph each shows the same at
/// Gwangundae, Bubal and Hanyang Univ. at Ansan, too few to place them.
///
/// Both photographs show four lamps and an indicator with letters on that post, too. The
/// line whose own trains run there places the post, and the other one gets it from there.
const SHUNTS: [(&str, &str, f64, bool); 2] = [("Ki", "대곡", 1., true), ("Kc", "대곡", 1., false)];
pub fn shunts(line: &str, name: &str, way: f64, own: bool) -> bool {
    SHUNTS.iter().any(|s| line.starts_with(s.0) && s.1 == name && s.2 == way && s.3 == own)
}

/// Whether another line that runs beside such a post gets it from this one.
pub fn lends(line: &str) -> bool {
    SHUNTS.iter().any(|s| s.3 && line.starts_with(s.0))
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

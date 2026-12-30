//! `src/scene/stations/neighbour.ts`.
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::{Line, smoothstep};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::byeongjeom_dive::way;
use crate::scene::cut_ends::without_stubs;
use crate::scene::guro_junction::{guro_beside, landed_leg};
use crate::scene::guro_yard::guro_layout;
use crate::scene::geometry::{BESIDE, Batch, Lift, P, P3, ProfilePoint, Sweep};
use crate::scene::off_tracks::on_siding;
use crate::scene::open_concrete;
use crate::scene::open_station::Apron;
use crate::scene::ballast::ballast;
use crate::scene::split_side::CHUNCHEON_ROADS;
use crate::scene::other_lines::{self, Beyond, SHOULDER, Track, beyond, one_hall, partners};
use crate::scene::platform_finish::{OPEN_PAVING, ROOF_DECK};
use crate::scene::rail_ground::{PierSite, grid_start, grid_turn, rail_crosshead, rail_foot, rail_pier_site};
use crate::scene::turnout::{Axis, platform_end};
use crate::scene::geumjeong_links::around_line_one;
use crate::scene::yard_joins::{joins_around, joins_beside};
use crate::scene::way::{far_siding_at, gap_at, siding_at};
use crate::seoul::map::l1::open_roads;
use std::collections::HashMap;

// Platforms of another line beside the ones the player uses. Offsets are
// measured to the right of the outbound track, from the mapped centre lines.
struct Island {
    left: f64,
    right: f64,
    doors: bool,
    post: u32,
    deck: u32,
    beam: u32,
    rows: f64,
    eave: f64,
    rise: f64,
    /// Reach along the line and the shift of the axis, both from the stop towards
    /// Yongmun. Without it the island is as long as the player's own.
    bend: &'static [[f64; 2]],
    /// Height of its rails above the player's.
    lift: f64,
    /// Whose platform it is. On the shared map its edges and ends come from there.
    of: Option<Beyond>,
}
const AERO: Island =
    Island { left: -23.2, right: -17.55, doors: false, post: 0xd7d5cc, deck: 0x746e65, beam: 0x90877e, rows: 0., eave: 5.04, rise: 0.72, bend: &[], lift: 0., of: None };
const DMC: Island =
    Island { left: -23.2, right: -17.65, doors: false, post: 0xb4aca3, deck: 0x706e71, beam: 0x77757a, rows: 0., eave: 5.2, rise: 0.42, bend: &[], lift: 0., of: None };
/// Susaek: a pale round column to each bay under a blue roof (222729415490). The
/// heights are estimates from those photographs.
const SUSAEK: Island =
    Island { left: -37.4, right: -29., doors: true, post: 0xd1cebe, deck: 0x908474, beam: 0xb8b097, rows: 0., eave: 5.35, rise: 0.6, bend: &[], lift: 0., of: None };
const NEUNGGOK: Island =
    Island { left: 5.86, right: 14.85, doors: false, post: 0xa8adb0, deck: 0xb4b2a6, beam: 0x818184, rows: 0., eave: 5.75, rise: -0.5, bend: &[], lift: 0., of: None };
const HOEGI: Island = Island {left: 0., right: 0., doors: true, post: 0xe0ded3, deck: 0x8f9b80, beam: 0x398164, rows: 2.6, eave: 5.1, rise: 1.2, bend: &[], lift: 0., of: Some(Beyond { line: "Kc", left: Some(Track::Down), right: Some(Track::Up) })};
/// Cheongnyangni: flat pale ceilings on one row of round columns (4223, 42003).
/// The heights are estimates from those photographs.
const CHEONGNYANGNI: Island =
    Island { left: -28.1, right: -19.9, doors: true, post: 0xbdb6aa, deck: 0xbab8b1, beam: 0xa9a8a3, rows: 0., eave: 4.9, rise: 0.05, bend: &[], lift: 0., of: None };
const SANGBONG: Island =
    Island { left: 0., right: 0., doors: true, post: 0xe2e0d8, deck: 0x8b8a86, beam: 0xb5afa3, rows: 2.85, eave: 5.3, rise: 1., bend: &[], lift: -3., of: None };
fn islands(line: &Line, code: &str) -> &'static [Island] {
    match (line.code.as_str(), code) {
        // Hoegi: Line 1 runs 4.7 and 18.5 m to the left (photographs 20181 and 5209).
        (_, "K118") => {
            &[Island { left: -17.05, right: -6.25, of: Some(Beyond { line: "K1", left: Some(Track::Down), right: Some(Track::Up) }), ..HOEGI }]
        }
        // Platforms 1 and 2, seen from platform 4 (OSM 623814227). Gyeongchun trains at
        // platform 2 see 3 to 6 instead. For 7 and 8 see cheongnyangni_mainline.rs.
        // The Jungang island beside it, on the same level (25763).
        ("K1", "123") => &[HOEGI],
        ("Kf", "K117") => &[
            Island { left: 8., right: 15.8, of: Some(Beyond { line: "Kc", left: None, right: Some(Track::Down) }), ..CHEONGNYANGNI },
            Island { left: 24.8, right: 33.2, of: Some(Beyond { line: "Kc", left: Some(Track::Up), right: None }), ..CHEONGNYANGNI },
        ],
        (_, "K117") => &[Island { of: Some(Beyond { line: "Kf", left: None, right: Some(Track::Down) }), ..CHEONGNYANGNI }],
        // Neunggok: platforms 3 to 6, Seohae Line in the middle (27939, 27940).
        (_, "K321") => &[
            Island { of: Some(Beyond { line: "Ki", left: Some(Track::Siding), right: Some(Track::Down) }), ..NEUNGGOK },
            Island { left: 22.05, right: 29.14, of: Some(Beyond { line: "Ki", left: Some(Track::Up), right: Some(Track::Far) }), ..NEUNGGOK },
        ],
        // Korea Aerospace University and Digital Media City: tracks 1 and 2 lie 11 to
        // 16 m left of the pair for Yongsan, with platform 1 outside them (26582).
        // The Seoul Station branch uses that pair and sees platform 4 instead.
        ("KcS", "K318") => &[Island { left: 21.9, right: 29.6, of: Some(Beyond { line: "Kc", left: Some(Track::Up), right: None }), ..AERO }],
        ("KcS", "K316") => &[Island { left: 21.2, right: 28.9, of: Some(Beyond { line: "Kc", left: Some(Track::Up), right: None }), ..DMC }],
        // Sangbong: the Gyeongchun island, platforms 4 and 5, beyond the refuge track.
        ("Kc", "K120") => {
            &[Island {
                left: -27.4,
                right: -17.4,
                doors: true,
                post: 0xd9d5cb,
                deck: 0x777573,
                beam: 0xb5afa3,
                rows: 2.6,
                eave: 5.35,
                rise: 1.25,
                bend: &[[-8., 0.3], [40., -1.1], [80., -1.9], [120., -4.], [160., -6.]],
                lift: 3.,
                of: Some(Beyond { line: "Kf", left: Some(Track::Down), right: Some(Track::Up) }),
            }]
        }
        // The Jungang platforms from there: the island of 2 and 3 beside the refuge
        // track, then platform 1. They lie 76 m nearer Cheongnyangni and 3 m lower
        // (OSM 623450833 on layer 1). Places from the mapped tracks, widths estimated.
        (_, "K120") => &[
            Island {
                left: 21.35,
                right: 30.25,
                bend: &[[-161., -9.05], [-120., -6.3], [-80., -3.4], [-40., -1.2], [9., 0.2]],
                of: Some(Beyond { line: "Kc", left: None, right: Some(Track::Down) }),
                ..SANGBONG
            },
            Island {
                left: 37.45,
                right: 43.25,
                rows: 0.,
                bend: &[[-161., -8.7], [-120., -5.9], [-80., -3.2], [-40., -1.1], [9., 0.3]],
                of: Some(Beyond { line: "Kc", left: Some(Track::Up), right: None }),
                ..SANGBONG
            },
        ],
        // The same from a Seohae train: platforms 1 and 2, then 7 and 8.
        ("Ki", "S12") => &[
            Island { of: Some(Beyond { line: "Kc", left: Some(Track::Siding), right: Some(Track::Down) }), ..NEUNGGOK },
            Island { of: Some(Beyond { line: "Kc", left: Some(Track::Up), right: Some(Track::Far) }), ..NEUNGGOK },
        ],
        // Susaek: platforms 1 and 2 outside the pair for Seoul Station, then the two
        // islands of 3 to 6 (OSM 847197055 and 847197053, gate sign 222729415490-14).
        ("KcS", "K317") if line.shared => &[
            Island { left: 17.5, right: 25.6, of: Some(Beyond { line: "Kc", left: Some(Track::Siding), right: Some(Track::Down) }), ..SUSAEK },
            Island { left: 32.4, right: 40.9, of: Some(Beyond { line: "Kc", left: Some(Track::Up), right: Some(Track::Far) }), ..SUSAEK },
        ],
        (_, "K317") if line.shared => &[
            Island { of: Some(Beyond { line: "KcS", left: None, right: Some(Track::Down) }), ..SUSAEK },
            Island { left: -21.7, right: -16.4, of: Some(Beyond { line: "KcS", left: Some(Track::Up), right: None }), ..SUSAEK },
        ],
        (_, "K318") => &[Island { of: Some(Beyond { line: "KcS", left: None, right: Some(Track::Down) }), ..AERO }],
        (_, "K316") => &[Island { of: Some(Beyond { line: "KcS", left: None, right: Some(Track::Down) }), ..DMC }],
        // Jipyeong: the other island stands beyond two tracks (29779).
        (_, "K138") => {
            &[Island { left: -23.4, right: -15.8, doors: false, post: 0xdad7c9, deck: 0x868170, beam: 0xccbc9d, rows: 0., eave: 5.02, rise: 0.9, bend: &[], lift: 0., of: None }]
        }
        _ => &[],
    }
}
// Tracks beside those platforms that lie too close to the player's own for the
// mapped background. Distance from the stop towards Yongmun, then the offset
// as metres (Hoegi) or as a share of the spacing between the mains (Neunggok).
type Road = (bool, &'static [[f64; 2]]);
fn roads(c: &Course, code: &str) -> &'static [Road] {
    if !korail(c) {
        return &[];
    }
    match code {
        // Jipyeong: the main towards Wonju and road 3, on the far side of the island.
        "K138" if c.line.shared => &[
            (false, &[[-470., -2.6], [-425., -5.9], [-350., -4.3], [-300., -5.7], [-250., -9.], [-200., -13.6], [0., -14.2], [160., -14.7]]),
            (false, &[[-345., -0.1], [-300., -1.6], [-250., -4.6], [-200., -9.1], [0., -9.7], [160., -10.6]]),
            // The first yard road (OSM 587692682), too near for the mapped background.
            (false, &[[-261., 0.], [-240., 2.6], [-200., 4.9], [-160., 4.5], [-120., 4.6], [0., 5.2], [120., 5.7], [160., 5.9]]),
        ],
        // Yongsan: the through road between the pair (OSM 405672581), which leaves the
        // road for Yongmun and returns to it. OSM has it 4.0 m from that road and 3.0 m
        // from the other, too close for two trains. The middle is an estimate.
        "K110" if c.line.code == "Kc" => &[(false, &[[-315., 0.], [-262., 3.2], [-150., 3.5], [165., 3.5], [210., 3.3], [258., 0.]])],
        // Chuncheon: the roads of platforms 5 and 3 (OSM 478408638, 942194598 and 203125338). The
        // first really comes from the up main and crosses the down road at a slip; that crossing is left out.
        // 3번 선로는 본선을 지도에 넘기는 자리(162.1 m)까지이고, 배경의 칸을 거기서 잘라 잇는다(`terminal_yards::cut`). 끝의 값은
        // 지도에서 잰 하행과의 사이다. 더 길게 적으면 토막은 그 자리에서 끝나는데 배경의 칸은 숨어 레일이 빈다.
        "P140" if c.line.shared => &[
            (false, &[[-272., 0.], [-150., CHUNCHEON_ROADS[0]], [160., CHUNCHEON_ROADS[0]]]),
            (false, &[[-314., 4.2], [-270., CHUNCHEON_ROADS[1]], [100., CHUNCHEON_ROADS[1]], [162.1, 5.44]]),
        ],
        "K118" if c.line.shared => &[],
        "K118" => &[(false, &[[-640., -4.6], [110., -4.6], [175., -9.2]])],
        // On the shared map the Seohae Line brings its own refuge tracks.
        "K321" if c.line.shared => &[],
        "K321" => &[
            (true, &[[-250., 0.466], [-120., 0.12], [120., 0.12], [250., 0.466]]),
            (true, &[[-250., 0.588], [-120., 0.88], [120., 0.88], [250., 0.588]]),
        ],
        _ => &[],
    }
}
fn korail(c: &Course) -> bool {
    c.line.code.starts_with("Kc") || c.line.code.starts_with("Kf")
}
/// Line 1 where both it and the Jungang Line are on the shared map.
fn line_one(c: &Course) -> bool {
    c.line.code == "K1" && c.line.shared
}
/// Yongsan, the Jungang tracks. Line 1 trains use the other face of platform 2.
pub fn yongsan_jungang(line: &str, code: &str) -> bool {
    line == "Kc" && code == "K110"
}
/// Platform 1 against the wall and the island of platforms 2 and 3, outside the
/// pair. Road 3 lies 12 m from road 2 (OSM 634602548).
pub fn yongsan_jungang_aprons(c: &Course, st: &Platform, gap: f64) -> Vec<Apron> {
    let e = st.edge;
    let (single, island) = (e + 5., 12. - e);
    if c.dir > 0. {
        vec![Apron { left: -single, right: -e, fence: -1. }, Apron { left: gap + e, right: gap + island, fence: 0. }]
    } else {
        vec![Apron { left: -island, right: -e, fence: 0. }, Apron { left: gap + e, right: gap + single, fence: 1. }]
    }
}
/// Digital Media City and Korea Aerospace University: the pair for Seoul Station
/// and the pair for Yongsan share the island of platforms 2 and 3 between them.
/// Its far face belongs to the other service, so its width comes from there.
pub fn shared_aprons(c: &Course, st: &Platform, gap: f64) -> Option<Vec<Apron>> {
    if !matches!(&*st.stop.code, "K316" | "K318") {
        return None;
    }
    let row = match &*c.line.code {
        "Kc" => Beyond { line: "KcS", left: Some(Track::Up), right: None },
        "KcS" => Beyond { line: "Kc", left: None, right: Some(Track::Down) },
        _ => return None,
    };
    let [l, r] = beyond(c, &st.stop.name, &row, 0.)?.at(st.d);
    let (e, single) = (st.edge, st.edge + js::max(4.1, js::min(7.7, js::or(st.width.unwrap_or(0.), 5.3))));
    Some(if l < 0. {
        vec![Apron { left: l, right: -e, fence: 0. }, Apron { left: gap + e, right: gap + single, fence: 1. }]
    } else {
        vec![Apron { left: -single, right: -e, fence: -1. }, Apron { left: gap + e, right: r, fence: 0. }]
    })
}
/// A road this far above the player's rails stands on a viaduct, a lower one on a walled bank.
const HIGH: f64 = 3.2;
/// From the axis of a single track to the edge of its slab.
const HALF_DECK: f64 = 2.7;
/// The islands of other lines drawn at a station: both ends and the sides there.
pub fn island_slabs(c: &Course, st: &Platform) -> Vec<other_lines::Slab> {
    if !(korail(c) || c.line.code == "Ki" && c.line.shared) {
        return vec![];
    }
    let slab = |row: &Island| beyond(c, &st.stop.name, row.of.as_ref()?, row.right - row.left);
    islands(&c.line, &st.stop.code).iter().filter_map(slab).collect()
}
/// The middle of another line's island, where a mast at `x` would stand on it or in its doors.
/// There it clears both faces. Which masts really stand on these islands is not surveyed: an estimate.
pub fn island_middle(c: &Course, d: f64, x: f64) -> Option<f64> {
    // Half a footing and the room in front of the doors.
    const ROOM: f64 = 0.5;
    let on = |slab: other_lines::Slab| {
        let ([a, z], [l, r]) = (slab.ends(), slab.at(d));
        (d >= a - 1. && d <= z + 1. && x > l - ROOM && x < r + ROOM).then_some((l + r) / 2.)
    };
    island_slabs(c, c.nearest(d)).into_iter().find_map(on)
}
/// Centre line of a neighbouring track between `a` and `z`.
pub struct Neighbour {
    pub a: f64,
    pub z: f64,
    kind: Kind,
}
#[derive(Clone, Copy)]
enum Kind {
    /// A row of the table above and the distance of its stop.
    Table(f64, Road),
    /// A road of another line on the shared map (scene/other_lines.rs).
    Line(usize),
}
impl Neighbour {
    /// How its rails lie above the player's, where they have a level of their own.
    pub fn lift(&self) -> Option<Lift> {
        match self.kind {
            Kind::Line(i) => {
                debug_assert!(i != BESIDE);
                Some((i, other_lines::rise))
            }
            Kind::Table(..) => None,
        }
    }
    /// Whether the line it belongs to draws its own way at `d` (`other_lines::along`).
    pub fn self_drawn(&self, c: &Course, d: f64) -> bool {
        matches!(self.kind, Kind::Line(i) if other_lines::self_drawn(c, i, d))
    }
    /// The walled bed that carries a road past the platforms (`other_lines::SPURS`).
    pub fn bank(&self, b: &Batch) {
        let (c, Kind::Line(i)) = (&*b.course, self.kind) else { return };
        let (a, z) = (self.a, self.z);
        way(b, a, z, &|d| self.axis(c, d));
        let wide = |d: f64| other_lines::bank(c, i, d);
        if js::min(wide(a), wide(z)) < SHOULDER {
            return;
        }
        if other_lines::rise(c, i, (a + z) / 2.) > HIGH {
            return self.deck(b, i);
        }
        // The wide side faces the Gyeongchun tracks from either direction.
        let side = if c.track.lane.is_some() { 1. } else { -1. };
        let half = |d: f64| (wide(d) + SHOULDER) / 2.;
        let centre = |d: f64| self.axis(c, d) + side * (wide(d) - SHOULDER) / 2.;
        let w = js::max(half(a), half(z));
        let lay = |key: Mat, points: &[ProfilePoint], color: u32| {
            let o = Sweep { shift: Some(&centre), stretch: Some(&|d| half(d) / w), ..Sweep::default() };
            b.sweep_with(key, a, z, points, color, 2., 3., o);
        };
        lay(Mat::CEMENT, &[P(-w, -9.), P(-w, -0.5)], 0xacaaa2);
        lay(Mat::CEMENT, &[P(w, -0.5), P(w, -9.)], 0xacaaa2);
        lay(ballast(&b.kit), &[P(-w, -0.5), P(w, -0.5)], 0xc2bbb0);
    }
    /// The viaduct under a road that passes high over the ground: one slab for
    /// tracks side by side, parapets on its outer edges and single columns. Drawn
    /// `raised` with the rails. Its form follows the Ansan Line decks in way.rs.
    fn deck(&self, b: &Batch, i: usize) {
        let (c, a, z) = (&*b.course, self.a, self.z);
        let up = |d: f64| other_lines::rise(c, i, d);
        // Distance to the next track on the same slab.
        let partner = |d: f64, side: f64| {
            let roads = other_lines::other_roads(c).filter(|(j, [p, q])| *j != i && *p <= d && d <= *q);
            let near = roads.filter(|(j, _)| js::abs(other_lines::rise(c, *j, d) - up(d)) < 1.);
            let gaps = near.map(|(j, _)| (other_lines::axis(c, j, d) - other_lines::axis(c, i, d)) * side);
            gaps.filter(|g| *g > 0.5 && *g < 2. * HALF_DECK).min_by(f64::total_cmp)
        };
        let half = |d: f64, side: f64| partner(d, side).map_or(HALF_DECK, |g| g / 2.);
        let (left, right) = (|d: f64| self.axis(c, d) - half(d, -1.), |d: f64| self.axis(c, d) + half(d, 1.));
        let centre = |d: f64| (left(d) + right(d)) / 2.;
        let slab = [P(-0.5, -0.5), P(0.5, -0.5), P(0.5, -1.55), P(-0.5, -1.55), P(-0.5, -0.5)];
        let form = Sweep { shift: Some(&centre), stretch: Some(&|d| right(d) - left(d)), ..Sweep::default() };
        b.sweep_with(Mat::CEMENT, a, z, &slab, 0xb7b6af, 2., 2.5, form);
        let mid = (a + z) / 2.;
        for (side, edge) in [(-1., &left as &dyn Fn(f64) -> f64), (1., &right)] {
            if partner(mid, side).is_some() {
                continue;
            }
            let along = || Sweep { shift: Some(edge), ..Sweep::default() };
            let t = side * 0.23;
            let wall = [P(-t, -0.5), P(-t, 0.83), P(0., 0.83), P(0., -1.)];
            b.sweep_with(Mat::CEMENT, a, z, &wall, 0xdadbd7, 2., 2.5, along());
            for y in [1.02, 1.23] {
                let tube = [P(-t - 0.02, y - 0.03), P(-t, y + 0.03), P(-t + 0.02, y - 0.03)];
                b.sweep_with(Mat::STEEL, a, z, &tube, 0xbec6c6, 1., 2., along());
            }
        }
        if partner(mid, -1.).is_some() {
            return;
        }
        // One column carries the slab of both tracks.
        let middle = |d: f64| self.axis(c, d) + partner(d, 1.).map_or(0., |g| g / 2.);
        let clear = |site: &PierSite| site.posts.iter().all(|p| !other_lines::blocks(c, site.d, middle(site.d) + p, up(site.d)));
        let (start, turn) = (grid_start(c, 27.), grid_turn(c));
        let mut k = ((a - 12. - start) / 27.).ceil();
        while k * 27. + start < z + 12. {
            let at = k * 27. + start;
            k += 1.;
            let sites = [0., -4., 4., -8., 8.].into_iter().filter_map(|t| rail_pier_site(c, at + t * turn, &middle, &[0.]));
            let Some(PierSite { d, posts }) = sites.into_iter().find(clear) else { continue };
            if d < a || d >= z {
                continue;
            }
            let wide = right(d) - left(d) + partner(d, 1.).unwrap_or(0.);
            let (lo, hi) = (js::min(-wide / 2., posts[0] - 1.3), js::max(wide / 2., posts[posts.len() - 1] + 1.3));
            let soffit = rail_crosshead(b, d, middle(d) + (lo + hi) / 2., -1.53, hi - lo, 0.92, 2.2, 0xbdb9b2);
            for post in posts {
                let foot = rail_foot(c, d, middle(d) + post, -12., 2., 1.9) - up(d);
                if soffit - foot > 0.5 {
                    b.box_(Mat::CEMENT, d, middle(d) + post, (soffit + foot) / 2., 2., soffit - foot + 0.05, 1.9, 0xb7b3a9);
                }
            }
        }
    }
    /// Height of its rails over the running ones.
    pub fn rise(&self, c: &Course, d: f64) -> f64 {
        if let Kind::Line(i) = self.kind { other_lines::rise(c, i, d) } else { 0. }
    }
    pub fn axis(&self, c: &Course, d: f64) -> f64 {
        let (stop, (share, points)) = match self.kind {
            Kind::Line(i) => return other_lines::axis(c, i, d),
            Kind::Table(stop, road) => (stop, road),
        };
        let t = (d - stop) * c.dir;
        let gap = gap_at(c, d);
        let j = points[1..points.len() - 1].iter().take_while(|p| p[0] < t).count() + 1;
        let ([u, p], [v, q]) = (points[j - 1], points[j]);
        // 지평 너머에서는 달리는 선로가 지도로 옮겨 간 만큼 되돌려, 옆 선로를 제자리에 둔다.
        let x = (p + (q - p) * smoothstep(u, v, t)) * if share { gap } else { 1. } - crate::seoul::map::terminal_yards::moved(c, d);
        if c.dir > 0. { x } else { gap - x }
    }
}
/// The lateral place at `d` of the road in row `n` of the table for `st`, and how far beyond the stop
/// that row goes. Before its beginning it keeps to the first place.
pub fn beside_road(c: &Course, st: &Platform, n: usize, d: f64) -> Option<(f64, f64)> {
    let road = roads(c, &st.stop.code).get(n)?;
    Some((Neighbour { a: d, z: d, kind: Kind::Table(st.d, *road) }.axis(c, d), road.1[road.1.len() - 1][0]))
}
/// 표의 선로 가운데 `d`에서 끝나는 것마다 그 끝의 자리.
pub fn ends_at(c: &Course, d: f64) -> Vec<[f64; 2]> {
    let st = c.nearest(d);
    let ended = roads(c, &st.stop.code).iter().filter(|road| js::abs(st.d + road.1[road.1.len() - 1][0] * c.dir - d) < 0.05);
    let place = |road: &Road| {
        let x = Neighbour { a: d, z: d, kind: Kind::Table(st.d, *road) }.axis(c, d);
        let p = c.place(d, x * c.layout_sign(d), 0.);
        [p.x, p.z]
    };
    ended.map(place).collect()
}
/// Centre lines of the neighbouring tracks between `a` and `z`.
pub fn neighbour_roads(c: &Course, a: f64, z: f64) -> Vec<Neighbour> {
    let st = c.nearest((a + z) / 2.);
    let part = |road: &Road| {
        let mut ends = [road.1[0][0], road.1[road.1.len() - 1][0]].map(|t| st.d + t * c.dir);
        js::sort_by(&mut ends, |p, q| p - q);
        let (from, to) = (js::max(a, ends[0]), js::min(z, ends[1]));
        (to - from >= 0.1).then_some(Neighbour { a: from, z: to, kind: Kind::Table(st.d, *road) })
    };
    let lines = other_lines::other_roads(c).filter_map(|(i, [from, to])| {
        let (from, to) = (js::max(a, from), js::min(z, to));
        (to - from >= 0.1).then_some(Neighbour { a: from, z: to, kind: Kind::Line(i) })
    });
    roads(c, &st.stop.code).iter().filter_map(part).chain(lines).collect()
}
/// Whether something at `x` and `y` stands between or close to the rails of a
/// neighbouring track.
pub fn on_neighbour(c: &Course, d: f64, x: f64, y: f64) -> bool {
    neighbour_roads(c, d - 0.1, d + 0.1).iter().any(|r| {
        let up = r.rise(c, d);
        js::abs(r.axis(c, d) - x) < 1.95 && y > up - 1.5 && y < up + 4.
    }) || joins_around(c, d).into_iter().chain(landed_leg(c, d)).any(|r| js::abs(r - x) < 1.95)
}
/// Axis of a neighbouring track whose trains would brush a mast at `x`.
pub fn road_beside(c: &Course, d: f64, x: f64) -> Option<f64> {
    let roads = neighbour_roads(c, d - 0.1, d + 0.1);
    let merging = if c.line.shared { merging_roads(c, d) } else { vec![] };
    roads.iter().map(|r| r.axis(c, d)).chain(joins_beside(c, d)).chain(landed_leg(c, d)).chain(merging).find(|r| js::abs(r - x) < BRUSH)
}
/// The roads of other lines that run into the player's own just before or after `d`. Their
/// drawing stops where the rails would lie on each other, but their trains go on.
fn merging_roads(c: &Course, d: f64) -> Vec<f64> {
    const POINTS: f64 = 25.;
    let own = |d: f64, x: f64| js::min(js::abs(x), js::abs(x - gap_at(c, d))) < 1.7;
    let end = |r: Neighbour| {
        let near = [r.a, r.z].into_iter().filter(|at| js::abs(at - d) < POINTS - 0.1 && (*at - d) * (r.a + r.z - 2. * at) >= 0.);
        near.map(|at| r.axis(c, at) + if js::abs(r.axis(c, at)) < 1.7 { 0. } else { gap_at(c, d) - gap_at(c, at) }).find(|x| own(d, *x))
    };
    neighbour_roads(c, d - POINTS, d + POINTS).into_iter().filter(|r| js::abs(r.rise(c, (r.a + r.z) / 2.)) < LEVEL).filter_map(end).collect()
}
/// Half a train and half a mast with the room between them.
const BRUSH: f64 = 1.98;
/// Roads farther up or down than this hang from supports of their own.
const LEVEL: f64 = 1.5;
/// Axes of the player's pair and of all the roads beside it on about its level.
pub fn level_roads(c: &Course, d: f64) -> Vec<f64> {
    let others = neighbour_roads(c, d - 0.1, d + 0.1);
    let others = others.iter().filter(|r| js::abs(r.rise(c, d)) < LEVEL).map(|r| r.axis(c, d));
    [0., gap_at(c, d)].into_iter().chain(others).chain(joins_beside(c, d)).chain(landed_leg(c, d)).chain(merging_roads(c, d)).collect()
}
/// The place of the outer mast of a portal over `rails` that would stand at `x`, on the side
/// `side`, without reaching over a road that climbs or falls away: behind the last road on the
/// level, or halfway to the one that leaves it. None where the mast would stand in the way of
/// any road there, and on the other lines, where it is not measured.
pub fn mast_beside(c: &Course, d: f64, rails: &[f64], x: f64, side: f64) -> Option<f64> {
    if !c.line.code.starts_with("K1") {
        return None;
    }
    let base = portal_level(c, d, rails);
    let mut level = rails.to_vec();
    level.extend(joins_beside(c, d).into_iter().chain(landed_leg(c, d)));
    let mut away = vec![];
    for r in neighbour_roads(c, d - 0.1, d + 0.1) {
        let up = r.rise(c, d) - base;
        if js::abs(up) < LEVEL {
            level.push(r.axis(c, d));
        } else if (-6. ..8.).contains(&up) {
            // A train in a bore below or on a high deck passes clear of the mast.
            away.push(r.axis(c, d));
        }
    }
    let own = [[0., 0.], [gap_at(c, d), c.beside(d)]];
    for [axis, up] in open_roads(c, d).into_iter().flatten().chain(own) {
        if js::abs(up - base) < LEVEL { level.push(axis) } else { away.push(axis) }
    }
    let brushes = |roads: &[f64], x: f64| roads.iter().copied().find(|r| js::abs(r - x) < BRUSH);
    let mut x = x;
    for _ in 0..8 {
        let Some(road) = brushes(&level, x) else { break };
        x = road + side * 2.41;
    }
    if let Some(road) = brushes(&away, x) {
        // The road next to it on the way back to the portal.
        let inner = level.iter().chain(&away).map(|r| (road - r) * side).filter(|t| *t > 0.02).reduce(js::min)?;
        x = road - side * inner / 2.;
    }
    // Between two roads that part the mast may stand a little closer to both.
    let clear = level.iter().chain(&away).all(|r| js::abs(r - x) >= BRUSH - 0.13);
    (clear && rails.iter().all(|r| (x - r) * side > 0.)).then_some(x)
}
/// Where a portal over `rails` that would reach to `x` has to end instead, because its beam would
/// cross a road on that side so much higher that it hangs in the way of the trains there: halfway
/// between that road and the one before it.
pub fn beam_end(c: &Course, d: f64, rails: &[f64], x: f64, side: f64) -> Option<f64> {
    let last = rails.iter().copied().reduce(if side > 0. { js::max } else { js::min })?;
    let base = portal_level(c, d, rails);
    let mut roads: Vec<[f64; 2]> = rails.iter().map(|x| [*x, base]).collect();
    roads.extend([[0., 0.], [gap_at(c, d), c.beside(d)]]);
    roads.extend(joins_beside(c, d).into_iter().map(|x| [x, 0.]));
    roads.extend(neighbour_roads(c, d - 0.1, d + 0.1).iter().map(|r| [r.axis(c, d), r.rise(c, d)]));
    roads.extend(open_roads(c, d).into_iter().flatten());
    let within = |r: f64| (r - last) * side > 0.02 && (x + side * BRUSH - r) * side > 0.;
    // The beam hangs 6.4 m over its own rails and the arms under it at 5 m. The train takes up the first 4 m.
    let high = roads.iter().filter(|[r, up]| within(*r) && (0.7..8.).contains(&(up - base))).map(|r| r[0]);
    let road = high.reduce(|p, q| if (q - p) * side < 0. { q } else { p })?;
    let inner = roads.iter().map(|[r, _]| (road - r) * side).filter(|t| *t > 0.02).reduce(js::min)?;
    (inner >= 3.4).then_some(road - side * inner / 2.)
}
/// The rails under a portal, measured from the player's: Line 1 also puts up portals over the mains
/// that lie lower beside the ramp of its own down road.
fn portal_level(c: &Course, d: f64, rails: &[f64]) -> f64 {
    let on = |x: f64| rails.iter().any(|r| js::abs(r - x) < 0.02);
    if on(0.) {
        return 0.;
    }
    if on(gap_at(c, d)) {
        return c.beside(d);
    }
    open_roads(c, d).into_iter().flatten().find(|[x, _]| on(*x)).map_or(0., |[_, up]| up)
}
/// Where a portal over `rails` has to open for higher roads that run between them, as the
/// Gyeongui Line does through the yard north of Yongsan: the ends of the beams on both sides.
pub fn beam_gaps(c: &Course, d: f64, rails: &[f64]) -> Vec<[f64; 2]> {
    let mut rails = rails.to_vec();
    js::sort_by(&mut rails, |p, q| p - q);
    let others = neighbour_roads(c, d - 0.1, d + 0.1).iter().map(|r| [r.axis(c, d), r.rise(c, d)]).collect::<Vec<_>>();
    let mains = open_roads(c, d).into_iter().flatten();
    let base = portal_level(c, d, &rails);
    // 금정에서 4호선의 두 선로는 같은 높이의 1호선을 사이에 두고도 저마다의 기둥을 갖는다.
    let least = if around_line_one(c, d) { -1. } else { 0.7 };
    let high: Vec<f64> = others.into_iter().chain(mains).filter(|[_, up]| (least..8.).contains(&(up - base))).map(|r| r[0]).collect();
    let gap = |pair: &[f64]| {
        let within = || high.iter().copied().filter(|x| *x > pair[0] + 0.02 && *x < pair[1] - 0.02);
        let (first, last) = (within().reduce(js::min)?, within().reduce(js::max)?);
        (first - pair[0] >= 3.4 && pair[1] - last >= 3.4).then_some([(pair[0] + first) / 2., (last + pair[1]) / 2.])
    };
    rails.windows(2).filter_map(gap).collect()
}
/// The same for the express pair and the mains that Line 1 lays beside its own pair.
pub fn mains_beside(c: &Course, d: f64, x: f64) -> Option<f64> {
    open_roads(c, d)?.into_iter().find(|[axis, up]| js::abs(axis - x) < 1.7 && js::abs(*up) < 1.5).map(|[axis, _]| axis)
}
/// The width of a bush at `x` of which no twig reaches the trains, up to `width`. The cards of a bush
/// reach 0.77 of its drawn width from the root, and that is up to 1.22 times `width` (`seoul_facades::tree`). None where hardly anything would be left.
pub fn bush_beside(c: &Course, d: f64, x: f64, width: f64) -> Option<f64> {
    let level = |r: &Neighbour| js::abs(r.rise(c, d)) < 4.;
    let others = neighbour_roads(c, d - 0.1, d + 0.1).into_iter().filter(level).map(|r| r.axis(c, d));
    let open = open_roads(c, d).into_iter().flatten().filter(|[_, up]| js::abs(*up) < 4.).map(|[x, _]| x);
    let own = [0., gap_at(c, d), siding_at(c, d), far_siding_at(c, d)];
    // The yard at Guro and the fork south of it, which the station and the junction draw.
    let yard = guro_layout(c, d).map(|g| g.positions.to_vec()).unwrap_or_default();
    let fork = if c.line.shared { guro_beside(c, d) } else { vec![] }.into_iter().filter(|[_, up]| js::abs(*up) < 4.).map(|[x, _]| x);
    let near = others.chain(open).chain(own).chain(yard).chain(fork).chain(joins_around(c, d)).chain(landed_leg(c, d)).fold(f64::INFINITY, |near, r| js::min(near, js::abs(r - x)));
    let fit = js::min(width, (near - 1.65) / 0.95);
    (fit > 0.6).then_some(fit)
}
/// 다른 선로의 가운데에서 이보다 가까운 울타리와 벽은 그 선로에 자리를 내준다.
pub const BESIDE_ROAD: f64 = 2.4;
/// Stretches of a trackside fence that stay clear of the neighbouring tracks.
pub fn beside_neighbours(c: &Course, a: f64, z: f64, x: impl Fn(f64) -> f64) -> Vec<(f64, f64)> {
    open_parts(c, [0., c.length], a, z, BESIDE_ROAD, x)
}
/// The same for the side tracks of the map alone. Those are there on every line.
fn off_sidings(c: &Course, within: [f64; 2], a: f64, z: f64, x: impl Fn(f64) -> f64) -> Vec<(f64, f64)> {
    let n = js::max(1., js::ceil((z - a) / 2.));
    let at = |i: f64| a + (z - a) * i / n;
    let free: Vec<bool> = js::through(0., n, 1.).map(|i| !on_siding(c, at(i), x(at(i)))).collect();
    if free.iter().all(|f| *f) {
        return vec![(a, z)];
    }
    let mut out: Vec<(f64, f64)> = vec![];
    for (i, _) in free.windows(2).enumerate().filter(|(_, ends)| ends[0] && ends[1]) {
        let (u, v) = (at(i as f64), at(i as f64 + 1.));
        match out.last_mut() {
            Some(last) if u - last.1 < 0.01 => last.1 = v,
            _ => out.push((u, v)),
        }
    }
    without_stubs(c, within, [a, z], out, &x)
}
/// The parts of a wall of the tables. The tracks of other lines pass through it on the shared
/// map only, and the side tracks everywhere. `room` is what they need from the middle of the wall.
pub fn wall_parts(c: &Course, within: [f64; 2], a: f64, z: f64, room: f64, x: impl Fn(f64) -> f64) -> Vec<(f64, f64)> {
    if c.line.shared { open_parts(c, within, a, z, room, x) } else { off_sidings(c, within, a, z, x) }
}
/// The same for a wall that begins and ends at `within`.
pub fn open_parts(c: &Course, within: [f64; 2], a: f64, z: f64, room: f64, x: impl Fn(f64) -> f64) -> Vec<(f64, f64)> {
    let mut roads = neighbour_roads(c, a, z);
    // Not the roads in a bore below or on a deck above.
    let mid = (a + z) / 2.;
    roads.retain(|r| js::abs(r.rise(c, mid)) < 4.);
    let mains = open_roads(c, mid).is_some();
    if roads.is_empty() && !mains && !c.line.shared {
        return off_sidings(c, within, a, z, x);
    }
    // Line 1 runs beside its own express pair and mains.
    let on_mains = |d: f64| {
        let d = js::max(a + 1e-6, js::min(z - 1e-6, d));
        mains && open_roads(c, d).is_some_and(|r| r.iter().any(|[axis, up]| js::abs(axis - x(d)) < room && js::abs(*up) < 1.5))
    };
    let n = js::ceil((z - a) / 2.);
    let mut out: Vec<(f64, f64)> = vec![];
    for i in js::range(0., n) {
        let (u, v) = (a + (z - a) * i / n, a + (z - a) * (i + 1.) / n);
        let joined = || joins_around(c, (u + v) / 2.).iter().chain(&landed_leg(c, (u + v) / 2.)).any(|r| js::abs(r - x((u + v) / 2.)) < room);
        let covered = roads.iter().any(|r| u < r.z && v > r.a && [u, v].iter().any(|&d| js::abs(r.axis(c, d) - x(d)) < room));
        if covered || on_mains(u) || on_mains(v) || joined() || on_siding(c, u, x(u)) || on_siding(c, v, x(v)) {
            continue;
        }
        match out.last_mut() {
            Some(last) if u - last.1 < 0.01 => last.1 = v,
            _ => out.push((u, v)),
        }
    }
    without_stubs(c, within, [a, z], out, &x)
}
/// Neunggok: one row of gates leads to all platforms, 1 and 2, 3 to 6 of the Seohae Line, 7 and 8
/// (33344, 41457, 43069), and one changes through the hall behind it (31376, 43070, 43071).
pub fn neunggok_hall(c: &Course, st: &Platform) -> bool {
    let here = matches!((&*c.line.code, &*st.stop.code), ("Kc", "K321") | ("Ki", "S12"));
    !WEB_LOOK && here && other_lines::apart(c, "Kc", "Ki", &st.stop.name)
}
/// Whether the stairs at `x` in the hall lead to the trains of another line. `own` are the player's.
pub fn to_other_line(c: &Course, st: &Platform, x: f64, own: f64) -> bool {
    if matches!(&*st.stop.code, "K321" | "S12") {
        let on = |[left, right]: [f64; 2]| x > left && x < right;
        return neunggok_hall(c, st) && island_slabs(c, st).iter().any(|slab| on(slab.at(st.d)));
    }
    js::abs(x - own) > 0.1
}
/// Every platform under the building over the tracks, with those of the other line
/// where the two share it.
pub fn hall_aprons(c: &Course, st: &Platform, aprons: &[Apron]) -> Vec<Apron> {
    let mut out = aprons.to_vec();
    if one_hall(c, &st.stop.name) || neunggok_hall(c, st) {
        out.extend(island_slabs(c, st).iter().map(|slab| slab.at(st.d)).map(|[left, right]| Apron { left, right, fence: 0. }));
        js::sort_by(&mut out, |p, q| p.left - q.left);
    }
    out
}
/// Both sides of that building. It also crosses the road beyond the outermost island
/// of the other line, as it crosses the player's own refuge tracks.
pub fn hall_sides(c: &Course, st: &Platform, under: &[Apron], [lo, hi]: [f64; 2]) -> [f64; 2] {
    let mut sides = [js::min_of(under.iter().map(|p| p.left).chain([lo])), js::max_of(under.iter().map(|p| p.right).chain([hi]))];
    if one_hall(c, &st.stop.name) || neunggok_hall(c, st) {
        let between = |row: &&Island| row.of.as_ref().is_some_and(|of| of.left.is_some() && of.right.is_some());
        for row in islands(&c.line, &st.stop.code).iter().filter(between) {
            let Some(slab) = row.of.as_ref().and_then(|of| beyond(c, &st.stop.name, of, row.right - row.left)) else { continue };
            let [left, right] = slab.at(st.d);
            sides = [js::min(sides[0], left - 2. * st.edge), js::max(sides[1], right + 2. * st.edge)];
        }
    }
    // At Cheongnyangni the piers, 0.7 m outside, would stand in the way of the Bundang trains.
    if c.line.shared && matches!(&*c.line.code, "Kc" | "KcS" | "Kf" | "KfG") {
        let roads: Vec<f64> = neighbour_roads(c, st.d - 0.1, st.d + 0.1).iter().map(|r| r.axis(c, st.d)).collect();
        for (x, side) in sides.iter_mut().zip([-1., 1.]) {
            while let Some(road) = roads.iter().find(|r| js::abs(*r - (*x + side * 0.7)) < 2.6) {
                *x = road + side * 2.;
            }
        }
    }
    sides
}
/// The sides of a building over the tracks whose outer columns, 1.39 m beyond the span, clear the
/// trains there: the refuge track runs along the back of the Gyeongchun platform at Cheongnyangni.
pub fn clear_span(c: &Course, st: &Platform, lo: f64, hi: f64) -> (f64, f64) {
    const OUT: f64 = 1.39 + BRUSH;
    let (mut left, mut right) = (lo, hi);
    if st.stop.code != "K117" || !c.line.shared {
        return (left, right);
    }
    for d in [-8., 0., 8.].map(|t| st.d + t) {
        let own = [0., gap_at(c, d), siding_at(c, d), far_siding_at(c, d)];
        for x in neighbour_roads(c, d - 0.1, d + 0.1).iter().map(|r| r.axis(c, d)).chain(own) {
            if x < lo && lo - x < OUT {
                left = js::max(left, x + OUT);
            } else if x > hi && x - hi < OUT {
                right = js::min(right, x - OUT);
            }
        }
    }
    (left, right)
}
/// The overbridge at Hoegi also crosses the nearer Line 1 track. Its outer pier
/// stands on the platform between the two.
pub fn bridge_span(c: &Course, st: &Platform, lo: f64, hi: f64) -> (f64, f64) {
    if st.stop.code != "K118" || !korail(c) {
        return (lo, hi);
    }
    let gap = gap_at(c, st.d);
    // In the app the stairs of that platform come up into the hall, and the pier stands beyond them.
    let reach = if WEB_LOOK || !c.line.shared { 10.9 } else { 14.4 };
    if c.dir > 0. { (-reach, hi) } else { (lo, gap + reach) }
}
/// The platform of the other line under the building at Hoegi. One changes there through the hall over
/// the tracks (24517, 30427). Where its stairs stand along the platform is an estimate.
pub fn hoegi_beside(c: &Course, st: &Platform) -> Option<other_lines::Slab> {
    let here = matches!((&*c.line.code, &*st.stop.code), ("Kc" | "Kf", "K118") | ("K1", "123"));
    if WEB_LOOK || !here || !c.line.shared {
        return None;
    }
    let row = islands(&c.line, &st.stop.code).first()?;
    beyond(c, &st.stop.name, row.of.as_ref()?, row.right - row.left)
}
/// The platforms whose stairs lead into the hall, with that one.
pub fn hoegi_aprons(c: &Course, st: &Platform, under: &[Apron]) -> Vec<Apron> {
    let mut out = under.to_vec();
    if let Some(slab) = hoegi_beside(c, st) {
        let [left, right] = slab.at(st.d);
        out.push(Apron { left, right, fence: 0. });
        js::sort_by(&mut out, |p, q| p.left - q.left);
    }
    out
}
/// Where the heads of people on those stairs reach the roof of the platform.
fn hoegi_well(c: &Course, st: &Platform) -> Option<[f64; 2]> {
    hoegi_beside(c, st)?;
    if korail(c) {
        return Some([st.d - 1.6, st.d + 7.2]);
    }
    // From the end wall of the building of Line 1 (gyeongin_halls.rs) down its flight.
    let ends = [0.2, 10.6].map(|t| st.d + c.dir * t);
    Some([js::min(ends[0], ends[1]), js::max(ends[0], ends[1])])
}
// The mapped rows beside those tracks would lie across them.
/// Points of the drawn roads and their direction.
struct Lines(HashMap<(i32, i32), Vec<[f64; 4]>>);
fn cell(x: f64, z: f64) -> (i32, i32) {
    ((x / 3.).floor() as i32, (z / 3.).floor() as i32)
}
/// Whether the mapped row from `x`, `z` to `u`, `v` is one of the roads drawn here.
/// A siding that runs into such a road at an angle keeps its rails up to 1.7 m from it.
pub fn neighbour_mapped(c: &Course, [x, z, u, v]: [f64; 4]) -> bool {
    let line = c.memo.peek(|| {
        let mut line: Vec<[f64; 4]> = vec![];
        let mut add = |d: f64, axis: &dyn Fn(f64) -> f64| {
            let [p, q] = [d - 1., d + 1.].map(|d| c.place(d, axis(d), 0.));
            let (dx, dz) = (q.x - p.x, q.z - p.z);
            let length = js::hypot(&[dx, dz]);
            line.push([(p.x + q.x) / 2., (p.z + q.z) / 2., dx / length, dz / length]);
        };
        for st in c.stations.iter().filter(|st| !roads(c, &st.stop.code).is_empty()) {
            for d in js::upto(st.d - 650., st.d + 650., 4.) {
                if c.nearest(d).index != st.index {
                    continue;
                }
                for road in neighbour_roads(c, d, d + 4.) {
                    add(d + 2., &|d| road.axis(c, d));
                }
            }
        }
        // Its own refuge tracks. One distance serves the whole platform, while the
        // mapped ones wander up to 1.5 m from it.
        for st in c.stations.iter().filter(|st| korail(c) && matches!(st.siding.as_deref(), Some("inner" | "outer"))) {
            // The inner pair of the Gyeongui Line runs on to the next station.
            let far = if c.line.shared { 900. } else { 650. };
            for d in js::upto(st.d - far, st.d + far, 3.).filter(|d| c.nearest(*d).index == st.index) {
                for road in [siding_at, far_siding_at] {
                    if js::abs(road(c, d)) > 0.5 && js::abs(road(c, d) - gap_at(c, d)) > 0.5 {
                        add(d, &|d| road(c, d) * c.layout_sign(d));
                    }
                }
            }
        }
        for (i, [a, z]) in other_lines::other_roads(c) {
            for d in js::upto(a, z, 3.) {
                add(d, &|d| other_lines::axis(c, i, d) * c.layout_sign(d));
            }
        }
        let mut cells: HashMap<_, Vec<_>> = HashMap::new();
        for p in line {
            cells.entry(cell(p[0], p[1])).or_default().push(p);
        }
        Lines(cells)
    });
    let (dx, dz, x, z) = (u - x, v - z, (x + u) / 2., (z + v) / 2.);
    let length = js::hypot(&[dx, dz]);
    let (i, j) = cell(x, z);
    let near = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).filter_map(|k| line.0.get(&k)).flatten();
    near.into_iter().any(|[u, v, p, q]| {
        let (off, turn) = (js::abs((x - u) * q - (z - v) * p), js::abs(dx * q - dz * p) / length);
        js::hypot(&[u - x, v - z]) < 3. && (off < 1.7 || turn < 0.044)
    })
}

pub fn neighbours(b: &Batch, st: &Platform, f: f64) {
    let c = &*b.course;
    let code = &*st.stop.code;
    let rows = if korail(c) || c.line.code == "Ki" && c.line.shared || line_one(c) { islands(&c.line, code) } else { &[] };
    if rows.is_empty() {
        return;
    }
    let (from, to, gap) = (platform_end(c, st, -1.), platform_end(c, st, 1.), gap_at(c, st.d));
    if code == "K138" && !c.line.shared {
        rail(b, from, to, gap - st.edge - 0.32, f);
    }
    let floor = f;
    for row in rows {
        // The line it belongs to draws it itself (scene/station.rs).
        if row.of.as_ref().is_some_and(|of| b.part || partners(c, &st.stop.name).iter().any(|(o, _)| o.line.code == of.line)) {
            continue;
        }
        // A raised platform stands on the ground the player's rails lie on.
        let (f, foot, waist) = (floor + row.lift, js::min(0., row.lift) - 1.36, row.lift + 0.37);
        let [a, z] = match row.bend {
            [first, .., last] => {
                let mut ends = [first[0], last[0]].map(|t| st.d + t * c.dir);
                js::sort_by(&mut ends, |p, q| p - q);
                ends
            }
            _ => [from, to],
        };
        let slab = row.of.as_ref().and_then(|of| beyond(c, &st.stop.name, of, row.right - row.left));
        let [a, z] = slab.as_ref().map_or([a, z], |slab| slab.ends());
        let shift = |d: f64| {
            if let Some(slab) = &slab {
                let ([l, r], [p, q]) = (slab.at(d), slab.at((a + z) / 2.));
                return (l + r - p - q) / 2.;
            }
            if row.bend.is_empty() {
                return 0.;
            }
            let t = (d - st.d) * c.dir;
            // Rounding may carry the last frame past the end of the table.
            let j = row.bend.iter().position(|p| p[0] >= t).unwrap_or(row.bend.len() - 1).max(1);
            let ([u, p], [v, q]) = (row.bend[j - 1], row.bend[j]);
            c.dir * (p + (q - p) * js::min(1., js::max(0., (t - u) / (v - u))))
        };
        let along = || Sweep { shift: Some(&shift), ..Sweep::default() };
        let (l, r) = if c.dir > 0. { (row.left, row.right) } else { (gap - row.right, gap - row.left) };
        let (l, r) = slab.as_ref().map_or((l, r), |slab| slab.at((a + z) / 2.).into());
        let (mid, half) = ((l + r) / 2., (r - l) / 2.);
        let bed = [
            P3(l, foot, 0.17), P3(l, waist, 0.38), P3(l + 0.135, f - 0.15, 0.54), P3(r - 0.135, f - 0.15, 0.54), P3(r, waist, 0.38),
            P3(r, foot, 0.17),
        ];
        b.sweep_with(Mat::CEMENT, a, z, &bed, 0xa4a39d, 2., 3.2, along());
        let top = [P3(l, f - 0.16, 0.55), P(l, f), P(r, f), P3(r, f - 0.16, 0.38)];
        b.sweep_with(OPEN_PAVING, a, z, &top, 0x949290, 2.12, 3.2, along());
        for end in [a, z] {
            b.box_(Mat::CEMENT, end, mid + shift(end), (f + foot) / 2., 2. * half, f - foot, 0.16, 0x777875);
        }
        for s in [-1., 1.] {
            let x = mid + s * half;
            let mark = x - s * 0.72;
            let pads = [P(mark - 0.152, f + 0.0105), P(mark + 0.152, f + 0.0105)];
            b.sweep_with(open_concrete::tactile(b, Mat::BUMPS, true), a, z, &pads, 0xffffff, 0.304, 2., along());
            if row.doors { screens(b, a, z, x - s * 0.2, s, f, &shift) } else { rail(b, a, z, x - s * 0.32, f) }
        }
        roof(b, a, z, mid, half, f, row, &shift, hoegi_well(c, st));
    }
}

fn screens(b: &Batch, a: f64, z: f64, x: f64, s: f64, f: f64, shift: Axis) {
    let along = || Sweep { shift: Some(shift), ..Sweep::default() };
    let face = |y: f64, h: f64, material: Mat, color: u32, out: f64| {
        let line = [P(x + out, y), P(x + out, y + h)];
        b.sweep_with(material, a, z, &line, color, 1., 3.2, along());
        b.sweep_with(material, a, z, &[line[1], line[0]], color, 1., 3.2, along());
    };
    face(f, 0.34, Mat::PAINT, 0x9ba3ab, 0.);
    face(f + 0.34, 1.74, Mat::GLASS, 0x8ebed6, 0.);
    let head = [P(x - 0.13, f + 2.08), P(x - 0.13, f + 2.74), P(x + 0.13, f + 2.74), P(x + 0.13, f + 2.08), P(x - 0.13, f + 2.08)];
    b.sweep_with(Mat::PAINT, a, z, &head, 0xc4c9ca, 1., 3.2, along());
    face(f + 2.36, 0.07, Mat::PAINT, 0x6fc3b1, s * 0.14);
    face(f + 2.36, 0.07, Mat::PAINT, 0x6fc3b1, -s * 0.14);
    let n = js::round((z - a) / 2.5);
    for i in js::range_to(0., n) {
        let d = a + (z - a) * i / n;
        b.box_(Mat::STEEL, d, x + shift(d), f + 1.06, 0.12, 2.1, 0.17, 0x9da5a9);
    }
}

fn rail(b: &Batch, a: f64, z: f64, x: f64, f: f64) {
    const GREY: u32 = 0xb4b9bb;
    let bays = js::round((z - a) / 3.4);
    let pitch = (z - a) / bays;
    for i in js::range(0., bays) {
        let (u, v) = (a + i * pitch + 0.35, a + (i + 1.) * pitch - 0.35);
        for h in [0.18, 1.12] {
            b.box_(Mat::STEEL, (u + v) / 2., x, f + h, 0.05, 0.05, v - u, GREY);
        }
        for d in [u, v] {
            b.box_(Mat::STEEL, d, x, f + 0.56, 0.05, 1.12, 0.05, GREY);
        }
        for j in js::range(1., 6.) {
            let d = u + (v - u) * j / 6.;
            for s in [-1., 1.] {
                let (p, q) = (d - s * 0.012, d + s * 0.012);
                b.quad(Mat::STEEL, b.coord(p, x, f + 0.2), b.coord(q, x, f + 0.2), b.coord(q, x, f + 1.1), b.coord(p, x, f + 1.1), GREY, 1.);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn roof(b: &Batch, a: f64, z: f64, mid: f64, half: f64, f: f64, row: &Island, shift: Axis, well: Option<[f64; 2]>) {
    /// Half the width of an opening over stairs.
    const OPEN: f64 = 1.5;
    let w = half + 0.35;
    let at = |q: f64| row.lift + row.eave + row.rise * (1. - js::pow(q / w, 2.));
    let sheet = |from: f64, to: f64| -> Vec<ProfilePoint> {
        (0..7)
            .map(|i| {
                let q = from + (to - from) * i as f64 / 6.;
                P(q, at(q))
            })
            .collect()
    };
    let whole = || vec![sheet(-w, w)];
    let beside = || vec![sheet(-w, -OPEN), sheet(OPEN, w)];
    let bays = well.map_or(vec![(a, z, whole())], |[u, v]| vec![(a, u, whole()), (u, v, beside()), (v, z, whole())]);
    let centre = |d: f64| mid + shift(d);
    let along = || Sweep { shift: Some(&centre), ..Sweep::default() };
    for (a, z, tops) in &bays {
        for top in tops {
            let skin: Vec<ProfilePoint> = top.iter().map(|p| P(p[0], p[1] + 0.08)).collect();
            b.sweep_with(crate::scene::open_concrete::deck(b), *a, *z, &skin, 0xc8cdcc, 1.6, 3.2, along());
            let under: Vec<ProfilePoint> = top.iter().rev().copied().collect();
            b.sweep_with(ROOF_DECK, *a, *z, &under, row.deck, 0.8, 3.2, Sweep { lum: Some(&|_, _, _| 1.5), ..along() });
        }
    }
    if let Some([u, v]) = well {
        for s in [-1., 1.] {
            let (x, y) = (s * OPEN, at(OPEN));
            let trim = [P(x - 0.04, y + 0.1), P(x - 0.04, y - 0.16), P(x + 0.04, y - 0.16), P(x + 0.04, y + 0.1)];
            b.sweep_with(Mat::PAINT, u, v, &trim, row.beam, 1., 3.2, along());
        }
    }
    for s in [-1., 1.] {
        let (x, y) = (s * w, at(w));
        let fascia = [P(x - 0.05, y + 0.1), P(x - 0.05, y - 0.2), P(x + 0.05, y - 0.2), P(x + 0.05, y + 0.1)];
        b.sweep_with(Mat::PAINT, a, z, &fascia, row.beam, 1., 3.2, along());
    }
    let n = js::round((z - a) / 7.3);
    let pitch = (z - a) / n;
    for i in js::range(0., n) {
        let d = a + (i + 0.5) * pitch;
        let mid = centre(d);
        let open = well.is_some_and(|[u, v]| d > u - 0.3 && d < v + 0.3);
        for top in if open { beside() } else { whole() } {
            for pair in top.windows(2) {
                let ([p, y, _], [q, h, _]) = (pair[0], pair[1]);
                b.rod(Mat::PAINT, b.coord(d, mid + p, y - 0.12), b.coord(d, mid + q, h - 0.12), 0.14, row.beam, 0.22);
            }
        }
        let posts: &[f64] = if js::truthy(row.rows) { &[-row.rows, row.rows] } else { &[0.] };
        for &q in posts {
            b.pole(Mat::PAINT, d, mid + q, (f + at(q) - 0.2) / 2., 0.2, at(q) - 0.2 - f, row.post);
        }
    }
    for s in [-1., 1.] {
        let (x, y) = (s * half * 0.62, at(half * 0.62) - 0.34);
        b.sweep_with(Mat::LAMP, a + 2., z - 2., &[P(x - 0.07, y), P(x + 0.07, y)], 0xfff4de, 1., 3.2, along());
    }
}

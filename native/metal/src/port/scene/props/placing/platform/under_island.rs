//! What stands on the islands below ground: air coolers, telephones with their
//! plates, baskets, extinguishers and cases. They have no wall to stand at. Which
//! things a station has and what they stand beside was seen in the photographs
//! named at each row. Which column it is cannot be read in them, so it is drawn
//! by lot from the code of the station, an estimate. The models are those of
//! `under.rs`, and so are the words for the metres. A thing at a column or a seat
//! has its back to it and looks along the platform.
use super::under::{ANY, BLUE, CABINET, NEXT, RED, Thing, YELLOW, draw, lot, two_models};
use super::under_b::BASKET;
use super::under_c::CART;
use super::under_low::{BLUE_BASKET, GREEN_BASKET, ORANGE_BASKET, STEEL_POST};
use super::*;
use crate::course::Frame;
use crate::scene::geometry::BoxCall;
use crate::scene::stations::platform_lift::platform_lift;
use std::cell::Cell;

/// What a thing stands at. The metres run from the middle of the platform in the
/// direction of the first course, or are `ANY` or `NEXT`. `NEXT` is the other
/// face of the same column, if it is free, or else the nearest place.
#[derive(Clone, Copy)]
pub(super) enum By {
    /// A face of a column that looks along the platform.
    Post(f64),
    /// The end of a bench.
    Seat(f64),
    /// The wall down the middle of an island (`core` and `divider` of the forms).
    Wall(f64),
    /// In the row of the columns and right past one, with its back to the doors.
    /// It looks to the middle of the island.
    Beside(f64),
}

/// Each island that has columns gets the whole row once.
pub(super) fn things(line: &str, stop: &str) -> &'static [(Thing, By)] {
    use By::*;
    use Thing::*;
    match (line, stop) {
        // A blue plate on a column (46807). The telephone below it is an estimate.
        ("K6", "610") => &[(Phone(BLUE, YELLOW), Post(ANY))],
        // The plate (41943), a basket beside a column (29992, 41943), the row (38548).
        ("K7", "714") => &[(Phone(RED, YELLOW), Post(ANY)), (BASKET, Post(ANY)), (Row(under_row::RED_COFFEE_LAST), Post(ANY))],
        // On both sides of a column with the name sheets (2465, 33716). The row (859, 38792).
        ("K5" | "K5M", "532") => &[(Tower, Post(ANY)), (Tower, Post(NEXT)), (Row(under_row::COFFEE_LAST), Post(ANY))],
        // A cooler (41434), the plate and a basket (29986). The row shows its end to
        // somebody who looks along the platform (29986, 38535).
        ("K7", "715") => &[(Tower, Post(ANY)), (Phone(RED, YELLOW), Post(ANY)), (BASKET, Post(ANY)), (Row(under_row::RED_GREEN_CREAM), Beside(ANY))],
        // A cooler (41380, 41383, 41387), the dark cabinet (41383), a bottle (41387),
        // the machine and a cupboard (31273).
        ("K5" | "K5M", "534") => &[(Tower, Post(ANY)), (CABINET, Post(ANY)), (Bottle, Post(ANY)), (Row(under_row::CREAM_GREEN), Post(ANY))],
        // The case before a column (5701, 41957), a basket beside one (41956).
        ("K7", "753") => &[(Case(BLUE), Post(ANY)), (BASKET, Post(ANY))],
        // The plate (2435), a basket (33398), the machine and its cupboard (37199).
        ("K7", "729") => &[(Phone(RED, YELLOW), Post(ANY)), (BASKET, Post(ANY)), (Row(under_row::DRINKS_CUPBOARD), Post(ANY))],
        // A cooler (5642, 5644), the plate (5644, 5645), a coffee machine (3719, 5645).
        ("K7", "742") => &[(Tower, Post(ANY)), (Phone(RED, YELLOW), Post(ANY)), (under_row::YELLOW_COFFEE, Post(ANY))],
        // A cooler (30321, 33890), the plate and a yellow telephone (18786), the row (39567).
        ("K6", "630") => &[(Tower, Post(ANY)), (Phone(RED, YELLOW), Post(ANY)), (Row(under_row::DARK_COFFEE_FIRST), Post(ANY))],
        // A cooler (29278), a bottle on the floor (31038), the machine and its cupboard (36182).
        ("K6", "647") => &[(Tower, Post(ANY)), (Bottle, Post(ANY)), (Row(under_row::DRINKS_CUPBOARD), Post(ANY))],
        // A bottle on the floor (19151, 24791).
        ("K5" | "K5M", "533") => &[(Bottle, Post(ANY))],
        // A cooler (858), the plate (4197), a bottle (20139).
        ("K5" | "K5M", "528") => &[(Tower, Post(ANY)), (Phone(RED, YELLOW), Post(ANY)), (Bottle, Post(ANY))],
        // A cooler at the end of a bench (35009), the plate and a yellow telephone
        // (52949), a bottle on the floor (18778).
        ("K5" | "K5M", "517") => &[(Tower, Seat(ANY)), (Phone(RED, YELLOW), Post(ANY)), (Bottle, Post(ANY))],
        // The dark cabinet and a bottle at the wall (29715).
        ("K5" | "K5M", "538") => &[(CABINET, Wall(ANY)), (Bottle, Wall(NEXT))],
        // A cooler (33491, 53774), the two machines (37683).
        ("K5" | "K5M", "531") => &[(Tower, Post(ANY)), (Row(under_row::DRINKS_COFFEE), Post(ANY))],
        // A cooler (5953, 20143), a bottle on the floor (26506).
        ("K5" | "K5M", "536") => &[(Tower, Post(ANY)), (Bottle, Post(ANY))],
        // A cooler (32841, 34031).
        ("K6", "627") => &[(Tower, Post(ANY))],
        // A cooler (29233, 30963). The large extinguisher on wheels (25976) is drawn
        // as a common one.
        ("K6", "628") => &[(Tower, Post(ANY)), (Bottle, Post(ANY))],
        // The plate (41635).
        ("K6", "635") => &[(Phone(RED, YELLOW), Post(ANY))],
        // A cooler (2479, 41223, 41225), the machine and its cupboard (41224).
        ("K5" | "K5M", "537") => &[(Tower, Post(ANY)), (Row(under_row::DRINKS_CUPBOARD), Post(ANY))],
        // A cooler (7569, 26811, 26812).
        ("K6", "623") => &[(Tower, Post(ANY))],
        // The plate (20161, 24657) and a bottle (20161). The telephone below the
        // plate is an estimate.
        ("K7", "711") => &[(Phone(RED, YELLOW), Post(ANY)), (Bottle, Post(ANY))],
        // A cooler (41238, 41242), a bottle (41246, 41247), a basket (20163).
        ("K7", "713") => &[(Tower, Post(ANY)), (Bottle, Post(ANY)), (BASKET, Post(ANY))],
        // The plate (28768) and the cord of a telephone (3778), a bottle and a basket
        // (28768).
        ("K8", "820") => &[(Phone(RED, YELLOW), Post(ANY)), (Bottle, Post(ANY)), (BASKET, Post(ANY))],
        // The steel post beside a column (2462; 20876). The coolers of Seoul Station
        // are not in this table.
        ("K1" | "K1S" | "K1D", "124" | "133") => &[(STEEL_POST, Post(ANY))],
        // A cooler beside a column (755; 29700, 28962).
        ("K2", "201" | "243") => &[(Tower, Post(ANY))],
        // A cooler (35247), the snacks (26231).
        ("K3", "327") => &[(Tower, Post(ANY)), (under_row::SNACKS, Post(ANY))],
        // A cooler (37035), the snacks (37033, 29567), the machine and its cupboard (37034).
        ("K4", "424") => &[(Tower, Post(ANY)), (under_row::SNACKS, Post(ANY)), (Row(under_row::DRINKS_CUPBOARD), Post(ANY))],
        // A cooler with a basket near it (33728), the plate (32186).
        ("K2", "219") => &[(Tower, Post(ANY)), (Phone(RED, YELLOW), Post(ANY)), (GREEN_BASKET, Post(ANY))],
        // The plate on a column (4571).
        ("K2", "228") => &[(Phone(RED, YELLOW), Post(ANY))],
        // The plate on a column (28564), the row (37658).
        ("K3", "330") => &[(Phone(RED, YELLOW), Post(ANY)), (Row(under_row::TAN_COFFEE_FIRST), Post(ANY))],
        // A basket beside a column (38438; 29960).
        ("K2", "229" | "230") => &[(GREEN_BASKET, Post(ANY))],
        // The red pillar (46953), a basket (33267).
        ("K2", "239") => &[(Pillar, Post(ANY)), (GREEN_BASKET, Post(ANY))],
        // Lamps beside a name board (33613), the pillar at the same wall (20106).
        ("K2", "241") => &[(Lamps, Wall(ANY)), (Pillar, Wall(NEXT))],
        // On both sides of a column with the name sheet (33864). The machine and a cream
        // cupboard (39427).
        ("K3", "309") => &[(Tower, Post(ANY)), (Tower, Post(NEXT)), (Row(under_row::CREAM_CUPBOARD), Post(ANY))],
        // Two machines of one kind (36370).
        ("K3", "313") => &[(Row(under_row::GREY_DRINKS), Post(ANY))],
        // The snacks (36967; 24330; 39555; 39513).
        ("K3", "320" | "321" | "334" | "345") => &[(under_row::SNACKS, Post(ANY))],
        // The plate, a basket and the machine with its cupboard (39464).
        ("K3", "323") => &[(Phone(RED, YELLOW), Post(ANY)), (ORANGE_BASKET, Post(ANY)), (Row(under_row::DRINKS_CUPBOARD), Post(ANY))],
        // The row (36986).
        ("K3", "324") => &[(Row(under_row::COFFEE_LAST), Post(ANY))],
        // Two machines apart from each other (39480).
        ("K3", "326") => &[(under_row::GREEN_DRINKS, Post(ANY)), (under_row::TAN_COFFEE, Post(ANY))],
        // The pillar and a cooler (41371), the row (36680), a coffee machine (41373).
        ("K3", "329") => &[(Pillar, Post(ANY)), (Tower, Post(ANY)), (Row(under_row::TAN_COFFEE_LAST), Post(ANY)), (under_row::RED_COFFEE, Post(ANY))],
        // A cooler and the plate at one column (29684).
        ("K3", "332") => &[(Tower, Post(ANY)), (Phone(RED, YELLOW), Post(NEXT))],
        // A basket beside a column (28519), the snacks (38329), the machine and a dark
        // cupboard (38330).
        ("K3", "340") => &[(ORANGE_BASKET, Post(ANY)), (under_row::SNACKS, Post(ANY)), (Row(under_row::GREEN_DARK), Post(ANY))],
        // A basket and the machine with its cupboard (39657), the snacks (39656).
        ("K4", "417") => &[(BLUE_BASKET, Post(ANY)), (under_row::SNACKS, Post(ANY)), (Row(under_row::DRINKS_CUPBOARD), Post(ANY))],
        // A basket and a machine (40172).
        ("K4", "421") => &[(BLUE_BASKET, Post(ANY)), (under_row::WHITE_DRINKS, Post(ANY))],
        // A cooler and the steel post on both sides of a column (33704). The machine and
        // its cupboard (38721).
        ("K4", "419") => &[(Tower, Post(ANY)), (STEEL_POST, Post(NEXT)), (Row(under_row::DRINKS_CUPBOARD), Post(ANY))],
        // The row (40207).
        ("K4", "422") => &[(Row(under_row::DARK_CUPBOARD), Post(ANY))],
        // The machine and its cupboard (40197).
        ("K4", "425") => &[(Row(under_row::DRINKS_CUPBOARD), Post(ANY))],
        // Coolers in both rows (41884, 41885), a basket (41885), the row (31226), the
        // snacks (29395, 41885).
        ("K4", "433") => &[
            (Tower, Post(ANY)),
            (Tower, Post(ANY)),
            (BLUE_BASKET, Post(ANY)),
            (Row(under_row::COFFEE_LAST), Post(ANY)),
            (under_row::SNACKS, Post(ANY)),
        ],
        // A drinks machine beside a column (29580).
        ("Ka", "I116") => &[(Drinks(0xe9ebec), Post(ANY))],
        // A cooler beside a column (39280, 39281). The wire bin there has no model.
        ("K9" | "K9X", "914") => &[(Tower, Post(ANY))],
        // The large extinguisher before a column (26531).
        ("K9" | "K9X", "920") => &[(CART, Post(ANY))],
        // A cooler (30181) and the large extinguisher (33783) before columns.
        ("K9" | "K9X", "934") => &[(Tower, Post(ANY)), (CART, Post(ANY))],
        _ => &[],
    }
}

/// What a set of its own (Line 9, Incheon Line 1) drew on the islands, for
/// station.rs to keep.
#[derive(Default)]
pub struct Stands {
    /// Columns and middles of the benches, as in `Isles`.
    pub posts: Vec<[f64; 3]>,
    pub seats: Vec<[f64; 2]>,
    /// From the foot of each flight to its top.
    pub stairs: Vec<[f64; 2]>,
}

/// What station.rs drew on its islands.
pub(crate) struct Isles<'a> {
    /// Both edges of each island.
    pub spans: &'a [[f64; 2]],
    /// Columns: distance, lateral place and radius, or half the width.
    pub posts: &'a [[f64; 3]],
    /// Middles of the benches.
    pub seats: &'a [[f64; 2]],
    /// Openings in the floor, from and to.
    pub pits: &'a [[f64; 2]],
    /// Guiding strips, by their distance from the middle and from the edges.
    pub trail: &'a [f64],
    pub lanes: Option<f64>,
    /// Half the width of a wall that fills the middle.
    pub core: Option<f64>,
    /// Where nothing stands at that wall: ways through it and name boards.
    pub gaps: &'a [[f64; 2]],
    pub floor: f64,
}

/// From the edge to a thing: the warning strip with its last row 1.25 m from the
/// edge, and 0.6 m to walk past.
pub(super) const PASS: f64 = 1.85;
/// As in `under.rs`: 11 m of stairs on either side of the middle, and 11.07 m.
const STAIRS: f64 = 11. + FOOT;
const FOOT: f64 = 11.07;
/// Left free in front of a thing, and beside a guiding strip.
const FRONT: f64 = 0.6;

/// A place for the back of a thing. `d` and `x` are on the face it stands at.
#[derive(Clone, Copy)]
struct Site {
    d: f64,
    x: f64,
    /// Where it looks: along the distances, or to the side at a wall.
    way: f64,
    /// Middle and radius of the column or half of the bench. None at a wall.
    at: Option<[f64; 3]>,
}
impl Site {
    fn same(&self, other: &Site) -> bool {
        self.at.zip(other.at).is_some_and(|(p, q)| js::abs(p[0] - q[0]) < 0.01 && js::abs(p[1] - q[1]) < 0.01)
    }
}

/// How far a thing reaches from the face, and how high.
fn reach(thing: Thing) -> [f64; 2] {
    match thing {
        Thing::Phone(..) => [0.42, 2.52],
        // Its plate reaches up to the boards that hang low.
        Thing::Pillar => [2. * thing.out() + 0.02, 2.37],
        // Nothing stands right under a sign either.
        _ => [2. * thing.out() + 0.02, 2.1],
    }
}
/// Things that hang on a round column keep to it. The others stand clear of its foot.
fn back(thing: Thing) -> f64 {
    if matches!(thing, Thing::Phone(..)) { -0.02 } else { 0.03 }
}

struct Room<'a> {
    st: &'a Platform,
    dir: f64,
    isles: &'a Isles<'a>,
    span: [f64; 2],
    boxes: Vec<BoxCall>,
    lift: Option<[f64; 2]>,
}
impl Room<'_> {
    /// Metres from the middle of the platform on the ground, the same from
    /// either direction.
    fn ground(&self, site: &Site) -> [f64; 3] {
        let axis = (self.span[0] + self.span[1]) / 2.;
        [(site.d - self.st.d) * self.dir, (site.x - axis) * self.dir, site.way * self.dir]
    }
    /// All places of one kind for a thing, from one end of the platform to the other.
    fn sites(&self, by: By, thing: Thing) -> Vec<Site> {
        let gap = back(thing);
        let [left, right] = self.span;
        let ends = |[d, x, r]: [f64; 3]| [-1., 1.].map(|way| Site { d: d + way * (r + gap), x, way, at: Some([d, x, r]) });
        let on = |x: f64| x > left && x < right;
        let middle = (left + right) / 2.;
        // What is wider than a column moves to the middle until the way along the edge
        // is left.
        let wide = matches!(thing, Thing::Row(_) | Thing::Drinks(_));
        let least = PASS + thing.half() + 0.01;
        let inward = |site: Site| {
            if wide && right - left > 2. * least { Site { x: js::max(left + least, js::min(right - least, site.x)), ..site } } else { site }
        };
        let mut list: Vec<Site> = match by {
            By::Post(_) => self.isles.posts.iter().copied().filter(|p| on(p[1])).flat_map(ends).map(inward).collect(),
            By::Seat(_) => self.isles.seats.iter().filter(|p| on(p[1])).map(|&[d, x]| [d, x, self.bench(d, x)]).flat_map(ends).collect(),
            By::Wall(_) => {
                let far = js::floor(self.st.half);
                let faces = move |half: f64, o: f64| [-1., 1.].map(|way| Site { d: self.st.d + o, x: middle + way * half, way, at: None });
                self.isles.core.map_or(vec![], |half| js::range(-far, far + 1.).flat_map(|o| faces(half, o)).collect())
            }
            By::Beside(_) => {
                // 등은 기둥 줄의 가운데보다 문 쪽으로, 가장자리를 따라 걷는 길만 남기고 물린다. 하계는 승강장 끝에서
                // 벌어지는 선로 탓에 섬이 8.52 m로 좁아, 기둥 줄에 맞추면 앞이 유도로에 3 cm 걸려 놓을 곳이 없었다.
                let past = |&[d, x, r]: &[f64; 3]| {
                    let way = js::sign(middle - x);
                    let (row, walk) = (x - way * thing.out(), PASS + 0.01);
                    let back = if way > 0. { js::min(row, left + walk) } else { js::max(row, right - walk) };
                    [-1., 1.].map(|to| Site { d: d + to * (r + 0.05 + thing.half()), x: back, way, at: None })
                };
                self.isles.posts.iter().filter(|p| on(p[1]) && js::abs(p[1] - middle) > 0.5).flat_map(past).collect()
            }
        };
        list.retain(|site| self.free(site, thing));
        // To a centimetre, so that the order is that of the ground.
        let key = |site: &Site| self.ground(site).map(|v| js::round(v * 100.));
        list.sort_by(|p, q| {
            let ([a, b, c], [i, j, k]) = (key(p), key(q));
            a.total_cmp(&i).then(b.total_cmp(&j)).then(c.total_cmp(&k))
        });
        list
    }
    /// Half the length of the bench at a place, from its boxes.
    fn bench(&self, d: f64, x: f64) -> f64 {
        let own = |q: &&BoxCall| js::abs(q.d - d) < 1.5 && js::abs(q.x - x) < 0.35 && q.y < self.isles.floor + 1. && js::abs(q.l) < 3.2;
        self.boxes.iter().filter(own).map(|q| js::abs(q.d - d) + js::abs(q.l) / 2.).fold(0.9, js::max)
    }
    /// The space a thing takes up with its front: along and across the platform.
    fn space(&self, site: &Site, thing: Thing) -> [[f64; 2]; 2] {
        let (half, front) = (thing.half(), reach(thing)[0] + FRONT);
        let order = |p: f64, q: f64| [js::min(p, q), js::max(p, q)];
        if site.at.is_none() {
            return [[site.d - half, site.d + half], order(site.x, site.x + site.way * front)];
        }
        [order(site.d, site.d + site.way * front), [site.x - half, site.x + half]]
    }
    fn free(&self, site: &Site, thing: Thing) -> bool {
        let ([along, across], [left, right], st) = (self.space(site, thing), self.span, self.st);
        let meets = |[a, z]: [f64; 2], [from, to]: [f64; 2]| a < to && z > from;
        // The way along both edges. At a wall the front is on that way.
        let spare = if site.at.is_none() { FRONT } else { 0. };
        if across[0] - left < PASS - spare || right - across[1] < PASS - spare {
            return false;
        }
        // The stairs in the middle, openings in the floor, a lift and the ends.
        let near = if meets(along, [st.d, st.d]) { 0. } else { js::min(js::abs(along[0] - st.d), js::abs(along[1] - st.d)) };
        let far = js::max(js::abs(along[0] - st.d), js::abs(along[1] - st.d));
        if near < STAIRS || far > st.half - 3. || self.isles.pits.iter().any(|&[from, to]| meets(along, [from - FOOT, to + FOOT])) {
            return false;
        }
        if site.at.is_none() && self.isles.gaps.iter().any(|&gap| meets(along, gap)) {
            return false;
        }
        if self.lift.is_some_and(|[at, room]| [at, -at].iter().any(|at| meets(along, [st.d + at - room, st.d + at + room]))) {
            return false;
        }
        let middle = (left + right) / 2.;
        let sides = self.isles.lanes.into_iter().flat_map(|side| [left + side, right - side]);
        // A thing right before or behind a column, within the width of that, leaves a
        // strip beside the column as it was. A bench gives no such cover.
        let covered = self.isles.posts.iter().any(|p| site.at == Some(*p) && across[0] >= p[1] - p[2] && across[1] <= p[1] + p[2]);
        let apart = 0.15 + if covered { 0.05 } else { FRONT };
        if self.isles.trail.iter().map(|at| middle + at).chain(sides).any(|x| meets(across, [x - apart, x + apart])) {
            return false;
        }
        if self.isles.posts.iter().any(|&[d, x, r]| meets(along, [d - r, d + r]) && meets(across, [x - r, x + r]) && site.at.is_none_or(|at| at != [d, x, r])) {
            return false;
        }
        let high = reach(thing)[1];
        self.boxes.iter().all(|q| {
            let ends = |at: f64, size: f64| [at - js::abs(size) / 2., at + js::abs(size) / 2.];
            let (l, w) = (ends(q.d, q.l), ends(q.x, q.w));
            // The coat, the foot and the sheets of the column itself.
            let own = site.at.is_some_and(|[d, x, r]| {
                let inside = |[a, z]: [f64; 2], at: f64| a > at - r - 0.06 && z < at + r + 0.06;
                inside(l, d) && inside(w, x)
            });
            own || !meets(ends(q.y - self.isles.floor, q.h), [0.05, high]) || !meets(l, along) || !meets(w, across)
        })
    }
    /// Where the train back sees the same place of the ground in its own model.
    fn mirror(&self, site: &Site) -> Site {
        let turn = |d: f64, x: f64| [2. * self.st.d - d, self.span[0] + self.span[1] - x];
        let [d, x] = turn(site.d, site.x);
        let at = site.at.map(|[d, x, r]| {
            let [d, x] = turn(d, x);
            let own = self.isles.posts.iter().copied().find(|p| js::abs(p[0] - d) < 0.01 && js::abs(p[1] - x) < 0.01);
            own.unwrap_or([d, x, r])
        });
        Site { d, x, way: -site.way, at }
    }
}

/// Where the things of one island stand.
fn settle(room: &Room, line: &str, stop: &str, list: &[(Thing, By)]) -> Vec<(Thing, Site)> {
    let two = two_models(line);
    let mut out: Vec<(Thing, Site)> = vec![];
    for (i, &(thing, by)) in list.iter().enumerate() {
        let all = |by: By, thing: Thing| -> Vec<Site> {
            let taken = |site: &Site| {
                let [a, b] = room.space(site, thing);
                out.iter().map(|(other, at)| room.space(at, *other)).any(|[p, q]| p[0] < a[1] && p[1] > a[0] && q[0] < b[1] && q[1] > b[0])
            };
            room.sites(by, thing).into_iter().filter(|site| !taken(site) && (!two || room.free(&room.mirror(site), thing))).collect()
        };
        let (By::Post(near) | By::Seat(near) | By::Wall(near) | By::Beside(near)) = by;
        let mut open = all(by, thing);
        let u = |site: &Site| room.ground(site)[0];
        let last = out.last().map(|(_, site)| *site);
        let site = if let Some(last) = last.filter(|_| near == NEXT) {
            // Another column, or the other face of a wall, counts as 200 m more.
            let beside = |site: &Site| if last.at.is_some() { site.same(&last) } else { site.way == last.way };
            let away = |site: &Site| js::abs(u(site) - u(&last)) + if beside(site) { 0. } else { 200. };
            open.into_iter().min_by(|p, q| away(p).total_cmp(&away(q)))
        } else if near.is_nan() || near == NEXT {
            // A column for each thing, and one with both faces free for a pair.
            open.retain(|site| out.iter().all(|(_, other)| !site.same(other)));
            if let Some((next, by)) = list.get(i + 1).copied().filter(|next| matches!(next.1, By::Post(NEXT))) {
                let across = all(by, next);
                let pairs: Vec<Site> = open.iter().copied().filter(|p| across.iter().any(|q| p.same(q) && p.way != q.way)).collect();
                open = if pairs.is_empty() { open } else { pairs };
            }
            let count = open.len();
            // The things of one station are a third of the platform apart.
            if count == 0 { None } else { Some(open[(lot(stop, count) + i * count.div_ceil(3)) % count]) }
        } else {
            open.into_iter().min_by(|p, q| js::abs(u(p) - near).total_cmp(&js::abs(u(q) - near)))
        };
        out.extend(site.map(|site| (thing, site)));
    }
    out
}

/// Called once the station has drawn everything else on its platforms.
pub(crate) fn fit(b: &Batch, st: &Platform, isles: &Isles) {
    let (line, stop) = (&*b.course.line.code, st.stop.code.as_str());
    let list = things(line, stop);
    #[cfg(test)]
    island_rule::keep(st, isles);
    if bare() || WEB_LOOK || list.is_empty() {
        return;
    }
    #[cfg(test)]
    {
        let lanes = |&[left, right]: &[f64; 2]| {
            let sides = isles.lanes.map_or(vec![], |side| vec![left + side, right - side]);
            isles.trail.iter().map(move |at| (left + right) / 2. + at).chain(sides).collect::<Vec<_>>()
        };
        clear::posts(isles.posts, isles.spans.iter().flat_map(lanes).collect());
    }
    let lift = platform_lift(line, stop).map(|lift| [lift.at, lift.width / 2. + 1.5]);
    for &span in isles.spans {
        let boxes = b.boxes.borrow().clone().unwrap_or_default();
        let room = Room { st, dir: b.course.dir, isles, span, boxes, lift };
        for (thing, site) in settle(&room, line, stop, list) {
            if site.at.is_none() {
                draw(b, thing, site.d, site.x, site.way, isles.floor, false);
            } else {
                along(b, &site, |b| draw(b, thing, 0., 0., -site.way, isles.floor, false));
            }
        }
    }
}

thread_local! {
    /// The face of the column that is being served, as the start of an axis
    /// across the platform.
    static FACE: Cell<Frame> = Cell::new(Frame::default());
}
fn face(t: f64) -> Frame {
    let p = FACE.get();
    Frame { x: p.x + p.dx * t, z: p.z + p.dz * t, ..p }
}
/// Draws a model for a wall with its back to a face that looks along the
/// platform. The wall runs to the right, and what it calls the right of the wall
/// lies towards smaller distances. The boxes and the notes are turned back.
fn along(b: &Batch, site: &Site, model: impl FnOnce(&Batch)) {
    let (p, o, sign) = (b.frame(site.d), b.coord(site.d, site.x, 0.), b.layout_sign(site.d));
    let (dx, dz) = (-p.dz, p.dx);
    FACE.set(Frame { x: o.x, y: o.y, z: o.z, dx, dz, yaw: js::atan2(-dx, -dz), ..Frame::default() });
    let turn = |d: f64, x: f64| (site.d - x, site.x + d * sign);
    let before = b.boxes.borrow().as_ref().map_or(0, Vec::len);
    #[cfg(test)]
    let noted = PLACED.with_borrow(Vec::len);
    b.on_axis(face, || model(b));
    for part in b.boxes.borrow_mut().iter_mut().flat_map(|list| &mut list[before..]) {
        (part.d, part.x) = turn(part.d, part.x);
        (part.w, part.l) = (part.l, part.w);
    }
    #[cfg(test)]
    PLACED.with_borrow_mut(|list| {
        for (_, d, x) in &mut list[noted..] {
            (*d, *x) = turn(*d, *x);
        }
    });
}

/// Stations for the test of `under.rs`, with the names of what every island has.
#[cfg(test)]
pub(super) const ROWS: &[(&str, &str, &[&str])] = &[
    ("K6", "610", &["under phone"]),
    ("K7", "714", &["under phone", "under basket", "under row"]),
    ("K5", "532", &["under tower", "under tower", "under row"]),
    ("K5M", "532", &["under tower", "under tower", "under row"]),
    ("K7", "715", &["under tower", "under phone", "under basket", "under row"]),
    ("K5", "534", &["under tower", "under cabinet", "under bottle", "under pair"]),
    ("K7", "753", &["under case", "under basket"]),
    ("K7", "729", &["under phone", "under basket", "under pair"]),
    ("K7", "742", &["under tower", "under phone", "under drinks"]),
    ("K6", "630", &["under tower", "under phone", "under row"]),
    ("K6", "647", &["under tower", "under bottle", "under pair"]),
    ("K5", "533", &["under bottle"]),
    ("K5", "528", &["under tower", "under phone", "under bottle"]),
    ("K5", "517", &["under tower", "under phone", "under bottle"]),
    ("K5", "538", &["under cabinet", "under bottle"]),
    ("K5", "531", &["under tower", "under pair"]),
    ("K5", "536", &["under tower", "under bottle"]),
    ("K6", "627", &["under tower"]),
    ("K6", "628", &["under tower", "under bottle"]),
    ("K6", "635", &["under phone"]),
    ("K5", "537", &["under tower", "under pair"]),
    ("K6", "623", &["under tower"]),
    ("K7", "711", &["under phone", "under bottle"]),
    ("K7", "713", &["under tower", "under bottle", "under basket"]),
    ("K8", "820", &["under phone", "under bottle", "under basket"]),
    ("K1", "124", &["under post"]),
    ("K1S", "124", &["under post"]),
    ("K1D", "124", &["under post"]),
    ("K1", "133", &["under post"]),
    ("K1S", "133", &["under post"]),
    ("K1D", "133", &["under post"]),
    ("K2", "201", &["under tower"]),
    ("K2", "219", &["under tower", "under phone", "under basket"]),
    ("K2", "228", &["under phone"]),
    ("K2", "229", &["under basket"]),
    ("K2", "230", &["under basket"]),
    ("K2", "239", &["under pillar", "under basket"]),
    ("K2", "241", &["under lamps", "under pillar"]),
    ("K2", "243", &["under tower"]),
    ("K3", "309", &["under tower", "under tower", "under pair"]),
    ("K3", "323", &["under phone", "under basket", "under pair"]),
    ("K3", "327", &["under tower", "under drinks"]),
    ("K3", "329", &["under pillar", "under tower", "under row", "under drinks"]),
    ("K3", "330", &["under phone", "under row"]),
    ("K3", "332", &["under tower", "under phone"]),
    ("K3", "340", &["under basket", "under drinks", "under pair"]),
    ("K4", "417", &["under basket", "under drinks", "under pair"]),
    ("K4", "419", &["under tower", "under post", "under pair"]),
    ("K4", "421", &["under basket", "under drinks"]),
    ("K4", "424", &["under tower", "under drinks", "under pair"]),
    ("K4", "433", &["under tower", "under tower", "under basket", "under row", "under drinks"]),
    ("K3", "313", &["under pair"]),
    ("K3", "320", &["under drinks"]),
    ("K3", "321", &["under drinks"]),
    ("K3", "324", &["under row"]),
    ("K3", "326", &["under drinks", "under drinks"]),
    ("K3", "334", &["under drinks"]),
    ("K3", "345", &["under drinks"]),
    ("K4", "422", &["under row"]),
    ("K4", "425", &["under pair"]),
    ("Ka", "I116", &["under drinks"]),
    ("K9", "914", &["under tower"]),
    ("K9", "920", &["under cart"]),
    ("K9", "934", &["under tower", "under cart"]),
];
/// Whether a thing of an island looks across the platform.
#[cfg(test)]
pub(super) fn sideways(line: &str, stop: &str, name: &str) -> bool {
    things(line, stop).iter().any(|(thing, by)| thing.name() == name && matches!(by, By::Wall(_) | By::Beside(_)))
}

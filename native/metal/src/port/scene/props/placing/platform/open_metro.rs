//! What stands on the platforms of Lines 2, 3, 4 and 7 above the ground besides
//! the things of the station files: machines, baskets, emergency pillars,
//! extinguishers and one bench. Which things a station has and what they stand
//! beside was seen in the photographs named below. The metres along the
//! platform and the sizes are estimates. All of these platforms have a roof.
use super::more::STORE;
use super::under::{Thing, draw, plate};
use super::under_low::{BLUE_BASKET, GREEN_BASKET, STEEL_POST};
use super::*;
use crate::scene::geometry::{BoxCall, HALF, WHITE};
use crate::scene::open_station::Apron;
use crate::scene::stations::line2_elevated::vendor_at;
use crate::scene::stations::line2_finish::elevated;
use crate::scene::turnout::platform_end;

/// What stands against a wall.
#[derive(Clone, Copy)]
pub(super) enum Item {
    One(Thing),
    /// Machines side by side, in the order they have on the ground.
    Row(&'static [u32]),
    /// Pale seat between grey loops, on the side with the windows.
    Bench,
}
impl Item {
    /// Half of the wall it takes up.
    fn half(self) -> f64 {
        match self {
            Item::One(thing) => thing.half(),
            Item::Row(paint) => paint.len() as f64 * 0.62,
            Item::Bench => 1.1,
        }
    }
    /// How far it reaches from the wall.
    fn deep(self) -> f64 {
        match self {
            Item::One(Thing::Bottle) => 0.3,
            Item::One(Thing::Pillar) => 0.4,
            Item::One(_) => 0.65,
            Item::Row(_) => 0.84,
            Item::Bench => 0.62,
        }
    }
    /// How high it is. Low things may stand under a board.
    fn tall(self) -> f64 {
        match self {
            Item::One(Thing::Pillar) => 2.4,
            Item::One(Thing::Drinks(_)) | Item::Row(_) => 1.95,
            _ => 0.86,
        }
    }
}
/// Beside the thing before it in the list.
const NEXT: f64 = f64::NAN;
/// Beside the machine of the station file.
const MACHINE: f64 = f64::INFINITY;
/// What stays free before a thing.
const FRONT: f64 = 1.;
const WHITE_DRINKS: u32 = 0xe9ebec;

/// Metres from the middle of the station towards the end of the line. The nearest
/// free place is taken.
pub(super) fn things(line: &str, stop: &str) -> &'static [(Item, f64)] {
    use Item::{Bench, One, Row};
    match (line, stop) {
        // Before a window, past the white tiles (34964).
        ("K2", "209") => &[(Bench, 44.)],
        // A green machine, a dark cupboard and a yellow coffee machine (39706).
        ("K2", "212") => &[(Row(&[0x1c6a40, STORE | 0x2b2e33, 0xd99a2b]), 72.)],
        // A blue cupboard right beside the machine, before a post (37875).
        ("K2", "210") => &[(Row(&[STORE | 0x1f3f93]), MACHINE)],
        // The cupboard and an orange coffee machine, then a post, then the machine
        // of the station file (37901).
        ("K2", "214") => &[(Row(&[STORE | 0x1f3f93, 0xd9822b]), MACHINE)],
        // By a post (37220).
        ("K2", "215") => &[(One(GREEN_BASKET), 44.)],
        // The row and the basket at its end (37745), the pillar (46787).
        ("K2", "231") => &[(Row(&[WHITE_DRINKS, STORE | 0x1f3f93, 0xdfa01f]), 44.), (One(GREEN_BASKET), NEXT), (One(Thing::Pillar), 62.)],
        // A white machine, a blue cupboard and a red coffee machine, then the
        // baskets (37736).
        ("K2", "232") => &[(Row(&[WHITE_DRINKS, STORE | 0x1f3f93, 0xb3282a]), 44.), (One(GREEN_BASKET), NEXT)],
        // Beside a name board (41546, 25484).
        ("K2", "233") => &[(One(Thing::Pillar), 44.)],
        // Under a name board, the basket a little farther on (5347).
        ("K2", "237") => &[(One(Thing::Bottle), 77.), (One(GREEN_BASKET), 80.)],
        // Before the seats and the green locker (505).
        ("K3", "335") => &[(One(Thing::Pillar), -36.5)],
        // White machine, blue cupboard and a blue basket behind it (36040). The
        // extinguisher stands by the brick wall (27849).
        ("K4", "409") => &[(Row(&[WHITE_DRINKS, STORE | 0x1c2f86]), -44.), (One(BLUE_BASKET), NEXT), (One(Thing::Bottle), 60.)],
        // The row (36031), and the pillar with its plate (30969).
        ("K4", "410") => &[(Row(&[WHITE_DRINKS, STORE | 0x2b86b8, 0xdf9a1c]), 44.), (One(Thing::Pillar), -60.)],
        // The pillar (18619, 24971) and an extinguisher near it (24971).
        ("K4", "411") => &[(One(Thing::Pillar), 44.), (One(Thing::Bottle), NEXT)],
        // Past the map: a plate, a red pillar and a blue basket (4201).
        ("K4", "412") => &[(One(Thing::Pillar), 44.), (One(BLUE_BASKET), NEXT)],
        // White machine with something blue behind it, taken for a cupboard (28624).
        ("K4", "431") => &[(Row(&[WHITE_DRINKS, STORE | 0x2a4fa0]), 44.)],
        // Red pillar at the railing (5653, 6833).
        ("K7", "709") => &[(One(Thing::Pillar), 20.)],
        // The pillar (41190), and a machine beside a name board (7536).
        ("K7", "710") => &[(One(Thing::Pillar), 44.), (One(Thing::Drinks(WHITE_DRINKS)), -44.)],
        // White machine, blue cupboard, coffee machine before blue tiles (36484).
        ("K7", "728") => &[(Row(&[WHITE_DRINKS, STORE | 0x1c3272, 0xd9952b]), 15.)],
        _ => &[],
    }
}
/// Columns in the middle of an island. Seongsu: red plates on both sides of a
/// column (30362) and a green basket (35282). The short trains of the branch stop at
/// one end of these islands, 99 m from the middle, where neither has been seen.
pub(super) fn fit(line: &str, stop: &str) -> Option<Fit> {
    matches!((line, stop), ("K2", "211")).then(|| Fit { phones: &[33.], double: true, baskets: &[-33.], ..Fit::default() })
}
/// From the outer edge of the platform to the face of its wall, as the station
/// files draw it. A sill or a rail that stands out counts.
fn inset(stop: &str) -> f64 {
    match stop {
        "209" => 0.18,
        "212" => 0.115,
        "237" => 0.15,
        "709" => 0.12,
        "710" => 0.23,
        "409" | "410" | "411" | "412" | "431" => 0.13,
        _ => 0.17,
    }
}
/// How near to the middle and how far from it things may stand: clear of the stairs
/// with 11.07 m before their foot, and where the wall has no doorway.
fn reach(stop: &str, half: f64) -> [f64; 2] {
    match stop {
        // Two flights, 40 m from the middle.
        "212" => [62., half - 8.],
        // The last stretch of the wall between the stairs and the shutters.
        "237" => [72., 84.],
        // From the hall to the end.
        "709" => [6., half - 8.],
        // Between the two flights.
        "728" => [5., 36.],
        _ => [26., half - 8.],
    }
}
/// The face of each outer wall and the way to the platform from it.
fn walls(c: &Course, st: &Platform, aprons: &[Apron]) -> Vec<[f64; 2]> {
    if st.stop.code == "728" {
        // The platforms of jayang.rs differ in width.
        let middle = gap_at(c, st.d) / 2.;
        return [(1., 10.47), (-1., 13.87)].map(|(k, limit)| [middle + c.dir * k * (limit - 0.156), -c.dir * k]).to_vec();
    }
    let wall = |p: &Apron| {
        let s = js::or(p.fence, if p.left > 0. { 1. } else { -1. });
        [(if s < 0. { p.left } else { p.right }) - s * inset(&st.stop.code), -s]
    };
    aprons.iter().map(wall).collect()
}
/// Whether something stands between two distances and two lateral places.
fn barred(boxes: &[BoxCall], [d0, d1]: [f64; 2], [x0, x1]: [f64; 2], [y0, y1]: [f64; 2]) -> bool {
    let over = |at: f64, size: f64, p: f64, q: f64| at + js::abs(size) / 2. > js::min(p, q) && at - js::abs(size) / 2. < js::max(p, q);
    boxes.iter().any(|b| {
        // The bottle beside a steel hydrant is round and not in the list.
        let long = if js::abs(b.l - 1.16) < 0.001 { b.l + 1.2 } else { b.l };
        over(b.y, b.h, y0, y1) && over(b.x, b.w, x0, x1) && over(b.d, long, d0, d1)
    })
}
#[cfg(test)]
thread_local! {
    /// Leaves out what `furnish` adds, and nothing else of the station.
    static UNFURNISHED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Called when the station is drawn. Its own boxes say where there is room.
pub(crate) fn furnish(b: &Batch, st: &Platform, aprons: &[Apron], f: f64) {
    #[cfg(test)]
    if UNFURNISHED.get() {
        return;
    }
    if bare() || WEB_LOOK {
        return;
    }
    let c = &b.course;
    let (line, stop) = (&*c.line.code, &*st.stop.code);
    if (line, stop) == ("K2S", "211-2") {
        return at_a_post(b, st, aprons, f);
    }
    let list = things(line, stop);
    if list.is_empty() {
        return;
    }
    let walls = walls(c, st, aprons);
    let [least, most] = reach(stop, st.half);
    // The round posts of Sindaebang are not in the list of boxes.
    let shed = elevated(c, st);
    let round = shed.filter(|look| look.round).map(|_| st.half / js::round(st.half / 6.));
    let free = |u: f64, item: Item| {
        let (half, deep) = (item.half(), item.deep());
        let d = st.d + u * c.dir;
        let boxes = b.boxes.borrow();
        let boxes = boxes.as_deref().unwrap_or_default();
        let clear = |&[x, s]: &[f64; 2]| {
            let span = [d - half, d + half];
            !barred(boxes, span, [x + s * 0.04, x + s * deep], [f + 0.12, f + item.tall()])
                && !barred(boxes, span, [x + s * deep, x + s * (deep + FRONT)], [f + 0.15, f + 1.9])
        };
        round.is_none_or(|pitch| js::abs(u - js::round(u / pitch) * pitch) > half + 0.36) && walls.iter().all(clear)
    };
    let mut full: Vec<[f64; 2]> = vec![];
    for &(item, near) in list {
        let half = item.half();
        let open = |u: &f64| {
            js::abs(*u) - half >= least
                && js::abs(*u) + half <= most
                && full.iter().all(|[from, to]| u + half <= *from || u - half >= *to)
                && free(*u, item)
        };
        let near = if near.is_nan() {
            full.last().map_or(0., |[from, to]| (from + to) / 2.)
        } else if near == MACHINE {
            let Some(at) = vendor_at(b, st) else { continue };
            // Before it, where the next bay has no seat.
            at - 0.55 - half
        } else {
            near
        };
        let places = || (0..500).flat_map(move |k| [1., -1.].map(|o| near + o * 0.05 * f64::from(k)));
        // Best free on both sides of the middle, so that a station counted from the
        // end of the train gives the same place in either direction. The sheds of
        // Line 2 are counted from one end.
        let Some(u) = places().find(|u| open(u) && (shed.is_some() || free(-u, item))).or_else(|| places().find(&open)) else { continue };
        full.push([u - half, u + half]);
        let d = st.d + u * c.dir;
        for &[x, s] in &walls {
            match item {
                Item::One(thing) => draw(b, thing, d, x, s, f, false),
                Item::Row(paint) => {
                    placed("open machines", d, x + s * 0.42);
                    // One machine alone stands beside the middle.
                    let d = if paint.len() == 1 { d + c.dir * 0.62 } else { d };
                    vendors_along(b, d, x + s * 0.42, f, s, paint, false, c.dir);
                }
                Item::Bench if s * c.dir > 0. => {
                    placed("open bench", d, x + s * 0.34);
                    loop_seat(b, d, x + s * 0.34, f);
                }
                Item::Bench => {}
            }
        }
    }
}
/// Hanyang University (34964). One dark loop at each end is leg and arm at once.
fn loop_seat(b: &Batch, d: f64, x: f64, f: f64) {
    const LONG: f64 = 2.;
    const IRON: u32 = 0x4b4f54;
    b.box_(Mat::BASE, d, x, f + 0.44, 0.46, 0.06, LONG - 0.1, 0xd6d6d1);
    b.box_(Mat::STEEL, d, x, f + 0.395, 0.34, 0.03, LONG - 0.1, IRON);
    for k in [-1., 1.] {
        let at = d + k * LONG / 2.;
        for y in [0.02, 0.66] {
            b.box_(Mat::STEEL, at, x, f + y, 0.5, 0.04, 0.08, IRON);
        }
        for q in [-0.23, 0.23] {
            b.box_(Mat::STEEL, at, x + q, f + 0.34, 0.04, 0.6, 0.08, IRON);
        }
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.1, LONG + 0.7, 0., WHITE, -HALF);
}
/// Sindap: at the foot of a bright tube a steel post with a red plate over it and a
/// green basket (4158, 18864). The tubes stand as in open_station.rs.
fn at_a_post(b: &Batch, st: &Platform, aprons: &[Apron], f: f64) {
    let c = &b.course;
    let [a, z] = [-1., 1.].map(|side| platform_end(c, st, side));
    let bays = js::ceil((z - a) / 7.3);
    let pitch = (z - a) / bays;
    let want = st.d + c.dir * 30.;
    let off = |d: &f64| js::abs(d - want);
    let Some(d) = js::range(0., bays).map(|i| a + (i + 0.5) * pitch).min_by(|p, q| off(p).total_cmp(&off(q))) else { return };
    for p in aprons {
        let s = if p.left > 0. { 1. } else { -1. };
        let x = (p.left + p.right) / 2. - s * 0.54;
        if barred(b.boxes.borrow().as_deref().unwrap_or_default(), [d - 0.9, d + 0.9], [x - 0.3, x + 0.3], [f + 0.2, f + 1.9]) {
            continue;
        }
        draw(b, STEEL_POST, d - c.dir * 0.32, x - s * 0.11, s, f, false);
        draw(b, GREEN_BASKET, d + c.dir * 0.46, x - s * 0.36, s, f, false);
        placed("under plate", d, x + s * 0.3);
        plate(b, d, x + s * 0.092, s, f, 0xb5202a);
    }
}

#[cfg(test)]
mod tests {
    use super::super::clear::{Drawn, drawn};
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::props::BARE;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;

    /// The real stations have them, at one place on the ground for trains of both
    /// directions, clear of the edge, and in nothing that is there without them.
    #[test]
    fn the_metro_platforms_above_ground_have_their_things() {
        const ROWS: &[(&str, &str, &[(&str, usize)])] = &[
            ("K2", "209", &[("open bench", 1)]),
            ("K2", "210", &[("open machines", 2)]),
            ("K2", "212", &[("open machines", 2)]),
            ("K2", "214", &[("open machines", 2)]),
            ("K2", "215", &[("under basket", 2)]),
            ("K2", "231", &[("open machines", 2), ("under basket", 2), ("under pillar", 2)]),
            ("K2", "232", &[("open machines", 2), ("under basket", 2)]),
            ("K2", "233", &[("under pillar", 2)]),
            ("K2", "237", &[("under bottle", 2), ("under basket", 2)]),
            ("K2S", "211-2", &[("under post", 2), ("under basket", 2), ("under plate", 2)]),
            ("K3", "335", &[("under pillar", 2)]),
            ("K4", "409", &[("open machines", 2), ("under basket", 2), ("under bottle", 2)]),
            ("K4", "410", &[("open machines", 2), ("under pillar", 2)]),
            ("K4", "411", &[("under pillar", 2), ("under bottle", 2)]),
            ("K4", "412", &[("under pillar", 2), ("under basket", 2)]),
            ("K4", "431", &[("open machines", 2)]),
            ("K7", "709", &[("under pillar", 1)]),
            ("K7", "710", &[("under pillar", 2), ("under drinks", 2)]),
            ("K7", "728", &[("open machines", 2)]),
            ("K2", "211", &[("phone", 1), ("basket", 1)]),
        ];
        const EDGE: f64 = 0.9;
        const SAME: f64 = 5.;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        for &(line, code, names) in ROWS {
            let mut seen: Vec<Vec<(&str, [f64; 2])>> = vec![];
            for dir in [1_f64, -1_f64] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|s| s.stop.code == code && !s.absent).unwrap();
                // Without any props a side platform counts its bays from the other end, and
                // has its posts elsewhere. Only the things of `fit` have no other way.
                let fitted = fit(line, code).is_some();
                let model = |without: bool| {
                    BARE.set(without && fitted);
                    UNFURNISHED.set(without && !fitted);
                    PLACED.with_borrow_mut(Vec::clear);
                    drop(drawn());
                    drop(Station::new(&c, &kit, st, &net));
                    BARE.set(false);
                    UNFURNISHED.set(false);
                    drawn().unwrap()
                };
                let before = model(true).boxes;
                // From here on `c` and `st` are those of the model.
                let Drawn { c, st, boxes, things, .. } = model(false);
                let gap = gap_at(&c, st.d);
                let floor = c.line.train.floor - 0.026;
                let mut list = vec![];
                for &(name, count) in names {
                    let found: Vec<_> = things.iter().filter(|t| t.0 == name).collect();
                    if found.len() < count {
                        wrong.push(format!("{line} {dir:+} {code}: {} of {count} {name}", found.len()));
                    }
                    for &&(_, d, x) in &found {
                        let p = c.place(d, x * c.layout_sign(d), 0.);
                        list.push((name, [p.x, p.z]));
                        let long = if name == "open machines" { 1.9 } else { 1.1 };
                        let own = boxes.iter().filter(|b| js::abs(b.d - d) < long && js::abs(b.x - x) < 0.6 && !before.contains(b));
                        for b in own {
                            let edge = js::min(js::abs(b.x), js::abs(b.x - gap)) - js::abs(st.edge) - js::abs(b.w) / 2.;
                            if edge < EDGE {
                                wrong.push(format!("{line} {dir:+} {code} {name}: {edge:.2} m from the edge"));
                            }
                            let over = |p: f64, q: f64, one: f64, two: f64| js::abs(p - q) < (js::abs(one) + js::abs(two)) / 2. - 0.01;
                            let inside = |o: &&BoxCall| {
                                let upright = o.ry == 0. && o.rx == 0. && o.rz == 0. && o.y + js::abs(o.h) / 2. > floor + 0.1;
                                upright && over(o.d, b.d, o.l, b.l) && over(o.x, b.x, o.w, b.w) && over(o.y, b.y, o.h, b.h)
                            };
                            if let Some(o) = before.iter().find(inside) {
                                let at = d - st.d;
                                wrong.push(format!("{line} {dir:+} {code} {name} at {at:.1} is in {:.2}×{:.2}×{:.2}", o.w, o.h, o.l));
                            }
                        }
                    }
                }
                seen.push(list);
            }
            for (here, there, from) in [(&seen[0], &seen[1], 1_i32), (&seen[1], &seen[0], -1_i32)] {
                for (name, p) in here {
                    if !there.iter().any(|(own, q)| own == name && (p[0] - q[0]).hypot(p[1] - q[1]) < SAME) {
                        wrong.push(format!("{line} {code} {name} is seen from {from:+} only"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}

//! Where the seats of the open platforms go. The files of the stations say which bays have
//! one. Each then stands nearer to one end of its bay than to the other (`uneven::seat`), as
//! far as there is room beside the posts, the stairs and all that was drawn before.
//!
//! Photographs of the Gyeongui-Jungang, Gyeongchun and Suin-Bundang lines show the slab
//! seats close before or behind a post (2097, 34984, 34971, 35451, 35445, 42929), two in a
//! row (53756, 35153) and along the outer wall (35340, 34979). Metres are estimates.
use super::uneven;
use super::*;
use crate::js;
use crate::scene::geometry::BoxCall;

/// From a post with a telephone, a hydrant or a basket to the middle of a seat: the basket
/// reaches 0.8 m, somebody stands before it on 1.5 m, and half of the seat is 0.93 m.
pub(crate) const LADEN: f64 = 3.3;
/// Room to pass between a seat and a post, a machine or a wall across the platform.
const PASS: f64 = 0.6;
/// Half the width of a seat and a hand's breadth.
const ASIDE: f64 = 0.38;

/// Something that a seat keeps clear of: where it begins and ends along the line, and metres
/// from there to the middle of the seat.
pub(crate) type Bar = [f64; 3];
/// How far a seat may go from `d` against `way` and along it on a platform from `a` to `z`.
/// In whole millimetres, so that both directions find the same.
pub(crate) fn room(d: f64, way: f64, bars: &[Bar], [a, z]: [f64; 2]) -> [f64; 2] {
    [-way, way].map(|s| {
        let end = if s > 0. { z - d } else { d - a };
        let ahead = bars.iter().filter(|p| if s > 0. { p[1] > d } else { p[0] < d });
        let free = ahead.map(|p| (if s > 0. { p[0] - d } else { d - p[1] }) - p[2]).fold(js::min(uneven::SEAT_ROOM, end - 3.), js::min);
        js::round(js::max(0., free) * 1000.) / 1000.
    })
}
/// The bar of a row of machines whose middle is at `d`, with its booth.
pub(crate) fn row_bar(line: &str, stop: &str, d: f64, half: f64) -> Bar {
    [d, d, row_reach(line, stop) + half + 0.3]
}

/// `false` leaves one seat in each place.
const PAIRS: bool = true;
/// `false` leaves the seats of the side platforms away from the wall.
const BY_WALLS: bool = true;
/// Two seats one after the other, and metres between their middles: end to end at Guri
/// (53756), Yangpyeong (34977), Wolgot (35153) and Namdong Induspark (35145), with a gap at
/// Incheon Nonhyeon (35149), Maseok (35336), Gajwa (35426), Neunggok (31377) and
/// Imjingang (34834).
pub(crate) fn follow(line: &str, stop: &str) -> Option<f64> {
    if WEB_LOOK || !PAIRS {
        return None;
    }
    match (line.get(..2)?, stop) {
        ("Kc" | "Kf", "K121") | ("Kc", "K135") | ("Kd", "K260" | "K264") => Some(1.86),
        ("Kd", "K262") => Some(2.),
        ("Kf", "P130") => Some(2.3),
        ("Kc", "K315" | "K321" | "K337") => Some(2.6),
        _ => None,
    }
}
/// Side platforms whose seats were seen along the wall or the railing: Hannam (35340),
/// Eungbong (932, 35339), Jungnang (35338), Yangjeong (34961), Obin (34979), Gulbongsan
/// (34925), Seoul Station (53823) and Woninjae (379).
pub(crate) fn by_wall(line: &str, stop: &str) -> bool {
    BY_WALLS
        && !WEB_LOOK
        && matches!(
            (line.get(..2), stop),
            (Some("Kc"), "K113" | "K115" | "K125" | "K134" | "P313") | (Some("Kc" | "Kf"), "K119") | (Some("Kf"), "P135") | (Some("Kd"), "K265")
        )
}

/// A seat that waits until the platforms are drawn.
pub(crate) struct Seat {
    /// The number of its bay, the way the bays are counted.
    pub bay: f64,
    pub d: f64,
    pub x: f64,
    /// The place along the outer wall, where it goes if nothing stands there.
    pub wall: Option<f64>,
    /// The side it faces.
    pub faces: f64,
    pub way: f64,
    /// The edges of its platform.
    pub span: [f64; 2],
    /// Half its length.
    pub half: f64,
}
/// The platforms the seats are on.
pub(crate) struct Ground<'a> {
    pub floor: f64,
    pub ends: [f64; 2],
    pub access: f64,
    pub stairs: &'a [f64],
    /// The middles of the rows of machines.
    pub rows: &'a [f64],
}
/// Gives the places of the seats to `sit`: metres along and across the line, and the side.
pub(crate) fn settle(b: &Batch, stop: &str, ground: &Ground<'_>, seats: &[Seat], mut sit: impl FnMut(f64, f64, f64)) {
    let line = &*b.course.line.code;
    let bars = |seat: &Seat, x: f64| -> Option<Vec<Bar>> {
        let [left, right] = seat.span;
        let on = |list: &[[f64; 4]]| list.iter().copied().filter(|p| p[1] > left && p[1] < right).collect::<Vec<_>>();
        // The posts that were given things, and those of the roof that are going to be.
        let groups = [on(&b.shafts.borrow()), on(&b.uprights.borrow())];
        // Where no post is known one may stand anywhere.
        if groups.iter().all(Vec::is_empty) {
            return None;
        }
        let mut bars: Vec<Bar> = vec![];
        for posts in &groups {
            let full = laden(b, stop, ground.access, posts);
            for &[d, _, r, _] in posts.iter().filter(|p| js::abs(p[1] - x) < p[2] + 0.75) {
                bars.push(if full.contains(&d) { [d, d, LADEN + seat.half - 0.93] } else { [d - r, d + r, seat.half + PASS] });
            }
        }
        bars.extend(ground.stairs.iter().map(|at| [at - 11., at + 11., seat.half]));
        bars.extend(ground.rows.iter().map(|&at| row_bar(line, stop, at, seat.half)));
        let boxes = b.boxes.borrow();
        let high = |p: &&BoxCall| p.y + js::abs(p.h) / 2. > ground.floor + 0.06 && p.y - js::abs(p.h) / 2. < ground.floor + 1.2;
        let beside = |p: &&BoxCall| js::abs(p.x - x) < js::abs(p.w) / 2. + ASIDE;
        let boxes = boxes.as_deref().unwrap_or_default().iter().filter(high).filter(beside);
        bars.extend(boxes.map(|p| [p.d - js::abs(p.l) / 2., p.d + js::abs(p.l) / 2., seat.half + PASS]));
        Some(bars)
    };
    // The place across the platform, and the room there.
    let found: Vec<(f64, [f64; 2])> = seats
        .iter()
        .map(|seat| {
            let clear = |bars: &Vec<Bar>| bars.iter().all(|p| p[0] > seat.d + seat.half || p[1] < seat.d - seat.half);
            let wall = seat.wall.and_then(|x| Some((x, bars(seat, x).filter(clear)?)));
            let (x, bars) = wall.map_or_else(|| (seat.x, bars(seat, seat.x)), |(x, bars)| (x, Some(bars)));
            (x, bars.map_or([0.; 2], |bars| room(seat.d, seat.way, &bars, ground.ends)))
        })
        .collect();
    let gap = follow(line, stop);
    // The two seats of a bay, if the one of the next bay with a seat comes back to it.
    let two = |i: usize| {
        let seat = &seats[i];
        let gap = gap.filter(|_| seat.bay % 12. == 1.)?;
        let next = seats.iter().position(|p| p.span == seat.span && p.bay == seat.bay + 3.)?;
        Some((next, uneven::two_seats(seat.d, gap, seat.way, found[i].1)?))
    };
    let pairs: Vec<_> = (0..seats.len()).map(two).collect();
    for (i, seat) in seats.iter().enumerate() {
        let (x, room) = found[i];
        if let Some((_, places)) = pairs[i] {
            for d in places {
                sit(d, x, seat.faces);
            }
        } else if !pairs.iter().flatten().any(|p| p.0 == i) {
            sit(uneven::seat(b, stop, seat.bay, [seat.d, x], seat.way, room).0, x, seat.faces);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::shared_ground::courses;
    use super::super::clear::{Drawn, drawn};
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, seoul_network};

    #[test]
    fn a_seat_has_room_beside_everything() {
        let ends = [0.0_f64, 100.0_f64];
        // A post on either side, one of them with a basket.
        let posts = [[46.0_f64, 46.0_f64, LADEN], [53.0_f64, 53.4_f64, 1.53_f64]];
        assert_eq!(room(50.0_f64, 1.0_f64, &posts, ends), [0.7_f64, 1.47_f64]);
        assert_eq!(room(50.0_f64, -1.0_f64, &posts, ends), [1.47_f64, 0.7_f64]);
        // It stays where something is all about it, and at the end of the platform.
        assert_eq!(room(50.0_f64, 1.0_f64, &[[40.0_f64, 60.0_f64, 0.0_f64]], ends), [0.0_f64; 2]);
        assert_eq!(room(98.0_f64, 1.0_f64, &[], ends), [uneven::SEAT_ROOM, 0.0_f64]);
    }

    /// The seats as they are drawn: none in another or in a box beside it, not all as far
    /// apart, and at the same places for the trains of both directions.
    #[test]
    fn the_seats_of_open_platforms_stand_free() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let mut wrong: Vec<String> = vec![];
        for (line, stop, two) in [
            ("Kc", "K129", false),
            ("Kc", "K121", true),
            ("Kc", "K134", false),
            ("Kd", "K260", true),
            ("K1", "152", true),
            ("K1S", "P150", false),
            ("K1S", "P155", false),
        ] {
            let sides = [1.0_f64, -1.0_f64].map(|dir| {
                let c = courses(&db, line, dir).pop().unwrap();
                let st = c.stations.iter().find(|s| s.stop.code == stop).unwrap();
                drop(drawn());
                drop(Station::new(&c, &kit, st, &net));
                let Drawn { c, st, boxes, .. } = drawn().expect("a station");
                let near = |p: f64, q: f64| js::abs(p - q) < 0.001_f64;
                let sizes = [[0.46, 0.07, 1.8], [0.155, 0.06, 1.86], [0.44, 0.09, 1.7]];
                let tops = boxes.iter().filter(|q| sizes.iter().any(|s| near(q.w, s[0]) && near(q.h, s[1]) && near(q.l, s[2])));
                let mut seats: Vec<[f64; 3]> = tops.map(|q| [q.d, q.x, q.y]).collect();
                // One place for the three boards of a seat.
                js::sort_by(&mut seats, |p, q| if near(p[0], q[0]) { p[1] - q[1] } else { p[0] - q[0] });
                seats.dedup_by(|p, q| near(p[0], q[0]) && js::abs(p[1] - q[1]) < 0.4_f64);
                for &[d, x, y] in &seats {
                    let own = |q: &BoxCall| js::abs(q.d - d) + q.l / 2.0_f64 < 0.94_f64 && js::abs(q.x - x) < 0.5_f64 && q.y < y + 0.2_f64;
                    let hit = |q: &BoxCall| {
                        js::abs(q.d - d) < js::abs(q.l) / 2.0_f64 + 0.8_f64
                            && js::abs(q.x - x) < js::abs(q.w) / 2.0_f64 + 0.15_f64
                            && js::abs(q.y - y) < js::abs(q.h) / 2.0_f64 + 0.03_f64
                    };
                    if let Some(q) = boxes.iter().find(|q| !own(q) && hit(q)) {
                        wrong.push(format!("{line} {dir:+} {stop}: seat at {:.1} in {:.2}×{:.2}×{:.2}", d - st.d, q.w, q.h, q.l));
                    }
                }
                let turn = |[d, x, _]: [f64; 3]| [(d - st.d) * c.dir, (x - gap_at(&c, st.d) / 2.0_f64) * c.layout_sign(d) * c.dir];
                seats.into_iter().map(turn).collect::<Vec<[f64; 2]>>()
            });
            let [down, up] = &sides;
            for (p, seen) in down.iter().map(|p| (p, up)).chain(up.iter().map(|p| (p, down))) {
                if !seen.iter().any(|q| js::hypot(&[p[0] - q[0], p[1] - q[1]]) < 0.4_f64) {
                    wrong.push(format!("{line} {stop}: the seat at {:.1}, {:.1} is seen from one side only", p[0], p[1]));
                }
            }
            // Metres to the next seat of the same platform.
            let next = |p: &[f64; 2]| {
                let beside = down.iter().filter(|q| js::abs(q[1] - p[1]) < 1.0_f64 && q[0] > p[0] + 0.1_f64);
                js::min_of(beside.map(|q| q[0] - p[0]))
            };
            let steps: Vec<f64> = down.iter().map(next).filter(|s| s.is_finite()).collect();
            let (low, high) = (js::min_of(steps.iter().copied()), js::max_of(steps.iter().copied()));
            if steps.len() < 3 || high - low < 0.5_f64 || low < 1.75_f64 || two && low > 2.7_f64 {
                wrong.push(format!("{line} {stop}: {steps:.1?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}

use super::*;
use crate::geom::Vector3;
use crate::material::Surfaces;
use crate::scene::open_bank::{RIB_TOP, ribbed_at};
use crate::scene::pieces::pieces as drawn;
use crate::scene::verge::{Barrier, barriers, stands_at};
use crate::scene::way::{FENCE, common, track_section};
use crate::scene::wayside::cross_section;
use crate::seoul::city;
use crate::seoul::network::{Database, departure};
use crate::seoul::trunk::Home;
use std::collections::BTreeMap;
use std::sync::Arc;

fn courses(data: &Arc<Database>, line: &str) -> [Arc<Course>; 2] {
    [1.0_f64, -1.0_f64].map(|dir| {
        let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
        let (plan, tracks) = departure(data, line, start, dir, None, None);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    })
}

/// One or two pieces by themselves go, unless land lies behind them. From three on they stay.
#[test]
fn a_short_wall_goes_unless_it_holds_land() {
    let row = |land: &[f64]| -> Vec<bool> {
        let at = |i: f64| if i >= 0.0_f64 { land.get(i as usize).copied() } else { None };
        (0..land.len()).map(|i| kept(i as f64, at)).collect()
    };
    assert_eq!(row(&[-0.7_f64]), [false]);
    assert_eq!(row(&[-0.7_f64, 0.7_f64]), [false; 2]);
    assert_eq!(row(&[-0.7_f64, 0.9_f64]), [true; 2]);
    assert_eq!(row(&[-0.7_f64; 3]), [true; 3]);
    assert!(!kept(0.0_f64, |_| None), "a wall without land to hold");
}
/// On the lines themselves. What is left out there is printed.
#[test]
fn no_wall_stands_alone() {
    if WEB_LOOK {
        return;
    }
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let mut walls = 0_usize;
    for line in ["Kf", "KfG", "Kd", "K1D"] {
        for c in courses(&data, line) {
            let mut left_out = 0_usize;
            for side in [-1.0_f64, 1.0_f64] {
                // The length of the row in pieces, and the highest land behind it.
                let (mut row, mut high) = (0_usize, f64::NEG_INFINITY);
                for i in js::range(0.0_f64, number(c.length)) {
                    let d: f64 = middle(i);
                    if stands(&c, d, 0, side) {
                        row += 1;
                        high = js::max(high, rise(&c, d));
                        continue;
                    }
                    left_out += usize::from(held(&c, i, 0, side));
                    // The first piece may be the end of a row before the line.
                    let whole: bool = i > ROW as f64;
                    assert!(row == 0 || row >= ROW || high > LAND || !whole, "{line} {:+} {side} {d:.0}: {row}", c.dir);
                    walls += usize::from(row > 0);
                    (row, high) = (0, f64::NEG_INFINITY);
                }
            }
            println!("{line} {:+}: {left_out} pieces left out", c.dir);
        }
    }
    assert!(walls > 0);
}

/// Line, a stop at either end of the stretch, a style, and whether the wall holds the land.
const TABLES: [(&str, [&str; 2], &str, bool); 8] = [
    ("K2", ["잠실나루", "잠실"], "darkPanel", true),
    ("K2", ["대림", "신도림"], "tallPane", true),
    ("K2S", ["신답", "용두"], "mesh", true),
    ("K1S", ["봉명", "쌍용"], "slate", false),
    ("K1S", ["봉명", "쌍용"], "frostLow", false),
    ("K1S", ["진위", "송탄"], "tan", false),
    ("K1S", ["송탄", "서정리"], "greenBand", false),
    ("KfG", ["광운대", "상봉"], "creamGreen", false),
];
/// Where a wall of the tables stands, no plain one does. It ends above the land that it holds, or
/// the land comes down beside it, and it keeps clear of the trains.
#[test]
fn a_wall_of_the_tables_is_the_only_one() {
    if WEB_LOOK || !ONE_WALL {
        return;
    }
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let mut wrong: Vec<String> = vec![];
    for (line, ends, style, holds) in TABLES {
        for c in courses(&data, line) {
            let [p, q] = ends.map(|name| c.stations.iter().find(|s| s.stop.name == name).unwrap().d);
            let (from, to): (f64, f64) = (js::min(p, q), js::max(p, q));
            let runs: Vec<Barrier> = barriers(&c, from, to).into_iter().filter(|r| r.style == style).collect();
            let name = format!("{line} {:+} {style}", c.dir);
            if runs.is_empty() {
                wrong.push(format!("{name}: no such wall"));
            }
            let mut high = f64::NEG_INFINITY;
            for r in &runs {
                for side in [-1.0_f64, 1.0_f64].into_iter().filter(|s| r.side == 0.0_f64 || r.side == *s) {
                    for (u, v) in pieces(&c, r.a, r.z, 0, side) {
                        wrong.push(format!("{name}: a plain wall from {u:.1} to {v:.1}"));
                    }
                    for d in js::through(r.a + 0.5_f64, r.z - 0.5_f64, 4.0_f64).filter(|d| !c.tunnel(*d)) {
                        let (x, [low, top]) = stands_at(&c, r, side, d);
                        let off: f64 = side * (x - outer_axis(&c, d, side));
                        high = js::max(high, rise(&c, d));
                        if off < 2.99_f64 {
                            wrong.push(format!("{name} {d:.0}: {off:.2} m from the track"));
                        }
                        if low > -1.5_f64 || top < rise(&c, d) + 1.0_f64 {
                            wrong.push(format!("{name} {d:.0}: from {low:.2} to {top:.2}, the land at {:.2}", rise(&c, d)));
                        }
                    }
                }
            }
            println!("{name}: {} parts, the land up to {high:.2}", runs.len());
            if (high > LAND) != holds {
                wrong.push(format!("{name}: the land lies {high:.2} m high"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} {:#?}", wrong.len(), &wrong[..wrong.len().min(40)]);
}
/// A plain wall ends where one of the tables begins, also in the middle of a piece.
#[test]
fn plain_walls_go_on_up_to_those_of_the_tables() {
    if WEB_LOOK || !ONE_WALL {
        return;
    }
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let mut met = 0_usize;
    for c in courses(&data, "K2") {
        for r in barriers(&c, 0.0_f64, c.length).into_iter().filter(|r| r.style == "darkPanel") {
            for side in [-1.0_f64, 1.0_f64] {
                for (u, v) in pieces(&c, r.first - 12.0_f64, r.last + 12.0_f64, 0, side) {
                    assert!(v < r.first + 1e-6_f64 || u > r.last - 1e-6_f64, "{:+} {side}: {u:.2} to {v:.2}", c.dir);
                    met += usize::from(js::abs(v - r.first) < 1e-6_f64 || js::abs(u - r.last) < 1e-6_f64);
                }
            }
        }
    }
    assert!(met > 0, "no plain wall before Jamsil");
}

/// Low land on a bridge asks for no wall. Where it climbs past `LAND` the whole slope keeps it.
#[test]
fn only_low_land_on_a_bridge_goes_without() {
    let row = |land: &[f64]| -> Vec<bool> {
        let at = |i: f64| if i >= 0.0_f64 { land.get(i as usize).copied() } else { None };
        (0..land.len()).map(|i| low(i as f64, at)).collect()
    };
    assert_eq!(row(&[-0.7_f64, 0.2_f64, 0.7_f64]), [true; 3]);
    assert_eq!(row(&[-0.7_f64, 0.2_f64, 0.9_f64, 0.7_f64]), [false; 4]);
}
/// On the lines: no wall stands on a bridge over low land although one was asked for there, and
/// the walls go on over an underpass and on the land before and behind. The decks of Incheon Line 2
/// begin where the land lies 0.8 m below the rails, which is where the walls end, so that there is
/// none to leave out. All lines together must have some.
#[test]
fn no_low_wall_stands_on_a_bridge() {
    if WEB_LOOK {
        return;
    }
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let mut wrong: Vec<String> = vec![];
    let mut left_out = 0_usize;
    for line in ["Kb", "Kc", "Kd"] {
        for c in courses(&data, line) {
            let (mut gone, mut beside) = (0_usize, 0_usize);
            for side in [-1.0_f64, 1.0_f64] {
                for i in js::range(1.0_f64, number(c.length)) {
                    let d: f64 = middle(i);
                    if own_decks(&c, d) || !holds(&c, d, side, foot(&c, d, 0, false, side)) {
                        continue;
                    }
                    if on_bridge(&c, i) {
                        gone += 1;
                        if rise(&c, d) > LAND {
                            wrong.push(format!("{line} {:+} {side:+} {d:.0}: land over the rails", c.dir));
                        }
                        if stands(&c, d, 0, side) {
                            wrong.push(format!("{line} {:+} {side:+} {d:.0}: a wall on a bridge", c.dir));
                        }
                    } else if bridge(&c, i).is_none() {
                        beside += 1;
                        if !held(&c, i, 0, side) {
                            wrong.push(format!("{line} {:+} {side:+} {d:.0}: no wall on land", c.dir));
                        }
                    }
                }
            }
            println!("{line} {:+}: {gone} pieces on bridges left out, {beside} asked for on land", c.dir);
            left_out += gone;
            if beside == 0 {
                wrong.push(format!("{line} {:+} both 0: no wall is asked for on land", c.dir));
            }
        }
    }
    tally(&wrong);
    assert!(wrong.is_empty(), "{} {:#?}", wrong.len(), &wrong[..wrong.len().min(40)]);
    assert!(left_out > 0, "no line has a wall to leave out on a bridge");
}
/// Prints how often each kind of fault was found on each course. The names begin with the line and
/// the direction.
fn tally(wrong: &[String]) {
    let mut kinds: BTreeMap<String, (usize, &str)> = BTreeMap::new();
    for one in wrong {
        let (place, kind) = one.split_once(": ").unwrap_or((one.as_str(), ""));
        let course = place.split(' ').take(2).collect::<Vec<_>>().join(" ");
        kinds.entry(format!("{course}: {kind}")).or_insert((0, place)).0 += 1;
    }
    for (kind, (count, first)) in &kinds {
        println!("{count} x {kind}, first at {first}");
    }
}

/// 강을 건너는 다리의 상판에는 제 난간이 있다. 여기의 벽은 그 위에 없고, 동호대교의 남쪽에서는 상판의 끝에서 바로 시작한다.
#[test]
fn walls_begin_where_the_deck_of_a_metro_bridge_ends() {
    if WEB_LOOK {
        return;
    }
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    for line in ["K2", "K3", "K4", "K7"] {
        for c in data.trunk(line).into_iter().chain(courses(&data, line)) {
            let decks: Vec<_> = crate::scene::bridges::spans(&c).iter().filter(|s| metro_deck(&c, s.mid)).copied().collect();
            assert!(!decks.is_empty(), "{line} {:+}: no bridge", c.dir);
            for deck in decks {
                for side in [-1.0_f64, 1.0_f64] {
                    for (u, v) in pieces(&c, deck.a - 12.0_f64, deck.b + 12.0_f64, 0, side) {
                        assert!(v <= deck.a + 1e-6_f64 || u >= deck.b - 1e-6_f64, "{line} {:+} {side:+}: {u:.1} to {v:.1}", c.dir);
                    }
                    for d in js::through(deck.a + 0.5_f64, deck.b - 0.5_f64, PIECE) {
                        assert!(!stands(&c, d, 0, side) && !before_fence(&c, d, side, &|d| outer_axis(&c, d, side)), "{line} {:+} {side:+} {d:.1}", c.dir);
                    }
                }
            }
        }
    }
    let [c, _] = data.trunk("K3");
    let end = crate::scene::bridges::spans(&c)[0].b;
    for side in [-1.0_f64, 1.0_f64] {
        let first = pieces(&c, end - 12.0_f64, end + 12.0_f64, 0, side).first().copied();
        assert!(first.is_some_and(|(u, _)| js::abs(u - end) < 1e-6_f64), "{side:+}: {first:?}, the deck ends at {end:.1}");
    }
}

/// Concrete at most this far above and below a point hides it. The deck of a viaduct is 0.38 m thick.
const COVER: f64 = 0.5;
/// How far the nearest of the triangles lie straight above and straight below `p`.
fn plumb(solid: &[[Vector3; 3]], p: Vector3) -> [f64; 2] {
    let mut near = [f64::INFINITY; 2];
    for [a, b, c] in solid {
        let (bx, bz, cx, cz) = (b.x - a.x, b.z - a.z, c.x - a.x, c.z - a.z);
        let area: f64 = bx * cz - cx * bz;
        // An upright one has no height of its own at `p`.
        if js::abs(area) < 1e-6_f64 {
            continue;
        }
        let (px, pz) = (p.x - a.x, p.z - a.z);
        let (u, v): (f64, f64) = ((px * cz - cx * pz) / area, (bx * pz - px * bz) / area);
        if u < -1e-9_f64 || v < -1e-9_f64 || u + v > 1.0_f64 + 1e-9_f64 {
            continue;
        }
        let up: f64 = a.y + u * (b.y - a.y) + v * (c.y - a.y) - p.y;
        let side = usize::from(up < 0.0_f64);
        near[side] = js::min(near[side], js::abs(up));
    }
    near
}
/// Whether a box with these corners lies inside of a swept slab and cannot be seen: right above and
/// right below every corner, the upper ones too, is concrete. The blocks that throw the shadow of
/// a deck reach a centimetre out of its ends, so the corners are taken 2 % nearer to the middle.
fn buried(solid: &[[Vector3; 3]], corners: &[Vector3]) -> bool {
    let n = corners.len() as f64;
    let mean = |of: fn(&Vector3) -> f64| corners.iter().map(of).sum::<f64>() / n;
    let (x, y, z): (f64, f64, f64) = (mean(|p| p.x), mean(|p| p.y), mean(|p| p.z));
    !corners.is_empty()
        && corners.iter().all(|p| {
            let mut q = *p;
            q.x = x + (p.x - x) * 0.98_f64;
            q.y = y + (p.y - y) * 0.98_f64;
            q.z = z + (p.z - z) * 0.98_f64;
            plumb(solid, q).iter().all(|far| *far < COVER)
        })
}
/// The block in a deck is hidden. A wall or a coping made of boxes is not, on the deck, through it,
/// beside it or on the ground, nor is a block that comes out of its top.
#[test]
fn only_what_lies_inside_a_deck_is_buried() {
    let look = |[x, y]: [f64; 2], [w, h, l]: [f64; 3]| {
        let b = crate::scene::storefronts::testing::batch();
        let deck = [[-2.74_f64, -1.56_f64], [-2.74_f64, -1.18_f64], [2.74_f64, -1.18_f64], [2.74_f64, -1.56_f64], [-2.74_f64, -1.56_f64]];
        b.sweep(Mat::CEMENT, 490.0_f64, 510.0_f64, &deck.map(|[x, y]| [x, y, 1.0_f64]), 0xffffff_u32, 2.0_f64, 2.5_f64);
        b.box_(Mat::CEMENT, 500.0_f64, x, y, w, h, l, 0xffffff_u32);
        let model = b.finish();
        let all = drawn(&model);
        let solid: Vec<[Vector3; 3]> = all.iter().filter(|p| p.origin.is_none()).flat_map(|p| p.triangles()).collect();
        let block = all.iter().find(|p| p.origin.is_some()).expect("a box");
        assert!(!solid.is_empty());
        buried(&solid, &block.points)
    };
    assert!(look([0.0_f64, -1.37_f64], [5.28_f64, 0.3_f64, 6.02_f64]), "the block of a deck");
    for (name, at, size) in [
        ("a wall on the ground", [OFF, -0.4_f64], [0.19_f64, 2.4_f64, 4.0_f64]),
        ("the lowest wall", [OFF, -1.2_f64], [0.19_f64, 0.8_f64, 4.0_f64]),
        ("a wall through the deck", [2.6_f64, -1.2_f64], [0.19_f64, 0.8_f64, 4.0_f64]),
        ("a wall on the deck", [2.6_f64, -0.9_f64], [0.19_f64, 0.5_f64, 4.0_f64]),
        ("a coping", [OFF, 0.45_f64], [0.23_f64, 0.78_f64, 4.0_f64]),
        ("a block beside the deck", [2.9_f64, -1.37_f64], [0.19_f64, 0.3_f64, 6.02_f64]),
        ("a block out of the top", [0.0_f64, -1.3_f64], [5.28_f64, 0.3_f64, 6.02_f64]),
    ] {
        assert!(!look(at, size), "{name} is seen");
    }
}

/// In the sections where a wall begins or ends: its coping lies on the ground all along, the end is
/// closed, no wire fence runs behind it, and a fence that begins there is turned in to it. Blocks
/// buried in a deck are no wall. Nothing as high as a wall may count as buried, and no coping that
/// is drawn may lie so.
#[test]
fn walls_end_closed_and_the_fence_ends_at_them() {
    const SECTION: f64 = 60.0;
    if WEB_LOOK {
        return;
    }
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let kit = Surfaces::open();
    let mut wrong: Vec<String> = vec![];
    // Fences beside the walls looked at, and fences closed against one.
    let (mut fences, mut closed) = (0_usize, 0_usize);
    // Blocks inside a deck beside those walls.
    let mut inside = 0_usize;
    for line in ["K1S", "K1D", "Kc", "Kd", "K3"] {
        for c in courses(&data, line) {
            let (mut ends_seen, mut built) = (0_usize, 0_usize);
            let begun = std::time::Instant::now();
            for a in js::through(0.0_f64, c.length - SECTION, SECTION) {
                let home = Home::of(&c, a, a + SECTION, common);
                let ([u, v], host) = (home.span(a, a + SECTION), &home.course);
                for side in [-1.0_f64, 1.0_f64] {
                    let outer = |d: f64| outer_axis(host, d, side);
                    let shown = js::through(u, v, 2.0_f64).all(|d| {
                        let st = host.nearest(d);
                        !host.tunnel(d) && !own_decks(host, d) && js::abs(d - st.d) > platform_reach(host, st, d - st.d) + 5.0_f64
                    });
                    let own = |d: f64| before_fence(host, d, side, &outer);
                    let ends: Vec<(f64, f64)> = js::through(js::ceil(u / PIECE) * PIECE, v, PIECE)
                        .filter(|d| *d > u + 1.0_f64 && *d < v - 1.0_f64 && own(d - 0.1_f64) != own(d + 0.1_f64))
                        .map(|d| (d, if own(d + 0.1_f64) { 1.0_f64 } else { -1.0_f64 }))
                        .collect();
                    // What the tables put on the wall has concrete of its own.
                    if !shown || ends.is_empty() || barriers(host, u, v).iter().any(|r| r.side == 0.0_f64 || r.side == side) {
                        continue;
                    }
                    ends_seen += ends.len();
                    built += 1;
                    let model = track_section(&c, &kit, a, a + SECTION).model;
                    let name = |d: f64| format!("{line} {:+} {side:+} {d:.1}", c.dir);
                    let parts: Vec<_> = drawn(&model).into_iter().filter(|p| [Mat::CEMENT, Mat::COLUMN, Mat::STEEL].contains(&p.draw.material)).collect();
                    // What is swept of concrete.
                    let solid: Vec<[Vector3; 3]> =
                        parts.iter().filter(|p| p.draw.material != Mat::STEEL && p.origin.is_none()).flat_map(|p| p.triangles()).collect();
                    let all: Vec<(Mat, bool, Vec<[f64; 3]>)> = parts
                        .iter()
                        .map(|p| {
                            let local = p.points.iter().map(|q| {
                                let (d, x) = cross_section(host, q.x, q.z, (u + v) / 2.0_f64);
                                [d, side * (x - outer(d)), q.y - host.frame(d).y]
                            });
                            (p.draw.material, p.origin.is_some(), local.collect())
                        })
                        .collect();
                    let concrete = |p: &&(Mat, bool, Vec<[f64; 3]>)| p.0 != Mat::STEEL;
                    let on_line = |q: &&[f64; 3]| js::abs(q[1] - OFF) < 0.25_f64;
                    let swept: Vec<&[f64; 3]> = all.iter().filter(concrete).filter(|p| !p.1).flat_map(|p| p.2.iter().filter(on_line)).collect();
                    // The top of the coping, or of the ribbed parapet of Line 3, over the ground.
                    let crest = |d: f64| {
                        let up = rise(host, d);
                        js::max(-0.79_f64, up) + if up < RIB_TOP && ribbed_at(host, d) { 1.32_f64 } else { 0.84_f64 }
                    };
                    for (from, to) in pieces(host, u, v, 0, side) {
                        let d: f64 = (from + to) / 2.0_f64;
                        let near = |q: &&&[f64; 3]| js::abs(q[0] - d) < PIECE / 2.0_f64 + 0.1_f64;
                        if !swept.iter().filter(near).any(|q| js::abs(q[2] - crest(q[0])) < 0.03_f64) {
                            wrong.push(format!("{}: the coping does not lie on the ground", name(d)));
                        }
                    }
                    // The copings themselves are in the open, or a wall of boxes in their place could pass for buried.
                    let covered = all.iter().zip(&parts).filter(|(p, _)| concrete(p) && !p.1).flat_map(|(p, part)| p.2.iter().zip(&part.points)).find(|(q, at)| {
                        let mut over = **at;
                        over.y += 0.01_f64;
                        on_line(q) && js::abs(q[2] - crest(q[0])) < 0.03_f64 && plumb(&solid, over)[0] < COVER && own(q[0])
                    });
                    if let Some((q, _)) = covered {
                        wrong.push(format!("{}: concrete lies over the coping", name(q[0])));
                    }
                    // Boxes as long as a piece would climb in steps.
                    for (p, part) in all.iter().zip(&parts).filter(|(p, _)| concrete(p) && p.1 && p.2.iter().any(|q| on_line(&q))) {
                        let first = p.2.iter().map(|q| q[0]).fold(f64::INFINITY, js::min);
                        let last = p.2.iter().map(|q| q[0]).fold(f64::NEG_INFINITY, js::max);
                        if last - first > 2.0_f64 && own((first + last) / 2.0_f64) {
                            if !buried(&solid, &part.points) {
                                wrong.push(format!("{}: a wall of boxes", name(first)));
                                continue;
                            }
                            inside += 1;
                            // Walls hold land that lies higher than 0.8 m below the rails.
                            let top = p.2.iter().map(|q| q[2]).fold(f64::NEG_INFINITY, js::max);
                            if top > -0.8_f64 {
                                wrong.push(format!("{}: a box as high as a wall counts as buried", name(first)));
                            }
                        }
                    }
                    for &(end, way) in &ends {
                        let face = all.iter().filter(|p| p.0 == Mat::CEMENT && p.1).any(|p| {
                            let near = p.2.iter().all(|q| js::abs(q[0] - end) < 0.1_f64 && js::abs(q[1] - OFF) < 0.25_f64);
                            let low = p.2.iter().map(|q| q[2]).fold(f64::INFINITY, js::min);
                            let high = p.2.iter().map(|q| q[2]).fold(f64::NEG_INFINITY, js::max);
                            near && low < -1.5_f64 && high > rise(host, end) - 0.05_f64
                        });
                        if !face {
                            wrong.push(format!("{}: an open end", name(end)));
                        }
                        // The upper wire of the fence, and what leads from it to the wall.
                        let level = |q: &&[f64; 3]| js::abs(q[2] - 0.48_f64) < 0.03_f64;
                        let steel = || all.iter().filter(|p| p.0 == Mat::STEEL);
                        let wire: Vec<f64> = steel()
                            .filter(|p| !p.1)
                            .flat_map(|p| p.2.iter().filter(level))
                            .filter(|q| js::abs(q[1] - FENCE) < 0.06_f64)
                            .map(|q| q[0])
                            .collect();
                        if let Some(d) = wire.iter().find(|d| own(**d) && own(**d - 0.2_f64) && own(**d + 0.2_f64)) {
                            wrong.push(format!("{}: a fence behind the wall", name(*d)));
                        }
                        if wire.iter().any(|d| js::abs(d - end) < 0.1_f64) {
                            fences += 1;
                            let turned = steel().filter(|p| p.1).any(|p| {
                                let here = |q: &[f64; 3]| js::abs(q[0] - end) < 0.2_f64 && js::abs(q[2] - 0.48_f64) < 0.03_f64;
                                let reach = |q: &[f64; 3], x: f64| js::abs(q[1] - x) < 0.2_f64;
                                p.2.iter().all(here) && p.2.iter().any(|q| reach(q, OFF)) && p.2.iter().any(|q| reach(q, FENCE))
                            });
                            closed += usize::from(turned);
                            if !turned {
                                wrong.push(format!("{}: a gap from the fence to the wall, way {way}", name(end)));
                            }
                        }
                    }
                }
            }
            println!("{line} {:+}: {ends_seen} ends, {built} sides built in {:.0} s", c.dir, begun.elapsed().as_secs_f64());
        }
    }
    println!("{fences} fences begin at a wall, {closed} are closed, {inside} blocks lie in a deck");
    tally(&wrong);
    assert!(fences > 0 && closed > 0, "{fences} {closed}");
    assert!(wrong.is_empty(), "{} {:#?}", wrong.len(), &wrong[..wrong.len().min(40)]);
}

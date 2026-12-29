use super::*;
use crate::material::Surfaces;
use crate::scene::open_bank::{RIB_TOP, ribbed_at};
use crate::scene::pieces::pieces as drawn;
use crate::scene::verge::{Barrier, barriers, stands_at};
use crate::scene::way::{FENCE, common, track_section};
use crate::scene::wayside::cross_section;
use crate::seoul::city;
use crate::seoul::network::{Database, departure};
use crate::seoul::trunk::Home;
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
/// the walls go on over an underpass and on the land before and behind.
#[test]
fn no_low_wall_stands_on_a_bridge() {
    if WEB_LOOK {
        return;
    }
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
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
                        assert!(rise(&c, d) <= LAND, "{line} {:+} {d:.0}: land over the rails", c.dir);
                        assert!(!stands(&c, d, 0, side), "{line} {:+} {side} {d:.0}: a wall on a bridge", c.dir);
                    } else if bridge(&c, i).is_none() {
                        beside += 1;
                        assert!(held(&c, i, 0, side), "{line} {:+} {side} {d:.0}: no wall on land", c.dir);
                    }
                }
            }
            println!("{line} {:+}: {gone} pieces on bridges left out, {beside} asked for on land", c.dir);
            assert!(gone > 0 && beside > 0, "{line} {:+} {gone} {beside}", c.dir);
        }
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

/// In the sections where a wall begins or ends: its coping lies on the ground all along, the end is
/// closed, no wire fence runs behind it, and a fence that begins there is turned in to it.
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
    for line in ["K1S", "K1D", "Kc", "Kd", "K3"] {
        for c in courses(&data, line) {
            let mut ends_seen = 0_usize;
            for a in js::through(0.0_f64, c.length - SECTION, SECTION) {
                if ends_seen >= 4 {
                    break;
                }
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
                    let model = track_section(&c, &kit, a, a + SECTION).model;
                    let name = |d: f64| format!("{line} {:+} {side:+} {d:.1}", c.dir);
                    let all: Vec<(Mat, bool, Vec<[f64; 3]>)> = drawn(&model)
                        .iter()
                        .filter(|p| [Mat::CEMENT, Mat::COLUMN, Mat::STEEL].contains(&p.draw.material))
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
                    // Boxes as long as a piece would climb in steps.
                    for p in all.iter().filter(concrete).filter(|p| p.1 && p.2.iter().any(|q| on_line(&q))) {
                        let first = p.2.iter().map(|q| q[0]).fold(f64::INFINITY, js::min);
                        let last = p.2.iter().map(|q| q[0]).fold(f64::NEG_INFINITY, js::max);
                        if last - first > 2.0_f64 && own((first + last) / 2.0_f64) {
                            wrong.push(format!("{}: a wall of boxes", name(first)));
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
            println!("{line} {:+}: {ends_seen} ends", c.dir);
        }
    }
    println!("{fences} fences begin at a wall, {closed} are closed");
    assert!(fences > 0 && closed > 0, "{fences} {closed}");
    assert!(wrong.is_empty(), "{} {:#?}", wrong.len(), &wrong[..wrong.len().min(40)]);
}

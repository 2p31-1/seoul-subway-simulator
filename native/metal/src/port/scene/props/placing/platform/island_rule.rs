//! The islands below ground of Lines 3 to 8 share one rule in station.rs: a drinks
//! machine every 31 m and a map board every 25 m, so that all stations look the same.
//! Where photographs show the platform, only what they show stands there. The machines
//! are in the table of `under_island.rs`, and one map board is left past the stairs.
//! The other islands keep the rule: of them no photograph says what stands there.
#[cfg(test)]
use super::under_island::Isles;
use super::*;

/// Photographs show the machines of these platforms (see `under_island.rs`), or
/// long views and none: 328 (848, 29559), 332 (18760, 26784), 434 (18921, 28418),
/// 510 (26795, 26924), 517 (18778, 52949), 527 (27504, 27851, 41042), 528 (3012, 28424),
/// 533 (860), 536 (20143, 26671), 538 (28371, 29715), 553 (27902, 28495), 627 (52952),
/// 629 (26362, 26394), 712 (41201, 41202), 713 (20163, 27935, 41247), 752 (42331),
/// 753 (18792, 41957), 820 (28768).
fn seen(line: &str, stop: &str) -> bool {
    match line {
        "K3" => {
            matches!(stop, "309" | "313" | "320" | "321" | "323" | "324" | "326" | "327" | "328" | "329" | "330" | "332" | "334" | "340" | "345")
        }
        "K4" => matches!(stop, "417" | "419" | "421" | "422" | "424" | "425" | "433" | "434"),
        "K5" | "K5M" => matches!(stop, "510" | "517" | "527" | "528" | "531" | "532" | "533" | "534" | "536" | "537" | "538" | "553"),
        "K6" => matches!(stop, "627" | "629" | "630" | "647"),
        "K7" => matches!(stop, "712" | "713" | "714" | "715" | "729" | "742" | "752" | "753"),
        "K8" => stop == "820",
        _ => false,
    }
}
/// Whether the rule puts its machine in a bay. `bay` is given for a single row of
/// columns: there the bench and the map board stand in the line of the machines.
pub(crate) fn machine(line: &str, stop: &str, bay: Option<f64>) -> bool {
    bare() || WEB_LOOK || !seen(line, stop) && bay.is_none_or(|i| i % 3. != 1. && i % 4. != 2.)
}
/// Whether the rule puts its map board past a column, `ahead` of the stairs. Those
/// stand four bays apart, so the first one past the stairs is the only one.
pub(crate) fn map(line: &str, stop: &str, ahead: f64) -> bool {
    bare() || WEB_LOOK || !seen(line, stop) || ahead > 9.4 && ahead <= 9.4 + 4. * 6.2
}

/// The first islands of a model, as they were given to `under_island::fit`.
#[cfg(test)]
struct Stood {
    d: f64,
    spans: Vec<[f64; 2]>,
    posts: Vec<[f64; 3]>,
    seats: Vec<[f64; 2]>,
    pits: Vec<[f64; 2]>,
    strips: Vec<f64>,
    floor: f64,
}
#[cfg(test)]
thread_local! {
    static STOOD: std::cell::RefCell<Option<Stood>> = const { std::cell::RefCell::new(None) };
}
#[cfg(test)]
pub(super) fn keep(st: &Platform, isles: &Isles) {
    let strips = |&[left, right]: &[f64; 2]| {
        let sides = isles.lanes.map_or(vec![], |side| vec![left + side, right - side]);
        isles.trail.iter().map(move |at| (left + right) / 2. + at).chain(sides).collect::<Vec<_>>()
    };
    STOOD.with_borrow_mut(|own| {
        // Those of the lines beside it come later.
        own.get_or_insert_with(|| Stood {
            d: st.d,
            spans: isles.spans.to_vec(),
            posts: isles.posts.to_vec(),
            seats: isles.seats.to_vec(),
            pits: isles.pits.to_vec(),
            strips: isles.spans.iter().flat_map(strips).collect(),
            floor: isles.floor,
        });
    });
}

#[cfg(test)]
mod tests {
    use super::super::clear::drawn;
    use super::super::under::Thing;
    use super::super::under_island::{PASS, things};
    use super::*;
    use crate::course::Course;
    use crate::material::Surfaces;
    use crate::scene::geometry::BoxCall;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;

    /// Every island in `seen`, and some that keep the rule.
    const SEEN: &[(&str, &[&str])] = &[
        ("K3", &["309", "313", "320", "321", "323", "324", "326", "327", "328", "329", "330", "332", "334", "340", "345"]),
        ("K4", &["417", "419", "421", "422", "424", "425", "433", "434"]),
        ("K5", &["510", "517", "527", "528", "531", "532", "533", "534", "536", "537", "538", "553"]),
        ("K6", &["627", "629", "630", "647"]),
        ("K7", &["712", "713", "714", "715", "729", "742", "752", "753"]),
        ("K8", &["820"]),
    ];
    const RULE: &[(&str, &[&str])] =
        &[("K3", &["333"]), ("K4", &["426"]), ("K5", &["529", "535"]), ("K6", &["616", "625", "637"]), ("K7", &["711", "751"])];
    /// The bench and what stands out from it, along and across the platform.
    const BENCH: [f64; 2] = [0.95, 0.3];
    const MACHINE: [f64; 2] = [0.58, 0.46];

    fn near(a: f64, b: f64) -> bool {
        js::abs(js::abs(a) - b) < 0.001
    }
    fn sized(q: &BoxCall, w: f64, h: f64, l: f64) -> bool {
        near(q.w, w) && near(q.h, h) && near(q.l, l)
    }
    /// Kinds of the machines and cupboards of the tables, told as in `under_row.rs` by a part of
    /// the front that no other kind has: its width and height.
    /// The dark green drink machines have one black front with spirals behind a tall pane.
    const FRONTS: [(&str, [f64; 2]); 5] = [("drinks", [0.74, 0.98]), ("drinks", [1.11, 1.78]), ("store", [0.92, 0.5]), ("coffee", [0.17, 0.86]), ("snacks", [0.78, 1.27])];
    fn kind(paint: u32) -> &'static str {
        match paint >> 24 {
            0 => "drinks",
            n if n == super::super::more::STORE >> 24 => "store",
            n if n == super::super::machines::SLIM >> 24 => "coffee",
            n if n == super::super::machines::SNACK >> 24 => "snacks",
            _ => "none",
        }
    }
    /// The rows on one island, each from left to right for somebody before it.
    fn rows(boxes: &[BoxCall], sign: &dyn Fn(f64) -> f64, [left, right]: [f64; 2]) -> Vec<Vec<&'static str>> {
        // Along the platform where the row looks across it, and the other way round.
        let across = |q: &BoxCall| near(q.w, 1.14);
        let body = |q: &&BoxCall| (sized(q, 0.78, 1.84, 1.14) || sized(q, 1.14, 1.84, 0.78)) && q.x > left && q.x < right;
        let mut open: Vec<&BoxCall> = boxes.iter().filter(body).collect();
        let mut out = vec![];
        while let Some(first) = open.pop() {
            let mut row = vec![first];
            while let Some(i) = open.iter().position(|q| across(q) == across(first) && row.iter().any(|p| near((p.d - q.d).hypot(p.x - q.x), 1.24))) {
                row.push(open.swap_remove(i));
            }
            let front = |q: &BoxCall| {
                boxes.iter().find_map(|p| {
                    let (wide, out, aside) = if across(q) { (p.w, p.d - q.d, p.x - q.x) } else { (p.l, p.x - q.x, p.d - q.d) };
                    let name = FRONTS.iter().find(|(_, [w, h])| near(wide, *w) && near(p.h, *h))?.0;
                    (js::abs(aside) < 0.57 && js::abs(out) > 0.38 && js::abs(out) < 0.42).then_some((name, js::sign(out)))
                })
            };
            // To the right of the course for a front that looks along it, else against it.
            let place = |q: &BoxCall| {
                let way = front(q).map_or(1., |(_, way)| way) * sign(q.d);
                if across(q) { -q.x * way } else { q.d * way }
            };
            row.sort_by(|p, q| place(p).total_cmp(&place(q)));
            out.push(row.iter().map(|q| front(q).map_or("none", |(name, _)| name)).collect());
        }
        out
    }

    /// The machines of the photographs and nothing of the rule stand on the islands that
    /// were seen. On all of them the machines, the map boards and the benches leave the ways
    /// along both edges, the foot of the stairs, the guiding strips and each other free.
    #[test]
    fn the_rule_of_the_islands_leaves_room() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (net, kit) = (seoul_network(&db), Surfaces::open());
        let mut wrong: Vec<String> = vec![];
        // Rows of the tables, machines of the rule, map boards and benches.
        let mut count = [0_usize; 4];
        for (&(line, codes), known) in SEEN.iter().map(|row| (row, true)).chain(RULE.iter().map(|row| (row, false))) {
            for dir in [1_f64, -1_f64] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let course = Arc::new(Course::new(&plan.line, dir, &tracks));
                for &code in codes {
                    assert_eq!(seen(line, code), known, "{line} {code}");
                    let st = course.stations.iter().find(|s| s.stop.code == code && !s.absent).unwrap_or_else(|| panic!("{line} {code}"));
                    drop(drawn());
                    STOOD.take();
                    drop(Station::new(&course, &kit, st, &net));
                    let model = drawn().unwrap_or_else(|| panic!("{line} {code} gave no boxes"));
                    let mut bad = |what: String| wrong.push(format!("{line} {dir:+} {code} {what}"));
                    let Some(own) = STOOD.take().filter(|own| !own.spans.is_empty()) else {
                        bad("has no island".into());
                        continue;
                    };
                    let on = |x: f64| own.spans.iter().copied().find(|[left, right]| x > *left && x < *right);
                    let boxes: Vec<BoxCall> = model.boxes.iter().filter(|q| on(q.x).is_some()).cloned().collect();
                    let sign = |d: f64| model.c.layout_sign(d);
                    let mut want: Vec<Vec<&str>> = vec![];
                    for (thing, _) in things(line, code) {
                        match thing {
                            Thing::Row(row) => want.push(row.iter().map(|&paint| kind(paint)).collect()),
                            Thing::Drinks(paint) => want.push(vec![kind(*paint)]),
                            _ => {}
                        }
                    }
                    want.sort();
                    let bearing = own.spans.iter().filter(|[left, right]| own.posts.iter().any(|p| p[1] > *left && p[1] < *right));
                    for span in bearing {
                        let mut found = rows(&boxes, &sign, *span);
                        found.sort();
                        count[0] += found.len();
                        if found != want {
                            bad(format!("has the rows {found:?} and not {want:?}"));
                        }
                    }
                    let machines: Vec<[f64; 2]> = boxes.iter().filter(|q| sized(q, 0.73, 1.86, 1.15)).map(|q| [q.d, q.x]).collect();
                    let board = |q: &&BoxCall| sized(q, 0.132, 1.12, 4.15) || sized(q, 0.07, 1.56, 2.66);
                    let maps: Vec<[f64; 3]> = boxes.iter().filter(board).map(|q| [q.d, q.x, js::abs(q.l) / 2.]).collect();
                    count[1] += machines.len();
                    count[2] += maps.len();
                    count[3] += own.seats.len();
                    if known {
                        if !machines.is_empty() {
                            bad(format!("has {} machines of the rule", machines.len()));
                        }
                        if maps.iter().any(|p| js::abs(p[0] - maps[0][0]) > 0.01) {
                            bad("has more than one place with a map board".into());
                        }
                    }
                    let stands = machines.iter().map(|&at| ("machine", at, MACHINE));
                    let stands = stands.chain(maps.iter().map(|&[d, x, half]| ("map board", [d, x], [half, 0.08])));
                    let stands: Vec<_> = stands.chain(own.seats.iter().map(|&at| ("bench", at, BENCH))).collect();
                    for &(name, [d, x], [long, deep]) in &stands {
                        let u = d - own.d;
                        let Some([left, right]) = on(x) else {
                            // The second platform of Saejeol is a side one, with benches of its own.
                            if model.floors.iter().any(|[left, right]| x > *left && x < *right) {
                                continue;
                            }
                            bad(format!("{name} at {u:.1} is on no island"));
                            continue;
                        };
                        // The doors and the tactile rows before them are in this way too.
                        let least = js::min(x - left, right - x) - deep;
                        if least < PASS - 0.02 {
                            bad(format!("{name} at {u:.1}: {least:.2} m to walk past"));
                        }
                        // From 2.4 m before the stairs to 10.4 m past their foot, as station.rs
                        // has it. What stands at a row of columns beside them is out of the way.
                        let ahead = js::abs(x - (left + right) / 2.) - deep < 1.1;
                        if ahead && u + long > -11.9 && u - long < 0.9 {
                            bad(format!("{name} at {u:.1} stands before the stairs"));
                        }
                        if ahead && own.pits.iter().any(|[from, to]| d + long > *from && d - long < *to) {
                            bad(format!("{name} at {u:.1} stands at an opening"));
                        }
                        if own.strips.iter().any(|at| js::abs(at - x) < deep + 0.15) {
                            bad(format!("{name} at {u:.1} stands on the guiding strip"));
                        }
                    }
                    // Nothing else is inside a machine of the rule.
                    for &[d, x] in &machines {
                        for q in &boxes {
                            let [l, w, h] = [q.l, q.w, q.h].map(|size| js::abs(size) / 2.);
                            let own_part = js::abs(q.d - d) + l < 0.6 && js::abs(q.x - x) + w < 0.48;
                            let foot = q.y - own.floor - h;
                            let meets = js::abs(q.d - d) < l + 0.56 && js::abs(q.x - x) < w + 0.35 && foot < 1.8 && foot + 2. * h > 0.06;
                            if !own_part && meets {
                                bad(format!("a machine at {:.1} has {:.2}×{:.2}×{:.2} in it", d - own.d, q.w, q.h, q.l));
                            }
                        }
                    }
                }
            }
        }
        assert!(count.iter().all(|n| *n > 0), "rows, machines, boards and benches seen: {count:?}");
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}

//! Everything of the tables stands on the ground of the app: the corners of its
//! foot lie within 5 cm of what is below them. Single cycles leant by 14 degrees
//! on level pavements, whose edge beside them was taken for a slope. The lines
//! are in three parts, which can run side by side.
use super::forecourt::{FOOT, grounds, stood};
use super::kept::{FIRST, SECOND, each_land};
use crate::material::WEB_LOOK;
use std::collections::{BTreeMap, BTreeSet};

const LIMIT: f64 = 0.05;
/// How deep a thing may be in the paving of an exit, as in `forecourt`.
const DEEP: f64 = 0.301;
/// How deep wheels are in the paving of an exit before it shows, and hedges and beds.
const WHEELS: f64 = 0.101;
const LEAVES: f64 = 0.151;
/// Rows deeper than that. No place beside them is better.
const SUNK: &[(&str, &str)] = &[("남태령", "4 Metro(Hedge"), ("용두", "3 Metro(Cycles"), ("대화", "1 Metro(Cycles")];

fn look(mine: impl Fn(&str) -> bool) {
    if WEB_LOOK {
        return;
    }
    let mut wrong = BTreeSet::new();
    // The most that a thing on a slope is off the ground.
    let mut held: BTreeMap<String, f64> = BTreeMap::new();
    let (mut parts, mut paved) = (0_usize, 0_usize);
    each_land(mine, |key, b, land, new| {
        for s in stood(b, land, |station| new.contains(station)) {
            parts += 1_usize;
            let [low, high] = s.deep;
            let off = high.max(-low);
            let name = format!("{} {}", s.station, s.row);
            let told = format!("{name}: {low:.3} to {high:.3} m in the ground from {key} {:+}", b.course.dir);
            if s.paved {
                // Things are let into the paving of an exit rather than hang over it.
                paved += 1_usize;
                let hangs = if s.loose { LIMIT } else { FOOT };
                let leaves = s.row.contains("Metro(Hedge") || s.row.contains("Metro(Bed");
                let shows = match (s.loose, leaves) {
                    (true, _) => WHEELS,
                    (_, true) => LEAVES,
                    _ => DEEP,
                };
                let sunk = high > shows && !SUNK.iter().any(|h| h.0 == s.station && s.row.starts_with(h.1));
                if high > DEEP || sunk || low < -hangs {
                    wrong.insert(told);
                }
            } else if off > LIMIT {
                // Level things show their foot on the low side, which has to reach the ground.
                if high > LIMIT || low < -s.foot.max(LIMIT) {
                    wrong.insert(told);
                }
                let worst = held.entry(name).or_insert(0_f64);
                *worst = worst.max(off);
            }
        }
    });
    println!("{parts} parts, {paved} on the paving of an exit, on slopes: {held:#.3?}");
    assert!(parts > 60_usize, "{parts}");
    assert!(wrong.is_empty(), "{} {wrong:#?}", wrong.len());
}

#[test]
fn things_of_the_first_lines_stand_on_the_ground() {
    look(|key| FIRST.contains(&key));
}
#[test]
fn things_of_the_second_lines_stand_on_the_ground() {
    look(|key| SECOND.contains(&key));
}
#[test]
fn things_of_the_other_lines_stand_on_the_ground() {
    look(|key| !FIRST.contains(&key) && !SECOND.contains(&key));
}

/// Nobody is excused who has no place in the tables.
#[test]
fn excuses_are_for_things_of_the_tables() {
    let known: BTreeSet<&str> = grounds().into_iter().map(|(station, _)| station).collect();
    for h in SUNK {
        assert!(WEB_LOOK || known.contains(h.0), "{h:?}");
    }
}

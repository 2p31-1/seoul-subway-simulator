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
/// Level things on ground that falls below them, with the most that their corners
/// are off it in metres. Their foot goes on for 0.3 m below the ground, so that no
/// gap shows. The posts of the roof of Ichon do so too, but not the wheels: its bays
/// cross the edge of a lawn, 10 cm high. A row begins with its exit and its thing. The
/// values are those of the bare terrain of the map, rounded up.
#[rustfmt::skip]
const HELD: &[(&str, &str, f64)] = &[
    ("덕소", "door Metro(Rainbow", 0.19),
    ("영종", "1 Gallery", 0.16),
    ("달월", "2 Trough", 0.16),
    ("종합운동장", "6 Metro(Stall", 0.13),
    ("종각", "5 Phone", 0.13),
    ("동오", "door Map", 0.12),
    ("수원", "door Kiosk", 0.10),
    ("창동", "1 Kiosk", 0.10),
    ("남영", "door Kiosk", 0.09),
    ("이촌", "4 Hood", 0.08),
    ("원인재", "6 Other(Shelter", 0.08),
    ("갈매", "door Map", 0.07),
    ("반월", "1 Cabin", 0.07),
    ("부개", "1 Planter", 0.07),
    ("대방", "door Kiosk", 0.07),
    ("녹양", "door Cube", 0.07),
    ("월드컵경기장", "1 Metro(Ball", 0.06),
    ("덕정", "door Map", 0.06),
    ("서울대입구", "3 Metro(Cart", 0.06),
    ("수원", "door Metro(Cart", 0.06),
    ("도봉산", "door Metro(Stall", 0.06),
    ("잠실나루", "door Metro(Grit", 0.06),
    ("이천", "1 Bowl", 0.06),
];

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
                if high > DEEP || low < -hangs {
                    wrong.insert(told);
                }
            } else if off > LIMIT {
                let most = HELD.iter().find(|h| h.0 == s.station && s.row.starts_with(h.1)).map_or(LIMIT, |h| h.2);
                if off > most {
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

/// Nobody is excused who has no place in the tables, or by more than a foot.
#[test]
fn excuses_are_for_things_of_the_tables() {
    let known: BTreeSet<&str> = grounds().into_iter().map(|(station, _)| station).collect();
    for (i, h) in HELD.iter().enumerate() {
        assert!(WEB_LOOK || known.contains(h.0), "{h:?}");
        assert!(h.2 > LIMIT && h.2 <= FOOT && HELD[..i].iter().all(|o| (o.0, o.1) != (h.0, h.1)), "{h:?}");
    }
}

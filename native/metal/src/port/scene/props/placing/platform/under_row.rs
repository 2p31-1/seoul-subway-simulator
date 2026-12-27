//! Rows of machines and cupboards below ground, for the tables of
//! `under.rs`, `under_b.rs`, `under_c.rs` and `under_island.rs`. Kinds, colours and order are read from the photographs
//! named there, from left to right for somebody before the row. No maker's marks and no
//! prints. All have the width of a drink machine, an estimate.
use super::machines::{SLIM, SNACK, TOUCH, YELLOW};
use super::more::STORE;
use super::under::Thing;

const WHITE: u32 = 0xe9ebec;
const GREY: u32 = 0x8f949a;
const GREEN: u32 = 0x1f6a3e;
const TAN: u32 = 0xdcbd9a;
const PALE: u32 = 0xc3ccd0;
/// The plain cupboards beside the machines of Lines 2 to 4 and 7.
const BLUE: u32 = STORE | 0x1c4f9c;

/// The wide green machine for snacks of Lines 2 and 3 (38854, 27431, 40061).
pub(super) const SNACKS: Thing = Thing::Drinks(SNACK | GREEN);

pub(super) const COFFEE_LAST: &[u32] = &[WHITE, BLUE, SLIM | YELLOW];
pub(super) const COFFEE_FIRST: &[u32] = &[SLIM | YELLOW, WHITE, BLUE];
pub(super) const TAN_COFFEE_LAST: &[u32] = &[WHITE, BLUE, SLIM | TAN];
pub(super) const TAN_COFFEE_MIDDLE: &[u32] = &[WHITE, SLIM | TAN, BLUE];
pub(super) const PALE_COFFEE_LAST: &[u32] = &[WHITE, BLUE, SLIM | PALE];
pub(super) const PALE_COFFEE_MIDDLE: &[u32] = &[WHITE, SLIM | PALE, BLUE];
/// The coffee machine has a red body.
pub(super) const RED_COFFEE_LAST: &[u32] = &[WHITE, BLUE, SLIM | 0xb3281f];
pub(super) const SNACKS_FIRST: &[u32] = &[SNACK | GREEN, WHITE, BLUE];
pub(super) const DARK_CUPBOARD: &[u32] = &[GREEN, STORE | 0x3b3e44, SLIM | YELLOW];
pub(super) const TWO_CUPBOARDS: &[u32] = &[WHITE, BLUE, BLUE];
pub(super) const CUPBOARD_FIRST: &[u32] = &[STORE | GREY, GREY, GREY];
pub(super) const GREY_PAIR: &[u32] = &[GREY, STORE | GREY];
pub(super) const WHITE_PAIR: &[u32] = &[WHITE, WHITE];
pub(super) const CREAM_CUPBOARD: &[u32] = &[GREY, STORE | 0xe8dc94];
pub(super) const SCREEN: &[u32] = &[TOUCH | GREY, STORE | GREY];
/// Rows and single machines of the islands (`under_island.rs`).
pub(super) const DRINKS_CUPBOARD: &[u32] = &[WHITE, BLUE];
pub(super) const GREY_DRINKS: &[u32] = &[GREY, GREY];
pub(super) const GREEN_DARK: &[u32] = &[GREEN, STORE | 0x3b3e44];
pub(super) const CREAM_GREEN: &[u32] = &[STORE | 0xe4e0d2, GREEN];
pub(super) const TAN_COFFEE_FIRST: &[u32] = &[SLIM | TAN, WHITE, BLUE];
pub(super) const DARK_COFFEE_FIRST: &[u32] = &[SLIM | 0x3a2d27, WHITE, BLUE];
pub(super) const RED_GREEN_CREAM: &[u32] = &[SLIM | 0xb3281f, GREEN, STORE | 0xe4e0d2];
pub(super) const WHITE_DRINKS: Thing = Thing::Drinks(WHITE);
pub(super) const GREEN_DRINKS: Thing = Thing::Drinks(GREEN);
pub(super) const TAN_COFFEE: Thing = Thing::Drinks(SLIM | TAN);
pub(super) const RED_COFFEE: Thing = Thing::Drinks(SLIM | 0xb3281f);
pub(super) const YELLOW_COFFEE: Thing = Thing::Drinks(SLIM | YELLOW);
pub(super) const DRINKS_COFFEE: &[u32] = &[WHITE, SLIM | YELLOW];
pub(super) const DRINKS_DULL_COFFEE: &[u32] = &[WHITE, SLIM | 0xb3ab9c];

#[cfg(test)]
mod tests {
    use super::super::under::{draw, no_posters, things};
    use super::*;
    use crate::course::Course;
    use crate::js;
    use crate::material::{Surfaces, WEB_LOOK};
    use crate::scene::geometry::{Batch, BoxCall};
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    /// What the photographs show, from left to right.
    const SEEN: &[(&str, &str, &[&str])] = &[
        ("K2", "203", &["drinks", "store", "coffee"]),
        ("K2", "218", &["drinks", "store", "coffee"]),
        ("K2", "223", &["coffee", "drinks", "store"]),
        ("K2", "224", &["drinks", "store", "coffee"]),
        ("K2", "225", &["drinks", "store", "coffee"]),
        ("K2", "226", &["drinks", "store", "coffee"]),
        ("K2", "227", &["drinks", "coffee", "store"]),
        ("K2", "236", &["coffee", "drinks", "store"]),
        ("K2", "238", &["drinks", "store", "coffee"]),
        ("K2", "240", &["snacks", "drinks", "store"]),
        ("K3", "310", &["drinks", "store"]),
        ("K3", "312", &["store", "drinks", "drinks"]),
        ("K3", "315", &["drinks", "store"]),
        ("K3", "336", &["drinks", "store", "coffee"]),
        ("K3", "341", &["drinks", "coffee", "store"]),
        ("K3", "347", &["drinks", "store", "coffee"]),
        ("K4", "413", &["drinks", "store", "coffee"]),
        ("K4", "414", &["drinks", "store", "coffee"]),
        ("K4", "438", &["drinks", "store"]),
        ("K4", "439", &["drinks", "store"]),
        ("K4", "442", &["screen", "store"]),
        ("K7", "720", &["drinks", "coffee"]),
        ("K7", "735", &["drinks", "coffee"]),
        ("K7", "757", &["drinks", "store", "store"]),
        ("K8", "822", &["drinks", "store", "coffee"]),
    ];
    /// Told by a part of the front that no other kind has: its length and height.
    const FRONTS: [(&str, [f64; 2]); 5] =
        [("drinks", [0.74, 0.98]), ("store", [0.92, 0.5]), ("coffee", [0.17, 0.86]), ("snacks", [0.78, 1.27]), ("screen", [0.8, 1.16])];

    /// Against either wall somebody before a row finds its machines in the order of the
    /// photograph, side by side around the place of the row.
    #[test]
    fn a_row_reads_from_left_to_right_at_either_wall() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "K2", 0, 1., None, None);
        let c = Arc::new(Course::new(&plan.line, 1., &tracks));
        let kit = Surfaces::open();
        let d = c.stations[3].d;
        let near = |a: f64, b: f64| js::abs(js::abs(a) - b) < 0.001;
        for &(line, stop, kinds) in SEEN {
            let thing = things(line, stop).iter().map(|row| row.0).find(|thing| matches!(thing, Thing::Row(_)));
            let thing = thing.unwrap_or_else(|| panic!("{line} {stop} has no row"));
            assert!(line == "K7" || no_posters(line, stop), "{line} {stop}: a row among posters");
            for s in [1_f64, -1_f64] {
                let b = Batch::new(&c, &kit, "Row");
                b.boxes.replace(Some(vec![]));
                draw(&b, thing, d, 0., s, 1., false);
                let boxes = b.boxes.take().unwrap_or_default();
                let mut row: Vec<&BoxCall> = boxes.iter().filter(|q| near(q.w, 0.78) && near(q.h, 1.84) && near(q.l, 1.14)).collect();
                row.sort_by(|p, q| (p.d * s).total_cmp(&(q.d * s)));
                let kind = |body: &&BoxCall| {
                    let part = |[l, h]: [f64; 2]| boxes.iter().any(|q| js::abs(q.d - body.d) < 0.57 && near(q.l, l) && near(q.h, h));
                    FRONTS.iter().find(|(_, size)| part(*size)).map_or("none", |(name, _)| *name)
                };
                let found: Vec<&str> = row.iter().map(kind).collect();
                assert_eq!(found, kinds, "{line} {stop} at the wall of {s:+}");
                let half = thing.half();
                assert!(row.iter().all(|q| js::abs(q.d - d) + 0.57 <= half), "{line} {stop} is wider than its place");
                assert!(row.windows(2).all(|p| js::abs(p[1].d - p[0].d) >= 1.14), "{line} {stop}: one in another");
                let middle = row.iter().map(|q| q.d - d).sum::<f64>() / row.len() as f64;
                assert!(js::abs(middle) < 0.001, "{line} {stop} is {middle:.2} m beside its place");
            }
        }
    }
}

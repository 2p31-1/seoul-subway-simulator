//! The fourth survey of the Korail platforms: stations of the lines around
//! Seoul that had no row yet. Only what a photograph shows on the platform is
//! here. Distances from the stairs are estimates, taken where a bench, a
//! waiting room or a row of machines leaves 1.5 m free in front.

use super::Fit;
use super::machines::SNACK;
use super::more::STORE;

pub fn fit(line: &str, stop: &str) -> Option<Fit> {
    let none = Fit::default();
    Some(match (line, stop) {
        // The far post, since a seat stands close to the nearer ones (47567).
        ("K1", "134") => Fit { baskets: &[-43.], ..none },
        ("K1", "P143") => Fit { cameras: true, ..none },
        ("K1", "P156") => Fit { cameras: true, ..none },
        ("Kc", "K110") => Fit { baskets: &[33.], ..none },
        ("Kc", "K116") => Fit { cameras: true, ..none },
        ("Kc", "K338") => Fit { stops: &[33.], ..none },
        ("Kc", "P314") => Fit { cameras: true, ..none },
        ("Kd", "K248") => Fit { cameras: true, ..none },
        ("Kd", "K249") => Fit { cameras: true, ..none },
        ("Kd", "K266") => Fit { phones: &[33.], ..none },
        // An extinguisher and a basket were seen too (4773, 7053). The stone
        // foot of the columns leaves no room for them on the floor.
        ("Kf", "P122") => Fit { phones: &[33.], cameras: true, ..none },
        // The platforms are those of Line 1, so this is the row of P149.
        ("K4", "443") => Fit { phones: &[-33.], double: true, baskets: &[33.], cameras: true, ..none },
        ("K4", "445") => Fit { phones: &[33.], baskets: &[-43.], ..none },
        // The waiting room is on the other side of the stairs.
        ("Kh", "K417") => Fit { phones: &[33.], ..none },
        ("Kh", "K418") => Fit { phones: &[33.], double: true, cameras: true, ..none },
        ("Kh", "K415") => Fit { cameras: true, ..none },
        ("Kh", "K419") => Fit { cameras: true, ..none },
        _ => return None,
    })
}
/// The row of Geumjeong is again that of P149.
pub fn vending(line: &str, stop: &str) -> Option<&'static [u32]> {
    const COFFEE: u32 = 0x3b4044;
    const PALE: u32 = 0xe4e6e4;
    const GREY: u32 = 0xb4b8bb;
    const CREAM: u32 = 0xe8dfa6;
    Some(match (line, stop) {
        // Pictures of cups by day (36618): lit at night is an estimate.
        ("K1", "134") => &[GREY, super::lamps::CUPS | GREY],
        ("K1", "P142") => &[COFFEE, GREY, GREY],
        ("K1", "P143") => &[PALE, PALE],
        ("K1", "P164") => &[STORE | GREY, GREY],
        ("Kc", "P313") => &[SNACK | PALE, STORE | CREAM, STORE | CREAM],
        ("Kc", "P314") => &[STORE | CREAM, GREY],
        ("K3", "314") => &[STORE | CREAM, GREY, GREY],
        ("K3", "316") => &[GREY, STORE | CREAM],
        ("K4", "443") => &[PALE],
        _ => return None,
    })
}
/// Baskets against the wall: Daegok (#28611, #28925) and Wondang (#33224).
pub fn walled(line: &str, stop: &str) -> bool {
    matches!((line, stop), ("K3", "314" | "316"))
}

#[cfg(test)]
mod tests {
    use super::super::{PLACED, clear};
    use super::{fit, vending, walled};
    use crate::course::Course;
    use crate::material::Surfaces;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::collections::BTreeSet;
    use std::sync::Arc;

    /// What the tables here say stands in both directions. Whether there is
    /// room for it is a matter of clear.rs.
    #[test]
    fn the_fourth_survey_is_drawn() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        // The app has the trees before any station (`Grounds::new`).
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let (mut wrong, mut seen) = (vec![], BTreeSet::new());
        for line in ["K1", "K1S", "Kc", "KcS", "KcD", "Kd", "Kf", "K3", "K4", "Kh"] {
            let key = if line.starts_with("Kc") { "Kc" } else if line == "K1S" { "K1" } else { line };
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                for st in &c.stations {
                    let code = st.stop.code.as_str();
                    let (row, sold, wall) = (fit(key, code), vending(key, code), walled(line, code));
                    if row.is_none() && sold.is_none() && !wall {
                        continue;
                    }
                    seen.insert((key, code.to_owned()));
                    let row = row.unwrap_or_default();
                    PLACED.with_borrow_mut(Vec::clear);
                    drop(clear::drawn());
                    drop(Station::new(&c, &kit, st, &net));
                    // Without the platforms of the line beside it, which PLACED has too.
                    let model = clear::drawn().unwrap();
                    for (name, want) in [
                        ("phone", row.phones.len()),
                        ("stop", row.stops.len()),
                        ("basket", row.baskets.len() + usize::from(wall)),
                        ("camera", usize::from(row.cameras)),
                        ("vending", usize::from(sold.is_some())),
                    ] {
                        let each = model.each(name);
                        if each.iter().any(|&n| n < want) {
                            wrong.push(format!("{line} {dir:+} {code} {name}: {each:?} of {want} on each platform"));
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        // No row is for a station that no train of these lines calls at.
        assert_eq!(seen.len(), 22, "{seen:?}");
    }
}

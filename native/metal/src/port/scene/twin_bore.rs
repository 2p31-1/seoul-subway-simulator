//! src/scene/twin-bore.ts
//!
//! Stretches where one vaulted bore holds both roads. Elsewhere the tunnel is
//! a box with a row of piers. Only the order of the sections is taken from the
//! front views; the lengths of the boxes are estimates.
use super::incheon2_track::slab_line;
use crate::course::Course;
use crate::js;
use crate::lines::smoothstep;
use crate::material::WEB_LOOK;

/// Incheon Line 2, both directions (linked from
/// docs/seoul-elevated-platforms.md): a horseshoe bore between the stations, a
/// box around the platforms, behind the portals and on the whole of the
/// stretches listed here.
const BOXED: [&str; 4] = ["I208", "I211", "I225", "I226"];
const THROAT: f64 = 34.;
const MOUTH: f64 = 160.;
/// Seohae Line, Ministry of Land front view, Sosa to Wonsi (Ym81vVETkzY). The
/// vault begins at the south end of some platforms; a box follows others.
/// South of Siheung City Hall and before Wonsi the box is seen to go on.
const VAULT_AT_ONCE: [&str; 4] = ["S16", "S19", "S24", "S27"];
/// Its crown stands higher than the floor of the ticket hall, which reaches some
/// 35 m beyond the platform. The box goes on below that floor.
const PAST_HALL: f64 = 40.;
const LONG: f64 = 120.;
const USUAL: f64 = 60.;
/// Upstairs the ticket halls reach 61.6 m from the middle of the platforms, over
/// the first metres of a vault that begins at once. Its crown would stand
/// through their floor, so up to `HALL` it is as low as the box and then rises
/// to its full height. That the real vault dips is not known; both are estimates.
const HALL: f64 = 64.;
const EASE: f64 = 14.;
/// What is left of the rise of the vault: a crown at 5.86 m instead of 6.59 m.
pub const LOW: f64 = 0.82;

struct Spans(Vec<[f64; 2]>);
pub fn twin_bores(c: &Course) -> &[[f64; 2]] {
    &c.memo.peek(|| Spans(find(c))).0
}
fn find(c: &Course) -> Vec<[f64; 2]> {
    let seohae = c.line.code == "Ki";
    let mut list = vec![];
    if !slab_line(c) && !seohae {
        return list;
    }
    for w in c.stations.windows(2) {
        let (p, q) = (&w[0], &w[1]);
        let (from, to) = (&*p.stop.code, &*q.stop.code);
        let (north, south) = if from < to { (from, to) } else { (to, from) };
        if if seohae { north < "S16" } else { BOXED.contains(&north) } {
            continue;
        }
        let below = if VAULT_AT_ONCE.contains(&north) { PAST_HALL } else { LONG };
        let above = if south == "S28" { LONG } else { USUAL };
        let (first, last) = if !seohae {
            (THROAT, THROAT)
        } else if from == north {
            (below, above)
        } else {
            (above, below)
        };
        let mut a = p.d + p.half + first;
        let mut z = q.d - q.half - last;
        // Zones hold the open and covered stretches in turn.
        let zones = &c.track.zones;
        let open = zones.iter().enumerate().filter(|&(k, v)| v[0] > p.d && v[0] < q.d && (k == 0 || zones[k - 1][1] != v[1]));
        let mut mixed = false;
        for (_, &[d, covered, _]) in open {
            mixed = true;
            if covered != 0. {
                a = js::max(a, d + MOUTH);
            } else {
                z = js::min(z, d - MOUTH);
            }
        }
        if seohae && mixed {
            continue;
        }
        if z - a > 60. && c.tunnel(a) && c.tunnel(z) && c.tunnel((a + z) / 2.) {
            list.push([a, z]);
        }
    }
    list
}
pub fn in_twin_bore(c: &Course, d: f64) -> bool {
    twin_bores(c).iter().any(|&[a, z]| d >= a && d < z)
}
/// How much of its rise the vault has at `d`.
pub fn vault_rise(c: &Course, d: f64) -> f64 {
    if WEB_LOOK || !in_twin_bore(c, d) {
        return 1.;
    }
    let off = js::min_of(c.stations.iter().map(|s| js::abs(d - s.d)));
    LOW + (1. - LOW) * smoothstep(HALL, HALL + EASE, off)
}
/// Where the crown begins and ends to rise.
pub fn easings(c: &Course) -> Vec<f64> {
    if WEB_LOOK {
        return vec![];
    }
    let around = c.stations.iter().flat_map(|s| [-HALL - EASE, -HALL, HALL, HALL + EASE].map(|by| s.d + by));
    around.filter(|&d| in_twin_bore(c, d)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::concourse::{along_hall, station_hall};
    use crate::scene::props::BARE;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;

    /// The crown stays below the floor of a ticket hall, and it has its full height
    /// long before the next station. At Sosa, Sincheon, Dalmi and Siu the box goes on
    /// under the hall and the vault begins right past it, so none lies under a hall.
    #[test]
    fn no_vault_comes_up_through_a_ticket_hall() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        for (line, want) in [("Ki", 4), ("Kb", 0)] {
            for dir in [1_f64, -1_f64] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let (mut met, mut past) = (0, 0);
                for st in c.stations.iter().filter(|s| !s.absent) {
                    BARE.set(true);
                    drop(Station::new(&c, &kit, st, &net));
                    BARE.set(false);
                    let Some(hall) = station_hall(&c, st).filter(|h| !h.under) else { continue };
                    let over = (-140..=140).map(|by| st.d + by as f64).filter(|&d| along_hall(&c, st, d) && in_twin_bore(&c, d));
                    let crowns: Vec<f64> = over.map(|d| 2.54 + 4.05 * vault_rise(&c, d)).collect();
                    met += usize::from(!crowns.is_empty());
                    // Whether a vault begins where the box under this hall ends.
                    let begins = |end: f64| js::abs(js::abs(end - st.d) - st.half - PAST_HALL) < 0.5;
                    past += usize::from(twin_bores(&c).iter().flatten().any(|&end| begins(end)));
                    let high = js::max_of(crowns);
                    assert!(high < hall.y - 0.3, "{line} {dir:+} {}: {high:.2}, {:.2}", st.stop.name, hall.y);
                }
                assert!(dir < 0. || (met, past) == (0, want), "{line}: {met} under a hall, {past} right past one");
                for &[a, z] in twin_bores(&c) {
                    assert_eq!(vault_rise(&c, (a + z) / 2.), 1.);
                    // The collars come in two heights and nothing between them.
                    assert!([a, z - 0.01].iter().all(|&d| [LOW, 1.].contains(&vault_rise(&c, d))), "{line} {dir:+} {a:.0}~{z:.0}");
                }
            }
        }
    }
}

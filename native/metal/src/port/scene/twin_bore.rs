//! src/scene/twin-bore.ts
//!
//! Stretches where one vaulted bore holds both roads. Elsewhere the tunnel is
//! a box with a row of piers. Only the order of the sections is taken from the
//! front views; the lengths of the boxes are estimates.
use super::incheon2_track::slab_line;
use crate::course::Course;
use crate::js;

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

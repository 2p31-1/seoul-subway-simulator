//! A narrow pale strip of concrete where the ballast ends, in place of the plain
//! drain on the side without the cable trough. Seen on the banks between Omokcheon
//! and Sari (9Ea7jFvnkZQ 18-33, 57, 66 and 84 s) and beside the track to Banwol
//! before the tunnel past Sangnoksu (w82nya1_t0c 0, 3 and 18-30 s). About 0.2 to
//! 0.3 m wide by the gauge of the rails; the height is an estimate.
use super::*;
use crate::course::Course;
use crate::material::WEB_LOOK;
use crate::scene::geometry::{P, Sweep};
use crate::scene::open_concrete::cement;
use crate::scene::turnout::Axis;
use crate::scene::way::gap_at;

/// From the outermost track to the middle. The outer edge is that of the drain, which
/// `carried` has found the shoulder to reach under.
const LINE: f64 = 2.79;
const HALF: f64 = 0.12;
const FOOT: f64 = -0.52;
const TOP: f64 = -0.27;
/// Metres from Sangnoksu to the tunnel towards Banwol.
const TUNNEL: f64 = 640.;

/// The right of someone who looks along the down direction.
pub(super) fn right(c: &Course, d: f64, side: f64) -> bool {
    side * c.layout_sign(d) * c.dir > 0.
}
fn seen(c: &Course, d: f64, side: f64, outer: Axis) -> bool {
    match &*c.line.code {
        "Kd" => {
            let at = c.before(d);
            let next = c.stations.get(at.index + 1).unwrap_or(at);
            at.index != next.index && [at, next].iter().all(|s| matches!(&*s.stop.code, "K247" | "K248" | "K249" | "K250"))
        }
        "K4" => {
            let own = side * js::max(0., side * gap_at(c, d));
            // Beside the refuge track the strip lies between the tracks (`clipped.rs`).
            c.stations.iter().any(|s| s.stop.code == "448" && (0. ..TUNNEL).contains(&((s.d - d) * c.dir)))
                && right(c, d, side)
                && js::abs(outer(d) - own) < 0.1
        }
        _ => false,
    }
}
/// The strip on one `side` between `a` and `z`. False where the drain stays.
pub(crate) fn pale_kerb(b: &Batch, a: f64, z: f64, side: f64, outer: Axis) -> bool {
    if WEB_LOOK || !seen(&b.course, (a + z) / 2., side, outer) {
        return false;
    }
    lay(b, a, z, &|d| outer(d) + side * LINE);
    true
}
/// The strip at `d`: to the right of the course, and its lowest and highest point above the rail.
#[cfg(test)]
pub(crate) fn strip_at(c: &Course, d: f64, side: f64) -> Option<(f64, [f64; 2])> {
    let outer = |d: f64| crate::scene::way::outer_axis(c, d, side);
    let x = outer(d) + side * LINE;
    // `way.rs` ends it at a side track of the map.
    (seen(c, d, side, &outer) && !crate::scene::off_tracks::on_siding(c, d, x)).then_some((x, [FOOT, TOP]))
}
pub(super) fn lay(b: &Batch, a: f64, z: f64, line: Axis) {
    let ring = [P(-HALF, FOOT), P(-HALF, TOP), P(HALF, TOP), P(HALF, FOOT)];
    b.sweep_with(cement(b), a, z, &ring, 0xe6e4dc, 1., 2., Sweep { shift: Some(line), back: b.back(), ..Sweep::default() });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::rail_ground::{AIR, carried, rail_decks, shoulder_level};
    use crate::scene::rail_signals::places::rails;
    use crate::scene::way::outer_axis;
    use crate::scene::yard_joins::join_openings;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// The strip lies on the shoulder, below the rails and clear of the trains, over
    /// the same length for both directions. Line 4 has it on one side only.
    #[test]
    fn the_strip_lies_on_the_shoulder() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for (line, least) in [("Kd", 2000), ("K4", 50)] {
            let found = [1., -1.].map(|dir| {
                let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let mut sides = [0_i32, 0];
                for d in js::upto(0., c.length, 5.) {
                    if c.tunnel(d) || rail_decks(&c).iter().any(|s| d > s.a - 3. && d < s.z + 3.) {
                        continue;
                    }
                    for side in [-1., 1.] {
                        let outer = |d: f64| outer_axis(&c, d, side);
                        // As in `way.rs`.
                        if !seen(&c, d, side, &outer) || !join_openings(&c, d - 1., d + 1., side).is_empty() {
                            continue;
                        }
                        if carried(&c, d - 1., d + 1., side, &outer, 2.69 + 0.22, -0.42).is_empty() {
                            continue;
                        }
                        let level = shoulder_level(&c, d - 0.1, d + 0.1, side, &outer, LINE + HALF);
                        assert!(FOOT < level + AIR && level < TOP && TOP < 0., "{line} {d}: {level}");
                        let x = outer(d) + side * LINE;
                        let near = rails(&c, d).into_iter().map(|axis| (axis - x).abs() - HALF).fold(f64::INFINITY, f64::min);
                        assert!(near > 2.35, "{line} {dir} {side} {d}: {near}");
                        sides[usize::from(right(&c, d, side))] += 5;
                    }
                }
                println!("{line} {dir}: {sides:?} m on the left and right");
                sides
            });
            let [there, back] = found;
            assert!(there[1] > least && (0..2).all(|i| (there[i] - back[i]).abs() < 100), "{line}: {there:?} {back:?}");
            assert!(line != "K4" || there[0] == 0 && back[0] == 0, "{there:?} {back:?}");
        }
    }
}

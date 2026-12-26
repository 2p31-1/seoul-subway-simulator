//! Where two lines run beside each other with no fence between them. Each of them would put
//! its own wire fence there, 4 m from its outer track. Photographs show grass or ballast only:
//! 60771 and 60772 east of Cheongnyangni, 3239 and 42307 where Line 1 leaves the Jungang Line
//! at Hoegi, 60758, 60754 and 41774 on both sides of Sangbong. Neunggok has a green fence there
//! (25432) and is not in the table. How far each stretch goes is an estimate.
use super::stations::neighbour::neighbour_roads;
use super::way::{FENCE, outer_axis};
use crate::course::Course;
use crate::js;
use crate::material::WEB_LOOK;

/// The lines, a station, and metres past it in the order of the stops of these lines.
const ROWS: &[(&[&str], &str, [f64; 2])] = &[
    (&["Kc", "Kf"], "청량리", [0., 520.]),
    (&["K1"], "회기", [-420., 0.]),
    (&["Kc"], "회기", [0., 300.]),
    (&["Kc", "Kf", "KfG"], "상봉", [-260., 200.]),
];
/// A track farther beyond the fence has other land before it.
const ACROSS: f64 = 45.;
/// A track this far above or below lies on a structure of its own.
const LEVEL: f64 = 4.;
const STEP: f64 = 2.;

/// The part of `a` to `z` on one side where no fence stands before the tracks of another line.
pub(super) fn bare(c: &Course, a: f64, z: f64, side: f64) -> Option<[f64; 2]> {
    if WEB_LOOK || !c.line.shared {
        return None;
    }
    let rows = ROWS.iter().filter(|row| row.0.contains(&&*c.line.code));
    let spans = rows.filter_map(|&(_, name, [from, to])| {
        let d = c.stations.iter().find(|s| s.stop.name == name)?.d;
        let (p, q) = (d + c.dir * from, d + c.dir * to);
        let (p, q) = (js::max(a, js::min(p, q)), js::min(z, js::max(p, q)));
        (q - p > 0.1).then_some([p, q])
    });
    spans.filter_map(|[p, q]| beside(c, p, q, side)).reduce(|u, v| [js::min(u[0], v[0]), js::max(u[1], v[1])])
}
fn beside(c: &Course, a: f64, z: f64, side: f64) -> Option<[f64; 2]> {
    let roads = neighbour_roads(c, a, z);
    let other = |d: f64| {
        let line = outer_axis(c, d, side) + side * FENCE;
        let beyond = |x: f64| (0. ..ACROSS).contains(&((x - line) * side));
        roads.iter().any(|r| d >= r.a && d <= r.z && beyond(r.axis(c, d)) && js::abs(r.rise(c, d)) < LEVEL)
    };
    let n = js::ceil((z - a) / STEP);
    let cell = |i: f64| [a + (z - a) * i / n, a + (z - a) * (i + 1.) / n];
    let open: Vec<[f64; 2]> = js::range(0., n).map(cell).filter(|[u, v]| other((u + v) / 2.)).collect();
    Some([open.first()?[0], open.last()?[1]])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::cut_ends::wire;
    use crate::seoul::city;
    use crate::seoul::map::on;
    use crate::seoul::network::{Database, make_departure};

    /// Every row finds the other line on one side, in both directions, and the fence between
    /// the two is gone there. On the way from Neunggok to Daegok it stays.
    #[test]
    fn no_fence_stands_between_two_lines_where_none_was_seen() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong = vec![];
        for dir in [1., -1.] {
            let course = |line: &str| {
                let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = make_departure(&data, line, start, dir, None, None, true);
                Course::new(&plan.line, dir, &tracks)
            };
            for (lines, name, [from, to]) in ROWS {
                for line in lines.iter().filter(|line| on(line)) {
                    let c = course(line);
                    let st = c.stations.iter().find(|s| s.stop.name == *name).map(|s| s.d);
                    let Some(st) = st else { continue };
                    let ends = [st + dir * from, st + dir * to];
                    let (first, last) = (js::max(0., js::min(ends[0], ends[1])), js::min(c.length, js::max(ends[0], ends[1])));
                    let mut open = 0.;
                    for a in js::upto(js::floor(first / 60.) * 60., last, 60.) {
                        for side in [-1., 1.] {
                            let Some([p, q]) = bare(&c, a, js::min(c.length, a + 60.), side) else { continue };
                            open += q - p;
                            let x0 = |d: f64| outer_axis(&c, d, side);
                            for (u, v) in wire(&c, a, js::min(c.length, a + 60.), side, &x0) {
                                if u < q - 0.01 && v > p + 0.01 {
                                    wrong.push(format!("{line} {dir:+} {name}: a fence from {u:.0} to {v:.0} m"));
                                }
                            }
                        }
                    }
                    println!("{line} {dir:+} {name}: {open:.0} m without a fence");
                    if open < 20. {
                        wrong.push(format!("{line} {dir:+} {name}: the other line is not found"));
                    }
                }
            }
            let c = course("Kc");
            let st = c.stations.iter().find(|s| s.stop.name == "능곡").unwrap().d;
            assert!([-1., 1.].iter().all(|side| bare(&c, st - 300., st + 300., *side).is_none()), "Neunggok keeps its fence");
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}

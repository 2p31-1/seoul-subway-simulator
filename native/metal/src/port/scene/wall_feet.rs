//! What closes the foot of the walls that are surveyed bay by bay (`acoustic_wall.rs`). The
//! others have a plinth with a ledge of their own (`verge.rs`).
use super::catenary::supports;
use super::geometry::{Batch, P, Sweep};
use super::rail_ground::rail_decks;
use super::turnout::Axis;
use crate::js;
use crate::material::{Mat, WEB_LOOK};

/// Level of the ledge, as at the other walls.
const LEDGE: f64 = -0.51;
/// Half the length of the foot of a mast with some room. It reaches out to 2.77 m from the track.
const SHOE: f64 = 0.43;

/// On a viaduct the slab ends before the wall. This carries it on to the face.
pub(super) fn ledge(b: &Batch, [a, z]: [f64; 2], side: f64, offset: f64, foot: f64, x: Axis) {
    if WEB_LOOK || offset >= 5. {
        return;
    }
    let mut decks: Vec<[f64; 2]> = rail_decks(&b.course).iter().map(|p| [js::max(a, p.a), js::min(z, p.z)]).collect();
    decks.sort_by(|p, q| p[0].total_cmp(&q[0]));
    let mut from = a;
    for [u, v] in decks {
        let u = js::max(u, from);
        if v - u < 0.05 {
            continue;
        }
        from = v;
        let lay = |a: f64, z: f64, inner: f64| {
            if z - a < 0.01 {
                return;
            }
            // Up to the sheets where they begin higher.
            let line =
                [P(-side * js::max(0.11, offset - inner), LEDGE), P(-side * 0.1, LEDGE), P(-side * 0.1, js::max(LEDGE + 0.01, foot))];
            b.sweep_with(Mat::CEMENT, a, z, &line, 0x96948b, 2., 2., Sweep { shift: Some(x), ..Sweep::default() });
        };
        // It ends before the foot of a mast, which stands on the edge of the slab.
        let mut on = u;
        supports(u - SHOE, v + SHOE, |d, _| {
            let (p, q) = (js::max(on, d - SHOE), js::min(v, d + SHOE));
            lay(on, p, 2.6);
            lay(p, q, 2.8);
            on = q;
        });
        lay(on, v, 2.6);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Course;
    use crate::material::Surfaces;
    use crate::model::Shape;
    use crate::scene::acoustic_wall::look_of;
    use crate::scene::verge::{Barrier, barrier, barriers, stands_at};
    use crate::scene::way::outer_axis;
    use crate::scene::wayside::cross_section;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use crate::seoul::noise::SECTIONS;
    use std::sync::Arc;

    fn courses(data: &Arc<Database>, line: &str) -> [Arc<Course>; 2] {
        [1.0_f64, -1.0_f64].map(|dir| {
            let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(data, line, start, dir, None, None);
            Arc::new(Course::new(&plan.line, dir, &tracks))
        })
    }
    /// Offset from the outer track and level above the rail of what is drawn of a run.
    fn drawn(c: &Arc<Course>, run: &Barrier, side: f64, [a, z]: [f64; 2]) -> Vec<[f64; 2]> {
        let b = Batch::new(c, &Surfaces::open(), "");
        barrier(&b, &Barrier { a, z, ..*run }, side, &|d| outer_axis(c, d, side), None);
        let mut out: Vec<[f64; 2]> = vec![];
        for draw in b.finish().draws.iter().filter(|r| r.instances.is_empty()) {
            let Shape::Standard(g) = &draw.shape else { continue };
            for v in &g.vertices {
                let [x, y, w] = v.position.map(f64::from);
                let (d, off) = cross_section(c, x, w, (a + z) / 2.0_f64);
                out.push([(off - outer_axis(c, d, side)) * side, y - c.frame(d).y]);
            }
        }
        out
    }

    /// Two sections of one name would give a wall the drawing of the other.
    #[test]
    fn every_style_has_one_section() {
        let mut wrong: Vec<String> = vec![];
        for (i, (name, _)) in SECTIONS.iter().enumerate() {
            if SECTIONS.iter().take(i).any(|s| s.0 == *name) {
                wrong.push(format!("{name} twice"));
            }
        }
        // The milky panes before Wanggil are drawn from their section.
        if look_of("skyGlass").is_some() {
            wrong.push("skyGlass has the look of another wall".into());
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for c in courses(&data, "Kb") {
            let many = barriers(&c, 0.0_f64, c.length).iter().filter(|r| r.style == "skyGlass").count();
            if many == 0 {
                wrong.push(format!("{:+}: no wall before Wanggil", c.dir));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Walls beyond the shoulder go down into the slope of the bank.
    #[test]
    fn walls_beyond_the_shoulder_reach_the_slope() {
        // Only the app has them.
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for (line, style) in [("K4", "hillWall"), ("Kd", "hillWall"), ("K1S", "patchTall"), ("K1D", "patchTall")] {
            for c in courses(&data, line) {
                let runs: Vec<Barrier> = barriers(&c, 0.0_f64, c.length).into_iter().filter(|r| r.style == style).collect();
                if runs.is_empty() {
                    wrong.push(format!("{line} {:+}: no {style}", c.dir));
                }
                for run in runs {
                    let mid: f64 = (run.first + run.last) / 2.0_f64;
                    let low: f64 =
                        drawn(&c, &run, run.side, [mid - 6.0_f64, mid + 6.0_f64]).iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
                    println!("{line} {:+} {style} at {mid:.0}: {low:.2}", c.dir);
                    if low > -2.7_f64 {
                        wrong.push(format!("{line} {:+} {style} at {mid:.0}: {low:.2}", c.dir));
                    }
                    // The tests of the roads are told no less than that.
                    let told: f64 = stands_at(&c, &run, run.side, mid).1[0];
                    if told > low + 0.3_f64 {
                        wrong.push(format!("{line} {:+} {style} at {mid:.0}: drawn to {low:.2}, told {told:.2}", c.dir));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The ledge at Onyangoncheon keeps off the feet of the masts and is whole between them.
    #[test]
    fn a_ledge_ends_before_the_feet_of_the_masts() {
        // Only the app has it.
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for c in courses(&data, "K1S") {
            let mut seen: usize = 0;
            for run in barriers(&c, 0.0_f64, c.length).into_iter().filter(|r| r.style == "blueFold") {
                for deck in rail_decks(&c).iter() {
                    let (from, to) = (js::max(run.first, deck.a) + 1.0_f64, js::min(run.last, deck.z) - 1.0_f64);
                    supports(from, to, |d, _| {
                        for side in [-1.0_f64, 1.0_f64].into_iter().filter(|s| run.side == 0.0_f64 || run.side == *s) {
                            seen += 1;
                            // The nearest of the ledge to the track.
                            let edge = |a: f64, z: f64| -> f64 {
                                let level = |p: &[f64; 2]| (p[1] + 0.51_f64).abs() < 0.05_f64;
                                drawn(&c, &run, side, [a, z]).into_iter().filter(level).map(|p| p[0]).fold(f64::INFINITY, f64::min)
                            };
                            let (at, past) = (edge(d - 0.4_f64, d + 0.4_f64), edge(d + 0.5_f64, d + 0.9_f64));
                            if at < 2.79_f64 {
                                wrong.push(format!("{:+} mast at {d:.0}, side {side}: {at:.2}", c.dir));
                            }
                            if (past - 2.6_f64).abs() > 0.02_f64 {
                                wrong.push(format!("{:+} past the mast at {d:.0}, side {side}: {past:.2}", c.dir));
                            }
                        }
                    });
                }
            }
            if seen == 0 {
                wrong.push(format!("{:+}: no mast beside the wall", c.dir));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// No slit is left between the slab of a viaduct and a wall outside of it.
    #[test]
    fn a_ledge_joins_the_wall_to_the_slab() {
        // Only the app has them.
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for (line, style) in [("K1S", "blueFold"), ("K4", "darkRib"), ("Kd", "darkRib")] {
            for c in courses(&data, line) {
                let mut seen: usize = 0;
                for run in barriers(&c, 0.0_f64, c.length).into_iter().filter(|r| r.style == style) {
                    for deck in rail_decks(&c).iter() {
                        let (from, to) = (js::max(run.first, deck.a), js::min(run.last, deck.z));
                        if to - from < 30.0_f64 {
                            continue;
                        }
                        let mid: f64 = (from + to) / 2.0_f64;
                        for side in [-1.0_f64, 1.0_f64].into_iter().filter(|s| run.side == 0.0_f64 || run.side == *s) {
                            seen += 1;
                            let near = |p: &&[f64; 2]| (p[1] + 0.51_f64).abs() < 0.1_f64 && p[0] < 2.75_f64;
                            if drawn(&c, &run, side, [mid - 6.0_f64, mid + 6.0_f64]).iter().filter(near).count() == 0 {
                                wrong.push(format!("{line} {:+} {style} at {mid:.0}, side {side}: a slit", c.dir));
                            }
                        }
                    }
                }
                if seen == 0 {
                    wrong.push(format!("{line} {:+}: no {style} on a viaduct", c.dir));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}

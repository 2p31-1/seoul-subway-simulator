//! Where the retaining walls of `way.rs`, 2.83 m from the outer tracks, do not stand although
//! the land lies higher than the rails there. Between two stations that land is a straight
//! line, so it can run far above the real one. The walls, the terrain and the things beside
//! the track all ask `own_sides`: a row here is enough for all of them.
use super::road_rail::{level_openings, opened};
use crate::course::Course;
use crate::js;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sides {
    /// The bank or level ground goes on beside the track. The terrain is lowered under it.
    Open,
    /// Walls of another kind hold the land up. It begins this far from the outer tracks,
    /// inside of them.
    Walls(f64),
}
struct Row {
    lines: &'static [&'static str],
    /// Two stops, and how many metres from the first towards the second it begins and ends.
    /// It ends at the second stop at the latest. The same for trains of both directions.
    from: &'static str,
    to: &'static str,
    metres: [f64; 2],
    sides: Sides,
}
const ROWS: &[Row] = &[
    // The walls of `gyeongui.rs`, whose foot is 5.65 m from the track and whose coping reaches
    // from 5.97 to 6.6 m. They end 600 m before the crossing at Baengma.
    Row { lines: &["Kc", "KcS", "Ki"], from: "풍산", to: "백마", metres: [0., 797.], sides: Sides::Walls(6.55) },
    // From there to the platforms the photographs show wire fences and no wall (24271, 27186,
    // 41253-41255, 42716, 46462).
    Row { lines: &["Kc", "KcS", "Ki"], from: "풍산", to: "백마", metres: [797., f64::INFINITY], sides: Sides::Open },
];
/// Half a piece of the walls in `way.rs`, which asks in the middle of it, and a little more.
const PIECE: f64 = 2.5;

struct Spans(Vec<(f64, f64, Sides)>);
fn spans(c: &Course) -> &Spans {
    c.memo.peek(|| {
        let crossings = level_openings(c).into_iter().map(|[d, half]| (d - half - PIECE, d + half + PIECE, Sides::Open));
        let rows = ROWS.iter().filter(|r| r.lines.contains(&&*c.line.code)).filter_map(|r| span(c, r));
        Spans(crossings.chain(rows).collect())
    })
}
fn span(c: &Course, r: &Row) -> Option<(f64, f64, Sides)> {
    let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).map(|s| s.d);
    let (from, to) = (at(r.from)?, at(r.to)?);
    let [a, z] = r.metres.map(|m| from + js::sign(to - from) * js::min(m, js::abs(to - from)));
    Some((js::min(a, z), js::max(a, z), r.sides))
}
/// What stands beside the track at `d` in place of those walls. None where they may stand,
/// and everywhere where the port is compared with the web.
pub fn own_sides(c: &Course, d: f64) -> Option<Sides> {
    if !opened() {
        return None;
    }
    spans(c).0.iter().find(|s| d >= s.0 && d < s.1).map(|s| s.2)
}

/// Triangles of the long concrete boxes, which are drawn as instances: walls and copings, but
/// no posts and no feet of masts.
#[cfg(test)]
pub(super) fn long_boxes(models: &[crate::model::Model]) -> Vec<[[f64; 3]; 3]> {
    use crate::material::Mat;
    use crate::model::Shape;
    const LONG: f64 = 2.;
    let mut out = vec![];
    for draw in models.iter().flat_map(|m| &m.draws).filter(|d| [Mat::CEMENT, Mat::COLUMN].contains(&d.material)) {
        let Shape::Standard(shape) = &draw.shape else { continue };
        for i in &draw.instances {
            let turn = |v: &crate::geom::Vertex| {
                let p = *v.p().apply_matrix4(i.matrix());
                [p.x, p.y, p.z]
            };
            let points: Vec<[f64; 3]> = shape.vertices.iter().map(turn).collect();
            let wide = |k: usize| {
                let all = || points.iter().map(|p| p[k]);
                all().fold(f64::NEG_INFINITY, js::max) - all().fold(f64::INFINITY, js::min)
            };
            if js::hypot(&[wide(0), wide(2)]) >= LONG {
                out.extend(shape.indices.chunks_exact(3).map(|f| [0, 1, 2].map(|k| points[f[k] as usize])));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::WEB_LOOK;
    use crate::scene::clearance::Clearance;
    use crate::scene::gyeongui::{CUT_FACE, cutting_end, gyeongui_margin};
    use crate::scene::land::Surface;
    use crate::scene::seoul_land::{LandData, SeoulLand};
    use crate::scene::way::outer_axis;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    fn courses(data: &Arc<Database>, line: &str) -> [Arc<Course>; 2] {
        [1.0_f64, -1.0_f64].map(|dir| {
            let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(data, line, start, dir, None, None);
            Arc::new(Course::new(&plan.line, dir, &tracks))
        })
    }

    /// Every row finds its stops on all of its lines, and the first two meet where the walls
    /// of the cutting end.
    #[test]
    fn rows_lie_on_their_lines() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for row in ROWS {
            for line in row.lines {
                for c in courses(&data, line) {
                    let (a, z, _) = span(&c, row).unwrap_or_else(|| panic!("{line} {:?} {:?}", row.from, row.to));
                    assert!(z - a > 1.0_f64 && a >= 0.0_f64 && z <= c.length, "{line} {a} {z}");
                }
            }
        }
        if WEB_LOOK {
            return;
        }
        // Half of the steps in which the terrain is cut.
        const NEAR: f64 = 12.0_f64;
        for line in ["Kc", "KcS"] {
            for c in courses(&data, line) {
                let end: f64 = cutting_end(&c).unwrap();
                let mut cut: usize = 0;
                for d in js::through(0.0_f64, c.length, 4.0_f64) {
                    let walls = [-1.0_f64, 1.0_f64].iter().any(|side| gyeongui_margin(&c, d, *side).is_some_and(|m| m.kind == "cut"));
                    if walls && (d - end).abs() > NEAR {
                        cut += 1;
                        assert!(matches!(own_sides(&c, d), Some(Sides::Walls(_))), "{line} {:+} {d}", c.dir);
                    }
                }
                assert!(cut > 100, "{line} {cut}");
                for past in [NEAR, 300.0_f64, 600.0_f64, 900.0_f64] {
                    assert_eq!(own_sides(&c, end + c.dir * past), Some(Sides::Open), "{line} {:+} {past}", c.dir);
                }
            }
        }
    }

    /// Without those walls no land comes up onto the tracks, nor onto a road that crosses them,
    /// nor before the walls that stand there instead.
    #[test]
    fn no_land_rises_beside_the_track() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let maps = LandData::load().unwrap();
        let mut wrong: Vec<String> = vec![];
        let mut lines: Vec<&str> = ROWS.iter().flat_map(|r| r.lines.iter().copied()).collect();
        lines.sort_unstable();
        lines.dedup();
        for line in lines {
            for c in courses(&data, line) {
                let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
                let mut most = f64::NEG_INFINITY;
                for (a, z, sides) in ROWS.iter().filter(|r| r.lines.contains(&line)).filter_map(|r| span(&c, r)) {
                    // The shoulder is drawn as far as this, or the foot of the other walls stands there.
                    let far: f64 = if matches!(sides, Sides::Walls(_)) { CUT_FACE - 0.2_f64 } else { 3.0_f64 };
                    for d in js::through(a, z, 6.0_f64).filter(|d| !c.tunnel(*d)) {
                        let rail: f64 = c.frame(d).y;
                        for x in js::through(outer_axis(&c, d, -1.0_f64) - far, outer_axis(&c, d, 1.0_f64) + far, 0.8_f64) {
                            let p = c.place(d, x * c.layout_sign(d), 0.0_f64);
                            if land.surface.open(p.x, p.z) {
                                continue;
                            }
                            let up: f64 = land.ground(p.x, p.z) - rail;
                            most = js::max(most, up);
                            if up > -0.5_f64 {
                                wrong.push(format!("{line} {:+} {d:.0}, {x:.1}: {up:.2}", c.dir));
                            }
                        }
                    }
                }
                println!("{line} {:+}: the land comes up to {most:.2} m from the rails", c.dir);
            }
        }
        assert!(wrong.is_empty(), "{} {:#?}", wrong.len(), &wrong[..wrong.len().min(40)]);
    }
}

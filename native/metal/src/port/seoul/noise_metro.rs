//! Low cast parapets of Lines 2 and 4 and the high walls at Sindaebang, seen again
//! in photographs and in the cab film gPu-4oOsXZc.
//! The web has a folded sheet there or the plain parapet.
//! The wire fences at Yangchon and Geomam stand here too, from photographs, and the wall
//! before Sinnae, from a film.
use super::noise::NoiseRow;
use crate::material::WEB_LOOK;

/// `false` leaves the walls before Jamsil, the last two rows, as the web has them.
const JAMSIL: bool = true;
// From 0 or to 1: `find` keeps them clear of the platforms.
static ROWS: [NoiseRow; 20] = [
    // 1908-1941 s. The left wall is in the sun, the cables on the right one hardly show in the shade.
    ("K2", "구로디지털단지", "대림", 0., 1., 0., "cableCast"),
    // 1998-2028 s on the right, photos 27440, 27463 and 27416 on the left.
    ("K2", "신대방", "구로디지털단지", 0., 1., 0., "cableCast"),
    // 2082-2115 s on both sides, and the window film 8NF0WlOcXkQ 4248-4296 s, #54323-54333.
    // They run from the platform to the cutting before the tunnel. Its place comes from
    // the time in the films, which differ by some 200 m there, so 0.42 is an estimate.
    ("K2", "신림", "신대방", 0.42, 1., 0., "ribPane"),
    // The green girders by the stream, 8NF0WlOcXkQ 4614 s (#54371) between walls at 4608 and
    // 4620 s, where the map has the line cross the road along Dorimcheon. The wall goes on
    // at 4623-4638 s (#54373-54376), where the web leaves it out. The ends are estimates.
    ("K2", "대림", "신도림", 0.08, 0.265, 0., "tallPane"),
    ("K2", "대림", "신도림", 0.265, 0.315, 0., "plateGirder"),
    ("K2", "대림", "신도림", 0.315, 0.505, 0., "tallPane"),
    ("K2", "대림", "신도림", 0.53, 0.69, 0., "tallPane"),
    // Photo 28827 on both sides, near Buramsan. From the air (19550) walls stand on both sides
    // without a gap as far as the bend. Where the sheets take over is an estimate.
    ("K4", "불암산", "상계", 0., 0.8, 0., "ribCast"),
    // Photos 1384 and 28764 towards Buramsan, 1385, 1430 and 24485 towards Nowon, over
    // eight spans and more. The far ends and the side that they do not show are estimates.
    ("K4", "불암산", "상계", 0.8, 1., 0., "foldPane"),
    ("K4", "상계", "노원", 0., 0.35, 0., "foldPane"),
    // Photo 26272 on the left, beside the crossover. Its end is an estimate too.
    ("K4", "노원", "창동", 0., 0.2, -1., "ribCast"),
    // Towards Hanyang University at Ansan from the platforms of Jungang the bands stand on the
    // south side only (26272, and 26060 from the road there). Three tubes run along the north
    // side as far as one can see. Beyond that it is an estimate.
    ("K4", "한대앞", "중앙", 0.62, 1., -1., "ansanBands"),
    ("K4", "한대앞", "중앙", 0.62, 1., 1., "pipeRail"),
    ("Kd", "한대앞", "중앙", 0.62, 1., -1., "ansanBands"),
    ("Kd", "한대앞", "중앙", 0.62, 1., 1., "pipeRail"),
    // Photos 45543 and 45547 on both sides. It gives way to the walls of the ramp, an estimate.
    ("Km", "양촌", "구래", 0., 0.065, 0., "barbFence"),
    // Photos 27892 and 42419: green, on the outer side of the road from Seoul, on past
    // the viaduct of Incheon Line 2. The far end is an estimate.
    ("Ke", "계양", "검암", 0.96, 1., 1., "lowFence"),
    // JQwcbkAgwAA 30-81 s, a film from the side window: on the sunny side of a winter noon, so
    // to the north, beyond the other road. It stands on the wall of the ramp: the ground of the
    // port comes down to the rail behind its end only. Nearer to the bore the two roads spread.
    // Both ends are estimates, the second by the last bridge.
    ("K6", "봉화산", "신내", 0.46, 0.8, -1., "tierPanel"),
    // Tall ribbed sheets on both sides (gPu-4oOsXZc 3531-3555 s, 8NF0WlOcXkQ 2409-2427 s), then
    // dark boards that one cannot see through, where the web has a low wire net. The places are
    // those of the web: the two films put the change up to 200 m nearer to Jamsillaru.
    ("K2", "잠실나루", "잠실", 0.11, 0.40, 0., "opaque"),
    ("K2", "잠실나루", "잠실", 0.40, 0.56, 0., "darkPanel"),
];

#[cfg(test)]
thread_local! {
    /// Draws the rows, or leaves them out, whatever the look of the build.
    pub(crate) static SEEN: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Left out where the port is compared with the web.
pub fn rows() -> &'static [NoiseRow] {
    #[cfg(test)]
    if let Some(on) = SEEN.get() {
        return if on { &ROWS } else { &[] };
    }
    if WEB_LOOK {
        return &[];
    }
    if JAMSIL { &ROWS } else { &ROWS[..ROWS.len() - 2] }
}

#[cfg(test)]
mod tests {
    use super::SEEN;
    use crate::course::Course;
    use crate::scene::rail_signals::places::rails;
    use crate::scene::verge::{Barrier, barriers, nearest_face};
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// Between Jamsillaru and the bore nobody looks through the walls on either side, whichever
    /// way the train goes, and they stand clear of it.
    #[test]
    fn walls_before_jamsil_are_tall_on_both_sides() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { data.route("K2").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "K2", start, dir, None, None);
            // The walls are kept with the course, so each look has a course of its own.
            let [before, now] = [false, true].map(|seen| {
                SEEN.set(Some(seen));
                let c = Course::new(&plan.line, dir, &tracks);
                let [p, q] = ["잠실나루", "잠실"].map(|name| c.stations.iter().find(|s| s.stop.name == name).unwrap().d);
                let (a, z) = (p.min(q), p.max(q));
                let runs: Vec<Barrier> = barriers(&c, a, z).into_iter().filter(|r| r.first >= a && r.last <= z).collect();
                SEEN.set(None);
                (c, runs)
            });
            let long = |runs: &[Barrier], style: &str| -> f64 {
                runs.iter()
                    .filter(|r| r.style == style)
                    .map(|r| (r.last - r.first) * if r.side == 0.0_f64 { 2.0_f64 } else { 1.0_f64 })
                    .sum()
            };
            for (old, new, most) in [("mesh", "darkPanel", 1.01_f64), ("charcoal", "opaque", 2.5_f64)] {
                let (was, is) = (long(&before.1, old), long(&now.1, new));
                println!("{dir:+} {old} {was:.0} m, {new} {is:.0} m");
                if was < 50.0_f64 || is < was * 0.99_f64 || is > was * most || long(&now.1, old) > 0.0_f64 {
                    wrong.push(format!("{dir:+} {new}: {is:.0} m for {was:.0} m"));
                }
            }
            let c = &now.0;
            for run in &now.1 {
                for side in [-1.0_f64, 1.0_f64].into_iter().filter(|side| run.side == 0.0_f64 || run.side == *side) {
                    for i in 0_i32..=20_i32 {
                        let d: f64 = run.first + (run.last - run.first) * f64::from(i) / 20.0_f64;
                        let x: f64 = nearest_face(c, run, side, d);
                        if rails(c, d).into_iter().any(|axis| (axis - x).abs() < 2.35_f64) {
                            wrong.push(format!("{dir:+} {} {d:.0}: {x:.2}", run.style));
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}

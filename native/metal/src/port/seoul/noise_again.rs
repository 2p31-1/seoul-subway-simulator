//! Railings of the Gyeongchun Line that the tables of the web have as three tubes
//! or not at all, and high walls that they leave out, looked at again in the cab film
//! xd6NO3G6Lh8. The ends come from the seconds of the film and may be some 60 m off.
use super::noise::Run;

/// Between Sinnae and Pyeongnae Hopyeong two tubes run over upright bars (2109-2118,
/// 2145, 2208, 2220, 2250-2256, 2283-2289, 2355, 2412-2424, 2460, 2505 and 2664-2676 s).
const BARRED: [(&str, &str); 6] =
    [("신내", "갈매"), ("갈매", "별내"), ("별내", "퇴계원"), ("퇴계원", "사릉"), ("사릉", "금곡"), ("금곡", "평내호평")];
/// These begin where the film shows one tube only (2547-2556 s) or a net (2691 s).
const OTHERWISE: [(&str, f64); 2] = [("갈매", 0.079), ("신내", 0.039)];

/// The runs of the tables between two stations, `from` being nearer to Seoul.
pub(super) fn again(line: &str, from: &str, to: &str, runs: Vec<Run>) -> Vec<Run> {
    if !matches!(line, "Kf" | "KfG" | "Kc") {
        return runs;
    }
    let mut out = vec![];
    for run in runs {
        let (first, last, side, style) = run;
        match (from, to) {
            // The bridge over Jungnangcheon: black crosses towards the river's mouth, a
            // plain low wall on the other side (3063 and 3066 s).
            ("회기", "중랑") if style == "pipeRail" && side == 0. => {
                out.extend([(first, last, 1., "crossRail"), (first, last, -1., "parapet")]);
            }
            pair if style == "pipeRail" && line != "Kc" && BARRED.contains(&pair) && !OTHERWISE.contains(&(from, first)) => {
                out.push((first, last, side, "barRail"));
            }
            _ => out.push(run),
        }
    }
    match (from, to) {
        // Grey bars between square posts, 2355 s.
        ("퇴계원", "사릉") if line != "Kc" => out.push((0.833, 0.862, -1., "bars")),
        // Smoked panes over a low wall on both sides, 45-141 s on the left and 45-153 s
        // on the right of a train to Seoul, as beyond Namchuncheon.
        ("남춘천", "춘천") if line != "Kc" => out.extend([(0.165, 0.835, 1., "railGlass"), (0.07, 0.835, -1., "greyGlass")]),
        // Upright ribs on a high retaining wall, on the left of a train to Seoul on either
        // side of the road bridge and beyond a siding: 3151-3163 and 3167-3178 s.
        ("청량리", "회기") => out.extend([(0.325, 0.455, 1., "cutRib"), (0.49, 0.635, 1., "cutRib")]),
        // The trains from Gwangun University come onto the road of the others some 300 m before
        // Sangbong, beside the wall that the tables give to those from Jungnang only.
        ("광운대", "상봉") if line == "KfG" => out.push((0.929, 0.977, -1., "rainbow")),
        // The wall south of the Jungang Line, seen across its tracks at 2751-2790 s. A train
        // hides what lies farther east.
        ("망우", "양원") if line == "Kc" => out.push((0.32, 0.67, 1., "ribWall")),
        _ => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::noise::find;
    use crate::course::Course;
    use crate::scene::rail_signals::places::rails;
    use crate::scene::verge::Barrier;
    use crate::scene::verge::nearest_face;
    use crate::scene::way::outer_axis;
    use crate::scene::wayside::cross_section;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// Trains of both directions find the same railings on the same sides, clear of
    /// every train, and no other line changes.
    #[test]
    fn railings_seen_again_on_the_gyeongchun_line() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut long: Vec<Vec<f64>> = vec![];
        for (line, dir) in ["Kf", "KfG", "Kc", "Kh", "K1"].into_iter().flat_map(|line| [(line, 1.), (line, -1.)]) {
            let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(&data, line, start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let [old, new] = [false, true].map(|again| find(&c, &|_, _| &[], again));
            if !matches!(line, "Kf" | "KfG" | "Kc") {
                assert!(old.len() == new.len() && old.iter().zip(&new).all(|(p, q)| p.style == q.style), "{line}");
                continue;
            }
            let of = |style: &str| new.iter().filter(|r| r.style == style).collect::<Vec<_>>();
            let sum = |style: &str| of(style).iter().map(|r| r.last - r.first).sum::<f64>();
            for r in of("crossRail") {
                assert!(r.side * dir * c.layout_sign((r.first + r.last) / 2.) > 0., "{line} {dir}");
            }
            assert_eq!(of("crossRail").is_empty(), line == "KfG", "{line} {dir}");
            assert_eq!(of("barRail").is_empty(), line == "Kc", "{line} {dir}");
            // Railings east of Pyeongnae Hopyeong keep their three tubes.
            assert_eq!(of("pipeRail").is_empty(), line == "Kc", "{line} {dir}");
            for r in ["barRail", "crossRail"].into_iter().flat_map(of) {
                let run = Barrier { first: r.first, last: r.last, side: r.side, style: r.style, a: r.first, z: r.last };
                for side in [-1., 1.].into_iter().filter(|side| r.side == 0. || r.side == *side) {
                    for i in 0..=10 {
                        let d = r.first + (r.last - r.first) * f64::from(i) / 10.;
                        let x = nearest_face(&c, &run, side, d);
                        assert!(rails(&c, d).into_iter().all(|axis| (axis - x).abs() > 2.35), "{line} {d} {side}");
                    }
                }
            }
            long.push(["barRail", "crossRail", "railGlass", "greyGlass"].map(sum).to_vec());
        }
        for pair in long.chunks(2) {
            assert!(pair[0].iter().zip(&pair[1]).all(|(p, q)| (p - q).abs() < 60.), "{pair:?}");
        }
    }

    /// High walls that the film shows: on the same side for both directions, as long on
    /// each line of a shared ground, and behind the masts and every train.
    #[test]
    fn high_walls_seen_again_on_the_gyeongchun_line() {
        const MAST: f64 = 2.94;
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        // Style, side towards Chuncheon or Yongmun, metres on Kf and on Kc.
        let walls: [(&str, f64, [f64; 2]); 2] = [("cutRib", 1.0_f64, [365.0_f64, 365.0_f64]), ("ribWall", 1.0_f64, [0.0_f64, 572.0_f64])];
        for (k, line) in ["Kf", "Kc"].into_iter().enumerate() {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let [old, new] = [false, true].map(|again| find(&c, &|_, _| &[], again));
                for (style, side, long) in walls {
                    let added: Vec<_> = new.iter().filter(|r| r.style == style && !old.contains(r)).collect();
                    let sum: f64 = added.iter().map(|r| r.last - r.first).sum::<f64>();
                    assert!((sum - long[k]).abs() < 30.0_f64, "{line} {dir} {style} {sum}");
                    for r in added {
                        assert!(r.side * dir * c.layout_sign((r.first + r.last) / 2.0_f64) * side > 0.0_f64, "{line} {dir} {style}");
                        let run = Barrier { first: r.first, last: r.last, side: r.side, style: r.style, a: r.first, z: r.last };
                        for i in 0_i32..=20_i32 {
                            let d: f64 = r.first + (r.last - r.first) * f64::from(i) / 20.0_f64;
                            let x: f64 = nearest_face(&c, &run, r.side, d);
                            assert!((x - outer_axis(&c, d, r.side)) * r.side > MAST, "{line} {dir} {style} {d}");
                            assert!(
                                !c.tunnel(d) && rails(&c, d).into_iter().all(|axis| (axis - x).abs() > 2.35_f64),
                                "{line} {dir} {style} {d}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// The coloured wall before Sangbong stands at one place on the map for the trains from
    /// Jungnang and for those from Gwangun University.
    #[test]
    fn one_wall_before_sangbong() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for dir in [1.0_f64, -1.0_f64] {
            let [main, branch] = ["Kf", "KfG"].map(|line| {
                let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                Course::new(&plan.line, dir, &tracks)
            });
            // Its run on the side of Seoul from Sangbong, and that station.
            let wall = |c: &Course| {
                let at = c.stations.iter().find(|s| s.stop.name == "상봉").unwrap().d;
                let run = find(c, &|_, _| &[], true).into_iter().find(|r| r.style == "rainbow" && (r.last - at) * dir < 0.0_f64);
                run.map(|r| (Barrier { first: r.first, last: r.last, side: r.side, style: r.style, a: r.first, z: r.last }, at))
            };
            let (Some((of, at)), Some((run, own))) = (wall(&main), wall(&branch)) else {
                wrong.push(format!("{dir}: no wall"));
                continue;
            };
            for i in 0_i32..=10_i32 {
                let d: f64 = run.first + (run.last - run.first) * f64::from(i) / 10.0_f64;
                let (f, x) = (branch.frame(d), nearest_face(&branch, &run, run.side, d) * branch.layout_sign(d));
                let (e, y) = cross_section(&main, f.x - x * f.dz, f.z + x * f.dx, at + d - own);
                let off: f64 = (y - nearest_face(&main, &of, of.side, e)).abs();
                if off > 0.5_f64 || e < of.first - 10.0_f64 || e > of.last + 10.0_f64 {
                    wrong.push(format!("{dir} {d:.0}: {off:.2} m aside, {e:.0} of {:.0}..{:.0}", of.first, of.last));
                }
                if rails(&branch, d).into_iter().any(|axis| (axis - x * branch.layout_sign(d)).abs() < 2.35_f64) {
                    wrong.push(format!("{dir} {d:.0}: too near a track"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}

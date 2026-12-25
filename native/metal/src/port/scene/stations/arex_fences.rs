//! What stands beyond the outer tracks along the platforms of Yeongjong. Photos 44510 and
//! 44524: green mesh on a kerb between the track and the expressway. Photo 44509: the top of
//! a concrete wall with a grey railing above the lane on the other side. The runs of
//! `noise_again.rs` go on from there, as they stop at the platforms.
//!
//! Cheongna has the green mesh on both sides: before the expressway beside the trains to Seoul
//! (34187, 34188; 3312 and 27414 name that side) and before the pines and the passage of the
//! station beside those to the airport (27183, 52914).
use crate::course::{Course, Platform};
use crate::js;
use crate::material::WEB_LOOK;
use crate::scene::geometry::Batch;
use crate::scene::rail_ground::rail_foot;
use crate::scene::verge::{Barrier, Place, barrier, verge_land};

/// From the edges of the bed to the fences, just behind the masts of the wires (44510).
const OUT: f64 = 3.15;
const PIECE: f64 = 8.;
#[cfg(test)]
thread_local! {
    /// Leaves both out, for a look at what the station draws besides them.
    static BARE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `lo` and `hi` are the edges of the bed under all the tracks, from `a` to `z`.
pub fn outer_fences(b: &Batch, st: &Platform, bed: [f64; 2], ends: [f64; 2]) {
    #[cfg(test)]
    if BARE.get() {
        return;
    }
    if !WEB_LOOK {
        draw(b, st, bed, ends);
    }
}
/// Side, place across the track and style of both.
fn lines(c: &Course, st: &Platform, [lo, hi]: [f64; 2]) -> Vec<(f64, f64, &'static str)> {
    if c.line.code != "Ke" {
        return vec![];
    }
    let other = match &*st.stop.code {
        "A071" => "lowFence",
        "A072" => "railWall",
        _ => return vec![],
    };
    // At Yeongjong the expressway lies on the left of the trains to the airport.
    let left = -c.dir * c.layout_sign(st.d);
    [(left, "lowFence"), (-left, other)].map(|(side, style)| (side, if side < 0. { lo - OUT } else { hi + OUT }, style)).to_vec()
}
fn draw(b: &Batch, st: &Platform, bed: [f64; 2], [first, last]: [f64; 2]) {
    let c = &*b.course;
    let land = verge_land(c);
    let street = |d: f64, x: f64| {
        let p = c.place(d, x * c.layout_sign(d), 0.);
        land.as_ref().and_then(|l| l.street.as_ref()).is_some_and(|on| on(p.x, p.z))
    };
    for (side, x, style) in lines(c, st, bed) {
        let n = js::max(1., js::round((last - first) / PIECE));
        let at = |i: f64| first + (last - first) * i / n;
        for i in js::range(0., n) {
            let (a, z) = (at(i), at(i + 1.));
            if [a, (a + z) / 2., z].into_iter().any(|d| street(d, x)) {
                continue;
            }
            // Down into the ground, as far as it is known.
            let foot = js::min(rail_foot(c, a, x, -1.6, 0., 0.), rail_foot(c, z, x, -1.6, 0., 0.));
            let deep = js::max(1.2, js::min(8., 0.4 - foot));
            let run = Barrier { first, last, side, style, a, z };
            barrier(b, &run, side, &|_| x, Some(Place { x: &|_| x, lift: &|_| 0., deep, free: [false; 2] }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::model::Shape;
    use crate::scene::station::Station;
    use crate::scene::way::{gap_at, siding_at};
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;

    /// Both stand along the platforms at one place for the trains of both directions, and
    /// clear of the trains on all four tracks.
    #[test]
    fn fences_beside_the_platforms_clear_the_trains() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        let mut found: Vec<Vec<(&str, [f64; 2])>> = vec![];
        for (code, dir) in ["A072", "A071"].into_iter().flat_map(|code| [(code, 1.0_f64), (code, -1.0_f64)]) {
            let start = if dir > 0.0_f64 { 0 } else { data.route("Ke").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Ke", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
            let roads = |d: f64| -> [f64; 4] { [0.0_f64, siding_at(&c, d), gap_at(&c, d) - siding_at(&c, d), gap_at(&c, d)] };
            let lo: f64 = roads(st.d).into_iter().fold(f64::INFINITY, f64::min) - 2.36_f64;
            let bed: [f64; 2] = [lo, gap_at(&c, st.d) - lo];
            let b = Batch::new(&c, &kit, "");
            draw(&b, st, bed, [st.d - st.half, st.d + st.half]);
            let (mut least, mut most): (f64, f64) = (f64::INFINITY, 0.0_f64);
            for draw in &b.finish().draws {
                let Shape::Standard(g) = &draw.shape else { continue };
                let mut points: Vec<[f64; 2]> = vec![];
                if draw.instances.is_empty() {
                    points.extend(g.vertices.iter().map(|v| [f64::from(v.position[0]), f64::from(v.position[2])]));
                }
                points.extend(draw.instances.iter().map(|i| [f64::from(i.columns[3][0]), f64::from(i.columns[3][2])]));
                for [x, z] in points {
                    let (d, off) = crate::scene::wayside::cross_section(&c, x, z, st.d);
                    for road in roads(d) {
                        least = least.min((off - road).abs());
                    }
                    most = most.max((d - st.d).abs());
                }
            }
            println!("{code} {dir}: {least:.2} m from a track, up to {most:.0} m from the middle");
            if !(3.0_f64..12.0_f64).contains(&least) || (most - st.half).abs() > 3.0_f64 {
                wrong.push(format!("{code} {dir}: {least:.2} m from a track, up to {most:.0} of {:.0} m", st.half));
            }
            let spot = |&(_, x, style): &(f64, f64, &'static str)| {
                let p = c.place(st.d, x * c.layout_sign(st.d), 0.0_f64);
                (style, [p.x, p.z])
            };
            found.push(lines(&c, st, bed).iter().map(spot).collect());
        }
        for (style, p, back) in found.chunks(2).flat_map(|pair| pair[0].iter().map(move |(style, p)| (style, p, &pair[1]))) {
            let far = back.iter().filter(|q| q.0 == *style).map(|q| (p[0] - q.1[0]).hypot(p[1] - q.1[1])).fold(f64::INFINITY, f64::min);
            if far > 12.0_f64 {
                wrong.push(format!("{style}: {far:.1} m from that of the other direction"));
            }
        }
        if found.iter().any(|f| f.len() != 2_usize) {
            wrong.push(format!("{found:?}"));
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Nothing else that the station draws, its masts and the piers of the roof among it,
    /// stands in either fence.
    #[test]
    fn fences_beside_the_platforms_clear_the_station() {
        /// Half the thickness of a fence with its posts, and its height above the rail.
        const HALF: f64 = 0.1;
        const HIGH: [f64; 2] = [0.1, 1.8];
        const STEP: f64 = 0.05;
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&data);
        let kit = Surfaces::open();
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let mut wrong: Vec<String> = vec![];
        for (code, dir) in ["A072", "A071"].into_iter().flat_map(|code| [(code, 1.0_f64), (code, -1.0_f64)]) {
            let start = if dir > 0.0_f64 { 0 } else { data.route("Ke").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Ke", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
            let lo: f64 =
                [0.0_f64, siding_at(&c, st.d), gap_at(&c, st.d) - siding_at(&c, st.d)].into_iter().fold(f64::INFINITY, f64::min) - 2.36_f64;
            let fences = lines(&c, st, [lo, gap_at(&c, st.d) - lo]);
            BARE.set(true);
            let station = Station::new(&c, &kit, st, &net);
            BARE.set(false);
            let (mut seen, mut hits): (usize, usize) = (0, 0);
            for draw in &station.model.draws {
                let Shape::Standard(g) = &draw.shape else { continue };
                let order: Vec<usize> =
                    if g.indices.is_empty() { (0..g.vertices.len()).collect() } else { g.indices.iter().map(|i| *i as usize).collect() };
                let turns: Vec<Option<usize>> =
                    if draw.instances.is_empty() { vec![None] } else { (0..draw.instances.len()).map(Some).collect() };
                for turn in turns {
                    let points: Vec<[f64; 3]> = g
                        .vertices
                        .iter()
                        .map(|v| {
                            let mut p = v.p();
                            if let Some(i) = turn {
                                p.apply_matrix4(draw.instances[i].matrix());
                            }
                            let (d, x) = crate::scene::wayside::cross_section(&c, p.x, p.z, st.d);
                            [d, x, p.y - c.frame(d).y]
                        })
                        .collect();
                    let mut hit: Option<([f64; 3], &str)> = None;
                    for t in order.chunks_exact(3) {
                        let [p, q, r] = [points[t[0]], points[t[1]], points[t[2]]];
                        seen += 1;
                        for &(_, x, style) in &fences {
                            let spans = |k: usize, low: f64, high: f64| {
                                js::min(p[k], js::min(q[k], r[k])) < high && js::max(p[k], js::max(q[k], r[k])) > low
                            };
                            if !spans(0, st.d - st.half, st.d + st.half) || !spans(1, x - HALF, x + HALF) || !spans(2, HIGH[0], HIGH[1]) {
                                continue;
                            }
                            let long: f64 = [[p, q], [q, r], [r, p]]
                                .map(|[p, q]| js::hypot(&[p[0] - q[0], p[1] - q[1], p[2] - q[2]]))
                                .into_iter()
                                .fold(0.0_f64, f64::max);
                            let n = js::min(400.0_f64, js::max(1.0_f64, js::ceil(long / STEP))) as usize;
                            for (i, j) in (0..=n).flat_map(|i| (0..=n - i).map(move |j| (i, j))) {
                                let (u, v) = (i as f64 / n as f64, j as f64 / n as f64);
                                let at = [0, 1, 2].map(|k| p[k] + (q[k] - p[k]) * u + (r[k] - p[k]) * v);
                                if (at[0] - st.d).abs() < st.half && (at[1] - x).abs() < HALF && (HIGH[0]..HIGH[1]).contains(&at[2]) {
                                    hit = Some((at, style));
                                    break;
                                }
                            }
                        }
                    }
                    if let Some((at, style)) = hit {
                        hits += 1;
                        // The first of them tell what it is.
                        if hits <= 12_usize {
                            wrong.push(format!(
                                "{code} {dir} {style}: {:?} at {:.1}, {:.2}, {:.2}",
                                draw.material,
                                at[0] - st.d,
                                at[1],
                                at[2]
                            ));
                        }
                    }
                }
            }
            println!("{code} {dir}: {seen} triangles, {hits} pieces in a fence at {fences:?}");
            if seen < 1000_usize || fences.len() != 2_usize {
                wrong.push(format!("{code} {dir}: {seen} triangles, {} fences", fences.len()));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}

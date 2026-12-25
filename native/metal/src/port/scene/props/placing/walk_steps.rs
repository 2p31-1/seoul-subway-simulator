//! The red steel steps up to the walk between the roads of Incheon Line 2. The front view
//! D0nF5q4J4-s has them at 213 s where the walk begins past Wanggil, on the way to Geomdan
//! Sageori. The other ends of the walks were not seen, so they stay as they are.
use super::*;
use crate::course::Course;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::way::gap_at;

const RED: u32 = 0xa83c2e;
const PALE: u32 = 0xb9bdbd;
/// The bed between the roads and the walk of `incheon2_track`.
const BED: f64 = -0.40;
const WALK: f64 = 0.42;
/// Risers and the going of a step, est.
const RISERS: i32 = 5;
const GOING: f64 = 0.23;
/// From a track centre to the far side of the cover on the conductor, which lies between the
/// roads along the platforms, and the air beside it.
const COVER: f64 = 1.445 + 0.05;
/// The rail over the steps, as high as the loops of the walk.
const RAIL: f64 = 1.05;

/// Metres from the upper end to the foot, which is nearer to the station.
const RUN: f64 = GOING * (RISERS - 1) as f64;

/// Where the walk begins past Wanggil, and the way from there back to the station.
fn top(c: &Course) -> Option<[f64; 2]> {
    if c.line.code != "Kb" {
        return None;
    }
    let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code);
    let (st, next) = (at("I202")?, at("I203")?);
    let way = js::sign(next.d - st.d);
    Some([st.d + way * (st.half + 7.), -way])
}

/// The steps at the end of the walk that is drawn from `u` to `v`.
pub(crate) fn walk_steps(b: &Batch, u: f64, v: f64) {
    let c = &b.course;
    let Some([d, back]) = top(c) else { return };
    let end = if back < 0. { u } else { v };
    if WEB_LOOK || v <= u || js::abs(end - d) > 0.01 {
        return;
    }
    let half = js::min(0.42, js::abs(gap_at(c, d)) / 2. - COVER);
    if half < 0.28 {
        return;
    }
    let mid = |d: f64| gap_at(c, d) / 2.;
    let rise = (WALK - BED) / f64::from(RISERS);
    for i in 1..RISERS {
        let (at, y) = (d + back * (f64::from(i) - 0.5) * GOING, WALK - f64::from(i) * rise);
        b.box_(Mat::PAINT, at, mid(at), y - 0.02, half * 2., 0.04, GOING + 0.03, RED);
    }
    let foot = d + back * RUN;
    for side in [-1., 1.] {
        let x = |d: f64| mid(d) + side * half;
        let p = |d: f64, y: f64| b.coord(d, x(d), y);
        let string = [p(d, WALK), p(foot, BED + rise), p(foot, BED), p(d, WALK - rise - 0.06)];
        let [q, r, s, t] = string;
        b.quad(Mat::PAINT, q, r, s, t, RED, 1.);
        let [q, r, s, t] = string;
        b.quad(Mat::PAINT, t, s, r, q, RED, 1.);
        for k in [0., 0.5, 1.] {
            let (at, y) = (d + (foot - d) * k, WALK + (BED + rise - WALK) * k);
            b.pole(Mat::STEEL, at, x(at), y + RAIL / 2., 0.02, RAIL, PALE);
        }
        for y in [RAIL, RAIL * 0.55] {
            b.rod(Mat::STEEL, p(d, WALK + y), p(foot, BED + rise + y), 0.02, PALE, 0.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::way::track_section;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    /// One flight past Wanggil in the section that has the end of the walk, at the same place
    /// for the trains of both directions and clear of both conductors.
    #[test]
    fn steps_lead_to_the_walk_past_wanggil() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut tops = vec![];
        for dir in [1.0_f64, -1.0_f64] {
            let (plan, tracks) = departure(&data, "Kb", 0, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let [d, back] = top(&c).unwrap();
            let kit = Surfaces::open();
            let k = (d / 60.0_f64).floor();
            let model = track_section(&c, &kit, k * 60.0_f64, (k + 1.0_f64) * 60.0_f64).model;
            let place = c.place(d, gap_at(&c, d) / 2. * c.layout_sign(d), 0.0_f64);
            let mut treads = 0_i32;
            for i in model.draws.iter().filter(|w| w.material == Mat::PAINT).flat_map(|w| &w.instances) {
                let [x, y, z] = i.columns[3].map(f64::from);
                let near = js::hypot(&[x - place.x, z - place.z]) < RUN + 0.5;
                let wide = js::hypot(&i.columns[0].map(f64::from)) > 0.5_f64;
                if near && wide && y > place.y + BED && y < place.y + WALK {
                    treads += 1_i32;
                }
            }
            println!("{dir} {d:.1} {back} gap {:.2} {treads}", gap_at(&c, d));
            assert_eq!(treads, if WEB_LOOK { 0_i32 } else { RISERS - 1_i32 }, "{dir}");
            tops.push([place.x, place.z]);
        }
        assert!(js::hypot(&[tops[0][0] - tops[1][0], tops[0][1] - tops[1][1]]) < 3.0_f64);
    }
}

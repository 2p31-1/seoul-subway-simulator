//! Units that lie in long rows beside the line and yet are not all alike: the tone of
//! their concrete, and which end of the model comes first. Both follow from the number
//! of the unit down the line, so that they are the same on both ways of it and whenever
//! a section is built again. Posts, sleepers and plates, which are set out alike, do
//! not come through here.
//!
//! Relay cases come in two heights as well. In the film xd6NO3G6Lh8 a low case stands beside
//! a high one at 1233 and at 2253 s, 0.74 and 0.70 of its height (measured, with the distance
//! taken into account).
//!
//! Along the lids at Sindaebang the brightness goes up and down by some 5% (27439,
//! measured). The range here is an estimate from that.
use super::*;
use crate::course::Course;

/// The darkest unit against the brightest.
const RANGE: f64 = 0.14;

/// A number for the `n`th unit on one `side` of the stretch at `d`. `n` counts down the line.
pub(super) fn unit(c: &Course, d: f64, side: f64, n: f64) -> u32 {
    let p = c.before(d);
    // The station that a train down the line has passed last.
    let from = if c.dir > 0. { p } else { c.stations.get(p.index + 1).unwrap_or(p) };
    let name = from.stop.name.bytes().fold(7u32, |n, b| n.wrapping_mul(31).wrapping_add(b.into()));
    let left = side * c.layout_sign(d) * c.dir < 0.;
    mixed(name ^ if left { 0x5f35 } else { 0x1b87 }, n)
}
/// The same without a stretch, for the `n`th of a short list.
pub(super) fn mixed(salt: u32, n: f64) -> u32 {
    let n = (js::round(n) as i32 as u32).wrapping_mul(0x9e37_79b1) ^ salt.wrapping_mul(0x85eb_ca77);
    let n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    n ^ (n >> 13)
}
/// A grey to multiply the colours of the mesh by.
pub(super) fn tone(seed: u32) -> u32 {
    let v = js::round(255. * (1. - RANGE * share(seed, 81))) as u32;
    v << 16 | v << 8 | v
}
/// A low relay case against the model. By the gauge of the track the low one at 1233 s is
/// 1.3 to 1.5 m high and the high one 1.7 to 2.1 m. The model has 1.5 m and does not grow,
/// because signs hang just over its roof. So the two differ less than those in the film.
const LOW: f64 = 0.82;
/// How high a relay case is against the model. That half of them are low is an estimate.
pub(super) fn height(seed: u32) -> f64 {
    if chance(seed, 83, 0.5) { LOW } else { 1. }
}
/// Half a turn for every other unit or so.
pub(super) fn swapped(seed: u32) -> bool {
    chance(seed, 82, 0.5)
}

#[cfg(test)]
mod tests {
    use super::super::super::trackside_kr::{Trackside, mesh};
    use super::super::shared_ground::courses;
    use super::*;
    use crate::material::Surfaces;
    use crate::model::{Instance, Shape};
    use crate::scene::way::track_section;
    use crate::seoul::city;
    use crate::seoul::network::Database;
    use std::collections::HashSet;
    use std::sync::Arc;

    /// The lengths of trough in the whole sections from `a` to `z`, one draw in each.
    fn lengths(c: &Arc<Course>, a: f64, z: f64) -> Vec<Instance> {
        const SECTION: f64 = 60.;
        let kit = Surfaces::open();
        let made = mesh(Trackside::Trough, Lod::Mid);
        let mut out = vec![];
        for i in (a / SECTION).floor() as i64..=(z / SECTION).floor() as i64 {
            let model = track_section(c, &kit, i as f64 * SECTION, (i + 1) as f64 * SECTION).model;
            let draws: Vec<_> = model.draws.iter().filter(|d| matches!(&d.shape, Shape::Standard(shape) if made.first(shape))).collect();
            assert!(draws.len() < 2, "{} draws", draws.len());
            out.extend(draws.into_iter().flat_map(|d| d.instances.iter().copied()));
        }
        out
    }
    /// The trough is not the same three metres again and again, a train the other way finds
    /// each length as it was, and it costs no draw.
    #[test]
    fn lengths_of_trough_differ_and_are_the_same_both_ways() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for (line, from, [a, z]) in [("K2", "신대방", [300.0_f64, 900.0_f64]), ("Kf", "사릉", [300.0_f64, 1500.0_f64])] {
            // On the map that both directions share.
            let ways = [1.0_f64, -1.0_f64].map(|dir| courses(&data, line, dir).pop().unwrap());
            let [out, back] = [(&ways[0], 0.0_f64), (&ways[1], 200.0_f64)].map(|(c, more)| {
                let at: f64 = c.stations.iter().find(|s| s.stop.name == from).unwrap().d;
                let [p, q] = [at + c.dir * (a - more), at + c.dir * (z + more)];
                lengths(c, p.min(q), p.max(q))
            });
            let (mut met, mut wrong) = (0_usize, vec![]);
            for p in &out {
                let far = |q: &Instance| f64::from((p.columns[3][0] - q.columns[3][0]).hypot(p.columns[3][2] - q.columns[3][2]));
                let Some(q) = back.iter().min_by(|q, r| far(q).total_cmp(&far(r))).filter(|q| far(q) < 0.5_f64) else { continue };
                met += 1;
                let along: f32 = (0..3).map(|i| p.columns[0][i] * q.columns[0][i]).sum();
                if p.color != q.color || along < 0.9 {
                    wrong.push(format!("{line} {:?}: {:?} {:?} {along}", p.columns[3], p.color, q.color));
                }
            }
            let tones: HashSet<u32> = out.iter().map(|p| p.color[0].to_bits()).collect();
            println!("{line}: {} and {} lengths, {met} met, {} tones", out.len(), back.len(), tones.len());
            assert!(met * 10 >= out.len() * 9 && wrong.is_empty(), "{line}: {met} of {} met, {wrong:#?}", out.len());
            assert!(line != "K2" || out.len() > 100 && tones.len() > 12, "{line}: {} lengths, {} tones", out.len(), tones.len());
        }
    }
    #[test]
    fn tones_have_no_beat() {
        let all: Vec<u32> = (0..3000).map(|n| mixed(7, f64::from(n))).collect();
        let light = |s: &u32| f64::from(tone(*s) & 255) / 255.0_f64;
        assert!(all.iter().all(|s| (1.0_f64 - RANGE - 0.01_f64..=1.0_f64).contains(&light(s))));
        let mean: f64 = all.iter().map(light).sum::<f64>() / all.len() as f64;
        let turned = all.iter().filter(|s| swapped(**s)).count();
        assert!((1350..1650).contains(&turned), "{turned}");
        let spread: f64 = all.iter().map(|s| (light(s) - mean).powi(2)).sum();
        for by in 1..=40 {
            let with: f64 = all.windows(by + 1).map(|w| (light(&w[0]) - mean) * (light(&w[by]) - mean)).sum();
            assert!((with / spread).abs() < 0.1_f64, "every {by}: {}", with / spread);
        }
    }
}

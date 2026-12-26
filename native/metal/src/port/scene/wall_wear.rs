//! Dirt on the walls beside the line, bay by bay. A wall of the tables runs on for
//! hundreds of metres in one paint. In the films no two bays are quite alike: the paint
//! differs a little, and water runs down from the coping in dark marks.
//!
//! The amounts are brightness against the mean of the wall around it: the marks on the
//! cast wall near Gwanggyo go down to 0.7 to 0.85 (te6Zs1Dt26g 2499 and 2511 s), the
//! boards at Gonjiam differ by a tenth and more (y1SC3C0GhiI 1407 s), and the new
//! viaduct at Chowol by a few hundredths (1122 s). For the other walls they are estimates.
use super::geometry::{Batch, P3, ProfilePoint, Random, Sweep, random};
use crate::course::Course;
use crate::js;
use crate::material::Mat;
use crate::seoul::noise::ABSORBER;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Dirt {
    /// How far the paint of a bay is off, up or down.
    pub tone: f64,
    /// Share of the places with a mark and how dark the darkest is.
    pub marks: [f64; 2],
}
/// The kerb under a wall.
pub(super) const PLINTH: Dirt = Dirt { tone: 0.05, marks: [0., 0.] };

/// None for wires, tubes, panes and leaves.
pub(super) fn dirt(style: &str, key: Mat, points: &[ProfilePoint]) -> Option<Dirt> {
    let high = || js::max_of(points.iter().map(|p| p[1])) - js::min_of(points.iter().map(|p| p[1]));
    if key == Mat::CEMENT || key == Mat::CAST_PANEL {
        let (tone, marks) = match style {
            "bridgeWall" => (0.03, [0.2, 0.06]),
            "loopWall" => (0.08, [0.3, 0.15]),
            "stoneRib" | "stained" => (0.05, [0.6, 0.3]),
            "yardWall" => (0.09, [0.8, 0.4]),
            _ => (0.05, [0.45, 0.16]),
        };
        return Some(Dirt { tone, marks });
    }
    (key == ABSORBER || (key == Mat::PAINT || key == Mat::STEEL) && high() > 0.5).then_some(Dirt { tone: 0.045, marks: [0., 0.] })
}

/// Between two places where a mark may be.
const APART: f64 = 1.2;
/// Half the width of a mark, and the step that catches it.
const WIDE: f64 = 0.34;

/// The bays of a wall, counted the way a train down the line passes them, so that
/// a bay looks the same from both directions.
pub(super) struct Bays {
    first: f64,
    last: f64,
    down: bool,
    salt: u32,
    count: f64,
}
impl Bays {
    pub fn new(c: &Course, [first, last]: [f64; 2], count: f64, side: f64) -> Self {
        let left = side * c.layout_sign((first + last) / 2.) * c.dir < 0.;
        Self { first, last, down: c.dir > 0., salt: if left { 0x5f35 } else { 0x1b87 }, count: js::max(1., count) }
    }
    /// Metres from the end that a train down the line meets first.
    pub fn along(&self, d: f64) -> f64 {
        if self.down { d - self.first } else { self.last - d }
    }
    /// The number of the bay that is `i`th from `first`.
    pub fn number(&self, i: f64) -> f64 {
        if self.down { i } else { self.count - 1. - i }
    }
    fn span(&self) -> f64 {
        (self.last - self.first) / self.count
    }
    /// From 0 to 1, for the `n`th place and one of its qualities.
    fn chance(&self, n: f64, what: u32) -> f64 {
        let mut v = (n as i32 as u32).wrapping_mul(0x9e37_79b1) ^ self.salt.wrapping_add(what.wrapping_mul(0x85eb_ca77));
        for _ in 0..2 {
            v = (v ^ (v >> 16)).wrapping_mul(0x045d_9f3b);
        }
        f64::from(v ^ (v >> 16)) / 4294967296.
    }
    pub fn random(&self, number: f64) -> Random {
        random(js::floor(self.chance(number, 1) * 2147483647.))
    }
    pub fn tone(&self, number: f64, by: f64) -> f64 {
        1. + by * (2. * self.chance(number, 2) - 1.)
    }
    /// How dark the water marks are `u` metres along, before they fade downwards.
    fn mark(&self, u: f64, [share, deep]: [f64; 2]) -> f64 {
        if deep == 0. {
            return 0.;
        }
        let here = js::floor(u / APART);
        let one = |n: f64| {
            if self.chance(n, 3) >= share {
                return 0.;
            }
            let at = (n + 0.15 + 0.7 * self.chance(n, 4)) * APART;
            deep * (0.4 + 0.6 * self.chance(n, 5)) * js::max(0., 1. - js::abs(u - at) / WIDE)
        };
        js::max(one(here), js::max(one(here - 1.), one(here + 1.)))
    }
}

/// `sweep_with` between `a` and `z`, bay by bay. All of it goes into the one mesh of `key`.
/// `lift` is how far `o.height` raises the points, `shade` what the whole wall has of
/// its own at (metres along, metres above the rail). `plain` spreads the marks evenly over
/// the wall, for where they are narrower than a pixel.
#[allow(clippy::too_many_arguments)]
pub(super) fn laid(
    b: &Batch,
    bays: &Bays,
    [a, z]: [f64; 2],
    key: Mat,
    points: &[ProfilePoint],
    color: u32,
    tile: f64,
    dirt: Dirt,
    lift: &dyn Fn(f64) -> f64,
    shade: &dyn Fn(f64, f64) -> f64,
    o: Sweep,
    plain: bool,
) {
    let marked = dirt.marks[1] > 0. && !plain;
    // A mark is on average 0.7 times as dark as the darkest, and half that over its width.
    let [share, deep] = dirt.marks;
    let mean = share * deep * 0.7 * WIDE / APART;
    let top = js::max_of(points.iter().map(|p| p[1]));
    let line = if marked { rows(points) } else { points.to_vec() };
    let span = bays.span();
    let mut i = js::max(0., js::floor((a - bays.first) / span));
    while i < bays.count {
        let from = bays.first + i * span;
        let to = if i == bays.count - 1. { bays.last } else { from + span };
        if from >= z {
            break;
        }
        let tone = bays.tone(bays.number(i), dirt.tone);
        let lum = |d: f64, _: f64, y: f64| {
            let (u, under) = (bays.along(d), js::max(0., top + lift(d) - y));
            let dark = if marked { bays.mark(u, dirt.marks) } else { mean };
            tone * shade(u, y) * (1. - dark * js::exp(-under * 0.45))
        };
        let step = if marked { WIDE } else { 2. };
        b.sweep_with(key, js::max(a, from), js::min(z, to), &line, color, tile, step, Sweep { lum: Some(&lum), ..o });
        i += 1.;
    }
}
/// More points on the high faces, where the marks fade.
fn rows(points: &[ProfilePoint]) -> Vec<ProfilePoint> {
    let mut out = vec![points[0]];
    for pair in points.windows(2) {
        let ([x, y, k], [u, v, l]) = (pair[0], pair[1]);
        let n = js::max(1., js::ceil(js::abs(v - y) / 0.8));
        out.extend(js::range_to(1., n).map(|i| {
            let t = i / n;
            P3(x + (u - x) * t, y + (v - y) * t, k + (l - k) * t)
        }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::model::Shape;
    use crate::scene::acoustic_wall::{Reach, bays_of, sheets_of};
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use crate::seoul::noise::SECTIONS;
    use std::sync::Arc;

    /// Brightness of every point of a wall between 100 and 160 m past Jeongok, in the order
    /// it is built, for a train out (1) or back (-1).
    fn wall(data: &Arc<Database>, style: &str, dir: f64) -> (Vec<f64>, [f64; 2]) {
        let start = if dir > 0. { 0 } else { data.route("K1").stops.len() - 1 };
        let (plan, tracks) = departure(data, "K1", start, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        let at: f64 = c.stations.iter().find(|s| s.stop.name == "전곡").unwrap().d;
        let (p, q): (f64, f64) = (at + dir * 100.0_f64, at + dir * 160.0_f64);
        let (first, last) = (p.min(q), p.max(q));
        let side: f64 = dir * c.layout_sign((first + last) / 2.0_f64);
        let section = &SECTIONS.iter().find(|s| s.0 == style).unwrap().1;
        let strip = &section.strips[0];
        let points: Vec<ProfilePoint> = strip.points.iter().map(|[u, y, k]| [side * u, *y, *k]).collect();
        let bays = Bays::new(&c, [first, last], ((last - first) / section.pitch).round(), side);
        let b = Batch::new(&c, &Surfaces::open(), "");
        let dirt = dirt(style, strip.material, &points).expect("a wall with a face");
        // In two sections, as the track is built.
        let cut: f64 = first + 30.0_f64;
        for part in [[first, cut], [cut, last]] {
            laid(&b, &bays, part, Mat::CEMENT, &points, 0xffffff, 2.6, dirt, &|_| 0., &|_, _| 1., Sweep::default(), false);
        }
        let draws = b.finish().draws;
        assert_eq!(draws.len(), 1, "{style}: one draw");
        let Shape::Standard(g) = &draws[0].shape else { panic!("a mesh") };
        let middle = c.frame((first + last) / 2.0_f64);
        // Against the profile, whose rows repeat along the wall.
        let row = if dirt.marks[1] > 0.0_f64 { rows(&points) } else { points };
        let light = g.vertices.iter().enumerate().map(|(i, v)| f64::from(v.color[0]) / row[i % row.len()][2]).collect();
        (light, [middle.x, middle.z])
    }

    /// Bays differ, by no more than the films show, and a place looks the same out and back.
    #[test]
    fn bays_differ_and_look_the_same_both_ways() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for (style, low) in [("stoneRib", 0.62_f64), ("cableCast", 0.78_f64), ("bridgeWall", 0.9_f64), ("tan", 0.95_f64)] {
            let ((out, here), (mut back, there)) = (wall(&data, style, 1.0_f64), wall(&data, style, -1.0_f64));
            let gap: f64 = (here[0] - there[0]).hypot(here[1] - there[1]);
            if gap > 12.0_f64 {
                wrong.push(format!("{style}: {gap:.1} m between the two walls"));
            }
            let least: f64 = out.iter().copied().fold(f64::INFINITY, f64::min);
            let most: f64 = out.iter().copied().fold(0.0_f64, f64::max);
            println!("{style}: {} points, {least:.3} to {most:.3}", out.len());
            if least < low || most > 1.09_f64 || most - least < 0.03_f64 {
                wrong.push(format!("{style}: {least:.3} to {most:.3}"));
            }
            let sorted = |list: &mut Vec<f64>| list.sort_by(f64::total_cmp);
            let mut out = out;
            sorted(&mut out);
            sorted(&mut back);
            let off: f64 = out.iter().zip(&back).map(|(p, q)| (p - q).abs()).fold(0.0_f64, f64::max);
            if out.len() != back.len() || off > 0.002_f64 {
                wrong.push(format!("{style}: out {} and back {} points, {off:.4} apart", out.len(), back.len()));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// Area of the mesh faces by material with their mean brightness, and the lowest and the
    /// highest point.
    fn faces(b: Batch) -> (Vec<(Mat, f64, f64)>, [f64; 2]) {
        let (mut out, mut ends): (Vec<(Mat, f64, f64)>, [f64; 2]) = (vec![], [f64::INFINITY, f64::NEG_INFINITY]);
        for draw in b.finish().draws.iter().filter(|r| r.instances.is_empty()) {
            let Shape::Standard(g) = &draw.shape else { continue };
            let (mut area, mut light): (f64, f64) = (0.0_f64, 0.0_f64);
            for t in g.indices.chunks(3) {
                let [p, q, r] = [t[0], t[1], t[2]].map(|i| &g.vertices[i as usize]);
                let [u, v] = [q, r].map(|w| [0, 1, 2].map(|k| f64::from(w.position[k]) - f64::from(p.position[k])));
                let n: [f64; 3] = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                let size: f64 = n.iter().map(|k| k * k).sum::<f64>().sqrt() / 2.0_f64;
                area += size;
                light += size * [p, q, r].iter().map(|w| f64::from(w.color[1])).sum::<f64>() / 3.0_f64;
            }
            for v in &g.vertices {
                let y: f64 = f64::from(v.position[1]);
                ends = [ends[0].min(y), ends[1].max(y)];
            }
            out.push((draw.material, area, light / area));
        }
        (out, ends)
    }
    /// The form for far off is as high and as bright as the full one, so that nobody sees
    /// the change.
    #[test]
    fn both_forms_look_alike() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&data, "K1", 0, 1.0_f64, None, None);
        let c = Arc::new(Course::new(&plan.line, 1.0_f64, &tracks));
        let at: f64 = c.stations.iter().find(|s| s.stop.name == "전곡").unwrap().d + 100.0_f64;
        let ends: [f64; 2] = [at, at + 60.0_f64];
        let build = |style: &str, plain: bool| {
            let b = Batch::new(&c, &Surfaces::open(), "");
            let section = &SECTIONS.iter().find(|s| s.0 == style).unwrap().1;
            if let Some(look) = sheets_of(style) {
                let reach = Reach { first: ends[0], last: ends[1], step: [false; 2] };
                bays_of(&b, look, reach, ends, 1.0_f64, &|_| 5.0_f64, &|_| 0.0_f64, plain);
            } else {
                let points: Vec<ProfilePoint> = section.strips[0].points.clone();
                let bays = Bays::new(&c, ends, (60.0_f64 / section.pitch).round(), 1.0_f64);
                let dirt = dirt(style, section.strips[0].material, &points).expect("a wall with a face");
                laid(&b, &bays, ends, Mat::CEMENT, &points, 0xffffff, 2.6, dirt, &|_| 0., &|_, _| 1., Sweep::default(), plain);
            }
            faces(b)
        };
        let mut wrong: Vec<String> = vec![];
        for style in
            ["grey", "sand", "mint", "glass", "tan", "tallPane", "greyTall", "stoneRib", "stained", "cableCast", "loopWall", "bridgeWall"]
        {
            let ((full, high), (plain, low)) = (build(style, false), build(style, true));
            if high.iter().zip(&low).any(|(p, q)| (p - q).abs() > 0.02_f64) {
                wrong.push(format!("{style}: {high:?} and {low:?}"));
            }
            // The rails of the seams are left out, and their steel is not a sheet.
            for (key, area, light) in full.iter().filter(|r| r.0 != Mat::STEEL) {
                let Some(other) = plain.iter().find(|r| r.0 == *key) else {
                    wrong.push(format!("{style}: {key:?} is gone"));
                    continue;
                };
                println!("{style} {key:?}: {area:.0} and {:.0} m2, {light:.3} and {:.3}", other.1, other.2);
                if (other.2 / light - 1.0_f64).abs() > 0.03_f64 {
                    wrong.push(format!("{style} {key:?}: {light:.3} and {:.3}", other.2));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// The same metre of the ground has the same number and the same mark.
    #[test]
    fn a_mark_stays_where_it_is() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let [out, back] = [1.0_f64, -1.0_f64].map(|dir| {
            let start = if dir > 0. { 0 } else { data.route("K1").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "K1", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            Bays::new(&c, [1000.0_f64, 1060.0_f64], 24.0_f64, dir * c.layout_sign(1030.0_f64))
        });
        let mut seen: usize = 0;
        for i in 0..600 {
            let u: f64 = 0.05_f64 + f64::from(i) * 0.1_f64;
            let [p, q] = [out.mark(out.along(1000.0_f64 + u), [0.5, 0.3]), back.mark(back.along(1060.0_f64 - u), [0.5, 0.3])];
            assert!((p - q).abs() < 1e-6_f64, "{u}: {p} {q}");
            seen += usize::from(p > 0.05_f64);
        }
        assert!((20..500).contains(&seen), "{seen}");
        assert!((out.tone(out.number(3.0_f64), 0.05) - back.tone(back.number(20.0_f64), 0.05)).abs() < 1e-9_f64);
    }
}

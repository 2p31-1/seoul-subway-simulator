//! `src/scene/jayang-hood.ts`.
use super::catenary::suspension;
use super::geometry::{Batch, P, P3, ProfilePoint, Sweep};
use super::way::gap_at;
use crate::course::Course;
use crate::js;
use crate::material::Mat;
use std::sync::OnceLock;

// Line 7 climbs out of its tunnel north of Jayang under a noise hood which
// runs to the platforms. Cab footage GjxTana-niU, 36 to 63 s: plain panelled
// walls to the height of the driver's eyes, square panes in a steel grid from
// there round the bend of the roof, and an opaque crown. No photograph from
// outside was found. The section is an estimate from the height of the train
// and has to pass below the road deck of Cheongdam Bridge.
const WALL: f64 = 2.76;
const SILL: f64 = 2.5;
const SPRING: f64 = 5.2;
const BEND: f64 = 1.9;
const PITCH: f64 = 2.6;
const CROWN: f64 = SPRING + BEND;
const PANEL: u32 = 0x97928a;
const STEEL: u32 = 0x565b5a;
const PANE: u32 = 0xe2ebec;

#[derive(Clone, Copy, Debug)]
pub struct Hood {
    pub a: f64,
    pub z: f64,
}
#[derive(Default)]
struct Found(OnceLock<Option<Hood>>);
pub fn jayang_hood(c: &Course) -> Option<Hood> {
    if c.line.code != "K7" {
        return None;
    }
    *c.memo.get(Found::default).0.get_or_init(|| {
        let st = c.stations.iter().find(|s| s.stop.code == "728")?;
        let end = st.d - c.dir * (st.half + 0.4);
        let ahead = |d: f64| (end - d) * c.dir;
        let mut mouths: Vec<f64> = c.track.zones.iter().map(|z| z[0]).filter(|&d| ahead(d) > 0. && ahead(d) < 1200.).collect();
        js::sort_by(&mut mouths, |p, q| (q - p) * c.dir);
        let mouth = mouths.first().copied().unwrap_or(js::max(0., js::min(c.length, end - c.dir * 750.)));
        (js::abs(end - mouth) > 20.).then(|| Hood { a: js::min(end, mouth), z: js::max(end, mouth) })
    })
}

/// The wires hang from a cross channel under the roof. No masts stand inside.
pub fn hood_support(b: &Batch, d: f64) -> bool {
    if jayang_hood(&b.course).is_none_or(|h| d <= h.a || d >= h.z) {
        return false;
    }
    let (gap, level) = (gap_at(&b.course, d), 6.36);
    b.box_(Mat::STEEL, d, gap / 2., level + 0.06, gap + 2. * (WALL - 0.45), 0.13, 0.16, STEEL);
    suspension(b, d, 0., -1., level, None);
    suspension(b, d, gap, 1., level, None);
    true
}

pub fn draw_jayang_hood(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some(hood) = jayang_hood(c).filter(|h| z > h.a && a < h.z) else { return };
    let (from, to) = (js::max(a, hood.a), js::min(z, hood.z));
    if to - from < 0.01 {
        return;
    }
    let w = gap_at(c, (from + to) / 2.) / 2. + WALL;
    let mid = |d: f64| gap_at(c, d) / 2.;
    // The two roads draw apart within a section, and the walls with them.
    let wide = |d: f64| if crate::seoul::map::on(&c.line.code) { (mid(d) + WALL) / w } else { 1. };
    let arc = |s: f64, i: f64, inset: f64| {
        let t = i * js::PI / 10.;
        [s * (w - inset - BEND * (1. - js::cos(t))), SPRING - inset + BEND * js::sin(t)]
    };
    let edge = |s: f64, i: f64| {
        let [x, y] = arc(s, i, 0.);
        P(x, y)
    };
    let strip = |key: Mat, points: &[ProfilePoint], color: u32, tile: f64| {
        b.sweep_with(key, from, to, points, color, tile, 4., Sweep { shift: Some(&mid), stretch: Some(&wide), ..Sweep::default() });
    };
    for s in [-1., 1.] {
        strip(Mat::CEMENT, &[P3(s * w, -0.4, 0.6), P3(s * w, 0.8, 0.85), P(s * w, SILL)], PANEL, 2.6);
        strip(Mat::GLASS, &[P(s * w, SILL), P(s * w, SPRING), edge(s, 1.), edge(s, 2.), edge(s, 3.)], PANE, 2.6);
        for y in [SILL, 3.18, 3.85, 4.53, SPRING] {
            strip(Mat::STEEL, &[P(s * (w - 0.03), y - 0.035), P(s * (w - 0.03), y + 0.035)], STEEL, 1.);
        }
        for i in [1.5, 3.] {
            let [x, y] = arc(s, i, 0.03);
            strip(Mat::STEEL, &[P(x - 0.05, y), P(x + 0.05, y)], STEEL, 1.);
        }
    }
    let roof = [edge(-1., 3.), edge(-1., 4.), P(-w + BEND, CROWN), P(w - BEND, CROWN), edge(1., 4.), edge(1., 3.)];
    strip(Mat::CEMENT, &roof, 0x7d7b76, 2.6);
    // Flat bars seen edge on: a face towards the track and a web behind it.
    let bar = |d: f64, x: f64, p: [f64; 2], q: [f64; 2], half: f64, deep: f64| {
        let at = |e: f64, [u, y]: [f64; 2]| b.coord(d + e, x + u * wide(d), y);
        b.quad(Mat::STEEL, at(-half, p), at(half, p), at(half, q), at(-half, q), STEEL, 1.);
        if deep == 0. {
            return;
        }
        let l = js::hypot(&[q[0] - p[0], q[1] - p[1]]);
        let (nx, ny) = ((q[1] - p[1]) / l * deep, -(q[0] - p[0]) / l * deep);
        let turn = if p[0] * nx < 0. || p[0] * nx == 0. && ny < 0. { -1. } else { 1. };
        let out = |[u, y]: [f64; 2]| [u + nx * turn, y + ny * turn];
        b.quad(Mat::STEEL, at(0., p), at(0., q), at(0., out(q)), at(0., out(p)), STEEL, 1.);
    };
    let first = js::ceil((from - hood.a) / PITCH * 2.);
    for i in js::upto(first, f64::INFINITY, 1.).take_while(|i| hood.a + i * PITCH / 2. < to) {
        let d = hood.a + i * PITCH / 2.;
        let x = mid(d);
        let rib = i % 2. == 0.;
        for s in [-1., 1.] {
            let n = if rib { 0.13 } else { 0.03 };
            let u = s * (w - n);
            let mut line = vec![[u, if rib { -0.35 } else { SILL }], [u, SPRING], arc(s, 1.5, n), arc(s, 3., n)];
            if rib {
                line.extend([[s * (w - BEND), CROWN - n], [0., CROWN - n]]);
            }
            for pair in line.windows(2) {
                bar(d, x, pair[0], pair[1], if rib { 0.06 } else { 0.025 }, if rib { 0.12 } else { 0. });
            }
        }
    }
}

#[cfg(all(test, feature = "oracle"))]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};
    use crate::scene::gyeongwon_yard::fixture::{course, each_chunk};

    #[test]
    fn same_as_web() {
        check("scene/jayang-hood", |_, input| {
            let c = course(input);
            let Some(hood) = jayang_hood(&c) else { return Value::Null };
            let place: Vec<Value> = [hood.a, hood.z].map(Value::from).into();
            let drawn = each_chunk(&c, hood.a - 70., hood.z + 70., 60., |b, a, z| {
                draw_jayang_hood(b, a, z);
                hood_support(b, a + 30.);
            });
            Value::List(vec![place.into(), Value::List(drawn.into_iter().collect())])
        });
    }
}

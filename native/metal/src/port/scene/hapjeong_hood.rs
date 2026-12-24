//! `src/scene/hapjeong-hood.ts`.
use super::geometry::{Batch, P, P3, ProfilePoint, Sweep};
use super::way::gap_at;
use crate::course::Course;
use crate::js;
use crate::material::Mat;

// South of Hapjeong the line climbs out of its tunnel under a noise hood
// that ends over the first span of the river bridge. Cab footage
// gPu-4oOsXZc, 1392 to 1413 s: grooved wall sheets on close steel ribs, a slit
// of daylight along the roof and over each wall, and a clear arched roof at the
// river end. The length comes from the time in the footage and the section from
// the height of the train, so both are estimates.
const RIVER: f64 = 1246.;
const CLEAR: f64 = 1322.;
const MOUTH: f64 = 1756.;
const WALL: f64 = 2.6;
const SPRING: f64 = 6.1;
const BEND: f64 = 2.1;
const SHEET: u32 = 0x6f6c66;
const STEEL: u32 = 0x4d4f4e;

pub struct Hood {
    pub a: f64,
    pub z: f64,
    /// Where the clear roof begins.
    pub glass: f64,
}
pub fn hapjeong_hood(c: &Course) -> Option<Hood> {
    if c.line.code != "K2" {
        return None;
    }
    let st = c.stations.iter().find(|s| s.stop.name == "당산")?;
    let at = |m: f64| st.d + c.dir * m;
    Some(Hood { a: js::min(at(RIVER), at(MOUTH)), z: js::max(at(RIVER), at(MOUTH)), glass: at(CLEAR) })
}

pub fn draw_hapjeong_hood(b: &Batch, a: f64, z: f64) {
    let c = &b.course;
    let Some(hood) = hapjeong_hood(c).filter(|h| z > h.a && a < h.z) else { return };
    let (from, to) = (js::max(a, hood.a), js::min(z, hood.z));
    let half = gap_at(c, (from + to) / 2.) / 2.;
    let mid = |d: f64| gap_at(c, d) / 2.;
    let w = half + WALL;
    // The two roads draw apart within a section, and the walls with them.
    let wide = |d: f64| if crate::seoul::map::on(&c.line.code) { (mid(d) + WALL) / w } else { 1. };
    // The bend and the roof on one side, outwards in, for a wall at -w or w.
    let arch = |s: f64, inset: f64| {
        [0., 1., 2., 3., 4.].map(|i| {
            let t = i * js::PI / 8.;
            [s * (w - inset - BEND * (1. - js::cos(t))), SPRING - inset + BEND * js::sin(t)]
        })
    };
    let crown = SPRING + BEND;
    let run = |p: f64, q: f64, open: bool| {
        if q - p < 0.01 {
            return;
        }
        let sweep = |key: Mat, points: &[ProfilePoint], color: u32, tile: f64| {
            b.sweep_with(key, p, q, points, color, tile, 4., Sweep { shift: Some(&mid), stretch: Some(&wide), ..Sweep::default() });
        };
        for s in [-1., 1.] {
            sweep(Mat::CEMENT, &[P3(s * w, -0.35, 0.55), P3(s * w, 1.2, 0.8), P(s * w, 5.3)], SHEET, 2.6);
            sweep(Mat::GLASS, &[P(s * w, 5.3), P(s * w, 5.72)], 0xdfe9ea, 2.);
            let mut roof = vec![P(s * w, 5.72)];
            roof.extend(arch(s, 0.).map(|[x, y]| P(x, y)));
            roof.push(P(s * 0.5, crown));
            let (key, color) = if open { (Mat::GLASS, 0xc9d9dc) } else { (Mat::CEMENT, SHEET) };
            sweep(key, &roof, color, 2.6);
            for y in js::upto(0.9, 5.3, 0.88) {
                sweep(Mat::STEEL, &[P(s * (w - 0.02), y), P(s * (w - 0.02), y + 0.05)], STEEL, 1.);
            }
        }
        sweep(Mat::GLASS, &[P(-0.5, crown), P(0.5, crown)], 0xe6eeee, 2.);
    };
    // The clear end lies on the Dangsan side of `glass`.
    let open = c.dir > 0.;
    let seam = js::max(from, js::min(to, hood.glass));
    run(from, seam, open);
    run(seam, to, !open);
    let mut i = js::ceil((from - hood.a) / 2.6);
    while hood.a + i * 2.6 < to {
        let d = hood.a + i * 2.6;
        let (x, k) = (mid(d), wide(d));
        for s in [-1., 1.] {
            b.box_(Mat::STEEL, d, x + s * (w * k - 0.06), SPRING / 2., 0.12, SPRING, 0.09, STEEL);
            let p = arch(s, 0.05);
            for j in [0, 2, 4] {
                let q = p.get(j + 2).copied().unwrap_or([s * 0.02, crown - 0.05]);
                b.rod(Mat::STEEL, b.coord(d, x + p[j][0] * k, p[j][1]), b.coord(d, x + q[0] * k, q[1]), 0.045, STEEL, 0.09);
            }
        }
        i += 1.;
    }
}

#[cfg(all(test, feature = "oracle"))]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};
    use crate::scene::gyeongwon_yard::fixture::{course, each_chunk};

    #[test]
    fn same_as_web() {
        check("scene/hapjeong-hood", |_, input| {
            let c = course(input);
            let Some(hood) = hapjeong_hood(&c) else { return Value::Null };
            let place: Vec<Value> = [hood.a, hood.z, hood.glass].map(Value::from).into();
            let drawn = each_chunk(&c, hood.a - 70., hood.z + 70., 60., draw_hapjeong_hood);
            Value::List(vec![place.into(), Value::List(drawn.into_iter().collect())])
        });
    }
}

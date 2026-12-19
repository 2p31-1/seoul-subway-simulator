//! src/scene/magok.ts
use crate::geom::v3;
use crate::js;
use crate::material::{mat, Mat, Program};
use crate::model::Model;
use crate::scene::geometry::{Batch, Sweep, P, PI};
use crate::scene::way::gap_at;
use std::sync::LazyLock;

// The two OSM motorway carriageways cross the Han about 1.4 km west of
// Magok. Keep their existing plan view and lift the distant deck above
// the floodplain. Only the five central spans have dedicated supports.
const CENTRE_X: f64 = -13417.;
const CENTRE_Z: f64 = -2426.;
static HEADING: LazyLock<f64> = LazyLock::new(|| js::atan2(132., -129.));
/// `dx`, `dz`.
static DIRECTION: LazyLock<[f64; 2]> = LazyLock::new(|| [js::sin(*HEADING), js::cos(*HEADING)]);
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deck {
    pub y: f64,
    pub end: f64,
    pub truss: bool,
}
pub fn banghwa_deck(row: &[f64]) -> Option<Deck> {
    let [dx, dz] = *DIRECTION;
    let &[x, z, u, v, w, bridge, _, _, motorway, ..] = row else { return None };
    if bridge == 0. || motorway == 0. || w < 9. || js::abs(x - CENTRE_X) > 600. || js::abs(z - CENTRE_Z) > 600. {
        return None;
    }
    if js::abs((x - CENTRE_X) * dz - (z - CENTRE_Z) * dx) > 40. {
        return None;
    }
    let at = |a: f64, b: f64| (a - CENTRE_X) * dx + (b - CENTRE_Z) * dz;
    let a = at(x, z);
    let b = at(u, v);
    let height = |s: f64| 22. - js::max(0., js::abs(s) - 310.) * 0.018;
    Some(Deck { y: height(a), end: height(b), truss: js::abs((a + b) / 2.) < 270. })
}

// Banghwa's 78 + 102 + 180 + 102 + 78 m arch truss. The rise, ribs and
// illumination are visual estimates. Road Association photo and CODIL report:
// https://www.kroad.or.kr/journal/170th_06road_essay.pdf
// https://www.codil.or.kr/filebank/original/RK/OTKHRK500026/OTKHRK500026.pdf
fn banghwa(b: &Batch) {
    let heading = *HEADING;
    let [dx, dz] = *DIRECTION;
    // At 1.4 km, local track fog used to erase most of the red arch and
    // its supports. Keep their material properties and share the same
    // weather-dependent attenuation as the distant Han bridges.
    let finish = |name: &str| {
        let id = format!("Banghwa {name}");
        let key = mat(&id);
        if !b.kit.has(key) {
            // Distant fog of seoul-landmarks.ts in place of the track fog.
            let copy = b.kit.material(mat(name)).plain_copy();
            b.kit.set(&id, copy.with_program(Program("banghwa"), vec![]));
        }
        key
    };
    let paint = finish("paint");
    let cement = finish("cement");
    let strip = finish("strip");
    let steel = finish("steel");
    let point = |s: f64, x: f64, h: f64| v3(CENTRE_X + s * dx + x * dz, h, CENTRE_Z + s * dz - x * dx);
    let red = 0xcf4026;
    for d in [-270., -192., -90., 90., 192., 270.] {
        let p = point(d, 0., 0.);
        b.block(cement, p.x, 10., p.z, 16., 15., 4.5, 0x908e83, heading);
        b.block(cement, p.x, 18.8, p.z, 25., 3., 5., 0xb0afa6, heading);
    }
    for side in [-1., 1.] {
        let x = side * 11.8;
        let lower = |s: f64| 15. + 39. * js::max(0., 1. - js::pow(s / 93., 2.));
        let upper = |s: f64| 24. + 38. * js::max(0., 1. - js::pow(s / 121., 2.));
        for i in (0..60).map(f64::from) {
            let a = i * 9. - 270.;
            let z = a + 9.;
            let lo = point(a, x, lower(a));
            let hi = point(a, x, upper(a));
            let next = point(z, x, upper(z));
            let foot = point(z, x, lower(z));
            b.rod(paint, hi, next, 0.93, red, 1.45);
            b.rod(paint, lo, foot, 0.78, red, 1.32);
            b.rod(paint, if i % 2. != 0. { lo } else { hi }, if i % 2. != 0. { next } else { foot }, 0.44, red, 0.73);
            b.rod(strip, point(a, x + side * 0.82, upper(a)), point(z, x + side * 0.82, upper(z)), 0.26, 0xff5629, 0.36);
            if js::abs(a) < 90. {
                b.rod(steel, point(a, x, 22.), lo, 0.18, 0x803f31, 0.27);
                if side == 1. && i % 2. == 0. {
                    b.rod(paint, hi, point(a, -x, upper(a)), 0.53, red, 1.06);
                }
            }
        }
    }
}

// 10.7 m slab and below-deck Warren truss. Only the crossing length and
// longest span are published. The subdivision and member sizes are estimates.
// https://encykorea.aks.ac.kr/Article/E0081085
// https://info.korail.com/info/selectBbsNttView.do?bbsNo=467&key=1445&nttNo=13924
pub fn magok_bridge(b: Batch, start: f64, end: f64) -> Model {
    let c = &b.course;
    let from_south = |metres: f64| if c.dir == 1. { end - metres } else { start + metres };
    let horizontal = |s: f64| gap_at(c, s) / 2.;
    // A continuous slab hides the ballast and sleepers below the fasteners.
    // Match the banking applied to both rails by the track renderer.
    for shift in [&(|_: f64| 0.) as &dyn Fn(f64) -> f64, &|d: f64| gap_at(c, d)] {
        b.sweep_with(
            Mat::CEMENT,
            start,
            end,
            &[P(-1.52, -0.31), P(-1.35, -0.143), P(1.35, -0.143), P(1.52, -0.31)],
            0xa19b8f,
            2.,
            2.,
            Sweep { shift: Some(shift), banked: true, ..Default::default() },
        );
    }
    let rest = (end - start - 1383.) / 20.;
    let widths: Vec<f64> = [&[293. / 6.; 6][..], &[65.], &[120.; 8], &[65.], &[rest; 20]].concat();
    let mut offset = 0.;
    for (i, &width) in widths.iter().enumerate() {
        let i = i as f64;
        let truss = i >= 6. && i < 16.;
        let a = from_south(offset);
        let x = horizontal(a);
        let y = c.frame(a).y;
        let depth = if truss || i == 16. { 8.2 } else { 3.35 };
        let h = js::max(1., y - depth - 1.);
        b.box_(Mat::CEMENT, a, x, -depth - 0.37, 10.4, 1.06, 3.6, 0xb1b1a9);
        b.box_(Mat::COLUMN, a, x, -depth - 0.85 - h / 2., 6.5, h, 2.7, 0xaca9a1);
        if truss || i == 16. {
            b.box_(Mat::CEMENT, a, x, 5.7 - y, 9.4, 1.48, 5.3, 0x7a786f);
            for side in [-1., 1.] {
                b.pole(Mat::CEMENT, a, x + side * 3.16, -depth - 0.85 - h / 2., 1.35, h, 0xa6a6a1);
            }
            // Adjacent spans share one end post and bearing shoe per chord.
            for side in [-1., 1.] {
                let chord = x + side * 4.22;
                b.box_(Mat::PAINT, a, chord, -4.8, 0.88, 6.1, 0.78, 0x809fad);
                b.box_(Mat::STEEL, a, chord, -7.94, 1.52, 0.62, 1.86, 0x506878);
            }
            if i == 6. || i == 16. {
                b.box_(Mat::CEMENT, a, x, -5.61, 7.72, 4.94, 2.8, 0x9d9b97);
            }
        }
        let count = if truss { 12. } else { 5. };
        for k in js::range(0., count) {
            let s = from_south(offset + k * width / count);
            let t = from_south(offset + (k + 1.) * width / count);
            let p = horizontal(s);
            let q = horizontal(t);
            b.box_(Mat::CEMENT, (s + t) / 2., (p + q) / 2., -1.24, 10.7, 0.67, width / count + 0.16, 0xb2aca0);
            for side in [-1., 1.] {
                let left = p + 4.22 * side;
                let right = q + 4.22 * side;
                let beam = |y0: f64, y1: f64, r: f64, w: f64, col: u32| {
                    b.rod(Mat::PAINT, b.coord(s, left, y0), b.coord(t, right, y1), r, col, w)
                };
                if !truss {
                    beam(-2.3, -2.3, 0.92, 1.61, 0x7f9ba8);
                    continue;
                }
                let bottom = |n: f64| -8.12 + 2.46 * js::sin(PI * n / count);
                beam(-1.87, -1.87, 0.45, 0.99, 0x92b4c4);
                beam(bottom(k), bottom(k + 1.), 0.47, 1.08, 0xabc7d4);
                beam(
                    if k % 2. != 0. { bottom(k) } else { -1.87 },
                    if k % 2. != 0. { -1.87 } else { bottom(k + 1.) },
                    0.4,
                    0.68,
                    0x99bccc,
                );
                if k % 2. != 0. {
                    // Lower-node gussets frame the transverse ties.
                    b.box_(Mat::PAINT, s, left, bottom(k) + 0.12, 1.26, 1.36, 1.52, 0x789aaa);
                    if side == 1. {
                        b.rod(Mat::STEEL, b.coord(s, left, bottom(k)), b.coord(s, p - 4.22, bottom(k)), 0.32, 0x607d8b, 0.61);
                    }
                }
            }
        }
        offset += width;
    }
    banghwa(&b);
    b.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{model, Value};
    use crate::scene::guro_yard::fixture::{course, KIT};

    #[test]
    fn same_as_web() {
        crate::oracle::check("scene/magok", |case, input| {
            if case == "deck" {
                let deck = |row: &Value| banghwa_deck(&row.nums()).map(|d| [d.y, d.end, f64::from(u8::from(d.truss))]);
                return input["rows"].list().iter().map(deck).collect::<Vec<_>>().into();
            }
            let b = Batch::new(&course(input), &KIT, "");
            let bridge = model(&magok_bridge(b, input["start"].num(), input["end"].num()), &KIT);
            let names = ["paint", "cement", "strip", "steel"].map(|n| format!("Banghwa {n}"));
            vec![bridge, names.map(|n| Value::from(&*KIT.material(mat(&n)))).into()].into()
        });
    }
}

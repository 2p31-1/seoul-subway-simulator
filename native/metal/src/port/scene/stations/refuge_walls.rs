//! src/scene/stations/refuge-walls.ts
//!
//! Green acoustic walls behind the refuge track of the platforms for Munsan.
//! Sinwon (4532, 20184, 34985) and Asin (957, 4530) have a tall two-tone sheet
//! wall, Guksu (34984, 37965, 33550) a lower one with glass leaning in at the
//! top. Heights and lengths are estimates from the photographs.
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, P3, ProfilePoint, Sweep};
use crate::scene::way::{gap_at, siding_at};

struct Look {
    border: f64,
    sheet: f64,
    top: f64,
    lean: f64,
    low: u32,
    high: u32,
    glass: Option<u32>,
    post: u32,
}
/// Half the length of each wall.
const REACH: f64 = 104.;
const SINWON: Look = Look { border: 1.5, sheet: 4.3, top: 4.3, lean: 0., low: 0x3f9d6b, high: 0xa3d6a4, glass: None, post: 0xb7bdb9 };
static ASIN: Look = Look { low: 0x35965f, high: 0x8ccf97, post: 0xaab2ae, ..SINWON };
static GUKSU: Look =
    Look { border: 1.05, sheet: 2., top: 3.3, lean: 0.36, low: 0x2f9a66, high: 0x55b87c, glass: Some(0x6fb3a6), post: 0x9db1ab };
pub fn refuge_wall(b: &Batch, st: &Platform) {
    let c = &*b.course;
    if c.line.code != "Kc" || st.siding.as_deref() != Some("inner") {
        return;
    }
    let &Look { border, sheet, top, lean, low, high, glass, post } = match st.stop.code.as_str() {
        "K131" => &SINWON,
        "K133" => &ASIN,
        "K132" => &GUKSU,
        _ => return,
    };
    let half = REACH;
    // Trains for Munsan run on the left of the plan when the course does.
    let s = if c.dir < 0. { -1. } else { 1. };
    let axis = |d: f64| s * 3.7 + if s < 0. { siding_at(c, d) } else { gap_at(c, d) - siding_at(c, d) };
    let a = st.d - half;
    let z = st.d + half;
    let lay = |key: Mat, line: &[ProfilePoint], color: u32| {
        b.sweep_with(key, a, z, line, color, 2., 4., Sweep { shift: Some(&axis), ..Default::default() })
    };
    lay(Mat::CEMENT, &[P3(-0.13, -0.9, 0.6), P(-0.13, 0.12), P(0.13, 0.12), P3(0.13, -0.9, 0.6)], 0xaaa79d);
    lay(Mat::PAINT, &[P(0., 0.12), P(0., border)], low);
    lay(Mat::PAINT, &[P(0., border), P(0., sheet)], high);
    // Shadow lines of the folded sheets.
    for y in js::upto(0.36, sheet - 0.05, 0.24) {
        lay(Mat::PAINT, &[P(-s * 0.03, y), P(-s * 0.03, y + 0.035)], if y < border { 0x2a7d53 } else { 0x74b583 });
    }
    if let Some(glass) = glass {
        lay(Mat::GLASS, &[P(0., sheet), P(-s * lean * 0.3, sheet + 0.55), P(-s * lean, top)], glass);
    }
    lay(
        Mat::STEEL,
        &[
            P(-s * lean - 0.05, top - 0.04),
            P(-s * lean - 0.05, top + 0.04),
            P(-s * lean + 0.05, top + 0.04),
            P(-s * lean + 0.05, top - 0.04),
        ],
        post,
    );
    if glass.is_some() {
        lay(Mat::STEEL, &[P(-s * 0.06, sheet - 0.05), P(-s * 0.06, sheet + 0.05)], post);
    }
    let n = js::round(2. * half / 2.6);
    for i in js::range_to(0., n) {
        let d = a + (z - a) * i / n;
        let x = axis(d);
        b.box_(Mat::STEEL, d, x - s * 0.07, (sheet + 0.12) / 2., 0.14, sheet - 0.12, 0.13, post);
        if lean != 0. {
            b.rod(Mat::STEEL, b.coord(d, x - s * 0.07, sheet), b.coord(d, x - s * (lean + 0.05), top), 0.1, post, 0.);
        }
    }
}

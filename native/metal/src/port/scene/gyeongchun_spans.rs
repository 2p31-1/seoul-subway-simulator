//! src/scene/gyeongchun-spans.ts
//!
//! Through trusses of the Gyeongchun Line, read from the front window of a
//! train to Cheongnyangni (xd6NO3G6Lh8 587-589, 910-914, 1429-1431 and
//! 1587-1593 s). Metres run from the named station towards Chuncheon. Lengths
//! come from the running time, heights and the panel pattern from the pictures.
use crate::course::Course;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::jungang::girder;
use crate::scene::riverside::water_level;
use crate::scene::way::gap_at;

struct Truss {
    code: &'static str,
    from: f64,
    to: f64,
    panels: f64,
    height: f64,
    color: u32,
    arched: bool,
}
static TRUSSES: [Truss; 5] = [
    Truss { code: "P137", from: -443., to: -347., panels: 8., height: 9.6, color: 0x4f9f6e, arched: false },
    Truss { code: "P134", from: 1606., to: 1690., panels: 6., height: 10.4, color: 0x79b39c, arched: false },
    Truss { code: "P132", from: -1884., to: -1802., panels: 8., height: 9.8, color: 0x70b6aa, arched: false },
    Truss { code: "P131", from: -895., to: -811., panels: 8., height: 9.8, color: 0x3f9c95, arched: true },
    Truss { code: "P131", from: -980., to: -901., panels: 8., height: 9.8, color: 0x3f9c95, arched: true },
];
/// Between the bearings of a truss, where no pier stands.
pub fn under_truss(c: &Course, d: f64) -> bool {
    c.line.code.starts_with("Kf")
        && TRUSSES.iter().any(|t| {
            let u = c.stations.iter().find(|s| s.stop.code == t.code).map_or(f64::NAN, |st| (d - st.d) * c.dir);
            u > t.from + 3. && u < t.to - 3.
        })
}
pub fn gyeongchun_spans(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    if !c.line.code.starts_with("Kf") {
        return;
    }
    for t in &TRUSSES {
        let Some(st) = c.stations.iter().find(|s| s.stop.code == t.code) else { continue };
        let at = |m: f64| st.d + c.dir * m;
        let step = (t.to - t.from) / t.panels;
        if js::max(at(t.from), at(t.to)) < a || js::min(at(t.from), at(t.to)) > z {
            continue;
        }
        let node = |i: f64| at(t.from + step * i);
        // The planes stand outside the masts and the railing.
        let plane = |d: f64, side: f64| gap_at(c, d) / 2. + side * (gap_at(c, d) / 2. + 3.86);
        let rise = |i: f64| {
            if !t.arched {
                return t.height;
            }
            let u = 2. * i / t.panels - 1.;
            t.height * (1. - 0.42 * js::pow(u, 4.) - 0.06 * u * u)
        };
        let p = |i: f64, side: f64, y: f64| b.coord(node(i), plane(node(i), side), y);
        let dark = shade(t.color, 0.72);
        for i in js::range(0., t.panels) {
            // Each panel belongs to the section that holds its middle.
            let mid = (node(i) + node(i + 1.)) / 2.;
            if mid < a || mid >= z {
                continue;
            }
            let first = i == 0.;
            let last = i == t.panels - 1.;
            for side in [-1., 1.] {
                b.rod(Mat::PAINT, p(i, side, -0.55), p(i + 1., side, -0.55), 0.5, t.color, 0.5);
                if first {
                    b.rod(Mat::PAINT, p(0., side, -0.3), p(1., side, rise(1.)), 0.34, t.color, 0.62);
                } else if last {
                    b.rod(Mat::PAINT, p(i, side, rise(i)), p(i + 1., side, -0.3), 0.34, t.color, 0.62);
                } else {
                    b.rod(Mat::PAINT, p(i, side, rise(i)), p(i + 1., side, rise(i + 1.)), 0.36, t.color, 0.62);
                }
                if !first && !last {
                    b.rod(
                        Mat::PAINT,
                        p(i, side, if i % 2. != 0. { rise(i) } else { -0.3 }),
                        p(i + 1., side, if i % 2. != 0. { -0.3 } else { rise(i + 1.) }),
                        0.25,
                        t.color,
                        0.46,
                    );
                }
                if !last {
                    b.rod(
                        Mat::PAINT,
                        p(i + 1., side, -0.3),
                        p(i + 1., side, rise(i + 1.)),
                        0.2,
                        if i % 2. != 0. { t.color } else { dark },
                        0.4,
                    );
                }
            }
            if !last {
                b.rod(Mat::PAINT, p(i + 1., -1., rise(i + 1.)), p(i + 1., 1., rise(i + 1.)), 0.3, t.color, 0.34);
            }
            if !first && !last {
                let y = rise(i);
                let q = rise(i + 1.);
                b.rod(Mat::PAINT, p(i, -1., y), p(i + 1., 1., q), 0.13, t.color, 0.24);
                b.rod(Mat::PAINT, p(i, 1., y), p(i + 1., -1., q), 0.13, t.color, 0.24);
            }
        }
    }
}
fn shade(rgb: u32, k: f64) -> u32 {
    let f = |s: u32| (js::round((rgb >> s & 255) as f64 * k) as u32) << s;
    f(16) | f(8) | f(0)
}
/// The Bukhan crossing before Gapyeong. Its deck, railings and walls come from
/// way.ts. Concrete spans of about 40 m are an estimate, seen from above only.
pub fn gyeongchun_bridge(b: &Batch, start: f64, end: f64) -> bool {
    let c = &*b.course;
    if !c.line.code.starts_with("Kf") {
        return false;
    }
    girder(b, start, end, js::max(1., js::round((end - start) / 40.)), water_level(c, start, end), false);
    true
}

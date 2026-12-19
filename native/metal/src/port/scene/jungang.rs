//! src/scene/jungang.ts
use crate::course::Course;
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::rail_ground::{PierSite, rail_abutment, rail_decks, rail_foot, rail_pier_site};
use crate::scene::riverside::water_level;
use crate::scene::way::{gap_at, siding_at};

// OSM 272810686 (timber cycleway), 1086379961 (Yangsu railway
// bridge). The old alignment runs obliquely south of the new railway.
// Keep its end points independent of the direction the train is taking.
// Drone views z-pLJKqOJSA 01:08–01:56 show three long truss spans,
// shorter plate girders on each bank and the lower deck of the old line.
fn yangsu_cycleway(b: &Batch, pool: f64) {
    let x0 = 29639.14;
    let z0 = 1516.7;
    let dx = 30169.33 - x0;
    let dz = 1765.62 - z0;
    let length = js::hypot(&[dx, dz]);
    let yaw = js::atan2(-dx, -dz);
    let ux = dx / length;
    let uz = dz / length;
    let point = |d: f64, x: f64, y: f64| Vector3::new(x0 + d * ux - x * uz, pool + 10.8 + y, z0 + d * uz + x * ux);
    let box_ = |key: Mat, d: f64, x: f64, y: f64, w: f64, h: f64, l: f64, col: u32| {
        let p = point(d, x, y);
        b.block(key, p.x, p.y, p.z, w, h, l, col, yaw);
    };
    let chord = 0x95624b;
    let web = 0xb8886a;
    let beam = |a: f64, x: f64, y: f64, z: f64, u: f64, v: f64, r: f64, color: u32| {
        b.rod(Mat::PAINT, point(a, x, y), point(z, u, v), r, color, r * 2.2)
    };
    let short = length / 18.;
    for span in js::range_to(0., 15.) {
        let through = span >= 6. && span < 9.;
        let a = short * (span + js::min(3., js::max(0., span - 6.)));
        let thick = span >= 6. && span <= 9.;
        let width = if thick { 5.9 } else { 4.6 };
        box_(Mat::CEMENT, a, 0., -6.66, width, 10.2, if thick { 3.05 } else { 2.02 }, 0x97826d);
        box_(Mat::CEMENT, a, 0., -2.06, width + 0.46, 0.59, if thick { 3.52 } else { 2.36 }, 0xb1997d);
        box_(Mat::COLUMN, a, 0., -10.42, width + 0.32, 1.58, if thick { 3.37 } else { 2.28 }, 0x544c44);
        if span == 15. {
            break;
        }
        let run = short * (if through { 2. } else { 1. });
        let mid = a + run / 2.;
        box_(Mat::BASE, mid, 0., -0.19, 3.93, 0.32, run, 0x87664f);
        box_(Mat::PAINT, mid, 0.59, -0.021, 2.31, 0.026, run, 0x8d5140);
        box_(Mat::PAINT, mid, -0.59, -0.015, 0.058, 0.022, run, 0xd8c6a1);
        for side in [-1., 1.] {
            let x = side * 2.25;
            box_(Mat::PAINT, mid, x, -0.9, 0.32, 1.74, run - 0.08, chord);
            box_(Mat::PAINT, mid, x, -1.71, 0.51, 0.17, run - 0.08, 0x5c4036);
            box_(Mat::STEEL, mid, side * 1.86, 0.97, 0.069, 0.092, run, 0x795648);
            for j in js::range(0., (if through { 20. } else { 10. })) {
                let d = a + j * short / 10.;
                box_(Mat::PAINT, d, x, -0.83, 0.51, 1.74, 0.095, 0x765042);
                box_(Mat::STEEL, d, side * 1.86, 0.43, 0.064, 1.12, 0.064, 0x63463d);
            }
            if !through {
                continue;
            }
            let pitch = (run - 2.) / 12.;
            let top = 7.41;
            box_(Mat::PAINT, mid, x, top, 0.39, 0.46, 10. * pitch + 0.22, web);
            for j in js::range(0., 12.) {
                let d = a + 1. + j * pitch;
                beam(
                    d,
                    x,
                    if j % 2. != 0. { top } else { 0. },
                    d + pitch,
                    x,
                    if j % 2. != 0. { 0. } else { top },
                    0.157,
                    if j % 2. != 0. { chord } else { 0xc09a79 },
                );
                if j % 2. != 0. {
                    box_(Mat::PAINT, d, x, top, 0.48, 0.61, 0.67, 0xc4a284);
                    if side == 1. {
                        box_(Mat::PAINT, d, 0., top, 4.55, 0.23, 0.26, web);
                    }
                    if j < 11. {
                        beam(d, x, top, d + 2. * pitch, -x, top, 0.089, web);
                    }
                }
            }
        }
    }
    // Short embankments tie the timber deck into the riverbanks.
    for s in [-1., 1.] {
        let d = if s < 0. { 0. } else { length };
        box_(Mat::CEMENT, d + s * 17., 0., -6.27, 5.25, 12.38, 34., 0x85806e);
        box_(Mat::BASE, d + s * 17., 0., -0.076, 3.7, 0.15, 34., 0x926754);
    }
}

// VmzRvikYsO0 01:58–02:14. Depth of the concrete box increases
// towards the piers. The deck, parapets and contact wire are in way.ts.
fn girder(b: &Batch, start: f64, end: f64, bays: f64, pool: f64, long: bool) {
    let c = &b.course;
    let rise = if long { 3.16 } else { 0. };
    let depth = |fraction: f64| 2.85 + rise * js::pow((2. * fraction - 1.), 2.);
    let step = (end - start) / bays;
    for i in js::range_to(0., bays) {
        let a = start + i * step;
        let centre = gap_at(c, a) / 2.;
        let water = pool - b.frame(a).y;
        let top = -depth(0.);
        if i != 0. || long {
            b.box_(Mat::CEMENT, a, centre, top - 0.68, 7.57, 0.98, 3.83, 0xc3c0b0);
            let bottom = water + 0.38;
            let h = top - 1.14 - bottom;
            b.box_(Mat::COLUMN, a, centre, bottom + h * 0.5, 6.08, h, 3.12, 0xada997);
            b.box_(Mat::CEMENT, a, centre, water - 0.12, 8.3, 1.69, 5.08, 0x958f82);
            b.box_(Mat::CEMENT, a, centre, water - 0.41, 8.41, 1.12, 5.19, 0x595951);
            for s in [-1., 1.] {
                b.box_(Mat::STEEL, a, centre + s * 2.42, top - 0.094, 1.04, 0.21, 1.62, 0x5c5b55);
            }
        }
        if i == bays {
            break;
        }
        let n = if long { 16. } else { 6. };
        for j in js::range(0., n) {
            let d = a + step * (j + 0.5) / n;
            let x = gap_at(c, d) / 2.;
            let len = (step / n).abs() + 0.12;
            let y0 = depth(j / n);
            let y1 = depth((j + 1.) / n);
            let y = (y0 + y1) * 0.5;
            b.box_(Mat::CEMENT, d, x, -1.27, 10.95, 0.58, len, 0xcac6b8);
            b.box_(Mat::CEMENT, d, x, -(y + 1.38) * 0.5, 6.86, y - 1.38, len, 0xb8b6aa);
            let angle = js::atan((y0 - y1) * n / step);
            b.box_r(Mat::CEMENT, d, x, -y + 0.03, 7.05, 0.38, js::hypot(&[len, y0 - y1]), 0xa9a699, 0., angle, 0.);
            for s in [-1., 1.] {
                b.box_(Mat::CEMENT, d, x + s * 5.26, -0.84, 0.44, 0.74, len, 0xb4b1a3);
                b.box_r(Mat::CEMENT, d, x + s * 4.18, -1.63, 1.83, 0.33, len, 0xbab7ac, 0., 0., s * 0.26);
            }
        }
    }
}

pub fn jungang_bridge(b: &Batch, start: f64, end: f64) -> bool {
    let c = &b.course;
    if c.line.code != "Kc" {
        return false;
    }
    let Some(station) = c.stations.iter().find(|s| s.stop.code == "K129") else { return false };
    let at = |metres: f64| station.d + c.dir * metres;
    let mid = ((start + end) * 0.5 - station.d) * c.dir;
    let pool = water_level(c, start, end);
    if mid > 0. && mid < 1800. {
        // OSM 1068400373, 399017635 and 587566325 projected along
        // the modelled course. Span counts and depths are visual estimates.
        girder(b, at(310.), at(1048.), 8., pool, true);
        girder(b, at(1048.), at(1466.), 9., pool, false);
        yangsu_cycleway(b, pool);
        return true;
    }
    if mid < 0. && mid > -1600. {
        // The western valley viaduct begins at the tunnel mouth. The
        // water rectangle continues west into the hillside behind it.
        let mouth = c.track.zones.iter().find(|[d, buried, _]| {
            c.dir * (d - station.d) < -900. && c.dir * (d - station.d) > -1350. && *buried == (if c.dir == 1. { 0. } else { 1. })
        });
        let Some(mouth) = mouth else { return false };
        girder(b, mouth[0], at(-350.), 20., pool, false);
        return true;
    }
    false
}

pub fn jungang_viaduct(b: &Batch, start: f64, end: f64) -> bool {
    let c = &b.course;
    let mid = (start + end) / 2.;
    if (c.line.code != "Kc" && c.line.code != "Kf") || c.tunnel(mid) {
        return false;
    }
    let decks = rail_decks(c);
    let deck = decks.iter().find_map(|q| Some((q.a, q.z, q.span.filter(|s| *s != 0.)?)).filter(|q| mid >= q.0 && mid < q.1));
    let Some((a, z, span)) = deck else {
        // The river bitmap starts east of the actual west abutment.
        let st = c.nearest(mid);
        let offset = c.dir * (mid - st.d);
        return st.stop.code == "K129" && offset >= 310. && offset <= 440.;
    };
    // The upper slabs under each track and the parapets come from way.ts.
    // Tie the slabs together across the full width of any passing loops.
    let width = |d: f64| gap_at(c, d) + 5.76 - 2. * js::min(0., siding_at(c, d));
    let centre = |d: f64| gap_at(c, d) / 2.;
    b.sweep_with(
        Mat::CEMENT,
        start,
        end,
        &[P(-0.5, -1.56), P(-0.5, -1.19), P(0.5, -1.19), P(0.5, -1.56), P(-0.5, -1.56)],
        0xbfbeb6,
        2.,
        3.,
        Sweep { shift: Some(&centre), stretch: Some(&width), ..Sweep::default() },
    );
    for side in [-1., 1.] {
        let edge = |d: f64| centre(d) + side * (width(d) / 2. - 0.23);
        b.sweep_with(
            Mat::CEMENT,
            start,
            end,
            &[P(-0.18, -1.32), P(-0.18, -0.42), P(0.18, -0.42), P(0.18, -1.32)],
            0xaca99f,
            2.,
            3.,
            Sweep { shift: Some(&edge), ..Sweep::default() },
        );
        b.sweep_with(
            Mat::STEEL,
            start,
            end,
            &[P(-0.21, -0.56), P(-0.21, -0.46), P(0.21, -0.46), P(0.21, -0.56)],
            0x8b9292,
            1.,
            3.,
            Sweep { shift: Some(&edge), ..Sweep::default() },
        );
    }
    for d in [start, end] {
        if d == a || d == z {
            rail_abutment(b, d, centre(d), width(d), true);
        }
    }
    let mut i = js::max(1., ((start - 12. - a) / span).ceil());
    'spans: while a + i * span < end + 12. {
        'next: {
            let s = a + i * span;
            if s >= z - 0.01 {
                break 'spans;
            }
            let w = width(s);
            let count = js::max(1., js::round(w / 8.));
            let bearings: Vec<f64> = js::range(0., count).map(|j| w * ((j + 0.5) / count - 0.5)).collect();
            let Some(PierSite { d, posts }) = rail_pier_site(c, s, &centre, &bearings) else { break 'next };
            if d < start || d >= end {
                break 'next;
            }
            let x = centre(d);
            let half = width(d) / 2. - 0.29;
            let left = js::min(-half, posts[0] - 1.92);
            let right = js::max(half, posts[posts.len() - 1] + 1.92);
            let estimate = js::max(4.1, b.frame(d).y - c.surface_level(d) + 1.5);
            b.box_(Mat::CEMENT, d, x + (left + right) * 0.5, -2.1, right - left, 0.94, 2.14, 0xbcb7a9);
            for offset in posts.iter().copied() {
                let at = x + offset;
                let h = js::max(0.5, -2.56 - rail_foot(c, d, at, -2.56 - estimate, 2.25, 1.84));
                b.box_(Mat::COLUMN, d, at, -2.56 - h / 2., 2.25, h, 1.84, 0x9f9c91);
                b.box_(Mat::CEMENT, d, at, -2.76, 3.72, 0.49, 1.94, 0xb3ae9f);
            }
            for at in bearings.iter().copied() {
                for side in [-1., 1.] {
                    b.box_(Mat::STEEL, d, x + at + side * 1.19, -1.58, 0.74, 0.18, 0.95, 0x565958);
                }
            }
        }
        i += 1.;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};
    use crate::scene::guro_yard::fixture::drawn;
    use crate::scene::gyeongwon_yard::fixture::{course, each_chunk};

    #[test]
    fn same_as_web() {
        check("scene/jungang", |_, input| {
            let c = course(input);
            let decks = rail_decks(&c);
            let decks: Vec<_> = decks.iter().filter(|q| q.span.is_some_and(|s| s != 0.)).collect();
            let st = c.stations.iter().find(|s| s.stop.code == "K129");
            let mut hits: Vec<Value> = vec![];
            let mut bridges: Vec<Value> = vec![];
            let at = |m: f64| st.unwrap().d + c.dir * m;
            if st.is_some() {
                for (u, v) in [(310., 1466.), (-900., -350.), (3000., 3100.)] {
                    bridges.push(drawn(&c, |b| hits.push(jungang_bridge(b, js::min(at(u), at(v)), js::max(at(u), at(v))).into())));
                }
            }
            let every = decks.len().div_ceil(6).max(1);
            let mut viaduct: Vec<Value> = vec![];
            for q in decks.iter().step_by(every) {
                viaduct.extend(each_chunk(&c, q.a, js::min(q.z, q.a + 240.), 60., |b, a, z| {
                    hits.push(jungang_viaduct(b, a, js::min(z, q.z)).into())
                }));
            }
            let bank = match st {
                Some(_) => drawn(&c, |b| hits.push(jungang_viaduct(b, at(370.) - 20., at(370.) + 20.).into())),
                None => Value::Null,
            };
            Value::object([("hits", hits.into()), ("bridges", bridges.into()), ("viaduct", viaduct.into()), ("bank", bank)])
        });
    }
}

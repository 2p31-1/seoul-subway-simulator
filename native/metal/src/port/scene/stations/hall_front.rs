//! src/scene/stations/hall-front.ts
use super::gyeongin_halls::{Crown, Hall, Portal};
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::{Batch, HALF, P, Sweep, WHITE};

const PANEL: Mat = mat("front-panel");
/// Street front below a hall over the tracks: glazed bays between piers, and
///  doors under a blue name band in the middle bays. Soyosan (#25122), Deokgye
///  (#24936), Seokgye (#28298), Baegun (#25133) and Singil (#24478).
///  `x` is the wall and s points to the street.
pub fn hall_front(b: &Batch, a: f64, z: f64, x: f64, s: f64, hall: &Hall, axis: &dyn Fn(f64) -> f64, band: Option<Mat>) {
    let low = -1.7;
    let high = 1.2;
    let mid = (a + z) / 2.;
    let n = js::max(1., js::floor((z - a - 3.) / 4.6));
    b.sweep_with(
        Mat::CEMENT,
        a + 0.6,
        z - 0.6,
        &[P(x + s * 0.06, low - 0.5), P(x + s * 0.06, low + 0.02)],
        0x8f8c85,
        2.4,
        8.,
        Sweep { shift: Some(&axis), ..Default::default() },
    );
    for i in js::range_to(0., n) {
        let d = mid + (i - n / 2.) * 4.6;
        b.box_(PANEL, d, axis(d) + x + s * 0.06, (low + high) / 2., 0.24, high - low, 0.62, hall.wall);
    }
    // A door bay lies on the centre line of the front.
    let centre = if n % 2. != 0. { mid } else { mid + 2.3 };
    for i in js::range(0., n) {
        let d = mid + (i - (n - 1.) / 2.) * 4.6;
        let q = axis(d) + x + s * 0.05;
        let door = js::abs(d - centre) < 0.1;
        for y in [low + 0.05, high - 0.05, if door { low + 2.2 } else { low + 0.75 }] {
            b.box_(Mat::STEEL, d, q, y, 0.09, 0.08, 3.98, 0x9ba1a3);
        }
        for &o in if door { &[-1.96, -1.2, 0., 1.2, 1.96][..] } else { &[-1.96, -0.66, 0.66, 1.96] } {
            b.box_(Mat::STEEL, d + o, q, (low + high) / 2., 0.09, high - low, 0.07, 0x9ba1a3);
        }
        if door {
            for o in [-0.12, 0.12] {
                b.box_(Mat::STEEL, d + o, q + s * 0.08, low + 1.05, 0.03, 0.5, 0.03, 0xd7dbdc);
            }
        }
    }
    if let Some(form) = &hall.portal {
        portal(b, centre, axis(centre) + x, s, low, form, band);
        return;
    }
    let Some(band) = band else { return };
    let q = axis(centre) + x + s * 1.12;
    b.box_(Mat::PAINT, centre, q, 2.36, 0.16, 1.02, 8.2, 0xb9bebf);
    b.face(band, centre, q + s * 0.092, 2.36, 8.06, 0.94, s * HALF, WHITE, 0.);
}
/// Porch in front of the doors: two piers, a lintel with the name band and a
///  crown. Jungdong (#25332, #30891) has a mint arch, Bugae (#18974, #28226)
///  brown stone under a white glazed barrel, Onsu (#28296, #28299) a tiled
///  gable. The depth and the width are estimates.
fn portal(b: &Batch, d: f64, x: f64, s: f64, low: f64, form: &Portal, band: Option<Mat>) {
    let &Portal { paint, crown, fill } = form;
    let deep = 2.1;
    let half = 4.75;
    let under = 1.55;
    let top = 2.75;
    let q = x + s * deep;
    let key = if crown == Crown::Arch { Mat::BASE } else { PANEL };
    for k in [-1., 1.] {
        b.box_(key, d + k * half, q - s * 0.32, (low + under) / 2., 0.62, under - low, 0.74, paint);
        b.box_(Mat::BASE, d + k * half, q - s * 0.32, low + 0.12, 0.68, 0.24, 0.8, 0x4a4643);
    }
    b.box_(key, d, q - s * 0.3, (under + top) / 2., 0.6, top - under, half * 2. + 0.74, paint);
    for k in [-1., 1.] {
        b.box_(key, d + k * (half + 0.07), x + s * (deep - 0.6) / 2., (under + top) / 2., deep - 0.6, top - under, 0.6, paint);
    }
    b.box_(Mat::BASE, d, x + s * deep / 2., top + 0.07, deep + 0.16, 0.14, half * 2. + 0.9, 0x9d9a93);
    b.box_(Mat::BASE, d, x + s * deep / 2., under - 0.03, deep - 0.5, 0.06, half * 2. - 0.6, 0xc9c5ba);
    for k in [-2.6, 0., 2.6] {
        b.box_(Mat::LAMP, d + k, x + s * deep / 2., under - 0.075, 0.9, 0.04, 0.3, 0xfff4dd);
    }
    // The crown is an extruded outline standing on the lintel.
    let n = if crown == Crown::Gable { 2. } else { 12. };
    let r = if crown == Crown::Gable { 2.7 } else { 2.35 };
    let rise = if crown == Crown::Gable { 1.75 } else { 2.35 };
    let at = |i: f64, k: f64| {
        if crown == Crown::Gable {
            [d + (i - 1.) * r * k, top + 0.14 + (if i == 1. { rise * k } else { 0. })]
        } else {
            [d - r * k * js::cos(PI * i / n), top + 0.14 + rise * k * js::sin(PI * i / n)]
        }
    };
    let back = if crown == Crown::Barrel { x } else { q - s * 0.62 };
    for (face, k, colour, key) in
        [(q, 1., paint, key), (q + s * 0.02, 0.72, fill, if crown == Crown::Barrel { Mat::GLASS } else { Mat::BASE })]
    {
        for i in js::range(0., n) {
            if crown == Crown::Gable && k < 1. {
                continue;
            }
            let [u0, y0] = at(i, k);
            let [u1, y1] = at(i + 1., k);
            let foot = top + 0.14;
            let p = [b.coord(u0, face, foot), b.coord(u1, face, foot), b.coord(u1, face, y1), b.coord(u0, face, y0)];
            if s > 0. {
                b.quad(key, p[0], p[1], p[2], p[3], colour, 2.4);
            } else {
                b.quad(key, p[1], p[0], p[3], p[2], colour, 2.4);
            }
        }
    }
    for i in js::range(0., n) {
        let [u0, y0] = at(i, 1.);
        let [u1, y1] = at(i + 1., 1.);
        b.quad(
            Mat::BASE,
            b.coord(u0, q, y0),
            b.coord(u1, q, y1),
            b.coord(u1, back, y1),
            b.coord(u0, back, y0),
            if crown == Crown::Barrel { fill } else { paint },
            2.4,
        );
        b.quad(
            Mat::BASE,
            b.coord(u1, q, y1),
            b.coord(u0, q, y0),
            b.coord(u0, back, y0),
            b.coord(u1, back, y1),
            if crown == Crown::Barrel { fill } else { paint },
            2.4,
        );
    }
    if crown != Crown::Barrel {
        for i in js::range(0., n) {
            let [u0, y0] = at(i, 1.);
            let [u1, y1] = at(i + 1., 1.);
            let foot = top + 0.14;
            let p = [b.coord(u0, back, foot), b.coord(u1, back, foot), b.coord(u1, back, y1), b.coord(u0, back, y0)];
            if s > 0. {
                b.quad(key, p[1], p[0], p[3], p[2], paint, 2.4);
            } else {
                b.quad(key, p[0], p[1], p[2], p[3], paint, 2.4);
            }
        }
    }
    if let Some(band) = band {
        b.face(band, d, q + s * 0.012, (under + top) / 2., 8.06, 0.94, s * HALF, WHITE, 0.);
    }
}
/// Street stairs under a glazed barrel, running down beside the building:
///  Sinimun (#18967), Hankuk Univ. of Foreign Studies (#18968), Wolgye
///  (#20242), Baegun (#18975, #25335), Dohwa (#18943, #18945), Ganseok (#18554,
///  #18942) and Juan (#19391, #25958). `top` is the
///  upper end, `way` the running sense downhill.
pub fn barrel_stair(b: &Batch, top: f64, way: f64, x: f64, s: f64, high: f64, hall: &Hall, axis: &dyn Fn(f64) -> f64, band: Option<Mat>) {
    let inner = 0.3;
    let outer = 3.9;
    let low = -1.7;
    let half = (outer - inner) / 2.;
    let middle = (outer + inner) / 2.;
    let flights = 3.;
    let steps = js::round((high - low) / flights / 0.168);
    let rise = (high - low) / flights / steps;
    let go = 0.3;
    let rest = 1.5;
    let at = |t: f64, u: f64, y: f64| b.coord(top + way * t, axis(top + way * t) + x + s * u, y);
    // Nodes of the walking line, from the landing at the hall downwards.
    let mut nodes = vec![[0., high], [1.6, high]];
    for k in js::range(0., flights) {
        let [t, y] = nodes[nodes.len() - 1];
        for i in js::range(0., steps) {
            b.box_(
                Mat::GRANITE,
                top + way * (t + (i + 0.5) * go),
                axis(top + way * (t + (i + 0.5) * go)) + x + s * middle,
                y - (i + 1.) * rise - 0.02 + rise / 2.,
                outer - inner - 0.3,
                rise,
                go + 0.02,
                0xb7b3aa,
            );
        }
        nodes.push([t + steps * go, y - steps * rise]);
        if k < flights - 1. {
            nodes.push([t + steps * go + rest, y - steps * rise]);
        }
    }
    let arch = [0., 1., 2., 3., 4., 5., 6., 7., 8.].map(|i| {
        let a = PI * i / 8.;
        [middle - half * js::cos(a), 2.2 + 1.15 * js::sin(a)]
    });
    let frame = 0xdde1dd;
    let roof = hall.porch.unwrap();
    let rib = |t: f64, y: f64, r: f64| {
        for w in arch.windows(2) {
            b.rod(Mat::PAINT, at(t, w[0][0], y + w[0][1]), at(t, w[1][0], y + w[1][1]), r, frame, 0.);
        }
        for u in [inner, outer] {
            b.rod(Mat::PAINT, at(t, u, y - 0.25), at(t, u, y + 2.2), r, frame, 0.);
        }
    };
    for pair in nodes.windows(2) {
        let ([p, h], [q, g]) = (pair[0], pair[1]);
        let n = js::max(1., js::round((q - p) / 1.7));
        for j in js::range(0., n) {
            let t0 = p + (q - p) * j / n;
            let t1 = p + (q - p) * (j + 1.) / n;
            let y0 = h + (g - h) * j / n;
            let y1 = h + (g - h) * (j + 1.) / n;
            for w in arch.windows(2) {
                b.quad(
                    Mat::GLASS,
                    at(t0, w[0][0], y0 + w[0][1]),
                    at(t1, w[0][0], y1 + w[0][1]),
                    at(t1, w[1][0], y1 + w[1][1]),
                    at(t0, w[1][0], y0 + w[1][1]),
                    roof,
                    1.,
                );
            }
            for u in [inner, outer] {
                b.quad(PANEL, at(t0, u, y0 - 0.42), at(t1, u, y1 - 0.42), at(t1, u, y1 + 0.95), at(t0, u, y0 + 0.95), hall.wall, 2.4);
                b.quad(Mat::GLASS, at(t0, u, y0 + 0.95), at(t1, u, y1 + 0.95), at(t1, u, y1 + 2.2), at(t0, u, y0 + 2.2), roof, 1.);
            }
            b.quad(
                Mat::CEMENT,
                at(t0, inner, y0 - 0.42),
                at(t1, inner, y1 - 0.42),
                at(t1, outer, y1 - 0.42),
                at(t0, outer, y0 - 0.42),
                0x8f8c86,
                2.4,
            );
            rib(t0, y0, 0.045);
        }
        if q - p < 2. {
            b.box_(
                Mat::GRANITE,
                top + way * (p + q) / 2.,
                axis(top + way * (p + q) / 2.) + x + s * middle,
                h - 0.06,
                outer - inner - 0.1,
                0.12,
                q - p + 0.06,
                0xb7b3aa,
            );
        }
        // Two posts carry each landing above the street.
        if q - p < 2. && h > 1. {
            for u in [inner + 0.3, outer - 0.3] {
                let d = top + way * (p + q) / 2.;
                b.box_(Mat::CEMENT, d, axis(d) + x + s * u, (h - 0.4 - 3.4) / 2., 0.42, h - 0.4 + 3.4, 0.42, 0xb3b0a8);
            }
        }
    }
    // The upper end is closed; the mouth carries a stouter hoop and the name.
    let [end, foot] = nodes[nodes.len() - 1];
    b.quad(
        PANEL,
        at(0., inner, high - 0.42),
        at(0., outer, high - 0.42),
        at(0., outer, high + 2.2),
        at(0., inner, high + 2.2),
        hall.wall,
        2.4,
    );
    for w in arch.windows(2) {
        b.quad(
            Mat::GLASS,
            at(0., middle, high + 2.2),
            at(0., middle, high + 2.2),
            at(0., w[1][0], high + w[1][1]),
            at(0., w[0][0], high + w[0][1]),
            roof,
            1.,
        );
    }
    rib(end, foot, 0.13);
    let Some(band) = band else { return };
    let d = top + way * (end + 0.02);
    let q = axis(d) + x + s * middle;
    b.box_(Mat::PAINT, d, q, foot + 2.42, 3.46, 0.46, 0.1, 0xb9bebf);
    b.face(band, d + way * 0.06, q, foot + 2.42, 3.36, 0.392, if way > 0. { PI } else { 0. }, WHITE, 0.);
}

//! src/scene/sindorim.ts
use super::platform_details::platform_details;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, HALF, P, PI, WHITE};
use crate::scene::guro_yard::guro_layout;
use crate::scene::open_station::Apron;
use crate::scene::signs::Signs;

const HALF_LENGTH: f64 = 105.;
const METAL: u32 = 0xadb5bb;
const STEEL: u32 = 0x68727a;
const STONE: u32 = 0xbbbbb5;
const NAVY: u32 = 0x25498c;
// OSM ways 315166232, 315166263, 315166262 and 624851874. The latter
// two share an edge. Road 1 runs BETWEEN the two single-faced platforms.
// Use the actual player-relative offsets, including the express variants.
pub fn sindorim_aprons(c: &Course, st: &Platform) -> Vec<Apron> {
    let p = guro_layout(c, st.d).unwrap().positions;
    let s = c.dir;
    let e = st.edge;
    let span = |a: f64, b: f64, fence: f64| Apron { left: js::min(a, b), right: js::max(a, b), fence };
    vec![
        span(p[0] + s * e, p[0] + s * 13.18, s),
        span(p[0] - s * (e + 0.23), p[2] + s * e, s),
        span(p[4] - s * e, p[7] + s * e, 0.),
    ]
}

// The two older slabs continue east under the roads toward Yeongdeungpo.
// Beyond the closures there are no service doors or passenger canopies.
// Esri World Imagery z18/223471–2/101568. Endpoints and widths estimated.
fn ends(b: &Batch, st: &Platform, p: &Apron, i: f64, f: f64) {
    let s = b.course.dir;
    let mid = (p.left + p.right) / 2.;
    let w = p.right - p.left;
    for end in [-1., 1.] {
        let d = st.d + end * s * HALF_LENGTH;
        b.box_(Mat::CEMENT, d, mid, (f - 0.41) / 2., w, f + 0.41, 0.16, 0x797b78);
        for h in [0.19, 0.71, 1.21] {
            b.box_(Mat::STEEL, d, mid, f + h, w, 0.055, 0.063, METAL);
        }
        for j in (0..=8).map(f64::from) {
            b.box_(Mat::STEEL, d, mid + (w - 0.12) * (j / 8. - 0.5), f + 0.62, 0.068, 1.24, 0.066, STEEL);
        }
    }
    if i == 0. {
        // Platform 1 overhangs the northern retaining wall of the track bed.
        let outside = (if s > 0. { p.right } else { p.left }) - s * 0.16;
        b.sweep(
            Mat::CEMENT,
            st.d - HALF_LENGTH,
            st.d + HALF_LENGTH,
            &[P(outside, -6.1), P(outside, 0.3), P(outside - s * 0.31, 0.3), P(outside - s * 0.31, -6.1)],
            0x979998,
            2.,
            3.2,
        );
        for d in [st.d - HALF_LENGTH, st.d + HALF_LENGTH] {
            b.box_(Mat::CEMENT, d, mid, -3.245, w, 5.69, 0.16, 0x797b78);
        }
        for t in js::through(-100., 100., 10.) {
            b.box_(Mat::CEMENT, st.d + t, mid, -1.27, w, 1.81, 0.77, 0x888988);
        }
        return;
    }
    let a = st.d - HALF_LENGTH * s;
    let z = st.d - 231. * s;
    let l = p.left + 0.33;
    let r = p.right - 0.33;
    b.sweep(
        Mat::CEMENT,
        js::min(a, z),
        js::max(a, z),
        &[P(l, -0.47), P(l, f - 0.14), P(r, f - 0.14), P(r, -0.47)],
        0x84857f,
        2.3,
        3.2,
    );
    for j in (1..=6).map(f64::from) {
        let d = a - s * j * 18.;
        for x in [l + 0.22, r - 0.22] {
            b.box_(Mat::CEMENT, d, x, f + 0.035, 0.24, 0.35, 0.28, 0x979790);
        }
    }
    b.box_(Mat::CEMENT, z, mid, (f - 0.55) / 2., r - l, f + 0.27, 0.13, 0x787977);
}

// Silver door heads on one side of the up local, a grey fence with blue
// and yellow inserts on the other. Incheon -> Yeoncheon, 52:50–53:05.
// https://www.youtube.com/watch?v=vVKWyFbRGKY&t=3170s
fn back_wall(b: &Batch, st: &Platform, p: &Apron, i: f64, f: f64) {
    if p.fence == 0. {
        return;
    }
    let a = st.d - HALF_LENGTH;
    let z = st.d + HALF_LENGTH;
    let s = p.fence;
    let x = (if s > 0. { p.right } else { p.left }) - s * 0.095;
    b.sweep(
        Mat::BASE,
        a,
        z,
        &[P(x - s * 0.07, f), P(x - s * 0.07, f + 1.28), P(x + s * 0.07, f + 1.28), P(x + s * 0.07, f)],
        0x838b92,
        1.,
        3.2,
    );
    let height = if i != 0. { 2.09 } else { 3.23 };
    b.sweep(Mat::GLASS, a, z, &[P(x, f + 1.28), P(x, f + height)], 0x89aeb6, 1., 3.2);
    for h in [1.28, height] {
        b.sweep(
            Mat::STEEL,
            a,
            z,
            &[P(x - 0.09, f + h), P(x - 0.08, f + h + 0.08), P(x + 0.09, f + h + 0.08), P(x + 0.09, f + h)],
            METAL,
            1.,
            3.2,
        );
    }
    for j in (0..84).map(f64::from) {
        let d = a + 2.5 * j;
        b.box_(Mat::STEEL, d, x, f + height / 2., 0.19, height, 0.071, METAL);
        if i != 0. {
            b.box_(Mat::PAINT, d + 1.25, x, f + 1.72, 0.047, 0.67, 2.41, if j % 4. == 0. { 0xe1bf47 } else { NAVY });
        }
    }
}

// One ascending stair and a glazed lift core per platform. Keep the roof
// and the bridge slab open above the stairs.
fn access(b: &Batch, st: &Platform, x: f64, f: f64, labels: &Signs) {
    let s = b.course.dir;
    let at = |t: f64| st.d + t * s;
    let start = -24.;
    let length = 15.;
    let rise = 8.32 - f;
    for j in (0..44).map(f64::from) {
        let h = rise * (j + 1.) / 44.;
        let d = at(start + (j + 0.5) * length / 44.);
        b.box_(Mat::CEMENT, d, x, f + h * 0.5, 2.72, h, length / 44. + 0.002, STONE);
        b.box_(Mat::STEEL, d - s * 0.14, x, f + h, 2.72, 0.025, 0.068, STEEL);
    }
    for o in [-1., 1.] {
        let q = x + o * 1.39;
        for y in [0.28, 0.96] {
            b.rod(Mat::STEEL, b.coord(at(start), q, f + y), b.coord(at(start + length), q, 8.32 + y), 0.043, METAL, 0.);
        }
        for j in (0..=14).map(f64::from) {
            b.box_(Mat::STEEL, at(start + length * j / 14.), q, f + 0.51 + rise * j / 14., 0.051, 1.01, 0.05, STEEL);
        }
        b.box_(Mat::STEEL, at(start - 1.), x + o * 0.89, 4.13, 0.043, 1.04, 0.043, METAL);
        b.box_(Mat::STEEL, at(1.6), x + o * 1.23, 4.78, 0.132, 7.16, 2.45, METAL);
    }
    b.box_(Mat::RUBBER, at(start - 1.), x, f + 2.38, 2.64, 0.63, 0.13, 0x192537);
    b.face(labels.exit, at(start - 1.08), x, f + 2.38, 2.55, 0.58, if s > 0. { 0. } else { PI }, WHITE, 0.);
    b.box_(Mat::BUMPS, at(start - 1.28), x, f + 0.017, 2.76, 0.031, 0.33, WHITE);
    b.box_(Mat::GLASS, at(1.6), x, 4.78, 2.35, 7.16, 2.36, 0x73939f);
    for o in [-1., 1.] {
        b.box_(Mat::STEEL, at(2.82), x + o * 0.54, f + 1.06, 1.065, 2.12, 0.052, 0x878e93);
        for h in [2.23, 4.08, 5.86] {
            b.box_(Mat::BASE, at(1.6), x, f + h, 2.48, 0.087, 2.52, STEEL);
        }
    }
}

fn canopy(b: &Batch, st: &Platform, p: &Apron, f: f64, labels: &Signs, bench: &dyn Fn(f64, f64, f64)) {
    let frame = platform_details(&b.course.line.code, &st.stop.code, 0.).ceiling.unwrap_or(STEEL);
    let s = b.course.dir;
    let x = (p.left + p.right) / 2.;
    let w = p.right - p.left;
    let active = js::min(js::abs(p.left - st.edge), js::abs(p.right + st.edge)) < 0.01;
    let at = |t: f64| st.d + t * s;
    let h = 4.98;
    for [u, v] in [[-HALF_LENGTH, -22.], [-8., HALF_LENGTH]] {
        let a = js::min(at(u), at(v));
        let z = js::max(at(u), at(v));
        for o in [-1., 1.] {
            let e = x + o * (w / 2. + 0.21);
            let l = x + o * (w / 2. - 1.21);
            b.sweep(
                Mat::BASE,
                a,
                z,
                &[P(x, h + 0.36), P(x, h + 0.56), P(e, h + 0.17), P(e, h), P(x, h + 0.36)],
                0x868b9b,
                2.,
                3.2,
            );
            for r in [0.28, 0.56, 0.84] {
                let q = x + (e - x) * r;
                let y = h + 0.56 - 0.39 * r;
                b.sweep(
                    Mat::STEEL,
                    a,
                    z,
                    &[P(q - 0.029, y), P(q - 0.025, y + 0.044), P(q + 0.025, y + 0.044), P(q + 0.029, y)],
                    METAL,
                    1.,
                    3.2,
                );
            }
            b.sweep(Mat::STEEL, a, z, &[P(e, h + 0.18), P(e, h - 0.13), P(e - o * 0.17, h - 0.13)], METAL, 1., 3.2);
            b.sweep(Mat::PAINT, a, z, &[P(e + o * 0.009, h - 0.073), P(e + o * 0.009, h)], NAVY, 1., 3.2);
            let rail = e - o * 0.44;
            b.sweep(Mat::STEEL, a, z, &[P(rail - 0.045, h - 0.69), P(rail - 0.045, h - 0.62), P(rail + 0.045, h - 0.62), P(rail + 0.045, h - 0.69)], frame, 1., 3.2);
            let n = js::ceil((v - u) / 1.65);
            let joint = |j: f64| b.coord(at(u + (v - u) * j / n), rail, h - if j % 2. != 0. { 0.1 } else { 0.65 });
            for i in js::range(0., n) {
                b.rod(Mat::STEEL, joint(i), joint(i + 1.), 0.031, frame, 0.054);
            }
            b.sweep(
                Mat::BASE,
                a,
                z,
                &[P(l - 0.12, h - 0.19), P(l - 0.12, h - 0.26), P(l + 0.12, h - 0.26), P(l + 0.12, h - 0.19)],
                STEEL,
                1.,
                3.2,
            );
            for d in js::upto(a + 1.42, z, 2.91) {
                b.box_(Mat::LAMP, d, l, h - 0.29, 0.163, 0.047, 2.73, 0xe5ebf2);
            }
        }
    }
    // Closed roof flanks above the stairs.
    for o in [-1., 1.] {
        let l = x + o * 1.73;
        let r = x + o * (w / 2. + 0.21);
        b.sweep(
            Mat::BASE,
            st.d - 15. * s - 7.,
            st.d - 15. * s + 7.,
            &[P(l, h + 0.24), P(l, h + 0.45), P(r, h + 0.17), P(r, h), P(l, h + 0.24)],
            0x868b9b,
            1.,
            3.2,
        );
    }
    for t in js::through(-102., 102., 6.) {
        if t >= -24. && t <= 3. {
            continue;
        }
        let d = at(t);
        b.box_(Mat::STEEL, d, x, h - 0.066, w + 0.37, 0.175, 0.16, frame);
        b.box_(Mat::BASE, d, x, h + 0.134, 0.31, 0.35, 0.28, METAL);
        b.box_(Mat::PAINT, d, x, (f + h) / 2., 0.29, h - f, 0.35, 0xc2c0b8);
        b.box_(Mat::STEEL, d, x, f + 0.16, 0.45, 0.32, 0.47, STEEL);
        for o in [-1., 1.] {
            b.rod(Mat::STEEL, b.coord(d, x, h - 0.93), b.coord(d, x + o * 1.68, h - 0.14), 0.066, frame, 0.112);
            b.face(labels.pole, d, x + o * 0.15, f + 1.59, 0.34, 0.454, o * HALF, WHITE, 0.);
        }
        if t == 102. || t == -30. {
            continue;
        }
        let m = at(t + 3.);
        if t % 18. == 0. {
            b.box_(Mat::BASE, m, x, f + 2.58, 0.12, 0.79, 3.54, STEEL);
            for o in [-1., 1.] {
                b.box_(Mat::STEEL, m + o * 1.16, x, 4.43, 0.066, 1.32, 0.066, METAL);
                b.face(labels.name_for(o == st.side), m, x + o * 0.066, f + 2.58, 3.44, 0.717, o * HALF, WHITE, 0.);
            }
        } else if (t + 108.) % 18. == 6. {
            bench(m, x, js::or(p.fence, s));
        } else if active {
            let q = x - st.side * 1.67;
            let screen = (t + 108.) % 36. == 12.;
            b.box_(Mat::RUBBER, m, q, f + 2.55, 2.44, if screen { 0.74 } else { 0.55 }, 0.17, 0x202426);
            for o in [-1., 1.] {
                b.face(
                    if screen { labels.led } else { labels.platform },
                    m + o * 0.089,
                    q,
                    f + 2.55,
                    2.34,
                    if screen { 0.66 } else { 0.475 },
                    if o > 0. { PI } else { 0. },
                    WHITE,
                    0.,
                );
                b.box_(Mat::STEEL, m, q + o * 0.78, 4.42, 0.045, 1.35, 0.045, STEEL);
            }
        }
    }
}

// OSM 553675216. The glazed concourse spans all six roads. Its short
// elliptical upper volume and the longitudinal entrance on the southeast
// side are estimated from the aerial image and cab footage.
fn concourse(b: &Batch, st: &Platform, aprons: &[Apron], f: f64) {
    let s = b.course.dir;
    let at = |t: f64| st.d + t * s;
    let p = guro_layout(&b.course, st.d).unwrap().positions;
    let north = p[0] + s * 14.;
    let south = p[10] - s * 9.4;
    let x = (north + south) / 2.;
    let w = js::abs(south - north);
    let d = at(-9.5);
    let slab = |u: f64, v: f64, l: f64, r: f64| {
        b.box_(Mat::CEMENT, at((u + v) / 2.), (l + r) / 2., 7.89, js::abs(r - l), 0.86, v - u, STONE);
    };
    slab(-35., -24., north, south);
    slab(-8., 16., north, south);
    let mut last = north;
    for Apron { left, right, .. } in aprons {
        let m = (left + right) / 2.;
        slab(-24., -8., last, m + s * 1.59);
        last = m - s * 1.59;
        for t in [-30., 9.] {
            for o in [-1., 1.] {
                let q = m + o * 2.29;
                b.box_(Mat::CEMENT, at(t), q, (f + 7.46) / 2., 0.79, 7.46 - f, 0.84, STONE);
                b.box_(Mat::BASE, at(t), q, 7.13, 1.24, 0.66, 1.27, METAL);
            }
        }
    }
    slab(-24., -8., last, south);
    for t in [-34., -28., -6., 1., 8., 15.] {
        b.box_(Mat::STEEL, at(t), x, 7.27, w, 0.38, 0.45, STEEL);
    }
    b.box_(Mat::BASE, d, x, 13.44, w + 0.86, 0.52, 51.88, 0xbab9b2);
    for o in [-1., 1.] {
        let end = at(-9.5 + 25.5 * o);
        let out = s * o;
        b.box_(Mat::STEEL, end, x, 10.8, w, 4.98, 0.19, 0x446475);
        b.box_(Mat::GLASS, end + out * 0.14, x, 11.13, w, 3.87, 0.047, 0x799dad);
        b.box_(Mat::BASE, end + out * 0.18, x, 8.8, w, 0.96, 0.24, METAL);
        for h in [9.23, 12.99] {
            b.box_(Mat::STEEL, end + out * 0.22, x, h, w, 0.114, 0.15, METAL);
        }
        // Project the main bay fins and sun shelf out to the roof drip line.
        b.box_(Mat::PAINT, end + out * 0.31, x, 8.64, w, 0.22, 0.04, NAVY);
        b.box_(Mat::STEEL, end + out * 0.32, x, 11.74, w, 0.094, 0.24, STONE);
        for j in (0..=40).map(f64::from) {
            let main = j % 5. == 0.;
            let q = x + w * (j / 40. - 0.5);
            if main {
                b.box_(Mat::STEEL, end + out * 0.29, q, 11.11, 0.25, 3.83, 0.29, METAL);
            } else {
                b.box_(Mat::STEEL, end + out * 0.24, q, 11.11, 0.115, 3.83, 0.16, METAL);
            }
        }
        let side = x + o * w / 2.;
        b.box_(Mat::STEEL, d, side, 10.72, 0.32, 4.8, 51., 0x476777);
        for j in js::through(-24., 24., 2.) {
            b.box_(Mat::PAINT, d + j, side + o * 0.2, 10.72, 0.24, 4.93, 0.12, METAL);
        }
        b.box_(Mat::CEMENT, d, side, 3.28, 0.73, 8.44, 51., 0x9e9e99);
    }
    // An elliptical clerestory over the northern half of the concourse.
    let lantern = north - 11.7 * s;
    for j in (0..28).map(f64::from) {
        let a = j * PI / 14.;
        let z = (j + 1.) * PI / 14.;
        let point = |v: f64, y: f64| b.coord(d + 10.7 * js::sin(v), lantern + 13.1 * js::cos(v), y);
        b.rod(Mat::STEEL, point(a, 14.46), point(z, 14.46), 0.78, 0x647989, 0.227);
        b.rod(Mat::BASE, point(a, 15.23), point(z, 15.23), 0.14, STONE, 0.38);
        b.rod(Mat::STEEL, point(a, 13.65), point(a, 15.22), 0.085, METAL, 0.);
    }
    for i in (-24..=24).map(f64::from) {
        let span = 21.4 * js::sqrt(1. - js::pow(i / 24.5, 2.));
        b.box_(Mat::BASE, d, lantern + i * 0.535, 15.24, 0.545, 0.21, span, 0xcac9c0);
    }
    let wing = south + 4. * s;
    b.box_(Mat::BASE, at(34.), wing, 9.81, 7.93, 4.71, 36., 0x66808c);
    b.box_(Mat::CEMENT, at(34.), wing, 12.35, 8.33, 0.38, 36.37, STONE);
    // Continue the concourse sill and stripe along the entrance gallery.
    b.box_(Mat::BASE, at(34.), wing, 8.42, 8.01, 1.76, 36.04, METAL);
    b.box_(Mat::PAINT, at(34.), wing, 8.64, 8.03, 0.22, 36.08, NAVY);
    b.box_(Mat::STEEL, at(34.), wing, 11.74, 8.13, 0.114, 36.04, METAL);
    for i in js::through(17., 52., 2.) {
        b.box_(Mat::STEEL, at(i), wing, 9.82, 8.07, 4.71, 0.15, METAL);
    }
    for t in [21., 34., 49.] {
        b.box_(Mat::CEMENT, at(t), wing, 3.19, 1.12, 8.54, 1.19, STONE);
    }
}

pub fn sindorim_station(
    b: &Batch,
    st: &Platform,
    aprons: &[Apron],
    labels: &Signs,
    f: f64,
    _gap: f64,
    bench: &dyn Fn(f64, f64, f64),
) {
    for (i, p) in aprons.iter().enumerate() {
        let i = i as f64;
        ends(b, st, p, i, f);
        back_wall(b, st, p, i, f);
        access(b, st, (p.left + p.right) / 2., f, labels);
        canopy(b, st, p, f, labels, bench);
    }
    concourse(b, st, aprons, f);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::guro_yard::fixture::{KIT, bench, course, drawn, labels, platforms, station};

    #[test]
    fn same_as_web() {
        crate::oracle::check("scene/sindorim", |_, input| {
            let (c, f) = (course(input), input["f"].num());
            let st = station(&c, "140");
            let aprons = sindorim_aprons(&c, st);
            let model = drawn(&c, |b| sindorim_station(b, st, &aprons, &labels(&KIT), f, 0., &bench(b)));
            vec![platforms(&aprons), model].into()
        });
    }
}

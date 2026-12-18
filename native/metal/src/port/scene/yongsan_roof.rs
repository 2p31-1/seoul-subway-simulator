//! src/scene/yongsan-roof.ts
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, PI};

// The five open 8F pitches and two on 10F follow the aerial footprint.
// HDC Living Park opening notice 262 and PLAB Football stadium 27.
// The mesh spacing, roof services and the smaller Kc footprint are estimates.
pub fn yongsan_roof(b: &Batch, d: f64, center: f64, end: f64) {
    let dir = b.course.dir;
    let at = |t: f64| d + dir * t;
    let x = |q: f64| center + dir * q;
    let rim = 0xb7b7ae;
    let frame = 0x87918e;
    let line = 0xe1e6dc;
    let scale = (end - 80.) / 97.8;
    let south = |t: f64| 80. + (t - 80.) * scale;
    let part = |t: f64, q: f64, y: f64, w: f64, h: f64, l: f64, color: u32| b.box_(Mat::BASE, at(t), x(q), y, w, h, l, color);
    let pitch = |t: f64, u: f64, floor: f64, w: f64, l: f64| {
        let turf = floor + 0.14;
        let top = turf + 5.4;
        part(t, u, floor + 0.06, w, 0.16, l, 0x407758);
        let mark = |q: f64, v: f64, a: f64, z: f64| part(t + v, u + q, turf + 0.018, a, 0.036, z, line);
        for s in [-1., 1.] {
            mark(0., s * (l / 2. - 0.8), w - 1.5, 0.12);
            mark(s * (w / 2. - 0.8), 0., 0.12, l - 1.5);
            // Low kickboards, upright net supports and overhead tension cables.
            let side = u + s * w / 2.;
            let back = t + s * l / 2.;
            part(t, side, turf + 0.38, 0.14, 0.76, l, 0x345347);
            part(back, u, turf + 0.38, w, 0.76, 0.14, 0x345347);
            for y in [turf + 2.6, top] {
                part(t, side, y, 0.1, 0.1, l, frame);
                part(back, u, y, w, 0.1, 0.1, frame);
            }
        }
        {
            let n = js::ceil(w / 5.);
            for i in js::range_to(0., n) {
                let q = u + (i / n - 0.5) * w;
                for s in [-1., 1.] {
                    part(t + s * l / 2., q, top - 2.7, 0.13, 5.4, 0.13, frame);
                }
                part(t, q, top, 0.07, 0.07, l, rim);
            }
        }
        {
            let n = js::ceil(l / 5.);
            for i in js::range_to(0., n) {
                let v = t + (i / n - 0.5) * l;
                if js::truthy(i) && i < n {
                    for s in [-1., 1.] {
                        part(v, u + s * w / 2., top - 2.7, 0.13, 5.4, 0.13, frame);
                    }
                }
                part(v, u, top, w, 0.07, 0.07, rim);
            }
        }
        if w > l {
            mark(0., 0., 0.12, l - 1.5);
        } else {
            mark(0., 0., w - 1.5, 0.12);
        }
        for s in [-1., 1.] {
            let goal = s * (js::max(w, l) / 2. - 0.8);
            for k in [-1., 1.] {
                let post = k * 1.5;
                part(
                    t + (if w > l { post } else { goal }),
                    u + (if w > l { goal } else { post }),
                    turf + 1.,
                    0.12,
                    2.,
                    0.12,
                    line,
                );
            }
            part(
                t + (if w > l { 0. } else { goal }),
                u + (if w > l { goal } else { 0. }),
                turf + 2.,
                if w > l { 0.12 } else { 3.12 },
                0.12,
                if w > l { 3.12 } else { 0.12 },
                line,
            );
            if w > l {
                mark(goal - s * 4., 0., 0.12, 8.);
            } else {
                mark(0., goal - s * 4., 8., 0.12);
            }
            for k in [-1., 1.] {
                if w > l {
                    mark(goal - s * 2., k * 4., 4., 0.12);
                } else {
                    mark(k * 4., goal - s * 2., 0.12, 4.);
                }
            }
        }
        let ring = |a: f64| b.coord(at(t + 2.57 * js::sin(a)), x(u + 2.57 * js::cos(a)), turf + 0.02);
        for j in (0..12).map(f64::from) {
            b.rod(Mat::BASE, ring(j * PI / 6.), ring((j + 1.) * PI / 6.), 0.105, line, 0.055);
        }
    };
    part(south(129.), 0., 32.5, 119., 0.08, 97. * scale, 0xaaa49a);
    for s in [-1., 1.] {
        part(south(129.), s * 59.6, 33.08, 0.4, 1.18, 97. * scale, rim);
        part(south(129. + s * 48.), 0., 33.08, 119.4, 1.18, 0.4, rim);
        pitch(65., 23. * s, 42.57, 40., 19.);
    }
    for [t, q, w, l] in
        [[164., 31., 40., 20.], [164., -26., 40., 20.], [132., 43., 20., 36.], [120., 10., 36., 20.], [133., -39., 20., 36.]]
    {
        pitch(south(t), q, 32.54, w, l * scale);
    }
    // Lift housings, paired service ducts and raised ventilation banks.
    for q in [-33., 36.] {
        part(south(95.), q, 33.64, 20., 2.2, 19. * scale, 0x8e9293);
        for i in (-2..=2).map(f64::from) {
            part(south(95.), q + 3.5 * i, 34.91, 2.6, 0.37, 15. * scale, 0x686e6d);
            for j in (-3..=3).map(f64::from) {
                part(south(95. + j * 2.), q + 3.5 * i, 35.15, 2.5, 0.14, 0.35, rim);
            }
        }
    }
    for q in [1., 22.] {
        part(south(144.), q, 34.54, 10., 4., 7. * scale, 0xcac7bd);
        part(south(144.), q, 36.62, 10.6, 0.22, 7.5 * scale, 0x727a7a);
    }
    for q in [-22., -20.] {
        part(south(120.), q, 33.21, 1.1, 1.45, 51. * scale, frame);
    }
    // Central gridded skylight and rows of rooftop plant on the main block.
    part(-20., -3., 43.12, 29., 1.11, 42., 0x455b65);
    for i in (-5..=5).map(f64::from) {
        part(-20., -3. + i * 2.83, 43.8, 0.22, 0.35, 42., rim);
    }
    for i in (-7..=7).map(f64::from) {
        part(-20. + i * 2.95, -3., 43.8, 29., 0.35, 0.22, rim);
    }
    // Raised ridge and triangular steel trusses over alternate glazing bars.
    part(-20., -3., 46.2, 0.42, 0.42, 42., frame);
    for i in js::through(-7., 7., 2.) {
        let t = -20. + i * 2.95;
        let ridge = b.coord(at(t), x(-3.), 46.2);
        part(t, -3., 45., 0.26, 2.4, 0.26, frame);
        for s in [-1., 1.] {
            let foot = b.coord(at(t), x(-3. + s * 14.15), 43.8);
            b.rod(Mat::BASE, foot, ridge, 0.16, frame, 0.32);
        }
    }
    for s in [-1., 1.] {
        for off in [54., 68.] {
            part(0., off * s, 43.1, 1.1, 1.05, 138., frame);
        }
        for i in (-4..=4).map(f64::from) {
            let q = s * 61.;
            let t = i * 15.4;
            part(t, q, 43.79, 9., 2.44, 11.1, 0xb4b6b2);
            for k in [-1., 1.] {
                b.pole(Mat::BASE, at(t + k * 2.52), x(q), 45.18, 2.08, 0.39, 0x454a48);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::guro_yard::fixture::{course, drawn};

    #[test]
    fn same_as_web() {
        crate::oracle::check("scene/yongsan-roof", |_, input| {
            let a = input["args"].nums();
            drawn(&course(input), |b| yongsan_roof(b, a[0], a[1], a[2]))
        });
    }
}

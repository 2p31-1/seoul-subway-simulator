//! src/train/photo/Kb.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::doorway::{HIGH_LIGHT, coat, light};
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::photo::ka::incheon;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;
use crate::train::util::*;

// Incheon line 2, first batch. 2016 at the depot, 2110 on the viaduct,
// 2002 with tail lamps lit. Dimensions are estimated from the elevations.
// https://ojsfile.ohmynews.com/PHT_IMG_FILE/2016/0803/IE001999994_PHT.jpg
// https://commons.wikimedia.org/wiki/File:ITC-train-2110.jpg
// https://cdn.electimes.com/news/photo/202501/349253_554610_349.jpg
const ORANGE: f64 = rgb(0xf08c26);
const SILVER: f64 = rgb(0xb5b9bf);
const MASK: f64 = rgb(0x171b22);
const SEAM: f64 = rgb(0x0b0e12);

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let h = g.half;
    let w = 1.049;
    let jamb = 0.475;
    let base = -0.225;
    let kit = incheon(
        m,
        f,
        g,
        |x: f64, y: f64| {
            let q = x / h;
            let rise = js::max(0., y - 0.84);
            0.069 + 0.062 * q * q + 0.224 * js::pow(q, 10.) + (0.124 * rise + 0.061 * js::pow(rise, 3.)) * (1. - 0.86 * js::pow(q, 6.))
        },
    );
    let S = |d: f64| kit.skin(d);
    let cap = |x: f64| kit.cap(x);
    let panel = |mat: Finish, c: f64, a: f64, b: f64, lo: &dyn Fn(f64) -> f64, hi: &dyn Fn(f64) -> f64, d: f64, nu: f64, nv: f64| {
        kit.panel(mat, c, a, b, lo, hi, d, nu, nv)
    };
    // One-piece silver corner posts. The black fascia curves back at the
    // cant rail and is interrupted only by the two cab panes and the exit.
    kit.close(SILVER, base, &|_| SILVER, 0.);
    for d in SIDES {
        panel(PAINT, SILVER, d * w, d * h, &|_: f64| base, &cap, 0., 9., 14.);
        panel(TRIM, rgb(0x454950), d * 0.42, d * h, &(|x: f64| -0.523 + 0.207 * js::pow(x / h, 4.)), &|_: f64| base, 0., 9., 2.);
        m.patch(
            TRIM,
            rgb(0x32373e),
            &(|u: f64, v: f64| {
                let x = d * mix(0.42, h, u);
                let [px, py, pz] = S(0.)(x, -0.523 + 0.207 * js::pow(x / h, 4.));
                [px, mix(py, f.floor + base, v), mix(pz, g.front, v)]
            }),
            9.,
            1.,
        );
    }
    panel(PAINT, MASK, -w, w, &|_: f64| base, &|_: f64| 0.763, 0., 24., 3.);
    panel(PAINT, MASK, -w, w, &|_: f64| 1.698, &cap, 0., 32., 9.);
    let glazing = |a: f64, b: f64, low: f64, high: f64| {
        // Quarter-circle corners in the metal cutout continue into the seal.
        let r = 0.06;
        let n = 14.;
        let corner = |x: f64| r - js::sqrt(js::max(0., r * r - js::pow(js::max(0., r - js::min(x - a, b - x)), 2.)));
        let lo = |x: f64| low + corner(x);
        let hi = |x: f64| high - corner(x);
        panel(PAINT, MASK, a, b, &|_: f64| 0.763, &lo, 0., n, 2.);
        panel(PAINT, MASK, a, b, &hi, &|_: f64| 1.698, 0., n, 2.);
        panel(PANE, rgb(0x152938), a, b, &lo, &hi, 0., n, 6.);
        panel(RUBBER, SEAM, a, b, &(|x: f64| lo(x) - 0.017), &lo, 0.006, n, 1.);
        panel(RUBBER, SEAM, a, b, &hi, &(|x: f64| hi(x) + 0.017), 0.006, n, 1.);
        for x in [a, b] {
            panel(RUBBER, SEAM, x - 0.009, x + 0.009, &|_: f64| low + 0.043, &|_: f64| high - 0.043, 0.007, 1., 7.);
        }
    };
    glazing(-0.422, 0.422, 0.894, 1.637);
    for d in SIDES {
        let x = d * 0.763;
        panel(PAINT, MASK, d * 0.422, d * 0.538, &|_: f64| 0.763, &|_: f64| 1.698, 0., 4., 7.);
        glazing(x - 0.225, x + 0.225, 0.796, 1.582);
        panel(PAINT, MASK, d * 0.988, d * w, &|_: f64| 0.763, &|_: f64| 1.698, 0., 3., 7.);
        let l = x - 0.257;
        let r = x + 0.257;
        panel(TRIM, rgb(0x34373c), l, r, &|_: f64| 1.67, &|_: f64| 1.997, 0.007, 9., 5.);
        panel(TRIM, SEAM, l + 0.009, r - 0.009, &|_: f64| 1.681, &|_: f64| 1.986, 0.013, 9., 4.);
        kit.label(if d < 0. { PLACARD.destination } else { PLACARD.service }, false, x, 1.831, 0.476, 0.179, INK, 0.026);
        // Two parallel links on each pantograph wiper, anchored to the grille.
        let links = [-0.032, 0.032].map(|span| [S(0.067)(d * (0.709 + span), 0.531), S(0.054)(d * (0.955 + span), 1.143)]);
        m.upright_wiper(&links, [0.789, 1.508].map(|y| S(0.046)(d * (0.984 + 0.073 * (y - 1.143)), y)), || {
            for span in [-0.032, 0.032] {
                let pivot = d * (0.709 + span);
                let tip = d * (0.955 + span);
                m.rod(TRIM, rgb(0x24252b), S(0.011)(pivot, 0.531), S(0.075)(pivot, 0.531), 0.033, 8., 0.033, true);
                m.rod(CHROME, rgb(0x999ea5), S(0.075)(pivot, 0.531), S(0.086)(pivot, 0.531), 0.014, 8., 0.014, true);
                m.rod(RUBBER, SEAM, S(0.067)(pivot, 0.531), S(0.054)(tip, 1.143), 0.012, 8., 0.012, true);
            }
            m.rod(TRIM, MASK, S(0.054)(d * 0.923, 1.143), S(0.054)(d * 0.998, 1.143), 0.016, 8., 0.016, true);
            m.tube(
                RUBBER,
                SEAM,
                &[0.789, 0.977, 1.143, 1.33, 1.508].into_iter().map(|y| S(0.046)(d * (0.984 + 0.073 * (y - 1.143)), y)).collect::<Vec<_>>(),
                0.013,
                6.,
                false,
            );
        });
    }
    // Alternating dark louvers, brushed lips and orange inserts on the door.
    let lo = 0.178;
    let hi = 0.437;
    panel(PAINT, ORANGE, -jamb, jamb, &|_: f64| lo, &|_: f64| hi, 0.012, 12., 1.);
    for i in js::range(0., 19.) {
        let y = base + 0.047 + i * 0.052;
        if y > lo - 0.01 && y < hi {
            continue;
        }
        panel(TRIM, rgb(0x41464e), -w, w, &|_: f64| y, &|_: f64| y + 0.017, 0.007, 22., 1.);
        panel(TRIM, rgb(0x937056), -jamb, jamb, &|_: f64| y + 0.004, &|_: f64| y + 0.014, 0.01, 10., 1.);
        if m.detailed {
            panel(TRIM, rgb(0x05070b), -w, w, &|_: f64| y - 0.008, &|_: f64| y, 0.009, 22., 1.);
        }
    }
    for d in SIDES {
        let x = d * 0.763;
        panel(PAINT, rgb(0xd6d8d6), d * jamb, d * w, &|_: f64| lo, &|_: f64| hi, 0.012, 10., 1.);
        for s in SIDES {
            for j in js::range(0., 4.) {
                let y = 0.213 + j * 0.055;
                panel(TRIM, rgb(0x797d82), x + s * 0.146, x + s * 0.253, &|_: f64| y, &|_: f64| y + 0.012, 0.019, 3., 1.);
            }
        }
        m.ring_with(CHROME, rgb(0xcaced3), &S(0.03), x, 0.306, 0.28, 0.246, 0.017, 0.019, &S(0.046), js::max(0.001, 0.017 - 0.019), 5.);
        m.round(TRIM, rgb(0xb3b7bb), &S(0.041), x, 0.306, 0.249, 0.212, 0.011, 5.);
        m.ring_with(CHROME, rgb(0x9ea5a8), &S(0.046), x, 0.306, 0.192, 0.192, 0.096, 0.023, &S(0.064), js::max(0.001, 0.096 - 0.023), 5.);
        m.round(if rear { TRIM } else { LIGHT }, if rear { rgb(0x535965) } else { rgb(0xffffef) }, &S(0.067), x, 0.306, 0.15, 0.15, 0.075, 5.);
        m.round(TRIM, rgb(0x070a0e), &S(0.024), x, 0.076, 0.302, 0.13, 0.024, 5.);
        m.round(if rear { LED } else { TRIM }, if rear { rgb(0xf81612) } else { rgb(0x57161b) }, &S(0.034), x, 0.076, 0.186, 0.057, 0.009, 5.);
        panel(RUBBER, SEAM, d * jamb - 0.009, d * jamb + 0.009, &|_: f64| base, &|_: f64| 1.81, 0.018, 1., 18.);
    }
    panel(RUBBER, SEAM, -jamb, jamb, &|_: f64| 1.797, &|_: f64| 1.812, 0.018, 14., 1.);
    panel(TRIM, rgb(0x525760), -jamb, jamb, &|_: f64| 1.815, &|_: f64| 1.822, 0.018, 14., 1.);
    kit.badge(0.307, 0.212, 0.021);
    kit.label(if rear { PLACARD.tail_number } else { PLACARD.number }, rear, -0.764, -0.118, 0.546, 0.145, GLYPH, 0.024);
}

// The orange and white stripes roll down to the bottom of the front post.
// Both edges are swept independently so the stripe keeps its width on the bend.
pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    let p = side_at(x + js::sign(x) * 0.005);
    let b = f.floor;
    let at_front = js::abs(z0 + f.length / 2. - 0.48) < 0.001;
    let end = if at_front { js::min(z1, z0 + 0.93) } else { z0 };
    // 61a-40203.jpg: the belt lies close below the windows.
    let top = 0.935;
    let light = light("Kb").unwrap();
    let door = f.doors.iter().copied().find(|d| z0 > d - f.door_width / 2. && z1 < d + f.door_width / 2.);
    if let Some(door) = door {
        // The leaves are black around the lights and a darker grey than the side below.
        let mid = (z0 + z1) / 2.;
        let hole = door + js::sign(mid - door) * f.door_width / 4.;
        coat(m, MASK, &p, [z0, z1], [b + top, b + 1.857], hole, b, &light);
        m.sheet(PAINT, rgb(0x8d9096), &p, z0, b + 0.015, z1, b + 0.678, None);
    } else if !m.distant {
        // 61a-40203.jpg: each exposed lower guide extends about 74 px
        // beside a 169 px doorway. Keep it on the wall behind the leaf.
        let side = js::sign(x);
        for (edge, away) in [(z0, 1.), (z1, -1.)] {
            let center = edge - away * f.door_width / 2.;
            if !f.doors.iter().any(|d| (center - d).abs() < 0.001) {
                continue;
            }
            let z = edge + away * 0.345;
            m.box_(ALLOY, rgb(0xc9cbd0), [x + side * 0.005, b + 0.055, z], [0.014, 0.035, 0.57]);
            if m.detailed {
                let groove = side_at(x + side * 0.014);
                m.sheet(TRIM, rgb(0x54595e), &groove, z + side * 0.272, b + 0.049, z - side * 0.272, b + 0.056, None);
            }
        }
    }
    let sill = if door.is_some() { top } else { HIGH_LIGHT[0] - HIGH_LIGHT[1] / 2. + 0.002 };
    for [c, a, t] in [[rgb(0xffffff), 0.678, 0.746], [ORANGE, 0.746, top], [MASK, top, sill]] {
        if t <= a {
            continue;
        }
        let height = |z: f64, y: f64| {
            let u = clamp((z - z0 - 0.139 * (top - y) / (top - 0.678)) / 0.72, 0., 1.);
            b + mix(-0.225, y, 1. - js::pow(1. - u, 3.))
        };
        if at_front {
            m.patch(
                PAINT,
                c,
                &(|u: f64, v: f64| {
                    let z = mix(z0, end, u);
                    p(z, mix(height(z, a), if c == MASK { b + t } else { height(z, t) }, v))
                }),
                24.,
                1.,
            );
        }
        if end < z1 {
            m.sheet(PAINT, c, &p, end, b + a, z1, b + t, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::{fleet::get_train_spec, shell};

    #[test]
    fn both_fixed_guides_clear_the_jambs_and_outside_leaves() {
        let f = get_train_spec("Kb", None);
        let g = shell::car_space(&f, true);
        for (detail, distant, rear) in [(true, false, false), (true, false, true), (false, false, false), (false, true, false)] {
            let m = CoachMesh::new(detail, distant, rear);
            shell::sides_and_doors(&m, &f, &g, true, rear);
            let body = m.take().body;
            for side in SIDES {
                for &door in &f.doors {
                    for away in SIDES {
                        let mut span = [f64::INFINITY, f64::NEG_INFINITY];
                        let mut stroke = 0_f64;
                        for vertex in &body.vertices {
                            let [x, y, z] = vertex.position.map(f64::from);
                            let out = side * x - g.half;
                            let u = away * (z - door);
                            if out < -0.003 || !(0.01..=0.08).contains(&(y - f.floor)) || !(0.0..1.4).contains(&u) {
                                continue;
                            }
                            if vertex.slide != [0, 0] {
                                // A leaf only moves along Z. Its inboard lip must
                                // clear the full 14 mm projection throughout.
                                assert!(out >= 0.0199);
                                let travel = f64::from(vertex.slide[0]) + f64::from(vertex.slide[1]);
                                stroke = stroke.max(away * travel / 32767.);
                            } else if u > f.door_width / 2. + 0.055 && out > 0.011 {
                                assert!(out <= 0.0141);
                                span = [span[0].min(u), span[1].max(u)];
                            }
                        }
                        assert!((stroke - 0.642).abs() < 0.0001);
                        if distant {
                            assert!(span[0].is_infinite());
                        } else {
                            assert!((span[0] - 0.71).abs() < 0.0001 && (span[1] - 1.28).abs() < 0.0001);
                            assert!(span[0] > f.door_width / 2. + 0.0535 && span[1] < f.door_width / 2. + stroke);
                        }
                    }
                }
            }
        }
    }
}

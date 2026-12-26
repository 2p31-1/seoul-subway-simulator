//! src/train/saloon-seats.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::cushion_data::{BACK, PAN};
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::saloon_profile::{SeatKind, Trim, saloon_profile, seat_colour, seat_kind};
use crate::train::util::*;

const STAINLESS: f64 = rgb(0xc7c8c8);

const BRUSHED: Finish = Finish::new([0.38, 0.72, 0.54, 2.]);

const TRIM_METAL: Finish = Finish::new([0.54, 0.48, 0.28, 2.]);

const PRESSED: [UV; 18] = [
    [0.126, 0.327],
    [0.554, 0.327],
    [0.573, 0.331],
    [0.587, 0.343],
    [0.604, 0.372],
    [0.61, 0.414],
    [0.601, 0.438],
    [0.578, 0.452],
    [0.524, 0.454],
    [0.394, 0.432],
    [0.309, 0.431],
    [0.263, 0.444],
    [0.234, 0.479],
    [0.214, 0.548],
    [0.191, 0.684],
    [0.174, 0.79],
    [0.159, 0.815],
    [0.126, 0.818],
];

const NINETY: [UV; 10] = [
    [0.12, 0.249],
    [0.31, 0.263],
    [0.509, 0.312],
    [0.628, 0.376],
    [0.66, 0.428],
    [0.645, 0.49],
    [0.561, 0.58],
    [0.427, 0.682],
    [0.271, 0.749],
    [0.12, 0.777],
];

const ROUND_END: [UV; 12] = [
    [0.12, 0.136],
    [0.298, 0.136],
    [0.458, 0.172],
    [0.548, 0.225],
    [0.602, 0.297],
    [0.629, 0.397],
    [0.629, 0.507],
    [0.599, 0.612],
    [0.542, 0.673],
    [0.446, 0.734],
    [0.302, 0.791],
    [0.12, 0.825],
];

// Seohae's flat lower face wraps around a suspended heating unit. A glass
// panel fills the space between the handrail and the white moulding.
const SEOHAE_END: [UV; 13] = [
    [0.12, 0.138],
    [0.356, 0.138],
    [0.481, 0.159],
    [0.568, 0.203],
    [0.621, 0.28],
    [0.634, 0.368],
    [0.634, 0.492],
    [0.525, 0.492],
    [0.46, 0.51],
    [0.412, 0.55],
    [0.277, 0.713],
    [0.215, 0.75],
    [0.12, 0.75],
];

const METRO_END: [UV; 12] = [
    [0.121, 0.124],
    [0.322, 0.126],
    [0.449, 0.16],
    [0.553, 0.204],
    [0.609, 0.265],
    [0.624, 0.345],
    [0.624, 0.512],
    [0.591, 0.539],
    [0.486, 0.556],
    [0.322, 0.568],
    [0.214, 0.62],
    [0.12, 0.716],
];

const SUBWAY_END: [UV; 10] = [
    [0.12, 0.202],
    [0.296, 0.202],
    [0.503, 0.26],
    [0.62, 0.34],
    [0.628, 0.45],
    [0.54, 0.463],
    [0.424, 0.492],
    [0.3, 0.544],
    [0.217, 0.609],
    [0.12, 0.766],
];

pub fn maternity_mark(m: &CoachMesh, f: &TrainSpec, s: f64, z: f64) {
    let half = f.width / 2.;
    m.sticker(STICKER, PLACARD.maternity_floor, &(|u: f64, v: f64| [s * (half - 0.828 - v), f.floor + 0.006, z - s * u]), 0., 0., 0.432, 0.362);
    m.sticker(STICKER, PLACARD.maternity, &side_at(s * (half - 0.124)), z, f.floor + 1.109, s * 0.292, 0.305);
}

// Profile drawings use depth from the outer skin and height above the
// finished floor. Long-bench measurements and passenger centres share the
// same pitch, even if the doorway has wider pockets on an end car.
pub fn shaped_bench(m: &CoachMesh, f: &TrainSpec, s: f64, mid: f64, priority: bool) {
    let plan = saloon_profile(f).unwrap();
    let trim = plan.trim;
    let pitch = plan.pitch;
    let count = if priority {
        if trim == Trim::Ic2 && s < 0. {
            2.
        } else {
            3.
        }
    } else {
        plan.count
    };
    let width = count * pitch;
    let a = mid - width / 2.;
    let b = mid + width / 2.;
    let rotem = trim == Trim::Rotem;
    let metal = trim == Trim::Stainless;
    let nine = trim == Trim::Nine;
    let dx = trim == Trim::Dx;
    let central = f.code == "Kc";
    let seohae = trim == Trim::Seohae;
    let inner = metal && f.code == "K6";
    let seat = if priority { plan.priority } else { plan.seat };
    let tint = |i: f64| {
        let kind = seat_kind(f, s, mid, i, priority);
        if dx && kind != SeatKind::Maternity {
            // Three blue seats, then four orange ones, on both sides alike
            // (set D20, https://transphoto.org/photo/1870810/). A short bank is all
            // orange. https://2427junction.com/61a-7d116.jpg, 61a-7d113.jpg
            return if !priority && i < js::floor(count / 2.) { plan.seat } else { plan.priority };
        }
        seat_colour(&plan, kind)
    };
    let point = |d: f64, h: f64, z: f64| [s * (f.width / 2. - d), f.floor + h, z];
    let mount = metal && !inner;
    m.box_(RAIL, rgb(0x898c8e), point(0.346, 0.315, mid), [0.452, 0.052, width]);
    m.box_(RUBBER, rgb(0x555454), point(0.325, 0.171, mid), [0.381, 0.262, if mount { width - 0.06 } else { width * 0.58 }]);
    if !m.detailed {
        let finish = if metal { BRUSHED } else { UPHOLSTERY };
        for i in js::range(0., count) {
            let z = a + (i + 0.5) * pitch;
            m.box_(finish, tint(i), point(0.36, 0.402, z), [0.481, 0.109, pitch]);
            m.box_(finish, tint(i), point(0.17, 0.61, z), [0.094, 0.409, pitch]);
        }
        for z in [a - 0.026, b + 0.026] {
            m.box_(LINING, rgb(0xe2e2db), point(0.347, 0.408, z), [0.444, 0.328, 0.042]);
            m.rod(RAIL, STAINLESS, point(0.594, 0.475, z), point(0.55, 1.756, z), 0.016, 5., 0.016, true);
        }
        return;
    }
    let length = if mount { width - 0.04 } else { width * 0.592 };
    m.box_(BRUSHED, rgb(0x858785), point(0.52, 0.176, mid), [0.016, 0.293, length]);
    if mount {
        m.box_(RAIL, rgb(0xc5c3bd), point(0.529, 0.036, mid), [0.027, 0.016, length]);
        m.box_(RAIL, rgb(0xaeada8), point(0.533, 0.294, mid), [0.023, 0.034, length]);
        for i in js::range(1., count) {
            m.box_(TRIM_METAL, rgb(0x717272), point(0.529, 0.168, a + i * pitch), [0.003, 0.224, 0.006]);
        }
    } else {
        for i in js::range(0., 6.) {
            m.box_(RAIL, rgb(0xbabebf), point(0.538, 0.092 + i * 0.027, mid), [0.024, 0.012, length - 0.065]);
        }
    }
    for i in js::range(0., count) {
        let z = a + (i + 0.5) * pitch;
        let pink = seat_kind(f, s, mid, i, priority) == SeatKind::Maternity;
        if metal {
            // A continuous pressed stainless shell. The rounded valleys are
            // shallow enough for the highlights to flow across seat boundaries.
            let rib = |u: f64, j: f64| {
                let [d, h] = PRESSED[j as usize];
                let rise = 0.016 * js::pow(js::sin(js::PI * u * 0.5), 4.);
                point(d + (if j >= 12. && j < 17. { rise } else { 0. }), h + (if j >= 7. && j <= 12. { rise } else { 0. }), z + pitch * u * 0.5)
            };
            // Share the tangent at each fold instead of reflecting the lights
            // in four broad, flat faces. The raised lips meet horizontally.
            let last = PRESSED.len() as f64 - 1.;
            m.patch(
                if pink { LINING } else { BRUSHED },
                tint(i),
                &(|u: f64, v: f64| {
                    let t = v * last;
                    let j = js::min(last - 1., js::floor(t));
                    let lo = rib(u * 2. - 1., j);
                    let hi = rib(u * 2. - 1., j + 1.);
                    [lo[0] + (t - j) * (hi[0] - lo[0]), lo[1] + (t - j) * (hi[1] - lo[1]), lo[2]]
                }),
                6.,
                last,
            );
            // Cloth lies in the pressed pan. Line 8 has it on the back as well.
            // https://transphoto.org/photo/1871369/ (628) and 1871197 (804)
            // The priority seats of 6017 and 8017 are violet under a bare back.
            // https://blog.naver.com/sedongjae33/223847091571, qkrtmdwns0x/223549758890
            let cloth = |from: f64, to: f64, lift: UV| {
                m.patch(
                    UPHOLSTERY,
                    if pink { tint(i) } else if priority && f.code != "K7" { rgb(0x5a3f94) } else { rgb(if f.code == "K8" { 0x8f898c } else { 0xa79d9f }) },
                    &(|u: f64, v: f64| {
                        let t = mix(from, to, v);
                        let j = js::min(to - 1., js::floor(t));
                        let (lo, hi) = (rib((u * 2. - 1.) * 0.985, j), rib((u * 2. - 1.) * 0.985, j + 1.));
                        let edge = 1. - js::pow(js::abs(u * 2. - 1.), 6.);
                        let p = [0, 1, 2].map(|k| mix(lo[k], hi[k], t - j));
                        [p[0] - s * lift[0] * (0.3 + 0.7 * edge), p[1] + lift[1] * (0.3 + 0.7 * edge), p[2]]
                    }),
                    6.,
                    (to - from) * 2.,
                );
            };
            cloth(4., 12., [0.004, 0.019]);
            if f.code == "K8" && !priority {
                cloth(12., 16., [0.013, 0.002]);
            }
            m.quad(BRUSHED, seat, rib(-1., last), rib(-1., 0.), rib(1., 0.), rib(1., last), None, None, None);
        } else {
            let colour = tint(i);
            for part in [PAN, BACK] {
                m.upholstered_pad(part, colour, s, f.width / 2., f.floor, z - pitch / 2., z + pitch / 2.);
            }
        }
        if pink {
            maternity_mark(m, f, s, z);
        }
    }
    let ledge = !dx && trim != Trim::Ic2 && (!nine || priority || js::abs(mid) < 0.01);
    for q in SIDES {
        let edge = if q > 0. { b } else { a };
        let curve: &[UV] = if rotem {
            &SUBWAY_END
        } else if metal || dx {
            &METRO_END
        } else if nine {
            &NINETY
        } else if seohae {
            &SEOHAE_END
        } else {
            &ROUND_END
        };
        let at = |u: f64| move |d: f64, h: f64| point(d, h, edge + q * u);
        let wall = at(0.052);
        for u in [0., 0.052] {
            m.fill(if rotem || dx { BRUSHED } else { LINING }, if rotem || dx { STAINLESS } else { rgb(0xe6e5e2) }, &at(u), curve);
        }
        m.loft(
            if rotem || dx { RAIL } else { LINING },
            if rotem || dx { STAINLESS } else { rgb(0xd5d4d2) },
            &curve.iter().copied().map(|[d, h]| at(0.)(d, h)).collect::<Vec<_>>(),
            &curve.iter().copied().map(|[d, h]| wall(d, h)).collect::<Vec<_>>(),
            true,
        );
        if dx {
            // The bank's cloth continues over the inner face of the steel end.
            m.fill(UPHOLSTERY, tint(if q > 0. { count - 1. } else { 0. }), &at(-0.004), curve);
        }
        if metal || rotem {
            m.tube(RAIL, STAINLESS, &curve.iter().copied().map(|[d, h]| at(0.044)(d, h)).collect::<Vec<_>>(), 0.012, 6., true);
        }
        if trim == Trim::Regional || seohae {
            m.sticker(
                STICKER,
                PLACARD.korail,
                &flat_at(edge + q * 0.054),
                wall(0.359, 0.)[0],
                f.floor + (if seohae { 0.361 } else { 0.438 }),
                q * 0.239,
                0.061,
            );
        }
        if central || seohae {
            let pole = at(0.024);
            let z = edge + q * 0.024;
            if central {
                // A single bowed upright terminates beside the backlit transom
                // on the 321000 cars. See https://youtu.be/4-ifhbEqvrk?t=16
                m.tube(
                    RAIL,
                    STAINLESS,
                    &[
                        pole(0.609, 0.438),
                        pole(0.624, 0.548),
                        pole(0.687, 0.964),
                        pole(0.693, 1.151),
                        pole(0.659, 1.354),
                        pole(0.583, 1.567),
                        pole(0.458, 1.786),
                        pole(0.325, 2.102),
                    ],
                    0.0155,
                    10.,
                    false,
                );
                m.rod(RAIL, STAINLESS, pole(0.325, 2.102), pole(0.295, 2.102), 0.035, 9., 0.035, true);
            } else {
                m.tube(
                    RAIL,
                    STAINLESS,
                    &[pole(0.604, 0.45), pole(0.621, 1.146), pole(0.61, 1.326), pole(0.552, 1.53), pole(0.484, 1.697), pole(0.483, 1.76)],
                    0.016,
                    9.,
                    false,
                );
                m.fill(
                    PANE,
                    rgb(0x9aa9ad),
                    &(|d: f64, h: f64| point(d, h, z)),
                    &[[0.136, 0.75], [0.264, 0.722], [0.456, 0.506], [0.607, 0.489], [0.607, 1.156], [0.136, 1.156]],
                );
                m.rod(RAIL, STAINLESS, pole(0.119, 1.168), pole(0.62, 1.168), 0.016, 8., 0.016, true);
            }
        } else if metal {
            let rail_at = at(0.032);
            m.tube(
                RAIL,
                STAINLESS,
                &[
                    rail_at(0.605, 0.443),
                    rail_at(0.585, 0.586),
                    rail_at(0.52, 0.675),
                    rail_at(0.421, 0.742),
                    rail_at(0.328, 0.76),
                    rail_at(0.124, 0.76),
                ],
                0.017,
                9.,
                false,
            );
            m.rod(RAIL, STAINLESS, rail_at(0.468, 0.737), rail_at(0.468, 1.748), 0.016, 9., 0.016, true);
            m.rod(RAIL, STAINLESS, rail_at(0.121, 1.057), rail_at(0.468, 1.057), 0.015, 8., 0.015, true);
            if inner {
                m.rod(RAIL, STAINLESS, rail_at(0.256, 0.75), rail_at(0.256, 1.057), 0.013, 8., 0.013, true);
            }
        } else {
            let upright = at(0.023);
            let start = if rotem { 0.442 } else { 0.472 };
            let bend = if nine { 0.734 } else { 0.664 };
            m.tube(
                RAIL,
                STAINLESS,
                &[
                    upright(0.593, start),
                    upright(0.618, 0.604),
                    upright(bend, 0.988),
                    upright(bend - 0.019, 1.284),
                    upright(bend - 0.084, 1.537),
                    upright(0.485, 1.76),
                ],
                0.016,
                10.,
                false,
            );
            if trim == Trim::Incheon {
                // An arm rest bends down from the wall to the front of the panel.
                // https://2427junction.com/61a-40105.jpg
                let arm = [upright(0.122, 0.79), upright(0.43, 0.786), upright(0.52, 0.764), upright(0.572, 0.712), upright(0.594, 0.63), upright(0.593, start)];
                m.tube(RAIL, STAINLESS, &arm, 0.014, 8., false);
            }
            if rotem || nine || dx || trim == Trim::Ic2 {
                m.rod(RAIL, STAINLESS, upright(0.122, 0.786), upright(bend - 0.02, 0.719), 0.014, 8., 0.014, true);
            }
            if dx {
                m.rod(RAIL, STAINLESS, upright(0.122, 1.06), upright(bend, 1.06), 0.014, 8., 0.014, true);
            }
            if !ledge {
                let rail_depth = f.width / 2. - 0.726;
                m.tube(
                    RAIL,
                    STAINLESS,
                    &[upright(0.485, 1.76), upright((0.485 + rail_depth) / 2., 1.867), upright(rail_depth, 1.91)],
                    0.015,
                    6.,
                    false,
                );
            }
        }
        if ledge {
            m.rod(RAIL, STAINLESS, wall(0.118, 1.76), wall(0.494, 1.76), 0.016, 8., 0.016, true);
        }
    }
    if !priority && !metal && trim != Trim::Incheon && trim != Trim::Ic2 {
        // 2 + 3 + 2 bays. Some regional sets have just one divider.
        let breaks = if f.code == "Kf" {
            vec![]
        } else if dx {
            vec![if s > 0. { 2. } else { 5. }]
        } else if f.code == "Kc" {
            vec![if s > 0. { 3. } else { 4. }]
        } else if trim == Trim::Seohae {
            vec![3.]
        } else {
            vec![2., 5.]
        };
        for k in breaks.iter().copied() {
            let at = |d: f64, h: f64| point(d, h, a + k * pitch);
            let x = if nine || central || seohae { 0.724 } else { 0.694 };
            let top = nine || dx || central || seohae;
            m.tube(
                RAIL,
                STAINLESS,
                &[
                    at(0.438, 0.32),
                    at(0.604, 0.312),
                    at(0.646, 0.333),
                    at(0.676, 0.389),
                    at(x, 0.969),
                    at(x - 0.026, 1.355),
                    at(if top { 0.705 } else { 0.55 }, 1.764),
                    at(if top { 0.834 } else { 0.487 }, if top { 1.91 } else { 1.764 }),
                ],
                0.015,
                9.,
                false,
            );
        }
    }
    if ledge {
        m.rod(RAIL, STAINLESS, point(0.484, 1.76, a - 0.06), point(0.484, 1.76, b + 0.06), 0.02, 9., 0.02, true);
        if seohae {
            m.box_(LINING, rgb(0xe6e5df), point(0.306, 1.762, mid), [0.364, 0.023, width + 0.12]);
        } else if trim != Trim::Incheon {
            // The refit of Incheon 1 took the rack away and left its front bar.
            for k in js::range(0., if central { 9. } else { 6. }) {
                let d = 0.14 + k * (if central { 0.038 } else { 0.056 });
                m.rod(RAIL, STAINLESS, point(d, 1.76, a - 0.06), point(d, 1.76, b + 0.06), 0.009, 6., 0.009, true);
            }
        }
    }
    // A single inclined advertising box per bay. Korean commuter cars use
    // larger panels here than the narrow repeated paper cards in the Tokyo set.
    let slot = |d: f64| move |u: f64, v: f64| point(0.148 + v * 0.46 + d, 1.797 + v, mid + s * u);
    m.sheet(LINING, rgb(0xe2e3e0), &slot(0.), -width / 2., 0., width / 2., 0.431, None);
    if !priority {
        let offset = if !rotem && s > 0. { 3. } else { 0. };
        let id = offset
            + (if mid * s < -0.1 {
                0.
            } else if mid * s > 0.1 {
                2.
            } else {
                1.
            });
        let ad = PLACARD.ad[(id) as usize];
        let span = if central || seohae { 0.635 } else { 0.819 };
        m.ring(RAIL, rgb(0xabb0ae), &slot(0.006), 0., 0.203, span + 0.019, 0.321, 0.009, 0.009);
        m.sticker(STICKER, ad, &slot(0.008), 0., 0.203, span, 0.302);
        if central || seohae {
            for q in SIDES {
                let z = q * width * 0.332;
                m.ring(RAIL, rgb(0xb6b6b2), &slot(0.005), z, 0.203, 0.609, 0.305, 0.014, 0.006);
                m.round(LINING, rgb(0xe8e8e6), &slot(0.006), z, 0.203, 0.597, 0.293, 0.01, 5.);
            }
        }
    }
}

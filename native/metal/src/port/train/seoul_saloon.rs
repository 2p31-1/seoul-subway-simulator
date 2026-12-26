//! src/train/seoul-saloon.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::cushion_data::{BACK as CUSHION_BACK, PAN};
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::gtx_interior::{gtx_end_bay, gtx_end_led, gtx_seats};
use crate::train::new_metro::{broken_rails, ceiling_grille, hand_rails, handle, lamp_seams_and_vents, side_screen, stem_foot};
use crate::train::straps::Strap;
use crate::train::partition::ceiling_start;
use crate::train::printing::{PLACARD, SCREEN};
use crate::train::saloon_profile::{MouldedSeat, SeatKind, Trim, door_monitor, maternity_seat, moulded_seat, saloon_profile, seat_colour, seat_kind};
use crate::train::saloon_seats::{maternity_mark, shaped_bench};
use crate::train::shell::CarSpace;
use crate::train::util::*;

const STEEL: f64 = rgb(0xcad1d6);
const WHITE: f64 = rgb(0xe6e6e2);

pub fn korail(f: &TrainSpec) -> bool {
    matches!(f.code.as_bytes(), [b'K', b'1' | b'c' | b'd' | b'f' | b'h'])
}

fn moulded(f: &TrainSpec) -> bool {
    saloon_profile(f).map(|v| v.trim) == Some(Trim::Bucket)
}

// Keep the unused margin at the vestibule instead of stretching the seats.
fn korail_seats(m: &CoachMesh, f: &TrainSpec, s: f64, mid: f64, priority: bool) {
    let plan = saloon_profile(f).unwrap();
    let modern = moulded(f);
    let pitch = plan.pitch;
    let places = plan.count;
    let count = if priority { 3. } else { places };
    let width = pitch * count;
    let a = mid - width / 2.;
    let b = mid + width / 2.;
    let point = |d: f64, h: f64, z: f64| [s * (f.width / 2. - d), f.floor + h, z];
    let finish = if modern { LINING } else { UPHOLSTERY };
    let color = if modern {
        rgb(0xe2e3df)
    } else if priority {
        plan.priority
    } else {
        plan.seat
    };
    let category = |i: f64| seat_kind(f, s, mid, i, priority);
    let tint_at = |i: f64| seat_colour(&plan, category(i));
    m.box_(RAIL, rgb(0x888c8d), point(0.354, 0.309, mid), [0.435, 0.09, width]);
    m.box_(RUBBER, rgb(0x54595a), point(0.272, 0.156, mid), [0.28, 0.274, width * 0.63]);
    if !m.detailed {
        for j in js::range(0., count) {
            let z = a + pitch * (j + 0.5);
            let shell = if modern {
                if category(j) == SeatKind::Maternity {
                    rgb(0xf7b4ca)
                } else {
                    color
                }
            } else {
                tint_at(j)
            };
            m.box_(finish, shell, point(0.386, 0.413, z), [0.474, 0.109, pitch]);
            m.box_(finish, shell, point(0.18, 0.626, z), [0.118, 0.397, pitch]);
        }
        if modern {
            // The neighbouring coach remains visible through the open gangway.
            m.box_(LINING, rgb(0xd6d9d7), point(0.299, 1.767, mid), [0.354, 0.022, width + 0.12]);
            for q in SIDES {
                let z = mid + q * (width / 2. + 0.06);
                m.box_(LINING, WHITE, point(0.397, 0.398, z), [0.544, 0.344, 0.04]);
                m.tube(RAIL, STEEL, &[point(0.636, 0.54, z), point(0.636, 1.48, z), point(0.473, 1.767, z)], 0.017, 4., false);
            }
            for j in js::range(0., count) {
                m.box_(GEL, tint_at(j), point(0.245, 0.675, a + pitch * (j + 0.5)), [0.016, 0.176, pitch - 0.066]);
            }
        }
        return;
    }
    for i in js::range(0., 8.) {
        m.box_(RAIL, rgb(0x999da0), point(0.418, 0.057 + i * 0.027, mid), [0.014, 0.012, width * 0.60]);
    }
    let shell = [
        [0.119, 0.358],
        [0.594, 0.358],
        [0.622, 0.367],
        [0.64, 0.394],
        [0.641, 0.423],
        [0.627, 0.447],
        [0.605, 0.459],
        [0.564, 0.46],
        [0.436, 0.438],
        [0.33, 0.43],
        [0.284, 0.434],
        [0.249, 0.452],
        [0.224, 0.485],
        [0.198, 0.606],
        [0.162, 0.791],
        [0.151, 0.814],
        [0.137, 0.821],
        [0.119, 0.814],
    ];
    for j in js::range(0., count) {
        let z = a + pitch * (j + 0.5);
        let pregnant = category(j) == SeatKind::Maternity;
        if modern {
            let profile = |u: f64| {
                shell
                    .iter()
                    .copied()
                    .enumerate()
                    .map(|(i, [d, h])| {
                        let i = i as f64;
                        {
                            let lip = 0.018 * js::pow(u, 4.);
                            point(
                                d + (if i >= 12. && i <= 15. { lip } else { 0. }),
                                h + (if i >= 5. && i <= 11. { lip } else { 0. }),
                                z + u * pitch * 0.497,
                            )
                        }
                    })
                    .collect::<Vec<_>>()
            };
            let tint = if pregnant && f.number != "312025" { rgb(0xf7b4ca) } else { color };
            for n in js::range(-3., 3.) {
                m.loft(LINING, tint, &profile(n / 3.), &profile((n + 1.) / 3.), true);
            }
            // Seal both the pan and the backrest at each seam. A fan across the
            // whole concave section would close the open space above the seat.
            for sign in SIDES {
                let edge = profile(sign);
                for k in js::range(1., 11.) {
                    m.tri(LINING, tint, edge[0], edge[k as usize], edge[(k + 1.) as usize]);
                }
                for k in js::range(12., 17.) {
                    m.tri(LINING, tint, edge[11], edge[k as usize], edge[(k + 1.) as usize]);
                }
                m.tri(LINING, tint, edge[11], edge[17], edge[0]);
            }
            let pad = |d: f64| move |u: f64, v: f64| point(d - 0.195 * v + 0.018 * js::pow(2. * u / pitch, 4.), 0.675 + v, z + u);
            if f.number == "312025" {
                // The insert runs on from the back over the pan.
                // https://blog.naver.com/sedongjae33/223855127515
                let insert = |u: f64, v: f64| {
                    let row = profile(s * (2. * u - 1.) * 0.86);
                    let at = 5. + v * 9.7;
                    let i = js::min(js::floor(at), 14.);
                    let [lo, hi] = [row[i as usize], row[i as usize + 1]];
                    let t = [-s * (hi[0] - lo[0]), hi[1] - lo[1]];
                    let raise = 0.004 / js::hypot(&t);
                    let p = [0, 1, 2].map(|k| mix(lo[k], hi[k], at - i));
                    [p[0] - s * raise * t[1], p[1] - raise * t[0], p[2]]
                };
                m.patch(GEL, tint_at(j), &insert, 6., 24.);
                if pregnant {
                    maternity_mark(m, f, s, z);
                }
                continue;
            }
            // Grey back insert let into the off-white bucket, with a shallow rim.
            m.round(RAIL, rgb(0xaaaead), &pad(0.192), 0., 0., pitch - 0.055, 0.187, 0.029, 5.);
            m.round(GEL, tint_at(j), &pad(0.195), 0., 0., pitch - 0.066, 0.176, 0.024, 5.);
        } else if f.code == "Kd" {
            // Blue cloth pads let into white shells that show between the places.
            // Their edges draw in towards the top of the back.
            // https://commons.wikimedia.org/wiki/File:Korail_Class_351000_EMU_1st_Batch_Interior.jpg
            let row = |z: f64| shell.iter().map(|[d, h]| point(*d, *h, z)).collect::<Vec<_>>();
            m.loft(LINING, WHITE, &row(z - pitch / 2.), &row(z + pitch / 2.), true);
            const WIDE: [f64; 13] = [0.38, 0.425, 0.447, 0.455, 0.455, 0.455, 0.455, 0.45, 0.447, 0.45, 0.44, 0.37, 0.26];
            let pad = |u: f64, v: f64| {
                let u = 2. * u - 1.;
                let at = v * 12.;
                let i = js::min(js::floor(at), 11.);
                let k = i as usize;
                let [a, b] = [shell[k + 4], shell[k + 5]];
                let t = [b[0] - a[0], b[1] - a[1]];
                let long = js::hypot(&t);
                let puff = 0.004 + 0.02 * (1. - js::pow(u, 4.)) * js::min(1., js::min(at, 12. - at));
                let [d, h] = [mix(a[0], b[0], at - i) + puff * t[1] / long, mix(a[1], b[1], at - i) - puff * t[0] / long];
                point(d, h, z + s * u * pitch * mix(WIDE[k], WIDE[k + 1], at - i))
            };
            m.patch(UPHOLSTERY, tint_at(j), &pad, 6., 24.);
        } else {
            for mesh in [PAN, CUSHION_BACK] {
                m.upholstered_pad(mesh, tint_at(j), s, f.width / 2., f.floor, z - pitch / 2., z + pitch / 2.);
            }
        }
        if pregnant {
            maternity_mark(m, f, s, z);
        }
    }
    for q in SIDES {
        let z = if q < 0. { a } else { b };
        // Keep the uprights outside the shoulder line of the last seated rider.
        let at = |d: f64, h: f64| point(d, h, z + q * 0.06);
        let plate = |dz: f64| move |d: f64, h: f64| point(d, h, z + dz);
        if modern {
            m.housing(LINING, WHITE, plate(0.029 * q)(0.397, 0.398), [0.544, 0.344, 0.071], 0.054, 'z', 4.);
            m.round(PANE, rgb(0x99b3b7), &at, 0.397, 0.766, 0.456, 0.432, 0.032, 5.);
            m.tube(
                RAIL,
                STEEL,
                &[at(0.636, 0.539), at(0.636, 1.405), at(0.628, 1.508), at(0.602, 1.606), at(0.532, 1.687), at(0.477, 1.734), at(0.475, 1.766)],
                0.016,
                9.,
                false,
            );
            for h in [0.69, 0.966] {
                m.rod(RAIL, STEEL, at(0.133, h), at(if h == 0.69 { 0.211 } else { 0.633 }, h), 0.014, 8., 0.014, true);
                m.rod(RAIL, STEEL, at(0.121, h), at(0.14, h), 0.03, 8., 0.03, true);
            }
        } else {
            let curve = [
                [0.124, 0.166],
                [0.338, 0.166],
                [0.435, 0.181],
                [0.536, 0.222],
                [0.612, 0.302],
                [0.65, 0.39],
                [0.656, 0.464],
                [0.645, 0.53],
                [0.613, 0.584],
                [0.558, 0.619],
                [0.468, 0.633],
                [0.308, 0.64],
                [0.221, 0.685],
                [0.165, 0.78],
                [0.124, 0.805],
            ];
            let rim = |offset: f64| curve.iter().copied().map(|[d, h]| plate(q * offset)(d, h)).collect::<Vec<_>>();
            for offset in [0., 0.064] {
                m.fill(LINING, WHITE, &plate(offset * q), &curve);
            }
            m.loft(LINING, rgb(0xd3d3cf), &rim(0.), &rim(0.064), true);
            m.tube(LINING, WHITE, &rim(0.058), 0.011, 6., true);
            m.tube(
                RAIL,
                STEEL,
                &[at(0.64, 0.428), at(0.663, 0.551), at(0.67, 1.359), at(0.652, 1.503), at(0.588, 1.653), at(0.493, 1.742), at(0.475, 1.767)],
                0.016,
                9.,
                false,
            );
            for h in [0.825, 1.055] {
                m.rod(RAIL, STEEL, at(0.127, h), at(0.669, h), 0.015, 8., 0.015, true);
                m.rod(RAIL, STEEL, at(0.121, h), at(0.14, h), 0.032, 8., 0.032, true);
            }
        }
        m.sticker(STICKER, PLACARD.korail, &flat_at(z + q * 0.066), at(0.39, 0.)[0], f.floor + 0.39, q * 0.239, 0.074);
        m.rod(RAIL, STEEL, at(0.127, 1.767), at(0.489, 1.767), 0.017, 8., 0.017, true);
    }
    // Luggage shelf, with a rolled stainless front edge.
    m.rod(RAIL, STEEL, point(0.48, 1.767, a - 0.06), point(0.48, 1.767, b + 0.06), 0.02, 10., 0.02, true);
    if modern {
        m.box_(LINING, rgb(0xd6d9d7), point(0.299, 1.767, mid), [0.354, 0.022, width + 0.12]);
        for j in js::range(0., 3.) {
            m.box_(RAIL, rgb(0xa3abad), point(0.18 + j * 0.112, 1.754, mid), [0.008, 0.006, width + 0.12]);
        }
        if !priority {
            // Formed pan dividers bend out into the aisle, past seated shoulders.
            for k in (if count == 6. { vec![3.] } else { vec![2., 5.] }).iter().copied() {
                let at = |d: f64, h: f64| point(d, h, a + k * pitch);
                m.tube(
                    RAIL,
                    STEEL,
                    &[
                        at(0.46, 0.318),
                        at(0.642, 0.318),
                        at(0.702, 0.336),
                        at(0.752, 0.389),
                        at(0.775, 0.471),
                        at(0.775, 1.137),
                        at(0.794, 1.768),
                        at(0.834, 1.91),
                    ],
                    0.016,
                    9.,
                    false,
                );
                m.rod(RAIL, STEEL, at(0.775, 1.765), at(0.471, 1.765), 0.015, 8., 0.015, true);
            }
        }
    } else {
        for j in js::range(0., 6.) {
            m.rod(RAIL, STEEL, point(0.137 + 0.057 * j, 1.767, a - 0.06), point(0.137 + 0.057 * j, 1.767, b + 0.06), 0.011, 6., 0.011, true);
        }
        if f.number == "5111" {
            m.box_(GEL, rgb(0xd96738), point(0.492, 1.77, mid), [0.019, 0.021, width + 0.12]);
        }
        if f.code == "Kd" {
            // A brown line along the foot of the cove, between the doors.
            m.rod(LINING, rgb(0x9a4a22), point(0.166, 1.803, a - 0.06), point(0.166, 1.803, b + 0.06), 0.017, 8., 0.017, true);
        }
    }
    let panel = |z: f64, h: f64, offset: f64| point(0.141 + 0.487 * (h - 1.79) + offset, h, z);
    m.loft(LINING, WHITE, &[panel(a, 1.79, 0.), panel(a, 2.168, 0.)], &[panel(b, 1.79, 0.), panel(b, 2.168, 0.)], false);
    if !priority {
        let ad = if js::abs(mid) < 0.01 {
            PLACARD.ad[1]
        } else if mid * s > 0. {
            PLACARD.ad[2]
        } else {
            PLACARD.ad[0]
        };
        let board = |u: f64, v: f64| panel(mid + s * u, 1.98 + v, 0.009);
        m.ring(RAIL, STEEL, &board, 0., 0., 0.835, 0.342, 0.012, 0.01);
        m.sticker(STICKER, ad, &board, 0., 0., 0.817, 0.324);
        for sign in SIDES {
            let z = mid + sign * (width / 2. - 0.08);
            m.rod(RAIL, STEEL, panel(z, 1.941, 0.), panel(z, 1.941, 0.014), 0.016, 7., 0.016, true);
        }
    }
}

fn bench(m: &CoachMesh, f: &TrainSpec, s: f64, mut a: f64, mut b: f64, priority: bool) {
    let y = f.floor;
    let half = f.width / 2.;
    let mid = (a + b) / 2.;
    let plan = saloon_profile(f).unwrap();
    if plan.trim == Trim::Gtx {
        return gtx_seats(m, f, s, mid, priority);
    }
    if plan.trim == Trim::Bucket || plan.trim == Trim::Legacy {
        return korail_seats(m, f, s, mid, priority);
    }
    if plan.trim != Trim::Moulded {
        return shaped_bench(m, f, s, mid, priority);
    }
    let count = if priority { 3. } else { plan.count };
    let seats = js::range(0., count).map(|i| moulded_seat(f, s, mid, i, priority)).collect::<Vec<_>>();
    a = seats[0].z - seats[0].pitch / 2.;
    b = seats[(count - 1.) as usize].z + seats[(count - 1.) as usize].pitch / 2.;
    let x = |d: f64| s * (half - d);
    let back = if priority {
        plan.priority
    } else if f.code == "K3" && maternity_seat(&plan, s, mid, 0.) {
        // The bank with the pink ends is pale blue between them.
        // https://transphoto.org/photo/1871748/ (set 316, February 2022)
        rgb(0x9db1e0)
    } else if f.code == "K4" && maternity_seat(&plan, s, mid, 0.) {
        // So is that of 4059. https://blog.naver.com/sedongjae33/223443525769
        rgb(0x86a3d8)
    } else {
        plan.seat
    };
    let frame = |z: f64, h: f64, d: f64| [x(d), y + h, z];
    // Suspended steel seat beams and the recessed equipment grille.
    m.box_(RAIL, rgb(0x66696b), frame(mid, 0.315, 0.36), [0.435, 0.071, b - a]);
    m.box_(RUBBER, rgb(0x484b4d), frame(mid, 0.268, 0.326), [0.383, 0.127, b - a - 0.13]);
    if !m.detailed {
        for MouldedSeat { z, pitch, pink } in seats.iter().copied() {
            let tint = if pink { seat_colour(&plan, SeatKind::Maternity) } else { back };
            m.box_(GEL, tint, frame(z, 0.409, 0.39), [0.464, 0.105, pitch]);
            m.box_(GEL, tint, frame(z, 0.634, 0.168), [0.104, 0.4, pitch]);
        }
        return;
    }
    // Shallow ventilated enclosures under the moulded seats are suspended,
    // leaving a strip of clear floor all the way under the bench.
    for j in js::range(0., 5.) {
        m.box_(RAIL, STEEL, frame(mid, 0.209 + j * 0.028, 0.524), [0.016, 0.014, b - a - 0.11]);
    }
    for j in js::range_to(0., count) {
        m.box_(RAIL, STEEL, frame(mix(a + 0.059, b - 0.059, j / count), 0.266, 0.531), [0.019, 0.12, 0.029]);
    }
    // Seat sections in metres, from the underside of the front lip to
    // the top of the backrest. Cross sections narrow towards the seams.
    let shell = [
        [0.118, 0.354],
        [0.59, 0.354],
        [0.633, 0.374],
        [0.648, 0.41],
        [0.642, 0.44],
        [0.62, 0.46],
        [0.545, 0.46],
        [0.37, 0.431],
        [0.296, 0.43],
        [0.253, 0.452],
        [0.234, 0.491],
        [0.208, 0.675],
        [0.178, 0.817],
        [0.15, 0.844],
        [0.118, 0.835],
    ];
    for MouldedSeat { z, pitch, pink } in seats.iter().copied() {
        let color = if pink { seat_colour(&plan, SeatKind::Maternity) } else { back };
        let shape = |u: f64, outer: bool| {
            shell
                .iter()
                .copied()
                .enumerate()
                .map(|(k, [d, h])| {
                    let k = k as f64;
                    {
                        // Identical sample counts keep the white rim aligned to the insert.
                        let pad = if outer { 0. } else { 0.014 + 0.011 * js::pow(js::abs(u), 3.) };
                        frame(
                            z + pitch * u * (if outer { 0.498 } else { 0.438 }),
                            h + (if k >= 4. && k <= 10. { pad } else { 0. }),
                            d + (if k >= 10. && k <= 13. { pad } else { 0. }),
                        )
                    }
                })
                .collect::<Vec<_>>()
        };
        m.loft(LINING, WHITE, &shape(-1., true), &shape(1., true), true);
        // A narrow white moulding remains visible between adjacent shells.
        for side in SIDES {
            m.loft(LINING, WHITE, &shape(side, true), &shape(side, false), true);
        }
        let steps = 5.;
        for n in js::range(0., steps) {
            m.loft(GEL, color, &shape(2. * n / steps - 1., false), &shape(2. * (n + 1.) / steps - 1., false), true);
        }
        if pink {
            if f.code == "K3" {
                m.box_(LINING, rgb(0xc5c6c7), frame(z, 1.109, 0.119), [0.008, 0.385, 0.37]);
            }
            maternity_mark(m, f, s, z);
        }
    }
    let rack = 0.883;
    for q in SIDES {
        let z = if q < 0. { a } else { b };
        side_screen(m, f, s, z, q);
    }
    if !priority {
        // 316: the stanchion is offset from the middle, alongside seat four.
        // https://img.khan.co.kr/news/2022/02/14/l_2022021401001566500139982.jpg
        let splits = if f.code == "K2" {
            vec![2., 4.]
        } else if f.code == "K3" {
            vec![if s > 0. { 4. } else { 2. }]
        } else {
            vec![3.]
        };
        for position in splits.iter().copied() {
            let z = seats[position as usize].z - seats[position as usize].pitch / 2.;
            m.tube(
                RAIL,
                STEEL,
                &[
                    frame(z, 0.313, 0.48),
                    frame(z, 0.312, 0.635),
                    frame(z, 0.329, 0.684),
                    frame(z, 0.386, 0.706),
                    frame(z, 0.986, 0.713),
                    frame(z, 1.411, 0.68),
                    frame(z, 1.756, half - rack),
                    frame(z, 1.91, half - 0.726),
                ],
                0.016,
                10.,
                false,
            );
        }
    }
    let A = frame(a, 1.793, 0.142);
    let B = frame(a, 2.168, 0.329);
    m.loft(LINING, rgb(0xe6e7e5), &[A, B], &[frame(b, 1.793, 0.142), frame(b, 2.168, 0.329)], false);
    if !priority {
        let p = |k: f64, h: f64| frame(mid + s * k, 1.98 + h, 0.244 + 0.499 * h);
        let n = (if mid * s < -0.1 {
            0.
        } else if mid * s > 0.1 {
            2.
        } else {
            1.
        }) + (if s > 0. && f.code != "K2" { 3. } else { 0. });
        m.ring(RAIL, STEEL, &p, 0., 0., 0.678, 0.314, 0.008, 0.009);
        m.sticker(STICKER, PLACARD.ad[(n) as usize], &p, 0., 0., 0.66, 0.296);
        if f.code == "K3" {
            for q in SIDES {
                let holder = |u: f64, v: f64| frame(mid + q * 1.183 + u, 1.522 + v, 0.122);
                m.ring(RAIL, STEEL, &holder, 0., 0., 0.433, 0.313, 0.006, 0.013);
                m.round(PANE, rgb(0xcad6e0), &holder, 0., 0., 0.407, 0.287, 0.004, 5.);
            }
        }
    }
}

/// Where the straps of the Korail cars hang from a rail between `a` and `b`.
pub fn korail_straps(f: &TrainSpec, a: f64, b: f64) -> Vec<Strap> {
    let uneven = moulded(f) || f.code == "Kh";
    let mut out = vec![];
    // Allow for the attachment collars at the ends of each overhead rail span.
    for bay in js::range(0., 10.) {
        let start = mix(a + 0.02, b - 0.02, bay / 10.);
        let end = mix(a + 0.02, b - 0.02, (bay + 1.) / 10.);
        for i in js::range(0., 5.) {
            let z = mix(start, end, (i + 0.5) / 5.);
            if f.doors.iter().copied().any(|d| js::abs(d - z) < 0.26) {
                continue;
            }
            let down = if js::abs(z) > 7.75 {
                0.256
            } else if uneven && js::truthy(i % 2.) {
                0.216
            } else {
                0.164
            };
            out.push(Strap { z, low: f.floor + 1.91 - down, bar: 0.101 });
        }
    }
    out
}
/// The same of the other cars whose rails run on past the doors.
pub fn long_straps(f: &TrainSpec, a: f64, b: f64) -> Vec<Strap> {
    let trim = saloon_profile(f).unwrap().trim;
    let h = f.floor + 1.91;
    // Each Kb car has 32 straps. Four groups per car start and end with
    // a lower handhold. https://www.ictr.or.kr/main/bbs/bbsMsgDetail.do?bcd=report&msg_seq=1834
    if trim == Trim::Ic2 {
        let hung = js::range(0., 16.).map(|k| {
            let z = (if k < 8. { -0.5 } else { 0.5 }) * f.doors[2] + (k % 8. - 3.5) * 0.369;
            Strap { z, low: h - (if k % 8. == 0. || k % 8. == 7. { 0.261 } else { 0.153 }), bar: 0.111 }
        });
        return hung.collect();
    }
    let clear = if trim == Trim::Gtx {
        0.94
    } else if door_monitor(f) {
        0.44
    } else {
        0.28
    };
    let along = js::range(0., 51.).map(|k| (k, mix(a, b, (k + 0.5) / 51.)));
    let free = along.filter(|(_, z)| !f.doors.iter().any(|d| js::abs(d - z) < clear));
    let hung = free.map(|(k, z)| {
        let low = if trim == Trim::Gtx { stem_foot(f, z, k) } else { h - (if js::abs(z) > 7.75 { 0.261 } else { 0.153 }) - (if k % 2. == 1. { 0.054 } else { 0. }) };
        Strap { z, low, bar: 0.111 }
    });
    hung.collect()
}

fn korail_handles(m: &CoachMesh, f: &TrainSpec, r: f64, a: f64, b: f64) {
    let modern = moulded(f);
    let h = f.floor + 1.91;
    let color = saloon_profile(f).unwrap().strap;
    let grip = [
        [-0.013, 0.006],
        [0.013, 0.006],
        [0.039, -0.023],
        [0.058, -0.066],
        [0.06, -0.081],
        [0.054, -0.095],
        [0.042, -0.101],
        [-0.042, -0.101],
        [-0.054, -0.095],
        [-0.06, -0.081],
        [-0.058, -0.066],
        [-0.039, -0.023],
    ];
    for Strap { z, low: y, .. } in korail_straps(f, a, b) {
        m.tube(LOOP, color, &grip.iter().copied().map(|[u, v]| [r + u, y + v, z]).collect::<Vec<_>>(), 0.0102, 6., true);
        if f.code == "Kc" {
            m.box_(STRAP, color, [r, (h + y) / 2. - 0.012, z], [0.026, h - y - 0.012, 0.029]);
            m.box_(LOOP, color, [r, y + 0.019, z], [0.029, 0.034, 0.036]);
            m.sleeve(RAIL, STEEL, [r, h, z], 0.018, 0.017, 0.024, 10.);
            continue;
        }
        // Flexible belt wraps around the rail, then enters the rigid ferrule.
        m.tube(
            STRAP,
            if modern { rgb(0xb1b8b6) } else { rgb(0xddd9c5) },
            &[
                [r - 0.004, y + 0.05, z],
                [r - 0.022, h - 0.016, z],
                [r - 0.02, h + 0.01, z],
                [r - 0.01, h + 0.021, z],
                [r + 0.01, h + 0.021, z],
                [r + 0.02, h + 0.01, z],
                [r + 0.022, h - 0.016, z],
                [r + 0.004, y + 0.05, z],
            ],
            0.006,
            5.,
            false,
        );
        m.rod(LOOP, color, [r, y + 0.003, z], [r, y + 0.069, z], 0.015, 8., 0.015, true);
    }
}

fn ceiling(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    let first = korail(f);
    let modern = moulded(f);
    let y = f.floor;
    let t = g.ceiling;
    let plan = saloon_profile(f).unwrap();
    let side_displays = door_monitor(f);
    let metal = plan.trim == Trim::Stainless;
    let nine = plan.trim == Trim::Nine;
    let gtx = plan.trim == Trim::Gtx;
    let broken = broken_rails(&f.code, plan.trim);
    let legacy = f.code == "Kd" || f.code == "K1" && !modern;
    let a = ceiling_start(f, g) + 0.035;
    let b = g.back - 0.04;
    let mid = (a + b) / 2.;
    let l = b - a;
    for side in SIDES {
        let x = side * (if gtx { 0.949 } else { 0.565 });
        m.box_(LINING, rgb(0xd8d9d5), [x, t - 0.044, mid], [0.204, 0.086, l]);
        if gtx {
            // Inclined diffuser strips above the screens and handrails.
            let n = if m.detailed { 10. } else { 1. };
            let at = |u: f64, z: f64| [x + side * u, t - 0.151 - 0.64 * u, z];
            for k in js::range(0., n) {
                m.sheet(LIGHT, rgb(0xf9fbff), &at, -0.086, a + k * l / n + 0.021, 0.086, a + (k + 1.) * l / n - 0.021, None);
            }
            m.box_(RAIL, STEEL, at(0.091, mid), [0.021, 0.028, l]);
        } else if f.number == "5111" && m.detailed {
            // Paired fluorescent tubes and individual sockets on the earlier stock.
            for n in js::range(0., 10.) {
                for q in SIDES {
                    let start = a + n * l / 10.;
                    let end = start + l / 10.;
                    let lamp = |z: f64| [x + q * 0.039, t - 0.101, z];
                    m.rod(LIGHT, rgb(0xfffcf2), lamp(start + 0.04), lamp(end - 0.04), 0.017, 7., 0.017, true);
                    m.rod(RUBBER, rgb(0x535659), lamp(start + 0.006), lamp(start + 0.042), 0.02, 7., 0.02, true);
                    m.rod(RUBBER, rgb(0x535659), lamp(end - 0.042), lamp(end - 0.006), 0.02, 7., 0.02, true);
                }
            }
        } else if m.detailed && (metal || nine || modern) {
            // The stainless cars have regularly spaced fluorescent diffusers,
            // with exposed ceiling crossmembers in the intervening gaps.
            let n = if nine {
                13.
            } else if metal {
                12.
            } else {
                10.
            };
            for k in js::range(0., n) {
                let z = mix(a, b, (k + 0.5) / n);
                m.box_(RAIL, rgb(0xadadab), [x, t - 0.09, z], [0.172, 0.018, l / n - 0.165]);
                m.box_(LIGHT, rgb(0xfafcfe), [x, t - 0.104, z], [0.156, 0.015, l / n - 0.195]);
            }
        } else {
            m.box_(LIGHT, rgb(0xf6faff), [x, t - 0.092, mid], [0.163, 0.024, l - 0.02]);
        }
        for q in SIDES {
            m.box_(RAIL, rgb(0xdcdedc), [x + q * 0.091, t - 0.096, mid], [0.015, 0.023, l]);
        }
        if !gtx {
            m.box_(
                LINING,
                plan.stripe,
                [side * 0.409, t - 0.023, mid],
                [
                    if modern {
                        0.075
                    } else if metal {
                        0.049
                    } else {
                        0.028
                    },
                    0.052,
                    l,
                ],
            );
        }
        if !m.detailed {
            continue;
        }
        for k in js::range(0., 10.) {
            let z = mix(a, b, k / 10.);
            if !metal && !nine && !modern && !gtx {
                m.box_(RAIL, rgb(0x999ea2), [x, t - 0.104, z], [0.19, 0.01, 0.017]);
            }
            m.box_(RAIL, rgb(0xb6b6b4), [side * 0.931, t - 0.016, z], [0.52, 0.028, 0.014]);
        }
        if broken {
            continue;
        }
        let r = side * 0.726;
        let h = y + 1.91;
        m.rod(RAIL, STEEL, [r, h, a], [r, h, b], 0.017, 10., 0.017, true);
        for k in js::range_to(0., 10.) {
            let z = mix(a + 0.02, b - 0.02, k / 10.);
            if gtx {
                m.rod(RAIL, STEEL, [r, h, z], [r, t - 0.154, z], 0.014, 7., 0.014, true);
                m.rod(RAIL, STEEL, [r, t - 0.154, z], [r, t, z], 0.018, 8., 0.018, true);
            } else {
                let fairing = f.code == "Kc" || f.code == "Ki";
                let mat = if plan.trim == Trim::Rotem || fairing { LINING } else { RAIL };
                m.tube(
                    mat,
                    if fairing { rgb(0xf0efee) } else { STEEL },
                    &[[r, h, z], [r + side * 0.048, h + 0.018, z], [side * 0.885, h + 0.218, z], [side * 0.896, t, z]],
                    if fairing { 0.029 } else { 0.015 },
                    9.,
                    false,
                );
            }
            m.sleeve(RAIL, STEEL, [r, h, z], 0.041, 0.017, 0.027, 10.);
        }
        if first {
            korail_handles(m, f, r, a, b);
            continue;
        }
        for Strap { z, low, .. } in long_straps(f, a, b) {
            if gtx {
                // Blue loops under pale stems, set A06 in August 2025.
                // https://commons.wikimedia.org/wiki/File:20250815_GTX_A06편성_내부.jpg
                handle(m, f, r, z, low, plan.strap, rgb(0xc3c4cb));
                continue;
            }
            let grip = if plan.trim == Trim::Rotem && side < 0. { rgb(0xa22f3b) } else { plan.strap };
            let loop_shape = [
                [-0.014, 0.004],
                [0.014, 0.004],
                [0.055, -0.061],
                [0.062, -0.086],
                [0.057, -0.103],
                [0.041, -0.111],
                [-0.041, -0.111],
                [-0.057, -0.103],
                [-0.062, -0.086],
                [-0.055, -0.061],
            ];
            m.tube(LOOP, grip, &loop_shape.iter().copied().map(|[u, v]| [r + 0.98 * u, low + v, z + 0.19 * u]).collect::<Vec<_>>(), 0.0108, 8., true);
            let belt = if plan.trim == Trim::Seohae || plan.trim == Trim::Ic2 {
                grip
            } else if plan.trim == Trim::Rotem {
                rgb(0xe2daca)
            } else {
                rgb(0xbfc1bc)
            };
            m.box_(STRAP, belt, [r, (low + h) / 2. - 0.009, z], [0.014, h - low - 0.021, 0.031]);
            m.sleeve(RAIL, STEEL, [r, h, z], 0.02, 0.017, 0.024, 10.);
            m.box_(LOOP, grip, [r, low + 0.005, z], [0.037, 0.036, 0.034]);
        }
    }
    if broken && m.detailed {
        hand_rails(m, f, &plan, t, a, b);
    }
    if !m.detailed {
        if !legacy && !side_displays {
            for z in [-4.6, 4.6] {
                m.box_(LINING, WHITE, [0., t - 0.212, z], [1.164, 0.34, 0.12]);
                for q in SIDES {
                    m.box_(GEL, rgb(0x879aae), [q * 0.254, t - 0.227, z], [0.466, 0.27, 0.126]);
                }
            }
        }
        return;
    }
    if gtx {
        for z in [-3.1, 3.1] {
            m.rod(LINING, WHITE, [0., t - 0.074, z], [0., t - 0.121, z], 0.086, 16., 0.086, true);
            m.rod(GEL, rgb(0x394346), [0., t - 0.121, z], [0., t - 0.155, z], 0.048, 16., 0.048, true);
            m.rod(RUBBER, rgb(0x171a1d), [0., t - 0.155, z], [0., t - 0.164, z], 0.034, 12., 0.034, true);
        }
    }
    if broken || gtx {
        ceiling_grille(m, t, a, b);
        if matches!(plan.trim, Trim::Moulded | Trim::Dx) {
            lamp_seams_and_vents(m, f, t, a, b);
        }
    }
    for n in js::range(0., if broken || gtx { 0. } else { 12. }) {
        let z = mix(a, b, (n + 0.5) / 12.);
        let vent = l / 12.
            * (if modern {
                0.19
            } else if metal {
                0.39
            } else {
                0.91
            });
        m.box_(LINING, if metal { rgb(0xe1e1dc) } else { rgb(0xc8c9ca) }, [0., t - 0.026, z], [0.68, 0.052, l / 12. - 0.014]);
        m.box_(RUBBER, rgb(0x4b5057), [0., t - 0.058, z], [0.32, 0.014, vent]);
        for j in js::range_to(-6., 6.) {
            m.box_(RAIL, rgb(0xacaeac), [j * 0.024, t - 0.069, z], [0.011, 0.02, vent - 0.01]);
        }
        if metal || modern {
            for s in SIDES {
                m.box_(RAIL, rgb(0x777d7e), [s * 0.174, t - 0.054, z], [0.009, 0.009, l / 12.]);
            }
        }
        if n % 3. == 1. {
            m.rod(LINING, rgb(0xededec), [0.246, t - 0.062, z], [0.246, t - 0.092, z], 0.062, 14., 0.062, true);
        }
    }
    if side_displays {
        for z in [-4.6, 4.6] {
            m.rod(LINING, WHITE, [0., t - 0.096, z], [0., t - 0.068, z], 0.098, 14., 0.098, true);
            m.rod(RUBBER, rgb(0x273336), [0., t - 0.132, z], [0., t - 0.095, z], 0.052, 14., 0.078, true);
            m.rod(GEL, rgb(0x78888e), [0., t - 0.136, z], [0., t - 0.131, z], 0.019, 9., 0.019, true);
        }
        return;
    }
    for z in [-4.6, 4.6] {
        let y = t - (if legacy { 0.178 } else { 0.227 });
        if !legacy {
            // Two separate panels in one housing, with an inset central grille.
            let narrow = plan.trim == Trim::Rotem || plan.trim == Trim::Incheon;
            let half = if narrow { 0.206 } else { 0.254 };
            let width = if narrow { 0.365 } else { 0.456 };
            let height = if narrow { 0.272 } else { 0.256 };
            m.housing(LINING, WHITE, [0., y, z], [if narrow { 1.046 } else { 1.164 }, 0.351, 0.12], 0.028, 'z', 4.);
            m.box_(LINING, rgb(0xc5cbca), [0., t - 0.046, z], [0.366, 0.106, 0.09]);
            for s in SIDES {
                let face = flat_at(z + s * 0.068);
                for q in SIDES {
                    let x = q * s * half;
                    m.box_(RUBBER, rgb(0x23262b), [x, y, z + s * 0.059], [width + 0.013, height + 0.018, 0.013]);
                    m.sticker(MONITOR, if q < 0. { SCREEN.door_lcd } else { SCREEN.door_ad }, &face, x, y, s * width, height);
                    let bolt = s * q * (if narrow { 0.451 } else { 0.542 });
                    m.rod(RAIL, STEEL, [bolt, y + 0.11, z + s * 0.059], [bolt, y + 0.11, z + s * 0.068], 0.009, 7., 0.009, true);
                }
                for n in js::range_to(-2., 2.) {
                    m.box_(RUBBER, rgb(0x616364), [n * 0.006, y, z + s * 0.061], [0.003, 0.088 - js::abs(n) * 0.009, 0.004]);
                }
            }
            continue;
        }
        m.housing(LINING, if f.code == "Kd" { rgb(0x25272b) } else { WHITE }, [0., y, z], [1.091, 0.264, 0.118], 0.021, 'z', 4.);
        m.box_(RUBBER, rgb(0x25272b), [0., y, z], [1.015, 0.207, 0.124]);
        for s in SIDES {
            m.box_(RAIL, STEEL, [s * 0.398, t - 0.051, z], [0.031, 0.116, 0.064]);
            m.sticker(MONITOR, SCREEN.travel, &flat_at(z + s * 0.064), 0., y, s * 0.988, 0.181);
            for i in js::range_to(-3., 3.) {
                m.box_(RUBBER, rgb(0x434547), [s * 0.524, y + i * 0.017, z], [0.017, 0.006, 0.12]);
            }
        }
    }
}

fn vestibule(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, z: f64, side: f64) {
    let y = f.floor;
    let w = g.half - 0.112;
    let first = korail(f);
    let modern = moulded(f);
    let at = |v: f64| flat_at(z + side * v);
    let trim = saloon_profile(f).unwrap().trim;
    // No doors between the cars of Line 9: 61a-6962kr.jpg, 61a-6963kr.jpg.
    let nine = trim == Trim::Nine;
    let steel_door = trim == Trim::Stainless || trim == Trim::Incheon || f.number == "5111";
    let through = modern || trim == Trim::Moulded || trim == Trim::Dx || trim == Trim::Gtx || trim == Trim::Ic2 || nine;
    let radius = if through {
        0.556
    } else if steel_door {
        0.42
    } else {
        0.453
    };
    let wall = if modern {
        rgb(0x758395)
    } else if trim == Trim::Gtx {
        rgb(0x96b0c1)
    } else if matches!(&*f.code, "K3" | "K4") {
        rgb(0xd9d0bd)
    } else {
        WHITE
    };
    for k in SIDES {
        m.sheet(LINING, wall, &at(0.), k * radius, y, k * w, g.ceiling, None);
        m.box_(RAIL, STEEL, [k * radius, y + 1.01, z + side * 0.016], [0.046, 2.01, 0.048]);
        let centre = k
            * (if first {
                1.025
            } else if through {
                1.041
            } else {
                0.977
            });
        m.ring(RAIL, rgb(0xbfc4c4), &at(0.003), centre, y + 1.376, 0.544, 0.397, 0.019, 0.018);
        if m.detailed {
            let ad = if k * side > 0. { PLACARD.ad[0] } else { PLACARD.ad[2] };
            m.sticker(STICKER, ad, &at(0.005), centre, y + 1.376, side * 0.513, 0.368);
        }
        m.sticker(STICKER, PLACARD.access_bar, &at(0.007), centre, y + 1.65, side * 0.505, 0.112);
        m.ring(RAIL, rgb(0xaaaeb0), &at(0.009), k * 0.982, y + 0.716, 0.48, 0.362, 0.013, 0.005);
    }
    m.sheet(LINING, wall, &at(0.), -radius, y + 1.992, radius, g.ceiling, None);
    if trim == Trim::Gtx {
        gtx_end_led(m, f, side, z);
    } else if trim == Trim::Dx && m.detailed {
        m.box_(RUBBER, rgb(0x444644), [0., y + 2.114, z + side * 0.021], [0.392, 0.225, 0.036]);
        m.sticker(MONITOR, SCREEN.door_ad, &at(0.041), 0., y + 2.114, side * 0.35, 0.197);
    } else if !through || modern || nine {
        if m.detailed && f.code != "K1" {
            m.sticker(MONITOR, SCREEN.car_label, &at(0.012), 0., y + 2.116, side * 0.275, 0.098);
        } else {
            m.box_(LINING, rgb(0xd5d6ce), [0., y + 2.116, z + side * 0.008], [0.275, 0.098, 0.009]);
        }
    }
    m.box_(RAIL, STEEL, [0., y + 0.009, z], [radius * 2., 0.018, 0.138]);
    if through {
        // Clear passage into the next coach with ribbed bellows and a segmented sill.
        for k in SIDES {
            m.box_(RUBBER, rgb(0x343a3d), [k * (radius - 0.029), y + 1., z], [0.046, 2., 0.212]);
            for n in js::range(0., 5.) {
                m.box_(RAIL, rgb(0x899390), [k * (radius - 0.06), y + 1., z + n * 0.039 - 0.079], [0.02, 2., 0.012]);
            }
        }
        for n in js::range(0., 4.) {
            m.box_(RAIL, rgb(0xb6bbba), [0., y + 0.013, z + n * 0.038 - 0.057], [radius * 1.82, 0.015, 0.033]);
        }
    } else if steel_door {
        // A sliding end door has a single high window and sheet metal kick panel.
        m.leaf(-side, -side * 0.7, || {
            m.ring(RAIL, STEEL, &at(-0.024), 0., y + 1., 0.829, 1.978, 0.044, 0.047);
            m.sheet(LINING, rgb(0xc8cbca), &at(-0.019), -0.37, y + 0.036, 0.37, y + 0.86, None);
            m.sheet(LINING, rgb(0xc8cbca), &at(-0.019), -0.37, y + 1.7, 0.37, y + 1.953, None);
            for s in SIDES {
                m.sheet(LINING, rgb(0xc8cbca), &at(-0.019), s * 0.24, y + 0.86, s * 0.37, y + 1.7, None);
            }
            m.ring(RUBBER, rgb(0x30343a), &at(-0.017), 0., y + 1.28, 0.535, 0.891, 0.078, 0.037);
            m.round(WINDOW, rgb(0x436366), &at(-0.015), 0., y + 1.28, 0.472, 0.826, 0.05, 5.);
            let handle = |d: f64, h: f64| at(d)(0.315 * side, y + h);
            m.tube(
                RAIL,
                STEEL,
                &[handle(-0.02, 0.75), handle(0.034, 0.75), handle(0.045, 0.765), handle(0.045, 1.108), handle(0.034, 1.125), handle(-0.02, 1.125)],
                0.013,
                8.,
                false,
            );
        });
    } else if trim == Trim::Rotem {
        // Two glass leaves in steel frames under a steel header, with a low
        // frosted band. https://2427junction.com/61a-2s06kr.jpg
        for q in SIDES {
            m.leaf(-side, q * 0.4, || {
                let x = q * 0.2215;
                m.ring(RAIL, STEEL, &at(-0.024), x, y + 1., 0.443, 1.978, 0.026, 0.045);
                m.round(WINDOW, rgb(0x7aa3a1), &at(-0.018), x, y + 1., 0.353, 1.869, 0.021, 5.);
                m.sheet(GEL, rgb(0x9fafa9), &at(-0.014), x - 0.17, y + 0.09, x + 0.17, y + 0.24, None);
                m.box_(RUBBER, rgb(0x30343a), [q * 0.022, y + 1.03, z + side * 0.004], [0.022, 0.1, 0.012]);
            });
        }
    } else {
        // Tinted automatic gangway door, with a low warning band. Keep the
        // aperture transparent so the adjoining coach is visible through it.
        m.leaf(-side, -side * 0.72, || {
            m.ring(RAIL, STEEL, &at(-0.024), 0., y + 1., 0.886, 1.978, 0.026, 0.058);
            m.round(WINDOW, rgb(0x7aa3a1), &at(-0.018), 0., y + 1., 0.779, 1.869, 0.021, 5.);
            for [h, w] in [[0.689, 0.094], [1.182, 0.028]] {
                m.sheet(GEL, rgb(0x9fafa9), &at(-0.014), -0.385, y + h - w / 2., 0.385, y + h + w / 2., None);
            }
            if f.code == "Kd" || f.number == "311047" {
                // Green film on the foot of the door, fading out upwards.
                for (k, color) in [rgb(0x8fae2c), rgb(0x9cb83f), rgb(0xa9c066)].into_iter().enumerate() {
                    let from = y + 0.09 + 0.09 * k as f64;
                    m.sheet(GEL, color, &at(-0.014), -0.385, from, 0.385, from + 0.09, None);
                }
            }
            m.box_(RAIL, STEEL, [side * 0.407, y + 0.993, z + side * 0.017], [0.085, 0.16, 0.061]);
            m.rod(GEL, rgb(0x459d77), at(0.049)(side * 0.407, y + 0.993), at(0.053)(side * 0.407, y + 0.993), 0.024, 9., 0.024, true);
        });
    }
    if m.detailed {
        let x = side * (radius + (if modern { 0.108 } else { 0.133 }));
        m.sticker(STICKER, PLACARD.call, &at(0.017), x, y + 1.255, side * 0.152, 0.218);
        m.box_(LINING, rgb(0xb2b4b3), [x, y + 0.495, z + side * 0.026], [0.205, 0.576, 0.057]);
        m.rod(GEL, rgb(0xb62125), [x, y + 0.243, z + side * 0.111], [x, y + 0.651, z + side * 0.111], 0.073, 14., 0.073, true);
        m.box_(RUBBER, rgb(0x2b3131), [x, y + 0.685, z + side * 0.115], [0.115, 0.039, 0.069]);
        m.box_(RAIL, STEEL, [x, y + 0.367, z + side * 0.11], [0.162, 0.044, 0.156]);
    }
}

// The wheelchair space replaces an end bank only on selected coaches. Keep
// the ordinary seat banks and equipment in the shared middle-car model.
pub fn individual_end_bay(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, car: f64) {
    if f.code == "Ko" {
        return gtx_end_bay(m, f, g, car);
    }
    if f.code != "K3" {
        return;
    }
    let a = f.doors[f.doors.len() - 1] + f.door_width / 2. + 0.088;
    let b = g.back - 0.14;
    let mid = (a + b) / 2.;
    // Four wireless cradles in cars 1, 4, 7 and 10. Side estimated.
    // https://www.khan.co.kr/article/202202141014001
    if car % 3. != 0. {
        m.sticker(STICKER, PLACARD.access_bar, &(|u: f64, v: f64| [0.121 - g.half, f.floor + v, mid + u]), 0., 1.357, -0.476, 0.105);
        return bench(m, f, -1., a, b, true);
    }
    let y = f.floor;
    let z = g.back - 0.031;
    let cx = -0.993;
    let at = |v: f64| flat_at(z - v);
    m.housing(LINING, rgb(0xc2c9cd), [cx, y + 0.714, z - 0.013], [0.452, 0.269, 0.027], 0.024, 'z', 4.);
    m.round(RUBBER, rgb(0x30363f), &at(0.029), cx, y + 0.714, 0.408, 0.216, 0.013, 5.);
    for row in SIDES {
        for column in SIDES {
            let u = cx + column * 0.111;
            let v = y + 0.714 + row * 0.048;
            m.round(RUBBER, rgb(0x11161b), &at(0.031), u, v, 0.14, 0.064, 0.007, 5.);
            m.box_(RAIL, rgb(0x74848f), [u, v - 0.029, z - 0.04], [0.1, 0.008, 0.025]);
            for sign in SIDES {
                m.rod(
                    LIGHT,
                    if sign == 1. { rgb(0x4db69d) } else { rgb(0x682732) },
                    at(0.032)(u + sign * 0.006, v - 0.039),
                    at(0.036)(u + sign * 0.006, v - 0.039),
                    0.0025,
                    6.,
                    0.0025,
                    true,
                );
            }
            m.rod(
                RAIL,
                STEEL,
                at(0.028)(cx + column * 0.207, y + 0.714 + row * 0.105),
                at(0.033)(cx + column * 0.207, y + 0.714 + row * 0.105),
                0.005,
                6.,
                0.005,
                true,
            );
        }
    }
    let pad = |d: f64, h: f64, u: f64| [d - g.half, y + h, mid + u];
    m.housing(UPHOLSTERY, rgb(0x378bb6), pad(0.168, 0.642, 0.), [0.087, 0.289, 1.18], 0.036, 'x', 4.);
    m.tube(
        RAIL,
        STEEL,
        &[
            pad(0.115, 0.835, -0.689),
            pad(0.226, 0.835, -0.689),
            pad(0.246, 0.835, -0.669),
            pad(0.246, 0.835, 0.669),
            pad(0.226, 0.835, 0.689),
            pad(0.115, 0.835, 0.689),
        ],
        0.016,
        9.,
        false,
    );
    m.sticker(STICKER, PLACARD.access, &(|u: f64, v: f64| pad(0.122, v, u)), 0., 1.357, -0.313, 0.156);
}

pub fn seoul_saloon(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, cab: bool) {
    let y = f.floor;
    let w = g.half - 0.11;
    let plan = saloon_profile(f).unwrap();
    let floor = top_at(y + 0.002);
    let aisle = plan.width;
    m.sheet(VINYL, plan.aisle, &floor, -aisle, g.cab_back, aisle, g.back, None);
    for s in SIDES {
        if f.code == "K3" || f.code == "Kg" {
            // One floor colour with a dark seam on either side of the aisle.
            m.sheet(VINYL, rgb(if f.code == "Kg" { 0x263b5c } else { 0x4c535c }), &top_at(y + 0.004), s * aisle - 0.003, g.cab_back, s * aisle + 0.003, g.back, None);
        }
        m.sheet(VINYL, plan.border, &floor, s * aisle, g.cab_back, s * w, g.back, None);
        for z in f.doors.iter().copied() {
            m.sheet(VINYL, rgb(0xe6b332), &top_at(y + 0.005), s * (w - 0.03), z - f.door_width / 2., s * w, z + f.door_width / 2., None);
        }
        let edge = f.door_width / 2. + 0.088;
        for i in js::range(0., f.doors.len() as f64 - 1.) {
            bench(m, f, s, f.doors[i as usize] + edge, f.doors[(i + 1.) as usize] - edge, false);
        }
        if s == 1. || (f.code != "Ko" && f.code != "K3") {
            bench(m, f, s, f.doors[f.doors.len() - 1] + edge, g.back - 0.14, true);
        }
        if !cab {
            bench(m, f, s, g.cab_back + 0.14, f.doors[0] - edge, true);
        }
    }
    ceiling(m, f, g);
    vestibule(m, f, g, g.back - 0.031, -1.);
    if !cab {
        vestibule(m, f, g, g.cab_back, 1.);
    }
}

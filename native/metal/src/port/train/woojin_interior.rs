//! src/train/woojin-interior.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::line5::{Place, line_five_bench, line_five_seats};
use crate::train::placards::PLACARD;
use crate::train::util::*;

const IVORY: f64 = rgb(0xecebe5);
const METAL: f64 = rgb(0xd1d5d3);

// The moulded pan, lumbar curve and upright back form a continuous shell.
// The softer insert narrows near the top of the back and around the lip.
pub fn woojin_bench(m: &CoachMesh, f: &TrainSpec, s: f64, a: f64, b: f64) {
    let seats = line_five_bench(a, b, s);
    if !js::truthy(seats.len() as f64) {
        return;
    }
    let mid = (a + b) / 2.;
    let half = f.width / 2.;
    let y = f.floor;
    let x = |d: f64| s * (half - d);
    let pt = |d: f64, h: f64, z: f64| [x(d), y + h, z];
    let begin = seats[0].from;
    let end = seats[seats.len() - 1].to;
    m.box_(RAIL, rgb(0x909799), pt(0.317, 0.31, mid), [0.355, 0.118, end - begin - 0.07]);
    if !m.detailed {
        for Place { color, from, to } in seats.iter().copied() {
            m.box_(LINING, color, pt(0.396, 0.402, (from + to) / 2.), [0.452, 0.088, to - from]);
            m.box_(LINING, color, pt(0.171, 0.601, (from + to) / 2.), [0.083, 0.412, to - from]);
        }
        return;
    }
    let section = [
        [0.122, 0.817],
        [0.152, 0.821],
        [0.169, 0.805],
        [0.18, 0.756],
        [0.194, 0.643],
        [0.206, 0.542],
        [0.227, 0.489],
        [0.253, 0.467],
        [0.298, 0.45],
        [0.394, 0.443],
        [0.532, 0.449],
        [0.595, 0.456],
        [0.628, 0.449],
        [0.641, 0.427],
        [0.637, 0.394],
        [0.62, 0.372],
    ];
    let width = end - begin;
    m.box_(RUBBER, rgb(0x30343a), pt(0.5, 0.302, mid), [0.018, 0.107, width - 0.135]);
    for i in js::range(0., 5.) {
        m.box_(RAIL, rgb(0xc1c4c1), pt(0.511, 0.259 + i * 0.021, mid), [0.013, 0.009, width - 0.135]);
    }
    for i in js::range_to(0., seats.len() as f64) {
        m.box_(RAIL, rgb(0xadb4b2), pt(0.512, 0.297, begin + 0.071 + (width - 0.142) * i / seats.len() as f64), [0.018, 0.121, 0.024]);
    }
    for seat in seats.iter() {
        let c = (seat.from + seat.to) / 2.;
        let pitch = seat.to - seat.from;
        let curve = |t: f64, base: bool| {
            section
                .iter()
                .copied()
                .enumerate()
                .map(|(j, [d, h])| {
                    let j = j as f64;
                    {
                        let margin = if j < 4. {
                            0.012 * (4. - j)
                        } else if j >= 12. {
                            0.008 * (j - 12.)
                        } else {
                            0.
                        };
                        let rise = if base { 0. } else { 0.007 + 0.011 * js::pow(t, 4.) };
                        pt(
                            d + (if j < 8. { rise } else { 0. }),
                            h + (if j >= 7. && j < 13. { rise } else { 0. }),
                            c + t * (if base { pitch / 2. - 0.002 } else { pitch * 0.454 - margin }),
                        )
                    }
                })
                .collect::<Vec<_>>()
        };
        let shell = |v: f64| [&curve(v, true)[..], &[pt(0.12, 0.371, c + v * (pitch / 2. - 0.002))][..]].concat();
        m.loft(LINING, IVORY, &shell(-1.), &shell(1.), true);
        for q in SIDES {
            m.loft(LINING, IVORY, &curve(q, true), &curve(q, false), false);
        }
        for j in js::range(0., 6.) {
            m.loft(GEL, seat.color, &curve(-1. + j / 3., false), &curve(-1. + (j + 1.) / 3., false), false);
        }
        if seat.color == line_five_seats::PREGNANT {
            m.housing(RAIL, rgb(0xb7b9b5), pt(0.123, 1.032, c), [0.014, 0.366, 0.361], 0.02, 'x', 4.);
            m.sticker(STICKER, PLACARD.ad[5], &side_at(x(0.132)), c, y + 1.032, s * 0.311, 0.307);
            m.sticker(STICKER, PLACARD.maternity_floor, &(|u: f64, v: f64| [s * (half - 0.828 - v), y + 0.007, c - s * u]), 0., 0., 0.432, 0.362);
        }
    }
    if seats.len() as f64 == 6. {
        m.tube(
            RAIL,
            METAL,
            &[
                pt(0.147, 0.787, mid),
                pt(0.176, 0.468, mid),
                pt(0.288, 0.402, mid),
                pt(0.623, 0.394, mid),
                pt(0.697, 0.431, mid),
                pt(0.721, 0.508, mid),
                pt(0.721, 1.891, mid),
            ],
            0.018,
            10.,
            false,
        );
        m.rod(RAIL, METAL, pt(0.721, 1.89, mid), pt(half - 0.517, 1.89, mid), 0.017, 9., 0.017, true);
    }
    for q in SIDES {
        let z = if q < 0. { begin - 0.015 } else { end + 0.015 };
        let wall = [
            [0.119, 0.816],
            [0.235, 0.815],
            [0.265, 0.772],
            [0.285, 0.669],
            [0.348, 0.607],
            [0.574, 0.558],
            [0.674, 0.551],
            [0.684, 0.511],
            [0.684, 0.307],
            [0.119, 0.307],
        ];
        let rim = |dz: f64| wall.iter().copied().map(|[d, h]| pt(d, h, z + dz)).collect::<Vec<_>>();
        m.loft(LINING, IVORY, &rim(-0.014), &rim(0.014), true);
        for t in SIDES {
            m.fill(LINING, IVORY, &(|d: f64, h: f64| pt(d, h, z + t * 0.014)), &wall);
        }
        m.tube(RAIL, METAL, &rim(0.), 0.009, 6., true);
        m.box_(LINING, rgb(0xffc848), pt(0.687, 0.423, z), [0.014, 0.214, 0.031]);
        m.quad(FRIT, rgb(0xa8cad1), pt(0.136, 0.79, z), pt(0.664, 0.526, z), pt(0.664, 1.253, z), pt(0.136, 1.253, z), None, None, None);
        m.tube(RAIL, METAL, &[pt(0.118, 1.278, z), pt(0.65, 1.278, z), pt(0.687, 1.244, z), pt(0.687, 0.527, z)], 0.017, 9., false);
        m.rod(RAIL, METAL, pt(0.687, 1.244, z), pt(0.687, 1.891, z), 0.017, 9., 0.017, true);
        m.rod(RAIL, METAL, pt(0.687, 1.89, z), pt(half - 0.517, 1.89, z), 0.015, 9., 0.015, true);
        if seats.len() as f64 == 6. {
            m.housing(LINING, rgb(0xc6c9c8), pt(0.124, 1.545, z - q * 0.212), [0.014, 0.303, 0.38], 0.014, 'x', 4.);
            m.housing(LINING, rgb(0xe1e4e6), pt(0.133, 1.545, z - q * 0.212), [0.009, 0.275, 0.347], 0.008, 'x', 4.);
        }
    }
    m.box_(LINING, rgb(0xe2e3e1), pt(0.123, 1.967, mid), [0.018, 0.383, b - a]);
    m.box_(RAIL, rgb(0xb8bfbb), pt(0.136, 1.77, mid), [0.025, 0.011, b - a]);
    if seats.len() as f64 == 6. {
        m.housing(LINING, IVORY, pt(0.202, 1.973, mid), [0.141, 0.287, 0.604], 0.063, 'x', 4.);
        m.housing(LIGHT, rgb(0x507ac8), pt(0.274, 1.983, mid), [0.012, 0.104, 0.429], 0.047, 'x', 4.);
        m.housing(LINING, IVORY, pt(0.284, 1.983, mid), [0.012, 0.082, 0.427], 0.041, 'x', 4.);
    }
}

pub fn charging_bay(m: &CoachMesh, f: &TrainSpec, s: f64, z: f64) {
    let x = |depth: f64| s * (f.width / 2. - depth);
    let b = f.floor;
    m.housing(LINING, IVORY, [x(0.219), b + 0.745, z], [0.214, 0.105, 0.773], 0.038, 'x', 4.);
    m.housing(UPHOLSTERY, rgb(0x534892), [x(0.341), b + 0.657, z], [0.076, 0.275, 0.773], 0.052, 'x', 4.);
    if !m.detailed {
        return;
    }
    for q in SIDES {
        m.box_(RUBBER, rgb(0x151820), [x(0.215), b + 0.801, z + q * 0.11], [0.131, 0.006, 0.199]);
        m.rod(RAIL, METAL, [x(0.245), b + 0.798, z + q * 0.342], [x(0.245), b + 0.882, z + q * 0.342], 0.014, 8., 0.014, true);
    }
    m.rod(RAIL, METAL, [x(0.245), b + 0.882, z - 0.342], [x(0.245), b + 0.882, z + 0.342], 0.014, 8., 0.014, true);
    m.sticker(STICKER, PLACARD.access, &side_at(x(0.131)), z, b + 0.974, s * 0.274, 0.173);
    m.sheet(VINYL, rgb(0x777e80), &top_at(b + 0.004), x(0.35), z - 0.65, x(1.01), z + 0.65, None);
}

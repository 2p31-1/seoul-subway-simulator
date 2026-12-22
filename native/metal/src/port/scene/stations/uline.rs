//! src/scene/stations/uline.ts
use super::canopies::lift;
use crate::course::Platform;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const ROOF_DECK: Mat = mat("roof-deck");
const DANGSAN_SKYLIGHT: Mat = mat("dangsan-skylight");

/// Every U Line station is the same elevated hall: one arched roof across both
/// tracks, blue rooflights over them, and the concourse on the floor below.
/// https://commons.wikimedia.org/wiki/File:U_Line_Dongo_Station.JPG
/// All dimensions are photo estimates in metres above the running surface.
pub fn u_line_hall(route: &str, id: &str) -> bool {
    route.starts_with("Kj") && (DEPOT == id || id.strip_prefix("U1").is_some_and(|n| n.parse::<u8>().is_ok_and(|n| (10..=25).contains(&n))))
}
/// The platform inside the depot has no number.
const DEPOT: &str = "임시";
const SPRING: f64 = 4.98;
const RISE: f64 = 2.05;
const OVERHANG: f64 = 0.72;
pub const U_LINE_EAVE: f64 = 4.86;
#[allow(clippy::too_many_arguments)]
pub fn u_line_roof(b: &Batch, st: &Platform, lo: f64, hi: f64, a: f64, z: f64, edge: f64, beam: u32, soffit: u32) {
    // The temporary platform stands in a plain steel shed inside the depot.
    let depot = st.stop.code == DEPOT;
    // The deck faces the lit platform. Lift the surveyed photo colour, which
    // was taken against the sky, by the same factor as the Korail canopies.
    let soffit = lift(soffit);
    let mid = (lo + hi) / 2.;
    let half = (hi - lo) / 2. + OVERHANG;
    let top = |x: f64| SPRING + RISE * (1. - js::pow((x - mid) / half, 2.));
    let line = |from: f64, to: f64, n: f64, drop: f64| {
        (0..=n as usize)
            .map(|i| {
                let i = i as f64;
                let x = from + (to - from) * i / n;
                P(x, top(x) - drop)
            })
            .collect::<Vec<_>>()
    };
    let trim = if depot { 0x8f979b } else { 0x74c3d2 };
    let start = a - 0.5;
    let end = z + 0.5;
    // City Hall and the provincial office have narrower rooflights.
    let span = if matches!(&*st.stop.code, "U114" | "U120") { 0.21 } else { 0.36 };
    let bay = (z - a) / js::ceil((z - a) / 7.3);
    let light = half * span;
    let cover = |from: f64, to: f64, u: f64, v: f64, n: f64| {
        b.sweep(Mat::BASE, from, to, &line(u, v, n, 0.), 0x9fa9ae, 2., 3.2);
        b.sweep_with(ROOF_DECK, from, to, &line(v, u, n, 0.07), soffit, 0.8, 3.2, Sweep { lum: Some(&|_, _, _| 1.5), ..Sweep::default() });
    };
    cover(start, end, mid - half, mid - light, 5.);
    cover(start, end, mid + light, mid + half, 5.);
    if depot {
        cover(start, end, mid - light, mid + light, 4.);
    } else {
        // The solid strips over the arches part the rooflights bay by bay.
        let mut from = start;
        for d in js::upto(a + bay / 2., z + bay, bay) {
            let last = d > z;
            cover(from, if last { end } else { d + 0.46 }, mid - light, mid + light, 4.);
            if last {
                break;
            }
            let until = js::min(d + bay - 0.46, z - 0.5);
            if until > d + 0.5 {
                b.sweep(DANGSAN_SKYLIGHT, d + 0.46, until, &line(mid - light, mid + light, 4., 0.), 0x5cb4dc, 1., 3.2);
            }
            from = until;
        }
        for t in [-1., -0.5, 0., 0.5, 1.] {
            let x = mid + t * light;
            let y = top(x) - 0.05;
            b.sweep(
                Mat::PAINT,
                start,
                end,
                &[P(x - 0.03, y), P(x - 0.03, y - 0.09), P(x + 0.03, y - 0.09), P(x + 0.03, y)],
                0xa9bac3,
                1.,
                3.2,
            );
        }
        for d in js::upto(a + bay / 2. + 0.46 + 1.5, z - 1., 1.5) {
            if js::abs((d - a - bay / 2.) / bay - js::round((d - a - bay / 2.) / bay)) * bay < 0.6 {
                continue;
            }
            let p = line(mid - light, mid + light, 2., 0.09);
            for i in js::range(1., p.len() as f64) {
                b.rod(
                    Mat::PAINT,
                    b.coord(d, p[(i - 1.) as usize][0], p[(i - 1.) as usize][1]),
                    b.coord(d, p[i as usize][0], p[i as usize][1]),
                    0.04,
                    0xa9bac3,
                    0.045,
                );
            }
        }
    }
    // Purlins below the metal deck.
    for s in [-1., 1.] {
        for t in [0.56, 0.78] {
            let x = mid + s * t * half;
            let y = top(x) - 0.07;
            b.sweep(Mat::PAINT, a, z, &[P(x - 0.05, y), P(x - 0.05, y - 0.13), P(x + 0.05, y - 0.13), P(x + 0.05, y)], beam, 1., 3.2);
        }
    }
    for d in js::upto(a + bay / 2., z, bay) {
        let p = line(lo + 0.3, hi - 0.3, 10., 0.24);
        for i in js::range(1., p.len() as f64) {
            b.rod(
                Mat::PAINT,
                b.coord(d, p[(i - 1.) as usize][0], p[(i - 1.) as usize][1]),
                b.coord(d, p[i as usize][0], p[i as usize][1]),
                0.17,
                beam,
                0.2,
            );
        }
        for s in [-1., 1.] {
            for q in [1.15, 2.75] {
                let x = (if s < 0. { -edge } else { mid * 2. + edge }) + s * q;
                let y = top(x) - 1.16;
                b.box_(Mat::STEEL, d + bay / 2. - (if d + bay > z { bay } else { 0. }), x, y + 0.55, 0.02, 1.02, 0.02, 0x5d6468);
                b.pole(Mat::BASE, d + bay / 2. - (if d + bay > z { bay } else { 0. }), x, y, 0.1, 0.24, 0xdfe3e3);
                b.pole(Mat::LAMP, d + bay / 2. - (if d + bay > z { bay } else { 0. }), x, y - 0.13, 0.085, 0.03, 0xfff2da);
            }
        }
    }
    if depot {
        for x in [lo + 0.09, hi - 0.09] {
            for d in js::upto(a + bay / 2., z, bay) {
                b.box_(Mat::PAINT, d, x, 1.75, 0.18, 6.3, 0.3, beam);
            }
        }
    }
    for s in [-1., 1.] {
        let x = mid + s * half;
        let y = top(x);
        b.sweep(
            Mat::PAINT,
            start,
            end,
            &if s < 0. {
                [P(x, y - 0.34), P(x, y + 0.1), P(x + 0.12, y + 0.1)]
            } else {
                [P(x - 0.12, y + 0.1), P(x, y + 0.1), P(x, y - 0.34)]
            },
            trim,
            1.,
            3.2,
        );
        b.sweep(
            Mat::PAINT,
            start,
            end,
            &if s < 0. { [P(x + 0.7, y - 0.12), P(x, y - 0.34)] } else { [P(x, y - 0.34), P(x - 0.7, y - 0.12)] },
            trim,
            1.,
            3.2,
        );
    }
    // End walls close the platforms and leave the tracks open between two fins.
    let post = edge + 1.12;
    for [d, s] in [[a - 0.32, -1.], [z + 0.32, 1.]] {
        let face = |p: &[ProfilePoint], color: u32, off: f64| {
            let q = p.iter().map(|&[x, y, _]| b.coord(d + s * off, x, y)).collect::<Vec<_>>();
            b.quad(Mat::PAINT, q[0], q[1], q[2], q[3], color, 1.);
            b.quad(Mat::PAINT, q[3], q[2], q[1], q[0], color, 1.);
        };
        let arc = line(mid - half, mid + half, 12., 0.);
        for i in js::range(1., arc.len() as f64) {
            let [u, v] = [arc[(i - 1.) as usize], arc[i as usize]];
            face(&[P(u[0], u[1] - 0.62), P(v[0], v[1] - 0.62), P(v[0], v[1] + 0.14), P(u[0], u[1] + 0.14)], trim, 0.09);
        }
        for k in [-1., 1.] {
            let inner = if k < 0. { -post } else { mid * 2. + post };
            let outer = if k < 0. { lo } else { hi };
            if depot {
                continue;
            }
            let [u, v] = if k < 0. { [outer, inner] } else { [inner, outer] };
            face(&[P(u, -1.3), P(v, -1.3), P(v, top(v) - 0.5), P(u, top(u) - 0.5)], 0xd0d6dc, 0.);
            for y in [0.1, 1.5, 2.9, 4.3] {
                b.box_(Mat::PAINT, d + s * 0.012, (u + v) / 2., y, v - u, 0.022, 0.02, 0x858d96);
            }
            b.box_(Mat::PAINT, d, inner, (top(inner) - 1.2) / 2., 0.42, top(inner) + 1.2, 0.62, trim);
        }
    }
    if depot {
        return;
    }
    // Upper edge of the concourse storey: the ochre band under the windows.
    for s in [-1., 1.] {
        let x = if s < 0. { lo } else { hi };
        let q = x + s * 0.13;
        let strip =
            |p: &[ProfilePoint], color: u32| b.sweep(Mat::BASE, a, z, &if s < 0. { p.to_vec() } else { reversed(p) }, color, 1., 3.2);
        strip(&[P(x, -1.62), P(q, -1.62), P(q, -1.24), P(x, -1.24)], 0xe0a02d);
        strip(&[P(x, -2.86), P(x, -1.62)], 0xd9dee1);
    }
    b.sweep(Mat::CEMENT, a, z, &[P(lo, -2.86), P(hi, -2.86)], 0x9b9d9c, 2.2, 3.2);
}
/// A profile seen from its other side.
pub fn reversed(p: &[ProfilePoint]) -> Vec<ProfilePoint> {
    p.iter().rev().copied().collect()
}
/// Tactile pads and dark stones behind the warning strip at each door.
pub fn u_line_marks(b: &Batch, doors: &[f64], edge: f64, s: f64, f: f64) {
    let h = f + 0.018;
    let near = edge + s * 0.95;
    let far = edge + s * 1.25;
    let strip = edge + s * 0.79;
    if doors.is_empty() {
        return;
    }
    // A steel drain cover runs along the granite, crossed by narrow red-brown
    // courses between the grey slabs. The course spacing is estimated.
    let from = js::min_of(doors.iter().copied()) - 2.;
    let to = js::max_of(doors.iter().copied()) + 2.;
    let drain = edge + s * 1.5;
    b.sweep(Mat::STEEL, from, to, &[P(drain - 0.05, f + 0.013), P(drain + 0.05, f + 0.013)], 0x8d9194, 1., 6.4);
    for i in js::range(1., doors.len() as f64) {
        for k in [0.35, 0.65] {
            let d = doors[(i - 1.) as usize] + (doors[i as usize] - doors[(i - 1.) as usize]) * k;
            if doors[i as usize] - doors[(i - 1.) as usize] < 2. {
                continue;
            }
            b.quad(
                Mat::BASE,
                b.coord(d - 0.06, edge + s * 1.57, f + 0.012),
                b.coord(d - 0.06, edge + s * 2.6, f + 0.012),
                b.coord(d + 0.06, edge + s * 2.6, f + 0.012),
                b.coord(d + 0.06, edge + s * 1.57, f + 0.012),
                0x7d6659,
                1.,
            );
        }
    }
    for &d in doors {
        b.sweep(Mat::BUMPS, d - 0.75, d + 0.75, &[P(near, h), P(far, h)], 0xffffff, 0.3, 2.);
        for o in [-1., 1.] {
            let p = |u: f64, x: f64| b.coord(d + o * u, x, h);
            b.quad(Mat::BASE, p(0.44, near), p(0.59, strip), p(0.6, strip), p(0.75, near), 0x2c2d2f, 1.);
            b.quad(
                Mat::BASE,
                p(0.75, edge + s * 2.4),
                p(0.75, edge + s * 2.52),
                p(0.87, edge + s * 2.52),
                p(0.87, edge + s * 2.4),
                0x35363a,
                1.,
            );
        }
    }
}

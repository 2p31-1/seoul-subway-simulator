//! src/scene/stations/uline.ts
use crate::scene::open_concrete;
use super::canopies::lift;
use super::house_doors_metro::built;
use super::house_doors_rest::beside;
use super::uline_street::u_line_street;
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::course::Platform;
use crate::js;
use crate::scene::props::Lod;
use crate::scene::props::priority_models_kr::platform_a::suspended_strip_light;
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::concourse::station_hall;
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use super::uline_ways::{way_out, way_to_stairs};
use crate::scene::verge::verge_land;
use std::sync::Arc;

const ROOF_DECK: Mat = mat("roof-deck");
const DANGSAN_SKYLIGHT: Mat = mat("dangsan-skylight");

/// Three plywood shells on a beam with two white feet, photographs 35472 and
/// 34633. The low backs stand on the `s` side.
pub fn u_line_seats(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    for i in [-1., 0., 1.] {
        let at = d + i * 0.6;
        b.box_r(Mat::PAINT, at, x - s * 0.02, f + 0.43, 0.42, 0.03, 0.54, 0xd9a94c, 0., 0., s * 0.05);
        b.box_r(Mat::PAINT, at, x + s * 0.21, f + 0.56, 0.03, 0.25, 0.54, 0xd9a94c, 0., 0., -s * 0.25);
    }
    for o in [-0.3, 0.3] {
        b.box_(Mat::STEEL, d + o, x, f + 0.5, 0.3, 0.05, 0.05, 0xe3e5e4);
    }
    b.box_(Mat::STEEL, d, x, f + 0.37, 0.07, 0.06, 1.8, 0xe3e5e4);
    for o in [-0.72, 0.72] {
        b.box_(Mat::STEEL, d + o, x, f + 0.2, 0.08, 0.36, 0.08, 0xe3e5e4);
        b.box_(Mat::STEEL, d + o, x, f + 0.025, 0.42, 0.05, 0.08, 0xe3e5e4);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.2, 2.8, 0., WHITE, -HALF);
}

/// Every U Line station is the same elevated hall: one arched roof across both
/// tracks, blue rooflights over them, and the concourse on the floor below.
/// https://commons.wikimedia.org/wiki/File:U_Line_Dongo_Station.JPG
/// All dimensions are photo estimates in metres above the running surface.
pub fn u_line_hall(route: &str, id: &str) -> bool {
    route.starts_with("Kj")
        && (DEPOT == id
            || id
                .strip_prefix("U1")
                .is_some_and(|n| n.parse::<u8>().is_ok_and(|n| (10..=25).contains(&n))))
}
/// The platform inside the depot has no number.
const DEPOT: &str = "임시";
/// The cladding of Hoeryong.
const AMBER: u32 = 0xd9992b;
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
    // The walls of Hoeryong run straight up to a flat line, without eaves (41808, 41813).
    let hoeryong = !WEB_LOOK && st.stop.code == "U111";
    let half = (hi - lo) / 2. + if hoeryong { 0.12 } else { OVERHANG };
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
    let trim = match &*st.stop.code {
        DEPOT => 0x8f979b,
        // Amber up to the roof (41808, 41813).
        "U111" if !WEB_LOOK => AMBER,
        _ => 0x74c3d2,
    };
    let start = a - 0.5;
    let end = z + 0.5;
    // City Hall and the provincial office have narrower rooflights.
    let span = if matches!(&*st.stop.code, "U114" | "U120") { 0.21 } else { 0.36 };
    let bay = (z - a) / js::ceil((z - a) / 7.3);
    let light = half * span;
    let cover = |from: f64, to: f64, u: f64, v: f64, n: f64| {
        b.sweep(open_concrete::roof(b), from, to, &line(u, v, n, 0.), 0x9fa9ae, 2., 3.2);
        b.sweep_with(
            ROOF_DECK,
            from,
            to,
            &line(v, u, n, 0.07),
            soffit,
            0.8,
            3.2,
            Sweep {
                lum: Some(&|_, _, _| 1.5),
                ..Sweep::default()
            },
        );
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
                b.sweep(
                    DANGSAN_SKYLIGHT,
                    d + 0.46,
                    until,
                    &line(mid - light, mid + light, 4., 0.),
                    0x5cb4dc,
                    1.,
                    3.2,
                );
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
    if hoeryong {
        // A row of long lamps hangs along the screen doors of either track (29369).
        for s in [-1., 1.] {
            let x = (if s < 0. { -edge } else { mid * 2. + edge }) + s * 0.6;
            for d in js::upto(a + 2., z - 1.4, 2.75) {
                suspended_strip_light(b, b.coord(d, x, top(x) - 0.12), b.frame(d).yaw, Lod::Mid);
            }
        }
    }
    // Purlins below the metal deck.
    for s in [-1., 1.] {
        for t in [0.56, 0.78] {
            let x = mid + s * t * half;
            let y = top(x) - 0.07;
            b.sweep(
                Mat::PAINT,
                a,
                z,
                &[P(x - 0.05, y), P(x - 0.05, y - 0.13), P(x + 0.05, y - 0.13), P(x + 0.05, y)],
                beam,
                1.,
                3.2,
            );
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
                b.box_(
                    Mat::STEEL,
                    d + bay / 2. - (if d + bay > z { bay } else { 0. }),
                    x,
                    y + 0.55,
                    0.02,
                    1.02,
                    0.02,
                    0x5d6468,
                );
                b.pole(Mat::BASE, d + bay / 2. - (if d + bay > z { bay } else { 0. }), x, y, 0.1, 0.24, 0xdfe3e3);
                b.pole(
                    Mat::LAMP,
                    d + bay / 2. - (if d + bay > z { bay } else { 0. }),
                    x,
                    y - 0.13,
                    0.085,
                    0.03,
                    0xfff2da,
                );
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
    // Hoeryong has no eaves: its walls go up to a level top (41813, 41808).
    for s in [-1., 1.].into_iter().filter(|_| !hoeryong) {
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
            &if s < 0. {
                [P(x + 0.7, y - 0.12), P(x, y - 0.34)]
            } else {
                [P(x, y - 0.34), P(x - 0.7, y - 0.12)]
            },
            trim,
            1.,
            3.2,
        );
    }
    if hoeryong {
        for s in [-1., 1.] {
            let x = mid + s * half;
            for x in [x, x - s * 0.12] {
                b.sweep(Mat::BASE, start, end, &[P(x, SPRING - 0.4), P(x, SPRING + 0.7)], trim, 2., 6.);
                b.sweep(Mat::BASE, start, end, &[P(x, SPRING + 0.7), P(x, SPRING - 0.4)], trim, 2., 6.);
            }
            b.sweep(Mat::BASE, start, end, &[P(mid + half * s - 0.12, SPRING + 0.7), P(mid + half * s + 0.12, SPRING + 0.7)], trim, 2., 6.);
        }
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
            face(
                &[P(u[0], u[1] - 0.62), P(v[0], v[1] - 0.62), P(v[0], v[1] + 0.14), P(u[0], u[1] + 0.14)],
                trim,
                0.09,
            );
        }
        for k in [-1., 1.] {
            let inner = if k < 0. { -post } else { mid * 2. + post };
            let outer = if k < 0. { lo } else { hi };
            if depot {
                continue;
            }
            let [u, v] = if k < 0. { [outer, inner] } else { [inner, outer] };
            // The end by the V is of glass above a sill (46009, 26457), the one by the lift of
            // panels (44754, 25064, 25062, 44725). It is the other way at the Northern Office
            // (24780). That the stations without such a photograph are alike is an estimate.
            // Hoeryong has the glass towards Tapseok (28715, 41804), its other end is not seen.
            let open = !WEB_LOOK && if hoeryong { s == b.course.dir } else { (s != way_out(&b.course, st)) != (st.stop.code == "U120") };
            let head = |x: f64| if open { 1.75 } else { top(x) - 0.5 };
            face(&[P(u, -1.3), P(v, -1.3), P(v, head(v)), P(u, head(u))], if trim == AMBER { AMBER } else { 0xd0d6dc }, 0.);
            if open {
                // The glass ends level, with panels up to the roof (26457, 24780, 28715). The
                // height is an estimate.
                const HIGH: f64 = 4.2;
                face(&[P(u, HIGH), P(v, HIGH), P(v, top(v) - 0.5), P(u, top(u) - 0.5)], if trim == AMBER { AMBER } else { 0xd0d6dc }, 0.);
                let q = [P(u, 1.75), P(v, 1.75), P(v, HIGH), P(u, HIGH)].map(|[x, y, _]| b.coord(d, x, y));
                b.quad(Mat::GLASS, q[0], q[1], q[2], q[3], 0xb8d0dc, 1.);
                b.quad(Mat::GLASS, q[3], q[2], q[1], q[0], 0xb8d0dc, 1.);
                for i in js::range_to(0., 3.) {
                    let x = u + (v - u) * i / 3.;
                    b.box_(Mat::STEEL, d, x, (1.75 + HIGH) / 2., 0.07, HIGH - 1.75, 0.06, 0xdfe4e6);
                }
                for y in [1.75, 2.9, HIGH] {
                    b.box_(Mat::STEEL, d, (u + v) / 2., y, v - u, 0.07, 0.06, 0xdfe4e6);
                }
            }
            for y in [0.1, 1.5, 2.9, 4.3].into_iter().filter(|y| !open || *y < 1.7) {
                b.box_(Mat::PAINT, d + s * 0.012, (u + v) / 2., y, v - u, 0.022, 0.02, 0x858d96);
            }
            b.box_(Mat::PAINT, d, inner, (top(inner) - 1.2) / 2., 0.42, top(inner) + 1.2, 0.62, trim);
        }
    }
    if depot {
        return;
    }
    storey(b, st, lo, hi, a, z);
}

// The concourse fills the floor below the platforms: pale panels, a window in
// an ochre frame, and one teal V from the eaves to the frame (photographs
// 25065, 44740 and 25063). Lengths are read against the 29 m of glazing above.
fn storey(b: &Batch, st: &Platform, lo: f64, hi: f64, a: f64, z: f64) {
    const TEAL: u32 = 0x4fb2c6;
    const OCHRE: u32 = 0xe0a02d;
    // Hoeryong is clad in amber all round (photographs 41808 and 41813).
    let cladding = if st.stop.code == "U111" { 0xd9992b } else { 0xd3d7db };
    let c = &b.course;
    let land = verge_land(c);
    let ground = land.as_ref().and_then(|l| l.ground.as_ref());
    let mid = (lo + hi) / 2.;
    let below = [a, st.d, z].map(|d| {
        let p = c.frame(d);
        let q = mid * c.layout_sign(d);
        ground.map_or(p.y - 11., |g| g(p.x - p.dz * q, p.z + p.dx * q)) - p.y
    });
    // Leave the height of a lorry over the street.
    let base = js::max(-6.5, js::min(-3.4, js::max_of(below) + 4.6));
    // The ticket hall lies within this storey, also where the street is high.
    let base = station_hall(c, st).map_or(base, |hall| js::min(base, hall.y - 0.1));
    let full = base < -5.6;
    // The windows are by the way out and the V at the other end, on both sides: Saemal
    // from the two sides (25065, 44740), Tapseok (43852), Eoryong (25066), the Northern
    // Office (24780) and City Hall (25063).
    let onward = |s: f64| if WEB_LOOK { c.dir * s > 0. } else { way_out(c, st) > 0. };
    for s in [-1., 1.] {
        let x = if s < 0. { lo } else { hi };
        let q = x + s * 0.13;
        let wall = |p: &[ProfilePoint], color: u32| b.sweep(Mat::BASE, a, z, &if s < 0. { p.to_vec() } else { reversed(p) }, color, 2., 6.);
        wall(&[P(q, base), P(q, -1.24), P(x, -1.24)], cladding);
        for y in [-1.9, -6.] {
            if y > base {
                b.sweep(Mat::PAINT, a, z, &[P(q + s * 0.008, y), P(q + s * 0.008, y + 0.03)], 0xa4abb1, 1., 6.);
            }
        }
        if !full {
            wall(&[P(q + s * 0.02, -1.62), P(q + s * 0.02, -1.24)], OCHRE);
            continue;
        }
        if !WEB_LOOK && st.stop.code == "U111" {
            // No frame and no V: two bands of windows in the amber, the upper one shorter, and
            // the name beside it at the end towards Tapseok (41813). That is the side of the stream.
            // On the street a brown louvre comes first, then the name (41808), and what follows is
            // not seen, so that no upper windows are drawn there.
            let far = -c.dir;
            let stream = s * c.layout_sign(st.d) * c.dir > 0.;
            let place = if stream { 4. } else { 8. };
            let name = if far > 0. { a + place } else { z - place };
            let upper = if far > 0. { [a + 9., z - 1.2] } else { [a + 1.2, z - 9.] };
            // The wall of the platforms stands back from that of the storey below.
            let above = x + s * 0.05;
            if !stream {
                let at = if far > 0. { a + 3.4 } else { z - 3.4 };
                b.box_(Mat::PAINT, at, above + s * 0.01, 1.9, 0.03, 3.2, 3.4, 0x6b4a22);
                for i in js::range(0., 20.) {
                    b.box_(Mat::PAINT, at, above + s * 0.03, 0.38 + i * 0.16, 0.04, 0.06, 3.3, 0x9a6a2c);
                }
                for (e, w) in [(-1.7, 0.1), (0., 0.1), (1.7, 0.1)] {
                    b.box_(Mat::PAINT, at + e, above + s * 0.04, 1.9, 0.06, 3.2, w, AMBER);
                }
                for y in [0.3, 1.37, 2.43, 3.5] {
                    b.box_(Mat::PAINT, at, above + s * 0.04, y, 0.06, 0.1, 3.5, AMBER);
                }
            }
            // Plain panels below the louvres as far as the corner (41808).
            let lower = if stream {
                [a + 1.2, z - 1.2]
            } else if far > 0. {
                [a + 6., z - 1.2]
            } else {
                [a + 1.2, z - 6.]
            };
            let bands = [(lower, -4.1, 1.15, q), (upper, 1.9, 1.25, above)];
            for ([from, to], y, h, q) in bands.into_iter().take(if stream { 2 } else { 1 }) {
                b.box_(Mat::PAINT, (from + to) / 2., q + s * 0.01, y, 0.03, h, to - from, 0x3d5a68);
                let n = js::ceil((to - from) / 1.6);
                for i in js::range_to(0., n) {
                    b.box_(Mat::STEEL, from + (to - from) * i / n, q + s * 0.02, y, 0.05, h, 0.06, 0xb9bfc2);
                }
                for e in [-1., 1.] {
                    b.box_(Mat::STEEL, (from + to) / 2., q + s * 0.02, y + e * h / 2., 0.05, 0.06, to - from, 0xb9bfc2);
                }
            }
            b.face(nameplate(b, st), name, above + s * 0.02, 2.2, 4., 1., s * HALF, WHITE, 0.);
            continue;
        }
        let (top, foot, from, to, rim, out) = (-2.05, -5.55, a + 3.2, z - 3.2, 0.34, q + s * 0.17);
        let panel =
            |u: f64, v: f64, y: f64, h: f64, depth: f64| b.box_(Mat::PAINT, (u + v) / 2., q + s * depth / 2., y + h / 2., depth, h, v - u, OCHRE);
        // City Hall and the Northern Office fill the frame with ochre panels
        // (25063, 24780) and have the name on them, below the V.
        let solid = st.stop.code == "U114" || !WEB_LOOK && st.stop.code == "U120";
        let inset = solid && !WEB_LOOK;
        if solid {
            panel(from, to, foot, top - foot, 0.12);
        }
        panel(from, to, top - rim, rim, 0.34);
        panel(from, to, foot, rim, 0.34);
        panel(from, from + rim, foot, top - foot, 0.34);
        panel(to - rim, to, foot, top - foot, 0.34);
        let sill = foot + 1.;
        let head = top - rim - 0.45;
        let w0 = if onward(s) { to - 15.5 } else { from + 1.4 };
        let w1 = w0 + 14.;
        b.box_(
            Mat::GLASS,
            (w0 + w1) / 2.,
            q + s * 0.14,
            (sill + head) / 2.,
            0.04,
            head - sill,
            w1 - w0,
            0x3a86a8,
        );
        for i in js::range_to(0., 9.) {
            b.box_(
                Mat::STEEL,
                w0 + (w1 - w0) * i / 9.,
                q + s * 0.17,
                (sill + head) / 2.,
                0.05,
                head - sill,
                0.07,
                0xdfe4e6,
            );
        }
        for y in [sill, (sill + head) / 2., head] {
            b.box_(Mat::STEEL, (w0 + w1) / 2., q + s * 0.17, y, 0.05, 0.07, w1 - w0, 0xdfe4e6);
        }
        let v = if onward(s) { from + 4. } else { to - 4. };
        for k in [-1., 1.] {
            b.rod(
                Mat::PAINT,
                b.coord(v, out + s * 0.1, top - 0.1),
                b.coord(v + k * if WEB_LOOK { 2.6 } else if inset { 3.4 } else { 3.7 }, x + s * 0.55, 4.5),
                0.16,
                TEAL,
                0.,
            );
        }
        b.face(
            nameplate(b, st),
            if inset { v } else if onward(s) { from + 9.5 } else { to - 9.5 },
            q + s * if inset { 0.13 } else { 0.02 },
            if inset { -3.5 } else { -1.64 },
            2.9,
            0.72,
            s * HALF,
            WHITE,
            0.,
        );
    }
    let ends = if !WEB_LOOK && st.stop.code == "U111" { cladding } else { 0xc6cbd0 };
    for [d, s] in [[a - 0.32, -1.], [z + 0.32, 1.]] {
        let [e, f, g, h] = [[lo, base], [hi, base], [hi, -1.3], [lo, -1.3]].map(|[x, y]| b.coord(d, x, y));
        if s > 0. {
            b.quad(Mat::PAINT, e, f, g, h, ends, 1.);
        } else {
            b.quad(Mat::PAINT, h, g, f, e, ends, 1.);
        }
        // Windows across the end at Hoeryong towards Tapseok (41807, 41808).
        if !WEB_LOOK && st.stop.code == "U111" && s == c.dir {
            let wide = hi - lo - 0.6;
            b.box_(Mat::PAINT, d + s * 0.02, (lo + hi) / 2., -4.1, wide, 1.15, 0.03, 0x3d5a68);
            let n = js::ceil(wide / 1.6);
            for i in js::range_to(0., n) {
                b.box_(Mat::STEEL, d + s * 0.03, lo + 0.3 + wide * i / n, -4.1, 0.06, 1.15, 0.05, 0xb9bfc2);
            }
        }
    }
    b.sweep(
        Mat::CEMENT,
        a - 0.32,
        z + 0.32,
        &[P(lo - 0.13, base), P(hi + 0.13, base)],
        0x9b9d9c,
        2.2,
        3.2,
    );
    // No canopy stands at a listed station, so its stairs do not hang on the height of the street.
    if (full || built(&c.line.code, &st.stop.name, "")) && !beside(&st.stop.name) {
        u_line_street(b, st, lo, hi, a, z, base + 0.1);
    }
}

fn nameplate(b: &Batch, st: &Platform) -> Mat {
    let name_of_key = format!("uline name {}", st.stop.code);
    let key = mat(&name_of_key);
    if !b.kit.has(key) {
        let map = canvas_map(464., 116., |g, w, h| {
            let ochre = !WEB_LOOK && matches!(&*st.stop.code, "U114" | "U120");
            let amber = !WEB_LOOK && st.stop.code == "U111";
            g.set_fill_style(css(if amber { "#d9992b" } else if ochre { "#e0a02d" } else { "#d3d7db" }));
            g.fill_rect(0., 0., w, h);
            g.set_fill_style(css("#3a4046"));
            g.set_text_align(Align::Center);
            g.set_text_baseline(Baseline::Middle);
            let name = st.stop.name.replacen("경전철", "", 1).replacen("의정부시청", "시청", 1);
            let letters: Vec<String> = name.chars().map(String::from).collect();
            g.set_font(Font::new(station_font(false, &name), 800, 72.));
            g.fill_text(&letters.join(if letters.len() < 4 { "  " } else { "" }), w / 2., 42., Some(w - 20.));
            g.set_font(Font::new(station_font(false, &st.stop.en), 600, 24.));
            g.fill_text(&st.stop.en, w / 2., 98., Some(w - 20.));
        });
        b.kit.sign(&name_of_key, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    key
}
/// A profile seen from its other side.
pub fn reversed(p: &[ProfilePoint]) -> Vec<ProfilePoint> {
    p.iter().rev().copied().collect()
}
/// Speckled granite, hardly redder than the grey slabs beside it (36423, 29347, 29351).
const COURSE: u32 = if WEB_LOOK { 0x86695a } else { 0x7a6f67 };
/// Tactile pads and dark stones behind the warning strip at each door. `width`
/// is the depth of the platform and `well` the middle of its stairs, which go
/// down the way `foot`.
#[allow(clippy::too_many_arguments)]
pub fn u_line_marks(b: &Batch, doors: &[f64], edge: f64, s: f64, f: f64, width: f64, well: Option<f64>, foot: f64) {
    let h = f + 0.012;
    let near = edge + s * 0.95;
    let far = edge + s * 1.25;
    let tip = edge + s * 0.79;
    if doors.is_empty() {
        return;
    }
    // A steel drain cover runs along the granite, crossed by narrow red-brown
    // courses between the grey slabs. Their spacing is read off the door pads.
    let from = js::min_of(doors.iter().copied()) - 2.;
    let to = js::max_of(doors.iter().copied()) + 2.;
    let drain = edge + s * 1.5;
    b.sweep(
        Mat::STEEL,
        from,
        to,
        &[P(drain - 0.05, f + 0.009), P(drain + 0.05, f + 0.009)],
        0x8d9194,
        1.,
        6.4,
    );
    // The courses cross the whole platform and turn black near the outer wall
    // (photographs 34633, 36518, 36423 and 29351).
    let strip = |d: f64, u: f64, v: f64, color: u32| {
        let (u, v) = if s > 0. { (u, v) } else { (v, u) };
        let at = |d: f64, w: f64| b.coord(d, edge + s * w, f + 0.0075);
        b.quad(
            Mat::BASE,
            at(d - 0.075, u),
            at(d - 0.075, v),
            at(d + 0.075, v),
            at(d + 0.075, u),
            color,
            1.,
        );
    };
    let count = js::round((to - from) / 0.92);
    let step = (to - from) / count;
    for i in js::range(0., count) {
        let d = from + (i + 0.5) * step;
        let beside = well.is_some_and(|well| js::abs(d - well) < 7.35);
        let end = width - if beside { 2.9 } else { 0.3 };
        if !beside {
            strip(d, width - 2.2, end, 0x26282b);
        }
        strip(d, 1.57, js::min(end, width - 2.2), COURSE);
        strip(d, 0.3, 0.62, COURSE);
    }
    // The second row of studs lies at one door only, where the ribbed slabs to
    // the stairs begin (36423, 36441). The other doors have the stones alone
    // (29351, 29339).
    if let Some(door) = well.and_then(|well| way_to_stairs(b, doors, [far, edge + s * (width - 1.62)], well, foot, f)) {
        b.sweep(Mat::BUMPS, door - 0.75, door + 0.75, &[P(near, h), P(far, h)], 0xffffff, 0.3, 2.);
    }
    for &d in doors {
        for o in [-1., 1.] {
            let p = |u: f64, x: f64| b.coord(d + o * u, x, h);
            b.quad(Mat::BASE, p(0.44, near), p(0.59, tip), p(0.6, tip), p(0.75, near), 0x2c2d2f, 1.);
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

/// Panelled lift shaft past the head of the stairs, with its glass door on the
/// stair side (photographs 29353, 44713 and 6774). Its depth is an estimate.
pub fn u_line_lift(b: &Batch, d: f64, x: f64, out: f64, f: f64, way: f64) {
    let (wide, deep, top) = (2.2, 2.4, 5.2);
    let q = x - out;
    // The doors look at the foot of the stairs.
    let near = d - way * deep / 2.;
    b.box_(Mat::BASE, d, q, (f + top) / 2., wide, top - f, deep, 0xcfd5db);
    b.box_(Mat::STEEL, d, q, f + 0.07, wide + 0.03, 0.14, deep + 0.03, 0x868b91);
    // Panel joints on the three faces seen from the platform.
    for y in js::upto(f + 0.9, top - 0.2, 0.86) {
        b.box_(Mat::PAINT, near - way * 0.004, q, y, wide, 0.016, 0.012, 0x8a939b);
        b.box_(Mat::PAINT, d, q - out * (wide / 2. + 0.004), y, 0.012, 0.016, deep, 0x8a939b);
    }
    b.box_(
        Mat::PAINT,
        d,
        q - out * (wide / 2. + 0.004),
        (f + top) / 2.,
        0.012,
        top - f,
        0.016,
        0x8a939b,
    );
    let door = q + out * 0.4;
    b.box_(Mat::STEEL, near - way * 0.03, door, f + 1.1, 1.24, 2.2, 0.08, 0xc4c9cc);
    b.box_(Mat::GLASS, near - way * 0.075, door, f + 1.05, 0.98, 2.02, 0.02, 0x39454c);
    b.box_(Mat::STEEL, near - way * 0.09, door, f + 1.05, 0.03, 2.02, 0.02, 0xb5bbbe);
    b.box_(Mat::STEEL, near - way * 0.02, door - out * 0.86, f + 1.08, 0.15, 0.34, 0.04, 0xb5bbbe);
}

/// Train display on two black rods over the passage by the doors.
pub fn u_line_board(b: &Batch, d: f64, x: f64, f: f64) {
    const DISPLAY: Mat = mat("uline display");
    let y = f + 2.72;
    b.box_(Mat::RUBBER, d, x, y, 1.62, 0.46, 0.16, 0x17191b);
    for o in [-0.38, 0.38] {
        b.box_(Mat::STEEL, d, x + o, (y + 6.) / 2. + 0.1, 0.05, 6. - y, 0.05, 0x202325);
    }
    if !b.kit.has(DISPLAY) {
        let map = canvas_map(384., 100., |g, w, h| {
            const ARRIVALS: &str = "열차 도착 안내";
            g.set_fill_style(css("#0c0d0e"));
            g.fill_rect(0., 0., w, h);
            g.set_text_align(Align::Center);
            g.set_text_baseline(Baseline::Middle);
            g.set_font(Font::new(station_font(false, ARRIVALS), 700, 40.));
            g.set_fill_style(css("#ff7a3c"));
            g.fill_text(ARRIVALS, w / 2., h / 2., Some(w - 30.));
        });
        b.kit.sign("uline display", &Arc::new(map), 0.92);
    }
    b.own_sign(DISPLAY);
    b.face(DISPLAY, d - (0.085 + b.print_gap(d)), x, y, 1.5, 0.39, 0., WHITE, 0.);
    b.face(DISPLAY, d + (0.085 + b.print_gap(d)), x, y, 1.5, 0.39, js::PI, WHITE, 0.);
}

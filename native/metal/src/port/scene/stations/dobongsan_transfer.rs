//! src/scene/stations/dobongsan-transfer.ts
use crate::geom::*;
use crate::js;
use super::street_face::cut_letters;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, HALF, UNITS, WHITE};

// Line 1 side of Dobongsan. The two islands sit between the four mapped
// tracks and run dead straight, so this uses world axes like the workshops in
// dobong.rs. Layout from two aerial views of 2019–20 (data.si.re.kr
// 06J03513Ac32000 and 06J01004Dc82000), the plan size from OSM. Heights and
// the inner divisions are estimated. s runs south along Line 1, u to the east.
const YAW: f64 = 0.0653;
const ORIGIN: (f64, f64) = (6025., -13634.);
const WALL: u32 = 0xc8cac9;
const TRIM: u32 = 0xd5c4a9;
const ROOF: u32 = 0xcbc9c3;
const DECK: u32 = 0x9da09f;
const BLUE: u32 = 0x33689f;
const PALE: u32 = 0xd9dddc;
const POST: u32 = 0xaeb2b1;
const SHEET: u32 = 0xc3cfd6;
const ISLANDS: [f64; 2] = [-7.6, 7.6];
type Span = [f64; 2];

/// Returns the end of the passage from the Line 7 door.
pub fn dobongsan_transfer(b: &Batch, ground: f64, door: Vector3, floor: f64) -> Vector3 {
    station_over(b, ground + 0.62, Some((door, floor)))
}
/// The building over the tracks, with `rail` the level of Line 1. From Line 1
/// itself (`seven` is empty) the islands and the way from Line 7 are left out:
/// the course draws its own platforms.
pub fn station_over(b: &Batch, rail: f64, seven: Option<(Vector3, f64)>) -> Vector3 {
    let (sin, cos) = (js::sin(YAW), js::cos(YAW));
    let at = |s: f64, u: f64, y: f64| v3(ORIGIN.0 + s * sin + u * cos, rail + y, ORIGIN.1 + s * cos - u * sin);
    // Limits are south, east and height; the box is centred between them.
    let part = |key: Mat, [s0, s1]: Span, [u0, u1]: Span, [y0, y1]: Span, color: u32| {
        let p = at((s0 + s1) / 2., (u0 + u1) / 2., (y0 + y1) / 2.);
        b.block(key, p.x, p.y, p.z, u1 - u0, y1 - y0, s1 - s0, color, YAW);
    };
    // Sheet or wall between two stations at different heights.
    let slope = |key: Mat, [s0, s1]: Span, [u0, u1]: Span, [low, high]: Span, rise: f64, color: u32| {
        let p = |s: f64, u: f64, y: f64| at(s, u, y + if s == s1 { rise } else { 0. });
        if high > low {
            for u in [u0, u1] {
                b.quad(key, p(s0, u, low), p(s1, u, low), p(s1, u, high), p(s0, u, high), color, 1.);
            }
        }
        if u1 > u0 {
            for y in [low, high].into_iter().take(if high > low { 2 } else { 1 }) {
                b.quad(key, p(s0, u0, y), p(s1, u0, y), p(s1, u1, y), p(s0, u1, y), color, 1.);
            }
        }
    };
    // Glazed box with a solid parapet, blue ribbon and an overhanging roof.
    let block = |[s0, s1]: Span, [u0, u1]: Span, [y0, y1]: Span, over: f64| {
        part(Mat::BASE, [s0, s1], [u0, u1], [y0, y0 + 1.35], WALL);
        part(Mat::GLASS, [s0 + 0.12, s1 - 0.12], [u0 + 0.12, u1 - 0.12], [y0 + 1.35, y1 - 1.2], BLUE);
        part(Mat::BASE, [s0, s1], [u0, u1], [y1 - 1.2, y1], WALL);
        part(Mat::BASE, [s0 - over, s1 + over], [u0 - over, u1 + over], [y1, y1 + 0.5], TRIM);
        part(Mat::CEMENT, [s0 - over + 0.4, s1 + over - 0.4], [u0 - over + 0.4, u1 + over - 0.4], [y1 + 0.5, y1 + 0.56], ROOF);
        let (ns, nu) = (js::round((s1 - s0) / 4.6), js::round((u1 - u0) / 4.6));
        let mullion = |i: f64| if i % 3. != 0. { PALE } else { WALL };
        for i in js::range_to(0., ns) {
            for u in [u0, u1] {
                let s = s0 + (s1 - s0) * i / ns;
                part(Mat::BASE, [s - 0.14, s + 0.14], [u - 0.07, u + 0.07], [y0 + 1.35, y1 - 1.2], mullion(i));
            }
        }
        for i in js::range(1., nu) {
            for s in [s0, s1] {
                let u = u0 + (u1 - u0) * i / nu;
                part(Mat::BASE, [s - 0.07, s + 0.07], [u - 0.14, u + 0.14], [y0 + 1.35, y1 - 1.2], mullion(i));
            }
        }
    };
    // Covered stair. The low end is at s0, or at s1 when the rise is negative.
    let stair = |[s0, s1]: Span, [u0, u1]: Span, low: f64, rise: f64| {
        let s = [s0, s1];
        slope(Mat::CEMENT, s, [u0, u1], [low - 0.35, low], rise, DECK);
        slope(Mat::BASE, s, [u0, u0], [low, low + 1.], rise, WALL);
        slope(Mat::BASE, s, [u1, u1], [low, low + 1.], rise, WALL);
        slope(Mat::GLASS, s, [u0 + 0.02, u0 + 0.02], [low + 1., low + 2.7], rise, BLUE);
        slope(Mat::GLASS, s, [u1 - 0.02, u1 - 0.02], [low + 1., low + 2.7], rise, BLUE);
        slope(Mat::BASE, s, [u0 - 0.35, u1 + 0.35], [low + 2.7, low + 3.02], rise, TRIM);
        slope(Mat::CEMENT, s, [u0 - 0.1, u1 + 0.1], [low + 3.05, low + 3.05], rise, SHEET);
        let n = js::round((s1 - s0) / 2.6);
        for i in js::range_to(0., n) {
            for u in [u0, u1] {
                let (s, y) = (s0 + (s1 - s0) * i / n, low + rise * i / n);
                part(Mat::BASE, [s - 0.07, s + 0.07], [u - 0.08, u + 0.08], [y + 1., y + 2.8], PALE);
            }
        }
    };

    // Islands with long flat roofs, pale on top and blue along the edges.
    for u in ISLANDS.into_iter().filter(|_| seven.is_some()) {
        part(Mat::CEMENT, [-193., 17.], [u - 3.85, u + 3.85], [-0.5, 1.1], 0x8d8f8c);
        part(Mat::PAINT, [-193., 17.], [u - 3.88, u + 3.88], [0.98, 1.12], 0xc7c9c4);
        part(Mat::BASE, [-190., -52.], [u - 4.1, u + 4.1], [5.35, 5.6], PALE);
        for k in [-1., 1.] {
            part(Mat::PAINT, [-190., -52.], [u + k * 4.12 - 0.05, u + k * 4.12 + 0.05], [5.1, 5.66], 0x3f7fbd);
            for s in js::through(-186., -54., 11.) {
                part(Mat::BASE, [s - 0.13, s + 0.13], [u + k * 1.9 - 0.13, u + k * 1.9 + 0.13], [1.1, 5.35], POST);
            }
        }
        for s in js::through(-186., -54., 11.) {
            part(Mat::BASE, [s - 0.1, s + 0.1], [u - 3.9, u + 3.9], [5.1, 5.35], POST);
        }
        // Landing at the foot, then up to the hall across the tracks.
        part(Mat::BASE, [-52., -43.], [u - 2.85, u + 2.85], [3.85, 4.15], TRIM);
        for k in [-1., 1.] {
            for s in [-51.6, -47.4] {
                part(Mat::BASE, [s - 0.12, s + 0.12], [u + k * 2.5 - 0.12, u + k * 2.5 + 0.12], [1.1, 3.85], POST);
            }
        }
        stair([-43., -28.], [u - 2.5, u + 2.5], 1.1, 6.9);
    }

    // Concourse on columns. The west half sits under a low sheet roof and the
    // east half under a higher one that tapers south over a glazed strip.
    part(Mat::CEMENT, [-28., 28.], [-20., 28.], [7.35, 8.], DECK);
    block([-28., 14.], [-20., 22.], [8., 11.7], 0.9);
    part(Mat::PAINT, [-21., 13.], [-19.4, 0.], [12.27, 12.36], SHEET);
    let edge = |s: f64| 2. + (s + 28.) * 0.2;
    let upper = |[s, u]: [f64; 2], y: f64| at(s, u, y + if s > -28. { -(s + 28.) * 0.02 } else { 0. });
    let sheet_roof = |low: f64, high: f64, key: Mat, color: u32, out: f64| {
        let ring = [[-28. - out, edge(-28.) - out], [14. + out, edge(14.) - out], [14. + out, 22. + out], [-28. - out, 22. + out]];
        for i in 0..4 {
            let (p, q) = (ring[i], ring[(i + 1) % 4]);
            b.quad(key, upper(p, low), upper(q, low), upper(q, high), upper(p, high), color, 1.);
        }
        let [p, q, r, s] = ring.map(|p| upper(p, high));
        b.quad(key, p, q, r, s, color, 1.);
    };
    sheet_roof(12.2, 14.6, Mat::GLASS, BLUE, 0.);
    sheet_roof(14.6, 15.1, Mat::BASE, TRIM, 1.);
    sheet_roof(15.1, 15.16, Mat::PAINT, SHEET, 0.6);
    part(Mat::BASE, [-28., 14.], [21.9, 22.1], [12.2, 14.6], WALL);
    for s in js::through(-28., 14., 3.5) {
        let y = -(s + 28.) * 0.02;
        part(Mat::BASE, [s - 0.08, s + 0.08], [edge(s) - 0.1, edge(s) + 0.06], [12.2, 14.6 + y], PALE);
    }
    // Tall blind block on the Line 7 side with a few small windows.
    part(Mat::BASE, [0., 17.], [22.2, 31.], [7.4, 15.4], WALL);
    part(Mat::BASE, [-0.3, 17.3], [21.9, 31.3], [15.4, 16.], TRIM);
    part(Mat::CEMENT, [0.2, 16.8], [22.4, 30.8], [16., 16.05], ROOF);
    for y in [9.6, 12.7] {
        for s in [3., 6., 9.4, 12.4] {
            part(Mat::GLASS, [s - 0.45, s + 0.45], [30.9, 31.08], [y, y + 1.], 0x243c57);
        }
    }
    for u in [24.2, 26.4, 28.6] {
        part(Mat::GLASS, [16.9, 17.08], [u - 0.45, u + 0.45], [12.7, 13.7], 0x243c57);
    }
    // Solid south wing, cut by one dark slot and open courts behind parapets.
    part(Mat::BASE, [14., 28.], [-19., 22.], [8., 11.2], WALL);
    part(Mat::BASE, [13.6, 28.6], [-19.6, 22.4], [11.2, 11.75], TRIM);
    part(Mat::CEMENT, [14.1, 28.1], [-19.1, 21.9], [11.75, 11.81], ROOF);
    part(Mat::RUBBER, [15., 27.], [21.9, 22.08], [9.6, 10.1], 0x343a40);
    part(Mat::CEMENT, [28., 44.], [-20., 12.], [7.35, 8.], DECK);
    for [s0, s1, u0, u1] in [[28., 44., -20., -19.7], [28., 44., 11.7, 12.], [43.7, 44., -20., 12.], [28., 44., -4.2, -3.9]] {
        part(Mat::BASE, [s0, s1], [u0, u1], [8., 11.], WALL);
    }
    part(Mat::BASE, [27.6, 44.6], [-13., -3.3], [11., 11.5], TRIM);
    part(Mat::CEMENT, [28., 44.2], [-12.6, -3.7], [11.5, 11.56], ROOF);
    part(Mat::BASE, [27.6, 44.6], [6., 12.6], [11., 11.5], TRIM);
    part(Mat::CEMENT, [28., 44.2], [6.4, 12.2], [11.5, 11.56], ROOF);
    part(Mat::RUBBER, [29.5, 42.5], [11.95, 12.08], [9.6, 10.1], 0x343a40);
    // Louvred lift tower at the far corner.
    part(Mat::BASE, [40., 44.4], [-24.6, -20.2], [-0.6, 11.6], 0x4b5055);
    for y in js::upto(0.2, 11.4, 0.62) {
        part(Mat::BASE, [39.9, 44.5], [-24.7, -20.1], [y, y + 0.3], WALL);
    }
    // Clear of the four roads: slim between the two middle ones, the next row
    // on the ground of the island, the last beyond the eastern road.
    let [east, row, slim] = if WEB_LOOK { [16.4, 10.6, 0.42] } else { [17.7, 9., 0.2] };
    for s in [-26., -16., -6., 4., 14., 24., 34., 42.] {
        for u in [-18.6, ISLANDS[0], ISLANDS[1], east, 26.6] {
            // Island columns stop with the platforms.
            if s > 17. && (js::abs(u) < 8. || u > 20.) || s > 28. && u > 10. {
                continue;
            }
            part(Mat::BASE, [s - 0.42, s + 0.42], [u - 0.42, u + 0.42], [-0.6, 7.35], 0xb4b6b3);
        }
    }
    for s in [24., 34., 42.] {
        for (u, half) in [(0., slim), (row, 0.42)] {
            // The middle roads draw together towards Dobong.
            if !WEB_LOOK && u == 0. && s > 40. {
                continue;
            }
            part(Mat::BASE, [s - 0.42, s + 0.42], [u - half, u + half], [-0.6, 7.35], 0xb4b6b3);
        }
    }
    // Street stair on the Dobong hill side and the one down beside Line 7.
    part(Mat::CEMENT, [21., 28.], [-26., -20.], [7.35, 8.], DECK);
    block([21., 28.], [-26., -20.], [8., 11.4], 0.35);
    stair([-6., 21.], [-25.6, -21.2], -0.4, 8.4);
    part(Mat::BASE, [-10., -6.], [-26.4, -20.4], [2.5, 3.], TRIM);
    for s in [-9.6, -6.3] {
        for u in [-26., -20.8] {
            part(Mat::BASE, [s - 0.2, s + 0.2], [u - 0.2, u + 0.2], [-0.6, 2.5], PALE);
        }
    }
    part(Mat::CEMENT, [14., 22.], [22., 34.6], [7.35, 8.], DECK);
    block([17.2, 22.], [22.4, 34.6], [8., 11.4], 0.35);
    stair([22., 46.], [30.2, 34.2], 8., -8.4);
    for s in [30., 38.] {
        for u in [30.4, 34.] {
            part(Mat::BASE, [s - 0.2, s + 0.2], [u - 0.2, u + 0.2], [-0.6, 7.6 - (s - 22.) * 0.35], 0xb4b6b3);
        }
    }

    if !WEB_LOOK {
        // Road side (#19919): the name on a grey wall over rows of louvres, and
        // a stair tower of dark glass that stands above the roof.
        part(Mat::BASE, [5., 28.], [-26.25, -25.95], [4.4, 8.4], WALL);
        for y in js::upto(-0.2, 4.2, 0.42) {
            part(Mat::BASE, [3., 28.], [-26.3, -26.05], [y, y + 0.16], PALE);
        }
        for s in js::through(3., 28., 5.) {
            part(Mat::BASE, [s - 0.12, s + 0.12], [-26.05, -25.85], [-0.6, 4.4], 0x8d9294);
        }
        part(Mat::STEEL, [40.3, 44.1], [-24.3, -20.5], [11.6, 16.2], 0x2f5277);
        for y in js::upto(11.8, 16.1, 0.62) {
            part(Mat::BASE, [39.9, 44.5], [-24.7, -20.1], [y, y + 0.24], WALL);
        }
        part(Mat::BASE, [39.7, 44.7], [-24.9, -19.9], [16.2, 16.6], TRIM);
        let name = cut_letters(b, "dobongsan-letters", [1024., 448.], &[("도봉산역", 0.32, 0.5, 0.1, 0x35589c), ("Dobongsan Station", 0.78, 0.22, 0.02, 0x35589c)]);
        for i in 0..4 {
            let p = at(17., -26.29 - 0.04 * i as f64, 6.5);
            b.solid(&UNITS.plane, name, p.x, p.y, p.z, 7.8, 3.4, 1., WHITE, YAW - HALF);
        }
    }

    // Level passage from the Line 7 door, then a covered ramp to the concourse.
    let Some((door, floor)) = seven else { return at(0., 0., 0.) };
    let s = (door.x - ORIGIN.0) * sin + (door.z - ORIGIN.1) * cos;
    let y = floor - rail;
    part(Mat::CEMENT, [s - 3.6, s + 3.4], [16., 20.6], [y - 0.4, y], DECK);
    for u in [16., 20.6] {
        part(Mat::BASE, [s - 3.6, s + 3.4], [u - 0.08, u + 0.08], [y, y + 1.], WALL);
    }
    part(Mat::GLASS, [s - 3.6, s - 3.55], [16., 20.6], [y + 1., y + 2.7], BLUE);
    part(Mat::BASE, [s - 3.6, s - 3.5], [16., 20.6], [y, y + 1.], WALL);
    part(Mat::BASE, [s - 3.95, s + 3.4], [15.65, 20.95], [y + 2.7, y + 3.05], TRIM);
    stair([s + 3.4, -28.], [16., 20.6], y, 8. - y);
    for t in js::upto(s - 2., -30., 9.) {
        for u in [16.4, 20.2] {
            part(Mat::BASE, [t - 0.24, t + 0.24], [u - 0.24, u + 0.24], [-0.6, y - 0.4], 0xb4b6b3);
        }
    }

    at(s, 18., 0.)
}

/// Visitor centre of the iris garden beyond the east wall, on its mapped
/// 46 × 18 m footprint. Timber-coloured bands over a glazed ground floor and a
/// white stone end, from 06J03502Ac42000. Floor heights are estimated.
pub fn iris_garden_centre(b: &Batch, ground: f64) {
    let turn = 0.4716;
    let (c, n) = (js::cos(turn), js::sin(turn));
    // e runs towards the stream, q towards the pond.
    let part = |key: Mat, [e0, e1]: Span, [q0, q1]: Span, [y0, y1]: Span, color: u32| {
        let (e, q) = ((e0 + e1) / 2., (q0 + q1) / 2.);
        b.block(key, 6117. + e * c + q * n, ground + (y0 + y1) / 2., -13712. - e * n + q * c, e1 - e0, y1 - y0, q1 - q0, color, turn);
    };
    let (timber, white, dark) = (0x83766b, 0xe6e4de, 0x35414a);
    part(Mat::CEMENT, [-23.5, 23.5], [-9.5, 9.5], [-3., 0.12], 0xb5aca2);
    part(Mat::GLASS, [-22., 9.], [-7.4, 6.2], [0.12, 3.7], 0x4d7f86);
    for e in js::upto(-22.4, 10., 5.3) {
        for q in [-8., 7.4] {
            part(Mat::BASE, [e - 0.24, e + 0.24], [q - 0.24, q + 0.24], [0.12, 3.7], white);
        }
    }
    part(Mat::BASE, [-23., 10.], [-8.7, 8.4], [3.7, 5.3], timber);
    part(Mat::BASE, [-22., 9.], [-7.4, 6.6], [5.3, 7.1], white);
    for e in js::upto(-20.5, 6., 2.1) {
        for q in [-7.42, 6.62] {
            part(Mat::GLASS, [e - 0.7, e + 0.7], [q - 0.05, q + 0.05], [5.7, 6.6], dark);
        }
    }
    part(Mat::BASE, [-23., 5.], [-8.7, 8.4], [7.1, 8.9], timber);
    part(Mat::BASE, [10., 23.], [-8.4, 8.4], [0.12, 6.4], white);
    part(Mat::BASE, [11.5, 20.5], [-7., 6.4], [6.4, 8.6], white);
    for e in [12.4, 16.2, 18.4, 20.8] {
        part(Mat::GLASS, [e - 0.32, e + 0.32], [8.36, 8.46], [1.2, 4.2], dark);
    }
    for q in [-5., -1.8, 1.4, 4.8] {
        part(Mat::GLASS, [22.96, 23.06], [q - 0.4, q + 0.4], [1.4, 4.4], dark);
    }
    part(Mat::BASE, [-23.8, 21.6], [-9., 8.8], [8.9, 9.25], 0x59484a);
    for [e0, e1, q0, q1] in [[-20., -4., 2.2, 6.4], [-18., 8., -7., -2.6], [10., 20.4, -7., 4.4]] {
        part(Mat::RUBBER, [e0, e1], [q0, q1], [9.34, 9.46], 0x2f4a78);
    }
}

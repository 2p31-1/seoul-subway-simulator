//! src/scene/stations/arex-gyeyang.ts
use super::arex_parts::{LINING_LIGHT, Point, Shed, Skin, cross_board, rib, shell, skylight, stools, turn_of};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::open_concrete;
use crate::scene::open_station::Apron;
use crate::scene::rail_ground::rail_foot;

// Gyeyang (A06). Green-tinted windows above a low wall and a shallow arch over both
// tracks, with panes across it in every bay (24696, 6128, 41289). The platform for Seoul was
// widened: a row of broad columns clad in white panels stands where its wall was, and a
// single slope falls from them to the new wall (973, 24732, 28438). The other platform has
// only the slim posts at its wall (24696, 41288). Dimensions follow the 2025 photos and are
// estimates.
const PALE: u32 = 0xdedfdb;
const RISE: f64 = 3.35;
/// Depth of the part added to the platform for Seoul.
pub const WING: f64 = if WEB_LOOK { 0. } else { 5.6 };
/// The slope over it, above the platform: at the columns and at the wall.
const SLOPE: [f64; 2] = [4.85, 3.75];
/// Length of the panes in each bay of the arch.
const BAND: f64 = 1.25;
fn radius(s: &Shed) -> f64 {
    js::max_of(s.aprons.iter().map(|p| p.right)) - s.gap / 2. + 0.3
}
pub fn gyeyang_height(s: &Shed, x: f64) -> f64 {
    let u = x - s.gap / 2.;
    // The arch ends higher over the columns than over the wall.
    let r = radius(s) * if WING > 0. && u * turn_of(s) > 0. { 1.24 } else { 1. };
    s.f + 3.72 + RISE * (1. - js::pow(u / r, 2.))
}
/// The new floor, roof and wall beside the platform for Seoul. `wall` is the edge of the old
/// one, `k` points away from the tracks.
fn wing(s: &Shed, wall: f64, k: f64, bays: f64) {
    let &Shed { b, a, z, f, .. } = s;
    let far = wall + k * WING;
    let across = |u: f64, v: f64, h: f64, t: f64| {
        let mut line = vec![P(u, h), P(v, t)];
        if k < 0. {
            line.reverse();
        }
        line
    };
    b.sweep(Mat::GRANITE, a, z, &across(wall - k * 0.02, far, f, f), 0xb4b5b3, 1.2, 3.2);
    b.sweep(Mat::CEMENT, a, z, &[P(wall, -0.42), P(wall, -1.36), P(far, -1.36), P(far, -0.42)], 0x767771, 2.2, 3.2);
    let [high, low] = SLOPE.map(|h| f + h);
    // The skin, then the lining under it and the strip that closes the step to the arch.
    b.sweep(open_concrete::roof(b), a, z, &across(wall - k * 0.7, far + k * 0.5, high + 0.12, low + 0.02), 0xbfc3c4, 1.6, 3.2);
    let lining = across(wall - k * 0.7, far, high, low);
    b.sweep_with(Mat::BASE, a, z, &lining, 0x9b9e92, 1., 3.2, Sweep { lum: Some(&|_, _, _| LINING_LIGHT), ..Sweep::default() });
    let step = wall - k * 0.7;
    b.sweep(Mat::BASE, a, z, &[P(step, high - 0.05), P(step, js::max(high + 0.12, gyeyang_height(s, step)))], 0xd4d5d0, 1., 3.2);
    let level = |x: f64| high + (low - high) * js::abs(x - step) / js::abs(far - step);
    for u in [0.2, 1.4, 2.6, 3.8, 5.0] {
        let x = wall + k * u;
        let y = level(x);
        b.sweep(Mat::PAINT, a, z, &[P(x - 0.03, y - 0.02), P(x - 0.03, y - 0.13), P(x + 0.03, y - 0.13), P(x + 0.03, y - 0.02)], 0xc9cac4, 1., 3.2);
    }
    let pitch = (z - a) / bays;
    for i in js::range_to(0., bays) {
        let d = js::max(a + 0.12, js::min(z - 0.12, a + i * pitch));
        // A bowed tube under the sheets (973, 24732).
        let at = |t: f64| {
            let x = step + (far - step) * t;
            b.coord(d, x, level(x) - 0.24 + 0.12 * js::sin(PI * t))
        };
        for j in (0..4).map(f64::from) {
            b.rod(Mat::PAINT, at(j / 4.), at((j + 1.) / 4.), 0.1, PALE, 0.);
        }
    }
    // A plain wall closes either end. No photograph shows it.
    for d in [a + 0.08, z - 0.08] {
        let x = (wall + far) / 2.;
        b.box_(Mat::BASE, d, x, (f + 3.7 - 1.3) / 2., WING, f + 5., 0.14, 0xd4d5d0);
    }
    // Piers under the new floor, where the ground is known.
    let n = js::round((z - a) / 18.8);
    for i in js::range(0., n) {
        let d = a + (i + 0.5) * (z - a) / n;
        let x = far - k * 0.7;
        let foot = rail_foot(&b.course, d, x, -1.3, 0.9, 0.9) - 0.3;
        if foot < -1.7 {
            b.box_(Mat::CEMENT, d, x, (foot - 1.3) / 2., 0.9, -1.3 - foot, 0.9, 0xb7b5ae);
        }
    }
}
pub fn gyeyang_roof(s: &Shed) {
    let &Shed { b, st, labels, a, z, f, gap, .. } = s;
    let c = gap / 2.;
    let r = radius(s);
    let spring = f + 3.72;
    let height = |x: f64| gyeyang_height(s, x);
    let n = 16.;
    let points: Vec<Point> = js::range_to(0., n)
        .map(|i| {
            let x = c - r + 2. * r * i / n;
            [x, height(x)]
        })
        .collect();
    let mid = [c, -6.];
    let open = |i: f64| {
        let u = js::abs((points[i as usize][0] + points[(i + 1.) as usize][0]) / 2. - c);
        let edge = st.edge + gap / 2.;
        // One narrow row of skylights along either platform edge (photo 24696).
        js::abs(u - edge - 0.4) < r / n
    };
    let sheet = || Some(Skin::Solid { outer: 0xbfc3c4, inner: 0x9b9e92 });
    let bays = js::round((z - a) / 4.3);
    let pitch = (z - a) / bays;
    if WEB_LOOK {
        shell(b, [a, z], &points, |i| if open(i) { None } else { sheet() }, mid, LINING_LIGHT);
    } else {
        // Panes from side to side in the middle of every bay, short of the eaves.
        let glazed = |i: f64| (2. ..n - 2.).contains(&i);
        for i in js::range(0., n) {
            if !glazed(i) {
                shell(b, [a, z], &points[i as usize..i as usize + 2], |_| sheet(), mid, LINING_LIGHT);
            }
        }
        for j in js::range(0., bays) {
            let d = a + j * pitch;
            let [u, v] = [(pitch - BAND) / 2., (pitch + BAND) / 2.].map(|t| d + t);
            for run in [[d, u], [v, d + pitch]] {
                shell(b, run, &points[2..n as usize - 1], |_| sheet(), mid, LINING_LIGHT);
            }
            for i in js::range(2., n - 2.) {
                skylight(b, u, v, points[i as usize], points[(i + 1.) as usize], 1.);
            }
        }
    }
    for i in js::range(0., n) {
        if WEB_LOOK && open(i) {
            skylight(b, a, z, points[i as usize], points[(i + 1.) as usize], js::round((z - a) / 4.3));
        }
    }
    for i in js::range(1., n) {
        let [x, y] = points[i as usize];
        b.sweep(
            Mat::PAINT,
            a,
            z,
            &[P(x - 0.03, y - 0.06), P(x - 0.03, y - 0.15), P(x + 0.03, y - 0.15), P(x + 0.03, y - 0.06)],
            0xc9cac4,
            1.,
            3.2,
        );
    }
    for i in js::range_to(0., bays) {
        let d = a + i * pitch;
        rib(b, d, &points, mid, 0.2, 0.095, PALE);
        if i % 2. != 0. {
            continue;
        }
        if !WEB_LOOK {
            // The lower chord sags between the haunches, tied to the arch by close uprights
            // (24696, 41289). It stays above the channel of the contact wires.
            let w = r * 0.62;
            let ends = [c - w, c + w].map(|x| height(x) - 0.2);
            let low = |t: f64| {
                let chord = ends[0] + (ends[1] - ends[0]) * t;
                chord - (chord - f - 5.5) * (1. - js::pow(2. * t - 1., 2.))
            };
            let m = 14.;
            for j in js::range(0., m) {
                let [t, u] = [j / m, (j + 1.) / m];
                let [x, q] = [t, u].map(|t| c - w + 2. * w * t);
                b.rod(Mat::PAINT, b.coord(d, x, low(t)), b.coord(d, q, low(u)), 0.065, PALE, 0.13);
                if j > 0. {
                    b.rod(Mat::PAINT, b.coord(d, x, low(t)), b.coord(d, x, height(x) - 0.2), 0.035, PALE, 0.07);
                }
            }
            continue;
        }
        // A flatter lower chord crosses the tracks, tied to the arch.
        let lower = |x: f64| spring + 1.15 + (RISE - 1.95) * (1. - js::pow((x - c) / (r * 0.72), 2.));
        let w = r * 0.72;
        let m = 8.;
        for j in js::range(0., m) {
            let x = c - w + 2. * w * j / m;
            let q = c - w + 2. * w * (j + 1.) / m;
            b.rod(
                Mat::PAINT,
                b.coord(d, x, js::min(lower(x), height(x) - 0.2)),
                b.coord(d, q, js::min(lower(q), height(q) - 0.2)),
                0.065,
                PALE,
                0.13,
            );
            if j > 0. {
                b.rod(Mat::PAINT, b.coord(d, x, lower(x)), b.coord(d, x, height(x) - 0.2), 0.035, PALE, 0.07);
            }
        }
    }
    for &Apron { left, right, fence } in s.aprons {
        let k = fence;
        let old = if k < 0. { left } else { right };
        // Only the platform for Seoul has the broad columns.
        let seoul = k == turn_of(s);
        let wide = seoul && WING > 0.;
        let wall = if wide { old + k * WING } else { old };
        let m = if wide { old - k * 0.3 } else { (left + right) / 2. + k * 0.12 };
        let height = |x: f64| {
            let u = (x - old) * k;
            // The slope runs on over the columns.
            if wide && u > -0.7 { f + SLOPE[0] + (SLOPE[1] - SLOPE[0]) * (u + 0.7) / (WING + 0.7) } else { gyeyang_height(s, x) }
        };
        if wide {
            wing(s, old, k, bays);
        }
        let x = wall - k * 0.13;
        let sill = f + 0.98;
        let mid = f + 2.02;
        let head = f + 3.1;
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P(wall + k * 0.05, -1.3), P(wall + k * 0.05, sill), P(x - k * 0.05, sill), P(x - k * 0.05, f)],
            0xd4d5d0,
            1.,
            3.2,
        );
        b.sweep(Mat::GLASS, a, z, &[P(wall, sill), P(wall, head)], 0x9fcfc4, 1., 3.2);
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P(wall + k * 0.05, head), P(wall + k * 0.05, height(wall)), P(x, height(wall)), P(x, head), P(wall + k * 0.05, head)],
            0xd4d5d0,
            1.,
            3.2,
        );
        for y in [sill, mid, head] {
            b.sweep(
                Mat::PAINT,
                a,
                z,
                &[P(wall + k * 0.05, y - 0.035), P(wall + k * 0.05, y + 0.035), P(x, y + 0.035), P(x, y - 0.035)],
                PALE,
                1.,
                3.2,
            );
        }
        for y in [0.82, 1.1] {
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[P(x - k * 0.1, f + y), P(x - k * 0.1, f + y + 0.045), P(x - k * 0.15, f + y + 0.045), P(x - k * 0.15, f + y)],
                0xb9bfc1,
                1.,
                3.2,
            );
        }
        let panes = js::round((z - a) / 1.44);
        let pane = (z - a) / panes;
        for i in js::range_to(0., panes) {
            b.box_(
                Mat::PAINT,
                a + i * pane,
                wall - k * 0.04,
                (sill + head) / 2.,
                0.13,
                head - sill,
                if i % 3. != 0. { 0.05 } else { 0.12 },
                PALE,
            );
        }
        let count = js::round((z - a) / 9.4);
        let step = (z - a) / count;
        for i in js::range(0., count) {
            let d = a + (i + 0.5) * step;
            // Outer tubular post carrying the arch, clear of the windows.
            let (q, r) = if WEB_LOOK { (x - k * 0.12, 0.1) } else { (x - k * 0.2, 0.16) };
            b.rod(Mat::PAINT, b.coord(d + step / 2., q, f), b.coord(d + step / 2., q, height(x) - 0.15), r, PALE, r * 2.);
            // 4348, 33164, 35965, 41287.
            if !WEB_LOOK {
                super::ka_survey::bent_plate(b, "A06", [d + step / 2., q], r, f + 1.62, 1.04, -k * HALF);
            }
            // On the narrow platform the opening of the escalators lies against the wall.
            let near = if WEB_LOOK || !wide { js::abs(d - st.d) < 9. || !WEB_LOOK && js::abs(d + step / 2. - st.d) < 11.5 } else { false };
            if near {
                continue;
            }
            let column = WEB_LOOK || seoul;
            let top = height(m) - 0.2;
            let radius = 0.56;
            if column {
                b.pole(Mat::PAINT, d, m, (f + top) / 2., radius, top - f, 0xf0f0ec);
                b.pole(Mat::PAINT, d, m, f + 0.06, radius + 0.008, 0.12, 0x2c2b2c);
                for y in js::upto(f + 0.98, top, 0.98) {
                    b.pole(Mat::PAINT, d, m, y, radius + 0.004, 0.014, 0x8c908f);
                }
                for [u, v] in [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]] {
                    b.box_(Mat::STEEL, d + v * radius, m + u * radius, (f + top) / 2., 0.014, top - f - 0.2, 0.014, 0x8c908f);
                }
                b.face(Mat::SHADOW, d, m, f + 0.03, 3.4, 3.4, 0., 0xffffff, -HALF);
                b.box_(Mat::BASE, d, m - k * (radius + 0.012), f + 1.66, 0.03, 0.78, 0.6, 0x4a3f57);
                b.face(labels.pole, d, m - k * (radius + 0.03 + b.print_gap(d)), f + 1.66, 0.56, 0.75, -k * HALF, WHITE, 0.);
            }
            if i % 2. == 0. {
                stools(b, d + step / 2., wall - k * 0.55, f, 6., 0x926044);
            } else {
                super::ka_survey::gyeyang_wall(b, i, d + step / 2., wall, k, f);
            }
            if i % 3. == 1. {
                cross_board(b, labels.platform, d + 2.4, m, f + 2.9, 2.6, 0.52, height(m) - 0.25);
            }
            if i % 3. == 2. {
                cross_board(b, if i % 2. != 0. { labels.led } else { labels.exit }, d + 2.4, m, f + 2.9, 2.2, 0.5, height(m) - 0.25);
            }
            b.box_(Mat::LAMP, d + step / 2., m - k * 0.9, height(m - k * 0.9) - 0.42, 0.36, 0.07, 1.25, 0xf2f6f4);
        }
    }
}

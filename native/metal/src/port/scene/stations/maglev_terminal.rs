//! src/scene/stations/maglev-terminal.ts
use super::arex_hall_parts::{bar, mass};
use super::arex_parts::{Point, Shed, along, cross_board, ends, way_board};
use super::maglev_airport::airport_front;
use super::maglev_dome::terminal_dome;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;

// Terminal 1 stop (101), inside the transportation centre. One white lined
// island between the guideways, which are 13 m apart (OSM). Each track has a
// green-tinted glass vault of its own on white ribs, with a green maintenance
// walk on the outer side. Photos 1005, 20494, 43822 and 52908, cab frames
// 8790 and 55733 to 55738. Heights are read from the photographs.
const PALE: u32 = 0xe6e8e7;
const PANEL: u32 = 0xc9ced1;
/// Outer half width of the vault beside the platform.
const REACH: f64 = 3.9;

/// Glass strips along the points, with white hoops and purlins.
fn tube(b: &Batch, from: f64, to: f64, line: &[Point], step: f64) {
    for w in line.windows(2) {
        b.sweep(Mat::GLASS, from, to, &[P(w[0][0], w[0][1]), P(w[1][0], w[1][1])], 0x8fc4b0, 1., 3.2);
    }
    let n = js::round((to - from) / step);
    for i in js::range_to(0., n) {
        let d = from + (to - from) * i / n;
        for w in line.windows(2) {
            b.rod(Mat::PAINT, b.coord(d, w[0][0], w[0][1]), b.coord(d, w[1][0], w[1][1]), 0.12, PALE, 0.24);
        }
    }
    for &[x, y] in &line[1..line.len() - 1] {
        let purlin = [P(x - 0.04, y - 0.05), P(x - 0.04, y + 0.05), P(x + 0.04, y + 0.05), P(x + 0.04, y - 0.05)];
        b.sweep(Mat::PAINT, from, to, &purlin, PALE, 1., 6.4);
    }
}

pub fn maglev_terminal(s: &Shed) {
    let &Shed { b, st, aprons, labels, a, z, f, gap, .. } = s;
    let Apron { left, right, .. } = aprons[0];
    let m = (left + right) / 2.;
    let head = f + 3.05;
    ends(s);
    terminal_dome(s);
    airport_front(s);
    let bed = [P(-REACH, -1.36), P(-REACH, -0.42), P(gap + REACH, -0.42), P(gap + REACH, -1.36)];
    b.sweep(Mat::CEMENT, a, z, &bed, 0x8b8c88, 2.2, 3.2);
    let (p, q) = (along(s, st.half), along(s, 62.));
    let (from, to) = (js::min(p, q), js::max(p, q));
    for (track, k) in [(left, -1.), (right, 1.)] {
        // k points away from the platform. In the hall the vault rises from a low
        // wall beyond the track and lands on the heads of the screen doors.
        let axis = track + k * st.edge;
        let foot = 0.25;
        let land = PI - js::acos((st.edge + 0.1) / REACH);
        let rise = (head - foot) / js::sin(land);
        let vault: [Point; 10] = std::array::from_fn(|i| {
            let t = land * i as f64 / 9.;
            [axis + k * REACH * js::cos(t), foot + rise * js::sin(t)]
        });
        tube(b, a, z, &vault, 3.4);
        // Beyond the platform it is a full arch over the one track.
        let open: [Point; 11] = std::array::from_fn(|i| {
            let t = PI * i as f64 / 10.;
            [axis + k * (0.65 + 3.25 * js::cos(t)), foot + 5.6 * js::sin(t)]
        });
        tube(b, from, to, &open, 3.6);
        let (low, high) = (js::min(a, from), js::max(z, to));
        let wall = axis + k * REACH;
        let kerb = [P(wall + k * 0.15, -1.2), P(wall + k * 0.15, 0.35), P(wall - k * 0.15, 0.35), P(wall - k * 0.15, -0.5)];
        b.sweep(Mat::CEMENT, low, high, &kerb, tint(0xc3cfdf, 1.4), 1., 3.2);
        let walk = [P(wall - k * 0.15, -0.06), P(axis + k * 1.75, -0.06), P(axis + k * 1.75, -0.7)];
        b.sweep(Mat::BASE, low, high, &walk, 0x2f7a44, 1., 3.2);
        let inner = axis - k * 2.6;
        let kerb = [P(inner - k * 0.15, -1.2), P(inner - k * 0.15, 0.35), P(inner + k * 0.15, 0.35), P(inner + k * 0.15, -0.7)];
        b.sweep(Mat::CEMENT, from, to, &kerb, tint(0xc3cfdf, 1.4), 1., 3.2);
        // White cowl above the doors, curving back towards the vault.
        let cowl = [
            [track, head],
            [track - k * 0.42, f + 3.1],
            [track - k * 0.36, f + 3.6],
            [track - k * 0.05, f + 4.05],
            [track + k * 0.5, f + 4.3],
        ];
        for (w, color) in cowl.windows(2).zip([0x9aa1a4, PANEL, 0xbfc4c6, 0xbfc4c6]) {
            b.sweep(Mat::LIGHT, a, z, &[P(w[0][0], w[0][1]), P(w[1][0], w[1][1])], color, 1., 3.2);
        }
    }
    // Tube posts carry the boards. The hall above is open to the shell.
    for t in [-10.5, 10.5] {
        let d = st.d + t;
        for o in [-1., 1.] {
            b.pole(Mat::PAINT, d, m + o * 1.7, f + 1.9, 0.13, 3.8, 0xeceeec);
        }
        b.box_(Mat::PAINT, d, m, f + 3.74, 3.5, 0.12, 0.12, 0xeceeec);
        b.box_(Mat::PAINT, d, m, f + 0.03, 3.8, 0.06, 0.5, 0xb7bdbf);
    }
    let roof = f + 3.7;
    cross_board(b, labels.led, st.d - 10.5, m, f + 2.95, 2.2, 0.48, roof);
    way_board(s, st.d + 10.5, m, f + 2.95, 2.3, 0.46, roof, 1., true);
    // Timber slabs on steel legs, photo 20494.
    for t in [-6., 0., 6.] {
        for o in [-1., 1.] {
            let d = st.d + t + o * 0.95;
            b.box_(Mat::PAINT, d, m, f + 0.43, 0.9, 0.07, 1.8, 0xb4562c);
            for e in [-0.7, 0.7] {
                b.box_(Mat::STEEL, d + e, m, f + 0.2, 0.7, 0.4, 0.05, 0x9da3a6);
            }
        }
    }
    // Photo wall between the tubes at the outer end: white base, blue frame.
    let end = along(s, st.half - 0.35);
    let w = right - left - 1.2;
    b.box_(Mat::PAINT, end, m, f + 0.55, w, 1.1, 0.3, 0xe4e6e6);
    b.box_(Mat::PAINT, end, m, f + 2., w, 1.8, 0.24, 0x2f6fb4);
    let face = along(s, st.half - 0.5);
    for (o, colour) in [(-1., 0x7fa3bd), (0., 0x15181b), (1., 0x9fb4bf)] {
        b.box_(Mat::PAINT, face, m + o * w * 0.325, f + 2., w * 0.3, 1.45, 0.05, colour);
    }
    // Blue ticket gates at the terminal end of the level concourse.
    let beam = along(s, -st.half + 4.4);
    b.box_(Mat::PAINT, beam, m, f + 3.1, 4.9, 0.12, 0.12, 0xeceeec);
    for o in [-1., 1.] {
        b.pole(Mat::PAINT, beam, m + o * 2.4, f + 1.55, 0.09, 3.1, 0xeceeec);
    }
    cross_board(b, labels.exit, beam, m, f + 2.6, 1.6, 0.4, f + 3.1);
    for i in (0..5).map(f64::from) {
        let x = m - 2.4 + i * 1.2;
        let d = along(s, -st.half + 2.6);
        b.box_(Mat::STEEL, d, x, f + 0.46, 0.2, 0.92, 1.5, 0xc3c8cb);
        b.box_(Mat::PAINT, d, x, f + 0.95, 0.22, 0.08, 1.55, 0x2c57a8);
        for e in [-1., 1.] {
            b.box_(Mat::PAINT, d + e * 0.76, x, f + 0.5, 0.21, 0.98, 0.05, 0x2c57a8);
        }
    }
}

/// The white arch that carries the guideway where it bends before 104.
pub fn paradise_arch(s: &Shed) {
    let &Shed { gap, .. } = s;
    let c = gap / 2.;
    let t = -82.;
    let half = 15.5;
    let n = 26.;
    let colour = tint(0xf4f6f7, 1.15);
    let at = |e: f64| [t, c + half * js::cos(e), -7.4 + 24. * js::sin(e)];
    for i in js::range(0., n) {
        let [_, q, y] = at(PI * i / n);
        let [_, u, v] = at(PI * (i + 1.) / n);
        // The arch is symmetrical, so both courses share the same offsets.
        s.b.box_r(
            Mat::BASE,
            along(s, t),
            (q + u) / 2.,
            (y + v) / 2.,
            js::hypot(&[u - q, v - y]) + 0.25,
            1.25,
            1.5,
            colour,
            0.,
            0.,
            js::atan((v - y) / (u - q)),
        );
    }
    mass(s, Mat::BASE, t, c, -2.5, 2. * half * 0.97, 1.25, 1.5, 0xf0f2f2);
    for k in [-1., 1.] {
        for x in [4.2, 7.6, 11.] {
            let e = js::acos(x / half);
            bar(s, [t, c + k * x, -1.9], [t, c + k * x, -7.4 + 24. * js::sin(e) - 0.6], 0.035, 0xd9dcdd);
            bar(s, [t, c + k * x, -1.9], [t, c + k * x, -1.3], 0.09, 0xe3e5e5);
        }
    }
    for k in [-1., 1.] {
        mass(s, Mat::BASE, t, c + k * half, -6.6, 3.4, 0.8, 3.4, 0x6e3f33);
    }
}

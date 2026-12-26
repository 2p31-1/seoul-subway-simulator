//! src/scene/stations/maglev-body.ts
use super::arex_hall_parts::{bar, ground, mass, panel, spot};
use super::arex_parts::{Shed, across, along};
use super::maglev::Form;
use super::maglev_exit::{Head, Way, maglev_exit};
use super::maglev_ground::maglev_ground;
use super::maglev_hall::SHELL_FLOOR;
use super::maglev_lantern::{Hole, oval_lantern};
use super::maglev_ramp::maglev_ramp;
use super::maglev_ring::{BRIDGE, BRIDGE_END, RING_DECK, crossing, gallery, parking_ring};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;

// The concourse hangs below the platforms on a few broad piers. Both sides
// are built alike but for the ways in, which know the side of the road.
const PANEL_PALE: u32 = 0xe6e8e7;
const BLUE: u32 = 0x3f86bd;
// Only the brown light from the ground reaches the soffit, as in arex-parts.
const LINING: u32 = 0xb9ccdc;
const SOFFIT: u32 = 0x8d8478;
pub fn maglev_body(s: &Shed, form: &Form) {
    let &Shed { b, gap, st, labels, f, .. } = s;
    let lining = tint(LINING, 2.6);
    let c = gap / 2.;
    let code = &*st.stop.code;
    let dir = b.course.dir;
    let w = js::max_of(s.aprons.iter().map(|p| p.right)) - c;
    // Lateral offsets here are symmetrical, so q is measured from the middle.
    let q = |k: f64, x: f64| {
        if dir > 0. { c + k * x } else { s.gap - (c + k * x) }
    };
    let &Form { from, to, base, rise, dome, half, rim, .. } = form;
    let mid = (from + to) / 2.;
    let length = to - from;
    let edge = |t: f64| f + base + rise * (1. - js::pow(js::min(1., js::abs(half(t) / 12.)), 2.));
    // The concourse floor lies just below the foot of the platform stairs. At
    // Long Term Parking it is level with the gallery round the end.
    let under = if code == "102" { RING_DECK } else { -5.25 };
    // The hall inside needs its floor as low at Long Term Parking as elsewhere.
    let floor = if code == "102" && !WEB_LOOK { SHELL_FLOOR } else { under };
    if code == "102" {
        disc(s, form);
        parking_ring(s, from, to, w);
    } else {
        // Weather skin, soffit and the rounded rim between them.
        let rows = 22.;
        let over = if code == "106" { 3.6 } else { 3.8 };
        let a = from - over;
        let z = to + over;
        let cols = 10.;
        let height = |t: f64, u: f64| {
            let x = half(t) * u;
            f + base + rise * (1. - js::pow(js::min(1., js::abs(x / 12.)), 2.))
        };
        let at = |i: f64, j: f64, y: f64| {
            let t = a + (z - a) * i / rows;
            let u = -1. + 2. * j / cols;
            [t, q(1., half(t) * u), height(t, u) + y]
        };
        // The deck over the platforms is darker than the eaves outside.
        let deck = |i: f64, j: f64| {
            let t = a + (z - a) * (i + 0.5) / rows;
            let x = half(t) * js::abs(-1. + (2. * j + 1.) / cols);
            match code {
                "104" => lining,
                _ if !(t > from && t < to && x < w) => lining,
                "105" => tint(0x9da39f, 1.7),
                _ => tint(SOFFIT, 1.7),
            }
        };
        let skin = if code == "105" { 0xd7dad9 } else { 0xb9c0c5 };
        // The middle columns make room for the lantern near the station centre.
        let hole = if code == "104" { [10., 17.] } else { [6., 14.] };
        let open = |i: f64, j: f64| dome && i >= hole[0] && i < hole[1] && j > 2. && j < 7.;
        for i in js::range(0., rows) {
            for j in js::range(0., cols) {
                if open(i, j) {
                    continue;
                }
                let top = rim - 0.02;
                panel(s, Mat::BASE, at(i, j, top), at(i, j + 1., top), at(i + 1., j + 1., top), at(i + 1., j, top), skin);
                panel(s, Mat::PAINT, at(i, j, 0.), at(i + 1., j, 0.), at(i + 1., j + 1., 0.), at(i, j + 1., 0.), deck(i, j));
            }
            for j in [0., cols] {
                panel(s, Mat::PAINT, at(i, j, -0.02), at(i + 1., j, -0.02), at(i + 1., j, rim), at(i, j, rim), 0xdfe2e2);
            }
        }
        for i in [0., rows] {
            for j in js::range(0., cols) {
                panel(s, Mat::PAINT, at(i, j, -0.02), at(i, j + 1., -0.02), at(i, j + 1., rim), at(i, j, rim), 0xdfe2e2);
            }
        }
        if dome {
            let y = |x: f64| f + base + rise * (1. - js::pow(js::min(1., js::abs(x / 12.)), 2.));
            let row = (z - a) / rows;
            let hole = Hole { from: a + row * hole[0], to: a + row * hole[1], x: half(0.) * 0.4 };
            let soffit = if code == "105" { tint(0x9da39f, 1.7) } else { lining };
            oval_lantern(s, &|x| q(1., x), hole, &y, &|x| y(x) + rim - 0.02, soffit, skin);
        }
    }
    for k in [-1., 1.] {
        let x = |o: f64| q(k, w + 0.03 + o);
        // White cladding with its joints, and the glazed flight behind it.
        panel(s, Mat::BASE, [from, x(0.04), floor], [to, x(0.04), floor], [to, x(0.04), -0.4], [from, x(0.04), -0.4], PANEL_PALE);
        if code == "105" {
            diamonds(s, x(0.07), from, to, under);
        } else {
            for t in js::upto(from + 2.4, to, 2.4) {
                mass(s, Mat::STEEL, t, x(0.05), (under - 0.4) / 2., 0.015, -0.4 - under, 0.03, 0xa9afb1);
            }
            let rows = std::iter::successors(Some(-1.35), |y| Some(y - 0.95)).take_while(|&y| y > under + 0.3);
            for y in rows {
                mass(s, Mat::STEEL, mid, x(0.05), y, 0.015, 0.03, length, 0xa9afb1);
            }
        }
        let p = from + length * 0.32;
        let r = p + 7.2;
        // At Water Park the stair room falls towards Yongyu, to the way in at
        // that end (photo 43241), at the others towards Terminal 1 (44077).
        let l = |t: f64| if code == "105" { from + to - t } else { t };
        if super::ka_maglev::wall(s, &x, form, under) {
            // Drawn there.
        } else if code == "106" {
            waves(s, &x, from, to, under);
        } else {
            let band = [
                [l(p - 5.), x(0.09), under + 0.35],
                [l(p), x(0.09), under + 0.35],
                [l(r), x(0.09), 0.6],
                [l(r), x(0.09), f + 0.3],
                [l(r - 3.4), x(0.09), f + 0.3],
                [l(p - 5.), x(0.09), -1.3],
            ];
            panel(s, Mat::BASE, band[0], band[1], band[4], band[5], BLUE);
            panel(s, Mat::BASE, band[1], band[2], band[3], band[4], BLUE);
            for (i, &v) in band.iter().enumerate() {
                bar(s, v, band[(i + 1) % band.len()], 0.05, 0xf0f2f2);
            }
            for e in [0.33, 0.66] {
                bar(
                    s,
                    [l(p - 5. + (5. + 7.2) * e * 0.4), x(0.1), under + 0.4],
                    [l(r - 3.4 * (1. - e) - 1.), x(0.1), f + 0.28],
                    0.03,
                    0xf0f2f2,
                );
            }
        }
        // Bright and royal blue panes under the name at Government Complex: photo 44078.
        if WEB_LOOK && code == "103" {
            for i in js::range(0., 4.) {
                for j in js::range(0., 3.) {
                    let color = if (i + j * 2.) % 4. == 1. { 0x2a3da6 } else { 0x5aa5d3 };
                    let y = under + (j + 0.5) * (-0.4 - under) / 3.;
                    mass(s, Mat::PAINT, r + 3.4 + i * 2.4, x(0.06), y, 0.03, (-0.4 - under) / 3. - 0.05, 2.34, color);
                }
            }
        }
        // Blue panes scattered over the cladding, with the name above them.
        if code == "104" {
            for i in (0..9).map(f64::from) {
                mass(
                    s,
                    Mat::PAINT,
                    r + 2.4 + i * 7. % 5. * 2.4,
                    x(0.06),
                    under + 0.43 + i * 5. % 5. * 0.95,
                    0.03,
                    0.86,
                    2.2,
                    if i % 2. != 0. { 0x9cc6df } else { 0xb9cbd8 },
                );
            }
        }
        let [t, y, wide, high] =
            super::ka_maglev::title(s).unwrap_or([if code == "106" { to - 9. } else { l(r + 7.) }, -1.25, 6.4, 1.28]);
        b.face(
            labels.exterior,
            along(s, t),
            c + k * (w + if WEB_LOOK { 0.14 } else { 0.2 }),
            y,
            wide,
            high,
            k * HALF,
            WHITE,
            0.,
        );
        // Giant V braces run from the piers to the eaves at Water Park.
        if code == "105" {
            for e in [-1., 1.] {
                for o in [0., 0.42] {
                    let foot = spot(s, [mid + e * 1.2, x(0.6 + o * 0.2), under - 1.2]);
                    let head = spot(s, [mid + e * 13., x(1.9 + o * 0.2), edge(mid + e * 13.) - 0.05]);
                    b.rod(Mat::BASE, foot, head, 0.36, 0xdadddd, 0.);
                }
            }
        }
        if code == "106" && k * dir > 0. {
            maglev_ramp(s, &x, p - 6.5, under, labels.entrance);
        } else {
            ways_in(s, form, k, w, under);
        }
    }
    if code == "104" {
        end_gallery(s, from, w, under);
    }
    maglev_ground(s, &q, w, from, to);
    super::ka_maglev::ends(s, form, &q, w, under);
    // White end walls close the concourse under the girders: photo 43805.
    if code != "102" {
        for t in [from, to] {
            panel(s, Mat::BASE, [t, q(-1., w), under], [t, q(1., w), under], [t, q(1., w), -2.12], [t, q(-1., w), -2.12], PANEL_PALE);
            for o in js::through(-3.6, 3.6, 1.8) {
                let t = t + if t < 0. { -0.02 } else { 0.02 };
                mass(s, Mat::STEEL, t, c + o, (under - 2.12) / 2., 0.025, -2.12 - under, 0.02, 0xa9afb1);
            }
        }
    }
    // End walls of the glazed stair rooms, clear of the running lines.
    for [t, e] in [[from, -1.], [to, 1.]] {
        for k in [-1., 1.] {
            let o = q(k, w);
            let i = q(k, c + 2.35);
            let n = 4.;
            panel(s, Mat::BASE, [t, o, under], [t, i, under], [t, i, f + 0.3], [t, o, f + 0.3], PANEL_PALE);
            panel(s, Mat::GLASS, [t, o, f + 0.3], [t, i, f + 0.3], [t, i, f + base], [t, o, f + base], 0x4f93c4);
            // The panes are a deep blue: photos 55573 and 8822. More sheets of the
            // same thin glass, as one of them hardly tints what lies behind.
            for l in [0.02, 0.04, 0.06, 0.08, 0.1] {
                let t = t - e * l;
                panel(s, Mat::GLASS, [t, o, f + 0.3], [t, i, f + 0.3], [t, i, f + base], [t, o, f + base], 0x154a8c);
            }
            for j in js::range_to(0., n) {
                mass(s, Mat::PAINT, t + e * 0.03, o + (i - o) * j / n, (f + 0.3 + f + base) / 2., 0.09, base - 0.3, 0.1, 0xe4e6e4);
            }
            for y in [f + 0.3, f + 1.8, f + 3.3] {
                mass(s, Mat::PAINT, t + e * 0.03, (o + i) / 2., y, js::abs(i - o), 0.08, 0.1, 0xe4e6e4);
            }
            // Joints of the tiles below the glass: photo 8822.
            for y in js::upto(under + 0.9, f, 0.9) {
                mass(s, Mat::STEEL, t + e * 0.02, (o + i) / 2., y, js::abs(i - o), 0.025, 0.02, 0xa9afb1);
            }
            for j in js::range(1., 6.) {
                mass(s, Mat::STEEL, t + e * 0.02, o + (i - o) * j / 6., (under + f + 0.3) / 2., 0.025, f + 0.3 - under, 0.02, 0xa9afb1);
            }
            // Room floor between the platform end and this wall.
            let end = if e < 0. { -18.6 } else { 18.6 };
            mass(s, Mat::CEMENT, (t + end) / 2., (o + i) / 2., f - 0.2, js::abs(o - i), 0.36, js::abs(t - end), 0xa7a9a7);
        }
    }
    panel(s, Mat::CEMENT, [from, q(-1., w), floor], [from, q(1., w), floor], [to, q(1., w), floor], [to, q(-1., w), floor], 0x9b9d9a);
    if floor < under {
        for t in [from, to] {
            panel(s, Mat::BASE, [t, q(-1., w), floor], [t, q(1., w), floor], [t, q(1., w), under], [t, q(-1., w), under], PANEL_PALE);
        }
    }
    for t in js::upto(from + 5., to - 2., (length - 10.) / 3.) {
        for k in [-1., 1.] {
            let low = ground(s, t, q(k, w - 2.4)) - 1.;
            b.pole(Mat::BASE, along(s, t), c + k * (w - 2.4), (low + floor) / 2., 0.62, floor - low, 0xb3b4b0);
        }
    }
}

/// Depth of the gallery across the end of Paradise City.
const GALLERY: f64 = 3.4;
/// The ways in on one side of the station, k along x. Exits, steps and bridges
/// are those of OpenStreetMap, straightened to run along the wall. Yongyu is not
/// on the map and follows photos 44044 and 44048.
fn ways_in(s: &Shed, form: &Form, k: f64, w: f64, under: f64) {
    let c = s.gap / 2.;
    let dir = s.b.course.dir;
    let &Form { from, to, .. } = form;
    let side = |x: f64| if dir > 0. { c + k * x } else { s.gap - (c + k * x) };
    // Metres out from the wall.
    let wall = |o: f64| side(w + 0.03 + o);
    let left = k * dir > 0.;
    let build = |place: &dyn Fn(f64, f64) -> [f64; 2], cross: bool, out: f64, lift: Option<[f64; 2]>, head: Head| {
        maglev_exit(s, &Way { place, cross, out, lift, head }, under, s.labels.entrance);
    };
    match &*s.st.stop.code {
        // Exits 2 and 3 beside the station, 1 and 4 at the ends of the bridges.
        "102" => {
            let near = crossing(from)[1] + 2.;
            let far = BRIDGE_END - 2.;
            let out = BRIDGE[0] - 0.6;
            build(&|a, o| [near - a, wall(o)], false, out, None, Head::Behind);
            build(&|a, o| [far + a, wall(o)], false, out, None, Head::Behind);
        }
        // Both flights climb towards Terminal 1. The road passes between them
        // and the walls, and a lift stands past each landing (44077).
        "103" => build(&|a, o| [-16. - a, wall(o)], false, 6.2, Some([3.45, 9.]), Head::Wall),
        // Exit 1 runs into the end of the station, exit 2 along its wall.
        "104" if left => {
            let head = from - GALLERY - 2.;
            build(&|a, o| [head + a, side(3.2 + o)], false, 0., Some([3.7, 8.]), Head::Behind);
        }
        "104" => build(&|a, o| [from - GALLERY + 2. - a, wall(o)], false, 1., None, Head::Beside),
        // The map has one way in, on the side of the road.
        "105" if left => build(&|a, o| [to - 2. + a, wall(o)], false, 2.4, None, Head::Wall),
        "105" => {}
        // Across the line, under the guideway, with the lift next to the wall.
        _ => build(&|a, o| [from - o, side(w - 4. - a)], true, 3., Some([-1.35, 1.55]), Head::Wall),
    }
}
/// A covered gallery across the end of Paradise City joins both ways in and the
/// lift to the doors under the guideway: photos 43801 and 43803.
fn end_gallery(s: &Shed, from: f64, w: f64, under: f64) {
    let c = s.gap / 2.;
    let (a, z) = (c - w - 1.18, c + 9.9);
    let n = 14.;
    let line = |t: f64| js::range_to(0., n).map(|i| [t, a + (z - a) * i / n]).collect::<Vec<_>>();
    gallery(s, under, &line(from - GALLERY), &line(from - 0.06), &|i| i % 3. == 1., &|side, [_, q]| {
        let o = q - c;
        if side == 0 { o > 3.2 && o < 9.8 } else { js::abs(o) < 2.8 }
    });
    mass(s, Mat::BASE, from - 0.04, c, under + 1.1, 5.6, 2.2, 0.06, 0x22292e);
    for o in [-2.8, -1.4, 0., 1.4, 2.8] {
        mass(s, Mat::PAINT, from - 0.08, c + o, under + 1.1, 0.07, 2.2, 0.06, 0xc9cecf);
    }
    for o in [-w + 1., 0., 8.8] {
        let (t, q) = (from - GALLERY / 2., c + o);
        let y = ground(s, t, q) - 1.;
        mass(s, Mat::CEMENT, t, q, (y + under - 0.5) / 2., 0.8, under - 0.5 - y, 0.8, 0xb3b4b0);
    }
}

/// Cladding laid in diamonds at Water Park: photos 43239 and 43240.
fn diamonds(s: &Shed, q: f64, from: f64, to: f64, under: f64) {
    let (top, w) = (-0.4, 0.03);
    let h = top - under;
    for t in js::upto(from, to - h, 1.7) {
        for k in [0., 1.] {
            let (low, high) = (t + k * h, t + (1. - k) * h);
            panel(s, Mat::STEEL, [low, q, under], [low + w, q, under], [high + w, q, top], [high, q, top], 0xa9afb1);
        }
    }
}
/// The glazing of Yongyu climbs and falls twice below a pale fret, with a
/// strip of windows near the ground: photo 44046.
fn waves(s: &Shed, x: &dyn Fn(f64) -> f64, from: f64, to: f64, under: f64) {
    // Heights were read as shares of the white wall between the sill and its foot.
    let wall = -0.4 - under;
    let high = |e: f64| -0.4 - wall * e;
    let l = wall * 0.17;
    let line = [(from + 1., 0.46), (-12.5, 0.46), (-8.6, 0.13), (-7., 0.13), (-3.6, 0.42), (-0.4, 0.13), (1.2, 0.13), (7.2, 0.68)]
        .map(|(t, e)| (t, high(e)));
    for (i, pair) in line.windows(2).enumerate() {
        let ((a, y), (c, v)) = (pair[0], pair[1]);
        panel(s, Mat::BASE, [a, x(0.09), y - l], [c, x(0.09), v - l], [c, x(0.09), v + l], [a, x(0.09), y + l], BLUE);
        for e in [-l, 0., l] {
            bar(s, [a, x(0.1), y + e], [c, x(0.1), v + e], if e != 0. { 0.06 } else { 0.03 }, 0xf0f2f2);
        }
        let n = js::max(1., js::round((c - a) / 1.6));
        for j in js::range_to(if i > 0 { 1. } else { 0. }, n) {
            let (t, m) = (a + (c - a) * j / n, y + (v - y) * j / n);
            bar(s, [t, x(0.1), m - l], [t, x(0.1), m + l], 0.03, 0xf0f2f2);
        }
    }
    let (sill, head) = (high(0.86), high(0.5));
    mass(s, Mat::BASE, to - 9., x(0.09), (sill + head) / 2., 0.04, head - sill, 10., BLUE);
    for i in js::range_to(0., 6.) {
        mass(s, Mat::PAINT, to - 14. + i * 10. / 6., x(0.11), (sill + head) / 2., 0.04, head - sill, 0.06, 0xf0f2f2);
    }
    for y in [sill, (sill + head) / 2., head] {
        mass(s, Mat::PAINT, to - 9., x(0.11), y, 0.04, 0.07, 10.1, 0xf0f2f2);
    }
    // One turn of the fret takes a metre.
    let low = s.f - 0.62;
    let tone = 0xb4bdc3;
    for t in js::upto(from + 0.4, -10., 1.) {
        for (a, c, y) in [(0., 1., 0.), (0.12, 0.8, 0.7), (0.34, 0.6, 0.24), (0.34, 0.8, 0.47)] {
            mass(s, Mat::PAINT, t + (a + c) / 2., x(0.1), low + y, 0.02, 0.07, c - a, tone);
        }
        for (a, y, v) in [(0.12, 0., 0.7), (0.8, 0.47, 0.7), (0.34, 0.24, 0.47)] {
            mass(s, Mat::PAINT, t + a, x(0.1), low + (y + v) / 2., 0.02, v - y, 0.07, tone);
        }
    }
}

/// The roof at the car park: a flat oval disc with a thick rounded rim and a
/// band of blue glass rising from it to the flat top. Photos 55573 and 19373.
fn disc(s: &Shed, form: &Form) {
    let c = s.gap / 2.;
    let dir = s.b.course.dir;
    let low = s.f + form.base;
    let long = 29.;
    let m = 44.;
    let half = (form.half)(0.);
    let at = |i: f64, out: f64, y: f64| {
        let e = i / m * PI * 2.;
        let x = (half + out) * js::sin(e);
        [(long + out) * js::cos(e), if dir > 0. { c + x } else { s.gap - (c + x) }, low + y]
    };
    // The deck fills the walls below, as far as the disc reaches over them.
    let inner = |i: f64| {
        let e = i / m * PI * 2.;
        let u = long * js::cos(e);
        let v = half * js::sin(e);
        let k = js::min(js::min(0.97, 25. / js::max(0.01, js::abs(u))), 9.4 / js::max(0.01, js::abs(v)));
        [u * k, across(s, c + v * k), low]
    };
    const RIM: [(f64, f64, u32); 6] = [
        (-0.2, 0., 0xb4b8b9),
        (0.55, 0.3, 0xcfd3d4),
        (0.85, 0.85, 0xdfe2e2),
        (0.55, 1.35, 0xe4e7e7),
        (-0.5, 1.7, 0xd2d7d9),
        (-2.4, 1.9, 0),
    ];
    let peak = [0., across(s, c), low + 3.25];
    let middle = [0., across(s, c), low];
    for i in js::range(0., m) {
        for pair in RIM.windows(2) {
            let ((u, y, color), (v, h, _)) = (pair[0], pair[1]);
            panel(s, Mat::BASE, at(i, u, y), at(i + 1., u, y), at(i + 1., v, h), at(i, v, h), color);
        }
        panel(s, Mat::BASE, at(i, -2.4, 1.9), at(i + 1., -2.4, 1.9), at(i + 1., -4.6, 3.1), at(i, -4.6, 3.1), 0x2b72b4);
        bar(s, at(i, -2.4, 1.93), at(i, -4.6, 3.13), 0.05, 0xe6eaeb);
        panel(s, Mat::BASE, at(i, -4.6, 3.1), at(i + 1., -4.6, 3.1), peak, peak, 0xc3c9cc);
        // Pale eaves, and the brown deck between the skylights over the platforms.
        panel(s, Mat::PAINT, at(i, -0.2, 0.), at(i + 1., -0.2, 0.), inner(i + 1.), inner(i), tint(LINING, 2.6));
        panel(s, Mat::PAINT, inner(i), inner(i + 1.), middle, middle, tint(SOFFIT, 1.7));
    }
    // The glazed rooms at the four corners stand out from under the disc.
    let w = js::max_of(s.aprons.iter().map(|p| p.right)) - c;
    for t in [form.from + 4., form.to - 4.] {
        for k in [-1., 1.] {
            mass(s, Mat::BASE, t, across(s, c + k * (w - 2.6)), low + 0.09, 5.4, 0.16, 8.2, 0xc9cdce);
        }
    }
}

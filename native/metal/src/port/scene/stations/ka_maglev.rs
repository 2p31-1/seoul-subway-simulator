//! What still differed from the photographs at the stops of the airport maglev
//! 103 to 106: the clad portal round the tracks at Government Complex, the
//! stepped glazing with its glass shaft on the long walls, the green roof
//! terraces at the ends of Paradise City and Water Park, and the long dark
//! strips in the floor of Water Park. Shapes are read off the photographs named
//! at each piece. Sizes are estimates scaled to the walls of the model.
use super::arex_hall_parts::{bar, bar_in, ground, mass, panel, pillar};
use super::arex_parts::Shed;
use super::maglev::Form;
use crate::course::Platform;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::Batch;
use crate::scene::turnout::platform_access;

const PALE: u32 = 0xe6e8e7;
const FRAME: u32 = 0xf0f2f2;
const JOINT: u32 = 0xa9afb1;
const BLUE: u32 = 0x3f86bd;
const DEEP: u32 = 0x24506e;
/// A point of an outline: metres along the wall, then the height.
type Mark = [f64; 2];

/// Height of an outline at t. Its points run in the order of t.
fn level(line: &[Mark], t: f64) -> f64 {
    for w in line.windows(2) {
        let ([a, y], [c, v]) = (w[0], w[1]);
        if t <= c {
            return y + (v - y) * js::min(1., js::max(0., (t - a) / (c - a)));
        }
    }
    line[line.len() - 1][1]
}
/// Glazing between two outlines that start and end at the same t.
fn glazing(s: &Shed, x: &dyn Fn(f64) -> f64, high: &[Mark], low: &[Mark], sill: f64, colour: u32) {
    let mut cuts: Vec<f64> = high.iter().chain(low).map(|p| p[0]).collect();
    js::sort_by(&mut cuts, |a, b| a - b);
    for w in cuts.windows(2) {
        let (a, c) = (w[0], w[1]);
        if c - a < 0.01 {
            continue;
        }
        let (y, v) = (level(low, a), level(low, c));
        panel(s, Mat::BASE, [a, x(0.09), y], [c, x(0.09), v], [c, x(0.09), level(high, c)], [a, x(0.09), level(high, a)], colour);
        // The cladding rises above the sill of the platform below the glass.
        if y > sill || v > sill {
            let (y, v) = (js::max(sill, y), js::max(sill, v));
            panel(s, Mat::BASE, [a, x(0.08), sill - 0.1], [c, x(0.08), sill - 0.1], [c, x(0.08), v], [a, x(0.08), y], PALE);
        }
    }
    for line in [high, low] {
        for w in line.windows(2) {
            bar(s, [w[0][0], x(0.12), w[0][1]], [w[1][0], x(0.12), w[1][1]], 0.09, FRAME);
        }
    }
    let (from, to) = (low[0][0], low[low.len() - 1][0]);
    let n = js::max(1., js::round((to - from) / 1.6));
    for i in js::range_to(0., n) {
        let t = from + (to - from) * i / n;
        bar(s, [t, x(0.11), level(low, t)], [t, x(0.11), level(high, t)], 0.03, FRAME);
    }
}
/// The glazed lift shaft that stands before the wall, from near its foot to the eaves.
fn shaft(s: &Shed, x: &dyn Fn(f64) -> f64, t: f64, wide: f64, out: f64, low: f64, high: f64) {
    let (y, h) = ((low + high) / 2., high - low);
    mass(s, Mat::BASE, t, x(out / 2.), y, out - 0.08, h, wide - 0.08, 0x3b7ea6);
    mass(s, Mat::GLASS, t, x(out / 2.), y, out, h, wide, 0x4b95bd);
    for e in [-1., 1.] {
        mass(s, Mat::BASE, t + e * wide / 2., x(out), y, 0.14, h, 0.14, FRAME);
    }
    let n = js::max(2., js::round(h / 1.25));
    for i in js::range_to(0., n) {
        mass(s, Mat::BASE, t, x(out / 2.), low + h * i / n, out + 0.08, 0.1, wide + 0.08, FRAME);
    }
    mass(s, Mat::BASE, t, x(out / 2.), high + 0.1, out + 0.16, 0.3, wide + 0.16, 0xd3d8da);
}
/// The strip of windows of the ticket hall.
fn windows(s: &Shed, x: &dyn Fn(f64) -> f64, [a, z]: Mark, [low, high]: Mark) {
    let (t, y) = ((a + z) / 2., (low + high) / 2.);
    mass(s, Mat::BASE, t, x(0.09), y, 0.04, high - low, z - a, DEEP);
    let n = js::max(1., js::round((z - a) / 1.6));
    for i in js::range_to(0., n) {
        mass(s, Mat::PAINT, a + (z - a) * i / n, x(0.11), y, 0.04, high - low, 0.05, 0x9fb6c2);
    }
    for v in [low, low + (high - low) * 0.3, high] {
        mass(s, Mat::PAINT, t, x(0.11), v, 0.04, 0.07, z - a + 0.1, FRAME);
    }
}
/// The glazing on one long wall. `x` counts out from the wall. False where the
/// older drawing holds.
pub fn wall(s: &Shed, x: &dyn Fn(f64) -> f64, form: &Form, under: f64) -> bool {
    if WEB_LOOK {
        return false;
    }
    let sill = s.f + 0.3;
    let eaves = s.f + form.base - 0.35;
    // Heights as shares of the white wall, counted down from the platform sill.
    let h = sill - under;
    let y = |e: f64| js::min(eaves, sill - h * e);
    match &*s.st.stop.code {
        "103" => complex(s, x, sill, eaves, under),
        // Photos 43240 and 43241: flat beside the shaft, then two steps down.
        "105" => {
            let high = [[6., eaves], [10.9, eaves], [15.8, sill + 1.3], [17.5, sill + 0.4], [22.2, sill - 0.2]];
            let low = [[6., sill + 0.65], [10.8, sill + 0.6], [16., sill - 1.2], [17.6, sill - 1.5], [22.2, sill - 2.6]];
            glazing(s, x, &high, &low, sill, BLUE);
            windows(s, x, [6., 19.6], [sill - 5.2, sill - 3.1]);
            shaft(s, x, 4.9, 2.3, 0.24, under + 0.5, eaves);
        }
        // Photos 18957, 44047, 44048, 44052, 44053 and 44059: the glass climbs
        // steadily from the terminal end to the shaft.
        "106" => {
            let high = [[-25.6, y(0.28)], [-19.5, y(0.28)], [-12.5, y(-0.05)], [-8.2, y(-0.055)], [0.8, y(-0.43)], [8.3, y(-0.45)]];
            let low = [[-25.6, y(0.59)], [-20., y(0.59)], [-16.3, y(0.43)], [-14., y(0.43)], [1.6, y(-0.056)], [8.3, y(-0.07)]];
            glazing(s, x, &high, &low, sill, BLUE);
            windows(s, x, [-9.6, 8.3], [y(0.73), y(0.37)]);
            shaft(s, x, 9.6, 2.6, 0.8, under + 0.9, eaves);
            fret(s, x, -25.4, -17., sill - 0.95);
            fret(s, x, 11.4, 25., sill - 0.95);
        }
        _ => return false,
    }
    true
}
/// The pale fret below the sill of Yongyu. One turn takes a metre.
fn fret(s: &Shed, x: &dyn Fn(f64) -> f64, from: f64, to: f64, low: f64) {
    let tone = 0xb4bdc3;
    for t in js::upto(from, to - 0.9, 1.) {
        for (a, c, y) in [(0., 1., 0.), (0.12, 0.8, 0.7), (0.34, 0.6, 0.24), (0.34, 0.8, 0.47)] {
            mass(s, Mat::PAINT, t + (a + c) / 2., x(0.1), low + y, 0.02, 0.07, c - a, tone);
        }
        for (a, y, v) in [(0.12, 0., 0.7), (0.8, 0.47, 0.7), (0.34, 0.24, 0.47)] {
            mass(s, Mat::PAINT, t + a, x(0.1), low + (y + v) / 2., 0.02, v - y, 0.07, tone);
        }
    }
}
/// Government Complex: glass from the shaft down to the terminal end, royal blue
/// panes in it, and pale blue panes in a wide V on the white wall. Photos 19166
/// and 44077.
fn complex(s: &Shed, x: &dyn Fn(f64) -> f64, sill: f64, eaves: f64, under: f64) {
    let foot = under + 0.9;
    let high = [[-15.6, sill - 2.6], [-13.4, sill - 0.6], [-11., sill - 0.3], [-5.6, eaves], [-1.2, eaves]];
    let low = [[-15.6, foot], [-1.2, foot]];
    glazing(s, x, &high, &low, sill, DEEP);
    for v in [foot + 1.4, foot + 2.8] {
        bar(s, [-15.2, x(0.11), v], [-1.2, x(0.11), v], 0.03, FRAME);
    }
    for i in js::range(0., 5.) {
        mass(s, Mat::PAINT, -2.1 - i * 1.6, x(0.12), sill - 3.4 + i * 0.5, 0.03, 0.46, 1.5, 0x2a3da6);
    }
    shaft(s, x, 0.1, 2.6, 0.8, foot, eaves);
    for (t, down) in [(3.2, 2.6), (5.2, 3.2), (7.2, 3.9), (9.2, 4.6), (11.2, 5.3), (13.2, 5.3), (15.2, 4.6), (17.2, 4.2), (19.2, 3.7)] {
        mass(s, Mat::PAINT, t, x(0.07), sill - down, 0.03, 0.66, 1.7, 0x9fc3dc);
    }
}
/// Middle, height, width and depth of the name on the long wall, beside the shaft.
pub fn title(s: &Shed) -> Option<[f64; 4]> {
    if WEB_LOOK {
        return None;
    }
    let sill = s.f + 0.3;
    match &*s.st.stop.code {
        "103" => Some([-4.3, sill - 0.75, 5., 1.]),
        "105" => Some([9.1, sill - 0.35, 5., 1.]),
        "106" => Some([5.4, sill - 0.35, 5., 1.]),
        _ => None,
    }
}

/// What stands beyond the ends of the halls. q(k, o) is o metres from the middle.
pub fn ends(s: &Shed, form: &Form, q: &dyn Fn(f64, f64) -> f64, w: f64, under: f64) {
    if WEB_LOOK {
        return;
    }
    match &*s.st.stop.code {
        "103" => portal(s, form, q, under),
        "104" => terrace(s, q, w, form.to, 1., 8.5),
        "105" => terrace(s, q, w, form.from, -1., 10.),
        _ => {}
    }
}
/// The clad portal at the terminal end of Government Complex: two legs that
/// spread out to the full width of the roof round one opening for both tracks.
/// Photos 8837, 8838, 8839, 44110, 44130, 44131, 55582, 55583 and 55719.
fn portal(s: &Shed, form: &Form, q: &dyn Fn(f64, f64) -> f64, under: f64) {
    let front = form.from - 3.7;
    let back = front + 1.;
    let clear = s.gap / 2. + 2.35;
    let radius = 1.8;
    let head = s.f + form.base - 0.75;
    let low = under - 1.;
    let reach = (form.half)(front) - 0.1;
    let roof = |o: f64| s.f + form.base + form.rise * (1. - js::pow(js::min(1., o / 12.), 2.)) - 0.03;
    let inner = |y: f64| {
        let e = js::max(0., y - (head - radius));
        clear - radius + js::sqrt(js::max(0., radius * radius - e * e))
    };
    let outer = |y: f64| {
        let e = js::min(1., js::max(0., (y - low) / (roof(12.) - low)));
        clear + 3.4 + (reach - clear - 3.4) * js::pow(e, 2.8)
    };
    let rows = 18.;
    let at = |i: f64| low + (head - low) * i / rows;
    for k in [-1., 1.] {
        for i in js::range(0., rows) {
            let (y, v) = (at(i), at(i + 1.));
            for t in [front, back] {
                panel(s, Mat::BASE, [t, q(k, inner(y)), y], [t, q(k, outer(y)), y], [t, q(k, outer(v)), v], [t, q(k, inner(v)), v], PALE);
            }
            for edge in [&inner as &dyn Fn(f64) -> f64, &outer] {
                panel(s, Mat::BASE, [front, q(k, edge(y)), y], [back, q(k, edge(y)), y], [back, q(k, edge(v)), v], [front, q(k, edge(v)), v], 0xd9dcdb);
            }
            if i % 2. == 1. {
                bar(s, [front - 0.01, q(k, inner(v)), v], [front - 0.01, q(k, outer(v)), v], 0.012, JOINT);
            }
        }
        // Joints that follow the spread of the leg.
        for e in [0.33, 0.67] {
            for i in js::range(0., rows / 2.) {
                let point = |y: f64| [front - 0.01, q(k, inner(y) + (outer(y) - inner(y)) * e), y];
                bar(s, point(at(i * 2.)), point(at(i * 2. + 2.)), 0.012, JOINT);
            }
        }
        // The lintel, from the middle out to the tips under the eaves.
        let n = 10.;
        for j in js::range(0., n) {
            let (o, p) = (reach * j / n, reach * (j + 1.) / n);
            // Beyond the leg the lower edge carries its curve on up to the tip.
            let spread = |o: f64| js::pow(js::max(0., (o - clear - 3.4) / (reach - clear - 3.4)), 1. / 2.8);
            let low = |o: f64| js::min(roof(o), js::max(head, low + (roof(12.) - low) * spread(o)));
            for t in [front, back] {
                panel(s, Mat::BASE, [t, q(k, o), low(o)], [t, q(k, p), low(p)], [t, q(k, p), roof(p)], [t, q(k, o), roof(o)], PALE);
            }
            if p > outer(head) {
                panel(s, Mat::BASE, [front, q(k, o), low(o)], [back, q(k, o), low(o)], [back, q(k, p), low(p)], [front, q(k, p), low(p)], 0xd9dcdb);
            }
        }
        let flat = clear - radius;
        panel(s, Mat::BASE, [front, q(k, 0.), head], [back, q(k, 0.), head], [back, q(k, flat), head], [front, q(k, flat), head], 0xcfd3d2);
        // The leg stands on the ground beside the road.
        let o = clear + 1.7;
        let foot = ground(s, (front + back) / 2., q(k, o)) - 1.;
        mass(s, Mat::BASE, (front + back) / 2., q(k, o), (foot + low) / 2., 1.2, low - foot, 0.9, 0xb3b4b0);
    }
}
/// A roof with green waterproofing beside each track where the hall ends, behind
/// a white parapet with a rail. Photos 8808, 43792, 43793 and 55706 at Paradise
/// City, 8827, 43244, 43245 and 55631 at Water Park.
fn terrace(s: &Shed, q: &dyn Fn(f64, f64) -> f64, w: f64, end: f64, way: f64, long: f64) {
    let (near, far) = (s.gap / 2. + 2.35, w + 1.);
    let (deck, top, base) = (-1.3, -0.75, -4.2);
    let wide = far - near;
    let n = js::round(long / 2.);
    let l = long / n;
    for k in [-1., 1.] {
        let m = q(k, (near + far) / 2.);
        for i in js::range(0., n) {
            let t = end + way * (i + 0.5) * l;
            mass(s, Mat::BASE, t, m, (base + deck) / 2., wide, deck - base, l + 0.01, PALE);
            mass(s, Mat::PAINT, t, m, deck + 0.02, wide - 0.3, 0.04, l + 0.01, 0x24803f);
            for o in [near + 0.12, far - 0.12] {
                mass(s, Mat::BASE, t, q(k, o), (deck + top) / 2., 0.24, top - deck, l + 0.01, PALE);
            }
            for y in js::upto(base + 0.95, deck, 0.95) {
                mass(s, Mat::STEEL, t, q(k, far + 0.01), y, 0.02, 0.025, l, JOINT);
            }
            mass(s, Mat::STEEL, t + l / 2., q(k, far + 0.01), (base + top) / 2., 0.02, top - base, 0.025, JOINT);
        }
        let last = end + way * (long - 0.12);
        mass(s, Mat::BASE, last, m, (deck + top) / 2., wide, top - deck, 0.24, PALE);
        // The rail stands on the outer and the far parapet.
        let (a, z) = (end + way * 1., last);
        for h in [0.35, 0.7] {
            bar_in(s, Mat::STEEL, [a, q(k, far - 0.12), top + h], [z, q(k, far - 0.12), top + h], 0.025, 0xb4babc);
            bar_in(s, Mat::STEEL, [z, q(k, near + 0.12), top + h], [z, q(k, far - 0.12), top + h], 0.025, 0xb4babc);
        }
        for i in js::range_to(0., 5.) {
            let t = a + (z - a) * i / 5.;
            bar_in(s, Mat::STEEL, [t, q(k, far - 0.12), top], [t, q(k, far - 0.12), top + 0.7], 0.022, 0xb4babc);
            let o = q(k, near + 0.12 + (wide - 0.24) * i / 5.);
            bar_in(s, Mat::STEEL, [z, o, top], [z, o, top + 0.7], 0.022, 0xb4babc);
        }
        let (t, o) = (end + way * (long - 2.), q(k, (near + far) / 2.));
        pillar(s, Mat::BASE, t, o, ground(s, t, o) - 1., base, 0.55, 0xb3b4b0);
    }
}

/// Long dark strips lie across the floor of Water Park and Yongyu, every second
/// row moved over: photos 43214, 43223, 43224, 43229 and 43231, 6505, 6508 and 6513.
#[allow(clippy::too_many_arguments)]
pub fn strips(b: &Batch, st: &Platform, a: f64, z: f64, [track, wall, m]: [f64; 3], k: f64, f: f64) {
    let long = 1.25;
    let access = platform_access(&b.course, st);
    for (i, d) in js::upto(a + 1.1, z - 0.6, 0.9).enumerate() {
        let stagger = if i % 2 == 0 { 0. } else { 0.75 };
        for j in js::range(0., 3.) {
            let x = track + k * (1.75 + j * 2.1 + stagger);
            let stairs = js::abs(x - m) < 1.3 + long / 2. && js::abs(d - access) < 9.6;
            // None lies under the guiding path or the wall.
            let path = js::abs(x - wall + k * 1.45) < 0.2 + long / 2.;
            if stairs || path || k * (wall - x) < 0.4 + long / 2. {
                continue;
            }
            b.box_(Mat::BASE, d, x, f + 0.004, long, 0.012, 0.2, 0x45474a);
        }
    }
}

//! `src/scene/stations/nine-ceiling.ts`.
use crate::geom::vector::Vector3;
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::{Batch, P, P3, ProfilePoint};

/// Inside of a ticket hall.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub left: f64,
    pub right: f64,
    pub a: f64,
    pub z: f64,
    pub gate: f64,
    pub y: f64,
    pub top: f64,
}
/// Tells by distance and side where the ordinary lamps are left out.
pub type Skip = Box<dyn Fn(f64, f64) -> bool>;

/// Place on a circle round (d, x), `i` of `n` steps along it.
pub fn round(b: &Batch, d: f64, x: f64, i: f64, n: f64, r: f64, h: f64) -> Vector3 {
    let t = i * 2. * PI / n;
    b.coord(d + js::cos(t) * r, x + js::sin(t) * r, h)
}
/// Flat ring or disc round (d, x) at height h.
#[allow(clippy::too_many_arguments)]
pub fn annulus(b: &Batch, key: Mat, d: f64, x: f64, h: f64, inner: f64, outer: f64, color: u32, n: f64) {
    let p = |i: f64, r: f64| round(b, d, x, i, n, r, h);
    for i in js::range(0., n) {
        b.quad(key, p(i, inner), p(i, outer), p(i + 1., outer), p(i + 1., inner), color, 1.);
    }
}
/// Upright band round (d, x).
#[allow(clippy::too_many_arguments)]
fn hoop(b: &Batch, key: Mat, d: f64, x: f64, low: f64, high: f64, r: f64, color: u32, n: f64) {
    let p = |i: f64, h: f64| round(b, d, x, i, n, r, h);
    for i in js::range(0., n) {
        b.quad(key, p(i, low), p(i + 1., low), p(i + 1., high), p(i, high), color, 1.);
    }
}

/// Ticket halls of Line 9 with a ceiling of their own. Sizes and places are
/// estimated from the columns. Returns where the ordinary lamps are left out.
pub fn nine_ceiling(b: &Batch, id: &str, &Room { left, right, a, z, gate, y, top }: &Room) -> Option<Skip> {
    let mid = (left + right) / 2.;
    let wide = right - left;
    match id {
        "928" => {
            // Samseong Jungang: bright bars cross each other in a long tray between
            // two pale beams. Photos 18715, 32338 and 33800.
            let half = js::min(2.6, wide * 0.26);
            let (p, q) = (a + 1., z - 1.);
            for s in [-1., 1.] {
                let beam = [
                    P(mid + s * half, top),
                    P(mid + s * half, top - 0.16),
                    P(mid + s * (half + 0.34), top - 0.16),
                    P(mid + s * (half + 0.34), top),
                ];
                b.sweep(Mat::BASE, p, q, &beam, 0xe9e9e5, 1., 3.2);
            }
            for (i, d) in js::upto(p + 0.9, q - 1.2, 1.25).enumerate() {
                let odd = (i % 2) as f64;
                let slant = (if i % 2 == 1 { -1. } else { 1. }) * (0.55 + 0.35 * (i % 3) as f64 / 2.);
                let len = js::hypot(&[half * 2. - 0.1, slant * 2.]);
                b.box_r(Mat::LAMP, d, mid, top - 0.05 - 0.012 * odd, len, 0.03, 0.16, 0xf0f5ff, js::atan2(slant, half), 0., 0.);
                if i % 4 == 1 {
                    b.box_(Mat::LAMP, d + 0.5, mid, top - 0.075, half * 2., 0.03, 0.07, 0xf0f5ff);
                }
            }
            Some(Box::new(move |_, x| js::abs(x - mid) < half + 0.5))
        }
        "929" | "934" => {
            // Bongeunsa and Songpanaru: a wide ring of light over a dark ring in the
            // floor. Photos 19279, 28159 and 39197, and 19276 and 30180.
            let r = js::min(js::min(4.1, wide / 2. - 0.5), (z - gate) / 2. - 0.6);
            let d = (gate + z) / 2. + 0.4;
            let temple = id == "929";
            if r < 1.6 {
                return None;
            }
            let h = top - 0.2;
            let belt = if temple { 0.75 } else { 0.5 };
            annulus(b, Mat::STRIP, d, mid, h, r - belt, r - 0.08, 0xf3f7fb, 32.);
            hoop(b, Mat::LIGHT, d, mid, h - 0.02, top, r, 0xdfe0dc, 32.);
            hoop(b, Mat::LIGHT, d, mid, h - 0.02, top, r - belt - 0.06, 0xc9cac7, 32.);
            annulus(b, Mat::LIGHT, d, mid, h - 0.02, r - 0.08, r, 0xe6e7e3, 32.);
            annulus(b, Mat::LIGHT, d, mid, h - 0.02, r - belt - 0.06, r - belt, 0xe6e7e3, 32.);
            // The ring is divided into short panes, and a smaller light sits inside it.
            for i in js::range(0., 48.) {
                let e = |k: f64| round(b, d, mid, i, 48., k, h - 0.006);
                b.rod(Mat::BASE, e(r - belt), e(r - 0.08), 0.008, 0x9a9d9e, 0.);
            }
            annulus(b, Mat::STRIP, d, mid, top - 0.02, 0., r * 0.36, 0xeef3f8, 24.);
            hoop(b, Mat::LIGHT, d, mid, top - 0.1, top, r * 0.36, 0xd9dad6, 24.);
            let floor = y + 0.012;
            annulus(b, Mat::PAINT, d, mid, floor, r - 0.25, r + 0.3, if temple { 0x34373b } else { 0x3f4246 }, 32.);
            if temple {
                for s in [-1., 1.] {
                    b.box_(Mat::PAINT, d + s * (r * 0.62), mid, floor - 0.004, 0.34, 0.008, r * 0.72, 0x34373b);
                }
            } else {
                annulus(b, Mat::PAINT, d, mid, floor - 0.002, 0., r - 0.25, 0x74645a, 32.);
            }
            Some(Box::new(move |u, x| js::hypot(&[u - d, x - mid]) < r + 0.5))
        }
        "926" => {
            // Eonju: a round light with thin ribs hugs one column, over pale
            // rings in the floor. Photos 25031, 25232 and 34756.
            let d = gate + 10.9;
            let x = left + wide * 0.34;
            let r = js::min(js::min(2.7, x - left - 0.6), z - d - 0.4);
            if r < 1.6 {
                return None;
            }
            annulus(b, Mat::STRIP, d, x, top - 0.03, 0.5, r - 0.1, 0xe9f4f6, 32.);
            hoop(b, Mat::LIGHT, d, x, top - 0.2, top, r, 0xd5d7d5, 32.);
            annulus(b, Mat::LIGHT, d, x, top - 0.2, r - 0.1, r, 0xe4e6e3, 32.);
            hoop(b, Mat::LIGHT, d, x, top - 0.2, top, r - 0.1, 0xeef0ee, 32.);
            for i in js::range(0., 32.) {
                let e = |k: f64| round(b, d, x, i, 32., k, top - 0.045);
                b.rod(Mat::BASE, e(0.55), e(r - 0.1), 0.012, 0xaebcbf, 0.);
            }
            for k in [1.25, r - 0.35] {
                annulus(b, Mat::PAINT, d, x, y + 0.012, k - 0.13, k + 0.13, 0xdadad4, 32.);
            }
            Some(Box::new(move |u, v| js::hypot(&[u - d, v - x]) < r + 0.4))
        }
        "936" => {
            // Olympic Park: thin pale hoops of three sizes hang
            // under the ceiling outside the gates. Photo 32621.
            for (i, d) in js::upto(gate + 3. + 0.9, z - 2.4, 1.75).enumerate() {
                for (k, x) in js::upto(left + 1.7 + (i % 2) as f64 * 1.1, right - 1.6, 2.5).enumerate() {
                    let r = [1.35, 0.85, 1.1][(i + k) % 3];
                    let h = top - 0.3 + 0.05 * ((i + k) % 2) as f64;
                    if d + r > z - 0.2 {
                        continue;
                    }
                    annulus(b, Mat::LIGHT, d, x, h, r - 0.13, r, 0xe3e4ec, 20.);
                    hoop(b, Mat::LIGHT, d, x, h, h + 0.09, r, 0xf0f0f4, 20.);
                    hoop(b, Mat::LIGHT, d, x, h, h + 0.09, r - 0.13, 0xc9cad6, 20.);
                    for s in [-1., 1.] {
                        let at = |h: f64| b.coord(d, x + s * (r - 0.06), h);
                        b.rod(Mat::STEEL, at(h + 0.09), at(top), 0.006, 0x9a9d9e, 0.);
                    }
                }
            }
            None
        }
        "937" => {
            // Dunchon Oryun: pale sheets hang in waves across the hall under a dark
            // soffit with bare tubes. Photos 23957, 30176 and 32299.
            let n = js::max(8., js::round(wide / 1.1));
            for (i, d) in js::upto(a + 0.5, z - 0.3, 0.85).enumerate() {
                let color = if i % 2 == 1 { 0xe9e9e4 } else { 0xdddeda };
                let i = i as f64;
                let at = |k: f64| {
                    let x = left + 0.05 + (wide - 0.1) * k / n;
                    let t = x * 0.95 + i * 0.55;
                    (d + 0.16 * js::sin(x * 0.7 + i * 0.3), x, top - 0.36 - 0.13 * js::sin(t))
                };
                for k in js::range(0., n) {
                    let (p, q) = (at(k), at(k + 1.));
                    let high = |(d, x, _): (f64, f64, f64)| b.coord(d + 0.1, x, top - 0.07);
                    b.quad(Mat::LIGHT, b.coord(p.0, p.1, p.2), b.coord(q.0, q.1, q.2), high(q), high(p), color, 1.);
                }
            }
            None
        }
        _ => None,
    }
}

/// Express Bus Terminal: a barrel vault of overlapping shells over the hall,
/// with a fat rounded cornice and a light behind it on both sides. Photos
/// 26162 and 28350. The height is an estimate held down by the ground above.
pub fn nine_vault(b: &Batch, left: f64, right: f64, from: f64, to: f64, top: f64, high: f64) {
    let n = 18.;
    let mid = (left + right) / 2.;
    let half = (right - left) / 2. - 0.75;
    let foot = top + 0.62;
    let rise = high - 0.06 - foot;
    let arch = |d: f64, i: f64, drop: f64| {
        let t = PI * i / n;
        b.coord(d, mid - js::cos(t) * (half - drop * 0.5), foot + js::pow(js::sin(t), 0.86) * (rise - drop))
    };
    let bays = js::max(3., js::round((to - from) / 1.9));
    let step = (to - from) / bays;
    for k in js::range(0., bays) {
        let u = from + k * step;
        let v = u + step;
        for i in js::range(0., n) {
            b.quad(Mat::BASE, arch(u, i, 0.5), arch(v, i, 0.), arch(v, i + 1., 0.), arch(u, i + 1., 0.5), 0xd9d9d5, 1.);
            // The gap between two shells glows towards those who leave the gates.
            if k < bays - 1. {
                b.quad(Mat::LIGHT, arch(v, i, 0.5), arch(v, i, 0.34), arch(v, i + 1., 0.34), arch(v, i + 1., 0.5), 0xe9eae8, 1.);
                b.quad(Mat::STRIP, arch(v, i, 0.34), arch(v, i, 0.), arch(v, i + 1., 0.), arch(v, i + 1., 0.34), 0xc9ced2, 1.);
            }
        }
    }
    for (x, s) in [(left, 1.), (right, -1.)] {
        let mut line: Vec<ProfilePoint> = vec![P(x, top)];
        line.extend(js::range(0., 8.).map(|i| {
            let t = -PI / 2. + PI * i / 7.;
            P(x + s * (0.42 + 0.42 * js::cos(t)), top + 0.42 + 0.42 * js::sin(t))
        }));
        line.push(P(x + s * 0.1, top + 0.84));
        b.sweep(Mat::BASE, from, to, &line, 0xb9bcbd, 1., 3.2);
        for d in js::upto(from + 1.9, to - 0.3, 1.9) {
            b.box_(Mat::STEEL, d, x + s * 0.845, top + 0.42, 0.012, 0.5, 0.03, 0x7d8386);
        }
        b.sweep(Mat::STRIP, from + 0.1, to - 0.1, &[P(x + s * 0.3, top + 0.86), P(x + s * 0.55, top + 0.86)], 0xf2f8ff, 1., 3.2);
    }
}

/// Distance and side.
type Spot = [f64; 2];
/// Low stone kerb round a bed of soil with palms and low plants.
fn bed(b: &Batch, y: f64, line: &[Spot], plants: &[[f64; 3]], stone: u32) {
    let n = line.len();
    let cd = line.iter().fold(0., |s, p| s + p[0]) / n as f64;
    let cx = line.iter().fold(0., |s, p| s + p[1]) / n as f64;
    let shrink = |&[d, x]: &Spot| {
        let l = js::hypot(&[d - cd, x - cx]);
        let k = js::max(0., 1. - 0.2 / l);
        [cd + (d - cd) * k, cx + (x - cx) * k]
    };
    let inner: Vec<Spot> = line.iter().map(shrink).collect();
    let at = |[d, x]: Spot, h: f64| b.coord(d, x, y + h);
    for i in 0..n {
        let j = (i + 1) % n;
        b.quad(Mat::BASE, at(line[i], 0.), at(line[j], 0.), at(line[j], 0.4), at(line[i], 0.4), stone, 1.);
        b.quad(Mat::BASE, at(line[i], 0.4), at(line[j], 0.4), at(inner[j], 0.4), at(inner[i], 0.4), stone, 1.);
        let middle = b.coord(cd, cx, y + 0.36);
        b.quad(Mat::BASE, at(inner[i], 0.33), at(inner[j], 0.33), middle, middle, 0x4a3b2f, 1.);
    }
    for (i, &[d, x, h]) in plants.iter().enumerate() {
        plant(b, d, x, y + 0.34, h, i);
    }
}
const GREENS: [u32; 4] = [0x3f6b34, 0x4d7c3a, 0x335a30, 0x5b8a43];
/// Lady palm with fans of blades above one metre, a low bush below that.
fn plant(b: &Batch, d: f64, x: f64, y: f64, h: f64, seed: usize) {
    let palm = h > 1.;
    for s in 0..if palm { 5 } else { 1 } {
        let t = seed as f64 * 1.7 + s as f64 * 2.4;
        let reach = if palm { 0.14 + 0.05 * (s % 3) as f64 } else { 0. };
        let high = if palm { h * (0.55 + 0.15 * (s % 4) as f64) } else { h * 0.12 };
        let sd = d + js::cos(t) * reach;
        let sx = x + js::sin(t) * reach;
        if palm {
            b.rod(Mat::BASE, b.coord(sd, sx, y), b.coord(sd, sx, y + high), 0.014, 0x5d5236, 0.);
        }
        let blades = if palm { 11 } else { 12 };
        let span = if palm { 0.34 + h * 0.12 } else { h * 0.75 };
        for i in 0..blades {
            let a = t + (i * 2) as f64 * PI / blades as f64;
            let lift = (if palm { 0.12 } else { 0.55 }) + 0.3 * ((i * 3 + s) % 4) as f64 / 3.;
            let w = if palm { 0.045 } else { 0.07 };
            let (c, e) = (js::cos(a), js::sin(a));
            let p = |r: f64, o: f64, v: f64| b.coord(sd + c * r - e * o, sx + e * r + c * o, y + high + v);
            let tip = p(span, 0., span * (lift * 0.7 - if palm { 0.55 } else { 0.12 }));
            let color = GREENS[(i + s + seed) % 4];
            b.quad(Mat::BASE, p(0., 0., 0.), p(span * 0.5, w, span * lift * 0.7), tip, p(span * 0.5, -w, span * lift * 0.7), color, 1.);
        }
    }
}
/// Planted beds in the halls of Line 9. The lane is the tactile path.
pub fn nine_beds(b: &Batch, id: &str, &Room { left, right, z, gate, y, top, .. }: &Room, mouth: f64, lane: f64) {
    match id {
        "931" => {
            // Samjeon: a long bed before a wall of dark split stone. Photo 39176.
            let l = left + 0.45;
            let r = mouth - 1.9;
            let d = z - 1.35;
            if r - l < 2. {
                return;
            }
            let at = |x: f64, h: f64| b.coord(z - 0.03, x, h);
            b.quad(Mat::GRANITE, at(l, y + 0.4), at(l, top - 0.45), at(r, top - 0.45), at(r, y + 0.4), 0x3b4048, 1.);
            let m = (l + r) / 2.;
            for h in js::upto(y + 0.62, top - 0.5, 0.24) {
                b.box_(Mat::BASE, z - 0.036, m, h, r - l, 0.012, 0.012, 0x272b31);
            }
            b.box_(mat("wall-panel"), z - 0.35, m, (y + top) / 2., 1.05, top - y, 0.7, 0xdcdcd7);
            let mut plants = vec![];
            for (i, k) in [-0.42, -0.3, -0.19, 0.19, 0.29, 0.4].into_iter().enumerate() {
                plants.push([z - 0.65, m + (r - l) * k, if i % 3 == 1 { 0.7 } else { 1.75 - 0.2 * (i % 2) as f64 }]);
            }
            bed(b, y, &[[d, l], [d, r], [z - 0.04, r], [z - 0.04, l]], &plants, 0xb9b6ae);
        }
        "938" => {
            // VHS Medical Center: a long bed with a curved kerb and tall palms by the
            // way to the exits. Photos 39116 and 30173.
            let column = left + (right - left) * 0.34;
            let x = (column + lane + 0.3) / 2.;
            let half = js::min(1.45, (lane - column - 1.2) / 2.);
            if half < 0.6 {
                return;
            }
            let (p, q) = (gate + 4.6, z - 4.);
            let n = 9.;
            let mut line = vec![];
            for side in [1., -1.] {
                for i in js::range_to(0., n) {
                    let k = if side > 0. { i / n } else { 1. - i / n };
                    let round = js::sqrt(js::max(0., 1. - js::pow(2. * k - 1., 6.)));
                    let bend = js::sin(k * 2. * PI + if side > 0. { 0. } else { 0.9 });
                    line.push([p + (q - p) * k, x + side * half * round * (0.8 + 0.2 * bend)]);
                }
            }
            let mut plants = vec![];
            for (i, d) in js::upto(p + 0.8, q - 0.5, 0.75).enumerate() {
                let h = match i % 3 {
                    0 => 2. - 0.3 * (i % 2) as f64,
                    1 => 0.75,
                    _ => 1.35,
                };
                plants.push([d, x + (if i % 2 == 1 { -1. } else { 1. }) * half * 0.36, h]);
            }
            bed(b, y, &line, &plants, 0xcfcdc6);
        }
        "926" => {
            // A bed follows the wall behind the round light. Photo 25031.
            let x = left + (right - left) * 0.34;
            let c = gate + 10.9;
            let r = x - left - 1.35;
            let mut line: Vec<Spot> = js::range_to(0., 8.)
                .map(|i| {
                    let t = -0.1 + i * 0.13;
                    [c + js::sin(t) * r + 0.4, x - js::cos(t) * r]
                })
                .collect();
            line.extend([[line[8][0], left + 0.06], [line[0][0], left + 0.06]]);
            let plants: Vec<_> =
                (0..6).map(|i| [c + 0.9 + i as f64 * 0.62, left + 0.7, if i % 2 == 1 { 0.6 } else { 0.82 }]).collect();
            bed(b, y, &line, &plants, 0xd2d1cb);
        }
        _ => {}
    }
}

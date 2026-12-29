//! `src/scene/stations/nine-ceiling.ts`.
use crate::geom::{Color, Shade, Vector3};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::airport_stations::sky_pane;
use crate::scene::geometry::{Batch, P, ProfilePoint};
use crate::scene::stations::hall_plants::{Kind::{self, *}, creeper, plant, planted};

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
    /// The tactile path through the gates.
    pub lane: f64,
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
pub fn annulus<'a>(b: &Batch, key: Mat, d: f64, x: f64, h: f64, inner: f64, outer: f64, color: impl Into<Shade<'a>>, n: f64) {
    let color = Color::of(color);
    let p = |i: f64, r: f64| round(b, d, x, i, n, r, h);
    for i in js::range(0., n) {
        b.quad(key, p(i, inner), p(i, outer), p(i + 1., outer), p(i + 1., inner), color, 1.);
    }
}
/// Small flat disc of sixteen sides, cut into strips so that it takes fewer triangles than a fan.
#[allow(clippy::too_many_arguments)]
pub fn disc(b: &Batch, key: Mat, d: f64, x: f64, h: f64, r: f64, color: u32) {
    let p = |i: f64| b.coord(d + js::cos(i * PI / 8.) * r, x + js::sin(i * PI / 8.) * r, h);
    for i in js::range(0., 8.) {
        b.quad(key, p(-i), p(i), p(i + 1.), p(-i - 1.), color, 1.);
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
pub fn nine_ceiling(b: &Batch, id: &str, &Room { left, right, a, z, gate, y, top, lane }: &Room) -> Option<Skip> {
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
            if temple {
                // A polished steel figure stands inside. Its shape here is our own.
                let x = mid - r * 0.45;
                let (n, m) = (12., 20.);
                let p = |i: f64, t: f64| {
                    let swell = 0.07 + 0.25 * js::pow(js::sin(PI * js::min(1., t * 1.04)), 0.8);
                    let k = swell * (1. - 0.3 * js::sin(t * 10.));
                    let a = i * 2. * PI / n;
                    let (c, e) = (js::cos(a) * k, js::sin(a) * k * 0.55);
                    let turn = t * 2.2;
                    b.coord(
                        d + c * js::cos(turn) - e * js::sin(turn) + 0.06 * js::sin(t * 7.),
                        x + c * js::sin(turn) + e * js::cos(turn),
                        y + 0.02 + 2.15 * t,
                    )
                };
                for j in js::range(0., m) {
                    for i in js::range(0., n) {
                        let (low, high) = (j / m, (j + 1.) / m);
                        b.quad(Mat::STEEL, p(i, low), p(i + 1., low), p(i + 1., high), p(i, high), 0xd9dde0, 1.);
                    }
                }
            }
            Some(Box::new(move |u, x| js::hypot(&[u - d, x - mid]) < r + 0.5))
        }
        "904" => {
            // Sinbanghwa: small round lamps all over the ceiling. Photos 30255, 30256
            // and 39348. Their spacing is an estimate.
            let n = js::round(wide / 1.9);
            let m = js::round((z - a) / 2.);
            for i in js::range(0., m) {
                let shift = if i % 2. != 0. { 0.2 } else { -0.2 };
                for k in js::range(0., n) {
                    disc(b, Mat::LAMP, a + (z - a) * (i + 0.5) / m, left + wide * (k + 0.5 + shift) / n, top - 0.012, 0.13, 0xf4f7ff);
                }
            }
            Some(Box::new(|_, _| true))
        }
        "915" => {
            // Yeouido: rows of glowing discs in a shallow tray over the columns.
            // Photo 40986. The size of the discs is an estimate.
            let half = js::min(1.9, wide * 0.2);
            let (p, q) = (gate + 2.6, z - 2.6);
            let n = js::round(half * 2. / 0.5);
            let m = js::round((q - p) / 0.5);
            for s in [-1., 1.] {
                let edge = [
                    P(mid + s * half, top),
                    P(mid + s * half, top - 0.12),
                    P(mid + s * (half + 0.12), top - 0.12),
                    P(mid + s * (half + 0.12), top),
                ];
                b.sweep(Mat::BASE, p - 0.2, q + 0.2, &edge, 0xe2e2de, 1., 3.2);
            }
            for i in js::range(0., m) {
                for k in js::range(0., n) {
                    let d = p + (q - p) * (i + 0.5) / m;
                    let x = mid - half + half * 2. * (k + 0.5) / n;
                    disc(b, Mat::STRIP, d, x, top - 0.012, 0.17, 0xf1f5f8);
                }
            }
            Some(Box::new(move |d, x| d > p - 0.6 && d < q + 0.6 && js::abs(x - mid) < half + 0.5))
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
        "932" => {
            // Seokchon Gobun: a night sky with small stars over the great bed, inside
            // a lit cove. Photos 19275, 30186 and 39168.
            let Islet { d, x, long, half } = islet(left, lane, gate, z);
            let n = 36.;
            let h = top - 0.03;
            let p =
                |i: f64, k: f64, v: f64| b.coord(d + js::cos(i * 2. * PI / n) * (long + k), x + js::sin(i * 2. * PI / n) * (half + k), v);
            for i in js::range(0., n) {
                let j = i + 1.;
                b.quad(Mat::PAINT, p(i, 0., h), p(j, 0., h), b.coord(d, x, h), b.coord(d, x, h), 0x2b2529, 1.);
                b.quad(Mat::LIGHT, p(i, 0., top - 0.16), p(j, 0., top - 0.16), p(j, 0., top), p(i, 0., top), 0x4a4246, 1.);
                let rim = [p(i, 0., top - 0.16), p(i, 0.12, top - 0.16), p(j, 0.12, top - 0.16), p(j, 0., top - 0.16)];
                let [r0, r1, r2, r3] = rim;
                b.quad(Mat::LIGHT, r0, r1, r2, r3, 0xe6e7e3, 1.);
                let cove = [p(i, 0.12, top - 0.05), p(i, 0.42, top - 0.02), p(j, 0.42, top - 0.02), p(j, 0.12, top - 0.05)];
                let [c0, c1, c2, c3] = cove;
                b.quad(Mat::STRIP, c0, c1, c2, c3, 0xf3f7fb, 1.);
            }
            for i in 0..90 {
                let t = f64::from(i) * 2.39996;
                let k = js::sqrt((f64::from(i) + 0.5) / 90.) * 0.95;
                let size = if i % 7 != 0 { 0.02 } else { 0.036 };
                b.box_(Mat::STRIP, d + js::cos(t) * k * long, x + js::sin(t) * k * half, h - 0.008, size, 0.004, size, 0xf4f7ff);
            }
            Some(Box::new(move |u, v| js::pow((u - d) / (long + 0.7), 2.) + js::pow((v - x) / (half + 0.7), 2.) < 1.))
        }
        "911" => {
            // Sinmokdong: a round skylight between two columns, with a ring of dark
            // stone and scattered strokes on the floor below. Photo 39293.
            let [d, x] = skylit(left, wide, gate);
            let (pane, sky) = sky_pane(&b.kit, Mat::STRIP, 0xf4f9ff);
            annulus(b, pane, d, x, top - 0.012, 0., 2.7, sky, 36.);
            hoop(b, Mat::LIGHT, d, x, top - 0.16, top, 2.75, 0xd9dad8, 36.);
            annulus(b, Mat::LIGHT, d, x, top - 0.16, 2.7, 2.95, 0xe4e5e2, 36.);
            hoop(b, Mat::LIGHT, d, x, top - 0.16, top, 2.95, 0xb4b6b5, 36.);
            annulus(b, Mat::BASE, d, x, y + 0.006, 3.3, 3.62, 0x34363a, 36.);
            for n in 0..9 {
                let i = f64::from(n);
                let t = i * 2.39996;
                let k = 0.5 + 1.9 * f64::from((n * 5) % 9) / 9.;
                let long = 0.5 + 0.3 * f64::from(n % 3);
                b.box_r(Mat::BASE, d + js::cos(t) * k, x + js::sin(t) * k, y - 0.001, 0.07, 0.006, long, 0x3a3c40, t * 1.7, 0., 0.);
            }
            Some(Box::new(move |u, v| js::hypot(&[u - d, v - x]) < 3.5))
        }
        "930" => {
            // Sports Complex: round wells of light between small downlights.
            // Photos 43149, 32330 and 25938.
            let rows = js::max(2., js::round(wide / 5.2));
            for (i, d) in js::upto(a + 1.6, z - 1., 3.4).enumerate() {
                for j in js::range(0., rows) {
                    let x = left + wide * (j + 0.5) / rows;
                    annulus(b, Mat::STRIP, d, x, top - 0.012, 0., 0.5, 0xf3f7fb, 20.);
                    hoop(b, Mat::LIGHT, d, x, top - 0.07, top, 0.56, 0xc9ccca, 20.);
                    annulus(b, Mat::LIGHT, d, x, top - 0.07, 0.5, 0.56, 0xe9eae7, 20.);
                    if j < rows - 1. {
                        let v = x + wide / rows / 2. - 0.02 * (i % 2) as f64;
                        b.box_(Mat::LAMP, d + 1.7, v, top - 0.012, 0.16, 0.02, 0.16, 0xfffaf0);
                    }
                }
            }
            Some(Box::new(|_, _| true))
        }
        "935" => {
            // Hanseong Baekje: a timber grid under warm square lights, set in
            // staggered rows. Photos 19277, 24127 and 32304. The real mesh is finer still.
            let pitch = if WEB_LOOK { 0.42 } else { 0.2 };
            let h = top - 0.05;
            let cols = js::round(wide / 1.9);
            let rows = js::round((z - a - 1.) / 1.7);
            for i in js::range(0., rows) {
                let odd = i % 2.;
                for j in js::range(0., cols - odd) {
                    let d = a + 0.9 + i * 1.7;
                    let x = left + wide * (j + 0.5 + odd * 0.5) / cols;
                    let p = |s: f64, t: f64| b.coord(d + s * 0.36, x + t * 0.36, top - 0.012);
                    b.quad(Mat::LAMP, p(-1., -1.), p(-1., 1.), p(1., 1.), p(1., -1.), 0xffe6c4, 1.);
                }
            }
            for x in js::upto(left + pitch / 2., right, pitch) {
                let lath = [P(x - 0.012, top - 0.01), P(x - 0.012, h), P(x + 0.012, h), P(x + 0.012, top - 0.01)];
                b.sweep(Mat::PAINT, a + 0.05, z - 0.05, &lath, 0x9a7850, 1., 3.2);
            }
            for d in js::upto(a + pitch / 2., z, pitch) {
                b.box_(Mat::PAINT, d, mid, top - 0.03, wide - 0.02, 0.036, 0.022, 0x8e6e49);
            }
            Some(Box::new(|_, _| true))
        }
        "920" => {
            // Dongjak: the hall looks out on both sides through rows of tall windows
            // in pale frames, and no column stands in it. Photos 32357, 20901, 26532.
            let sill = y + 0.95;
            let head = top - 0.3;
            let n = js::max(4., js::round((z - a - 1.) / 3.));
            let step = (z - a - 1.) / n;
            let (glass, sky) = sky_pane(&b.kit, Mat::LIGHT, 0xe3ebee);
            for (wall, s) in [(left, 1.), (right, -1.)] {
                for i in js::range(0., n) {
                    let d = a + 0.5 + (i + 0.5) * step;
                    let half = step / 2. - 0.3;
                    let x = wall + s * 0.015;
                    let pane =
                        [b.coord(d - half, x, sill), b.coord(d + half, x, sill), b.coord(d + half, x, head), b.coord(d - half, x, head)];
                    let [p0, p1, p2, p3] = pane;
                    b.quad(glass, p0, p1, p2, p3, sky, 1.);
                    for k in [-1., -1. / 3., 1. / 3., 1.] {
                        b.box_(Mat::PAINT, d + k * half, wall + s * 0.03, (sill + head) / 2., 0.06, head - sill, 0.06, 0xc9cbc7);
                    }
                    for v in [sill, sill + (head - sill) * 0.62, head] {
                        b.box_(Mat::PAINT, d, wall + s * 0.03, v, 0.06, 0.06, half * 2., 0xc9cbc7);
                    }
                    b.box_(Mat::BASE, d, wall + s * 0.08, sill - 0.05, 0.16, 0.05, step, 0xd8d8d3);
                }
            }
            None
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

/// Halls of Line 9 with windows along both walls, and so neither columns nor
/// an office beside the gates.
pub fn nine_clear(id: &str) -> bool {
    id == "920"
}
/// Columns of rammed earth on a pale round foot at Hanseong Baekje: photo 32304.
/// Elsewhere four curved panels go round a column, with upright joints between
/// them (27394, 30230, 40857 and 29362). Where the joints face is an estimate.
#[allow(clippy::too_many_arguments)]
pub fn nine_column(b: &Batch, id: &str, d: f64, x: f64, y: f64, r: f64, h: f64, panels: bool) {
    if id != "935" {
        if panels && !WEB_LOOK {
            for s in [-1., 1.] {
                b.box_(Mat::BASE, d + s * r, x, y + h / 2., 0.012, h - 0.2, 0.014, 0x8c8f90);
                b.box_(Mat::BASE, d, x + s * r, y + h / 2., 0.014, h - 0.2, 0.012, 0x8c8f90);
            }
        }
        return;
    }
    b.pole(Mat::GRANITE, d, x, y + 0.02, r + 0.34, 0.04, 0xd9cbb4);
    // The shaft is solid. A cap on each band would form a staircase up its side.
    let (mut v, mut i) = (0.32, 0);
    while v < h - 0.15 {
        let odd = f64::from(i % 2);
        b.hoop(Mat::BASE, d, x, y + v, r + 0.004 + 0.005 * odd, 0.05 + 0.03 * odd, if i % 3 != 0 { 0x7d5f48 } else { 0x9c7c61 });
        v += 0.24 + 0.07 * f64::from(i % 3);
        i += 1;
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
/// Low stone kerb round a bed of soil with the plants of `mix`.
fn bed(b: &Batch, y: f64, line: &[Spot], plants: &[[f64; 3]], stone: u32, mix: &[Kind]) {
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
    planted(b, &inner, y + 0.34, plants, mix);
}
/// Oval bed on the floor and the sky above it.
struct Islet {
    d: f64,
    x: f64,
    long: f64,
    half: f64,
}
/// Oval left of the tactile path, clear of the machines on the wall.
fn islet(left: f64, lane: f64, gate: f64, z: f64) -> Islet {
    let from = left + 1.75;
    let to = lane - 1.25;
    Islet {
        d: (gate + 4.7 + z - 4.3) / 2.,
        x: (from + to) / 2.,
        long: (z - 4.3 - gate - 4.7) / 2.,
        half: js::max(1.2, js::min(3.4, (to - from) / 2.)),
    }
}
/// Middle of the skylight of Sinmokdong, between two columns of one row.
fn skylit(left: f64, wide: f64, gate: f64) -> Spot {
    [gate + 7.4, left + js::min(4.1, wide * 0.24)]
}
/// Timber lid on blocks of pale stone.
#[allow(clippy::too_many_arguments)]
fn stone_bench(b: &Batch, d: f64, x: f64, y: f64, long: f64, blocks: u32, yaw: f64) {
    let (c, e) = (js::cos(yaw), js::sin(yaw));
    let many = blocks > 1;
    for i in 0..blocks {
        let u = if many { (f64::from(i) / f64::from(blocks - 1) - 0.5) * (long - 0.34) } else { 0. };
        let deep = if many { 0.3 } else { long - 0.04 };
        b.box_r(Mat::BASE, d + c * u, x + e * u, y + 0.19, 0.42, 0.38, deep, 0xb1b0aa, -yaw, 0., 0.);
    }
    b.box_r(Mat::BASE, d, x, y + 0.41, 0.48, 0.06, long, 0xb9824c, -yaw, 0., 0.);
}
/// Planted beds in the halls of Line 9. The lane is the tactile path.
pub fn nine_beds(b: &Batch, id: &str, &Room { left, right, z, gate, y, top, lane, .. }: &Room, mouth: f64) {
    match id {
        "932" => {
            // Seokchon Gobun: a great oval bed with small trees and red flowers.
            let Islet { d, x, long, half } = islet(left, lane, gate, z);
            let n = 22.;
            let line: Vec<Spot> = js::range(0., n)
                .map(|i| [d + js::cos(i * 2. * PI / n) * (long - 0.35), x + js::sin(i * 2. * PI / n) * (half - 0.35)])
                .collect();
            let plants: Vec<_> = (0..26)
                .map(|i| {
                    let t = f64::from(i) * 2.39996;
                    let k = js::sqrt((f64::from(i) + 0.5) / 26.) * 0.78;
                    let h = match i % 4 {
                        0 => 1.9,
                        1 => 1.3,
                        _ => 0.6,
                    };
                    [d + js::cos(t) * k * long, x + js::sin(t) * k * half, h]
                })
                .collect();
            bed(b, y, &line, &plants, 0xc9c7c1, &[Norfolk, Tree, Tree, Flower, Strap, Heart]);
            // 붉은 안스리움이 테를 따라 돈다.
            for i in (0..22).filter(|i| i % 4 != 3) {
                let t = i as f64 * 2. * PI / 22.;
                let at = [d + js::cos(t) * 0.8 * (long - 0.35), x + js::sin(t) * 0.8 * (half - 0.35)];
                plant(b, Flower, at, y + 0.34, 0.45, i + 90);
            }
        }
        "911" => {
            let [d, x] = skylit(left, right - left, gate);
            for t in [55., 125., 235., 305.].map(|t: f64| t * PI / 180.) {
                stone_bench(b, d + js::cos(t) * 2.35, x + js::sin(t) * 2.35, y, 1.25, 2, t + PI / 2.);
            }
        }
        "904" | "914" | "921" | "922" if id == "904" || !WEB_LOOK => {
            // Sinbanghwa: long benches between the columns. Photo 39348.
            // National Assembly has them too: 26830, 30226 and 35211. So do Gubanpo
            // (35205) and Sinbanpo (35203).
            let x = left + js::min(4.1, (right - left) * 0.24);
            for [u, v] in [[6.2, -1.7], [8.6, -1.7], [7.4, 0.], [7.4, 1.7]] {
                if x + v < lane - 0.9 {
                    stone_bench(b, gate + u, x + v, y, 1.7, 3, 0.);
                }
            }
        }
        "912" => {
            // Seonyudo: single stone cubes in two rows by the end wall. Photo 39285.
            let n = js::min(5., js::floor((mouth - 1.7 - left - 0.6) / 0.95));
            for i in js::range(0., n) {
                for u in [0.55, 1.45] {
                    stone_bench(b, z - u, left + 0.9 + i * 0.95, y, 0.5, 1, 0.);
                }
            }
        }
        "916" | "915" => {
            // Saetgang: a wall of small tiles in ink greys, with two timber benches on
            // stone blocks before it. The picture is our own. Photo 35061.
            // Yeouido: chipped tiles, a black hill under a pale sky. Photo 40892.
            let ink = id == "916";
            let l = left + 0.3;
            let r = mouth - 1.9;
            let low = y + if ink { 0.95 } else { 0.3 };
            let high = top - 0.12;
            let d = z - 0.03;
            if r - l < 2. {
                return;
            }
            let fine = if ink { 1. } else { 0.6 };
            let n = js::round((r - l) / 0.2 / fine);
            let m = js::round((high - low) / 0.17 / fine);
            let (w, h) = ((r - l) / n, (high - low) / m);
            let ground = if ink { 0x34373a } else { 0xc3c4bf };
            b.quad(Mat::PAINT, b.coord(d, l, low), b.coord(d, l, high), b.coord(d, r, high), b.coord(d, r, low), ground, 1.);
            let tone = |i: f64, j: f64| -> Option<u32> {
                let (u, v) = (i * w, j * h);
                let k =
                    js::sin(u * 1.15 + js::sin(v * 2.1) * 1.1) + 0.8 * js::sin(v * 2.7 - u * 0.6 + 1.3) + 0.35 * js::sin(u * 4.1 + v * 3.3);
                if ink {
                    return match k {
                        _ if k > 1.25 => Some(0xc9c8c2),
                        _ if k > 0.75 => Some(0x8f9191),
                        _ if k > 0.1 => Some(0x5b5e61),
                        _ if k > -0.7 => Some(0x44474a),
                        _ => None,
                    };
                }
                let hill = 0.95 - 0.32 * js::pow(u - 1.1, 2.) + 0.1 * js::sin(u * 5.);
                match k {
                    _ if v < js::max(0.2, hill) => Some(if (i * 7. + j * 5.) % 9. != 0. { 0x25282b } else { 0x3d4144 }),
                    _ if v < hill + 0.3 => Some(0xe4e4de),
                    _ if k > 1.1 => Some(0x7f8385),
                    _ if k > 0.5 => Some(0x9fa2a2),
                    _ => ((i * 5. + j * 3.) % 7. == 0.).then_some(0xd6d6d0),
                }
            };
            for j in js::range(0., m) {
                let mut i = 0.;
                while i < n {
                    let c = tone(i, j);
                    let mut e = i + 1.;
                    while e < n && tone(e, j) == c {
                        e += 1.;
                    }
                    if let Some(c) = c {
                        let at = |i: f64, v: f64| b.coord(d - 0.008, l + i * w, v);
                        let foot = low + j * h;
                        b.quad(Mat::PAINT, at(i, foot), at(i, foot + h), at(e, foot + h), at(e, foot), c, 1.);
                    }
                    i = e;
                }
            }
            if !ink {
                return;
            }
            for k in [0.27, 0.73] {
                let x = l + (r - l) * k;
                let half = js::min(0.8, (r - l) * 0.2);
                for o in [-0.8, 0., 0.8] {
                    b.box_(Mat::BASE, z - 0.42, x + o * half, y + 0.18, 0.2, 0.36, 0.4, 0xa5a49f);
                }
                b.box_(Mat::BASE, z - 0.42, x, y + 0.4, half * 2., 0.07, 0.46, 0xb3814f);
            }
        }
        "930" => {
            // Sports Complex: a stepped granite bed with a winding front, and a screen
            // of green and white metal stems with blue flowers. Photo 43161.
            let l = left + 0.3;
            let r = mouth - 1.7;
            let w = r - l;
            let n = 14.;
            if w < 2. {
                return;
            }
            let x = |i: f64| l + w * i / n;
            let front = |i: f64, k: f64| z - 1.35 - 0.3 * js::sin(i / n * 2. * PI + 0.6) - k;
            let p = |i: f64, k: f64, h: f64| b.coord(front(i, k), x(i), y + h);
            let back = |i: f64, h: f64| b.coord(z - 0.03, x(i), y + h);
            for i in js::range(0., n) {
                let j = i + 1.;
                b.quad(Mat::GRANITE, p(i, 0.42, 0.), p(j, 0.42, 0.), p(j, 0.42, 0.4), p(i, 0.42, 0.4), 0xb7b4ad, 1.);
                b.quad(Mat::GRANITE, p(i, 0.42, 0.4), p(j, 0.42, 0.4), p(j, 0., 0.4), p(i, 0., 0.4), 0xc9c6bf, 1.);
                b.quad(Mat::GRANITE, p(i, 0., 0.4), p(j, 0., 0.4), p(j, 0., 0.78), p(i, 0., 0.78), 0xb7b4ad, 1.);
                b.quad(Mat::GRANITE, p(i, 0., 0.78), p(j, 0., 0.78), p(j, -0.2, 0.78), p(i, -0.2, 0.78), 0xc9c6bf, 1.);
                b.quad(Mat::BASE, p(i, -0.2, 0.72), p(j, -0.2, 0.72), back(j, 0.74), back(i, 0.74), 0x4a3b2f, 1.);
            }
            b.quad(Mat::GRANITE, p(n, 0.42, 0.), back(n, 0.), back(n, 0.4), p(n, 0.42, 0.4), 0xb7b4ad, 1.);
            b.quad(Mat::GRANITE, p(n, 0., 0.4), back(n, 0.4), back(n, 0.78), p(n, 0., 0.78), 0xb7b4ad, 1.);
            let stems = js::floor(w * 0.66 / 0.065) as usize;
            let high = js::min(2.75, top - y - 0.35);
            for s in 0..stems {
                let i = s as f64;
                let u = l + 0.12 + i * 0.065;
                let c = [0x3f8a3c, 0xe6e8e4, 0x2f6f35, 0xcfd4d0][s * 3 % 4];
                let d = z - 0.14 - 0.05 * (s % 3) as f64;
                let tall = 0.76 + (high - 0.76) * (0.8 + 0.2 * js::sin(i * 2.3));
                let at = |k: f64| {
                    let v = js::max(l + 0.02, u + 0.07 * js::sin(k * 4.2 + i * 1.9));
                    b.coord(d, v, y + 0.72 + (tall - 0.72) * k)
                };
                for k in js::range(0., 4.) {
                    b.rod(Mat::PAINT, at(k / 4.), at(k / 4. + 0.25), 0.026 - 0.004 * k, c, 0.);
                }
                if s % 6 == 1 {
                    for k in js::range(0., 4.) {
                        let (v, h) = (u + 0.05 * js::cos(k * 1.6), y + tall - 0.05 + 0.05 * js::sin(k * 1.6));
                        b.box_r(Mat::PAINT, d - 0.05, v, h, 0.09, 0.05, 0.03, 0x2349a8, 0., k * 0.8, 0.);
                    }
                }
            }
            for i in 0..9 {
                let d = z - 0.55 - 0.12 * (i % 2) as f64;
                let (kind, h) = if i < 6 { (Croton, 0.42) } else { ([Tree, Strap, Tree][i % 3], 0.8) };
                plant(b, kind, [d, l + 0.3 + (w - 0.6) * i as f64 / 8.], y + 0.72, h, i);
            }
        }
        "931" | "933" | "934" if id != "934" || !WEB_LOOK => {
            // Samjeon: a long bed before a wall of dark split stone. Photo 39176.
            // Seokchon has paler courses. Photo 44595. Those of Songpanaru are brown,
            // and so is its kerb: 39147 and 35184.
            let brown = id == "934";
            let l = left + 0.45;
            let r = mouth - 1.9;
            let d = z - 1.35;
            if r - l < 2. {
                return;
            }
            let at = |x: f64, h: f64| b.coord(z - 0.03, x, h);
            b.quad(
                Mat::GRANITE,
                at(l, y + 0.4),
                at(l, top - 0.45),
                at(r, top - 0.45),
                at(r, y + 0.4),
                match id {
                    "933" => 0x7d807f,
                    "934" => 0x9a8468,
                    _ => 0x3b4048,
                },
                1.,
            );
            let m = (l + r) / 2.;
            for h in js::upto(y + 0.62, top - 0.5, 0.24) {
                b.box_(Mat::BASE, z - 0.036, m, h, r - l, 0.012, 0.012, if brown { 0x6b583f } else { 0x272b31 });
            }
            if !brown {
                b.box_(mat("wall-panel"), z - 0.35, m, (y + top) / 2., 1.05, top - y, 0.7, 0xdcdcd7);
            }
            let mut plants = vec![];
            for (i, k) in [-0.42, -0.3, -0.19, 0.19, 0.29, 0.4].into_iter().enumerate() {
                plants.push([z - 0.65, m + (r - l) * k, if i % 3 == 1 { 0.7 } else { 1.75 - 0.2 * (i % 2) as f64 }]);
            }
            bed(b, y, &[[d, l], [d, r], [z - 0.04, r], [z - 0.04, l]], &plants, if brown { 0x94755c } else { 0xb9b6ae }, if id == "933" { &[Tree, Palm, Strap, Heart] } else { &[Palm, Tree, Heart] });
        }
        "937" => {
            // Dunchon Oryun: climbing plants cover the stone behind a low bed. Photo 39126.
            let l = left + 0.45;
            let r = mouth - 1.9;
            let d = z - 1.25;
            if r - l < 2. {
                return;
            }
            let at = |x: f64, h: f64| b.coord(z - 0.03, x, h);
            b.quad(Mat::GRANITE, at(l, y + 0.3), at(l, top - 0.4), at(r, top - 0.4), at(r, y + 0.3), 0x6f7270, 1.);
            creeper(b, z - 0.03, [l + 0.1, r - 0.1], [y + 0.6, top - 0.45]);
            let plants: Vec<_> =
                (0..9).map(|i| [z - 0.6, l + (r - l) * (f64::from(i) + 0.5) / 9., [1.25, 0.6, 0.9][i as usize % 3]]).collect();
            bed(b, y, &[[d, l], [d, r], [z - 0.04, r], [z - 0.04, l]], &plants, 0xd2d1cb, &[Palm, Tree, Heart, Strap, Heart]);
            // Round brown pots stand about the floor nearby. Photo 46957.
            for i in 0..6 {
                let u = gate + 5.4 + f64::from(i / 2) * 2.1 + f64::from(i % 2) * 0.8;
                let x = left + 2.1 + f64::from(i % 2) * 0.95;
                b.pole(Mat::BASE, u, x, y + 0.2, 0.3, 0.4, 0x5a3a2e);
                b.pole(Mat::BASE, u, x, y + 0.405, 0.25, 0.02, 0x3a3128);
            }
        }
        "938" | "919" => {
            // Heukseok keeps shrubs behind a dark kerb. Photo 47165.
            // VHS Medical Center: a long bed with a curved kerb and tall palms by the
            // way to the exits. Photos 39116 and 30173.
            let (x, half) = exit_bed_span(left, right);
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
            let (stone, mix): (u32, &[Kind]) = if id == "919" { (0x55575a, &[Tree, Tree, Palm, Heart, Strap]) } else { (0xcfcdc6, &[Palm, Palm, Tree, Heart]) };
            bed(b, y, &line, &plants, stone, mix);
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
            let plants: Vec<_> = (0..13).map(|i| [c + 0.8 + i as f64 * 0.29, left + if i % 2 == 1 { 0.45 } else { 0.8 }, 0.95 - 0.07 * (i % 4) as f64]).collect();
            bed(b, y, &line, &plants, 0xd2d1cb, &[Strap, Strap, Strap, Strap, Croton]);
        }
        _ => {}
    }
}

// People leaving the narrow gates walk diagonally to the tactile path.
// Keep the long bed on the wall side of the columns, allowing room for
// the ticket machines and map readers. The clearances are estimates.
fn exit_bed_span(left: f64, right: f64) -> (f64, f64) {
    let column = left + (right - left) * 0.34;
    let edge = column - 1.2;
    let half = js::min(1.45, (edge - (left + 2.25)) / 2.);
    (edge - half, half)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::storefronts::testing::batch;

    #[test]
    fn long_beds_leave_the_walk_from_every_gate_clear() {
        // Hall walls, first narrow gate and tactile path at Heukseok and VHS Medical Center.
        for (left, right, first, lane) in [(-7.47, 11.33, -2.60, 3.14), (-7.45, 18.64, 1.98, 5.88)] {
            let (x, half) = exit_bed_span(left, right);
            // The first diagonal is nearest the bed at its leading end, 4.6 m past the gates.
            let near = first + (lane - first) * (4.6 - 1.1) / (14.35 - 1.1);
            assert!(half >= 1.4);
            assert!(x - half > left + 1.5 + 0.28);
            assert!(x + half < near - 0.28);
        }
    }

    /// 신목동의 둥근 천창과 동작의 창은 등이 아니라 하늘의 재질을 쓴다.
    #[test]
    fn panes_to_the_open_air_follow_the_sky() {
        if WEB_LOOK {
            return;
        }
        for (id, lamp) in [("911", Mat::STRIP), ("920", Mat::LIGHT)] {
            let b = batch();
            let room = Room { left: -9., right: 9., a: 480., z: 520., gate: 495., y: 5., top: 8., lane: 2. };
            nine_ceiling(&b, id, &room);
            let pane = sky_pane(&b.kit, lamp, 0xffffff).0;
            let model = b.finish();
            assert!(model.draws.iter().any(|d| d.material == pane), "{id}");
            // 신목동 천창의 테는 `LIGHT` 그대로다.
            assert!(model.draws.iter().all(|d| d.material != lamp), "{id}");
        }
    }
}

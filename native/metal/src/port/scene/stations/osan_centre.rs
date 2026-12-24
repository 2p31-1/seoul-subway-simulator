//! src/scene/stations/osan-centre.ts
//!
//! Osan transfer centre, which spans the tracks on the Seoul side of the
//! station (#24558). The limits are its OSM footprint, way 837774952, in the
//! frame of the station halls. Heights, the slope of the roof and the place of
//! the windows are estimates; both long sides repeat the one in the photo.
use crate::course::Platform;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::{Batch, HALF, P3, Sweep, WHITE};
use crate::scene::way::gap_at;

pub const FROM: f64 = -188.4;
pub const TO: f64 = -111.8;
const LEFT: f64 = -30.5;
const RIGHT: f64 = 18.2;
pub const SOFFIT: f64 = 6.46;
/// Columns in the three gaps between the mapped tracks.
const COLUMNS: [f64; 3] = [-26.4, -14.2, 12.6];
pub fn draw_osan_centre(b: &Batch, st: &Platform) {
    let c = &*b.course;
    let k = c.dir;
    let (from, to, soffit) = (FROM, TO, SOFFIT);
    let (l, r) = if k > 0. { (LEFT, RIGHT) } else { (-RIGHT, -LEFT) };
    let n = 8.;
    let len = (to - from) / n;
    let white = 0xe6e3da;
    let roof = 0xa3a59d;
    let edge = 0x8d9089;
    // u runs away from Seoul; the roof is highest at the station end.
    let d = |u: f64| st.d + k * u;
    let axis = |u: f64| gap_at(c, d(u)) / 2.;
    let at = |u: f64, x: f64, y: f64| b.coord(d(u), axis(u) + x, y);
    let top = |u: f64| if u < from + 22. { 13. + (u - from) * 0.13 } else { 15.86 + (u - from - 22.) * 0.045 };
    for i in js::range(0., n) {
        let u = from + i * len;
        let v = u + len;
        let p = d(u);
        let q = d(v);
        let lo = js::min(p, q);
        let hi = js::max(p, q);
        b.sweep_with(
            Mat::CEMENT,
            lo,
            hi,
            &[P3(l, soffit + 1.1, 1.), P3(l, soffit, 2.4), P3(r, soffit, 2.4), P3(r, soffit + 1.1, 1.)],
            0x8f8d87,
            2.4,
            8.,
            Sweep { shift: Some(&|e: f64| gap_at(c, e) / 2.), ..Default::default() },
        );
        for [x, s] in [[l + 0.4, -1.], [r - 0.4, 1.]] {
            b.quad(mat("front-panel"), at(u, x, soffit + 1.), at(v, x, soffit + 1.), at(v, x, top(v)), at(u, x, top(u)), white, 2.4);
            // Tall and short window strips take turns towards the low end.
            let m = (u + v) / 2.;
            let y = top(m) - 1.7;
            let h = if i > 4. {
                5.2
            } else if i > 1. {
                2.2
            } else {
                0.
            };
            if h > 0. {
                for o in [-2.4, 2.4] {
                    let g = x + s * 0.05;
                    let w = 0.7;
                    b.quad(
                        Mat::STEEL,
                        at(m + o - w, g, y - h),
                        at(m + o + w, g, y - h),
                        at(m + o + w, g, y),
                        at(m + o - w, g, y),
                        0x3c4850,
                        1.,
                    );
                    for j in js::range(1., h / 0.74) {
                        b.box_(Mat::BASE, d(m + o), axis(m + o) + x + s * 0.07, y - h + j * 0.74, 0.05, 0.05, 1.4, 0xb9bcb6);
                    }
                }
            }
            // The roof folds down over the wall in a deep grey band.
            let o = x + s * 1.9;
            b.quad(Mat::BASE, at(u, o, top(u) + 0.5), at(v, o, top(v) + 0.5), at(v, o, top(v) + 1.5), at(u, o, top(u) + 1.5), roof, 1.);
            b.quad(Mat::BASE, at(u, x, top(u) - 0.5), at(v, x, top(v) - 0.5), at(v, o, top(v) + 0.5), at(u, o, top(u) + 0.5), edge, 1.);
        }
        b.quad(
            Mat::BASE,
            at(u, l - 1.5, top(u) + 1.5),
            at(v, l - 1.5, top(v) + 1.5),
            at(v, r + 1.5, top(v) + 1.5),
            at(u, r + 1.5, top(u) + 1.5),
            roof,
            1.,
        );
        b.box_(Mat::CEMENT, d(u + len / 2.), axis(u + len / 2.) + (l + r) / 2., soffit - 0.17, r - l - 0.4, 0.34, 0.6, 0x6f6e6a);
        for x in COLUMNS {
            b.box_(Mat::CEMENT, d(u + len / 2.), axis(u + len / 2.) + k * x, (soffit - 3.4) / 2., 0.9, soffit + 3.4, 0.9, 0xb1aea6);
        }
    }
    for [u, s] in [[from, -1.], [to, 1.]] {
        b.quad(
            mat("front-panel"),
            at(u, l + 0.4, soffit),
            at(u, r - 0.4, soffit),
            at(u, r - 0.4, top(u)),
            at(u, l + 0.4, top(u)),
            white,
            2.4,
        );
        let o = u + s * 3.4;
        b.quad(
            Mat::BASE,
            at(u, l - 1.5, top(u) - 0.5),
            at(u, r + 1.5, top(u) - 0.5),
            at(o, r + 1.5, top(u) + 1.1),
            at(o, l - 1.5, top(u) + 1.1),
            edge,
            1.,
        );
        b.quad(
            Mat::BASE,
            at(o, l - 1.5, top(u) + 1.1),
            at(o, r + 1.5, top(u) + 1.1),
            at(u, r + 1.5, top(u) + 1.5),
            at(u, l - 1.5, top(u) + 1.5),
            roof,
            1.,
        );
    }
}
/// Exit 1 (#26997, #31585): a tiled shaft leaning back over the stairs and
/// the escalators, with the name board behind its head and a teal glass lift
/// room on a striped round column. The flyover to the right in the photo puts
/// it on the east side. `k` points away from Seoul along the running
/// direction; the sizes are estimates.
#[allow(clippy::too_many_arguments)]
pub fn osan_front(b: &Batch, d: f64, x: f64, s: f64, k: f64, axis: &dyn Fn(f64) -> f64, name: Option<Mat>, band: Option<Mat>) {
    let low = -1.7;
    let half = 4.9;
    let deep = 9.5;
    let tile = 0xdedfda;
    let stone = 0xc9c8c1;
    let at = |u: f64, o: f64, y: f64| b.coord(d + k * u, axis(d + k * u) + x + s * o, y);
    let quad = |key: Mat, p: [[f64; 3]; 4], color: u32, scale: f64| {
        let [e, f, g, h] = p.map(|[u, o, y]| at(u, o, y));
        b.quad(key, e, f, g, h, color, scale)
    };
    let lintel = low + 3.5;
    let brow = low + 4.7;
    let head = low + 12.2;
    // Leaning face, narrower at the head, and its two cheeks.
    quad(
        mat("front-panel"),
        [[-half + 0.3, deep - 0.6, brow], [half - 0.3, deep - 0.6, brow], [half - 1.6, 1.6, head], [-half + 1.6, 1.6, head]],
        tile,
        1.6,
    );
    for e in [-1., 1.] {
        quad(
            mat("front-panel"),
            [
                [e * (half - 0.3), deep - 0.6, brow],
                [e * (half - 0.3), 0., brow],
                [e * (half - 1.6), 0., head],
                [e * (half - 1.6), 1.6, head],
            ],
            tile,
            1.6,
        );
        quad(
            mat("front-panel"),
            [
                [e * (half - 0.2), deep - 0.6, low],
                [e * (half - 0.2), 0., low],
                [e * (half - 0.2), 0., brow],
                [e * (half - 0.2), deep - 0.6, brow],
            ],
            stone,
            1.6,
        );
        b.box_(
            mat("front-panel"),
            d + k * e * (half - 0.35),
            axis(d) + x + s * (deep - 0.4),
            (low + lintel) / 2.,
            0.8,
            lintel - low,
            0.8,
            stone,
        );
    }
    quad(Mat::BASE, [[-half + 1.6, 1.6, head], [half - 1.6, 1.6, head], [half - 1.6, 0., head], [-half + 1.6, 0., head]], 0xb6b7b2, 1.);
    // Porch slab with the blue name band.
    b.box_(mat("front-panel"), d, axis(d) + x + s * (deep + 0.2), (lintel + brow) / 2., 2.4, brow - lintel, half * 2. + 1.1, tile);
    if let Some(band) = band {
        b.box_(Mat::PAINT, d, axis(d) + x + s * (deep + 1.46), (lintel + brow) / 2., 0.12, 0.94, 7.4, 0xb9bebf);
        b.face(band, d, axis(d) + x + s * (deep + 1.53), (lintel + brow) / 2., 7.26, 0.85, s * HALF, WHITE, 0.);
    }
    for o in [-2.2, 2.2] {
        b.box_(Mat::LAMP, d + o, axis(d) + x + s * (deep + 0.2), lintel - 0.03, 0.7, 0.05, 1.1, 0xfff4dd);
    }
    // Stairs on the lift side, escalators on the other, in a dark shaft.
    quad(
        Mat::BASE,
        [
            [-half + 0.3, deep - 6.2, low],
            [half - 0.3, deep - 6.2, low],
            [half - 0.3, deep - 6.2, lintel + 0.3],
            [-half + 0.3, deep - 6.2, lintel + 0.3],
        ],
        0x35373a,
        1.,
    );
    let steps = 17.;
    for i in js::range(0., steps) {
        let o = deep - 1. - i * 0.3;
        let y = low + 0.165 * (i + 1.);
        b.box_(Mat::GRANITE, d + k * 2., axis(d) + x + s * o, (low + y) / 2., 0.32, y - low, 4.6, 0x7f7e7a);
        b.box_(Mat::STEEL, d - k * 2.4, axis(d) + x + s * o, (low + y) / 2., 0.32, y - low, 3.2, 0x55595c);
    }
    for u in [-4., -2.45, -0.9] {
        b.rod(Mat::BASE, at(u, deep - 0.7, low + 1.), at(u, deep - 5.8, low + 3.7), 0.05, 0x26292b, 0.);
    }
    for u in [-0.4, 4.2] {
        b.rod(Mat::STEEL, at(u, deep - 0.9, low + 0.95), at(u, deep - 5.8, low + 3.6), 0.03, 0xc7ccce, 0.);
    }
    // Lift room in teal glass.
    let e = half + 3.4;
    let from = low + 7.4;
    let to = head + 3.4;
    let o = 3.4;
    b.pole(mat("front-panel"), d + k * (e - 0.4), axis(d + k * e) + x + s * o, (low + from) / 2., 1.25, from - low, stone);
    for y in js::upto(low + 2.1, from, 1.9) {
        b.pole(Mat::BASE, d + k * (e - 0.4), axis(d + k * e) + x + s * o, y, 1.28, 0.16, 0xb98f80);
    }
    b.box_(Mat::STEEL, d + k * e, axis(d + k * e) + x + s * o, (from + to) / 2., 6.4, to - from, 6.4, 0x4f8486);
    for j in js::range_to(0., 4.) {
        let y = from + (to - from) * j / 4.;
        let u = (j / 4. - 0.5) * 6.4;
        b.box_(Mat::STEEL, d + k * e, axis(d + k * e) + x + s * o, y, 6.5, 0.09, 6.5, 0x9fbcba);
        for q in [-1., 1.] {
            b.box_(Mat::STEEL, d + k * e + u, axis(d + k * e) + x + s * o + q * 3.22, (from + to) / 2., 0.06, to - from, 0.08, 0x9fbcba);
            b.box_(Mat::STEEL, d + k * e + q * 3.22, axis(d + k * e) + x + s * o + u, (from + to) / 2., 0.08, to - from, 0.06, 0x9fbcba);
        }
    }
    b.pole(mat("front-panel"), d + k * e, axis(d + k * e) + x + s * o, to + 0.5, 1.3, 1., 0xcdb9ab);
    let Some(name) = name else { return };
    let y = head + 1.7;
    let q = axis(d) + x + s * 0.9;
    b.box_(Mat::PAINT, d, q, y, 0.4, 2.3, 6., 0xc9cdcd);
    b.face(name, d, q + s * 0.23, y, 5.8, 2.175, s * HALF, WHITE, 0.);
}

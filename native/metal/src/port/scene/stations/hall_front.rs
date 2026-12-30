//! src/scene/stations/hall-front.ts
use super::gyeongin_halls::{Arch, Crown, End, Hall, Head, Lift, Portal};
use crate::geom::Vector3;
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::{Batch, HALF, P, ProfilePoint, Sweep, WHITE, random};

const PANEL: Mat = mat("front-panel");
/// Street front below a hall over the tracks: glazed bays between piers, and
///  doors under a blue name band in the middle bays. Soyosan (#25122), Deokgye
///  (#24936), Seokgye (#28298), Baegun (#25133) and Singil (#24478).
///  `x` is the wall and s points to the street.
///  `gate`는 지도에 있는 출구의 거리와 뚫린 자리의 반폭이다. 있으면 문 칸을 그 자리에 놓고, 출구의 모형이 문을
///  대신하도록 비워 둔다. 반폭은 1.9 m까지 칸에 든다.
#[allow(clippy::too_many_arguments)]
pub fn hall_front(b: &Batch, a: f64, z: f64, x: f64, s: f64, hall: &Hall, axis: &dyn Fn(f64) -> f64, band: Option<Mat>, gate: Option<[f64; 2]>) {
    let low = -1.7;
    let high = 1.2;
    let (mid, n) = match gate {
        // 문 칸의 양쪽으로 들어가는 만큼 칸을 놓는다.
        Some([at, _]) => {
            let [before, after] = [at - a, z - at].map(|room| js::max(0., js::floor((room - 1.5 - 2.3) / 4.6)));
            (at + (after - before) * 2.3, before + after + 1.)
        }
        None => ((a + z) / 2., js::max(1., js::floor((z - a - 3.) / 4.6))),
    };
    let plinth = match gate {
        Some([at, half]) => vec![[a + 0.6, at - half], [at + half, z - 0.6]],
        None => vec![[a + 0.6, z - 0.6]],
    };
    for [p, q] in plinth {
        b.sweep_with(
            Mat::CEMENT,
            p,
            q,
            &[P(x + s * 0.06, low - 0.5), P(x + s * 0.06, low + 0.02)],
            0x8f8c85,
            2.4,
            8.,
            Sweep { shift: Some(&axis), ..Default::default() },
        );
    }
    for i in js::range_to(0., n) {
        let d = mid + (i - n / 2.) * 4.6;
        b.box_(PANEL, d, axis(d) + x + s * 0.06, (low + high) / 2., 0.24, high - low, 0.62, hall.wall);
    }
    // A door bay lies on the centre line of the front.
    let centre = gate.map_or(if n % 2. != 0. { mid } else { mid + 2.3 }, |[at, _]| at);
    for i in js::range(0., n) {
        let d = mid + (i - (n - 1.) / 2.) * 4.6;
        let q = axis(d) + x + s * 0.05;
        let door = js::abs(d - centre) < 0.1;
        if door && gate.is_some() {
            // 문틀만 두른다. 문과 손잡이는 출구의 모형에 있다.
            b.box_(Mat::STEEL, d, q, high - 0.05, 0.09, 0.08, 3.98, 0x9ba1a3);
            for o in [-1.96, 1.96] {
                b.box_(Mat::STEEL, d + o, q, (low + high) / 2., 0.09, high - low, 0.07, 0x9ba1a3);
            }
            continue;
        }
        for y in [low + 0.05, high - 0.05, if door { low + 2.2 } else { low + 0.75 }] {
            b.box_(Mat::STEEL, d, q, y, 0.09, 0.08, 3.98, 0x9ba1a3);
        }
        for &o in if door { &[-1.96, -1.2, 0., 1.2, 1.96][..] } else { &[-1.96, -0.66, 0.66, 1.96] } {
            b.box_(Mat::STEEL, d + o, q, (low + high) / 2., 0.09, high - low, 0.07, 0x9ba1a3);
        }
        if door {
            for o in [-0.12, 0.12] {
                b.box_(Mat::STEEL, d + o, q + s * 0.08, low + 1.05, 0.03, 0.5, 0.03, 0xd7dbdc);
            }
        }
    }
    if let Some(form) = hall.portal.as_ref().filter(|form| form.crown != Crown::Barrel) {
        portal(b, centre, axis(centre) + x, s, low, form, band);
        return;
    }
    let Some(band) = band else { return };
    let q = axis(centre) + x + s * 1.12;
    b.box_(Mat::PAINT, centre, q, 2.36, 0.16, 1.02, 8.2, 0xb9bebf);
    b.face(band, centre, q + s * 0.092, 2.36, 8.06, 0.94, s * HALF, WHITE, 0.);
}
/// Porch in front of the doors: two piers, a lintel with the name band and a
///  crown. Jungdong (#25332, #30891) has a mint arch, Onsu (#28296, #28299) a tiled
///  gable. The depth and the width are estimates.
fn portal(b: &Batch, d: f64, x: f64, s: f64, low: f64, form: &Portal, band: Option<Mat>) {
    let &Portal { paint, crown, fill } = form;
    // Onsu spans three bays with pink piers at the ends.
    let onsu = crown == Crown::Gable;
    let deep = 3.4;
    let half = if onsu { 6.5 } else { 4.75 };
    let under = 1.55;
    let top = 2.75;
    let q = x + s * deep;
    let key = if crown == Crown::Arch { Mat::BASE } else { PANEL };
    for k in [-1., 1.] {
        b.box_(key, d + k * half, q - s * 0.32, (low + under) / 2., 0.62, under - low, 0.74, if onsu { 0xcfab9c } else { paint });
        b.box_(Mat::BASE, d + k * half, q - s * 0.32, low + 0.12, 0.68, 0.24, 0.8, 0x4a4643);
    }
    b.box_(key, d, q - s * 0.3, (under + top) / 2., 0.6, top - under, half * 2. + 0.74, paint);
    for k in [-1., 1.] {
        b.box_(key, d + k * (half + 0.07), x + s * (deep - 0.6) / 2., (under + top) / 2., deep - 0.6, top - under, 0.6, paint);
    }
    b.box_(Mat::BASE, d, x + s * deep / 2., top + 0.07, deep + 0.16, 0.14, half * 2. + 0.9, 0x9d9a93);
    b.box_(Mat::BASE, d, x + s * deep / 2., low - 0.02, deep + 0.3, 0.06, half * 2. + 0.9, 0x9a958b);
    b.box_(Mat::BASE, d, x + s * deep / 2., under - 0.03, deep - 0.5, 0.06, half * 2. - 0.6, 0xc9c5ba);
    for k in [-2.6, 0., 2.6] {
        b.box_(Mat::LAMP, d + k, x + s * deep / 2., under - 0.075, 0.9, 0.04, 0.3, 0xfff4dd);
    }
    // The way in is open: a dim recess with the first steps to the hall.
    let inner = x + s * 0.16;
    b.box_(Mat::BASE, d, inner, (low + under) / 2., 0.1, under - low, half * 2. - 0.74, if onsu { 0xaea9a1 } else { 0x35312e });
    // A teal booth hides the stairs (#28296).
    if onsu {
        b.box_(Mat::BASE, d + 1.3, x + s * 1.1, (low + under) / 2., 1.9, under - low - 0.1, 4.6, 0x3aa7ad);
        b.box_(Mat::STEEL, d + 1.1, x + s * 2.07, low + 1.75, 0.05, 0.95, 1.7, 0x23507a);
        b.box_(Mat::BASE, d - 3.6, x + s * 0.24, (low + under) / 2. - 0.3, 0.08, under - low - 0.7, 2.6, 0x35312e);
    }
    for i in js::range(0., if onsu { 0. } else { 9. }) {
        let rise = 0.17 * (i + 1.);
        b.box_(Mat::GRANITE, d + (i - 1.5) * 0.32, x + s * 1.15, low + rise / 2., 1.7, rise, 0.34, 0x9c9890);
    }
    if !onsu {
        let (foot, end) = (b.coord(d - 0.6, x + s * 2.05, low + 1.), b.coord(d + 2.1, x + s * 2.05, low + 2.4));
        b.rod(Mat::STEEL, foot, end, 0.03, 0xc7ccce, 0.);
    }
    // The crown is an extruded outline standing on the lintel.
    let n = if onsu { 2. } else { 12. };
    let r = if onsu { 3.3 } else { 2.35 };
    let rise = if onsu { 2.9 } else { 2.35 };
    let at = |i: f64, k: f64| {
        if onsu {
            [d + (i - 1.) * r * k, top + 0.14 + (if i == 1. { rise * k } else { 0. })]
        } else {
            [d - r * k * js::cos(PI * i / n), top + 0.14 + rise * k * js::sin(PI * i / n)]
        }
    };
    let back = q - s * 0.62;
    for (face, k, colour, key) in [(q, 1., paint, key), (q + s * 0.02, 0.72, fill, Mat::BASE)] {
        for i in js::range(0., n) {
            if onsu && k < 1. {
                continue;
            }
            let [u0, y0] = at(i, k);
            let [u1, y1] = at(i + 1., k);
            let foot = top + 0.14;
            let p = [b.coord(u0, face, foot), b.coord(u1, face, foot), b.coord(u1, face, y1), b.coord(u0, face, y0)];
            if s > 0. {
                b.quad(key, p[0], p[1], p[2], p[3], colour, 2.4);
            } else {
                b.quad(key, p[1], p[0], p[3], p[2], colour, 2.4);
            }
        }
    }
    for i in js::range(0., n) {
        let [u0, y0] = at(i, 1.);
        let [u1, y1] = at(i + 1., 1.);
        b.quad(Mat::BASE, b.coord(u0, q, y0), b.coord(u1, q, y1), b.coord(u1, back, y1), b.coord(u0, back, y0), paint, 2.4);
        b.quad(Mat::BASE, b.coord(u1, q, y1), b.coord(u0, q, y0), b.coord(u0, back, y0), b.coord(u1, back, y1), paint, 2.4);
    }
    for i in js::range(0., n) {
        let [u0, y0] = at(i, 1.);
        let [u1, y1] = at(i + 1., 1.);
        let foot = top + 0.14;
        let p = [b.coord(u0, back, foot), b.coord(u1, back, foot), b.coord(u1, back, y1), b.coord(u0, back, y0)];
        if s > 0. {
            b.quad(key, p[1], p[0], p[3], p[2], paint, 2.4);
        } else {
            b.quad(key, p[0], p[1], p[2], p[3], paint, 2.4);
        }
    }
    if let Some(band) = band {
        b.face(band, d, q + s * 0.012, (under + top) / 2., 8.06, 0.94, s * HALF, WHITE, 0.);
    }
}
/// How far the street front of Juan stands out from its mapped outline, which
/// is straight. The front in the photos (#19391, #25136) is bowed over its whole
/// length; the depth is an estimate. `u` runs from -1 to 1 along the front.
pub fn juan_bulge(u: f64) -> f64 {
    0.4 + 8.6 * (1. - u * u)
}
/// Bowed front of Juan: blank panels, a band of glass under wide eaves and a
/// strip of windows with a brown frame towards one end `k`.
#[allow(clippy::too_many_arguments)]
pub fn juan_front(b: &Batch, a: f64, z: f64, x: f64, s: f64, k: f64, hall: &Hall, axis: &dyn Fn(f64) -> f64) {
    let low = -1.7;
    let top = hall.top;
    let sill = top - 3.7;
    let head = top - 0.55;
    let n = 24.;
    let mid = (a + z) / 2.;
    let half = (z - a) / 2.;
    let at = |u: f64, y: f64, q: f64| b.coord(mid + u * half, axis(mid + u * half) + x + s * (juan_bulge(u) + q), y);
    let wall = |key: Mat, u: f64, v: f64, y0: f64, y1: f64, color: u32, q: f64, tile: f64| {
        let (u, v) = if s < 0. { (v, u) } else { (u, v) };
        b.quad(key, at(u, y0, q), at(v, y0, q), at(v, y1, q), at(u, y1, q), color, tile);
    };
    let eave = |u: f64| 2.7 - 0.5 * js::abs(u);
    for i in js::range(0., n) {
        let u = -1. + 2. * i / n;
        let v = u + 2. / n;
        let m = (u + v) / 2.;
        wall(PANEL, u, v, low, sill, hall.wall, 0., 2.4);
        wall(Mat::STEEL, u, v, sill, head, hall.glass, 0., 1.);
        wall(PANEL, u, v, head, top, hall.wall, 0., 2.4);
        b.rod(Mat::STEEL, at(u, sill, 0.03), at(u, head, 0.03), 0.06, 0xc6cbc7, 0.);
        b.rod(Mat::STEEL, at(u, sill + 1.05, 0.03), at(v, sill + 1.05, 0.03), 0.045, 0xc6cbc7, 0.);
        b.rod(Mat::STEEL, at(m, sill, 0.03), at(m, head, 0.03), 0.04, 0xc6cbc7, 0.);
        if m * k > 0.5 {
            wall(Mat::BASE, u, v, sill - 3.5, sill - 2.3, 0x8d5a48, 0.03, 1.);
            wall(Mat::STEEL, u, v, sill - 3.36, sill - 2.44, hall.glass, 0.05, 1.);
            b.rod(Mat::STEEL, at(u, sill - 3.4, 0.06), at(u, sill - 2.4, 0.06), 0.05, 0x8d5a48, 0.);
        }
        // Eaves: soffit, fluted edge and the sheet over them.
        let (p, q) = if s > 0. { (u, v) } else { (v, u) };
        let (soffit, crest) = (top + 0.02, top + 0.86);
        let back = |w: f64| b.coord(mid + w * half, axis(mid + w * half) + x - s * 3., top + 0.62);
        b.quad(Mat::BASE, at(q, top - 0.08, 0.), at(p, top - 0.08, 0.), at(p, soffit, eave(p)), at(q, soffit, eave(q)), 0xa8a59b, 1.);
        b.quad(Mat::BASE, at(p, soffit, eave(p)), at(q, soffit, eave(q)), at(q, crest, eave(q)), at(p, crest, eave(p)), 0xc4bdb0, 1.);
        b.quad(Mat::BASE, at(p, crest, eave(p)), at(q, crest, eave(q)), back(q), back(p), hall.roof, 1.);
        for w in [u, m] {
            b.rod(Mat::BASE, at(w, soffit, eave(w) + 0.03), at(w, crest, eave(w) + 0.03), 0.07, 0xa79d90, 0.);
        }
    }
    for u in [-1., 1.] {
        let back = |y: f64| b.coord(mid + u * half, axis(mid + u * half) + x - s * 3., y);
        let faces = u * s > 0.;
        let end = |key: Mat, y0: f64, y1: f64, q: f64, color: u32| {
            let p = [at(u, y0, q), back(y0), back(y1), at(u, y1, q)];
            if faces {
                b.quad(key, p[0], p[1], p[2], p[3], color, 2.4);
            } else {
                b.quad(key, p[1], p[0], p[3], p[2], color, 2.4);
            }
        };
        end(PANEL, low, top, 0., hall.wall);
        end(Mat::BASE, top + 0.02, top + 0.74, eave(u), 0xc4bdb0);
    }
}
/// Corner porch of Bugae at the end of the hall towards Incheon (#18974,
/// #28226, #25331): open to the street and along the tracks, with brown stone
/// piers, a blue band round the slab and a glazed barrel over it. The covered
/// stairs start behind it. Width, depth and height are estimates. `end` is the
/// end wall, `way` the running sense away from it.
#[allow(clippy::too_many_arguments)]
pub fn bugae_porch(
    b: &Batch,
    end: f64,
    way: f64,
    x: f64,
    s: f64,
    wide: f64,
    &Portal { paint, fill, .. }: &Portal,
    axis: &dyn Fn(f64) -> f64,
    band: Option<Mat>,
) {
    let low = -1.7;
    let under = 2.35;
    let top = 3.55;
    let deep = 8.4;
    let blue = 0x1f5fb4;
    let along = |t: f64| end + way * t;
    let across = |t: f64, u: f64| axis(along(t)) + x - s * u;
    let m = wide / 2.;
    b.box_(Mat::BASE, along(deep / 2.), across(deep / 2., m), low - 0.02, wide + 0.5, 0.06, deep + 0.4, 0x9a958b);
    // Piers at the street corner, by the hall and at the end of the inner wall.
    for [t, u] in [[deep - 0.45, 0.45], [0.5, 0.45], [deep - 0.45, wide - 0.45]] {
        b.box_(PANEL, along(t), across(t, u), (low + under) / 2., 0.9, under - low, 0.9, paint);
        b.box_(Mat::BASE, along(t), across(t, u), low + 0.14, 0.98, 0.28, 0.98, 0x4a4643);
    }
    b.box_(PANEL, along(deep / 2.), across(deep / 2., wide - 0.2), (low + under) / 2., 0.3, under - low, deep - 0.9, paint);
    // Slab with the band on the two open sides.
    let level = (under + top) / 2. - 0.12;
    b.box_(Mat::BASE, along(deep / 2.), across(deep / 2., m), (under + top) / 2., wide + 0.3, top - under, deep + 0.3, 0xc3bdb2);
    b.box_(Mat::PAINT, along(deep + 0.17), across(deep, m), level, wide + 0.34, 0.72, 0.06, blue);
    b.box_(Mat::PAINT, along(deep / 2.), across(deep / 2., -0.17), level, 0.06, 0.72, deep + 0.34, blue);
    if let Some(band) = band {
        b.face(band, along(deep + 0.215), across(deep, m), level, 6.1, 0.71, if way > 0. { PI } else { 0. }, WHITE, 0.);
    }
    b.box_(Mat::BASE, along(deep / 2.), across(deep / 2., m), under - 0.03, wide - 0.8, 0.06, deep - 0.6, 0x5d6468);
    for t in js::upto(1.4, deep, 2.2) {
        b.box_(Mat::STEEL, along(t), across(t, m), under - 0.16, wide - 0.9, 0.2, 0.16, 0x7b8184);
    }
    for u in [m - 1.8, m + 1.8] {
        b.box_(Mat::LAMP, along(deep / 2.), across(deep / 2., u), under - 0.28, 0.16, 0.05, 1.3, 0xfff4dd);
    }
    // Dim shaft with the first steps of the stairs and their middle rail.
    b.box_(Mat::BASE, along(0.06), across(0., m), (low + under) / 2., wide - 1.2, under - low, 0.08, 0x2c2f31);
    for i in js::range(0., 14.) {
        let rise = 0.17 * (i + 1.);
        let t = 4.7 - i * 0.33;
        b.box_(Mat::GRANITE, along(t), across(t, m - 0.5), low + rise / 2., wide - 3., rise, 0.34, 0x9c9890);
    }
    for u in [1.1, m - 0.5, wide - 2.1] {
        let (foot, head) = (b.coord(along(4.8), across(4.8, u), low + 1.), b.coord(along(0.3), across(0.3, u), low + 3.3));
        b.rod(Mat::STEEL, foot, head, 0.035, 0xc7ccce, 0.);
    }
    // Barrel over the slab, with a fan of glazing bars facing along the tracks.
    let r = 2.7;
    let n = 12.;
    let hoop = |i: f64, t: f64, r: f64| b.coord(along(t), across(t, m - r * js::cos(PI * i / n)), top + r * js::sin(PI * i / n));
    // Half the radius, in the order of factors which keeps the last bit.
    let small = |i: f64| {
        let t = deep - 0.48;
        b.coord(along(t), across(t, m - r * 0.5 * js::cos(PI * i / n)), top + r * 0.5 * js::sin(PI * i / n))
    };
    for i in js::range(0., n) {
        let p = [hoop(i, 0.1, r), hoop(i + 1., 0.1, r), hoop(i + 1., deep - 0.5, r), hoop(i, deep - 0.5, r)];
        b.quad(Mat::BASE, p[0], p[1], p[2], p[3], fill, 1.);
        b.quad(Mat::BASE, p[3], p[2], p[1], p[0], fill, 1.);
        let c = b.coord(along(deep - 0.55), across(deep - 0.55, m), top);
        let (u, v) = (hoop(i, deep - 0.55, r), hoop(i + 1., deep - 0.55, r));
        b.quad(Mat::BASE, c, u, v, c, 0xc9d2d4, 1.);
        b.quad(Mat::BASE, c, v, u, c, 0xc9d2d4, 1.);
        b.rod(Mat::PAINT, hoop(i, deep - 0.48, r), hoop(i + 1., deep - 0.48, r), 0.07, 0xe6e8e6, 0.);
        b.rod(Mat::PAINT, small(i), small(i + 1.), 0.04, 0xe6e8e6, 0.);
        if i % 2. == 0. && i != 0. {
            let hub = b.coord(along(deep - 0.48), across(deep - 0.48, m), top);
            b.rod(Mat::PAINT, hub, hoop(i, deep - 0.48, r), 0.04, 0xe6e8e6, 0.);
        }
    }
}
/// Street stairs under a glazed barrel, running down beside the building:
///  Sinimun (#18967), Hankuk Univ. of Foreign Studies (#18968), Wolgye
///  (#20242), Baegun (#18975, #25335), Dohwa (#18943, #18945), Ganseok (#18554,
///  #18942) and Juan (#19391, #25958). `top` is the
///  upper end, `way` the running sense downhill.
pub fn barrel_stair(b: &Batch, top: f64, way: f64, x: f64, s: f64, high: f64, hall: &Hall, axis: &dyn Fn(f64) -> f64, band: Option<Mat>) {
    let inner = 0.3;
    let outer = 3.9;
    let low = -1.7;
    let half = (outer - inner) / 2.;
    let middle = (outer + inner) / 2.;
    let flights = 3.;
    let steps = js::round((high - low) / flights / 0.168);
    let rise = (high - low) / flights / steps;
    let go = 0.3;
    let rest = 1.5;
    let at = |t: f64, u: f64, y: f64| b.coord(top + way * t, axis(top + way * t) + x + s * u, y);
    // Sheets and side walls are seen from the street and from the stairs.
    let both = |key: Mat, p: [Vector3; 4], color: u32, tile: f64| {
        b.quad(key, p[0], p[1], p[2], p[3], color, tile);
        b.quad(key, p[3], p[2], p[1], p[0], color, tile);
    };
    // Nodes of the walking line, from the landing at the hall downwards.
    let mut nodes = vec![[0., high], [1.6, high]];
    for k in js::range(0., flights) {
        let [t, y] = nodes[nodes.len() - 1];
        for i in js::range(0., steps) {
            b.box_(
                Mat::GRANITE,
                top + way * (t + (i + 0.5) * go),
                axis(top + way * (t + (i + 0.5) * go)) + x + s * middle,
                y - (i + 1.) * rise - 0.02 + rise / 2.,
                outer - inner - 0.3,
                rise,
                go + 0.02,
                0xb7b3aa,
            );
        }
        nodes.push([t + steps * go, y - steps * rise]);
        if k < flights - 1. {
            nodes.push([t + steps * go + rest, y - steps * rise]);
        }
    }
    let arch = [0., 1., 2., 3., 4., 5., 6., 7., 8.].map(|i| {
        let a = PI * i / 8.;
        [middle - half * js::cos(a), 2.2 + 1.15 * js::sin(a)]
    });
    let frame = 0xdde1dd;
    let porch = hall.porch.unwrap();
    let rib = |t: f64, y: f64, r: f64| {
        for w in arch.windows(2) {
            b.rod(Mat::PAINT, at(t, w[0][0], y + w[0][1]), at(t, w[1][0], y + w[1][1]), r, frame, 0.);
        }
        for u in [inner, outer] {
            b.rod(Mat::PAINT, at(t, u, y - 0.25), at(t, u, y + 2.2), r, frame, 0.);
        }
    };
    // Juan (#19391): every second sheet of the tube is nearly black.
    let mut dark = false;
    for pair in nodes.windows(2) {
        let ([p, h], [q, g]) = (pair[0], pair[1]);
        let n = js::max(1., js::round((q - p) / 1.7));
        for j in js::range(0., n) {
            let roof = if hall.oriel.is_some() && dark { 0x2b3937 } else { porch };
            dark = !dark;
            let t0 = p + (q - p) * j / n;
            let t1 = p + (q - p) * (j + 1.) / n;
            let y0 = h + (g - h) * j / n;
            let y1 = h + (g - h) * (j + 1.) / n;
            for w in arch.windows(2) {
                both(
                    Mat::STEEL,
                    [
                        at(t0, w[0][0], y0 + w[0][1]),
                        at(t1, w[0][0], y1 + w[0][1]),
                        at(t1, w[1][0], y1 + w[1][1]),
                        at(t0, w[1][0], y0 + w[1][1]),
                    ],
                    roof,
                    1.,
                );
            }
            for u in [inner, outer] {
                both(PANEL, [at(t0, u, y0 - 0.42), at(t1, u, y1 - 0.42), at(t1, u, y1 + 0.95), at(t0, u, y0 + 0.95)], hall.wall, 2.4);
                both(Mat::STEEL, [at(t0, u, y0 + 0.95), at(t1, u, y1 + 0.95), at(t1, u, y1 + 2.2), at(t0, u, y0 + 2.2)], roof, 1.);
            }
            both(
                Mat::CEMENT,
                [at(t0, inner, y0 - 0.42), at(t1, inner, y1 - 0.42), at(t1, outer, y1 - 0.42), at(t0, outer, y0 - 0.42)],
                0x8f8c86,
                2.4,
            );
            rib(t0, y0, 0.045);
        }
        if q - p < 2. {
            b.box_(
                Mat::GRANITE,
                top + way * (p + q) / 2.,
                axis(top + way * (p + q) / 2.) + x + s * middle,
                h - 0.06,
                outer - inner - 0.1,
                0.12,
                q - p + 0.06,
                0xb7b3aa,
            );
        }
        // Two posts carry each landing above the street.
        if q - p < 2. && h > 1. {
            for u in [inner + 0.3, outer - 0.3] {
                let d = top + way * (p + q) / 2.;
                b.box_(Mat::CEMENT, d, axis(d) + x + s * u, (h - 0.4 - 3.4) / 2., 0.42, h - 0.4 + 3.4, 0.42, 0xb3b0a8);
            }
        }
    }
    // The upper end is closed; the mouth carries a stouter hoop and the name.
    let [end, foot] = nodes[nodes.len() - 1];
    both(
        PANEL,
        [at(0., inner, high - 0.42), at(0., outer, high - 0.42), at(0., outer, high + 2.2), at(0., inner, high + 2.2)],
        hall.wall,
        2.4,
    );
    for w in arch.windows(2) {
        both(
            Mat::STEEL,
            [at(0., middle, high + 2.2), at(0., middle, high + 2.2), at(0., w[1][0], high + w[1][1]), at(0., w[0][0], high + w[0][1])],
            porch,
            1.,
        );
    }
    rib(end, foot, 0.13);
    let Some(band) = band else { return };
    let d = top + way * (end + 0.02);
    let q = axis(d) + x + s * middle;
    b.box_(Mat::PAINT, d, q, foot + 2.42, 3.46, 0.46, 0.1, 0xb9bebf);
    b.face(band, d + way * 0.06, q, foot + 2.42, 3.36, 0.392, if way > 0. { PI } else { 0. }, WHITE, 0.);
}
/// Middle of the Jemulpo front (#23351, #24556): a redder wall between two
/// taller piers, small square windows, and doors under a strip of glass.
pub fn front_block(b: &Batch, d: f64, x: f64, s: f64, hall: &Hall, paint: u32, axis: &dyn Fn(f64) -> f64, band: Option<Mat>) {
    let low = -1.7;
    let half = 15.;
    let pier = 5.4;
    let foot = 2.2;
    let q = axis(d) + x;
    let top = hall.top + 1.1;
    let high = hall.top + 2.3;
    let out = 1.35;
    b.box_(PANEL, d, q + s * out / 2., (foot + top) / 2., out, top - foot, half * 2. - pier, 0xe6ab9c);
    for k in [-1., 1.] {
        let u = d + k * half;
        let face = q + s * (out + 0.55);
        b.box_(PANEL, u, q + s * (out + 0.55) / 2., (low + high) / 2., out + 0.55, high - low, pier, paint);
        b.box_(Mat::BASE, u, q + s * (out + 0.55) / 2., high + 0.09, out + 0.75, 0.18, pier + 0.2, 0xe0a595);
        // A plain ring is set in the panels near the top.
        for i in js::range(0., 20.) {
            let at = |j: f64| b.coord(u + 1.45 * js::cos(j * PI / 10.), face + s * 0.03, hall.top - 1.5 + 1.45 * js::sin(j * PI / 10.));
            b.rod(Mat::PAINT, at(i), at(i + 1.), 0.035, 0x9d5c52, 0.);
        }
    }
    let front = q + s * (out + 0.03);
    for i in js::range(0., 4.) {
        let u = d + (i - 1.5) * 4.9;
        b.box_(Mat::STEEL, u, front, hall.top - 2.1, 0.07, 1.7, 1.9, hall.glass);
        for o in [-1., 1.] {
            b.box_(Mat::STEEL, u + o * 0.98, front + s * 0.03, hall.top - 2.1, 0.06, 1.8, 0.07, 0x9ba1a3);
        }
    }
    b.box_(Mat::STEEL, d, front, 4.15, 0.07, 1.25, half * 2. - pier - 1.4, hall.glass);
    for i in js::range_to(0., 9.) {
        b.box_(Mat::STEEL, d + (i / 9. - 0.5) * (half * 2. - pier - 1.4), front + s * 0.03, 4.15, 0.06, 1.25, 0.07, 0x9ba1a3);
    }
    // Eave over the doors with the name.
    b.box_(Mat::BASE, d, q + s * 2.05, 2.55, 1.5, 0.9, half * 2. - pier - 0.2, paint);
    if let Some(band) = band {
        b.face(band, d, q + s * 2.812, 2.55, 7.4, 0.86, s * HALF, WHITE, 0.);
    }
}
/// Lift shaft of glass between slender posts: Ganseok (#2532, #18554) with a
/// stepped cap, Hankuk Univ. of Foreign Studies (#18968) with a green one,
/// Baegun (#25335) level with the roof. Sizes are estimates.
pub fn lift_tower(b: &Batch, d: f64, x: f64, s: f64, hall: &Hall, &Lift { glass, crown, rise }: &Lift, axis: &dyn Fn(f64) -> f64) {
    let low = -1.7;
    let wide = 2.7;
    let high = hall.top + rise;
    let q = axis(d) + x + s * (wide / 2. + 0.1);
    b.box_(Mat::STEEL, d, q, (low + high) / 2., wide - 0.16, high - low, wide - 0.16, glass);
    for u in [-1., 1.] {
        for v in [-1., 1.] {
            b.box_(Mat::PAINT, d + u * (wide / 2. - 0.08), q + v * (wide / 2. - 0.08), (low + high) / 2., 0.18, high - low, 0.18, 0xc3c8c6);
        }
    }
    let n = js::round((high - low) / 1.75);
    for i in js::range(1., n) {
        b.box_(Mat::PAINT, d, q, low + (high - low) * i / n, wide - 0.08, 0.09, wide - 0.08, 0xc3c8c6);
    }
    b.box_(Mat::CEMENT, d, q, low - 0.9, wide + 0.1, 2.4, wide + 0.1, 0x9b978f);
    for i in js::range(0., 3.) {
        b.box_(Mat::PAINT, d, q, high + 0.16 + i * 0.36, wide + 0.16 + i * 0.18, 0.24, wide + 0.16 + i * 0.18, crown);
    }
}
/// Pale blue arches under the brick hall of Ganseok (#2532), on brick piers
/// for the side that stands clear of the tracks. Bay and rise are estimates.
#[allow(clippy::too_many_arguments)]
pub fn arcade(b: &Batch, a: f64, z: f64, x: f64, s: f64, top: f64, hall: &Hall, axis: &dyn Fn(f64) -> f64) {
    let n = js::round((z - a) / 7.3);
    let bay = (z - a) / n;
    let wide = 0.9;
    let low = -1.7;
    let half = bay / 2. - wide / 2.;
    let under = |u: f64| top - 0.35 - 1.75 * (1. - js::sqrt(1. - js::pow(js::min(1., js::abs(u) / half), 2.)));
    for i in js::range(0., n) {
        let mid = a + (i + 0.5) * bay;
        let m = 10.;
        let at = |j: f64, y: f64, o: f64| {
            let u = -half + 2. * half * j / m;
            b.coord(mid + u, axis(mid + u) + x + s * (0.06 - o), y)
        };
        for j in js::range(0., m) {
            let p = under(-half + 2. * half * j / m);
            let q = under(-half + 2. * half * (j + 1.) / m);
            b.quad(Mat::BASE, at(j, p, 0.), at(j + 1., q, 0.), at(j + 1., top + 0.1, 0.), at(j, top + 0.1, 0.), hall.stripe, 1.);
            b.quad(Mat::BASE, at(j, p, 0.), at(j + 1., q, 0.), at(j + 1., q, 0.35), at(j, p, 0.35), hall.stripe, 1.);
        }
    }
    for i in js::range_to(0., n) {
        let d = js::min(z - wide / 2., js::max(a + wide / 2., a + i * bay));
        let q = axis(d) + x;
        b.box_(Mat::BASE, d, q - s * 0.12, top - 1.02, 0.38, 2.24, wide, hall.stripe);
        b.box_(PANEL, d, q - s * 0.3, (low + top - 2.1) / 2., 0.75, top - 2.1 - low, wide, hall.wall);
    }
}
/// Half-round window in a coloured surround above the eaves, Ganseok (#2532);
/// the top of the one towards exit 1 shows in #18554.
pub fn brow(b: &Batch, d: f64, x: f64, s: f64, hall: &Hall, paint: u32, axis: &dyn Fn(f64) -> f64) {
    let r = 3.1;
    let ring = 0.85;
    let foot = hall.top - 1.1;
    let q = axis(d) + x + s * 0.32;
    let n = 14.;
    let at = |i: f64, k: f64, face: f64| b.coord(d - k * js::cos(PI * i / n), face, foot + k * js::sin(PI * i / n));
    let both = |key: Mat, p: [Vector3; 4], color: u32| {
        b.quad(key, p[0], p[1], p[2], p[3], color, 1.);
    };
    for i in js::range(0., n) {
        both(Mat::STEEL, [at(i, 0.02, q), at(i + 1., 0.02, q), at(i + 1., r, q), at(i, r, q)], hall.glass);
        both(
            Mat::PAINT,
            [at(i, r, q + s * 0.1), at(i + 1., r, q + s * 0.1), at(i + 1., r + ring, q + s * 0.1), at(i, r + ring, q + s * 0.1)],
            paint,
        );
        both(
            Mat::PAINT,
            [
                at(i, r + ring, q + s * 0.1),
                at(i + 1., r + ring, q + s * 0.1),
                at(i + 1., r + ring, q - s * 0.75),
                at(i, r + ring, q - s * 0.75),
            ],
            paint,
        );
    }
    for i in js::range(1., 7.) {
        b.rod(Mat::PAINT, at(i * 2., 0.7, q + s * 0.05), at(i * 2., r, q + s * 0.05), 0.045, 0xe6ded2, 0.);
    }
    for i in js::range(0., n) {
        b.rod(Mat::PAINT, at(i, 0.7, q + s * 0.05), at(i + 1., 0.7, q + s * 0.05), 0.045, 0xe6ded2, 0.);
    }
    for k in [-1., 1.] {
        b.box_(Mat::PAINT, d + k * (r + ring + 0.75), q + s * 0.06, foot + 0.28, 0.24, 0.56, 2.1, paint);
    }
    b.box_(Mat::PAINT, d, q + s * 0.06, foot - 0.1, 0.24, 0.2, r * 2. + 0.4, paint);
}
/// Roofs which are not flat. Onsu (#26100, #28296) carries a red bow along
/// each front with glazing under it; Sinimun (#18967) a ribbed green hip.
/// The rises are estimates.
pub fn hall_roof(b: &Batch, a: f64, z: f64, l: f64, r: f64, hall: &Hall, axis: &dyn Fn(f64) -> f64) {
    let foot = hall.top + 0.34;
    if let Some(bow) = hall.bow {
        let rise = |d: f64| 4.2 * js::sin(PI * js::max(0., js::min(1., (d - a) / (z - a))));
        let lift = |d: f64, _x: f64, y: f64| foot + (if y > 50. { rise(d) + y - 100. } else { 0. });
        let across = |points: &[ProfilePoint], color: u32, key: Mat| {
            let along = Sweep { shift: Some(axis), height: Some(&lift), ..Default::default() };
            b.sweep_with(key, a, z, points, color, 2.4, 3.2, along);
        };
        across(&[P(l - 0.9, 100.), P(r + 0.9, 100.)], hall.roof, Mat::BASE);
        for [x, s] in [[l, -1.], [r, 1.]] {
            across(&[P(x + s * 0.05, 0.), P(x + s * 0.05, 100.)], hall.glass, Mat::STEEL);
            across(&[P(x + s * 0.9, 100.1), P(x + s * 0.9, 99.05), P(x + s * 0.02, 99.05)], bow, Mat::BASE);
        }
        let n = js::floor((z - a) / 3.4);
        for i in js::range(1., n) {
            let d = a + (z - a) * i / n;
            let h = rise(d);
            if h > 1.1 {
                for [x, s] in [[l, -1.], [r, 1.]] {
                    b.box_(Mat::BASE, d, axis(d) + x + s * 0.09, foot + h / 2., 0.09, h, 0.14, 0xd9d7d1);
                }
            }
        }
    }
    if let Some(hip) = hall.hip {
        let mid = (a + z) / 2.;
        let half = js::min(16., (z - a) / 2. - 1.);
        let ridge = foot + if half < 16. { 1.9 } else { 2.8 };
        let inset = half / 2.;
        let m = (l + r) / 2.;
        let at = |u: f64, x: f64, y: f64| b.coord(mid + u, axis(mid + u) + x, y);
        let (q0, q1, p0, p1) = (at(-half + inset, m, ridge), at(half - inset, m, ridge), at(-half, l + 1., foot), at(half, l + 1., foot));
        let (s0, s1) = (at(-half, r - 1., foot), at(half, r - 1., foot));
        for p in [[p0, p1, q1, q0], [s1, s0, q0, q1], [s0, p0, q0, q0], [p1, s1, q1, q1]] {
            b.quad(Mat::BASE, p[0], p[1], p[2], p[3], hip, 1.);
            b.quad(Mat::BASE, p[3], p[2], p[1], p[0], hip, 1.);
        }
        // Standing seams towards both streets.
        for i in js::range(1., 20.) {
            let u = -half + 2. * half * i / 20.;
            let top = js::max(-half + inset, js::min(half - inset, u));
            let k = js::min(1., (half - js::abs(u)) / inset);
            for x in [l + 1., r - 1.] {
                b.rod(
                    Mat::PAINT,
                    at(u, x, foot + 0.04),
                    at(if js::abs(u) > half - inset { u } else { top }, x + (m - x) * k, foot + (ridge - foot) * k + 0.04),
                    0.05,
                    if half < 16. { 0x5aa1d8 } else { 0x78ab9b },
                    0.,
                );
            }
        }
    }
}
/// Baegun (#25335, #18975): broad steps from the street straight into the
/// front under a green barrel, and the name on its first hoop.
pub fn front_mouth(b: &Batch, d: f64, x: f64, s: f64, glass: u32, axis: &dyn Fn(f64) -> f64, band: Option<Mat>) {
    let low = -1.7;
    let half = 2.5;
    let steps = 15.;
    let go = 0.32;
    let rise = 0.16;
    let q = axis(d) + x;
    let far = steps * go + 0.9;
    let floor = low + steps * rise;
    for i in js::range(0., steps) {
        let h = rise * (steps - i);
        b.box_(Mat::GRANITE, d, q + s * (0.9 + (i + 0.5) * go), low + h / 2., go + 0.01, h, half * 2. - 0.3, 0x9d988f);
    }
    b.box_(Mat::GRANITE, d, q + s * 0.45, (low + floor) / 2., 0.9, floor - low, half * 2. - 0.3, 0x9d988f);
    b.box_(Mat::BASE, d, q + s * 0.04, floor + 1.45, 0.1, 2.9, half * 2. - 0.5, 0x2f3231);
    let spring = floor + 1.5;
    let at = |i: f64, u: f64| b.coord(d - half * js::cos(PI * i / 12.), q + s * u, spring + half * 0.96 * js::sin(PI * i / 12.));
    let both = |key: Mat, p: [Vector3; 4], color: u32| {
        b.quad(key, p[0], p[1], p[2], p[3], color, 1.);
        b.quad(key, p[3], p[2], p[1], p[0], color, 1.);
    };
    let n = 4.;
    for j in js::range(0., n) {
        for i in js::range(0., 12.) {
            both(
                Mat::STEEL,
                [at(i, far * j / n), at(i + 1., far * j / n), at(i + 1., far * (j + 1.) / n), at(i, far * (j + 1.) / n)],
                glass,
            );
        }
    }
    for j in js::range_to(0., n) {
        for i in js::range(0., 12.) {
            b.rod(
                Mat::PAINT,
                at(i, far * j / n),
                at(i + 1., far * j / n),
                if j == n { 0.16 } else { 0.06 },
                if j == n { 0x9fb8b0 } else { 0xd5dcd8 },
                0.,
            );
        }
    }
    for k in [-1., 1.] {
        b.box_(Mat::CEMENT, d + k * half, q + s * far / 2., (low + floor + 0.75) / 2., far, floor + 0.75 - low, 0.3, 0xaaa69d);
        for j in js::range(0., n) {
            both(
                Mat::STEEL,
                [
                    b.coord(d + k * half, q + s * far * j / n, floor + 0.7),
                    b.coord(d + k * half, q + s * far * (j + 1.) / n, floor + 0.7),
                    b.coord(d + k * half, q + s * far * (j + 1.) / n, spring),
                    b.coord(d + k * half, q + s * far * j / n, spring),
                ],
                glass,
            );
        }
    }
    let Some(band) = band else { return };
    b.box_(Mat::PAINT, d, q + s * (far + 0.05), spring + 0.35, 0.12, 0.62, 4.3, 0xb9bebf);
    b.face(band, d, q + s * (far + 0.12), spring + 0.35, 4.2, 0.49, s * HALF, WHITE, 0.);
}
/// Arched centre of a street front: Dujeong (#18709) a broad pink segment,
/// Seonghwan (#19098) a tall grey bay under a green barrel, Seojeongni
/// (#26605) a cream tower. Wall, large glazed
/// arch over the doors and the name between them. Sizes are estimates.
pub fn arch_front(
    b: &Batch,
    d: f64,
    x: f64,
    s: f64,
    arch: &Arch,
    axis: &dyn Fn(f64) -> f64,
    glass: u32,
    band: Option<Mat>,
    name: Option<Mat>,
) {
    let &Arch { half, spring, rise, paint, roof, deep, .. } = arch;
    let low = -1.7;
    let n = 16.;
    let back = axis(d) + x - s * 0.4;
    let face = axis(d) + x + s * deep;
    let at = |i: f64, q: f64, k: f64| [d - half * k * js::cos(PI * i / n), q, spring + rise * k * js::sin(PI * i / n)];
    let quad = |key: Mat, p: [[f64; 3]; 4], color: u32, tile: f64| {
        let g = p.map(|[u, q, y]| b.coord(u, q, y));
        b.quad(key, g[0], g[1], g[2], g[3], color, tile);
    };
    let sill = arch.sill.unwrap_or(3.7);
    let head = arch.door.unwrap_or(sill - 1.3);
    let inner = 0.74;
    for i in js::range(0., n) {
        let (p, q, u, v) = (at(i, face, 1.), at(i + 1., face, 1.), at(i + 1., face, inner), at(i, face, inner));
        quad(PANEL, [p, q, u, v], paint, 2.4);
        let (g, h) = (at(i, face - s * 0.25, inner), at(i + 1., face - s * 0.25, inner));
        quad(Mat::STEEL, [[g[0], g[1], sill], [h[0], h[1], sill], h, g], glass, 1.);
        quad(
            Mat::BASE,
            [at(i, back, 1.02), at(i + 1., back, 1.02), at(i + 1., face + s * 0.35, 1.02), at(i, face + s * 0.35, 1.02)],
            roof,
            1.,
        );
    }
    // Piers beside the opening, the lintel and the side walls.
    for k in [-1., 1.] {
        b.box_(PANEL, d + k * half * (1. + inner) / 2., face - s * 0.2, (low + spring) / 2., 0.4, spring - low, half * (1. - inner), paint);
        b.box_(PANEL, d + k * (half - 0.15), (back + face) / 2., (low + spring) / 2., js::abs(face - back), spring - low, 0.3, paint);
    }
    let wide = half * 2. * inner;
    b.box_(PANEL, d, face - s * 0.2, (sill + head) / 2., 0.4, sill - head, wide, paint);
    b.box_(Mat::STEEL, d, face - s * 1.1, (low + head) / 2., 0.08, head - low, wide, 0x2f3c40);
    for i in js::range_to(0., 8.) {
        let u = d + (i / 8. - 0.5) * wide;
        let y = spring + rise * inner * js::sqrt(js::max(0., 1. - js::pow(1. - i / 4., 2.)));
        b.box_(Mat::STEEL, u, face - s * 1.04, (low + head) / 2., 0.07, head - low, 0.07, 0x9ba1a3);
        if i != 0. && i < 8. {
            b.box_(Mat::BASE, u, face - s * 0.2, (sill + y) / 2., 0.09, y - sill, 0.1, 0xdfe2de);
        }
    }
    for y in [spring, spring + rise * inner * 0.5] {
        let w = if y == spring { wide } else { wide * js::sqrt(0.75) };
        b.box_(Mat::BASE, d, face - s * 0.19, y, 0.08, 0.1, w, 0xdfe2de);
    }
    // Seonghwan (#19098): beside the bay the wall comes down in steps, each under
    // a quarter round of green glass. Sizes are estimates.
    for i in js::range(0., arch.steps) {
        const GREEN: u32 = 0x2f7a5c;
        let r = 2.5;
        let u = d + s * (half + i * r);
        let top = 8.7 - i * 1.45;
        let (q0, q1) = (back, face - s * 0.7);
        b.box_(PANEL, u + s * r / 2., (q0 + q1) / 2., (low + top) / 2., js::abs(q1 - q0), top - low, r, paint);
        for j in js::range(0., 6.) {
            let [p, q] = [j, j + 1.].map(|j| [u + s * r * js::sin(j / 6. * PI / 2.), top + r * js::cos(j / 6. * PI / 2.)]);
            quad(Mat::STEEL, [[p[0], q0, p[1]], [q[0], q0, q[1]], [q[0], q1, q[1]], [p[0], q1, p[1]]], GREEN, 1.);
            quad(Mat::STEEL, [[q[0], q0, q[1]], [p[0], q0, p[1]], [p[0], q1, p[1]], [q[0], q1, q[1]]], GREEN, 1.);
            let mut fan = [[u, q1, top], [p[0], q1, p[1]], [q[0], q1, q[1]], [u, q1, top]];
            quad(Mat::STEEL, fan, glass, 1.);
            fan.reverse();
            quad(Mat::STEEL, fan, glass, 1.);
            if j % 2. == 0. {
                b.rod(Mat::BASE, b.coord(u, q1 + s * 0.04, top), b.coord(p[0], q1 + s * 0.04, p[1]), 0.03, 0xa9c4b4, 0.);
            }
        }
    }
    // Seonghwan (#19098): the blue name board stands over the lintel.
    if let Some(name) = name.filter(|_| sill - head > 2.) {
        b.box_(Mat::PAINT, d, face + s * 0.1, sill - 0.7, 0.2, 2.4, 6.3, 0xc9cdcd);
        b.face(name, d, face + s * 0.21, sill - 0.7, 6.1, 2.2875, s * HALF, WHITE, 0.);
    }
    // Dujeong (#18709, #24570): a flat slab on round posts before the doors, the
    // name board in the glass over it. The size is an estimate.
    if arch.porch {
        let o = face + s * 2.1;
        b.box_(Mat::BASE, d, o, head + 0.45, 4.4, 0.9, 12.4, 0xd6cfc8);
        for k in [-5.6, -2., 2., 5.6] {
            b.pole(Mat::BASE, d + k, face + s * 3.7, (low + head) / 2., 0.34, head - low, 0xb9b2aa);
        }
        if let Some(name) = name {
            b.box_(Mat::PAINT, d, face + s * 0.16, head + 2.45, 0.24, 2.4, 6.3, 0x3d4a63);
            b.face(name, d, face + s * 0.29, head + 2.45, 6.1, 2.2875, s * HALF, WHITE, 0.);
        }
        if let Some(band) = band {
            b.face(band, d, face + s * 4.32, head + 0.45, 7.06, 0.82, s * HALF, WHITE, 0.);
        }
        return;
    }
    let Some(band) = band else { return };
    b.box_(Mat::PAINT, d, face + s * 0.06, head + 0.68, 0.12, 0.9, 7.2, 0xb9bebf);
    b.face(band, d, face + s * (0.125 + b.print_gap(d)), head + 0.68, 7.06, 0.82, s * HALF, WHITE, 0.);
}
/// Bowed front of pale panels with a raised middle, Jinwi (#24953, #19096):
/// glazing in three rows and an open bay with a green glass shaft at the
/// doors. The bow and the heights are estimates.
pub fn bowed_front(b: &Batch, d: f64, x: f64, s: f64, half: f64, hall: &Hall, axis: &dyn Fn(f64) -> f64, band: Option<Mat>) {
    let low = -1.7;
    let n = 16.;
    let bulge = 2.7;
    let top = hall.top;
    let h = top - low;
    let out = |u: f64| s * (0.25 + bulge * (1. - u * u));
    let set = |u: f64, y: f64, q: f64| b.coord(d + u * half, axis(d + u * half) + x + out(u) + s * q, y);
    let at = |u: f64, y: f64| set(u, y, 0.);
    let quad = |key: Mat, u: f64, v: f64, y0: f64, y1: f64, color: u32, q: f64, tile: f64| {
        b.quad(key, set(u, y0, q), set(v, y0, q), set(v, y1, q), set(u, y1, q), color, tile);
    };
    // Rows of glass: lower and upper edge as shares of the height, reach.
    let rows = [[0.05, 0.33, 0.62], [0.37, 0.53, 0.94], [0.57, 0.74, 0.5]];
    for i in js::range(0., n) {
        let u = -1. + 2. * i / n;
        let v = u + 2. / n;
        let m = js::abs((u + v) / 2.);
        let crest = top + (if m < 0.62 { 1.5 } else { 0.35 });
        let bay = m < 0.2;
        let mut from = if bay { low + h * 0.33 } else { low };
        if bay {
            quad(Mat::BASE, u, v, low, from, 0x8b8e90, -1.6, 1.);
        }
        for [p, q, reach] in rows {
            // Doors and the recess take the middle of the lowest row.
            if m > reach || p < 0.1 && bay {
                continue;
            }
            quad(PANEL, u, v, from, low + h * p, hall.wall, 0., 2.4);
            quad(Mat::STEEL, u, v, low + h * p, low + h * q, hall.glass, -0.12, 1.);
            b.rod(Mat::STEEL, at(u, low + h * p), at(u, low + h * q), 0.05, 0xd9dcdb, 0.);
            b.rod(Mat::STEEL, at(u, low + h * (p + q) / 2.), at(v, low + h * (p + q) / 2.), 0.045, 0xd9dcdb, 0.);
            from = low + h * q;
        }
        quad(PANEL, u, v, from, crest, hall.wall, 0., 2.4);
        b.quad(
            Mat::BASE,
            at(u, crest),
            at(v, crest),
            b.coord(d + v * half, axis(d + v * half) + x - s * 0.5, crest),
            b.coord(d + u * half, axis(d + u * half) + x - s * 0.5, crest),
            hall.roof,
            1.,
        );
    }
    for k in [-1., 1.] {
        // Ends of the raised part and of the whole front.
        for [u, y0, y1] in [[k * 0.625, top + 0.35, top + 1.5], [k, low, top + 0.35]] {
            let back = |y: f64| b.coord(d + u * half, axis(d + u * half) + x - s * 0.5, y);
            b.quad(PANEL, at(u, y0), back(y0), back(y1), at(u, y1), hall.wall, 2.4);
        }
        b.box_(PANEL, d + k * 0.2 * half, axis(d) + x + out(0.2) - s * 0.35, low + h * 0.165, 0.7, h * 0.33, 0.5, hall.wall);
    }
    let q = axis(d) + x + out(0.);
    b.box_(Mat::STEEL, d, q - s * 1.1, low + h * 0.165, 0.9, h * 0.33, 2.2, 0x4b9a7c);
    for k in [-1., 1.] {
        b.box_(Mat::STEEL, d + k * 1.12, q - s * 0.62, low + h * 0.165, 0.1, h * 0.33, 0.1, 0xc9cdcd);
    }
    let Some(band) = band else { return };
    b.box_(Mat::PAINT, d, q + s * 0.1, low + h * 0.35, 0.16, 1.02, 8.2, 0xb9bebf);
    b.face(band, d, q + s * (0.185 + b.print_gap(d)), low + h * 0.35, 8.06, 0.94, s * HALF, WHITE, 0.);
}
/// Dark roof before Dongducheon (#18960): flat over the doors at one end, it
/// climbs along the front to a peak above the eaves at the other. `k` points
/// to the low end. The curve and its depth are estimates.
pub fn swept_roof(b: &Batch, d: f64, x: f64, s: f64, k: f64, half: f64, hall: &Hall, axis: &dyn Fn(f64) -> f64, band: Option<Mat>) {
    let low = -1.7;
    let deep = 4.;
    let thick = 0.62;
    let dark = 0x55585b;
    let curve = [
        [-1., 1.7],
        [-0.42, 1.7],
        [-0.2, 2.1],
        [0.02, 3.2],
        [0.2, 4.9],
        [0.37, 7.2],
        [0.52, 9.8],
        [0.64, 12.2],
        [0.76, 14.2],
        [0.84, 14.7],
        [1., 13.6],
    ];
    let lift = (hall.top + 2.3 - 1.7) / 13.;
    let high = |y: f64| 1.7 + (y - 1.7) * lift;
    let at = |u: f64, q: f64, y: f64| b.coord(d - k * u * half, axis(d - k * u * half) + x + s * q, y);
    let both = |key: Mat, p: [Vector3; 4], color: u32| {
        b.quad(key, p[0], p[1], p[2], p[3], color, 1.);
        b.quad(key, p[3], p[2], p[1], p[0], color, 1.);
    };
    for pair in curve.windows(2) {
        let ([u, p], [v, r]) = (pair[0], pair[1]);
        let y = high(p);
        let h = high(r);
        both(Mat::BASE, [at(u, 0., y + thick), at(v, 0., h + thick), at(v, deep, h + thick), at(u, deep, y + thick)], dark);
        both(Mat::BASE, [at(u, 0., y), at(v, 0., h), at(v, deep, h), at(u, deep, y)], 0x8d8f8f);
        both(Mat::BASE, [at(u, deep, y), at(v, deep, h), at(v, deep, h + thick), at(u, deep, y + thick)], dark);
        // Glass below the curve up to the pale block at the high end.
        if v <= 0.65 {
            both(Mat::STEEL, [at(u, 0.9, low), at(v, 0.9, low), at(v, 0.9, h), at(u, 0.9, y)], hall.glass);
            b.rod(Mat::STEEL, at(v, 0.95, low), at(v, 0.95, h), 0.06, 0xc6cbcb, 0.);
        }
    }
    for y in js::upto(1.7, hall.top, 2.2) {
        // The curve ends above the hall, so there is always one.
        let i = curve.iter().position(|&[_, q]| high(q) > y).unwrap().max(1);
        let ([u, p], [v, r]) = (curve[i - 1], curve[i]);
        let from = u + (v - u) * js::max(0., js::min(1., (y - high(p)) / js::max(0.01, high(r) - high(p))));
        if from < 0.62 {
            b.rod(Mat::STEEL, at(from, 0.95, y), at(0.64, 0.95, y), 0.05, 0xc6cbcb, 0.);
        }
    }
    let wide = 0.34 * half;
    let m = d - k * 0.81 * half;
    b.box_(PANEL, m, axis(m) + x + s * 1.65, (low + hall.top - 0.2) / 2., 3.3, hall.top - 0.2 - low, wide, hall.wall);
    b.box_(
        Mat::STEEL,
        m + k * wide * 0.28,
        axis(m) + x + s * 3.32,
        (low + hall.top) / 2. + 0.4,
        0.08,
        hall.top - low - 3.,
        wide * 0.24,
        hall.glass,
    );
    for u in [-0.96, -0.5] {
        b.box_(PANEL, d - k * u * half, axis(d) + x + s * (deep - 0.4), (low + 1.7) / 2., 0.5, 1.7 - low, 0.5, hall.wall);
    }
    let Some(band) = band else { return };
    let e = d + k * 0.72 * half;
    b.box_(Mat::PAINT, e, axis(e) + x + s * (deep + 0.09), 1.7 + thick / 2., 0.14, 0.78, 6.4, 0xb9bebf);
    b.face(band, e, axis(e) + x + s * (deep + 0.165 + b.print_gap(e)), 1.7 + thick / 2., 6.3, 0.735, s * HALF, WHITE, 0.);
}
/// Glazed bay standing out from the hall over the square, Juan (#19391,
/// #25136): rounded ends, a tiled skirt with a salmon edge, a dark slit in the
/// middle and a flat roof beyond the glass. Sizes are estimates.
#[allow(clippy::too_many_arguments)]
pub fn oriel(b: &Batch, d: f64, x: f64, s: f64, low: f64, hall: &Hall, axis: &dyn Fn(f64) -> f64, drop: f64) {
    let half = 8.6;
    let deep = 5.;
    let n = 14.;
    let top = hall.top - drop;
    let sill = low + 2.3;
    let out = 1.9;
    let reach = |i: f64, y: f64, k: f64| {
        let u = -1. + 2. * i / n;
        let o = deep * js::pow(1. - js::pow(js::abs(u), 4.), 0.5) + k * (if js::abs(u) < 1. { 1. } else { 0. });
        b.coord(d + u * (half + k), axis(d + u * half) + x + s * o, y)
    };
    let at = |i: f64, y: f64| reach(i, y, 0.);
    for i in js::range(0., n) {
        let slit = i == n / 2. || i == n / 2. - 1.;
        b.quad(PANEL, at(i, low), at(i + 1., low), at(i + 1., sill), at(i, sill), if slit { hall.glass } else { hall.wall }, 2.4);
        b.quad(Mat::STEEL, at(i, sill), at(i + 1., sill), at(i + 1., top), at(i, top), if slit { 0x2f4a48 } else { hall.glass }, 1.);
        b.quad(
            Mat::BASE,
            reach(i, sill - 0.3, 0.04),
            reach(i + 1., sill - 0.3, 0.04),
            reach(i + 1., sill, 0.04),
            reach(i, sill, 0.04),
            0xc98f76,
            1.,
        );
        b.quad(
            Mat::BASE,
            reach(i, low, 0.04),
            reach(i + 1., low, 0.04),
            reach(i + 1., low + 0.28, 0.04),
            reach(i, low + 0.28, 0.04),
            0xc98f76,
            1.,
        );
        b.rod(Mat::STEEL, at(i, sill), at(i, top), 0.05, 0xc6cbc7, 0.);
        b.rod(Mat::STEEL, at(i, (sill + top) / 2.), at(i + 1., (sill + top) / 2.), 0.045, 0xc6cbc7, 0.);
        let (p, q) = (at(i, low), at(i + 1., low));
        let inner = |j: f64, y: f64| b.coord(d + (-1. + 2. * j / n) * half, axis(d + (-1. + 2. * j / n) * half) + x - s * 0.2, y);
        b.quad(Mat::BASE, p, q, inner(i + 1., low), inner(i, low), 0xa9a69c, 1.);
        for [y, k] in [[top, out], [top + 0.62, out]] {
            b.quad(
                Mat::BASE,
                reach(i, y, k),
                reach(i + 1., y, k),
                inner(i + 1., y),
                inner(i, y),
                if y > top { hall.roof } else { 0xc4c0b4 },
                1.,
            );
        }
        b.quad(
            Mat::BASE,
            reach(i, top, out),
            reach(i + 1., top, out),
            reach(i + 1., top + 0.62, out),
            reach(i, top + 0.62, out),
            0xb8a99a,
            1.,
        );
    }
    // Tiled block under the room, set back from its rim.
    for k in [-1., 1.] {
        let q = axis(d) + x + s * (deep / 2. - 1.1);
        b.box_(PANEL, d + k * (half / 2. + 0.2), q, (low - 1.7) / 2., half - 2.6, low + 1.7, deep - 0.6, hall.wall);
    }
    // The slit runs down to the street as a glazed lift shaft.
    b.box_(Mat::STEEL, d, axis(d) + x + s * (deep - 0.75), (low - 1.7) / 2., 1.4, low + 1.7, 2.4, hall.glass);
    for k in [-1., 1.] {
        b.box_(Mat::STEEL, d + k * 1.2, axis(d) + x + s * (deep - 0.05), (low - 1.7) / 2., 0.1, low + 1.7, 0.1, 0xc6cbc7);
    }
}
/// South end of Uijeongbu station from its OSM footprint, west to east: metres
/// from the stopping centre and to the right, for a train to Seoul.
const UIJEONGBU_END: [(f64, f64); 16] = [
    (-95.5, 51.2),
    (-93.5, 50.8),
    (-84.8, 46.3),
    (-77.2, 39.),
    (-74.2, 34.),
    (-72., 28.4),
    (-69.5, 22.3),
    (-68.1, 16.7),
    (-67.2, 8.9),
    (-67.4, 0.4),
    (-68.5, -4.6),
    (-71., -13.3),
    (-76.5, -22.7),
    (-83.5, -30.8),
    (-87., -34.4),
    (-95.5, -38.1),
];
/// Curved south end of Uijeongbu, seen in the photo from the south-west
/// (#18963): a band of glass between blank panels and louvred sheets, under a
/// dark overhanging roof, with a visor near the middle. `centre` is the
/// stopping centre and `open` the span of the doors to the platforms. Walls
/// reach the street beyond `clear`. The heights are estimates.
#[allow(clippy::too_many_arguments)]
pub fn curved_end(
    b: &Batch,
    centre: f64,
    k: f64,
    deck: f64,
    hall: &Hall,
    axis: &dyn Fn(f64) -> f64,
    clear: &dyn Fn(f64) -> f64,
    open: Option<[f64; 2]>,
) {
    let outline = &UIJEONGBU_END;
    let top = hall.top;
    let tall = top + 1.7;
    let (sill, head, eave) = (tall * 0.45 - 1.7, tall * 0.67 - 1.7, tall * 0.87 - 1.7);
    let n = outline.len();
    let at = |i: usize, y: f64, q: f64| {
        let (u, v) = outline[i];
        let (e, f) = outline[i.saturating_sub(1)];
        let (g, h) = outline[(i + 1).min(n - 1)];
        // Outward is to the south, square to the neighbours.
        let m = js::hypot(&[g - e, h - f]);
        let d = centre + k * (u - (h - f) / m * q);
        b.coord(d, axis(d) + k * (v + (g - e) / m * q), y)
    };
    let back = |i: usize, y: f64| {
        let d = centre + k * -95.6;
        b.coord(d, axis(d) + k * outline[i].1, y)
    };
    for i in 0..n - 1 {
        let j = i + 1;
        let (p, q) = (outline[i].1, outline[j].1);
        let m = (p + q) / 2.;
        let quad = |key: Mat, lo: f64, hi: f64, o: f64, color: u32, tile: f64| {
            b.quad(key, at(i, lo, o), at(j, lo, o), at(j, hi, o), at(i, hi, o), color, tile);
        };
        let door = open.is_some_and(|[l, r]| js::max(p * k, q * k) > l && js::min(p * k, q * k) < r);
        let foot = if js::abs(m) > clear(js::sign(m)) + 3. {
            -1.7
        } else if door {
            deck + 3.2
        } else {
            deck - 1.16
        };
        let under = deck - 1.16;
        b.quad(Mat::CEMENT, back(i, under), back(j, under), at(j, under, 0.), at(i, under, 0.), 0x8b8984, 2.4);
        // The doors take the lower part of the glass in the middle.
        let from = js::max(sill, foot);
        if foot < sill {
            quad(PANEL, foot, sill, 0., hall.wall, 2.4);
        }
        quad(Mat::STEEL, from, head, -0.1, hall.glass, 1.);
        quad(Mat::BASE, head, eave, 0., 0xa9aeae, 1.);
        for l in js::range(1., 6.) {
            let h = head + (eave - head) * l / 6.;
            quad(Mat::BASE, h - 0.09, h + 0.09, 0.05, 0x7f8686, 1.);
        }
        for l in js::range_to(0., 3.) {
            let h = from + (head - from) * l / 3.;
            b.rod(Mat::STEEL, at(i, h, 0.), at(j, h, 0.), 0.05, 0xd3d8d7, 0.);
        }
        // Uprights about 1.7 m apart.
        let (e, f) = (at(i, from, 0.), at(j, from, 0.));
        let bays = js::max(1., js::round(js::hypot(&[f.x - e.x, f.z - e.z]) / 1.7));
        for l in js::range(0., bays) {
            let g = *e.clone().lerp(f, l / bays);
            let mut h = g;
            h.y += head - from;
            b.rod(Mat::STEEL, g, h, 0.05, 0xd3d8d7, 0.);
        }
        quad(Mat::BASE, eave, eave + 0.5, 1.1, 0x4d555b, 1.);
        b.quad(Mat::BASE, at(i, eave, 0.), at(j, eave, 0.), at(j, eave, 1.1), at(i, eave, 1.1), 0x747b7e, 1.);
        let lid = eave + 0.5;
        b.quad(Mat::BASE, at(i, lid, 1.1), at(j, lid, 1.1), back(j, lid), back(i, lid), 0x4d555b, 1.);
    }
    // Visor over the way in.
    let root = tall * 0.74 - 1.7;
    let o = |l: usize| if l == 5 { 0.2 } else { 6.4 };
    let y = |l: usize| root + if l == 5 { 0.2 } else { 0.9 };
    for i in 5..9 {
        let j = i + 1;
        for (h, c) in [(0., 0x747b7e), (0.35, 0x4d555b)] {
            b.quad(Mat::BASE, at(i, root + h, 0.), at(j, root + h, 0.), at(j, y(j) + h, o(j)), at(i, y(i) + h, o(i)), c, 1.);
        }
        b.quad(Mat::BASE, at(i, y(i), o(i)), at(j, y(j), o(j)), at(j, y(j) + 0.35, o(j)), at(i, y(i) + 0.35, o(i)), 0x4d555b, 1.);
    }
}

/// Long front of Jiksan (#19099, #31558): white tiles between red bands, a
/// row of small windows on a pink strip, tall green panes about the middle and
/// a green shaft under the sign. OSM gives one front of this length, left of a
/// train for Sinchang. The openings are counted, their sizes estimated.
#[allow(clippy::too_many_arguments)]
pub fn jiksan_front(b: &Batch, a: f64, z: f64, x: f64, s: f64, hall: &Hall, axis: &dyn Fn(f64) -> f64, band: Option<Mat>) {
    const TILE: u32 = 0xd9a9a2;
    const GREEN: u32 = 0x5b8f76;
    let low = -1.7;
    let tall = hall.top - low;
    let mid = (a + z) / 2.;
    let y = |share: f64| low + tall * share;
    let pane = |key: Mat, o: f64, w: f64, p: f64, q: f64, color: u32, out: f64| {
        let (u, v) = (mid + o - w / 2., mid + o + w / 2.);
        let at = |d: f64, h: f64| b.coord(d, axis(d) + x + s * out, y(h));
        b.quad(key, at(u, p), at(v, p), at(v, q), at(u, q), color, if key == PANEL { 1.6 } else { 1. });
    };
    let along = || Sweep { shift: Some(axis), ..Default::default() };
    b.sweep_with(PANEL, a, z, &[P(x + s * 0.25, low), P(x + s * 0.25, hall.top)], hall.wall, 1.6, 8., along());
    for (p, q) in [(0.005, 0.03), (0.2, 0.215), (0.62, 0.635), (0.755, 0.77), (0.935, 0.96)] {
        b.sweep_with(Mat::BASE, a, z, &[P(x + s * 0.28, y(p)), P(x + s * 0.28, y(q))], 0xb4625c, 1., 8., along());
    }
    // Sixteen windows, with wider gaps beside the shaft. Those next to it have
    // a tall green pane below, between pink tiles.
    for k in [-1., 1.] {
        pane(PANEL, k * 17.4, 17.6, 0.635, 0.755, TILE, 0.27);
        pane(PANEL, k * 8.8, 9.4, 0.36, 0.62, TILE, 0.27);
        for (i, o) in [5.7, 8.8, 12., 14.6, 17.4, 20., 22.7, 25.4].into_iter().enumerate() {
            pane(Mat::STEEL, k * o, 1.35, 0.64, 0.75, 0x47565c, 0.3);
            if i < 3 {
                pane(Mat::STEEL, k * o, 1.45, 0.36, 0.62, GREEN, 0.3);
                for h in [0.42, 0.49, 0.56] {
                    pane(Mat::BASE, k * o, 1.45, h, h + 0.005, 0xc9d2cc, 0.32);
                }
            }
        }
        for o in [2., 17.4, 20.9] {
            pane(Mat::STEEL, k * o, 1.25, 0.38, 0.46, GREEN, 0.3);
        }
    }
    pane(PANEL, 0., 2.9, 0.215, 0.93, TILE, 0.27);
    pane(Mat::STEEL, 0., 1.1, 0.2, 0.93, GREEN, 0.31);
    // Ground floor: glazed doors on both sides of the shaft and wide windows.
    for (o, w, q) in [(-21., 6.4, 0.14), (-8., 3., 0.16), (5.4, 4.6, 0.16), (13.4, 6., 0.16), (21.4, 2.2, 0.15)] {
        pane(Mat::STEEL, o, w, 0.004, q, 0x3f5258, 0.3);
        let n = js::round(w / 1.5);
        for i in js::range_to(0., n) {
            pane(Mat::BASE, o - w / 2. + w * i / n, 0.07, 0.004, q, 0xc9cdcb, 0.33);
        }
    }
    let Some(band) = band else { return };
    let d = mid + 5.4;
    let q = axis(d) + x + s * 0.42;
    b.box_(Mat::PAINT, d, q, y(0.183), 0.14, 0.8, 6.2, 0xb9bebf);
    b.face(band, d, q + s * 0.08, y(0.183), 6.1, 0.712, s * HALF, WHITE, 0.);
}

/// Half-round name sign on the roof: Juan (#25136), Dohwa (#18943), Gwanak
/// (#28267), Sungkyunkwan Univ. (#25141, #26624) and Hwaseo (#24950).
pub fn disc_sign(b: &Batch, d: f64, x: f64, y: f64, name: Mat, color: u32, rim: u32) {
    let r = 3.5;
    let n = 14.;
    let at = |i: f64, o: f64, k: f64| b.coord(d - r * k * js::cos(PI * i / n), x + o, y + r * k * js::sin(PI * i / n));
    for i in js::range(0., n) {
        for s in [-1., 1.] {
            b.quad(
                Mat::PAINT,
                b.coord(d, x + s * 0.24, y),
                at(i, s * 0.24, 1.),
                at(i + 1., s * 0.24, 1.),
                b.coord(d, x + s * 0.24, y),
                rim,
                1.,
            );
            b.quad(
                Mat::PAINT,
                b.coord(d, x + s * 0.26, y),
                at(i, s * 0.26, 0.9),
                at(i + 1., s * 0.26, 0.9),
                b.coord(d, x + s * 0.26, y),
                color,
                1.,
            );
        }
        b.quad(Mat::PAINT, at(i, -0.24, 1.), at(i + 1., -0.24, 1.), at(i + 1., 0.24, 1.), at(i, 0.24, 1.), rim, 1.);
    }
    for s in [-1., 1.] {
        b.face(name, d, x + s * 0.28, y + 0.98, 4.9, 1.8375, s * HALF, WHITE, 0.);
    }
    for k in [-2.4, 2.4] {
        b.box_(Mat::STEEL, d + k, x, y - 0.5, 0.16, 1., 0.16, 0x7d8486);
    }
}
/// End of the hall rising towards the square, with the roof climbing to it.
/// Jeongok (#18959) folds the end into pale and dark facets around a slanted
/// window; Yeoncheon (#18958) frames a deep glazed end and scatters light and
/// dark sheets over its grey sides. The rise and the folds are estimates.
pub fn rising_end(
    b: &Batch,
    a: f64,
    z: f64,
    l: f64,
    r: f64,
    s: f64,
    slab: f64,
    hall: &Hall,
    &Head { rise, kind, panels }: &Head,
    axis: &dyn Fn(f64) -> f64,
) {
    let top = hall.top + 0.34;
    let end = (if s < 0. { l } else { r }) + s * 0.02;
    let from = (l + r) / 2. - s * (r - l) * 0.12;
    let face = end + s * 0.05;
    let p = |d: f64, x: f64, y: f64| b.coord(d, axis(d) + x, y);
    b.quad(
        Mat::BASE,
        p(a - 0.12, from, top),
        p(z + 0.12, from, top),
        p(z + 0.12, end, top + rise),
        p(a - 0.12, end, top + rise),
        hall.roof,
        1.,
    );
    for d in [a, z] {
        b.quad(PANEL, p(d, from, top - 0.34), p(d, end, top - 0.34), p(d, end, top + rise), p(d, from, top), hall.wall, 2.4);
    }
    b.quad(PANEL, p(a, end, top - 0.34), p(z, end, top - 0.34), p(z, end, top + rise), p(a, end, top + rise), hall.wall, 2.4);
    if kind == End::Frame {
        // Dark reveal with tall panes, the side walls carried past it.
        let low = slab + 2.6;
        let high = top + rise - 0.9;
        b.box_(Mat::BASE, (a + z) / 2., axis((a + z) / 2.) + face, (low + high) / 2., 0.12, high - low, z - a - 3.2, 0x33373a);
        b.box_(
            Mat::STEEL,
            (a + z) / 2.,
            axis((a + z) / 2.) + face + s * 0.06,
            (low + high) / 2. - 0.3,
            0.08,
            high - low - 1.3,
            z - a - 6.,
            hall.glass,
        );
        for i in js::range_to(0., 6.) {
            b.box_(
                Mat::STEEL,
                a + 3. + (z - a - 6.) * i / 6.,
                axis((a + z) / 2.) + face + s * 0.12,
                (low + high) / 2. - 0.3,
                0.08,
                high - low - 1.3,
                0.09,
                0xc3c7c8,
            );
        }
        for d in [a + 0.8, z - 0.8] {
            b.box_(PANEL, d, axis(d) + face + s * 0.8, (low + high) / 2., 1.7, high - low + 1.6, 1.6, hall.wall);
        }
        b.box_(Mat::BASE, (a + z) / 2., axis((a + z) / 2.) + face + s * 0.8, high + 0.45, 1.7, 0.9, z - a, hall.roof);
        let rng = random(9011.);
        let floors = js::max(1., js::round((hall.top - slab - 1.5) / 4.1));
        let storey = (hall.top - slab - 1.3) / floors;
        for d in [a, z] {
            for _ in 0..90 {
                let u = rng.next();
                let x = (if s < 0. { r } else { l }) + (end - (if s < 0. { r } else { l })) * u;
                let crest = top - 0.6 + js::max(0., (x - from) * s) / js::abs(end - from) * rise;
                let wide = 1.5 + rng.next() * 1.7;
                let h = 0.5 + rng.next() * 0.25;
                let y = slab + 1.5 + rng.next() * (crest - slab - 2.6);
                let out = if d == a { -0.17 } else { 0.17 };
                let tone = panels[(js::floor(rng.next() * panels.len() as f64)) as usize];
                // Leave the windows of each storey free.
                let part = ((y - slab - 1.3) / storey) % 1.;
                let tall = (h + wide * 0.14) / storey;
                if y < hall.top - 0.3 && part + tall > 0.33 && part < 0.77 {
                    continue;
                }
                b.quad(
                    Mat::BASE,
                    p(d + out, x - wide / 2., y),
                    p(d + out, x + wide / 2., y + wide * 0.14),
                    p(d + out, x + wide / 2. + 0.45, y + h + wide * 0.14),
                    p(d + out, x - wide / 2. + 0.45, y + h),
                    tone,
                    1.,
                );
            }
        }
        return;
    }
    // Rim of the end and two points pushed out of it. Everything between is flat.
    let w = z - a;
    let at = |u: f64, v: f64, q: f64| p(a + w * u, end + s * q, slab + (top + rise - slab) * v);
    let m = |u: f64| if b.course.dir > 0. { u } else { 1. - u };
    let rim =
        [[0., 0.04, 0.], [0.36, -0.05, 0.], [0.72, -0.05, 0.], [1., 0.1, 0.], [1., 0.72, 0.], [0.74, 1., 0.], [0.2, 1., 0.], [0., 0.6, 0.]];
    let q = [0.36, 0.55, 3.1];
    let v = [0.7, 0.38, 3.4];
    let side = |key: Mat, corners: [[f64; 3]; 3], color: u32| {
        let [e, f, g] = corners.map(|[u, y, o]| at(m(u), y, o));
        b.quad(key, e, f, g, g, color, 2.4);
    };
    let tri = |i: [f64; 3], j: [f64; 3], h: [f64; 3], color: u32| side(PANEL, [i, j, h], color);
    let (pale, dark) = (panels[0], panels[1]);
    tri(rim[0], rim[1], q, pale);
    tri(rim[1], v, q, dark);
    tri(rim[1], rim[2], v, pale);
    tri(rim[2], rim[3], v, dark);
    tri(rim[4], v, rim[3], pale);
    tri(rim[4], rim[5], v, pale);
    side(Mat::STEEL, [rim[5], q, v], hall.glass);
    tri(rim[5], rim[6], q, pale);
    tri(rim[6], rim[7], q, dark);
    tri(rim[0], q, rim[7], pale);
    for i in js::range(1., 5.) {
        let t = i / 5.;
        let e = [rim[5][0] + (q[0] - rim[5][0]) * t, rim[5][1] + (q[1] - rim[5][1]) * t, q[2] * t];
        let f = [v[0] + (q[0] - v[0]) * t, v[1] + (q[1] - v[1]) * t, v[2] + (q[2] - v[2]) * t];
        b.rod(Mat::STEEL, at(m(e[0]), e[1], e[2] + 0.05), at(m(f[0]), f[1], f[2] + 0.05), 0.06, 0xd5d8d8, 0.);
    }
    // White columns under the folds.
    for u in [0.1, 0.36, 0.64, 0.9] {
        b.pole(Mat::BASE, a + w * u, axis(a + w * u) + end + s * 0.7, (slab - 1.7) / 2. + 0.2, 0.48, slab + 2.1, 0xe9eae7);
    }
}
/// Roof held clear of the hall on dark posts, over a glazed storey: Dangjeong
/// (#18867). The posts lean a little. Spans and heights are estimates.
pub fn floating_roof(b: &Batch, d: f64, l: f64, r: f64, half: f64, hall: &Hall, axis: &dyn Fn(f64) -> f64) {
    let top = hall.top + 0.34;
    let under = top + 5.;
    let x = (l + r) / 2.;
    let w = (r - l) / 2. + 2.4;
    let p = |u: f64, q: f64, y: f64| b.coord(d + u, axis(d + u) + x + q, y);
    let low = [[-half + 1.8, -w + 2.2], [half - 1.8, -w + 2.2], [half - 1.8, w - 2.2], [-half + 1.8, w - 2.2]];
    let mid = [[-half, -w, 1.5], [half, -w, 0.9], [half, w, 1.5], [-half, w, 0.9]];
    let crest = [[-half * 0.55, -w * 0.55], [half * 0.55, -w * 0.55], [half * 0.55, w * 0.55], [-half * 0.55, w * 0.55]];
    let low = low.map(|[u, q]| p(u, q, under));
    let mid = mid.map(|[u, q, y]| p(u, q, under + y));
    let crest = crest.map(|[u, q]| p(u, q, under + 2.3));
    b.quad(PANEL, low[0], low[1], low[2], low[3], 0x77797b, 2.4);
    for i in 0..4 {
        let j = (i + 1) % 4;
        b.quad(PANEL, low[i], low[j], mid[j], mid[i], 0x8d8f90, 2.4);
        b.quad(PANEL, mid[i], mid[j], crest[j], crest[i], 0xb9bcbd, 2.4);
    }
    b.quad(PANEL, crest[0], crest[1], crest[2], crest[3], 0xb9bcbd, 2.4);
    let g = [half - 5., w - 7.];
    for s in [-1., 1.] {
        b.box_(Mat::STEEL, d + s * g[0], axis(d) + x, top + 2.5, 2. * g[1], 5., 0.1, hall.glass);
        b.box_(Mat::STEEL, d, axis(d) + x + s * g[1], top + 2.5, 0.1, 5., 2. * g[0], hall.glass);
        // Glass balustrade of the open deck.
        b.box_(Mat::GLASS, d, axis(d) + x + s * (w - 2.7), top + 0.55, 0.04, 1.1, 2. * half - 3., 0xb4c6c9);
        for i in js::range_to(0., 3.) {
            let u = (i / 3. - 0.5) * (2. * half - 5.);
            b.rod(Mat::STEEL, p(u, s * (w - 4.), top), p(u * 1.06, s * (w - 3.3), under + 0.1), 0.34, 0x3b3e41, 0.);
        }
    }
}
/// Tiled front of Dongam against the bank (#24546, #18941): green half-round
/// windows over the doors, a glazed canopy on gold ribs and a half-round name
/// sign. Both sides carry the arches. Length and heights are estimates.
pub fn dongam_front(b: &Batch, d: f64, x: f64, s: f64, axis: &dyn Fn(f64) -> f64, name: Option<Mat>, band: Option<Mat>) {
    let low = -1.7;
    let top = 4.7;
    let half = 15.;
    let tile = 0xc9c6b6;
    let green = 0x2f6f55;
    let p = |u: f64, q: f64, y: f64| b.coord(d + u, axis(d + u) + x + s * q, y);
    for u in js::upto(-half, half - 0.1, 6.) {
        b.box_(PANEL, d + u + 3., axis(d + u + 3.) + x - s * 0.5, (low + top) / 2., 1., top - low, 6.02, tile);
    }
    for u in js::upto(-half, half - 0.1, 6.) {
        b.box_(Mat::BASE, d + u + 3., axis(d + u + 3.) + x - s * 0.4, top + 0.12, 1.3, 0.26, 6.02, green);
    }
    let n = 10.;
    for m in [-11., -4.4, 4.4, 11.] {
        let r = 1.75;
        let spring = 1.35;
        for i in js::range(0., n) {
            let at = |j: f64, k: f64, q: f64| p(m - r * k * js::cos(PI * j / n), q, spring + r * k * js::sin(PI * j / n));
            b.quad(Mat::BASE, at(i, 1., 0.1), at(i + 1., 1., 0.1), at(i + 1., 1.22, 0.1), at(i, 1.22, 0.1), green, 1.);
            b.quad(Mat::STEEL, p(m, 0.04, spring), at(i, 1., 0.04), at(i + 1., 1., 0.04), p(m, 0.04, spring), 0x3d6d63, 1.);
        }
        for k in [0.25, 0.5, 0.75] {
            b.rod(Mat::STEEL, p(m, 0.08, spring), p(m - r * js::cos(PI * k), 0.08, spring + r * js::sin(PI * k)), 0.06, green, 0.);
        }
        if js::abs(m) < 5. {
            continue;
        }
        // The outer two reach down to the plinth.
        b.box_(Mat::STEEL, d + m, axis(d + m) + x + s * 0.03, (spring - 1.) / 2., 0.06, spring + 1., 2. * r, 0x3d6d63);
        for k in [-1., 0., 1.] {
            b.box_(Mat::BASE, d + m + k * r, axis(d + m) + x + s * 0.07, (spring - 1.) / 2., 0.1, spring + 1., 0.14, green);
        }
    }
    // Doors between, under the name band and the canopy.
    b.box_(Mat::STEEL, d, axis(d) + x + s * 0.04, (low + 0.75) / 2., 0.08, 0.75 - low, 12., 0x2f3b3c);
    for i in js::range_to(0., 8.) {
        b.box_(Mat::STEEL, d - 6. + i * 1.5, axis(d) + x + s * 0.1, (low + 0.75) / 2., 0.08, 0.75 - low, 0.08, 0xb6babb);
    }
    if let Some(band) = band {
        b.box_(Mat::PAINT, d, axis(d) + x + s * 1.5, 1.3, 0.14, 0.86, 7.3, 0x1d57a8);
        b.face(band, d, axis(d) + x + s * 1.58, 1.3, 7.16, 0.84, s * HALF, WHITE, 0.);
    }
    for u in js::upto(-7.5, 7.4, 2.5) {
        b.quad(Mat::GLASS, p(u, 0., 2.9), p(u + 2.5, 0., 2.9), p(u + 2.5, 3.4, 1.95), p(u, 3.4, 1.95), 0x8fb9ad, 1.);
        b.rod(Mat::STEEL, p(u, 0., 2.85), p(u, 3.4, 1.9), 0.08, 0xa8945c, 0.);
    }
    b.rod(Mat::STEEL, p(7.5, 0., 2.85), p(7.5, 3.4, 1.9), 0.08, 0xa8945c, 0.);
    b.rod(Mat::STEEL, p(-7.5, 3.4, 1.92), p(7.5, 3.4, 1.92), 0.1, 0xa8945c, 0.);
    if let Some(name) = name {
        disc_sign(b, d - b.course.dir * 9., axis(d) + x - s * 0.4, top + 0.25, name, 0xd9d8ce, green);
    }
}
/// Byeongjeom (#24951): a round shaft of dark glass and two brown oriels hung
/// on the front. Their places along it are estimates.
pub fn byeongjeom_front(b: &Batch, d: f64, x: f64, s: f64, hall: &Hall, axis: &dyn Fn(f64) -> f64) {
    let k = -s;
    let low = -1.7;
    let at = d + k * 12.;
    b.pole(Mat::STEEL, at, axis(at) + x + s * 1., (low + hall.top + 1.) / 2., 2.5, hall.top + 1. - low, 0x34596b);
    for y in js::upto(low + 1.6, hall.top, 2.1) {
        b.pole(Mat::STEEL, at, axis(at) + x + s * 1., y, 2.53, 0.07, 0x8fa2aa);
    }
    b.pole(Mat::BASE, at, axis(at) + x + s * 1., hall.top + 1.05, 2.62, 0.18, 0xc3c8ca);
    for u in [4.5, 20.] {
        let e = d + k * u;
        let q = axis(e) + x + s * 0.6;
        let y = hall.top - 3.4;
        b.pole(Mat::BASE, e, q, y + 1.9, 1.15, 1.1, 0x7a4a3c);
        b.pole(Mat::STEEL, e, q, y + 0.5, 1., 1.8, 0x42606b);
        b.pole(Mat::BASE, e, q, y - 0.75, 1.15, 0.8, 0x7a4a3c);
        b.pole(Mat::BASE, e, q, y - 1.6, 0.6, 1., 0x7a4a3c);
    }
}

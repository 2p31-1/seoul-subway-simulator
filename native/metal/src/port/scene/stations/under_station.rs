//! `src/scene/stations/under-station.ts`.
use super::banghak_doors::banghak_doors;
use super::ganeung_front::{self, ganeung_front};
use super::gyeongin_halls::middle;
use super::mangwolsa_front::mangwolsa_front;
use super::street_face::StreetFace;
use crate::course::Platform;
use crate::geom::Vector3;
use crate::js;
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::way::{gap_at, siding_at};

// Surface stations of Line 1 with raised tracks have the hall under the platforms and
// a front towards one square. The extent along the track and the depth of the
// front are those of the mapped building (building=train_station); heights,
// colours and the bay pattern are read off the photographs. Metres along the
// track count towards Seoul and `side` 1 is the right-hand side seen that way.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    Curve,
    Arch,
    Slab,
    Piers,
    Gate,
}
struct Front {
    from: f64,
    to: f64,
    side: f64,
    at: f64,
    width: f64,
    deep: f64,
    wall: u32,
    lower: u32,
    glass: u32,
    roof: u32,
    shape: Shape,
    /// Slab fronts: window bands as height above the square, height and the
    /// number of separate windows (0 for one long band).
    rows: &'static [(f64, f64, f64)],
    /// Canopy over the doors, top above the square, and a top which rises in a
    /// quarter arc.
    canopy: Option<u32>,
    top: Option<f64>,
    swoop: bool,
    /// A metal upper part which rises and overhangs at the right-hand end.
    prow: bool,
}
#[rustfmt::skip]
#[allow(clippy::too_many_arguments)]
const fn front(
    [from, to]: [f64; 2], side: f64, at: f64, width: f64, deep: f64, [wall, lower, glass, roof]: [u32; 4], shape: Shape,
) -> Front {
    Front { from, to, side, at, width, deep, wall, lower, glass, roof, shape, rows: &[], canopy: None, top: None, swoop: false, prow: false }
}
#[rustfmt::skip]
fn front_of(code: &str) -> Option<Front> {
    use self::Shape::*;
    Some(match code {
        // Soyosan (#25122, #30980): stone panels around a wide dark window. The
        // hall reaches 39 m from the track, as on the map.
        "100" => Front {
            rows: &[(5., 2.9, 0.)], canopy: Some(0x2459a8),
            ..front([-42., 41.], -1., -1., 35., 27.6, [0xb3a89c, 0xb5b0a7, 0x4f7a74, 0xa9a59d], Slab)
        },
        // Bosan (#32209, #38908): sky-blue ground floor under white panels.
        "102" => Front {
            rows: &[(4.7, 3.4, 0.)], canopy: Some(0x5fa9c9),
            ..front([-104., 104.], 1., 0., 40., 3.6, [0xdfe3e4, 0x6aa9bd, 0x6fb3bd, 0xc4c9ca], Slab)
        },
        // Dongducheonjungang (#19159, #20195): a white arch over the glazing.
        "103" => front([-104., 104.], 1., 0., 42., 9., [0xe6e4dc, 0xd3d3cd, 0x3b4f52, 0xc5c8c6], Arch),
        // Jihaeng (#18961, #2521): a roof curving down over the glazing, two
        // white wings and blue panels below the glazed platforms.
        "104" => front([-104., 104.], 1., 0., 44., 6.4, [0xe3e5e3, 0x5f8aa3, 0x33444a, 0xb6babb], Curve),
        // Deokjeong (#18962).
        "105" => Front {
            rows: &[(6.9, 1.3, 8.)], canopy: Some(0xc9c9c4),
            ..front([-51., 10.], -1., -20., 50., 7., [0xd8d8d3, 0xc3c2bc, 0x6f7f84, 0xb7b7b1], Slab)
        },
        // Deokgye (#24936, #32195): grey panels above a row of piers.
        "106" => front([-104., 104.], 1., 0., 62., 4.4, [0xc6c8c5, 0x8f8a83, 0x3b4a50, 0x9fa4a5], Piers),
        // Yangju (#25127, #32191): white panels over a teal ground floor.
        "107" => Front {
            rows: &[(5.4, 1.05, 14.), (7.9, 0.6, 14.)], canopy: Some(0x3a6fb4),
            ..front([-104., 97.], 1., -4., 56., 4.6, [0xdadedf, 0x5fa3a3, 0x5a6d76, 0xbfc4c5], Slab)
        },
        // Nogyang (#20630, #31612, #34335).
        "108" => Front {
            rows: &[(4.6, 3.3, 0.)], canopy: Some(0x6d7f8b),
            ..front([-104., 104.], 1., 0., 60., 8., [0xc9c7c1, 0xa9a39b, 0x5c93b4, 0x9ea3a4], Slab)
        },
        // Ganeung (#20629, #31609, #34334): pale panels on thick round piers.
        // 1번 출구(북쪽으로 79 m)의 북쪽에도 기둥 줄이 이어진다(#31609). 북쪽 끝까지 이어진다는 것은 추정이다. 모양은 ganeung_front.rs에 있다.
        "109" if !WEB_LOOK => front([-104., 102.], 1., -31., 146., 5., [0xd2d0c7, 0x37726c, 0x3f7d78, 0x5d7580], Piers),
        "109" => front([-104., 102.], 1., 0., 84., 6., [0xd2d0c7, 0x37726c, 0x3f7d78, 0x5d7580], Piers),
        // Mangwolsa (#24937, #2182): orange panels which rise in a quarter arc.
        // They face west at the Seoul end, see `mangwolsa_front`.
        "112" if !WEB_LOOK => front([-104., 104.], 1., 25., 40., 3.4, [0xc87038, 0xb9bbb8, 0x3f5560, 0x5e87a8], Slab),
        "112" => Front {
            swoop: true,
            ..front([-104., 104.], -1., 0., 40., 3.4, [0xc87038, 0xb9bbb8, 0x3f5560, 0x5e87a8], Slab)
        },
        // Dobong (#18964, #27052): a long beige wall over the street.
        "114" => front([-104., 104.], 1., 0., 70., 3.4, [0xbcae97, 0x8b7668, 0x3d4446, 0xa8a196], Piers),
        // Banghak (#18464, #1108): a single-storey porch with a blue eave.
        // The three ways in stand at their places on the map, see `banghak_doors`.
        "115" if !WEB_LOOK => front([-104., 104.], 1., 0., 0., 0., [0xe0dfd9, 0xc9c7c0, 0x44565c, 0x4f9fce], Slab),
        "115" => Front {
            top: Some(4.1),
            ..front([-104., 104.], 1., 0., 9., 3.6, [0xe0dfd9, 0xc9c7c0, 0x44565c, 0x4f9fce], Slab)
        },
        // Sema (#19091, #31595), Ssangyong (#19116, #31552), Tangjeong (#42592,
        // #31541) and Baebang (#19100, #31538) on the lines to Sinchang.
        "P158" => Front {
            top: Some(7.),
            ..front([-100., 104.], 1., 0., 15., 6., [0xcfcdc6, 0xc3c1ba, 0x3f4a4c, 0xb0aea7], Gate)
        },
        "P171" => Front {
            rows: &[(5., 2.7, 5.)], canopy: Some(0x9fc4bd),
            ..front([-103., 104.], 1., 0., 60., 3.4, [0xd3c4bd, 0xc9bab2, 0x5f8d8c, 0xb9b3ae], Slab)
        },
        "P173" => Front {
            canopy: Some(0xb4bab5), prow: true,
            ..front([-100., 104.], 1., 0., 46., 5., [0xa9aaa7, 0xc7a983, 0x3f7f76, 0xa3a6a6], Slab)
        },
        "P174" => front([-45., 13.], 1., -4., 0., 0., [0xe2e5e4, 0xc9ccca, 0xb9c9ca, 0xd3d8d8], Slab),
        _ => return None,
    })
}
const FRONT_PANEL: Mat = mat("front-panel");
const ROOF_DECK: Mat = mat("roof-deck");

pub fn under_station(b: &Batch, st: &Platform, aprons: &[Apron], pillar: Mat, name: Option<Mat>, band: Option<Mat>) {
    let code = &*st.stop.code;
    let (Some(v), Some(drop)) = (front_of(code), st.platform_depth.filter(|drop| *drop <= -4.5)) else { return };
    let c = &*b.course;
    // Window glass reflects the sky; the plain colour of the pane reads too dark.
    let glass = [16, 8, 0].iter().fold(0, |sum, o| sum | (js::min(255., js::round((v.glass >> o & 255) as f64 * 1.35 + 34.)) as u32) << o);
    let flip = c.dir * c.layout_sign(st.d);
    let axis = |d: f64| middle(c, d);
    let m = middle(c, st.d);
    let (p, q) = (st.d + c.dir * v.from, st.d + c.dir * v.to);
    let (a, z) = (js::min(p, q), js::max(p, q));
    let foot = drop - 1.1;
    let ground = drop + 0.02;
    let head = -0.12;
    // Loops outside the islands run on the same deck.
    let g = gap_at(c, st.d);
    let o = siding_at(c, st.d);
    let roads = [0., g, o, g - o];
    let l = js::min(js::min_of(aprons.iter().map(|v| v.left)), js::min_of(roads) - 2.9) - m;
    let r = js::max(js::max_of(aprons.iter().map(|v| v.right)), js::max_of(roads) + 2.9) - m;
    // Side walls under both platforms, in bays between pilasters.
    let bays = js::max(2., js::round((z - a) / 8.4));
    let pitch = (z - a) / bays;
    let at = st.d + c.dir * v.at;
    let half = v.width / 2.;
    let face = v.side * flip;
    // 가능의 벽과 정면은 승강장 옆에 따로 선 교외선 고가와 지도의 길 사이에 선다. 그쪽에서는 벽의 자리를 본선의 가운데에서 바로 잰다.
    let ganeung = code == "109" && !WEB_LOOK;
    let (l, r) = match ganeung {
        true if face < 0. => (0., r),
        true => (l, 0.),
        false => (l, r),
    };
    let side_axis = |d: f64, s: f64| if ganeung && s == face { axis(d) + s * ganeung_front::wall(c.dir * (d - st.d)) } else { axis(d) };
    let whole = [a, z];
    for s in [-1., 1.] {
        let axis = |d: f64| side_axis(d, s);
        // 가능의 정면 뒤는 고가 밑의 기둥 칸이라 벽이 없다.
        let [from, to] = match ganeung && s == face {
            true if c.dir > 0. => [at + half, z],
            true => [a, at - half],
            false => whole,
        };
        let x = if s < 0. { l } else { r } + s * 0.22;
        let open = |d: f64, w: f64| s == face && js::abs(d - at) < half + w;
        let along = || Sweep { shift: Some(&axis), ..Default::default() };
        b.sweep_with(FRONT_PANEL, from, to, &[P(x - s * 0.3, head), P(x, head), P(x, foot)], v.lower, 2.4, 8., along());
        let coping = [P(x - s * 0.05, head - 0.55), P(x + s * 0.16, head - 0.55), P(x + s * 0.16, head), P(x - s * 0.05, head)];
        b.sweep_with(Mat::CEMENT, from, to, &coping, 0xb3b1aa, 2.4, 8., along());
        for i in js::through(0., bays, 1.) {
            let d = a + i * pitch;
            if open(d, 0.) {
                continue;
            }
            b.box_(Mat::CEMENT, d, axis(d) + x + s * 0.06, (foot + head) / 2., 0.3, head - foot, 0.62, 0xaeaca5);
            let e = d + pitch / 2.;
            if i == bays || open(e, 3.) {
                continue;
            }
            b.box_(Mat::STEEL, e, axis(e) + x + s * 0.02, ground + 2.05, 0.08, 1.15, pitch - 2.3, glass);
            for t in [-0.25, 0., 0.25] {
                b.box_(Mat::BASE, e + t * (pitch - 2.3), axis(e) + x + s * 0.05, ground + 2.05, 0.07, 1.15, 0.07, 0xd6d8d6);
            }
            b.box_(Mat::BASE, e, axis(e) + x + s * 0.07, ground + 1.42, 0.14, 0.09, pitch - 2.1, 0xd6d8d6);
        }
    }
    // Cross walls close both ends below the deck.
    for (d, o) in [(a, -1.), (z, 1.)] {
        let p = |s: f64, y: f64| b.coord(d + o * 0.02, side_axis(d, s) + if s < 0. { l - 0.22 } else { r + 0.22 }, y);
        for [t, u] in [[-1., 1.], [1., -1.]] {
            b.quad(FRONT_PANEL, p(t, foot), p(u, foot), p(u, -0.9), p(t, -0.9), v.lower, 2.4);
        }
    }
    // The vaults of Baebang are drawn on their own.
    if v.width == 0. {
        if code == "115" {
            banghak_doors(b, name);
        }
        return;
    }
    // The front stands clear of the platform edge.
    let s = face;
    if ganeung {
        let axis = |d: f64| side_axis(d, s);
        let front = StreetFace::new(b, st.d, 0., s, &axis);
        return ganeung_front(&front, &axis, s, [v.at - half, v.at + half], pillar);
    }
    let edge = if s < 0. { l } else { r } + s * 0.24;
    if code == "112" && !WEB_LOOK {
        let front = StreetFace::new(b, at, edge, s, &axis);
        return mangwolsa_front(&front, half, v.deep, 4.4 - front.level, pillar);
    }
    let deep = v.deep;
    let out = edge + s * deep;
    let place = |d: f64, x: f64| axis(d) + x;
    let slab = |key: Mat, t: f64, x: f64, y: f64, w: f64, h: f64, len: f64, color: u32| {
        b.box_(key, at + t, place(at + t, x), y, w, h, len, color);
    };
    let top = match v.shape {
        _ if v.top.is_some() => ground + v.top.unwrap(),
        Shape::Curve => 3.35,
        Shape::Arch => 2.7,
        _ => 3.1,
    };
    let core = (edge + out) / 2.;
    // Both faces, with corners given as distance, offset and height.
    let quad = |key: Mat, pts: [[f64; 3]; 4], color: u32, tile: f64| {
        let [p, q, u, w] = pts.map(|[t, x, y]| b.coord(at + t, place(at + t, x), y));
        b.quad(key, p, q, u, w, color, tile);
        b.quad(key, w, u, q, p, color, tile);
    };
    let glazed = |t: f64, x: f64, low: f64, high: f64, len: f64| {
        slab(Mat::STEEL, t, x, (low + high) / 2., 0.08, high - low, len, 0x2b3639);
        let n = js::round(len / 2.2);
        for i in js::through(0., n, 1.) {
            slab(Mat::STEEL, t - len / 2. + i * len / n, x + s * 0.06, (low + high) / 2., 0.08, high - low, 0.07, 0x9ba1a3);
        }
        slab(Mat::STEEL, t, x + s * 0.06, low + 2.3, 0.08, 0.09, len, 0x9ba1a3);
        // Paving in front of the doors.
        let (u, w, y) = (t - len / 2., t + len / 2., ground + 0.06);
        quad(Mat::TILE, [[u, x, y], [w, x, y], [w, out + s * 1.4, y], [u, out + s * 1.4, y]], 0xbfb9ae, 1.2);
    };
    // The end on the right hand of someone facing the front, in both directions.
    let right = s * c.layout_sign(st.d);
    // Tangjeong (#42592): the metal upper part rises and leans out to one end.
    // Height of the curved roof at a share of its span, which starts 7 m
    // inside the outer edge of the platform.
    let span = deep + 8.3;
    let sheet = |u: f64| 9.75 - 5.1 * js::pow(u, 1.8);
    let prow = |t: f64| if v.prow { js::max(0., (right * t / half + 0.35) / 1.35) } else { 0. };
    // Roof slab and the two ends.
    let plain = matches!(v.shape, Shape::Slab | Shape::Gate);
    if v.shape != Shape::Curve && !v.swoop && !v.prow {
        slab(Mat::BASE, 0., core, top + 0.2, deep + 0.9, 0.4, v.width + 0.9, v.roof);
        slab(Mat::CEMENT, 0., core, top - 0.06, deep, 0.12, v.width, 0x9c9a93);
    }
    for k in [-1., 1.] {
        let y = if v.swoop && k * right < 0. { ground + 4.2 } else { top };
        slab(FRONT_PANEL, k * (half - 0.15), core, (foot + y) / 2., deep, y - foot, 0.3, v.wall);
    }
    match v.shape {
        Shape::Piers => {
            // An upper storey on round piers with an open walk below it.
            let lift = ground + 3.7;
            slab(FRONT_PANEL, 0., out - s * 0.16, (lift + top) / 2., 0.32, top - lift, v.width, v.wall);
            slab(Mat::CEMENT, 0., core, lift + 0.08, deep, 0.16, v.width, 0xbdbab1);
            slab(Mat::STEEL, 0., out + s * 0.02, top - 0.95, 0.06, 1., v.width - 3., glass);
            let n = js::round(v.width / 6.4);
            let step = v.width / n;
            for i in js::through(0., n, 1.) {
                let t = js::max(-half + 0.5, js::min(half - 0.5, -half + i * step));
                b.pole(Mat::BASE, at + t, place(at + t, out - s * 0.62), (foot + lift) / 2., 0.46, lift - foot, 0xc3c1b9);
                if i < n {
                    slab(Mat::BASE, t + step / 2., out + s * 0.05, top - 0.95, 0.06, 1.04, 0.12, v.wall);
                }
            }
            glazed(0., edge + s * 0.5, ground, lift, v.width - 1.4);
        }
        Shape::Gate => {
            // Three arches in a stone block with leaning ends.
            let r = 1.75;
            let spring = ground + 2.5;
            let arches = [-4.4, 0., 4.4];
            let mut cuts = vec![-half, half];
            for m in arches {
                cuts.extend((0..=10).map(|i| m - r * js::cos(i as f64 / 10. * PI)));
            }
            js::sort_by(&mut cuts, |p, q| p - q);
            let open = |t: f64, m: f64| spring + js::sqrt(js::max(0., r * r - js::pow(t - m, 2.)));
            for pair in cuts.windows(2) {
                let [p, q] = [pair[0], pair[1]];
                let m = arches.into_iter().find(|m| js::abs((p + q) / 2. - m) < r);
                let [u, w] = m.map_or([foot, foot], |m| [open(p, m), open(q, m)]);
                quad(FRONT_PANEL, [[p, out, u], [q, out, w], [q, out, top], [p, out, top]], v.wall, 2.4);
                if m.is_some() {
                    quad(Mat::BASE, [[p, out, u], [q, out, w], [q, out - s * 0.7, w], [p, out - s * 0.7, u]], v.roof, 2.4);
                }
            }
            for m in arches {
                for k in [-1., 1.] {
                    slab(Mat::BASE, m + k * (r + 0.02), out - s * 0.36, (foot + spring) / 2., 0.7, spring - foot, 0.05, v.roof);
                }
            }
            for k in [-1., 1.] {
                quad(FRONT_PANEL, [[k * half, out, foot], [k * (half + 1.9), out, foot], [k * half, out, top], [k * half, out, top]], v.wall, 2.4);
            }
            for k in [-1., 1.] {
                let end = [[k * (half + 1.9), out, foot], [k * (half + 1.9), edge, foot], [k * half, edge, top], [k * half, out, top]];
                quad(FRONT_PANEL, end, v.wall, 2.4);
            }
            glazed(0., out - s * 2.6, ground, ground + 4.4, v.width - 0.6);
        }
        Shape::Slab => {
            // Panels above a glazed ground floor.
            let lift = ground + 3.2;
            let n = if v.swoop { 16 } else if v.prow { 12 } else { 1 };
            let rise = |t: f64| {
                if v.swoop {
                    ground + 4.2 + (top + 1.3 - ground - 4.2) * js::sqrt(js::max(0., 1. - js::pow(js::min(1., (half - right * t) / v.width), 2.)))
                } else {
                    top + 3.4 * prow(t)
                }
            };
            for i in 0..n {
                let p = -half + i as f64 * v.width / n as f64;
                let q = p + v.width / n as f64;
                quad(FRONT_PANEL, [[p, out, lift], [q, out, lift], [q, out + s * 1.7 * prow(q), rise(q)], [p, out + s * 1.7 * prow(p), rise(p)]], v.wall, 2.4);
                if v.swoop || v.prow {
                    let brow = |t: f64| [t, out + s * (0.1 + 1.7 * prow(t)), rise(t)];
                    quad(ROOF_DECK, [[p, edge, rise(p)], [q, edge, rise(q)], brow(q), brow(p)], v.roof, 1.6);
                }
            }
            if v.swoop {
                let t = right * half;
                quad(FRONT_PANEL, [[t, edge, top], [t, out, top], [t, out, rise(t)], [t, edge, rise(t)]], v.wall, 2.4);
            }
            if v.prow {
                // The end overhangs the forecourt: a raked face with one large
                // window, carried by blue raking struts.
                let (t, u, w) = (right * half, right * (half + 1.2), right * (half + 5.));
                let (y, back, face) = (rise(t), edge + s * 0.6, out + s * 1.7);
                quad(FRONT_PANEL, [[t, out, lift], [u, out, lift + 0.9], [w, face, y], [t, face, y]], v.wall, 2.4);
                quad(FRONT_PANEL, [[t, back, lift], [u, back, lift + 0.9], [w, back, y], [t, back, y]], v.wall, 2.4);
                quad(ROOF_DECK, [[t, back, y], [w, back, y], [w, face, y], [t, face, y]], v.roof, 1.6);
                quad(Mat::CEMENT, [[t, back, lift], [u, back, lift + 0.9], [u, out, lift + 0.9], [t, out, lift]], v.wall, 2.4);
                quad(FRONT_PANEL, [[u, back, lift + 0.9], [u, out, lift + 0.9], [w, face, y], [w, back, y]], v.wall, 2.4);
                let pane = |h: f64, k: f64| {
                    [u + (w - u) * h + right * 0.04, back + (out + (face - out) * h - back) * k, lift + 0.9 + (y - lift - 0.9) * h]
                };
                quad(Mat::STEEL, [pane(0.3, 0.15), pane(0.3, 0.85), pane(0.86, 0.85), pane(0.86, 0.15)], glass, 2.4);
                let point = |[t, x, y]: [f64; 3]| b.coord(at + t, place(at + t, x), y);
                for k in [0.15, 0.38, 0.62, 0.85] {
                    b.rod(Mat::PAINT, point(pane(0.3, k)), point(pane(0.86, k)), 0.05, 0xc6cac9, 0.);
                }
                for k in [0.12, 0.88] {
                    for m in [-1.4, 1.9] {
                        let x = back + (out - back) * k;
                        let head = [t + right * m, x, lift + if m > 0. { 1.5 } else { 0. }];
                        b.rod(Mat::PAINT, point([t + right * 0.4, x, ground]), point(head), 0.14, 0x2c559c, 0.);
                    }
                }
            }
            slab(Mat::CEMENT, 0., core, lift - 0.06, deep, 0.12, v.width, 0xbdbab1);
            glazed(0., out - s * 1.1, ground, lift - 0.1, v.width - 0.5);
            let posts = js::max(1., js::round(v.width / 8.6));
            for i in js::through(0., posts, 1.) {
                let t = js::max(-half + 0.45, js::min(half - 0.45, -half + i * v.width / posts));
                slab(FRONT_PANEL, t, out - s * 0.42, (foot + lift) / 2., 0.8, lift - foot, 0.86, v.lower);
            }
            for &(low, high, count) in v.rows {
                let span = v.width - 3.;
                let parts = js::or(count, 1.);
                let pitch = span / parts;
                let len = if count != 0. { pitch * 0.72 } else { span };
                for i in js::upto(0., parts, 1.) {
                    let t = -span / 2. + (i + 0.5) * pitch;
                    let y = ground + low + high / 2.;
                    let bars = js::max(2., js::round(len / 1.6));
                    slab(Mat::STEEL, t, out + s * 0.02, y, 0.06, high, len, glass);
                    for j in js::upto(1., bars, 1.) {
                        slab(Mat::BASE, t - len / 2. + j * len / bars, out + s * 0.05, y, 0.05, high, 0.06, 0xd6d9d7);
                    }
                    for &h in if high > 2. { &[-0.5, -0.17, 0.17, 0.5][..] } else { &[-0.5, 0.5] } {
                        slab(Mat::BASE, t, out + s * 0.05, y + h * high, 0.06, 0.07, len + 0.06, 0xd6d9d7);
                    }
                }
            }
            if let Some(canopy) = v.canopy {
                let len = js::min(v.width - 2., 24.);
                slab(Mat::PAINT, 0., out + s * 1.05, lift + 0.32, 2.1, 0.5, len, canopy);
                slab(Mat::BASE, 0., out + s * 1.04, lift + 0.05, 2.06, 0.05, len - 0.1, 0xdedcd4);
                for i in [0., 1., 2., 3.] {
                    let d = at - len / 2. + (i + 0.5) * len / 4.;
                    b.rod(Mat::STEEL, b.coord(d, place(d, out + s * 1.9), lift + 0.55), b.coord(d, place(d, out), lift + 1.4), 0.03, 0x9ba1a3, 0.);
                }
            }
        }
        Shape::Curve | Shape::Arch => {
            // Two solid wings with window strips and a glazed middle between them.
            let wing = js::min(11., v.width * 0.25);
            let inner = half - wing;
            for k in [-1., 1.] {
                let t = k * (half - wing / 2.);
                slab(FRONT_PANEL, t, out - s * 0.16, (foot + top) / 2., 0.32, top - foot, wing, v.wall);
                slab(FRONT_PANEL, k * inner, core, (foot + top) / 2., deep, top - foot, 0.3, v.wall);
                if v.shape == Shape::Curve {
                    for y in js::upto(ground + 1.35, top - 1., 1.95) {
                        slab(Mat::STEEL, t, out + s * 0.015, y, 0.05, 1.02, wing - 3., glass);
                        for o in [-0.25, 0., 0.25] {
                            slab(Mat::BASE, t + o * (wing - 3.), out + s * 0.035, y, 0.06, 1.02, 0.07, 0xdcdedb);
                        }
                    }
                }
            }
            glazed(0., out - s * 1.9, ground, ground + 3., inner * 2. - 0.3);
            let low = ground + 3.1;
            slab(Mat::BASE, 0., out - s * 1.1, low + 0.42, 2.1, 0.84, inner * 2. - 0.3, v.wall);
            let head = if v.shape == Shape::Curve { sheet((7. + deep - 0.95) / span) - 0.05 } else { top };
            slab(Mat::STEEL, 0., out - s * 0.95, (low + 0.84 + head) / 2., 0.1, head - low - 0.84, inner * 2. - 0.3, glass);
            let n = js::max(4., js::round(inner * 2. / 2.1));
            for i in js::upto(1., n, 1.) {
                slab(Mat::BASE, -inner + i * inner * 2. / n, out - s * 0.89, (low + 0.84 + head) / 2., 0.07, head - low - 0.84, 0.08, 0xcfd3d1);
            }
            for y in js::upto(low + 2., head - 0.5, 1.25) {
                slab(Mat::BASE, 0., out - s * 0.89, y, 0.07, 0.07, inner * 2. - 0.4, 0xcfd3d1);
            }
            for o in [-0.33, 0.33] {
                let t = at + o * inner * 2.;
                b.pole(Mat::BASE, t, place(t, out - s * 0.75), (foot + low) / 2., 0.42, low - foot, 0xd2d1cb);
            }
        }
    }
    if v.shape == Shape::Curve {
        // Sheet roof from the crown of the platform roof down over the front
        // (#18961), well above the two wings.
        let line = [0., 0.17, 0.33, 1. - (deep + 1.3) / span, 0.6, 0.7, 0.8, 0.9, 1.].map(|u| [edge + s * (u * span - 7.), sheet(u)]);
        // Platform roof below the gables, the ribs of `barrel` near its shoulder.
        let below = |x: f64| {
            let e = (edge - x) * s;
            if e < 0.05 { top - 0.3 } else { js::min(8.6, 5.1 + e * 0.62) }
        };
        for pair in line.windows(2) {
            let ([x, y], [u, w]) = (pair[0], pair[1]);
            quad(ROOF_DECK, [[-half - 0.7, x, y], [half + 0.7, x, y], [half + 0.7, u, w], [-half - 0.7, u, w]], v.roof, 1.6);
            let inside = (edge - u) * s > -0.05;
            let foot = |x: f64| if inside { below(x - s * 0.06) } else { top - 0.3 };
            for k in [-1., 1.] {
                let t = k * (half - 0.1);
                quad(FRONT_PANEL, [[t, x, foot(x)], [t, u, foot(u)], [t, u, w - 0.05], [t, x, y - 0.05]], v.wall, 2.4);
            }
        }
        let [x, y] = line[0];
        quad(FRONT_PANEL, [[-half, x, 8.2], [half, x, 8.2], [half, x, y], [-half, x, y]], v.wall, 2.4);
        // Clerestory over the wings, and their roofs.
        let back = out - s * 2.4;
        let y = sheet((7. + deep - 2.4) / span);
        slab(Mat::STEEL, 0., back, (top + y) / 2., 0.1, y - top, v.width - 0.4, glass);
        for i in js::range_to(0., 20.) {
            slab(Mat::BASE, -half + 0.3 + i * (v.width - 0.6) / 20., back + s * 0.06, (top + y) / 2., 0.07, y - top, 0.08, 0xcfd3d1);
        }
        for h in [0.36, 0.7] {
            slab(Mat::BASE, 0., back + s * 0.06, top + (y - top) * h, 0.07, 0.07, v.width - 0.6, 0xcfd3d1);
        }
        let wing = js::min(11., v.width * 0.25);
        for k in [-1., 1.] {
            slab(Mat::BASE, k * (half - wing / 2.), core, top + 0.08, deep, 0.16, wing + 0.2, v.wall);
        }
        let [x, w] = line[8];
        slab(Mat::BASE, 0., x, w - 0.16, 0.12, 0.34, v.width + 1.5, 0x8f9596);
    }
    if v.shape == Shape::Arch {
        // Segmental arch above the glazing.
        let n = 14;
        let span = half * 0.62;
        let rise = 3.1;
        let pt = |i: usize, k: f64| {
            let w = -1. + 2. * i as f64 / n as f64;
            [w * span * k, top + 0.35 + rise * k * js::sqrt(js::max(0., 1. - w * w))]
        };
        for i in 0..n {
            let ([t, y], [u, w], [p, h], [o, g]) = (pt(i, 1.), pt(i + 1, 1.), pt(i, 0.88), pt(i + 1, 0.88));
            let pane = out - s * 0.3;
            quad(Mat::STEEL, [[p, pane, top + 0.35], [o, pane, top + 0.35], [o, pane, g], [p, pane, h]], glass, 2.4);
            quad(Mat::BASE, [[p, out, h], [o, out, g], [u, out, w], [t, out, y]], v.wall, 2.4);
            quad(ROOF_DECK, [[t, edge - s * 0.5, y], [u, edge - s * 0.5, w], [u, out, w], [t, out, y]], v.roof, 1.6);
        }
        for i in (2..n).step_by(2) {
            let [t, y] = pt(i, 0.88);
            slab(Mat::BASE, t, out - s * 0.26, (top + 0.35 + y) / 2., 0.06, y - top - 0.35, 0.09, 0xd4d7d5);
        }
    }
    // Name pillar on the square: Deokjeong (#38890), Yangju (#38874), Ganeung
    // (#37565), Mangwolsa (#36868), Tangjeong (#42590) and Sema (#37518).
    if matches!(code, "100" | "103" | "105" | "106" | "107" | "108" | "109" | "112" | "P158" | "P171" | "P173") {
        let t = if half < 10. { half + 3. } else { js::max(half * 0.72, if v.shape == Shape::Slab { 13.4 } else { 0. }) };
        // At the same end of the front whichever way the train runs.
        let t = if WEB_LOOK { t } else { c.dir * t };
        let x = out + s * 2.1;
        slab(Mat::GRANITE, t, x, ground + 0.12, 0.75, 0.3, 1.7, 0x8f8d88);
        slab(Mat::PAINT, t, x, ground + 3., 0.4, 5.7, 1.24, 0x2c3a4c);
        slab(Mat::PAINT, t, x + s * 0.01, ground + 5.55, 0.42, 0.5, 1.26, 0x23303f);
        for k in [1., -1.] {
            b.face(pillar, at + t, place(at + t, x + k * s * 0.21), ground + 3.75, 1.06, 2.915, k * s * HALF, WHITE, 0.);
        }
    }
    if let Some(band) = band {
        let [x, y, w] = match (v.shape, v.canopy, v.top) {
            (Shape::Piers, ..) => [out + s * 0.012, 4.35, 7.],
            (Shape::Gate, ..) => [out + s * 0.02, 5.5, 7.],
            (Shape::Curve | Shape::Arch, ..) => [out - s * 0.03, 3.52, 7.],
            (_, Some(_), _) => [out + s * 2.112, 3.52, 4.2],
            (_, _, Some(_)) => [out + s * 0.02, 3.6, 3.6],
            _ => [out + s * 0.02, 3.75, 7.],
        };
        b.face(band, at, place(at, x), ground + y, w, w * 0.117, s * HALF, WHITE, 0.);
    }
    let Some(name) = name else { return };
    if code == "P171" {
        // Ssangyong (#19116): white louvres over the middle windows.
        let x = out + s * 0.16;
        let high = ground + 6.35;
        slab(Mat::PAINT, 0., x, high, 0.12, 3.1, 13.4, 0xd9dddd);
        for i in js::range(0., 12.) {
            slab(Mat::BASE, 0., x + s * 0.09, high - 1.43 + i * 0.26, 0.07, 0.13, 13.4, 0xeceeed);
        }
        for k in [-6.7, 0., 6.7] {
            slab(Mat::STEEL, k, x + s * 0.02, high, 0.2, 3.16, 0.09, 0x9aa1a3);
        }
        b.face(name, at, place(at, x + s * 0.15), high, 8., 3., s * HALF, WHITE, 0.);
        return;
    }
    let loose = code == "115";
    let [x, high] = match v.shape {
        _ if loose => [out + s * 1.5, top + 1.95],
        Shape::Curve => [edge + s * (span * 0.5 - 7.), sheet(0.5) + 1.5],
        Shape::Arch => [out - s * 0.9, 7.5],
        _ if v.swoop => [out + s * 0.22, top - 1.6],
        _ if v.prow => [out + s * 0.9, top + 0.4],
        _ => [out - s * 1.1, if plain { top + 1.6 } else { 4.75 }],
    };
    if loose {
        // Banghak (#18464): loose letters on rails, at the front of the porch roof.
        for h in [-0.72, 0.1, 0.62] {
            slab(Mat::STEEL, 0., x + s * 0.12, high + h, 0.06, 0.06, 5.2, 0x6d7476);
        }
        for k in [-2.3, 0., 2.3] {
            slab(Mat::STEEL, k, x + s * 0.08, high - 0.6, 0.07, 2.7, 0.07, 0x6d7476);
        }
    } else {
        slab(Mat::PAINT, 0., x, high, 0.4, 2.1, 5.6, 0xc9cdcd);
    }
    b.face(name, at, place(at, x + s * 0.215), high, 5.4, 2.025, s * HALF, WHITE, 0.);
    if !v.swoop && !v.prow {
        for k in [-2., 2.] {
            slab(Mat::STEEL, k, x - s * 0.05, high - 1.5, 0.09, 1.1, 0.09, 0x7d8486);
        }
    }
}

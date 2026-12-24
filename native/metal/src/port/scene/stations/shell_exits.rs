//! `src/scene/stations/shell-exits.ts`.
//!
//! Covered stairs outside Geomdan Oryu and Wanggil: Commons Q20823454 and
//! Q20823455, exits 1 and 2 and the side views of both stations, with Naver
//! blog qkrtmdwns0x. Two roofed flights face away from one another along one
//! flank of the building and meet at a landing in front of the ticket hall,
//! where a glazed lift stands. One holds the steps, the other two escalators.
//! The places are scaled from the side views; the mapped nodes of exit 1 lie
//! several metres off. All sizes are estimates.
use super::grand_park::{PAVERS, exit_boards, forecourt, green_pavers};
use super::incheon2::stone;
use crate::course::Platform;
use crate::geom::Vector3;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::rail_ground::rail_street;
use crate::scene::way::gap_at;

struct Exit {
    no: &'static str,
    way: f64,
    moving: bool,
}
struct Wing {
    centre: f64,
    ko: &'static str,
    en: &'static str,
    exits: [Exit; 2],
}
fn wing(code: &str) -> Option<Wing> {
    let pair = |moving: bool| [Exit { no: "1", way: -1., moving }, Exit { no: "2", way: 1., moving: !moving }];
    Some(match code {
        "I201" => Wing { centre: 12.7, ko: "검단오류", en: "Geomdan Oryu", exits: pair(false) },
        "I202" => Wing { centre: -12.7, ko: "왕길", en: "Wanggil", exits: pair(true) },
        _ => return None,
    })
}
const LANDING: f64 = 2.6;
const FOOT: f64 = 13.4;
const MOUTH: f64 = 21.4;
const AXIS: f64 = 13.3;
const REACH: f64 = 1.65;
const PALE: u32 = 0xc2c4c3;
const ROOFING: u32 = 0xdcdedd;
const SOFFIT: u32 = 0xb4b6b4;
const PANE: u32 = 0x8fa9ab;
const FRAME: u32 = 0x8d9294;
const DARK: u32 = 0x55524f;

/// The green pavers go on under the building from one exit to the other,
/// except where a road or a pier foot lies (#27239, #27241, #27335).
fn plaza(b: &Batch, p: &dyn Fn(f64, f64, f64) -> Vector3, ground: &dyn Fn(f64, f64) -> f64, mid: f64) {
    const CELL: f64 = 2. * PAVERS;
    let key = green_pavers(b);
    for i in js::range(-8., 8.) {
        for j in js::range(-3., 5.) {
            let (t, u) = (mid + i * CELL, AXIS + 2.9 - (5. - j) * CELL);
            let spots = [[t, u], [t + CELL, u], [t + CELL, u + CELL], [t, u + CELL]].map(|[t, u]| p(t, u, ground(t, u) + 0.06));
            if spots.iter().any(|q| b.on_street(q.x, q.z, 0.6)) {
                continue;
            }
            b.quad(key, spots[0], spots[1], spots[2], spots[3], 0xffffff, PAVERS);
        }
    }
}

pub fn shell_exits(b: &Batch, st: &Platform, hall: f64, wall_at: f64) {
    let Some(wing) = wing(&st.stop.code) else { return };
    let dir = b.course.dir;
    let side = dir * b.course.layout_sign(st.d);
    let at = |t: f64| st.d + t * dir;
    let x = |t: f64, u: f64| gap_at(&b.course, at(t)) / 2. - side * u;
    let p = |t: f64, u: f64, h: f64| b.coord(at(t), x(t, u), h);
    let block = |key: Mat, t: f64, u: f64, h: f64, w: f64, k: f64, l: f64, color: u32| b.box_(key, at(t), x(t, u), h, w, k, l, color);
    let ground = |t: f64, u: f64| rail_street(&b.course, at(t), x(t, u), -11.4);
    let mid = wing.centre;
    plaza(b, &p, &ground, mid);

    for Exit { no, way, moving } in wing.exits {
        let run = |v: f64| mid + way * v;
        let street = ground(run(MOUTH), AXIS) + 0.1;
        let rise = hall - street;
        let line = [[MOUTH, street], [FOOT, street], [LANDING, hall], [0., hall]];
        for i in 0..3 {
            let ([v0, h0], [v1, h1]) = (line[i], line[i + 1]);
            let across = |key: Mat, color: u32, up: f64, w: f64| {
                b.quad(
                    key,
                    p(run(v0), AXIS - w, h0 + up),
                    p(run(v0), AXIS + w, h0 + up),
                    p(run(v1), AXIS + w, h1 + up),
                    p(run(v1), AXIS - w, h1 + up),
                    color,
                    1.,
                );
            };
            across(Mat::BASE, ROOFING, 3.1, REACH + 0.14);
            across(Mat::BASE, SOFFIT, 2.5, REACH);
            if i > 0 {
                across(Mat::CEMENT, 0x9b9c98, -0.38, REACH);
            }
            for s in [-1., 1.] {
                let u = AXIS + s * REACH;
                let band = |key: Mat, color: u32, from: f64, to: f64, o: f64| {
                    b.quad(
                        key,
                        p(run(v0), u + s * o, h0 + from),
                        p(run(v1), u + s * o, h1 + from),
                        p(run(v1), u + s * o, h1 + to),
                        p(run(v0), u + s * o, h0 + to),
                        color,
                        1.,
                    );
                };
                band(Mat::BASE, PALE, if i > 0 { -0.38 } else { -0.5 }, 0.95, 0.);
                band(Mat::BASE, PALE, 2.42, 3.1, 0.14);
                // The landing is open towards the building, where the link joins.
                if i == 2 && s < 0. {
                    continue;
                }
                band(Mat::GLASS, PANE, 0.95, 2.42, 0.);
                let n = js::round((v0 - v1) / 1.55);
                for j in js::range_to(0., n) {
                    let v = v0 + (v1 - v0) * j / n;
                    let h = h0 + (h1 - h0) * j / n;
                    if v < MOUTH - 1.4 && (j > 0. || i == 0) {
                        b.rod(Mat::PAINT, p(run(v), u, h + 0.95), p(run(v), u, h + 2.42), 0.05, FRAME, 0.09);
                    }
                }
            }
        }
        // Portal: cladding legs lean out over a plain base.
        let g = street - 0.1;
        for s in [-1., 1.] {
            let u0 = AXIS + s * (REACH + 0.16);
            let u1 = AXIS + s * (REACH - 0.42);
            let profile = [[MOUTH - 0.95, MOUTH - 1.95, g - 0.4], [MOUTH - 0.95, MOUTH - 1.95, g + 1.], [MOUTH + 0.05, MOUTH - 1.15, g + 2.55]];
            for i in 0..2 {
                let ([a, z, h], [c, e, k]) = (profile[i], profile[i + 1]);
                let color = if i > 0 { 0xb3b5b3 } else { 0xd0d2d1 };
                for u in [u0, u1] {
                    b.quad(Mat::BASE, p(run(a), u, h), p(run(z), u, h), p(run(e), u, k), p(run(c), u, k), color, 1.);
                }
                b.quad(Mat::BASE, p(run(a), u0, h), p(run(a), u1, h), p(run(c), u1, k), p(run(c), u0, k), color, 1.);
                b.quad(Mat::BASE, p(run(z), u0, h), p(run(z), u1, h), p(run(e), u1, k), p(run(e), u0, k), color, 1.);
            }
        }
        block(Mat::BASE, run(MOUTH + 0.02), AXIS, g + 2.9, 2. * REACH + 0.62, 0.76, 0.18, PALE);
        let [name, post] = exit_boards(b, wing.ko, wing.en, no);
        let yaw = if way * dir > 0. { PI } else { 0. };
        block(Mat::RUBBER, run(MOUTH + 0.15), AXIS, g + 2.86, 3.5, 0.46, 0.1, DARK);
        b.face(name, at(run(MOUTH + 0.21)), x(run(MOUTH), AXIS), g + 2.86, 3.4, 0.42, yaw, WHITE, 0.);
        for v in [MOUTH - 1.4, MOUTH - 5.] {
            for o in [-0.75, 0.75] {
                block(Mat::LAMP, run(v), AXIS + o, street + 2.48, 0.12, 0.02, 1.1, 0xf4f6ef);
            }
        }
        // Floor of the porch, reached level from the pavement.
        b.quad(
            Mat::GRANITE,
            p(run(MOUTH), AXIS - REACH, street + 0.02),
            p(run(MOUTH), AXIS + REACH, street + 0.02),
            p(run(FOOT), AXIS + REACH, street + 0.02),
            p(run(FOOT), AXIS - REACH, street + 0.02),
            stone(0xbcbab4, 3.2),
            1.,
        );
        if moving {
            for o in [-0.72, 0.72] {
                b.quad(
                    Mat::RUBBER,
                    p(run(FOOT), AXIS + o - 0.5, street + 0.08),
                    p(run(FOOT), AXIS + o + 0.5, street + 0.08),
                    p(run(LANDING), AXIS + o + 0.5, hall + 0.08),
                    p(run(LANDING), AXIS + o - 0.5, hall + 0.08),
                    0x2f3235,
                    1.,
                );
            }
            for o in [-1.33, -0.1, 0.1, 1.33] {
                let foot = |h: f64| p(run(FOOT + 0.8), AXIS + o, street + h);
                let head = |h: f64| p(run(LANDING), AXIS + o, hall + h);
                b.quad(Mat::PAINT, foot(0.), head(0.), head(0.92), foot(0.92), 0x1f6570, 1.);
                b.rod(Mat::RUBBER, foot(0.96), head(0.96), 0.05, 0x1b1e20, 0.08);
            }
            for o in [-1.33, 0., 1.33] {
                block(Mat::PAINT, run(FOOT + 2.3), AXIS + o, street + 0.5, 0.14, 1., 0.14, 0xecebe5);
            }
        } else {
            let n = js::round(rise / 0.168);
            let step = (FOOT - LANDING) / n;
            let tread = stone(0xc0bdb5, 3.4);
            let riser = stone(0x9d9a93, 3.4);
            for i in js::range(0., n) {
                let t = run(FOOT - step * i);
                let v = run(FOOT - step * (i + 1.));
                let y = street + rise * (i + 1.) / n;
                let u0 = AXIS - REACH + 0.12;
                let u1 = AXIS + REACH - 0.12;
                b.quad(Mat::GRANITE, p(t, u0, y), p(t, u1, y), p(v, u1, y), p(v, u0, y), tread, 1.);
                b.quad(Mat::GRANITE, p(t, u0, y - rise / n), p(t, u1, y - rise / n), p(t, u1, y), p(t, u0, y), riser, 1.);
            }
            for o in [-REACH + 0.2, REACH - 0.2] {
                b.rod(Mat::CHROME, p(run(FOOT), AXIS + o, street + 0.9), p(run(LANDING), AXIS + o, hall + 0.9), 0.03, 0xd3d6d5, 0.);
            }
        }
        forecourt(b, &p, &ground, [run(MOUTH), run(MOUTH + 4.6)], [AXIS - 2.9, AXIS + 2.9]);
        // The numbered pillar stands on the side of the building.
        let t = run(MOUTH + 0.4);
        let u = AXIS - REACH - 1.25;
        let base = ground(t, u);
        block(Mat::STEEL, t, u, base + 1.95, 0.42, 3.9, 0.42, 0x8b8e90);
        for k in [-1., 1.] {
            b.face(post, at(t + k * 0.215), x(t, u), base + 1.95, 0.42, 3.9, if k * dir > 0. { PI } else { 0. }, WHITE, 0.);
            b.face(post, at(t), x(t, u + k * 0.215), base + 1.95, 0.42, 3.9, -k * side * HALF, WHITE, 0.);
        }
    }

    // Landing, the link to the hall and the piers below them.
    let inner = AXIS - REACH;
    let span = inner - wall_at;
    let joint = (inner + wall_at) / 2.;
    b.quad(
        Mat::GRANITE,
        p(mid - LANDING, inner, hall + 0.02),
        p(mid - LANDING, AXIS + REACH, hall + 0.02),
        p(mid + LANDING, AXIS + REACH, hall + 0.02),
        p(mid + LANDING, inner, hall + 0.02),
        stone(0xbcbab4, 3.2),
        1.,
    );
    block(Mat::CEMENT, mid, joint, hall - 0.18, span, 0.4, 3.6, 0x9b9c98);
    block(Mat::BASE, mid, joint, hall + 2.8, span, 0.6, 3.8, PALE);
    for k in [-1., 1.] {
        block(Mat::BASE, mid + k * 1.8, joint, hall + 0.45, span, 0.95, 0.1, PALE);
        block(Mat::GLASS, mid + k * 1.8, joint, hall + 1.7, span, 1.5, 0.05, PANE);
        let t = mid + k * 1.9;
        let g = ground(t, AXIS) - 0.8;
        block(Mat::COLUMN, t, AXIS, (g + hall - 0.38) / 2., 0.7, hall - 0.38 - g, 0.7, 0xaaa79e);
    }
    // Glazed lift in front of the landing.
    let u = AXIS + REACH + 1.25;
    let g = ground(mid, u) - 0.2;
    let top = hall + 3.6;
    block(Mat::GLASS, mid, u, (g + top) / 2., 2.2, top - g, 2.4, 0x9fcac8);
    block(Mat::BASE, mid, u, top + 0.12, 2.4, 0.3, 2.6, PALE);
    block(Mat::BASE, mid, u, g + 0.2, 2.3, 0.6, 2.5, PALE);
    for k in [-1., 1.] {
        for o in [-1., 1.] {
            block(Mat::PAINT, mid + k * 1.2, u + o * 1.1, (g + top) / 2., 0.12, top - g, 0.12, 0xd7dbda);
        }
    }
    for y in js::upto(g + 2.1, top - 1., 2.1) {
        block(Mat::PAINT, mid, u, y, 2.26, 0.09, 2.46, 0xd7dbda);
    }
}

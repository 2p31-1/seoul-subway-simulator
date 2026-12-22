//! src/scene/stations/gyeonggang-canopy.ts
//!
//! Gonjiam to Yeoju, and four ground-level Suin stops. Every platform has its own roof with a box
//! girder along the middle and arched ribs that rise from it to both edges.
//! Photographs are listed in docs/seoul-gyeonggang-platforms.md and in
//! docs/seoul-suin-platforms.md. Heights and bays are estimated from the
//! screen doors, signs and people, in metres.
use super::cross_beam::cross_beam;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::station_survey::station_survey;
use crate::scene::turnout::platform_access;

#[derive(Clone, Copy, PartialEq)]
enum Floor {
    Band,
    Patch,
}
#[derive(Clone, Copy)]
pub struct Plan {
    ceiling: u32,
    beam: u32,
    post: u32,
    floor: Option<Floor>,
    pub room: Option<u32>,
}
fn plan(c: &Course, st: &Platform) -> Option<Plan> {
    let (ceiling, beam, post, floor, room) = match (&*c.line.code, &*st.stop.code) {
        ("Kd", "K249") => (0x8d8683, 0x2f8f78, 0x3d9585, None, None),
        ("Kd", "K250") => (0x7d7672, 0x2f8a74, 0x35877a, None, None),
        ("Kd", "K266") => (0x857b72, 0xcfc6ba, 0xd9d1c8, None, None),
        ("Kd", "K267") => (0x75695f, 0xb99f82, 0xc9b79c, None, None),
        ("Kh", "K415") => (0x6f655c, 0xe0dacd, 0xe4dfd8, Some(Floor::Patch), None),
        ("Kh", "K416") => (0x6d645c, 0xdcdad3, 0xe3e6e7, Some(Floor::Band), None),
        ("Kh", "K417") => (0x716a68, 0xe2dfd6, 0xe1e2df, Some(Floor::Band), Some(0xe6e4de)),
        ("Kh", "K418") => (0x69635c, 0xa08a70, 0xd8d8d3, None, Some(0xd3765a)),
        ("Kh", "K419") => (0x6b6a6b, 0xd6d2ca, 0xd9dad8, None, Some(0xc05a56)),
        ("Kh", "K420") => (0x757475, 0xcfcdc7, 0xd4d6dd, None, Some(0xb75648)),
        _ => return None,
    };
    Some(Plan { ceiling, beam, post, floor, room })
}

#[derive(Clone, Copy)]
pub struct GullRoof {
    pub plan: Plan,
    pub valley: f64,
    pub rise: f64,
}
impl GullRoof {
    /// The underside is highest a little inside the outer edge.
    pub fn at(&self, x: f64, center: f64, half: f64) -> f64 {
        let t = js::min(1., js::abs(x - center) / half) / 0.82;
        self.valley + self.rise * (1. - js::pow(1. - t, 2.))
    }
}
pub fn gull_roof(c: &Course, st: &Platform) -> Option<GullRoof> {
    Some(GullRoof { plan: plan(c, st)?, valley: 4.98, rise: 1.02 })
}

/// Yeoju has its room in the middle of the island, beyond the steps.
pub fn gull_room_at(c: &Course, st: &Platform) -> f64 {
    if st.side > 0. { platform_access(c, st) - 27. * c.dir } else { st.d - 20. * c.dir }
}
pub fn gull_room(c: &Course, st: &Platform) -> Option<u32> {
    plan(c, st)?.room
}

/// A stretch where one half of the roof is left out.
#[derive(Clone, Copy)]
pub struct Open {
    pub a: f64,
    pub z: f64,
    pub side: f64,
}

const STEPS: [f64; 6] = [0.06, 0.24, 0.44, 0.66, 0.85, 1.];
#[allow(clippy::too_many_arguments)]
pub fn gull_canopy(
    b: &Batch, st: &Platform, roof: &GullRoof, a: f64, z: f64, left: f64, right: f64, f: f64, access: f64, plinth: f64, open: Option<Open>,
    well: Option<[f64; 2]>,
) {
    let plan = &roof.plan;
    let valley = roof.valley;
    let center = (left + right) / 2.;
    let half = (right - left) / 2. + 0.12;
    let at = |x: f64| roof.at(x, center, half);
    let tone = station_survey(&b.course.line.code, &st.stop.code);
    let beam = plan.beam;
    let post = tone.post_color.unwrap_or(plan.post);
    let wide = right - left > 7.;
    let clear = 1.24 / half;
    let runs = match well {
        Some([p, q]) => vec![[a - 0.35, p], [q, z + 0.35], [p, q]],
        None => vec![[a - 0.35, z + 0.35]],
    };
    for s in [-1., 1.] {
        let parted = open.filter(|o| o.side == s).map(|o| vec![[a - 0.35, o.a], [o.z, z + 0.35]]);
        for &[u, v] in parted.as_ref().unwrap_or(&runs) {
            // The roof parts in the middle where steps climb through it.
            let cut = well.is_some_and(|w| u == w[0]);
            let mut row: Vec<f64> = if cut { vec![clear] } else { vec![0.] };
            row.extend(STEPS.iter().filter(|&&t| !cut || t > clear + 0.04));
            for t in &mut row {
                *t = center + s * half * *t;
            }
            b.sweep(Mat::BASE, u, v, &row.iter().map(|&x| P(x, at(x) + 0.27)).collect::<Vec<_>>(), 0x9a9c9b, 1.6, 3.2);
            b.sweep(Mat::BASE, u, v, &row.iter().map(|&x| P(x, at(x) + 0.13)).collect::<Vec<_>>(), plan.ceiling, 1.6, 3.2);
            // Folded gutter along the outer edge.
            let x = center + s * half;
            let y = at(x);
            b.sweep(Mat::PAINT, u, v, &[P(x - s * 0.2, y + 0.02), P(x + s * 0.05, y - 0.04), P(x + s * 0.07, y + 0.33), P(x - s * 0.02, y + 0.33)], beam, 1., 3.2);
            let purlins: &[f64] = if cut { &[0.6, 0.8] } else { &[0.3, 0.55, 0.8] };
            for t in purlins {
                let q = center + s * half * t;
                let h = at(q);
                b.sweep(Mat::PAINT, u, v, &[P(q - 0.045, h + 0.12), P(q - 0.045, h), P(q + 0.045, h), P(q + 0.045, h + 0.12)], beam, 1., 3.2);
            }
        }
    }
    // The girder and the cable tray beside it.
    let girders = match well {
        Some([p, q]) => vec![[a - 0.2, p], [q, z + 0.2]],
        None => vec![[a - 0.2, z + 0.2]],
    };
    for [u, v] in girders {
        let girder = [P(center - 0.19, valley + 0.12), P(center - 0.19, valley - 0.3), P(center + 0.19, valley - 0.3), P(center + 0.19, valley + 0.12)];
        b.sweep(Mat::PAINT, u, v, &girder, beam, 1., 3.2);
        for s in [-1., 1.] {
            let tray = [P(center + s * 0.38, valley + 0.1), P(center + s * 0.38, valley - 0.02), P(center + s * 0.62, valley - 0.02), P(center + s * 0.62, valley + 0.16)];
            b.sweep(Mat::STEEL, u, v, &tray, 0x7e8283, 1., 3.2);
        }
    }
    let bays = js::ceil((z - a) / 7.3);
    let pitch = (z - a) / bays;
    for i in js::range(0., bays) {
        let d = a + (i + 0.5) * pitch;
        for off in [-pitch / 3., 0., pitch / 3.] {
            let gone = open.filter(|o| d + off > o.a - 0.1 && d + off < o.z + 0.1).map_or(0., |o| o.side);
            let from = if well.is_some_and(|w| d + off > w[0] - 0.1 && d + off < w[1] + 0.1) { clear } else { 0. };
            rib(b, d + off, center, half, &at, off == 0., beam, gone, from);
        }
        // Pairs stand clear of the steps. Yeoju has two rows all along.
        let stairs = js::abs(d - access) < 11. && open.is_none();
        let pair = wide || stairs;
        let reach = if wide { 1.95 } else { 1.41 };
        let lone = open.map_or(center, |o| center - o.side * 0.75);
        let two = [center - reach, center + reach];
        for &x in if pair { &two[..] } else { std::slice::from_ref(&lone) } {
            let top = if pair || open.is_some() { at(x) - 0.16 } else { valley - 0.28 };
            if tone.round == Some(false) {
                b.box_(Mat::PAINT, d, x, (f + top) / 2., 0.44, top - f, 0.44, post);
                b.box_(Mat::STEEL, d, x, f + plinth / 2., 0.48, plinth, 0.48, 0x8f8d8a);
            } else {
                b.pole(Mat::PAINT, d, x, (f + top) / 2., 0.165, top - f, post);
                b.pole(Mat::STEEL, d, x, f + plinth / 2., 0.2, plinth, 0x9a9d9e);
            }
            b.pole(Mat::GRANITE, d, x, f + 0.006, 0.52, 0.014, 0x565759);
            b.face(Mat::SHADOW, d, x, f + 0.036, 2.16, 2.8, 0., 0xffffff, -HALF);
            if i % 2. == 0. {
                // Bright rainwater pipe with an elbow under the girder.
                let q = d + 0.24;
                b.pole(Mat::CHROME, q, x, (f + top - 0.55) / 2., 0.055, top - 0.55 - f, 0xc9cccd);
                let elbow = if pair { x - js::sign(x - center) * 0.7 } else { x + 0.24 };
                b.rod(Mat::CHROME, b.coord(q, x, top - 0.56), b.coord(q - 0.16, elbow, top - 0.12), 0.055, 0xc9cccd, 0.);
            }
        }
    }
    if let Some(floor) = plan.floor {
        // Dark granite stops short of the tactile paving at the doors.
        let step = if floor == Floor::Band { 2.95 } else { 1.8 };
        let n = js::floor((z - a - 3.) / step);
        for i in js::range_to(0., n) {
            let d = a + 1.5 + i * step;
            if open.is_none() && js::abs(d - access) < 8.3 {
                continue;
            }
            // Beside the steps only the strip next to the doors is left.
            let tight = open.filter(|o| d > o.a - 4. && d < o.z + 3.);
            let w = right - left - (if tight.is_some() { 4.9 } else { 2.7 });
            if floor == Floor::Band {
                b.box_(Mat::GRANITE, d, tight.map_or(center, |o| center - o.side * 1.05), f + 0.004, w, 0.016, 0.6, 0x626365);
            } else {
                b.box_(Mat::GRANITE, d, center + (if i % 2. != 0. { -1. } else { 1. }) * w * 0.27, f + 0.004, w * 0.44, 0.016, 0.88, 0x707070);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn rib(b: &Batch, d: f64, center: f64, half: f64, at: &dyn Fn(f64) -> f64, main: bool, color: u32, gone: f64, from: f64) {
    let all: &[f64] = if main { &[0., 0.24, 0.5, 0.76, 1.] } else { &[0.06, 0.36, 0.68, 1.] };
    let mut cuts: Vec<f64> = all.iter().copied().filter(|&t| t > from).collect();
    if from != 0. {
        cuts.insert(0, from);
    }
    let deep = if main { 0.26 } else { 0.13 };
    let wide = if main { 0.15 } else { 0.1 };
    for s in [-1., 1.] {
        if s == gone {
            continue;
        }
        for w in cuts.windows(2) {
            let u = center + s * half * w[0];
            let v = center + s * half * w[1];
            cross_beam(b, Mat::PAINT, d, u, at(u) - deep / 2., v, at(v) - deep / 2., wide, deep, color);
        }
    }
}

/// Heated waiting room with large panels, a window band and a glazed door
/// towards the trains. It has panels on every side at Sejong and Yeoju.
#[allow(clippy::too_many_arguments)]
pub fn gull_waiting(b: &Batch, d: f64, x: f64, f: f64, inner: f64, color: u32, width: f64, length: f64) {
    let h = 2.95;
    let sill = 0.92;
    let head = 2.12;
    let frame = 0xbfc3c2;
    let joint = 0xd9cfc6;
    let s = js::or(inner, 1.);
    b.box_(Mat::BASE, d, x, f + h + 0.05, width + 0.16, 0.12, length + 0.16, 0x8d8f8e);
    for k in [-1., 1.] {
        let face = x + k * width / 2.;
        let door = k == s;
        // The door leaves an opening in the middle of the long side.
        let parts: &[[f64; 2]] = if door { &[[-length / 2., -0.95], [0.95, length / 2.]] } else { &[[-length / 2., length / 2.]] };
        for &[u, v] in parts {
            let m = d + (u + v) / 2.;
            let l = v - u;
            b.box_(Mat::BASE, m, face, f + sill / 2., 0.1, sill, l, color);
            b.box_(Mat::RUBBER, m, face + k * 0.004, f + 0.06, 0.102, 0.12, l, 0x3f4142);
            b.box_(Mat::GLASS, m, face, f + (sill + head) / 2., 0.03, head - sill, l - 0.12, 0x86aaa3);
            for y in [sill, head] {
                b.box_(Mat::STEEL, m, face, f + y, 0.13, 0.06, l, frame);
            }
            let n = js::max(1., js::round(l / 1.25));
            for i in js::range_to(0., n) {
                let q = d + u + l * i / n;
                b.box_(Mat::STEEL, q, face, f + (sill + head) / 2., 0.12, head - sill, 0.05, frame);
                b.box_(Mat::STEEL, q, face + k * 0.051, f + sill / 2. + 0.06, 0.006, sill - 0.12, 0.02, joint);
                b.box_(Mat::STEEL, q, face + k * 0.051, f + (head + h) / 2., 0.006, h - head, 0.02, joint);
            }
        }
        b.box_(Mat::BASE, d, face, f + (head + h) / 2., 0.1, h - head, length, color);
        if door {
            for q in [-0.95, 0., 0.95] {
                b.box_(Mat::STEEL, d + q, face + k * 0.03, f + head / 2., 0.07, head, 0.06, frame);
            }
            b.box_(Mat::GLASS, d, face + k * 0.02, f + head / 2., 0.03, head, 1.84, 0x9dbcb5);
        }
    }
    for k in [-1., 1.] {
        let q = d + k * length / 2.;
        b.box_(Mat::BASE, q, x, f + sill / 2., width, sill, 0.1, color);
        b.box_(Mat::BASE, q, x, f + (head + h) / 2., width, h - head, 0.1, color);
        b.box_(Mat::GLASS, q, x, f + (sill + head) / 2., width - 0.12, head - sill, 0.03, 0x86aaa3);
        for y in [sill, head] {
            b.box_(Mat::STEEL, q, x, f + y, width, 0.06, 0.13, frame);
        }
        for o in [-1., 0., 1.] {
            b.box_(Mat::STEEL, q, x + o * (width / 2. - 0.05), f + (sill + head) / 2., 0.07, head - sill, 0.12, frame);
        }
    }
    // Seats along the back wall are visible through the windows.
    b.box_(Mat::PAINT, d, x - s * (width / 2. - 0.4), f + 0.43, 0.42, 0.07, length - 1., 0x9a6a3e);
    for k in [-1., 0., 1.] {
        b.box_(Mat::STEEL, d + k * (length / 2. - 1.), x - s * (width / 2. - 0.4), f + 0.2, 0.34, 0.4, 0.08, frame);
    }
}

//! src/scene/gayang.ts
use crate::course::Platform;
use crate::geom::{Geometry, PlaneGeometry};
use crate::js;
use crate::lines::{clamp, smoothstep};
use crate::material::{Mat, WEB_LOOK};
use crate::model::Model;
use crate::scene::geometry::{slide, tint, Batch, Sweep, HALF, P, P3, PI, WHITE};
use crate::scene::open_station::Apron;
use crate::scene::signs::Signs;
use crate::scene::station_survey::station_survey;
use crate::scene::spare_cars::car_centres;
use crate::scene::stations::gayang_shaft::{ENDS, MIDDLE, beside, landing, shaft, stretches};
use std::cell::Cell;
use std::sync::{Arc, LazyLock};

// Line 9 phase 1, drawing A-501 (KONEPS 20240909598, file 15, p.21).
// The dimension strings give a 165 m platform and a 27.8 m station box.
// Track offsets and stair positions are scaled from the B2 drawing.
pub const PAIR: f64 = 9.45;
const CENTRE_GAP: f64 = 4.6;
const STEEL: u32 = 0xb8b9b4;
const SLATE: u32 = 0x37424b;
const GLASS: u32 = 0x829daa;
const COAL: u32 = 0x192229;
fn inner(st: &Platform) -> bool {
    st.siding.as_deref() == Some("inner")
}
fn island_half(st: &Platform) -> f64 {
    if inner(st) {
        CENTRE_GAP / 2.
    } else {
        PAIR + CENTRE_GAP / 2.
    }
}
fn flare(st: &Platform, d: f64) -> f64 {
    1. - smoothstep(82.5, 192.5, js::abs(d - st.d))
}
pub fn gayang_siding(st: &Platform, d: f64, base: f64) -> f64 {
    (if inner(st) { -1. } else { 1. }) * (base + (PAIR - 4.15) * flare(st, d))
}

pub fn gayang_gap(st: &Platform, d: f64, base: f64, siding: f64) -> f64 {
    base + (CENTRE_GAP - base) * flare(st, d) + 2. * js::max(0., siding)
}

pub fn gayang_aprons(st: &Platform, gap: f64, siding: f64) -> Vec<Apron> {
    let left = js::min(0., siding) + st.edge;
    let right = js::max(0., siding) - st.edge;
    vec![Apron { left, right, fence: 0. }, Apron { left: gap - right, right: gap - left, fence: 0. }]
}

// Door leaves use their instance's Z axis for sliding. Rotate the plane
// geometry instead, so the lettering travels with the leaf on either side.
static BANDS: LazyLock<[Arc<Geometry>; 2]> =
    LazyLock::new(|| [-HALF, HALF].map(|a| Arc::new(PlaneGeometry(&[]).rotate_y(a).bound())));
/// One half of the doors of the passing track.
pub struct Leaf {
    pub model: Model,
    moved: f64,
}
/// Doors that open for a train on the express road while the player waits.
/// The station keeps it and draws both leaves ahead of its other parts.
pub struct Passing {
    arrival: f64,
    departure: f64,
    distance: f64,
    pub leaves: [Leaf; 2],
}
// Same arrival, departure and two-second stroke as Traffic.overtake.
/// True when the leaves have moved.
pub fn update_gayang(train: &mut Passing, elapsed: f64) -> bool {
    let open = clamp(js::min(elapsed - train.arrival, train.departure - elapsed) / 2., 0., 1.);
    let mut changed = false;
    for (leaf, to) in train.leaves.iter_mut().zip([-open * train.distance, open * train.distance]) {
        let from = leaf.moved;
        for draw in &mut leaf.model.draws {
            leaf.moved = from;
            changed |= slide(&mut draw.instances, &mut leaf.moved, to);
        }
    }
    changed
}

// 2025-05-08 express/local header photographs and 2025-07-02 platform
// photograph on Wikimedia Commons. The red strips identify express doors.
// Use each physical face to select its direction, independent of the train.
pub fn gayang_doors(
    b: &Batch,
    labels: &Signs,
    positions: &[f64],
    edge: f64,
    s: f64,
    f: f64,
    width: f64,
    a: f64,
    z: f64,
    leaves: Option<[&Batch; 2]>,
    spare: bool,
) -> Option<Passing> {
    let st = b.course.nearest((a + z) / 2.);
    let mid = island_half(st);
    let remote = edge > mid;
    let fast = js::abs(edge - mid) < PAIR * 0.5;
    let timetable = b.course.track.service.as_ref();
    let call = timetable.and_then(|t| t.times.get(&st.i));
    let arrival = call.and_then(|c| c.pass_at).unwrap_or(0.);
    let departure = call.and_then(|c| c.leave).unwrap_or(0.);
    let timed = timetable.filter(|_| !spare && fast && !remote && leaves.is_none() && arrival != 0. && departure > arrival);
    let own = timed.map(|_| ["Gayang express A", "Gayang express B"].map(|name| Batch::new(&b.course, &b.kit, name)));
    let leaves = own.as_ref().map(|l| [&l[0], &l[1]]).or(leaves);
    let band = if fast { 0xbb1829 } else { 0x53687c };
    let text = if fast { labels.nine_express_band } else { labels.nine_local_band };
    let header = match (remote, fast) {
        (false, false) => labels.nine_local_header,
        (false, true) => labels.nine_express_header,
        (true, false) => labels.nine_far_local_header,
        (true, true) => labels.nine_far_express_header,
    };
    let header = header.unwrap_or(if remote { labels.far_header } else { labels.header });
    let x = edge + s * 0.165;
    let top = f + 2.2;
    b.sweep(
        Mat::BASE,
        a,
        z,
        &[P(x - s * 0.11, top), P(x - s * 0.11, top + 0.55), P(x + s * 0.11, top + 0.55), P(x + s * 0.11, top)],
        0x4d5459,
        1.,
        3.2,
    );
    b.sweep(Mat::RUBBER, a, z, &[P(x + s * 0.115, top + 0.54), P(x + s * 0.115, f + 3.14)], COAL, 1., 3.2);
    for j in (0..8).map(f64::from) {
        let y = top + 0.56 + j * 0.046;
        b.sweep(Mat::BASE, a, z, &[P(x + s * 0.122, y), P(x + s * 0.122, y + 0.012)], SLATE, 1., 3.2);
    }
    let fixed = |lo: f64, hi: f64| {
        let n = js::ceil((hi - lo) / 1.48);
        if n < 1. {
            return;
        }
        let pitch = (hi - lo) / n;
        for i in js::range(0., n) {
            let d = lo + (i + 0.5) * pitch;
            b.box_(Mat::GLASS, d, x, f + 1.1, 0.036, 2.13, pitch - 0.045, GLASS);
            b.box_(Mat::STEEL, d - pitch / 2., x, f + 1.1, 0.12, 2.2, 0.063, STEEL);
            b.box_(Mat::BASE, d, x, f + 0.074, 0.114, 0.146, pitch, SLATE);
            b.box_(Mat::PAINT, d, x, f + 1.036, 0.049, 0.032, pitch - 0.05, band);
        }
    };
    let cursor = Cell::new(a);
    for (i, &d) in positions.iter().enumerate() {
        fixed(cursor.get(), d - width / 2.);
        cursor.set(d + width / 2.);
        for side in [-1., 1.] {
            let leaf = leaves.map_or(b, |l| if side < 0. { l[0] } else { l[1] });
            let p = d + side * width / 4.;
            let q = x + s * 0.067;
            let len = width / 2. - 0.012;
            leaf.box_(Mat::GLASS, p, q, f + 1.12, 0.031, 2.08, len, GLASS);
            for end in [-1., 1.] {
                leaf.box_(Mat::BASE, p + end * (len / 2. - 0.014), q, f + 1.1, 0.063, 2.2, 0.029, SLATE);
            }
            leaf.box_(Mat::BASE, p, q, f + 0.071, 0.093, 0.142, len, SLATE);
            leaf.box_(Mat::BASE, p, q, top - 0.038, 0.075, 0.076, len, SLATE);
            leaf.box_(Mat::PAINT, p, q, f + 1.036, 0.046, 0.121, len - 0.03, if side < 0. { band } else { 0x515462 });
            if let (true, Some(text)) = (side < 0., text) {
                for sign in [-1., 1.] {
                    let shape = &BANDS[usize::from(sign * b.course.layout_sign(p) > 0.)];
                    leaf.place(shape, text, p, q + sign * 0.026, f + 1.036, 1., 0.116, 0.58, WHITE);
                }
            } else {
                for k in [-1., 0., 1.] {
                    leaf.box_(Mat::LIGHT, p + 0.056 * k, q, f + 1.036, 0.048, 0.042, 0.024, 0xe1e1df);
                }
            }
            b.box_(Mat::STEEL, d + side * width / 2., x, f + 1.1, 0.187, 2.2, 0.071, STEEL);
            for k in [-1., 1.] {
                b.box_r(
                    Mat::RUBBER,
                    d + side * 0.69 + k * 0.053,
                    edge + s * 0.59,
                    f + 0.029,
                    0.159,
                    0.009,
                    0.055,
                    COAL,
                    k * s * 0.79,
                    0.,
                    0.,
                );
            }
        }
        b.box_(Mat::LIGHT, d, x, top + 0.041, 0.24, 0.066, width, 0xf7fbff);
        b.box_(Mat::BASE, d, x, top + 0.525, 0.237, 0.016, 2.48, 0x22262c);
        b.face(header, d, x + s * 0.116, top + 0.295, 2.48, 0.413, s * HALF, WHITE, 0.);
        if i % 4 == 2 {
            let at = d - 2.27;
            b.box_(Mat::BASE, at, x + s * 0.139, top + 0.386, 0.118, 0.667, 1.42, COAL);
            b.face(labels.ads[(i >> 2) % 4], at, x + s * 0.205, top + 0.386, 1.37, 0.62, s * HALF, WHITE, 0.);
        }
    }
    fixed(cursor.get(), z);
    let start = timed?.start;
    Some(Passing {
        arrival: arrival - start,
        departure: departure - start,
        distance: js::max(0.93, b.course.line.train.door_width * 0.5 + 0.17),
        leaves: own?.map(|leaf| Leaf { model: leaf.finish(), moved: 0. }),
    })
}

// See the staircase, central guide path and T-shaped door markers in
// https://platfrom.tistory.com/entry/가양역서울 (2017 platform photos).
fn stair(b: &Batch, d: f64, x: f64, dir: f64, f: f64, labels: &Signs) {
    let n = 29.;
    let run = 0.293;
    let rise = 0.162;
    let width = 1.62;
    for i in js::range(0., n) {
        let h = rise * (i + 1.);
        let p = d + dir * (i + 0.5) * run;
        b.box_(Mat::GRANITE, p, x, f + h / 2., width, h, run, tint(0xd2d5d0, 1.31));
        b.box_(Mat::STEEL, p - dir * 0.115, x, f + h, width, 0.012, 0.049, 0xb9bbba);
        if i % 4. == 0. {
            b.box_(Mat::LIGHT, p - dir * 0.151, x, f + h - 0.077, 0.49, 0.035, 0.012, 0xcfe7c4);
        }
    }
    for s in [-1., 1.] {
        let q = x + s * 0.933;
        b.box_(Mat::GRANITE, d + dir * 4.13, q, f + 0.063, 0.275, 0.126, 9.11, 0xabaaa3);
        b.box_(Mat::PAINT, d - dir * 0.32, q, f + 0.133, 0.218, 0.014, 0.042, 0xffbf2a);
        for i in js::upto(0., n, 3.) {
            b.pole(Mat::STEEL, d + dir * i * run, q, f + 0.49 + i * rise, 0.024, 0.98, STEEL);
        }
        for h in [0.72, 1.01] {
            b.rod(Mat::STEEL, b.coord(d, q, f + h), b.coord(d + dir * n * run, q, f + n * rise + h), 0.032, STEEL, 0.);
            b.rod(Mat::STEEL, b.coord(d - dir * 0.37, q, f + h), b.coord(d, q, f + h), 0.032, STEEL, 0.);
        }
        b.box_(Mat::BASE, d + dir * 5.91, q, f + 1.54, 0.16, 3.07, 5.19, 0xb1b2ac);
        b.box_(Mat::STEEL, d + dir * 5.91, q, f + 0.115, 0.176, 0.223, 5.19, 0x797a72);
    }
    b.box_(Mat::BUMPS, d - dir * 0.17, x, f + 0.025, 1.57, 0.018, 0.31, WHITE);
    let sign = d - dir * 0.97;
    b.box_(Mat::BASE, sign, x, f + 2.64, 3.49, 0.436, 0.123, SLATE);
    b.face(labels.exit, sign - dir * 0.065, x, f + 2.64, 3.45, 0.383, if dir > 0. { 0. } else { PI }, WHITE, 0.);
    for s in [-1., 1.] {
        b.pole(Mat::STEEL, sign, x + s * 1.27, f + 2.985, 0.019, 0.26, STEEL);
    }
}

fn lighting(b: &Batch, a: f64, z: f64, left: f64, right: f64, f: f64, origin: f64, dir: f64, ceiling: u32) {
    let h = f + 3.12;
    let m = (left + right) / 2.;
    // Leave an opening over the flights to the mezzanine.
    let p = origin + dir * 26.6;
    let q = origin + dir * 32.6;
    let lo = js::min(p, q);
    let hi = js::max(p, q);
    let panels = |d0: f64, d1: f64, x0: f64, x1: f64| {
        // Shadow the panel edges against the screen headers and stair opening.
        b.sweep(
            Mat::BASE,
            d0,
            d1,
            &[P3(x0, h, 0.55), P(x0 + 0.22, h), P(x1 - 0.22, h), P3(x1, h, 0.55)],
            tint(ceiling, 1.43),
            1.,
            3.2,
        );
        for delta in [-2.04, -1.27, -0.61, 0.61, 1.27, 2.04] {
            let x = m + delta;
            if x > x0 && x < x1 {
                b.sweep(Mat::BASE, d0, d1, &[P(x - 0.005, h - 0.009), P(x + 0.005, h - 0.009)], 0x656668, 1., 3.2);
            }
        }
    };
    panels(a, lo, left, right);
    panels(lo, hi, left, m - 1.02);
    panels(lo, hi, m + 1.02, right);
    panels(hi, z, left, right);
    for i in (-81..=81).map(f64::from) {
        let d = origin + i * dir;
        let open = d >= lo && d <= hi;
        if !open {
            b.box_(Mat::BASE, d, m, h - 0.008, right - left, 0.012, 0.012, 0x7b7b78);
        }
        if !open && (i - 1.) % 3. == 0. {
            b.box_(Mat::BASE, d - 0.5, m, h - 0.023, 1.44, 0.038, 0.222, 0x969894);
            for k in [-1., 1.] {
                b.box_(Mat::LAMP, d - 0.5 + k * 0.052, m, h - 0.052, 1.35, 0.034, 0.041, 0xfffeef);
            }
        }
        for s in [-1., 1.] {
            if i % 2. == 0. {
                let x = m + s * 2.47;
                b.box_(Mat::STEEL, d + 0.5, x, h - 0.018, 0.179, 0.032, 0.37, STEEL);
                b.box_(Mat::LAMP, d + 0.5, x, h - 0.039, 0.108, 0.018, 0.292, 0xe0eeff);
            }
            if i % 6. == 0. {
                let x = m + s * 1.66;
                b.box_(Mat::BASE, d + 0.5, x, h - 0.015, 0.478, 0.023, 0.489, 0x666962);
                for u in [0.45, 0.343, 0.24] {
                    b.box_(Mat::STEEL, d + 0.5, x, h - 0.038 + (u - 0.45) * 0.075, u, 0.015, u, STEEL);
                }
            }
        }
    }
}

fn access(b: &Batch, st: &Platform, labels: &Signs, x: f64, f: f64, other: bool) {
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let dir = b.course.dir;
    let at = |d: f64| st.d + d * dir;
    let local = if other { labels.nine_far_local_name } else { labels.nine_local_name };
    let local = local.unwrap_or_else(|| labels.name_for(other));
    let express = if other { labels.nine_far_express_name } else { labels.nine_express_name }.unwrap_or(local);
    let boards = if other {
        [labels.nine_far_local_platform, labels.nine_far_express_platform]
    } else {
        [labels.nine_local_platform, labels.nine_express_platform]
    };
    for u in [-57., -3.] {
        let d = at(u);
        b.box_(Mat::GRANITE, d, x, f + 1.56, 1.58, 3.12, 3.64, tint(0xd2d5d0, 1.31));
        for j in (1..6).map(f64::from) {
            b.box_(Mat::RUBBER, d, x, f + j * 0.52, 1.59, 0.012, 3.65, 0x555854);
        }
        for s in [-1., 1.] {
            b.box_(Mat::BASE, d, x + s * 0.8, f + 1.61, 0.019, 1.005, 1.94, SLATE);
            b.face(
                if s == (if other { -1. } else { 1. }) { express } else { local },
                d,
                x + s * 0.816,
                f + 1.61,
                1.86,
                0.93,
                s * HALF,
                WHITE,
                0.,
            );
            b.box_(Mat::STEEL, d, x + s * 0.8, f + 0.115, 0.033, 0.223, 3.64, 0x797a72);
        }
        b.box_(Mat::STEEL, d - dir * 1.838, x, f + 1.127, 1.24, 2.254, 0.052, 0x8e918e);
        b.box_(Mat::RUBBER, d - dir * 1.87, x, f + 1.127, 0.014, 2.23, 0.012, 0x33363b);
        b.box_(Mat::LIGHT, d - dir * 1.862, x, f + 2.47, 0.42, 0.156, 0.041, 0x91c096);
    }
    for u in [-68., -43., -28., -13., 8., 43., 58., 73.] {
        let d = at(u);
        b.box_(Mat::STEEL, d, x, f + 1.56, 0.64, 3.12, 0.75, survey.post_color.unwrap_or(0xbcbab1));
        b.box_(Mat::STEEL, d, x, f + 0.084, 0.663, 0.168, 0.768, survey.base.unwrap_or(0x888a85));
        for j in (1..6).map(f64::from) {
            b.box_(Mat::RUBBER, d, x, f + 0.52 * j, 0.647, 0.011, 0.757, 0x4e514d);
        }
        b.box_(Mat::BASE, d, x, f + 1.955, 0.659, 0.282, 0.769, survey.band.unwrap_or(0x325885));
        for s in [-1., 1.] {
            b.face(labels.pole, d + s * 0.389, x, f + 1.565, 0.336, 0.448, if s < 0. { 0. } else { PI }, WHITE, 0.);
        }
        b.box_(Mat::PAINT, d - 0.399, x, f + 0.87, 0.15, 0.15, 0.052, 0xb44a3b);
        b.pole(Mat::PAINT, d - 0.555, x, f + 0.294, 0.119, 0.508, 0xb42029);
        b.box_(Mat::RUBBER, d - 0.555, x, f + 0.575, 0.196, 0.055, 0.086, COAL);
    }
    for u in [-38., 12., 48.] {
        let d = at(u);
        for s in [-1., 1.] {
            let q = x + s * 1.34;
            let fast = s == (if other { -1. } else { 1. });
            let led = !other && u == 12. && fast == inner(st);
            let w = 2.06;
            let h = if led { w / 3.55 } else { w / 5. };
            let y = f + 2.61;
            b.box_(Mat::RUBBER, d, q, y, w + 0.082, h + 0.081, 0.129, COAL);
            for k in [-1., 1.] {
                b.face(
                    if led { labels.led } else { boards[usize::from(fast)].unwrap_or(labels.platform) },
                    d + k * 0.069,
                    q,
                    y,
                    w,
                    h,
                    if k < 0. { 0. } else { PI },
                    WHITE,
                    0.,
                );
                b.pole(Mat::BASE, d, q + k * 0.66, f + 2.98, 0.017, 0.262, 0x777b78);
            }
        }
    }
    stair(b, at(MIDDLE), x, dir, f, labels);
    landing(b, at(MIDDLE), x, dir, f, f + 3.12);
    for s in [-1., 1.] {
        stair(b, at(s * ENDS), x, dir * s, f, labels);
        landing(b, at(s * ENDS), x, dir * s, f, 5.5);
    }
}

pub fn gayang_station(
    b: &Batch,
    st: &Platform,
    aprons: &[Apron],
    labels: &Signs,
    a: f64,
    z: f64,
    f: f64,
    y: f64,
    wall: f64,
    far_wall: f64,
) {
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let mid = (wall + far_wall) / 2.;
    let lo = mid - 13.9;
    let hi = mid + 13.9;
    for [x, sign] in [[lo, 1.], [hi, -1.]] {
        b.sweep(Mat::CEMENT, a, z, &[P3(x, -0.41, 0.44), P(x, 1.15), P3(x, y, 0.6)], 0x77797c, 2.3, 3.2);
        for h in [0.69, 0.93, 1.17, 3.74] {
            b.sweep(Mat::RUBBER, a, z, &[P(x + sign * 0.068, h), P(x + sign * 0.068, h + 0.039)], 0x292e32, 1., 3.2);
        }
    }
    // Open over the flights between both ends of the islands.
    let mut shafts = vec![];
    if !WEB_LOOK {
        shafts.extend(aprons.iter().map(|p| shaft(st.d + MIDDLE * b.course.dir, (p.left + p.right) / 2., b.course.dir)));
        shafts.sort_by(|p, q| p.left.total_cmp(&q.left));
    }
    stretches(&shafts, a, z, |u, v, across| {
        for [l, r] in beside(across, lo, hi) {
            b.sweep(Mat::CEMENT, u, v, &[P(l, y), P(r, y)], 0x727476, 2., 3.2);
        }
    });
    for i in (-16..=16).map(f64::from) {
        b.box_(Mat::CEMENT, st.d + 5. * i, mid, y / 2. - 0.2, 0.45, y + 0.4, 3.58, 0x777b7e);
    }
    for (index, &Apron { left, right, .. }) in aprons.iter().enumerate() {
        let x = (left + right) / 2.;
        let s = if index > 0 { -1. } else { 1. };
        // A longitudinal guide line by the columns, with branches to the
        // doors. Keep the dark floor bands clear of the tactile surface.
        let guide = x + s * 1.32;
        // Fade the floor under the screens, returning to full light at the bumps.
        let floor = f + 0.005;
        b.sweep_with(
            Mat::BASE,
            a,
            z,
            &[P3(left, floor, 0.42), P(left + 0.48, floor), P(x, floor), P(right - 0.48, floor), P3(right, floor, 0.42)],
            survey.floor.unwrap_or(0xdadbd6),
            1.,
            1.5,
            Sweep { lum: Some(&|d, _, _| 0.86 + 0.11 * js::cos((d - st.d) * 2.09)), ..Default::default() },
        );
        b.sweep(Mat::RIBS, a, z, &[P(guide - 0.15, f + 0.022), P(guide + 0.15, f + 0.022)], 0xffffff, 0.301, 3.2);
        for i in (-81..=81).map(f64::from) {
            let d = st.d + i;
            b.box_(Mat::BASE, d, x, f + 0.009, right - left, 0.005, 0.008, 0x989890);
            if i % 10. == 0. {
                b.box_(Mat::BASE, d, x, f + 0.013, 2.21, 0.006, 0.182, 0x595d5c);
            }
        }
        for k in (-4..=4).map(f64::from) {
            let q = x + k * 0.611;
            b.sweep(Mat::BASE, a, z, &[P(q - 0.004, f + 0.01), P(q + 0.004, f + 0.01)], 0xacaca4, 1., 3.2);
        }
        let t = &b.course.line.train;
        for car in car_centres(&b.course, st) {
            for &dz in &t.doors {
                let d = car - dz;
                for e in [left + 0.626, right - 0.626] {
                    b.box_(Mat::BUMPS, d, e, f + 0.016, 0.297, 0.014, 1.82, WHITE);
                }
                // A single crossing per car keeps the guidance path out of lifts.
                if dz == t.doors[1] && js::abs(d - st.d) > 5. && js::abs((d - st.d) * b.course.dir - 29.) > 6. {
                    b.box_r(Mat::RIBS, d, x, f + 0.015, 0.301, 0.013, right - left - 1.55, 0xffffff, HALF, 0., 0.);
                }
            }
        }
        lighting(b, a, z, left + 0.19, right - 0.19, f, st.d, b.course.dir, survey.ceiling.unwrap_or(0xe0e5ec));
        access(b, st, labels, x, f, index > 0);
        // Close the back of the platform around the two end stairs. The
        // running track remains open past each side of the stair enclosure.
        for [end, dir] in [[a, -1.], [z, 1.]] {
            b.box_(Mat::CEMENT, end, x, (f - 0.399) / 2., right - left, f + 0.4, 0.092, 0x92948d);
            let width = (right - left) * 0.5 - 1.06;
            for side in [-1., 1.] {
                let q = x + side * (1.06 + width * 0.5);
                b.box_(Mat::BASE, end, q, f + 1.56, width, 3.12, 0.15, 0xb6b5ad);
                b.box_(Mat::STEEL, end - dir * 0.084, q, f + 1.07, 0.931, 2.14, 0.04, 0x777d7e);
                b.box_(Mat::GLASS, end - dir * 0.117, q, f + 1.51, 0.584, 0.49, 0.043, GLASS);
            }
        }
        super::stations::k9_survey::gayang(b, st.d, x, f);
        // Pairs of plain steel boxes between the columns.
        for u in [-22., 38.] {
            let d = st.d + u * b.course.dir;
            for k in [-1., 1.] {
                let q = x + k * 0.29;
                b.box_(Mat::STEEL, d, q, f + 0.215, 0.46, 0.43, 1.5, 0x9b9ea1);
                b.box_(Mat::BASE, d, q, f + 0.435, 0.48, 0.02, 1.53, 0xb4b6b7);
            }
            b.face(Mat::SHADOW, d, x, f + 0.028, 1.7, 2.4, 0., 0xffffff, -HALF);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, model};
    use crate::scene::guro_yard::fixture::{KIT, course, drawn, labels, platforms, station};

    /// The instance matrices of both leaves.
    fn matrices(p: &Passing) -> Value {
        let draws = p.leaves.iter().flat_map(|l| &l.model.draws);
        let full = |d: &crate::model::Draw| {
            let columns = d.instances.iter().flat_map(|i| i.columns);
            let last = [0., 0., 0., 1.].into_iter().cycle();
            Value::F32(columns.zip(last).flat_map(|([x, y, z], w)| [x, y, z, w]).collect())
        };
        Value::List(draws.map(full).collect())
    }

    #[test]
    fn same_as_web() {
        crate::oracle::check("scene/gayang", |case, input| {
            let (c, f) = (course(input), input["f"].num());
            let st = station(&c, "907");
            if case.starts_with("안전문") {
                let [edge, s, width, a, z] = ["edge", "s", "width", "a", "z"].map(|k| input[k].num());
                let b = Batch::new(&c, &KIT, "");
                let mut leaves = gayang_doors(&b, &labels(&KIT), &input["positions"].nums(), edge, s, f, width, a, z, None, false);
                let Value::List(body) = model(&b.finish(), &KIT) else { unreachable!() };
                let body = body.into_iter().map(|d| Value::List(vec![d])).collect();
                let first = leaves.as_ref().map_or(Value::List(vec![]), matrices);
                let moves = input["at"].nums().into_iter().map(|e| {
                    leaves.as_mut().map_or(Value::List(vec![]), |p| {
                        update_gayang(p, e);
                        matrices(p)
                    })
                });
                let moves = Value::List(moves.collect());
                return vec![Value::from(if leaves.is_some() { 2. } else { 0. }), Value::List(body), first, moves].into();
            }
            let shape = [-260., -190., -120., -82.5, 0., 40., 82.5, 111., 171.3].map(|t| {
                let s = gayang_siding(st, st.d + t, 4.15);
                [s, gayang_gap(st, st.d + t, 4., s)]
            });
            let (gap, siding) = (input["gap"].num(), input["siding"].num());
            let aprons = gayang_aprons(st, gap, siding);
            let (a, z) = (st.d - st.half, st.d + st.half);
            let signs = Signs::stand_in(&KIT, input["fitted"].bool());
            let hall = drawn(&c, |b| gayang_station(b, st, &aprons, &signs, a, z, f, 4.6, -5., gap + 5.));
            vec![Value::from(shape), platforms(&aprons), hall].into()
        });
    }
}

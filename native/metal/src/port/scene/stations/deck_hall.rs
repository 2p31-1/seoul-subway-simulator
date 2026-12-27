//! src/scene/stations/deck-hall.ts
//!
//! Suin–Bundang platforms below the station buildings at Cheongnyangni and
//! Wangsimni. Sources are in docs/seoul-suin-platforms.md. The slab height,
//! girders and bays are estimated from the doors and signs, in metres.
use super::bridge_hall::building_hall;
use crate::course::{Course, Platform};
use crate::geom::Shade;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::other_lines::apart;
use crate::scene::station_survey::station_survey;
use crate::scene::turnout::platform_access;

pub fn deck_hall(c: &Course, st: &Platform) -> bool {
    c.line.code == "Kd" && matches!(&*st.stop.code, "K209" | "K210")
}
/// Underside of the slab, clear of the overhead line and its hangers.
const DECK_SOFFIT: f64 = 7.3;
/// The same, or the beams of the Jungang line's deck where that covers these platforms.
pub fn deck_soffit(c: &Course, st: &Platform) -> f64 {
    if under_jungang(c, st) { 6.89 } else { DECK_SOFFIT }
}
/// Wangsimni on the shared map: one deck over both islands, built by
/// gyeongwon_station.rs whichever train the player is in.
fn under_jungang(c: &Course, st: &Platform) -> bool {
    st.stop.code == "K210" && apart(c, &c.line.code, "Kc", &st.stop.name)
}
const ROOF: f64 = 4.62;
/// Half the width of the ticket hall over the island there.
const ROOM_HALF: f64 = 7.6;

/// The ticket hall in the storey of the Jungang line's deck, which leaves room
/// for it, and its floor. The room is an estimate as wide as the island and the
/// two tracks beside it.
fn jungang_room(b: &Batch, st: &Platform, aprons: &[Apron]) {
    let Some(p) = aprons.first() else { return };
    let mid = (p.left + p.right) / 2.;
    let hall = building_hall(&b.course, st, aprons, mid - ROOM_HALF, mid + ROOM_HALF, f64::INFINITY);
    let (soffit, top) = (6.9, hall.y - 0.02);
    let slab = |u: f64, v: f64, l: f64, r: f64| {
        b.box_(Mat::CEMENT, (u + v) / 2., (l + r) / 2., (soffit + top) / 2., r - l, top - soffit, v - u, 0x777779);
    };
    // Under the edges of the storey around it.
    let (from, to, l, r) = (hall.a - 3., hall.z + 5., mid - 9., mid + 9.);
    slab(from, hall.well[0], l, r);
    slab(hall.well[1], to, l, r);
    let mut edge = l;
    for [p, q] in hall.holes() {
        slab(hall.well[0], hall.well[1], edge, p);
        edge = q;
    }
    slab(hall.well[0], hall.well[1], edge, r);
}

pub fn deck_station(b: &Batch, st: &Platform, aprons: &[Apron], a: f64, z: f64, lo: f64, hi: f64) {
    if under_jungang(&b.course, st) {
        for p in aprons {
            ceiling(b, st, p, a, z);
        }
        jungang_room(b, st, aprons);
        return;
    }
    // The deck at Wangsimni also covers the island of the Gyeongui-Jungang line.
    let (wide, near) = (st.stop.code == "K210", b.course.dir);
    let u = a - 5.;
    let v = z + 5.;
    let l = lo - if wide && near < 0. { 22. } else { 6. };
    let r = hi + if wide && near > 0. { 22. } else { 6. };
    let mid = (l + r) / 2.;
    let soffit = DECK_SOFFIT;
    // Somebody on foot goes up into the hall of the building. Its floor is
    // thinner than the deck around it and open above the stairs.
    let hall = building_hall(&b.course, st, aprons, lo, hi, f64::INFINITY);
    let slab = |u: f64, v: f64, l: f64, r: f64, top: f64| {
        if v - u > 0.01 && r - l > 0.01 {
            b.sweep(Mat::CEMENT, u, v, &[P(l, top), P(l, soffit), P(r, soffit), P(r, top), P(l, top)], 0x57585a, 3., 8.);
            for d in [u + 0.01, v - 0.01] {
                b.box_(Mat::CEMENT, d, (l + r) / 2., (soffit + top) / 2., r - l, top - soffit, 0.02, 0x57585a);
            }
        }
    };
    let (from, to) = (hall.a - 0.4, hall.z + 2.1);
    let (west, east) = (hall.left - 0.25, hall.right + 0.25);
    let (deck, floor) = (soffit + 0.9, hall.y - 0.02);
    slab(u, from, l, r, deck);
    slab(to, v, l, r, deck);
    slab(from, to, l, west, deck);
    slab(from, to, east, r, deck);
    slab(from, hall.well[0], west, east, floor);
    slab(hall.well[1], to, west, east, floor);
    let strips = |l: f64, r: f64| {
        let mut from = l;
        let mut list = vec![];
        for [p, q] in hall.holes() {
            list.push([from, p]);
            from = q;
        }
        list.push([from, r]);
        list
    };
    for [p, q] in strips(west, east) {
        slab(hall.well[0], hall.well[1], p, q, floor);
    }
    let n = js::round((v - u) / 8.4);
    let pitch = (v - u) / n;
    for i in js::range_to(0., n) {
        let d = u + i * pitch;
        // The girders stop at the openings, and where heads come up to them.
        let open = d > hall.well[0] - 1.2 && d < hall.well[1] + 0.4;
        for [p, q] in if open { strips(l, r) } else { vec![[l, r]] } {
            b.box_(Mat::CEMENT, d, (p + q) / 2., soffit - 0.24, q - p, 0.48, 0.7, 0x646567);
        }
        // The outer row stands between this platform's roads and the yard.
        let outer = wide.then(|| if near > 0. { hi + 18.2 } else { lo - 18.2 });
        for x in [lo - 0.12, hi + 0.12].into_iter().chain(outer) {
            b.box_(Mat::COLUMN, d, x, (soffit - 1.4) / 2., 0.5, soffit + 1.4, 0.8, 0x7d7c79);
        }
    }
    for s in [-1., 1.] {
        let x = if s < 0. { l } else { r };
        let skirt = [P(x, soffit - 0.7), P(x, soffit + 4.5), P(x - s * 0.3, soffit + 4.5), P(x - s * 0.3, soffit - 0.7)];
        b.sweep(Mat::BASE, u, v, &skirt, 0x9a9c9d, 2.2, 8.);
    }
    for d in [u, v] {
        b.box_(Mat::BASE, d, mid, soffit + 1.9, r - l, 5.2, 0.3, 0x9a9c9d);
    }
    b.sweep(Mat::BASE, u, v, &[P(l, soffit + 4.4), P(r, soffit + 4.4)], 0x858789, 3., 8.);
    for p in aprons {
        ceiling(b, st, p, a, z);
    }
    if wide {
        neighbour(b, if near > 0. { hi - 2.36 } else { lo + 2.36 }, near, a, z);
    }
}

/// OSM 848399340/1: the two roads of the Gyeongui-Jungang line lie 5.8 and
/// 18.4 m from the nearer Bundang road, with one island between them. Both
/// lines have screens and the same ribbed ceiling, photographed in 2026.
fn neighbour(b: &Batch, x: f64, s: f64, a: f64, z: f64) {
    let at = |q: f64| x + s * q;
    let f = b.course.line.train.floor - 0.026;
    let (p, q) = (5.8, 18.4);
    let mid = at((p + q) / 2.);
    let w = q - p - 2. * 1.65;
    for road in [at(p), at(q)] {
        let bed = [P(road - 1.9, -0.62), P(road - 1.35, -0.2), P(road + 1.35, -0.2), P(road + 1.9, -0.62)];
        b.sweep(Mat::STONE, a - 5., z + 5., &bed, 0xa39b90, 1.7, 3.2);
        for d in js::upto(a - 4.7, z + 5., 0.62) {
            b.box_(Mat::CEMENT, d, road, -0.21, 2.5, 0.15, 0.25, 0xa9a69f);
        }
        for k in [-1., 1.] {
            let rail = road + k * 0.7175;
            let head = [P(rail - 0.036, -0.14), P(rail - 0.036, 0.), P(rail + 0.036, 0.), P(rail + 0.036, -0.14)];
            b.sweep(Mat::STEEL, a - 5., z + 5., &head, 0x8d8580, 1., 3.2);
        }
    }
    let l = mid - w / 2.;
    let r = mid + w / 2.;
    b.sweep(Mat::CEMENT, a, z, &[P(l, -0.6), P(l, f - 0.02), P(r, f - 0.02), P(r, -0.6)], 0xa3a3a1, 2., 3.2);
    b.sweep(Mat::GRANITE, a, z, &[P(l, f), P(r, f)], 0xd9d6cf, 2.4, 3.2);
    for (edge, k) in [(l, 1.), (r, -1.)] {
        let g = edge + k * 0.2;
        let head = [P(g - 0.12, f + 2.3), P(g - 0.12, f + 2.92), P(g + 0.12, f + 2.92), P(g + 0.12, f + 2.3), P(g - 0.12, f + 2.3)];
        b.sweep(Mat::BASE, a, z, &head, 0xc9cbcb, 1., 3.2);
        b.sweep(Mat::PAINT, a, z, &[P(g - 0.13, f + 2.36), P(g - 0.13, f + 2.44)], 0x4fa58c, 1., 3.2);
        b.sweep(Mat::PAINT, a, z, &[P(g + 0.13, f + 2.44), P(g + 0.13, f + 2.36)], 0x4fa58c, 1., 3.2);
        b.sweep(Mat::GLASS, a, z, &[P(g, f + 0.1), P(g, f + 2.3)], 0x91a9ac, 1., 3.2);
        b.sweep(Mat::RIBS, a, z, &[P(edge + k * 1.5, f + 0.0105), P(edge + k * 1.8, f + 0.0105)], 0xeec546, 0.29, 3.2);
        for d in js::upto(a + 0.2, z, 2.5) {
            b.box_(Mat::STEEL, d, g, f + 1.16, 0.17, 2.3, 0.16, 0xc8c9c8);
        }
    }
    b.sweep(Mat::BASE, a, z, &[P(l, ROOF), P(r, ROOF)], 0x575a5a, 1.6, 3.2);
    for i in (0..=6).map(f64::from) {
        let rib = [P(l + 0.2 + i * (w - 0.4) / 6., ROOF - 0.07), P(l + 0.5 + i * (w - 0.4) / 6. - 0.3 * (i / 6.), ROOF - 0.07)];
        b.sweep(Mat::BASE, a, z, &rib, 0xa6aaa8, 1., 3.2);
    }
    for o in [-1., 1.] {
        let tube = [P(mid + o * 2.7 - 0.07, ROOF - 0.12), P(mid + o * 2.7 + 0.07, ROOF - 0.12)];
        b.sweep(Mat::LAMP, a + 3., z - 3., &tube, 0xe5e7df, 1., 3.2);
    }
    for d in js::upto(a + 7., z - 3., 9.) {
        b.box_(Mat::BASE, d, mid, (ROOF + f) / 2., 1.06, ROOF - f, 1.26, 0xb9c0c1);
    }
}

/// Wangsimni has wide pale ribs with grey coffers. The Cheongnyangni panels are
/// plain, with narrow joints and square lights.
fn ceiling(b: &Batch, st: &Platform, p: &Apron, a: f64, z: f64) {
    let access = platform_access(&b.course, st);
    let lattice = st.stop.code == "K210";
    let tone = station_survey(&b.course.line.code, &st.stop.code);
    let mid = (p.left + p.right) / 2.;
    let n = js::round((p.right - p.left) / if lattice { 1.5 } else { 1.2 });
    let w = (p.right - p.left) / n;
    let color: Shade = if lattice { tint(tone.beam.unwrap_or(0xcfcabc), 1.5).into() } else { 0x8c8a86.into() };
    let width = if lattice { 0.42 } else { 0.025 };
    let drop = if lattice { 0.07 } else { 0.012 };
    for i in js::range_to(0., n) {
        let x = p.left + i * w;
        let run = |u: f64, v: f64| {
            let rib = [P(x - width / 2., ROOF), P(x - width / 2., ROOF - drop), P(x + width / 2., ROOF - drop), P(x + width / 2., ROOF)];
            b.sweep(Mat::BASE, u, v, &rib, color, 1.4, 3.2);
        };
        if js::abs(x - mid) > 1.45 {
            run(a, z);
        } else {
            run(a, access - 6.1);
            run(access + 6.1, z);
        }
    }
    let step = if lattice { 1.5 } else { 1.2 };
    for d in js::upto(a + step / 2., z, step) {
        if js::abs(d - access) < 6.4 {
            for s in [-1., 1.] {
                let x = mid + s * ((p.right - p.left) / 4. + 0.72);
                b.box_(Mat::BASE, d, x, ROOF - drop / 2., (p.right - p.left) / 2. - 1.44, drop, width, color);
            }
        } else {
            b.box_(Mat::BASE, d, mid, ROOF - drop / 2., p.right - p.left, drop, width, color);
        }
    }
}

//! src/scene/gyeonggang.ts
use crate::course::{Course, Platform};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::ballast::ballast;
use crate::scene::concourse::station_hall;
use crate::scene::geometry::*;
use crate::scene::gyeongwon_station::gwe_parked;
use crate::scene::open_concrete;
use crate::scene::open_station::Apron;
use crate::scene::platform_access::{Room, apron_holes, around_wells};
use crate::scene::platform_details::platform_details;
use crate::scene::road_models::RoadVehicle;
use crate::scene::seoul_facades::tree;
use crate::scene::signs::Signs;
use crate::scene::stations::forecourt::gate_board;
use crate::scene::stations::gonjiam::gonjiam_walls;
use crate::scene::stations::gyeonggang_fronts::{Openings, Plot, gwangju_hall, hall_paving, has_street_hall, samdong_hall, street_hall};
use crate::scene::stations::gyeonggang_canopy::{gull_room, gull_room_at, gull_waiting};
use crate::scene::stations::sindun::{sindun, sindun_station};
use crate::scene::turnout::{platform_access, platform_end};
use crate::scene::way::{gap_at, siding_at};

/// The room of the ticket hall, with its walls, floor and beams.
fn hall_room(c: &Course, st: &Platform) -> Option<Room> {
    let hall = station_hall(c, st)?;
    Some(Room {
        from: hall.a - 0.3,
        to: hall.z + 1.9,
        left: hall.left - 0.3,
        right: hall.right + 0.3,
        low: hall.y - 0.15,
        high: hall.y + 3.9,
    })
}
const PORCELAIN: u32 = 0xe2e0d4;
const METAL: u32 = 0xb3b8b6;
const TEAL: u32 = 0x548988;
const STEEL: u32 = 0x737d82;

// KORAIL y1SC3C0GhiI, 07:50, 12:34, 23:32, 34:05 and 50:44.
// OSM platform outlines 627904277/8, 627907299/300 and 628199134/7.
// Actual section is asymmetric along its length. The high roof covers
// the hall and the side canopies continue beyond it on the viaduct.
pub fn vault_length(name: &str) -> f64 {
    if name == "삼동" { 40. } else { if name == "경기광주" { 36. } else { 0. } }
}

pub fn hall_height(st: &Platform, d: f64) -> f64 {
    let half = vault_length(&st.stop.name);
    if half != 0. && (d - st.d).abs() < half { if st.stop.name == "삼동" { 7.8 } else { 9.08 } } else { 0. }
}

fn vault(b: &Batch, st: &Platform, mid: f64, r: f64) {
    let samdong = st.stop.name == "삼동";
    let half = vault_length(&st.stop.name);
    let a = st.d - half;
    let z = st.d + half;
    let peak = if samdong { 8.08 } else { 9.38 };
    let base = if samdong { 4.83 } else { 5.58 };
    let height = |x: f64| base + (peak - base) * (1. - js::pow(x / r, 2.));
    let n = 20.;
    for i in js::range(0., n) {
        let x = r * (2. * i / n - 1.);
        let q = x + r * 2. / n;
        let sun = if samdong { i == 9. || i == 10. } else { (i - 9.5).abs() < 5. };
        let u = mid + x;
        let v = mid + q;
        let h = height(x);
        let y = height(q);
        let top = [P(u, h), P(v, y)];
        let metal = if samdong { Mat::BASE } else { open_concrete::sheet(b, &top) };
        b.sweep(if sun { Mat::GLASS } else { metal }, a, z, &top, if sun { 0xc6e6ec } else if samdong { 0x7b615a } else { 0xb8bdbe }, 1., 3.2);
        // Brown sheets show from the platform only. The weather side is grey metal.
        if samdong && !sun {
            let top = [P(u, h + 0.05), P(v, y + 0.05)];
            b.sweep(open_concrete::sheet(b, &top), a, z, &top, 0xa9b0b2, 1., 3.2);
        }
        b.sweep(
            Mat::STEEL,
            a,
            z,
            &[P(u - 0.036, h + 0.03), P(u - 0.036, h - 0.143), P(u + 0.036, h - 0.143), P(u + 0.036, h + 0.03)],
            METAL,
            1.,
            3.2,
        );
        if i % 2. == 0. {
            b.sweep(Mat::BASE, a, z, &[P(u - 0.035, h - 0.33), P(u, h - 0.37), P(u + 0.035, h - 0.33)], 0x5e6a70, 1., 3.2);
        }
    }
    let bays = if samdong { 10. } else { 9. };
    for bay in js::range_to(0., bays) {
        let d = a + bay * (z - a) / bays;
        for i in js::range(0., n) {
            let x = r * (2. * i / n - 1.);
            let q = x + r * 2. / n;
            let h = height(x) - 0.2;
            let y = height(q) - 0.2;
            b.rod(Mat::PAINT, b.coord(d, mid + x, h), b.coord(d, mid + q, y), 0.13, METAL, 0.263);
            if samdong {
                continue;
            }
            b.rod(Mat::PAINT, b.coord(d, mid + x, h - 0.48), b.coord(d, mid + q, y - 0.48), 0.072, METAL, 0.);
            b.rod(
                Mat::STEEL,
                b.coord(d, mid + x, h - (if i % 2. != 0. { 0.48 } else { 0. })),
                b.coord(d, mid + q, y - (if i % 2. != 0. { 0. } else { 0.48 })),
                0.036,
                STEEL,
                0.,
            );
        }
        for s in [-1., 1.] {
            let x = mid + s * (r - 0.28);
            b.box_(Mat::PAINT, d, x, base / 2., 0.239, base, 0.225, PORCELAIN);
            if samdong {
                b.rod(Mat::PAINT, b.coord(d, x, 3.41), b.coord(d, x - s * 1.48, 5.45), 0.12, METAL, 0.209);
            }
        }
    }
    for x in [mid - r, mid + r] {
        b.sweep(Mat::GLASS, a, z, &[P(x, 1.13), P(x, base)], 0x76b1a9, 1., 3.2);
        for d in js::upto(a + 1.5, z, 1.5) {
            b.box_(Mat::STEEL, d, x, base / 2., 0.093, base, 0.069, METAL);
        }
        for h in [1.3, 2.4, 3.59, 4.76] {
            b.sweep(Mat::PAINT, a, z, &[P(x - 0.05, h), P(x + 0.05, h), P(x + 0.05, h + 0.067)], METAL, 1., 3.2);
        }
    }
}

// OSM hall outlines in metres relative to the eastbound stop, or
// relative to the middle of the shared island at Yeoju: distance, offset,
// length and width.
fn frontage(name: &str) -> Option<[f64; 4]> {
    Some(match name {
        "곤지암" => [-5., 0., 78., 43.],
        "이천" => [19., -33., 91., 18.],
        "부발" => [-21., 65., 92., 17.],
        "세종대왕릉" => [4., -32., 58., 16.],
        "여주" => [16.85, 37., 88., 17.],
        _ => return None,
    })
}

/// Plot of the hall, its middle across the line and its width.
fn hall_plot(c: &Course, st: &Platform) -> Option<(Plot, f64, f64)> {
    let name = &*st.stop.name;
    let [t, q, length, w] = frontage(name)?;
    let dir = c.dir;
    let x = dir * (q - (if dir < 0. { if name == "여주" { 14.5 } else { 4.3 } } else { 0. }));
    let s = if q < 0. { -dir } else { dir };
    Some((Plot { d: platform_access(c, st) + dir * t, front: x + s * w / 2., s, ground: -6.53, length }, x, w))
}
/// The pavement before a hall on the street, as `hall_paving` gives it.
pub fn street_paving(c: &Course, st: &Platform) -> Option<[f64; 4]> {
    let (plot, ..) = hall_plot(c, st).filter(|_| has_street_hall(&st.stop.code))?;
    Some(hall_paving(&plot))
}

fn forecourt(b: &Batch, st: &Platform, labels: &Signs, wells: &[[f64; 2]]) {
    let Some((plot, x, w)) = hall_plot(&b.course, st) else { return };
    let Plot { d, front, s, ground, length: l } = plot;
    let access = platform_access(&b.course, st);
    let room = hall_room(&b.course, st);
    if has_street_hall(&st.stop.code) {
        let open = Openings { wells, access, room: room.as_ref() };
        street_hall(b, &st.stop.code, plot, labels, open);
        // Covered access from the hall to the stairs under the railway.
        let gap = gap_at(&b.course, access);
        let end = x - s * w / 2.;
        around_wells(b, wells, access, Mat::CEMENT, access, (end + gap / 2.) / 2., -3.71, (end - gap / 2.).abs(), 5.44, 9.09, 0xb8bdb6, room.as_ref());
        for k in [-1., 1.] {
            around_wells(b, wells, access, Mat::STEEL, access + k * 4.59, (end + gap / 2.) / 2., -3.6, (end - gap / 2.).abs(), 2.97, 0.18, TEAL, room.as_ref());
        }
        return;
    }
    // The hall of Gonjiam is below the tracks.
    let (wall, trim, top) = (0xd5cfac, 0xe3c738, -0.84);
    let h = top - ground;
    around_wells(b, wells, access, Mat::BASE, d, x, ground + h / 2., w, h, l, wall, room.as_ref());
    around_wells(b, wells, access, Mat::BASE, d, x, top - 0.115, w + 0.7, 0.29, l + 0.86, PORCELAIN, room.as_ref());
    let bays = js::round(l / 2.);
    let pitch = l / bays;
    for k in [-1., 1.] {
        let edge = x + k * w / 2.;
        b.box_(Mat::STEEL, d, edge, ground + h * 0.466, 0.135, h * 0.69, l * 0.957, 0x466569);
        for i in js::range(0., bays) {
            let at = d + pitch * (i - (bays - 1.) / 2.);
            b.box_(Mat::BASE, at, edge + k * 0.1, ground + h * 0.458, 0.102, h * 0.71, 0.086, PORCELAIN);
            if i % 6. == 0. {
                b.box_(Mat::BASE, at, edge + k * 0.24, ground + h / 2., 0.419, h, 0.49, wall);
            }
        }
        for y in [0.26, 0.56, 0.8] {
            b.box_(Mat::PAINT, d, edge + k * 0.123, ground + h * y, 0.136, 0.101, l * 0.968, METAL);
        }
        b.box_(Mat::PAINT, d, edge + k * 0.67, top - 0.323, 1.64, 0.474, l * 0.83, trim);
        b.box_(Mat::STEEL, d, edge + k * 0.17, ground + 3.09, 0.32, 0.152, l, METAL);
    }
    gonjiam_walls(b, st, labels.exterior);
    // Thick pale yellow columns with white joints beside the doors (19774).
    for i in js::range_to(-2., 2.) {
        b.pole(Mat::PAINT, d + i * 7., front + s * 2.6, -3.87, 0.95, 5.31, 0xcfcf73);
        for y in js::upto(-5.3, -1.6, 1.2) {
            b.pole(Mat::BASE, d + i * 7., front + s * 2.6, y, 0.96, 0.05, 0xe8e8d8);
        }
    }
    gate_board(b, labels.entrance, d, front + s * 3.7, -2.35, 6.4, s);
    b.box_(Mat::BASE, d, front + s * 2.23, -1.46, 4.85, 0.22, 37.16, STEEL);
}

// Close the widening gap between the separate rail decks at the throat.
// Width follows the running rails through the taper, including in reverse.
fn station_deck(b: &Batch, st: &Platform, wells: &[[f64; 2]]) {
    let c = &b.course;
    let center = |d: f64| gap_at(c, d) / 2.;
    let width = |d: f64| center(d) - siding_at(c, d) + 0.46;
    let a = platform_end(c, st, -1.) - 137.;
    let z = platform_end(c, st, 1.) + 137.;
    let r = width(st.d);
    let steps = platform_access(c, st);
    for (u, v) in [(a, steps - 7.), (steps + 7., z)] {
        b.sweep_with(
            Mat::CEMENT,
            u,
            v,
            &[P(-1., -1.38), P(-1., -0.527), P(1., -0.527), P(1., -1.38)],
            0x8b877e,
            2.,
            1.7,
            Sweep { shift: Some(&center), stretch: Some(&width), ..Sweep::default() },
        );
        b.sweep_with(
            ballast(&b.kit),
            u,
            v,
            &[P(-r, -0.484), P(-r / 2., -0.459), P(0., -0.448), P(r / 2., -0.459), P(r, -0.484)],
            0xc7bfb3,
            1.66,
            1.55,
            Sweep { shift: Some(&center), stretch: Some(&|d| width(d) / r), ..Sweep::default() },
        );
    }
    // The steps pass through the deck. The gap is constant along them.
    let middle = center(steps);
    let half = width(steps);
    let mut from = middle - half;
    for &[p, q] in wells.iter().chain([&[middle + half, middle + half]]) {
        if p > from + 0.01 {
            b.sweep(Mat::CEMENT, steps - 7., steps + 7., &[P(from, -1.38), P(from, -0.527), P(p, -0.527), P(p, -1.38)], 0x8b877e, 2., 1.7);
            b.sweep(ballast(&b.kit), steps - 7., steps + 7., &[P(from, -0.484), P((from + p) / 2., -0.452), P(p, -0.484)], 0xc7bfb3, 1.66, 1.55);
        }
        from = q;
    }
    for k in [-1., 1.] {
        let lo = platform_end(c, st, k);
        let hi = lo + k * (if st.siding.is_some() { 53. } else { 37. });
        let u = js::min(lo, hi);
        let v = js::max(lo, hi);
        let lanes: &[f64] = if st.siding.is_some() { &[-1., 1.] } else { &[0.] };
        for &s in lanes {
            let axis = |d: f64| center(d) + s * (center(d) - siding_at(c, d) / 2.);
            b.sweep_with(
                Mat::CEMENT,
                u,
                v,
                &[P(-0.368, -0.501), P(-0.368, -0.345), P(0.368, -0.345), P(0.368, -0.501)],
                0xaaa8a0,
                1.21,
                1.,
                Sweep { shift: Some(&axis), ..Sweep::default() },
            );
            for d in js::upto(u + 1.24, v, 1.24) {
                b.box_(Mat::BASE, d, axis(d), -0.344, 0.726, 0.006, 0.026, 0x777572);
            }
            let d = lo + k * 3.24;
            let x = axis(d) + 0.96;
            b.box_(Mat::CEMENT, d, x, -0.293, 0.83, 0.42, 1.25, 0x929087);
            b.box_(Mat::STEEL, d, x, 0.44, 0.691, 1.054, 1.083, 0xb8beb9);
            b.box_(Mat::PAINT, d, x, 0.985, 0.764, 0.053, 1.15, METAL);
            for j in js::range(0., 5.) {
                b.box_(Mat::BASE, d + k * 0.546, x, 0.56 + j * 0.053, 0.513, 0.024, 0.023, STEEL);
            }
        }
    }
    // Centre a full bay over the passage rather than putting a pier in it.
    let access = platform_access(c, st);
    let pitch = 21.53;
    for k in [-1., 1.] {
        let mut d = access + k * pitch / 2.;
        while d > a + 1. && d < z - 1. {
            let w = width(d);
            b.box_(Mat::CEMENT, d, center(d), -1.61, 2. * w, 0.56, 1.24, 0x8c8d86);
            let offsets: &[f64] = if w > 5. { &[-0.6, 0.6] } else { &[0.] };
            for off in offsets {
                b.pole(Mat::CEMENT, d, center(d) + w * off, -4.43, 0.74, 6.32, 0xb4b7ae);
            }
            d += k * pitch;
        }
    }
}

// Pier caps transfer the outer halves of the platforms to the same
// columns as the railway. The open area between is used for parking.
/// Top of the slabs under the raised stations, from the rail.
pub const UNDER: f64 = -6.31;
fn undercroft(b: &Batch, st: &Platform, mid: f64, r: f64, a: f64, z: f64) {
    let elevated = st.stop.name == "삼동" || st.stop.name == "경기광주";
    let seed = random(st.i as f64 + 332.);
    let dir = b.course.dir;
    let wide = if st.stop.name == "삼동" { 13.4 } else { 17.2 };
    let ground = UNDER;
    let marks = 0xded8c9;
    b.sweep(Mat::CEMENT, a, z, &[P(mid - r, ground - 0.13), P(mid + r, ground - 0.13)], 0x6a6c6c, 2.5, 3.2);
    for t in [-64., -46., -28., -10., 10., 28., 46., 64.] {
        let d = st.d + t;
        if elevated && t.abs() < 38. {
            continue;
        }
        b.box_(Mat::CEMENT, d, mid, -1.67, 2. * r - 0.34, 1.04, 2.06, 0xabab9f);
        for s in [-1., 1.] {
            let q = mid + s * (r - 2.17);
            b.pole(Mat::CEMENT, d, q, -4.48, 0.77, 5.36, 0xb5b4a9);
            b.pole(Mat::CEMENT, d, q, -2.27, 0.92, 0.85, 0xb5b4a9);
            b.pole(Mat::CEMENT, d, q, ground + 0.23, 0.87, 0.67, 0x6d736f);
        }
    }
    if !elevated {
        return;
    }
    let paint = [0xe5e7df, 0x313338, 0x202c39, 0xd7d9d7, 0x8d9094, 0xeceae0, 0x726e68, 0x2e333d];
    let vehicle = |d: f64, x: f64, yaw: f64, y: f64| {
        if !b.kit.has(mat("Seoul road vehicles")) {
            return;
        }
        let kind = if seed.next() < 0.34 { RoadVehicle::Suv } else { RoadVehicle::Sedan };
        let color = paint[(seed.next() * paint.len() as f64).floor() as usize];
        gwe_parked(b, d, x, y + 0.012, yaw, kind, color);
    };
    for s in [-1., 1.] {
        let q = |v: f64| mid + s * (r + v);
        let entrance = s == dir;
        b.box_(Mat::CEMENT, st.d, q(wide * 0.5), ground - 0.269, wide, 0.53, 78., 0xbcb8b0);
        for i in js::through(-39., 39., 3.) {
            b.box_(Mat::PAINT, st.d + i, q(wide * 0.5), ground, wide, 0.011, 0.027, 0x827f79);
        }
        b.box_(Mat::CEMENT, st.d, q(wide), ground - 0.118, 0.28, 0.34, 78., 0xd4cfba);
        if entrance {
            b.box_(Mat::BASE, st.d, q(wide + 3.49), ground - 0.31, 6.82, 0.439, 137.5, 0x595959);
            for j in js::range_to(-8., 8.) {
                b.box_(Mat::PAINT, st.d + j * 7.58, q(wide + 3.47), ground - 0.083, 0.11, 0.019, 3.65, marks);
            }
            for j in js::range_to(-5., 5.) {
                b.box_(Mat::PAINT, st.d + 7. * dir + j * 0.66, q(wide + 3.53), ground - 0.073, 6.32, 0.021, 0.357, marks);
            }
            for d in [-31., -18., 24., 32.] {
                if seed.next() > 0.3 {
                    vehicle(st.d + d, q(wide + 1.48), if s < 0. { 0. } else { PI }, ground - 0.09);
                }
            }
            for k in [-1., 1.] {
                b.box_(Mat::BASE, st.d + k * 65.4, q((wide + 6.72) * 0.5), ground - 0.329, wide + 6.79, 0.44, 6.56, 0x595959);
            }
        }
        if b.kit.has(mat("Seoul foliage")) {
            for t in [-35., -25., -15., 17., 27., 36.] {
                let d = st.d + dir * t;
                let x = q(wide - 2.65);
                b.box_(Mat::BASE, d, x, ground + 0.06, 2.39, 0.138, 2.76, 0x5e7250);
                let p = b.coord(d, x, ground);
                tree(b, p.x, p.y, p.z, 3.57 + seed.next() * 1.81, &seed, 3.1, false);
            }
        }
        for k in [-1., 1.] {
            b.box_(Mat::BASE, st.d + k * 55.46, q(-1.51), ground - 0.218, 18.98, 0.44, 30.81, 0x696c6c);
            b.box_(Mat::PAINT, st.d + k * 55.46, q(1.27), ground + 0.01, 0.112, 0.016, 28.35, marks);
            for i in js::range_to(0., 11.) {
                let d = st.d + k * (41.3 + i * 2.57);
                b.box_(Mat::PAINT, d, q(4.), ground + 0.012, 5.31, 0.019, 0.102, marks);
                if i < 11. && seed.next() > 0.31 {
                    vehicle(d + k * 1.28, q(3.98), s * HALF, ground);
                }
            }
        }
    }
}

pub fn gyeonggang_station(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, a: f64, z: f64, f: f64) {
    let wells = &*apron_holes(aprons);
    let cut = sindun(&b.course, st);
    if cut {
        sindun_station(b, st, aprons, labels, a, z, f);
    } else {
        forecourt(b, st, labels, wells);
    }
    if st.siding.as_deref() == Some("inner") || st.side > 0. {
        station_deck(b, st, wells);
    }
    let mid = gap_at(&b.course, st.d) / 2.;
    let name = &*st.stop.name;
    let r = js::max_of(aprons.iter().map(|p| p.right)) - mid + 0.28;
    let samdong = name == "삼동";
    let gwangju = name == "경기광주";
    if st.siding.is_none() && st.side < 0. && !cut {
        undercroft(b, st, mid, r, a, z);
    }
    if samdong || gwangju {
        vault(b, st, mid, r);
        let room = hall_room(&b.course, st);
        let open = Openings { wells, access: platform_access(&b.course, st), room: room.as_ref() };
        if samdong {
            samdong_hall(b, st, mid, r, labels, open);
        } else {
            gwangju_hall(b, st, mid, r, labels, open);
        }
    }
    for &Apron { left, right, fence } in aprons {
        let center = (left + right) / 2.;
        if samdong {
            let bays = ((z - a) / 7.3).ceil();
            for i in js::range(0., bays) {
                let d = a + (i + 0.5) * (z - a) / bays;
                if (d - st.d).abs() > 40. {
                    continue;
                }
                for s in [-1., 1.] {
                    let x = center + s * 1.67;
                    let h = 7.94 - 3.25 * js::pow((x - mid) / r, 2.);
                    b.box_(Mat::STEEL, d, x, (h + 5.07) / 2., 0.07, h - 5.07, 0.081, STEEL);
                }
            }
        }
        for k in [-1., 1.] {
            let x = center + k * ((right - left) * 0.5 - 0.86);
            b.sweep(
                Mat::CEMENT,
                a,
                z,
                &[P(x - 0.32, -1.34), P(x - 0.24, -1.97), P(x + 0.24, -1.97), P(x + 0.32, -1.34)],
                0xa6a49a,
                1.7,
                3.2,
            );
        }
        // Between a main track and its loop, fence does not tell the platforms apart.
        let by_fence = if st.siding.as_deref() == Some("inner") { 0. } else { fence };
        let side = js::or(js::or(by_fence, js::sign(center - mid)), 1.);
        for s in [-1., 1.] {
            let t = platform_access(&b.course, st) + s * 13.1;
            let sign_x = center - side * (if fence != 0. { 0.33 } else { 2.1 });
            b.box_(Mat::PAINT, t, sign_x, f + 2.76, 2.73, 0.536, 0.11, 0x1e3964);
            for k in [-1., 1.] {
                let other = side == 1. && st.side < 0.;
                let plate = labels.wayfinding.map_or(labels.platform, |w| w[(if other { 2 } else { 0 }) + usize::from(side * k > 0.)]);
                b.face(plate, t + k * 0.061, sign_x, f + 2.76, 2.68, 0.502, if k < 0. { 0. } else { PI }, 0xffffff, 0.);
                b.box_(Mat::STEEL, t, sign_x + k * 0.93, f + 3.31, 0.045, 1.15, 0.04, STEEL);
            }
        }
        let room = gull_room(&b.course, st);
        if fence == 0. {
            if let Some(room) = room {
                gull_waiting(b, gull_room_at(&b.course, st), center, f, 0., room, 2.5, 7.2);
            }
            continue;
        }
        let edge = if fence < 0. { left } else { right };
        if samdong || gwangju {
            for s in [-1., 1.] {
                let d = if s > 0. { z } else { a };
                let end = st.d + s * vault_length(name);
                let u = js::min(d, end);
                let v = js::max(d, end);
                b.sweep(Mat::GLASS, u, v, &[P(edge, 1.25), P(edge, 5.07)], 0x8fc3bf, 1., 3.2);
                for h in [1.67, 2.86, 4.03, 4.99] {
                    b.sweep(Mat::STEEL, u, v, &[P(edge - 0.042, h), P(edge + 0.042, h), P(edge + 0.042, h + 0.065)], METAL, 1., 3.2);
                }
                for t in js::through(u, v, 1.71) {
                    b.box_(Mat::STEEL, t, edge, 3.12, 0.111, 3.91, 0.083, METAL);
                }
                b.box_(Mat::GLASS, d, center, 3.13, right - left, 3.79, 0.082, 0xafcbc1);
                for i in js::range_to(0., 4.) {
                    b.box_(Mat::STEEL, d, left + i * (right - left) / 4., 3.06, 0.099, 3.95, 0.102, METAL);
                }
            }
        }
        // Trains run past a glazed waiting room and platform lift. The facing
        // side of the lift has a pair of steel doors under the call panel.
        let d = st.d + b.course.dir * (if samdong { -20. } else { 19. });
        let x = center + fence * if room.is_none() { 0.77 } else { 1.6 };
        // Clear green glass, but frosted at Icheon. Sejong has a green frame.
        let kh = b.course.line.code == "Kh";
        let frost = (!kh || st.stop.code == "K417").then_some(if room.is_none() { 0x8fc0ae } else { 0xb5d3cc });
        let (front, frame) = if kh && st.stop.code == "K419" { (0xc98a83, 0x4f9a80) } else { (PORCELAIN, METAL) };
        lift_shaft(b, d, x, fence, frost, front, frame);
        b.box_(Mat::STEEL, d, x - fence * 1.19, 2.36, 0.096, 2.37, 1.56, 0x929897);
        b.box_(Mat::RUBBER, d, x - fence * 1.25, 2.36, 0.03, 2.37, 0.024, 0x26292b);
        b.box_(Mat::RUBBER, d + 1.08, x - fence * 1.21, 2.34, 0.11, 0.31, 0.149, 0x333739);
        if !gwangju {
            b.box_(Mat::BASE, d, x - fence * 1.21, 3.864, 0.046, 0.115, 3.22, 0x639e90);
        }
        // Four dark slabs lie in front of the lift at Gyeonggi Gwangju
        // (photograph 19697). Only one platform is photographed.
        if gwangju {
            for i in 0..4 {
                b.box_(Mat::GRANITE, d - js::sign(d - st.d) * 3.8, center + (i as f64 - 1.5) * 0.95, f + 0.004, 0.3, 0.016, 1.9, 0x5e5f61);
            }
        }
        if let Some(room) = room {
            gull_waiting(b, gull_room_at(&b.course, st), center + fence * 1.55, f, -fence, room, 2.3, 5.6);
            continue;
        }
        let q = st.d + b.course.dir * (if samdong { 19. } else { -20. });
        let panel = if samdong { platform_details(&b.course.line.code, &st.stop.code, -fence * b.course.dir).tile } else { None };
        if gwangju {
            // Plain grey fascia on square corner posts (photographs 23647 and 37304).
            b.box_(Mat::PAINT, q, x, 3.92, 2.62, 0.76, 5.4, 0x9ba5aa);
            for s in [-1., 1.] {
                for k in [-1., 1.] {
                    b.box_(Mat::PAINT, q + s * 2.56, x + k * 1.17, 2.34, 0.24, 2.4, 0.24, 0x9ba5aa);
                }
            }
        } else {
            b.box_(Mat::BASE, q, x, 4.12, 2.58, 0.23, 5.36, panel.unwrap_or(PORCELAIN));
        }
        if let Some(panel) = panel {
            let front = x - fence * 1.172;
            b.box_(Mat::PAINT, q, front, 3.902, 0.082, 0.16, 5.16, 0x678f7d);
            for k in [-1., 1.] {
                let at = q + 1.69 * k;
                b.box_(Mat::BASE, q + 2.49 * k, x, 3.89, 2.46, 0.23, 0.145, panel);
                b.box_(Mat::PAINT, q + 2.49 * k, x, 3.729, 2.39, 0.11, 0.123, 0x678f7d);
                for u in [0.84, 2.48] {
                    b.box_(Mat::BASE, q + k * u, front, 2.535, 0.152, 2.817, 0.108, panel);
                    b.pole(Mat::STEEL, q + k * u, front - fence * 0.24, 1.314, 0.034, 0.385, METAL);
                }
                b.box_(Mat::STEEL, at, front - fence * 0.24, 1.5, 0.063, 0.063, 1.7, METAL);
            }
            for i in -2..=2 {
                b.box_(Mat::STEEL, q + i as f64, front - fence * 0.122, 4.12, 0.018, 0.228, 0.011, 0x8f918a);
            }
        }
        b.box_(Mat::GLASS, q, x + fence * 1.18, 2.59, 0.051, 2.87, 5.11, 0x8eb7b0);
        for s in [-1., 1.] {
            b.box_(Mat::GLASS, q + 2.51 * s, x, 2.59, 2.39, 2.87, 0.045, 0x78afa6);
            b.box_(Mat::GLASS, q + 1.66 * s, x - fence * 1.14, 2.59, 0.054, 2.87, 1.71, 0x79aea6);
            for k in [-1., 1.] {
                b.box_(Mat::STEEL, q + s * 2.52, x + k * 1.18, 2.59, 0.07, 2.87, 0.084, METAL);
            }
        }
        for h in [1.21, 1.37, 3.95] {
            b.box_(Mat::STEEL, q, x + fence * 1.18, h, 0.084, 0.067, 5.08, METAL);
        }
    }
}

/// Lift tower of clear or frosted green glass in a steel frame. The panelled front
/// faces the nearer platform edge (photographs 677, 19697 and 19796).
fn lift_shaft(b: &Batch, d: f64, x: f64, fence: f64, frost: Option<u32>, front: u32, frame: u32) {
    let (w, l, lo, hi) = (2.37, 3.32, 1.12, 4.66);
    let face = x - fence * w / 2.;
    let mid = (lo + hi) / 2.;
    b.box_(Mat::BASE, d, x, lo + 0.09, w, 0.18, l, 0x55595b);
    let (key, glass) = frost.map_or((Mat::GLASS, 0x5f9a88), |c| (Mat::BASE, c));
    b.box_(Mat::BASE, d, x, hi - 0.2, w, 0.4, l, PORCELAIN);
    b.box_(Mat::BASE, d, face + fence * 0.06, mid, 0.12, hi - lo - 0.1, l - 0.1, front);
    for k in [-1., 1.] {
        for e in [-1., 1.] {
            b.box_(Mat::STEEL, d + k * (l / 2. - 0.06), x + e * (w / 2. - 0.06), mid, 0.12, hi - lo, 0.12, frame);
        }
        b.box_(key, d + k * (l / 2. - 0.04), x, 2.79, w - 0.24, 2.98, 0.04, glass);
        b.box_(Mat::STEEL, d + k * (l / 2. - 0.02), x, 2.75, w - 0.2, 0.06, 0.05, frame);
    }
    let back = x + fence * (w / 2. - 0.04);
    b.box_(key, d, back, 2.79, 0.04, 2.98, l - 0.24, glass);
    b.box_(Mat::STEEL, d, back + fence * 0.02, 2.75, 0.05, 0.06, l - 0.2, frame);
    b.box_(Mat::STEEL, d, back + fence * 0.02, 2.79, 0.05, 2.98, 0.06, frame);
}

/// Samdong: a thick bowed arm springing from the round column to the roof.
pub fn samdong_arm(b: &Batch, d: f64, x: f64, h: f64, side: f64, reach: f64, color: u32) {
    let at = |t: f64| [x + side * (0.2 + (reach - 0.2) * (1. - js::cos(t * HALF))), h - 1.75 + 1.62 * js::sin(t * HALF)];
    for i in js::range(0., 5.) {
        let [u, p] = at(i / 5.);
        let [v, q] = at((i + 1.) / 5.);
        b.rod(Mat::PAINT, b.coord(d, u, p), b.coord(d, v, q), 0.1, color, 0.2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};
    use crate::scene::guro_yard::fixture::{KIT, drawn, labels};
    use crate::scene::gyeongwon_yard::fixture::{course, floor, sides};

    #[test]
    fn same_as_web() {
        check("scene/gyeonggang", |_, input| {
            let c = course(input);
            let hall = |st: &Platform| {
                // Odd stations get one island between the tracks, without a fence.
                // Sindundoyechon needs its two side platforms.
                let gap = gap_at(&c, st.d);
                let island = [Apron { left: st.edge, right: gap - st.edge, fence: 0. }];
                let sides = sides(&c, st);
                let aprons = if st.index % 2 == 1 && st.stop.code != "K416" { &island[..] } else { &sides[..] };
                drawn(&c, |b| gyeonggang_station(b, st, aprons, &labels(&KIT), st.d - st.half, st.d + st.half, floor(&c)))
            };
            Value::object([
                (
                    "height",
                    c.stations.iter().map(|s| [-41., -37., 0., 35.9, 36.].map(|t| hall_height(s, s.d + t))).collect::<Vec<_>>().into(),
                ),
                ("halls", c.stations.iter().filter(|s| s.outside).map(hall).collect::<Vec<_>>().into()),
            ])
        });
    }
}

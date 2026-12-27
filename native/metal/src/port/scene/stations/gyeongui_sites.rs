//! What sets the ticket halls of the Gyeongui Line west of Yongsan apart.
//!
//! The plan is the shared one of concourse.rs, the finish that of rail_halls.rs
//! and concourse.json. This adds the things that stand in nearly all of these
//! halls (a steel machine that tops up cards beside the gates, a tactile plan
//! by the way out, wooden benches under the windows, ticket machines set into a
//! coloured casing) and the few that belong to one station. Colours and kinds of things
//! are read off the photographs named at each piece. Where a piece stands and
//! how large it is are estimates. Prints are our own.
use super::arex_parts::skylight;
use super::hall_fittings::print;
use super::line2_halls::Upper;
use super::rail_halls::rail_hall;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, rect, write};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{BOSS_PITCH, CEILING_BOSS, TACTILE_TINT, Wall};

fn ours(line: &str) -> bool {
    !WEB_LOOK && matches!(line, "Kc" | "KcS")
}
/// A strip along both walls: its middle, its width and its colour.
type Band = (f64, f64, u32);
/// Whether half a width round a place is free on the left (0) or right (1) wall.
type Free<'a> = &'a dyn Fn(f64, f64, usize) -> bool;
#[derive(Clone, Copy, Default)]
struct Look {
    /// Boards round the ticket machines.
    casing: Option<u32>,
    band: Option<Band>,
    /// Slanting white struts of the steel frame stand before the windows.
    braced: bool,
    /// A lending machine for books takes the place of the bench on the left.
    books: bool,
}
fn look(id: &str) -> Option<Look> {
    let plain = Look::default();
    Some(match id {
        // Yellow boards, also round the nursery (36940).
        "K335" => Look { casing: Some(0xdcbd76), ..plain },
        // A rose belt on pale stone (32940, 40398, 34083); yellow boards (40395, 19381).
        "K331" => Look { casing: Some(0xdfbe6c), band: Some((1.3, 0.18, 0xc9a797)), ..plain },
        // Orange-brown boards (40403) and struts behind the glass (32945).
        "K330" => Look { casing: Some(0xb87f42), braced: true, ..plain },
        // 40794, 40796.
        "K328" => Look { casing: Some(0xd9ac3d), ..plain },
        // 36804; the lending machine is on 36806.
        "K324" => Look { casing: Some(0xd8b35c), books: true, ..plain },
        // Yellow boards beside white ones (36814), a great strut (34821).
        "K325" => Look { casing: Some(0xe0ba6a), braced: true, ..plain },
        // 36819.
        "K326" => Look { books: true, ..plain },
        // Cream-brown boards (36798).
        "K323" => Look { casing: Some(0xcbb08a), ..plain },
        // Struts cross the windows of the bridge (28884, 31385, 24595).
        "K322" => Look { braced: true, ..plain },
        // Two courses of blue-grey stone (38555, 32055) and a yellow ticket office (38556).
        "K320" => Look { casing: Some(0xd8a94a), band: Some((1.3, 0.2, 0x8f99a2)), ..plain },
        // 36069; a broad grey course in the speckled stone (30988, 36072).
        "K318" => Look { casing: Some(0xdcb85c), band: Some((1.55, 0.42, 0x9ea2a4)), ..plain },
        // Four machines in a yellow wall (26879).
        "K316" => Look { casing: Some(0xd9a83e), ..plain },
        "K334" | "K333" | "K329" | "K327" | "K321" | "K319" | "K317" | "K315" | "K314" | "K313" | "K312" | "K311" => plain,
        _ => return None,
    })
}
/// Ticket machines are bare steel and dark grey here, not navy (36069, 40794,
/// 40408, 36823).
pub fn cabinet(line: &str, id: &str) -> Option<u32> {
    (ours(line) && look(id).is_some()).then_some(0x7d8286)
}
/// Ilsan keeps a round desk, white with a blue belt (36820).
pub fn desk(line: &str, id: &str) -> Option<u32> {
    (ours(line) && id == "K326").then_some(0x2559a8)
}

pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    let line = &*b.course.line.code;
    if !ours(line) {
        return;
    }
    let Some(look) = look(id) else { return };
    let Upper { hall, top, bare, posts } = *upper;
    let &Hall { y, a, z, gate, left, right, mouths, .. } = hall;
    let windows = hall.windows.unwrap_or([[z, z]; 2]);
    let mid = (left + right) / 2.;

    // Nothing else hangs between the glass screen and the gates.
    if right - left > 9.5 && bare(gate - 1.25, 0.5, 0) {
        top_up(b, gate - 1.25, left, 1., y);
    }
    let edge = mouths[0] - 1.4 - left;
    if edge > 1.3 && bare(z - 1., 0.4, 0) {
        tactile_plan(b, z - 1., left + 0.75, y, edge > 1.8);
    }
    if let Some(color) = look.casing {
        let count = rail_hall(line, id).map_or(2., |r| r.machines);
        let to = js::min(gate + 2.9 + count * 0.94, windows[0][0] - 0.05);
        casing(b, [gate + 2.1, to], left, [y, top], color);
    }
    if hall.windows.is_some() {
        // Clear of the extinguisher on the left and the hydrant on the right.
        if look.braced {
            for (x, from) in [(right - 0.2, gate + 3.4), (right - 0.2, gate + 6.), (left + 0.2, gate + 8.4)] {
                b.rod(Mat::PAINT, b.coord(from, x, y + 0.02), b.coord(from + 1.8, x, top - 0.02), 0.11, 0xe2e4e2, 0.);
            }
        } else {
            for d in [gate + 4.5, gate + 6.6] {
                bench(b, d, right - 0.34, y);
            }
            if look.books {
                lending_machine(b, gate + 9.4, left, y);
            } else {
                bench(b, gate + 9.3, left + 0.34, y);
            }
        }
    }
    if let Some((at, deep, color)) = look.band {
        for (x, s, u, v) in runs(hall, windows, bare) {
            b.sweep(Mat::BASE, u, v, &[P(x + s * 0.007, y + at - deep / 2.), P(x + s * 0.007, y + at + deep / 2.)], color, 1., 3.2);
        }
        for &[d, x, r, _] in posts.iter().filter(|_| id == "K331") {
            b.pole(Mat::PAINT, d, x, y + at, r + 0.006, deep, color);
        }
    }
    match id {
        "K335" => {
            // Small sunk squares all over the ceiling (33350, 31402).
            const PITCH: f64 = 0.65;
            const JOINT: u32 = 0xb2b5b2;
            for x in js::upto(left + PITCH / 2., right, PITCH) {
                b.sweep(Mat::BASE, a, z, &[P(x - 0.03, top - 0.005), P(x + 0.03, top - 0.005)], JOINT, 1., 3.2);
            }
            for d in js::upto(a + PITCH / 2., z, PITCH) {
                b.sweep(Mat::BASE, d - 0.03, d + 0.03, &[P(left, top - 0.006), P(right, top - 0.006)], JOINT, 1., 3.2);
            }
        }
        "K333" => blue_diamonds(b, hall, top, bare),
        // Gold panels over the gates between the silver ones (32931, 30613). How far
        // they reach is an estimate.
        "K334" => {
            let glow = |_: f64, _: f64, _: f64| 2.2;
            let shape = [P(left, top - 0.006), P(right, top - 0.006)];
            b.sweep_with(CEILING_BOSS, js::max(a, gate - 2.4), js::min(z, gate + 3.), &shape, 0xd2a03c, BOSS_PITCH, 1.5, Sweep { lum: Some(&glow), ..Sweep::default() });
        }
        "K329" => {
            // A blue oval let into the ceiling before the gates (32948).
            let (d, wide) = (gate + 1.75, js::min(2.8, (right - left) * 0.3));
            let at = |k: f64, s: f64| b.coord(d + js::cos(k * PI / 12.) * 0.95, mid + s * js::sin(k * PI / 12.) * wide, top - 0.012);
            for i in js::range(0., 12.) {
                both(b, [at(i, 1.), at(i + 1., 1.), at(i + 1., -1.), at(i, -1.)], 0x3a62c0);
            }
        }
        "K328" => {
            // Khaki boards stand between the white ones (40792, 40793).
            for (x, s, u, v) in runs(hall, windows, bare) {
                for d in js::upto(a + 1.2, v - 0.65, 3.6).filter(|&d| d > u) {
                    b.sweep(Mat::BASE, d, d + 0.62, &[P(x + s * 0.008, y + 0.13), P(x + s * 0.008, top)], 0xaaa382, 1., 3.2);
                }
            }
        }
        "K322" => {
            // Cream and dark tiles in steps below the windows (46685, 53750).
            const TILE: f64 = 0.18;
            for (i, (x, s)) in [(left, 1.), (right, -1.)].into_iter().enumerate() {
                let [u, v] = windows[i];
                let strip = |u: f64, v: f64, low: f64, high: f64, out: f64, color: u32| {
                    b.sweep(Mat::BASE, u, v, &[P(x + s * out, y + low), P(x + s * out, y + high)], color, 1., 3.2);
                };
                strip(u, v, 0.13, 0.48, 0.008, 0x625d5c);
                strip(u, v, 0.48, 0.48 + 2. * TILE, 0.008, 0xe3dcc0);
                for row in [0., 1.] {
                    for d in js::upto(u + row * 2. * TILE, v - 2. * TILE, 4. * TILE) {
                        strip(d, d + 2. * TILE, 0.48 + row * TILE, 0.48 + (row + 1.) * TILE, 0.011, 0x625d5c);
                    }
                }
            }
        }
        // Yellow boards line the edge of the high part (41490, 29529).
        "K321" => b.box_(Mat::PAINT, gate + 1.75, mid, top - 0.08, right - left - 0.04, 0.16, 0.3, 0xd9ab5c),
        "K320" => {
            // The dark board of the expresses, over the ticket office (35071, 53996).
            let key = print(b, "Gyeongui departures", 1024., 244., 1.05, |p| {
                rect(p, "#14181d", 0., 0., 1024., 244.);
                write(p, "출발 안내", 512., 32., 38., 500., "#f2f4f5", 700);
                rect(p, "#4b545c", 24., 58., 976., 3.);
                for (x, head) in [(140., "시각"), (460., "행선지"), (840., "타는 곳")] {
                    write(p, head, x, 80., 24., 220., "#9fc4e8", 500);
                }
                for i in 0..4 {
                    let h = 108. + f64::from(i) * 34.;
                    for (x, w) in [(100., 80.), (380., 120. + f64::from(i % 3) * 30.), (825., 30.)] {
                        rect(p, if x < 200. { "#f0b542" } else { "#dfe5e8" }, x, h, w, 14.);
                    }
                }
            });
            let x = left + 0.66;
            b.box_(Mat::RUBBER, gate + 3.44, x, y + 2.57, 0.1, 0.56, 2.16, 0x2a2f33);
            b.face(key, gate + 3.44, x + 0.055, y + 2.57, 2.06, 0.49, HALF, WHITE, 0.);
        }
        "K312" => {
            // Dark boards between pale ones, the whole way along (28010, 28021).
            for (x, s, u, v) in runs(hall, windows, bare) {
                for d in js::upto(u + 0.3, v - 0.55, 1.1) {
                    b.sweep(Mat::BASE, d, d + 0.55, &[P(x + s * 0.008, y + 0.13), P(x + s * 0.008, top)], 0x55575a, 1., 3.2);
                }
            }
        }
        // Daylight falls in between the columns (26729, 34061; 18894).
        "K313" | "K315" if hall.tall.is_none() => light_well(b, hall, top, posts),
        _ => {}
    }
}

/// Free lengths of both walls, beside windows, shops and other stands: place,
/// direction into the room and ends.
fn runs(hall: &Hall, windows: [[f64; 2]; 2], bare: Free) -> Vec<(f64, f64, f64, f64)> {
    const STEP: f64 = 0.1;
    let mut list = vec![];
    for (i, (x, s)) in [(hall.left, 1.), (hall.right, -1.)].into_iter().enumerate() {
        let [u, v] = windows[i];
        for (from, to) in [(hall.a, u), (v, hall.z)] {
            let mut start = from;
            for d in js::upto(from, to, STEP) {
                if !bare(d + STEP / 2., STEP / 2., i) {
                    if d - start > 0.7 {
                        list.push((x, s, start, d));
                    }
                    start = d + STEP;
                }
            }
            if to - start > 0.7 {
                list.push((x, s, start, to));
            }
        }
    }
    list
}
/// A flat piece seen from either side.
fn both(b: &Batch, [p, q, r, s]: [crate::geom::Vector3; 4], color: u32) {
    b.quad(Mat::PAINT, p, q, r, s, color, 1.);
    b.quad(Mat::PAINT, s, r, q, p, color, 1.);
}
/// The steel machine that settles fares and tops up cards, with its back to the
/// wall at `x` (40379, 40408, 36823, 36905, 36071, 40221). `s` points into the room.
fn top_up(b: &Batch, d: f64, x: f64, s: f64, y: f64) {
    let key = print(b, "Gyeongui top-up", 336., 768., 1., |p| {
        rect(p, "#b3b8ba", 0., 0., 336., 768.);
        rect(p, "#24509a", 0., 0., 336., 64.);
        write(p, "교통카드 정산 · 충전", 168., 34., 30., 312., "#fff", 700);
        rect(p, "#23282c", 34., 96., 268., 214.);
        rect(p, "#e9eef0", 54., 116., 228., 174.);
        rect(p, "#2f66b0", 54., 116., 228., 34.);
        for (i, color) in ["#f0c043", "#5aa66a", "#d9684a"].into_iter().enumerate() {
            rect(p, color, 66. + 72. * i as f64, 176., 60., 84.);
        }
        rect(p, "#c22f35", 40., 344., 96., 66.);
        rect(p, "#24282b", 56., 366., 64., 20.);
        rect(p, "#2b5ea8", 172., 340., 120., 34.);
        rect(p, "#24282b", 172., 390., 120., 40.);
        rect(p, "#24282b", 60., 470., 216., 46.);
        rect(p, "#8f9598", 0., 560., 336., 4.);
    });
    b.box_(Mat::STEEL, d, x + s * 0.34, y + 0.98, 0.66, 1.96, 0.84, 0xaeb3b5);
    b.face(key, d, x + s * 0.676, y + 0.98, 0.82, 1.9, s * HALF, WHITE, 0.);
}
/// A sloping plan for the fingers on a steel post, read from the room
/// (40402, 36812, 53914, 36899, 38551, 26762).
fn tactile_plan(b: &Batch, d: f64, x: f64, y: f64, pads: bool) {
    b.box_(Mat::STEEL, d, x, y + 0.012, 0.44, 0.024, 0.46, 0xb4b9bb);
    b.pole(Mat::STEEL, d, x, y + 0.52, 0.055, 1., 0xc0c5c6);
    // `u` runs along the hall, `v` down the slope.
    let at = |u: f64, v: f64, up: f64| b.coord(d + u, x + v, y + 1.06 - v * 0.55 + up);
    let sheet = |[u0, u1]: [f64; 2], [v0, v1]: [f64; 2], up: f64, color: u32| {
        both(b, [at(u0, v0, up), at(u1, v0, up), at(u1, v1, up), at(u0, v1, up)], color);
    };
    sheet([-0.36, 0.36], [-0.24, 0.24], 0., 0xb9bec0);
    sheet([-0.32, 0.32], [-0.2, 0.2], 0.006, 0x24508f);
    for ([u0, u1], [v0, v1]) in [
        ([-0.26, 0.26], [-0.165, -0.145]),
        ([-0.26, 0.1], [-0.08, -0.068]),
        ([-0.26, -0.248], [-0.08, 0.1]),
        ([0.088, 0.1], [-0.08, 0.04]),
        ([-0.26, 0.24], [0.1, 0.112]),
        ([-0.1, -0.088], [-0.02, 0.1]),
        ([0.15, 0.27], [0., 0.06]),
    ] {
        sheet([u0, u1], [v0, v1], 0.01, 0xdfe6ea);
    }
    if pads {
        b.sweep(Mat::BUMPS, d - 0.3, d + 0.3, &[P(x + 0.35, y + 0.012), P(x + 0.95, y + 0.012)], TACTILE_TINT, 0.3, 3.2);
    }
}
/// A thick plank with two arms on steel feet (34665, 40378, 36797, 40793, 39444).
fn bench(b: &Batch, d: f64, x: f64, y: f64) {
    b.box_(Mat::PAINT, d, x, y + 0.43, 0.42, 0.07, 1.8, 0xa96b38);
    for s in [-1., 1.] {
        b.box_(Mat::STEEL, d + s * 0.66, x, y + 0.2, 0.3, 0.4, 0.07, 0x9da3a5);
        let arm = d + s * 0.3;
        b.rod(Mat::STEEL, b.coord(arm, x - 0.13, y + 0.52), b.coord(arm, x + 0.13, y + 0.52), 0.014, 0xc6cbcc, 0.);
        for o in [-0.13, 0.13] {
            b.pole(Mat::STEEL, arm, x + o, y + 0.49, 0.012, 0.06, 0xc6cbcc);
        }
    }
}
/// Boards on the left wall from which the fronts of the ticket machines look out.
fn casing(b: &Batch, [u, v]: [f64; 2], left: f64, [y, top]: [f64; 2], color: u32) {
    if v - u < 1. {
        return;
    }
    let high = top - y - 0.02;
    b.box_(Mat::BASE, (u + v) / 2., left + 0.3, y + high / 2., 0.6, high, v - u, color);
    for h in js::upto(2.45, high - 0.1, 0.9) {
        b.sweep(Mat::BASE, u, v, &[P(left + 0.603, y + h - 0.006), P(left + 0.603, y + h + 0.006)], 0x8d7a4c, 1., 3.2);
    }
}
/// A white cabinet with a lit list and a narrow row of books (36806, 36819).
fn lending_machine(b: &Batch, d: f64, left: f64, y: f64) {
    let key = print(b, "Gyeongui lending machine", 1024., 768., 1.05, |p| {
        rect(p, "#eef0ef", 0., 0., 1024., 768.);
        rect(p, "#1c2023", 0., 0., 1024., 96.);
        write(p, "스마트 도서관", 512., 50., 60., 700., "#7fe08a", 700);
        rect(p, "#24282b", 60., 150., 350., 430.);
        rect(p, "#f7faf9", 78., 168., 314., 394.);
        for i in 0..12 {
            let (col, row) = (f64::from(i % 3), f64::from(i / 3));
            let color = ["#c9574a", "#4a7fb8", "#e2b04a", "#5f9a72", "#8a6aa8"][i as usize % 5];
            rect(p, color, 96. + col * 98., 186. + row * 92., 74., 74.);
        }
        rect(p, "#24282b", 470., 150., 150., 500.);
        for i in 0..18 {
            let color = ["#d9d2c2", "#7d94ae", "#b8654c", "#6d8a6a"][i as usize % 4];
            rect(p, color, 482. + f64::from(i % 9) * 14., 170. + f64::from(i / 9) * 230., 11., 200.);
        }
        rect(p, "#24282b", 700., 170., 240., 170.);
        rect(p, "#8fd0ee", 716., 186., 208., 138.);
        rect(p, "#24282b", 730., 430., 180., 80.);
    });
    b.box_(Mat::PAINT, d, left + 0.37, y + 1., 0.7, 2., 2.6, 0xe6e8e6);
    b.face(key, d, left + 0.726, y + 1.03, 2.5, 1.88, HALF, WHITE, 0.);
}
/// White tiles with diamonds of small blue ones line the way from the platforms
/// (32936, 40390, 35442). The marble begins at the glass screen.
fn blue_diamonds(b: &Batch, hall: &Hall, top: f64, bare: Free) {
    let &Hall { y, a, gate, left, right, .. } = hall;
    let (key, pitch) = (Wall::Square.material(), Wall::Square.pitch());
    let end = gate - 2.35;
    for (side, (x, s)) in [(left, 1.), (right, -1.)].into_iter().enumerate() {
        let line = [P3(x + s * 0.006, y + 0.13, 0.85), P(x + s * 0.006, y + 1.2), P3(x + s * 0.006, top, 0.92)];
        b.sweep(key, a, end, &line, 0xe4e6e3, pitch, 3.2);
        // The network map hangs on the right.
        let last = if s > 0. { end - 0.4 } else { gate - 7. };
        for d in js::upto(a + 0.8, last, 2.6).filter(|&d| bare(d, 0.3, side)) {
            for i in -2_i32..=2 {
                for j in -2_i32..=2 {
                    if i.abs() + j.abs() > 2 {
                        continue;
                    }
                    let color = if (i + j) % 2 == 0 { 0x3f7dbb } else { 0x9cc3de };
                    b.box_(Mat::PAINT, d + f64::from(i) * 0.1, x + s * 0.012, y + 1.5 + f64::from(j) * 0.14, 0.008, 0.13, 0.092, color);
                }
            }
        }
    }
}
/// Milky glass in a white frame, over the way out.
fn light_well(b: &Batch, hall: &Hall, top: f64, posts: &[[f64; 4]]) {
    let (from, to) = (hall.gate + 3.6, hall.z - 2.4);
    let mid = (hall.left + hall.right) / 2.;
    let near = posts.iter().filter(|p| p[0] > from - 1. && p[0] < to + 1.).map(|p| js::abs(p[1] - mid) - p[2] - 0.3);
    let half = near.fold(2.6, js::min);
    if half < 0.9 || to - from < 4. {
        return;
    }
    let h = top - 0.07;
    skylight(b, from, to, [mid - half, h], [mid + half, h], js::round((to - from) / 1.2));
    for s in [-1., 1.] {
        b.box_(Mat::PAINT, (from + to) / 2., mid + s * half, top - 0.1, 0.12, 0.2, to - from, 0xe9eae7);
    }
    for d in [from, to] {
        b.box_(Mat::PAINT, d, mid, top - 0.1, 2. * half + 0.12, 0.2, 0.12, 0xe9eae7);
    }
}
/// The gate room of Seoul Station (26708, 28688): two boards hang over the
/// gates towards the building, two machines stand by the right wall. `x` is its
/// middle, `half` half its width, and `out` points away from the platform.
pub fn terminal(b: &Batch, end: f64, out: f64, x: f64, half: f64, f: f64) {
    if !ours(&b.course.line.code) {
        return;
    }
    let key = print(b, "Gyeongui terminal board", 640., 240., 1.05, |p| {
        rect(p, "#121314", 0., 0., 640., 240.);
        write(p, "열차 출발 안내", 320., 44., 40., 560., "#f08a24", 500);
        write(p, "신촌 · 문산 방면", 320., 118., 56., 600., "#58d957", 700);
        write(p, "안전하게 타 주시기 바랍니다", 320., 194., 38., 600., "#e8604a", 500);
    });
    let d = end + out * 2.2;
    for s in [-1., 1.] {
        let at = x + s * js::min(1.3, half * 0.4);
        b.box_(Mat::RUBBER, d, at, f + 2.62, 1.06, 0.44, 0.12, 0x17191b);
        b.face(key, d + out * 0.066, at, f + 2.62, 1., 0.375, if out > 0. { PI } else { 0. }, WHITE, 0.);
        b.box_(Mat::STEEL, d, at, f + 2.92, 0.04, 0.16, 0.04, 0x7f888b);
    }
    for u in [4.75, 5.65] {
        top_up(b, end + out * u, x + half - 0.12, -1., f);
    }
}

//! Ticket halls of the Seohae Line from Sosa to Wonsi: white enamel panels
//! with black joints on the walls (#36769, #29469, #34811), columns of the same
//! panels over a bright metal foot (#31310, #29439), and what photographs show
//! beside them. Sizes and places along the hall are estimates.
//! See docs/seoul-concourse.md.
use crate::canvas::{Align, Baseline, canvas_map, css};
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::{Batch, HALF, P, WHITE, tint};
use crate::scene::stations::incheon1_guide::seoul;
use crate::scene::stations::nine_ceiling::Room;
use crate::scene::stations::own_halls::Post;
use std::sync::Arc;

const JOINT: u32 = 0x35373a;
/// Height of a panel, and its length along the wall.
const PANEL: [f64; 2] = [0.76, 1.52];
const SKIRTING: f64 = 0.15;

/// Joints on the stretches of both walls that stand between the shops. The
/// rows are laid like bricks (#3315, #36769).
fn walls(b: &Batch, room: &Room, runs: &[Vec<[f64; 2]>; 2]) {
    let &Room { left, right, y, top, .. } = room;
    for (side, runs) in [(left + 0.004, &runs[0]), (right - 0.004, &runs[1])] {
        for &[u, v] in runs.iter().filter(|[u, v]| v - u > 0.4) {
            for (row, low) in js::upto(y + SKIRTING, top - 0.05, PANEL[0]).enumerate() {
                if row > 0 {
                    b.sweep(Mat::BASE, u, v, &[P(side, low - 0.006), P(side, low + 0.006)], JOINT, 1., 3.2);
                }
                let high = js::min(top, low + PANEL[0]);
                let shift = if row % 2 == 0 { 0. } else { PANEL[1] / 2. };
                for d in js::upto((u / PANEL[1]).ceil() * PANEL[1] + shift, v - 0.02, PANEL[1]) {
                    b.box_(Mat::BASE, d, side, (low + high) / 2., 0.006, high - low, 0.012, JOINT);
                }
            }
        }
    }
}
/// Glossy panels round the columns, two to a ring, over a foot of steel.
fn columns(b: &Batch, y: f64, posts: &[Post]) {
    for &[d, x, r, h] in posts {
        let r = r + 0.02;
        b.pole(Mat::PAINT, d, x, y + (0.2 + h) / 2., r, h - 0.2, tint(0xe8eae8, 1.5));
        b.pole(Mat::STEEL, d, x, y + 0.1, r + 0.006, 0.2, 0xb4b8ba);
        for at in js::upto(0.2 + PANEL[0], h - 0.1, PANEL[0]) {
            b.hoop(Mat::BASE, d, x, y + at, r + 0.004, 0.012, JOINT);
        }
        for i in js::range(0., 4.) {
            let t = PI * (i / 2. + 0.25);
            b.pole(Mat::BASE, d + js::cos(t) * r, x + js::sin(t) * r, y + (0.2 + h) / 2., 0.007, h - 0.2, JOINT);
        }
    }
}
/// Plan of the station in raised lines on a slanting desk (#36755, #53911).
fn touch_map(b: &Batch, &Room { gate, lane, y, .. }: &Room, posts: &[Post]) {
    let near = posts.iter().filter(|p| p[0] > gate + 2.).min_by(|p, q| (p[0] + js::abs(p[1] - lane)).total_cmp(&(q[0] + js::abs(q[1] - lane))));
    let Some(&[d, x, r, _]) = near else { return };
    let key = mat("Seohae touch map");
    if !b.kit.has(key) {
        let map = canvas_map(512., 352., |c, w, h| {
            c.set_fill_style(css("#b9bdbf"));
            c.fill_rect(0., 0., w, h);
            c.set_fill_style(css("#24272b"));
            c.fill_rect(20., 20., w - 40., h - 40.);
            c.set_stroke_style(css("#d9dcdc"));
            c.set_line_width(4.);
            for [x, y, w, h] in
                [[60., 120., 300., 110.], [90., 90., 60., 30.], [210., 230., 90., 50.], [120., 145., 70., 55.], [230., 145., 90., 55.]]
            {
                c.stroke_rect(x, y, w, h);
            }
            c.set_fill_style(css("#d8a636"));
            for x in js::upto(70., 350., 14.) {
                c.fill_rect(x, 212., 7., 6.);
            }
            c.set_fill_style(css("#eceeed"));
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            c.set_font(seoul(700, 26.));
            c.fill_text("점자안내판", w / 2., 58., None);
            for i in js::range(0., 7.) {
                c.fill_rect(388., 112. + i * 24., 12., 12.);
                c.fill_rect(410., 115. + i * 24., 58., 5.);
            }
        });
        b.kit.sign("Seohae touch map", &Arc::new(map), 0.3);
    }
    b.own_sign(key);
    // On the side of the column that faces the tactile path.
    let s = if lane > x { 1. } else { -1. };
    let at = x + s * (r + 0.5);
    b.box_(Mat::STEEL, d, at, y + 0.02, 0.46, 0.04, 0.6, 0x9a9ea1);
    b.box_(Mat::STEEL, d, at, y + 0.48, 0.12, 0.92, 0.16, 0xa6aaad);
    const SLANT: f64 = 0.42;
    b.box_r(Mat::STEEL, d, at, y + 0.99, 0.78, 0.05, 0.56, 0xb0b4b6, s * HALF, SLANT, 0.);
    let (out, up) = (0.028 * js::sin(SLANT), 0.028 * js::cos(SLANT));
    b.face(key, d, at + s * out, y + 0.99 + up, 0.7, 0.48, s * HALF, WHITE, SLANT - HALF);
}
/// Lending machine of the town library: glazed cabinets between white ends
/// (#36771), dark ones at Siheung City Hall (#36757).
fn library(b: &Batch, &Room { left, z, gate, y, .. }: &Room, dark: bool) {
    let (u, long) = (gate + 12.5, 3.4);
    if u + long > z - 1.4 {
        return;
    }
    let name = "Seohae smart library";
    let key = mat(name);
    if !b.kit.has(key) {
        let map = canvas_map(768., 96., |c, w, h| {
            c.set_fill_style(css("#1d2023"));
            c.fill_rect(0., 0., w, h);
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            c.set_font(seoul(700, 62.));
            c.set_fill_style(css("#8fd13f"));
            c.fill_text("스마트", w / 2. - 112., h / 2. + 2., None);
            c.set_fill_style(css("#f4f5f3"));
            c.fill_text("도서관", w / 2. + 92., h / 2. + 2., None);
        });
        b.kit.sign(name, &Arc::new(map), 0.9);
    }
    b.own_sign(key);
    let books = mat("Seohae library books");
    if !b.kit.has(books) {
        let map = canvas_map(256., 512., |c, w, h| {
            c.set_fill_style(css("#23272a"));
            c.fill_rect(0., 0., w, h);
            let spines = ["#c8543f", "#e2b64a", "#4f7fae", "#e9e4d6", "#5f9a6b", "#8b6ba5", "#d98a4b"];
            for row in 0..8 {
                let low = 58. + row as f64 * 60.;
                let mut x = 14.;
                let mut i = row * 3;
                while x < w - 24. {
                    let wide = 9. + (i * 5 % 7) as f64;
                    let tall = 34. + (i * 7 % 5) as f64 * 3.;
                    c.set_fill_style(css(spines[(i * 3 + row) % spines.len()]));
                    c.fill_rect(x, low - tall, wide, tall);
                    x += wide + 1.;
                    i += 1;
                }
                c.set_fill_style(css("#8b9093"));
                c.fill_rect(8., low, w - 16., 4.);
            }
        });
        b.kit.sign("Seohae library books", &Arc::new(map), 0.45);
    }
    b.own_sign(books);
    let deep = 0.72;
    let mid = u + long / 2.;
    let body = if dark { 0x2c2f33 } else { 0xe9ebe9 };
    b.box_(Mat::PAINT, mid, left + deep / 2., y + 1.06, deep, 1.96, long, body);
    b.box_(Mat::PAINT, mid, left + deep / 2. + 0.01, y + 0.05, deep + 0.02, 0.1, long + 0.02, if dark { 0x1c1e20 } else { 0x6fb04a });
    b.box_(Mat::RUBBER, mid, left + deep / 2., y + 2.19, deep, 0.3, long, 0x1d2023);
    b.face(key, mid, left + deep + 0.004, y + 2.19, 2.2, 0.275, HALF, WHITE, 0.);
    for d in [u + 0.45, u + long - 0.45, u + long - 1.3] {
        b.face(books, d, left + deep + 0.004, y + 1.12, 0.66, 1.56, HALF, WHITE, 0.);
        b.box_(Mat::STEEL, d + 0.29, left + deep + 0.02, y + 1.1, 0.03, 0.4, 0.03, 0xb6babc);
    }
    // Screen and return slot.
    let d = u + 1.28;
    b.box_(Mat::PAINT, d, left + deep + 0.04, y + 1.34, 0.08, 0.72, 0.5, 0x2a62b5);
    b.box_(Mat::LAMP, d, left + deep + 0.084, y + 1.38, 0.008, 0.56, 0.4, 0xbfdcf4);
    b.box_(Mat::RUBBER, d, left + deep + 0.004, y + 0.72, 0.012, 0.16, 0.42, 0x17191b);
}

pub fn seohae_hall(b: &Batch, id: &str, room: &Room, posts: &[Post], runs: &[Vec<[f64; 2]>; 2]) {
    walls(b, room, runs);
    columns(b, room.y, posts);
    if matches!(id, "S17" | "S19" | "S20" | "S22" | "S25") {
        touch_map(b, room, posts);
    }
    if matches!(id, "S19" | "S22" | "S25") {
        library(b, room, id == "S22");
    }
}

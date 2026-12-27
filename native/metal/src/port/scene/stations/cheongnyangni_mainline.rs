//! Platforms 7 and 8 of Cheongnyangni, where the Jungang Line expresses call.
//!
//! One low island in the yard beside the metro platforms, without screen doors:
//! green bricks with pale pinwheels, a plain kerb and an orange tactile strip,
//! thick round columns in two tones, a flat pale ceiling with a line of tubes
//! along each edge, and free-standing blue name boards (42004 to 42011, 46602 to
//! 46614). Its place comes from OSM: roads 1225872571 and 1025050678 with their
//! neighbours, and the ends of platform 623814221. Heights, the column pitch and the
//! places of the boards are estimates from those photographs.
use super::cheongnyangni_fittings::{Island, fittings};
use super::escalators::escalators;
use super::moving_stairs::Side;
use super::nine_desk::sign;
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::cheongnyangni_yard::between;
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use crate::scene::stations::cheongnyangni::DECK_UNDER;
use std::sync::Arc;

/// Both ends, from the stop towards Yongmun (OSM 623814221).
const ENDS: [f64; 2] = [-154., 111.];
/// Half the island. Roads 7 and 8 lie 12.1 to 12.7 m apart, so each edge is 1.6 to 1.9 m
/// from its road.
const HALF_WIDTH: f64 = 4.45;
/// Low, as the steps in the doors of the coaches need it (46606).
const FLOOR: f64 = 0.55;
/// The ground between the two beds lies up to 2 m below the rails.
const FOOT: f64 = -2.6;
const CEILING_AT: f64 = 4.9;
const PITCH: f64 = 14.17;
/// The first column behind the head of the escalators. None stands beside them.
const COLUMN: f64 = 9.;
/// Where the escalators go through the ceiling, from the stop.
const WELL: [f64; 2] = [-4.8, 7.];
const BRICK: Mat = mat("paving-mainline");
/// Dull boards (42009, 46604). The panels of the metro shine and would mirror the signs at night.
const CEILING: Mat = mat("ceiling-mainline");
const BRICK_PITCH: f64 = 1.6;

/// The middle between the two roads at `d`, in the frame of the player's course.
fn middle(c: &Course, d: f64) -> f64 {
    between(c, d).expect("both roads run past the island")
}

/// Interlocking green bricks of 0.1 by 0.2 m. A pale pinwheel stands at every 0.4 m,
/// the next row between them.
fn bricks(p: &Pen, w: f64, h: f64) {
    let n = 16.;
    let s = w / n;
    p.set_fill_style(css("#46564c"));
    p.fill_rect(0., 0., w, h);
    let tone = ["#6f7b6a", "#758170", "#687463", "#798574", "#717c6c"].map(css);
    let rng = random(421.);
    for j in js::range(0., n) {
        for i in js::range(0., n / 2.) {
            let x = (i * 2. + (j % 2.)) * s;
            p.set_fill_style(tone[(rng.next() * 5.) as usize % 5]);
            // The last brick of a shifted row runs on at the other side of the sheet.
            for at in [x, x - w] {
                p.fill_rect(at + 1.5, j * s + 1.5, 2. * s - 3., s - 3.);
            }
        }
    }
    p.set_fill_style(css("#c9c4b0"));
    for j in js::range(0., n / 2.) {
        for i in js::range(0., n / 4.) {
            let (x, y) = ((i * 4. + 1. + (j % 2.) * 2.) * s, (j * 2. + 1.) * s);
            for (u, v) in [(-0.65, -0.35), (-0.1, -0.6), (-0.45, 0.), (0.1, -0.05)] {
                p.fill_rect(x + u * s, y + v * s, 0.55 * s, 0.55 * s);
            }
        }
    }
    let speckle = ["#2f3a3440", "#ffffff26"].map(css);
    for i in 0..9000 {
        p.set_fill_style(speckle[i % 2]);
        p.fill_rect(rng.next() * w, rng.next() * h, 1.6, 1.6);
    }
}
/// Two boards of the ceiling, the joints between them hardly seen.
fn boards(p: &Pen, w: f64, h: f64) {
    p.set_fill_style(css("#7d7b77"));
    p.fill_rect(0., 0., w, h);
    for (i, tone) in ["#8c8a86", "#888682"].into_iter().enumerate() {
        p.set_fill_style(css(tone));
        p.fill_rect(i as f64 * w / 2. + 0.7, 0., w / 2. - 1.4, h);
    }
}
fn arrow(p: &Pen, [x, y]: [f64; 2], long: f64, left: bool) {
    // A bar whose end is cut on the slant, with a short barb below it.
    let s = if left { 1. } else { -1. };
    p.set_fill_style(css("#f7c21b"));
    p.begin_path();
    for (i, (u, v)) in [(0., 0.), (long, 0.), (long, 20.), (54., 20.), (76., 46.), (44., 46.)].into_iter().enumerate() {
        if i == 0 { p.move_to(x + s * u, y + v) } else { p.line_to(x + s * u, y + v) }
    }
    p.close_path();
    p.fill();
}
/// The board of 42009 and 46602. The arrow points to Mangu.
fn name_board(p: &Pen, left: bool) {
    p.set_fill_style(css("#0c50d1"));
    p.fill_rect(0., 0., 512., 544.);
    p.set_fill_style(css("#35352f"));
    p.fill_rect(0., 544., 512., 288.);
    for y in [600., 656., 712., 768.] {
        p.set_fill_style(css("#292924"));
        p.fill_rect(0., y, 512., 3.);
    }
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_fill_style(css("#ffffff"));
    let text = |s: &str, x: f64, y: f64, size: f64, weight: i32| {
        p.set_font(Font::new(station_font(true, s), weight as _, size));
        p.fill_text(s, x, y, Some(440.));
    };
    text("청량리", 256., 150., 88., 700);
    text("Cheongnyangni", 256., 222., 36., 500);
    text("淸凉里  チョンニャンニ", 256., 262., 22., 500);
    let x = if left { 104. } else { 408. };
    text("망우", x, 372., 44., 700);
    text("Mangu", x, 410., 24., 500);
    arrow(p, if left { [40., 448.] } else { [472., 448.] }, 460., left);
}
/// Over the foot of the escalators (46605).
fn way_up(p: &Pen) {
    for (x, w, color) in [(0., 384., "#f7b81b"), (384., 640., "#1b2a4a")] {
        p.set_fill_style(css(color));
        p.fill_rect(x, 0., w, 176.);
    }
    p.set_fill_style(css("#f4f5f6"));
    p.fill_rect(0., 176., 1024., 70.);
    p.set_text_align(Align::Left);
    p.set_text_baseline(Baseline::Middle);
    let up = |x: f64, color: &str| {
        p.set_fill_style(css(color));
        p.begin_path();
        for (i, (u, v)) in [(0., 34.), (46., 84.), (14., 84.), (14., 144.), (-14., 144.), (-14., 84.), (-46., 84.)].into_iter().enumerate() {
            if i == 0 { p.move_to(x + u, v) } else { p.line_to(x + u, v) }
        }
        p.close_path();
        p.fill();
    };
    let text = |s: &str, x: f64, y: f64, size: f64, color: &str| {
        p.set_fill_style(css(color));
        p.set_font(Font::new(station_font(true, s), 700, size));
        p.fill_text(s, x, y, Some(440.));
    };
    up(66., "#1c1b19");
    text("나가는 곳", 134., 70., 52., "#1c1b19");
    text("Way out", 136., 126., 30., "#1c1b19");
    up(450., "#ffffff");
    text("갈아타는 곳", 520., 70., 52., "#ffffff");
    text("Transfer", 522., 126., 30., "#ffffff");
    for (i, (name, color)) in [("1", "#0d3692"), ("경의중앙", "#77c4a3"), ("경춘", "#178c72"), ("수인분당", "#e0a134")].into_iter().enumerate() {
        text(name, 430. + [0., 60., 260., 400.][i], 212., 38., color);
    }
}
/// The upright plate on the columns (46604).
fn column_name(p: &Pen) {
    p.set_fill_style(css("#0b3fa8"));
    p.fill_rect(0., 0., 160., 448.);
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_fill_style(css("#ffffff"));
    for (i, s) in ["청", "량", "리"].into_iter().enumerate() {
        p.set_font(Font::new(station_font(true, s), 700, 92.));
        p.fill_text(s, 80., 104. + i as f64 * 108., Some(140.));
    }
    p.set_font(Font::new(station_font(true, "C"), 500, 20.));
    p.fill_text("Cheongnyangni", 80., 410., Some(140.));
}

pub fn mainline_island(b: &Batch, st: &Platform) {
    let c = &*b.course;
    if !b.kit.has(BRICK) {
        let map = Some(Arc::new(canvas_map(1024., 1024., bricks).repeating()));
        b.kit.set("paving-mainline", Material { map, roughness: 0.82, ..Material::standard() });
        let map = Some(Arc::new(canvas_map(256., 256., boards).repeating()));
        b.kit.set("ceiling-mainline", Material { map, roughness: 0.95, ..Material::standard() });
    }
    let (f, top) = (FLOOR, CEILING_AT);
    let at = |t: f64| st.d + t * c.dir;
    let x = |d: f64| middle(c, d);
    let along = || Sweep { shift: Some(&x), ..Sweep::default() };
    let span = |p: f64, q: f64| if c.dir > 0. { (at(p), at(q)) } else { (at(q), at(p)) };
    let ends = ENDS;
    let (a, z) = span(ends[0], ends[1]);
    let h = HALF_WIDTH;

    let bed = [P3(-h + 0.12, FOOT, 0.2), P3(-h + 0.12, f - 0.2, 0.5), P3(h - 0.12, f - 0.2, 0.5), P3(h - 0.12, FOOT, 0.2)];
    b.sweep_with(Mat::CEMENT, a, z, &bed, 0xa4a39d, 2., 3.2, along());
    b.sweep_with(BRICK, a, z, &[P(-h + 0.7, f), P(h - 0.7, f)], 0xffffff, BRICK_PITCH, 3.2, along());
    for s in [-1., 1.] {
        let kerb = if s < 0. {
            [P3(-h, f - 0.24, 0.55), P(-h, f), P(-h + 0.7, f)]
        } else {
            [P(h - 0.7, f), P(h, f), P3(h, f - 0.24, 0.55)]
        };
        b.sweep_with(Mat::CEMENT, a, z, &kerb, 0xb3b0a8, 2., 3.2, along());
        let mark = s * (h - 0.88);
        b.sweep_with(Mat::BUMPS, a, z, &[P(mark - 0.15, f + 0.0105), P(mark + 0.15, f + 0.0105)], 0xf2d2a4, 0.3, 2., along());
    }
    for end in [a, z] {
        b.box_(Mat::CEMENT, end, x(end), (f + FOOT) / 2., 2. * h, f - FOOT, 0.16, 0x8f8d87);
        b.box_(Mat::STEEL, end, x(end), f + 0.6, 2. * h - 1.6, 0.05, 0.05, 0xb4b9bb);
        b.box_(Mat::STEEL, end, x(end), f + 1.1, 2. * h - 1.6, 0.05, 0.05, 0xb4b9bb);
        for k in js::range_to(-3., 3.) {
            b.box_(Mat::STEEL, end, x(end) + k * 1.2, f + 0.55, 0.05, 1.1, 0.05, 0xb4b9bb);
        }
    }

    // The ceiling, open over the escalators.
    let w = h - 0.25;
    let deck = |p: f64, q: f64, l: f64, r: f64| {
        let (a, z) = span(p, q);
        b.sweep_with(CEILING, a, z, &[P(r, top), P(l, top)], 0xd9d6cf, 1.2, 3.2, Sweep { lum: Some(&|_, _, _| 1.5), ..along() });
        b.sweep_with(Mat::CEMENT, a, z, &[P(l, top + 0.3), P(r, top + 0.3)], 0x9a9893, 2., 3.2, along());
    };
    deck(ends[0], WELL[0], -w, w);
    deck(WELL[1], ends[1], -w, w);
    deck(WELL[0], WELL[1], -w, -1.4);
    deck(WELL[0], WELL[1], 1.4, w);
    for s in [-1., 1.] {
        let (p, q) = (s * w - 0.06, s * w + 0.06);
        let fascia = [P(p, top + 0.34), P(p, top - 0.14), P(q, top - 0.14), P(q, top + 0.34), P(p, top + 0.34)];
        b.sweep_with(Mat::PAINT, a, z, &fascia, 0x8c6c62, 1., 3.2, along());
        let tube = s * (w - 0.24);
        b.sweep_with(Mat::LAMP, a + 1., z - 1., &[P(tube + 0.05, top - 0.09), P(tube - 0.05, top - 0.09)], 0xf4f6ff, 1., 3.2, along());
        b.sweep_with(Mat::PAINT, a + 1., z - 1., &[P(tube + 0.08, top - 0.02), P(tube + 0.05, top - 0.085), P(tube - 0.05, top - 0.085), P(tube - 0.08, top - 0.02)], 0xe3e3e0, 1., 3.2, along());
    }

    let plate = sign(b, "Cheongnyangni column", 160., 448., 0.5, column_name);
    let plates = [true, false].map(|left| {
        let name = if left { "Cheongnyangni board left" } else { "Cheongnyangni board right" };
        sign(b, name, 512., 832., 0.35, |p| name_board(p, left))
    });
    for i in js::range_to(js::ceil((ends[0] + 4. - COLUMN) / PITCH), js::floor((ends[1] - 4. - COLUMN) / PITCH)) {
        let t = i * PITCH + COLUMN;
        if t > -12. && t < COLUMN {
            continue;
        }
        let d = at(t);
        let r = 0.46;
        b.pole(Mat::BASE, d, x(d), (f + top) / 2., r, top - f, 0xb7b1a5);
        b.pole(Mat::BASE, d, x(d), f + 0.8, r + 0.02, 1.6, 0x9c7a66);
        for yaw in [0., PI] {
            b.wrap(plate, d, x(d), f + 2.2, r + 0.012, 1.26, yaw, WHITE);
        }
        // Two rows of tubes across the ceiling between the columns (42009, 42013).
        for e in [1., 2.].map(|k| at(t + PITCH * k / 3.)) {
            for s in [-1., 1.] {
                b.box_(Mat::LAMP, e, x(e) + s * 0.66, top - 0.07, 1.24, 0.05, 0.22, 0xf4f6ff);
            }
        }
        fittings(b, &Island { at: &at, middle: &x, floor: f, ceiling: top, half: h, column: r }, i as i32, t);
        if i as i32 % 3 == 0 {
            let e = at(t + 4.2);
            let mid = x(e);
            b.box_(Mat::CEMENT, e, mid, f + 0.06, 0.34, 0.12, 1.62, 0xb0b4ad);
            b.box_(Mat::PAINT, e, mid, f + 1.16, 0.12, 2.08, 1.3, 0x35352f);
            let side = at(t + 4.95);
            b.pole(Mat::PAINT, side, x(side), f + 1.2, 0.085, 2.4, 0x4b4b49);
            b.pole(Mat::STEEL, side, x(side), f + 2.47, 0.088, 0.14, 0xd3d5d4);
            for s in [-1., 1.] {
                // Mangu lies to the left of somebody who looks to the right.
                let left = s * c.dir < 0.;
                b.plate(plates[usize::from(!left)], e, mid + s * 0.068, f + 1.16, 1.28, 2.06, s * HALF, 0., WHITE);
            }
        }
    }

    // Up into the station. The well above is closed around them.
    let foot = at(-7.8);
    let exit = sign(b, "Cheongnyangni way up", 1024., 246., 0.9, way_up);
    escalators(b, x(at(0.)), f, exit, top, foot, 7.62, c.dir, Side::Steel(0x6d7376));
    let (p, q) = span(WELL[0], WELL[1]);
    for s in [-1., 1.] {
        b.box_(Mat::PAINT, (p + q) / 2., x(at(0.)) + s * 1.48, (top + DECK_UNDER) / 2., 0.14, DECK_UNDER - top, q - p, 0xcfccc4);
        let e = if s < 0. { p } else { q };
        b.box_(Mat::PAINT, e, x(at(0.)), (top + DECK_UNDER) / 2., 3.1, DECK_UNDER - top, 0.14, 0xcfccc4);
    }
    b.box_(Mat::LAMP, (p + q) / 2., x(at(0.)), DECK_UNDER - 0.4, 0.2, 0.06, q - p - 1.6, 0xf4f6ff);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::{Database, departure_of};

    /// OSM 1225872571 with 405403192, and 1025050678 with 1025050694, on the ground.
    const SEVEN: &[[f64; 2]] = &[[6151.92, -1492.15], [6153.25, -1494.38], [6282.85, -1709.96]];
    const EIGHT: &[[f64; 2]] = &[[6160.43, -1481.73], [6163.58, -1486.99], [6242.37, -1618.72], [6310.58, -1732.72]];

    fn from_road(road: &[[f64; 2]], x: f64, z: f64) -> f64 {
        let off = |p: &[[f64; 2]]| {
            let ([a, b], [u, v]) = (p[0], p[1]);
            let (dx, dz) = (u - a, v - b);
            let t = js::min(1., js::max(0., ((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)));
            js::hypot(&[a + dx * t - x, b + dz * t - z])
        };
        road.windows(2).map(off).fold(f64::INFINITY, js::min)
    }
    /// Both faces stand 1.6 to 1.9 m from the roads of the map, whichever way the player runs.
    #[test]
    fn the_island_lies_between_roads_seven_and_eight() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure_of(&db, "Kc");
        for dir in [1., -1.] {
            let c = Course::new(&plan.line, dir, &tracks);
            let st = c.stations.iter().find(|s| s.stop.code == "K117").unwrap();
            for t in js::through(-135., 105., 5.) {
                let d = st.d + t * c.dir;
                for (road, s) in [(SEVEN, -1.), (EIGHT, 1.)] {
                    let p = c.place(d, (middle(&c, d) + s * c.dir * HALF_WIDTH) * c.layout_sign(d), 0.);
                    let far = from_road(road, p.x, p.z);
                    assert!((1.6..1.9).contains(&far), "dir {dir} t {t} road {}: {far:.2} m", if s < 0. { 7 } else { 8 });
                }
            }
        }
    }
}

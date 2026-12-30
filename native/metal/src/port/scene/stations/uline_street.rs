//! src/scene/stations/uline-street.ts
use super::house_doors_metro::built;
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::course::Platform;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use crate::scene::verge::verge_land;
use std::sync::Arc;

// Street stairs of the U Line: a straight covered flight at each end of the
// hall, a grey and amber board across its mouth and an amber pole on the
// pavement (photographs 43833, 44699, 44705, 44715 and 43849). Which end holds
// which exit, and the run of the flight, are estimates.
const AMBER: u32 = 0xe39a25;
const SLATE: u32 = 0x55565b;
const SKY: u32 = 0x2e86c4;
const RAIL: u32 = 0xe4e7e8;
/// Exits already drawn from the map as street entrances.
const MAPPED: [&str; 3] = ["U110", "U113", "U117"];
/// Stations with one flight at the foot of the hall, exit 1. The end of the
/// hall (1 towards Tapseok), and how far to the right of the middle of the
/// viaduct for a train to Tapseok. The side is that of the road and the stream
/// in the photographs, the distance an estimate that clears the pillars.
const SINGLE: [(&str, [f64; 2]); 5] = [
    // Dong-o (46003, 46004, 46006). Exit 2 lies across the stream (46001, 46015).
    ("U118", [-1., -5.65]),
    // Saemal (44740, 44743, 44746).
    ("U119", [1., 3.2]),
    // Northern Office (23834, 24780, 31137).
    ("U120", [-1., 5.5]),
    // Hyoja (31141), measured on OpenStreetMap way 1214350817.
    ("U121", [-1., 5.9]),
    // Tapseok (43846, 43847, 43853). The turn halfway up is left out.
    ("U125", [-1., -4.]),
];

/// The end of the hall that has the only flight, 1 towards Tapseok.
pub fn single_end(code: &str) -> Option<f64> {
    SINGLE.iter().find(|(id, _)| *id == code).map(|(_, [end, _])| *end)
}

fn plate(b: &Batch, st: &Platform, exit: u8, pole: bool) -> Mat {
    const EXIT: &str = "출입구";
    let name_of_key = format!("uline {}{exit} {}", if pole { "pole " } else { "exit " }, st.stop.code);
    let key = mat(&name_of_key);
    if !b.kit.has(key) {
        let name = st.stop.name.replacen("경전철", "", 1);
        let number = exit.to_string();
        let (w, h) = if pole { (96., 448.) } else { (512., 104.) };
        let map = canvas_map(w, h, |g, w, h| {
            g.set_text_align(Align::Center);
            g.set_text_baseline(Baseline::Middle);
            if pole {
                g.set_fill_style(css("#e39a25"));
                g.fill_rect(0., 0., w, h);
                g.set_fill_style(css("#3d3c40"));
                g.fill_rect(12., 14., w - 24., 262.);
                g.set_fill_style(css("#fff"));
                let step = js::min(46., 236. / name.chars().count() as f64);
                for (i, s) in name.chars().enumerate() {
                    g.set_font(Font::new(station_font(false, &name), 700, js::min(40., step * 0.92)));
                    g.fill_text(&s.to_string(), w / 2., 34. + step * (i as f64 + 0.5), Some(w - 30.));
                }
                g.set_fill_style(css("#3d3c40"));
                g.set_font(Font::new(station_font(false, "1"), 800, 72.));
                g.fill_text(&number, w / 2., 326., None);
                g.set_font(Font::new(station_font(false, EXIT), 700, 20.));
                g.fill_text(EXIT, w / 2., 376., Some(w - 10.));
                return;
            }
            g.set_fill_style(css("#55565b"));
            g.fill_rect(0., 0., w * 0.27, h);
            g.set_fill_style(css("#e39a25"));
            g.fill_rect(w * 0.27, 0., w * 0.73, h);
            g.set_fill_style(css("#fff"));
            g.set_font(Font::new(station_font(false, "1"), 700, 78.));
            g.fill_text(&number, w * 0.075, h / 2. + 3., None);
            g.set_font(Font::new(station_font(false, EXIT), 600, 25.));
            g.fill_text(EXIT, w * 0.185, h * 0.4, Some(80.));
            g.set_font(Font::new(station_font(false, "Exit"), 500, 15.));
            g.fill_text("Exit", w * 0.185, h * 0.68, Some(80.));
            g.set_fill_style(css("#26252a"));
            g.set_font(Font::new(station_font(false, &name), 800, 56.));
            g.fill_text(&name, w * 0.53, h / 2. + 3., Some(w * 0.42));
            g.set_font(Font::new(station_font(false, &st.stop.en), 600, 17.));
            g.fill_text(&st.stop.en, w * 0.86, h / 2., Some(w * 0.24));
        });
        b.kit.sign(&name_of_key, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    key
}

pub fn u_line_street(b: &Batch, st: &Platform, lo: f64, hi: f64, a: f64, z: f64, base: f64) {
    let c = &b.course;
    let land = verge_land(c);
    let land = land.as_ref().and_then(|l| l.ground.as_ref());
    let ground = |d: f64, x: f64| {
        let p = c.frame(d);
        let q = x * c.layout_sign(d);
        land.map_or(p.y - 11., |g| g(p.x - p.dz * q, p.z + p.dx * q)) - p.y
    };
    let single = SINGLE.iter().find(|(code, _)| !WEB_LOOK && *code == st.stop.code).map(|(_, at)| *at);
    let listed = built(&c.line.code, &st.stop.name, "");
    for s in [-1., 1.] {
        let exit = if single.is_some() || c.dir * s > 0. { 1 } else { 2 };
        if exit == 2 && MAPPED.contains(&&*st.stop.code) || single.is_some_and(|[end, _]| end != c.dir * s) {
            continue;
        }
        let top = if s > 0. { z + 0.34 } else { a - 0.34 };
        let x = match single {
            Some([_, right]) => (lo + hi) / 2. - c.dir * right,
            None if s > 0. => hi - 1.35,
            None => lo + 1.35,
        };
        let wide = 2.3;
        let at = |t: f64| top + s * t;
        // Two passes settle the foot on ground that slopes along the street.
        let mut run = 8.;
        for _ in 0..2 {
            run = js::max(3., (base - ground(at(1.8 + run), x)) / 0.56);
        }
        let foot = ground(at(1.8 + run), x);
        let rise = base - foot;
        if !listed && (rise < 1.6 || rise > 9.) {
            continue;
        }
        b.quad(
            Mat::RUBBER,
            b.coord(top + s * 0.01, x - 1., base + 0.05),
            b.coord(top + s * 0.01, x + 1., base + 0.05),
            b.coord(top + s * 0.01, x + 1., base + 2.4),
            b.coord(top + s * 0.01, x - 1., base + 2.4),
            0x263036,
            1.,
        );
        b.box_(Mat::CEMENT, at(0.9), x, base - 0.14, wide + 0.3, 0.28, 1.84, 0xaeb0ae);
        let n = js::round(rise / 0.172);
        for i in js::range(0., n) {
            b.box_(
                Mat::CEMENT,
                at(1.8 + run * (i + 0.5) / n),
                x,
                base - rise * (i + 0.5) / n - 0.16,
                wide,
                0.32,
                run / n + 0.02,
                if i % 2. != 0. { 0x6f7070 } else { 0x7a7b7a },
            );
        }
        let line = |q: f64, y: f64, color: u32, r: f64, key: Mat| {
            b.rod(
                key,
                b.coord(at(0.), x + q, base + y),
                b.coord(at(1.8), x + q, base + y),
                r,
                color,
                if r < 0.05 { 0.05 } else { 0. },
            );
            b.rod(
                key,
                b.coord(at(1.8), x + q, base + y),
                b.coord(at(1.8 + run), x + q, foot + y),
                r,
                color,
                if r < 0.05 { 0.05 } else { 0. },
            );
        };
        let h = 2.55;
        for k in [-1., 1.] {
            let q = k * (wide / 2. + 0.08);
            line(q, -0.16, 0xb9bcbc, 0.17, Mat::CEMENT);
            for y in [0.35, 0.65, 0.95] {
                line(q, y, RAIL, 0.028, Mat::STEEL);
            }
            line(q, h, RAIL, 0.06, Mat::PAINT);
            for i in js::range_to(0., 6.) {
                let t = 1.8 + run * i / 6.;
                let y = base - rise * i / 6.;
                b.box_(Mat::PAINT, at(t), x + q, y + h / 2., 0.08, h, 0.08, RAIL);
            }
            b.box_(Mat::PAINT, at(0.1), x + q, base + h / 2., 0.08, h, 0.08, RAIL);
            if !WEB_LOOK {
                // Blue panes at the height of the head, all the way up (46005, 19051, 44717), over
                // a concrete string beside the steps.
                let pane = |t: f64, v: f64, y: f64, u: f64, low: f64, high: f64, key: Mat, color: u32| {
                    let p = [(t, y + low), (v, u + low), (v, u + high), (t, y + high)].map(|(t, y)| b.coord(at(t), x + q, y));
                    b.quad(key, p[0], p[1], p[2], p[3], color, 1.);
                    b.quad(key, p[3], p[2], p[1], p[0], color, 1.);
                };
                line(q, 1.75, RAIL, 0.03, Mat::PAINT);
                for (t, v, y, u) in [(0., 1.8, base, base), (1.8, 1.8 + run, base, foot)] {
                    pane(t, v, y, u, 1.75, h, Mat::GLASS, SKY);
                    pane(t, v, y, u, -0.42, 0.1, Mat::CEMENT, 0xb9bcbc);
                }
                continue;
            }
            // Blue glass beside the lowest steps.
            let e = 1.8 + run * 0.72;
            let f = base - rise * 0.72;
            let m = 1.8 + run;
            let p = [
                b.coord(at(e), x + q, f + 1.1),
                b.coord(at(m), x + q, foot + 1.1),
                b.coord(at(m), x + q, foot + h),
                b.coord(at(e), x + q, f + h),
            ];
            b.quad(Mat::GLASS, p[0], p[1], p[2], p[3], SKY, 1.);
            b.quad(Mat::GLASS, p[3], p[2], p[1], p[0], SKY, 1.);
        }
        // Translucent roof along the flight, then the framed head at the mouth.
        let roof = |t: f64, v: f64, y: f64, u: f64, color: u32| {
            let p = [
                b.coord(at(t), x - wide / 2. - 0.1, y),
                b.coord(at(v), x - wide / 2. - 0.1, u),
                b.coord(at(v), x + wide / 2. + 0.1, u),
                b.coord(at(t), x + wide / 2. + 0.1, y),
            ];
            b.quad(Mat::GLASS, p[0], p[1], p[2], p[3], color, 1.);
            b.quad(Mat::GLASS, p[3], p[2], p[1], p[0], color, 1.);
        };
        // Clear blue (46001, 46005, 25066).
        let sheet = if WEB_LOOK { 0xb9d3df } else { SKY };
        roof(0., 1.8, base + h + 0.05, base + h + 0.05, sheet);
        roof(1.8, 1.8 + run * 0.8, base + h + 0.05, base - rise * 0.8 + h + 0.05, sheet);
        let mouth = 1.8 + run + 0.9;
        let y = foot + h + 0.35;
        roof(1.8 + run * 0.62, mouth, y, y, SKY);
        for k in [-1., 1.] {
            b.box_(
                Mat::PAINT,
                at((1.8 + run * 0.62 + mouth) / 2.),
                x + k * (wide / 2. + 0.16),
                y,
                0.12,
                0.16,
                mouth - 1.8 - run * 0.62,
                0x6b7277,
            );
        }
        for i in js::range(0., 4.) {
            b.box_(
                Mat::PAINT,
                at(1.8 + run * 0.62 + (mouth - 1.8 - run * 0.62) * (i + 0.5) / 4.),
                x,
                y - 0.03,
                wide + 0.3,
                0.1,
                0.07,
                0x6b7277,
            );
        }
        b.box_(Mat::PAINT, at(mouth), x, y + 0.03, wide + 0.9, 0.62, 0.42, SLATE);
        for k in [-1., 1.] {
            b.box_(
                Mat::PAINT,
                at(mouth - 0.1),
                x + k * (wide / 2. + 0.16),
                (foot + y) / 2.,
                0.14,
                y - foot + 0.4,
                0.14,
                0x8f9699,
            );
        }
        b.face(
            plate(b, st, exit, false),
            at(mouth + 0.22),
            x,
            y + 0.03,
            wide + 0.86,
            0.59,
            if s > 0. { PI } else { 0. },
            WHITE,
            0.,
        );
        // Pole on the outer side of the mouth.
        let px = x + if x > (lo + hi) / 2. { 2.15 } else { -2.15 };
        let pd = at(mouth + 1.1);
        let g = ground(pd, px);
        b.box_(Mat::PAINT, pd, px, g + 1.65, 0.66, 3.7, 0.2, AMBER);
        for k in [-1., 1.] {
            b.face(
                plate(b, st, exit, true),
                pd + k * (0.105 + b.print_gap(pd)),
                px,
                g + 1.75,
                0.64,
                2.98,
                if k > 0. { PI } else { 0. },
                WHITE,
                0.,
            );
        }
    }
}

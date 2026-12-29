//! Name sheets of Eocheon, Yamok and Sari. These stations of 2020 have no blue
//! boards over the platform: a white upright sheet in an orange frame stands in
//! the windows of Eocheon (#2239) and hangs on the grey panels that close the
//! sides of the stairs at Yamok and Sari (#2240 and #42897, #2241 and #42896).
//!
//! The next station is on the right of every sheet, whichever way the trains
//! go. 0.86 × 1.2 m and the places along the platform are estimates.
use crate::canvas::{Pen, hex};
use crate::course::Platform;
use crate::js::{self, PI};
use crate::lines::Stop;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::sign_readings::reading;
use crate::scene::signs::Signs;
use crate::scene::station_plaques::{INK, Panel, WHITE, arrow, pill, spread, text};

const HALF: f64 = PI / 2.;
const WIDE: f64 = 0.86;
const HIGH: f64 = 1.2;
/// The flight up starts this far before the middle of the platform and is this long.
const FOOT: f64 = 7.8;
const RUN: f64 = 14.4;
/// Under the floor of the hall over the tracks.
const UNDER: f64 = 6.5;

pub fn has_sheets(line: &str, code: &str) -> bool {
    line == "Kd" && matches!(code, "K248" | "K249" | "K250")
}
pub fn panel(stop: &Stop) -> Panel {
    let stop = stop.clone();
    let paint = move |p: &Pen, _: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let first = |stop: &Stop| reading(&stop.name).split(' ').next().unwrap_or_default().to_string();
        let orange = hex(0xee9d26);
        p.set_fill_style(WHITE);
        p.fill_rect(0., 0., 688., 960.);
        p.set_fill_style(orange);
        p.fill_rect(14., 14., 660., 932.);
        p.set_fill_style(hex(0xf5f6f8));
        p.fill_rect(34., 34., 620., 548.);
        p.fill_rect(34., 602., 620., 324.);
        pill(p, 276., 68., 136., 136., 68., orange);
        text(p, &stop.code, 344., 138., 54., 118., INK, 600, false);
        text(p, &spread(&stop.name, " "), 344., 316., 132., 520., INK, 700, true);
        text(p, &stop.en, 344., 432., 58., 480., INK, 600, true);
        text(p, &first(&stop), 344., 508., 50., 300., INK, 500, true);
        for (stop, x, ahead) in [(prev, 176., false), (next, 512., true)] {
            let Some(stop) = stop else { continue };
            let (disc, ink) = if ahead { (orange, INK) } else { (hex(0xf6cf90), hex(0x9a9da2)) };
            // Hanyang University at Ansan carries the number of Line 4 as well.
            let both = stop.name == "한대앞";
            let at = if both { x - 36. } else { x };
            pill(p, at - 34., 632., 68., 68., 34., disc);
            text(p, &stop.code, at, 667., 25., 56., ink, 600, false);
            if both {
                pill(p, x + 2., 632., 68., 68., 34., hex(if ahead { 0x2f94cf } else { 0x9fcbe6 }));
                text(p, "449", x + 36., 667., 27., 56., if ahead { INK } else { WHITE }, 600, false);
            }
            text(p, &stop.name, x, 752., 60., 220., ink, 700, true);
            text(p, &stop.en.replace("University", "Univ."), x, 814., 28., 230., ink, 600, true);
            text(p, &if both { "漢大앞".to_string() } else { first(stop) }, x, 854., 25., 160., ink, 500, true);
        }
        if next.is_some() {
            arrow(p, 344., 752., 1., 96., INK);
        }
    };
    Panel::new(WIDE, HIGH, 688., 960., paint)
}

/// One sheet at `d`, `y` on a wall at `x` that faces the way of `o`.
fn sheet(b: &Batch, st: &Platform, labels: &Signs, d: f64, x: f64, y: f64, o: f64) {
    b.box_(Mat::STEEL, d, x + o * 0.015, y, 0.03, HIGH + 0.03, WIDE + 0.03, 0xc9ccce);
    b.face(labels.name_for(o == st.side), d, x + o * (0.036 + b.print_gap(d)), y, WIDE, HIGH, o * HALF, 0xffffff, 0.);
}

/// In every third window of Eocheon, above the sliding panes. `suin.rs` parts
/// the wall into bays of about 6.5 m, with a mullion in the middle of each.
pub fn in_windows(b: &Batch, st: &Platform, labels: &Signs, [a, z]: [f64; 2], wall: f64, fence: f64, f: f64) {
    let n = js::round((z - a) / 6.5);
    let bay = (z - a) / n;
    for i in js::upto(1., n - 1., 3.) {
        let d = a + (i + 0.5) * bay + 0.7;
        sheet(b, st, labels, d, wall - fence * 0.055, f + 1.95 + HIGH / 2., -fence);
    }
}

/// Grey panels on both sides of the flight at `x`, and a sheet on each side
/// that trains call at. `posts` are the columns beside the stairs.
pub fn beside_stairs(b: &Batch, st: &Platform, labels: &Signs, x: f64, f: f64, top: f64, fence: f64, posts: &[f64]) {
    let base = st.d - FOOT;
    let height = |q: f64| js::min(f + q * (top - f) + 1.04, UNDER);
    let grey = 0xb9bcbd;
    let joint = 0x85898b;
    let n = 16.;
    for o in [-1., 1.] {
        let near = x + o * 1.105;
        let far = near + o * 0.045;
        for i in js::range(0., n) {
            let (p, q) = (i / n, (i + 1.) / n);
            let (u, v) = (base + RUN * p, base + RUN * q);
            let (h, k) = (height(p), height(q));
            for side in [near, far] {
                let c = [b.coord(u, side, f), b.coord(v, side, f), b.coord(v, side, k), b.coord(u, side, h)];
                b.quad(Mat::BASE, c[0], c[1], c[2], c[3], grey, 1.6);
                b.quad(Mat::BASE, c[3], c[2], c[1], c[0], grey, 1.6);
            }
            let c = [b.coord(u, near, h), b.coord(v, near, k), b.coord(v, far, k), b.coord(u, far, h)];
            b.quad(Mat::STEEL, c[0], c[1], c[2], c[3], 0xc3c6c7, 1.);
            b.quad(Mat::STEEL, c[3], c[2], c[1], c[0], 0xc3c6c7, 1.);
            b.box_(Mat::BASE, u, far, (f + h) / 2., 0.008, h - f, 0.014, joint);
        }
        // The ends of the wall, and the courses of its panels.
        for q in [0., 1.] {
            b.box_(Mat::STEEL, base + RUN * q, (near + far) / 2., (f + height(q)) / 2., 0.055, height(q) - f, 0.03, 0xc3c6c7);
        }
        for h in js::upto(f + 0.95, UNDER - 0.2, 0.95) {
            let q = js::max(0., (h - f - 1.04) / (top - f));
            if q < 0.98 {
                b.box_(Mat::BASE, base + RUN * (1. + q) / 2., far, h, 0.008, 0.014, RUN * (1. - q), joint);
            }
        }
        b.box_(Mat::STEEL, base + RUN / 2., far, f + 0.07, 0.012, 0.14, RUN, 0x6f7375);
        if o == fence {
            continue;
        }
        // Where the wall is tall enough, as far from the columns as it goes.
        let clear = |d: f64| posts.iter().map(|p| js::abs(p - d)).fold(f64::INFINITY, js::min);
        let mut d = base + RUN * 0.36;
        for q in js::through(0.36, 0.8, 0.04) {
            let at = base + RUN * q;
            if clear(at) > clear(d) + 0.01 {
                d = at;
            }
        }
        sheet(b, st, labels, d, far, f + 1.75, o);
    }
}

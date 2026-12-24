//! src/scene/stations/ui.ts
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const UI_EXIT: Mat = mat("ui-exit");

// Fittings shared by all thirteen stations of the Ui-Sinseol Line, opened
// together in 2017. Hwagye, Samyang Sageori and April 19th National Cemetery
// photographs are listed in docs/seoul-station-survey.md. Sizes are read off
// the screen doors.
/// Charcoal fascia between the door heads and the ceiling, leaning out over
/// the queue. `s` points from the track to the platform.
pub fn ui_fascia(b: &Batch, a: f64, z: f64, x: f64, s: f64, low: f64, high: f64) {
    if high < low + 0.1 {
        return;
    }
    let near = x + s * 0.122;
    let far = x + s * 0.44;
    let back = x - s * 0.12;
    b.sweep(Mat::BASE, a, z, &[P(back, low), P(back, high)], 0x3f4549, 1.4, 3.2);
    b.sweep(Mat::BASE, a, z, &[P3(near, low - 0.01, 0.95), P3(far, high, 1.35)], 0x50585d, 1.4, 3.2);
    for d in js::upto(a + 1.45, z, 2.9) {
        b.sweep(Mat::BASE, d - 0.006, d + 0.006, &[P(near + s * 0.003, low - 0.012), P(far + s * 0.003, high - 0.002)], 0x2b2f32, 1., 3.2);
    }
}
/// Granite flight against the side wall (photographs 7188, 7213, 21429). The
/// track side has clear glass whose cut edges look green, the wall a plain
/// handrail. A charcoal post with a yellow field marks the way out. `s` points
/// from the wall to the track. They end at the ceiling, or `more` treads on.
pub fn ui_stairs(b: &Batch, d: f64, wall: f64, f: f64, ceiling: f64, s: f64, more: f64) {
    let low = js::ceil((ceiling - f) / 0.157);
    let count = low + more;
    let width = 2.;
    let x = wall + s * (0.06 + width / 2.);
    let e = d + count * 0.292;
    let y = if more != 0. { f + count * 0.157 } else { ceiling };
    for j in js::range(0., count) {
        let h = (j + 1.) * 0.157;
        b.box_(Mat::BASE, d + j * 0.292, x, f + h / 2., width, h, 0.294, 0x9f9e9b);
        b.box_(Mat::BASE, d + j * 0.292 - 0.13, x, f + h - 0.012, width + 0.004, 0.03, 0.05, 0xb7b6b2);
    }
    b.sweep(Mat::BUMPS, d - 0.95, d - 0.35, &[P(x - width / 2., f + 0.017), P(x + width / 2., f + 0.017)], 0xf4e2b4, 0.3, 2.);
    let rail = wall + s * (0.08 + width);
    b.rod(Mat::BASE, b.coord(d, rail, f - 0.02), b.coord(e, rail, y - 0.02), 0.17, 0xc9cac8, 0.056);
    b.rod(Mat::GLASS, b.coord(d, rail, f + 0.62), b.coord(e, rail, y + 0.62), 0.62, 0xd9ebe4, 0.02);
    b.rod(Mat::PAINT, b.coord(d, rail, f + 0.945), b.coord(e, rail, y + 0.945), 0.022, 0x8fc4ae, 0.024);
    let n = js::ceil((e - d) / 1.15);
    for i in js::range_to(0., n) {
        let t = i / n;
        b.box_(Mat::STEEL, d + (e - d) * t, rail, f + (y - f) * t + 0.5, 0.034, 1., 0.045, 0xb9bebf);
    }
    for q in [rail - s * 0.09, wall + s * 0.1] {
        b.rod(Mat::STEEL, b.coord(d - 0.2, q, f + 0.86), b.coord(e, q, y + 0.95), 0.045, 0xd3d6d7, 0.);
    }
    // The post stands clear of the lane beside the rail.
    let (post, at) = (rail - s * 0.02, d - 0.42);
    b.box_(Mat::BASE, at, post, f + 0.95, 0.17, 1.9, 0.17, 0x33363a);
    b.face(UI_EXIT, at - 0.088, post, f + 1.3, 0.165, 0.8, 0., WHITE, 0.);
    b.face(UI_EXIT, at + 0.088, post, f + 1.3, 0.165, 0.8, PI, WHITE, 0.);
    b.face(UI_EXIT, at, post + s * 0.088, f + 1.3, 0.165, 0.8, s * HALF, WHITE, 0.);
    b.face(mat("ui-way"), d - 1.5, wall + s * 0.02, f + 1.45, 0.82, 2.5, s * HALF, WHITE, 0.);
}
/// Ceiling lamps (photographs 962, 408, 964, 1004). Twin tubes run beside the
/// doors. Behind them short tubes lie across the walk, or square panels at
/// Sungshin Women's University (30050). `gap` is the stretch over the stairs.
#[allow(clippy::too_many_arguments)]
pub fn ui_lamps(b: &Batch, [a, z]: [f64; 2], first: f64, x: f64, y: f64, doors: bool, square: bool, gap: Option<[f64; 2]>) {
    if doors {
        let case = [P(x - 0.27, y - 0.03), P(x - 0.27, y + 0.091), P(x + 0.27, y + 0.091), P(x + 0.27, y - 0.03)];
        // Where the ceiling is open the row goes on under the hall (ui_atrium.rs).
        match gap {
            Some([from, to]) => {
                b.sweep(Mat::STEEL, a, from, &case, 0x9a9fa1, 1., 3.2);
                b.sweep(Mat::STEEL, to, z, &case, 0x9a9fa1, 1., 3.2);
            }
            None => b.sweep(Mat::STEEL, a, z, &case, 0x9a9fa1, 1., 3.2),
        }
        for q in [-0.17, 0.17] {
            for d in js::upto(first, z - 1.16, 2.8) {
                if gap.is_none_or(|[from, to]| d + 1.38 < from || d - 1.38 > to) {
                    b.box_(Mat::LAMP, d, x + q, y, 0.115, 0.072, 2.76, 0xe4eeff);
                }
            }
        }
        return;
    }
    let (w, l) = if square { (0.6, 0.6) } else { (1.2, 0.16) };
    for d in js::upto(first + 0.7, z - 1., 4.2) {
        if gap.is_some_and(|[from, to]| d > from && d < to) {
            continue;
        }
        b.box_(Mat::STEEL, d, x, y + 0.1, w + 0.06, 0.12, l + 0.06, 0xb9bdbe);
        b.box_(Mat::LAMP, d, x, y + 0.036, w, 0.034, l, 0xe8f0ff);
    }
    if square {
        return;
    }
    // Square louvres in the panels between the short lamps, one for every other
    // gap (965, 964). The ceiling lies .26 m above the row.
    for d in js::upto(first + 2.8, z - 1., 8.4) {
        if gap.is_some_and(|[from, to]| d > from - 0.4 && d < to + 0.4) {
            continue;
        }
        b.box_(Mat::BASE, d, x, y + 0.243, 0.6, 0.03, 0.6, 0xd3d5d4);
        for i in js::range_to(-2., 2.) {
            b.box_(Mat::RUBBER, d + i * 0.1, x, y + 0.227, 0.46, 0.004, 0.045, 0x55595b);
        }
    }
}

/// Off-white fire cabinet let into the side wall (photograph 965): bell and
/// call button above, a plain door with a dark pull below.
pub fn ui_hydrant(b: &Batch, d: f64, wall: f64, f: f64) {
    let x = wall + 0.05;
    let front = x + 0.052;
    b.box_(Mat::BASE, d, x, f + 0.84, 0.1, 1.42, 1.3, 0xdeddd6);
    b.box_(Mat::BASE, d, front, f + 1.02, 0.004, 0.012, 1.24, 0x8b8c88);
    b.box_(Mat::BASE, d + 0.5, front + 0.004, f + 0.62, 0.016, 0.2, 0.05, 0x3d4244);
    b.box_(Mat::PAINT, d - 0.3, front + 0.012, f + 1.29, 0.03, 0.17, 0.17, 0xb5281f);
    b.box_(Mat::PAINT, d, front + 0.008, f + 1.31, 0.02, 0.075, 0.13, 0xc23a2c);
    b.box_(Mat::BASE, d + 0.42, front + 0.006, f + 1.29, 0.014, 0.2, 0.13, 0x33383b);
}

/// Timber slab between two charcoal end panels, with two low arm rests.
pub fn ui_bench(b: &Batch, d: f64, x: f64, f: f64, wood: u32) {
    b.box_(Mat::PAINT, d, x, f + 0.425, 0.46, 0.09, 1.8, wood);
    for o in [-1., 1.] {
        b.box_(Mat::BASE, d + o * 0.85, x, f + 0.19, 0.46, 0.38, 0.1, 0x44484b);
        for q in [-0.15, 0.15] {
            b.box_(Mat::STEEL, d + o * 0.3, x + q, f + 0.495, 0.022, 0.06, 0.03, 0xc3c7c8);
        }
        b.box_(Mat::STEEL, d + o * 0.3, x, f + 0.53, 0.32, 0.022, 0.03, 0xc3c7c8);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.3, 3., 0., 0xffffff, -HALF);
}

/// A flat yellow strip behind the studs: pairs of arrows lead in from both
/// ends and three point out of the doorway, above the guide blocks.
pub fn ui_marks(b: &Batch, positions: &[f64], edge: f64, s: f64, f: f64, width: f64) {
    let near = edge + s * 0.765;
    let far = edge + s * 1.065;
    let h = f + 0.017;
    let half = width / 2. + 0.32;
    for &d in positions {
        b.sweep(Mat::PAINT, d - half, d + half, &[P(near, h), P(far, h)], 0xe3a52b, 1., 2.);
        b.sweep(Mat::BUMPS, d - 0.15, d + 0.15, &[P(far, h), P(far + s * 0.9, h)], 0xf4e2b4, 0.3, 2.);
        let arrow = |at: f64, along: f64, away: f64| {
            // Unit heading in the strip, then its normal.
            let n = js::hypot(&[along, away]);
            let u = along / n;
            let v = away / n;
            let x = (near + far) / 2.;
            let p = |q: f64, r: f64| b.coord(at + u * q - v * r, x + s * (v * q + u * r), h + 0.004);
            b.quad(Mat::BASE, p(-0.09, -0.014), p(-0.09, 0.014), p(0.05, 0.014), p(0.05, -0.014), 0x242322, 1.);
            b.quad(Mat::BASE, p(0.02, -0.05), p(0.02, 0.05), p(0.09, 0.004), p(0.09, -0.004), 0x242322, 1.);
        };
        for o in [-1., 1.] {
            for k in [0.12, 0.34] {
                arrow(d + o * (half - k), -o, -0.75);
            }
        }
        for k in [-0.22, 0., 0.22] {
            arrow(d + k, 0., 1.);
        }
    }
}

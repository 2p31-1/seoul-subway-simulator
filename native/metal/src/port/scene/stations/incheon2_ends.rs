//! The ends of the raised platforms of Incheon Line 2.
//!
//! Front views D0nF5q4J4-s 786, 840, 2976 and 3021 s and CzhLxpfevx8 816 and
//! 882 s (Geomam, Geombawi and Incheon Grand Park): past the last screen door
//! a narrow walk goes on beside the track behind a railing with upright bars.
//! The panelled wall of the building stands back behind the walk, which ends
//! in front of the building with a few steps down to the track. Geomam has
//! pale green tiles on the walls (#19365), the others white panels. All sizes
//! are estimates; that both ends of each station are alike is one as well.
use super::incheon2_underground::Lateral;
use crate::geom::Color;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

/// How far the walk goes on past the front of the building.
pub const PAST: f64 = 0.9;
const RAIL: u32 = 0xc4c8c9;
const PANEL: u32 = 0xdcdedb;
const TREADS: f64 = 6.;
const GOING: f64 = 0.2;
/// The bottom of the steps, on the bed of the track.
const BED: f64 = -0.41;

/// The passage side of the end walls, from the middle of the own track. It
/// clears the parapet, whose outer face is at 2.78 m.
pub fn set_back(edge: f64) -> f64 {
    js::max(edge + 1.2, 2.8)
}
/// Where the steps end, measured from the front of the building.
pub fn reach() -> f64 {
    PAST + TREADS * GOING
}

pub struct EndWalk<'a> {
    /// The end of the platform and the front of the building.
    pub d: f64,
    pub skin: f64,
    pub x: Lateral<'a>,
    /// -1 or 1, the side of the station.
    pub s: f64,
    /// The platform edge, the passage side of the wall and the outer wall.
    pub edge: f64,
    pub back: f64,
    pub wall: f64,
    pub f: f64,
    pub ceiling: &'a dyn Fn(f64) -> f64,
    pub tiled: bool,
}

pub fn end_walk(b: &Batch, w: &EndWalk) {
    let &EndWalk { d, skin, x, s, edge, back, wall, f, ceiling, tiled } = w;
    let out = js::sign(skin - d);
    let tip = skin + out * PAST;
    let span = |p: f64, q: f64| (js::min(p, q), js::max(p, q));
    // The floor inside the building, and the walk past its front.
    for (p, q, to) in [(d, skin, wall), (skin, tip, back)] {
        let (lo, hi) = span(p, q);
        let slab = [P(x(edge + 0.1), f - 0.28), P(x(edge), f - 0.2), P(x(edge), f), P(x(to), f), P(x(to), f - 0.28), P(x(edge + 0.1), f - 0.28)];
        b.sweep(Mat::CEMENT, lo, hi, &slab, 0x9a9c97, 2., 3.2);
    }
    let (lo, hi) = span(d, skin);
    b.sweep(Mat::CEMENT, lo, hi, &[P(x(edge + 0.14), BED), P(x(edge + 0.14), f - 0.26)], 0xa4a39d, 2., 3.2);
    b.box_(Mat::CEMENT, tip - out * 0.14, x(edge + 0.57), (f - 0.28 + BED) / 2., 0.86, f - 0.28 - BED, 0.2, 0x92938e);

    // The wall across the platform and the one beside the walk.
    let (key, color, tile): (Mat, Color, f64) = if tiled { (mat("square-tile"), tint(0xa3c9b8, 2.6), 2.) } else { (Mat::BASE, tint(PANEL, 1.), 1.) };
    let at = d + out * 0.04;
    let corner = |u: f64, h: f64| b.coord(at, x(u), h);
    let (p, q) = if (out < 0.) == (s > 0.) { (back, wall) } else { (wall, back) };
    b.quad(key, corner(p, f), corner(q, f), corner(q, ceiling(q)), corner(p, ceiling(p)), color, tile);
    let (lo, hi) = span(at, skin);
    b.sweep(key, lo, hi, &[P(x(back), f), P(x(back), ceiling(back))], color, tile, 3.2);
    if !tiled {
        for h in js::upto(f + 0.96, ceiling(wall), 0.96) {
            b.box_(Mat::STEEL, at - out * 0.004, x((back + wall) / 2.), h, wall - back, 0.016, 0.012, 0x8b9291);
            b.box_(Mat::STEEL, (at + skin) / 2., x(back - 0.004), h, 0.012, 0.016, hi - lo, 0x8b9291);
        }
    }
    b.box_(Mat::RUBBER, at - out * 0.006, x((back + wall) / 2.), f + 0.06, wall - back, 0.12, 0.012, 0x2c2e30);

    // The screens turn to the wall with a service door under their white head.
    let (from, mid, wide) = (edge + 0.3, (edge + 0.3 + back) / 2., back - edge - 0.3);
    b.box_(Mat::PAINT, at, x(mid), f + 2.61, wide, 0.68, 0.16, 0xe3e5e4);
    b.box_(Mat::GLASS, at, x(mid), f + 1.17, wide - 0.1, 2.14, 0.03, 0x6d7f82);
    for u in [from + 0.03, back - 0.05] {
        b.box_(Mat::PAINT, at, x(u), f + 1.14, 0.07, 2.28, 0.09, 0x8f9598);
    }
    b.box_(Mat::PAINT, at, x(mid), f + 0.08, wide, 0.16, 0.08, 0x8f9598);
    b.box_(Mat::CHROME, at - out * 0.05, x(mid), f + 1.02, wide - 0.22, 0.04, 0.03, 0xc9cccd);

    // The railing along the edge, across the end and back to the building.
    let top = f + 1.12;
    let stairs = [edge + 0.32, edge + 0.94];
    let bar = |d: f64, u: f64| b.box_(Mat::STEEL, d, x(u), (f + 0.1 + top) / 2., 0.018, top - f - 0.1, 0.018, RAIL);
    let post = |d: f64, u: f64| b.box_(Mat::STEEL, d, x(u), (f + top) / 2., 0.045, top - f, 0.045, RAIL);
    let ahead = |u: f64, p: f64, q: f64| {
        let (lo, hi) = span(p, q);
        for h in [f + 0.1, top] {
            b.box_(Mat::STEEL, (lo + hi) / 2., x(u), h, 0.04, 0.04, hi - lo, RAIL);
        }
        let n = js::ceil((hi - lo) / 0.12);
        for i in js::range(1., n) {
            bar(lo + (hi - lo) * i / n, u);
        }
    };
    let across = |d: f64, u: f64, v: f64| {
        for h in [f + 0.1, top] {
            b.box_(Mat::STEEL, d, x((u + v) / 2.), h, v - u, 0.04, 0.04, RAIL);
        }
        let n = js::ceil((v - u) / 0.12);
        for i in js::range(1., n) {
            bar(d, u + (v - u) * i / n);
        }
    };
    let (near, far, end) = (edge + 0.12, back - 0.05, tip - out * 0.04);
    ahead(near, d + out * 0.16, end);
    ahead(far, skin + out * 0.12, end);
    across(end, stairs[1], far);
    across(end, near, stairs[0]);
    for (d, u) in [(d + out * 0.16, near), (skin, near), (end, near), (end, stairs[0]), (end, stairs[1]), (end, far)] {
        post(d, u);
    }

    // Open steel steps with a handrail on either side.
    let rise = (f - BED) / (TREADS + 1.);
    let along = |i: f64| tip + out * GOING * i;
    for i in js::range(0., TREADS) {
        b.box_(Mat::STEEL, along(i + 0.5), x((stairs[0] + stairs[1]) / 2.), f - rise * (i + 1.) - 0.02, stairs[1] - stairs[0], 0.04, GOING + 0.02, 0xa9adad);
    }
    let foot = along(TREADS);
    for u in stairs {
        b.rod(Mat::STEEL, b.coord(tip, x(u), f - 0.12), b.coord(foot, x(u), BED + 0.1), 0.03, RAIL, 0.14);
        b.rod(Mat::STEEL, b.coord(end, x(u), top), b.coord(foot, x(u), BED + 1.), 0.022, RAIL, 0.);
        b.box_(Mat::STEEL, foot, x(u), BED + 0.5, 0.04, 1., 0.04, RAIL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_steps_stay_beside_the_train() {
        // The third rail comes back 7 m past the platform; the wall stands at
        // most 2.7 m past it.
        assert!(2.7 + reach() < 7.);
        // Coaches are 2.65 m wide. The steps lie between them and the parapet.
        let edge = 2.65 / 2. + 0.088;
        assert!(edge + 0.94 + 0.03 < 2.43 && edge + 0.32 > 1.4);
        assert!(set_back(edge) >= 2.8);
    }
}

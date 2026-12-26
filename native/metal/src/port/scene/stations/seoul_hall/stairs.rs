//! Open stair heads, with a separate escalator on each side of the south
//! 7/8 flight. The paired returns and intermediate fixed stair are visible
//! together in the October 2025 concourse view. Dimensions are estimates.
//! The main-line builder owns the fixed stairs, inclined rails and landing.

use super::*;

const LAND: f64 = RUN + 1.6;
const TRACK: f64 = (DOUBLE + HALF) * 0.5;
const PANEL: f64 = 0.80;
const CHEEK: f64 = 0.12;
const CLEAR: f64 = PANEL * 2. - CHEEK;
const SKIN: f64 = 0.016;
const RETURN: f64 = 0.36;
const RAIL: u32 = 0xb9c3c4;
const BELT: u32 = 0x232625;

/// t increases uphill, independently of whether the exit faces north or south.
/// Only the cut edges and tactile paving follow the slope of the concourse.
#[derive(Clone, Copy)]
struct Access {
    x: f64,
    foot: f64,
    way: f64,
    floor: f64,
    grade: f64,
}

impl Access {
    fn point(self, u: f64, y: f64, t: f64) -> Point {
        [self.x + u, y, self.foot + self.way * t]
    }

    fn deck(self, u: f64, h: f64, t: f64) -> Point {
        self.point(u, DECK + h + self.grade * self.way * (t - LAND), t)
    }

    fn throat(self, [a, b]: [f64; 2]) -> f64 {
        let edge = if self.way > 0. { a } else { b };
        (edge - self.foot) * self.way
    }

    /// Square-cut sloping panels. Their vertical ends meet the level apron
    /// on the same plane, even on a tall flight.
    fn slope(self, s: &Site<'_>, mat: Mat, u: f64, h: f64, [w, d]: [f64; 2], color: u32) {
        let p = self.point(u, (DECK + self.floor) * 0.5 + h, RUN * 0.5);
        s.solid(mat, p, [v3(w, 0., 0.), v3(0., d, 0.), v3(0., (DECK - self.floor) * self.way, RUN)], color);
    }
}

// The three glazed sides guard the drop from the upper floor. No transverse
// rail, cladding or lintel is drawn across the exit end of the opening.
fn guard(s: &Site<'_>, f: Access, [u, t]: [f64; 2], [v, q]: [f64; 2]) {
    let p = |h: f64| f.deck(u, h, t);
    let r = |h: f64| f.deck(v, h, q);
    s.bar(Mat::STEEL, p(0.065), r(0.065), 0.13, 0.13, 0x7f8b8d);
    s.bar(Mat::GLASS, p(0.59), r(0.59), 0.026, 0.92, 0xb0ccc4);
    for h in [0.56, 1.05] {
        s.bar(Mat::STEEL, p(h), r(h), 0.081, 0.062, RAIL);
    }
    let count = (u - v).hypot(t - q).ceil() as i32;
    for i in 1..count {
        let k = f64::from(i) / f64::from(count);
        s.block(Mat::STEEL, f.deck(u + k * (v - u), 0.59, t + k * (q - t)), [0.057, 1., 0.057], RAIL);
    }
}

fn surround(s: &Site<'_>, f: Access, half: f64, start: f64) {
    // Line the inside of the exposed slab. This skin uses only 16 mm
    // of the clearance between the apron and the deck.
    let skin = Site { shear: s.grade, ..*s };
    let section = DECK - SOFFIT;
    let lip = half + 0.075;
    for side in [-1., 1.] {
        skin.block(
            Mat::BASE,
            f.deck(side * (half - SKIN * 0.5), -section * 0.5, (start + LAND) * 0.5),
            [SKIN, section, LAND - start],
            0xb2b9b8,
        );
        guard(s, f, [side * lip, start - 0.075], [side * lip, LAND]);
        for t in [start - 0.075, LAND - 0.03] {
            s.block(Mat::STEEL, f.deck(side * lip, 0.59, t), [0.057, 1., 0.057], RAIL);
        }
    }
    skin.block(Mat::BASE, f.deck(0., -section * 0.5, start + SKIN * 0.5), [(half - SKIN) * 2., section, SKIN], 0xb2b9b8);
    // Close the exposed underside of the threshold. Its highest point is
    // flush with the underside of the original 100 mm landing.
    let side = half * f.way;
    let edge = |u, h| f.point(u, h, LAND);
    s.quad(Mat::BASE, [edge(-side, SOFFIT), edge(-side, DECK - 0.1), edge(side, DECK - 0.1), edge(side, SOFFIT)], 0xb2b9b8);
    guard(s, f, [-lip, start - 0.075], [lip, start - 0.075]);
}

// A continuous yellow crossing strip with a short branch into the hall.
// Put the upper face above the polished surface and wind it upwards for
// both directions of travel.
fn guidance(s: &Site<'_>, f: Access, half: f64) {
    for (w, lo, hi) in [(half - 0.20, 0.18, 0.48), (0.15, 0.48, 1.)] {
        let (a, b) = if f.way > 0. { (lo, hi) } else { (hi, lo) };
        let point = |u, t| f.deck(u, 0.009, LAND + t);
        s.quad(Mat::BUMPS, [point(-w, a), point(-w, b), point(w, b), point(w, a)], 0xd7b651);
    }
}

fn fixed(s: &Site<'_>, f: Access, side: f64) {
    let rail = side * (STAIR_WIDTH * 0.5 + 0.08);
    let trim = side * (STAIR_WIDTH * 0.5 + 0.01);
    let end = RUN + 1.20;
    // Close the two small slots alongside the original landing.
    let width = HALF - STAIR_WIDTH * 0.5 - if s.escalator { 0. } else { SKIN };
    s.block(Mat::GRANITE, f.point(side * (STAIR_WIDTH + width) * 0.5, DECK - 0.05, RUN + 0.80), [width, 0.10, 1.60], 0xb9b7b0);
    s.block(Mat::STEEL, f.point(rail, DECK + 0.50, end), [0.07, 1., 0.07], RAIL);
    s.block(Mat::STEEL, f.point(rail, DECK + 1., (RUN + end) * 0.5), [0.07, 0.07, end - RUN], RAIL);
    s.detail(f.point(rail, DECK, RUN), |s| {
        // Retain the pale original side panel and face it with three
        // horizontal stainless rails, joined to the existing top rail.
        for h in [0.26, 0.51, 0.76] {
            f.slope(s, Mat::STEEL, trim, h, [0.018, 0.035], RAIL);
            s.block(Mat::STEEL, f.point(rail, DECK + h, (RUN + end) * 0.5), [0.04, 0.04, end - RUN], RAIL);
        }
        for i in 1..=14 {
            let k = f64::from(i) / 14.;
            let y = f.floor + (DECK - f.floor) * k;
            s.block(Mat::STEEL, f.point(rail, y + 0.5, RUN * k), [0.048, 1., 0.048], RAIL);
            s.block(Mat::STEEL, f.point(trim, y + 0.42, RUN * k), [0.019, 0.73, 0.033], 0x919c9d);
        }
    });
}

// The handrail wraps around the two return drums. Model both ends in the
// travel plane. Neither one crosses the upper tactile strip.
fn turn(f: Access, u: f64, upper: bool, i: i32) -> Point {
    let angle = std::f64::consts::PI * f64::from(i) / 10.;
    let (t, sign, y) = if upper { (RUN + 1., 1., DECK) } else { (0., -1., f.floor) };
    f.point(u, y + 1. - RETURN + RETURN * angle.cos(), t + sign * RETURN * angle.sin())
}

fn skirt(s: &Site<'_>, f: Access, u: f64) {
    for (mat, h, w, d, color) in
        [(Mat::STEEL, 0.01, CHEEK, 0.62, 0x869394), (Mat::GLASS, 0.65, 0.046, 0.66, 0xb7c5c0), (Mat::BASE, 1., 0.092, 0.076, BELT)]
    {
        f.slope(s, mat, u, h, [w, d], color);
        s.block(mat, f.point(u, DECK + h, RUN + 0.5), [w, d, 1.], color);
    }
    for upper in [false, true] {
        let (t, y) = if upper { (RUN + 1., DECK) } else { (0., f.floor) };
        // The end shoe continues down to the platform or the metal apron.
        s.block(Mat::STEEL, f.point(u, y + 0.14, t), [CHEEK - 0.008, 0.28, 0.40], 0x647071);
        for i in 0..10 {
            s.bar(Mat::BASE, turn(f, u, upper, i), turn(f, u, upper, i + 1), 0.092, 0.076, BELT);
        }
    }
}

fn escalator(s: &Site<'_>, f: Access, u: f64) {
    // Fixed representation. Match the main stair tread stations so that
    // its dynamically extended opening clears the adjacent flights too.
    let n = step_count(DECK - f.floor);
    let rise = (DECK - f.floor) / n as f64;
    let pitch = RUN / n as f64;
    f.slope(s, Mat::STEEL, u, -0.20, [1.68, 0.31], 0x778385);
    for i in 0..n {
        let p = f.point(u, f.floor + (i as f64 + 0.5) * rise - 0.065, (i as f64 + 0.5) * pitch);
        s.block(Mat::BASE, p, [CLEAR, rise + 0.13, pitch], 0x42494b);
    }
    let lip = (HALF + DOUBLE - SKIN) * 0.5 * u.signum();
    s.block(Mat::STEEL, f.point(lip, DECK - 0.14, RUN + 0.8), [DOUBLE - HALF - SKIN, 0.28, 1.6], 0x929b9c);
    for side in [-1., 1.] {
        skirt(s, f, u + side * PANEL);
    }
    s.detail(f.point(u, DECK, RUN), |s| {
        for i in 0..n {
            let y = f.floor + (i + 1) as f64 * rise;
            let t = i as f64 * pitch;
            let q = |du, dt| f.point(u + du, y + 0.004, t + dt);
            let w = CLEAR * 0.5 - 0.024;
            let (lo, hi) = if f.way > 0. { (0.012, 0.032) } else { (0.032, 0.012) };
            s.quad(Mat::PAINT, [q(-w, lo), q(-w, hi), q(w, hi), q(w, lo)], 0xc9ad54);
        }
        for i in -5..=5 {
            s.block(Mat::STEEL, f.point(u + f64::from(i) * 0.125, DECK + 0.002, RUN + 0.86), [0.014, 0.004, 1.32], 0x687073);
        }
        for i in 1..12 {
            let k = f64::from(i) / 12.;
            let y = f.floor + k * (DECK - f.floor);
            for side in [-1., 1.] {
                s.block(Mat::STEEL, f.point(u + side * PANEL, y + 0.65, k * RUN), [0.053, 0.67, 0.023], RAIL);
            }
        }
    });
}

pub(super) fn draw(s: &Site<'_>, x: f64, [foot, way]: [f64; 2], well: [f64; 2]) {
    let f = Access { x, foot, way, floor: s.floor, grade: s.grade };
    let half = if s.escalator { DOUBLE } else { HALF };
    surround(s, f, half, f.throat(well));
    guidance(s, f, half);
    for side in [-1., 1.] {
        fixed(s, f, side);
        if s.escalator {
            escalator(s, f, side * TRACK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(foot: f64, way: f64) -> Access {
        Access { x: -636.81322580645, foot, way, floor: -1.757, grade: -0.0152 }
    }

    #[test]
    fn stair_egress_tracks_both_extended_openings() {
        for (f, hole, exit) in [(sample(1240., 1.), [1244.1, 1256.], 1256.), (sample(1446., -1.), [1430., 1441.9], 1430.)] {
            let start = f.throat(hole);
            assert!((start - 4.1).abs() < 1e-9);
            assert_eq!(f.deck(0., 0., LAND), [f.x, DECK, exit]);
            assert_eq!(exit, landing([f.foot, f.way]));
            for t in [start, LAND, LAND + 1.] {
                let [_, y, z] = f.deck(0., 0., t);
                assert!((y - DECK - (z - exit) * f.grade).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn paired_escalators_clear_stair_skins_and_exit() {
        let f = sample(1446., -1.);
        let inside = TRACK - PANEL - CHEEK * 0.5;
        let outside = TRACK + PANEL + CHEEK * 0.5;
        assert!(inside >= HALF + 0.02);
        assert!(outside <= DOUBLE - SKIN - 0.02);
        assert!((CLEAR - 1.48).abs() < 1e-10);
        for side in [-1., 1.] {
            for panel in [-PANEL, PANEL] {
                let u = side * TRACK + panel;
                for upper in [false, true] {
                    for i in 0..=10 {
                        let [x, y, z] = turn(f, u, upper, i);
                        let t = (z - f.foot) * f.way;
                        assert!((x - f.x).abs() - 0.046 > HALF);
                        assert!((x - f.x).abs() + 0.046 < DOUBLE - SKIN);
                        assert!((-0.4..LAND - 0.2).contains(&t));
                        assert!(y > if upper { DECK + 0.23 } else { f.floor + 0.23 });
                    }
                }
            }
        }
    }
}

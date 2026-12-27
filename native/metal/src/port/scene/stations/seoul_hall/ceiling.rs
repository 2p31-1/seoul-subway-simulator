//! Underside of the concourse. Photos 19680, 26709 and the platform view
//! ff1c6eb9cc show ribbed lining above the islands and short white lights
//! in darker runners. Lamp pitch and mounting heights are estimates.
use super::*;

const CHANNEL: f64 = 0.28;
const DEPTH: f64 = 0.19;
const LIP: f64 = SOFFIT - DEPTH + 0.006;
const LENS: f64 = SOFFIT - 0.234;
const RADIUS: f64 = 0.09;
const LINER: f64 = SOFFIT - 0.055;
const IRON: u32 = 0x46494b;

/// The lamps follow the tactile line, inboard of the edge. The minimum
/// offset also keeps the two suspension rods of each platform sign clear.
fn runners(rows: Rows, z: f64) -> [f64; 2] {
    let [l, r] = edges(rows, z);
    let x = (l + r) / 2.;
    let d = ((r - l) / 2. - 0.94).max(1.65);
    [x - d, x + d]
}

/// Clip to the roofed part of the island and keep each bend in its edges.
/// South of the concourse only the narrow transverse bridge has a soffit.
fn spans(rows: Rows, [north, open, end]: [f64; 3], mut visit: impl FnMut(f64, f64, bool)) {
    let [a, b] = BRIDGE;
    for pair in rows.windows(2) {
        for (start, stop, covered) in [(north, open, true), (open, a, false), (a, b, true), (b, end, false)] {
            let p = pair[0][0].max(start);
            let q = pair[1][0].min(stop);
            if q > p {
                let n = ((q - p) / 20.).ceil() as i32;
                let cut = |k| p + (q - p) * f64::from(k) / f64::from(n);
                for k in 0..n {
                    visit(cut(k), cut(k + 1), covered);
                }
            }
        }
    }
}

/// Inner edge of the lining. Reserve the entire opening and stair-head
/// trim, including the extra flights at roads 7/8. Beyond the stairs the
/// middle strip stays clear for columns, X braces and sign hangers.
fn inset(x: f64, side: f64, [a, b]: [f64; 2], wells: &[Point], wide: bool) -> f64 {
    let mut edge = x + side * 1.38;
    for &[cx, p, q] in wells {
        if a >= q + 1.1 || b <= p - 1.1 || (x - cx).abs() > 3. {
            continue;
        }
        let keep = if wide && p >= BRIDGE[0] { DOUBLE + 0.60 } else { HALF + 0.55 };
        let limit = cx + side * keep;
        if side * (limit - edge) > 0. {
            edge = limit;
        }
    }
    edge
}

fn lining(s: &Site<'_>, [a, b]: [f64; 2], [w0, e0]: [f64; 2], [w1, e1]: [f64; 2]) {
    let face = |w: f64, e: f64, z: f64| [[w, LINER, z], [e, LINER, z]];
    let ([nw, ne], [sw, se]) = (face(w0, e0, a), face(w1, e1, b));
    s.quad(Mat::BASE, [nw, ne, se, sw], 0xc5c3bc);
    // Return the outer edges to the deck. Adjacent panels share a seam.
    for [u, v] in [[nw, sw], [se, ne]] {
        let top = |[x, _, z]: Point| [x, SOFFIT, z];
        s.quad(Mat::BASE, [u, v, top(v), top(u)], 0x858585);
    }
    // Only the platform-level view needs the transverse grooves. The
    // wider divisions remain visible as steel battens at both distances.
    let at = |t: f64| (w0 + t * (w1 - w0), e0 + t * (e1 - e0), a + t * (b - a));
    let (w, e, z) = at(0.5);
    s.block(Mat::STEEL, [(w + e) * 0.5, LINER - 0.024, z], [e - w, 0.052, 0.082], 0x858585);
    s.detail([(w + e) * 0.5, LINER, z], |s| {
        let n = ((b - a) / 0.38).ceil() as i32;
        for i in 1..n {
            let (w, e, z) = at(f64::from(i) / f64::from(n));
            if (z - (a + b) * 0.5).abs() < 0.08 {
                continue;
            }
            let y = LINER - 0.008;
            s.quad(Mat::BASE, [[w, y, z], [e, y, z], [e, y, z + 0.028], [w, y, z + 0.028]], 0x757572);
        }
    });
}

fn distribution(length: f64) -> (i32, f64, f64) {
    let count = (length / 2.1).round() as i32;
    let bright = (1.32 * f64::from(count) / length).min(0.68);
    let radius = RADIUS * bright * (SOFFIT - DEPTH - LENS) / (LIP - LENS);
    (count, bright, radius)
}

fn channel(s: &Site<'_>, [a, b]: [f64; 2], [u, v]: [f64; 2], plain: bool) {
    let h = SOFFIT - DEPTH / 2.;
    let (count, bright, radius) = distribution(b - a);
    if plain {
        // Collapse the row to a single downward-facing strip with the
        // same luminous area in plan, accounting for the buried lens lips.
        if count > 0 {
            let y = SOFFIT - 0.018;
            s.quad(Mat::LAMP, [[u - radius, y, a], [u + radius, y, a], [v + radius, y, b], [v - radius, y, b]], 0xebf2fa);
        }
        return;
    }
    // Square-cut ends butt on the same z plane through each bend.
    s.solid(Mat::STEEL, [(u + v) / 2., h, (a + b) / 2.], [v3(CHANNEL, 0., 0.), v3(0., DEPTH, 0.), v3(v - u, 0., b - a)], IRON);
    for j in 0..count {
        let p = (f64::from(j) + 0.5) / f64::from(count);
        let half = bright * 0.5 / f64::from(count);
        let point = |t: f64, dx: f64, y: f64| [u + (v - u) * t + dx, y, a + (b - a) * t];
        // The edges of the folded lens enter the carrier. Both faces look
        // downwards so no extra light leaks into the open hall overhead.
        for (left, right, yl, yr) in [(-RADIUS, 0.0, LIP, LENS), (0.0, RADIUS, LENS, LIP)] {
            s.quad(
                Mat::LAMP,
                [point(p - half, left, yl), point(p - half, right, yr), point(p + half, right, yr), point(p + half, left, yl)],
                0xebf2fa,
            );
        }
    }
}

fn open_at(z: f64, start: f64) -> bool {
    z >= start && !(BRIDGE[0]..=BRIDGE[1]).contains(&z)
}

// mainline_islands::island numbers posts from the *island* end. A board
// can be in the open even when its reference post is north of that boundary.
fn sign_heads(rows: Rows, start: f64, end: f64) -> impl Iterator<Item = f64> {
    let first = rows[0][0] + 2. + 2. * 12. + 3.;
    let last = end.min(rows.last().unwrap()[0] - 1.);
    (0..)
        .map(move |n| first + 48. * f64::from(n))
        .take_while(move |&z| z < last)
        .filter(move |&z| open_at(z, start) && !(1429.1..1448.5).contains(&(z - 3.)))
}

/// The roof is high here. Tie the channels to the existing post heads.
/// Hanging signs are 3 m south of every fourth post and need a crossbar
/// of their own, even when their supporting post is under the concourse.
fn suspend(s: &Site<'_>, island: usize, rows: Rows, start: f64) {
    let y = SOFFIT + 0.07;
    for [x, z] in s.posts_on(island) {
        if open_at(z, start) {
            for (end, side) in runners(rows, z).into_iter().zip([-1., 1.]) {
                let a = x + side * 0.25;
                s.block(Mat::PAINT, [(a + end) * 0.5, y, z], [(end - a).abs(), 0.16, 0.16], 0xacb1b2);
            }
        }
    }
    for z in sign_heads(rows, start, s.sides[2][1]) {
        let [w, e] = runners(rows, z);
        s.block(Mat::STEEL, [(w + e) * 0.5, y, z], [e - w, 0.16, 0.108], 0x858b8c);
    }
}

pub(super) fn draw(s: &Site<'_>) {
    let [start, end, west, east] = s.sides[2];
    // A private batch keeps unrelated steel beams out of the lamp LOD.
    // Across all six islands one 48 m section shares a single switch.
    let lamps = Batch::new(&s.b.course, &s.b.kit, "Seoul platform lights");
    for (island, rows) in s.islands.into_iter().enumerate() {
        spans(rows, [s.sides[0][0] + 0.4, start, end - 0.4], |a, b, covered| {
            // Each fitting owns its own centre, including in the two
            // intervals that straddle a z tile boundary.
            if let Some((_, tile)) = s.tile {
                if b < 250. * f64::from(tile) || a >= 250. * f64::from(tile + 1) {
                    return;
                }
            }
            let [front, back] = [a, b].map(|z| runners(rows, z));
            let z = (a + b) * 0.5;
            if s.owns(middle(rows, z), z) {
                let center = s.at([(east + west) * 0.5, SOFFIT, (z / 48.).floor() * 48. + 24.]);
                lamps.in_forms(center, NEAR, |part, plain| {
                    let section = Site { b: part, tile: None, ..*s };
                    for i in [0, 1] {
                        channel(&section, [a, b], [front[i], back[i]], plain);
                    }
                });
            }
            if !covered {
                return;
            }
            // The top deck bows south at mid-span. Keep the lining within
            // its rectangular footprint even at the outer two platforms.
            let b = b.min(BRIDGE[1] - BOW);
            if b <= a {
                return;
            }
            let back = runners(rows, b);
            for (i, side) in [-1., 1.].into_iter().enumerate() {
                let (u, v) = (front[i], back[i]);
                let line = |z: f64, rail: f64| {
                    let x = inset(middle(rows, z), side, [a, b], s.wells, island == 2 && s.escalator);
                    let outer = rail + side * 0.30;
                    if side > 0. { [x, outer] } else { [outer, x] }
                };
                lining(s, [a, b], line(a, u), line(b, v));
            }
        });
        suspend(s, island, rows, start);
    }
    s.b.append(lamps.finish());
}

#[cfg(test)]
mod tests {
    use super::*;

    // The 7/8 island tapers through the south bridge. First sample is
    // needed by the 12 m post grid, regardless of the extent of the deck.
    const ROWS: Rows = &[
        [1078.9, -642.07, -634.42],
        [1401.1, -643.40, -631.05],
        [1425.8, -643.02, -630.90],
        [1450.6, -642.70, -630.66],
        [1624.1, -640.96, -628.33],
    ];

    #[test]
    fn lining_stops_but_runners_cross_the_open_hall() {
        let [north, open, end] = [1091.4, 1345., 1514.6];
        let mut last = north;
        let mut deck = 0.;
        spans(ROWS, [north, open, end], |a, b, covered| {
            assert!((a - last).abs() < 1e-8 && b > a && b - a <= 20.000001);
            assert_eq!(covered, !open_at((a + b) * 0.5, open));
            last = b;
            if covered {
                deck += b - a;
            }
        });
        assert!((last - end).abs() < 1e-8);
        assert!((deck - (open - north + BRIDGE[1] - BRIDGE[0])).abs() < 1e-8);
        let signs = sign_heads(ROWS, open, end).collect::<Vec<_>>();
        assert_eq!(signs.len(), 3);
        assert!((signs[0] - 1347.9).abs() < 1e-8);
        assert!(signs[0] - 3. < open);
    }

    #[test]
    fn trim_and_lamps_clear_both_sides_of_the_widened_opening() {
        let x = middle(ROWS, 1446. - RUN * 0.5);
        let wells = [[x, 1430., 1440.]];
        for wide in [false, true] {
            let half = if wide { DOUBLE } else { HALF };
            for z in [BRIDGE[0], 1425.8, BRIDGE[1]] {
                let c = middle(ROWS, z);
                for (lamp, side) in runners(ROWS, z).into_iter().zip([-1., 1.]) {
                    let panel = inset(c, side, BRIDGE, &wells, wide);
                    assert!((panel - x) * side >= half + 0.50);
                    assert!((lamp - panel) * side > CHANNEL / 2.);
                    assert!((lamp - x) * side - CHANNEL / 2. - half > 1.1);
                }
            }
        }
    }

    #[test]
    fn narrow_north_tip_keeps_both_rods_and_track_clear() {
        let rows: Rows = &[[1103.3, -675.55, -671.10], [1128.1, -678.15, -670.81]];
        let z = rows[0][0];
        let [l, r] = edges(rows, z);
        let [w, e] = runners(rows, z);
        assert!(w - l > 0.30 + CHANNEL / 2. && r - e > 0.30 + CHANNEL / 2.);
        assert!((e - w - CHANNEL) / 2. > 1.22);
    }

    #[test]
    fn distant_strips_keep_projected_lens_area() {
        for length in [0.81, 1.06, 3.35, 8.46, 12.15, 19.99] {
            let (n, lit, r) = distribution(length);
            assert_eq!(n > 0, r > 0.);
            assert!((0.0..=0.68).contains(&lit));
            let visible = RADIUS * (1. - 0.006 / (LIP - LENS));
            assert!((length * lit * visible - length * r).abs() < 1e-8);
            assert!(r < CHANNEL / 2.);
        }
        let height = [LENS, SOFFIT - DEPTH, LIP, LINER, SOFFIT];
        assert!(height[0] >= 6.95 && height.windows(2).all(|s| s[0] < s[1]));
    }
}

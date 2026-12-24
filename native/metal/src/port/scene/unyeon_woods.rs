//! src/scene/unyeon-woods.ts
use super::geometry::{Random, random};
use crate::js::{abs, hypot, min};

struct Row {
    line: &'static [[f64; 2]],
    offsets: &'static [f64],
    pitch: f64,
    low: f64,
    tall: f64,
}
/// The wood of 인천대공원 comes up to the parapet on the park side of the
/// viaduct before the tunnel, and scrub hangs over both walls of the cutting
/// behind it. Front view D0nF5q4J4-s, 인천대공원 to 운연, 312 m and 909 m. The
/// line is the map's own course of the rails; spacing and heights are
/// estimates.
const ROWS: [Row; 2] = [
    Row {
        line: &[[-19709., 13094.], [-19691., 13103.], [-19658., 13126.], [-19628., 13153.], [-19603., 13184.], [-19588., 13208.]],
        offsets: &[8.5, 13., 19., 26., 34.],
        pitch: 6.,
        low: 3.2,
        tall: 8.6,
    },
    Row {
        line: &[[-19362., 13598.], [-19339., 13630.], [-19316., 13663.], [-19295., 13697.], [-19279., 13734.]],
        offsets: &[-22., -15.5, -9.5, 9.5, 15.5, 22.],
        pitch: 7.,
        low: 2.6,
        tall: 5.4,
    },
];

/// Calls `plant(x, z, height, width, seed)` for the trees of one 250 m tile.
/// The offsets count to the right of the line.
pub fn unyeon_woods((i, j): (i32, i32), mut plant: impl FnMut(f64, f64, f64, f64, &Random)) {
    if !(-80..=-77).contains(&i) || !(52..=54).contains(&j) {
        return;
    }
    for (n, row) in ROWS.iter().enumerate() {
        let seed = random(7319. + n as f64);
        let mut along = 0.;
        for pair in row.line.windows(2) {
            let ([a, b], [u, v]) = (pair[0], pair[1]);
            let span = hypot(&[u - a, v - b]);
            let (dx, dz) = ((u - a) / span, (v - b) / span);
            while along < span {
                for &o in row.offsets {
                    let t = along + (seed.next() - 0.5) * row.pitch * 0.8;
                    let q = o + (seed.next() - 0.5) * 3.4;
                    let edge = abs(o) < 10.;
                    let x = a + dx * t - dz * q;
                    let z = b + dz * t + dx * q;
                    let h = if edge { row.low } else { row.tall } * (0.75 + seed.next() * 0.55);
                    let salt = seed.next() * 4294967296.;
                    // Every tile draws the same numbers and keeps its own trees.
                    if (x / 250.).floor() == i as f64 && (z / 250.).floor() == j as f64 {
                        let width = min(h * if edge { 1.05 } else { 0.82 }, if edge { 3.4 } else { 8. });
                        plant(x, z, h, width, &random(salt));
                    }
                }
                along += row.pitch;
            }
            along -= span;
        }
    }
}

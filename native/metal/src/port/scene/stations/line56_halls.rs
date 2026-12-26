//! Ticket halls of Lines 5 and 6 that only the app draws: the leaning columns
//! and the wall of tangram figures of Gimpo Airport, and the glass dome and
//! the bright squares of Noksapyeong.
//! Photographs: 31362, 31363, 36885 and 26426 (Gimpo Airport), 20892, 20894,
//! 25805 and 25806 (Noksapyeong). Sizes are estimates. The figures and the
//! squares follow the kind of picture, not each single one.
use super::nine_ceiling::Room;
use crate::geom::{Vector3, color};
use crate::js;
use crate::material::{Mat, Material};
use crate::scene::airport_stations::DAYLIGHT;
use crate::scene::geometry::*;

/// Panes that show the sky.
pub fn skylight(b: &Batch) -> Mat {
    if !b.kit.has(DAYLIGHT) {
        b.kit.set("arex-skylight", Material { color: color(0xc5e7ff), ..Material::basic() });
    }
    DAYLIGHT
}

/// Broad white shaft with cut corners. From the first joint up it widens and
/// leans to the wall on side `s`.
pub fn leaning_shaft(b: &Batch, d: f64, x: f64, y: f64, h: f64, s: f64, color: u32) {
    const KNEE: f64 = 0.95;
    // Half length, half depth and lean at a height.
    let at = |t: f64| {
        let k = js::max(0., (t - KNEE) / (h - KNEE));
        [0.42 + 0.2 * k, 0.36 + 0.06 * k, 0.45 * k * s]
    };
    let ring = |t: f64, grow: f64| -> [Vector3; 8] {
        let [l, w, lean] = at(t);
        let (l, w, cut) = (l + grow, w + grow, 0.17);
        let corners = [(l, w - cut), (l - cut, w), (cut - l, w), (-l, w - cut), (-l, cut - w), (cut - l, -w), (l - cut, -w), (l, cut - w)];
        corners.map(|(o, side)| b.coord(d + o, x + lean + side, y + t))
    };
    let band = |key: Mat, low: f64, high: f64, grow: f64, color: u32| {
        let (p, q) = (ring(low, grow), ring(high, grow));
        for i in 0..8 {
            let j = (i + 1) % 8;
            b.quad(key, p[i], p[j], q[j], q[i], color, 1.);
        }
    };
    band(Mat::BASE, 0., KNEE, 0., color);
    band(Mat::BASE, KNEE, h, 0., color);
    band(Mat::STEEL, 0., 0.13, 0.012, 0xb4b6b7);
    for t in [KNEE, KNEE + 0.68, KNEE + 1.36].into_iter().filter(|&t| t < h - 0.2) {
        band(Mat::BASE, t - 0.007, t + 0.007, 0.004, 0x7f8486);
    }
    b.face(Mat::SHADOW, d, x, y + 0.016, 2., 2., 0., 0xffffff, -HALF);
}

type Piece = (usize, [[f64; 2]; 4]);
const INKS: [u32; 3] = [0x1d3b33, 0x2c2558, 0xd63a52];
/// Triangles repeat their last corner.
const fn tri(ink: usize, a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Piece {
    (ink, [a, b, c, c])
}
/// Figures of cut squares on a grid of eight by eight.
const FIGURES: [&[Piece]; 8] = [
    // A bridge.
    &[
        tri(0, [0., 2.], [2., 2.], [2., 5.]),
        (2, [[2., 3.], [4., 4.], [4., 6.], [2., 5.]]),
        (1, [[4., 4.], [6., 3.], [6., 5.], [4., 6.]]),
        tri(2, [6., 2.], [8., 2.], [6., 5.]),
    ],
    // A house.
    &[
        tri(1, [0., 4.], [4., 4.], [4., 8.]),
        tri(0, [4., 4.], [8., 4.], [4., 8.]),
        (2, [[2., 1.], [5., 1.], [5., 4.], [2., 4.]]),
        tri(0, [5., 1.], [7., 4.], [5., 4.]),
    ],
    // A boat.
    &[
        (2, [[2., 0.], [6., 0.], [8., 3.], [0., 3.]]),
        tri(0, [3.6, 3.], [3.6, 8.], [1., 3.]),
        tri(1, [4., 3.], [7., 3.], [4., 6.]),
    ],
    // Somebody seated.
    &[
        (1, [[3., 6.], [4., 5.], [5., 6.], [4., 7.]]),
        tri(2, [2., 1.], [5., 1.], [4., 5.]),
        (0, [[5., 1.], [8., 1.], [7., 2.4], [4.6, 2.4]]),
        tri(1, [0., 1.], [2., 1.], [2.4, 3.]),
    ],
    // A bird.
    &[
        tri(0, [0., 6.], [3., 3.], [3., 6.]),
        (2, [[3., 3.], [6., 3.], [5., 6.], [3., 6.]]),
        tri(1, [6., 3.], [8., 7.], [5., 6.]),
        tri(2, [3., 3.], [4., 0.], [5., 3.]),
    ],
    // A long slab at a slant.
    &[
        (2, [[0., 1.], [2., 0.], [4., 3.], [2., 4.]]),
        tri(1, [2., 4.], [4., 3.], [5., 6.]),
        (0, [[4., 3.], [6., 4.], [8., 7.], [5., 6.]]),
    ],
    // A goblet.
    &[
        tri(0, [1., 8.], [4., 4.], [4., 8.]),
        tri(2, [4., 8.], [4., 4.], [7., 8.]),
        (1, [[3.4, 2.], [4.6, 2.], [4.6, 4.6], [3.4, 4.6]]),
        tri(2, [2., 0.], [6., 0.], [4., 2.6]),
    ],
    // A cat.
    &[
        tri(1, [0., 7.], [1., 4.], [3., 5.]),
        (2, [[1., 2.], [4., 2.], [4., 5.], [1., 4.6]]),
        (0, [[4., 2.], [7., 2.], [6., 4.4], [4., 5.]]),
        tri(1, [6., 4.4], [7., 2.], [8., 6.]),
        tri(2, [1., 0.], [2.4, 2.], [1., 2.]),
        tri(0, [6., 2.], [7., 0.], [7., 2.]),
    ],
];
/// Yellow wall with five rows of figures that stand off it a little.
fn tangrams(b: &Batch, r: &Room) {
    const PITCH: f64 = 0.68;
    let (u, v) = (r.a + 0.1, r.gate - 1.2);
    let x = r.left;
    b.sweep(Mat::PAINT, u, v, &[P3(x + 0.012, r.y + 0.13, 0.86), P(x + 0.012, r.y + 1.3), P3(x + 0.012, r.top, 0.94)], 0xe0a512, 1., 3.2);
    let n = js::floor((v - u - 0.4) / PITCH);
    let start = (u + v - (n - 1.) * PITCH) / 2.;
    for i in js::range(0., n) {
        for row in js::range(0., 5.) {
            let k = (i * 5. + row * 3. + js::floor(i / 3.)) as usize % FIGURES.len();
            let flip = if (i + row) % 2. == 0. { 1. } else { -1. };
            let (d, h) = (start + i * PITCH, r.y + 0.5 + row * 0.52);
            let point = |[p, q]: [f64; 2], out: f64| b.coord(d + (p - 4.) * 0.05 * flip, x + out, h + (q - 4.) * 0.05);
            for &(ink, corners) in FIGURES[k] {
                let front = corners.map(|c| point(c, 0.045));
                let back = corners.map(|c| point(c, 0.013));
                b.quad(Mat::PAINT, front[0], front[1], front[2], front[3], INKS[ink], 1.);
                for j in 0..4 {
                    let e = (j + 1) % 4;
                    if corners[j] != corners[e] {
                        b.quad(Mat::PAINT, back[j], back[e], front[e], front[j], 0x16171c, 1.);
                    }
                }
            }
        }
    }
}
/// Three lit panels of squares within squares on the far wall, above the ways out.
fn squares(b: &Batch, r: &Room, tall: f64) {
    const WHITE: u32 = 0xf4f4f0;
    const BLUE: u32 = 0x2a78d0;
    const RED: u32 = 0xd8261c;
    const YELLOW: u32 = 0xf2c81a;
    let (low, high) = (r.top + 1.02, r.top + tall - 0.12);
    let size = high - low;
    let mid = (r.left + r.right) / 2.;
    for (i, inks) in [[WHITE, BLUE, YELLOW, RED, WHITE], [YELLOW, RED, YELLOW, BLUE, WHITE], [WHITE, BLUE, RED, YELLOW, RED]].into_iter().enumerate() {
        let x = mid + (i as f64 - 1.) * (size + 0.04);
        for (k, ink) in inks.into_iter().enumerate() {
            let side = size * (1. - k as f64 * 0.21);
            b.face(Mat::LIGHT, r.z - 0.03 - k as f64 * 0.006, x, (low + high) / 2., side, side, 0., ink, 0.);
        }
    }
}
/// A dark wall with a row of blue screens beside the way to the gates
/// of Noksapyeong, white panels below and above (27515, 26815). Sizes are
/// estimates and the screens show nothing but blue. The photographs are read as
/// showing both sides; the other wall is left out because the ticket machines stand there.
fn screen_walls(b: &Batch, r: &Room) {
    let (u, v) = (r.gate + 0.9, js::min(r.gate + 7.2, r.z - 0.6));
    if v - u < 2. || r.top - r.y < 2.6 {
        return;
    }
    let (mid, long) = ((u + v) / 2., v - u);
    let head = js::min(r.top - 0.05, r.y + 2.9);
    let count = js::floor(long / 1.02);
    let pitch = long / count;
    let (x, s) = (r.right, -1.);
    b.box_(Mat::PAINT, mid, x + s * 0.03, r.y + 1.75, 0.03, 1.3, long, 0x14161a);
    b.box_(Mat::PAINT, mid, x + s * 0.035, r.y + 0.59, 0.03, 1.02, long, 0xd9dbda);
    if head > r.y + 2.45 {
        b.box_(Mat::PAINT, mid, x + s * 0.035, (r.y + 2.4 + head) / 2., 0.03, head - r.y - 2.4, long, 0xd9dbda);
    }
    for i in js::range(0., count) {
        let d = u + (i + 0.5) * pitch;
        b.box_(Mat::LIGHT, d, x + s * 0.048, r.y + 1.55, 0.008, 0.58, pitch - 0.05, 0x2a55d8);
        // Joints of the panels below.
        b.box_(Mat::PAINT, u + i * pitch, x + s * 0.052, r.y + 0.59, 0.004, 1.02, 0.014, 0x77787a);
    }
}
/// Large green relief map in a grey frame on the flank of the stairs of
/// Noksapyeong, facing the platform (27450, 27492). `face` is the flank, `out`
/// points from it to the platform, `mid` and `half` are the middle and half the
/// length of the flank. The picture is our own, and sizes are estimates.
pub fn stair_map(b: &Batch, station: (&str, &str), [face, out]: [f64; 2], [mid, half]: [f64; 2], floor: f64) {
    const CELL: f64 = 0.14;
    const GREENS: [u32; 6] = [0x4f7f62, 0x5d8c66, 0x6f9a6c, 0x3f6f5c, 0x88a774, 0x55807a];
    const WATER: u32 = 0x6d9cb4;
    if !station.0.starts_with("K6") || station.1 != "629" {
        return;
    }
    let long = js::min(5.4, 2. * half - 0.8);
    let (low, high) = (floor + 0.38, floor + 2.22);
    if long < 2. {
        return;
    }
    b.box_(Mat::STEEL, mid, face + out * 0.016, (low + high) / 2., 0.016, high - low + 0.12, long + 0.12, 0x8a9092);
    let (cols, rows) = (js::floor(long / CELL), js::floor((high - low) / CELL));
    let (wide, tall) = (long / cols, (high - low) / rows);
    for i in js::range(0., cols) {
        // A river winds along the map.
        let river = js::floor(rows * (0.42 + 0.2 * js::sin(i * 0.21) + 0.08 * js::sin(i * 0.57)));
        for j in js::range(0., rows) {
            let shade = ((i * 37. + j * 91. + i * j * 7.) % 6.) as usize;
            let ink = if j == river || j == river + 1. { WATER } else { GREENS[shade] };
            let d = mid - long / 2. + (i + 0.5) * wide;
            b.box_(Mat::PAINT, d, face + out * 0.028, low + (j + 0.5) * tall, 0.008, tall, wide, ink);
        }
    }
}
/// `tall` is the height of the upper storey, 0 where the ground leaves none.
pub fn line56_hall(b: &Batch, station: (&str, &str), room: &Room, tall: f64) {
    match station {
        ("K5", "512") => tangrams(b, room),
        ("K6", "629") => {
            if tall > 1.5 {
                squares(b, room, tall);
            }
            screen_walls(b, room);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figures_stay_on_their_grid() {
        for figure in FIGURES {
            for (ink, corners) in figure {
                assert!(*ink < INKS.len());
                assert!(corners.iter().flatten().all(|v| (0. ..=8.).contains(v)));
                let area: f64 = (0..4).map(|i| corners[i][0] * corners[(i + 1) % 4][1] - corners[(i + 1) % 4][0] * corners[i][1]).sum();
                assert!(js::abs(area) > 1., "{corners:?}");
            }
        }
    }
}

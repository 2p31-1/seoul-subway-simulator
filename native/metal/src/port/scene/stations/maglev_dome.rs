//! src/scene/stations/maglev-dome.ts
use super::arex_hall_parts::{Spot, bar, spot};
use super::arex_parts::Shed;
use crate::geom::Vector3;
use crate::js::{self, PI};
use crate::material::Mat;

// The transportation centre around the Terminal 1 stop. A silver tiled shell
// with a band of green glazing over the guideway and a glass crown on raking
// legs. Plan from the surveyed outline, heights estimated from photos 55733
// to 55735, 52922 and 42751.
const GROUND: f64 = -7.3;
const TOP: f64 = 31.;
const PEAK: [f64; 2] = [2., 2.];
const HALL: [[f64; 2]; 23] = [
    [75., 2.],
    [74., 17.],
    [66., 38.],
    [41., 40.],
    [17., 50.],
    [-4., 62.],
    [-22., 63.],
    [-84., 87.],
    [-94., 86.],
    [-81., 47.],
    [-76., 12.],
    [-76., 2.],
    [-79., -22.],
    [-86., -53.],
    [-94., -82.],
    [-87., -82.],
    [-23., -54.],
    [-6., -55.],
    [9., -47.],
    [36., -40.],
    [56., -36.],
    [67., -35.],
    [73., -19.],
];
/// The low roofs on either side, as rows of [t from, t to, q, height].
const WINGS: [[[f64; 4]; 5]; 2] = [
    [[-22., -2., 56., 9.], [-20., 2., 100., 7.], [-16., 6., 140., 5.5], [-6., 14., 200., 3.], [0., 18., 250., -1.]],
    [[-24., -5., -50., 9.], [-24., -5., -92., 7.], [-20., -3., -130., 5.5], [-12., 3., -188., 3.], [-9., 8., -250., -1.]],
];
const SILVER: [u32; 3] = [0xaab1b7, 0x9fa7ad, 0xb5bcc1];
const GREEN: [u32; 2] = [0x7f9a91, 0x88a398];
/// Where the outline lies in the direction e, seen from the peak.
fn reach(e: f64) -> f64 {
    let x = js::cos(e);
    let y = js::sin(e);
    let mut far = 0.;
    for (i, &[a, b]) in HALL.iter().enumerate() {
        let [c, d] = HALL[(i + 1) % HALL.len()];
        let px = a - PEAK[0];
        let py = b - PEAK[1];
        let sx = c - a;
        let sy = d - b;
        let det = x * sy - y * sx;
        if js::abs(det) < 1e-9 {
            continue;
        }
        let u = (px * sy - py * sx) / det;
        let v = (px * y - py * x) / det;
        if u > 0. && v >= -1e-6 && v <= 1. + 1e-6 {
            far = js::max(far, u);
        }
    }
    far
}
/// Normal across the track and upwards, then its limit.
type Plane = [f64; 3];
/// Takes a convex passage along the track out of a convex panel.
fn outside(piece: Vec<Spot>, planes: &[Plane]) -> Vec<Vec<Spot>> {
    let mut out = vec![];
    let mut rest = piece;
    for &[nq, ny, limit] in planes {
        let over = |p: &Spot| p[1] * nq + p[2] * ny - limit;
        let cut = |sign: f64| {
            let mut kept = Vec::with_capacity(rest.len() + 2);
            for (i, p) in rest.iter().enumerate() {
                let o = &rest[(i + 1) % rest.len()];
                let a = over(p) * sign;
                let b = over(o) * sign;
                if a >= 0. {
                    kept.push(*p);
                }
                if (a >= 0.) != (b >= 0.) {
                    let k = a / (a - b);
                    kept.push(std::array::from_fn(|n| p[n] + (o[n] - p[n]) * k));
                }
            }
            kept
        };
        let away = cut(1.);
        let inner = cut(-1.);
        if away.len() > 2 {
            out.push(away);
        }
        rest = inner;
        if rest.len() < 3 {
            break;
        }
    }
    out
}

pub fn terminal_dome(s: &Shed) {
    let &Shed { b, gap, .. } = s;
    let patch = |key: Mat, line: &[Spot], color: u32| {
        let p: Vec<Vector3> = line.iter().map(|&q| spot(s, q)).collect();
        for i in (1..p.len() - 1).step_by(2) {
            b.quad(key, p[0], p[i], p[i + 1], p[(i + 2).min(p.len() - 1)], color, 1.);
        }
    };
    // Two mouths, an arch over each guideway (photos 55734 and 55735).
    let half = 4.6;
    let foot = -1.4;
    let rise = 8.2;
    let n = 10.;
    let arch = |c: f64, k: f64| {
        let at = |i: f64| {
            let e = PI * i / n;
            [c + half * k * js::cos(e), foot + rise * k * js::sin(e)]
        };
        js::range_to(0., n).map(at).collect::<Vec<_>>()
    };
    let plane = |w: &[[f64; 2]]| {
        let [u, v] = w[0];
        let [q, y] = w[1];
        let nq = y - v;
        let ny = u - q;
        let l = js::hypot(&[nq, ny]);
        [nq / l, ny / l, (q * nq + y * ny) / l]
    };
    let centres = [-0.65, gap + 0.65];
    let mouths = centres.map(|c| {
        let mut planes: Vec<Plane> = arch(c, 1.).windows(2).map(plane).collect();
        planes.push([0., -1., -foot]);
        planes
    });
    let clear =
        |piece: Vec<Spot>| mouths.iter().fold(vec![piece], |all, planes| all.into_iter().flat_map(|p| outside(p, planes)).collect());
    let spokes = 72.;
    let rings = 20.;
    // Every other ring is turned by half a tile, so the tiles are diamonds.
    let at = |i: f64, j: f64| {
        let e = 2. * PI * i / spokes;
        let r = reach(e);
        let turn = PI / 2. * j / rings;
        // Full over the guideway, sweeping out like a tent to the flanks.
        let front = js::pow(js::max(0., js::cos(e)), 2.);
        let p = 1.85 - 0.6 * front;
        [
            PEAK[0] + r * js::sin(turn) * js::cos(e),
            PEAK[1] + r * js::sin(turn) * js::sin(e),
            GROUND + (TOP - GROUND) * js::pow(js::cos(turn), p),
        ]
    };
    for j in js::range_to(1., rings) {
        for k in js::range(0., spokes) {
            let i = k + (j - 1.) % 2. / 2.;
            let e = 2. * PI * i / spokes;
            let wide = js::abs(js::atan2(js::sin(e), js::cos(e)));
            let glazed = j > 5. && j < 13. - js::max(0., wide - 0.75) * 9. && wide < 1.2;
            let mut tile = vec![at(i, j - 1.), at(i - 0.5, j)];
            if j < rings {
                tile.push(at(i, j + 1.));
            }
            tile.push(at(i + 0.5, j));
            let colour = if glazed { GREEN[(k % 2.) as usize] } else { SILVER[((k + j) % 3.) as usize] };
            let mouth = wide < 0.5 && j > 11.;
            for piece in if mouth { clear(tile) } else { vec![tile] } {
                patch(Mat::PAINT, &piece, colour);
            }
        }
    }
    // Pale lining and floor of the hall, seen from the platforms through the
    // glazing. Unlit, as the shell keeps the daylight out.
    let inner = |i: f64, j: f64| {
        let [t, q, y] = at(i * 2., j * 2.);
        [t * 0.97 + PEAK[0] * 0.03, q * 0.97 + PEAK[1] * 0.03, y - 0.7]
    };
    for i in js::range(0., spokes / 2.) {
        for j in js::range(0., rings / 2.) {
            let e = 4. * PI * (i + 0.5) / spokes;
            let wide = js::abs(js::atan2(js::sin(e), js::cos(e)));
            let cell = if j != 0. {
                vec![inner(i, j), inner(i, j + 1.), inner(i + 1., j + 1.), inner(i + 1., j)]
            } else {
                vec![inner(i, 0.), inner(i, 1.), inner(i + 1., 1.)]
            };
            let glass = wide < 1.2 && j > 2. && j < 6.;
            let tones = if glass { [0xe4eae8, 0xdbe3e0] } else { [0xb3b6b5, 0xaaaead] };
            let colour = tones[((i + j) % 2.) as usize];
            // Two layers of pale tubes with braces between them cross the glazing
            // (photos 1005, 20494 and 52908). Drawn as flat unlit strips.
            if glass {
                let n = 3.;
                let on = |x: f64, y: f64, deep: f64| -> Spot {
                    let mix = |k: usize| (cell[0][k] * (1. - y) + cell[1][k] * y) * (1. - x) + (cell[3][k] * (1. - y) + cell[2][k] * y) * x;
                    [mix(0) * (1. - deep) + PEAK[0] * deep, mix(1) * (1. - deep) + PEAK[1] * deep, mix(2) - 0.2 - deep * 18.]
                };
                let strip = |a: Spot, z: Spot, w: f64, color: u32| {
                    // Turned to the platform below, so that the tubes keep their width.
                    let mid: Spot = std::array::from_fn(|k| (a[k] + z[k]) / 2.);
                    let eye = [-mid[0], 6. - mid[1], 1.6 - mid[2]];
                    let run: Spot = std::array::from_fn(|k| z[k] - a[k]);
                    let side = [run[1] * eye[2] - run[2] * eye[1], run[2] * eye[0] - run[0] * eye[2], run[0] * eye[1] - run[1] * eye[0]];
                    let l = w / 2. / js::hypot(&side);
                    let t = |v: Spot, m: f64| -> Spot { std::array::from_fn(|k| v[k] + side[k] * l * m) };
                    patch(Mat::LIGHT, &[t(a, -1.), t(a, 1.), t(z, 1.), t(z, -1.)], color);
                };
                for u in js::range(0., n) {
                    for v in js::range(0., n) {
                        let at = |x: f64, y: f64, deep: f64| on((u + x) / n, (v + y) / n, deep);
                        strip(at(0., 0., 0.01), at(1., 0., 0.01), 0.12, 0x8d9596);
                        strip(at(0., 0., 0.01), at(0., 1., 0.01), 0.12, 0x8d9596);
                        strip(at(0., 0.5, 0.07), at(1., 0.5, 0.07), 0.26, 0x9aa1a2);
                        strip(at(0.5, 0., 0.07), at(0.5, 1., 0.07), 0.2, 0xa7adad);
                        for [x, y] in [[0., 0.], [1., 1.], [0., 1.]] {
                            strip(at(x, y, 0.012), at(0.5, 0.5, 0.07), 0.13, 0x7a8283);
                        }
                    }
                }
            }
            for piece in if wide < 0.5 && j > 4. { clear(cell) } else { vec![cell] } {
                patch(Mat::LIGHT, &piece, colour);
            }
        }
    }
    for i in js::range(0., spokes / 2.) {
        let rim = |k: f64| {
            let e = 4. * PI * k / spokes;
            let p = 1.85 - 0.6 * js::pow(js::max(0., js::cos(e)), 2.);
            let r = reach(e) * 0.97 * js::sin(js::acos(js::pow((foot - GROUND) / (TOP - GROUND), 1. / p)));
            [PEAK[0] + r * js::cos(e), PEAK[1] + r * js::sin(e), foot]
        };
        patch(Mat::LIGHT, &[[PEAK[0], PEAK[1], foot], rim(i), rim(i + 1.)], 0x8f9392);
    }
    // A white collar stands proud of the tiles around each mouth.
    for c in centres {
        let (line, collar) = (arch(c, 1.), arch(c, 1.07));
        for (near, far) in line.windows(2).zip(collar.windows(2)) {
            let ([q, y], [u, v]) = (near[0], near[1]);
            let ([g, h], [k, l]) = (far[0], far[1]);
            patch(Mat::PAINT, &[[56., g, h], [78., g, h], [78., k, l], [56., k, l]], 0xdfe3e3);
            patch(Mat::PAINT, &[[78., g, h], [78., q, y], [78., u, v], [78., k, l]], 0xeef0ef);
        }
    }
    // Low roofs reach out over the forecourt on both sides.
    for rows in &WINGS {
        for i in 1..rows.len() {
            let [a, z, q, y] = rows[i - 1];
            let [u, v, w, h] = rows[i];
            let mid = (a + z) / 2.;
            let next = (u + v) / 2.;
            patch(Mat::PAINT, &[[a, q, y - 2.5], [mid, q, y], [next, w, h], [u, w, h - 2.5]], SILVER[i % 2]);
            patch(Mat::PAINT, &[[mid, q, y], [z, q, y - 2.5], [v, w, h - 2.5], [next, w, h]], SILVER[1 + i % 2]);
            for t in [u, v] {
                bar(s, [t, w, GROUND], [t, w, h - 2.5], 0.35, 0xd9dcdd);
            }
        }
    }
    // Glass crown: a shallow bowl on four legs that lean outwards.
    let ring = |k: f64, r: f64, y: f64| [PEAK[0] + r * js::cos(PI * k / 12.), PEAK[1] + r * js::sin(PI * k / 12.), y];
    let bowl = [[3.4, TOP + 4.6], [7.4, TOP + 6.6], [10.2, TOP + 9.2], [9.6, TOP + 9.8], [0., TOP + 10.8]];
    for k in js::range(0., 24.) {
        for j in 1..bowl.len() {
            let [r, y] = bowl[j - 1];
            let [u, v] = bowl[j];
            patch(
                Mat::PAINT,
                &[ring(k, r, y), ring(k + 1., r, y), ring(k + 1., u, v), ring(k, u, v)],
                if j == 3 { 0xe4e8e8 } else { GREEN[(k % 2.) as usize] },
            );
        }
    }
    for k in js::range(0., 24.) {
        patch(Mat::PAINT, &[[PEAK[0], PEAK[1], TOP + 4.4], ring(k, 3.4, TOP + 4.6), ring(k + 1., 3.4, TOP + 4.6)], GREEN[1]);
    }
    for k in js::upto(3., 24., 6.) {
        b.rod(Mat::PAINT, spot(s, ring(k, 11.5, TOP - 1.4)), spot(s, ring(k, 7.2, TOP + 7.2)), 0.8, 0xe6e9ea, 0.);
    }
}

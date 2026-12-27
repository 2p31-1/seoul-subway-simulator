//! 운정역 승강장의 지붕과 에스컬레이터 옆벽.
//!
//! 사진 20626(2018), 32950, 3040, 위키미디어의 2015년 사진: 섬마다 흰 원기둥이 두 줄로 서고,
//! 줄마다 굵은 보가 선로를 따라 얹힌다. 가로 보는 바깥쪽 기둥 줄에서 휘어 올라 에스컬레이터 위를
//! 지나 선로 쪽 끝까지 간다. 바깥쪽은 그 줄에서 다시 짧게 올라가고 골에 빗물 홈통이 붙는다.
//! 높이와 간격은 20626에서 재었다. 카메라 높이 1.6 m를 기준으로 하고, 에스컬레이터 두 대의
//! 폭 2.63 m로 맞는지 보았다. 바깥 날개의 끝과 도리의 수는 어림이다.
use super::moving_stairs::Rig;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;

/// From the middle of the island to either row of columns.
pub const ROW: f64 = 1.65;
/// Signs hang from here, just above the beams over the middle.
pub const HANG: f64 = 4.6;
/// The platform above the rail; the heights below count from it.
const FLOOR: f64 = 1.1;
/// From the sheets down to the underside of the beams.
const DEEP: f64 = 0.36;
/// Underside of the beams at places across the island, from the middle and
/// positive away from the tracks. The first and the last end at the eaves.
const SWEEP: [[f64; 2]; 11] = [
    [-4.05, 3.88],
    [-3.45, 3.84],
    [-2.6, 3.76],
    [-1.65, 3.65],
    [-0.7, 3.49],
    [0.1, 3.3],
    [0.8, 3.1],
    [1.65, 2.93],
    [2.3, 3.2],
    [3.1, 3.42],
    [4.05, 3.56],
];
/// Undersides of the girders along the track-side row and the outer row.
const HEADS: [f64; 2] = [3.5, 2.93];

/// The sheets across one island between its edges, from the middle of the tracks.
pub fn section(near: f64, far: f64) -> Vec<ProfilePoint> {
    let (mid, last) = ((near + far) / 2., SWEEP.len() - 1);
    let q = |i: usize, u: f64| if i == 0 { near } else if i == last { far } else { mid + u };
    SWEEP.iter().enumerate().map(|(i, &[u, y])| P(q(i, u), FLOOR + y + DEEP)).collect()
}
/// Top of the column `u` metres out from the middle of the island.
pub fn head(u: f64) -> f64 {
    FLOOR + HEADS[(u > 0.) as usize]
}

/// Girders, beams, purlins and tie rods under the sheets from `u` to `v`. `line` is
/// their section, `post` the middle of the island and `s` its side of the tracks.
#[allow(clippy::too_many_arguments)]
pub fn frame(b: &Batch, [u, v]: [f64; 2], [a, pitch]: [f64; 2], line: &[ProfilePoint], post: f64, s: f64, centre: &dyn Fn(f64) -> f64, paint: u32) {
    let along = |q: f64, wide: f64, low: f64, high: f64| {
        let (x, w) = (s * q, wide / 2.);
        let ring = [P(x - w, high), P(x - w, low), P(x + w, low), P(x + w, high), P(x - w, high)];
        b.sweep_with(Mat::PAINT, u, v, &ring, paint, 1., 3.2, Sweep { shift: Some(centre), ..Sweep::default() });
    };
    // An I section: a web between two flanges.
    let girder = |q: f64, wide: f64, low: f64, high: f64| {
        along(q, 0.03, low, high);
        along(q, wide, low, low + 0.03);
        along(q, wide, high - 0.03, high);
    };
    let at = |d: f64, q: f64, y: f64| b.coord(d, centre(d) + s * q, y);
    let under = |q: f64| {
        let i = line.windows(2).position(|w| q <= w[1][0]).unwrap_or(line.len() - 2);
        let ([p, y, _], [r, h, _]) = (line[i], line[i + 1]);
        y + (h - y) * (q - p) / (r - p) - DEEP
    };
    for (k, foot) in [-1., 1.].into_iter().zip(HEADS) {
        girder(post + k * ROW, 0.26, FLOOR + foot, FLOOR + foot + 0.42);
    }
    for o in [-3.3, -2.45, -0.75, 0.2, 1., 2.5, 3.3] {
        let y = under(post + o);
        girder(post + o, 0.1, y + 0.14, y + DEEP - 0.05);
    }
    // One beam over the columns and one between them (20626: about 3 m apart).
    let step = pitch / 2.;
    let beams: Vec<f64> = js::range(0., js::ceil((v - a) / step)).map(|i| a + (i + 0.5) * step).filter(|d| *d > u + 0.15 && *d < v - 0.15).collect();
    for &d in &beams {
        for w in line.windows(2) {
            let ([q, y, _], [r, h, _]) = (w[0], w[1]);
            for (up, thick, wide) in [(0.015, 0.015, 0.2), (0.15, 0.135, 0.03), (0.285, 0.015, 0.2)] {
                b.rod(Mat::PAINT, at(d, q, y - DEEP + up), at(d, r, h - DEEP + up), thick, paint, wide);
            }
        }
    }
    // Rods from the middle of each beam to the columns' line at the next.
    for w in beams.windows(2) {
        for k in [-1., 1.] {
            let foot = post + k * (ROW - 0.15);
            b.rod(Mat::PAINT, at(w[0], post, under(post) + 0.02), at(w[1], foot, under(foot) - 0.02), 0.014, paint, 0.);
        }
        let eave = line[0][0] + 0.5;
        b.rod(Mat::PAINT, at(w[0], eave, under(eave)), at(w[1], post - ROW - 0.15, under(post - ROW - 0.15)), 0.014, paint, 0.);
    }
}

/// White walls along both sides of the pair of escalators, mint towards the steps,
/// with a white box around the drive at the foot (20626 and 2015). `t` counts from
/// the first riser at `base` along `way`; the steps rise `rise` over `run`.
#[allow(clippy::too_many_arguments)]
pub fn flanks(b: &Batch, x: f64, f: f64, [base, way]: [f64; 2], [run, rise]: [f64; 2]) {
    let at = |t: f64, q: f64, y: f64| b.coord(base + way * t, q, y);
    let rig = Rig { b, at: &at };
    let top = |t: f64| f + 1.15 + js::max(0., t) * rise / run;
    let (white, mint) = (0xe3e6e4, 0xb4d3c5);
    for k in [-1., 1.] {
        let [inner, outer] = [1.24, 1.32].map(|q| x + k * q);
        for [t, r] in [[-0.1, 0.], [0., run / 4.], [run / 4., run / 2.], [run / 2., run * 3. / 4.], [run * 3. / 4., run]] {
            for (q, color, eye) in [(outer, white, x + k * 9.), (inner, mint, x)] {
                let foot = |t: f64| if q == outer { f } else { js::max(f, top(t) - 1.6) };
                rig.quad_to(Mat::PAINT, [at(t, q, foot(t)), at(r, q, foot(r)), at(r, q, top(r)), at(t, q, top(t))], at(t, eye, f), color);
            }
            rig.quad_to(Mat::STEEL, [at(t, inner, top(t)), at(r, inner, top(r)), at(r, outer, top(r)), at(t, outer, top(t))], at(t, x, 1000.), 0xc6cac9);
        }
        // Joints between the panels, on the outer face.
        for t in js::upto(1.2, run - 0.2, 1.2) {
            let q = outer + k * 0.004;
            rig.quad_to(Mat::BASE, [at(t - 0.006, q, f), at(t + 0.006, q, f), at(t + 0.006, q, top(t)), at(t - 0.006, q, top(t))], at(t, x + k * 9., f), 0x9da3a1);
        }
        let (mid, d) = (x + k * 1.42, base - way * 0.6);
        b.box_(Mat::PAINT, d, mid, f + 0.62, 0.4, 1.06, 1.1, white);
        b.box_(Mat::BASE, d, mid, f + 0.045, 0.41, 0.09, 1.11, 0x2f3436);
        b.box_(Mat::PAINT, d, mid, f + 1.165, 0.44, 0.03, 1.14, 0xd2d6d4);
        // Slanting yellow and black stripes on the front edge.
        for i in js::range(0., 6.) {
            let q = x + k * 1.27;
            let y = f + 0.4 + i * 0.12;
            b.box_(Mat::PAINT, base - way * 1.155, q, y, 0.1, 0.12, 0.012, if i % 2. == 0. { 0x1d1f20 } else { 0xe3b021 });
        }
    }
}

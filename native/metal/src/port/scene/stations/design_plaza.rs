//! The silver hall with soft outlines beside exit 1 of Dongdaemun History &
//! Culture Park (1565, 1569, 1694, 1793, 1795, 22415, 22674, 22676, 30533):
//! two bodies of metal panels that lean out over the paving and close to a roof
//! of dark stonecrop, a pale concrete wall and a row of pines towards the road.
//! The building records leave it out. The outline follows OpenStreetMap
//! (relation 10647068, ODbL). Heights and the section are read from the
//! photographs taken from the towers around and are estimates.
use super::line78_town::{cut, ears, ground, tile_of};
use super::lot::{Point, red_pine, within};
use super::town_parts::hash;
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, random};
use crate::scene::land::Land;
use crate::scene::seoul_landmarks::pavement;

/// The widest line of the shell, evenly spaced, the outside on the right hand.
const PLAN: [Point; 246] = [
    [2800.4, -218.7], [2799.1, -215.2], [2798.1, -211.7], [2797.1, -208.3], [2796.2, -204.8], [2795.2, -201.4], [2794.3, -197.9], [2793.3, -194.5],
    [2792.3, -191.1], [2791.4, -187.6], [2790.4, -184.2], [2789.5, -180.7], [2788.5, -177.3], [2787.5, -173.9], [2786.6, -170.4], [2785.6, -167.],
    [2784.7, -163.5], [2783.7, -160.1], [2782.8, -156.6], [2781.8, -153.2], [2780.8, -149.7], [2779.9, -146.3], [2778.9, -142.9], [2778.1, -139.7],
    [2777.5, -136.5], [2777.4, -133.3], [2777.9, -130.], [2779.3, -126.7], [2781.7, -123.6], [2784.7, -120.8], [2787.6, -118.3], [2789.6, -115.9],
    [2789.4, -113.7], [2786.9, -111.9], [2783.4, -110.6], [2779.7, -109.7], [2776.2, -108.9], [2772.6, -108.], [2769.3, -107.1], [2766.2, -106.],
    [2763.4, -104.8], [2760.7, -103.5], [2758., -102.1], [2755.3, -100.6], [2752.8, -99.], [2750.2, -97.], [2747.7, -94.9], [2745.3, -92.7],
    [2743., -90.5], [2740.7, -88.2], [2738.5, -85.6], [2736.2, -82.8], [2733.9, -79.7], [2731.6, -76.6], [2729.3, -73.6], [2727., -70.5],
    [2724.7, -67.4], [2722.5, -64.3], [2720.3, -61.1], [2718.3, -58.], [2716.3, -54.8], [2714.5, -51.6], [2712.7, -48.2], [2711., -44.5],
    [2709.4, -40.2], [2708.2, -35.5], [2707.6, -30.7], [2707.6, -26.4], [2708.1, -22.7], [2708.9, -19.2], [2710.2, -15.8], [2712.2, -12.1],
    [2714.8, -8.7], [2717.5, -5.6], [2720.2, -2.8], [2722.9, -0.1], [2725.7, 2.5], [2728.6, 5.], [2731.7, 7.4], [2734.9, 9.7],
    [2738.3, 12.1], [2742.1, 14.4], [2746.3, 16.5], [2750.3, 18.2], [2753.9, 19.4], [2757.2, 20.2], [2760.6, 20.7], [2764.7, 21.],
    [2769.2, 21.1], [2773.6, 20.8], [2777.6, 20.3], [2781.5, 19.6], [2785.3, 18.7], [2789., 17.7], [2792.7, 16.5], [2796.3, 15.2],
    [2799.9, 13.8], [2803.3, 12.5], [2806.6, 11.1], [2809.7, 9.8], [2812.8, 8.4], [2816., 7.], [2819.2, 5.5], [2822.5, 4.1],
    [2825.9, 2.6], [2829.2, 1.2], [2832.5, -0.3], [2835.8, -1.8], [2839.1, -3.2], [2842.4, -4.7], [2845.8, -6.1], [2849.1, -7.6],
    [2852.4, -9.], [2855.7, -10.5], [2859., -12.], [2862.3, -13.4], [2865.7, -14.9], [2869., -16.4], [2872.5, -18.], [2876.1, -20.],
    [2879.8, -22.1], [2883.4, -24.4], [2886.5, -26.7], [2889., -29.], [2890.6, -31.6], [2891.3, -34.5], [2891., -37.5], [2889.9, -40.4],
    [2888.1, -43.1], [2886., -45.5], [2883.9, -47.3], [2881.8, -48.5], [2879.4, -49.], [2876.7, -49.], [2873.4, -48.7], [2869.9, -48.4],
    [2866.2, -48.1], [2862.6, -47.7], [2859., -47.4], [2855.4, -47.], [2851.8, -46.7], [2848.1, -46.4], [2844.5, -46.], [2840.9, -45.7],
    [2837.3, -45.3], [2833.6, -45.], [2830., -44.6], [2826.4, -44.3], [2822.8, -44.], [2819.2, -43.6], [2815.5, -43.3], [2811.9, -42.9],
    [2808.3, -42.6], [2804.7, -42.2], [2801., -41.9], [2797.4, -41.6], [2793.8, -41.2], [2790.2, -40.9], [2786.6, -40.5], [2782.9, -40.2],
    [2779.4, -39.9], [2776.3, -40.], [2774.3, -40.9], [2774.4, -42.5], [2776.4, -44.4], [2779.5, -46.1], [2782.7, -47.9], [2785.9, -49.6],
    [2789.1, -51.3], [2792.4, -53.], [2795.6, -54.8], [2798.8, -56.5], [2802.1, -58.2], [2805.3, -59.9], [2808.5, -61.6], [2811.7, -63.4],
    [2815., -65.1], [2818.5, -67.], [2822.1, -69.], [2825.8, -71.4], [2829.2, -74.], [2832.1, -76.8], [2834.5, -79.4], [2836.5, -82.],
    [2838.3, -84.6], [2839.9, -87.4], [2841.3, -90.3], [2842.8, -93.7], [2844.2, -97.5], [2845.4, -101.2], [2846.3, -104.5], [2846.9, -107.6],
    [2847.5, -110.6], [2847.8, -113.7], [2848.1, -116.7], [2848.3, -119.8], [2848.5, -122.9], [2848.5, -126.], [2848.6, -129.2], [2848.6, -132.6],
    [2848.6, -136.1], [2848.6, -139.6], [2848.6, -143.1], [2848.6, -146.6], [2848.6, -150.2], [2848.6, -153.7], [2848.6, -157.2], [2848.6, -160.8],
    [2848.5, -164.3], [2848.5, -167.8], [2848.5, -171.3], [2848.5, -174.9], [2848.5, -178.4], [2848.5, -181.9], [2848.5, -185.4], [2848.5, -189.],
    [2848.5, -192.7], [2848.4, -196.7], [2847.9, -200.9], [2847.1, -205.1], [2846., -209.1], [2844.9, -212.8], [2843.9, -216.4], [2842.8, -219.9],
    [2841.8, -223.5], [2840.7, -227.], [2839.6, -230.6], [2838.5, -234.3], [2837.1, -237.9], [2835.5, -241.2], [2833.9, -243.6], [2832.1, -245.2],
    [2830., -246.3], [2827.2, -247.], [2824.1, -247.1], [2821.2, -246.8], [2818.9, -245.9], [2816.9, -244.7], [2815.1, -243.2], [2813.5, -241.5],
    [2811.8, -239.2], [2809.9, -236.3], [2807.8, -233.], [2805.8, -229.6], [2803.8, -226.], [2802., -222.3],
];
/// How far the shell reaches inwards from the widest line, both at the foot and
/// where the roof begins.
const REACH: f64 = 9.;
/// Share of the reach and share of the height, from the foot to the roof.
const SECTION: [[f64; 2]; 11] = [
    [0.55, 0.],
    [0.36, 0.12],
    [0.17, 0.26],
    [0.05, 0.4],
    [0., 0.52],
    [0.035, 0.64],
    [0.12, 0.76],
    [0.27, 0.87],
    [0.5, 0.945],
    [0.75, 0.985],
    [1., 1.],
];
/// Places on the roof with their height above the sea.
const TOPS: [[f64; 3]; 10] = [
    [2738., -22., 49.5],
    [2770., 0., 48.],
    [2820., -22., 43.5],
    [2880., -36., 39.],
    [2752., -62., 48.],
    [2800., -88., 46.],
    [2822., -150., 48.],
    [2800., -185., 47.],
    [2826., -225., 42.5],
    [2826., -246., 40.],
];
/// The valley between the two bodies.
const VALLEY: [Point; 2] = [[2791., -115.], [2849., -104.]];
/// The open ground around it up to the roads, which cut it further.
const PLAZA: [Point; 13] = [
    [2642., 0.],
    [2668., -19.],
    [2794., -241.],
    [2818., -272.],
    [2832., -268.],
    [2856., -250.],
    [2860., -200.],
    [2862., -84.],
    [2898., -60.],
    [2906., -34.],
    [2954., -19.],
    [2841., 22.],
    [2775., 40.],
];
const CENTRE: Point = [2790., -90.];
const CONCRETE: u32 = 0xb9b6ae;

pub fn has_design_plaza(tile: (i32, i32)) -> bool {
    tile == tile_of(CENTRE[0], CENTRE[1])
}
/// Whether a plant of this width would reach the plaza.
pub fn design_ground(x: f64, z: f64, width: f64) -> bool {
    if !(2630. ..2966.).contains(&x) || !(-284. ..52.).contains(&z) {
        return false;
    }
    let r = js::min(width * 0.4, 3.);
    [[0., 0.], [1., 0.], [-1., 0.], [0., 1.], [0., -1.]].iter().any(|[d, e]| within(&PLAZA, x + d * r, z + e * r))
}

/// Height of the roof above the sea.
fn roof(x: f64, z: f64) -> f64 {
    let (mut sum, mut all) = (0., 0.);
    for [a, b, y] in TOPS {
        let near = 1. / js::pow((x - a) * (x - a) + (z - b) * (z - b) + 150., 1.5);
        sum += near * y;
        all += near;
    }
    let [a, b] = VALLEY;
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let off = ((x - a[0]) * dz - (z - a[1]) * dx) / js::hypot(&[dx, dz]) / 7.;
    sum / all - 4.5 * js::exp(-off * off)
}
/// Whether stonecrop grows here. The nose at the crossroads and the arm to the
/// east are bare metal.
fn planted(x: f64, z: f64) -> bool {
    let oval = |a: f64, b: f64, r: f64, s: f64| js::hypot(&[(x - a) / r, (z - b) / s]) < 1.;
    let [a, b] = VALLEY;
    let north = (x - a[0]) * (b[1] - a[1]) - (z - a[1]) * (b[0] - a[0]) > 0.;
    if north { oval(2818., -176., 40., 64.) } else { oval(2772., -76., 58., 33.) }
}
/// Unit directions towards the inside, softened at the corners.
fn inwards() -> Vec<Point> {
    let n = PLAN.len();
    let unit = |[x, z]: Point| {
        let l = js::hypot(&[x, z]);
        [x / l, z / l]
    };
    let mut to: Vec<Point> = (0..n)
        .map(|i| {
            let (a, b) = (PLAN[(i + n - 1) % n], PLAN[(i + 1) % n]);
            unit([b[1] - a[1], a[0] - b[0]])
        })
        .collect();
    for _ in 0..2 {
        to = (0..n)
            .map(|i| {
                let (a, m, b) = (to[(i + n - 1) % n], to[i], to[(i + 1) % n]);
                unit([a[0] + m[0] + b[0], a[1] + m[1] + b[1]])
            })
            .collect();
    }
    to
}
fn ring(to: &[Point], share: f64) -> Vec<Point> {
    PLAN.iter().zip(to).map(|(p, q)| [p[0] + q[0] * REACH * share, p[1] + q[1] * REACH * share]).collect()
}

pub fn design_plaza(b: &Batch, land: &dyn Land, tile: (i32, i32)) {
    if !has_design_plaza(tile) {
        return;
    }
    ground(b, land, &PLAZA, [0xb4b3ae, 0xa3a29e]);
    let to = inwards();
    shell(b, land, &to);
    outworks(b, land, &to);
}
fn shell(b: &Batch, land: &dyn Land, to: &[Point]) {
    let n = PLAN.len();
    // Below the ground all along the widest line and the foot.
    let foot: Vec<f64> = PLAN
        .iter()
        .zip(to)
        .map(|(p, q)| js::min(pavement(land, p[0], p[1]), pavement(land, p[0] + q[0] * REACH, p[1] + q[1] * REACH)) - 0.6)
        .collect();
    let level = |k: usize| -> Vec<Vector3> {
        let [share, high] = SECTION[k];
        let at = ring(to, share);
        at.iter().zip(&foot).map(|(p, y)| v3(p[0], y + (roof(p[0], p[1]) - y) * high, p[1])).collect()
    };
    let mut low = level(0);
    for k in 1..SECTION.len() {
        let high = level(k);
        for i in 0..n {
            let j = (i + 1) % n;
            let tone = [0xb9bdc0, 0xb4b8bb, 0xbdc0c3, 0xafb3b7][(hash([i as f64, k as f64, 3.]) * 4.) as usize % 4];
            b.quad(Mat::STEEL, low[i], low[j], high[j], high[i], tone, 6.);
        }
        low = high;
    }
    // The roof in small tiles, so that it follows the swell and the planting
    // ends in a soft line.
    const SIZE: f64 = 3.;
    let rim = ring(to, 1.);
    for ear in ears(&rim) {
        let first = |axis: usize| js::floor(js::min_of(ear.iter().map(|p| p[axis])) / SIZE);
        let last = |axis: usize| js::ceil(js::max_of(ear.iter().map(|p| p[axis])) / SIZE);
        for i in js::range(first(0), last(0)) {
            for j in js::range(first(1), last(1)) {
                let (x, z) = (i * SIZE, j * SIZE);
                let tile = cut([[x, z], [x + SIZE, z], [x + SIZE, z + SIZE], [x, z + SIZE]], &ear);
                let pick = hash([i, j, 5.]);
                let (key, tone) = if planted(x + SIZE / 2., z + SIZE / 2.) {
                    (Mat::BASE, [0x6f5648, 0x77604c, 0x685145, 0x6d6a4a][(pick * 4.) as usize % 4])
                } else {
                    (Mat::STEEL, [0xb9bdc0, 0xb4b8bb][(pick * 2.) as usize % 2])
                };
                let at = |p: Point| v3(p[0], roof(p[0], p[1]), p[1]);
                for k in 2..tile.len() {
                    let (p, q, r) = (at(tile[0]), at(tile[k - 1]), at(tile[k]));
                    // `cut` keeps the order of the square, which faces down.
                    b.quad(key, r, q, p, p, tone, 6.);
                }
            }
        }
    }
}
/// The wall that rises along the road side, and pines on the paving before it.
fn outworks(b: &Batch, land: &dyn Land, to: &[Point]) {
    let out = |i: usize, o: f64| -> Point { [PLAN[i][0] - to[i][0] * o, PLAN[i][1] - to[i][1] * o] };
    let free = |p: Point| !land.paving(p[0], p[1]).is_finite() && within(&PLAZA, p[0], p[1]);
    let rng = random(422.);
    let mut step = 0;
    for i in 0..PLAN.len() - 1 {
        let [x, z] = PLAN[i];
        if x > 2764. || !(-100. ..-4.).contains(&z) || PLAN[i + 1][0] > 2764. {
            continue;
        }
        let (a, q) = (out(i, 7.), out(i + 1, 7.));
        let (c, e) = (out(i, 7.7), out(i + 1, 7.7));
        if [a, q, c, e].into_iter().all(free) {
            // Low at both ends, 2.4 m in the middle.
            let top = |z: f64| 0.8 + 1.6 * js::sin(js::PI * js::max(0., js::min(1., (z + 102.) / 100.)));
            let at = |p: Point, h: f64| v3(p[0], pavement(land, p[0], p[1]) + h, p[1]);
            let (s, t) = (top(PLAN[i][1]), top(PLAN[i + 1][1]));
            b.quad(Mat::CEMENT, at(c, -0.5), at(e, -0.5), at(e, t), at(c, s), CONCRETE, 6.);
            b.quad(Mat::CEMENT, at(q, -0.5), at(a, -0.5), at(a, s), at(q, t), CONCRETE, 6.);
            b.quad(Mat::CEMENT, at(c, s), at(e, t), at(q, t), at(a, s), CONCRETE, 6.);
        }
        step += 1;
        let p = out(i, 12.5 + rng.next() * 3.);
        if step % 2 == 0 && free(p) && [[2., 0.], [-2., 0.], [0., 2.], [0., -2.]].iter().all(|[d, e]| free([p[0] + d, p[1] + e])) {
            red_pine(b, v3(p[0], pavement(land, p[0], p[1]), p[1]), 8. + rng.next() * 2.5, &rng);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::stations::town_parts::sides;

    fn crossings(plan: &[Point]) -> usize {
        let side = |a: Point, b: Point, p: Point| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
        let all: Vec<_> = sides(plan).collect();
        let mut found = 0;
        for (i, a, b) in &all {
            for (j, c, d) in &all {
                if j > i {
                    let apart = side(*a, *b, *c) * side(*a, *b, *d) >= -1e-9 || side(*c, *d, *a) * side(*c, *d, *b) >= -1e-9;
                    found += usize::from(!apart);
                }
            }
        }
        found
    }
    /// The shell leans in from the widest line without folding over itself.
    #[test]
    fn the_shell_stays_open() {
        let to = inwards();
        for [share, _] in SECTION {
            let ring = ring(&to, share);
            assert_eq!(crossings(&ring), 0, "{share}");
            if share > 0. {
                assert!(ring.iter().all(|p| within(&PLAN, p[0], p[1])), "{share}");
            }
        }
    }
    /// The roof lies well above the ground everywhere and swells gently.
    #[test]
    fn the_roof_is_smooth() {
        for p in ring(&inwards(), 1.) {
            let y = roof(p[0], p[1]);
            assert!((37. ..51.).contains(&y), "{p:?} {y}");
            assert!(js::abs(roof(p[0] + 1., p[1]) - y) < 1.);
        }
    }
}

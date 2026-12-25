//! The silver hall with soft outlines beside exit 1 of Dongdaemun History &
//! Culture Park (1565, 1569, 1694, 1793, 1795, 22415, 22674, 22676, 30533):
//! two bodies of metal panels that lean out over the paving and close to a roof
//! of dark stonecrop, a pale concrete wall and a row of pines towards the road.
//! The building records leave it out. The outline follows OpenStreetMap
//! (relation 10647068, ODbL). Heights and the section are read from the
//! photographs taken from the towers around and are estimates.
use super::line78_town::{cut, ears, ground};
use super::lot::{Point, red_pine, within};
use super::town_parts::hash;
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, random};
use crate::scene::land::Land;
use crate::scene::seoul_landmarks::pavement;

/// The widest line of the shell, evenly spaced, the outside on the right hand.
const PLAN: [Point; 249] = [
    [2800.5, -226.], [2799.4, -222.7], [2798.4, -219.3], [2797.4, -215.7], [2796.4, -212.2], [2795.5, -208.7], [2794.5, -205.2], [2793.5, -201.7],
    [2792.6, -198.1], [2791.6, -194.6], [2790.6, -191.1], [2789.6, -187.6], [2788.7, -184.], [2787.7, -180.5], [2786.7, -177.], [2785.8, -173.5],
    [2784.8, -170.], [2783.8, -166.4], [2782.9, -162.9], [2781.9, -159.4], [2780.9, -155.9], [2780., -152.4], [2779., -149.], [2778.2, -145.8],
    [2777.6, -143.1], [2777.3, -140.8], [2777.4, -138.3], [2777.9, -135.5], [2779.4, -132.3], [2781.8, -129.1], [2784.8, -126.3], [2787.7, -123.7],
    [2789.7, -121.3], [2789.5, -119.], [2787., -117.2], [2783.5, -115.9], [2779.8, -115.], [2776.2, -114.1], [2772.6, -113.2], [2769.3, -112.3],
    [2766.2, -111.2], [2763.3, -110.], [2760.6, -108.7], [2757.9, -107.2], [2755.2, -105.7], [2752.7, -104.], [2750.1, -102.], [2747.6, -99.9],
    [2745.2, -97.6], [2742.8, -95.3], [2740.6, -92.9], [2738.4, -90.5], [2736.3, -87.8], [2734.2, -85.1], [2732.2, -82.3], [2730.1, -79.5],
    [2728.1, -76.8], [2726.1, -74.], [2724., -71.2], [2722., -68.3], [2720., -65.2], [2718., -62.], [2716., -58.8], [2714.2, -55.5],
    [2712.4, -52.1], [2710.6, -48.3], [2709., -43.9], [2707.8, -39.1], [2707.2, -34.2], [2707.2, -29.8], [2707.7, -26.], [2708.5, -22.5],
    [2709.9, -18.9], [2711.9, -15.2], [2714.5, -11.7], [2717.2, -8.5], [2719.8, -5.7], [2722.6, -2.9], [2725.4, -0.2], [2728.4, 2.3],
    [2731.4, 4.8], [2734.6, 7.1], [2738.1, 9.6], [2741.9, 11.9], [2746.1, 14.1], [2750.2, 15.8], [2753.8, 17.], [2757.1, 17.8],
    [2760.6, 18.4], [2764.7, 18.7], [2769.2, 18.8], [2773.6, 18.4], [2777.7, 17.9], [2781.6, 17.2], [2785.4, 16.4], [2789.2, 15.3],
    [2792.9, 14.], [2796.6, 12.7], [2800.1, 11.3], [2803.6, 10.], [2806.9, 8.6], [2810.1, 7.2], [2813.2, 5.8], [2816.4, 4.4],
    [2819.7, 2.9], [2823., 1.4], [2826.3, -0.1], [2829.7, -1.6], [2833., -3.1], [2836.3, -4.6], [2839.7, -6.1], [2843., -7.6],
    [2846.4, -9.], [2849.7, -10.5], [2853.1, -12.], [2856.4, -13.5], [2859.7, -15.], [2863.1, -16.5], [2866.4, -18.], [2869.8, -19.5],
    [2873.3, -21.2], [2876.9, -23.2], [2880.6, -25.4], [2884.2, -27.7], [2887.3, -30.1], [2889.8, -32.5], [2891.4, -35.1], [2892.1, -38.1],
    [2891.8, -41.1], [2890.7, -44.1], [2888.9, -46.9], [2886.8, -49.3], [2884.7, -51.2], [2882.6, -52.3], [2880.2, -52.8], [2877.4, -52.9],
    [2874.1, -52.6], [2870.5, -52.3], [2866.9, -51.9], [2863.2, -51.6], [2859.6, -51.2], [2855.9, -50.9], [2852.3, -50.5], [2848.6, -50.2],
    [2845., -49.9], [2841.3, -49.5], [2837.7, -49.2], [2834., -48.8], [2830.4, -48.4], [2826.8, -48.1], [2823.1, -47.8], [2819.5, -47.4],
    [2815.8, -47.], [2812.2, -46.7], [2808.5, -46.4], [2804.9, -46.], [2801.2, -45.7], [2797.6, -45.3], [2793.9, -44.9], [2790.3, -44.6],
    [2786.6, -44.2], [2783., -43.9], [2779.4, -43.6], [2776.3, -43.7], [2774.4, -44.6], [2774.4, -46.3], [2776.5, -48.1], [2779.5, -49.9],
    [2782.8, -51.7], [2786., -53.5], [2789.3, -55.2], [2792.5, -57.], [2795.8, -58.7], [2799.1, -60.5], [2802.3, -62.3], [2805.6, -64.],
    [2808.8, -65.8], [2812.1, -67.6], [2815.4, -69.4], [2818.8, -71.3], [2822.5, -73.4], [2826.2, -75.8], [2829.6, -78.5], [2832.6, -81.3],
    [2835., -84.], [2837., -86.6], [2838.8, -89.3], [2840.4, -92.1], [2841.9, -95.1], [2843.3, -98.6], [2844.8, -102.5], [2846., -106.3],
    [2846.8, -109.7], [2847.5, -112.8], [2848., -115.9], [2848.4, -119.], [2848.7, -122.1], [2848.9, -125.2], [2849.1, -128.4], [2849.1, -131.6],
    [2849.2, -134.9], [2849.2, -138.3], [2849.2, -141.9], [2849.2, -145.5], [2849.2, -149.1], [2849.2, -152.7], [2849.2, -156.3], [2849.2, -159.9],
    [2849.2, -163.5], [2849.1, -167.1], [2849.1, -170.7], [2849.1, -174.3], [2849.1, -177.9], [2849.1, -181.5], [2849.1, -185.1], [2849.1, -188.7],
    [2849.1, -192.3], [2849.1, -195.9], [2849.1, -199.8], [2848.9, -203.9], [2848.5, -208.2], [2847.6, -212.5], [2846.5, -216.5], [2845.5, -220.4],
    [2844.4, -224.], [2843.3, -227.6], [2842.3, -231.3], [2841.2, -234.9], [2840.1, -238.5], [2838.9, -242.3], [2837.6, -246.], [2836., -249.3],
    [2834.4, -251.8], [2832.6, -253.5], [2830.4, -254.6], [2827.6, -255.3], [2824.5, -255.5], [2821.6, -255.], [2819.3, -254.1], [2817.3, -253.],
    [2815.5, -251.5], [2813.9, -249.7], [2812.1, -247.4], [2810.2, -244.5], [2808.2, -241.2], [2806.3, -237.9], [2804.6, -234.9], [2803.2, -232.],
    [2801.8, -229.1],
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
/// Middle of the hall.
pub(super) const CENTRE: Point = [2790., -90.];
const CONCRETE: u32 = 0xb9b6ae;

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

pub(super) fn design_plaza(b: &Batch, land: &dyn Land) {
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

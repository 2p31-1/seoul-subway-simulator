//! src/scene/stations/pungsan.ts
use crate::course::{Course, Platform};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::rail_ground::{bank_surface, rail_foot};
use crate::scene::way::gap_at;

// Pungsan lies in a cutting between two walls of split stone, with a strip of
// empty track bed between each platform and its wall. Photographs are listed
// in docs/seoul-station-survey.md. The height is read off the canopy, the
// ends of the walls follow the terrain model.
fn gyeongui(c: &Course) -> bool {
    matches!(&*c.line.code, "Kc" | "KcS")
}
pub fn pungsan(c: &Course, st: &Platform) -> bool {
    gyeongui(c) && st.stop.code == "K325"
}

/// Top of the wall above the rail, by distance towards Baengma from the stop.
const CREST: [[f64; 2]; 8] = [
    [-400., 0.5],
    [-300., 2.4],
    [-170., 4.6],
    [-90., 6.3],
    [90., 6.3],
    [180., 4.8],
    [300., 2.6],
    [400., 0.5],
];
fn stone_top(u: f64) -> f64 {
    if u <= CREST[0][0] {
        return 0.5;
    }
    let found = CREST.windows(2).find(|w| u <= w[1][0]);
    found.map_or(0.5, |w| {
        let ([p, h], [q, y]) = (w[0], w[1]);
        h + (y - h) * (u - p) / (q - p)
    })
}
/// Reach of the terrain cut beside the walls, instead of a broad valley.
/// Sinchon on the branch to Seoul Station has its own tiled walls.
pub fn stone_cut(c: &Course, d: f64) -> Option<[f64; 2]> {
    if !gyeongui(c) {
        return None;
    }
    let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code);
    let sinchon = at("P314").filter(|_| c.line.code == "KcS");
    let near = sinchon.is_some_and(|st| js::abs(d - st.d) < st.half + 20.) || at("K325").is_some_and(|st| js::abs(d - st.d) < 400.);
    near.then_some([34., 84.])
}

/// Pale grey blocks, weathered darker along the joints (#352, #36817, #46864).
const STONE: u32 = 0xc6c5bf;
const JOINT: u32 = 0x9c9b95;
const RELIEF: u32 = 0xcfcdc6;
const CUT: u32 = 0x96948e;
/// Outlines on the panels, metres from their centre.
type Line = &'static [(f64, f64)];
const CARVINGS: [&[Line]; 3] = [
    // Two cranes in flight over a strip of cloud.
    &[
        &[(-1.7, 0.1), (-1.25, 0.16), (-0.95, 0.42), (-0.7, 0.12), (-0.3, 0.2), (-0.75, -0.02), (-1.25, 0.02), (-1.7, 0.1)],
        &[(0.2, -0.1), (0.65, -0.02), (0.9, 0.34), (1.15, -0.02), (1.6, 0.1), (1.1, -0.2), (0.65, -0.18), (0.2, -0.1)],
        &[(-1.8, -0.5), (-1.3, -0.42), (-0.7, -0.52), (0., -0.44)],
    ],
    // A crane standing in the reeds.
    &[
        &[(-0.5, -0.6), (-0.45, -0.15), (-0.75, 0.05), (-0.3, 0.2), (0.1, 0.02), (-0.2, -0.12), (-0.45, -0.15)],
        &[(-0.3, 0.2), (-0.12, 0.5), (0.12, 0.55)],
        &[(0.7, -0.65), (0.85, 0.), (1.05, 0.45)],
        &[(1., -0.65), (1.05, -0.1), (1.35, 0.3)],
        &[(1.3, -0.65), (1.3, -0.2), (1.65, 0.05)],
        &[(-1.8, -0.62), (1.85, -0.62)],
    ],
    // Hills above the water.
    &[
        &[(-1.9, -0.2), (-1.3, 0.35), (-0.8, 0.02), (-0.2, 0.55), (0.5, -0.05), (1., 0.28), (1.8, -0.2)],
        &[(-1.7, -0.42), (-0.9, -0.36), (-0.2, -0.44)],
        &[(0.1, -0.56), (0.8, -0.5), (1.7, -0.58)],
    ],
];
pub fn stone_walls(b: &Batch, st: &Platform, lo: f64, hi: f64) {
    let c = &*b.course;
    let dir = c.dir;
    let gap = gap_at(c, st.d);
    let top = |d: f64| stone_top((d - st.d) * dir);
    let (from, to) = (st.d - 398., st.d + 398.);
    for s in [-1., 1.] {
        // Clear of the platform by the width of the lifted track.
        let reach = if s < 0. { -lo } else { hi - gap } + 4.7;
        let axis = |d: f64| if s < 0. { -reach } else { gap_at(c, d) + reach };
        let side = |points: &[ProfilePoint]| -> Vec<ProfilePoint> {
            if s > 0. {
                points.to_vec()
            } else {
                points.iter().rev().map(|&[x, y, k]| P3(-x, y, k)).collect()
            }
        };
        let along = || Sweep {
            shift: Some(&axis),
            ..Sweep::default()
        };
        // 99 stands for the coping, 98 for half a metre below it.
        let lift = |d: f64, _: f64, y: f64| {
            if y == 99. {
                top(d)
            } else if y == 98. {
                top(d) - 0.5
            } else {
                y
            }
        };
        let face = side(&[P(-0.35, -1.4), P(0., 99.), P(0.45, 99.), P(0.45, 98.)]);
        b.sweep_with(
            Mat::BASE,
            from,
            to,
            &face,
            STONE,
            2.6,
            8.,
            Sweep {
                height: Some(&lift),
                ..along()
            },
        );
        // Courses of split blocks, on the slight batter of the face. The upright
        // joints are drawn beside the platforms only.
        let flush = |d: f64, h: f64| axis(d) - s * (0.37 - 0.35 * (h + 1.4) / (top(d) + 1.4));
        for (k, y) in js::upto(-0.4, 6.2, 0.42).enumerate() {
            let h = |d: f64| js::min(y, top(d) - 0.08);
            let q = |d: f64| flush(d, h(d));
            let level = |d: f64, _: f64, v: f64| h(d) + v;
            let line = Sweep {
                shift: Some(&q),
                height: Some(&level),
                ..Sweep::default()
            };
            b.sweep_with(Mat::PAINT, from, to, &side(&[P(0., 0.), P(0., 0.035)]), JOINT, 2., 14., line);
            if !(0. ..=5.6).contains(&y) {
                continue;
            }
            for d in js::upto(st.d - st.half + (k % 2) as f64 * 0.6, st.d + st.half, 1.2) {
                let (x, q) = (flush(d, y), flush(d, y + 0.42));
                let p = |o: f64, x: f64, y: f64| b.coord(d + o, x, y);
                b.quad(Mat::PAINT, p(-0.015, x, y), p(0.015, x, y), p(0.015, q, y + 0.42), p(-0.015, q, y + 0.42), JOINT, 1.);
            }
        }
        // Smooth panels with cranes, reeds and hills cut into them.
        for k in 0..19 {
            let d = st.d + dir * (-81. + 9. * k as f64);
            let x = axis(d) - s * 0.2;
            b.box_(Mat::BASE, d, x, 3.25, 0.12, 1.55, 4.1, RELIEF);
            let z = x - s * 0.065;
            for pair in CARVINGS[k % CARVINGS.len()].iter().flat_map(|line| line.windows(2)) {
                let ((o, y), (u, v)) = (pair[0], pair[1]);
                let l = js::hypot(&[u - o, v - y]);
                let (n, m) = (-(v - y) / l * 0.018, (u - o) / l * 0.018);
                b.quad(
                    Mat::PAINT,
                    b.coord(d + o - n, z, 3.25 + y - m),
                    b.coord(d + u - n, z, 3.25 + v - m),
                    b.coord(d + u + n, z, 3.25 + v + m),
                    b.coord(d + o + n, z, 3.25 + y + m),
                    CUT,
                    1.,
                );
            }
        }
        // Grey downpipes.
        for u in js::through(-67.5, 67.5, 27.) {
            let d = st.d + dir * u;
            b.box_(Mat::BASE, d, axis(d) - s * 0.24, 2.6, 0.22, 7., 0.34, 0x9aa9b4);
        }
        // Cable pipes along the foot, rail on the coping and grass above.
        for y in [0.05, 0.3] {
            let pipe = side(&[P(-0.62, y), P(-0.62, y + 0.12), P(-0.5, y + 0.12)]);
            b.sweep_with(Mat::STEEL, from, to, &pipe, 0xa7a9a5, 2., 8., along());
        }
        let coping = |d: f64, _: f64, v: f64| top(d) + v;
        for y in [0.55, 1.05] {
            let rail = side(&[P(0.2, y), P(0.2, y + 0.05), P(0.25, y + 0.05)]);
            b.sweep_with(
                Mat::STEEL,
                from,
                to,
                &rail,
                0x8f9896,
                2.,
                8.,
                Sweep {
                    height: Some(&coping),
                    ..along()
                },
            );
        }
        for d in js::upto(from + 1.6, to, 3.2) {
            b.box_(Mat::STEEL, d, axis(d) + s * 0.22, top(d) + 0.53, 0.05, 1.08, 0.05, 0x8f9896);
        }
        let slope = |d: f64, x: f64, y: f64| {
            let high = top(d) - 0.42;
            if y == 1. {
                high
            } else {
                js::min(high, rail_foot(c, d, axis(d) + x, top(d) - 1.3, 0., 0.) + 0.85)
            }
        };
        let grass = side(&[P(0.45, 1.), P(5., 1.), P(40., 0.)]);
        b.sweep_with(
            bank_surface(b),
            from,
            to,
            &grass,
            0xffffff,
            23.,
            8.,
            Sweep {
                height: Some(&slope),
                ..along()
            },
        );
        // Grass has taken the bed of the lifted track.
        let bed = side(&[P(-4.65, -0.72), P(-2.4, -0.55), P(-0.3, -0.66)]);
        b.sweep_with(bank_surface(b), st.d - st.half - 4., st.d + st.half + 4., &bed, 0xe9e2c8, 9., 8., along());
    }
}

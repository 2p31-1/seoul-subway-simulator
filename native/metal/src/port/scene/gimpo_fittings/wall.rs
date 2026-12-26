//! 김포공항역의 벽 마감. 24834·43634의 B2 대판과 은색 기둥,
//! 31365·36890·53920의 환승통로 패널과 검은 걸레받이.
//! 패널 크기와 접합 깊이는 사진 비례로 추정했다. 29520의 보라색 띠는
//! 5호선 승강장 쪽 기존 벽에만 두며, 이 마감은 출입구를 가로지르지 않는다.
use super::*;

/// Mount on the bare wall, in place of the old panel joints and skirting.
/// Split at each door, lift opening, ramp landing and change of ceiling.
#[derive(Clone, Copy, Debug)]
pub enum Wall {
    /// Flat wall of the hall or the transfer passage.
    Panel { width: f64, height: f64 },
    /// Width is the horizontal run. The height is measured vertically.
    Ramp { width: f64 },
    /// Two vertical seams on one 670 mm flat of an existing B2 column.
    /// Retain its round ends, horizontal bands and rubber foot.
    Pier { height: f64 },
}

const PROJECTION: f64 = 0.026;
const FACE: f64 = 0.016;
const KICK: f64 = 0.15;
const JOINT: f64 = 0.008;
const BAND: f64 = 3.55;
const FLAT: f64 = 0.67;
// B2 column wrap bands at 2.4 m intervals and the foot on B1.
const RINGS: [[f64; 2]; 5] = [
    [2.4, 2.414],
    [4.8, 4.814],
    [7.2, 7.214],
    [7.4, 7.6],
    [9.6, 9.614],
];

pub(super) fn size(kind: Wall) -> [f64; 3] {
    match kind {
        Wall::Panel { width, height } => [width, height, PROJECTION],
        Wall::Ramp { width } => [width, 3.10, PROJECTION],
        Wall::Pier { height } => [FLAT, height, 0.014],
    }
}

pub(super) fn valid(kind: Wall) -> bool {
    let [w, h, _] = size(kind);
    // Rooms are supplied as differences of coordinates, e.g. 19.365 - 7.665.
    let limit = if matches!(kind, Wall::Pier { .. }) {
        11.
    } else {
        11.7
    };
    (0.30..=12. + 1e-9).contains(&w) && (2.4..=limit + 1e-9).contains(&h)
}

/// From left to right, bottom to top. Leave the shadow of the backer
/// visible in the joints. Cut each horizontal row at the same x.
fn panels(w: f64, h: f64, mut emit: impl FnMut([f64; 2], [f64; 2], u32)) {
    let tall = h >= 4.;
    let pitch = if tall { 1.875 } else { 1.20 };
    let nx = (w / pitch).round().max(1.) as i32;
    let x = |i: i32| w * (f64::from(i) / f64::from(nx) - 0.5);
    let tint = if tall {
        [0xe5e4df, 0xe3e3e0, 0xe2e1de, 0xe6e5e2]
    } else {
        [0xe0e0de, 0xe3e4e3, 0xe2e2df, 0xe1e2e0]
    };
    let mut row = |lo, hi| {
        for i in 0..nx {
            emit(
                [x(i) + JOINT, x(i + 1) - JOINT],
                [lo + JOINT, hi - JOINT],
                tint[i as usize % 4],
            );
        }
    };
    let top = h - 0.065;
    if tall {
        row(KICK, 1.88);
        row(1.88, BAND - 0.016);
        let bottom = BAND + 0.016;
        let rows = ((top - bottom) / 1.86).round().max(1.) as i32;
        let at = |j| bottom + (top - bottom) * f64::from(j) / f64::from(rows);
        for j in 0..rows {
            row(at(j), at(j + 1));
        }
    } else {
        // 36890: a tall centre panel over a shallow lower course.
        let cap = (h - 0.39).min(2.48);
        row(KICK, 0.54);
        row(0.54, cap);
        row(cap, top);
    }
}

fn corners([l, r]: [f64; 2], [b, t]: [f64; 2], depth: f64, extra: f64) -> [Point; 4] {
    [
        [l - extra, b - extra, depth],
        [r + extra, b - extra, depth],
        [r + extra, t + extra, depth],
        [l - extra, t + extra, depth],
    ]
}

/// The principal faces and the dark toe remain visible at both distances.
/// All coordinates are sheared by the common installation transform.
fn lining(s: &Site<'_>, w: f64, h: f64) {
    let strip = |mat, lo: f64, hi: f64, back: f64, front: f64, tint| {
        s.block(
            mat,
            [0., (lo + hi) * 0.5, (back + front) * 0.5],
            [w, hi - lo, front - back],
            tint,
        );
    };
    strip(Mat::BASE, KICK, h, 0.001, 0.009, 0x868988);
    strip(Mat::RUBBER, 0., KICK, 0.001, PROJECTION, 0x2d3033);
    strip(Mat::PAINT, h - 0.065, h, 0.009, 0.019, 0xb8bdbc);
    if h >= 4. {
        // Slim grey reveal below the tall upper wall in the main hall.
        strip(
            Mat::STEEL,
            BAND - 0.016,
            BAND + 0.016,
            0.009,
            0.021,
            0x8b9192,
        );
    }
    panels(w, h, |x, y, tint| {
        s.quad(Mat::PAINT, corners(x, y, FACE, 0.), tint)
    });
    s.detail(|s| {
        // 4 mm folded edges stop short of the adjacent tile, leaving
        // 8 mm of actual reveal, including at the meeting of two runs.
        panels(w, h, |x, y, _| {
            let rim = corners(x, y, 0.009, JOINT * 0.5);
            let cap = corners(x, y, FACE, 0.);
            for i in 0..4 {
                let j = (i + 1) % 4;
                s.quad(
                    Mat::PAINT,
                    [rim[i], rim[j], cap[j], cap[i]],
                    if i == 2 { 0xd9dedc } else { 0xb0b6b5 },
                );
            }
        });
        s.block(
            Mat::STEEL,
            [0., KICK + 0.006, 0.016],
            [w, 0.012, 0.016],
            0x959b9b,
        );
        s.block(
            Mat::STEEL,
            [0., h - 0.057, 0.020],
            [w, 0.008, 0.004],
            0x778080,
        );
    });
}

/// The column in 24834 is smooth. Only the tangent joints, suggested by
/// the close view on B3 (227), are added here. Keep both floor bands clear.
fn seams(height: f64, mut draw: impl FnMut(f64, f64)) {
    let mut start = 0.206;
    let top = height - 0.046;
    for [lo, hi] in RINGS {
        if lo >= top {
            break;
        }
        if start < lo - 0.004 {
            draw(start, lo - 0.004);
        }
        start = hi + 0.004;
    }
    if start < top {
        draw(start, top);
    }
}

fn pier(s: &Site<'_>, height: f64) {
    for side in [-1., 1.] {
        seams(height, |a, b| {
            s.block(
                Mat::STEEL,
                [side * 0.321, (a + b) * 0.5, 0.004],
                [0.018, b - a, 0.006],
                0x565e60,
            );
        });
    }
    if RINGS
        .into_iter()
        .all(|[lo, hi]| height <= lo || height - 0.046 > hi)
    {
        s.block(
            Mat::PAINT,
            [0., height - 0.022, 0.007],
            [FLAT, 0.042, 0.012],
            0x899194,
        );
    }
    s.detail(|s| {
        seams(height, |a, b| {
            for side in [-1., 1.] {
                s.block(
                    Mat::PAINT,
                    [side * 0.314, (a + b) * 0.5, 0.010],
                    [0.006, b - a, 0.008],
                    0xc2c8c9,
                );
            }
        });
    });
}

pub(super) fn draw(s: &Site<'_>, kind: Wall) {
    let [w, h, _] = size(kind);
    match kind {
        Wall::Pier { .. } => pier(s, h),
        Wall::Panel { .. } | Wall::Ramp { .. } => lining(s, w, h),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finishes_fit_the_cut_piece() {
        for width in [0.3, 1.2, 7.5, 11.85, 12.] {
            for height in [2.4, 2.8, 3.1, 3.4, 4., 4.2, 11.7] {
                let wall = Wall::Panel { width, height };
                assert!(valid(wall));
                let [w, h, depth] = size(wall);
                let mut rects: Vec<[f64; 4]> = Vec::new();
                panels(w, h, |x, y, _| {
                    let [[l, b, _], _, [r, t, _], _] = corners(x, y, FACE, JOINT * 0.5);
                    assert!(-0.5 * w < l && l < r && r < 0.5 * w);
                    assert!(KICK < b && b < t && t < h - 0.065);
                    if h >= 4. {
                        assert!(t < BAND - 0.016 || b > BAND + 0.016);
                    }
                    assert!(
                        rects
                            .iter()
                            .all(|&[a, c, d, e]| r < a || l > c || t < d || b > e)
                    );
                    rects.push([l, r, b, t]);
                });
                assert!((3..=36).contains(&rects.len()));
                assert!(depth > FACE && depth < 0.03);
            }
        }
        for n in [0., -1., f64::NAN, f64::INFINITY] {
            assert!(!valid(Wall::Ramp { width: n }));
            assert!(!valid(Wall::Panel {
                width: 3.,
                height: n
            }));
            assert!(!valid(Wall::Pier { height: n }));
        }
        assert!(!valid(Wall::Ramp { width: 12.01 }));
        assert!(!valid(Wall::Panel {
            width: 1.,
            height: 11.71
        }));
        assert!(!valid(Wall::Pier { height: 11.01 }));
    }

    #[test]
    fn ramp_follows_all_landings_on_both_sides() {
        let run: [f64; 8] = [-74.6, -83.4, -84.6, -93.1, -94.3, -102.8, -104., -112.5];
        let mut y = 7.665;
        for (i, ab) in run.windows(2).enumerate() {
            let part = Wall::Ramp {
                width: ab[0] - ab[1],
            };
            assert!(valid(part));
            let [w, h, d] = size(part);
            let rise = if i % 2 == 0 {
                (10.7 - 7.665) * 0.25
            } else {
                0.
            };
            let mid = y + 0.5 * rise;
            for sign in [-1., 1.] {
                let grade = sign * rise / w;
                assert!(grade.abs() <= 0.09);
                assert!((mid - sign * 0.5 * w * grade - y).abs() < 1e-9);
                assert!((mid + sign * 0.5 * w * grade + h - (y + rise + 3.1)).abs() < 1e-9);
            }
            // Existing twin rails have a 20 mm radius and stand 70 mm off the wall.
            assert!(0.07 - 0.02 - d >= 0.024 - 1e-9);
            y += rise;
        }
        assert!((y - 10.7).abs() < 1e-9);
    }

    #[test]
    fn pier_seams_miss_both_feet_and_all_rings() {
        for height in [4.2, 11.] {
            let wall = Wall::Pier { height };
            assert!(valid(wall));
            let [w, _, d] = size(wall);
            assert!(0.321 + 0.009 < w * 0.5 && d <= 0.014);
            let mut count = 0;
            seams(height, |a, b| {
                assert!(a > 0.2 && a < b && b < height);
                assert!(RINGS.into_iter().all(|[lo, hi]| b < lo || a > hi));
                count += 1;
            });
            assert_eq!(count, if height == 4.2 { 2 } else { 6 });
        }
    }
}

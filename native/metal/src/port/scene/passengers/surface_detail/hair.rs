//! Neutral modulation of the *rest* mesh. Dye, individual hairs, cutout
//! coverage and the moving highlights are left to the rider shaders.
use super::*;

fn unit(x: f32) -> f32 {
    x.clamp(0., 1.)
}

// The strand axis comes from the UV chart averaged over incident faces
// in portrait::Head::strands. Use even functions of that axis. A seam can
// have two sets of normals and UVs at one point on a double-sided lock.
fn fine([x, y, z]: [f32; 3], [open, tx, ty, tz]: [f32; 4]) -> f32 {
    // Estimate the outer layer of an oval skull, continuing straight down
    // at the temples. The crown and back are deeper than the head is wide.
    let up = (y - 1.58).max(0.);
    let outer = unit((x * x + 0.70 * (up * up + z * z) - 0.0040) * 160.);
    let height = unit((y - 1.375) * 4.);
    let radial = x * tx + up * ty + z * tz;
    // Exposed fibres running across the crown catch a broader sheen.
    // Hold that lift back where a lock turns into the head or falls
    // vertically. The shader already applies the baked occlusion once.
    let turn = unit(radial * radial * 164.);
    let across = 1. - unit(ty * ty);
    let lift = unit((open - 0.22) * (1. / 0.78));
    0.936 + 0.036 * height + lift * (0.098 + 0.062 * outer + 0.077 * across - 0.135 * turn)
}

fn plain(i: usize, p: Point) -> f32 {
    // wardrobe::hair sweeps 13 rows of 48 points from the rolled-in lip
    // to the crown. Its original greys already describe locks and parting.
    // Increase their separation without painting another pattern across it.
    const RING: usize = 48;
    let lock = unit((p.rgb[1] - 0.24) * 0.90);
    let fall = unit((1.587 - p.pos[1]) * 5.);
    let ny = p.n[1];
    let flank = 1. - unit(ny * ny);
    match p.index / RING {
        0 => 0.943 + 0.055 * lock,
        1 => 0.980 + 0.086 * lock,
        2..=12 => 0.987 + 0.155 * lock + 0.052 * flank - 0.055 * fall,
        // Extra pieces after that sweep: the dark inner return at the
        // nape, the bun or the tied tail. Preserve the shadow at the tie.
        _ => match i {
            1 | 4 | 7 => 0.975 + 0.054 * lock,
            9 => 1.015 + 0.066 * flank,
            13 => {
                let away = unit((1.632 - p.pos[1]) * 25.);
                0.946 + 0.096 * away + 0.127 * lock - 0.045 * fall
            }
            _ => 1.,
        },
    }
}

pub(super) fn tone(i: usize, p: Point) -> [f32; 3] {
    if p.zone != Zone::Hair as usize {
        return [1.; 3];
    }
    let gain = match p.mark {
        Some(mark) => fine(p.pos, mark),
        None if i < wardrobe::HAIR => plain(i, p),
        None => 1.,
    };
    [gain; 3]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point() -> Point {
        Point {
            pos: [0.082, 1.642, 0.018],
            n: [1., 0., 0.],
            zone: Zone::Hair as usize,
            rgb: [1.; 3],
            ..Point::default()
        }
    }

    #[test]
    fn shared_hair_edges_ignore_uv_splits_and_tangent_sign() {
        let p = Point {
            mark: Some([0.94, 0., 0., 1.]),
            uv: [0.16, 0.22],
            ..point()
        };
        let mirrored = Point {
            mark: Some([0.94, 0., 0., -1.]),
            n: [-1., 0., 0.],
            uv: [0.84, 0.22],
            index: 900,
            ..p
        };
        let gain = tone(0, p);
        assert_eq!(gain, tone(0, mirrored));
        assert_eq!(gain, [gain[0]; 3]);
        let curling = Point {
            mark: Some([0.94, 1., 0., 0.]),
            ..p
        };
        let tucked = Point {
            mark: Some([0.22, 0., 0., 1.]),
            ..p
        };
        let skin = Point {
            zone: Zone::Skin as usize,
            ..p
        };
        assert!(gain[0] > tone(0, curling)[0] + 0.08);
        assert!(gain[0] > tone(0, tucked)[0] + 0.12);
        assert_eq!(tone(0, skin), [1.; 3]);
    }

    #[test]
    fn cut_and_crown_stay_separate_for_every_plain_style() {
        let lock = |g| Point {
            rgb: [g; 3],
            index: 320,
            ..point()
        };
        for i in 0..wardrobe::HAIR {
            let rim = tone(i, Point { rgb: [0.30; 3], ..point() });
            let crease = tone(i, lock(0.47));
            let ridge = tone(i, lock(1.22));
            assert!(rim[0] < crease[0] && ridge[0] > crease[0] + 0.08);
            for gain in [rim, crease, ridge, tone(i, Point { index: 624, ..point() })] {
                assert_eq!(gain, [gain[0]; 3]);
                assert!((0.89..1.21).contains(&gain[0]));
            }
        }
        let tail = Point {
            index: 630,
            pos: [0., 1.49, -0.14],
            ..point()
        };
        let tie = Point {
            index: 780,
            pos: [0., 1.632, -0.10],
            ..point()
        };
        assert!(tone(13, tail)[0] > tone(13, tie)[0]);
    }
}

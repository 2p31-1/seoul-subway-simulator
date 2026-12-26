//! The single garden entrance on the Sinseoldong side of Sindap.
//! Four granite risers between returns of the fieldstone wall, as in
//! photos 2053 and 139. The rise, going and clear width are estimates.
//! Local axes: along the platform, into the garden, above the platform.
use super::{Detail, HALF, N, RETURN, RISE, RUN, Site, TOP, stone};
use crate::material::Mat;
use crate::scene::geometry::Batch;

type Point = [f64; 3];
type Face = [Point; 4];
type Sample = (u32, [f64; 4]);

const TREAD: u32 = 0xbab6ab;
const RISER: u32 = 0x9b9891;

/// Cross sections in (depth, height). The last vertical joins the
/// companion path's threshold exactly. Only the exposed leading edges
/// have a small chamfer. The foundation and back are part of the bed.
fn stairs(near: bool, put: &mut impl FnMut(Face, u32)) {
    let across = |[a, y]: [f64; 2], [b, h]: [f64; 2]| [[-HALF, a, y], [HALF, a, y], [HALF, b, h], [-HALF, b, h]];
    for i in 0..N {
        let at = |k: usize| RUN * (k as f64 / (N - 1) as f64);
        let u = at(i);
        let bottom = i as f64 * RISE;
        let top = (i + 1) as f64 * RISE;
        let tip = if near && i + 1 < N { 0.008 } else { 0. };
        let seam = if near { 0.006 } else { 0. };
        if near {
            put(across([u, bottom], [u, bottom + seam]), 0x716e67);
        }
        put(across([u, bottom + seam], [u, top - tip]), RISER);
        if i + 1 == N {
            break;
        }
        let mut step = |[a, y]: [f64; 2], [b, h]: [f64; 2], tint| {
            put(across([a, y], [b, h]), tint);
            // The side cuts descend to the foundation, behind the stones.
            for t in [-HALF, HALF] {
                let mut end = [[t, a, 0.], [t, b, 0.], [t, b, h], [t, a, y]];
                if t < 0. {
                    end.reverse();
                }
                put(end, RISER);
            }
        };
        if near {
            step([u, top - tip], [u + tip, top], 0xc2bfb5);
        }
        step([u + tip, top], [at(i + 1), top], TREAD);
    }
}

// The same samples as the existing bed. Fit the stone to its course
// rather than rotating a box into the clear width of the stair.
fn boulder(
    detail: Detail,
    [a, b]: [f64; 2],
    [lo, hi]: [f64; 2],
    [base, top]: [f64; 2],
    (grey, [height, length, turn, _]): Sample,
    put: &mut impl FnMut(Face, u32),
) {
    // Octagonal sections near the player, four corners at a distance.
    let cut = 0.55 + (height - 0.34) * 0.9;
    let outline = &[[-cut, -1.], [cut, -1.], [1., -cut], [1., cut], [cut, 1.], [-cut, 1.], [-1., cut], [-1., -cut]];
    let square = &[[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]];
    let (ring, layers): (&[[f64; 2]], &[[f64; 2]]) = match detail {
        Detail::Near => (outline, &[[0., 0.80], [0.24, 1.], [0.75, 0.965], [1., 0.72]]),
        Detail::Mid => (square, &[[0., 0.80], [0.52, 1.], [1., 0.72]]),
        Detail::Far => (square, &[[0., 1.], [1., 0.82]]),
    };
    let point = |i: usize, [h, r]: [f64; 2]| {
        let [x, z] = ring[i];
        let skew = (1. - r) * (2. * h - 1.);
        let t = (a + b) * 0.5 + (b - a) * 0.5 * (x * r + skew * turn * 3.);
        let u = (lo + hi) * 0.5 + (hi - lo) * 0.5 * (z * r + skew * (length - 0.73) * 4.);
        [t, u, base + (top - base) * h]
    };
    for pair in layers.windows(2) {
        for i in 0..ring.len() {
            let j = (i + 1) % ring.len();
            put([point(i, pair[0]), point(j, pair[0]), point(j, pair[1]), point(i, pair[1])], grey);
        }
    }
    for j in (1..ring.len() - 1).step_by(2) {
        let cap = |layer| [0, j, j + 1, j + 2].map(|k| point(k, layer));
        let mut underside = cap(layers[0]);
        underside.reverse();
        put(underside, grey);
        put(cap(layers[layers.len() - 1]), grey);
    }
}

fn returns(detail: Detail, sample: impl Fn(f64) -> Sample, put: &mut impl FnMut(Face, u32)) {
    for side in [-1., 1.] {
        let ends = if side > 0. { [HALF, RETURN] } else { [-RETURN, -HALF] };
        let first = sample(13. * side);
        let seam = TOP * 0.50 + (first.1[0] - 0.34) * 0.30;
        let crown = |s: Sample| TOP + 0.067 + (s.1[0] - 0.24) * 0.35;
        if matches!(detail, Detail::Far) {
            boulder(detail, ends, [0., RUN], [0., crown(first)], first, put);
            continue;
        }
        // Stagger the vertical joints. Both courses bear on a level face.
        let rear = sample(14. * side);
        let front = sample(15. * side);
        let last = sample(16. * side);
        let split = RUN * (0.45 + (first.1[1] - 0.73) * 0.27);
        let upper = RUN * (0.57 + (front.1[1] - 0.73) * 0.25);
        boulder(detail, ends, [0., split], [0., seam], first, put);
        boulder(detail, ends, [split, RUN], [0., seam], rear, put);
        boulder(detail, ends, [0., upper], [seam, crown(front)], front, put);
        boulder(detail, ends, [upper, RUN], [seam, crown(last)], last, put);
    }
}

fn reflected([tx, tz]: [f64; 2], [ux, uz]: [f64; 2]) -> bool {
    tz * ux < tx * uz
}

pub(super) fn draw(b: &Batch, site: Site, detail: Detail) {
    // Account for both travel direction and Batch's layout reflection.
    let p = site.point(b, 0., 0., 0.);
    let t = site.point(b, HALF, 0., 0.);
    let u = site.point(b, 0., RUN, 0.);
    let reverse = reflected([t.x - p.x, t.z - p.z], [u.x - p.x, u.z - p.z]);
    let mut put = |mut face: Face, tint: u32| {
        if reverse {
            face.swap(1, 3);
        }
        let [a, q, r, s] = face.map(|[t, u, y]| site.point(b, t, u, y));
        b.quad(Mat::GRANITE, a, q, r, s, tint, 1.);
    };
    stairs(matches!(detail, Detail::Near), &mut put);
    // uneven::place returns a rotation in the box renderer's frame.
    // Restore the same local skew for trains travelling either way.
    let sign = b.layout_sign(site.mid);
    let sample = |i| {
        let (grey, mut shape) = stone(b, site, i);
        shape[2] *= sign;
        (grey, shape)
    };
    returns(detail, sample, &mut put);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normal([a, b, c]: [Point; 3]) -> Point {
        let [x, y, z] = [0, 1, 2].map(|k| b[k] - a[k]);
        let [u, v, w] = [0, 1, 2].map(|k| c[k] - a[k]);
        [y * w - z * v, z * u - x * w, x * v - y * u]
    }

    #[test]
    fn four_risers_finish_at_the_path_in_both_directions() {
        for near in [false, true] {
            let mut faces = Vec::new();
            stairs(near, &mut |q, c| faces.push((q, c)));
            let mut seen = 0;
            for ([a, b, c, d], colour) in faces {
                for [t, u, h] in [a, b, c, d] {
                    assert!(t.abs() <= HALF && (0.0..=RUN).contains(&u) && (0.0..=TOP).contains(&h));
                }
                if colour == RISER && a[0] != b[0] {
                    assert!((a[1] - seen as f64 * 0.24).abs() < 1e-9);
                    if seen == 3 {
                        assert_eq!(c, [HALF, RUN, TOP]);
                    }
                    seen += 1;
                }
                if a[0] == b[0] {
                    continue;
                }
                for along in [-1., 1.] {
                    for out in [-1., 1.] {
                        let mut q = [a, b, c, d].map(|[t, u, h]| [u * out, h, t * along]);
                        if reflected([0., along], [out, 0.]) {
                            q.swap(1, 3);
                        }
                        let [x, y, _] = normal([q[0], q[1], q[2]]);
                        assert!(if colour == TREAD { y > 0. } else { x * out < 0. });
                    }
                }
            }
            assert_eq!(seen, 4);
        }
    }

    #[test]
    fn stones_have_closed_faces_and_stay_outside_the_clear_stair() {
        for (detail, limit) in [(Detail::Near, 532), (Detail::Mid, 186), (Detail::Far, 50)] {
            let mut count = 0;
            stairs(matches!(detail, Detail::Near), &mut |_, _| count += 2);
            let mut rocks = Vec::new();
            returns(detail, |i| (0x8c8781, if i.abs() % 2. == 0. { [0.24, 0.6, -0.2, 0.] } else { [0.44, 0.86, 0.2, 0.] }), &mut |q, _| {
                rocks.push(q)
            });
            assert_eq!(count + rocks.len() * 2, limit);
            let per_stone = match detail {
                Detail::Near => 30,
                Detail::Mid => 10,
                Detail::Far => 6,
            };
            for block in rocks.chunks(per_stone) {
                let mut sum = [0.; 3];
                let mut low = f64::INFINITY;
                let mut high = 0.0_f64;
                for &[a, b, c, d] in block {
                    for [t, u, h] in [a, b, c, d] {
                        assert!(t.abs() >= HALF - 1e-9 && t.abs() <= RETURN + 1e-9);
                        assert!(u >= -1e-9 && u <= RUN + 1e-9);
                        low = low.min(h);
                        high = high.max(h);
                    }
                    for n in [normal([a, b, c]), normal([a, c, d])] {
                        assert!(n.iter().any(|x| x.abs() > 1e-7));
                        for i in 0..3 {
                            sum[i] += n[i];
                        }
                    }
                }
                assert!(sum.into_iter().all(|x| x.abs() < 1e-8));
                assert!(low >= 0. && high <= TOP + 0.14 && (low == 0. || high > TOP));
            }
        }
    }
}

//! Geometry counterpart of seoul-roads.ts. The double centre line, grey
//! gutter and narrow raised lip are also visible in the Seoul street view
//! https://commons.wikimedia.org/wiki/File:Eounju-ro_30-gil_1.jpg
use super::{Atlas, Mesh, Vec3, tile};
use glam::{Vec2, Vec3Swizzles};

// road-junction.ts: project angled branches onto the verge. The native
// 16-field rows lack trim distances; look across tile seams for shared nodes.
fn setback(atlas: &Atlas, p: Vec2, dir: Vec2, half: f32) -> f32 {
    let (x, z) = tile(p.x - 50., p.y - 50.);
    let (u, v) = tile(p.x + 50., p.y + 50.);
    let mut arms = 0;
    let mut cut = 0_f32;
    for i in x..=u {
        for j in z..=v {
            for row in atlas.roads.get(&(i, j)).into_iter().flatten() {
                let [a, b, c, d, w, bridge, _, _, freeway, ..] = row.0;
                if bridge != 0. || freeway != 0. {
                    continue;
                }
                let start = Vec2::new(a, b);
                let end = Vec2::new(c, d);
                let other = if start == p {
                    end
                } else if end == p {
                    start
                } else {
                    continue;
                };
                arms += 1;
                let branch = (other - p).normalize_or_zero();
                let sin = dir.perp_dot(branch).abs();
                if sin >= 0.4 {
                    cut = cut.max((w * 0.5 + (half + 0.2) * dir.dot(branch).max(0.)) / sin);
                }
            }
        }
    }
    if arms >= 3 { cut } else { 0. }
}

// The sidewalk builder supplies its own curb only beyond this detail range.
pub(super) const CURB_RADIUS: f32 = 90.;

pub(super) fn draw(
    m: &mut Mesh,
    atlas: &Atlas,
    row: &[f32; 16],
    a: Vec3,
    b: Vec3,
    dist: f32,
    boulevard: bool,
) {
    let [
        _,
        _,
        _,
        _,
        w,
        bridge,
        forward,
        back,
        freeway,
        _,
        chain,
        crossing,
        ..,
    ] = *row;
    if w < 6. {
        return;
    }
    let len = a.xz().distance(b.xz());
    let along = (b - a) / len;
    let right = along.cross(Vec3::Y).normalize();
    let half = w * 0.5;
    let urban = bridge == 0. && freeway == 0.;
    let (from, to) = if urban && dist <= 125. {
        (
            setback(atlas, a.xz(), along.xz(), half),
            len - setback(atlas, b.xz(), -along.xz(), half),
        )
    } else {
        (0., len)
    };
    if to - from < 0.115 {
        return;
    }
    let at = |t, q, h| a + along * t + right * q + Vec3::Y * h;
    let strip = |m: &mut Mesh, q, h, width: f32, lo, hi, color| {
        let p = at(lo, q, h);
        let r = at(hi, q, h);
        let d = right * (width * 0.5);
        m.quad(p - d, p + d, r + d, r - d, color);
    };
    let white = 0xeae9df;
    let yellow = 0xe6ac27;
    let n = (forward + back).clamp(1., 8.) as i32;
    let pitch = (w - 0.62) / n as f32;
    for i in 1..n {
        let q = (w - 0.62) * 0.5 - pitch * i as f32;
        if i == forward as i32 {
            if w >= 10. {
                for s in [-1., 1.] {
                    strip(m, q + s * 0.113, 0.029, 0.132, from, to, yellow);
                }
            } else {
                strip(m, q, 0.029, 0.146, from, to, yellow);
            }
        } else {
            let period = if freeway != 0. { 12. } else { 8. };
            let mut t = -(chain * 0.1 % period);
            while t < to {
                let lo = t.max(from);
                let hi = (t + period * 0.45).min(to);
                if hi - lo >= 0.115 {
                    strip(m, q, 0.028, 0.134, lo, hi, white);
                }
                t += period;
            }
        }
    }
    // No crossing chainage outside the surveyed streets. Never raise a
    // curb across a possible pedestrian approach or add one to a deck.
    let detail = urban && !boulevard && crossing == 0. && dist <= CURB_RADIUS;
    for s in [-1., 1.] {
        let color = if urban { yellow } else { white };
        strip(m, s * (half - 0.32), 0.027, 0.133, from, to, color);
        if !detail || to - from < 2. {
            continue;
        }
        let edge = s * half;
        strip(m, edge - s * 0.125, 0.012, 0.25, from, to, 0x81807b);
        strip(m, edge + s * 0.075, 0.188, 0.198, from, to, 0xc6c4bd);
        for (q, face) in [(edge - s * 0.024, s), (edge + s * 0.174, -s)] {
            let p = at(from, q, 0.);
            let r = at(to, q, 0.);
            let rise = Vec3::Y * 0.188;
            let (p, r) = if face > 0. { (r, p) } else { (p, r) };
            m.quad(p, r, r + rise, p + rise, 0x96958f);
        }
        if w >= 10. && dist <= 55. {
            let mut t = from + 3.75;
            while t < to - 1.25 {
                let q = edge - s * 0.14;
                strip(m, q, 0.024, 0.205, t - 0.336, t + 0.336, 0x303034);
                for dt in [-0.24, -0.079, 0.079, 0.24] {
                    strip(m, q, 0.031, 0.21, t + dt - 0.028, t + dt + 0.028, 0x696a6c);
                }
                t += 9.1;
            }
        }
    }
    // Estimated utility cover, not a surveyed asset. Use chain metres
    // rather than the segment midpoint so short links don't multiply lids.
    if detail && dist <= 45. && pitch >= 2.4 {
        let t = (12. - chain * 0.1).rem_euclid(42.);
        if t > from + 1. && t < to - 1. {
            let q = -(half - 0.31) + pitch * 0.5;
            let p = at(t, q, 0.018);
            let radial = |i: i32| {
                let (sin, cos) = (i as f32 * std::f32::consts::FRAC_PI_6).sin_cos();
                right * cos + along * sin
            };
            for i in (0..12).step_by(2) {
                let [x, y, z] = [i, i + 1, i + 2].map(radial);
                m.quad(p, p + x * 0.36, p + y * 0.36, p + z * 0.36, 0x252526);
                let c = p + Vec3::Y * 0.007;
                m.quad(c, c + x * 0.30, c + y * 0.30, c + z * 0.30, 0x585659);
            }
            for s in [-1., 1.] {
                strip(
                    m,
                    q + s * 0.21,
                    0.032,
                    0.045,
                    t - 0.052,
                    t + 0.052,
                    0x242425,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenery::Row;

    #[test]
    fn branch_across_tile_boundary_trims_the_verge() {
        let mut atlas = Atlas::default();
        for (x, z) in [(230., 0.), (270., 0.), (250., 16.)] {
            let mut row = [0.; 16];
            row[..5].copy_from_slice(&[250., 0., x, z, 8.]);
            atlas.roads.entry(tile(x, z)).or_default().push(Row(row));
        }
        assert_eq!(setback(&atlas, Vec2::new(250., 0.), Vec2::X, 5.), 4.);
    }

    #[test]
    fn sloped_street_detail_is_bounded_and_exclusive() {
        let atlas = Atlas::default();
        let mut row = [0.; 16];
        row[..8].copy_from_slice(&[0., 0., 20., 0., 14., 0., 2., 2.]);
        let finish = |row: &[f32; 16], dist, boulevard| {
            let mut mesh = Mesh::default();
            draw(
                &mut mesh,
                &atlas,
                row,
                Vec3::ZERO,
                Vec3::new(20., 2., 0.),
                dist,
                boulevard,
            );
            mesh
        };
        let near = finish(&row, 20., false);
        // 6 dashes, 2 centre lines, 2 edges; 8 verge faces, 4 five-face
        // grates and a single 14-face cover. All rise with the road.
        assert_eq!(near.indices.len() / 3, 104);
        for v in &near.vertices {
            let [x, y, z] = v.position;
            assert!((0. ..=20.).contains(&x) && z.abs() < 7.18);
            assert!((-0.001..0.189).contains(&(y - x * 0.1)));
        }
        assert_eq!(finish(&row, 100., false).indices.len(), 60);
        assert_eq!(finish(&row, 20., true).indices.len(), 60);
        for i in [5, 8, 11] {
            let mut special = row;
            special[i] = 1.;
            assert!(finish(&special, 20., false).indices.len() <= 60);
        }
    }
}

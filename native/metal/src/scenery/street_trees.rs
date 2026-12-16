//! Roadside planting, in the same projected metres as scene/street-trees.ts.
use super::{Land, Mesh, Vec3, building_axes, distance2, hash, tile, tree, width};
use glam::{Vec2, Vec3Swizzles};

// Station centres, not surveyed positions of individual trees.
fn campus(p: Vec3) -> bool {
    [
        (5803., 1141.),
        (8156., 2880.),
        (7547., -3289.),
        (6966., -2563.),
        (7432., -6349.),
        (-520., 29489.),
        (-9640., -4025.),
        (-29050., 12987.),
        (-4817., 1040.),
        (-2232., 9409.),
    ]
    .into_iter()
    .any(|(x, z)| distance2(p, x, z) < 510. * 510.)
}

pub(super) fn building_hit(p: Vec3, radius: f32, &[x, z, w, l, yaw, ..]: &[f32; 8]) -> bool {
    let delta = p - Vec3::new(x, p.y, z);
    if delta.x.abs().max(delta.z.abs()) > (w + l) * 0.5 + radius {
        return false;
    }
    let (r, f) = building_axes(yaw);
    delta.dot(r).abs() < w * 0.5 + radius && delta.dot(f).abs() < l * 0.5 + radius
}

fn road_hit(p: Vec2, radius: f32, &[x, z, u, v, w, ..]: &[f32; 16]) -> bool {
    let clearance = w * 0.5 + radius + 0.26;
    if p.x < x.min(u) - clearance
        || p.x > x.max(u) + clearance
        || p.y < z.min(v) - clearance
        || p.y > z.max(v) + clearance
    {
        return false;
    }
    let delta = p - Vec2::new(x, z);
    let line = Vec2::new(u - x, v - z);
    let t = (delta.dot(line) / line.length_squared().max(0.001)).clamp(0., 1.);
    (delta - line * t).length_squared() < clearance * clearance
}

pub(super) fn clear(land: &Land, p: Vec3, radius: f32) -> bool {
    // Include the station shell and pier caps, not only the running rails.
    // Check all branches at junctions, even if a tunnel is the nearest line.
    for &f in &land.samples {
        let delta = p - super::axis(f);
        let reach = width(f) + 12. + radius;
        if delta.x.abs().max(delta.z.abs()) > reach + 12. {
            continue;
        }
        let t = delta.xz().dot(f.f.xz()).clamp(-12., 12.);
        if (delta - f.f * t).xz().length_squared() < reach * reach
            && (!f.tunnel || p.y < f.p.y + 14.)
        {
            return false;
        }
    }
    if land.water(p.x, p.z) || land.near_siding(p, radius + 2.) {
        return false;
    }
    // Buildings are keyed by centre; street segments are shorter than 50 m.
    // Rendered blocks are at most 210 m on either axis, including
    // diagonal lots. Only visit cells within half that diagonal + crown.
    let (i, j) = tile(p.x - 156., p.z - 156.);
    let (u, v) = tile(p.x + 156., p.z + 156.);
    for x in i..=u {
        for z in j..=v {
            let key = (x, z);
            if land
                .atlas
                .roads
                .get(&key)
                .is_some_and(|rows| rows.iter().any(|r| road_hit(p.xz(), radius, &r.0)))
                || land
                    .atlas
                    .buildings
                    .get(&key)
                    .is_some_and(|rows| rows.iter().any(|r| building_hit(p, radius + 0.4, &r.0)))
            {
                return false;
            }
        }
    }
    true
}

// Ground the roots on terrain()'s actual diagonal, not on a finer DEM
// sample that may hover above the rendered slope.
pub(super) fn surface(land: &Land, p: Vec3) -> f32 {
    let cell = (p.xz() / 32.).floor() * 32.;
    let uv = (p.xz() - cell) / 32.;
    let h = |u, v| land.ground(cell.x + u, cell.y + v);
    let corner = if uv.x > uv.y { h(32., 0.) } else { h(0., 32.) };
    h(0., 0.) * (1. - uv.max_element())
        + corner * (uv.x - uv.y).abs()
        + h(32., 32.) * uv.min_element()
}

// Dark flared foot in the soil, fading to the bark under the atlas canopy.
fn trunk(m: &mut Mesh, base: Vec3, height: f32, span: f32) {
    let r = 0.085 + span * 0.013;
    let fork = base + Vec3::Y * (height * 0.36);
    let corners = [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z];
    for i in 0..4 {
        let a = corners[i] * r;
        let b = corners[(i + 1) % 4] * r;
        m.tinted_quad(
            [base + a * 1.6, fork + a, fork + b, base + b * 1.6],
            [0x352b21, 0x61503f, 0x61503f, 0x352b21],
        );
    }
}

pub(super) fn plant(
    m: &mut Mesh,
    land: &Land,
    row: &[f32; 16],
    a: Vec3,
    b: Vec3,
    right: Vec3,
    dist: f32,
) {
    let w = row[4];
    let len = a.xz().distance(b.xz());
    // The Metal street prefix retains the crossing flag but not its precise
    // chainage. Leave those short approaches clear, including both footways.
    if w < 6. || row[5] != 0. || row[8] != 0. || row[11] > 0. || len <= 10. {
        return;
    }
    let urban = w >= 10.;
    let mid = (a + b) * 0.5;
    let school = urban && campus(mid);
    let spacing = if school {
        7.9
    } else if urban {
        9.1
    } else {
        11.2
    };
    let count = (len / spacing).floor() as i32;
    let salt = hash((mid.x * 10.) as i32, (mid.z * 10.) as i32);
    for sign in [-1, 1] {
        for i in 0..count {
            let seed = hash(salt as i32, sign * (i + 1));
            let random = |shift: u32| ((seed >> shift) & 255) as f32 / 255.;
            let d = (i as f32 + 0.5) * len / count as f32 + (random(0) - 0.5) * 0.94;
            if sign == super::street_furniture::LAMP_SIDE
                && w >= 7.
                && len > 16.
                && (d - len * 0.5).abs() < 2.34
            {
                continue;
            }
            let (height, span) = if urban {
                let h = if school { 7.15 } else { 6.3 };
                let crown = if school { 4.24 } else { 3.45 };
                (h + random(8) * 1.74, crown + random(16) * 0.67)
            } else {
                let h = 4.7 + random(8) * 4.1;
                (h, h)
            };
            // Upright atlas cards are rooted off centre. Unlike the web
            // cropped canopy, keep even their low branches off the asphalt.
            let radius = span * 0.55;
            let p = a.lerp(b, d / len) + right * sign as f32 * (w * 0.5 + radius + 0.32);
            // The hand-built campus has its own planted walks and buildings.
            if land.campus.is_some() && super::hanyang::patch(p.x, p.z) || !clear(land, p, radius) {
                continue;
            }
            let y = surface(land, p);
            if (p.y - y).abs() > 2.1 || urban && !(0.01..=1.21).contains(&(p.y + 0.146 - y)) {
                continue;
            }
            let base = p.with_y(y - 0.12);
            // Keep tree()'s existing atlas UVs, vertex tint and crown lighting.
            // Stretch only the vertical axis around the buried root.
            let seed = seed & !(2 << 7);
            let ratio = if seed & (1 << 7) == 0 { 0.87 } else { 1.04 };
            let card = span / ratio;
            let scale = (height + 0.12) / card;
            let start = m.vertices.len();
            tree(m, base.with_y(base.y / scale), card, seed, dist < 105.);
            m.scale_from(start, Vec3::new(1., scale, 1.));
            if dist < 105. {
                trunk(m, base, height, span);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Atlas, Frame, Row};
    use super::*;

    #[test]
    fn crowns_clear_neighbouring_footprints_and_branch_piers() {
        let mut atlas = Atlas::default();
        let mut street = [0.; 16];
        street[..5].copy_from_slice(&[245., 0., 285., 0., 10.]);
        atlas.roads.insert((1, 0), vec![Row(street)]);
        atlas
            .buildings
            .insert((1, 0), vec![Row([257., 20., 6., 20., 1571., 12., 0., 0.])]);
        let branch = Frame {
            p: Vec3::new(245., 12., 60.),
            f: Vec3::Z,
            r: Vec3::X,
            up: Vec3::Y,
            tunnel: false,
            gap: 4.,
            side: 1.,
            wire: 0.,
            limit: 0.,
            grade: 0.,
        };
        let tunnel = Frame {
            p: Vec3::new(245., -20., 60.),
            tunnel: true,
            ..branch
        };
        let mut land = Land {
            atlas: &atlas,
            samples: vec![tunnel],
            campus: None,
            konkuk: None,
        };
        let p = |z| Vec3::new(246., 0., z);
        assert!(!clear(&land, p(6.), 2.));
        assert!(!clear(&land, p(20.), 2.));
        assert!(clear(&land, p(60.), 2.));
        land.samples.push(branch);
        assert!(!clear(&land, p(60.), 2.));
    }

    #[test]
    fn campus_rows_are_repeatable_and_skip_bridge_freeway_and_crossing() {
        let atlas = Atlas::default();
        let land = Land {
            atlas: &atlas,
            campus: None,
            konkuk: None,
            samples: vec![Frame {
                p: Vec3::new(8156., 2., 2780.),
                f: Vec3::X,
                r: Vec3::Z,
                up: Vec3::Y,
                tunnel: false,
                gap: 4.,
                side: 1.,
                wire: 0.,
                limit: 0.,
                grade: 0.,
            }],
        };
        let render = |flag: usize| {
            let mut mesh = Mesh::default();
            let mut row = [0.; 16];
            row[4] = 14.;
            row[flag] = 1.;
            let a = Vec3::new(8156., 0.19, 2880.);
            plant(&mut mesh, &land, &row, a, a + Vec3::X * 40., Vec3::Z, 100.);
            mesh.vertices
        };
        let first = render(0);
        // Five sites per side, minus the lamp at the positive edge.
        // Each has three crossed atlas cards and four trunk faces.
        assert_eq!(first.len(), 9 * 7 * 4);
        for site in first.chunks_exact(7 * 4) {
            let point = |i| Vec3::from_slice(bytemuck::cast_slice(&site[i..i + 1]));
            assert!((point(0).y + 0.12).abs() < 0.001);
            assert!((7.15..=8.90).contains(&point(1).y));
            assert!(point(0).z < 2880. || (point(0).x - 8176.).abs() > 2.34);
            assert!((0..site.len()).all(|i| (point(i).z - 2880.).abs() > 7.));
        }
        assert_eq!(
            bytemuck::cast_slice::<_, u8>(&first),
            bytemuck::cast_slice::<_, u8>(&render(0))
        );
        for flag in [5, 8, 11] {
            assert!(render(flag).is_empty());
        }
    }
}

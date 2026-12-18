//! Terrain mesh, distant horizon, trees and the Han riverbanks.
use super::*;

pub(super) fn tree(m: &mut Mesh, base: Vec3, h: f32, seed: u32, near: bool) {
    let shrub = h <= 1.6;
    let base = if shrub {
        base - Vec3::Y * h * 0.40
    } else {
        base
    };
    let h = if shrub { h * 1.3 } else { h };

    // Each image has its base at a different horizontal coordinate.
    // Cross the vertical planes at the root, never at the image centre.
    let species = if shrub { 2 } else { (seed >> 7) % 4 };
    let (trunk, ratio) =
        [(0.455, 0.87), (0.48, 1.04), (0.59, 1.18), (0.51, 0.94)][species as usize];
    let count = if near { 3 } else { 2 };
    let tint = shade(0xd5e1cd, 0.82 + (seed % 26) as f32 * 0.012);
    for i in 0..count {
        let angle = (seed % 128) as f32 * 0.023 + std::f32::consts::PI * i as f32 / count as f32;
        let along = Vec3::new(angle.cos(), 0., angle.sin()) * h * ratio;
        let left = base - along * trunk;
        let right = left + along;
        let rise = Vec3::Y * h;
        m.quad(
            left,
            left + rise,
            right + rise,
            right,
            TREE | (species << 24) | tint,
        );
    }
}

pub(super) fn horizon(m: &mut Mesh, atlas: &Atlas, lo: Vec3, hi: Vec3) {
    let center = (lo + hi) * 0.5;
    let gx = (center.x / 128.).round() as i32;
    let gz = (center.z / 128.).round() as i32;
    let sample = |i: i32, j: i32| {
        let (x, z) = ((128 * i) as f32, (128 * j) as f32);
        let (height, cover) = if let Some(tile) = atlas.hills.get(&(i >> 5, j >> 5)) {
            let word = tile[((j & 31) * 33 + (i & 31)) as usize];
            (f32::from(word & 8191) - 1024., (word >> 13) as u8)
        } else {
            (atlas.dem(x, z), atlas.cover(x, z))
        };
        let delta = (Vec3::new(x, lo.y, z) - Vec3::new(x, lo.y, z).clamp(lo, hi)).length();
        // Tuck the first coarse triangles underneath the detailed mesh.
        let y = height - ((1500. - delta) * 0.32).clamp(0., 150.);
        let y = yeouido_park::bed(x, z, y);
        let color = match cover {
            1 => 0x4e7187,
            2 => 0x385939,
            3 => 0x9e9756,
            _ => 0x73785e,
        };
        (Vec3::new(x, y, z), color, delta)
    };
    let row = |j| {
        (gx - 94..=gx + 94)
            .map(|i| sample(i, j))
            .collect::<Vec<_>>()
    };
    let mut a = row(gz - 94);
    for j in gz - 94..gz + 94 {
        let b = row(j + 1);
        for k in 0..a.len() - 1 {
            let corners = [a[k], b[k], b[k + 1], a[k + 1]];
            if corners.iter().all(|v| v.2 < 1100.) {
                continue;
            }
            m.tinted_quad(corners.map(|v| v.0), corners.map(|v| v.1));
        }
        a = b;
    }
}

#[cfg(test)]
pub(super) fn terrain(m: &mut Mesh, land: &Land, lo: Vec3, hi: Vec3) {
    city_terrain(m, land, lo, hi, City::default())
}

pub(super) fn city_terrain(m: &mut Mesh, land: &Land, lo: Vec3, hi: Vec3, city: City) {
    // Both terrain resolutions share cover samples. Interpolate the coarse
    // corner tints at the finer mesh border rather than drawing a green box.
    let terrain_colour = |v: Vec3| {
        let colour = match land.atlas.cover(v.x, v.z) {
            1 => 0x8a8867,
            2 => 0x47653b,
            3 => 0x98935d,
            4 => 0x707a4f,
            5 => 0x959180,
            _ if v.y > 72. => 0x607544,
            _ => 0x837f69,
        };
        let tone = 0.91 + (hash(v.x as i32, v.z as i32) % 50) as f32 * 0.003;
        shade(colour, tone) | GROUND
    };
    let x0 = (lo.x / 32.).floor() as i32;
    let z0 = (lo.z / 32.).floor() as i32;
    let x1 = (hi.x / 32.).ceil() as i32;
    let z1 = (hi.z / 32.).ceil() as i32;
    let row = |j: i32| {
        (x0..=x1)
            .map(|i| {
                let (x, z) = (i as f32 * 32., j as f32 * 32.);
                {
                    let wet = land.atlas.river.wet(x, z);
                    let h = if wet { 3.55 } else { land.ground(x, z) };
                    let h = yeouido_park::bed(x, z, h);
                    han_revetment::bed(&land.atlas.river, Vec3::new(x, h, z), wet)
                }
            })
            .collect::<Vec<_>>()
    };
    let mut a = row(z0);
    for j in z0..z1 {
        let b = row(j + 1);
        for (k, i) in (x0..x1).enumerate() {
            let x = i as f32 * 32. + 16.;
            let z = j as f32 * 32. + 16.;
            let (f, rail, d) = city.distances(land, x, z);
            if d > 1570. {
                continue;
            }
            let corners = [a[k], b[k], b[k + 1], a[k + 1]];
            if k2_seongsu_streets::paved(x, z) && land.seongsu() {
                m.quad(
                    a[k],
                    b[k],
                    b[k + 1],
                    a[k + 1],
                    ASPHALT | shade(0x918f89, 0.96 + (hash(i, j) % 9) as f32 * 0.01),
                );
                continue;
            }
            if anyang::terrain(m, land, corners) {
                continue;
            }
            if let Some(hill) = &land.campus
                && hanyang::patch(x, z)
            {
                // Restrict the two-metre mesh to the station. Interpolate
                // its base from the original cell to preserve its outline.
                let colours = [a[k], a[k + 1], b[k], b[k + 1]].map(|p| {
                    let c = terrain_colour(p);
                    Vec3::new(
                        (c >> 16 & 255) as f32,
                        (c >> 8 & 255) as f32,
                        (c & 255) as f32,
                    )
                });
                let point = |u: usize, v: usize| {
                    let (u, v) = (u as f32 / 16., v as f32 / 16.);
                    let p = a[k].lerp(a[k + 1], u).lerp(b[k].lerp(b[k + 1], u), v);
                    let y = hill.height(p.x, p.z);
                    let c = colours[0]
                        .lerp(colours[1], u)
                        .lerp(colours[2].lerp(colours[3], u), v)
                        .lerp(Vec3::new(121., 136., 90.), ((y - p.y) / 4.).clamp(0., 1.))
                        .round();
                    (
                        p.with_y(y),
                        GROUND | (c.x as u32) << 16 | (c.y as u32) << 8 | c.z as u32,
                    )
                };
                for u in 0..16 {
                    for v in 0..16 {
                        let corners = [
                            point(u, v),
                            point(u, v + 1),
                            point(u + 1, v + 1),
                            point(u + 1, v),
                        ];
                        let p = corners.map(|v| v.0);
                        let center = (p[0] + p[2]) * 0.5;
                        let east = center.x
                            - 5791.3
                            - (center.z - 1036.) * if center.z < 1036. { 0.092 } else { 0.127 };
                        // Keep the roof garden, but do not draw sloping
                        // terrain inside the station or the approach.
                        if center.z < 1248.
                            && east.abs() < if center.z < 1034. { 7. } else { 10.6 }
                            && p.iter().any(|v| v.y < 29.9)
                            && p.iter().any(|v| v.y > 21.6)
                        {
                            continue;
                        }
                        m.tinted_quad(p, corners.map(|v| v.1));
                    }
                }
                continue;
            }
            // A portal tile can share vertices with a much higher tunnel roof.
            // Remove intersecting surface triangles inside the hidden bore.
            if f.tunnel
                && rail < width(f) + 24.
                && [a[k], b[k], b[k + 1], a[k + 1]]
                    .iter()
                    .any(|p| p.y < f.p.y + 8.5)
            {
                continue;
            }
            let seed = hash(i, j);
            let cover = land.atlas.cover(x, z);
            let river = land.atlas.river.wet(x, z);
            let wet = land.water(x, z);
            let near = land.atlas.river.distance(x, z) < 24.;
            if dobong_banks::terrain_cell(m, corners)
                || samdong::terrain(m, corners, terrain_colour)
                || sorae::terrain(m, corners)
            {
                continue;
            }
            let [i0, i1, i2, i3] = corners.map(|v| v.with_y(HAN_LEVEL));
            if river || near {
                m.quad(i0, i1, i2, i3, 0x08446f84);
                if corners.iter().all(|p| p.y < HAN_LEVEL) {
                    continue;
                }
            }
            if wet && !near && !river {
                m.quad(a[k], b[k], b[k + 1], a[k + 1], 0x084a7889);
            } else {
                // Sample the land-use colour at shared vertices so a field
                // edge does not appear as an abrupt 32 m square.
                m.tinted_quad(corners, corners.map(terrain_colour));
            }
            if wet || near || rail < width(f) + 18. || d > 720. {
                continue;
            }
            // Keep fields open. Gather low shrubs and grass at a few
            // margins, and reserve the larger crowns for mapped woodland.
            let count = match cover {
                2 if d < 145. => 9,
                2 if d < 400. => 5,
                2 if seed % 3 != 0 => 1,
                3 | 4 if d < 185. && seed % 5 == 1 => 3,
                _ => 0,
            };
            for n in 0..count {
                let salt = hash(seed as i32, n);
                let (u, v) = if cover == 2 {
                    (
                        ((salt >> 8) % 30) as f32 + 1.,
                        ((salt >> 17) % 30) as f32 + 1.,
                    )
                } else {
                    (
                        4. + ((salt >> 8) % 8) as f32,
                        6. + ((salt >> 17) % 15) as f32,
                    )
                };
                let (tx, tz) = (x + u - 16., z + v - 16.);
                if land.atlas.cover(tx, tz) != cover
                    || land.water(tx, tz)
                    || yeouido_park::contains(tx, tz)
                {
                    continue;
                }
                let (line, clear) = land.nearest(tx, tz);
                if !line.tunnel && clear < width(line) + 10. {
                    continue;
                }
                // Interpolate on the rendered triangles. The DEM alone
                // can differ by metres on a hillside and leave trees afloat.
                let height = if u < v {
                    a[k].y + (b[k].y - a[k].y) * (v - u) / 32. + (b[k + 1].y - a[k].y) * u / 32.
                } else {
                    a[k].y + (a[k + 1].y - a[k].y) * (u - v) / 32. + (b[k + 1].y - a[k].y) * v / 32.
                };
                let p = Vec3::new(tx, height - 0.18, tz);
                let h = if cover == 2 {
                    7. + (salt % 93) as f32 * 0.117
                } else {
                    2.1 + (salt % 67) as f32 * 0.086
                };
                tree(m, p, h, salt, d < 105. && cover == 2);
                if d < 130. {
                    for k in 0..7 {
                        let q = hash(salt as i32, k);
                        let stem = p + Vec3::new(
                            (q % 400) as f32 * 0.01 - 2.,
                            0.,
                            ((q >> 12) % 480) as f32 * 0.01 - 2.4,
                        );
                        let c = if q % 3 == 0 { 0x8d844d } else { 0x63753a };
                        let tip = stem + Vec3::new(-0.11, 0.62 + (q % 48) as f32 * 0.01, 0.04);
                        let spread = if q & 1 == 0 { Vec3::X } else { Vec3::Z };
                        m.quad(
                            stem - spread * 0.42,
                            tip - spread * 0.09,
                            tip + spread * 0.10,
                            stem + spread * 0.37,
                            c,
                        );
                    }
                }
            }
        }
        a = b;
    }
}

// The walking and cycling paths are parallel to the mapped shoreline.
// The offsets and widths are indicative, the banks and islands are from
// seoul-han-water.bin. Exclude any feature crossing the running tracks.
pub(super) fn riverbank(m: &mut Mesh, land: &Land, cell: Cell) {
    let Some(edges) = land.atlas.river.shore.get(&cell) else {
        return;
    };
    for &[x, z, u, v] in edges {
        let a = Vec3::new(x, 5.71, z);
        let b = Vec3::new(u, 5.71, v);
        if yeouido_park::replaces(a, b) {
            continue;
        }
        let length = a.distance(b);
        if !(1.2..=240.).contains(&length) {
            han_revetment::missing(m, land, cell, a, b);
            continue;
        }
        let p = (a + b) * 0.5;
        if ((p.x / 96.).floor() as i32, (p.z / 96.).floor() as i32) != cell {
            continue;
        }
        let (_, dist) = land.nearest(p.x, p.z);
        if !(20.0..900.0).contains(&dist) {
            continue;
        }
        let mut r = (b - a).cross(Vec3::Y).normalize();
        if land.atlas.river.wet(p.x + r.x, p.z + r.z) {
            r = -r
        }
        let side = |n: f32| r * n + Vec3::Y * (0.27 + n * 0.19);
        let run = (b - a).normalize() * 0.47;
        for (lo, hi, color) in [
            (0., 3.2, 0x969383),
            (3.2, 6.4, 0xa59f92),
            (6.4, 7.2, 0x768140),
            (7.2, 10.6, 0x965c4d),
        ] {
            m.quad(
                a - run + side(lo),
                b + run + side(lo),
                b + run + side(hi),
                a - run + side(hi),
                color,
            )
        }
        if dist < 420. && length > 14. {
            let n = (length / 14.).floor() as usize;
            for j in 0..n {
                let p = a.lerp(b, (j as f32 + 0.5) / n as f32) + r * 14.;
                if land.water(p.x, p.z) || land.nearest(p.x, p.z).1 < 15. {
                    continue;
                }
                let salt = hash(p.x as i32, p.z as i32);
                tree(
                    m,
                    p.with_y(land.ground(p.x, p.z) - 0.34),
                    5.1 + (salt % 37) as f32 * 0.1,
                    salt,
                    true,
                )
            }
        }
    }
}

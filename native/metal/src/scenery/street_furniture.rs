//! Static sidewalk fittings. A road owns only its positive verge, as in
//! seoul-roads.ts; the other half of a divided road owns its own verge.
use super::{Cell, LIT, Land, Mesh, STEEL, Vec3, tile, width};
use glam::{Vec2, Vec3Swizzles};
use serde::de::IgnoredAny;
use std::{collections::HashMap, sync::OnceLock};

// Tree rows also reserve the lamp's midpoint on this side of the road.
pub(super) const LAMP_SIDE: i32 = 1;

// seoul-power.bin includes transmission towers as well as street poles.
// Keep only the road-derived supports (type 0), not a second procedural row.
fn poles() -> &'static HashMap<Cell, Vec<[f32; 6]>> {
    static POLES: OnceLock<HashMap<Cell, Vec<[f32; 6]>>> = OnceLock::new();
    POLES.get_or_init(|| {
        let mut grid = HashMap::<_, Vec<_>>::new();
        let (nodes, _): (Vec<[f32; 6]>, IgnoredAny) = super::read("seoul-power.bin");
        for node in nodes {
            if node[3] == 0. {
                grid.entry(tile(node[0], node[1])).or_default().push(node);
            }
        }
        grid
    })
}

// Include adjacent cells at seams. The web street export splits ways into
// short segments; test their swept widths, not just the midpoint tile.
fn clear(land: &Land, p: Vec3, radius: f32) -> bool {
    let (rail, distance) = land.nearest(p.x, p.z);
    if distance < width(rail) + radius + 2. || land.water(p.x, p.z) {
        return false;
    }
    let (x, z) = tile(p.x - 64., p.z - 64.);
    let (u, v) = tile(p.x + 64., p.z + 64.);
    for i in x..=u {
        for j in z..=v {
            for row in land.atlas.roads.get(&(i, j)).into_iter().flatten() {
                let [a, b, c, d, w, bridge, ..] = row.0;
                let delta = Vec2::new(c - a, d - b);
                let q = p.xz() - Vec2::new(a, b);
                let t = (q.dot(delta) / delta.length_squared().max(0.01)).clamp(0., 1.);
                if bridge == 0. && (q - delta * t).length_squared() < (w * 0.5 + radius).powi(2) {
                    return false;
                }
            }
        }
    }
    true
}

fn pole(m: &mut Mesh, p: Vec3, right: Vec3, height: f32) {
    let top = p + Vec3::Y * height;
    m.beam(p - Vec3::Y * 0.5, top, 0.29, 0.29, 0xaaa69b);
    let arm = p.lerp(top, 0.96);
    m.beam(arm - right * 1.15, arm + right * 1.15, 0.11, 0.11, STEEL);
    for q in [-0.88, 0., 0.88] {
        let foot = arm + right * q;
        m.beam(foot, foot + Vec3::Y * 0.31, 0.14, 0.14, 0x655745);
    }
    m.box_at(p + Vec3::Y * 1.36, Vec3::new(0.32, 0.88, 0.32), 0x323434);
    for y in [1.15, 1.56] {
        m.box_at(p + Vec3::Y * y, Vec3::new(0.33, 0.14, 0.33), 0xf3b523);
    }
}

// Web streetLamp's tied bracket and cut-off tray. Only the lower lens
// emits; no extra lights, blended pools or per-frame fixture updates.
fn lamp(m: &mut Mesh, p: Vec3, right: Vec3, main: bool) {
    let (h, reach) = if main { (8.64, 2.66) } else { (6.98, 2.03) };
    let top = p + Vec3::Y * h;
    let head = top - right * reach - Vec3::Y * 0.78;
    m.beam(p - Vec3::Y * 0.45, p + Vec3::Y * 1.12, 0.32, 0.32, 0x465059);
    m.beam(p + Vec3::Y * 1.12, top, 0.18, 0.18, 0x697278);
    m.beam(top - Vec3::Y * 0.58, head, 0.11, 0.11, STEEL);
    m.beam(
        top,
        head + right * (reach * 0.35) + Vec3::Y * 0.07,
        0.07,
        0.07,
        STEEL,
    );
    for (y, size, color) in [
        (0., Vec3::new(0.94, 0.15, 0.41), 0x3b464e),
        (-0.1, Vec3::new(0.78, 0.055, 0.33), LIT | 0xfff4db),
    ] {
        m.cuboid(
            head + Vec3::Y * y,
            right,
            Vec3::Y,
            Vec3::Y.cross(right),
            size,
            color,
        );
    }
}

fn guard(m: &mut Mesh, p: Vec3, step: Vec3) {
    for i in -2..=2 {
        let foot = p + step * i as f32;
        m.beam(
            foot - Vec3::Y * 0.45,
            foot + Vec3::Y * 1.1,
            0.096,
            0.1,
            0x525c60,
        );
    }
    for y in [0.71, 1.06] {
        let center = p + Vec3::Y * y;
        m.beam(
            center - step * 2.,
            center + step * 2.,
            0.085,
            0.073,
            0x797f80,
        );
    }
}

pub(super) fn place(
    m: &mut Mesh,
    land: &Land,
    row: &[f32; 16],
    a: Vec3,
    b: Vec3,
    dist: f32,
    gap: f32,
    freeway: bool,
) {
    let [_, _, _, _, w, bridge, _, _, _, _, _, crossing, ..] = *row;
    let len = (b - a).xz().length();
    if dist >= 125. || len <= 16. {
        return;
    }
    let mid = (a + b) * 0.5;
    let right = (b - a).cross(Vec3::Y).normalize();
    if bridge != 0. || freeway {
        // Retain the old deck-mounted light. No sidewalk outside a deck.
        if (freeway || w > 7.) && dist > gap + 3. {
            let p = mid - right * (w * 0.5);
            let top = p + Vec3::Y * 7.2;
            m.beam(p, top, 0.12, 0.12, STEEL);
            m.beam(top, top + right * 1.62, 0.11, 0.16, STEEL);
            m.box_at(
                top + right * 1.55,
                Vec3::new(0.62, 0.11, 0.48),
                LIT | 0xffedce,
            );
        }
        return;
    }
    if (a.y - b.y).abs() > len * 0.08 || w < 4. {
        return;
    }
    let half = w * 0.5;
    if w < 7. {
        if dist > 72. {
            return;
        }
        // Half-open projection: a pole at a split belongs to the next link.
        let dir = (b - a).xz() / len;
        let radius = len * 0.5 + half + 2.;
        let (x, z) = tile(mid.x - radius, mid.z - radius);
        let (u, v) = tile(mid.x + radius, mid.z + radius);
        for i in x..=u {
            for j in z..=v {
                for &[x, z, angle, _, height, _] in poles().get(&(i, j)).into_iter().flatten() {
                    let delta = Vec2::new(x, z) - a.xz();
                    let t = delta.dot(dir);
                    if (0. ..len).contains(&t)
                        && (delta.dot(right.xz()).abs() - half - 1.27).abs() < 0.7
                        && Vec2::from_angle(angle * 0.001).dot(dir).abs() > 0.97
                    {
                        let p = Vec3::new(x, land.ground(x, z), z);
                        if clear(land, p, 0.45) {
                            pole(m, p, right, height * 0.1);
                            return;
                        }
                    }
                }
            }
        }
        return;
    }
    let p = mid + right * (LAMP_SIDE as f32 * (half + 0.87));
    if !clear(land, p, 0.33) {
        return;
    }
    lamp(m, p, right, w >= 12.);
    // The 16-field native row has crossing presence, not its exact chainage.
    // Leave these approaches open, including the Konkuk station junction:
    // https://data.si.re.kr/photo/06f00510dc30000
    if crossing == 0. && w >= 10. && len > 25. && dist < 60. {
        let center = mid + right * (half + 0.38);
        let step = (b - a) * (2.4 / len);
        if [-2., 0., 2.]
            .iter()
            .all(|&s| clear(land, center + step * s, 0.18))
        {
            guard(m, center, step);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Frame;
    use crate::scenery::{Atlas, Row};

    fn triangles(atlas: &Atlas, row: [f32; 16], dist: f32) -> usize {
        let land = Land {
            atlas,
            samples: vec![Frame {
                p: Vec3::new(0., 0., -45.),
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
            campus: None,
            konkuk: None,
        };
        let mut mesh = Mesh::default();
        let a = Vec3::new(row[0], 0., row[1]);
        let b = Vec3::new(row[2], 0., row[3]);
        place(&mut mesh, &land, &row, a, b, dist, 12., row[8] != 0.);
        mesh.indices.len() / 3
    }

    #[test]
    fn crossing_and_far_links_omit_guard_and_deck_keeps_one_light() {
        let atlas = Atlas::default();
        let mut row = [0.; 16];
        row[2] = 34.;
        row[4] = 14.;
        let near = triangles(&atlas, row, 45.);
        let far = triangles(&atlas, row, 80.);
        assert!(near <= 156 && near > far && far > 0);
        assert_eq!(triangles(&atlas, row, 125.), 0);
        row[11] = 2.;
        assert_eq!(triangles(&atlas, row, 45.), far);
        row[5] = 1.;
        assert_eq!(triangles(&atlas, row, 45.), 3 * 12);
    }

    #[test]
    fn side_road_across_tile_boundary_blocks_lamp() {
        let mut atlas = Atlas::default();
        let mut row = [0.; 16];
        row[0] = -18.;
        row[2] = 16.;
        row[4] = 14.;
        let mut side = [0.; 16];
        side[3] = 30.;
        side[4] = 5.;
        atlas.roads.insert((0, 0), vec![Row(side)]);
        assert_eq!(triangles(&atlas, row, 45.), 0);
    }

    #[test]
    fn seongsu_export_supplies_one_distribution_pole() {
        let mut row = [0.; 16];
        row[..5].copy_from_slice(&[6830., 2337., 6840., 2312., 5.]);
        assert_eq!(triangles(&Atlas::default(), row, 35.), 8 * 12);
    }
}

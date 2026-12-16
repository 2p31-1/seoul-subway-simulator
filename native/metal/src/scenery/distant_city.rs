//! Mapped silhouettes for the existing 12 km terrain apron. Like
//! src/scene/distant-city.ts, index only high rises, not every street block.
use super::{
    Atlas, Cell, HashMap, Land, Mesh, Rows, Vec3, building_axes, hanyang, shade, tile, yeouido,
};

const SPAN: f32 = 1408.;
const RANGE: f32 = 11800.;
pub(super) type Skyline = HashMap<Cell, Vec<[f32; 8]>>;

fn cell(x: f32, z: f32) -> Cell {
    ((x / SPAN).floor() as i32, (z / SPAN).floor() as i32)
}

pub(super) fn index(atlas: &Atlas, background: Rows<8>) -> Skyline {
    let mut tiles = Skyline::new();
    let mut add = |row: [f32; 8]| {
        let [x, z, w, l, _, h, ..] = row;
        if h >= 22. && w >= 1. && l >= 1. && !yeouido::replaces(&row) {
            tiles.entry(cell(x, z)).or_default().push(row);
        }
    };
    for row in atlas.buildings.values().flatten() {
        add(row.0);
    }
    // The second half of seoul-streets.bin includes some mapped centres.
    // The detailed source wins even when it specifies a lower height.
    for row in background.into_values().flatten() {
        let [x, z, _, _, _, h, ..] = row.0;
        if h >= 22.
            && !atlas
                .buildings
                .get(&tile(x, z))
                .is_some_and(|rows| rows.iter().any(|r| r.0[0] == x && r.0[1] == z))
        {
            add(row.0);
        }
    }
    for rows in tiles.values_mut() {
        rows.sort_unstable_by_key(|r| (r[0] as i32, r[1] as i32, -(r[5] as i32)));
        rows.dedup_by_key(|r| (r[0] as i32, r[1] as i32));
    }
    tiles
}

fn visible(distance: f32, height: f32) -> bool {
    distance < RANGE && height >= 22. + (distance - 1800.).max(0.) * 0.0053
}

// Match building()'s three LOD bands along the entire streamed track, not
// just around its midpoint. Never fill holes it cuts for track clearance.
fn detailed(distance: f32, height: f32) -> bool {
    distance <= 490. || (height >= 24. && distance <= 910.) || (height >= 55. && distance <= 1210.)
}

pub(super) fn build(m: &mut Mesh, land: &Land, lo: Vec3, hi: Vec3) {
    let center = (lo + hi) * 0.5;
    let (a, b) = cell(center.x, center.z);
    let (x0, z0) = tile(lo.x, lo.z);
    let (x1, z1) = tile(hi.x, hi.z);
    for i in a - 9..=a + 9 {
        for j in b - 9..=b + 9 {
            let Some(rows) = land.atlas.distant.get(&(i, j)) else {
                continue;
            };
            for &row in rows {
                let [x, z, _, _, _, h, ..] = row;
                if !visible((x - center.x).hypot(z - center.z), h)
                    || (land.campus.is_some() && hanyang::patch(x, z))
                {
                    continue;
                }
                // Only the tiles visited by landscape() need a rail search.
                let (u, v) = tile(x, z);
                if (x0 - 5..=x1 + 5).contains(&u)
                    && (z0 - 5..=z1 + 5).contains(&v)
                    && detailed(land.nearest(x, z).1, h)
                {
                    continue;
                }
                if land.water(x, z) {
                    continue;
                }
                tower(m, row, land.atlas.dem(x, z));
            }
        }
    }
}

fn tower(m: &mut Mesh, [x, z, w, l, yaw, h, kind, _]: [f32; 8], ground: f32) {
    // Sink only the foot into the coarse mesh, never the roof.
    let roof = Vec3::new(x, ground + h, z);
    let down = Vec3::Y * (h + (ground - 2.).clamp(14., 55.));
    let (right, forward) = building_axes(yaw);
    let r = right * (w * 0.5);
    let f = forward * (l * 0.5);
    let seed = (x as i32).wrapping_mul(13829) ^ (z as i32).wrapping_mul(9743);
    let base = if kind == 2. || h > 100. {
        0x788997
    } else {
        0xb4b3ad
    };
    let color = shade(base, 0.61 + (seed as u32 % 54) as f32 * 0.01);
    let corners = [roof - r - f, roof - r + f, roof + r + f, roof + r - f];
    m.tinted_quad(corners, [color; 4]);
    for k in 0..4 {
        let p = corners[k];
        let q = corners[(k + 1) % 4];
        m.quad(p, p - down, q - down, q, color);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Frame, Row, building};
    use super::*;

    #[test]
    fn web_height_and_range_boundaries() {
        assert_eq!(cell(-0.5, 1408.), (-1, 1));
        assert!(visible(1800., 22.));
        assert!(!visible(1801., 22.));
        assert!(!visible(6800., 48.));
        assert!(visible(6800., 49.));
        assert!(visible(11799., 75.));
        assert!(!visible(11800., 300.));
    }

    #[test]
    fn mapped_centres_override_background_and_special_models_stay_reserved() {
        let mut atlas = Atlas::default();
        let row = |x, z, h| Row([x, z, 12., 8., 0., h, 0., 0.]);
        atlas
            .buildings
            .insert((0, 0), vec![row(10., 20., 12.), row(20., 30., 50.)]);
        let background = Rows::from([(
            "0,0".into(),
            vec![
                row(10., 20., 60.),
                row(20., 30., 60.),
                row(30., 40., 70.),
                row(30., 40., 70.),
                row(-3337., 5122., 249.),
            ],
        )]);
        let skyline = index(&atlas, background);
        assert_eq!(skyline.len(), 1);
        assert_eq!(
            skyline[&(0, 0)],
            [row(20., 30., 50.).0, row(30., 40., 70.).0]
        );
    }

    #[test]
    fn exactly_one_mesh_at_each_near_lod_handoff() {
        for (h, cutoff) in [(22., 490.), (24., 910.), (55., 1210.)] {
            for x in [cutoff, cutoff + 1.] {
                let row = [x, 0., 18., 12., 644., h, 1., 0.];
                let mut atlas = Atlas::default();
                atlas.distant.insert(cell(x, 0.), vec![row]);
                let land = Land {
                    atlas: &atlas,
                    campus: None,
                    konkuk: None,
                    samples: vec![Frame {
                        p: Vec3::ZERO,
                        f: Vec3::Z,
                        r: Vec3::X,
                        up: Vec3::Y,
                        tunnel: false,
                        gap: 0.,
                        side: 1.,
                        wire: 0.,
                        limit: 0.,
                        grade: 0.,
                    }],
                };
                let mut near = Mesh::default();
                building(&mut near, &land, &row);
                let mut far = Mesh::default();
                build(&mut far, &land, Vec3::ZERO, Vec3::ZERO);
                assert_eq!(near.indices.is_empty(), x > cutoff);
                assert_eq!(far.indices.len(), if x > cutoff { 30 } else { 0 });
                assert!(far.glazing.is_empty());
            }
        }
    }
}

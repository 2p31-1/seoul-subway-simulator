//! Mapped silhouettes for the existing 12 km terrain apron. Like
//! src/scene/distant-city.ts, index only high rises, not every street block.
use super::{
    Atlas, Cell, HashMap, LIT, Land, Mesh, OFFICE_WINDOW, Rows, Vec3, WINDOW, building_axes,
    facades::Style, hanyang, hash, shade, tile, yeouido,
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

// Share the cutoffs with the detailed mesh so a tower appears exactly once.
pub(super) fn detailed(distance: f32, height: f32) -> bool {
    distance <= 490. || (height >= 24. && distance <= 910.) || (height >= 55. && distance <= 1210.)
}

pub(super) fn build(m: &mut Mesh, land: &Land, lo: Vec3, hi: Vec3, city: super::City) {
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
                let distance = (x - center.x).hypot(z - center.z);
                if !visible(distance, h) || (land.campus.is_some() && hanyang::patch(x, z)) {
                    continue;
                }
                // Only the tiles visited by landscape() need a rail search.
                let (u, v) = tile(x, z);
                if (x0 - 5..=x1 + 5).contains(&u)
                    && (z0 - 5..=z1 + 5).contains(&v)
                    && detailed(city.lod_distance(x, z, || land.nearest(x, z).1), h)
                {
                    continue;
                }
                if land.water(x, z) {
                    continue;
                }
                tower(m, row, land.atlas.dem(x, z), center, distance);
            }
        }
    }
}

fn tower(m: &mut Mesh, row: [f32; 8], ground: f32, center: Vec3, distance: f32) {
    let [x, z, w, l, yaw, h, kind, floors] = row;
    let (right, forward) = building_axes(yaw);
    let r = right * (w * 0.5);
    let f = forward * (l * 0.5);
    let seed = hash(x as i32, z as i32);
    // Dongho Bridge view of Seoul Forest: pale apartment frames beside
    // blue curtain walls, not a single glass finish above 100 metres.
    let glass = kind == 2. || (h > 85. && seed % 3 == 0);
    let base = if glass {
        [0x688598, 0x758c91, 0x8093a2, 0x85999b]
    } else {
        [0xc3b9ac, 0xc2c1bb, 0xd5d0c3, 0xb4b2a9]
    }[(seed & 3) as usize];
    let color = shade(base, 0.86 + ((seed >> 8) % 21) as f32 * 0.01);
    let foot = shade(color, 0.52);
    let detail = distance < 3700. && h > distance * 0.014;
    let mut roof = Vec3::new(x, ground + h, z);
    if detail && h > 65. && h > distance * 0.036 && w.min(l) > 14. {
        // Recess the service storey inside the mapped height envelope.
        let rise = (h * 0.04).clamp(2.8, 5.);
        let scale = if glass { 0.78 } else { 0.44 };
        m.cuboid(
            roof - Vec3::Y * (rise * 0.5),
            right,
            Vec3::Y,
            forward,
            Vec3::new(w * scale, rise, l * scale),
            shade(color, 0.82),
        );
        roof.y -= rise;
    }
    // Shade the buried foot, but measure window heights from grade only.
    let height = roof.y - ground;
    let down = Vec3::Y * (height + (ground - 2.).clamp(14., 55.));
    let corners = [roof - r - f, roof - r + f, roof + r + f, roof + r - f];
    m.tinted_quad(corners, [shade(color, 0.84); 4]);
    for k in 0..4 {
        let p = corners[k];
        let q = corners[(k + 1) % 4];
        m.tinted_quad([p, p - down, q - down, q], [color, foot, foot, color]);
    }
    if !detail {
        return;
    }

    // Group floors as in distant-city.ts. Each opaque ribbon uses the
    // existing six-room shader, never six meshes or an emissive roof.
    let storey = if floors > 0. {
        (h / floors).clamp(2.8, 4.2)
    } else {
        3.2
    };
    let budget = ((height - 4.) / storey.max(distance * 0.004))
        .floor()
        .clamp(1., 14.) as i32;
    let style = Style::new(kind, w, l, h);
    let apartment = !glass && style == Style::Apartment;
    // Match the near facade's use, so a block keeps its lights across LODs.
    let glazing = if style == Style::Office {
        OFFICE_WINDOW
    } else {
        WINDOW
    } | LIT;
    for (normal, half, side, span) in [(right, w * 0.5, forward, l), (forward, l * 0.5, -right, w)]
    {
        let facing = normal.dot(center - roof);
        // Skip back faces and foreshortened ends under ~5 pixels wide.
        if span < 9. || (facing.abs() - half) * span < distance * distance * 0.007 {
            continue;
        }
        let outward = normal * facing.signum();
        let axis = side * facing.signum();
        // As in the Seobinggo photo in facades.rs, a solid pier separates
        // stacked balcony banks. Trade vertical samples for the second bank
        // only on broad slabs with enough detail for at least four pairs.
        let paired = apartment && span >= 32. && budget >= 8;
        let rows = if paired { budget / 2 } else { budget };
        let pitch = (height - 4.) / rows as f32;
        let (coverage, fraction, cap) = if paired {
            (0.88, 0.36, 7.6)
        } else if glass {
            (0.91, 0.54, 3.8)
        } else {
            (0.78, 0.36, 3.8)
        };
        let pane = Vec3::Y * (pitch * fraction).min(cap);
        let width = span * coverage;
        let start = roof + outward * (half + 0.08) - axis * (width * 0.5);
        let split = width * [0.40, 0.46, 0.54, 0.60][((seed >> 5) & 3) as usize];
        let pier = span * 0.05;
        for i in 0..rows {
            let tints = [0x435766, 0x566c79, 0x69808b, 0x59666c];
            let bits = hash(seed as i32, i) as usize;
            let a = start - Vec3::Y * (1. + (i as f32 + 0.5) * pitch) + pane * 0.5;
            let b = a + axis * width;
            let end = if paired { a + axis * (split - pier) } else { b };
            m.quad(a, end, end - pane, a - pane, tints[bits & 3] | glazing);
            if paired {
                let c = a + axis * (split + pier);
                m.quad(c, b, b - pane, c - pane, tints[(bits >> 2) & 3] | glazing);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{City, Frame, Row, building_with_clearance};
    use super::*;

    #[test]
    #[ignore]
    fn skyline_benchmark() {
        let atlas = Atlas::load();
        let center = Vec3::new(3900., 22., 3900.);
        let land = Land {
            atlas: &atlas,
            campus: None,
            konkuk: None,
            samples: (-40..=40)
                .map(|n| Frame {
                    p: center + Vec3::Z * (20 * n) as f32,
                    f: Vec3::Z,
                    r: Vec3::X,
                    up: Vec3::Y,
                    tunnel: false,
                    gap: 0.,
                    side: 1.,
                    wire: 0.,
                    limit: 0.,
                    grade: 0.,
                })
                .collect(),
        };
        let mut times = vec![];
        let mut m = Mesh::default();
        for _ in 0..61 {
            m.vertices.clear();
            m.indices.clear();
            let start = std::time::Instant::now();
            build(
                &mut m,
                &land,
                land.samples[0].p,
                land.samples[80].p,
                Default::default(),
            );
            times.push(start.elapsed());
            std::hint::black_box(&m);
        }
        times.sort();
        eprintln!(
            "p50 {:?} p95 {:?}, quads {}",
            times[30],
            times[57],
            m.indices.len() / 6
        );
    }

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
    fn windows_respect_grade_silhouette_and_far_mesh_budget() {
        let row = [0., 0., 43., 40., 904., 172., 1., 45.];
        let ground = 80.;
        for distance in [2100., 8000.] {
            let mut mesh = Mesh::default();
            tower(&mut mesh, row, ground, Vec3::X * distance, distance);
            assert!(mesh.glazing.is_empty());
            let mut windows = 0;
            let mut bottom = f32::MAX;
            let mut top = f32::MIN;
            for quad in mesh.vertices.chunks_exact(4) {
                let words: &[u32] = bytemuck::cast_slice(&quad[..1]);
                let ribbon = words[6] >> 24 == (WINDOW | LIT) >> 24;
                windows += usize::from(ribbon);
                for v in quad {
                    let y = v.position[1];
                    bottom = bottom.min(y);
                    top = top.max(y);
                    if ribbon {
                        assert!(y > ground && y < ground + row[5]);
                    }
                }
            }
            assert_eq!(bottom, ground - 55.);
            assert_eq!(top, ground + row[5]);
            if distance == 2100. {
                assert!((1..=28).contains(&windows));
                assert!(mesh.indices.len() <= (5 + 6 + 28) * 6);
            } else {
                assert_eq!(windows, 0);
                assert_eq!(mesh.indices.len(), 30);
            }
        }
    }

    #[test]
    fn apartment_banks_share_a_pier_and_the_original_row_budget() {
        let mut mesh = Mesh::default();
        // 60 m of facade at 5.96 m per sample allows ten window quads.
        let row = [0., 0., 16., 48., 0., 64., 1., 20.];
        tower(&mut mesh, row, 0., Vec3::X * 1490., 1490.);
        assert_eq!(mesh.indices.len(), (5 + 10) * 6);
        assert!(mesh.glazing.is_empty());
        let windows = &mesh.vertices[20..];
        let pier = (windows[1].position[2], windows[4].position[2]);
        assert!(pier.0 < pier.1);
        for pair in windows.chunks_exact(8) {
            assert_eq!((pair[1].position[2], pair[4].position[2]), pier);
            assert_eq!(pair[0].position[1], pair[4].position[1]);
            for v in pair {
                assert_eq!(v.color >> 24, (WINDOW | LIT) >> 24);
                assert!(v.position[1] > 0. && v.position[1] < row[5]);
            }
        }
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
                let check = |land: &Land, city: City| {
                    let mut near = Mesh::default();
                    building_with_clearance(&mut near, land, &row, None, city);
                    let mut far = Mesh::default();
                    build(&mut far, land, Vec3::ZERO, Vec3::ZERO, city);
                    assert_eq!(near.indices.is_empty(), x > cutoff);
                    assert_eq!(far.indices.is_empty(), x <= cutoff);
                    if x > cutoff {
                        // One roof, four walls and only window ribbons after them.
                        assert!(far.indices.len() >= 30);
                        for quad in far.vertices[20..].chunks_exact(4) {
                            let words: &[u32] = bytemuck::cast_slice(&quad[..1]);
                            assert_eq!(words[6] >> 24, (WINDOW | LIT) >> 24);
                        }
                    }
                    assert!(far.glazing.is_empty());
                };
                check(&land, City::default());
                // Keep the eye at the origin but move the railway out of range.
                let mut detached = land;
                detached.samples[0].p.x = -1800.;
                check(
                    &detached,
                    City {
                        eye: Some(Vec3::ZERO),
                        buried: false,
                    },
                );
            }
        }
    }
}

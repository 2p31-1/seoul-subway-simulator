//! River silhouettes beyond the ordinary 1,210 m building cutoff.
//! https://commons.wikimedia.org/wiki/File:Cityscape_of_Yeouido_skyscrapers_and_Hangang_Railway_Bridge_20240501113854.jpg
//! https://commons.wikimedia.org/wiki/File:63_Building.jpg
//! https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/15/12694/27938
//! The views constrain silhouettes, not surveyed band heights or roof plant.
use super::{LIT, Land, Mesh, REFLECT, Vec3, WINDOW, building_axes, shade, tile};

// Atlas centres, not additional footprints. Keep the same models up close.
const SQUARE_63: (i32, i32) = (-3337, 5122);
const TOWERS: [(i32, i32); 3] = [SQUARE_63, (-4487, 4366), (-4432, 4323)];
// Two 40-storey towers south of 63 and the front ranks of 12-storey
// slabs between 63 and Wonhyo Bridge in seoul-buildings.bin.
const HOMES: [(i32, i32); 7] = [
    (-3367, 5239),
    (-3422, 5282),
    (-3441, 5014),
    (-3499, 4901),
    (-3537, 4853),
    (-3552, 4920),
    (-3590, 4872),
];

pub(super) fn replaces(row: &[f32; 8]) -> bool {
    let centre = (row[0] as i32, row[1] as i32);
    (TOWERS.contains(&centre) || HOMES.contains(&centre))
        && row[0] == centre.0 as f32
        && row[1] == centre.1 as f32
}

pub(super) fn skyline(m: &mut Mesh, land: &Land, lo: Vec3, hi: Vec3) {
    for centre in TOWERS.into_iter().chain(HOMES) {
        let (x, z) = (centre.0 as f32, centre.1 as f32);
        let dx = (lo.x - x).max(x - hi.x).max(0.);
        let dz = (lo.z - z).max(z - hi.z).max(0.);
        let distance = dx.hypot(dz);
        let home = HOMES.contains(&centre);
        if (home && distance >= 11800.) || (!home && dx.max(dz) > 4500.) {
            continue;
        }
        let Some(row) = land
            .atlas
            .buildings
            .get(&tile(x, z))
            .and_then(|rows| rows.iter().find(|row| row.0[0] == x && row.0[1] == z))
        else {
            continue;
        };
        let [_, _, w, l, yaw, h, _, _] = row.0;
        let base = Vec3::new(x, land.ground(x, z), z);
        if centre == SQUARE_63 {
            square63(m, base, row.0, distance);
        } else if home {
            if h >= 22. + (distance - 1800.).max(0.) * 0.0053 {
                housing(m, base, row.0, distance);
            }
        } else {
            // Parc1: red external columns frame the recessed blue glazing.
            let (right, front) = building_axes(yaw);
            let up = Vec3::Y;
            let mid = base + up * (h * 0.5 - 1.);
            m.cuboid(
                mid,
                right,
                up,
                front,
                Vec3::new(w - 4., h + 2., l - 4.),
                REFLECT | 0x809bad,
            );
            for i in [-1., 1.] {
                for j in [-1., 1.] {
                    let corner = right * (i * (w * 0.5 - 2.)) + front * (j * (l * 0.5 - 2.));
                    m.cuboid(
                        mid + corner,
                        right,
                        up,
                        front,
                        Vec3::new(4., h + 2., 4.),
                        0xa22b39,
                    );
                }
            }
            let roof = base + up * h;
            m.cuboid(
                roof + up * 3.,
                right,
                up,
                front,
                Vec3::new(16., 6., 16.),
                0x57636d,
            );
            m.cuboid(
                roof + up * 7.,
                right,
                up,
                front,
                Vec3::new(32., 2., 32.),
                0x98a6ae,
            );
        }
    }
}

const INK: u32 = 0x252931;
const BELT: u32 = 0x343943;

fn square63(m: &mut Mesh, base: Vec3, row: [f32; 8], distance: f32) {
    let [_, _, w, l, yaw, h, ..] = row;
    let (right, front) = building_axes(yaw);
    let half = right * (w * 0.48);
    let depth = |y: f32| front * (14. + (l * 0.5 - 14.) * (-y.max(0.) / 29.).exp());
    // A graded spandrel in the glass itself, not a second surface just
    // outside it. Fade to the mean tint when a storey becomes subpixel.
    let contrast = ((2000. - distance) / 850.).clamp(0., 1.);
    let gold =
        |y: f32, k: f32| REFLECT | shade(0xeac997, k * (1. - 0.54 * (-y.max(0.) / 38.).exp()));
    let mut bottom = -2.;
    let pitch = (h - 6.) / 60.;
    let mut section = |top: f32, face: Option<u32>, side| {
        let a = base + Vec3::Y * bottom;
        let b = base + Vec3::Y * top;
        let (p, q) = (depth(bottom), depth(top));
        for s in [-1., 1.] {
            let r = half * s;
            let inner = r - right * (1.6 * s);
            let u = a + p * s;
            let v = b + q * s;
            // Interpolate along the same straight edge as the corner
            // strips, so extra storey samples cannot open a crack.
            let point = |y| u.lerp(v, (y - bottom) / (top - bottom));
            let mut pane = |lo, hi, low, high| {
                let (p, q) = (point(lo), point(hi));
                m.tinted_quad(
                    [p - inner, p + inner, q + inner, q - inner],
                    [low, low, high, high],
                );
            };
            if let Some(c) = face {
                pane(bottom, top, c, c);
            } else if contrast == 0. {
                pane(bottom, top, gold(bottom, 0.96), gold(top, 0.96));
            } else {
                let mut y = bottom;
                let first = (bottom.max(0.) / pitch).floor() as i32 + 1;
                for floor in first..=60 {
                    let line = floor as f32 * pitch;
                    if line <= bottom {
                        continue;
                    }
                    if line > top {
                        break;
                    }
                    let sill = line - 0.95;
                    let glass = gold(sill, 0.96 + contrast * 0.04);
                    pane(y, sill, gold(y, 0.96 + contrast * 0.04), glass);
                    pane(sill, line, glass, gold(line, 0.96 - contrast * 0.31));
                    y = line;
                }
                if y < top {
                    pane(y, top, gold(y, 0.96), gold(top, 0.96));
                }
            }
            m.quad(u - r, u - inner, v - inner, v - r, INK);
            m.quad(u + inner, u + r, v + r, v + inner, INK);
            let spine = front * (2.3 * s);
            let foot = a + r;
            let head = b + r;
            m.quad(foot + spine, foot - spine, head - spine, head + spine, INK);
            m.quad(foot + p * s, foot + spine, head + spine, head + q * s, side);
            m.quad(foot - spine, foot - p * s, head - q * s, head - spine, side);
        }
        bottom = top;
    };
    // Sixty above-ground floors. Only the narrow returns carry the
    // paired dark bands, around 30% and 60% of the visible height.
    for i in [2, 5, 9, 14, 18, 19, 27, 36, 37, 57, 58, 60] {
        let top = i as f32 * pitch;
        let side = REFLECT | shade(0xb19a82, 1. - 0.46 * (-top / 38.).exp());
        if i == 58 {
            section(top, Some(INK), INK);
        } else if matches!(i, 18 | 19 | 36 | 37) {
            section(top - 2., None, side);
            section(top, None, BELT);
        } else {
            section(top, None, side);
        }
    }
    section(h - 4., Some(0x776653), INK);
    section(h, Some(0xc7ae87), 0x887866);
    let roof = base + Vec3::Y * h;
    let edge = depth(h);
    m.quad(
        roof - half - edge,
        roof - half + edge,
        roof + half + edge,
        roof + half - edge,
        0x67594c,
    );
    m.cuboid(
        roof + Vec3::Y * 1.6,
        right,
        Vec3::Y,
        front,
        Vec3::new(36., 3.2, 16.),
        0x625f59,
    );
    let mast = roof + half * 0.87 + edge * 0.71;
    m.beam(mast, mast + Vec3::Y * 8., 2.8, 2.8, 0x794843);
    m.beam(
        mast + Vec3::Y * 8.,
        mast + Vec3::Y * 23.,
        1.1,
        1.1,
        0x474348,
    );
}

fn housing(m: &mut Mesh, base: Vec3, row: [f32; 8], distance: f32) {
    let [_, _, w, l, yaw, h, _, floors] = row;
    let (right, front) = building_axes(yaw);
    let tower = h > 100.;
    let wall = if tower { 0xa8b6bf } else { 0xf1eee7 };
    let up = Vec3::Y;
    let height = if tower { h - 9. } else { h };
    let roof = base + up * height;
    let r = right * (w * 0.5);
    let f = front * (l * 0.5);
    m.quad(
        roof - r - f,
        roof - r + f,
        roof + r + f,
        roof + r - f,
        0x838989,
    );
    if tower {
        for (y, span, rise) in [(3., 26., 6.), (7.5, 17., 3.)] {
            m.cuboid(
                roof + up * y,
                right,
                up,
                front,
                Vec3::new(span, rise, span),
                0x657986,
            );
        }
    }
    // Keep the residential ribbon shader for nighttime occupancy. Group
    // floors in pairs across the river and leave the short slab ends solid.
    let rows = (floors / 2.).round().clamp(1., 14.) as i32;
    let pitch = height / rows as f32;
    for (out, half) in [(f, r), (r, -f)] {
        for s in [-1., 1.] {
            let centre = base + out * s;
            let edge = half * s;
            let mut panel = |a: f32, b: f32, low, high, color| {
                let p = centre + edge * a;
                let q = centre + edge * b;
                m.quad(
                    p + up * low,
                    q + up * low,
                    q + up * high,
                    p + up * high,
                    color,
                );
            };
            if !tower && half.length() < 12. {
                panel(-1., 1., -6., height, wall);
                continue;
            }
            if distance >= 3700. || height <= distance * 0.014 {
                // Approximate the area-weighted frame and glazing rather
                // than turning the whole elevation white at the cutoff.
                let mean = if tower { 0x71899d } else { 0xc2c6c5 };
                panel(-1., 1., -6., height, mean);
                continue;
            }
            panel(-1., 1., -6., 0., shade(wall, 0.78));
            panel(-1., -0.9, 0., height, wall);
            panel(0.9, 1., 0., height, wall);
            panel(-0.06, 0.06, 0., height, wall);
            for (a, b) in [(-0.9, -0.06), (0.06, 0.9)] {
                for i in 0..rows {
                    let y = pitch * i as f32;
                    let lintel = y + pitch * if tower { 0.78 } else { 0.54 };
                    let glass = if tower { 0x536f85 } else { 0x87969c };
                    panel(a, b, y, lintel, WINDOW | LIT | glass);
                    panel(a, b, lintel, pitch * (i + 1) as f32, wall);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bronze_flare_belt_pairs_and_roof_survive_distance() {
        let row = [-3337., 5122., 65., 43., -670., 252., 2., 63.];
        let (_, front) = building_axes(row[4]);
        for distance in [1050., 3200.] {
            let mut mesh = Mesh::default();
            square63(&mut mesh, Vec3::ZERO, row, distance);
            let mut bands = Vec::new();
            let mut seams = 0;
            let mut depth = [0_f32; 2];
            let mut peak = 0_f32;
            for q in mesh.vertices.chunks_exact(4) {
                let p = Vec3::from_array(q[0].position);
                let b = Vec3::from_array(q[1].position);
                let c = Vec3::from_array(q[2].position);
                assert!((b - p).cross(c - p).length() > 0.1);
                peak = peak.max(c.y);
                if q[0].color == BELT && bands.last() != Some(&c.y) {
                    bands.push(c.y);
                }
                if q[0].color & REFLECT != 0 {
                    if q[0].color > q[2].color {
                        seams += 1;
                    }
                    let zone = usize::from(p.y > 120.);
                    depth[zone] = depth[zone].max(p.dot(front).abs());
                }
            }
            assert_eq!(bands.len(), 4);
            assert!(bands[1] - bands[0] < 5. && bands[3] - bands[2] < 5.);
            assert!(bands[2] - bands[1] > 60.);
            assert!(depth[0] > 21. && (14.0..14.2).contains(&depth[1]));
            assert_eq!(peak, 275.);
            assert_eq!(seams, if distance < 2000. { 118 } else { 0 });
            assert!(mesh.vertices.len() < 2000 && mesh.glazing.is_empty());
        }
    }

    #[test]
    fn mapped_homes_have_one_replacement_and_residential_balconies() {
        let rows = super::super::read::<Vec<super::super::Row<8>>>("seoul-buildings.bin");
        for (x, z) in HOMES {
            let mut matches = rows
                .iter()
                .filter(|r| r.0[0] == x as f32 && r.0[1] == z as f32);
            let mut row = matches.next().unwrap().0;
            assert!(matches.next().is_none() && replaces(&row));
            assert_eq!(row[6], 1.);
            let mut mesh = Mesh::default();
            housing(&mut mesh, Vec3::ZERO, row, 1200.);
            assert!(mesh.vertices.iter().all(|v| v.position[1] <= row[5]));
            let panes = mesh
                .vertices
                .iter()
                .filter(|v| v.color >> 24 == (WINDOW | LIT) >> 24)
                .count();
            assert_eq!(panes / 4, if row[7] == 12. { 24 } else { 112 });
            row[0] -= 0.5;
            assert!(!replaces(&row));
        }
    }
}

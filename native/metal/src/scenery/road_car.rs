//! Passenger fleet in metres, +Z leading. Keep the belt, wheelbase and
//! glazing proportions of src/scene/road-models.ts at both draw distances.
use super::{LIT, Mesh, REFLECT, Vec3, shade};

const GLASS: u32 = REFLECT | 0x293945;
const TRIM: u32 = 0x20242a;
const TIRE: u32 = 0x191b1e;
const AXLES: [f32; 2] = [-1.46, 1.44];

/// `base` is the tyre contact plane centre, not the chassis centre.
pub(crate) fn draw(m: &mut Mesh, base: Vec3, forward: Vec3, up: Vec3, seed: u32, distance: f32) {
    let side = up.cross(forward);
    let at = |x: f32, y: f32, z: f32| base + side * x + up * y + forward * z;
    let kind = (seed % 5) as usize;
    let paint = [0xbebeb9, 0x242832, 0xe57a32, 0x767d80, 0xebeade][kind];
    let suv = matches!(kind, 1 | 3);
    let near = distance <= 65.;
    let (radius, shoulder, waist, eave, rear, hatch) = if suv {
        (0.38, 0.91, 1.033, 1.686, -2.06, -1.74)
    } else {
        (0.334, 0.76, 0.87, 1.386, -1.98, -0.98)
    };

    // Clipped corners turn the bumper and lights around the fenders.
    // The two longitudinal spans are cut out for wheel wells up close.
    let section = |y, width: f32, end: f32, corner: f32, nose: f32| {
        [
            at(width, y, corner),
            at(width, y, -corner),
            at(end, y, -nose),
            at(-end, y, -nose),
            at(-width, y, -corner),
            at(-width, y, corner),
            at(-end, y, nose),
            at(end, y, nose),
        ]
    };
    let sill = section(0.17, 0.866, 0.69, 2.02, 2.23);
    let bumper = section(0.36, 0.933, 0.74, 2.08, 2.35);
    let belt = section(shoulder, 0.94, 0.72, 2.08, 2.31);
    let mut deck = section(waist, 0.867, 0.69, -rear, 2.18);
    if near && !suv {
        // Extend the stamped boot lid over the tail lamps.
        for i in [2, 3] {
            deck[i] -= forward * 0.104;
        }
    }
    for i in [0, 5] {
        deck[i] -= up * 0.042;
    }
    for i in [6, 7] {
        deck[i] -= up * 0.074;
    }
    let cowl = |s: f32| at(s * 0.867, waist, 1.11);
    let trim = if near { shade(paint, 0.45) } else { TRIM };
    for i in 0..8 {
        let j = (i + 1) % 8;
        if !near || i % 4 != 0 {
            m.tinted_quad(
                [sill[i], sill[j], bumper[j], bumper[i]],
                [TRIM, TRIM, trim, trim],
            );
        }
        if near && i == 2 {
            // The plate sits inside a stamped recess, not on top of the
            // bumper. The upper return shades the plate from overhead light.
            let well = [
                at(0.32, 0.411, -2.304),
                at(-0.32, 0.411, -2.304),
                at(-0.36, 0.591, -2.286),
                at(0.36, 0.591, -2.286),
            ];
            let rim = [bumper[2], bumper[3], belt[3], belt[2]];
            for k in 0..4 {
                let next = (k + 1) % 4;
                let inset = shade(paint, [0.92, 0.7, 0.36, 0.7][k]);
                m.tinted_quad(
                    [rim[k], rim[next], well[next], well[k]],
                    [paint, paint, inset, inset],
                );
            }
            m.tinted_quad(well, [trim; 4]);
        } else if !near || i % 4 != 0 {
            m.quad(bumper[i], bumper[j], belt[j], belt[i], paint);
        }
        if i % 4 == 0 {
            let s = if i == 0 { 1. } else { -1. };
            let crease = at(s * 0.94, shoulder, 1.11);
            m.quad(belt[i], crease, cowl(s), deck[i], paint);
            m.quad(crease, belt[j], deck[j], cowl(s), paint);
        } else {
            m.quad(belt[i], belt[j], deck[j], deck[i], paint);
        }
    }
    m.quad(sill[0], sill[1], sill[4], sill[5], TRIM);
    // Keep the dark core inside the axles. The four edge strips fade
    // towards asphalt instead of leaving a black rectangle past the tyres.
    let footprint = |x: f32, z: f32| {
        [
            at(-x, 0.013, -z),
            at(-x, 0.013, z),
            at(x, 0.013, z),
            at(x, 0.013, -z),
        ]
    };
    let outer = footprint(0.86, 2.04);
    let core = if near { footprint(0.59, 1.39) } else { outer };
    let dark = 0x323234;
    m.tinted_quad(core, [dark; 4]);
    if near {
        let asphalt = 0x545557;
        for i in 0..4 {
            let j = (i + 1) % 4;
            m.tinted_quad(
                [outer[i], outer[j], core[j], core[i]],
                [asphalt, asphalt, dark, dark],
            );
        }
    }
    m.quad(deck[5], deck[0], cowl(1.), cowl(-1.), paint);
    m.quad(deck[0], deck[7], deck[6], deck[5], paint);
    if near && !suv {
        let lip = |s: f32| at(s * 0.75, waist + 0.041, -2.214);
        let edge = |s: f32| at(s * 0.867, waist + 0.012, -2.095);
        m.quad(deck[4], edge(-1.), edge(1.), deck[1], paint);
        m.quad(edge(-1.), lip(-1.), lip(1.), edge(1.), paint);
        m.quad(lip(-1.), deck[3], deck[2], lip(1.), shade(paint, 0.85));
        for (a, b, s) in [(4, 3, -1.), (1, 2, 1.)] {
            m.quad(deck[a], deck[b], lip(s), edge(s), paint);
        }
    } else {
        m.quad(deck[4], deck[3], deck[2], deck[1], paint);
    }

    // Divide the side glazing at the pillars instead of overlaying boxes.
    let roof_y = eave + 0.064;
    let drop = if suv { 0.045 } else { 0.088 };
    let rail = |s: f32, z, dip| at(s * 0.715, eave - dip, z);
    let crown = |s: f32, z, dip| at(s * 0.58, roof_y - dip, z);
    // Each transverse cut includes the window sill, eaves and roof crown.
    // This keeps the three surfaces joined along the fastback curve.
    let cut = |bottom, top, dip: f32, ridge| {
        [
            at(0.867, waist, bottom),
            rail(1., top, dip),
            crown(1., ridge, dip * 0.5),
            crown(-1., ridge, dip * 0.5),
            rail(-1., top, dip),
            at(-0.867, waist, bottom),
        ]
    };
    let mut prev = cut(rear, hatch, drop, hatch + 0.135);
    let mut pane = |bottom, top, dip, ridge, color| {
        let next = cut(bottom, top, dip, ridge);
        for i in 0..5 {
            let side = i == 0 || i == 4;
            let finish = if side { color } else { paint };
            let points = [next[i], prev[i], prev[i + 1], next[i + 1]];
            let colors = if near && finish == GLASS {
                let sky = REFLECT | 0x556774;
                if i == 0 {
                    [GLASS, GLASS, sky, sky]
                } else {
                    [sky, sky, GLASS, GLASS]
                }
            } else {
                [finish; 4]
            };
            m.tinted_quad(points, colors);
        }
        prev = next;
    };
    pane(
        rear + if suv { 0.13 } else { 0.32 },
        hatch + 0.13,
        drop * 0.6,
        hatch + 0.23,
        paint,
    );
    if suv && near {
        pane(-1.23, -1.22, 0., -1.22, GLASS);
        pane(-1.16, -1.15, 0., -1.15, TRIM);
    }
    pane(-0.235, -0.32, 0., -0.32, GLASS);
    if near {
        pane(-0.14, -0.225, 0., -0.225, TRIM);
    }
    pane(1.01, 0.26, 0.024, 0.14, GLASS);
    pane(1.11, 0.35, 0.05, 0.215, paint);
    for s in [-1., 1.] {
        let front = s > 0.;
        let (lo, hi, dip) = if front {
            (1.11, 0.35, 0.05)
        } else {
            (rear, hatch, drop)
        };
        let bottom = |x: f32| at(x * s * 0.867, waist, lo);
        let top = |x: f32| rail(x * s, hi, dip);
        if !near {
            m.quad(bottom(-1.), bottom(1.), top(1.), top(-1.), GLASS);
        } else if front {
            // The steep sky ray on this pane can turn the entire windshield
            // white. Blend dashboard and skylight tints between the A pillars.
            m.tinted_quad(
                [bottom(-1.), bottom(1.), top(1.), top(-1.)],
                [0x293945, 0x293945, 0x8095a2, 0x8095a2],
            );
        } else {
            // Bow the rear pane out between the C pillars. Its two slopes
            // catch different parts of the panorama without opening a seam.
            let low = |x: f32| bottom(x * 0.85);
            let high = |x: f32| top(x * 0.9);
            let bow = |x| low(x).lerp(high(x), 0.56) + (up - forward) * 0.024;
            for sign in [-1., 1.] {
                let edge = bottom(sign).lerp(top(sign), 0.56);
                m.quad(bottom(sign), low(sign), bow(sign), edge, paint);
                m.quad(edge, bow(sign), high(sign), top(sign), paint);
            }
            let foot = REFLECT | 0x151e29;
            let sky = REFLECT | 0x647582;
            m.tinted_quad(
                [low(-1.), low(1.), bow(1.), bow(-1.)],
                [foot, foot, GLASS, GLASS],
            );
            m.tinted_quad(
                [bow(-1.), bow(1.), high(1.), high(-1.)],
                [GLASS, GLASS, sky, sky],
            );
        }
        m.quad(
            rail(-s, hi, dip),
            rail(s, hi, dip),
            crown(s, hi - s * 0.135, dip * 0.5),
            crown(-s, hi - s * 0.135, dip * 0.5),
            paint,
        );

        // Follow the bumper rake, including the return onto the quarter.
        let face = |x: f32, t: f32| at(x * s, 0.36 + (shoulder - 0.36) * t, s * (2.356 - 0.04 * t));
        if front {
            m.quad(
                face(-0.59, 0.),
                face(0.59, 0.),
                face(0.49, 0.62),
                face(-0.49, 0.62),
                TRIM,
            );
        }
        let lamp = LIT | if front { 0xffebc7 } else { 0xcd361f };
        if !suv {
            // Thin transverse light bar between the two corner clusters.
            m.quad(
                face(-0.43, 0.82),
                face(0.43, 0.82),
                face(0.43, 0.9),
                face(-0.43, 0.9),
                lamp,
            );
        }
        for sign in [-1., 1.] {
            let lens = |x: f32, t| face(sign * x, t);
            let edge = |t: f32| at(sign * s * 0.94, 0.36 + (shoulder - 0.36) * t, s * 2.094);
            let t = if suv { 0.47 } else { 0.72 };
            m.quad(
                lens(0.43, 0.75),
                lens(0.725, t),
                lens(0.725, 0.97),
                lens(0.43, 0.9),
                lamp,
            );
            m.quad(
                lens(0.725, t),
                edge(0.82),
                edge(0.97),
                lens(0.725, 0.97),
                lamp,
            );
        }
        if near {
            let trim = |z, h| at(s * 0.874, waist + h, z);
            m.quad(
                trim(1.09, 0.),
                trim(rear + 0.06, 0.),
                trim(rear + 0.06, 0.022),
                trim(1.09, 0.022),
                TRIM,
            );
            for z in [-0.92, -0.02] {
                let handle = |u, h| at(s * 0.94, shoulder + h, u);
                m.quad(
                    handle(z + 0.17, 0.),
                    handle(z, 0.),
                    handle(z, 0.028),
                    handle(z + 0.17, 0.028),
                    0x666868,
                );
            }
            let plate = |x, t: f32| {
                if front {
                    face(x, t) + forward * 0.009
                } else {
                    at(-x, 0.37 + 0.4 * t, -2.316 + 0.04 * t)
                }
            };
            m.quad(
                plate(-0.25, 0.16),
                plate(0.25, 0.16),
                plate(0.25, 0.44),
                plate(-0.25, 0.44),
                if kind == 2 { 0xe8b344 } else { 0xe6e5da },
            );
        }
        wheels(m, |x, y, z| at(s * x, y, z), radius, shoulder, paint, near);
    }
    if kind == 2 {
        let sign = |x, y: f32, z| at(x, roof_y + y, z - 0.35);
        for s in [-1., 1.] {
            m.quad(
                sign(-s * 0.27, -0.01, s * 0.12),
                sign(s * 0.27, -0.01, s * 0.12),
                sign(s * 0.21, 0.145, s * 0.07),
                sign(-s * 0.21, 0.145, s * 0.07),
                0xfff3da,
            );
            m.quad(
                sign(s * 0.27, -0.01, s * 0.12),
                sign(s * 0.27, -0.01, -s * 0.12),
                sign(s * 0.21, 0.145, -s * 0.07),
                sign(s * 0.21, 0.145, s * 0.07),
                TRIM,
            );
        }
        m.quad(
            sign(-0.21, 0.145, -0.07),
            sign(-0.21, 0.145, 0.07),
            sign(0.21, 0.145, 0.07),
            sign(0.21, 0.145, -0.07),
            0xfff3da,
        );
    }
}

fn wheels(
    m: &mut Mesh,
    at: impl Fn(f32, f32, f32) -> Vec3,
    r: f32,
    shoulder: f32,
    paint: u32,
    near: bool,
) {
    let gap = r + 0.043;
    if near {
        for (a, b) in [
            (-2.08, AXLES[0] - gap),
            (AXLES[0] + gap, AXLES[1] - gap),
            (AXLES[1] + gap, 2.08),
        ] {
            let bottom = |z: f32| at(0.866, 0.17, z.clamp(-2.02, 2.02));
            let trim = shade(paint, 0.45);
            m.tinted_quad(
                [bottom(b), bottom(a), at(0.933, 0.36, a), at(0.933, 0.36, b)],
                [TRIM, TRIM, trim, trim],
            );
            m.quad(
                at(0.933, 0.36, b),
                at(0.933, 0.36, a),
                at(0.94, shoulder, a),
                at(0.94, shoulder, b),
                paint,
            );
        }
    }
    for axle in AXLES {
        let n = if near { 12 } else { 8 };
        let angle = |i: i32| (std::f32::consts::TAU * i as f32 / n as f32).sin_cos();
        let ring = |x: f32, radius: f32, i| {
            let (sin, cos) = angle(i);
            at(x, r + radius * sin, axle + radius * cos)
        };
        let tire = |i| ring(if near { 0.921 } else { 0.94 }, r, i);
        for i in (1..n - 1).step_by(2) {
            m.quad(tire(0), tire(i + 2), tire(i + 1), tire(i), TIRE);
        }
        if near {
            for i in 0..n {
                m.quad(
                    tire(i),
                    tire(i + 1),
                    ring(0.7, r, i + 1),
                    ring(0.7, r, i),
                    TIRE,
                );
            }
            for i in 0..n / 2 {
                let arch = |k| at(0.933, 0.36 + gap * angle(k).0, axle + gap * angle(k).1);
                let top = |k| at(0.94, shoulder, axle + gap * angle(k).1);
                m.quad(arch(i), arch(i + 1), top(i + 1), top(i), paint);
            }
            m.quad(
                at(0.69, 0.17, axle + gap),
                at(0.69, 0.17, axle - gap),
                at(0.69, shoulder, axle - gap),
                at(0.69, shoulder, axle + gap),
                TRIM,
            );
            let rim = |k| ring(0.926, r * 0.65, k);
            for i in (1..n - 1).step_by(2) {
                m.quad(rim(0), rim(i + 2), rim(i + 1), rim(i), 0x50545a);
            }
            for i in (0..n).step_by(2) {
                m.quad(
                    ring(0.93, r * 0.63, i),
                    ring(0.93, r * 0.63, i + 1),
                    ring(0.93, r * 0.13, i + 2),
                    ring(0.93, r * 0.13, i),
                    0xb9bfc3,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_rear_plate_is_recessed_and_shadow_fades() {
        for seed in 0..5 {
            let mut mesh = Mesh::default();
            draw(&mut mesh, Vec3::ZERO, Vec3::Z, Vec3::Y, seed, 20.);
            let plate = if seed == 2 { 0xe8b344 } else { 0xe6e5da };
            let mut corners = 0;
            let mut shading = vec![];
            for v in &mesh.vertices {
                let [x, y, z] = v.position;
                if v.color == plate && z < 0. {
                    // Behind the bumper, but clear of the recess back wall.
                    assert!(z > -2.35 && z < -2.304 + (y - 0.411) * 0.1);
                    corners += 1;
                }
                if y == 0.013 && x > 0. && z > 0. {
                    shading.push((x, v.color));
                }
            }
            assert_eq!(corners, 4);
            shading.sort_by(|a, b| a.0.total_cmp(&b.0));
            assert!(shading.first().unwrap().1 < shading.last().unwrap().1);
        }
    }

    #[test]
    fn fleet_fits_traffic_envelope_at_both_lods() {
        for seed in 0..5 {
            for distance in [20., 120.] {
                let mut mesh = Mesh::default();
                draw(&mut mesh, Vec3::ZERO, Vec3::Z, Vec3::Y, seed, distance);
                let mut height: f32 = 0.;
                let mut contacts = [false; 4];
                for v in &mesh.vertices {
                    let [x, y, z] = v.position;
                    assert!(x.abs() <= 0.94 && z.abs() <= 2.36 && y >= 0.);
                    height = height.max(y);
                    if v.color == TIRE && y < 0.001 {
                        contacts[2 * usize::from(z > 0.) + usize::from(x > 0.)] = true;
                    }
                    match v.color {
                        c if c == LIT | 0xffebc7 => assert!(z > 2.),
                        c if c == LIT | 0xcd361f => assert!(z < -2.),
                        _ => (),
                    }
                }
                assert_eq!(contacts, [true; 4]);
                let target = [1.45, 1.75, 1.595, 1.75, 1.45][seed as usize];
                assert!((height - target).abs() < 0.001);
                let budget = if distance <= 65. { 500 } else { 180 };
                assert!(mesh.indices.len() <= budget * 3);
                assert!(
                    mesh.glazing.is_empty() && mesh.walkers.is_empty() && mesh.seated.is_empty()
                );
            }
        }
    }

    #[test]
    fn sloping_road_matches_instanced_transform() {
        let base = Vec3::new(6500., 15., 2230.);
        let forward = Vec3::new(1., 0.08, -0.6).normalize();
        let side = Vec3::Y.cross(forward).normalize();
        let up = forward.cross(side);
        let mut local = Mesh::default();
        let mut world = Mesh::default();
        draw(&mut local, Vec3::ZERO, Vec3::Z, Vec3::Y, 2, 20.);
        draw(&mut world, base, forward, up, 2, 20.);
        assert_eq!(world.indices, local.indices);
        for (a, b) in local.vertices.iter().zip(&world.vertices) {
            let [x, y, z] = a.position;
            let p = base + side * x + up * y + forward * z;
            assert!(p.distance(Vec3::from_array(b.position)) < 0.001);
            assert_eq!(a.color, b.color);
        }
    }
}

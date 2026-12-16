//! Window-only pass for mapped blocks between the full facade and skyline LODs.
use super::{LIT, Mesh, OFFICE_WINDOW, Vec3, WINDOW, distant_city, facades::Style, hash};

pub(super) fn draw(
    m: &mut Mesh,
    row: &[f32; 8],
    base: Vec3,
    axes: [Vec3; 2],
    h: f32,
    d: f32,
    observer: Vec3,
) {
    if d <= 305. || h < 22. || !distant_city::detailed(d, h) {
        return;
    }
    let [x, z, w, l, _, _, kind, floors] = *row;
    let [right, forward] = axes;
    let seed = hash(x as i32, z as i32);
    let style = Style::new(kind, w, l, h);
    let office = style == Style::Office;
    let storey = if floors > 0. {
        (h / floors).clamp(2.8, 4.2)
    } else if office {
        4.
    } else {
        3.
    };
    // Leave the lobby clear. Group storeys rather than allocating per room:
    // at most eight opaque quads on each of two visible faces.
    let rows = ((h - 4.) / storey.max(d * 0.005)).floor().clamp(1., 8.) as i32;
    let pitch = (h - 4.) / rows as f32;
    let pane = Vec3::Y * (pitch * if office { 0.56 } else { 0.41 }).min(4.);
    let glazing = if office { OFFICE_WINDOW } else { WINDOW } | LIT;
    for (normal, depth, span) in [(right, w, l), (forward, l, w)] {
        let facing = normal.dot(observer - base);
        if span < 9. || (facing.abs() - depth * 0.5) * span < d * d * 0.007 {
            continue;
        }
        let outward = normal * facing.signum();
        let coverage = match style {
            Style::Apartment if span < depth => 0.42,
            Style::Apartment => [0.72, 0.78, 0.84, 0.88][(seed & 3) as usize],
            Style::Office => 0.91,
            _ => 0.68,
        };
        let half = Vec3::Y.cross(outward) * (span * coverage * 0.5);
        let origin = base + outward * (depth * 0.5 + 0.08) - pane * 0.5;
        for i in 0..rows {
            let centre = origin + Vec3::Y * (3. + (i as f32 + 0.5) * pitch);
            let a = centre - half;
            let b = centre + half;
            let tint = [0x435766, 0x566c79, 0x69808b, 0x59666c][hash(seed as i32, i) as usize % 4];
            m.quad(a, b, b + pane, a + pane, tint | glazing);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn windows(h: f32, d: f32, direction: Vec3) -> Mesh {
        let mut mesh = Mesh::default();
        let base = Vec3::new(100., 17., 200.);
        draw(
            &mut mesh,
            &[100., 200., 40., 16., 0., h, 1., 0.],
            base,
            [Vec3::X, Vec3::Z],
            h,
            d,
            base + direction.normalize() * d,
        );
        mesh
    }

    #[test]
    fn stays_between_facade_and_skyline() {
        assert!(windows(21., 350., Vec3::X).vertices.is_empty());
        for (h, limit) in [(22., 490.), (24., 910.), (55., 1210.)] {
            assert!(windows(h, 305., Vec3::X).vertices.is_empty());
            for d in [306., limit] {
                let mesh = windows(h, d, Vec3::X);
                assert!((1..=8).contains(&(mesh.indices.len() / 6)));
                assert!(mesh.vertices.iter().all(|v| v.position[0] > 120.));
            }
            assert!(windows(h, limit + 1., Vec3::X).vertices.is_empty());
        }
    }

    #[test]
    fn offices_alone_take_office_glazing() {
        for (kind, glazing) in [(1., WINDOW | LIT), (2., OFFICE_WINDOW | LIT)] {
            let mut mesh = Mesh::default();
            let base = Vec3::new(100., 17., 200.);
            let row = [100., 200., 40., 16., 0., 80., kind, 0.];
            draw(
                &mut mesh,
                &row,
                base,
                [Vec3::X, Vec3::Z],
                80.,
                800.,
                base + (Vec3::Z - Vec3::X).normalize() * 800.,
            );
            assert!(!mesh.vertices.is_empty());
            assert!(mesh.vertices.iter().all(|v| v.color >> 24 == glazing >> 24));
        }
    }

    #[test]
    fn only_two_facing_banks_within_the_wall_envelope() {
        let mesh = windows(80., 800., Vec3::Z - Vec3::X);
        assert_eq!(mesh.indices.len(), 16 * 6);
        assert!(mesh.glazing.is_empty());
        for v in mesh.vertices {
            let [x, y, z] = v.position;
            assert!(
                (x < 80. && (192. ..208.).contains(&z)) || (z > 208. && (80. ..120.).contains(&x))
            );
            assert!(y > 20. && y < 96.);
            assert_eq!(v.color >> 24, (WINDOW | LIT) >> 24);
        }
    }
}

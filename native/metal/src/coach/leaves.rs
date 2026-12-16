//! Closed-space geometry shared by all cars. Keep both faces, stickers and
//! glazing in the same range; only the jambs and sills belong to the body.
use super::{
    Mesh, Model, Plane, SIDES, Vec3, door_centres, door_trim, family, gtx_doors, livery, model,
    shell_scale, side_glass, surround, v, vestibule,
};
use crate::mesh::Vertex;
use std::ops::Range;

pub(crate) struct Leaf {
    vertices: Range<usize>,
    side: f32,
    z: f32,
    direction: f32,
    plug: bool,
}

fn paired(m: &mut Mesh, code: &str, f: &Model, side: f32, z: f32, t: f32) {
    let centre = z - side * t * 0.325;
    let door = Plane::new(v(side * 1.531, 0., centre), -side * Vec3::Z, Vec3::Y);
    let (ww, wh, wy) = livery::window(code);
    surround(
        m,
        door,
        0.,
        wy,
        ww,
        wh,
        0.,
        [-0.325, 0.325, 1.125, 3.20],
        livery::finish(code, f),
    );
    door.rect(m, t * 0.296, 2.186, 0.006, 0.021, 1.922, 0x757f81);
    door.rect(m, 0., 1.224, 0.006, 0.625, 0.036, 0x8a8c8a);
    if code.starts_with("K1") {
        super::korail_312::leaf(m, door, t);
    } else if matches!(code, "Kc" | "Kf" | "Kh") {
        super::korail_regional::leaf(m, door, t, z, code);
    } else if matches!(code, "Kd" | "Ki") {
        super::korail_bundang::leaf(m, door, t, z, code);
    } else {
        livery::belt(m, door, code, f, 0., 0.63, t);
    }
    side_glass(m, door, 0., wy, ww, wh);
    let trim = Plane::new(v(side * 1.518, 0., z), -side * Vec3::Z, Vec3::Y);
    door_trim::leaf_trim(m, trim, code, t);
    let inner = Plane::new(v(side * 1.478, 0., centre), side * Vec3::Z, Vec3::Y);
    let start = m.vertices.len();
    vestibule::door_panel(m, inner, code);
    m.interior_from(start);
}

pub(crate) fn build(code: &str, color: u32) -> (Mesh, Vec<Leaf>) {
    let code = family(code);
    let f = model(code, color);
    let mut m = Mesh::default();
    let mut leaves = Vec::new();
    for side in SIDES {
        for &z in door_centres(code) {
            let plug = code == "Ko";
            let directions = if plug {
                &[if z > 0. { -1. } else { 1. }][..]
            } else {
                &SIDES
            };
            for &direction in directions {
                let start = m.vertices.len();
                if plug {
                    let outer = Plane::new(v(side * 1.56, 0., z), -side * Vec3::Z, Vec3::Y);
                    let inner = Plane::new(v(side * 1.48, 0., z), side * Vec3::Z, Vec3::Y);
                    gtx_doors::plug(&mut m, outer, inner);
                } else {
                    paired(&mut m, code, &f, side, z, -side * direction);
                }
                leaves.push(Leaf {
                    vertices: start..m.vertices.len(),
                    side,
                    z,
                    direction,
                    plug,
                });
            }
        }
    }
    m.scale_from(0, shell_scale(code));
    (m, leaves)
}

impl Leaf {
    pub(crate) fn pose(&self, closed: &[Vertex], output: &mut [Vertex], signed_opening: f32) {
        let amount = (self.side * signed_opening).clamp(0., 1.);
        let smooth = |x: f32| {
            let t = x.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let lift = self.side * 0.082 * smooth(amount / 0.17);
        let slide = self.direction * 1.339 * smooth((amount - 0.17) / 0.83);
        for i in self.vertices.clone() {
            let [x, y, z] = closed[i].position;
            output[i].position = if amount == 0. {
                [x, y, z]
            } else if self.plug {
                [x + lift, y, z + slide]
            } else {
                // Clip into the pocket, not across the adjacent fixed window.
                let distance = ((z - self.z) * self.direction + 0.65 * amount).min(0.65);
                [x, y, self.z + self.direction * distance]
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paired_leaves_clear_the_aperture_without_crossing_fixed_windows() {
        for code in ["K2", "K5M", "KjD", "KeX", "Kl"] {
            let (mesh, parts) = build(code, 0);
            let mut output = mesh.vertices.clone();
            for fraction in [-0.5, -1., 0., 0.5, 1., 0.] {
                for part in &parts {
                    part.pose(&mesh.vertices, &mut output, fraction);
                    let mut nearest = f32::INFINITY;
                    for i in part.vertices.clone() {
                        let point = output[i].position;
                        if part.side * fraction <= 0. {
                            assert_eq!(point, mesh.vertices[i].position);
                        }
                        let offset = (point[2] - part.z) * part.direction;
                        assert!(offset <= 0.65001, "{code} {offset}");
                        nearest = nearest.min(offset);
                    }
                    assert!((nearest - 0.65 * (fraction * part.side).max(0.)).abs() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn gtx_single_leaf_clears_skin_before_sliding() {
        let (mesh, parts) = build("KoS", 0);
        assert_eq!(parts.len(), 6);
        let mut output = mesh.vertices.clone();
        for part in parts {
            for fraction in [0.17, 1.] {
                part.pose(&mesh.vertices, &mut output, part.side * fraction);
                for i in part.vertices.clone() {
                    let [x, _, z] = output[i].position;
                    let [x0, _, z0] = mesh.vertices[i].position;
                    assert!((x - x0 - part.side * 0.082).abs() < 1e-5);
                    if fraction == 1. {
                        assert!((z - part.z).abs() > 0.65);
                    } else {
                        assert_eq!(z, z0);
                    }
                }
            }
        }
    }
}

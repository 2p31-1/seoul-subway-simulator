use bytemuck::{Pod, Zeroable};
use glam::Vec3;

pub const GLASS: u32 = 0x43000000;
pub const PLATFORM_GLASS: u32 = 77 << 24;
pub const TRAIN_GLASS: u32 = 79 << 24;
pub const INTERIOR: u32 = 80 << 24;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Vertex {
    pub(crate) position: [f32; 3],
    normal: [f32; 3],
    pub(crate) color: u32,
}

#[derive(Default)]
pub struct Mesh {
    pub(crate) vertices: Vec<Vertex>,
    pub(crate) indices: Vec<u32>,
    pub(crate) glazing: Vec<u32>,
    pub(crate) seated: Vec<(usize, glam::Mat4)>,
    pub(crate) walkers: Vec<crate::scenery::street_walkers::Walker>,
    pub(crate) lanes: Vec<crate::scenery::road_traffic::Lane>,
}

impl Mesh {
    pub fn interior_from(&mut self, start: usize) {
        for v in &mut self.vertices[start..] {
            debug_assert!(v.color >> 24 <= 3);
            v.color |= INTERIOR;
        }
    }
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: u32) {
        self.tinted_quad([a, b, c, d], [color; 4])
    }

    pub(crate) fn tinted_quad(&mut self, points: [Vec3; 4], colors: [u32; 4]) {
        let [a, b, c, _] = points;
        let normal = (b - a).cross(c - a).normalize_or(Vec3::Y).to_array();
        let i = self.vertices.len() as u32;
        self.vertices
            .extend(points.into_iter().zip(colors).map(|(p, color)| Vertex {
                position: p.to_array(),
                normal,
                color,
            }));
        let indices = if matches!(colors[0] & 0xff000000, GLASS | PLATFORM_GLASS | TRAIN_GLASS) {
            &mut self.glazing
        } else {
            &mut self.indices
        };
        indices.extend_from_slice(&[i, i + 1, i + 2, i, i + 2, i + 3]);
    }

    pub fn cuboid(
        &mut self,
        center: Vec3,
        right: Vec3,
        up: Vec3,
        forward: Vec3,
        size: Vec3,
        color: u32,
    ) {
        let x = right * (size.x * 0.5);
        let y = up * (size.y * 0.5);
        let z = forward * (size.z * 0.5);
        for (n, u, v) in [(x, y, z), (y, z, x), (z, x, y)] {
            for sign in [-1., 1.] {
                let p = center + n * sign;
                let u = u * sign;
                self.quad(p - u - v, p + u - v, p + u + v, p - u + v, color);
            }
        }
    }
    pub fn scale_from(&mut self, start: usize, scale: Vec3) {
        for v in &mut self.vertices[start..] {
            v.position = (Vec3::from_array(v.position) * scale).to_array();
            v.normal = (Vec3::from_array(v.normal) / scale)
                .normalize_or(Vec3::Y)
                .to_array();
        }
    }
    pub fn box_at(&mut self, center: Vec3, size: Vec3, color: u32) {
        self.cuboid(center, Vec3::X, Vec3::Y, Vec3::NEG_Z, size, color);
    }
    pub fn beam(&mut self, a: Vec3, b: Vec3, width: f32, height: f32, color: u32) {
        let length = a.distance(b);
        if length < 0.0001 {
            return;
        }
        let f = (b - a) / length;
        let r = f.cross(Vec3::Y).normalize_or(Vec3::X);
        self.cuboid(
            (a + b) * 0.5,
            r,
            r.cross(f),
            f,
            Vec3::new(width, height, length),
            color,
        );
    }
}

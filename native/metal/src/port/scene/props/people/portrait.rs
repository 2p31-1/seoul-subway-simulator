//! Visible skin for clothed adults on the 23-bone rider rig.
//! See scripts/people/PORTRAITS.md for the file format, licence and fit checks.
use crate::geom::{Extra, ExtraData, Geometry, Has, Vertex};

const HEAD: u8 = 1;
const HANDS: u8 = 2;
const FOREARMS: u8 = 3;
const HAIR: u8 = 4;
const VERTEX_BYTES: usize = 18;
const SKIN: u8 = 1;
const OUTER: u8 = 3;

/// A young woman and a middle-aged man. Keep the original face on all other slots.
const FACES: [&[u8]; 2] = [include_bytes!("portraits/head-a01.bin"), include_bytes!("portraits/head-a07.bin")];

/// Use a long sleeve ending at the wrist, or a rolled one ending below the elbow.
#[derive(Clone, Copy)]
pub enum Cuff {
    Wrist,
    BelowElbow,
}

struct Skin {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    bones: Vec<f32>,
    weights: Vec<f32>,
    has_uv: bool,
}

fn small(bytes: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([bytes[i], bytes[i + 1]])
}

impl Skin {
    fn decode(bytes: &[u8], kind: u8) -> Option<Self> {
        if bytes.len() < 9 || &bytes[..4] != b"CCP1" || bytes[4] != kind {
            return None;
        }
        let n = small(bytes, 5) as usize;
        let triangles = small(bytes, 7) as usize;
        let end = 9 + n * VERTEX_BYTES;
        if !(500..13000).contains(&n) || !(900..25000).contains(&triangles) || bytes.len() != end + triangles * 6 {
            return None;
        }
        let mut mesh = Skin {
            vertices: Vec::with_capacity(n),
            indices: Vec::with_capacity(triangles * 3),
            bones: Vec::with_capacity(n * 4),
            weights: Vec::with_capacity(n * 3),
            has_uv: true,
        };
        for v in bytes[9..end].chunks_exact(VERTEX_BYTES) {
            let position = [0, 2, 4].map(|i| f32::from(small(v, i) as i16) * 0.0001);
            let [x, y, z] = position;
            let zone = v[17];
            let joints = match kind {
                HEAD if zone <= SKIN && x.abs() < 0.113 && (1.37..1.76).contains(&y) && z.abs() < 0.175 => 2..=4,
                HAIR if zone == 2 && x.abs() < 0.125 && (1.41..1.76).contains(&y) && z.abs() < 0.154 => 4..=4,
                HANDS | FOREARMS
                    if zone == SKIN
                        && (0.15..0.40).contains(&x.abs())
                        && (0.58..1.09).contains(&y)
                        && z.abs() < 0.13 =>
                {
                    if x > 0. {
                        7..=9
                    } else {
                        12..=14
                    }
                }
                _ => return None,
            };
            let normal = [6, 7, 8].map(|i| f32::from(v[i] as i8) / 127.);
            let n2 = normal.iter().map(|c| c * c).sum::<f32>();
            if !(0.98..=1.02).contains(&n2) {
                return None;
            }
            let shares = [v[15], v[16], 255u8.checked_sub(v[15])?.checked_sub(v[16])?];
            for (&joint, share) in v[12..15].iter().zip(shares) {
                if joint >= 23 || share != 0 && !joints.contains(&joint) {
                    return None;
                }
            }
            mesh.bones.extend([v[12], v[13], v[14], zone].map(f32::from));
            mesh.weights.extend(shares.map(|w| f32::from(w) / 255.));
            mesh.vertices.push(Vertex {
                position,
                normal: normal.map(|c| c / n2.sqrt()),
                color: [9, 10, 11].map(|i| f32::from(v[i]) / 192.),
                // Projected coordinates for optional procedural colour layers.
                uv: if matches!(kind, HEAD | HAIR) {
                    [(0.5 + x / 0.25).clamp(0., 1.), ((y - 1.37) / 0.39).clamp(0., 1.)]
                } else {
                    [(0.5 + z / 0.26).clamp(0., 1.), ((y - 0.58) / 0.51).clamp(0., 1.)]
                },
            });
        }
        for tri in bytes[end..].chunks_exact(6) {
            let [a, b, c] = [0, 2, 4].map(|i| u32::from(small(tri, i)));
            if a.max(b).max(c) >= n as u32 || a == b || b == c || c == a {
                return None;
            }
            mesh.indices.extend([a, b, c]);
        }
        Some(mesh)
    }

    // Replace only the original forearm and hand skin. Every triangle of the
    // garment, jewellery and collar must survive the operation unchanged.
    fn keep_clothes(&mut self, top: &Geometry) -> Option<()> {
        let [joints, shares] = top.extra.as_slice() else { return None };
        if joints.name != "riderBones" || joints.size != 4 || shares.name != "riderWeights" || shares.size != 3 {
            return None;
        }
        let (ExtraData::F32(bones), ExtraData::F32(weights)) = (&joints.data, &shares.data) else { return None };
        let n = top.vertices.len();
        if n == 0
            || bones.len() != n * 4
            || weights.len() != n * 3
            || !top.morphs.is_empty()
            || top.indices.len() % 3 != 0
        {
            return None;
        }
        self.has_uv = top.has.uv;
        let mut remap = vec![None; n];
        let mut hands = [false; 2];
        let mut has_clothing = false;
        for (i, v) in top.vertices.iter().enumerate() {
            let [x, y, _] = v.position;
            let zone = bones[4 * i + 3];
            if zone == f32::from(SKIN) && x.abs() > 0.15 && y < 1.10 {
                if y < 0.84 {
                    hands[usize::from(x < 0.)] = true;
                }
                continue;
            }
            has_clothing |= zone == f32::from(OUTER);
            remap[i] = Some(self.vertices.len() as u32);
            self.vertices.push(*v);
            self.bones.extend_from_slice(&bones[4 * i..4 * i + 4]);
            self.weights.extend_from_slice(&weights[3 * i..3 * i + 3]);
        }
        if !has_clothing || hands != [true, true] {
            return None;
        }
        let before = self.indices.len();
        for tri in top.indices.chunks_exact(3) {
            match [*remap.get(tri[0] as usize)?, *remap.get(tri[1] as usize)?, *remap.get(tri[2] as usize)?] {
                [Some(a), Some(b), Some(c)] => self.indices.extend([a, b, c]),
                [None, None, None] => {}
                _ => return None,
            }
        }
        (self.indices.len() > before).then_some(())
    }

    fn build(self) -> Geometry {
        Geometry {
            vertices: self.vertices,
            indices: self.indices,
            has: Has { color: true, normal: true, uv: self.has_uv },
            extra: vec![Extra::f32("riderBones", 4, self.bones), Extra::f32("riderWeights", 3, self.weights)],
            ..Geometry::default()
        }
        .bound()
    }
}

/// Build a near-level face and neck. Call before deriving more distant meshes.
pub fn face(slot: usize) -> Option<Geometry> {
    let source = match slot {
        1 => FACES[0],
        3 => FACES[1],
        _ => return None,
    };
    Skin::decode(source, HEAD).map(Skin::build)
}

/// Companion hair for review of either adult face, independently swappable.
/// This takes a face slot. Hair is still a separate piece using the Hair zone.
pub fn haircut(face_slot: usize) -> Option<Geometry> {
    let source: &[u8] = match face_slot {
        1 => include_bytes!("portraits/hair-a01.bin"),
        3 => include_bytes!("portraits/hair-a07.bin"),
        _ => return None,
    };
    Skin::decode(source, HAIR).map(Skin::build)
}

/// Both hands of a shape with their wrists, without any clothes.
pub fn hands(shape: usize) -> Option<Geometry> {
    let source: &[u8] = match shape {
        0 => include_bytes!("portraits/hands-a01.bin"),
        1 => include_bytes!("portraits/hands-a07.bin"),
        _ => return None,
    };
    Skin::decode(source, HANDS).map(Skin::build)
}

/// Supply either of two palm shapes. An unsupported clothing layout, mixed skin
/// triangles or a bad asset keeps the complete original shirt and both hands.
pub fn with_hands(top: Geometry, cuff: Cuff, shape: usize) -> Geometry {
    let (kind, data): (u8, &[u8]) = match (cuff, shape) {
        (Cuff::Wrist, 0) => (HANDS, include_bytes!("portraits/hands-a01.bin")),
        (Cuff::Wrist, 1) => (HANDS, include_bytes!("portraits/hands-a07.bin")),
        (Cuff::BelowElbow, 0) => (FOREARMS, include_bytes!("portraits/forearms-a01.bin")),
        (Cuff::BelowElbow, 1) => (FOREARMS, include_bytes!("portraits/forearms-a07.bin")),
        _ => return top,
    };
    let Some(mut skin) = Skin::decode(data, kind) else { return top };
    if skin.keep_clothes(&top).is_some() { skin.build() } else { top }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portraits_have_a_neck_skin_and_fixed_eye_details() {
        for i in [1, 3] {
            let g = face(i).unwrap();
            assert!(g.has.uv);
            let hair = haircut(i).unwrap();
            assert!(hair.has.uv);
            assert!(hair.vertices.iter().any(|v| v.position[1] > 1.70));
            let ExtraData::F32(data) = &g.extra[0].data else { panic!() };
            assert!(data.chunks_exact(4).any(|v| v[3] == 0.));
            assert!(data.chunks_exact(4).any(|v| v[3] == 1.));
            assert!(g.vertices.iter().any(|v| v.position[1] < 1.42));
            assert!(g.vertices.iter().any(|v| v.position[1] > 1.66));
        }
        assert!(face(0).is_none());
        assert!(Skin::decode(&FACES[0][..18], HEAD).is_none());
        assert!(Skin::decode(FACES[0], HANDS).is_none());
    }

    #[test]
    fn hands_replace_skin_only_on_a_complete_top() {
        for cuff in [Cuff::Wrist, Cuff::BelowElbow] {
            for shape in 0..2 {
                let g = Geometry { morphs: vec![vec![[0.; 3]]], ..Geometry::default() };
                assert_eq!(with_hands(g.clone(), cuff, shape), g);
                let mut data = Vec::new();
                let mut vertices = Vec::new();
                let mut weights = Vec::new();
                // Two hand triangles and an independent fabric triangle.
                for (x, y, bone, zone) in [(0.27, 0.8, 8., 1.), (-0.27, 0.8, 13., 1.), (0., 1.3, 2., 3.)] {
                    for position in [[x, y, 0.], [x, y, 0.01], [x + 0.01, y, 0.]] {
                        vertices.push(Vertex { position, ..Vertex::default() });
                        data.extend([bone, 0., 0., zone]);
                        weights.extend([1., 0., 0.]);
                    }
                }
                let mut top = Geometry {
                    vertices,
                    indices: (0..9).collect(),
                    extra: vec![Extra::f32("riderBones", 4, data), Extra::f32("riderWeights", 3, weights)],
                    ..Geometry::default()
                };
                let result = with_hands(top.clone(), cuff, shape);
                assert!(result.vertices.len() > 500);
                assert_eq!(&result.vertices[result.vertices.len() - 3..], &top.vertices[6..]);
                top.indices[6] = 0;
                assert_eq!(with_hands(top.clone(), cuff, shape), top);
            }
        }
    }
}

//! Optional fitted garments for the 23-joint rider. This module is independent
//! of the older stand/sit morphs. See scripts/people/README.md for provenance.
//! Apply only to a complete wardrobe piece at its closest level of detail.
use crate::geom::{Extra, ExtraData, Geometry, Has, Vertex};

const SKIN: u8 = 1;
const HAIR: u8 = 2;
const OUTER: u8 = 3;
const BOTTOM: u8 = 5;
const SHOES: u8 = 6;
const VERTEX_BYTES: usize = 15;
const TRIANGLE_BYTES: usize = 6;

pub enum Item<'a> {
    Bob(&'a [u8]),
    Knit(&'a [u8]),
    Slacks { trousers: &'a [u8], boots: &'a [u8] },
}

pub const BOB: Item<'static> = Item::Bob(include_bytes!("fitted/bob.bin"));
pub const KNIT: Item<'static> = Item::Knit(include_bytes!("fitted/knit.bin"));
pub const SLACKS: Item<'static> =
    Item::Slacks { trousers: include_bytes!("fitted/wool.bin"), boots: include_bytes!("fitted/boots.bin") };

#[derive(Default)]
struct Mesh {
    points: Vec<Vertex>,
    triangles: Vec<u32>,
    bones: Vec<f32>,
    weights: Vec<f32>,
}

fn u16_at(bytes: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([bytes[i], bytes[i + 1]])
}

impl Mesh {
    fn add(&mut self, bytes: &[u8], zone: u8) -> Option<()> {
        if bytes.len() < 9 || &bytes[..4] != b"CCG1" || bytes[4] != zone {
            return None;
        }
        let count = u16_at(bytes, 5) as usize;
        let faces = u16_at(bytes, 7) as usize;
        if !(100..=5000).contains(&count) || !(100..=10000).contains(&faces) {
            return None;
        }
        let end = 9 + count * VERTEX_BYTES;
        if bytes.len() != end + faces * TRIANGLE_BYTES {
            return None;
        }
        let offset = self.points.len() as u32;
        for v in bytes[9..end].chunks_exact(VERTEX_BYTES) {
            let position = [0, 2, 4].map(|i| f32::from(u16_at(v, i) as i16) * 0.0001);
            let [x, y, z] = position;
            if x.abs() > 0.39 || !(0.0..=1.76).contains(&y) || z.abs() > 0.27 {
                return None;
            }
            let normal = [6, 7, 8].map(|i| f32::from(v[i] as i8) / 127.);
            let n2 = normal.iter().map(|c| c * c).sum::<f32>();
            if !(0.98..=1.02).contains(&n2) || v[10..13].iter().any(|&i| i >= 23) {
                return None;
            }
            let third = 255u8.checked_sub(v[13])?.checked_sub(v[14])?;
            self.bones.extend([v[10], v[11], v[12], zone].map(f32::from));
            self.weights.extend([v[13], v[14], third].map(|w| f32::from(w) / 255.));
            let light = f32::from(v[9]) / 200.;
            self.points.push(Vertex {
                position,
                normal: normal.map(|c| c / n2.sqrt()),
                color: [light; 3],
                ..Vertex::default()
            });
        }
        for triangle in bytes[end..].chunks_exact(TRIANGLE_BYTES) {
            let indices = [0, 2, 4].map(|i| u16_at(triangle, i) as u32);
            if indices.iter().any(|&i| i >= count as u32) {
                return None;
            }
            self.triangles.extend(indices.map(|i| i + offset));
        }
        Some(())
    }

    // The outfit's hand mesh includes wrists inside the cuffs. Keep it with
    // its original skinning, colour and winding rather than replacing fingers.
    fn hands(&mut self, original: &Geometry, bones: &[f32], weights: &[f32]) -> Option<()> {
        let mut remap = vec![None; original.vertices.len()];
        let mut hand = [false; 2];
        for (i, v) in original.vertices.iter().enumerate() {
            if bones[4 * i + 3] != SKIN as f32 {
                continue;
            }
            let [x, y, _] = v.position;
            if y < 0.84 && x.abs() > 0.2 {
                hand[usize::from(x < 0.)] = true;
            }
            remap[i] = Some(self.points.len() as u32);
            self.points.push(*v);
            self.bones.extend_from_slice(&bones[4 * i..4 * i + 4]);
            self.weights.extend_from_slice(&weights[3 * i..3 * i + 3]);
        }
        if hand != [true, true] {
            return None;
        }
        let old = self.triangles.len();
        for tri in original.indices.chunks_exact(3) {
            match [*remap.get(tri[0] as usize)?, *remap.get(tri[1] as usize)?, *remap.get(tri[2] as usize)?] {
                [Some(a), Some(b), Some(c)] => self.triangles.extend([a, b, c]),
                [None, None, None] => {}
                _ => return None,
            }
        }
        (self.triangles.len() > old).then_some(())
    }

    fn build(self) -> Geometry {
        Geometry {
            vertices: self.points,
            indices: self.triangles,
            has: Has { color: true, normal: true, uv: false },
            extra: vec![Extra::f32("riderBones", 4, self.bones), Extra::f32("riderWeights", 3, self.weights)],
            ..Geometry::default()
        }
        .bound()
    }
}

fn fitted(original: &Geometry, item: Item<'_>) -> Option<Geometry> {
    let [joints, shares] = original.extra.as_slice() else { return None };
    if joints.name != "riderBones" || joints.size != 4 || shares.name != "riderWeights" || shares.size != 3 {
        return None;
    }
    let (ExtraData::F32(bones), ExtraData::F32(weights)) = (&joints.data, &shares.data) else { return None };
    let n = original.vertices.len();
    if n == 0 || bones.len() != n * 4 || weights.len() != n * 3 || !original.morphs.is_empty() {
        return None;
    }
    let has = |zone| bones.chunks_exact(4).any(|b| b[3] == f32::from(zone));
    let mut mesh = Mesh::default();
    match item {
        Item::Bob(data) if has(HAIR) && !has(SKIN) => mesh.add(data, HAIR)?,
        Item::Knit(data) if has(OUTER) && has(SKIN) => {
            mesh.add(data, OUTER)?;
            mesh.hands(original, bones, weights)?;
        }
        Item::Slacks { trousers, boots } if has(BOTTOM) && has(SHOES) => {
            mesh.add(trousers, BOTTOM)?;
            mesh.add(boots, SHOES)?;
        }
        _ => return None,
    }
    Some(mesh.build())
}

/// A garment by itself, with nothing of the piece it takes the place of.
pub fn garment(item: Item<'_>) -> Option<Geometry> {
    let mut mesh = Mesh::default();
    match item {
        Item::Bob(data) => mesh.add(data, HAIR)?,
        Item::Knit(data) => mesh.add(data, OUTER)?,
        Item::Slacks { trousers, boots } => {
            mesh.add(trousers, BOTTOM)?;
            mesh.add(boots, SHOES)?;
        }
    }
    Some(mesh.build())
}

/// The caller supplies a full existing piece. A missing cuff, boot, attribute
/// or incompatible shader layout leaves the original piece intact.
pub fn fit(original: Geometry, item: Item<'_>) -> Geometry {
    fitted(&original, item).unwrap_or(original)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_four_pieces_use_the_23_joint_layout() {
        let mut assembled = Mesh::default();
        for (data, zone) in [
            (include_bytes!("fitted/bob.bin").as_slice(), HAIR),
            (include_bytes!("fitted/knit.bin").as_slice(), OUTER),
            (include_bytes!("fitted/wool.bin").as_slice(), BOTTOM),
            (include_bytes!("fitted/boots.bin").as_slice(), SHOES),
        ] {
            let before = assembled.points.len();
            let first = assembled.triangles.len();
            assembled.add(data, zone).expect("invalid garment");
            assert!(
                assembled.triangles[first..]
                    .iter()
                    .all(|&ix| (before..assembled.points.len()).contains(&(ix as usize)))
            );
            for (joints, weights) in
                assembled.bones[4 * before..].chunks_exact(4).zip(assembled.weights[3 * before..].chunks_exact(3))
            {
                assert_eq!(joints[3], f32::from(zone));
                assert!(joints[..3].iter().all(|&v| (0.0..23.).contains(&v)));
                assert!((weights.iter().sum::<f32>() - 1.).abs() < 1e-6);
            }
        }
        assert_eq!(assembled.points.len(), 7117);
        assert_eq!(assembled.triangles.len(), 13865 * 3);
    }

    #[test]
    fn unrelated_or_incomplete_data_stays_out_of_the_wardrobe() {
        for item in [Item::Bob(&[]), Item::Knit(b"CCG1"), Item::Slacks { trousers: b"CCG1", boots: &[] }] {
            let original = Geometry { morphs: vec![vec![[0.; 3]]], ..Geometry::default() };
            assert_eq!(fit(original.clone(), item), original);
        }
        let mut data = b"CCG1\x02\x64\x00\x64\x00".to_vec();
        assert!(Mesh::default().add(&data, HAIR).is_none());
        data.resize(9 + 100 * (VERTEX_BYTES + TRIANGLE_BYTES), 0);
        // A complete buffer with the wrong colour zone must not overwrite skin.
        assert!(Mesh::default().add(&data, OUTER).is_none());
        // A null normal cannot be normalised.
        assert!(Mesh::default().add(&data, HAIR).is_none());
        data[9 + 6] = 127;
        data[9 + 10] = 23;
        assert!(Mesh::default().add(&data, HAIR).is_none());
        data[9 + 10] = 4;
        data[9 + 13] = 130;
        data[9 + 14] = 130;
        assert!(Mesh::default().add(&data, HAIR).is_none());
    }
}

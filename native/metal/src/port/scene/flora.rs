//! `native/flora`가 구워 둔 나무와 풀. 앱에서는 기르지 않고 처음 쓰일 때 한 번 푼다.
//! 자료의 모양은 `native/flora/src/bake.rs`에 적혀 있다. 단위는 m이고 밑동이 원점이다.
use super::geometry::Batch;
use crate::geom::{Geometry, Has, Matrix4, Vector3, Vertex, v3};
use crate::material::{Mat, Material, mat};
use crate::texture::Texture;
use std::collections::HashMap;
use std::io::Read;
use std::sync::{Arc, OnceLock};

/// 실내 화단 식물의 잎과 꽃.
const HERBS: &str = "Flora herbs";

pub struct Plant {
    pub shape: Arc<Geometry>,
    /// 원점에서 꼭대기까지의 높이.
    pub tall: f64,
}

struct Bytes<'a>(&'a [u8]);
impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        a
    }
    fn whole(&mut self) -> usize {
        u32::from_le_bytes(self.take(4).try_into().unwrap()) as usize
    }
    fn three(&mut self) -> [f32; 3] {
        [0; 3].map(|_| f32::from_le_bytes(self.take(4).try_into().unwrap()))
    }
}
fn short(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}
/// 색은 반으로 줄여 sRGB로 적혀 있다.
fn linear(v: u8) -> f32 {
    let v = f32::from(v) / 255.;
    2. * if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

/// `이름-번호`에서 번호를 뗀 이름마다 모형들.
type Library = HashMap<String, Vec<Plant>>;
fn unpack(packed: &[u8]) -> Library {
    let mut data = vec![];
    flate2::read::ZlibDecoder::new(packed).read_to_end(&mut data).expect("구운 식물 자료");
    let mut bytes = Bytes(&data);
    assert_eq!(bytes.take(4), b"FLR1");
    let mut out = Library::new();
    for _ in 0..bytes.whole() {
        let n = usize::from(bytes.take(1)[0]);
        let name = std::str::from_utf8(bytes.take(n)).unwrap();
        let (corners, indices) = (bytes.whole(), bytes.whole());
        let (low, size) = (bytes.three(), bytes.three());
        let vertices = bytes
            .take(corners * 16)
            .chunks_exact(16)
            .map(|c| Vertex {
                position: [0, 1, 2].map(|k| low[k] + size[k] * f32::from(short(c, k * 2)) / 65535.),
                uv: [6, 8].map(|k| f32::from(short(c, k)) / 65535.),
                normal: [10, 11, 12].map(|k| f32::from(c[k] as i8) / 127.),
                color: [13, 14, 15].map(|k| linear(c[k])),
            })
            .collect();
        let indices = bytes.take(indices * 2).chunks_exact(2).map(|c| u32::from(short(c, 0))).collect();
        let shape = Geometry { vertices, indices, has: Has { normal: true, uv: true, color: true }, ..Geometry::default() }.bound();
        let family = name.rsplit_once('-').map_or(name, |n| n.0);
        out.entry(family.into()).or_default().push(Plant { shape: Arc::new(shape), tall: f64::from(low[1] + size[1]) });
    }
    out
}

/// 화단 식물 한 가지의 개체들.
pub fn herbs(name: &str) -> &'static [Plant] {
    static ALL: OnceLock<Library> = OnceLock::new();
    &ALL.get_or_init(|| unpack(include_bytes!("../data/flora-herbs.bin")))[name]
}
pub fn herb_material(b: &Batch) -> Mat {
    let key = mat(HERBS);
    if !b.kit.has(key) {
        let mut map = Texture::file("art/flora-herbs.png");
        (map.srgb, map.flip_y, map.anisotropy) = (true, false, 4.);
        b.kit.set(HERBS, Material { map: Some(Arc::new(map)), vertex_colors: true, alpha_test: 0.4, roughness: 0.5, ..Material::standard() });
    }
    key
}
/// 화단 식물 한 포기. `h`는 키(m), `turn`은 위에서 본 방향, `light`는 밝기다.
pub fn herb(b: &Batch, name: &str, at: Vector3, h: f64, turn: f64, seed: usize, light: f64) {
    let kinds = herbs(name);
    let one = &kinds[seed % kinds.len()];
    let k = h / one.tall;
    let mut m = Matrix4::new();
    m.make_rotation_y(turn);
    m.scale(v3(k, k, k));
    m.set_position(at.x, at.y, at.z);
    b.add(&one.shape, herb_material(b), &m, [light; 3]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baked_herbs_are_whole() {
        for (name, tall) in [("anthurium", 0.6), ("lime", 0.4), ("rhapis", 1.5), ("norfolk", 2.), ("fig", 2.3), ("vine", 1.3)] {
            let kinds = herbs(name);
            assert!(kinds.len() >= 3, "{name}");
            for p in kinds {
                assert!((p.tall / tall - 1.).abs() < 0.25, "{name}: {}", p.tall);
                assert!(p.shape.indices.len() % 3 == 0 && p.shape.indices.iter().all(|i| (*i as usize) < p.shape.vertices.len()));
                // 흙 밑으로 깊이 내려가는 잎이 없다.
                assert!(p.shape.vertices.iter().all(|v| v.position[1] > -0.12), "{name}");
                assert!(p.shape.vertices.iter().all(|v| (0.9..1.1).contains(&v.normal.iter().map(|n| n * n).sum::<f32>())), "{name}");
            }
        }
    }
}

//! `native/flora`가 구워 둔 나무와 풀. 앱에서는 기르지 않고 처음 쓰일 때 한 번 푼다.
//! 자료의 모양은 `native/flora/src/bake.rs`에 적혀 있다. 단위는 m이고 밑동이 원점이다.
use super::geometry::Batch;
use super::props::trees_kr::Species;
use crate::geom::{Color, Geometry, Has, Matrix4, Vector3, Vertex, rgb, v3};
use crate::material::{Mat, Material, mat};
use crate::texture::Texture;
use std::collections::HashMap;
use std::io::Read;
use std::sync::{Arc, OnceLock};

/// 실내 화단 식물의 잎과 꽃.
const HERBS: &str = "Flora herbs";

/// 밝기만 바꾸는 색.
pub fn grey(v: f64) -> Color {
    rgb(v, v, v)
}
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

/// 적힌 차례대로의 이름과 모형.
pub fn unpack(packed: &[u8]) -> Vec<(String, Plant)> {
    let mut data = vec![];
    flate2::read::ZlibDecoder::new(packed).read_to_end(&mut data).expect("구운 식물 자료");
    let mut bytes = Bytes(&data);
    assert_eq!(bytes.take(4), b"FLR1");
    let mut out = vec![];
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
        out.push((name.into(), Plant { shape: Arc::new(shape), tall: f64::from(low[1] + size[1]) }));
    }
    out
}

/// 화단 식물 한 가지의 개체들.
pub fn herbs(name: &str) -> &'static [Plant] {
    // 이름은 `이름-번호`로 적혀 있다.
    static ALL: OnceLock<HashMap<String, Vec<Plant>>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let mut out: HashMap<String, Vec<Plant>> = HashMap::new();
        for (name, plant) in unpack(include_bytes!("../data/flora-herbs.bin")) {
            out.entry(name.rsplit_once('-').map_or(name.as_str(), |n| n.0).into()).or_default().push(plant);
        }
        out
    });
    &all[name]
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
    b.add(&one.shape, herb_material(b), &m, grey(light));
}

/// 다듬은 산울타리. `name`은 늘푸른 "boxwood"(회양목)나 겨울에 잎이 지는 "privet"(쥐똥나무)다. `at`은 밑면의
/// 가운데, `size`는 길이(+X 쪽)와 높이와 너비(m)다. 1 m쯤의 토막을 잇는다.
pub fn hedge(b: &Batch, name: &str, at: Vector3, yaw: f64, [long, high, wide]: [f64; 3], distant: bool) {
    static ALL: OnceLock<Vec<(String, Plant)>> = OnceLock::new();
    let all = ALL.get_or_init(|| unpack(include_bytes!("../data/flora-hedges.bin")));
    let key = if name == "boxwood" { super::avenue_trees::NEEDLES } else { super::avenue_trees::LEAVES };
    if !b.kit.has(key) {
        return;
    }
    let want = format!("{name}-{}", if distant { "far" } else { "near" });
    let kinds: Vec<&Plant> = all.iter().filter(|p| p.0 == want).map(|p| &p.1).collect();
    let count = (long + 0.4).floor().max(1.);
    let step = long / count;
    for i in 0..count as usize {
        let along = (i as f64 + 0.5) * step - long / 2.;
        let p = v3(at.x + along * yaw.cos(), at.y, at.z - along * yaw.sin());
        let n = (p.x * 3.1 + p.z * 5.3).abs() as usize;
        let mut m = Matrix4::new();
        // 토막마다 뒤집어 같은 무늬가 이어지지 않게 한다.
        m.make_rotation_y(yaw + if n % 2 == 0 { 0. } else { std::f64::consts::PI });
        m.scale(v3(step, high, wide));
        m.set_position(p.x, p.y, p.z);
        b.add(&kinds[n % kinds.len()].shape, key, &m, grey(0.92 + 0.04 * (n % 5) as f64));
    }
}

/// 보도 틈과 빈터의 잡초. 겨울에는 마른 빛이 된다.
pub const WEEDS: Mat = mat("Flora weeds");
/// 잡초 한 포기. `kind`는 "dandelion"이나 "weed", `size`는 자란 정도로 1이 너비 0.2~0.35 m다.
/// 역 안과 깨끗이 관리하는 보도에는 두지 않는다.
pub fn weed(b: &Batch, kind: &str, at: Vector3, size: f64, turn: f64, seed: usize) {
    static ALL: OnceLock<Vec<(String, Plant)>> = OnceLock::new();
    let all = ALL.get_or_init(|| unpack(include_bytes!("../data/flora-weeds.bin")));
    if !b.kit.has(WEEDS) {
        let mut map = Texture::file("art/flora-weeds.png");
        (map.srgb, map.flip_y, map.anisotropy) = (true, false, 4.);
        let plain = Material { map: Some(Arc::new(map)), vertex_colors: true, alpha_test: 0.4, roughness: 0.9, ..Material::standard() };
        b.kit.set("Flora weeds", super::season::grass(plain));
    }
    let kinds: Vec<&Plant> = all.iter().filter(|p| p.0.starts_with(kind)).map(|p| &p.1).collect();
    let mut m = Matrix4::new();
    m.make_rotation_y(turn);
    m.scale(v3(size, size, size));
    m.set_position(at.x, at.y, at.z);
    b.add(&kinds[seed % kinds.len()].shape, WEEDS, &m, grey(0.9 + 0.05 * (seed % 5) as f64));
}

/// 거리의 나무 한 단계. 높이와 수관의 너비가 1이다.
pub struct Level {
    pub wood: Arc<Geometry>,
    pub leaves: Arc<Geometry>,
    /// 잎이 진 자리의 잔가지.
    pub twigs: Arc<Geometry>,
}
pub struct Tree {
    /// 가까운 것부터 셋.
    pub levels: Vec<Level>,
    /// 실제 나무의 높이를 수관의 너비로 나눈 값.
    pub aspect: f64,
}
/// 한 수종의 개체들. 수종마다 처음 쓰일 때 푼다.
pub fn trees(species: Species) -> &'static [Tree] {
    static ALL: [OnceLock<Vec<Tree>>; Species::ALL.len()] = [const { OnceLock::new() }; Species::ALL.len()];
    ALL[species as usize].get_or_init(|| {
        let packed: &[u8] = match species {
            Species::Ginkgo => include_bytes!("../data/flora-ginkgo.bin"),
            Species::Plane => include_bytes!("../data/flora-plane.bin"),
            Species::Cherry => include_bytes!("../data/flora-cherry.bin"),
            Species::Zelkova => include_bytes!("../data/flora-zelkova.bin"),
            Species::Pine => include_bytes!("../data/flora-pine.bin"),
            Species::Fringe => include_bytes!("../data/flora-fringe.bin"),
            Species::Maple => include_bytes!("../data/flora-maple.bin"),
            Species::Willow => include_bytes!("../data/flora-willow.bin"),
            Species::Redwood => include_bytes!("../data/flora-redwood.bin"),
        };
        let mut out: Vec<Tree> = vec![];
        let mut parts = unpack(packed).into_iter();
        while let (Some(wood), Some(leaves), Some(twigs)) = (parts.next(), parts.next(), parts.next()) {
            // `부분:단계:비율`
            let mut name = wood.0.split(':').skip(1);
            let (level, aspect) = (name.next().unwrap(), name.next().unwrap());
            if level == "0" {
                out.push(Tree { levels: vec![], aspect: aspect.parse().unwrap() });
            }
            out.last_mut().unwrap().levels.push(Level { wood: wood.1.shape, leaves: leaves.1.shape, twigs: twigs.1.shape });
        }
        out
    })
}

/// 잎가지 그림의 열과 줄. `native/flora/src/twigs.rs`와 같다.
const TWIGS: [usize; 2] = [8, 3];
/// 잎가지 그림의 칸. 앞의 둘은 잎이 달린 것, 끝은 잎이 진 것이다.
pub const FINE_TWIGS: [usize; 3] = [6, 7, 21];
pub const BOX_TWIGS: [usize; 3] = [18, 19, 21];
/// 칸 안의 좌표를 그림 전체의 좌표로. v는 가지의 밑동이 0이다.
pub fn twig_uv(cell: usize, u: f64, v: f64) -> [f64; 2] {
    [((cell % TWIGS[0]) as f64 + u) / TWIGS[0] as f64, ((cell / TWIGS[0]) as f64 + 1. - v) / TWIGS[1] as f64]
}
pub fn twig_map() -> Arc<Texture> {
    static MAP: OnceLock<Arc<Texture>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut map = Texture::file("art/flora-twigs.png");
        (map.srgb, map.flip_y, map.anisotropy) = (true, false, 4.);
        Arc::new(map)
    })
    .clone()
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

    #[test]
    fn baked_trees_have_three_levels_and_get_lighter() {
        for species in Species::ALL {
            let all = trees(species);
            assert_eq!(all.len(), 3, "{species:?}");
            for t in all {
                assert!((0.8..3.5).contains(&t.aspect) && t.levels.len() == 3, "{species:?} {}", t.aspect);
                let counts: Vec<usize> = t.levels.iter().map(|l| (l.wood.indices.len() + l.leaves.indices.len()) / 3).collect();
                assert!(counts[0] < 16000 && counts[1] < 6000 && counts[2] < 1200, "{species:?} {counts:?}");
                assert!(counts[0] > counts[1] && counts[1] > counts[2]);
                for l in &t.levels {
                    // 줄기는 땅에서 시작하고 수관은 너비 1 안팎이다.
                    let foot = l.wood.vertices.iter().map(|v| v.position[1]).fold(f32::MAX, f32::min);
                    assert!((-0.06..0.02).contains(&foot), "{species:?} {foot}");
                    for v in &l.leaves.vertices {
                        let [x, y, z] = v.position;
                        assert!(x.hypot(z) < 1.05 && (-0.1..1.3).contains(&y), "{species:?} {:?}", v.position);
                    }
                }
            }
        }
    }
}

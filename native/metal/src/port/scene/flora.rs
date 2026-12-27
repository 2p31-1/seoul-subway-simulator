//! `native/flora`가 구워 둔 나무와 풀. 앱에서는 기르지 않고 처음 쓰일 때 한 번 푼다.
//! 자료의 모양은 `native/flora/src/bake.rs`에 적혀 있다. 단위는 m이고 밑동이 원점이다.
use super::geometry::Batch;
use super::props::trees_kr::Species;
use crate::geom::{Color, Geometry, Has, Later, Matrix4, Sphere, Vector3, Vertex, rgb, v3};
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

/// 구운 모형 하나. 정점은 읽을 때마다 푼다.
#[derive(Clone, Copy)]
struct Raw<'a> {
    name: &'a str,
    corners: &'a [u8],
    order: &'a [u8],
    low: [f32; 3],
    size: [f32; 3],
}
/// 풀어 둔 자료에 적힌 차례대로의 모형.
fn read(data: &[u8]) -> Vec<Raw<'_>> {
    let mut bytes = Bytes(data);
    assert_eq!(bytes.take(4), b"FLR1");
    (0..bytes.whole())
        .map(|_| {
            let n = usize::from(bytes.take(1)[0]);
            let name = std::str::from_utf8(bytes.take(n)).unwrap();
            let (corners, indices) = (bytes.whole(), bytes.whole());
            let (low, size) = (bytes.three(), bytes.three());
            Raw { name, corners: bytes.take(corners * 16), order: bytes.take(indices * 2), low, size }
        })
        .collect()
}
impl Raw<'_> {
    fn geometry(&self) -> Geometry {
        let vertices = self
            .corners
            .chunks_exact(16)
            .map(|c| Vertex {
                position: [0, 1, 2].map(|k| self.low[k] + self.size[k] * f32::from(short(c, k * 2)) / 65535.),
                uv: [6, 8].map(|k| f32::from(short(c, k)) / 65535.),
                normal: [10, 11, 12].map(|k| f32::from(c[k] as i8) / 127.),
                color: [13, 14, 15].map(|k| linear(c[k])),
            })
            .collect();
        let indices = self.order.chunks_exact(2).map(|c| u32::from(short(c, 0))).collect();
        Geometry { vertices, indices, has: Has { normal: true, uv: true, color: true }, ..Geometry::default() }
    }
}
impl Raw<'static> {
    /// `raise`가 있으면 줄기를 늘인 모형으로. 잎은 GPU에 올릴 때마다 풀고 메모리에 남기지 않는다. 목질은
    /// 사람이 부딪히는지 셈할 때 읽으므로 풀어 둔다.
    fn shape(self, raise: Option<f32>) -> Arc<Geometry> {
        let make = move || {
            let mut out = self.geometry();
            if let Some(from) = raise {
                out.vertices.iter_mut().for_each(|v| v.position[1] = raised(v.position[1], from));
            }
            out
        };
        if self.name.starts_with("wood") {
            return Arc::new(make().bound());
        }
        let (low, high) = (self.low, [0, 1, 2].map(|k| self.low[k] + self.size[k]));
        let tall = |y: f32| raise.map_or(y, |from| raised(y, from));
        let corner = |p: [f32; 3]| v3(f64::from(p[0]), f64::from(tall(p[1])), f64::from(p[2]));
        let (low, high) = (corner(low), corner(high));
        let sphere = Sphere::new(v3((low.x + high.x) / 2., (low.y + high.y) / 2., (low.z + high.z) / 2.), low.distance_to(high) / 2.);
        let later = Later { make: Arc::new(make), triangles: self.order.len() / 6 };
        Arc::new(Geometry { has: Has { normal: true, uv: true, color: true }, sphere: Some(sphere), later: Some(later), ..Geometry::default() })
    }
}
/// 가장 낮은 잎이 `from`에 있는 나무를 어린 나무로 바꿀 때의 높이.
fn raised(y: f32, from: f32) -> f32 {
    let to = YOUNG_FOOT as f32;
    if y < from { y * to / from } else { to + (y - from) * (1. - to) / (1. - from) }
}

/// 적힌 차례대로의 이름과 모형.
pub fn unpack(packed: &[u8]) -> Vec<(String, Plant)> {
    let mut data = vec![];
    flate2::read::ZlibDecoder::new(packed).read_to_end(&mut data).expect("구운 식물 자료");
    let plant = |r: Raw| Plant { shape: Arc::new(r.geometry().bound()), tall: f64::from(r.low[1] + r.size[1]) };
    read(&data).into_iter().map(|r| (r.name.into(), plant(r))).collect()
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

/// 산울타리 토막과 하나씩 서는 떨기. 토막은 길이 1 m쯤에 너비와 높이가 1이고, 떨기도 너비와 높이가 1이다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Shrub {
    /// 다듬은 회양목 울타리 토막.
    Boxwood,
    /// 다듬은 쥐똥나무 울타리 토막. 겨울에 잎이 진다.
    Privet,
    /// 둥글게 다듬은 회양목. 너비 1.6 m, 높이 1.1 m쯤이 본이다.
    Mound,
    /// 뾰족한 측백. 너비 1.9 m, 높이 4.6 m쯤이 본이다.
    Cypress,
    /// 다듬지 않은 철쭉과 사철. 너비 1.2 m, 높이 0.7 m쯤이 본이다.
    Azalea,
}
impl Shrub {
    pub const ALL: [Self; 5] = [Self::Boxwood, Self::Privet, Self::Mound, Self::Cypress, Self::Azalea];
    /// 개체의 수.
    pub const KINDS: usize = 3;
    pub fn evergreen(self) -> bool {
        self != Self::Privet
    }
    pub fn shape(self, one: usize, distant: bool) -> &'static Arc<Geometry> {
        static MADE: OnceLock<Vec<(String, Plant)>> = OnceLock::new();
        let made = MADE.get_or_init(|| unpack(include_bytes!("../data/flora-hedges.bin")));
        let name = format!("{self:?}-{}", if distant { "far" } else { "near" }).to_lowercase();
        &made.iter().filter(|p| p.0 == name).nth(one).expect("떨기 모형").1.shape
    }
    /// 묶음을 스스로 나누는 곳에 하나를 바로 그린다. `at`은 발치, `size`는 너비와 높이와 깊이(m)다.
    pub fn put(self, b: &Batch, at: Vector3, turn: f64, size: [f64; 3], light: f64, distant: bool) {
        let key = if self.evergreen() { super::avenue_trees::NEEDLES } else { super::avenue_trees::LEAVES };
        if b.kit.has(key) {
            b.add(self.shape(spot(at) % Self::KINDS, distant), key, &pose(at, turn, size), grey(light));
        }
    }
    /// 이미 있는 물건의 `seat` 안에 잎을 씌운다. `at`과 `size`는 그 물건의 좌표다. 크기는 판이 겉으로
    /// 나오는 만큼을 뺀 값이라 물건의 어림 크기를 그대로 주면 된다.
    pub fn over(self, b: &Batch, seat: &Matrix4, at: [f64; 3], turn: f64, size: [f64; 3], light: f64, distant: bool) {
        let key = if self.evergreen() { super::avenue_trees::NEEDLES } else { super::avenue_trees::LEAVES };
        if b.kit.has(key) {
            let own = pose(v3(at[0], at[1], at[2]), turn, size);
            let whole = *Matrix4::new().multiply_matrices(*seat, own);
            let one = spot(v3(whole.elements[12], 0., whole.elements[14])) % Self::KINDS;
            b.add(self.shape(one, distant), key, &whole, grey(light));
        }
    }
}
/// 자리에서 나오는 수. 같은 자리는 어느 방향에서 지어도 같다.
pub fn spot(p: Vector3) -> usize {
    (p.x * 3.1 + p.z * 5.3).abs() as usize
}
pub fn pose(at: Vector3, turn: f64, [w, h, d]: [f64; 3]) -> Matrix4 {
    let mut m = Matrix4::new();
    m.make_rotation_y(turn);
    m.scale(v3(w, h, d));
    m.set_position(at.x, at.y, at.z);
    m
}
/// 다듬은 산울타리. `at`은 밑면의 가운데, `size`는 길이(+X 쪽)와 높이와 너비(m)다. 1 m쯤의 토막을 잇는다.
pub fn hedge(b: &Batch, kind: Shrub, at: Vector3, yaw: f64, [long, high, wide]: [f64; 3], distant: bool) {
    let count = (long + 0.4).floor().max(1.);
    let step = long / count;
    for i in 0..count as usize {
        let along = (i as f64 + 0.5) * step - long / 2.;
        let p = v3(at.x + along * yaw.cos(), at.y, at.z - along * yaw.sin());
        let n = spot(p);
        // 토막마다 뒤집어 같은 무늬가 이어지지 않게 한다.
        let turn = yaw + if n % 2 == 0 { 0. } else { std::f64::consts::PI };
        kind.put(b, p, turn, [step, high, wide], 0.92 + 0.04 * (n % 5) as f64, distant);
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
#[derive(Clone)]
pub struct Level {
    pub wood: Arc<Geometry>,
    pub leaves: Arc<Geometry>,
    /// 잎이 진 자리의 잔가지.
    pub twigs: Arc<Geometry>,
}
pub struct Tree {
    /// 가까운 것부터 셋.
    levels: Vec<Level>,
    /// 줄기를 늘이고 수관을 줄인 모형.
    young: OnceLock<Vec<Level>>,
    /// 단계마다 목질, 잎, 잔가지.
    raw: Vec<[Raw<'static>; 3]>,
    /// 실제 나무의 높이를 수관의 너비로 나눈 값.
    pub aspect: f64,
    /// 가장 낮은 잎의 높이. 나무의 높이가 1이다.
    pub foot: f64,
}
/// 어린 나무에서 가장 낮은 잎의 높이. 받침목을 댄 역 앞의 나무는 줄기가 절반쯤이다(어림).
pub const YOUNG_FOOT: f64 = 0.46;
impl Tree {
    /// 가까운 것부터 셋.
    pub fn shapes(&self, young: bool) -> &[Level] {
        if !young || self.foot >= YOUNG_FOOT {
            return &self.levels;
        }
        self.young.get_or_init(|| {
            // 키 4 m쯤의 나무에는 중간 단계의 판도 촘촘하다. 가까운 단계가 같은 자료를 함께 써서 메모리를 아낀다.
            let [middle, far] = [1, 2].map(|i| Level::new(self.raw[i], Some(self.foot as f32)));
            vec![middle.clone(), middle, far]
        })
    }
}
impl Level {
    fn new(raw: [Raw<'static>; 3], raise: Option<f32>) -> Self {
        let [wood, leaves, twigs] = raw.map(|r| r.shape(raise));
        Self { wood, leaves, twigs }
    }
}
/// 한 수종의 개체들. 자료는 누르지 않은 채 앱에 들어 있어, 잎은 그때그때 읽고 메모리에 두지 않는다.
pub fn trees(species: Species) -> &'static [Tree] {
    static ALL: [OnceLock<Vec<Tree>>; Species::ALL.len()] = [const { OnceLock::new() }; Species::ALL.len()];
    ALL[species as usize].get_or_init(|| {
        let data: &'static [u8] = match species {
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
        for raw in read(data).chunks_exact(3) {
            let raw = [raw[0], raw[1], raw[2]];
            // `부분:단계:비율`
            let mut name = raw[0].name.split(':').skip(1);
            let (level, aspect) = (name.next().unwrap(), name.next().unwrap());
            if level == "0" {
                let foot = f64::from(raw[1].low[1]);
                out.push(Tree { levels: vec![], young: OnceLock::new(), raw: vec![], aspect: aspect.parse().unwrap(), foot });
            }
            let tree = out.last_mut().unwrap();
            tree.levels.push(Level::new(raw, None));
            tree.raw.push(raw);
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

    /// 셰이더는 잎의 푸른빛과 붉은빛의 비로 겨울에 질 잎을 가린다.
    #[test]
    fn evergreen_shrubs_have_the_colour_that_stays_in_winter() {
        for kind in Shrub::ALL {
            for (one, distant) in (0..Shrub::KINDS).flat_map(|one| [(one, false), (one, true)]) {
                let shape = kind.shape(one, distant);
                let stays = |c: [f32; 3]| c[2] / c[0].max(1e-4) > 0.7;
                let share = shape.vertices.iter().filter(|v| stays(v.color)).count() as f64 / shape.vertices.len() as f64;
                assert!(if kind.evergreen() { share > 0.97 } else { share < 0.03 }, "{kind:?} {share}");
                assert!(shape.indices.len() / 3 <= if distant { 500 } else { 2700 }, "{kind:?}");
                for v in &shape.vertices {
                    let [x, y, z] = v.position;
                    assert!(x.abs().max(z.abs()) < 0.9 && (-0.05..1.35).contains(&y), "{kind:?} {:?}", v.position);
                }
            }
        }
    }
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
                let counts: Vec<usize> = t.levels.iter().map(|l| l.wood.triangles() + l.leaves.triangles()).collect();
                assert!(counts[0] < 16000 && counts[1] < 6000 && counts[2] < 1200, "{species:?} {counts:?}");
                assert!(counts[0] > counts[1] && counts[1] > counts[2]);
                // 보도 위로 잎이 늘어지지 않는다. 메타세쿼이아와 버드나무는 크게만 심는다.
                let least = match species {
                    Species::Redwood => 0.17,
                    Species::Willow => 0.22,
                    _ => 0.29,
                };
                assert!(t.foot > least, "{species:?} {}", t.foot);
                assert!(t.shapes(true).iter().all(|l| l.leaves.whole().vertices.iter().all(|v| f64::from(v.position[1]) > YOUNG_FOOT - 0.06)), "{species:?}");
                for l in &t.levels {
                    // 줄기는 땅에서 시작하고 수관은 너비 1 안팎이다.
                    let foot = l.wood.vertices.iter().map(|v| v.position[1]).fold(f32::MAX, f32::min);
                    assert!((-0.06..0.02).contains(&foot), "{species:?} {foot}");
                    // 잎은 메모리에 남지 않고, 셈해 둔 구가 모두를 감싼다.
                    assert!(l.leaves.vertices.is_empty() && l.twigs.vertices.is_empty(), "{species:?}");
                    let (leaves, sphere) = (l.leaves.whole(), l.leaves.sphere.unwrap());
                    assert_eq!(leaves.triangles(), l.leaves.triangles());
                    assert!(leaves.vertices.iter().all(|v| v.p().distance_to(sphere.center) < sphere.radius + 1e-4), "{species:?}");
                    for v in &leaves.vertices {
                        let [x, y, z] = v.position;
                        assert!(x.hypot(z) < 1.05 && (-0.1..1.3).contains(&y), "{species:?} {:?}", v.position);
                    }
                }
            }
        }
    }
}

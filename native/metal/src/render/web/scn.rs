//! 장면 묶음(`docs/metal-parity/scn-format.md`)을 읽고 변경분을 쌓아 둔다.
use glam::{DMat4, DVec3, DVec4};
use seoul_port::model::NightParts;
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::Arc;

/// 렌더러는 형식의 모든 항목을 받되 쓰지 않는 항목은 무시한다.
#[derive(Deserialize, Clone, Debug)]
pub struct Array {
    pub at: usize,
    pub bytes: usize,
    #[serde(rename = "type")]
    pub kind: String,
    pub size: usize,
    pub count: usize,
    #[serde(default)]
    pub normalized: bool,
    pub instanced: Option<u32>,
}

impl Array {
    pub fn bytes<'a>(&self, blob: &'a [u8]) -> Result<&'a [u8], String> {
        blob.get(self.at..self.at + self.bytes)
            .ok_or_else(|| format!("배열 범위 초과: {}+{}", self.at, self.bytes))
    }
    /// GLSL 속성이 읽는 실수로 푼다. 정규화 정수는 WebGL 2의 식을 쓴다.
    pub fn floats(&self, blob: &[u8]) -> Result<Vec<f32>, String> {
        let b = self.bytes(blob)?;
        let n = self.normalized;
        let signed = |v: f32, max: f32| if n { (v / max).max(-1.) } else { v };
        let unsigned = |v: f32, max: f32| if n { v / max } else { v };
        Ok(match self.kind.as_str() {
            "f32" => b.as_chunks().0.iter().map(|v| f32::from_le_bytes(*v)).collect(),
            "f64" => b.as_chunks().0.iter().map(|v| f64::from_le_bytes(*v) as f32).collect(),
            "f16" => b
                .as_chunks()
                .0
                .iter()
                .map(|v| super::texture::from_half(u16::from_le_bytes(*v)))
                .collect(),
            "u32" => b.as_chunks().0.iter().map(|v| u32::from_le_bytes(*v) as f32).collect(),
            "i32" => b.as_chunks().0.iter().map(|v| i32::from_le_bytes(*v) as f32).collect(),
            "u16" => b
                .as_chunks()
                .0
                .iter()
                .map(|v| unsigned(u16::from_le_bytes(*v) as f32, 65535.))
                .collect(),
            "i16" => b
                .as_chunks()
                .0
                .iter()
                .map(|v| signed(i16::from_le_bytes(*v) as f32, 32767.))
                .collect(),
            "u8" => b.iter().map(|v| unsigned(*v as f32, 255.)).collect(),
            "i8" => b.iter().map(|v| signed(*v as i8 as f32, 127.)).collect(),
            other => return Err(format!("자료형 {other}")),
        })
    }
    pub fn integers(&self, blob: &[u8]) -> Result<Vec<u32>, String> {
        let b = self.bytes(blob)?;
        Ok(match self.kind.as_str() {
            "u32" | "i32" => b.as_chunks().0.iter().map(|v| u32::from_le_bytes(*v)).collect(),
            "u16" => b.as_chunks().0.iter().map(|v| u16::from_le_bytes(*v) as u32).collect(),
            "u8" => b.iter().map(|v| *v as u32).collect(),
            other => return Err(format!("색인 자료형 {other}")),
        })
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct Morph {
    #[serde(default)]
    pub relative: bool,
    pub attributes: HashMap<String, Vec<Array>>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Geometry {
    pub id: u32,
    pub attributes: HashMap<String, Array>,
    pub index: Option<Array>,
    pub range: (u32, Option<u32>),
    #[serde(rename = "instanceCount")]
    pub instance_count: Option<u32>,
    pub sphere: Option<[f64; 4]>,
    pub morph: Option<Morph>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Weights {
    pub weights: Array,
    pub size: u32,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Ranges {
    /// 없으면 배열 전체가 왔다는 뜻이다.
    pub matrix: Option<Vec<[usize; 2]>>,
    pub color: Option<Vec<[usize; 2]>>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Instances {
    pub id: u32,
    pub count: u32,
    /// 버퍼가 담을 개수. 배열은 이보다 짧을 수 있고 나머지는 나중에 구간으로 온다.
    #[serde(default)]
    pub capacity: u32,
    pub matrix: Array,
    pub color: Option<Array>,
    pub morph: Option<Weights>,
    pub sphere: Option<[f64; 4]>,
    pub ranges: Option<Ranges>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Image {
    pub id: u32,
    pub kind: String,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    pub path: Option<String>,
    pub pixels: Option<Array>,
    /// 캔버스의 그리기 명령. 화소가 없으면 이것을 이어 그린다.
    #[serde(default)]
    pub ops: Vec<Value>,
    #[serde(default)]
    pub reset: bool,
    /// `alpha: false` 캔버스. 빈 곳이 투명하지 않고 검다.
    #[serde(default)]
    pub opaque: bool,
    pub format: Option<String>,
    #[serde(rename = "type")]
    pub scalar: Option<String>,
    pub target: Option<u32>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Texture {
    pub id: u32,
    pub image: Option<u32>,
    pub color_space: String,
    pub wrap: [String; 2],
    pub mag: String,
    pub min: String,
    pub anisotropy: u16,
    pub flip_y: bool,
    pub mipmaps: bool,
    pub premultiply: bool,
    pub channel: u8,
    pub matrix: [f64; 9],
}

#[derive(Deserialize, Clone, Debug)]
pub struct Target {
    pub id: u32,
    pub kind: String,
    pub width: u32,
    pub height: u32,
    #[serde(rename = "type")]
    pub scalar: String,
    #[serde(default)]
    pub samples: u32,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Probe {
    pub id: u32,
    pub kind: String,
    pub image: Option<u32>,
    pub target: Option<u32>,
    pub base: Option<u32>,
    pub station: Option<u32>,
    #[serde(default)]
    pub weight: f64,
    #[serde(default)]
    pub yaw: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Program {
    pub id: u32,
    pub vertex: String,
    pub fragment: String,
}

fn one() -> f64 {
    1.
}
fn first() -> i64 {
    1
}
fn white() -> [f64; 3] {
    [1.; 3]
}
fn yes() -> bool {
    true
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Material {
    pub id: u32,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub key: String,
    pub program: Option<u32>,
    #[serde(default = "white")]
    pub color: [f64; 3],
    #[serde(default)]
    pub emissive: [f64; 3],
    #[serde(default = "one")]
    pub emissive_intensity: f64,
    #[serde(default = "one")]
    pub roughness: f64,
    #[serde(default)]
    pub metalness: f64,
    #[serde(default = "one")]
    pub opacity: f64,
    #[serde(default)]
    pub transparent: bool,
    #[serde(default)]
    pub alpha_test: f64,
    pub side: String,
    pub shadow_side: Option<String>,
    #[serde(default)]
    pub force_single_pass: bool,
    pub blending: String,
    /// `custom`일 때의 원본, 대상, 식과 알파 쪽의 셋. three.js 상수다.
    #[serde(default)]
    pub blend: Option<[Option<f64>; 6]>,
    #[serde(default = "yes")]
    pub depth_write: bool,
    #[serde(default = "yes")]
    pub depth_test: bool,
    pub depth_func: Option<String>,
    #[serde(default = "yes")]
    pub color_write: bool,
    #[serde(default)]
    pub vertex_colors: bool,
    #[serde(default)]
    pub fog: bool,
    pub polygon_offset: Option<[f64; 2]>,
    pub normal_scale: Option<[f64; 2]>,
    #[serde(default = "one")]
    pub bump_scale: f64,
    #[serde(default = "one")]
    pub ao_map_intensity: f64,
    #[serde(default)]
    pub flat_shading: bool,
    #[serde(default = "one")]
    pub size: f64,
    #[serde(default)]
    pub size_attenuation: bool,
    #[serde(default)]
    pub maps: std::collections::BTreeMap<String, u32>,
    #[serde(default)]
    pub uniforms: Map<String, Value>,
    #[serde(default)]
    pub defines: std::collections::BTreeMap<String, Value>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ShadowCamera {
    pub left: Option<f64>,
    pub right: Option<f64>,
    pub top: Option<f64>,
    pub bottom: Option<f64>,
    pub near: f64,
    pub far: f64,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Shadow {
    pub size: [u32; 2],
    pub bias: f64,
    pub normal_bias: f64,
    pub radius: f64,
    /// 빛을 내는 원반의 반지름을 거리로 나눈 값. 0이면 가장자리의 폭이 어디서나 같다.
    #[serde(default)]
    pub disc: f64,
    pub camera: ShadowCamera,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Light {
    pub id: u32,
    #[serde(rename = "type")]
    pub kind: String,
    pub color: DVec3,
    pub ground: DVec3,
    pub intensity: f64,
    pub position: DVec3,
    pub target: DVec3,
    pub distance: f64,
    pub decay: f64,
    pub angle: f64,
    pub penumbra: f64,
    pub shadow: Option<Shadow>,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Mesh,
    Points,
    /// 두 점씩 잇는 선.
    Segments,
    Line,
    #[serde(other)]
    Unknown,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Draw {
    pub id: u32,
    pub object: u32,
    pub kind: Kind,
    pub geometry: u32,
    pub material: u32,
    pub instances: Option<u32>,
    pub range: Option<(u32, Option<u32>)>,
    pub world: DMat4,
    pub group: f64,
    pub order: f64,
    pub cast: bool,
    pub receive: bool,
    pub culled: bool,
    pub morph: Option<Vec<f64>>,
    pub depth: Option<u32>,
    /// 패스의 `open`을 받지 않는다.
    #[serde(default)]
    pub sheltered: bool,
    /// `sheltered`여도 `open`을 받는 겉면이 있는 차. 형상의 색인 뒤에 차 안과 겉을 갈라 모은 차례가 한 벌 더 있고,
    /// 이 수는 거기서 겉이 시작하는 자리다. 0이면 모두 겉이라 따로 모으지 않았다.
    #[serde(default)]
    pub outside: Option<u32>,
    /// 겉면이 역의 등을 받는 몫. `SHADES`면 안팎을 나누지 않는다.
    #[serde(default)]
    pub shade: u8,
    /// `sheltered`인 역에서 등을 받는 안과 `open`을 받는 겉. 열차의 `outside`와 달리 색인과 인스턴스가 이미 그 차례다.
    #[serde(skip)]
    pub night: Option<Arc<NightParts>>,
}
/// `shade`의 끝. 한 칸이 눈에 띄지 않을 만큼 잘다.
pub const SHADES: u8 = 64;

/// 지붕 없는 곳의 것이 패스의 환경맵 대신 받는 빛.
#[derive(Clone, Copy, Debug)]
pub struct Open {
    pub environment: u32,
    pub intensity: f64,
    pub glow: [f64; 3],
    /// 불 켜진 역에 든 차의 겉이 `glow` 대신 받는 빛.
    pub lit: [f64; 3],
}

#[derive(Deserialize, Clone, Debug)]
pub struct Moves {
    pub ids: Array,
    pub world: Array,
}

#[derive(Deserialize, Clone, Debug)]
pub struct PassTarget {
    pub id: u32,
    #[serde(default)]
    pub face: u32,
    pub viewport: Option<[f32; 4]>,
    pub scissor: Option<[u32; 4]>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Camera {
    pub world: DMat4,
    pub view: DMat4,
    pub projection: DMat4,
    pub near: f64,
    pub far: f64,
    /// 보이는 층의 비트. 이식한 그리기를 고를 때 쓴다.
    #[serde(default = "first")]
    pub layers: i64,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(untagged)]
pub enum Background {
    Texture {
        texture: u32,
        /// 그 위에 더하는 다른 하늘과 그 세기.
        #[serde(skip)]
        second: Option<(u32, f64)>,
        /// `texture`에만 곱하는 색.
        #[serde(skip, default = "white")]
        tint: [f64; 3],
        /// `texture`가 제 색을 잃고 `tint`의 색만 남은 몫. 지평선과 그 위의 것이다.
        #[serde(skip)]
        fade: [f64; 2],
    },
    Color { color: [f64; 3] },
}

#[derive(Deserialize, Clone, Debug)]
pub struct Fog {
    pub color: [f64; 3],
    pub density: f64,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Pass {
    pub name: String,
    pub target: Option<PassTarget>,
    pub clear: bool,
    pub camera: Camera,
    pub background: Option<Background>,
    pub background_intensity: f64,
    pub background_rotation: [f64; 3],
    pub environment: Option<u32>,
    pub environment_intensity: f64,
    pub environment_rotation: [f64; 3],
    #[serde(skip)]
    pub open: Option<Open>,
    pub fog: Option<Fog>,
    pub shadows: bool,
    pub lights: Vec<Light>,
    pub draws: Option<Array>,
    /// `draws`를 푼 목록. 생략된 목록은 직전 것으로 채운다.
    #[serde(skip)]
    pub list: Vec<u32>,
    /// 이 패스에서만 숨길 이식한 모델의 번호.
    #[serde(skip)]
    pub hidden: Vec<u64>,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Frame {
    pub exposure: f64,
    pub daylight: f64,
    /// 바깥의 낮을 카메라로 찍은 대비로 바꾸는 정도. 0이면 그대로다.
    pub contrast: f64,
    pub high: bool,
    /// 높은 화질에서도 틈의 그늘을 뺀다.
    pub flat: bool,
    /// 웹 렌더러가 그리는 크기. 화질과 자동 해상도에 따라 화면보다 작을 수 있다.
    pub size: [u32; 2],
    pub quality: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Removed {
    pub geometry: Vec<u32>,
    pub instances: Vec<u32>,
    pub image: Vec<u32>,
    pub texture: Vec<u32>,
    pub target: Vec<u32>,
    pub probe: Vec<u32>,
    pub material: Vec<u32>,
    pub draw: Vec<u32>,
}

/// 한 번에 받은 레코드. 첫 묶음은 전체, 이후에는 바뀐 것만 들어 있다.
#[derive(Deserialize)]
pub struct Bundle {
    pub version: u32,
    #[serde(default)]
    pub full: bool,
    pub frame: Frame,
    #[serde(default)]
    pub geometry: Vec<Geometry>,
    #[serde(default)]
    pub instances: Vec<Instances>,
    #[serde(default)]
    pub image: Vec<Image>,
    #[serde(default)]
    pub texture: Vec<Texture>,
    #[serde(default)]
    pub target: Vec<Target>,
    #[serde(default)]
    pub probe: Vec<Probe>,
    #[serde(default)]
    pub program: Vec<Program>,
    #[serde(default)]
    pub material: Vec<Material>,
    #[serde(default)]
    pub draw: Vec<Draw>,
    pub moves: Option<Moves>,
    pub pass: Vec<Pass>,
    #[serde(default)]
    pub removed: Removed,
}

impl Bundle {
    /// 파일이나 메모리의 묶음을 JSON 레코드와 이진 덩어리로 나눈다.
    pub fn read(data: &[u8]) -> Result<(Self, &[u8]), String> {
        let word = |at: usize| {
            data.get(at..at + 4)
                .map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize)
        };
        if data.get(..4) != Some(b"SCN1") {
            return Err("SCN1 파일이 아닙니다.".into());
        }
        let (json, blob) = (word(4).ok_or("머리글")?, word(8).ok_or("머리글")?);
        let start = (16 + json).next_multiple_of(16);
        let body = data.get(start..start + blob).ok_or("덩어리가 잘렸습니다.")?;
        let bundle: Bundle = serde_json::from_slice(data.get(16..16 + json).ok_or("JSON")?)
            .map_err(|e| format!("장면 레코드: {e}"))?;
        if bundle.version != 1 {
            return Err(format!("지원하지 않는 형식 버전 {}", bundle.version));
        }
        Ok((bundle, body))
    }
}

/// three.js `Frustum.setFromProjectionMatrix`(WebGL 깊이 범위)와 같은 여섯 평면.
/// 뒤의 둘은 화면 깊이를 주는 행과, 깊이 1에서 이만큼은 커야 하는 반지름이다.
#[derive(Clone, Copy)]
pub struct Frustum([DVec4; 6], DVec4, f64);

impl Frustum {
    pub fn new(m: DMat4) -> Self {
        let (x, y, z, w) = (m.row(0), m.row(1), m.row(2), m.row(3));
        Self([w - x, w + x, w + y, w - y, w - z, w + z].map(|p| p / p.truncate().length()), w, 0.)
    }
    /// 높이가 `height`화소인 그림에서 반지름이 `least`화소에 못 미치는 구는 보지 않는다. 원근 투영에만 쓴다.
    pub fn over(mut self, least: f64, projection: &DMat4, height: f64) -> Self {
        self.2 = least * 2. / (height * projection.y_axis.y.abs());
        self
    }
    pub fn sees(&self, sphere: [f64; 4], world: &DMat4) -> bool {
        let centre = world.transform_point3(DVec3::new(sphere[0], sphere[1], sphere[2]));
        let scale = [world.x_axis, world.y_axis, world.z_axis]
            .map(|a| a.truncate().length_squared())
            .into_iter()
            .fold(0., f64::max)
            .sqrt();
        let radius = sphere[3] * scale;
        let centre = centre.extend(1.);
        self.0.iter().all(|p| p.dot(centre) >= -radius) && (self.2 == 0. || radius >= self.2 * self.1.dot(centre))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalized_integers_follow_webgl() {
        let blob = [0x01u8, 0x80, 0xff, 0x7f, 0, 0];
        let array = Array {
            at: 0,
            bytes: 6,
            kind: "i16".into(),
            size: 3,
            count: 1,
            normalized: true,
            instanced: None,
        };
        assert_eq!(array.floats(&blob).unwrap(), [-1., 1., 0.]);
    }

    #[test]
    fn frustum_drops_what_is_too_small() {
        let view = DMat4::perspective_rh_gl(std::f64::consts::FRAC_PI_2, 1., 1., 5000.);
        let at = |z: f64| DMat4::from_translation(DVec3::new(0., 0., z));
        // 화각 90도에 높이 1000이면 100 m 앞의 0.2 m가 1화소다.
        let sees = |radius: f64, z: f64| Frustum::new(view).over(1., &view, 1000.).sees([0., 0., 0., radius], &at(z));
        assert!(sees(0.21, -100.) && !sees(0.19, -100.));
        assert!(sees(2.1, -1000.) && !sees(1.9, -1000.));
        // 카메라를 품은 것은 늘 보인다.
        assert!(sees(5., 1.));
    }

    #[test]
    fn frustum_keeps_spheres_that_touch_it() {
        let view = DMat4::perspective_rh_gl(1., 1., 1., 100.);
        let f = Frustum::new(view);
        let at = |x: f64, z: f64| DMat4::from_translation(DVec3::new(x, 0., z));
        assert!(f.sees([0., 0., 0., 1.], &at(0., -10.)));
        assert!(!f.sees([0., 0., 0., 1.], &at(0., 10.)));
        assert!(!f.sees([0., 0., 0., 1.], &at(20., -10.)));
        assert!(f.sees([0., 0., 0., 10.], &at(12., -10.)));
        assert!(!f.sees([0., 0., 0., 1.], &at(0., -102.)));
    }

    #[test]
    fn truncated_bundles_are_rejected() {
        assert!(Bundle::read(b"SCN2").is_err());
        assert!(Bundle::read(b"SCN1\x10\0\0\0\x10\0\0\0\0\0\0\0").is_err());
    }
}

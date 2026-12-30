//! 렌더러가 그릴 때 읽는 재질. 웹 묶음의 레코드와 이식한 장면의 재질을 같은 꼴로 풀어 둔다.
//!
//! 이름과 문자열은 파이프라인을 처음 만들 때만 쓴다. 프레임마다 읽는 값은 미리 풀어 둔다.
use super::{gpu::Values, scn};
pub use port::{kind_name, program_key};
use seoul_port::material as port;
use serde_json::Value;
use std::collections::BTreeMap;
use wgpu as g;

/// 재질의 면. 셰이더 변형과 컬링을 정한다.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Side {
    Front,
    Back,
    Double,
}

impl Side {
    fn named(name: &str) -> Self {
        match name {
            "front" => Self::Front,
            "back" => Self::Back,
            _ => Self::Double,
        }
    }
}

impl From<port::Side> for Side {
    fn from(side: port::Side) -> Self {
        match side {
            port::Side::Front => Self::Front,
            port::Side::Back => Self::Back,
            port::Side::Double => Self::Double,
        }
    }
}

/// 셰이더와 파이프라인, 바인드 그룹을 정하는 부분. 이것이 같으면 값만 다시 쓴다.
#[derive(Clone, PartialEq, Debug)]
pub struct Structure {
    /// three.js의 재질 이름.
    pub kind: String,
    /// 고친 셰이더의 이름. 손대지 않은 재질은 비어 있다.
    pub key: String,
    /// 고친 셰이더 원문의 번호.
    pub program: Option<u32>,
    pub defines: BTreeMap<String, Value>,
    /// 거짓이면 어느 패스에서도 그리지 않는다. 웹 묶음은 그런 물체를 아예 빼고 보낸다.
    pub visible: bool,
    pub side: Side,
    pub shadow_side: Option<Side>,
    pub single_pass: bool,
    pub transparent: bool,
    pub opaque: bool,
    pub masked: bool,
    pub depth_write: bool,
    pub depth_test: bool,
    pub depth_func: g::CompareFunction,
    pub color_write: bool,
    pub vertex_colors: bool,
    pub fog: bool,
    pub flat: bool,
    pub size_attenuation: bool,
    pub polygon_offset: Option<[f64; 2]>,
    pub blend: Option<g::BlendState>,
    /// `normalMap` 같은 정해진 자리의 텍스처.
    pub maps: BTreeMap<String, u32>,
    /// 고친 셰이더만 읽는 텍스처. 배열의 원소는 `이름_번호`다.
    pub textures: BTreeMap<String, u32>,
}

/// 자갈의 돌 모형. `seoul-port`의 `ballast.rs`가 붙인 이름이다.
const GRAVEL: &str = "ballast-heap";

#[derive(Clone, Debug)]
pub struct Material {
    pub structure: Structure,
    /// 불투명 물체는 이 순서로 묶어 그린다. three.js에서 재질이 만들어진 순서다.
    pub rank: u64,
    /// 유니폼 이름과 값. 맵의 변환 행렬은 텍스처에서 온다.
    pub values: Values,
    /// 움직임 흐림에서 붙잡아 두는지와 그때 키우는 배율. 0이면 흐린다.
    pub steady: f64,
    /// 공기에 뜬 먼지. 시간 방식에서는 늘린 뒤에 그린다.
    pub airy: bool,
    /// 땅에 깔린 잔 돌. 해의 그림자를 던지지 않는다.
    pub gravel: bool,
}

impl std::ops::Deref for Material {
    type Target = Structure;
    fn deref(&self) -> &Structure {
        &self.structure
    }
}

const fn part(src_factor: g::BlendFactor, dst_factor: g::BlendFactor) -> g::BlendComponent {
    g::BlendComponent {
        src_factor,
        dst_factor,
        operation: g::BlendOperation::Add,
    }
}

/// `CustomBlending`의 상수. 알파 쪽이 없으면 색과 같다.
fn custom(v: [Option<f64>; 6]) -> g::BlendState {
    use g::{BlendFactor as F, BlendOperation as O};
    let factor = |v: Option<f64>| match v.map(|v| v as u32) {
        Some(200) => F::Zero,
        Some(202) => F::Src,
        Some(203) => F::OneMinusSrc,
        Some(204) => F::SrcAlpha,
        Some(205) => F::OneMinusSrcAlpha,
        Some(206) => F::DstAlpha,
        Some(207) => F::OneMinusDstAlpha,
        Some(208) => F::Dst,
        Some(209) => F::OneMinusDst,
        Some(210) => F::SrcAlphaSaturated,
        _ => F::One,
    };
    let operation = |v: Option<f64>| match v.map(|v| v as u32) {
        Some(101) => O::Subtract,
        Some(102) => O::ReverseSubtract,
        Some(103) => O::Min,
        Some(104) => O::Max,
        _ => O::Add,
    };
    let component = |s, d, e| g::BlendComponent {
        src_factor: factor(s),
        dst_factor: factor(d),
        operation: operation(e),
    };
    g::BlendState {
        color: component(v[0], v[1], v[2]),
        alpha: component(v[3].or(v[0]), v[4].or(v[1]), v[5].or(v[2])),
    }
}

fn blend(name: &str, transparent: bool, numbers: Option<[Option<f64>; 6]>) -> Option<g::BlendState> {
    use g::BlendFactor as F;
    let (color, alpha) = match name {
        "none" => return None,
        "normal" if !transparent => return None,
        "additive" => (part(F::SrcAlpha, F::One), part(F::One, F::One)),
        "subtractive" => (part(F::Zero, F::OneMinusSrc), part(F::Zero, F::One)),
        "multiply" => (part(F::Dst, F::OneMinusSrcAlpha), part(F::Zero, F::One)),
        "custom" if numbers.is_some() => return numbers.map(custom),
        _ => (part(F::SrcAlpha, F::OneMinusSrcAlpha), part(F::One, F::OneMinusSrcAlpha)),
    };
    Some(g::BlendState { color, alpha })
}

/// 알파는 바닥에 이미 그린 면의 광택이다(`shaders/look.rs`). 그 위에 그리는 것이 이 값을 어떻게 바꾸는지 정한다.
fn sheen(m: &port::Material) -> Option<g::BlendComponent> {
    use g::BlendFactor as F;
    if m.transparent && m.polish >= 1. {
        // 비치는 유리는 0으로 남긴다. 광택이 1이라는 뜻이다.
        Some(part(F::Zero, F::Zero))
    } else if m.program.is_some_and(|p| p.0 == "floor-mirror-v2") {
        // 바닥에 비친 등이 있는 만큼 화면에서 찾은 반사를 덮는다. 등이 두 번 비치지 않는다.
        Some(part(F::One, F::OneMinusSrcAlpha))
    } else {
        // 더해지는 빛은 면을 바꾸지 않는다. 알파까지 더하면 빛이 놓인 네모 안에서만 반사가 꺼진다.
        (m.blending == port::Blending::Additive).then(|| part(F::Zero, F::One))
    }
}

fn compare(name: Option<&str>) -> g::CompareFunction {
    use g::CompareFunction::*;
    match name {
        Some("never") => Never,
        Some("always") => Always,
        Some("less") => Less,
        Some("equal") => Equal,
        Some("greater-equal") => GreaterEqual,
        Some("greater") => Greater,
        Some("not-equal") => NotEqual,
        _ => LessEqual,
    }
}

fn flatten(v: &Value, out: &mut Vec<f64>) {
    match v {
        Value::Number(n) => out.push(n.as_f64().unwrap_or(0.)),
        Value::Bool(b) => out.push(*b as u8 as f64),
        Value::Array(a) => a.iter().for_each(|v| flatten(v, out)),
        _ => {}
    }
}

fn texture_id(v: &Value) -> Option<u32> {
    v.get("texture")?.as_u64().map(|v| v as u32)
}

/// 두 출처가 함께 쓰는 기본 유니폼.
struct Basics {
    color: [f64; 3],
    emissive: [f64; 3],
    roughness: f64,
    metalness: f64,
    opacity: f64,
    alpha_test: f64,
    bump: f64,
    normal: [f64; 2],
    occlusion: f64,
    size: f64,
    polish: f64,
    stain: [f64; 3],
    wear: [f64; 2],
    grime: [f64; 3],
    glare: f64,
}

impl Basics {
    fn values(self, side: Side) -> Values {
        let sign = if side == Side::Back { -1. } else { 1. };
        let list: [(&str, &[f64]); 19] = [
            ("diffuse", &self.color),
            ("emissive", &self.emissive),
            ("roughness", &[self.roughness]),
            ("metalness", &[self.metalness]),
            ("opacity", &[self.opacity]),
            ("alphaTest", &[self.alpha_test]),
            ("bumpScale", &[self.bump * sign]),
            ("normalScale", &self.normal.map(|v| v * sign)),
            ("aoMapIntensity", &[self.occlusion]),
            ("lightMapIntensity", &[1.]),
            ("reflectivity", &[1.]),
            ("refractionRatio", &[0.98]),
            ("ior", &[1.5]),
            ("size", &[self.size]),
            ("polish", &[self.polish]),
            ("groundStain", &self.stain),
            ("groundWear", &self.wear),
            ("groundGrime", &self.grime),
            ("glare", &[self.glare]),
        ];
        list.into_iter().map(|(name, v)| (name.into(), v.to_vec())).collect()
    }
}

impl From<scn::Material> for Material {
    fn from(m: scn::Material) -> Self {
        let side = Side::named(&m.side);
        let basics = Basics {
            color: m.color,
            emissive: m.emissive.map(|v| v * m.emissive_intensity),
            roughness: m.roughness,
            metalness: m.metalness,
            opacity: m.opacity,
            alpha_test: m.alpha_test,
            bump: m.bump_scale,
            normal: m.normal_scale.unwrap_or([1.; 2]),
            occlusion: m.ao_map_intensity,
            size: m.size,
            polish: 0.,
            stain: [0.; 3],
            wear: [0.; 2],
            grime: [0.; 3],
            glare: 0.,
        };
        let mut values = basics.values(side);
        let mut textures = BTreeMap::new();
        for (name, v) in &m.uniforms {
            if let Some(id) = texture_id(v) {
                textures.insert(name.clone(), id);
            }
            for (k, v) in v.as_array().into_iter().flatten().enumerate() {
                if let Some(id) = texture_id(v) {
                    textures.insert(format!("{name}_{k}"), id);
                }
            }
            let mut data = vec![];
            flatten(v, &mut data);
            if !data.is_empty() {
                values.insert(name.clone(), data);
            }
        }
        let structure = Structure {
            program: m.program,
            visible: true,
            side,
            shadow_side: m.shadow_side.as_deref().map(Side::named),
            single_pass: m.force_single_pass,
            transparent: m.transparent,
            opaque: !m.transparent && m.blending == "normal",
            masked: m.alpha_test > 0.,
            depth_write: m.depth_write,
            depth_test: m.depth_test,
            depth_func: compare(m.depth_func.as_deref()),
            color_write: m.color_write,
            vertex_colors: m.vertex_colors,
            fog: m.fog,
            flat: m.flat_shading,
            size_attenuation: m.size_attenuation,
            polygon_offset: m.polygon_offset,
            blend: blend(&m.blending, m.transparent, m.blend),
            kind: m.kind,
            key: m.key,
            defines: m.defines,
            maps: m.maps,
            textures,
        };
        Self { structure, rank: m.id as u64, values, steady: 0., airy: false, gravel: false }
    }
}

impl Material {
    /// 이식한 장면의 재질. `find`는 텍스처를 올리고 번호를 준다.
    pub fn native(
        m: &port::Material,
        rank: u64,
        program: Option<u32>,
        defines: BTreeMap<String, Value>,
        mut find: impl FnMut(&std::sync::Arc<seoul_port::texture::Texture>) -> u32,
    ) -> Self {
        use port::{Blending, Param};
        let kind = kind_name(m.lighting);
        let blending = match m.blending {
            Blending::Off => "none",
            Blending::Normal => "normal",
            Blending::Additive => "additive",
            Blending::Multiply => "multiply",
            Blending::Custom => "custom",
        };
        let rgb = |c: seoul_port::geom::Color| [c.r, c.g, c.b];
        let side = m.side.into();
        let basics = Basics {
            color: rgb(m.color),
            emissive: rgb(m.emissive).map(|v| v * m.emissive_intensity),
            roughness: m.roughness,
            metalness: m.metalness,
            opacity: m.opacity,
            alpha_test: m.alpha_test,
            bump: m.bump_scale,
            normal: [m.normal_scale.x, m.normal_scale.y],
            occlusion: m.ao_map_intensity,
            size: m.size,
            polish: m.polish,
            stain: m.stain,
            wear: m.wear,
            grime: m.grime,
            glare: m.glare,
        };
        let mut values = basics.values(side);
        let mut textures = BTreeMap::new();
        for (name, p) in &m.params {
            match p {
                Param::Number(v) => drop(values.insert((*name).into(), vec![*v])),
                Param::Numbers(v) => drop(values.insert((*name).into(), v.clone())),
                Param::Texture(t) => drop(textures.insert((*name).into(), find(t))),
            }
        }
        let maps = [
            ("map", &m.map),
            ("normalMap", &m.normal_map),
            ("roughnessMap", &m.roughness_map),
            ("metalnessMap", &m.metalness_map),
            ("emissiveMap", &m.emissive_map),
            ("alphaMap", &m.alpha_map),
            ("aoMap", &m.ao_map),
            ("bumpMap", &m.bump_map),
        ];
        let maps = maps.into_iter().filter_map(|(name, t)| Some((name.into(), find(t.as_ref()?)))).collect();
        let structure = Structure {
            kind: kind.into(),
            key: program_key(m),
            program,
            defines,
            visible: m.visible,
            side,
            shadow_side: m.shadow_side.map(Side::from),
            single_pass: m.force_single_pass,
            transparent: m.transparent,
            opaque: !m.transparent && m.blending == Blending::Normal,
            masked: m.alpha_test > 0.,
            depth_write: m.depth_write,
            depth_test: m.depth_test,
            depth_func: compare(m.depth_equal.then_some("equal")),
            color_write: m.color_write,
            vertex_colors: m.vertex_colors,
            fog: m.fog,
            flat: m.flat_shading,
            size_attenuation: m.size_attenuation,
            polygon_offset: m.polygon_offset,
            blend: blend(blending, m.transparent, m.blend.map(|b| b.map(Some))).map(|b| g::BlendState { alpha: sheen(m).unwrap_or(b.alpha), ..b }),
            maps,
            textures,
        };
        Self { structure, rank, values, steady: m.steady, airy: m.airy, gravel: m.name == GRAVEL }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_sources_give_one_material() {
        let record: scn::Material = serde_json::from_value(serde_json::json!({
            "id": 3, "type": "MeshStandardMaterial", "color": [0.5, 0.25, 1.0], "roughness": 0.64, "metalness": 0.08,
            "emissive": [0.1, 0.0, 0.0], "emissiveIntensity": 2.0, "side": "double", "forceSinglePass": true,
            "blending": "normal", "fog": true, "sizeAttenuation": true, "depthFunc": "less-equal",
            "uniforms": {"depth": 0.5, "tint": [1, 2, 3]}, "key": "wet"
        }))
        .unwrap();
        let color = |r, g, b| seoul_port::geom::Color { r, g, b };
        let made = port::Material {
            color: color(0.5, 0.25, 1.),
            roughness: 0.64,
            metalness: 0.08,
            emissive: color(0.1, 0., 0.),
            emissive_intensity: 2.,
            side: port::Side::Double,
            force_single_pass: true,
            ..port::Material::standard()
        };
        let made = made.with_program(port::Program("wet"), vec![("depth", 0.5.into()), ("tint", vec![1., 2., 3.].into())]);
        let (a, b) = (Material::from(record), Material::native(&made, 0, None, Default::default(), |_| 0));
        assert_eq!(a.structure, b.structure);
        assert_eq!(a.values, b.values);
    }

    /// 자갈의 돌만 가려낸다. 정점의 색을 쓰는 사본도 이름을 물려받는다.
    #[test]
    fn only_the_stones_of_the_ballast_are_gravel() {
        for (name, gravel) in [("ballast-heap", true), ("ballast", false), ("roof-open", false), ("", false)] {
            let made = port::Material { name: name.into(), vertex_colors: true, ..port::Material::standard() };
            assert_eq!(Material::native(&made, 0, None, Default::default(), |_| 0).gravel, gravel, "{name}");
        }
    }

    #[test]
    fn custom_blending_reuses_the_colour_factors_for_alpha() {
        let state = custom([Some(204.), Some(201.), Some(100.), None, None, None]);
        assert_eq!(state.color, part(g::BlendFactor::SrcAlpha, g::BlendFactor::One));
        assert_eq!(state.alpha, state.color);
    }
}

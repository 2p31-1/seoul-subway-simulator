//! three.js `WebGLProgram`과 같은 순서로 셰이더 소스를 조립한다.
//!
//! `three.json`은 three.js r187의 원문이다(MIT, `licenses/three.txt`). 후처리와
//! 날씨의 원문은 `glsl/`에 있다.
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::{Arc, LazyLock},
};

#[derive(Deserialize, Clone, Debug)]
pub struct Source {
    // 그리기마다 베끼므로 글은 나눠 쓴다.
    pub vertex: Arc<str>,
    pub fragment: Arc<str>,
    #[serde(default)]
    pub defines: BTreeMap<String, serde_json::Value>,
}

#[derive(Deserialize)]
pub struct Lut {
    pub size: u32,
    pub data: Vec<f32>,
}

/// 젖거나 눈 덮인 땅. 땅 재질이 이미 쓰는 조각 셰이더에 덧붙인다(`WeatherEffects.surface`).
pub struct Cover {
    head: &'static str,
    spot: &'static str,
    /// `WEIGHT` 자리에 덮이는 비율이 들어간다.
    body: &'static str,
}

impl Cover {
    pub fn patch(&self, source: &Source, weight: f64) -> Source {
        let body = self.body.replace("WEIGHT", &format!("{weight:.3}"));
        Source {
            fragment: (self.head.to_owned() + &source.fragment.replacen(self.spot, &body, 1)).into(),
            ..source.clone()
        }
    }
}

#[derive(Deserialize)]
pub struct Library {
    pub chunks: BTreeMap<String, String>,
    pub library: BTreeMap<String, Source>,
    pub pmrem: BTreeMap<String, Source>,
    pub sky: Source,
    pub dfg: Lut,
}

pub static LIBRARY: LazyLock<Library> = LazyLock::new(|| {
    let mut library: Library = serde_json::from_str(include_str!("three.json")).expect("three.js shaders");
    super::look::chunks(&mut library.chunks);
    super::lean::chunks(&mut library.chunks);
    library.sky = super::look::sky(library.sky);
    let backdrop = library.library.get_mut("BackgroundCubeMaterial").expect("background shader");
    *backdrop = super::look::tinted_sky(backdrop.clone());
    library
});

macro_rules! glsl {
    ($($name:literal: $vertex:literal, $fragment:literal;)*) => {
        LazyLock::new(|| {
            BTreeMap::from([$(($name, Source {
                vertex: include_str!(concat!("glsl/", $vertex, ".vert")).into(),
                fragment: include_str!(concat!("glsl/", $fragment, ".frag")).into(),
                defines: BTreeMap::new(),
            })),*])
        })
    };
}
/// 후처리.
static PLAIN_FILM: LazyLock<BTreeMap<&str, Source>> = glsl! {
    "occlusion": "film", "occlusion";
    "composite": "film", "composite";
    "bright": "film", "bright";
    "blur": "film", "blur";
    "dissolve": "dissolve", "dissolve";
};
/// `composite-wide`는 빛나는 것을 화면의 흰색보다 밝게 내보낸다. 나머지는 `composite`와 같다.
/// `shade`는 시간 방식으로 늘리기 전에 그늘만 넣고, `composite-wide-grown`은 늘린 그림에 빛나는 것의 표시가
/// 없으므로 늘리기 전의 것에서 읽는다.
pub static FILM: LazyLock<BTreeMap<&str, Source>> = LazyLock::new(|| {
    let mut film = PLAIN_FILM.clone();
    let mut wide = film["composite"].clone();
    wide.defines.insert("WIDE".into(), 1.into());
    film.insert("composite-wide", wide.clone());
    wide.defines.insert("MARK".into(), 1.into());
    film.insert("composite-wide-grown", wide);
    let mut shade = film["composite"].clone();
    shade.defines.insert("SHADE".into(), 1.into());
    film.insert("shade", shade);
    film
});
/// 구름과 비, 유리의 물방울.
pub static WEATHER: LazyLock<BTreeMap<&str, Source>> = glsl! {
    "weather-clouds": "clouds", "clouds";
    "weather-field": "field", "field";
    "weather-beads": "beads", "beads";
};
pub const COVER: Cover = Cover {
    head: include_str!("glsl/cover-head.glsl"),
    spot: "#include <normal_fragment_maps>",
    body: include_str!("glsl/cover-body.glsl"),
};

/// 웹 재질이 고쳐 쓰는 셰이더. `scripts/shader-table.mjs`가 만든다.
#[derive(Deserialize)]
struct Patched {
    name: String,
    kind: String,
    defines: BTreeMap<String, serde_json::Value>,
    /// 비어 있으면 three.js의 원문 그대로다.
    vertex: Option<Arc<str>>,
    fragment: Option<Arc<str>>,
}

/// 재질 종류와 이름으로 찾은 원문. `defines`는 재질에 붙은 것이다.
pub fn patched(kind: &str, name: &str) -> Option<Source> {
    if let Some(made) = super::look::made(name, || patched(kind, "intercity").expect("background train")) {
        return Some(made);
    }
    if let Some(own) = super::rider::source(kind, name) {
        return Some(own);
    }
    if let Some(own) = super::look::own(kind, name) {
        return Some(own);
    }
    Some(super::look::source(name, written(kind, name)?))
}

/// 표에 적힌 원문. 앱에서 더 고치기 전의 것이다.
pub(super) fn written(kind: &str, name: &str) -> Option<Source> {
    static TABLE: LazyLock<Vec<Patched>> =
        LazyLock::new(|| serde_json::from_str(include_str!("programs.json")).expect("shader table"));
    let found = TABLE.iter().find(|p| p.kind == kind && p.name == name)?;
    let plain = LIBRARY.library.get(kind);
    let side = |own: &Option<Arc<str>>, plain: Option<&Arc<str>>| own.clone().or_else(|| plain.cloned());
    Some(Source {
        vertex: side(&found.vertex, plain.map(|p| &p.vertex))?,
        fragment: side(&found.fragment, plain.map(|p| &p.fragment))?,
        defines: found.defines.clone(),
    })
}

/// 글자열 목록의 해시. 실행할 때마다 같다.
pub fn hash(text: &[&str]) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

/// 원문을 구별하는 값. `from`은 고친 원문의 해시이고 three.js 그대로면 0이다.
pub fn origin(from: u64, source: &Source) -> u64 {
    hash(&[&from.to_string(), &serde_json::to_string(&source.defines).unwrap()])
}

/// 이름으로 원문을 찾는다. 이름은 이식한 재질의 `program_key`다.
pub fn source(kind: &str, key: &str) -> Option<(u64, Source)> {
    if key.is_empty() {
        return Some((0, LIBRARY.library.get(kind)?.clone()));
    }
    let made = if let Some((base, weight)) = key.rsplit_once("-weather-") {
        COVER.patch(&source(kind, base)?.1, weight.parse().ok()?)
    } else {
        let name = key.strip_prefix("shader:").unwrap_or(key);
        WEATHER.get(name).cloned().or_else(|| patched(kind, name))?
    };
    Some((hash(&[&made.vertex, &made.fragment]), made))
}

/// 조명 개수. 셰이더의 배열 길이가 된다.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Lights {
    pub directional: u8,
    pub spot: u8,
    pub point: u8,
    pub hemisphere: u8,
    pub directional_shadows: u8,
    pub spot_shadows: u8,
}

/// 프로그램 변형을 정하는 값. three.js의 `getParameters`에 해당한다.
#[derive(Clone, Default, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Params {
    pub kind: String,
    pub name: String,
    pub instancing: bool,
    pub instance_color: bool,
    pub instance_morph: bool,
    pub fog: bool,
    pub environment: bool,
    /// 쓰는 맵의 이름(`normalMap` 등)과 UV 채널.
    pub maps: Vec<(String, u8)>,
    pub normals: bool,
    pub colors: bool,
    pub alphas: bool,
    pub flat: bool,
    /// 모프 대상 수, 정점마다 텍셀 수(위치 1, 법선 2, 색 3).
    pub morph: Option<(u32, u8)>,
    pub double: bool,
    pub flip: bool,
    pub shadows: bool,
    pub alpha_test: bool,
    pub opaque: bool,
    pub points_uv: bool,
    /// 객차 정점의 `railFinish`를 바이트 그대로 읽는다.
    pub coach: bool,
    pub size_attenuation: bool,
    pub depth_packing: Option<u32>,
    /// 화면에 바로 쓰는 패스만 sRGB로 내보낸다.
    pub srgb_output: bool,
    pub lights: Lights,
    /// 재질의 그림을 치우친 밉에서 읽는 짝. 거짓이면 적지 않아, 미리 만든 셰이더의 이름이 달라지지 않는다.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sharp: bool,
}

impl Params {
    /// 후처리 한 단계.
    pub fn film(name: &str) -> Self {
        Self {
            kind: "ShaderMaterial".into(),
            name: name.into(),
            srgb_output: name.starts_with("composite"),
            ..Default::default()
        }
    }

    /// 환경맵의 여섯 면을 채우는 필터.
    pub fn faces(name: &str) -> Self {
        Self {
            kind: "ShaderMaterial".into(),
            name: name.into(),
            flip: true,
            ..Default::default()
        }
    }

    pub fn background() -> Self {
        Self {
            kind: "BackgroundCubeMaterial".into(),
            flip: true,
            ..Default::default()
        }
    }

    /// 낮은 화질의 변형. 그림자가 없다.
    pub fn without_shadows(mut self) -> Self {
        self.shadows = false;
        (self.lights.directional_shadows, self.lights.spot_shadows) = (0, 0);
        self
    }
}

fn resolve(source: &str, out: &mut String) -> Result<(), String> {
    for line in source.lines() {
        let trimmed = line.trim_start();
        if let Some(name) = trimmed
            .strip_prefix("#include")
            .and_then(|s| s.trim().strip_prefix('<'))
            .and_then(|s| s.split('>').next())
        {
            let chunk = LIBRARY
                .chunks
                .get(name)
                .ok_or_else(|| format!("#include <{name}> 없음"))?;
            resolve(chunk, out)?;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    Ok(())
}

fn counts(mut source: String, l: &Lights) -> String {
    // 긴 이름이 짧은 이름을 품고 있어 three.js와 같은 순서로 바꾼다.
    for (name, n) in [
        ("NUM_SUN_LIGHTS", 0),
        ("NUM_DIR_LIGHTS", l.directional),
        ("NUM_SPOT_LIGHTS", l.spot),
        ("NUM_SPOT_LIGHT_MAPS", 0),
        ("NUM_SPOT_LIGHT_COORDS", l.spot_shadows),
        ("NUM_RECT_AREA_LIGHTS", 0),
        ("NUM_POINT_LIGHTS", l.point),
        ("NUM_HEMI_LIGHTS", l.hemisphere),
        ("NUM_SUN_LIGHT_SHADOWS", 0),
        ("NUM_DIR_LIGHT_SHADOWS", l.directional_shadows),
        ("NUM_SPOT_LIGHT_SHADOWS_WITH_MAPS", 0),
        ("NUM_SPOT_LIGHT_SHADOWS", l.spot_shadows),
        ("NUM_POINT_LIGHT_SHADOWS", 0),
        ("NUM_LIGHT_PROBE_GRIDS", 0),
        ("UNION_CLIPPING_PLANES", 0),
        ("NUM_CLIPPING_PLANES", 0),
    ] {
        source = source.replace(name, &n.to_string());
    }
    source
}

/// `#pragma unroll_loop_start` 안의 반복문을 펼친다.
fn unroll(source: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = source;
    while let Some(at) = rest.find("#pragma unroll_loop_start") {
        out.push_str(&rest[..at]);
        let end = rest[at..].find("#pragma unroll_loop_end").ok_or("반복문 끝")? + at;
        let block = &rest[at + "#pragma unroll_loop_start".len()..end];
        let (open, close) = (
            block.find('{').ok_or("반복문 본문")?,
            block.rfind('}').ok_or("반복문 본문")?,
        );
        let head: Vec<&str> = block[..open].split(';').collect();
        let last = |s: &str| {
            s.rsplit(|c: char| !c.is_ascii_digit())
                .find(|t| !t.is_empty())
                .and_then(|t| t.parse::<u32>().ok())
        };
        let (from, to) = (
            last(head[0]).ok_or("반복 시작")?,
            last(head.get(1).ok_or("반복 조건")?).ok_or("반복 조건")?,
        );
        let body = &block[open + 1..close];
        for i in from..to {
            let mut text = String::new();
            let mut tail = body;
            while let Some(k) = tail.find('[') {
                let inner = &tail[k + 1..];
                text.push_str(&tail[..=k]);
                tail = inner;
                let index = inner.trim_start();
                if let Some(after) = index.strip_prefix('i')
                    && after.trim_start().starts_with(']')
                {
                    text.push_str(&format!(" {i} "));
                    tail = after.trim_start();
                }
            }
            text.push_str(tail);
            out.push_str(&text.replace("UNROLLED_LOOP_INDEX", &i.to_string()));
        }
        rest = &rest[end + "#pragma unroll_loop_end".len()..];
    }
    out.push_str(rest);
    Ok(out)
}

const VERTEX_INPUTS: &str = "
uniform mat4 modelMatrix;
uniform mat4 modelViewMatrix;
uniform mat4 projectionMatrix;
uniform mat4 viewMatrix;
uniform mat3 normalMatrix;
uniform vec3 cameraPosition;
uniform bool isOrthographic;
#ifdef USE_INSTANCING
attribute mat4 instanceMatrix;
#endif
#ifdef USE_INSTANCING_COLOR
attribute vec3 instanceColor;
#endif
#ifdef USE_INSTANCING_MORPH
uniform sampler2D morphTexture;
#endif
attribute vec3 position;
attribute vec3 normal;
attribute vec2 uv;
#ifdef USE_UV1
attribute vec2 uv1;
#endif
#ifdef USE_UV2
attribute vec2 uv2;
#endif
#ifdef USE_UV3
attribute vec2 uv3;
#endif
#if defined( USE_COLOR_ALPHA )
attribute vec4 color;
#elif defined( USE_COLOR )
attribute vec3 color;
#endif
";

/// 번역기에 넣을 최종 GLSL 한 쌍.
pub fn assemble(p: &Params, source: &Source) -> Result<(String, String), String> {
    let mut common = vec![
        "HIGH_PRECISION".to_string(),
        format!("SHADER_TYPE {}", p.kind),
    ];
    for (name, value) in &source.defines {
        match value {
            serde_json::Value::Bool(false) => {}
            serde_json::Value::String(s) => common.push(format!("{name} {s}")),
            v => common.push(format!("{name} {v}")),
        }
    }
    let mut on = |yes: bool, name: &str| {
        if yes {
            common.push(name.into());
        }
    };
    on(p.fog, "USE_FOG");
    on(p.fog, "FOG_EXP2");
    on(p.environment, "USE_ENVMAP");
    on(p.environment, "ENVMAP_MODE_REFLECTION");
    on(p.alphas, "USE_COLOR_ALPHA");
    on(p.points_uv, "USE_POINTS_UV");
    on(p.flat, "FLAT_SHADED");
    on(p.double, "DOUBLE_SIDED");
    on(p.flip, "FLIP_SIDED");
    on(p.shadows, "USE_SHADOWMAP");
    on(p.shadows, "SHADOWMAP_TYPE_PCF");
    let mut channels = [false; 4];
    for (map, channel) in &p.maps {
        let name = match map.as_str() {
            "normalMap" => {
                common.push("USE_NORMALMAP_TANGENTSPACE".into());
                "NORMALMAP"
            }
            "map" => "MAP",
            "alphaMap" => "ALPHAMAP",
            "lightMap" => "LIGHTMAP",
            "aoMap" => "AOMAP",
            "bumpMap" => "BUMPMAP",
            "emissiveMap" => "EMISSIVEMAP",
            "metalnessMap" => "METALNESSMAP",
            "roughnessMap" => "ROUGHNESSMAP",
            "displacementMap" => "DISPLACEMENTMAP",
            other => return Err(format!("지원하지 않는 맵 {other}")),
        };
        common.push(format!("USE_{name}"));
        let uv = if *channel == 0 {
            "uv".to_string()
        } else {
            format!("uv{channel}")
        };
        common.push(format!("{name}_UV {uv}"));
        channels[(*channel).min(3) as usize] = true;
    }
    for (k, used) in channels.iter().enumerate().skip(1) {
        if *used {
            common.push(format!("USE_UV{k}"));
        }
    }
    let common: String = common.iter().map(|d| format!("#define {d}\n")).collect();

    let mut vertex = String::from(
        "#define attribute in\n#define varying out\n#define texture2D texture\n",
    ) + &common;
    let mut on = |yes: bool, name: &str| {
        if yes {
            vertex += &format!("#define {name}\n");
        }
    };
    on(p.instancing, "USE_INSTANCING");
    on(p.instance_color, "USE_INSTANCING_COLOR");
    on(p.instance_morph, "USE_INSTANCING_MORPH");
    on(p.normals, "HAS_NORMAL");
    on(p.colors, "USE_COLOR");
    on(p.size_attenuation, "USE_SIZEATTENUATION");
    if let Some((count, stride)) = p.morph {
        on(true, "USE_MORPHTARGETS");
        on(stride >= 2 && !p.flat, "USE_MORPHNORMALS");
        on(stride >= 3, "USE_MORPHCOLORS");
        on(true, &format!("MORPHTARGETS_TEXTURE_STRIDE {stride}"));
        on(true, &format!("MORPHTARGETS_COUNT {count}"));
    }
    vertex += VERTEX_INPUTS;

    let mut fragment = String::from(
        "#define varying in
layout(location = 0) out highp vec4 pc_fragColor;
#define gl_FragColor pc_fragColor
#define gl_FragDepthEXT gl_FragDepth
#define texture2D texture
#define textureCube texture
#define texture2DProj textureProj
#define texture2DLodEXT textureLod
#define texture2DProjLodEXT textureProjLod
#define textureCubeLodEXT textureLod
#define texture2DGradEXT textureGrad
#define texture2DProjGradEXT textureProjGrad
#define textureCubeGradEXT textureGrad
",
    ) + &common;
    let mut on = |yes: bool, name: &str| {
        if yes {
            fragment += &format!("#define {name}\n");
        }
    };
    if p.environment {
        on(true, "ENVMAP_TYPE_PMREM");
        // Standard 재질에는 combine이 없고 나머지는 기본값이 곱하기다.
        on(p.kind.contains("Standard") || p.kind.contains("Physical"), "ENVMAP_BLENDING_NONE");
        on(p.kind.contains("Lambert") || p.kind.contains("Phong"), "ENVMAP_BLENDING_MULTIPLY");
        // three.js는 환경맵의 크기를 상수로 적는다. 그러면 크기가 다른 환경맵으로 바뀌는 갱구에서
        // 보이는 재질이 모두 새 셰이더가 되므로 유니폼으로 받는다.
        on(true, "ENVMAP_MAX_LOD web_envMapMaxLod");
    }
    on(super::lean::fits(p), "SEOUL_LEAN");
    on(p.alpha_test, "USE_ALPHATEST");
    on(p.colors || p.instance_color, "USE_COLOR");
    on(p.opaque, "OPAQUE");
    let sky = p.kind == "BackgroundCubeMaterial";
    on(sky, "USE_ENVMAP");
    on(sky, "ENVMAP_TYPE_CUBE");
    if let Some(n) = p.depth_packing {
        on(true, &format!("DEPTH_PACKING {n}"));
    }
    if p.environment {
        fragment += "uniform float web_envMapMaxLod;\n";
    }
    fragment += "uniform mat4 viewMatrix;\nuniform vec3 cameraPosition;\nuniform bool isOrthographic;\n";
    resolve(&LIBRARY.chunks["colorspace_pars_fragment"], &mut fragment)?;
    fragment += &format!(
        "vec4 linearToOutputTexel( vec4 value ) {{ return {}( value ); }}\n",
        if p.srgb_output {
            "sRGBTransferOETF"
        } else {
            "LinearTransferOETF"
        }
    );
    fragment += "float luminance( const in vec3 rgb ) {
const vec3 weights = vec3( 0.2126, 0.7152, 0.0722 );
return dot( weights, rgb );
}
";
    if p.coach {
        // WebGL은 정규화하지 않은 바이트를 실수로 바꿔 읽지만 Metal에는 그런 형식이 없다.
        let body = source.vertex.replace(
            "attribute vec4 railFinish;",
            "attribute uvec4 railFinishBytes;\n#define railFinish vec4( railFinishBytes )\n",
        );
        resolve(&body, &mut vertex)?;
    } else {
        resolve(&source.vertex, &mut vertex)?;
    }
    resolve(&source.fragment, &mut fragment)?;
    // 빛이 닿지 않는 화소에서는 조명의 색이 정확히 0이라 더할 것이 없다. 역의 등과 전조등은 거의 모든
    // 화소에 닿지 않으므로, 건너뛰면 그림은 그대로이고 반사 계산이 크게 준다.
    let fragment = fragment.replace("RE_Direct( directLight,", "if ( directLight.visible ) RE_Direct( directLight,");
    Ok((
        unroll(&counts(vertex, &p.lights))?,
        unroll(&counts(fragment, &p.lights))?,
    ))
}

#[cfg(test)]
mod tests {
    use super::{super::glsl::translate, *};

    #[test]
    fn lights_that_do_not_reach_a_pixel_cost_nothing() {
        let (_, fragment) = assemble(&standard(), &LIBRARY.library["MeshStandardMaterial"]).unwrap();
        let calls = fragment.matches("RE_Direct( directLight,").count();
        assert_eq!(calls, 8);
        assert_eq!(fragment.matches("if ( directLight.visible ) RE_Direct( directLight,").count(), calls);
    }

    fn standard() -> Params {
        Params {
            kind: "MeshStandardMaterial".into(),
            fog: true,
            environment: true,
            normals: true,
            double: true,
            shadows: true,
            opaque: true,
            lights: Lights {
                directional: 1,
                spot: 2,
                point: 5,
                hemisphere: 1,
                directional_shadows: 1,
                spot_shadows: 1,
            },
            ..Default::default()
        }
    }

    fn build(p: &Params, s: &Source) -> super::super::glsl::Program {
        let (v, f) = assemble(p, s).unwrap();
        translate(&v, &f).unwrap_or_else(|e| panic!("{}: {e}", p.kind))
    }

    /// 화질 낮음은 해의 그림자가 없는 변형을 쓴다. 넓은 면의 얼룩도 거기서 빠진다.
    #[test]
    fn stains_go_with_the_shadow_of_the_sun() {
        let source = &LIBRARY.library["MeshStandardMaterial"];
        let has = |p: &Params| build(p, source).blocks.iter().any(|b| b.slots.contains_key("groundStain"));
        let mut p = standard();
        assert!(has(&p));
        p.lights.directional_shadows = 0;
        assert!(!has(&p));
    }

    /// 줄눈의 때는 무늬가 있을 때만, 부재 끝의 녹은 크기를 아는 재질에서만 셈한다. 화질 낮음에서는 모두 빠진다.
    #[test]
    fn grime_goes_only_where_its_parts_are_known() {
        let plain = LIBRARY.library["MeshStandardMaterial"].clone();
        let moulded = patched("MeshStandardMaterial", "built-surface-v1").unwrap();
        let mapped = Params { maps: vec![("map".into(), 0)], ..standard() };
        let boxes = Params { instancing: true, instance_color: true, ..standard() };
        for (p, source) in [(&standard(), &plain), (&mapped, &plain), (&boxes, &moulded)] {
            let has = |p: &Params| build(p, source).blocks.iter().any(|b| b.slots.contains_key("groundGrime"));
            assert!(has(p) && !has(&p.clone().without_shadows()));
        }
        // 무늬를 스스로 읽는 재질도 옮겨진다.
        let own = patched("MeshStandardMaterial", "Street paving").unwrap();
        build(&Params { colors: true, instancing: true, ..mapped }, &own);
    }

    #[test]
    fn standard_variants_translate() {
        let source = &LIBRARY.library["MeshStandardMaterial"];
        let plain = build(&standard(), source);
        assert!(plain.attributes.iter().any(|a| a.name == "position"));
        assert!(plain.blocks[0].slots.contains_key("directionalLights[0].color"));
        assert!(plain.blocks[0].slots.contains_key("pointLights[4].position"));
        assert!(plain.textures.iter().any(|t| t.name == "spotShadowMap_0"));
        let rich = build(
            &Params {
                instancing: true,
                instance_color: true,
                colors: true,
                alpha_test: true,
                morph: Some((3, 2)),
                maps: ["map", "normalMap", "roughnessMap", "emissiveMap"]
                    .map(|m| (m.to_string(), 0))
                    .to_vec(),
                ..standard()
            },
            source,
        );
        let matrix = rich.attributes.iter().find(|a| a.name == "instanceMatrix").unwrap();
        assert_eq!((matrix.columns, matrix.components), (4, 4));
        assert!(rich.textures.iter().any(|t| t.name == "morphTargetsTexture"));
    }

    #[test]
    fn patched_shaders_are_found_by_kind_and_name() {
        let body = patched("MeshStandardMaterial", "river-skyline").unwrap();
        assert_eq!(body.vertex, LIBRARY.library["MeshStandardMaterial"].vertex);
        assert_ne!(body.fragment, patched("MeshBasicMaterial", "river-skyline").unwrap().fragment);
        assert!(patched("MeshBasicMaterial", "seoul-ballast").is_none());
    }

    /// HDR을 끈 화면은 넘치는 밝기를 셈하지 않는다.
    #[test]
    fn only_the_wide_picture_goes_beyond_white() {
        let made = |name: &str| build(&Params::film(name), &FILM[name]);
        let peak = |name: &str| made(name).blocks.iter().any(|b| b.slots.contains_key("peak"));
        assert!(peak("composite-wide") && !peak("composite"));
        assert!(made("composite-wide").fragment.contains("beyond") && !made("composite").fragment.contains("beyond"));
    }

    /// 그늘을 그리지 않아도 하늘을 깊이로 가린다. 가리지 않으면 운전대와 레일에 비친 해도 흰색을 넘는다.
    #[test]
    fn only_the_sun_in_the_sky_goes_beyond_white() {
        let made = |name: &str| build(&Params::film(name), &FILM[name]);
        for (name, wide) in [("composite", false), ("shade", false), ("composite-wide", true), ("composite-wide-grown", true)] {
            assert_eq!(made(name).textures.iter().any(|t| t.name == "zMap"), wide, "{name}");
        }
        // 그늘 그림의 깊이는 50 m에서 멈춘다. 그것으로 가리면 45 m 너머의 레일과 차창도 하늘이 된다.
        let text = include_str!("glsl/composite.frag");
        assert_eq!(text.matches("float sky=step(1.,textureLod(zMap,").count(), text.matches("float sky=").count());
    }

    /// 시간 방식으로 늘리는 화면만 따로 읽는 것이 있다. 그늘은 톤 곡선과 디더 앞에서 멈춘다.
    #[test]
    fn the_scene_is_shaded_before_it_is_enlarged() {
        let made = |name: &str| build(&Params::film(name), &FILM[name]);
        let reads = |name: &str, map: &str| made(name).textures.iter().any(|t| t.name == map);
        assert!(reads("composite-wide-grown", "mark") && !reads("composite-wide", "mark") && !reads("composite", "mark"));
        assert!(reads("shade", "occlusionMap") && !reads("shade", "halo"));
        let slot = |name: &str| made("shade").blocks.iter().any(|b| b.slots.contains_key(name));
        assert!(slot("exposure") && !slot("daylight"));
    }

    /// 틈의 그늘은 끝나는 거리에서 0이 된다. 뚝 끊기면 그 거리를 지나는 것이 모두 한 장 사이에 어두워진다.
    #[test]
    fn contact_shade_fades_out_before_its_last_metre() {
        let text = include_str!("glsl/occlusion.frag");
        let last = text.split_once("if(a>").and_then(|(_, t)| t.split_once(")return 1.;")).expect("the last metre").0;
        assert!(text.contains(&format!(",1.,smoothstep(20.,{last},a));")), "{last}");
        build(&Params::film("occlusion"), &FILM["occlusion"]);
    }

    /// 앞의 기둥 뒤로 보이는 바닥에는 테가 없고, 레일 옆과 구석의 그늘은 그대로다. 길이는 모두 m다.
    #[test]
    fn contact_shade_leaves_no_rim_behind_what_stands_in_front() {
        let text = include_str!("glsl/occlusion.frag");
        let between = |head: &str, tail: &str| text.split_once(head).and_then(|(_, t)| t.split_once(tail)).unwrap_or_else(|| panic!("{head}")).0;
        let number = |v: &str| format!("0{v}").parse::<f64>().unwrap();
        let least = number(between("float front=max(pos,neg)/max(a,", ")"));
        let (start, end) = between("dist))*(1.-smoothstep(", ",front));").split_once(',').unwrap();
        let (start, end) = (number(start), number(end));
        // `front`만큼 앞에 걸린 짝에서, `away`에 있는 자리의 그늘이 남는 몫.
        let kept = |front: f64, away: f64| {
            let t = ((front / away.max(least) - start) / (end - start)).clamp(0., 1.);
            1. - t * t * (3. - 2. * t)
        };
        // 3 m 앞의 손잡이와 6 m의 바닥, 2 m 앞의 기둥과 4 m의 벽.
        assert_eq!((kept(3., 6.), kept(2., 4.)), (0., 0.));
        for away in [1., 3., 6., 12., 20., 40.] {
            // 한쪽만 가린 짝은 .48 m에서 이미 그늘이 없으므로 그 안은 전과 같다.
            assert_eq!(kept(0.48, away), 1., "{away}");
            // 2.7 m 높이의 눈에 높이 17 cm의 레일이 앞서는 만큼.
            assert_eq!(kept(0.17 / 2.7 * away, away), 1., "{away}");
        }
    }

    #[test]
    fn weather_and_wet_ground_translate() {
        let custom = Params {
            kind: "ShaderMaterial".into(),
            ..Default::default()
        };
        for (name, source) in &*WEATHER {
            let made = build(&Params { instancing: *name == "weather-field", ..custom.clone() }, source);
            assert!(made.blocks[1].slots.contains_key("seconds"), "{name}");
        }
        // Everything the rain and snow cover, by the names of its materials.
        for name in ["Street paving", "Street markings", "Sidewalk pavers", "seoul-terrain", "seoul-canopy", "seoul-blocks-day-v5", "seoul-blocks-lit-v5"] {
            let (_, made) = source("MeshStandardMaterial", &format!("{name}-weather-0.62")).unwrap();
            // The walls also have the light of the windows.
            let maps = if name.starts_with("seoul-blocks") { &["map", "emissiveMap"][..] } else { &["map"] };
            let maps = maps.iter().map(|m| (m.to_string(), 0)).collect();
            let p = Params { maps, colors: true, instancing: name.starts_with('S'), ..standard() };
            assert!(assemble(&p, &made).unwrap().1.contains("1.0 - max( polish, mirrored )"), "{name}");
            assert!(build(&p, &made).blocks[1].slots.contains_key("precipitation"), "{name}");
        }
        for name in ["seoul-terrain", "seoul-canopy"] {
            let (_, made) = source("MeshStandardMaterial", name).unwrap();
            let p = Params { maps: vec![("map".into(), 0)], colors: true, ..standard() };
            assert!(build(&p, &made).blocks[1].slots.contains_key("season"), "{name}");
        }
        let wet = COVER.patch(&LIBRARY.library["MeshStandardMaterial"], 0.7);
        assert!(wet.fragment.contains("0.700") && !wet.fragment.contains("WEIGHT"));
        assert!(build(&standard(), &wet).blocks[1].slots.contains_key("precipitation"));
    }

    #[test]
    fn every_library_and_film_pass_translates() {
        let p = Params {
            kind: "ShaderMaterial".into(),
            ..Default::default()
        };
        let passes = FILM.values().chain(LIBRARY.pmrem.values());
        for source in passes.chain([&LIBRARY.sky]) {
            build(&p, source);
        }
        let dots = Params {
            kind: "PointsMaterial".into(),
            colors: true,
            fog: true,
            ..Default::default()
        };
        let dots = build(&dots, &LIBRARY.library["PointsMaterial"]);
        assert!(dots.points && dots.blocks[0].slots.contains_key("web_viewport"));
        for kind in ["MeshBasicMaterial", "MeshLambertMaterial", "MeshDepthMaterial", "BackgroundCubeMaterial"] {
            let p = Params {
                kind: kind.into(),
                depth_packing: (kind == "MeshDepthMaterial").then_some(3200),
                environment: kind.contains("Lambert"),
                ..standard()
            };
            build(&p, &LIBRARY.library[kind]);
        }
    }
}

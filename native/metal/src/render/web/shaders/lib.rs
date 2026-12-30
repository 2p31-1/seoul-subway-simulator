//! 웹의 셰이더를 조립해 WGSL로 옮긴다. `seoul-render`의 빌드 스크립트가 늘 쓰는 변형을 미리
//! 옮겨 앱에 넣고, 앱은 그 목록에 없는 변형만 실행 중에 같은 함수로 옮긴다.
pub mod glsl;
mod cars;
mod clipped;
mod lean;
mod look;
pub mod program;
pub mod rider;
mod season;
pub mod skins;
mod trains;
mod wet;

/// 광택 있는 면에 주변을 비추는 두 단계. 웹에는 없어 처음부터 WGSL로 쓴다.
pub const GLOSS: &str = include_str!("gloss.wgsl");
/// 고른 바닥만 뒤집어 그린 그림에서 읽는 첫 단계. 나머지는 [`GLOSS`]의 `trace`가 그대로 찾는다.
pub fn planar() -> String {
    let entry = "@fragment fn trace(@builtin(position) pixel: vec4f) -> @location(0) vec4f {";
    look::swap(GLOSS, entry, "fn trace(pixel: vec4f) -> vec4f {") + "\n" + include_str!("planar.wgsl")
}
/// 짧은 광선으로 구하는 구석의 그늘. 광선을 켠 때에만 컴파일한다.
pub const RAYS: &str = include_str!("rays.wgsl");
/// 광선으로도 비칠 것을 찾는 광택. [`GLOSS`]의 단계를 그대로 쓰되 열차의 옆면에도 광택을 주고, 화면에서 찾지
/// 못한 화소에서만 광선을 쏜다. 광선을 켠 때에만 컴파일한다.
pub fn mirror() -> String {
    let edits = [
        ("@fragment fn trace(@builtin(position) pixel: vec4f) -> @location(0) vec4f {", "fn seek(pixel: vec4f) -> vec4f {"),
        ("let gloss = 1. - textureLoad(image, at, 0).a;", "let gloss = sheen(at);"),
        ("let gloss = 1. - here;", "let gloss = sheen(vec2i(pixel) * 2);"),
        ("let gloss = 1. - here.a;", "let gloss = sheen(at);"),
    ];
    let search = edits.iter().fold(GLOSS.to_string(), |text, (from, to)| look::swap(&text, from, to));
    let floor = look::swap(include_str!("planar.wgsl"), "if gloss < .02 { return vec4f(0.); }", "if gloss < .02 { return trace(pixel); }");
    ["enable wgpu_ray_query;", &search, &floor, include_str!("mirror.wgsl")].join("\n")
}
/// 물체의 평균색을 뽑는 점.
pub const TINT: &str = include_str!("tint.wgsl");
/// 비와 눈에 젖은 앞유리. 이것도 웹에는 없다.
pub const WINDSCREEN: &str = include_str!("windscreen.wgsl");
/// 공기에 드러나는 전조등의 빛줄기. 이것도 웹에는 없다.
pub const SHAFTS: &str = include_str!("shafts.wgsl");
/// 움직임 흐림. 이것도 웹에는 없다.
pub const BLUR: &str = include_str!("blur.wgsl");

use program::{FILM, LIBRARY, Params, Source, assemble};

/// 변형의 GLSL을 조립해 번역한다.
pub fn translate(params: &Params, key: &str, source: &Source) -> Result<glsl::Program, String> {
    let (mut vertex, mut fragment) = assemble(params, source)?;
    if let Some(skin) = skins::find(key) {
        (skin.patch)(&mut vertex, &mut fragment);
    }
    let made = if params.sharp { glsl::sharpened(&vertex, &follow(&fragment)) } else { glsl::translate(&vertex, &fragment) };
    made.map_err(|e| format!("{} {key} {}: {e}", params.kind, params.name))
}

/// 먼 밉에서 옅어진 잎과 머리카락을 밉의 단계만큼 되살리는 셈. 치우친 밉을 읽으면 이것도 그 밉을 따라야 한다.
fn follow(fragment: &str) -> String {
    const LEVELS: [&str; 2] = ["log2(max(length(dFdx(texel)),length(dFdy(texel))))", "log2( max( riderTexel.x, riderTexel.y ) )"];
    LEVELS.iter().fold(fragment.to_string(), |text, level| text.replace(level, &format!("{level} + {}", glsl::SHARP)))
}

/// 미리 옮긴 셰이더를 찾는 값. 원문이 달라지면 값도 달라진다.
pub fn name(params: &Params, origin: u64) -> u64 {
    program::hash(&[&serde_json::to_string(params).expect("shader variant"), &origin.to_string()])
}

/// 변형의 원문과 그것을 구별하는 값. 이름으로 찾을 수 없으면 `None`이다.
pub fn named(params: &Params, key: &str) -> Option<(u64, Source)> {
    if key.is_empty()
        && let Some((_, source)) = passes().into_iter().find(|p| p.0 == *params)
    {
        return Some((0, source.clone()));
    }
    let (from, source) = program::source(&params.kind, key)?;
    Some((program::origin(from, &source), source))
}

/// 재질과 상관없이 늘 쓰는 셰이더: 하늘, 환경맵 필터, 후처리.
pub fn passes() -> Vec<(Params, &'static Source)> {
    let film = FILM.iter().filter(|(name, _)| **name != "dissolve").map(|(name, s)| (Params::film(name), s));
    let filters = LIBRARY.pmrem.iter().map(|(name, s)| (Params::faces(name), s));
    let mut out: Vec<_> = film.chain(filters).collect();
    out.push((Params::faces("CubemapFromEquirect"), &LIBRARY.sky));
    out.push((Params::faces("Station radiance"), &FILM["dissolve"]));
    out.push((Params::background(), &LIBRARY.library["BackgroundCubeMaterial"]));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_fades_with_the_level_follows_the_sharper_one() {
        for name in ["seoul-leaves", "seoul-twigs", "rider-hair"] {
            let source = program::patched("MeshStandardMaterial", name).unwrap();
            assert_eq!(follow(&source.fragment).matches(glsl::SHARP).count(), 1, "{name}");
        }
    }
}

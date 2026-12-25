//! 자동 번역이 웹과 맞지 않는 재질을 키별로 고치는 자리.
//!
//! 재질 셰이더는 웹의 GLSL을 그대로 번역해 쓴다(`render/web/shaders/glsl.rs`). 번역 결과가
//! 화면에서 다르게 나오는 재질만 여기에 등록한다. 각 분야는 자기 파일에
//! `pub const SKINS: &[Skin]`을 두고 아래 `ALL`에 한 줄을 더한다.

pub struct Skin {
    /// 웹의 `customProgramCacheKey()`. `ShaderMaterial`은 `shader:이름`이다.
    pub key: &'static str,
    /// 번역하기 전의 GLSL을 고친다. `#include`와 `#define`을 푼 뒤의 최종 소스다.
    pub patch: fn(vertex: &mut String, fragment: &mut String),
}

const ALL: &[&[Skin]] = &[super::cars::SKINS, super::trains::SKINS];

pub fn find(key: &str) -> Option<&'static Skin> {
    ALL.iter().flat_map(|s| s.iter()).find(|s| s.key == key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_is_registered_once() {
        let mut keys: Vec<_> = ALL.iter().flat_map(|s| s.iter()).map(|s| s.key).collect();
        let count = keys.len();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), count);
    }
}

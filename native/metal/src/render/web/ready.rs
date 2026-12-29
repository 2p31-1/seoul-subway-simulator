//! 빌드 때 WGSL로 옮겨 둔 셰이더. 앱에는 `build.rs`가 만든 묶음이 들어 있고 여기서는 푼다.
//! 목록에 없는 변형만 실행 중에 옮긴다.
use super::{glsl, program::{Params, Source}};
use std::{
    io::Read,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

const INDEX: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/shaders.index"));
const DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/shaders.bin"));

/// 실행 중에 옮긴 변형의 수. 늘 0에 가까워야 한다.
pub static TRANSLATED: AtomicUsize = AtomicUsize::new(0);

/// 앱에 든 묶음을 구별하는 값. 색인에 원문의 해시와 옮긴 글의 길이가 있다.
pub fn digest() -> u64 {
    use std::hash::{DefaultHasher, Hasher};
    let mut h = DefaultHasher::new();
    h.write(INDEX);
    h.finish()
}

pub fn find(params: &Params, origin: u64) -> Option<glsl::Program> {
    // 무게중심 좌표가 없는 기기에서는 셰이더가 다르다.
    if !glsl::SEPARATE.load(Relaxed) {
        return None;
    }
    let entries = INDEX.as_chunks::<16>().0;
    let name = seoul_shaders::name(params, origin);
    let at = entries.binary_search_by_key(&name, |e| u64::from_le_bytes(*e.first_chunk().unwrap())).ok()?;
    let word = |k: usize| u32::from_le_bytes(*entries[at][k..].first_chunk().unwrap()) as usize;
    let mut text = vec![];
    let mut pack = flate2::read::DeflateDecoder::new(&DATA[word(8)..][..word(12)]);
    pack.read_to_end(&mut text).expect("packed shader");
    Some(serde_json::from_slice(&text).expect("packed shader"))
}

/// 옮겨 둔 것을 꺼내고, 없으면 지금 옮긴다.
pub fn translate(params: &Params, key: &str, origin: u64, source: &Source) -> Result<glsl::Program, String> {
    if let Some(program) = find(params, origin) {
        return Ok(program);
    }
    // 치우친 짝은 켠 뒤에 그리는 스레드 밖에서만 옮기므로 세지 않는다.
    if !params.sharp {
        TRANSLATED.fetch_add(1, Relaxed);
    }
    seoul_shaders::translate(params, key, source)
}

#[cfg(test)]
mod tests {
    use super::*;
    use seoul_shaders::passes;

    #[test]
    fn packed_shaders_are_what_the_translator_makes_now() {
        let passes = passes().into_iter().map(|(params, source)| (params, String::new(), 0, source.clone()));
        let mut checked = 0;
        use super::super::warm::{Origin, order};
        let lists = [(Origin::Native, false), (Origin::Native, true), (Origin::Packets, false), (Origin::Packets, true)];
        let listed = lists.into_iter().flat_map(|(from, low)| order(from, low)).flatten().map(|e| {
            let (origin, source) = seoul_shaders::named(&e.params, &e.key).unwrap();
            (e.params, e.key, origin, source)
        });
        for (params, key, origin, source) in passes.chain(listed) {
            let packed = find(&params, origin).unwrap_or_else(|| panic!("{} {key}", params.kind));
            let made = seoul_shaders::translate(&params, &key, &source).unwrap();
            assert_eq!(format!("{packed:?}"), format!("{made:?}"));
            checked += 1;
        }
        assert!(checked > 150);
    }
}

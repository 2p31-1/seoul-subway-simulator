//! 웹이 이름으로 부르는 재질이 앱에도 모두 있는지 원본 글에서 견준다. 웹에만
//! 있는 이름은 앱에서 그 자리를 만들 때 멈추게 한다. 그 자리에서 정말 등록되는지는
//! every_place.rs가 장면을 만들어 본다.
#![cfg(feature = "oracle")]
use seoul_port::material::Surfaces;
use seoul_port::scene::platform_finish::{FINISH_KEYS, finish_materials};
use std::collections::BTreeMap;
use std::path::Path;

fn sources(dir: &Path, kind: &str, out: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, kind, out);
        } else if path.extension().is_some_and(|e| e == kind) {
            out.push((path.display().to_string(), std::fs::read_to_string(&path).unwrap()));
        }
    }
}

#[test]
fn every_named_material_of_the_web_is_in_the_app() {
    let port = Path::new(env!("CARGO_MANIFEST_DIR"));
    let (mut web, mut app) = (vec![], vec![]);
    sources(&port.join("../../../../src/scene"), "ts", &mut web);
    sources(&port.join("scene"), "rs", &mut app);
    let mut names = BTreeMap::new();
    for (file, text) in &web {
        for call in ["kit.set('", "kit.has('", "kit.material('", "kit.sign('"] {
            for part in text.split(call).skip(1) {
                let name = part.split('\'').next().unwrap();
                // 끝이 '-'인 것은 뒤에 번호를 붙이는 앞부분이다.
                if !name.ends_with('-') {
                    names.entry(name).or_insert(file);
                }
            }
        }
    }
    assert!(names.len() > 40, "only {} names found", names.len());
    let known = |name: &str| app.iter().any(|(_, text)| text.contains(&format!("\"{name}\"")));
    let missing: Vec<_> = names.into_iter().filter(|(name, _)| !known(name)).collect();
    assert!(missing.is_empty(), "not in the app: {missing:#?}");
}

/// 마감된 승강장보다 먼저 만드는 곳도 이 목록을 보고 재질을 찾는다.
#[test]
fn finish_keys_name_every_finish_material() {
    let kit = Surfaces::default();
    let before = kit.names();
    finish_materials(&kit);
    let mut made: Vec<_> = kit.names().into_iter().filter(|name| !before.contains(name)).collect();
    made.retain(|name| !FINISH_KEYS.contains(&seoul_port::material::mat(name)));
    assert!(made.is_empty(), "add to FINISH_KEYS: {made:?}");
    assert!(FINISH_KEYS.iter().all(|key| kit.has(*key)));
}

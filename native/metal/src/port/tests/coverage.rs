//! 38개 계통의 기준 위치마다 선로 칸과 역을 만들어 PMD1로 쓴다.
//! 웹과의 비교는 scripts/port/coverage-parts.mjs가 한다. 부르는 순서도 거기에 있다.
//! 자료가 있어야 하므로 평소에는 건너뛴 시험(ignored)으로 센다.
#![cfg(feature = "oracle")]
use seoul_port::material::Surfaces;
use seoul_port::model::Model;
use seoul_port::{oracle, pmd, scene};
use std::panic::{AssertUnwindSafe, catch_unwind};

#[test]
#[ignore = "needs PORT_PARTS"]
fn parts_at_every_input() {
    let dir = std::path::PathBuf::from(std::env::var_os("PORT_PARTS").expect("PORT_PARTS=<coverage-parts.mjs cases가 만든 폴더>"));
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|f| f.unwrap().path()).filter(|f| f.extension().is_some_and(|e| e == "case")).collect();
    files.sort();
    assert!(!files.is_empty(), "{}에 사례가 없음", dir.display());
    let mut failed = vec![];
    let mut seconds = 0.;
    for file in &files {
        let bytes = std::fs::read(file).unwrap();
        let case = oracle::read(&mut bytes.as_slice());
        let id = case["id"].text();
        let made = catch_unwind(AssertUnwindSafe(|| {
            let course = oracle::joined(&case["input"]);
            let kit = Surfaces::open();
            // 도시가 싣는 나무 재질. 갱구와 선로변이 이것이 있는지에 따라 나무를 심는다.
            scene::seoul_facades::load_seoul_trees(&kit);
            let start = std::time::Instant::now();
            let mut track = Model::default();
            for cell in case["cells"].list() {
                track.append(0, scene::way::track_section(&course, &kit, cell[0].num(), cell[1].num()).model);
            }
            seconds += start.elapsed().as_secs_f64();
            pmd::dump(id, "track", None, &track, &kit);
        }));
        if made.is_err() {
            failed.push(id.to_string());
        }
    }
    println!("{}개 입력, 선로 칸 하나에 평균 {:.2} ms", files.len(), seconds * 1000. / (files.len().max(1) * 3) as f64);
    assert!(failed.is_empty(), "만들지 못한 입력 {}개: {failed:?}", failed.len());
}

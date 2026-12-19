// The usual shaders, translated at build time. The application only unpacks
// them. See warm.rs for where the list comes from.
use flate2::{Compression, write::DeflateEncoder};
use seoul_shaders::{name, named, passes, program, translate};
use std::{io::Write, path::Path, sync::Mutex};

#[derive(serde::Deserialize)]
struct Entry {
    params: program::Params,
    key: String,
}

fn main() {
    let mut list: Vec<Entry> = vec![];
    for file in ["warm.json", "warm-web.json"] {
        println!("cargo:rerun-if-changed={file}");
        list.extend(serde_json::from_slice::<Vec<Entry>>(&std::fs::read(file).unwrap()).expect(file));
    }
    let mut jobs: Vec<(program::Params, String, u64, program::Source)> = vec![];
    for e in list {
        let (origin, source) = named(&e.params, &e.key).unwrap_or_else(|| panic!("{} {}", e.params.kind, e.key));
        for params in [e.params.clone(), e.params.without_shadows()] {
            jobs.push((params, e.key.clone(), origin, source.clone()));
        }
    }
    jobs.extend(passes().into_iter().map(|(params, source)| (params, String::new(), 0, source.clone())));
    jobs.sort_by_key(|j| name(&j.0, j.2));
    jobs.dedup_by_key(|j| name(&j.0, j.2));

    let queue = Mutex::new(jobs.iter());
    let made = Mutex::new(vec![]);
    let workers = std::env::var("NUM_JOBS").ok().and_then(|n| n.parse().ok()).unwrap_or(4);
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                loop {
                    let next = queue.lock().unwrap().next();
                    let Some((params, key, origin, source)) = next else {
                        return;
                    };
                    let program = translate(params, key, source).unwrap();
                    let mut pack = DeflateEncoder::new(vec![], Compression::best());
                    pack.write_all(&serde_json::to_vec(&program).unwrap()).unwrap();
                    made.lock().unwrap().push((name(params, *origin), pack.finish().unwrap()));
                }
            });
        }
    });
    let mut made = made.into_inner().unwrap();
    made.sort();
    // Name, start and length of each, in the order of the names.
    let (mut index, mut data) = (vec![], vec![]);
    for (name, pack) in made {
        index.extend(name.to_le_bytes());
        index.extend((data.len() as u32).to_le_bytes());
        index.extend((pack.len() as u32).to_le_bytes());
        data.extend(pack);
    }
    let out = std::env::var("OUT_DIR").unwrap();
    std::fs::write(Path::new(&out).join("shaders.index"), index).unwrap();
    std::fs::write(Path::new(&out).join("shaders.bin"), data).unwrap();
}

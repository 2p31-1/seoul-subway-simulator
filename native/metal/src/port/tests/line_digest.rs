//! 모든 계통의 두 방향에서 선형과 옆 선로, 신호기의 값을 비트까지 적는다. 셈의 차례나 스레드를 바꾼
//! 두 커밋의 것이 한 글자도 다르지 않아야 한다. 모양까지 보는 것은 shape_digest.rs다.
//! `ONLY=K1,K1S OUT=뒤.txt cargo test --release -p seoul-port --test line_digest -- --ignored`
#![cfg(feature = "oracle")]
use seoul_port::course::Course;
use seoul_port::scene::other_lines::{axis, bank, mate_roads, other_roads, rise};
use seoul_port::scene::rail_signals::places::{fans, sites};
use seoul_port::scene::way::{far_siding_at, gap_at, siding_at};
use seoul_port::seoul::network::{Database, departure, seoul_network};
use std::hash::{DefaultHasher, Hasher};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

fn hash(values: impl IntoIterator<Item = f64>) -> u64 {
    let mut h = DefaultHasher::new();
    values.into_iter().for_each(|v| h.write_u64(v.to_bits()));
    h.finish()
}

fn rows(c: &Arc<Course>, name: &str) -> Vec<String> {
    let steps = || (0..(c.length / 5.) as usize + 200).map(|i| i as f64 * 5. - 500.);
    let place = hash(steps().flat_map(|d| {
        let f = c.frame(d);
        [f.x, f.y, f.z, f.dx, f.dz, f.pitch, f.roll, f.flat(3.)]
    }));
    let own = hash(steps().flat_map(|d| [gap_at(c, d), siding_at(c, d), far_siding_at(c, d), c.beside(d)]));
    let mates = hash(steps().flat_map(|d| mate_roads(c, d).map_or([0.; 4], |[a, b]| [a[0], a[1], b[0], b[1]])));
    let beside: Vec<_> = other_roads(c).collect();
    let roads = hash(beside.iter().flat_map(|&(i, [a, z])| {
        let n = ((z - a) / 5.) as usize + 1;
        [a, z].into_iter().chain((0..n).map(move |k| a + k as f64 * 5.).flat_map(move |d| [axis(c, i, d), rise(c, i, d), bank(c, i, d)]))
    }));
    let stops = hash(c.stations.iter().map(|s| s.d));
    vec![format!("{name}\t{}\t역 {} {stops:x}\t선형 {place:x}\t간격 {own:x}\t옆 줄기 {mates:x}\t옆 선로 {} {roads:x}", c.length, c.stations.len(), beside.len())]
}

#[test]
#[ignore = "builds every line both ways"]
fn digest_of_every_line() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    seoul_port::seoul::city::set_source_dir(root);
    let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
    let only = std::env::var("ONLY").ok();
    let mut jobs = vec![];
    for line in seoul_network(&db).iter().filter(|l| only.as_ref().is_none_or(|o| o.split(',').any(|o| o == l.code))) {
        jobs.extend([(line.code.clone(), 1., 0), (line.code.clone(), -1., line.stops.len() - 1)]);
    }
    let next = AtomicUsize::new(0);
    let work = || {
        let mut out = vec![];
        while let Some((key, dir, from)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let (plan, tracks) = departure(&db, key, *from, *dir, None, None);
            let c = Arc::new(Course::new(&plan.line, *dir, &tracks));
            let name = format!("{key}\t{dir}");
            out.extend(rows(&c, &name));
            let signs = sites(&c, -1e6, 1e6);
            let text: Vec<String> = signs.iter().map(|s| format!("{s:?}")).collect();
            let mut h = DefaultHasher::new();
            h.write(text.join("\n").as_bytes());
            out.push(format!("{name}\t신호기 {} {:x}\t부채꼴 {:x}", signs.len(), h.finish(), {
                let mut h = DefaultHasher::new();
                h.write(format!("{:?}", fans(&c)).as_bytes());
                h.finish()
            }));
            for (k, o) in c.track.others.iter().chain(&c.track.fork).flat_map(|o| o.courses()).enumerate() {
                out.extend(rows(o, &format!("{name}\t옆 {k} {}", o.line.code)));
            }
        }
        out
    };
    let mut all: Vec<String> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..3).map(|_| s.spawn(work)).collect();
        threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    assert!(!all.is_empty(), "견줄 노선이 없습니다");
    all.sort();
    let text = all.join("\n") + "\n";
    match std::env::var("OUT") {
        Ok(file) => std::fs::write(file, text).unwrap(),
        Err(_) => print!("{text}"),
    }
}

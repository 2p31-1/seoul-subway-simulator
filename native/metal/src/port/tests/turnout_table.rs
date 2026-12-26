//! 본선 분기기의 표와, 그 60 m 앞에서 찍을 운전실 자세를 적는다. 통과와 실패가 없다.
//! 달리는 선로가 갈라지거나 합쳐지는 분기기만 적고, 구내가 놓는 분기기는 들어 있지 않다.
//! 켜진 계통은 그 커밋의 설정을 따른다.
//! `OUT=<폴더> cargo test --release -p seoul-port --test turnout_table -- --nocapture`
use seoul_port::course::Course;
use seoul_port::scene::turnout::{HEAD_WIDTH, Road, rail_centre, switch_geometry, turnouts};
use seoul_port::seoul::network::{Database, departure, seoul_network};
use std::fmt::Write;
use std::path::PathBuf;

/// 분기기의 가까운 끝에서 카메라까지.
const BEFORE: f64 = 60.;

#[test]
fn turnouts_of_the_running_roads() {
    let to = std::env::var_os("OUT").map_or_else(|| std::env::temp_dir().join("turnout-table"), PathBuf::from);
    std::fs::create_dir_all(&to).unwrap();
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/");
    let db = Database::read(&std::fs::read(format!("{root}seoul.json")).unwrap()).unwrap();
    let mut table = String::from("자세\t계통\t방향\t한 지도\t역\t역에서 m\t길이 m\t만나는 쪽\t갈라지는 선로\t역의 옆 선로\t굴\n");
    let mut poses = vec![];
    for line in &seoul_network(&db) {
        let key = line.code.as_str();
        // 9호선 급행은 9호선과 같은 선로를 달린다.
        if key == "K9X" {
            continue;
        }
        for dir in [1., -1.] {
            let (plan, tracks) = departure(&db, key, if dir > 0. { 0 } else { line.stops.len() - 1 }, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let half = rail_centre(c.line.train.gauge);
            let mut rows = vec![];
            for t in turnouts(&c).iter().filter(|t| t.main == Road::Own) {
                let apart = |d: f64| t.branch.at(&c, d) - t.main.at(&c, d);
                // 벌어지지 않는 선로에는 크로싱이 없다.
                if apart(t.end).abs() < 2. * half {
                    let st = c.nearest(t.start);
                    println!("벌어지지 않음: {key} {dir} {} {:+.0} m {t:?} {:.2}", st.stop.name, t.start - st.d, apart(t.end));
                    continue;
                }
                let s = switch_geometry(t.start, t.end, &apart, half * 2. - HEAD_WIDTH);
                rows.push((s.tip.min(s.crossing), (s.crossing - s.tip).abs(), s.dir > 0., t.branch));
            }
            rows.sort_by(|p, q| p.0.total_cmp(&q.0));
            for (n, (near, length, facing, branch)) in rows.into_iter().enumerate() {
                // 자세의 자리는 열차의 가운데다. 운전실은 거기서 반 편성 앞이다.
                let at = (near - BEFORE - c.half_train).max(0.);
                let st = c.nearest(at);
                let way = if dir > 0. { "d" } else { "u" };
                let id = format!("fork60-{}-{way}-{:02}", key.to_lowercase(), n + 1);
                let (name, offset) = (&st.stop.name, at - st.d);
                let from = near - st.d;
                let side = if facing { "텅레일" } else { "크로싱" };
                let _ = writeln!(
                    table,
                    "{id}\t{key}\t{}\t{}\t{name}\t{:.0}\t{length:.0}\t{side}\t{branch:?}\t{}\t{}",
                    if dir > 0. { "하행" } else { "상행" },
                    u8::from(c.line.shared),
                    from,
                    st.siding.as_deref().unwrap_or("-"),
                    u8::from(c.tunnel(near)),
                );
                poses.push(format!(
                    r#"{{"id": "{id}", "route": "{key}", "dir": {dir}, "station": "{name}", "offset": {offset:.0}, "view": "front", "pitch": -5, "time": "12:00", "tags": ["fork60"], "note": "본선 분기기 60 m 앞, {side} 쪽"}}"#
                ));
            }
        }
    }
    std::fs::write(to.join("turnouts.tsv"), &table).unwrap();
    std::fs::write(to.join("poses.json"), format!("[\n{}\n]\n", poses.join(",\n"))).unwrap();
    println!("적은 곳 {}\n{table}\n자세\n{}", to.display(), poses.join(",\n"));
}

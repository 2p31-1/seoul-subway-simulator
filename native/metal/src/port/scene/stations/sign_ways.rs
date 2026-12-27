//! 승강장에 매단 타는 곳 표지의 화살표가 실제로 열차가 서는 선로를 가리키는지 모든 역에서 묻는다.
//! 신길온천의 표지 하나가 울타리로 막힌 바깥 가장자리를 가리키던 것(#6693, #6698)에서 시작했다.
use super::idle_edge::idle_outer;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, Surfaces};
use crate::scene::geometry::FACES;
use crate::scene::lane_station::on_map;
use crate::scene::props::korail_sites::{RAIL_DOWN, RAIL_UP};
use crate::scene::station::Station;
use crate::scene::way::{far_siding_at, gap_at, siding_at};
use crate::seoul::network::{Database, departure, seoul_network};
use std::sync::Arc;

/// 표지 하나: 선로를 따라 `d`, 옆으로 `x`, 화살표가 가리키는 쪽 `way`, 기준 선로의 행선인가.
struct Sign {
    d: f64,
    x: f64,
    way: f64,
    out: Option<bool>,
}
/// 표지가 달린 승강장 옆에 있는 선로. `used`는 이 계통의 열차가 서는가.
struct Road {
    x: f64,
    out: bool,
    used: bool,
}

fn signs_of(c: &Course, station: &Station, faces: &[(Mat, [f64; 6])]) -> Vec<Sign> {
    let labels = &station.labels;
    let mut keys = vec![];
    for near in [true, false] {
        keys.extend(labels.hubs_at(near).map(|pair| (pair, Some(near))));
        if let Some(boards) = labels.guide_over(near) {
            keys.push((boards.near, None));
            keys.extend([boards.far, boards.opposite].into_iter().flatten().map(|pair| (pair, None)));
        }
    }
    let drawn = faces.iter().filter_map(|&(key, [d, x, .., yaw])| {
        let (pair, out) = keys.iter().find(|(pair, _)| pair.contains(&key))?;
        // 글을 읽는 사람에게 화살표는 첫째 그림에서 왼쪽, 둘째에서 오른쪽이다.
        let right = if key == pair[1] { 1. } else { -1. };
        let ahead = if js::abs(yaw) > 1. { 1. } else { -1. };
        Some(Sign { d, x, way: -right * ahead * c.layout_sign(d), out: *out })
    });
    let held = faces.iter().filter(|f| f.0 == RAIL_DOWN || f.0 == RAIL_UP).map(|&(key, [d, x, _, way, ..])| Sign { d, x, way, out: Some((key == RAIL_DOWN) == (c.dir > 0.)) });
    drawn.chain(held).collect()
}
fn roads_at(c: &Course, st: &Platform) -> Vec<Road> {
    let (gap, near, far) = (gap_at(c, st.d), siding_at(c, st.d), far_siding_at(c, st.d));
    let idle = idle_outer(&c.line.code, st);
    let mut roads = vec![Road { x: 0., out: true, used: true }, Road { x: gap, out: false, used: true }];
    if js::abs(near) > 1. {
        roads.push(Road { x: near, out: true, used: !idle });
    }
    if js::abs(far - gap) > 1. {
        roads.push(Road { x: far, out: false, used: !idle });
    }
    roads
}

#[test]
fn boarding_signs_point_at_a_track_where_trains_stop() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    crate::seoul::city::set_source_dir(root);
    let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
    let net = seoul_network(&db);
    let (mut seen, mut places, mut bad) = (0, 0, vec![]);
    for line in net.iter() {
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { line.stops.len() - 1 };
            let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| departure(&db, &line.code, start, dir, None, None)));
            let Ok((plan, tracks)) = made else { continue };
            let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
            let kit = Surfaces::open();
            kit.set("Seoul foliage", crate::material::Material::standard());
            for st in &c.stations {
                // 다른 계통이나 반대쪽 노선이 그리는 역은 그 노선의 차례에 본다.
                if on_map(&c, st).is_some() {
                    continue;
                }
                FACES.set(Some(vec![]));
                let station = Station::new(&c, &kit, st, &net);
                let faces = FACES.take().unwrap_or_default();
                let roads = roads_at(&c, st);
                let signs = signs_of(&c, &station, &faces);
                places += usize::from(!signs.is_empty());
                let mut said = std::collections::BTreeSet::new();
                for Sign { d, x, way, out } in signs {
                    seen += 1;
                    // 승강장 폭은 넓어도 14 m쯤이다. 그보다 먼 선로는 다른 승강장의 것이다.
                    let aim = roads.iter().filter(|r| (r.x - x) * way > 0. && js::abs(r.x - x) < 15.).min_by(|p, q| js::abs(p.x - x).total_cmp(&js::abs(q.x - x)));
                    let wrong = match aim {
                        None => "그쪽에 선로가 없음".to_string(),
                        Some(r) if !r.used => format!("열차가 서지 않는 선로 {:.1}", r.x),
                        Some(r) if out.is_some_and(|out| out != r.out) => format!("행선이 다른 선로 {:.1}", r.x),
                        _ => continue,
                    };
                    said.insert(format!("{} {} {} {dir}: 옆 {x:.1} 화살표 {way:+}: {wrong}", line.code, st.stop.code, st.stop.name));
                    let _ = d;
                }
                if !said.is_empty() {
                    let all: Vec<_> = roads.iter().map(|r| format!("{:.1}{}", r.x, if r.used { "" } else { "(쉼)" })).collect();
                    bad.push(format!("{} | 선로 {} | {:?} {:?}", said.into_iter().collect::<Vec<_>>().join(" / "), all.join(" "), st.layout, st.siding));
                }
            }
        }
    }
    println!("표지 {seen}면, 역 {places}곳, 틀린 역 {}곳", bad.len());
    assert!(places > 100, "{places}");
    assert!(bad.is_empty(), "{bad:#?}");
}

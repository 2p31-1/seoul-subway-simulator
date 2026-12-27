//! 폭이 넓은 문형 전철주의 가운데 기둥이 두 승강장 사이의 경부 본선에 서지 않는지 본다.
use crate::{FILES, db};
use seoul_port::course::Course;
use seoul_port::scene::way::gap_at;
use seoul_port::scene::wide_yards::{between_roads, mast_between};
use seoul_port::seoul::network::departure;

#[test]
fn portal_masts_keep_clear_of_the_gyeongbu_roads() {
    let last = FILES.net.iter().find(|l| l.code == "K1S").unwrap().stops.len() - 1;
    for dir in [1., -1.] {
        let (plan, tracks) = departure(&db(), "K1S", if dir > 0. { 0 } else { last }, dir, None, None);
        let c = Course::new(&plan.line, dir, &tracks);
        for code in ["P155", "P157", "P168"] {
            let st = c.stations.iter().find(|s| s.stop.code == code && !s.absent).unwrap();
            let mut middle = f64::INFINITY;
            for t in -60..=60 {
                let d = st.d + t as f64 * 5. * dir;
                let (gap, roads) = (gap_at(&c, d), between_roads(&c, d));
                if gap < 24. || roads.is_empty() {
                    continue;
                }
                let near = |x: f64| roads.iter().map(|r| (r - x).abs()).fold(f64::INFINITY, f64::min);
                middle = middle.min(near(gap / 2.));
                if let Some(x) = mast_between(&c, d, 0., gap) {
                    assert!(near(x) > 2.29, "{code} {dir} {t}: {x} {roads:?}");
                }
            }
            println!("{code} {dir}: 한가운데에 세우면 본선까지 {middle:.2} m");
            assert!(middle < 1.6, "{code}: {middle}");
        }
    }
}

/// 전차선 기둥의 받침이나 신호기, 표지가 레일 위에 서지 않는지 본다. 배경 선로와 그 기둥까지, 그려진 삼각형만 읽는다.
/// 레일의 머리 위 15 cm에서 2.5 m 사이를 덮는 면이 있으면 그 자리를 적는다.
fn standing_on_rails(name: &str, c: &std::sync::Arc<Course>, ground: &seoul_port::scene::seoul_land::SeoulLand, range: [f64; 2]) -> Vec<String> {
    use super::clearance::Stretch;
    use seoul_port::material::{Mat, Surfaces};
    use seoul_port::scene::geometry::Batch;
    use seoul_port::scene::way::track_section;
    use std::collections::HashMap;
    const SECTION: f64 = 60.;
    const WIDE: f64 = 14.;
    let kit = Surfaces::open();
    let mut cells = HashMap::new();
    let (mut seen, mut found) = (0, vec![]);
    for i in (range[0].max(0.) / SECTION) as usize..(range[1].min(c.length) / SECTION).ceil() as usize {
        let (a, z) = (i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION));
        if z - a < 1. || c.tunnel((a + z) / 2.) {
            continue;
        }
        let mut parts = vec![Stretch::new(&track_section(c, &kit, a, z).model, c, a, z)];
        let mut near: Vec<(i32, i32)> = [a, (a + z) / 2., z].iter().flat_map(|d| {
            let p = c.frame(*d);
            [-WIDE, WIDE].map(|e| (((p.x + e) / 250.).floor() as i32, ((p.z + e) / 250.).floor() as i32))
        }).collect();
        near.sort_unstable();
        near.dedup();
        for cell in near {
            let model = cells.entry(cell).or_insert_with(|| {
                let b = Batch::new(&ground.course, &kit, "");
                ground.sidetracks(&b, cell);
                b.finish()
            });
            parts.push(Stretch::new(model, c, a, z));
        }
        let mut last: Vec<(f64, f64)> = vec![];
        for k in 0..((z - a) / 0.3) as usize {
            let d = a + 0.15 + k as f64 * 0.3;
            let rails: Vec<[f64; 2]> = parts.iter().flat_map(|p| p.rails(d)).filter(|r| r[0].abs() < WIDE).collect();
            seen += rails.len();
            // 재질의 값까지 적는다. 이름은 원본에서 같은 값을 내는 글자를 찾으면 된다.
            let over: Vec<_> = parts.iter().enumerate().flat_map(|(i, p)| {
                let kinds = std::cell::RefCell::new(vec![]);
                p.across(d, |m| {
                    if m != Mat::CHROME && m != Mat::RAIL_WEB && !kinds.borrow().contains(&m) {
                        kinds.borrow_mut().push(m);
                    }
                    false
                });
                let kinds = kinds.into_inner();
                kinds.into_iter().flat_map(|kind| p.across(d, |m| m == kind).into_iter().map(move |cut| (cut, kind, i > 0))).collect::<Vec<_>>()
            }).collect();
            for [x, y] in rails {
                let Some((top, left, right, kind, back)) = over.iter().filter(|([p, q], ..)| p[0] < x && q[0] > x).map(|&([p, q], kind, back)| (p[1] + (q[1] - p[1]) * (x - p[0]) / (q[0] - p[0]) - y, p[0], q[0], kind, back)).find(|t| (0.15..2.5).contains(&t.0)) else { continue };
                // 한 물건은 한 번만 적는다.
                let known = last.iter().any(|(at, side)| d - at < 0.7 && (side - x).abs() < 0.3);
                last.push((d, x));
                if !known {
                    let (p, st) = (c.frame(d), c.nearest(d));
                    found.push(format!("{name}: {} {:+.1} m [{:.1}, {:.1}] 옆 {x:+.2} m의 레일 위 {top:.2} m, 면 {left:+.2}~{right:+.2} m, {kind:?}{}", st.stop.name, (d - st.d) * c.dir, p.x, p.z, if back { ", 배경 선로" } else { "" }));
                }
            }
        }
    }
    println!("{name}: 레일의 단면 {seen}개를 봄, 위에 선 것 {}개", found.len());
    assert!(seen > 0, "{name}: 본 레일이 없습니다");
    found
}

#[test]
fn nothing_stands_on_a_rail_before_the_seoul_express() {
    let mut found = vec![];
    for c in super::clearance::seoul_expresses() {
        let ground = super::land_of(&c);
        let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
        let (a, z) = (at("133"), at("P142"));
        found.extend(standing_on_rails(&format!("서울 급행 {:+}", c.dir), &c, &ground, [a.min(z), a.max(z)]));
    }
    assert!(found.is_empty(), "{}곳\n{}", found.len(), found.join("\n"));
}

#[test]
#[ignore = "한 지도로 옮긴 1호선과 2호선의 토막을 모두 짓는다"]
fn nothing_stands_on_a_rail_of_the_shared_lines() {
    let mut found = vec![];
    for key in super::lines(&["K1", "K1S", "K1D", "K1G", "K2", "K2S", "K2D"]) {
        for dir in [1., -1.] {
            let (c, ground) = super::land(&key, dir);
            let range = [0., c.length];
            found.extend(standing_on_rails(&format!("{key} {dir:+}"), &c, &ground, range));
        }
    }
    assert!(found.is_empty(), "{}곳\n{}", found.len(), found.join("\n"));
}

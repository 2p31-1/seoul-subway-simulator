//! 한 선로를 두 노선이 조금 어긋난 자리에 두 번 그리는 곳을 찾는다. 옆 노선의 선로가 이 열차의
//! 선로나 다른 옆 선로에서 0.05~1.5 m 떨어진 채로 이어지는 길이를 4 m마다 잰다. 진짜 분기기는 그 사이를
//! 40 m 안에 지나간다.
use super::{FILES, db};
use seoul_port::course::Course;
use seoul_port::scene::guro_junction::guro_beside;
use seoul_port::scene::other_lines;
use seoul_port::scene::way::gap_at;
use seoul_port::scene::wayside::road_axes;
use seoul_port::scene::yongsan_flyover::flyover_roads;
use seoul_port::seoul::network::departure;
use seoul_port::seoul::trunk::Home;
use std::sync::Arc;

const STEP: f64 = 4.;
/// 0.05 m에서 1.5 m까지 벌어지는 길이는 12번 분기기(반지름 350 m)가 27 m, 가장 완만한 18번(700 m)이
/// 38 m다. 4 m마다 재는 몫을 더했다.
const TURNOUT: f64 = 46.;
/// 한 선로가 다른 선로를 가로질러 반대쪽으로 나가는 자리 가운데 지도에 있는 것: 두 노선, 역, 만나는
/// 자리까지의 거리. 여기 없는 건넘은 짧아도 흠이다. 만나는 자리의 앞뒤가 분기기 하나씩이다.
const CROSSINGS: &[([&str; 2], &str, [f64; 2])] = &[
    // 경의중앙선 하행(OSM 623450830)이 경춘선 상행(404546102, 404546100)을 건넌다. 상행은 분기기로 그 하행에
    // 붙어 함께 간 뒤 반대쪽으로 갈라진다. 두 중심선은 상봉 앞 327 m에서 만난다.
    (["Kc", "Kf"], "상봉", [-357., -297.]),
    // 경춘선 상행(OSM 405403199, 405047369)이 청량리를 나와 경의중앙선 하행(1225872573, 405403208)을 건넌다.
    (["Kc", "Kf"], "청량리", [415., 470.]),
    // 광명셔틀의 상행이 5번에서 급행 하행에 닿았다가 급행 상행으로 건넌다(OSM의 건넘선 696~764 m).
    (["K1S", "K1G"], "영등포", [660., 720.]),
    (["K1D", "K1G"], "영등포", [660., 720.]),
];
/// 18번보다 완만한 분기기 가운데 지도에 있는 것: 두 노선, 역, 가운데까지의 거리. 고속 분기기 F26은
/// 반지름이 2,500 m라 0.05 m에서 1.5 m까지 71 m가 걸린다(셈한 값). 여기 있어도 벌어지기만 해야 한다.
const GENTLE: &[([&str; 2], &str, [f64; 2])] = &[
    // 시흥연결선(OSM 310013695, 310013693)이 경부 본선(625513371, 625513372)에서 갈라진다. 지도의 벌어짐이
    // F26에 맞지만 분기기의 번호가 적힌 자료는 찾지 못했다.
    (["K1S", "K1G"], "금천구청", [430., 480.]),
    (["K1D", "K1G"], "금천구청", [430., 480.]),
];
const GENTLE_LENGTH: f64 = 80.;
/// 한쪽으로 갈수록 벌어지기만 하는가. 나란히 어긋난 두 선로는 그렇지 않다.
fn parts(row: &[f64]) -> bool {
    row.is_sorted_by(|p, q| p.abs() < q.abs()) || row.is_sorted_by(|p, q| p.abs() > q.abs())
}
/// 두 선로가 1.5 m 안에 있는 동안 한쪽에서 다른 쪽으로 넘어가는가.
fn crosses(row: &[f64]) -> bool {
    let (a, z) = (row[0], row[row.len() - 1]);
    a * z < 0. && a.abs() > 0.7 && z.abs() > 0.7
}

#[test]
fn neighbouring_lines_do_not_draw_a_track_twice() {
    let mut found = vec![];
    for line in FILES.net.iter().filter(|l| l.shared) {
        let (plan, tracks) = departure(&db(), &line.code, 0, 1., None, None);
        let c = Course::new(&plan.line, 1., &tracks);
        let roads: Vec<_> = other_lines::other_roads(&c).collect();
        let mut look = |name: String, pair: [&str; 2], [a, z]: [f64; 2], off: &dyn Fn(f64) -> f64| {
            // 0.05~1.5 m로 이어지는 값과, 0 가까이를 지나도 끊지 않은 값.
            let (mut row, mut near): (Vec<f64>, Vec<f64>) = (vec![], vec![]);
            let mut tell = |end: f64, list: &[f64], what: &str| {
                let from = end - list.len() as f64 * STEP;
                let s = c.nearest(from);
                let most = list.iter().fold(0., |m: f64, x| m.max(x.abs()));
                let list: String = list.iter().map(|x| format!(" {x:.2}")).collect();
                found.push(format!("{} {} {:+.0} m, 길이 {:.0} m, {name} {most:.2} m까지 {what}:{list}", line.code, s.stop.name, from - s.d, end - from));
            };
            let known = |list: &[([&str; 2], &str, [f64; 2])], end: f64, count: usize| {
                let middle = end - count as f64 * STEP / 2.;
                let s = c.nearest(middle);
                list.iter().any(|(lines, stop, [from, to])| {
                    lines.iter().all(|k| pair.contains(k)) && s.stop.name == *stop && (*from..=*to).contains(&(middle - s.d))
                })
            };
            let mut d = a;
            while d <= z + STEP {
                let off = if d <= z { off(d) } else { f64::INFINITY };
                if off.abs() < 1.5 {
                    near.push(off);
                } else if !near.is_empty() {
                    let list = std::mem::take(&mut near);
                    // 더 길게 붙어 있으면 건너는 것이 아니라 한 선로를 함께 쓰는 것이다.
                    if list.len() as f64 * STEP <= 2. * TURNOUT && crosses(&list) && !known(CROSSINGS, d, list.len()) {
                        tell(d, &list, "다가가 건너감");
                    }
                }
                if (0.05..1.5).contains(&off.abs()) {
                    row.push(off);
                } else if !row.is_empty() {
                    let list = std::mem::take(&mut row);
                    let most = if crosses(&list) && known(CROSSINGS, d, list.len()) {
                        2. * TURNOUT
                    } else if parts(&list) && known(GENTLE, d, list.len()) {
                        GENTLE_LENGTH
                    } else {
                        TURNOUT
                    };
                    if list.len() as f64 * STEP > most {
                        tell(d, &list, "어긋남");
                    }
                }
                d += STEP;
            }
        };
        for (n, &(i, [a, z])) in roads.iter().enumerate() {
            let name = |i: usize| other_lines::line_code(&c, i).unwrap_or("-").to_string();
            look(format!("{}의 선로와 제 선로가", name(i)), [&name(i), &line.code], [a, z], &|d| {
                let up = other_lines::rise(&c, i, d);
                let (gap, beside) = (gap_at(&c, d), c.beside(d));
                // 하행은 0, 상행은 `beside`의 높이다. 그 밖의 제 선로는 둘 가운데 하나다.
                let level = |own: f64| {
                    let (down, back) = (own.abs() < 1e-3, (own - gap).abs() < 1e-3);
                    (down || !back) && up.abs() < 1. || (back || !down) && (up - beside).abs() < 1.
                };
                let x = other_lines::axis(&c, i, d);
                road_axes(&c, d, false).iter().filter(|own| level(**own)).map(|own| x - own).min_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(f64::INFINITY)
            });
            // 옆 노선끼리도 한 선로를 두 번 그리지 않는다.
            for &(j, [p, q]) in &roads[n + 1..] {
                look(format!("{}의 선로와 {}의 선로가", name(i), name(j)), [&name(i), &name(j)], [a.max(p), z.min(q)], &|d| {
                    if (other_lines::rise(&c, i, d) - other_lines::rise(&c, j, d)).abs() >= 1. {
                        return f64::INFINITY;
                    }
                    other_lines::axis(&c, i, d) - other_lines::axis(&c, j, d)
                });
            }
        }
    }
    found.iter().for_each(|row| println!("{row}"));
    assert!(found.is_empty(), "{} places", found.len());
}

/// 단선에서는 두 방향이 같은 자리를 같은 높이로 달린다. 어긋난 자리와 두 값을 적는다.
#[test]
fn single_track_is_one_road_for_both_directions() {
    let mut wrong = 0;
    for line in FILES.net.iter().filter(|l| l.shared) {
        let (plan, tracks) = departure(&db(), &line.code, 0, 1., None, None);
        let c = Course::new(&plan.line, 1., &tracks);
        let single = c.track.sections.iter().flatten().filter_map(|s| s.single);
        for [a, z] in single {
            let (a, z) = (a.max(0.), z.min(c.length));
            let mut most = [0f64; 2];
            let mut d = a;
            while d <= z {
                let now = [gap_at(&c, d).abs(), c.beside(d).abs()];
                if now[1] > 0.01 && (d - a) as i64 % 40 < STEP as i64 {
                    let s = c.nearest(d);
                    println!("  {} {} {:+.0} m: 하행 {:.2} m, 상행 {:.2} m", line.code, s.stop.name, d - s.d, c.frame(d).y, c.frame(d).y + c.beside(d));
                }
                most = [most[0].max(now[0]), most[1].max(now[1])];
                d += STEP;
            }
            println!("{} {a:.0}~{z:.0}: 좌우 {:.2} m, 높이 {:.2} m", line.code, most[0], most[1]);
            wrong += usize::from(most.iter().any(|m| *m > 0.01));
        }
    }
    assert_eq!(wrong, 0);
}

/// 옆 선로는 다른 선로에 닿거나, 굴에 들거나, 배경에 맡길 만큼 멀어지거나, 그 노선이 스스로 그리는
/// 곳에서만 끝난다. 그 밖의 곳에서 끝나면 열차 옆에서 레일이 끊겨 보인다.
#[test]
fn neighbouring_tracks_do_not_stop_short() {
    const JOINED: f64 = 1.;
    const FAR: f64 = 40.;
    let mut found = vec![];
    for line in FILES.net.iter().filter(|l| l.shared) {
        let (plan, tracks) = departure(&db(), &line.code, 0, 1., None, None);
        let c = Arc::new(Course::new(&plan.line, 1., &tracks));
        let roads: Vec<_> = other_lines::other_roads(&c).collect();
        let at = |i: usize, d: f64| [other_lines::axis(&c, i, d), other_lines::rise(&c, i, d)];
        for &(i, [a, z]) in &roads {
            // 표에 적힌 유치선은 막힌 끝이 있다.
            let Some(code) = other_lines::line_code(&c, i) else { continue };
            for (d, on) in [(a, -1.), (z, 1.)] {
                // 줄기의 선로를 그대로 달리는 토막은 줄기의 선형에서 짓는다(way.rs의 `track_beside`). 그 끝은 줄기의
                // 노선 차례에서 잰다.
                let home = Home::of(&c, d - 1., d + 1., |_: &Course, _: f64, _: f64| true).course;
                if !Arc::ptr_eq(&home, &c) && FILES.net.iter().any(|l| l.shared && l.code == home.line.code) {
                    continue;
                }
                let [x, up] = at(i, d);
                let level = |y: f64| (y - up).abs() < 1.;
                // 끝에서 바깥으로 한 걸음 나간 자리에 이어 그리는 제 선로가 있는가. 제 선로도 바로 그
                // 자리에서 끝나므로, 끝에서 재면 안쪽으로 셈이 넘어가 없는 것으로 나온다.
                let on_own = |d: f64| road_axes(&c, d, false).iter().any(|q| (q - x).abs() < JOINED);
                let own = (on_own(d) || on_own(d + on * 0.5)) && (level(0.) || level(c.beside(d)));
                let other = roads.iter().any(|&(j, [p, q])| {
                    let e = d.clamp(p, q);
                    let [there, y] = at(j, e);
                    j != i && (e - d).abs() < 8. && (there - x).abs() < JOINED && level(y)
                });
                let drawn = [-6., 0., 6.].iter().any(|s| other_lines::self_drawn(&c, i, d + s));
                let p = c.place(d, x * c.layout_sign(d), up);
                let courses = c.track.others.as_ref().map_or(&[][..], |o| o.courses());
                let mouth = c.tunnel(d + on * 8.)
                    || courses.iter().filter(|o| o.line.code == code).any(|o| {
                        o.track.zones.iter().any(|zone| {
                            let q = o.frame(zone[0]);
                            (q.x - p.x).hypot(q.z - p.z) < 14.
                        })
                    });
                let edge = d < 8. || d > c.length - 8.;
                // 구로 남쪽의 갈림과 용산 북쪽의 육교는 제 모형이 이 선로를 끝까지 그린다. 끝에서 바깥으로 본다.
                let out = d + on * 0.5;
                let model = guro_beside(&c, out).into_iter().chain(flyover_roads(&c, out)).any(|[q, y]| (q - x).abs() < JOINED && level(y));
                if !(own || other || drawn || model || mouth || edge || x.abs() > FAR) {
                    let s = c.nearest(d);
                    found.push(format!("{} {} {:+.0} m, {code}의 선로가 {x:+.1} m 옆, {up:+.1} m 높이에서 끊김", line.code, s.stop.name, d - s.d));
                }
            }
        }
    }
    found.iter().for_each(|row| println!("{row}"));
    assert!(found.is_empty(), "{} places", found.len());
}

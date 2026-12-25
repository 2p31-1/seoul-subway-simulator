//! 한 선로를 두 노선이 조금 어긋난 자리에 두 번 그리는 곳을 찾는다. 옆 노선의 선로가 이 열차의
//! 선로나 다른 옆 선로에서 0.05~1.5 m 떨어진 채로 이어지는 길이를 4 m마다 잰다. 진짜 분기기는 그 사이를
//! 40 m 안에 지나간다.
use super::FILES;
use seoul_port::course::Course;
use seoul_port::scene::other_lines;
use seoul_port::scene::way::gap_at;
use seoul_port::scene::wayside::road_axes;
use seoul_port::seoul::network::departure;

const STEP: f64 = 4.;
/// 0.05 m에서 1.5 m까지 벌어지는 길이는 12번 분기기(반지름 350 m)가 27 m, 가장 완만한 18번(700 m)이
/// 38 m다. 4 m마다 재는 몫을 더했다.
const TURNOUT: f64 = 46.;
/// 한 선로가 다른 선로를 가로질러 반대쪽으로 완전히 나가는가. 중랑과 상봉 사이에서 경의중앙선 하행이
/// 경춘선 상행을 그렇게 건넌다(OSM). 만나는 자리의 앞뒤가 분기기 하나씩이다.
fn crosses(row: &[f64]) -> bool {
    let turns = row.windows(2).filter(|w| w[0] * w[1] < 0.).count();
    turns == 1 && row[0].abs() > 1. && row[row.len() - 1].abs() > 1.
}

#[test]
fn neighbouring_lines_do_not_draw_a_track_twice() {
    let mut found = vec![];
    for line in FILES.net.iter().filter(|l| l.shared) {
        let (plan, tracks) = departure(&FILES.db, &line.code, 0, 1., None, None);
        let c = Course::new(&plan.line, 1., &tracks);
        let roads: Vec<_> = other_lines::other_roads(&c).collect();
        let mut look = |name: String, [a, z]: [f64; 2], off: &dyn Fn(f64) -> f64| {
            let mut start = 0.;
            let mut row: Vec<f64> = vec![];
            let mut d = a;
            while d <= z + STEP {
                let off = if d <= z { off(d) } else { f64::INFINITY };
                if (0.05..1.5).contains(&off.abs()) {
                    if row.is_empty() {
                        start = d;
                    }
                    row.push(off);
                } else if !row.is_empty() {
                    let run = std::mem::take(&mut row);
                    if d - start > if crosses(&run) { 2. * TURNOUT } else { TURNOUT } {
                        let s = c.nearest(start);
                        let most = run.iter().fold(0., |m: f64, x| m.max(x.abs()));
                        let list: String = run.iter().map(|x| format!(" {x:.2}")).collect();
                        found.push(format!("{} {} {:+.0} m, 길이 {:.0} m, {name} {most:.2} m까지 어긋남:{list}", line.code, s.stop.name, start - s.d, d - start));
                    }
                }
                d += STEP;
            }
        };
        for (n, &(i, [a, z])) in roads.iter().enumerate() {
            let name = |i: usize| other_lines::line_code(&c, i).unwrap_or("-").to_string();
            look(format!("{}의 선로와 제 선로가", name(i)), [a, z], &|d| {
                let up = other_lines::rise(&c, i, d);
                if up.abs().min((up - c.beside(d)).abs()) >= 1. {
                    return f64::INFINITY;
                }
                let x = other_lines::axis(&c, i, d);
                road_axes(&c, d, false).iter().map(|own| x - own).min_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(f64::INFINITY)
            });
            // 옆 노선끼리도 한 선로를 두 번 그리지 않는다.
            for &(j, [p, q]) in &roads[n + 1..] {
                look(format!("{}의 선로와 {}의 선로가", name(i), name(j)), [a.max(p), z.min(q)], &|d| {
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
        let (plan, tracks) = departure(&FILES.db, &line.code, 0, 1., None, None);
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
        let (plan, tracks) = departure(&FILES.db, &line.code, 0, 1., None, None);
        let c = Course::new(&plan.line, 1., &tracks);
        let roads: Vec<_> = other_lines::other_roads(&c).collect();
        let at = |i: usize, d: f64| [other_lines::axis(&c, i, d), other_lines::rise(&c, i, d)];
        for &(i, [a, z]) in &roads {
            // 표에 적힌 유치선은 막힌 끝이 있다.
            let Some(code) = other_lines::line_code(&c, i) else { continue };
            for (d, on) in [(a, -1.), (z, 1.)] {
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
                if !(own || other || drawn || mouth || edge || x.abs() > FAR) {
                    let s = c.nearest(d);
                    found.push(format!("{} {} {:+.0} m, {code}의 선로가 {x:+.1} m 옆, {up:+.1} m 높이에서 끊김", line.code, s.stop.name, d - s.d));
                }
            }
        }
    }
    found.iter().for_each(|row| println!("{row}"));
    assert!(found.is_empty(), "{} places", found.len());
}

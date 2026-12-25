//! 한 선로를 두 노선이 조금 어긋난 자리에 두 번 그리는 곳을 찾는다. 옆 노선의 선로가 이 열차의
//! 선로나 다른 옆 선로에서 0.05~1.5 m 떨어진 채로 이어지는 길이를 4 m마다 잰다. 진짜 분기기는 그 사이를
//! 50 m 안에 지나간다.
use super::FILES;
use seoul_port::course::Course;
use seoul_port::scene::other_lines;
use seoul_port::scene::way::gap_at;
use seoul_port::scene::wayside::road_axes;
use seoul_port::seoul::network::departure;

const STEP: f64 = 4.;
/// 반지름 300 m의 분기기가 1.5 m 벌어지는 데에 드는 길이 30 m에, 완만한 분기기의 몫을 더했다.
const TURNOUT: f64 = 60.;

#[test]
fn neighbouring_lines_do_not_draw_a_track_twice() {
    let mut found = vec![];
    for line in FILES.net.iter().filter(|l| l.shared) {
        let (plan, tracks) = departure(&FILES.db, &line.code, 0, 1., None, None);
        let c = Course::new(&plan.line, 1., &tracks);
        let roads: Vec<_> = other_lines::other_roads(&c).collect();
        let mut look = |name: String, [a, z]: [f64; 2], off: &dyn Fn(f64) -> f64| {
            let mut run: Option<(f64, f64)> = None;
            let mut d = a;
            while d <= z + STEP {
                let off = if d <= z { off(d) } else { f64::INFINITY };
                if (0.05..1.5).contains(&off) {
                    let (_, most) = *run.get_or_insert((d, 0.));
                    run = run.map(|(from, _)| (from, most.max(off)));
                } else if let Some((from, most)) = run.take().filter(|r| d - r.0 > TURNOUT) {
                    let s = c.nearest(from);
                    found.push(format!("{} {} {:+.0} m, 길이 {:.0} m, {name} {most:.2} m까지 어긋남", line.code, s.stop.name, from - s.d, d - from));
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
                road_axes(&c, d, false).iter().map(|own| (x - own).abs()).fold(f64::INFINITY, f64::min)
            });
            // 옆 노선끼리도 한 선로를 두 번 그리지 않는다.
            for &(j, [p, q]) in &roads[n + 1..] {
                look(format!("{}의 선로와 {}의 선로가", name(i), name(j)), [a.max(p), z.min(q)], &|d| {
                    if (other_lines::rise(&c, i, d) - other_lines::rise(&c, j, d)).abs() >= 1. {
                        return f64::INFINITY;
                    }
                    (other_lines::axis(&c, i, d) - other_lines::axis(&c, j, d)).abs()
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

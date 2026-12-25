//! 한 선로를 두 노선이 조금 어긋난 자리에 두 번 그리는 곳을 찾는다. 옆 노선의 선로가 이 열차의
//! 선로에서 0.05~1.5 m 떨어진 채로 이어지는 길이를 4 m마다 잰다. 진짜 분기기는 그 사이를
//! 50 m 안에 지나간다.
use super::FILES;
use seoul_port::course::Course;
use seoul_port::scene::other_lines;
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
        for (i, [a, z]) in other_lines::other_roads(&c) {
            let mut run: Option<(f64, f64)> = None;
            let mut d = a;
            while d <= z + STEP {
                let x = other_lines::axis(&c, i, d);
                let up = other_lines::rise(&c, i, d);
                let off = road_axes(&c, d, false).iter().map(|own| (x - own).abs()).fold(f64::INFINITY, f64::min);
                if d <= z && (0.05..1.5).contains(&off) && up.abs().min((up - c.beside(d)).abs()) < 1. {
                    let (_, most) = *run.get_or_insert((d, 0.));
                    run = run.map(|(from, _)| (from, most.max(off)));
                } else if let Some((from, most)) = run.take().filter(|r| d - r.0 > TURNOUT) {
                    let s = c.nearest(from);
                    let other = other_lines::line_code(&c, i).unwrap_or("-");
                    found.push(format!("{} {} {:+.0} m, 길이 {:.0} m, {other}의 선로가 {most:.2} m까지 어긋남", line.code, s.stop.name, from - s.d, d - from));
                }
                d += STEP;
            }
        }
    }
    found.iter().for_each(|row| println!("{row}"));
    assert!(found.is_empty(), "{} places", found.len());
}

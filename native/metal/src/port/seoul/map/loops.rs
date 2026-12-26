//! 대피선이 본선에서 갈라져 승강장까지 벌어지는 모양을 읽는다. 갈라지는 자리는 역마다,
//! 상행과 하행마다 다르다. 표는 하행 방향으로 적혀 있다(data/gyeongui-loops.txt).
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::{mix, smoothstep};

/// 역 가운데에서 잰 거리와, 승강장 앞을 1로 본 비율.
type Shape = Vec<[f64; 2]>;
/// 역마다 [하행, 상행]의 [앞, 뒤], 그리고 승강장 앞에서 본선과 대피선 사이의 거리.
pub struct Loops(Vec<[[Shape; 2]; 2]>, Vec<Option<f64>>);
/// 텅레일 끝에서 대피선이 휘어 나가는 곡선의 반지름. 12번에서 15번 분기기의 어림값이다. 추정.
const LEAD: f64 = 400.;
/// 표는 지도에 곧게 그린 선이라 본선과 비스듬히 만난 채 끝난다. 그대로 그리면 분기기에서
/// 레일이 꺾인다. 끝을 본선까지 곧게 잇고, 앞뒤 `r` 안의 평균으로 바꾸면 직선과 본선에 모두
/// 접하는 곡선이 된다. 그래서 텅레일 끝은 지도의 만나는 점보다 `r`만큼 바깥이다.
fn eased(shape: &[[f64; 2]], apart: f64) -> Shape {
    const FINE: f64 = 2.;
    let n = shape.len();
    let ([from, high], [near, low]) = (shape[n - 4], shape[n - 2]);
    let slope = (high - low) / (near - from);
    if slope <= 0. {
        return shape.to_vec();
    }
    // 표는 거리가 작아지면 바로 0을 적어 마지막 칸이 짧거나 길다.
    let meet = near + js::min(low / slope, 30.);
    let line = |d: f64| {
        let i = shape[..n - 1].partition_point(|r| r[0] <= d);
        if i == 0 {
            1.
        } else if i == n - 1 {
            js::max(0., low * (1. - (d - near) / (meet - near)))
        } else {
            let ([a, p], [b, q]) = (shape[i - 1], shape[i]);
            mix(p, q, (d - a) / (b - a))
        }
    };
    let r = js::max(5., js::min(20., LEAD * slope * apart / 2.));
    let start = js::max(shape[0][0], meet - 4. * r);
    let mut out: Shape = shape[..n - 1].iter().copied().filter(|p| p[0] < start).collect();
    let steps = ((meet + r - start) / FINE).ceil() as i32;
    for k in 0..=steps {
        let d = mix(start, meet + r, f64::from(k) / f64::from(steps));
        let wide = r * smoothstep(start, js::max(start + r, meet - 2. * r), d);
        let mean = (0..20).map(|j| line(d + wide * ((f64::from(j) + 0.5) / 10. - 1.))).sum::<f64>() / 20.;
        out.push([d, if k == steps { 0. } else { mean }]);
    }
    out
}
impl Loops {
    pub fn read(c: &Course, text: &str) -> Self {
        let mut out: Vec<[[Shape; 2]; 2]> = c.stations.iter().map(|_| Default::default()).collect();
        let mut apart = vec![None; out.len()];
        let mut place = None;
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            if let Some(row) = line.strip_prefix("= ") {
                let part: Vec<&str> = row.split(' ').collect();
                let [key, code, x] = part[..] else { panic!("a distance without its place: {row}") };
                if let Some(i) = c.stations.iter().position(|s| key == c.line.code && s.stop.code == code) {
                    apart[i] = Some(x.parse().expect("a distance"));
                }
            } else if let Some(name) = line.strip_prefix("@ ") {
                let part: Vec<&str> = name.split(' ').collect();
                let [key, code, road, side] = part[..] else { panic!("a loop without its place: {name}") };
                let i = c.stations.iter().position(|s| key == c.line.code && s.stop.code == code);
                place = i.map(|i| (i, (road == "up") as usize, (side == "after") as usize));
            } else if let Some((i, road, side)) = place {
                let pair = |p: &str| p.split_once(':').and_then(|(u, v)| Some([u.parse().ok()?, v.parse().ok()?]));
                out[i][road][side] = line.split(' ').map(|p| pair(p).expect("a distance and a share")).collect();
            }
        }
        for (roads, apart) in out.iter_mut().zip(&apart) {
            for shape in roads.iter_mut().flatten().filter(|s| s.len() > 4) {
                *shape = eased(shape, apart.unwrap_or(12.));
            }
        }
        Self(out, apart)
    }
    /// 승강장 앞에서 본선과 대피선 사이의 거리.
    pub fn apart(&self, s: &Platform) -> Option<f64> {
        self.1.get(s.index).copied().flatten()
    }
    /// `far`는 반대 선로의 대피선이다. 한쪽만 잰 역은 다른 쪽도 같은 모양으로 본다. 추정.
    fn shape(&self, c: &Course, s: &Platform, after: bool, far: bool) -> Option<&Shape> {
        let down = c.dir > 0.;
        let (road, side) = ((far == down) as usize, (after == down) as usize);
        let roads = self.0.get(s.index)?;
        [road, 1 - road].into_iter().map(|r| &roads[r][side]).find(|p| p.len() > 1)
    }
    /// 분기기 끝까지의 거리.
    pub fn toe(&self, c: &Course, s: &Platform, side: f64, far: bool) -> Option<f64> {
        self.shape(c, s, side > 0., far).map(|p| p[p.len() - 1][0])
    }
    /// 승강장 앞의 거리에 곱하는 비율.
    pub fn share(&self, c: &Course, s: &Platform, d: f64, far: bool) -> Option<f64> {
        let rows = self.shape(c, s, d > s.d, far)?;
        let away = js::abs(d - s.d);
        let i = rows.partition_point(|r| r[0] <= away);
        let x = if i == 0 {
            1.
        } else if i == rows.len() {
            0.
        } else {
            // 이웃한 네 점을 지나는 매끄러운 곡선.
            let slope = |j: usize| {
                let (u, v) = (rows[j.saturating_sub(1)], rows[(j + 1).min(rows.len() - 1)]);
                (v[1] - u[1]) / (v[0] - u[0])
            };
            let ([a, p], [b, q]) = (rows[i - 1], rows[i]);
            let (run, t) = (b - a, (away - a) / (b - a));
            let (t2, t3) = (t * t, t * t * t);
            let y = p * (2. * t3 - 3. * t2 + 1.) + slope(i - 1) * run * (t3 - 2. * t2 + t) + q * (3. * t2 - 2. * t3) + slope(i) * run * (t3 - t2);
            js::max(0., js::min(1., y))
        };
        // 서해선처럼 열차가 승강장보다 훨씬 짧으면 표가 시작하는 자리에서 풀기 시작한다.
        let foot = js::max(s.half, rows[0][0] - 5.);
        Some(mix(1., x, smoothstep(foot, foot + 40., away)))
    }
}

#[cfg(test)]
mod tests {
    use crate::course::Course;
    use crate::js;
    use crate::scene::turnout::{far_turnout_end, turnout_end};
    use crate::scene::way::{far_siding_at, gap_at, siding_at};
    use crate::seoul::network::{Database, departure_of};
    /// 표의 끝이 비스듬해도 대피선은 텅레일에서 꺾이지 않고, 곧은 부분의 자리는 그대로다.
    #[test]
    fn a_loop_leaves_the_main_line_in_a_bend() {
        let table: Vec<[f64; 2]> = (0..=20).map(|i| [90. + 10. * f64::from(i), (1. - f64::from(i) / 20.).max(0.)]).collect();
        let out = super::eased(&table, 12.);
        // 200 m에 12 m, 곧 3.4도로 만난다. 반지름 400 m의 접선 길이는 12 m다.
        assert!((out.last().unwrap()[0] - 302.).abs() < 0.1);
        let angle = |w: &[[f64; 2]]| 12. * (w[0][1] - w[1][1]) / (w[1][0] - w[0][0]);
        let turns: Vec<f64> = out.windows(3).filter(|w| w[2][0] - w[1][0] < 2.1).map(|w| (angle(&w[..2]) - angle(&w[1..])).abs()).collect();
        assert!(turns.iter().all(|t| *t < 0.0075), "{turns:?}");
        assert!(angle(&out[out.len() - 2..]) < 0.005);
        let middle = out.iter().find(|p| (p[0] - 255.).abs() < 1.5).unwrap();
        assert!((12. * middle[1] - 12. * (290. - middle[0]) / 200.).abs() < 0.03);
    }
    /// 원종은 두 방향 모두 안쪽 두 본선에 서서 왼쪽 문을 연다. 대피선은 섬의 바깥 면에 있고 자기 분기기에서 닫힌다.
    #[test]
    fn trains_of_wonjong_stop_between_its_two_islands() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure_of(&db, "Ki");
        for dir in [1., -1.] {
            let c = Course::new(&plan.line, dir, &tracks);
            let s = c.stations.iter().find(|s| s.stop.code == "S14").unwrap();
            assert_eq!((s.side, s.siding.as_deref()), (-1., Some("inner")));
            assert!(gap_at(&c, s.d) < 6., "{}", gap_at(&c, s.d));
            assert!((siding_at(&c, s.d) + 9.6).abs() < 0.05 && (far_siding_at(&c, s.d) - gap_at(&c, s.d) - 9.6).abs() < 0.05);
            for side in [-1., 1.] {
                assert!(siding_at(&c, turnout_end(&c, s, side)).abs() < 0.01);
                assert!((far_siding_at(&c, far_turnout_end(&c, s, side)) - gap_at(&c, far_turnout_end(&c, s, side))).abs() < 0.01);
            }
        }
    }
    /// 대피선은 승강장에서 멀어질수록 본선에 다가가고, 자기 분기기에서 꼭 본선에 닿는다.
    #[test]
    fn every_loop_closes_at_its_own_toe() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut uneven = std::collections::BTreeSet::new();
        for key in ["Kc", "Kf"] {
            let (plan, tracks) = departure_of(&db, key);
            let c = Course::new(&plan.line, 1., &tracks);
            for s in c.stations.iter().filter(|s| s.siding.as_deref() == Some("inner")) {
                for side in [-1., 1.] {
                    let toes = [turnout_end(&c, s, side), far_turnout_end(&c, s, side)];
                    if js::abs(toes[0] - toes[1]) > 15. {
                        uneven.insert(format!("{key} {} {}", s.stop.name, if side < 0. { "앞" } else { "뒤" }));
                    }
                    let own = |d: f64| js::abs(siding_at(&c, d));
                    let far = |d: f64| js::abs(far_siding_at(&c, d) - gap_at(&c, d));
                    for (toe, road) in [(toes[0], &own as &dyn Fn(f64) -> f64), (toes[1], &far)] {
                        let name = &s.stop.name;
                        assert!(road(toe) < 0.01, "{key} {name} {side}: {} at the toe", road(toe));
                        assert!(road(toe - side * 140.) > 2., "{key} {name} {side}: {} at the heel", road(toe - side * 140.));
                        let mut last = road(s.d);
                        for u in js::upto(s.half, js::abs(toe - s.d), 5.) {
                            let x = road(s.d + side * u);
                            assert!(x < last + 0.05, "{key} {name} {side}: opens again {u} m from the stop");
                            last = x;
                        }
                    }
                }
            }
        }
        // data/gyeongui-loops.txt에서 하행과 상행의 마지막 거리가 15 m 넘게 다른 가지. 백마 앞은 표에서
        // 그보다 조금 덜 다르고, 텅레일 앞에 둔 곡선의 접선 길이까지 더해 15 m를 넘는다.
        let table = ["Kc 능곡 앞", "Kc 백마 앞", "Kc 서빙고 뒤", "Kc 서빙고 앞", "Kc 원덕 뒤", "Kf 대성리 앞", "Kf 청평 뒤", "Kf 청평 앞"];
        let table: std::collections::BTreeSet<_> = table.map(String::from).into();
        assert_eq!(uneven, table);
    }
}

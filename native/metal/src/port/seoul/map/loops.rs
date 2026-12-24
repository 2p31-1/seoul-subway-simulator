//! 대피선이 본선에서 갈라져 승강장까지 벌어지는 모양을 읽는다. 갈라지는 자리는 역마다,
//! 상행과 하행마다 다르다. 표는 하행 방향으로 적혀 있다(data/gyeongui-loops.txt).
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::{mix, smoothstep};

/// 역 가운데에서 잰 거리와, 승강장 앞을 1로 본 비율.
type Shape = Vec<[f64; 2]>;
/// 역마다 [하행, 상행]의 [앞, 뒤], 그리고 승강장 앞에서 본선과 대피선 사이의 거리.
pub struct Loops(Vec<[[Shape; 2]; 2]>, Vec<Option<f64>>);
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
        Some(mix(1., x, smoothstep(s.half, s.half + 40., away)))
    }
}

#[cfg(test)]
mod tests {
    use crate::course::Course;
    use crate::js;
    use crate::scene::turnout::{far_turnout_end, turnout_end};
    use crate::scene::way::{far_siding_at, gap_at, siding_at};
    use crate::seoul::network::{Database, departure_of};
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
        // data/gyeongui-loops.txt에서 하행과 상행의 마지막 거리가 15 m 넘게 다른 가지.
        let both = ["Kc 금촌", "Kc 서빙고", "Kc 신원", "Kc 아신", "Kc 운정", "Kc 파주", "Kf 청평"];
        let mut table: std::collections::BTreeSet<_> = both.iter().flat_map(|name| ["앞", "뒤"].map(|side| format!("{name} {side}"))).collect();
        table.extend(["Kc 원덕 앞", "Kf 대성리 앞"].map(String::from));
        assert_eq!(uneven, table);
    }
}

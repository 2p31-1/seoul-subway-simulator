//! 나란한 선로의 간격표를 읽는다. 점은 절대 좌표로 적혀 있어 역의 자리가 바뀌어도 그대로다.
use crate::course::Course;
use crate::js;

/// 줄기의 거리와, 거기서 오른쪽으로 잰 다른 선로의 거리.
struct Row {
    d: f64,
    at: Vec<f64>,
}
/// 한 계통의 간격. 표가 끊긴 곳마다 나뉜다.
pub struct Spread(Vec<Vec<Row>>);
/// 묶음의 첫 줄을 그 역의 앞뒤로 50 m마다 이만큼(9 km) 찾는다.
const REACH: i32 = 180;
impl Spread {
    /// `text`에서 이 계통의 묶음을 읽어 선형 위의 거리로 옮긴다.
    pub fn read(c: &Course, text: &str) -> Self {
        let mut out: Vec<Vec<Row>> = vec![];
        let mut d = None;
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            if let Some(name) = line.strip_prefix("@ ") {
                let (key, code) = name.split_once(' ').expect("a part without its station");
                d = c.stations.iter().find(|s| key == c.line.code && s.stop.code == code).map(|s| s.d);
                if d.is_some() {
                    out.push(vec![]);
                }
                continue;
            }
            let Some(d) = &mut d else { continue };
            let row: Vec<f64> = line.split(' ').map(|v| v.parse().expect("a number")).collect();
            if out.last().is_some_and(|part| part.is_empty()) {
                // 첫 줄은 역에서 몇 킬로미터 떨어져 있기도 하다. 굽은 선로를 따라 한 걸음씩 가면
                // 엉뚱한 자리에서 멈추므로 가장 가까운 자리에서 찾기 시작한다.
                let from = *d;
                let near = |d: &f64| {
                    let p = c.frame(*d);
                    js::hypot(&[row[0] - p.x, row[1] - p.z])
                };
                let sites = (-REACH..=REACH).map(|i| from + f64::from(i) * 50.).filter(|d| (0. ..=c.length).contains(d));
                *d = sites.min_by(|a, b| near(a).total_cmp(&near(b))).unwrap_or(from);
            }
            for _ in 0..40 {
                let p = c.frame(*d);
                let along = (row[0] - p.x) * p.dx + (row[1] - p.z) * p.dz;
                *d += js::max(-100., js::min(100., along));
                if js::abs(along) < 0.01 {
                    break;
                }
            }
            let part = out.last_mut().expect("a row before its part");
            if part.last().is_none_or(|r| *d > r.d + 5.) {
                part.push(Row { d: *d, at: row[2..].to_vec() });
            }
        }
        Self(out)
    }
    /// `at`이 주는 표의 끝까지 남은 거리만.
    pub fn left(&self, d: f64, k: usize) -> Option<f64> {
        let rows = self.0.iter().find(|p| p.len() > 1 && p[0].d <= d && d < p[p.len() - 1].d)?;
        let i = rows.partition_point(|r| r.d <= d);
        (rows[i - 1].at.len() > k && rows[i].at.len() > k).then(|| js::min(d - rows[0].d, rows[rows.len() - 1].d - d))
    }
    /// 열 `k`를 이웃한 네 점을 지나는 매끄러운 곡선으로 읽은 값과, 표의 끝까지 남은 거리.
    pub fn at(&self, d: f64, k: usize) -> Option<(f64, f64)> {
        let rows = self.0.iter().find(|p| p.len() > 1 && p[0].d <= d && d < p[p.len() - 1].d)?;
        let i = rows.partition_point(|r| r.d <= d);
        let (a, b) = (&rows[i - 1], &rows[i]);
        let (p, q) = (*a.at.get(k)?, *b.at.get(k)?);
        let run = b.d - a.d;
        // 이웃한 줄에 이 열이 없으면 끝 점이다.
        let slope = |j: usize| {
            let end = |n: usize| rows.get(n).filter(|r| r.at.len() > k).unwrap_or(&rows[j]);
            let (u, v) = (end(j.saturating_sub(1)), end(j + 1));
            if v.d > u.d { (v.at[k] - u.at[k]) / (v.d - u.d) * run } else { 0. }
        };
        let t = (d - a.d) / run;
        let (t2, t3) = (t * t, t * t * t);
        let y = p * (2. * t3 - 3. * t2 + 1.) + slope(i - 1) * (t3 - 2. * t2 + t) + q * (3. * t2 - 2. * t3) + slope(i) * (t3 - t2);
        Some((y, js::min(d - rows[0].d, rows[rows.len() - 1].d - d)))
    }
}

/// 열이 없는 줄과 끊긴 곳, 표의 밖에서도 `at`과 같다.
#[test]
fn what_is_left_of_the_table_is_the_same_alone() {
    let row = |d: f64, columns: usize| Row { d, at: (0..columns).map(|k| d * 0.013 + k as f64).collect() };
    let table = Spread(vec![
        vec![row(-20.3, 1), row(3.1, 2), row(17.7, 2), row(40.9, 1), row(61., 3)],
        vec![row(80., 2)],
        vec![row(100.1, 2), row(130.7, 2), row(155.5, 2)],
    ]);
    let mut found = 0;
    let marks = [-20.3, 3.1, 17.7, 40.9, 61., 80., 100.1, 130.7, 155.5];
    for d in js::through(-40., 180., 0.37).into_iter().chain(marks) {
        for k in 0..4 {
            let left = table.at(d, k).map(|(_, left)| left.to_bits());
            assert_eq!(table.left(d, k).map(f64::to_bits), left, "{d} {k}");
            found += usize::from(left.is_some());
        }
    }
    assert!(found > 300, "{found}");
}

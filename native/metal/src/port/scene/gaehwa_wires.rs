//! 개화 기지의 전차선이 지나는 자리. 전선은 받침 사이를 곧게 지나고, 갈라지는 선로의 전선은 이어지는
//! 선로의 전선에서 시작한다. 막다른 선로의 전선은 마지막 받침에서 끝난다.
//! 받침의 간격은 영상으로 어림한 값(35 m)이고, 굽은 곳에 더 세우는 자리는 추정이다.
use crate::js;

pub type Point = [f64; 2];

/// 받침 사이의 간격과 첫 자리.
const GRID: [f64; 2] = [35., 14.];
/// 유치선과 검수선의 막다른 끝, 인상선의 끝에서 전선이 묶이는 받침.
const LAST: [f64; 3] = [336.5, 640., 1110.];
/// 곧은 전선이 선로의 가운데에서 이보다 멀어지면 받침을 더 세운다. 집전판의 곧은 부분은 0.75 m까지다.
const STRAY: f64 = 0.5;
/// 두 받침은 이보다 가깝지 않다.
const APART: f64 = 8.;
/// 이보다 앞의 인상선은 본선에 붙어 있어 전주를 더 세울 자리가 없다.
const LEAD: f64 = 395.;
/// 검수고의 문. 여기서 끝나는 선로의 전선은 안으로 들어간다.
const DOOR: f64 = 140.;

fn on_row(row: &[Point], t: f64) -> Option<f64> {
    row.windows(2).find(|w| w[0][0] <= t && t <= w[1][0]).map(|w| {
        let [[a, x], [z, y]] = [w[0], w[1]];
        x + (y - x) * (t - a) / (z - a)
    })
}

pub struct Yard {
    rows: Vec<&'static [Point]>,
    /// 다른 선로에 붙어 있는 인상선의 번호.
    lead: usize,
    /// 받침이 서는 자리. 앞에서 뒤로 늘어놓는다.
    pub supports: Vec<f64>,
}
impl Yard {
    pub fn new(rows: Vec<&'static [Point]>, lead: usize) -> Self {
        let a = js::min_of(rows.iter().map(|r| r[0][0]));
        let z = js::max_of(rows.iter().map(|r| r[r.len() - 1][0]));
        let [gap, first] = GRID;
        let mut supports: Vec<f64> = js::through(js::ceil((a - first) / gap) * gap + first, z, gap)
            .filter(|t| LAST.iter().all(|l| js::abs(l - t) > 12.))
            .chain(LAST)
            .collect();
        supports.sort_by(f64::total_cmp);
        let mut yard = Self { rows, lead, supports };
        for part in [2., 4.] {
            let step = gap / part;
            let more: Vec<f64> = js::through(js::ceil((a - first) / step) * step + first, z, step)
                .filter(|&t| yard.supports.iter().all(|s| js::abs(s - t) > APART))
                .filter(|&t| (0..yard.rows.len()).any(|i| yard.holds(i, t) && yard.strays(i, t)))
                .collect();
            yard.supports.extend(more);
            yard.supports.sort_by(f64::total_cmp);
        }
        yard
    }
    /// 이 받침이 `i`번 선로의 전선을 드는지.
    pub fn holds(&self, i: usize, t: f64) -> bool {
        on_row(self.rows[i], t).is_some() && (i != self.lead || t >= LEAD)
    }
    /// `t`를 지나는 칸에서 전선이 선로를 벗어나는지.
    fn strays(&self, i: usize, t: f64) -> bool {
        let nodes = self.nodes(i, 0);
        nodes.windows(2).filter(|w| w[0][0] < t && t < w[1][0]).any(|w| {
            (1..16).map(|k| w[0][0] + (w[1][0] - w[0][0]) * k as f64 / 16.).any(|t| self.stray(i, &nodes, t) > STRAY)
        })
    }
    /// 전선이 선로의 가운데에서 떨어진 길이. 선로에 직각으로 잰다.
    fn stray(&self, i: usize, nodes: &[Point], t: f64) -> f64 {
        let row = self.rows[i];
        let (Some(x), Some(wire)) = (on_row(row, t), on_row(nodes, t)) else { return 0. };
        let w = row.windows(2).find(|w| w[0][0] <= t && t <= w[1][0]).unwrap();
        let [dt, dx] = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
        js::abs(wire - x) * dt / js::hypot(&[dt, dx])
    }
    /// 이 끝에서 이어지는 선로의 번호와, 그 선로의 가운데에서 만나는지.
    fn host(&self, i: usize, [t, x]: Point) -> Option<(usize, bool)> {
        let meets = |j: &usize| *j != i && on_row(self.rows[*j], t).is_some_and(|q| js::abs(q - x) < 0.05);
        let inside = |j: &usize| {
            let row = self.rows[*j];
            row[0][0] < t && t < row[row.len() - 1][0]
        };
        let hosts: Vec<usize> = (0..self.rows.len()).filter(meets).collect();
        hosts.iter().copied().find(inside).map(|j| (j, true)).or(hosts.first().map(|&j| (j, false)))
    }
    /// 전선이 꺾이는 자리: 두 끝과 그 사이의 받침.
    pub fn nodes(&self, i: usize, depth: usize) -> Vec<Point> {
        let row = self.rows[i];
        let (first, last) = (row[0], row[row.len() - 1]);
        let end = |p: Point, open: bool| match self.host(i, p) {
            Some((j, true)) if depth < 3 => Some([p[0], self.wire(j, p[0], depth + 1).unwrap_or(p[1])]),
            Some(_) => Some(p),
            None => open.then_some(p),
        };
        // 검수고와 기지의 고리, 본선에서 오는 인상선의 처음에서는 전선이 이어진다.
        let head = end(first, first[0] <= DOOR || i == self.lead);
        let tail = end(last, false);
        let held = self.supports.iter().copied().filter(|&t| t > first[0] + 0.01 && t < last[0] - 0.01);
        let held = held.filter(|&t| self.holds(i, t)).map(|t| [t, on_row(row, t).unwrap()]);
        head.into_iter().chain(held).chain(tail).collect()
    }
    /// `t`에서 전선의 옆자리. 전선이 없으면 None.
    pub fn wire(&self, i: usize, t: f64, depth: usize) -> Option<f64> {
        on_row(&self.nodes(i, depth), t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::gaehwa::{HEADSHUNT, fan};

    #[test]
    fn the_wires_of_the_depot_stay_over_their_rails() {
        let rows = fan();
        let lead = rows.iter().position(|r| *r == &HEADSHUNT[..]).unwrap();
        let yard = Yard::new(rows.clone(), lead);
        println!("받침 {:?}", yard.supports);
        let mut wrong = vec![];
        for (i, row) in rows.iter().enumerate() {
            let nodes = yard.nodes(i, 0);
            assert!(nodes.len() > 1, "{i}: 전선이 없음 {row:?}");
            let mut worst = [0., 0.];
            let mut t = nodes[0][0];
            while t < nodes[nodes.len() - 1][0] {
                if yard.stray(i, &nodes, t) > worst[0] {
                    worst = [yard.stray(i, &nodes, t), t];
                }
                t += 0.5;
            }
            println!("{i}: {:.0}~{:.0}, 가장 먼 곳 {:.2} ({:.0})", nodes[0][0], nodes[nodes.len() - 1][0], worst[0], worst[1]);
            if worst[0] > 0.75 {
                wrong.push((i, worst));
            }
            // 끝은 다른 선로의 전선에 닿거나, 받침이나 검수고에 묶인다.
            for (p, end) in [(nodes[0], row[0]), (nodes[nodes.len() - 1], row[row.len() - 1])] {
                let tied = yard.supports.contains(&p[0]) || p[0] <= DOOR || i == lead && p == end;
                let met = (0..rows.len()).filter(|j| *j != i);
                let met = met.filter_map(|j| yard.wire(j, p[0], 0)).any(|x| js::abs(x - p[1]) < 0.02);
                assert!(tied || met, "{i}: 끝 {p:?}가 어디에도 닿지 않음");
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }
}

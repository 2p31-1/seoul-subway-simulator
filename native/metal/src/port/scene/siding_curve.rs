//! 지도의 측선은 20 m가 안 되는 곧은 토막이라, 굽은 선로가 토막마다 꺾여 보인다. 토막의 두 끝은 그대로 두고
//! 그 사이의 레일과 침목만 이웃한 토막과 방향이 이어지는 곡선에 놓는다. 노반과 전선은 곧은 토막 그대로다.
use crate::js;

type P2 = [f64; 2];
/// 이보다 크게 꺾이는 두 토막은 한 선로로 이어진 것이 아니다(추정).
const APART: f64 = 15.;
/// 레일이 노반의 어깨를 벗어나지 않게 토막의 방향에서 이만큼까지만 돌린다. 두 끝이 같은 쪽으로 도는
/// 20 m 토막의 가운데가 0.31 m 비킨다.
const MOST: f64 = 3.5;
/// 레일 한 도막이 도는 각. 추정.
const STEP: f64 = 1.;

fn unit([x, z]: P2) -> P2 {
    let l = js::hypot(&[x, z]);
    [x / l, z / l]
}
/// 두 방향 사이의 각(도). `a`에서 `b`로 도는 쪽이 부호다.
fn turn(a: P2, b: P2) -> f64 {
    js::atan2(a[0] * b[1] - a[1] * b[0], a[0] * b[0] + a[1] * b[1]).to_degrees()
}
fn turned([x, z]: P2, degrees: f64) -> P2 {
    let (s, c) = (js::sin(degrees.to_radians()), js::cos(degrees.to_radians()));
    [x * c - z * s, x * s + z * c]
}
/// 한 점에서 `own`으로 나가는 선로의 접선. 방향은 모두 그 점에서 밖으로 향한다. 가장 곧게 이어지는 짝과 방향을
/// 나누고, 그 짝이 다른 토막과 더 곧게 이어지면(분기기에서 갈라지는 쪽) 그 둘의 방향을 따른다.
pub fn way_out(own: P2, others: &[P2]) -> P2 {
    let bend = |a: P2, b: P2| js::abs(turn([-a[0], -a[1]], b));
    let best = |a: P2, list: &mut dyn Iterator<Item = P2>| list.map(|b| (bend(a, b), b)).reduce(|p, q| if q.0 < p.0 { q } else { p });
    let Some((off, mate)) = best(own, &mut others.iter().copied()) else { return own };
    if off > APART {
        return own;
    }
    let rest = others.iter().copied().filter(|b| *b != mate);
    let (_, through) = best(mate, &mut std::iter::once(own).chain(rest)).unwrap();
    let way = unit([through[0] - mate[0], through[1] - mate[1]]);
    turned(own, turn(own, way).clamp(-MOST, MOST))
}
/// 달리는 선로 위의 한 점에서 `own`으로 나가는 토막의 접선. `road`는 그 점에서 달리는 선로의 방향이고 앞뒤를 가리지 않는다. 그
/// 선로의 토막은 표의 곡선에 놓이고, 거기서 갈라지는 토막은 분기기의 첨단에서 그 선로와 나란히 떠난다.
pub fn way_along(own: P2, road: P2) -> P2 {
    /// 갈라지는 토막은 한쪽 끝만 돌므로 `MOST`보다 크게 둔다. 20 m 토막이 0.44 m 비켜, 침목의 끝(1.24 m)이 자갈의 어깨(1.7 m) 안에
    /// 남는다.
    const LEAD: f64 = 8.5;
    let ahead = if own[0] * road[0] + own[1] * road[1] < 0. { [-road[0], -road[1]] } else { road };
    let off = turn(own, ahead);
    if js::abs(off) > APART { own } else { turned(own, off.clamp(-LEAD, LEAD)) }
}

/// 두 끝과 거기서의 접선을 지나는 곡선.
pub struct Curve {
    ends: [P2; 2],
    ways: [P2; 2],
    /// 레일을 나누는 도막의 수.
    pub steps: usize,
}
impl Curve {
    /// `out`은 두 끝에서 토막 안으로 향하는 접선(`way_out`).
    pub fn new(ends: [P2; 2], out: [P2; 2]) -> Self {
        let [a, b] = ends;
        let chord = [b[0] - a[0], b[1] - a[1]];
        let long = js::hypot(&chord);
        let ways = [[out[0][0] * long, out[0][1] * long], [-out[1][0] * long, -out[1][1] * long]];
        let bend = js::abs(turn(chord, ways[0])) + js::abs(turn(chord, ways[1]));
        Curve { ends, ways, steps: if bend < 0.2 { 1 } else { js::ceil(2. * bend / STEP).clamp(2., 24.) as usize } }
    }
    pub fn at(&self, t: f64) -> P2 {
        let (p, q) = (t * t, t * t * t);
        let [a, b, c, d] = [2. * q - 3. * p + 1., 3. * p - 2. * q, q - 2. * p + t, q - p];
        [0, 1].map(|i| a * self.ends[0][i] + b * self.ends[1][i] + c * self.ways[0][i] + d * self.ways[1][i])
    }
    pub fn way(&self, t: f64) -> P2 {
        let [a, c, d] = [6. * t * (1. - t), 3. * t * t - 4. * t + 1., 3. * t * t - 2. * t];
        unit([0, 1].map(|i| a * (self.ends[1][i] - self.ends[0][i]) + c * self.ways[0][i] + d * self.ways[1][i]))
    }
    /// 곡선에서 옆으로 `q`만큼 떨어진 자리.
    pub fn beside(&self, t: f64, q: f64) -> P2 {
        let ([x, z], [u, v]) = (self.at(t), self.way(t));
        [x + v * q, z - u * q]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heading(degrees: f64) -> P2 {
        turned([1., 0.], degrees)
    }
    /// 굽은 선로의 두 토막은 만나는 점에서 같은 접선을 쓴다.
    #[test]
    fn neighbours_share_their_way() {
        let (a, b) = (heading(180.), heading(4.));
        let (p, q) = (way_out(a, &[b]), way_out(b, &[a]));
        assert!(js::abs(turn([-p[0], -p[1]], q)) < 1e-9);
        assert!((turn(b, q) + 2.).abs() < 1e-9);
        assert_eq!(way_out(a, &[]), a);
        // 직각으로 만나는 선로는 잇지 않는다.
        assert_eq!(way_out(a, &[heading(90.)]), a);
    }
    /// 분기기에서 갈라지는 선로는 곧은 선로의 접선으로 떠나고, 곧은 선로는 굽지 않는다.
    #[test]
    fn a_branch_leaves_along_the_through_road() {
        let (from, on, off) = (heading(180.), heading(0.), heading(3.));
        assert!(js::abs(turn(way_out(off, &[from, on]), on)) < 1e-9);
        assert!(js::abs(turn(way_out(on, &[from, off]), on)) < 1e-9);
        assert!(js::abs(turn(way_out(from, &[on, off]), from)) < 1e-9);
    }
    /// 달리는 선로에서 나가는 토막은 앞뒤 어느 쪽으로 적힌 방향이든 그 선로를 따르고, 가로지르는 토막은 따르지 않는다.
    #[test]
    fn a_piece_leaves_along_the_running_road() {
        let own = heading(7.);
        for road in [heading(0.), heading(180.)] {
            assert!(js::abs(turn(way_along(own, road), heading(0.))) < 1e-9);
        }
        assert_eq!(way_along(own, heading(60.)), own);
        // 가장 크게 돌린 20 m 토막도 침목의 끝이 자갈의 어깨를 넘지 않는다.
        let c = Curve::new([[0., 0.], [20., 0.]], [way_along([1., 0.], heading(12.)), [-1., 0.]]);
        let off = js::max_of((0..=20).map(|k| js::abs(c.at(f64::from(k) / 20.)[1])));
        assert!((0.4..1.7 - 1.235).contains(&off), "{off}");
    }
    /// 끝점은 그대로이고, 가장 크게 돌려도 노반의 어깨를 벗어나지 않는다.
    #[test]
    fn the_curve_keeps_its_ends() {
        let ends = [[10., 5.], [30., 5.]];
        let c = Curve::new(ends, [turned([1., 0.], MOST), turned([-1., 0.], -MOST)]);
        for (t, end) in [(0., ends[0]), (1., ends[1])] {
            let p = c.at(t);
            assert!(js::hypot(&[p[0] - end[0], p[1] - end[1]]) < 1e-9);
        }
        assert!(js::abs(turn([1., 0.], c.way(0.)) - MOST) < 1e-9 && js::abs(turn([1., 0.], c.way(1.)) + MOST) < 1e-9);
        let off = js::abs(c.at(0.5)[1] - 5.);
        assert!((0.3..0.31).contains(&off), "{off}");
        assert_eq!(Curve::new(ends, [[1., 0.], [-1., 0.]]).steps, 1);
    }
}

//! 둑 위에서 다른 노선의 선로를 사이에 둔 두 본선. 노반의 슬래브는 선로마다 좁게 깔리므로, 옆
//! 선로의 분기기 구간(loop_fill)이 끝나면 사이가 땅까지 뚫려 보인다.
use super::ballast::ballast;
use super::bridges::spans;
use super::geometry::*;
use super::other_lines::rise;
use super::rail_ground::rail_decks;
use super::stations::neighbour::{Neighbour, neighbour_roads};
use super::turnout::platform_reach;
use crate::course::Course;
use crate::js;

/// `left`와 `right` 사이가 한 노반인가: 같은 높이의 옆 선로가 있고 내려가는 선로는 없다.
/// 승강장의 바닥은 역이 깐다.
pub fn one_bed(c: &Course, a: f64, z: f64, left: &dyn Fn(f64) -> f64, right: &dyn Fn(f64) -> f64) -> bool {
    let mid = (a + z) / 2.;
    let st = c.nearest(mid);
    if !st.absent && js::abs(st.d - mid) < platform_reach(c, st, mid - st.d) {
        return false;
    }
    let mut level = false;
    for road in neighbour_roads(c, a, z) {
        if !(left(mid)..right(mid)).contains(&road.axis(c, mid)) {
            continue;
        }
        let rise = [a, mid, z].map(|d| road.rise(c, d));
        if rise.iter().any(|y| *y < -0.3) {
            return false;
        }
        level |= rise.iter().all(|y| *y < 0.3);
    }
    level
}
/// 이보다 벌어지면 두 선로가 저마다의 둑을 갖고, 사이의 풀밭은 땅의 몫이다.
const TOGETHER: f64 = 9.;
/// 선로의 슬래브가 제 중심에서 이만큼까지 깔린다. 바닥은 그 밑으로 조금 들어간다.
const SLAB: f64 = 2.38;
/// 망우선에서 본 옆 노선의 두 선로 사이. 그 노선이 제 연선을 스스로 짓지 않는 곳이라, 선로마다 좁게 깔린
/// 노반 사이로 땅 밑이 비쳐 보였다. 높이가 비슷하게 나란한 두 선로 사이만 자갈로 메운다.
pub fn neighbour_floor(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let mid = (a + z) / 2.;
    let st = c.nearest(mid);
    let station = !st.absent && js::abs(st.d - mid) < platform_reach(c, st, mid - st.d);
    let bridge = rail_decks(c).iter().any(|s| z > s.a && a < s.z) || spans(c).iter().any(|s| z > s.a && a < s.b);
    if b.part || c.line.code != "KfG" || !c.line.shared || station || bridge || c.tunnel(a) || c.tunnel(z) {
        return;
    }
    let mut roads: Vec<Neighbour> = neighbour_roads(c, a, z).into_iter().filter(|r| !r.self_drawn(c, mid)).collect();
    js::sort_by(&mut roads, |p, q| p.axis(c, mid) - q.axis(c, mid));
    for pair in roads.windows(2) {
        let [p, q] = [&pair[0], &pair[1]];
        let (from, to) = (js::max(p.a, q.a), js::min(p.z, q.z));
        let wide = |d: f64| q.axis(c, d) - p.axis(c, d);
        let floor = |d: f64| (wide(d) / 2. - SLAB).max(0.01);
        let level = [from, to].iter().all(|&d| js::abs(p.rise(c, d) - q.rise(c, d)) < 0.6 && js::abs(p.rise(c, d)) < 2.);
        // 이 열차의 두 선로가 사이에 있으면 제 노반이 깔린다.
        let own = [0., crate::scene::way::gap_at(c, mid)].iter().any(|x| (p.axis(c, mid)..q.axis(c, mid)).contains(x));
        let close = [from, to].iter().all(|&d| wide(d) < TOGETHER);
        let w = js::max(floor(from), floor(to));
        let Some((i, _)) = p.lift().filter(|_| to - from > 0.1 && level && close && !own && w > 0.1) else { continue };
        let centre = |d: f64| (p.axis(c, d) + q.axis(c, d)) / 2.;
        let half = |d: f64| floor(d) / w;
        let form = Sweep { shift: Some(&centre), stretch: Some(&half), ..Sweep::default() };
        b.raised((i, rise), || b.sweep_with(ballast(&b.kit), from, to, &[P(-w, -0.42), P(w, -0.42)], 0xc2bbb0, 1.48, 3., form));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::way::outer_axis;
    use crate::seoul::network::{Database, departure_of};

    /// 능곡 남쪽: 행신로 다리 앞은 서해선까지 한 노반이고, 서해선이 굴로 내려가는 곳은 아니다.
    #[test]
    fn the_bed_is_one_until_the_seohae_line_goes_down() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure_of(&db, "Kc");
        let c = Course::new(&plan.line, 1., &tracks);
        let st = c.stations.iter().find(|s| s.stop.name == "능곡").unwrap().d;
        let bed = |u: f64| one_bed(&c, st + u, st + u + 8., &|d| outer_axis(&c, d, -1.), &|d| outer_axis(&c, d, 1.));
        assert!(bed(378.));
        assert!(!bed(760.));
    }
}

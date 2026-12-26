//! 둑 위에서 다른 노선의 선로를 사이에 둔 두 본선. 노반의 슬래브는 선로마다 좁게 깔리므로, 옆
//! 선로의 분기기 구간(loop_fill)이 끝나면 사이가 땅까지 뚫려 보인다.
use super::stations::neighbour::neighbour_roads;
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

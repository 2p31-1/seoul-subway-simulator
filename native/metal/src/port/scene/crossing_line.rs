//! 다른 계통이 이 선로의 위를 건너는 자리. 그 계통의 기준 선형으로 레일과 상판, 기둥을 놓으므로 어느 쪽 장면에서도
//! 같은 곳에 있다. 검암의 독정 쪽에서 인천2호선이 공항철도의 위를 지나는 곳에만 있다(OSM layer 2, 사진 46867).
//! 그 노선의 검암역은 이 노선의 검암역에 함께 붙는다(`station_beside`). 열차는 그리지 않는다.
use super::airport_beside::airport;
use super::other_lines::settle;
use super::pits::platforms;
use super::turnout::platform_end;
use super::way::gap_at;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::WEB_LOOK;
use std::sync::Arc;

/// 두 하행 선로가 만나는 자리: 공항철도 검암에서 계양 쪽으로, 인천2호선 검암에서 독정 쪽으로(OSM).
const MEETS: [f64; 2] = [144., 83.];
/// 인천2호선 승강장의 끝에서 독정 쪽으로 그리는 길이. 어디까지 보이는지로 정한 추정이다.
const REACH: f64 = 420.;
/// 승강장의 반대쪽 끝에서 검바위 쪽으로 그리는 길이. 추정이다.
const BEYOND: f64 = 300.;

/// 위를 건너는 계통들의 기준 선형.
pub fn courses(c: &Course) -> &[Arc<Course>] {
    c.track.crossed.as_ref().map_or(&[], |crossed| crossed.courses())
}
/// 검암에서 엇갈려 지나는 상대 노선과 그 검암역. 한 역의 승강장이 아니라 100 m쯤 떨어진 두 건물이라 `partners`에는 넣지 않는다.
/// 거기에 넣으면 두 역이 바닥과 대합실을 나누어 짓는다. `c`는 기준 선형이다.
pub fn station_beside<'a>(c: &'a Course, code: &str) -> Option<(&'a Arc<Course>, &'a Platform)> {
    if WEB_LOOK {
        return None;
    }
    let (o, there) = match (&*c.line.code, code) {
        ("Ke", "A07") => (courses(c).first()?, "I207"),
        ("Kb", "I207") => (airport(c)?, "A07"),
        _ => return None,
    };
    o.stations.iter().find(|s| s.stop.code == there).map(|st| (o, st))
}
/// 이 선형에서 건너는 자리와, 그리는 구간의 두 끝(건너는 계통의 거리). 구간은 승강장을 지나간다. 승강장 옆에서 `track_span`은
/// 레일만 놓고, 바닥판은 역의 모형에 있다.
struct Place(Option<(f64, [f64; 2])>);
fn place(c: &Course, o: &Course) -> Place {
    let find = || {
        let own = c.stations.iter().find(|s| s.stop.code == "A07")?;
        let st = o.stations.iter().find(|s| s.stop.code == "I207")?;
        let p = o.frame(st.d - o.dir * MEETS[1]);
        let at = settle(c, own.d - c.dir * MEETS[0], p.x, p.z);
        let back = platform_end(o, st, -o.dir) - o.dir * REACH;
        let on = platform_end(o, st, o.dir) + o.dir * BEYOND;
        Some((at, [js::min(back, on), js::max(back, on)]))
    };
    Place(find())
}
/// `a`~`z`에서 위를 건너는 계통과 그리는 구간. 건너는 자리가 든 토막 하나만 받는다.
pub fn over(c: &Course, a: f64, z: f64) -> Option<(Arc<Course>, [f64; 2])> {
    if WEB_LOOK {
        return None;
    }
    let o = courses(c).first()?;
    let (at, span) = c.memo.peek(|| place(c, o)).0?;
    (a <= at && at < z).then(|| (o.clone(), span))
}
/// 위를 건너는 상판이나 그 노선의 역이 덮는 땅인가. 나무의 우듬지가 뚫지 않게 거기에는 심지 않는다. `room`은 우듬지의 반지름.
pub fn under(c: &Course, x: f64, z: f64, room: f64) -> bool {
    /// 두 선로를 싣는 상판의 가운데에서 난간 밖까지보다 조금 넓다(추정).
    const HALF: f64 = 6.;
    /// 승강장의 바깥 끝에서 역의 벽과 처마까지(추정).
    const EAVES: f64 = 1.5;
    /// 상판의 자취와 거기서의 반너비. 8 m마다 하나라 그 사이에서도 0.4 m 안이다.
    struct Trail(Vec<[f64; 3]>);
    let Some(o) = courses(c).first().filter(|_| !WEB_LOOK) else { return false };
    let trail = || {
        let Some((_, [from, to])) = place(c, o).0 else { return Trail(vec![]) };
        let Some(st) = o.stations.iter().find(|s| s.stop.code == "I207") else { return Trail(vec![]) };
        let wide = js::max_of(platforms(o, st).iter().map(|p| p[1])) - gap_at(o, st.d) / 2. + EAVES;
        let ends = [platform_end(o, st, -1.) - 8., platform_end(o, st, 1.) + 8.];
        let spot = |d: f64| {
            let p = o.place(d, gap_at(o, d) / 2. * o.layout_sign(d), 0.);
            [p.x, p.z, if (ends[0]..ends[1]).contains(&d) { js::max(HALF, wide) } else { HALF }]
        };
        Trail(js::through(from, to, 8.).map(spot).collect())
    };
    c.memo.peek(trail).0.iter().any(|p| js::hypot(&[p[0] - x, p[1] - z]) < p[2] + room)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::Database;

    #[test]
    fn one_section_of_the_airport_line_carries_the_viaduct() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let c = &db.trunk("Ke")[0];
        let found: Vec<_> = js::upto(0., c.length, 60.).filter_map(|a| Some((a, over(c, a, a + 60.)?))).collect();
        assert_eq!(found.len(), 1);
        let (a, (o, [from, to])) = &found[0];
        assert_eq!(&*o.line.code, "Kb");
        // 상판은 이 토막의 선로 위를 지난다.
        let meets = js::through(*from, *to, 1.).any(|u| {
            let p = o.frame(u);
            js::through(*a, a + 60., 1.).any(|d| {
                let q = c.frame(d);
                js::hypot(&[p.x - q.x, p.z - q.z]) < 1.5 && p.y - q.y > 9.
            })
        });
        assert!(meets, "{from} {to}");
        // 승강장 앞에서 끊기지 않고 그 너머까지 이어진다.
        let st = o.stations.iter().find(|s| s.stop.code == "I207").unwrap();
        let [low, high] = [platform_end(o, st, -1.), platform_end(o, st, 1.)];
        let [back, on] = if o.dir > 0. { [low - from, to - high] } else { [to - high, low - from] };
        assert!(js::abs(back - REACH) < 0.01 && js::abs(on - BEYOND) < 0.01, "{back} {on}");
        // 인천2호선의 장면에는 건너는 계통이 없다.
        assert!(courses(o).is_empty());
    }
    /// 두 노선의 검암역은 서로에게만 붙고, 높이와 자리는 저마다 제 선형의 것이다.
    #[test]
    fn the_two_stations_of_geomam_know_each_other() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for (key, code, other, there) in [("Ke", "A07", "Kb", "I207"), ("Kb", "I207", "Ke", "A07")] {
            let c = &db.trunk(key)[0];
            let (o, st) = station_beside(c, code).expect("상대 역이 없다");
            assert_eq!((&*o.line.code, &*st.stop.code), (other, there));
            for s in c.stations.iter().filter(|s| s.stop.code != code) {
                assert!(station_beside(c, &s.stop.code).is_none(), "{key} {}", s.stop.name);
            }
        }
    }
}

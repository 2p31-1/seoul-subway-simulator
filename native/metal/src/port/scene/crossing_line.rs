//! 다른 계통이 이 선로의 위나 밑을 엇갈려 지나는 자리. 그 계통의 기준 선형으로 레일과 상판, 기둥을 놓으므로 어느 쪽 장면에서도
//! 같은 곳에 있다. 두 곳에 있다. 검암의 독정 쪽에서는 인천2호선이 공항철도의 위를 지난다(OSM layer 2, 사진 46867).
//! 그 노선의 검암역은 이 노선의 검암역에 함께 붙는다(`station_beside`). 의정부 북쪽에서는 1호선의 고가가 경전철의 밑을 지난다.
//! 배경 선로에는 1호선의 고가가 없어(지도의 본선은 의정부 북쪽 455 m의 다리 앞에서 끝난다) 경전철의 장면에서는 옆의 교외선만
//! 허공을 건넜다. 열차는 그리지 않는다.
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

/// 경전철과 1호선의 두 하행 선로가 만나는 땅 위의 자리(x, z)와, 흥선에서 의정부중앙 쪽으로 거기까지의 거리.
const UIJEONGBU: ([f64; 2], f64) = ([5964.75, -19705.5], 713.);
/// 의정부 북쪽에서 1호선 하행의 배경 선로가 끝나는 지도의 마디. 고가는 여기서 이어받는다.
const HANDOVER: [f64; 2] = [5997.6, -19390.5];
/// 가능의 승강장 끝에서 이만큼 앞까지 그린다. 승강장 옆에서는 바닥판을 역의 모형이 놓으므로 역에 닿지 않게 한다.
const BEFORE: f64 = 10.;

/// 위나 밑을 엇갈려 지나는 계통들의 기준 선형.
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
    // 의정부와 가능 사이에서 배경 선로가 비는 곳. 1호선의 고가는 지도의 마디에서 가능의 승강장 앞까지다.
    let north_of_uijeongbu = || {
        let ([x, z], ahead) = UIJEONGBU;
        let own = c.stations.iter().find(|s| s.stop.code == "U115")?;
        let [south, north] = ["110", "109"].map(|code| o.stations.iter().find(|s| s.stop.code == code));
        let (south, north) = (south?, north?);
        let at = settle(c, own.d + c.dir * ahead, x, z);
        let from = settle(o, south.d - o.dir * 400., HANDOVER[0], HANDOVER[1]);
        let to = platform_end(o, north, o.dir) + o.dir * BEFORE;
        Some((at, [js::min(from, to), js::max(from, to)]))
    };
    if c.line.code.starts_with("Kj") {
        return Place(north_of_uijeongbu());
    }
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
/// `a`~`z`에서 위나 밑을 지나는 계통과 그리는 구간. 건너는 자리가 든 토막 하나만 받는다.
pub fn over(c: &Course, a: f64, z: f64) -> Option<(Arc<Course>, [f64; 2])> {
    if WEB_LOOK {
        return None;
    }
    let o = courses(c).first()?;
    let (at, span) = c.memo.peek(|| place(c, o)).0?;
    (a <= at && at < z).then(|| (o.clone(), span))
}
/// 이 자리에서 고가가 보일 만한가. 이 노선의 거리가 아니라 땅 위의 거리로 잰다. 경전철은 의정부에서 이 고가의 남쪽 끝을 400 m쯤 옆으로
/// 지난 뒤 2.2 km를 돌아서야 그 위를 건너고(셈), 건넌 뒤에도 창밖에 고가가 남는다. `c`는 기준 선형이다.
pub fn in_sight(c: &Course, x: f64, z: f64) -> bool {
    /// 선로의 토막을 앞쪽으로 짓는 거리(`world/stream.rs`)만큼은 된다.
    const SIGHT: f64 = 800.;
    trail(c).iter().any(|p| js::hypot(&[p[0] - x, p[1] - z]) < SIGHT)
}
/// 고가의 승강장을 함께 짓는 이 노선의 역. 그 역이 없는 동안 고가를 그리면 승강장 옆의 레일이 허공에 뜬다.
pub fn hall(c: &Course) -> Option<&'static str> {
    (c.line.code == "Ke").then_some("A07")
}
/// 엇갈려 지나는 상판이나 그 노선의 역이 덮는 땅인가. 나무의 우듬지가 뚫지 않게 거기에는 심지 않는다. `room`은 우듬지의 반지름.
pub fn under(c: &Course, x: f64, z: f64, room: f64) -> bool {
    trail(c).iter().any(|p| js::hypot(&[p[0] - x, p[1] - z]) < p[2] + room)
}
/// `level`에 놓인 상판의 기둥이 `x`, `z`에 서면 그 밑을 지나는 계통의 상판을 뚫는가. 3 m 넘게 낮은 것만 본다(`other_lines::blocks`).
pub fn below(c: &Course, x: f64, z: f64, level: f64) -> bool {
    /// 경전철 기둥의 반지름(`uline_deck::pier`)에 조금 더한 값.
    const PIER: f64 = 1.;
    trail(c).iter().any(|p| p[3] < level - 3. && js::hypot(&[p[0] - x, p[1] - z]) < p[2] + PIER)
}
/// 상판의 자취: 가운데의 x와 z, 거기서의 반너비, 레일의 높이. 8 m마다 하나라 그 사이에서도 0.4 m 안이다.
fn trail(c: &Course) -> &[[f64; 4]] {
    /// 두 선로를 싣는 상판의 가운데에서 난간 밖까지보다 조금 넓다(추정).
    const HALF: f64 = 6.;
    /// 승강장의 바깥 끝에서 역의 벽과 처마까지(추정).
    const EAVES: f64 = 1.5;
    struct Trail(Vec<[f64; 4]>);
    let Some(o) = courses(c).first().filter(|_| !WEB_LOOK) else { return &[] };
    let trail = || {
        let Some((_, [from, to])) = place(c, o).0 else { return Trail(vec![]) };
        // 1호선의 고가에는 역이 없다.
        let hall = o.stations.iter().find(|s| s.stop.code == "I207").map(|st| {
            let wide = js::max_of(platforms(o, st).iter().map(|p| p[1])) - gap_at(o, st.d) / 2. + EAVES;
            (platform_end(o, st, -1.) - 8., platform_end(o, st, 1.) + 8., js::max(HALF, wide))
        });
        let spot = |d: f64| {
            let p = o.place(d, gap_at(o, d) / 2. * o.layout_sign(d), 0.);
            let wide = hall.filter(|(from, to, _)| (*from..*to).contains(&d)).map_or(HALF, |h| h.2);
            [p.x, p.z, wide, p.y]
        };
        Trail(js::through(from, to, 8.).map(spot).collect())
    };
    &c.memo.peek(trail).0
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
    /// 경전철의 장면에서 1호선의 고가는 배경 선로가 끝나는 자리에서 가능의 승강장 앞까지, 경전철의 밑을 지난다. 경전철의 토막
    /// 하나가 통째로 짓는다. 웹판의 모습에는 없다.
    #[test]
    fn line_one_passes_under_the_light_rail() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for key in ["Kj", "KjD"] {
            let c = &db.trunk(key)[0];
            let found: Vec<_> = js::upto(0., c.length, 60.).filter_map(|a| Some((a, over(c, a, a + 60.)?))).collect();
            if WEB_LOOK {
                assert!(found.is_empty() && courses(c).is_empty(), "{key}");
                continue;
            }
            assert_eq!(found.len(), 1, "{key}");
            let (a, (o, [from, to])) = &found[0];
            assert_eq!(&*o.line.code, "K1");
            let meets = js::through(*from, *to, 1.).any(|u| {
                let p = o.frame(u);
                js::through(*a, a + 60., 1.).any(|d| {
                    let q = c.frame(d);
                    js::hypot(&[p.x - q.x, p.z - q.z]) < 1.5 && q.y - p.y > 6.
                })
            });
            assert!(meets, "{key}: {from} {to}");
            // 두 역 사이에 들고, 승강장에는 닿지 않는다.
            let [south, north] = ["110", "109"].map(|code| o.stations.iter().find(|s| s.stop.code == code).unwrap());
            let [low, high] = if o.dir > 0. { [north, south] } else { [south, north] };
            assert!(*from > platform_end(o, low, 1.) && *to < platform_end(o, high, -1.), "{key}: {from} {to}");
            assert!((650. ..950.).contains(&(to - from)), "{key}: 길이 {:.0}", to - from);
            // 경전철의 기둥은 그 상판을 비키고, 1호선의 기둥은 제자리에 선다.
            let p = o.frame((from + to) / 2.);
            assert!(below(c, p.x, p.z, p.y + 7.) && !below(c, p.x, p.z, p.y), "{key}");
        }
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

//! 신내의 정차점 너머에서 차량기지로 들어가는 본선. 전에는 마지막 두 점의 방향으로 곧게 그어, 지도의 선로에서 승강장 끝에서
//! 0.5 m, 170 m 너머에서 1.8 m 북쪽으로 벗어났다. 그만큼 북쪽의 셋째 인입선(OSM 864037260)에 다가가 있었다.
use crate::seoul::network::XY;

/// 지도의 마디(OSM 769802933). 측선의 자료와 같은 0.1 m 자리다. 마지막 점 너머는 곧게 긋고, 갈리는 마디까지는
/// `terminal_yards`의 표가 옮긴다.
const BEYOND: [XY; 3] = [[11233., -5134.8], [11290.8, -5112.2], [11354., -5085.7]];

/// 정차점 너머의 선로를 점열에 잇는다. 나가는 열차에는 거리가 음수인 점이 앞에 붙는다.
pub fn extend(path: &mut Vec<[f64; 3]>, down: bool) {
    let end = if down { path[path.len() - 1] } else { path[0] };
    let way = if down { 1. } else { -1. };
    let (mut at, mut tail) = (end, vec![]);
    for [x, z] in BEYOND {
        at = [x, z, at[2] + way * (x - at[0]).hypot(z - at[1])];
        tail.push(at);
    }
    if down {
        path.extend(tail);
    } else {
        tail.reverse();
        path.splice(..0, tail);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::Database;

    /// 두 방향의 선로가 정차점 너머에서 지도의 본선을 따르고, 셋째 인입선과는 두 열차가 설 만큼 떨어진다. 전에는 인입선의 마디에서
    /// 4.7 m였다.
    #[test]
    fn the_main_past_sinnae_follows_the_map() {
        /// 셋째 인입선의 마디. 승강장의 끝에서 가깝다.
        const LEAD: XY = [11269.4, -5126.1];
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        for c in db.trunk("K6") {
            let st = c.stations.iter().find(|s| s.stop.code == "648").unwrap();
            let away = |[x, z]: XY| {
                let near = (-20..=1000).map(|i| c.frame(st.d + c.dir * f64::from(i) * 0.25));
                near.map(|p| (p.x - x).hypot(p.z - z)).fold(f64::INFINITY, f64::min)
            };
            for p in BEYOND {
                println!("{} {p:?}: {:.2} m", c.dir, away(p));
                assert!(away(p) < 0.5, "{} {p:?} {:.2}", c.dir, away(p));
            }
            println!("{} 셋째 인입선까지 {:.2} m", c.dir, away(LEAD));
            assert!(away(LEAD) > 5., "{} {:.2}", c.dir, away(LEAD));
            let tight = (-20..=90).map(|i| c.curvature(st.d + c.dir * f64::from(i) * 2.).abs()).fold(0., f64::max);
            assert!(tight < 1. / 400., "{} 반지름 {:.0} m", c.dir, 1. / tight);
        }
    }
}

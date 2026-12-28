//! 두정 남쪽에서 천안으로 가는 두 완행 선로가 고가로 오르고, 그 사이로 경부 본선이 지나간다. 하행의 고가(OSM 482424286)가
//! 본선을 비스듬히 넘고 상행의 고가(624255521)는 서쪽에서 나란하다. 다리의 자리는 지도의 것이고 높이는 추정이다.
use crate::course::Course;
use crate::js;
use crate::lines::{mix, smoothstep};

/// 완행의 다리의 북쪽 끝과 남쪽 끝. 하행의 것이다. 상행은 131 m 남쪽에서 시작하지만 한 구간으로 짓는다.
pub const BRIDGE: [f64; 4] = [15199., 82135., 15094., 82621.];
/// 그 밑을 지나는 본선과 옆 선로의 [z, 레일 높이]. 북쪽 끝은 두정 구내, 남쪽 끝은 천안 앞의 완행과 같은 높이이고, 사이는
/// 땅의 높이(line1_profile.rs)에 맞춘 추정이다. 완행의 다리는 7.5 m쯤 위다.
const RAILS: [[f64; 2]; 9] = [
    [81510., 52.9], [81690., 50.6], [81950., 47.9], [82150., 45.7], [82330., 44.5], [82500., 43.5], [82700., 42.4], [83100., 41.2],
    [83500., 40.1],
];
/// 두 본선의 가운데(OSM 1205424181, 571156258, 571156257).
const MAINS: [[f64; 2]; 9] = [
    [15144.6, 81771.], [15160.2, 81998.], [15169.6, 82139.], [15172., 82303.], [15164.2, 82421.], [15161.2, 82484.], [15156.8, 82555.],
    [15144.7, 82729.], [15079.5, 83109.],
];
/// 본선의 서쪽에서 갈라지는 측선(OSM 624255491)의 북쪽 끝.
const SIDING: [[f64; 2]; 2] = [[15152.2, 82496.9], [15110.9, 82773.3]];

fn here(c: &Course, x: f64, z: f64) -> bool {
    !crate::material::WEB_LOOK
        && c.line.shared
        && c.line.code.starts_with("K1")
        && (14950. ..15260.).contains(&x)
        && (RAILS[0][0]..RAILS[RAILS.len() - 1][0]).contains(&z)
}
/// 본선의 레일 높이와 그 높이를 따르는 몫. 두 끝에서 0이다.
pub fn rail(c: &Course, x: f64, z: f64) -> Option<(f64, f64)> {
    if !here(c, x, z) {
        return None;
    }
    let last = RAILS.len() - 1;
    let i = RAILS[1..last].iter().filter(|p| p[0] <= z).count();
    let ([a, p], [b, q]) = (RAILS[i], RAILS[i + 1]);
    let end = js::min(z - RAILS[0][0], RAILS[last][0] - z);
    Some((mix(p, q, (z - a) / (b - a)), smoothstep(0., 60., end)))
}
/// 땅을 본선보다 낮게 고를 자리. 40 m마다 있다.
pub fn spots(c: &Course) -> Vec<[f64; 3]> {
    let mut out = vec![];
    for w in MAINS.windows(2) {
        let n = js::ceil(js::hypot(&[w[1][0] - w[0][0], w[1][1] - w[0][1]]) / 40.);
        for i in js::range(0., n) {
            let [x, z] = [0, 1].map(|k| mix(w[0][k], w[1][k], i / n));
            out.extend(rail(c, x, z).map(|(y, _)| [x, y, z]));
        }
    }
    out
}
/// 고가의 기둥이 이 자리에 서면 본선이나 측선의 열차에 닿는가.
pub fn blocked(c: &Course, x: f64, z: f64) -> bool {
    // 기둥의 반(1.2 m)과 열차의 여유(1.6 m)에, 본선은 두 선로 사이의 반(2.1 m)을 더한다.
    const ROOM: f64 = 3.;
    let near = |line: &[[f64; 2]], room: f64| {
        line.windows(2).any(|w| {
            let ([a, b], [u, v]) = (w[0], w[1]);
            let (dx, dz) = (u - a, v - b);
            let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)));
            js::hypot(&[a + t * dx - x, b + t * dz - z]) < room
        })
    };
    here(c, x, z) && (near(&MAINS, ROOM + 2.1) || near(&SIDING, ROOM))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::rail_ground::rail_decks;
    use crate::seoul::map::l1::decks_part;
    use crate::seoul::network::Database;

    /// 하행이 본선 위에 있는 동안 두 레일의 높이 차에 전차선과 거더가 들어가고, 거기가 다리 위다. 두 끝에서는 높이가 이어진다.
    #[test]
    fn the_down_road_clears_the_mains_it_crosses() {
        if crate::material::WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1S");
        let [from, to] = decks_part(&c).unwrap();
        let (mut over, mut wrong) = (0, vec![]);
        for d in js::through(from, to + 1200., 5.) {
            for (x, up) in [(0., 0.), (crate::scene::way::gap_at(&c, d), c.beside(d))] {
                let p = c.place(d, x * c.layout_sign(d), 0.);
                let Some((y, part)) = rail(&c, p.x, p.z) else { continue };
                let own = p.y + up;
                if blocked(&c, p.x, p.z) {
                    over += 1;
                    if own - y < 7. || !rail_decks(&c).iter().any(|s| d > s.a && d < s.z) {
                        wrong.push(format!("{:.0}: {own:.1} {y:.1}", p.z));
                    }
                }
                if part < 0.5 && (own - y).abs() > 1. {
                    wrong.push(format!("끝 {:.0}: {own:.1} {y:.1}", p.z));
                }
            }
        }
        // 하행이 두 본선의 폭을 비스듬히 지나는 30 m쯤이다.
        assert!(over > 4 && wrong.is_empty(), "{over} {wrong:#?}");
    }
}

//! 1호선에서 본 금천구청 남쪽의 시흥연결선. 광명을 지나는 고속열차가 두 본선 사이를 내려가 굴로 드는 비탈이 땅에
//! 묻히지 않는지 본다. 땅은 1호선의 레일을 따라 고르므로, 그 비탈을 따로 비우지 않으면 레일과 열차가 땅속에 놓인다.
use super::land;
use seoul_port::js;
use seoul_port::scene::land::{Land, Surface};
use seoul_port::scene::other_lines::{axis, line_code, other_roads, rise};
use seoul_port::scene::way::{far_siding_at, siding_at};

#[test]
fn the_ramp_to_gwangmyeong_is_not_buried_beside_line_one() {
    let mut wrong = vec![];
    for (key, dir) in ["K1S", "K1D"].into_iter().flat_map(|key| [1., -1.].map(|dir| (key, dir))) {
        let (seen, ground) = land(key, dir);
        // 두 방향의 장면은 모두 기준 선형에서 짓는다.
        let c = seen.map();
        let st = c.stations.iter().find(|s| s.stop.code == "P144").unwrap().d;
        let probe = st + 600. * c.dir;
        let roads: Vec<_> = other_roads(&c).filter(|(i, [a, z])| line_code(&c, *i) == Some("K1G") && *a < probe && probe < *z).collect();
        assert_eq!(roads.len(), 2, "{key} {dir}");
        let (mut deep, mut lowest) = (0, 0f64);
        // 어귀는 두 선로가 함께 쓴다. 비탈은 먼저 끝나는 선로에 맞춘다.
        let mouth = roads.iter().map(|(_, [a, z])| (if c.dir > 0. { *z } else { *a } - st) * c.dir).fold(f64::INFINITY, js::min);
        for (i, _) in roads {
            let spot = |t: f64, off: f64| {
                let d = st + t * c.dir;
                c.place(d, (axis(&c, i, d) + off) * c.layout_sign(d), rise(&c, i, d))
            };
            // 차의 너비만큼, 레일의 자갈까지 땅 위에 있다.
            for t in js::upto(400., mouth - 0.5, 2.) {
                for off in [-1.6, 0., 1.6] {
                    let p = spot(t, off);
                    let open = ground.hollow(p.x, p.z);
                    let over = ground.ground(p.x, p.z) - p.y;
                    if !open && over > -0.3 {
                        wrong.push(format!("{key} {dir:+} {t:.0} m {off:+}: 땅이 레일보다 {over:+.2} m"));
                    }
                    deep += usize::from(open && over > 0.);
                    lowest = js::min(lowest, -over);
                }
                // 옆의 본선 밑까지 비우지는 않는다.
                let d = st + t * c.dir;
                for x in [siding_at(&c, d), far_siding_at(&c, d)].into_iter().filter(|_| t > mouth - 200.) {
                    let p = c.place(d, x * c.layout_sign(d), 0.);
                    if ground.hollow(p.x, p.z) {
                        wrong.push(format!("{key} {dir:+} {t:.0} m: 본선 {x:.2}의 밑이 비었음"));
                    }
                }
            }
            // 굴은 짓지 않으므로 어귀 뒤에서는 땅이 이어진다. 굴의 천장은 레일에서 5.6 m로 어림했다.
            for past in js::upto(6., 60., 4.) {
                let (p, q) = (spot(mouth - 0.5, 0.), spot(mouth - 10.5, 0.));
                let [x, z] = [p.x + (p.x - q.x) * past / 10., p.z + (p.z - q.z) * past / 10.];
                let over = ground.ground(x, z) - p.y;
                if ground.hollow(x, z) || over < 5.6 {
                    wrong.push(format!("{key} {dir:+} 어귀 뒤 {past:.0} m: 구멍 {}, 땅 {over:+.2} m", ground.hollow(x, z)));
                }
            }
        }
        println!("{key} {dir:+}: 비우지 않으면 묻힐 자리 {deep}곳, 가장 깊은 곳 {:.1} m", -lowest);
        assert!(deep > 100, "{key} {dir}: {deep}");
    }
    wrong.truncate(30);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

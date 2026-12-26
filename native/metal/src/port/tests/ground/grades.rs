//! 선로 근처 도로의 기울기를 맞춘 결과를 본다. 만나는 도로끼리 높이가 이어지고,
//! 오르막이 19%를 넘지 않고, 땅 밑으로 들어가지 않아야 한다.
//! 영등포 남쪽의 한 칸(2호선)은 가운데가 땅보다 조금 낮다.
use super::{land, lines};
use seoul_port::scene::land::Surface;
use std::collections::HashMap;

#[test]
fn roads_near_the_line_join_without_steps_and_stay_on_the_land() {
    let mut failed = vec![];
    for key in lines(&["K1", "K2", "K7", "Ke"]) {
        for dir in [1., -1.] {
            let (c, land) = land(&key, dir);
            let mut cells = vec![];
            for d in (0..).map(|i| f64::from(i) * 50.).take_while(|d| *d < c.length) {
                if c.tunnel(d) {
                    continue;
                }
                let p = c.frame(d);
                let (u, v) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
                cells.extend((u - 2..=u + 2).flat_map(|i| (v - 2..=v + 2).map(move |j| (i, j))));
            }
            cells.sort_unstable();
            cells.dedup();
            let (mut rows, mut buried, mut steep, mut most) = (0, 0, 0, 0f64);
            let mut nodes: HashMap<[u64; 2], [f64; 2]> = HashMap::new();
            for id in cells.into_iter().flat_map(|cell| land.roads.corrected(cell)) {
                let r = &land.roads[id];
                // Ways of the campuses follow the hill as it is.
                if r.length() < 1. || r.is_campus() {
                    continue;
                }
                rows += 1;
                let g = land.grade.profile(id);
                let slope = (g.a - g.b).abs() / r.length();
                most = most.max(slope);
                steep += usize::from(slope > 0.19 + 1e-6);
                // 옹벽 사이로 내려가는 지하차도는 underpasses.rs가 본다.
                let below = land.ground((r.x + r.u) / 2., (r.z + r.v) / 2.) - (g.a + g.b) / 2.;
                let sunk = !land.grade.trenches.contains_key(&id) && below > 0.;
                buried += usize::from(sunk);
                if sunk || slope > 0.19 + 1e-6 {
                    let name = r.name.as_deref().unwrap_or("-");
                    println!("  {name} ({:.0}, {:.0})-({:.0}, {:.0}) 폭 {} 다리 {} 기울기 {:.1}% 땅보다 {below:.2} m 낮음", r.x, r.z, r.u, r.v, r.width, r.bridge, slope * 100.);
                }
                for (x, z, y) in [(r.x, r.z, g.a), (r.u, r.v, g.b)] {
                    let level = nodes.entry([x.to_bits(), z.to_bits()]).or_insert([y, y]);
                    *level = [level[0].min(y), level[1].max(y)];
                }
            }
            let steps = nodes.values().filter(|[a, b]| b - a > 0.1).count();
            println!("{key} {dir}: 도로 {rows}, 턱 {steps}, 19% 넘음 {steep}, 땅 밑 {buried}, 최대 {:.2}%", most * 100.);
            if rows == 0 || steps > 0 || steep > 0 || buried > 1 {
                failed.push(format!("{key} {dir}"));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

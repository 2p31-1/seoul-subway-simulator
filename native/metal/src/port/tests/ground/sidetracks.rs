//! 지도의 측선이 땅에서 뜨지 않고 서로 이어지는지 본다. 자리와 모양은 그려지는
//! 그대로 읽는다. 측선은 배경이고 열차가 다니지 않는다.
use super::{land, lines};
use seoul_port::material::{Mat, Surfaces};
use seoul_port::model::Model;
use seoul_port::scene::daebang::underpass_roof;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::Surface;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

type Columns = [[f64; 3]; 4];
fn placed(model: &Model, key: Mat) -> Vec<Columns> {
    let draws = model.draws.iter().filter(|d| d.material == key);
    draws.flat_map(|d| d.instances.iter().map(|i| i.columns.map(|c| c.map(f64::from)))).collect()
}
fn long(v: [f64; 3]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}
fn middle(m: &Columns) -> [i64; 2] {
    [0, 2].map(|k| (m[3][k] * 50.).round() as i64)
}

#[test]
fn side_tracks_lie_on_the_ground_and_join() {
    let kit: Arc<Surfaces> = Surfaces::open();
    let mut failed = vec![];
    for key in lines(&["K1", "Kc", "Kf"]) {
        for dir in [1., -1.] {
            let (c, land) = land(&key, dir);
            let (mut seen, mut cells) = (HashSet::new(), HashSet::new());
            for d in (0..).map(|i| f64::from(i) * 4.).take_while(|d| *d < c.length + 4.) {
                if c.tunnel(d) && c.tunnel(d + 335.) && c.tunnel(d - 335.) {
                    continue;
                }
                let p = c.frame(d);
                let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
                if seen.insert((i, j)) {
                    cells.extend((i - 2..=i + 2).flat_map(|a| (j - 2..=j + 2).map(move |b| (a, b))));
                }
            }
            let (mut beds, mut floating, mut joined, mut widest) = (0, vec![], 0, (0f64, [0; 2]));
            // The level of the rails at each end of a track, by its place.
            let mut ends: HashMap<[i64; 2], Vec<f64>> = HashMap::new();
            for cell in cells {
                let b = Batch::new(&c, &kit, "");
                land.sidetracks(&b, cell);
                let model = b.finish();
                let walls: HashMap<_, _> = placed(&model, Mat::SEOUL_PIER).into_iter().map(|m| (middle(&m), m)).collect();
                for bed in placed(&model, Mat::STONE) {
                    beds += 1;
                    let foot = walls.get(&middle(&bed)).unwrap_or(&bed);
                    let [across, up, along, at] = *foot;
                    let roof = (c.track.han.is_some() && at[1] > 24.).then(|| underpass_roof(at[0], at[2])).flatten();
                    let count = long(along).ceil();
                    let mut low = f64::INFINITY;
                    for i in 0..=count as usize {
                        for side in [-0.5, 0., 0.5] {
                            let q: [f64; 3] = std::array::from_fn(|k| {
                                at[k] + side * across[k] - 0.5 * up[k] + (i as f64 / count - 0.5) * along[k]
                            });
                            low = low.min(q[1] - roof.unwrap_or_else(|| land.ground(q[0], q[2])));
                        }
                    }
                    if low > 0.02 {
                        floating.push((at.map(f64::round), low));
                    }
                }
                // The bright heads of the rails, without the overlap at both ends.
                for [_, _, along, at] in placed(&model, Mat::STEEL).into_iter().filter(|m| (long(m[1]) - 0.018).abs() < 1e-4) {
                    let share = 0.5 * (1. - 0.04 / long(along));
                    let normal = [along[2], -along[0]].map(|v| v / along[0].hypot(along[2]));
                    for sign in [-share, share] {
                        let q: [f64; 3] = std::array::from_fn(|k| at[k] + sign * along[k]);
                        // Both rails of a pair meet at the mapped node.
                        for side in [-0.751, 0.751] {
                            let node = [q[0] + normal[0] * side, q[2] + normal[1] * side].map(|v| (v * 50.).round() as i64);
                            ends.entry(node).or_default().push(q[1]);
                        }
                    }
                }
            }
            for (node, levels) in ends.iter().filter(|(_, l)| l.len() >= 4) {
                let (low, high) = levels.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), y| (a.min(*y), b.max(*y)));
                joined += 1;
                if high - low > widest.0 {
                    widest = (high - low, node.map(|v| v / 50));
                }
            }
            println!("{key} {dir}: 측선 {beds}칸, 뜬 칸 {}, 이음 {joined}곳, 높이 차 최대 {:.3} m {:?}", floating.len(), widest.0, widest.1);
            for (at, gap) in floating.iter().take(5) {
                println!("  {at:?} {gap:.2} m");
            }
            if !floating.is_empty() || widest.0 > 0.02 {
                failed.push(format!("{key} {dir}"));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

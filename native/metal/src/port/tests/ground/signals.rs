//! 역마다 둘레의 거리를 지어 신호 기둥이 선 자리를 잰다(사용자가 청구 3번 출구 앞에서 짚은 것). 기둥의 발은
//! 만들어진 차도의 면, 점자 블록, 출구의 계단과 앞바닥 위에 있으면 안 되고, 차가 따르는 신호마다 그 차가
//! 볼 등이 있어야 한다.
//! `PLACES=all cargo test --release --test ground -- signals --nocapture`
use super::{Built, land, lines};
use rayon::prelude::*;
use seoul_port::geom::{color, v3};
use seoul_port::material::{Mat, Surfaces};
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::Cell;
use seoul_port::scene::road_grade::Clear;
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::seoul_roads::{RoadTile, StreetSource};
use seoul_port::scene::street_finish::{ASPHALT, SIDEWALK, Streets};
use seoul_port::scene::street_signals::{signal_key, signal_layout};
use seoul_port::scene::subway_entrances::at_entrance;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// 밑판의 반폭.
const FOOT: f64 = 0.2;
/// 횡단보도 앞의 점자 블록.
const TACTILE: [u32; 2] = [0xecbb32, 0xd5a536];

type Triangle = [[f64; 3]; 3];
#[derive(Default)]
pub(super) struct Faces(HashMap<(i32, i32), Vec<Triangle>>);
fn bin(v: f64) -> i32 {
    (v / 8.).floor() as i32
}
impl Faces {
    pub(super) fn add(&mut self, built: Built) {
        for t in built.0 {
            let t = t.map(|p| p.map(f64::from));
            let range = |k: usize| {
                let (lo, hi) = t.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[k]), b.max(p[k])));
                bin(lo)..=bin(hi)
            };
            for i in range(0) {
                for j in range(2) {
                    self.0.entry((i, j)).or_default().push(t);
                }
            }
        }
    }
    /// 이 점의 0.5 m 안쪽 높이에 면이 있는가.
    pub(super) fn under(&self, x: f64, y: f64, z: f64) -> bool {
        self.0.get(&(bin(x), bin(z))).into_iter().flatten().any(|[a, b, c]| {
            let area = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0]);
            if area.abs() < 1e-6 {
                return false;
            }
            let u = ((x - a[0]) * (c[2] - a[2]) - (z - a[2]) * (c[0] - a[0])) / area;
            let v = ((b[0] - a[0]) * (z - a[2]) - (b[2] - a[2]) * (x - a[0])) / area;
            u >= 0. && v >= 0. && u + v <= 1. && (a[1] + (b[1] - a[1]) * u + (c[1] - a[1]) * v - y).abs() < 0.5
        })
    }
}

/// 신호 기둥 하나와 그 발에 걸린 것.
struct Pole {
    key: [i64; 5],
    at: [f64; 2],
    fault: Vec<&'static str>,
    paved: bool,
}
/// 역 하나의 둘레에서 본 것.
#[derive(Default)]
struct Found {
    poles: Vec<Pole>,
    /// 차가 신호를 따르는 접근로와 그 등이 있는지.
    ways: Vec<([i64; 5], bool, [f64; 2], bool)>,
}
fn around(source: &StreetSource, p: [f64; 2]) -> Found {
    let StreetSource { course: c, kit, .. } = source;
    let mut out = Found::default();
    let mut seen = HashSet::new();
    let stripes = TACTILE.map(|hex| color(hex).to_array().map(|v| v as f32));
    let (i, j) = ((p[0] / 250.).floor() as i32, (p[1] / 250.).floor() as i32);
    let cells: Vec<Cell> = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))).collect();
    let streets = Streets { roads: source.grade.roads.clone(), tiles: Arc::new(cells.iter().copied().collect()) };
    let (mut road, mut walk, mut tactile, mut gates) = (Faces::default(), Faces::default(), vec![], vec![]);
    for cell in cells {
        let mut grove = Batch::new(c, kit, "");
        grove.streets = Some(streets.check());
        let tile = RoadTile::new(source, &grove, cell, &streets);
        road.add(Built::of(&tile.pavement, |m| m == ASPHALT));
        walk.add(Built::of(&tile.street, |m| m == SIDEWALK));
        for draw in tile.street.draws.iter().filter(|d| d.material == Mat::BASE) {
            tactile.extend(draw.instances.iter().filter(|i| stripes.contains(&i.color)).map(|i| *i.matrix().invert()));
        }
        for lane in &tile.traffic {
            gates.extend(lane.gates.iter().filter_map(|g| Some((g.site.clone()?, lane.sign))));
        }
    }
    for (site, sign) in gates {
        if (site.x - p[0]).hypot(site.z - p[1]) > 300. {
            continue;
        }
        let layout = signal_layout(&site);
        let lit = layout.iter().any(|a| a.sign == sign && !a.heads.is_empty());
        out.ways.push((signal_key(&site), sign > 0., [site.x, site.z], lit));
        if !seen.insert(signal_key(&site)) {
            continue;
        }
        for a in layout {
            let y = site.y + site.grade * a.s;
            let at = |s: f64, q: f64| [site.x + site.dx * s - site.dz * q, site.z + site.dz * s + site.dx * q];
            let foot = [[0., 0.], [FOOT, FOOT], [FOOT, -FOOT], [-FOOT, FOOT], [-FOOT, -FOOT]].map(|[u, v]| at(a.s + u, a.q + v));
            let [x, z] = foot[0];
            let on_block = |[x, z]: [f64; 2]| {
                tactile.iter().any(|m| {
                    let p = *v3(x, y + 0.15, z).apply_matrix4(*m);
                    p.x.abs() < 0.5 && p.z.abs() < 0.5 && p.y.abs() < 12.
                })
            };
            let mut fault = vec![];
            if foot.iter().any(|[x, z]| road.under(*x, y, *z)) {
                fault.push("차도");
            }
            if foot.into_iter().any(on_block) {
                fault.push("점자 블록");
            }
            if at_entrance(x, z, FOOT) {
                fault.push("출구");
            }
            out.poles.push(Pole { key: signal_key(&site), at: foot[0], fault, paved: walk.under(x, y + 0.135, z) });
        }
    }
    out
}

/// 앞의 노선에서 이미 본 역은 다시 짓지 않는다. 땅과 도로를 노선마다 한 벌씩 지었다가 버린다.
#[test]
fn signal_posts_stand_on_the_walk() {
    super::road_features();
    let every: Vec<String> = super::FILES.net.iter().map(|l| l.code.to_string()).filter(|k| k != "K9X").collect();
    let keys = lines(&every.iter().map(String::as_str).collect::<Vec<_>>());
    let mut visited: Vec<[f64; 2]> = vec![];
    let (mut poles, mut asked) = (HashSet::new(), HashSet::new());
    let (mut wrong, mut dark, mut total) = (0, 0, 0);
    for key in keys {
        let (c, land) = land(&key, 1.);
        let kit = Surfaces::open();
        load_seoul_trees(&kit);
        let envelope = land.envelope.clone();
        let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
        let source = StreetSource { course: c.clone(), kit: kit.clone(), land: land.clone(), clearance, grade: land.grade.clone() };
        let mut places: Vec<(String, [f64; 2])> = vec![];
        for st in &c.stations {
            let p = c.frame(st.d);
            if visited.iter().all(|v| (v[0] - p.x).hypot(v[1] - p.z) > 60.) {
                visited.push([p.x, p.z]);
                places.push((st.stop.name.to_string(), [p.x, p.z]));
            }
        }
        let found: Vec<Found> = places.par_iter().map(|(_, p)| around(&source, *p)).collect();
        let (mut n, mut bare, mut unlit, mut ways, mut faults, mut spots) = (0, 0, 0, 0, HashMap::<&str, usize>::new(), vec![]);
        for ((name, _), found) in places.iter().zip(found) {
            for (site, ahead, [x, z], lit) in found.ways {
                if asked.insert((site, ahead)) {
                    ways += 1;
                    unlit += usize::from(!lit);
                    if !lit {
                        spots.push(format!("{name} 등 없음 {x:.0},{z:.0} 앞으로 {ahead}"));
                    }
                }
            }
            for p in found.poles {
                if !poles.insert((p.key, p.at.map(|v| (v * 100.).round() as i64))) {
                    continue;
                }
                n += 1;
                bare += usize::from(p.fault.is_empty() && !p.paved);
                p.fault.iter().for_each(|f| *faults.entry(*f).or_default() += 1);
                if !p.fault.is_empty() {
                    wrong += 1;
                    spots.push(format!("{name} {} {:.1},{:.1}", p.fault.join("·"), p.at[0], p.at[1]));
                }
            }
        }
        let of = |f: &str| faults.get(f).copied().unwrap_or(0);
        println!("{key}: 역 {}, 신호 기둥 {n}, 차도 위 {}, 점자 블록 위 {}, 출구 위 {}, 보도 밖 {bare}, 등이 없는 접근로 {unlit}/{ways}", places.len(), of("차도"), of("점자 블록"), of("출구"));
        spots.iter().take(12).for_each(|s| println!("  {s}"));
        dark += unlit;
        total += ways;
    }
    println!("모두: 기둥 {}, 잘못 선 것 {wrong}, 등이 없는 접근로 {dark}/{total}", poles.len());
    assert!(wrong == 0 && dark * 50 <= total, "신호 기둥이 보도에 서지 않은 곳 {wrong}, 등이 없는 접근로 {dark}/{total}");
}

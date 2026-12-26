//! 급전선과 그 받침이, 위를 넘는 도로의 그려진 밑면에서 얼마나 떨어져 있는지 재어 적는다.
//! 선로는 `track_section`이, 길은 `RoadTile`이 앱과 같이 짓고, 다리가 있는 칸만 짓는다.
//! 재기만 한다. 급전선을 하나도 재지 못한 계통만 떨어진다.
//! `cargo test --release -p seoul-port --features app-look --test ground feeder_survey -- --nocapture`
use super::{Built, land};
use rayon::prelude::*;
use seoul_port::course::Course;
use seoul_port::geom::{Color, Matrix4};
use seoul_port::material::Surfaces;
use seoul_port::model::{Model, Shape};
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::Cell;
use seoul_port::scene::road_features::load_road_features;
use seoul_port::scene::road_grade::Clear;
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::seoul_land::SeoulLand;
use seoul_port::scene::seoul_roads::{RoadTile, StreetSource};
use seoul_port::scene::street_finish::Streets;
use seoul_port::scene::way::track_section;
use seoul_port::seoul::city;
use std::collections::BTreeSet;
use std::sync::Arc;

/// `catenary::aerial`만 쓰는 급전선의 빛깔.
const FEEDER: u32 = 0x47_4740;
/// 전주와 보, 매단 쇠의 빛깔(`catenary.rs`).
const HOLDERS: [u32; 5] = [0xaa_b1ac, 0x6d_7776, 0xcb_d0c7, 0xb6_bdbe, 0xb2_afa5];
/// 이보다 낮은 것은 머리 위의 다리로 보지 않는다.
const LEAST: f64 = 4.5;
const SECTION: f64 = 60.;
const STEP: f64 = 2.;

/// 선로가 길 밑을 지나는 한 자리.
struct Under {
    from: f64,
    to: f64,
    cells: BTreeSet<Cell>,
}
/// 땅이 푼 높이로 선로 위에 놓인 길을 찾는다.
fn unders(c: &Course, land: &SeoulLand) -> Vec<Under> {
    let mut out: Vec<Under> = vec![];
    for step in 0..(c.length / STEP) as usize {
        let d = step as f64 * STEP;
        if c.tunnel(d) {
            continue;
        }
        let p = c.frame(d);
        let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
        let mut cells = BTreeSet::new();
        for cell in (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))) {
            for id in land.roads.corrected(cell) {
                let r = &land.roads[id];
                let length = r.length();
                if length < 0.5 {
                    continue;
                }
                let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
                let (x, z) = (p.x - r.x, p.z - r.z);
                let (along, across) = (x * dx + z * dz, (x * dz - z * dx).abs());
                // 옆 선로의 급전선까지 볼 만큼 넓게 찾는다.
                if !(-1. ..=length + 1.).contains(&along) || across > r.width / 2. + 6. {
                    continue;
                }
                let g = land.grade.profile(id);
                let up = g.a + (g.b - g.a) * along / length - p.y;
                if !g.blocked() && (LEAST..30.).contains(&up) {
                    cells.insert(cell);
                }
            }
        }
        if cells.is_empty() {
            continue;
        }
        match out.last_mut().filter(|u| d - u.to <= 14.) {
            Some(u) => {
                u.to = d;
                u.cells.append(&mut cells);
            }
            None => out.push(Under { from: d, to: d, cells }),
        }
    }
    out
}

/// 한 자리의 선로를 따라 놓은 점. 어느 거리의 레일 위인지를 찾는 데에 쓴다.
struct Rail(Vec<[f64; 4]>);
impl Rail {
    fn new(c: &Course, from: f64, to: f64) -> Self {
        let steps = ((to - from) / STEP).ceil() as usize;
        let point = |d: f64| {
            let p = c.frame(d);
            [d, p.x, p.y, p.z]
        };
        Self((0..=steps).map(|i| point((from + i as f64 * STEP).clamp(0., c.length))).collect())
    }
    /// 거리와 레일의 높이.
    fn at(&self, x: f64, z: f64) -> [f64; 2] {
        let far = |p: &[f64; 4]| (p[1] - x).hypot(p[3] - z);
        let near = self.0.iter().min_by(|p, q| far(p).total_cmp(&far(q))).unwrap();
        [near[0], near[2]]
    }
}
/// 한 점 위의 다리에서 가장 낮은 면.
fn soffit(deck: &[[[f32; 3]; 3]], x: f64, z: f64, least: f64) -> Option<f64> {
    let mut low = f64::INFINITY;
    for t in deck {
        let [[ax, ay, az], [bx, by, bz], [cx, cy, cz]] = t.map(|p| p.map(f64::from));
        let whole = (bx - ax) * (cz - az) - (cx - ax) * (bz - az);
        if whole.abs() < 1e-6 {
            continue;
        }
        let v = ((x - ax) * (cz - az) - (cx - ax) * (z - az)) / whole;
        let w = ((bx - ax) * (z - az) - (x - ax) * (bz - az)) / whole;
        if v >= 0. && w >= 0. && v + w <= 1. {
            let y = ay + (by - ay) * v + (cy - ay) * w;
            if y > least {
                low = low.min(y);
            }
        }
    }
    low.is_finite().then_some(low)
}
/// 틈이 가장 좁은 곳: 틈, 거리, 레일 위 밑면, 레일 위 높이.
type Tight = Option<[f64; 4]>;
fn closer(best: &mut Tight, deck: &[[[f32; 3]; 3]], rail: &Rail, [x, y, z]: [f64; 3]) {
    let [d, level] = rail.at(x, z);
    if y < level + LEAST {
        return;
    }
    if let Some(low) = soffit(deck, x, z, level + LEAST)
        && best.is_none_or(|b| low - y < b[0])
    {
        *best = Some([low - y, d, low - level, y - level]);
    }
}
fn painted(color: [f32; 3], hex: u32) -> bool {
    let c = Color::of(hex);
    [c.r, c.g, c.b].iter().zip(color).all(|(a, b)| (a - f64::from(b)).abs() < 1e-5)
}
/// 급전선과 받침을 다리의 밑면에 견준다.
fn gaps(model: &Model, deck: &[[[f32; 3]; 3]], rail: &Rail) -> [Tight; 2] {
    let [mut feeder, mut holder] = [None; 2];
    for draw in &model.draws {
        let Shape::Standard(shape) = &draw.shape else { continue };
        let world = model.world(draw.node);
        for i in &draw.instances {
            let wire = painted(i.color, FEEDER);
            if !wire && !HOLDERS.iter().any(|hex| painted(i.color, *hex)) {
                continue;
            }
            let m = *Matrix4::new().multiply_matrices(world, i.matrix());
            // 봉과 상자의 긴 쪽을 따라가며 본다. 모형은 한 변이 1이다.
            let e = &m.elements;
            let axes = [0, 4, 8].map(|k| [e[k], e[k + 1], e[k + 2]]);
            let size = |v: &[f64; 3]| v.iter().map(|q| q * q).sum::<f64>();
            let long = axes.iter().max_by(|a, b| size(a).total_cmp(&size(b))).unwrap();
            for k in 0..=10 {
                let t = f64::from(k) / 10. - 0.5;
                let p = [0, 1, 2].map(|n| e[12 + n] + long[n] * t);
                closer(if wire { &mut feeder } else { &mut holder }, deck, rail, p);
            }
            if !wire {
                for v in &shape.vertices {
                    let mut p = v.p();
                    p.apply_matrix4(m);
                    closer(&mut holder, deck, rail, [p.x, p.y, p.z]);
                }
            }
        }
    }
    [feeder, holder]
}

fn survey(key: &str) {
    let (c, land) = land(key, 1.);
    load_road_features(&city::unzip("data/seoul-road-features.bin").unwrap()).unwrap();
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let envelope = land.envelope.clone();
    let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
    let source = StreetSource { course: c.clone(), kit: kit.clone(), land: land.clone(), clearance, grade: land.grade.clone() };
    let places = unders(&c, &land);
    let found: Vec<(String, [Tight; 2])> = places
        .par_iter()
        .map(|u| {
            let (from, to) = ((u.from - 12.).max(0.), (u.to + 12.).min(c.length));
            let rail = Rail::new(&c, from, to);
            let streets = Streets { roads: land.roads.clone(), tiles: Arc::new(u.cells.iter().copied().collect()) };
            let mut deck = vec![];
            for cell in &u.cells {
                let mut grove = Batch::new(&c, &kit, "");
                grove.streets = Some(streets.check());
                deck.extend(Built::new(&RoadTile::new(&source, &grove, *cell, &streets).pavement).0);
            }
            // 선로 둘레의 높은 면만 남긴다.
            let span = |k: usize| rail.0.iter().map(move |p| p[k]).fold([f64::INFINITY, f64::NEG_INFINITY], |[l, h], v| [l.min(v), h.max(v)]);
            let ([lx, hx], [ly, _], [lz, hz]) = (span(1), span(2), span(3));
            deck.retain(|t| {
                let apart = |k: usize, l: f64, h: f64| t.iter().all(|p| f64::from(p[k]) < l - 40.) || t.iter().all(|p| f64::from(p[k]) > h + 40.);
                t.iter().any(|p| f64::from(p[1]) > ly + LEAST) && !apart(0, lx, hx) && !apart(2, lz, hz)
            });
            let mut track = Model::default();
            for i in (from / SECTION).floor() as usize..(to / SECTION).ceil() as usize {
                let a = i as f64 * SECTION;
                track.append(0, track_section(&c, &kit, a, (a + SECTION).min(c.length)).model);
            }
            let st = c.before(u.from);
            let next = c.stations.get(st.index + 1).map_or("", |s| &*s.stop.name);
            let place = format!("{key} {} → {next} {:.0}~{:.0} m", st.stop.name, u.from - st.d, u.to - st.d);
            (place, gaps(&track, &deck, &rail))
        })
        .collect();
    let told = |what: &str, t: &Tight| match t {
        Some([gap, d, low, y]) => format!("{what} 틈 {gap:+.2} (밑면 {low:.2}, 높이 {y:.2}, {d:.0} m)"),
        None => format!("{what} 없음"),
    };
    let mut lines: Vec<String> = found.iter().map(|(place, [f, h])| format!("{place}: {}, {}", told("급전선", f), told("받침", h))).collect();
    let count = |k: usize, most: f64| found.iter().filter(|(_, t)| t[k].is_some_and(|t| t[0] < most)).count();
    let measured = count(0, f64::INFINITY);
    lines.push(format!(
        "{key}: 다리 {}곳, 급전선을 잰 곳 {measured}, 닿는 급전선 {}, 0.3 m 안 {}, 닿는 받침 {}",
        found.len(),
        count(0, 0.),
        count(0, 0.3),
        count(1, 0.)
    ));
    println!("{}", lines.join("\n"));
    assert!(measured > 0_usize, "{key}: 다리 {}곳에서 급전선을 하나도 재지 못했다", found.len());
}

/// 계통마다 시험 하나. `feeder_survey::line::Kc`처럼 골라서 돌린다.
macro_rules! surveyed {
    ($($key:ident)*) => {
        #[allow(non_snake_case)]
        mod line {
            $(#[test]
            fn $key() {
                super::survey(stringify!($key));
            })*
        }
    };
}
surveyed!(K1S K4 Kc KcD Kd Ke Kf KfG Kh);

//! 노선 전체를 훑어 땅과 선로 구조물이 맞물리는지 본다. 웹판의
//! scripts/seoul/audit-cuts.mjs, audit-tunnel-cover.mjs, audit-road-grade.mjs, audit-sidetracks.mjs,
//! audit-envelope.mjs, audit-structures.mjs를 옮긴 것이다. 땅 높이는 64 m 고도
//! 격자이므로 만든 장면끼리만 견준다. 실제 지형과 같은지는 알 수 없다.
//! `PLACES=K1,K4 cargo test --release -p seoul-port --test ground -- --nocapture`
//! PLACES=all이면 모든 노선을 보고, `RUNS=1`이면 걸린 구간을 하나씩 적는다.
mod bends;
mod bores;
mod clearance;
mod cuts;
mod exits;
mod grades;
mod floating;
mod fronts;
mod gallery;
mod gauge;
mod held;
mod feeder_survey;
mod junctions;
mod levels;
mod pits;
mod masts;
mod own_road;
mod one_ground;
mod one_scene;
mod sidetracks;
mod siding_crossing;
mod skew;
mod slabs;
mod signals;
mod siheung_link;
mod spur;
mod street_props;
mod twice;
mod underpasses;
mod vanishing;
mod wall_feet;
mod wells;
mod structures;
mod track_props;
mod traffic;

use seoul_port::course::Course;
use seoul_port::geom::{Matrix4, v3};
use seoul_port::lines::Network;
use seoul_port::material::{Mat, mat};
use seoul_port::model::{Model, Shape, Topology};
use seoul_port::scene::clearance::Clearance;
use seoul_port::scene::seoul_land::{LandData, SeoulLand};
use seoul_port::seoul::city;
use seoul_port::seoul::network::{Database, departure, seoul_network};
use std::sync::{Arc, LazyLock};

struct Files {
    net: Network,
    land: Arc<LandData>,
}
static FILES: LazyLock<Files> = LazyLock::new(|| {
    city::set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets"));
    let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    Files { net: seoul_network(&db), land: LandData::load().unwrap() }
});

/// 도로의 이름과 차로. 시험 하나만 돌 때도 자료의 자리를 먼저 정한다.
fn road_features() {
    std::sync::LazyLock::force(&FILES);
    seoul_port::scene::road_features::load_road_features(&city::unzip("data/seoul-road-features.bin").unwrap()).unwrap();
}
/// 시험마다 따로 읽은 노선 자료. 줄기는 자료 안에서 한 벌이고 거기 붙인 땅은 마지막 것만 남는다. 여러 시험이
/// 한 벌을 함께 쓰면 다른 계통의 땅 위에 역 앞의 건물이 선다.
fn db() -> Arc<Database> {
    thread_local!(static OWN: Arc<Database> = {
        LazyLock::force(&FILES);
        Database::read(&city::read("data/seoul.json").unwrap()).unwrap()
    });
    OWN.with(Arc::clone)
}

/// The lines asked for, or the usual ones.
fn lines(usual: &[&str]) -> Vec<String> {
    let wanted = std::env::var("PLACES").ok();
    let chosen = |code: &str| match &wanted {
        Some(w) => w == "all" || w.split(',').any(|w| w == code),
        None => usual.contains(&code),
    };
    FILES.net.iter().filter(|l| chosen(&l.code)).map(|l| l.code.to_string()).collect()
}
fn land(key: &str, dir: f64) -> (Arc<Course>, Arc<SeoulLand>) {
    let last = FILES.net.iter().find(|l| l.code == key).unwrap().stops.len() - 1;
    let start = if dir > 0. || key == "K2" { 0 } else { last };
    let (plan, tracks) = departure(&db(), key, start, dir, None, None);
    let c = Arc::new(Course::new(&plan.line, dir, &tracks));
    let land = land_of(&c);
    (c, land)
}
/// 이 열차가 보는 땅.
fn land_of(c: &Arc<Course>) -> Arc<SeoulLand> {
    // 앱(world.rs)과 같이 상행에서도 그 노선의 한 장면으로 땅을 짓는다. 급행을 먼저 보내는 완행은 줄기의 땅을 쓴다.
    let map = seoul_port::seoul::trunk::scenery(c).course;
    let land = SeoulLand::new(&map, &FILES.land, &Arc::new(Clearance::new(&map)));
    land.attach_verges();
    land.attach_to(c);
    land
}

/// Stretches of a line with the same fault.
#[derive(Default)]
struct Runs(Vec<Run>);
struct Run {
    kind: &'static str,
    from: f64,
    to: f64,
    size: f64,
}
impl Runs {
    fn note(&mut self, kind: &'static str, d: f64, size: f64, reach: f64) {
        match self.0.iter_mut().rfind(|r| r.kind == kind) {
            Some(run) if d >= run.from && d - run.to <= reach => (run.to, run.size) = (d.max(run.to), run.size.max(size)),
            _ => self.0.push(Run { kind, from: d, to: d, size }),
        }
    }
    fn print(&self, key: &str, c: &Course, step: f64) {
        if std::env::var_os("RUNS").is_none() {
            return;
        }
        self.list(key, c, step);
    }
    fn list(&self, key: &str, c: &Course, step: f64) {
        for r in &self.0 {
            let st = c.before(r.from);
            println!(
                "  {key} {} {} {:+.0} m, 길이 {:.0} m, 크기 {:.1}",
                r.kind,
                st.stop.name,
                r.from - st.d,
                r.to - r.from + step,
                r.size
            );
        }
    }
}

/// A piece of a cross-section of the line: places across the track and heights
/// over the rail of both ends, the lower place first.
type Slice = [[f64; 2]; 2];
const FOLIAGE: Mat = mat("Seoul foliage");
/// The triangles of a model but for leaves, to be cut across the track.
struct Built(Vec<[[f32; 3]; 3]>);
impl Built {
    fn new(model: &Model) -> Self {
        Self::of(model, |_| true)
    }
    /// 재질마다 따로 모은다.
    fn by_material(model: &Model) -> Vec<(String, Self)> {
        let mut all: Vec<Mat> = vec![];
        for draw in &model.draws {
            if !all.contains(&draw.material) {
                all.push(draw.material);
            }
        }
        all.into_iter().map(|m| (format!("{m:?}"), Self::of(model, |of| of == m))).collect()
    }
    fn of(model: &Model, wanted: impl Fn(Mat) -> bool) -> Self {
        let mut out = vec![];
        for draw in model.draws.iter().filter(|d| wanted(d.material)) {
            let Shape::Standard(geometry) = &draw.shape else { continue };
            if draw.topology != Topology::Triangles || draw.group.is_some_and(|g| g > 0) || draw.material == FOLIAGE {
                continue;
            }
            let world = model.world(draw.node);
            let places: Vec<Matrix4> = if draw.instances.is_empty() {
                vec![world]
            } else {
                draw.instances.iter().map(|i| *Matrix4::new().multiply_matrices(world, i.matrix())).collect()
            };
            for m in places {
                let points: Vec<[f32; 3]> = geometry
                    .vertices
                    .iter()
                    .map(|v| {
                        let mut p = v.p();
                        p.apply_matrix4(m);
                        [p.x as f32, p.y as f32, p.z as f32]
                    })
                    .collect();
                let corners: Vec<usize> = match geometry.indices.is_empty() {
                    true => (0..points.len()).collect(),
                    false => geometry.indices.iter().map(|i| *i as usize).collect(),
                };
                out.extend(corners.as_chunks::<3>().0.iter().map(|t| t.map(|i| points[i])));
            }
        }
        Self(out)
    }
    /// What stands across the track at a distance along it.
    fn at(&self, c: &Course, d: f64) -> Vec<Slice> {
        let (p, sign) = (c.frame(d), c.layout_sign(d));
        let mut out = vec![];
        for t in &self.0 {
            let local = t.map(|[x, y, z]| {
                let (x, z) = (f64::from(x) - p.x, f64::from(z) - p.z);
                [x * p.dx + z * p.dz, p.flat(z * p.dx - x * p.dz) * sign, f64::from(y) - p.y]
            });
            if local.iter().all(|q| q[0] > 0.) || local.iter().all(|q| q[0] <= 0.) || local[0][1].abs() > 60. {
                continue;
            }
            let mut ends = vec![];
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let (a, b) = (local[a], local[b]);
                if (a[0] > 0.) != (b[0] > 0.) {
                    let t = a[0] / (a[0] - b[0]);
                    ends.push([a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]);
                }
            }
            let (a, b) = (ends[0], ends[1]);
            out.push(if a[0] <= b[0] { [a, b] } else { [b, a] });
        }
        out
    }
}

/// Both ways of cutting give the size of a plain box.
#[test]
fn a_box_is_cut_across_the_track() {
    use seoul_port::geom::BoxGeometry;
    use seoul_port::model::Draw;
    let (c, _) = land("K4", 1.);
    let d = 400.;
    let (p, sign) = (c.frame(d), c.layout_sign(d));
    let mut model = Model::default();
    let middle = v3(p.x - p.dz * 3. * sign, p.y + 1., p.z + p.dx * 3. * sign);
    let node = model.node(0, *Matrix4::new().make_translation(middle.x, middle.y, middle.z));
    model.push(Draw { node, ..Draw::new(BoxGeometry(&[1., 2., 1.]), mat("wall")) });
    let cut = Built::new(&model).at(&c, d);
    let least = |i: usize| cut.iter().flatten().map(|q| q[i]).fold(f64::INFINITY, f64::min);
    let most = |i: usize| cut.iter().flatten().map(|q| q[i]).fold(f64::NEG_INFINITY, f64::max);
    assert!((least(1)).abs() < 0.01 && (most(1) - 2.).abs() < 0.01);
    assert!((least(0) + most(0) - 6.).abs() < 0.02 && (1. ..1.42).contains(&(most(0) - least(0))));
    assert!(Built::new(&model).at(&c, d + 2.).is_empty());
}

//! 그려진 선로와 역의 삼각형을 그대로 재어, 열차가 지나는 자리가 비어 있고 레일이
//! 이어지는지 본다. 모형끼리만 견주는 것이고 실제 건축한계 검사는 아니다.
//! - hit: 열차가 지나는 자리에 다른 물체가 들어왔다(파고든 깊이)
//! - gap: 달리는 선로나 옆 선로의 레일이 끊겼다가 다시 나온다(길이)
//! - step: 60 m 토막 사이에서 레일이 어긋난다(거리)
//! - close: 두 선로가 90 m 넘게 3.5 m보다 가깝다
//! - jump: 분기기 없이 부본선이 시작되거나 끝난다. 앞뒤에 선로가 이어서 그려져 있으면 세지 않는다
//! - bare: 레일 밑에 노반이 없다
//! 제 선로는 레일이 없는 곳에서도 열차가 지나는 자리를 본다. 끊긴 레일과 빈 노반은
//! KNOWN에 적힌 만큼까지만 모든 계통에서 봐준다.
//! seam, span, bearing은 structures.rs에 있다.
//!
//! 한 계통의 전 구간은 두 시간까지 걸린다. 고친 역의 둘레만 잴 때는 `around`를 쓴다. 전 구간의 통과를 대신하지 않는다.
//! `PLACES=K1S AROUND=두정,천안 cargo test --release -p seoul-port --test ground -- clearance::around::places --nocapture`
use super::own_road::{Yard, beside_refuges, lend};
use super::structures::Structures;
use super::{land, land_of, lines, Runs, FILES, db};
use seoul_port::course::{Course, Platform};
use seoul_port::geom::Matrix4;
use seoul_port::material::{mat, Mat, Surfaces};
use seoul_port::scene::gyeongwon_yard::spur_axes;
use seoul_port::model::{Draw, Model, Shape, Topology};
use seoul_port::scene::guil::guil_limits;
use seoul_port::scene::guro_junction::guro_bounds;
use seoul_port::scene::gyeongin_station::get_gaebong;
use seoul_port::scene::gwangmyeong::gwangmyeong_layout;
use seoul_port::scene::han::on_han;
use seoul_port::scene::props::parked_wagons;
use seoul_port::scene::intercity::{IntercityKind, Path, ROWS, Roads, intercity_paths, to_janghang};
use seoul_port::scene::lane_station::on_map;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::Surface;
use seoul_port::scene::seoul_land::SeoulLand;
use seoul_port::scene::materials::LightMode;
use seoul_port::scene::road_traffic::park;
use seoul_port::scene::other_lines::{axis, line_code, other_roads};
use seoul_port::scene::bridges::spans;
use seoul_port::scene::cityscape::{self, Blocks, City, TILE};
use seoul_port::scene::town::Town;
use seoul_port::seoul::map::{part_ends, third_end};
use seoul_port::seoul::network::seoul_network;
use seoul_port::scene::station::Station;
use seoul_port::scene::street_finish::street_materials;
use seoul_port::scene::way::{gap_at, outer_axis, siding_at, track_section};
use seoul_port::scene::world::ground::{BuiltPlot, Grounds, Order, Plot};
use seoul_port::scene::world::work::{Job, Key, Piece as Made, Workshop};
use seoul_port::seoul::map::outer_end;
use seoul_port::seoul::seongsu::{seongsu_cell, yard_cell};
use seoul_port::seoul::track_spacing::shared_route;
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::sync::{Arc, LazyLock};

const SECTION: f64 = 60.;
/// The train's space is looked through in slices this long.
const SLAB: f64 = 2.;
/// 간선열차가 그 길이를 가는 동안 옆으로 옮겨 가는 거리의 한도.
const ASLANT: f64 = 1.;
/// How far cant lifts or lowers a rail on a bend.
const CANT: f64 = 0.17;
/// The widest intercity coach (Mugunghwa).
const COACH: f64 = 3.2;
const LOW: f64 = 0.42;
const HIGH: f64 = 3.9;
/// Rails that far apart in height belong to roads which cross on two levels.
const LEVEL: f64 = 0.4;

/// A triangle as distances along and across the track and heights over the rail.
pub struct Piece {
    pub at: [[f64; 3]; 3],
    pub material: Mat,
}
/// The triangles of one stretch, by slab.
pub struct Stretch {
    from: f64,
    pub pieces: Vec<Piece>,
    /// Dark screens over the mouths of bores where a road goes out of sight. They may stand across the
    /// roads beside, but not across the one the train runs on.
    screens: Vec<Piece>,
    slabs: HashMap<i64, Vec<u32>>,
}
impl Stretch {
    pub fn new(model: &Model, c: &Course, from: f64, to: f64) -> Self {
        Self::beside(model, &[], c, from, to)
    }
    /// The same with the blades of the points of the sections before and after it: the section
    /// where a turnout starts lays them whole, also beyond its own end.
    pub(super) fn beside(model: &Model, around: &[&Model], c: &Course, from: f64, to: f64) -> Self {
        Self::within(model, around, c, from, to, 40.)
    }
    /// 옆으로 `reach`까지 읽는다. 그보다 먼 선로는 그려져 있어도 이 토막에 없다.
    pub(super) fn within(model: &Model, around: &[&Model], c: &Course, from: f64, to: f64, reach: f64) -> Self {
        Self::read(model, around, c, from, to, reach, true)
    }
    /// 옆 거리를 배치의 좌표로 바꾸지 않고 땅에서 잰 그대로 읽는다. 옆 선로들을 옮긴 몫이 크게 다른 사이에서는 배치의 좌표가 땅의
    /// 네 배 넘게 늘어난다(대방의 섬 밑을 비껴 지나는 경부 본선). 거기서는 레일 머리가 0.3 m쯤으로 읽혀 `rails`가 분기기로 보고 뺀다.
    pub(super) fn on_land(model: &Model, c: &Course, from: f64, to: f64) -> Self {
        Self::on_land_within(model, c, from, to, 40.)
    }
    /// `on_land`를 옆으로 `reach`까지 읽는다.
    pub(super) fn on_land_within(model: &Model, c: &Course, from: f64, to: f64, reach: f64) -> Self {
        Self::read(model, &[], c, from, to, reach, false)
    }
    fn read(model: &Model, around: &[&Model], c: &Course, from: f64, to: f64, reach: f64, laid: bool) -> Self {
        let middle = c.frame((from + to) / 2.);
        // The opposite road goes farther away in places.
        let wide = (0..=4).map(|i| gap_at(c, from + (to - from) * f64::from(i) / 4.).abs() + 5.).fold(reach, f64::max);
        let local = Self::local(c, from, to, laid);
        let (mut pieces, mut screens) = (vec![], vec![]);
        let blade = |d: &&Draw| matches!(d.material, Mat::CHROME | Mat::RAIL_WEB) && !d.instances.is_empty();
        let blades = around.iter().flat_map(|m| m.draws.iter().filter(blade).map(|d| (*m, d)));
        for (model, draw) in model.draws.iter().map(|d| (model, d)).chain(blades) {
            let Shape::Standard(geometry) = &draw.shape else { continue };
            if draw.topology != Topology::Triangles || draw.group.is_some_and(|g| g > 0) || draw.material == mat("Seoul foliage") {
                continue;
            }
            let world = model.world(draw.node);
            let mouth = |c: [f32; 3]| c.iter().all(|v| *v < 0.006) && c.iter().any(|v| *v > 0.);
            let places: Vec<(Matrix4, bool)> = if draw.instances.is_empty() {
                vec![(world, false)]
            } else {
                // The dark mouth of a neighbouring bore, where that road goes out of sight.
                draw.instances.iter().map(|i| (*Matrix4::new().multiply_matrices(world, i.matrix()), mouth(i.color))).collect()
            };
            for (m, dark) in places {
                let near = geometry.vertices.iter().map(|v| {
                    let mut p = v.p();
                    p.apply_matrix4(m);
                    let across = (p.z - middle.z) * middle.dx - (p.x - middle.x) * middle.dz;
                    (across.abs() < wide).then(|| local([p.x, p.y, p.z]))
                });
                let points: Vec<Option<[f64; 3]>> = near.collect();
                let corners: Vec<usize> = match geometry.indices.is_empty() {
                    true => (0..points.len()).collect(),
                    false => geometry.indices.iter().map(|i| *i as usize).collect(),
                };
                for t in corners.as_chunks::<3>().0 {
                    if let [Some(a), Some(b), Some(c)] = t.map(|i| points[i]) {
                        let list = if dark { &mut screens } else { &mut pieces };
                        list.push(Piece { at: [a, b, c], material: draw.material });
                    }
                }
            }
        }
        let mut slabs: HashMap<i64, Vec<u32>> = HashMap::new();
        for (i, p) in pieces.iter().enumerate() {
            let (a, z) = extent(&p.at, 0);
            for k in ((a.max(from - 4.) - from) / SLAB).floor() as i64..=((z.min(to + 4.) - from) / SLAB).floor() as i64 {
                slabs.entry(k).or_default().push(i as u32);
            }
        }
        Self { from, pieces, screens, slabs }
    }
    /// 세상의 점을 이 토막의 거리와 옆 거리, 레일에서 잰 높이로 바꾼다. 옆 거리는 `laid`이면 배치의 좌표이고, 아니면 땅에서 잰 것이다.
    fn local(c: &Course, from: f64, to: f64, laid: bool) -> impl Fn([f64; 3]) -> [f64; 3] {
        let frames: Vec<_> = (0..=((to - from) * 2.) as usize + 40).map(|i| c.frame(from - 10. + i as f64 / 2.)).collect();
        let (middle, sign) = (c.frame((from + to) / 2.), c.layout_sign((from + to) / 2.));
        move |[x, y, z]| {
            let mut d = (from + to) / 2. + (x - middle.x) * middle.dx + (z - middle.z) * middle.dz;
            // Far from the surveyed road a metre of it is only 0.7 m of rail in a tight bend.
            for _ in 0..10 {
                let i = ((d - from + 10.) * 2.).round().clamp(0., frames.len() as f64 - 1.);
                let p = &frames[i as usize];
                d = from - 10. + i / 2. + (x - p.x) * p.dx + (z - p.z) * p.dz;
            }
            let i = ((d - from + 10.) * 2.).round().clamp(0., frames.len() as f64 - 1.);
            let p = &frames[i as usize];
            let along = d - (from - 10. + i / 2.);
            // 줄기의 옆 선로를 달리는 열차의 단면은 줄기에 직각이라, 제 선로가 단면 사이에서도 옆으로 간다(노량진 남쪽의 서울
            // 급행은 1 m에 0.3 m). 가까운 단면에서 바로 재면 0.07 m까지 틀리므로 이웃 단면과의 사이에서 잰다.
            let next = (i + if along < 0. { -1. } else { 1. }).clamp(0., frames.len() as f64 - 1.);
            let (q, t) = (&frames[next as usize], (along.abs() * 2.).min(1.));
            let (px, pz) = (p.x + (q.x - p.x) * t, p.z + (q.z - p.z) * t);
            let aside = (z - pz) * p.dx - (x - px) * p.dz;
            let across = if laid { p.flat(aside) } else { aside };
            [d, across * sign, y - p.y - along * c.grade(d)]
        }
    }
    /// 단면에서 `wanted`인 것만 읽는다.
    pub(super) fn only(mut self, wanted: impl Fn(&Piece) -> bool) -> Self {
        let pieces = &self.pieces;
        self.slabs.values_mut().for_each(|list| list.retain(|i| wanted(&pieces[*i as usize])));
        self
    }
    /// `other`가 그린 것까지 더한다. 같은 토막의 좌표로 만든 것이어야 한다.
    pub(super) fn with(mut self, other: Self) -> Self {
        assert_eq!(self.from, other.from);
        let first = self.pieces.len() as u32;
        for (k, list) in other.slabs {
            self.slabs.entry(k).or_default().extend(list.into_iter().map(|i| first + i));
        }
        self.pieces.extend(other.pieces);
        self
    }
    fn slab(&self, d: f64) -> impl Iterator<Item = &Piece> {
        let k = ((d - self.from) / SLAB).floor() as i64;
        self.slabs.get(&k).into_iter().flatten().map(|i| &self.pieces[*i as usize])
    }
    /// Sections of the triangles straight across the track: the two ends of each.
    pub fn across(&self, d: f64, wanted: impl Fn(Mat) -> bool) -> Vec<[[f64; 2]; 2]> {
        let mut out = vec![];
        for p in self.slab(d).filter(|p| wanted(p.material)) {
            let mut ends = vec![];
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let (a, b) = (p.at[a], p.at[b]);
                if (a[0] > d) != (b[0] > d) {
                    let t = (d - a[0]) / (b[0] - a[0]);
                    ends.push([a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]);
                }
            }
            if let [a, b] = ends[..] {
                out.push(if a[0] <= b[0] { [a, b] } else { [b, a] });
            }
        }
        out
    }
    /// The middle and top of every rail head, also of roads on another level.
    pub(super) fn rails(&self, d: f64) -> Vec<[f64; 2]> {
        let mut out = self.rail_heads(d);
        out.retain(|r| r[1] - r[0] < 0.12);
        out.iter().map(|r| [(r[0] + r[1]) / 2., r[2]]).collect()
    }
    /// 레일 머리의 왼쪽과 오른쪽 끝, 윗면의 높이. 분기기의 텅레일처럼 맞닿은 레일은 하나로 넓게 나온다.
    pub(super) fn rail_heads(&self, d: f64) -> Vec<[f64; 3]> {
        let mut cuts = self.across(d, |m| m == Mat::CHROME);
        cuts.sort_by(|a, b| a[0][0].total_cmp(&b[0][0]));
        let mut out: Vec<[f64; 3]> = vec![];
        for [a, b] in cuts {
            let top = a[1].max(b[1]);
            // 다른 높이에서 엇갈리는 선로의 레일은 옆 자리가 겹쳐도 다른 레일이다.
            match out.iter().rposition(|r| (r[2] - top).abs() < 0.3) {
                Some(i) if a[0] <= out[i][1] + 0.004 => (out[i][1], out[i][2]) = (out[i][1].max(b[0]), out[i][2].max(top)),
                _ => out.push([a[0], b[0], top]),
            }
        }
        out
    }
}
pub fn extent(at: &[[f64; 3]], k: usize) -> (f64, f64) {
    at.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, z), p| (a.min(p[k]), z.max(p[k])))
}
/// Cut a polygon down to one side of a plane.
fn cut(shape: &mut Vec<[f64; 3]>, k: usize, limit: f64, above: bool) {
    let inside = |p: &[f64; 3]| if above { p[k] >= limit } else { p[k] <= limit };
    let mut out = Vec::with_capacity(shape.len() + 1);
    for i in 0..shape.len() {
        let (a, b) = (shape[i], shape[(i + 1) % shape.len()]);
        if inside(&a) {
            out.push(a);
        }
        if inside(&a) != inside(&b) {
            let t = (limit - a[k]) / (b[k] - a[k]);
            out.push(std::array::from_fn(|j| a[j] + (b[j] - a[j]) * t));
        }
    }
    *shape = out;
}

#[derive(Debug, Default, PartialEq)]
struct Found {
    hit: f64,
    gap: f64,
    step: usize,
    close: f64,
    jump: usize,
    bare: f64,
    seam: usize,
    span: f64,
    bearing: usize,
}

struct Ride<'a> {
    c: &'a Arc<Course>,
    kit: Arc<Surfaces>,
    /// Between the middles of the two rails.
    gauge: f64,
    /// Lines on rubber tyres or a maglev have no rails to find the road by.
    special: bool,
    /// Junctions drawn in the coordinates of the map place every rail themselves.
    cells: Vec<[f64; 2]>,
    crossing: Option<[f64; 2]>,
    out: Found,
    runs: Runs,
    /// Intercity trains, one for each road they may take, and from where to
    /// where any of them runs.
    paths: Vec<(Path, [f64; 2])>,
    express: Roads,
    guest_hit: f64,
    /// How far anything reaches into the train on the player's own road.
    own_hit: f64,
    /// Metres without one of the rails of the player's own road.
    own_gap: f64,
    /// Where the player's train may stand or run, from end to end.
    reach: [f64; 2],
    /// Metres where an intercity train runs beside its rails.
    stray: f64,
    /// The land and the rails of its side tracks, by 50 m squares.
    land: Option<Arc<SeoulLand>>,
    beside: HashMap<(i32, i32), Vec<[f64; 4]>>,
    /// What was found, once for each thing, road and 100 m.
    said: std::collections::HashSet<String>,
}
impl<'a> Ride<'a> {
    fn new(c: &'a Arc<Course>) -> Self {
        let kit = Surfaces::open();
        seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
        let sorted = |a: f64, b: f64| [a.min(b), a.max(b)];
        let mut cells = vec![];
        cells.extend([seongsu_cell(c, 0., c.length), yard_cell(c, 0., c.length)].iter().flatten().map(|o| sorted(o.start, o.end)));
        cells.extend(guil_limits(c).map(|o| sorted(o.a, o.b)));
        cells.extend(guro_bounds(c).map(|o| sorted(o.start, o.b)));
        let crossing = get_gaebong(c).map(|o| [o.a, o.z]);
        cells.extend(crossing);
        let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).map(|s| s.d);
        if c.line.code.starts_with("K1") {
            // The return road keeps to its own mapped line from Guro to Gaebong.
            if let (Some(a), Some(b)) = (at("141"), at("143")) {
                cells.push(sorted(a, b));
            }
            cells.extend(at("139").map(|d| [d - 480., d + 480.]));
            cells.extend(at("141").map(|d| [d - 1500., d + 1500.]));
        }
        let mut paths: Vec<(Path, [f64; 2])> = vec![];
        let hall = c.stations.iter().find(|s| s.stop.name == "광명" && c.line.code == "K1G");
        let center = hall.map(|s| gwangmyeong_layout(s.d, c.dir).center);
        for path in intercity_paths(c, &ROWS, center) {
            // 천안에서는 장항선의 열차만 1호선의 두 선로 사이에 선다. 용산에서는 선로마다 따로 잰다.
            let way = |p: &Path| (p.forward > 0., p.via_gm, p.stop_gm, p.kind == IntercityKind::Cheongchun, p.beside, p.berth, to_janghang(c, p));
            let at = path.calls.iter().map(|call| call.at);
            let (from, to) = (at.clone().fold(f64::INFINITY, f64::min), at.fold(f64::NEG_INFINITY, f64::max));
            match paths.iter_mut().find(|p| way(&p.0) == way(&path)) {
                Some((_, reach)) => *reach = [reach[0].min(from), reach[1].max(to)],
                None => paths.push((path, [from, to])),
            }
        }
        let special = ["Kj", "Kn", "Kp"].contains(&&*c.line.train.code);
        let stops = c.stations.iter().map(|s| s.d);
        // The course may end at the middle of the last platform.
        let reach = [
            (stops.clone().fold(f64::INFINITY, f64::min) - c.half_train).max(0.),
            (stops.fold(f64::NEG_INFINITY, f64::max) + c.half_train).min(c.length),
        ];
        Self { c, kit, gauge: c.line.train.gauge + 0.067, special, cells, crossing, out: Found::default(), runs: Runs::default(),
            paths, express: Roads::new(c), guest_hit: 0., own_hit: 0., own_gap: 0., reach, stray: 0., land: None, beside: HashMap::new(), said: Default::default() }
    }
    fn junction(&self, d: f64) -> bool {
        self.cells.iter().any(|[a, b]| d >= a - 1. && d <= b + 1.)
    }
    /// Half the width swept by a rigid coach, wider on a bend.
    fn half(&self, d: f64) -> f64 {
        let (train, long) = (&self.c.line.train, self.c.length_of_car);
        let pivot = long * 0.348;
        train.width / 2. + 0.02 + (pivot * pivot).max((long / 2.) * (long / 2.) - pivot * pivot) / 2. * self.c.curvature(d).abs()
    }
    /// How much farther than ours the trains on another line's road at `x` reach to either side.
    fn wider(&self, d: f64, x: f64) -> f64 {
        let here = other_roads(self.c).filter(|(_, [a, z])| (*a..=*z).contains(&d)).map(|(i, _)| (i, (axis(self.c, i, d) - x).abs()));
        let Some((i, off)) = here.min_by(|p, q| p.1.total_cmp(&q.1)) else { return 0. };
        if x.abs() < 0.5 || off > 0.3 {
            return 0.;
        }
        let map = self.c.track.lane.as_ref().map_or(self.c, |lane| &lane.course);
        let line = line_code(self.c, i).and_then(|code| map.track.others.as_ref()?.courses().iter().find(|o| &*o.line.code == code));
        line.map_or(0., |o| (o.line.train.width - self.c.line.train.width) / 2.)
    }
    /// The middle and level of every road.
    fn roads(&self, track: &Stretch, d: f64) -> Vec<[f64; 2]> {
        if self.special {
            return vec![[0., 0.], [gap_at(self.c, d), 0.]];
        }
        let rails = track.rails(d);
        let mut out = vec![];
        for (i, l) in rails.iter().enumerate() {
            let r = rails[i + 1..].iter().find(|r| (r[0] - l[0] - self.gauge).abs() < 0.05 && (r[1] - l[1]).abs() < 2. * CANT);
            out.extend(r.map(|r| [(l[0] + r[0]) / 2., (l[1] + r[1]) / 2.]));
        }
        out
    }
    fn hits(&mut self, track: &Stretch, things: &Stretch, a: f64, z: f64) {
        let count = ((z - a) / SLAB).floor() as usize;
        let mut roads: Vec<_> = (0..=count).map(|i| self.roads(track, a + (i as f64 * SLAB).clamp(0.02, z - a - 0.02))).collect();
        // The train comes this way even where its rails are missing.
        for (i, list) in roads.iter_mut().enumerate() {
            let d = a + i as f64 * SLAB;
            if d >= self.reach[0] && d <= self.reach[1] && !list.iter().any(|r| r[0].abs() < 0.8 && r[1].abs() < LEVEL) {
                list.push([0., 0.]);
            }
        }
        let next = |i: usize, p: &[f64; 2], reach: f64| {
            let near = roads[i].iter().filter(|r| (r[0] - p[0]).abs() < reach && (r[1] - p[1]).abs() < LEVEL);
            near.min_by(|a, b| (a[0] - p[0]).abs().total_cmp(&(b[0] - p[0]).abs()))
        };
        for i in 0..count {
            let (from, to) = (a + i as f64 * SLAB, a + (i + 1) as f64 * SLAB);
            let w = self.half((from + to) / 2.);
            for p in &roads[i] {
                let Some(q) = next(i + 1, p, 0.4) else { continue };
                let w = w + self.wider((from + to) / 2., p[0]);
                let own = p[0].abs() < 0.05 && p[1].abs() < CANT;
                let within = own && from >= self.reach[0] && to <= self.reach[1];
                // Buffers and tunnel fronts stand at the very end of a road.
                if !within && (i > 1 && next(i - 2, p, 1.2).is_none() || i + 3 <= count && next(i + 3, p, 1.2).is_none()) {
                    continue;
                }
                let found = self.sweep(things, from, w, *p, *q);
                // The road may also end where this section does.
                let edge = !within && (i < 2 || i + 3 > count);
                // 유치선에 일부러 세워 둔 화차는 따로 적고, 걸린 것으로 세지 않는다. 같은 자리의 다른 물체는 그대로 센다.
                let standing = !own && parked_wagons(self.c, (from + to) / 2.).iter().any(|x| (x - p[0]).abs() < 0.5);
                let (parked, found): (Vec<_>, Vec<_>) = found.into_iter().partition(|f| standing && f.0 == WAGON);
                if !parked.is_empty() {
                    self.tell(parked, from, *p, "parked wagon");
                }
                if !found.is_empty() && !(edge && self.ends(from, p)) {
                    let depth = self.tell(found, from, *p, "road");
                    if own || !self.allowed(from, depth) && !self.on_spur(from, p[0]) {
                        self.out.hit = self.out.hit.max(depth);
                    }
                    if own {
                        self.own_hit = self.own_hit.max(depth);
                    }
                }
            }
        }
    }
    /// 왕십리 구내의 유치선(OSM 672855094와 이어지는 778783885, 1025048905)인가. 어느 계통도 달리지 않는
    /// 선로라, 거기 들어온 기둥과 난간은 적기만 하고 떨어뜨리지 않는다. 수인분당선에만 있다.
    fn on_spur(&self, d: f64, x: f64) -> bool {
        x.abs() > 1. && spur_axes(self.c, d).iter().any(|s| (s - x).abs() < 0.5)
    }
    /// Whether the table has this place with at least that much.
    fn allowed(&self, d: f64, depth: f64) -> bool {
        let st = self.c.before(d);
        TIGHT.iter().any(|(key, dir, name, [a, z], most)| {
            let here = *key == &*self.c.line.code && *dir == self.c.dir && *name == &*st.stop.name;
            here && (a - 2.5..=z + 2.5).contains(&(d - st.d)) && depth <= most + 0.005
        })
    }
    /// The track from `a` to `z`, with the blades that reach into it.
    fn built(&self, a: f64, z: f64) -> Stretch {
        const BLADE: f64 = 24.;
        let model = |a: f64, z: f64| track_section(self.c, &self.kit, a, z).model;
        let ends = [((a - BLADE).max(0.), a), (z, (z + BLADE).min(self.c.length))];
        let around: Vec<Model> = ends.into_iter().filter(|(a, z)| z - a > 0.1).map(|(a, z)| model(a, z)).collect();
        Stretch::beside(&model(a, z), &around.iter().collect::<Vec<_>>(), self.c, a, z)
    }
    /// Whether a road ends within a few metres, also beyond this section.
    fn ends(&self, from: f64, p: &[f64; 2]) -> bool {
        let (a, z) = ((from - 12.).max(0.), (from + SLAB + 12.).min(self.c.length));
        let built = self.built(a, z);
        let there = |r: &[f64; 2]| (r[0] - p[0]).abs() < 1.2 && (r[1] - p[1]).abs() < LEVEL;
        let mut places = [from - 4., from + SLAB + 4.].into_iter().filter(|d| *d > a && *d < z);
        places.any(|d| !self.roads(&built, d).iter().any(there))
    }
    /// What reaches into a train that goes from `p` to `q` within one slab,
    /// how far and where.
    fn sweep(&self, things: &Stretch, from: f64, w: f64, p: [f64; 2], q: [f64; 2]) -> Vec<(Mat, f64, [f64; 3])> {
        let to = from + SLAB;
        let mut found = vec![];
        let own = p[0].abs() < 0.05 && p[1].abs() < CANT;
        for piece in things.slab((from + to) / 2.).chain(things.screens.iter().filter(|_| own)) {
            let [d, x, y] = [0, 1, 2].map(|k| extent(&piece.at, k));
            let (l, r) = (p[0].min(q[0]) - w, p[0].max(q[0]) + w);
            if d.1 < from || d.0 > to || x.1 < l || x.0 > r || y.1 < LOW + p[1].min(q[1]) || y.0 > HIGH + p[1].max(q[1]) {
                continue;
            }
            let mut shape = piece.at.to_vec();
            cut(&mut shape, 0, from, true);
            cut(&mut shape, 0, to, false);
            for v in &mut shape {
                let t = (v[0] - from) / SLAB;
                v[1] -= p[0] + (q[0] - p[0]) * t;
                v[2] -= p[1] + (q[1] - p[1]) * t;
            }
            for (k, limit, above) in [(1, -w, true), (1, w, false), (2, LOW, true), (2, HIGH, false)] {
                cut(&mut shape, k, limit, above);
            }
            if shape.is_empty() {
                continue;
            }
            let (l, r) = extent(&shape, 1);
            let depth = w - if l < 0. && r > 0. { 0. } else { l.abs().min(r.abs()) };
            // Up to 6 cm is within the accuracy of the swept width on a bend.
            if depth > 0.06 {
                found.push((piece.material, depth, shape[0]));
                // FACES=1이면 걸린 면의 세 꼭짓점(선로 거리, 옆, 레일 위)을 적는다.
                if std::env::var_os("FACES").is_some() {
                    let _ = writeln!(std::io::stderr(), "    face {:?} {:.2?}", piece.material, piece.at);
                }
            }
        }
        found
    }
    /// Writes down what was found and gives the greatest depth.
    fn tell(&mut self, found: Vec<(Mat, f64, [f64; 3])>, from: f64, p: [f64; 2], what: &'static str) -> f64 {
        let mut most = 0f64;
        for (material, depth, at) in found {
            most = most.max(depth);
            let st = self.c.before(from);
            let place = (from - st.d) / 100.;
            if self.said.insert(format!("{what} {material:?} {:.0} {} {place:.0}", p[0], st.index)) {
                let row = format!(
                    "    {} {:+.0} m, {what} at {:+.2} m, {:+.2} m up: {material:?} reaches in {depth:.2} m, {at:.2?}",
                    st.stop.name,
                    from - st.d,
                    p[0],
                    p[1],
                );
                println!("{row}");
                // 제 선로에 걸린 자리는 묶음이 끝나기 전에도 볼 수 있게 바로 적는다.
                if depth > OWN && p[0].abs() < 0.05 && p[1].abs() < CANT {
                    let _ = writeln!(std::io::stderr(), "{} {}:{row}", self.c.line.code, self.c.dir);
                }
            }
            let kind = match what {
                "road" => "hit",
                "intercity train" => "intercity hit",
                _ => what,
            };
            self.runs.note(kind, from, depth, 12.);
        }
        most
    }
    /// Whether the land has a side track there: one rail on either hand.
    fn side_track(&mut self, d: f64, x: f64) -> bool {
        let Some(land) = self.land.clone() else { return false };
        let p = self.c.frame(d);
        let across = x * self.c.layout_sign(d);
        let (px, pz) = (p.x - p.dz * across, p.z + p.dx * across);
        let key = ((px / 250.).floor() as i32, (pz / 250.).floor() as i32);
        // A track belongs to one square and may reach into the next.
        for cell in (key.0 - 1..=key.0 + 1).flat_map(|i| (key.1 - 1..=key.1 + 1).map(move |j| (i, j))) {
            if self.beside.contains_key(&cell) {
                continue;
            }
            let b = Batch::new(self.c, &self.kit, "");
            land.sidetracks(&b, cell);
            let model = b.finish();
            let heads = model.draws.iter().filter(|o| o.material == Mat::CHROME).flat_map(|o| &o.instances);
            // 옆 선로의 레일은 길이만 늘인 모형이다.
            let whole = |v: [f64; 3]| (v.iter().map(|x| x * x).sum::<f64>().sqrt() - 1.).abs() < 1e-4;
            let ends = heads.map(|i| i.columns.map(|c| c.map(f64::from))).filter(|m| whole(m[0]) && whole(m[1]));
            let list = ends.map(|m| {
                let ([u, _, v], [x, _, z]) = (m[2], m[3]);
                [x - u / 2., z - v / 2., x + u / 2., z + v / 2.]
            });
            self.beside.insert(cell, list.collect());
        }
        let cells = (key.0 - 1..=key.0 + 1).flat_map(|i| (key.1 - 1..=key.1 + 1).map(move |j| (i, j)));
        let mut hands = [false; 2];
        for [x, z, u, v] in cells.flat_map(|cell| &self.beside[&cell]) {
            let (dx, dz) = (u - x, v - z);
            let t = ((px - x) * dx + (pz - z) * dz) / (dx * dx + dz * dz);
            if !(-0.05..=1.05).contains(&t) {
                continue;
            }
            let (ox, oz) = (x + dx * t - px, z + dz * t - pz);
            let off = oz * p.dx - ox * p.dz;
            if (0.4..1.1).contains(&off.abs()) {
                hands[usize::from(off > 0.)] = true;
            }
        }
        hands == [true; 2]
    }
    /// The same for the intercity trains, where the traffic puts them. They
    /// are not all on roads whose rails are found above.
    fn intercity(&mut self, track: &Stretch, things: &Stretch, a: f64, z: f64, rails: bool) {
        for i in 0..((z - a) / SLAB).floor() as usize {
            let (from, to) = (a + i as f64 * SLAB, a + (i + 1) as f64 * SLAB);
            let mut lanes: Vec<[[f64; 2]; 2]> = vec![];
            for (path, _) in self.paths.iter().filter(|(_, reach)| from >= reach[0] && to <= reach[1]) {
                let (x, y) = (self.express.axis(self.c, path, from), self.express.axis(self.c, path, to));
                let Some((x, y)) = x.zip(y) else { continue };
                // 두정 남쪽의 본선은 완행과 비스듬해 2 m에 0.8 m까지 옮겨 간다. 그보다 크면 다른 선로로 건너뛴 것이다.
                if (x - y).abs() > ASLANT {
                    self.runs.note("intercity train not followed", from, (x - y).abs(), 12.);
                    continue;
                }
                // 옆의 둥근 굴에 든 차량은 그리지 않는다.
                if self.express.walled_off(self.c, (from + to) / 2., (x + y) / 2.) {
                    continue;
                }
                // 광명으로 가는 연결선은 본선과 높이가 다르다.
                let [low, high] = [from, to].map(|d| self.express.level(self.c, path, d));
                let same = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).abs() < 0.02 && (p[1] - q[1]).abs() < 0.02;
                if !lanes.iter().any(|[l, h]| same(*l, [x, low]) && same(*h, [y, high])) {
                    lanes.push([[x, low], [y, high]]);
                }
            }
            if lanes.is_empty() {
                continue;
            }
            let bend = self.c.curvature((from + to) / 2.).abs();
            let w = COACH / 2. + 0.02 + 24.5 * 24.5 / 16. * bend;
            let roads = if rails { self.roads(track, from + 0.02) } else { vec![] };
            for [[x, low], to] in lanes {
                // 단면은 달리는 선로에 직각이라, 비스듬한 열차는 그만큼 넓게 지난다.
                let w = w * 1f64.hypot((to[0] - x) / SLAB);
                let found = self.sweep(things, from, w, [x, low], to);
                let depth = self.tell(found, from, [x, low], "intercity train");
                self.guest_hit = self.guest_hit.max(depth);
                // Farther out the sections do not reach.
                let near = rails && x.abs() < 37.;
                if near && !roads.iter().any(|r| (r[0] - x).abs() < 0.3 && (r[1] - low).abs() < LEVEL) && !self.side_track(from, x) {
                    self.stray += SLAB;
                    self.runs.note("no rails under an intercity train", from, x.abs(), 12.);
                }
            }
        }
    }
    /// Whether a road is drawn at this place both before and after `d`. Where
    /// the map takes over, the loop ends in the plan but not on the ground.
    fn goes_on(&self, d: f64, x: f64) -> bool {
        let (a, z) = ((d - 20.).max(0.), (d + 20.).min(self.c.length));
        let built = self.built(a, z);
        [d - 3., d + 3.].iter().all(|d| self.roads(&built, *d).iter().any(|r| (r[0] - x).abs() < 0.8))
    }
    /// 제 선로만 `wanted`인 토막에서 본다. 두 레일 가운데 하나가 1 m 넘게 없는 자리마다 그 길이와 끝을 돌려준다. 들어온
    /// 깊이는 `own_hit`에 남는다. `track`이 건너뛰는 구내에서도 레일을 센다.
    ///
    /// 급행을 먼저 보내는 완행의 대피선은 선로 토막이 아니라 땅이 지도의 측선으로 그린다. 그 둘레에서 레일이 빈 토막에서만
    /// `land`의 측선을 지어, 열차와 나란한 레일이 있는지 본다.
    fn own_road(&mut self, wanted: &[bool], [from, to]: [f64; 2]) -> Vec<[f64; 2]> {
        let (c, kit) = (self.c, self.kit.clone());
        let mut built: HashMap<usize, Model> = HashMap::new();
        let (mut missing, mut found) = ([0f64; 2], vec![]);
        let (refuges, mut yard) = (beside_refuges(c), self.land.clone().map(Yard::on));
        for i in (0..wanted.len()).filter(|i| wanted[*i]) {
            let (first, last) = (i.saturating_sub(1), (i + 1).min(wanted.len() - 1));
            built.retain(|k, _| (first..=last).contains(k));
            for k in first..=last {
                let end = c.length.min((k + 1) as f64 * SECTION);
                built.entry(k).or_insert_with(|| track_section(c, &kit, k as f64 * SECTION, end).model);
            }
            let (a, z) = (i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION));
            let around: Vec<&Model> = (first..=last).filter(|k| *k != i).map(|k| &built[&k]).collect();
            let here = Stretch::beside(&built[&i], &around, c, a, z);
            // 열차가 서는 자리를 이만큼 지난 데까지만 잰다. 그 너머의 차막이는 길을 막는 것이 아니다.
            const PAST: f64 = 4.;
            let (near, beyond) = (a.max(from - PAST), z.min(to + PAST));
            if beyond - near > SLAB {
                self.hits(&here, &here, near, beyond);
            }
            let ends = i == last || !wanted[i + 1];
            let places: Vec<f64> = (0..).map(|j| a + 0.25 + f64::from(j) * 0.5).take_while(|d| *d < z).collect();
            let gauge = self.gauge;
            let read = |d: &f64| {
                let heads = here.across(*d, |m| m == Mat::CHROME);
                [-gauge / 2., gauge / 2.].map(|x| heads.iter().any(|[l, r]| l[0] - 0.05 < x && r[0] + 0.05 > x && l[1].max(r[1]).abs() < CANT))
            };
            let mut rails: Vec<[bool; 2]> = places.iter().map(read).collect();
            let within = |d: f64| d >= from && d <= to;
            let bare = places.iter().zip(&rails).any(|(d, there)| within(*d) && *there != [true; 2]);
            let refuge = refuges.iter().any(|[p, q]| *p < z && *q > a);
            if let Some(yard) = yard.as_mut().filter(|_| bare && refuge) {
                lend(c, &yard.beside(here, &kit, c, a, z), &places, &mut rails);
            }
            for (d, there) in places.into_iter().zip(rails) {
                for (there, missing) in there.into_iter().zip(&mut missing) {
                    let absent = !there && within(d);
                    *missing += if absent { 0.5 } else { 0. };
                    if *missing > 0. && (!absent || ends && d + 0.5 >= z) {
                        found.extend((*missing > 1.).then_some([*missing, d]));
                        *missing = 0.;
                    }
                }
            }
        }
        found
    }
    /// `first`에서 `past` 앞까지의 토막을 잰다.
    fn track(&mut self, [first, past]: [usize; 2]) {
        let c = self.c;
        let count = (c.length / SECTION).ceil() as usize;
        let mut structures = Structures::new(c);
        let mut before: Vec<[f64; 2]> = vec![];
        // Neighbouring roads that keep their distance: from, to, x, distance, least.
        let mut close: Vec<[f64; 5]> = vec![];
        // Metres without a rail, and how many of them are left out on purpose.
        let mut missing = [[[0f64; 2]; 2]; 2];
        let kit = self.kit.clone();
        let model = |i: usize| (i < count).then(|| track_section(c, &kit, i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION)).model);
        let (mut last, mut next) = (first.checked_sub(1).and_then(&model), model(first));
        for i in first..past {
            let (a, z) = (i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION));
            let now = next.expect("no section");
            next = model(i + 1);
            let around: Vec<&Model> = last.iter().chain(&next).collect();
            let built = Stretch::beside(&now, &around, c, a, z);
            last = Some(now);
            self.hits(&built, &built, a, z);
            self.intercity(&built, &built, a, z, true);
            structures.look(c, &built, a, z);
            // Rails which end at a section boundary have to meet the next piece.
            let here = built.rails(a + 0.02);
            for r in &here {
                let level = before.iter().filter(|p| (p[1] - r[1]).abs() < LEVEL);
                let Some(old) = level.min_by(|p, q| (p[0] - r[0]).abs().total_cmp(&(q[0] - r[0]).abs())) else { continue };
                let off = (old[0] - r[0]).abs();
                // A road far away can bend within the 4 cm between the cuts, so more is allowed there.
                let slant = 0.002 * r[0].abs();
                // A road that forks here starts beside a rail which itself runs on.
                // Where a blade leaves its stock rail the two heads touch on one side of the cut and
                // count as one rail in the middle of them, and on the other side they are just apart.
                let parted = |one: &[f64; 2], two: &[[f64; 2]]| {
                    let pair = |p: &[f64; 2], q: &[f64; 2]| q[0] - p[0] < 0.08 && ((p[0] + q[0]) / 2. - one[0]).abs() < 0.015;
                    two.windows(2).any(|w| pair(&w[0], &w[1]) && w.iter().all(|e| (e[1] - one[1]).abs() < 0.01))
                };
                if parted(old, &here) || parted(r, &before) {
                    continue;
                }
                if off > 0.015 + slant && off < 0.5 && !here.iter().any(|o| o != r && (o[0] - old[0]).abs() < 0.015) {
                    self.out.step += 1;
                    if self.said.insert(format!("step {a:.0} {:.1}", r[0])) {
                        println!("    {a:.0} rails {old:.3?} -> {r:.3?} of {before:.3?} -> {here:.3?}");
                    }
                    self.runs.note("step", a, off, 0.);
                }
            }
            // Where the rails before the cut would lie past it, going on as they do over the last
            // 0.2 m. Those under a flyover cross it at up to 36 degrees.
            let earlier = built.rails(z - 0.22);
            before = built.rails(z - 0.02);
            // One that begins within those 0.2 m has no place there: the nearest is the rail it leaves.
            let ends = before.clone();
            let nearest = |list: &[[f64; 2]], r: &[f64; 2]| {
                let same = list.iter().filter(|e| (e[1] - r[1]).abs() < 0.02 && (e[0] - r[0]).abs() < 0.2);
                same.min_by(|p, q| (p[0] - r[0]).abs().total_cmp(&(q[0] - r[0]).abs())).copied()
            };
            for r in &mut before {
                if let Some(e) = nearest(&earlier, r).filter(|e| nearest(&ends, e) == Some(*r)) {
                    r[0] += (r[0] - e[0]) * 0.2;
                }
            }
            for d in (0..6).map(|j| a + f64::from(j) * 10. + 0.1).take_while(|d| *d < z) {
                let mut xs: Vec<f64> = self.roads(&built, d).iter().filter(|r| r[1].abs() < CANT).map(|r| r[0]).collect();
                xs.sort_by(f64::total_cmp);
                for pair in xs.windows(2) {
                    let gap = pair[1] - pair[0];
                    if gap <= 0.03 || gap >= 3.5 || pair.iter().any(|x| self.on_spur(d, *x)) {
                        continue;
                    }
                    // A turnout keeps changing its distance.
                    match close.iter_mut().find(|o| (o[1] - d + 10.).abs() < 1. && (o[2] - pair[1]).abs() < 1. && (o[3] - gap).abs() < 0.12)
                    {
                        Some(o) => *o = [o[0], d, pair[1], gap, o[4].min(gap)],
                        None => close.push([d, d, pair[1], gap, gap]),
                    }
                }
            }
            if self.special {
                continue;
            }
            for d in (0..).map(|j| a + 0.25 + f64::from(j) * 0.5).take_while(|d| *d < z) {
                // Two heads run together at the blades and frogs of points.
                let heads = built.across(d, |m| m == Mat::CHROME);
                let head = |x: f64, level: f64| {
                    heads.iter().any(|[l, r]| l[0] - 0.05 < x && r[0] + 0.05 > x && (l[1].max(r[1]) - level).abs() < CANT)
                };
                for (road, missing) in missing.iter_mut().enumerate() {
                    // The opposite road has levels of its own in places.
                    let (middle, level) = if road == 0 { (0., 0.) } else { (gap_at(c, d), c.beside(d)) };
                    // The road beside is left out where it has its own bore or level.
                    let hidden = if road == 0 {
                        self.junction(d) && !self.crossing.is_some_and(|[a, b]| d >= a && d <= b)
                    } else {
                        let stacked = c.nearest(d).layout.as_deref() == Some("stacked");
                        self.junction(d) || c.tunnel(d) || shared_route(c, d, 1.) || stacked || middle < 1.6
                    };
                    for (side, [length, left]) in [-1., 1.].iter().zip(missing) {
                        if !head(middle + side * self.gauge / 2., level) {
                            *length += 0.5;
                            *left += if hidden { 0.5 } else { 0. };
                            continue;
                        }
                        if *length > *left / 0.9 {
                            self.out.gap += *length;
                            self.runs.note(["gap on its own road", "gap"][road], d - *length, *length, 0.);
                            self.own_gap += if road == 0 { *length } else { 0. };
                        }
                        (*length, *left) = (0., 0.);
                    }
                }
            }
            for d in (0..).map(|j| a + 1.5 + f64::from(j) * 6.).take_while(|d| *d < z - 0.1) {
                let bed = built.across(d, |m| m != Mat::CHROME && m != Mat::RAIL_WEB);
                let under = |x: f64| {
                    bed.iter().any(|[l, r]| {
                        let y = || l[1] + (r[1] - l[1]) * (x - l[0]) / (r[0] - l[0]).max(1e-6);
                        l[0] <= x && r[0] >= x && (-1.8..LOW).contains(&y())
                    })
                };
                if !(under(0.05 - self.gauge / 2.) && under(self.gauge / 2. - 0.8)) && !on_han(c, d) && !self.junction(d) {
                    self.out.bare += 6.;
                    self.runs.note("bare", d, 6., 12.);
                }
            }
        }
        // 다리는 끝까지 보아야 틈을 셀 수 있다.
        if [first, past] == [0, count] {
            structures.close();
        }
        self.out.seam += structures.seam;
        self.out.span += structures.span;
        self.out.bearing += structures.bearing;
        self.runs.0.append(&mut structures.runs.0);
        // A rail that never comes back is the end of the road, but not before
        // the train has got there.
        let end = c.length.min(past as f64 * SECTION);
        let reach = self.reach[1].min(end);
        for [length, left] in if self.special { [[0.; 2]; 2] } else { missing[0] } {
            let from = end - length;
            if reach - from > left / 0.9 + 0.5 {
                self.out.gap += reach - from;
                self.own_gap += reach - from;
                self.runs.note("gap on its own road", from, reach - from, 0.);
            }
        }
        for o in close.iter().filter(|o| o[1] - o[0] >= 90.) {
            self.out.close += o[1] - o[0];
            self.runs.note("close", o[0], 3.5 - o[4], 0.);
        }
        // 강동을 지나 상행 마천지선은 끝벽의 어귀로 들고(+104 m), 하행은 5호선에서 갈라진다(+240 m). 거기서
        // 옆 선로는 제 굴로 들어가 보이지 않는다(그림 dive-gangdong-*, nose-gangdong-*).
        let mouths: Vec<f64> = c.stations.iter().filter_map(|st| third_end(c, st)).chain(part_ends(c).into_iter().take(2)).collect();
        let start = first as f64 * SECTION;
        let mut x = siding_at(c, start);
        for d in (1..).map(|i| start + f64::from(i)).take_while(|d| *d < end) {
            let next = siding_at(c, d);
            // 신도림의 4번 선로는 방의 벽에 난 어귀에서 끝나고, 그 너머의 기지로 가는 굴은 짓지 않는다.
            let walled = outer_end(c, c.nearest(d)).is_some_and(|end| end > d - 1.01 && end < d + 0.01) && c.dir < 0.;
            let drawn = self.junction(d) || self.junction(d - 1.) || on_han(c, d) || c.nearest(d).stop.code == "211" || walled || mouths.iter().any(|m| (m - d).abs() < 2.);
            if (next - x).abs() > 1. && !drawn && !self.goes_on(d, if next.abs() > x.abs() { next } else { x }) {
                self.out.jump += 1;
                self.runs.note("jump", d, (next - x).abs(), 0.);
            }
            x = next;
        }
    }
    /// `from`에서 `to`까지에 있는 역을 잰다.
    fn stations(&mut self, [from, to]: [f64; 2]) {
        let c = self.c;
        for st in c.stations.iter().filter(|st| (from..=to).contains(&st.d)) {
            let model = Station::new(c, &self.kit, st, &FILES.net).model;
            // The model may be that of longer trains, about another middle.
            let mut ends = [st.d - st.half, st.d + st.half];
            if let Some(stand) = on_map(c, st) {
                let [a, z] = stand.home.back(stand.st.d - stand.st.half, stand.st.d + stand.st.half);
                ends = [ends[0].min(a), ends[1].max(z)];
            }
            let (from, to) = ((ends[0] - 30.).max(0.), c.length.min(ends[1] + 30.));
            for i in 0..((to - from) / SECTION).ceil() as usize {
                let (a, z) = (from + i as f64 * SECTION, to.min(from + (i + 1) as f64 * SECTION));
                let track = self.built(a, z);
                let things = Stretch::new(&model, c, a, z);
                self.hits(&track, &things, a, z);
                self.intercity(&track, &things, a, z, false);
            }
        }
    }
}

/// 땅과 배경 선로가 제 선로의 열차 자리에 얼마나 들어오는지(m).
#[derive(Debug, Default)]
struct Beside {
    earth: f64,
    tracks: f64,
    /// 길, 보도, 가로 시설물.
    streets: f64,
    /// 한강과 하천의 다리.
    bridges: f64,
    /// 역에서 따로 짓는 것: 스크린도어, 에스컬레이터, 계단 둘레의 벽, 대합실.
    halls: f64,
    /// 거리의 건물과 그 앞마당, 지하철 출입구.
    houses: f64,
}
impl Ride<'_> {
    /// 제 선로의 열차 자리에 들어온 깊이.
    fn block<'m>(&mut self, models: impl IntoIterator<Item = &'m Model>, a: f64, z: f64, what: &'static str) -> f64 {
        let mut deep = 0f64;
        for model in models {
            let things = Stretch::new(model, self.c, a, z);
            for d in (0..).map(|j| a + f64::from(j) * SLAB).take_while(|d| d + SLAB <= z) {
                if d < self.reach[0] || d + SLAB > self.reach[1] {
                    continue;
                }
                let found = self.sweep(&things, d, self.half(d + SLAB / 2.), [0.; 2], [0.; 2]);
                if !found.is_empty() {
                    deep = deep.max(self.tell(found, d, [0.; 2], what));
                }
            }
        }
        deep
    }
    /// 앱은 선로 토막과 역 말고도 땅과 지도의 다른 철길을 따로 그린다. 그것이 제 선로를 막는지 본다.
    /// 심은 나무와 먼 풍경은 아직 보지 않는다.
    fn surroundings(&mut self, shop: &Workshop) -> Beside {
        let (c, land, grounds) = (self.c, self.land.clone().unwrap(), &shop.grounds);
        let mut out = Beside::default();
        let mut models: HashMap<(i32, i32), (Model, BuiltPlot)> = HashMap::new();
        let mut decks: HashMap<usize, Made> = HashMap::new();
        let mut halls: HashMap<usize, Vec<Made>> = HashMap::new();
        let mut houses: HashMap<(i32, i32), Made> = HashMap::new();
        let spans = spans(c);
        for i in 0..(c.length / SECTION).ceil() as usize {
            let (a, z) = (i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION));
            if z < self.reach[0] || a > self.reach[1] {
                continue;
            }
            for d in (0..).map(|j| a + f64::from(j) * SLAB).take_while(|d| *d < z) {
                if d < self.reach[0] || d > self.reach[1] {
                    continue;
                }
                let (p, sign, w) = (c.frame(d), c.layout_sign(d), self.half(d));
                let high = [-w, -0.75, 0., 0.75, w].map(|q| {
                    let (x, z) = (p.x - p.dz * q * sign, p.z + p.dx * q * sign);
                    let level = land.surface.ground(x, z) - p.y;
                    if (0.1..HIGH).contains(&level) && !land.surface.open(x, z) { level } else { 0. }
                });
                let high = high.into_iter().fold(0., f64::max);
                if high > 0. {
                    out.earth = out.earth.max(high);
                    self.runs.note("earth over the rails", d, high, SLAB * 2.);
                }
            }
            let mut near = vec![];
            for d in [a, (a + z) / 2., z] {
                let p = c.frame(d);
                for (x, z) in [(-30., -30.), (-30., 30.), (30., -30.), (30., 30.)] {
                    let cell = (((p.x + x) / 250.).floor() as i32, ((p.z + z) / 250.).floor() as i32);
                    if !near.contains(&cell) {
                        near.push(cell);
                    }
                }
            }
            models.retain(|cell, _| near.contains(cell));
            let tiles = Arc::new(near.iter().copied().collect::<HashSet<_>>());
            for cell in near {
                let (tracks, streets) = models.entry(cell).or_insert_with(|| {
                    let b = Batch::new(&land.course, &self.kit, "");
                    land.sidetracks(&b, cell);
                    (b.finish(), grounds.build(Plot::Street(cell), Order::Street(tiles.clone())))
                });
                let deep = self.block([&*tracks], a, z, "other tracks");
                out.tracks = out.tracks.max(deep);
                // 길의 조각에는 배경 선로도 들어 있다. 앞에서 걸린 토막은 다시 세지 않는다.
                if deep == 0. {
                    out.streets = out.streets.max(self.block(streets.solid(), a, z, "street"));
                }
            }
            decks.retain(|i, _| spans[*i].b > a - 60.);
            for (i, _) in spans.iter().enumerate().filter(|(_, s)| s.a < z + 60. && s.b > a - 60.) {
                let deck = decks.entry(i).or_insert_with(|| shop.make(Key::Bridge(i), Job::Plain));
                out.bridges = out.bridges.max(self.block(deck.models(), a, z, "bridge"));
            }
            // 대합실은 승강장보다 길 수 있다.
            let by = |st: &Platform| st.d - st.half - 150. < z && st.d + st.half + 150. > a;
            halls.retain(|i, _| by(&c.stations[*i]));
            for (i, _) in c.stations.iter().enumerate().filter(|(_, st)| by(st)) {
                let made = halls.entry(i).or_insert_with(|| {
                    let station = shop.make(Key::Station(i), Job::Plain);
                    let Made::Station(own) = &station else { unreachable!() };
                    let hall = own.0.upstairs.clone().map(|up| shop.make(Key::Hall(i), Job::Hall(up)));
                    [station].into_iter().chain(hall).collect()
                });
                for (piece, what) in made.iter().zip(["station", "hall"]) {
                    out.halls = out.halls.max(self.block(piece.models(), a, z, what));
                }
            }
            let viewer = c.frame((a + z) / 2.);
            let cell = ((viewer.x / 250.).floor() as i32, (viewer.z / 250.).floor() as i32);
            let mut near = vec![];
            for d in [a, (a + z) / 2., z] {
                let p = c.frame(d);
                for (x, z) in [(-60., -60.), (-60., 60.), (60., -60.), (60., 60.)] {
                    let k = (((p.x + x) / TILE).floor() as i32, ((p.z + z) / TILE).floor() as i32);
                    if !near.contains(&k) {
                        near.push(k);
                    }
                }
            }
            houses.retain(|k, _| near.contains(k));
            for k in near {
                let tile = houses.entry(k).or_insert_with(|| {
                    let job = cityscape::Job::Tile(k, LightMode::Day, cell, None);
                    shop.make(Key::Town(job), Job::Plain)
                });
                out.houses = out.houses.max(self.block(tile.models(), a, z, "house"));
            }
        }
        out
    }
}

/// 이 열차가 `within` 안에서 만나는 땅과 둘레의 것들. 앱(world.rs)의 RailWorld::open과 같은 차례로 짓는다.
fn beside_the_road(key: &str, c: &Arc<Course>, ground: Arc<SeoulLand>, within: Option<[f64; 2]>) -> Option<String> {
    let (_, hills, power) = Grounds::load_files().unwrap();
    let (blocks, net) = (Blocks::load().unwrap(), Arc::new(seoul_network(&db())));
    let mut ride = Ride::new(c);
    if let Some(span) = within {
        ride.reach = span;
    }
    street_materials(&ride.kit);
    let grounds = Grounds::new(&ground, &ride.kit, hills, power);
    let (floor, sky) = (grounds.clearance(), grounds.clone());
    let city = City::new(
        c.map(),
        ride.kit.clone(),
        ground.clone(),
        Box::new(move |x, z, w, l, yaw| floor(x, z, w, l, yaw)),
        ground.roads.clone(),
        blocks,
        Box::new(move |b, x, z, tower| sky.skyline(b, x, z, tower)),
        park,
    );
    let city = Arc::new(city.with_town(Town::open()));
    let roofs = Arc::downgrade(&city);
    ground.set_roofs(move |x, z| roofs.upgrade().map_or(f64::NEG_INFINITY, |city| city.roof(x, z)));
    let shop = Workshop { course: c.clone(), kit: ride.kit.clone(), net, grounds, city };
    ride.land = Some(ground);
    let out = ride.surroundings(&shop);
    let _ = writeln!(std::io::stderr(), "{key} {} beside: {out:.2?}", c.dir);
    ride.runs.list(key, c, SLAB);
    let hit = [out.earth, out.tracks, out.streets, out.bridges, out.halls, out.houses].iter().any(|v| *v > 0.);
    hit.then(|| format!("{key} {}: {out:.2?}", c.dir))
}

// 4호선 금정 앞에서는 경부선의 둑이 굴을 가로막고 땅이 레일을 덮었는데, 선로 토막과 역만 재는 시험은
// 0을 내었다. `PLACES`에 적은 계통을 본다.
#[test]
fn neither_earth_nor_other_tracks_block_the_road() {
    let mut failed = vec![];
    // 자료의 자리는 FILES를 처음 열 때 정해진다.
    for (key, dir) in lines(&["K4"]).into_iter().flat_map(|key| [(key.clone(), 1.), (key, -1.)]) {
        let (c, ground) = land(&key, dir);
        failed.extend(beside_the_road(&key, &c, ground, None));
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 서울 급행의 두 방향. 기본 열차로 재는 시험에는 이 선로가 없다. 평일의 상행은 둘 다 영등포에 선다.
pub(super) fn seoul_expresses() -> Vec<Arc<Course>> {
    [1., -1.].map(|dir| line_one_train("서울 급행", dir)).to_vec()
}
/// 평일의 경부선 계통에서 그 종별과 방향의 첫 열차. 남영을 지나는 것만 고른다.
pub(super) fn line_one_train(kind: &str, dir: f64) -> Arc<Course> {
    use seoul_port::seoul::network::departure;
    use seoul_port::seoul::service::{Booking, read_runs, runs_file};
    LazyLock::force(&FILES);
    let runs = read_runs(&seoul_port::seoul::city::read(&format!("data/{}", runs_file("K1S", 0.))).unwrap(), "K1S").unwrap();
    let stops = &FILES.net.iter().find(|l| l.code == "K1S").unwrap().stops;
    let north = |r: &seoul_port::seoul::service::Run| r.calls.iter().any(|c| stops.get(c.station as usize).is_some_and(|s| s.name == "서울역"));
    let run = runs.iter().find(|r| r.key == "K1S" && r.type_ == kind && r.dir == dir && north(r)).unwrap();
    println!("{kind} {dir:+}: 열차 {}", run.number);
    let booking = Booking { run: run.clone(), day: 0., at: 0, runs: runs.clone() };
    let (plan, tracks) = departure(&db(), "K1S", run.calls[0].station as usize, dir, Some(&booking), None);
    Arc::new(Course::new(&plan.line, dir, &tracks))
}
/// 노량진 남쪽에서 완행과 비스듬히 갈라지는 서울 급행의 자리는 단면 사이의 어디에서 읽어도 제 선로의 한가운데다. 0.5 m마다의
/// 단면에서 바로 재던 때는 0.07 m까지 벗어나, 이어진 레일이 한쪽씩 빈 것으로 세였다.
#[test]
fn a_road_that_leans_off_the_trunk_is_read_where_it_lies() {
    for c in seoul_expresses() {
        let st = c.stations.iter().find(|s| s.stop.name == "노량진").unwrap();
        let (mut worst, mut leans) = (0f64, 0f64);
        for i in 0..100 {
            let d = st.d + (465. + f64::from(i) * 0.47) * c.dir;
            let from = (d / SECTION).floor() * SECTION;
            let (p, q) = (c.frame(d), c.frame(d + 1.));
            leans = leans.max(((q.z - p.z) * p.dx - (q.x - p.x) * p.dz).abs());
            let [at, across, _] = Stretch::local(&c, from, from + SECTION, true)([p.x, p.y, p.z]);
            assert!((at - d).abs() < 0.05, "{:+}: {d:.2} m를 {at:.2} m로 읽음", c.dir);
            worst = worst.max(across.abs());
        }
        println!("서울 급행 {:+}: 1 m에 옆으로 {leans:.2} m, 가장 큰 어긋남 {worst:.3} m", c.dir);
        assert!(leans > 0.2, "{:+}: 비스듬하지 않은 자리를 봄", c.dir);
        assert!(worst < 0.01, "{:+}: {worst:.3} m", c.dir);
    }
}
/// 선로가 끝나는 데(서울역)에서 남영을 지난 데까지.
fn from_the_bay(c: &Course) -> [f64; 2] {
    let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
    let (seoul, namyeong) = (at("서울역") - c.dir * (c.half_train + 4.), at("남영") + c.dir * 150.);
    [seoul.min(namyeong), seoul.max(namyeong)]
}

// 서울 급행의 정차점을 지상 승강장으로 옮겼을 때, 옛 거리로 적힌 표 때문에 땅이 레일을 덮었다.
#[test]
fn nothing_covers_the_express_between_seoul_and_namyeong() {
    let mut failed = vec![];
    for c in seoul_expresses() {
        failed.extend(beside_the_road("K1S 서울 급행", &c, land_of(&c), Some(from_the_bay(&c))));
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 남영 북쪽의 건넘선을 달리는 서울 급행의 선로 가운데에서 옆의 기둥과 난간까지. 급행의 장면과, 그 급행이 옆에
/// 보이는 1호선의 장면에서 잰다. 레일 위 0.42~3.9 m만 본다.
#[test]
fn the_express_has_room_beside_the_crossover_north_of_namyeong() {
    const WIDE: f64 = 3.5;
    let mut close = vec![];
    for express in seoul_expresses() {
        let ride = Ride::new(&express);
        let scenes = [("서울 급행", express.clone(), land_of(&express))].into_iter().chain(["K1", "K1S", "K1D"].map(|key| {
            let (c, ground) = land(key, express.dir);
            (key, c, ground)
        }));
        for (name, c, ground) in scenes {
            let inside = |z: f64| (1780. ..2000.).contains(&z);
            let mut models: Vec<Model> = vec![];
            for i in 0..(c.length / SECTION).ceil() as usize {
                let (a, z) = (i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION));
                let p = c.frame((a + z) / 2.);
                if inside(p.z) && p.x.abs() < 1000. {
                    models.push(track_section(&c, &ride.kit, a, z).model);
                }
            }
            let mut cells = HashSet::new();
            let at: Vec<f64> = (0..(express.length / SLAB) as usize).map(|i| i as f64 * SLAB).filter(|d| {
                let p = express.frame(*d);
                (1820. ..1960.).contains(&p.z) && p.x.abs() < 1000.
            }).collect();
            assert!(!at.is_empty() && !models.is_empty(), "{name}: 잴 자리가 없습니다");
            for d in &at {
                let p = express.frame(*d);
                for (x, z) in [(-30., -30.), (-30., 30.), (30., -30.), (30., 30.)] {
                    cells.insert((((p.x + x) / 250.).floor() as i32, ((p.z + z) / 250.).floor() as i32));
                }
            }
            for cell in cells {
                let b = Batch::new(&ground.course, &ride.kit, "");
                ground.sidetracks(&b, cell);
                models.push(b.finish());
            }
            let (from, to) = (at[0], at[at.len() - 1] + SLAB);
            let things: Vec<Stretch> = models.iter().map(|m| Stretch::new(m, &express, from, to)).collect();
            let mut least: Option<(f64, f64, Mat, [f64; 3])> = None;
            for d in at {
                for (material, depth, place) in things.iter().flat_map(|t| ride.sweep(t, d, WIDE, [0.; 2], [0.; 2])) {
                    let off = WIDE - depth;
                    if off < 2. {
                        let _ = writeln!(std::io::stderr(), "  {name} {}: z {:.0}, 옆 {off:.2} m, 높이 {:.2} m, {material:?}", express.dir, express.frame(d).z, place[2]);
                    }
                    if least.as_ref().is_none_or(|l| off < l.0) {
                        least = Some((off, express.frame(d).z, material, place));
                    }
                }
            }
            let _ = writeln!(std::io::stderr(), "{name} {}: 가장 가까운 것 {least:.2?}", express.dir);
            if let Some((off, z, ..)) = least.filter(|l| l.0 < express.line.train.width / 2. + 0.1) {
                close.push(format!("{name} {}: z {z:.0}에서 {off:.2} m", express.dir));
            }
        }
    }
    assert!(close.is_empty(), "{close:#?}");
}

/// 같은 자리를 다른 노선의 장면에서 본다. 거기서 배경 선로가 놓인 높이보다 땅이 높으면 안 된다.
#[test]
fn no_scene_covers_the_road_of_the_express_north_of_namyeong() {
    let express = seoul_expresses().remove(0);
    let own = land_of(&express);
    let [a, z] = from_the_bay(&express);
    // 장면끼리의 차이는 옆으로 60 m까지 본다. 구내와 승강장에서 눈에 드는 폭이다.
    let across = [-60., -40., -20., -8., 0., 8., 20., 40., 60.];
    let mut table = vec![];
    let mut rows = vec![];
    for (key, dir) in ["K1", "K1S", "K1D", "KcS", "Ke", "K4"].into_iter().flat_map(|key| [(key, 1.), (key, -1.)]) {
        let (_, ground) = land(key, dir);
        let (mut worst, mut apart) = ((0f64, 0.), (0f64, 0.));
        for d in (0..).map(|i| a + f64::from(i) * 5.).take_while(|d| *d < z) {
            let p = express.frame(d);
            let rail = ground.siding_level(p.x, p.z).unwrap_or(p.y);
            for q in [-1.4, -0.75, 0., 0.75, 1.4] {
                let (x, z) = (p.x - p.dz * q, p.z + p.dx * q);
                let level = ground.surface.ground(x, z);
                if !ground.surface.open(x, z) && level - rail > worst.0 {
                    worst = (level - rail, p.z);
                }
                let off = (level - own.surface.ground(x, z)).abs();
                if off > apart.0 {
                    apart = (off, p.z);
                }
            }
        }
        if dir > 0. {
            for d in (0..).map(|i| a + f64::from(i) * 40.).take_while(|d| *d < z) {
                let p = express.frame(d);
                let row = across.map(|q| {
                    let (x, z) = (p.x - p.dz * q, p.z + p.dx * q);
                    // 굴과 구멍으로 뚫린 자리는 견주지 않는다.
                    let seen = !ground.surface.open(x, z) && !own.surface.open(x, z);
                    if seen { format!("{:+.1}", ground.surface.ground(x, z) - own.surface.ground(x, z)) } else { "-".into() }
                });
                table.push(format!("{key} | {:.0} | {}", p.z, row.join(" | ")));
            }
        }
        let _ = writeln!(std::io::stderr(), "{key} {dir}: 레일 위로 {:.2} m(z {:.0}), 급행 장면의 땅과 {:.2} m 다름(z {:.0})", worst.0, worst.1, apart.0, apart.1);
        if worst.0 > 0. {
            rows.push(format!("{key} {dir}: {:.2} m, z {:.0}", worst.0, worst.1));
        }
    }
    let _ = writeln!(std::io::stderr(), "급행 장면의 땅보다 높은 만큼(m). 장면 | z | 옆으로 {across:?}\n{}", table.join("\n"));
    assert!(rows.is_empty(), "{rows:#?}");
}

/// 오류동 구내 온수 쪽에서 상행 급행(K1002)의 오른쪽에 전주가 걸렸다.
/// 양방향 장면에서 네 선로를 모두 훑고, 상행 두 선로 사이의 지지도 확인한다.
#[test]
fn the_oryu_portal_clears_both_express_and_local_roads() {
    use seoul_port::scene::oryu_yard::oryu_limits;
    use seoul_port::scene::way::far_siding_at;
    use seoul_port::seoul::network::departure;

    let last = db().route("K1").stops.len() - 1;
    for dir in [1., -1.] {
        let (plan, tracks) = departure(&db(), "K1", if dir > 0. { 0 } else { last }, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        let ride = Ride::new(&c);
        let end = oryu_limits(&c)[1];
        let start = end - dir * 2. * SECTION;
        let (lo, hi) = (start.min(end), start.max(end));
        let axes = |d: f64| [0., siding_at(&c, d), far_siding_at(&c, d), gap_at(&c, d)];
        let parts = [Mat::CEMENT, Mat::BASE, mat("kr-mast-plates")];
        let mut seen = [false; 3];
        let mut rails = [false; 4];
        for i in (lo / SECTION).floor() as i64..(hi / SECTION).ceil() as i64 {
            let a = i as f64 * SECTION;
            let z = a + SECTION;
            let built = Stretch::new(&track_section(&c, &ride.kit, a, z).model, &c, a, z);
            // 기둥을 빼서 통과하지 않도록 상행 완행과 급행 사이에서 세 부품을 찾는다.
            for piece in &built.pieces {
                let Some(k) = parts.iter().position(|m| *m == piece.material) else { continue };
                if seen[k] {
                    continue;
                }
                for [d, x, y] in piece.at {
                    if (lo..hi).contains(&d) && (LOW..HIGH).contains(&y) {
                        let [own, near, far, other] = axes(d);
                        seen[k] |= if dir > 0. { far < x && x < other } else { own < x && x < near };
                    }
                }
            }
            for j in 0..(SECTION / SLAB) as usize {
                let from = a + j as f64 * SLAB;
                let to = from + SLAB;
                if to <= lo || from >= hi {
                    continue;
                }
                let d = (from + to) / 2.;
                let drawn = ride.roads(&built, d);
                let (p, q, half) = (axes(from), axes(to), ride.half(d));
                for (k, x) in axes(d).into_iter().enumerate() {
                    rails[k] |= drawn.iter().any(|r| (r[0] - x).abs() < 0.05 && r[1].abs() < CANT);
                    let width = half + ride.wider(d, x);
                    let hit = ride.sweep(&built, from, width, [p[k], 0.], [q[k], 0.]);
                    assert!(hit.is_empty(), "오류동 {dir:+} {d:.1} m 선로 {x:.2} m {hit:.2?}");
                }
            }
        }
        assert!(rails.into_iter().all(|r| r), "오류동 {dir:+} 본선 레일 {rails:?}");
        assert!(seen.into_iter().all(|p| p), "오류동 {dir:+} 상행 문형 기초·받침·표찰 {seen:?}");
    }
}

/// 기본 상행에서 옆에 보이는 급행선을 평일 K1002로 직접 달린다. 온수와 오류동은 모두 통과한다.
#[test]
fn k1002_clears_the_oryu_portal_on_its_own_road() {
    use seoul_port::seoul::map::l1::trunk_pair;
    use seoul_port::seoul::network::departure;
    use seoul_port::seoul::service::{Booking, read_runs, runs_file};

    let db = db();
    let day = 0.;
    let file = seoul_port::seoul::city::read(&format!("data/{}", runs_file("K1", day))).unwrap();
    let runs = read_runs(&file, "K1").unwrap();
    let run = runs.iter().find(|r| r.key == "K1" && r.number == "K1002" && r.type_ == "급행" && r.dir == -1.).unwrap();
    let stops = &db.route("K1").stops;
    let first = run.calls[0].station as usize;
    let last = run.calls.last().unwrap().station as usize;
    assert_eq!((stops[first].name.as_str(), stops[last].name.as_str()), ("부천", "용산"));
    let passes = run.calls.windows(2).find(|w| stops[w[0].station as usize].name == "온수" && stops[w[1].station as usize].name == "오류동").unwrap();
    assert!(passes.iter().all(|call| call.arr == 0. && call.dep > 0.));
    let booking = Booking { run: run.clone(), day, at: 0, runs: runs.clone() };
    let (plan, tracks) = departure(&db, "K1", first, run.dir, Some(&booking), None);
    let c = Arc::new(Course::new(&plan.line, run.dir, &tracks));
    let booked = c.track.service.as_ref().and_then(|s| s.booking.as_ref()).unwrap();
    assert_eq!(booked.run.number, "K1002");
    let at = |i: usize| c.stations.iter().find(|s| s.track.i as usize == i).unwrap().d;
    let center = at(passes[0].station as usize) + 1513.;
    let (lo, hi) = (center - SECTION, center + SECTION);
    assert!(at(first) < lo && hi < at(passes[1].station as usize) && hi < at(last));
    let wanted: Vec<bool> = (0..(c.length / SECTION).ceil() as usize).map(|i| {
        let a = i as f64 * SECTION;
        a < hi && a + SECTION > lo
    }).collect();
    let i = (center / SECTION).floor() as usize;
    assert!(wanted[i]);
    let _land = land_of(&c);
    let mut ride = Ride::new(&c);
    let gaps = ride.own_road(&wanted, [lo, hi]);
    assert!(gaps.is_empty(), "K1002 온수~오류동 레일 끊김 {gaps:?}");
    assert_eq!(ride.own_hit, 0., "K1002 온수~오류동 자기 선로 침범");

    // 급행의 제 축은 두 레일의 가운데다. 문제가 된 문형의 기초와 받침,
    // 표찰은 상행 완행과 제 축 사이에 남아 있어야 한다.
    let a = i as f64 * SECTION;
    let built = Stretch::new(&track_section(&c, &ride.kit, a, a + SECTION).model, &c, a, a + SECTION);
    assert!(ride.roads(&built, center).iter().any(|r| r[0].abs() < 0.05 && r[1].abs() < CANT));
    let [_, [local, _]] = trunk_pair(&c, center);
    assert!(local < 0., "K1002 상행 완행의 위치 {local}");
    for part in [Mat::CEMENT, Mat::BASE, mat("kr-mast-plates")] {
        let visible = built.pieces.iter().filter(|p| p.material == part).any(|p| {
            p.at.iter().any(|&[d, x, y]| (d - center).abs() <= SLAB && (LOW..HIGH).contains(&y) && local < x && x < 0.)
        });
        assert!(visible, "K1002 온수 +1513 m 상행 문형 {part:?}");
    }
}

// 다른 높이로 넘어가는 선로를 제 선로와 잇지 않는지 본다. 구로와 가산디지털단지 사이에서는 고가 선로가
// 광명셔틀과 비스듬히 엇갈린다. 둘을 이으면 제 선로의 침목이 앞을 막은 것으로 나온다. 어디서 건너는지는
// 선형에 따라 달라지므로 찾아서 본다. 셔틀의 하행은 경부 본선 위를 10~14도로 건너므로, 제 선로에 직각으로
// 자른 단면에서는 그 두 레일 사이가 궤간보다 2~5 cm 넓다. `roads`는 5 cm까지만 한 선로로 보므로
// 여기서는 24도로 건너는 선로까지 센다.
// 구로 남쪽의 갈림은 선로마다 구로에서 제 길이로 잰 거리로 토막에 나뉜다. 경부 본선은 셔틀 밑에 닿기까지 85 m쯤 짧아서
// 셔틀이 그 위를 건너는 토막이 아니라 앞의 토막에 들어 있다. 앱은 앞뒤를 함께 보이므로 여기서도 함께 본다.
#[test]
fn a_road_overhead_is_not_taken_for_the_road() {
    let (c, _) = land("K1G", 1.);
    let mut ride = Ride::new(&c);
    let at = c.stations.iter().find(|s| s.stop.name == "구로").unwrap().d;
    let mut crossed = vec![];
    for i in (at / SECTION).floor() as i64..((at + 2000.) / SECTION).ceil() as i64 {
        let a = i as f64 * SECTION;
        let drawn = |k: i32| {
            let u = a + f64::from(k) * SECTION;
            Stretch::new(&track_section(&c, &ride.kit, u, u + SECTION).model, &c, a, a + SECTION)
        };
        let track = drawn(0).with(drawn(-2)).with(drawn(-1)).with(drawn(1)).with(drawn(2));
        let slanting = |d: f64| {
            let rails = track.rails(d);
            let mate = |(i, l): (usize, &[f64; 2])| {
                let r = rails[i + 1..].iter().find(|r| (-0.05..0.15).contains(&(r[0] - l[0] - ride.gauge)) && (r[1] - l[1]).abs() < 2. * CANT)?;
                Some([(l[0] + r[0]) / 2., (l[1] + r[1]) / 2.])
            };
            rails.iter().enumerate().filter_map(mate).collect::<Vec<_>>()
        };
        let apart = |d: f64| slanting(d).into_iter().filter(|r| r[1].abs() > LEVEL).min_by(|a, b| a[0].abs().total_cmp(&b[0].abs()));
        let places = || (0..30).map(|i| a + f64::from(i) * SLAB + 0.02).filter_map(|d| Some((d, apart(d)?)));
        if let Some((d, r)) = places().min_by(|a, b| a.1[0].abs().total_cmp(&b.1[0].abs())) {
            println!("구로 {:+.0} m: 다른 높이의 선로가 옆 {:.1} m, 위아래 {:.1} m", d - at, r[0], r[1]);
        }
        let over = places().find(|p| p.1[0].abs() < 1.).map(|p| p.0);
        let Some(d) = over else { continue };
        println!("구로 {:+.0} m에서 다른 높이의 선로와 엇갈림", d - at);
        ride.out = Found::default();
        ride.hits(&track, &track, a, a + SECTION);
        crossed.push((d - at, ride.out.hit));
    }
    assert!(!crossed.is_empty(), "광명셔틀의 위나 밑을 지나는 선로가 없음");
    assert!(crossed.iter().all(|c| c.1 == 0.), "{crossed:?}");
}

/// 비어 있어야 통과하는 계통. 선로를 한 지도로 옮긴 계통은 여기에 더한다.
/// 나머지는 재어 적기만 한다.
/// 다만 열차가 달리는 제 선로에 OWN보다 깊이 들어온 것은 모든 계통에서 실패다.
const OWN: f64 = 0.3;
/// 유치선에 세워 둔 화차의 재질.
const WAGON: Mat = mat("props-matte");
/// 이미 알고 있는 끊긴 레일과 빈 노반의 길이. 이보다 늘면 모든 계통에서 실패다.
/// 고친 만큼 줄여 적는다.
const KNOWN: &[(&str, f64, f64, f64)] = &[
    // 계통, 방향, gap, bare
    ("K1", 1., 6., 0.),
    ("K1", -1., 7., 0.),
];
/// 회기와 상봉의 승강장 끝이 옆 선로에 조금 들어온 자리. 허용 0.3 m 안이라 봐준다.
/// 계통, 방향, 앞서 지난 역, 역에서 어디부터 어디까지, 깊이
type Tight = (&'static str, f64, &'static str, [f64; 2], f64);
const TIGHT: &[Tight] = &[
    ("Kf", 1., "청량리", [1213., 1279.], 0.23),
    ("Kf", 1., "중랑", [846., 874.], 0.1),
    ("Kf", -1., "상봉", [13., 41.], 0.1),
    ("Kf", -1., "회기", [49., 115.], 0.24),
];
const HELD: &[&str] = &[
    "K1G", "K2", "K2D", "K2S", "K3", "K4", "K5", "K5M", "K6", "K8", "K9", "K9X", "Ka", "Kb", "KcD", "KcN", "Kd", "Ke", "Kf", "Kg", "Kh", "Ki", "Kk", "Km",
    "Ko", "KoS",
];

/// 구간만 잴 때 역의 앞뒤로 보는 길이.
const AROUND: f64 = 1500.;
/// 그 역들의 앞뒤 `AROUND`에 드는 토막들. 겹치면 하나로 잇는다.
fn sections_around(c: &Course, names: &[&str]) -> Vec<[usize; 2]> {
    let count = (c.length / SECTION).ceil() as usize;
    let mut out: Vec<[usize; 2]> = vec![];
    for st in c.stations.iter().filter(|st| names.contains(&&*st.stop.name)) {
        let (first, past) = (((st.d - AROUND) / SECTION).floor().max(0.) as usize, (((st.d + AROUND) / SECTION).ceil() as usize).min(count));
        match out.last_mut() {
            Some(last) if first <= last[1] => last[1] = last[1].max(past),
            _ => out.push([first, past]),
        }
    }
    out
}

/// 두 방향의 선로와 역을 끝까지 잰다. `AROUND`가 있으면 재지 않고 실패한다. 구간만 재고 전 구간의 이름으로 통과하면 안 된다.
fn measure(key: &str) {
    assert!(std::env::var_os("AROUND").is_none(), "AROUND는 clearance::around::places에서만 쓴다. 이 시험은 전 구간을 잰다");
    measure_at(key, None);
}
/// `names`가 있으면 그 역들의 둘레만 잰다. 출력의 계통 이름에 구간만이라고 적는다. 한도는 전 구간과 같다.
fn measure_at(key: &str, names: Option<&[&str]>) {
    let (mut failed, mut blocked) = (vec![], vec![]);
    for dir in [1., -1.] {
        let (c, ground) = land(key, dir);
        let mut ride = Ride::new(&c);
        ride.land = Some(ground);
        let label = if names.is_some() { format!("[구간만] {key}") } else { key.to_string() };
        let mut parts = vec![[0, (c.length / SECTION).ceil() as usize]];
        if let Some(names) = names {
            let missing: Vec<_> = names.iter().filter(|name| !c.stations.iter().any(|st| &*st.stop.name == **name)).collect();
            assert!(!names.is_empty() && missing.is_empty(), "{key}에 없는 역 {missing:?}");
            parts = sections_around(&c, names);
            let ends = |[first, past]: &[usize; 2]| [*first as f64 * SECTION, c.length.min(*past as f64 * SECTION)];
            let long: f64 = parts.iter().map(ends).map(|[a, z]| z - a).sum();
            let row = format!(
                "[구간만] {key} {dir}: {} 앞뒤 {AROUND:.0} m, 전 구간 {:.1} km 가운데 {:.1} km만 잼. 다리의 틈(span)은 보지 않음. 전 구간의 통과가 아님",
                names.join(", "),
                c.length / 1000.,
                long / 1000.
            );
            println!("{row}");
            let _ = writeln!(std::io::stderr(), "{row}");
        }
        for [first, past] in parts {
            ride.track([first, past]);
            ride.stations([first as f64 * SECTION, past as f64 * SECTION]);
        }
        let known_as = key;
        let key = &*label;
        println!("{key} {dir} {:.2?}", ride.out);
        // 묶음이 끝나기 전에도 볼 수 있게, 시험이 붙잡아 두는 출력과 따로 바로 적는다.
        let runs: Vec<String> = ride.runs.0.iter().filter(|r| r.kind.contains("hit") || r.kind.contains("gap") || r.kind == "bare").map(|r| {
            format!("\n  {} {} {:+.0} m, 크기 {:.2}", r.kind, c.before(r.from).stop.name, r.from - c.before(r.from).d, r.size)
        }).collect();
        let _ = writeln!(std::io::stderr(), "{key} {dir}: own hit {:.2} m, own gap {:.1} m, {:.2?}{}", ride.own_hit, ride.own_gap, ride.out, runs.concat());
        println!("{key} {dir} own road: hit {:.2} m, {:.1} m without a rail", ride.own_hit, ride.own_gap);
        if !ride.paths.is_empty() {
            println!("{key} {dir} intercity trains: hit {:.2} m, {:.0} m without rails", ride.guest_hit, ride.stray);
        }
        ride.runs.list(key, &c, SLAB);
        if ride.own_hit > OWN {
            blocked.push(format!("{key} {dir}: {:.2} m on its own road", ride.own_hit));
        }
        let known = KNOWN.iter().find(|k| k.0 == known_as && k.1 == dir).map_or((0., 0.), |k| (k.2, k.3));
        for (what, found, known) in [("rail", ride.out.gap, known.0), ("bed", ride.out.bare, known.1)] {
            if found > known + 0.6 {
                blocked.push(format!("{key} {dir}: {found:.1} m without {what}, {known:.1} m known"));
            }
        }
        if ride.out != Found::default() {
            failed.push(format!("{key} {dir}: {:.2?}", ride.out));
        }
    }
    assert!(blocked.is_empty(), "{blocked:#?}");
    assert!(failed.is_empty() || !HELD.contains(&key), "{failed:#?}");
}

/// 고친 역의 둘레만 재는 시험. 이름으로 부르는 것과, `PLACES`와 `AROUND`로 계통과 역을 정하는 `places`가 있다.
/// 여기의 통과는 그 역들의 앞뒤 1.5 km뿐이고, 전 구간은 `line`이 잰다.
mod around {
    use super::{lines, measure_at};
    #[test]
    fn places() {
        let Ok(names) = std::env::var("AROUND") else {
            println!("AROUND가 없어 아무 데도 재지 않음");
            return;
        };
        let names: Vec<&str> = names.split(',').map(str::trim).filter(|name| !name.is_empty()).collect();
        let keys = lines(&[]);
        assert!(!keys.is_empty(), "PLACES에 계통을 적어야 한다");
        for key in keys {
            measure_at(&key, Some(&names));
        }
    }
    #[test]
    fn cheonan_and_dujeong() {
        measure_at("K1S", Some(&["두정", "천안"]));
    }
    #[test]
    fn asan() {
        measure_at("K1S", Some(&["아산"]));
    }
    /// 배치를 옮긴 대피선이 승강장 밖에서 최대 0.43 m 움직인 세 역.
    #[test]
    fn baebang_to_sinchang() {
        measure_at("K1S", Some(&["배방", "온양온천", "신창"]));
    }
    #[test]
    fn hanyang_and_oido() {
        // 4호선과 수인분당선이 옆 선로를 그리다 끝내는 두 역. 난간이 서로의 선로를 가로지르지 않는다.
        measure_at("K4", Some(&["한대앞", "오이도"]));
    }
    #[test]
    fn hanyang_and_oido_of_suin() {
        measure_at("Kd", Some(&["한대앞", "오이도"]));
    }
    #[test]
    fn geumjeong() {
        measure_at("K1S", Some(&["금정"]));
    }
    #[test]
    fn dobongsan() {
        measure_at("K1S", Some(&["도봉산"]));
    }
    #[test]
    fn gasan() {
        measure_at("K1S", Some(&["가산디지털단지"]));
    }
}

/// 계통마다 시험 하나. `clearance::line::Kc`처럼 골라서 돌린다.
macro_rules! each_line {
    ($($key:ident)*) => {
        #[allow(non_snake_case)]
        mod line {
            $(#[test]
            fn $key() {
                super::measure(stringify!($key));
            })*
        }
        /// 기본 열차가 아닌 열차들의 제 선로.
        #[allow(non_snake_case)]
        mod kinds {
            $(#[test]
            fn $key() {
                super::measure_kinds(stringify!($key));
            })*
        }
        const MEASURED: &[&str] = &[$(stringify!($key)),*];
    };
}
each_line! {
    Kc KcS KcN KcD K1 K1S K1D K1G K2 K2S K2D K3 K4 K5 K5M K6 K7 K8 K9 K9X
    Ka Kb Kd Ke Kf KfG Kg Kh Ki Kj KjD Kk Kl Km Kn Ko KoS Kp
}

#[test]
fn every_line_is_measured() {
    let mut all: Vec<&str> = FILES.net.iter().map(|l| &*l.code).collect();
    let mut measured = MEASURED.to_vec();
    all.sort_unstable();
    measured.sort_unstable();
    assert_eq!(all, measured);
    assert!(HELD.iter().all(|key| MEASURED.contains(key)));
}

/// 이미 잰 열차의 길. 같은 쪽으로 같은 자리를 달리면 다시 재지 않는다.
#[derive(Default)]
struct Ways(HashMap<(i64, i64), Vec<[f64; 5]>>);
impl Ways {
    fn cell(x: f64, z: f64) -> (i64, i64) {
        ((x / 2.).floor() as i64, (z / 2.).floor() as i64)
    }
    fn add(&mut self, c: &Course, a: f64, z: f64) {
        for d in (0..).map(|i| a + f64::from(i)).take_while(|d| *d <= z) {
            let p = c.frame(d);
            self.0.entry(Self::cell(p.x, p.z)).or_default().push([p.x, p.y, p.z, p.dx, p.dz]);
        }
    }
    fn holds(&self, c: &Course, d: f64) -> bool {
        let p = c.frame(d);
        let (i, j) = Self::cell(p.x, p.z);
        let near = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).filter_map(|k| self.0.get(&k)).flatten();
        near.into_iter().any(|[x, y, z, dx, dz]| {
            let (u, v) = (p.x - x, p.z - z);
            (u * dx + v * dz).abs() < 0.6 && (v * dx - u * dz).abs() < 0.03 && (p.y - y).abs() < 0.05 && p.dx * dx + p.dz * dz > 0.
        })
    }
}
/// 분기기의 결선부에서 레일 한쪽이 비는 길이보다 길면 끊긴 것이다. 추정.
const FROG: f64 = 4.;
/// 평일의 K630은 병점의 대피선에서 급행을 먼저 보낸다. 선로 토막만 읽으면 거기서 두 레일이 통째로 비고, 측선까지 읽으면 이어진다. 온
/// 노선을 재는 `kinds`는 한 시간이 넘게 걸려, 대피선의 북쪽 끝만 본다.
#[test]
fn k630_has_its_rails_on_the_refuge_at_byeongjeom() {
    use seoul_port::seoul::network::departure;
    use seoul_port::seoul::service::{Booking, read_runs, runs_file};
    let db = db();
    let file = seoul_port::seoul::city::read(&format!("data/{}", runs_file("K1S", 0.))).unwrap();
    let runs = read_runs(&file, "K1S").unwrap();
    let run = runs.iter().find(|r| r.key == "K1S" && r.number == "K630" && r.dir == -1.).unwrap();
    let booking = Booking { run: run.clone(), day: 0., at: 0, runs: runs.clone() };
    let (plan, tracks) = departure(&db, "K1S", run.calls[0].station as usize, run.dir, Some(&booking), None);
    let c = Arc::new(Course::new(&plan.line, run.dir, &tracks));
    let at = c.stations.iter().find(|s| s.stop.name == "병점").unwrap().d;
    let [lo, hi] = [at + 300., at + 540.];
    let wanted: Vec<bool> = (0..(c.length / SECTION).ceil() as usize).map(|i| {
        let a = i as f64 * SECTION;
        a < hi && a + SECTION > lo
    }).collect();
    // 이음은 땅이 있어야 그려지므로 두 번 다 땅을 먼저 짓는다.
    let ground = land_of(&c);
    let mut ride = Ride::new(&c);
    let longest = |gaps: &[[f64; 2]]| gaps.iter().map(|g| g[0]).fold(0., f64::max);
    let bare = ride.own_road(&wanted, [lo, hi]);
    assert!(longest(&bare) > 100., "선로 토막에 대피선의 레일이 있음 {bare:?}");
    ride.land = Some(ground);
    let missing = ride.own_road(&wanted, [lo, hi]);
    assert!(longest(&missing) <= FROG, "{missing:?}");
}
/// `measure`는 계통마다 기본 열차 하나만 재고, 구내에서는 끊긴 레일을 세지 않는다. 종별, 떠나고 끝나는 역, 지나는 역과
/// 기다리는 역에 따라 다른 선로를 달리는 열차가 있으므로, 시각표에서 그런 열차를 하나씩 골라 아직 재지 않은 자리마다
/// 밑에 레일이 있고 지나는 자리가 비었는지 본다.
fn measure_kinds(key: &str) {
    use seoul_port::seoul::network::departure;
    use seoul_port::seoul::service::{Booking, corridor, local, read_runs, runs_file};
    let mut ways = Ways::default();
    let mut bad = vec![];
    let mut look = |name: &str, c: Course, by_measure: bool, called: Option<[f64; 2]>| {
        let c = Arc::new(c);
        let mut ride = Ride::new(&c);
        if ride.special {
            return;
        }
        let [a, z] = called.map_or(ride.reach, |[a, z]| [ride.reach[0].max(a - c.half_train), ride.reach[1].min(z + c.half_train)]);
        let fresh = |i: usize| {
            let from = i as f64 * SECTION;
            let mut at = (0..12).map(|j| from + f64::from(j) * 5. + 2.5).filter(|d| *d > a && *d < z);
            at.any(|d| !(by_measure && !ride.junction(d)) && !ways.holds(&c, d))
        };
        let wanted: Vec<bool> = (0..(c.length / SECTION).ceil() as usize).map(fresh).collect();
        ways.add(&c, a, z);
        let count = wanted.iter().filter(|w| **w).count();
        if count == 0 {
            return;
        }
        ride.land = Some(land_of(&c));
        let missing = ride.own_road(&wanted, [a, z]);
        let _ = writeln!(std::io::stderr(), "{key} {name}: {count}토막, 들어온 깊이 {:.2} m, 레일 없는 자리 {}곳", ride.own_hit, missing.len());
        if ride.own_hit > OWN {
            ride.runs.list(name, &c, SLAB);
            bad.push(format!("{key} {name}: 제 선로에 {:.2} m 들어옴", ride.own_hit));
        }
        for [long, at] in missing {
            let s = c.nearest(at);
            let row = format!("{key} {name}: {} {:+.0} m까지 {long:.1} m에 레일이 없음", s.stop.name, at - s.d);
            let _ = writeln!(std::io::stderr(), "  {row}");
            if long > FROG {
                bad.push(row);
            }
        }
    };
    let last = FILES.net.iter().find(|l| l.code == key).unwrap().stops.len() - 1;
    for dir in [1., -1.] {
        let start = if dir > 0. || key == "K2" { 0 } else { last };
        let (plan, tracks) = departure(&db(), key, start, dir, None, None);
        look(&format!("{dir} 기본"), Course::new(&plan.line, dir, &tracks), true, None);
    }
    let mut seen = HashSet::new();
    for day in [0., 1.] {
        let Ok(file) = seoul_port::seoul::city::read(&format!("data/{}", runs_file(key, day))) else {
            println!("{key}: 시각표 없음");
            continue;
        };
        let runs = read_runs(&file, key).unwrap();
        for run in runs.iter().filter(|r| r.key == corridor(key) && !(key == "K9X" && local(r)) && r.calls.len() > 1) {
            let ends = [&run.calls[0], &run.calls[run.calls.len() - 1]].map(|c| c.station as i64);
            let inner = &run.calls[1..run.calls.len() - 1];
            let passed: Vec<i64> = inner.iter().filter(|c| c.arr == 0.).map(|c| c.station as i64).collect();
            let waits = |c: &&seoul_port::seoul::service::Call| c.pass_at.is_some_and(|t| t != 0.) || c.arr > 0. && c.dep - c.arr >= 120.;
            let waits: Vec<i64> = inner.iter().filter(waits).map(|c| c.station as i64).collect();
            if !seen.insert((run.dir > 0., run.type_.clone(), ends, passed, waits)) {
                continue;
            }
            let shift = i64::from(key == "K9X");
            let Ok(index) = usize::try_from(ends[0] - shift) else { continue };
            let booking = Booking { run: run.clone(), day, at: 0, runs: runs.clone() };
            let (plan, tracks) = departure(&db(), key, index, run.dir, Some(&booking), None);
            let c = Course::new(&plan.line, run.dir, &tracks);
            // 순환선은 어디서나 돈다. 그 밖에서는 첫 역과 끝 역 사이만 달린다.
            let at = |i: i64| c.stations.iter().find(|s| s.track.i as i64 == i - shift).map(|s| s.d);
            let called = if key == "K2" { None } else { at(ends[0]).zip(at(ends[1])).map(|(p, q)| [p.min(q), p.max(q)]) };
            look(&format!("{} {} {}", run.dir, run.type_, run.number), c, false, called);
        }
    }
    println!("{key}: 다른 운행 {}가지", seen.len());
    assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
}

// 일부러 넣은 상자를 직선과 가장 굽은 자리에서 잡는지 본다. 한 뼘 밖의 상자는 놓아둔다.
#[test]
fn a_box_in_the_way_is_found() {
    use seoul_port::geom::{BoxGeometry, v3};
    let (c, _) = land("K4", 1.);
    let mut ride = Ride::new(&c);
    let far = |d: &f64| c.stations.iter().all(|s| (s.d - d).abs() > s.half + 90.) && !ride.junction(*d);
    let places: Vec<f64> = (1..(c.length / SECTION) as usize - 1).map(|i| i as f64 * SECTION + 31.).filter(far).collect();
    let bend = |d: &&f64| c.curvature(**d).abs();
    let straight = *places.iter().min_by(|a, b| bend(a).total_cmp(&bend(b))).unwrap();
    let bent = *places.iter().max_by(|a, b| bend(a).total_cmp(&bend(b))).unwrap();
    assert!(bend(&&bent) > 1. / 1000.);
    for d in [straight, bent] {
        let (a, z) = (d - 31., d + 29.);
        let track = Stretch::new(&track_section(&c, &ride.kit, a, z).model, &c, a, z);
        assert!(track.rails(d).len() >= 2);
        let (p, sign, half) = (c.frame(d), c.layout_sign(d), ride.half(d));
        println!("아래 한두 줄은 시험이 일부러 놓은 상자다.");
        let mut look = |x: f64, y: f64| {
            let at = v3(p.x - p.dz * x * sign, p.y + y, p.z + p.dx * x * sign);
            let mut model = Model::default();
            let node = model.node(0, *Matrix4::new().make_translation(at.x, at.y, at.z));
            model.push(Draw { node, ..Draw::new(BoxGeometry(&[0.2, 0.2, 0.2]), mat("wall")) });
            ride.out = Found::default();
            ride.hits(&track, &Stretch::new(&model, &c, a, z), a, z);
            ride.out.hit
        };
        // The road beside may be on either side: a box inside the train driven counts at any rate.
        let hit = look(half - 0.3, 2.);
        assert!((0.3..0.56).contains(&hit), "{d}: {hit}");
        assert_eq!(look(0., HIGH + 0.5), 0., "{d}");
        assert_eq!(look(0., 0.), 0., "{d}");
        let side = if gap_at(&c, d) > 0. { -1. } else { 1. };
        assert_eq!(look(side * (half + 0.25), 2.), 0., "{d}");
        // Also where the rails of the road are missing altogether.
        let nothing = Stretch::new(&Model::default(), &c, a, z);
        let mut model = Model::default();
        let node = model.node(0, *Matrix4::new().make_translation(p.x, p.y + 2., p.z));
        model.push(Draw { node, ..Draw::new(BoxGeometry(&[0.2, 0.2, 0.2]), mat("wall")) });
        ride.own_hit = 0.;
        ride.hits(&nothing, &Stretch::new(&model, &c, a, z), a, z);
        assert!(ride.own_hit > 1., "{d}: {}", ride.own_hit);
    }
}

/// 한대앞의 상록수 쪽에서 4호선의 네 선로 노반이 끝난 뒤에도, 같은 높이로 나란한 수인분당선의 두 선로와 4호선 사이가 비지 않는다.
/// 옆 선로 밑이 뚫려 자갈만 떠 보였다. 다리가 시작하기 전까지, 한 단면을 0.5 m마다 본다.
#[test]
fn the_suin_line_keeps_its_bed_beside_line_4() {
    let kit = Surfaces::open();
    kit.set("Seoul foliage", seoul_port::material::Material::standard());
    let mut bare = vec![];
    for dir in [1., -1.] {
        let (c, _ground) = land("K4", dir);
        let st = c.stations.iter().find(|s| s.stop.code == "449").unwrap().d;
        let mut seen = 0;
        // 사이가 뚫린 채로 끝나지 않는지, 노반이 바뀌는 269 m의 바로 뒤부터 본다.
        for t in [269.5, 275., 290., 310., 330.] {
            let d = st - c.dir * t;
            let (a, z) = (d - 4., d + 4.);
            let track = Stretch::new(&track_section(&c, &kit, a, z).model, &c, a, z);
            let theirs: Vec<f64> = other_roads(&c).filter(|(i, [p, q])| line_code(&c, *i) == Some("Kd") && (*p..=*q).contains(&d)).map(|(i, _)| axis(&c, i, d)).collect();
            let (lo, hi) = (theirs.iter().copied().fold(f64::INFINITY, f64::min), theirs.iter().copied().fold(f64::NEG_INFINITY, f64::max));
            assert!(lo < -5. && hi > gap_at(&c, d) + 5., "{t} m: 수인분당선의 두 선로가 옆에 없음 {theirs:?}");
            let cuts = track.across(d, |_| true);
            let mut x = lo - 2.;
            while x <= hi + 2. {
                seen += 1;
                // 레일에서 1 m 안에 위를 보는 면이 있는가. 벽의 옆면은 너비가 없어 세지 않는다.
                let held = cuts.iter().any(|[p, q]| q[0] - p[0] > 0.05 && p[0] <= x && x <= q[0] && [p, q].iter().all(|e| (-1. ..0.1).contains(&e[1])));
                if !held {
                    bare.push(format!("{dir:+} {t} m: 옆 {x:+.1} m"));
                }
                x += 0.5;
            }
        }
        println!("K4 {dir:+}: {seen}곳을 봄, 빈 곳은 지금까지 {}", bare.len());
    }
    assert!(bare.is_empty(), "{}곳이 빔\n{}", bare.len(), bare.join("\n"));
}

/// 노반의 가장자리가 한 자리에서 튀는 데마다 앞뒤를 지어, 난간과 옹벽이 이어지는 선로를 가로지르지 않는지 본다. 한대앞에서는 옆 선로가
/// 끝나는 자리의 여유와 난간을 재는 자리의 여유가 같아, 4호선의 난간이 수인분당선의 두 선로를 가로질렀다.
/// 시멘트와 쇠만 보고, 양쪽 4 m 안에서 같은 자리와 높이로 이어지는 선로만 본다. 벽돌이나 방음벽은 `line`이 본다.
#[test]
fn no_railing_crosses_a_road_where_the_edge_steps_aside() {
    /// 이보다 크게 튀는 가장자리만 본다. 선로 하나가 드나들면 3 m가 넘는다.
    const STEP: f64 = 1.2;
    const ROOM: f64 = 4.;
    let every: Vec<String> = FILES.net.iter().map(|l| l.code.to_string()).collect();
    let usual: Vec<&str> = every.iter().map(String::as_str).collect();
    let (mut failed, mut seen) = (vec![], 0);
    for key in lines(&usual) {
        let kit = Surfaces::open();
        kit.set("Seoul foliage", seoul_port::material::Material::standard());
        let mut steps = 0;
        for dir in [1., -1.] {
            let (c, _ground) = land(&key, dir);
            let mut places: Vec<f64> = vec![];
            for side in [-1., 1.] {
                let edge = |d: f64| outer_axis(&c, d, side);
                for i in 0..c.length.floor() as usize {
                    let (mut a, mut z) = (i as f64, i as f64 + 1.);
                    if (edge(a) - edge(z)).abs() < STEP {
                        continue;
                    }
                    // 더 많이 바뀌는 반쪽을 따라간다. 완만하게 벌어지는 데서는 차이가 사라진다.
                    while z - a > 1e-7 {
                        let m = (a + z) / 2.;
                        if (edge(a) - edge(m)).abs() > (edge(m) - edge(z)).abs() { z = m } else { a = m }
                    }
                    if (edge(a) - edge(z)).abs() > STEP && places.iter().all(|d| (d - a).abs() > 0.5) {
                        places.push(a);
                    }
                }
            }
            for at in places {
                steps += 1;
                let (a, z) = ((at - ROOM).max(0.), (at + ROOM).min(c.length));
                let track = Stretch::new(&track_section(&c, &kit, a, z).model, &c, a, z);
                let roads = |d: f64| -> Vec<[f64; 2]> {
                    let rails = track.rails(d);
                    let pairs = rails.iter().enumerate().flat_map(|(i, l)| rails[i + 1..].iter().map(move |r| (l, r)));
                    pairs.filter(|(l, r)| (1.4..1.6).contains(&(r[0] - l[0])) && (r[1] - l[1]).abs() < 2. * CANT).map(|(l, r)| [(l[0] + r[0]) / 2., (l[1] + r[1]) / 2.]).collect()
                };
                let (before, after) = (roads(a + 0.3), roads(z - 0.3));
                let same = |p: &[f64; 2], q: &[f64; 2]| (p[0] - q[0]).abs() < 0.8 && (p[1] - q[1]).abs() < LEVEL;
                for p in before.iter().filter(|p| after.iter().any(|q| same(p, q))) {
                    let across = track.pieces.iter().filter(|t| t.material == Mat::CEMENT || t.material == Mat::STEEL).filter(|t| {
                        let [d, x, y] = [0, 1, 2].map(|k| extent(&t.at, k));
                        d.1 > at - 3. && d.0 < at + 3. && x.0 < p[0] - 0.3 && x.1 > p[0] + 0.3 && y.1 > p[1] + LOW && y.0 < p[1] + HIGH
                    });
                    let (mut count, mut high) = (0, [f64::INFINITY, f64::NEG_INFINITY]);
                    for t in across {
                        let y = extent(&t.at, 2);
                        (count, high) = (count + 1, [high[0].min(y.0 - p[1]), high[1].max(y.1 - p[1])]);
                    }
                    if count > 0 {
                        let (st, q) = (c.nearest(at), c.frame(at));
                        let own = if p[0].abs() < 0.8 { " 달리는 선로" } else { "" };
                        failed.push(format!("{key} {dir:+}: {} {:+.1} m [{:.0}, {:.0}] 옆 {:+.2} m의 선로{own}, 면 {count}개, 레일에서 {:.2}~{:.2} m", st.stop.name, (at - st.d) * c.dir, q.x, q.z, p[0], high[0], high[1]));
                    }
                }
            }
        }
        seen += steps;
        println!("{key}: 가장자리가 튀는 자리 {steps}곳");
    }
    assert!(seen > 0 || std::env::var_os("PLACES").is_some(), "본 자리가 없음");
    assert!(failed.is_empty(), "{}곳\n{}", failed.len(), failed.join("\n"));
}

//! `src/scene/seoul-roads.ts`.
use super::base_crossing;
use super::blue_span::{blue_girders, blue_span};
use super::bore_room;
use super::bus_routes::{nearby_bus_stops, BusStop};
use super::bus_shelter::{bus_berth, shelter, Berth};
use super::campus::{campus_surface, campus_verge};
use super::geometry::{random, Batch};
use super::gyeongwon_road::{banpo_ramp, banpo_ramp_edges, Bearing};
use super::han_crossings::{dongho_pier, far_bridge_deck};
use super::median_stop::{self, Halt};
use super::oksu_bank::in_gallery;
use super::oksu_park::{oksu_pier, oksu_ramps};
use super::road_features::{road_features, Control};
pub use super::road_grade::han_overpass;
use super::road_grade::{Clear, Grade, RoadGrade};
use super::rail_ground::project;
use super::road_bank::{self, Banks, Brink};
use super::road_corner::{self, corners, footway, miter, seokgye_walk, walk_past, walk_run, Corner};
use super::road_elbow::{elbows, grounded, held};
use super::road_signs::{junction_sign, road_destination};
use super::road_meet::{rest, Meets, Meeting, LINE_WIDTH, ZEBRA};
use super::road_network::{Cell, Road, RoadId, RoadNetwork};
use super::road_piers::{pier, stands};
use super::road_rail::{rail_crossing, stop_for_trains};
use super::road_walk::{MEDIAN, parted};
use super::road_traffic::{lanes, LaneGate, RoadSpan, Rule, TrafficLane};
use super::seoul_facades::tree;
use super::seoul_land::Land;
use super::street_finish::{street_lamp, street_materials, LampSite, StreetSigns, Streets, ASPHALT, MARKING, PAINTED, SIDEWALK};
use super::street_signals::{SignalSite, fixtures, signal_layout};
pub use super::street_trees::street_tree_base;
use super::street_trees::{street_trees, Floor, Verge};
use super::siding_crossing::Rails;
use super::stations::hall_stands::plain_halls;
use super::stair_pit;
use super::underpass;
use super::subway_entrances::{at_entrance, before_entrance, entrances_near};
use super::street_walkers::{street_walkers, Side, Walker};
use super::teal_overpass::{teal_girders, teal_span};
use super::ttukseom::{ttukseom_barrier, ttukseom_ramp_pier};
use super::way::gap_at;
use crate::course::Course;
use crate::geom::*;
use crate::js::{self, PI};
use crate::material::{Mat, Surfaces};
use crate::model::Model;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, LazyLock};

/// 선로 중심에서 길의 난간까지 비워 둘 거리(m). 차체의 반 너비 1.6 m에 흔들림과 곡선의 몫을 더한 추정이다.
const TRAIN_ROOM: f64 = 1.95;
/// 같은 높이로 옆을 지나는 자기 노선의 선로 중심까지 옆으로 잰 거리.
fn rail_room(c: &Course, p: &Vector3) -> Option<f64> {
    let d = project(c, p.x, p.z)?;
    let f = c.frame(d);
    if js::abs(p.y - f.y) > 2.5 {
        return None;
    }
    let q = f.flat((p.z - f.z) * f.dx - (p.x - f.x) * f.dz) * c.layout_sign(d);
    Some(js::min(js::abs(q), js::abs(q - gap_at(c, d))))
}
/// Kept apart from the box of `Batch`, so draws fall into the same groups as
/// on the web.
static UNIT: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
/// A box whose foot spreads, for the edge of a village road.
static VERGE: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let spread = BoxGeometry(&[]).map(|p| {
        if p.y < 0. {
            p.x *= 1.65;
        }
    });
    Arc::new(spread.compute_vertex_normals().bound())
});
/// The parts of a railing that leave the way to a subway exit open.
fn gaps(from: f64, to: f64, barred: impl Fn(f64) -> bool) -> Vec<(f64, f64)> {
    let n = js::max(1., js::ceil((to - from) / 0.3));
    let at = |i: f64| from + (to - from) * i / n;
    let mut out = vec![];
    let mut start = None;
    for i in js::range_to(0., n) {
        match (barred(at(i)), start) {
            (false, None) => start = Some(at(i)),
            (true, Some(lo)) => {
                out.push((lo, at(i - 1.)));
                start = None;
            }
            _ => {}
        }
    }
    out.extend(start.map(|lo| (lo, to)));
    out.retain(|(lo, hi)| hi > lo);
    out
}
fn outline(points: &[[f64; 2]], s: f64) -> Vec<Vector2> {
    points.iter().map(|[x, y]| v2(x * s, y * s)).collect()
}
fn arrow(points: &[[f64; 2]]) -> Arc<Geometry> {
    let shape = Shape::from_points(&outline(points, 1.));
    Arc::new(ShapeGeometry(&shape, 12).rotate_x(-PI / 2.).rotate_y(PI).bound())
}
// 도로교통법 시행규칙 별표 6의 537과 538: 길이 5 m. 휘는 부분은 그림을 보고 어림했다.
static STRAIGHT: LazyLock<Arc<Geometry>> =
    LazyLock::new(|| arrow(&[[-0.075, -2.5], [0.075, -2.5], [0.075, 0.3], [0.3, 0.3], [0., 2.5], [-0.3, 0.3], [-0.075, 0.3]]));
static TURN: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    arrow(&[
        [-0.075, -2.5],
        [0.075, -2.5],
        [0.075, 0.3],
        [0.15, 0.72],
        [0.32, 1.],
        [0.55, 1.1],
        [0.55, 0.3],
        [1.15, 1.4],
        [0.55, 2.5],
        [0.55, 1.7],
        [0.2, 1.55],
        [0., 1.2],
        [-0.075, 0.7],
    ])
});
/// 직진 화살표의 축에서 갈라지는 회전.
static BRANCH: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    arrow(&[[0., -1.6], [0.075, -1.2], [0.25, -0.95], [0.5, -0.9], [0.5, -1.5], [1.1, -0.6], [0.5, 0.3], [0.5, -0.3], [0.2, -0.4], [0., -0.8]])
});
static DIAMOND: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let path = [[0., -2.5], [-0.72, 0.], [0., 2.5], [0.72, 0.]];
    let mut shape = Shape::from_points(&outline(&path, 1.));
    shape.holes.push(Shape::from_points(&outline(&path, 0.68)));
    Arc::new(ShapeGeometry(&shape, 12).rotate_x(-PI / 2.).bound())
});

/// The bus stops of the roads of one cell. A stop can sit on the other side
/// of a 250 m cell boundary from the road midpoint, so every neighbouring
/// segment is compared before a stop chooses its road.
pub fn road_stops(roads: &RoadNetwork, cell: Cell) -> HashMap<RoadId, Vec<Berth>> {
    let mut found: HashMap<RoadId, Vec<Berth>> = HashMap::new();
    let mut matches: HashMap<*const BusStop, Option<Berth>> = HashMap::new();
    for id in roads.corrected(cell) {
        let &Road { x, z, u, v, width, bridge, freeway, .. } = &roads[id];
        if width < 6. || bridge || freeway {
            continue;
        }
        let radius = js::hypot(&[(u - x) * 0.5, (v - z) * 0.5, width * 0.5 + 7. + roads[id].drawn_in()]);
        for stop in nearby_bus_stops((x + u) * 0.5, (z + v) * 0.5, radius) {
            let berth = matches.entry(stop).or_insert_with(|| {
                let tiles = |v: f64| ((v - 50.) / 250.).floor() as i32..=((v + 50.) / 250.).floor() as i32;
                let near: Vec<RoadId> =
                    tiles(stop.x).flat_map(|i| tiles(stop.z).map(move |j| (i, j))).flat_map(|c| roads.corrected(c)).collect();
                bus_berth(stop, near.iter().map(|id| (*id, &roads[*id])))
            });
            let Some(berth) = berth.as_ref().filter(|b| b.road == id) else { continue };
            let list = found.entry(id).or_default();
            let taken = |r: &Berth| r.sign == berth.sign && js::abs(r.t - berth.t) < (r.span + berth.span) * 0.5 + 2.;
            if !list.iter().any(taken) {
                list.push(berth.clone());
            }
        }
    }
    found.retain(|_, list| !list.is_empty());
    found
}

/// What building a street tile reads. Tiles can be built side by side.
#[derive(Clone)]
pub struct StreetSource {
    pub course: Arc<Course>,
    pub kit: Arc<Surfaces>,
    pub land: Arc<dyn Land>,
    pub clearance: Arc<Clear>,
    pub grade: Arc<RoadGrade>,
}
/// The streets of one 250 m cell.
pub struct RoadTile {
    pub pavement: Model,
    pub street: Model,
    pub traffic: Vec<Arc<TrafficLane>>,
    pub walkers: Vec<Walker>,
    /// Keeps the labels of this tile on the shared sheet.
    pub signs: StreetSigns,
}
impl RoadTile {
    /// `grove` is the batch of the cell that takes trees and verges.
    /// `streets` names the tiles already present, this one included.
    pub fn new(source: &StreetSource, grove: &Batch, cell: Cell, streets: &Streets) -> Self {
        let StreetSource { course, kit, land, clearance, grade } = source;
        street_materials(kit);
        let roads = &*grade.roads;
        let stops = road_stops(roads, cell);
        let mut tile = Builder {
            land: &**land,
            floor: &**clearance,
            grade,
            streets,
            grove,
            pavement: Batch::new(course, kit, "Asphalt"),
            street: Batch::new(course, kit, "Street fixtures"),
            signs: StreetSigns::new(kit),
            traffic: vec![],
            walkers: vec![],
            placed: HashSet::new(),
            meets: Meets::new(grade, cell),
            corners: HashMap::new(),
            banks: Banks::default(),
            verges: Batch::new(course, kit, "Verges over bores"),
            crusts: Batch::new(course, kit, "Asphalt over bores"),
            halts: median_stop::halts(roads, cell),
        };
        let mut walls = underpass::Walls::default();
        // 지하차도의 지붕 옆에 흙 비탈을 놓을 수 없는 자리. 보도 옆의 비탈과 같다.
        let taken = |x: f64, z: f64| {
            let (y, roof) = (land.ground(x, z), clearance(x, z, 0., 0., 0.));
            let rails = y < roof && y + 1.3 > roof - TRAINS;
            rails || streets.contains(x, z, 0.1) || land.on_track(x, z, 1., 1., 0.) || land.water(x, z) || at_entrance(x, z, 0.05) || road_bank::stood(x, z)
        };
        for id in roads.corrected(cell) {
            // 지하차도로 내려가는 길의 둥근 모퉁이.
            let [right, left] = match tile.meets.find(id).filter(|i| grade.trenches.contains_key(&id) && tile.meets.ways[*i as usize].main) {
                Some(way) => tile.rounded(way),
                None => Default::default(),
            };
            walls.add(grade, id, &|x, z| land.ground(x, z), &taken, &mut tile.banks, &[left, right]);
            tile.segment(id, stops.get(&id).map_or(&[], Vec::as_slice));
        }
        std::mem::take(&mut tile.banks).place(&tile.street);
        walls.place(&tile.street);
        // 지붕이 얇은 굴에서는 그 위를 지나는 길의 두께가 천장 밑으로 나온다. 어귀인지는 이어지는 토막을 보고 아므로 칸을 넉넉히 넘어 찾는다.
        let (mut verges, mut crusts) = (tile.verges.finish(), tile.crusts.finish());
        if !verges.draws.is_empty() || !crusts.draws.is_empty() {
            let [x, z] = [cell.0, cell.1].map(|i| (f64::from(i) + 0.5) * 250.);
            let bores = land.bores_about(x, z, 600.);
            let (soffits, fronts, lips) = (underpass::soffits(&bores), underpass::fronts(&bores), underpass::lips(grade, &bores));
            bore_room::clear(&mut crusts, &soffits.iter().chain(&lips).collect::<Vec<_>>());
            bore_room::clear(&mut verges, &soffits.iter().chain(&fronts).collect::<Vec<_>>());
            tile.pavement.append(verges);
            tile.pavement.append(crusts);
        }
        oksu_ramps(&tile.pavement, &**land, cell.0, cell.1);
        base_crossing::base_crossing(&tile.pavement, &tile.street, grade, cell);
        let flat = |batch: Batch| {
            let mut model = batch.finish();
            // 지하차도의 지붕은 그 밑의 길에 그늘을 드리운다.
            model.draws.iter_mut().for_each(|d| d.cast_shadow &= d.material == stair_pit::STONE);
            model
        };
        Self {
            pavement: flat(tile.pavement),
            street: flat(tile.street),
            traffic: tile.traffic.into_iter().map(Arc::new).collect(),
            walkers: tile.walkers,
            signs: tile.signs,
        }
    }
}
struct Builder<'a> {
    land: &'a dyn Land,
    floor: &'a Floor<'a>,
    grade: &'a RoadGrade,
    streets: &'a Streets,
    grove: &'a Batch,
    pavement: Batch,
    street: Batch,
    signs: StreetSigns,
    traffic: Vec<TrafficLane>,
    walkers: Vec<Walker>,
    /// Sites of the signals built so far.
    placed: HashSet<[i64; 5]>,
    /// 이 칸과 둘레의 도로가 만나는 곳.
    meets: Meets,
    corners: HashMap<u32, Rc<Vec<Corner>>>,
    banks: Banks,
    /// 지하차도 가까이를 지나는 골목의 흙과 길의 포장. 굴에 드는 데를 잘라 `pavement`에 넣는다.
    verges: Batch,
    crusts: Batch,
    /// 이 칸에 닿는 중앙 정류장.
    halts: Vec<Halt>,
}
/// 고가 밑에서도 보도 옆에 비탈을 놓는 곳: 2호선 건대입구 동쪽 네거리의 가운데(x, z)와 반지름.
///
/// 고가 밑의 길에는 비탈을 놓지 않아, 2번 출구 앞에서 보도의 옆면이 드러난 단으로 보였다. 사진에서는 보도와
/// 계단 앞이 한 바닥이다. 다른 고가 역은 보지 않아 이 네거리에만 놓는다. 반지름은 추정이다.
const KONKUK_CROSSROADS: ([f64; 2], f64) = ([8189.5, 2894.6], 45.);
fn banked(c: &Course, x: f64, z: f64) -> bool {
    let ([u, v], reach) = KONKUK_CROSSROADS;
    !crate::material::WEB_LOOK && c.line.code == "K2" && js::hypot(&[x - u, z - v]) < reach
}
/// `Clearance`의 지붕에서 레일까지.
pub(super) const TRAINS: f64 = 6.7;
/// 눕힌 끝을 이웃의 도로면보다 이만큼 낮게 놓아 두 면이 다투지 않게 한다.
const LAID: f64 = 0.004;
/// From the top of a narrow road down to the grass at its edge. More than this
/// shows the side of the blacktop as a dark band. The web has 0.17, which the
/// comparisons with it keep.
const VERGE_DROP: f64 = if cfg!(test) { 0.17 } else { 0.04 };
impl Builder<'_> {
    /// 이 토막이 맡은 모서리.
    fn own_corners(&mut self, way: u32) -> Rc<Vec<Corner>> {
        let Self { meets, corners: known, .. } = self;
        known.entry(way).or_insert_with(|| Rc::new(corners(meets, way, meets.around(way)))).clone()
    }
    /// 둥근 모퉁이가 대신하는 연석의 구간: 오른쪽과 왼쪽.
    fn rounded(&mut self, way: u32) -> [Vec<[f64; 2]>; 2] {
        let near: Vec<u32> = self.meets.around(way).chain([way]).collect();
        let found: Vec<Corner> = near.into_iter().flat_map(|i| self.own_corners(i).to_vec()).collect();
        road_corner::rounded(&self.meets.ways[way as usize], found.iter())
    }
    fn segment(&mut self, id: RoadId, stops: &[Berth]) {
        let way = self.meets.find(id).filter(|i| self.meets.ways[*i as usize].main);
        let meeting = way.map_or_else(Meeting::default, |i| self.meets.meeting(i));
        let rounded = way.map_or_else(Default::default, |i| self.rounded(i));
        if let Some(way) = way {
            for c in self.own_corners(way).iter() {
                let wells: Vec<_> = entrances_near(c.at[0], c.at[1]).filter_map(|e| Some(stair_pit::outline(e, self.land.dug_to(e)?))).collect();
                road_corner::place(&self.pavement, &self.street, c, &wells);
                // 곧은 보도처럼 고가 밑에는 비탈을 놓지 않는다. 비탈이 없으면 둥근 보도의 옆면이 어두운 띠로 드러난다.
                if self.grade.drawn(id).roof == f64::NEG_INFINITY || banked(&self.grade.course, c.at[0], c.at[1]) {
                    let (land, streets, grade) = (self.land, self.streets, self.grade);
                    let taken = |x: f64, z: f64| {
                        let (y, roof) = (land.ground(x, z), (grade.clearance)(x, z, 0., 0., 0.));
                        let rails = y < roof && y + 1.3 > roof - TRAINS;
                        rails || streets.contains(x, z, 0.1) || land.on_track(x, z, 1., 1., 0.) || land.water(x, z) || at_entrance(x, z, 0.05) || road_bank::stood(x, z)
                    };
                    road_corner::bank(&mut self.banks, c, &|x, z| land.ground(x, z), &taken);
                }
            }
        }
        // 이웃 길로 꺾이는 두 끝의 바깥 모퉁이.
        let (land, streets, grade) = (self.land, self.streets, self.grade);
        let level = |x: f64, z: f64| land.ground(x, z);
        let joints = way.map_or([None, None], |way| elbows(grade, &self.meets, way, &|id| grounded(grade, id, &level, &|x, z| land.water(x, z))));
        for e in joints.iter().flatten().filter(|e| e.own) {
            e.place(&self.pavement, &self.street, &level);
            // 곧은 보도처럼 고가 밑에는 비탈을 놓지 않는다.
            if grade.drawn(id).roof == f64::NEG_INFINITY || banked(&grade.course, e.at[0], e.at[1]) {
                let taken = |x: f64, z: f64| {
                    let (y, roof) = (land.ground(x, z), (grade.clearance)(x, z, 0., 0., 0.));
                    let rails = y < roof && y + 1.3 > roof - TRAINS;
                    rails || streets.contains(x, z, 0.1) || land.on_track(x, z, 1., 1., 0.) || land.water(x, z) || at_entrance(x, z, 0.05) || road_bank::stood(x, z)
                };
                e.bank(&mut self.banks, &level, &taken);
            }
        }
        // 신호 기둥이 피할 둥근 모퉁이.
        let bends: Vec<Corner> = match way.filter(|_| !meeting.stops.is_empty()) {
            Some(w) => {
                let near: Vec<u32> = self.meets.around(w).chain([w]).collect();
                near.into_iter().flat_map(|i| self.own_corners(i).to_vec()).collect()
            }
            None => vec![],
        };
        let Self { land, floor, grade, streets, grove, pavement, street, signs, traffic, walkers, placed, meets, banks, verges, crusts, halts, .. } = self;
        let (land, floor, grade, grove) = (*land, *floor, *grade, *grove);
        let course = &*grade.course;
        let row = &grade.roads[id];
        // See scripts/seoul/roads.py. `lift` holds optional approach/deck
        // lifts in decimetres. Turns are signed centiradians.
        let &Road { x, z, u, v, width, bridge, forward, back, freeway, salt, chain, begin, end, divided, .. } = row;
        let length = row.length();
        if length < 1. {
            return;
        }
        let (dx, dz, cx, cz) = ((u - x) / length, (v - z) / length, (x + u) * 0.5, (z + v) * 0.5);
        if row.is_campus() {
            campus_surface(pavement, row, land, floor);
            campus_verge(grove, street, walkers, row, land, floor);
            return;
        }
        let profile = grade.drawn(id);
        let Grade { a, b, upper, overpass, roof } = profile;
        let (h, yaw) = ((a + b) * 0.5, js::atan2(dx, dz));
        if !bridge && !freeway && h < 6.3 && land.water(cx, cz) {
            return;
        }
        // Check both ends. A steep span can cross the train clearance even
        // when its midpoint is above the portal or under the viaduct.
        let railway = rail_crossing(course, row);
        if profile.blocked() {
            // The crossing lays its own pavement. Cars wait there for trains.
            if let Some(site) = railway.filter(|_| row.chained) {
                let [a, b] = site.level;
                let (entry, exit, offset) = (begin * 0.01, end * 0.01, chain * 0.1);
                let mut over = lanes(&RoadSpan { x, z, dx, dz, length, a, b, width, forward, back, freeway, salt, offset, entry, exit });
                stop_for_trains(&mut over, &site);
                traffic.extend(over);
            }
            return;
        }
        let open = roof == f64::NEG_INFINITY;
        let banked = open || banked(course, cx, cz);
        let (entry, exit) = (begin * 0.01, end * 0.01);
        let left = v3(dz, 0., -dx);
        let dir = *v3(u - x, b - a, v - z).normalize();
        let vertical = *Vector3::default().cross_vectors(dir, left);
        let rot = *Quaternion::default().set_from_rotation_matrix(*Matrix4::new().make_basis(left, vertical, dir));
        let at = |t: f64, q: f64, y: f64| v3(x + dx * t - dz * q, a + t / length * (b - a) + y, z + dz * t + dx * q);
        let stretch = js::hypot(&[1., (b - a) / length]);
        let strip_in = |batch: &Batch, material: Mat, q: f64, y: f64, w: f64, d: f64, col: u32, lo: f64, hi: f64| {
            if hi - lo < 0.03 {
                return;
            }
            let p = *at((lo + hi) * 0.5, q, 0.).add_scaled_vector(vertical, y);
            let m = *Matrix4::new().compose(p, rot, v3(w, d, (hi - lo) * stretch));
            batch.add(&UNIT, material, &m, col);
        };
        let strip = |q: f64, y: f64, w: f64, d: f64, col: u32, lo: f64, hi: f64| strip_in(street, Mat::BASE, q, y, w, d, col, lo, hi);
        // Small access roads do not carry turn angles. Extend their asphalt
        // across the outside of a bend and sink both ends into the hillside.
        let narrow = !row.is_street() && !bridge;
        let overlap = if narrow {
            js::min(0.9, length * 0.35)
        } else {
            let turn = js::max(js::abs(js::tan(entry / 2.)), js::abs(js::tan(exit / 2.)));
            0.21 + js::min(width * if overpass { 0.4 } else { 0.22 }, width * 0.5 * turn)
        };
        let ground = land.ground(cx, cz);
        // High approaches need a slab and supports. Continuing a solid
        // embankment through the rail cut would block the space below.
        // Over a railway in the open as well, but not over a buried tunnel.
        let raised = bridge || h - ground > if narrow { 6. } else { 3.25 } || !open && h > roof && roof > ground;
        // Trees, lamps and signals stand on a street with a subway under it as
        // long as the soil above the station box holds their footings.
        let planted = open || !raised && roof <= js::min(a, b) - 1.5;
        let trench = grade.trenches.contains_key(&id);
        let boxed = in_gallery(row) || trench;
        let shoulder = narrow && !raised && open && !trench;
        let base = if boxed {
            0.1
        } else if raised {
            0.7
        } else if shoulder {
            0.21
        } else {
            js::max(0.7, h - ground + 0.9)
        };
        // 굴로 내려가는 길은 제 자리가 굴이라 자르지 않는다.
        let over = !boxed && !bridge && !land.bores_about(cx, cz, length * 0.5 + width + 6.).is_empty();
        let (verge, crust) = if over { (&*verges, &*crusts) } else { (&*pavement, &*pavement) };
        if shoulder {
            // Give the blacktop a thin edge over sloped earth where coarse
            // elevation cells leave daylight underneath a village road.
            let depth = [h - ground + 0.9, a - land.ground(x, z) + 0.4, b - land.ground(u, v) + 0.4].into_iter().fold(0.7, js::max);
            let p = *at(length / 2., 0., 0.).add_scaled_vector(vertical, -depth * 0.5 - VERGE_DROP);
            let size = v3(width + 0.34, depth, js::hypot(&[length, b - a]) + overlap * 2.);
            verge.add(&VERGE, Mat::BASE, Matrix4::new().compose(p, rot, size), 0x59634e);
        }
        let deck = if bridge { 0xe2e6e8 } else { 0xe6e6e5 };
        // 이웃과 겹치는 끝을 비탈 그대로 뻗으면 고갯마루나 건널목에서 이웃의 도로면 위로 턱이 솟는다.
        // 그런 끝은 이웃의 높이로 눕힌다.
        let mut laps = [-overlap, length + overlap];
        // 굴의 어귀에서 꺾이는 길은 바깥 모서리가 쐐기로 빈다. 지도에 그 꺾임이 없어 `overlap`에도 들어 있지 않다.
        for (i, turn) in underpass::turns(grade, id).into_iter().enumerate() {
            let lap = js::max(overlap, 0.21 + js::min(width * 0.22, width * 0.5 * turn));
            laps[i] = if i == 0 { -lap } else { length + lap };
        }
        for (i, node) in [0., length].into_iter().enumerate() {
            let (near, tip) = (at(node, 0., 0.), at(laps[i], 0., 0.));
            let under = way.filter(|_| !raised && !boxed).and_then(|w| meets.beside(w, [tip.x, tip.z], near.y));
            // 건널목에서는 겹친 끝을 이웃의 도로면 밑으로 숨긴다. 레일의 머리가 포장 위로 4 cm만 나와 있어, 뻗은 끝이
            // 조금만 솟아도 레일을 덮는다(문산의 통일로).
            let hidden = if railway.is_some() { 0.05 } else { 0. };
            let Some(y) = under.map(|y| y - hidden).filter(|y| tip.y - y > 0.012) else { continue };
            laps[i] = node;
            let ends = [v3(near.x, near.y - LAID, near.z), v3(tip.x, y - LAID, tip.z)];
            let along = *ends[1].clone().sub(ends[0]).normalize();
            let up = *Vector3::default().cross_vectors(along, if i == 1 { left } else { v3(-left.x, 0., -left.z) });
            let across = *Vector3::default().cross_vectors(up, along);
            let turn = *Quaternion::default().set_from_rotation_matrix(*Matrix4::new().make_basis(across, up, along));
            let middle = *v3((ends[0].x + ends[1].x) / 2., (ends[0].y + ends[1].y) / 2., (ends[0].z + ends[1].z) / 2.).add_scaled_vector(up, -base * 0.5);
            let size = v3(width, base, js::hypot(&[tip.x - near.x, y - near.y, tip.z - near.z]));
            crust.add(&UNIT, ASPHALT, Matrix4::new().compose(middle, turn, size), deck);
        }
        strip_in(crust, ASPHALT, 0., -base * 0.5, width, base, deck, laps[0], laps[1]);
        // Earth or another road below a ramp leaves no room for beams and piers.
        let ramp = banpo_ramp(row);
        let filled = ramp.is_some_and(|kind| kind != Bearing::Piers);
        banpo_ramp_edges(pavement, row, [a, b], &|x, z| land.ground(x, z));
        let control = road_features(street, row, a, b);
        let teal = teal_span(row);
        if teal {
            teal_girders(pavement, row, a, b, overlap, &strip, land, floor);
        }
        if blue_span(row) {
            blue_girders(width, [-overlap, length + overlap], &strip);
        }
        if raised
            && !boxed
            && !teal
            && !ttukseom_ramp_pier(pavement, row, land, Some(h))
            && !overpass
            && length > 12.
            && (!upper || !(3900. ..=4780.).contains(&cz))
            && !far_bridge_deck(row, course)
            && !oksu_pier(pavement, row, a, b, land)
        {
            // 동호대교 어귀는 자리를 따로 정해 두었다.
            let set = dongho_pier(row, length);
            let places = if set == Some(length * 0.5) { stands(row, grade, yaw) } else { set.into_iter().collect() };
            for d in places.into_iter().filter(|_| open) {
                let top = at(d, 0., 0.);
                let foot = js::min(top.y, land.ground(top.x, top.z));
                if top.y > foot + 0.79 {
                    pier(pavement, top, foot, width, yaw);
                }
            }
        }
        if overpass && !filled {
            // Jangje-ro at Gyeyang has pale concrete girders, the others steel.
            let (web, flange) = if course.line.code.starts_with("Ke") { (0xb0a795, 0xb9b0a0) } else { (0x4f615b, 0x627770) };
            for q in [-width * 0.35, 0., width * 0.35] {
                strip(q, -1.11, 0.47, 0.91, web, -overlap, length + overlap);
                strip(q, -1.57, 0.77, 0.12, flange, -overlap, length + overlap);
            }
            // Place the cap on the nearest free part of this span. A long
            // diagonal span can cross several of the six running lines.
            for t in [0.5, 0.18, 0.82] {
                let p = at(t * length, 0., 0.);
                // At Eungbong the centre of this span sits over the river cycleway.
                if salt == 4642. && x > 5109. && x < 5110. && z > 1741. && z < 1742. && t == 0.5 {
                    continue;
                }
                // Leave the rail fan clear, including the conventional lines
                // beyond the player's own clearance envelope.
                if p.x > -6460. && p.x < -6225. && p.z > 5640. && p.z < 5690. && course.line.code.starts_with("K1") {
                    continue;
                }
                let side = grade.tracks.below(p.x, p.z, width - 0.46, 3.4, -yaw);
                if floor(p.x, p.z, width, 5., -yaw) != f64::NEG_INFINITY || side != f64::NEG_INFINITY {
                    continue;
                }
                let foot = js::min(p.y - 3., land.ground(p.x, p.z) - 1.);
                pavement.block(Mat::CEMENT, p.x, p.y - 1.95, p.z, width - 0.46, 0.74, 3.4, 0x898880, yaw);
                let tall = p.y - 2.22 - foot;
                pavement.block(Mat::CEMENT, p.x, (p.y - 2.22 + foot) / 2., p.z, width * 0.58, tall, 1.99, 0x999994, yaw);
                break;
            }
        }
        // Narrow Seobinggo ramps also need girders and supports.
        if !row.is_street() {
            return;
        }
        let first_lane = traffic.len();
        if row.chained && js::abs(a - b) < length * 0.19 && (trench || ground < h + 0.12) {
            traffic.extend(lanes(&RoadSpan {
                x,
                z,
                dx,
                dz,
                length,
                a,
                b,
                width,
                forward,
                back,
                freeway,
                salt,
                offset: chain * 0.1,
                entry,
                exit,
            }));
        }
        if let Some(lane) = median_stop::given_lane(halts, row) {
            let own = traffic.split_off(first_lane);
            traffic.extend(own.into_iter().filter(|l| l.lane != lane));
        }
        if upper {
            // Half of the 27 m box-girder deck. Both carriageways are one-way.
            // Tie the two soffits across the gap left by the lane-only map.
            strip(-1.3, -0.84, 13.5, 0.58, 0x7e8783, -overlap, length + overlap);
            for q in [-5.5, -1.3, 3.4] {
                strip(q, -1.36, 1.55, 0.8, 0x50615d, -overlap, length + overlap);
                strip(q, -1.8, 1.8, 0.1, 0x667774, -overlap, length + overlap);
            }
        }
        let n = forward + back;
        let pitch = (width - 0.62) / n;
        // Roads.py retains the measured OSM crossing nodes and turn lane tags.
        // Clip curbs at intersecting roads instead of blocking the side street.
        let &Road { stop, speed, turns, bus_lane, .. } = row;
        let on = |t: f64| (0. ..length).contains(&t);
        let from = meeting.junctions.iter().filter(|j| j.low < 0.05 && j.high > 0.).map(|j| js::min(j.high, length)).fold(0., js::max);
        let to = meeting.junctions.iter().filter(|j| j.high > length - 0.05 && j.low < length).map(|j| js::max(j.low, 0.)).fold(length, js::min);
        let to = js::max(from, to);
        let walks: Vec<f64> = meeting.stops.iter().filter_map(|s| s.walk).filter(|t| on(*t)).collect();
        let crossing_at = walks.last().copied();
        let pedestrian = crossing_at.is_some();
        let ahead: Vec<f64> = meeting.stops.iter().filter_map(|s| s.ahead).collect();
        let oncoming: Vec<f64> = meeting.stops.iter().filter_map(|s| s.oncoming).collect();
        // 화살표는 이 토막의 마지막 정지선 앞에 둔다.
        let limit = ahead.iter().filter(|t| on(**t)).fold(None, |_, t| Some(*t)).map_or(to, |t| t - LINE_WIDTH / 2. - 0.1);
        let nose = |t: f64| [t - ZEBRA - 0.3, t + ZEBRA + 0.3];
        // 교차로 안, 횡단보도, 정지선 너머에는 차선을 긋지 않는다.
        let mut inside: Vec<[f64; 2]> = meeting.junctions.iter().map(|j| [j.low, j.high]).collect();
        let mut bare = inside.clone();
        for s in &meeting.stops {
            let mut span = s.walk.map_or([f64::INFINITY, f64::NEG_INFINITY], nose);
            if let Some(t) = s.ahead {
                span[0] = js::min(span[0], t - LINE_WIDTH / 2.);
            }
            if let Some(t) = s.oncoming {
                span[1] = js::max(span[1], t + LINE_WIDTH / 2.);
            }
            let mut walk = s.walk.map(nose);
            if let Some(j) = s.junction.map(|n| meeting.junctions[n]) {
                // 횡단보도와 교차로 사이.
                let far = s.post() > j.high;
                let end = usize::from(!far);
                let edge = if far { j.high } else { j.low };
                span[end] = edge;
                if let Some(walk) = &mut walk {
                    walk[end] = edge;
                }
            }
            bare.push(span);
            inside.extend(walk);
        }
        for lane in &mut traffic[first_lane..] {
            if underpass::buried(row) {
                lane.height = underpass::headroom(row);
            }
            if bus_lane == 2. {
                lane.bus = lane.lane == forward - 1.;
                lane.reserved = lane.bus;
            }
            if speed != 0. {
                lane.speed = js::min(lane.speed, speed / 3.6);
            }
        }
        // 길가의 기둥, 난간, 가로등은 열차의 자리에 서지 않는다. 레일보다 한참 낮은 고가 밑의 길과, 지붕보다
        // 높은 길은 여기에 들지 않는다. `height`는 세우는 것의 높이다.
        let on_rails = |p: Vector3, size: f64, height: f64| {
            let roof = floor(p.x, p.z, size, size, 0.);
            p.y < roof && p.y + height > roof - TRAINS
        };
        // 신호등은 정지선이 아니라 횡단보도가 있는 토막이 맡는다.
        let sites: Vec<Option<Arc<SignalSite>>> = meeting
            .stops
            .iter()
            .map(|s| {
                let junction = s.junction.map(|n| meeting.junctions[n]);
                let t = s.post();
                // 건널목 앞의 횡단보도에는 신호등이 없다. 차는 차단기 앞에 선다(백마 건널목의 사진).
                if railway.is_some() && s.junction.is_none() {
                    return None;
                }
                if !on(t) || !planted || control == Some(Control::Uncontrolled) || junction.is_some_and(|j| !j.signal) || first_lane == traffic.len() {
                    return None;
                }
                let point = at(t, 0., 0.);
                let axis = junction.map_or(js::abs(dx) < js::abs(dz), |j| j.axis == 1);
                let control = if s.walk.is_none() { Some(Control::Junction) } else { control.filter(|c| *c == Control::Signal) };
                let mut signal = SignalSite {
                    x: point.x,
                    y: point.y,
                    z: point.z,
                    dx,
                    dz,
                    width,
                    second_axis: AtomicBool::new(axis),
                    forward,
                    back,
                    divided,
                    grade: (b - a) / length,
                    control,
                    turns,
                    posts: [None; 2],
                };
                // 기둥의 발은 연석 안쪽의 보도에 선다. 다른 길과 둥근 모퉁이의 차도, 점자 블록, 출구, 선로를 피한다.
                let free = |sign: f64, along: f64, q: f64| {
                    let p = at(t + along, q, 0.13);
                    let spot = [p.x, p.z];
                    // 마주 보는 차도와의 좁은 띠에는 세우지 않는다.
                    let strip = || {
                        let p = at(t + along, sign * (width * 0.5 + 1.6), 0.);
                        sign < 0. && back == 0. && meets.close_to([p.x, p.z], p.y, 0., way)
                    };
                    let own = if bridge || freeway { way } else { None };
                    !meets.close_to(spot, p.y, 0.24, own)
                        && !bends.iter().any(|c| (c.level[0] - p.y).abs() < 1.6 && c.covers(spot, 0.24))
                        && !meets.on_blocks(spot, p.y, 0.24)
                        && !at_entrance(p.x, p.z, 0.25)
                        && !on_rails(p, 0.5, 7.2)
                        && !land.on_track(p.x, p.z, 0.5, 0.5, 0.)
                        && !super::props::placing::taken(p.x, p.z, 0.25)
                        && !strip()
                };
                let offsets: &[f64] = if bridge || freeway { &[-0.12] } else if width >= 10. { &[0.62, 0.92] } else { &[0.62] };
                signal.stand(s.walk.is_some(), offsets, free);
                let signal = Arc::new(signal);
                fixtures(street, placed, &signal);
                Some(signal)
            })
            .collect();
        for lane in &mut traffic[first_lane..] {
            // 교차로마다 하나. 정지선이 앞 토막에 있어도 적어 둔다.
            for (n, j) in meeting.junctions.iter().enumerate() {
                let ahead_of = |sign: f64| meeting.stops.iter().zip(&sites).find(|(s, _)| s.junction == Some(n) && (s.post() < j.low) == (sign > 0.));
                let (near, far) = if lane.sign > 0. { (j.low, j.high) } else { (j.high, j.low) };
                let before = ahead_of(lane.sign);
                let line = before.and_then(|(s, _)| if lane.sign > 0. { s.ahead } else { s.oncoming });
                let beyond = ahead_of(-lane.sign).and_then(|(s, _)| s.walk);
                let rule = match (j.signal, j.axis) {
                    (true, _) => Rule::Signal,
                    (false, 0) => Rule::Major,
                    _ => Rule::Yield,
                };
                lane.gates.push(LaneGate {
                    stop: line.unwrap_or(near - lane.sign * 1.6),
                    clear: beyond.map_or(far, |t| t + lane.sign * (ZEBRA + 0.4)),
                    rule,
                    axis: j.axis,
                    junction: Some(j.id),
                    site: before.and_then(|(_, site)| site.clone()),
                });
            }
            for (s, site) in meeting.stops.iter().zip(&sites).filter(|(s, _)| s.junction.is_none()) {
                let (Some(walk), Some(line)) = (s.walk, if lane.sign > 0. { s.ahead } else { s.oncoming }) else { continue };
                // 횡단보도가 놓인 토막만 적는다. 그 앞 토막에서는 횡단보도 너머의 교차로가 보이지 않아, 교차로에 딸린
                // 횡단보도를 따로 떨어진 것으로 알고 신호등도 없는 자리에 신호를 하나 더 두었다. 옆길에서 막 나온
                // 차가 교차로 안에서 거기에 섰다(경의중앙선 옆의 고풍로와 숲속마을1로).
                if !on(walk) || control == Some(Control::Uncontrolled) || railway.is_some() {
                    continue;
                }
                let axis = usize::from(js::abs(dx) < js::abs(dz));
                lane.gates.push(LaneGate { stop: line, clear: walk + lane.sign * (ZEBRA + 0.4), rule: Rule::Signal, axis, junction: None, site: site.clone() });
            }
        }
        if !bridge && base_crossing::near(cx, cz) {
            for lane in &mut traffic[first_lane..] {
                lane.gates.extend(base_crossing::keep_clear(lane));
            }
        }
        if let Some(site) = railway {
            stop_for_trains(&mut traffic[first_lane..], &site);
        }
        const WHITE: u32 = 0xeae9df;
        const YELLOW: u32 = 0xe6ac27;
        let mark = |shape: &Arc<Geometry>, p: Vector3, turn: Quaternion, size: Vector3, color: u32| {
            street.add(shape, PAINTED, Matrix4::new().compose(p, turn, size), color);
        };
        let paint_past = |q: f64, y: f64, w: f64, color: u32, lo: f64, hi: f64| {
            if hi - lo < 0.115 {
                return;
            }
            mark(&MARKING, at((lo + hi) * 0.5, q, y), rot, v3(w, 1., (hi - lo) * stretch), color);
        };
        let paint_in = |q: f64, y: f64, w: f64, color: u32, lo: f64, hi: f64| paint_past(q, y, w, color, js::max(0., lo), js::min(length, hi));
        // 옆자리 `q`의 띠를 굽은 이음매에서 이웃 토막의 띠와 만나는 데까지 늘이거나 줄인다. 가운데서 끊긴 끝은 두고,
        // 안쪽에서 이웃과 겹치는 만큼만 자른다.
        let joined = |q: f64, lo: f64, hi: f64| {
            let (first, last) = (-miter(entry, q), length + miter(exit, q));
            (if lo <= 0. { first } else { js::max(lo, first) }, if hi >= length { last } else { js::min(hi, last) })
        };
        let span = length + width + 8.;
        let by_rails = floor(cx, cz, span, span, 0.) > f64::NEG_INFINITY;
        let by_base = !bridge && base_crossing::near(cx, cz);
        // 이 토막의 보도까지에 걸리는, 땅에서 길을 건너는 측선.
        let sidings = if raised || boxed { Rails::default() } else { Rails::beside(grade, land, row) };
        let by_spur = by_base || !sidings.is_empty();
        let over_spur = |x: f64, z: f64, edge: bool| by_base && base_crossing::over(x, z, edge) || sidings.over(x, z, edge);
        // 측선 건널목에서 끊기고 남은 이보다 짧은 연석과 띠는 놓지 않는다.
        const SCRAP: f64 = 2.5;
        // 옆자리 `q`가 그 측선에 걸리는 구간.
        let spur = |q: f64| -> Vec<[f64; 2]> {
            let over = |t: f64| {
                let p = at(t, q, 0.);
                over_spur(p.x, p.z, js::abs(q) > width * 0.5 - 0.1)
            };
            if by_spur { gaps(0., length, |t| !over(t)).into_iter().map(|(lo, hi)| [lo, hi]).collect() } else { vec![] }
        };
        // 측선에서 끊긴 띠의 끝을 포장까지 비탈로 내린다. `cut`은 끊을 자리를 잰 옆자리, `top`은 띠의 윗면이다.
        let fall = |material: Mat, cut: f64, q: f64, top: f64, size: [f64; 2], color: u32, [lo, hi]: [f64; 2]| {
            for (t, way) in [(lo, -1.), (hi, 1.)] {
                let p = at(t + way * 0.6, cut, 0.);
                if by_spur && over_spur(p.x, p.z, true) {
                    street.add(&UNIT, material, &base_crossing::fall(at(t, q, top), at(t + way * base_crossing::FALL, q, 0.), size), color);
                }
            }
        };
        // 옆자리 `q`가 선로 위에 놓이는 구간. 건널목에서는 연석과 분리대를 끊는다.
        let tracks = |q: f64| -> Vec<[f64; 2]> {
            let mut cuts: Vec<[f64; 2]> = match by_rails && !bridge {
                true => gaps(0., length, |t| !on_rails(at(t, q, 0.13), 0.4, 1.3)).into_iter().map(|(lo, hi)| [lo - 0.3, hi + 0.3]).collect(),
                false => vec![],
            };
            cuts.extend(spur(q));
            cuts
        };
        // 교차로와 횡단보도 사이에 남은 부스러기 같은 선은 긋지 않는다. 토막 전체가 짧은 곳은 앞뒤와 이어지는 선이다.
        let lasting = |run: &[f64; 2]| run[1] - run[0] > 1.5 || run[0] < 0.01 && run[1] > length - 0.01;
        // 옆자리 `q`에서 차선을 그을 수 있는 구간.
        let runs = |q: f64| {
            let mut cuts = bare.clone();
            cuts.extend(tracks(q));
            cuts.extend(way.into_iter().flat_map(|i| meets.merged(i, q)));
            let mut runs = rest(0., length, &mut cuts);
            runs.retain(lasting);
            runs
        };
        let paint = |q: f64, y: f64, w: f64, color: u32| runs(q).iter().for_each(|[lo, hi]| paint_in(q, y, w, color, *lo, *hi));
        for i in 1..n as usize {
            let i = i as f64;
            let q = (width - 0.62) * 0.5 - i * pitch;
            if i == forward {
                if width >= 10. {
                    let hatched = |run: &[f64; 2]| width >= 14. && run[1] - run[0] > 13. && ahead.iter().any(|t| (0. ..1.).contains(&(t - run[1])));
                    for run in runs(q) {
                        let gap = if hatched(&run) { 0.283 } else { 0.113 };
                        for s in [-1., 1.] {
                            paint_in(q + s * gap, 0.029, 0.132, YELLOW, run[0], run[1]);
                        }
                        if hatched(&run) {
                            let turn = *Quaternion::default().set_from_axis_angle(v3(0., 1., 0.), 0.68);
                            let skew = *rot.clone().multiply(turn);
                            let mut d = run[1] - 0.6;
                            while d > run[0] + 0.57 {
                                mark(&MARKING, at(d, q, 0.031), skew, v3(0.124, 1., 0.87), YELLOW);
                                d -= 1.24;
                            }
                        }
                    }
                } else {
                    paint(q, 0.029, 0.15, YELLOW);
                }
            } else if bus_lane != 0. && i == if bus_lane == 2. { n - 1. } else { 1. } {
                for s in [-1., 1.] {
                    paint(q + s * 0.128, 0.03, 0.138, 0x288ada);
                }
            } else if row.chained {
                let period = if freeway { 12. } else { 8. };
                // 정지선 앞 10.8 m는 실선이다.
                let mut solid: Vec<[f64; 2]> =
                    if i < forward { ahead.iter().map(|t| [t - 10.8, *t]).collect() } else { oncoming.iter().map(|t| [*t, t + 10.8]).collect() };
                for [lo, hi] in runs(q) {
                    for s in &solid {
                        paint_in(q, 0.028, 0.15, WHITE, js::max(lo, s[0]), js::min(hi, s[1]));
                    }
                    for [lo, hi] in rest(lo, hi, &mut solid) {
                        for t in js::upto(-((chain * 0.1) % period), hi, period) {
                            let (from, to) = (js::max(lo, t), js::min(hi, t + period * 0.45));
                            if to - from > 0.5 {
                                paint_in(q, 0.028, 0.134, WHITE, from, to);
                            }
                        }
                    }
                }
            }
        }
        if !raised && !boxed && !halts.is_empty() {
            let band = |key: Mat, q: f64, y: f64, w: f64, d: f64, color: u32, lo: f64, hi: f64| strip_in(street, key, q, y, w, d, color, lo, hi);
            let post = |key: &str, p: Vector3, yaw: f64, w: f64, h: f64| signs.post(street, key, p, yaw, w, h);
            median_stop::place(street, halts, row, id, &at, &band, &runs, &post, yaw);
        }
        let seed = random(x * 15471. + z * 671.);
        // 보도 옆 비탈의 끝이 닿는 땅에 열차가 다니는지.
        let rails_below = |x: f64, z: f64| on_rails(v3(x, land.ground(x, z), z), 0., 1.3);
        let signals: Vec<[f64; 2]> = sites
            .iter()
            .flatten()
            .flat_map(|c| signal_layout(c).into_iter().map(|a| [c.x + c.dx * a.s - c.dz * a.q, c.z + c.dz * a.s + c.dx * a.q]))
            .collect();
        let clear = |p: Vector3, gap: f64| {
            const POST: f64 = 5.;
            let size = gap * 2. + 1.;
            if signals.iter().any(|q| (q[0] - p.x).hypot(q[1] - p.z) < gap + 0.3) {
                return false;
            }
            !on_rails(p, gap * 2., POST) && !streets.contains(p.x, p.z, gap) && !land.on_track(p.x, p.z, size, size, 0.) && !at_entrance(p.x, p.z, gap)
                && !super::props::placing::taken(p.x, p.z, gap)
        };
        if let Some(rail) = &railway {
            super::props::placing::level_crossing(street, row, rail, footway(width), &at, &clear);
        }
        let road_name = row.name.as_deref().unwrap_or("");
        // Several OSM ways have the Korean name duplicated in name:en.
        let english = row.english.as_deref().filter(|e| *e != road_name).unwrap_or("");
        let at_crossing = pedestrian || stop > 27.;
        // 앞 교차로에서 가로지르는 길의 이름. 이름은 도로의 어느 한 토막에만 적혀 있다.
        let named = |o: Option<u32>| {
            let salt = o.map(|o| meets.ways[o as usize].salt)?;
            meets.ways.iter().filter(|w| w.salt == salt).find_map(|w| {
                let r = &grade.roads[w.id];
                r.name.as_deref().filter(|n| !n.is_empty()).map(|n| (n, r.english.as_deref().filter(|e| *e != n).unwrap_or("")))
            })
        };
        let overhead = |t: f64| {
            let n = meeting.junctions.iter().position(|j| j.signal && (8. ..45.).contains(&(j.low - t)))?;
            let sides = meets.sides(way?, n).map(|o| named(o).unwrap_or(("", "")));
            let p = at(t, 0., 0.);
            junction_sign(sides, &road_destination(named(way).map_or(road_name, |n| n.0), p.x, p.z, yaw))
        };
        let block = |p: Vector3, w: f64, h: f64, d: f64, color: u32| street.block(Mat::BASE, p.x, p.y, p.z, w, h, d, color, yaw);
        let divided = divided || back == 0. && way.is_some_and(|w| parted(meets, w));
        let look = super::props::placing::paving(at(length * 0.5, 0., 0.));
        if !sidings.is_empty() {
            let out = width * 0.5 + footway(width) + 0.1;
            sidings.lay(street, row, [a, b], laps, [if divided { -width * 0.5 } else { -out }, out]);
        }
        for sign in [1., -1.] {
            let edge = sign * width * 0.5;
            let side = footway(width);
            // 다른 길이 붙는 곳과 둥근 모퉁이에서는 연석과 보도를 끊는다.
            // 지하 출구의 계단 구멍. 보도와 점자 띠를 그 둘레로 돌린다.
            let beside = |px: f64, pz: f64| {
                let (t, q) = ((px - x) * dx + (pz - z) * dz, (pz - z) * dx - (px - x) * dz);
                [t, sign * q - width * 0.5]
            };
            let wells = stair_pit::gaps(entrances_near(cx, cz).filter_map(|e| Some(stair_pit::outline(e, land.dug_to(e)?))), beside);
            let poles = stair_pit::gaps(entrances_near(cx, cz).filter_map(stair_pit::pole), beside);
            let gone = |low: f64, high: f64| {
                let mut cuts = way.map_or_else(Vec::new, |i| meets.openings(i, sign * low, sign * high));
                cuts.extend(&rounded[usize::from(sign < 0.)]);
                cuts
            };
            let line = edge - sign * 0.32;
            let mut cuts = gone(width * 0.5 - 0.4, width * 0.5 - 0.24);
            cuts.extend(walks.iter().map(|t| nose(*t)));
            cuts.extend(tracks(line));
            for [lo, hi] in rest(0., length, &mut cuts).into_iter().filter(|run| lasting(run) && (!by_spur || run[1] - run[0] > SCRAP)) {
                let (lo, hi) = joined(line, lo, hi);
                paint_past(line, 0.027, 0.15, if bridge || freeway { WHITE } else { YELLOW }, lo, hi);
            }
            if divided && sign < 0. && !bridge && !freeway {
                let mut cuts = gone(width * 0.5 - 0.1, width * 0.5 + 0.1);
                cuts.extend(&inside);
                cuts.extend(tracks(edge));
                let least = if by_rails { 4. } else { 0. };
                for [lo, hi] in rest(0., length, &mut cuts).into_iter().filter(|run| run[1] - run[0] > least && lasting(run)) {
                    let (lo, hi) = joined(edge, lo, hi);
                    strip(edge, 0.136, 0.365, 0.34, 0x98988e, lo, hi);
                    fall(Mat::BASE, edge, edge, 0.306, [0.365, 0.34], 0x98988e, [lo, hi]);
                    if width >= 11. {
                        strip(edge, 0.51, 0.125, 0.24, 0x656e72, lo, hi);
                    }
                }
                if let Some(way) = way.filter(|_| !boxed) {
                    // 마주 보는 두 차도 사이. 무악재의 사진에서는 연석 사이에 흙을 채우고 낮은 나무를 심었다.
                    let lean = |t: f64| {
                        if t < 0.01 {
                            js::tan(entry / 2.)
                        } else if t > length - 0.01 {
                            -js::tan(exit / 2.)
                        } else {
                            0.
                        }
                    };
                    let mut cuts = gone(width * 0.5 + 0.4, width * 0.5 + 0.8);
                    cuts.extend(&inside);
                    cuts.extend(tracks(edge - 0.6));
                    let growth = random(x * 911. + z * 37.);
                    for [lo, hi] in rest(0., length, &mut cuts).into_iter().filter(lasting) {
                        let parts = js::ceil((hi - lo) / 5.);
                        let ends: Vec<_> = js::range(0., parts + 1.)
                            .map(|i| lo + (hi - lo) * i / parts)
                            .map(|t| {
                                let (gap, y) = meets.median(way, t, lean(t)).filter(|m| (0.3..MEDIAN).contains(&m.0))?;
                                let near = at(t - width * 0.5 * lean(t), edge, 0.2);
                                let far = at(t - (width * 0.5 + gap) * lean(t), edge - gap, 0.);
                                Some((near, v3(far.x, y + 0.2, far.z), gap))
                            })
                            .collect();
                        for (i, pair) in ends.windows(2).enumerate() {
                            let [Some((a, b, one)), Some((c, d, two))] = pair else { continue };
                            let middle = v3((a.x + b.x + c.x + d.x) / 4., (a.y + d.y) / 2., (a.z + b.z + c.z + d.z) / 4.);
                            let gap = js::min(*one, *two);
                            if on_rails(middle, gap, 1.3) || streets.contains(middle.x, middle.z, 0.) || land.on_track(middle.x, middle.z, gap, gap, 0.) {
                                continue;
                            }
                            // 두 차도 사이로 지하차도가 내려가면 그 위를 흙으로 덮지 않는다. 평택지제 남쪽에서 내려가는 길이 흙에 묻혔다.
                            // 땅이 비었어도 얕은 굴의 위나 굴 어귀라면 흙을 그대로 둔다.
                            let between = |[p, q, r, s]: [f64; 4], k: f64, w: f64| (p + (q - p) * k) * (1. - w) + (r + (s - r) * k) * w;
                            let sunk = |k: f64, w: f64| land.sunken(between([a.x, c.x, b.x, d.x], k, w), between([a.z, c.z, b.z, d.z], k, w));
                            if !crate::material::WEB_LOOK && [0.1, 0.5, 0.9].iter().any(|k| [0.05, 0.2, 0.35, 0.5, 0.65, 0.8, 0.95].iter().any(|w| sunk(*k, *w))) {
                                continue;
                            }
                            let soil = gap >= 1.2;
                            street.quad(Mat::CEMENT, *a, *c, *d, *b, if soil { 0x6b6246 } else { 0xa9a79e }, 2.);
                            if !soil {
                                continue;
                            }
                            let rows = if gap > 4. { 2. } else { 1. };
                            let along = (hi - lo) / parts;
                            let count = js::max(1., js::round(along / 1.7));
                            for (k, row) in js::range(0., count).flat_map(|k| js::range(0., rows).map(move |row| (k, row))) {
                                let t = lo + along * (i as f64 + (k + 0.3 + growth.next() * 0.4) / count);
                                let p = at(t, edge - gap * (row + 0.5) / rows, 0.2);
                                let size = js::min(1.9, gap / rows * 0.95) * (0.85 + growth.next() * 0.25);
                                if clear(p, 0.3) {
                                    tree(grove, p.x, p.y, p.z, 0.8 + growth.next() * 0.35, &growth, size, true);
                                }
                            }
                        }
                    }
                }
                continue;
            }
            if boxed {
                continue;
            }
            let mut cuts = gone(width * 0.5, width * 0.5 + 0.2);
            cuts.extend(tracks(edge + sign * 0.1));
            let mut kerbs = rest(0., length, &mut cuts);
            if by_spur {
                // 건널목에서 끊기고 남은 짧은 토막은 놓지 않는다. 이웃 토막의 연석과 이어지는 것을 빼면 거기에 턱이 선다.
                kerbs.retain(|[lo, hi]| hi - lo > SCRAP || !by_base && (*lo <= 0. || *hi >= length));
            }
            let broken = |d: f64, r: f64| kerbs.iter().all(|[lo, hi]| d < lo + if *lo > 0. { r } else { 0. } || d > hi - if *hi < length { r } else { 0. });
            if bridge || freeway {
                // 선로와 같은 상판을 달리는 길의 난간은 열차의 자리 밖으로 물린다(동작대교 남단). 지도에서 그런
                // 길의 너비는 차로 수로 어림한 값이라 선로 쪽으로 넘칠 수 있다.
                let clear_of_rail = |t: f64| {
                    let p = at(t, edge, 0.);
                    rail_room(course, &p).map_or(0., |room| js::max(0., TRAIN_ROOM - room))
                };
                let inside = if bridge { js::min(1.5, [0., 0.25, 0.5, 0.75, 1.].map(|t| clear_of_rail(length * t)).into_iter().fold(0., js::max)) } else { 0. };
                let line = edge - sign * (0.12 + inside);
                let barrier = |lo: f64, hi: f64| {
                    for [lo, hi] in rest(lo, hi, &mut gone(width * 0.5 - 0.26, width * 0.5 + 0.02)) {
                        strip(line, 0.38, 0.28, 0.86, 0x93948f, lo, hi);
                        strip(line, 0.87, 0.13, 0.14, 0xb8bcb8, lo, hi);
                    }
                };
                let (lo, hi) = joined(edge, 0., length);
                let (lo, hi) = (lo - 0.02, hi + 0.02);
                if course.line.code == "K7" {
                    ttukseom_barrier(row, sign, lo, hi, &barrier);
                } else {
                    barrier(lo, hi);
                }
            } else {
                let round = held(&joints, sign);
                let out_by = |turn: f64, held: bool| if held { 0. } else { walk_past(turn, sign, width, length) };
                let past = [-out_by(entry, round[0]), length + out_by(exit, round[1])];
                let mut cuts = gone(width * 0.5 + 0.1, width * 0.5 + side);
                if by_spur {
                    cuts.extend(tracks(edge + sign * side * 0.5));
                }
                let paved = rest(0., length, &mut cuts);
                let walked = paved.clone();
                // 선로와 맞닿은 길에서는 보도를 열차의 자리 밖까지만 깐다. 구간과 남는 폭.
                let whole = side + 0.1;
                let fits = |t: f64, reach: f64| !by_rails || !on_rails(at(t, edge + sign * reach, 0.13), 0.3, 1.3);
                let mut tight: Vec<([f64; 2], f64)> = vec![];
                let mut laid: Vec<[f64; 2]> = vec![];
                // 보도가 끊긴 자리에서는 차도의 옆면이 드러난다. 다른 길이 덮지 않는 곳만 묻는다.
                if !raised && banked {
                    let taken = |x: f64, z: f64| streets.contains(x, z, 0.02) || land.on_track(x, z, 1., 1., 0.) || rails_below(x, z) || land.water(x, z) || at_entrance(x, z, 0.05) || road_bank::stood(x, z);
                    let outside = Brink { at: &at, edge: edge + sign * 0.02, sign, top: 0., ground: &|x, z| land.ground(x, z), taken: &taken };
                    // 둥근 모퉁이에서는 차도 옆이 땅이 아니라 모퉁이의 아스팔트다. 거기는 두 길의 높이를 섞어 차도보다 조금
                    // 낮을 수 있어, 비탈을 놓으면 차도 가운데에 풀이 가는 줄로 솟는다.
                    let mut covered = paved.clone();
                    covered.extend(&rounded[usize::from(sign < 0.)]);
                    for [lo, hi] in rest(0., length, &mut covered) {
                        banks.add(&outside, lo, hi);
                    }
                }
                // 측선에서 끊기고 남아 이웃 토막의 보도와 이어지는 조각은 짧아도 깐다.
                let stub = |[lo, hi]: [f64; 2]| {
                    let cut = |t: f64| {
                        let p = at(t, edge + sign * side * 0.5, 0.);
                        sidings.over(p.x, p.z, true)
                    };
                    let joins = lo <= 0. && hi < length && cut(hi + 0.6) || hi >= length && lo > 0. && cut(lo - 0.6);
                    joins.then(|| [if lo <= 0. { past[0] } else { lo }, if hi >= length { past[1] } else { hi }]).filter(|[lo, hi]| hi - lo > 0.03)
                };
                let short = |run: [f64; 2]| stub(run).or_else(|| seokgye_walk([row.x, row.z, row.u, row.v], sign, run, length, past));
                for [lo, hi] in paved.into_iter().filter_map(|run| walk_run(run, length, past, round).or_else(|| short(run))) {
                    let full: Vec<[f64; 2]> = gaps(lo, hi, |t| !fits(t, whole)).into_iter().map(|(lo, hi)| [lo, hi]).collect();
                    let mut pieces: Vec<([f64; 2], f64)> = full.iter().map(|run| (*run, whole)).collect();
                    for [lo, hi] in rest(lo, hi, &mut full.clone()) {
                        let room = |reach: &f64| js::upto(lo, hi, 1.5).chain([hi]).all(|t| fits(t, *reach));
                        let reach = (1..=8).map(|i| whole - 0.3 * f64::from(i)).find(|reach| *reach < 0.4 || room(reach)).unwrap_or(0.);
                        tight.push(([lo, hi], reach));
                        // 한 사람도 서지 못하는 폭이면 깔지 않는다.
                        if reach >= 0.7 {
                            pieces.push(([lo, hi], reach));
                        }
                    }
                    for ([lo, hi], reach) in pieces {
                        for ([lo, hi], [near, far]) in stair_pit::around([lo, hi], [0.1, reach], &wells) {
                            strip_in(street, SIDEWALK, edge + sign * (near + far) * 0.5, -0.19, far - near, 0.65, look.blocks, lo, hi);
                            fall(SIDEWALK, edge + sign * side * 0.5, edge + sign * (near + far) * 0.5, 0.135, [far - near, 0.3], look.blocks, [lo, hi]);
                            laid.push([lo, hi]);
                        }
                        if !raised && banked {
                            let taken = |x: f64, z: f64| {
                                streets.contains(x, z, 0.1) || land.on_track(x, z, 1., 1., 0.) || rails_below(x, z) || land.water(x, z) || at_entrance(x, z, 0.05) || road_bank::stood(x, z)
                            };
                            let outside = Brink { at: &at, edge: edge + sign * reach, sign, top: road_bank::TOP, ground: &|x, z| land.ground(x, z), taken: &taken };
                            banks.add(&outside, lo, hi);
                            // 파인 선로 옆에는 비탈을 눕힐 자리가 없다. 보도 밑을 옹벽으로 막는다.
                            let face = edge + sign * (reach - 0.12);
                            let drop = |t: f64| {
                                let p = at(t, face, 0.);
                                p.y - land.ground(p.x, p.z)
                            };
                            let free = |t: f64| {
                                let foot = at(t, face + sign * 0.6 * js::max(0., drop(t)), 0.);
                                drop(t) < 0.4 || !rails_below(foot.x, foot.z)
                            };
                            for (lo, hi) in gaps(lo, hi, free) {
                                let deep = js::upto(lo, hi, 2.).chain([hi]).map(drop).fold(0.4, js::max) + 0.3;
                                strip_in(street, Mat::CEMENT, face, -deep * 0.5, 0.2, deep, 0xb1ada2, lo, hi);
                            }
                        }
                    }
                }
                if by_spur && !raised {
                    // 측선이 지나는 보도의 자리는 차도의 높이로 포장한다. 이촌의 사진에서는 포장이 북쪽 보도의 자리까지
                    // 이어지고, 남쪽은 나무에 가려 추정이다. 다른 측선 건널목은 사진 없이 같은 꼴로 두었다. 짧아서 놓지 않은 보도의 조각도 함께 메운다.
                    let mut cuts = gone(width * 0.5 + 0.1, width * 0.5 + side);
                    cuts.extend(&laid);
                    let over = spur(edge + sign * side * 0.5);
                    let bare = rest(0., length, &mut cuts);
                    for [lo, hi] in bare.into_iter().filter(|b| over.iter().any(|o| b[0] < o[1] && b[1] > o[0])) {
                        // 굽은 이음매의 바깥쪽이 벌어지지 않게 차도와 같이 겹친다.
                        let lap = |t: f64| if by_base { t } else if t <= 0. { laps[0] } else if t >= length { laps[1] } else { t };
                        strip_in(crust, ASPHALT, edge + sign * whole * 0.5, -base * 0.5, whole, base, deck, lap(lo), lap(hi));
                        let taken = |x: f64, z: f64| streets.contains(x, z, 0.02) || land.on_track(x, z, 1., 1., 0.) || rails_below(x, z);
                        banks.add(&Brink { at: &at, edge: edge + sign * whole, sign, top: 0., ground: &|x, z| land.ground(x, z), taken: &taken }, lo, hi);
                    }
                }
                for [lo, hi] in &kerbs {
                    let (first, last) = joined(edge + sign * 0.17, *lo, *hi);
                    let (lo, hi) = (if round[0] && *lo <= 0. { 0. } else { first }, if round[1] && *hi >= length { length } else { last });
                    strip(edge + sign * 0.075, 0.07, 0.198, 0.236, 0xc6c4bd, lo, hi);
                    fall(Mat::BASE, edge + sign * 0.1, edge + sign * 0.075, 0.188, [0.198, 0.236], 0xc6c4bd, [lo, hi]);
                }
                if raised {
                    let rail = edge + sign * side;
                    let barred = |t: f64| {
                        let p = at(t, rail, 0.);
                        broken(t.clamp(0., length), 0.) || on_rails(p, 0.2, 1.3) || !plain_halls() && at_entrance(p.x, p.z, 0.2)
                    };
                    let (first, last) = joined(rail, from, to);
                    for (lo, hi) in gaps(first, js::max(first, last), barred) {
                        strip(rail, 0.29, 0.21, 0.38, 0xa4a7a5, lo, hi);
                        for y in [0.71, 1.06] {
                            strip(rail, y, 0.085, 0.073, 0x797f80, lo, hi);
                        }
                    }
                    for t in js::upto(js::max(first, from) + 0.25, js::min(last, to), 2.4) {
                        if !barred(t) {
                            block(at(t, rail, 0.72), 0.096, 0.79, 0.1, 0x747c81);
                        }
                    }
                }
                if side > 2. && to - from > 3. {
                    let mut cuts = gone(width * 0.5 + 1.4, width * 0.5 + 1.8);
                    cuts.extend(wells.iter().filter(|(_, q)| q[0] < 1.8 && q[1] > 1.4).map(|w| w.0));
                    cuts.extend(poles.iter().filter(|(_, q)| q[0] < 1.745 && q[1] > 1.475).map(|p| p.0));
                    cuts.extend(tight.iter().filter(|(_, reach)| *reach < 1.9).map(|t| t.0));
                    if by_spur {
                        cuts.extend(tracks(edge + sign * 1.61));
                    }
                    // 건널목의 둘레에서는 보도가 깔린 데에만, 짧은 토막을 빼고 놓는다.
                    let kept = |[lo, hi]: &[f64; 2]| !by_spur || hi - lo > SCRAP && walked.iter().any(|w| w[0] < lo + 0.5 && w[1] > hi - 0.5);
                    for [lo, hi] in rest(0., length, &mut cuts).into_iter().filter(kept) {
                        let (lo, hi) = joined(edge + sign * 1.61, lo, hi);
                        strip(edge + sign * 1.61, 0.14, 0.27, 0.016, look.strip, lo, hi);
                        super::props::placing::guide(street, edge + sign * 1.61, lo, hi, &look, &at);
                    }
                    for d in js::upto(from + 3.75, to - 1.25, 9.1).filter(|d| !broken(*d, 0.4)) {
                        // Cast-iron storm grates lie at the gutter, outside the edge stripe.
                        paint_in(edge - sign * 0.168, 0.031, 0.205, 0x303034, d - 0.336, d + 0.336);
                        super::props::street_sites::at_grate(street, row, sign, d, &at, rot);
                        super::props::placing::drain(street, row, sign, d, &at);
                        for dt in [-0.24, -0.079, 0.079, 0.24] {
                            paint_in(edge - sign * 0.166, 0.034, 0.213, 0x626368, d + dt - 0.028, d + dt + 0.028);
                        }
                    }
                }
                for crossing_at in walks.iter().copied().filter(|t| !broken(*t, 1.)) {
                    let p = at(crossing_at, edge + sign * 0.78, 0.11);
                    if clear(p, 0.35) {
                        super::props::street_sites::at_crossing(street, row, sign, p, dir, rot);
                        for ([lo, hi], [near, far]) in stair_pit::around([crossing_at - 2.09, crossing_at + 2.09], [-0.035, 1.555], &wells) {
                            strip(edge + sign * (near + far) * 0.5, -0.18, far - near, 0.44, 0xbcbcb3, lo, hi);
                        }
                        strip(edge + 0.66 * sign, 0.154, 0.56, 0.031, 0xecbb32, crossing_at - 1.78, crossing_at + 1.78);
                        if side > 2. {
                            strip(edge + 1.24 * sign, 0.155, 0.68, 0.024, 0xd5a536, crossing_at - 0.14, crossing_at + 0.14);
                            super::props::placing::warn(street, row, sign, crossing_at, &at);
                        }
                        let kerb = |t: f64, q: f64| at(crossing_at + t, edge + sign * q, 0.135);
                        let free = |t: f64, p: Vector3| !broken(crossing_at + t, 0.15) && clear(p, 0.15);
                        let ends: &[f64] = if super::props::placing::crossing(street, &kerb, &free) { &[] } else { &[-1., 1.] };
                        for s in ends {
                            let mut q = *p.clone().add_scaled_vector(dir, 1.63 * s);
                            q.y += 0.33;
                            block(q, 0.147, 0.91, 0.147, 0x393c3d);
                            q.y += 0.231;
                            block(q, 0.16, 0.092, 0.16, 0xeeb839);
                        }
                    }
                }
            }
            if !planted {
                continue;
            }
            // Keep both the curb and rear shelter posts clear of adjacent roads.
            let mut here: Vec<Berth> = vec![];
            for stop in stops {
                if stop.sign != sign || js::abs(a - b) > length * 0.065 {
                    continue;
                }
                let mut stop = stop.clone();
                // 출구 앞을 지붕이 가로막으면 표지판만 세운다(합정 2번). 지붕이 있는지는 자료에 없다.
                let faces = |d: f64| [0.78, 1.53, 2.28].iter().any(|q| before_entrance(at(stop.t + d, edge + sign * q, 0.).x, at(stop.t + d, edge + sign * q, 0.).z, 0.3));
                if stop.span != 0. && js::upto(-stop.span / 2., stop.span / 2. + 0.01, stop.span / 6.).any(faces) {
                    stop.span = 0.;
                }
                let half = js::max(0.77, stop.span * 0.5);
                let offsets: &[f64] = if stop.span != 0. { &[0.78, 2.28] } else { &[0.77] };
                let free = |d: f64, offset: f64| {
                    let p = at(d, edge + sign * offset, 0.135);
                    clear(p, 0.5) && !land.water(p.x, p.z) && land.ground(p.x, p.z) <= p.y + 0.13
                };
                let fits = |t: f64| [t - half, t, t + half].iter().all(|d| offsets.iter().all(|o| free(*d, *o)));
                // Panes and the end wall stand between those points. No part
                // of the stop may block the way into a station.
                let barred = |t: f64| {
                    let n = js::ceil(half * 2. / 0.6);
                    js::range_to(0., n).any(|i| {
                        let d = t - half + half * 2. * i / n;
                        [0.78, 1.53, 2.28].iter().take(if stop.span != 0. { 3 } else { 1 }).any(|q| {
                            let p = at(d, edge + sign * q, 0.135);
                            at_entrance(p.x, p.z, 0.5)
                        })
                    })
                };
                if barred(stop.t) {
                    let apart = |t: f64| here.iter().all(|o| js::abs(o.t - t) > js::max(0.77, o.span * 0.5) + half + 1.);
                    let slid = js::range_to(1., 12.).flat_map(|i| [stop.t + i, stop.t - i]).find(|&t| {
                        t - half > from + 0.7 && t + half < to - 0.7 && apart(t) && !barred(t) && fits(t)
                    });
                    let Some(t) = slid else { continue };
                    stop.t = t;
                } else if !fits(stop.t) {
                    continue;
                }
                if stop.span != 0. {
                    // Widen the paving behind the posts, leaving the tactile line clear.
                    let (lo, hi) = (stop.t - half - 0.67, stop.t + half + 0.67);
                    for ([lo, hi], [near, far]) in stair_pit::around([lo, hi], [2.64, 2.94], &wells) {
                        strip_in(street, SIDEWALK, edge + sign * (near + far) * 0.5, -0.19, far - near, 0.65, look.blocks, lo, hi);
                    }
                }
                let post = |key: &str, p: Vector3, yaw: f64, w: f64, h: f64| signs.post(street, key, p, yaw, w, h);
                shelter(street, &post, &stop, &at, yaw);
                here.push(stop);
            }
            let occupied = |d: f64, r: f64| broken(d, r) || here.iter().any(|stop| js::abs(d - stop.t) < js::max(0.77, stop.span * 0.5) + r);
            if to - from < 9. {
                continue;
            }
            let blocked = |d: f64| occupied(d, 1.2) || walks.iter().any(|t| js::abs(d - t) < 2.65);
            let mut t = from + (to - from) * if at_crossing { 0.72 } else { 0.52 };
            if blocked(t) {
                t = if blocked(from + 2.4) { to - 2.4 } else { from + 2.4 };
            }
            let outside = edge + sign * if bridge || freeway { -0.12 } else { 0.87 };
            let p = at(t, outside, 0.065);
            // 가장 높은 가로등(street_finish.rs)의 꼭대기까지.
            const LAMP: f64 = 9.5;
            let lamp = (to - from > 18. || !road_name.is_empty()) && sign > 0.;
            let overhead = (lamp && width >= 10. && forward >= 2. && !freeway && !bridge).then(|| overhead(t)).flatten();
            if lamp && !blocked(t) && !on_rails(p, 1.3, LAMP) && (bridge || freeway || clear(p, 0.33)) {
                // 불빛은 앞뒤로 7 m씩 비춘다. 그 안의 계단 구멍보다 차도 쪽만 비춘다.
                let hole = wells.iter().filter(|(along, _)| along[0] < t + 7. && along[1] > t - 7.).map(|(_, q)| q[0]).fold(f64::INFINITY, js::min);
                street_lamp(
                    street,
                    signs,
                    &LampSite {
                        at: &at,
                        rot,
                        t,
                        edge,
                        outside,
                        width,
                        yaw,
                        road_name,
                        english,
                        at_crossing,
                        speed: if speed != 0. && speed <= 90. && chain < 100. { speed } else { 0. },
                        express: bridge || freeway,
                        overhead: overhead.as_deref(),
                        by_rails: [-6., -3., 0., 3., 6.].iter().any(|u| on_rails(at(t + u, outside + 1.7, 0.079), 3., 1.3)),
                        lit_from: js::min(1., sign * (outside - edge) - hole),
                    },
                );
            }
            if !bridge && !freeway && to - from > 10. {
                let lamp_at = if lamp { t } else { f64::INFINITY };
                let crossing_at = crossing_at.unwrap_or(f64::INFINITY);
                // What stands on the walk keeps off every crossing and the houses.
                let apart = |d: f64, r: f64| occupied(d, r) || super::props::placing::on_crossing(&walks, d, r);
                let open = |p: Vector3, gap: f64| clear(p, gap) && land.roof_at(p.x, p.z) == f64::NEG_INFINITY;
                let room = Side { footpath: false, at: &at, edge, sign, side, from, to, width, yaw, lamp_at, crossing_at, blocked: &apart, clear: &open };
                if !raised {
                    let thing = super::props::placing::kerb_room(&room);
                    let blocked = |d: f64, r: f64| occupied(d, r) || thing.is_some_and(|[t, half]| js::abs(d - t) < half + 0.6);
                    street_trees(
                        grove,
                        land,
                        floor,
                        &Verge { at: &at, edge, sign, side, from, to, width, yaw, lamp_at, crossing_at, blocked: &blocked, seed: &seed, taken: Some(&|x: f64, z: f64, r: f64| at_entrance(x, z, r) || super::props::placing::taken(x, z, r) || super::props::placing::in_columns(course, x, z)) },
                    );
                }
                let walk = Side {
                    footpath: false,
                    at: &at,
                    edge,
                    sign,
                    side,
                    from,
                    to,
                    width,
                    yaw,
                    lamp_at,
                    crossing_at,
                    blocked: &occupied,
                    clear: &clear,
                };
                super::props::placing::along(street, &room);
                if course.line.code.starts_with('K') {
                    street_walkers(walkers, land, [x, z, u], row.name.is_some(), &walk);
                }
            }
        }
        super::props::placing::lids(street, row, length, &at, &|t, q| {
            let lines = walks.iter().map(|w| (*w, ZEBRA + 0.5)).chain(ahead.iter().chain(&oncoming).map(|w| (*w, 0.8)));
            runs(q).iter().any(|[lo, hi]| (lo + 0.5..hi - 0.5).contains(&t)) && lines.into_iter().all(|(w, r)| js::abs(t - w) > r)
        });
        // Guro Health Center crossing: white diamonds, arrows, conspicuous
        // transverse stop lines, and yellow tactile paving behind the kerb.
        // https://go.seoul.co.kr/news/newsView.php?id=20251128500175
        // 별표 6의 532: 오른쪽으로 걷도록 둘로 나눠 반 칸 엇갈린다. 띠 48 cm, 사이 72 cm, 들어서는 쪽에 화살표 둘.
        for t in &walks {
            for side in [1., -1.] {
                // +q로 건너는 사람의 오른쪽은 길의 뒤쪽(-t)이다.
                let (lo, hi) = if side > 0. { (t - ZEBRA, t - 0.05) } else { (t + 0.05, t + ZEBRA) };
                let first = -width * 0.5 + 1.7;
                let (near, far) = if side > 0. { (first, width * 0.5 - 0.4) } else { (first - 0.6, width * 0.5 - 1.65) };
                for q in js::upto(near, far, 1.2) {
                    paint_in(q, 0.063, 0.48, WHITE, lo, hi);
                }
                let turn = *Quaternion::default().set_from_axis_angle(v3(0., 1., 0.), -side * PI / 2.);
                for s in [0.27, 0.73] {
                    let p = at(lo + (hi - lo) * s, side * (-width * 0.5 + 0.93), 0.063);
                    if !on_rails(p, 1., 1.3) {
                        mark(&STRAIGHT, p, *rot.clone().multiply(turn), v3(0.6, 1., 0.19), WHITE);
                    }
                }
            }
        }
        let half = LINE_WIDTH / 2.;
        for (lines, q, count) in [(&ahead, (width - 0.62) * 0.5 - forward * pitch * 0.5, forward), (&oncoming, -(width - 0.62) * 0.5 + back * pitch * 0.5, back)] {
            for t in lines {
                paint_in(q, 0.06, count * pitch, WHITE, t - half, t + half);
            }
        }
        if bridge || freeway || !(at_crossing || turns != 0. || limit - from > 29. && chain % 1211. < 290.) {
            return;
        }
        for i in 0..forward as u32 {
            let q = (width - 0.62) * 0.5 - (i as f64 + 0.5) * pitch;
            let symbol = |shape: &Arc<Geometry>, t: f64, side: f64| {
                if !on_rails(at(t, q, 0.052), 3., 1.3) {
                    mark(shape, at(t, q, 0.052), rot, v3(side, 1., 1.), WHITE);
                }
            };
            let routes = js::to_uint32(turns).wrapping_shr(i * 3) & 7;
            if limit - from > 9. {
                let bend = if routes & 2 != 0 { &BRANCH } else { &TURN };
                if routes == 0 || routes & 2 != 0 {
                    symbol(&STRAIGHT, limit - 5.2, 1.);
                }
                if routes & 1 != 0 {
                    symbol(bend, limit - 5.2, -1.);
                }
                if routes & 4 != 0 {
                    symbol(bend, limit - 5.2, 1.);
                }
            }
            if pedestrian && limit - from > 18. {
                symbol(&DIAMOND, limit - 14., 1.);
            }
            let bus_only = bus_lane != 0. && i as f64 == if bus_lane == 2. { forward - 1. } else { 0. };
            let limited = speed != 0. && speed <= 80. && chain % 1633. < 625.;
            if limit - from > if pedestrian { 25. } else { 17. } && (bus_only || limited) {
                let t = limit - if pedestrian { 21. } else { 12. };
                let size = if bus_only { v3(-2.52, 1., -1.34) } else { v3(-1.78, 1., -3.21) };
                let mat = *Matrix4::new().compose(at(t, q, 0.051), rot, size);
                let key = if bus_only { "bus".into() } else { format!("limit|{}", js::string(speed)) };
                signs.surface(street, &key, &mat);
            }
        }
    }
}

//! `src/scene/road-traffic.ts`.
use super::geometry::Batch;
use super::road_crossing::RoadCrossings;
use super::road_flow::{Crossing, Lane, RoadFlow, Visit};
use super::props::road_cars::street::{self, LAST_BEAM, LAST_BRAKE, Patch, Spec, delivery, delivery_spec, road_body, shared, spec, standing};
use super::road_models::{fleet_material, RoadVehicle, FLEET};
use super::street_finish::{headlamp_material, MARKING};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, Surfaces};
use crate::model::{Draw, Instance, Model, ModelId, SceneSink};
use std::collections::HashMap;
use std::sync::Arc;

pub struct RoadSpan {
    pub x: f64,
    pub z: f64,
    pub dx: f64,
    pub dz: f64,
    pub length: f64,
    pub a: f64,
    pub b: f64,
    pub width: f64,
    pub forward: f64,
    pub back: f64,
    pub freeway: bool,
    pub salt: f64,
    pub offset: f64,
    pub entry: f64,
    pub exit: f64,
}
/// 정지선 앞에서 지킬 것.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    Signal,
    /// 신호 없는 교차로의 좁은 길. 넓은 길이 비어야 들어간다.
    Yield,
    /// 신호 없는 교차로의 넓은 길.
    Major,
}
/// 차로가 지나는 교차로나 횡단보도. 거리는 토막의 시작에서 재며 토막 밖일 수도 있다.
#[derive(Clone, Debug)]
pub struct LaneGate {
    pub stop: f64,
    /// 여기까지 빠져나가야 뒤의 길을 막지 않는다.
    pub clear: f64,
    pub rule: Rule,
    pub axis: usize,
    pub junction: Option<u64>,
    /// 이 토막에 선 신호등.
    pub site: Option<Crossing>,
}
/// One lane of a road segment, with the parts of its `RoadSpan` that
/// traffic needs.
#[derive(Clone, Debug)]
pub struct TrafficLane {
    pub x: f64,
    pub z: f64,
    pub dx: f64,
    pub dz: f64,
    pub length: f64,
    pub a: f64,
    pub b: f64,
    pub freeway: bool,
    pub salt: f64,
    /// Chainage of the start of the segment in metres.
    pub offset: f64,
    pub entry: f64,
    pub exit: f64,
    /// Right of the centre line.
    pub q: f64,
    pub sign: f64,
    pub speed: f64,
    pub spacing: f64,
    pub phase: f64,
    pub bus: bool,
    /// 중앙 버스전용차로. 버스만 다닌다.
    pub reserved: bool,
    /// 이보다 높은 차는 들어오지 못한다(m).
    pub height: f64,
    /// Counted from the kerb.
    pub lane: f64,
    pub crossing: Option<Crossing>,
    /// Chainage of the stop line.
    pub stop: Option<f64>,
    /// The level crossing behind the stop line, which stands for no signal,
    /// and the way to its far side.
    pub rail: Option<(usize, f64)>,
    /// From one stop line of a level crossing to the other, as signed
    /// chainage in the direction of travel. Also set on lanes between them.
    /// Which crossing comes first, as in `rail`.
    pub track: Option<(usize, [f64; 2])>,
    pub gates: Vec<LaneGate>,
}

/// The map is east (+X), south (+Z). Turn clockwise to get the driver's
/// right vector (-dz,dx). A one-way road uses its full paved width.
pub fn lanes(span: &RoadSpan) -> Vec<TrafficLane> {
    let &RoadSpan { x, z, dx, dz, length, a, b, width, forward, back, freeway, salt, offset, entry, exit } = span;
    let pitch = (width - 0.62) / (forward + back);
    if pitch < 2.44 {
        return vec![];
    }
    let by = |fast: f64, wide: f64, narrow: f64| {
        if freeway {
            fast
        } else if width >= 10. {
            wide
        } else {
            narrow
        }
    };
    let side = |sign: f64, count: f64| {
        (0..count as usize).map(move |i| {
            let i = i as f64;
            let spacing = by(56., 42., 62.);
            TrafficLane {
                x,
                z,
                dx,
                dz,
                length,
                a,
                b,
                freeway,
                salt,
                offset,
                entry,
                exit,
                q: sign * ((width - 0.62) * 0.5 - (i + 0.5) * pitch),
                sign,
                speed: by(18., 10., 7.) + i * 1.7 + (salt % 7.) * 0.26,
                spacing,
                phase: ((salt * 17. + 31. * i + 73. * sign) % 127.) / 127. * spacing,
                lane: i,
                bus: i == 0. && !freeway && width >= 7.,
                reserved: false,
                height: f64::INFINITY,
                crossing: None,
                stop: None,
                rail: None,
                track: None,
                gates: vec![],
            }
        })
    };
    side(1., forward).chain(side(-1., back)).collect()
}

/// Use the cumulative chainage instead of spawning a car per short OSM edge.
/// A half-open interval assigns every vehicle to exactly one segment.
pub fn each_vehicle(lane: &TrafficLane, time: f64, mut visit: impl FnMut(i32, f64)) {
    let origin = lane.phase + lane.sign * lane.speed * time - lane.offset;
    if !origin.is_finite() {
        return;
    }
    let mut k = js::ceil(-origin / lane.spacing);
    loop {
        let t = k * lane.spacing + origin;
        if t >= lane.length {
            return;
        }
        visit(js::to_int32(k), t / lane.length);
        k += 1.;
    }
}
pub fn lane_position(lane: &TrafficLane, t: f64) -> Vector3 {
    let &TrafficLane { entry, exit, q, length, dx, dz, x, z, a, b, .. } = lane;
    let d = length * t + q * ((1. - t) * js::tan(entry * 0.5) - t * js::tan(exit * 0.5));
    v3(x + dx * d - dz * q, a + (b - a) * t, z + dz * d + dx * q)
}

/// 차의 자리, 앞뒤 기울기, 바라보는 쪽.
pub fn vehicle_pose(v: &Visit) -> (Vector3, f64, f64) {
    if let Some((point, [dx, dz], pitch)) = v.bend {
        return (point, pitch, js::atan2(dx, dz));
    }
    let (lane, t) = (v.lane, v.t);
    let mut point = lane_position(lane, t);
    (point.x, point.z) = (point.x + v.aside[0], point.z + v.aside[1]);
    // 이음의 틈을 메우느라 토막을 조금 넘어간 차도 토막 끝의 방향을 본다.
    let t = js::max(0., js::min(1., t));
    let &TrafficLane { dx, dz, sign, entry, exit, length, a, b, .. } = lane;
    let turn = entry * js::max(0., 0.5 - t * length / 10.) - exit * js::max(0., 0.5 - (1. - t) * length / 10.);
    (point, -js::atan2((b - a) * sign, length), js::atan2(dx * sign, dz * sign) + turn)
}

#[derive(Clone, Copy)]
struct Footprint {
    x: f64,
    y: f64,
    z: f64,
    dx: f64,
    dz: f64,
    w: f64,
    l: f64,
    /// The one before in the same bin.
    next: Option<u32>,
}

/// Unconnected OSM lane chains can independently place two vehicles in
/// one junction. Test oriented body boxes, including their height above
/// the DEM, before adding an instance. Preserve traffic on flyovers.
#[derive(Default)]
pub struct VehicleGrid {
    bins: HashMap<(i32, i32), u32>,
    items: Vec<Footprint>,
}
impl VehicleGrid {
    pub fn clear(&mut self) {
        self.items.clear();
        self.bins.clear();
    }
    /// Reserve the place of a vehicle facing (dx, dz), if it is free.
    pub fn claim(&mut self, p: Vector3, dx: f64, dz: f64, kind: RoadVehicle) -> bool {
        self.take(p, dx, dz, spec(kind))
    }
    fn take(&mut self, p: Vector3, dx: f64, dz: f64, spec: &Spec) -> bool {
        if !self.free(p, dx, dz, spec) {
            return false;
        }
        let (at, (w, l)) = (((p.x / 14.).floor() as i32, (p.z / 14.).floor() as i32), spec.claim());
        let next = self.bins.insert(at, self.items.len() as u32);
        self.items.push(Footprint { x: p.x, y: p.y, z: p.z, dx, dz, w, l, next });
        true
    }
    fn free(&self, p: Vector3, dx: f64, dz: f64, spec: &Spec) -> bool {
        let (i, j) = ((p.x / 14.).floor() as i32, (p.z / 14.).floor() as i32);
        let (w, l) = spec.claim();
        for u in i - 1..=i + 1 {
            for v in j - 1..=j + 1 {
                let mut at = self.bins.get(&(u, v)).copied();
                while let Some(k) = at {
                    let q = &self.items[k as usize];
                    at = q.next;
                    if js::abs(p.y - q.y) > 3.46 {
                        continue;
                    }
                    let (x, z) = (p.x - q.x, p.z - q.z);
                    let (c, s) = (js::abs(dx * q.dx + dz * q.dz), js::abs(dx * q.dz - dz * q.dx));
                    if js::abs(x * dx + z * dz) < l + q.l * c + q.w * s
                        && js::abs(x * dz - z * dx) < w + q.w * c + q.l * s
                        && js::abs(x * q.dx + z * q.dz) < q.l + l * c + w * s
                        && js::abs(x * q.dz - z * q.dx) < q.w + w * c + l * s
                    {
                        return false;
                    }
                }
            }
        }
        true
    }
}

/// Instances written anew every frame into a buffer of fixed size.
pub struct Pool {
    pub list: Vec<Instance>,
    /// Who they are, if they were pushed with a name. The list closes up as cars leave.
    names: Vec<u64>,
    limit: usize,
}
impl Pool {
    pub fn new(limit: usize) -> Self {
        Self { list: Vec::with_capacity(limit), names: vec![], limit }
    }
    pub fn clear(&mut self) {
        self.list.clear();
        self.names.clear();
    }
    pub fn room(&self) -> usize {
        self.limit - self.list.len()
    }
    /// Nothing is worked out when the pool is full.
    pub fn push(&mut self, make: impl FnOnce() -> Instance) {
        if self.list.len() < self.limit {
            self.list.push(make());
        }
    }
    /// All of a pool or none are named.
    fn push_as(&mut self, name: u64, make: impl FnOnce() -> Instance) {
        if self.list.len() < self.limit {
            self.names.push(name);
            self.list.push(make());
        }
    }
    fn upload(&self, sink: &mut dyn SceneSink, id: ModelId, draw: usize) {
        if !self.list.is_empty() {
            if !self.names.is_empty() && sink.follows() {
                sink.name_instances(id, draw, &self.names);
            }
            sink.write_instances(id, draw, 0, &self.list);
        }
        sink.set_instance_count(id, draw, self.list.len());
    }
}
/// The draw of a pool: never culled, and empty until the first frame.
pub fn pool_draw(shape: &Arc<Geometry>, material: Mat, limit: usize) -> Draw {
    Draw { instances: vec![bytemuck::Zeroable::zeroed(); limit], culled: false, ..Draw::new(shape.clone(), material) }
}

/// `land.traffic?.park`: a standing car in a batch of the scenery.
pub fn park(batch: &Batch, x: f64, y: f64, z: f64, yaw: f64, color: u32, suv: bool) {
    let kind = if suv { RoadVehicle::Suv } else { RoadVehicle::Sedan };
    batch.add(standing(kind), FLEET, Matrix4::new().make_rotation_y(yaw).set_position(x, y, z), color);
}
/// The same on ground that rises by `slope` per metre along X and Z.
pub fn park_on(batch: &Batch, p: Vector3, yaw: f64, slope: [f64; 2], color: u32, suv: bool) {
    let kind = if suv { RoadVehicle::Suv } else { RoadVehicle::Sedan };
    let ((s, c), [gx, gz]) = (js::sin_cos(yaw), slope);
    let mut m = Matrix4::new();
    m.set([c, 0., s, p.x, c * gx - s * gz, 1., s * gx + c * gz, p.y, -s, 0., c, p.z, 0., 0., 0., 1.]);
    batch.add(standing(kind), FLEET, &m, color);
}

const FAR: usize = 8;
const CONTACT: usize = 16;
const BEAMS: usize = 17;
const BRAKING: usize = 18;
/// Delivery bikes, near and distant.
const BIKES: usize = 19;
const BIKE_ROOM: [usize; 2] = [40, 140];
struct Blind {
    pool: Pool,
    kind: RoadVehicle,
    /// Once handed to the renderer.
    model: Option<ModelId>,
}
/// The cars and buses around the camera. `pools` follow the draws of
/// `model`: eight near bodies, eight distant ones, contact shadows, lamp
/// pools and brake lamps, then the bikes. A bus close by shows its route, so each route has
/// a body of its own.
pub struct RoadTraffic {
    pub pools: Vec<Pool>,
    pub crossings: RoadCrossings,
    /// Level crossings closed for a train.
    pub shut: Vec<bool>,
    flow: RoadFlow,
    lanes: Vec<Lane>,
    ready: bool,
    routes: HashMap<&'static str, Blind>,
    visible: bool,
    last_time: f64,
    lamps_on: bool,
    /// Vehicles that stand still. Nothing drives through them.
    standing: Vec<(Vector3, f64)>,
    ids: Option<[ModelId; 2]>,
}
impl Default for RoadTraffic {
    fn default() -> Self {
        Self::new()
    }
}
impl RoadTraffic {
    pub fn new() -> Self {
        let limits = [180; 8].into_iter().chain([1000; 8]).chain([440, 750, 480]).chain(BIKE_ROOM);
        Self {
            pools: limits.map(Pool::new).collect(),
            crossings: RoadCrossings::new(),
            shut: vec![],
            flow: RoadFlow::default(),
            lanes: vec![],
            ready: false,
            routes: HashMap::new(),
            visible: true,
            last_time: -1.,
            lamps_on: false,
            standing: vec![],
            ids: None,
        }
    }
    /// Keep clear of vehicles at these places, each with its yaw. They may
    /// still be on their way: with `here` they stand there from this frame on,
    /// and a car that has not left by now is taken off the road.
    pub fn close(&mut self, places: impl Iterator<Item = (Vector3, f64)>, here: bool) {
        self.standing = places.collect();
        if here {
            self.flow.make_way(&self.standing);
        }
        self.last_time = f64::NAN;
    }
    /// The viewer is somewhere else at once. The next frame fills the roads
    /// afresh instead of going on with the cars of the last place.
    pub fn restart(&mut self) {
        self.flow.restart();
    }
    /// The draws the pools fill.
    pub fn model(kit: &Surfaces) -> Model {
        let mut out = Model::default();
        let fleet = fleet_material(kit);
        for kind in RoadVehicle::ALL {
            out.push(pool_draw(shared(kind, false), fleet, 180));
        }
        for kind in RoadVehicle::ALL {
            out.push(pool_draw(shared(kind, true), fleet, 1000));
        }
        out.push(pool_draw(&MARKING, Mat::SHADOW, 440));
        out.push(pool_draw(&MARKING, headlamp_material(kit), 750));
        let lamps = kit.set_apart("Vehicle brake lamps", Material { color: rgb(4., 0.065, 0.024), ..Material::basic() });
        out.push(pool_draw(&Arc::new(BoxGeometry(&[]).bound()), lamps, 480));
        for (distant, limit) in [false, true].into_iter().zip(BIKE_ROOM) {
            out.push(pool_draw(delivery(distant, false), fleet, limit));
        }
        out
    }
    /// Work out this frame. `lanes` holds those of every tile on screen and
    /// is read when `force` says the tiles changed. `lamps_on` follows the
    /// street lighting, `fixtures` the setting for street furniture. False
    /// when no vehicle pool changed.
    pub fn arrange(
        &mut self,
        x: f64,
        z: f64,
        time: f64,
        visible: bool,
        lanes: impl FnOnce() -> Vec<Lane>,
        force: bool,
        lamps_on: bool,
    ) -> bool {
        let changed = self.visible != visible;
        self.visible = visible;
        if force || !self.ready {
            self.lanes = lanes();
            self.ready = true;
            self.crossings.index(&self.lanes);
        }
        if !visible || !changed && !force && time == self.last_time && lamps_on == self.lamps_on {
            return false;
        }
        self.lamps_on = lamps_on;
        self.flow.look([x, z], &self.standing);
        self.flow.update(&self.lanes, time, changed || force, &self.shut);
        self.last_time = time;
        self.pools.iter_mut().for_each(Pool::clear);
        self.routes.values_mut().for_each(|b| b.pool.clear());
        let Self { flow, pools, routes, .. } = self;
        for visit in flow.vehicles() {
            let (point, pitch, heading) = vehicle_pose(&visit);
            let Visit { name, kind, bike, seed, braking, route, .. } = visit;
            let distance = (point.x - x) * (point.x - x) + (point.z - z) * (point.z - z);
            let Some(distant) = street::distant_at(distance) else { continue };
            let near = !distant;
            let pool = match route.filter(|_| near) {
                Some(route) => {
                    let blind = || Blind { pool: Pool::new(32), kind, model: None };
                    &mut routes.entry(route).or_insert_with(blind).pool
                }
                None if bike => &mut pools[BIKES + usize::from(distant)],
                None => &mut pools[kind as usize + if near { 0 } else { FAR }],
            };
            // 가까운 모형의 자리가 모자라면 먼 모형으로라도 그린다.
            let pool = if pool.room() == 0 { &mut pools[if bike { BIKES + 1 } else { kind as usize + FAR }] } else { pool };
            if pool.room() == 0 {
                continue;
            }
            let mut matrix = *Matrix4::new().make_rotation_from_euler(Euler::ordered(pitch, heading, 0., Order::YXZ));
            let spec = if bike { delivery_spec() } else { spec(kind) };
            // 달리는 차끼리는 서로 비키고 구급차 앞에서는 서므로, 겹쳤다고 숨기지 않는다.
            matrix.set_position(point.x, point.y, point.z);
            pool.push_as(name, || Instance::new(&matrix, color(spec.color(seed)).to_array()));
            let vector = |[x, y, z]: [f64; 3]| v3(x, y, z);
            // A flat or boxy part at a point of the body.
            let part = |p: Patch| {
                let at = *vector(p.center).apply_matrix4(matrix);
                Instance::new(matrix.clone().set_position(at.x, at.y, at.z).scale(vector(p.size)), p.color)
            };
            let fill = |pool: &mut Pool, patches: &mut dyn ExactSizeIterator<Item = Patch>| {
                if pool.room() >= patches.len() {
                    // A car has at most three of a kind, always in the same order.
                    patches.zip(0..).for_each(|(p, k)| pool.push_as(name * 4 + k, || part(p)));
                }
            };
            if braking && distance < LAST_BRAKE * LAST_BRAKE {
                fill(&mut pools[BRAKING], &mut spec.brakes());
            }
            // Project short, paired pools onto the graded local pavement.
            // Avoid per-car point lights and their shader recompilations.
            if lamps_on && distance < LAST_BEAM * LAST_BEAM {
                fill(&mut pools[BEAMS], &mut spec.beams(braking));
            }
            if near {
                let Patch { center, size, color } = spec.contact();
                matrix.set_position(point.x + center[0], point.y + center[1], point.z + center[2]).scale(vector(size));
                pools[CONTACT].push_as(name, || Instance::new(&matrix, color));
            }
        }
        true
    }
    /// The routes with a body of their own and their instances.
    pub fn blinds(&self) -> impl Iterator<Item = (&'static str, RoadVehicle, &[Instance])> {
        self.routes.iter().map(|(route, b)| (*route, b.kind, &b.pool.list[..]))
    }
    /// 길 위의 차. 그리지 않은 차도 든다.
    pub fn driving(&self) -> impl Iterator<Item = Visit<'_>> {
        self.flow.vehicles()
    }
    /// 이번에 그린 차의 이름과 자리.
    pub fn drawn(&self) -> impl Iterator<Item = (u64, [f64; 2])> {
        let bodies = self.pools[..CONTACT].iter().chain(&self.pools[BIKES..]).chain(self.routes.values().map(|b| &b.pool));
        bodies.flat_map(|p| p.names.iter().copied().zip(p.list.iter().map(|i| [f64::from(i.columns[3][0]), f64::from(i.columns[3][2])])))
    }
    /// One frame: arrange and hand the pools to the renderer.
    pub fn update(
        &mut self,
        sink: &mut dyn SceneSink,
        kit: &Surfaces,
        x: f64,
        z: f64,
        time: f64,
        visible: bool,
        lanes: impl FnOnce() -> Vec<Lane>,
        force: bool,
        lamps_on: bool,
        fixtures: bool,
    ) {
        let [body, signals] = *self.ids.get_or_insert_with(|| {
            [Self::model(kit), RoadCrossings::model(kit)].map(|model| {
                let pools = model.draws.len();
                let id = sink.insert(model);
                // The room for instances is there but nothing is drawn yet.
                (0..pools).for_each(|i| sink.set_instance_count(id, i, 0));
                id
            })
        });
        let changed = self.visible != visible;
        let moved = self.arrange(x, z, time, visible, lanes, force, lamps_on);
        if self.crossings.update(x, z, time, fixtures) {
            let c = &self.crossings;
            for (i, pool) in [&c.lights, &c.leds, &c.walkers].into_iter().enumerate() {
                pool.upload(sink, signals, i);
            }
        }
        if changed {
            for id in self.routes.values().filter_map(|b| b.model).chain([body]) {
                sink.set_node_visible(id, 0, visible);
            }
        }
        if !moved {
            return;
        }
        for (i, pool) in self.pools.iter().enumerate() {
            pool.upload(sink, body, i);
        }
        // Release obsolete route blinds with the street tiles. The two low
        // detail bodies cover all routes beyond the near-view threshold.
        self.routes.retain(|route, b| {
            if force && b.pool.list.is_empty() {
                if let Some(id) = b.model {
                    sink.remove(id);
                }
                return false;
            }
            let id = *b.model.get_or_insert_with(|| {
                let shape = Arc::new(road_body(b.kind, false, Some(route)).bound());
                let mut model = Model::default();
                model.push(pool_draw(&shape, FLEET, 32));
                sink.insert(model)
            });
            b.pool.upload(sink, id, 0);
            true
        });
    }
    /// Take everything out of the renderer.
    pub fn remove(&mut self, sink: &mut dyn SceneSink) {
        for id in self.ids.take().into_iter().flatten().chain(self.routes.drain().filter_map(|(_, b)| b.model)) {
            sink.remove(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where each named thing of a frame is, by draw and name, and the plain lists.
    #[derive(Default)]
    struct Roll {
        follows: bool,
        names: Vec<u64>,
        places: HashMap<(usize, u64), [f32; 2]>,
        lists: HashMap<usize, Vec<[f32; 2]>>,
    }
    impl SceneSink for Roll {
        fn insert(&mut self, _: Model) -> ModelId {
            ModelId(0)
        }
        fn remove(&mut self, _: ModelId) {}
        fn set_transform(&mut self, _: ModelId, _: usize, _: &Matrix4) {}
        fn set_node_visible(&mut self, _: ModelId, _: usize, _: bool) {}
        fn set_draw_visible(&mut self, _: ModelId, _: usize, _: bool) {}
        fn follows(&self) -> bool {
            self.follows
        }
        fn name_instances(&mut self, _: ModelId, _: usize, who: &[u64]) {
            assert!(self.follows, "nobody asked");
            self.names = who.to_vec();
        }
        fn write_instances(&mut self, _: ModelId, draw: usize, _: usize, instances: &[Instance]) {
            let list: Vec<_> = instances.iter().map(|i| [i.columns[3][0], i.columns[3][2]]).collect();
            let names = std::mem::take(&mut self.names);
            assert_eq!(names.len(), if self.follows { list.len() } else { 0 });
            for (name, place) in names.into_iter().zip(&list) {
                assert!(self.places.insert((draw, name), *place).is_none(), "two of one name in {draw}");
            }
            self.lists.insert(draw, list);
        }
        fn set_instance_count(&mut self, _: ModelId, _: usize, _: usize) {}
        fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
        fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {}
    }

    #[test]
    fn a_car_keeps_its_name_when_those_ahead_leave() {
        // One narrow lane to each side: no buses, so no route has to be painted.
        let span = RoadSpan { x: 0., z: 0., dx: 1., dz: 0., length: 300., a: 0., b: 0., width: 6.5, forward: 1., back: 1., freeway: false, salt: 5., offset: 0., entry: 0., exit: 0. };
        let road: Vec<Lane> = lanes(&span).into_iter().map(Arc::new).collect();
        assert_eq!(road.len(), 2);
        let mut traffic = RoadTraffic::new();
        let far = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        let mut last = Roll::default();
        let (mut kept, mut shifted) = (0, 0);
        for step in 0..3600 {
            assert!(traffic.arrange(150., 0., 500. + f64::from(step) / 60., true, || road.clone(), step == 0, true));
            let mut now = Roll { follows: true, ..Roll::default() };
            traffic.pools.iter().enumerate().for_each(|(i, p)| p.upload(&mut now, ModelId(0), i));
            for (who, place) in &now.places {
                if let Some(before) = last.places.get(who) {
                    assert!(far(*place, *before) < 0.5, "{who:?} at step {step}: {before:?} {place:?}");
                    kept += 1;
                }
            }
            // By its place in the list alone a car would be taken for the one ahead.
            for (draw, list) in &now.lists {
                let before = last.lists.get(draw).into_iter().flatten();
                shifted += list.iter().zip(before).filter(|(a, b)| far(**a, **b) > 3.).count();
            }
            last = now;
        }
        assert!(kept > 3600 && shifted > 0, "{kept} {shifted}");
        // Without motion vectors nothing is named.
        traffic.pools.iter().enumerate().for_each(|(i, p)| p.upload(&mut Roll::default(), ModelId(0), i));
    }
}

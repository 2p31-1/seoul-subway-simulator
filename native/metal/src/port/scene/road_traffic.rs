//! `src/scene/road-traffic.ts`.
use super::geometry::Batch;
use super::road_crossing::RoadCrossings;
use super::road_flow::{vehicle_half, Crossing, Lane, RoadFlow, Visit};
use super::props::road_cars::{road_body, shared, standing};
use super::road_models::{fleet_material, RoadVehicle, FLEET};
use super::street_finish::{road_light_material, MARKING};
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
    pub track: Option<[f64; 2]>,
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
        let (i, j) = ((p.x / 14.).floor() as i32, (p.z / 14.).floor() as i32);
        let (w, l) = (body(kind).width, vehicle_half(kind) + 0.18);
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
        let next = self.bins.insert((i, j), self.items.len() as u32);
        self.items.push(Footprint { x: p.x, y: p.y, z: p.z, dx, dz, w, l, next });
        true
    }
}

const PALETTE: [u32; 10] = [0xeceeea, 0xc7cbcd, 0x283339, 0x303237, 0x838992, 0xdee2e3, 0x364354, 0xbdbbb5, 0x1c1d23, 0x772624];
const VANS: [u32; 8] = [0x25262b, 0x373d44, 0x222327, 0xa7adb2, 0xc3c8cc, 0xe9eceb, 0xf4f3ee, 0x414b58];
const TRUCKS: [u32; 7] = [0xf2f2eb, 0xe8ebe9, 0xf4f4f2, 0x224984, 0x2b4b78, 0x173a70, 0xb2b9bc];
/// Width includes mirror clearance. Tail lamp centres and sizes follow each
/// body in road-models and road-commercial, in local metres (+Z forward).
struct Body {
    width: f64,
    paint: &'static [u32],
    lamp: [f64; 5],
}
fn body(kind: RoadVehicle) -> &'static Body {
    const SALOON: Body = Body { width: 1.07, paint: &PALETTE, lamp: [0.644, 0.621, -2.383, 0.455, 0.051] };
    match kind {
        RoadVehicle::Sedan => &SALOON,
        RoadVehicle::Suv => &Body { lamp: [0.65, 0.62, -2.39, 0.46, 0.095], ..SALOON },
        RoadVehicle::Taxi => &Body { paint: &[0xf17522], ..SALOON },
        RoadVehicle::Blue | RoadVehicle::Green => &Body { width: 1.42, paint: &PALETTE, lamp: [1.08, 0.89, -5.466, 0.13, 0.49] },
        RoadVehicle::Kia => &Body { width: 1.06, paint: &PALETTE, lamp: [0.705, 0.727, -2.465, 0.31, 0.055] },
        RoadVehicle::Truck => &Body { width: 1.01, paint: &TRUCKS, lamp: [0.63, 0.603, -2.593, 0.26, 0.105] },
        RoadVehicle::Van => &Body { width: 1.13, paint: &VANS, lamp: [0.876, 1.105, -2.646, 0.096, 0.42] },
    }
}

/// Instances written anew every frame into a buffer of fixed size.
pub struct Pool {
    pub list: Vec<Instance>,
    limit: usize,
}
impl Pool {
    pub fn new(limit: usize) -> Self {
        Self { list: Vec::with_capacity(limit), limit }
    }
    pub fn clear(&mut self) {
        self.list.clear();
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
    fn upload(&self, sink: &mut dyn SceneSink, id: ModelId, draw: usize) {
        if !self.list.is_empty() {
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
struct Blind {
    pool: Pool,
    kind: RoadVehicle,
    /// Once handed to the renderer.
    model: Option<ModelId>,
}
/// The cars and buses around the camera. `pools` follow the draws of
/// `model`: eight near bodies, eight distant ones, contact shadows, lamp
/// pools and brake lamps. A bus close by shows its route, so each route has
/// a body of its own.
pub struct RoadTraffic {
    pub pools: Vec<Pool>,
    pub crossings: RoadCrossings,
    /// Level crossings closed for a train.
    pub shut: Vec<bool>,
    flow: RoadFlow,
    lanes: Vec<Lane>,
    ready: bool,
    occupied: VehicleGrid,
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
        let limits = [180; 8].into_iter().chain([660; 8]).chain([440, 750, 480]);
        Self {
            pools: limits.map(Pool::new).collect(),
            crossings: RoadCrossings::new(),
            shut: vec![],
            flow: RoadFlow::default(),
            lanes: vec![],
            ready: false,
            occupied: VehicleGrid::default(),
            routes: HashMap::new(),
            visible: true,
            last_time: -1.,
            lamps_on: false,
            standing: vec![],
            ids: None,
        }
    }
    /// Keep clear of vehicles at these places, each with its yaw.
    pub fn close(&mut self, places: impl Iterator<Item = (Vector3, f64)>) {
        self.standing = places.collect();
        self.last_time = f64::NAN;
    }
    /// The draws the pools fill.
    pub fn model(kit: &Surfaces) -> Model {
        let mut out = Model::default();
        let fleet = fleet_material(kit);
        for kind in RoadVehicle::ALL {
            out.push(pool_draw(shared(kind, false), fleet, 180));
        }
        for kind in RoadVehicle::ALL {
            out.push(pool_draw(shared(kind, true), fleet, 660));
        }
        out.push(pool_draw(&MARKING, Mat::SHADOW, 440));
        out.push(pool_draw(&MARKING, road_light_material(kit), 750));
        let lamps = kit.set_apart("Vehicle brake lamps", Material { color: rgb(4., 0.065, 0.024), ..Material::basic() });
        out.push(pool_draw(&Arc::new(BoxGeometry(&[]).bound()), lamps, 480));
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
        self.flow.update(&self.lanes, time, changed || force, &self.shut);
        self.last_time = time;
        self.occupied.clear();
        for (p, yaw) in &self.standing {
            self.occupied.claim(*p, js::sin(*yaw), js::cos(*yaw), RoadVehicle::Blue);
        }
        self.pools.iter_mut().for_each(Pool::clear);
        self.routes.values_mut().for_each(|b| b.pool.clear());
        let Self { flow, occupied, pools, routes, .. } = self;
        for Visit { lane, t, aside, kind, seed, braking, route } in flow.vehicles() {
            let mut point = lane_position(lane, t);
            (point.x, point.z) = (point.x - lane.dz * aside, point.z + lane.dx * aside);
            let distance = (point.x - x) * (point.x - x) + (point.z - z) * (point.z - z);
            if distance > 535. * 535. {
                continue;
            }
            let near = distance < 168. * 168.;
            let pool = match route.filter(|_| near) {
                Some(route) => {
                    let blind = || Blind { pool: Pool::new(32), kind, model: None };
                    &mut routes.entry(route).or_insert_with(blind).pool
                }
                None => &mut pools[kind as usize + if near { 0 } else { FAR }],
            };
            if pool.room() == 0 {
                continue;
            }
            let &TrafficLane { dx, dz, sign, entry, exit, length, a, b, .. } = lane;
            let turn = entry * js::max(0., 0.5 - t * length / 10.) - exit * js::max(0., 0.5 - (1. - t) * length / 10.);
            let pitch = -js::atan2((b - a) * sign, length);
            let heading = js::atan2(dx * sign, dz * sign) + turn;
            let mut matrix = *Matrix4::new().make_rotation_from_euler(Euler::ordered(pitch, heading, 0., Order::YXZ));
            let bus = matches!(kind, RoadVehicle::Blue | RoadVehicle::Green);
            if !occupied.claim(point, matrix.elements[8], matrix.elements[10], kind) {
                continue;
            }
            matrix.set_position(point.x, point.y, point.z);
            let &Body { width, paint, lamp } = body(kind);
            let half = vehicle_half(kind);
            pool.push(|| Instance::new(&matrix, color(paint[(seed >> 10) as usize % paint.len()]).to_array()));
            // A flat or boxy part at a point of the body.
            let part = |at: Vector3, size: Vector3, color: [f64; 3]| {
                let p = *at.clone().apply_matrix4(matrix);
                Instance::new(matrix.clone().set_position(p.x, p.y, p.z).scale(size), color)
            };
            if distance < 240. * 240. && braking && pools[BRAKING].room() >= 2 {
                let [x, y, z, w, h] = lamp;
                for side in [-1., 1.] {
                    pools[BRAKING].push(|| part(v3(side * x, y, z), v3(w, h, 0.036), [1.; 3]));
                }
            }
            // Project short, paired pools onto the graded local pavement.
            // Avoid per-car point lights and their shader recompilations.
            if lamps_on && distance < 225. * 225. && pools[BEAMS].room() >= 3 {
                for side in [-1., 1.] {
                    let at = v3(side * if bus { 0.91 } else { 0.68 }, 0.093, half + 2.66);
                    pools[BEAMS].push(|| part(at, v3(2.77, 1., 7.92), [0.65, 0.81, 1.08]));
                }
                if braking {
                    let size = v3(if bus { 3.4 } else { 2.7 }, 1., 2.25);
                    pools[BEAMS].push(|| part(v3(0., 0.087, -half - 0.42), size, [0.65, 0.023, 0.008]));
                }
            }
            if near {
                point.y += 0.045;
                matrix.set_position(point.x, point.y, point.z).scale(v3(width + 2., 1., half * 2. + 1.95));
                pools[CONTACT].push(|| Instance::new(&matrix, [1.; 3]));
            }
        }
        true
    }
    /// The routes with a body of their own and their instances.
    pub fn blinds(&self) -> impl Iterator<Item = (&'static str, RoadVehicle, &[Instance])> {
        self.routes.iter().map(|(route, b)| (*route, b.kind, &b.pool.list[..]))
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
    use crate::oracle::{check, model, Value};
    use crate::scene::road_crossing::{seconds_left, walking};
    use crate::scene::road_features::Control;
    use crate::scene::road_network::{tests::network, Cell, RoadNetwork};
    use crate::scene::street_signals::SignalSite;
    use std::sync::atomic::AtomicBool;

    fn ground(x: f64, z: f64) -> f64 {
        14. + (x / 64.).floor() % 7. * 0.83 + (z / 96.).floor() % 5. * 1.17 + 0.001 * (x % 64.)
    }
    /// The same as `tile` in scripts/port/cases/scene/road-traffic.mjs.
    fn tile(roads: &RoadNetwork, cell: Cell) -> Vec<Lane> {
        let mut out = vec![];
        for r in roads.corrected(cell).map(|id| &roads[id]) {
            let length = r.length();
            if length < 1. || r.width < 6. || !r.chained {
                continue;
            }
            let (a, b) = (ground(r.x, r.z) * 0.05, ground(r.u, r.v) * 0.05);
            let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
            let span = RoadSpan {
                x: r.x,
                z: r.z,
                dx,
                dz,
                length,
                a,
                b,
                width: r.width,
                forward: r.forward,
                back: r.back,
                freeway: r.freeway,
                salt: r.salt,
                offset: r.chain * 0.1,
                entry: r.begin * 0.01,
                exit: r.end * 0.01,
            };
            let site = (r.crossing > 0. && length > 9.).then(|| {
                Arc::new(SignalSite {
                    x: (r.x + r.u) / 2.,
                    y: (a + b) / 2.,
                    z: (r.z + r.v) / 2.,
                    dx,
                    dz,
                    width: r.width,
                    second_axis: AtomicBool::new(dx.abs() < dz.abs()),
                    forward: r.forward,
                    back: r.back,
                    divided: r.divided,
                    grade: (b - a) / length,
                    control: [Some(Control::Signal), Some(Control::Junction), None][(r.salt + r.chain) as usize % 3],
                    turns: r.turns,
                })
            });
            for mut lane in lanes(&span) {
                if site.is_some() {
                    lane.stop = Some(lane.offset + if lane.sign > 0. { length * 0.5 - 4. } else { length * 0.5 + 4. });
                    lane.crossing = site.clone();
                }
                out.push(Arc::new(lane));
            }
        }
        out
    }
    fn numbers(list: &[Instance]) -> Value {
        Value::F32(bytemuck::cast_slice(list).to_vec())
    }

    #[test]
    fn same_as_web() {
        let roads = network();
        check("scene/road-traffic", |case, input| match case {
            "traffic" => {
                let mut traffic = RoadTraffic::new();
                let mut tiles: Vec<(Cell, Vec<Lane>)> = vec![];
                // The web lists a body from the moment its route first appears.
                let mut routes: Vec<&'static str> = vec![];
                let mut out = vec![];
                let mut shown = true;
                for s in input.list() {
                    let (x, z, force) = (s["x"].num(), s["z"].num(), s["force"].bool());
                    let (u, v) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
                    if force {
                        tiles.retain(|((i, j), _)| (i - u).abs() <= 2 && (j - v).abs() <= 2);
                        for i in u - 2..=u + 2 {
                            for j in v - 2..=v + 2 {
                                if !tiles.iter().any(|t| t.0 == (i, j)) {
                                    tiles.push(((i, j), tile(&roads, (i, j))));
                                }
                            }
                        }
                    }
                    let (time, visible) = (s["time"].num(), s["visible"].bool());
                    let all = || tiles.iter().flat_map(|t| t.1.iter().cloned()).collect();
                    traffic.arrange(x, z, time, visible, all, force, s["mode"].text() != "day");
                    traffic.crossings.update(x, z, time, s["shown"].bool());
                    shown = visible;
                    let mut cars: Vec<Value> =
                        traffic.pools.iter().filter(|p| shown && !p.list.is_empty()).map(|p| numbers(&p.list)).collect();
                    for (route, ..) in traffic.blinds() {
                        if !routes.contains(&route) {
                            routes.push(route);
                        }
                    }
                    let mut blinds: Vec<_> = traffic.blinds().filter(|b| shown && !b.2.is_empty()).collect();
                    blinds.sort_by_key(|b| b.2[0].columns.map(|c| c.map(f32::to_bits)));
                    cars.extend(blinds.into_iter().map(|b| numbers(b.2)));
                    let c = &traffic.crossings;
                    let people = [&c.lights, &c.leds, &c.walkers].map(|p| numbers(&p.list));
                    out.push(Value::object([("cars", Value::List(cars)), ("people", people.into())]));
                }
                let _ = shown;
                Value::List(out)
            }
            "model" => {
                let kit = Surfaces::open();
                let mut all = RoadCrossings::model(&kit);
                all.append(0, RoadTraffic::model(&kit));
                for d in &mut all.draws {
                    d.instances.clear();
                }
                let Value::List(list) = model(&all, &kit) else { unreachable!() };
                let drop = |v: Value| {
                    let Value::Object(fields) = v else { unreachable!() };
                    Value::Object(fields.into_iter().filter(|f| f.0 != "material").collect())
                };
                Value::List(list.into_iter().map(drop).collect())
            }
            "vehicles" => {
                let lane = &tile(&roads, (12, -2))[3];
                let mut out = vec![];
                for t in [0., 17.3, -400., 1e5] {
                    each_vehicle(lane, t, |k, s| {
                        out.push(Value::List(vec![k.into(), s.into(), lane_position(lane, s).into()]));
                    });
                }
                Value::List(out)
            }
            _ => {
                let mut out = vec![];
                let mut t = 40.;
                while t < 100. {
                    for id in 0..3 {
                        let w = walking(t, 14., id as f64);
                        out.push(w.map(|w| [w.q, w.s, w.walk as u32 as f64]).into());
                        out.push(seconds_left(t).into());
                    }
                    t += 0.7;
                }
                Value::List(out)
            }
        });
    }
}

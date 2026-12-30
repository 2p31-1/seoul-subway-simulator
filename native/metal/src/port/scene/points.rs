//! 분기기의 텅레일. 두 선로 가운데 한쪽으로만 붙고, 열차가 갈 쪽으로 옮겨 간다.
//! 자리는 `turnout::turnouts`가 정하고, 텅레일이 차지하는 레일은 `way::running_rail`이 비워 둔다.
use super::geometry::{Batch, coord};
use super::road_rail::Cars;
use super::turnout::{Road, Turnout, crossing_turnouts, rail_centre, turnouts, HEAD_WIDTH, TIP};
use super::way::{common, gap_at};
use crate::course::Course;
use crate::drive::signals::Signals;
/// 한쪽에서 다른 쪽으로 옮겨 가는 시간(초). 신호는 다 옮긴 뒤에 진행을 낸다.
pub use crate::drive::signals::points::SECONDS;
use crate::drive::signals::points::Way;
use crate::geom::*;
use crate::js;
use crate::lines::clamp;
use crate::material::Mat;
use crate::model::{Instance, Model, ModelId, SceneSink, Shape};
use crate::seoul::map::l1::CROSSOVER;
use crate::seoul::trunk::Home;
use std::sync::{Arc, LazyLock};

/// 텅레일 끝에서 열린 틈. 국내 선로전환기의 동정에 가까운 어림값. 추정.
const THROW: f64 = 0.16;
/// 이만큼 앞에서 열차의 진로를 잡는다.
const AHEAD: f64 = 900.;
const STEP: f64 = 1.;
/// 이웃한 조각을 겹치는 길이.
const LAP: f64 = 0.002;

static HEAD: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
static WEB: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));

/// 한 텅레일: 어느 선로의 어느 쪽 레일이고 어디까지인가.
#[derive(Clone, Copy, Debug)]
pub struct Blade {
    pub road: Road,
    /// 그 선로에서 레일이 놓인 쪽.
    pub side: f64,
    pub tip: f64,
    /// 돌아가는 뿌리.
    pub heel: f64,
}
impl Blade {
    fn span(&self) -> [f64; 2] {
        [js::min(self.tip, self.heel), js::max(self.tip, self.heel)]
    }
    /// `a`에서 `z`까지의 토막에 드는 조각들. 끝에서 뿌리 쪽으로, 처음과 끝, 두께를 재는 가운데.
    /// 레일을 비우는 곳과 같아야 하므로 토막의 경계에서 자른다.
    fn pieces(&self, a: f64, z: f64) -> Vec<[f64; 3]> {
        let Self { tip, heel, .. } = *self;
        let steps = ((heel - tip).abs() / STEP).ceil();
        let at = |i: f64| tip + (heel - tip) * i / steps;
        js::range(0., steps)
            .map(|i| [clamp(at(i), a, z), clamp(at(i + 1.), a, z), (at(i) + at(i + 1.)) / 2.])
            .filter(|[p, q, _]| (p - q).abs() > 0.001)
            .collect()
    }
    /// 이 레일이 `x0`에서 `x`만큼 떨어진 레일과 같은 것인가.
    fn is(&self, c: &Course, x: f64, x0: &dyn Fn(f64) -> f64) -> bool {
        let half = rail_centre(c.line.train.gauge);
        [self.heel, self.heel * 0.6 + self.tip * 0.4].into_iter().all(|d| (self.road.at(c, d) + self.side * half - x0(d) - x).abs() < 0.02)
    }
}
/// 곧은 쪽(0)과 갈라지는 쪽(1) 선로의 텅레일. 첫째가 `main`의 것이다.
pub fn blades(c: &Course, t: &Turnout) -> Option<[Blade; 2]> {
    let apart = |d: f64| t.branch.at(c, d) - t.main.at(c, d);
    let (dir, sign) = (js::sign(t.end - t.start), js::sign(apart(t.end)));
    let reach = |x: f64| js::through(0., (t.end - t.start).abs(), 0.25).map(|u| t.start + dir * u).find(|d| apart(*d) * sign > x);
    let tip = reach(TIP)?;
    let heel = reach(0.2)?;
    let length = clamp((heel - tip).abs(), 5., 18.);
    let blade = |road, side| Blade { road, side, tip, heel: tip + dir * length };
    Some([blade(t.main, sign), blade(t.branch, -sign)])
}
struct Blades(Vec<(Turnout, [Blade; 2])>);
/// 움직이는 분기기 모두의 텅레일. 노선마다 한 번만 셈한다.
fn moving(c: &Course) -> &[(Turnout, [Blade; 2])] {
    &c.memo.peek(|| Blades(turnouts(c).iter().chain(crossing_turnouts(c)).filter(|t| t.moves).filter_map(|t| Some((*t, blades(c, t)?))).collect())).0
}
/// `a`에서 `z`까지의 레일에서 텅레일이 차지하는 곳을 뺀 나머지.
pub fn between_blades(c: &Course, a: f64, z: f64, x: f64, x0: &dyn Fn(f64) -> f64) -> Vec<[f64; 2]> {
    let mut out = vec![[a, z]];
    for b in moving(c).iter().flat_map(|(_, pair)| pair) {
        let [p, q] = b.span();
        if p < z && q > a && b.is(c, x, x0) {
            out = out.into_iter().flat_map(|[u, v]| [[u, js::min(v, p)], [js::max(u, q), v]]).filter(|[u, v]| v - u > 0.001).collect();
        }
    }
    out
}

/// 두 텅레일을 모두 기본 레일에 붙인 채로 놓는다. `TongueMotion`이 한쪽을 뗀다.
/// `a`에서 `z`까지의 몫만 놓는다.
pub fn lay_blades(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let half = rail_centre(c.line.train.gauge);
    for (t, blade) in moving(c).iter().flat_map(|(t, pair)| pair.iter().map(move |blade| (t, *blade))) {
        let Blade { road, side, .. } = blade;
        for [p, q, mid] in blade.pieces(a, z) {
            // 기본 레일에 닿는 쪽을 깎아 끝이 얇다.
            let wide = clamp((t.branch.at(c, mid) - t.main.at(c, mid)).abs(), TIP, HEAD_WIDTH);
            let edge = side * (half - HEAD_WIDTH / 2. + wide / 2.);
            let part = |shape: &Arc<Geometry>, key: Mat, y: f64, w: f64, h: f64, color: u32| {
                let point = |d: f64| {
                    let lean = js::sin(b.frame(d).roll) * b.layout_sign(d) * edge;
                    b.coord(d, road.at(c, d) + edge, y + lean)
                };
                let (u, v) = (point(p), point(q));
                // 조각마다 방향이 조금 달라 맞댄 끝에 틈이 난다. 양 끝을 조금 겹친다.
                let along = *v.clone().sub(u);
                let long = 1. + 2. * LAP / js::max(along.length(), 0.01);
                let across = *Vector3::new(along.z, 0., -along.x).normalize();
                let up = *Vector3::new(along.y * across.z - along.z * across.y, along.z * across.x - along.x * across.z, along.x * across.y - along.y * across.x).normalize();
                let centre = *u.clone().lerp(v, 0.5);
                let mut m = Matrix4::new();
                for (k, (axis, size)) in [(across, w), (up, h), (along, long)].into_iter().enumerate() {
                    m.elements[k * 4] = axis.x * size;
                    m.elements[k * 4 + 1] = axis.y * size;
                    m.elements[k * 4 + 2] = axis.z * size;
                }
                m.elements[12] = centre.x;
                m.elements[13] = centre.y;
                m.elements[14] = centre.z;
                b.add(shape, key, &m, color);
            };
            part(&HEAD, Mat::CHROME, -0.007, wide, 0.014, 0xd7c9b5);
            part(&WEB, Mat::RAIL_WEB, -0.082, js::min(wide, 0.05), 0.136, 0x724c36);
        }
    }
}

struct Tongue {
    turnout: Turnout,
    /// 텅레일 끝의 거리와 자리, 끝에서 갈라지는 쪽으로 가는 방향.
    toe: f64,
    place: [f64; 2],
    dir: f64,
    /// 두 선로가 떨어진 곳의 점들.
    ways: [Vec<[f64; 2]>; 2],
    /// 이 열차의 선로와 같은 방향의 옆 선로.
    own: Option<usize>,
    aside: Option<usize>,
    /// 다른 노선이 지은 분기기인가. 이 열차의 신호는 이 분기기를 모른다.
    lent: bool,
    /// 열차가 없을 때 붙어 있는 쪽: 덜 꺾이는 선로.
    normal: usize,
    /// 0이면 `main`, 1이면 `branch`로 열려 있다.
    now: f64,
    /// 텅레일마다 처음 조각과 수, 뿌리, 끝까지 떼는 각.
    parts: [(usize, usize, Vector3, f64); 2],
}
pub struct TongueMotion {
    tongues: Vec<Tongue>,
    draws: [usize; 2],
    base: [Vec<Instance>; 2],
    moved: [Vec<Instance>; 2],
    time: f64,
}
/// 텅레일이 볼 열차들.
pub struct Trains<'a> {
    pub course: &'a Course,
    /// 이 열차의 자리와 길이의 반.
    pub position: f64,
    pub half: f64,
    pub signals: Option<&'a Signals>,
    pub time: f64,
    /// 다른 열차들의 칸.
    pub cars: &'a [Cars],
}

/// 장면을 지은 선형의 분기기 `t`가 이 열차의 선형에서는 어느 것인가. 신호는 제 선형의 분기기만 안다.
fn own_turnout(c: &Course, home: &Home, t: &Turnout) -> Option<Turnout> {
    let map = &*home.course;
    let same = |u: &&Turnout| {
        let [toe, end] = [u.start, u.end].map(|d| home.reference(d));
        let near = |r: Road, s: Road| {
            let p = c.place(u.end, r.at(c, u.end) * c.layout_sign(u.end), 0.);
            let q = map.place(end, s.at(map, end) * map.layout_sign(end), 0.);
            js::hypot(&[p.x - q.x, p.z - q.z]) < 0.5
        };
        u.moves && (toe - t.start).abs() < 5. && (end - toe) * (t.end - t.start) > 0. && near(u.main, t.main) && near(u.branch, t.branch)
    };
    turnouts(c).iter().find(same).copied()
}
/// 텅레일에서 꺾이는 각. 본선은 곡선이어도 앞뒤가 이어져 작다.
fn turn(c: &Course, road: Road, toe: f64, dir: f64) -> f64 {
    let at = |u: f64| c.place(toe + dir * u, road.at(c, toe + dir * u) * c.layout_sign(toe), 0.);
    let heading = |a: f64, z: f64| {
        let (p, q) = (at(a), at(z));
        js::atan2(q.z - p.z, q.x - p.x)
    };
    let d = heading(6., 30.) - heading(-30., -6.);
    js::atan2(js::sin(d), js::cos(d)).abs()
}

impl TongueMotion {
    /// 이 노선의 분기기. 강동을 지나는 마천지선에서는 5호선이 지은 분기기를 갈라지는 열차로서 지난다.
    /// 두정과 천안의 건넘선은 장면을 짓는 기준 선형에만 있어, 다른 열차에서는 그 토막의 분기기를 모두 거기서 찾는다.
    pub fn of(c: &Arc<Course>, a: f64, z: f64, model: &Model) -> Option<Self> {
        if let Some(motion) = Self::at_crossings(c, a, z, model) {
            return Some(motion);
        }
        let Some((trunk, [from, to], toe)) = crate::seoul::map::nose_turnout(c, a, z) else { return Self::new(c, a, z, model) };
        let mut motion = Self::new(&trunk, from, to, model)?;
        for t in &mut motion.tongues {
            (t.lent, t.toe, t.aside) = (true, toe, None);
            t.own = [t.turnout.main, t.turnout.branch].iter().position(|r| *r == Road::Macheon);
        }
        Some(motion)
    }
    fn at_crossings(c: &Arc<Course>, a: f64, z: f64, model: &Model) -> Option<Self> {
        // 6호선에는 신내 앞의 건넘선이 있다. 다른 토막에서는 아래의 `here`가 없어 전과 같다.
        if !c.line.code.starts_with("K1") && c.line.code != "K6" {
            return None;
        }
        let home = Home::of(c, a, z, common);
        let [from, to] = home.span(a, z);
        let list = crossing_turnouts(&home.course);
        let here = |t: &Turnout| blades(&home.course, t).is_some_and(|pair| pair.iter().any(|blade| !blade.pieces(from, to).is_empty()));
        if Arc::ptr_eq(&home.course, c) || !list.iter().any(here) {
            return None;
        }
        let mut motion = Self::new(&home.course, from, to, model)?;
        for t in &mut motion.tongues {
            // 역의 분기기는 이 열차의 선형에도 있다. 건넘선이 없는 토막에서처럼 신호를 따른다.
            if let Some(u) = own_turnout(c, &home, &t.turnout) {
                let find = |kind: Road| [u.main, u.branch].iter().position(|r| *r == kind);
                (t.toe, t.own, t.aside, t.turnout) = (u.start, find(Road::Own), find(Road::Siding), u);
                continue;
            }
            // 나머지는 이 열차의 신호가 모른다. 열차가 달리는 선로는 갈라진 자리에서 잰다.
            let [toe, end] = [t.turnout.start, t.turnout.end].map(|d| home.back(d, d)[0]);
            let own = home.road(c, end) * home.course.layout_sign(t.turnout.end);
            let on = |road: &Road| (road.at(&home.course, t.turnout.end) - own).abs() < 0.3;
            (t.lent, t.toe, t.aside) = (true, toe, None);
            t.own = [t.turnout.main, t.turnout.branch].iter().position(on);
        }
        Some(motion)
    }
    pub fn new(c: &Course, a: f64, z: f64, model: &Model) -> Option<Self> {
        let find = |shape: &Arc<Geometry>| model.draws.iter().position(|d| matches!(&d.shape, Shape::Standard(g) if Arc::ptr_eq(g, shape)));
        let draws = [find(&HEAD)?, find(&WEB)?];
        let mut first = 0;
        let mut tongues = vec![];
        for (t, pair) in moving(c).iter().copied() {
            if pair.iter().all(|blade| blade.pieces(a, z).is_empty()) {
                continue;
            }
            let roads = [t.main, t.branch];
            let dir = js::sign(t.end - t.start);
            let point = |road: Road, d: f64| coord(&c.frame(d), road.at(c, d) * c.layout_sign(d), 0.);
            let parts = pair.map(|blade| {
                let n = blade.pieces(a, z).len();
                let half = rail_centre(c.line.train.gauge);
                let rail = |d: f64, out: f64| coord(&c.frame(d), (blade.road.at(c, d) + blade.side * (half - out)) * c.layout_sign(d), 0.);
                let (heel, tip, open) = (rail(blade.heel, 0.), rail(blade.tip, 0.), rail(blade.tip, THROW));
                let (tx, tz, ex, ez) = (tip.x - heel.x, tip.z - heel.z, open.x - tip.x, open.z - tip.z);
                let angle = (ex * tz - ez * tx) / (tx * tx + tz * tz);
                first += n;
                (first - n, n, heel, angle)
            });
            let find = |kind: Road| roads.iter().position(|r| *r == kind);
            // 건넘선으로 가는 열차는 없다. 그 분기기는 늘 열차가 다니는 선로로 열려 있다.
            let ridden = |r: Road| matches!(r, Road::Own | Road::Gap);
            let still = crossing_turnouts(c).contains(&t).then(|| usize::from(!ridden(t.main) && ridden(t.branch)));
            let near = point(t.main, t.start);
            tongues.push(Tongue {
                turnout: t,
                toe: t.start,
                place: [near.x, near.z],
                dir,
                ways: roads.map(|road| {
                    // 건넘선의 끝은 다른 본선과 겹친다. 거기 있는 열차를 이 분기기의 열차로 세지 않는다.
                    if still.is_some() && matches!(road, Road::Crossed(i) if i >= CROSSOVER) {
                        return vec![];
                    }
                    // 대피선이 다른 본선에 붙은 뒤로는 그 본선의 열차가 다닌다.
                    let alone = |u: &f64| {
                        let (d, x) = (t.end + dir * u, road.at(c, t.end + dir * u));
                        still.is_none() || ridden(road) || (x.abs() > 1. && (x - gap_at(c, d)).abs() > 1.)
                    };
                    let on = |u: f64| point(road, t.end + dir * u);
                    js::through(0., 240., 8.).take_while(alone).map(on).map(|p| [p.x, p.z]).collect()
                }),
                own: find(Road::Own),
                aside: find(Road::Siding),
                lent: false,
                normal: still.unwrap_or_else(|| usize::from(turn(c, t.branch, t.start, dir) < turn(c, t.main, t.start, dir))),
                now: f64::NAN,
                parts,
            });
        }
        let base = draws.map(|d| model.draws[d].instances.clone());
        (!tongues.is_empty() && base.iter().all(|list| list.len() == first)).then(|| Self { tongues, draws, moved: base.clone(), base, time: f64::NAN })
    }

    pub fn update(&mut self, trains: &Trains, id: ModelId, sink: &mut dyn SceneSink) {
        let dt = if self.time.is_nan() { 0. } else { js::max(trains.time - self.time, 0.) };
        self.time = trains.time;
        let mut changed = false;
        for t in &mut self.tongues {
            let to = t.route(trains) as f64;
            let now = if t.now.is_nan() { to } else { t.now + clamp(to - t.now, -dt / SECONDS, dt / SECONDS) };
            if now == t.now {
                continue;
            }
            t.now = now;
            changed = true;
            for (road, (first, n, heel, angle)) in t.parts.into_iter().enumerate() {
                // 다른 쪽으로 열려 있을 때 떨어진다.
                let open = if road == 0 { now } else { 1. - now };
                let rot = *Matrix4::new().make_rotation_axis(Vector3::new(0., 1., 0.), angle * open);
                let shift = *Matrix4::new().make_translation(-heel.x, -heel.y, -heel.z);
                let turn = *Matrix4::new().make_translation(heel.x, heel.y, heel.z).multiply(rot).multiply(shift);
                for (moved, base) in self.moved.iter_mut().zip(&self.base) {
                    for (to, from) in moved[first..first + n].iter_mut().zip(&base[first..]) {
                        let m = *Matrix4::new().multiply_matrices(turn, from.matrix());
                        to.columns = Instance::new(&m, [0.; 3]).columns;
                    }
                }
            }
        }
        if changed {
            for (draw, list) in self.draws.into_iter().zip(&self.moved) {
                sink.write_instances(id, draw, 0, list);
            }
        }
    }
}
impl Tongue {
    /// 열려 있어야 할 쪽. 열차가 위에 있는 동안에는 바뀌지 않고, 먼저 올 열차가 정한다.
    fn route(&self, trains: &Trains) -> usize {
        // 신호가 아는 분기기는 신호를 따른다. 진로표시기도 같은 값을 읽는다.
        let signals = trains.signals.filter(|_| !self.lent);
        if let Some(way) = signals.and_then(|s| s.points(trains.course, &self.turnout)) {
            return usize::from(way == Way::Side);
        }
        // 가까운 열차일수록 먼저다.
        let mut best = (f64::INFINITY, self.normal);
        let mut ask = |far: f64, road: usize| {
            if far < best.0 {
                best = (far, road);
            }
        };
        let away = |at: f64, half: f64| js::max(self.toe - at - half, at - half - self.toe - 60.);
        // 지나간 열차는 꼬리가 벗어난 뒤로 자리를 잡지 않는다.
        let comes = |at: f64, half: f64| self.toe - at > -half - 60. && self.toe - at - half < AHEAD;
        if let Some(own) = self.own {
            if comes(trains.position, trains.half) {
                ask(js::max(away(trains.position, trains.half), 0.) - 1., own);
            }
            if let Some(signals) = signals {
                for t in signals.trains(trains.time).filter(|t| comes(t.at, trains.half)) {
                    let beside = t.aside || signals.waits() && (t.at - trains.position).abs() < 420.;
                    let road = if beside { self.aside } else { Some(own) };
                    if let Some(road) = road {
                        ask(js::max(away(t.at, trains.half), 0.), road);
                    }
                }
            }
        }
        // 갈라진 두 선로 가운데 하나에 있는 칸은 그 진로를 알려 준다.
        for cars in trains.cars {
            for &[x, z, dx, dz] in cars {
                let from = js::hypot(&[x - self.place[0], z - self.place[1]]);
                if from > 260. {
                    continue;
                }
                // 이 열차와 같은 방향은 위에서 이미 물었다. 지나가 멀어지는 칸은 빼고 본다.
                let leaves = (x - self.place[0]) * dx + (z - self.place[1]) * dz > 0.;
                if leaves && from > 60. {
                    continue;
                }
                let near = |way: &[[f64; 2]]| way.iter().map(|p| js::hypot(&[p[0] - x, p[1] - z])).fold(f64::INFINITY, f64::min);
                let along = self.ways.each_ref().map(|way| across(way, [x, z]).unwrap_or_else(|| near(way)));
                let road = usize::from(along[1] < along[0]);
                if along[road] < 1. && along[1 - road] > 1.5 {
                    ask(from, road);
                }
            }
        }
        best.1
    }
}
/// 점에서 꺾은선까지. 옆에 있지 않으면 None.
fn across(way: &[[f64; 2]], [x, z]: [f64; 2]) -> Option<f64> {
    way.windows(2).filter_map(|w| {
        let (ux, uz) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
        let long = js::hypot(&[ux, uz]);
        let t = ((x - w[0][0]) * ux + (z - w[0][1]) * uz) / (long * long);
        (-0.01..=1.01).contains(&t).then(|| (((x - w[0][0]) * uz - (z - w[0][1]) * ux) / long).abs())
    }).min_by(f64::total_cmp)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::way::{gap_at, siding_at, track_beside};
    use crate::seoul::network::{Database, departure_of};

    struct Writer<'a>(&'a mut Model);
    impl SceneSink for Writer<'_> {
        fn insert(&mut self, _: Model) -> ModelId {
            unreachable!()
        }
        fn remove(&mut self, _: ModelId) {}
        fn set_transform(&mut self, _: ModelId, _: usize, _: &Matrix4) {}
        fn set_node_visible(&mut self, _: ModelId, _: usize, _: bool) {}
        fn set_draw_visible(&mut self, _: ModelId, _: usize, _: bool) {}
        fn write_instances(&mut self, _: ModelId, draw: usize, first: usize, instances: &[Instance]) {
            self.0.draws[draw].instances[first..first + instances.len()].copy_from_slice(instances);
        }
        fn set_instance_count(&mut self, _: ModelId, _: usize, _: usize) {}
        fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
        fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {}
    }

    /// 강동을 지나는 마천지선 열차 앞에서 5호선이 지은 분기기가 갈라지는 쪽으로 열린다.
    #[test]
    fn the_tongues_beyond_gangdong_open_for_macheon() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K5M");
        let st = c.stations.iter().find(|s| s.stop.name == "강동").unwrap();
        let kit = Surfaces::open();
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let (a, z) = (st.d + 230., st.d + 300.);
        let mut model = track_beside(&c, &kit, a, z, None).model;
        let mut motion = TongueMotion::of(&c, a, z, &model).expect("a turnout beyond Gangdong");
        assert_eq!(motion.tongues.len(), 1);
        let mut now = |position: f64, time: f64| {
            let trains = Trains { course: &c, position, half: c.half_train, signals: None, time, cars: &[] };
            motion.update(&trains, ModelId(0), &mut Writer(&mut model));
            motion.tongues[0].now
        };
        // 평소에 어느 쪽인지는 두 선로의 굽이가 정한다. 열차가 오면 갈라지는 쪽이다.
        println!("평소 {}", now(st.d - 5000., 0.));
        assert_eq!(now(st.d, 100.), 1.);
    }
    /// 두정과 천안의 건넘선에서도 텅레일의 자리는 네 레일 가운데 둘에서만 비우고, 그 자리를 텅레일이 채운다. 상행 열차에서도
    /// 텅레일이 움직이며, 열차가 다니는 선로로 열려 있다.
    #[test]
    fn the_crossovers_of_line_one_have_tongues() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, up] = db.trunk("K1S");
        let half = rail_centre(c.line.train.gauge);
        let list = crossing_turnouts(&c);
        assert!(!list.is_empty());
        for t in list {
            let (p, q) = (t.start - 5. * js::sign(t.end - t.start), t.end);
            let (a, z) = (js::min(p, q), js::max(p, q));
            let cut = [t.main, t.branch].map(|road| [-1., 1.].map(|s| between_blades(&c, a, z, s * half, &|d| road.at(&c, d)).len()));
            // 다른 분기기의 텅레일이 같은 레일에 있을 수 있어, 이 분기기의 두 레일이 끊겼는지만 본다.
            let side = js::sign(t.branch.at(&c, t.end) - t.main.at(&c, t.end));
            let own = [cut[0][usize::from(side > 0.)], cut[1][usize::from(side < 0.)]];
            assert!(own.iter().all(|n| *n > 1), "{t:?} {cut:?}");
        }
        // 천안 남쪽 시저스의 하행 쪽 끝. 상행에서 보면 그 토막은 하행의 기준 선형이 짓는다.
        let t = list.iter().find(|t| t.main == Road::Own && c.nearest(t.start).stop.code == "P169").unwrap();
        let kit = Surfaces::open();
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let toe = up.length - t.start;
        for (course, a, z) in [(&c, t.start - 30., t.start + 30.), (&up, toe - 30., toe + 30.)] {
            let mut model = track_beside(course, &kit, a, z, None).model;
            let mut motion = TongueMotion::of(course, a, z, &model).expect("no tongues");
            let i = motion.tongues.iter().position(|u| u.turnout == *t).unwrap();
            let trains = Trains { course, position: (a + z) / 2. - 300., half: course.half_train, signals: None, time: 0., cars: &[] };
            motion.update(&trains, ModelId(0), &mut Writer(&mut model));
            assert_eq!(motion.tongues[i].now, 0., "{} {:?}", course.dir, motion.tongues[i].own);
        }
    }
    /// 건넘선과 한 토막에 있는 역의 분기기는, 기준 선형이 지은 장면을 달리는 열차에서도 제 선형의 분기기로서 신호를 따른다.
    #[test]
    fn station_turnouts_beside_the_crossovers_keep_to_the_signals() {
        use crate::seoul::network::make_departure;
        use crate::seoul::service::{Booking, read_runs, runs_file};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [map, up] = db.trunk("K1S");
        // 하행의 각역 열차는 스스로 장면을 짓고, 급행은 그 선형의 장면을 빌린다.
        let runs = read_runs(&crate::seoul::city::read(&format!("data/{}", runs_file("K1S", 0.))).unwrap(), "K1S").unwrap();
        let last = db.route("K1S").stops.len() - 1;
        let run = runs.iter().find(|r| r.key == "K1S" && r.type_ == "급행" && r.dir > 0. && r.calls.last().unwrap().station as usize == last).unwrap();
        let booking = Booking { run: run.clone(), day: 0., at: 0, runs: runs.clone() };
        let (plan, tracks) = make_departure(&db, "K1S", run.calls[0].station as usize, 1., Some(&booking), None, true);
        let down = Arc::new(Course::new(&plan.line, 1., &tracks));
        let kit = Surfaces::open();
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        for c in [&down, &up] {
            let mut seen = 0;
            for u in turnouts(c).iter().filter(|u| u.moves && (u.main, u.branch) == (Road::Own, Road::Siding)) {
                let (a, z) = (u.start - 30., u.start + 30.);
                let home = Home::of(c, a, z, common);
                let toe = home.reference(u.start);
                if home.course.line.code != map.line.code || Arc::ptr_eq(&home.course, c) || !crossing_turnouts(&home.course).iter().any(|t| (t.start - toe).abs() < 25.) {
                    continue;
                }
                seen += 1;
                let model = track_beside(c, &kit, a, z, None).model;
                let motion = TongueMotion::of(c, a, z, &model).expect("no tongues");
                let t = motion.tongues.iter().find(|t| t.turnout == *u);
                let t = t.unwrap_or_else(|| panic!("{:+} {u:?}: {:?}", c.dir, motion.tongues.iter().map(|t| t.turnout).collect::<Vec<_>>()));
                println!("{:+} {} {:+.0} m", c.dir, c.nearest(u.start).stop.name, (u.start - c.nearest(u.start).d) * c.dir);
                assert!(!t.lent && t.toe == u.start && t.own == Some(0) && t.aside == Some(1), "{:+} {u:?}", c.dir);
            }
            assert!(seen > 0, "{:+}", c.dir);
        }
    }
    /// 대피선이 하행에 붙은 뒤의 열차를, 상행에서 그 대피선이 갈라지는 분기기의 열차로 세지 않는다.
    #[test]
    fn trains_on_the_down_main_leave_the_points_of_the_up_main() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1S");
        let st = c.stations.iter().find(|s| s.stop.code == "P169").unwrap().d;
        let t = crossing_turnouts(&c).iter().find(|t| (t.main, t.branch) == (Road::Gap, Road::Siding) && t.end < t.start).unwrap();
        let kit = Surfaces::open();
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let (a, z) = (t.start - 30., t.start + 30.);
        let model = track_beside(&c, &kit, a, z, None).model;
        let motion = TongueMotion::new(&c, a, z, &model).expect("no tongues");
        let tongue = motion.tongues.iter().find(|u| u.turnout == *t).unwrap();
        let side = |d: f64, x: f64| {
            let p = c.place(d, x * c.layout_sign(d), 0.);
            let cars: [Cars; 1] = [vec![[p.x, p.z, p.dx, p.dz]]];
            tongue.route(&Trains { course: &c, position: -9999., half: c.half_train, signals: None, time: 0., cars: &cars })
        };
        assert_eq!(side(st - 600., 0.), 0);
        assert_eq!(side(st - 514., siding_at(&c, st - 514.)), 1);
    }
    /// 중랑의 네 분기기: 통과선이 정위이고, 내 열차가 대피선으로 오면 그쪽으로 옮겨 간다.
    #[test]
    fn tongues_lie_for_the_train_that_comes() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure_of(&db, "Kc");
        let c = Arc::new(Course::new(&plan.line, 1., &tracks));
        let st = c.stations.iter().find(|s| s.stop.name == "중랑").unwrap();
        let near: Vec<Turnout> = turnouts(&c).iter().filter(|t| t.moves && (t.start - st.d).abs() < 320.).copied().collect();
        println!("{near:?}");
        assert_eq!(near.len(), 4);
        let kit = Surfaces::open();
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        for t in &near {
            // 텅레일의 자리는 네 레일 가운데 둘에서만 비운다.
            let half = rail_centre(c.line.train.gauge);
            let [p, q] = [t.start, t.end].map(|d| d + (t.start - t.end).signum() * 5.);
            let (a, z) = (js::min(p, q), js::max(p, q));
            let cut = [t.main, t.branch].map(|road| [-1., 1.].map(|s| between_blades(&c, a, z, s * half, &|d| road.at(&c, d)).len()));
            assert_eq!(cut.as_flattened().iter().sum::<usize>(), 6, "{t:?} {cut:?}");

            let (a, z) = (t.start - 30., t.start + 30.);
            let mut model = track_beside(&c, &kit, a, z, None).model;
            let mut motion = TongueMotion::new(&c, a, z, &model).unwrap();
            // 두 방향의 분기기가 한자리에 있으면 둘이다.
            let here: Vec<_> = near.iter().filter(|u| u.start >= a && u.start < z).collect();
            assert_eq!(motion.tongues.len(), here.len());
            let this = here.iter().position(|u| *u == t).unwrap();
            let mut open = |position: f64, time: f64| {
                let trains = Trains { course: &c, position, half: c.half_train, signals: None, time, cars: &[] };
                motion.update(&trains, ModelId(0), &mut Writer(&mut model));
                let (base, moved) = (&motion.base[0], &motion.moved[0]);
                motion.tongues[this].parts.map(|(first, ..)| {
                    let [p, q] = [base, moved].map(|list| list[first].columns[3]);
                    js::hypot(&[(p[0] - q[0]) as f64, (p[2] - q[2]) as f64])
                })
            };
            let own = [t.main, t.branch].iter().position(|r| *r == Road::Own);
            let normal = open(t.start - 5000., 0.);
            println!("{t:?} 평소 {normal:?}");
            // 갈라지는 쪽의 텅레일이 떨어져 있다. 통과선은 `siding_at`이다.
            let side = usize::from(normal[1] < normal[0]);
            let passes = [t.main, t.branch].map(|r| matches!(r, Road::Siding | Road::Far));
            assert!(passes[side], "{t:?} {normal:?} {} {}", siding_at(&c, t.end), gap_at(&c, t.end));
            assert!(normal[side] < 0.001 && (0.13..0.17).contains(&normal[1 - side]), "{normal:?}");
            let half_way = open(t.start - 300., SECONDS / 2.);
            let come = open(t.start - 300., SECONDS);
            if let Some(own) = own {
                assert!(half_way.iter().all(|x| (0.06..0.1).contains(x)), "{half_way:?}");
                assert!(come[own] < 0.001 && come[1 - own] > 0.13, "{come:?}");
            } else {
                assert_eq!(come, normal);
            }
        }
    }
}

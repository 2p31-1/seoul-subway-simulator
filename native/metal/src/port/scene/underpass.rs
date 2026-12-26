//! 철길 밑을 지나는 지하차도.
//!
//! 지도 자료는 터널 도로를 빼고 만들어, 도로가 철길 앞에서 끊기고 차가 그 앞에서 사라졌다. 빠진 토막은
//! scripts/seoul/road-underpasses.py가 OSM에서 뽑는다. 여기서는 그 토막을 도로망에 넣고, 내려가는 길의
//! 땅을 도로 폭만큼만 파내 옹벽을 세우고, 철길 밑에는 벽과 천장과 등을 놓는다.
//!
//! 벽의 두께와 난간의 높이는 실제로 잰 값이 아니다. 깊이는 버스가 지나는 높이에 맞춘 어림이고, OSM에 더 낮은
//! 통과 높이가 적힌 굴(`LIMITS`)만 그 값을 따른다.
use super::geometry::Batch;
use super::road_grade::{Ground, RoadGrade};
use super::road_network::{Road, RoadId, RoadKind, RoadNetwork};
use super::stair_pit::{LAMPS, STONE, Sheet, materials};
use crate::geom::{Color, Vector3, rgb, v3};
use crate::js;
use crate::lines::mix;
use crate::model::Draw;
use std::collections::{HashMap, HashSet, VecDeque};

/// 도로면에서 천장까지.
const ROOM: f64 = 4.55;
/// OSM의 maxheight가 여느 굴보다 낮은 지하차도(m). 줄기의 번호와 이름이다.
const LIMITS: &[(f64, &str, f64)] = &[
    (900041., "백범로", 4.),
    (900050., "행당지하보차도", 2.2),
    (900057., "도봉로150길", 2.),
    (900062., "대림로", 3.5),
    (900070., "이촌로", 4.1),
    (900071., "답십리굴다리지하차도", 2.8),
    (900076., "흥선지하차도", 3.8),
    (900090., "성정지하도", 2.1),
    (900183., "삼성지하차도", 4.),
    (900222., "답십리굴다리지하차도", 2.8),
    (900223., "답십리굴다리지하차도", 2.8),
    (900224., "답십리굴다리지하차도", 2.8),
    (900241., "삼성지하차도", 4.),
];
/// 제한 높이보다 천장이 이만큼 높다. 어림이다.
const SPARE: f64 = 0.15;
/// 도로면에서 천장까지의 가장 낮은 값.
pub fn headroom(r: &Road) -> f64 {
    let limit = LIMITS.iter().find(|l| buried(r) && l.0 == r.salt);
    limit.map_or(LOW, |l| js::min(LOW, l.2 + SPARE))
}
/// 천장 위의 바닥판.
const SLAB: f64 = 0.5;
/// 차도 가장자리에서 벽까지. 낮은 턱이 있는 좁은 점검 통로다.
const LEDGE: f64 = 0.85;
const KERB: f64 = 0.2;
/// 옹벽 위 난간의 두께와 높이.
const THICK: f64 = 0.28;
const PARAPET: f64 = 0.65;
/// 내려가는 길이 땅보다 이만큼 낮으면 옹벽이 있다.
const LEAST: f64 = 0.35;
/// 어귀에서 옹벽을 찾아 나가는 거리.
const REACH: f64 = 230.;
const STEP: f64 = 4.;
/// 굴 위의 땅이 얕으면 천장을 여기까지 낮추고 지붕을 얇게 한다. 그래도 땅이 더 낮으면 지붕이 드러난다.
pub const LOW: f64 = 4.42;
const LID: f64 = 0.1;

/// 빠진 토막을 도로망에 넣는다.
pub fn underpasses(roads: &mut RoadNetwork) {
    let rows: Vec<([f64; 16], String)> = serde_json::from_str(include_str!("../data/road-underpasses.json")).unwrap();
    let mut added = Vec::with_capacity(rows.len());
    // 차로를 고친 길의 어귀는 그 길과 함께 옮긴다.
    let mut moved = HashMap::new();
    let point = |x: f64, z: f64| [x, z].map(|v| js::round(v * 10.) as i32);
    for ([x, z, u, v, a, b, c, d, width, forward, back, salt, chain, begin, end, speed], name) in rows {
        let mut road = Road {
            x,
            z,
            u,
            v,
            width,
            chained: true,
            forward,
            back,
            salt,
            chain,
            begin,
            end,
            speed,
            name: (!name.is_empty()).then(|| name.into()),
            kind: RoadKind::Under { mouths: [[a, b], [c, d]] },
            ..Road::default()
        };
        super::road_lanes::relane(&mut road);
        moved.insert((salt as i64, point(x, z)), [road.x, road.z]);
        moved.insert((salt as i64, point(u, v)), [road.u, road.v]);
        added.push(road);
    }
    // 차로는 그대로여도 어귀에 닿는 거리의 길만 옮겨진 곳이 있다(도농로, 답십리).
    let at = |road: &Road, [x, z]: [f64; 2]| (road.salt as i64, point(x, z));
    let mouths = added.iter().filter_map(|r| if let RoadKind::Under { mouths } = r.kind { Some(mouths.map(|p| at(r, p))) } else { None });
    let mouths: Vec<_> = mouths.flatten().collect();
    let streets = super::road_lanes::moved_ends(&mouths.iter().map(|m| m.1).collect());
    for m in mouths {
        if let (Some(to), Some(street)) = (moved.get_mut(&m), streets.get(&m.1)) && point(to[0], to[1]) == m.1 {
            *to = *street;
        }
    }
    for mut road in added {
        let place = |p: [f64; 2]| moved.get(&at(&road, p)).copied().unwrap_or(p);
        if road.mapped.is_none() {
            let [a, b] = [[road.x, road.z], [road.u, road.v]].map(place);
            ([road.x, road.z], [road.u, road.v]) = (a, b);
        }
        if let RoadKind::Under { mouths } = road.kind {
            let mouths = mouths.map(|[x, z]| moved.get(&(road.salt as i64, point(x, z))).copied().unwrap_or([x, z]));
            road.kind = RoadKind::Under { mouths };
        }
        roads.push(road.cell(), road);
    }
}

/// 땅보다 낮게 지나는 토막.
#[derive(Clone, Debug)]
pub struct Trench {
    /// 철길 밑이라 천장이 있다.
    pub covered: bool,
    /// 두 끝에서 옆으로 1 m 나간 자리. 꺾이는 곳에서 이웃 토막의 벽과 만난다.
    across: [[f64; 2]; 2],
    /// 곧게 이어지는 토막.
    next: [Option<RoadId>; 2],
    /// 천장이 시작하거나 끝나는 끝.
    mouth: [bool; 2],
}
fn ends(r: &Road) -> [[f64; 2]; 2] {
    [[r.x, r.z], [r.u, r.v]]
}
pub fn half(r: &Road) -> f64 {
    r.width / 2. + LEDGE
}

/// 지하차도와 거기로 내려가는 토막들. 높이가 정해진 뒤에 부른다.
pub fn trenches(grade: &RoadGrade, ids: &[RoadId]) -> HashMap<RoadId, Trench> {
    let roads = &*grade.roads;
    let key = |[x, z]: [f64; 2]| ((x + 0.).to_bits(), (z + 0.).to_bits());
    let level = |id: RoadId, i: usize| grade.known(id).map(|g| [g.a, g.b][i]);
    // 토막의 두 끝과 가운데 가운데 땅이 도로보다 가장 높은 만큼.
    let depth = |id: RoadId| {
        let (r, Some(g)) = (&roads[id], grade.known(id)) else { return f64::NEG_INFINITY };
        let at = |t: f64| (grade.ground)(mix(r.x, r.u, t), mix(r.z, r.v, t)) - mix(g.a, g.b, t);
        [0., 0.5, 1.].map(at).into_iter().fold(f64::NEG_INFINITY, js::max)
    };
    let mut found = HashSet::new();
    let mut open = VecDeque::new();
    for &id in ids.iter().filter(|id| matches!(roads[**id].kind, RoadKind::Under { .. })) {
        if depth(id) > 2.5 - (LOW - headroom(&roads[id])) && found.insert(id) {
            open.push_back((id, 0.));
        }
    }
    if found.is_empty() {
        return HashMap::new();
    }
    let mut meets: HashMap<(u64, u64), Vec<RoadId>> = HashMap::new();
    for &id in ids {
        let r = &roads[id];
        // 지하차도는 1 m보다 짧은 토막(양평의 시민로)도 앞뒤를 잇는다.
        let long = r.length() >= 1. || matches!(r.kind, RoadKind::Under { .. });
        if !r.bridge && !r.is_campus() && long {
            ends(r).into_iter().for_each(|p| meets.entry(key(p)).or_default().push(id));
        }
    }
    let heading = |id: RoadId, from: usize| {
        let (r, e) = (&roads[id], ends(&roads[id]));
        let (p, q, l) = (e[from], e[1 - from], r.length());
        [(q[0] - p[0]) / l, (q[1] - p[1]) / l]
    };
    // `id`의 끝 `i`에서 나가는 길 `o`가 곧게 이어지는 만큼(1이면 일직선).
    let ahead = |id: RoadId, i: usize, o: RoadId| {
        let (p, away) = (ends(&roads[id])[i], heading(id, i));
        let q = heading(o, usize::from(key(ends(&roads[o])[0]) != key(p)));
        -(q[0] * away[0] + q[1] * away[1])
    };
    // 같은 터널의 토막은 땅이 낮은 곳에서도 이어진다. 옹벽은 굴로 곧게 내려가는 길에만 있고, 다른 큰길을
    // 만나는 곳에서 끝난다. 가로지르는 길에는 여느 길처럼 둘레의 땅이 맞춰 내려온다(갈월동의 한강대로).
    while let Some((id, far)) = open.pop_front() {
        let salt = matches!(roads[id].kind, RoadKind::Under { .. }).then_some(roads[id].salt);
        for (i, p) in ends(&roads[id]).into_iter().enumerate() {
            let list = meets.get(&key(p)).map_or(&[][..], Vec::as_slice);
            let under = |o: RoadId| matches!(roads[o].kind, RoadKind::Under { .. });
            let crossed = !under(id) && list.iter().any(|o| *o != id && !under(*o) && roads[*o].width >= 6. && ahead(id, i, *o) <= 0.5);
            for &o in list {
                let r = &roads[o];
                if o != id && !under(o) && (crossed || ahead(id, i, o) <= 0.5) {
                    continue;
                }
                let far = if matches!(r.kind, RoadKind::Under { .. }) { 0. } else { far + r.length() };
                if !found.contains(&o) && (Some(r.salt) == salt || far < REACH && depth(o) > LEAST) {
                    found.insert(o);
                    open.push_back((o, far));
                }
            }
        }
    }
    let covered = |id: RoadId| matches!(roads[id].kind, RoadKind::Under { .. });
    let of = |id: RoadId| {
        let r = &roads[id];
        let own = heading(id, 0);
        let mut out = Trench { covered: covered(id), across: [[-own[1], own[0]]; 2], next: [None; 2], mouth: [covered(id); 2] };
        for (i, p) in ends(r).into_iter().enumerate() {
            // 이 끝에서 곧게 이어지는 토막.
            let away = heading(id, i);
            let others = meets.get(&key(p)).into_iter().flatten().copied().filter(|o| *o != id);
            let straight = others.filter_map(|o| {
                let q = heading(o, usize::from(key(ends(&roads[o])[0]) != key(p)));
                let cos = -(q[0] * away[0] + q[1] * away[1]);
                (cos > 0.5).then_some((o, q, cos))
            });
            let Some((o, q, cos)) = straight.max_by(|a, b| a.2.total_cmp(&b.2)) else { continue };
            out.next[i] = Some(o);
            if found.contains(&o) {
                out.mouth[i] &= !covered(o);
            }
            // 두 방향의 가운데에 수직인 쪽으로, 벽이 도로와 나란하도록 늘인다.
            let on = if i == 0 { [away[0] - q[0], away[1] - q[1]] } else { [q[0] - away[0], q[1] - away[1]] };
            let n = js::or(js::hypot(&on), 1.);
            let grow = 1. / js::max(0.8, js::sqrt((1. + cos) / 2.));
            out.across[i] = [-on[1] / n * grow, on[0] / n * grow];
        }
        // 이 토막의 높이가 없는 이웃은 벽을 세울 근거가 없다.
        for i in 0..2 {
            out.next[i] = out.next[i].filter(|o| level(*o, 0).is_some());
        }
        out
    };
    found.iter().map(|&id| (id, of(id))).collect()
}

/// 한 토막을 길이를 따라 나눈 칸.
struct Run<'a> {
    row: &'a Road,
    trench: &'a Trench,
    ends: [f64; 2],
    length: f64,
}
impl<'a> Run<'a> {
    fn new(grade: &'a RoadGrade, id: RoadId) -> Option<Self> {
        let (row, trench) = (&grade.roads[id], grade.trenches.get(&id)?);
        let g = grade.known(id)?;
        Some(Self { row, trench, ends: [g.a, g.b], length: row.length() })
    }
    fn level(&self, t: f64) -> f64 {
        mix(self.ends[0], self.ends[1], t / self.length)
    }
    fn place(&self, t: f64, q: f64) -> [f64; 2] {
        let (r, k, [a, b]) = (self.row, t / self.length, self.trench.across);
        [mix(r.x + a[0] * q, r.u + b[0] * q, k), mix(r.z + a[1] * q, r.v + b[1] * q, k)]
    }
    fn at(&self, t: f64, q: f64, y: f64) -> Vector3 {
        let [x, z] = self.place(t, q);
        v3(x, y, z)
    }
    fn steps(&self) -> Vec<[f64; 2]> {
        let n = js::max(1., js::ceil(self.length / STEP));
        js::range(0., n).map(|i| [self.length * i / n, self.length * (i + 1.) / n]).collect()
    }
    /// 도로면에서 천장과 지붕까지.
    fn roof(&self, t: f64, ground: &dyn Fn(f64, f64) -> f64) -> [f64; 2] {
        let w = half(self.row) + THICK;
        let soil = [-1., -0.5, 0., 0.5, 1.].map(|q| {
            let [x, z] = self.place(t, q * w);
            ground(x, z) - self.level(t)
        });
        let soil = soil.into_iter().fold(f64::INFINITY, js::min) - 0.03;
        let low = headroom(self.row);
        let room = low + ROOM - LOW;
        let top = js::max(low + LID, js::min(room + SLAB, soil));
        [js::min(room, js::max(low, top - SLAB)), top]
    }
    /// 이 칸의 땅을 비워야 하는가.
    fn cut(&self, [from, to]: [f64; 2], ground: &dyn Fn(f64, f64) -> f64) -> bool {
        let w = half(self.row) + THICK;
        let points = [from, (from + to) / 2., to].into_iter().flat_map(|t| [-1., -0.5, 0., 0.5, 1.].map(|q| (t, q * w)));
        let mut rise = points.map(|(t, q)| {
            let [x, z] = self.place(t, q);
            ground(x, z) - self.level(t)
        });
        if self.trench.covered { rise.any(|h| h > -0.3 && h < headroom(self.row) + LID + 0.03) } else { rise.any(|h| h > -0.3) }
    }
}

/// 땅에서 비우는 자리.
pub fn wells(grade: &RoadGrade, ground: &dyn Fn(f64, f64) -> f64) -> Vec<[[f64; 2]; 4]> {
    let mut out = vec![];
    let mut ids: Vec<_> = grade.trenches.keys().copied().collect();
    ids.sort_unstable();
    for run in ids.into_iter().filter_map(|id| Run::new(grade, id)) {
        let w = half(run.row) + THICK - 0.06;
        for step in run.steps().into_iter().filter(|s| run.cut(*s, ground)) {
            out.push([run.place(step[0], -w), run.place(step[0], w), run.place(step[1], w), run.place(step[1], -w)]);
        }
    }
    out
}

/// 지하차도나 그리로 내려가는 길의 한 토막이 차지하는 자리. 둑의 비탈이 비켜 간다.
#[derive(Clone, Copy, Debug)]
pub struct Bore {
    ends: [[f64; 2]; 2],
    half: f64,
    /// 두 끝의 지붕. 하늘이 열린 길이면 없다.
    roof: Option<[f64; 2]>,
}
impl Bore {
    /// 바깥 벽까지의 거리(안쪽은 음수)와 그 옆의 지붕 높이.
    pub fn near(&self, x: f64, z: f64) -> (f64, Option<f64>) {
        let [[a, b], [u, v]] = self.ends;
        let (dx, dz) = (u - a, v - b);
        let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / js::max(dx * dx + dz * dz, 1e-9)));
        (js::hypot(&[x - a - dx * t, z - b - dz * t]) - self.half, self.roof.map(|[p, q]| mix(p, q, t)))
    }
}
pub fn bores(grade: &RoadGrade, ground: &dyn Fn(f64, f64) -> f64) -> Vec<Bore> {
    let mut ids: Vec<_> = grade.trenches.keys().copied().collect();
    ids.sort_unstable();
    let bore = |run: Run| {
        let roof = [0., run.length].map(|t| run.level(t) + run.roof(t, ground)[1]);
        Bore { ends: ends(run.row), half: half(run.row) + THICK, roof: run.trench.covered.then_some(roof) }
    };
    ids.into_iter().filter_map(|id| Run::new(grade, id)).map(bore).collect()
}

/// 한 타일의 옹벽과 굴.
#[derive(Default)]
pub struct Walls {
    stone: Option<Sheet>,
    lamps: Option<Sheet>,
}
const CONCRETE: u32 = 0xb3b0a8;
const COPING: u32 = 0xc3c0b8;
const PANEL: u32 = 0xd6d5cd;
const SOFFIT: u32 = 0x77756f;
const PIPE: u32 = 0x8f9698;

/// 바라보는 쪽이 `toward`인 사각형.
fn face(sheet: &mut Sheet, p: [Vector3; 4], toward: Vector3, light: [f64; 4], tint: u32) {
    let [a, b, c, d] = p;
    let (u, v) = (v3(c.x - a.x, c.y - a.y, c.z - a.z), v3(d.x - b.x, d.y - b.y, d.z - b.z));
    let n = v3(u.y * v.z - u.z * v.y, u.z * v.x - u.x * v.z, u.x * v.y - u.y * v.x);
    let k = |i: usize| (p[i], [0., 0.], light[i]);
    let turned = n.x * toward.x + n.y * toward.y + n.z * toward.z < 0.;
    let corners = if turned { [k(3), k(2), k(1), k(0)] } else { [k(0), k(1), k(2), k(3)] };
    sheet.quad(corners, Color::of(tint));
}

impl Walls {
    pub fn add(&mut self, grade: &RoadGrade, id: RoadId, ground: &dyn Fn(f64, f64) -> f64) {
        let Some(run) = Run::new(grade, id) else { return };
        let stone = self.stone.get_or_insert_with(Sheet::new);
        let lamps = self.lamps.get_or_insert_with(Sheet::new);
        let (r, covered, w) = (run.row, run.trench.covered, half(run.row));
        let (dx, dz) = ((r.u - r.x) / run.length, (r.v - r.z) / run.length);
        let up = v3(0., 1., 0.);
        // 굴 안은 어귀에서 멀수록 어둡고, 등이 있어 아주 어두워지지는 않는다.
        let light = |t: f64, h: f64| {
            let RoadKind::Under { mouths } = r.kind else { return js::max(0.62, 1. - 0.05 * js::max(0., -h)) };
            let [x, z] = run.place(t, 0.);
            let far = mouths.map(|p| js::hypot(&[p[0] - x, p[1] - z])).into_iter().fold(f64::INFINITY, js::min);
            js::max(0.34, 0.74 * js::exp(-0.07 * far))
        };
        // 다른 도로가 들어오는 쪽에는 벽이 없다.
        let near = near_roads(grade, id);
        let joined = |t: f64, side: f64| {
            let ([x, z], y) = (run.place(t, side * (w - 0.15)), run.level(t));
            near.iter().any(|(o, g)| {
                let l = o.length();
                let (ex, ez) = ((o.u - o.x) / l, (o.v - o.z) / l);
                let (s, q) = ((x - o.x) * ex + (z - o.z) * ez, (z - o.z) * ex - (x - o.x) * ez);
                (-0.5..=l + 0.5).contains(&s) && js::abs(q) < o.width / 2. + 0.3 && js::abs(mix(g[0], g[1], js::min(1., js::max(0., s / l))) - y) < 1.4
            })
        };
        for [from, to] in run.steps() {
            let (y0, y1) = (run.level(from), run.level(to));
            let [[c0, b0], [c1, b1]] = [from, to].map(|t| run.roof(t, ground));
            for side in [-1., 1.] {
                if joined((from + to) / 2., side) {
                    continue;
                }
                let inward = v3(dz * side, 0., -dx * side);
                let outward = v3(-inward.x, 0., -inward.z);
                let [g0, g1] = [from, to].map(|t| {
                    let [x, z] = run.place(t, side * (w + THICK + 0.3));
                    ground(x, z)
                });
                let q = side * w;
                let (k0, k1) = (light(from, y0 - g0), light(to, y1 - g1));
                // 점검 통로의 턱.
                let k = side * r.width / 2.;
                face(stone, [run.at(from, k, y0 - 0.1), run.at(to, k, y1 - 0.1), run.at(to, k, y1 + KERB), run.at(from, k, y0 + KERB)], inward, [k0, k1, k1, k0], COPING);
                face(stone, [run.at(from, k, y0 + KERB), run.at(to, k, y1 + KERB), run.at(to, q, y1 + KERB), run.at(from, q, y0 + KERB)], up, [k0, k1, k1, k0], CONCRETE);
                if covered {
                    let band = |sheet: &mut Sheet, low: f64, [h0, h1]: [f64; 2], tint: u32| {
                        face(sheet, [run.at(from, q, y0 + low), run.at(to, q, y1 + low), run.at(to, q, y1 + h1), run.at(from, q, y0 + h0)], inward, [k0, k1, k1, k0], tint);
                    };
                    band(stone, KERB, [1.1; 2], CONCRETE);
                    band(stone, 1.1, [3.1; 2], PANEL);
                    band(stone, 3.1, [c0, c1], CONCRETE);
                    if side > 0. || r.width >= 6. {
                        let (a, b) = (mix(from, to, 0.3), mix(from, to, 0.68));
                        let y = |t: f64| run.level(t) + mix(c0, c1, (t - from) / (to - from)) - 0.03;
                        let u = side * (w - 1.);
                        let p = [run.at(a, u, y(a)), run.at(b, u, y(b)), run.at(b, u - side * 0.22, y(b)), run.at(a, u - side * 0.22, y(a))];
                        let turned = side > 0.;
                        let c = |i: usize| (p[i], [0., 0.], 1.);
                        lamps.quad(if turned { [c(3), c(2), c(1), c(0)] } else { [c(0), c(1), c(2), c(3)] }, rgb(1., 0.98, 0.92));
                    }
                    continue;
                }
                let (h0, h1) = (js::max(g0, y0 + KERB), js::max(g1, y1 + KERB));
                face(stone, [run.at(from, q, y0 + KERB), run.at(to, q, y1 + KERB), run.at(to, q, h1), run.at(from, q, h0)], inward, [k0, k1, 1., 1.], CONCRETE);
                // 얕은 곳에는 난간이 없다.
                let rail = |g: f64, y: f64| js::min(PARAPET, js::max(0.04, (g - y) * 0.9));
                let (t0, t1) = (h0 + rail(g0, y0), h1 + rail(g1, y1));
                let o = side * (w + THICK);
                face(stone, [run.at(from, q, h0), run.at(to, q, h1), run.at(to, q, t1), run.at(from, q, t0)], inward, [1.; 4], COPING);
                face(stone, [run.at(from, q, t0), run.at(to, q, t1), run.at(to, o, t1), run.at(from, o, t0)], up, [1.; 4], COPING);
                face(stone, [run.at(from, o, h0 - 0.5), run.at(to, o, h1 - 0.5), run.at(to, o, t1), run.at(from, o, t0)], outward, [0.9, 0.9, 1., 1.], COPING);
                if js::min(g0 - y0, g1 - y1) > 0.8 {
                    let m = side * (w + THICK / 2.);
                    beam(stone, &run, [from, to], m, [t0 + 0.42, t1 + 0.42], [0.035, 0.05]);
                    beam(stone, &run, [from, to], m, [t0 + 0.2, t1 + 0.2], [0.025, 0.04]);
                    beam(stone, &run, [from, from + 0.07], m, [t0 + 0.2, t0 + 0.2], [0.035, 0.42]);
                }
            }
            if covered {
                let (k0, k1, o) = (light(from, 0.) * 0.8, light(to, 0.) * 0.8, w + THICK);
                let across = |a: f64, b: f64| [run.at(from, -w, y0 + a), run.at(to, -w, y1 + b), run.at(to, w, y1 + b), run.at(from, w, y0 + a)];
                face(stone, across(c0, c1), v3(0., -1., 0.), [k0, k1, k1, k0], SOFFIT);
                // 땅이 낮아 드러난 자리의 지붕.
                let (a, b) = (y0 + b0, y1 + b1);
                face(stone, [run.at(from, -o, a), run.at(to, -o, b), run.at(to, o, b), run.at(from, o, a)], up, [1.; 4], CONCRETE);
                for side in [-1., 1.] {
                    let q = side * o;
                    face(stone, [run.at(from, q, y0 - 0.5), run.at(to, q, y1 - 0.5), run.at(to, q, b), run.at(from, q, a)], v3(-dz * side, 0., dx * side), [0.85, 0.85, 1., 1.], CONCRETE);
                }
            }
        }
        for (i, t) in [0., run.length].into_iter().enumerate() {
            if covered && run.trench.mouth[i] {
                portal(stone, &run, t, if i == 0 { 1. } else { -1. }, ground);
            }
        }
    }
    /// 다 모은 뒤에 한 번 부른다.
    pub fn place(self, b: &Batch) {
        if self.stone.is_none() {
            return;
        }
        materials(&b.kit);
        for (key, sheet) in [(STONE, self.stone), (LAMPS, self.lamps)] {
            let Some(sheet) = sheet.filter(|s| !s.0.indices.is_empty()) else { continue };
            b.kit.vertex_material(key);
            let mut draw = Draw::new(sheet.0.compute_vertex_normals().bound(), key);
            (draw.vertex_colors, draw.receive_shadow, draw.cast_shadow) = (true, key == STONE, key == STONE);
            b.push(draw);
        }
    }
}

/// 길을 따라 놓인 네모난 봉. `size`는 폭과 높이다.
fn beam(sheet: &mut Sheet, run: &Run, [from, to]: [f64; 2], q: f64, [a, b]: [f64; 2], [w, h]: [f64; 2]) {
    let u = w / 2.;
    let line = |q: f64, low: f64, high: f64| [run.at(from, q, a + low), run.at(to, q, b + low), run.at(to, q, b + high), run.at(from, q, a + high)];
    face(sheet, line(q - u, 0., h), aside(run, -1.), [0.9; 4], PIPE);
    face(sheet, line(q + u, 0., h), aside(run, 1.), [0.9; 4], PIPE);
    face(sheet, [run.at(from, q - u, a + h), run.at(to, q - u, b + h), run.at(to, q + u, b + h), run.at(from, q + u, a + h)], v3(0., 1., 0.), [1.; 4], PIPE);
}
/// `q`가 커지는 쪽(1)이나 작아지는 쪽(-1).
fn aside(run: &Run, sign: f64) -> Vector3 {
    let r = run.row;
    v3(-(r.v - r.z) * sign, 0., (r.u - r.x) * sign)
}

/// 굴 어귀의 윗벽. `sign`은 굴 안쪽이 `t`가 커지는 쪽이면 1이다.
fn portal(sheet: &mut Sheet, run: &Run, t: f64, sign: f64, ground: &dyn Fn(f64, f64) -> f64) {
    let (r, w, y) = (run.row, half(run.row) + THICK, run.level(t));
    let deep = t + sign * js::min(0.45, run.length * 0.4);
    let highest = [-1., -0.5, 0., 0.5, 1.].map(|q| {
        let [x, z] = run.place(t + sign * js::min(1.5, run.length * 0.4), q * w);
        ground(x, z)
    });
    let [ceiling, roof] = run.roof(t, ground);
    let foot = y + ceiling;
    let top = js::max(js::max(foot + 0.42, y + roof), highest.into_iter().fold(f64::NEG_INFINITY, js::max)) + 0.55;
    let out = v3(-(r.u - r.x) * sign, 0., -(r.v - r.z) * sign);
    let back = v3(-out.x, 0., -out.z);
    // 벽의 바깥 면은 옹벽의 끝보다 조금 앞에 둔다.
    let front = t - sign * 0.06;
    let wall = |t: f64, low: f64, high: f64| [run.at(t, -w, low), run.at(t, w, low), run.at(t, w, high), run.at(t, -w, high)];
    face(sheet, wall(front, foot + 0.42, top), out, [0.96; 4], CONCRETE);
    face(sheet, wall(deep, foot, top), back, [0.9; 4], CONCRETE);
    face(sheet, [run.at(front, -w, top), run.at(front, w, top), run.at(deep, w, top), run.at(deep, -w, top)], v3(0., 1., 0.), [1.; 4], COPING);
    face(sheet, [run.at(front, -w, foot), run.at(front, w, foot), run.at(deep, w, foot), run.at(deep, -w, foot)], v3(0., -1., 0.), [0.6; 4], SOFFIT);
    // 높이를 조심하라는 노랑과 검정의 빗금.
    let n = js::ceil(w * 2. / 0.55);
    for i in js::range(0., n) {
        let [a, b] = [i, i + 1.].map(|i| -w + w * 2. * i / n);
        let lean = |q: f64| js::max(-w, js::min(w, q + 0.3));
        let tint = if i % 2. == 0. { 0xe0b323 } else { 0x26272a };
        face(sheet, [run.at(front, a, foot), run.at(front, b, foot), run.at(front, lean(b), foot + 0.42), run.at(front, lean(a), foot + 0.42)], out, [1.; 4], tint);
    }
    face(sheet, [run.at(front, -w, foot), run.at(front, -w, foot), run.at(front, -w + 0.3, foot + 0.42), run.at(front, -w, foot + 0.42)], out, [1.; 4], 0x26272a);
}

/// 둘레의 도로와 그 두 끝의 높이. 곧게 이어지는 토막과 다리는 뺀다.
fn near_roads(grade: &RoadGrade, id: RoadId) -> Vec<(&Road, [f64; 2])> {
    let (r, own) = (&grade.roads[id], &grade.trenches[&id]);
    let (x, z) = ((r.x + r.u) / 2., (r.z + r.v) / 2.);
    let cells = |q: f64| ((q - 60.) / 250.).floor() as i32..=((q + 60.) / 250.).floor() as i32;
    let around = cells(x).flat_map(|i| cells(z).map(move |j| (i, j))).flat_map(|c| grade.roads.corrected(c));
    around
        .filter(|o| *o != id && !own.next.contains(&Some(*o)))
        .filter_map(|o| {
            let road = &grade.roads[o];
            let g = grade.known(o)?;
            (!road.bridge && road.width >= 5. && !road.is_campus() && road.length() >= 1.).then_some((road, [g.a, g.b]))
        })
        .collect()
}

/// 이 토막의 도로 밑이 아니라 철길 밑인가. 땅 위의 것은 그대로 둔다.
pub fn buried(r: &Road) -> bool {
    matches!(r.kind, RoadKind::Under { .. })
}
/// 지하차도 토막의 높이의 한도와 바닥. 두 어귀의 땅을 이은 선이다.
pub fn mouth_level(ground: &Ground, r: &Road, x: f64, z: f64) -> Option<f64> {
    let RoadKind::Under { mouths: [a, b] } = r.kind else { return None };
    let (far, run) = (js::hypot(&[x - a[0], z - a[1]]), js::hypot(&[x - b[0], z - b[1]]));
    Some(mix(ground(a[0], a[1]), ground(b[0], b[1]), far / js::or(far + run, 1.)) + 0.13)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::road_network::tests::MAP;

    #[test]
    fn low_underpasses_keep_their_posted_height() {
        let rows: Vec<([f64; 16], String)> = serde_json::from_str(include_str!("../data/road-underpasses.json")).unwrap();
        for (salt, name, limit) in LIMITS {
            assert!(rows.iter().any(|(r, n)| r[11] == *salt && n == name), "{name}");
            let road = Road { salt: *salt, kind: RoadKind::Under { mouths: [[0.; 2]; 2] }, ..Road::default() };
            assert!((headroom(&road) - limit - SPARE).abs() < 1e-9);
            assert_eq!(headroom(&Road { salt: *salt, ..Road::default() }), LOW);
        }
    }
    #[test]
    fn every_underpass_joins_a_street_at_both_mouths() {
        let mut roads = RoadNetwork::new(MAP.clone());
        let before = roads.len();
        underpasses(&mut roads);
        assert!(roads.len() - before > 300);
        let mut ends_of: HashMap<(u64, u64), usize> = HashMap::new();
        let cells: Vec<_> = roads.cells().collect();
        for r in cells.into_iter().flat_map(|c| roads.cell(c)).map(|id| &roads[id]).filter(|r| !buried(r)) {
            ends(r).into_iter().for_each(|p| *ends_of.entry((p[0].to_bits(), p[1].to_bits())).or_default() += 1);
        }
        for r in (before..roads.len()).map(|id| &roads[id as RoadId]) {
            let RoadKind::Under { mouths } = r.kind else { panic!() };
            assert!(r.length() > 0.4 && r.length() < 41. && r.width >= 5. && r.forward + r.back > 0., "{r:?}");
            for p in mouths {
                assert!(ends_of.contains_key(&(p[0].to_bits(), p[1].to_bits())), "{p:?}");
            }
        }
    }
}

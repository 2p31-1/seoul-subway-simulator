//! 지도의 측선 위를 건너는 도로. `Clearance`는 열차가 달리는 선로만 알아서, 그 옆의 경부선이나
//! 차량기지 위를 지나는 다리는 땅에서 3.8 m만 떠 있었다. 측선의 열차와 전차선을 그 다리가
//! 뚫지 않도록 바닥판의 높이와 교각의 자리를 여기서 정한다.
use super::base_crossing::at_grade;
use super::clearance::Clearance;
use super::daebang::daebang_rail;
use super::geumjeong::geumjeong_level;
use super::land::Surface;
use super::oksu_bank::oksu_rail_level;
use super::road_network::Road;
use super::seoul_land::LandData;
use super::sidetrack_support::{RAIL_TOP, SidetrackLevels};
use super::siding_leads;
use super::siding_map::{self, Span};
use super::way::proportions;
use crate::course::Course;
use crate::js;
use crate::lines::mix;
use crate::material::WEB_LOOK;
use std::sync::Arc;

/// 측선의 노반에서 그 위 도로면까지. 레일은 노반에서 0.59 m, 조가선은 5.98 m 위에 있다.
/// 바닥판 두께 0.7 m와 그 밑의 틈 0.3 m를 더한다. 실제 다리 높이를 잰 값은 아니다.
pub const OVER: f64 = 7.;
/// 열차 자리의 꼭대기에서 그 밑 도로면까지. 레일에서 5 m 아래라 지붕의 장비까지 3.4 m인 버스가
/// 평지에서 철교 바닥판(레일 밑 1.56 m)에 4 cm까지 다가간다. 비탈에서는 `RoadGrade::tilt`가 더 내린다. 예전에는 2.7 m 아래여서 버스가 노반을
/// 밑에서 뚫었다. 꼭대기의 높이는 노선마다 다르다(`Clearance::new`). 실제 통과 높이를 잰
/// 값은 아니다.
pub fn under(c: &Course) -> f64 {
    proportions(c).roof + 0.83 + 5.
}
/// 버스 가운데에서 지붕 장비의 끝까지.
pub const ROOF_END: f64 = 4.7;
/// 평지에서 지붕 장비와 바닥판의 틈 4 cm 가운데 비탈에 내줄 수 있는 몫.
pub const ROOF_ROOM: f64 = 0.03;
/// 선로 중심에서 교각까지 비워 둘 거리.
const ROOM: f64 = 2.6;

/// 지도의 철교 밑을 지나는 도로의 가운데. 그 철교는 다른 노선에서는 측선으로 그려진다.
/// 한강철교 북단의 강변북로.
const BELOW: &[[f64; 2]] = &[[-1900.5, 4703.8], [-1918., 4687.7]];
/// 측선의 노반에서 그 밑 도로면까지. `under`와 같은 틈이다.
pub const DOWN: f64 = 4.41;

/// 건널목에서 노반부터 도로면까지. 레일 머리보다 1 cm 높다.
pub const FLUSH: f64 = 0.605;

/// 지도의 측선과 그 노반의 높이.
#[derive(Default)]
pub struct SideTracks(Option<Tracks>);
struct Tracks {
    data: Arc<LandData>,
    course: Arc<Course>,
    /// 대방, 금정, 옥수와 서빙고로 건널목의 높이를 얹기 전의 노반.
    natural: Arc<dyn Fn(f64, f64) -> f64 + Send + Sync>,
    level: Arc<dyn Fn(f64, f64) -> f64 + Send + Sync>,
    /// 열차가 달리는 선로.
    running: Arc<Clearance>,
}
impl SideTracks {
    /// `ground`는 도로를 깎기 전의 땅이다. 측선 둘레의 땅은 돋우지 않으므로 그려지는 측선은 대개 여기서 구한 높이
    /// 이하다. 다만 갈래의 두 선로는 높이 차를 나누어 맞추므로, 한쪽 땅이 깎이면 다른 쪽이 조금 오를 수 있다. 1호선에서
    /// 어림한 값은 1 cm 아래이고 도로 밑에서는 1 mm를 넘지 않아, `OVER`에 든 틈 0.3 m로 넉넉하다.
    pub fn new(c: &Arc<Course>, data: &Arc<LandData>, ground: Arc<dyn Surface>, envelope: &Arc<Clearance>) -> Self {
        let (running, course) = (envelope.clone(), c.clone());
        let (own, yards, envelope, levels) = (c.clone(), data.clone(), envelope.clone(), SidetrackLevels::default());
        let natural = move |x: f64, z: f64| levels.at(&yards.yards, &*ground, &|x, z| envelope.adjacent(x, z), &own, x, z);
        let natural: Arc<dyn Fn(f64, f64) -> f64 + Send + Sync> = Arc::new(natural);
        let (c, base) = (c.clone(), natural.clone());
        let level = move |x: f64, z: f64| {
            let bed = daebang_rail(&c, x, z).map_or_else(|| super::base_crossing::bed(x, z, &*base), |rail| rail - 0.58);
            geumjeong_level(&c, x, z, oksu_rail_level(&c, x, z, bed))
        };
        Self(Some(Tracks { data: data.clone(), course, natural, level: Arc::new(level), running }))
    }
    /// 바닥 자리(가운데, 폭, 길이, 회전) 밑에 있는 측선 가운데 가장 높은 노반. 없으면 -∞.
    pub fn below(&self, x: f64, z: f64, w: f64, l: f64, turn: f64) -> f64 {
        let (cs, sn) = (js::cos(turn), js::sin(turn));
        self.highest(x, z, js::hypot(&[w, l]) * 0.5 + ROOM, |[a, b, u, v]| {
            let n = js::ceil(js::hypot(&[u - a, v - b]) / 3.);
            js::range_to(0., n).any(|i| {
                let (dx, dz) = (mix(a, u, i / n) - x, mix(b, v, i / n) - z);
                js::abs(dx * cs + dz * sn) < w * 0.5 + ROOM && js::abs(dz * cs - dx * sn) < l * 0.5 + ROOM
            })
        })
    }
    /// 그 자리를 다른 선로보다 낮게 지나는 달리는 선로의 꼭대기(`Clearance::lower_track`).
    pub fn lower(&self, x: f64, z: f64, w: f64, l: f64, turn: f64) -> Option<f64> {
        self.0.as_ref().filter(|_| !WEB_LOOK)?.running.lower_track(x, z, w, l, turn)
    }
    /// 지도의 측선. 땅만 아는 도로망에는 없다.
    pub fn yards(&self) -> Option<&super::land::Yards> {
        self.0.as_ref().map(|t| &t.data.yards)
    }
    /// 측선의 마디에서 길을 내느라 땅을 깎기 전의 노반.
    pub fn bed(&self) -> Option<Arc<dyn Fn(f64, f64) -> f64 + Send + Sync>> {
        self.0.as_ref().map(|t| t.level.clone())
    }
    /// 측선의 철교 밑을 지나는 도로가 넘지 못할 높이.
    pub fn cap(&self, r: &Road) -> Option<f64> {
        let (x, z) = ((r.x + r.u) / 2., (r.z + r.v) / 2.);
        if r.bridge || !BELOW.iter().any(|p| js::hypot(&[p[0] - x, p[1] - z]) < 3.) {
            return None;
        }
        let bed = self.below(x, z, r.width, r.length(), -js::atan2(r.u - r.x, r.v - r.z));
        (bed != f64::NEG_INFINITY).then_some(bed - DOWN)
    }
    /// 비탈길이 측선 위를 낮게 지나면 올릴 높이. 같은 높이로 건너는 길은 아니다.
    pub fn lift(&self, r: &Road, y: f64) -> Option<f64> {
        if r.bridge || at_grade(r) || self.cap(r).is_some() {
            return None;
        }
        let bed = self.below((r.x + r.u) / 2., (r.z + r.v) / 2., r.width, r.length(), -js::atan2(r.u - r.x, r.v - r.z));
        (y > bed + 1.5 && y < bed + OVER - 0.1 && bed != f64::NEG_INFINITY).then_some(bed + OVER)
    }
    /// 땅의 도로가 같은 높이에서 가로지르는 측선의 노반. 없으면 -∞.
    pub fn crossed(&self, r: &Road) -> f64 {
        // 비스듬히 건너는 넓은 차도는 선로가 닿는 토막을 모두 같은 높이에 놓는다.
        if at_grade(r) {
            return self.below((r.x + r.u) / 2., (r.z + r.v) / 2., r.width, r.length(), -js::atan2(r.u - r.x, r.v - r.z));
        }
        self.highest((r.x + r.u) / 2., (r.z + r.v) / 2., r.length() * 0.5, |row| crosses(r, row))
    }
    /// 그 측선의 마디와, 길을 내느라 땅을 깎기 전의 노반. 건널목의 도로는 이 높이에 놓인다.
    pub fn held(&self, r: &Road) -> Vec<([f64; 2], f64)> {
        let Some(Tracks { natural, .. }) = self.0.as_ref().filter(|_| !WEB_LOOK && !at_grade(r)) else { return vec![] };
        let rows = self.rows((r.x + r.u) / 2., (r.z + r.v) / 2., r.length() * 0.5, |row| crosses(r, row));
        rows.into_iter().flat_map(|[a, b, u, v]| [[a, b], [u, v]]).map(|[x, z]| ([x, z], natural(x, z))).collect()
    }
    /// 굴 위를 지나는 측선의 마디와, 길을 내느라 땅을 깎기 전의 노반. 굴로 내려가는 길과 둘레의 옆길이 땅을 깎으면 측선도 따라
    /// 내려앉아, 도로를 아무리 내려도 레일이 차의 높이를 지났다(양원역 남쪽의 900203, 행당지하보차도). 위를 건너는 짧은 다리의
    /// 두 끝도 붙든다. 굴에서 `AROUND`까지 붙드는 것은 어림이다.
    pub fn held_over(&self, r: &Road) -> Vec<([f64; 2], f64)> {
        const AROUND: f64 = 40.;
        let Some(Tracks { natural, .. }) = self.0.as_ref().filter(|_| !WEB_LOOK) else { return vec![] };
        let (x, z) = ((r.x + r.u) / 2., (r.z + r.v) / 2.);
        let bed = self.below(x, z, r.width, r.length(), -js::atan2(r.u - r.x, r.v - r.z));
        if bed == f64::NEG_INFINITY && self.decks(r).is_empty() {
            return vec![];
        }
        let room = r.width * 0.5 + AROUND;
        let near = |x: f64, z: f64| off([r.x, r.z, r.u, r.v], x, z).0 < room;
        let rows = self.rows(x, z, r.length() * 0.5 + room, |[a, b, u, v]| near(a, b) || near(u, v));
        rows.into_iter().flat_map(|[a, b, u, v]| [[a, b], [u, v]]).map(|[x, z]| ([x, z], natural(x, z))).collect()
    }
    /// 굴의 도로가 넘지 못할 높이. 위를 건너는 짧은 다리의 보와, 지나는 측선 가운데 가장 낮은 것의 밑에 `headroom`을 비운다.
    /// 걸리는 것이 없으면 ∞이다. `bed`는 가장 높은 측선의 노반(`below`)이다.
    pub fn over_bore(&self, r: &Road, headroom: f64, bed: f64) -> f64 {
        /// 다리의 노반에서 양옆 보의 밑면까지(seoul_land.rs의 다리 보).
        const BEAM: f64 = 0.9;
        /// 천장에서 그 위의 노반이나 보까지의 틈(underpass.rs의 `LID`).
        const LID: f64 = 0.1;
        /// 가장 높은 측선보다 이만큼 넘게 낮은 것은 보지 않는다. 거기에 맞추면 높은 쪽의 선로가 고가로 보여 지붕이 없어진다. 어림이다.
        const APART: f64 = 1.5;
        /// 용산의 새창로 두 굴. 낮은 측선에 맞추면 0.6~0.8 m 내려가 앞길의 옹벽이 땅에서 1.5 m 낮은 데서 끊긴다(셈). 침목은
        /// 지금도 도로에서 2.7 m 위라(셈) 그대로 둔다.
        const KEPT: [f64; 2] = [900013., 900044.];
        let Some(Tracks { level, .. }) = self.0.as_ref().filter(|_| !WEB_LOOK) else { return f64::INFINITY };
        let deck = self.decks(r).into_iter().flat_map(|(row, [y, h])| inside(r, row).map(move |t| mix(y, h, t)).collect::<Vec<_>>());
        let deck = deck.fold(f64::INFINITY, js::min);
        let rows = self.rows((r.x + r.u) / 2., (r.z + r.v) / 2., (r.length() + r.width) * 0.5 + TIE, |row| inside(r, row).next().is_some());
        let side = rows.into_iter().flat_map(|row| {
            let [y, h] = [level(row[0], row[1]), level(row[2], row[3])];
            inside(r, row).map(move |t| mix(y, h, t)).collect::<Vec<_>>()
        });
        let side = side.fold(f64::INFINITY, js::min);
        let side = if bed - side <= APART && !KEPT.contains(&r.salt) { side } else { f64::INFINITY };
        js::min(deck - BEAM, side) - headroom - LID
    }
    /// 길 위를 건너는 짧은 다리의 토막과 두 끝의 노반.
    fn decks(&self, r: &Road) -> Vec<([f64; 4], [f64; 2])> {
        // 토막은 한 칸이 18 m까지이고 가운데 점의 칸에 들어 있다.
        let reach = (r.length() + r.width) * 0.5 + TIE + 9.1;
        let cells = |q: f64| ((q - reach) / 250.).floor() as i32..=((q + reach) / 250.).floor() as i32;
        let (x, z) = ((r.x + r.u) / 2., (r.z + r.v) / 2.);
        let spans = cells(x).flat_map(|i| cells(z).flat_map(move |j| siding_map::spans((i, j))));
        spans.filter(|span| inside(r, span.row).next().is_some()).filter_map(|span| Some((span.row, self.deck(span)?))).collect()
    }
    /// 땅을 깎기 전의 짧은 다리(`SeoulLand::siding_bridges`)의 노반. 본선을 넘는 인입선과 고속선의 고가, 그리지 않는 건넘선은 뺀다.
    fn deck(&self, span: &Span) -> Option<[f64; 2]> {
        /// 이 안쪽의 본선에 걸리는 토막은 그려지지 않는다. 어림이다.
        const FOUL: f64 = 4.6;
        let Tracks { running, course, .. } = self.0.as_ref()?;
        let group = siding_map::bridges(span.group);
        if group.high(span.way) || group.crossing(span.way).is_some() || group.lead() && !group.long(span.way) {
            return None;
        }
        let ground = |[x, z]: [f64; 2]| {
            let near = || siding_leads::beside_end(course, [x, z], running.adjacent(x, z));
            let main = || Some(near()).filter(|p| p.distance < group.room([x, z])).map(|p| p.height);
            self.rail(x, z).or_else(main)
        };
        let [first, last] = group.levels(ground)[span.way]?;
        let long = group.length(span.way);
        if long < 0.4 || js::abs(last - first) > 0.4 + 0.03 * long {
            return None;
        }
        let [x, z, u, v] = span.row;
        let own = if group.lead() { siding_leads::SAME } else { FOUL };
        let drawn = !running.on_track((x + u) / 2., (z + v) / 2., own);
        let near = |x: f64, z: f64| siding_leads::beside_line_one(course, x, z, running.adjacent(x, z));
        drawn.then(|| group.rails(span, [first, last], near).map(|rail| rail - RAIL_TOP))
    }
    /// 이 자리를 지나는 측선의 레일.
    fn rail(&self, x: f64, z: f64) -> Option<f64> {
        let Tracks { level, .. } = self.0.as_ref()?;
        let rows = self.rows(x, z, 0.7, |row| off(row, x, z).0 < 0.7).into_iter();
        let ([a, b, u, v], (_, t)) = rows.map(|row| (row, off(row, x, z))).min_by(|p, q| p.1.0.total_cmp(&q.1.0))?;
        Some(mix(level(a, b), level(u, v), t) + RAIL_TOP)
    }
    fn highest(&self, x: f64, z: f64, reach: f64, under: impl Fn([f64; 4]) -> bool) -> f64 {
        let Some(Tracks { level, .. }) = &self.0 else { return f64::NEG_INFINITY };
        let rows = self.rows(x, z, reach, under).into_iter();
        rows.fold(f64::NEG_INFINITY, |top, [a, b, u, v]| js::max(top, js::max(level(a, b), level(u, v))))
    }
    fn rows(&self, x: f64, z: f64, reach: f64, under: impl Fn([f64; 4]) -> bool) -> Vec<[f64; 4]> {
        let Some(Tracks { data, .. }) = &self.0 else { return vec![] };
        // 측선은 한 토막이 18 m까지이고 가운데 점의 칸에 들어 있다.
        let reach = reach + 9.1;
        let cells = |q: f64| ((q - reach) / 250.).floor() as i32..=((q + reach) / 250.).floor() as i32;
        let mut out = vec![];
        for i in cells(x) {
            for j in cells(z) {
                for &row in data.yards.get(&(i, j)).into_iter().flatten() {
                    let [a, b, u, v] = row;
                    if js::hypot(&[(a + u) / 2. - x, (b + v) / 2. - z]) <= reach && under(row) {
                        out.push(row);
                    }
                }
            }
        }
        out
    }
}
/// 침목의 반너비.
const TIE: f64 = 1.3;
/// 길의 바닥 자리에 드는 토막의 점들(토막의 길이에 대한 몫). 침목의 반너비까지 넓혀 본다.
fn inside(r: &Road, [a, b, u, v]: [f64; 4]) -> impl Iterator<Item = f64> {
    let length = js::max(r.length(), 1e-9);
    let (x, z, half, dx, dz) = (r.x, r.z, r.width * 0.5 + TIE, (r.u - r.x) / length, (r.v - r.z) / length);
    (0..=12).map(|i| f64::from(i) / 12.).filter(move |t| {
        let (p, q) = (mix(a, u, *t) - x, mix(b, v, *t) - z);
        (-TIE..=length + TIE).contains(&(p * dx + q * dz)) && js::abs(q * dx - p * dz) < half
    })
}
/// 토막에서 떨어진 거리와, 가장 가까운 점이 놓인 몫.
fn off([a, b, u, v]: [f64; 4], x: f64, z: f64) -> (f64, f64) {
    let (dx, dz) = (u - a, v - b);
    let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / js::or(dx * dx + dz * dz, 1.)));
    (js::hypot(&[x - a - dx * t, z - b - dz * t]), t)
}
/// 도로와 측선의 토막이 서로를 가로지르는가.
fn crosses(r: &Road, row: [f64; 4]) -> bool {
    let side = |[x, z, u, v]: [f64; 4], a: f64, b: f64| (u - x) * (b - z) - (v - z) * (a - x);
    let (road, [a, b, u, v]) = ([r.x, r.z, r.u, r.v], row);
    side(road, a, b) * side(road, u, v) < 0. && side(row, r.x, r.z) * side(row, r.u, r.v) < 0.
}
